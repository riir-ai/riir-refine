// Standalone verification for Plan 528 S6. Run with --measure on a quiet rig.
use std::cmp::Reverse;
use std::collections::BinaryHeap;
type Request = (u32, Reverse<usize>);

fn demand(n: usize) -> Vec<Request> {
    (0..n)
        .map(|id| ((id * 29 % 13) as u32, Reverse(id)))
        .collect()
}

fn emit<const HEAP: bool>(input: &[Request], budgets: &[usize]) -> Vec<usize> {
    let mut output = Vec::new();
    if HEAP {
        let mut queue = BinaryHeap::from(input.to_vec());
        for &cap in budgets {
            for _ in 0..cap.min(queue.len()) {
                output.push(queue.pop().unwrap().1.0);
            }
        }
    } else {
        let mut queue = input.to_vec();
        queue.sort_unstable();
        for &cap in budgets {
            for _ in 0..cap.min(queue.len()) {
                output.push(queue.pop().unwrap().1.0);
            }
        }
    }
    output
}

fn verify() {
    for n in [0, 1, 13, 99, 4096] {
        let input = demand(n);
        for budgets in [
            &[0][..],
            &[1, 0, 5],
            &[1, 2, 0, 0, 3, usize::MAX, 1],
            &[n / 2, n / 2],
        ] {
            for i in 0..=budgets.len() {
                assert_eq!(
                    emit::<true>(&input, &budgets[..i]),
                    emit::<false>(&input, &budgets[..i])
                );
            }
        }
    }
    let tied = [(5, Reverse(9)), (5, Reverse(4)), (5, Reverse(2))];
    assert_eq!(emit::<true>(&tied, &[1, 1]), [2, 4]);
    assert_eq!(emit::<true>(&[(1, Reverse(12))], &[3]), [12]);
}

fn elapsed<const HEAP: bool>(input: &[Request], budgets: &[usize]) -> u128 {
    use std::hint::black_box;
    let t = std::time::Instant::now();
    for _ in 0..64 {
        black_box(emit::<HEAP>(black_box(input), black_box(budgets)));
    }
    t.elapsed().as_nanos() / 64
}

fn main() {
    verify();
    if std::env::args().any(|a| a == "--measure") {
        let d = demand(4096);
        for b in [[8, 0, 8, 16], [1024, 1024, 1024, 1023]] {
            let mut sort = Vec::with_capacity(12);
            let mut heap = Vec::with_capacity(12);
            for i in 0..12 {
                if i % 2 == 0 {
                    sort.push(elapsed::<false>(&d, &b));
                    heap.push(elapsed::<true>(&d, &b));
                } else {
                    heap.push(elapsed::<true>(&d, &b));
                    sort.push(elapsed::<false>(&d, &b));
                }
            }
            sort.sort_unstable();
            heap.sort_unstable();
            println!(
                "{b:?}: sort {} ns heap {} ns",
                (sort[5] + sort[6]) / 2,
                (heap[5] + heap[6]) / 2
            );
        }
    }
}
