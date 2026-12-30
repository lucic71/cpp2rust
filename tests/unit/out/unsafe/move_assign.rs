#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct MoveOnly {
    pub v: i32,
}
impl MoveOnly {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_3(this: *mut Self, mut o: RvalueRef<MoveOnly>) {
        (&raw mut (*this).v).write((*o).v);
        (*o).v = 0;
    }
}
impl MoveAssignable for MoveOnly {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        mut o: RvalueRef<MoveOnly>,
    ) -> LvalueRef<MoveOnly> {
        let this = (this.as_ptr() as *mut MoveOnly);
        if ((this) == (o.as_ptr() as *mut MoveOnly)) {
            return <LvalueRef<MoveOnly>>::bind(&mut (*this));
        }
        (*this).v = (*o).v;
        (*o).v = 0;
        return <LvalueRef<MoveOnly>>::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct ConstMoveAssign {
    pub mark: i32,
}
impl ConstMoveAssign {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn operator_assign_2(
        this: LvalueRef<Self>,
        mut o: RvalueRef<ConstMoveAssign>,
    ) -> LvalueRef<ConstMoveAssign> {
        let this = (this.as_ptr() as *mut ConstMoveAssign);
        (*this).mark = (((*o).mark) + (1));
        return <LvalueRef<ConstMoveAssign>>::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_3(
        this: LvalueRef<Self>,
        o: RvalueRef<Const<ConstMoveAssign>>,
    ) -> LvalueRef<ConstMoveAssign> {
        let this = (this.as_ptr() as *mut ConstMoveAssign);
        (*this).mark = (((*o).mark) + (10));
        return <LvalueRef<ConstMoveAssign>>::bind(&mut (*this));
    }
}
impl Default for ConstMoveAssign {
    fn default() -> Self {
        unsafe { ConstMoveAssign { mark: 0 } }
    }
}
pub unsafe fn make_0(__return: *mut MoveOnly, mut v: i32) {
    object!(m, MoveOnly::constructor_1(v));
    MoveOnly::constructor_3(__return, ((&mut m).bind_lvalue()).bind_rvalue());
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, MoveOnly::constructor_1(1));
    object!(b, MoveOnly::constructor_1(2));
    object!(c, MoveOnly::constructor_1(3));
    <MoveOnly as MoveAssignable>::move_assign(
        LvalueRef::bind(&raw mut a),
        ((&mut b).bind_lvalue()).bind_rvalue(),
    );
    assert!(((a.v) == (2)));
    assert!(((b.v) == (0)));
    {
        temporary!(__tmp_0: MoveOnly = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_0, MoveOnly::constructor_1(&raw mut __tmp_0, 3));
            <MoveOnly as MoveAssignable>::move_assign(
                LvalueRef::bind(&raw mut b),
                RvalueRef::bind(&mut __tmp_0),
            )
        })
    };
    <MoveOnly as MoveAssignable>::move_assign(
        LvalueRef::bind(&raw mut c),
        (((<MoveOnly as MoveAssignable>::move_assign(
            LvalueRef::bind(&raw mut a),
            ((&mut b).bind_lvalue()).bind_rvalue(),
        ))
        .as_ptr() as *mut MoveOnly)
            .bind_lvalue())
        .bind_rvalue(),
    );
    assert!(((((b.v) == (0)) && ((a.v) == (0))) && ((c.v) == (3))));
    {
        temporary!(__tmp_1: MoveOnly = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_1, MoveOnly::constructor_1(&raw mut __tmp_1, 5));
            <MoveOnly as MoveAssignable>::move_assign(
                LvalueRef::bind(&raw mut a),
                RvalueRef::bind(&mut __tmp_1),
            )
        })
    };
    assert!(((a.v) == (5)));
    {
        temporary!(__tmp_2: MoveOnly = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_2, make_0(&raw mut __tmp_2, 6,));
            <MoveOnly as MoveAssignable>::move_assign(
                LvalueRef::bind(&raw mut a),
                RvalueRef::bind(&mut __tmp_2),
            )
        })
    };
    assert!(((a.v) == (6)));
    ({
        let mut _o: RvalueRef<MoveOnly> = ((&mut a).bind_lvalue()).bind_rvalue();
        <MoveOnly as MoveAssignable>::move_assign(LvalueRef::bind(&raw mut a), _o)
    });
    assert!(((a.v) == (6)));
    object!(vec_, (CxxVector<MoveOnly>), |vec_| Constructor::construct(
        (vec_),
        ()
    ));
    {
        temporary!(__tmp_3: MoveOnly = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut vec_).bind_lvalue(),
            (temporary!(__tmp_3, MoveOnly::constructor_1(&raw mut __tmp_3, 7))).bind_rvalue(),
        )
    };
    object!(d, MoveOnly::constructor_1(8));
    <MoveOnly as MoveAssignable>::move_assign(
        LvalueRef::bind(
            &raw mut (*((CxxVector::element((&mut vec_).bind_lvalue(), (0_usize))).as_ptr()
                as *mut MoveOnly)),
        ),
        ((&mut d).bind_lvalue()).bind_rvalue(),
    );
    assert!(
        (((*((CxxVector::element((&mut vec_).bind_lvalue(), (0_usize))).as_ptr()
            as *mut MoveOnly))
            .v)
            == (8))
    );
    assert!(((d.v) == (0)));
    let mut m: ConstMoveAssign = <ConstMoveAssign>::default();
    let mut m1: ConstMoveAssign = <ConstMoveAssign>::default();
    let mut m2: ConstMoveAssign = <ConstMoveAssign>::default();
    let cm: ConstMoveAssign = <ConstMoveAssign>::default();
    ConstMoveAssign::operator_assign_2(
        LvalueRef::bind(&raw mut m1),
        ((&mut m).bind_lvalue()).bind_rvalue(),
    );
    ConstMoveAssign::operator_assign_3(
        LvalueRef::bind(&raw mut m2),
        ((&cm).bind_lvalue_const()).bind_rvalue_const(),
    );
    assert!(((m1.mark) == (1)));
    assert!(((m2.mark) == (10)));
    return 0;
}
impl IsNothrowMoveConstructible for MoveOnly {
    type Type = FalseType;
}
impl IsCopyConstructible for MoveOnly {
    type Type = FalseType;
}
impl Constructor<(RvalueRef<Self>,)> for MoveOnly {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (mut args,) = __args;
        MoveOnly::constructor_3(__return, (args.as_ptr() as *mut Self).bind_rvalue());
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
