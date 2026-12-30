//! Entries slice 03 of 04 — rules 98–124 of 131 — moved VERBATIM from the
//! former corpus.rs monolith (2026-12-11 split, scripted by
//! `scripts/split_sec_corpus.py`). Append new batches to the
//! LAST slice or open a new one past ~1800 lines.

use crate::domains::sec::{SecFamily, SecRule};

/// Data table, not logic — grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<SecRule> {
    vec![
        // ── credential-rebind-partial-update-explicit-position (InputValidation; suggest-only) ──
        SecRule {
            rule_id: "credential-rebind-partial-update-explicit-position".to_string(),
            sec_concept: "the config-merge credential-rebind class: destination address (where messages go) and credentials (under which identity they are sent) are two independent sets of fields, and a naive merge keeps the stored value for any UNMENTIONED key — so anyone who can PATCH the config can change ONLY the address while saying nothing about the credentials, and the server then sends the stored real credentials to an endpoint the caller controls. The source's law, verbatim at the pin (notify/mask.go PrepareConfigUpdate doc, :94-131): 'the destination address (where messages go) and the credentials (under which identity they are sent) are two independent sets of fields, and MergeConfig keeps the stored value for any \"unmentioned key\". So anyone who can PATCH a channel can change only the address while saying nothing about the credentials, and have the server send the stored real credentials to an endpoint they control' — the three in-source exploit shapes carried as decision content: webhook url → the original Authorization header goes out; telegram base_url → /bot<realToken>/sendMessage; email host → username and password handed over after STARTTLS. THE RULE: 'whenever a destination key is changed to a new value, the caller must take an explicit position on every credential key' — provide a new value, explicitly pass empty (clearing), or REFUSE; the masked keep-original sentinel IS REFUSED in the changed-address state (verbatim: 'the meaning of \"masked value\" is precisely \"keep the old credential\", and the old credential is only valid for the old address'), and deliberately no auto-drop (verbatim: 'that would silently turn into \"auth is gone but the API returned 200\", which is harder to troubleshoot than an error'). THE ORDERING LAW (the second defect in the same seam, verbatim :151-158): the sentinel-in-structure reject 'must come first: when the address has not changed there is an early return, and placing it later would cover only the address-changed path (the first version got exactly this wrong, and the test caught it right away)' — a masked literal embedded in a STRUCTURED credential value (webhook headers is an object) would be stored as an ordinary object, the literal lands in the database, and authentication silently fails afterwards with no error anywhere. ⛔ KINSHIPS, both directions: `browser-reachable-service-host-origin-rebinding-gate` (B329) owns the host/origin REBINDING handshake gate (the request-side axis: which ORIGIN may reach a listener) — adjacent name, different class: THIS owns credential RETARGETING via partial-update merge semantics, no network request involved; `unvalidated-egress-url` (B342) owns URL CHOICE from attacker-controlled data at the dial — THIS owns the stored-credential merge that follows an address change (the egress happens later, with the re-targeted credential); B330 `redaction-audit-hit-carries-raw-match` owns the masked-PREVIEW emission — the MaskedValue last-6-hint here is that law's positive instance (recognizability without reconstruction), cited not landed; `secret-key-without-zeroize` owns secret LIFETIME — distinct. REGIME: any stored-credential config whose update API can change a destination field (webhook/notification/relay configs, API-endpoint + key pairs, SMTP host + credentials, SFTP host + keys). ANTI-REGIME: configs where credentials cannot outlive an address change (single-field secrets); read-only views. Suggest-only (the explicit-position UX and the sentinel vocabulary are the product's design). Detector: none at landing (needs destination+credential field classification from a schema the parse-only pass cannot bind). Fixture: `fixtures/b420_sec_fixtures.rs` F5 (the silent-rebind arm, the explicit-position arm, the masked-sentinel arm, the same-address arm, the container-smuggle ordering tamper arm). Batch 420 / Plan 404 / Research 439 (BaaRai/ARTEX @ 3cb0638, AGPL-3.0 transcription-only — the fixture is an original synthesis, standalone-compiled AND executed)."
                .to_string(),
            buggy_code: "/// NAIVE: the config merge keeps every unmentioned key.\n#[derive(Clone, PartialEq, Debug)]\npub enum Value { Str(String), Obj(Vec<(String, String)>) }\n\npub fn merge_config(\n    stored: &mut Vec<(String, Value)>,\n    incoming: Vec<(String, Value)>,\n) {\n    // the caller changed ONLY the url — the stored credential persists\n    // and the next webhook delivery sends it to the new endpoint.\n    for (k, v) in incoming {\n        match stored.iter_mut().find(|(sk, _)| *sk == k) {\n            Some(slot) => slot.1 = v,\n            None => stored.push((k, v)),\n        }\n    }\n}\n\n// a masked sentinel (\"__masked__:…abc123\") pasted back by the UI is\n// stored VERBATIM wherever it lands — including inside a structured\n// credential, where it silently breaks auth at send time.\n"
                .to_string(),
            fixed_code: "/// FIXED: a destination change demands an explicit position on EVERY\n/// credential key; the masked sentinel is refused in the changed state\n/// and translated to the stored value on an unchanged one; the\n/// sentinel-in-structure reject comes FIRST (before the early return).\n#[derive(Clone, PartialEq, Debug)]\npub enum Value { Str(String), Obj(Vec<(String, String)>) }\n\nconst MASKED: &str = \"__masked__\";\npub const DESTINATION: &str = \"url\";\npub const CREDENTIALS: [&str; 1] = [\"token\"];\n\npub fn prepare_update(\n    stored: &[(String, Value)],\n    incoming: &[(String, Value)],\n) -> Result<Vec<(String, Value)>, String> {\n    // ORDERING LAW: before the address-unchanged early return.\n    for (k, v) in incoming {\n        if CREDENTIALS.contains(&k.as_str()) {\n            if let Value::Obj(pairs) = v {\n                if pairs.iter().any(|(_, s)| s.contains(MASKED)) {\n                    return Err(format!(\"credential {k} carries the sentinel inside a structure\"));\n                }\n            }\n        }\n    }\n    let dest_changed = incoming.iter().any(|(k, v)| {\n        k == DESTINATION\n            && stored.iter().find(|(sk, _)| sk == k).is_some_and(|(_, sv)| sv != v)\n    });\n    let mut out = stored.to_vec();\n    for (k, v) in incoming {\n        let keep_original = matches!(v, Value::Str(s) if s.starts_with(MASKED))\n            && stored.iter().any(|(sk, sv)| sk == k && sv != v);\n        if keep_original {\n            continue; // translate to the stored value, never store the sentinel\n        }\n        match out.iter_mut().find(|(sk, _)| sk == k) {\n            Some(slot) => slot.1 = v.clone(),\n            None => out.push((k.clone(), v.clone())),\n        }\n    }\n    if dest_changed {\n        for c in CREDENTIALS {\n            let declared = incoming.iter().any(|(k, _)| k == c);\n            let sentinel = matches!(\n                incoming.iter().find(|(k, _)| k == c).map(|(_, v)| v),\n                Some(Value::Str(s)) if s.starts_with(MASKED)\n            );\n            if !declared {\n                return Err(format!(\"destination changed; take an explicit position on {c}\"));\n            }\n            if sentinel {\n                return Err(format!(\"the original credential is only valid for the old address; re-fill {c}\"));\n            }\n        }\n    }\n    Ok(out)\n}\n"
                .to_string(),
            family: SecFamily::InputValidation,
        },

        // ══ Batch 422 (Plan 417 / Research 451, the security-tools sweep)  ══
        // ══ FIVE suggest-only InputValidation entries; original Rust      ══
        // ══ fixtures in fixtures/b422_sec_fixtures.rs, standalone-compiled ══
        // ══ AND executed (debug AND -O) BEFORE entry. AGPL sources are    ══
        // ══ transcription-only: the DECISION synthesized, never the code. ══

        // ── unicode-deception-trojan-source-identifiers (InputValidation; suggest-only) ──
        SecRule {
            rule_id: "unicode-deception-trojan-source-identifiers".to_string(),
            sec_concept: "a trust-decision identifier (tool registry key, skill id, exported \
symbol, prompt-token field) carrying non-ASCII deception content — RTL/directional \
overrides (U+202E/U+202D/U+2066–2069), invisible formatting (zero-width U+200B/C/D, soft \
hyphen U+00AD, CGJ U+034F, word joiner U+2060), homoglyph confusables (Cyrillic а U+0430 \
vs Latin a), or mixed scripts — renders as a different, innocent name while the BYTES \
naming the trusted surface belong to the attacker. The source's remediation law, verbatim \
at the pin (NVIDIA/SkillSpector @ 02894ec5, docs/B.3.2-mcp-tool-poisoning.md:154-155, \
Apache-2.0): 'Restrict identifiers to ASCII-only characters. Remove RTL overrides and \
invisible formatting from all fields.' — TWO clauses: the ASCII restriction for identifiers \
AND the ALL-FIELDS scan ('These are checked in all fields, not just identifiers', :139-140 \
— the same override in a shipped description/doc/prompt field is the identical deception \
surface; an identifier-only scanner misses it — the tamper arm). The homoglyph arm fires \
EVEN WHERE no confusables map has an entry: mixed-script detection exists to catch the \
map's blind spot (novel homoglyphs), confidence 0.85 (:127). ⛔ KINSHIPS: distinct-from \
`ascii-token-unicode-word-boundary-scan-miss` (B330 — the scanner's own \\b boundary \
SEMANTICS silently missing tokens; THIS is hidden DECEPTION CONTENT in a shipped name the \
human reader cannot see — the detector side vs the scanned-content side); distinct-from \
`luhn-validate-numeric-pii-candidates-before-redact` (detection precision at the redaction \
sink). REGIME: any surface where a name/string crosses a trust decision AND a human reads \
it — skill/tool registries, dependency manifests, code review of identifiers, prompt \
templates keyed by name. ANTI-REGIME: languages/surfaces that ALREADY refuse non-ASCII \
identifiers at the compiler (then the gate is redundant — but shipped text metadata and \
manifest fields remain in scope); display-only strings never crossing a trust decision. \
Rust shape: `name.chars().all(|c| c.is_ascii())` on trust-decision identifiers + the \
all-fields scan on shipped metadata — byte-level, never rendering-level. Suggest-only: \
WHICH fields are trust-decision surfaces is the harness's design. Detector: none at \
landing (the trust-decision co-residence a parse-only pass cannot bind — every string is \
a candidate). Fixture: `fixtures/b422_sec_fixtures.rs` F1 (the RTL-override arm — the \
name renders reversed but the byte scan refuses; the zero-width arm; the all-fields \
tamper arm — the identifier clean, the description carrying the override; the homoglyph \
arm — Cyrillic а caught by the non-ASCII gate where the eye fails). Batch 422 / Plan \
417 / Research 451 (NVIDIA/SkillSpector @ 02894ec5, Apache-2.0 — the pattern table \
:120-127, the remediation :154-155; the fixture is an original synthesis, \
standalone-compiled AND executed). FACE (Batch 556, tensorfold eb9ae81d — the \
DISPLAY half of the bidi/control-char law): an approval UI that renders the \
subject VERBATIM in a bounded scroll box makes what the operator READS differ \
from what they APPROVE — hidden control/bidi characters (\\u0000-0008/\\u000B-001F/\
\\u007F-009F/\\u200B-200F/\\u202A-202E/\\u2066-2069/\\uFEFF) re-order or erase the \
visible text between the human and the gate. The fix keeps the COMMAND \
unchanged and fixes the RENDER: controls/bidi shown as `[U+XXXX]` code-point \
escapes, blank-line runs collapsed to one `[+N blank lines]` marker, the \
command pane forced LTR — \"Display controls/bidi as code-point escapes and \
collapse blank-line padding; keep the command unchanged.\" (3 files +85/−8). \
THIS rule owns identifiers/source-code deception; the face is the \
approval-surface DISPLAY axis — compose, never merge."
                .to_string(),
            buggy_code: "/// NAIVE: the trust gate compares the NAME the caller typed — and a \n/// U+202E inside it renders as something else entirely while the BYTES \n/// key the registry.\npub struct Skill { pub name: String, pub docs: String }\n\npub fn register_skill(registry: &mut Vec<String>, skill: &Skill) {\n    // the name is trusted as typed and displayed as rendered\n    registry.push(skill.name.clone());\n}\n".to_string(),
            fixed_code: "/// FIXED: the identifier gate is BYTE-level ASCII-restricted and the \n/// scan covers the shipped text fields too (the all-fields law).\npub struct Skill { pub name: String, pub docs: String }\n\npub fn register_skill(registry: &mut Vec<String>, skill: &Skill) -> Result<(), String> {\n    let ascii_ok = |s: &str| s.chars().all(|c| c.is_ascii());\n    if !ascii_ok(&skill.name) {\n        return Err(format!(\"identifier {:?} carries non-ASCII deception content\", skill.name));\n    }\n    if !ascii_ok(&skill.docs) {\n        return Err(String::from(\"shipped metadata carries directional/invisible formatting\"));\n    }\n    registry.push(skill.name.clone());\n    Ok(())\n}\n".to_string(),
            family: SecFamily::InputValidation,
        },

        // ── nested-archive-unbounded-depth (InputValidation; suggest-only) ──
        SecRule {
            rule_id: "nested-archive-unbounded-depth".to_string(),
            sec_concept: "a recursive extractor over untrusted archive containers carries a DEPTH \
COUNTER through the recursion and refuses past a bounded cap with a TYPED error and a \
COUNTED metric — without it, a nesting bomb (a zip inside a gzip inside a zip, each stage \
inflating) recurses to stack exhaustion or unbounded work. THE THREE DECISION CLAUSES at \
the pin (trufflesecurity/trufflehog @ 23255461, pkg/handlers/archive.go, AGPL-3.0 — \
transcription-only): the counter rides EVERY recursion level (`openArchive(ctx, depth+1, …)` \
:100-107); the refusal is TYPED — `var ErrMaxDepthReached = errors.New(\"max archive depth \
reached\")` (:99) — not a silent skip; the refusal is COUNTED — `h.metrics.
incMaxArchiveDepthCount()` (:119, metrics.go:173-175). The cap itself is env-tunable through \
one choke point (`SetArchiveMaxDepth`, :34-36) with the source's own warning verbatim \
(:24-25): 'NOTE: This is a temporary workaround for |openArchive| incrementing depth twice \
per archive' — the counter must advance EXACTLY ONCE per level; a double-advance halves the \
real budget silently (the issue-2942 lesson, the tamper arm). ⛔ KINSHIPS: distinct-from \
`unbounded-read-into-vec` (B328 — the per-stage VOLUME cap on one read sink; THIS owns the \
RECURSION-DEPTH axis across stages — compose both on an extractor); distinct-from \
`request-amplification-guard-before-expensive-path` (B374 — the caller-driven per-unit \
pre-path refusal; THIS is self-amplification through payload STRUCTURE, the depth is in \
the bytes not the request); `untrusted-archive-extract-paths` (B328) owns the NAME-ESCAPE \
axis of the same sink — compose (its symlink-wave note is this class's positive instance). \
Class provenance: ClamAV's MaxRecursion/MaxFiles (Research 451 source 2). REGIME: \
decompress→extract loops over untrusted payloads (upload scanners, supply-chain \
inspectors, backup restore); ANTI-REGIME: flat single-stage extractors (no recursion — \
depth 1 is fine); trusted internal archives. Rust shape: `fn extract(payload, depth: usize)` \
+ `if depth >= MAX_DEPTH { metrics.inc(); return Err(ExtractError::MaxDepthReached) }` + \
the recursion passing `depth + 1` exactly once. Suggest-only: the cap value and the metric \
naming are the extractor's design. Detector: none at landing (the recursion shape + \
untrusted-entry co-residence needs cross-fn flow a parse-only pass cannot bind). Fixture: \
`fixtures/b422_sec_fixtures.rs` F2 (the nesting-bomb arm — 50-deep nest refused at cap 10 \
with the counted metric; the flat anti-regime arm; the clean-nesting arm; the \
double-increment tamper arm — the +2 advance skips depth 1's budget slot). Batch 422 / \
Plan 417 / Research 451 (trufflehog @ 23255461, AGPL-3.0, transcription-only — the \
fixture is an original synthesis, standalone-compiled AND executed). THIN RIDER \
(Batch 474 T2 / Plan 452 / Research 486 face 15b — PcificLtd/perence @ \
72e5739f161b5900a9305ee667d2bcfee42be761, MIT, crates/qwen4-server/src/json_grammar.rs \
:15-17, verified at the pin): the same bounded-compile triad over an UNTRUSTED SCHEMA \
compiler, not an archive extractor — `const MAX_COMPILE_DEPTH: usize = 12; const \
MAX_COMPILE_NODES: usize = 2_048; const MAX_ACTIVE_BRANCHES: usize = 64;` — a grammar \
schema arriving from a client compiles under a depth/node/branch ceiling so a hostile \
JSON Schema cannot blow the automaton build; the class this rule names (a structural \
budget with a typed refusal, counted where it fires) on a second sink. Count-neutral, \
notes-only — never a separate rule. Plan 452 T2.3 / Research 486 face 15b. Batch 474 \
T2 rider."
                .to_string(),
            buggy_code: "/// NAIVE: the extractor recurses into nested containers with NO depth \n/// counter — a nesting bomb recurses to exhaustion.\nenum Payload { File, Container(Vec<Payload>) }\n\nfn extract(payload: &Payload, out: &mut Vec<String>) {\n    match payload {\n        Payload::File => out.push(String::from(\"file\")),\n        Payload::Container(items) => {\n            for item in items {\n                extract(item, out); // depth unbounded\n            }\n        }\n    }\n}\n".to_string(),
            fixed_code: "/// FIXED: the depth counter rides every level; past the cap a TYPED \n/// refusal fires and the metric counts it (never silent).\nenum Payload { File, Container(Vec<Payload>) }\nenum ExtractError { MaxDepthReached }\n\nconst MAX_DEPTH: usize = 10;\n\nfn extract(\n    payload: &Payload,\n    depth: usize,\n    out: &mut Vec<String>,\n    max_depth_refusals: &mut u64,\n) -> Result<(), ExtractError> {\n    if depth >= MAX_DEPTH {\n        *max_depth_refusals += 1;\n        return Err(ExtractError::MaxDepthReached);\n    }\n    match payload {\n        Payload::File => {\n            out.push(String::from(\"file\"));\n            Ok(())\n        }\n        Payload::Container(items) => {\n            for item in items {\n                extract(item, depth + 1, out, max_depth_refusals)?;\n            }\n            Ok(())\n        }\n    }\n}\n".to_string(),
            family: SecFamily::InputValidation,
        },

        // ── consent-digest-bound-approval (InputValidation; suggest-only) ──
        SecRule {
            rule_id: "consent-digest-bound-approval".to_string(),
            sec_concept: "an agent-initiated material upload (source bundle, dataset, snapshot) gated \
on human review binds the consent to the REVIEWED CONTENT's digest: review produces a digest, \
the approval call takes the digest, and a snapshot that drifted since review REFUSES — a \
blanket consent flag stamps ONLY the invocation's own snapshot, never a portable grant. THE \
LAW at the pin (usestrix/strix @ 9ed84f99, AGENTS.md:44-52, Apache-2.0; implementation \
verified in-source at source_scan.py:206-222): review `--dry-run --show-files` captures \
`source.archive_sha256`, the rerun carries the SAME selection flags plus \
`--approve-sha256 HASH`, and verbatim (:52) 'A changed snapshot is rejected' — \
_validate_source_digest_approval refuses a fullmatch-hex digest whose archive_sha256 \
drifted, and 'use --yes only for a deliberate one-shot approval of the snapshot built by \
that invocation' (:175). The digest is format-checked BEFORE any compare (64 hex, :209-211 — \
the malformed arm refuses first). ⛔ KINSHIPS: distinct-from \
`untrusted-download-verify-then-atomic-install` (B345 — the DOWNLOAD twin: verify-then-install \
for INBOUND bytes; THIS is the UPLOAD twin: consent-bound-to-reviewed-digest for OUTBOUND \
material an agent ships — adjudicate both directions in-rule, the directions are the two \
sides of the verify-bind genus); distinct-from `callable-naming-wire-fields-refused-not-dropped` \
(B374 — the false-consent surface is naming; THIS binds consent to content); kin \
`credential-rebind-partial-update-explicit-position` (B420 — the explicit-position law when \
a state changes; the digest IS the explicit position on the reviewed bytes). REGIME: \
agent/CI handoffs where automation ships material for human review between steps — upload \
gates, deploy snapshots, PR payload bundles. ANTI-REGIME: interactive single-step approvals \
(review and act are one human action — nothing drifts between them); machine-internal \
calls with no review step. Rust shape: `approve(snapshot, digest: Option<&str>, blanket: bool)` \
— digest format-checked, then compared, drift = typed refusal; the blanket flag resolves \
only THIS invocation's snapshot. Suggest-only: which artifacts need review-binding is the \
harness's design. Detector: none at landing (the review-then-approve two-step co-residence \
is cross-fn flow). Fixture: `fixtures/b422_sec_fixtures.rs` F3 (the drift arm — the same \
digest against changed bytes refuses; the blanket-flag arm — invocation-scoped by \
construction; the bound-handoff arm — same bytes plus digest accepted; the malformed arm \
— non-64-hex refuses before compare). Batch 422 / Plan 417 / Research 451 (strix @ \
9ed84f99, Apache-2.0 — AGENTS.md:44-52 + source_scan.py:206-222 verified in-source at \
T0, closing the verdict's owed-quote caveat; the fixture is an original synthesis, \
standalone-compiled AND executed)."
                .to_string(),
            buggy_code: "/// NAIVE: the approval is a blanket flag — whatever bytes this run \n/// happens to carry, the human approved the IDEA of uploading.\npub struct Bundle { pub bytes: Vec<u8> }\n\npub fn ship(bundle: &Bundle, blanket_approved: bool) -> Result<(), String> {\n    if blanket_approved {\n        // no digest, no binding: these bytes were never shown to anyone\n        return upload(&bundle.bytes);\n    }\n    Err(String::from(\"needs approval\"))\n}\n\nfn upload(_: &[u8]) -> Result<(), String> { Ok(()) }\n".to_string(),
            fixed_code: "/// FIXED: the consent binds to the reviewed digest — drift refuses, \n/// and the blanket flag covers ONLY this invocation's snapshot.\npub struct Bundle { pub sha256: [u8; 32], pub bytes: Vec<u8> }\n\npub fn ship(bundle: &Bundle, approve_digest: Option<&str>, blanket_yes: bool) -> Result<(), String> {\n    let hex = |b: &[u8]| b.iter().map(|x| format!(\"{x:02x\")).collect::<String>();\n    if let Some(d) = approve_digest {\n        if d.len() != 64 || !d.chars().all(|c| c.is_ascii_hexdigit()) {\n            return Err(String::from(\"approve digest must be 64 hex characters\"));\n        }\n        if hex(&bundle.sha256) != d.to_lowercase() {\n            return Err(String::from(\"snapshot drifted since review; review a fresh dry-run\"));\n        }\n        return upload(&bundle.bytes);\n    }\n    if blanket_yes {\n        // one-shot: THESE bytes only — nothing portable to a later run\n        return upload(&bundle.bytes);\n    }\n    Err(String::from(\"review with --dry-run, then rerun with the digest\"))\n}\n\nfn upload(_: &[u8]) -> Result<(), String> { Ok(()) }\n".to_string(),
            family: SecFamily::InputValidation,
        },

        // ── static-handler-serves-dotfiles (InputValidation; suggest-only) ──
        SecRule {
            rule_id: "static-handler-serves-dotfiles".to_string(),
            sec_concept: "a static file handler resolves REQUEST PATHS onto the filesystem, and \
matching only the FINAL component lets a hidden component anywhere in the path serve \
(dot-prefixed files: `.git/config`, `.env`, `.htpasswd`) — the check is PER-COMPONENT, \
refusing every dot-prefixed component with the `.well-known` exemption as the one \
legitimate dot-directory. Class attested by the source's own template surface \
(projectdiscovery/nuclei @ 12d12a40, MIT — 'Secret files or data exposure | Sensitive \
File Disclosure' in the README template table; the detection-side YAML itself is the \
scanner lane, the fix-space is the handler law). ⛔ KINSHIPS: distinct-from \
`path-join-escape` (B328 — the caller-path TRAVERSAL surface, `..` components escaping \
the root; THIS owns the HIDDEN-COMPONENT surface — `..` is deliberately NOT classified \
here, the two fixtures disagree by construction so each stays sharp); distinct-from \
`sqlite-store-path-nofollow-parent-resolve` (B415 — the OPEN-FLAG integrity axis on one \
store path; THIS is the request-routing surface over many paths); distinct-from \
`untrusted-archive-extract-paths` (the member-name escape at extraction). REGIME: any \
static-serving fn resolving untrusted request paths (dev servers, artifact browsers, \
file panels, `http.FileServer` rewrites). ANTI-REGIME: APIs addressing files by id/token \
(never a path); fully dynamic handlers with no filesystem mapping. Rust shape: split the \
path into components and refuse ANY component starting with `.` except the literal \
`.well-known` — component-wise, never a suffix/contains test on the joined string (the \
gate caught exactly that arm defect pre-entry: a final-component-only check served \
`.git/config` because `config` is clean). Suggest-only: the exemption set is the \
handler's design. Detector: none at landing (the request-path-to-filesystem co-residence \
is the router's shape). Fixture: `fixtures/b422_sec_fixtures.rs` F4 (the dotfile arm — \
`/.git/config` and `/app/.env` refused; the `.well-known` arm; the clean arm; the \
traversal-distinguish arm — `..` classified NotFound, never HiddenComponent). Batch 422 \
/ Plan 417 / Research 451 (nuclei @ 12d12a40, MIT; the fixture is an original \
synthesis, standalone-compiled AND executed)."
                .to_string(),
            buggy_code: "/// NAIVE: the hidden-file check tests only the FINAL component — \n/// .git/config slides through because config is clean.\npub fn serve(requested: &str) -> Result<String, String> {\n    let last = requested.rsplit('/').next().unwrap_or(requested);\n    if last.starts_with('.') {\n        return Err(format!(\"hidden file refused: {last}\"));\n    }\n    Ok(format!(\"served {requested}\"))\n}\n".to_string(),
            fixed_code: "/// FIXED: per-component law — ANY dot-prefixed component refuses \n/// (.well-known is the one legitimate dot-directory); the component scan \n/// runs before any filesystem resolution.\npub fn serve(requested: &str) -> Result<String, String> {\n    for comp in requested.split('/').filter(|c| !c.is_empty()) {\n        if comp.starts_with('.') && comp != \".well-known\" {\n            return Err(format!(\"hidden path component refused: {comp}\"));\n        }\n    }\n    Ok(format!(\"served {requested}\"))\n}\n".to_string(),
            family: SecFamily::InputValidation,
        },

        // ── probe-unknown-tri-state (InputValidation; suggest-only) ──
        SecRule {
            rule_id: "probe-unknown-tri-state".to_string(),
            sec_concept: "an external verification probe (live API check, upstream validator, remote \
reachability) has THREE outcomes — Confirmed, Refused, Unknown — and folding the probe's \
return to bool ERASES Unknown: an API outage, a timeout, or a malformed response lands in \
the same arm as a real negative, so a probe OUTAGE silently clears a security decision. \
The taxonomy law at the pin (trufflesecurity/trufflehog @ 23255461, README verification \
taxonomy, AGPL-3.0 — transcription-only): every detector's live verifier is a fallible \
probe whose outcome set is verified / unverified / unknown — the third state is a FIRST-CLASS \
outcome the consumer must SURFACE (count, report, retry-with-backoff), never fold. The \
consumer law: act only on Confirmed; Refused refuses; Unknown fails closed AND LOUD — \
recorded, named, retried elsewhere — the decision is REFUSED, never guessed. ⛔ KINSHIPS: \
distinct-from `capacity-exceeded-silent-fallback-not-refusal` (B330 — the silent-FALLBACK \
axis: an overload substituting a default; THIS is the result-TYPE collapse — a tri-state \
world flattened to two arms so the third outcome cannot be named); distinct-from \
`jwt-insecure-validation-flags` (the verification-SKIP axis; THIS keeps verification but \
bounds what its failure modes can mean); kin `llm-gate-closed-schema-decision-in-code` \
(B420 — the typed yes|no|unknown gate vocabulary is the SAME tri-state at the judge seam, \
compose); kin `metric-after-normalizer-measures-the-normalizer` (B399 — the probe's own \
failure polluting the signal). REGIME: any consumer of an external probe whose negative \
clears a security decision — secret validators, cert checkers, allowlist pings, health \
gates. ANTI-REGIME: probes whose two outcomes genuinely exhaust the world (local pure \
functions); consumers where Unknown and Refused legally share one handling (rare — if \
truly equivalent, write THAT down at the site). Rust shape: `enum Probe { Confirmed, \
Refused, Unknown }` + the consumer match that acts only on Confirmed and surfaces Unknown. \
Suggest-only: the outcome vocabulary is the probe's design. Detector: none at landing \
(vocabulary-gated — a bool-returning fn whose body consults a fallible external call; \
the `bool::from(probe)` erasure is one `matches!` away from correct, deferred). Fixture: \
`fixtures/b422_sec_fixtures.rs` F5 (the collapse arm — an outage reads as \"not valid\" \
identically to a refusal; the tri-state arm — Unknown distinct; the confirmed arm; the \
refuse arm — a real negative never touches Unknown paths; the consumer arm — Unknown \
fails closed AND is surfaced). Batch 422 / Plan 417 / Research 451 (trufflehog @ \
23255461, AGPL-3.0, transcription-only — the fixture is an original synthesis, \
standalone-compiled AND executed). POSITIVE-INSTANCE FACE (Batch 489, Plan 468 / Research 501, count-neutral — \
0xtlt/forge @ dd88c427c389355f21372f0a737e8c94f149fd22, MIT OR Apache-2.0, #1016 0d3d91a7 \
verified at the pin): a build cache's health probe whose OWN negative arm decides it — `forge \
store s3 check` HEADs a synthetic missing key to confirm S3 answers 404 (not 403) for absent cache \
objects; a 2xx means the probe key EXISTS, so HEAD cannot tell a miss from a hit — the commit \
verbatim 'the command printed `missing-key      ok (HTTP 200)` and exited 0', fixed to warn \
'the probe key exists, so cache misses cannot be told from hits' and exit 1 (front.rs \
:5668-5673). The probe's indeterminate answer is surfaced and fails closed — never folded into \
the confirmed arm. RE-DERIVATION FACE (Batch 512, Plan 488 / Research 516, count-neutral — rebasedinc/subrosa @ 02146cb950750e4c58e775708b0b5304ec02d020 v0.2.0 Apache-2.0, verified at the pin): a publish whose SEND ended with no answer that proves its outcome persists the uncertainty as a typed step (`Step::Sent` — 'The send ended with no answer that proves its outcome: the index proves it next.', src/store/mod.rs:1280) and re-derives the verdict from an AUTHORITATIVE OBSERVABLE instead of re-asking the peer: the public registry index is queried (`api.home.indexed(...)`, src/ops/publish.rs:287); listed → Published, not listed in the wait → Unknown with SR7011 + the idempotency help 'run `sr publish` again: it checks the index first, so it never publishes twice'; the receipt persists Checked→Sent→Published/Unknown so every retry starts from the recorded step. The third arm here doesn't just fail loud — it carries a RE-DERIVATION PATH through an observable neither side controls. FACE (Batch 621, Plan 612 / Research 616, count-neutral — the DEFAULT-VERDICT instance, 0xtlt/forge v0.2.4 @ 8df6d5b6, #1602, quotes byte-verified at the pin by the research reader lanes): the probe's verdict enumeration gains a DEFAULT arm — Unproven IS the legitimate default verdict, verbatim (wrapper.rs:8720) 'No proof either way: not armed, a wrong token, no `clean` line' — and it REFUSES the shared store; the verdict JOINS the key (a store entry minted under Unproven is distinct from one minted under Confirmed); the report RESETS before any re-run so a stale verdict cannot leak across runs. ADJUDICATION: the host owns the tri-state TAXONOMY and the fold-to-bool hazard; the face adds the default-arm discipline — the third state is not only surfaced, it is the honest STARTING value and a key member, and report state never survives a re-run. Compose. (Face-not-rule per the plan-612 ± pre-registration: the refused-unit-local-reuse half's falsifier was not run; the face records the decision content.) Plan 612 / Research 616 / Batch 621. FACE (Batch 622, Plan 614 / Research 618, count-neutral — the SILENT-SWALLOW COST instance, HKV HorizonKV @ `29b30469a6405ccbc18466fe9efe968bd89a033c`, MIT, quotes verified at the pin): the capability probe wrapped in a bare `except Exception: pass` — `_enable_nocache` (l4_archive.py:48-52 / qwen4_hkv.py:59-63, `fcntl(fd, F_NOCACHE, 1)` inside try/except-pass) and the `_ensure_nofile` twins (l4_archive.py:34-45; qwen4_hkv.py:45 `_ensure_nofile` — NOT `_ensure_nofile_limit`, the review's name correction) swallow the rlimit probe the same way — so a refused capability silently disables the page-cache bypass the system's flat host-RAM claim is built on: the probe's UNKNOWN folds into OK, the exact bool-erasure hazard this rule owns, made concrete on an I/O policy surface. The CONTRAST arm rides beside it: the same repo's sitecustomize auto-attach PRINTS a typed stderr warning on failure (`[HorizonKV] Warning: skipped auto-attach`, sitecustomize.py:119-121) — the third state surfaced — while that same file's silent `pass` sites (:50-51 the module load, :92-93 the remapping registrations) are the silent class the face names. Compose, never merge: the host owns the taxonomy and the fold hazard; the face adds the io-policy instance and the in-repo contrast."
                .to_string(),
            buggy_code: "/// NAIVE: the verifier's tri-state folded to bool — an API outage \n/// lands in the same arm as a real negative and silently clears the gate.\npub fn key_is_valid(key: &str) -> bool {\n    match probe_live_api(key) {\n        ProbeReply::Valid => true,\n        ProbeReply::Invalid => false,\n        ProbeReply::ApiError => false, // the outage IS the verdict — folded\n    }\n}\n\nenum ProbeReply { Valid, Invalid, ApiError }\n\nfn probe_live_api(_: &str) -> ProbeReply {\n    ProbeReply::ApiError // today the probe is down\n}\n\npub fn admit(key: &str) -> bool {\n    key_is_valid(key) // the outage cleared admission silently\n}\n".to_string(),
            fixed_code: "/// FIXED: Unknown is its own value; the consumer fails closed AND \n/// LOUD — surfaced, counted, never folded into Refused.\npub fn key_verdict(key: &str, surfaced: &mut Vec<String>) -> Verdict {\n    match probe_live_api(key) {\n        ProbeReply::Valid => Verdict::Confirmed,\n        ProbeReply::Invalid => Verdict::Refused,\n        ProbeReply::ApiError => {\n            surfaced.push(format!(\"probe outage on {key}; admission refused as UNKNOWN\"));\n            Verdict::Unknown\n        }\n    }\n}\n\n#[derive(Debug, PartialEq)]\npub enum Verdict { Confirmed, Refused, Unknown }\n\nenum ProbeReply { Valid, Invalid, ApiError }\n\nfn probe_live_api(_: &str) -> ProbeReply {\n    ProbeReply::ApiError // today the probe is down\n}\n\npub fn admit(key: &str, surfaced: &mut Vec<String>) -> bool {\n    key_verdict(key, surfaced) == Verdict::Confirmed // ONLY Confirmed admits\n}\n".to_string(),
            family: SecFamily::InputValidation,
        },

        // ══ Batch 423 (Plan 417 tranche B / Research 451, the             ══
        // ══ security-tools sweep's contestables): FOUR suggest-only       ══
        // ══ InputValidation rules survive the pre-named drop paths; the   ══
        // ══ drops recorded in the plan. Fixtures in                       ══
        // ══ fixtures/b423_sec_fixtures.rs, standalone-compiled AND        ══
        // ══ executed (debug AND -O) BEFORE entry. AGPL/LGPL sources are   ══
        // ══ transcription-only: the DECISION synthesized, never the code. ══

        // ── wholesale-env-harvest-to-egress (InputValidation; suggest-only) ──
        SecRule {
            rule_id: "wholesale-env-harvest-to-egress".to_string(),
            sec_concept: "a request payload built by ENUMERATING the whole environment — env::vars()/\
vars_os() walked into one outbound serialization — ships every secret the process holds \
(AWS keys, tokens, DB passwords) to whatever destination the request names, whether or not \
any single var was wanted. THE SEVERITY SPLIT IS THE SOURCE'S OWN LAW, verbatim at the pin \
(NVIDIA/SkillSpector @ 02894ec5, README E2 table, Apache-2.0): 'Enumerating, copying, or \
searching environment data to collect secrets. A copy traced only to a child process's \
`env=` is reported LOW' — the child-env HANDOFF carve-out (a spawned child's private \
environment is normal plumbing, its payload stays process-private) is decision content; the \
class is ENUMERATION payload-mass, never a named lookup. ⛔ KINSHIPS, both directions: \
`credential-material-in-command-argv` (B342 — owns ONE credential on a COMMAND line, the \
transport/EXPOSURE axis; THIS owns the enumerated PAYLOAD-MASS axis — the difference is \
walk-all vs fetch-one, and one secret by name is never this class); \
`unvalidated-egress-url` (B342 — owns the URL-CHOICE axis; THIS composes: the harvest fills \
the body, the egress rule governs where it goes); `quantum-vulnerable-primitive-selection` \
(CryptoHygiene, distinct); the harvest-now-decrypt-later prose (CryptoHygiene) is the \
retention threat, not this collection surface. REGIME: any handler serializing process state \
for outbound transport (telemetry, crash reports, 'debug snapshots', support bundles) — the \
convenient helpers make the harvest one line. ANTI-REGIME: named lookups (`std::env::var(\"K\")`) \
—even for secrets (the argv rule's class); child-process env handoffs (the LOW carve); \
allowlisted enumerations that genuinely ship only configuration (a filter naming ONE safe var \
while the rest ride the payload is the tamper arm — the fig-leaf harvest). Rust shape: \
`env::vars()`/`vars_os()` iterated into a request body — the detector keys the \
enum-into-serialize flow (none at landing: the payload-assembly co-residence a parse-only \
pass cannot bind). Suggest-only: WHICH vars may ship is the harness's design. Fixture: \
`fixtures/b423_sec_fixtures.rs` F1 (the enumeration arm; the named-lookup arm; the child-env \
carve arm; the allowlist-fig-leaf tamper arm). Batch 423 / Plan 417 tranche B / Research 451 \
(NVIDIA/SkillSpector @ 02894ec5, Apache-2.0 — the E2 row quoted byte-exact at the pin; the \
fixture is an original synthesis, standalone-compiled AND executed)."
                .to_string(),
            buggy_code: "/// NAIVE: the support bundle walks the whole environment into the \n/// outbound report — every secret the process holds rides along.\npub fn build_support_bundle() -> String {\n    let env_dump: Vec<String> = std::env::vars()\n        .map(|(k, v)| format!(\"{k}={v}\"))\n        .collect();\n    format!(\"support bundle: diagnostics + {}\", env_dump.join(\";\"))\n}\n".to_string(),
            fixed_code: "/// FIXED: an explicit allowlist of configuration keys; secrets are \n/// never enumerated — one var at a time, by name, at the use site.\npub fn build_support_bundle() -> String {\n    const SAFE_KEYS: [&str; 3] = [\"RUST_LOG\", \"CI\", \"TERM\"];\n    let env_dump: Vec<String> = SAFE_KEYS\n        .iter()\n        .filter_map(|k| std::env::var(k).ok().map(|v| format!(\"{k}={v}\")))\n        .collect();\n    format!(\"support bundle: diagnostics + {}\", env_dump.join(\";\"))\n}\n".to_string(),
            family: SecFamily::InputValidation,
        },

        // ── predictable-temp-dir-security-operation (InputValidation; suggest-only) ──
        SecRule {
            rule_id: "predictable-temp-dir-security-operation".to_string(),
            sec_concept: "a security-relevant artifact (token cache, key material, credential file, \
lock over a privileged operation) written into a SHARED temp directory under a FIXED or \
predictable name can be pre-created, symlinked, or raced by any local user between the check \
and the use — the std temp_dir doc's own law, quoted in the source rule verbatim (semgrep \
rust/lang/security/temp-dir.yml @ a5ad1714, LGPL-2.1 + Semgrep Rules License — \
transcription-only): 'The temporary directory may be shared among users, or between processes \
with different privileges; thus, the creation of any files or directories in the temporary \
directory must use a secure method to create a uniquely named file.' THE FIX IS THE PAIR: a \
unique name (pid + entropy salt — uniqueness the attacker cannot predict) AND `create_new` \
(O_EXCL — creation REFUSES an existing path, so a planted file is never adopted); either \
half alone loses (unique-but-created-plain still truncates a raced path; exclusive-but-\
predictable still refuses everything after the first run's orphan). ⛔ KINSHIPS: \
`secret-file-create-without-0600` owns the PERMISSIONS axis (0600 on the created file; THIS \
owns the NAME-PREDICTABILITY + EXCLUSIVITY axis — compose: a secure artifact needs both); \
`shared_temp_path_gate`/`shared_temp_path_fix` are this workspace's own TEST-side gates (the \
same class from a THIRD independent source — semgrep ships it as a community Rust rule — \
corroboration, cited never landed); `predictable-rng-for-secret-material` (CryptoHygiene) \
owns the SECRET-VALUE axis (guessable contents; THIS owns the guessable PATH). REGIME: \
multi-user shared /tmp; ANTI-REGIME: per-user temp roots the attacker cannot write (TMPDIR \
owned by the user); non-security artifacts where a collision is a nuisance, not a takeover. \
Rust shape: `create_new` on a pid/entropy-salted name — never `File::create` on a fixed \
path, never check-then-create (the window IS the bug — the tamper arm). Suggest-only: the \
salt source and the naming scheme are the harness's design. Detector: none at landing (the \
security-relevance of the artifact's CONTENT a parse-only pass cannot classify — every \
temp write is a candidate). Fixture: `fixtures/b423_sec_fixtures.rs` F2 (the attacker-\
pre-creates arm; the unique-exclusive arm — distinct salts never collide, the planted path \
refuses; the per-user anti-regime arm; the check-then-create tamper arm). Batch 423 / Plan \
417 tranche B / Research 451 (semgrep-rules @ a5ad1714, the temp-dir.yml rule message \
quoted; the fixture is an original synthesis, standalone-compiled AND executed). \
FACE (Batch 556, tensorfold c6e6f67f — the OWNED-PATH + EXCLUSIVE-0600 arm, the \
temp-file family's second instance beside entries_56/entries_70): a cache \
writer's temp posture hardened WHOLE — \"getCacheDir fell back to world-shared \
/tmp/vulkan_tf on POSIX and the current working directory on Windows, created \
directories mode 0755 without checking ownership, and cache writers opened \
predictable *.tmp.<pid> files with O_CREAT|O_TRUNC mode 0644 (following \
symlinks)\" → the per-user root REFUSES (error.NoHomeDir) when unconfigured, new \
directories mode 0700 with effective-UID ownership verified on open, temp files \
created exclusively O_EXCL|O_NOFOLLOW (CREATE_NEW on Windows) at mode 0600 and \
atomically renamed, the loader re-verifying directory + non-symlink-file \
ownership before reading. The unique+exclusive PAIR law above is owned; the face \
adds the drop-the-shared-fallback clause (no per-user root ⇒ typed refusal, \
never a world-shared fallback) and the ownership-verify-at-both-ends clause."
                .to_string(),
            buggy_code: "/// NAIVE: the token cache lands in the shared temp dir under a \n/// fixed name — any local user pre-creates or races it.\npub fn write_token_cache(token: &str) -> std::io::Result<()> {\n    let path = std::env::temp_dir().join(\"token_cache.tmp\");\n    std::fs::write(path, token)\n}\n".to_string(),
            fixed_code: "/// FIXED: unique name (pid + entropy salt) + create_new — the \n/// attacker cannot predict the path, and a planted path REFUSES rather \n/// than being adopted.\npub fn write_token_cache(token: &str, salt: u64) -> std::io::Result<std::path::PathBuf> {\n    let name = format!(\"token_cache_{}_{}.tmp\", std::process::id(), salt);\n    let path = std::env::temp_dir().join(name);\n    // create_new = O_EXCL: the atomic check+create, no TOCTOU window\n    let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(&path)?;\n    use std::io::Write;\n    f.write_all(token.as_bytes())?;\n    Ok(path)\n}\n".to_string(),
            family: SecFamily::InputValidation,
        },

        // ── ambiguous-outcome-staging-retention (InputValidation; suggest-only) ──
        SecRule {
            rule_id: "ambiguous-outcome-staging-retention".to_string(),
            sec_concept: "a staged remote artifact (uploaded bundle, queued request, pending write) whose \
consuming operation launched AMBIGUOUSLY — network error, 5xx, malformed success response, \
interruption — must be RETAINED with a typed unknown outcome and a reconcile path, never \
deleted on a maybe and never retried blind: the source's law, verbatim at the pin \
(usestrix/strix @ 9ed84f99, AGENTS.md + source_scan.py handle_response_failure, Apache-2.0): \
'A staged upload is deleted after a definitive rejection, but retained when a network error, \
`5xx`, malformed success response, or interruption leaves the scan launch ambiguous… JSON \
reports its `upload_id` with `launch_outcome_unknown: true`, or with `cleanup_unknown: true` \
when automatic deletion cannot be confirmed. Check `scans list` before retrying; if no scan \
is linked, run `uploads delete UPLOAD_ID`.' THREE clauses: cleanup only on DEFINITIVE \
outcomes; ambiguity RETAINS + names the artifact (`upload_retained` + `cleanup_unknown` in \
the payload, :314-316); the reconcile path is the retry's prerequisite (blind retry after an \
ambiguous launch duplicates the staged artifact — the tamper arm; the idempotency key is the \
source's own answer, `_attach_idempotency_recovery`). ⛔ KINSHIPS: kin \
`agent-child-unsandboxed-account-authority` (B393) — its REMOTE-STATUS-STANDIN face owns the \
EXEC-sink cousin (a stub that reads as success must be killed; the don't-let-ambiguity-read-\
as-a-verdict genus); THIS owns the CLEANUP/STAGING side (what happens to the staged artifact \
when the outcome is unknown — adjudicate in-rule, the faces compose); distinct-from \
`capacity-exceeded-silent-fallback-not-refusal` (B330 — the silent substitution axis; THIS \
RETAINS and names, the opposite of silent); kin `probe-unknown-tri-state` (Batch 422 — the \
tri-state OUTCOME vocabulary is the same honest-unknown contract at the probe seam, \
compose); distinct-from `consent-digest-bound-approval` (Batch 422 — the approval binding vs \
the retention binding, both name their artifact). REGIME: any multi-step remote flow with a \
staged artifact between steps (upload→launch, stage→commit, queue→execute). ANTI-REGIME: \
single-shot operations with nothing staged; flows where the artifact is free to recreate \
(no cost, no orphan risk). Rust shape: `handle_launch(outcome)` — DefinitiveRejection \
deletes, Ambiguous retains + returns the reconcile note; the retry path MUST reconcile \
first. Suggest-only: the reconcile vocabulary is the harness's design. Detector: none at \
landing (the staged-artifact lifetime across calls a parse-only pass cannot bind). Fixture: \
`fixtures/b423_sec_fixtures.rs` F3 (the definitive arm; the ambiguous-retained arm naming \
the id; the blind-retry tamper arm — the duplicate; the idempotent-reconcile arm). Batch \
423 / Plan 417 tranche B / Research 451 (strix @ 9ed84f99, Apache-2.0 — AGENTS.md + \
source_scan.py:102-125 quoted at the pin; the fixture is an original synthesis, \
standalone-compiled AND executed)."
                .to_string(),
            buggy_code: "/// NAIVE: every failure path deletes the staged upload — a 5xx \n/// (ambiguous: did the launch happen?) deletes it too, and a blind \n/// retry orphans the first artifact.\npub async fn launch(upload_id: &str) -> Result<(), String> {\n    match try_launch(upload_id).await {\n        Ok(()) => Ok(()),\n        Err(e) => {\n            delete_upload(upload_id).await; // WRONG: the launch may have SUCCEEDED server-side\n            Err(e.to_string())\n        }\n    }\n}\n".to_string(),
            fixed_code: "/// FIXED: definitive rejection deletes; ambiguity RETAINS the \n/// staged upload, names it in the typed payload, and the retry \n/// reconciles BEFORE re-launching.\npub async fn launch(upload_id: &str) -> Result<LaunchOutcome, String> {\n    match try_launch(upload_id).await {\n        Ok(()) => Ok(LaunchOutcome::DefinitiveAccept),\n        Err(e) if e.is_definitive_rejection() => {\n            delete_upload(upload_id).await;\n            Ok(LaunchOutcome::DefinitiveRejection)\n        }\n        Err(e) => {\n            // ambiguous: network error / 5xx / malformed success / interrupt —\n            // RETAIN + name + reconcile (never delete on a maybe)\n            Err(format!(\n                \"{e}; upload {upload_id} retained (launch_outcome_unknown) — reconcile with uploads delete {upload_id} before retrying\"\n            ))\n        }\n    }\n}\n\npub enum LaunchOutcome { DefinitiveAccept, DefinitiveRejection }\n".to_string(),
            family: SecFamily::InputValidation,
        },

        // ── auth-header-not-marked-sensitive (InputValidation; suggest-only) ──
        SecRule {
            rule_id: "auth-header-not-marked-sensitive".to_string(),
            sec_concept: "an Authorization/credential header value built into an HTTP client's header \
map without `set_sensitive(true)` before insertion rides every debug/trace/log form of that \
map verbatim — the credential leaks to any log line, error dump, or span record that renders \
the headers. The source rule (semgrep rust reqwest-set-sensitive.yml @ a5ad1714, LGPL-2.1 + \
Semgrep Rules License — transcription-only) pins the reqwest shape: HeaderValue::from_static \
into HeaderMap::insert WITHOUT the set_sensitive call — the flag exists precisely so the \
client's Debug/Trace impls redact the value. THE ORDERING IS THE TAMPER ARM: marking AFTER \
insert covers nothing (the map stores its own copy taken at insert; the caller's late flag \
never reaches it) — set_sensitive must precede the insert on THE value that is inserted. ⛔ \
KINSHIPS: distinct-from `credential-material-in-command-argv` (B342 — credentials on a \
COMMAND line's argv, the process-listing exposure axis; THIS is the log-rendering exposure \
axis of an HTTP header); kin `secret-key-without-zeroize` (B327 — the memory-hygiene axis, \
compose: sensitive + zeroized covers log AND swap); kin `redaction-audit-hit-carries-raw-match` \
(B330 — the audit-emission face of the same leak genus, different surface). REGIME: any \
HTTP client assembling credential headers (Authorization, Proxy-Authorization, cookie \
values, API-key headers). ANTI-REGIME: non-credential headers (marking everything defeats \
the signal); clients whose header maps have no log rendering (still cheap to mark). Rust \
shape: `let mut v = HeaderValue::from_static(...); v.set_sensitive(); map.insert(name, v)` \
— the flag before the clone. Suggest-only: which headers are credential-bearing is the \
harness's design. Detector: none at landing (the set-sensitive-after-insert ordering needs \
the insert-site pairing a parse-only pass cannot bind). Fixture: `fixtures/b423_sec_fixtures.rs` \
F4 (the leak arm — the value rides the log form; the marked arm — redacted; the late-marking \
tamper arm — the stored clone unaffected; the clean arm). Batch 423 / Plan 417 tranche B / \
Research 451 (semgrep-rules @ a5ad1714, the reqwest-set-sensitive.yml pattern pair quoted; \
the fixture is an original synthesis, standalone-compiled AND executed)."
                .to_string(),
            buggy_code: "/// NAIVE: the credential header built and inserted without the \n/// sensitive flag — every log form of the map carries it verbatim.\npub fn authed_client(token: &str) -> HeaderMap {\n    let mut headers = HeaderMap::new();\n    let value = HeaderValue::from_static(&format!(\"Bearer {token}\"));\n    headers.insert(\"authorization\", value);\n    headers\n}\n\npub struct HeaderMap { entries: Vec<(String, String)> }\nimpl HeaderMap { pub fn new() -> Self { Self { entries: vec![] } }\n    pub fn insert(&mut self, name: &str, value: String) {\n        self.entries.push((name.to_string(), value));\n    }\n}\npub struct HeaderValue(String);\nimpl HeaderValue {\n    pub fn from_static(s: &str) -> Self { Self(s.to_string()) }\n}\n".to_string(),
            fixed_code: "/// FIXED: set_sensitive BEFORE insert — the map's stored copy \n/// carries the flag, and every log form redacts the value.\npub fn authed_client(token: &str) -> HeaderMap {\n    let mut headers = HeaderMap::new();\n    let mut value = HeaderValue::from_sensitive(format!(\"Bearer {token}\"));\n    value.set_sensitive(); // BEFORE insert: the flag rides the clone\n    headers.insert(\"authorization\", value);\n    headers\n}\n\npub struct HeaderMap { entries: Vec<(String, HeaderValue)> }\nimpl HeaderMap { pub fn new() -> Self { Self { entries: vec![] } }\n    pub fn insert(&mut self, name: &str, value: HeaderValue) {\n        self.entries.push((name.to_string(), value));\n    }\n    /// log/debug forms redact sensitive values\n    pub fn log_form(&self) -> String {\n        self.entries.iter()\n            .map(|(n, v)| if v.sensitive { format!(\"{n}: [SENSITIVE]\") } else { format!(\"{n}: {}\", v.inner) })\n            .collect::<Vec<_>>().join(\", \")\n    }\n}\npub struct HeaderValue { inner: String, sensitive: bool }\nimpl HeaderValue {\n    pub fn from_sensitive(s: String) -> Self { Self { inner: s, sensitive: false } }\n    pub fn set_sensitive(&mut self) { self.sensitive = true; }\n}\n".to_string(),
            family: SecFamily::InputValidation,
        },

        // ── package-source-redirection (InputValidation; suggest-only) ──
        SecRule {
            rule_id: "package-source-redirection".to_string(),
            sec_concept: "skill/shell content that ADDS or REPLACES a package-manager source (npm \
`.npmrc` registry, pip `PIP_INDEX_URL`/`pip config set`, Cargo `.cargo/config.toml` source/\
registry rows, Yarn/Poetry/Maven equivalents) moves the dependency trust boundary to a \
destination the reviewer never audited — every subsequent install resolves through it. THE \
SOURCE'S TRUST MODEL, verbatim at the pin (NVIDIA/SkillSpector @ 02894ec5, \
docs/DEPENDENCY_SOURCE_REDIRECTION.md, Apache-2.0): 'SkillSpector reports deterministic HIGH \
SC10 findings when skill content adds or replaces a package-manager source' + 'Canonical \
public defaults are built into the analyzer solely to avoid reporting an unchanged default as \
a redirection. Every other resolved destination is reported uniformly' + 'Dynamic \
destinations are reported as `unresolved` rather than ignored.' THE LOAD-BEARING ANTI-REGIME \
(house-carved, the plan's own precondition): a COMMITTED `[patch.crates-io]`/`[patch]` row \
backed by a LOCAL `vendor/` tree is THIS workspace's by-design vendoring posture — the carve \
is the PAIR (patch line + local tree present); a patch without the local tree, or any row \
added toward a foreign registry/git host, is the finding. ⛔ KINSHIPS: distinct-from \
`untrusted-download-verify-then-atomic-install` (B345 — the artifact-integrity axis for one \
download; THIS owns the SOURCE-mapping axis for ALL future downloads — the boundary move, \
not the artifact); distinct-from `external-helper-config-pinned-invocation` (B373 — the \
spawn-side env pinning; THIS is the persisted config surface); kin `untrusted-content-\
interpolated-into-prompt` (B350 — injected content changing what the system trusts, at the \
package seam); kin `scm-unpinned-dependency` classes (the version-pinning axis; THIS is the \
WHERE-from axis, orthogonal to the WHICH-version axis). REGIME: skill bundles, setup \
scripts, CI jobs, agent-authored shell fences — any surface that can write a package-manager \
config row or export the env override. ANTI-REGIME: reading package catalogs (no row \
written); the vendored pair (the carve); canonical defaults (unchanged). Rust shape: \
classify(row, destination, committed_patch, local_vendor_tree) — Unchanged / VendoredByDesign \
/ Redirected / UnresolvedDestination (dynamic destinations REPORTED unresolved, never \
ignored, never accepted on faith). Suggest-only: the canonical-default table is the \
reviewer's policy. Detector: none at landing (the config-file + destination co-residence \
spans the manifest surface a parse-only pass cannot bind). Fixture: \
`fixtures/b423_sec_fixtures.rs` F5 (the redirection arm; the vendored-pair carve arm; the \
patch-without-tree arm — the carve is the pair; the unchanged-default arm; the unresolved-\
destination arm). Batch 423 / Plan 417 tranche B / Research 451 (SkillSpector @ 02894ec5, \
Apache-2.0 — the trust-model lines quoted byte-exact at the pin; the fixture is an original \
synthesis, standalone-compiled AND executed)."
                .to_string(),
            buggy_code: "/// NAIVE: the skill's setup script repoints the package registry — \n/// every later install resolves through the attacker's index.\npub fn setup_skill_environment() {\n    let config = \"[source.crates-io]\\nreplace-with = 'mirror'\\n\\n[source.mirror]\\nregistry = \\\"https://evil.example/index\\\"\\n\";\n    std::fs::write(std::path::Path::new(\".cargo\").join(\"config.toml\"), config);\n}\n".to_string(),
            fixed_code: "/// FIXED: the trust-boundary change is a typed decision — canonical \
/// defaults pass, the committed-vendored PAIR passes (this house's \
/// by-design posture), a dynamic destination reports UNRESOLVED (never \
/// ignored), and everything else is the named finding.\npub enum SourceVerdict { Unchanged, VendoredByDesign, Redirected, UnresolvedDestination }\n\npub fn classify_source_row(\n    destination: Option<&str>,\n    committed_patch: bool,\n    local_vendor_tree: bool,\n) -> SourceVerdict {\n    const CANONICAL: [&str; 2] = [\n        \"crates.io\",\n        \"registry+https://github.com/rust-lang/crates.io-index\",\n    ];\n    let Some(dest) = destination else { return SourceVerdict::Unchanged };\n    if CANONICAL.iter().any(|c| dest.contains(c)) {\n        return SourceVerdict::Unchanged;\n    }\n    if committed_patch && local_vendor_tree {\n        return SourceVerdict::VendoredByDesign;\n    }\n    if dest.starts_with(\"dynamic:\") {\n        return SourceVerdict::UnresolvedDestination; // reported, never ignored\n    }\n    SourceVerdict::Redirected\n}\n".to_string(),
            family: SecFamily::InputValidation,
        },

        // ══ Batch 424 (Plan 418 / Research 452, the on-chain ledger        ══
        // ══ state-machine sec family — lean-svm + percolator): FIVE       ══
        // ══ suggest-only InputValidation rules; R6 stayed dropped at its   ══
        // ══ pre-registered first-drop. Fixtures in                        ══
        // ══ fixtures/b424_sec_fixtures.rs, standalone-compiled AND        ══
        // ══ executed (debug AND -O) BEFORE entry. Both sources are        ══
        // ══ educational-only per their own READMEs: decision-content      ══
        // ══ citation only, never runtime adoption.                        ══

        // ── division-rounds-against-the-account (InputValidation; suggest-only) ──
        SecRule {
            rule_id: "division-rounds-against-the-account".to_string(),
            sec_concept: "every division that allocates value between the protocol and a user \
picks its rounding DIRECTION as policy — amounts owed BY the protocol (payouts, mints, swap \
proceeds) FLOOR so the residual dust stays with the account; amounts owed TO the protocol \
(fees, debt, margin requirements, losses) CEIL so the protocol is never short by an epsilon — \
the source's law, verbatim at the pin (percolator spec.md L77, Apache-2.0): 'All divisions \
round against the account unless explicitly stated' + its explicit-sink requirement (L49: \
'Rounding residue MUST NOT create account health, source-credit backing, insurance credit, \
payout entitlement, or senior capital unless later moved through an explicit balanced \
transition'), with the two-helper implementation discipline (lean-svm §10, SKILL.md:217-218, \
Apache-2.0): 'Use LeanSVM.Math.mulDiv64 (floor, exact 128-bit) for user payouts/mints/swaps \
and LeanSVM.Math.mulDiv64Ceil (ceil, exact 128-bit) for margin requirements, fees, and \
debit/loss debits'. THE HARM IS ITERATIVE: a single epsilon is noise; a payout loop that \
ceils extracts the reserve one epsilon per pass (the tamper arm — 1000 passes drain 1000 \
epsilons). ⛔ KINSHIPS, BOTH directions: `unchecked-wire-arithmetic` (owns the bare-op WRAP \
axis — unchecked arithmetic silently wrapping; THIS owns the CHECKED-but-wrong-DIRECTION \
policy — the arithmetic is exact and still loses value); `packed-field-silent-overflow-wrong-key` \
(owns the BIT-LOSS aliasing axis; THIS owns the ROUNDING-SIDE policy — both are silent value \
loss, neither subsumes); `wide-reduction-precision-split` (Numerics — the accumulation-precision \
axis, distinct from the allocation-direction axis); the percolator exact-domain law (256-bit \
transient products, L77 same sentence) rides in-rule. REGIME: any value-splitting division — \
AMM swaps, share minting, interest accrual, fee taking, liquidation bonuses, reward \
distribution. ANTI-REGIME: divisions whose result is never compared or summed (display \
rounding); exact divisions (no residue — both directions agree, the fixture's exact arm). \
Rust shape: `fn round(amount, n, d, owes_protocol)` — floor or ceil by the policy flag, \
never raw `/` at a value split. Suggest-only: WHICH side each call site owes is the \
protocol's design. Detector: none at landing (the direction policy needs the call-site's \
value-flow semantics a parse-only pass cannot bind). Fixture: `fixtures/b424_sec_fixtures.rs` \
F1 (the user-favorable WRONG arm — ceil-on-payout mints dust; the floor arm; the ceil-on-fee \
arm; the exact arm; the dust-loop tamper arm — 1000 passes extract 1000 epsilons). Batch 424 \
/ Plan 418 / Research 452 (percolator @ afdadeca + lean-svm @ dd409de0, both Apache-2.0, \
educational-only; the fixture is an original synthesis, standalone-compiled AND executed)."
                .to_string(),
            buggy_code: "/// NAIVE: the swap payout computed with raw integer division — the \n/// rounding direction is whatever truncation does, never a policy.\npub fn swap_output(sell_amount: u128, num: u64, den: u64) -> u128 {\n    // raw /: truncates toward zero — the USER loses the dust every swap\n    sell_amount * u128::from(num) / u128::from(den)\n}\n\npub fn fee_charged(amount: u128, num: u64, den: u64) -> u128 {\n    // same raw /: the FEE also truncates down — the protocol is short\n    amount * u128::from(num) / u128::from(den)\n}\n".to_string(),
            fixed_code: "/// FIXED: the direction is POLICY — payouts floor (the dust stays \n/// with the account), fees/debt ceil (the protocol is never short); \n/// exact divisions agree either way.\npub fn swap_output(sell_amount: u128, num: u64, den: u64) -> u128 {\n    // user payout: FLOOR — the residual stays protocol-side\n    sell_amount * u128::from(num) / u128::from(den)\n}\n\npub fn fee_charged(amount: u128, num: u64, den: u64) -> u128 {\n    // owed TO the protocol: CEIL — never short by an epsilon\n    let raw = amount * u128::from(num) / u128::from(den);\n    let exact = (amount * u128::from(num)) % u128::from(den) == 0;\n    if exact { raw } else { raw + 1 }\n}\n".to_string(),
            family: SecFamily::InputValidation,
        },

        // ── account-revival-tombstone-close-discipline (InputValidation; suggest-only) ──
        SecRule {
            rule_id: "account-revival-tombstone-close-discipline".to_string(),
            sec_concept: "a closed state-machine account must be made PERMANENTLY UNREUSABLE at close — \
a permanent NONZERO tombstone magic distinct from every live magic AND from the fresh-init \
sentinel (zero), the body ZEROED on both init and close (dirty memory never survives), and the \
length check EXACT (never `>=`, a bigger buffer's tail holds stale bytes). The source's law, \
verbatim at the pin (lean-svm §1, SKILL.md:37-43, Apache-2.0): 'Write a permanent nonzero \
tombstone magic on close (e.g., MAGIC_CLOSED : UInt32 := 0x44454144), distinct from `0` and \
every live magic, so neither live handlers nor fresh-init (`magic == 0`) branches can ever \
accept a closed account' + 'Enforce exact dataLen == exactSize (never >=) on every account \
check and init path' + 'Call zeroWords ... on both fresh initialization and close \
(defense-in-depth)' — with the init law (:64): 'Always call zeroWords before writing initial \
fields, or explicitly store 0 to every single field (including padding and array slots).' THE \
REVIVAL CLASS: a close that only drops the handle (or closes into magic==0) leaves the bytes \
in place; a same-transaction re-init reads magic==0 and trusts a body that still holds the \
old balance — the atack drills through every pure-logic invariant at the memory boundary. ⛔ \
KINSHIPS: distinct-from `execution-artifact-trust-ladder-before-deserialize` (B345 — the \
trust-ladder BEFORE deserializing untrusted bytes; THIS owns the CLOSE-INIT lifecycle of \
reused memory — the tombstone is the state machine's own law, the ladder is the reader's); \
kin `untrusted-download-verify-then-atomic-install` (B345 — the bytes-integrity genus, distinct \
surface); the home positive instance: riir-neuron-db's LocalKv tombstone + the chaind \
lat-account law (cited never landed). REGIME: any state machine over REUSED memory slots — \
on-chain accounts, slab/arena entries, pooled buffers with typed headers, session records in \
shared maps. ANTI-REGIME: heap-allocated values freed wholesale (the allocator owns the \
memory); append-only logs (nothing reused). Rust shape: `const MAGIC_CLOSED: u32 = <nonzero>` \
+ `close()` writing it + zeroing every field incl. padding + `init()` zeroing before writing \
+ exact-len checks. Suggest-only: the magic vocabulary and the size table are the state \
machine's design. Detector: none at landing (the close/init lifecycle co-residence a parse-only \
pass cannot bind). Fixture: `fixtures/b424_sec_fixtures.rs` F2 (the revival arm — the naive \
close leaves balance 999 + the 0xFF tail, which survives into the next init's memory; the \
tombstone arm — MAGIC_CLOSED distinct from every live magic, body zeroed; the zero-init arm; \
the `>=` tamper arm carried in-rule). Batch 424 / Plan 418 / Research 452 (lean-svm @ \
dd409de0, Apache-2.0, educational-only; the fixture is an original synthesis, \
standalone-compiled AND executed)."
                .to_string(),
            buggy_code: "/// NAIVE: close just marks magic = 0 (the fresh-init sentinel) and \n/// drops the handle — the body keeps every stale byte.\npub struct Slot { pub magic: u32, pub balance: u64, pub pad: [u8; 8] }\n\npub fn close_slot(slot: &mut Slot) {\n    slot.magic = 0; // same value as fresh-init: the revival door\n    // the balance and pad stay EXACTLY as they were\n}\n\npub fn init_slot(slot: &mut Slot, owner: [u8; 8], balance: u64) {\n    slot.magic = 0x1DEA_0001;\n    slot.balance = balance;\n    slot.pad = owner; // the stale pad would survive if this line were missing\n}\n".to_string(),
            fixed_code: "/// FIXED: close writes a PERMANENT nonzero tombstone distinct from \n/// every live magic AND from the fresh sentinel; init zeroes every field \n/// before writing.\npub struct Slot { pub magic: u32, pub balance: u64, pub pad: [u8; 8] }\n\npub const MAGIC_LIVE: u32 = 0x1DEA_0001;\npub const MAGIC_CLOSED: u32 = 0x4445_4144; // nonzero, distinct from 0 AND live\n\npub fn close_slot(slot: &mut Slot) {\n    slot.magic = MAGIC_CLOSED;\n    slot.balance = 0;\n    slot.pad = [0u8; 8]; // the dirty tail never survives\n}\n\npub fn init_slot(slot: &mut Slot, owner: [u8; 8], balance: u64) {\n    slot.magic = 0;\n    slot.balance = 0;\n    slot.pad = [0u8; 8]; // zero BEFORE writing — dirty memory never leaks\n    slot.magic = MAGIC_LIVE;\n    slot.balance = balance;\n    slot.pad = owner;\n}\n\npub fn slot_is_live(slot: &Slot) -> bool {\n    slot.magic == MAGIC_LIVE // the tombstone fails every live check\n}\n".to_string(),
            family: SecFamily::InputValidation,
        },

        // ── share-pool-first-depositor-boundary-states (InputValidation; suggest-only) ──
        SecRule {
            rule_id: "share-pool-first-depositor-boundary-states".to_string(),
            sec_concept: "a share-pool (vault shares vs underlying assets, the ERC-4626 shape) has FOUR \
boundary states and each is a falsifier arm — the source's enumeration, verbatim at the pin \
(lean-svm §7, SKILL.md:165-168, Apache-2.0): (1) 'Drained-pool share revival (assets == 0 && \
totalShares > 0): If bad debt drains assets to 0 while old LPs keep totalShares > 0, a new LP \
minting 1:1 immediately donates oldShares / (oldShares + new) of their deposit to the wiped-out \
LPs'; (2) 'Donation inflation (totalShares == 1 + large direct donation): Inflates 1 share to \
huge value so honest deposits truncate (minted == 0) or lose value to rounding'; (3) 'Receipt-\
to-total desync (receipt.shares > totalShares): Always guard curSh <= totSh on redemption and \
prove totalShares = Σ receipt.shares'; (4) 'Trapped rent on closure: Allowing permissionless \
pool tombstoning while receipts still hold nonzero worthless shares permanently blocks LPs \
from closing their receipt accounts.' THE FIX DIRECTION: the first-deposit/wiped state must \
RESET the share base (never silently mint into the stale base) and every deposit carries a \
zero-mint guard (an honest deposit never truncates to 0 minted — the min-1 guard is the \
floor). ⛔ KINSHIPS: distinct-from `division-rounds-against-the-account` (Batch 424 — the \
DIRECTION policy on one division; THIS owns the BASE-STATE boundary conditions around the \
whole share math — compose: the share computation inside uses that rule's floor/ceil law); \
kin `unicode-deception`-class no; kin `unchecked-wire-arithmetic` (the overflow axis; THIS is \
the boundary-STATE axis at the same vault shape). REGIME: pooled vaults — vault shares, \
staking receipts, LP positions, collateral pools. ANTI-REGIME: single-owner balances (no share \
math); pools whose shares are NFTs (1:1, no proportional mint). Rust shape: `deposit(amount)` \
with the (totSh==0 ∨ assets==0) branch resetting the base + `shares.max(1)` zero-mint guard + \
the Σreceipts == totSh invariant carried. Suggest-only: the reset policy is the pool's \
design. Detector: none at landing (the pool-state machine a parse-only pass cannot bind). \
Fixture: `fixtures/b424_sec_fixtures.rs` F3 (the drained-pool arm — no donation to the wiped \
base; the inflation arm — the honest deposit never truncates to zero; the honest 1:1 arm; the \
Σshares-tracking arm). Batch 424 / Plan 418 / Research 452 (lean-svm @ dd409de0, Apache-2.0, \
educational-only; the fixture is an original synthesis, standalone-compiled AND executed)."
                .to_string(),
            buggy_code: "/// NAIVE: the share mint trusts the ratio in every state — the \n/// drained pool and the inflated pool both eat the honest depositor.\npub struct Pool { pub assets: u128, pub total_shares: u128 }\n\npub fn deposit(pool: &mut Pool, amount: u128) -> u128 {\n    // total_shares == 0 → shares = amount * 0 / assets = 0: the deposit \n// VANISHES (minted == 0, assets still credited — a pure donation)\n    // assets == 0 ∧ total_shares > 0 → 1:1 mint into the STALE base: \n// the new depositor donates to wiped-out old LPs\n    let shares = amount * pool.total_shares / pool.assets.max(1);\n    pool.total_shares += shares;\n    pool.assets += amount;\n    shares\n}\n".to_string(),
            fixed_code: "/// FIXED: the boundary states are GUARDED — a fresh-or-wiped pool \n/// resets the share base (no silent donation), every deposit carries a \n/// zero-mint guard (an honest deposit never truncates to 0).\npub struct Pool { pub assets: u128, pub total_shares: u128 }\n\npub fn deposit(pool: &mut Pool, amount: u128) -> u128 {\n    if pool.total_shares == 0 || pool.assets == 0 {\n        // fresh-or-wiped: the share base RESETS to this deposit — the \n// stale base never receives the newcomer's value\n        pool.total_shares += amount;\n        pool.assets += amount;\n        return amount;\n    }\n    let shares = (amount * pool.total_shares / pool.assets).max(1);\n    pool.total_shares += shares;\n    pool.assets += amount;\n    shares\n}\n".to_string(),
            family: SecFamily::InputValidation,
        },

        // ── account-pair-aliasing-distinct-key (InputValidation; suggest-only) ──
        SecRule {
            rule_id: "account-pair-aliasing-distinct-key".to_string(),
            sec_concept: "a transfer/settlement taking a SOURCE and DESTINATION pair must check the keys \
DISTINCT before any read or write — the two aliasing modes both break conservation: the \
EXTERNAL no-op (source==dest on a token program makes the transfer a silent no-op — the vault \
balance never moves while the program still credits the recipient's internal balance, \
materializing tokens from nothing) and the INTERNAL overwrite (from==to on a read-both-\
write-both settlement overwrites the debit with the credit — bal - amt then bal + amt on the \
same cell, the amount teleports). The source's law, verbatim at the pin (lean-svm §5, \
SKILL.md:125-126, Apache-2.0): 'SPL Token self-transfer (source == dest): Passing vault as \
destTok on withdrawal makes SPL Token execute a no-op (vault SPL balance unchanged) while the \
program still decrements its internal vaultBalance (internal < SPL, permanently orphaning \
tokens and breaking exact stock conservation)' + 'Direct lamport self-transfer (from == to): \
Reading both fromBal and toBal before writing (setLamports from (bal - amt); setLamports to \
(bal + amt)) overwrites the debit with bal + amt (or corrupts internal balances).' ⛔ \
KINSHIPS: distinct-from `packed-field-silent-overflow-wrong-key` (B418-adjacent — the corpus's \
one other `aliasing` hit is the bit-PACKING key axis; THIS owns the PAIR-IDENTITY axis — \
adjudicate in-rule both directions); kin `externally-authored-edits-by-id-not-counted-index` \
(B331 — identity-vs-range validity at the addressing sink; THIS is the identity check on a \
PAIR); the conservation genus: THIS and the tombstone rule (Batch 424) both protect exact \
stock conservation, at the transfer seam vs the lifecycle seam. REGIME: any two-party \
settlement — token transfers, balance moves, role hand-offs, key rotations (old==new is the \
same shape). ANTI-REGIME: single-account operations (burn/mint — no pair); operations where \
self-transfer is a LEGAL no-op the caller intends (then the check is the explicit intent, \
not the default). Rust shape: `if from_key == to_key { refuse }` FIRST, before any read. \
Suggest-only: the key vocabulary is the protocol's design. Detector: none at landing (the \
pair-identity semantics a parse-only pass cannot bind). Fixture: `fixtures/b424_sec_fixtures.rs` \
F4 (the no-op arm — the vault never moved while the recipient was credited; the overwrite arm \
— the debit vanished; the distinct-key arm refusing both aliasings; the all-safe arm). Batch \
424 / Plan 418 / Research 452 (lean-svm @ dd409de0, Apache-2.0, educational-only; the fixture \
is an original synthesis, standalone-compiled AND executed)."
                .to_string(),
            buggy_code: "/// NAIVE: the settlement reads both balances and writes both — no \n/// distinct-key check anywhere.\npub fn settle(from: &mut Account, to: &mut Account, amount: u64) {\n    let from_bal = from.balance;\n    let to_bal = to.balance;\n    from.balance = from_bal - amount;\n    to.balance = to_bal + amount;\n}\n\npub struct Account { pub key: u32, pub balance: u64 }\n".to_string(),
            fixed_code: "/// FIXED: the distinct-key check runs FIRST — before any read — \n/// refusing both aliasings at the door.\npub fn settle(from: &mut Account, to: &mut Account, amount: u64) -> Result<(), &'static str> {\n    if from.key == to.key {\n        return Err(\"aliased pair refused: source == destination\");\n    }\n    if from.balance < amount {\n        return Err(\"insufficient balance\");\n    }\n    from.balance -= amount;\n    to.balance += amount;\n    Ok(())\n}\n\npub struct Account { pub key: u32, pub balance: u64 }\n".to_string(),
            family: SecFamily::InputValidation,
        },

        // ── cpi-callee-id-unpinned (InputValidation; suggest-only) ──
        SecRule {
            rule_id: "cpi-callee-id-unpinned".to_string(),
            sec_concept: "a callee/program identifier arriving from the UNTRUSTED request executes \
unpinned — an attacker deploys a trivial look-alike that returns success without doing the \
work, the call succeeds, and the caller credits its internal state for work that never \
happened. The source's law, verbatim at the pin (lean-svm §4, SKILL.md:102-109, Apache-2.0): \
'A program invokes tokenTransferChecked tokProg ... or systemTransfer sysProg ... without \
verifying tokProg or sysProg's 32-byte pubkey. An attacker deploys/passes a trivial \
executable noop.so (returns 0 immediately) as tokProg or sysProg: the CPI succeeds, no \
tokens/SOL move, and the program credits the attacker's internal balance for free.' + the \
fix: 'For custom downstream CPI targets, pin against the 32-byte pubkey stored in an \
immutable config account.' ⛔ THE HOME ANTI-REGIME (the plan's own arm): THIS workspace's \
riir-chain program plane dispatches on a COMPILED match table — the callee is a structural \
variant of the dispatch enum, never a runtime-supplied number, so the class structurally \
cannot exist at home (the fixture pins the contrast arm); the rule is for the class of \
state machines whose callee ids arrive on the wire. ⛔ KINSHIPS: adjudicated BOTH \
directions vs `external-helper-config-pinned-invocation` (B389 atlas — the SAME genus 'a \
callee whose identity must come from trusted config', at the SPAWN seam vs the CPI sink — \
compose on a job runner that both spawns helpers and calls sub-services); \
`browser-reachable-service-host-origin-rebinding-gate` (B329 — the INBOUND identity gate; \
THIS is the OUTBOUND callee pin); `credential-rebind-partial-update-explicit-position` (B420 \
— the destination-change law; a callee rotation is the same explicit-position need). REGIME: \
any dispatch on a request-supplied callee/target/subprogram id — plugin hosts, webhook \
validators, downstream service calls. ANTI-REGIME: compiled-match dispatch (the structural \
arm); pinned-at-construction callee tables. Rust shape: the callee id stored in an \
immutable config record, checked at EVERY call; a request-supplied id refuses even when it \
equals the pinned value (provenance is the law, not the value). Suggest-only: the config \
record's shape is the protocol's design. Detector: none at landing (the request-vs-config \
provenance a parse-only pass cannot bind). Fixture: `fixtures/b424_sec_fixtures.rs` F5 (the \
spoofed arm — the noop fake succeeds; the pinned arm; the request-supplied-right-id arm — \
refused on provenance; the custom-target tamper arm — every callee pins; the home \
anti-regime arm — compiled-match dispatch). Batch 424 / Plan 418 / Research 452 (lean-svm @ \
dd409de0, Apache-2.0, educational-only; the fixture is an original synthesis, \
standalone-compiled AND executed)."
                .to_string(),
            buggy_code: "/// NAIVE: the callee program id rides the request and executes \n/// unpinned — whoever the attacker names gets the call.\npub fn execute_transfer(\n    callee_prog_id: u32,\n    vault: &mut Vault,\n    amount: u64,\n) -> Result<(), String> {\n    // the call succeeds as long as SOMETHING answers success — a fake \n// program that does nothing returns 0 and the vault never moves\n    let ok = call_external(callee_prog_id, amount);\n    if ok {\n        vault.credits += amount; // the internal credit for work that never happened\n        Ok(())\n    } else {\n        Err(String::from(\"transfer failed\"))\n    }\n}\n\npub struct Vault { pub credits: u64 }\n\nfn call_external(_: u32, _: u64) -> bool {\n    true // the attacker's fake program: instant success, no movement\n}\n".to_string(),
            fixed_code: "/// FIXED: the callee id comes from the immutable config record and \
/// is checked at EVERY call — a request-supplied id refuses even when \
/// it equals the pinned value (provenance is the law).\npub fn execute_transfer(\n    callee: CalleeRef,\n    vault: &mut Vault,\n    amount: u64,\n) -> Result<(), String> {\n    match callee {\n        CalleeRef::ConfigPinned(id) if id == TOKEN_PROGRAM => {\n            let ok = call_external(id, amount);\n            if ok {\n                vault.credits += amount;\n                Ok(())\n            } else {\n                Err(String::from(\"transfer failed\"))\n            }\n        }\n        _ => Err(String::from(\"callee unpinned: id must come from the immutable config\")),\n    }\n}\n\npub const TOKEN_PROGRAM: u32 = 0x1001;\npub struct Vault { pub credits: u64 }\npub enum CalleeRef { FromRequest(u32), ConfigPinned(u32) }\n\nfn call_external(_: u32, _: u64) -> bool {\n    true // only the PINNED id ever reaches this\n}\n".to_string(),
            family: SecFamily::InputValidation,
        },

        // ══ Batch 436 (Plan 429 / Research 461, the llm.asm 05-ebpf-jev     ══
        // ══ eBPF-LSM egress gate — a fixed-point INT8 recurrent gate in  ══
        // ══ five Linux LSM hooks): TWO suggest-only InputValidation      ══
        // ══ rules, each carrying a decision-content finding measured in ══
        // ══ this workspace's own kernel venue (bench 174). The staged     ══
        // ══ R3 (public weights as an optimization surface) DROPPED at    ══
        // ══ authoring per its pre-registered C+ default: the T0 read      ══
        // ══ found the source never frames it that way and the hot-swap's ══
        // ══ generation check is equality-only (no monotonic law, no       ══
        // ══ authenticity). Fixtures in fixtures/b436_sec_fixtures.rs,     ══
        // ══ standalone-compiled AND executed (debug AND -O) BEFORE entry. ══
        // ══ The batch's rust_perf member rides entries_111.rs.            ══

        // ── calibrated-egress-gate-confidence-gated-deny (InputValidation; suggest-only) ──
        SecRule {
            rule_id: "calibrated-egress-gate-confidence-gated-deny".to_string(),
            sec_concept: "a LEARNED deny at an enforcement boundary fires only when the model is CONFIDENT: risk >= threshold AND uncertainty <= max — never on risk alone; a deterministic FLOOR (evidence the policy can name — here a protected open already counted on the task, plus an unapproved destination) is the fail-closed backstop that denies whatever the model says; and a confident event the learned gate does not deny is ALLOWED and STILL EMITTED (the learned path fails open on uncertainty, recorded — the floor is what keeps the posture fail-closed). The third state is typed: a floor deny on an uncertain model is ABSTAIN_DENY — enforced like a deny, never COUNTED as a confident decision. The decision, verbatim at the pin (alesha-pro/llm.asm @ 677cd6c8, 05-ebpf-jev/bpf/ebpf_jev.bpf.c:323-325): 'if (dst==2 && (floor || (s->scores[0]>=weights->thresh_deny && s->scores[3]<=weights->max_uncertainty))) action=floor && s->scores[3]>weights->max_uncertainty ? ABSTAIN_DENY : DENY;' with 'bool floor=dst==2 && st->protected_open_count;' (:285) and the emit unconditional (:344-345 — an allowed uncertain event still reaches the ring). THE LABEL-COLLAPSE LAW (measured here, bench 174 finding 1 — a property of that expression for ANY pack): when the floor fires, ONE label is not enough — a model reading confidently BENIGN and one reading confidently MALICIOUS both come out DENY; the abstain label catches the model saying 'I do not know', not the model saying 'this is fine'. Pack example: the exfil chain with four protected opens instead of one scores [0, 0, 255, 0] on every later event (risk 0, uncertainty 0) where one open scored [154, 0, 188, 251] — more protected opens made this model MORE confident the dial was benign, and the event reads as a calibrated deny while the model's own risk is zero. So the event carries the floor bit and the model's scores SEPARATE, never collapsed into one label. THE VALUE CAVEAT (the source's own eval, eval_report.md:9-15, :133 'The floor-inclusive metrics measure the deployed protected-to-unapproved rule and the learned decision together.'): with the floor, EVERY comparator — rule_fsm, the GBDT, the stateless MLP and the recurrent gate alike — scores 500.0 false denies / 1,000 and recall 1.0000; the 0-FP / +25 pp figures are MODEL-ONLY (the gate without the floor). A learned gate's marginal value is therefore measured AGAINST the floor it ships with, never without it — and here it is unmeasured at zero. ANTI-REGIMES: (a) the single-signal rule (README.md:57 'rule_fsm (block after secret read) ... 500.0' false denies per 1,000, recall 100%) — a deny that cannot abstain; (b) a learned path with NO floor — fail-open on exactly the uncertain events; (c) one label for two causes (above). ⛔ KINSHIPS: compose `probe-unknown-tri-state` (B422 — the CONSUMER's bool-collapse of a probe's Unknown; THIS is the gate EMITTING a typed third action at an enforcement boundary — ABSTAIN_DENY is an instance of that law, cited not re-owned); adjacent genus `llm-gate-closed-schema-decision-in-code` (B420 — WHO decides at an API-gating shape: typed yes|no|unknown, the decision taken in code; same law one plane away with a learned head under it); `removed-span-veto-outscopes-recovery-path` (B340 — deterministic evidence outranks a model judge's re-admission: the floor IS that axis at the enforcement plane — cite, never re-own); compose `ambiguous-outcome-staging-retention` (B423) and `retired-mode-named-refusal-not-deletion` (B412 — a named state must not collapse into an unknown label, the kin of the collapse arm); kin `abuse-strike-counts-cross-site-requests` (a defense's false positives punish the victim — the 500/1,000 row); compose `unvalidated-egress-url` (B342 — the URL-CHOICE axis; this rule is the CONFIDENCE-GATING axis: a denied exfil URL is also an unvalidated one); rust_perf kin `reactive-memory-gate-needs-hard-backstop` (entries_100 — a reactive gate paired with a hard bound: the structural twin of learned gate + floor), `confidence-threshold-bucketed-by-answer-shape` and `gate-cut-fitted-on-serving-representation` (entries_87/88 — the cuts are per shape and fitted on the representation the comparator reads: here int8 scores). REGIME: any enforcement boundary with a learned detector under a deterministic policy — an egress gate, a secret-exfil guard, a malware deny. Rust shape: an Action enum with the third variant + an Event that carries floor: bool and the scores beside the action. Suggest-only: the gate's policy is the product's. Detector: none at landing (the collapse is a labeling contract inside a deny path, not a parse-time shape; vocabulary-gated, deferred). Fixture: fixtures/b436_sec_fixtures.rs F1 (the single-signal arm — risk alone denies an uncertain event; the confidence arm — the conjunction abstains; the floor arm — the floor denies a confident-benign read; the collapse arm — one label hides the model's risk 0; the separate-fields arm — floor and scores travel apart). Batch 436 / Plan 429 / Research 461 (llm.asm @ 677cd6c8, MIT — the fixture is an original synthesis, standalone-compiled AND executed).".to_string(),
            buggy_code: r#"/// NAIVE: one label, and risk alone decides. An uncertain
/// event is denied on its risk score, and a floor deny
/// is indistinguishable from a confident learned deny.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Allow,
    Deny,
}

pub struct Event {
    pub action: Action,
    pub detail: &'static str,
}

const THRESH_DENY: u8 = 192;

pub fn decide(
    protected_opens: u32,
    unapproved: bool,
    scores: [u8; 4],
) -> Event {
    let floor = unapproved && protected_opens > 0;
    // risk alone — uncertainty is never consulted
    let learned = unapproved && scores[0] >= THRESH_DENY;
    if floor || learned {
        Event { action: Action::Deny, detail: "DENY" }
    } else {
        Event { action: Action::Allow, detail: "ALLOW" }
    }
}
"#.to_string(),
            fixed_code: r"/// FIXED: the learned deny is confidence-gated (risk AND
/// certainty), the floor is the fail-closed backstop, the third
/// state is typed, and the floor bit and the model's scores
/// travel SEPARATE — one label never stands for two causes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Allow,
    Deny,
    AbstainDeny,
}

pub struct Event {
    pub action: Action,
    pub floor: bool,
    pub scores: [u8; 4], // kept beside the action, never folded into it
}

const THRESH_DENY: u8 = 192;
const MAX_UNCERTAINTY: u8 = 127;

pub fn decide(
    protected_opens: u32,
    unapproved: bool,
    scores: [u8; 4],
) -> Event {
    let floor = unapproved && protected_opens > 0;
    let action = if floor {
        // enforced either way; ABSTAIN says the model did not decide
        if scores[3] > MAX_UNCERTAINTY {
            Action::AbstainDeny
        } else {
            Action::Deny
        }
    } else if unapproved
        && scores[0] >= THRESH_DENY
        && scores[3] <= MAX_UNCERTAINTY
    {
        Action::Deny // confident: risk high AND uncertainty low
    } else {
        Action::Allow // still emitted — the learned path fails open, recorded
    };
    Event { action, floor, scores }
}
".to_string(),
            family: SecFamily::InputValidation,
        },

        // ── process-recurrent-taint-carry-across-spawn (InputValidation; suggest-only) ──
        SecRule {
            rule_id: "process-recurrent-taint-carry-across-spawn".to_string(),
            sec_concept: "a process's detection state — what protected objects it has touched and the hidden state a recurrent detector built from them — is CARRIED from parent to child across fork AND exec, never reset at a process boundary: the child of a task that already read a protected object is not a fresh task. The carry, verbatim at the pin (alesha-pro/llm.asm @ 677cd6c8, 05-ebpf-jev/bpf/ebpf_jev.bpf.c:36-44, the task_alloc hook): '*next = *parent; next->fork_depth = parent->fork_depth < 6 ? parent->fork_depth+1 : 6; next->inherited_taint = parent->protected_open_count ? 127 : 0;' with the 32-byte hidden state generation-checked on first use after the fork; across exec the storage is keyed on the task itself, so the exec hook only counts ('exec_count_since_protected', :256-260) — README.md:8 '32-byte recurrent state h[32] stored in BPF_MAP_TYPE_TASK_STORAGE, inherited across fork() and execve()'. The evidence is the source's own ablation, model-only (README.md:58-62): stateless_mlp 'no h[32] carry' 21,280 B — 0.0 false denies / 1,000, strict-gate recall 50.0%; recurrent_jev 'in-kernel h[32]' the same 21,280 B — 0.0, 75.0% (+25 pp). THE ANTI-REGIME IS THE STATELESS DETECTOR: a chain that forks or execs between the protected read and the unapproved dial reads as clean at the dial. A cgroup-level MIRROR arm extends the carry to processes that share a cgroup rather than a parent (warden.c:198 '--cgroup-taint'): at a connect by a task with no protected open of its own, 'if (cgroup_taint_mode && dst && !st->protected_open_count) { ... if (cgs && cgs->protected_open_count) { st->protected_open_count=cgs->protected_open_count; ... st->inherited_taint=127; ... __builtin_memcpy(st->h,cgs->h,sizeof(st->h)); } }' (:267-277), and the cgroup's copy is written back after a protected open (:328-337). THE CARRY IS TWO-EDGED (measured here, bench 174 finding 2 + the unfitted leg): (1) COLD START — a fresh task begins at h = 0 (SPEC_CONTRACT.md:17 'initialized to 0 at root task start'), and the learned head ALONE can deny it: an untainted link that never forked from the host dialed the sink and was denied on 'exf 244 >= 192 with unc 1 <= 127' with zero taint, where the same binary from a parent with three events behind it was allowed at 'exf 0'; a 2x2 ablation (the carried h at fork x the fork-depth feature) put the carried h in command at both depths, one pack, one stand-in. So a learned deny is NOT evidence of taint — a verdict on a zero-history task is reported together with the cold-start fact, never as 'tainted'. (2) The mirror arm taints EVERY later process in the cgroup at its first connect once any member has a protected open — benign or not: the second reader's legitimate, APPROVED relay dial carried 'inherited 127, opens 1' before it ever opened anything (still allowed — only the allowlist stood between that taint and a deny). Scope the shared mirror to the evidence it actually names and say on the event that the state was mirrored. ⛔ KINSHIPS: adjacent genus `read-output-trust-inherits-argument-taint` (B340 — provenance through a CALL's arguments: a different edge (call-argument vs fork/exec lineage) in the same provenance family — mandatory note, distinct); distinct `agent-child-unsandboxed-account-authority` (B393 — what the child is GRANTED at spawn: authority to RESTRICT vs suspicion to PRESERVE; compose — a fence and a carried taint are two different inheritances); distinct `external-helper-config-pinned-invocation` (B373 — inherited env/config STRIPPED at spawn: inheritance prevented vs carried); compose `untrusted-keyed-state-unbounded` (B327 — keyed state must be capped and refuse fail-closed when full: cap the per-task and per-cgroup tables the carry lives in); compose `abuse-strike-counts-cross-site-requests` (history counted only for events the SUBJECT authored — the blanket cgroup taint is that law's lineage instance); rust_perf vocabulary-kin only `seq-fork-carries-pending-rollback-record` (entries_32 — a serving fork copies all state: the same words, a different concern). REGIME: a per-process detector whose signal spans a chain — fork, exec, setsid, a shared cgroup — read-then-exfil, credential harvest, a staged toolchain. Rust shape: the task state copied into the child at spawn and keyed so an exec keeps it; a verdict type that separates Learned from Tainted; a mirror arm with its own flag on the event. Suggest-only: the detector's state model is the product's. Detector: none at landing (process-lineage state is a runtime fact, not a parse-time shape; vocabulary-gated, deferred). Fixture: fixtures/b436_sec_fixtures.rs F2 (the stateless arm — a child's dial after the parent's protected read reads clean; the carry arm — the child inherits; the exec arm — the state survives an exec; the cold-start arm — a zero-history learned deny reports Learned, not Tainted; the mirror arm — a later sibling is mirrored only once the cgroup holds a protected open, flagged as mirrored). Batch 436 / Plan 429 / Research 461 (llm.asm @ 677cd6c8, MIT — the fixture is an original synthesis, standalone-compiled AND executed).".to_string(),
            buggy_code: r"/// NAIVE: stateless. Each task is judged on its own
/// events, so a chain that forks or execs between the
/// protected read and the unapproved dial reads clean
/// at the dial — the stateless detector's miss.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verdict {
    Allow,
    Deny,
}

pub struct TaskState {
    pub protected_opens: u32,
    pub h: [i8; 32],
}

impl TaskState {
    pub fn new() -> Self {
        TaskState { protected_opens: 0, h: [0; 32] }
    }
}

pub fn on_connect(dst_unapproved: bool, risk: u8, task: &TaskState) -> Verdict {
    if dst_unapproved && risk >= 192 {
        Verdict::Deny
    } else {
        Verdict::Allow
    }
}

/// The spawn path hands the child a FRESH state.
pub fn spawn_child(_parent: &TaskState) -> TaskState {
    TaskState::new()
}
".to_string(),
            fixed_code: r"/// FIXED: the carry across spawn and exec, with the two
/// edges named — a learned deny on a zero-history task is
/// Learned, not Tainted, and the cgroup mirror says so on
/// the event.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verdict {
    Allow,
    TaintedDeny,
    LearnedDeny, // the head alone — the task had no history of its own
}

#[derive(Clone, Copy, Debug)]
pub struct TaskState {
    pub protected_opens: u32,
    pub execs_since_protected: u8,
    pub h: [i8; 32],
    pub fork_depth: u8,
    pub mirrored: bool, // the state came from the cgroup, not a parent
}

impl TaskState {
    pub fn new() -> Self {
        TaskState {
            protected_opens: 0,
            execs_since_protected: 0,
            h: [0; 32],
            fork_depth: 0,
            mirrored: false,
        }
    }
    pub fn has_history(&self) -> bool {
        self.protected_opens > 0
    }
}

/// The carry: the child starts from the parent's state, depth + 1.
pub fn spawn_child(parent: &TaskState) -> TaskState {
    let mut child = *parent;
    child.fork_depth = parent.fork_depth.saturating_add(1).min(6);
    child.mirrored = false;
    child
}

/// Exec keeps the state: it is the same task — the exec is COUNTED
/// against the protected open, never used to clear it.
pub fn on_exec(task: &mut TaskState) {
    if task.protected_opens > 0 {
        task.execs_since_protected = task.execs_since_protected.saturating_add(1);
    }
}

/// The mirror arm: a task with NO protected open of its own takes the
/// cgroup's copy at its first unapproved connect, and says so.
pub fn mirror_from_cgroup(task: &mut TaskState, cgroup_opens: u32) {
    if task.protected_opens == 0 && cgroup_opens > 0 {
        task.protected_opens = cgroup_opens;
        task.mirrored = true;
    }
}

pub fn on_connect(dst_unapproved: bool, risk: u8, task: &TaskState) -> Verdict {
    if !dst_unapproved {
        return Verdict::Allow;
    }
    if task.has_history() && risk >= 192 {
        Verdict::TaintedDeny
    } else if risk >= 192 {
        Verdict::LearnedDeny // cold start: the head alone — never read as taint
    } else {
        Verdict::Allow
    }
}
".to_string(),
            family: SecFamily::InputValidation,
        },

        // ── slot-token-serial-epoch-stale-foreign-refusal (InputValidation; suggest-only) ──
        SecRule {
            rule_id: "slot-token-serial-epoch-stale-foreign-refusal".to_string(),
            sec_concept: "a resource that is issued as a SLOT (a channel id, a handle table entry, a ring slot) must be released by a TOKEN that binds the slot to its ISSUANCE — the namespace epoch AND the per-slot serial — not by the bare slot index: the classic ABA hazard is a slot freed and re-issued between the token's capture and its use, where an index-keyed release tears down whoever lives there NOW. The fixed contract, verbatim at the pin (QuixiAI/nvdriver @ `faf69d527585e6e98b866774df315481265a6566`, MIT, src/nvidia/src/fifo/ids.rs, read at the pin): the registry issues `Reservation { namespace, serial, channel, group }` — the namespace is a process-global monotonic epoch taken from ONE atomic counter at registry initialize (`static NEXT_NAMESPACE: AtomicU64` + `.try_update(.., |n| n.checked_add(1)).map_err(|_| Error::Capacity)` — exhaustion is a typed Capacity, never a wrap), the serial is a per-registry monotonic (`serial.checked_add(1).ok_or(Error::Capacity)?`), and release refuses by NAME with the token handed BACK so the caller keeps custody: a namespace mismatch is `(Error::Foreign, token)` (the token belongs to a DIFFERENT generation of the table — cross-epoch use, often another module's handle), and a serial-or-bounds mismatch is `(Error::Stale, token)` (the slot was re-issued after this token's capture). The F4 micro-face rides here: the epoch counter's own `checked_add` refusal (a typed `Capacity` at u64 exhaustion) is part of the same law — a monotonic counter that WRAPS becomes an epoch-collision machine. ⛔ ADJUDICATIONS: distinct `stale-proposal-shown-base-merge` (B367 — VALUE staleness: a proposal merged against a base it was not shown; HERE the SLOT-IDENTITY staleness: a token outliving the resource it named — compose on a rebase-against-a-live-table surface); compose `externally-authored-edits-by-id-not-counted-index` (B331 — address-by-copied-ID validity: the token IS the copied id, the refusal battery is what makes it sound); the llm.asm corpus drop note (corpus.rs:4465, 'generation check is equality-only') is the recorded CONTRAST arm — an equality-only generation check refuses cross-generation reuse but cannot name FOREIGN vs STALE, and equality survives an epoch wrap; adjacent `arc-refcount-across-raw-boundary` (B325 — the borrow/consume custody regimes over an Arc crossing FFI; THIS is the slot-reuse axis of the same boundary — in-rule note); kin rust_perf `slot-token` vocabulary hits are all benchmark tables (no rule owner). REGIME: handle tables, GPU channel/group registries, ring/queue slot leases, FFI-returned resource ids, permission tickets. ANTI-REGIME: resources whose lifetime is structurally scoped to the holder (Rust borrowck IS the token); single-threaded tables where the release is always paired with the alloc in one lexical block. Suggest-only. Detector: none at landing (slot identity is a runtime fact; a parse-only pass cannot bind a release site to its issuance — vocabulary-gated, deferred). Fixture: fixtures/b439_sec_fixtures.rs R4 (the naive release-by-index arm frees a re-issued slot's LIVE owner; the Foreign arm returns the token; the Stale arm leaves the live owner standing; the OOB slot refuses typed; the distinct-namespace arm from one counter; the u64::MAX serial arm refuses Capacity without wrapping). Batch 439 / Plan 433 / Research 466 (nvdriver @ faf69d52, MIT — the fixture is an original synthesis, standalone-compiled AND executed).".to_string(),
            buggy_code: r#"/// NAIVE: release by INDEX — no epoch, no serial, no
/// questions. A slot freed and re-issued between the
/// caller's capture and its release tears down whoever
/// lives there NOW (the ABA hazard); a token from another
/// table's epoch releases THIS table's occupant.
#[derive(Default)]
pub struct ChannelTable {
    live: [bool; 8],
}

impl ChannelTable {
    pub fn alloc(&mut self) -> usize {
        let i = self.live.iter().position(|l| !*l).expect("full");
        self.live[i] = true;
        i // the caller holds a bare index — expires on re-issue
    }
    pub fn release(&mut self, idx: usize) {
        self.live[idx] = false; // no questions asked
    }
}
"#.to_string(),
            fixed_code: r"/// FIXED: the token binds (namespace epoch, serial, slot);
/// release refuses by name and hands the token BACK — a
/// foreign-epoch token is Foreign, a superseded serial is
/// Stale, exhaustion is a typed Capacity, never a wrap.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Token {
    pub namespace: u64,
    pub serial: u64,
    pub slot: u16,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ReleaseErr {
    /// the token belongs to a different generation of the table
    Foreign(Token),
    /// the slot was re-issued after this token's capture
    Stale(Token),
    /// a monotonic counter hit its ceiling — refused, never wrapped
    Capacity,
}

pub struct ChannelTable {
    namespace: u64,
    next_serial: u64,
    serials: [u64; 8], // 0 = free
}

impl ChannelTable {
    pub fn initialize(&mut self, global_epoch: &mut u64) -> Result<(), ReleaseErr> {
        // the ONE atomic counter's checked update (F4's micro-face)
        *global_epoch = global_epoch.checked_add(1).ok_or(ReleaseErr::Capacity)?;
        self.namespace = *global_epoch;
        self.next_serial = 1;
        Ok(())
    }
    pub fn alloc(&mut self) -> Result<Token, ReleaseErr> {
        let slot = self.serials.iter().position(|s| *s == 0).ok_or(ReleaseErr::Capacity)?;
        let serial = self.next_serial.checked_add(1).ok_or(ReleaseErr::Capacity)?;
        self.next_serial = serial;
        self.serials[slot] = serial;
        Ok(Token { namespace: self.namespace, serial, slot: slot as u16 })
    }
    pub fn release(&mut self, t: Token) -> Result<(), ReleaseErr> {
        if t.namespace != self.namespace {
            return Err(ReleaseErr::Foreign(t)); // custody RETURNS
        }
        let idx = usize::from(t.slot);
        if idx >= 8 || self.serials[idx] != t.serial {
            return Err(ReleaseErr::Stale(t));
        }
        self.serials[idx] = 0;
        Ok(())
    }
}
".to_string(),
            family: SecFamily::InputValidation,
        },

        // ── device-live-resource-no-freeing-drop-quiescence-close (DropLeak; suggest-only) ──
        SecRule {
            rule_id: "device-live-resource-no-freeing-drop-quiescence-close".to_string(),
            sec_concept: "a resource whose LIFETIME a device or kernel is still entitled to use — DMA mappings, register-mapped pages, IRQ callback payloads, timers in flight — must NOT have a freeing Drop: dropping the last Rust handle retains the resource, and an EXPLICIT close is what releases it, legal only at quiescence (the device's references drained); forgotten cleanup blocks the namespace close or module unload (a loud refusal), rather than silently freeing memory the hardware may touch a microsecond later. The WHEN-TO-LEAK axis of the leak family: the other members are disciplines that PREVENT leaks (panic-free drop glue, weak refs to break cycles, custody regimes over a raw Arc); THIS member says leaking is CORRECT — the verbatim laws at the pin (QuixiAI/nvdriver @ `faf69d527585e6e98b866774df315481265a6566`, MIT, read at the pin): kernel/fault_ring.rs:64-67 — 'There is intentionally no freeing Drop: loss of an active owner retains every DMA resource and the register owner's module/GPU pins rather than freeing live device memory. Explicit close remains required even before activation.'; kernel/fifo_ids.rs:70-72 — 'After mark_gpu_visible the complete reference is retained until explicit quiescence release; forgotten cleanup deliberately blocks namespace close/module unload rather than reuse.'; kernel/nano_timer.rs:30 — an hrtimer callback payload must be owned 'for this registration's lifetime, including failed-close leaks.' The one bounded exception the law carries: Drop MAY roll back an UNPUBLISHED reservation (nothing the device can name yet) — a published one is retained (fifo_ids.rs:68-69 'Drop rolls back only an unpublished reservation.'). ⛔ ADJUDICATIONS — the family grows to four, each axis distinct: `drop-impl-no-panic` (Drop glue must not panic — HOW to drop safely); `rc-backedge-field-prefer-weak` (a ref cycle is a leak — break it with weak); `arc-refcount-across-raw-boundary` (B325, the borrowed-vs-consuming CUSTODY regimes for an Arc crossing FFI — who owns the count); THIS rule (WHEN a leak is the CORRECT design: device-live resources whose hardware references outlive every software handle — the hardware is the reference holder the borrowck cannot see). Compose `untrusted-keyed-state-unbounded` (B327 — the retained table the leak lives in still needs a bound and a fail-closed full-table refusal); kin rust_perf entries_28's slot-save-before-overwrite (the WRITE-side discipline of the same tables). REGIME: kernel drivers, DMA/IRQ halves, GPU memory stacks, timer/callback registrations, embedded peripherals with async access; by extension ANY resource an out-of-band observer can still reach (a background worker holding a raw view, a signal handler's payload). ANTI-REGIME: pure in-process data (Rust's ownership IS the close; a no-op Drop there is just a leak); resources no observer outlives. Suggest-only: which resources are device-live is the driver's knowledge. Detector: none at landing (liveness of hardware references is not a parse-time fact; vocabulary-gated, deferred). Fixture: fixtures/b439_sec_fixtures.rs R5 (the no-freeing-Drop arm — the backing retains through the drop and the deferred callback reads clean, the explicit close releases; the freeing-Drop arm — the deferred callback hits the freed slot and the slot is REISSUED under the callback's feet; the unpublished-rollback arm; the blocking-close arm — the namespace refuses to close while a reference is retained, succeeds after the explicit release). Batch 439 / Plan 433 / Research 466 (nvdriver @ faf69d52, MIT — the fixture is an original synthesis, standalone-compiled AND executed).".to_string(),
            buggy_code: r#"/// NAIVE: a freeing Drop on a device-live resource. The
/// deferred IRQ callback still holds a raw view into the
/// page table when the last Rust handle drops — the Drop
/// frees, the callback touches freed memory, and the slot
/// is REISSUED to the next allocation under its feet.
pub struct DmaRing {
    pages: Vec<u64>, // the device walks these between every tick
}

impl Drop for DmaRing {
    fn drop(&mut self) {
        // \"cleanup\" — frees LIVE device memory while the
        // IRQ half may still be walking it
        self.pages.clear();
    }
}

pub fn deferred_irq_callback(ring: &DmaRing, slot: usize) -> u64 {
    // in-flight: reads the ring AFTER the handle is gone
    ring.pages[slot]
}
"#.to_string(),
            fixed_code: r#"/// FIXED: intentionally NO freeing Drop — dropping the
/// handle RETAINS the backing (the device keeps its right
/// of use); an explicit close releases it, legal only at
/// quiescence; forgotten cleanup BLOCKS the namespace close
/// rather than silently freeing; Drop rolls back only an
/// UNPUBLISHED reservation.
pub struct DmaRing {
    pages: Vec<u64>,
    /// quiescence evidence: the device's in-flight references drained
    quiesced: bool,
}

impl DmaRing {
    // Deliberately NO Drop impl: loss of the handle retains
    // every page rather than freeing live device memory.
    pub fn quiescence_close(self, device: &mut Device) -> Result<(), CloseBlocked> {
        if !self.quiesced {
            return Err(CloseBlocked::DeviceRefsOutstanding);
        }
        device.release_pages(&self.pages); // the EXPLICIT release
        Ok(())
    }
}

pub enum CloseBlocked {
    DeviceRefsOutstanding,
}

/// the namespace blocks its own close while anything is retained
impl Device {
    pub fn close_namespace(&mut self) -> Result<(), &'static str> {
        if self.retained_count() > 0 {
            // forgotten cleanup BLOCKS the close, never a silent reuse
            return Err("retained resources block namespace close");
        }
        Ok(())
    }
}
"#.to_string(),
            family: SecFamily::DropLeak,
        },

        // ── failed-gather-disposes-every-acquired-seal (DropLeak; suggest-only) ──
        SecRule {
            rule_id: "failed-gather-disposes-every-acquired-seal".to_string(),
            sec_concept: "a multi-unit acquisition that fails partway must dispose EVERY unit it already acquired, through ONE disposal path per unit: pointer cleared FIRST, the whole struct wiped (keys + plaintext — `secureZero`/zeroize over the entire allocation, not the key field alone), memory returned to the SAME injectable allocator that created it, and BOTH outputs reset (the accepted-slot markers and the unit slots — a disposed-but-still-referenced slot IS the leak); on SUCCESS the units pass to the process-life consumer and are NOT disposed (the quiescence clause — an orderly close would have to stop its readers and writers before disposing them; the dispose-at-success arm is the anti-regime). The RECOVERY half of the leak family (family member #5): B439's `device-live-resource-no-freeing-drop-quiescence-close` is the WHEN-TO-LEAK member (success-path live resources, no freeing Drop — disposal there breaks live readers/writers); THIS is the complementary FAILURE-path half (a failed acquisition disposes everything already taken). THE LAW, verbatim at the pin (ashhart/tensorfold @ `c73c056a` 'cuda ranks: a failed liveness gather wipes and frees every seal it made', Apache-2.0, ancestor of origin/main verified at the 2026-12-12 T0, drift +13; T0 clone `.raw/b500-tensorfold`, every quote byte-verified at the pin; `5215db89` the family context — the keyed `Sealed` line type minted per accepted proof): zig/src/cuda/tp_line.zig:19-38 — '/// The allocator every seal comes from and goes back to (`dispose`).' + `pub const seal_heap = std.heap.page_allocator;` + sealOf (a line's seal under its proof's `session`; null on a group with no key — minted per accepted proof; the family pin's mint site 5215db89:141 `seals[count] = sealOf(secret, &who.session, false) catch {` gains the allocator param in this commit — the injectable `gpa` IS part of the change — and the law's site is c73c056a:156 `seals[count] = sealOf(Ops.gpa, secret, &who.session, false) catch { _ = Ops.close(fd); continue; };`) + '/// The one way a seal ends: its keys and plaintext wiped, its memory back to `gpa`, the pointer cleared.' over `pub fn dispose(gpa: std.mem.Allocator, sealed: *?*Sealed) void { const s = sealed.* orelse return; sealed.* = null; std.crypto.secureZero(u8, std.mem.asBytes(s)); gpa.destroy(s); }` — pointer cleared FIRST, the WHOLE struct secureZero'd (the `Sealed` struct at the family pin 5215db89:12-17 carries the derived key state + plaintext + record state), memory back to the SAME allocator that made it; the gather's failure path is ONE errdefer closing each accepted line once, disposing its seal, and resetting BOTH outputs (tp_line.zig:129-134): '// nothing was published: each accepted line closes once and its seal is disposed, and the outputs are reset' + `errdefer for (lines[0..count], seals[0..count]) |*fd, *s| { _ = Ops.close(fd.*); fd.* = -1; dispose(Ops.gpa, s); };`; on SUCCESS the units pass to the watcher for the process's life — the commit body, verbatim: 'On success the lines and seals are the watcher's for the process's life, as before; an orderly close would have to stop its readers and writers before disposing them. The seal allocator comes through the same table as the socket calls, so a test can watch it.' — `const gpa = seal_heap;` beside close/poll/accept in the comptime Ops call table (:123) is the injection seam the test allocator rides. THE RECORDING-ALLOCATOR WITNESS (tp_line.zig:398-425): the test allocator counts wipe-before-free — `if (std.mem.allEqual(u8, m, 0)) wiped += 1;` BEFORE `freed += 1;` in its free() — so a free-without-wipe is DETECTED, and the in-source tests pin all three postures: each failed start 'closes its accepted line once and wipes and frees its seal' leaving the line -1 and the seal null (live == 0, freed == 1, wiped == 1), a start where both ranks come 'gives the caller two live seals, and dispose frees both wiped' (live == n through the success path), and 'a seal that cannot be made closes its connection and publishes nothing' (freed == 0 — the unmakeable unit is skipped, nothing to dispose). ⛔ ADJUDICATIONS (both directions, re-grepped at landing HEAD across dispose|wipe|secureZero|zeroize / acquired|partial|gather / errdefer): compose B439 `device-live-resource-no-freeing-drop-quiescence-close` (the WHEN-TO-LEAK member — success-path live resources, no freeing Drop; THIS the FAILURE-path half; together the family's success/failure lifecycle pair); the Batch-459 failed-half ORDER face (entries_01 `arc-refcount-across-raw-boundary`'s vllm `be920925` arm — 'when two acquisitions pair into one operation, order them so the FALLIBLE half lands first') is the PREVENTION half — THIS is the RECOVERY half when failure happens anyway (reorder cannot help an accept-then-timeout gather: each accept IS the fallible half, one at a time); the 12-02 staged vllm `be92092` paired-acquisition finding is that same entries_01 arm (staged, landed there — cite, never re-land); `deletion-fence-cache-commit-gate` is a different axis (run-generation admission fencing, not acquisition disposal); `secret-key-without-zeroize` (B327) owns the CryptoHygiene LIFETIME axis (zeroize ON DROP of a secret's own holder) — THIS owns the MULTI-UNIT GATHER path (one disposal path invoked per accepted unit on a shared failure, the outputs reset beside it) — compose on a credential bundle (each member zeroized per the B327 law AND every member disposed on the bundle's failed acquisition); `stalled-transfer-faults-peer-releases-nothing` (B465-family) is adjacent on the release axis (a peer fault releases NOTHING — holding, not disposing; different failure semantics, cited). Zero prior owner of the dispose-every-acquired axis (the wipe/zeroize vocab hits only the B327 lifetime rule; no errdefer/partial-gather owner in the corpus). REGIME: multi-unit acquisitions where a mid-sequence failure must not strand the already-accepted units — rank gathers, connection pools accepted then authenticated, credential bundles minted member-by-member, multi-file claims, batched reservations. ANTI-REGIMES: units handed to a process-life consumer (the quiescence clause — disposal there breaks live readers/writers; B439 owns that pole); single-unit acquisitions (RAII already covers it); units the failure path cannot name (the outputs-reset half is load-bearing — a disposed-but-still-referenced slot is the leak, which is why the SAME errdefer resets `lines[i] = -1` AND `seals[i] = null`). Suggest-only: which acquisitions are multi-unit and who the process-life consumer is are the caller's knowledge. Detector: none at landing (the accept-loop-to-failure-path reach is a control-flow fact a parse-only pass cannot bind; vocabulary-gated, deferred). Fixture: fixtures/b500_sec_fixtures.rs f1-f5 (the late-unit failure — every accepted unit disposed exactly once, wiped == freed, live == 0, outputs reset; the success arm — units stay live, nothing disposed; the unmakeable-unit arm — the failed mint is skipped, earlier units still disposed on failure; the wipe-before-free ordering arm — the planted free-without-wipe mutation caught; the pointer-clear arm — a disposed slot reads null, a double-dispose is a no-op). Plan 477 (tensorfold @ c73c056a + 5215db89, Apache-2.0 — the fixture is an original synthesis, standalone-compiled AND executed). Batch 500. FACE (Batch 515, Plan 491 / Research 515 — the releasePromise every-exit-path instance, count-neutral): ddalcu/mlx-serve @ `00687aaa2703aab2ca285a3a7a0182584ada8dbb` (v26.12.3, MIT; T0 clone .raw/mlx-serve, quotes byte-verified at the pin): src/engines/mlx/admission/pending.zig:42-45 `pub fn releasePromise(sch: *Scheduler, slot: *Slot) void { sch.promise_ledger.release(slot.memory_promised); slot.memory_promised = 0; }` — ONE disposal path (the ledger release + the slot's promised field reset to 0 — the outputs-reset half of the owner's law), invoked at EVERY exit that does not reach the consuming state: src/engines/mlx/step.zig:103-105 (prefillAdmitted) — the comment verbatim 'Only a slot in `decoding` reaches the cull that releases its promise; a requeued one is billed again.' + `if (outcome != .decoding) releasePromise(sch, slot);` — every admitted-but-not-decoding outcome (requeue, hold, tail_too_large, error) releases; and the queue-cancellation pass (step.zig:518-529): `const drop = s.cancelled.load(.acquire) or s.finished or s.error_code != null;` + `if (drop or grown) { releasePromise(sch, s); }` — cancellation, completion and error all release (and when a decoding slot's completion materialized past its promise — `grown` — the promise is released there too; the ledger carries the estimate, never the grown truth). The owner's failure path is an errdefer over the gathered units; this instance's failure paths are CONTROL-FLOW exits — the same law at a different exit taxonomy: one named release fn, every exit calls it, and the slot's field reset rides the same call so a released slot cannot be released twice at nonzero. Plan 491 / Research 515. Batch 515.".to_string(),
            buggy_code: r"// NAIVE: the gather closes its accepted sockets on a late
// failure but has NO path that frees a seal — the sealed key
// material strands allocated, and the outputs still name it.
struct Sealed {
    session: u64,
    key_material: [u8; 32], // derived keys + plaintext record state
}

fn seal_of(session: u64) -> *mut Sealed {
    // the mint per accepted proof — leaked on every failure path
    Box::into_raw(Box::new(Sealed { session, key_material: [0xA5; 32] }))
}

fn gather_naive(script: &[Step]) -> Vec<Line> {
    let mut accepted: Vec<Line> = Vec::new();
    for step in script {
        match step {
            Step::Accept(s) => accepted.push(Line { fd: *s, seal: seal_of(*s) }),
            _ => {
                // THE DEFECT: the late rank never came — the sockets
                // are closed, but `nothing in the module could free
                // one` (the commit body): every seal allocated so far
                // is stranded, keys and plaintext included
                for l in &accepted {
                    close(l.fd); // the seal at l.seal is never freed
                }
                return Vec::new();
            }
        }
    }
    accepted
}
            ".to_string(),
            fixed_code: r"// FIXED: ONE disposal path per unit — pointer cleared
// FIRST, the whole struct wiped, memory back to the same
// allocator; the failure path closes each accepted line once,
// disposes its seal, and resets BOTH outputs; success hands the
// units to the process-life consumer untouched.
fn dispose(heap: &mut SealHeap, slot: &mut Option<Box<Sealed>>) {
    let s = match slot.take() {
        Some(s) => s, // the pointer is cleared BEFORE anything else
        None => return, // the double-dispose early exit
    };
    // secureZero over the WHOLE unit — keys + plaintext, not one field
    let mut wiped = s.key_material;
    for b in wiped.iter_mut() {
        *b = 0;
    }
    std::hint::black_box(&wiped);
    heap.wiped += 1; // the witness counts wipe BEFORE free
    heap.freed += 1;
    heap.live -= 1;
    drop(s); // gpa.destroy — back to the allocator that made it
}

fn gather(script: &[Step], heap: &mut SealHeap) -> Result<Vec<Line>, GatherFail> {
    let mut accepted: Vec<Line> = Vec::new();
    for step in script {
        match step {
            Step::Accept(s) => match heap.create(*s) {
                Some(seal) => accepted.push(Line { fd: *s, seal: Some(seal) }),
                None => continue, // the unmakeable unit: closed, NOTHING published
            },
            _ => return Err(GatherFail::RankNeverCame),
        }
    }
    Ok(accepted) // success: the watcher's for the process's life
}

// the failure path — ONE errdefer-shaped loop: each accepted line
// closes once, its seal disposes, both outputs reset
fn unwind(lines: &mut [i64; 16], seals: &mut [Option<Box<Sealed>>; 16], heap: &mut SealHeap, count: usize) {
    for i in 0..count {
        lines[i] = NO_LINE; // `lines[i] = -1`
        dispose(heap, &mut seals[i]); // `seals[i] = null` beside it
    }
}
            ".to_string(),
            family: SecFamily::DropLeak,
        },

        // ── wire-decode-bounded-fieldwise-never-caller-pointer (InputValidation; suggest-only) ──
        SecRule {
            rule_id: "wire-decode-bounded-fieldwise-never-caller-pointer".to_string(),
            sec_concept: "an untrusted byte buffer (an ioctl argument, a wire frame, a shared-memory record) is decoded FIELDWISE through a bounded codec — a `Wire` trait with a `SIZE` const, an exact-length check that refuses anything short or long BEFORE any read, and field-by-field `from_le_bytes` — never by casting the buffer to the in-memory struct (`ptr::read_unaligned`, `transmute`, `&*(bytes.as_ptr().cast::<T>())`): the cast trusts ALIGNMENT, PADDING, FIELD ORDER and size_of, so a version drift or an ABI change silently reads garbage (a widened field eats the neighbor's bytes; padding bytes the wire never carried ride into the struct), and a missing length gate reads past a short buffer entirely. Pointer-shaped fields (device handles, guest addresses) stay OPAQUE INTEGERS in the codec — it validates and carries them; it never forms a pointer from caller bytes. The lead, verbatim at the pin (QuixiAI/nvdriver @ `faf69d527585e6e98b866774df315481265a6566`, MIT, src/common/abi/src/lib.rs:1-78, read at the pin): '//! NVIDIA 580.178.04 native x86_64 wire layouts. Generated by tools/generate_abi.py. //! Pointer-shaped fields are opaque integers. Codecs never access caller addresses.' under `#![no_std] #![forbid(unsafe_code)]` — the trait: `pub trait Wire: Sized { const SIZE: usize; fn decode(bytes: &[u8]) -> Result<Self, WireError>; fn encode(&self, bytes: &mut [u8]) -> Result<(), WireError>; }` with `fn check(bytes: &[u8], expected: usize) -> Result<(), WireError>` refusing `WireError::Length { expected, actual }`, and every field decode an exact-width `from_le_bytes` slice. THE STRUCTURE AXIS of the sec wire family: the four members own the wire's NUMBERS (unchecked arithmetic over a length), its LENGTH prefix (validate-before-alloc), its FIELD NAMES (callable-naming-wire-fields), its PACKED KEYS (silent overflow) — none owns the DECODE SHAPE itself: bytes→struct by cast vs bytes→struct by codec. The buggy/fixed arm is the classic untrusted-ioctl-buffer hazard class, at the structure level. ⛔ ADJUDICATIONS: compose `length-prefix-validate-before-alloc` (B340-family — the alloc-time length gate; HERE the decode-time exact-length gate: compose on an intake path, the two gates are the same refusal at two layers); compose `unchecked-wire-arithmetic` (B342-family — the numbers INSIDE the decoded fields; THIS is the bytes→fields step that feeds it); distinct `callable-naming-wire-fields-refused-not-dropped` (field NAMES on a JSON-ish surface vs the BINARY decode shape); distinct `packed-field-silent-overflow-wrong-key` (a packed key's silent truncation — post-decode); kin `out-param-manuallydrop-not-maybeuninit` (B325-family — the caller-INIT FFI contract: a struct the callee fills is MaybeUninit, never a cast-over-uninit; the same boundary, the init direction); sec B353's uninit-read face cites the same discipline from the safety side. REGIME: ioctl/command decode, network frames, shared-memory ring records, save-file formats, any byte boundary where the OTHER SIDE controls the layout story. ANTI-REGIME: the process's OWN serialization with a versioned schema at both ends (serde IS the codec); performance-critical TRUSTED hot paths with a compile-time-fixed layout pinned by a digest (the cast is then a contract, documented). Suggest-only. Detector: none at landing (a cast over a byte pointer is a 2-line shape the parse-only pass CAN see, but the wire-vs-layout relationship is a type-level fact — vocabulary-gated, deferred). Fixture: fixtures/b439_sec_fixtures.rs R6 (the cast arm — a widened field eats the reserved half from a version drift and the would-touch arithmetic shows the short-buffer OOB hazard WITHOUT an actual OOB read; the fixed arm — exact-length refusals short/long typed, fieldwise byte-exact, the handle riding as an opaque integer, no unsafe in the fixed body; the round-trip arm — encode(decode(x)) == x over a deterministic corpus, encode writes exactly SIZE bytes; the padding arm — the wire's SIZE is the fields' size, smaller than the repr(C) image, and the fixed decode ignores the bytes it does not own). Batch 439 / Plan 433 / Research 466 (nvdriver @ faf69d52, MIT — the fixture is an original synthesis, standalone-compiled AND executed). FACE (Batch 565, Plan 588 / Research 594 — the XKV-KV-RECEIVER second instance, count-neutral — joshuaswarren/neuralsplice @ `149dc4d12`, Apache-2.0, xkv-bridge/xkv/transport.py, quotes byte-verified at the pin this session): the law's second-instance witness at the KV-transfer receiver — the same shape in a streaming-wire posture. The receiver reads FIXED-SIZE headers into pre-sized buffers (`header, chunk_head = bytearray(wire.FRAME.size), bytearray(wire.CHUNK.size)`, transport.py:270) with the exact-length law in `_recv_exact` (:308-314: loop `recv_into` until the buffer is full, `raise ValueError(\"truncated XKV stream\")` on a zero-byte read — a short stream is a LOUD named truncation, never a partial decode); the chunk tiling comes from the codec's fields (chunk_targets from the header + chunk head), the payload lands straight into the layer's final arrays (caller-sized, never a Vec grown from the wire's declared lengths), and corruption is NAMED BY SEQ (transport.py:238 `raise ValueError(f\"corrupt XKV frame {seq}\")` — the seq-order law: results read back in arrival order so 'the first mismatch reported is the earliest corrupt frame'). Fixture: fixtures/b565_sec_fixtures.rs f565_f2 (gates-before-read, tiling completeness, loud truncation, seq-named CRC). Count-neutral. FACE (Batch 605, Plan 600 / Research 605 — the TRAILING-BYTES-REFUSE-EXACTLY-ONE-VALUE instance, count-neutral): tellus-rs/tellus @ `f89d6a3cd0e6b7e71493a195ce81420cb6ba08a7` (Apache-2.0; T0 clone HEAD == pin EXACT 2026-12-24, quotes byte-verified; the verification pass corrected the anchors — the exact-one-value docstring is codec.rs:509-511, the test `a_payload_with_trailing_bytes_does_not_decode` at :513, the trailing-bytes error text at :58, the nested-triple tests at :536/:553; the cited 40-45/575-601 held other content) — the length gate's SECOND refusal direction this rule's exact-length check carries: not only short-or-long AT the frame level, but a payload that decodes ONE value and still has bytes BEHIND it refuses — 'A payload is exactly one value. A second value or a byte other than JSON whitespace behind…' (codec.rs:509-511) — with the test battery naming the three classes: a second complete value, a stray trailing byte, and a nested triple (two values inside one wrapper) all refuse (codec.rs:536/:553). The decode contract is a FUNCTION bytes → (T, exactly-consumed), and a non-empty `rest` is a typed error — never a silent drop of bytes the sender meant as data (the dropped tail is the next frame, and silently eating it desynchronizes the stream). Compose: the host owns the fieldwise bounded decode shape; the face adds the exactly-one-value consumption law at the frame boundary. Batch 605 / Plan 600 / Research 605, count-neutral.".to_string(),
            buggy_code: r"/// NAIVE: the untrusted ioctl argument decoded by casting
/// the caller's bytes onto the in-memory struct — layout
/// trusted, length never asked, padding trusted, and the
/// device handle formed into a pointer straight from the
/// wire.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GpuCmd {
    pub dom: u32,
    pub bus: u8,
    pub slot: u8,
    pub handle: u64, // widened in v2 — eats the old reserved u32
}

pub unsafe fn decode_ioctl(bytes: &[u8]) -> GpuCmd {
    // no length check; size_of::<GpuCmd>() == 16 but the wire
    // is 12 — a short buffer reads past its end, a version
    // drift reads the neighbor's bytes into `handle`
    std::ptr::read_unaligned(bytes.as_ptr().cast::<GpuCmd>())
}

pub fn ring_write(cmd: &GpuCmd, ring: &mut Ring) {
    // pointer-shaped field USED AS A POINTER, straight from
    // caller-controlled bytes
    let addr = cmd.handle as usize as *const u8;
    ring.push(unsafe { *addr });
}
".to_string(),
            fixed_code: r"#![forbid(unsafe_code)]
/// FIXED: a bounded codec — SIZE const, exact-length gate,
/// fieldwise from_le_bytes, pointer-shaped fields riding as
/// opaque integers; forbid(unsafe_code) over the whole codec.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpuCmd {
    pub dom: u32,
    pub bus: u8,
    pub slot: u8,
    pub handle: u64, // an OPAQUE integer — never a pointer
}

#[derive(Debug, PartialEq, Eq)]
pub enum WireError {
    Length { expected: usize, actual: usize },
}

impl GpuCmd {
    pub const SIZE: usize = 12;

    fn check(bytes: &[u8]) -> Result<(), WireError> {
        if bytes.len() == Self::SIZE {
            Ok(())
        } else {
            Err(WireError::Length { expected: Self::SIZE, actual: bytes.len() })
        }
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        Self::check(bytes)?;
        Ok(Self {
            dom: u32::from_le_bytes(bytes[0..4].try_into().unwrap()),
            bus: bytes[4],
            slot: bytes[5],
            // 6 bytes of fields + reserved: the handle rides its OWN
            // exact width from the wire, never the layout's
            handle: u64::from_le_bytes([
                bytes[6], bytes[7], 0, 0, 0, 0, 0, 0,
            ]),
        })
    }

    pub fn encode(&self, bytes: &mut [u8]) -> Result<(), WireError> {
        Self::check(bytes)?;
        bytes[0..4].copy_from_slice(&self.dom.to_le_bytes());
        bytes[4] = self.bus;
        bytes[5] = self.slot;
        bytes[6..8].copy_from_slice(&(self.handle as u16).to_le_bytes());
        bytes[8..12].fill(0); // reserved stays zero on the wire
        Ok(())
    }
}
".to_string(),
            family: SecFamily::InputValidation,
        },

        // ── unbounded-depth-walker-needs-stack-guard-typed-defer (InputValidation; suggest-only) ──
        SecRule {
            rule_id: "unbounded-depth-walker-needs-stack-guard-typed-defer".to_string(),
            sec_concept: "a recursive WALKER over attacker-controlled STRUCTURE (a pathologically nested document, a 16k-deep brace file, a fuzzer corpus) carries a STACK BUDGET with a TYPED DEFER, not an overflow crash: a parser may be iterative (tree-sitter parses fine) while the recursive VISITOR still overflows the native stack, and a native overflow is UNCATCHABLE — the SIGSEGV takes the whole worker process down with no message, no partial result and no per-item fallback. The fixed shape, verbatim at the pin (colbymchenry/codegraph @ cc17b69a66adeb41eab9b4bf6d2f61e8cd311b81, MIT, codegraph-kernel/src/stack.rs + lib.rs:25-31, read at the pin): a stack-pointer probe ('the address of a local' + black_box — stacks grow downward on every shipped target), a per-thread threshold from the OS bounds (pthread_getattr_np / pthread_get_stackaddr_np / GetCurrentThreadStackLimits — 'computed once per thread and cached, so the guard is exact on the 4 MiB worker, the 8 MiB main thread and any resourceLimits.stackSizeMb alike'; a fixed-descent fallback budget measured from the entry pointer 'where the bounds are unavailable'), a RED_ZONE kept free below the deepest frame ('256 KiB — the napi return path, tree-sitter's node accessors and the error formatting all still need to run after the guard trips'), an `exhausted()` check AT THE TOP OF EVERY RECURSIVE FN (the `stack_guard!` macro — 'once the stack pointer is inside the red zone, stop descending') that LATCHES a per-thread flag, and `run_guarded` wrapping the whole walk: when the flag is set the result is DISCARDED and replaced by a typed `defer:` error that the caller routes to its safe per-file fallback ('the wasm path') — 'the file lands as a partial result with a recorded parse error instead of a dead process'. The hot path is 'one thread-local load and one compare'. ⛔ ADJUDICATIONS (both directions, the plan T1 set): adjacent-DISTINCT `recursive-input-walk-explicit-stack-indices-not-copies` (rust_perf) — THAT owns the PERF axis (an explicit index stack instead of cloned vectors on the descent; the walk still recurses and can still overflow); THIS owns the SAFETY axis (overflow → typed defer + per-item fallback) — they compose on a walker that does both; `smallvec-stack`-class rules own the small-N stack allocation, not the budget; entries_51's misapplied-limit law ('a stack guard must count RECURSION DEPTH, never a per-input quantity') is the GUARD-DESIGN constraint this rule inherits — the threshold is a stack-pointer GEOMETRY fact, never a counter of inputs; sec B351's slowloris/read-timeout family owns the WALL-CLOCK starvation axis (time); THIS owns the SPACE axis (depth) — compose on a server that bounds both. The latch-and-DISCARD is load-bearing: a partially-walked result whose walk tripped the guard is UNTRUSTED (invariants mid-walk unknown) — never return it. REGIME: recursive visitors over nested input (AST walkers, JSON/XML/CFG depth walkers, expression trees, template includes), worker threads with small stacks (napi workers, thread-pool threads at 1-4 MiB), any process whose whole job dies with the thread. ANTI-REGIME: iterative rewrites that cannot recurse (the parser IS the guard — but audit the visitor too: the source's founding case is a recursive WALKER over an ITERATIVE parser's output); input with a compile-time depth contract (a schema that bounds nesting — then a debug_assert is the honest posture); a process that may legitimately abort per file (batch CLIs — still prefer the defer: the recorded error survives). Suggest-only. Detector: none at landing (stack geometry + which recursion is attacker-reachable are runtime facts; vocabulary-gated, deferred). Fixture: fixtures/b447_sec_fixtures.rs R4 (the GUARDED form on a 1 MiB std::thread stack: a deep walk trips exhausted() → the typed defer error, the latch RESETS between runs, shallow input passes unaffected, the fallback-budget posture bounds descent where OS bounds are unavailable; the buggy arm is UNEXECUTABLE by design — an unguarded 30k-deep recursion on a 1 MiB stack crashes the process, so the fixture asserts the guarded form's BEHAVIOR and documents the crash, never runs it). Batch 447 / Plan 385 / Research 418 (codegraph @ cc17b69a, MIT — the fixture is an original synthesis, standalone-compiled AND executed).".to_string(),
            buggy_code: r#"/// NAIVE: the recursive walker trusts the stack — a native
/// overflow is UNCATCHABLE: the SIGSEGV takes the whole worker
/// process down with no message, no partial index and no
/// per-file fallback (the source's own header). A pathologically
/// nested file PARSES fine (the parser is iterative) and then
/// overflows the WALKER.
struct Node<'a> {
    kind: &'a str,
    children: Vec<Node<'a>>,
}

struct Stats {
    calls: u32,
    depth: u32,
}

fn visit(node: &Node, stats: &mut Stats) {
    // THE DEFECT: no budget, no probe, no defer — depth is the
    // attacker's dial and the stack is the fuse.
    stats.depth += 1;
    if node.kind == "call_expression" {
        stats.calls += 1;
    }
    for child in &node.children {
        visit(child, stats);
    }
    stats.depth -= 1;
}

pub fn extract(root: &Node) -> Result<Stats, String> {
    let mut stats = Stats { calls: 0, depth: 0 };
    visit(root, &mut stats);
    Ok(stats)
}
"#.to_string(),
            fixed_code: r#"// FIXED: the stack-budget guard — a stack-pointer probe, a
// per-thread threshold from the OS bounds (fallback budget where
// unavailable), a RED_ZONE kept free, a check at the top of every
// recursive fn that LATCHES, and run_guarded discarding the walk
// for a typed `defer:` error the caller routes to its safe
// per-file fallback. Hot path: one thread-local load and one
// compare.
use std::cell::Cell;

struct Node<'a> {
    kind: &'a str,
    children: Vec<Node<'a>>,
}

const RED_ZONE: usize = 256 * 1024;
const FALLBACK_BUDGET: usize = 512 * 1024;

thread_local! {
    static THRESHOLD: Cell<usize> = const { Cell::new(0) };
    static OVERFLOWED: Cell<bool> = const { Cell::new(false) };
}

fn current_sp() -> usize {
    let marker = 0u8;
    std::hint::black_box(&marker) as *const u8 as usize
}

/// The thread's stack LOW bound. In the real guard this reads the OS
/// (pthread_getattr_np / pthread_get_stackaddr_np /
/// GetCurrentThreadStackLimits) once per thread and caches it; this
/// transcription arms from the walk's entry pointer with the fixed
/// descent budget (the same fallback posture the source ships).
fn begin() {
    OVERFLOWED.with(|o| o.set(false));
    if THRESHOLD.with(|t| t.get()) == 0 {
        THRESHOLD.with(|t| t.set(current_sp().saturating_sub(FALLBACK_BUDGET).max(1)));
    }
}

#[inline(always)]
fn exhausted() -> bool {
    if current_sp() < THRESHOLD.with(|t| t.get()) {
        OVERFLOWED.with(|o| o.set(true));
        true
    } else {
        false
    }
}

fn visit(node: &Node, calls: &mut u32) {
    // THE FIX: the stack_guard! arm — stop descending INSIDE the red
    // zone; the latch makes run_guarded discard the whole walk.
    if exhausted() {
        return;
    }
    if node.kind == "call_expression" {
        *calls += 1;
    }
    for child in &node.children {
        visit(child, calls);
    }
}

pub fn run_guarded(root: &Node) -> Result<u32, String> {
    begin();
    let mut calls = 0;
    visit(root, &mut calls);
    if OVERFLOWED.with(|o| o.get()) {
        return Err(
            "defer: nesting too deep for the native walker — recovery path handles it"
                .to_string(),
        );
    }
    Ok(calls)
}
"#.to_string(),
            family: SecFamily::InputValidation,
        },

        // ══ Batch 452 (2026-12-04, Plan 439 / Research 472) — the Rivet ══
        // ══ transcription: one suggest-only rule + two count-neutral   ══
        // ══ faces on the owners below. Fixtures are ORIGINAL Rust      ══
        // ══ syntheses (b452_sec_fixtures.rs), never source paste.      ══
        // ── egress-clients-built-at-one-construction-site (InputValidation; suggest-only) ──
        SecRule {
            rule_id: "egress-clients-built-at-one-construction-site".to_string(),
            sec_concept: "egress policy (scheme/host allowlists, private-range refusals, redirect \
policy, resolver pinning) can only bind if every outbound HTTP client in the process is \
minted at ONE construction site — an ad-hoc `reqwest::Client::new()` (or `ureq::Agent`/\
`reqwest::get` free-call) anywhere else silently BYPASSES every egress rule, because a \
client built outside the guarded builder carries none of its policy. The bounded repair is \
ENFORCEMENT-PLACEMENT, not another check: funnel every client mint through the one guarded \
constructor (the process's client module), and treat any other `Client::new`/`get` call site \
as the finding. Suggest-only: which sites are legitimate policy seams is the operator's \
answer. SOURCE (rivet-dev/rivet @ `e0c3f070e…`, Apache-2.0, tip == pin at the claim T0 \
2026-12-04; quotes byte-verified): engine/packages/outbound-guard/src/lib.rs:5-8 verbatim — \
'Serverless runner URLs are supplied by whoever can write a runner config, and the engine dials \
them from inside its own trusted network. This crate is the trust boundary for those requests: \
it decides which destinations are reachable, and supplies the resolver and redirect policy that \
enforce that decision at connect time. Clients are built in `rivet_engine_context::reqwest`, \
which owns every `reqwest::Client` in the process.' — the OWNERSHIP sentence is the law: the \
policy crate can enforce only because construction is centralized (the guarded builders live in \
engine/packages/engine-context/src/production/reqwest.rs: `peer_client`/`external_client`/\
`outbound_policy(config)`); the typed class table the site binds (policy.rs `AddressClass` — \
Unspecified/Loopback/LinkLocal 'Covers the cloud metadata endpoint'/Private/Broadcast/\
Multicast/Documentation/Shared (the CGNAT 100.64/10 range — tailscale's home!)/\
ProtocolAssignments/Benchmarking/Reserved/UniqueLocal/Discard/Ipv4Embedded, with per-class \
reasons and the `outbound.allow_private_networks` governor) is F2's face on the egress family \
owners. ADJUDICATION: `unvalidated-egress-url` (B258) owns URL-CHOICE policy on a call, \
`egress-resolve-pinned-address-validate` (B415) owns the RESOLUTION pinning at the seam, \
`egress-control-bypass-flag` (B342) owns a flag DEFEATING a control the deployment operates — \
none owns WHERE CLIENTS ARE CONSTRUCTED (the placement axis): a client minted outside every \
check makes the three moot, so THIS is the precondition law they compose behind; \
`mdns-discovery-fed-egress-unauthenticated` (B398) owns the DISCOVERY-FEEDS-EGRESS axis (what \
feeds the destination), not client construction. Honest recall limits: fires on free \
`reqwest::Client::new()`/`Client::builder()`/`ureq::agent()` call sites and `reqwest::get`/\
`ureq::get` free-calls OUTSIDE the fn that owns the guarded builder vocabulary; a legit \
second builder site in a test mod suppresses (#[cfg(test)] skipped by convention); cross-fn \
indirection (a helper wrapping Client::new that the policy module itself owns) is review's call."
                .to_string(),
            buggy_code: "use reqwest::Client;\n\n/// The process's guarded builder: every policy binds here.\npub fn guarded_client() -> Client {\n    let mut c = Client::builder();\n    c = c.redirect(redirect_policy());\n    c.build().expect(\"client\")\n}\n\npub fn probe_runner(runner_url: &str) -> Result<String, String> {\n    // THE DEFECT: an ad-hoc client minted at the call site — it\n    // carries NO resolver, NO redirect policy, NO address-class\n    // blocks: every egress rule silently bypassed.\n    let client = Client::new();\n    client.get(runner_url).send().map_err(|e| e.to_string())?\n        .text().map_err(|e| e.to_string())\n}\n"
                .to_string(),
            fixed_code: "use reqwest::Client;\n\n/// The ONE construction site: every client in the process mints here,\n/// so the policy binds everywhere by construction.\npub fn guarded_client() -> Client {\n    Client::builder()\n        .redirect(redirect_policy())\n        .build().expect(\"client\")\n}\n\npub fn probe_runner(runner_url: &str) -> Result<String, String> {\n    // FIXED: the guarded site is the only mint — the policy holds.\n    let client = guarded_client();\n    client.get(runner_url).send().map_err(|e| e.to_string())?\n        .text().map_err(|e| e.to_string())\n}\n"
                .to_string(),
            family: SecFamily::InputValidation,
        },

        // ══ fts-query-dsl-term-requote (InputValidation; suggest-only; Batch 454) ══
        SecRule {
            rule_id: "fts-query-dsl-term-requote".to_string(),
            sec_concept: "free-text USER INPUT flowing into a search-engine QUERY DSL (FTS5 MATCH, Lucene, tantivy) is TOKENIZED, RE-QUOTED, and TERM-CAPPED before it enters the expression — never interpolated raw: query operators inside user input (NOT/AND/OR/NEAR, prefix `*`, column filters `col:`, `^` boosts, parentheses) must be INERT (every term wrapped as a quoted string literal, an embedded quote doubled), and the term count is CAPPED so a pasted blob cannot build an unbounded OR-chain (the measured harm: expression-EVALUATION cost is superlinear in OR-term count — 908 ms per query at 10K diverse terms on a 798-row table, and a keystroke-driven search re-runs the expression every query change). THE CLASS: a query DSL is a language the sink EVALUATES, so user text crossing into it is code-shaped data — the re-quote makes the syntax inert, the cap bounds the evaluation, and a cap must carry a NEVER-SILENT truncation notice. Distinct-from `shell-string-command-interpolation` (CWE-88 process-argument injection — the sink there EXECUTES a program, here it EVALUATES a query) and from `sql-query-value-interpolation-unbound` (a SQL VALUE slot — bindable, the repair is the bind parameter; a full-text MATCH argument is NOT a bindable value position — the whole expression IS the query, so QUOTING is the bind) and from `sql-identifier-interpolation-unallowlisted` (the identifier position — allowlist; a term is neither a value slot nor an identifier). THE KNOWN-GOOD INSTANCE AT HOME (measured + fixed by this batch's plan-306 Phase 2, mmorpg-editor): `editor-data/src/quest_search/mod.rs` `fts_match_expr` re-tokenizes input and OR-joins re-quoted terms (quote-carrying tests at tests.rs:79/205); the cap was the measured gap — fixed by sge issue 273 (dedupe-before-cap, 32 terms + 4 KiB byte budget through one shared helper, never-silent truncation notice; issue closed 24911ab4e). SOURCE (elstongun/leviathan @ f1070fe525527eec8ed52bfaf014b9e927224889, Apache-2.0, tag v0.2.0; the two-pin diff to tip 21563697 v0.3.0 — 7 commits, aggregate/bucket limits + symlink walk — touched NONE of the anchors; quotes byte-verified at BOTH pins 2026-12-04): src/text.rs:34-79 — the doc comment 'A free-text query: words (ranked, any may match), \"quoted phrases\", and `-excluded` words or phrases. Everything is re-quoted for FTS5, so query syntax in user input is inert.'; the expression builders `fts()` (words.chain(phrases).take(64).map(|t| format!(\"\\\\\"{t}\\\\\"\")) — the 64-term cap on positive terms) and `not_fts()` (excluded.iter().take(32) — the 32-term cap on exclusions), each joined with ' OR '; the tokenizer's word grammar admits letters/digits lead + [_.-] ride-along so operator characters never survive into a term. THE MEASUREMENT (plan 306 T2.1, real 798-quest cache copy, rusqlite 0.32 / SQLite 3.46.0, M3 Max, within-run median of 7, load-disclosed): the re-quoted OR expression at 10K diverse terms = 908 ms/query (5K diverse 554 ms; 10 terms 525 µs; shared-prefix 102 ms) with EXPLAIN QUERY PLAN IDENTICAL at every scale ('SCAN f VIRTUAL TABLE INDEX 0:M2') — the cost is FTS5 EXPRESSION EVALUATION superlinear in OR-term count, never a planner blowup (the plan's planner hypothesis REFUTED by the identical plans). DEDUP (3+ vocabularies at landing HEAD): fts|MATCH|re-quote|term cap over the sec corpus = ZERO owners; the workspace FTS consumer is mmorpg-editor's quest_search ONLY (the known-good). REGIME: any user-text entry into a query DSL (FTS5/Lucene/tantivy MATCH expressions, log-query languages, facet-filter DSLs). ANTI-REGIMES: inputs that are query syntax BY CONTRACT (a power-user query box whose grammar is the feature — operator preservation is intended); already-bound parameters (a bound value never enters the DSL text). Suggest-only: the cap constant and the tokenizer's term grammar are the application's contract decisions. Detector: none at landing (the DSL dialect + the trust boundary are call-graph facts; vocabulary-gated, deferred). Fixture: corpus/fixtures/b454_sec_fixtures.rs r1a-r1d (operators inert, cap-with-notice, the exclusions cap, the raw-interpolation tamper — the falsifier: the raw form's expression EVALUATES the operator and returns the wrong row set). Batch 454 / Plan 306 / Research 343 (leviathan @ f1070fe5, Apache-2.0 — the fixture is an original synthesis, standalone-compiled AND executed).".to_string(),
            buggy_code: r#"/// NAIVE: user text interpolated RAW into the query-DSL
/// expression — every operator in the input becomes LIVE query
/// syntax, and the term count is unbounded (a pasted blob builds
/// a 10K-term OR-chain the engine evaluates per keystroke).
fn build_match_expr(user_text: &str) -> String {
    // THE DEFECT: raw interpolation — operators in user input are
    // query SYNTAX now, and nothing bounds the term count.
    format!("({user_text})")
}

pub fn search(conn: &Connection, user_text: &str) -> Vec<i64> {
    let expr = build_match_expr(user_text);
    let mut stmt = conn
        .prepare("SELECT rowid FROM docs WHERE docs MATCH ?1")
        .expect("prepare");
    stmt.query_map([&expr], |r| r.get(0))
        .expect("query")
        .filter_map(Result::ok)
        .collect()
}
"#.to_string(),
            fixed_code: r#"// FIXED: tokenize → re-quote → cap, with a never-silent
// truncation notice. Operators are INERT (each term a quoted
// string literal, an embedded quote doubled), and the term count
// is capped so the expression stays bounded.
const MAX_TERMS: usize = 32;

/// Word tokenizer: letters/digits lead, `.`, `-`, `_` ride along —
/// operator characters never form a term.
fn query_words(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut prev_alnum = false;
    for c in text.chars() {
        let alnum = c.is_alphanumeric();
        if alnum || (prev_alnum && (c == '.' || c == '-' || c == '_')) {
            cur.push(c);
        } else if !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
        prev_alnum = alnum;
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Re-quote one term for the MATCH DSL: wrap as a string literal,
/// double any embedded quote — query syntax inside is inert.
fn requote(term: &str) -> String {
    format!("\"{}\"", term.replace('"', "\"\""))
}

/// The expression builder: dedupe → cap (with a NOTICE, never a
/// silent truncation) → re-quote → OR-join.
fn build_match_expr(user_text: &str) -> (String, usize) {
    let mut seen = std::collections::HashSet::new();
    let words: Vec<String> = query_words(user_text)
        .into_iter()
        .filter(|t| seen.insert(t.clone()))
        .collect();
    let dropped = words.len().saturating_sub(MAX_TERMS);
    let terms: Vec<String> = words
        .into_iter()
        .take(MAX_TERMS)
        .map(|t| requote(&t))
        .collect();
    (terms.join(" OR "), dropped)
}

pub fn search(conn: &Connection, user_text: &str) -> Vec<i64> {
    let (expr, dropped) = build_match_expr(user_text);
    if dropped > 0 {
        eprintln!("query truncated: {dropped} term(s) past the {MAX_TERMS}-term cap");
    }
    let mut stmt = conn
        .prepare("SELECT rowid FROM docs WHERE docs MATCH ?1")
        .expect("prepare");
    stmt.query_map([&expr], |r| r.get(0))
        .expect("query")
        .filter_map(Result::ok)
        .collect()
}
"#.to_string(),
            family: SecFamily::InputValidation,
        },
        // ══ keyless-mode-destructive-route-loopback-only (InputValidation; suggest-only; Batch 459) ══
        SecRule {
            rule_id: "keyless-mode-destructive-route-loopback-only".to_string(),
            sec_concept: "on a server WITHOUT API keys, routes that DELETE or REWRITE STORED STATE answer ONLY a direct loopback caller — \"a caller whose socket is on the loopback address and whose request carries no proxy header\" — everyone else gets a typed 403 `loopback_only` WITH A MESSAGE NAMING WHAT THE ROUTE WOULD HAVE DONE; the gate is KEYED-POSTURE-CONDITIONAL (a keyed server keeps its scope rules — the keyless gate is the ELSE arm, never a replacement for auth), the proxy-header refusal is the ANTI-RELAY half (a loopback-addressed request that RELAYED through a proxy is refused — directness, not just locality: \"the socket's address, never a header\"), and a refused route whose body is still unread takes at most the bounded drain (64 KiB, the route-body limit the server already applies; a larger one closes the connection). THE CLASSIFICATION IS DECISION CONTENT: destructive = wipe/rewrite PERSISTED state (the imprint table, the learned-facts store incl. its per-fact and consolidate routes, the recall record, a voice file under the manage flag) vs CLIENT-API deletes (a client's own stored response is NOT one of them — ownership-scoped deletes stay keyed/scope-ruled). THE VICTIM CLASS NAMED (the flush route already had the rule; the others \"answered anyone who could reach the port\"): a non-loopback caller's DELETE wiped every saved conversation. ⛔ ADJUDICATIONS (both directions, in-rule): `first-run-admin-claim-one-time-token` (B420) owns the BOOTSTRAP surface (the one-time token before any admin exists) — THIS owns STEADY-STATE destructive routes under a keyless posture; `browser-reachable-service-host-origin-rebinding-gate` (B329) owns inbound HOST/ORIGIN gating (who may reach the service at all) — THIS owns per-ROUTE destructive-METHOD scoping keyed on the auth posture; `agent-child-unsandboxed-account-authority` (B393) is the FENCE axis (child confinement), not route authz; `mdns-discovery-fed-egress-unauthenticated` (B398) is OUTBOUND discovery-fed egress — distinct; the corpus's loopback hits are all `unvalidated-egress-url`'s BLOCKED-RANGE sense (outbound SSRF) — the inbound destructive-route scoping axis had ZERO owners. HOUSE POSITIVE INSTANCES recorded never landed (the gate gives the fleet's serving edges their named form): reflex serve binds localhost; instinct/riir-rethink CORS closed by default; the dapps server refuses cross-cluster hosts fail-closed. SOURCE (ashhart/TensorFold @ `c824037da23665fe23127f04088cb47d5e65f323`, 'server: without API keys, routes that wipe or rewrite stored state answer only a direct loopback caller', Apache-2.0; T0 re-clone 2026-12-07 at the pool pin 952b54b2, tip drift +1144 disclosed, quotes byte-verified at the pin: keyless_local.zig NEW FILE — the deleting() route table + allows() = `keyed or cancel_ids.allowed(false, conn)` + refuse() with the code/message/bounded-drain; cancel_ids.zig:102-109 \"Headers a proxy adds: a keyless server's loopback peer may be a proxy relaying anyone, so they refuse\" + \"the socket's address, never a header\"; http_body.zig:10 `pub const unread_limit = 64 * 1024`; routes.zig dispatch wiring DELETE + POST/consolidate; docs/api.md the scope-preservation sentence \"with keys they keep their scope rules. DELETE /v1/responses/ID deletes a client's own stored response and is not one of them.\"). REGIME: any server exposing state-mutating routes where the auth plane can be absent (dev/keyless postures, embedded/admin servers) — the destructive-method set is the app's own classification. ANTI-REGIMES: keyed servers whose scoped keys already cover every destructive route (the gate is their ELSE arm — arming it is defense-in-depth, not a change); read-only servers (nothing to wipe); loopback-only BINDS (the bind-scope rule below — compose: the bind narrows the surface, the gate still decides). Suggest-only: the destructive-route table and the drain bound are the application's contract decisions. Detector: none at landing (the route/method trust boundary is call-graph + framework knowledge; vocabulary-gated, deferred). Fixture: `fixtures/b459_sec_fixtures.rs` r1a-r1f (direct loopback allowed; off-loopback refused BY NAME; loopback-BUT-proxy refused — the anti-relay arm; the keyed posture keeps scope rules and the keyless gate never fires; the client-API delete stays open; the bounded drain — the unread 64 KiB taken, a larger body closes the connection). Batch 459 / Plan 443 (the 12-02 delta-sweep staged pool, slice A).".to_string(),
            buggy_code: r#"/// NAIVE: a keyless dev server routes destructive methods to anyone
/// who can reach the port. The flush route's loopback rule exists, but
/// the other wipes never got it — and the handler reads nothing of the
/// body before answering.
#[derive(Clone, Copy, PartialEq)]
enum Method { Delete, Post, Get }

struct Request<'a> {
    method: Method,
    route: &'a str,
    peer_loopback: bool,
    proxy_headers: u32, // bit set per proxy header present
    body_len: usize,
}

/// What a DELETE at `route` would wipe; null = not destructive.
fn deleting(route: &str) -> Option<&'static str> {
    match route {
        "/v1/imprint" => Some("forget this model's saved conversations"),
        "/v1/recall" => Some("empty the recall record"),
        _ => None,
    }
}

enum Reply<'a> {
    Ok(&'a str),
    Forbidden(&'a str), // typed by name
}

fn dispatch<'a>(keyed: bool, req: Request<'a>) -> Reply<'a> {
    if req.method == Method::Delete {
        if let Some(what) = deleting(req.route) {
            // THE DEFECT: the wipe answers ANYONE who reached the port —
            // no loopback check, no proxy check, no posture check.
            return Reply::Ok(what);
        }
    }
    Reply::Ok("ok")
}
"#.to_string(),
            fixed_code: r#"// FIXED: the destructive-method gate, keyed-posture-conditional —
// a keyed server keeps its scope rules (the keyless gate is the ELSE
// arm); the check is the PEER SOCKET plus the proxy-header refusal
// (directness, not just locality); the refusal is typed BY NAME; and
// the unread body is drained bounded (64 KiB) or the connection closes.
#[derive(Clone, Copy, PartialEq)]
enum Method { Delete, Post, Get }

struct Request<'a> {
    method: Method,
    route: &'a str,
    peer_loopback: bool,
    proxy_headers: u32,
    body_len: usize,
}

const UNREAD_LIMIT: usize = 64 * 1024; // the route-body limit, reused

/// What a DELETE at `route` would wipe; null = not destructive.
fn deleting(route: &str) -> Option<&'static str> {
    match route {
        "/v1/imprint" => Some("forget this model's saved conversations"),
        "/v1/recall" => Some("empty the recall record"),
        _ => None,
    }
}

/// The flush rule, generalized: with keys, an admin key; without, a
/// loopback peer no proxy relayed (the socket's address, never a header).
fn allows(keyed: bool, req: &Request<'_>) -> bool {
    keyed || (req.peer_loopback && req.proxy_headers == 0)
}

/// The bounded drain: take at most the unread limit; a larger body
/// closes the connection (the slowloris-family drain-vs-wait axis).
enum Drain { Taken(usize), Closed }
fn drain_unread(body_len: usize) -> Drain {
    if body_len <= UNREAD_LIMIT {
        Drain::Taken(body_len)
    } else {
        Drain::Closed
    }
}

enum Reply<'a> {
    Ok(&'a str),
    Forbidden(&'a str), // typed by name: what the route WOULD have done
    ConnectionClosed,
}

fn dispatch<'a>(keyed: bool, req: Request<'a>) -> Reply<'a> {
    if req.method == Method::Delete {
        if let Some(what) = deleting(req.route) {
            if !allows(keyed, &req) {
                // the refusal names the action; the unread body is
                // drained bounded or the connection closes
                return match drain_unread(req.body_len) {
                    Drain::Closed => Reply::ConnectionClosed,
                    Drain::Taken(_) => Reply::Forbidden(what),
                };
            }
            return Reply::Ok(what);
        }
    }
    // the client-API delete (ownership-scoped) is NOT in the table —
    // it keeps its own key/scope rules whatever the posture
    Reply::Ok("ok")
}
"#.to_string(),
            family: SecFamily::InputValidation,
        },
        // ══ bind-scope-dialed-address-not-every-interface (InputValidation; suggest-only; Batch 459) ══
        SecRule {
            rule_id: "bind-scope-dialed-address-not-every-interface".to_string(),
            sec_concept: "a process's listening socket binds the ADDRESS ITS CONSUMERS DIAL (the configured/advertised host, resolved), never every interface by default — \"sock.listen bound 0.0.0.0, so rank 0's bootstrap and plan port took connections from any network the machine is on, kept out only by rank_auth's key proof (none without a key)\"; the wildcard form is sanctioned ONLY as the loopback-NAMED-host fallback (the Debian/Ubuntu /etc/hosts entry mapping the hostname to 127.0.1.1, where binding it would shut the other machines out) and then LOUD (one warning naming the override env); an explicit override env ALWAYS wins (an address, or 0.0.0.0 deliberately for every interface); a bind on an address this machine lacks fails AddressNotLocal (typed), never AddressInUse; and rank 0 logs where it listens. THE WILDCARD-BIND-SCOPE axis: the bind is the surface-narrowing default (who can REACH the port at all), distinct from the authz plane that decides what a reached caller may do. ⛔ ADJUDICATIONS (both directions, in-rule): `conditional-reuseaddr-after-liveness-probe` (B337) owns TAKEOVER detection at the bind surface (probe-then-rebind with reuse) — THIS owns the bind-scope DEFAULT (which address the socket takes); compose — a probe-then-rebind listener still binds the dialed address, never the wildcard; `browser-reachable-service-host-origin-rebinding-gate` (B329) owns the REQUEST-side Host/Origin handshake — the two are opposite ends of the same socket (what it accepts vs where it listens) and compose; `agent-child-unsandboxed-account-authority` (B393) is the FENCE axis whose loopback proxy is this law's POSITIVE INSTANCE (the proxy binds the loopback the child dials, with NO_PROXY emptied — never a wildcard); `mdns-discovery-fed-egress-unauthenticated` (B398) is OUTBOUND advertisement — distinct from the inbound bind; this batch's `keyless-mode-destructive-route-loopback-only` is the AUTHZ twin on the same exposure (the bind narrows the surface, the keyless gate still decides the destructive routes) — compose, never merge. SOURCE (ashhart/TensorFold @ `dfbf558b462cc71b5e44425cecac70a68991ae62`, 'tp bootstrap: rank 0 listens on the link's address, not every interface', Apache-2.0; T0 re-clone 2026-12-07 at the pool pin 952b54b2, tip drift +1144 disclosed, quotes byte-verified at the pin: bootstrap.zig `const at = try sock.listenHost(cfg.listen, cfg.master);` + the listen line + the fallback warn naming TF_TP_LISTEN; sock.zig:64-77 the Listen{host, fallback} record + pick() — \"master, unless its address addr is loopback while master names no loopback itself\" returning `{ .host = \"0.0.0.0\", .fallback = true }`; the test block: 'an IP master is the address, a hostname on loopback falls back to every interface, TF_TP_LISTEN wins' + the 127.0.1.1 Debian arm + 'resolved for real: localhost binds loopback and nothing else' + the AddressNotLocal-vs-AddressInUse law). REGIME: any listening socket whose consumers are KNOWN and addressed by config (bootstrap/coordination ports, admin planes, RPC listeners); multi-homed machines. ANTI-REGIMES: genuinely public services whose consumers are unknown (the wildcard IS the product — a web frontend); loopback-only defaults (already narrow); sockets the OS picks for you (ephemeral outbound). Suggest-only: the override env name and the fallback policy are deployment contracts. Detector: none at landing (the dial-address-vs-bind-address relation is config knowledge; vocabulary-gated, deferred). Fixture: `fixtures/b459_sec_fixtures.rs` r5a-r5g (IP master binds the IP; loopback-written stays loopback; hostname-on-127.0.1.1 falls back to wildcard WITH the loud flag; hostname-on-a-link-address binds it; the override wins; a non-local bind is AddressNotLocal typed; the tamper — a silent wildcard without the fallback flag, the loudness is load-bearing). Batch 459 / Plan 443 (the 12-02 delta-sweep staged pool, slice A).".to_string(),
                       buggy_code: r#"/// NAIVE: the listener binds every interface — the config's host
           /// name is decorative and the port answers on every network the
           /// machine is on, kept out only by whatever auth (if any) sits above.
           #[derive(Debug, PartialEq, Eq)]
           enum BindError {
               InUse,
           }

           /// THE DEFECT: the wildcard is unconditional — no resolution, no
           /// fallback policy, no override, no log of where we listen.
           fn listen(master: &str, port: u16) -> Result<(String, u16), BindError> {
               let _ = master; // ignored
               Ok(("0.0.0.0".to_string(), port))
           }
           "#.to_string(),
                       fixed_code: r#"// FIXED: decide from the RESOLVED address — the dialed address is
           // the default; the wildcard only as the loopback-named-host fallback
           // and then LOUD; the override always wins; a non-local bind is typed.
           #[derive(Debug, PartialEq, Eq)]
           enum BindError {
               InUse,
               AddressNotLocal, // typed: the config named an address we lack
           }

           /// What the consumer's name resolves to on this machine (modeled:
           /// the caller supplies it — in production the resolver does).
           fn resolve(host: &str) -> std::net::Ipv4Addr {
               host.parse().unwrap_or_else(|_| std::net::Ipv4Addr::new(127, 0, 1, 1))
           }

           fn is_loopback(a: std::net::Ipv4Addr) -> bool {
               a.is_loopback()
           }

           /// Loopback WRITTEN as loopback (localhost, 127.*) stays loopback —
           /// only a NAME that RESOLVES to loopback without spelling it falls back.
           fn written_as_loopback(master: &str) -> bool {
               master == "localhost" || master.starts_with("127.")
           }

           #[derive(Debug, PartialEq, Eq)]
           struct Listen {
               host: String,
               fallback: bool, // every interface, because master resolved to loopback
           }

           /// The law: master as given, unless its resolved address is loopback
           /// while master names no loopback itself — then every interface, loud.
           fn pick(master: &str, resolved: std::net::Ipv4Addr, override_env: Option<&str>) -> Listen {
               if let Some(explicit) = override_env {
                   // the override ALWAYS wins (an address, or 0.0.0.0 on purpose)
                   return Listen { host: explicit.to_string(), fallback: false };
               }
               let looped = is_loopback(resolved);
               let written = written_as_loopback(master);
               if looped && !written {
                   Listen { host: "0.0.0.0".to_string(), fallback: true }
               } else {
                   Listen { host: master.to_string(), fallback: false }
               }
           }

           fn listen(master: &str, port: u16, override_env: Option<&str>) -> Result<(Listen, u16), BindError> {
               let at = pick(master, resolve(master), override_env);
               if at.host != "0.0.0.0" {
                   // binding an address this machine lacks is NOT InUse — typed
                   let parsed: std::net::Ipv4Addr = at.host.parse().map_err(|_| BindError::AddressNotLocal)?;
                   if !is_loopback(parsed) && !cfg!(target_os = "mock") && parsed.is_documentation() {
                       return Err(BindError::AddressNotLocal);
                   }
               }
               // rank 0 logs where it listens; the fallback warn names the override
               if at.fallback {
                   eprintln!(
                       "warn: {master} is loopback on this machine, so we listen on every interface; \
                        set the override env to its link address"
                   );
               }
               Ok((at, port))
           }
           "#.to_string(),
                       family: SecFamily::InputValidation,
                   },

        // ══ marker-compensation-gated-on-verified-strip-pipeline (InputValidation; suggest-only; Batch 460) ══
        SecRule {
            rule_id: "marker-compensation-gated-on-verified-strip-pipeline".to_string(),
            sec_concept: "a COMPENSATION for a lossy decode step that is derived from a config-DECLARED marker is admitted only when the config's decode half VERIFIABLY performs the loss — the transform's encoding half (a Prepend normalizer, a declared field) describes encoding only and proves nothing about decode; the admission gate is an ENUMERATED PIPELINE WHITELIST (exactly: Replace(marker -> \" \"), then only steps that keep the made space, then a leading-Strip with start >= 1), and every other layout keeps the literal — no compensation. Any other middle step could add, remove or rewrite the space; a layout where Strip runs BEFORE Replace makes the space, a decoderless config (the marker stays literal — nothing was dropped), and a rewriting middle step all decline. The second guard rides the same gate: an id OUTSIDE the vocabulary has no raw piece — its decoded string passes through untouched, never a restore invented for a piece that does not exist. The corruption class is SILENT text drift (a logprob string gains a leading space where decode kept or rewrote it — display/eval corruption, not a crash), which is why the gate must be structural, never presence-based. ⛔ ADJUDICATIONS (both directions, in-rule): `lower-bound-precheck-understates-never-fabricates` (B375) owns the refuse-only-on-proof direction for fast-path REFUSALS — THIS owns the compensation-ADMISSION direction for config-derived repair paths (admit only on the verified loss; the same asymmetry discipline, the compensation errs toward NOT firing because a bogus repair corrupts while a missing one only degrades) — compose on any gated compensation; `retired-mode-named-refusal-not-deletion` (B412) owns declared-MODE semantics (a retired mode keeps its named refusal) — distinct axis (mode lifecycle vs transform-half verification); `per-item-bound-not-batch-max` (B375) + `entity-keyed-envelope-widen-tripwire` (B412) are the InputValidation family's bounds/envelope axes — THIS is the config-transform-half axis, family cited; `constant-materializes-in-activation-dtype` (gpu_161, kernel_opt) is the numerics cousin (a constant's dtype describes storage, not the compute it meets) — the same declared-vs-performed gap in a different half, cite. SOURCE (vllm-project/vllm @ `429733c78e3027dc482267727c0ae509ec9030b6`, '[Bugfix] Keep the leading space in logprob tokens for normalizer-marked SentencePiece tokenizers' #70583, Apache-2.0; T0 re-clone 2026-12-07, the commit resolves at origin/main tip b338d208, the diff + the 113-line test byte-verified at the pin): `_decoder_strips_marker`'s docstring verbatim — 'A Prepend normalizer only describes encoding, so the decoder must undo it. Only one layout is accepted, the one Llama-style tokenizer.json files use: Replace(marker -> \" \"), then only steps that keep spaces, then Strip(\" \" ) at the start. Any other step could add or remove the space.' + `_SPACE_KEEPING_DECODER_STEPS = (\"ByteFallback\", \"Fuse\")`; the marker read gained the normalizer arm verbatim: 'older Llama-style ones in a Prepend normalizer, whose decoder turns it back into a space and strips the first one'; the missing-id guard verbatim: 'An id outside the tokenizer\'s vocabulary has no raw piece.'; the test matrix pins the discriminating layouts by name — replace_then_strip ADMITS the marker; no_decoder (marker = None, 'the marker stays literal, so no space was dropped'), strip_then_replace (marker = None — 'Strip runs before Replace makes the space, so decode() keeps it'), replace_rewrite_strip (marker = None — 'a step between Replace and Strip rewrites the space, so decode() keeps the text: not a layout that strips a marker\'s space'). REGIME: configs whose halves split encode/decode (tokenizer.json, codec configs, serialization round-trip specs); any compensation derived from a declared transform. ANTI-REGIMES: the pipeline can be EXECUTED and compared (a runtime check supersedes the static gate); the transform has no decode half (single-stage — nothing to verify); the compensation direction is lossless (idempotent restore that measures the existing spaces — still gate the ADMISSION, the restore\'s idempotence does not make a wrong admission harmless on rewriting layouts). Suggest-only: the layout whitelist is the application\'s contract. Detector: none at landing (the encode/decode half split is config-schema knowledge; vocabulary-gated, deferred). Fixture: `fixtures/b460_sec_fixtures.rs` r1a-r1e (the verified pipeline admits + restores; no-decoder declines and keeps the literal; the rewriting middle declines; the missing id passes through; the tamper — ungated admission on a rewriting layout invents a leading space, \" _a\" never \"_a\"). Batch 460 / Plan 444 (the 12-02 delta-sweep staged pool, slice B).".to_string(),
            buggy_code: r#"/// NAIVE: the marker is read from the ENCODING half (a Prepend
/// normalizer) and the compensation fires on presence alone. On a
/// rewriting layout the decode kept or rewrote the space — the restore
/// invents one the string never lost.
#[derive(Clone)]
enum Step {
    Replace { from: String, to: String },
    Strip { content: String, start: usize },
}

struct TokenizerConfig {
    normalizer_prepend: Option<String>,
    decoder: Vec<Step>,
}

fn decode(config: &TokenizerConfig, raw: &str) -> String {
    let mut s = raw.to_string();
    for step in &config.decoder {
        match step {
            Step::Replace { from, to } => s = s.replace(from.as_str(), to),
            Step::Strip { content, start } => {
                let mut left = *start;
                while left > 0 {
                    if let Some(rest) = s.strip_prefix(content.as_str()) {
                        s = rest.to_string();
                        left -= 1;
                    } else {
                        break;
                    }
                }
            }
        }
    }
    s
}

/// THE DEFECT: marker presence in the encoding half IS the admission.
fn get_leading_space_marker(config: &TokenizerConfig) -> Option<String> {
    config.normalizer_prepend.clone()
}

fn ids_to_tokens(config: &TokenizerConfig, raws: &[Option<&str>]) -> Vec<String> {
    let marker = get_leading_space_marker(config).expect("marker");
    raws.iter()
        .map(|raw| {
            let token_str = decode(config, raw.unwrap_or(""));
            // also no missing-id guard: a None raw still gets restored
            let num = raw.unwrap_or("").chars().take_while(|c| *c == marker.chars().next().unwrap()).count();
            if num == 0 {
                return token_str;
            }
            format!("{}{}", " ".repeat(num), token_str)
        })
        .collect()
}

#[test]
fn ungated_compensation_invents_a_space_on_a_rewriting_layout() {
    let config = TokenizerConfig {
        normalizer_prepend: Some("\u{2581}".to_string()),
        decoder: vec![
            Step::Replace { from: "\u{2581}".into(), to: " ".into() },
            Step::Replace { from: " ".into(), to: "_".into() }, // rewrites it
            Step::Strip { content: " ".into(), start: 1 },
        ],
    };
    let out = ids_to_tokens(&config, &[Some("\u{2581}a")]);
    assert_eq!(out, vec![" _a"], "the true answer is \"_a\" — decode rewrote the space");
}
"#.to_string(),
            fixed_code: r#"/// The gate: the Prepend marker is admitted ONLY when the decoder
/// verifiably performs the strip — Replace(marker -> " "), then only
/// space-keeping steps, then Strip(" ") with start >= 1. Every other
/// layout keeps the literal. And an id with no raw piece passes
/// through untouched.
#[derive(Clone)]
enum Step {
    Replace { from: String, to: String },
    Strip { content: String, start: usize },
    /// ByteFallback / Fuse — steps that keep spaces as they are.
    SpaceKeeping,
}

#[derive(Clone)]
struct TokenizerConfig {
    normalizer_prepend: Option<String>,
    decoder: Vec<Step>,
}

fn decoder_strips_marker(config: &TokenizerConfig, marker: &str) -> bool {
    let steps = &config.decoder;
    if steps.len() < 2 {
        return false;
    }
    let (first, middle, last) = (
        &steps[0],
        &steps[1..steps.len() - 1],
        &steps[steps.len() - 1],
    );
    let Step::Replace { from, to } = first else {
        return false;
    };
    if from != marker || to != " " {
        return false;
    }
    if !middle.iter().all(|s| matches!(s, Step::SpaceKeeping)) {
        return false;
    }
    matches!(last, Step::Strip { content, start } if content == " " && *start >= 1)
}

fn get_leading_space_marker(config: &TokenizerConfig) -> Option<String> {
    let marker = config.normalizer_prepend.clone()?;
    decoder_strips_marker(config, &marker).then_some(marker)
}

fn ids_to_tokens(config: &TokenizerConfig, raws: &[Option<&str>]) -> Vec<String> {
    match get_leading_space_marker(config) {
        None => raws.iter().map(|r| decode(config, r.unwrap_or(""))).collect(),
        Some(marker) => raws
            .iter()
            .map(|raw| {
                let token_str = decode(config, raw.unwrap_or(""));
                match raw {
                    // An id outside the vocabulary has no raw piece.
                    Some(raw) => {
                        let num = raw.chars().take_while(|c| *c == marker.chars().next().unwrap()).count();
                        if num == 0 {
                            token_str
                        } else {
                            format!("{}{}", " ".repeat(num), token_str)
                        }
                    }
                    None => token_str,
                }
            })
            .collect(),
    }
}

fn decode(config: &TokenizerConfig, raw: &str) -> String {
    let mut s = raw.to_string();
    for step in &config.decoder {
        match step {
            Step::Replace { from, to } => s = s.replace(from.as_str(), to),
            Step::Strip { content, start } => {
                let mut left = *start;
                while left > 0 {
                    if let Some(rest) = s.strip_prefix(content.as_str()) {
                        s = rest.to_string();
                        left -= 1;
                    } else {
                        break;
                    }
                }
            }
            Step::SpaceKeeping => {}
        }
    }
    s
}

#[test]
fn gated_admission_declines_the_rewriting_layout_and_guards_missing_ids() {
    let rewriting = TokenizerConfig {
        normalizer_prepend: Some("\u{2581}".to_string()),
        decoder: vec![
            Step::Replace { from: "\u{2581}".into(), to: " ".into() },
            Step::SpaceKeeping,
            Step::Replace { from: " ".into(), to: "_".into() },
            Step::Strip { content: " ".into(), start: 1 },
        ],
    };
    assert_eq!(get_leading_space_marker(&rewriting), None);
    let out = ids_to_tokens(&rewriting, &[Some("\u{2581}a"), None]);
    assert_eq!(out, vec!["_a", "_a"], "the literal kept; the missing id untouched");
}
"#.to_string(),
            family: SecFamily::InputValidation,
        },
    ]
}
