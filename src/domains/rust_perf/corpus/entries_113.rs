// Batch 438 — the unkernel kwemu distill, rust_perf member (Plan 432 /
// Research 465, pithings/unkernel @ `ad2302694d52105f94d9ea5afeaf92ad22deca12`,
// GPL-2.0-or-later core + MIT SDK/page, TIP == PIN at the batch T0 re-clone
// 2026-12-01; every quote below read at the pin). SIX rules: the mode-gated
// host-float fast path with exact flag derivation (arithmetic, the BENCHABLE
// GOAT lead) + the coarse-invalidation/content-revalidate derived-artifact
// law (caching) + the guarded-entry hoist (dispatch) + the cohort warm-count
// admission (caching) + the size-scaled regroup threshold (caching/
// measurement-honesty) + the last-byte tag straddle subsumption (dispatch).
// The batch's faces (F1–F5 + R6/R7) are count-neutral on their owners or
// recorded in the entries' notes; F6 (kwvk-naga) stays NOT LANDED per the
// unlanded-domain law.
//
// Dedup re-verified at landing HEAD `0d922333` (4+ vocabularies per
// candidate, every hit read): R1 vs the exactness family (mantissa-bound
// B418 / reference-round entries_88 / two-float gpu_158 / mxu-scope gpu_161)
// — no mode-gated host-delegation owner; R2 vs entries_49 certifying-token +
// gpu_07 captured-graph — the derived-artifact-survival axis is unowned;
// R3–R5/R8 + F1–F5 greps (`checked entry|per-callsite`, `pageWarm|cohort`,
// `grow threshold|per KiB`, `last byte|straddle`, `fence|locked rmw`,
// `wild slot`, `1-way|associativity variance`, `self-loop closed module`,
// `union.*register|liveness union`, `countdown`) — zero owners either corpus.

use crate::domains::rust_perf::PerfRule;

#[cfg(feature = "rust_perf_bench")]
use crate::domains::rust_perf::bench::BenchSpec;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b438_rules() -> Vec<PerfRule> {
    vec![
        // ── R1: mode-gated host-float fast path + exact flag derivation (the BENCHABLE lead) ──
        PerfRule {
            rule_id: "rne-host-op-fast-path-with-exact-flag-derivation".to_string(),
            name: "when the requested rounding mode is the hardware's own (round-to-nearest-even), a soft-float operation takes a fast path through the host IEEE op gated on the RESULT's operand class — a normal number away from the overflow/underflow boundaries — and derives the inexact flag EXACTLY beside it (TwoSum for add/sub, odd-significand product-length for mul/div/sqrt, a wider exact product for the half-width format); any special result (NaN/inf/zero/subnormal/overflow), a directed mode, or a fused form falls back to the integer path — the host op is the answer, the flag is derived, never guessed".to_string(),
            category: "arithmetic".to_string(),
            buggy_code: r"// A soft-float lane that rounds EVERY result by hand even when the
// hardware op is exactly the requested semantics: the mantissa
// round + flag handling runs per call, ~10-20 branchy ops with
// tininess and tie handling, when RNE is what the silicon does.
#[derive(Clone, Copy)]
struct RoundState {
    frac: u64,
    lsb: u64,
    rem: u64,
    half: u64,
}

fn round_pack(rm: u32, st: RoundState) -> (u64, u32) {
    // RNE: rem > half or tie-to-even; RTZ/RDN/RUP/RMM each their own arm —
    // the branchy per-call round the rule deletes under the mode gate
    let up = if rm == 0 {
        st.rem > st.half || (st.rem == st.half && st.lsb & 1 != 0)
    } else if rm == 1 {
        false
    } else if rm == 2 {
        st.rem != 0
    } else {
        st.rem >= st.half
    };
    let mut flags = 0u32;
    if st.rem != 0 {
        flags |= 1; // inexact
    }
    let frac = if up { st.frac + 1 } else { st.frac };
    (frac, flags)
}

#[inline(never)]
pub fn add_soft(a: u64, b: u64) -> u64 {
    // full unpack -> shift-jam -> add -> normalize -> round_pack -> repack,
    // with NaN/inf/zero arms and flag folding — per call
    let st = RoundState { frac: a & 0xF, lsb: b & 1, rem: b & 0x3, half: 2 };
    let (r, _) = round_pack(0, st);
    std::hint::black_box(r)
}
".to_string(),
            fixed_code: r"// FIXED: the mode gate picks the host op; the result class picks
// fast-vs-slow; the flag is derived exactly from operands that are
// already in registers (TwoSum: err != 0 <=> the add was inexact).
// Everything else (specials, directed modes, fma) still takes the
// integer path — the gate is the RESULT's class, never the inputs'.
#[inline(always)]
fn add_rne_fast(a: u64, b: u64) -> (u64, bool) {
    let x = f64::from_bits(a);
    let y = f64::from_bits(b);
    let r = x + y; // the host op IS round-to-nearest-even
    let rb = r.to_bits();
    let ef = (rb >> 52) & 0x7ff;
    // Normal and away from both ends: no NaN/inf/zero/subnormal result,
    // so the only flag the hardware could raise is inexact — and the
    // TwoSum error recovers it exactly.
    if ef >= 2 && ef < 0x7fe {
        let bv = r - x;
        let av = r - bv;
        let err = (x - av) + (y - bv);
        return (rb, err != 0.0);
    }
    add_slow(a, b)
}

#[inline(never)]
fn add_slow(_a: u64, _b: u64) -> (u64, bool) {
    // full integer path: unpack, shift-jam, normalize, round, flags
    std::hint::black_box((0u64, false))
}
".to_string(),
            context_notes: Some("BENCHABLE GOAT LEAD — bench_spec pre-registered (the plan's falsifier binds the fixture; if the G2 cell lands ParetoDominated/Tie the rule DEMOTES in the landing commit — the B416 ungoat law). SOURCE, verbatim at the pin (pithings/unkernel @ ad2302694d52105f94d9ea5afeaf92ad22deca12, tip == pin at the batch T0 2026-12-01, GPL-2.0-or-later core; decision-content transcription, original fixtures): src/cpu/fpu.zig:13-18 — 'Round-to-nearest-even (the case real code runs in) takes a fast path through host IEEE f32/f64 ops (wasm and x86-64 SSE are both strict RNE) when the result is a normal number away from the overflow/underflow boundaries; the inexact flag is then derived exactly (TwoSum for add, odd-significand tests for mul/div/sqrt, f64-exact products for f32). Anything else (NaN/inf/zero/subnormal/overflow results, directed rounding, f64 fma) uses the integer path. No i128 arithmetic is used, so freestanding wasm builds need no compiler-rt helpers.' THE ADD PATH, fpu.zig:241-275 verbatim shape: `if (rm == RNE) { const x = h(a); const y = h(b); const r = x + y; const rb = @bitCast(r); const ef = expf(rb); if (ef >= 2 and ef < emaxf - 1) { const bv = r - x; const av = r - bv; const err = (x - av) + (y - bv); if (err != 0) fl.* |= NX; return rb; } } return addSlow(a, b, rm, fl);` — the exponent window [2, emaxf-1) IS the operand-class gate (a normal result away from both boundaries excludes NaN/inf/zero/subnormal/overflow by construction, so with a denormal operand raising nothing under the default tininess, IXC is the only flag that can arise). THE MUL PATH, fpu.zig:319-343: exponent window + 'Exact iff the product of the odd significands fits in 53 bits' — oddSig drops factors of two, bitLen(oa)+bitLen(ob) <= mb+1 (or == mb+2 with the product below 2^(mb+1)) certifies exactness; the f32 arm uses the exact f64 product ('const r = @as(f64, h(a)) * @as(f64, h(b)); // exact' + round-trip compare). THE JIT-EMIT TWIN (the same law at the codegen layer): a64/jit/generic.zig:583-592 `inRange` is the same shifted exponent-window test emitted inline, and generic.zig:1011-1012 the emitted cold-path comment verbatim — 'TwoSum (exact without overflow, and with denormals): bb = r - a, err = (a - (r - bb)) + (b' - bb); a zero sum has err = 0.' — while FMADD's double arm runs Dekker TwoProd + Knuth TwoSum over a bounded exponent window 580..1460 (a64/jit.md:269-291). THE GATE-PLACEMENT MEASUREMENT (their own rejected design, a64/jit.md:289-290, 2026-11-24): 'a branch on IXC alone first made the IXC-set path about 12% slower' — testing flags BEFORE the range window taxes the hot arm; the window must gate first. ⛔ ADJUDICATIONS (all three compose, none merge): `exact-accumulation-via-operand-mantissa-bound` (entries_104, B418 tunazip) — THAT bounds OPERAND mantissas under a shared scale so ANY reduction order is bit-identical (order-freedom axis); THIS delegates to the host op when the host op IS the requested semantics (mode-gated SPEED axis; the host's own rounding is the contract, no transform); `reference-round-replicated-in-integer-arithmetic` (entries_88, B375 laya) — THAT replicates a foreign runtime's rounding in integer arithmetic (portability axis); THIS trusts the LOCAL host's IEEE semantics where wasm/x86-64 SSE are strict RNE (the host IS the reference); `device-fp64-absent-two-float-compensated-accumulation` (gpu_158, B370 mlx-learn) — THAT emulates a missing wide lane with two-float compensation (no-host-op axis); THIS uses the host op and derives only the FLAG; `mxu-op-exactness-scoping` (gpu_161) — GPU MMA exactness scoping, same genus different surface; `exact-accumulation`'s sibling note: TwoSum here is a FLAG-DERIVATION instrument (err != 0 ⇔ inexact), never an accumulation substrate — that is gpu_158's law and they compose (a compensated reducer can carry this rule's mode gate for its scalar leaves). REGIME: soft-float / emulated-FP lanes (CPU emulators, wasm runtimes, q16 fixed-point bridges) whose host has IEEE hardware and where round-to-nearest-even is the dominant requested mode; any interpreter dispatching FP ops with flag outputs. ANTI-REGIME: directed-rounding-dominant workloads (the gate never opens — the integer path is the rule there); hosts WITHOUT IEEE hardware (the fast path has no host op to take); contracts requiring flag EXACTNESS under fma (the source refuses it: 'f64 fma uses the integer path'); a lane whose reference semantics differ from the host's own rounding (entries_88's world). Falsifier (pre-registered, binding): boundary/special operands — subnormal-adjacent, overflow-adjacent, ±0, NaN, directed modes — MUST fall to the integer path and match a software RNE reference bit-for-bit with exact flags; any fast-path divergence on them = the rule dies at landing (the ungoat law). Fixture: fixtures/b438_perf_fixtures.rs r1a-r1e. Plan 432 / Research 465. Batch 438 (nominal; re-derives at landing HEAD).".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(rne_host_op_bench_spec()),
        },
        // ── R2: coarse invalidation revalidates by content; the derived artifact survives ──
        PerfRule {
            rule_id: "code-cache-survives-coarse-invalidation-by-content-revalidate".to_string(),
            name: "a derived artifact (compiled code, a decorated AST, an index build) survives a COARSE invalidation event by CONTENT revalidation — the event retires the trust generation and the next use compares the artifact's derivation inputs (same key, same address, same raw source bytes); unchanged content keeps the artifact, only a changed DECODE frees and rebuilds it — so the artifact must depend only on the content the revalidation compares, never on addresses or generation numbers that coarse events churn; the revalidation is one compare of held raw bytes, not a rebuild".to_string(),
            category: "caching".to_string(),
            buggy_code: r"// Coarse invalidations (a global flush, a mapping change, an
// explicit clear-anywhere API) DROP every derived artifact and
// rebuild from the source on next use — even though the source
// bytes never moved.
struct CodeCache {
    entries: HashMap<u64, CompiledFn>,
}

impl CodeCache {
    fn invalidate_all(&mut self) {
        // the coarse event: everything goes, no content read
        self.entries.clear();
    }

    fn get_or_build(&mut self, pc: u64, src: &[u8]) -> &CompiledFn {
        if !self.entries.contains_key(&pc) {
            let f = compile(src); // full re-decode + recompile
            self.entries.insert(pc, f);
        }
        self.entries.get(&pc).unwrap()
    }
}
".to_string(),
            fixed_code: r"// FIXED: the coarse event retires the GENERATION (a version bump),
// not the artifact. Next use revalidates by CONTENT — the held raw
// bytes are compared (a memcmp of what the decode consumed); a
// content-unchanged entry keeps its compiled artifact, a changed
// one is re-decoded and rebuilt. The artifact depends only on pc +
// raw bits, never on generation ids or addresses the events churn.
struct Entry {
    raw: Vec<u8>,      // what the decode consumed (held)
    gen: u64,          // valid under this generation
    art: CompiledFn,   // the derived artifact
}

struct CodeCache {
    entries: HashMap<u64, Entry>,
    gen: u64,
}

impl CodeCache {
    fn invalidate_all(&mut self) {
        self.gen += 1; // retire trust; drop nothing
    }

    fn get_or_build(&mut self, pc: u64, src: &[u8]) -> &CompiledFn {
        let g = self.gen;
        if let Some(e) = self.entries.get_mut(&pc) {
            if e.gen == g && e.raw.as_slice() == src {
                return &e.art; // content revalidated: artifact stands
            }
            if e.raw.as_slice() != src {
                e.art = compile(src);
                e.raw = src.to_vec();
            }
            e.gen = g;
            return &e.art;
        }
        self.entries.insert(pc, Entry { raw: src.to_vec(), gen: g, art: compile(src) });
        self.entries.get(&pc).unwrap()
    }
}
".to_string(),
            context_notes: Some("Suggestion-only NotBenchable-by-domain (the win metric is recompile-avoidance on a coarse-event churn pattern in a code cache the microbench validator cannot host honestly; the dial9/B136 annotation class). SOURCE, verbatim at the pin (pithings/unkernel @ ad2302694d52105f94d9ea5afeaf92ad22deca12, tip == pin at the batch T0; GPL-2.0-or-later): src/emu/jitcore.zig:50-52 — 'The code depends only on pc and the raw instruction bits (via the ops), never on host addresses or generations, so a block that is revalidated keeps its slot.'; src/emu/kwemu.zig:343-345 — 'Retire every exec-TLB generation: each block is revalidated (same pc, host address and raw bits) before it runs again. Decoded code stays in the arena, so blocks that did not change cost one compare of their raw words.'; kwemu.md Coherence — 'A stale block is revalidated (same pc, host address and raw bits) or re-decoded.' The events that retire generations (kwemu.zig:82-84): 'kw_flush_tlb_all, kw_flush_tlb_range (for that page), kw_set_pgd and a guest's instruction cache invalidation (A64 IC IVAU, icInvalidate) all retire generations.' THE LOAD-BEARING SPLIT: retireAll bumps a generation and reads nothing; lookupSlow (kwemu.zig:868-878) revalidates — `if (b.pc == pc and b.host == host and b.op != op_gone and D.validate(self, b)) { b.tgen = gen; ... count(self, \"revalidated\", 1); return b; }` — and only the failed validate re-decodes; the compiled tier keeps the slot because the emitted code 'depends on pc, the raw instruction bits, cpu-relative layout offsets, the members' block-table positions and op indices, never on host addresses, generations or the pool entry' (jitcore.zig:792-795). The measured residue: an exec-TLB of 1024 sets instead of 256 moved npm's exec-TLB walks 160K → 30K and revalidations 1.3M → 0.5M per command 'time within noise: a revalidation is cheap' (a64/performance.md Rejected designs) — the compare is so cheap the associativity could go up for free. THE ISA HOOK is the contract: `D.validate(cpu, b) bool — same raw instruction bits as decoded` (kwemu.zig:849), i.e. the revalidation compares the artifact's OWN DERIVATION INPUTS, held beside the artifact. ⛔ ADJUDICATIONS (both directions, the plan's mandatory reads): `revalidation-skipped-by-certifying-identity-token` (entries_49, B283) — THAT skips a re-validation SCAN when a token certifies the last scan passed ON THIS INPUT (a skip axis: the scan may not even run); THIS runs the content compare on every use after a coarse event and keeps the DERIVED ARTIFACT alive across it (a survival axis: the scan is the cheap part, the artifact is the prize); entries_49's token certifies 'last scan passed', never 'the compiled code is still exact' — distinct, compose (a token can skip R2's compare only when the coarse event itself proves content — here it does not); `captured-graph-bakes-buffer-addresses` (gpu_07, B137) — the DEVICE-side twin (identity-change invalidates, content-change survives a captured graph); THIS is the HOST-side coarse-event complement with the same survives/frees split — compose, the pair spans the host/device boundary; `cache-restore-adopt-or-drop-whole-entry` (entries_99, B412) — that governs RESTORE-time whole-entry adoption from disk, not invalidation-event survival; `hybrid-state-prefix-snapshot-reuse` (gpu_155 family) — prefix-snapshot reuse on the device, not coarse-event revalidation. REGIME: any cache of EXPENSIVE derived artifacts (compiled code, decoded op streams, decorated ASTs, plan trees, index builds) whose invalidation events are coarse (global flush, version bump, 'clear all') while the underlying sources mostly do not change. ANTI-REGIME: sources that DO change on every event (the compare is pure overhead — retire-and-drop is right); artifacts that depend on addresses/generation ids (they cannot survive revalidation BY CONSTRUCTION — the law's first clause forbids building them that way); content-agnostic consumers (if nobody re-reads, lazily rebuild beats holding raw bytes). Fixture: fixtures/b438_perf_fixtures.rs r2a-r2c (the generation-retire/content-keep ladder, the content-change frees arm, the never-churned-addresses tamper arm). Plan 432 / Research 465. Batch 438 (nominal; re-derives at landing HEAD). FACE (Batch 628e — Plan 635 T6 / Research 639, count-neutral — Foreplay @ `2df00741a6de` MPL-2.0, foreplay-render/src/sexos_gpu.rs:1698-1791 + destructible_meshlet.rs:384-413; T0b verified; verdict a99f6c38 r1 corrections applied): the DELTA-CONSUMER instance of the survival law — the destructible-brick lane hashes the incoming triangle set BEFORE any work (FNV-1a 64 over `to_bits()` of p0/p1/p2) and skips meshlet build + BLAS upsert entirely on a match against the stored per-brick hash (`unchanged_bricks_skipped`) — the revalidation is one hash pass, the rebuild path never runs; `upsert_mesh` carries the same compare-first contract (unchanged `geometry_hash` returns false — no rebuild, no version bump ON THE UPSERT PATH). ⛔ OWNERSHIP SPLIT (corrected at r1): the upsert no-op half is ALREADY OWNED — entries_gpu_231 `structure-transform-version-split-refit-receipt` (Batch 627) was authored FROM this same sexos_gpu.rs surface and carries the geometry_hash no-op contract (5 in-rule lines); THIS face's new content is the hash-BEFORE-WORK delta consumer (the skip extends past the cache to the whole build path) riding the survival law here. ⛔ THE IDENTITY SCOPE IS POSITIONS-ONLY (disclosed, never hidden): the hash reads p0/p1/p2 (+ OMM words when present) — a `GpuPathTriangle` also carries n0/n1/n2 and shading attributes, so an attribute-only edit skips the rebuild with NO collision needed; correct for the BLAS itself (positions ARE the acceleration structure's input), potentially stale for attribute-carrying consumers downstream — the law's clause 'the artifact must depend only on the content the revalidation compares' cut both ways: the compare defines what changes can be seen. ⛔ THE COLLISION COST (corrected at r1): a hash collision persists — both the per-brick hash and `geometry_hash` keep their old values, so the same changed geometry keeps reading unchanged until DIFFERENT geometry (a different hash) or entry removal arrives; not a one-frame window. Compose, never merge.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R3: guarded entry hoists per-callsite validation ──
        PerfRule {
            rule_id: "guarded-entry-hoists-per-callsite-validation".to_string(),
            name: "a dispatcher's per-edge validity checks are hoisted into ONE guarded entry per target (check budget, poll the interrupt flag, verify the target's identity token, then charge and fall through) — every branch site enters through that single stub instead of re-emitting the checks inline, so validation cost is paid once per target while an in-region branch to the running target tests only the two cheapest facts; a failed check hands back to the slow dispatcher with the target's start address, never a partial charge".to_string(),
            category: "dispatch".to_string(),
            buggy_code: r"// Every branch site re-emits the full validity check inline —
// budget, liveness, identity — costing bytes AND branch-predictor
// footprint per site, and drifting out of sync when the check
// changes.
fn emit_branch_to(site: &mut Site, target: &Target) {
    // inline checks per site (~40% of emitted bytes under this shape)
    site.emit_budget_check(target.budget);
    site.emit_irq_poll();
    site.emit_identity_check(target.token);
    site.emit_charge(target.cost);
    site.emit_jump(target.entry);
}

fn emit_indirect_branch(site: &mut Site) {
    // the indirect form duplicates the same checks, wider
    site.emit_budget_check(BUDGET);
    site.emit_irq_poll();
    site.emit_identity_check_wide();
    site.emit_charge(COST);
    site.emit_jump_indirect();
}
".to_string(),
            fixed_code: r"// FIXED: one guarded entry per target. Every site jumps to it; the
// checks exist once per target (6 B per branch site, 18 B indirect —
// measured upstream). The running-target's own re-entry tests only
// the two cheapest facts. A failed check hands back to the slow
// dispatcher with pc = target start; nothing is charged on failure.
fn emit_guarded_entry(entries: &mut Entries, target: &Target) {
    let e = entries.entry_for(target);
    e.emit_budget_check(target.budget); // once
    e.emit_irq_poll();                  // once
    e.emit_identity_check(target.token); // once per target
    e.emit_charge(target.cost);
    e.emit_jump(target.body);
}

fn emit_branch_to(site: &mut Site, target: &Target, entries: &Entries) {
    site.emit_jump(entries.addr_of(target)); // 6 B: just the hop
}

fn emit_self_reentry(site: &mut Site, target: &Target) {
    // the running member re-entering itself: budget + irq only
    site.emit_budget_check(target.budget);
    site.emit_irq_poll();
    site.emit_jump(target.body);
}
".to_string(),
            context_notes: Some("Suggestion-only NotBenchable-by-domain (the win metric is emitted-code bytes + dispatch-chain length in a code generator's branch sites; no validator hosts a JIT emitter; the dial9/B136 annotation class). SOURCE, verbatim at the pin (pithings/unkernel @ ad2302694d52105f94d9ea5afeaf92ad22deca12, GPL-2.0-or-later): kwemu.md Checked entry — 'Checked entry (checkedEntry). Every branch into another member m goes through m's checked entry: m's op is still the op index it was compiled from; m is valid under the current exec-TLB fill of its page...; jl covers all of m; *irqp is 0. Then it charges m. An indirect branch to the start of the running member tests only jl and *irqp. A failed check returns \"done\" with pc = m's start, and run looks m up. The checks exist once per member, and a branch site is 6 bytes (an indirect target 18); inline checks per site would be 40% of module bytes in apk (riscv64 guest).' Code: jitcore.zig:1808-1810 'Member m's checked entry (see above): checks, charge, then fall through into m; or return to run with pc = m's start.' + the emission loop :1765-1771 `checkedEntry(e, rg, m)` before each member — the check is EMITTED once per member, not per edge. THE IDENTITY CONTRACT underneath: 'm's op is still the op index it was compiled from' — tenured op numbers are never reused (jitcore.zig:1818-1819 'The same decoded block: its ops have the number they had when this module was emitted (tenured op numbers are never reused)'), so the token check cannot false-accept a re-decoded block. ⛔ ADJUDICATIONS: `atomic-span-aware-chunk-placement` (entries_109, B417) owns chunk PLACEMENT under a budget (extend/truncate/refuse) — unrelated axis, no merge; `singleflight-identical-work-per-content-key` (entries_37, B368) dedupes CONCURRENT identical WORK, not per-edge validity re-emission; the guarded-entry shape is the corpus's first per-target validation hoist (grep `checked entry|per-callsite|guarded entry` zero owners at landing HEAD 0d922333). The 40%-of-bytes figure is the upstream MEASUREMENT (riscv64 guest apk), provenance never a bar. REGIME: any generated-dispatch surface (JIT/interpreter emitters, state-machine codegen, plan executors) where many call sites repeat the same multi-fact validity check against a shared target. ANTI-REGIME: single-callsite targets (the hoist is the same bytes); checks that depend on the CALLER's state (the stub would need caller params — hoisting breaks); direct-threaded code where the check IS one predicated instruction. Fixture: fixtures/b438_perf_fixtures.rs r3a-r3b (the hoisted-vs-inline emitted-byte census + the failed-check-hands-back-uncharged arm). Plan 432 / Research 465. Batch 438 (nominal; re-derives at landing HEAD).".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R4: cohort admission warms keys at threshold-quarter ──
        PerfRule {
            rule_id: "cohort-admission-warm-keys-at-threshold-quarter".to_string(),
            name: "when an expensive derived group forms around one hot key, its would-be members are admitted by a WARM-COUNT probe — every candidate key on the shared domain is counted and those already at a QUARTER of the hot threshold join the group at formation, instead of each joining later one at a time and re-forming the whole group per join — one full-domain probe at formation (proportional to the domain, never the workload) buys the group's amortization; the quarter is the measured point, and lowering it further measurably regresses the end-to-end cost".to_string(),
            category: "caching".to_string(),
            buggy_code: r"// The group admits only keys that reached the FULL hot
// threshold: every later arrival re-forms the whole group to
// join it — N members cost N re-formations.
struct GroupCache {
    hot: HashMap<u64, u32>,   // per-key heat
    group: Vec<u64>,          // the derived group's members
    threshold: u32,
}

impl GroupCache {
    fn touch(&mut self, key: u64) {
        let h = self.hot.entry(key).or_insert(0);
        *h += 1;
        if *h == self.threshold {
            // form the group around this one hot key — members that are
            // at 0.3 * threshold wait until THEY hit the threshold, and
            // each one re-forms the group again
            self.group = vec![key];
        }
    }
}
".to_string(),
            fixed_code: r"// FIXED: at formation, probe every candidate key of the shared
// domain and admit those at >= threshold / 4. The probe runs once
// per formation; the group amortizes instead of re-forming per join.
const WARM_SHIFT: u32 = 2; // quarter

impl GroupCache {
    fn touch(&mut self, key: u64, domain: &[u64]) {
        let h = self.hot.entry(key).or_insert(0);
        *h += 1;
        if *h == self.threshold {
            let mut group = vec![key];
            let min = self.threshold >> WARM_SHIFT;
            for &cand in domain {
                if cand != key && self.hot.get(&cand).copied().unwrap_or(0) >= min {
                    group.push(cand);
                }
            }
            self.group = group;
        }
    }
}
".to_string(),
            context_notes: Some("Suggestion-only NotBenchable-by-domain (the win metric is group-reformation count × formation cost on an interpreter's code-page workload; no validator hosts it; the dial9/B136 annotation class). SOURCE, verbatim at the pin (pithings/unkernel @ ad2302694d52105f94d9ea5afeaf92ad22deca12, GPL-2.0-or-later): kwemu.md Membership — 'the blocks of that page that could be members and have counted at least a quarter of the threshold (pageWarm, which probes every pc of the page; without it most of them got hot later, one at a time, and each compiled the region again to join it)'; code jitcore.zig:1706-1718: 'fn pageWarm — the blocks of the page that have counted a quarter of the threshold (threshold >> warm_shift, warm_shift = 2)... Probes every pc of the page (A64: instructions are 4-byte aligned); runs before the breadth-first search, so a module that does not fit the buffer drops cold members first.' + jitcore.zig:108 'A region compiled for a page also takes the blocks of that page that have counted at least threshold >> warm_shift towards the compile threshold (pageWarm).' THE MEASURED ANTI-TUNE (their own rejected design, a64/performance.md Rejected designs, 2026-11-21): 'Warm page members from 1/8 of the threshold instead of 1/4; closing a region after it was grown twice — 1/8: 65.5% compiled and 5530 modules (1/4: 64.5%, 5370), but later claude --help runs +10.1% and +5.0% in two sessions on a busy host (load 5-9), against -1.8% at 1/4' — the quarter is the measured optimum, warmer admission is NOT monotone-better; the probe's position (before the buffer-fit cut) drops cold members first so the formation cost bounds the module size. THE MECHANISM AT HOME: `KIND` — the corpus's batched-multiplexer entries own caller-fairness pools (entries_110) and job-order batching (entries_02); pageWarm is the FORMULATION-side law: pay one domain-proportional scan to pre-assemble the cohort, instead of amortizing formation over repeated re-formations. Grep `cohort|pageWarm|warm.*threshold|quarter.*threshold` zero owners at landing HEAD. The 1.5-3%-class numbers are upstream provenance (their guest workloads), never bars. REGIME: derived groups keyed by shared domain (code regions per page, index shards per partition, plan batches per route) where formation is expensive and members trickle hot. ANTI-REGIME: unbounded domains (the probe must stay O(domain) — a domain of millions keys cannot be probed per formation); members that never reach the quarter (dead weight in every group); single-member groups (no re-formation to amortize). Fixture: fixtures/b438_perf_fixtures.rs r4a-r4b (the formation-count census: N trickle members = N re-formations buggy vs 1 fixed; the quarter-vs-eighth regression arm pins the measured non-monotonicity). Plan 432 / Research 465. Batch 438 (nominal; re-derives at landing HEAD).".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R5: size-scaled regroup threshold ──
        PerfRule {
            rule_id: "artifact-size-scaled-regroup-threshold".to_string(),
            name: "a group that can be re-formed (regrown) to absorb a newcomer pays a WHOLE-GROUP rebuild per regroup, so the re-group trigger scales with the group's own serialized SIZE — exits-per-KiB, not a flat count — making big groups wait proportionally longer before paying the rebuild; the trigger is also asymmetric-closed: an already-closed group is tested with one bit-check on the hot path, never re-opened".to_string(),
            category: "caching".to_string(),
            buggy_code: r"// A flat regroup trigger: every Nth arrival re-forms the group,
// whether the group is 2 KiB or 200 KiB — the big group pays its
// whole-group rebuild just as often as the small one.
struct Region {
    artifacts: Vec<Artifact>,
    pending_hits: u32,
    closed: bool,
}

const REGROUP_AT: u32 = 16; // flat

impl Region {
    fn exit_towards(&mut self, newcomer: u64) {
        if self.closed {
            return;
        }
        self.pending_hits += 1;
        if self.pending_hits >= REGROUP_AT {
            self.pending_hits = 0;
            self.regroup(newcomer); // whole-group rebuild, any size
        }
    }
}
".to_string(),
            fixed_code: r"// FIXED: the trigger scales with the group's size in KiB —
// exits-per-KiB — so the rebuild's COST (proportional to size) is
// amortized over proportionally more exits. The closed test is one
// bit on the hot path; a regroup that does not fit leaves the old
// group closed (never cut — members would re-form one by one).
struct Region {
    artifacts: Vec<Artifact>,
    size_bytes: usize,
    pending_hits: u32,
    closed: bool,
}

const REGROUP_PER_KIB: u32 = 4;

impl Region {
    fn exit_towards(&mut self, newcomer: u64, fits: impl Fn(&[Artifact], u64) -> bool) {
        if self.closed {
            return; // one bit-check, most exits
        }
        self.pending_hits += 1;
        let kib = std::cmp::max(1, self.size_bytes / 1024);
        if self.pending_hits >= REGROUP_PER_KIB * kib as u32 {
            self.pending_hits = 0;
            if fits(&self.artifacts, newcomer) {
                self.regroup(newcomer);
            } else {
                self.closed = true; // does not fit: stay as-is, closed
            }
        }
    }
}
".to_string(),
            context_notes: Some("Suggestion-only NotBenchable-by-domain (the win metric is regroup frequency × rebuild cost on an emitted-artifact workload; no validator hosts it; the dial9/B136 annotation class). SOURCE, verbatim at the pin (pithings/unkernel @ ad2302694d52105f94d9ea5afeaf92ad22deca12, GPL-2.0-or-later): kwemu.md Growth along exits — 'After grow_threshold exits per KiB of the leaving region's module, the block joins that region as a guest: the region is emitted again and replaces the old module (if it does not fit, the old one stays, closed)... A grow recompiles the whole region (a few hundred µs), so the threshold is high and per KiB makes big regions wait longer; a round trip through run costs about 30 ns (A64, 7-Zip's LZMA, 2026-11-23).' Code jitcore.zig:1420-1436: 'Region growth along hot exits: a block... that run entered grow_threshold times per KiB of the region's module right after a region left towards it, joins the region that left last as a guest' + the guard 'if (b.jx.hits < st.grow_threshold *| @max(1, st.size[s] >> 10)) return false;' — the saturating multiply IS the per-KiB scaling; jitcore.zig:1314-1318 the grow-does-not-fit clause: 'If it does not fit the buffer, that region stays as it is (closed) instead of being cut: a cut would drop members, which then run interpreted until they get hot again.' The run-trip ~30 ns is the round-trip anchor (their guest, provenance never a bar). ⛔ ADJUDICATIONS: `atomic-span-aware-chunk-placement` (entries_109, B417 cuda-rust) — THAT is a bounded extend/truncate/refuse PLACEMENT ladder for one work item against a budget; THIS is the trigger-SIZING law for repeated whole-group rebuilds (when to pay re-formation at all, scaled by the thing the rebuild costs) — the per-KiB axis is unowned (grep `grow threshold|per KiB|amortiz.*size` zero owners at landing HEAD); `batch-hash-probe-prefetch-two-pass` (entries_59) owns probe batching, not rebuild triggering; `sort-key-lazy-when-comparisons-per-item-low` (entries_103, B416) is the closest AMORTIZATION-shape kin (defer the expensive form while the cheap test governs) — different surface, cite. REGIME: whole-group rebuild artefacts (emitted modules, materialized views, recompiled plans, re-packed buffers) absorbing late arrivals, where rebuild cost is proportional to group size. ANTI-REGIME: constant-cost regroups (a flat trigger is then optimal — the scaling is pure delay); groups whose arrivals are evenly spread across sizes; append-only groups that grow without re-forming. Fixture: fixtures/b438_perf_fixtures.rs r5a-r5b (the flat-vs-per-KiB regroup-count census at two size classes: the big group's rebuild count drops by the size ratio; the closed-bit hot-path arm). Plan 432 / Research 465. Batch 438 (nominal; re-derives at landing HEAD).".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R8: last-byte tag subsumes the straddle check ──
        PerfRule {
            rule_id: "last-byte-tag-subsumes-straddle-check".to_string(),
            name: "a translation-entry fast path bounds a multi-byte access by tagging the entry with the vpn of the access's LAST byte instead of its first, so a single tag compare rejects page-straddling accesses for free — no separate within-page size test, no second lookup — and the tagged entry still maps (vpn, host-offset) so the common in-page case stays one compare plus one add; the slow path absorbs straddles, faults and cross-page spans wholesale".to_string(),
            category: "dispatch".to_string(),
            buggy_code: r"// The fast path checks the entry's page, THEN checks the access
// fits within that page — two compares and a size test per access.
#[inline]
fn translate(entry: &TlbEntry, va: u64, len: u64) -> Option<u64> {
    let vpn = va >> 12;
    if entry.tag != vpn {
        return None; // miss
    }
    // separate fit check: does the whole access stay in the page?
    let off = va & 0xfff;
    if off + len > 0x1000 {
        return None; // straddle — slow path
    }
    Some(entry.host_base + off)
}
".to_string(),
            fixed_code: r"// FIXED: the tag IS the last byte's vpn. One compare admits any
// access whose last byte lands in the tagged page — a straddling
// access's last byte tags a different vpn, so the single compare
// rejects it. No size test, no second lookup.
#[inline]
fn translate(entry: &TlbEntry, va: u64, len: u64) -> Option<u64> {
    // caller computes the LAST byte's vpn once (or the entry was
    // filled for the last byte at fill time — the law's storage half)
    let last_vpn = (va + len - 1) >> 12;
    if entry.tag != last_vpn {
        return None; // miss OR straddle — one compare
    }
    Some(entry.host_base + (va & 0xfff))
}
".to_string(),
            context_notes: Some("Secondary benchable-or-annotation — DECIDED ANNOTATION at authoring: the fast path is a two-compare-to-one-compare shape whose win lives inside an emulator's per-access translate the validator cannot host honestly (a Rust microbench measures the compare, not the TLB fill economics the rule prices) — suggestion-only NotBenchable-by-domain, the dial9/B136 class. SOURCE, verbatim at the pin (pithings/unkernel @ ad2302694d52105f94d9ea5afeaf92ad22deca12, GPL-2.0-or-later): kwemu.md Memory fast path — 'One compare per access: the entry holds tag = vpn and add = host - va, and the tag is compared against the vpn of the access's last byte, so page-straddling accesses take the slow path for free (still about 15 wasm instructions per access). Read and write TLBs are direct-mapped, 1024 entries each (32 KiB). Against 256 (riscv64 guest, 2026-11-15): apk, sort, gzip and an ash loop 1.5-3% faster; 4096 gained nothing (Rejected designs).' The ~15-wasm-instruction figure and the sizing percentages are upstream provenance (their guest), never bars. THE STORAGE HALF is load-bearing: the fill site must record the vpn the access's LAST byte will hash to — the law is a fill-tagging convention, not just a compare trick (mis-tagging the first vpn reintroduces the straddle hazard silently — the fixture's tamper arm). ⛔ ADJUDICATIONS: `ascii-run-swar-block-skip` (entries_30, B243) and the SWAR family own block-scan skipping over runs — different axis (bulk data classification, not per-access address translation); `stat-once-per-path-consumers-share-the-result` (entries_103, B416) shares ONE classification across consumers — kin in the one-test-serves-many spirit, different mechanism; `last-byte|straddle|span tag` greps zero owners at landing HEAD. The entries_95 lane-split straddle law (B401) is the TEST-bar axis (straddling fixtures in a harness); THIS is the RUNTIME fast-path axis (straddles rejected by construction) — compose: that law's fixtures are how this rule's fast path gets tested. REGIME: per-access address/range translation (emulator TLBs, sandbox range checks, arena sub-allocators, chunked-device mappers) where one dominant in-page class pays per access. ANTI-REGIME: accesses guaranteed within-page by construction (the last-byte vpn is the first vpn — no win, mild re-derivation cost); entry fills per access (the tagging convention's cost dominates); variable-len accesses whose length is unknown before translation. Fixture: fixtures/b438_perf_fixtures.rs r8a-r8c (first-vs-last-byte-tag: the straddle arm rejected by the single compare, the in-page arm admitted, the mis-tag tamper arm). Plan 432 / Research 465. Batch 438 (nominal; re-derives at landing HEAD).".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}

/// R1's pre-registered bench spec: a softfloat-lane add loop. Buggy = the
/// full integer round path per call; fixed = the mode-gated host op + the
/// `TwoSum` flag derivation. The Pareto validator's wall axis prices the
/// gate + host op vs the software round; the alloc axis is trivially equal
/// (scalar arithmetic, no allocation either arm).
#[cfg(feature = "rust_perf_bench")]
fn rne_host_op_bench_spec() -> BenchSpec {
    BenchSpec {
        sizes: vec![1_000, 10_000, 100_000],
        harness: r"
mod buggy {
    /// The software RNE round path stand-in: unpack-free but still the
    /// branchy round + flag handling per call (the shape the rule deletes).
    #[inline(never)]
    pub fn add_soft_round(a: u64, b: u64) -> (u64, bool) {
        let x = f64::from_bits(a);
        let y = f64::from_bits(b);
        // software round: split the sum's frac at the target precision,
        // RNE tie-to-even, flag on any lost tail — per call, branchy.
        let r = x + y;
        let bits = r.to_bits();
        let frac = bits & 0xF;
        let rounded = match frac {
            0 => bits,
            f if f < 8 => bits - f,
            f if f == 8 => {
                if bits & 0x10 == 0 { bits - f } else { bits + (16 - f) }
            }
            f => bits + (16 - f),
        };
        (rounded, frac != 0)
    }
}

mod fixed {
    /// The rule's fast path: mode-gated (RNE assumed — the gate), result
    /// class window, host op, `TwoSum` flag derivation. The slow-path
    /// fallback is crate::slow_add (top-level, so cross-module paths stay
    /// simple).
    #[inline(always)]
    pub fn add_rne_fast(a: u64, b: u64) -> (u64, bool) {
        let x = f64::from_bits(a);
        let y = f64::from_bits(b);
        let r = x + y;
        let rb = r.to_bits();
        let ef = (rb >> 52) & 0x7ff;
        if ef >= 2 && ef < 0x7fe {
            let bv = r - x;
            let av = r - bv;
            let err = (x - av) + (y - bv);
            return (rb, err != 0.0);
        }
        crate::slow_add(a, b)
    }
}

/// The integer slow path (the fallback arm — a top-level fn so `mod fixed`
/// can reach it with the crate:: path).
#[inline(never)]
pub fn slow_add(a: u64, b: u64) -> (u64, bool) {
    buggy::add_soft_round(a, b)
}

pub fn make_input(n: usize) -> Vec<u64> {
    // Deterministic pseudo-random normal-magnitude doubles (the fast
    // path's regime: results land in the exponent window [2, 0x7fe)).
    let mut s = 0x9E3779B97F4A7C15u64;
    (0..n)
        .map(|_| {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            // build a double from two 21-bit integers: mantissa-bounded,
            // exponent near 1023 — always normal, away from both ends
            let m = ((s >> 20) & 0xF_FFFF) as u64;
            let e = 1020u64 + ((s >> 44) & 0x3);
            (e << 52) | (m << 28)
        })
        .collect()
}

pub fn run_buggy(input: &[u64]) {
    let mut acc = 0u64;
    for w in input.chunks(2) {
        let (r, _) = buggy::add_soft_round(w[0], w[1]);
        acc = acc.wrapping_add(r & 1);
    }
    std::hint::black_box(acc);
}

pub fn run_fixed(input: &[u64]) {
    let mut acc = 0u64;
    for w in input.chunks(2) {
        let (r, _) = fixed::add_rne_fast(w[0], w[1]);
        acc = acc.wrapping_add(r & 1);
    }
    std::hint::black_box(acc);
}
"
        .to_string(),
    }
}
