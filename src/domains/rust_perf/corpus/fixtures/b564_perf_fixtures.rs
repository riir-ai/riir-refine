mod grid {
    use std::collections::{BTreeMap, BTreeSet};

    const SIDE: usize = 512;
    const EMPTY: u16 = u16::MAX;
    type Pair = (usize, usize);
    type Payload = (u32, usize, bool); // rank, product, flag

    // Match the conservative live-count contract even at the sentinel itself.
    fn fits(live: usize) -> bool {
        live < usize::from(EMPTY)
    }

    pub fn run() {
        let reference: BTreeMap<Pair, Payload> = BTreeMap::from([
            ((40, 70), (11, 8000, true)),
            ((70, 40), (2, 8000, false)), // same product, earlier rank
            ((70, 70), (2, 7000, true)),  // rank tie, smaller external ID
            ((7000, 40), (4, 6000, false)),
            ((8000, 7000), (5, 9000, true)),
            ((40, 8000), (9, 5000, true)),
            ((6000, 40), (7, 5000, false)),
            ((70, 9000), (12, 5000, true)),
        ]);
        let mut best = BTreeMap::new();
        for &(rank, product, _) in reference.values() {
            let prior = best.entry(product).or_insert(rank);
            *prior = rank.min(*prior);
        }
        let ordered: BTreeSet<_> = best.iter().map(|(&id, &rank)| (rank, id)).collect();
        let mut external: Vec<_> = (1..=510).collect();
        external.extend(ordered.iter().map(|&(_, id)| id));
        let internal: BTreeMap<_, _> = external
            .iter()
            .enumerate()
            .map(|(i, &id)| (id, i))
            .collect();
        assert_eq!(external.len(), internal.len());
        for (i, &id) in external.iter().enumerate() {
            assert_eq!(internal[&id], i);
        }
        assert_eq!(&external[510..], &[7000, 8000, 6000, 9000, 5000]);

        let mut slots = vec![EMPTY; SIDE * SIDE];
        let mut values = Vec::with_capacity(reference.len());
        let mut tail = BTreeMap::new();
        for (&(a, b), &(rank, product, flag)) in &reference {
            let (i, j) = (internal[&a], internal[&b]);
            let payload = (rank, internal[&product], flag);
            if i < SIDE && j < SIDE {
                assert!(fits(values.len() + 1), "widen the index before packing");
                let cell = &mut slots[i * SIDE + j];
                assert_eq!(*cell, EMPTY);
                *cell = u16::try_from(values.len()).unwrap();
                values.push(payload);
            } else {
                assert!(tail.insert((i, j), payload).is_none());
            }
        }
        assert_eq!((values.len(), tail.len()), (6, 2));
        let lookup = |i: usize, j: usize| {
            let entry = if i < SIDE && j < SIDE {
                let slot = slots[i * SIDE + j];
                (slot != EMPTY).then(|| values[usize::from(slot)])
            } else {
                tail.get(&(i, j)).copied()
            };
            entry.map(|(rank, product, flag)| (rank, external[product], flag))
        };
        for (i, &a) in external.iter().enumerate() {
            for (j, &b) in external.iter().enumerate() {
                assert_eq!(lookup(i, j), reference.get(&(a, b)).copied());
            }
        }
        assert_eq!(lookup(511, 511), None);
        assert_eq!(lookup(512, 511), None);
        assert_eq!(lookup(512, 39), Some((7, 5000, false)));
        assert_eq!(lookup(511, 510), Some((5, 9000, true)));
        assert_eq!(lookup(510, 39), Some((4, 6000, false)));
        assert_ne!(reference[&(40, 70)].0, best[&8000]);
        assert!(fits(65_534));
        assert!(!fits(65_535));
        assert!(!fits(65_536));
    }
}
mod tokens {
    // Raw added-token matching. Boundary fixtures use ASCII word semantics only.
    use std::collections::{BTreeSet, HashMap};
    type Hit = Option<(usize, usize)>; // byte offset and token length
    fn allowed(s: &[u8], i: usize, n: usize, whole: bool) -> bool {
        let word = |b: &u8| b.is_ascii_alphanumeric() || *b == b'_';
        !whole || (!s[..i].last().is_some_and(word) && !s[i + n..].first().is_some_and(word))
    }
    fn oracle(keys: &[&[u8]], s: &[u8], whole: bool) -> Hit {
        for i in 0..s.len() {
            let best = keys
                .iter()
                .filter(|k| s[i..].starts_with(k))
                .map(|k| k.len())
                .max();
            if let Some(n) = best.filter(|&n| allowed(s, i, n, whole)) {
                return Some((i, n));
            }
        }
        None
    }
    struct Index<'a> {
        groups: HashMap<u8, &'a [u8]>,
        lengths: HashMap<(u8, u8), BTreeSet<usize>>,
        keys: BTreeSet<&'a [u8]>,
        high: [u8; 16],
        low: [u8; 16],
        scalar: bool,
    }
    impl<'a> Index<'a> {
        fn new(keys: &[&'a [u8]]) -> Self {
            let mut groups = HashMap::<u8, &[u8]>::new();
            for &k in keys {
                assert!(!k.is_empty());
                let p = groups.entry(k[0]).or_insert(k);
                let shared = p.iter().zip(k).take_while(|(a, b)| a == b).count();
                *p = &p[..shared.min(k.len() - 1)];
            }
            let mut lengths = HashMap::<_, BTreeSet<_>>::new();
            let (mut high, mut low, mut next) = ([0u8; 16], [0u8; 16], 1u16);
            for &k in keys {
                let offset = groups[&k[0]].len();
                lengths
                    .entry((k[0], k[offset]))
                    .or_default()
                    .insert(k.len());
                let h = usize::from(k[0] >> 4);
                if high[h] == 0 {
                    high[h] = next as u8;
                    next = (next << 1).min(512);
                }
                low[usize::from(k[0] & 15)] |= high[h];
            }
            Self {
                groups,
                lengths,
                keys: keys.iter().copied().collect(),
                high,
                low,
                scalar: next > 256,
            }
        }
        fn find(&self, s: &[u8], whole: bool) -> Hit {
            for (window, chunk) in s.chunks(16).enumerate() {
                let mut mask = 0u16;
                for (j, &b) in chunk.iter().enumerate() {
                    let candidate = if self.scalar || chunk.len() < 16 {
                        self.groups.contains_key(&b)
                    } else {
                        self.high[usize::from(b >> 4)] & self.low[usize::from(b & 15)] != 0
                    };
                    mask |= u16::from(candidate) << j;
                }
                while mask != 0 {
                    let i = window * 16 + mask.trailing_zeros() as usize;
                    mask &= mask - 1;
                    let rest = &s[i..];
                    let p = self.groups[&rest[0]];
                    if !rest.starts_with(p) {
                        continue;
                    }
                    let Some(&b) = rest.get(p.len()) else {
                        continue;
                    };
                    let Some(ns) = self.lengths.get(&(rest[0], b)) else {
                        continue;
                    };
                    for &n in ns.iter().rev() {
                        if rest.get(..n).is_some_and(|v| self.keys.contains(v)) {
                            if allowed(s, i, n, whole) {
                                return Some((i, n));
                            }
                            break;
                        }
                    }
                }
            }
            None
        }
    }
    pub fn run() {
        let keys: &[&[u8]] = &[
            b"OAOO",
            b"x",
            b"xy",
            b"xyz",
            b"cat",
            b"abz",
            b"abcdefghij1",
            b"abcdefghij2",
        ];
        let index = Index::new(keys);
        assert!(!index.scalar);
        assert_eq!(index.find(b"OAOAOO", false), Some((2, 4)));
        assert_eq!(index.find(b"x", false), Some((0, 1)));
        assert_eq!(index.find(b"xyz", false), Some((0, 3)));
        assert_eq!(index.find(b"cat_ cat", true), Some((5, 3)));
        // Same post-prefix discriminator and length, first ten bytes agree.
        assert_eq!(index.groups[&b'a'], b"ab");
        assert_eq!(index.find(b"abcdefghij3", false), None);
        let wide: &[&[u8]] = &[
            b"0", b"A", b"R", b"c", b"t", b"\x80", b"\x90", b"\xa0", b"\xb0",
        ];
        let slow = Index::new(wide);
        assert!(slow.scalar);
        assert_eq!(slow.find(b"...............\xb0", false), Some((15, 1)));
        for pad in 0..33 {
            for body in [
                b"OAOAOO".as_slice(),
                b"xx xyz",
                b"cat_ cat",
                b"abcdefghij3 abcdefghij2",
                b"\xb0",
            ] {
                let mut s = vec![b'.'; pad];
                s.extend_from_slice(body);
                for whole in [true, false] {
                    assert_eq!(index.find(&s, whole), oracle(keys, &s, whole));
                    assert_eq!(slow.find(&s, whole), oracle(wide, &s, whole));
                }
            }
        }
    }
}
fn main() {
    grid::run();
    tokens::run();
    println!("Batch 564 fixtures passed");
}
