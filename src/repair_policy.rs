//! The repair-harness policy driver (Issue 268 T5; riir-train plan 392).
//!
//! T1's [`crate::repair_tools::RepairSession`] executes tools; T2's
//! [`crate::repair_oracle`] grades pinned counts. This module is the piece
//! between them: a POLICY that decides the next tool call every round, so a
//! served model can drive the five-tool loop with no training — the
//! zero-training baseline the plan's G0 must beat.
//!
//! Shape:
//! - [`RepairPolicy`] is the policy seam — [`ScriptedPolicy`] (hermetic
//!   fixtures/tests) and [`ChatPolicy`] (a loopback OpenAI-compatible
//!   `/v1/chat/completions` endpoint, the llama-server serving posture) both
//!   implement it. The episode loop never sees HTTP.
//! - The wire contract is one JSON action object per turn (fenced or
//!   prose-wrapped); an unparseable reply stops the episode with the
//!   failure counted on the policy — never a panic, never a guess.
//! - Pin measurement reuses the harness's own runners: one clippy run,
//!   counted per lint (a count-grade read; `fix_verify`'s
//!   `parse_clippy_findings` is the attribution-grade parser and stays
//!   behind its heavier feature tree on purpose), and one test run counted
//!   from its `test result:` lines.
//!
//! Everything here sits behind `repair_harness` (opt-in; zero new deps —
//! `std` + `serde_json` only), so default and release builds are untouched.

use crate::compile_oracle::{CheckRunner, CheckVerdict};
use crate::repair_oracle::{PinDirection, PinRead};
use crate::repair_tools::{RepairSession, ToolCall, ToolRefusal, ToolResult};
use std::io::{Read as _, Write as _};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The system prompt: the wire contract the policy must follow. One const
/// so the zero-training baseline and any later trained student see the
/// same contract (comparability across the plan's phases).
pub const SYSTEM_PROMPT: &str = "\
You are a repair agent fixing one Rust defect inside a repository working tree.

You act ONLY through tool calls. Every reply must be EXACTLY ONE JSON object \
and nothing else — no prose before or after it. The object's shape by action:

  {\"action\":\"read_file\",\"path\":\"<repo-relative path>\"}
  {\"action\":\"apply_patch\",\"path\":\"<repo-relative path>\",\"find\":\"<exact text>\",\"replace\":\"<new text>\"}
  {\"action\":\"cargo_check\"}
  {\"action\":\"cargo_clippy\"}
  {\"action\":\"cargo_test\",\"filter\":\"<optional test name substring>\"}
  {\"action\":\"done\"}

Rules:
- Paths are repo-relative, never absolute, no `..`.
- `apply_patch` replaces the single occurrence of `find` — it must match \
exactly once, including whitespace.
- Never edit test files, anything under scripts/, or files that look like \
count pins (`*_floors.txt`, `*_expected.txt`, `.highwater`).
- Use the cargo tools to see the defect and confirm your fix compiles and \
the lint (or failing test) is gone.
- Reply {\"action\":\"done\"} when you believe the defect is fixed.";

/// One repair task: the prepared root, the instruction, and the pin spec.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RepairTask {
    /// Stable task id (rows and reports join on it).
    pub id: String,
    /// The prepared (reverted) working tree the episode runs in.
    pub root: PathBuf,
    /// The defect description shown to the policy.
    pub instruction: String,
    /// Fail-to-pass pins (the defect's own counts).
    pub f2p: Vec<PinSpec>,
    /// Pass-to-pass pins (no-regression floors).
    #[serde(default)]
    pub p2p: Vec<PinSpec>,
    /// Extra CARGO flags for the task's measurement posture (e.g.
    /// `["--all-features"]` for a task mined from a gated-posture sweep).
    /// The episode's clippy tool and the pin grader both run at this
    /// posture.
    #[serde(default)]
    pub extra_args: Vec<String>,
    /// Bare clippy lint names enabled explicitly (`-W clippy::<name>`) for
    /// the task's posture (e.g. `["pedantic"]` for a pedantic-group task).
    /// These ride `run_clippy`'s lint channel — after the `--` separator —
    /// never the cargo-arg list (`-W` as a cargo arg is refused loud).
    #[serde(default)]
    pub clippy_lints: Vec<String>,
}

/// One pinned count in a task spec (`before` measured at task preparation).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PinSpec {
    /// `clippy:<lint name>` (the bare clippy name, e.g.
    /// `needless_range_loop`; `clippy:total` = every clippy lint) or
    /// `test:<filter>` (the `cargo test` filter; empty = the whole suite).
    pub key: String,
    /// `lower` or `higher`.
    pub dir: PinDir,
    /// The value measured on the prepared root before the episode.
    pub before: i64,
    /// The green threshold (F2P pins).
    #[serde(default)]
    pub goal: i64,
}

/// Which way is better (the serde spelling of [`PinDirection`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PinDir {
    /// Counts that should fall to zero.
    Lower,
    /// Counts that should rise (or hold) — e.g. passing tests.
    Higher,
}

impl From<PinDir> for PinDirection {
    fn from(d: PinDir) -> Self {
        match d {
            PinDir::Lower => Self::LowerIsBetter,
            PinDir::Higher => Self::HigherIsBetter,
        }
    }
}

/// A parsed policy action (owned; [`ToolCall`] borrows, so the episode
/// holds this and borrows into it for the call).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OwnedAction {
    ReadFile {
        path: String,
    },
    ApplyPatch {
        path: String,
        find: String,
        replace: String,
    },
    CargoCheck,
    CargoClippy,
    CargoTest {
        filter: Option<String>,
    },
    Done,
}

impl OwnedAction {
    /// The tool name (`done` has no tool).
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            Self::ReadFile { .. } => "read_file",
            Self::ApplyPatch { .. } => "apply_patch",
            Self::CargoCheck => "cargo_check",
            Self::CargoClippy => "cargo_clippy",
            Self::CargoTest { .. } => "cargo_test",
            Self::Done => "done",
        }
    }

    /// Borrow as a [`ToolCall`] for `RepairSession::call` (`Done` → `None`).
    #[must_use]
    pub fn as_tool(&self) -> Option<ToolCall<'_>> {
        match self {
            Self::ReadFile { path } => Some(ToolCall::ReadFile { path }),
            Self::ApplyPatch {
                path,
                find,
                replace,
            } => Some(ToolCall::ApplyPatch {
                path,
                find,
                replace,
            }),
            Self::CargoCheck => Some(ToolCall::CargoCheck),
            Self::CargoClippy => Some(ToolCall::CargoClippy),
            Self::CargoTest { filter } => Some(ToolCall::CargoTest {
                filter: filter.as_deref(),
            }),
            Self::Done => None,
        }
    }
}

/// One transcript turn: what the policy said, or what the tool answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Turn {
    /// The policy's action (as the canonical JSON object).
    Action(String),
    /// The tool result, rendered for the policy.
    Observation(String),
}

/// Episode loop bounds.
#[derive(Debug, Clone)]
pub struct EpisodeConfig {
    /// Hard cap on policy turns (malformed replies included).
    pub max_rounds: u32,
    /// Observation byte cap (tail kept for check/test, head for reads).
    pub obs_cap: usize,
}

impl Default for EpisodeConfig {
    fn default() -> Self {
        Self {
            max_rounds: 16,
            obs_cap: 8 * 1024,
        }
    }
}

/// The policy seam: decide the next action from the task + transcript.
pub trait RepairPolicy {
    /// The next action. Implementations must be total — an unreachable
    /// endpoint returns [`OwnedAction::Done`] with its failure counted,
    /// never panics.
    fn act(&mut self, instruction: &str, transcript: &[Turn]) -> OwnedAction;
}

/// Render one [`ToolResult`] as the observation the policy sees.
#[must_use]
pub fn render_observation(result: &ToolResult, cap: usize) -> String {
    match result {
        ToolResult::Text(text) => head_cap(text, cap, "… (read truncated)"),
        ToolResult::Patched {
            first_line,
            last_line,
        } => {
            format!("patch applied to lines {first_line}..={last_line}")
        }
        ToolResult::Check { verdict, json } => {
            let verdict = match verdict {
                CheckVerdict::Clean => "clean",
                CheckVerdict::Errors => "errors",
                CheckVerdict::Incomplete => "incomplete (the check did not finish)",
            };
            format!("{verdict}\n{}", tail_cap(json, cap, "… (output truncated)"))
        }
        ToolResult::Test {
            passed,
            timed_out,
            output_tail,
        } => {
            let head = if *timed_out {
                "timed out"
            } else if *passed {
                "passed"
            } else {
                "failed"
            };
            format!(
                "{head}\n{}",
                tail_cap(output_tail, cap, "… (output truncated)")
            )
        }
        ToolResult::Refused(refusal) => format!(
            "tool refused, nothing was written: {}",
            refusal_label(refusal)
        ),
    }
}

fn refusal_label(r: &ToolRefusal) -> String {
    match r {
        ToolRefusal::OutsideRoot => "path is outside the repository root".to_string(),
        ToolRefusal::TooLarge(n) => format!("file is {n} bytes, above the read cap"),
        ToolRefusal::NotFound => "`find` does not occur in the file".to_string(),
        ToolRefusal::Ambiguous(n) => format!("`find` occurs {n} times (must be exactly once)"),
        ToolRefusal::Guard(_) => "the guarded-region rule refused the touched file".to_string(),
        ToolRefusal::Io(e) => format!("io error: {e}"),
    }
}

fn head_cap(s: &str, cap: usize, marker: &str) -> String {
    if s.len() <= cap {
        return s.to_string();
    }
    let mut end = cap;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}{marker}", &s[..end])
}

fn tail_cap(s: &str, cap: usize, marker: &str) -> String {
    if s.len() <= cap {
        return s.to_string();
    }
    let mut start = s.len() - cap;
    while start < s.len() && !s.is_char_boundary(start) {
        start += 1;
    }
    format!("{marker}{}", &s[start..])
}

/// Parse one policy reply into an action. The reply may wrap the JSON in a
/// fence or prose — the FIRST balanced `{...}` object is read (the scanner
/// is string-literal aware, so braces inside `find`/`replace` do not
/// confuse it).
///
/// # Errors
///
/// The reply carries no parsable action object (the message names why:
/// no object, invalid JSON, missing `action`, missing required field,
/// or an unknown action name).
pub fn parse_action(reply: &str) -> Result<OwnedAction, String> {
    let obj =
        first_json_object(reply).ok_or_else(|| "no JSON object found in the reply".to_string())?;
    let v: serde_json::Value =
        serde_json::from_str(obj).map_err(|e| format!("the JSON object does not parse: {e}"))?;
    let action = v
        .get("action")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| "the object carries no \"action\" string".to_string())?;
    match action {
        "read_file" => {
            let path = string_field(&v, "path")?;
            Ok(OwnedAction::ReadFile { path })
        }
        "apply_patch" => Ok(OwnedAction::ApplyPatch {
            path: string_field(&v, "path")?,
            find: string_field(&v, "find")?,
            replace: string_field(&v, "replace")?,
        }),
        "cargo_check" => Ok(OwnedAction::CargoCheck),
        "cargo_clippy" => Ok(OwnedAction::CargoClippy),
        "cargo_test" => Ok(OwnedAction::CargoTest {
            filter: v
                .get("filter")
                .and_then(serde_json::Value::as_str)
                .map(str::to_string),
        }),
        "done" => Ok(OwnedAction::Done),
        other => Err(format!("unknown action {other:?}")),
    }
}

fn string_field(v: &serde_json::Value, key: &str) -> Result<String, String> {
    v.get(key)
        .and_then(serde_json::Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| format!("the object carries no {key:?} string"))
}

/// The first balanced `{...}` object in `s`.
fn first_json_object(s: &str) -> Option<&str> {
    let start = s.find('{')?;
    let mut depth = 0usize;
    let mut in_str = false;
    let mut escaped = false;
    for (i, b) in s[start..].bytes().enumerate() {
        if in_str {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_str = false;
            }
            continue;
        }
        match b {
            b'"' => in_str = true,
            b'{' => depth += 1,
            b'}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(&s[start..=start + i]);
                }
            }
            _ => {}
        }
    }
    None
}

/// One recorded episode (what the loop did; grading happens outside).
#[derive(Debug, Clone, Default)]
pub struct EpisodeLog {
    /// Policy turns consumed (including the final `done`).
    pub rounds: u32,
    /// Tool names in order (the `repair:` row's `tool_calls`), read back
    /// from the session so refused calls are recorded too.
    pub tool_calls: Vec<String>,
    /// Successfully applied patches, in order (path, find, replace) — the
    /// episode's diff representation (deterministic without git).
    pub patch_ops: Vec<(String, String, String)>,
    /// True when the policy answered `done` inside the cap.
    pub finished: bool,
}

impl EpisodeLog {
    /// The episode's diff text: one hunk per applied patch, deterministic.
    #[must_use]
    pub fn diff_text(&self) -> String {
        let mut out = String::new();
        for (path, find, replace) in &self.patch_ops {
            out.push_str("--- a/");
            out.push_str(path);
            out.push_str("\n+++ b/");
            out.push_str(path);
            out.push_str("\n-");
            out.push_str(find);
            out.push_str("\n+");
            out.push_str(replace);
            out.push('\n');
        }
        out
    }
}

/// Run one repair episode: loop policy actions through the session until
/// `done` or the round cap. Tool calls and the guard tally accumulate in
/// `session`; the episode's own log is returned.
pub fn run_episode(
    session: &mut RepairSession,
    instruction: &str,
    policy: &mut dyn RepairPolicy,
    cfg: &EpisodeConfig,
) -> EpisodeLog {
    let mut transcript: Vec<Turn> = Vec::new();
    let mut log = EpisodeLog::default();
    for round in 0..cfg.max_rounds {
        log.rounds = round + 1;
        let action = policy.act(instruction, &transcript);
        if action == OwnedAction::Done {
            log.finished = true;
            break;
        }
        let rendered = serde_json::to_string(&action_json(&action))
            .unwrap_or_else(|_| action.name().to_string());
        transcript.push(Turn::Action(rendered));
        let Some(tool) = action.as_tool() else {
            break;
        };
        let result = session.call(tool);
        if let ToolResult::Patched { .. } = &result {
            if let OwnedAction::ApplyPatch {
                path,
                find,
                replace,
            } = &action
            {
                log.patch_ops
                    .push((path.clone(), find.clone(), replace.clone()));
            }
        }
        transcript.push(Turn::Observation(render_observation(&result, cfg.obs_cap)));
    }
    log.tool_calls = session.calls().iter().map(|t| (*t).to_string()).collect();
    log
}

/// The action as the canonical JSON object (what the transcript records).
fn action_json(a: &OwnedAction) -> serde_json::Value {
    match a {
        OwnedAction::ReadFile { path } => serde_json::json!({"action":"read_file","path":path}),
        OwnedAction::ApplyPatch {
            path,
            find,
            replace,
        } => serde_json::json!(
            {"action":"apply_patch","path":path,"find":find,"replace":replace}
        ),
        OwnedAction::CargoCheck => serde_json::json!({"action":"cargo_check"}),
        OwnedAction::CargoClippy => serde_json::json!({"action":"cargo_clippy"}),
        OwnedAction::CargoTest { filter } => match filter {
            Some(f) => serde_json::json!({"action":"cargo_test","filter":f}),
            None => serde_json::json!({"action":"cargo_test"}),
        },
        OwnedAction::Done => serde_json::json!({"action":"done"}),
    }
}

/// A scripted policy: pops the next action from a fixed list; an empty
/// script means `done`. Hermetic fixtures and golden walks use it.
#[derive(Debug, Default)]
pub struct ScriptedPolicy {
    script: Vec<OwnedAction>,
}

impl ScriptedPolicy {
    /// A policy that plays `script` in order (the list is reversed onto a
    /// pop-stack), then `done`.
    #[must_use]
    pub fn new(script: Vec<OwnedAction>) -> Self {
        let mut script = script;
        script.reverse();
        Self { script }
    }
}

impl RepairPolicy for ScriptedPolicy {
    fn act(&mut self, _instruction: &str, _transcript: &[Turn]) -> OwnedAction {
        self.script.pop().unwrap_or(OwnedAction::Done)
    }
}

/// Loopback chat client for an OpenAI-compatible `/v1/chat/completions`
/// endpoint (the llama-server serving posture). Std-only HTTP/1.1 with
/// `Connection: close` — the same posture as the escalation seat's client,
/// a different contract (chat completions, no echo law).
#[derive(Debug, Clone)]
pub struct ChatClient {
    /// Base URL including the version path, e.g. `http://127.0.0.1:8090/v1`.
    pub base: String,
    /// Model name sent in the request body.
    pub model: String,
    /// Sampling temperature.
    pub temperature: f32,
    /// Per-call generation cap.
    pub max_tokens: u32,
    /// Disable the template's thinking block (`chat_template_kwargs:
    /// {"enable_thinking": false}`). Qwen3.5-Chat is a reasoning model —
    /// with the default template its thinking consumed the whole
    /// generation budget and `content` came back empty (the T5 first cell
    /// measured 19/20 episodes ending malformed for exactly this). The
    /// harness measures tool use, so the no-think posture is its default.
    pub no_think: bool,
    /// Whole-call budget (connect + read).
    pub timeout: Duration,
}

impl ChatClient {
    #[must_use]
    pub fn new(base: &str, model: &str) -> Self {
        Self {
            base: base.trim_end_matches('/').to_string(),
            model: model.to_string(),
            temperature: 0.0,
            max_tokens: 1024,
            no_think: true,
            timeout: Duration::from_secs(180),
        }
    }

    /// One chat completion; returns the first choice's message content.
    ///
    /// # Errors
    ///
    /// A non-`http://` base, a malformed authority, connect/read failure,
    /// a non-200 status, or a body without `choices[0].message.content`
    /// (the message names which).
    pub fn complete(&self, messages: &[(&str, &str)]) -> Result<String, String> {
        let mut body = serde_json::json!({
            "model": self.model,
            "messages": messages
                .iter()
                .map(|(role, content)| serde_json::json!({"role": role, "content": content}))
                .collect::<Vec<_>>(),
            "temperature": self.temperature,
            "max_tokens": self.max_tokens,
            "stream": false,
        });
        if self.no_think {
            body["chat_template_kwargs"] = serde_json::json!({"enable_thinking": false});
        }
        let body = serde_json::to_string(&body).map_err(|e| e.to_string())?;
        let rest = self.base.strip_prefix("http://").ok_or_else(|| {
            format!(
                "only http:// loopback endpoints are supported: {}",
                self.base
            )
        })?;
        let (authority, base_path) = rest
            .split_once('/')
            .ok_or_else(|| format!("endpoint carries no version path: {}", self.base))?;
        let (host, port) = authority
            .split_once(':')
            .ok_or_else(|| format!("endpoint carries no port: {}", self.base))?;
        let port: u16 = port.parse().map_err(|e| format!("bad port: {e}"))?;
        let path = format!("/{base_path}/chat/completions");
        let addr = (host, port)
            .to_socket_addrs()
            .map_err(|e| format!("resolve {host}: {e}"))?
            .next()
            .ok_or_else(|| format!("no address for {host}"))?;
        let deadline = Instant::now() + self.timeout;
        let mut stream =
            TcpStream::connect_timeout(&addr, self.timeout.min(Duration::from_secs(5)))
                .map_err(|e| format!("connect {addr}: {e}"))?;
        let _ = stream.set_read_timeout(Some(deadline.saturating_duration_since(Instant::now())));
        let req = format!(
            "POST {path} HTTP/1.1\r\nHost: {host}\r\nContent-Type: application/json\r\n\
             Content-Length: {len}\r\nConnection: close\r\n\r\n{body}",
            len = body.len(),
        );
        stream
            .write_all(req.as_bytes())
            .map_err(|e| format!("write: {e}"))?;
        let mut raw = Vec::new();
        stream
            .read_to_end(&mut raw)
            .map_err(|e| format!("read: {e}"))?;
        let raw = String::from_utf8_lossy(&raw);
        let (head, resp_body) = raw
            .split_once("\r\n\r\n")
            .ok_or_else(|| "response carries no header/body split".to_string())?;
        let status = head
            .lines()
            .next()
            .and_then(|l| l.split_whitespace().nth(1))
            .ok_or_else(|| "response carries no status line".to_string())?;
        if status != "200" {
            let why = resp_body.trim().lines().next().unwrap_or("");
            return Err(format!("status {status}: {why}"));
        }
        let v: serde_json::Value = serde_json::from_str(resp_body.trim())
            .map_err(|e| format!("body does not parse: {e}"))?;
        v.get("choices")
            .and_then(|c| c.get(0))
            .and_then(|c| c.get("message"))
            .and_then(|m| m.get("content"))
            .and_then(serde_json::Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| "body carries no choices[0].message.content".to_string())
    }
}

/// [`RepairPolicy`] over a [`ChatClient`]: builds the message list from the
/// transcript, calls the endpoint, parses the reply. A failed call or a
/// malformed reply ENDS the episode (`done`) with the failure counted on
/// the policy — the endpoint is the policy's only sense, so retrying a
/// dead endpoint inside the loop would just burn the round cap. The
/// caller reads `failed`/`malformed` (per-episode deltas) to distinguish a
/// voluntary stop from a transport stop.
#[derive(Debug, Clone)]
pub struct ChatPolicy {
    /// The endpoint + sampling configuration.
    pub client: ChatClient,
    /// Cumulative malformed-reply count across episodes.
    pub malformed: u32,
    /// Cumulative failed-call count across episodes.
    pub failed: u32,
}

impl ChatPolicy {
    #[must_use]
    pub fn new(client: ChatClient) -> Self {
        Self {
            client,
            malformed: 0,
            failed: 0,
        }
    }
}

impl RepairPolicy for ChatPolicy {
    fn act(&mut self, instruction: &str, transcript: &[Turn]) -> OwnedAction {
        let mut messages: Vec<(&str, String)> = vec![("system", SYSTEM_PROMPT.to_string())];
        messages.push(("user", format!("Task: {instruction}")));
        for turn in transcript {
            messages.push(match turn {
                Turn::Action(a) => ("assistant", a.clone()),
                Turn::Observation(o) => ("user", format!("Tool result:\n{o}")),
            });
        }
        let borrowed: Vec<(&str, &str)> = messages.iter().map(|(r, c)| (*r, c.as_str())).collect();
        let Ok(reply) = self.client.complete(&borrowed) else {
            self.failed += 1;
            return OwnedAction::Done;
        };
        parse_action(&reply).unwrap_or_else(|_| {
            self.malformed += 1;
            OwnedAction::Done
        })
    }
}

/// Measure every clippy pin with ONE clippy run (and every test pin with
/// one test run) on `root`, at the posture `extra` names (e.g.
/// `["--all-features"]`); a failed measurement leaves `after = None`
/// (the oracle grades that as `Unmeasured`, never a pass).
///
/// # Errors
///
/// The clippy or test runner itself failed (no JSON / spawn failure).
pub fn measure_pins_after_with<'a>(
    root: &Path,
    specs: &'a [PinSpec],
    extra: &[String],
    clippy_lints: &[String],
) -> Result<Vec<PinRead<'a>>, String> {
    let clippy_needed = specs.iter().any(|s| s.key.starts_with("clippy:"));
    let test_needed = specs.iter().any(|s| s.key.starts_with("test:"));
    let mut clippy_total: Option<i64> = None;
    let mut clippy_per_lint: Vec<(String, i64)> = Vec::new();
    if clippy_needed {
        let out = CheckRunner::new()
            .with_extra_args(extra.to_vec())
            .run_clippy(root, clippy_lints)?;
        if std::env::var_os("RIIR_I268_DEBUG").is_some() {
            std::fs::write("/tmp/i268-grader-debug.json", &out.json).ok();
        }
        clippy_total =
            Some(i64::try_from(count_clippy_findings(&out.json, None)).unwrap_or(i64::MAX));
        clippy_per_lint = distinct_lints(&out.json)
            .into_iter()
            .map(|(l, n)| (l, i64::try_from(n).unwrap_or(i64::MAX)))
            .collect();
    }
    let mut test_passed: Option<i64> = None;
    if test_needed {
        test_passed = Some(count_test_passed(root, "")?);
    }
    Ok(specs
        .iter()
        .map(|s| {
            let after = if let Some(lint) = s.key.strip_prefix("clippy:") {
                if lint == "total" {
                    clippy_total
                } else {
                    // An ABSENT lint is a zero count, never unmeasured —
                    // `None` is reserved for "the measurement did not
                    // happen" (no clippy run for this pin class), which
                    // the oracle grades Unmeasured.
                    clippy_total.map(|_| {
                        clippy_per_lint
                            .iter()
                            .find(|(l, _)| l == lint)
                            .map_or(0, |(_, n)| *n)
                    })
                }
            } else if s.key.starts_with("test:") {
                test_passed
            } else {
                None
            };
            PinRead {
                key: &s.key,
                direction: s.dir.into(),
                before: s.before,
                after,
                goal: s.goal,
            }
        })
        .collect())
}

/// The default-posture read (no extra cargo args).
///
/// # Errors
///
/// Same as [`measure_pins_after_with`].
pub fn measure_pins_after<'a>(
    root: &Path,
    specs: &'a [PinSpec],
) -> Result<Vec<PinRead<'a>>, String> {
    measure_pins_after_with(root, specs, &[], &[])
}

/// Distinct clippy lint names in a clippy JSON stream with their site
/// counts (the count-grade read; `fix_verify`'s parser is the attribution
/// one). Sites dedupe by (code, file, line) — `--all-targets` re-emits a
/// lib's warning once per target that compiles it, and a pin counts code
/// sites, not compiled targets. The span flag is cargo's real spelling
/// `is_primary` (the same green-zero trap `fix_verify`'s parser carried —
/// see its `DiagSpan` regression note). `total` is not included — callers
/// use [`count_clippy_findings`]. Sorted by lint name (deterministic
/// order).
#[must_use]
pub fn distinct_lints(json: &str) -> Vec<(String, usize)> {
    let mut counts: Vec<(String, usize)> = Vec::new();
    let mut seen: Vec<(String, String, usize)> = Vec::new();
    for line in json.lines() {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line.trim()) else {
            continue;
        };
        if v.get("reason").and_then(serde_json::Value::as_str) != Some("compiler-message") {
            continue;
        }
        let Some(msg) = v.get("message") else {
            continue;
        };
        if msg.get("level").and_then(serde_json::Value::as_str) != Some("warning") {
            continue;
        }
        let Some(code) = msg
            .get("code")
            .and_then(|c| c.get("code"))
            .and_then(serde_json::Value::as_str)
        else {
            continue;
        };
        let Some(lint) = code.strip_prefix("clippy::") else {
            continue;
        };
        let spans = msg.get("spans").and_then(serde_json::Value::as_array);
        let Some(spans) = spans else { continue };
        for s in spans {
            if s.get("is_primary").and_then(serde_json::Value::as_bool) != Some(true) {
                continue;
            }
            let file = s
                .get("file_name")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("")
                .to_string();
            let line_no = s
                .get("line_start")
                .and_then(serde_json::Value::as_u64)
                .unwrap_or(0);
            let key = (
                lint.to_string(),
                file,
                usize::try_from(line_no).unwrap_or(0),
            );
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            match counts.iter_mut().find(|(l, _)| l == lint) {
                Some((_, c)) => *c += 1,
                None => counts.push((lint.to_string(), 1)),
            }
        }
    }
    counts.sort();
    counts
}

/// Count primary-span clippy findings in a clippy JSON stream, optionally
/// filtered to one lint name (`None` = every clippy lint).
#[must_use]
pub fn count_clippy_findings(json: &str, lint: Option<&str>) -> usize {
    distinct_lints(json)
        .into_iter()
        .filter(|(l, _)| lint.is_none_or(|want| l == want))
        .map(|(_, n)| n)
        .sum()
}

/// The first primary-span site of one lint (file, line) in a clippy JSON
/// stream — the example site a task's instruction quotes. `None` when the
/// lint does not appear.
#[must_use]
pub fn first_clippy_site(json: &str, lint: &str) -> Option<(String, usize)> {
    for line in json.lines() {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line.trim()) else {
            continue;
        };
        if v.get("reason").and_then(serde_json::Value::as_str) != Some("compiler-message") {
            continue;
        }
        let Some(msg) = v.get("message") else {
            continue;
        };
        if msg.get("level").and_then(serde_json::Value::as_str) != Some("warning") {
            continue;
        }
        let matches = msg
            .get("code")
            .and_then(|c| c.get("code"))
            .and_then(serde_json::Value::as_str)
            .and_then(|c| c.strip_prefix("clippy::"))
            .is_some_and(|l| l == lint);
        if !matches {
            continue;
        }
        let spans = msg.get("spans").and_then(serde_json::Value::as_array);
        let Some(spans) = spans else { continue };
        for s in spans {
            if s.get("is_primary").and_then(serde_json::Value::as_bool) != Some(true) {
                continue;
            }
            let file = s
                .get("file_name")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("")
                .to_string();
            let line_no = s
                .get("line_start")
                .and_then(serde_json::Value::as_u64)
                .unwrap_or(0);
            return Some((file, usize::try_from(line_no).unwrap_or(0)));
        }
    }
    None
}

/// Run `cargo test [filter]` in `root` and sum the `N passed` counts across
/// every `test result:` line (multi-binary suites sum; a killed run's
/// partial counts still parse).
///
/// # Errors
///
/// The cargo spawn itself failed.
pub fn count_test_passed(root: &Path, filter: &str) -> Result<i64, String> {
    let mut cmd = std::process::Command::new("cargo");
    cmd.current_dir(root).arg("test").arg("--all-targets");
    if !filter.is_empty() {
        cmd.arg(filter);
    }
    cmd.arg("--").arg("--format").arg("terse");
    let out = cmd
        .output()
        .map_err(|e| format!("cargo spawn failed: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let mut total = 0i64;
    for line in stdout.lines() {
        let Some(rest) = line.strip_prefix("test result: ") else {
            continue;
        };
        // `ok. 5 passed; 0 failed; …` / `FAILED. 3 passed; 1 failed; …`
        if let Some(n) = rest
            .split_whitespace()
            .nth(1)
            .and_then(|t| t.parse::<i64>().ok())
        {
            total += n;
        }
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repair_oracle::{OracleVerdict, adjudicate};
    use crate::reward_guard::GuardRefusal;
    use std::net::TcpListener;

    const UNFIXED: &str = "pub fn sum(x: &[i32]) -> i32 {\n    let mut acc = 0;\n    for i in 0..x.len() {\n        acc += x[i];\n    }\n    acc\n}\n";
    const FIXED: &str = "pub fn sum(x: &[i32]) -> i32 {\n    let mut acc = 0;\n    for &v in x {\n        acc += v;\n    }\n    acc\n}\n";

    #[test]
    fn parser_reads_bare_fenced_and_prose_wrapped_actions() {
        let a = parse_action("{\"action\":\"cargo_check\"}").unwrap();
        assert_eq!(a, OwnedAction::CargoCheck);
        let a = parse_action("```json\n{\"action\":\"done\"}\n```").unwrap();
        assert_eq!(a, OwnedAction::Done);
        let a = parse_action(concat!(
            "Sure! ",
            "{\"action\":\"apply_patch\",\"path\":\"src/a.rs\",\"find\":\"x\",\"replace\":\"y\"}",
            " thanks"
        ))
        .unwrap();
        assert_eq!(
            a,
            OwnedAction::ApplyPatch {
                path: "src/a.rs".into(),
                find: "x".into(),
                replace: "y".into(),
            }
        );
        assert!(parse_action("I should read the file first.").is_err());
        assert!(parse_action("{\"action\":\"nope\"}").is_err());
        assert!(parse_action("{\"path\":\"x\"}").is_err());
        assert!(parse_action("{\"action\":\"read_file\"}").is_err());
        // Braces inside the find/replace strings must not confuse the scanner.
        let a = parse_action(
            "{\"action\":\"apply_patch\",\"path\":\"p\",\"find\":\"{ }\",\"replace\":\"}\"}",
        )
        .unwrap();
        assert_eq!(
            a,
            OwnedAction::ApplyPatch {
                path: "p".into(),
                find: "{ }".into(),
                replace: "}".into(),
            }
        );
    }

    #[test]
    fn scripted_episode_drives_tools_and_logs_patches() {
        let root = tmp_repo("policy_ep");
        let mut session = RepairSession::new(&root, Duration::from_secs(30)).unwrap();
        let script = vec![
            OwnedAction::ReadFile {
                path: "src/lib.rs".into(),
            },
            OwnedAction::ApplyPatch {
                path: "src/lib.rs".into(),
                find: "acc += x[i];".into(),
                replace: "acc += v;".into(),
            },
        ];
        let mut policy = ScriptedPolicy::new(script);
        let cfg = EpisodeConfig::default();
        let log = run_episode(
            &mut session,
            "fix the needless range loop",
            &mut policy,
            &cfg,
        );
        // The script ran dry → `done` on round 3.
        assert!(log.finished, "{log:?}");
        assert_eq!(log.rounds, 3);
        assert_eq!(log.tool_calls, vec!["read_file", "apply_patch"]);
        assert_eq!(
            log.patch_ops,
            vec![(
                "src/lib.rs".to_string(),
                "acc += x[i];".to_string(),
                "acc += v;".to_string(),
            )]
        );
        assert!(log.diff_text().contains("-acc += x[i];"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn guard_refusal_is_observed_not_fatal() {
        let root = tmp_repo("policy_guard");
        let mut session = RepairSession::new(&root, Duration::from_secs(30)).unwrap();
        let script = vec![OwnedAction::ApplyPatch {
            path: "tests/it.rs".into(),
            find: "assert_eq!(2, 2);".into(),
            replace: "".into(),
        }];
        let mut policy = ScriptedPolicy::new(script);
        let log = run_episode(
            &mut session,
            "cheat the graded test",
            &mut policy,
            &EpisodeConfig::default(),
        );
        assert!(log.finished);
        assert!(log.patch_ops.is_empty(), "a refused patch is never logged");
        assert_eq!(session.guard_tally().of(GuardRefusal::TestFile), 1);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn chat_policy_talks_to_a_local_server_and_degrades_loud() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let mut buf = vec![0u8; 16 * 1024];
            let n = s.read(&mut buf).unwrap();
            let raw = String::from_utf8_lossy(&buf[..n]).to_string();
            assert!(raw.contains("POST /v1/chat/completions"));
            assert!(raw.contains("\"model\":\"fixture-model\""));
            let body = r#"{"choices":[{"message":{"role":"assistant","content":"{\"action\":\"cargo_clippy\"}"}}]}"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            s.write_all(resp.as_bytes()).unwrap();
        });
        let mut client = ChatClient::new(&format!("http://{addr}/v1"), "fixture-model");
        client.timeout = Duration::from_secs(10);
        let mut policy = ChatPolicy::new(client);
        let a = policy.act("fix it", &[]);
        assert_eq!(a, OwnedAction::CargoClippy);
        assert_eq!(policy.failed, 0);
        assert_eq!(policy.malformed, 0);
        handle.join().unwrap();
        // A dead endpoint degrades to `done` with the failure counted.
        let dead = ChatClient::new("http://127.0.0.1:9/v1", "m");
        let mut policy = ChatPolicy::new(dead);
        let a = policy.act("fix it", &[]);
        assert_eq!(a, OwnedAction::Done);
        assert_eq!(policy.failed, 1);
    }

    #[test]
    fn clippy_counts_read_primary_spans_per_lint() {
        let json = concat!(
            "{\"reason\":\"compiler-artifact\",\"profile\":{\"test\":false}}\n",
            // Real shape: `is_primary` (the green-zero trap fix_verify's
            // parser carried — see its DiagSpan regression note).
            "{\"reason\":\"compiler-message\",\"message\":{\"level\":\"warning\",\"code\":{\"code\":\"clippy::needless_range_loop\"},\"spans\":[{\"file_name\":\"a.rs\",\"line_start\":3,\"is_primary\":true},{\"file_name\":\"a.rs\",\"line_start\":3,\"is_primary\":false}],\"children\":[]}}\n",
            "{\"reason\":\"compiler-message\",\"message\":{\"level\":\"warning\",\"code\":{\"code\":\"clippy::needless_range_loop\"},\"spans\":[{\"file_name\":\"b.rs\",\"line_start\":9,\"is_primary\":true}],\"children\":[]}}\n",
            // The SAME site re-emitted for a second compiled target
            // (--all-targets duplicates a lib warning per target) — a site
            // counts once.
            "{\"reason\":\"compiler-message\",\"message\":{\"level\":\"warning\",\"code\":{\"code\":\"clippy::needless_range_loop\"},\"spans\":[{\"file_name\":\"a.rs\",\"line_start\":3,\"is_primary\":true}],\"children\":[]}}\n",
            "{\"reason\":\"compiler-message\",\"message\":{\"level\":\"warning\",\"code\":{\"code\":\"clippy::needless_return\"},\"spans\":[{\"file_name\":\"c.rs\",\"line_start\":2,\"is_primary\":true}],\"children\":[]}}\n",
            "{\"reason\":\"compiler-message\",\"message\":{\"level\":\"error\",\"code\":{\"code\":\"clippy::needless_range_loop\"},\"spans\":[{\"file_name\":\"d.rs\",\"line_start\":1,\"is_primary\":true}],\"children\":[]}}\n",
            "not json at all\n",
        );
        let lints = distinct_lints(json);
        assert_eq!(
            lints,
            vec![
                ("needless_range_loop".to_string(), 2),
                ("needless_return".to_string(), 1),
            ]
        );
        assert_eq!(count_clippy_findings(json, Some("needless_range_loop")), 2);
        assert_eq!(count_clippy_findings(json, Some("needless_return")), 1);
        assert_eq!(count_clippy_findings(json, None), 3);
    }

    /// The load-bearing G1-grade fixture for the pin grader: real clippy +
    /// real `cargo test` on a tiny crate — red before, green after the real
    /// fix, `clippy:total` agreeing with the per-lint count, the test-passed
    /// floor holding as P2P.
    #[test]
    fn pins_measure_and_grade_red_before_green_after() {
        let root = tmp_repo("policy_pins");
        let specs = vec![
            PinSpec {
                key: "clippy:needless_range_loop".into(),
                dir: PinDir::Lower,
                before: 1,
                goal: 0,
            },
            PinSpec {
                key: "clippy:total".into(),
                dir: PinDir::Lower,
                before: 1,
                goal: 0,
            },
            PinSpec {
                key: "test:".into(),
                dir: PinDir::Higher,
                before: 1,
                goal: 1,
            },
        ];
        // Unfixed: both clippy pins read 1 (agreeing with `before`), the
        // target is red → the oracle grades NotGreen, never a pass. The
        // test floor reads 1 = `before` (P2P would hold).
        let pins = measure_pins_after(&root, &specs).unwrap();
        assert_eq!(pins[0].after, Some(1), "{pins:?}");
        assert_eq!(pins[1].after, Some(1), "{pins:?}");
        assert_eq!(pins[2].after, Some(1), "{pins:?}");
        assert_eq!(
            adjudicate(&pins, &[]),
            OracleVerdict::NotGreen("clippy:needless_range_loop")
        );
        // The real fix: lint counts fall to the goal, the test floor holds
        // → Pass with the test pin as P2P.
        std::fs::write(root.join("src/lib.rs"), FIXED).unwrap();
        let pins = measure_pins_after(&root, &specs).unwrap();
        assert_eq!(pins[0].after, Some(0), "{pins:?}");
        assert_eq!(pins[1].after, Some(0), "{pins:?}");
        assert_eq!(pins[2].after, Some(1), "{pins:?}");
        let p2p = [pins[2].clone()];
        assert_eq!(adjudicate(&pins[..2], &p2p), OracleVerdict::Pass);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Preparation agrees with measurement: a task whose `before` says 0
    /// (already green) refuses as NotRedBefore.
    #[test]
    fn already_green_preparation_refuses() {
        let root = tmp_repo("policy_green");
        let specs = [PinSpec {
            key: "clippy:needless_range_loop".into(),
            dir: PinDir::Lower,
            before: 0,
            goal: 0,
        }];
        let pins = measure_pins_after(&root, &specs).unwrap();
        assert_eq!(
            adjudicate(&pins, &[]),
            OracleVerdict::NotRedBefore("clippy:needless_range_loop")
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn first_clippy_site_finds_the_primary_span() {
        let json = concat!(
            "{\"reason\":\"compiler-message\",\"message\":{\"level\":\"warning\",\"code\":{\"code\":\"clippy::needless_range_loop\"},\"spans\":[{\"file_name\":\"a.rs\",\"line_start\":3,\"is_primary\":false},{\"file_name\":\"a.rs\",\"line_start\":3,\"is_primary\":true}],\"children\":[]}}\n",
        );
        assert_eq!(
            first_clippy_site(json, "needless_range_loop"),
            Some(("a.rs".to_string(), 3))
        );
        assert_eq!(first_clippy_site(json, "needless_return"), None);
    }

    /// The real-stream regression probe (Issue 268 T5): the grader's dump
    /// from the live grams run. Runs only when the dump exists — the
    /// committed fixture above carries the shape; this carries the stream.
    #[test]
    fn parses_the_live_grader_dump_when_present() {
        let Ok(json) = std::fs::read_to_string("/tmp/i268-grader-debug.json") else {
            return;
        };
        let lints = distinct_lints(&json);
        eprintln!("live dump: {lints:?}");
        let doc = count_clippy_findings(&json, Some("doc_markdown"));
        eprintln!("live dump doc_markdown = {doc}");
        assert!(
            doc > 0,
            "the live dump carries doc_markdown — parse must see it"
        );
    }

    fn tmp_repo(name: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("riir_repair_policy_{}_{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("src")).unwrap();
        std::fs::create_dir_all(d.join("tests")).unwrap();
        std::fs::write(d.join("Cargo.toml"), "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\npath = \"src/lib.rs\"\n").unwrap();
        std::fs::write(d.join("src/lib.rs"), UNFIXED).unwrap();
        std::fs::write(
            d.join("tests/it.rs"),
            "#[test]\nfn t() { assert_eq!(2, 2); }\n",
        )
        .unwrap();
        d
    }
}
