#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut next_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn bump_1(mut v: *mut CxxVector<i32>, mut x: i32) -> i32 {
    (*((CxxVector::element((v).bind_lvalue(), (0_usize))).as_ptr() as *mut i32)) += x;
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut next_0)).postfix_inc();
}
pub unsafe fn push_and_size_2(mut v: LvalueRef<CxxVector<i32>>) -> i32 {
    CxxVector::push_back_rvalue(
        (v.as_ptr() as *mut CxxVector<i32>).bind_lvalue(),
        (&mut (42)).bind_rvalue(),
    );
    return ((CxxVector::size((v.as_ptr() as *mut CxxVector<i32>).bind_lvalue_const())) as i32);
}
pub unsafe fn at_after_push_3(mut v: *mut CxxVector<i32>) -> i32 {
    return (CxxVector::at(
        (v).bind_lvalue(),
        (((push_and_size_2(<LvalueRef<CxxVector<i32>>>::bind(&mut (*v)))) - (1)) as usize),
    )
    .read());
}
pub unsafe fn conditional_receiver_4(mut first: bool) {
    object!(a, (CxxVector<i32>), |a| Constructor::construct(
        (a),
        ((&mut (CxxInitializerList::new(
            (&mut ([1, 2, 3,]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<i32>(),
            3
        )))
            .bind_parameter_object(),)
    ));
    object!(b, (CxxVector<i32>), |b| Constructor::construct(
        (b),
        ((&mut (CxxInitializerList::new(
            (&mut ([4, 5,]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<i32>(),
            2
        )))
            .bind_parameter_object(),)
    ));
    assert!(
        ((CxxVector::size(
            (if first {
                (&mut a as *mut CxxVector<i32>)
            } else {
                (&mut b as *mut CxxVector<i32>)
            })
            .bind_lvalue_const()
        )) == ((if first { 3 } else { 2 }) as usize))
    );
    (*((CxxVector::at(
        (if first {
            (&mut a as *mut CxxVector<i32>)
        } else {
            (&mut b as *mut CxxVector<i32>)
        })
        .bind_lvalue(),
        (0_usize),
    ))
    .as_ptr() as *mut i32))
        .postfix_inc();
    (*((CxxVector::back(
        (if first {
            (&mut a as *mut CxxVector<i32>)
        } else {
            (&mut b as *mut CxxVector<i32>)
        })
        .bind_lvalue(),
    ))
    .as_ptr() as *mut i32)) = 9;
    assert!(
        (((CxxVector::element((&mut a).bind_lvalue(), (0_usize)).read())
            == (if first { 2 } else { 1 }))
            && ((CxxVector::element((&mut b).bind_lvalue(), (1_usize)).read())
                == (if first { 5 } else { 9 })))
    );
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
        ((4_usize), (&mut (1)).bind_lvalue_const())
    ));
    object!(items, (CxxVector<u32>), |items| Constructor::construct(
        (items),
        ((3_usize),)
    ));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (CxxVector::size((&mut items).bind_lvalue_const()))) {
            'for_body: {
                (*((CxxVector::element((&mut items).bind_lvalue(), (i as usize))).as_ptr()
                    as *mut u32)) = (i).wrapping_mul(2_u32);
            }
            i.prefix_inc();
        }
    }
    match (
        { 5_u32 },
        &mut (*((CxxVector::element((&mut items).bind_lvalue(), (1_usize))).as_ptr() as *mut u32)),
    ) {
        (__tmp_0, __tmp_1) => {
            (*__tmp_1) = (*__tmp_1).wrapping_add(__tmp_0);
        }
    };
    (*((CxxVector::element((&mut items).bind_lvalue(), (2_usize))).as_ptr() as *mut u32))
        .postfix_inc();
    assert!(
        ((((CxxVector::element((&mut items).bind_lvalue(), (0_usize)).read()) == (0_u32))
            && ((CxxVector::element((&mut items).bind_lvalue(), (1_usize)).read()) == (7_u32)))
            && ((CxxVector::element((&mut items).bind_lvalue(), (2_usize)).read()) == (5_u32)))
    );
    (*((CxxVector::element(
        (&mut v).bind_lvalue(),
        ((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read()) as usize),
    ))
    .as_ptr() as *mut i32)) = 3;
    (*((CxxVector::element(
        (&mut v).bind_lvalue(),
        ((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).read()) as usize),
    ))
    .as_ptr() as *mut i32)) =
        ((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).read()) + (4));
    assert!(
        (((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).read()) == (3))
            && ((CxxVector::element((&mut v).bind_lvalue(), (3_usize)).read()) == (7)))
    );
    let mut p: *mut i32 = (&mut (*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr()
        as *mut i32)) as *mut i32);
    (*((CxxVector::element((&mut v).bind_lvalue(), ((*p) as usize))).as_ptr() as *mut i32)) = 9;
    assert!(((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).read()) == (9)));
    (*((CxxVector::element(
        (&mut v).bind_lvalue(),
        (bump_1((&mut v as *mut CxxVector<i32>), 10) as usize),
    ))
    .as_ptr() as *mut i32)) = 2;
    assert!(((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read()) == (2)));
    assert!(
        ((({
            let _v: *mut CxxVector<i32> = (&mut v as *mut CxxVector<i32>);
            let _x: i32 = (CxxVector::element((&mut v).bind_lvalue(), (2_usize)).read());
            bump_1(_v, _x)
        }) == (1))
            && ((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read()) == (3)))
    );
    object!(pushed, (CxxVector<i32>), |pushed| Constructor::construct(
        (pushed),
        ()
    ));
    assert!(((at_after_push_3((&mut pushed as *mut CxxVector<i32>),)) == (42)));
    assert!(
        (((CxxVector::at(
            (&mut pushed).bind_lvalue(),
            (((push_and_size_2(<LvalueRef<CxxVector<i32>>>::bind(&mut pushed),)) - (2)) as usize)
        )
        .read())
            == (42))
            && ((CxxVector::size((&mut pushed).bind_lvalue_const())) == (2_usize)))
    );
    conditional_receiver_4(true);
    conditional_receiver_4(false);
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const next_0);
}
