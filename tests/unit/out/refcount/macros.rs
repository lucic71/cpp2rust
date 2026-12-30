extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn base_name_0(mut path: Ptr<i8>) -> Ptr<i8> {
    let mut slash: Ptr<i8> = {
        let __t = (('/' as i8) as i32) as i8;
        match ((path).clone())
            .to_c_string_iterator()
            .enumerate()
            .filter(|__e| __e.1 == __t)
            .last()
        {
            Some((__i, _)) => ((path).clone()).offset(__i),
            None => {
                if __t == 0 {
                    ((path).clone()).offset(((path).clone()).to_c_string_iterator().count())
                } else {
                    Ptr::null()
                }
            }
        }
    };
    return if !(slash).is_null() {
        slash.offset((1) as isize)
    } else {
        path
    };
}
pub fn log_1(mut file: Ptr<i8>, mut line: i32, mut func: Ptr<i8>) {
    printf!(b"%s %d %s\n", (file).clone(), line, (func).clone());
}
pub fn line_2() -> i32 {
    return (line!() as u32 as i32);
}
pub fn function_3() -> Ptr<i8> {
    return decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"function").bind_lvalue_const());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(
        b"%s %d %s\n",
        decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"macros.cpp").bind_lvalue_const()),
        19,
        decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"main").bind_lvalue_const())
    );
    ({
        log_1(
            decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"macros.cpp").bind_lvalue_const()),
            20,
            decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"main").bind_lvalue_const()),
        )
    });
    assert!((line!() as u32 > 0_u32));
    assert!(
        (((elem!(
            ({
                base_name_0(decay_copy(
                    Ptr::<Box<[i8]>>::from_string_literal(file!().as_bytes()).bind_lvalue_const(),
                ))
            }),
            0
        )
        .read()) as i32)
            != (('\0' as i8) as i32))
    );
    assert!((({ line_2() }) > 0));
    printf!(b"%s\n", ({ function_3() }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
