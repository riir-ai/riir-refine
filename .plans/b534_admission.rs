//! Plan 530. A serial trace under one host lock. Byte costs are state sizes in this fixture.
#![cfg(test)]
const LEADER: &[u8] = b"abcdefghA";
const INPUTS: [&[u8]; 5] = [
    LEADER,
    b"abcdefghB",
    b"abcdefghC",
    b"abcdefghD",
    b"unrelated",
];

#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Host {
    cut: usize,
    pending: usize,
    promised_bytes: usize,
    promised_slots: usize,
}

#[derive(Clone, Copy)]
struct Request {
    owner: u8,
    lookahead: usize,
    position: usize,
    waits: bool,
    allocation: bool,
    chunks: &'static [usize],
}

const BASE: Request = Request {
    owner: 1,
    lookahead: 0,
    position: 1,
    waits: true,
    allocation: true,
    chunks: &[2, 4, 6, 8],
};

impl Host {
    fn join(&mut self, input: &[u8], r: Request) -> bool {
        if !r.waits || r.owner != BASE.owner {
            return false;
        }
        let shared = LEADER.iter().zip(input).take_while(|(a, b)| a == b).count();
        let limit = shared
            .saturating_sub(r.lookahead)
            .min(input.len().min(LEADER.len()).saturating_sub(1));
        let cut = if self.cut > 0 {
            self.cut
        } else {
            limit / 2 * 2
        };
        if cut <= r.position
            || cut > limit
            || !r.chunks.contains(&cut)
            || !BASE
                .chunks
                .iter()
                .take_while(|&&x| x < cut)
                .eq(r.chunks.iter().take_while(|&&x| x < cut))
        {
            return false;
        }
        if self.cut == 0 {
            if self.promised_slots >= 1 || self.promised_bytes > 8 - cut || !r.allocation {
                return false;
            }
            self.cut = cut;
            self.promised_bytes += cut;
            self.promised_slots += 1;
        }
        self.pending += 1;
        true
    }

    fn release(&mut self) {
        assert!(self.pending > 0);
        self.pending -= 1;
        if self.pending == 0 {
            self.promised_bytes -= self.cut;
            self.promised_slots -= 1;
            self.cut = 0;
        }
    }
}

fn eval(mut state: u64, tokens: &[u8], rows: &mut usize) -> u64 {
    for &token in tokens {
        *rows += 1;
        state = state.rotate_left(7) ^ u64::from(token);
    }
    state
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Independent,
    Share,
    Timeout,
    Cancel,
    Recompute,
}

fn trace(mode: Mode) -> (Vec<(u8, u64)>, usize, usize) {
    let mut host = Host::default();
    let mut rows = 0;
    let mut answers = Vec::new();
    let waits = INPUTS[1..]
        .iter()
        .map(|s| mode != Mode::Independent && host.join(s, BASE))
        .collect::<Vec<_>>();
    let count = host.pending;
    assert_eq!(host.promised_slots, usize::from(count > 0));
    let cut = host.cut;
    if mode == Mode::Cancel {
        while host.pending > 0 {
            host.release();
        }
    }
    // After cancellation the original request retries from zero, with no published state.
    let publish = if mode == Mode::Cancel { 0 } else { cut };
    let saved = eval(0, &LEADER[..publish], &mut rows);
    let leader = eval(saved, &LEADER[publish..], &mut rows);
    answers.push((leader as u8, leader));
    for (&input, waiting) in INPUTS[1..].iter().zip(waits) {
        if waiting && mode == Mode::Timeout {
            host.release();
        }
        let state = if waiting && mode == Mode::Share {
            eval(saved, &input[cut..], &mut rows)
        } else {
            eval(0, input, &mut rows)
        };
        if waiting && matches!(mode, Mode::Share | Mode::Recompute) {
            host.release();
        }
        answers.push((state as u8, state));
    }
    assert_eq!(host, Host::default());
    (answers, rows, count)
}

#[test]
fn one_mark_three_waits() {
    let (reference, full, _) = trace(Mode::Independent);
    let (shared, rows, waits) = trace(Mode::Share);
    assert_eq!(shared, reference);
    assert_eq!((full, rows, waits), (45, 21, 3));
    for mode in [Mode::Timeout, Mode::Cancel, Mode::Recompute] {
        let (answers, work, n) = trace(mode);
        assert_eq!(answers, reference);
        assert_eq!((work, n), (full, 3));
        assert!(work > rows);
    }
}

#[test]
fn boundaries_and_refusals() {
    for r in [
        Request { owner: 2, ..BASE },
        Request {
            position: 8,
            ..BASE
        },
        Request {
            waits: false,
            ..BASE
        },
        Request {
            allocation: false,
            ..BASE
        },
        Request {
            chunks: &[2, 6, 8],
            ..BASE
        },
        Request {
            lookahead: 8,
            ..BASE
        },
    ] {
        let mut h = Host::default();
        assert!(!h.join(INPUTS[1], r));
        assert_eq!(h, Host::default());
    }
    for mut h in [
        Host {
            promised_bytes: 1,
            ..Host::default()
        },
        Host {
            promised_slots: 1,
            ..Host::default()
        },
    ] {
        let before = h;
        assert!(!h.join(INPUTS[1], BASE));
        assert_eq!(h, before);
    }
    let mut h = Host::default();
    assert!(h.join(
        INPUTS[1],
        Request {
            lookahead: 1,
            ..BASE
        }
    ));
    assert_eq!(h.cut, 6);
    assert!(h.join(
        INPUTS[2],
        Request {
            allocation: false,
            ..BASE
        }
    ));
    assert_eq!(
        (h.cut, h.pending, h.promised_slots, h.promised_bytes),
        (6, 2, 1, 6)
    );
    h.release();
    h.release();
    assert!(h.join(b"abcdefgh", BASE));
    assert_eq!(h.cut, 6);
    h.release();
    assert_eq!(h, Host::default());
}
