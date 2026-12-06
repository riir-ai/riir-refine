# Plan 444 — the 12-02 delta-sweep staged pool, SLICE B (nominal Batch 460)

**Status:** claimed 2026-12-06T18:5xZ (zed-b460@m3, epoch 1796583335, expires 2026-12-08T18:55Z — the push is the arbiter). The staged pool's T0 freshness receipt 2026-12-07 (zed-b459@m3, Research 476). This batch executes SLICE B (the numerics sp-normalizer row + the serving/specdec pair + thin rows), restaged as the next mining window's head by the Batch 459 landing.

## Slice B — the work

- [ ] T0 re-clone blobless at pins + byte-verify every quote + tip-drift disclosure
      (vllm `429733c` detokenizer_utils.py + the 113-line test; llamacpp `a14280f` the
      ONE-line diff + `server_accept_replay`'s own comment; vllm `bf60474` scheduler.py +
      the five-arm test matrix; thin rows `7650021` / `7d58ebd` / `cdaf1d9` / `eaa71ea`
      read + route/fold decided)
- [ ] T1 dedup grep BOTH vocabularies at live HEAD (sp-normalizer → sec numerics/
      input-validation candidates; greedy-determinism → kernel_opt serving/specdec;
      bf60474 face-or-rule DECIDED vs the fence family — gpu_172 fence-PLACEMENT +
      the pdl-admission kin)
- [ ] T2 author the entries (routing decided at T0/T1; every rule carries its
      adjudications in-rule both directions)
- [ ] T3 fixtures standalone-compiled AND executed BEFORE entry (debug AND -O, zero
      warnings)
- [ ] T4 standing gates: domain lib tests at every posture + clippy −D postures +
      retrieval floors BOTH lanes + fmt gate + pins_manifest --write + G1 census
      (BOTH censuses armed if kernel_opt entries land — the Issue-260 discipline)
- [ ] T5 count web one-landing (AGENTS heads + README rows + .docs/11_domains live
      rows + health_views pins + tests_02–05 witnesses)
- [ ] T6 Research note 477 + snapshot LANDING row appended in the same commit
- [ ] T7 landing commit + lease fold + teardown (.raw clones + /tmp scratch removed;
      df delta reported)
