extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(CppRecord, Destructible)]
#[byte_size(32)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub ref_: LvalueRef<CxxVector<i32>>,
    #[offset(8)]
    #[byte_size(24)]
    pub vec_: CxxVector<i32>,
}
impl Holder {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Holder>>) {
        field!(this, ref_).write(((_a0.with(|__s| __s.ref_.clone())).clone()).bind_lvalue());
        Constructor::construct(
            (field_ptr!(this, vec_)),
            ((field_ptr!(_a0.as_pointer(), vec_)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Holder>) {
        field!(this, ref_)
            .write((({ (*_a0.upgrade().deref()).ref_.clone() }).clone()).bind_lvalue());
        Constructor::construct(
            (field_ptr!(this, vec_)),
            ((field_ptr!(_a0.as_pointer(), vec_)).bind_rvalue(),),
        );
    }
}
pub fn pick_0(
    a: LvalueRef<CxxVector<i32>>,
    b: LvalueRef<CxxVector<i32>>,
    mut first: bool,
) -> LvalueRef<CxxVector<i32>> {
    return <LvalueRef<CxxVector<i32>>>::bind(if first {
        (a.as_pointer()).clone()
    } else {
        (b.as_pointer()).clone()
    });
}
pub fn sum_1(v: LvalueRef<Const<CxxVector<i32>>>) -> i32 {
    let mut total: i32 = 0;
    {
        object!(it, (RandomAccessIterator<i32>), |it| (it.clone()).write(
            CxxVector::begin_const(((v.as_pointer()).clone()).bind_lvalue_const())
        ));
        'loop_: while {
            temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            NotEqualComparable::is_not_equal(
                (it.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_0,
                    (__tmp_0.as_pointer()).write(CxxVector::end_const(
                        ((v.as_pointer()).clone()).bind_lvalue_const()
                    ))
                ))
                .bind_lvalue_const(),
            )
        } {
            'for_body: {
                total += (Indirection::indirection((it.as_pointer()).bind_lvalue_const()).read());
            }
            PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue());
        }
    }
    return ({ total } + {
        (CxxVector::at_const(((v.as_pointer()).clone()).bind_lvalue_const(), (0_usize)).read())
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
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
    object!(h, (Holder), |h| {
        (field_ptr!(h.clone(), ref_)).write(<LvalueRef<CxxVector<i32>>>::bind(v.as_pointer()));
        Constructor::construct(
            (field_ptr!(h.clone(), vec_)),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                decay_copy(
                    ((Rc::new(RefCell::new(Box::<[_]>::from([4, 5])))).as_pointer())
                        .bind_lvalue_const(),
                ),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
    });
    assert!(
        ((CxxVector::data((({ (*h.borrow()).ref_.as_pointer() }).clone()).bind_lvalue()).read())
            == 1)
    );
    (CxxVector::front((({ (*h.borrow()).ref_.as_pointer() }).clone()).bind_lvalue()))
        .as_pointer()
        .write(9);
    assert!(((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 9));
    (CxxVector::front((({ (*h.borrow()).ref_.as_pointer() }).clone()).bind_lvalue()))
        .as_pointer()
        .write(1);
    assert!(((CxxVector::back((field_ptr!(h.as_pointer(), vec_)).bind_lvalue()).read()) == 5));
    let mut p: Ptr<CxxVector<i32>> = (field_ptr!(h.as_pointer(), vec_));
    assert!(((CxxVector::data(((p).clone()).bind_lvalue()).read()) == 4));
    (CxxVector::front(
        (({
            pick_0(
                <LvalueRef<CxxVector<i32>>>::bind(v.as_pointer()),
                <LvalueRef<CxxVector<i32>>>::bind(field_ptr!(h.as_pointer(), vec_)),
                false,
            )
        })
        .as_pointer())
        .bind_lvalue(),
    ))
    .as_pointer()
    .write(7);
    assert!(
        ((CxxVector::element((field_ptr!(h.as_pointer(), vec_)).bind_lvalue(), (0_usize)).read())
            == 7)
    );
    object!(m, (Map<i32, CxxPair<i32, CxxVector<i32>>>), |m| (m.clone())
        .write(Map::new()));
    {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            ({
                temporary!(__tmp_1 = Rc::new(RefCell::new(1)));
                ({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (__tmp_1.as_pointer()).bind_rvalue().as_pointer();
                    __map.with_mut(|__m| __m.subscript_move(__key, || CxxVector::zero_init()))
                })
                .as_pointer()
            })
            .bind_lvalue(),
            ((Rc::new(RefCell::new(8))).as_pointer()).bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((Indirection::indirection(
                (temporary!(
                    __tmp_2,
                    (__tmp_2.as_pointer()).write(CxxVector::begin(
                        ({
                            temporary!(__tmp_3 = Rc::new(RefCell::new(1)));
                            ({
                                let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                                let __key = (__tmp_3.as_pointer()).bind_rvalue().as_pointer();
                                __map.with_mut(|__m| {
                                    __m.subscript_move(__key, || CxxVector::zero_init())
                                })
                            })
                            .as_pointer()
                        })
                        .bind_lvalue()
                    ))
                ))
                .bind_lvalue_const()
            )
            .read())
                == 8)
        )
    };
    let c: LvalueRef<Const<CxxVector<i32>>> =
        <LvalueRef<Const<CxxVector<i32>>>>::bind(v.as_pointer());
    assert!(
        ((CxxVector::at_const(((c.as_pointer()).clone()).bind_lvalue_const(), (2_usize)).read())
            == 3)
    );
    assert!((({ sum_1(<LvalueRef<Const<CxxVector<i32>>>>::bind(v.as_pointer()),) }) == 7));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
