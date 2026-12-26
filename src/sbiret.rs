use core::arch::asm;

#[repr(C)]
pub struct Sbiret {
    pub error: i32,
    pub value: i32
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