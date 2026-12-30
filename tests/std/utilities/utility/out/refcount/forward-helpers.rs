extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    let value: Value<i32> = Rc::new(RefCell::new(1));
    let mut forwarded: i32 = ((((value.as_pointer()).bind_lvalue()).as_pointer())
        .bind_rvalue()
        .read());
    assert!((forwarded == 1));
    let lvalue: LvalueRef<i32> = (((value.as_pointer()).bind_lvalue()).clone()).bind_lvalue();
    lvalue.write(2);
    assert!(({ ((*value.borrow()) == 2) }));
}
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct p6_forward_like_Movable {
    #[offset(0)]
    pub value: i32,
}
impl p6_forward_like_Movable {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<p6_forward_like_Movable>>) {
        field!(this, value).write(other.with(|__s| __s.value));
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<p6_forward_like_Movable>) {
        field!(this, value).write(other.with(|__s| __s.value));
        field!(other, value).write(0);
    }
}
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct p6_forward_like_Holder {
    #[offset(0)]
    #[byte_size(4)]
    pub member: p6_forward_like_Movable,
}
impl p6_forward_like_Holder {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<p6_forward_like_Holder>>) {
        p6_forward_like_Movable::constructor_2(
            field_ptr!(this, member),
            <LvalueRef<Const<p6_forward_like_Movable>>>::bind(field_ptr!(_a0.as_pointer(), member)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<p6_forward_like_Holder>) {
        p6_forward_like_Movable::constructor_3(
            field_ptr!(this, member),
            <RvalueRef<p6_forward_like_Movable>>::bind(field_ptr!(_a0.as_pointer(), member)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        p6_forward_like_Movable::constructor_1(field_ptr!(this, member), 1);
    }
}
pub fn take_1(__return: Ptr<p6_forward_like_Movable>, self_: LvalueRef<p6_forward_like_Holder>) {
    p6_forward_like_Movable::constructor_2(
        __return.clone(),
        (((field_ptr!(self_.as_pointer(), member)).bind_lvalue()).clone()).bind_lvalue_const(),
    );
    return;
}
pub fn take_2(__return: Ptr<p6_forward_like_Movable>, self_: RvalueRef<p6_forward_like_Holder>) {
    p6_forward_like_Movable::constructor_3(
        __return.clone(),
        (((field_ptr!(self_.as_pointer(), member)).bind_lvalue()).clone()).bind_rvalue(),
    );
    return;
}
pub fn test_3() {
    object!(holder, p6_forward_like_Holder::constructor_1());
    object!(copied, (p6_forward_like_Movable), |copied| ({
        take_1(
            copied.clone(),
            <LvalueRef<p6_forward_like_Holder>>::bind(holder.as_pointer()),
        )
    }));
    assert!((({ (*copied.borrow()).value } == 1) && ({ (*holder.borrow()).member.value } == 1)));
    object!(moved, (p6_forward_like_Movable), |moved| ({
        take_2(
            moved.clone(),
            (((holder.as_pointer()).bind_lvalue()).clone()).bind_rvalue(),
        )
    }));
    assert!((({ (*moved.borrow()).value } == 1) && ({ (*holder.borrow()).member.value } == 0)));
}
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct p9_move_Movable {
    #[offset(0)]
    pub value: i32,
}
impl p9_move_Movable {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
    }
    pub fn constructor_2(this: Ptr<Self>, other: RvalueRef<p9_move_Movable>) {
        field!(this, value).write(other.with(|__s| __s.value));
        field!(other, value).write(0);
    }
}
pub fn test_4() {
    let number: Value<i32> = Rc::new(RefCell::new(1));
    let mut moved: i32 = ((number.as_pointer()).bind_lvalue().read());
    assert!(({ (moved == 1) && ((*number.borrow()) == 1) }));
    let target: Value<i32> = Rc::new(RefCell::new(2));
    let pointer: Value<Ptr<i32>> = Rc::new(RefCell::new((target.as_pointer())));
    let mut moved_pointer: Ptr<i32> = ((pointer.as_pointer()).bind_lvalue().read());
    assert!(
        ({
            ({ (moved_pointer).clone() } == { (target.as_pointer()) })
                && ({ (*pointer.borrow()).clone() } == { (target.as_pointer()) })
        })
    );
    object!(source, p9_move_Movable::constructor_1(3));
    object!(
        destination,
        p9_move_Movable::constructor_2(
            (((source.as_pointer()).bind_lvalue()).clone()).bind_rvalue()
        )
    );
    assert!((({ (*destination.borrow()).value } == 3) && ({ (*source.borrow()).value } == 0)));
    object!(strings, (CxxVector<Vec<i8>>), |strings| {
        Constructor::construct((strings.clone()), ())
    });
    object!(text, (Vec<i8>), |text| {
        let mut __bytes =
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"text").bind_lvalue_const()))
                .to_c_bytes();
        __bytes.push(0);
        (text.clone()).write(__bytes)
    });
    CxxVector::push_back_rvalue(
        (strings.as_pointer()).bind_lvalue(),
        (((text.as_pointer()).bind_lvalue()).as_pointer()).bind_rvalue(),
    );
    assert!(
        (((CxxVector::element((strings.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"text").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
    );
}
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(12)]
pub struct p10_forward_in_template_A {
    #[offset(0)]
    pub value: i32,
    #[offset(4)]
    pub copies: i32,
    #[offset(8)]
    pub moves: i32,
}
impl p10_forward_in_template_A {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
        field!(this, copies).write(0);
        field!(this, moves).write(0);
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<p10_forward_in_template_A>>) {
        field!(this, value).write(other.with(|__s| __s.value));
        field!(this, copies).write((other.with(|__s| __s.copies) + 1));
        field!(this, moves).write(0);
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<p10_forward_in_template_A>) {
        field!(this, value).write(other.with(|__s| __s.value));
        field!(this, copies).write(0);
        field!(this, moves).write((other.with(|__s| __s.moves) + 1));
        field!(other, value).write(0);
    }
}
pub fn make_5(
    __return: Ptr<p10_forward_in_template_A>,
    source: LvalueRef<p10_forward_in_template_A>,
) {
    p10_forward_in_template_A::constructor_2(
        __return.clone(),
        ((((source.as_pointer()).clone()).bind_lvalue()).clone()).bind_lvalue_const(),
    );
    return;
}
pub fn make_6(
    __return: Ptr<p10_forward_in_template_A>,
    source: RvalueRef<p10_forward_in_template_A>,
) {
    p10_forward_in_template_A::constructor_3(
        __return.clone(),
        ((((source.as_pointer()).clone()).bind_lvalue()).clone()).bind_rvalue(),
    );
    return;
}
pub fn test_7() {
    object!(a, p10_forward_in_template_A::constructor_1(1));
    object!(copied, (p10_forward_in_template_A), |copied| ({
        make_5(
            copied.clone(),
            <LvalueRef<p10_forward_in_template_A>>::bind(a.as_pointer()),
        )
    }));
    assert!(
        ((({ (*copied.borrow()).value } == 1) && ({ (*copied.borrow()).copies } == 1))
            && ({ (*copied.borrow()).moves } == 0))
    );
    assert!(({ (*a.borrow()).value } == 1));
    object!(moved, (p10_forward_in_template_A), |moved| ({
        make_6(
            moved.clone(),
            (((a.as_pointer()).bind_lvalue()).clone()).bind_rvalue(),
        )
    }));
    assert!(
        ((({ (*moved.borrow()).value } == 1) && ({ (*moved.borrow()).copies } == 0))
            && ({ (*moved.borrow()).moves } == 1))
    );
    assert!(({ (*a.borrow()).value } == 0));
}
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct p11_move_if_noexcept_NoexceptMove {
    #[offset(0)]
    pub value: i32,
}
impl p11_move_if_noexcept_NoexceptMove {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<p11_move_if_noexcept_NoexceptMove>>,
    ) {
        field!(this, value).write(other.with(|__s| __s.value));
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<p11_move_if_noexcept_NoexceptMove>) {
        field!(this, value).write(other.with(|__s| __s.value));
        field!(other, value).write(0);
    }
}
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct p11_move_if_noexcept_ThrowingMove {
    #[offset(0)]
    pub value: i32,
}
impl p11_move_if_noexcept_ThrowingMove {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<p11_move_if_noexcept_ThrowingMove>>,
    ) {
        field!(this, value).write(other.with(|__s| __s.value));
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<p11_move_if_noexcept_ThrowingMove>) {
        field!(this, value).write(other.with(|__s| __s.value));
        field!(other, value).write(0);
    }
}
pub fn test_8() {
    object!(
        moved_from,
        p11_move_if_noexcept_NoexceptMove::constructor_1(1)
    );
    object!(
        moved,
        p11_move_if_noexcept_NoexceptMove::constructor_3(
            ((move_if_noexcept((moved_from.as_pointer()).bind_lvalue())).clone()).bind_rvalue()
        )
    );
    assert!((({ (*moved.borrow()).value } == 1) && ({ (*moved_from.borrow()).value } == 0)));
    object!(
        copied_from,
        p11_move_if_noexcept_ThrowingMove::constructor_1(2)
    );
    object!(
        copied,
        p11_move_if_noexcept_ThrowingMove::constructor_2(
            ((move_if_noexcept((copied_from.as_pointer()).bind_lvalue())).clone())
                .bind_lvalue_const()
        )
    );
    assert!((({ (*copied.borrow()).value } == 2) && ({ (*copied_from.borrow()).value } == 2)));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_3() });
    ({ test_4() });
    ({ test_7() });
    ({ test_8() });
    return 0;
}
impl IsNothrowMoveConstructible for p11_move_if_noexcept_NoexceptMove {
    type Type = TrueType;
}
impl IsCopyConstructible for p11_move_if_noexcept_NoexceptMove {
    type Type = TrueType;
}
impl IsNothrowMoveConstructible for p11_move_if_noexcept_ThrowingMove {
    type Type = FalseType;
}
impl IsCopyConstructible for p11_move_if_noexcept_ThrowingMove {
    type Type = TrueType;
}
pub fn __cpp2rust_init_globals() {}
