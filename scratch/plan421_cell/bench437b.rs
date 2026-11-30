
struct Xs(u64);
impl Xs {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
}

const G: usize = 32;

pub struct Input {
    w: Vec<f32>,
    scales: Vec<f32>,
}

fn run_buggy(input: &Input, out: &mut Vec<f32>) {
    out.clear();
    out.resize(input.w.len(), 0.0);
    for ((grp, o), &s) in input.w.chunks(G).zip(out.chunks_mut(G)).zip(&input.scales) {
        for (x, y) in grp.iter().zip(o.iter_mut()) {
            *y = if s == 0.0 { 0.0 } else { x / s };
        }
    }
}

fn run_fixed(input: &Input, out: &mut Vec<f32>) {
    out.clear();
    out.resize(input.w.len(), 0.0);
    for ((grp, o), &s) in input.w.chunks(G).zip(out.chunks_mut(G)).zip(&input.scales) {
        if s == 0.0 {
            continue; // already +0.0
        }
        let inv = 1.0 / s;
        for (x, y) in grp.iter().zip(o.iter_mut()) {
            *y = x * inv;
        }
    }
}

pub fn make_input(n: usize) -> Input {
    let groups = n.max(G) / G;
    let mut xs = Xs(0x5eed_1437);
    let w: Vec<f32> = (0..groups * G).map(|_| xs.unit() * 12.0 - 6.0).collect();
    let scales: Vec<f32> = (0..groups)
        .map(|i| if i % 64 == 63 { 0.0 } else { 0.05 + xs.unit() * 3.0 })
        .collect();
    Input { w, scales }
}

pub fn run_buggy_entry(input: &Input) {
    let mut out = Vec::with_capacity(input.w.len());
    run_buggy(input, &mut out);
    std::hint::black_box(&out);
}

pub fn run_fixed_entry(input: &Input) {
    let mut out = Vec::with_capacity(input.w.len());
    run_fixed(input, &mut out);
    std::hint::black_box(&out);
}

fn time_arm(f: fn(&Input), input: &Input, reps: usize) -> f64 {
    let t = std::time::Instant::now();
    for _ in 0..reps { f(input); }
    t.elapsed().as_nanos() as f64 / reps as f64
}

fn main() {
    // correctness: outputs within 1 ulp, zero groups +0.0 in both arms
    for &n in &[4_096usize, 65_536, 1_048_576] {
        let inp = make_input(n);
        let (mut a, mut b) = (Vec::new(), Vec::new());
        run_buggy(&inp, &mut a);
        run_fixed(&inp, &mut b);
        let mut differ = 0usize;
        for (x, y) in a.iter().zip(&b) {
            let d = (x.to_bits() as i64 - y.to_bits() as i64).unsigned_abs();
            assert!(d <= 1, "ulp {d}");
            differ += (d != 0) as usize;
        }
        let total_elems = a.len();
        // time: 15 interleaved rounds, alternating order, min + median per arm
        let reps = (8_000_000 / n).max(3);
        let (mut tb, mut tf) = (Vec::new(), Vec::new());
        for r in 0..15 {
            if r % 2 == 0 {
                tb.push(time_arm(run_buggy_entry, &inp, reps));
                tf.push(time_arm(run_fixed_entry, &inp, reps));
            } else {
                tf.push(time_arm(run_fixed_entry, &inp, reps));
                tb.push(time_arm(run_buggy_entry, &inp, reps));
            }
        }
        tb.sort_by(|x, y| x.partial_cmp(y).unwrap());
        tf.sort_by(|x, y| x.partial_cmp(y).unwrap());
        println!(
            "n={n} reps={reps} buggy min {:.1}us med {:.1}us | fixed min {:.1}us med {:.1}us | fixed/buggy min {:.3} med {:.3} | 1-ulp differ {:.1}%",
            tb[0] / 1e3, tb[7] / 1e3, tf[0] / 1e3, tf[7] / 1e3, tf[0] / tb[0], tf[7] / tb[7],
            100.0 * differ as f64 / total_elems as f64
        );
    }
}
