//! Plan 543 R2. Toy unsigned KV packing, independent of MLX's numerical format.
//! The test isolates traversal from the leaf's conversion and metadata policy.

#[derive(Clone, Debug, PartialEq)]
enum Cache {
    CacheList(Vec<Cache>),
    List(Vec<Cache>),
    Tuple(Box<[Cache]>),
    Rotating(Vec<u8>),
    BatchRotating(Vec<u8>),
    Recurrent(u32),
    Leaf(Leaf),
}

#[derive(Clone, Debug, PartialEq)]
struct Leaf {
    offset: usize,
    sink_limit: Option<usize>,
    indexer: Option<Vec<u32>>,
    bytes: Vec<u8>,
    bits: Option<u8>,
}

impl Leaf {
    fn convert(&mut self, bits: u8) {
        if bits == 4 {
            self.bytes = self
                .bytes
                .chunks(2)
                .map(|pair| (pair[0] >> 4) | (pair.get(1).copied().unwrap_or(0) & 0xf0))
                .collect();
        } else {
            assert_eq!(bits, 8);
        }
        self.bits = Some(bits);
    }
}

fn quantize(cache: &mut Cache, start: usize, bits: u8) {
    match cache {
        Cache::CacheList(children) | Cache::List(children) => {
            for child in children {
                quantize(child, start, bits);
            }
        }
        Cache::Tuple(children) => {
            for child in children.iter_mut() {
                quantize(child, start, bits);
            }
        }
        Cache::Leaf(kv) if kv.bits.is_none() && kv.sink_limit.is_none() && kv.offset >= start => {
            kv.convert(bits);
        }
        Cache::Leaf(_) | Cache::Rotating(_) | Cache::BatchRotating(_) | Cache::Recurrent(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leaf(offset: usize, sink_limit: Option<usize>, indexer: Option<Vec<u32>>) -> Leaf {
        Leaf {
            offset,
            sink_limit,
            indexer,
            bytes: vec![0xa3, 0x56, 0x7f],
            bits: None,
        }
    }

    fn wrapped(kind: usize, children: Vec<Cache>) -> Cache {
        match kind {
            0 => Cache::CacheList(children),
            1 => Cache::List(children),
            2 => Cache::Tuple(children.into_boxed_slice()),
            _ => unreachable!(),
        }
    }

    #[test]
    fn all_container_pairs_preserve_unconverted_state_and_packed_bytes() {
        for outer in 0..3 {
            for inner in 0..3 {
                for bits in [4, 8] {
                    let tree = |converted: bool| {
                        let eligible = |mut kv: Leaf| {
                            if converted {
                                // Literal oracle for low-nibble-first packing and odd tail.
                                kv.bytes = match bits {
                                    4 => vec![0x5a, 0x07],
                                    8 => vec![0xa3, 0x56, 0x7f],
                                    _ => unreachable!(),
                                };
                                kv.bits = Some(bits);
                            }
                            Cache::Leaf(kv)
                        };
                        wrapped(
                            outer,
                            vec![
                                Cache::Rotating(vec![1]),
                                wrapped(
                                    inner,
                                    vec![
                                        Cache::BatchRotating(vec![2]),
                                        Cache::Recurrent(17),
                                        Cache::Leaf(leaf(10, Some(8), None)),
                                        Cache::Leaf(leaf(9, None, None)),
                                        eligible(leaf(10, None, Some(vec![42, 1]))),
                                        Cache::Leaf(Leaf {
                                            bits: Some(4),
                                            bytes: vec![0x1f],
                                            ..leaf(12, None, None)
                                        }),
                                    ],
                                ),
                                eligible(leaf(11, None, None)),
                                wrapped(inner, vec![]),
                            ],
                        )
                    };
                    let mut actual = tree(false);
                    quantize(&mut actual, 10, bits);
                    assert_eq!(actual, tree(true));
                    let once = actual.clone();
                    quantize(&mut actual, 10, bits);
                    assert_eq!(actual, once);
                }
            }
        }
    }
}
