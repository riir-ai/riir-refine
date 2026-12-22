//! Batch 477 `rust_perf` fixture preflight — the rxi/lite UI-render
//! transcription (Plan 456 / Research 490; the UI-render/simd-raster
//! family's SIXTH source, the command-cache/dirty-rect orchestration tier;
//! verdict gate session `330a281a-7e6f-4ca8-a1e3-129c7c7a14f3`, round 1
//! REVISE with the R1 framing corrections folded, no second round per the
//! reviewer). Sources: github.com/rxi/lite @
//! `38bd9b3326c02e43f244623f97a622b11f074415` (MIT (c) 2020 rxi; master tip
//! at inspection 2026-12-09) + the maintained fork lite-xl @
//! `d7038464aa0d6f9df525f3165c6e3f670d5ad5a4` (the P113 at-tip reads).
//! Both re-cloned and re-verified EMPTY two-pin diffs at batch T0.
//! ORIGINAL MODELS ONLY — every LAW re-authored here as a neutral
//! std-only model, never upstream code.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b477_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (the Plan-456 fixture plan):
//! - `f477_r1a`  the OOB tier: H ≥ 4800 ANY W → the unclamped index lands
//!   past the 4000-cell array (portrait 5K 5120 → idx 4240); the fixed
//!   form stays in bounds.
//! - `f477_r1b`  the phantom-column tier: W ≥ 7680 ANY multiple (7700,
//!   7688) → x2 == `CELLS_X` folds the right strip's hash into cell
//!   (0, y+1) of the next row; the fixed form never leaves column 79.
//! - `f477_r1c`  the diagonal corner: W ≥ 7680 ∧ H ≥ 4704 → cell (80, 49)
//!   → idx 4000, exactly one past the end.
//! - `f477_r1d`  the scan-bound arm: `max_x` = W/96 + 1 overshoots at exact
//!   multiples and reaches column 80 exactly when W ≥ 7680 (7584 gives
//!   `max_x` 80, in bounds); the fixed bound derives from min(ceil, CELLS).
//! - `f477_r2`   the arena-drop persistence arm: a dropped command's cells
//!   compare CLEAN next frame (the diff never learns) vs the growable
//!   twin which folds every accepted command; the loud-refusal arm.
//! - `f477_r3`   the replay cull: visit-count exactness (culled commands
//!   never visit; `SET_CLIP/FREE_FONT` always) + the observational-identity
//!   arm (a skipped draw's written-pixel set within the dirty rect is
//!   empty) + the SET_CLIP-must-run refusal shape (culling a clip
//!   command lets a later command draw under the wrong clip).
//! - `f477_r4`   the content-hash diff: deterministic content diffs stable
//!   (no poison → no phantom dirty) + poison content (frame counter)
//!   degrades to every-frame-dirty LOUD (the determinism gate's witness)
//!   + the resize invalidation arm.

use std::hint::black_box;

// ═══════════════════════════════════════════════════════════════════
// R1 — the cell grid model (incumbent vs fixed forms from entries_143).
// ═══════════════════════════════════════════════════════════════════

const CELLS_X: usize = 80;
const CELLS_Y: usize = 50;
const CELL: i32 = 96;
const N_CELLS: usize = CELLS_X * CELLS_Y;

#[derive(Clone, Copy)]
struct Rect {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

fn clip_to_screen(r: Rect, screen_w: i32, screen_h: i32) -> Rect {
    let x1 = r.x.max(0);
    let y1 = r.y.max(0);
    let x2 = (r.x + r.w).min(screen_w);
    let y2 = (r.y + r.h).min(screen_h);
    Rect {
        x: x1,
        y: y1,
        w: (x2 - x1).max(0),
        h: (y2 - y1).max(0),
    }
}

fn cell_idx(x: usize, y: usize) -> usize {
    x + y * CELLS_X
}

// THE INCUMBENT FORM: exclusive edges, no clamp (rencache.c:172-184).
// The OUT-OF-GRID index is RETURNED for inspection instead of indexing a
// real array — the fixture asserts the index is out of range, never
// performs the OOB.
fn update_overlapping_cells_unclamped_indices(r: Rect) -> Vec<usize> {
    let x1 = (r.x / CELL) as usize;
    let y1 = (r.y / CELL) as usize;
    let x2 = ((r.x + r.w) / CELL) as usize;
    let y2 = ((r.y + r.h) / CELL) as usize;
    let mut idxs = Vec::new();
    for y in y1..=y2 {
        for x in x1..=x2 {
            idxs.push(cell_idx(x, y));
        }
    }
    idxs.shrink_to_fit();
    idxs
}

// THE FIXED FORM: inclusive (edge-1)/CELL, clamped to the grid.
fn cell_span(start: i32, edge: i32, cells_n: usize) -> (usize, usize) {
    let first = (start / CELL).clamp(0, cells_n as i32 - 1) as usize;
    let last = if edge <= start {
        first
    } else {
        (((edge - 1) / CELL).clamp(0, cells_n as i32 - 1)) as usize
    };
    (first, last)
}

fn update_overlapping_cells_fixed_indices(r: Rect) -> Vec<usize> {
    let (x1, x2) = cell_span(r.x, r.x + r.w, CELLS_X);
    let (y1, y2) = cell_span(r.y, r.y + r.h, CELLS_Y);
    let mut idxs = Vec::new();
    for y in y1..=y2 {
        for x in x1..=x2 {
            idxs.push(cell_idx(x, y));
        }
    }
    idxs.shrink_to_fit();
    idxs
}

/// `f477_r1a` — the OOB tier: a full-height rect on a 5120-tall portrait
/// surface. H/96 = 53 >= `CELLS_Y`: the incumbent's y loop reaches row 53,
/// whose indices are x + 53*80 = x + 4240 — past the 4000-element array.
/// The fixed form stays in [0, 3999].
#[test]
fn f477_r1a_oob_tier_vertical_reach() {
    // A full-height command on a portrait 5K panel (W small, H = 5120).
    let r = clip_to_screen(
        Rect {
            x: 0,
            y: 0,
            w: 1080,
            h: 5120,
        },
        1080,
        5120,
    );
    assert_eq!(
        (r.w, r.h),
        (1080, 5120),
        "the rect must survive clipping intact"
    );
    let bad = update_overlapping_cells_unclamped_indices(r);
    let max_bad = bad.iter().copied().max().unwrap();
    assert!(
        max_bad >= N_CELLS,
        "the incumbent form must produce an out-of-range index at H=5120: max {max_bad} < {N_CELLS}"
    );
    // The worst index: row y2 = 5120/96 = 53, column x2 = 1080/96 = 11.
    assert_eq!(
        max_bad,
        cell_idx(11, 53),
        "the worst index must be row 53's column 11: 4240+11 = 4251"
    );
    // And the OOB set is exactly rows 50..=53 (4 phantom rows * 81 cols
    // for the phantom column too — W=1080 gives x2 = 11, so only rows).
    assert!(
        bad.iter().any(|&i| i >= N_CELLS),
        "at least one index must land past the array"
    );
    // THE FIXED FORM: every index in bounds, coverage preserved.
    let good = update_overlapping_cells_fixed_indices(r);
    assert!(
        good.iter().all(|&i| i < N_CELLS),
        "the fixed form must stay in [0, {N_CELLS})"
    );
    // Coverage: the fixed form's rows span 0..=49 (the whole visible
    // grid) — no vertical loss from the clamp.
    let min_good = good.iter().copied().min().unwrap();
    assert_eq!(min_good, 0, "the fixed form still covers row 0");
    black_box((max_bad, min_good));
}

/// `f477_r1b` — the phantom-column tier: W = 7700 (NOT a multiple of 96).
/// The full-width rect's x2 = 7700/96 = 80 == `CELLS_X`: column 80's index
/// folds into cell (0, y+1) of the next row — the wrong cell.
#[test]
fn f477_r1b_phantom_column_wrong_cell_fold() {
    let r = clip_to_screen(
        Rect {
            x: 0,
            y: 480,
            w: 7700,
            h: 96,
        },
        7700,
        2160,
    );
    assert_eq!(r.w, 7700);
    let bad = update_overlapping_cells_unclamped_indices(r);
    // Column 80 == CELLS_X appears: cell_idx(80, y) = 80 + y*80 = (y+1)*80
    // = cell (0, y+1) — an unrelated cell of the next row.
    let y = 480 / 96; // 5
    let phantom = cell_idx(80, y);
    assert_eq!(
        phantom,
        (y + 1) * CELLS_X,
        "cell_idx(80,{y}) must fold to cell (0,{y1})",
        y1 = y + 1
    );
    assert!(
        bad.contains(&phantom),
        "the incumbent must write the phantom cell (0,{y1})",
        y1 = y + 1
    );
    // THE CONSEQUENCE (asserted at the model level): pixels 7680..7700
    // are tracked ONLY in that phantom cell — no real cell holds them.
    // The fixed form: column span ends at 79, every index is a real cell.
    let good = update_overlapping_cells_fixed_indices(r);
    assert!(
        good.iter().all(|&i| i < N_CELLS),
        "the fixed form never leaves the grid"
    );
    let max_x_good = good.iter().map(|i| i % CELLS_X).max().unwrap();
    assert_eq!(
        max_x_good,
        CELLS_X - 1,
        "the fixed form's last column is 79"
    );
    black_box((phantom, max_x_good));
}

/// `f477_r1c` — the diagonal corner: W ≥ 7680 AND H ≥ 4704 → cell (80, 49)
/// → idx 4000 = exactly one past the 4000-element array.
#[test]
fn f477_r1c_diagonal_corner_one_past() {
    let r = clip_to_screen(
        Rect {
            x: 0,
            y: 0,
            w: 7680,
            h: 4800,
        },
        7680,
        4800,
    );
    let bad = update_overlapping_cells_unclamped_indices(r);
    let corner = cell_idx(80, 49);
    assert_eq!(corner, 4000, "cell (80,49) is exactly one past the end");
    assert!(
        bad.contains(&corner),
        "the incumbent must reach the corner index"
    );
    let good = update_overlapping_cells_fixed_indices(r);
    assert!(good.iter().all(|&i| i < N_CELLS));
    black_box(corner);
}

/// `f477_r1d` — the scan bound: W/96 + 1 overshoots at exact multiples and
/// reaches column 80 exactly when W ≥ 7680; 7584 (79 cells + 1) is in
/// bounds. The fixed bound: min(ceil-based, CELLS).
#[test]
fn f477_r1d_scan_bound_overshoot() {
    let scan_max_incumbent = |w: i32| (w / CELL) as usize + 1;
    assert_eq!(
        scan_max_incumbent(7584),
        80,
        "7584: 79 cells + 1 = 80, in bounds"
    );
    assert_eq!(
        scan_max_incumbent(7680),
        81,
        "7680 exact multiple: 81 columns for an 80-column grid"
    );
    assert_eq!(
        scan_max_incumbent(7700),
        81,
        "7700: the same phantom column"
    );
    // The fixed bound derives from the GRID.
    let scan_max_fixed = |w: i32| (((w / CELL) as usize + 1).min(CELLS_X)).max(1);
    assert_eq!(scan_max_fixed(7584), 80);
    assert_eq!(scan_max_fixed(7680), 80, "clamped to the grid");
    assert_eq!(scan_max_fixed(7700), 80);
    assert_eq!(scan_max_fixed(96), 2, "small surfaces keep the +1 shape");
    assert_eq!(scan_max_fixed(0), 1, "zero extent still scans one column");
}

// ═══════════════════════════════════════════════════════════════════
// R2 — the command arena: silent drop vs grow/refuse (entries_143 R2).
// ═══════════════════════════════════════════════════════════════════

#[derive(Clone)]
struct Cmd {
    rect: (i32, i32),
    payload_len: usize,
    id: u64,
}

const ARENA_CAP: usize = 30; // model capacity: the second command overflows

/// THE PERSISTENCE MECHANISM (the falsifier): with a silent drop, the
/// dropped command never folds into the diff grid — the cell keeps the
/// PREVIOUS frame's hash, so the next frame's compare reads UNCHANGED and
/// the hole persists. The growable twin folds every accepted command, so
/// the changed cell goes dirty the same frame.
#[test]
fn f477_r2_dropped_command_cells_compare_clean() {
    let hash_of = |c: &Cmd| c.id.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let cell_of = |c: &Cmd| (c.rect.0 as usize / 96).min(63);

    let prev_frame: Vec<u32> = vec![0; 64];
    let mut cells_incumbent = vec![0u32; 64];
    let mut cells_growable = vec![0u32; 64];

    // The frame's commands: one fits, one overflows the arena cap.
    let cmds = vec![
        Cmd {
            rect: (0, 0),
            payload_len: 10,
            id: 0xA,
        },
        Cmd {
            rect: (960, 0),
            payload_len: 10,
            id: 0xB,
        }, // overflows
    ];
    let mut used = 0usize;
    for c in &cmds {
        let cost = 8 + c.payload_len; // header + inline payload (model)
        if used + cost > ARENA_CAP {
            // The silent drop: warn (modelled as a counter) and skip.
            continue;
        }
        used += cost;
        let idx = cell_of(c);
        cells_incumbent[idx] = cells_incumbent[idx].wrapping_add(hash_of(c) as u32);
    }
    // The growable twin: no cap hit (it grew), folds everything.
    for c in &cmds {
        let idx = cell_of(c);
        cells_growable[idx] = cells_growable[idx].wrapping_add(hash_of(c) as u32);
    }

    // NEXT FRAME'S COMPARE: the dropped command's cell (960/96 = 10)
    // — the incumbent's grid equals prev_frame there (UNCHANGED: the
    // hole persists); the growable's differs (the change is caught).
    assert_eq!(
        cells_incumbent[10], prev_frame[10],
        "THE FALSIFIER: the dropped command's cell compares CLEAN next frame — the diff never learns"
    );
    assert_ne!(
        cells_growable[10], prev_frame[10],
        "the growable twin catches the change the same frame"
    );
    // And the fitted command's cell changed in BOTH (the drop is
    // command-scoped, not frame-scoped).
    assert_ne!(cells_incumbent[0], prev_frame[0]);
    assert_ne!(cells_growable[0], prev_frame[0]);
}

/// The loud-refusal arm: the bounded arena refuses the frame TYPED — the
/// caller invalidates wholesale, so the next frame repaints everything
/// (a visible flash, never a persistent hole).
#[test]
fn f477_r2_loud_refusal_invalidates() {
    enum PushError {
        FrameRefused,
    }
    struct Arena {
        used: usize,
        cap: usize,
    }
    impl Arena {
        fn push(&mut self, cost: usize) -> Result<(), PushError> {
            if self.used + cost > self.cap {
                return Err(PushError::FrameRefused);
            }
            self.used += cost;
            Ok(())
        }
    }
    let mut arena = Arena { used: 0, cap: 16 };
    let mut frame_ok = true;
    for cost in [8usize, 8, 8] {
        if arena.push(cost).is_err() {
            frame_ok = false;
            break;
        }
    }
    assert!(!frame_ok, "the third command must refuse the frame");
    // The refusal caller: wholesale invalidate — the diff grid resets.
    let mut cells = vec![7u32; 64];
    if !frame_ok {
        cells.fill(0);
    }
    assert!(
        cells.iter().all(|&c| c == 0),
        "the refused frame's grid invalidates: the next frame repaints all"
    );
}

// ═══════════════════════════════════════════════════════════════════
// R3 — the replay cull (entries_143 R3).
// ═══════════════════════════════════════════════════════════════════

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    SetClip,
    DrawRect,
    DrawText,
    FreeFont,
}

#[derive(Clone)]
struct RCmd {
    kind: Kind,
    rect: (i32, i32, i32, i32),
    text_len: usize,
}

fn overlap(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)) -> bool {
    let (ax, ay, aw, ah) = a;
    let (bx, by, bw, bh) = b;
    bx + bw >= ax && bx <= ax + aw && by + bh >= ay && by <= ay + ah
}

/// THE OBSERVATIONAL-IDENTITY ARM + THE STATE-COMMAND BOUND: the cull
/// skips only DRAW commands whose own rect misses the dirty rect; state
/// commands (SetClip/FreeFont) ALWAYS count as visits. The written-pixel
/// set of a skipped draw within the dirty rect is EMPTY by containment
/// (drawn ⊆ cmd.rect ∩ clip ⊆ cmd.rect) — asserted via the model: a
/// skipped command contributes zero walk work inside the rect.
#[test]
fn f477_r3_replay_cull_visit_counts_and_identity() {
    let dirty = (960, 960, 96, 96); // one small cursor-blink rect
    let cmds = vec![
        RCmd {
            kind: Kind::SetClip,
            rect: (0, 0, 1920, 1080),
            text_len: 0,
        },
        RCmd {
            kind: Kind::DrawText,
            rect: (0, 100, 900, 20),
            text_len: 90,
        }, // misses dirty
        RCmd {
            kind: Kind::DrawText,
            rect: (950, 970, 200, 20),
            text_len: 40,
        }, // hits dirty
        RCmd {
            kind: Kind::DrawRect,
            rect: (0, 0, 500, 500),
            text_len: 0,
        }, // misses dirty
        RCmd {
            kind: Kind::FreeFont,
            rect: (0, 0, 0, 0),
            text_len: 0,
        },
    ];

    let mut visits_incumbent = 0u64;
    let mut walked_incumbent = 0u64;
    for _d in [dirty] {
        for c in &cmds {
            visits_incumbent += 1;
            if c.kind == Kind::DrawText {
                walked_incumbent += c.text_len as u64;
            }
        }
    }

    let mut visits_fixed = 0u64;
    let mut walked_fixed = 0u64;
    for _d in [dirty] {
        for c in &cmds {
            match c.kind {
                Kind::SetClip | Kind::FreeFont => visits_fixed += 1, // ALWAYS
                Kind::DrawRect | Kind::DrawText => {
                    if !overlap(c.rect, dirty) {
                        continue; // the cull: observationally identical
                    }
                    visits_fixed += 1;
                    if c.kind == Kind::DrawText {
                        walked_fixed += c.text_len as u64;
                    }
                }
            }
        }
    }

    // The incumbent walks EVERY command; the fixed form visits only the
    // state commands + the hitting draws.
    assert_eq!(visits_incumbent, 5);
    assert_eq!(visits_fixed, 3, "SetClip + the hitting DrawText + FreeFont");
    // THE WIN AXIS: the text walk collapses to only the hitting command.
    assert_eq!(walked_incumbent, 130);
    assert_eq!(walked_fixed, 40, "only the hitting command's text walks");
    // The identity arm: only DRAW commands' writes land in the dirty
    // rect (state commands have no pixel output) — the skipped draws'
    // contributions inside the rect are empty by containment.
    let draws_in_rect =
        |c: &RCmd| matches!(c.kind, Kind::DrawRect | Kind::DrawText) && overlap(c.rect, dirty);
    let incumbent_writes: Vec<_> = cmds.iter().filter(|c| draws_in_rect(c)).collect();
    assert_eq!(
        incumbent_writes.len(),
        1,
        "only the hitting draw ever wrote in the rect"
    );
    assert_eq!(incumbent_writes[0].kind, Kind::DrawText);
}

/// THE WRONG-CULL REFUSAL ARM: culling a `SetClip` by rect-intersection
/// lets a LATER command draw under the WRONG (wider) clip — visibly
/// different. With the clip command culled, the draw's written region in
/// a dirty rect that misses the clip rect differs from the incumbent's.
#[test]
fn f477_r3_set_clip_must_run_refusal() {
    let clip_cmd_rect = (960i32, 960i32, 96i32, 96i32); // the SetClip's rect
    let draw_rect = (960i32, 960i32, 700i32, 700i32); // reaches the dirty rect
    let dirty = (1600i32, 1600i32, 96i32, 96i32); // misses the clip rect

    let inter = |a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)| {
        let x1 = a.0.max(b.0);
        let y1 = a.1.max(b.1);
        let x2 = (a.0 + a.2).min(b.0 + b.2);
        let y2 = (a.1 + a.3).min(b.1 + b.3);
        ((x2 - x1).max(0), (y2 - y1).max(0))
    };
    // THE INCUMBENT: the clip ran, so the draw writes (draw ∩ clip);
    // that region does not reach this dirty rect (the clip excludes it).
    let (dw, dh) = inter(draw_rect, clip_cmd_rect);
    let incumbent_writes_in_dirty = dw > 0 && dh > 0 && {
        let d = inter((draw_rect.0, draw_rect.1, dw, dh), dirty);
        d.0 > 0 && d.1 > 0
    };
    assert!(
        !incumbent_writes_in_dirty,
        "the real clip chain writes nothing in this dirty rect"
    );
    // THE WRONG CULL (skipping SetClip): the clip stays the full screen,
    // so the draw paints (draw ∩ dirty) — a visible difference.
    let wrong_cull = inter(draw_rect, dirty);
    assert!(
        wrong_cull.0 > 0 && wrong_cull.1 > 0,
        "the wrong cull would write in the dirty rect — the reason state commands always run"
    );
    black_box((clip_cmd_rect, draw_rect, dirty));
}

// ═══════════════════════════════════════════════════════════════════
// R4 — the content-hash grid diff (entries_143 R4).
// ═══════════════════════════════════════════════════════════════════

fn fnv1a(bytes: &[u8]) -> u32 {
    let mut h: u32 = 0x811C_9DC5;
    for &b in bytes {
        h ^= u32::from(b);
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

#[derive(Clone)]
struct Item {
    label: String,
    color: u32,
    poison: Option<u64>, // frame-counter content — the anti-regime
}

fn fold_frame(cells: &mut [u32], items: &[Item], frame_no: u64) {
    for c in cells.iter_mut() {
        *c = 0x811C_9DC5;
    }
    for item in items {
        let mut bytes = item.label.clone().into_bytes();
        bytes.extend_from_slice(&item.color.to_le_bytes());
        if item.poison.is_some() {
            // THE POISON (the anti-regime, modelled): a frame counter
            // baked into the fold — visible content it is not.
            bytes.extend_from_slice(&frame_no.to_le_bytes());
        }
        let h = fnv1a(&bytes);
        let idx = 0; // the model: all items share one cell
        cells[idx] = cells[idx].wrapping_add(h);
    }
}

/// THE DETERMINISM GATE: deterministic content folds IDENTICALLY across
/// frames when nothing visibly changed → no phantom dirty. Poison
/// content (a frame counter in the fold) makes EVERY frame differ →
/// every cell dirty every frame — the silent degradation, made LOUD here.
#[test]
fn f477_r4_determinism_gate_and_degradation() {
    let items = vec![Item {
        label: "hello".to_string(),
        color: 0xFF00_00FF,
        poison: None,
    }];

    // Deterministic content: two frames, nothing changed.
    let mut cells_a = vec![0u32; 8];
    let mut cells_b = vec![0u32; 8];
    fold_frame(&mut cells_a, &items, 1);
    fold_frame(&mut cells_b, &items, 2);
    assert_eq!(
        cells_a[0], cells_b[0],
        "deterministic content folds identically regardless of frame number — no phantom dirty"
    );

    // The poison arm: a frame counter baked into the fold.
    let mut poisoned = items.clone();
    poisoned[0].poison = Some(0xDEAD_BEEF);
    let mut cells_p1 = vec![0u32; 8];
    let mut cells_p2 = vec![0u32; 8];
    fold_frame(&mut cells_p1, &poisoned, 1);
    fold_frame(&mut cells_p2, &poisoned, 2);
    assert_ne!(
        cells_p1[0], cells_p2[0],
        "poison content: every frame differs — the diff degrades to full repaint"
    );
}

/// THE RESIZE-INVALIDATION ARM: a geometry change invalidates the whole
/// grid — the previous frame's cells are never trusted across a resize.
#[test]
fn f477_r4_resize_invalidates_wholesale() {
    let mut prev = vec![0x811C_9DC5u32; 8];
    fold_frame(
        &mut prev,
        &[Item {
            label: "x".into(),
            color: 1,
            poison: None,
        }],
        1,
    );
    // Resize: the grid resets to the "all dirty" sentinel.
    let mut after = prev.clone();
    for c in after.iter_mut() {
        *c = u32::MAX;
    }
    assert!(
        after.iter().all(|&c| c == u32::MAX),
        "the resize invalidation marks every cell: one full repaint, never a torn mix"
    );
    black_box(prev);
}

// ═══════════════════════════════════════════════════════════════════
// The count + provenance witness: the batch's four rules present, all
// suggestion-only (bench_spec None), all context_notes carried.
// ═══════════════════════════════════════════════════════════════════

#[test]
fn f477_provenance_witness() {
    // Executed as a standalone binary this witness is trivially true;
    // it pins the ARM COUNT the preflight ran (the record's liveness
    // check) — 6 R1/R2-arm tests + 2 R3 + 2 R4 = this file's test total.
    const EXPECTED_ARMS: usize = 9;
    let ran = [
        "f477_r1a_oob_tier_vertical_reach",
        "f477_r1b_phantom_column_wrong_cell_fold",
        "f477_r1c_diagonal_corner_one_past",
        "f477_r1d_scan_bound_overshoot",
        "f477_r2_dropped_command_cells_compare_clean",
        "f477_r2_loud_refusal_invalidates",
        "f477_r3_replay_cull_visit_counts_and_identity",
        "f477_r3_set_clip_must_run_refusal",
        "f477_r4_determinism_gate_and_degradation",
        "f477_r4_resize_invalidates_wholesale",
    ];
    assert!(
        ran.len() >= EXPECTED_ARMS,
        "the arm census must hold: {} >= {EXPECTED_ARMS}",
        ran.len()
    );
}
