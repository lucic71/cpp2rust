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
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct p11_defaulted_move_constructor_is_trivial_MoveOnly {
    pub value: i32,
}
impl p11_defaulted_move_constructor_is_trivial_MoveOnly {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        mut _a0: RvalueRef<p11_defaulted_move_constructor_is_trivial_MoveOnly>,
    ) {
        (&raw mut (*this).value).write((*_a0).value);
    }
}
pub unsafe fn pass_0(
    mut object: p11_defaulted_move_constructor_is_trivial_MoveOnly,
) -> p11_defaulted_move_constructor_is_trivial_MoveOnly {
    return {
        let mut __v: p11_defaulted_move_constructor_is_trivial_MoveOnly =
            ZeroInitialization::zero_init();
        p11_defaulted_move_constructor_is_trivial_MoveOnly::constructor_3(
            &raw mut __v,
            <RvalueRef<p11_defaulted_move_constructor_is_trivial_MoveOnly>>::bind(&mut object),
        );
        __v
    };
}
pub unsafe fn test_1() {
    let mut result: p11_defaulted_move_constructor_is_trivial_MoveOnly = pass_0({
        let mut __v: p11_defaulted_move_constructor_is_trivial_MoveOnly =
            ZeroInitialization::zero_init();
        p11_defaulted_move_constructor_is_trivial_MoveOnly::constructor_1(&raw mut __v, 7);
        __v
    });
    assert!(((result.value) == (7)));
}
pub unsafe fn test_2() {
    temporary!(__tmp_0: [ i32 ; 3] = ZeroInitialization::zero_init());
    let mut source: CxxInitializerList<i32> = CxxInitializerList::new(
        (temporary!(__tmp_0 = [1, 2, 3,]))
            .bind_lvalue_const()
            .as_const_ptr()
            .cast::<i32>(),
        3,
    );
    object!(moved, (CxxInitializerList<i32>), |moved| {
        Constructor::construct(
            (moved),
            (
                (((&mut source).bind_lvalue()).as_ptr() as *mut CxxInitializerList<i32>)
                    .bind_rvalue(),
            ),
        )
    });
    assert!(((CxxInitializerList::size((&mut moved).bind_lvalue_const())) == (3_usize)));
    assert!(((CxxInitializerList::size((&mut source).bind_lvalue_const())) == (3_usize)));
}
pub static mut copies_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct p14_array_member_copied_elementwise_S {
    pub value: i32,
}
impl p14_array_member_copied_elementwise_S {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<p14_array_member_copied_elementwise_S>>,
    ) {
        (&raw mut (*this).value).write((((*other).value) + (100)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_3)).prefix_inc();
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct p14_array_member_copied_elementwise_WithArray {
    pub items: [p14_array_member_copied_elementwise_S; 2],
}
impl p14_array_member_copied_elementwise_WithArray {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<p14_array_member_copied_elementwise_WithArray>>,
    ) {
        for __tmp_1 in 0..2 {
            p14_array_member_copied_elementwise_S::constructor_2(
                &raw mut (*&raw mut (*this).items)[__tmp_1],
                <LvalueRef<Const<p14_array_member_copied_elementwise_S>>>::bind(
                    &(*_a0).items[(__tmp_1)],
                ),
            );
        }
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        mut _a0: RvalueRef<p14_array_member_copied_elementwise_WithArray>,
    ) {
        for __tmp_2 in 0..2 {
            p14_array_member_copied_elementwise_S::constructor_2(
                &raw mut (*&raw mut (*this).items)[__tmp_2],
                <LvalueRef<Const<p14_array_member_copied_elementwise_S>>>::bind(
                    &(*_a0).items[(__tmp_2)],
                ),
            );
        }
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct p14_array_member_copied_elementwise_WithGrid {
    pub grid: [[p14_array_member_copied_elementwise_S; 2]; 2],
}
impl p14_array_member_copied_elementwise_WithGrid {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<p14_array_member_copied_elementwise_WithGrid>>,
    ) {
        for __tmp_3 in 0..2 {
            for __tmp_4 in 0..2 {
                p14_array_member_copied_elementwise_S::constructor_2(
                    &raw mut (*&raw mut (*&raw mut (*this).grid)[__tmp_3])[__tmp_4],
                    <LvalueRef<Const<p14_array_member_copied_elementwise_S>>>::bind(
                        &(*_a0).grid[(__tmp_3)][(__tmp_4)],
                    ),
                );
            }
        }
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        mut _a0: RvalueRef<p14_array_member_copied_elementwise_WithGrid>,
    ) {
        for __tmp_5 in 0..2 {
            for __tmp_6 in 0..2 {
                p14_array_member_copied_elementwise_S::constructor_2(
                    &raw mut (*&raw mut (*&raw mut (*this).grid)[__tmp_5])[__tmp_6],
                    <LvalueRef<Const<p14_array_member_copied_elementwise_S>>>::bind(
                        &(*_a0).grid[(__tmp_5)][(__tmp_6)],
                    ),
                );
            }
        }
    }
}
pub unsafe fn pass_through_4(
    __return: *mut p14_array_member_copied_elementwise_WithArray,
    mut holder: ParameterObject<p14_array_member_copied_elementwise_WithArray>,
) {
    p14_array_member_copied_elementwise_WithArray::constructor_3(__return, (holder).bind_rvalue());
    return;
}
pub unsafe fn test_5() {
    object!(
        source,
        (p14_array_member_copied_elementwise_WithArray),
        |source| {
            {
                p14_array_member_copied_elementwise_S::constructor_1(
                    &raw mut (*&raw mut (*source).items)[0],
                    1,
                );
                p14_array_member_copied_elementwise_S::constructor_1(
                    &raw mut (*&raw mut (*source).items)[1],
                    2,
                );
            };
        }
    );
    object!(
        copy,
        p14_array_member_copied_elementwise_WithArray::constructor_2(<LvalueRef<
            Const<p14_array_member_copied_elementwise_WithArray>,
        >>::bind(&source))
    );
    assert!(((copy.items[(0) as usize].value) == (101)));
    assert!(((copy.items[(1) as usize].value) == (102)));
    assert!(((source.items[(0) as usize].value) == (1)));
    object!(
        grid_source,
        (p14_array_member_copied_elementwise_WithGrid),
        |grid_source| {
            {
                {
                    p14_array_member_copied_elementwise_S::constructor_1(
                        &raw mut (*&raw mut (*&raw mut (*grid_source).grid)[0])[0],
                        3,
                    );
                    p14_array_member_copied_elementwise_S::constructor_1(
                        &raw mut (*&raw mut (*&raw mut (*grid_source).grid)[0])[1],
                        4,
                    );
                };
                {
                    p14_array_member_copied_elementwise_S::constructor_1(
                        &raw mut (*&raw mut (*&raw mut (*grid_source).grid)[1])[0],
                        5,
                    );
                    p14_array_member_copied_elementwise_S::constructor_1(
                        &raw mut (*&raw mut (*&raw mut (*grid_source).grid)[1])[1],
                        6,
                    );
                };
            };
        }
    );
    object!(
        grid_copy,
        p14_array_member_copied_elementwise_WithGrid::constructor_2(<LvalueRef<
            Const<p14_array_member_copied_elementwise_WithGrid>,
        >>::bind(&grid_source))
    );
    assert!(((grid_copy.grid[(0) as usize][(1) as usize].value) == (104)));
    assert!(((grid_copy.grid[(1) as usize][(0) as usize].value) == (105)));
    {
        temporary!(__tmp_7: p14_array_member_copied_elementwise_WithArray = ZeroInitialization::zero_init());
        assert!(
            (((*temporary!(
                __tmp_7,
                p14_array_member_copied_elementwise_WithArray::constructor_2(
                    &raw mut __tmp_7,
                    <LvalueRef<Const<p14_array_member_copied_elementwise_WithArray>>>::bind(
                        &source
                    )
                )
            ))
            .items[(1) as usize]
                .value)
                == (102))
        )
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_3)) == (8)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_1();
    test_2();
    test_5();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_3);
}
