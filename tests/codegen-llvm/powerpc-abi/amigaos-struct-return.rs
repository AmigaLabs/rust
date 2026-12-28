// Checks how `extern "C"` functions return aggregates on 32-bit PowerPC.
//
// AmigaOS follows the System V ABI as GCC implements it with
// `-msvr4-struct-return`: an aggregate of up to 8 bytes is returned in r3
// (and r4) as an integer of the aggregate's size. Linux returns every
// aggregate in memory. Arguments are passed by reference on both.

//@ revisions: AMIGAOS LINUX
//@ add-minicore
//@ compile-flags: -Cno-prepopulate-passes -Copt-level=3
//@ [AMIGAOS] compile-flags: --target powerpc-unknown-amigaos
//@ [LINUX] compile-flags: --target powerpc-unknown-linux-gnu
//@ needs-llvm-components: powerpc

#![crate_type = "lib"]
#![no_std]
#![no_core]
#![feature(no_core, lang_items)]

extern crate minicore;
use minicore::*;

#[repr(C)]
pub struct One {
    a: u8,
}

#[repr(C)]
pub struct Three {
    a: u8,
    b: u8,
    c: u8,
}

#[repr(C)]
pub struct Four {
    a: u32,
}

#[repr(C)]
pub struct Five {
    a: [u8; 5],
}

#[repr(C)]
pub struct Six {
    a: u16,
    b: u16,
    c: u16,
}

#[repr(C)]
pub struct Eight {
    a: u32,
    b: u32,
}

#[repr(C)]
pub struct Double {
    d: f64,
}

#[repr(C)]
pub struct Floats {
    a: f32,
    b: f32,
}

#[repr(C)]
pub struct Nine {
    a: [u8; 9],
}

#[repr(C)]
pub struct Twelve {
    a: u32,
    b: u32,
    c: u32,
}

// AMIGAOS: i8 @one()
// LINUX: void @one(ptr {{.*}}sret
#[no_mangle]
pub extern "C" fn one() -> One {
    One { a: 1 }
}

// AMIGAOS: i24 @three()
// LINUX: void @three(ptr {{.*}}sret
#[no_mangle]
pub extern "C" fn three() -> Three {
    Three { a: 1, b: 2, c: 3 }
}

// AMIGAOS: i32 @four()
// LINUX: void @four(ptr {{.*}}sret
#[no_mangle]
pub extern "C" fn four() -> Four {
    Four { a: 1 }
}

// AMIGAOS: i40 @five()
// LINUX: void @five(ptr {{.*}}sret
#[no_mangle]
pub extern "C" fn five() -> Five {
    Five { a: [1, 2, 3, 4, 5] }
}

// AMIGAOS: i48 @six()
// LINUX: void @six(ptr {{.*}}sret
#[no_mangle]
pub extern "C" fn six() -> Six {
    Six { a: 1, b: 2, c: 3 }
}

// AMIGAOS: i64 @eight()
// LINUX: void @eight(ptr {{.*}}sret
#[no_mangle]
pub extern "C" fn eight() -> Eight {
    Eight { a: 1, b: 2 }
}

// Floating-point members do not change the rule.
// AMIGAOS: i64 @double()
// LINUX: void @double(ptr {{.*}}sret
#[no_mangle]
pub extern "C" fn double() -> Double {
    Double { d: 1.0 }
}

// AMIGAOS: i64 @floats()
// LINUX: void @floats(ptr {{.*}}sret
#[no_mangle]
pub extern "C" fn floats() -> Floats {
    Floats { a: 1.0, b: 2.0 }
}

// Larger aggregates are returned in memory everywhere.
// CHECK: void @nine(ptr {{.*}}sret
#[no_mangle]
pub extern "C" fn nine() -> Nine {
    Nine { a: [0; 9] }
}

// CHECK: void @twelve(ptr {{.*}}sret
#[no_mangle]
pub extern "C" fn twelve() -> Twelve {
    Twelve { a: 1, b: 2, c: 3 }
}

// The call side uses the same rule.
extern "C" {
    fn extern_eight() -> Eight;
    fn extern_three() -> Three;
}

// AMIGAOS: call i64 @extern_eight()
// LINUX: call void @extern_eight(ptr {{.*}}sret
#[no_mangle]
pub unsafe extern "C" fn call_eight() -> u32 {
    extern_eight().a
}

// AMIGAOS: call i24 @extern_three()
// LINUX: call void @extern_three(ptr {{.*}}sret
#[no_mangle]
pub unsafe extern "C" fn call_three() -> u8 {
    extern_three().a
}

// Arguments are passed by reference on both.
// CHECK: i32 @take_eight(ptr {{.*}}%s)
#[no_mangle]
pub extern "C" fn take_eight(s: Eight) -> u32 {
    s.a
}

// The Rust ABI is not affected.
// CHECK: { i32, i32 } @rust_eight()
#[no_mangle]
pub extern "Rust" fn rust_eight() -> Eight {
    Eight { a: 1, b: 2 }
}
