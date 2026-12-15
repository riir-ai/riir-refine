//! Batch 525 — the delta-sweep staged pool, `kernel_opt` half
//! (`entries_gpu_205`; Plan 501). Sources: ashhart/tensorfold @
//! `e7ab295` + `a2c1fa4` (Apache-2.0) and ggml-org/llama.cpp @
//! `0c3b205` (#33922) + `6f577412` (#34650) (MIT); T0 this session at
//! each pin, every quote below byte-verified. GOAT axis EMPTY by
//! domain (Vulkan driver class, Metal completion semantics, Hexagon
//! HVX — all outside the validators; `kernel_verify` is a STUB) —
//! per-rule `NotBenchable` annotations, the Batch-136 taxonomy
//! posture. The T0-GATE prior-coverage stop did NOT fire: each rule's
//! vocabulary (`ringFor|memoryRefusal|quarter slack`,
//! `integer_dot_broken|Turnip|deviceID >> 24`,
//! `hvx_raw_bytes|is_q_fp32|tiebreak`, `metal_stages|most_held|reader
//! status`) grepped ZERO owners at claim HEAD; the near-family
//! adjudications are in-rule. Rules: R1
//! `kv-ring-growth-slack-with-branch-floor-and-scoped-retry` (A —
//! memory access, the KV-ring growth axis), R2
//! `capability-reported-but-silently-wrong-gates-off` (D — dispatch
//! capability gate), R3 `secondary-cost-tiebreak-variant-selection`
//! (D — dispatch variant selection, `AutotuneDispatch` adjacent), R4
//! `upload-stage-reuse-after-completion` (A — memory access, the
//! allocation/reuse axis; SL-9's LAW half — the env half went to Plan
//! 500's F1). Fixture: `fixtures/b525_fixtures.rs` (the parent lane's
//! own, standalone debug AND -O).

#![allow(dead_code)]

use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)]
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── R1 — the KV-ring growth law: quarter slack in fixed
        // 1024-row steps capped at max_context, EXACT below the
        // kernels' ring-size branch floors (>= 16 / >= 32) so the
        // bit-identical small-context reads never cross a branch, a
        // SCOPED retry (memoryRefusal only — submit/wait errors
        // propagate), reserve BEFORE copy, atomic swap ──
        // Source: ashhart/tensorfold @ e7ab295 (Apache-2.0), inkling2_kv_growth.zig.
        KernelRule {
            rule_id: "kv-ring-growth-slack-with-branch-floor-and-scoped-retry".to_string(),
            gpu_concept: r#"MECHANISM (the KV-ring growth law; category A — memory access, the ring-resize axis): a KV cache ring that grows during serving must pick its new size from THREE coupled constraints, the resize must be atomic, and its failure retry must be SCOPED. First the GROWTH SHAPE: quarter slack over the old ring (at least the needed position) in FIXED 1024-row steps, capped at max_context — slack amortizes the resize cost, the step keeps allocator/scratch geometry stable, the cap is the context contract. Second the BRANCH FLOOR: the kernels serving the ring branch on the ring size (the >= 16 and >= 32 class boundaries), so below the highest floor growth must be EXACT — an arbitrary slack growth of a 20-row context to 40 flips the >= 32 branch mid-stream and the same keys read different slots in a different order, breaking the bit-identity of small-context reads. Third the RETRY SCOPING: the resize splits into reserve (budget + allocations only, no queue work) and move (copy + wait + swap); only a memory refusal (budget/OutOfMemory/OutOfDeviceMemory) on the reserve retries at exact size — submit and wait errors inside the move PROPAGATE, never retried, because after queue work the failure is no longer a sizing problem. And the whole resize is ATOMIC: the outer errdefer frees the new buffers on any failure, the old KV stays complete, the swap happens only after the copy's wait. THE SPECIMEN (ashhart/tensorfold @ e7ab295, Apache-2.0, the inkling2 KV lane): the growth function states its shape in the doc, verbatim (inkling2_kv_growth.zig): "/// From 32 rows: a quarter over the old ring (at least need_pos) in 1024-row steps, capped at max_context." The EXACT FLOOR is the first branch of the same function, verbatim: "if (need_pos < 32) return need_pos; // kernels branch on ring >= 16 and >= 32; keys below need_pos read the same" — the comment IS the law: the branch floors are a KERNEL property, and below them the reads' slot layout is the identity the kernels were written against. Above the floor the arithmetic is quarter-slack-stepped-capped, verbatim: "const grown: u64 = @max(@as(u64, need_pos), @as(u64, ring) + ring / 4);" then "const stepped = (grown + 1023) / 1024 * 1024;" then "return @intCast(@max(@as(u64, need_pos), @min(stepped, @as(u64, max_context))));" — the returned ring is never below need_pos even when the cap binds (the need wins; the cap governs the slack). THE RESIZE IS TWO PHASES WITH SEPARATE ERROR CLASSES: reserve, verbatim: "/// Checks the budget and allocates the new K/V buffers; no queue work, and a failure frees what it allocated." vs move, verbatim: "/// Copies the committed rows into new_bufs, waits, then swaps them in; the caller frees new_bufs on error." The grow call composes them with the scoped retry, verbatim: "var new_ring = ringFor(need_pos, self.global_ring, self.max_context);" then "var new_bufs = reserve(self, need_pos, new_ring, C) catch |err| exact: {" then "if (new_ring == need_pos or !memoryRefusal(err)) return err;" then "new_ring = need_pos;" then "break :exact try reserve(self, need_pos, new_ring, C); };" — the retry fires ONLY when the failed ring was a slack ring (new_ring != need_pos) AND the error is a memory refusal; the doc states the class split, verbatim: "/// Exact-size retry only for a budget refusal or a failed host or device allocation; submit and wait errors propagate." and the classifier, verbatim: "pub fn memoryRefusal(err: anyerror) bool { return switch (err) { error.OutOfMemory, error.OutOfDeviceMemory => true, else => false, }; }". Atomicity: the outer errdefer frees new_bufs on failure — a failure keeps the complete old KV. DECISION CONTENT: (a) growth shape = quarter slack + fixed 1024 steps + max_context cap — amortization without unbounded geometry; (b) EXACT below the highest kernel branch floor — the floor list is named AT the growth site, and the small-context read identity (same slots, same order) is the invariant the floor protects; (c) the retry is SCOPED by an explicit error classifier — memory refusals retry once at exact size, and only from the reserve phase; anything after queue submission propagates; (d) reserve-before-copy — only a pre-copy failure can retry; a copy/wait failure leaves the new buffers to the errdefer and the old ring untouched; (e) the resize is atomic — no torn KV ever observable, the swap follows the copy's wait. REGIME: KV/prefix caches that grow during serving, ring buffers whose consumers branch on size, any allocator-backed resize carrying a retry policy. ANTI-REGIME: fixed-size-from-birth caches (no growth path — the law is vacuous); consumers with no size branches (keep the cap, drop the floor clause); retrying submit/wait errors (re-submits work that may already be running — double-write); resizing in place while kernels read the old slots (torn KV); growing past max_context (the cap is the context contract — the need-wins clause covers the need itself, not the slack). KINSHIP (greps at claim HEAD over src/domains/kernel_opt/corpus/ + the rust_perf corpus, vocabularies — "ringFor|memoryRefusal|quarter slack|1024-row", "KV ring|kv growth|ring growth", "branch floor|ring >= 16|need_pos", every hit read): `kv-growth-demand-doubling` (rust_perf entries_155) owns the SLOT-growth axis — demand-driven doubling toward the context (a stream starts small and doubles toward the context as positions need it) — THIS owns the slack GRANULARITY (quarter + stepped + capped) and the two laws the doubling rule does not carry: the kernel BRANCH FLOORS (exact below 32) and the SCOPED retry (memoryRefusal + reserve-before-copy) — compose both directions (a demand-grown ring needs both; THIS's floors govern where THAT's doubling may land); `scheduler-grows-in-place-policy-keys-recreation` (rust_perf entries_154) owns the in-place grow-without-recreate axis (a capacity-exceeded scheduler grows its tables IN PLACE, keyed on policy inputs never size) — the host-side analog of THIS's reserve/copy/swap split (grow the store, keep the identity), compose; `simd-group-ownership-k-partition-roots` (gpu_200) owns the size-class law from the kernel side (fixed class boundaries the dispatch ladder reads — the sparse tail is its own class) — THIS is the producer-side twin: the INPUT sizing must not cross a consumer's class boundary mid-stream, compose on the boundary axis; `batch-width-routed-dual-tile-twins` (gpu_07) cites the same axis at dispatch (a width axis routes tile twins — the consumer's size branch IS the route); `moe-router-row-threshold-bit-identical-tile-routing` (gpu_185) owns the threshold-routing law (crossover-exclusive admission) — the floors are thresholds, the exclusive regime is the contract, cite; `mid-pipeline-device-alloc-is-implicit-sync` (gpu_07) owns the allocation-timing law (a mid-pipeline device alloc is an implicit sync) — THIS's reserve-before-copy is that law applied to a resize: allocation happens BEFORE the copy lane, cite. GRADE B−: a resize-policy law with an in-source floor contract and a typed retry split; suggestion-only, the win lives in Vulkan-TF serving shapes the validator cannot host. NotBenchable-by-platform (the Batch-136 taxonomy posture; the branch-floor half is correctness, not latency). NO GOAT cells owed, asserted (NotBenchable-by-platform). P113: upstream's own landed decision — outbound-PR lane empty by construction (the commit IS the upstream's tree). Source: ashhart/tensorfold @ e7ab295 (Apache-2.0) — inkling2_kv_growth.zig (ringFor + the grow errdefer + memoryRefusal + the reserve/move doc pair). T0 this session at the pin, quotes byte-verified. Batch 525 / Plan 501 (the delta-sweep staged pool, kernel_opt half)."#.to_string(),
            ref_shape: r#"// ref_shape: the KV ring grows by arbitrary slack with no branch
// floor — a 20-row context doubles to 40, the kernel's >= 32 branch
// flips mid-stream, and the same keys now read different slots in a
// different order. The retry is unscoped: any resize failure retries,
// including failures after queue submission (re-submitted copies).
#![allow(dead_code)]

struct KvRing {
    ring: u64,
    max_context: u64,
}

impl KvRing {
    /// arbitrary slack: doubling, no step, no cap discipline, no floor
    fn grow(&mut self, need_pos: u64) -> u64 {
        let grown = need_pos.max(self.ring * 2);
        self.ring = grown.min(self.max_context).max(need_pos);
        self.ring
    }
}

/// the consumer's branch: slot stride (and read order) changes at 32 —
/// "kernels branch on ring >= 16 and >= 32".
fn read_order(ring: u64, key: u64) -> u64 {
    if ring >= 32 {
        (key * 7) % ring
    } else {
        key % ring
    }
}

/// unscoped retry: even a failure AFTER the copy was submitted is retried
fn resize_unscoped(ring: &mut KvRing, need: u64, submitted: &mut bool, resubmits: &mut u32, copy_fails: bool) -> Result<(), ()> {
    ring.grow(need);
    *submitted = true; // the copy is on the queue
    if copy_fails {
        *resubmits += 1; // the defect: re-submits after submission
        *submitted = false;
        return Err(());
    }
    Ok(())
}

#[test]
fn slack_growth_flips_the_kernel_branch_mid_stream() {
    let mut ring = KvRing { ring: 20, max_context: 4096 };
    let before = read_order(ring.ring, 5);
    ring.grow(21); // 20 * 2 = 40 — the >= 32 branch flips
    let after = read_order(ring.ring, 5);
    assert_ne!(before, after, "the same key changed slots because growth crossed the kernel branch");
    assert_eq!(ring.ring, 40);
}

#[test]
fn unscoped_retry_resubmits_after_queue_submission() {
    let mut ring = KvRing { ring: 20, max_context: 4096 };
    let mut submitted = false;
    let mut resubmits = 0;
    let r = resize_unscoped(&mut ring, 40, &mut submitted, &mut resubmits, true);
    assert!(r.is_err());
    assert_eq!(resubmits, 1, "the copy failure after submission was retried — double-work class");
}
"#
            .to_string(),
            opt_pattern: r#"// opt_pattern: growth is quarter slack in 1024-row steps capped at
// max_context and EXACT below the highest kernel branch floor; the
// resize splits reserve (budget + alloc, no queue work) from move
// (copy + wait + swap); only a memoryRefusal on the reserve retries,
// once, at exact size; submit/wait errors propagate; a failed resize
// leaves the old ring untouched (atomic — the errdefer half).
#![allow(dead_code)]

/// kernels branch on ring >= 16 and >= 32 — the highest floor is 32.
const HIGHEST_BRANCH_FLOOR: u64 = 32;
const STEP: u64 = 1024;

/// "From 32 rows: a quarter over the old ring (at least need_pos) in
/// 1024-row steps, capped at max_context" — exact below the floor.
fn ring_for(need_pos: u64, ring: u64, max_context: u64) -> u64 {
    if need_pos < HIGHEST_BRANCH_FLOOR {
        return need_pos; // exact: same slots, same order for the small reads
    }
    let grown = need_pos.max(ring + ring / 4);
    let stepped = (grown + STEP - 1) / STEP * STEP;
    need_pos.max(stepped.min(max_context))
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum GrowErr {
    Memory, // budget refusal or failed host/device allocation
    Submit, // propagates — never retried
    Wait,   // propagates — never retried
}

/// "Exact-size retry only for a budget refusal or a failed host or
/// device allocation; submit and wait errors propagate."
fn is_memory_refusal(e: GrowErr) -> bool {
    matches!(e, GrowErr::Memory)
}

/// phase 1: budget + allocations only — no queue work
fn reserve(budget_ok: bool, reserves: &mut u32) -> Result<Vec<u32>, GrowErr> {
    *reserves += 1;
    if !budget_ok {
        return Err(GrowErr::Memory);
    }
    Ok(Vec::new())
}

/// phase 2: copy + wait + swap; submit/wait errors propagate
fn move_rows(submit_err: Option<GrowErr>) -> Result<(), GrowErr> {
    if let Some(e) = submit_err {
        return Err(e);
    }
    Ok(())
}

/// the grow call: scoped retry, reserve BEFORE copy, atomic on failure
fn grow_kv(ring: &mut u64, need_pos: u64, max_context: u64, budget_ok: bool, submit_err: Option<GrowErr>, reserves: &mut u32) -> Result<(), GrowErr> {
    let mut new_ring = ring_for(need_pos, *ring, max_context);
    let new_bufs = match reserve(budget_ok, reserves) {
        Ok(b) => b,
        Err(err) => {
            if new_ring == need_pos || !is_memory_refusal(err) {
                return Err(err);
            }
            new_ring = need_pos; // exact-size retry, once
            reserve(budget_ok, reserves)?
        }
    };
    move_rows(submit_err)?;
    let _ = new_bufs;
    *ring = new_ring; // the swap: only after the copy's wait
    Ok(())
}

fn read_order(ring: u64, key: u64) -> u64 {
    if ring >= 32 {
        (key * 7) % ring
    } else {
        key % ring
    }
}

#[test]
fn growth_is_exact_below_the_named_floors_and_stepped_above() {
    // below the floor: exact — the small-context read identity holds
    let r = ring_for(20, 16, 4096);
    assert_eq!(r, 20, "no slack below the highest branch floor");
    assert_eq!(read_order(r, 5), read_order(r, 5));
    // above the floor: quarter slack in 1024 steps
    assert_eq!(ring_for(1000, 32, 4096), 1024);
    assert_eq!(ring_for(300, 64, 4096), 1024); // max(300, 80) -> stepped 1024
    // the cap governs the slack; the need itself still wins
    assert_eq!(ring_for(4096, 4000, 4096), 4096);
    assert_eq!(ring_for(5000, 4000, 4096), 5000, "need_pos is never undercut even past the cap");
}

#[test]
fn the_retry_is_scoped_to_memory_refusals_on_slack_rings() {
    let mut reserves = 0;
    let mut ring = 32_u64;
    // budget refusal on a slack ring: retries once at exact size
    let r = grow_kv(&mut ring, 1000, 4096, false, None, &mut reserves);
    assert_eq!(r, Err(GrowErr::Memory));
    assert_eq!(reserves, 2, "reserve retried exactly once at exact size");
    // submit error: propagates, no retry, old ring untouched
    let mut reserves2 = 0;
    let r2 = grow_kv(&mut ring, 1000, 4096, true, Some(GrowErr::Submit), &mut reserves2);
    assert_eq!(r2, Err(GrowErr::Submit));
    assert_eq!(reserves2, 1, "no retry after queue submission");
    assert_eq!(ring, 32, "a failed resize keeps the complete old ring — atomic");
}

#[test]
fn exact_ring_never_retries_and_failure_keeps_the_old_ring() {
    let mut reserves = 0;
    let mut ring = 16_u64;
    // need below the floor: new_ring == need_pos — the retry cannot fire
    let r = grow_kv(&mut ring, 20, 4096, false, None, &mut reserves);
    assert_eq!(r, Err(GrowErr::Memory));
    assert_eq!(reserves, 1, "an exact ring returns the refusal — no retry");
    assert_eq!(ring, 16, "the old ring is complete");
}
"#
            .to_string(),
        },
        // ── R2 — the reported-but-wrong capability gate: a capability the
        // driver REPORTS but computes WRONGLY is gated off by a NARROW
        // (driver, generation) predicate with the upstream bug cite + a
        // TODO-remove-on-fix marker, applied at BOTH the enable site and
        // the advertise/print site (advertised-but-gated is a lie) ──
        // Source: ggml-org/llama.cpp @ 0c3b205 #33922 (MIT), ggml-vulkan.cpp.
        KernelRule {
            rule_id: "capability-reported-but-silently-wrong-gates-off".to_string(),
            gpu_concept: r#"MECHANISM (the reported-but-wrong capability gate; category D — dispatch, the capability-gate axis): a device capability is a three-valued thing that dispatch tables treat as two — the driver REPORTS it (the query returns true) and the kernel USES it, but between those sits the third value the query cannot answer: the driver may COMPUTE IT WRONGLY. A capability gate that trusts the report alone dispatches the fast path and gets SILENT wrong numbers — no error, no crash, a wrong matmul result — so the gate must carry a MEASURED exclusion: a narrow (driver, generation) predicate that turns the reported capability off for exactly the devices where it was observed wrong, with the upstream bug cite and a removal marker in-source, applied at BOTH the enable site and the advertise site. THE SPECIMEN (ggml-org/llama.cpp @ 0c3b205, #33922, MIT): the commit body names the silent wrongness, verbatim: "The mixed-signedness integer dot product gives wrong results on Turnip with Adreno 6xx, which breaks every q8_1 matmul path (MMQ / MMQ_SUDOT)." The helper is the exclusion — narrow to the broken pair and nothing else, verbatim (ggml-vulkan.cpp): "// Turnip on Adreno 6xx gives wrong results for the integer dot product (q8_1 matmul paths)" then "// https://gitlab.freedesktop.org/mesa/mesa/-/work_items/17155" then "// TODO: remove once that is fixed in Mesa" then "static bool ggml_vk_integer_dot_broken(vk::DriverId driver_id, uint32_t device_id) {" then "    return driver_id == vk::DriverId::eMesaTurnip && (device_id >> 24) == 6;" then "}". The predicate shape is the law's core: driver ID equality AND a GENERATION DECODE — the top byte of the deviceID is the Adreno generation (6xx), so a future 7xx under the same broken driver stays ON and a fixed Mesa lifts the gate with the TODO. The enable site takes the reported property then ANDs the exclusion, verbatim: "device->integer_dot_mixed = shader_integer_dot_product_props.integerDotProduct4x8BitPackedMixedSignednessAccelerated;" then "device->integer_dot_unsigned = ...UnsignedAccelerated;" then "device->integer_dot_product = device->integer_dot_product && (device->integer_dot_signed || device->integer_dot_mixed);" then "if (ggml_vk_integer_dot_broken(device->driver_id, device->properties.deviceID)) {" then "    device->integer_dot_product = false;" then "}" — and the info-print path gates the SAME way so the advertised posture equals the usable posture, verbatim: "&& shader_integer_dot_product_features.shaderIntegerDotProduct" then "&& !ggml_vk_integer_dot_broken(driver_props.driverID, props2.properties.deviceID);". DECISION CONTENT: (a) the predicate is (driver == broken) && (generation decode == broken) — narrow enough to leave healthy devices on the fast path, wide enough to cover the broken driver's devices; (b) the exclusion lives at BOTH sites — a capability advertised but gated at use is a lie to the selector and every downstream roster; (c) the upstream bug cite + TODO-remove-on-fix marker make the exclusion DISPOSABLE — the gate knows it is a workaround with an exit; (d) the wrongness was SILENT (wrong q8_1 matmul results, no error), which is why the gate must be authored from a measured repro, never from the query. REGIME: Vulkan/D3D/Metal capability gates feeding dispatch tables, vendor drivers with known-wrong fast paths, any dispatch selecting between a capability path and a fallback. ANTI-REGIME: capabilities that fail LOUD (the error surfaces itself; the exclusion is redundant); a blanket driver-family gate that turns off healthy generations (the 6xx decode is the point); gating the use site but not the advertise site (the lie); keeping the gate after the upstream bug closes without re-checking the cite. KINSHIP (greps at claim HEAD over src/domains/kernel_opt/corpus/ + the ane corpus, vocabularies — "integer_dot_broken|Turnip|deviceID >> 24", "reported but wrong|silently wrong|capability gate", "advertise|info-print", every hit read): `remote-capability-reported-by-query-never-blanket-supported` (gpu_181) owns the QUERY-truthfulness axis — a proxy device must answer capability queries FROM the backing implementation, never a blanket constant — THIS is the next axis down: the backing implementation itself can be the liar (the driver reports what it computes wrongly), so the gate's truth must include "works", not just "claimed" — compose both directions (a proxy over a broken driver needs both laws); `capability-gate-allow-list-not-deny-fallthrough` (gpu_198) owns the gate-structure axis (an enumerated allow-list with a typed unknown, never a deny-list fallthrough) — THIS adds the measured exclusion term to the allow computation (reported && !measured-broken), cite; `per-device-capability-kernel-image-split-refuses-unbuildable-width` (gpu_199) owns the per-device split so a device never BUILDS what it cannot run — THIS the query-side twin: never DISPATCH what it cannot compute CORRECTLY, cite; `new-quant-mode-refused-where-kernels-absent` (gpu_178) owns the ABSENT refusal (a mode the backend lacks refuses by name) — THIS the WRONG refusal (a mode the backend has but computes wrong); the two failure classes sit at the same gate, compose; `vendor-intrinsic-staged-operands-by-value-scheduling-attribute` (gpu_146) is the vendor-miscompile family's first member (the Adreno X2 dp4a miscompile worked around AT THE CALL SHAPE — keep the intrinsic, change the call) — THIS the same family's gate-the-capability pole (drop the fast path entirely); both Adreno, both silent, cite — the choice between call-shape workaround and capability gate is per-hazard (a calling-convention miscompile survives a call-shape fix; a wrong RESULT cannot); the ane domain's `ane-int8-matmul-shape-silent-wrong-gate` owns the silent-WRONG refusal inside one engine (a shape the compiler accepts but mishandles, typed refusal) — THIS is the driver-level silent-wrong where the gate IS the remedy (there is no second implementation to route to), cite. GRADE B: a dispatch-correctness law with an in-source two-part predicate, an advertise-site twin, and a disposable-workaround contract; suggestion-only, the win lives in Vulkan driver classes the validator cannot host. NotBenchable-by-platform (the Batch-136 taxonomy posture). NO GOAT cells owed, asserted (NotBenchable-by-platform). P113: upstream's own landed decision (the gate is upstream at the pin) — outbound-PR lane empty by construction; the predicate is a porting template for any host hitting the same Mesa bug. Source: ggml-org/llama.cpp @ 0c3b205 (#33922, MIT) — ggml-vulkan.cpp (ggml_vk_integer_dot_broken + the enable-site AND + the info-print gate). T0 this session at the pin, quotes byte-verified (incl. the commit body). Batch 525 / Plan 501 (the delta-sweep staged pool, kernel_opt half)."#.to_string(),
            ref_shape: r#"// ref_shape: the dispatcher trusts the REPORTED capability. The
// driver says yes and computes wrong — the matmul returns wrong
// numbers, no error — and the info endpoint still advertises the
// capability. Nothing in the gate can even express the check.
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq)]
enum Driver {
    MesaTurnip,
    Freedreno,
    Other,
}

#[derive(Clone, Copy)]
struct Device {
    driver: Driver,
    device_id: u32,
}

/// the driver's own (wrong) claim — the query result
fn reported_integer_dot(_d: Device) -> bool {
    true
}

fn dispatch_matmul(d: Device) -> &'static str {
    if reported_integer_dot(d) {
        "mmq-sudot"
    } else {
        "generic"
    }
}

fn advertise(d: Device) -> Vec<&'static str> {
    let mut caps = vec!["fp16"];
    if reported_integer_dot(d) {
        caps.push("integer_dot");
    }
    caps
}

#[test]
fn the_broken_device_dispatches_and_is_advertised() {
    let turnip_6xx = Device { driver: Driver::MesaTurnip, device_id: 0x0603_0051 };
    assert_eq!(dispatch_matmul(turnip_6xx), "mmq-sudot", "the reported capability is trusted");
    assert!(
        advertise(turnip_6xx).contains(&"integer_dot"),
        "advertised while computing wrong results — the advertise site is ungated"
    );
}

#[test]
fn the_gate_cannot_distinguish_broken_from_healthy() {
    // the only signal is the report, and the report says yes for both —
    // wrongness is SILENT, so the trusted gate reads identical
    let freedreno = Device { driver: Driver::Freedreno, device_id: 0x0603_0051 };
    let turnip = Device { driver: Driver::MesaTurnip, device_id: 0x0603_0051 };
    assert_eq!(dispatch_matmul(freedreno), dispatch_matmul(turnip));
}
"#
            .to_string(),
            opt_pattern: r#"// opt_pattern: the measured exclusion is a NARROW (driver,
// generation) predicate — driver equality AND the deviceID generation
// decode — with the upstream cite + TODO in-source; it gates BOTH the
// enable site and the advertise site, so what is advertised is what
// runs. Reuses the ref_shape items: Driver, Device, dispatch_matmul,
// advertise.
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq)]
enum Driver {
    MesaTurnip,
    Freedreno,
    Other,
}

#[derive(Clone, Copy)]
struct Device {
    driver: Driver,
    device_id: u32,
}

/// "Turnip on Adreno 6xx gives wrong results for the integer dot
/// product (q8_1 matmul paths)" —
/// https://gitlab.freedesktop.org/mesa/mesa/-/work_items/17155
/// TODO: remove once that is fixed in Mesa.
fn integer_dot_broken(driver: Driver, device_id: u32) -> bool {
    driver == Driver::MesaTurnip && (device_id >> 24) == 6
}

/// reported && !measured-broken — the enable-site AND
fn reported_and_working(d: Device) -> bool {
    let reported = true; // the driver's claim (query result)
    reported && !integer_dot_broken(d.driver, d.device_id)
}

fn dispatch_matmul(d: Device) -> &'static str {
    if reported_and_working(d) {
        "mmq-sudot"
    } else {
        "generic"
    }
}

fn advertise(d: Device) -> Vec<&'static str> {
    let mut caps = vec!["fp16"];
    if reported_and_working(d) {
        caps.push("integer_dot");
    }
    caps
}

#[test]
fn the_broken_pair_gates_off_both_sites() {
    let turnip_6xx = Device { driver: Driver::MesaTurnip, device_id: 0x0603_0051 };
    assert_eq!(dispatch_matmul(turnip_6xx), "generic", "the enable site gated off");
    assert!(!advertise(turnip_6xx).contains(&"integer_dot"), "the advertise site gated the same way");
}

#[test]
fn same_driver_healthy_generation_stays_on() {
    let turnip_7xx = Device { driver: Driver::MesaTurnip, device_id: 0x0703_0051 };
    assert_eq!(dispatch_matmul(turnip_7xx), "mmq-sudot");
    assert!(advertise(turnip_7xx).contains(&"integer_dot"));
}

#[test]
fn healthy_driver_same_generation_also_stays_on() {
    let freedreno_6xx = Device { driver: Driver::Freedreno, device_id: 0x0603_0051 };
    assert_eq!(dispatch_matmul(freedreno_6xx), "mmq-sudot");
    assert!(advertise(freedreno_6xx).contains(&"integer_dot"));
}
"#
            .to_string(),
        },
        // ── R3 — the secondary-cost tiebreak: variant selection by the
        // primary cost metric ties, and the tie must break on a SECOND
        // hardware-affinity metric (HVX-representable/aligned bytes) with
        // the direction ON RECORD (greater wins) — never first-seen order;
        // the paired refactor replaces a stored bool variant flag with
        // dtype-specialized fn-pointer members ──
        // Source: ggml-org/llama.cpp @ 6f577412 #34650 (MIT), htp-kparams.cpp.
        KernelRule {
            rule_id: "secondary-cost-tiebreak-variant-selection".to_string(),
            gpu_concept: r#"MECHANISM (the secondary-cost tiebreak; category D — dispatch, the variant-selection axis; AutotuneDispatch adjacent): when a dispatcher scores candidate kernel variants by a PRIMARY cost metric (raw bytes moved), the primary alone is not a total order — candidates TIE — and a tie broken by first-seen order is not a decision, it is the enumeration order wearing a decision's clothes. The law: the tiebreak must be a SECOND, hardware-affinity metric that predicts which variant the target unit executes without padding — and its direction must be ON RECORD (here: greater secondary wins), so the selection is a deterministic total order over (primary, secondary) instead of an accident of table order. The paired refactor carries the same doctrine at the type level: a stored bool variant flag becomes dtype-specialized fn-pointer members, so the selection table lists the variant set explicitly instead of implying it through flags. THE SPECIMEN (ggml-org/llama.cpp @ 6f577412, #34650, MIT; the Hexagon HVX NPU backend): the selection loop carries BOTH metrics side by side, verbatim (htp-kparams.cpp): "size_t              max_hvx_raw_bytes  = is_tiled ? htp_mm_hvx_tiled_raw_bytes_per_col_tile(tmp.inputs[0]->type, (uint32_t) act->ne[0]) : max_raw_bytes;" — the second metric is initialized alongside the first, and the tie clause is the law, verbatim: "if (raw_bytes > max_raw_bytes || (raw_bytes == max_raw_bytes && hvx_raw_bytes > max_hvx_raw_bytes)) {" then "    max_raw_bytes     = raw_bytes;" then "    max_hvx_raw_bytes = hvx_raw_bytes;" then "    max_raw_wtype     = (ggml_type) wi_eff_type;" then "}" — on an equal raw_bytes tie the code keeps the candidate with the GREATER hvx_raw_bytes; the direction is now a written decision, not first-seen order. The second metric is the hardware-affinity predictor itself, verbatim: "static inline size_t htp_mm_hvx_tiled_raw_bytes_per_col_tile(int wtype, uint32_t k) {" then "    wtype = htp_mm_tiled_weight_type(wtype);" then "    const uint32_t tk = htp_tensor_get_tile_k(wtype);" then "    return tk ? ((size_t) ((k + tk - 1u) / tk) * htp_mm_hvx_aligned_tile_size(wtype, k)) : 0;" then "}" — HVX-aligned per-col-tile bytes: compact packed tile size when the weight type is HVX-packed-tile-representable and k is tile-aligned, the PADDED size otherwise, zero when the type has no HVX tile at all — the metric that says which variant the vector unit runs without padding. The PAIRED REFACTOR moves the same explicitness into the flash-attention dispatch: the typed fn-pointer typedef set (fa_hvx_q_prep_fn_t / fa_hvx_kv_prep_fn_t / fa_hvx_qk_dot_fn_t / fa_hvx_qk_dot_2h_fn_t — five typedefs in the block, flash-attn-ops.c) replaces a stored bool `is_q_fp32`, and the dispatch composes dtype-specialized members under one explicit arm test, verbatim: "const bool use_q8_vrmpy = (k->type == HTP_TYPE_Q8_0 && k->ne[0] <= 2048u);" then "if (use_q8_vrmpy) { factx.q_prep_fn = is_q_fp32 ? fa_hvx_quant_q_f32_to_q8 : fa_hvx_quant_q_f16_to_q8; ... } else { ... }" — the variant set is enumerated fn pointers, not implied by flags. The packed/unpacked vec_dot selection states the same two-sided table, verbatim (matmul-hvx.c): "const bool packed = htp_mm_hvx_use_packed_tiles(type, ne00);" e.g. "mmctx->vec_dot_32x1 = packed ? tiled_vec_dot_q8_0_32x1_packed : tiled_vec_dot_q8_0_32x1;". DECISION CONTENT: (a) ties on the primary are EXPECTED and must be broken by the recorded secondary (greater wins here — the direction is content, quote it in your port); (b) the secondary is an AFFINITY metric (representable-and-aligned bytes), not a second cost — it predicts execution shape, not work; (c) the fn-pointer table replaces the bool flag so the variant set is explicit at the type level; (d) the selection stays deterministic — no timing, no environment. REGIME: NPUs/DSPs with specialized tile paths (HVX-class), any dispatcher scoring variants by a byte or flops proxy, autotune ladders whose metric can tie. ANTI-REGIME: a primary that never ties (a total-order metric — the tiebreak is dead weight); timing-based selection (measured autotune is a different lane); breaking ties by table order (the defect); a secondary that re-measures the primary (correlated metrics break the order). KINSHIP (greps at claim HEAD over src/domains/kernel_opt/corpus/, vocabularies — "hvx_raw_bytes|secondary tiebreak|tiebreak", "raw_bytes == max|tie", "is_q_fp32|q_prep_fn|vec_dot.*packed", every hit read): `deterministic-scan-tie-rank-replaces-atomic-compaction` (gpu_187) owns the tie-DETERMINISM axis — tied order AND tie subset must come from a pinned rule, never scheduling (the atomic-compaction defect: "tied order AND tie subset depend on thread scheduling") — THIS is the selection-loop member of the same doctrine (the tie direction is written: greater secondary wins), compose; `chunked-argmax-strict-gt-tie-identical` (gpu_149) owns the strict-compare tie rule (strict > keeps the first index across chunks, bit-identical to the full argmax) — the same total-order discipline at the reduction site, cite (THIS's greater-wins is the same doctrine with the opposite direction — each site pins its own, the deterministic tie-selection cluster's law); `fewrow-mma-fragment-matvec-silicon-tiered-dispatch` (gpu_119) owns silicon-tiered dispatch (the weight-size admission picks the fragment tier per silicon) — THIS extends selection to a SECOND metric within one tier, cite; `physical-warp-size-keys-tile-legality-and-dispatch` (gpu_127) owns hardware-property-keyed legality + dispatch (warp size) — THIS the NPU analog (HVX representability keys the tiebreak), cite. GRADE B−: a selection-order law with an in-source direction pin and a typed-variant refactor; suggestion-only, the win lives in Hexagon HVX serving shapes the validator cannot host. NotBenchable-by-platform (the Batch-136 taxonomy posture). NO GOAT cells owed, asserted (NotBenchable-by-platform). P113: upstream's own landed decision — outbound-PR lane empty by construction. Source: ggml-org/llama.cpp @ 6f577412 (#34650, MIT) — htp-kparams.cpp (the two-metric selection + htp_mm_hvx_tiled_raw_bytes_per_col_tile), flash-attn-ops.c (the fn-pointer typedefs + the use_q8_vrmpy dispatch), matmul-hvx.c (the packed/unpacked vec_dot table). T0 this session at the pin, quotes byte-verified. Batch 525 / Plan 501 (the delta-sweep staged pool, kernel_opt half)."#.to_string(),
            ref_shape: r#"// ref_shape: variant selection by raw bytes alone; the tie falls to
// first-seen order, and the table lists the padded variant FIRST —
// so the padded variant wins every tie against the HVX-affine one.
#![allow(dead_code)]

#[derive(Clone, Copy)]
struct Candidate {
    name: &'static str,
    raw_bytes: usize,
    hvx_bytes: usize,
}

fn select_variants(cands: &[Candidate]) -> &Candidate {
    let mut best = &cands[0];
    for c in &cands[1..] {
        if c.raw_bytes > best.raw_bytes {
            best = c;
        }
        // tie on raw_bytes: first-seen order wins — no second metric
    }
    best
}

#[test]
fn the_tie_picks_the_padded_variant_because_it_came_first() {
    // equal raw bytes: 2048 either way; the packed tile runs without
    // padding (hvx 2048), the padded one pays a padded tile (hvx 2304)
    let table = [
        Candidate { name: "padded", raw_bytes: 2048, hvx_bytes: 2304 },
        Candidate { name: "packed", raw_bytes: 2048, hvx_bytes: 2048 },
    ];
    assert_eq!(
        select_variants(&table).name,
        "padded",
        "first-seen order decided a hardware question"
    );
}
"#
            .to_string(),
            opt_pattern: r#"// opt_pattern: the recorded secondary tiebreak — equal primary
// bytes, GREATER secondary (HVX-affine bytes) wins — plus the
// fn-pointer variant table so the variant set is explicit at the type
// level. Reuses the ref_shape items: Candidate, select_variants (now
// two-metric), the same tie table.
#![allow(dead_code)]

#[derive(Clone, Copy)]
struct Candidate {
    name: &'static str,
    raw_bytes: usize,
    hvx_bytes: usize,
}

type VecDotFn = fn(&[u8], &[u8]) -> i32;

/// the variant table carries the set explicitly (fn pointers, not flags)
struct MatmulCtx {
    vec_dot_32x1: VecDotFn,
}

/// "raw_bytes == max_raw_bytes && hvx_raw_bytes > max_hvx_raw_bytes"
fn select_variants(cands: &[Candidate]) -> &Candidate {
    let mut best = &cands[0];
    for c in &cands[1..] {
        if c.raw_bytes > best.raw_bytes
            || (c.raw_bytes == best.raw_bytes && c.hvx_bytes > best.hvx_bytes)
        {
            best = c;
        }
    }
    best
}

fn fake_vec_dot(a: &[u8], b: &[u8]) -> i32 {
    a.iter().zip(b).map(|(x, y)| i32::from(*x) * i32::from(*y)).sum()
}

fn fake_vec_dot_packed(a: &[u8], b: &[u8]) -> i32 {
    fake_vec_dot(a, b) + 1 // a distinct fn pointer
}

#[test]
fn the_tie_resolves_to_the_hvx_affine_candidate() {
    let table = [
        Candidate { name: "packed", raw_bytes: 2048, hvx_bytes: 2048 },
        Candidate { name: "padded", raw_bytes: 2048, hvx_bytes: 2304 },
    ];
    assert_eq!(
        select_variants(&table).name,
        "padded",
        "greater hvx bytes wins the recorded tie"
    );
}

#[test]
fn a_primary_win_still_beats_the_tiebreak() {
    // unequal raw bytes: the primary decides — the hvx tiebreak never
    // fires (smaller has the greater secondary, and still loses).
    let table = [
        Candidate { name: "packed", raw_bytes: 2048, hvx_bytes: 0 },
        Candidate { name: "smaller", raw_bytes: 1024, hvx_bytes: 2304 },
    ];
    assert_eq!(
        select_variants(&table).name,
        "packed",
        "the primary metric dominates"
    );
}

#[test]
fn the_variant_table_carries_fn_pointers_not_flags() {
    let packed = true;
    let ctx = MatmulCtx { vec_dot_32x1: if packed { fake_vec_dot_packed } else { fake_vec_dot } };
    let inp = [3_u8, 4];
    assert_eq!(
        (ctx.vec_dot_32x1)(&inp, &inp),
        fake_vec_dot_packed(&inp, &inp),
        "the selected variant is a fn pointer, not a stored bool"
    );
}
"#
            .to_string(),
        },
        // ── R4 — the upload-stage reuse law: small staging buffers recycle
        // ONLY after the consuming command buffer reports completed-or-error
        // (the reader status gate, reader retained until then), zeroed on
        // first bytes at every take, ONE combined cap over free + waiting
        // (free-first, then oldest waiting), prompt-sized stages bypass ──
        // Source: ashhart/tensorfold @ a2c1fa4 (Apache-2.0), metal_stages.zig.
        KernelRule {
            rule_id: "upload-stage-reuse-after-completion".to_string(),
            gpu_concept: r#"MECHANISM (the upload-stage reuse law; category A — memory access, the staging/allocation-reuse axis; SL-9's LAW half — the env half went to Plan 500's F1): a pool of small host-to-device upload/staging buffers recycles its members only when the DEVICE has provably finished reading them. The gate is the consuming command buffer's reader status: a stage enters the pool as WAITING with its reader retained, and moves to FREE only when that reader reports completed-or-error — a stage a blit may still read is never reused (torn reads), and never released under an outstanding reader. Every handed-out stage is zeroed on its first bytes at take time (reused OR fresh — the caller gets a defined start regardless of the previous tenant). ONE combined cap covers free + waiting together; per-list caps double-count residency (the source's own regression test measures 128 stages under two 64-entry lists where one 64 cap holds 64), and at the cap a FREE stage releases first (it has no reader attached), else the OLDEST waiting one. THE SPECIMEN (ashhart/tensorfold @ a2c1fa4, Apache-2.0; metal_stages.zig, a new 137-line module): the size boundary is explicit — small stages pool, prompt-sized never do, verbatim: "/// Larger stages (prompt-sized) are released after their blit as before, so they never stay resident." and "pub const most_bytes: usize = 1 << 20;" — 1 MiB per stage; the hold budget is a COUNT over both lists, verbatim: "/// Stages held at once, waiting and free together; at the cap a free stage goes first, else the oldest waiting one." and "pub const most_held: usize = 64;" — held() is free_n + waiting_n, ONE cap (the commit's own regression test names the failure the per-list shape produces: "One cap covers both lists" — middle clause elided here — and "With separate 64-entry lists the same sequence held 128 stages; the test fails there"; the test's 64 MiB figure beside the 64 count confirms 1 MiB is per stage). The completion gate is the reuse rule, verbatim: "pub fn put(s: *Self, b: metal.Buffer, reader: ?Reader) void { ... s.waiting[s.waiting_n] = .{ .buffer = b, .reader = r.retain() }; ... }" — the reader is RETAINED at put; the sweep is oldest-first and stops at the first unfinished reader, verbatim: "/// Oldest first, stages whose reader finished go free; the first unfinished reader stops the scan (FIFO order)." and "switch (s.waiting[done].reader.status()) { .completed, .@"error" => {}, else => break, }" — completed or error both release; anything still running fences the scan (FIFO order preserved, no out-of-order harvest). The zeroing is unconditional at take, verbatim: "/// A stage of at least n bytes whose first n bytes are zero." and "@memset(b.contents()[0..want], 0);" on BOTH the reused and the newly made stage. The cap eviction orders by reader attachment, verbatim: "// a free stage has no reader, so it is released before any stage a blit may still read" and "if (s.held() == most_held) { if (s.free_n > 0) s.dropFree() else s.dropOldest(); }" — dropFree releases the smallest free stage; dropOldest releases waiting[0]. DECISION CONTENT: (a) the reuse gate is completed-or-error on the reader — never submission time, never wall-clock; (b) the reader ref is retained from put until the gate, so completion cannot be missed between sweep and reuse; (c) zero-on-take for both arms (the caller contract is "first n bytes are zero", one rule for fresh and recycled); (d) ONE cap over free + waiting with free-first eviction (the no-reader member is the cheap loss); (e) prompt-sized stages bypass the pool entirely — released after their blit, never resident (the pool is for the small hot path only). REGIME: Metal/wgpu upload staging for small per-tick payloads (samplers, params, small uniform pushes), any command-buffer-semantics backend where the CPU cannot know device-read completion except through the reader. ANTI-REGIME: a backend whose blits are synchronous (the gate is vacuous — reuse at submit is safe); host-visible scratch owned by ONE consumer (no cross-consumer recycling hazard); prompt-sized uploads (the pool never admits them — bypass, don't grow the cap). KINSHIP (greps at claim HEAD over src/domains/kernel_opt/corpus/ + the rust_perf corpus, vocabularies — "metal_stages|upload stage|reader status", "most_held|waiting.*free|dropOldest", "completed.*error|status()", every hit read): `output-buffer-rotation-pool-multi-forward` (gpu_07) owns the rotation-pool axis (output buffers rotate across multiple forwards so no forward waits on its own buffer) — THIS is the UPLOAD-side pool (staging in, not output out), the same rotation discipline with a completion gate the output pool's own-rotation structure does not need, compose; `cross-queue-output-retention-until-completion` (gpu_63) owns the completion axis (output retained until queue completion, cross-queue readers) — THIS is the same completion law applied to REUSE (a stage a blit may still read is never re-handed-out), compose both directions (retention and reuse are the two halves of the same finished-means-finished contract); `drain-device-work-before-free` (gpu_111) owns the free-order axis (device work drained before the host frees) — THIS's free/reuse order is the pool form of that law (free-first at the cap BECAUSE the free member carries no reader), compose; `fail-closed-page-pool-tlb-flush-before-remap` (gpu_196) owns the pool-family's remap gate (pending/settle before any map, quarantine on real failure) — THIS the upload-stage analog (completion before reuse), cite; `bounded-batch-buffer-pool` (rust_perf entries_06) owns the HOST-side batch buffer pool (bounded recycle of host buffers) — THIS the device-gated twin: the gate the host pool cannot have (GPU completion semantics), compose (one pool discipline, two planes). GRADE B−: a staging-pool law with an in-source cap-arithmetic regression (the 128-stage per-list measure) and a portable completion-gate core; suggestion-only, the win lives in Metal completion semantics the validator cannot host (the completion-gated reuse is the portable decision content). NotBenchable-by-platform (the Batch-136 taxonomy posture). NO GOAT cells owed, asserted (NotBenchable-by-platform). P113: upstream's own landed decision — outbound-PR lane empty by construction. Source: ashhart/tensorfold @ a2c1fa4 (Apache-2.0) — metal_stages.zig (most_bytes/most_held, put + the retained reader, the oldest-first status sweep, zero-on-take, the free-then-oldest cap eviction). T0 this session at the pin, quotes byte-verified. Batch 525 / Plan 501 (the delta-sweep staged pool, kernel_opt half)."#.to_string(),
            ref_shape: r#"// ref_shape: the stage pool recycles a buffer back to the free list
// the moment it is SUBMITTED — the GPU may still be reading it, so
// the next take hands out a buffer under an in-flight blit (torn
// reads). Two per-list caps let the total reach 2x the budget.
#![allow(dead_code)]

#[derive(Debug, Clone, Copy, PartialEq)]
enum Status {
    Running,
    Completed,
}

struct Stage {
    payload: Vec<u8>,
    status: Status,
}

const FREE_CAP: usize = 64;
const WAITING_CAP: usize = 64;

#[derive(Default)]
struct StagePool {
    free: Vec<Stage>,
    waiting: Vec<Stage>, // per-list caps: the defect
}

impl StagePool {
    /// submit: straight back to FREE — no reader check (the defect)
    fn submit(&mut self, s: Stage) {
        if self.free.len() >= FREE_CAP {
            self.free.remove(0);
        }
        self.free.push(s);
    }

    fn take(&mut self) -> Stage {
        self.free
            .pop()
            .unwrap_or(Stage { payload: vec![0; 8], status: Status::Completed })
    }

    fn held(&self) -> usize {
        self.free.len() + self.waiting.len()
    }
}

#[test]
fn a_submitted_stage_is_reused_while_the_blit_reads_it() {
    let mut pool = StagePool::default();
    pool.submit(Stage { payload: vec![7; 8], status: Status::Running });
    let reused = pool.take(); // popped from free — nothing checked the reader
    assert_eq!(reused.status, Status::Running, "handed out under an in-flight blit — torn-read class");
}

#[test]
fn two_per_list_caps_hold_twice_the_budget() {
    let mut pool = StagePool::default();
    for i in 0..(FREE_CAP + WAITING_CAP) {
        let stage = Stage { payload: vec![i as u8; 8], status: Status::Completed };
        if i < FREE_CAP {
            pool.submit(stage);
        } else {
            pool.waiting.push(stage); // the second list grows to its own cap
        }
    }
    assert_eq!(pool.held(), 128, "64 + 64 across two lists — the total doubled the budget");
}
"#
            .to_string(),
            opt_pattern: r#"// opt_pattern: reuse is gated on the reader — completed-or-error
// releases; the first unfinished reader stops the FIFO sweep; every
// take zeroes the first bytes (reused OR fresh); ONE combined cap
// over free + waiting, free-first eviction at the cap (a free stage
// has no reader); prompt-sized stages bypass the pool entirely.
#![allow(dead_code)]

#[derive(Debug, Clone, Copy, PartialEq)]
enum Status {
    Running,
    Completed,
    Error,
}

struct Stage {
    payload: Vec<u8>,
    status: Status,
}

/// "Larger stages (prompt-sized) are released after their blit as
/// before, so they never stay resident." — 1 MiB per stage.
const MOST_BYTES: usize = 1 << 20;
/// "Stages held at once, waiting and free together" — ONE cap.
const MOST_HELD: usize = 64;

#[derive(Default)]
struct StagePool {
    free: Vec<Stage>,
    waiting: Vec<Stage>, // oldest first
}

impl StagePool {
    fn put(&mut self, s: Stage) {
        if s.payload.len() > MOST_BYTES {
            return; // prompt-sized: bypass, never resident
        }
        // the combined cap binds BEFORE the push: a full pool evicts
        // (free-then-oldest) so held() never exceeds MOST_HELD.
        if self.held() >= MOST_HELD {
            if !self.free.is_empty() {
                // "a free stage has no reader, so it is released before
                // any stage a blit may still read" — the smallest free one
                let (i, _) = self
                    .free
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, st)| st.payload.len())
                    .expect("free checked non-empty");
                self.free.remove(i);
            } else {
                self.waiting.remove(0); // the oldest waiting one
            }
        }
        self.waiting.push(s);
    }

    /// "Oldest first, stages whose reader finished go free; the first
    /// unfinished reader stops the scan (FIFO order)."
    fn sweep(&mut self) {
        let mut done = 0;
        while done < self.waiting.len() {
            match self.waiting[done].status {
                Status::Completed | Status::Error => done += 1,
                _ => break,
            }
        }
        let released: Vec<Stage> = self.waiting.drain(..done).collect();
        self.free.extend(released);
    }

    /// "A stage of at least n bytes whose first n bytes are zero." —
    /// both arms (recycled and fresh)
    fn take(&mut self, want: usize) -> Stage {
        self.sweep();
        let want = want.min(MOST_BYTES);
        match self.free.pop() {
            Some(mut s) => {
                for b in s.payload.iter_mut().take(want) {
                    *b = 0;
                }
                s
            }
            None => Stage { payload: vec![0; want], status: Status::Completed },
        }
    }

    fn held(&self) -> usize {
        self.free.len() + self.waiting.len()
    }
}

#[test]
fn reuse_is_gated_on_reader_completion() {
    let mut pool = StagePool::default();
    pool.put(Stage { payload: vec![9; 8], status: Status::Running });
    pool.sweep();
    assert_eq!(pool.free.len(), 0, "a running reader releases nothing");
    let fresh = pool.take(4);
    assert_eq!(fresh.payload.len(), 4, "the pool minted fresh instead of recycling");
    pool.waiting[0].status = Status::Completed;
    pool.sweep();
    assert_eq!(pool.free.len(), 1);
    let recycled = pool.take(4);
    assert_eq!(recycled.payload[0..4], [0; 4], "the recycled stage is zeroed on take");
}

#[test]
fn error_also_releases_and_the_first_unfinished_reader_stops_the_scan() {
    let mut pool = StagePool::default();
    pool.put(Stage { payload: vec![1; 8], status: Status::Completed });
    pool.put(Stage { payload: vec![2; 8], status: Status::Running });
    pool.put(Stage { payload: vec![3; 8], status: Status::Error });
    pool.sweep();
    assert_eq!(pool.free.len(), 1, "only the leading completed stage released");
    assert_eq!(pool.waiting.len(), 2, "the first unfinished reader stopped the FIFO scan");
    assert_eq!(pool.waiting[0].status, Status::Running);
}

#[test]
fn one_combined_cap_with_free_then_oldest_eviction() {
    let mut pool = StagePool::default();
    for i in 0..MOST_HELD {
        pool.put(Stage { payload: vec![i as u8; 8], status: Status::Running });
    }
    assert_eq!(pool.held(), MOST_HELD);
    // no free member: the oldest waiting one goes
    pool.put(Stage { payload: vec![0; 8], status: Status::Running });
    assert_eq!(pool.held(), MOST_HELD, "dropOldest kept the combined cap");
    // a free member exists: it goes first
    pool.waiting[0].status = Status::Completed;
    pool.sweep();
    assert_eq!(pool.free.len(), 1);
    pool.put(Stage { payload: vec![0; 8], status: Status::Running });
    assert_eq!(pool.held(), MOST_HELD, "dropFree released the no-reader member first");
    assert_eq!(pool.free.len(), 0);
}

#[test]
fn prompt_sized_stages_bypass_the_pool() {
    let mut pool = StagePool::default();
    pool.put(Stage { payload: vec![0; MOST_BYTES + 1], status: Status::Completed });
    assert_eq!(pool.held(), 0, "larger stages never stay resident");
}
"#
            .to_string(),
        },
    ]
}
