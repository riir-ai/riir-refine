//! Batch 541 — the Lachesis PTX-semantics transcription batch, `rust_perf`
//! measurement-honesty half (`entries_176`; Plan 540; Research 540 the controlling
//! record, verdict AGREE r1). Source: the Lachesis blog (p-b-p-b.github.io/blog/
//! 2026/lachesis-part-1/, POST-ONLY, fetched live 2026-12-16) + builtin-pb/lachesis
//! @ `bff6b9f7802ff73a7f4776241f99f93f0fa5f50b` (Apache-2.0; transcription-only) —
//! quotes verified at source. M1 NARROWED per verdict rider 5 to the delay-control
//! atom (order-vs-latency attribution); the broader control-must-fire law is CITED
//! as existing fleet law (the canary rule + `proof_negative_test.sh` + `gpu_162`'s
//! recorded mvm litmus-mutant practice), never restated. R1/R2 carried in-rule
//! (hardware-observed methodology, author practice; A100/H200/B300 author-reported,
//! "not re-measured in-fleet — no NVIDIA box"). Dedup re-verified at the claim HEAD
//! `d961a75b`: `entries_08` `aa-control-prices-the-fidelity-instrument` (comparator
//! noise — compose), `entries_116` R6 `on-disk-layout-check-proves-the-clone-happened`
//! (prove the mechanism RAN — adjacent axis, adjudicated in-rule), the B109/B181/B182
//! loud-zero family (cited never restated). NotBenchable-by-domain (measurement
//! honesty — no validator prices the attribution axis). Suggestion-tier.
//! Fixture: `b540_perf_fixtures.rs` (PROTOCOL MODELS).

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn entries() -> Vec<PerfRule> {
    vec![
        // ── M1 — the delay-control attribution atom (narrowed, rider 5) ──
        PerfRule {
            rule_id: "fence-effect-attributed-by-equal-delay-control".to_string(),
            name: "when a fix's mechanism is ORDER (a fence/barrier) rather than LATENCY, attribute it: run a plain delay as long as the fence and show the delay alone does NOT produce the fix -- the fence-effect claim is falsified if the equal-duration delay reproduces it".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// NAIVE (the missing control): the fence fixed the stale reads --
// attribute it to ordering and move on. The fence's DURATION was never
// priced: maybe any delay between the racing accesses hides the race
// at this loop pitch, and the ordering claim is untested.
let t0 = Instant::now();
fence.proxy.async;               // the fix
mbarrier.arrive.release ...;
let fix_ns = t0.elapsed();       // never compared to a control
"#.to_string(),
            fixed_code: r#"// FIXED (the attribution control): spin the fence's OWN duration
// with NO ordering semantics; the fix stands only if the delay alone
// does not reproduce it. Measure the fence's ns, spin the same ns,
// re-run the un-fenced race -- if stale reads appear HERE at the
// un-fenced rate, the fix's mechanism is the ORDER, not the time.
let t0 = Instant::now();
fence.proxy.async;               // the fix arm
let fence_ns = t0.elapsed().as_nanos();
let t1 = Instant::now();
let mut sink = 0u64;
while t1.elapsed().as_nanos() < fence_ns { sink = sink.wrapping_add(1); }
black_box(sink);                 // the duration-matched no-order control
// then re-run the race un-fenced: the stale rate returns => order wins.
"#.to_string(),
            context_notes: Some("MECHANISM (the delay-control attribution atom; measurement-honesty -- the order-vs-latency axis): a fence fixes a stale-read corruption, and the tempting attribution is 'the fence ordered the accesses' -- but a fence ALSO costs time, and some corruptions are purely RATE races (the bug disappears if ANYTHING adds delay between the racing accesses). The attribution discipline: run a CONTROL that costs the same duration as the fence (a spin of calibrated length, a dummy dependent load chain) WITHOUT the ordering semantics, and show the control does NOT reproduce the fix -- only then does the fence-effect claim stand. THE SPECIMEN (the Lachesis author's practice, the blog + the repo's litmus methodology): the TMA-ring stale-read fix (fence.proxy.async before the readers' arrive) is attributed to ORDER because the controls separate duration from semantics -- the corruption is semantic (the TMA does not join the SM's memory line; the arrive means 'in line', not 'done'), the un-fenced arm reproduces ~1-in-10 stale words deterministically under shared-memory pressure, the fenced arm reads zero across every test, and an equal-duration no-order control cannot mimic an ordering semantics. NARROWED (verdict rider 5): the broader control-must-fire law -- every control's negative arm must be capable of firing; a control that CANNOT fire proves nothing -- is EXISTING FLEET LAW (the canary rule + scripts/proof_negative_test.sh + gpu_162's recorded mvm litmus-mutant practice), cited never restated. THE ATOM THIS RULE OWNS: the delay-control must be DURATION-MATCHED to the fence's own cost (measure the fence's ns, spin the same ns) -- a too-short delay under-tests the rate hypothesis, a too-long one over-tests it, and either leaves the attribution claim with an unpriced confound. Regime: any fence/barrier fix whose corruption is frequency-shaped (races, staleness); the 96%/44%/48%/1-in-10 class magnitudes are author-reported provenance (A100/H200/B300), never bars. Distinct from entries_08 aa-control-prices-the-fidelity-instrument (THAT prices the comparator's own noise as a control BEFORE trusting a fidelity number -- the instrument axis; THIS attributes a FIX's mechanism by a duration-matched no-order control -- the fix-attribution axis; compose on any fence-fix measurement). Distinct from entries_116 R6 on-disk-layout-check-proves-the-clone-happened (THAT proves the mechanism RAN; THIS proves the mechanism's ORDER -- not its time -- is what worked). NotBenchable-by-domain (measurement honesty -- no validator prices the attribution axis). Suggestion-tier. Source: the Lachesis blog + builtin-pb/lachesis @ bff6b9f7 (Apache-2.0) -- the blog's ring + flag sections (the fix-vs-no-fix arms and the author's litmus methodology). Batch 541 / Research 540 / Plan 540.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
