#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type Overload = u32;
pub const Overload_kLvalueOverload: Overload = 1;
pub const Overload_kRvalueOverload: Overload = 2;
pub const Overload_kIntLvalueOverload: Overload = 3;
pub const Overload_kIntRvalueOverload: Overload = 4;
#[repr(C)]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct Tracked {
    pub v: i32,
    pub copies: i32,
    pub moves: i32,
}
impl Tracked {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        (&raw mut (*this).copies).write(0);
        (&raw mut (*this).moves).write(0);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Tracked>>) {
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((((*o).copies) + (1)));
        (&raw mut (*this).moves).write((*o).moves);
    }
    pub unsafe fn constructor_3(this: *mut Self, mut o: RvalueRef<Tracked>) {
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((*o).copies);
        (&raw mut (*this).moves).write((((*o).moves) + (1)));
        (*o).v = 0;
    }
}
pub unsafe fn chosen_overload_0(_a0: LvalueRef<Const<Tracked>>) -> Overload {
    return Overload_kLvalueOverload;
}
pub unsafe fn chosen_overload_1(mut _a0: RvalueRef<Tracked>) -> Overload {
    return Overload_kRvalueOverload;
}
pub unsafe fn chosen_overload_2(_a0: LvalueRef<Const<i32>>) -> Overload {
    return Overload_kIntLvalueOverload;
}
pub unsafe fn chosen_overload_3(mut _a0: RvalueRef<i32>) -> Overload {
    return Overload_kIntRvalueOverload;
}
pub unsafe fn copy_or_move_into_param_4(__return: *mut Tracked, mut t: ParameterObject<Tracked>) {
    Tracked::constructor_3(__return, (t).bind_rvalue());
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, Tracked::constructor_1(5));
    assert!(
        ((chosen_overload_0(((&mut a).bind_lvalue()).bind_lvalue_const(),) as i32)
            == (Overload_kLvalueOverload as i32))
    );
    assert!(((a.v) == (5)));
    assert!(
        ((chosen_overload_1(((&mut a).bind_lvalue()).bind_rvalue(),) as i32)
            == (Overload_kRvalueOverload as i32))
    );
    assert!(((a.v) == (5)));
    object!(b, Tracked::constructor_1(6));
    object!(moved, (Tracked), |moved| {
        temporary!(__tmp_0: Tracked = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_0,
                Tracked::constructor_3(&raw mut __tmp_0, ((&mut b).bind_lvalue()).bind_rvalue())
            );
            copy_or_move_into_param_4(moved, ParameterObject::bind(&mut __tmp_0))
        })
    });
    assert!(((moved.v) == (6)));
    assert!(((moved.copies) == (0)));
    assert!(((moved.moves) == (2)));
    assert!(((b.v) == (0)));
    object!(c, Tracked::constructor_1(7));
    object!(copied, (Tracked), |copied| {
        temporary!(__tmp_1: Tracked = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_1,
                Tracked::constructor_2(
                    &raw mut __tmp_1,
                    ((&mut c).bind_lvalue()).bind_lvalue_const()
                )
            );
            copy_or_move_into_param_4(copied, ParameterObject::bind(&mut __tmp_1))
        })
    });
    assert!(((copied.v) == (7)));
    assert!(((copied.copies) == (1)));
    assert!(((copied.moves) == (1)));
    assert!(((c.v) == (7)));
    let mut i: i32 = 8;
    assert!(
        ((chosen_overload_2(((&mut i).bind_lvalue()).bind_lvalue_const(),) as i32)
            == (Overload_kIntLvalueOverload as i32))
    );
    assert!(
        ((chosen_overload_3(((&mut i).bind_lvalue()).bind_rvalue(),) as i32)
            == (Overload_kIntRvalueOverload as i32))
    );
    assert!(
        ((chosen_overload_3(((&mut i).bind_lvalue()).bind_rvalue(),) as i32)
            == (Overload_kIntRvalueOverload as i32))
    );
    assert!(((i) == (8)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
