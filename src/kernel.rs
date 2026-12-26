#![no_main]
#![no_std]

use line1000_rust::sbiret::{Sbiret, sbi_call};
use line1000_rust::panic::panic;
use core::arch::asm;
use core::arch::naked_asm;

use core::ptr;

#[used]
#[unsafe(link_section = ".rodata.probe")]
static PROBE: [u8; 4] = *b"test";

unsafe extern "C" {
    static mut __bss: u8;
    static mut __bss_end: u8;
    static __stack_top: u32;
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

