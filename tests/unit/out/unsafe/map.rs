#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn foo_0(mut x: u32) {
    x = (x).wrapping_add(1_u32);
}
pub unsafe fn bar_1(mut x: LvalueRef<u32>) {
    (*x) = (*x).wrapping_add(1_u32);
}
pub unsafe fn inc_2(mut x: LvalueRef<i32>) {
    (*x).postfix_inc();
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
impl Point {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut x: i32, mut y: i32) {
        (&raw mut (*this).x).write(x);
        (&raw mut (*this).y).write(y);
    }
}
impl Default for Point {
    fn default() -> Self {
        unsafe { Point { x: 0, y: 0 } }
    }
}
pub unsafe fn map_scalar_keys_3() {
    object!(m, (Map<i32, CxxPair<i32, i32>>), |m| (m).write(Map::new()));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (5)) {
            'for_body: {
                (*(((*(&mut m).bind_lvalue().as_ptr())
                    .subscript(&*(&mut i).bind_lvalue_const().as_const_ptr(), || 0_i32))
                .as_ptr() as *mut i32)) = ((i) * (i));
            }
            i.prefix_inc();
        }
    }
    let mut key: i32 = 3;
    {
        temporary!(__tmp_1: BidirectionalIterator<CxxPair<i32, i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_0: *mut CxxPair<i32, i32> = ZeroInitialization::zero_init());
        assert!(
            (((((*(&mut m).bind_lvalue().as_ptr())
                .subscript(&*(&mut key).bind_lvalue_const().as_const_ptr(), || 0_i32)
                .read())
                == (9))
                && (({
                    let __entry = (*(&mut m).bind_lvalue().as_ptr())
                        .get(&*(&mut key).bind_lvalue_const().as_const_ptr())
                        .expect("out of range!");
                    (&raw mut (*__entry).second).bind_lvalue()
                }
                .read())
                    == (9)))
                && (((*(*temporary!(
                    __tmp_0,
                    (&raw mut __tmp_0).write(
                        Indirection::indirection(
                            (temporary!(
                                __tmp_1,
                                (&raw mut __tmp_1).write(
                                    (*(&mut m).bind_lvalue().as_ptr())
                                        .find(&*(&mut key).bind_lvalue_const().as_const_ptr())
                                )
                            ))
                            .bind_lvalue_const()
                        )
                        .as_ptr()
                    )
                )))
                .second)
                    == (9)))
        )
    };
    {
        temporary!(__tmp_2: BidirectionalIterator<CxxPair<i32, i32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: BidirectionalIterator<CxxPair<i32, i32>> = ZeroInitialization::zero_init());
        assert!(
            ((((*(&mut m).bind_lvalue().as_ptr())
                .erase_key(&*(&mut key).bind_lvalue_const().as_const_ptr()))
                == (1_usize))
                && (Cpp17EqualityComparable::is_equal(
                    (temporary!(
                        __tmp_2,
                        (&raw mut __tmp_2).write(
                            (*(&mut m).bind_lvalue().as_ptr())
                                .find(&*(&mut key).bind_lvalue_const().as_const_ptr())
                        )
                    ))
                    .bind_lvalue_const(),
                    (temporary!(
                        __tmp_3,
                        (&raw mut __tmp_3).write((*(&mut m).bind_lvalue().as_ptr()).end())
                    ))
                    .bind_lvalue_const()
                )))
        )
    };
    (*(((*(&mut m).bind_lvalue().as_ptr()).subscript(
        &*(((*(&mut m).bind_lvalue().as_ptr())
            .subscript_move((&mut (2)).bind_rvalue().as_ptr(), || 0_i32))
        .as_ptr() as *mut i32)
            .bind_lvalue_const()
            .as_const_ptr(),
        || 0_i32,
    ))
    .as_ptr() as *mut i32)) = 77;
    (*(((*(&mut m).bind_lvalue().as_ptr())
        .subscript(&*(&mut key).bind_lvalue_const().as_const_ptr(), || 0_i32))
    .as_ptr() as *mut i32))
        .postfix_inc();
    {
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        assert!(
            ((((*(&mut m).bind_lvalue().as_ptr())
                .subscript_move((&mut (4)).bind_rvalue().as_ptr(), || 0_i32)
                .read())
                == (77))
                && ((*{
                    temporary!(__tmp_4 = 3);
                    (({
                        let __entry = (*(&mut m).bind_lvalue().as_ptr())
                            .get(&*(&mut __tmp_4).bind_lvalue_const().as_const_ptr())
                            .expect("out of range!");
                        (&raw mut (*__entry).second).bind_lvalue()
                    })
                    .as_ptr() as *mut i32)
                }) == (1)))
        )
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(m, (Map<i16, CxxPair<i16, u32>>), |m| (m).write(Map::new()));
    (*(((*(&mut m).bind_lvalue().as_ptr())
        .subscript_move((&mut (0_i16)).bind_rvalue().as_ptr(), || 0_u32))
    .as_ptr() as *mut u32)) = 1_u32;
    (*(((*(&mut m).bind_lvalue().as_ptr())
        .subscript_move((&mut (1_i16)).bind_rvalue().as_ptr(), || 0_u32))
    .as_ptr() as *mut u32)) = 2_u32;
    (*(((*(&mut m).bind_lvalue().as_ptr())
        .subscript_move((&mut (2_i16)).bind_rvalue().as_ptr(), || 0_u32))
    .as_ptr() as *mut u32)) = 3_u32;
    assert!((((*(&mut m).bind_lvalue_const().as_const_ptr()).len()) == (3_usize)));
    assert!(
        (((*(&mut m).bind_lvalue().as_ptr())
            .subscript_move((&mut (0_i16)).bind_rvalue().as_ptr(), || 0_u32)
            .read())
            == (1_u32))
    );
    assert!(
        (((*(&mut m).bind_lvalue().as_ptr())
            .subscript_move((&mut (1_i16)).bind_rvalue().as_ptr(), || 0_u32)
            .read())
            == (2_u32))
    );
    assert!(
        (((*(&mut m).bind_lvalue().as_ptr())
            .subscript_move((&mut (2_i16)).bind_rvalue().as_ptr(), || 0_u32)
            .read())
            == (3_u32))
    );
    let mut x: i32 = 4;
    (*(((*(&mut m).bind_lvalue().as_ptr())
        .subscript_move((&mut (1_i16)).bind_rvalue().as_ptr(), || 0_u32))
    .as_ptr() as *mut u32)) = (x as u32);
    assert!((((*(&mut m).bind_lvalue_const().as_const_ptr()).len()) == (3_usize)));
    assert!(
        (((*(&mut m).bind_lvalue().as_ptr())
            .subscript_move((&mut (0_i16)).bind_rvalue().as_ptr(), || 0_u32)
            .read())
            == (1_u32))
    );
    assert!(
        (((*(&mut m).bind_lvalue().as_ptr())
            .subscript_move((&mut (1_i16)).bind_rvalue().as_ptr(), || 0_u32)
            .read())
            == (4_u32))
    );
    assert!(
        (((*(&mut m).bind_lvalue().as_ptr())
            .subscript_move((&mut (2_i16)).bind_rvalue().as_ptr(), || 0_u32)
            .read())
            == (3_u32))
    );
    foo_0(
        ((*(&mut m).bind_lvalue().as_ptr())
            .subscript_move((&mut (0_i16)).bind_rvalue().as_ptr(), || 0_u32)
            .read()),
    );
    assert!(
        (((*(&mut m).bind_lvalue().as_ptr())
            .subscript_move((&mut (0_i16)).bind_rvalue().as_ptr(), || 0_u32)
            .read())
            == (1_u32))
    );
    bar_1(<LvalueRef<u32>>::bind(
        &mut (*(((*(&mut m).bind_lvalue().as_ptr())
            .subscript_move((&mut (2_i16)).bind_rvalue().as_ptr(), || 0_u32))
        .as_ptr() as *mut u32)),
    ));
    assert!(
        (((*(&mut m).bind_lvalue().as_ptr())
            .subscript_move((&mut (2_i16)).bind_rvalue().as_ptr(), || 0_u32)
            .read())
            == (4_u32))
    );
    (*(((*(&mut m).bind_lvalue().as_ptr())
        .subscript_move((&mut (0_i16)).bind_rvalue().as_ptr(), || 0_u32))
    .as_ptr() as *mut u32)) = ((*(&mut m).bind_lvalue().as_ptr())
        .subscript_move((&mut (0_i16)).bind_rvalue().as_ptr(), || 0_u32)
        .read())
    .wrapping_add(
        ((*(&mut m).bind_lvalue().as_ptr())
            .subscript_move((&mut (2_i16)).bind_rvalue().as_ptr(), || 0_u32)
            .read()),
    );
    assert!(
        (((*(&mut m).bind_lvalue().as_ptr())
            .subscript_move((&mut (0_i16)).bind_rvalue().as_ptr(), || 0_u32)
            .read())
            == (5_u32))
    );
    object!(end, (BidirectionalIterator<CxxPair<i16, u32>>), |end| (end)
        .write((*(&mut m).bind_lvalue().as_ptr()).end()));
    object!(it, (BidirectionalIterator<CxxPair<i16, u32>>), |it| (it)
        .write(
            (*(&mut m).bind_lvalue().as_ptr())
                .find(&*(&mut (1_i16)).bind_lvalue_const().as_const_ptr())
        ));
    object!(
        const_it,
        (BidirectionalIterator<CxxPair<i16, u32>>),
        |const_it| {
            temporary!(__tmp_5: BidirectionalIterator<CxxPair<i16, u32>> = ZeroInitialization::zero_init());
            Constructor::construct(
                (const_it),
                ((temporary!(
                    __tmp_5,
                    (&raw mut __tmp_5).write(
                        (*(&mut m).bind_lvalue().as_ptr())
                            .find(&*(&mut (10_i16)).bind_lvalue_const().as_const_ptr())
                    )
                ))
                .bind_lvalue_const(),),
            )
        }
    );
    let mut x1: u32 = {
        temporary!(__tmp_6: *mut CxxPair<i16, u32> = ZeroInitialization::zero_init());
        if Cpp17EqualityComparable::is_equal(
            (&mut it).bind_lvalue_const(),
            (&mut end).bind_lvalue_const(),
        ) {
            0_u32
        } else {
            (*(*temporary!(
                __tmp_6,
                (&raw mut __tmp_6)
                    .write(Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr())
            )))
            .second
        }
    };
    assert!(((x1) == (4_u32)));
    let mut x2: u32 = {
        temporary!(__tmp_8: *const CxxPair<i16, u32> = ZeroInitialization::zero_init());
        if {
            temporary!(__tmp_7: BidirectionalIterator<CxxPair<i16, u32>> = ZeroInitialization::zero_init());
            Cpp17EqualityComparable::is_equal(
                (&mut const_it).bind_lvalue_const(),
                (temporary!(
                    __tmp_7,
                    Constructor::construct((&raw mut __tmp_7), ((&mut end).bind_lvalue_const(),))
                ))
                .bind_lvalue_const(),
            )
        } {
            0_u32
        } else {
            (*(*temporary!(
                __tmp_8,
                (&raw mut __tmp_8)
                    .write(Indirection::indirection((&mut const_it).bind_lvalue_const()).as_ptr())
            )))
            .second
        }
    };
    assert!(((x2) == (0_u32)));
    let mut x3: u32 = {
        temporary!(__tmp_10: *mut CxxPair<i16, u32> = ZeroInitialization::zero_init());
        if {
            temporary!(__tmp_9: BidirectionalIterator<CxxPair<i16, u32>> = ZeroInitialization::zero_init());
            Cpp17EqualityComparable::is_equal(
                (&mut it).bind_lvalue_const(),
                (temporary!(
                    __tmp_9,
                    (&raw mut __tmp_9).write((*(&mut m).bind_lvalue().as_ptr()).end())
                ))
                .bind_lvalue_const(),
            )
        } {
            0_u32
        } else {
            (*(*temporary!(
                __tmp_10,
                (&raw mut __tmp_10)
                    .write(Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr())
            )))
            .second
        }
    };
    assert!(((x3) == (4_u32)));
    let mut x4: u32 = {
        temporary!(__tmp_13: *const CxxPair<i16, u32> = ZeroInitialization::zero_init());
        if {
            temporary!(__tmp_12: BidirectionalIterator<CxxPair<i16, u32>> = ZeroInitialization::zero_init());
            temporary!(__tmp_11: BidirectionalIterator<CxxPair<i16, u32>> = ZeroInitialization::zero_init());
            Cpp17EqualityComparable::is_equal(
                (&mut const_it).bind_lvalue_const(),
                (temporary!(
                    __tmp_11,
                    Constructor::construct(
                        (&raw mut __tmp_11),
                        ((temporary!(
                            __tmp_12,
                            (&raw mut __tmp_12).write((*(&mut m).bind_lvalue().as_ptr()).end())
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_lvalue_const(),
            )
        } {
            0_u32
        } else {
            (*(*temporary!(
                __tmp_13,
                (&raw mut __tmp_13)
                    .write(Indirection::indirection((&mut const_it).bind_lvalue_const()).as_ptr())
            )))
            .second
        }
    };
    assert!(((x4) == (0_u32)));
    (*(((*(&mut m).bind_lvalue().as_ptr())
        .subscript_move((&mut (4_i16)).bind_rvalue().as_ptr(), || 0_u32))
    .as_ptr() as *mut u32)) = 5_u32;
    object!(it4, (BidirectionalIterator<CxxPair<i16, u32>>), |it4| (it4)
        .write(
            (*(&mut m).bind_lvalue().as_ptr())
                .find(&*(&mut (4_i16)).bind_lvalue_const().as_const_ptr())
        ));
    let mut p: *mut u32 = {
        temporary!(__tmp_14: *mut CxxPair<i16, u32> = ZeroInitialization::zero_init());
        (&mut (*(*temporary!(
            __tmp_14,
            (&raw mut __tmp_14)
                .write(Indirection::indirection((&mut it4).bind_lvalue_const()).as_ptr())
        )))
        .second as *mut u32)
    };
    let mut x5: u32 = (*p);
    assert!(
        (((*(&mut m).bind_lvalue().as_ptr())
            .subscript_move((&mut (4_i16)).bind_rvalue().as_ptr(), || 0_u32)
            .read())
            == (5_u32))
    );
    {
        temporary!(__tmp_15: *mut CxxPair<i16, u32> = ZeroInitialization::zero_init());
        assert!(
            (((*(*temporary!(
                __tmp_15,
                (&raw mut __tmp_15)
                    .write(Indirection::indirection((&mut it4).bind_lvalue_const()).as_ptr())
            )))
            .second)
                == (5_u32))
        )
    };
    assert!(((*p) == (5_u32)));
    assert!(((x5) == (5_u32)));
    (*p).prefix_inc();
    assert!(
        (((*(&mut m).bind_lvalue().as_ptr())
            .subscript_move((&mut (4_i16)).bind_rvalue().as_ptr(), || 0_u32)
            .read())
            == (6_u32))
    );
    {
        temporary!(__tmp_16: *mut CxxPair<i16, u32> = ZeroInitialization::zero_init());
        assert!(
            (((*(*temporary!(
                __tmp_16,
                (&raw mut __tmp_16)
                    .write(Indirection::indirection((&mut it4).bind_lvalue_const()).as_ptr())
            )))
            .second)
                == (6_u32))
        )
    };
    assert!(((*p) == (6_u32)));
    assert!(((x5) == (5_u32)));
    object!(
        const_it4,
        (BidirectionalIterator<CxxPair<i16, u32>>),
        |const_it4| {
            temporary!(__tmp_17: BidirectionalIterator<CxxPair<i16, u32>> = ZeroInitialization::zero_init());
            Constructor::construct(
                (const_it4),
                ((temporary!(
                    __tmp_17,
                    (&raw mut __tmp_17).write(
                        (*(&mut m).bind_lvalue().as_ptr())
                            .find(&*(&mut (4_i16)).bind_lvalue_const().as_const_ptr())
                    )
                ))
                .bind_lvalue_const(),),
            )
        }
    );
    assert!(
        (((*((Indirection::indirection((&mut const_it4).bind_lvalue_const())).as_ptr()
            as *const CxxPair<i16, u32>))
            .second)
            == (6_u32))
    );
    let mut r: LvalueRef<Map<i16, CxxPair<i16, u32>>> =
        <LvalueRef<Map<i16, CxxPair<i16, u32>>>>::bind(&mut m);
    assert!(
        (((*(r.as_ptr() as *mut Map<i16, CxxPair<i16, u32>>)
            .bind_lvalue_const()
            .as_const_ptr())
        .len())
            == (4_usize))
    );
    {
        temporary!(__tmp_18: BidirectionalIterator<CxxPair<i16, u32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_19: BidirectionalIterator<CxxPair<i16, u32>> = ZeroInitialization::zero_init());
        assert!(
            (NotEqualComparable::is_not_equal(
                (temporary!(
                    __tmp_18,
                    (&raw mut __tmp_18).write(
                        (*(&mut m).bind_lvalue().as_ptr())
                            .find(&*(&mut (4_i16)).bind_lvalue_const().as_const_ptr())
                    )
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_19,
                    (&raw mut __tmp_19).write((*(&mut m).bind_lvalue().as_ptr()).end())
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_20: BidirectionalIterator<CxxPair<i16, u32>> = ZeroInitialization::zero_init());
        {
            let mut __v: BidirectionalIterator<CxxPair<i16, u32>> = ZeroInitialization::zero_init();
            (&raw mut __v).write(
                (*(r.as_ptr() as *mut Map<i16, CxxPair<i16, u32>>)
                    .bind_lvalue()
                    .as_ptr())
                .erase(
                    &*(temporary!(
                        __tmp_20,
                        Constructor::construct(
                            (&raw mut __tmp_20),
                            ((&mut it4).bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object()
                    .as_ptr(),
                ),
            );
        }
    };
    assert!(
        (((*(r.as_ptr() as *mut Map<i16, CxxPair<i16, u32>>)
            .bind_lvalue_const()
            .as_const_ptr())
        .len())
            == (3_usize))
    );
    {
        temporary!(__tmp_21: BidirectionalIterator<CxxPair<i16, u32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_22: BidirectionalIterator<CxxPair<i16, u32>> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_21,
                    (&raw mut __tmp_21).write(
                        (*(&mut m).bind_lvalue().as_ptr())
                            .find(&*(&mut (4_i16)).bind_lvalue_const().as_const_ptr())
                    )
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_22,
                    (&raw mut __tmp_22).write((*(&mut m).bind_lvalue().as_ptr()).end())
                ))
                .bind_lvalue_const()
            ))
        )
    };
    (*(((*(&mut m).bind_lvalue().as_ptr())
        .subscript_move((&mut (7_i16)).bind_rvalue().as_ptr(), || 0_u32))
    .as_ptr() as *mut u32)) = 7_u32;
    (*(((*(&mut m).bind_lvalue().as_ptr())
        .subscript_move((&mut (8_i16)).bind_rvalue().as_ptr(), || 0_u32))
    .as_ptr() as *mut u32)) = 8_u32;
    (*(((*(&mut m).bind_lvalue().as_ptr())
        .subscript_move((&mut (9_i16)).bind_rvalue().as_ptr(), || 0_u32))
    .as_ptr() as *mut u32)) = 9_u32;
    assert!(
        (((*(r.as_ptr() as *mut Map<i16, CxxPair<i16, u32>>)
            .bind_lvalue_const()
            .as_const_ptr())
        .len())
            == (6_usize))
    );
    assert!(
        (((*(&mut m).bind_lvalue().as_ptr())
            .erase_key(&*(&mut (10_i16)).bind_lvalue_const().as_const_ptr()))
            == (0_usize))
    );
    let mut key9: i32 = 9;
    assert!(
        (((*(&mut m).bind_lvalue().as_ptr())
            .erase_key(&*(&mut (key9 as i16)).bind_lvalue_const().as_const_ptr()))
            == (1_usize))
    );
    assert!(
        (((*(r.as_ptr() as *mut Map<i16, CxxPair<i16, u32>>)
            .bind_lvalue_const()
            .as_const_ptr())
        .len())
            == (5_usize))
    );
    object!(cit, (BidirectionalIterator<CxxPair<i16, u32>>), |cit| {
        temporary!(__tmp_23: BidirectionalIterator<CxxPair<i16, u32>> = ZeroInitialization::zero_init());
        Constructor::construct(
            (cit),
            ((temporary!(
                __tmp_23,
                (&raw mut __tmp_23).write(
                    (*(&mut m).bind_lvalue().as_ptr())
                        .find(&*(&mut (7_i16)).bind_lvalue_const().as_const_ptr())
                )
            ))
            .bind_lvalue_const(),),
        )
    });
    object!(next, (BidirectionalIterator<CxxPair<i16, u32>>), |next| {
        temporary!(__tmp_24: BidirectionalIterator<CxxPair<i16, u32>> = ZeroInitialization::zero_init());
        (next).write(
            (*(&mut m).bind_lvalue().as_ptr()).erase(
                &*(temporary!(
                    __tmp_24,
                    Constructor::construct((&raw mut __tmp_24), ((&mut cit).bind_lvalue_const(),))
                ))
                .bind_parameter_object()
                .as_ptr(),
            ),
        )
    });
    {
        temporary!(__tmp_25: BidirectionalIterator<CxxPair<i16, u32>> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (&mut next).bind_lvalue_const(),
                (temporary!(
                    __tmp_25,
                    (&raw mut __tmp_25).write(
                        (*(&mut m).bind_lvalue().as_ptr())
                            .find(&*(&mut (8_i16)).bind_lvalue_const().as_const_ptr())
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_27: BidirectionalIterator<CxxPair<i16, u32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_26: BidirectionalIterator<CxxPair<i16, u32>> = ZeroInitialization::zero_init());
        MoveAssignable::move_assign(
            (&mut next).bind_lvalue(),
            (temporary!(
                __tmp_26,
                (&raw mut __tmp_26).write(
                    (*(&mut m).bind_lvalue().as_ptr()).erase(
                        &*(temporary!(
                            __tmp_27,
                            Constructor::construct(
                                (&raw mut __tmp_27),
                                ((&mut next).bind_lvalue_const(),)
                            )
                        ))
                        .bind_parameter_object()
                        .as_ptr()
                    )
                )
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_28: BidirectionalIterator<CxxPair<i16, u32>> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (&mut next).bind_lvalue_const(),
                (temporary!(
                    __tmp_28,
                    (&raw mut __tmp_28).write((*(&mut m).bind_lvalue().as_ptr()).end())
                ))
                .bind_lvalue_const()
            ))
        )
    };
    assert!(
        (((*(r.as_ptr() as *mut Map<i16, CxxPair<i16, u32>>)
            .bind_lvalue_const()
            .as_const_ptr())
        .len())
            == (3_usize))
    );
    {
        temporary!(__tmp_29: BidirectionalIterator<CxxPair<i16, u32>> = ZeroInitialization::zero_init());
        temporary!(__tmp_30: BidirectionalIterator<CxxPair<i16, u32>> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_29,
                    (&raw mut __tmp_29).write(
                        (*(&mut m).bind_lvalue().as_ptr())
                            .find(&*(&mut (8_i16)).bind_lvalue_const().as_const_ptr())
                    )
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_30,
                    (&raw mut __tmp_30).write((*(&mut m).bind_lvalue().as_ptr()).end())
                ))
                .bind_lvalue_const()
            ))
        )
    };
    object!(
        other_map,
        (Map<CxxPair<i32, i64>, CxxPair<CxxPair<i32, i64>, f64>>),
        |other_map| (other_map).write(Map::new())
    );
    assert!((((*(&mut other_map).bind_lvalue_const().as_const_ptr()).len()) == (0_usize)));
    object!(key0, (CxxPair<i32, i64>), |key0| {
        <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(key0)).first, 1);
        <i64 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(key0)).second, (1 as i64))
    });
    let mut value: f64 = 2_f64;
    (*(((*(&mut other_map).bind_lvalue().as_ptr())
        .subscript(&*(&mut key0).bind_lvalue_const().as_const_ptr(), || 0_f64))
    .as_ptr() as *mut f64)) = value;
    value = ((*(&mut other_map).bind_lvalue().as_ptr())
        .subscript(&*(&mut key0).bind_lvalue_const().as_const_ptr(), || 0_f64)
        .read());
    assert!((((*(&mut other_map).bind_lvalue_const().as_const_ptr()).len()) == (1_usize)));
    assert!(
        (((*(&mut other_map).bind_lvalue().as_ptr())
            .subscript(&*(&mut key0).bind_lvalue_const().as_const_ptr(), || 0_f64)
            .read())
            == (value))
    );
    assert!((((*(&mut m).bind_lvalue_const().as_const_ptr()).len()) == (3_usize)));
    let mut k: i32 = 0;
    {
        temporary!(__tmp_31: i16 = ZeroInitialization::zero_init());
        assert!(
            ((*{
                temporary!(__tmp_31 = (k as i16));
                (({
                    let __entry = (*(&mut m).bind_lvalue().as_ptr())
                        .get(&*(&mut __tmp_31).bind_lvalue_const().as_const_ptr())
                        .expect("out of range!");
                    (&raw mut (*__entry).second).bind_lvalue()
                })
                .as_ptr() as *mut u32)
            }) == (5_u32))
        )
    };
    k.prefix_inc();
    {
        temporary!(__tmp_32: i16 = ZeroInitialization::zero_init());
        assert!(
            ((*{
                temporary!(__tmp_32 = (k as i16));
                (({
                    let __entry = (*(&mut m).bind_lvalue().as_ptr())
                        .get(&*(&mut __tmp_32).bind_lvalue_const().as_const_ptr())
                        .expect("out of range!");
                    (&raw mut (*__entry).second).bind_lvalue()
                })
                .as_ptr() as *mut u32)
            }) == (4_u32))
        )
    };
    k.prefix_inc();
    {
        temporary!(__tmp_33: i16 = ZeroInitialization::zero_init());
        assert!(
            ((*{
                temporary!(__tmp_33 = (k as i16));
                (({
                    let __entry = (*(&mut m).bind_lvalue().as_ptr())
                        .get(&*(&mut __tmp_33).bind_lvalue_const().as_const_ptr())
                        .expect("out of range!");
                    (&raw mut (*__entry).second).bind_lvalue()
                })
                .as_ptr() as *mut u32)
            }) == (4_u32))
        )
    };
    object!(m2, (Map<i32, CxxPair<i32, bool>>), |m2| (m2)
        .write(Map::new()));
    assert!((((*(&mut m2).bind_lvalue_const().as_const_ptr()).len()) == (0_usize)));
    object!(indexes, (CxxVector<i32>), |indexes| Constructor::construct(
        (indexes),
        ()
    ));
    {
        let mut i: u32 = 60_u32;
        'loop_: while ((i) > (30_u32)) {
            'for_body: {
                CxxVector::push_back_rvalue(
                    (&mut indexes).bind_lvalue(),
                    (&mut (i as i32)).bind_rvalue(),
                );
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 100_u32;
        'loop_: while ((i) > (60_u32)) {
            'for_body: {
                CxxVector::push_back_rvalue(
                    (&mut indexes).bind_lvalue(),
                    (&mut (i as i32)).bind_rvalue(),
                );
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 30_u32;
        'loop_: while ((i) > (0_u32)) {
            'for_body: {
                CxxVector::push_back_rvalue(
                    (&mut indexes).bind_lvalue(),
                    (&mut (i as i32)).bind_rvalue(),
                );
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (CxxVector::size((&mut indexes).bind_lvalue_const()))) {
            'for_body: {
                (*(((*(&mut m2).bind_lvalue().as_ptr()).subscript(
                    &*((CxxVector::element((&mut indexes).bind_lvalue(), (i as usize))).as_ptr()
                        as *mut i32)
                        .bind_lvalue_const()
                        .as_const_ptr(),
                    || false,
                ))
                .as_ptr() as *mut bool)) = ((i).wrapping_rem(2_u32) != 0);
            }
            i.prefix_inc();
        }
    }
    assert!(
        (((*(&mut m2).bind_lvalue_const().as_const_ptr()).len())
            == (CxxVector::size((&mut indexes).bind_lvalue_const())))
    );
    let mut last: i32 = -1_i32;
    {
        object!(
            __begin1,
            (BidirectionalIterator<CxxPair<i32, bool>>),
            |__begin1| (__begin1).write((*(&mut m2).bind_lvalue().as_ptr()).begin())
        );
        object!(
            __end1,
            (BidirectionalIterator<CxxPair<i32, bool>>),
            |__end1| (__end1).write((*(&mut m2).bind_lvalue().as_ptr()).end())
        );
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut pair: LvalueRef<CxxPair<i32, bool>> = <LvalueRef<CxxPair<i32, bool>>>::bind(
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut CxxPair<i32, bool>)),
            );
            assert!((((*pair).first) > (last)));
            assert!((((*pair).second as i32) == (((*pair).first) % (2))));
            last = (*pair).first;
        }
    }
    object!(m3, (Map<i32, CxxPair<i32, i32>>), |m3| (m3)
        .write(Map::new()));
    object!(
        inserted,
        (CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>),
        |inserted| (inserted).write((*(&mut m3).bind_lvalue().as_ptr()).emplace(
            map_emplace_constructed::<CxxPair<i32, i32>, CxxAllocator<CxxPair<i32, i32>>, _, _>((
                <RvalueRef<i32>>::bind(&mut (1)),
                <RvalueRef<i32>>::bind(&mut (2)),
            ))
        ))
    );
    assert!((inserted.second as bool));
    {
        temporary!(__tmp_34: *mut CxxPair<i32, i32> = ZeroInitialization::zero_init());
        assert!(
            (((*(*temporary!(
                __tmp_34,
                (&raw mut __tmp_34).write(
                    Indirection::indirection((&mut inserted.first).bind_lvalue_const()).as_ptr()
                )
            )))
            .second)
                == (2))
        )
    };
    object!(
        not_inserted,
        (CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>),
        |not_inserted| (not_inserted).write((*(&mut m3).bind_lvalue().as_ptr()).emplace(
            map_emplace_constructed::<CxxPair<i32, i32>, CxxAllocator<CxxPair<i32, i32>>, _, _>((
                <RvalueRef<i32>>::bind(&mut (1)),
                <RvalueRef<i32>>::bind(&mut (3)),
            ))
        ))
    );
    assert!((!(not_inserted.second)));
    {
        temporary!(__tmp_35: *mut CxxPair<i32, i32> = ZeroInitialization::zero_init());
        assert!(
            (((*(*temporary!(
                __tmp_35,
                (&raw mut __tmp_35).write(
                    Indirection::indirection((&mut not_inserted.first).bind_lvalue_const())
                        .as_ptr()
                )
            )))
            .second)
                == (2))
        )
    };
    {
        temporary!(__tmp_37: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_38: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_36: CxxPair<i32, i32> = ZeroInitialization::zero_init());
        {
            let mut __v: CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool> =
                ZeroInitialization::zero_init();
            (&raw mut __v).write((*(&mut m3).bind_lvalue().as_ptr()).emplace(
                map_emplace_constructed::<CxxPair<i32, i32>, CxxAllocator<CxxPair<i32, i32>>, _, _>(
                    (<RvalueRef<CxxPair<i32, i32>>>::bind(temporary!(
                        __tmp_36,
                        {
                            temporary!(__tmp_37 = 4);
                            temporary!(__tmp_38 = 5);
                            (&raw mut __tmp_36).write(CxxPair {
                                first: move_constructed((&mut __tmp_37).bind_rvalue().as_ptr()),
                                second: move_constructed((&mut __tmp_38).bind_rvalue().as_ptr()),
                            })
                        }
                    )),),
                ),
            ));
        }
    };
    assert!((((*(&mut m3).bind_lvalue_const().as_const_ptr()).len()) == (2_usize)));
    assert!(
        (((*(&mut m3).bind_lvalue().as_ptr())
            .subscript_move((&mut (1)).bind_rvalue().as_ptr(), || 0_i32)
            .read())
            == (2))
    );
    assert!(
        (((*(&mut m3).bind_lvalue().as_ptr())
            .subscript_move((&mut (4)).bind_rvalue().as_ptr(), || 0_i32)
            .read())
            == (5))
    );
    object!(
        hinted,
        (BidirectionalIterator<CxxPair<i32, i32>>),
        |hinted| {
            temporary!(__tmp_40: BidirectionalIterator<CxxPair<i32, i32>> = ZeroInitialization::zero_init());
            temporary!(__tmp_39: BidirectionalIterator<CxxPair<i32, i32>> = ZeroInitialization::zero_init());
            temporary!(__tmp_41: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_42: i32 = ZeroInitialization::zero_init());
            {
                let _ = (temporary!(
                    __tmp_39,
                    Constructor::construct(
                        (&raw mut __tmp_39),
                        ((temporary!(
                            __tmp_40,
                            (&raw mut __tmp_40).write((*(&mut m3).bind_lvalue().as_ptr()).end())
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object();
                (hinted).write(
                    (*(&mut m3).bind_lvalue().as_ptr())
                        .emplace(map_emplace_constructed::<
                            CxxPair<i32, i32>,
                            CxxAllocator<CxxPair<i32, i32>>,
                            _,
                            _,
                        >((
                            <RvalueRef<i32>>::bind(temporary!(__tmp_41 = 6)),
                            <RvalueRef<i32>>::bind(temporary!(__tmp_42 = 7)),
                        )))
                        .first,
                )
            }
        }
    );
    {
        temporary!(__tmp_43: *mut CxxPair<i32, i32> = ZeroInitialization::zero_init());
        assert!(
            (((*(*temporary!(
                __tmp_43,
                (&raw mut __tmp_43)
                    .write(Indirection::indirection((&mut hinted).bind_lvalue_const()).as_ptr())
            )))
            .second)
                == (7))
        )
    };
    let mut key1: i32 = 1;
    object!(
        tried,
        (CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>),
        |tried| {
            let __args = 9;
            (tried).write((*(&mut m3).bind_lvalue().as_ptr()).try_emplace(
                copy_constructed((&mut key1).bind_lvalue_const().as_const_ptr()),
                || map_emplace_constructed::<i32, CxxAllocator<CxxPair<i32, i32>>, _, _>(__args),
            ))
        }
    );
    assert!((!(tried.second)));
    {
        temporary!(__tmp_44: *mut CxxPair<i32, i32> = ZeroInitialization::zero_init());
        assert!(
            (((*(*temporary!(
                __tmp_44,
                (&raw mut __tmp_44).write(
                    Indirection::indirection((&mut tried.first).bind_lvalue_const()).as_ptr()
                )
            )))
            .second)
                == (2))
        )
    };
    let mut key8: i32 = 8;
    object!(
        tried_new,
        (CxxPair<BidirectionalIterator<CxxPair<i32, i32>>, bool>),
        |tried_new| {
            let __args = 9;
            (tried_new).write((*(&mut m3).bind_lvalue().as_ptr()).try_emplace(
                copy_constructed((&mut key8).bind_lvalue_const().as_const_ptr()),
                || map_emplace_constructed::<i32, CxxAllocator<CxxPair<i32, i32>>, _, _>(__args),
            ))
        }
    );
    assert!((tried_new.second as bool));
    assert!(
        (((*(&mut m3).bind_lvalue().as_ptr())
            .subscript_move((&mut (8)).bind_rvalue().as_ptr(), || 0_i32)
            .read())
            == (9))
    );
    assert!((((*(&mut m3).bind_lvalue_const().as_const_ptr()).len()) == (4_usize)));
    object!(points, (Map<i32, CxxPair<i32, Point>>), |points| (points)
        .write(Map::new()));
    object!(
        point_new,
        (CxxPair<BidirectionalIterator<CxxPair<i32, Point>>, bool>),
        |point_new| {
            let __args = {
                let mut __v: Point = ZeroInitialization::zero_init();
                Point::constructor_2(&raw mut __v, 3, 4);
                __v
            };
            (point_new).write((*(&mut points).bind_lvalue().as_ptr()).try_emplace(
                copy_constructed((&mut key1).bind_lvalue_const().as_const_ptr()),
                || {
                    map_emplace_constructed::<Point, CxxAllocator<CxxPair<i32, Point>>, _, _>(
                        __args,
                    )
                },
            ))
        }
    );
    assert!((point_new.second as bool));
    assert!(
        (((*(((*(&mut points).bind_lvalue().as_ptr())
            .subscript_move((&mut (1)).bind_rvalue().as_ptr(), || {
                <Point>::default_constructed()
            }))
        .as_ptr() as *mut Point))
            .x)
            == (3))
    );
    assert!(
        (((*(((*(&mut points).bind_lvalue().as_ptr())
            .subscript_move((&mut (1)).bind_rvalue().as_ptr(), || {
                <Point>::default_constructed()
            }))
        .as_ptr() as *mut Point))
            .y)
            == (4))
    );
    {
        temporary!(__tmp_45: Point = ZeroInitialization::zero_init());
        {
            let mut __v: CxxPair<BidirectionalIterator<CxxPair<i32, Point>>, bool> =
                ZeroInitialization::zero_init();
            (&raw mut __v).write((*(&mut points).bind_lvalue().as_ptr()).emplace(
                map_emplace_constructed::<
                    CxxPair<i32, Point>,
                    CxxAllocator<CxxPair<i32, Point>>,
                    _,
                    _,
                >((
                    <LvalueRef<i32>>::bind(&mut key8),
                    <RvalueRef<Point>>::bind(temporary!(
                        __tmp_45,
                        Point::constructor_2(&raw mut __tmp_45, 5, 6)
                    )),
                )),
            ));
        }
    };
    assert!(
        (((*(((*(&mut points).bind_lvalue().as_ptr())
            .subscript_move((&mut (8)).bind_rvalue().as_ptr(), || {
                <Point>::default_constructed()
            }))
        .as_ptr() as *mut Point))
            .x)
            == (5))
    );
    assert!(
        (((*(((*(&mut points).bind_lvalue().as_ptr())
            .subscript_move((&mut (8)).bind_rvalue().as_ptr(), || {
                <Point>::default_constructed()
            }))
        .as_ptr() as *mut Point))
            .y)
            == (6))
    );
    assert!((((*(&mut points).bind_lvalue_const().as_const_ptr()).len()) == (2_usize)));
    object!(mi, (BidirectionalIterator<CxxPair<i32, i32>>), |mi| (mi)
        .write((*(&mut m3).bind_lvalue().as_ptr()).begin()));
    let mut mr: LvalueRef<BidirectionalIterator<CxxPair<i32, i32>>> =
        <LvalueRef<BidirectionalIterator<CxxPair<i32, i32>>>>::bind(
            &mut (*((PrefixIncrement::prefix_increment((&mut mi).bind_lvalue())).as_ptr()
                as *mut BidirectionalIterator<CxxPair<i32, i32>>)),
        );
    {
        temporary!(__tmp_46: *mut CxxPair<i32, i32> = ZeroInitialization::zero_init());
        assert!(
            (((mr.as_ptr() as *mut BidirectionalIterator<CxxPair<i32, i32>>)
                == (&mut mi as *mut BidirectionalIterator<CxxPair<i32, i32>>))
                && (((*(*temporary!(
                    __tmp_46,
                    (&raw mut __tmp_46)
                        .write(Indirection::indirection((&mut mi).bind_lvalue_const()).as_ptr())
                )))
                .first)
                    == (4)))
        )
    };
    let mut md: LvalueRef<BidirectionalIterator<CxxPair<i32, i32>>> =
        <LvalueRef<BidirectionalIterator<CxxPair<i32, i32>>>>::bind(
            &mut (*((PrefixDecrement::prefix_decrement((&mut mi).bind_lvalue())).as_ptr()
                as *mut BidirectionalIterator<CxxPair<i32, i32>>)),
        );
    {
        temporary!(__tmp_47: *mut CxxPair<i32, i32> = ZeroInitialization::zero_init());
        assert!(
            (((md.as_ptr() as *mut BidirectionalIterator<CxxPair<i32, i32>>)
                == (&mut mi as *mut BidirectionalIterator<CxxPair<i32, i32>>))
                && (((*(*temporary!(
                    __tmp_47,
                    (&raw mut __tmp_47)
                        .write(Indirection::indirection((&mut mi).bind_lvalue_const()).as_ptr())
                )))
                .first)
                    == (1)))
        )
    };
    k = 0;
    let value_0: LvalueRef<Const<u32>> = ({
        temporary!(__tmp_48: i16 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_48 = (k as i16));
            (({
                let __entry = (*(&mut m).bind_lvalue().as_ptr())
                    .get(&*(&mut __tmp_48).bind_lvalue_const().as_const_ptr())
                    .expect("out of range!");
                (&raw mut (*__entry).second).bind_lvalue()
            })
            .as_ptr() as *mut u32)
        }
    })
    .bind_lvalue_const();
    assert!(
        (((((((((*(&mut m).bind_lvalue_const().as_const_ptr()).len())
            .wrapping_add((x1 as usize)))
        .wrapping_add((x2 as usize)))
        .wrapping_add((x3 as usize)))
        .wrapping_add((x4 as usize)))
        .wrapping_add((x5 as usize)))
        .wrapping_add(((*value_0) as usize)))
            == (21_usize))
    );
    let mut pk1: i32 = 0;
    let mut pk2: i32 = 0;
    object!(
        ptr_counts,
        (Map<*mut i32, CxxPair<*mut i32, i32>>),
        |ptr_counts| (ptr_counts).write(Map::new())
    );
    let mut ptr_key: *mut i32 = (&mut pk1 as *mut i32);
    (*(((*(&mut ptr_counts).bind_lvalue().as_ptr())
        .subscript(&*(&mut ptr_key).bind_lvalue_const().as_const_ptr(), || {
            0_i32
        }))
    .as_ptr() as *mut i32)) = 1;
    ptr_key = (&mut pk2 as *mut i32);
    (*(((*(&mut ptr_counts).bind_lvalue().as_ptr())
        .subscript(&*(&mut ptr_key).bind_lvalue_const().as_const_ptr(), || {
            0_i32
        }))
    .as_ptr() as *mut i32)) = 2;
    (*(((*(&mut ptr_counts).bind_lvalue().as_ptr())
        .subscript(&*(&mut ptr_key).bind_lvalue_const().as_const_ptr(), || {
            0_i32
        }))
    .as_ptr() as *mut i32)) += 3;
    assert!((((*(&mut ptr_counts).bind_lvalue_const().as_const_ptr()).len()) == (2_usize)));
    assert!(
        (((*(&mut ptr_counts).bind_lvalue().as_ptr())
            .subscript(&*(&mut ptr_key).bind_lvalue_const().as_const_ptr(), || {
                0_i32
            })
            .read())
            == (5))
    );
    ptr_key = (&mut pk1 as *mut i32);
    assert!(
        (((*(&mut ptr_counts).bind_lvalue().as_ptr())
            .subscript(&*(&mut ptr_key).bind_lvalue_const().as_const_ptr(), || {
                0_i32
            })
            .read())
            == (1))
    );
    (*(((*(&mut ptr_counts).bind_lvalue().as_ptr())
        .subscript_move((&mut (&mut pk2 as *mut i32)).bind_rvalue().as_ptr(), || {
            0_i32
        }))
    .as_ptr() as *mut i32)) += 1;
    assert!(
        (((*(&mut ptr_counts).bind_lvalue().as_ptr())
            .subscript_move((&mut (&mut pk2 as *mut i32)).bind_rvalue().as_ptr(), || {
                0_i32
            })
            .read())
            == (6))
    );
    assert!((((pk1) == (0)) && ((pk2) == (0))));
    {
        object!(t, (Map<i64, CxxPair<i64, i32>>), |t| (t).write(Map::new()));
        (*(((*(&mut t).bind_lvalue().as_ptr())
            .subscript_move((&mut (1_i64)).bind_rvalue().as_ptr(), || 0_i32))
        .as_ptr() as *mut i32)) = 5;
        (*(((*(&mut t).bind_lvalue().as_ptr())
            .subscript_move((&mut (2_i64)).bind_rvalue().as_ptr(), || 0_i32))
        .as_ptr() as *mut i32)) += 3;
        (*(((*(&mut t).bind_lvalue().as_ptr())
            .subscript_move((&mut (3_i64)).bind_rvalue().as_ptr(), || 0_i32))
        .as_ptr() as *mut i32))
            .postfix_inc();
        let mut r: LvalueRef<i32> = <LvalueRef<i32>>::bind(
            &mut (*(((*(&mut t).bind_lvalue().as_ptr())
                .subscript_move((&mut (1_i64)).bind_rvalue().as_ptr(), || 0_i32))
            .as_ptr() as *mut i32)),
        );
        (*r) = 6;
        let mut p: *mut i32 = (&mut (*(((*(&mut t).bind_lvalue().as_ptr())
            .subscript_move((&mut (2_i64)).bind_rvalue().as_ptr(), || 0_i32))
        .as_ptr() as *mut i32)) as *mut i32);
        (*p) = 4;
        inc_2(<LvalueRef<i32>>::bind(
            &mut (*(((*(&mut t).bind_lvalue().as_ptr())
                .subscript_move((&mut (3_i64)).bind_rvalue().as_ptr(), || 0_i32))
            .as_ptr() as *mut i32)),
        ));
        swap(
            (((*(&mut t).bind_lvalue().as_ptr())
                .subscript_move((&mut (1_i64)).bind_rvalue().as_ptr(), || 0_i32))
            .as_ptr() as *mut i32)
                .bind_lvalue(),
            (((*(&mut t).bind_lvalue().as_ptr())
                .subscript_move((&mut (2_i64)).bind_rvalue().as_ptr(), || 0_i32))
            .as_ptr() as *mut i32)
                .bind_lvalue(),
        );
        let mut x: i32 = (((*(&mut t).bind_lvalue().as_ptr())
            .subscript_move((&mut (1_i64)).bind_rvalue().as_ptr(), || 0_i32)
            .read())
            + ((*(&mut t).bind_lvalue().as_ptr())
                .subscript_move((&mut (2_i64)).bind_rvalue().as_ptr(), || 0_i32)
                .read()));
        assert!(
            (((((x) == (10))
                && (((*(&mut t).bind_lvalue().as_ptr())
                    .subscript_move((&mut (1_i64)).bind_rvalue().as_ptr(), || 0_i32)
                    .read())
                    == (4)))
                && (((*(&mut t).bind_lvalue().as_ptr())
                    .subscript_move((&mut (2_i64)).bind_rvalue().as_ptr(), || 0_i32)
                    .read())
                    == (6)))
                && (((*(&mut t).bind_lvalue().as_ptr())
                    .subscript_move((&mut (3_i64)).bind_rvalue().as_ptr(), || 0_i32)
                    .read())
                    == (2)))
        );
    }
    map_scalar_keys_3();
    return 0;
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxPair<i32, i32>>,
        (RvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for CxxPair<i32, i32>
{
    unsafe fn emplace_construct(
        mut a: LvalueRef<CxxAllocator<CxxPair<i32, i32>>>,
        mut p: *mut CxxPair<i32, i32>,
        __args: (RvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (mut args_2, mut args_3) = __args;
        &({
            let __p: *mut CxxPair<i32, i32> = (p as *mut ::libc::c_void).cast();
            {
                <i32 as ConstructibleFrom<_, _>>::construct_from(
                    &raw mut (*(__p)).first,
                    (*args_2),
                );
                <i32 as ConstructibleFrom<_, _>>::construct_from(
                    &raw mut (*(__p)).second,
                    (*args_3),
                )
            };
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxPair<i32, i32>>,
        (RvalueRef<CxxPair<i32, i32>>,),
        OrphanRuleMarker,
    > for CxxPair<i32, i32>
{
    unsafe fn emplace_construct(
        mut a: LvalueRef<CxxAllocator<CxxPair<i32, i32>>>,
        mut p: *mut CxxPair<i32, i32>,
        __args: (RvalueRef<CxxPair<i32, i32>>,),
    ) {
        let (mut args,) = __args;
        &({
            let __p: *mut CxxPair<i32, i32> = (p as *mut ::libc::c_void).cast();
            Constructor::construct(
                (__p),
                ((args.as_ptr() as *mut CxxPair<i32, i32>).bind_rvalue(),),
            );
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxPair<i32, Point>>,
        (LvalueRef<i32>, RvalueRef<Point>),
        OrphanRuleMarker,
    > for CxxPair<i32, Point>
{
    unsafe fn emplace_construct(
        mut a: LvalueRef<CxxAllocator<CxxPair<i32, Point>>>,
        mut p: *mut CxxPair<i32, Point>,
        __args: (LvalueRef<i32>, RvalueRef<Point>),
    ) {
        let (mut args_2, mut args_3) = __args;
        &({
            let __p: *mut CxxPair<i32, Point> = (p as *mut ::libc::c_void).cast();
            {
                <i32 as ConstructibleFrom<_, _>>::construct_from(
                    &raw mut (*(__p)).first,
                    (*args_2),
                );
                <Point as ConstructibleFrom<_, _>>::construct_from(
                    &raw mut (*(__p)).second,
                    (*args_3),
                )
            };
            __p
        });
    }
}
impl Constructor<()> for Point {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
