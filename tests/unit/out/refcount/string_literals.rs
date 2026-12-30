extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn foo_mut_0(mut str: Ptr<i8>) {}
pub fn foo_const_1(mut str: Ptr<i8>) {}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut immutable_strings: [Ptr<i8>; 3] = [
        decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"a").bind_lvalue_const()),
        decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"b").bind_lvalue_const()),
        decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"c").bind_lvalue_const()),
    ];
    let mut immutable_string: Ptr<i8> =
        decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"hello").bind_lvalue_const());
    let mutable_string_arr: Value<Box<[i8]>> =
        Rc::new(RefCell::new(i8::array_from_literal(b"papanasi\0")));
    let immutable_string_arr: Value<Box<[i8]>> =
        Rc::new(RefCell::new(i8::array_from_literal(b"papanasi\0")));
    let mut immutable_empty: Ptr<i8> =
        decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"").bind_lvalue_const());
    let mut mutable_empty_arr: [i8; 1] = [0i8; 1];
    let immutable_empty_arr: Value<Box<[i8]>> =
        Rc::new(RefCell::new(vec![0i8; 1].into_boxed_slice()));
    ({ foo_mut_0(decay_copy(mutable_string_arr.as_pointer().bind_lvalue())) });
    ({
        foo_const_1(decay_copy(
            Ptr::<Box<[i8]>>::from_string_literal(b"world").bind_lvalue_const(),
        ))
    });
    ({ foo_const_1((immutable_string).clone()) });
    ({
        foo_const_1(decay_copy(
            immutable_string_arr.as_pointer().bind_lvalue_const(),
        ))
    });
    ({
        foo_const_1(decay_copy(
            Ptr::<Box<[i8]>>::from_string_literal(b"").bind_lvalue_const(),
        ))
    });
    ({ foo_const_1((immutable_empty).clone()) });
    ({
        foo_const_1(decay_copy(
            immutable_empty_arr.as_pointer().bind_lvalue_const(),
        ))
    });
    let inited_through_init_list: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(
        b"papanasi cu smantana\0",
    )));
    ({
        foo_const_1(decay_copy(
            inited_through_init_list.as_pointer().bind_lvalue_const(),
        ))
    });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
