#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

#[no_mangle]
fn main() -> i32 {
    println!("--- New Application: Illegal Memory Access Test ---");
    let raw_ptr = 0x80200000 as *mut u32; 
    unsafe {
        *raw_ptr = 0x1234; 
    }
    println!("Test Failed: This line should not be printed.");
    0
}