#![allow(unused)]
use std::ffi::c_int;
unsafe extern "C" {
    fn atexit(cb: extern "C" fn()) -> c_int;
    fn write(fd: c_int, p: *const u8, n: usize) -> isize;
}
extern "C" fn bye() {
    let m = b"  atexit handler ran\n";
    unsafe {
        write(1, m.as_ptr(), m.len());
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn plug_init() -> c_int {
    unsafe { atexit(bye) }
}
#[cfg(fini)]
extern "C" fn fini() {
    let m = b"  fini_array ran\n";
    unsafe {
        write(1, m.as_ptr(), m.len());
    }
}
#[cfg(fini)]
#[used]
#[unsafe(link_section = ".fini_array")]
static F: extern "C" fn() = fini;
