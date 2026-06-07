use core::arch::global_asm;

global_asm!(include_str!("trap.S"));

pub fn init() {
    extern "C" { fn __alltraps(); }
    unsafe {
        stvec::write(__alltraps as *const () as usize, TrapMode::Direct);
    }
}

mod context;

use riscv::register::{
    mtvec::TrapMode,
    stvec,
    scause::{
        self,
        Trap,
        Exception,
        Interrupt, // 引入中断枚举
    },
    stval,
    sie, // 引入内核中断使能寄存器
};

use crate::syscall::syscall;
// 引入任务模块的退出和挂起函数
use crate::task::{
    exit_current_and_run_next,
    suspend_current_and_run_next,
};
// 引入计时器模块设置下一个触发点的函数
use crate::timer::set_next_trigger;

/// 开启 S 特权级的时钟中断
pub fn enable_timer_interrupt() {
    unsafe { 
        sie::set_stimer(); 
    }
}

#[no_mangle]
pub fn trap_handler(cx: &mut TrapContext) -> &mut TrapContext {
    let scause = scause::read();
    let stval = stval::read();
    
    match scause.cause() {
        // 1. 系统调用
        Trap::Exception(Exception::UserEnvCall) => {
            cx.sepc += 4;
            cx.x[10] = syscall(cx.x[17], [cx.x[10], cx.x[11], cx.x[12]]) as usize;
        }
        
        // 2. 访存错误异常
        Trap::Exception(Exception::StoreFault) |
        Trap::Exception(Exception::StorePageFault) => {
            println!("[kernel] PageFault in application, bad addr = {:#x}, bad instruction = {:#x}, core dumped.", stval, cx.sepc);
            exit_current_and_run_next(); // 退出当前应用，切换到下一个
        }
        
        // 3. 非法指令异常
        Trap::Exception(Exception::IllegalInstruction) => {
            println!("[kernel] IllegalInstruction in application, core dumped.");
            exit_current_and_run_next(); // 退出当前应用，切换到下一个
        }
        
        // 4. 时钟中断（抢占式调度的核心触发点）
        Trap::Interrupt(Interrupt::SupervisorTimer) => {
            set_next_trigger();             // 设置下一次时钟中断的时间点
            suspend_current_and_run_next(); // 挂起当前应用，切换到下一个
        }
        
        // 5. 未支持的 Trap 类型
        _ => {
            panic!("Unsupported trap {:?}, stval = {:#x}!", scause.cause(), stval);
        }
    }
    cx
}

pub use context::TrapContext;