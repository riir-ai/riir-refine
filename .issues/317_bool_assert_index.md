# 317 — Indexed payloads can compare with bool without implementing Not
**Status:** In progress
**Claimed:** codex-quality@m3, 1798702924, expires 2027-01-02T06:42:04Z

The oracle-free bool_assert_comparison rule rewrote
`assert_eq!(report["profiles"]["gpu64"]["pass"], false)` to
`assert!(!report["profiles"]["gpu64"]["pass"])`. serde_json::Value supports
comparison to bool but fails E0600 under negation. Seal Tactics Plan 015 hit
this via cargo refine fix --no-verify with the automatic oracle disabled.

- [ ] Refuse direct and grouped indexing payloads on both sides and polarities.
- [ ] Pin refusal and positive controls, then document the fix.
