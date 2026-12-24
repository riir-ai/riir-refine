//! Entries slice — Batch 609 (2026-12-24): the anemll v0.2.5 delta batch
//! (Plan 602 — Research 607 the controlling record, verdict `c8156bb5` r2
//! AGREE). THE `rust_perf` HALF: TWO measurement-honesty rules:
//!
//! - `benchmark-no-cache-mutation-fails-closed` (measurement-honesty) —
//!   a benchmark/validation posture must fail closed against mutating
//!   host persistent state: the guard is explicit opt-in, every mutation
//!   site (cache purge, compile/audit, shader-cache deletion, ledger
//!   writes, dir creation, debug-log writes, prefix-cache, weights-dir,
//!   saved-pref) checks the guard and refuses typed, and the harness
//!   itself refuses to launch a binary lacking the guard and verifies
//!   the marker at run end.
//! - `persistent-residency-default-gates-on-system-ram` (measurement-honesty)
//!   — a large persistent accelerator-residency/pinned allocation's
//!   DEFAULT arms from total-system-RAM headroom, never a chip-generation
//!   class alone (the cliff fires on the first chip that passes the
//!   chip-class check with less RAM).
//!
//! Faces (5 count-neutral) fold on their OWNERS in this batch: the
//! kernel side rides `entries_gpu_18` (mode-gated barriers),
//! `entries_gpu_222` + `entries_gpu_184` (the cycle-level gate extension),
//! `entries_gpu_185` + `entries_gpu_222` (the conv-fuse pair),
//! `entries_95` (delta suppression), `entries_gpu_63` (the consumer-side
//! drain twin).
//!
//! Fixtures: `corpus/fixtures/b609_perf_fixtures.rs` — ORIGINAL models
//! only, standalone debug AND -O.
use crate::domains::rust_perf::PerfRule;

/// Data table, not logic - grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<PerfRule> {
    vec![
        // ── measurement-honesty: the benchmark harness-hygiene axis ──
        PerfRule {
            rule_id: "benchmark-no-cache-mutation-fails-closed".to_string(),
            name: "a benchmark/validation posture must fail closed against mutating host persistent state — explicit opt-in guard, every mutation site refuses typed, the harness refuses to launch a binary lacking the guard".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r#"// A validation/benchmark runner on a shared box. Nothing stops the
// "validation" from wrecking the host's persistent state: the run purges
// compiled caches to measure cold-start, recompiles model bundles, wipes
// shader caches, appends to a shared ledger, writes debug logs, and
// overwrites the weights directory's saved preferences. A teammate's
// build cache is gone by morning; nobody can say which run did it.
fn run_validation(weights_dir: &Path) -> i32 {
    purge_compiled_caches();            // cold-start "honesty"
    recompile_model_bundles(weights_dir)?;
    wipe_shader_caches();
    ledger_append("validation ok")?;    // shared state, written freely
    write_debug_log(weights_dir)?;
    save_preferences(weights_dir)?;     // overwrites the user's picks
    0
}"#.to_string(),
            fixed_code: r#"// The guard is EXPLICIT opt-in: the runner takes --no-state-mutations
// (never an opt-OUT — a flag the run must ask for, absent by default is
// the free-mutation posture). Every mutation site checks the guard and
// refuses TYPED, naming the site; the happy path is read-only. The
// harness refuses to launch a binary not built with the guard, and the
// run asserts the marker was honored before reporting success.
const StateGuard = struct { no_state_mutations: bool };

fn run_validation(g: &StateGuard, weights_dir: &Path) -> Result<i32, Refusal> {
    if let Err(r) = purge_compiled_caches(g) { return Err(r); }   // typed refusal
    recompile_model_bundles(g, weights_dir)?;
    wipe_shader_caches(g)?;
    ledger_append(g, "validation ok")?;
    write_debug_log(g, weights_dir)?;
    save_preferences(g, weights_dir)?;
    Ok(0)
}

fn purge_compiled_caches(g: &StateGuard) -> Result<(), Refusal> {
    if g.no_state_mutations {
        return Err(Refusal::CacheMutationForbidden("purge_compiled_caches"));
    }
    Ok(do_purge())
}"#.to_string(),
            context_notes: Some(r#"Grade B−/C+, suggestion-only NotBenchable-by-domain (the win metric is HOST-STATE INTEGRITY on a shared box, no validator prices it — the dial9/B136 annotation class; bench_spec None). SOURCE: Anemll/anemll-forge @ 2cddd10d9a6866db36ca75c2b5229456f161a89f (branch qwen4-35B, MIT; commit bdbf70e 'port cache-safe -no_cache_mutations guard and hardened harnesses from db66423'; T0 clone checkout verified HEAD == pin EXACT THIS batch, quotes byte-verified at the pin). THE SOURCE CHAIN (the guard's own doc is the law): ModelDownloader.swift:11-18 verbatim 'Explicit CLI opt-in (`-no_cache_mutations`) for validation/benchmark runs on shared Macs: blocks CoreAI cache audits/purges, Metal/shader cache deletion, legacy path removal, CoreAI ANE bundle compilation/recovery, zero-layer ANE prefill streaming, ledger disk writes/dir creation, and debug log disk writes.' — the guard is a STRUCT (CoreAICacheGuard) with ONE bool read from ProcessInfo.arguments, checked at ~20 sites across HybridEngine.swift (:499/:1514/:1576/:1664/:1757/:1895/:1955/:2263/:2616/:3218/:5206/:5678 — every purge/compile/ledger/log/dir-creation site), Qwen4VisionEncoder.swift (:232/:728-746 — 'throw Qwen4VisionError.executionFailed("-no_cache_mutations forbids CoreAI Vision model loading")' — TYPED refusals naming the site), and App.swift; AND the HARNESS half (bench_m5u_session.sh): the runner verifies the binary CARRIES the guard before launching — :398 verbatim 'ERROR: Binary at $APP_BIN does not include -no_cache_mutations cache-safety protection; refusing to launch.' + :399 'Rebuild with --build from a cache-safe commit or pass a verified -no_cache_mutations binary.' — then arms the flag on EVERY launch (:458/:567), verifies the marker in the run output (:749 'no_cache_mutations': '[NO_CACHE_MUTATIONS] enabled=1' in txt), REFUSES the session if the marker is missing (:866 'if not r.get("no_cache_mutations")'), and fails the whole run rc=2 if any check fails (:711 'then fail explicitly (rc=2) if any launch/hash/correctness check failed'); the summary stamps 'cache_safety': 'verified_no_cache_mutations' or 'UNVERIFIED_MISSING_MARKER' (:1031). GPU_PROFILING.md:26 verbatim 'older pre-`v0.2.5` checkouts lack this guard' — the guard is the VERSION boundary for sharing results. THE LAW (three halves, all load-bearing): (1) EXPLICIT OPT-IN — the no-mutation posture is a flag the run must CARRY, never a default some other flag disables (opt-out defaults are the free-mutation posture; the runner cannot tell a guard-less binary from a guarded one without the launch check); (2) EVERY SITE REFUSES TYPED — the guard is checked at each mutation site (purge, compile, shader-cache delete, ledger append, dir create, debug log, prefix-cache, weights-dir, saved-pref), each refusal NAMES the site, never a silent skip that changes the measured behavior invisibly (a refused purge is a WARM-START posture — the run's report carries the refusal so the numbers are interpretable); (3) THE HARNESS REFUSES A GUARD-LESS BINARY AND VERIFIES THE MARKER — the runner-side check closes the loop: a rebuilt binary that lost the guard cannot launch, and a binary that claims the flag but never prints the marker fails the session rc=2 (the claim is verified by OBSERVABLE OUTPUT, not trusted). RUST SHAPE: a `StateGuard { no_state_mutations: bool }` threaded (or read from a OnceLock of parsed args) through every mutating helper; each helper returns Result<_, Refusal> with a site-naming variant; the runner verifies a build-stamp/marker line in the child's output before accepting results. REGIME: any benchmark, validation, conformance or eval harness that runs on shared developer boxes, CI runners with reusable caches, or machines holding user state — anywhere 'measure cold-start honestly' tempts a purge, anywhere a run writes ledgers/logs/prefs beside real work. ANTI-REGIMES: a sandboxed throwaway environment where mutation is harmless (the guard is then ceremony — the source still ships it because 'shared Macs' are the norm, not the exception); mutation that is the SUT's own isolated temp dir (that is workspace, not persistent host state). COMPOSE-CITES (adjudicated in-rule, never merge): entries_98 `isolated-bench-cache-state-vs-live` owns the MEASUREMENT-cache-state axis (a cache-FLUSHED isolated bench prices predecessor reuse as cold — measure both postures; THIS owns the harness-hygiene axis: whether the run may purge/write host state AT ALL; a run obeying THIS rule and wanting cold-start measures cold another way — a fresh container/sandbox — not by purging shared caches); entries_98 `benchmark-input-distribution-realism` + `gpu-bench-input-values-power-throttling` own input/power axes; entries_84 `harness-lag-canary-invalidates-the-run` owns instrument-health validity; entries_79 family owns timer/noise floors; `bench-ratio-omitted-when-baseline-not-live` owns baseline liveness. DEDUP (re-run at authoring HEAD, 3+ vocabularies over src/): grep 'cache.*mutat|mutat.*cache|no_cache_mutation' over ALL domains' rule_id/name lines → ZERO owners; grep rule_id 'bench|harness' → the enumerated family above, all adjudicated different axes; 'purge|wipe.*cache' over rule bodies → incidental prose only. UPSTREAM: PRESENT at the pin (their landed guard + harness) — decision content, never a PR. THE PRE-REGISTERED FACE FALLBACK (Research 607 R4: 'adjudicates as harness-methodology positive-instance (face) if the T0 fixture finds no Rust-shaped refusal surface') DID NOT FIRE — the refusal surface is std-Rust-expressible end to end (guard struct + typed refusals + marker verification). FIXTURE: corpus/fixtures/b609_perf_fixtures.rs f609_r1_guard_refusal (the guarded runner: armed → every mutation site returns a typed site-naming refusal, zero writes land; disarmed → the sites run and a write-census increments) + f609_r1_runner_launch_gate (the runner-side half: a binary whose output lacks the marker is refused; a binary that claims the flag but omits the marker from its output fails the session — the claim-verified-by-observable-output law) + the tamper arm (a site that skips its guard check under the armed flag is caught by the run-end write-census assert). Batch 609 / Plan 602 / Research 607."#.to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── measurement-honesty: the residency-default gating axis ──
        PerfRule {
            rule_id: "persistent-residency-default-gates-on-system-ram".to_string(),
            name: "a large persistent accelerator-residency/pinned allocation's DEFAULT arms from total-system-RAM headroom, never a chip-generation class alone — the cliff fires on the first chip that passes the class check with less RAM".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r#"// The resident-weights posture is keyed on CHIP GENERATION: the M3
// Ultra / M1 / M2 / A18 class passed, so the 13.3 GiB persistent
// residency set wired by default. Then the M4 shipped — same class
// check passes (the check names chip families, not memory) — and on a
// 24 GB M4 Pro the residency set saturated the GPU wired-memory
// ceiling: decode thrashed 95 -> 20 tok/s for hours of confused
// profiling before anyone looked at RAM.
fn is_resident_default(chip: Chip) -> bool {
    matches!(chip, Chip::M3Ultra | Chip::M1 | Chip::M2 | Chip::A18) // class list
}
fn wire_resident_set(chip: Chip) -> ResidencySet {
    if is_resident_default(chip) { ResidencySet::new(RESIDENT_BYTES) } // 13.3 GiB
    else { ResidencySet::off() }
}"#.to_string(),
            fixed_code: r#"// The DEFAULT consults the resource the ceiling actually binds —
// total physical RAM — beside the class list. A chip the class list
// knows but whose box lacks the RAM headroom boots the streaming
// posture; a box with the headroom gets the fast default. The env
// override still wins (explicit operator intent), and the gate
// decision is logged once at boot.
const RESIDENCY_MIN_SYSTEM_BYTES: u64 = 36 << 30; // the measured cliff line

fn resident_default_armed(total_system_bytes: u64, class_matched: bool, env: Option<bool>) -> bool {
    if let Some(explicit) = env { return explicit; }        // operator intent wins
    class_matched && total_system_bytes >= RESIDENCY_MIN_SYSTEM_BYTES
}
fn wire_resident_set(chip: Chip, total_system_bytes: u64, env: Option<bool>) -> ResidencySet {
    if resident_default_armed(total_system_bytes, is_resident_default(chip), env) {
        ResidencySet::new(RESIDENT_BYTES)
    } else {
        ResidencySet::off() // streaming posture: slower decode, no thrash
    }
}"#.to_string(),
            context_notes: Some(r#"Grade B−, suggestion-only NotBenchable-by-domain (the win metric is decode tok/s retention on a real 24 GB Mac — the thrash is physical; bench_spec None). SOURCE: Anemll/anemll-forge @ 2cddd10d9a6866db36ca75c2b5229456f161a89f (branch qwen4-35B, MIT; commit 58f93e5 'enable m3u_opt + sparse QSA + default chain on M4 and gate 13.3 GiB residency set to >=36 GB Macs'; T0 clone checkout verified HEAD == pin EXACT THIS batch, quotes byte-verified at the pin). THE INCIDENT (docs/RELEASE_NOTES_v0.2.5.md:61 verbatim): 'Gated the `13.3 GiB` persistent `MTLResidencySet` (`Q4H_M3U_RESIDENCY`) default to **`physicalMemory >= 36 GiB`**. On `24 GB` M4 Pro, wiring `13.3 GiB` hit the GPU wired-memory ceiling and thrashed post-18K decode to `20 tok/s`; gating it to `>= 36 GB` restored `106–138 tok/s` while keeping full `2.3–3.0×` 18K prefill acceleration (`550–751 tok/s`).' The research doc (V025_OPTIMIZATIONS.md:81) names the ROOT CAUSE: the class check 'checked only M3 Ultra, M1/M2, and A18, excluding Apple M4...' — adding M4 to the CLASS LIST initially boosted prefill 2.5–3.0× but regressed decode 95 → 20 tok/s because the residency set saturated the 24 GB wired ceiling; the fix is the RAM gate ('Gating default Q4H_M3U_RESIDENCY to physicalMemory >= (36ULL << 30)'), code-verified at q4_metal4_full.inc.mm:9613 verbatim 'const bool default_res = [NSProcessInfo processInfo].physicalMemory >= (36ULL << 30);'. THE LAW: a large persistent residency / pinned allocation / wired-memory set is sized against a resource CEILING that total-system-RAM binds (wired limit, memory pressure, compression cliffs) — so its DEFAULT must consult the measured resource (total physical RAM at boot), never a chip-generation CLASS LIST alone. The class list is a PRIOR about capability, and every new chip invalidates the memory half of the prior: the first chip that passes the class check on a low-RAM box discovers the cliff in production (the source's own follow-up names the generalization verbatim, V025_OPTIMIZATIONS.md:15: 'Resident decode optimizations that assume zero-copy hardwired experts add working-set pressure... making hardware- and RAM-gated defaults mandatory' — the 'hardware- AND RAM-gated' pairing IS the law). RUST SHAPE: `let total = total_system_bytes(); let default = class_matched && total >= THRESHOLD;` at boot, logged once; an explicit env/config override wins over the default (the source keeps Q4H_M3U_RESIDENCY as the override — the gate governs the DEFAULT, not operator intent); the THRESHOLD is a measured constant carried in-rule (36 GiB — the source's own cliff line, provenance never a portable bar: the right headroom fraction is workload-specific, measure your own cliff). REGIME: accelerator residency sets, pinned/wired host allocations, resident-model caches, persistent working sets sized in GiB-class on unified-memory machines. ANTI-REGIMES: small persistent caches (KiB–MiB — never near any ceiling); device-VRAM-gated resources on discrete GPUs (the device's own capacity IS the binding resource there — query it); post-boot ADAPTIVE admission (grow/shrink ladders own the runtime axis — THIS owns only the boot DEFAULT). COMPOSE-CITES (adjudicated in-rule, never merge): entries_119 `memory-headroom-cgroup-honest-not-host-counter` owns the QUOTA axis (container-honest sizing reads the cgroup limit crediting inactive_file back — WHAT counter is honest; THIS owns the DEFAULT-GATING axis (which machines arm the fast posture) — a container-aware total feeding THIS gate is the compose); entries_70 `macos-pressure-reads-footprint-not-rss` owns the OS-COUNTER axis (footprint vs RSS under pressure); entries_84 `gpu-residency-summed-beyond-process-and-cgroup-accounting` owns the ACCOUNTING axis (dedup by drm-client-id); `ane-load-bills-runtime-copy-shape-not-shard-bytes` (ane corpus) owns the LOAD-BILL axis (bill the transformed shape at load — the admission-time sibling; THIS is the boot-default sibling); entries_98 `isolated-bench-cache-state-vs-live` adjacent (cache-state measurement, not sizing). DEDUP (re-run at authoring HEAD, 3+ vocabularies over src/): grep 'residency|MTLResidency|wired' over rule_id/name lines → kernel operand-residency rules only (side-branch-operand-residency-matches-mutation-lifetime, kv-window-device-resident-ring-append, mutable-input-scratch-residency-write-per-call — kernel-operand axes, not boot-default sizing); 'headroom|ram' → entries_119 (quota axis, adjudicated above) + entries_70; 'chip|device.*class' over rule bodies → zero default-gating owners. UPSTREAM: PRESENT at the pin — decision content, never a PR. NOTE of record: m4_avail_memory_bytes() (q4_metal4_full.inc.mm:4260-4266) returns a CONSTANT 4 GiB on non-iOS — the AVAILABILITY probe is a stub while the DEFAULT gate reads the honest physicalMemory total; two different questions (admission headroom vs default gating), the stub folded as a note per Research 607's record row. FIXTURE: corpus/fixtures/b609_perf_fixtures.rs f609_r2_ram_gate (a 24 GB-class total + a matched class list → the streaming posture, no residency wiring; a 64 GB total + the same class → the residency default arms; an explicit override wins on BOTH boxes; the gate decision logged once at boot). Batch 609 / Plan 602 / Research 607."#.to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
