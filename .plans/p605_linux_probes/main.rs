use std::ffi::{CString, c_char, c_int, c_void};
unsafe extern "C" {
    fn dlopen(p: *const c_char, f: c_int) -> *mut c_void;
    fn dlsym(h: *mut c_void, s: *const c_char) -> *mut c_void;
    fn dlclose(h: *mut c_void) -> c_int;
}
fn main() {
    unsafe {
        let p = CString::new(std::env::args().nth(1).unwrap()).unwrap();
        let h = dlopen(p.as_ptr(), 2);
        assert!(!h.is_null());
        let init: extern "C" fn() -> c_int = std::mem::transmute(dlsym(h, c"plug_init".as_ptr()));
        println!("  init={}", init());
        println!("  dlclose={}", dlclose(h));
        let maps = std::fs::read_to_string("/proc/self/maps").unwrap();
        println!("  still mapped={}", maps.contains("libplug"));
        println!("  exiting");
    }
}
