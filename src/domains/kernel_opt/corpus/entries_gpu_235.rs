//! Entries slice, Batch 650 (Plan 669 / Research 664): the lumen
//! transcription's kernel rule. Source: lumiscia/lumen @
//! `98f33e4c0323ce301d7d5c5d1fa80f3db7ab062f` (Apache-2.0).
//! `NotBenchable`-by-domain, no GOAT cell owed. The code below is an
//! original model, compiled and run in
//! `corpus/fixtures/b669_kernel_fixtures.rs`.

use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub(super) fn entries() -> Vec<KernelRule> {
    vec![KernelRule {
        rule_id: "borrowed-foreign-image-sync-writeback".to_string(),
        gpu_concept: "MECHANISM (copying out of an image another library owns; category D, dispatch and submission correctness): a decoder library hands over a GPU image together with its own record of that image's state, here FFmpeg's AVVkFrame with a layout, an access mask, a queue family and a timeline semaphore value. The next user of the frame, the owner included, starts from that record. So the consumer reads the record, submits against it and writes back what it did. THE STEPS, crates/ffmpeg/src/gpu/vulkan.rs:281-425 (copy_to_buffer and copy_locked): (1) take the owner's frame lock and hold it over everything below; (2) read the image, the semaphore, its value and the layout from the record. access[0] is never read, because the barrier's source scope is the widest one, ALL_COMMANDS with MEMORY_WRITE; (3) submit with a wait on the owner's semaphore at the recorded value and a signal of the SAME semaphore at value + 1, with the barrier's old layout taken from the record; (4) only after the submit is accepted, write back layout TRANSFER_SRC_OPTIMAL, access TRANSFER_READ, queue family IGNORED and value + 1. A refused submit returns before step 4, so the record still describes the real image. WHAT GOES WRONG OTHERWISE: with no write-back the next user transitions from a layout the image has left and signals a value the semaphore has already reached. With the record read outside the lock, two consumers read the same value and both try to signal value + 1. The first copy works in both cases, so a one-frame test passes. REGIME: zero-copy reads of decoder or encoder surfaces through Vulkan, and any API where the owner publishes sync state for its borrowers. ANTI-REGIME: images this program owns, where its own state tracker is the record, and APIs whose runtime tracks layouts itself. KINSHIP, compose never merge: `cross-queue-output-retention-until-completion` (gpu_63) and the sec rule `submission-outcome-unknown-retains-operands-until-confirmed` own how long the operands must LIVE. The source covers that too, by handing the frame to the queue until the copy has run. THIS owns whose record of the image's STATE is used and who updates it. Dedup at 46d4d567 over kernel_opt and sec (foreign image, borrowed image, AVVkFrame, sem_value, timeline semaphore, layout writeback): no owner, the semaphore hits are counting locks inside a kernel. NotBenchable-by-domain: the gain is correct pixels and no validation error, not time. Decision content, never a PR lead, and no GOAT cell is owed. Fixture: the embedded tests and `corpus/fixtures/b669_kernel_fixtures.rs` (a second consumer, a missing write-back, a refused submit, words read outside the lock, four threads). Source: lumiscia/lumen @ 98f33e4c0323ce301d7d5c5d1fa80f3db7ab062f (Apache-2.0, quotes checked at the pin 2027-01-01). Batch 650 / Plan 669 / Research 664.".to_string(),
        ref_shape: r"// ref_shape: the consumer copies out of an image another library owns and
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
".to_string(),
        opt_pattern: r#"// opt_pattern: inside the owner's frame lock, read the owner's words, wait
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
"#.to_string(),
    }]
}
