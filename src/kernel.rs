#![no_main]
#![no_std]

use line1000_rust::sbiret::Sbiret;
use core::arch::asm;
use core::arch::naked_asm;
use core::panic::PanicInfo;
use core::ptr;

#[used]
#[unsafe(link_section = ".rodata.probe")]
static PROBE: [u8; 4] = *b"test";

unsafe extern "C" {
    static mut __bss: u8;
    static mut __bss_end: u8;
    static __stack_top: u32;
}

pub fn sbi_call(
    mut arg0: i32,
    mut arg1: i32,
    arg2: i32,
    arg3: i32,
    arg4: i32,
    arg5: i32,
    fid: i32,
    eid: i32,
) -> Sbiret {
    let error: i32;
    let value: i32;
    unsafe {
        asm! {
            "ecall",
        inout("a0") arg0 => error,
        inout("a1") arg1 => value,
        in("a2") arg2,
        in("a3") arg3,
        in("a4") arg4,
        in("a5") arg5,
        in("a6") fid,
        in("a7") eid,
        }
    }
    return Sbiret { error, value };
}

pub fn putchar(ch: u8)  {
    sbi_call(ch as i32, 0, 0, 0, 0, 0, 0, 1 /* Console Putchar */);
}

pub fn memset(mem: *mut u8, val: u8, size: usize) {
    for i in 0..size {
        unsafe {
            *mem.add(i) = val;
        }
    }
}

#[unsafe(no_mangle)]
fn kernel_main() {
    let bss_start = &raw mut __bss;
    let bss_end = &raw mut __bss_end;
    // SAFETY:
    // the linker defines a writable BSS region
    unsafe {
        memset(bss_start, 0, bss_end as usize - bss_start as usize);
    }
    for character in "\n\nHello WORD!\n".bytes() {
        putchar(character);
    }
    loop {}
}

#[unsafe(link_section = ".text.boot")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn boot() {
    asm!(
        "mv sp, {stack_top}" ,
        "j {kernel_main}" ,
        stack_top =  in(reg) &__stack_top ,
        kernel_main = sym kernel_main,
    );
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    loop {
        unsafe {
            asm!("wfi");
        }
    }
}
