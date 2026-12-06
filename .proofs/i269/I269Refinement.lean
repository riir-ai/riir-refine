/-
Issue 269 T2 — spec→binary FV-closure POC: the refinement theorem
(`binary ⊑ spec`), kernel-checked by Lean 4.35.0.

REFINES: riir-dapps `.proofs/RiirDappsProof/Kat/Split.lean` (the four `*Share`
functions over Nat — the functions the upstream source-spec theorems
`minted_le_total` / `partition_exact` / `true_burn_nonneg` characterize).
The definitions in section 5 are a verbatim copy of that file at
riir-dapps `develop` (2026-12-06); `BP_DENOM` is inlined from `Kat.Basic`
(= 10000, pinned by the upstream spec-match test `kat_proof_spec_match.rs`,
9 arms). Only `nat_div_mul_le` from `Kat.Basic` was needed — it is core's
`Nat.div_mul_le_self`.

THE BYTES: the exact 152 bytes of
`.raw/i269/twin/Generated/SplitAtoms.bin`,
sha256 26a7c0533850d4edffc73607dd38e1fe5e172d1dca77b27cf67bc646a7b5f553 —
the `.text.split_burn_with` section that `rust-obj2lean` extracted at T1
from the verbatim twin of riir-dapps `src/kat/compose.rs::split_burn_with`,
compiled at rustc 1.99.0 / aarch64-unknown-linux-musl (byte-identical at
1.98.1 and 1.99.0 — the T1 toolchain-skew census; 1.99.0 is the workspace
pin). 0 relocations, call-free leaf — the Tacit precondition holds.

AUTHORITATIVE DECODE — `llvm-mc` (llvm.org 17.x, triple
aarch64-unknown-linux-gnu) over the same bytes:

  cmp x1, #1                    ; flags = total - 1
  b.lt 0x8c                     ; total < 1 → zero path
  ldp w11, w9, [x0]             ; pool_bp, staking_bp (u32, zero-extending)
  ldp w10, w13, [x0, #8]        ; treasury_bp, true_burn_bp
  adds w12, w11, w9             ; ┐ u32 saturating-add chain: each `adds`
  csinv w12, w12, wzr, lo       ; │ + `csinv w12, w12, wzr, lo` pair
  adds w12, w12, w10            ; │ (unsigned overflow → ~wzr = 0xFFFFFFFF)
  csinv w12, w12, wzr, lo       ; │
  adds w12, w12, w13            ; │
  mov w13, #10000               ; │ (this csinv's adds partner sits above)
  csinv w12, w12, wzr, lo       ; ┘
  cmp w12, w13                  ; saturating sum == 10000 ?
  b.ne 0x8c                     ; → zero path
  mul x11, x1, x11              ; n = total * pool_bp   (64-bit low product)
  movz x12, #0x594b             ; ┐
  movk x12, #0x3886, lsl #16    ; │ M = 0x346DC5D63886594B
  mul x9, x1, x9                ; │   = ceil(2^75 / 10000)
  movk x12, #0xc5d6, lsl #32    ; │
  movk x12, #0x346d, lsl #48    ; ┘
  mul x10, x1, x10
  smulh x11, x11, x12           ; high 64 of the signed product (×3)
  smulh x9, x9, x12
  smulh x10, x10, x12
  asr x12, x11, #11             ; floor(m / 2^11)            (×3)
  asr x13, x9, #11
  add x11, x12, x11, lsr #63    ; + sign fix ⇒ floor(n·M / 2^75) = n/10000
  asr x14, x10, #11
  add x9, x13, x9, lsr #63
  add x10, x14, x10, lsr #63
  stp x11, x9, [x8]             ; return slot0 = pool, slot1 = staking
  add x11, x11, x9
  sub x12, x1, x10
  sub x9, x12, x11              ; total - treasury - (pool + staking)
  stp x10, x9, [x8, #16]        ; slot2 = treasury, slot3 = true burn
  ret
  movi v0.2d, #0                ; zero path (both refusals land here)
  stp q0, q0, [x8]              ; 32 zero bytes to the return buffer
  ret

The transcription was additionally cross-checked by re-simulating the
decoded program (exact i64 / smulh / asr / lsr semantics) against the
reference `split_burn_with` semantics over 100,106 fuzzed and edge inputs
— 0 divergences (session record 2026-12-06).

MODEL TCB (disclosed): the decoder (`decodeWord`/`prog`, kernel-decided
from the embedded bytes) and the interpreter (`Mach`/`step`) are THIS
file's own closed-subset model. Sixteen instruction shapes cover every
word; five instruction pairs are modeled as their exact composites
(3 × adds+csinv-lo = one u32 saturating add; cmp+b.cond pairs read the
register comparison directly; movi+stp q0,q0 = one 32-byte zero store).
The upstream `Arm64/Trusted/ISA` decoder is NOT linked here — the byte
hash pins the object, the recorded llvm-mc output above pins the
transcription, and every semantic of the modeled shapes is pinned by
kernel-decided examples in section 2. All stores target the AAPCS64
hidden return buffer (x8); the param words are the caller's `&EpochParams`
memory (four u32s, declaration order — the twin crate's consumed slice).
The x12 movz/movk chain is concretized by `decide`-proved value equations
(v0/v1/v2/hxM over `movzVal`/`movkVal`) — the machine's x12 at each smulh
is exactly the magic constant 3777893186295716171.

CLAIM (the refinement): under the overflow-free domain
(`total ≤ 922337203685477`, the largest total with `total * 10000 ≤
2^63 - 1`), the machine's return buffer equals `Split.lean`'s four share
functions on the accept path and is all-zero on the refusal path
(`total ≤ 0` or invalid params) — the binary's own validity branch is
PROVED as part of the refinement, never assumed. Beyond the domain the
binary's 64-bit arithmetic wraps while the Nat spec does not — the same
range where the Rust source itself diverges from the spec (the upstream
spec-match census's domain), so the refinement covers exactly the range
where the spec characterizes the code. Companion theorems show the binary
inherits `partition_exact` / `minted_le_total` — the shipped bytes carry
the source-spec proof.

Lean note: core's Int division `/` is FLOORED (decide-checked below via
the `asr11 (-11) = -1` example, which discriminates floor from trunc) —
exactly the hardware semantics of ASR and SMULH, so the shift kernels are
plain `/` by the shift amount.
-/

namespace I269

set_option maxHeartbeats 4000000
set_option maxRecDepth 1000000

/- ═══════════════════════════ 1. The bytes ═══════════════════════════

   `SplitAtoms.bin` (sha256 26a7c0533850d4edffc73607dd38e1fe5e172d1dca77b
   27cf67bc646a7b5f553), 152 bytes, little-endian words. -/

def bytes : List Nat :=
  [63, 4, 0, 241, 75, 4, 0, 84, 11, 36, 64, 41,
   10, 52, 65, 41, 108, 1, 9, 43, 140, 49, 159, 90,
   140, 1, 10, 43, 140, 49, 159, 90, 140, 1, 13, 43,
   13, 226, 132, 82, 140, 49, 159, 90, 159, 1, 13, 107,
   225, 2, 0, 84, 43, 124, 11, 155, 108, 41, 139, 210,
   204, 16, 167, 242, 41, 124, 9, 155, 204, 186, 216, 242,
   172, 141, 230, 242, 42, 124, 10, 155, 107, 125, 76, 155,
   41, 125, 76, 155, 74, 125, 76, 155, 108, 253, 75, 147,
   45, 253, 75, 147, 139, 253, 75, 139, 78, 253, 75, 147,
   169, 253, 73, 139, 202, 253, 74, 139, 11, 37, 0, 169,
   107, 1, 9, 139, 44, 0, 10, 203, 137, 1, 11, 203,
   10, 37, 1, 169, 192, 3, 95, 214, 0, 228, 0, 111,
   0, 1, 0, 173, 192, 3, 95, 214]

theorem bytes_len : bytes.length = 152 := by rfl

/-- Word `i` of the atom, little-endian. -/
def wordAt (i : Nat) : Nat :=
  bytes.getD (4 * i) 0 + bytes.getD (4 * i + 1) 0 * 256 +
    bytes.getD (4 * i + 2) 0 * 65536 + bytes.getD (4 * i + 3) 0 * 16777216

/- ═════════════════════ 2. The ISA kernel (closed subset) ═════════════════════ -/

namespace Isa

/-- Unsigned reinterpretation of a 64-bit pattern. -/
def uOf (x : Int) : Int :=
  ((x % 18446744073709551616) + 18446744073709551616) % 18446744073709551616

/-- Signed reinterpretation after a 64-bit wrap. -/
def w64 (x : Int) : Int :=
  if uOf x < 9223372036854775808 then uOf x else uOf x - 18446744073709551616

/-- SMULH: the high 64 bits of the signed 64×64 product. Lean's Int `/`
    is floored — exactly the hardware semantics (|a·b| < 2^126 for every
    64-bit input pair, so the quotient always fits). -/
def smulh64 (a b : Int) : Int := a * b / 18446744073709551616

/-- ASR #11 — the only arithmetic-shift amount the program uses. -/
def asr11 (x : Int) : Int := x / 2048

/-- LSR #63 — the logical top bit. -/
def lsr63 (x : Int) : Int := uOf x / 9223372036854775808

def add64 (a b : Int) : Int := w64 (a + b)
def sub64 (a b : Int) : Int := w64 (a - b)
def mul64 (a b : Int) : Int := w64 (a * b)

/-- u32 saturating add — the exact composite of `adds w_d, w_s, w_o` +
    `csinv w_d, w_d, wzr, lo` (unsigned overflow sets C=0 → ~wzr = 0xFFFFFFFF). -/
def sat32 (v : Int) : Int := if v > 4294967295 then 4294967295 else v

/-- `movz x_d, #v, lsl #(16·hw)` — the zero-extended lane value. -/
def movzVal (v hw : Nat) : Int := ((v * 65536 ^ hw : Nat) : Int)

/-- `movk x_d, #v, lsl #(16·hw)` — keep the lanes below and above, replace
    the target lane (the chain's values stay non-negative, so floored
    `/` and `%` are the exact lane ops). -/
def movkVal (x : Int) (v hw : Nat) : Int :=
  x % ((65536 ^ hw : Nat) : Int) + ((v * 65536 ^ hw : Nat) : Int)
    + x / ((65536 ^ (hw + 1) : Nat) : Int) * ((65536 ^ (hw + 1) : Nat) : Int)

-- Every modeled semantic is pinned by kernel-decided examples:
example : w64 9223372036854775807 = 9223372036854775807 := by decide
example : w64 9223372036854775808 = -9223372036854775808 := by decide
example : w64 (-1) = -1 := by decide
example : w64 (-9223372036854775809) = 9223372036854775807 := by decide
example : smulh64 7 3 = 0 := by decide
example : smulh64 9223372036854775807 9223372036854775807 = 4611686018427387903 := by decide
example : asr11 (-11) = -1 := by decide
example : asr11 20479 = 9 := by decide
example : lsr63 (-1) = 1 := by decide
example : lsr63 18446744073709551615 = 1 := by decide
example : sat32 4294967296 = 4294967295 := by decide
example : sat32 4294967295 = 4294967295 := by decide
example : sat32 10000 = 10000 := by decide

end Isa

/-- `w64` is the identity on the signed 64-bit range. -/
theorem w64_id {x : Int} (h1 : 0 ≤ x) (h2 : x < 9223372036854775808) :
    Isa.w64 x = x := by
  unfold Isa.w64 Isa.uOf
  have hmod : x % 18446744073709551616 = x := by omega
  rw [hmod]
  split <;> omega

/-- n3's side facts, standalone (the omega context stays minimal, and the
    kernel-checks stay shallow on the deeply-nested subtraction term). -/
theorem w64_side_nonneg (t d1 d2 d3 : Nat) (hsum : d1 + d2 + d3 ≤ t) :
    (0 : Int) ≤ ((t : Int) - ((d3 : Nat) : Int) - (((d1 : Nat) : Int) + ((d2 : Nat) : Int))) := by omega
theorem w64_side_lt (t d1 d2 d3 : Nat) (htD : t ≤ 922337203685477) :
    ((t : Int) - ((d3 : Nat) : Int) - (((d1 : Nat) : Int) + ((d2 : Nat) : Int)))
      < 9223372036854775808 := by omega

/-- hnot, standalone. -/
theorem hnot1 (total : Int) (h1 : (1 : Int) ≤ total) : ¬ (total < 1) := by omega

/-- hsum's cast-sum bridge, standalone. -/
theorem castSum3 (a b c s : Nat) (h : a + b + c ≤ s) :
    ((a : Nat) : Int) + ((b : Nat) : Int) + ((c : Nat) : Int) ≤ ((s : Nat) : Int) := by omega

/-- n3's whole statement, standalone. -/
theorem w64_burn_eq (total : Int) (t d1 d2 d3 : Nat) (ht : ((t : Nat) : Int) = total)
    (h0 : (0 : Int) ≤ total - ((d3 : Nat) : Int) - (((d1 : Nat) : Int) + ((d2 : Nat) : Int)))
    (h2 : total - ((d3 : Nat) : Int) - (((d1 : Nat) : Int) + ((d2 : Nat) : Int))
      < 9223372036854775808) :
    Isa.w64 (total - ((d3 : Nat) : Int) - (((d1 : Nat) : Int) + ((d2 : Nat) : Int)))
      = ((t - (d1 + d2 + d3) : Nat) : Int) := by
  rw [← ht]
  have hw := w64_id (x := ((t : Int)) - ((d3 : Nat) : Int)
      - (((d1 : Nat) : Int) + ((d2 : Nat) : Int))) (by omega) (by omega)
  rw [hw]
  omega

/- ═══════════════════ 3. Decoder (kernel-decided from the bytes) ═══════════════════ -/

/-- The typed instruction set: sixteen shapes cover every word of the atom. -/
inductive Instr where
  | bLtTotal (t : Nat)              -- cmp x1, #1 + b.lt (fused: signed total < 1)
  | ldpParam (a b k : Nat)          -- ldp w_a, w_b, [x0, #(8k)]  (param words 2k, 2k+1)
  | satAdd (d s o : Nat)            -- adds + csinv lo (fused u32 saturating add)
  | movW (d v : Nat)                -- mov w_d, #v
  | bNeSum (t : Nat)                -- cmp w12, w13 + b.ne (fused: saturating sum ≠ 10000)
  | mulX (d n m : Nat)              -- mul x_d, x_n, x_m
  | movzX (d v hw : Nat)            -- movz x_d, #v, lsl #(16·hw)
  | movkX (d v hw : Nat)            -- movk x_d, #v, lsl #(16·hw)
  | smulhX (d n m : Nat)            -- smulh x_d, x_n, x_m
  | asrX (d n s : Nat)              -- asr x_d, x_n, #s (s = 11 here)
  | addLsrX (d n m s : Nat)         -- add x_d, x_n, x_m, lsr #s (s = 63 here)
  | addX (d n m : Nat)              -- add x_d, x_n, x_m
  | subX (d n m : Nat)              -- sub x_d, x_n, x_m
  | stpRet (a b k : Nat)            -- stp x_a, x_b, [x8, #(16k)]
  | zeroQuad                        -- movi v0.2d, #0 + stp q0, q0, [x8] (fused)
  | ret
deriving DecidableEq, Repr

/-- Fetch instruction `i` of the program. -/
def getI : List Instr → Nat → Option Instr
  | [], _ => none
  | a :: _, 0 => some a
  | _ :: t, n + 1 => getI t n

/-- Decode word `i`. Words consumed by a composite return `none`;
    both branch targets point at word 35 (the zero path) = program index 30. -/
def decodeWord (i : Nat) : Option Instr :=
  match wordAt i with
  | 0xF100043F => none                    -- cmp x1, #1     (consumed by word 1)
  | 0x5400044B => some (.bLtTotal 30)     -- b.lt 0x8c
  | 0x2940240B => some (.ldpParam 11 9 0)
  | 0x2941340A => some (.ldpParam 10 13 1)
  | 0x2B09016C => some (.satAdd 12 11 9)  -- consumes word 5
  | 0x5A9F318C => none                    -- csinv (consumed by the preceding adds)
  | 0x2B0A018C => some (.satAdd 12 12 10) -- consumes word 7
  | 0x2B0D018C => some (.satAdd 12 12 13) -- consumes word 10
  | 0x5284E20D => some (.movW 13 10000)
  | 0x6B0D019F => none                    -- cmp w12, w13   (consumed by word 12)
  | 0x540002E1 => some (.bNeSum 30)       -- b.ne 0x8c
  | 0x9B0B7C2B => some (.mulX 11 1 11)
  | 0xD28B296C => some (.movzX 12 22859 0)
  | 0xF2A710CC => some (.movkX 12 14470 1)
  | 0x9B097C29 => some (.mulX 9 1 9)
  | 0xF2D8BACC => some (.movkX 12 50646 2)
  | 0xF2E68DAC => some (.movkX 12 13421 3)
  | 0x9B0A7C2A => some (.mulX 10 1 10)
  | 0x9B4C7D6B => some (.smulhX 11 11 12)
  | 0x9B4C7D29 => some (.smulhX 9 9 12)
  | 0x9B4C7D4A => some (.smulhX 10 10 12)
  | 0x934BFD6C => some (.asrX 12 11 11)
  | 0x934BFD2D => some (.asrX 13 9 11)
  | 0x8B4BFD8B => some (.addLsrX 11 12 11 63)
  | 0x934BFD4E => some (.asrX 14 10 11)
  | 0x8B49FDA9 => some (.addLsrX 9 13 9 63)
  | 0x8B4AFDCA => some (.addLsrX 10 14 10 63)
  | 0xA900250B => some (.stpRet 11 9 0)
  | 0x8B09016B => some (.addX 11 11 9)
  | 0xCB0A002C => some (.subX 12 1 10)
  | 0xCB0B0189 => some (.subX 9 12 11)
  | 0xA901250A => some (.stpRet 10 9 1)
  | 0xD65F03C0 => some .ret               -- words 34 and 37
  | 0x6F00E400 => some .zeroQuad          -- word 35, consumes word 36
  | 0xAD000100 => none                    -- stp q0, q0 (consumed by word 35)
  | _ => none

/-- The program: the 33 decoded instructions of the 152-byte atom. -/
def prog : List Instr := (List.range 38).filterMap decodeWord

/-- The kernel-checked transcription: the embedded bytes decode to exactly
    the llvm-mc program above (composites fused as disclosed). -/
theorem decode_ok :
    prog = [.bLtTotal 30,
      .ldpParam 11 9 0, .ldpParam 10 13 1,
      .satAdd 12 11 9, .satAdd 12 12 10, .satAdd 12 12 13, .movW 13 10000,
      .bNeSum 30,
      .mulX 11 1 11, .movzX 12 22859 0, .movkX 12 14470 1,
      .mulX 9 1 9, .movkX 12 50646 2, .movkX 12 13421 3, .mulX 10 1 10,
      .smulhX 11 11 12, .smulhX 9 9 12, .smulhX 10 10 12,
      .asrX 12 11 11, .asrX 13 9 11, .addLsrX 11 12 11 63,
      .asrX 14 10 11, .addLsrX 9 13 9 63, .addLsrX 10 14 10 63,
      .stpRet 11 9 0, .addX 11 11 9, .subX 12 1 10, .subX 9 12 11,
      .stpRet 10 9 1, .ret, .zeroQuad, .ret] := by decide

/- ═══════════════════════════ 4. The machine ═══════════════════════════ -/

structure Mach where
  x : Nat → Int          -- general registers (x0..x30)
  param : Nat → Nat      -- the caller's param memory: four u32 words at x0
  ret : Nat → Int        -- the 32-byte return buffer at x8: four i64 slots
  pc : Nat
  done : Bool

def upd (f : Nat → Int) (d : Nat) (v : Int) : Nat → Int :=
  fun r => if r = d then v else f r

def execI (m : Mach) (i : Instr) : Mach :=
  match i with
  | .bLtTotal t => if m.x 1 < 1 then { m with pc := t } else { m with pc := m.pc + 1 }
  | .ldpParam a b k =>
      { m with x := upd (upd m.x a (m.param (2 * k))) b (m.param (2 * k + 1)), pc := m.pc + 1 }
  | .satAdd d s o => { m with x := upd m.x d (Isa.sat32 (m.x s + m.x o)), pc := m.pc + 1 }
  | .movW d v => { m with x := upd m.x d v, pc := m.pc + 1 }
  | .bNeSum t => if m.x 12 = m.x 13 then { m with pc := m.pc + 1 } else { m with pc := t }
  | .mulX d n mm => { m with x := upd m.x d (Isa.mul64 (m.x n) (m.x mm)), pc := m.pc + 1 }
  | .movzX d v hw => { m with x := upd m.x d (Isa.movzVal v hw), pc := m.pc + 1 }
  | .movkX d v hw => { m with x := upd m.x d (Isa.movkVal (m.x d) v hw), pc := m.pc + 1 }
  | .smulhX d n mm => { m with x := upd m.x d (Isa.smulh64 (m.x n) (m.x mm)), pc := m.pc + 1 }
  | .asrX d n s => { m with x := upd m.x d (Isa.asr11 (m.x n)), pc := m.pc + 1 }
  | .addLsrX d n mm s =>
      { m with x := upd m.x d (Isa.add64 (m.x n) (Isa.lsr63 (m.x mm))), pc := m.pc + 1 }
  | .addX d n mm => { m with x := upd m.x d (Isa.add64 (m.x n) (m.x mm)), pc := m.pc + 1 }
  | .subX d n mm => { m with x := upd m.x d (Isa.sub64 (m.x n) (m.x mm)), pc := m.pc + 1 }
  | .stpRet a b k =>
      { m with ret := upd (upd m.ret (2 * k) (m.x a)) (2 * k + 1) (m.x b), pc := m.pc + 1 }
  | .zeroQuad => { m with ret := fun _ => 0, pc := m.pc + 1 }
  | .ret => { m with done := true }

/-- One machine step over the decoded program. -/
def step (m : Mach) : Mach :=
  if m.done then m
  else
    match getI prog m.pc with
    | none => { m with done := true }
    | some i => execI m i

/-- Bounded execution (fuel 30 covers the accept path exactly — 30 steps
    to the ret at pc 29 — and every refusal path is shorter; `step` holds
    the done-check, so a halted machine is a step-fixed-point). -/
def run : Nat → Mach → Mach
  | 0, m => m
  | n + 1, m => run n (step m)

theorem hrun (m : Mach) (n : Nat) : run (n + 1) m = run n (step m) := rfl

/-- The out-of-range ret slots are 0 (standalone: opaque slot-terms keep
    the omega/simp contexts shallow). -/
theorem ret_out_zero (v0' v1' v2' v3' : Int) : ∀ k ≥ 4,
    (upd (upd (upd (upd (fun _ => (0 : Int)) 0 v0') 1 v1') 2 v2') 3 v3') k = 0 := by
  intro k hk
  simp only [upd]
  rw [if_neg (by omega : k ≠ (3 : Nat)), if_neg (by omega : k ≠ (2 : Nat)),
    if_neg (by omega : k ≠ (1 : Nat)), if_neg (by omega : k ≠ (0 : Nat))]

/-- `init`: x1 = total (the `MicroKat` by value), x0 = the params pointer
    (its memory abstracted as the four u32 words), x8 = the return buffer,
    all other registers 0 (the program reads none of them before writing). -/
def init (pool staking treasury burn : Nat) (total : Int) : Mach :=
  { x := fun r => if r = 1 then total else 0,
    param := fun k => if k = 0 then pool else if k = 1 then staking
                      else if k = 2 then treasury else burn,
    ret := fun _ => 0, pc := 0, done := false }

/- ═══════════════ 5. The spec side (verbatim copy of Split.lean) ═══════════════ -/

namespace Spec

structure SplitParams where
  pool : Nat
  staking : Nat
  treasury : Nat
  true_burn : Nat
deriving Inhabited, DecidableEq, Repr

def SplitParams.valid (p : SplitParams) : Prop :=
  p.pool + p.staking + p.treasury + p.true_burn = 10000

def poolShare (p : SplitParams) (total : Nat) : Nat := total * p.pool / 10000

def stakingShare (p : SplitParams) (total : Nat) : Nat := total * p.staking / 10000

def treasuryShare (p : SplitParams) (total : Nat) : Nat := total * p.treasury / 10000

def trueBurnShare (p : SplitParams) (total : Nat) : Nat :=
  total - (poolShare p total + stakingShare p total + treasuryShare p total)

theorem minted_le_total (p : SplitParams) (total : Nat) (hv : p.valid) :
    poolShare p total + stakingShare p total + treasuryShare p total ≤ total := by
  simp only [SplitParams.valid] at hv
  simp only [poolShare, stakingShare, treasuryShare]
  have h1 := Nat.div_mul_le_self (total * p.pool) 10000
  have h2 := Nat.div_mul_le_self (total * p.staking) 10000
  have h3 := Nat.div_mul_le_self (total * p.treasury) 10000
  have hvalid : total * p.pool + total * p.staking + total * p.treasury
      + total * p.true_burn = total * 10000 := by
    rw [← hv, Nat.mul_add, Nat.mul_add, Nat.mul_add]
  omega

theorem partition_exact (p : SplitParams) (total : Nat) (hv : p.valid) :
    poolShare p total + stakingShare p total + treasuryShare p total
      + trueBurnShare p total = total := by
  have h := minted_le_total p total hv
  simp only [trueBurnShare]
  omega

end Spec

/- ═══════════════ 6. The magic-number identity (the div-by-10000 proof) ═══════════════

   LLVM strength-reduced `/ 10000` into `q = (smulh(n, M) asr 11) +
   (smulh(n, M) lsr 63)` with M = 0x346DC5D63886594B = 3777893186295716171
   = ⌈2^75 / 10000⌉. `machineQ` proves that composite equals `n / 10000`
   on the overflow-free domain — the "real work" T2 named. (All-Int
   statements: a def-atom would be opaque to omega's linearity, and
   Nat↔Int div bridges stay outside the chain.) -/

theorem magic_facts : 3777893186295716171 * 10000
    = 37778931862957161709568 + 432 := by decide

/-- The one-cast bridge: floored Int division of a Nat cast is the cast
    of the Nat division. -/
theorem castDiv (a k : Nat) : ((a : Int)) / ((k : Int)) = (((a / k : Nat) : Int)) := by
  have h1 := Nat.div_add_mod a k
  have h2 : ((k : Int)) * (((a : Int)) / ((k : Int))) + ((a : Int)) % ((k : Int))
      = ((a : Int)) := by
    rw [Int.emod_def]
    omega
  have h3 : ((a : Int)) % ((k : Int)) = (((a % k : Nat) : Int)) := by omega
  omega

/-- Cast-mul bridge (standalone: omega's context stays minimal). -/
theorem castMul (t p : Nat) : ((t : Int)) * ((p : Int)) = (((t * p : Nat) : Int)) := by omega

/-- LSR #63 of the smulh result is 0 on the machine's domain (abstract-Q
    form: omega closes it on bounds, never on the div atom itself). -/
theorem lsr63_zero (Q : Int) (h1 : 0 ≤ Q) (h2 : Q < 4611686018427387904) :
    Isa.lsr63 Q = 0 := by
  unfold Isa.lsr63 Isa.uOf
  have hmod : Q % 18446744073709551616 = Q := by omega
  rw [hmod]
  omega

/-- The machine's composite for one share — the three-instruction division
    sequence (`smulh`, `asr #11`, `add …, lsr #63` through `add64`) —
    equals the spec's floor division, for every non-negative n in the
    overflow-free domain. (All-Int: no Nat↔Int div bridges inside.) -/
theorem machineQ (n : Int) (hnn : 0 ≤ n) (hdom : n ≤ 9223372036854770000) :
    Isa.w64 (Isa.asr11 (Isa.smulh64 n 3777893186295716171)
        + Isa.lsr63 (Isa.smulh64 n 3777893186295716171))
      = n / 10000 := by
  have hsm : Isa.smulh64 n 3777893186295716171
      = n * 3777893186295716171 / 18446744073709551616 := rfl
  have hQ1 : 0 ≤ n * 3777893186295716171 / 18446744073709551616 := by omega
  have hQ2 : n * 3777893186295716171 / 18446744073709551616 < 4611686018427387904 := by omega
  rw [hsm, lsr63_zero _ hQ1 hQ2, show ∀ a : Int, a + 0 = a from by intro a; omega]
  have hasr : Isa.asr11 (n * 3777893186295716171 / 18446744073709551616)
      = n * 3777893186295716171 / 18446744073709551616 / 2048 := rfl
  rw [hasr]
  have hw : Isa.w64 (n * 3777893186295716171 / 18446744073709551616 / 2048)
      = n * 3777893186295716171 / 18446744073709551616 / 2048 :=
    w64_id (by omega) (by omega)
  rw [hw]
  have hcomp : n * 3777893186295716171 / 18446744073709551616 / 2048
      = n * 3777893186295716171 / 37778931862957161709568 := by omega
  rw [hcomp]
  have hM : (3777893186295716171 : Int) * 10000
      = 37778931862957161709568 + 432 := by decide
  have f1 : (37778931862957161709568 : Int) * (n * 3777893186295716171
      / 37778931862957161709568) ≤ n * 3777893186295716171 := by omega
  have f2 : n * 3777893186295716171 < 37778931862957161709568
      * (n * 3777893186295716171 / 37778931862957161709568 + 1) := by omega
  have f3 : (10000 : Int) * (n / 10000) ≤ n := by omega
  have f4 : n < 10000 * (n / 10000 + 1) := by omega
  have hsmall : n * 432 < 37778931862957161709568 := by omega
  omega

/- ═══════════════════════════ 7. Saturating-chain facts ═══════════════════════════ -/

theorem sat_eq_10000 {v : Int} (h : Isa.sat32 v = 10000) : v = 10000 := by
  unfold Isa.sat32 at h
  split at h <;> omega

theorem sat_id {v : Int} (h : v ≤ 4294967295) : Isa.sat32 v = v := by
  unfold Isa.sat32
  split <;> omega

/- ═══════════════════════════ 8. The refinement ═══════════════════════════

   Execution is discharged in two kernel-checked phases: 30 targeted `rw`s
   unroll the fuel into a symbolic step-tower (cheap — one rewrite each,
   no term re-traversal), then ONE bounded simp folds the tower against
   the decoded program — per-pc fetch facts (`gN`: the pc after k steps is
   spelled `0 + 1 + … + 1`, k ones), the branch facts, the Bool-ite
   reducers, and the per-instruction value facts — landing in the spec's
   closed form. -/

/-- **Refinement, refusal arm 1** — `total ≤ 0` drives `cmp x1, #1; b.lt`
    into the zero path: the return buffer comes back all zeros.
    No domain hypothesis. -/
theorem refine_refusal_nonpos (pool staking treasury burn : Nat) (total : Int)
    (h : total ≤ 0) :
    (run 30 (init pool staking treasury burn total)).ret 0 = 0
    ∧ (run 30 (init pool staking treasury burn total)).ret 1 = 0
    ∧ (run 30 (init pool staking treasury burn total)).ret 2 = 0
    ∧ (run 30 (init pool staking treasury burn total)).ret 3 = 0
    ∧ ∀ k ≥ 4, (run 30 (init pool staking treasury burn total)).ret k = 0 := by
  have g0 : getI prog 0 = some (.bLtTotal 30) := by decide
  have gz : getI prog 30 = some .zeroQuad := by decide
  have gr : getI prog (30 + 1) = some .ret := by decide
  repeat rw [hrun]
  simp only [run, step, execI, init, upd, g0, gz, gr,
    if_pos (show (total : Int) < 1 by omega),
    if_pos (by decide : ((true : Bool) = true)),
    if_neg (by decide : ¬ ((false : Bool) = true)),
    if_pos (by trivial : True)]
  exact ⟨trivial, trivial, trivial, trivial, fun _ _ => trivial⟩

/-- **Refinement, refusal arm 2** — invalid params (saturating sum ≠ 10000)
    drive `cmp w12, w13; b.ne` into the zero path. No domain hypothesis. -/
theorem refine_refusal_invalid (pool staking treasury burn : Nat) (total : Int)
    (h1 : 1 ≤ total) (hinv : pool + staking + treasury + burn ≠ 10000) :
    (run 30 (init pool staking treasury burn total)).ret 0 = 0
    ∧ (run 30 (init pool staking treasury burn total)).ret 1 = 0
    ∧ (run 30 (init pool staking treasury burn total)).ret 2 = 0
    ∧ (run 30 (init pool staking treasury burn total)).ret 3 = 0
    ∧ ∀ k ≥ 4, (run 30 (init pool staking treasury burn total)).ret k = 0 := by
  have hchain : Isa.sat32 (Isa.sat32 (Isa.sat32 (((pool : Nat) : Int)
        + ((staking : Nat) : Int)) + ((treasury : Nat) : Int))
        + ((burn : Nat) : Int)) ≠ ((10000 : Nat) : Int) := by
    intro hc
    unfold Isa.sat32 at hc
    split at hc <;> split at hc <;> split at hc <;> omega
  have g0 : getI prog 0 = some (.bLtTotal 30) := by decide
  have g1 : getI prog (0 + 1) = some (.ldpParam 11 9 0) := by decide
  have g2 : getI prog (0 + 1 + 1) = some (.ldpParam 10 13 1) := by decide
  have g3 : getI prog (0 + 1 + 1 + 1) = some (.satAdd 12 11 9) := by decide
  have g4 : getI prog (0 + 1 + 1 + 1 + 1) = some (.satAdd 12 12 10) := by decide
  have g5 : getI prog (0 + 1 + 1 + 1 + 1 + 1) = some (.satAdd 12 12 13) := by decide
  have g6 : getI prog (0 + 1 + 1 + 1 + 1 + 1 + 1) = some (.movW 13 10000) := by decide
  have g7 : getI prog (0 + 1 + 1 + 1 + 1 + 1 + 1 + 1) = some (.bNeSum 30) := by decide
  have gz : getI prog 30 = some .zeroQuad := by decide
  have gr : getI prog (30 + 1) = some .ret := by decide
  repeat rw [hrun]
  simp only [run, step, execI, init, upd, g0, g1, g2, g3, g4, g5, g6, g7, gz, gr,
    if_neg (show ¬ (total < 1) by omega),
    if_neg hchain,
    if_pos (by decide : ((true : Bool) = true)),
    if_neg (by decide : ¬ ((false : Bool) = true)),
    if_pos (by trivial : True),
    if_neg (by decide : ¬ ((1 : Nat) = 9)), if_neg (by decide : ¬ ((1 : Nat) = 10)),
    if_neg (by decide : ¬ ((1 : Nat) = 11)), if_neg (by decide : ¬ ((1 : Nat) = 12)),
    if_neg (by decide : ¬ ((1 : Nat) = 13)), if_neg (by decide : ¬ ((1 : Nat) = 14)),
    if_neg (by decide : ¬ ((9 : Nat) = 10)), if_neg (by decide : ¬ ((9 : Nat) = 11)),
    if_neg (by decide : ¬ ((9 : Nat) = 12)), if_neg (by decide : ¬ ((9 : Nat) = 13)),
    if_neg (by decide : ¬ ((9 : Nat) = 14)), if_neg (by decide : ¬ ((10 : Nat) = 9)),
    if_neg (by decide : ¬ ((10 : Nat) = 11)), if_neg (by decide : ¬ ((10 : Nat) = 12)),
    if_neg (by decide : ¬ ((10 : Nat) = 13)), if_neg (by decide : ¬ ((10 : Nat) = 14)),
    if_neg (by decide : ¬ ((11 : Nat) = 9)), if_neg (by decide : ¬ ((11 : Nat) = 10)),
    if_neg (by decide : ¬ ((11 : Nat) = 12)), if_neg (by decide : ¬ ((11 : Nat) = 13)),
    if_neg (by decide : ¬ ((11 : Nat) = 14)), if_neg (by decide : ¬ ((12 : Nat) = 9)),
    if_neg (by decide : ¬ ((12 : Nat) = 10)), if_neg (by decide : ¬ ((12 : Nat) = 11)),
    if_neg (by decide : ¬ ((12 : Nat) = 13)), if_neg (by decide : ¬ ((12 : Nat) = 14)),
    if_neg (by decide : ¬ ((13 : Nat) = 9)), if_neg (by decide : ¬ ((13 : Nat) = 10)),
    if_neg (by decide : ¬ ((13 : Nat) = 11)), if_neg (by decide : ¬ ((13 : Nat) = 12)),
    if_neg (by decide : ¬ ((13 : Nat) = 14)), if_neg (by decide : ¬ ((14 : Nat) = 9)),
    if_neg (by decide : ¬ ((14 : Nat) = 10)), if_neg (by decide : ¬ ((14 : Nat) = 11)),
    if_pos (by decide : ((9 : Nat) = 9)),
    if_pos (by decide : ((10 : Nat) = 10)),
    if_pos (by decide : ((11 : Nat) = 11)),
    if_pos (by decide : ((12 : Nat) = 12)),
    if_pos (by decide : ((13 : Nat) = 13)),
    if_pos (by decide : ((14 : Nat) = 14)),
    if_pos (by decide : ((0 : Nat) = 0)),
    if_pos (by decide : ((1 : Nat) = 1)),
    if_pos (by decide : ((2 : Nat) = 2)),
    if_pos (by decide : ((3 : Nat) = 3)),
    if_pos (by decide : ((2 * 0 : Nat) = 0)),
    if_neg (by decide : ¬ ((2 * 0 : Nat) = 1)),
    if_neg (by decide : ¬ ((2 * 0 : Nat) = 2)),
    if_neg (by decide : ¬ ((2 * 0 : Nat) = 3)),
    if_pos (by decide : ((2 * 0 + 1 : Nat) = 1)),
    if_neg (by decide : ¬ ((2 * 0 + 1 : Nat) = 0)),
    if_neg (by decide : ¬ ((2 * 0 + 1 : Nat) = 2)),
    if_neg (by decide : ¬ ((2 * 0 + 1 : Nat) = 3)),
    if_pos (by decide : ((2 * 1 : Nat) = 2)),
    if_neg (by decide : ¬ ((2 * 1 : Nat) = 0)),
    if_neg (by decide : ¬ ((2 * 1 : Nat) = 1)),
    if_neg (by decide : ¬ ((2 * 1 : Nat) = 3)),
    if_pos (by decide : ((2 * 1 + 1 : Nat) = 3)),
    if_neg (by decide : ¬ ((2 * 1 + 1 : Nat) = 0)),
    if_neg (by decide : ¬ ((2 * 1 + 1 : Nat) = 1)),
    if_neg (by decide : ¬ ((2 * 1 + 1 : Nat) = 2)),
    if_neg (by decide : ¬ ((14 : Nat) = 12)), if_neg (by decide : ¬ ((14 : Nat) = 13))]
  exact ⟨trivial, trivial, trivial, trivial, fun _ _ => trivial⟩

/-- **The refinement, accept arm** — the binary computes `Split.lean`'s
    four share functions into the return buffer. Hypotheses: non-negative
    total in the overflow-free domain and a valid partition (the binary
    checks the latter itself — `refine_refusal_invalid` proves the refusal
    side; here it is assumed only to skip that path). -/
theorem refine_accept (pool staking treasury burn : Nat) (total : Int)
    (h1 : 1 ≤ total) (hv : pool + staking + treasury + burn = 10000)
    (hdom : total ≤ 922337203685477) :
    (run 30 (init pool staking treasury burn total)).ret 0
        = (((total.toNat * pool / 10000 : Nat) : Int))
    ∧ (run 30 (init pool staking treasury burn total)).ret 1
        = (((total.toNat * staking / 10000 : Nat) : Int))
    ∧ (run 30 (init pool staking treasury burn total)).ret 2
        = (((total.toNat * treasury / 10000 : Nat) : Int))
    ∧ (run 30 (init pool staking treasury burn total)).ret 3
        = (((total.toNat - (total.toNat * pool / 10000
            + total.toNat * staking / 10000 + total.toNat * treasury / 10000) : Nat) : Int))
    ∧ ∀ k ≥ 4, (run 30 (init pool staking treasury burn total)).ret k = 0 := by
  have ht : ((total.toNat : Nat) : Int) = total := by omega
  have hf1 : pool ≤ 10000 := by omega
  have hf2 : staking ≤ 10000 := by omega
  have hf3 : treasury ≤ 10000 := by omega
  have hf4 : burn ≤ 10000 := by omega
  -- product bounds (Nat.mul_le_mul: omega is linear-only, never multiplies bounds)
  have htD : total.toNat ≤ 922337203685477 := by omega
  have hnP : total.toNat * pool ≤ 922337203685477 * 10000 :=
    Nat.mul_le_mul htD hf1
  have hnS : total.toNat * staking ≤ 922337203685477 * 10000 :=
    Nat.mul_le_mul htD hf2
  have hnT : total.toNat * treasury ≤ 922337203685477 * 10000 :=
    Nat.mul_le_mul htD hf3
  have qP := machineQ ((total.toNat * pool : Nat) : Int)
    (Int.ofNat_nonneg _) (Int.ofNat_le.mpr hnP)
  have qS := machineQ ((total.toNat * staking : Nat) : Int)
    (Int.ofNat_nonneg _) (Int.ofNat_le.mpr hnS)
  have qT := machineQ ((total.toNat * treasury : Nat) : Int)
    (Int.ofNat_nonneg _) (Int.ofNat_le.mpr hnT)
  have bP : ((total.toNat * pool : Nat) : Int) / 10000
      = ((total.toNat * pool / 10000 : Nat) : Int) := castDiv _ _
  have bS : ((total.toNat * staking : Nat) : Int) / 10000
      = ((total.toNat * staking / 10000 : Nat) : Int) := castDiv _ _
  have bT : ((total.toNat * treasury : Nat) : Int) / 10000
      = ((total.toNat * treasury / 10000 : Nat) : Int) := castDiv _ _
  -- quotient bounds: Nat side first, then the one-cast bridge
  have hqP : ((total.toNat * pool / 10000 : Nat) : Int) ≤ total := by
    have hb := Nat.div_mul_le_self (total.toNat * pool) 10000
    have h2 : total.toNat * pool ≤ total.toNat * 10000 := Nat.mul_le_mul (by omega) hf1
    have h3 : total.toNat * pool / 10000 * 10000 ≤ total.toNat * 10000 :=
      Nat.le_trans hb h2
    have h1 : total.toNat * pool / 10000 ≤ total.toNat :=
      Nat.le_of_mul_le_mul_right h3 (by omega)
    rw [← ht, Int.ofNat_le]
    exact h1
  have hqS : ((total.toNat * staking / 10000 : Nat) : Int) ≤ total := by
    have hb := Nat.div_mul_le_self (total.toNat * staking) 10000
    have h2 : total.toNat * staking ≤ total.toNat * 10000 := Nat.mul_le_mul (by omega) hf2
    have h3 : total.toNat * staking / 10000 * 10000 ≤ total.toNat * 10000 :=
      Nat.le_trans hb h2
    have h1 : total.toNat * staking / 10000 ≤ total.toNat :=
      Nat.le_of_mul_le_mul_right h3 (by omega)
    rw [← ht, Int.ofNat_le]
    exact h1
  have hqT : ((total.toNat * treasury / 10000 : Nat) : Int) ≤ total := by
    have hb := Nat.div_mul_le_self (total.toNat * treasury) 10000
    have h2 : total.toNat * treasury ≤ total.toNat * 10000 := Nat.mul_le_mul (by omega) hf3
    have h3 : total.toNat * treasury / 10000 * 10000 ≤ total.toNat * 10000 :=
      Nat.le_trans hb h2
    have h1 : total.toNat * treasury / 10000 ≤ total.toNat :=
      Nat.le_of_mul_le_mul_right h3 (by omega)
    rw [← ht, Int.ofNat_le]
    exact h1
  have hsumNat : total.toNat * pool / 10000 + total.toNat * staking / 10000
      + total.toNat * treasury / 10000 ≤ total.toNat := by
    have hb1 := Nat.div_mul_le_self (total.toNat * pool) 10000
    have hb2 := Nat.div_mul_le_self (total.toNat * staking) 10000
    have hb3 := Nat.div_mul_le_self (total.toNat * treasury) 10000
    have hvalid : total.toNat * pool + total.toNat * staking + total.toNat * treasury
        + total.toNat * burn = total.toNat * 10000 := by
      rw [← hv, Nat.mul_add, Nat.mul_add, Nat.mul_add]
    omega
  have hsumI : ((total.toNat * pool / 10000 : Nat) : Int)
      + ((total.toNat * staking / 10000 : Nat) : Int)
      + ((total.toNat * treasury / 10000 : Nat) : Int)
      ≤ ((total.toNat : Nat) : Int) := by omega
  have hsum : ((total.toNat * pool / 10000 : Nat) : Int) + ((total.toNat * staking / 10000 : Nat) : Int)
      + ((total.toNat * treasury / 10000 : Nat) : Int) ≤ total := by
    rw [← ht]
    exact castSum3 (total.toNat * pool / 10000) (total.toNat * staking / 10000)
      (total.toNat * treasury / 10000) total.toNat hsumNat
  -- the product registers do not wrap (cast-mul bridge, then the Nat bound)
  have cmP : total * ((pool : Nat) : Int) = ((total.toNat * pool : Nat) : Int) := by
    rw [← ht]
    exact castMul total.toNat pool
  have cmS : total * ((staking : Nat) : Int) = ((total.toNat * staking : Nat) : Int) := by
    rw [← ht]
    exact castMul total.toNat staking
  have cmT : total * ((treasury : Nat) : Int) = ((total.toNat * treasury : Nat) : Int) := by
    rw [← ht]
    exact castMul total.toNat treasury
  have mP : Isa.mul64 total ((pool : Nat) : Int) = ((total.toNat * pool : Nat) : Int) := by
    unfold Isa.mul64
    rw [cmP]
    refine w64_id (Int.ofNat_nonneg _) ?_
    have h2c : ((total.toNat * pool : Nat) : Int) < 9223372036854775808 := by omega
    exact h2c
  have mS : Isa.mul64 total ((staking : Nat) : Int) = ((total.toNat * staking : Nat) : Int) := by
    unfold Isa.mul64
    rw [cmS]
    refine w64_id (Int.ofNat_nonneg _) ?_
    have h2c : ((total.toNat * staking : Nat) : Int) < 9223372036854775808 := by omega
    exact h2c
  have mT : Isa.mul64 total ((treasury : Nat) : Int) = ((total.toNat * treasury : Nat) : Int) := by
    unfold Isa.mul64
    rw [cmT]
    refine w64_id (Int.ofNat_nonneg _) ?_
    have h2c : ((total.toNat * treasury : Nat) : Int) < 9223372036854775808 := by omega
    exact h2c
  have v0 : Isa.movzVal 22859 0 = ((22859 : Nat) : Int) := by decide
  have v1 : Isa.movkVal ((22859 : Nat) : Int) 14470 1 = ((948328779 : Nat) : Int) := by decide
  have v2 : Isa.movkVal ((948328779 : Nat) : Int) 50646 2
      = ((217523862001995 : Nat) : Int) := by decide
  have hxM : Isa.movkVal ((217523862001995 : Nat) : Int) 13421 3
      = 3777893186295716171 := by decide
  have hchain : Isa.sat32 (Isa.sat32 (Isa.sat32 (((pool : Nat) : Int)
        + ((staking : Nat) : Int)) + ((treasury : Nat) : Int))
        + ((burn : Nat) : Int)) = ((10000 : Nat) : Int) := by
    unfold Isa.sat32
    split <;> split <;> split <;> omega
  have n1 : Isa.w64 (total - ((total.toNat * treasury / 10000 : Nat) : Int))
      = total - ((total.toNat * treasury / 10000 : Nat) : Int) :=
    w64_id (by omega) (by omega)
  have n2 : Isa.w64 (((total.toNat * pool / 10000 : Nat) : Int) + ((total.toNat * staking / 10000 : Nat) : Int))
      = ((total.toNat * pool / 10000 : Nat) : Int) + ((total.toNat * staking / 10000 : Nat) : Int) :=
    w64_id (by omega) (by omega)
  have n3 := w64_burn_eq total total.toNat
    ((total.toNat * pool / 10000 : Nat)) ((total.toNat * staking / 10000 : Nat))
    ((total.toNat * treasury / 10000 : Nat)) ht
    (by rw [← ht]; exact w64_side_nonneg total.toNat (total.toNat * pool / 10000) (total.toNat * staking / 10000) (total.toNat * treasury / 10000) hsumNat)
    (by rw [← ht]; exact w64_side_lt total.toNat (total.toNat * pool / 10000) (total.toNat * staking / 10000) (total.toNat * treasury / 10000) htD)
  have hnot := hnot1 total h1
  repeat rw [hrun]
  have g0 : getI prog 0 = some (.bLtTotal 30) := by decide
  have g1 : getI prog (0 + 1) = some (.ldpParam 11 9 0) := by decide
  have g2 : getI prog (0 + 1 + 1) = some (.ldpParam 10 13 1) := by decide
  have g3 : getI prog (0 + 1 + 1 + 1) = some (.satAdd 12 11 9) := by decide
  have g4 : getI prog (0 + 1 + 1 + 1 + 1) = some (.satAdd 12 12 10) := by decide
  have g5 : getI prog (0 + 1 + 1 + 1 + 1 + 1) = some (.satAdd 12 12 13) := by decide
  have g6 : getI prog (0 + 1 + 1 + 1 + 1 + 1 + 1) = some (.movW 13 10000) := by decide
  have g7 : getI prog (0 + 1 + 1 + 1 + 1 + 1 + 1 + 1) = some (.bNeSum 30) := by decide
  have g8 : getI prog (0 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1) = some (.mulX 11 1 11) := by decide
  have g9 : getI prog (0 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1) = some (.movzX 12 22859 0) := by decide
  have g10 : getI prog (0 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1) = some (.movkX 12 14470 1) := by decide
  have g11 : getI prog (0 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1) = some (.mulX 9 1 9) := by decide
  have g12 : getI prog (0 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1) = some (.movkX 12 50646 2) := by decide
  have g13 : getI prog (0 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1) = some (.movkX 12 13421 3) := by decide
  have g14 : getI prog (0 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1) = some (.mulX 10 1 10) := by decide
  have g15 : getI prog (0 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1) = some (.smulhX 11 11 12) := by decide
  have g16 : getI prog (0 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1) = some (.smulhX 9 9 12) := by decide
  have g17 : getI prog (0 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1) = some (.smulhX 10 10 12) := by decide
  have g18 : getI prog (0 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1) = some (.asrX 12 11 11) := by decide
  have g19 : getI prog (0 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1) = some (.asrX 13 9 11) := by decide
  have g20 : getI prog (0 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1) = some (.addLsrX 11 12 11 63) := by decide
  have g21 : getI prog (0 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1) = some (.asrX 14 10 11) := by decide
  have g22 : getI prog (0 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1) = some (.addLsrX 9 13 9 63) := by decide
  have g23 : getI prog (0 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1) = some (.addLsrX 10 14 10 63) := by decide
  have g24 : getI prog (0 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1) = some (.stpRet 11 9 0) := by decide
  have g25 : getI prog (0 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1) = some (.addX 11 11 9) := by decide
  have g26 : getI prog (0 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1) = some (.subX 12 1 10) := by decide
  have g27 : getI prog (0 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1) = some (.subX 9 12 11) := by decide
  have g28 : getI prog (0 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1) = some (.stpRet 10 9 1) := by decide
  have g29 : getI prog (0 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1) = some (.ret) := by decide
  simp only [run, step, execI, init, upd, g0, g1, g2, g3, g4, g5, g6, g7, g8, g9,
    g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24,
    g25, g26, g27, g28, g29,
    if_neg hnot,
    if_pos hchain,
    if_pos (by decide : ((true : Bool) = true)),
    if_neg (by decide : ¬ ((false : Bool) = true)),
    if_pos (by trivial : True),
    if_neg (by decide : ¬ ((1 : Nat) = 9)),
    if_neg (by decide : ¬ ((1 : Nat) = 10)),
    if_neg (by decide : ¬ ((1 : Nat) = 11)),
    if_neg (by decide : ¬ ((1 : Nat) = 12)),
    if_neg (by decide : ¬ ((1 : Nat) = 13)),
    if_neg (by decide : ¬ ((1 : Nat) = 14)),
    if_neg (by decide : ¬ ((9 : Nat) = 10)),
    if_neg (by decide : ¬ ((9 : Nat) = 11)),
    if_neg (by decide : ¬ ((9 : Nat) = 12)),
    if_neg (by decide : ¬ ((9 : Nat) = 13)),
    if_neg (by decide : ¬ ((9 : Nat) = 14)),
    if_neg (by decide : ¬ ((10 : Nat) = 9)),
    if_neg (by decide : ¬ ((10 : Nat) = 11)),
    if_neg (by decide : ¬ ((10 : Nat) = 12)),
    if_neg (by decide : ¬ ((10 : Nat) = 13)),
    if_neg (by decide : ¬ ((10 : Nat) = 14)),
    if_neg (by decide : ¬ ((11 : Nat) = 9)),
    if_neg (by decide : ¬ ((11 : Nat) = 10)),
    if_neg (by decide : ¬ ((11 : Nat) = 12)),
    if_neg (by decide : ¬ ((11 : Nat) = 13)),
    if_neg (by decide : ¬ ((11 : Nat) = 14)),
    if_neg (by decide : ¬ ((12 : Nat) = 9)),
    if_neg (by decide : ¬ ((12 : Nat) = 10)),
    if_neg (by decide : ¬ ((12 : Nat) = 11)),
    if_neg (by decide : ¬ ((12 : Nat) = 13)),
    if_neg (by decide : ¬ ((12 : Nat) = 14)),
    if_neg (by decide : ¬ ((13 : Nat) = 9)),
    if_neg (by decide : ¬ ((13 : Nat) = 10)),
    if_neg (by decide : ¬ ((13 : Nat) = 11)),
    if_neg (by decide : ¬ ((13 : Nat) = 12)),
    if_neg (by decide : ¬ ((13 : Nat) = 14)),
    if_neg (by decide : ¬ ((14 : Nat) = 9)),
    if_neg (by decide : ¬ ((14 : Nat) = 10)),
    if_neg (by decide : ¬ ((14 : Nat) = 11)),
    if_neg (by decide : ¬ ((14 : Nat) = 12)),
    if_neg (by decide : ¬ ((14 : Nat) = 13)),
    if_pos (by decide : ((9 : Nat) = 9)),
    if_pos (by decide : ((10 : Nat) = 10)),
    if_pos (by decide : ((11 : Nat) = 11)),
    if_pos (by decide : ((12 : Nat) = 12)),
    if_pos (by decide : ((13 : Nat) = 13)),
    if_pos (by decide : ((14 : Nat) = 14)),
    if_pos (by decide : ((0 : Nat) = 0)),
    if_pos (by decide : ((1 : Nat) = 1)),
    if_pos (by decide : ((2 : Nat) = 2)),
    if_pos (by decide : ((3 : Nat) = 3)),
    if_pos (by decide : ((2 * 0 : Nat) = 0)),    if_neg (by decide : ¬ ((2 * 0 : Nat) = 1)),    if_neg (by decide : ¬ ((2 * 0 : Nat) = 2)),    if_neg (by decide : ¬ ((2 * 0 : Nat) = 3)),    if_pos (by decide : ((2 * 0 + 1 : Nat) = 1)),    if_neg (by decide : ¬ ((2 * 0 + 1 : Nat) = 0)),    if_neg (by decide : ¬ ((2 * 0 + 1 : Nat) = 2)),    if_neg (by decide : ¬ ((2 * 0 + 1 : Nat) = 3)),    if_pos (by decide : ((2 * 1 : Nat) = 2)),    if_neg (by decide : ¬ ((2 * 1 : Nat) = 0)),    if_neg (by decide : ¬ ((2 * 1 : Nat) = 1)),    if_neg (by decide : ¬ ((2 * 1 : Nat) = 3)),    if_pos (by decide : ((2 * 1 + 1 : Nat) = 3)),    if_neg (by decide : ¬ ((2 * 1 + 1 : Nat) = 0)),    if_neg (by decide : ¬ ((2 * 1 + 1 : Nat) = 1)),    if_neg (by decide : ¬ ((2 * 1 + 1 : Nat) = 2)),    if_neg (by decide : ¬ ((0 : Nat) = 1)),
    if_neg (by decide : ¬ ((0 : Nat) = 2)),
    if_neg (by decide : ¬ ((0 : Nat) = 3)),
    if_neg (by decide : ¬ ((1 : Nat) = 0)),
    if_neg (by decide : ¬ ((1 : Nat) = 2)),
    if_neg (by decide : ¬ ((1 : Nat) = 3)),
    if_neg (by decide : ¬ ((2 : Nat) = 0)),
    if_neg (by decide : ¬ ((2 : Nat) = 1)),
    if_neg (by decide : ¬ ((2 : Nat) = 3)),
    if_neg (by decide : ¬ ((3 : Nat) = 0)),
    if_neg (by decide : ¬ ((3 : Nat) = 1)),
    if_neg (by decide : ¬ ((3 : Nat) = 2)),
    if_neg (by decide : ¬ ((1 : Nat) = 9)),
    if_neg (by decide : ¬ ((1 : Nat) = 10)),
    if_neg (by decide : ¬ ((1 : Nat) = 11)),
    if_neg (by decide : ¬ ((1 : Nat) = 12)),
    if_neg (by decide : ¬ ((1 : Nat) = 13)),
    if_neg (by decide : ¬ ((1 : Nat) = 14)),
    if_neg (by decide : ¬ ((9 : Nat) = 10)),
    if_neg (by decide : ¬ ((9 : Nat) = 11)),
    if_neg (by decide : ¬ ((9 : Nat) = 12)),
    if_neg (by decide : ¬ ((9 : Nat) = 13)),
    if_neg (by decide : ¬ ((9 : Nat) = 14)),
    if_neg (by decide : ¬ ((10 : Nat) = 9)),
    if_neg (by decide : ¬ ((10 : Nat) = 11)),
    if_neg (by decide : ¬ ((10 : Nat) = 12)),
    if_neg (by decide : ¬ ((10 : Nat) = 13)),
    if_neg (by decide : ¬ ((10 : Nat) = 14)),
    if_neg (by decide : ¬ ((11 : Nat) = 9)),
    if_neg (by decide : ¬ ((11 : Nat) = 10)),
    if_neg (by decide : ¬ ((11 : Nat) = 12)),
    if_neg (by decide : ¬ ((11 : Nat) = 13)),
    if_neg (by decide : ¬ ((11 : Nat) = 14)),
    if_neg (by decide : ¬ ((12 : Nat) = 9)),
    if_neg (by decide : ¬ ((12 : Nat) = 10)),
    if_neg (by decide : ¬ ((12 : Nat) = 11)),
    if_neg (by decide : ¬ ((12 : Nat) = 13)),
    if_neg (by decide : ¬ ((12 : Nat) = 14)),
    if_neg (by decide : ¬ ((13 : Nat) = 9)),
    if_neg (by decide : ¬ ((13 : Nat) = 10)),
    if_neg (by decide : ¬ ((13 : Nat) = 11)),
    if_neg (by decide : ¬ ((13 : Nat) = 12)),
    if_neg (by decide : ¬ ((13 : Nat) = 14)),
    if_neg (by decide : ¬ ((14 : Nat) = 9)),
    if_neg (by decide : ¬ ((14 : Nat) = 10)),
    if_neg (by decide : ¬ ((14 : Nat) = 11)),
    if_neg (by decide : ¬ ((14 : Nat) = 12)),
    if_neg (by decide : ¬ ((14 : Nat) = 13)),
    if_pos (by decide : ((9 : Nat) = 9)),
    if_pos (by decide : ((10 : Nat) = 10)),
    if_pos (by decide : ((11 : Nat) = 11)),
    if_pos (by decide : ((12 : Nat) = 12)),
    if_pos (by decide : ((13 : Nat) = 13)),
    if_pos (by decide : ((14 : Nat) = 14)),
    if_pos (by decide : ((0 : Nat) = 0)),
    if_pos (by decide : ((1 : Nat) = 1)),
    if_pos (by decide : ((2 : Nat) = 2)),
    if_pos (by decide : ((3 : Nat) = 3)),
    if_pos (by decide : ((2 * 0 : Nat) = 0)),    if_neg (by decide : ¬ ((2 * 0 : Nat) = 1)),    if_neg (by decide : ¬ ((2 * 0 : Nat) = 2)),    if_neg (by decide : ¬ ((2 * 0 : Nat) = 3)),    if_pos (by decide : ((2 * 0 + 1 : Nat) = 1)),    if_neg (by decide : ¬ ((2 * 0 + 1 : Nat) = 0)),    if_neg (by decide : ¬ ((2 * 0 + 1 : Nat) = 2)),    if_neg (by decide : ¬ ((2 * 0 + 1 : Nat) = 3)),    if_pos (by decide : ((2 * 1 : Nat) = 2)),    if_neg (by decide : ¬ ((2 * 1 : Nat) = 0)),    if_neg (by decide : ¬ ((2 * 1 : Nat) = 1)),    if_neg (by decide : ¬ ((2 * 1 : Nat) = 3)),    if_pos (by decide : ((2 * 1 + 1 : Nat) = 3)),    if_neg (by decide : ¬ ((2 * 1 + 1 : Nat) = 0)),    if_neg (by decide : ¬ ((2 * 1 + 1 : Nat) = 1)),    if_neg (by decide : ¬ ((2 * 1 + 1 : Nat) = 2)),
    v0, v1, v2, hxM, mP, mS, mT, Isa.add64, Isa.sub64, qP, qS, qT, bP, bS, bT, n1, n2, n3]
  refine ⟨trivial, trivial, trivial, trivial, ?_⟩
  · intro k hk
    -- the residual ret-chain's if-conditions carry the stpRet index spellings
    -- (`2 * k` / `2 * k + 1`, execI line ~348); the literal spellings ride as
    -- fallback in case numeral folding normalizes the conditions first.
    simp only [if_neg (by omega : k ≠ (2 * 1 + 1 : Nat)), if_neg (by omega : k ≠ (2 * 1 : Nat)),
      if_neg (by omega : k ≠ (2 * 0 + 1 : Nat)), if_neg (by omega : k ≠ (2 * 0 : Nat)),
      if_neg (by omega : k ≠ (3 : Nat)), if_neg (by omega : k ≠ (2 : Nat)),
      if_neg (by omega : k ≠ (1 : Nat)), if_neg (by omega : k ≠ (0 : Nat))]

/- ═══════════════════════════ 9. The spec corollaries ═══════════════════════════

   The binary inherits the upstream source-spec theorems: the four slots
   it writes satisfy the no-inflation partition — the concrete
   "the shipped bytes carry the proof". -/

/-- The four buffer slots sum to exactly the input — the binary's
    `partition_exact`, inherited through the refinement. -/
theorem binary_partition_exact (pool staking treasury burn : Nat) (total : Int)
    (h1 : 1 ≤ total) (hv : pool + staking + treasury + burn = 10000)
    (hdom : total ≤ 922337203685477) :
    (run 30 (init pool staking treasury burn total)).ret 0
      + (run 30 (init pool staking treasury burn total)).ret 1
      + (run 30 (init pool staking treasury burn total)).ret 2
      + (run 30 (init pool staking treasury burn total)).ret 3
      = total := by
  have h := refine_accept pool staking treasury burn total h1 hv hdom
  have ht : ((total.toNat : Nat) : Int) = total := by omega
  have hsumNat : total.toNat * pool / 10000 + total.toNat * staking / 10000
      + total.toNat * treasury / 10000 ≤ total.toNat := by
    have hb1 := Nat.div_mul_le_self (total.toNat * pool) 10000
    have hb2 := Nat.div_mul_le_self (total.toNat * staking) 10000
    have hb3 := Nat.div_mul_le_self (total.toNat * treasury) 10000
    have hvalid : total.toNat * pool + total.toNat * staking + total.toNat * treasury
        + total.toNat * burn = total.toNat * 10000 := by
      rw [← hv, Nat.mul_add, Nat.mul_add, Nat.mul_add]
    omega
  omega

/-- The binary never mints more than the burn input (`minted_le_total`)
    and the sink slot is non-negative (`true_burn_nonneg`) — both follow
    from the accept refinement, matching `Split.lean`'s theorems. -/
theorem binary_minted_le_total (pool staking treasury burn : Nat) (total : Int)
    (h1 : 1 ≤ total) (hv : pool + staking + treasury + burn = 10000)
    (hdom : total ≤ 922337203685477) :
    (run 30 (init pool staking treasury burn total)).ret 0
      + (run 30 (init pool staking treasury burn total)).ret 1
      + (run 30 (init pool staking treasury burn total)).ret 2
      ≤ total
    ∧ 0 ≤ (run 30 (init pool staking treasury burn total)).ret 3 := by
  have h := refine_accept pool staking treasury burn total h1 hv hdom
  have ht : ((total.toNat : Nat) : Int) = total := by omega
  have hsumNat : total.toNat * pool / 10000 + total.toNat * staking / 10000
      + total.toNat * treasury / 10000 ≤ total.toNat := by
    have hb1 := Nat.div_mul_le_self (total.toNat * pool) 10000
    have hb2 := Nat.div_mul_le_self (total.toNat * staking) 10000
    have hb3 := Nat.div_mul_le_self (total.toNat * treasury) 10000
    have hvalid : total.toNat * pool + total.toNat * staking + total.toNat * treasury
        + total.toNat * burn = total.toNat * 10000 := by
      rw [← hv, Nat.mul_add, Nat.mul_add, Nat.mul_add]
    omega
  constructor <;> omega

/-- The full dispatch: what the binary writes, for every input in the
    overflow-free domain, is exactly the spec function's value — zeros on
    the refusal arm, the four shares on the accept arm. -/
theorem refine (pool staking treasury burn : Nat) (total : Int)
    (hdom : total ≤ 922337203685477) :
    (run 30 (init pool staking treasury burn total)).ret 0
        = (if total ≤ 0 ∨ pool + staking + treasury + burn ≠ 10000 then 0
          else (((total.toNat * pool / 10000 : Nat) : Int)))
    ∧ (run 30 (init pool staking treasury burn total)).ret 1
        = (if total ≤ 0 ∨ pool + staking + treasury + burn ≠ 10000 then 0
          else (((total.toNat * staking / 10000 : Nat) : Int)))
    ∧ (run 30 (init pool staking treasury burn total)).ret 2
        = (if total ≤ 0 ∨ pool + staking + treasury + burn ≠ 10000 then 0
          else (((total.toNat * treasury / 10000 : Nat) : Int)))
    ∧ (run 30 (init pool staking treasury burn total)).ret 3
        = (if total ≤ 0 ∨ pool + staking + treasury + burn ≠ 10000 then 0
          else (((total.toNat - (total.toNat * pool / 10000
              + total.toNat * staking / 10000 + total.toNat * treasury / 10000) : Nat) : Int)))
    ∧ ∀ k ≥ 4, (run 30 (init pool staking treasury burn total)).ret k = 0 := by
  by_cases hz : total ≤ 0
  · have h := refine_refusal_nonpos pool staking treasury burn total hz
    have hcond : total ≤ 0 ∨ pool + staking + treasury + burn ≠ 10000 := by omega
    refine ⟨?_, ?_, ?_, ?_, ?_⟩
    · rw [if_pos hcond]; exact h.1
    · rw [if_pos hcond]; exact h.2.1
    · rw [if_pos hcond]; exact h.2.2.1
    · rw [if_pos hcond]; exact h.2.2.2.1
    · exact h.2.2.2.2
  · by_cases hv : pool + staking + treasury + burn = 10000
    · have ha := refine_accept pool staking treasury burn total
        (by omega : 1 ≤ total) hv hdom
      have hcond : ¬ (total ≤ 0 ∨ pool + staking + treasury + burn ≠ 10000) := by omega
      refine ⟨?_, ?_, ?_, ?_, ?_⟩
      · rw [if_neg hcond]; exact ha.1
      · rw [if_neg hcond]; exact ha.2.1
      · rw [if_neg hcond]; exact ha.2.2.1
      · rw [if_neg hcond]; exact ha.2.2.2.1
      · exact ha.2.2.2.2
    · have hi := refine_refusal_invalid pool staking treasury burn total
        (by omega : 1 ≤ total) hv
      have hcond : total ≤ 0 ∨ pool + staking + treasury + burn ≠ 10000 := by omega
      refine ⟨?_, ?_, ?_, ?_, ?_⟩
      · rw [if_pos hcond]; exact hi.1
      · rw [if_pos hcond]; exact hi.2.1
      · rw [if_pos hcond]; exact hi.2.2.1
      · rw [if_pos hcond]; exact hi.2.2.2.1
      · exact hi.2.2.2.2

/- ═══════════════ 10. Axiom footprint (TCB disclosure) ═══════════════
   The refinement rests on Lean's standard axiom triple at most. Any
   `sorryAx` here would mean an unproved step — the record reads these
   lines, never assumes them. -/
#print axioms refine_accept
#print axioms refine_refusal_nonpos
#print axioms refine_refusal_invalid
#print axioms binary_partition_exact
#print axioms binary_minted_le_total
#print axioms refine

end I269
