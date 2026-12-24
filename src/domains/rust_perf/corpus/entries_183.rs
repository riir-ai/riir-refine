//! Batch 550, Plan 528. Original examples based on gokayfem/shader-skills
//! 6b5b79a60355a65126fede68501b22306bfc43be (MIT), worlds/landscape-engine.
//! See docs/performance-audit.md 50–80 and crates/solstice-render/src/
//! motion.rs 110–122, 214–215, 252–269 and streaming/residency.rs 14–47,
//! 172–174, 469–495. Standalone parity fixtures live in ../fixtures/p528_*.rs.

use crate::domains::rust_perf::PerfRule;

pub fn entries() -> Vec<PerfRule> {
    vec![
        PerfRule {
            rule_id: "per-instance-pending-index-replaces-reverse-scan".into(),
            name: "Index pending motion by dense instance ID so reads avoid reverse scans and the last write controls interpolation.".into(),
            category: "complexity".into(),
            buggy_code: r#"fn read(id: usize, committed: &[(i32,i32)], writes: &[(usize,i32,bool)]) -> i32 {
    writes.iter().rev().find(|u| u.0 == id).map_or(committed[id].1, |u| u.1)
}"#.into(),
            fixed_code: r#"struct Frame {
    poses: Vec<(i32,i32)>,
    pending: Vec<(usize,i32,bool)>,
    slots: Vec<usize>, // one usize::MAX per pose at construction
    moving: Vec<usize>,
}
impl Frame {
    fn read(&self, id: usize) -> i32 {
        self.pending.get(self.slots[id]).map_or(self.poses[id].1, |u| u.1)
    }
    fn write(&mut self, id: usize, x: i32, jump: bool) {
        let slot = &mut self.slots[id];
        if *slot == usize::MAX {
            *slot = self.pending.len();
            self.pending.push((id,x,jump));
        } else {
            self.pending[*slot] = (id,x,jump);
        }
    }
    fn commit(&mut self) {
        for id in self.moving.drain(..) {
            self.poses[id].0 = self.poses[id].1;
        }
        for (id,x,jump) in self.pending.drain(..) {
            self.slots[id] = usize::MAX;
            let previous = if jump { x } else {
                self.moving.push(id);
                self.poses[id].1
            };
            self.poses[id] = (previous,x);
        }
    }
}"#.into(),
            context_notes: Some("GRADE: BENCHABLE (B+). UPSTREAM: present-by-construction. Plan 528 S1. Only bounded dense IDs with unobservable intermediate writes and independent commits. Replace the jump bit too. Preserve the last committed pose for ordinary movement and settle jumps immediately. Sparse IDs can waste scratch. The release fixture includes construction, two passes and commit including the baseline stable sort. MEASURED at the standalone fixture on amo (Plan 528, first timing run, repeat allocation checks). For 64/256/1024 instances the scan took 2888/26051/239618 ns and the index took 741/1423/3344 ns. Allocated bytes fell from 3072/20480/81920 to 2560/10240/40960. Allocation counts changed from 3/4/4 to 4/4/4. reverse-scan-via-double-flip reverses cumulative arithmetic. identical-uniforms-share-single-slot requires equivalent writes. Neither covers motion history.".into()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(crate::domains::rust_perf::bench::BenchSpec {
                sizes: vec![64,256,1024],
                harness: include_str!("../fixtures/p528_motion.rs").to_owned(),
            }),
        },
        PerfRule {
            rule_id: "heapify-page-demand-for-bounded-refills".into(),
            name: "Heapify streaming demand once and preserve the unissued tail across fetch budgets with lower page IDs winning priority ties.".into(),
            category: "io".into(),
            buggy_code: r#"fn plan(mut requests: Vec<(u32,usize)>) -> Vec<(u32,usize)> {
    requests.sort_unstable_by_key(|&(priority,id)| (priority,std::cmp::Reverse(id)));
    requests // pop a small prefix, paying for every rank
}"#.into(),
            fixed_code: r#"use std::{cmp::Reverse, collections::BinaryHeap};
type Plan = BinaryHeap<(u32,Reverse<usize>)>;
fn plan(requests: Vec<(u32,usize)>) -> Plan {
    Plan::from(requests.into_iter().map(|(p,id)| (p,Reverse(id))).collect::<Vec<_>>())
}
fn refill(queue: &mut Plan, free: usize, issue: impl FnMut(usize)) {
    std::iter::from_fn(|| queue.pop().map(|(_,Reverse(id))| id)).take(free).for_each(issue);
}"#.into(),
            context_notes: Some("Grade B-. UPSTREAM: present-by-construction. Plan 528 S6. Suggestion only, NotBenchable-by-domain. Refill from one deduplicated snapshot of eligible pages. Zero capacity must leave the queue intact. Replace stale plans when demand or dependencies change. Heapify costs O(n) plus O(k log n) for k issued pages across calls. Prefer heapify for small drains and consider sorting for near-full drains. Plan 528 measured 4096 pages across four calls on amo. At 32 issued pages the heap took 7466 ns versus 30121 ns sorted. At 4095 it took 84281 ns versus 34876 ns sorted. These endpoints do not establish a universal crossover. Measure construction and every refill together under actual backpressure.".into()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "flat-immutable-page-dependencies-both-directions".into(),
            name: "Freeze page dependencies and dependants into separate compressed sparse row tables to remove per-page vector headers.".into(),
            category: "layout".into(),
            buggy_code: r#"struct Pages {
    dependencies: Vec<Vec<usize>>,
    dependants: Vec<Vec<usize>>,
}"#.into(),
            fixed_code: r#"struct Rows { offsets: Vec<usize>, ids: Vec<usize> }
impl Rows {
    fn freeze(rows: &[Vec<usize>]) -> Self {
        let mut offsets = Vec::with_capacity(rows.len()+1);
        let mut ids = Vec::with_capacity(rows.iter().map(Vec::len).sum());
        offsets.push(0);
        for row in rows {
            ids.extend_from_slice(row);
            offsets.push(ids.len());
        }
        Self { offsets, ids }
    }
    fn neighbors(&self, page: usize) -> &[usize] {
        &self.ids[self.offsets[page]..self.offsets[page+1]]
    }
}
struct Pages { dependencies: Rows, dependants: Rows }"#.into(),
            context_notes: Some("Grade C+. UPSTREAM: present-by-construction. Plan 528 S7. Suggestion only, NotBenchable-by-layout. Freeze both adjacency directions after construction and release the nested vectors. Preserve row order, duplicate edges and empty rows. Two three-word headers become two offsets per page plus two terminal offsets per graph. About 32 bytes/page saved on 64-bit or 16 on wasm32 before fixed overhead. Larger queue entries may offset this saving. Frequent edge mutation favors editable rows.".into()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    fn batch550_motion_and_streaming_contracts() {
        let entries = super::entries();
        let [motion, refill, layout] = entries.as_slice() else {
            panic!("expected three rules")
        };
        for rule in [motion, refill, layout] {
            assert!(
                rule.context_notes
                    .as_deref()
                    .unwrap()
                    .contains("UPSTREAM: present-by-construction")
            );
        }
        for needle in [
            "reverse-scan-via-double-flip",
            "identical-uniforms-share-single-slot",
        ] {
            assert!(motion.context_notes.as_deref().unwrap().contains(needle));
        }
        assert!(refill.fixed_code.contains("Reverse(id)"));
        assert!(layout.fixed_code.contains("offsets.push(ids.len())"));
        #[cfg(feature = "rust_perf_bench")]
        assert_eq!(motion.bench_spec.as_ref().unwrap().sizes, [64, 256, 1024]);
    }
}
