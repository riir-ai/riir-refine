//! Entries slice 22 — Batch 616 (Plan 605 / Research 610): two suggest-only
//! `InputValidation` rules from google/vrooom @
//! `db9548db076f708a0cb09bc349f0b3b90cd22b89` (Apache-2.0). In both the
//! source has a guard whose ORDER defeats it. Fixtures:
//! `fixtures/b616_sec_fixtures.rs`. The `rust_perf` half is `entries_213`.

use crate::domains::sec::{SecFamily, SecRule};

pub(super) fn entries() -> Vec<SecRule> {
    vec![received_memfd_seal_before_size(), memoized_depth_cap()]
}

fn received_memfd_seal_before_size() -> SecRule {
    SecRule {
        rule_id: "received-memfd-seal-checked-before-size".to_string(),
        sec_concept: "a process maps a memfd received from a peer → require F_SEAL_SHRINK, and check it BEFORE reading the size. Two defects. UNSEALED: the peer shrinks the file after the map and the next access past the new end raises SIGBUS, which kills the process; bounds checks do not help because the length was right when it was read. WRONG ORDER: reading the size first leaves a gap in which the peer shrinks the file and then seals it, so the seal check passes and the stale larger size gets mapped. Once the seal is seen, the size can only stay or grow, so the later read is safe to map. Both defects and the fix were reproduced on Linux arm64, glibc and musl (`.plans/p605_linux_probes/seal.rs`): SIGBUS, SIGBUS, clean. SOURCE: the source checks the seal on received buffers (`crates/vrooom-icd/src/perfetto_ipc.rs:158`: 'Reject unsealed memfds that could be ftruncate-shrunk by a peer (SIGBUS on access).') but calls fstat first, so it has the second defect at the pin. ADDING THE SEAL YOURSELF is an alternative when the peer created the file with MFD_ALLOW_SEALING; read the seals back afterwards, since the add can fail. F_GET_SEALS fails with EINVAL on anything that is not a memfd (dma-buf, ashmem, a regular file): decide that case explicitly, and copy the data out if the peer can still write to it. The seal fixes the SIZE only. The peer can still change the BYTES, so copy each field once before validating it. Linux and Android only. COMPOSE, NEVER MERGE: `length-prefix-validate-before-alloc` owns lengths inside the message; rust_perf entries_06 owns the settle check for mapping ordinary files, which cannot be sealed. Suggest-only: the refusal path is the caller's choice. Batch 616 / Plan 605 / Research 610 (google/vrooom @ db9548db, Apache-2.0).".to_string(),
        buggy_code: r"// BUGGY: the peer can shrink and then seal between the two calls, so the
// check passes while `len` is already stale.
fn map_shared(fd: BorrowedFd<'_>) -> io::Result<Mapping> {
    let len = fstat(fd)?.st_size as usize;
    if !get_seals(fd)?.contains(SealFlags::SHRINK) {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    Mapping::shared(fd, len)
}
"
        .to_string(),
        fixed_code: r"// FIXED: after the seal is seen the file cannot shrink, so the size read
// next stays valid for the life of the mapping.
fn map_shared(fd: BorrowedFd<'_>) -> io::Result<Mapping> {
    if !get_seals(fd)?.contains(SealFlags::SHRINK) {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let len = fstat(fd)?.st_size as usize;
    Mapping::shared(fd, len)
}
"
        .to_string(),
        family: SecFamily::InputValidation,
    }
}

fn memoized_depth_cap() -> SecRule {
    SecRule {
        rule_id: "memoized-depth-cap-checks-depth-plus-height".to_string(),
        sec_concept: "a validator walks an untrusted graph depth-first, caps the depth, and skips nodes it has already finished → store each finished node's HEIGHT and check depth + height, because a plain visited flag lets the cap be bypassed. The walk starts from every node at depth 0. If a chain is visited from its leaf end, each step finds the next node already done and returns at depth 1, so a chain of any length passes. When the starting points come from a std HashMap the order is random per run, so the same input is accepted on some runs and rejected on others. WHY IT MATTERS: whatever trusted the cap runs next. A recursive walker without its own limit overflows the stack; one that returns 0 past the limit undercounts a size or budget. SOURCE: `crates/vrooom-spirv/src/ir.rs:1798` at the pin has this shape: `2 => return Ok(())` sits after a check on the current path's depth, the roots are `self.types.keys()`, and `type_byte_size_memo` returns 0 past depth 64. Found by reading and reproduced on an original model, not by running the crate. The cycle check is unaffected. With heights stored the verdict no longer depends on visiting order; the fixture checks forward, reverse and shuffled orders. The walk itself recurses at most cap + 1 levels. COMPOSE, NEVER MERGE: `nested-archive-unbounded-depth` and `unbounded-depth-walker-needs-stack-guard-typed-defer` (entries_03) own having a cap at all; this rule owns a cap that exists and does not hold. Suggest-only. Batch 616 / Plan 605 / Research 610 (google/vrooom @ db9548db, Apache-2.0).".to_string(),
        buggy_code: r"// BUGGY: a finished node returns Ok no matter how deep its subtree is.
fn check(graph: &Graph, node: Id, depth: u32, done: &mut HashSet<Id>) -> Result<(), TooDeep> {
    if depth > MAX_DEPTH {
        return Err(TooDeep(node));
    }
    if done.contains(&node) {
        return Ok(());
    }
    for &child in graph.children(node) {
        check(graph, child, depth + 1, done)?;
    }
    done.insert(node);
    Ok(())
}
"
        .to_string(),
        fixed_code: r"// FIXED: the finished subtree still counts toward the limit.
fn check(graph: &Graph, node: Id, depth: u32, heights: &mut HashMap<Id, u32>) -> Result<u32, TooDeep> {
    if depth > MAX_DEPTH {
        return Err(TooDeep(node));
    }
    if let Some(&height) = heights.get(&node) {
        return if depth + height > MAX_DEPTH { Err(TooDeep(node)) } else { Ok(height) };
    }
    let mut height = 0;
    for &child in graph.children(node) {
        height = height.max(1 + check(graph, child, depth + 1, heights)?);
    }
    heights.insert(node, height);
    Ok(height)
}
"
        .to_string(),
        family: SecFamily::InputValidation,
    }
}
