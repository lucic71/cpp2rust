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
#[repr(C)]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct ConstMove {
    pub mark: i32,
}
impl ConstMove {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut o: RvalueRef<ConstMove>) {
        (&raw mut (*this).mark).write((((*o).mark) + (1)));
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Const<ConstMove>>) {
        (&raw mut (*this).mark).write((((*o).mark) + (10)));
    }
}
impl Default for ConstMove {
    fn default() -> Self {
        unsafe { ConstMove { mark: 0 } }
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct ThrowingMove {
    pub v: i32,
    pub copies: i32,
    pub moves: i32,
}
impl ThrowingMove {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        (&raw mut (*this).copies).write(0);
        (&raw mut (*this).moves).write(0);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<ThrowingMove>>) {
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((((*o).copies) + (1)));
        (&raw mut (*this).moves).write((*o).moves);
    }
    pub unsafe fn constructor_3(this: *mut Self, mut o: RvalueRef<ThrowingMove>) {
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((*o).copies);
        (&raw mut (*this).moves).write((((*o).moves) + (1)));
        (*o).v = 0;
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct NoexceptMove {
    pub v: i32,
    pub copies: i32,
    pub moves: i32,
}
impl NoexceptMove {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        (&raw mut (*this).copies).write(0);
        (&raw mut (*this).moves).write(0);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<NoexceptMove>>) {
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((((*o).copies) + (1)));
        (&raw mut (*this).moves).write((*o).moves);
    }
    pub unsafe fn constructor_3(this: *mut Self, mut o: RvalueRef<NoexceptMove>) {
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).copies).write((*o).copies);
        (&raw mut (*this).moves).write((((*o).moves) + (1)));
        (*o).v = 0;
    }
}
pub unsafe fn by_value_0(mut m: ParameterObject<MoveOnly>) -> i32 {
    return (*m).v;
}
pub unsafe fn make_1(__return: *mut MoveOnly, mut v: i32) {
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
    object!(
        b,
        MoveOnly::constructor_3(((&mut a).bind_lvalue()).bind_rvalue())
    );
    assert!(((b.v) == (1)));
    assert!(((a.v) == (0)));
    object!(
        c,
        MoveOnly::constructor_3(((&mut b).bind_lvalue()).bind_rvalue())
    );
    assert!(((c.v) == (1)));
    assert!(((b.v) == (0)));
    object!(
        d,
        MoveOnly::constructor_3(((&mut c).bind_lvalue()).bind_rvalue())
    );
    assert!(((d.v) == (1)));
    assert!(((c.v) == (0)));
    object!(e, (MoveOnly), |e| make_1(e, 5,));
    assert!(((e.v) == (5)));
    {
        temporary!(__tmp_0: MoveOnly = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_0, MoveOnly::constructor_1(&raw mut __tmp_0, 6));
                by_value_0(ParameterObject::bind(&mut __tmp_0))
            }) == (6))
        )
    };
    {
        temporary!(__tmp_1: MoveOnly = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(
                    __tmp_1,
                    MoveOnly::constructor_3(
                        &raw mut __tmp_1,
                        ((&mut e).bind_lvalue()).bind_rvalue()
                    )
                );
                by_value_0(ParameterObject::bind(&mut __tmp_1))
            }) == (5))
        )
    };
    assert!(((e.v) == (0)));
    object!(vec_, (CxxVector<MoveOnly>), |vec_| Constructor::construct(
        (vec_),
        ()
    ));
    {
        temporary!(__tmp_2: MoveOnly = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut vec_).bind_lvalue(),
            (temporary!(__tmp_2, MoveOnly::constructor_1(&raw mut __tmp_2, 7))).bind_rvalue(),
        )
    };
    object!(f, MoveOnly::constructor_1(8));
    CxxVector::push_back_rvalue(
        (&mut vec_).bind_lvalue(),
        (((&mut f).bind_lvalue()).as_ptr() as *mut MoveOnly).bind_rvalue(),
    );
    assert!(
        ((((*((CxxVector::element((&mut vec_).bind_lvalue(), (0_usize))).as_ptr()
            as *mut MoveOnly))
            .v)
            == (7))
            && (((*((CxxVector::element((&mut vec_).bind_lvalue(), (1_usize))).as_ptr()
                as *mut MoveOnly))
                .v)
                == (8)))
    );
    assert!(((f.v) == (0)));
    let mut m: ConstMove = <ConstMove>::default();
    object!(
        m1,
        ConstMove::constructor_2(((&mut m).bind_lvalue()).bind_rvalue())
    );
    let cm: ConstMove = <ConstMove>::default();
    object!(
        m2,
        ConstMove::constructor_3(((&cm).bind_lvalue_const()).bind_rvalue_const())
    );
    assert!(((m1.mark) == (1)));
    assert!(((m2.mark) == (10)));
    object!(t, ThrowingMove::constructor_1(1));
    object!(
        t1,
        ThrowingMove::constructor_2((move_if_noexcept((&mut t).bind_lvalue())).bind_lvalue_const())
    );
    assert!(((t1.v) == (1)));
    assert!(((t1.copies) == (1)));
    assert!(((t1.moves) == (0)));
    assert!(((t.v) == (1)));
    object!(n, NoexceptMove::constructor_1(2));
    object!(
        n1,
        NoexceptMove::constructor_3((move_if_noexcept((&mut n).bind_lvalue())).bind_rvalue())
    );
    assert!(((n1.v) == (2)));
    assert!(((n1.copies) == (0)));
    assert!(((n1.moves) == (1)));
    assert!(((n.v) == (0)));
    object!(g, MoveOnly::constructor_1(3));
    object!(
        g1,
        MoveOnly::constructor_3((move_if_noexcept((&mut g).bind_lvalue())).bind_rvalue())
    );
    assert!(((g1.v) == (3)));
    assert!(((g.v) == (0)));
    object!(nv, (CxxVector<NoexceptMove>), |nv| Constructor::construct(
        (nv),
        ()
    ));
    {
        temporary!(__tmp_3: NoexceptMove = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut nv).bind_lvalue(),
            (temporary!(__tmp_3, NoexceptMove::constructor_1(&raw mut __tmp_3, 4))).bind_rvalue(),
        )
    };
    assert!(
        (((((*((CxxVector::element((&mut nv).bind_lvalue(), (0_usize))).as_ptr()
            as *mut NoexceptMove))
            .v)
            == (4))
            && (((*((CxxVector::element((&mut nv).bind_lvalue(), (0_usize))).as_ptr()
                as *mut NoexceptMove))
                .moves)
                == (1)))
            && (((*((CxxVector::element((&mut nv).bind_lvalue(), (0_usize))).as_ptr()
                as *mut NoexceptMove))
                .copies)
                == (0)))
    );
    return 0;
}
impl IsNothrowMoveConstructible for ThrowingMove {
    type Type = FalseType;
}
impl IsCopyConstructible for ThrowingMove {
    type Type = TrueType;
}
impl IsNothrowMoveConstructible for NoexceptMove {
    type Type = TrueType;
}
impl IsCopyConstructible for NoexceptMove {
    type Type = TrueType;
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
impl Constructor<(RvalueRef<Self>,)> for NoexceptMove {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (mut args,) = __args;
        NoexceptMove::constructor_3(__return, (args.as_ptr() as *mut Self).bind_rvalue());
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
