extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    let l: LvalueRef<Const<libcc2rs::StrongOrdering>> =
        <LvalueRef<Const<libcc2rs::StrongOrdering>>>::bind(
            (libcc2rs::strong_ordering_less()).as_pointer(),
        );
    let e: LvalueRef<Const<libcc2rs::StrongOrdering>> =
        <LvalueRef<Const<libcc2rs::StrongOrdering>>>::bind(
            (libcc2rs::strong_ordering_equal()).as_pointer(),
        );
    let g: LvalueRef<Const<libcc2rs::StrongOrdering>> =
        <LvalueRef<Const<libcc2rs::StrongOrdering>>>::bind(
            (libcc2rs::strong_ordering_greater()).as_pointer(),
        );
    assert!(
        ({ (l.as_pointer()).clone() } == { ((libcc2rs::strong_ordering_less()).as_pointer()) })
    );
    assert!(
        ({ (e.as_pointer()).clone() } == { ((libcc2rs::strong_ordering_equal()).as_pointer()) })
    );
    assert!(
        ({ (g.as_pointer()).clone() } == { ((libcc2rs::strong_ordering_greater()).as_pointer()) })
    );
    assert!((libcc2rs::is_lt(({ (*l.upgrade().deref()) }))));
    assert!((libcc2rs::is_eq(({ (*e.upgrade().deref()) }))));
    assert!((libcc2rs::is_gt(({ (*g.upgrade().deref()) }))));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
