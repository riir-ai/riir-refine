//! Batch 616 (Plan 605), sec half. Standalone:
//! `rustc --edition 2024 -D warnings [-O] b616_sec_fixtures.rs`.
//! The memfd rule is modelled here so it runs anywhere; the real syscalls are
//! in `.plans/p605_linux_probes/seal.rs`.
use std::collections::{HashMap, HashSet};

struct Shared {
    size: usize,
    sealed: bool,
}

impl Shared {
    fn truncate(&mut self, size: usize) {
        if size >= self.size || !self.sealed {
            self.size = size;
        }
    }
}

type Peer = fn(&mut Shared);

fn size_then_seal(file: &mut Shared, between: Peer) -> Option<usize> {
    let size = file.size;
    between(file);
    file.sealed.then_some(size)
}

fn seal_then_size(file: &mut Shared, between: Peer) -> Option<usize> {
    let sealed = file.sealed;
    between(file);
    sealed.then_some(file.size)
}

fn memfd_order() {
    let shrink_then_seal: Peer = |f| {
        f.truncate(4096);
        f.sealed = true;
    };
    let faults = |mapped: Option<usize>, file: &Shared| mapped.is_some_and(|n| n > file.size);
    let fresh = |sealed| Shared {
        size: 16384,
        sealed,
    };

    let mut file = fresh(false);
    let mapped = size_then_seal(&mut file, shrink_then_seal);
    assert!(faults(mapped, &file), "check passes on a stale size");

    let mut file = fresh(false);
    let mapped = seal_then_size(&mut file, shrink_then_seal);
    assert_eq!(mapped, None, "not sealed when checked, so refused");

    let mut file = fresh(true);
    let mapped = seal_then_size(&mut file, |f| f.truncate(0));
    file.truncate(1);
    assert_eq!(mapped, Some(16384));
    assert!(
        !faults(mapped, &file),
        "a sealed file cannot shrink before or after the map"
    );
}

const MAX_DEPTH: u32 = 64;
type Graph = Vec<Vec<usize>>;

fn flag_walk(g: &Graph, node: usize, depth: u32, done: &mut HashSet<usize>) -> bool {
    if depth > MAX_DEPTH {
        return false;
    }
    if done.contains(&node) {
        return true;
    }
    let ok = g[node].iter().all(|&c| flag_walk(g, c, depth + 1, done));
    done.insert(node);
    ok
}

fn height_walk(
    g: &Graph,
    node: usize,
    depth: u32,
    heights: &mut HashMap<usize, u32>,
) -> Option<u32> {
    if depth > MAX_DEPTH {
        return None;
    }
    if let Some(&height) = heights.get(&node) {
        return (depth + height <= MAX_DEPTH).then_some(height);
    }
    let mut height = 0;
    for &child in &g[node] {
        height = height.max(1 + height_walk(g, child, depth + 1, heights)?);
    }
    heights.insert(node, height);
    Some(height)
}

fn orders(n: usize) -> Vec<Vec<usize>> {
    let forward: Vec<usize> = (0..n).collect();
    let mut all = vec![forward.iter().rev().copied().collect(), forward.clone()];
    let mut seed = 7u64;
    for _ in 0..200 {
        let mut order = forward.clone();
        for i in (1..n).rev() {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            order.swap(i, (seed >> 33) as usize % (i + 1));
        }
        all.push(order);
    }
    all
}

fn depth_cap() {
    let chain = |n: usize| -> Graph {
        (0..n)
            .map(|i| if i + 1 < n { vec![i + 1] } else { vec![] })
            .collect()
    };
    let flag = |g: &Graph, order: &[usize]| {
        let mut done = HashSet::new();
        order.iter().all(|&root| flag_walk(g, root, 0, &mut done))
    };
    let height = |g: &Graph, order: &[usize]| {
        let mut heights = HashMap::new();
        order
            .iter()
            .all(|&root| height_walk(g, root, 0, &mut heights).is_some())
    };

    let deep = chain(1000);
    let leaf_first: Vec<usize> = (0..1000).rev().collect();
    assert!(flag(&deep, &leaf_first), "1000 levels pass a cap of 64");

    let over = chain(100);
    let accepted = orders(100).iter().filter(|o| flag(&over, o)).count();
    assert!(
        accepted > 1 && accepted < orders(100).len(),
        "the verdict depends on order"
    );
    for order in orders(100) {
        assert!(!height(&over, &order));
    }
    // Exactly at the limit passes in every order, and so does a shared child.
    for order in orders(65) {
        assert!(height(&chain(65), &order));
    }
    for order in orders(66) {
        assert!(!height(&chain(66), &order));
    }
    let diamond: Graph = vec![vec![1, 2], vec![3], vec![3], vec![]];
    for order in orders(4) {
        assert!(height(&diamond, &order));
    }
}

fn main() {
    memfd_order();
    depth_cap();
    println!("b616 sec: 2/2");
}
