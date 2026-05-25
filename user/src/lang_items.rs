use core::panic::PanicInfo;

#[panic_handler]
fn panic_handler(panic_info: &PanicInfo) -> ! {
    // 新版本的 API：message() 直接返回 PanicMessage
    let msg = panic_info.message();
    
    if let Some(location) = panic_info.location() {
        crate::println!(
            "Panicked at {}:{}, {}",
            location.file(),
            location.line(),
            msg
        );
    } else {
        crate::println!("Panicked: {}", msg);
    }
    loop {}
}