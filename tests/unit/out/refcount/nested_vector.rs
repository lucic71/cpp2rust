extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct Node {
    #[offset(0)]
    pub value: i32,
    #[offset(8)]
    #[byte_size(24)]
    pub children: CxxVector<Node>,
}
impl Node {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Node>>) {
        field!(this, value).write(_a0.with(|__s| __s.value));
        Constructor::construct(
            (field_ptr!(this, children)),
            ((field_ptr!(_a0.as_pointer(), children)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Node>) {
        field!(this, value).write({ (*_a0.upgrade().deref()).value });
        Constructor::construct(
            (field_ptr!(this, children)),
            ((field_ptr!(_a0.as_pointer(), children)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, value).write(0);
        Constructor::construct((field_ptr!(this, children)), ());
    }
}
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Even {
    #[offset(0)]
    #[byte_size(24)]
    pub next: CxxVector<Odd>,
}
impl Even {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Even>>) {
        Constructor::construct(
            (field_ptr!(this, next)),
            ((field_ptr!(_a0.as_pointer(), next)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Even>) {
        Constructor::construct(
            (field_ptr!(this, next)),
            ((field_ptr!(_a0.as_pointer(), next)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Constructor::construct((field_ptr!(this, next)), ());
    }
}
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(32)]
pub struct Odd {
    #[offset(0)]
    pub copies: i32,
    #[offset(8)]
    #[byte_size(24)]
    pub next: CxxVector<Even>,
}
impl Odd {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, copies).write(0);
        Constructor::construct((field_ptr!(this, next)), ());
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Odd>>) {
        field!(this, copies).write((o.with(|__s| __s.copies) + 1));
        Constructor::construct(
            (field_ptr!(this, next)),
            ((field_ptr!(o.as_pointer(), next)).bind_lvalue_const(),),
        );
    }
}
pub fn sum_0(node: LvalueRef<Const<Node>>) -> i32 {
    let mut result: i32 = node.with(|__s| __s.value);
    {
        object!(__begin1, (RandomAccessIterator<Node>), |__begin1| {
            (__begin1.clone()).write(CxxVector::begin_const(
                (field_ptr!(node.as_pointer(), children)).bind_lvalue_const(),
            ))
        });
        object!(__end1, (RandomAccessIterator<Node>), |__end1| (__end1
            .clone())
        .write(CxxVector::end_const(
            (field_ptr!(node.as_pointer(), children)).bind_lvalue_const()
        )));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let child: LvalueRef<Const<Node>> =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const())).clone())
                    .bind_lvalue_const();
            result += ({ sum_0(((child).clone()).bind_lvalue_const()) });
        }
    }
    return result;
}
pub fn recursive_types_1() {
    object!(child, Node::constructor_1());
    (*child.borrow_mut()).value = 2;
    {
        temporary!(__tmp_0: Value<Node > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (field_ptr!(child.as_pointer(), children)).bind_lvalue(),
            (temporary!(__tmp_0, Node::constructor_1(__tmp_0.as_pointer()))).bind_rvalue(),
        )
    };
    field!(
        (CxxVector::element(
            (field_ptr!(child.as_pointer(), children)).bind_lvalue(),
            (0_usize)
        ))
        .as_pointer(),
        value
    )
    .write(5);
    object!(root, Node::constructor_1());
    CxxVector::push_back(
        (field_ptr!(root.as_pointer(), children)).bind_lvalue(),
        (child.as_pointer()).bind_lvalue_const(),
    );
    CxxVector::push_back(
        (field_ptr!(root.as_pointer(), children)).bind_lvalue(),
        (child.as_pointer()).bind_lvalue_const(),
    );
    object!(
        copy,
        Node::constructor_2(<LvalueRef<Const<Node>>>::bind(root.as_pointer()))
    );
    field!(
        (CxxVector::element(
            (field_ptr!(
                (CxxVector::element(
                    (field_ptr!(copy.as_pointer(), children)).bind_lvalue(),
                    (1_usize)
                ))
                .as_pointer(),
                children
            ))
            .bind_lvalue(),
            (0_usize)
        ))
        .as_pointer(),
        value
    )
    .write(10);
    assert!(
        ((({ sum_0(<LvalueRef<Const<Node>>>::bind(root.as_pointer()),) }) == 14)
            && (({ sum_0(<LvalueRef<Const<Node>>>::bind(copy.as_pointer()),) }) == 19))
    );
    object!(even, Even::constructor_1());
    {
        temporary!(__tmp_1: Value<Odd > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (field_ptr!(even.as_pointer(), next)).bind_lvalue(),
            (temporary!(__tmp_1, Odd::constructor_1(__tmp_1.as_pointer()))).bind_rvalue(),
        )
    };
    assert!(
        ((CxxVector::element(
            (field_ptr!(even.as_pointer(), next)).bind_lvalue(),
            (0_usize)
        ))
        .as_pointer()
        .with(|__s| __s.copies)
            == 1)
    );
    object!(
        other,
        Even::constructor_2(<LvalueRef<Const<Even>>>::bind(even.as_pointer()))
    );
    assert!(
        (((CxxVector::element(
            (field_ptr!(other.as_pointer(), next)).bind_lvalue(),
            (0_usize)
        ))
        .as_pointer()
        .with(|__s| __s.copies)
            == 2)
            && ((CxxVector::element(
                (field_ptr!(even.as_pointer(), next)).bind_lvalue(),
                (0_usize)
            ))
            .as_pointer()
            .with(|__s| __s.copies)
                == 1))
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        v1,
        (CxxVector<CxxVector<i32>>),
        |v1| Constructor::construct((v1.clone()), ())
    );
    object!(v2, (CxxVector<i32>), |v2| Constructor::construct(
        (v2.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            decay_copy(
                ((Rc::new(RefCell::new(Box::<[_]>::from([1,])))).as_pointer()).bind_lvalue_const()
            ),
            1
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    CxxVector::push_back(
        (v1.as_pointer()).bind_lvalue(),
        (v2.as_pointer()).bind_lvalue_const(),
    );
    assert!(
        ((CxxVector::at(
            ((CxxVector::back((v1.as_pointer()).bind_lvalue())).as_pointer()).bind_lvalue(),
            (0_usize)
        )
        .read())
            == 1)
    );
    ({ recursive_types_1() });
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
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        Node::constructor_2(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_lvalue_const(),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Odd {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        Odd::constructor_2(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_lvalue_const(),
        );
    }
}
impl IsNothrowMoveConstructible for Even {
    type Type = TrueType;
}
impl IsCopyConstructible for Even {
    type Type = TrueType;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Even {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        Even::constructor_2(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_lvalue_const(),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for Node {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        Node::constructor_3(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_rvalue(),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for Odd {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        Odd::constructor_2(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_lvalue_const(),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for Even {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        Even::constructor_3(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_rvalue(),
        );
    }
}
pub fn __cpp2rust_init_globals() {}
