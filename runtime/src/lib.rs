use std::ffi::CStr;
use std::os::raw::{c_char, c_int, c_long, c_void};
use std::io::{self, Write};
use core::arch::global_asm;

// Alias print -> printf
#[cfg(target_arch = "aarch64")]
global_asm!(
    ".global _print",
    "_print:",
    "b _printf"
);

#[cfg(target_arch = "x86_64")]
global_asm!(
    ".global _print",
    "_print:",
    "jmp _printf"
);

// Alias input -> scanf
#[cfg(target_arch = "aarch64")]
global_asm!(
    ".global _input",
    "_input:",
    "b _scanf"
);

#[cfg(target_arch = "x86_64")]
global_asm!(
    ".global _input",
    "_input:",
    "jmp _scanf"
);

#[unsafe(no_mangle)]
pub extern "C" fn println(s: *const c_char) {
    if s.is_null() {
        println!();
        return;
    }
    unsafe {
        let c_str = CStr::from_ptr(s);
        println!("{}", c_str.to_string_lossy());
    }
}




#[unsafe(no_mangle)]
pub extern "C" fn kir_malloc(size: c_long) -> *mut c_void {
    unsafe {
        libc::malloc(size as usize)
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn kir_free(ptr: *mut c_void) {
    unsafe {
        libc::free(ptr)
    }
}

