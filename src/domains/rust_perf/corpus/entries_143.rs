//! Batch 477 — the rxi/lite `rust_perf` transcription (Plan 456 / Research
//! 490; the UI-render/simd-raster family's SIXTH source and its FIRST
//! COMMAND-CACHE/dirty-rect ORCHESTRATION tier — the first five were raster
//! pipelines: blit → vello → slint → epaint → tiny-skia; this is the layer
//! ABOVE them). FOUR rules, `entries_143`, all from ONE source:
//!
//! github.com/rxi/lite @ `38bd9b3326c02e43f244623f97a622b11f074415` (master
//! tip at inspection 2026-12-09, MIT (c) 2020 rxi; the ~640-line C
//! immediate-mode text editor, the lite-xl fork's ancestor). T0 (this lane,
//! 2026-12-09): fresh shallow clone `.raw/lite`, pin == tip; the maintained
//! fork **lite-xl** `d7038464aa0d6f9df525f3165c6e3f670d5ad5a4` cloned
//! depth-30 for the P113 at-tip reads and REMOVED after recording. The
//! re-clone at batch T0 re-verified BOTH pins byte-exact (EMPTY two-pin
//! diffs, upstream unmoved). `src/rencache.c` (291 lines) is the pool row's
//! named mechanism — its own header (:4-7): "a cache over the software
//! renderer -- all drawing operations are stored as commands when issued.
//! At the end of the frame we write the commands to a grid of hash values,
//! take the cells that have changed since the previous frame, merge them
//! into dirty rectangles and redraw only those regions".
//!
//! R1 `fixed-cell-grid-unclamped-against-dynamic-surface` (arithmetic —
//! THE LEAD, suggestion-only NotBenchable-by-model): the fixed 80×50 grid
//! of 96 px cells (rencache.c:9-11, 4000 `unsigned` entries) is never sized
//! from or clamped to the surface, while every command rect IS clipped to
//! the screen first (`rencache_end_frame` intersects `cmd->rect` with `cr`,
//! which starts as `screen_rect`) — so a full-width rect gives
//! `x2 = W / CELL_SIZE` and ANY width ≥ 7680 (= `CELLS_X` × `CELL_SIZE`)
//! reaches phantom column 80 whose `cell_idx(80, y) = (y+1)·80` folds
//! those pixels' hashes into cell (0, y+1): the right-strip's changes are
//! tracked in the WRONG cell — the strip never lands in a dirty rect
//! (stale pixels) while cell (0, y+1) goes dirty every frame (persistent
//! phantom left-column repaints). The VERTICAL axis is the cheap reach:
//! any surface ≥ 4800 px tall gives `y2 ≥ 50` → `cell_idx(x, 50) = x+4000`
//! → an OOB WRITE past `cells_buf` with NO width requirement — portrait
//! 5K/6K panels (5120–6016 px tall) are ordinary hardware. The diagonal
//! corner (W ≥ 7680 ∧ H ≥ 4704) reaches `cell_idx(80, 49) = 4000` — one
//! past the end. BOTH the fencepost notes ride INSIDE the rule: the
//! exclusive-edge form `x2 = (r.x + r.width) / CELL_SIZE` hashes one extra
//! empty column for rects ending on a multiple of 96 (harmless over-repaint
//! inside the grid), and the scan bound `max_x = width / CELL_SIZE + 1`
//! overshoots by one at exact multiples (it reaches column 80 exactly when
//! W ≥ 7680; W = 7584 gives `max_x` = 80, in bounds — the exact-multiple scan
//! case is NOT out-of-bounds on its own). Downstream note: `push_rect`
//! fills `rect_buf[CELLS_X*CELLS_Y/2]` (2000) with no bounds check — an
//! in-bounds checkerboard worst case fills exactly 2000 and fits, so the
//! `rect_buf` overflow is a DOWNSTREAM effect of the out-of-grid cells, never
//! a separate rule. Fix: clamp x1–x2/y1–y2 to `[0, CELLS-1]` + the
//! `(edge−1)/CELL` inclusive form, or size the grid from the surface.
//! **P113: PRESENT at BOTH rxi/lite @ 38bd9b3 (rencache.c:172-184/:214-227)
//! AND lite-xl @ d7038464 (rencache.c:239-242/:283-284 identical)** — the
//! fork landed the command-buffer growth fix (`expand_command_buffer` +
//! `SDL_realloc` while-loop, :119-152) but missed the cell grid entirely: the
//! same arena-fix pattern applied to one buffer, missed on its sibling
//! buffer — two independent implementations carry the class.
//!
//! R2 `frame-command-arena-overflow-typed-grow-not-silent-drop`
//! (allocation — decision content; lite-xl's landed decision, transcribe
//! never a PR): the fixed 512 KiB BSS command arena
//! (`COMMAND_BUF_SIZE` rencache.c:12) returns NULL on overflow
//! (`push_command` :80-92 warns to stderr; every caller guards
//! `if (cmd)`). The load-bearing half is the INTERACTION with the diff
//! grid: a dropped command never hashes into the cells → the grid keeps
//! the PREVIOUS frame's hashes → the missing content is NOT detected as a
//! change → the hole persists until an UNRELATED command dirties those
//! cells. Silent drop in an immediate-mode + content-diff architecture =
//! persistent undetected content loss, not a one-frame glitch. lite-xl's
//! remedy: heap arena + `while`-grow (`CMD_BUF_RESIZE_RATE`), the residual
//! realloc-failure drop disclosed (now allocation-failure class).
//!
//! R3 `replay-command-cull-vs-dirty-rect` (dispatch — decision content,
//! BENCHABLE-shaped with the B475 fold clause PRE-REGISTERED): the replay
//! (rencache.c:239-269; lite-xl :305-331 identical shape) visits ALL
//! commands for EVERY dirty rect with no per-command intersection check;
//! the dominant per-visit cost is `ren_draw_text`'s full UTF-8 walk +
//! per-glyph `ren_draw_image` calls (pixel writes are clip-bounded; the
//! WALK is not). Fix space (sharp boundary in-rule): skip `DRAW_RECT`/
//! `DRAW_TEXT` whose OWN `cmd->rect` misses the dirty rect — drawn pixels ⊆
//! cmd->rect ∩ clip ⊆ cmd->rect, so the skip is observationally identical
//! regardless of clip state; **`SET_CLIP` and `FREE_FONT` must ALWAYS
//! execute** (a skipped `SET_CLIP` changes the sequential clip state later
//! commands rely on — the wrong cull). Regime: many commands × few dirty
//! rects (the common interactive frame); anti-regime: whole-screen
//! invalidation (the check is pure overhead — 4 int compares, disclosed).
//! UPSTREAM: ABSENT both repos.
//!
//! R4 `frame-content-hash-grid-diff` (caching — decision content, STAGED
//! AT DEMOTE RISK per the gate, the pre-agreed `entries_61` face fallback):
//! the umbrella — per-item hashes folded into a fixed region grid,
//! compared against the previous frame: content-addressed change detection
//! WITHOUT an event source (rencache.c:40-48 FNV-1a, :172-184 the fold,
//! :286-290 the two-buffer swap, :155-157 invalidate-on-resize).
//! `entries_61` `event-damage-map-selective-partition-skip-with-consumer-
//! hints` (Batch 329) is the event-PUSHED sibling (rectangles drained from
//! the event pump); THIS is content-PULLED (no events needed; catches
//! parameter changes no event reported). Compose-cite BOTH directions
//! in-rule + `entries_139` (the slint dirty-region inflation law — the
//! regions this produces need the alignment-inflate treatment). Anti-
//! regimes: nondeterministic content (timestamps/rand in draw calls →
//! every cell dirty every frame — the diff degrades to full repaint),
//! adversarial content (FNV collisions = persistent stale pixels — never
//! sync identity per the hasher-choice law).
//!
//! DROPS (recorded, never landed): `push_rect` greedy merge without fixpoint
//! (:187-198 — over-approximate dirty = safe over-repaint; annotation-only,
//! rides R1's context); lazy glyph-page bake jank (renderer.c:108-150 —
//! lite-xl REWROTE the font layer entirely, the shape is rxi-specific and
//! thin); `utf8_to_codepoint` robustness (renderer.c:42-56 — trusted editor
//! text, no untrusted intake, the sec class needs one); `FREE_FONT`
//! deferral-until-after-replay (:240/:276-284 — correct-by-design, a
//! positive note never a fix). The lite→egui provenance claim FAILED
//! verification at the gate and is dropped+disclosed (egui's README credits
//! Dear `ImGui`; Emigui 2019 predates lite 2020).
//!
//! FACES (count-neutral, on their OWNERS in their own files): F1 the
//! blend-alpha-shift-256-bias face on `entries_138` (renderer.c:250-266 —
//! the `>>8` on a 255-weighted sum divides by 256; tiny-skia's lowp REFUSED
//! the shift for exactness — the two poles of one family) · F2 the
//! fnv-for-self-comparison face on `hasher-choice-by-key-provenance` (B414;
//! adversary absent, collision cost = one stale pixel) · F3 the
//! record-time-clip-cull face on `entries_61` (lite-xl :186-188
//! `!rects_overlap(last_clip_rect, rect)` — skip-at-intake, absent in rxi).
//!
//! THE GATE (verdict session `330a281a-7e6f-4ca8-a1e3-129c7c7a14f3`, round
//! 1 REVISE with the R1 framing correction folded — capacity-not-fencepost,
//! the vertical reach, the scan-arm rewording, the `rect_buf` downstream note
//! — R2/R3/R4/faces/drops AGREE, no second round per the reviewer).
//!
//! NOTHING INVENTED — every quote read at the clones at the pins by this
//! lane (T0 duty, 2026-12-09); both OOB thresholds re-derived by
//! independent arithmetic at the gate. Plan 456 / Research 490. Batch 477.
//! Session: zed-continuation@m3, epoch 1796790801.

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b477_rules() -> Vec<PerfRule> {
    vec![
        // ── R1 — the fixed cell grid never clamped to the dynamic surface
        // (THE LEAD). ────────────────────────────────────────────────────
        PerfRule {
            rule_id: "fixed-cell-grid-unclamped-against-dynamic-surface".to_string(),
            name: "a change-detection cell grid whose dimensions are FIXED constants (80×50 cells of 96 px = 7680×4800) while the surface it indexes is DYNAMIC — commands are screen-clipped before the grid is touched, so a full-width rect gives column index W/96 and ANY width ≥ 7680 reaches phantom column CELLS_X whose row-major index folds into an unrelated cell of the NEXT row (the right strip's changes tracked in the wrong cell: the strip itself never lands in a dirty rect — stale pixels — while the phantom cell goes dirty every frame: persistent phantom repaints), and ANY height ≥ 4800 gives row index H/96 ≥ CELLS_Y whose index x + CELLS_Y·CELLS_X is PAST THE ARRAY END (an OOB write into adjacent static storage — portrait 5K/6K panels at 5120-6016 px tall are ordinary hardware, no width requirement) → clamp the cell span to [0, CELLS-1] on BOTH axes AND derive the inclusive end index as (edge − 1) / CELL (the exclusive-edge divide over-advances one cell exactly at multiples of CELL), or size the grid from the surface; a scan bound of extent/CELL + 1 is the same class (it overshoots by one at exact multiples — reaching the phantom column exactly when extent ≥ CELLS·CELL)".to_string(),
            category: "arithmetic".to_string(),
            buggy_code: r"// THE INCUMBENT SHAPE (rxi/lite rencache.c, transcribed as a neutral
// std-only model): a FIXED cell grid of 80x50 cells, each 96 px, tracks
// which screen regions changed between frames. Every draw command is
// recorded, clipped to the screen, then hashed into EVERY cell its rect
// overlaps. At frame end the grid is compared against the previous frame
// and changed cells merge into dirty rects that get repainted.
pub const CELLS_X: usize = 80;
pub const CELLS_Y: usize = 50;
pub const CELL: i32 = 96;
const N_CELLS: usize = CELLS_X * CELLS_Y;

#[derive(Clone, Copy)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

// The screen clip happens BEFORE the grid is touched: the caller
// intersects each command rect with the screen rect first.
pub fn clip_to_screen(r: Rect, screen_w: i32, screen_h: i32) -> Rect {
    let x1 = r.x.max(0);
    let y1 = r.y.max(0);
    let x2 = (r.x + r.w).min(screen_w);
    let y2 = (r.y + r.h).min(screen_h);
    Rect { x: x1, y: y1, w: (x2 - x1).max(0), h: (y2 - y1).max(0) }
}

fn cell_idx(x: usize, y: usize) -> usize {
    x + y * CELLS_X
}

// THE DEFECT: the exclusive right/bottom edges divided WITHOUT the -1,
// and the resulting cell indices never clamped to the grid. The command
// was already clipped to the screen, so a full-width rect on a 7700-px
// surface ends at x + w == 7700: x2 = 7700 / 96 = 80 == CELLS_X — the
// loop below writes cells[80 + y * 80], which is cell (0, y+1) of the
// NEXT ROW: an unrelated cell receives this command's hash. On a
// 5120-px-tall portrait panel y2 = 5120 / 96 = 53 >= CELLS_Y: the y loop
// walks to 53 and writes cells[x + 53 * 80] = cells[x + 4240] — 240
// entries PAST the 4000-element array, into whatever the linker placed
// next in .bss.
pub fn update_overlapping_cells_unclamped(cells: &mut [u32; N_CELLS], r: Rect, h: u32) {
    let x1 = (r.x / CELL) as usize;
    let y1 = (r.y / CELL) as usize;
    let x2 = ((r.x + r.w) / CELL) as usize; // exclusive edge, no clamp
    let y2 = ((r.y + r.h) / CELL) as usize; // exclusive edge, no clamp
    for y in y1..=y2 {
        for x in x1..=x2 {
            let idx = cell_idx(x, y);
            cells[idx] = cells[idx].wrapping_add(h); // OOB when x >= 80 or y >= 50
        }
    }
}

// The scan has the mirrored bound: extent / CELL + 1 — at an exact
// multiple (7680) this is 81 columns for an 80-column grid.
pub fn scan_changed_cells_unclamped(cells: &[u32; N_CELLS], prev: &[u32; N_CELLS], screen_w: i32, screen_h: i32, dirty: &mut Vec<(usize, usize)>) {
    let max_x = (screen_w / CELL) as usize + 1;
    let max_y = (screen_h / CELL) as usize + 1;
    for y in 0..max_y {
        for x in 0..max_x {
            let idx = cell_idx(x, y); // OOB reads/writes at x >= 80 or y >= 50
            if cells[idx] != prev[idx] {
                dirty.push((x, y));
            }
        }
    }
}

pub fn record_command_incumbent(cells: &mut [u32; N_CELLS], cmd: Rect, screen_w: i32, screen_h: i32, h: u32) {
    let r = clip_to_screen(cmd, screen_w, screen_h);
    if r.w == 0 || r.h == 0 {
        return;
    }
    update_overlapping_cells_unclamped(cells, r, h);
}".to_string(),
            fixed_code: r"// THE FIX (three parts, each fixture-armed):
//  1. CLAMP the cell span to [0, CELLS-1] on BOTH axes — an
//     out-of-grid command (impossible once the surface is sized to the
//     grid, real when the surface exceeds it) degrades to tracking its
//     in-grid overlap instead of corrupting the neighbour row or
//     running past the array.
//  2. The INCLUSIVE end index is (edge - 1) / CELL: a rect ending
//     exactly on a multiple of CELL covers the previous cell as its
//     last, never one past it. The exclusive-edge divide over-advances
//     exactly at multiples — inside the grid that is a harmless extra
//     empty column hashed (a small over-repaint), at the grid edge it is
//     the phantom column.
//  3. The scan bound derives from the GRID, not the surface:
//     min(extent/CELL ceiling, CELLS) — the grid is the authoritative
//     extent of what is tracked; surface pixels beyond it have no cell.
//     The general contract: EITHER the grid is sized from the surface
//     (derive CELLS_X/Y at resize, like the command buffer is grown) OR
//     the span is clamped — a fixed grid indexing an unclamped dynamic
//     span is the defect shape.
pub const CELLS_X: usize = 80;
pub const CELLS_Y: usize = 50;
pub const CELL: i32 = 96;
const N_CELLS: usize = CELLS_X * CELLS_Y;

#[derive(Clone, Copy)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

pub fn clip_to_screen(r: Rect, screen_w: i32, screen_h: i32) -> Rect {
    let x1 = r.x.max(0);
    let y1 = r.y.max(0);
    let x2 = (r.x + r.w).min(screen_w);
    let y2 = (r.y + r.h).min(screen_h);
    Rect { x: x1, y: y1, w: (x2 - x1).max(0), h: (y2 - y1).max(0) }
}

fn cell_idx(x: usize, y: usize) -> usize {
    x + y * CELLS_X
}

// Inclusive edge -> last covered cell: (edge - 1) / CELL, then clamp.
// An empty rect (edge == start) is refused by the caller's w/h check.
fn cell_span(start: i32, edge: i32, cells_n: usize) -> (usize, usize) {
    let first = (start / CELL).clamp(0, cells_n as i32 - 1) as usize;
    let last = if edge <= start {
        first
    } else {
        (((edge - 1) / CELL).clamp(0, cells_n as i32 - 1)) as usize
    };
    (first, last)
}

pub fn update_overlapping_cells_fixed(cells: &mut [u32; N_CELLS], r: Rect, h: u32) {
    let (x1, x2) = cell_span(r.x, r.x + r.w, CELLS_X);
    let (y1, y2) = cell_span(r.y, r.y + r.h, CELLS_Y);
    for y in y1..=y2 {
        for x in x1..=x2 {
            let idx = cell_idx(x, y);
            cells[idx] = cells[idx].wrapping_add(h); // always in [0, 4000)
        }
    }
}

pub fn scan_changed_cells_fixed(cells: &[u32; N_CELLS], prev: &[u32; N_CELLS], screen_w: i32, screen_h: i32, dirty: &mut Vec<(usize, usize)>) {
    // The grid bounds what is tracked — the surface extent only shrinks it.
    let max_x = (((screen_w / CELL) as usize + 1).min(CELLS_X)).max(1);
    let max_y = (((screen_h / CELL) as usize + 1).min(CELLS_Y)).max(1);
    for y in 0..max_y {
        for x in 0..max_x {
            let idx = cell_idx(x, y);
            if cells[idx] != prev[idx] {
                dirty.push((x, y));
            }
        }
    }
}

pub fn record_command_fixed(cells: &mut [u32; N_CELLS], cmd: Rect, screen_w: i32, screen_h: i32, h: u32) {
    let r = clip_to_screen(cmd, screen_w, screen_h);
    if r.w == 0 || r.h == 0 {
        return;
    }
    update_overlapping_cells_fixed(cells, r, h);
}

// THE DOWNSTREAM NOTE (same rule, never a second rule): the dirty-rect
// merge buffer rect_buf[CELLS_X*CELLS_Y/2] (2000) is filled with no
// bounds check. An in-bounds checkerboard worst case fills exactly 2000
// and fits; once OUT-OF-GRID cells exist (the defect above) the phantom
// writes can push the count past capacity — a SECOND OOB downstream of
// the first. Fixing the grid removes the feeder; the buffer bound is the
// same class and should be asserted or grown in the same change.".to_string(),
            context_notes: Some("B — suggestion-only NotBenchable-by-model (a correctness class: the harm is an OOB write into adjacent .bss + wrong-cell change tracking; a latency bar would price the clamp's 4 int ops, not the defect — the fixture proves the arithmetic, never a timing). THE LEAD of the batch. SOURCE: github.com/rxi/lite @ 38bd9b3326c02e43f244623f97a622b11f074415 (MIT (c) 2020 rxi; master tip at inspection 2026-12-09, T0 shallow clone re-verified EMPTY two-pin diff), src/rencache.c — the grid constants :9-11 (CELLS_X 80, CELLS_Y 50, CELL_SIZE 96: a FIXED 4000-cell grid of 96 px cells = 7680x4800 px of coverage, never sized from the surface), update_overlapping_cells :172-184 (x1..x2/y1..y2 from the EXCLUSIVE right/bottom edges divided by CELL_SIZE, no clamp), the scan :214-227 (max_x = screen_rect.width / CELL_SIZE + 1, max_y ditto), rect_buf :30 (CELLS_X*CELLS_Y/2 = 2000, push_rect :187-198 fills it with no bounds check). THE MECHANISM IS CAPACITY, NOT FENCEPOST (the gate's correction, session 330a281a, recorded): every command rect is screen-clipped BEFORE the grid is touched (rencache_end_frame :204-212 intersects cmd->rect with cr, which starts as screen_rect; SET_CLIP :116-119 is screen-clipped too), so a full-width rect gives x2 = W/96 and ANY width >= 7680 (7700, 7688 — NO divisibility requirement) reaches phantom column 80 whose cell_idx(80, y) = (y+1)*80 folds the right-strip pixels' hashes into cell (0, y+1) of the NEXT ROW — the strip's changes tracked in the wrong cell: the strip itself never lands in a dirty rect (STALE PIXELS on the right edge when its content changes) while cell (0, y+1) compares dirty every such frame (persistent phantom left-column repaints). THE VERTICAL AXIS IS THE CHEAP REACH (the gate's correction — the 'rare >=8K-wide' framing was WRONG and is dropped): any surface >= 4800 px tall gives y2 >= 50 and the y loop writes cells[x + 50*80] = cells[4000+x] — an OOB WRITE past the 4000-element static array with NO width requirement; portrait-mounted 5K/6K panels (5120-6016 px tall at native pixels) are ordinary hardware. The DIAGONAL corner: W >= 7680 AND H >= 4704 reaches cell (80, 49) -> idx 4000, one past the end. Both thresholds re-derived by independent arithmetic at the gate (this session: H=5120 -> cell_idx(0,53) = 4240 OOB; W=7700 -> x2 = 80 = phantom; cell_idx(80,49) = 4000). THE TWO NOTES INSIDE THE RULE (never headline): (1) the exclusive-edge form (edge)/CELL hashes one extra EMPTY column for rects ending on a multiple of 96 INSIDE the grid — a harmless small over-repaint; (2) the scan bound extent/CELL + 1 overshoots by one at exact multiples — it reaches column 80 exactly when W >= 7680 (7584 gives max_x = 80, in bounds): the exact-multiple scan case is NOT out-of-bounds on its own. THE DOWNSTREAM NOTE (the gate's addition, rides R1): push_rect fills rect_buf[2000] with no bounds check — an in-bounds checkerboard worst case fills exactly 2000 and fits (diagonal cells never merge under the >= overlap predicate's corner-touch form... actually corner-touching cells DO merge under rects_overlap's >=, which is why the worst case stays at exactly capacity); once out-of-grid cells exist the phantom writes can push the count past capacity — a SECOND OOB downstream of the first; fixing the grid removes the feeder, the buffer bound is the same class. THE FIX: clamp the span to [0, CELLS-1] both axes + the inclusive (edge-1)/CELL form + a scan bound derived from min(ceiling, CELLS) — or size the grid from the surface at resize (the command-buffer's own growth pattern, which lite-xl DID apply — to the WRONG buffer). THE P113 (at BOTH pins, re-verified 2026-12-09): rxi/lite @ 38bd9b3 rencache.c:172-184/:214-227 AND the maintained fork lite-xl @ d7038464 rencache.c:239-242/:283-284 carry the IDENTICAL unclamped form and the same fixed grid — the fork landed expand_command_buffer + SDL_realloc growth (:119-152) for the command arena but missed the cell grid entirely: the same arena-fix pattern applied to one buffer, missed on its sibling buffer; two independent implementations carry the class, and an upstream PR would carry it as a CORRECTNESS change (OOB + stale pixels), never a perf claim — the pr skill gates it. REGIME: any fixed-dimension region/cell grid indexing a dynamic extent (dirty-rect change detection, spatial hash bins over a dynamic world, tile caches over a resizable canvas, chunk grids over streaming buffers). ANTI-REGIMES: grids already sized/derived from the extent (the len_derived genus's working form); spans already clamped at the API boundary; adversarial-content grids (this rule is the arithmetic-capacity axis — the CONTENT axis is R4's). DEDUP (live greps 2026-12-09 + re-run at authoring): 'fencepost|exclusive.(bound|edge)' zero rust_perf owners (one sec fixture comment only); 'off.by.one' hits are entries_138's div255 rounding census + entries_71's u16 lane bound + sec's edit-index addressing — different axes; len_derived_binding_audit (the katgpt-rs gate) is the INVERSE genus (dimensions derived FROM a buffer's declared size; this is FIXED dimensions against a dynamic extent); the arithmetic category's invariant-division family (entries_03) is value-transform, not index-bound. UPSTREAM: ABSENT as a fix at both pins (open fix space); the lite-xl fork is ACTIVE and merges PRs — the pr lane is live for BOTH repos, rxi's own repo semi-dormant. Fixture: b477_perf_fixtures.rs f477_r1a-r1d (the three harm tiers at the named thresholds + the fixed-form clamp + the scan bound + the rect_buf downstream note arm). Plan 456 / Research 490. Batch 477. GATE: session 330a281a-7e6f-4ca8-a1e3-129c7c7a14f3 round 1 REVISE, the R1 framing corrections folded (capacity-not-fencepost, the vertical reach, the scan arm, the rect_buf note), no second round per the reviewer.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R2 — the command arena overflow: typed grow, never silent
        // drop. ──────────────────────────────────────────────────────────
        PerfRule {
            rule_id: "frame-command-arena-overflow-typed-grow-not-silent-drop".to_string(),
            name: "a per-frame command/record arena feeding a content-diff pipeline overflows its FIXED capacity and the push path returns NULL with only a stderr warning while every caller guards `if (cmd)` — the command is silently dropped from the frame AND (the load-bearing half) its bytes never hash into the diff grid, so the grid keeps the PREVIOUS frame's hashes for those cells and the missing content is NOT detected as a change: the hole persists until an UNRELATED command dirties those cells — silent drop in a record-then-diff architecture is persistent undetected content loss, not a one-frame glitch → grow the arena (typed, bounded, heap-backed — the failure mode becomes allocation-failure class, still disclosed, never a silent content hole), or refuse the frame loud (flush + full invalidate) — never a capacity-sized-to-hope BSS buffer whose overflow is a warn-and-continue".to_string(),
            category: "allocation".to_string(),
            buggy_code: r#"// THE INCUMBENT SHAPE (rxi/lite rencache.c, transcribed as a neutral
// std-only model): all of a frame's draw commands are appended into ONE
// fixed 512 KiB static buffer; a variable-size command (a text draw with
// its bytes inline) can overflow it.
pub const MAX_CMDS: usize = 512 * 1024;

#[derive(Clone, Copy)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

pub struct Command {
    pub kind: u8,
    pub rect: Rect,
    pub color: u32,
    // text bytes inline, command-size prefixed — modelled as a payload
    pub payload: Vec<u8>,
}

pub struct CommandBuf {
    buf: Vec<Command>, // stands in for the flat arena + size prefix
    used_bytes: usize,
}

impl CommandBuf {
    pub fn new() -> CommandBuf {
        CommandBuf { buf: Vec::new(), used_bytes: 0 }
    }

    // THE DEFECT: on overflow, warn and return None. The caller's
    // `if let Some(cmd)` guard then silently skips the draw. Because the
    // command never exists, the frame-end hash pass never folds it into
    // the change-detection grid — so the grid's cell hashes for that
    // region equal LAST frame's, the content difference goes UNDETECTED,
    // and the dropped text stays missing until some other command
    // happens to dirty the same cells. A warning to stderr is not a
    // recovery: the FRAME STILL COMMITS with the hole.
    pub fn push_incumbent(&mut self, cmd: Command, size: usize) -> Option<()> {
        if self.used_bytes + size > MAX_CMDS {
            eprintln!("warning: exhausted command buffer");
            return None; // the caller draws nothing; the diff never learns
        }
        self.used_bytes += size;
        self.buf.push(cmd);
        Some(())
    }

    pub fn frame_end_hash_fold_incumbent(&self, cells: &mut [u32], fold: impl Fn(&Command) -> u32) {
        for cmd in &self.buf {
            let h = fold(cmd);
            // fold h into every cell cmd->rect overlaps (modelled):
            let idx = (cmd.rect.x as usize / 96).min(cells.len() - 1);
            cells[idx] = cells[idx].wrapping_add(h);
        }
        self.buf.clear();
        self.used_bytes = 0;
    }
}"#.to_string(),
            fixed_code: r#"// THE FIX (the fork's landed decision, transcribed): the arena is
// heap-backed and GROWS — a while-loop doubles until the command fits;
// the residual failure is a real allocation failure, typed and loud, and
// the CONTRACT stays "every accepted frame records every command". The
// two decisions in the fix space:
//  - GROW (lite-xl's choice): capacity stops being a design constant;
//    the failure mode moves to the allocator, where OOM is already a
//    loud typed event. Cost: the buffer is heap-resident and can grow
//    unboundedly under a pathological frame — bound it (a hard ceiling
//    that refuses the frame loud) if the input is not trusted.
//  - REFUSE THE FRAME LOUD (the alternative shape): keep the fixed
//    arena, and on overflow DISCARD THE WHOLE FRAME + full invalidate
//    (the diff grid resets, the next frame repaints everything) — the
//    content loss becomes a visible one-frame flash, never a persistent
//    hole. Correct for hard-realtime or no-alloc contexts.
// EITHER restores the invariant the silent drop breaks: a committed
// frame's diff grid reflects every command the frame issued.
pub struct CommandBuf {
    buf: Vec<Command>,
    used_bytes: usize,
    hard_cap: usize, // the bounded-growth ceiling (input-dependent)
}

pub enum PushError {
    /// The frame is refused loud: the caller discards it and
    /// full-invalidates so the next frame repaints everything.
    FrameRefused,
}

impl CommandBuf {
    pub fn with_cap(hard_cap: usize) -> CommandBuf {
        CommandBuf { buf: Vec::new(), used_bytes: 0, hard_cap }
    }

    // GROW-UNTIL-FITS (the fork's while-loop shape), with the typed
    // loud refusal as the bounded ceiling. Never None-and-continue.
    pub fn push_fixed(&mut self, cmd: Command, size: usize) -> Result<(), PushError> {
        while self.used_bytes + size > self.buf.capacity() && self.buf.capacity() < self.hard_cap {
            self.buf.reserve(self.buf.capacity().max(64) * 2);
        }
        if self.used_bytes + size > self.hard_cap {
            return Err(PushError::FrameRefused); // loud, typed, caller invalidates
        }
        self.used_bytes += size;
        self.buf.push(cmd);
        Ok(())
    }

    pub fn frame_end_hash_fold_fixed(&mut self, cells: &mut [u32], fold: impl Fn(&Command) -> u32) {
        for cmd in &self.buf {
            let h = fold(cmd);
            let idx = (cmd.rect.x as usize / 96).min(cells.len() - 1);
            cells[idx] = cells[idx].wrapping_add(h);
        }
        self.buf.clear();
        self.used_bytes = 0;
    }
}

// The refusal caller (the loud path): the frame never commits with a
// hole — it is discarded wholesale and the diff invalidated.
pub fn run_frame_fixed(buf: &mut CommandBuf, cells: &mut [u32], cmds: Vec<(Command, usize)>, fold: impl Fn(&Command) -> u32) -> bool {
    for (cmd, size) in cmds {
        if buf.push_fixed(cmd, size).is_err() {
            // refuse the WHOLE frame: the diff grid resets so the next
            // frame repaints everything — a visible one-frame flash,
            // never a persistent silent hole.
            cells.fill(0);
            buf.buf.clear();
            buf.used_bytes = 0;
            return false;
        }
    }
    buf.frame_end_hash_fold_fixed(cells, fold);
    true
}"#.to_string(),
            context_notes: Some("B- DECISION CONTENT (lite-xl's landed decision, transcribed — NEVER a PR lead; the P113 fold: the fix is PRESENT at the fork), suggestion-only NotBenchable-by-domain (the harm is persistent content loss + a stderr warning; no latency axis the validator can price). SOURCE: rxi/lite @ 38bd9b3 src/rencache.c:12 (COMMAND_BUF_SIZE 1024*512 — a FIXED BSS char array) + push_command :80-92 (overflow -> fprintf stderr warning -> return NULL; EVERY caller guards if (cmd): free_font :110-113, set_clip :116-119, draw_rect :122-129, draw_text :132-152) — the command is silently absent from the frame AND the frame-end hash pass (:201-212) never sees it, so the diff grid's cells keep the PREVIOUS frame's hashes: the change-detection pass (:214-227) reads the missing content's region as UNCHANGED — the hole persists until an unrelated command dirties those cells. THE LOAD-BEARING HALF is that interaction (the fixture's falsifier: a dropped command's cells compare CLEAN next frame — the persistence mechanism, not the drop), disclosed in Research 490 and gate-agreed. THE LANDED UPSTREAM DECISION (lite-xl @ d7038464 rencache.c:119-152): expand_command_buffer (SDL_realloc at CMD_BUF_RESIZE_RATE growth) inside a while-loop push_command that grows until the command fits; the residual realloc-failure path STILL returns NULL (drops) — but now the failure is allocation-failure class (true OOM), a categorically different and disclosed event than a fixed capacity sized to hope. TRANSCRIPTION LAW: the fork's decision, cited as their landed choice; the outbound-PR lane is closed for this rule (the fork already did it; rxi's own repo could take it but the same gate noted the repo is semi-dormant). REGIME: per-frame record arenas feeding ANY diff/change-detection consumer (immediate-mode UI command caches, draw-list builders, journal/append logs feeding delta readers). ANTI-REGIMES: arenas whose consumer re-reads the full buffer every cycle (the drop IS detected — the diff is not hash-based); buffers with hard real-time no-alloc contracts (take the REFUSE-THE-FRAME-LOUD arm — the rule carries both shapes); untrusted-input arenas (grow must carry the hard ceiling — the rule's bounded-growth clause). DEDUP (re-run at authoring 2026-12-09): 'arena.?overflow|silent.?drop|grow.?not.?drop' — entries_133's fail-and-report teardown is the fail-loud GENUS at a different sink (resource teardown/custody, dial9) — compose-cite in-rule, never merge; 'reserve-then-commit' entries_58 owns capacity ACCOUNTING before commit (checked-not-reserved polarity); 'bounded-batch-buffer-pool' entries_06 owns RECYCLING of bounded buffers, not overflow semantics; 'command.?buf' hits are the ane corpus's ANE command-buffer timeline (a different device surface). UPSTREAM: PRESENT at the fork (their decision), ABSENT at rxi. Fixture: b477_perf_fixtures.rs f477_r2 (the persistence arm: the dropped command's cells compare CLEAN vs the growable twin's fold — the falsifier; + the loud-refusal arm). Plan 456 / Research 490. Batch 477. FACE (Batch 649 — Plan 650 / Research 653, count-neutral — the CLAMP-AND-PROVE pole, diffusionstudio/procedural-webgpu-vegitation @ `0aa45e9ddb3008472da2518be7f75d680aa9022c` MIT, quotes byte-verified at the pin 2027-01-01): the OPPOSITE pole of this rule's fixed-arena axis — where this rule GROWS the arena with a typed event when the worst case was under-declared, the ravine shapes PRE-SIZE to the derived exact bound and SELF-CLAMP the producer so the grow arm never fires: lens.rs:67 verbatim 'for _ in 0..count.min(LIMIT - self.drops.len())' (the lens-port drop scatter's loop bound IS the remaining room — work past the budget is dropped at the count level, never a mid-write truncation), the exact-size declarations derive from layout constants (drift.rs:23 SURFACE_BYTES = 4·(PREFIX + SLOTS + 2·COUNT·9); render.rs:1507 film buffer 6·LIMIT·24 B), every build asserts the bound (drift.rs:47 'debug_assert!(sheet.len() * 4 <= SURFACE_BYTES);') and the buffer-cap tests PIN it (tests.rs:648/684/704 — mesh verts × stride, index slices, the roots table, each under the 256 MiB platform bound). The GPU-side escalation clause the face carries: the caps ARE the wgpu default maxBufferSize — a data set that would exceed it PARTITIONS across buffers/draw calls rather than growing; the clamp-and-prove pair (derived constant + assert + cap test) is what makes the partition decision decidable up front. The two poles are the two-regime pair of the fixed-arena identity axis (grow-when-under-declared vs clamp-when-bounded; wasm32's never-shrinking linear memory is where the clamp pole's urgency is absolute — the companion rule `wasm-arena-pre-size-exact-bound` entries_229 lands the platform-narrow form). Count-neutral.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R3 — the replay dispatch cull. ─────────────────────────────
        PerfRule {
            rule_id: "replay-command-cull-vs-dirty-rect".to_string(),
            name: "a recorded-command replay loop that, for EVERY dirty rect, walks ALL recorded commands with no per-command intersection check — the pixel writes are clip-bounded but the PER-VISIT COST is not (a text command's full UTF-8 decode + per-glyph dispatch runs to completion even when the dirty rect misses the command entirely), so the frame pays O(commands × dirty_rects × text_len) for work whose observable output is empty → cull DRAW commands whose OWN recorded rect misses the dirty rect before dispatch (drawn pixels ⊆ cmd.rect ∩ current-clip ⊆ cmd.rect, so the skip is observationally identical regardless of clip state) while STATE commands (clip changes, resource frees) ALWAYS execute — a skipped clip command changes the sequential clip state later commands rely on, which is the wrong cull".to_string(),
            category: "dispatch".to_string(),
            buggy_code: r"// THE INCUMBENT SHAPE (rxi/lite rencache.c end_frame, transcribed as a
// neutral std-only model): commands were recorded all frame; the change-
// detection grid produced 1..K dirty rects; each dirty rect is repainted
// by walking EVERY command and re-issuing it under the rect's clip.
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    SetClip,
    DrawRect,
    DrawText,
    FreeFont,
}

#[derive(Clone)]
pub struct Command {
    pub kind: Kind,
    pub rect: (i32, i32, i32, i32), // x, y, w, h — the command's OWN extent
    pub clip: Option<(i32, i32, i32, i32)>, // SetClip's rect
    pub text: Vec<u32>, // codepoints — the walk cost stands in for UTF-8
}

fn overlap(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)) -> bool {
    let (ax, ay, aw, ah) = a;
    let (bx, by, bw, bh) = b;
    bx + bw >= ax && bx <= ax + aw && by + bh >= ay && by <= ay + ah
}

// THE DEFECT: no per-command check. Every dirty rect replays every
// command. The `draw` call clips its WRITES to `dirty`, but the modelled
// `walk` (the UTF-8 decode + glyph dispatch the real ren_draw_text does
// before any pixel work) runs to completion per command per rect — for a
// cursor-blink frame (one small dirty rect) that is the whole frame's
// text re-walked to repaint 96x96 pixels.
pub fn replay_incumbent(cmds: &[Command], dirty_rects: &[(i32, i32, i32, i32)], visits: &mut u64, walked: &mut u64) {
    for dirty in dirty_rects {
        for cmd in cmds {
            *visits += 1;
            match cmd.kind {
                Kind::SetClip => {
                    // narrow the clip (state command — cheap but the walk
                    // pattern is the point: EVERY command is visited)
                }
                Kind::DrawRect => {
                    // clipped writes; nothing else
                }
                Kind::DrawText => {
                    // the full text walk happens HERE even when `dirty`
                    // misses cmd.rect entirely:
                    for _cp in &cmd.text {
                        *walked += 1; // stands in for the glyph dispatch
                    }
                }
                Kind::FreeFont => {}
            }
        }
    }
}".to_string(),
            fixed_code: r"// THE FIX: cull DRAW commands by their OWN rect vs the dirty rect
// before dispatch; STATE commands always execute. The observational-
// identity argument (pinned in-rule): a draw's written pixels are a
// subset of cmd.rect intersected with the current clip, which is itself
// a subset of cmd.rect — so if cmd.rect misses the dirty rect, the
// command writes nothing inside it whether or not it runs, and skipping
// it changes no pixel. A SetClip, by contrast, changes the SEQUENTIAL
// clip state that LATER commands draw under: skipping one whose rect
// misses this dirty rect would let a later overlapping command draw
// under the WRONG (wider) clip — visibly different. So: draws cull,
// state commands never do. FreeFont also always runs (deferred
// destruction; it has no rect).
pub fn replay_fixed(cmds: &[Command], dirty_rects: &[(i32, i32, i32, i32)], visits: &mut u64, walked: &mut u64) {
    for dirty in dirty_rects {
        for cmd in cmds {
            match cmd.kind {
                // STATE commands: always execute (the clip chain and the
                // deferred frees are sequential state, not draw work).
                Kind::SetClip | Kind::FreeFont => {
                    *visits += 1;
                }
                Kind::DrawRect | Kind::DrawText => {
                    // THE CULL: the command's own extent vs this rect.
                    if !overlap(cmd.rect, *dirty) {
                        continue; // observationally identical: writes ⊆ cmd.rect
                    }
                    *visits += 1;
                    if cmd.kind == Kind::DrawText {
                        for _cp in &cmd.text {
                            *walked += 1;
                        }
                    }
                }
            }
        }
    }
}

// REGIME: many commands × few dirty rects (the common interactive frame:
// a cursor blink dirties one cell; the cull keeps only the commands
// overlapping that cell). ANTI-REGIME: whole-screen invalidation
// (resize/invalidate) — every rect intersects every command and the
// check is pure overhead (4 int compares per command per rect:
// negligible, disclosed, never claimed as free).".to_string(),
            context_notes: Some("B- DECISION CONTENT, BENCHABLE-SHAPED with the B475 fold clause PRE-REGISTERED — the synthetic replay harness (exact visit-count axis + ns axis) runs at the batch's GOAT cell; the fold clause binds NOW: if the modeled ns win does not survive the harness-vs-real-frame gap (the B475/Bench-178 isolated-axis lesson — the modeled harness may over-represent the replay share of the real frame's cost), bench_spec retracts to decision content NotBenchable-by-domain and the retraction lands WITH the batch, never argued. SOURCE: rxi/lite @ 38bd9b3 src/rencache.c:239-269 — the redraw loop (for i in 0..rect_count { ren_set_clip_rect(r); while next_command(&cmd) { switch (cmd->type) ... } }) visits EVERY command for EVERY dirty rect with NO per-command intersection check; the per-visit cost for DRAW_TEXT is ren_draw_text's full UTF-8 decode + per-glyph ren_draw_image dispatch (renderer.c:336-352 — the walk runs before any clip-bounded pixel work); the pixel writes are clip-bounded but the WALK is not. THE FIX SPACE (sharp boundary, gate-agreed): skip DRAW_RECT/DRAW_TEXT whose OWN cmd->rect misses the dirty rect — drawn pixels ⊆ cmd->rect ∩ current-clip ⊆ cmd->rect, so the skip is observationally identical regardless of clip state (the fixture pins this as the identity arm); **SET_CLIP and FREE_FONT must ALWAYS execute** — a skipped SET_CLIP changes the sequential clip state later commands draw under (the wrong cull, the fixture's refusal arm: culling a SetClip lets a later overlapping command draw under the wider previous clip = visibly different); FreeFont is deferred destruction with no rect (rencache.c:240/:276-284). UPSTREAM: ABSENT at BOTH pins (rxi/lite @ 38bd9b3 and lite-xl @ d7038464 — the fork's replay :305-331 is the identical shape: while next_command walks all commands per rect_buf[i] with no check; re-verified at the fork tip). REGIME: many commands × few dirty rects (the common interactive frame). ANTI-REGIME: whole-screen invalidation (the check is pure overhead — 4 int compares, disclosed). DEDUP (re-run at authoring): 'replay' corpus hits are chunked-argmax counts (entries_136), serving tiers (entries_39/28), meta reports (entries_68) — zero replay-DISPATCH owners; entries_142's tile cull owns the RASTER-side bounds cull (per-tile geometry, compose-cite); entries_61's partition skip owns the event-map stage gate (compose-cite); the dispatch category's fn-pointer/rules own call-site eligibility — different axis. UPSTREAM: open fix space at both pins; the fork is active — the pr lane live. Fixture: b477_perf_fixtures.rs f477_r3 (the visit-count exactness arm + the observational-identity arm incl. the SET_CLIP-must-run refusal shape). Plan 456 / Research 490. Batch 477. GATE: session 330a281a round 1 REVISE folded (R3 agreed, the B475 fold clause registered in advance, the SET_CLIP/FREE_FONT boundary confirmed load-bearing).".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R4 — the content-hash grid diff (the umbrella, staged at
        // demote risk). ─────────────────────────────────────────────────
        PerfRule {
            rule_id: "frame-content-hash-grid-diff".to_string(),
            name: "a per-frame redraw selector that diffs CONTENT, not events: every recorded item's hash is folded into each fixed region cell it overlaps, and the current frame's cell values are compared against the previous frame's — a region repaints exactly when its content hash changed, catching parameter changes NO event reported (a pushed event model only repaints what the event named) → the pattern is a change-detection architecture when the content is deterministic per frame and the region count is bounded; it DEGRADES to a full repaint every frame when any drawn content is nondeterministic (timestamps, rand, frame counters in the draw calls — every cell differs every frame) and it accepts a collision risk where an adversarial or unlucky hash fold marks changed content as unchanged (stale pixels persist) — so the hash is a self-comparison index, never an identity; on resize the grid is invalidated wholesale, never trusted across a geometry change".to_string(),
            category: "caching".to_string(),
            buggy_code: r"// THE ANTI-REGIME SHAPE (what the rule warns against, transcribed as a
// neutral model): the content-hash diff grid is adopted, but the frame's
// draw calls carry NONDETERMINISTIC content — a frame counter in one
// widget, a timestamp in another. Every cell those commands overlap gets
// a different hash every frame regardless of visible change.
pub struct FrameCtx {
    pub frame_no: u64,
    pub now_ms: u64,
}

#[derive(Clone)]
pub struct DrawItem {
    pub rect: (i32, i32, i32, i32),
    pub label: String,
    // THE POISON: content that changes every frame with no visible diff.
    pub stamp: Option<u64>, // a timestamp baked into the draw
}

fn hash_item(item: &DrawItem, ctx: &FrameCtx) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in item.label.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    if let Some(s) = item.stamp {
        h ^= s; // differs EVERY frame
    }
    h ^= ctx.frame_no; // differs EVERY frame
    h
}

// THE DEGRADED DIFF: with nondeterministic content, every cell that any
// such command touched compares dirty EVERY frame — the selector always
// repaints everything it covers, and the architecture's entire saving
// (skip unchanged regions) silently never fires. Nothing errors; the
// frame rate just never improves and nobody can see why.
pub fn diff_degraded(cells: &mut [u64], prev: &[u64], items: &[DrawItem], ctx: &FrameCtx, dirty: &mut Vec<usize>) {
    for cell in cells.iter_mut() {
        *cell = 0xcbf29ce484222325;
    }
    for item in items {
        let h = hash_item(item, ctx);
        let idx = (item.rect.0 as usize / 96).min(cells.len() - 1);
        cells[idx] = cells[idx].wrapping_add(h as u32 as u64);
    }
    for i in 0..cells.len() {
        if cells[i] != prev[i] {
            dirty.push(i); // every frame, when any poison content exists
        }
    }
}".to_string(),
            fixed_code: r"// THE PATTERN (the rule): content-PULLED change detection — hashes of
// the DETERMINISTIC draw state folded into region cells, compared
// against the previous frame. Nothing needs an event source: a parameter
// change anywhere in a region changes its fold and the region repaints.
// THE THREE GUARDS (each fixture-armed):
//  1. DETERMINISM GATE — the fold hashes exactly the VISIBLE draw state
//     (geometry, text, color). Frame counters, wall clocks, rand draws
//     NEVER enter the fold: they differ every frame with no visible diff
//     and silently degrade the selector to full repaint. Content that
//     must vary (a blinking cursor) drives its region through the event
//     path instead (the event-PUSHED sibling), or its variability is
//     folded as its own state (blink phase is content too — but ONLY if
//     the phases are discrete and the cell can rest between them).
//  2. SELF-COMPARISON INDEX — the hash needs only frame-to-frame
//     distinctness for CHANGED content, never adversarial preimage
//     resistance: a collision marks changed content as unchanged (one
//     stale region until real dirt) — an accepted, bounded cost. The
//     same hash is NEVER an identity: not for sync, not for persistence,
//     not across restarts (the grid invalidates on resize and boot).
//  3. GEOMETRY INVALIDATION — a surface resize invalidates the whole
//     grid (every cell dirty once); the previous frame's cells are never
//     trusted across a geometry change.
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

#[derive(Clone)]
pub struct DrawItem {
    pub rect: (i32, i32, i32, i32),
    pub label: String,
    pub color: u32,
    // ONLY deterministic visible state — no stamps, no frame counters.
}

fn hash_visible(item: &DrawItem) -> u64 {
    let mut h = DefaultHasher::new();
    item.label.hash(&mut h);
    item.color.hash(&mut h);
    item.rect.hash(&mut h);
    h.finish()
}

pub fn diff_fixed(cells: &mut [u64], prev: &[u64], items: &[DrawItem], dirty: &mut Vec<usize>) {
    for cell in cells.iter_mut() {
        *cell = 0;
    }
    for item in items {
        let h = hash_visible(item);
        let idx = (item.rect.0 as usize / 96).min(cells.len() - 1);
        cells[idx] = cells[idx].wrapping_add(h as u32 as u64);
    }
    for i in 0..cells.len() {
        if cells[i] != prev[i] {
            dirty.push(i);
        }
    }
}

pub fn invalidate_for_resize(cells: &mut [u64]) {
    // the wholesale invalidation: every cell dirty exactly once
    for cell in cells.iter_mut() {
        *cell = u64::MAX;
    }
}".to_string(),
            context_notes: Some("B- DECISION CONTENT, suggestion-only NotBenchable-by-domain (the win is a redraw-selection architecture — frame-latency in a GUI runtime, no validator host), STAGED AT DEMOTE RISK (flagged at the gate, session 330a281a, and the pre-agreed fallback BINDS: if falsification finds the content-PULLED vs event-PUSHED distinction is only a difference in where the dirt comes from, this rule falls back to a FACE on entries_61 — and is not argued). SOURCE: rxi/lite @ 38bd9b3 src/rencache.c:40-48 (the FNV-1a cell hash), :172-184 (each command's hash folded into every overlapping cell), :286-290 (the two-buffer swap — cells_prev/cells), :155-157 + :160-169 (rencache_invalidate + the resize re-invalidate), :201-212 (the per-command fold pass), :214-227 (the compare pass). THE UMBRELLA: the family's first six sources are raster pipelines; THIS is the change-detection architecture above them — per-item hashes into a fixed region grid, compared against the previous frame: content-addressed repaint WITHOUT an event source (no dirty-event plumbing; a parameter change anywhere in a region changes the fold). THE DIRT-SOURCE SPLIT (the rule's whole claim, gate-scrutinized): entries_61 `event-damage-map-selective-partition-skip-with-consumer-hints` (Batch 329, tembo/voxl) is the event-PUSHED sibling — rectangles drained from the event pump; damage arrives because something REPORTED it; THIS is content-PULLED — damage is DISCOVERED because the folded content differs; the two catch different change classes (a content diff catches parameter changes no event reported — the value of the pattern; an event map cannot miss changes the events cover but must be plumbed everywhere). COMPOSE-CITE BOTH DIRECTIONS in-rule: entries_61 (the event-fed sibling — different dirt source, same region-grid consumer) + entries_139 (the slint dirty-region alignment-inflate law — the regions THIS produces snap to physical grids and need the full-alignment inflate) + the epaint/egui family (Batch 472 staged) is the Rust consumer class. THE THREE GUARDS (each fixture-armed): (1) the DETERMINISM GATE — nondeterministic draw content (timestamps, rand, frame counters) degrades the diff to full-repaint-every-frame SILENTLY (the anti-regime shape, the fixture's degradation arm: poison content → every frame dirty); (2) the SELF-COMPARISON INDEX — the hash needs frame-to-frame distinctness only; a collision = one stale region (bounded, accepted); NEVER an identity (not sync, not persistence; the hasher-choice law's carve-out instance — see the F2 face); (3) GEOMETRY INVALIDATION — resize invalidates wholesale (never trusted across geometry). REGIME: immediate-mode redraw selection, retained-widget caches, scene-graph dirty tracking, any per-frame record-then-compare consumer. ANTI-REGIMES: nondeterministic content (the degradation arm — the selector silently never saves); adversarial content (hash folds are not preimage-resistant); event-plumbed systems already complete (take entries_61's shape instead). DEDUP (re-run at authoring): entries_61 ADJACENT-DISTINCT (the split above, compose-cite both directions); 'hash.?grid|grid.?hash|change.?detection' other hits are entries_23 (bevy exclusive-system inline), entries_06 (bevy contiguous), entries_36 (stat-keyed file-digest memo — a DIFFERENT diff: file identity vs frame content); 'damage' hits are entries_61 + entries_139 only. UPSTREAM: the pattern IS rxi's working architecture (PRESENT = their design, decision content; never a PR). Fixture: b477_perf_fixtures.rs f477_r4 (the determinism gate: deterministic content diffs stable + poison content degrades loud; the resize invalidation arm). Plan 456 / Research 490. Batch 477.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
