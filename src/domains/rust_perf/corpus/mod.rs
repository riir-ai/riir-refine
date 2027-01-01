//! Seed corpus — rust performance rules distilled from the `rust-optimize`
//! skill checklist.
//!
//! Each entry is a `(rule_id, name, category, buggy_code, fixed_code, context_notes)`
//! tuple representing a real perf pattern from the skill. The corpus is
//! BLAKE3-committed via [`Corpus::new`](`crate::corpus::Corpus::new`). The
//! `context_notes` field is `Option<String>` — `Some(...)` for rules the bench
//! validator found ParetoDominated/Mixed/Tie in the default config (Bench 013 /
//! 038) or that are NotBenchable-with-a-metric-mismatch (Issue 014), `None` for
//!      unconditional wins + honestly `NotBenchable` rules.
//!
//! 818 entries across 16 categories as of Batch 622 (Plan 614 / Research
//! 618, `entries_228`): the HKV (`HorizonKV`) transcription — ONE rule,
//! `cross-tier-membership-cut-one-owner-per-position` (caching,
//! correctness-bearing, suggestion-tier `bench_spec None`), the T1
//! failing-then-passing gate fixture GO'd it; the face roster lands
//! count-neutral on their owners (`entries_37`, sec `entries_03`, `gpu_158`,
//! `gpu_121`, the ane capability-probe rule, `gpu_34`, `gpu_159`, `entries_129`,
//! `entries_101`); R3/R4/F7 DROPPED drop-lean (recorded in the plan).
//! Prior 817 entries across 16 categories as of Batch 646 (Plan 652,
//! `entries_227`): the mr-boxington admission-calibration rule.
//! Prior 816 entries across 16 categories as of Batch 645 (Plan 645 / Research 648,
//! `entries_226`): the Neuron.ttf transcription — `swar-guard-digit-lane-
//! packed-signed-dot` (arithmetic, the batch lead) + `lookup-row-
//! reachability-proof-before-omission` (complexity), both suggestion-tier
//! `bench_spec None`, + 2 count-neutral faces (`entries_gpu_01` CPU-scalar
//! subset-sum instance + `entries_208` tabulation-side twin). The source is
//! UNLICENSED @ `9c625390` — decision-content transcription only.
//! Prior 805 entries across 16 categories as of Batch 631 (Plan 635 T6 pool clause /
//! Research 639 wave-2, `entries_222`): the staged pair — the gait spring's
//! phase-budgeted substeps (`foreplay-fauna`) + the AVBD residual-shrink-
//! gated penalty escalation (`foreplay-physics`), both NotBenchable-by-
//! domain. Prior 803 entries across 16 categories as of Batch 630 (Plan 635
//! T6 pool clause /
//! Research 639 wave-2, `entries_221`): the foreplay-net io/netcode family
//! seed - the baseline-delta codec, the bitset set-delta interest, the
//! quantized change gate, all NotBenchable-by-domain. Prior 800 entries as
//! of Batch 629 (Plan 635 T6 pool clause /
//! Research 639 wave-2, `entries_220`): the genny physics/solver family —
//! `reverse-pass-symmetric-relaxation` \[complexity\] +
//! `drift-band-pair-cache-refit-hysteresis` \[caching\] +
//! `triangle-inequality-broadphase-early-out` \[complexity\] +
//! `dvec3-interior-f32-boundary-projection` \[arithmetic\], all
//! NotBenchable-by-domain, + 1 count-neutral face on `entries_18`
//! (the subwave ordering instance). Prior 796 entries across 16 categories
//! as of Batch 628 (Plan 635 T4, Research 639, `entries_219`) — the header
//! chain went stale at Batch 617 (781); the batches between landed their
//! counts in the pins manifest + the test literals.
//! Prior 777 entries across 15 categories as of Batch 616 (Plan 605, Research
//! 610, `entries_213`): three worker-pool rules and the baked-handler
//! dispatch rule. Prior 773 entries as of Batch 615 (Plan 590, Research
//! 596, `entries_212`): `pair-swap-hot-prefix-permutation` \[layout\].
//! Prior 772 entries across 15 categories as of Batch 614 (Plan 587, Research
//! 593, `entries_211`): the accumulator-chain count law and the
//! measured-ceiling rule, plus a count-neutral face on `simd-chunk`.
//! Prior 770 entries as of Batch 612 (Plan 577, Research
//! 584, `entries_209`). The ugoa/monet batch — the web-serving family
//! seed: EIGHT rules, the wrap-of-boxed-trait-elided-by-option-downcast
//! GOAT lead [allocation — the Some/Option-downcast wrap ladder reuses
//! an already-boxed representation at zero allocations] beside the
//! io_uring-coop-taskrun-worker-completions-batched-to-enter and
//! managed-buffer-pool-empty-falls-back-to-private-buffer laws (the T1b
//! outcome-(a) rule) and the event-loop-race-polls-stop-before-work-
//! before-accept ordering, the drain-ladder-broadcast-graceful-then-
//! deadline-forced ladder, the double-signal-escalates-graceful-to-
//! forced rungs, the edge-triggered-failed-listener-retries-at-zero-
//! timeout latch, and the connection-local-executor-for-non-send-tasks
//! executor (source: ugoa/monet @ 0e2dd7d4, MIT) plus 5 count-neutral
//! faces on their owners same commit (`entries_152` zero-fill instance,
//! `entries_119` pin-gate face, `entries_133` B465 payload-recovery
//! rider, `entries_06` B153 accept-site-only scoping; sec-side faces on
//! `entries_01` B337+B329 and `entries_02` B374 ride the sec corpus).
//! Prior 759 entries across 15 categories as of Batch 611 (Plan 604,
//! Research 609, `entries_208`). The microgpt-blood batch: ONE rule —
//! `exit-weighted-early-exit-stays-branchful` [dispatch, the batch lead —
//! an inverse-CDF cumulative-sample pick whose exits are early on average
//! stays branchful: the branchless full-scan+select twin pays all N twice
//! while the branch walks only the expected prefix, and the running sum's
//! sequential chain means de-branching buys NO SIMD win; the source's own
//! 495-vs-434 cycles/token anchor is provenance, the deciding cell is the
//! both-quartiles A/B; the branchless-enables-SIMD owners
//! (branchless-conditional / sortedness-check-branchless-accumulate /
//! filter-count-to-any) cited, opposite direction] + 5 count-neutral faces
//! on their owners same commit (kernel `gpu_02` R1 second instance,
//! `gpu_195` F3 CPU-scalar twin; `rust_perf` `entries_03` R2 attention-score
//! member, `entries_01` F2 prefix-table member, `entries_142` F1 direct-exp
//! member). Prior 758 entries across 15 categories as of Batch 610 (Plan
//! 594, Research
//! 600, `entries_207`). The softspace-local-ai batch: TWO rules —
//! `involutory-xor-overlay-undo` [allocation, the unmount-XOR involutory
//! undo law — composable overlays at O(base+Σδ) vs N×base snapshots,
//! the delta≈base memcpy anti-regime disclosed] +
//! `iouring-registered-fixed-buffers-unprivileged` [io, the ≤`RLIMIT_MEMLOCK`
//! fixed-slab sizing law with the plain-READ fallback; NotBenchable-by-
//! platform Linux, the B446 annotation class]. Prior 756 entries across
//! 15 categories as of Batch 609 (Plan 602, Research
//! 607, `entries_206`). The anemll v0.2.5 delta: TWO measurement-honesty
//! rules — `benchmark-no-cache-mutation-fails-closed` [the harness-hygiene
//! axis: explicit opt-in guard, every mutation site refuses typed, the
//! harness refuses a guard-less binary and verifies the marker by
//! observable output] + `persistent-residency-default-gates-on-system-ram`
//! [the boot-default axis: a large persistent residency set arms from
//! total-system-RAM headroom, never a chip-class list alone — the cliff
//! fires on the first chip that passes the class check with less RAM]
//! plus 6 count-neutral faces on their OWNERS (kernel: `gpu_18` mode-gated
//! barriers + `gpu_222` cycle-gate extension + `gpu_184` chain pricing +
//! `gpu_185` conv-fuse + `gpu_222` scratch WAR + `gpu_63` drain twin;
//! `rust_perf`: `entries_95` delta suppression). Prior 754 entries across
//! 15 categories as of Batch 607 (Plan 603, issue 306, `entries_205`).
//! The infire
//! suggestions cover the penalty-history
//! per-row clone and the PP1 pre-retirement hook. Batch 565 (Plan 588,
//! Research 594, `entries_198`): the `NeuralSplice` rules —
//! `staged-batch-send-capacity-adapts-to-socket-split` [io, suggestion-tier
//! decision content: one send call per staged batch, a split send halves the
//! batch's byte capacity toward the 64 KiB floor, a clean send doubles back,
//! the stall flush releases the partial batch — joshuaswarren/neuralsplice @
//! `149dc4d12` Apache-2.0] + `asymmetric-cost-ema-one-sided-interference-evidence`
//! [measurement-honesty, the cleanest new atom: interference only ever adds
//! wall time, so a faster round is stronger evidence than a slower one —
//! DOWN 0.5 / UP 0.2] + TWO count-neutral faces on their owners (the
//! two-probe catch-up law on `entries_145`'s reprobe-backoff rule; the
//! exact-rational bandit + WHT detection face on `regime-epoch`, same
//! file) + the advisory-liveness face on `entries_53`'s seqlock rule + the
//! pool-seeded-priors face on `gpu_161`'s measured-round-cost rule. Prior
//! 730 entries across 15 categories as of Batch 564 (Plan 578, Research
//! 581, `entries_196`). The new suggestions cover rank-based pair grids
//! and post-prefix length buckets. Prior Batch 562 (Plan 575, Research
//! 581, `entries_195`). Four tokenizers patterns cover blockwise class
//! masks, exact whole-word folds, rank-safe BPE sweeps and scratch reuse.
//! Prior Batch 561 (Plan 576, Research
//! 583: the 12-17 delta sweep remainder `rust_perf` half, `entries_194`
//! ×1 + six count-neutral faces on their owners). R
//! `phase-keyed-inclusive-interval-scratch-plan` [allocation, suggestion-only
//! NotBenchable-by-domain: transients planned by INCLUSIVE execution-phase
//! intervals, a deterministic first-fit pack over lifetime-intersection
//! checks (peak, never the sum), an independent validator re-checking
//! alignment/extent/live-alias before launch — ashhart/tensorfold @
//! `f224f547` Apache-2.0]; prior Batch 560 (Plan 574, Research 579: the
//! weird-silicon `04-lazarus-crc` distill `rust_perf` half,
//! `entries_193` ×1 + one count-neutral face on `entries_147` (B483).
//! R `composable-target-search-meets-in-middle-hash-join`
//! [complexity, BENCHABLE-shaped decision content: product-space
//! enumeration under a cancellable composable target statistic →
//! meet-in-the-middle hash join over per-axis deltas, 2·|P|^(k/2) vs
//! |P|^k, every cheap-checksum hit a candidate confirmed by the
//! expensive check — alesha-pro/weird-silicon @ `063d4e43` MIT;
//! the pre-registered Plan 574 outcome gate PASSED at the counted cell:
//! 4,194,304 enum byte-passes vs 128 MITM = 32,768× (bar 20×),
//! bit-identical solution sets, the forced CRC-collision arm
//! `sha_checks == 2`; raw-space delta algebra probe-verified this lane
//! — the delta-shift GF(2) basis face folded into `entries_147`'s
//! `context_notes`]. Fixtures `b560_perf_fixtures.rs` 5/5 standalone
//! debug AND -O.) Prior 722 entries across 15 categories as of Batch 559 (Plan 573, Research
//! 582: the 12-17 sweep's remaining `rust_perf` rows, `entries_192` ×2.
//! R1 `two-level-segregated-fit-suballocator-bounded-empty-cache`
//! [allocation: O(1) good-fit two-level free lists, split + coalesce,
//! whole empty backing buffers cached under a byte cap, zero-size
//! blocks never enter the lists — uzu `ce09ce37` + llama.cpp
//! `f48d38cc`]. R2 `mapped-table-residency-byte-cap-refuse-on-failed-release`
//! [io: fault-around-wide granules accounted before the read, DONTNEED
//! release past the cap, a refused release refuses the row — tensorfold
//! `ecb85050`]. Fixtures `b559_perf_fixtures.rs` 7/7 standalone debug
//! AND -O.) Prior 720 entries across 15 categories as of Batch 558 (Plan 572, Research
//! 578: the coldwave engine transcription `rust_perf` half,
//! `entries_191` ×2. R1 `replay-checksum-canonicalizes-nan-bits`
//! [measurement-honesty: a cross-platform replay/checksum comparison
//! hashes float BITS after mapping every NaN payload to ONE canonical
//! value, the writeback bit-compare second site spelled in-rule].
//! R2 `both-quartiles-agree-paired-verdict` [measurement-honesty: a
//! paired A/B verdict lands only when BOTH quartiles of the per-step
//! ratios agree in sign, the median-only call a straddling tail
//! flips].) PIN-DRIFT ABSORPTION, disclosed: the manifest rode 717
//! through B557's landing while the corpus carried its
//! `entries_190` rule (benchable, `bench_spec: Some`; the manifest's
//! benchable half was one behind too, 179 vs the measured 180). This
//! batch's `--write` absorbs that one beside its own two (720 = 717,
//! B557's landed-but-unmanifested one, this batch's two; the B310-era
//! pin-drift class). Prior 717 entries as of Batch 554 (Plan-free: the
//! 12-17 delta sweep's `rust_perf` pool head, Research 557:
//! `entries_189` ×3 — R1 `thread-local-config-caches-self-invalidate-by-generation`
//! [caching: a config cache that copies per thread reaches other
//! threads' copies by MONOTONE GENERATION, never by sweep — the write
//! stamps the epoch ordered with its own lock, every per-thread copy
//! carries the generation it synced at, each thread self-invalidates at
//! its OWN next read; mlx `61e4d2d5` #5143, MIT] + R2
//! `stratified-rate-denominators-by-reach-cohort` [measurement-honesty:
//! a per-position/depth rate divides by the per-stratum cohort that
//! REACHED that stratum, never the global population; the denominator
//! ships beside the numerator as its own labeled counter; an unreached
//! stratum is NaN/absent, never zero; vllm `150ddcc` #67610,
//! Apache-2.0] + R3 `refresh-snapshots-under-lock-slow-work-per-instance-locked`
//! [concurrency: a periodic refresh holds the coarse lock ONLY to
//! snapshot the work set — the slow per-item work runs after unlock
//! under per-instance locks with ownership that survives the unlock and
//! the coarse-before-instance order documented; mlx `b8f99ef9` #5138,
//! MIT] — ALL suggestion-only NotBenchable-by-domain decision content;
//! T0 reader sheets `/tmp/b554-sheet-{mlx,vllm}.md` at pins `807cf1d88`
//! (tip +2, zero file overlap) / `20c2094c5` (tip +69, zero overlap);
//! sweep-stage cite errors corrected (the config-shadow owner `entries_127`
//! not 157; the sort-access owner `entries_115` not 166); fixtures
//! `b554_perf_fixtures.rs` 20/20 standalone debug AND -O — the gate
//! caught 4 authoring defects en route (the reach census's total is
//! TOKENS not attempts, the mean-length arithmetic 2.0 not 2.25, a
//! race-tight tamper bound, a reference-drop no-op in the ownership
//! arm), all repaired pre-entry) + 4 count-neutral faces (F2 the vllm
//! `6b5f943` unconditional handoff sort → `entries_115`; F3 the vllm
//! `bb79da0` split-factor workspace → `entries_155`; F4 the vllm
//! `c4cfd87` host-CPU i32 weight-offset wrap → `gpu_149`; F5 the vllm
//! `150ddcc` seeded-bench-inputs rider → `entries_98`). Prior 714
//! as of Batch 537 batch 2 (Plan 537 /
//! Research 537 — the TPDE-blog cluster pool's Linux-gated remainder:
//! `entries_188` ×2 — W2 `pool-width-caps-at-kernel-contention-ceiling`
//! [concurrency: a pool whose work serializes on a shared kernel-side
//! lock caps its width at min(cores, ceiling) keyed on the CONTENTION
//! SURFACE, the cap an override-able default; NotBenchable-by-platform,
//! the verdict's amendment-5 Linux gate] + W3
//! `thermal-throttle-counter-delta-witness` [measurement-honesty: the
//! measured window is bracketed by the kernel's monotone
//! thermal-throttle counters, ANY increase discards the run, an
//! unreadable counter is a typed ABSENT witness, warmup outside the
//! bracket; NotBenchable-by-platform]; both re-read at the wild pin
//! `0d47817b995e`, tip == pin zero drift; zero corpus owners at claim
//! HEAD `c49b80a3a`; fixtures `b537_perf_fixtures.rs` extended `f537_w2` +
//! `f537_w3`, executed standalone debug AND -O) — batch 1 landed `entries_187`
//! ×8, 4 concurrency + 4
//! measurement-honesty, ALL suggestion-only NotBenchable-by-domain; the five
//! pre-registered falsifiers ran as fixture arms and PASSED — (i) the
//! flamegraph/timeline inversion kept R-blog-1 a rule, (vii) the elastic-pool
//! bursty cell put the elastic lead on the `entries_72` face; R2 + R3 rode as
//! count-neutral faces (the #166961 pool instance + the #166685 projection
//! pole), the tpde/abi-cafe cluster 6 more (C1 epoch `entries_145`, C2
//! `entries_44`, C4 `entries_101`, C6 `gpu_164`, abi-cafe Memoized `entries_83`, the
//! wild ladder `entries_101` torn-tail); W2/W3 (Linux-gated) DEFERRED to
//! batch 2, now landed as `entries_188`; fixtures `b537_perf_fixtures.rs` 47/47 standalone debug AND -O — the
//! gate caught 2 authoring defects en route (the elastic retirement's
//! horizon-gap default + the dedup workload's class occupancy), both repaired
//! pre-entry) — folding Batch 552's missed head update (552 landed
//! `entries_186` ×1 io, 703→704; this head still read 551 at 702). Prior 702
//! as of Batch 551 (Plan 543).
//! Batch 549 had 698 entries (Plan 544).
//! Previously 695 in Batch 548 (+1 caching rule in
//! `entries_181`, Plan 542 T5). Short misses bypass replacement and reusable
//! media must fit both spare slots and bytes. Prior 694 as of `Batch 547` (+1: the oxil T2 residue
//! R-B row — `entries_180`, Plan 542 T3: `side-output-capture-gated-on-consumer-retention-window`
//! [dispatch, B− — an expensive side-output capture chain is gated by the bounded
//! consumer's retention window (`total - capacity`, computed once; the predicate
//! checked per chunk against the chunk's global end); `usize::MAX` default =
//! "no bounded consumer ⇒ never capture"; uncaptured chunks advance the consumer's
//! position without appending (the `entries_179` skip-span law rides the skip arm);
//! kin `gpu_04` lm-head-loss-positions-only compose — consumer-CAPACITY bound vs
//! consumer-SET predicate]. Suggestion-only NotBenchable-by-domain; fixtures
//! `b547_perf` 4/4 standalone debug AND -O) prior 693 as of `Batch 546` (+2: the
//! oxil T2 residue R-A + R-C rows — `entries_179`, Plan 542 T2) prior
//!
//! 665 entries across 15 categories as of `Batch 519` (+3: the 12-14
//! delta-sweep staged pool `rust_perf` half — `entries_167`, Plan 495:
//! `resource-uncharges-before-the-success-reply` [io, B+ — the accounting
//! release settles BEFORE the caller-visible success reply; tensorfold
//! acd0b6eb, Apache-2.0] + `position-independent-single-row-projection-memo`
//! [caching, B — the full-id memo with the bit-stability admission
//! (refused under a mid-run kernel-override mechanism); tensorfold
//! 8b234359, Apache-2.0] + `visibility-gated-skip-preserves-its-change-flags`
//! [complexity, B — a visibility-gated skip consumes the change flags
//! BEFORE the filter, the lost-tick permanent staleness; bevy dd2c413
//! #26969, MIT OR Apache-2.0]) (+6: the 12-13d
//! delta-sweep staged pool `rust_perf` half — `entries_166`, Plan 494:
//! `unpriced-cost-bearing-feature-refuses-serve` [measurement-honesty, B−
//! — a served engine refuses at STARTUP when a cost-bearing feature has no
//! cost table — the check once in `start()` before the lane thread and
//! before cache/trace/worker side effects, the refusal RECORDED, the
//! fallback refused because it is the WORST posture (untimed + widest
//! grant); tensorfold 2fde1b95+dacd4762+dc660152 PR #7135 — the staged
//! text's #7911 corrected at T0] + `diagnostic-reads-o1-counters-not-walks`
//! [measurement-honesty, B− — a per-sample gauge reads O(counter), never
//! O(population): `archetypes.entity_count()` sums, exposed `len()`, slab
//! counters, the drift-guard pins the counter against the walk; bevy
//! 930a9b3 #26890] + `state-lifetime-pool-partition` [allocation, B− —
//! state with a different free-lifetime allocates under its OWN context
//! (`weights_ctx` vs `runtime_ctx`), the sleep-mode pool free takes only the
//! weights lifetime, the nullcontext fallback keeps callers identical;
//! vllm ebf0f0c #73765] + `deferred-path-lock-custody-scoped-to-call`
//! [concurrency, B− — a deferred entry outside the owning region holds
//! the lock only for its own call (`nullcontext if in_step else lock`),
//! the non-reentrant-lock fixture proves both paths leave it unlocked;
//! vllm 807e9d0 #73862] + `instrument-disarm-under-platform-failure-mode`
//! [measurement-honesty, B− RE-ROUTED from the staged sec pool — a
//! platform-failing timing instrument is DISARMED there (typed None,
//! never run-anyway): `enable_timing` = `not confidential`; vllm `bb17cb2`
//! #71308] + `cheap-metric-ungated-from-profile-flag` [measurement-
//! honesty, B− RE-ROUTED — a metric producible cheaply at runtime rides
//! every reply, the TRACE stays gated; tensorfold 41291591 #2089]; the
//! re-route disclosure rides `entries_166`'s file header — measurement-
//! honesty has no trust boundary, the corpus's measurement-honesty lane
//! lives in `rust_perf`; all six suggestion-only `NotBenchable`; fixtures
//! `b518_perf` 24/24 standalone debug AND -O) (+4: the mlx-serve v26.12.3 (+4: the mlx-serve v26.12.3 staged residue `rust_perf` half — `entries_165`, the plan-491 T5a routing consumed [R6 → the ane corpus same batch, R15 → the salvage face on `entries_163` oom-beside-others, R18 already dropped-to-note at B515]: `host-waits-reads-before-gpu-encode` [concurrency, B — the ordering/liveness law: before a device queue encodes work consuming file-backed bytes the host synchronizes every stream with a pending read (a command buffer that waits on a file read outlasts the GPU watchdog on a slow disk and the process loses the GPU permanently); the reading set collects at Load issue, synchronizes + DRAINS before the first GPU encode, tracks the Load PRIMITIVE not the stream kind; COMPOSE-NEVER-MERGE `kernel_opt::io-gpu-preemption-dispatch-budget` B398 `entries_gpu_161` (the splitting axis vs THIS the ordering axis)] + `single-flight-decode-spin-holds-memory-clock` [thermal, B — platform-locked macOS M5-Ultra: one ≥20 ms single-request step with every core asleep lets macOS downclock MEMORY (22→51 tok/s, RAM 11→32 W measured — provenance never a bar); ONE performance core spins for exactly that request (`QoS USER_INTERACTIVE` — an E-core spin does not hold the memory clock), OFF at ≥2 rows (self-sustaining), step-time hysteresis (on at ≥20 ms, stays until <10 ms), per-silicon membership gate + env override; numerics `.same` — changes WHEN never WHAT; kin `entries_74` spin-keep-awake-checked-capability-degrade-loud (the GPU-artifact + checked-capability axis — compose both directions) + `entries_149` power-source budgets + `entries_106` power-throttling measurement axis cited] + `number-coercion-preserves-source-digits` [io, B — the fidelity law: tool-argument coercion parses numbers as SOURCE TEXT (`parse_numbers = false`), a re-serialized value keeps the model's exact spelling (`0.30` stays `0.30`); the f64 round-trip normalizes spellings AND drifts 2^53+ ids one ulp — both classes removed by keeping the lexeme; the typed consumer parses at the arithmetic site; adjacent `entries_164` config-json-nonfinite-quote-chokepoint (sanitization vs fidelity, compose) + `entries_07` rawvalue-passthrough (the WRITE-side splice twin, cited)] + `peer-retry-boundary-identity-scoped-supersede` [concurrency, B− — transfer-artifact identity is the FULL (session, seq, boundary) tuple: retry recovery reuses only the MISSING member (tail extends the boundary by the tip's token count, one past at most), a cancelled request's late tail (`boundary_seq` ≠ tip seq refuses BEFORE admission, zero sentinels refuse; kin `entries_93` prefix-commit-priced-worthiness (commit-worthiness vs recovery-identity, compose) + `entries_130` store-supersedes (probe-resolution vs identity-match, distinct) + `entries_128` fence-superset (compose) + `entries_129` write-custody (polarity, cited)]; source ddalcu/mlx-serve @ `00687aaa2703aab2ca285a3a7a0182584ada8dbb` tag v26.12.3 MIT, fresh T0 re-clone HEAD == pin EXACT, per-row re-verification 6/6 VERIFIED / 0 DRIFTED / 0 GONE (the B515 T0's 3-drift set re-confirmed: R15 cites clamp32 :216-218 only); fixtures `b517_perf` 23/23 standalone debug AND -O (the gate caught 3 authoring defects: the R23 foreign-session arm mis-modeled, the R13 raw-threshold churn model, the fixture lifetimes); the ane half (R6 quant-reads-copied-from-reference-engine) + the R15 face ride the same batch — Plan 493 / Research 515 landing addendum]) (+8: the mlx-serve v26.12.3 T9 staged pool `rust_perf` half — `entries_164` (163 taken by the landed Batch 514 subrosa slice-2): `load-waits-out-unload-in-flight` [concurrency, B+ — the liveness law: an admission plan that fails ONLY for a model on its way out waits for that unload to land and plans again with live bytes read AFRESH, the exception CARVED INSIDE the wait predicate (an unload still draining a READER is never waited — that reader may be the caller's own request), refusal only when no released unload explains the failure; compose `entries_99` readiness-wait-liveness-first both directions] + `split-resume-compared-to-cold-cut-at-row` [measurement-honesty, B+ — a resumed/split path adjudicates against a cold run CUT AT THE SAME ROW, never the unsplit run (kernel selection changes at the split); COMPOSE-EXPECTED in-rule with `entries_95` lane-split-self-consistency (oracle-choice vs stride-straddle axes, both directions)] + `policy-clock-frozen-in-tests-generator-clock-in-prod` [measurement-honesty, B+ — a policy that learns from round times reads the GENERATOR's clock in prod and decodes on a FROZEN clock in tape tests (every reading one instant; `Scaled(rate)` models a slower machine); compose `entries_94` measured-round-cost-spec-controller (chooser's clock-freeness vs the tape's frozen clock)] + `dense-head-requantized-to-trunk-layout` [layout, B+ — a quantized trunk's sub-models inherit PER-TENSOR quantization at load (an unquantized dense head requantized in place to the trunk layout; the per-tensor resolve keyed by the scales array with the INPUT WIDTH pinning an override's geometry, never the pack default; the GGUF sentinel carve); compose-cite `kernel_opt::constant-materializes-in-activation-dtype` + quant-block-keyed-index-space] + `config-json-nonfinite-quote-chokepoint` [io, B+ — EVERY config reader sanitizes bare non-finite floats through ONE string-aware, word-boundary-gated chokepoint with a zero-alloc fast path (Python json.dump writes bare `Infinity`/`NaN`; the four spellings quoted)] + `held-slot-returns-to-pending-batch-continues` [concurrency, B — the scheduler law: head-of-line removal + bounded starvation in ONE predicate (a memory-held slot requeues ALONE and the rest are still tried, the 10 s drain latch takes the rest back WITH it); the requeue is JUMP-AHEAD not FIFO, stated in-rule per T0; compose `entries_109` merge-returning-batch-sorted-into-aged-queue + cite `entries_110` caller-fair-round-robin] + `batched-parity-bound-in-logit-dtype-steps` [measurement-honesty, B− — a batched-vs-solo parity bound is a RATIO to the row's top logit in steps of the logits' own dtype, the `@max(1, top)` floor carried in-rule per T0 (the bound holds at the ABSOLUTE 2^-6 on small-logit rows — never overstated); COMPOSE-NEVER-MERGE `kernel_opt::bit-equal-fusion-mirrors-reference-reduction-regime` (the bounded tier beside the bit-equal tier)] + `evicting-until-finalize` [concurrency, B− — transition-ownership split: the worker does the work, the LOCK OWNER publishes the state flip (an unloading model stays evicting until finalize — no load claims the slot early, the cap-check counts .ready or .evicting, the error-name clear rides the flip); compose `entries_129` evict-running-request-tail-first + cite sec device-live-resource-no-freeing-drop-quiescence-close]]; source ddalcu/mlx-serve @ `00687aaa2703aab2ca285a3a7a0182584ada8dbb` tag v26.12.3 MIT, T0 re-clone HEAD == pin EXACT, per-row re-verification 37 VERIFIED / 3 DRIFTED / 0 GONE (drift re-anchors in the plan); STAGED-NOT-LANDED recorded: R6 quant-reads-copied-from-reference-engine [decision content, compose-cite B449 ane-mac-parity — MLX-version-pinned bit read, staged for the ane domain], R13 host-waits-reads-before-gpu-encode [staged, COMPOSE-NEVER-MERGE B398 `io-gpu-preemption`, liveness `NotBenchable`], R14 `single-flight-decode-spin-holds-memory-clock` [staged decision content, platform-locked macOS M5-Ultra, 22→51 tok/s provenance never a bar], R15 clamp-before-round-wrap [salvaged as an ordering note — the research anchor conflated two functions; the law: clamp FIRST then round inside the clamped domain, the +31/32 rounding of a u32 near 2^32 wraps, clamp-then-round cannot; folds where an arithmetic owner takes it], R17 number-coercion-preserves-source-digits [staged fidelity law, schema.zig:337-338 `parse_numbers=false`], R18 `one-planted-memory-reading-seam` [thin — the one-seam law exists (system.zig:281-282 verbatim) but the fix-space is a refactor shape, recorded], R21 signature-probe-covers-every-family-member [rides as a FACE on its B401 kin — another lane folds it], R23 peer-retry-boundary-identity-scoped-supersede [staged concurrency law, `prefix_cache.zig:1663` identity = (session, seq, boundary id) + dropSupersededTails scoping :2984 + test :15954]; positives RECORDED never landed: keyfile fd-scoped checks, lazy-view strides LIE, mamba zero-groups declined at predicate; fixtures `b515_perf` standalone debug AND -O; Plan 491 / Research 515])
//! 644 entries across 15 categories as of `Batch 514` (+6: the subrosa slice-2 pool — `entries_163`: `sweep-batch-pins-operations-late-ops-take-back` [io — the GC-liveness protocol: a bounded victim batch pins the other-process operation locks held at write time, removal waits for every listed operation to end, a later operation takes its names back out of the pending batch under the batch's own lock; adjudicated vs deletion-fence B474 + generation-token B462 + evict-tail-first B461] + `share-gated-on-sealed-stat-never-partial` [io — the sealed-stat share gate BEFORE the placement and AGAIN after it, the mid-copy write-through-link removal arm, the writable-link nlink==1 law; adjudicated vs stat-settled `entries_162` (settlement vs share-gate compose) + B345 download-verify (the local twin) + `entries_116` clone-post-check] + `durability-writeback-pass-ordered-then-wait` [io — writeback first in payload order without waiting, one wait pass with dirs-once up to the root, the single-device barrier law (`F_BARRIERFSYNC` only when every path AND the target share a device, per-device `F_FULLFSYNC` otherwise), the mark after the flush; adjudicated vs WAL-valve `entries_102` + the barrier-latch `entries_69` both directions] + `oom-beside-others-reruns-alone-once` [measurement-honesty — the two-regime kill verdict (beside-others → one isolation rerun deciding; alone → typed capacity failure naming the peak MiB), the peak feeds the next reservation (unit-round +25%), SR5068/SR5069; adjudicated vs `entries_162` admission two-regime (declaration-keyed vs observation-keyed, compose) + verify-reuse typing] + `shard-balance-imputes-unknown-at-known-mean` [concurrency — unknown durations impute at the known mean (never zero), longest-first to the lightest shard with the identity tiebreak, the shard count derived from the imputed total; `entries_120` parallel-tail-longest-first adjudicated rule-distinct in-rule (order-one-queue vs balance-across-shards)] + `provisional-result-invalidated-subgraph-restarts-once` [io — the early-published provisional artifact under validate-at-source: agree keeps the chain, mismatch resets the consuming subgraph, the retry waits full — one-strike per node per run; adjudicated vs generation-token B462 (drops vs resets) + `gpu_162` version-coherence (cited never re-owned) + verify-reuse typing]; 1 held row DISCHARGED as folded (traced-pass two-key — already kin-notes at 510); rebasedinc/subrosa @ `02146cb9…` v0.2.0 Apache-2.0, T0 re-clone HEAD == pin EXACT, every quote byte-verified; fixtures `b514_perf` standalone debug AND -O; Plan 490 / Research 516]) (+6: the rebasedinc/subrosa distill `rust_perf` half — `entries_162`: `stat-settled-re-verification` [caching, the GOAT-CELL LEAD — BENCHABLE-shaped on the bytes-hashed axis, bench 187 PASSED G1–G4 with the demotion clause unfired: the settlement ledger re-hashes only stat-settled-record misses, the clean warm pass hashes ZERO bytes vs the re-digest-all incumbent's every byte; the tuple is the change DETECTOR never the state identity (the tree folds name+exec+size+digest); the b2 in-window class is the honest residual — absorbed by the seal's (size,mtime) match, caught only by the verify lane; adjudications: `entries_05` resume-revalidates owns the re-digest-ALL cost incumbent this refines (the demotion face target), `entries_99` cache-restore-adopt-or-drop owns the all-or-nothing adoption transaction COMPOSED, `entries_06` mmap-settled owns read-admission settle-age — different axis] + `verify-reuse-flaky-vs-unobserved-typing` [measurement-honesty, decision-content NotBenchable-by-domain — a refuted reuse split TYPED by a second same-seed fresh run: fail-then-pass = flaky (blames the test), persistent = unobserved-input (poisons the record, grants no later reuse, widens the observer); the traced-pass two-key mechanism + purity gates + once-demotion folded as kin-notes, cited never re-owned] + `cross-process-admission-two-regime-estimate-runs-alone-demand-fails` [concurrency, decision-content — ESTIMATE above capacity clamps to run-ALONE, EXPLICIT demand above capacity FAILS, never clamp; the grant-before-CPU-wait ordering law; the local pool serves AS a jobserver; the room.rs same-process memory ladder folded as compose; kin: B489 smooth-falloff + power-source budgets + B508 measured-resident-clamped direction adjudication] + `generation-adjacent-page-delta-object-sharing` [io, NotBenchable-by-platform — generation N+1 clones the sealed predecessor (Darwin fclonefileat, ⛔ per-platform never cross-platform), patches only changed 4 KiB pages, atomic rename with timestamps preserved; the four budget caps refuse to the full rewrite (>⅛ changed pages, ≤1024 entries, ≤64 MiB, ≤2 candidates); kin: `entries_83` restore-cow (different axis: restore choice vs cross-generation dedup), `entries_116` clone-pair compose] + `turn-budget-amortized-clock-yield-on-expiry` [concurrency, BENCHABLE-shaped (allocs-0 fast path / clock-reads-1-per-128 axes, `bench_spec` None — the fixture's counters are the disclosure) — the sync-walk time-slice: clock amortized via the modulo counter, boxed yield allocated ONLY on expiry, per-record cadence; kin: `entries_06` adaptive-yield-consecutive-ready (the async-poll fairness axis — trigger differs) + `entries_02` async-yield-point + the tokio-128 budget annotation] + `deferred-value-digest-until-a-reader-compares` [caching, BENCHABLE-shaped op-count axis (BLAKE3-per-fresh-value 0 vs eager, `bench_spec` None) — a fresh value stores `Encoding::Deferred(size)`, hashing only when a reader compares (early cutoff), memoized at first materialization, >64 KiB on the compute worker; kin: `entries_66` last-key memo (lookup-side) adjudicated both directions, `entries_20` probe-bits (different axis)]; 2 DROPS at authoring: team-cache key-derived 1/N sampler → the sec batch (512), the stage-refusal taxonomy → `entries_93` face (this landing); held for the next slice: peer-metadata speculation one-strike, traced-pass two-key reuse (folded as R2 kin-notes); rebasedinc/subrosa @ `02146cb950750e4c58e775708b0b5304ec02d020` v0.2.0 Apache-2.0, T0 re-clone HEAD == pin EXACT, every quote byte-verified (7 prompt anchor corrections recorded in the plan); fixtures `b510_perf` 26/26 standalone debug AND -O zero warnings; Plan 488 / Research 516, the R1 GOAT cell bench 187])
//! 632 entries across 15 categories as of `Batch 509` (+5: the ttsort ct-SIMD sorting-network distill — `entries_161`: `branchless-minmax-compare-exchange-sorting-network` [simd, A− GOAT lead, BENCHABLE — the pre-registered THREE-ARM cell: (a) generic `sort_unstable` (the honest incumbent — ipnsort already carries branchless small-sort networks) vs (b) const-N `[T; N]` monomorphized bitonic vs (c) runtime-length Batcher wrapper in the fixture's disclosure table; the SCOPING LAW in-rule: (a) ties + (b) wins ⇒ compile-time-known-N, a blanket rule is REFUSED, DONE-NEGATIVE clause included; faces folded: XOR sign-bit domain map + descending-via-sort+reverse + involutive XOR transform; Lang 3-stage merge + L1-tiled merge + VPM vertical layout as extension notes with tiling-axes compose-cites] + `bit-sliced-radix-select-median` [simd, B+ BENCHABLE — k-th/median vs the sort-then-index oracle at large N; the `SEL_4B_MIN_N`_* crossovers transcribed as regime data, never our bars] + `float-total-order-precomputed-key-transform` [arithmetic, B+ BENCHABLE — the BOUNDARY in-rule: new ONLY in the precomputed-key form (transform once at ingest, then integer sort/select/compact); a call-site `f32::total_cmp` comparator is std's own landed decision, never this rule; `entries_52` compose both directions (its disclaimer names this rule); the `kernel_opt` cub-twiddle rider boundary-distinct; Herf radix lineage] + `oblivious-butterfly-compaction` [simd, B BENCHABLE-shaped — stable branchless compaction vs branchy push + auto-vectorized retain; the crypto-shaped CT regime disclosure in-rule; the honest plain-axis disclosure carried (branchy push WINS the plain axis on the fixture's model — the value axis is obliviousness over secret-derived marks)] + `streaming-topk-sorted-pow2-accumulator` [complexity, B− BENCHABLE — fixed pow2 accumulator vs the `BinaryHeap` idiom; the vertical register-tier variant as extension note]; 2 DROPS at authoring: the KV packed (key,index) sort → `entries_431`'s B501-s2 face owns the pack-composite-key axis (second owner = double-record, the B402 class), SAD epu8 byte-count → intrinsic-bound fix-space, no portable decision content; sortforge/ttsort @ `394c4b69` v0.1.0 MIT OR Apache-2.0, T0 re-clone HEAD == pin EXACT, every quote byte-verified (the verdict's `xform_u32_scalar` anchor cite corrected: `ttsort_select.inc:97`, kv.inc carries `kv_flip_f32_impl`); fixtures `b509_perf` 24 arms standalone debug AND -O, zero warnings; Plan 489 / Research 517, verdict gate session `30bdb869` r1 AGREE])
//! 627 entries across 15 categories as of `Batch 508` (+3: the mlx-serve v26.12.3 delta `rust_perf` half — `entries_160`:
//! `measured-resident-clamped-at-static-bill` [measurement-honesty, the A− LEAD — the load-time measurement clamps the admission bill downward only: `@min(measured, static)` widens admission when the load's own resident delta comes in lower and never re-tightens a published default; the #1694 both-sizers-agree law + the own-load-delta provenance in-rule; zero corpus owners at dedup] + `bulk-owner-page-backed-scoped-allocator` [allocation — bulk transient owners ≥ 256 KiB route through `page_allocator` at the ALLOCATION SITE so `free()` returns pages to the OS on macOS libmalloc's dirty-page retention, hot per-step decode stays on the fast allocator, Debug/test fallback keeps leak checking; compose `entries_15` seam-end release + `entries_36` device arena both directions] + `compat-fallback-observable-once` [measurement-honesty — a compat fallback is OBSERVABLE: first sight logs info over a 4096-bit hashed set, repeats demote to debug, the total counter ALWAYS increments, and the operator opt-out restores the typed 404 in the calling API's own error shape; compose B330 both directions]; source ddalcu/mlx-serve @ `00687aaa2703aab2ca285a3a7a0182584ada8dbb` tag v26.12.3, MIT, T0 re-clone HEAD == pin EXACT, every quote byte-verified; fixtures `b508_perf` 18/18 standalone debug AND -O; Plan 487 / Research 515, verdict gate session at the landing]); prior: 624 entries across 15 categories as of `Batch 506` (+1: the ryhl.io blocking-in-async RE-DISTILL — `entries_159`: `multithreaded-runtime-absorbs-blocking-tasks-in-tests` [measurement-honesty, B−, suggestion-only NotBenchable-by-domain — the tokio family's TEST-INSTRUMENT-BLINDNESS axis (zero owner at dedup, the verdict's independent re-grep concurs): a blocking hazard reachable through `tokio::spawn` is invisible under the multi-threaded runtime — it absorbs up to ~#cores concurrent blocking tasks so the task COMPLETES and a completion-only assertion stays green; the exposure posture is `current_thread` (and `#[tokio::test]`'s DEFAULT flavor — the trap is an explicit-opt-in shape) or an interleaving witness, never completion-only under `flavor = "multi_thread"`; the hand-built multi runtime the second sub-shape; the B505 F1 `current_thread`+`join!` face the named adjacent (compile-net coverage vs test blindness — C3); four anti-regimes in-rule (C4)]; `ryhl.io/blog/async-what-is-blocking/` POST-ONLY (the URL the pin, no license — attributed quotes only), live-fetched 2026-12-13; THE RE-DISTILL FINDING of record: the source ALREADY MINED at Research 180 / Batch 153 (its CODE half), the R511 follow-up-pool rows STALE (the coop-yield row names `tokio.rs/blog/2020-04-preemption` BY TITLE, already cited in `entries_02` + `entries_06`) — the re-distill is the correction of record (Research 512); ZERO faces per verdict C2 (cite both directions with `blocking-sleep-in-async`, never a face); Plan 484 / Research 512, verdict session `567a60b6` r1 AGREE (8 conditions folded), fixtures `b506_perf` 11/11 standalone debug AND -O]); prior: 623 entries across 15 categories as of `Batch 505` (+1: the pdiffley tokio mutex-choice distill — `entries_158`: `std-mutex-default-in-async-compile-enforced-guard-scope` [concurrency, decision content, suggestion-only NotBenchable-by-domain — the tokio family's lock-CHOICE axis (zero owner at dedup): default std/`parking_lot` Mutex for shared async state so lock-over-await is a compile/lint ERROR (`await_holding_lock` deny + the incidental !Send net) instead of a silent serializer; `tokio::sync::Mutex` only where the guard MUST span the await (coalescing — the falsifier refuses the swap); long/IO-bound sections → actor/`spawn_blocking`, the anti-regime; the poisoning trade-off in the fix-space; the parse-only textual detector with UNRESOLVED abstain; the enforcement spelling ([lints.clippy] table, std+`parking_lot` coverage verified vs clippy docs]; +2 count-neutral faces on their OWNERS (`entries_02` `tokio-guard-across-await` — the F1 `current_thread`+`join!` deadlock-mechanism face + the Send/desugar distant-error note; `entries_83` `singleflight-identical-work-per-content-key` — the F2 refresh-id revalidation-after-acquire face]); `pdiffley.dev/blog/rust_tokio_vs_std_mutex` POST-ONLY (the URL the pin, no license — attributed quotes only), live-fetch re-verified 2026-12-13, verdict session `1e46263c` r1 AGREE; Plan 483 / Research 511, fixtures `b505_perf` 17/17 checks standalone debug AND -O]); prior: 622 entries across 15 categories as of `Batch 502` (+6: the foil bitmap-morphology distill — `entries_157`: `bitwise-chebyshev-dilation-word-carry` [arithmetic, BENCHABLE, the GOAT lead — the per-bit 8-neighbourhood Chebyshev dilation per radius step becomes the word-carry separable passes: the horizontal pass ORs whole WORDS (`cur | cur<<1 | cur>>1 | carry | borrow`) with the cross-word carry/borrow plumbing and the last word masked to the row's real width, the vertical pass ORs the three adjacent rows through one reused scratch; bit-identical by OR algebra — a square neighbourhood is the Minkowski sum of a horizontal and a vertical segment, never a band] + `placement-scan-collision-jump` [complexity, BENCHABLE — one colliding board cell prices its own skip distance (`(!(word << (63 - bit))).leading_zeros()`, the run of set MASK cells ending at the hit bit), the placement scan jumps past certain collisions with the coarse 16x16-block early reject + densest-row-first word order + the scanline rasterizer in-rule; dense boards pay, sparse ties] + `solver-budget-cut-jitters-downstream-decisions` [measurement-honesty, suggestion-only NotBenchable-by-domain — THE MEASURED NEGATIVE ANCHOR: a solver budget cut validated by its own residual moves near-tie decisions downstream (a boolean overlap flag, a `mean_a <= mean_b` assignment); the source tried the cut twice and reverted it twice — the incumbent budget stands unless a decision-stability census passes] + `scale-normalize-before-absolute-geometry-constants` [measurement-honesty, suggestion-only — unit-normalize FIRST (bounding-box centre + unit radius, divide-by-half-extent-first overflow-safe), every absolute-constant pass on the normalized copy, caller coordinates ride the output; the weld reads RAW bits] + `bit-equal-weld-before-topology` [layout, suggestion-only — weld bit-equal positions into one vertex BEFORE any topology-keyed pass: hash the raw position BITS as the key with `+ 0.0` folding -0.0 into +0.0, collapse faces keep private vertices, explicit opt-out; MAIN kin `entries_126` — compose-cite both directions (morton = locality ordering, weld = identity canonicalization)] + `contiguous-leaf-precomputed-edge-bvh-record` [layout, suggestion-only — one fixed-layout record per triangle (`vertex_a` + `edge_ab` + `edge_ac`, the two edges subtracted ONCE at build), stored leaf-ordered so a leaf test reads one contiguous slab, front-to-back AABB child push; DECISION CONTENT not wall-clock — the source's visibility stage was flat; kin `entries_gpu_157` cite both directions]; +2 count-neutral faces on their OWNERS (`entries_101` hasher-choice-by-key-provenance-not-habit [the F1 face — `fast_hash.rs` index-keyed multiplicative + `rotate_left(26)` finish] + `entries_06` bounded-batch-buffer-pool [the F2 face — `SlimPcgScratch` + one-resize dilation scratch + CSR hoist]); codepawl/foil @ 0ab1d816 MIT (LICENSE verified in-tree, T0 clone HEAD == pin EXACT), fixtures `b502_perf` 9 arms/10 checks standalone debug AND -O; Plan 480 / Research 508]); prior: 616 entries across 15 categories as of `Batch 501 slice 2` (+5: the webgpu-virtual-mesh `rust_perf` half — `entries_156`: `static-codebook-interleaved-rans4` [io, B−, suggestion-only NotBenchable-by-domain — per-page frequency tables ELIMINATED: K=1..5 EM-trained static codebooks ship ONCE per asset, each page record selects by index, ~1.5 KB/packet → 42 B/page, 18 streams in ONE 4-way interleaved bitstream, 11-bit rANS keeps the decode LUT L1-resident (2048-entry); the static-vs-adaptive two-regime (many small independent pages vs one large stream) in-rule] + `hilbert-page-order-self-contained-slices` [io, B− — pages physically laid out along (LOD desc, 3D-Hilbert) so camera frustums coalesce into 11–17 contiguous Range requests; each page a SELF-CONTAINED slice (codebook idx + stream lengths + rANS state + payloads) independently decodable; decodedByteSize pre-declared for O(1) GPU slot sizing; `kernel_opt` `entries_gpu_126` `morton-presort` the adjacent-distinct host (geometry vertex-fetch axis vs streamed-page IO axis), hilbert greps ZERO corpus-wide] + `exact-capacity-admission-planner` [caching, B− — before dispatching a fetch wave compute the EXACT subset that will verifiably land: free + genuinely-stale-evictable (multi-level dead DAG subtrees peeled bottom-up in one wave) + priority swaps − in-flight reservations; admission thresholds STRICTER than eviction (+1 age/+2 loadAge/3.5× prio) so every admitted batch lands 0 drops; per-block-size failure memo; the posture-conditional threshold pair (fromPrevCam × isCut teleport-vs-flight 2×2 table) folded in-rule; Batch 474 admission-completion-headroom the closest cousin, adjudicated rule-distinct (B474 checks completion headroom; THIS computes the exact landing set with the bottom-up peel + the stricter-than-eviction asymmetry)] + `camera-epoch-anti-ping-pong-pinning` [caching, B− — every camera change bumps a monotonic epoch; a page evicted/rejected/deferred THIS epoch is pinned against re-fetch while the camera holds (the culled→evicted→re-demanded→re-evicted thrash loop broken); the 24-frame defer-then-pin ladder bounded; generation-counter-stale-timer + epoch-guarded-selection own TIMER/SELECTION epochs, THIS pins evicted units against the DEMAND signal's noise — adjacent-distinct both directions] + `coalesced-readback-feedback-ring` [io, B− — all per-asset GPU→CPU residency feedback as offset slices in ONE triple-buffered `MAP_READ` ring, one `mapAsync`/`unmap` per frame for a multi-asset world (15x fewer IPCs); epoch-drop late mappings; header-gated zero-copy skip when 0 missing; the source's own `ONE MAP_READ buffer` comment vs the 3-separate-buffer code nuance recorded in-rule; no corpus owner of device→host readback batching]; +6 count-neutral faces on their OWNERS (`entries_139` [the dirty-range sort-then-run-merge flush] + `entries_131` [the 4 MB bounded staging-arena batch flush — the rule's true owner file, not 136] + `entries_05` [the RTT-conditional gap ladder 8/24/8/0 KB + the bounded bridged-gap RAM cache, the 16MB/8MB source discrepancy recorded] + `entries_80` [the 2-state HOT/COLD generation-stamp O(1) memo] + `entries_115` [the zero-GC packed single-key sort, the tier-key cite corrected shared-pool.ts:384-385] + `entries_36` [the dual-end segregated 4 KB arena]); ericflo/webgpu-virtual-mesh @ 563e2b04 Apache-2.0, T0 clone HEAD == pin EXACT, every quote byte-verified at the pin (two-lane reader verification), fixtures `b501s2_perf` 11/11 standalone debug AND -O; Plan 479 / Research 507]); prior: 611 entries across 15 categories as of `Batch 500` (+1: the 12-12b delta-sweep pool slice — `entries_155`: `kv-growth-demand-doubling` [allocation, B−, suggestion-only NotBenchable-by-domain — BOTH atoms one commit: (a) a stream's KV starts at 4096 slots and DOUBLES toward the context as positions need it (`grown()` geometric, `fit()` grows buffer-at-a-time freeing the old only after copy+sync, the named `KvCannotGrow` refusal) with the OBSERVABLE CONTRACT unchanged — keys keep their slots, the kernels' ring stays the context, byte-identical to the eager full-context allocation; (b) the UNMAPPED-ONCE checkpoint atom — a lazily-opened checkpoint's device mapping is a transient consumed at first use, dropped at every put/tap (`defer ck.unmapLazy(0)`, the 3-tensor ceiling); the `entries_14` graph-pool RECREATE pole cited both directions (THIS the grow-in-place pole); tensorfold @ 77d744d3 Apache-2.0, merged; Plan 477, fixtures `b500_perf` 5/5 standalone debug AND -O]); prior: 610 entries across 15 categories as of `Batch 499` (+1: the B497/B498 remainder pool slice — `entries_154`: `scheduler-grows-in-place-policy-keys-recreation` [allocation, B−, suggestion-only NotBenchable-by-domain — a capacity-exceeded graph scheduler grows its tables in place (hash set rebuilt WITH re-insertion of live entries carrying backend assignments + copy flags, id arrays realloc'd, growth 2n keeps the hash ≤ half full) instead of asserting or being recreated; the consumer's reuse predicate keys on POLICY inputs (`parallel`, `op_offload`) never size — size is exactly what growth absorbs; llama.cpp @ 2ce91a9 #34398 MIT, merged; `entries_14` the recreate-mandatory captured-graph pole cited both directions; Plan 476, fixtures `b499_perf` 8/8 checks standalone debug AND -O]); prior: 609 entries across 15 categories as of `Batch 495` (+3: the egui/epaint UI-render transcription — `entries_153` [the family's FOURTH source; header-chain entry added late, disclosed at Batch 499's one-landing] — `hypot-normalize-to-sqrt-on-bounded-domain` + `prerasterized-disc-substitution` + `subpixel-bin-quantized-cache-keys`, 5 count-neutral faces on `entries_02/138/06/01/124`; egui @ `9ef547976` MIT OR Apache-2.0, Plan 450 / Research 484, bench 185 the R1 record, fixtures `b495_perf` 10/10]); prior: 606 entries across 15 categories as of `Batch 492` (+2: the 11-13 delta-sweep `rust_perf` slice — `entries_152`: `write-once-state-nontemporal-store-skips-rfo` [io, B−, suggestion-only NotBenchable-by-platform — write-once stepped state stores cache-bypass when the destination is 64B-aligned, plain store otherwise, the RFO read deleted; the portable Rust fix-space is ISA-asymmetric (`x86_64` `std::arch` stream intrinsics, aarch64 inline asm), the honest grade; the write-once predicate + the sync carve-out decision content; kin `gpu_07` NT-loads + `gpu_147` L1 policy cited never merged; vllm @ b4dffa50 #64829 Apache-2.0] + `zero-fill-resize-touches-unused-reserve-pages` [allocation, B−, suggestion-only NotBenchable-by-platform — a whole-span zero FILL makes every page resident, an over-reserved fraction-read buffer allocates uninitialized and fills only what is used; the `vec![0; n]` macro rides `alloc_zeroed` and is NOT the trap, the explicit value fill (resize(n, `0)/extend_with`) is; the B407 platform precedent is the grade; `entries_03` opposite pole + `entries_02` recycle axis cited; llama.cpp @ 4fffab6 #32043 MIT]; TWO count-neutral faces on their OWNERS: `entries_07` rawvalue-passthrough-defer-parse [the write-side validate-back face: a record writer parses its own component's serialized body through the schema adapter and reserializes — splice the raw bytes, validate the TYPED form pre-serialization; the float-reformat + NaN-rejection fidelity half; vllm @ 14d147a7 #65867] + `entries_129` evict-running-request-tail-first-protect-prefix [the per-position registry face: position-ordered per-request entries + the drain cursor + generation-stamped owner state + the release law on remove/promote/evict/clear; vllm @ 19812fa0 #67098]; the pool's staged rows quote-verified at the pins via the .patch fetches, Plan 471, fixtures `b492_perf` standalone debug AND -O]); prior: 604 entries across 15 categories as of `Batch 490` (+3: the Tsuki pure-Rust RLVR host-orchestration transcription — `entries_151` [RENUMBERED 150→151: `entries_150` was allocated FIRST by Batch 491 while this batch was in flight, the first-allocation law; every citing site moved same-commit] — `fixed-shape-sufficient-statistics-over-stored-stream` + `sparse-top-k-pullback-over-dense-vocab-transpose` + `loo-ridge-critic-gram-subtraction` [raspy135/Tsuki @ 30ff7fea MIT, tip == pin at the T0 re-clone, Plan 469 / Research 502, verdict d3ff61e3 AGREE-r2; fixtures `b490_perf` 12/12; faces on `entries_84` + `gpu_04` + sec B373 count-neutral]); prior: 601 entries across 15 categories as of `Batch 491` (+2: the forge window-pool batch — `hardlink-share-claim-serialized-and-ctime-tolerant` [io, B−, suggestion-only NotBenchable-by-domain — the shared-blob claim transition serialized under a bounded exclusive flock with the dev/ino live-path re-check + the copy fallback, and the read-only-hardlink verification that tolerates peer `st_ctime` movement; 0xtlt/forge @ `e4b785bd`, commit 08b530a0 #783] + `gc-evicts-reconstructable-first-by-reconstruction-availability` [caching, B−, suggestion-only NotBenchable-by-domain — a size-bounded gc keys its eviction order on reconstruction availability, final links before the libraries that relink them, LRU within class, shared blobs leave with the last referrer; commit 9f63cb54 #656]; THREE count-neutral faces on `entries_83`-R2 [the cross-process single-flight extension] + `entries_70`-B345 [the no-digest completeness detector] + `entries_79` [the `CPU-time`/`Ir`/`statistical-gate` remedy]; Plan 470 / Research 501's window rows, fixtures `b491_perf` 9/9 standalone debug AND -O]); prior: 599 entries across 15 categories as of `Batch 489` (+2: the forge v0.2.0 corpus batch — `scheduler-memory-gate-smooth-falloff-above-critical-floor` [concurrency, B, suggestion-only NotBenchable-by-domain — the memory gate admits below the headroom while running jobs at their ESTIMATES fit above a critical floor (headroom/3), the count falls smoothly 14/7/4/2/1 vs the cliff's 14/4/1/1/1, + the forward-progress admit + the 3 s claim anti-starvation; gate condition 3: the admission decision only, the cross-process plumbing out] + `power-source-build-budget-machine-shared` [concurrency, B−, suggestion-only NotBenchable-by-domain — battery → half the P-cores at utility `QoS`, AC desktop reserves min(4, cores/4), CI/headless every core, the override precedence + the jobserver no-forward, one machine-shared budget]; 0xtlt/forge @ dd88c427 MIT OR Apache-2.0, full-depth re-clone tip == pin, Plan 468 / Research 501, gate 2968a6a5 AGREE-r1; fixtures `b489_perf` 8/8 standalone debug AND -O; the sec half `shared-scheduler-state-files-private-heal-existing` + `userns-gid0-identity-map-trust` landed in the sec corpus); prior: 597 entries across 15 categories as of `Batch 486` (+1: the Pixel-port measured-GOAT distill — `apple-matrix-unit-via-platform-blas-over-hand-neon-gemm` [simd, B-grade, suggestion-only NotBenchable-by-platform — macOS+aarch64 platform-BLAS routing over a hand NEON tile, the cell measured 2.39-2.59x nt + 7.2-8.7x nn on M5-class bmo Exclusive 01a262f5 both VECLIB postures 4/4, G1 mean-abs/rms 1e-7 class; four anti-regimes pinned: zero-dep mandate, determinism-pinned/synced reductions, GEMV shape, + the sharding knob note; compose-cites `entries_110`/`05`/`03` + `gpu_05`; the AMX-generation leg m3-gated disclosed pending; source = OUR OWN riir-ai `pixel_compare` POC @ 0ef1d452a/0f328698e + Bench 1313/1314, the measured-GOAT precedent B49/B52; Plan 465 / Research 497, verdict gate AGREE-with-REVISE B−→C+ pre-registration discharged; fixtures `b486_perf` 6/6 standalone debug AND -O; 2 count-neutral faces pending T3/T4]); prior: 596 entries across 15 categories as of `Batch 483` (+1: the flint build-driver distill — `bitwise-crc-loop-to-nibble-table` [arithmetic, B BENCHABLE-shaped, the four-arm cell pre-registered per Research 485 — bitwise / nibble / 256-byte-table / crc32fast reference, exhaustive equivalence sweep, the fold-to-C+ clause armed; the declining-frequency caveat in-rule; Ataraxy-Labs/flint @ e68e3673 MIT, Plan 451 / Research 485, gate a0d03c57 AGREE-r1; fixtures `b483_perf` 5/5 standalone debug AND -O; 1 count-neutral face on `entries_116` `clone-eligible-only-when-checkout-writes-identical-bytes`; the sec half `load-path-per-component-trust-walk` + `cache-hit-verifies-payload-quarantine-never-read` landed in the sec corpus]); prior: 595 entries across 15 categories as of `Batch 482` (+1: the `prometheus/client_rust` metrics-client distill — `exemplar-slot-vector-over-hashmap` (concurrency, decision-content NotBenchable-by-model — the exemplar store keyed by a FIXED bucket index is a pre-sized slot vector beside a SPLIT lock, never a `HashMap` insert per observation under a write lock taken on every observation; the LOCK SPLIT the bigger fix per the verdict's C1, the map→Vec swap the secondary half never oversold, the map bucket-count-bounded — no sec angle; the deciding axis the already-locked hot path, the Batch-136 annotation class; upstream TODO-admitted, decision content never a PR lead; `prometheus/client_rust` @ d363408a dual Apache-2.0/MIT, Plan 461 / Research 495, gate 8a075fb0 AGREE-r1 [C1 lock-dominant + bucket-count-bound, C2 the sec sibling's caller-supplied scope, C3 the face-owner re-greps — all five live]; fixtures `b482_perf` 5/5 standalone debug AND -O; the classic-path scan-conversion candidate killed two-sided at the verdict [the `entries_144`-R1 disclosure + the `entries_01` bsearch-sorted-slice ≥100 regime]; 5 count-neutral faces on `entries_144`-R1 [the Atomic<f64>-bits CAS positive instance] + `entries_02` bufwriter-batched [the `TextBuf` flush-batching] + `entries_85` hex-encode-lut [the `GoFloat` stack-buffer formatting] + `entries_01` bsearch-sorted-slice + precompute-table [the NATIVE path's `partition_point` + const tables + the hand-rolled frexp]; the batch's sec half histogram-bucket-bounds-monotonic-unvalidated landed in the sec corpus); prior: 594 entries across 15 categories as of `Batch 481` (+4: the magnitude tiered-MoE streamed-serving distill — `entries_145`: regime-epoch-invalidates-learned-prices [caching, the strongest lead — the kwemu B438 TWO-REGIME PAIR, compose-never-merge both directions] + token-clock-integer-whole-normalized-frac [arithmetic, UPGRADED at the T0 body read from the pre-registered fold — the 0.9999999999998863 in-source reproducer + the load-bearing fractional half] + unmeasured-prior-reads-bound-once-never-returns [caching, C6's successor absorbing C1's kernel — the one-shot optimistic prior] + silent-measurement-expiry-reprobe-backoff [measurement-honesty, the strongest census lead promoted — the staleness-window expiry + x2-clamped backoff]; magnitudedev/magnitude @ 328b2962 Apache-2.0, mining scope `inference/` ONLY [gate condition 2], gate dc44b243 AGREE-r1; fixtures b481 13/13 standalone debug AND -O; 4 count-neutral faces on `entries_132` [the take-of-pieces window] + `entries_gpu_160` [the rate-unit combination-key rider] + `entries_06` [the one-bound-two-duties batching rider] + `entries_83` [the ladder-of-postures analytic pricing rider]; Plan 460 / Research 494); prior: 590 entries across 15 categories as of `Batch 478` (+3: the vllm Rust metrics write-path transcription — the metrics/observability family's WRITE-PATH source, the first three members `entries_133`/`entries_100`/`entries_80` owning the merge/population/window axes of the PYTHON surface, this adding the per-observation axis: `histogram-observe-atomic-cells-cas-sum` (concurrency, THE LEAD, BENCHABLE with the pre-registered cell — per-bucket `AtomicU64` cells + the f64 sum as bits via `fetch_update` CAS + the consistency law [_count derived FROM the bucket cells ⇒ count ≡ +Inf bucket under any interleaving; ⚠ the C1 limit in-rule: sum↔count NOT consistent, torn average may read LOW]; the `entries_01` `mutex-to-atomic` EXTENSION shape [the single-cell degenerate — compose in-rule, never a second owner]; ⚠ C2 the ≥16-thread arm BINDING — CAS retries on the single sum cell are the NEW contention point, erosion ⇒ two-regime landing; ⚠ C3 the cell queues on bmo via rig run --exclusive, a busy rig is NOT the fold) + `untagged-variant-order-narrow-first-tolerant-sibling-preservation` (io, B− decision content — serde untagged variants tried in DECLARATION order so a catch-all-first silently swallows every newer payload + the strict-decode blast radius through a fan-out aggregator zeroes every SIBLING connector's metrics; the variants-stay-distinct-through-required-fields clause) + `family-series-co-created-at-first-sample` (io, B− decision content — absence and zero are different answers: `rate()` over an absent series breaks dashboards, so a family with unequal member firing rates co-creates at the dominant member's first sample; the per-engine closed-set anti-regime); vllm-project/vllm @ 2ef14f90 Apache-2.0, `rust/src/metrics/**` — the Rust frontend's own port of its Python metrics [every type cites the pinned Python original]; tip == pin at the T0 re-clone, EMPTY two-pin diff; gate session 04b7dde9 round-1 AGREE [3 binding conditions C1/C2/C3 + R4-as-face + the coverage rule-count precision]; R4 `label-set-deterministic-sorted-join` lands as a FACE on `entries_101` hasher-choice [both halves carried: the sorted join + the exporter's stale-series removal duty; promotion re-opens on a second instance]; F1 the observe-side sampled-event admission face on `entries_100`; fixtures b478 pending the T3 standalone runs); prior: 587 entries across 15 categories as of `Batch 477` (+4: the rxi/lite UI-render transcription — the family's SIXTH source and its FIRST COMMAND-CACHE/dirty-rect ORCHESTRATION tier [the first five were raster pipelines]; `fixed-cell-grid-unclamped-against-dynamic-surface` (arithmetic, B THE LEAD, suggestion-only NotBenchable-by-model — the fixed 80×50/96px 4000-cell grid never sized from or clamped to the dynamic surface: ANY W ≥ 7680 reaches phantom column 80 [wrong-cell fold: right-strip stale pixels + left-column phantom repaints], ANY H ≥ 4800 is an OOB write past the array with no width requirement [portrait 5K/6K ordinary hardware], the diagonal corner W ≥ 7680 ∧ H ≥ 4704 hits idx 4000; the exclusive-edge + scan-bound notes + the `rect_buf(2000`) downstream note in-rule; fix = clamp to [0, CELLS-1] + (edge−1)/CELL or size the grid from the surface; P113 PRESENT at BOTH rxi/lite @ 38bd9b3 AND lite-xl @ d7038464 — the fork grew the command buffer but missed the cell grid, the sibling-buffer parallel is the class evidence) + `frame-command-arena-overflow-typed-grow-not-silent-drop` (allocation, B− decision content — the dropped command never hashes into the diff grid so the hole persists until unrelated dirt: persistent content loss, not a one-frame glitch; lite-xl's `expand_command_buffer` the landed decision, transcribe never PR) + `replay-command-cull-vs-dirty-rect` (dispatch, B− BENCHABLE-shaped with the B475 fold clause PRE-REGISTERED — replay visits ALL commands per dirty rect, the `ren_draw_text` UTF-8 walk is the per-visit cost, skip = observational identity [drawn ⊆ cmd->rect], `SET_CLIP/FREE_FONT` always execute — the wrong-cull boundary) + `frame-content-hash-grid-diff` (caching, B− STAGED AT DEMOTE RISK — content-PULLED vs `entries_61`'s event-PUSHED damage map, compose-cites both directions; the pre-agreed `entries_61` face fallback binds); rxi/lite @ 38bd9b3 MIT + lite-xl @ d7038464 the P113 fork reads; gate session 330a281a round-1 REVISE folded [R1 reframed capacity-not-fencepost, the vertical reach, the scan arm, the `rect_buf` note; no second round]; 3 count-neutral faces on `entries_138` + hasher-choice + `entries_61`; fixtures b477 standalone debug AND -O); prior: 583 entries across 15 categories as of `Batch 476` (+1: the `approx_powf` follow-up — `powf-log2-exp2-mantissa-bit-hack-band-gated` (arithmetic, suggestion-only NotBenchable-by-model — fidelity-pinned like R4, the latency axis upstream's stated reason, never a measured number here; the machinedlearnings log2/exp2 mantissa bit-hack powf, the Skia cite in-source math.rs:31, consumed by the sRGB gamma conversions color.rs:484-515; shipped TWICE by the source — the vectorized `f32x8::powf` wide/f32x8_t.rs:251-282 serves the per-pixel gamma stages highp.rs:1163-1222, and lowp's gamma slots are `null_fn` with `is_lowp_compatible` forcing highp so gamma fills ALWAYS run f32x8; the ports' re-derived corners — scalar `f32::round` half-away vs every vector round path nearest-even, admitted in-code wide/f32x8_t.rs:195-198; u32-vs-i32 exponent bitcast off-domain — measured by the fixture, never assumed; the band vs the f64 oracle pinned per consumer sub-domain as ONE-WAY CEILINGS (4400/4700/1500/1450 ulp) + the u8-grid ≤1-code tolerance leg on the real input 0..=255 + the tamper 8.39M ulp; verdict gate r1 AGREE session 85f18d91, all conditions folded; the B475 T0b staged finding CONVERTED per the Batch-421 precedent; fixtures `b476_perf` 5/5 standalone debug AND -O; 2 count-neutral faces on `entries_03` powi-vs-powf + R4 in-file); linebender/tiny-skia @ 5d475477 BSD-3-Clause); prior: 582 entries across 15 categories as of `Batch 475` (+5: the tiny-skia UI-render transcription — `tile-loop-path-round-trip-bounds-cull` (complexity, C+ DECISION CONTENT — the pre-registered fold FIRED: the real-library GOAT cell measured TIE at three geometries with pixel-identical outputs, the empty-tile overhead the cull removes is 0.5 ms/tile at 200k pts (11%) while the hit raster (N·log N sort + row-span walk) dominates every practical fill — `bench 178` the record, the modeled `bench_spec` RETRACTED; fix = the conservative-bounds cull + forward-from-original, TWO pre-registered arms (cull-only byte-identical / cull+forward the disclosed drift band); the value that remains = the f32 round-trip DRIFT FIX (a correctness property, measured in the fixture) + the byte-identical cull; regime >8191px `MAX_DIMENSIONS`, the Fixed ceiling) + `scalar-u16-lanes-autovec-over-explicit-simd-by-target` (simd, suggestion-only NotBenchable-by-platform — the lowp pipeline's scalar-u16x16-by-default law, BOTH regimes in-rule: generic x86 scalar-autovec beats explicit u16x8 (no native u16 divide, scalar-inside-SIMD), `AArch64` explicit SIMD 2-3x faster) + `blend-fast-reject-construction-ladder` (complexity — the `SkInterpretXfermode` port: Destination/DestinationIn+opaque+solid skips, SO+opaque reduce, solid-Source memset, Clear memset, the guarded fall-throughs) + `sweep-gradient-atan-fpminimax-polynomial` (arithmetic — the sollya fpminimax odd polynomial + exact octant completion, the measured band pinned: max-ulp 222 turn-unit / rel 1.9e-4; D1 binary-search-stops the anti-regime) + `cubic-flattening-tolerance-quadruple-ladder` (complexity — tol 1/8 ×4/level cap 2^9 + the four-dot niceness zero-chop pre-check); `RazrFalcon`/tiny-skia @ 5d475477 BSD-3-Clause, the org now linebender (GitHub transfer, tip == pin VERIFIED 2026-12-09, two-pin diff EMPTY); T0b staged-not-forced: math.rs `approx_powf` (the Skia-cited fast log/exp bit-hack, zero corpus owners — a follow-up batch row) + F5's second instance `cheap_distance`; fixtures `b475_perf` 10/10 standalone debug AND -O (the gate caught THREE authoring defects: two r5a rung arithmetic misses + the niceness arm's premise); 5 count-neutral faces on `entries_03`/138×3/01 + F5 pending (its host plan 450 staged-not-landed); prior: 577 entries across 15 categories as of `Batch 474 T2` (+4: the perence serving-engine tranche 2 `rust_perf` half — `chunked-prefill-stall-isolation-cadence` (concurrency, the serving-scheduler family seed, corpus-ZERO: the aging cadence 128-tok/20-ticks ≤ +20% ITL → (256,4) @5s → (512,1) @10s "so no long prompt can ever starve" + background admission gated on a decayed stall-share EWMA — 0.35 of recent decode time, 1500 ms starvation escape; their h2h worst-stall 143.8 ms vs opponent 1,360.1 ms — PcificLtd/perence @ 72e5739f MIT, `gpu_engine`.rs) + `budgeted-queue-drain-min-one-floor` (io: the per-tick budget `for _ in 0..budget.max(1)` + the min-1 progress floor + time-derived budgets for expensive items, NEVER bare while-vs-if — the exp-009 witness "`if` instead of `while` queue drain caused `4.15 s` `queue_wait_us`"; the pre-registered demote-to-face clause adjudicated NOT-fired at authoring) + `auto-prefix-pin-tenant-scoped-claims` (caching: the auto-detected leading system block ≥256 tok pinned under a free-page gate + per-run TTL claims + a length-prefixed tenant-tagged key domain + deletion-generation stamping; `shared-prefix-junction-pin` `entries_135` owns junction-pinning — auto-detection + claims + tenant domain unowned) + `admission-completion-headroom-checked-not-reserved` (caching: admit only when the pool can also hold min(256, `ceil(max_tokens/16)`) answer pages — "The pages are checked, not reserved"; the f12 face-or-rule call DECIDED RULE at authoring, the deliberate opposite polarity of `entries_58`'s commit-time reservation); ALL suggestion-only `NotBenchable` `bench_spec` None; fixtures `b474_t2_perf` 14/14 standalone debug AND -O; 7 count-neutral faces on `entries_15/05/37/119/129/133` ×2 + the sec B422 thin rider); prior: 496 entries across 15 categories as of `Batch 460` (+2: the 12-02
//! delta-sweep staged pool's slice B `rust_perf` half — `store-fence-keys-on-
//! write-candidate-superset` (concurrency, suggestion-only NotBenchable-by-
//! domain: a safety fence keyed on resource overlap must enumerate every
//! path that may write the resource in the window — own load destinations,
//! sibling-unknown allocations, zeroing ids, `CoW` destinations, the scheduled
//! forward's block table incl. reservations — never the tracked subset; the
//! false-positive-cheap/false-negative-fatal asymmetry pins the superset
//! direction; the completed store needs no fence; the null slot is not a
//! block — vllm @ bf60474 #68860, Plan 444) + `streaming-first-chunk-emits-
//! before-the-batch-threshold` (io, suggestion-only NotBenchable-by-domain:
//! the FIRST emission keys on position — one unit out immediately, steady
//! chunks keep the throughput batch, the flush bypasses the threshold; a
//! uniform threshold adds its full window to head latency (the 7 x 0.33 s
//! of silence) — llama.cpp @ eaa71ea #33512, Plan 444); fixtures `b460_perf`
//! 8/8 standalone debug AND -O); prior: 494 entries across 15 categories as of `Batch 459` (+1: the 12-02
//! delta-sweep staged pool's `rust_perf` slice — `global-config-read-through-
//! thread-local-shadow` (caching, suggestion-only NotBenchable-by-domain: the
//! three-tier read path — an N-slot enum-indexed per-thread hot tier + the
//! scoped list + the locked global — with the READ-THROUGH PROMOTION (the
//! locked hit copied into the thread's own tier, so the lock is paid at most
//! once per (thread, name) between writes) + wholesale invalidation at every
//! write path + the small-map swap as the second atom; the `entries_66`
//! single-slot memo adjudicated compose-never-merge both directions —
//! ml-explore/mlx @ b16ae445 MIT #5024, Plan 443; fixtures b459 5/5
//! standalone debug AND -O); prior: 493 entries across 15 categories as of `Batch 458` (+5: the meshoptimizer mesh-processing transcription — the family seed (0 prior owners; nearest neighbor the bevy family) — `pipeline-order-cache-before-fetch-reorder` (layout, the lead: the pipeline ORDER is decision content, cache-before-fetch, README 'the order is important!' + 'has to be performed on the final index buffer'; the pre-registered two-metric modeled axis asserted by the fixture, the validator fallback clause fired, the reversed-order arm the falsifier) + `spatial-morton-presort-before-vertex-optimization` (layout: Giesen Morton over 20-bit axes; the popcorn device-tile-traversal note adjudicated compose-never-merge) + `simplify-locks-seam-border-vertices` (complexity: the vertex-kind collapse lattice + `LockBorder`, the seam-crack law) + `sloppy-simplify-fast-path-exact-for-final-tiers` (measurement-honesty: the 2.0 error amplification budget) + `overdraw-reorder-optional-two-regime` (measurement-honesty: the posture gate, the gltf/ grep EMPTY witness) — zeux/meshoptimizer @ a225a577 MIT, Plan 442 / Research 475; ALL suggestion-grade `NotBenchable` `bench_spec` None; fixtures b458 7/7 standalone debug AND -O incl. the reversed falsifier); prior: 488 entries across 15 categories as of `Batch 453` (+2: the workerd / DO transcription — `await-boundary-breaks-write-coalescing-window` (io, suggestion-only `NotBenchable` — the suspension point is the implicit atomicity delimiter: an `await` inside the write span commits a partial batch; the DO docs' own transfer example + workerd actor-sqlite.h L52-58 verbatim) + `idle-detector-renewed-by-outbound-traffic-never-expires` (concurrency, suggestion-only — an idle clock renewed by SERVICING OUTBOUND traffic never expires a dead client population; renewal keys on inbound events; the idle.mjs incident the home positive instance) — `cloudflare/workerd` @ 2358d163 Apache-2.0 + the DO docs re-fetched at mine time, Plan 438 / Research 471; RESUME: authored by amo-idle-438-t0 (T2 staged unpushed), landed by zed-3054d07a@amo after the claimed-but-stopped fold — the slice renumbered 121→122 vs the landed B452 Rivet slice; R3 decided FACE count-neutral [the constructor-rebuild law rides `entries_86`'s pool shape + the A2 epoch-swap + freeze/thaw], the F1 face folded count-neutral on `entries_117`'s deadline-enforcer); prior: 486 entries across 15 categories as of Batch 452 (+4: the Rivet Actors transcription — `adaptive-read-ahead-window-miss-driven-grow-shrink` (io BENCHABLE GOAT lead, the model-FS page-fetch-count axis) + `prefetch-metadata-persisted-inside-own-commits` (io content) + `notify-enable-before-poll-race` (concurrency content) + `durable-effect-three-phase-prepare-write-execute` (io content) — `rivet-dev/rivet` @ e0c3f070e Apache-2.0, Plan 439 / Research 472; the F3 faces count-neutral on `entries_101`; prior: 482 entries across 15 categories as of Batch 448 (+8: the fast-decomp transcription — `sparse-store-materialises-written-words-computes-background` (allocation BENCHABLE GOAT lead, MEASURED `ParetoDominant`) + `op-property-const-table-not-match` (dispatch, content — the measured dominated cell disclosed) + `page-index-exact-key-lookup-sorted-keys` (layout BENCHABLE co-lead, 3/0/0) + `monotone-fixpoint-over-forwarding-edges-unsorted` (complexity BENCHABLE, 3/0/0) + `skip-fixpoint-round-when-edits-removal-only` (complexity, content — the `Mixed` cell disclosed) + `parallel-tail-longest-first` (concurrency, `NotBenchable`) + `shadow-run-capped-at-reference-event-budget` (measurement-honesty) + `serial-solve-beside-parallel-pass` (concurrency) — `DimitriFourny/fast-decomp` @ b64727ade MIT, Plan 426 / Research 458; the 4 faces count-neutral on `entries_29`/`entries_85`/`gpu_152`/`entries_02`); prior: 419 entries across 15 categories as of Batch 416 (+6: the uutils/coreutils 0.13.0
//! perf transcription — `sort-key-lazy-when-comparisons-per-item-low`
//! (complexity BENCHABLE, MEASURED Mixed: k=1 lazy/pre 0.383 with the
//! crossover MEASURED at k=8 1.212; the zero-owner `sort_by_cached_key`
//! counterpart; a count bar ARITHMETICALLY FORBIDDEN — the primary axis is
//! key MATERIALIZATION cost) + `in-loop-interior-remove-single-pass-fold`
//! (complexity BENCHABLE, `ParetoDominant` 71x/4392x/25545x all-adjacent — the
//! tail shift is 8.7 SECONDS at 262K vs the fold's 341us) +
//! `opaque-call-out-of-line-protects-caller-hot-state` (layout BENCHABLE,
//! 0.838/0.838 reproduced across rustc 1.98.1 AND 1.99.0 — the ALWAYS-taken
//! opposite regime of the cold-confirm law) + `chain-follow-depth-cap-not-
//! visited-set` (complexity decision-only — a growing chain cannot be
//! stopped by a visited set; `SYMLINK_FOLLOW_LIMIT` = 40 verified) +
//! `explicit-stack-dfs-ancestor-set-exit-marker` (allocation — the insert-only
//! ancestor set held every visited node; the Exit marker removes on exit;
//! peak = depth not N, fixture-instrumented 2000-depth vs 3500-N) +
//! `stat-once-per-path-consumers-share-the-result` (io — one stat classifies
//! and feeds the size/mode consumers; the `is_dir()` link-following descent;
//! count fixture 8->3); the R1 A- GOAT lead DEMOTED AT ITS OWN G2 CELL (the
//! pre-registered falsifier fired: 18/21 density x size cells SLOWER than the
//! best single arm — the scalar word-probe gate pass costs the dispatch; the
//! upstream win is REAL SIMD count + memchr) as a count-neutral FACE on
//! `prefilter-skip-density-demotion` + 7 more count-neutral FACES on their
//! OWNERS + T2b the sort-by-key mechanism correction) — uutils/coreutils tag
//! `0.13.0` = `07b76df463` MIT, quotes verified at the pin; Plan 405 /
//! Research 440, `entries_103`; prior: 389 entries across 15 categories as of Batch 399 (+2: the mlx-serve ANE seed's `rust_perf` half,
//! `entries_94`; Batch 408 (+3: the TKCC road-blog transcription, `entries_98` — three
//! measurement-honesty rules `benchmark-input-distribution-realism` /
//! `isolated-bench-cache-state-vs-live` / `harness-overhead-contaminates-us-kernels`,
//! together.ai/blog/road-to-together-compiler POST-ONLY, the URL the pin, quotes
//! byte-verified at the live text 2026-11-24, Plan 407); prior Batch 400 count-NEUTRAL — +1 FACE note-only on `entries_74`
//! `writeclass-share-partition-inflight-writes`: the mvm admission-FIFO
//! measured instance, a 47k-task record 100-300 ms head-of-line at 1.9 µs/task,
//! host per-class budgets shed 38% of serve — Plan 400 / Research 435,
//! Bobliuuu/mvm @ 60c42deb Magni-license transcription-only); prior Batch 398 (+1: the mlx-serve delta's `rust_perf` half —
//! `prefix-commit-priced-worthiness-typed-outcome` (caching, suggestion-only
//! NotBenchable-by-model: the hot prefix cache's COMMIT side prices worthiness
//! ITSELF — `MIN_CANCELLED_COMMIT_TOKENS` 256, chat-template prologues are
//! "reusable" only in a worthless sense — and the commit outcome is TYPED
//! (`CommitStatus`: ok / disk-only / kept-resident / declined — a budget decline that
//! exits via plain return logged "committed N/M" while a 122k agent session
//! cold-prefilled ~95k tokens per retry; the loud-verdict doctrine's second
//! instance); ddalcu/mlx-serve @ 96311b26 MIT, Plan 398 / Research 432,
//! `entries_93`). Prior: Batch 378 (+2: measurement-honesty ×2 —
//! `tuning-source-contamination-filter-vs-scorer-reference` (suggestion-only:
//! a tuning/optimization loop filters its source against the scorer's
//! reference BEFORE the loop reads it — digest-index + normalized-text +
//! 20-word-window under both normalizations, drop+log never refuse,
//! answers never compared, structural exemptions only, frequency exempts
//! nothing; the grammar-not-answers doctrine's build-side instrument;
//! adjudicated vs the `adoption_gate` Decontaminator + `corpus_referee` `DiD`
//! in-rule both directions) + `proxy-selection-runs-behavioral-catch-on-
//! survivors` (suggestion-only: the staged admission ladder {proxy →
//! behavioral catch on SURVIVORS → gold on finalists}; per-domain
//! cut/loop counts against the original as the paired control, counted
//! never pooled; the end-anchored loop detector; the four claim classes
//! counted; adjudicated vs degenerate-output (THROUGHPUT vs SELECTION),
//! gate-cut-representation (representation vs behavior) in-rule + the
//! two compose kinships) — the humanfia pair distill (the QDA agent
//! loop: qda @ dc39a02b + humanize @ 565e1205, both Apache-2.0; the MIT
//! HAN Lab + NVIDIA paper arXiv:2611.23388), quotes byte-verified at the
//! pins; Plan 393 / Research 427, `entries_92` — the batch's sec half
//! (agent-child-unsandboxed-account-authority) lands in
//! `src/domains/sec/corpus.rs`, same commit.
//! Prior: 384 entries across 15 categories as of Batch 377 (+2: concurrency ×2 —
//! `sync-async-twin-duplication` (suggestion-only, the write-once controlflow
//! family seed: a `_sync`/`_async` name-suffix pair PLUS ≥2 duplicated
//! control-flow statements is a hand-maintained drift surface — one body,
//! both colors via maybe_async/async-generic/a Colored<C> trait deletes the
//! twin; the single-statement delegation wrapper is the anti-regime;
//! distinct-from `blocking-sleep-in-async` in-rule — call-site runtime defect
//! vs repo-shape) + `box-dyn-future-in-hot-path-colorless` (suggestion-only:
//! a per-call `Box::pin(..)` → `Pin<Box<dyn Future>>` on a hot poll path pays
//! an allocation per call where the inline generic future pays zero (census
//! 256+ vs 0 at 256 steps); keep-the-box anti-regimes bounded — recursive
//! futures, dyn-trait object boundaries, deliberate compile-time size
//! control) — the colorless write-once controlflow distill, veecore/colorless-rs
//! @ b5db6b95 MIT OR Apache-2.0 (+ZLIB), clone re-created at the batch T0
//! (HEAD == pin verified, the tip had NOT moved), quotes byte-verified at
//! the pin; the source is pre-crates.io alpha with a RELAXED IMPLICIT
//! DESTRUCTION model — the rules cite the PROBLEM PATTERNS and their
//! remedies, never the library; Plan 394 / Research 428, `entries_91`.
//! Prior: Batch 373 (+2: io ×2 —
//! `child-exchange-concurrent-bounded-drain` (suggestion-only: a child that
//! receives a request AND produces output needs its pipes drained concurrently
//! with the write, each stream take(limit+1)-bounded, the child killed on the
//! first pipe failure, a Drop guard killing on every path; serial
//! write-then-read deadlocks past the OS pipe buffer) +
//! `serialize-under-cap-refuses-before-spawn` (suggestion-only: budget
//! enforced DURING serde via a cap-checking Write impl so oversize refuses
//! mid-serialize before the child spawns — landed DISTINCT at authoring vs
//! B274 admission-before-work + `entries_58` reserve-commit accounting).
//! flowerornament/atlas @ 49d9ee41 MIT OR Apache-2.0 — landed OUT OF BATCH
//! ORDER (374/375/376 landed first; the number was allocated at claim
//! 2026-11-19, the predecessor lane's lease lapsed unlanded, the takeover
//! landed it late). Prior: Batch 376 (+2: caching ×2 —
//! `snapshot-state-kv-prefix-consistency-drop-invalid` (suggestion-only: a
//! snapshot of joint (state, KV-rows) memory held beside a live cache must be
//! VALIDATED at restore time against what the cache now holds — a snapshot
//! whose tokens are NOT a prefix of the live rows is invalid (a second writer
//! rewrote the rows under it) and must be DROPPED so the request runs cold,
//! never restored: restoring it silently pairs one component's state with the
//! OTHER writer's rows; the `restorable()` predicate + typed raise shape) +
//! `hybrid-state-prefix-snapshot-reuse` (suggestion-only: prefix snapshots of
//! hybrid state are kept across the rewrite via the priced rows-aside copy —
//! the staged splash candidate landed at its second instance, the anemll
//! 'sysk' mechanism; the copy is freed at restore, reuse admitted under the
//! consistency rule) — the `anemll` branch-delta `rust_perf` half (`Anemll/anemll-forge`
//! @ `fe8de185` branch `v8-gpu-ane-prefill`, MIT — re-pinned at the batch T0 past
//! the verdict pin `912925f`; the two-pin diff `117ded62..fe8de185` proves the
//! the `v8_prefill` docs NEW since the 09-30 record) + 2 count-neutral FACES on
//! `entries_74` hosts (the per-runtime residency split on `one-program-many-functions` + the DRAM-measured interference re-adjudication on `ane-split-calibration-fit`); Plan 387 / Research 421, `entries_89`.
//!
//! prior: 378 entries as of Batch 375 (+5: measurement-honesty ×2 —
//! `gate-cut-fitted-on-serving-representation` (suggestion-only: fit or derive any
//! threshold on EXACTLY the representation the comparator reads at serve time — bin,
//! quantize, round BEFORE the cut, never after; a full-precision cut can sit above
//! the rounded value of its own cohort (0.8333 < 0.83333…) and abstain it, and admits
//! wrong answers it measured as rejected (9.8% → 25.6% error); the length face:
//! measure the SERIALIZED text, never a proxy rendering) +
//! `lower-bound-precheck-understates-never-fabricates` (suggestion-only: a fast-path
//! refuse gate refuses ONLY on a proven lower bound — unproven abstains typed and the
//! exact measurer decides; the reported number is a measured understatement, never
//! `cap + 1`; the probe prices its own cost; exact-type checks keep the bound sound) —
//! arithmetic ×1 — `reference-round-replicated-in-integer-arithmetic` (suggestion-only:
//! a port matching a reference runtime's rounding bit-for-bit makes ONE half-even
//! decision on the exact scaled rational and converts back with a sticky-bit
//! single-rounding, never scale-multiply-and-round whose product destroys
//! tie-adjacency (0.00625 → 0.0062 vs Python's 0.0063, ~2% of values, in-source
//! measured); the reference-runtime-parity family seed, the reporting-round face
//! (the pinned-width-consumer complement of the Issue-940 law) folded in-notes) —
//! allocation ×1 — `deepcopy-snapshot-before-untrusted-mutation` (suggestion-only:
//! a validation sized against an input reads a snapshot taken BEFORE hooks can
//! rewrite in place; a shallow copy shares the nested containers and misses it the
//! same way; opposite polarity of clone-before-mutating borrow-appeasement,
//! adjudicated in-rule) — caching ×1 — `artifact-load-replaces-whole-state`
//! (suggestion-only: a load installs the artifact's WHOLE state, absences included —
//! `None` clears the previously-fitted section; merge reports `calibrated: true`
//! over a state the directory never held and the route rides a band its heads were
//! never measured against) — the laya round-2 (the staged unread-sweep candidates;
//! NandhaKishorM/laya @ `416dd9ed` — still the remote tip, no re-pin; T0 two reader
//! subagents re-derived every staged quote fresh, the prior session's transcripts
//! dead; clone removed at batch close) — prior: 373 entries as of Batch 374 (+4:
//! complexity ×2 —
//! `batch-mixed-length-pads-to-longest-group-by-length` (the BENCHABLE
//! GOAT lead: mixed-length batched passes pad every row to the pass max;
//! a bounded-window stable sort by row length cuts the maxima, results
//! restored to input order, per-row results bit-identical — the pad is
//! inert; the uniform-length control Ties, the FP-near-threshold caveat
//! is the source's own; pre-registered bars + the real-padded-work model
//! in the rule) + `long-doc-window-aggregation-picks-deciding-window`
//! (suggestion-only: noul takes the strongest window, choice/score the
//! most-confident — averaging lets the neutral majority out-vote the one
//! window that saw the deciding span; the picked window's probability is
//! the answer's, carried with index/span/count attribution, never
//! laundered into a fake whole-document number) — and measurement-honesty
//! ×2 — `confidence-threshold-bucketed-by-answer-shape` (suggestion-only:
//! the same confidence field orders OPPOSITE between checkpoints across
//! option counts, so one flat cut abstains at a different accuracy target
//! per shape — bucket the threshold qtype × option-band + a default,
//! echo the applied threshold; carries the R3 tri-state gate face folded
//! in-notes: exactly passed/abstained/unevaluated, no gate configured
//! reports NOTHING, non-finite confidence is its own state) +
//! `budget-room-from-constructed-artifact-not-configured-cap`
//! (suggestion-only: `max_len - head_max_len` is not a safe figure in
//! either direction — per-option token floors grow the built head past
//! its cap past ~cap/4 options (77→319, 100→411 vs the 320 cap) so the
//! cap-sized state TRUNCATES, and the small question wastes room — size
//! from the constructed head; the `len_derived` genus's budget face) — the
//! laya 0.5.0-surface re-distill (NandhaKishorM/laya @ `416dd9ed` — 2
//! commits past the v0.5.0 tag; Research 425's "0.4.35" label corrected
//! at T0; Apache-2.0, clone read at the pin 2026-11-20, T0 two reader
//! subagents, 25 direct quotes byte-verified, 8 record corrections
//! carried into the notes) + the batch's sec half (R8 + R9 rules, R4 +
//! R10 rider faces) in `src/domains/sec/corpus.rs`, same commit; honest
//! T0 drop: R7 unicode-parity (thin — the standalone fixture cannot pull
//! the parity crate, `entries_29`'s fixture carries the second instance);
//! the TileLang/graph/tokenizer/LRU KILLs stay dedup evidence in
//! Research 425's table; Plan 390, `entries_87`) — prior: 369 entries
//! across 15 categories as of Batch 372 (+4: concurrency ×3 —
//! `closed-channel-select-arm-gate` (suggestion-only, the tokio select
//! arm-lifecycle law: a closed channel is ALWAYS READY and an ungated arm
//! spins the loop — gate with the state bool/Option-take, the close kept
//! as a once-and-done signal) + `inline-actor-futures-pool-not-spawn-per-
//! actor` (suggestion-only, the `FuturesUnordered` pool law — respawn-on-
//! input replaces keep-alive tasks, memory released at idle, the
//! synchronous final recheck makes the exit race two-outcome; carries the
//! no-yield-idle-recheck rider + the recv-one-then-try-recv-drain face
//! completing the wake-economics triangle) + `defer-deferrable-inputs-
//! while-work-in-flight` (suggestion-only, input CLASS decides: priority
//! interrupts, synthetic events defer behind the in-flight call or its
//! real result is dropped stale) — and allocation ×1 `streamed-chunk-
//! tail-coalesce-kind-gated` (the BENCHABLE GOAT lead: same-kind streamed
//! chunks extend the tail entry (`last_mut` + `push_str`), other kinds
//! push; per-chunk String+slot collapses into one amortized-growth buffer
//! per kind-run, assembled text bit-identical; pre-registered alloc-axis
//! bars, time never-slower) + 2 count-neutral FACES (the
//! cancel-sender-registration face on `oneshot-response-send-unwrap-
//! panics` ``entries_06`` — register the oneshot SENDER before spawning the
//! cancellable task so no cancel lands in the spawn window; the
//! stopped-thread admission face on `reject-plan-runs-before-setup-with-
//! outliving-side-effects` ``entries_44`` — the router's admission-before-
//! spawn with the fail-open-on-store-error disclosure, the rule firing at
//! home) — hydro-project/infinity @ `1abc6fcff` Apache-2.0, clone read at
//! the pin, T0 2026-11-18, quotes byte-verified; Plan 310 / Research 349,
//! `entries_86`) — prior: 365 entries across 15 categories as of Batch 371 (+1: allocation — `hex-encode-lut-two-chars-not-format-per-byte` (the BENCHABLE GOAT lead: `format!("{b:02x}")` per byte = one String + formatting machinery PER BYTE in a hot id path — a const `HEX_LUT: [u8; 16]` writes two ASCII bytes per byte, byte-identical by definition, zero loop allocations; pre-registered Pareto bars 1K/16K/262K + allocs 17→1-class, the validator cell at the cargo window; upstream colbymchenry/codegraph @ `cc17b69a` MIT, re-pinned at T0 — the tip moved 62 commits past the verdict pin, quotes re-verified at the NEW pin; Plan 385 / Research 418, `entries_85`)) — prior: 364 entries across 15 categories as of Batch 369 (+6: measurement-honesty ×6 — `token-count-from-authoritative-counter-not-stream-chunks` (the A− LEAD: the measurement UNIT comes from the authority that owns it — the server's usage-stats frame or the real tokenizer; delivery increments under-count exactly when payloads PACK (specdec emits several tokens per SSE chunk), and word→token folklore mis-sizes at the vocabulary's tails ("Random word" documents were ~3.5 tokens per word, not ~1.3–1.9, so nominal "32K/128K" cells were really 58K/232K)) + `degenerate-output-invalidates-throughput-claim` (repeated word 8-gram share > 0.5 over a > 50-gram floor + failed requests + device-busy asserted beside any rate — the 117 tok/s "record" was a numbered list in a loop; the RUNTIME output-quality axis, distinct from the compile-time absent-work family) + `gpu-residency-summed-beyond-process-and-cgroup-accounting` (unified-memory footprint = cgroup anon + per-fd `drm-resident-*` DEDUPLICATED by `drm-client-id` — the dedup load-bearing, shared buffers count once; `MemAvailable` read 14 vs 29.4 GiB real; adjacent-DISTINCT from `macos-pressure-reads-footprint-not-rss` in-rule both directions) + `specdec-composite-decomposed-into-per-step-time-and-accepted-length` (tok/s = accepted ÷ `step_time` — the composite DERIVED never the judge; higher acceptance ran 11–14% slower at 3.26 vs 2.85; adjudicated vs `alloc-proxy-inversion-work-ratio-caveat` + the B177 A/A rule in-rule) + `unique-prompts-defeat-prefix-cache-and-cold-warm-reported-separately` (unique per-run heads defeat the prefix cache; cold and warm (cache-hit) reported separately — never a cache-hit prefill published as prefill; the decode-side fixed-panel carve-out carried) + `work-removed-build-is-not-a-valid-lower-bound` (a debug build skipping dequantization changes codegen — an arm that does LESS work measures a DIFFERENT program; executed-work census equal before any bound; the graph-off breakdown clause carried)) — ALL suggestion-only `NotBenchable` `bench_spec: None` (the metric-mismatch class) + 3 count-neutral FACES (F1 the local-drift half + F3 the warmup-discard half onto `wall-clock-ungated-shared-ci-noise-floor` `entries_79` — one host two riders; F2 the input-pinning half onto `aa-control-prices-the-fidelity-instrument` `entries_08`) — sybil-solutions/inference-optimisation-skill @ `fda968e7` MIT, re-verified STILL the tip at the batch window (re-cloned 2026-11-18, HEAD == origin/main == the pin), quotes byte-verified at the pin; Plan 384 / Research 417, `entries_84`; prior: 358 entries across 15 categories as of Batch 368 (+2: `restore-via-cow-clone-not-copy` (io, the BENCHABLE GOAT lead — capability-gated clone-first restore ladder, the attempt-is-the-probe policy, per-strategy ladders, the exclusive-carrier hardlink gate with the mtime-stamp coupling clause #794, loud-not-fatal fallbacks, the tiny-file typed bail) + `singleflight-identical-work-per-content-key` (concurrency, NotBenchable-by-domain — insert-if-absent elects one leader, bounded typed `AtCapacity` degradation, deadline-bounded join, GaveUp-miss-never-second-writer, election-after-failure, Drop-safety on panic, wake-hint-≠-committed-truth) + 3 count-neutral FACES folded onto existing hosts: R3 key-normalization onto `kernel_opt`'s `compiled-handle-direct-launch-key-completeness` (the EXCLUDE axis vs its INCLUDE axis), R4 hit-metric cost-weighting onto `latency-histogram-split-on-structural-populations`, R5 wrapper-chain classify-or-refuse onto `pending-claim-registry-take-consumes-drop-clears`) — kunobi-ninja/kache @ `da717cb9` Apache-2.0, re-verified STILL the tip at the batch window, quotes byte-verified at the pin; Plan 382 / Research 414, `entries_83`; prior: 356 entries as of Batch 367 (+3: measurement-honesty ×3 — `eval-window-state-restore-roundtrip-detection` (the LEAD: a scored subject must not be moved away for a measurement and restored after it — the ring-sample detector algebra, THRESHOLD×typical + the load-bearing absolute floor, SEEN/BACK templates, isolation both sides, the informational-jump carve-out, the not-detected list carried) + `capacity-gated-exact-undo-loud-degrade` (undo admitted by a byte budget; the skip LOUD and typed; degrade to report-not-undo; in-place restore; the out-of-snapshot regime condition) + `self-caused-wait-excluded-from-rate-estimate` (consult pauses subtracted before a per-unit rate; median-of-window; the falsifiers carried)) — all suggestion-only `NotBenchable` `bench_spec: None` (the metric-mismatch class); xingjian-bai/opal @ `97762859` MIT, re-verified STILL the tip at the batch window (the `misc/` → `opal/misc/` path move disclosed, quotes byte-verified at the new path); Plan 381 / Research 413, `entries_82`;
//! 347 entries across 15 categories as of Batch 364 (+5: io ×2 — `degree-gated-probe-with-doubling-retry` (the BENCHABLE GOAT lead: an anchored edge-property expansion reads the property's index once past the scan-vs-probe crossover at degree ≥ 64, and after a probe overflows at its entry budget W retries only at degree ≥ 2W — failed probes read ≤ ~2× the largest degree while a much larger hub still gets its probe, never a one-overflow-poisons-all watermark) + `derived-index-write-touches-only-changed-keys` (an unchanged re-put pays full LSM amplification — diff previous vs next, write only deltas; the unchanged merge is a read-only no-op preflight) — complexity ×1 `bfs-depth-epoch-marker-dedup` (the BENCHABLE co-lead: one u8 stamp array + the monotone depth marker deletes N per-level clears — one allocation, zero memsets) — measurement-honesty ×2 `spawn-blocking-queue-wait-split-from-compute` (the wrapper stamps queue-wait BEFORE the spawn, the closure stamps its own execution — a saturated pool presents contention as kernel slowness) + `latency-histogram-split-on-structural-populations` (split at the record site on the discriminator the code already holds, label-from-data-not-export, populations by structure, gap-not-guess, derived totals; carries the histogram family's folded faces) — the hydra-db/hydradb object-store-graph-db distill first tranche; the storage-transcription second tranche (candidates 9/10/11/3/5) DEFERRED to the follow-up batch, `count-before-fault-injection` an honest T0 drop (the cited `fault_store.rs` does not exist at the pin), candidate 14 adjudicated as the `consume_budget` rider on `adaptive-yield-consecutive-ready`, #6 adjudicated distinct both directions and deferred, the align-64 second instance riding `align-64-false-sharing`; `ELv2` transcription-only @ `9166374`; Plan 379 / Research 411, `entries_80`; PRIOR: 342 entries
//! across 15 categories as of Batch 363 (+4: measurement-honesty ×3 — `instruction-count-cache-blindness` (the icount gate's locality-blindness law — equal instructions, divergent access; adjudicated both ways vs the `kernel_opt` warming family + the `#143684` rider), `wall-clock-ungated-shared-ci-noise-floor` (wall-clock is CONTEXT never judge in shared CI; the noise floor derives from an empty-change baseline; carries the folded `ci-gate-policy-shape` composite: budgets + thresholds + min-share), `alloc-proxy-inversion-work-ratio-caveat` (alloc churn is a proxy — an alloc-only verdict inverts on lookup-structure trades) — and layout ×1 `async-wrapper-future-size-exponential-nesting` (a measuring wrapper holding the inner ≥2x per layer composes exponentially; the one-store Linear Future keeps it linear — the benchable lead, measured by the standalone preflight per the pre-registered fallback); the hotpath.rs CI-benchmarking blog (the FOURTH hotpath-family pass), `cpu-model-per-run-metadata` DROPPED (measurement infrastructure, not a fix-space); Plan 374 / Research 407, `entries_79`;
//! across 15 categories as of Batch 362 (+1: io —
//! `driver-pipeline-cache-sealed-adapter-keyed`, suggestion-NotBenchable,
//! the `ThreeRT` sealed driver pipeline cache: a compile-artifact cache whose
//! consumer is a DRIVER is sealed (magic + length + digest BEFORE the
//! payload), adapter-keyed, atomically installed by pid-suffixed rename,
//! hard-capped, no-op saves; Plan 373 / Research 406, `entries_78`,
//! meshy-dev/ThreeRT @ `0a190f83` MIT; PRIOR: 337 entries across 15
//! categories as of Batch 361 (+3: the polars staged-leads conversion
//! — `map-inplace-same-size-transmute` (the batch's GOAT lead, BENCHABLE
//! `ParetoDominant` 2/0/1 two-run stable) + `thread-local-codec-context-reuse`
//! and `batch-hash-probe-prefetch-two-pass`, + 1 count-neutral FACE on B244;
//!   Plan 372 / Research 405, `entries_77`, pola-rs/polars @ `5c36cdd75`
//!   MIT; the B361 landing MISSED this head (stale at 334) — repaired to
//!   measured truth here with the miss disclosed, the B341/B355 class);
//!   PRIOR: 334 entries across 15 categories as of Batch 360 (+2: caching +1
//!   `first-hit-flag-guards-aux-structure` — the batch's GOAT lead,
//!   BENCHABLE `ParetoDominant` 3/0/0 two-run stable + arithmetic +1
//!   `u128-funnel-shift-combine` — BENCHABLE measured Mixed two-run,
//!   landed correctness-first (the s=0 UB + the %64 periodicity) + 1
//!   count-neutral FACE on B244 (the char-count identity, `entries_30`);
//!   Plan 371 / Research 405, `entries_76`, pola-rs/polars @ `437948302`
//!   MIT; PRIOR: 332 entries across 15 categories as of Batch 359 (+5: io +2
//!   `named-outputs-lazy-handles-partial-decode` (BENCHABLE, the batch's
//!   GOAT lead) + `pack-store-gc-decides-by-recovered-index`, caching +3
//!   `derived-cache-throwaway-version-reset-recovery` +
//!   `persisted-interner-assignments-checkpoint-with-refering-values` +
//!   `scope-scoped-memo-release-idle-holds-no-decoded-state` — the FIRST
//!   persistent-incremental-computation family (salsa-shaped memoization
//!   made durable, 0 prior owners), one BENCHABLE + four suggestion-only
//!   NotBenchable-by-domain (Plan 370 / Research 403, `entries_75`;
//!   rust-glancer/ajika @ `70c1e26d` MIT OR Apache-2.0 + the handwritten
//!   persistent-incrementality blog, tip unmoved at T0); prior: 327 entries
//!   across 15 categories as of Batch 358 (+5: layout +1
//!   `one-program-many-functions-accelerator-service-memory`, measurement +1
//!   `ane-split-calibration-fit-bandwidth-interference-term`, caching +1
//!   `accelerator-lost-breaker-forgets-calibration`, concurrency +1
//!   `writeclass-share-partition-inflight-writes`, thermal +1
//!   `spin-keep-awake-checked-capability-degrade-loud` — ALL suggestion-only
//!   NotBenchable-by-domain: the splash lane-B ANE/host residue staged since
//!   2026-10-28 whose release-set-binary pin-block lifted under the B355
//!   precedent (Plan 369 / Research 345 lane B, `entries_74`; incoai/splash @
//!   `cabbad27` Apache-2.0, T0 re-verified at the pin); prior: 322 entries
//!   across 15 categories as of Batch 355 (+4: layout +1
//!   `co-lifecycle-rows-pack-one-entry-strided-views` (BENCHABLE, the batch
//!   lead), concurrency +1 `logical-free-immediate-physical-reuse-waits-settle`,
//!   measurement +1 `joint-demand-admission-single-pool-free-bytes-logs-only`,
//!   caching +1 `fixed-ratio-pool-partition-strands-demand` — the sglang
//!   unified-memory distill (Plan 365 / Research 399, `entries_73`);
//!   prior: 318 entries across 15 categories as of Batch 356 (+4: allocation +2
//!   `mem-take-field-checkout-empty-window` + `clone-before-mutating-loop-borrow-appeasement`,
//!   concurrency +1 `thread-spawn-per-call-pool-reuse` (BENCHABLE, the
//!   batch lead), layout +1 `dense-id-domain-hashmap-to-slot-array`
//!   (BENCHABLE) — the r/rust AI borrow-checker-appeasement case study
//!   (Plan 366 / Research 400, `entries_72`; post-only source,
//!   decision-content-only transcription; +1 count-neutral rider face on
//!   `bounded-batch-buffer-pool`, `entries_06` — the cross-thread
//!   return-ring enforcement form; the batch's R4
//!   `cross-thread-buffer-return-ring` DROPPED at authoring on that
//!   adjudication, the drop recorded in the `entries_72` header);
//!   prior: Batches 350–354 added zero `rust_perf` rules (`kernel_opt`/sec
//!   lanes); prior: 314 entries across 15 categories as of Batch 349 (+2: arithmetic +1
//!   `deferred-integer-lane-pooling-per-row-exponent`, complexity +1
//!   `incremental-prefix-hash-wordpiece-scan` — the encoders distill
//!   (Plan 360 / Research 393, `entries_71` — `flowercomputers/encoders` @
//!   `d46c90e45f`; +1 count-neutral rider face on `ascii-run-swar-block-skip`,
//!   `entries_29` — the pretokenizer stage-fusion face, its atoms owned);
//!   prior: 312 entries across 15 categories as of Batch 345 (+5: two
//!   measurement-honesty (`benchmark-spread-above-threshold-reports-unstable`,
//!   `macos-pressure-reads-footprint-not-rss`), one concurrency
//!   (`slow-consumer-latest-value-single-slot`, the tokio family's latest-wins
//!   coalescing axis), two io (`untrusted-download-verify-then-atomic-install`,
//!   `ui-event-stream-sampled-gate-terminal-forward`); the `LocalSR` distill
//!   (Plan 357 / Research 389, `entries_70` — `HerRei/local-upscale` @
//!   `cf6f8b55`); prior: 307 at Batch 343 (+2: caching —
//!   `raw-bytes-with-hit-backfill-once` +
//!   `vanished-entry-tolerant-eviction-panic-else`, the sccache cache-layer
//!   RE-distill (Plan 355 / Research 387, `entries_69` — the tiered-hit
//!   backfill family, the files B324 did not mine); prior: 300 entries across
//!   14 categories as of Batch 332 (+2: dispatch —
//!   `byte-flag-table-masked-run-scan` + `token-batch-cursor-handover`, the
//!   blazing-smtlib distill (Plan 340 / Research 370); prior: 298 at Batch 331
//!   (+1: concurrency —
//!   `batch-retry-ladder-classifies-failure-before-permanent-state`, the
//!   vectorize-io/hindsight round-2 pool (Plan 339 / Research 368 + addendum);
//!   prior: 297 at Batch 330 (+1: concurrency —
//!   `fanout-first-error-leaves-siblings-running`, the vectorize-io/hindsight
//!   distill (Plan 338 / Research 368, `entries_63`); prior: 296 at Batch 329
//!   (+2: dispatch +1
//!   `event-damage-map-selective-partition-skip-with-consumer-hints` +
//!   concurrency +1 `online-cost-fit-thread-ladder-reopen-hysteresis`, the
//!   tembo/voxl distill (Plan 337 / Research 367, `entries_61` + `entries_62`);
//!   prior: 294 at Batch 326 (+1: layout —
//!   `adaptive-sparse-blocked-table-encoding`, the rust-lang/rust #164484
//!   distill (Plan 330 / Research 363, `entries_60`); prior: 293 at Batch 327
//!   (+1: concurrency — `batch-reserve-monotonic-counters-offload-bulk`, the
//!   firezone/sanstun distill (Plan 332 / Research 364, `entries_59`)); prior:
//!   292 at Batch 324 (+3: io — the sccache distill (Plan 328 / Research 362,
//!   `entries_58`); prior: 289 at Batch 318 (+2: concurrency
//!   +1 `generation-counter-stale-timer-invalidation` + io +1
//!   `exclusive-mkdir-temp-resource-reservation`, `entries_56` -- the
//!   impeccable io stretch-tier remainder (plan 316's `- [-]` rows),
//!   Plan 318 / Research 356, upstream pbakaus/impeccable @
//!   `02523aec3e4c4580102d996d1b6a71fbe062e03f`, Apache-2.0, both ANNOTATED
//!   `NotBenchable` `bench_spec` `None`) on the prior state: Batch 316
//!   (+5: io +4,
//!   concurrency +1, `entries_55` -- the impeccable io/process robustness
//!   pool, Plan 316 / Research 356, upstream pbakaus/impeccable @
//!   `02523aec3e4c4580102d996d1b6a71fbe062e03f`, Apache-2.0, all ANNOTATED
//!   `NotBenchable` `bench_spec` `None` + ONE count-neutral rider face: the
//!   box-filter area-average face on `prefix-sum-2d` (`entries_01`, the
//!   same 2D-window-sum family -- the source's resize is area-averaging
//!   down, bilinear up)) -- prior: Batch 308 (+2: caching +2, `entries_54`
//!   -- the 10-29b staged serving pool + `rust_perf` row: the cross-tier
//!   LRU-recency law + the refusal-quarantine verdict law, Plan 313 /
//!   Research 352) -- prior: Batch 305 (+3: concurrency +2,
//!   allocation +1, `entries_53` -- the bbtree ordered-structure-internals
//!   distill COMPLETION, Plan 289 / Research 322: `batch-miss-interleave-tiny-executor`
//!   (concurrency, BENCHABLE latency bar — N independent dependent-chain
//!   lookups interleaved through a no-alloc bit-mask round-robin executor,
//!   one chain's miss overlaps the other lanes' work; 10.7-11.3x measured on
//!   the landing box) + `seqlock-copy-read-unlatched` (concurrency, ANNOTATED
//!   `NotBenchable` — a `Copy` value under optimistic concurrency is read by
//!   copy-then-version-check, never by taking the shared latch; sound ONLY
//!   for Copy values) + `page-self-aligned-hot-node` (allocation, ANNOTATED
//!   `NotBenchable` — hot >=512 B nodes (`>=512 B` hot floor) sized to
//!   power-of-two page multiples,
//!   self-aligned: one TLB entry, the prefetcher streams the node; the
//!   source's own 1 KB sweep is the measured basis, bigger is not better);
//!   Plus the two rider faces the partial landing promised: the compile-time
//!   hand-specialization face (dtolnay typeid trick) folded as a citation on
//!   the `entries_52` window rule, the D28 kinship cite on
//!   `loop-invariant-dispatch-resolution-hoist` (`entries_48`) — upstream
//!   XiangpengHao/bbtree @ `8adae97a`) — prior: Batch 298 (+1: caching,
//!   `entries_52` — the bbtree ordered-structure-internals distill, Plan 289 /
//!   Research 322: `order-preserving-inline-key-encoding` (the fences-route,
//!   windows-rank law); the batch's SECOND candidate
//!   `count-based-simd-sorted-slot-search` DROPPED AT MEASUREMENT —
//!   `ParetoDominated` 0/4/1 on the `PerfBenchValidator` + a standalone large-n
//!   probe (the O(n) count never recovers; the negative lives in the
//!   `entries_52` header), upstream XiangpengHao/bbtree @ `8adae97a`) — prior:
//!   Batch 288 (+1: complexity, `entries_51`
//!   — the grammar rejection recursion-to-explicit-stack law, upstream llama.cpp
//! #31153 @ `48c9f08b7`, Research 327) — prior: Batch 284 (+2: measurement + caching, `entries_50` — the burn/cubek autotune-family laws: `timed-zero-refuses-round-stop` + `tune-cache-keyed-by-spelled-variant-names`, Research 321; +1 NEW category: measurement, the instrument-validity family) — prior: Batch 283 (+1: caching, `entries_49`
//! — the certifying-identity-token revalidation skip, `PrismML` #393) — prior:
//! Batch 282 (+3: arithmetic, dispatch,
//! iterators, `entries_48` — the `PerfR` C-to-Rust translation classes, arXiv
//! 2610.23044v1) — prior: Batch 274 (+1: allocation, `entries_47`) — prior: Batch 271 (2026-10-21,
//! Plan 275 / Research 307: +12 — the splash-wave SECOND-TIER serving pool
//! (incoai/splash, the B268/B270 staged second tier, Apache-2.0, author Jian
//! Chen). Allocation +3: `resume-admission-sized-to-per-command-window-not-suspended-peak`
//! (@ fa63d97f8956113b067dfdce46caf1fcd22213e1 + rider face
//! 593f2a6d7427382a88a474a6a27c6dcc61b7415e, the anchor-bound output face),
//! `phase-scoped-staging-released-at-successor-reservation-when-plan-budgets-max`
//! (@ 88d0e57ee3a37305a895197538554ba9f3ea83d8),
//! `derived-reservation-taken-once-after-admission-settles`
//! (@ 81ae003e18d9362f6adf4131cf88a17a17803f65) — `entries_43`.
//! Dispatch +3: `size-class-keyed-reader-cap-bimodal-reads`
//! (@ 4d1799564d2ff9092a7963b914b9fc86f20fd640),
//! `fixed-read-command-runs-alone-sized-by-its-own-reads`
//! (@ 68b9e7069df0a64c2ad95cc322f4d293f4d0ce53),
//! `reject-plan-runs-before-setup-with-outliving-side-effects`
//! (@ dab88419a70128eaa9d61c1c05d866cef7fec1f6) — `entries_44`.
//! Dispatch +2: `admission-tests-the-bound-the-admitted-mode-serves`
//! (@ 5ea4043fbecf7612a9b0066e7f9c10481eae4e1b + enabler
//! 82b93c5f32a39865ac945a507134f3ab01b59d92),
//! `in-use-state-retry-under-serving-mark-keyed-on-refusal-cause`
//! (@ b7844dcf745909fb5caf79f82dd985d64041393b); concurrency +1:
//! `one-event-per-writer-consumer-waits-on-the-side-it-needs`
//! (@ e2c0af27e8cb31ffd5990fac001b111e0894da93) — `entries_45`.
//! Concurrency +1: `finished-command-copy-leaves-at-once-slot-returns-at-last-reader`
//! (@ 91d4ddb8d8125eb89aac12762b2c8bcf727fd7e3); complexity +2:
//! `part-cost-measured-by-planning-ablation-not-component-sum`
//! (@ ed1092f8631e579e09906805b9dd4544ebf327a4),
//! `plan-input-precomputed-per-output-variant-bounded-convergence`
//! (@ 2f5fe8dd3d4cbd986812beee4652f4d4e0f2d765) — `entries_46`.
//! ALL ANNOTATED `NotBenchable` + 4 count-neutral rider faces (the
//! anchor-bound output face on slice A's own rule 1; the spill-tier
//! victim-exclusion face @ 253506f393b17c9253e0a105f479908c7a3d15d7 and the
//! durable-label-at-reclassification face @ 4fc7465e85648402bbe8d2db5d8da8e2bb443841
//! on `restore-point-chain-copies-keyed-on-disk-state-count`, `entries_39`;
//! the task-scoped-read-buffer face @ 4d1799564d2ff9092a7963b914b9fc86f20fd640
//! on `reuse-allocation-clear`, `entries_02`). Drops at the T0 re-read:
//! 6fcd9b1 (error-copy), 25502fd (DRY, 'Effect: none'), 7e51fcb (error-copy).
//! Prior state: 254 entries as of Batch 270
//! (2026-10-21, Plan 274 /
//! Research 306: +12 — the splash-wave serving pool (incoai/splash, the
//! Batch-268 staged leads, Apache-2.0): `restore-point-chain-copies-keyed-on-disk-state-count`
//! (caching) + `persistent-cache-teardown-needs-second-witness` (caching) +
//! `hot-slot-recycler-flat-tables-zero-alloc-claims` (caching) +
//! `cache-share-capped-at-measured-distinct-working-set` (caching) +
//! `cache-reuse-assertion-gated-on-eviction-counter` (caching) +
//! `publication-takes-over-condemned-cache-entry` (caching) +
//! `reclaim-progress-keyed-on-refused-resource-returned` (allocation) +
//! `refusal-wait-keyed-on-shortfall-returning-transfer` (concurrency) +
//! `watchdog-deadline-moves-on-command-progress` (dispatch) +
//! `page-miss-blocks-one-ranged-read-scatter` (io) +
//! `tier-write-defers-to-urgent-reads-except-a-read-behind-it` (io) +
//! `constrained-unconstrained-lanes-one-decode-command` (dispatch, the f52d1ad
//! grade LAND verdict — -23.7%/-34.0% time/token source-reported), `entries_39`-42
//! (four authoring slices), ALL ANNOTATED `NotBenchable` + 4 count-neutral rider
//! faces (3 on this batch's own rules, 1 on `discretionary-cache-growth-keys-on-spare-not-available`).
//! Prior state: 242 entries as of Batch 266 (2026-10-21, Plan 270 /
//! Research 302: +1 complexity — `isop-cover-from-decision-diagram-not-path-
//! simplification`, the decision-diagram family seed from astral-sh/uv PR
//! #22651; BENCHABLE with a Pareto verdict; +2 count-neutral rider faces in
//! its `context_notes`). Prior state: 241 entries as of Batch 257 (2026-10-20,
//! Plan 261 /
//! Research 293: +6 — the `TensorFold` staged remainder (the B256 read agents'
//! B+ pool at the same pin `d1018b31`): `first-message-sized-to-smallest-job`
//! (dispatch, @ `10ff8779`) + `draft-cost-timed-at-served-widths-not-extrapolated`
//! (dispatch, @ `abb860c5`) + `checkpoint-reads-skip-page-cache-with-refusal-fallback`
//! (io, @ `221c2b5d`+`6bb9daac`) + `reserve-stream-caches-at-admission-warm-request-paths-at-load`
//! (allocation, @ `84c58d3f` sibling) + `cache-budget-first-sessions-take-remainder-never-reshrink`
//! (allocation, @ `406b2090`) + `kept-prompt-states-pinned-host-cache-budget`
//! (caching, @ `a739444c`), ALL ANNOTATED `NotBenchable`; Batch 256 (2026-10-19, Plan 260 /
//! Research 291: +1 caching — `slru-probation-protected-promote-on-second-touch`,
//! the llama.cpp `MoE` host-cache law @ `33d6135c` #30637 — a recency cache of
//! EXPENSIVE entries runs a 50/50 SLRU, not one plain LRU list: first touch
//! = probation, second touch promotes (protected capped `n_slots/2`, overflow
//! demotes the protected-LRU head), victims scan probation-head-first then
//! protected while the request-scoped seen-set pins the current request's
//! own selections, hits promote BEFORE victims are chosen, and the no-victim
//! case is a loud impossibility terminal; `NotBenchable` — the upload-traffic
//! win metric, the B136 decision-content class; the module header was stale
//! at 230 through Batch 250 slice 1's +1 — repaired with this batch's
//! landing).
//!
//! 231 entries across 13 categories as of Batch 250 slice 1 (2026-10-18,
//! Plan 254 / Research 285: +1 simd —
//! `avx2-tiled-accumulator-butterfly-epilogue`, the llama.cpp envelope
//! pool's hadd butterfly @ `3dbcb7f` #30296 — the header paragraph above
//! was not updated at that landing; this paragraph records it). Prior:
//! 230 entries across 13 categories as of Batch 248 (2026-10-16, Plan 252 /
//! Research 280: the staged simdutf + unicode-normalization conversion —
//! minimal-perfect-hash-static-lookup, flat-pool-start-len-static-rows,
//! dense-subdomain-arithmetic-before-table-lookup,
//! fanout-transform-emit-callback-not-vec, inline-buffer-index-shift-over-drain,
//! shift-mask-adjacency-check — deferred-error-mask-block-check DROPPED at
//! measurement, the negative lives in Research 280; was 224 at Batch 246, Plan 250 /
//! Research 278 — the prism fork delta: +1 caching, the serving state-cache
//! family's FORK face — `seq-fork-carries-pending-rollback-record` (a
//! sequence-fork carries PENDING mutation records, not just committed
//! state: the `rs_idx` deferred rollback travels with the copy; for
//! snapshot-plane state the copy takes the plane the rollback points to,
//! never the live plane; planes counted `n_stream*(1+n_rs_seq`) in `size_t`
//! arithmetic) — `NotBenchable` annotated; caching 15 → 16; categories
//! UNCHANGED 13.
//! 223 entries across 13 categories as of Batch 245 (2026-10-16, Plan 248 /
//! Research 277 — the Batch-244 DEFER LIST conversion, +6 (3 benchable + 3
//! NotBenchable-annotated) + 1 count-neutral rider + 1 defer confirmed, from
//! the same three Batch-244 sources re-read at their release pins:
//! `self-loop-state-memchr-skip` (dispatch, the dfa/accel.rs self-loop law:
//! one memchr over the ≤3 exit bytes replaces N state steps — with the
//! common-byte admission refusal) + `pair-probe-confirm-fused` (simd, the
//! generic packedpair fused AND: two offsets, one candidate mask, ~p₁·p₂
//! false positives) + `finder-hoist-reuse` (caching, ONE law in two repos —
//! memmem + bstr Finder construction amortized across haystacks) +
//! `canonical-set-guarded-rebuild` (complexity, the invariant-guarded
//! normalize — premise-corrected: the guard is canonicalize/folded/union,
//! push is sort-free at this pin) + `nonmax-sentinel-option-niche` (layout,
//! the Option niche via the `isize::MAX-provable` sentinel — payoff RELABELED
//! memory-first) + `match-branch-cold-confirm` (dispatch, the #[cold]
//! placement law — benchmark-cited positive on the rabinkarp confirm,
//! measured wash on tiny helpers; suggest-only). The rider: the CHAR face on
//! `byte-find-position-to-memchr` (bstr `find_char` encode-once). DEFER
//! confirmed: `align-probe-overlap-tail` (align half source-silent, tail
//! thin). The staged 8 leads convert 6 + rider + defer — zero dropped.
//!
//! 217 entries across 13 categories as of Batch 244 (2026-10-16, Plan 247 /
//! Research 276 — the text/unicode family's follow-up, the byte-scan/search
//! mechanism batch, +10 — ALL benchable + annotated — from three sources read
//! at release pins: `rust-lang/regex` @ `regex-automata-0.4.18`,
//! `BurntSushi/memchr` @ `2.8.3`, `BurntSushi/bstr` @ `1.13.1`:
//! `byte-class-equivalence-table-shrink` (layout, the regex byte-class law:
//! collapse the key space to equivalence classes before the table —
//! states×256 → states×classes, cache-resident) +
//! `prefilter-choice-shape-ladder` (dispatch, cheapest-first accelerator
//! selection with the empty-set/empty-string refusals) +
//! `alternation-prefix-collapse-at-build` (complexity, the common-prefix
//! collapse + preference-trie shadowing + truncation ladder) +
//! `byte-rank-select-rarest-probe` (caching, the merged regex-syntax `rank()`
//! + memchr Pair law — rarest-byte probe + the rank-250 poison refusal) +
//!   `prefilter-skip-density-demotion` (dispatch, the `PrefilterState`
//!   feedback-control law — track skip density, latch inert, sentinel 0) +
//!   `iter-count-bulk-specialization` (iterators, the `Iterator::count` override
//!   with a bulk mask-popcount sweep) + `mod64-byte-membership-skip` (caching,
//!   the Two-Way `ApproximateByteSet` — the Boyer–Moore shift for bytes absent
//!   from the needle) + `byteset-cardinality-dispatch` (dispatch, route
//!   find-first-of by set cardinality — memchrN for 1–3, 256-entry stack table
//!   for ≥4) + `utf8-fast-lane-cold-diagnostics` (dispatch, validate bare and
//!   recompute diagnostics windowed on failure) +
//!   `bufread-scan-in-buffer-scratch-fragment` (io, the zero-copy `fill_buf`
//!   drain + one reused scratch).
//!
//! 207 entries across 13 categories as of Batch 243 (2026-10-16, Plan 245 /
//! Research 275 — the text/unicode processing family seed, the corpus's
//! founding member of that family, from Hugging Face's Tokenmaxxing-BERT
//! work: +2 — `ascii-run-swar-block-skip` (simd, tokenizers @ `5b5a3fcc`
//! `ascii_fastpath.rs`: the high-bit-gather block mask skips class-pure ASCII
//! runs wholesale — never decoded, looked up, or copied; the source's 16-byte
//! `wide::u8x16::to_bitmask()` form, the u64 SWAR mask as the portable
//! spelling) + `range-table-page-memoization` (caching,
//! `character_cache.rs`: lazy per-page predicate memoization, 256 answers
//! per page built on first touch — one read replaces the ~11-branch binary
//! search over the huge dense code-point domain). Both BENCHABLE + annotated.
//! A third lead (`transform-borrow-until-first-change`, allocation,
//! `rewriter.rs`) was authored, benched, and DROPPED HONESTLY:
//! `ParetoDominated` 0/3/0 twice — the find phase cannot be shared with the
//! caller in a synthetic; the negative rides Research 275. Prior —
//! 205 entries as of Batch 241 (2026-10-15, Plan 243 / Research 273 — the serving slot-state cache pair from the llama.cpp envelope delta `47f5a64ae → 620d2225`: +2 caching —
//! `reuse-admission-threshold-must-equal-window-semantics` (#30580) +
//! `empty-slot-first-victim-order-save-before-overwrite` (#30567), plus the
//! count-neutral draft-state rider on `entries_27` P65 (#30574). Prior —
//! Batch 239 (2026-10-15, Plan 241 /
//! Research 270 — the serving state-cache pair from the llama.cpp envelope
//! delta `843e7dcc → e467e5b5e5ba`: +2 caching —
//! `partial-state-serialization-honors-rollback-contract-at-leaf-cache`
//! (#30514: partial = what rollback cannot undo; the flag honored AT THE
//! LEAF cache keyed on `swa_type`, wrappers delegate; the size-monotonicity
//! invariant) + `cache-write-admission-requires-restoring-consumer`
//! (#30498: `is_stateless` kinds never write, both save paths share the one
//! predicate home; decision models default-off with `cache_ram_explicit`
//! opt-in) — both `NotBenchable` annotated; annotated 147 → 149, caching 8
//! → 10) on the Batch 237 base (2026-10-15, Plan 239 —
//! the P58–P61 conversion set: +3 `rust_perf` rules — `f16-to-f32-accumulator-lut-breaks-conversion-serialization`
//! (simd, ggml-org/llama.cpp @ `685f7089` #30342+#30343: the F16C
//! FP16→FP32 intrinsic lowers to a vpinsrw into the live accumulator,
//! serializing the loop — the table breaks the false dependency;
//! per-direction) + `work-buffer-sized-by-execution-width-not-plan-tasks`
//! (concurrency, llama.cpp @ `5cdadfc3` #30454: the buffer is sized by the
//! width that executes, never the planner's task count) +
//! `discretionary-cache-growth-keys-on-spare-not-available` (io,
//! incoai/splash @ `ffc2d4be` #418: growth no request needs keys on SPARE
//! memory, never the OS available estimate; warning-pressure latch + paced
//! reclaim) — ALL THREE `NotBenchable` annotated; +1 count-neutral
//! `kernel_opt` rider (the autotune-cache HARDWARE-PATH axis, cubecl #1811
//! @ `5a4f5882`); annotated 144 → 147, `without_spec` 99 → 102; Batch 222
//! before it, 2026-10-10, Plan 216 /
//! Research 252 — the soroban wasm size pair from `stellar/rs-soroban-sdk` @
//! `0d72c4c9`: +2 `wasm-unwrap-panic-machinery-elimination` +
//! `linker-dce-custom-section-volatile-marker`, BOTH category `wasm`, BOTH
//! `NotBenchable` annotated (the size-axis domain reason; annotated 142 → 144,
//! `without_spec` 97 → 99, the wasm family 1 → 3); Batch 221 before it,
//! 2026-10-10, Plan 221 —
//! the rider-tier conversion set: +1 the bevy #25864 runtime-bool
//! conditional-guard rule, dispatch, `NotBenchable` annotated; the live
//! per-category counts are pinned by tests, never this
//! prose: the figures
//! here went stale repeatedly — 163 through the B182-era, before that
//! 145/92/53 through B172–B174, 183 through B211 — repaired here at B218
//! with the honest
//! label; the gated count tests + `cargo refine --corpus-stats` are the
//! live ledgers). The `NotBenchable` ledger was repaired by Batch 135 (the
//! pre-Batch-118 ledger said 25 while the gated test said 14; the Batch
//! 118–129 ds4 io annotations were never counted) and again by the 09-24
//! housekeeping pass
//! (8 external-runtime/size-class + 2
//! metric-mismatch (Issue
//! 014) + the x86-only prefetch annotation (Batch 85) + the bitflag size
//!      axis (Batch 86) + the workload-level read-coalescing annotation (Batch
//! 94) + the measurement-honesty axis itself (Batch 109 — a timing gate
//!     whose work folds away has no nonzero baseline to ratio) + the PLE-gather
//!     workload annotation (Batch 118) + the two build-integrity annotations
//!     and the A/B-design annotation (Batch 121 — resume provenance, write-
//!     verify-publish, one-variable A/B; correctness-of-provenance and
//!     experimental-design content, not speed) + the three vision-delta
//!     annotations (Batch 122 — template-governed emission, provisioning
//!     completeness, per-turn diagnostics; correctness-of-emission and
//!     test-honesty content, not speed) + the two upstream-surge annotations
//!     (Batch 123 — full-vector comparison integrity, tri-state fit
//!     classification; measurement-integrity and robustness content, not speed)
//!     plus the evaluation-design annotation (Batch 124 — matched controls,
//!     proxy-vs-endpoint, null-arm identity; experimental-design content, not
//!     speed) plus the oracle-contract annotation (Batch 125 — baseline-
//!     reproduction triage, compute-shape-matched oracles, consumed-outputs
//!     comparison; oracle-contract content, not speed) plus the three agent-
//!     context annotations (Batch 141 — measured reserve for a destructive
//!     rewrite, semantic truncation boundaries, pattern-bounded stream holdback;
//!     budget/boundary/stream discipline, not speed) plus the two Batch-143
//!     1x) plus the two Batch-143
//!     annotations (the log-only hot-path computation behind a level gate — its
//!     note carries the #143684 wall-time-vs-icount measurement-honesty rider;
//!     and the macro-emission build-time rule — upstream-measured compile-time
//!     content, no runtime A/B axis). Batch 173 (Plan 167) added the two serde
//!     zero-copy rules — allocation 26 → 28 (the corpus's first dedicated
//!     serde family; both benchable + annotated). Batch 172 (Plan 166) added
//!     the mezura quartet — simd 8 → 9, io 24 → 26, concurrency 20 → 21 (one
//!     measured GOAT lead + three `NotBenchable` decision-content rules). Batch
//!     174 (Plan 168) added the host-lock + flush-hoist pair — concurrency
//!     21 → 23 (one measured `ParetoDominant` + one `NotBenchable` deadlock
//!     class). Batch 179 (Plan 172 / Research 210) added the rsconstmap trio —
//!     layout 12 → 13, iterators 10 → 11, complexity 22 → 23 (three measured
//!     `ParetoDominant` benchable rules; the first `[dep: constmap]` external
//!     map-family entry). Batch 219 (Plan 215 slot 2 / Research 251, the
//!     `TensorFold` native-engine serving/timing pack) added nine `NotBenchable`
//!     annotated rules — complexity +2 (the cost-table hygiene pair), caching
//!     +3 (the prompt-cache pair + the fingerprint persistence), thermal +1
//!     (the corpus's THIRTEENTH category), dispatch +1, io +1, allocation +1.
//!     Batch 221 (Plan 221) added one `NotBenchable` annotated rule — dispatch
//!     +1 (the bevy #25864 runtime-bool conditional-guard rule: a runtime
//!     bool branching around a large inlinable body forces
//!     duplicate-or-deinline; the landed form hoists the branch into a
//!     conditional `Option<Guard>` tuple so the body compiles once).
//!
//! Batch 48 (idle-queue item 11, 2026-08-16) added the 8 online-search
//! candidates (perf-book std-types + iterators chapters): collect-append-to-
//! extend, hashset-insert-bool-return, unwrap-or-else-lazy, filter-count-to-
//! any, vec-macro-zero-fill, iter-copied-deref-map, filter-map-fuse,
//! vec-insert-front-deque. Batch 53 (idle-queue item 11, 2026-08-17) added
//! the 4 online-search candidates: powi-vs-powf, distance-sq-no-sqrt,
//! hashmap-with-capacity, soa-hot-field. Batch 59 (2026-08-18, the first
//! EXTERNAL-source distill via the `distill` skill) added
//! division-by-invariant-multiplication (libdivide via the
//! raygon-renderer/thermite Rust port). Batch 61 (idle-queue item 11,
//! 2026-08-18) added the 2 oxc-article rules: keyword-map-to-match +
//! usize-index-to-u32. Batch 62 (2026-08-19, Research 070 microGPT-C
//! distill) added the 2 CPU-SIMD rules: transposed-weight-register-gemv +
//! newton-refinement-vs-hardware-transcendental. Batch 64 (2026-08-19,
//! Research 072 — the ARM Neon / bounds-check online-search pool) added
//! loop-order-innermost-contiguous + debug-assert-length-hoist. Batch 66
//! (2026-08-19, Research 073 — the polars kernel-idiom distill) added
//! sparse-set-bit-iteration-tz-blsr + sortedness-check-branchless-accumulate.
//! Batch 67 (2026-08-19, Research 074 — the regex-automata distill) added
//! byte-find-position-to-memchr. Batch 68 (2026-08-19, Research 075 — the
//! tantivy utility-layer distill) added varint-compose-word-single-store
//! (+ the tz-blsr xor-clear anti-shape rider note). Batch 69 (2026-08-19,
//! Research 075 §Secondary — the T6 refutation) added
//! unaligned-word-load-from-bytes. Batch 65 (2026-08-22, Research 081 —
//! the hotpath.rs profiler distill) added the 2 contention rules:
//! align-64-false-sharing + channel-send-batching-unpark (both measured
//! `ParetoDominant`, both context-annotated — the 128B-line arch caveat +
//! the park-storm regime condition).
//!
//! Batch 83 (2026-08-28, Research 097 — the arXiv:2608.26368 SIMD
//! bit-slicing predicate distill) added bitplane-transpose-repeated-
//! predicate-scan: encode-once bit-plane transposition + zero-decompression
//! bitwise predicate evaluation for REPEATEDLY filtered integer columns
//! (the O'Neil-Quass bit-sliced index as a primary representation).
//!
//! Batch 85 (2026-08-28, Research 098 — the arXiv:2608.23841 cflow
//! "Pipeline-Native Transformers" distill) added weight-tile-consumption-
//! order (MEASURED `ParetoDominant` 1.32-1.56x growing with working set —
//! consumption-ordered tiles keep the x slice L1-resident per tile) +
//! software-prefetch-storage-bound (the honest annotation: SW prefetch on
//! a bandwidth-bound stream is useless-to-harmful — the source's prefetch
//! thread burned 48% of decode time; disabling it alone = 1.92x; the
//! aarch64 PRFM analog unmeasured — x86 source-cited only, proposer-less
//! by design).
//!
//! Batch 86 (2026-08-29, Research 100 — the Cloudflare 1.1.1.1 DNS-cache
//! memory distill) added serialize-once-byte-buffer-store (frozen records
//! as ONE length-prefixed byte buffer + offset table — 2 allocations
//! total regardless of record count; the insert-path malloc storm is the
//! cost), context-equal-field-elide (a stored field that equals the
//! enclosing context — the lookup key — becomes Option<Box<T>> None,
//! resolved at read; ~80% of the source's records elided), and
//! bitflag-pack-when-footprint-dominates (the stored-at-scale footprint
//! regime; cross-cites the `kernel_opt` hot-read inverse; measure `size_of`
//! before/after). Two doc riders: box-str-immutable generalizes to
//! Box<[T]> for any frozen T; box-large-enum-variant gains the honest
//! costs (size-class rounding, locality scatter, the rare variant pays
//! more).
//!
//! Batch 91 (2026-08-31, Research 106 — the Rustdoc filter-first distill,
//! noahlev.org "Making Rustdoc 33% faster" + rust-lang PRs 159623/159779/
//! 159854) added filter-before-expensive-transform (Rustdoc built the
//!         display representation for EVERY trait impl in the dependency graph,
//!         THEN filtered; the fix re-expresses the relevance predicate on the raw
//!         input and filters first — win ∝ discard-fraction × transform cost,
//!         IMPOSSIBLE when the predicate is not re-expressible on the input) and
//!         decision-projection-before-construction (the decision consumes only a
//!         cheap projection that is INVARIANT under an expensive canonicalization
//!         — the head of a type — so compute the projection on the raw input and
//!         pay the canonicalization only behind the decision).
//!
//! Batch 94 (2026-09-01, Research 110 — the oMLX PR #3260 SSD expert
//! streaming distill) added coalesce-nearby-reads-bounded-gap-cacheability-
//! gated to io: merge random-ish reads within a bounded byte gap into ONE
//! pread; the CACHEABILITY COUPLING is the decision content — the over-read
//! bytes are only free when the OS page cache absorbs them, so a direct/
//! no-cache descriptor coalesces with gap 0 (exactly-adjacent rows only).
//! The source's serving numbers are workload-level, no isolated corpus
//! bench — regime-annotated, suggestion-only.
//!
//! Batch 118 (2026-09-06, Research 142 / Plan 097 — the antirez/ds4 PR #991
//! PLE-gather distill) added parallel-disjoint-pread-hides-cold-page-latency
//! to io: N known DISJOINT byte ranges -> thread-parallel positional reads on
//! the shared fd + indexed writes (byte-identical by construction); the
//! LATENCY-OVERLAP axis is the decision content — cold page-ins paid serially
//! at queue depth one (~20x measured) vs warm-neutral; near-adjacent ranges
//! are the OPPOSITE regime (coalesce-nearby-reads). Suggestion-only.
//!
//! Batch 109 (2026-09-05, post-mining intake P10 — the katgpt-rs Issue 723
//! Class A2 measurement-honesty distill) added dead-result-timing-loop-
//! folded-under-lto to complexity: a timed loop whose work result is
//! discarded (`let _ = f()`) measures ZERO under rustc 1.98.1 + fat LTO —
//! the fold eliminates inlined-callee work EVEN THROUGH `black_box` inside
//! the callee (only a CALLER-side sink of per-iteration data survives);
//! the fix pattern is xorshift data-dependent work + `black_box(sink)` at
//! the consumer + a loud nonzero-baseline assert before any ratio. The
//! first rule on the measurement-honesty axis: the "buggy" arm is a
//! harness that passes its own timing gate while timing nothing.
//!
//! ## Bench specs (behind `rust_perf_bench`)
//!
//! Benchable rules carry an optional [`BenchSpec`] — a self-contained harness
//! embedding both buggy + fixed code inline + defining `make_input` /
//! `run_buggy` / `run_fixed` entry points. The bench validator generates a
//! temp bin crate from the spec + runs a timing loop at multiple sizes.
//!
//! Currently benchable (90/121):
//! - `o1-lookup` (Vec scan vs `HashMap` lookup — clear O(n) vs O(1))
//! - `bsearch-sorted-slice` (linear scan vs binary search — O(n) vs O(log n) on sorted data)
//! - `dedupe-hashset-vs-vec` (`Vec::contains` loop vs `HashSet` collect — O(n²) vs O(n))
//! - `entry-vs-contains-insert` (`contains_key+insert` vs entry API — merge `HashMap` lookups)
//! - `loop-fusion` (two iterator passes vs one fused loop — cache locality, merge loops)
//! - `prefix-sum-2d` (O(n) region scan vs O(1) prefix sum — boundary-vs-volume, grows with N)
//! - `swap-remove` (`Vec::remove` O(n) shift vs `Vec::swap_remove` O(1) swap — grows with N)
//! - `sort-unstable` (stable sort allocates vs `sort_unstable` in-place — no allocation + faster algo)
//! - `sort-by-key` (`sort_by` repeated closure vs `sort_by_key` single extraction — N vs N·log N)
//! - `vec-remove-front-to-vecdeque` (`Vec::remove(0`) O(n²) drain vs `VecDeque::pop_front` O(n) — grows with N²)
//! - `btreemap-sorted-iteration` (`HashMap` + sort per query vs `BTreeMap` natural order — O(n log n) vs O(n) per query)
//! - `static-str` (String alloc vs &'static str — allocation cost)
//! - `serialize-once-byte-buffer-store` (per-record store malloc storm → ONE length-prefixed buffer + offsets — insert path, Batch 86)
//! - `context-equal-field-elide` (unconditional owner field → Option elided at ~80% context-equal — alloc axis, Batch 86)
//! - `simd-chunk` (scalar vs chunked loop — vectorization at large N)
//! - `branchless-conditional` (if vs bool-as-usize multiply — vectorization + branch prediction)
//! - `bool-to-bitpack` (Vec<bool> count vs packed Vec<u64> POPCNT — data density)
//! - `chunks-exact` (chunks variable-last vs `chunks_exact` uniform — enables vectorization)
//! - `copy-from-slice` (index-loop copy vs `copy_from_slice` — SIMD + no bounds check)
//! - `mutex-to-atomic` (Mutex<u32> vs `AtomicU32` — lock/unlock overhead)
//! - `f32-counter-to-int` (f32 accumulator vs u64 — serial dep chain)
//! - `collect-avoidance` (.`collect()` intermediate vs chained iterator — allocation + double pass)
//! - `dyn-to-enum` (Box<dyn Trait> vs enum — vtable indirection + no inlining)
//! - `ok-or-else` (`ok_or(expensive()`) eager vs `ok_or_else(closure`) lazy — avoids unused error alloc)
//! - `precompute-table` (recompute vs const lookup table — **context-dependent**,
//!   see `context_notes`; not a release-mode win per Bench 013)
//! - `papaya-lockfree` (`RwLock` vs papaya lock-free — **context-dependent**,
//!   see `context_notes`; only a win under multi-threaded contention)
//! - `vec-with-capacity` (`Vec::new()` growth vs `Vec::with_capacity` — realloc cost)
//! - `format-concat-loop` (format! concat in loop vs `push_str` — O(n²) vs O(n))
//! - `fxhashmap` (std `HashMap` `SipHash` vs `FxHashMap` `FxHash` — hasher speed, 2-4×)
//! - `retain-inplace` (`filter().collect()` new Vec vs `retain()` in-place — ~1.5-2×)
//! - `mem-take` (clone+clear vs `mem::take` move — ~3×, avoids deep clone)
//! - `avoid-clone` (fn(data: Vec<T>) clone → fn(data: &[T]) borrow — ~1.3-3×)
//! - `box-str-immutable` (Vec<String> 3-word → Vec<Box<str>> 2-word — ~1.1-1.3×; B86 rider: generalizes to Box<[T]> for ANY frozen T)
//! - `reuse-allocation-clear` (alloc-per-call → clear-reuse scratch buffer — **Mixed**, see `context_notes`)
//! - `box-avoid` (Vec<Box<i64>> heap per elem → Vec<i64> stack values — ~10-35×)
//! - `smallvec-stack` (Vec<T> always heap → stack array for ≤8 typical — ~7-12×)
//! - `buffered-io` (`File::read` byte-by-byte → `BufReader` 8KB batched — ~97×)
//! - `bufwriter-batched` (`File::write` per-record → `BufWriter` batched — syscall amortization)
//! - `log-write-direct` (`push_str(&format`!(...)) temp alloc → write! direct — ~1.7×)
//! - `cow-conditional-alloc` (String always-alloc → Cow<str> borrow when no transform — N vs 0.1N allocations)
//! - `regex-hoist-lazylock` (`Regex::new` per call → static `LazyLock` — compile once, Issue 014 T2.1)
//! - `arc-str-payload` (per-recipient payload clone → Arc<str> handle clone — N×bytes → 1 alloc, Issue 014 T2.2)
//! - `collect-append-to-extend` (collect+append staging → extend — no intermediate Vec, Batch 48)
//! - `hashset-insert-bool-return` (contains+insert double lookup → insert's bool return — Batch 48)
//! - `unwrap-or-else-lazy` (`unwrap_or(eager`) → `unwrap_or_else(closure`) — Batch 48)
//! - `filter-count-to-any` (`filter(p).count()` > 0 full scan → any(p) short-circuit — Batch 48)
//! - `vec-macro-zero-fill` (`Vec::new+resize` memset → vec![0; n] calloc — Batch 48)
//! - `iter-copied-deref-map` (.map(|x| *x) → .`copied()` `TrustedLen` — Batch 48)
//! - `filter-map-fuse` (filter(p).map(f) → `filter_map` fused — Batch 48)
//! - `vec-insert-front-deque` (`Vec::insert(0`,_) O(n²) → `VecDeque::push_front` — Batch 48)
//! - `powi-vs-powf` (x.powf(2.0) libm call → x.powi(2) multiply — Batch 53)
//! - `distance-sq-no-sqrt` (sqrt-then-compare → squared compare — Batch 53)
//! - `hashmap-with-capacity` (`HashMap::new()` rehash ladder → `with_capacity(n`) — Batch 53)
//! - `soa-hot-field` (`AoS` strided single-field scan → `SoA` contiguous column — Batch 53)
//! - `division-by-invariant-multiplication` (hardware integer div by loop-invariant RUNTIME d → libdivide-style magic mulhi+shift — Batch 59, thermite distill)
//! - `keyword-map-to-match` (static-keyword `HashMap` dispatch → plain match on literals — LLVM length-switch, Batch 61)
//! - `usize-index-to-u32` (16B usize spans → 8B u32 spans — cache density under bandwidth-bound scans, Batch 61)
//! - `transposed-weight-register-gemv` (row-major per-row dot + horizontal reduce → transposed weights, per-input broadcast FMA into output accumulators — 1.18-6.08x `ParetoDominant`, Batch 62, microGPT-C distill; the win GROWS at large nin — the scalar accumulator's serial FP chain is the real cost, not the horizontal reduce)
//! - `newton-refinement-vs-hardware-transcendental` (Newton-refined recip/rsqrt (the GPU fast-math recipe) → hardware single-instruction `fdiv`/`fsqrt` on CPU — Mixed 1.01-1.09x M3 / `ParetoDominant` 1.64-1.66x x86 (re-gated), hardware never loses; Batch 62, annotated)
//! - `loop-order-innermost-contiguous` (i-j-k nested accumulation with a column-striding inner access → i-k-j reorder so the innermost varies the LAST index — 7.1-13.8x `ParetoDominant`, grows with n; Batch 64)
//! - `debug-assert-length-hoist` (`debug_assert!` mentioning `.len()` is erased in release, dropping the constraint bounds-check elision needed → `assert!` — Mixed regime-split 1.13x@1K / 0.67-0.71x@100K stable on aarch64 (x86 re-gate: 1.00x/0.92x, holds cross-arch); Batch 64, annotated)
//! - `sparse-set-bit-iteration-tz-blsr` (64-iteration set-bit scan → `trailing_zeros+BLSR`, popcount iterations — sparse-mask regime, Batch 66)
//! - `sortedness-check-branchless-accumulate` (early-exit sortedness validation → branchless `sorted &=` full scan, vectorizes — usually-sorted regime, Batch 66)
//! - `byte-find-position-to-memchr` (u8 slice iter().position byte scan → `memchr::memchr` SIMD block scan — position is NOT specialized in std, contains is; dep-gated, Batch 67)
//! - `varint-compose-word-single-store` (per-byte `write_all` varint loop → 5-threshold ladder + single `write_all` — MEASURED `ParetoDominated` on aarch64 AND x86 across writer regimes (the 4090-box re-gate: 0.40-0.50x there, HARDER): the honest-loser annotation stops the tantivy folk port; Batch 68)
//! - `unaligned-word-load-from-bytes` (shift/or byte-assembly word read → one unaligned `from_le_bytes` load — `ParetoDominant` cross-arch: u64 1.4-2.2x, u32 1.2-1.4x, both arches; the T6 defer refuted; Batch 69)
//! - `align-64-false-sharing` (adjacent 24 B per-thread atomic counter slots → `#[repr(align)]` to ARCH line granularity — `ParetoDominant` 4.7-9.4x at 2-12t, **1t = tie (honest)**; align(64) insufficient on 128B-line Apple Silicon (measured 1.16-2.44x of the win) — pad to the arch granularity or `CachePadded`; Batch 65)
//! - `channel-send-batching-unpark` (per-item MPSC sends to a parked `select!` receiver → per-64 batch flush via `mem::replace` — `ParetoDominant` 1.16-1.29x (pipeline-overlap honest margin; the source's 6.25x needs the park pair ON the critical path) + allocs 3232→1624; Batch 65)
//! - `swar-digit-chunk-parse` (per-digit decimal parse loop → SWAR 8-digit chunk fold, 3 multiplies per 8 digits + SWAR digit validation — the serial `val = val*10 + d` chain broken; regime: ≥8 digits win, <8 pay the guard (the source's own README); Batch 74, simd-json distill)
//! - `runtime-feature-detect-per-chunk` (CPU feature detection inside a per-chunk hot fn → resolve once via cached static / static cfg gate — the `std::detect` string resolution + detector read per call rivals small work units; Batch 74, simd-json distill)
//! - `runtime-int-exponent-powi` (runtime-integer-exponent `powf` libm call → `powi` binary exponentiation — log2(n) multiplies vs an opaque pow call; NOT bit-identical, rel-error-gated; Batch 77, lucebox rope distill)
//! - `bitplane-transpose-repeated-predicate-scan` (repeatedly filtered integer column → bit-plane transposition + bitwise predicate evaluation over the compressed planes, zero decompression — b/32 the bytes scanned + 64 values per word op; Batch 83, arXiv:2608.26368 distill)
//! - `weight-tile-consumption-order` (row-major single-token matvec x re-walked per row → consumption-ordered tiles, x slice L1-resident per tile — 1.32-1.56x growing with working set; Batch 85, cflow distill)
//! - `serialize-once-byte-buffer-store` (per-record heap fields → ONE length-prefixed byte buffer + offset table — 2 allocations total, copy-out rebuild; Batch 86, Cloudflare DNS-cache distill)
//! - `context-equal-field-elide` (per-record field equal to the enclosing context → Option<Box<T>> None, resolved at read — Batch 86, Cloudflare DNS-cache distill)
//! - `bitflag-pack-when-footprint-dominates` (bool cluster → one bitflag byte, stored-at-scale footprint regime — Batch 86, annotated)
//! - `filter-before-expensive-transform` (map(expensive).filter(relevant) → filter-first on the RAW input — win ∝ discard × transform cost; Batch 91, Rustdoc filter-first distill)
//! - `decision-projection-before-construction` (transform-to-decide → decide on the invariant raw projection, canonicalize only behind the decision — Batch 91, annotated)
//! - `mir-destprop-branch-site-merge` (known-fn-item conditional dispatch → two direct tail-jumps — MIR `DestinationPropagation` cmov-merges the merged form into one indirect site mixing branch-target history; Batch 99, wasmi distill)
//! - `dispatch-handler-pair-hoist` (runtime-table handler read per dispatch → hoist both entries once — register-resident select; cross-arch `ParetoDominant`, x86 re-gated 2026-09-04; Batch 101)
//! - `hot-byval-move-over-memcpy-threshold` (hot by-value move of a >128-byte type → shrink/ref — the threshold is an arch-shaped LLVM backend constant; Mixed on M3, x86 pays the memcpy call; Batch 112)
//! - `atomic-vec-zero-cost-convert` (`Atomic::new-per-element` collect from a borrowed vec → `into_iter().map` on the OWNED vec — same-layout collect reuses the buffer and the loop compiles out; alloc axis 2→1; Batch 135, Wild-linker article distill)
//! - `vec-reuse-across-lifetime-change` (fresh Vec<&'iter T> per iteration → owned buffer retargeted in place via a const size/align assert + `clear()` + empty collect — alloc axis 1→0; Batch 135, Wild-linker article distill)
//! - `partitioned-mut-slices-zero-sync` (shared Vec under one contended Mutex → disjoint `chunks_mut` partition, zero synchronization — sizes = thread counts; Batch 135, Wild-linker article distill)
//! - `dynamic-work-parallelism-ladder` (work-unknown-in-advance structure ladder: scoped spawning is the composition-safe default despite the boxing — `spawn_broadcast` starves the pool, `channel+par_bridge` does not compose; Batch 136, rayon-graph blog distill)
//! - `sender-per-work-item-terminates-channel` (dynamic queue shutdown is ownership-driven: seed sender clones per item, drop the original, the channel closes when the last item drops; Batch 136, rayon-graph blog distill)
//! - `nested-par-inside-channel-bridge-deadlocks` (a nested `par_iter` in par_bridge-fed work steals, blocks on the SAME channel, and the interrupted item's sender clone keeps it open — thread-tied tasks hang; Batch 136, rayon-graph blog distill)
//! - `compaction-reserve-before-prompt-build` (a destructive rewrite's reserve is MEASURED from the real prompt — tokenize it, add slack + output budget — and every headroom consumer reads that one figure; Batch 141, ds4 Part-B distill)
//! - `compaction-tail-boundary-prefers-complete-turn` (truncation boundaries are semantic: bounded walk-back to the latest complete user turn, atomic spans snap the boundary to their start; Batch 141, ds4 Part-B distill)
//! - `streaming-prefix-holdback-bounded-buffer` (a stream recognizer holds back at most the marker's own length, gated to the line boundary, flushing verbatim on mismatch — no line-length pending window; Batch 141, ds4 Part-B distill)
//! - `debug-level-gated-computation` (a hot-path binding whose only consumer is a `debug!`/`trace!` call pays its computation every iteration — the level check is a runtime atomic, not a compile-time fact; gate the computation with `log_enabled!` or move it into the macro's lazy args; Batch 143, nnethercote Dec-2025 distill)
//! - `macro-generated-code-optimize-at-generation-point` (proc-macro emitters trim/dedupe generated code where the context lives — downstream optimization machinery must reconstruct what the emitter already knew; measure with `-Zmacro-stats`; Batch 143, annotated)
//! - `prefault-admission-keyed-to-ram-headroom` (admission-policy annotation,
//!   source-reported — the DECISION CONTENT is the headroom predicate + the
//!   fail-closed direction + the mincore instrument refusal; page-cache state
//!   dominates any microbench; Batch 139, ds4-metal PR #5 PLE prefault)
//!
//! Not benchable (53/145 — count walked by Batch 154 (+3 tokio upstream-
//! surface rules); the line was repaired en passant by Batch 153 after it
//! below had sat stale at 36/127 since Batch 145 while B146/B147/B152/B153
//! grew both sides; the Batch-149 en-passant-pin-repair precedent) — honest
//! (count repaired by Batch 135; the Batch 136 rayon-queue + Batch 139 prefault-admission + Batch 141 ds4-Part-B agent-context + Batch 143 nnethercote build-time + Batch 145 mincore-routing rules are the post-repair additions; the ledger below is the early-corpus list — the Batch 118–129 source-reported io annotations are in the header ledger, all `bench_spec: None`):
//! - `layout-reorder` (struct size — deterministic `size_of`, not a runtime
//!   microbench; the cache-utilization claim needs a specific access pattern)
//! - `repr-u8-enum` (enum size — deterministic `size_of`, same class as
//!   `layout-reorder`)
//! - `box-large-enum-variant` (enum size — deterministic `size_of`, shrinks
//!   the common case by boxing the rare large variant)
//! - `shrink-to-fit-after-build` (memory win, not speed — releases excess
//!   Vec capacity after incremental construction)
//! - `async-yield-point` (fairness/latency-tail win, not throughput)
//! - `async-future-size` (future state-machine size — deterministic `size_of_val`)
//! - `bevy-reactive-loop` (needs the Bevy runtime — can't run in a temp crate)
//! - `wasm-batch-ffi` (needs a WASM runtime — can't run in a temp crate)
//! - `wasm-unwrap-panic-machinery-elimination` (wasm BINARY SIZE is the win
//!   metric — no native axis hosts it; Batch 222, the dial9 class)
//! - `linker-dce-custom-section-volatile-marker` (same size-axis domain reason
//!   — the win is the section surviving the linker into the artifact; Batch
//!   222)
//! - `tokio-guard-across-await` (**metric mismatch**, Issue 014 T2.3 — cost is
//!   OTHER tasks' wait latency under contention, not this task's wall-clock)
//! - `bounded-channel-backpressure` (**metric mismatch + semantics-changing**,
//!   Issue 014 T2.4 — win is bounded queue depth; the buggy path is often
//!   FASTER on wall-clock precisely because it buffers unboundedly)
//! - `software-prefetch-storage-bound` (x86-only source evidence — no stable
//!   aarch64 prefetch intrinsic to re-gate with; the rule IS the annotation
//!   stopping a plausible-looking prefetch port; Batch 85, cflow distill)
//! - `bitflag-pack-when-footprint-dominates` (deterministic `size_of` delta,
//!   the `layout-reorder`/`box-large-enum-variant` class — the gate pins
//!   12 → 8 for the fixture layout; Batch 86, annotated)
//! - `coalesce-nearby-reads-bounded-gap-cacheability-gated` (workload-level
//!   read-coalescing annotation, source-reported — the DECISION CONTENT is the
//!   cacheability coupling: the gap budget collapses to 0 on `direct/F_NOCACHE`
//!   descriptors; Batch 94, oMLX safetensors reader)
//! - `parallel-disjoint-pread-hides-cold-page-latency` (workload-level
//!   latency-overlap annotation, source-reported — the DECISION CONTENT is the
//!   disjoint-vs-near regime split vs coalesce-nearby-reads: DISJOINT far
//!   ranges overlap cold page-ins across threads, warm is neutral; Batch 118,
//!   ds4 PLE gather)
//! - `resume-revalidates-provenance-before-reuse` (build-integrity annotation
//!   — a resumable multi-part build revalidates source + calibration + TOOL
//!   hashes against the manifest and re-digests each cached part before
//!   reuse; presence-is-not-identity; Batch 121, ds4 IQ2 tool)
//! - `write-verify-readback-before-publish` (build-integrity annotation —
//!   hidden-path write, independent-reader hash verify per part, atomic-rename
//!   publish + sidecar manifest, refuse-existing, template guards before
//!   byte one; Batch 121, ds4 IQ2 tool)
//! - `ab-isolate-one-component-by-baseline-byte-copy` (measurement-honesty —
//!   A/B on one component byte-copies the baseline for everything else,
//!   paired diffs, confounded variants out of the headline, un-instrumented
//!   memory counters labelled as partial budgets; Batch 121, ds4 IQ2 quality)
//! - `model-aware-format-over-hand-assembled-tokens` (emission-correctness
//!   annotation — structured transcript turns go through ONE model-aware
//!   formatter; hand-pushed token sequences drift from the chat template
//!   silently; Batch 122, ds4 vision delta)
//! - `implemented-surface-requires-provisioning-target` (provisioning
//!   completeness — a feature needing an external artifact ships its fetch
//!   target in the same change; load-time errors NAME the target; Batch 122,
//!   ds4 vision delta)
//! - `diagnostics-not-just-exit-code` (measurement-honesty — a multi-turn
//!   session regression scans captured stderr for per-turn failure patterns
//!   alongside the exit code and saves full transcripts; Batch 122, ds4
//!   vision delta)
//! - `full-vector-bit-identity-over-argmax` (measurement-integrity — a
//!   numeric-regression gate compares the FULL float vector bit-exactly with
//!   pre-validated artifacts and three statuses, never argmax-only; Batch
//!   123, ds4 upstream surge)
//! - `renderer-error-is-not-capacity-overflow` (robustness classification —
//!   a tri-state fit validator keeps render errors off the destructive
//!   compaction path; Batch 123, ds4 upstream surge)
//! - `matched-control-disentangles-policy-from-model` (evaluation-design —
//!   matched controls separate the admission gate from the learned model;
//!   proxy and endpoint metrics reported separately; gate-closed arm
//!   bit-identical to the no-action baseline; Batch 124, arXiv:2609.04040)
//! - `dead-result-timing-loop-folded-under-lto` (measurement-honesty axis —
//!   a timing gate whose work folds away under LTO has no nonzero baseline to
//!   ratio; the rule's content IS that fact; Batch 109, Plan 080)
//! - `mmap-settled-size-gated-read` (page-cache state dominates any map-vs-read
//!   microbench — the io family's B118/B123/B139/B145 standing, cited three
//!   times; decision content = the TWO-GATE admission (size ≥ 256 KiB AND mtime
//!   age ≥ 5 s vs the concurrent-truncation SIGBUS) + the expected+1 sentinel
//!   read protocol; Batch 172, mezura)
//! - `steal-batch-not-per-item` (deque-header contention under real scheduling
//!   — not hostable without a thread farm whose noise floor swallows the
//!   signal; decision content = `steal_batch_and_pop`'s half-not-all policy;
//!   Batch 172, mezura)
//! - `nonblocking-open-for-head-probes` (the failure is a HANG against a live
//!   kernel-notification endpoint — `NotBenchable` by construction; decision
//!   content = `O_NONBLOCK` probe opens + WouldBlock-as-end-of-head; Batch 172,
//!   mezura)
//!
//! ## Context-dependent rules (`context_notes`)
//!
//! Forty-four rules carry a `context_notes` annotation (as of Batch 112;
//! the count is pinned by `forty_three_annotated_rules_carry_context_notes`
//! — the fn name is one batch behind its own assert, which reads 44). The
//! class ledger below is the accounting as it grew batch by batch. Ten record that
//! the Pareto validator found them **`ParetoDominated`** or **Mixed** in the
//! default configuration: the original 4 from Bench 013 (`precompute-table`,
//! `papaya-lockfree`, `dedupe-hashset-vs-vec`, `reuse-allocation-clear`) + 2
//! from Bench 016 / Issue 012 (`sort-by-key`, `copy-from-slice`) + 2 from
//! Bench 48 (`filter-count-to-any` — dominated at mid-position hits by the
//! VECTORIZED count loop, `iter-copied-deref-map` — Mixed, 0.80× at 1M on
//! sum folds) + 2 from Batch 53 / Bench 038 (`powi-vs-powf` all-Tie,
//! `soa-hot-field` latency-bound Mixed). Two more (Issue 014 T2.3/T2.4)
//! annotate the `NotBenchable` metric-mismatch class: `tokio-guard-across-await` +
//! `bounded-channel-backpressure`. The regime annotations from Batch 62/64
//! (`newton-refinement-vs-hardware-transcendental`, `debug-assert-length-hoist`)
//! and Batch 65's two (the arch-granularity caveat on `align-64-false-sharing`,
//! a clean winner whose FIX is arch-dependent; and the pipeline-overlap
//! regime on `channel-send-batching-unpark`) complete the set; Batch 91's
//! two (the two-regime note on `filter-before-expensive-transform`, the
//! invariance-precondition note on `decision-projection-before-construction`)
//! extend it; Batch 94's cacheability note and Batch 99's measured-verdict +
//! regime-boundary note on `mir-destprop-branch-site-merge` complete the
//! current set; Batch 172 added four annotations (the dual-mask GOAT lead +
//! the three `NotBenchable` mezura decision-content rules) and flipped
//! `byte-find-position-to-memchr` from unannotated to annotated (the anchor-
//! cover selection rider) while extending `reuse-allocation-clear`'s note
//! with the retention-clamp rider. The patterns
//! are genuine wins in their respective regimes and are kept in the corpus as
//! documented patterns, but consumers should treat annotated rules as
//! context-dependent — not unconditional suggestions.

use crate::corpus::Corpus;
use crate::domains::rust_perf::RustPerfDomain;

mod entries_01;
mod entries_02;
mod entries_03;
mod entries_04;
mod entries_05;
mod entries_06;
mod entries_07;
mod entries_08;
mod entries_09;
mod entries_10;
mod entries_100;
mod entries_101;
mod entries_102;
mod entries_103;
mod entries_104;
mod entries_105;
mod entries_106;
mod entries_108;
mod entries_109;
mod entries_11;
mod entries_110;
mod entries_111;
mod entries_112;
mod entries_113;
mod entries_114;
mod entries_115;
mod entries_116;
mod entries_117;
mod entries_118;
mod entries_119;
mod entries_12;
mod entries_120;
mod entries_121;
mod entries_122;
mod entries_123;
mod entries_124;
mod entries_125;
mod entries_126;
mod entries_127;
mod entries_128;
mod entries_129;
mod entries_13;
mod entries_130;
mod entries_131;
mod entries_132;
mod entries_133;
mod entries_134;
mod entries_135;
mod entries_136;
mod entries_137;
mod entries_138;
mod entries_139;
mod entries_14;
mod entries_140;
mod entries_141;
mod entries_142;
mod entries_143;
mod entries_144;
mod entries_145;
mod entries_146;
mod entries_147;
mod entries_148;
mod entries_149;
mod entries_15;
mod entries_150;
mod entries_151;
mod entries_152;
mod entries_153;
mod entries_154;
mod entries_155;
mod entries_156;
mod entries_157;
mod entries_158;
mod entries_159;
mod entries_16;
mod entries_160;
mod entries_161;
mod entries_162;
mod entries_163;
mod entries_164;
mod entries_165;
mod entries_166;
mod entries_167;
mod entries_168;
mod entries_169;
mod entries_17;
mod entries_170;
mod entries_171;
mod entries_172;
mod entries_173;
mod entries_174;
mod entries_175;
mod entries_176;
mod entries_177;
mod entries_178;
mod entries_179;
mod entries_18;
mod entries_180;
mod entries_181;
mod entries_182;
mod entries_183;
mod entries_184;
mod entries_185;
mod entries_186;
mod entries_187;
mod entries_188;
mod entries_189;
mod entries_19;
mod entries_190;
mod entries_191;
mod entries_192;
mod entries_193;
mod entries_194;
mod entries_195;
mod entries_196;
mod entries_197;
mod entries_198;
mod entries_199;
mod entries_20;
mod entries_200;
mod entries_201;
mod entries_202;
mod entries_203;
mod entries_204;
mod entries_205;
mod entries_206;
mod entries_207;
mod entries_208;
mod entries_209;
mod entries_21;
mod entries_210;
mod entries_211;
mod entries_212;
mod entries_213;
mod entries_214;
mod entries_215;
mod entries_216;
mod entries_217;
mod entries_218;
mod entries_219;
mod entries_22;
mod entries_220;
mod entries_221;
mod entries_222;
mod entries_223;
mod entries_224;
mod entries_225;
mod entries_226;
mod entries_227;
mod entries_228;
mod entries_229;
mod entries_23;
mod entries_230;
mod entries_24;
mod entries_25;
mod entries_26;
mod entries_27;
mod entries_28;
mod entries_29;
mod entries_30;
mod entries_31;
mod entries_32;
mod entries_33;
mod entries_34;
mod entries_35;
mod entries_36;
mod entries_37;
mod entries_38;
mod entries_39;
mod entries_40;
mod entries_41;
mod entries_42;
mod entries_43;
mod entries_44;
mod entries_45;
mod entries_46;
mod entries_47;
mod entries_48;
mod entries_49;
mod entries_50;
mod entries_51;
mod entries_52;
mod entries_53;
mod entries_54;
mod entries_55;
mod entries_56;
mod entries_57;
mod entries_58;
mod entries_59;
mod entries_60;
mod entries_61;
mod entries_62;
mod entries_63;
mod entries_64;
mod entries_65;
mod entries_66;
mod entries_67;
mod entries_68;
mod entries_69;
mod entries_70;
mod entries_71;
mod entries_72;
mod entries_73;
mod entries_74;
mod entries_75;
mod entries_76;
mod entries_77;
mod entries_78;
mod entries_79;
mod entries_80;
mod entries_81;
mod entries_82;
mod entries_83;
mod entries_84;
mod entries_85;
mod entries_86;
mod entries_87;
mod entries_88;
mod entries_89;
mod entries_90;
mod entries_91;
mod entries_92;
mod entries_93;
mod entries_94;
mod entries_95;
mod entries_96;
mod entries_97;
mod entries_98;
mod entries_99;

#[cfg(test)]
mod tests;

/// Build a seed corpus from common rust performance rules.
///
/// Returns a BLAKE3-committed [`Corpus<RustPerfDomain>`] with 386 entries
/// (Batch 378, 2026-11-22, Plan 393 / Research 427: +2 — the humanfia pair
/// distill, qda @ `dc39a02b` + humanize @ `565e1205` both Apache-2.0
/// (arXiv:2611.23388), clones read at the pins, `entries_92`: measurement-
/// honesty ×2 — `tuning-source-contamination-filter-vs-scorer-reference`
/// and `proxy-selection-runs-behavioral-catch-on-survivors` — both
/// suggestion-only and honestly `NotBenchable` with `bench_spec: None`;
/// prior: 384 entries
/// (Batch 377, 2026-11-22, Plan 394 / Research 428: +2 — the colorless
/// write-once controlflow family seed, veecore/colorless-rs @ `b5db6b95`
/// MIT OR Apache-2.0 (+ZLIB), clone re-created at the batch T0 (HEAD ==
/// pin verified), `entries_91`: concurrency ×2 — `sync-async-twin-duplication`
/// and `box-dyn-future-in-hot-path-colorless` — all suggestion-only and
/// honestly `NotBenchable` with `bench_spec: None`; prior: 382 entries
/// (Batch 375, 2026-11-20, Plan 391 / Research 425 round 2: +5 — the laya
/// round-2, the staged unread-sweep candidates, `entries_88`,
/// NandhaKishorM/laya @ `416dd9ed` Apache-2.0, still the remote tip:
/// measurement-honesty ×2 (`gate-cut-fitted-on-serving-representation` +
/// `lower-bound-precheck-understates-never-fabricates`), arithmetic ×1
/// (`reference-round-replicated-in-integer-arithmetic` — the
/// reference-runtime-parity family seed, the reporting-round face folded
/// in-notes), allocation ×1 (`deepcopy-snapshot-before-untrusted-
/// mutation`), caching ×1 (`artifact-load-replaces-whole-state`); all
/// suggestion-only `NotBenchable` `bench_spec: None`; the batch's sec
/// half lands in `src/domains/sec/corpus.rs`, same commit; prior: 373
/// entries (Batch 374, 2026-11-20, Plan 390 / Research 425: +4 — the
/// laya re-distill, `entries_87`, the BENCHABLE batching GOAT lead
/// `ParetoDominant` 3/0/0 two-run stable + 3 suggestion-only; prior: 369
/// entries (Batch 372, 2026-11-18, Plan 310 / Research 349: +4 — the
/// infinity tokio-family distill, `entries_86`, hydro-project/infinity @ `1abc6fcff`
/// Apache-2.0: concurrency ×3 — `closed-channel-select-arm-gate` (the
/// select arm-lifecycle law), `inline-actor-futures-pool-not-spawn-per-
/// actor` (the `FuturesUnordered` pool law + the no-yield-idle-recheck
/// rider + the recv-drain face), `defer-deferrable-inputs-while-work-in-
/// flight` (input-class-keyed interruption avoidance) — and allocation ×1
/// `streamed-chunk-tail-coalesce-kind-gated` (the BENCHABLE GOAT lead,
/// alloc-count axis); +2 count-neutral faces on the `entries_06` oneshot
/// host and the `entries_44` admission host; prior — Batch 371, 2026-11-18,
/// Plan 385 / Research 418: +1 — the codegraph
/// kernel distill, `entries_85`, allocation: `hex-encode-lut-two-chars-not-
/// format-per-byte` (the BENCHABLE GOAT lead — the LUT encodes two chars
/// per byte, byte-identical to the `format!` oracle, zero loop allocations;
/// prior — Batch 369, 2026-11-18, Plan 384 / Research 417: +6, the sybil
/// inference-optimisation-skill distill, `entries_84`, measurement-honesty ×6:
/// `token-count-from-authoritative-counter-not-stream-chunks` (the A− LEAD:
/// the unit comes from the authority — usage stats/tokenizer, never delivery
/// increments or word→token folklore) + `degenerate-output-invalidates-
/// throughput-claim` + `gpu-residency-summed-beyond-process-and-cgroup-
/// accounting` + `specdec-composite-decomposed-into-per-step-time-and-
/// accepted-length` + `unique-prompts-defeat-prefix-cache-and-cold-warm-
/// reported-separately` + `work-removed-build-is-not-a-valid-lower-bound`;
/// all suggestion-only `NotBenchable` + 3 count-neutral FACES (`entries_79` ×2
/// riders, `entries_08` ×1); prior: Batch 368, 2026-11-16, Plan 382 /
/// Research 414: +2 -- the kache
/// build-cache distill, `entries_83`: `restore-via-cow-clone-not-copy`
/// (io -- the BENCHABLE GOAT lead: capability-gated clone-first restore
/// ladder, the attempt-is-the-probe policy, per-strategy ladders, the
/// exclusive-carrier hardlink gate with its mtime-stamp coupling clause,
/// loud-not-fatal fallbacks, the tiny-file typed bail) +
/// `singleflight-identical-work-per-content-key` (concurrency,
/// NotBenchable-by-domain: insert-if-absent elects one leader, bounded
/// typed `AtCapacity` degradation, deadline-bounded join,
/// GaveUp-miss-never-second-writer, election-after-failure, Drop-safety
/// on panic, wake-hint-≠-committed-truth) + 3 count-neutral FACES folded
/// onto existing hosts (R3 key-normalization EXCLUDE axis onto `kernel_opt`
/// `compiled-handle-direct-launch-key-completeness`; R4 hit-metric
/// cost-weighting onto `latency-histogram-split-on-structural-populations`;
/// R5 wrapper-chain classify-or-refuse onto
/// `pending-claim-registry-take-consumes-drop-clears`);
/// kunobi-ninja/kache @ `da717cb9` Apache-2.0, re-verified STILL the tip
/// at the batch window, quotes byte-verified at the pin); prior: 356
/// entries (Batch 367, 2026-11-16, Plan 381 / Research 413: +3 -- the opal
/// reactive-optimizer harness measurement-integrity tranche,
/// `entries_82`: `eval-window-state-restore-roundtrip-detection`
/// (measurement-honesty -- the LEAD: a scored subject must not be moved
/// away for a measurement and restored after it; the ring-sample detector
/// algebra with the load-bearing absolute floor, informational-jump
/// carve-out, and the carried not-detected list) +
/// `capacity-gated-exact-undo-loud-degrade` (measurement-honesty -- undo
/// availability admitted by a byte budget, the skip LOUD and typed, the
/// degrade to report-not-undo, the in-place restore, the out-of-snapshot
/// regime condition) + `self-caused-wait-excluded-from-rate-estimate`
/// (measurement-honesty -- consult pauses subtracted before a per-unit
/// rate, median-of-window; the bimodal-tail + accepted-rewrite falsifiers
/// carried); all three suggestion-only `NotBenchable`, `bench_spec: None`
/// (the metric-mismatch class); xingjian-bai/opal @ `97762859` MIT,
/// re-verified STILL the tip at the batch window (the `misc/` ->
/// `opal/misc/` path move disclosed, quotes byte-verified at the new
/// path); prior: Batch 365, 2026-11-16, Plan 379 T3 / Research 411: +6 -- the hydradb
/// SECOND storage tranche, `entries_81`: `existential-witness-early-exit-
/// scan` (io, BENCHABLE -- the predicate-arity GOAT lead, the cell in
/// `.benchmarks/155_batch365_goat_cells.md`) + `wal-watermark-pinned-
/// before-snapshot` (io, NotBenchable-by-domain -- the read-ORDER
/// invariant) + `tail-walk-cost-cap-declines-to-rebuild` (io,
/// NotBenchable-by-domain -- the two-sided regime: the xlog delta path
/// deliberately has no gate, "O(delta) by construction") + `frozen-
/// artifact-plus-delta-tail-overlay` (caching, NotBenchable-by-domain --
/// base epoch + bounded overlay, the pointer re-read every call) +
/// `pending-claim-registry-take-consumes-drop-clears` (concurrency,
/// NotBenchable-by-model -- the CITE-CORRECTION of the staged catalog-
/// memo row: the verified site is the pending-sweep registry take/Drop,
/// the bloom clause dropped) + `one-shared-disk-cache-not-even-split`
/// (caching, NotBenchable-by-domain -- the cache-QUALITY axis, the
/// 48 GiB/64-scope prod pathology); hydra-db/hydradb @ `9166374` `ELv2`
/// transcription-only; STALE-DOC REPAIR en-route: this fn doc sat at the
/// Batch-363-era 342 through the Batch 364 landing (the missed-pin class
/// this doc itself names below) -- repaired to 353 here); prior: Batch
/// 364, 2026-11-16, Plan 379 / Research 411: +5 -- the hydradb FIRST
/// tranche, `entries_80`: `degree-gated-probe-with-doubling-retry` (io,
/// BENCHABLE GOAT PASS `ParetoDominant` 3/0/0 two-run stable) +
/// `bfs-depth-epoch-marker-dedup` (complexity, FAILED the bar at
/// measurement -- Tie at every size -- DEMOTED to NotBenchable-by-
/// measurement same-commit, the memset axis stays fixture-censused) +
/// `spawn-blocking-queue-wait-split-from-compute` + `latency-histogram-
/// split-on-structural-populations` (measurement-honesty, the queue/exec
/// split + the record-site population split carrying the histogram
/// family's folded faces) + `derived-index-write-touches-only-changed-
/// keys` (io, NotBenchable-by-model); prior: Batch 363, 2026-11-14, Plan 374 / Research 407: +4 -- the hotpath.rs
/// CI-benchmarking blog distill, `entries_79`: `instruction-count-cache-
/// blindness` (measurement-honesty, suggestion-only -- an icount gate
/// cannot adjudicate a locality-divergent pair) +
/// `async-wrapper-future-size-exponential-nesting` (layout -- the
/// benchable lead; the standalone preflight is the instrument of record
/// per the pre-registered `entries_77` fallback) +
/// `wall-clock-ungated-shared-ci-noise-floor` (measurement-honesty;
/// carries the folded `ci-gate-policy-shape` composite) +
/// `alloc-proxy-inversion-work-ratio-caveat` (measurement-honesty);
/// `cpu-model-per-run-metadata` DROPPED at authoring); prior: Batch 362,
/// 2026-11-14, Plan 373 / Research 406: +1 -- the `ThreeRT` sealed
/// driver pipeline cache, `entries_78`: `driver-pipeline-cache-sealed-
/// adapter-keyed` (io, suggestion-NotBenchable-by-domain -- a compile-
/// artifact cache whose consumer is a DRIVER is sealed (magic + length +
/// digest BEFORE the payload), adapter-keyed, atomically installed by
/// pid-suffixed rename, hard-capped, and a save of unchanged data writes
/// nothing); prior: Batch 361, 2026-11-14, Plan 372 / Research 405 residue: +3 -- the
/// polars staged-leads conversion, `entries_77` (the full B361 record:
/// `map-inplace-same-size-transmute` BENCHABLE `ParetoDominant` two-run
/// stable + `thread-local-codec-context-reuse` +
/// `batch-hash-probe-prefetch-two-pass` + 1 count-neutral FACE + 1
/// honest DROP (R8)); pola-rs/polars @ `5c36cdd75` MIT;
/// PRIOR: Batch 360, 2026-11-13, Plan 371 / Research 405: +2 -- the polars
/// revisit #2 delta, `entries_76`: `first-hit-flag-guards-aux-structure`
/// (caching, BENCHABLE `ParetoDominant` 3/0/0 two-run stable, the flag
/// transition gating the side-structure write, the bit-steal face) +
/// `u128-funnel-shift-combine` (arithmetic, BENCHABLE measured Mixed
/// two-run, correctness-first: the s=0 UB trap + the %64 periodicity) +
/// 1 count-neutral FACE on B244 (the char-count identity); pola-rs/
/// polars @ `437948302` MIT; PRIOR: Batch 359, 2026-11-13, Plan 370 /
/// Research 403: +5 -- the ajika
/// persistent-incrementality distill, `entries_75`: the FIRST
/// persistent-incremental-computation family (salsa-shaped memoization
/// made durable, 0 prior owners) -- `named-outputs-lazy-handles-partial-
/// decode` (io, BENCHABLE -- the batch's GOAT lead, the partial-decode read
/// path, MEASURED `ParetoDominant` at [8, 64, 256] fields) +
/// `pack-store-gc-decides-by-recovered-index` (io) +
/// `derived-cache-throwaway-version-reset-recovery` (caching) +
/// `persisted-interner-assignments-checkpoint-with-refering-values`
/// (caching) + `scope-scoped-memo-release-idle-holds-no-decoded-state`
/// (caching), rust-glancer/ajika @ `70c1e26d` MIT OR Apache-2.0 + the
/// handwritten persistent-incrementality blog, tip unmoved at T0; PRIOR-
/// STATE NOTE: this fn doc's re-pin was MISSED by every lane from Batch 334
/// through Batch 358 (nine landings updated the module header only) --
/// repaired en-route here, the missed-pin class the Batch-288/B316 rows
/// record; prior: Batch 358, 2026-11-13, Plan 369 / Research 345 lane B:
/// +5, `entries_74`, the splash lane-B ANE/host residue; prior: Batch 332,
/// 2026-11-05, Plan 340 / Research 370: +2 -- the blazing-smtlib
/// distill, `entries_65`: the `byte-flag-table-masked-run-scan` law
/// (dispatch, BENCHABLE -- a const-eval 256-entry u8 class-flag table + a
/// masked-prefix run scan replaces the per-byte predicate chain; the
/// regime-complementary sibling of B243's `ascii-run-swar-block-skip`) +
/// the `token-batch-cursor-handover` law (dispatch, suggestion-only -- a
/// fixed-capacity staging array of zero-copy views + a cursor bulk handover
/// with boundary-applied abort actions); prior: Batch 331, 2026-11-05,
/// Plan 339 / Research 368 + addendum: +1 -- the hindsight round-2 pool,
/// `entries_64`: the
/// `batch-retry-ladder-classifies-failure-before-permanent-state` law
/// (concurrency, NotBenchable-by-domain -- classify before the ladder:
/// PROPAGATE a quota-reset control signal at first sight, `FAIL_FAST` a
/// deterministic failure with the permanent type, the bounded ladder for
/// transport-shaped only; the permanent-flag-from-transient orphaning
/// harm); Batch 330, 2026-11-04, Plan 338 / Research 368: +1 -- the
/// vectorize-io/hindsight distill, `entries_63`: the
/// `fanout-first-error-leaves-siblings-running` law (concurrency,
/// NotBenchable-by-domain -- cancel-then-await on the fan-out error path,
/// the two-sided shared-state discriminator, the error-envelope
/// reclassification caveat); Batch 329, 2026-11-04, Plan 337 / Research
/// 367: +2 -- the tembo/voxl distill, `entries_61` + `entries_62`: the
/// `event-damage-map-selective-partition-skip-with-consumer-hints` law
/// (dispatch, BENCHABLE -- the batch's GOAT-eligible lead, MEASURED
/// `ParetoDominant` 8.18x/6.96x/6.99x at 256/4096/65536 cells, allocs 0/0,
/// the 12% dirty band tracking the 1/dirty-fraction ceiling) + the
/// `online-cost-fit-thread-ladder-reopen-hysteresis` law (concurrency,
/// NotBenchable-by-regime); +1 count-neutral rider face on `reserve-then-commit-capacity-
/// accounting` (``entries_58``, the wire-header reserve-in-place law);
/// prior: Batch 326, 2026-11-04, Plan 330 / Research 363: +1 -- the
/// rust-lang/rust #164484 distill, `entries_60`: `adaptive-sparse-blocked-table-
/// encoding`, layout, NotBenchable-annotated; prior: Batch 327,
/// 2026-11-03, Plan 332 / Research 364: +1 -- the firezone/
/// sanstun distill, `entries_59`: `batch-reserve-monotonic-counters-
/// offload-bulk`, concurrency, NotBenchable-annotated; prior: Batch 318,
/// 2026-10-30, Plan 318 / Research 356: +2 -- the impeccable
/// io stretch-tier remainder, `entries_56` (plan 316's `- [-]` rows):
/// the generation-counter timer law + the exclusive-mkdir reservation
/// law, both ANNOTATED `NotBenchable`; PRIOR-STATE NOTE: this fn doc's
/// re-pin was MISSED by the Batch 316 lane -- that landing repaired the
/// module header 278->285 but left this doc at its B308-era 280 --
/// repaired en-route here, the missed-pin class) on the prior state:
/// Batch 308, 2026-10-30, Plan 313 / Research 352: +2 caching — the
/// 10-29b staged serving pool + `rust_perf` row, `entries_54`: the
/// cross-tier LRU-recency law + the refusal-quarantine verdict law,
/// both ANNOTATED `NotBenchable`; +2 count-neutral rider faces — the
/// REMOTE-writer arm on `kernel_opt` `drain-device-work-before-free`
/// (vllm #64256) + the CONSUMING-SIZE face on `admission-tests-the-
/// bound-the-admitted-mode-serves` (``entries_45``, llama.cpp #31350);
/// prior — Batch 305, Plan 289 / Research 322: +3, `entries_53`, the
/// bbtree completion (THIS doc's re-pin was MISSED by that lane —
/// repaired en-route here, the missed-pin class); prior — Batch 298,
/// 2026-10-29, Plan 289 / Research 322: +1 — the bbtree
/// ordered-structure-internals distill, `entries_52`; the batch's simd
/// candidate dropped at Pareto measurement — the negative lives in the
/// `entries_52` header; prior — Batch 288,
/// 2026-10-26, Plan 293 / Research 327: +1 complexity — the llama.cpp #31153
/// grammar rejection recursion-to-explicit-stack law; prior — Batch 282,
/// 2026-10-25, Plan 286 / Research 319: +3 — the `PerfR` C-to-Rust
/// translation classes, arXiv 2610.23044v1 — arithmetic +1 the
/// saturating-f2i range-proven conversion, dispatch +1 the loop-invariant
/// dispatch resolution hoist, iterators +1 the raw-pointer slice-view
/// recovery; all `NotBenchable` annotated; prior — Batch 274, Plan 278 /
/// Research 312: +1 allocation; prior — Batch 271, 2026-10-21, Plan 275 / Research 307: +12, the splash-wave
/// SECOND-TIER serving pool — see the module header for the batch chain;
/// prior — Batch 270, Plan 274 / Research 306: +12, the splash-wave serving
/// pool; prior — Batch 266, Plan 270 / Research 302: +1 complexity — the uv
/// marker-ISOP decision-diagram rule, benchable; prior — Batch 257, Plan 261
/// / Research 293: +6, the `TensorFold` staged remainder; prior — Batch 255,
/// 2026-10-19, Plan 259 / Research 290: +1 caching — the llama.cpp
/// #30637 `MoE` SLRU host-cache law, `NotBenchable` annotated; prior — Batch 250
/// slice 1, Plan 254 / Research 285: +1 simd, the hadd butterfly epilogue
/// (this doc was stale at 223 through B246/248/250s1 — repaired at the B255
/// landing with the honest label). Prior — Batch 248, 2026-10-16, Plan 252 /
/// Research 280: +6, the staged simdutf + unicode-normalization conversion
/// (the batch chain continues in the module header); prior — Batch 245,
/// 2026-10-16, Plan 248 / Research 277: +6, the Batch-244 defer-list
/// conversion + the count-neutral char rider on `byte-find-position-to-memchr`;
/// prior — Batch 244: +10, the byte-scan/search batch, Plan 247; Batch 243:
/// +2, the serving slot-state cache pair from llama.cpp #30580 + #30567 — both `caching`, both
/// `NotBenchable`; + the count-neutral draft-state rider on P65. Prior —
/// Batch 239: +2, the serving state-cache pair from llama.cpp #30514 + #30498 — both `caching`, both
/// `NotBenchable` annotated; on the Batch 237 base, 2026-10-15, Plan 239:
/// +3 — the P58–P61 conversion set, all `NotBenchable` annotated; see the
/// module header for the batch chain;
/// Batch 222 before it, 2026-10-10, Plan 216 / Research 252: +2, the soroban wasm size
/// pair — both `wasm`, both `NotBenchable` annotated; Batch 219 before the
/// pair, 2026-10-10, Plan 215 slot 2 / Research 251: +11, the
/// `TensorFold` native-engine serving/timing pack — complexity +2 the
/// cost-table hygiene pair, caching +3 the prompt-cache pair + the
/// fingerprint persistence, concurrency +2 the bounded peer-handoff wait
/// + the spinning one-message-per-exchange post lock (the T18 transport
///   cluster's landed members), dispatch +1 the load-qualification probe,
///   io +1 the Metal keepalive, allocation +1 the display carveout, and
///   thermal +1 the hysteresis band — the corpus's THIRTEENTH category.
///   The prior headline said 181 at Batch 202 and had gone stale through
///   B204/207/211's +1/+2/+1; every hand-typed per-category figure in this
///   doc has gone stale at least once — the gated count test +
///   `cargo refine --corpus-stats` are the live ledgers) covering the main
///   perf pattern categories (complexity, allocation, simd, layout,
///   iterators, concurrency, io, arithmetic, dispatch, caching, bevy, wasm,
///   thermal).
///   Allocation is the deepest family (29 — Batch 173 added the two
///   serde zero-copy rules; Batch 196 added the startup-estimate
///   allocation-shapes rule); complexity has 31 (the measurement-honesty family
///   lives here — B109 the work, the 2609.04040 rule the design, B115 the
///   config, Batch 177 the comparator (A/A control) + the observer-consumer
///   bias); concurrency has 23
///   (Issue 014 added the two metric-mismatch rules; Batch 65 added the two
///   contention rules; Batch 135 added the zero-cost atomic conversion + the
///   zero-sync partition; Batch 136 added the dynamic-work ladder + the
///   sender-termination idiom + the `par_bridge` deadlock; Batch 152 added the
///   three dial9 tokio rules — the blocking-pool segment hoist, the adaptive
///   consecutive-ready yield, the semaphore fan-out bound; Batch 153 added the
///   blocking-sleep async twin + the rayon oneshot bridge — the corpus's first
///   tokio×rayon boundary rule; Batch 154 added the oneshot response-send
///   hygiene + the bounded-channel-cycle deadlock; Batch 172 added the
///   crossbeam steal-batch rule; Batch 174 added the host-lock re-entrant
///   release rule + the deferred-command flush-hoist);
///   arithmetic has 8 (Batch 74 added 1); dispatch has 6 (Batch 61 + 74 added
///   1 each; Batch 99 added the `DestProp` branch-site rule; Batch 101 added
///   runtime-table handler-pair hoist; Batch 182 added the host-mirror
///   shared-scalar rule); caching has 10 (Batch 181 added the mask-memo owner-lifetime
///   rule; Batch 239 added the state-serialization + admission pair); io has 26 (the
///   measurement-honesty io rules ride Batch 122/123/129; Batch 139 added the
///   prefault-admission rule; Batch 141 added the tail-boundary and
///   stream-holdback rules; Batch 153 added the `TCP_NODELAY` request-response
///   rule; Batch 154 added the vectored-write capability flag; Batch 172 added
///   the mmap-settled-size-gated read + the nonblocking head-probe open); bevy
///   has 2; wasm has 1. simd has 9 (Batch 172 added the dual-mask fused block
///   scan — the corpus's first hand-SIMD `std::arch` entry with both AVX2 and
///   NEON arms).
#[must_use]
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn build_perf_seed_corpus() -> Corpus<RustPerfDomain> {
    let mut entries = entries_01::entries();
    entries.extend(entries_02::entries());
    entries.extend(entries_03::entries());
    entries.extend(entries_04::entries());
    entries.extend(entries_05::entries());
    entries.extend(entries_06::entries());
    entries.extend(entries_07::entries());
    entries.extend(entries_08::entries());
    entries.extend(entries_09::entries());
    entries.extend(entries_10::entries());
    entries.extend(entries_11::entries());
    entries.extend(entries_12::entries());
    entries.extend(entries_13::entries());
    entries.extend(entries_14::entries());
    entries.extend(entries_15::entries());
    entries.extend(entries_16::entries());
    entries.extend(entries_17::entries());
    entries.extend(entries_18::entries());
    entries.extend(entries_19::entries());
    entries.extend(entries_20::entries());
    entries.extend(entries_200::entries());
    entries.extend(entries_201::entries());
    entries.extend(entries_202::entries());
    entries.extend(entries_203::entries());
    entries.extend(entries_204::entries());
    entries.extend(entries_205::entries());
    entries.extend(entries_206::entries());
    entries.extend(entries_207::entries());
    entries.extend(entries_208::entries());
    entries.extend(entries_209::entries());
    entries.extend(entries_210::entries());
    entries.extend(entries_211::entries());
    entries.extend(entries_212::entries());
    entries.extend(entries_213::entries());
    entries.extend(entries_214::entries());
    entries.extend(entries_215::entries());
    // Batch 623 (Plan 616 / Research 620): the permalloy rust_perf half.
    entries.extend(entries_216::entries());
    // Batch 625 (Plan 635 T1 / Research 639): the xirtus tranche A half.
    entries.extend(entries_217::entries());
    // Batch 624 (Plan 615 / Research 619): the JACCL host-orchestration
    // rust_perf half — targeted wake + idle-work callback (renumbered
    // 217→218 at the rebase: Batch 625 landed the 217 slot first, the
    // first-allocation law).
    entries.extend(entries_218::entries());
    // Batch 628 (Plan 635 T4 / Research 639): the xirtus tranche-C geometry
    // half — the Surface Nets family seed, the weathering cap, the cell floor.
    entries.extend(entries_219::entries());
    // Batch 629 (Plan 635 T6 pool clause / Research 639 wave-2): the genny
    // physics/solver family — the reverse-pass relaxation, the drift-band
    // pair-cache, the broadphase early-out, the precision-boundary projection.
    entries.extend(entries_220::entries());
    // Batch 630 (Plan 635 T6 pool clause / Research 639 wave-2): the
    // foreplay-net io/netcode family seed - the baseline-delta codec,
    // the bitset set-delta interest, the quantized change gate.
    entries.extend(entries_221::entries());
    // Batch 631 (Plan 635 T6 pool clause / Research 639 wave-2): the staged
    // pair — the gait spring's phase-budgeted substeps + the AVBD
    // residual-shrink-gated penalty escalation.
    entries.extend(entries_222::entries());
    // Batch 632 (Plan 635 T6 pool clause / Research 639 wave-2): the
    // MapSynth material-fitting family + the polymour retopo search.
    entries.extend(entries_223::entries());
    // Batch 633 (Plan 635 T6 pool clause / Research 639 wave-2): the pool
    // remainder rust_perf half — the polymour endpoint-bucket chain lookup.
    entries.extend(entries_224::entries());
    entries.extend(entries_225::entries());
    entries.extend(entries_226::entries());
    // Batch 646 (Plan 652): the mr-boxington pool row — the admission
    // threshold calibrated by causal replay (the finite-sample conformal
    // rank + the Student-t warm-up + the idle-only oversize escape).
    entries.extend(entries_227::entries());
    // Batch 622 (Plan 614): the HKV transcription — the spill membership
    // cut (one owner per position across cache tiers), the T1 gate's
    // failing-then-passing fixture GO'd it; faces on their owners,
    // count-neutral.
    entries.extend(entries_228::entries());
    // Batch 649 (Plan 650, renumbered 646→649 at landing — 646 was the
    // mr-boxington landing's number): the ravine split batch's rust_perf
    // half — the wasm exact-bound arena + the sqrt-domain packed channel;
    // the tag-dispatch fourth byte rides R4 as a count-neutral face.
    entries.extend(entries_229::entries());
    // Batch 651 (Plan 670 / Research 665): the konyok pool rules.
    entries.extend(entries_230::entries());
    entries.extend(entries_21::entries());
    entries.extend(entries_22::entries());
    entries.extend(entries_23::entries());
    entries.extend(entries_24::entries());
    entries.extend(entries_25::entries());
    entries.extend(entries_26::entries());
    entries.extend(entries_27::entries());
    entries.extend(entries_28::entries());
    entries.extend(entries_29::entries());
    entries.extend(entries_30::entries());
    entries.extend(entries_31::entries());
    entries.extend(entries_32::entries());
    entries.extend(entries_33::entries());
    entries.extend(entries_34::entries());
    entries.extend(entries_35::entries());
    entries.extend(entries_36::entries());
    entries.extend(entries_37::entries());
    entries.extend(entries_38::entries());
    entries.extend(entries_39::entries());
    entries.extend(entries_40::entries());
    entries.extend(entries_41::entries());
    entries.extend(entries_42::entries());
    entries.extend(entries_43::entries());
    entries.extend(entries_44::entries());
    entries.extend(entries_45::entries());
    entries.extend(entries_46::entries());
    entries.extend(entries_47::entries());
    entries.extend(entries_48::entries());
    entries.extend(entries_49::entries());
    entries.extend(entries_50::entries());
    entries.extend(entries_51::entries());
    entries.extend(entries_52::entries());
    entries.extend(entries_53::entries());
    entries.extend(entries_54::entries());
    entries.extend(entries_55::entries());
    entries.extend(entries_56::entries());
    entries.extend(entries_57::entries());
    entries.extend(entries_58::entries());
    entries.extend(entries_59::entries());
    entries.extend(entries_60::entries());
    entries.extend(entries_61::entries());
    entries.extend(entries_62::entries());
    entries.extend(entries_63::entries());
    entries.extend(entries_64::entries());
    entries.extend(entries_65::entries());
    entries.extend(entries_66::entries());
    entries.extend(entries_67::entries());
    entries.extend(entries_68::entries());
    entries.extend(entries_69::entries());
    entries.extend(entries_70::entries());
    entries.extend(entries_71::entries());
    entries.extend(entries_72::entries());
    entries.extend(entries_73::entries());
    entries.extend(entries_74::entries());
    entries.extend(entries_75::entries());
    entries.extend(entries_76::entries());
    entries.extend(entries_77::entries());
    entries.extend(entries_78::entries());
    entries.extend(entries_79::entries());
    entries.extend(entries_80::entries());
    entries.extend(entries_81::entries());
    entries.extend(entries_82::entries());
    entries.extend(entries_83::b368_rules());
    entries.extend(entries_84::b369_rules());
    entries.extend(entries_85::b371_rules());
    entries.extend(entries_86::b372_rules());
    entries.extend(entries_87::b374_rules());
    entries.extend(entries_88::b375_rules());
    entries.extend(entries_89::b376_rules());
    entries.extend(entries_90::b389_rules());
    entries.extend(entries_91::b394_rules());
    entries.extend(entries_92::b393_rules());
    entries.extend(entries_93::b398_rules());
    entries.extend(entries_94::b399_rules());
    entries.extend(entries_95::b401_rules());
    entries.extend(entries_96::b402_rules());
    entries.extend(entries_97::b407_rules());
    entries.extend(entries_98::b408_rules());
    entries.extend(entries_99::b412_rules());
    entries.extend(entries_100::b413_rules());
    entries.extend(entries_101::b414_rules());
    entries.extend(entries_102::b415_rules());
    entries.extend(entries_103::b416_rules());
    entries.extend(entries_104::b418_rules());
    entries.extend(entries_105::b417_rules());
    entries.extend(entries_106::b425_rules());
    entries.extend(entries_108::b427_rules());
    entries.extend(entries_109::b426_rules());
    entries.extend(entries_110::b429_rules());
    entries.extend(entries_111::b432_rules());
    entries.extend(entries_112::b436_rules());
    entries.extend(entries_113::b438_rules());
    entries.extend(entries_114::b439_rules());
    entries.extend(entries_115::entries());
    entries.extend(entries_116::entries());
    entries.extend(entries_117::entries());
    entries.extend(entries_118::entries());
    entries.extend(entries_119::entries());
    entries.extend(entries_120::b448_rules());
    entries.extend(entries_121::b452_rules());
    entries.extend(entries_122::entries());
    entries.extend(entries_123::b454_rules());
    entries.extend(entries_124::b456_rules());
    entries.extend(entries_125::b457_rules());
    entries.extend(entries_126::b458_rules());
    entries.extend(entries_127::b459_rules());
    entries.extend(entries_128::b460_rules());
    entries.extend(entries_129::b461_rules());
    entries.extend(entries_130::b462_rules());
    entries.extend(entries_131::b463_rules());
    entries.extend(entries_132::b464_rules());
    entries.extend(entries_133::b465_rules());
    entries.extend(entries_134::b466_rules());
    entries.extend(entries_135::b467_rules());
    entries.extend(entries_136::b468_rules());
    entries.extend(entries_137::b469_rules());
    entries.extend(entries_138::b470_rules());
    entries.extend(entries_139::b471_rules());
    entries.extend(entries_140::b474_rules());
    entries.extend(entries_141::b474_t2_rules());
    entries.extend(entries_142::b475_rules());
    entries.extend(entries_143::b477_rules());
    entries.extend(entries_144::b478_rules());
    entries.extend(entries_145::b481_rules());
    entries.extend(entries_146::b482_rules());
    entries.extend(entries_147::b483_rules());
    entries.extend(entries_148::b486_rules());
    entries.extend(entries_149::b489_rules());
    entries.extend(entries_150::b491_rules());
    entries.extend(entries_151::b490_tsuki_rules());
    entries.extend(entries_152::b492_rules());
    entries.extend(entries_153::b495_rules());
    entries.extend(entries_154::b499_rules());
    entries.extend(entries_155::b500_rules());
    entries.extend(entries_156::b501s2_rules());
    entries.extend(entries_157::b502_rules());
    entries.extend(entries_158::b505_rules());
    entries.extend(entries_159::b506_rules());
    entries.extend(entries_160::b508_rules());
    entries.extend(entries_161::b509_rules());
    entries.extend(entries_162::b510_rules());
    entries.extend(entries_163::b514_rules());
    entries.extend(entries_164::b515_rules());
    entries.extend(entries_165::b517_rules());
    entries.extend(entries_166::b518_rules());
    entries.extend(entries_167::b519_rules());
    entries.extend(entries_168::b520_rules());
    entries.extend(entries_169::b521_rules());
    entries.extend(entries_170::entries());
    entries.extend(entries_171::entries());
    entries.extend(entries_172::entries());
    entries.extend(entries_173::b527_rules());
    entries.extend(entries_174::b529_rules());
    entries.extend(entries_175::entries());
    entries.extend(entries_176::entries());
    entries.extend(entries_177::entries());
    entries.extend(entries_178::entries());
    entries.extend(entries_179::entries());
    entries.extend(entries_180::entries());
    entries.extend(entries_181::entries());
    entries.extend(entries_182::entries());
    entries.extend(entries_183::entries());
    entries.extend(entries_184::entries());
    entries.extend(entries_185::entries());
    entries.extend(entries_186::entries());
    entries.extend(entries_187::entries());
    entries.extend(entries_188::entries());
    entries.extend(entries_189::entries());
    entries.extend(entries_190::entries());
    entries.extend(entries_191::entries());
    entries.extend(entries_192::entries());
    entries.extend(entries_193::entries());
    entries.extend(entries_194::entries());
    entries.extend(entries_195::entries());
    entries.extend(entries_196::entries());
    entries.extend(entries_197::entries());
    entries.extend(entries_198::entries());
    entries.extend(entries_199::entries());
    Corpus::new(entries)
}

/// Widening or re-bitting any row = a new registration: re-verify the row's
/// `buggy_code` shape claim + re-run the G2 cost leg before promotion.
#[cfg(feature = "span_shape_dispatch")]
use crate::domain::{SpanShape, SpanShapeSet};

#[cfg(feature = "span_shape_dispatch")]
const TYPE_DECL_ONLY: SpanShapeSet = SpanShapeSet::empty().with(SpanShape::TypeDecl);
#[cfg(feature = "span_shape_dispatch")]
const FN_AND_ASYNC: SpanShapeSet = SpanShapeSet::empty()
    .with(SpanShape::FnDecl)
    .with(SpanShape::AsyncFn);
#[cfg(feature = "span_shape_dispatch")]
const FN_AND_HOT_LOOP: SpanShapeSet = SpanShapeSet::empty()
    .with(SpanShape::FnDecl)
    .with(SpanShape::HotLoop);

/// The span-shape annotation table (Issue 216, the codegram POC): `rule_id` →
/// the [`SpanShapeSet`] a span must intersect for the rule to stay in the
/// fan-out. The draft-side dispatch mask
/// (`draft::latent_matcher::span_shape::rule_admits`) consults this table
/// per Perf candidate; rules absent from the table are UNANNOTATED and admit
/// every span (safe default — the annotation roll-out is gradual and never a
/// cliff).
///
/// The draft→domains import direction is the established precedent
/// (`instantiation_rerank`/`headroom_probe` import domain proposers), so the
/// table lives beside the corpus it annotates — one home, no crosswalk copy.
/// A `rule_id` here that drifts from the corpus fails the crosswalk test below
/// loudly.
///
/// V1 rows (2026-11-07) are the SINGLE-SHAPE rules only — each row's
/// `buggy_code` lives entirely inside one shape, so the mask is provably
/// safe for it. Mixed-shape patterns (e.g. `usize-index-to-u32`: struct, fn
/// and loop in one pattern) are deliberately NOT annotated until the
/// multi-bit rows are justified by measured dispatch savings (the
/// annotation-priority map is issue 217 T9(b)'s curve).
///
/// Widening or re-bitting any row = a new registration: re-verify the row's
/// `buggy_code` shape claim + re-run the G2 cost leg before promotion.
#[cfg(feature = "span_shape_dispatch")]
#[must_use]
pub fn span_shape_annotations() -> &'static [(&'static str, SpanShapeSet)] {
    // layout: the pattern IS a type declaration — a fn/impl chunk cannot match.
    // async: the pattern is an async fn — a sync-only chunk cannot match.
    // hot-loop simd: the patterns are fns whose body is a for-loop — a chunk
    // with no fn and no loop cannot match (a bare type decl).
    SPAN_SHAPE_ANNOTATIONS
}

#[cfg(feature = "span_shape_dispatch")]
static SPAN_SHAPE_ANNOTATIONS: &[(&str, SpanShapeSet)] = &[
    ("layout-reorder", TYPE_DECL_ONLY),
    ("repr-u8-enum", TYPE_DECL_ONLY),
    ("box-large-enum-variant", TYPE_DECL_ONLY),
    ("async-future-size", FN_AND_ASYNC),
    ("simd-chunk", FN_AND_HOT_LOOP),
    ("chunks-exact", FN_AND_HOT_LOOP),
];

#[cfg(all(test, feature = "span_shape_dispatch"))]
mod span_shape_annotation_tests {
    use super::span_shape_annotations;

    /// The crosswalk pin: every annotated `rule_id` EXISTS in the seed corpus.
    /// A rename that leaves a stale table row fails here loudly (the
    /// corpus-binding crosswalk convention).
    #[test]
    fn every_annotated_rule_id_exists_in_the_seed_corpus() {
        let corpus = super::build_perf_seed_corpus();
        for (rule_id, shapes) in span_shape_annotations() {
            let hit = corpus
                .entries
                .iter()
                .find(|e| e.rule_id == *rule_id)
                .unwrap_or_else(|| panic!("stale annotation: rule `{rule_id}` left the corpus"));
            // The annotation must be non-empty (an empty set masks the rule
            // EVERYWHERE — the algebra makes `intersects(empty)` false).
            assert!(
                shapes.intersects(*shapes),
                "annotation for `{rule_id}` is the empty set"
            );
            assert_ne!(hit.fixed_code, "");
        }
    }
}
