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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Node {
    pub value: i32,
    pub children: CxxVector<Node>,
}
impl Node {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Node>>) {
        (&raw mut (*this).value).write((*_a0).value);
        Constructor::construct(
            (&raw mut (*this).children),
            ((&(*_a0).children).bind_lvalue_const(),),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, mut _a0: RvalueRef<Node>) {
        (&raw mut (*this).value).write((*_a0).value);
        Constructor::construct(
            (&raw mut (*this).children),
            ((&mut (*_a0).children).bind_rvalue(),),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).value).write(0);
        Constructor::construct((&raw mut (*this).children), ());
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Even {
    pub next: CxxVector<Odd>,
}
impl Even {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Even>>) {
        Constructor::construct(
            (&raw mut (*this).next),
            ((&(*_a0).next).bind_lvalue_const(),),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, mut _a0: RvalueRef<Even>) {
        Constructor::construct((&raw mut (*this).next), ((&mut (*_a0).next).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).next), ());
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Odd {
    pub copies: i32,
    pub next: CxxVector<Even>,
}
impl Odd {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).copies).write(0);
        Constructor::construct((&raw mut (*this).next), ());
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Odd>>) {
        (&raw mut (*this).copies).write((((*o).copies) + (1)));
        Constructor::construct((&raw mut (*this).next), ((&(*o).next).bind_lvalue_const(),));
    }
}
pub unsafe fn sum_0(node: LvalueRef<Const<Node>>) -> i32 {
    let mut result: i32 = (*node).value;
    {
        object!(__begin1, (RandomAccessIterator<Node>), |__begin1| {
            (__begin1).write(CxxVector::begin_const(
                (&(*node).children).bind_lvalue_const(),
            ))
        });
        object!(__end1, (RandomAccessIterator<Node>), |__end1| (__end1)
            .write(CxxVector::end_const(
                (&(*node).children).bind_lvalue_const()
            )));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let child: LvalueRef<Const<Node>> = <LvalueRef<Const<Node>>>::bind(
                &(*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *const Node)),
            );
            result += sum_0((child).bind_lvalue_const());
        }
    }
    return result;
}
pub unsafe fn recursive_types_1() {
    object!(child, Node::constructor_1());
    child.value = 2;
    {
        temporary!(__tmp_0: Node = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut child.children).bind_lvalue(),
            (temporary!(__tmp_0, Node::constructor_1(&raw mut __tmp_0))).bind_rvalue(),
        )
    };
    (*((CxxVector::element((&mut child.children).bind_lvalue(), (0_usize))).as_ptr()
        as *mut Node))
        .value = 5;
    object!(root, Node::constructor_1());
    CxxVector::push_back(
        (&mut root.children).bind_lvalue(),
        (&mut child).bind_lvalue_const(),
    );
    CxxVector::push_back(
        (&mut root.children).bind_lvalue(),
        (&mut child).bind_lvalue_const(),
    );
    object!(
        copy,
        Node::constructor_2(<LvalueRef<Const<Node>>>::bind(&root))
    );
    (*((CxxVector::element(
        (&mut (*((CxxVector::element((&mut copy.children).bind_lvalue(), (1_usize))).as_ptr()
            as *mut Node))
            .children)
            .bind_lvalue(),
        (0_usize),
    ))
    .as_ptr() as *mut Node))
        .value = 10;
    assert!(
        (((sum_0(<LvalueRef<Const<Node>>>::bind(&root),)) == (14))
            && ((sum_0(<LvalueRef<Const<Node>>>::bind(&copy),)) == (19)))
    );
    object!(even, Even::constructor_1());
    {
        temporary!(__tmp_1: Odd = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut even.next).bind_lvalue(),
            (temporary!(__tmp_1, Odd::constructor_1(&raw mut __tmp_1))).bind_rvalue(),
        )
    };
    assert!(
        (((*((CxxVector::element((&mut even.next).bind_lvalue(), (0_usize))).as_ptr()
            as *mut Odd))
            .copies)
            == (1))
    );
    object!(
        other,
        Even::constructor_2(<LvalueRef<Const<Even>>>::bind(&even))
    );
    assert!(
        ((((*((CxxVector::element((&mut other.next).bind_lvalue(), (0_usize))).as_ptr()
            as *mut Odd))
            .copies)
            == (2))
            && (((*((CxxVector::element((&mut even.next).bind_lvalue(), (0_usize))).as_ptr()
                as *mut Odd))
                .copies)
                == (1)))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(
        v1,
        (CxxVector<CxxVector<i32>>),
        |v1| Constructor::construct((v1), ())
    );
    object!(v2, (CxxVector<i32>), |v2| Constructor::construct(
        (v2),
        ((&mut (CxxInitializerList::new(
            (&mut ([1,]))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<i32>(),
            1
        )))
            .bind_parameter_object(),)
    ));
    CxxVector::push_back((&mut v1).bind_lvalue(), (&mut v2).bind_lvalue_const());
    assert!(
        ((CxxVector::at(
            ((CxxVector::back((&mut v1).bind_lvalue())).as_ptr() as *mut CxxVector<i32>)
                .bind_lvalue(),
            (0_usize)
        )
        .read())
            == (1))
    );
    recursive_types_1();
    return 0;
}
impl IsNothrowMoveConstructible for Node {
    type Type = TrueType;
}
impl IsCopyConstructible for Node {
    type Type = TrueType;
}
impl IsNothrowMoveConstructible for Odd {
    type Type = FalseType;
}
impl IsCopyConstructible for Odd {
    type Type = TrueType;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Node {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        Node::constructor_2(__return, (args.as_ptr() as *const Self).bind_lvalue_const());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Odd {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        Odd::constructor_2(__return, (args.as_ptr() as *const Self).bind_lvalue_const());
    }
}
impl IsNothrowMoveConstructible for Even {
    type Type = TrueType;
}
impl IsCopyConstructible for Even {
    type Type = TrueType;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Even {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        Even::constructor_2(__return, (args.as_ptr() as *const Self).bind_lvalue_const());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Node {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (mut args,) = __args;
        Node::constructor_3(__return, (args.as_ptr() as *mut Self).bind_rvalue());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Odd {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (mut args,) = __args;
        Odd::constructor_2(__return, (args.as_ptr() as *mut Self).bind_lvalue_const());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Even {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (mut args,) = __args;
        Even::constructor_3(__return, (args.as_ptr() as *mut Self).bind_rvalue());
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
