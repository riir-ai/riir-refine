// Plan 528 S1. A scalar translation stands in for one transform.
// The two implementations share the frame clock and settlement semantics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Update {
    id: usize,
    position: i32,
    jump: bool,
}

pub struct Input {
    initial: Vec<i32>,
    updates: Vec<Update>,
}

pub fn make_input(n: usize) -> Input {
    let mut updates = Vec::with_capacity(2 * n);
    for pass in 1..=2 {
        updates.extend((0..n).map(|id| Update {
            id,
            position: id as i32 + pass,
            jump: (id % 5 == 0) == (pass == 2),
        }));
    }
    Input {
        initial: (0..n as i32).collect(),
        updates,
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Motion {
    // (previous, current)
    poses: Vec<(i32, i32)>,
    pending: Vec<Update>,
    index: Vec<usize>,
    moving: Vec<usize>,
}

impl Motion {
    fn new(input: &Input, indexed: bool) -> Self {
        let n = input.initial.len();
        Self {
            poses: input.initial.iter().map(|&x| (x, x)).collect(),
            pending: Vec::with_capacity(if indexed { n } else { input.updates.len() }),
            index: vec![usize::MAX; if indexed { n } else { 0 }],
            moving: Vec::with_capacity(n),
        }
    }

    fn read<const INDEXED: bool>(&self, id: usize) -> i32 {
        let latest = if INDEXED {
            self.pending.get(self.index[id])
        } else {
            self.pending.iter().rev().find(|u| u.id == id)
        };
        latest.map_or(self.poses[id].1, |u| u.position)
    }

    fn write<const INDEXED: bool>(&mut self, update: Update) {
        if INDEXED {
            let slot = &mut self.index[update.id];
            if let Some(old) = self.pending.get_mut(*slot) {
                *old = update;
                return;
            }
            *slot = self.pending.len();
        }
        self.pending.push(update);
    }

    fn commit<const INDEXED: bool>(&mut self) {
        for id in self.moving.drain(..) {
            self.poses[id].0 = self.poses[id].1;
        }
        if !INDEXED {
            // Stable ordering lets the final write win within each group.
            self.pending.sort_by_key(|u| u.id);
        }
        for (i, u) in self.pending.iter().enumerate() {
            if INDEXED {
                self.index[u.id] = usize::MAX;
            } else if self.pending.get(i + 1).is_some_and(|next| next.id == u.id) {
                continue;
            }
            let pose = &mut self.poses[u.id];
            let previous = if u.jump {
                u.position
            } else {
                self.moving.push(u.id);
                pose.1
            };
            *pose = (previous, u.position);
        }
        self.pending.clear();
    }
}

fn run<const INDEXED: bool>(input: &Input) {
    let mut table = Motion::new(input, INDEXED);
    for &update in &input.updates {
        std::hint::black_box(table.read::<INDEXED>(update.id));
        table.write::<INDEXED>(update);
    }
    table.commit::<INDEXED>();
    std::hint::black_box(table);
}

pub fn run_buggy(input: &Input) {
    run::<false>(input);
}
pub fn run_fixed(input: &Input) {
    run::<true>(input);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_write_controls_jump_and_history_across_frames() {
        let input = make_input(3);
        let mut scan = Motion::new(&input, false);
        let mut direct = Motion::new(&input, true);
        for (id, position, jump) in [(1, 8, true), (0, 4, false), (1, 9, false), (0, 7, true)] {
            let u = Update { id, position, jump };
            scan.write::<false>(u);
            direct.write::<true>(u);
            for k in 0..3 {
                assert_eq!(scan.read::<false>(k), direct.read::<true>(k));
            }
            assert_eq!(direct.read::<true>(id), position);
        }
        assert_eq!((scan.pending.len(), direct.pending.len()), (4, 2));
        for expected in [
            [(7, 7), (1, 9), (2, 2)],
            [(7, 7), (9, 9), (2, 2)],
            [(7, 7), (9, 9), (2, 6)],
        ] {
            scan.commit::<false>();
            direct.commit::<true>();
            assert_eq!(scan.poses, expected);
            assert_eq!(direct.poses, expected);
            assert_eq!(direct.index, [usize::MAX; 3]);
            if expected[1] == (9, 9) && expected[2] == (2, 2) {
                let u = Update {
                    id: 2,
                    position: 6,
                    jump: false,
                };
                scan.write::<false>(u);
                direct.write::<true>(u);
                assert_eq!(direct.read::<true>(1), 9);
            }
        }
    }

    #[test]
    fn measured_inputs_match_at_every_read_and_commit() {
        for n in [0, 1, 64, 256, 1024] {
            let input = make_input(n);
            let mut scan = Motion::new(&input, false);
            let mut direct = Motion::new(&input, true);
            for &u in &input.updates {
                assert_eq!(scan.read::<false>(u.id), direct.read::<true>(u.id));
                scan.write::<false>(u);
                direct.write::<true>(u);
            }
            scan.commit::<false>();
            direct.commit::<true>();
            assert_eq!(scan.poses, direct.poses);
            run_buggy(&input);
            run_fixed(&input);
        }
    }
}
