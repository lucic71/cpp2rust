extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    let source: Value<CxxPair<Option<Value<i32>>, i32>> = Rc::new(RefCell::new(CxxPair {
        first: ((Ptr::alloc(1)).to_owned_opt()),
        second: (2),
    }));
    let _dtor_source = DestroyGuard::new(&source);
    object!(target, (CxxPair<Option<Value<i32>>, i32>), |target| {
        Constructor::construct((target.clone()), ((source.as_pointer()).bind_rvalue(),))
    });
    assert!(((({ ((*target.borrow()).first).as_pointer() }).read()) == 1));
    assert!(({ (*target.borrow()).second } == 2));
    assert!(({ ((*source.borrow()).first).is_none() }));
    assert!(({ (*source.borrow()).second } == 2));
}
pub fn test_1() {
    let owner: Value<Option<Value<i32>>> = Rc::new(RefCell::new((Ptr::alloc(3)).to_owned_opt()));
    let _dtor_owner = DestroyGuard::new(&owner);
    let moved: Value<CxxPair<Option<Value<i32>>, i32>> = Rc::new(RefCell::new(CxxPair {
        first: ({ (*owner.borrow_mut()).take() }),
        second: (1),
    }));
    let _dtor_moved = DestroyGuard::new(&moved);
    assert!((({ (*owner.borrow()).as_pointer() }).is_null()));
    assert!(((({ ((*moved.borrow()).first).as_pointer() }).read()) == 3));
    assert!(({ (*moved.borrow()).second } == 1));
    let text: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_text = DestroyGuard::new(&text);
    let moved_text: Value<CxxPair<Vec<i8>, i32>> = Rc::new(RefCell::new(CxxPair {
        first: ({ (*text.borrow_mut()).take_chars() }),
        second: (2),
    }));
    let _dtor_moved_text = DestroyGuard::new(&moved_text);
    assert!(
        ({
            (Ptr::<i8>::from_string_literal(b"abc")).with_c_str(|__s| {
                ((*moved_text.borrow()).first)
                    [..((*moved_text.borrow()).first).len().saturating_sub(1)]
                    == *__s
            })
        })
    );
    object!(mut values, (CxxVector<i32>), |values| CxxVector::construct(
        (values),
        ((2_usize), (7))
    ));
    let copied: Value<CxxPair<CxxVector<i32>, i32>> = Rc::new(RefCell::new(CxxPair {
        first: ((values).clone()),
        second: (3),
    }));
    let _dtor_copied = DestroyGuard::new(&copied);
    assert!(((values).size() == 2_usize));
    assert!(
        ({
            (((*copied.borrow()).first).size() == 2_usize)
                && ((({ ((*copied.borrow()).first).element((1_usize)) }).read()) == 7)
        })
    );
    let referent: Value<i32> = Rc::new(RefCell::new(5));
    let bound: Value<CxxPair<LvalueRef<Const<i32>>, i8>> = Rc::new(RefCell::new(CxxPair {
        first: (referent.as_pointer()).bind_lvalue_const(),
        second: ('c' as i8),
    }));
    (*referent.borrow_mut()) = 6;
    assert!((({ (*bound.borrow()).first.clone() }.const_cast().read()) == 6));
    assert!(
        ({ ({ (*bound.borrow()).first.clone() }.const_cast()).clone() } == {
            (referent.as_pointer())
        })
    );
    assert!((({ (*bound.borrow()).second } as i32) == (('c' as i8) as i32)));
}
pub fn test_2() {
    let source: Value<CxxPair<i32, Option<Value<i32>>>> = Rc::new(RefCell::new(CxxPair {
        first: (0),
        second: ((Ptr::alloc(81)).to_owned_opt()),
    }));
    let _dtor_source = DestroyGuard::new(&source);
    let mut original: Ptr<i32> = ({ ((*source.borrow()).second).as_pointer() });
    object!(converted, (CxxPair<i64, Option<Value<i32>>>), |converted| {
        Constructor::construct((converted.clone()), ((source.as_pointer()).bind_rvalue(),))
    });
    assert!(({ (*converted.borrow()).first } == 0_i64));
    assert!(({ ({ ((*converted.borrow()).second).as_pointer() }) } == { (original).clone() }));
    assert!(((({ ((*converted.borrow()).second).as_pointer() }).read()) == 81));
    assert!((({ ((*source.borrow()).second).as_pointer() }).is_null()));
}
pub fn test_3() {
    let source: Value<CxxPair<i32, Option<Value<i32>>>> = Rc::new(RefCell::new(CxxPair {
        first: (4),
        second: ((Ptr::alloc(9)).to_owned_opt()),
    }));
    let _dtor_source = DestroyGuard::new(&source);
    let mut original: Ptr<i32> = ({ ((*source.borrow()).second).as_pointer() });
    let target: Value<CxxPair<i64, Option<Value<i32>>>> = Rc::new(RefCell::new(CxxPair {
        first: 0_i64,
        second: None,
    }));
    let _dtor_target = DestroyGuard::new(&target);
    AssignableFrom::assign_from(
        (target.as_pointer()).bind_lvalue(),
        (source.as_pointer()).bind_rvalue(),
    )
    .as_pointer();
    assert!(({ (*target.borrow()).first } == 4_i64));
    assert!(({ ({ ((*target.borrow()).second).as_pointer() }) } == { (original).clone() }));
    assert!(((({ ((*target.borrow()).second).as_pointer() }).read()) == 9));
    assert!((({ ((*source.borrow()).second).as_pointer() }).is_null()));
}
pub fn test_4() {
    let a: Value<CxxPair<i32, i32>> = Rc::new(RefCell::new(CxxPair {
        first: (1),
        second: (2),
    }));
    let b: Value<CxxPair<i32, i32>> = Rc::new(RefCell::new(CxxPair {
        first: (1),
        second: (3),
    }));
    let c: Value<CxxPair<i32, i32>> = Rc::new(RefCell::new(CxxPair {
        first: (2),
        second: (0),
    }));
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
    let to_x: Value<CxxPair<LvalueRef<i32>, i32>> = Rc::new(RefCell::new(CxxPair {
        first: (x.as_pointer()).bind_lvalue(),
        second: (0),
    }));
    let to_y: Value<CxxPair<LvalueRef<i32>, i32>> = Rc::new(RefCell::new(CxxPair {
        first: (y.as_pointer()).bind_lvalue(),
        second: (5),
    }));
    CopyAssignable::copy_assign(
        (to_x.as_pointer()).bind_lvalue(),
        (to_y.as_pointer()).bind_lvalue_const(),
    )
    .as_pointer();
    assert!(({ ((*x.borrow()) == 2) }));
    assert!(
        ({ ({ (*to_x.borrow()).first.clone() }.as_pointer()).clone() } == { (x.as_pointer()) })
    );
    assert!(({ (*to_x.borrow()).second } == 5));
    (*y.borrow_mut()) = 9;
    assert!((({ (*to_x.borrow()).first.clone() }.as_pointer().read()) == 2));
    let u: Value<i32> = Rc::new(RefCell::new(1));
    let v: Value<i32> = Rc::new(RefCell::new(2));
    let at_u: Value<CxxPair<Ptr<i32>, i32>> = Rc::new(RefCell::new(CxxPair {
        first: (u.as_pointer()),
        second: (0),
    }));
    let at_v: Value<CxxPair<Ptr<i32>, i32>> = Rc::new(RefCell::new(CxxPair {
        first: (v.as_pointer()),
        second: (5),
    }));
    CopyAssignable::copy_assign(
        (at_u.as_pointer()).bind_lvalue(),
        (at_v.as_pointer()).bind_lvalue_const(),
    )
    .as_pointer();
    assert!(({ ((*u.borrow()) == 1) }));
    assert!(({ { (*at_u.borrow()).first.clone() } } == { (v.as_pointer()) }));
}
pub fn test_6() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let y: Value<i32> = Rc::new(RefCell::new(2));
    let to_x: Value<CxxPair<LvalueRef<i32>, i32>> = Rc::new(RefCell::new(CxxPair {
        first: (x.as_pointer()).bind_lvalue(),
        second: (0),
    }));
    let to_y: Value<CxxPair<LvalueRef<i32>, i32>> = Rc::new(RefCell::new(CxxPair {
        first: (y.as_pointer()).bind_lvalue(),
        second: (5),
    }));
    MoveAssignable::move_assign(
        (to_x.as_pointer()).bind_lvalue(),
        (to_y.as_pointer()).bind_rvalue(),
    )
    .as_pointer();
    assert!(({ ((*x.borrow()) == 2) }));
    assert!(({ ((*y.borrow()) == 2) }));
    assert!(
        ({ ({ (*to_x.borrow()).first.clone() }.as_pointer()).clone() } == { (x.as_pointer()) })
    );
}
pub fn test_7() {
    let x: Value<i32> = Rc::new(RefCell::new(4));
    let y: Value<i32> = Rc::new(RefCell::new(4));
    let to_x: Value<CxxPair<LvalueRef<i32>, i32>> = Rc::new(RefCell::new(CxxPair {
        first: (x.as_pointer()).bind_lvalue(),
        second: (0),
    }));
    let to_y: Value<CxxPair<LvalueRef<i32>, i32>> = Rc::new(RefCell::new(CxxPair {
        first: (y.as_pointer()).bind_lvalue(),
        second: (0),
    }));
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
    let to_x: Value<CxxPair<LvalueRef<i32>, i32>> = Rc::new(RefCell::new(CxxPair {
        first: (x.as_pointer()).bind_lvalue(),
        second: (0),
    }));
    TupleElement::<0>::element(&(to_x.as_pointer()).bind_lvalue().as_pointer())
        .with(|__r| __r.as_pointer())
        .write(7);
    assert!(({ ((*x.borrow()) == 7) }));
    TupleElement::<1>::element(&(to_x.as_pointer()).bind_lvalue().as_pointer()).write(3);
    assert!(({ (*to_x.borrow()).second } == 3));
}
pub fn test_9() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let read_only: Value<CxxPair<LvalueRef<Const<i32>>, i32>> = Rc::new(RefCell::new(CxxPair {
        first: (x.as_pointer()).bind_lvalue_const(),
        second: (0),
    }));
    (*x.borrow_mut()) = 5;
    assert!((({ (*read_only.borrow()).first.clone() }.const_cast().read()) == 5));
    assert!(
        ({ ({ (*read_only.borrow()).first.clone() }.const_cast()).clone() } == {
            (x.as_pointer())
        })
    );
}
pub fn test_10() {
    let x: Value<i32> = Rc::new(RefCell::new(2));
    let owned: Value<CxxPair<RvalueRef<i32>, i32>> = Rc::new(RefCell::new(CxxPair {
        first: (x.as_pointer()).bind_rvalue(),
        second: (0),
    }));
    { (*owned.borrow()).first.clone() }.as_pointer().write(7);
    assert!(({ ((*x.borrow()) == 7) }));
    assert!(
        ({ ({ (*owned.borrow()).first.clone() }.as_pointer()).clone() } == { (x.as_pointer()) })
    );
    let a: Value<i32> = Rc::new(RefCell::new(1));
    let b: Value<i32> = Rc::new(RefCell::new(2));
    let to_a: Value<CxxPair<RvalueRef<i32>, i32>> = Rc::new(RefCell::new(CxxPair {
        first: (a.as_pointer()).bind_rvalue(),
        second: (0),
    }));
    let to_b: Value<CxxPair<RvalueRef<i32>, i32>> = Rc::new(RefCell::new(CxxPair {
        first: (b.as_pointer()).bind_rvalue(),
        second: (0),
    }));
    MoveAssignable::move_assign(
        (to_a.as_pointer()).bind_lvalue(),
        (to_b.as_pointer()).bind_rvalue(),
    )
    .as_pointer();
    assert!(({ ((*a.borrow()) == 2) }));
    assert!(
        ({ ({ (*to_a.borrow()).first.clone() }.as_pointer()).clone() } == { (a.as_pointer()) })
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
pub fn __cpp2rust_init_globals() {}
