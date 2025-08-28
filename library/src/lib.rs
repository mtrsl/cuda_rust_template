use core::ffi::c_ulong;

use kernels::launch_add;

pub fn add_vectors(a: &[f32], b: &[f32]) -> Vec<f32> {
    assert_eq!(a.len(), b.len());

    let n = a.len();
    let mut c = vec![0f32; n];

    unsafe {
        launch_add(a.as_ptr(), b.as_ptr(), c.as_mut_ptr(), n as c_ulong);
    }
    c
}
