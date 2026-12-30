extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut n: u32 = 17_u32;
    let d: Value<u32> = Rc::new(RefCell::new((n)));
    assert!(((d.as_pointer()).bind_lvalue_const().read() == 17_u32));
    let mut name: Ptr<i8> =
        decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"dir/file.txt").bind_lvalue_const());
    object!(p, (Vec<i8>), |p| {
        let mut __v = Vec::new();
        ((name).clone()).with_c_str(|__s| __v.extend_from_slice(__s));
        __v.push(0);
        (p.clone()).write(__v)
    });
    object!(s, (Vec<i8>), |s| Constructor::construct(
        (s.clone()),
        ((p.as_pointer()).bind_lvalue_const(),)
    ));
    assert!(
        ((s.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1)
            == 12_usize)
    );
    assert!(
        ((s.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"dir/file.txt").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
