extern "C" {
    fn printf(format: *const u8, ...) -> i32;
    fn malloc(size: usize) -> *mut u8;
    static errno: i32;
    static mut global_counter: i32;
}

unsafe extern "system" {
    fn GetLastError() -> u32;
    type Opaque;
}

extern "C" fn callback(x: i32) -> i32 {
    x + 1
}
