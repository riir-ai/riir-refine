# Clippy manual_while_let_some: the screen (Research 657)

**Status:** Review only, 30 December 2026 ICT. A MachineApplicable multipart
rewrite that is applied-identical on every canonical shape — but the honest
findings are the two classes the corpus's fixer cannot carry safely: the
**Local arm deletes the local statement** (the statement-removal class) and
the **Anonymous arm's bare-stmt-only reach** (a pop nested one level deeper —
inside a call that is itself the arg of the statement's method call, or
inside macro args — is silently unlinted). Plus one measured
silent-rewrite **infinite-loop class** on the different-vec shape.

[Plan 655](../.plans/655_manual_while_let_some.md) · claim `fb4389e9` ·
[upstream lint source](https://github.com/rust-lang/rust/blob/b940084d7e/src/tools/clippy/clippy_lints/src/loops/manual_while_let_some.rs) —
a `loops` topical submodule (`loops/manual_while_let_some.rs`, version
**1.71.0**, `style` warn-by-default, no MSRV/conf wiring, wired via the
`Loops` pass's `manual_while_let_some::check(cx, condition, body, span)`
under `higher::While::hir`), read at the pin.

**Verdict: review-only.** The canonical rewrites are applied-identical
(6/6 firing fixtures, stdout byte-identical after a mechanical UTF-8
byte-offset splice of the multipart edit) — but the Local arm's emission
**deletes the local statement**, the Anonymous arm reaches only the bare
statement's own args (the FP-of-absence class), and the different-vec
silent shape's naive rewrite infinite-loops. Zero default-eco evidence
rows. No corpus change.

## The guard (source read at `b940084d7e`)

`MANUAL_WHILE_LET_SOME`, `#[clippy::version = "1.71.0"]`, **`style`**
group. The pass is driven from `loops/mod.rs`'s `check_expr`:

1. **The whole-loop from_expansion gate** — `mod.rs` returns early on
   `expr.span.from_expansion()` BEFORE the `higher::While` arm: a
   macro-wrapped `while` is silent (measured s4 — the macro's own
   expansion spans the loop).
2. **The condition key** — `ExprKind::Unary(UnOp::Not, cond)` where
   `cond` is a `MethodCall` resolving (type-dependent def id) to the
   **`vec_is_empty` diagnostic item**. A custom same-named `is_empty` is
   silent (def-id resolution, not name); `Option::is_none` is not
   `vec_is_empty` (measured s6).
3. **The body's FIRST statement decides the arm**:
   - **Local** (`let <pat> = v.pop().unwrap()` / `.expect(<one arg>)`):
     the local's PATTERN is reused verbatim as the while-let pattern and
     **the whole local statement is deleted** in the multipart emission
     (loop span → `while let Some(pat) = v.pop()`, pop span → `""`).
   - **Anonymous** (a Semi/Expr statement whose MethodCall args or Call
     args contain `v.pop().unwrap()`): the FIRST offending arg is
     replaced by the placeholder `element` (find_map — one arg only), the
     loop span gets the `while let Some(element) = v.pop()` rewrite.
4. **The same-`Vec` proof** — `SpanlessEq(pop_recv, is_empty_recv)`; the
   scope is the HIR local (a same-named shadowed inner vec FIRES
   legitimately — measured s7 as a fire arm, the applied rewrite names
   the same inner vec and is identical).
5. **The pop key** — `vec_pop` diagnostic item through
   `option_unwrap`/`option_expect`. `VecDeque::pop_front`/`pop_back` are
   NOT `vec_pop` → silent (measured s2/s3).

## The measured findings

| Class | Shape | Measured |
|---|---|---|
| Applied-identical | local arm, anonymous arm, expect arm, field receiver, wildcard pat, shadowed inner vec | 6/6 fired MachineApplicable multipart, stdout byte-identical |
| **Second-pop arg** | bare `sink(v.pop().unwrap(), v.pop().unwrap())` stmt | fires, only the FIRST arg → `element`; applied profile **identical** (even count `[1,2,3,4]` → same log; odd count `[1,2,3]` → same panic rc=101) — while-let's cond-pop ≡ is_empty+pop exactly when the body's first consumption is that pop |
| **FP-of-absence** | pop nested one level deeper (`log.push(sink(v.pop().unwrap()))`) or inside macro args (`assert!(v.pop().unwrap() < 9)`, `println!("{}", v.pop().unwrap())`) | SILENT — `check_call_arguments` inspects only the bare statement's own direct args; a naive whole-function rewrite of these shapes would still be correct but unlinted (an FP-of-absence, not a divergence) |
| **Infinite-loop rewrite** | `while !a.is_empty() { let x = b.pop().unwrap(); }` (different vecs) | silent (SpanlessEq refuses); the shape-only naive rewrite drains `b` in the condition while `a` is never touched → the loop runs to `b` empty and then **hangs** (terminated variant measured: 8 iterations, `a` untouched `[1] []`) |
| **E0599 rewrite** | `VecDeque` + `pop_front` | silent; the naive rewrite emits `.pop()` which does not exist on `VecDeque` → compile break |
| Trust silences | macro-wrapped while, non-first-stmt pop, `Option`/`is_none` cond | all silent, naive rewrites irrelevant |

## The honest reason review-only

The upstream emission is MachineApplicable and applied-identical on the
shapes it fires — but a corpus fixer replaying it carries two axes the
screen refuses:

1. **The statement-deletion class** (the Local arm removes the `let`
   line): the same family the walk's earlier screens measured as
   destructor/timing-sensitive (Research 633's clock-read counterexample
   is the precedent — a deleted statement is a program-shape change, not
   a token swap).
2. **The bare-stmt reach**: the fixer's span is the lint's span (the pop
   stmt), but the LINT'S REACH is the bare statement's own args — a
   consumer matching on "any pop().unwrap() inside a while !is_empty()"
   would rewrite shapes upstream deliberately never fires (the nested
   arg class), where the same-stmt two-pop shape shows the mechanical
   splice is only safe because the SECOND raw pop re-derives the
   identical profile (measured) — a property specific to
   `pop`'s LIFO contract, not a general law.

Zero default-eco evidence rows (Bench 094 histogram + Bench 061 grepped —
no `manual_while_let_some` rows). **Queue outcome: no corpus change
(review-only).** The manual-family walk's remaining unscreened
default-firing rows: `manual_c_str_literals`, `manual_dangling_ptr`
(+ allow-level `manual_assert_eq`).

Probe: `scripts/plan655_while_let_some_probe.py` — PASS 16/16 + 2/2
warn-by-default witnesses at the pinned 1.99.0 driver (`clippy 0.1.99
b940084d7e`), edition 2021, mechanical byte-offset splice + compile/run
exact-output compare (timeout-guarded 20 s).
