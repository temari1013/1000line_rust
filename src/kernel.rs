#![no_main]
#![no_std]

use core::arch::asm;
use core::arch::naked_asm;
use core::panic::PanicInfo;
use core::ptr;

#[used]
#[unsafe(link_section = ".rodata.probe")]
static PROBE: [u8; 4] = *b"test";

unsafe extern "C" {
    static  mut  __bss: u8;
    static  mut  __bss_end: u8;
    static __stack_top: u32;
}

#![no_builtins]
pub fn memset(mem: *mut u8 , val: u8, size: usize){
    for i in  0.. size {
        unsafe {
            *mem.add(i) = val;
        }
    }
}

#[unsafe(no_mangle)]
fn kernel_main() {
    let bss_start = &raw mut __bss;
    let bss_end = &raw mut __bss_end ; 
    // SAFETY: 
    // the linker defines a writable BSS region
    unsafe {
          memset(bss_start, 0, bss_end as usize - bss_start as usize);
    }
    core::hint::black_box(b"test");
    loop{}
}


#[unsafe(link_section = ".text.boot")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn boot(){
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


/*
typedef unsigned char uint8_t;
typedef unsigned int uint32_t;
typedef uint32_t size_t;

extern char __bss[], __bss_end[], __stack_top[];

void *memset(void *buf, char c, size_t n) {
    uint8_t *p = (uint8_t *) buf;
    while (n--)
        *p++ = c;
    return buf;
}

void kernel_main(void) {
    memset(__bss, 0, (size_t) __bss_end - (size_t) __bss);

    for (;;);
}

__attribute__((section(".text.boot")))
__attribute__((naked))
void boot(void) {
    __asm__ __volatile__(
        "mv sp, %[stack_top]\n"
        "j kernel_main\n"
        :
        : [stack_top] "r" (__stack_top)
    );
}
*/