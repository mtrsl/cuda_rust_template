use core::ffi::{c_float, c_ulong};

unsafe extern "C" {
    pub fn launch_add(a: *const c_float, b: *const c_float, c: *mut c_float, n: c_ulong);
}
