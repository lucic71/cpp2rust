#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut default_constructions_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Key {
    pub order: i32,
    pub identity: i32,
}
pub unsafe fn operator_lt_1(a: LvalueRef<Const<Key>>, b: LvalueRef<Const<Key>>) -> bool {
    let a = (a.as_ptr() as *const Key);
    let b = (b.as_ptr() as *const Key);
    return (((*a).order) < ((*b).order));
}
pub unsafe fn operator_eq_2(a: LvalueRef<Const<Key>>, b: LvalueRef<Const<Key>>) -> bool {
    let a = (a.as_ptr() as *const Key);
    let b = (b.as_ptr() as *const Key);
    return (((*a).identity) == ((*b).identity));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Mapped {
    pub value: i32,
}
impl Mapped {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).value).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0)).prefix_inc();
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut ok: bool = true;
    let distinct_a: Key = Key {
        order: 1,
        identity: 7,
    };
    let distinct_b: Key = Key {
        order: 2,
        identity: 7,
    };
    ok = ((ok as i32)
        & (({
            let _a: *const Key = &distinct_a;
            operator_eq_2(LvalueRef::bind(_a), LvalueRef::bind(&distinct_b))
        }) as i32))
        != 0;
    object!(distinct, (Map<Key, (Key, Mapped)>), |distinct| (distinct)
        .write(Map::new()));
    let a: *mut Mapped = &mut (*(((*(&mut distinct).bind_lvalue().as_ptr())
        .subscript(&*(&distinct_a).bind_lvalue_const().as_const_ptr(), || {
            <Mapped>::default_constructed()
        }))
    .as_ptr() as *mut Mapped));
    (*a).value = 11;
    object!(a_it, (BidirectionalIterator<(Key, Mapped)>), |a_it| (a_it)
        .write(
            (*(&mut distinct).bind_lvalue().as_ptr())
                .find(&*(&distinct_a).bind_lvalue_const().as_const_ptr())
        ));
    let mut a_value: *mut Mapped = {
        temporary!(__tmp_0: *mut (Key, Mapped) = ZeroInitialization::zero_init());
        (&mut (*(((&raw const (*(*temporary!(
            __tmp_0,
            (&raw mut __tmp_0)
                .write(Indirection::indirection((&mut a_it).bind_lvalue_const()).as_ptr())
        ))
        .bind_lvalue_const()
        .as_const_ptr())
        .1)
            .bind_lvalue_const())
        .as_ptr() as *mut Mapped)) as *mut Mapped)
    };
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0)) == (1))
            as i32))
        != 0;
    let b: *mut Mapped = &mut (*(((*(&mut distinct).bind_lvalue().as_ptr())
        .subscript(&*(&distinct_b).bind_lvalue_const().as_const_ptr(), || {
            <Mapped>::default_constructed()
        }))
    .as_ptr() as *mut Mapped));
    (*b).value = 22;
    object!(b_it, (BidirectionalIterator<(Key, Mapped)>), |b_it| (b_it)
        .write(
            (*(&mut distinct).bind_lvalue().as_ptr())
                .find(&*(&distinct_b).bind_lvalue_const().as_const_ptr())
        ));
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0)) == (2))
            as i32))
        != 0;
    ok = ((ok as i32)
        & ((((*(&mut distinct).bind_lvalue_const().as_const_ptr()).len()) == (2_usize)) as i32))
        != 0;
    ok = ((ok as i32) & (((a) != (b)) as i32)) != 0;
    ok = ((ok as i32) & (((((*a).value) == (11)) && (((*b).value) == (22))) as i32)) != 0;
    {
        temporary!(__tmp_1: BidirectionalIterator<(Key, Mapped)> = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & ((Cpp17EqualityComparable::is_equal(
                (&mut a_it).bind_lvalue_const(),
                (temporary!(
                    __tmp_1,
                    (&raw mut __tmp_1).write(
                        (*(&mut distinct).bind_lvalue().as_ptr())
                            .find(&*(&distinct_a).bind_lvalue_const().as_const_ptr())
                    )
                ))
                .bind_lvalue_const(),
            )) as i32))
            != 0
    };
    {
        temporary!(__tmp_2: BidirectionalIterator<(Key, Mapped)> = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & ((Cpp17EqualityComparable::is_equal(
                (&mut b_it).bind_lvalue_const(),
                (temporary!(
                    __tmp_2,
                    (&raw mut __tmp_2).write(
                        (*(&mut distinct).bind_lvalue().as_ptr())
                            .find(&*(&distinct_b).bind_lvalue_const().as_const_ptr())
                    )
                ))
                .bind_lvalue_const(),
            )) as i32))
            != 0
    };
    {
        temporary!(__tmp_3: BidirectionalIterator<(Key, Mapped)> = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & ((NotEqualComparable::is_not_equal(
                (&mut b_it).bind_lvalue_const(),
                (temporary!(
                    __tmp_3,
                    (&raw mut __tmp_3).write((*(&mut distinct).bind_lvalue().as_ptr()).end())
                ))
                .bind_lvalue_const(),
            )) as i32))
            != 0
    };
    {
        temporary!(__tmp_4: *mut (Key, Mapped) = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & (((&mut (*(((&raw const (*(*temporary!(
                __tmp_4,
                (&raw mut __tmp_4)
                    .write(Indirection::indirection((&mut a_it).bind_lvalue_const()).as_ptr())
            ))
            .bind_lvalue_const()
            .as_const_ptr())
            .1)
                .bind_lvalue_const())
            .as_ptr() as *mut Mapped)) as *mut Mapped)
                == (a_value)) as i32))
            != 0
    };
    {
        temporary!(__tmp_5: *mut (Key, Mapped) = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & ((((*(((&raw const (*(*temporary!(
                __tmp_5,
                (&raw mut __tmp_5)
                    .write(Indirection::indirection((&mut a_it).bind_lvalue_const()).as_ptr())
            ))
            .bind_lvalue_const()
            .as_const_ptr())
            .1)
                .bind_lvalue_const())
            .as_ptr() as *mut Mapped))
                .value)
                == (11)) as i32))
            != 0
    };
    ok = ((ok as i32)
        & (({
            let _a: *const Key = &distinct_a;
            operator_eq_2(LvalueRef::bind(_a), LvalueRef::bind(&distinct_b))
        }) as i32))
        != 0;
    let mut distinct_count: usize = 0_usize;
    {
        object!(
            __begin1,
            (BidirectionalIterator<(Key, Mapped)>),
            |__begin1| (__begin1).write((*(&mut distinct).bind_lvalue().as_ptr()).begin())
        );
        object!(__end1, (BidirectionalIterator<(Key, Mapped)>), |__end1| {
            (__end1).write((*(&mut distinct).bind_lvalue().as_ptr()).end())
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let entry: *const (Key, Mapped) =
                &(*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut (Key, Mapped)));
            if ((distinct_count) == (0_usize)) {
                ok = ((ok as i32)
                    & (((((*(((&raw const (*(entry).bind_lvalue_const().as_const_ptr()).0)
                        .bind_lvalue_const())
                    .as_ptr() as *const Key))
                        .order)
                        == (1))
                        && (((*(((&raw const (*(entry).bind_lvalue_const().as_const_ptr()).1)
                            .bind_lvalue_const())
                        .as_ptr() as *const Mapped))
                            .value)
                            == (11))) as i32))
                    != 0;
            } else if ((distinct_count) == (1_usize)) {
                ok = ((ok as i32)
                    & (((((*(((&raw const (*(entry).bind_lvalue_const().as_const_ptr()).0)
                        .bind_lvalue_const())
                    .as_ptr() as *const Key))
                        .order)
                        == (2))
                        && (((*(((&raw const (*(entry).bind_lvalue_const().as_const_ptr()).1)
                            .bind_lvalue_const())
                        .as_ptr() as *const Mapped))
                            .value)
                            == (22))) as i32))
                    != 0;
            }
            distinct_count.prefix_inc();
        }
    }
    ok = ((ok as i32) & (((distinct_count) == (2_usize)) as i32)) != 0;
    let equivalent_a: Key = Key {
        order: 3,
        identity: 8,
    };
    let equivalent_b: Key = Key {
        order: 3,
        identity: 9,
    };
    ok = ((ok as i32)
        & (!({
            let _a: *const Key = &equivalent_a;
            operator_eq_2(LvalueRef::bind(_a), LvalueRef::bind(&equivalent_b))
        }) as i32))
        != 0;
    object!(equivalent, (Map<Key, (Key, Mapped)>), |equivalent| {
        (equivalent).write(Map::new())
    });
    let before_equivalent: i32 =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0));
    let first: *mut Mapped = &mut (*(((*(&mut equivalent).bind_lvalue().as_ptr())
        .subscript(&*(&equivalent_a).bind_lvalue_const().as_const_ptr(), || {
            <Mapped>::default_constructed()
        }))
    .as_ptr() as *mut Mapped));
    (*first).value = 31;
    object!(
        first_it,
        (BidirectionalIterator<(Key, Mapped)>),
        |first_it| (first_it).write(
            (*(&mut equivalent).bind_lvalue().as_ptr())
                .find(&*(&equivalent_a).bind_lvalue_const().as_const_ptr())
        )
    );
    let mut first_value: *mut Mapped = {
        temporary!(__tmp_6: *mut (Key, Mapped) = ZeroInitialization::zero_init());
        (&mut (*(((&raw const (*(*temporary!(
            __tmp_6,
            (&raw mut __tmp_6)
                .write(Indirection::indirection((&mut first_it).bind_lvalue_const()).as_ptr())
        ))
        .bind_lvalue_const()
        .as_const_ptr())
        .1)
            .bind_lvalue_const())
        .as_ptr() as *mut Mapped)) as *mut Mapped)
    };
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0))
            == ((before_equivalent) + (1))) as i32))
        != 0;
    let second: *mut Mapped = &mut (*(((*(&mut equivalent).bind_lvalue().as_ptr())
        .subscript(&*(&equivalent_b).bind_lvalue_const().as_const_ptr(), || {
            <Mapped>::default_constructed()
        }))
    .as_ptr() as *mut Mapped));
    let reused: bool = ((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0))
        == ((before_equivalent) + (1)));
    ok = ((ok as i32) & (reused as i32)) != 0;
    ok = ((ok as i32)
        & ((((*(&mut equivalent).bind_lvalue_const().as_const_ptr()).len()) == (1_usize)) as i32))
        != 0;
    if reused {
        {
            temporary!(__tmp_7: BidirectionalIterator<(Key, Mapped)> = ZeroInitialization::zero_init());
            ok = ((ok as i32)
                & ((NotEqualComparable::is_not_equal(
                    (&mut first_it).bind_lvalue_const(),
                    (temporary!(
                        __tmp_7,
                        (&raw mut __tmp_7).write((*(&mut equivalent).bind_lvalue().as_ptr()).end())
                    ))
                    .bind_lvalue_const(),
                )) as i32))
                != 0
        };
        ok = ((ok as i32) & (((first) == (second)) as i32)) != 0;
        {
            temporary!(__tmp_8: BidirectionalIterator<(Key, Mapped)> = ZeroInitialization::zero_init());
            ok = ((ok as i32)
                & ((Cpp17EqualityComparable::is_equal(
                    (&mut first_it).bind_lvalue_const(),
                    (temporary!(
                        __tmp_8,
                        (&raw mut __tmp_8).write(
                            (*(&mut equivalent).bind_lvalue().as_ptr())
                                .find(&*(&equivalent_a).bind_lvalue_const().as_const_ptr())
                        )
                    ))
                    .bind_lvalue_const(),
                )) as i32))
                != 0
        };
        {
            temporary!(__tmp_9: BidirectionalIterator<(Key, Mapped)> = ZeroInitialization::zero_init());
            ok = ((ok as i32)
                & ((Cpp17EqualityComparable::is_equal(
                    (&mut first_it).bind_lvalue_const(),
                    (temporary!(
                        __tmp_9,
                        (&raw mut __tmp_9).write(
                            (*(&mut equivalent).bind_lvalue().as_ptr())
                                .find(&*(&equivalent_b).bind_lvalue_const().as_const_ptr())
                        )
                    ))
                    .bind_lvalue_const(),
                )) as i32))
                != 0
        };
        {
            temporary!(__tmp_10: *mut (Key, Mapped) = ZeroInitialization::zero_init());
            ok = ((ok as i32)
                & (((&mut (*(((&raw const (*(*temporary!(
                    __tmp_10,
                    (&raw mut __tmp_10).write(
                        Indirection::indirection((&mut first_it).bind_lvalue_const()).as_ptr()
                    )
                ))
                .bind_lvalue_const()
                .as_const_ptr())
                .1)
                    .bind_lvalue_const())
                .as_ptr() as *mut Mapped)) as *mut Mapped)
                    == (first_value)) as i32))
                != 0
        };
        {
            temporary!(__tmp_11: *mut (Key, Mapped) = ZeroInitialization::zero_init());
            ok = ((ok as i32)
                & (((((*(((&raw const (*(*temporary!(
                    __tmp_11,
                    (&raw mut __tmp_11).write(
                        Indirection::indirection((&mut first_it).bind_lvalue_const()).as_ptr()
                    )
                ))
                .bind_lvalue_const()
                .as_const_ptr())
                .1)
                    .bind_lvalue_const())
                .as_ptr() as *mut Mapped))
                    .value)
                    == (31))
                    && (((*second).value) == (31))) as i32))
                != 0
        };
        let mut equivalent_count: usize = 0_usize;
        {
            object!(
                __begin2,
                (BidirectionalIterator<(Key, Mapped)>),
                |__begin2| (__begin2).write((*(&mut equivalent).bind_lvalue().as_ptr()).begin())
            );
            object!(__end2, (BidirectionalIterator<(Key, Mapped)>), |__end2| {
                (__end2).write((*(&mut equivalent).bind_lvalue().as_ptr()).end())
            });
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let entry: *const (Key, Mapped) =
                    &(*((Indirection::indirection((&mut __begin2).bind_lvalue_const())).as_ptr()
                        as *mut (Key, Mapped)));
                ok = ((ok as i32)
                    & (((((*(((&raw const (*(entry).bind_lvalue_const().as_const_ptr()).0)
                        .bind_lvalue_const())
                    .as_ptr() as *const Key))
                        .order)
                        == (3))
                        && (((*(((&raw const (*(entry).bind_lvalue_const().as_const_ptr()).1)
                            .bind_lvalue_const())
                        .as_ptr() as *const Mapped))
                            .value)
                            == (31))) as i32))
                    != 0;
                equivalent_count.prefix_inc();
            }
        }
        ok = ((ok as i32) & (((equivalent_count) == (1_usize)) as i32)) != 0;
    }
    ok = ((ok as i32)
        & (!({
            let _a: *const Key = &equivalent_a;
            operator_eq_2(LvalueRef::bind(_a), LvalueRef::bind(&equivalent_b))
        }) as i32))
        != 0;
    let later_key: Key = Key {
        order: 4,
        identity: 10,
    };
    let later: *mut Mapped = &mut (*(((*(&mut equivalent).bind_lvalue().as_ptr())
        .subscript(&*(&later_key).bind_lvalue_const().as_const_ptr(), || {
            <Mapped>::default_constructed()
        }))
    .as_ptr() as *mut Mapped));
    (*later).value = 41;
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0))
            == ((before_equivalent) + (2))) as i32))
        != 0;
    ok = ((ok as i32)
        & ((((*(&mut equivalent).bind_lvalue_const().as_const_ptr()).len()) == (2_usize)) as i32))
        != 0;
    if reused {
        {
            temporary!(__tmp_12: BidirectionalIterator<(Key, Mapped)> = ZeroInitialization::zero_init());
            ok = ((ok as i32)
                & ((Cpp17EqualityComparable::is_equal(
                    (&mut first_it).bind_lvalue_const(),
                    (temporary!(
                        __tmp_12,
                        (&raw mut __tmp_12).write(
                            (*(&mut equivalent).bind_lvalue().as_ptr())
                                .find(&*(&equivalent_a).bind_lvalue_const().as_const_ptr())
                        )
                    ))
                    .bind_lvalue_const(),
                )) as i32))
                != 0
        };
        {
            temporary!(__tmp_13: *mut (Key, Mapped) = ZeroInitialization::zero_init());
            ok = ((ok as i32)
                & (((&mut (*(((&raw const (*(*temporary!(
                    __tmp_13,
                    (&raw mut __tmp_13).write(
                        Indirection::indirection((&mut first_it).bind_lvalue_const()).as_ptr()
                    )
                ))
                .bind_lvalue_const()
                .as_const_ptr())
                .1)
                    .bind_lvalue_const())
                .as_ptr() as *mut Mapped)) as *mut Mapped)
                    == (first_value)) as i32))
                != 0
        };
        {
            temporary!(__tmp_14: *mut (Key, Mapped) = ZeroInitialization::zero_init());
            ok = ((ok as i32)
                & ((((*(((&raw const (*(*temporary!(
                    __tmp_14,
                    (&raw mut __tmp_14).write(
                        Indirection::indirection((&mut first_it).bind_lvalue_const()).as_ptr()
                    )
                ))
                .bind_lvalue_const()
                .as_const_ptr())
                .1)
                    .bind_lvalue_const())
                .as_ptr() as *mut Mapped))
                    .value)
                    == (31)) as i32))
                != 0
        };
    }
    let matching_a: Key = Key {
        order: 5,
        identity: 5,
    };
    let matching_b: Key = Key {
        order: 5,
        identity: 5,
    };
    let matching_c: Key = Key {
        order: 6,
        identity: 6,
    };
    let before_matching: i32 =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0));
    object!(matching, (Map<Key, (Key, Mapped)>), |matching| (matching)
        .write(Map::new()));
    let matched: *mut Mapped = &mut (*(((*(&mut matching).bind_lvalue().as_ptr())
        .subscript(&*(&matching_a).bind_lvalue_const().as_const_ptr(), || {
            <Mapped>::default_constructed()
        }))
    .as_ptr() as *mut Mapped));
    (*matched).value = 51;
    object!(
        matched_it,
        (BidirectionalIterator<(Key, Mapped)>),
        |matched_it| (matched_it).write(
            (*(&mut matching).bind_lvalue().as_ptr())
                .find(&*(&matching_a).bind_lvalue_const().as_const_ptr())
        )
    );
    let mut matched_value: *mut Mapped = {
        temporary!(__tmp_15: *mut (Key, Mapped) = ZeroInitialization::zero_init());
        (&mut (*(((&raw const (*(*temporary!(
            __tmp_15,
            (&raw mut __tmp_15)
                .write(Indirection::indirection((&mut matched_it).bind_lvalue_const()).as_ptr())
        ))
        .bind_lvalue_const()
        .as_const_ptr())
        .1)
            .bind_lvalue_const())
        .as_ptr() as *mut Mapped)) as *mut Mapped)
    };
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0))
            == ((before_matching) + (1))) as i32))
        != 0;
    let matched_again: *mut Mapped = &mut (*(((*(&mut matching).bind_lvalue().as_ptr())
        .subscript(&*(&matching_b).bind_lvalue_const().as_const_ptr(), || {
            <Mapped>::default_constructed()
        }))
    .as_ptr() as *mut Mapped));
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0))
            == ((before_matching) + (1))) as i32))
        != 0;
    ok = ((ok as i32)
        & ((((*(&mut matching).bind_lvalue_const().as_const_ptr()).len()) == (1_usize)) as i32))
        != 0;
    ok = ((ok as i32) & (((matched) == (matched_again)) as i32)) != 0;
    {
        temporary!(__tmp_16: BidirectionalIterator<(Key, Mapped)> = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & ((Cpp17EqualityComparable::is_equal(
                (&mut matched_it).bind_lvalue_const(),
                (temporary!(
                    __tmp_16,
                    (&raw mut __tmp_16).write(
                        (*(&mut matching).bind_lvalue().as_ptr())
                            .find(&*(&matching_b).bind_lvalue_const().as_const_ptr())
                    )
                ))
                .bind_lvalue_const(),
            )) as i32))
            != 0
    };
    {
        temporary!(__tmp_17: *mut (Key, Mapped) = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & (((&mut (*(((&raw const (*(*temporary!(
                __tmp_17,
                (&raw mut __tmp_17).write(
                    Indirection::indirection((&mut matched_it).bind_lvalue_const()).as_ptr()
                )
            ))
            .bind_lvalue_const()
            .as_const_ptr())
            .1)
                .bind_lvalue_const())
            .as_ptr() as *mut Mapped)) as *mut Mapped)
                == (matched_value)) as i32))
            != 0
    };
    {
        temporary!(__tmp_18: *mut (Key, Mapped) = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & ((((*(((&raw const (*(*temporary!(
                __tmp_18,
                (&raw mut __tmp_18).write(
                    Indirection::indirection((&mut matched_it).bind_lvalue_const()).as_ptr()
                )
            ))
            .bind_lvalue_const()
            .as_const_ptr())
            .1)
                .bind_lvalue_const())
            .as_ptr() as *mut Mapped))
                .value)
                == (51)) as i32))
            != 0
    };
    let other: *mut Mapped = &mut (*(((*(&mut matching).bind_lvalue().as_ptr())
        .subscript(&*(&matching_c).bind_lvalue_const().as_const_ptr(), || {
            <Mapped>::default_constructed()
        }))
    .as_ptr() as *mut Mapped));
    (*other).value = 61;
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut default_constructions_0))
            == ((before_matching) + (2))) as i32))
        != 0;
    ok = ((ok as i32)
        & ((((*(&mut matching).bind_lvalue_const().as_const_ptr()).len()) == (2_usize)) as i32))
        != 0;
    {
        temporary!(__tmp_19: BidirectionalIterator<(Key, Mapped)> = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & ((Cpp17EqualityComparable::is_equal(
                (&mut matched_it).bind_lvalue_const(),
                (temporary!(
                    __tmp_19,
                    (&raw mut __tmp_19).write(
                        (*(&mut matching).bind_lvalue().as_ptr())
                            .find(&*(&matching_a).bind_lvalue_const().as_const_ptr())
                    )
                ))
                .bind_lvalue_const(),
            )) as i32))
            != 0
    };
    {
        temporary!(__tmp_20: *mut (Key, Mapped) = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & (((&mut (*(((&raw const (*(*temporary!(
                __tmp_20,
                (&raw mut __tmp_20).write(
                    Indirection::indirection((&mut matched_it).bind_lvalue_const()).as_ptr()
                )
            ))
            .bind_lvalue_const()
            .as_const_ptr())
            .1)
                .bind_lvalue_const())
            .as_ptr() as *mut Mapped)) as *mut Mapped)
                == (matched_value)) as i32))
            != 0
    };
    {
        temporary!(__tmp_21: *mut (Key, Mapped) = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & ((((*(((&raw const (*(*temporary!(
                __tmp_21,
                (&raw mut __tmp_21).write(
                    Indirection::indirection((&mut matched_it).bind_lvalue_const()).as_ptr()
                )
            ))
            .bind_lvalue_const()
            .as_const_ptr())
            .1)
                .bind_lvalue_const())
            .as_ptr() as *mut Mapped))
                .value)
                == (51)) as i32))
            != 0
    };
    return if ok { 0 } else { 1 };
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Key {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: *const Self = a;
                operator_lt_1(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Key {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<()> for Mapped {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        Mapped::constructor_1(__return);
    }
}
impl Constructor<(RvalueRef<Self>,)> for Key {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const default_constructions_0);
}
