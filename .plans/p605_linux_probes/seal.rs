use std::ffi::{c_char, c_int, c_uint, c_void};
unsafe extern "C" {
    fn memfd_create(n: *const c_char, f: c_uint) -> c_int;
    fn ftruncate(fd: c_int, n: i64) -> c_int;
    fn fcntl(fd: c_int, cmd: c_int, ...) -> c_int;
    fn lseek(fd: c_int, o: i64, w: c_int) -> i64;
    fn mmap(a: *mut c_void, n: usize, p: c_int, f: c_int, fd: c_int, o: i64) -> *mut c_void;
    fn fork() -> c_int;
    fn waitpid(p: c_int, s: *mut c_int, o: c_int) -> c_int;
}
const ADD: c_int = 1033;
const GET: c_int = 1034;
const SHRINK: c_int = 2;
unsafe fn touch(p: *const u8, off: usize) -> i32 {
    unsafe {
        let pid = fork();
        if pid == 0 {
            std::ptr::read_volatile(p.add(off));
            std::process::exit(0);
        }
        let mut s = 0;
        waitpid(pid, &mut s, 0);
        s & 0x7f
    }
}
fn main() {
    unsafe {
        let mk = || {
            let fd = memfd_create(c"t".as_ptr(), 3);
            assert_eq!(ftruncate(fd, 16384), 0);
            fd
        };
        let map = |fd, n| mmap(std::ptr::null_mut(), n, 1, 1, fd, 0) as *const u8;
        let fd = mk();
        let p = map(fd, 16384);
        assert_eq!(ftruncate(fd, 4096), 0);
        println!(
            "unsealed, peer shrinks after map: signal {}",
            touch(p, 8192)
        );
        let fd = mk();
        fcntl(fd, ADD, SHRINK);
        let p = map(fd, 16384);
        println!(
            "sealed: ftruncate={} signal {}",
            ftruncate(fd, 4096),
            touch(p, 8192)
        );
        // size read, then peer shrinks AND seals, then the seal check passes
        let fd = mk();
        let size = lseek(fd, 0, 2);
        ftruncate(fd, 4096);
        fcntl(fd, ADD, SHRINK);
        let ok = fcntl(fd, GET) & SHRINK != 0;
        let p = map(fd, size as usize);
        println!(
            "size-then-seal-check: check passes={ok} signal {}",
            touch(p, 8192)
        );
        let ok = fcntl(fd, GET) & SHRINK != 0;
        let size = lseek(fd, 0, 2);
        println!(
            "seal-check-then-size: check passes={ok} size={size} signal {}",
            touch(map(fd, size as usize), size as usize - 1)
        );
    }
}
