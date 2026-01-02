#![crate_type = "lib"]
#![no_std]

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

extern "C" {
    fn printf(fmt: *const u8, ...) -> i32;
}

#[no_mangle]
pub extern "C" fn print_int(x: i64) {
    unsafe {
        let fmt = b"%lld\n\0";
        printf(fmt.as_ptr(), x);
    }
}
