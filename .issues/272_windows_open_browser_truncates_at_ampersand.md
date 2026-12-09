# 272 — Windows `open_browser` truncates every OAuth URL at the first `&`

**Status:** OPEN 2026-12-09 — filed by the riir-dapps Plan 063 lane (found while composing the Google login). Route: author here, verify on a 4090 (Windows) lane — the fix needs a real Windows run.
**Claimed:** zed-3087aff6@m3, 1796846603, expires 2026-12-11T20:03:00+00:00

## Defect

`src/kat_migrate_normal.rs` `open_browser` runs `cmd /C start "" <url>` on Windows. `cmd` parses `&` as a command separator, so an authorize URL like `https://accounts.google.com/o/oauth2/v2/auth?client_id=…&redirect_uri=…&code_challenge=…` opens only up to `?client_id=…`. The rest becomes a second shell command (it fails silently, or runs if it happens to be a name on PATH). Every browser-consent flow on Windows is affected: `login --provider google`, the GitHub device page, and the passkey page URL (its `#s=` fragment survives, but any future `&` would not).

The terminal also prints the full URL, so a user can paste it by hand. The defect is the auto-open.

## Fix

- [ ] Open via `rundll32 url.dll,FileProtocolHandler <url>` (no cmd parsing). Alternatively, escape each `&` as `^&` inside the `cmd /C start` argument. Prefer the rundll32 form: it does no shell metacharacter interpretation at all.
- [ ] A unit cell pins the argv shape per platform (no `cmd` on the Windows arm).
- [ ] Verify on the 4090: `cargo refine login --provider google` opens the full consent URL (all of `client_id`, `redirect_uri`, `code_challenge` present in the browser address bar).
