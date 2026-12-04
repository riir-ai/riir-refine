//! Entries slice — Batch 454 (2026-12-04): the leviathan rusqlite + sec
//! transcription (Plan 306, Research 343; elstongun/leviathan @
//! `f1070fe525527eec8ed52bfaf014b9e927224889`, Apache-2.0, tag v0.2.0).
//! TWO `rust_perf` rules from the agent-memory-over-SQLite tool (the sec
//! half of the batch — `fts-query-dsl-term-requote` — lands in the sec
//! corpus the same commit). The two-pin diff `f1070fe5..21563697`
//! (v0.3.0, 7 commits) touched aggregate/bucket limits + the symlink
//! walk — NONE of this file's anchors; every quote byte-verified at
//! BOTH pins 2026-12-04 (the pin block moved `src/index.rs:145-148` →
//! `:161-162` comment-adjacent only; `query.rs` OVER () `:465/:472` →
//! `:482/:489` line-shift only).
//!
//! - R2 `sqlite-bulk-load-pragmas` (io, rusqlite-dep-gated, decision
//!   content — the REGIME LAW is the content: OFF/OFF applies ONLY to a
//!   fresh-file build atomically renamed into place; a live WAL+NORMAL
//!   store takes a single transaction, never OFF/OFF)
//! - R3 `count-over-window-total` (io, rusqlite-dep-gated — the
//!   single-scan pagination total via `count(*) OVER ()` vs the second
//!   COUNT query)
//!
//! ALL suggestion-grade `NotBenchable` `bench_spec: None` — the
//! `rust_perf` validator hosts no filesystem/SQLite, the B136 annotation
//! class; the fs-hosted microbench GOAT path is the recorded defer
//! (plan 306 T-D1, consumer-repo lane, owner-gated there).
//!
//! ALL-ANNOTATED: both rules carry full `context_notes` (the byte-verified
//! pin quotes + the in-rule adjudications + the regime/anti-regime
//! rows). Plan 306 / Research 343.

use crate::domains::rust_perf::PerfRule;

/// Batch 454 — the leviathan transcription `rust_perf` rules.
#[must_use]
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b454_rules() -> Vec<PerfRule> {
    vec![r2_sqlite_bulk_load_pragmas(), r3_count_over_window_total()]
}

// ---------------------------------------------------------------------------
// Rule 2 — sqlite-bulk-load-pragmas
// ---------------------------------------------------------------------------
#[must_use]
#[allow(clippy::too_many_lines)] // the naive/fixed arms carry the two-sided shape (the corpus convention)
fn r2_sqlite_bulk_load_pragmas() -> PerfRule {
    let name = "a bulk import into SQLite (rusqlite) arms the BULK POSTURE on the connection BEFORE the write loop — `journal_mode = OFF`, `synchronous = OFF` (plus `temp_store = MEMORY`, a raised `cache_size`, and the target `page_size` set before any table exists) — and the REGIME LAW is the content: OFF/OFF is lawful ONLY when the import builds a FRESH FILE that is atomically renamed into place afterwards (the `.building` → `fs::rename` shape); importing into a LIVE store the reader already serves is NOT that regime — the fix there is ONE transaction (begin → bulk → commit, so WAL/rollback does the durability), never OFF/OFF, which deletes the store's crash safety for every reader".to_string();
    let notes = "Grade B−, suggestion-only, NotBenchable-by-domain (the win metric is a wall-clock delta on filesystem-hosted SQLite — the validator hosts no fs/SQLite; the Lattimore-136 annotation class). SOURCE (elstongun/leviathan @ f1070fe525527eec8ed52bfaf014b9e927224889, Apache-2.0, tag v0.2.0; the two-pin diff to tip 21563697 v0.3.0 — aggregate/bucket limits + symlink walk — touched NONE of the anchors; quotes byte-verified at BOTH pins 2026-12-04): src/index.rs:145-148 at the pin (:161-162 at the tip, the comment moved only) — the connection posture executed BEFORE `schema_sql` and the write transaction: 'PRAGMA journal_mode = OFF; PRAGMA synchronous = OFF; PRAGMA temp_store = MEMORY; PRAGMA cache_size = -262144; PRAGMA page_size = 8192;' — AND the rename law that makes OFF/OFF lawful, index.rs:140-189 at the pin (:150-215 at the tip): the connection opens `sibling(index_path, \".building\")` (a FRESH file — `let _ = fs::remove_file(&building)` first), the whole build runs inside one transaction against that file, `tx.commit()`, `conn.close()`, and only then `fs::rename(&building, index_path)` — the `.building` → `rename` shape: a crash mid-build leaves the previous index untouched, so OFF/OFF costs nothing durable. THE REGIME LAW (the reviewer condition, carried verbatim from the verdict): 'the OFF/OFF half applies ONLY to building a fresh file that is atomically renamed into place; importing into a LIVE store under WAL+NORMAL is NOT that regime — a single transaction is the fix there, never OFF/OFF.' ⛔ ADJUDICATIONS (dedup at landing HEAD, 3+ vocabularies: journal_mode|synchronous|PRAGMA|bulk / page_size|cache_size / building|rename): entries_102 `wal-bulk-write-defers-auto-checkpoint-growth-keyed-valve` (B415) owns CHECKPOINT SCHEDULING on a WAL-mode store that STAYS WAL — defer/valve the autocheckpoint under bulk write; THIS owns the CONNECTION POSTURE (journal mode itself) for the fresh-file build-and-swap — compose on a bulk pipeline (their valve is for the store that stays live; THIS is for the store you build from scratch); entries_08 flush-batching owns dispatch-command batching — different medium; entries_58 reserve-then-commit owns capacity accounting — different axis; the sec path-nofollow rule (B415) owns the store PATH's open flags — the path seam, not the durability posture. THE HOME CONSUMER (the verdict's call site, still true at landing HEAD): seal-game-editor `store_open.rs:142-143` sets WAL+NORMAL (the correct OLTP posture) and its import path carries no bulk posture — the rule applies to an sge import lane ONLY if it builds into a fresh file then swaps; otherwise a single transaction is the fix (the same law, the other arm). REGIME: one-shot bulk build/load (index builds, seed imports, migration fills, snapshot restores). ANTI-REGIMES: any import into a store with live readers (single transaction, keep WAL); incremental appends (no posture switch — the default posture IS right); stores whose durability contract is the write's own (OFF/OFF deletes it). Fixtures b454_perf f454_r2a-r2c (original Rust posture state machine, NO SQLite dep): r2a the regime classifier (fresh-file-build-then-rename admits OFF/OFF; live-store import REFUSES it and names the single-tx fix), r2b the rename law (a mid-build failure leaves the incumbent index untouched — the swap never happens), r2c the tamper arm (OFF/OFF applied to a live store = the falsifier, the classifier's refusal is load-bearing). Plan 306 / Research 343. Batch 454.".to_string();
    PerfRule {
        rule_id: "sqlite-bulk-load-pragmas".to_string(),
        name,
        category: "io".to_string(),
        buggy_code: r#"// NAIVE (two opposite defects, same shape): the bulk
// import either runs at the OLTP default (WAL + FULL sync — one
// fsync per transaction makes a 1M-row import crawl) or slams
// OFF/OFF onto a LIVE store the reader is already serving
// (crash safety deleted for every reader mid-import).
fn import_rows_live(conn: &mut Connection, rows: &[Row]) -> rusqlite::Result<()> {
    // THE DEFECT: bulk posture on a LIVE store — journal OFF
    // deletes the rollback log; a crash mid-import leaves the
    // store corrupt for every reader.
    conn.execute_batch(
        "PRAGMA journal_mode = OFF; PRAGMA synchronous = OFF;",
    )?;
    let tx = conn.transaction()?;
    for r in rows {
        tx.execute("INSERT INTO docs VALUES (?1, ?2)", [&r.id, &r.body])?;
    }
    tx.commit()
}
"#
        .to_string(),
        fixed_code: r#"// FIXED: the regime law, both arms named.
//
// ARM A — the fresh-file bulk build (OFF/OFF is LAWFUL here):
// the posture goes on BEFORE the schema, the build runs against
// a `.building` sibling, and only a completed, committed, CLOSED
// build renames into place — a crash leaves the incumbent
// untouched, so OFF/OFF costs nothing durable.
fn build_fresh(path: &Path, rows: &[Row]) -> rusqlite::Result<()> {
    let building = path.with_extension("building");
    let _ = fs::remove_file(&building);
    let mut conn = Connection::open(&building)?;
    // the BULK POSTURE — fresh file, renamed when done:
    conn.execute_batch(
        "PRAGMA journal_mode = OFF; PRAGMA synchronous = OFF; \
         PRAGMA temp_store = MEMORY; PRAGMA cache_size = -262144;",
    )?;
    conn.execute_batch(SCHEMA_SQL)?;
    let tx = conn.transaction()?;
    for r in rows {
        tx.execute("INSERT INTO docs VALUES (?1, ?2)", [&r.id, &r.body])?;
    }
    tx.commit()?;
    conn.close().map_err(|(_, e)| e)?;
    // the ATOMIC INSTALL — the only moment readers see the build
    fs::rename(&building, path)?;
    Ok(())
}

// ARM B — the live store (the DEFAULT posture stands; the fix
// is ONE transaction, never OFF/OFF):
fn import_rows_live(conn: &mut Connection, rows: &[Row]) -> rusqlite::Result<()> {
    // journal_mode/synchronous UNTOUCHED — the store keeps its
    // WAL + durability contract for its readers.
    let tx = conn.transaction()?;
    for r in rows {
        tx.execute("INSERT INTO docs VALUES (?1, ?2)", [&r.id, &r.body])?;
    }
    tx.commit()
}
"#
        .to_string(),
        context_notes: Some(notes),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

// ---------------------------------------------------------------------------
// Rule 3 — count-over-window-total
// ---------------------------------------------------------------------------
#[must_use]
fn r3_count_over_window_total() -> PerfRule {
    let name = "a paginated search that also reports the TOTAL match count computes the total INSIDE the ranked query with a window aggregate — `count(*) OVER ()` in the ranked subquery — one scan serves the page AND the total; a second `SELECT count(*)` re-runs the same MATCH/BM25 ranking pass the page query just paid, doubling the expensive part of every page fetch".to_string();
    let notes = "Grade C+, suggestion-only, NotBenchable-by-domain (the win metric is a second query execution against a SQLite engine — the validator hosts no fs/SQLite; the Lattimore-136 annotation class; drop-leaning mechanical per the verdict). SOURCE (elstongun/leviathan @ f1070fe525527eec8ed52bfaf014b9e927224889, Apache-2.0, tag v0.2.0; the two-pin diff to tip 21563697 v0.3.0 touched NONE of the anchors; quotes byte-verified at BOTH pins 2026-12-04): src/query.rs:462-475 at the pin (:475-489 at the tip, line-shift only) — the ranked page query's inner SELECT carries `(SELECT rowid, rank, count(*) OVER () AS total FROM record_fts WHERE record_fts MATCH ?1 ...)`: the window aggregate rides the SAME scan that produces the page's ranked rows, and the outer projection surfaces `total` beside the page. THE MECHANISM: `count(*) OVER ()` is the whole-partition window count — SQLite computes it during the same evaluation pass that ranks the MATCH rows, so the pagination total (how many rows matched, needed by every pager's 'page 3 of 41') arrives free. THE DEFECT SHAPE: the same endpoint issuing `SELECT count(*) FROM record_fts WHERE record_fts MATCH ?1` as a SECOND query re-runs the MATCH evaluation — on an FTS5 store the MATCH pass IS the expensive part (the plan-306 T2.1 measurement: expression evaluation superlinear in OR-term count), so the total costs a full second ranking pass per page fetch. ⛔ ADJUDICATIONS (dedup at landing HEAD, 3+ vocabularies: OVER ()|window|count / pagination|total / second+query): ZERO prior owners corpus-wide (the B446 turso batch owns VDBE/io_uring/MVCC engine internals — the SQL SHAPE of a consumer query is a different plane; the B415 wal valve owns checkpoint scheduling); the coordinate-not-collide premise from the T1 pass CONFIRMED at the landed corpus. REGIME: paginated search/list endpoints that report a total (pagers, 'N results' headers, facet counts) over an expensive filter expression. ANTI-REGIMES: totals that must be EXACT under concurrent writes between page queries (a window total is the snapshot of THIS scan — if the contract is a fresh count, the second query is the contract, not a defect); cheap filters (a table scan count costs nothing — the window adds grouping overhead for nothing); stores whose window-function support is absent (old SQLite — the rusqlite bundled floor carries window functions since 3.25, 2018, so this is nearly moot). Fixtures b454_perf f454_r3a-r3b (original Rust query-model, NO SQLite dep): r3a the one-scan arm (the page+total served in ONE evaluation; the naive arm issues TWO), r3b the tamper arm (the second query's cost counted — the falsifier). Plan 306 / Research 343. Batch 454.".to_string();
    PerfRule {
        rule_id: "count-over-window-total".to_string(),
        name,
        category: "io".to_string(),
        buggy_code: r#"// NAIVE: the page query and the total are TWO scans of
// the same expensive MATCH expression — the pager pays the
// ranking pass twice per page fetch.
pub fn search_page(conn: &Connection, q: &str, limit: i64, offset: i64) -> Page {
    // PASS 1 — the total: re-runs the whole MATCH evaluation.
    let total: i64 = conn
        .query_row(
            "SELECT count(*) FROM record_fts WHERE record_fts MATCH ?1",
            [q],
            |r| r.get(0),
        )
        .expect("count");
    // PASS 2 — the page: the SAME MATCH evaluation again.
    let mut stmt = conn
        .prepare(
            "SELECT rowid FROM record_fts WHERE record_fts MATCH ?1 \
             ORDER BY rank LIMIT ?2 OFFSET ?3",
        )
        .expect("prepare");
    let rows = stmt
        .query_map([q, &limit.to_string(), &offset.to_string()], |r| r.get(0))
        .expect("query")
        .filter_map(Result::ok)
        .collect();
    Page { total, rows }
}
"#
        .to_string(),
        fixed_code: r#"// FIXED: the window aggregate rides the ranked scan —
// `count(*) OVER ()` is computed during the SAME evaluation
// that produces the page's rows; the pager's total arrives
// free with the page.
#[derive(Debug)]
pub struct Page {
    pub total: i64,
    pub rows: Vec<i64>,
}

pub fn search_page(conn: &Connection, q: &str, limit: i64, offset: i64) -> Page {
    // ONE scan: the ranked subquery carries the window count,
    // the outer projection LIMITs the page and surfaces total.
    let mut stmt = conn
        .prepare(
            "SELECT rowid, total FROM \
             (SELECT rowid, rank, count(*) OVER () AS total \
              FROM record_fts WHERE record_fts MATCH ?1 \
              ORDER BY rank) LIMIT ?2 OFFSET ?3",
        )
        .expect("prepare");
    let mut rows = Vec::new();
    let mut total = 0;
    let mut rows_iter = stmt
        .query_map([q, &limit.to_string(), &offset.to_string()], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))
        })
        .expect("query");
    for row in rows_iter.by_ref() {
        let (rowid, t) = row.expect("row");
        total = t;
        rows.push(rowid);
    }
    Page { total, rows }
}
"#
        .to_string(),
        context_notes: Some(notes),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}
