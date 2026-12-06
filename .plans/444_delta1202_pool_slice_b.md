# Plan 444 — the 12-02 delta-sweep staged pool, SLICE B (nominal Batch 460)

**Status:** LANDED 2026-12-07 as Batch 460 (zed-b460@m3, epoch 1796583335; claim dc61e4c8 discharged by the landing; record `.research/477` + the snapshot LANDING row). **Lease closed:** zed-b460@m3, epoch 1796583335, closed at the landing.

## Slice B — the work

- [x] T0 re-clone blobless at pins + byte-verify every quote + tip-drift disclosure
      (vllm tip b338d208: `429733c` detokenizer_utils.py + the 113-line test, `bf60474`
      scheduler.py + the five-arm test matrix; llamacpp tip 8e821c7: `a14280f` the
      ONE-line diff + `server_accept_replay`'s comment + body; thin rows `7650021` /
      `7d58ebd` / `cdaf1d9` / `eaa71ea` read + route/fold decided — all four consumed)
- [x] T1 dedup grep BOTH vocabularies at live HEAD (grid-stride-loop owns the
      coverage stub -> face; gpu_172 owns fence PLACEMENT -> this is fence PREDICATE
      -> rule; entries_gpu_178 R1 the consumer-side mirror -> provider-side rule;
      kl-penalty-exp-minus-d-cancellation owns the expm1 arm -> the log1p face;
      ane-prediction-gap the throughput pole; no owner on any new axis)
- [x] T2 author the entries (5 rules: sec R1 + kernel R2/R3 + rust_perf R4/R5;
      2 count-neutral faces F1 grid-stride + F2 softplus; every rule carries its
      adjudications in-rule both directions)
- [x] T3 fixtures standalone-compiled AND executed BEFORE entry (b460_sec 5/5 +
      b460 8/8 + b460_perf 8/8, debug AND -O zero warnings; the gates caught SIX
      authoring defects en route, ledger in Research 477)
- [x] T4 standing gates: domain lib tests 6 postures (4087/1089/4087/4118/4087/4593,
      all 0 failed) + clippy -D x4 postures clean + retrieval floors BOTH lanes HELD
      30/0 + fmt gate PASSED + pins_manifest --write AGREE + G1 census --full PASS
      311/0/858/1169 both censuses armed, store re-emitted
- [x] T5 count web one-landing (AGENTS heads + table rows + README + .docs/11_domains
      x3 + health_views x4 pins + the tree total + tests_02 x3 + tests_04/05 x5 + the
      kernel Dispatch header + 37 pins chains + router pin + the batch1 prefix pin)
- [x] T6 Research note 477 + snapshot LANDING row appended in the same commit
- [x] T7 landing commit + lease fold + teardown (.raw/delta1202 + /tmp scratch removed;
      df delta reported)
