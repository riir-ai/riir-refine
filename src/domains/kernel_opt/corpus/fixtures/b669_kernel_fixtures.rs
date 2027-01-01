//! Batch 650 `kernel_opt` fixtures, the lumen transcription (Plan 669 /
//! Research 664). Source: lumiscia/lumen @
//! `98f33e4c0323ce301d7d5c5d1fa80f3db7ab062f` (Apache-2.0). Original Rust
//! models, no source code copied.
//!
//! `naive` and `shipped` hold the two arms of
//! `borrowed-foreign-image-sync-writeback` (`entries_gpu_235`). The shipped
//! arm carries its own tests, and the one here runs the naive arm.
//!
//! Compiled and run before entry, debug and `-C opt-level=3`, no
//! dependencies, no warnings: `rustc --edition 2021 --test b669_kernel_fixtures.rs`

#[allow(dead_code)]
mod naive {
    // ref_shape: the consumer copies out of an image another library owns and
    // keeps its own idea of that image's state. It assumes the layout it saw
    // at setup, signals a value it counts itself, and never tells the owner
    // what it did, so the next user of the frame starts from stale words.
    #![allow(dead_code)]

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Layout {
        DecodeDst,
        TransferSrc,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Access {
        DecodeWrite,
        TransferRead,
    }

    /// The sync words the owning library keeps beside its image.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct OwnerWords {
        pub layout: Layout,
        pub access: Access,
        pub queue_family: u32,
        pub sem_value: u64,
    }

    /// One copy submission against the frame's image and timeline semaphore.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct CopySubmit {
        pub old_layout: Layout,
        pub new_layout: Layout,
        pub wait_value: u64,
        pub signal_value: u64,
    }

    pub trait RenderQueue {
        fn submit(&mut self, copy: CopySubmit) -> Result<(), String>;
    }

    /// The consumer's private bookkeeping, set once and then guessed at.
    pub struct NaiveConsumer {
        pub next_value: u64,
    }

    impl NaiveConsumer {
        pub fn copy(&mut self, queue: &mut impl RenderQueue) -> Result<(), String> {
            let wait_value = self.next_value;
            self.next_value += 1;
            queue.submit(CopySubmit {
                old_layout: Layout::DecodeDst,
                new_layout: Layout::TransferSrc,
                wait_value,
                signal_value: wait_value + 1,
            })
        }
    }
}

#[allow(dead_code)]
mod shipped {
    // opt_pattern: inside the owner's frame lock, read the owner's words, wait
    // on its semaphore at the recorded value and signal value + 1, copy from
    // the recorded layout, and write the new state back only once the submit
    // was accepted.
    #![allow(dead_code)]
    use std::sync::Mutex;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Layout {
        DecodeDst,
        TransferSrc,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Access {
        DecodeWrite,
        TransferRead,
    }

    pub const QUEUE_FAMILY_IGNORED: u32 = u32::MAX;

    /// The sync words the owning library keeps beside its image.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct OwnerWords {
        pub layout: Layout,
        pub access: Access,
        pub queue_family: u32,
        pub sem_value: u64,
    }

    /// One copy submission against the frame's image and timeline semaphore.
    /// The barrier's source scope is the widest one (all commands, all memory
    /// writes), which is why `OwnerWords::access` is never read.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct CopySubmit {
        pub old_layout: Layout,
        pub new_layout: Layout,
        pub wait_value: u64,
        pub signal_value: u64,
    }

    pub trait RenderQueue {
        fn submit(&mut self, copy: CopySubmit) -> Result<(), String>;
    }

    pub fn copy_from_owner(
        frame: &Mutex<OwnerWords>,
        queue: &mut impl RenderQueue,
    ) -> Result<(), String> {
        // The read, the submit and the write-back share one lock hold.
        let mut words = frame.lock().map_err(|e| e.to_string())?;
        let wait_value = words.sem_value;
        queue.submit(CopySubmit {
            old_layout: words.layout,
            new_layout: Layout::TransferSrc,
            wait_value,
            signal_value: wait_value + 1,
        })?;
        // A refused submit returned above and left the words as they were.
        *words = OwnerWords {
            layout: Layout::TransferSrc,
            access: Access::TransferRead,
            queue_family: QUEUE_FAMILY_IGNORED,
            sem_value: wait_value + 1,
        };
        Ok(())
    }

    /// A device that knows the image's real state and refuses a submission
    /// that disagrees with it.
    struct Device {
        layout: Layout,
        last_signal: u64,
        accepted: usize,
        refuse_next: bool,
    }

    impl RenderQueue for Device {
        fn submit(&mut self, copy: CopySubmit) -> Result<(), String> {
            if std::mem::take(&mut self.refuse_next) {
                return Err("device refused the submit".to_string());
            }
            if copy.old_layout != self.layout {
                return Err(format!("image is in {:?}", self.layout));
            }
            if copy.wait_value != self.last_signal || copy.signal_value <= self.last_signal {
                return Err(format!("semaphore is at {}", self.last_signal));
            }
            self.layout = copy.new_layout;
            self.last_signal = copy.signal_value;
            self.accepted += 1;
            Ok(())
        }
    }

    fn decoded_frame() -> (Mutex<OwnerWords>, Device) {
        let words = OwnerWords {
            layout: Layout::DecodeDst,
            access: Access::DecodeWrite,
            queue_family: 3,
            sem_value: 7,
        };
        let device = Device {
            layout: words.layout,
            last_signal: words.sem_value,
            accepted: 0,
            refuse_next: false,
        };
        (Mutex::new(words), device)
    }

    #[test]
    fn a_second_consumer_starts_from_the_first_ones_state() {
        let (frame, mut device) = decoded_frame();
        copy_from_owner(&frame, &mut device).unwrap();
        copy_from_owner(&frame, &mut device).unwrap();
        assert_eq!(device.accepted, 2);
        let words = *frame.lock().unwrap();
        assert_eq!(words.sem_value, 9);
        assert_eq!(words.layout, Layout::TransferSrc);
        assert_eq!(words.access, Access::TransferRead);
        assert_eq!(words.queue_family, QUEUE_FAMILY_IGNORED);
    }

    #[test]
    fn a_consumer_that_does_not_write_back_breaks_the_next_one() {
        let (frame, mut device) = decoded_frame();
        let stale = *frame.lock().unwrap();
        let copy = CopySubmit {
            old_layout: stale.layout,
            new_layout: Layout::TransferSrc,
            wait_value: stale.sem_value,
            signal_value: stale.sem_value + 1,
        };
        device.submit(copy).unwrap();
        // The owner's words still describe the frame before that copy.
        let error = copy_from_owner(&frame, &mut device).unwrap_err();
        assert!(error.contains("TransferSrc"), "{error}");
    }

    #[test]
    fn a_refused_submit_leaves_the_owners_words_alone() {
        let (frame, mut device) = decoded_frame();
        let before = *frame.lock().unwrap();
        device.refuse_next = true;
        copy_from_owner(&frame, &mut device).unwrap_err();
        assert_eq!(*frame.lock().unwrap(), before);
        copy_from_owner(&frame, &mut device).unwrap();
        assert_eq!(device.accepted, 1);
    }

    #[test]
    fn words_read_outside_the_lock_collide() {
        let (frame, mut device) = decoded_frame();
        // Two consumers read, then both submit.
        let first = *frame.lock().unwrap();
        let second = *frame.lock().unwrap();
        let submit = |words: OwnerWords| CopySubmit {
            old_layout: words.layout,
            new_layout: Layout::TransferSrc,
            wait_value: words.sem_value,
            signal_value: words.sem_value + 1,
        };
        assert!(device.submit(submit(first)).is_ok());
        assert!(device.submit(submit(second)).is_err());
    }

    /// Every submit takes the device lock on its own, so only the frame lock
    /// keeps one consumer's read, submit and write-back together.
    struct SharedDevice<'a>(&'a Mutex<Device>);

    impl RenderQueue for SharedDevice<'_> {
        fn submit(&mut self, copy: CopySubmit) -> Result<(), String> {
            self.0.lock().map_err(|e| e.to_string())?.submit(copy)
        }
    }

    #[test]
    fn copies_from_many_threads_keep_one_value_per_submit() {
        let (frame, device) = decoded_frame();
        let device = Mutex::new(device);
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    let mut queue = SharedDevice(&device);
                    for _ in 0..50 {
                        copy_from_owner(&frame, &mut queue).unwrap();
                    }
                });
            }
        });
        assert_eq!(device.lock().unwrap().accepted, 200);
        assert_eq!(frame.lock().unwrap().sem_value, 207);
    }
}

/// The image's real state after each accepted copy.
struct Device {
    layout: naive::Layout,
    last_signal: u64,
}

impl naive::RenderQueue for Device {
    fn submit(&mut self, copy: naive::CopySubmit) -> Result<(), String> {
        if copy.old_layout != self.layout || copy.wait_value != self.last_signal {
            return Err(format!("image is in {:?}", self.layout));
        }
        self.layout = copy.new_layout;
        self.last_signal = copy.signal_value;
        Ok(())
    }
}

/// f669_r2: the first naive copy is accepted, so setup looks right. The
/// second assumes the layout the first one already changed.
#[test]
fn f669_r2_the_naive_consumer_works_once() {
    let mut device = Device {
        layout: naive::Layout::DecodeDst,
        last_signal: 7,
    };
    let mut consumer = naive::NaiveConsumer { next_value: 7 };
    assert!(consumer.copy(&mut device).is_ok());
    assert!(consumer.copy(&mut device).is_err());
}
