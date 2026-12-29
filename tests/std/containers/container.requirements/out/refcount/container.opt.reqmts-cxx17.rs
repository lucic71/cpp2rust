extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    object!(a, (CxxVector<i32>), |a| Constructor::construct(
        (a.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))).decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(b, (CxxVector<i32>), |b| Constructor::construct(
        (b.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))).decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(c, (CxxVector<i32>), |c| Constructor::construct(
        (c.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    assert!(
        ((Cpp17EqualityComparable::is_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )) && (!(!Cpp17EqualityComparable::is_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        ))))
    );
    assert!(
        ((!Cpp17EqualityComparable::is_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (c.as_pointer()).bind_lvalue_const()
        )) && (!(Cpp17EqualityComparable::is_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (c.as_pointer()).bind_lvalue_const()
        ))))
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct ordering_Key {
    #[offset(0)]
    pub v: i32,
}
impl ordering_Key {
    pub fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<ordering_Key>>) -> bool {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return ({ this.with(|__s| __s.v) } < { o.with(|__s| __s.v) });
    }
}
pub fn test_1() {
    object!(a, (CxxVector<ordering_Key>), |a| Constructor::construct(
        (a.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([
                ordering_Key { v: 1 },
                ordering_Key { v: 2 },
            ]))))
            .decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(b, (CxxVector<ordering_Key>), |b| Constructor::construct(
        (b.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([
                ordering_Key { v: 1 },
                ordering_Key { v: 3 },
            ]))))
            .decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(c, (CxxVector<ordering_Key>), |c| Constructor::construct(
        (c.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([
                ordering_Key { v: 1 },
                ordering_Key { v: 2 },
                ordering_Key { v: 0 },
            ]))))
            .decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    assert!(
        (((is_lt(CxxVector::compare_three_way(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        ))) && (!(is_lt(CxxVector::compare_three_way(
            (b.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )))))
            && (is_lt(CxxVector::compare_three_way(
                (a.as_pointer()).bind_lvalue_const(),
                (c.as_pointer()).bind_lvalue_const()
            ))))
    );
    assert!(
        ((is_gt(CxxVector::compare_three_way(
            (b.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        ))) && (!(is_gt(CxxVector::compare_three_way(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )))))
    );
    assert!(
        (((is_lteq(CxxVector::compare_three_way(
            (a.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        ))) && (is_lteq(CxxVector::compare_three_way(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )))) && (!(is_lteq(CxxVector::compare_three_way(
            (b.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )))))
    );
    assert!(
        (((is_gteq(CxxVector::compare_three_way(
            (a.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        ))) && (is_gteq(CxxVector::compare_three_way(
            (b.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )))) && (!(is_gteq(CxxVector::compare_three_way(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )))))
    );
}
pub fn test_2() {
    object!(a, (CxxVector<f64>), |a| Constructor::construct(
        (a.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from(
                [((f32::NAN) as f64), 1_f64,]
            ))))
            .decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(b, (CxxVector<f64>), |b| Constructor::construct(
        (b.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from(
                [((f32::NAN) as f64), 2_f64,]
            ))))
            .decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    assert!(
        ((((is_lt(CxxVector::compare_three_way(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        ))) && (is_gt(CxxVector::compare_three_way(
            (b.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )))) && (is_lteq(CxxVector::compare_three_way(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )))) && (!(is_gteq(CxxVector::compare_three_way(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )))))
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    ({ test_2() });
    return 0;
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for ordering_Key {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ Self::operator_lt(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for ordering_Key {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for ordering_Key {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
