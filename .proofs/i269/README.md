# Issue 269 POC — the spec→binary refinement proof (methodology lane artifact)

The riir-refine Issue 269 POC's actual proof: **the 152-byte / 38-instruction
AArch64 twin binary of riir-dapps `split_burn_with` implements
`Split.lean`'s four share functions** — a kernel-checked Lean **refinement**
theorem (`binary ⊑ spec`), the "shipped bytes carry the proof" FV-closure
shape (source-spec theorem ⟶ binary-level refinement). The issue is CLOSED
(the record: `HISTORY.md` 2026-12-07 arc); this directory is the durable
artifact so the recipe stays reproducible.

## Recipe

```sh
# toolchain: Lean 4.35.0 via elan (the pin file is beside the proof)
elan install leanprover/lean4:v4.35.0
cd .proofs/i269
~/.elan/bin/lean I269Refinement.lean
```

Expected: **exit 0, zero errors**, and six `depends on axioms` lines —
`refine_accept` / `refine_refusal_nonpos` / `refine_refusal_invalid` /
`binary_partition_exact` / `binary_minted_le_total` on
`[propext, Quot.sound]`, `refine` on
`[propext, Classical.choice, Quot.sound]`. **No `sorryAx`** — any appearance
of `sorryAx` means an unproved step and voids the claim. Warm compile ~4-5 s
on amo; first run longer (kernel checks the 38-instruction interpreter
unfolding and the 30-step run symbolic execution).

## What the file proves (10 sections)

1. **§1 bytes** — the 152-byte `.text.split_burn_with` literal
   (sha256-pinned, extracted by google-deepmind/code-verification's
   `rust-obj2lean` at rustc 1.98.1 aarch64-musl from the POC's twin crate;
   byte-identical at our 1.99.0 pin — the T1 toolchain-skew measurement).
2. **§2 ISA kernel** — the instruction semantics the proof models:
   `w64 / smulh64 / asr11 / lsr63 / add64 / sub64 / mul64 / sat32 /
   movzVal / movkVal`, all `decide`-pinned on bit patterns.
3. **§3 decoder** — `decodeWord` over the hex words, `prog` = the
   38-instruction program, `decode_ok := by decide`.
4. **§4 machine** — `Mach` (x / param / ret as functions, pc, done),
   `execI` (16 instruction shapes incl. `stpRet` pair stores), `step`,
   bounded `run` (fuel 30; the done-check lives in `step`).
5. **§5 spec** — verbatim `Split.lean` copy: the four share functions
   (`total * p / 10000`, floored) + `minted_le_total` / `partition_exact`.
6. **§6-8 bridges** — the arithmetic: `machineQ` (the mulh+asr11+lsr63
   composite equals `n / 10000` on the machine's domain — the div-by-10000
   is LLVM-strength-reduced to madd/msub pairs over the magic constant
   `M = 3777893186295716171 = ⌈2^75/10000⌉`; the floor-division equality is
   the proof's real work, fuzzed separately at 450k cases / 0 divergences),
   cast bridges, and the two refusal arms (`total ≤ 0`, invalid partition).
7. **§8.3 refine_accept** — the accept arm: after the mega-simp
   (`set_option maxRecDepth 1000000` is load-bearing) the four written
   slots equal the spec's share terms and every ret slot ≥ 4 is 0.
8. **§9 corollaries** — `binary_partition_exact` (no-inflation) and
   `binary_minted_le_total` (the mint ceiling) INHERITED by the binary
   from the spec theorems through the refinement.
9. **§refine** — the dispatch: accept ⟹ the four slots, refusal ⟹
   nothing written.
10. **§10 axiom footprint** — the `#print axioms` block above.

## TCB disclosure

Closed-subset decoder + interpreter (33 typed instructions, all
`decide`-pinned against the byte literal), 5 fused instruction pairs
(ldp-pair, stp-pair, madd/msub div, csneg sign arms, sat-add chain),
standalone omega bridges (each theorem's context kept shallow so the kernel
never recurses through the interpreter). Model coverage: 100% of the
atom's instruction classes (T1 census). NOT modeled: PAC/BTI/stack-protector
bits (call-free leaf — none present), memory beyond the abstract
param/ret arrays, and the twin↔shipped struct-layout gap (the standing T1
caveat: this proves the TWIN's bytes; the shipped ledger carries the same
proof modulo that gap — closing it is the follow-on lane, filed in
riir-dapps where the shipped surface lives).

**RESOLVED 2026-12-07 (riir-dapps i170 T1/T2/T3, landed `51766b8` + the
proof-gate commit):** the twin↔shipped gap is CLOSED at the extraction
posture — the REAL crate's documented extraction build reproduces this
file's §1 byte literal EXACTLY (sha256 26a7c053…7b5f553, four postures:
twin + real crate × 1.98.1 + 1.99.0), and the proof module ships inside
riir-dapps `.proofs/RiirDappsProof/Kat/SplitBinary.lean` (51-theorem gate,
no sorryAx). Two NEW disclosures there: the shipped release rlib fully
inlines `split_burn_with` (the refinement binds the extraction posture;
`split_burn` — the DEFAULT-params pool-backing view — is the standalone
shipped caller at 120 B), and the DEPLOYED artifact is the kat-service
worker's wasm32 codegen (the production chain runs through the
arch-independent source-match tests; a wasm semantics lane is the named
follow-on, riir-dapps i170 T5).

## Provenance

- Bytes: google-deepmind/code-verification @ `4cdd81c5` (Apache-2.0),
  `rust-obj2lean`, rustc 1.98.1 aarch64-musl twin (T1); skew-measured
  byte-identical at 1.99.0.
- Decode cross-check: Python re-simulation vs reference semantics,
  100,106 inputs, 0 divergences (T1).
- Arithmetic fuzz: 450,000 cases, 0 divergences (the machineQ identity).
- Proof: session 341 continuation (amo-idle-i269), Lean 4.35.0 core only —
  NO Mathlib (omega / decide / simp only are core).
