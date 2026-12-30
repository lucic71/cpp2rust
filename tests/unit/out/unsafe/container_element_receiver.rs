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
#[derive(CppRecord, Destructible)]
pub struct Holder {
    pub ref_: LvalueRef<CxxVector<i32>>,
    pub vec_: CxxVector<i32>,
}
impl Holder {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Holder>>) {
        (&raw mut (*this).ref_).write(((*_a0).ref_).bind_lvalue());
        Constructor::construct(
            (&raw mut (*this).vec_),
            ((&(*_a0).vec_).bind_lvalue_const(),),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, mut _a0: RvalueRef<Holder>) {
        (&raw mut (*this).ref_).write(((*_a0).ref_).bind_lvalue());
        Constructor::construct((&raw mut (*this).vec_), ((&mut (*_a0).vec_).bind_rvalue(),));
    }
}
pub unsafe fn pick_0(
    mut a: LvalueRef<CxxVector<i32>>,
    mut b: LvalueRef<CxxVector<i32>>,
    mut first: bool,
) -> LvalueRef<CxxVector<i32>> {
    return <LvalueRef<CxxVector<i32>>>::bind(if first {
        (a.as_ptr() as *mut CxxVector<i32>)
    } else {
        (b.as_ptr() as *mut CxxVector<i32>)
    });
}
pub unsafe fn sum_1(v: LvalueRef<Const<CxxVector<i32>>>) -> i32 {
    let mut total: i32 = 0;
    {
        object!(it, (RandomAccessIterator<i32>), |it| (it).write(
            CxxVector::begin_const((v.as_ptr() as *const CxxVector<i32>).bind_lvalue_const())
        ));
        'loop_: while {
            temporary!(__tmp_0: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            NotEqualComparable::is_not_equal(
                (&mut it).bind_lvalue_const(),
                (temporary!(
                    __tmp_0,
                    (&raw mut __tmp_0).write(CxxVector::end_const(
                        (v.as_ptr() as *const CxxVector<i32>).bind_lvalue_const()
                    ))
                ))
                .bind_lvalue_const(),
            )
        } {
            'for_body: {
                total += (Indirection::indirection((&mut it).bind_lvalue_const()).read());
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue());
        }
    }
    return ((total)
        + (CxxVector::at_const(
            (v.as_ptr() as *const CxxVector<i32>).bind_lvalue_const(),
            (0_usize),
        )
        .read()));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        ((&mut (CxxInitializerList::new(
            (&mut ([1, 2, 3,]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<i32>(),
            3
        )))
            .bind_parameter_object(),)
    ));
    object!(h, (Holder), |h| {
        (&raw mut (*h).ref_).write(<LvalueRef<CxxVector<i32>>>::bind(&mut v));
        Constructor::construct(
            (&raw mut (*h).vec_),
            ((&mut (CxxInitializerList::new(
                (&mut ([4, 5]))
                    .bind_lvalue_const()
                    .as_const_ptr()
                    .cast::<i32>(),
                2,
            )))
                .bind_parameter_object(),),
        );
    });
    assert!(((*CxxVector::data((h.ref_.as_ptr() as *mut CxxVector<i32>).bind_lvalue())) == (1)));
    (*((CxxVector::front((h.ref_.as_ptr() as *mut CxxVector<i32>).bind_lvalue())).as_ptr()
        as *mut i32)) = 9;
    assert!(((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read()) == (9)));
    (*((CxxVector::front((h.ref_.as_ptr() as *mut CxxVector<i32>).bind_lvalue())).as_ptr()
        as *mut i32)) = 1;
    assert!(((CxxVector::back((&mut h.vec_).bind_lvalue()).read()) == (5)));
    let mut p: *mut CxxVector<i32> = (&mut h.vec_ as *mut CxxVector<i32>);
    assert!(((*CxxVector::data((p).bind_lvalue())) == (4)));
    (*((CxxVector::front(
        ((pick_0(
            <LvalueRef<CxxVector<i32>>>::bind(&mut v),
            <LvalueRef<CxxVector<i32>>>::bind(&mut h.vec_),
            false,
        ))
        .as_ptr() as *mut CxxVector<i32>)
            .bind_lvalue(),
    ))
    .as_ptr() as *mut i32)) = 7;
    assert!(((CxxVector::element((&mut h.vec_).bind_lvalue(), (0_usize)).read()) == (7)));
    object!(m, (Map<i32, CxxPair<i32, CxxVector<i32>>>), |m| (m)
        .write(Map::new()));
    CxxVector::push_back_rvalue(
        (((*(&mut m).bind_lvalue().as_ptr())
            .subscript_move((&mut (1)).bind_rvalue().as_ptr(), || {
                ZeroInitialization::zero_init()
            }))
        .as_ptr() as *mut CxxVector<i32>)
            .bind_lvalue(),
        (&mut (8)).bind_rvalue(),
    );
    {
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            ((Indirection::indirection(
                (temporary!(
                    __tmp_1,
                    (&raw mut __tmp_1).write(CxxVector::begin(
                        (((*(&mut m).bind_lvalue().as_ptr())
                            .subscript_move((&mut (1)).bind_rvalue().as_ptr(), || {
                                ZeroInitialization::zero_init()
                            }))
                        .as_ptr() as *mut CxxVector<i32>)
                            .bind_lvalue()
                    ))
                ))
                .bind_lvalue_const()
            )
            .read())
                == (8))
        )
    };
    let c: LvalueRef<Const<CxxVector<i32>>> = <LvalueRef<Const<CxxVector<i32>>>>::bind(&v);
    assert!(
        ((CxxVector::at_const(
            (c.as_ptr() as *const CxxVector<i32>).bind_lvalue_const(),
            (2_usize)
        )
        .read())
            == (3))
    );
    assert!(((sum_1(<LvalueRef<Const<CxxVector<i32>>>>::bind(&v),)) == (7)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
