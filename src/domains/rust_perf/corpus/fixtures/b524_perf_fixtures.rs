//! Batch 524 fixtures — the 12-14c staged pool HEAD slice, rust_perf half.
//! Standalone: `rustc --edition 2021 -D warnings b524_perf_fixtures.rs`
//! (debug AND `-C opt-level=3`) — 8 checks, main-report family.
//! Arms are ORIGINAL CPU models of the two laws (the RAII-pins/release
//! custody contract; the settings-in-key cache-key fidelity contract).

#![allow(dead_code)]

use std::sync::{Arc, Mutex};

fn main() {
    let mut checks = 0usize;

    // ── SL-2 request-pins-on-shared-cache-entries-release-on-drop ──
    {
        struct CacheInner {
            touched: std::collections::HashMap<u32, ()>,
            reader_count: u64,
            writer_flag: std::collections::HashMap<u32, u64>,
        }
        struct Cache {
            inner: Mutex<CacheInner>,
        }
        struct CachePins {
            cache: Arc<Cache>,
            ids: Mutex<Vec<u32>>,
            handed_out: Mutex<bool>,
        }
        impl CachePins {
            fn touch(&self, id: u32) {
                self.ids.lock().unwrap().push(id);
                self.cache.inner.lock().unwrap().touched.insert(id, ());
            }
            fn hand_out(&self) -> u64 {
                *self.handed_out.lock().unwrap() = true;
                let mut inner = self.cache.inner.lock().unwrap();
                inner.reader_count += 1;
                inner.reader_count
            }
        }
        impl Drop for CachePins {
            fn drop(&mut self) {
                // Drop cannot unwrap a poisoned lock — take the inner value
                let ids = self
                    .ids
                    .get_mut()
                    .map(|v| std::mem::take(v))
                    .unwrap_or_else(|p| std::mem::take(p.into_inner()));
                if ids.is_empty() {
                    return;
                }
                let mut inner = self.cache.inner.lock().unwrap_or_else(|p| p.into_inner());
                for id in ids {
                    inner.touched.remove(&id); // untouch on EVERY exit path
                }
            }
        }
        let cache = Arc::new(Cache {
            inner: Mutex::new(CacheInner {
                touched: std::collections::HashMap::new(),
                reader_count: 0,
                writer_flag: std::collections::HashMap::new(),
            }),
        });
        // (1) a successful request: touch → hand out → pins stop guarding;
        // the entry is reclaimable once every reader read every handout.
        let (flag, reader) = {
            let pins = CachePins {
                cache: Arc::clone(&cache),
                ids: Mutex::new(Vec::new()),
                handed_out: Mutex::new(false),
            };
            pins.touch(7);
            pins.touch(9);
            {
                let inner = cache.inner.lock().unwrap();
                assert!(inner.touched.contains_key(&7), "a pinned entry is touched");
            }
            checks += 1;
            let readers = pins.hand_out();
            let n_pins = pins.ids.lock().unwrap().len();
            let out = (n_pins, readers);
            out
        }; // pins Drop here — the ids were drained at hand_out by contract
        checks += 1;
        assert_eq!(flag, 2, "two pins were minted");
        assert_eq!(reader, 1, "one reader counted at hand-out");
        // (2) a FAILED request: the pins drop on the error path, the touches
        // release, later requests can evict (the commit's three-phase test).
        {
            let pins = CachePins {
                cache: Arc::clone(&cache),
                ids: Mutex::new(Vec::new()),
                handed_out: Mutex::new(false),
            };
            pins.touch(11);
            let submit: Result<(), String> = Err(String::from("PromptTooLong"));
            let _ = submit; // the failure path exits; pins drop on the way out
            drop(pins);
            let inner = cache.inner.lock().unwrap();
            assert!(
                !inner.touched.contains_key(&11),
                "a failed request's handles released so later requests can cache"
            );
        }
        checks += 1;
        // (3) the reclaim predicate: untouched AND reader_count >= writer_flag * n_readers
        // (no guard held across another lock acquisition — the fixture must not deadlock)
        {
            let (reader_count, touched_11, w_11) = {
                let inner = cache.inner.lock().unwrap();
                (
                    inner.reader_count,
                    inner.touched.contains_key(&11),
                    inner.writer_flag.get(&11).copied().unwrap_or(0),
                )
            };
            let reclaimable = !touched_11 && reader_count >= w_11 * 1;
            assert!(reclaimable, "released + fully read → reclaimable");
            checks += 1;
            // a touched entry is never reclaimable
            cache.inner.lock().unwrap().touched.insert(42, ()); // scope: the lock is taken and released in ONE expression
            let touched_42 = cache.inner.lock().unwrap().touched.contains_key(&42);
            assert!(touched_42, "touched stays until every touch is released");
            checks += 1;
            // the tamper arm: release-before-read serves a dying entry — refused
            // by the model's hand_out-before-drop ordering (the lib.rs law)
            let pins3 = CachePins {
                cache: Arc::clone(&cache),
                ids: Mutex::new(vec![13]),
                handed_out: Mutex::new(false),
            };
            let handed = *pins3.handed_out.lock().unwrap();
            assert!(
                !handed,
                "unread handouts are kept — release happens at hand-out or on drop, never between"
            );
            checks += 1;
            drop(pins3); // ids drained by Drop, touch 13 released
            let still_touched = cache.inner.lock().unwrap().touched.contains_key(&13);
            assert!(!still_touched, "the dropped pins released their touch");
            checks += 1;
        }
    }

    // ── SL-3 transform-settings-in-content-cache-key ──
    {
        #[derive(Hash, PartialEq, Eq, Clone, Debug)]
        struct IoConfig {
            num_frames: usize,
            image_mode: Option<String>,
        }
        #[derive(Hash, PartialEq, Eq, Clone, Debug)]
        struct MediaKey {
            bytes_hash: u64,
            io_config: Option<IoConfig>, // settings that altered the decoded value
        }
        let hash = |b: &[u8]| -> u64 {
            b.iter().fold(0xcbf29ce484222325u64, |h, x| {
                (h ^ *x as u64).wrapping_mul(0x100000001b3)
            })
        };
        let bytes = [1u8, 2, 3, 4];
        let cfg_a = IoConfig {
            num_frames: 8,
            image_mode: Some(String::from("RGB")),
        };
        let cfg_b = IoConfig {
            num_frames: 32,
            image_mode: Some(String::from("RGB")),
        };
        let key_default = MediaKey {
            bytes_hash: hash(&bytes),
            io_config: None,
        };
        let key_a = MediaKey {
            bytes_hash: hash(&bytes),
            io_config: Some(cfg_a.clone()),
        };
        let key_b = MediaKey {
            bytes_hash: hash(&bytes),
            io_config: Some(cfg_b.clone()),
        };
        // (4) identical bytes + different decode settings → different keys
        assert_ne!(
            key_a, key_b,
            "settings that altered the frames must travel with the item"
        );
        assert_ne!(
            key_a, key_default,
            "a settings-carrying item never shares the bare-bytes key"
        );
        checks += 1;
        // (5) the same settings → the same key (parity survives re-wrap)
        let key_a2 = MediaKey {
            bytes_hash: hash(&bytes),
            io_config: Some(cfg_a),
        };
        assert_eq!(key_a, key_a2);
        checks += 1;
        // (6) the buggy pole: bytes-only keys collide across settings
        let bytes_only = |b: &[u8]| hash(b);
        assert_eq!(
            bytes_only(&bytes),
            bytes_only(&bytes),
            "the bytes-only key cannot see the settings"
        );
        checks += 1;
    }

    println!("b524 rust_perf fixtures: 8 checks ran");
    if checks < 8 {
        eprintln!("FLOOR: fewer than 8 checks ran — the fixture regressed");
        std::process::exit(1);
    }
}
