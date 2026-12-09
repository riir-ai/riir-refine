# 272 — Windows `open_browser` truncates every OAuth URL at the first `&`

**Status:** OPEN 2026-12-09 — filed by the riir-dapps Plan 063 lane (found while composing the Google login). Route: author here, verify on a 4090 (Windows) lane — the fix needs a real Windows run.
**Claimed:** zed-3087aff6@m3, 1796846603, expires 2026-12-11T20:03:00+00:00

## Defect

`src/kat_migrate_normal.rs` `open_browser` runs `cmd /C start "" <url>` on Windows. `cmd` parses `&` as a command separator, so an authorize URL like `https://accounts.google.com/o/oauth2/v2/auth?client_id=…&redirect_uri=…&code_challenge=…` opens only up to `?client_id=…`. The rest becomes a second shell command (it fails silently, or runs if it happens to be a name on PATH). Every browser-consent flow on Windows is affected: `login --provider google`, the GitHub device page, and the passkey page URL (its `#s=` fragment survives, but any future `&` would not).

The terminal also prints the full URL, so a user can paste it by hand. The defect is the auto-open.

## Fix

- [x] Open via `rundll32 url.dll,FileProtocolHandler <url>` (no cmd parsing). Alternatively, escape each `&` as `^&` inside the `cmd /C start` argument. Prefer the rundll32 form: it does no shell metacharacter interpretation at all. — LANDED `f3b70fa0e4c7` 2026-12-10 (the argv moved into `open_browser_argv`, one pure per-platform constructor; Windows arm = rundll32, no `cmd` in the path; macOS/Linux arms unchanged).
- [x] A unit cell pins the argv shape per platform (no `cmd` on the Windows arm). — LANDED same commit: `open_browser_argv_pins` (URL always ONE argv element; Windows arm asserts `rundll32` + `url.dll,FileProtocolHandler` + no `/C`/`start`; macOS arm asserts `open`; executes on its own platform — count 1 everywhere, never a green zero). Local: 1 passed at `--features kat_transport` (the module is cfg-gated — the default posture compiles it to nothing, the Issue-713 shape); clippy `-D` clean at both postures.
- [-] Verify on the 4090: the MACHINE half is GREEN — Windows-arm argv pin passed on real Windows (cell 6f197348, `01a25c74-1660`, exit 0; amo wide-verify ece3be9e also GREEN); the address-bar eyeball (`login --provider google` shows full `client_id`/`redirect_uri`/`code_challenge`) stays owner-adjacent. The cell also found + moved aside a foreign katgpt-rs workspace skeleton at Temp root (`Cargo.toml.stale-i272`) — see the HISTORY row.
