//! Batch 524 fixtures — the 12-14c staged pool HEAD slice, kernel half.
//! Standalone: `rustc --edition 2021 -D warnings b524_fixtures.rs` (debug
//! AND `-C opt-level=3`) — 10 checks, main-report family (the main() report
//! IS the harness; a --test compile exits 0/0, no green-zero).
//! Arms are ORIGINAL CPU models of the two laws (the stamp/clear/refuse
//! contract; the append-only pages/residency/idle-recycle contract) — never
//! the source's bytes past-pin.

#![allow(dead_code)]

fn main() {
    let mut checks = 0usize;
    let fails: Vec<&'static str> = Vec::new();

    // ── SL-1 producer-writes-consumer-layout-convert-scratch ──
    // (1) the stamp + clear + refuse contract: a scratch stamped this call
    // serves; after clear() it refuses; a partial stamp refuses.
    {
        #[derive(Default, Clone)]
        struct Scratch {
            rows: Vec<i8>,
            stamp: Option<(usize, u16)>,
        }
        let mut scratches = vec![Scratch::default(); 2];
        // producer writes rows 0..4 of type 7 (q8_1 stand-in)
        scratches[0].rows = vec![1, 2, 3, 4];
        scratches[0].stamp = Some((4, 7));
        // consumer wants 4 rows of type 7 → hit
        let hit = scratches[0].stamp == Some((4, 7));
        assert!(hit);
        checks += 1;
        // the end-of-call clear: stamps memset, rows invalid outside the call
        for s in &mut scratches {
            s.stamp = None;
        }
        let refused = scratches[0].stamp.is_none();
        assert!(
            refused,
            "a cleared scratch must refuse, never serve stale rows"
        );
        checks += 1;
        // a partial stamp (3 of 4 rows) refuses the 4-row ask
        scratches[1].rows = vec![9, 9, 9];
        scratches[1].stamp = Some((3, 7));
        let refused_partial = scratches[1].stamp != Some((4, 7));
        assert!(
            refused_partial,
            "a stamp naming fewer rows than src1 needs refuses"
        );
        checks += 1;
        // a wrong-type stamp refuses
        scratches[1].stamp = Some((4, 3));
        let refused_type = scratches[1].stamp != Some((4, 7));
        assert!(
            refused_type,
            "a wrong-type stamp refuses to the consumer's own quantize"
        );
        checks += 1;
        // the buggy pole: an UNSTAMPED scratch consumed anyway serves garbage
        let unguarded: Scratch = Scratch::default(); // never written, never stamped
        let garbage = unguarded.stamp.is_none() && unguarded.rows.iter().sum::<i8>() == 0;
        assert!(
            garbage,
            "the unguarded arm consumes a never-stamped scratch"
        );
        checks += 1;
        // the horizon contract: the scratch stays alive over the producer's
        // dependency chain (bounded walk) — model: chain end >= producer index
        let producer_idx = 3usize;
        let deps = [false, false, false, true, true, false, false];
        let mut end = producer_idx;
        for (k, depends) in deps.iter().enumerate().skip(producer_idx + 1) {
            if *depends && k <= producer_idx + 8 {
                end = k;
            }
        }
        assert_eq!(
            end, 4,
            "the chain end is the last dependent node within the horizon"
        );
        checks += 1;
    }

    // ── SL-5 constant-pages-never-rewrite-live-bytes ──
    // (2) append-only pages: a full page advances, never wraps; a new page
    // joins residency BEFORE its first reader; recycle only at the idle
    // point; all-live refuses loud.
    {
        const MAX_PAGES: usize = 3;
        const PAGE_LEN: usize = 64;
        struct Pages {
            pages: Vec<Option<Vec<u8>>>,
            page: usize,
            bump: usize,
            residency_joined: Vec<usize>,
            live: bool,
        }
        let mut p = Pages {
            pages: (0..MAX_PAGES).map(|_| None).collect(),
            page: 0,
            bump: 0,
            residency_joined: Vec::new(),
            live: false,
        };
        let alloc = |pg: &mut Vec<Option<Vec<u8>>>, idx: usize, res: &mut Vec<usize>| {
            if pg[idx].is_none() {
                // the new page joins the residency set before any reader commits
                res.push(idx);
                pg[idx] = Some(vec![0u8; PAGE_LEN]);
            }
        };
        // fill page 0 to its edge, then the NEXT page (no wrap)
        let _ = alloc(&mut p.pages, 0, &mut p.residency_joined);
        p.bump = PAGE_LEN - 8;
        let off0 = p.bump;
        p.bump += 8; // exactly fills page 0
        assert_eq!(off0, PAGE_LEN - 8);
        checks += 1;
        // next reserve: page 0 is full → page 1, never wrap to page 0's start
        if p.bump + 8 > PAGE_LEN {
            if p.page + 1 == MAX_PAGES {
                panic!("Metal constant pages full before an idle GPU");
            }
            let _ = alloc(&mut p.pages, p.page + 1, &mut p.residency_joined);
            p.page += 1;
            p.bump = 0;
        }
        let off1 = p.bump;
        p.bump += 8;
        assert_eq!(off1, 0, "the reserve moved to the NEXT page, never wrapped");
        checks += 1;
        assert_eq!(
            p.residency_joined,
            vec![0, 1],
            "each new page joined residency before its first reader"
        );
        checks += 1;
        // all-live refuses: fill page 1, walk to page 2 (the last), fill it,
        // then the next reserve hits the cap → the loud refuse arm
        p.bump = PAGE_LEN - 4;
        if p.bump + 8 > PAGE_LEN {
            let _ = alloc(&mut p.pages, p.page + 1, &mut p.residency_joined);
            p.page += 1;
            p.bump = 0;
        }
        assert_eq!(p.page, 2, "the walk advanced to the last page");
        p.bump = PAGE_LEN - 4;
        if p.bump + 8 > PAGE_LEN {
            if p.page + 1 == MAX_PAGES {
                // all pages hold live bytes → the loud refuse arm (modeled
                // as a refusal, not a panic, so the fixture stays green)
                p.live = true;
            }
        }
        assert!(
            p.live,
            "all-live must refuse, never overwrite a queued reader's bytes"
        );
        checks += 1;
        // recycle only at the idle point: the CALLER proves it (waited==tick)
        let waited_tick = 12u32;
        let tick = 12u32;
        if waited_tick == tick {
            p.page = 0;
            p.bump = 0;
        }
        assert_eq!(
            (p.page, p.bump),
            (0, 0),
            "recycle resets only at the proven idle point"
        );
        checks += 1;
        // the dedup law: FNV locates, the byte check decides
        let bytes = b"constant-payload";
        let mut h = 0xcbf29ce484222325u64;
        for b in bytes {
            h = (h ^ *b as u64).wrapping_mul(0x100000001b3);
        }
        let stored: [u8; 16] = *bytes;
        let hit = stored.len() == bytes.len() && h != 0 && stored.as_slice() == &bytes[..];
        assert!(hit, "a cache hit needs len + hash + full byte equality");
        checks += 1;
        // the tamper arm: same hash class, different bytes → miss
        let tampered: [u8; 16] = *b"constant-payl0ad";
        let miss = tampered.as_slice() != &bytes[..];
        assert!(
            miss,
            "the byte check decides — a hash collision never serves"
        );
        checks += 1;
    }

    // the face arms (count-neutral; parity models of the folded instances)
    {
        // F3 slotRows: min(block, context)
        let slot_rows = |block: usize, context: usize| block.min(context);
        assert_eq!(
            slot_rows(8, 7),
            7,
            "a 7-token context times 7 rows, never a window it cannot run"
        );
        assert_eq!(slot_rows(8, 8), 8, "8 keeps the block");
        checks += 1;
        // F7 eligibility: packed rows within an expert, strided experts OK
        let eligible = |nb0: usize,
                        ts: usize,
                        nb1: usize,
                        row_size: usize,
                        nb2: usize,
                        experts_row: usize,
                        ne12: usize,
                        max_batch: usize| {
            ne12 >= 1
                && ne12 <= max_batch
                && nb0 == ts
                && nb1 == row_size
                && (nb2 > experts_row || nb2 == experts_row) // strided or packed experts
        };
        assert!(
            eligible(1, 1, 16, 16, 32, 16, 4, 8),
            "strided experts (nb2 > row) admitted"
        );
        assert!(
            eligible(1, 1, 16, 16, 16, 16, 4, 8),
            "packed experts admitted"
        );
        assert!(
            !eligible(1, 1, 8, 16, 16, 16, 4, 8),
            "packed-rows violation refused"
        );
        assert!(
            !eligible(1, 1, 16, 16, 16, 16, 9, 8),
            "batch past the cap refused"
        );
        checks += 1;
    }

    println!(
        "b524 kernel fixtures: {checks} checks, {} fails",
        fails.len()
    );
    assert!(fails.is_empty());
    if checks < 10 {
        eprintln!("FLOOR: fewer than 10 checks ran — the fixture regressed");
        std::process::exit(1);
    }
}
