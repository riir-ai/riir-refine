# Clippy manual_noop_waker: the screen (Research 655)

**Status:** Review only, 29 December 2026 ICT. A help-only lint (`span_land_and_help` — **no machine suggestion exists to replay**) whose guard is a small, fully-resolved conjunction with zero applied-rewrite divergence classes; the rewrite is not a single-span edit by construction (the FINDING is the impl, the FIX is at the construction sites plus a now-orphaned impl/struct deletion that requires a usage census). Zero corpus rules; zero default-eco evidence rows. The honest findings are the HIR-level emptiness semantics (`return;` silent while `;` and comment-only bodies FIRE) and three naive-rewrite corruption/break classes on the silent shapes.

[Plan 653](../.plans/653_manual_noop_waker_screen.md) · claim `bdcfeaab` · [upstream lint source](https://github.com/rust-lang/rust/blob/b940084d7e/src/tools/clippy/clippy_lints/src/manual_noop_waker.rs) — a **standalone top-level module** (`clippy_lints/src/manual_noop_waker.rs`, version **1.96.0**, `complexity` warn-by-default, no adjacent lint in the file, one MSRV gate). On m3, Clippy 0.1.99 at `b940084d7e` (edition 2021), probe `scripts/plan653_noop_waker_probe.py` **PASS 16/16 + 3/3 warn-by-default witnesses**.

## The guard (the deciding arms, source read at `b940084d7e`)

1. **The impl key** — a `ItemKind::Impl` whose `of_trait` resolves (`trait_def_id()`) to the **`Wake` diagnostic item** (`sym::Wake`; the std trait lives in `alloc/src/task.rs`, `#[rustc_diagnostic_item = "Wake"]`, stable 1.51). Real resolution: a custom same-named `trait Wake` stays silent (measured s1), and the full-path spelling `impl std::task::Wake for T` fires identically (measured f6 — the key is the resolved def id, never the path text).
2. **The ALL-methods-empty conjunction** — every `Fn` impl item's body must pass `is_empty_block(body.value)`; the first non-empty body `return`s (silent). Measured semantics of `is_empty_block` at the HIR level:
   - a **lone `;` body FIRES** (the parser consumes the semicolon into no HIR stmt — f5);
   - a **comment-only body FIRES** (comments are invisible to HIR — f4);
   - a **`return;` body is SILENT** (`return;` is an HIR stmt — s5). A naive source/regex emptiness matcher that treats `return;` as a noop body is an FP class.
3. **The trait surface bounds the shape space** — `Wake` is exactly `{ wake (required), wake_by_ref (provided) }` at the pin (std 1.99 `alloc/src/task.rs`; NO `drop` member — a `fn drop(self: Arc<Self>)` inside a `Wake` impl is E0407). So the all-empty conjunction admits exactly **two** impl shapes: `wake`-only (f1) and `wake`+`wake_by_ref` (f2). The guard's generic loop is more general than the trait it guards.
4. **The MSRV gate** — the whole check is behind `msrv.meets(WAKER_NOOP)` (= **1.85.0** per `clippy_utils/src/msrvs.rs` at the pin); a crate declaring `#[clippy::msrv = "1.84.0"]` stays silent (measured s6). A naive rewrite would violate the declared MSRV: `Waker::noop()` is 1.85+.
5. **The emission** — `span_lint_and_help` on the **trait path span** (the primary span text IS the path text: `Wake` for the short spelling, `std::task::Wake` for the full one — measured), help `"use \`std::task::Waker::noop()\` instead"`, **zero suggestion spans** on every fired fixture (the help-only headline).

## The firing shapes (9, all help-only, hand-applied rewrite compile-identical)

| Fixture | Shape | Fires | Applied result |
|---|---|---|---|
| f1_wake_only | empty required `wake`, `Waker::from(Arc::new(T))` | yes | delete impl+struct, `Waker::noop()` — compiles, identical (`ok`) |
| f2_wake_by_ref_override | `wake` + provided `wake_by_ref`, both empty | yes | same rewrite — identical |
| f3_generic_impl | `impl<T: Send+Sync+'static> Wake for Wrapper<T>`, empty `wake` | yes | the generic wrapper resolves through the same diagnostic item; same rewrite — identical |
| f4_comment_body | comment-only body | yes | same rewrite — identical (HIR-level emptiness) |
| f5_semicolon_body | lone `;` body | yes | same rewrite — identical (HIR-level emptiness) |
| f6_full_path_impl | `impl std::task::Wake for T` | yes | same rewrite — identical; span text = the full path |
| f7_struct_used_elsewhere | struct ALSO Debug-printed as `Arc<Counter>` | yes | **census-adjudicated rewrite: keep the struct, delete only the impl, swap the construction** — identical. An automated single-span edit cannot do this (two spans + a usage judgment) — the honest reason upstream shipped help-only |
| f8_multi_impl_adjudication | real-bodied impl A + empty impl B | **once, on B** | per-impl adjudication (each impl is its own `check_item` call); the span lands on B's trait path (line-pinned); A is silent |
| f9_impl_without_use | the impl with NO construction site | yes | the lint is impl-keyed, not construction-keyed — a pure code-smell pass; the fix again needs the usage census |

## The silent trust arms (7, three naive-rewrite classes)

| Fixture | Shape | Upstream | Naive matcher / rewrite |
|---|---|---|---|
| s1_custom_wake_trait | custom same-named `trait Wake` (+ a `ping` default), empty impl | silent (diagnostic item) | name-keyed matcher FIRES; the delete-impl rewrite **BREAKS E0599** on `a.ping()` |
| s2_wake_real_body | `wake` body prints | silent (non-empty first item) | per-item naive FIRES; the rewrite **DIVERGES** (`a woken b` → `a b`) |
| s3_wake_by_ref_real_body | empty `wake` + real `wake_by_ref` body | silent (the provided item is checked too) | per-item naive FIRES; the rewrite **DIVERGES** (`a woken-by-ref b` → `a b`) |
| s4_from_raw_manual | manual `RawWakerVTable` with empty fns, `Waker::from_raw` | silent (the guard never reads the raw path) | a raw-shape naive matcher is an FP class — upstream's silence is principled: the raw path bypasses the `Wake` trait and the vtable bodies need unsafe review (recorded, not rewritten) |
| s5_return_body | `return;` body | silent (`return;` is an HIR stmt) | a `return;`-treats-as-noop naive matcher is an FP class |
| s6_msrv_1_84 | `#[clippy::msrv = "1.84.0"]` crate | silent (WAKER_NOOP = 1.85.0) | an MSRV-blind naive rewrite violates the declared MSRV (`Waker::noop()` is 1.85+) — a class note, not compile-observable |
| s7_waker_noop_direct | `Waker::noop()` used directly | silent | the good code never fires |

## The verdict inputs

- **No machine suggestion exists** — `span_lint_and_help` carries no `MachineApplicable`/`MaybeIncorrect` span on ANY fired fixture (asserted on all 9). The corpus's fixer has nothing to replay.
- **The rewrite is not a single-span edit** — the finding is the impl; the fix is (a) the construction sites (`Waker::from(Arc::new(T))` → `Waker::noop()`), (b) the now-orphaned impl deletion, and (c) the struct deletion ONLY after a usage census (f7 measures the census class where the struct serves a non-waker purpose). Multi-span + judgment = outside every regime the corpus's proposers express.
- **Zero default-eco evidence rows** (Bench 094 histogram + Bench 061 grepped this pass; corpus grep zero at HEAD) — the value axis is thin on top of the eligibility refusal.
- The behavior identity of the rewrite itself is sound on every fired shape measured (pure noops: `Waker::noop()` and `Waker::from(Arc::new(all-empty))` wake identically; the Arc allocation the lint's doc cites is the perf motivation) — but soundness-at-the-site is not automatability.

**Queue outcome: no corpus change (review-only).** The manual-family walk's remaining unscreened default-firing rows: manual_pattern_char_comparison, manual_while_let_some, manual_c_str_literals, manual_dangling_ptr (+ allow-level manual_assert_eq).
