# The behavioral-verify lane (behav_verify) — plan 462

**Posture: opt-in** (`behav_verify` implies `fix_verify`; the env latch
`RIIR_REFINE_BEHAV_VERIFY=1` is promote-only — unset boots byte-identically).
Not in the release set. Full gate record: `.benchmarks/182`.

## What it does

After the compile gate keeps an edit, the behavioral leg resolves the
top-level FREE fn covering the edit line, splices the candidate module
(that edit only), and re-runs the crash-class battery
(`src/behavioural_equivalence.rs`): overflow-checks + debug-assertions
armed, panic-payload classes, abort/exit attribution (the
`RIIR_REFINE_BEHAV_SUBPROCESS=1` arm). `Equivalent` stamps the outcome row;
`Divergent` reverts the edit (never Kept — the T4.2 ordering law), writes
the content-addressed intake row at revert time (the G5 flywheel), and
feeds the steer channel (T3). The audit line at run end carries the
scored-fraction — the share of ATTEMPTS that reached a real verdict
(resolution failures are a subset of attempts; the formula counts them
once, the bench-182 false-green is test-pinned in the behav matrix).

## The bench-182 gate outcome (why opt-in)

On the pinned real run (octocrab @ 34346515cc7b, bmo exclusive): the single
keepable edit sat inside an impl METHOD — the driver surface is
deliberately free-fn-only, so 0/1 attempts reached a verdict and the
pre-registered G2.5 floor (≥ 0.25) MISSED. Zero divergence reverts → G6
UNSEEN. Recorded as the finding per the pin; widening (method support) is
real-consumer-gated future work. The machinery (fixtures, replay
byte-identity + falsifier, flywheel idempotency, steer channel) all PASSED
at their gates.
