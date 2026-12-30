extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(48)]
pub struct Rows {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(4, 2)]
    pub m: Box<[Box<[i32]>]>,
    #[offset(32)]
    #[byte_size(16)]
    #[array_len(2, 2)]
    pub a: Box<[Box<[i32]>]>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(48)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(48)]
    pub rows: Rows,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Empty {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct EmptyWithCtor {}
impl EmptyWithCtor {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for EmptyWithCtor {
    fn default() -> Self {
        { EmptyWithCtor {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct EmptyMember {
    #[offset(0)]
    #[byte_size(1)]
    pub e: Empty,
    #[offset(4)]
    pub x: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x: Value<i32> = Rc::new(RefCell::new(5));
    let mut p1: Ptr<i32> = (x.as_pointer());
    let mut p2: Ptr<i32> = (x.as_pointer());
    assert!(({ (p1).clone() } == { (p2).clone() }));
    let y: Value<i32> = Rc::new(RefCell::new(5));
    let mut p3: Ptr<i32> = (y.as_pointer());
    assert!(({ (p1).clone() } != { (p3).clone() }));
    let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    let mut p: Ptr<i32> = decay_copy(arr.as_pointer().bind_lvalue());
    assert!(({ (p).clone() } == { decay_copy(arr.as_pointer().bind_lvalue()) }));
    assert!(
        ({ p.offset((1) as isize) } == { (decay_copy(arr.as_pointer().bind_lvalue()).offset(1)) })
    );
    assert!(
        ({ p.offset((2) as isize) } == { (decay_copy(arr.as_pointer().bind_lvalue()).offset(2)) })
    );
    let val: Value<i32> = Rc::new(RefCell::new(42));
    let mut orig: Ptr<i32> = (val.as_pointer());
    let mut as_bytes: Ptr<u8> = orig.reinterpret_cast::<u8>();
    let mut back: Ptr<i32> = as_bytes.reinterpret_cast::<i32>();
    assert!(({ (orig).clone() } == { (back).clone() }));
    let mut arr_bytes: Ptr<u8> =
        decay_copy(arr.as_pointer().bind_lvalue()).reinterpret_cast::<u8>();
    let mut arr_back: Ptr<i32> = arr_bytes.reinterpret_cast::<i32>();
    assert!(({ (arr_back).clone() } == { decay_copy(arr.as_pointer().bind_lvalue()) }));
    assert!(
        ({ arr_back.offset((1) as isize) } == {
            (decay_copy(arr.as_pointer().bind_lvalue()).offset(1))
        })
    );
    let o: Value<Outer> = Rc::new(RefCell::new(<Outer>::default()));
    let mut r: Ptr<Rows> = (field_ptr!(o.as_pointer(), rows));
    let mut m2: Ptr<i32> = decay_copy(
        decay_copy(field_ptr!(r, m).bind_lvalue())
            .offset(2)
            .bind_lvalue(),
    );
    let mut a0: Ptr<i32> = decay_copy(
        decay_copy(field_ptr!(r, a).bind_lvalue())
            .offset(0)
            .bind_lvalue(),
    );
    assert!(({ (m2).clone() } != { (a0).clone() }));
    assert!(({ (m2).clone() } < { (a0).clone() }));
    let mut vm2: AnyPtr = (m2).to_any();
    let mut va0: AnyPtr = (a0).to_any();
    assert!(({ (vm2).clone() } != { (va0).clone() }));
    assert!(
        ({ (m2).clone() } == {
            (decay_copy(
                decay_copy(field_ptr!(r, m).bind_lvalue())
                    .offset(2)
                    .bind_lvalue(),
            )
            .offset(0))
        })
    );
    assert!(
        ({ m2.offset((1) as isize) } == {
            (decay_copy(
                decay_copy(field_ptr!(r, m).bind_lvalue())
                    .offset(2)
                    .bind_lvalue(),
            )
            .offset(1))
        })
    );
    assert!(
        ({
            decay_copy(
                decay_copy(field_ptr!(r, m).bind_lvalue())
                    .offset(3)
                    .bind_lvalue(),
            )
            .offset((2) as isize)
        } == { (a0).clone() })
    );
    let empties: Value<Box<[Empty]>> = Rc::new(RefCell::new(
        (0..3).map(|_| <Empty>::default()).collect::<Box<[Empty]>>(),
    ));
    let mut count: i32 = 0;
    {
        let mut e: Ptr<Empty> = decay_copy(empties.as_pointer().bind_lvalue());
        'loop_: while ({ (e).clone() } < {
            decay_copy(empties.as_pointer().bind_lvalue()).offset((3) as isize)
        }) {
            'for_body: {
                count.prefix_inc();
            }
            e.prefix_inc();
        }
    }
    assert!((count == 3));
    assert!(
        (decay_copy(empties.as_pointer().bind_lvalue()).offset((1) as isize)
            != decay_copy(empties.as_pointer().bind_lvalue()))
    );
    assert!(
        (((decay_copy(empties.as_pointer().bind_lvalue()).offset(2))
            - decay_copy(empties.as_pointer().bind_lvalue())) as i64
            == 2_i64)
    );
    let with_ctor: Value<Box<[EmptyWithCtor]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <EmptyWithCtor>::default())
            .collect::<Box<[EmptyWithCtor]>>(),
    ));
    assert!(
        ((decay_copy(with_ctor.as_pointer().bind_lvalue()).offset(0))
            != (decay_copy(with_ctor.as_pointer().bind_lvalue()).offset(1)))
    );
    let mut allocated: Ptr<Empty> = Ptr::alloc_array(Box::<[_]>::from([<Empty>::default(); 2]));
    assert!((allocated.offset((1) as isize) > allocated));
    allocated.delete();
    assert!(((1usize == 1_usize) && (8usize == 8_usize)));
    let mut member: EmptyMember = EmptyMember {
        e: <Empty>::default(),
        x: 5,
    };
    let mut copy: EmptyMember = member;
    assert!((copy.x == 5));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
