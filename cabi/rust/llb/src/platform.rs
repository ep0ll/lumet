//! Handwritten ABI declaration for constructing OCI platform handles.

use super::c_char;

unsafe extern "C" {
    pub fn llb_NewPlatform(
        os: *mut c_char,
        architecture: *mut c_char,
        variant: *mut c_char,
        os_version: *mut c_char,
        os_features: u64,
    ) -> u64;
}

pub fn new_platform(
    os: *mut c_char,
    architecture: *mut c_char,
    variant: *mut c_char,
    os_version: *mut c_char,
    os_features: u64,
) -> u64 {
    unsafe {
        llb_NewPlatform(os, architecture, variant, os_version, os_features)
    }
}
