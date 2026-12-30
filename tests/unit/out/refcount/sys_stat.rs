extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_stat_0() {
    let mut path: Ptr<i8> =
        decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"cpp2rust_stat_test.tmp").bind_lvalue());
    let mut fp: Ptr<CFile> = match CFile::open(
        &((path).clone()).to_c_u8_bytes(),
        &(decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"wb").bind_lvalue())).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    match (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"hello").bind_lvalue()))
        .with_c_bytes(|__bytes| ((fp).clone()).with_mut(|__f| __f.write(__bytes)) == __bytes.len())
    {
        true => 0,
        false => -1,
    };
    assert!(
        ({
            let __r = ((fp).clone()).with(|__f| __f.close());
            ((fp).clone()).delete();
            __r
        } == 0)
    );
    let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    assert!(
        ({
            let mut __tmp_0 = { (st.as_pointer()) };
            match ((path).clone()).with_c_bytes(nix::sys::stat::stat) {
                Ok(__s) => {
                    ((__tmp_0).clone()).with_mut(|__st| *__st = Stat::from_libc(&__s));
                    0
                }
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    -1
                }
            }
        } == 0)
    );
    assert!(({ (*st.borrow()).st_size } == (5 as ::libc::off_t)));
    assert!(({ (*st.borrow()).st_mtim.tv_sec } > (0 as ::libc::time_t)));
    match ((path).clone()).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
}
pub fn test_fstat_1() {
    let mut path: Ptr<i8> =
        decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"cpp2rust_fstat_test.tmp").bind_lvalue());
    let mut fp: Ptr<CFile> = match CFile::open(
        &((path).clone()).to_c_u8_bytes(),
        &(decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"wb").bind_lvalue())).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    match (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"hello world").bind_lvalue()))
        .with_c_bytes(|__bytes| ((fp).clone()).with_mut(|__f| __f.write(__bytes)) == __bytes.len())
    {
        true => 0,
        false => -1,
    };
    0;
    let mut fd: i32 = ((fp).clone()).with(|__f| __f.fd);
    let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    assert!(
        ({
            let mut __tmp_1 = { (st.as_pointer()) };
            match FdRegistry::with_fd((fd), |__fd| nix::sys::stat::fstat(__fd)) {
                Ok(__s) => {
                    ((__tmp_1).clone()).with_mut(|__st| *__st = Stat::from_libc(&__s));
                    0
                }
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    -1
                }
            }
        } == 0)
    );
    assert!(({ (*st.borrow()).st_size } == (11 as ::libc::off_t)));
    assert!(({ (*st.borrow()).st_mtim.tv_sec } > (0 as ::libc::time_t)));
    assert!(
        ({
            let __r = ((fp).clone()).with(|__f| __f.close());
            ((fp).clone()).delete();
            __r
        } == 0)
    );
    match ((path).clone()).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
}
pub fn test_st_mtime_access_2() {
    let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    let mut sp: Ptr<libcc2rs::Stat> = (st.as_pointer());
    (*st.borrow_mut()).st_mtim.tv_sec = (5 as ::libc::time_t);
    assert!(({ (*st.borrow()).st_mtim.tv_sec } == (5 as ::libc::time_t)));
    field!(field!(sp, st_mtim), tv_sec).write((6 as ::libc::time_t));
    assert!((sp.with(|__s| __s.st_mtim.tv_sec) == (6 as ::libc::time_t)));
    (*st.borrow_mut()).st_mtim.tv_sec += (2 as ::libc::time_t);
    assert!(({ (*st.borrow()).st_mtim.tv_sec } == (8 as ::libc::time_t)));
    {
        field!(field!(sp, st_mtim), tv_sec).with_mut(|__v| *__v = *__v - (1 as ::libc::time_t))
    };
    assert!((sp.with(|__s| __s.st_mtim.tv_sec) == (7 as ::libc::time_t)));
    (*st.borrow_mut()).st_mtim.tv_sec.postfix_inc();
    field!(field!(sp, st_mtim), tv_sec).with_mut(|__v| {
        __v.prefix_inc();
    });
    assert!(({ (*st.borrow()).st_mtim.tv_sec } == (9 as ::libc::time_t)));
    let mut mtime: Ptr<::libc::time_t> = (field_ptr!(field_ptr!(st.as_pointer(), st_mtim), tv_sec));
    mtime.write((10 as ::libc::time_t));
    assert!(({ (*st.borrow()).st_mtim.tv_sec } == (10 as ::libc::time_t)));
    let mut mtime_via_ptr: Ptr<::libc::time_t> = (field_ptr!(field_ptr!(sp, st_mtim), tv_sec));
    mtime_via_ptr.write((11 as ::libc::time_t));
    assert!(((mtime.read()) == (11 as ::libc::time_t)));
    let mut copy: ::libc::time_t = sp.with(|__s| __s.st_mtim.tv_sec);
    assert!((copy == (11 as ::libc::time_t)));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_stat_0() });
    ({ test_fstat_1() });
    ({ test_st_mtime_access_2() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
