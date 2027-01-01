extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static next_0: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn bump_1(mut v: Ptr<CxxVector<i32>>, mut x: i32) -> i32 {
    {
        (CxxVector::element(((v).clone()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with_mut(|__v| *__v = *__v + x)
    };
    return (*next_0.with(Value::clone).borrow_mut()).postfix_inc();
}
pub fn push_and_size_2(v: LvalueRef<CxxVector<i32>>) -> i32 {
    CxxVector::push_back_rvalue(
        ((v.as_pointer()).clone()).bind_lvalue(),
        ((Rc::new(RefCell::new(42))).as_pointer()).bind_rvalue(),
    );
    return ((CxxVector::size(((v.as_pointer()).clone()).bind_lvalue_const())) as i32);
}
pub fn at_after_push_3(mut v: Ptr<CxxVector<i32>>) -> i32 {
    return (CxxVector::at(
        ((v).clone()).bind_lvalue(),
        ((({ push_and_size_2(<LvalueRef<CxxVector<i32>>>::bind((v).clone())) }) - 1) as usize),
    )
    .read());
}
pub fn conditional_receiver_4(mut first: bool) {
    object!(a, (CxxVector<i32>), |a| Constructor::construct(
        (a.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            decay_copy(
                ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).as_pointer())
                    .bind_lvalue_const()
            ),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(b, (CxxVector<i32>), |b| Constructor::construct(
        (b.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            decay_copy(
                ((Rc::new(RefCell::new(Box::<[_]>::from([4, 5,])))).as_pointer())
                    .bind_lvalue_const()
            ),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    assert!(
        (CxxVector::size(
            (if first {
                (a.as_pointer())
            } else {
                (b.as_pointer())
            })
            .bind_lvalue_const()
        ) == ((if first { 3 } else { 2 }) as usize))
    );
    (CxxVector::at(
        (if first {
            (a.as_pointer())
        } else {
            (b.as_pointer())
        })
        .bind_lvalue(),
        (0_usize),
    ))
    .as_pointer()
    .with_mut(|__v| __v.postfix_inc());
    (CxxVector::back(
        (if first {
            (a.as_pointer())
        } else {
            (b.as_pointer())
        })
        .bind_lvalue(),
    ))
    .as_pointer()
    .write(9);
    assert!(
        (((CxxVector::element((a.as_pointer()).bind_lvalue(), (0_usize)).read())
            == (if first { 2 } else { 1 }))
            && ((CxxVector::element((b.as_pointer()).bind_lvalue(), (1_usize)).read())
                == (if first { 5 } else { 9 })))
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        (
            (4_usize),
            ((Rc::new(RefCell::new(1))).as_pointer()).bind_lvalue_const()
        )
    ));
    object!(items, (CxxVector<u32>), |items| Constructor::construct(
        (items.clone()),
        ((3_usize),)
    ));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < CxxVector::size((items.as_pointer()).bind_lvalue_const())) {
            'for_body: {
                (CxxVector::element((items.as_pointer()).bind_lvalue(), (i as usize)))
                    .as_pointer()
                    .write((i).wrapping_mul(2_u32));
            }
            i.prefix_inc();
        }
    }
    {
        match ({ 5_u32 }, {
            (CxxVector::element((items.as_pointer()).bind_lvalue(), (1_usize))).as_pointer()
        }) {
            (__tmp_0, __tmp_1) => __tmp_1.with_mut(|__tmp_1| {
                (*__tmp_1) = (*__tmp_1).wrapping_add(__tmp_0);
            }),
        }
    };
    (CxxVector::element((items.as_pointer()).bind_lvalue(), (2_usize)))
        .as_pointer()
        .with_mut(|__v| __v.postfix_inc());
    assert!(
        ((((CxxVector::element((items.as_pointer()).bind_lvalue(), (0_usize)).read()) == 0_u32)
            && ((CxxVector::element((items.as_pointer()).bind_lvalue(), (1_usize)).read())
                == 7_u32))
            && ((CxxVector::element((items.as_pointer()).bind_lvalue(), (2_usize)).read())
                == 5_u32))
    );
    (CxxVector::element(
        (v.as_pointer()).bind_lvalue(),
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) as usize),
    ))
    .as_pointer()
    .write(3);
    let __rhs = ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).read()) + 4);
    (CxxVector::element(
        (v.as_pointer()).bind_lvalue(),
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).read()) as usize),
    ))
    .as_pointer()
    .write(__rhs);
    assert!(
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).read()) == 3)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (3_usize)).read()) == 7))
    );
    let mut p: Ptr<i32> =
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize))).as_pointer());
    (CxxVector::element((v.as_pointer()).bind_lvalue(), ((p.read()) as usize)))
        .as_pointer()
        .write(9);
    assert!(((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).read()) == 9));
    (CxxVector::element(
        (v.as_pointer()).bind_lvalue(),
        (({ bump_1((v.as_pointer()), 10) }) as usize),
    ))
    .as_pointer()
    .write(2);
    assert!(((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 2));
    assert!(
        ((({
            bump_1(
                (v.as_pointer()),
                (CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize)).read()),
            )
        }) == 1)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 3))
    );
    object!(pushed, (CxxVector<i32>), |pushed| Constructor::construct(
        (pushed.clone()),
        ()
    ));
    assert!((({ at_after_push_3((pushed.as_pointer()),) }) == 42));
    assert!(
        (((CxxVector::at(
            (pushed.as_pointer()).bind_lvalue(),
            ((({ push_and_size_2(<LvalueRef<CxxVector<i32>>>::bind(pushed.as_pointer()),) }) - 2)
                as usize)
        )
        .read())
            == 42)
            && (CxxVector::size((pushed.as_pointer()).bind_lvalue_const()) == 2_usize))
    );
    ({ conditional_receiver_4(true) });
    ({ conditional_receiver_4(false) });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = next_0.with(|_| ());
}
