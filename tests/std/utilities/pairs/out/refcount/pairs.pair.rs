extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    object!(source, (CxxPair<Option<Value<i32>>, i32>), |source| {
        temporary!(__tmp_0: Value<Option<Value<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            <Option<Value<i32>> as ConstructibleFrom<_, _>>::construct_from(
                field_ptr!((source.clone()), first),
                (<RvalueRef<Option<Value<i32>>>>::bind(temporary!(
                    __tmp_0,
                    (__tmp_0.as_pointer()).write((Ptr::alloc(1)).to_owned_opt())
                )),),
            );
            <i32 as ConstructibleFrom<_, _>>::construct_from(
                field_ptr!((source.clone()), second),
                2,
            )
        }
    });
    object!(target, (CxxPair<Option<Value<i32>>, i32>), |target| {
        Constructor::construct(
            (target.clone()),
            ((((source.as_pointer()).bind_lvalue()).as_pointer()).bind_rvalue(),),
        )
    });
    assert!(
        (((field_ptr!(target.as_pointer(), first))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<i32>>| __p.as_pointer())
            .bind_lvalue()
            .read())
            == 1)
    );
    assert!(({ (*target.borrow()).second } == 2));
    assert!(
        ((field_ptr!(source.as_pointer(), first))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<i32>>| __p.is_none()))
    );
    assert!(({ (*source.borrow()).second } == 2));
}
pub fn test_1() {
    object!(owner, (Option<Value<i32>>), |owner| (owner.clone())
        .write((Ptr::alloc(3)).to_owned_opt()));
    object!(moved, (CxxPair<Option<Value<i32>>, i32>), |moved| {
        <Option<Value<i32>> as ConstructibleFrom<_, _>>::construct_from(
            field_ptr!((moved.clone()), first),
            ((((owner.as_pointer()).bind_lvalue()).clone()).bind_rvalue(),),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((moved.clone()), second), 1)
    });
    assert!(
        (((owner.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<i32>>| __p.as_pointer()))
        .is_null())
    );
    assert!(
        (((field_ptr!(moved.as_pointer(), first))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<i32>>| __p.as_pointer())
            .bind_lvalue()
            .read())
            == 3)
    );
    assert!(({ (*moved.borrow()).second } == 1));
    object!(text, (Vec<i8>), |text| {
        let mut __bytes =
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"abc").bind_lvalue_const()))
                .to_c_bytes();
        __bytes.push(0);
        (text.clone()).write(__bytes)
    });
    object!(moved_text, (CxxPair<Vec<i8>, i32>), |moved_text| {
        <Vec<i8> as ConstructibleFrom<_, _>>::construct_from(
            field_ptr!((moved_text.clone()), first),
            ((((text.as_pointer()).bind_lvalue()).clone()).bind_rvalue(),),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(
            field_ptr!((moved_text.clone()), second),
            2,
        )
    });
    assert!(
        ((field_ptr!(moved_text.as_pointer(), first))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"abc").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
    );
    object!(values, (CxxVector<i32>), |values| Constructor::construct(
        (values.clone()),
        (
            (2_usize),
            ((Rc::new(RefCell::new(7))).as_pointer()).bind_lvalue_const()
        )
    ));
    object!(copied, (CxxPair<CxxVector<i32>, i32>), |copied| {
        <CxxVector<i32> as ConstructibleFrom<_, _>>::construct_from(
            field_ptr!((copied.clone()), first),
            ((((values.as_pointer()).bind_lvalue_const()).clone()).bind_rvalue_const(),),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((copied.clone()), second), 3)
    });
    assert!((CxxVector::size((values.as_pointer()).bind_lvalue_const()) == 2_usize));
    assert!(
        ((CxxVector::size((field_ptr!(copied.as_pointer(), first)).bind_lvalue_const())
            == 2_usize)
            && ((CxxVector::element(
                (field_ptr!(copied.as_pointer(), first)).bind_lvalue(),
                (1_usize)
            )
            .read())
                == 7))
    );
    let referent: Value<i32> = Rc::new(RefCell::new(5));
    object!(bound, (CxxPair<LvalueRef<Const<i32>>, i8>), |bound| {
        <LvalueRef<Const<i32>> as ConstructibleFrom<_, _>>::construct_from(
            field_ptr!((bound.clone()), first),
            (referent.as_pointer()).bind_lvalue(),
        );
        <i8 as ConstructibleFrom<_, _>>::construct_from(
            field_ptr!((bound.clone()), second),
            ('c' as i8),
        )
    });
    (*referent.borrow_mut()) = 6;
    assert!((({ (*bound.borrow()).first.clone() }.read()) == 6));
    assert!(
        ({ ({ (*bound.borrow()).first.as_pointer() }).clone() } == { (referent.as_pointer()) })
    );
    assert!((({ (*bound.borrow()).second } as i32) == (('c' as i8) as i32)));
}
pub fn test_2() {
    object!(source, (CxxPair<i32, Option<Value<i32>>>), |source| {
        temporary!(__tmp_1: Value<Option<Value<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            <i32 as ConstructibleFrom<_, _>>::construct_from(
                field_ptr!((source.clone()), first),
                0,
            );
            <Option<Value<i32>> as ConstructibleFrom<_, _>>::construct_from(
                field_ptr!((source.clone()), second),
                (<RvalueRef<Option<Value<i32>>>>::bind(temporary!(
                    __tmp_1,
                    (__tmp_1.as_pointer()).write((Ptr::alloc(81)).to_owned_opt())
                )),),
            )
        }
    });
    let mut original: Ptr<i32> = (field_ptr!(source.as_pointer(), second))
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<i32>>| __p.as_pointer());
    object!(converted, (CxxPair<i64, Option<Value<i32>>>), |converted| {
        Constructor::construct(
            (converted.clone()),
            ((((source.as_pointer()).bind_lvalue()).as_pointer()).bind_rvalue(),),
        )
    });
    assert!(({ (*converted.borrow()).first } == 0_i64));
    assert!(
        ({
            (field_ptr!(converted.as_pointer(), second))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<i32>>| __p.as_pointer())
        } == { (original).clone() })
    );
    assert!(
        (((field_ptr!(converted.as_pointer(), second))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<i32>>| __p.as_pointer())
            .bind_lvalue()
            .read())
            == 81)
    );
    assert!(
        (((field_ptr!(source.as_pointer(), second))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<i32>>| __p.as_pointer()))
        .is_null())
    );
}
pub fn test_3() {
    object!(source, (CxxPair<i32, Option<Value<i32>>>), |source| {
        temporary!(__tmp_2: Value<Option<Value<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            <i32 as ConstructibleFrom<_, _>>::construct_from(
                field_ptr!((source.clone()), first),
                4,
            );
            <Option<Value<i32>> as ConstructibleFrom<_, _>>::construct_from(
                field_ptr!((source.clone()), second),
                (<RvalueRef<Option<Value<i32>>>>::bind(temporary!(
                    __tmp_2,
                    (__tmp_2.as_pointer()).write((Ptr::alloc(9)).to_owned_opt())
                )),),
            )
        }
    });
    let mut original: Ptr<i32> = (field_ptr!(source.as_pointer(), second))
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<i32>>| __p.as_pointer());
    object!(target, (CxxPair<i64, Option<Value<i32>>>), |target| {
        Constructor::construct((target.clone()), ())
    });
    AssignableFrom::assign_from(
        (target.as_pointer()).bind_lvalue(),
        (((source.as_pointer()).bind_lvalue()).as_pointer()).bind_rvalue(),
    );
    assert!(({ (*target.borrow()).first } == 4_i64));
    assert!(
        ({
            (field_ptr!(target.as_pointer(), second))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<i32>>| __p.as_pointer())
        } == { (original).clone() })
    );
    assert!(
        (((field_ptr!(target.as_pointer(), second))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<i32>>| __p.as_pointer())
            .bind_lvalue()
            .read())
            == 9)
    );
    assert!(
        (((field_ptr!(source.as_pointer(), second))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<i32>>| __p.as_pointer()))
        .is_null())
    );
}
pub fn test_4() {
    object!(a, (CxxPair<i32, i32>), |a| {
        <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((a.clone()), first), 1);
        <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((a.clone()), second), 2)
    });
    object!(b, (CxxPair<i32, i32>), |b| {
        <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((b.clone()), first), 1);
        <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((b.clone()), second), 3)
    });
    object!(c, (CxxPair<i32, i32>), |c| {
        <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((c.clone()), first), 2);
        <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((c.clone()), second), 0)
    });
    assert!(
        (NotEqualComparable::is_not_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (!(NotEqualComparable::is_not_equal(
            (a.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )))
    );
    assert!(
        (LessThanComparable::is_less(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (!(LessThanComparable::is_less(
            (b.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )))
    );
    assert!(
        (LessThanComparable::is_less(
            (b.as_pointer()).bind_lvalue_const(),
            (c.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (!LessThanComparable::is_less(
            (a.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (!(!LessThanComparable::is_less(
            (b.as_pointer()).bind_lvalue_const(),
            (c.as_pointer()).bind_lvalue_const()
        )))
    );
    assert!(
        (LessThanComparable::is_less(
            (b.as_pointer()).bind_lvalue_const(),
            (c.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (!(LessThanComparable::is_less(
            (a.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        )))
    );
    assert!(
        (!LessThanComparable::is_less(
            (c.as_pointer()).bind_lvalue_const(),
            (a.as_pointer()).bind_lvalue_const()
        ))
    );
    assert!(
        (!(!LessThanComparable::is_less(
            (a.as_pointer()).bind_lvalue_const(),
            (b.as_pointer()).bind_lvalue_const()
        )))
    );
    let mut ordered: bool = (LessThanComparable::is_less(
        (a.as_pointer()).bind_lvalue_const(),
        (b.as_pointer()).bind_lvalue_const(),
    )) && (LessThanComparable::is_less(
        (b.as_pointer()).bind_lvalue_const(),
        (c.as_pointer()).bind_lvalue_const(),
    ));
    assert!((ordered));
}
pub fn test_5() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let y: Value<i32> = Rc::new(RefCell::new(2));
    object!(to_x, (CxxPair<LvalueRef<i32>, i32>), |to_x| {
        <LvalueRef<i32> as ConstructibleFrom<_, _>>::construct_from(
            field_ptr!((to_x.clone()), first),
            (x.as_pointer()).bind_lvalue(),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((to_x.clone()), second), 0)
    });
    object!(to_y, (CxxPair<LvalueRef<i32>, i32>), |to_y| {
        <LvalueRef<i32> as ConstructibleFrom<_, _>>::construct_from(
            field_ptr!((to_y.clone()), first),
            (y.as_pointer()).bind_lvalue(),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((to_y.clone()), second), 5)
    });
    CopyAssignable::copy_assign(
        (to_x.as_pointer()).bind_lvalue(),
        (to_y.as_pointer()).bind_lvalue_const(),
    );
    assert!(({ ((*x.borrow()) == 2) }));
    assert!(({ ({ (*to_x.borrow()).first.as_pointer() }).clone() } == { (x.as_pointer()) }));
    assert!(({ (*to_x.borrow()).second } == 5));
    (*y.borrow_mut()) = 9;
    assert!((({ (*to_x.borrow()).first.clone() }.read()) == 2));
    let u: Value<i32> = Rc::new(RefCell::new(1));
    let v: Value<i32> = Rc::new(RefCell::new(2));
    object!(at_u, (CxxPair<Ptr<i32>, i32>), |at_u| {
        <Ptr<i32> as ConstructibleFrom<_, _>>::construct_from(
            field_ptr!((at_u.clone()), first),
            (u.as_pointer()),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((at_u.clone()), second), 0)
    });
    object!(at_v, (CxxPair<Ptr<i32>, i32>), |at_v| {
        <Ptr<i32> as ConstructibleFrom<_, _>>::construct_from(
            field_ptr!((at_v.clone()), first),
            (v.as_pointer()),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((at_v.clone()), second), 5)
    });
    CopyAssignable::copy_assign(
        (at_u.as_pointer()).bind_lvalue(),
        (at_v.as_pointer()).bind_lvalue_const(),
    );
    assert!(({ ((*u.borrow()) == 1) }));
    assert!(({ { (*at_u.borrow()).first.clone() } } == { (v.as_pointer()) }));
}
pub fn test_6() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let y: Value<i32> = Rc::new(RefCell::new(2));
    object!(to_x, (CxxPair<LvalueRef<i32>, i32>), |to_x| {
        <LvalueRef<i32> as ConstructibleFrom<_, _>>::construct_from(
            field_ptr!((to_x.clone()), first),
            (x.as_pointer()).bind_lvalue(),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((to_x.clone()), second), 0)
    });
    object!(to_y, (CxxPair<LvalueRef<i32>, i32>), |to_y| {
        <LvalueRef<i32> as ConstructibleFrom<_, _>>::construct_from(
            field_ptr!((to_y.clone()), first),
            (y.as_pointer()).bind_lvalue(),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((to_y.clone()), second), 5)
    });
    MoveAssignable::move_assign(
        (to_x.as_pointer()).bind_lvalue(),
        (((to_y.as_pointer()).bind_lvalue()).as_pointer()).bind_rvalue(),
    );
    assert!(({ ((*x.borrow()) == 2) }));
    assert!(({ ((*y.borrow()) == 2) }));
    assert!(({ ({ (*to_x.borrow()).first.as_pointer() }).clone() } == { (x.as_pointer()) }));
}
pub fn test_7() {
    let x: Value<i32> = Rc::new(RefCell::new(4));
    let y: Value<i32> = Rc::new(RefCell::new(4));
    object!(to_x, (CxxPair<LvalueRef<i32>, i32>), |to_x| {
        <LvalueRef<i32> as ConstructibleFrom<_, _>>::construct_from(
            field_ptr!((to_x.clone()), first),
            (x.as_pointer()).bind_lvalue(),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((to_x.clone()), second), 0)
    });
    object!(to_y, (CxxPair<LvalueRef<i32>, i32>), |to_y| {
        <LvalueRef<i32> as ConstructibleFrom<_, _>>::construct_from(
            field_ptr!((to_y.clone()), first),
            (y.as_pointer()).bind_lvalue(),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((to_y.clone()), second), 0)
    });
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (to_x.as_pointer()).bind_lvalue_const(),
            (to_y.as_pointer()).bind_lvalue_const()
        ))
    );
    (*y.borrow_mut()) = 5;
    assert!(
        (NotEqualComparable::is_not_equal(
            (to_x.as_pointer()).bind_lvalue_const(),
            (to_y.as_pointer()).bind_lvalue_const()
        ))
    );
}
pub fn test_8() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    object!(to_x, (CxxPair<LvalueRef<i32>, i32>), |to_x| {
        <LvalueRef<i32> as ConstructibleFrom<_, _>>::construct_from(
            field_ptr!((to_x.clone()), first),
            (x.as_pointer()).bind_lvalue(),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((to_x.clone()), second), 0)
    });
    (ForwardLvalue::forward_lvalue(
        TupleElement::<0>::element(&(to_x.as_pointer()).bind_lvalue().as_pointer()).bind_lvalue(),
    ))
    .as_pointer()
    .write(7);
    assert!(({ ((*x.borrow()) == 7) }));
    (ForwardLvalue::forward_lvalue(
        TupleElement::<1>::element(&(to_x.as_pointer()).bind_lvalue().as_pointer()).bind_lvalue(),
    ))
    .as_pointer()
    .write(3);
    assert!(({ (*to_x.borrow()).second } == 3));
}
pub fn test_9() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    object!(
        read_only,
        (CxxPair<LvalueRef<Const<i32>>, i32>),
        |read_only| {
            <LvalueRef<Const<i32>> as ConstructibleFrom<_, _>>::construct_from(
                field_ptr!((read_only.clone()), first),
                (x.as_pointer()).bind_lvalue(),
            );
            <i32 as ConstructibleFrom<_, _>>::construct_from(
                field_ptr!((read_only.clone()), second),
                0,
            )
        }
    );
    (*x.borrow_mut()) = 5;
    assert!((({ (*read_only.borrow()).first.clone() }.read()) == 5));
    assert!(({ ({ (*read_only.borrow()).first.as_pointer() }).clone() } == { (x.as_pointer()) }));
}
pub fn test_10() {
    let x: Value<i32> = Rc::new(RefCell::new(2));
    object!(owned, (CxxPair<RvalueRef<i32>, i32>), |owned| {
        <RvalueRef<i32> as ConstructibleFrom<_, _>>::construct_from(
            field_ptr!((owned.clone()), first),
            (((x.as_pointer()).bind_lvalue()).as_pointer()).bind_rvalue(),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((owned.clone()), second), 0)
    });
    { (*owned.borrow()).first.clone() }.write(7);
    assert!(({ ((*x.borrow()) == 7) }));
    assert!(({ ({ (*owned.borrow()).first.as_pointer() }).clone() } == { (x.as_pointer()) }));
    let a: Value<i32> = Rc::new(RefCell::new(1));
    let b: Value<i32> = Rc::new(RefCell::new(2));
    object!(to_a, (CxxPair<RvalueRef<i32>, i32>), |to_a| {
        <RvalueRef<i32> as ConstructibleFrom<_, _>>::construct_from(
            field_ptr!((to_a.clone()), first),
            (((a.as_pointer()).bind_lvalue()).as_pointer()).bind_rvalue(),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((to_a.clone()), second), 0)
    });
    object!(to_b, (CxxPair<RvalueRef<i32>, i32>), |to_b| {
        <RvalueRef<i32> as ConstructibleFrom<_, _>>::construct_from(
            field_ptr!((to_b.clone()), first),
            (((b.as_pointer()).bind_lvalue()).as_pointer()).bind_rvalue(),
        );
        <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((to_b.clone()), second), 0)
    });
    MoveAssignable::move_assign(
        (to_a.as_pointer()).bind_lvalue(),
        (((to_b.as_pointer()).bind_lvalue()).as_pointer()).bind_rvalue(),
    );
    assert!(({ ((*a.borrow()) == 2) }));
    assert!(({ ({ (*to_a.borrow()).first.as_pointer() }).clone() } == { (a.as_pointer()) }));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    ({ test_2() });
    ({ test_3() });
    ({ test_4() });
    ({ test_5() });
    ({ test_6() });
    ({ test_7() });
    ({ test_8() });
    ({ test_9() });
    ({ test_10() });
    return 0;
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(RvalueRef<Option<Value<i32>>>,), OrphanRuleMarker> for Option<Value<i32>> {
    fn construct_from(mut p: Ptr<Option<Value<i32>>>, __args: (RvalueRef<Option<Value<i32>>>,)) {
        let (args,) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Option<Value<i32>>>();
            (__p.clone()).write(
                ((args.as_pointer()).clone())
                    .bind_rvalue()
                    .as_pointer()
                    .with_mut(Option::take),
            );
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<Vec<i8>>,), OrphanRuleMarker> for Vec<i8> {
    fn construct_from(mut p: Ptr<Vec<i8>>, __args: (RvalueRef<Vec<i8>>,)) {
        let (args,) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write(
                ((args.as_pointer()).clone())
                    .bind_rvalue()
                    .as_pointer()
                    .with_mut(|__v| std::mem::replace(__v, vec![0])),
            );
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<Const<CxxVector<i32>>>,), OrphanRuleMarker> for CxxVector<i32> {
    fn construct_from(mut p: Ptr<CxxVector<i32>>, __args: (RvalueRef<Const<CxxVector<i32>>>,)) {
        let (args,) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<CxxVector<i32>>();
            Constructor::construct(
                (__p.clone()),
                (((args.as_pointer()).clone()).bind_lvalue_const(),),
            );
            __p
        });
    }
}
pub fn __cpp2rust_init_globals() {}
