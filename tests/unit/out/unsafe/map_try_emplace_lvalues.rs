#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut made_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut visits_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Item {
    pub value: i32,
}
impl Item {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, counter: LvalueRef<i32>, mut amount: i32) {
        let counter = (counter.as_ptr() as *mut i32);
        (&raw mut (*this).value).write({
            (*counter) += amount;
            (*counter)
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)).prefix_inc();
    }
}
impl Default for Item {
    fn default() -> Self {
        unsafe { Item { value: 0 } }
    }
}
pub unsafe fn receiver_2(m: LvalueRef<Map<i32, (i32, Item)>>) -> LvalueRef<Map<i32, (i32, Item)>> {
    let m = (m.as_ptr() as *mut Map<i32, (i32, Item)>);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)).prefix_inc();
    return LvalueRef::bind(m);
}
pub unsafe fn place_3(n: LvalueRef<i32>) -> LvalueRef<i32> {
    let n = (n.as_ptr() as *mut i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)).prefix_inc();
    return LvalueRef::bind(n);
}
pub static mut temporary_calls_4: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Temporary {
    pub n: i32,
    pub data: [i32; 2],
}
impl Temporary {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).n).write(5);
        (&raw mut (*this).data).write([6, 7]);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Nested {
    pub inner: Temporary,
}
impl Nested {
    pub unsafe fn constructor_1(this: *mut Self) {
        Temporary::constructor_1(&raw mut (*this).inner);
    }
}
pub unsafe fn make_temporary_5() -> Temporary {
    return {
        let mut __v: Temporary = ZeroInitialization::zero_init();
        Temporary::constructor_1(&raw mut __v);
        __v
    };
}
pub unsafe fn make_nested_6() -> Nested {
    return {
        let mut __v: Nested = ZeroInitialization::zero_init();
        Nested::constructor_1(&raw mut __v);
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Owner {
    pub ptr: Option<Box<Temporary>>,
}
impl Owner {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).ptr).write(Some(new_object::<Temporary, _, _>(())));
    }
    pub unsafe fn value(this: LvalueRef<Self>) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *mut Owner);
        return LvalueRef::bind(
            &(*(*(&mut (*this).ptr).bind_lvalue_const().as_const_ptr())
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| {
                    v as *const Temporary as *mut Temporary
                }))
            .n,
        );
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Owner>) {
        let _a0 = (_a0.as_ptr() as *mut Owner);
        (&raw mut (*this).ptr).write((*(&mut (*_a0).ptr).bind_rvalue().as_ptr()).take());
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct Noncopy {
    pub n: i32,
}
impl Noncopy {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Noncopy {
    fn default() -> Self {
        unsafe { Noncopy { n: 5 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Held {
    pub ptr: *const i32,
}
impl Held {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, n: LvalueRef<Const<i32>>) {
        let n = (n.as_ptr() as *const i32);
        (&raw mut (*this).ptr).write((n));
    }
    pub unsafe fn constructor_3(this: *mut Self, n: *const [i32; 2], mut _a1: i32) {
        (&raw mut (*this).ptr).write((*n).as_ptr());
    }
}
impl Default for Held {
    fn default() -> Self {
        unsafe {
            Held {
                ptr: std::ptr::null(),
            }
        }
    }
}
pub static mut global_values_7: std::cell::LazyCell<Map<i32, (i32, i32)>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: Map<i32, (i32, i32)> = {
                let mut __v: Map<i32, (i32, i32)> = ZeroInitialization::zero_init();
                (&raw mut __v).write(Map::new());
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut global_values_7),
                ))
            });
            __static
        }
    });
pub static mut global_key_8: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut conditional_key_9: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut owned_key_10: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut global_a_11: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut global_b_12: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut global_choose_13: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut global_temporary_14: std::cell::LazyCell<(BidirectionalIterator<(i32, i32)>, bool)> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: (BidirectionalIterator<(i32, i32)>, bool) =
                ZeroInitialization::zero_init();
            {
                let __args = make_temporary_5().n;
                (&raw mut __v).write(
                    (*(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_values_7)))
                        .bind_lvalue()
                        .as_ptr())
                    .try_emplace(
                        copy_constructed(
                            (&(*std::cell::LazyCell::force_mut(&mut *&raw mut global_key_8)))
                                .bind_lvalue_const()
                                .as_const_ptr(),
                        ),
                        || map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args),
                    ),
                )
            };
            __v
        }
    });
pub static mut global_conditional_15: std::cell::LazyCell<(
    BidirectionalIterator<(i32, i32)>,
    bool,
)> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: (BidirectionalIterator<(i32, i32)>, bool) = ZeroInitialization::zero_init();
        {
            let __args = if (*std::cell::LazyCell::force_mut(&mut *&raw mut global_choose_13)) {
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut global_a_11)).prefix_inc())
            } else {
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut global_b_12)).prefix_inc())
            };
            (&raw mut __v).write(
                (*(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_values_7)))
                    .bind_lvalue()
                    .as_ptr())
                .try_emplace(
                    copy_constructed(
                        (&(*std::cell::LazyCell::force_mut(&mut *&raw mut conditional_key_9)))
                            .bind_lvalue_const()
                            .as_const_ptr(),
                    ),
                    || map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args),
                ),
            )
        };
        __v
    }
});
pub static mut global_owned_16: std::cell::LazyCell<(BidirectionalIterator<(i32, i32)>, bool)> =
    std::cell::LazyCell::new(|| unsafe {
        {
            temporary!(__tmp_0: Option<Box<Temporary>> = ZeroInitialization::zero_init());
            {
                let mut __v: (BidirectionalIterator<(i32, i32)>, bool) =
                    ZeroInitialization::zero_init();
                {
                    let __args = (*(*(temporary!(
                        __tmp_0,
                        (&raw mut __tmp_0).write(Some(new_object::<Temporary, _, _>(())))
                    ))
                    .bind_lvalue_const()
                    .as_const_ptr())
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |v| {
                        v as *const Temporary as *mut Temporary
                    }))
                    .n;
                    (&raw mut __v).write(
                        (*(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_values_7)))
                            .bind_lvalue()
                            .as_ptr())
                        .try_emplace(
                            copy_constructed(
                                (&(*std::cell::LazyCell::force_mut(&mut *&raw mut owned_key_10)))
                                    .bind_lvalue_const()
                                    .as_const_ptr(),
                            ),
                            || {
                                map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(
                                    __args,
                                )
                            },
                        ),
                    )
                };
                __v
            }
        }
    });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_1: *mut (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            ((*(((&raw const (*(&mut (*std::cell::LazyCell::force_mut(
                &mut *&raw mut global_temporary_14
            )))
                .bind_lvalue_const()
                .as_const_ptr())
            .1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool))
                && ((*(((&raw const (*(*temporary!(
                    __tmp_1,
                    (&raw mut __tmp_1).write(
                        Indirection::indirection(
                            (&mut (*(((&raw const (*(&mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut global_temporary_14
                            )))
                                .bind_lvalue_const()
                                .as_const_ptr())
                            .0)
                                .bind_lvalue_const())
                            .as_ptr()
                                as *mut BidirectionalIterator<(i32, i32)>)))
                                .bind_lvalue_const()
                        )
                        .as_ptr()
                    )
                ))
                .bind_lvalue_const()
                .as_const_ptr())
                .1)
                    .bind_lvalue_const())
                .as_ptr() as *mut i32))
                    == (5)))
        )
    };
    {
        temporary!(__tmp_2: *mut (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            ((*(((&raw const (*(&mut (*std::cell::LazyCell::force_mut(
                &mut *&raw mut global_owned_16
            )))
                .bind_lvalue_const()
                .as_const_ptr())
            .1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool))
                && ((*(((&raw const (*(*temporary!(
                    __tmp_2,
                    (&raw mut __tmp_2).write(
                        Indirection::indirection(
                            (&mut (*(((&raw const (*(&mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut global_owned_16
                            )))
                                .bind_lvalue_const()
                                .as_const_ptr())
                            .0)
                                .bind_lvalue_const())
                            .as_ptr()
                                as *mut BidirectionalIterator<(i32, i32)>)))
                                .bind_lvalue_const()
                        )
                        .as_ptr()
                    )
                ))
                .bind_lvalue_const()
                .as_const_ptr())
                .1)
                    .bind_lvalue_const())
                .as_ptr() as *mut i32))
                    == (5)))
        )
    };
    {
        temporary!(__tmp_3: *mut (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            ((((*(((&raw const (*(&mut (*std::cell::LazyCell::force_mut(
                &mut *&raw mut global_conditional_15
            )))
                .bind_lvalue_const()
                .as_const_ptr())
            .1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool))
                && ((*(((&raw const (*(*temporary!(
                    __tmp_3,
                    (&raw mut __tmp_3).write(
                        Indirection::indirection(
                            (&mut (*(((&raw const (*(&mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut global_conditional_15
                            )))
                                .bind_lvalue_const()
                                .as_const_ptr())
                            .0)
                                .bind_lvalue_const())
                            .as_ptr()
                                as *mut BidirectionalIterator<(i32, i32)>)))
                                .bind_lvalue_const()
                        )
                        .as_ptr()
                    )
                ))
                .bind_lvalue_const()
                .as_const_ptr())
                .1)
                    .bind_lvalue_const())
                .as_ptr() as *mut i32))
                    == (1)))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_a_11)) == (0)))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_b_12)) == (1)))
        )
    };
    object!(m, (Map<i32, (i32, Item)>), |m| (m).write(Map::new()));
    let mut key: i32 = 0;
    let mut counter: i32 = 0;
    {
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (BidirectionalIterator<(i32, Item)>, bool) =
                ZeroInitialization::zero_init();
            {
                let __args = (
                    <LvalueRef<i32>>::bind(&mut counter),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_4 = 3)),
                );
                (&raw mut __v).write((*(&mut m).bind_lvalue().as_ptr()).try_emplace(
                    copy_constructed((&mut key).bind_lvalue_const().as_const_ptr()),
                    || map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args),
                ))
            };
        }
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) = 0;
    object!(hit, ((BidirectionalIterator<(i32, Item)>, bool)), |hit| {
        temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(
                    &mut (*(*((place_3(LvalueRef::bind(&mut counter))).as_ptr() as *mut i32))
                        .prefix_inc()),
                ),
                <RvalueRef<i32>>::bind(temporary!(__tmp_5 = 2)),
            );
            (hit).write(
                (*((receiver_2(LvalueRef::bind(&mut m))).as_ptr() as *mut Map<i32, (i32, Item)>)
                    .bind_lvalue()
                    .as_ptr())
                .try_emplace(
                    copy_constructed((&mut key).bind_lvalue_const().as_const_ptr()),
                    || map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args),
                ),
            )
        }
    });
    assert!(
        (((((counter) == (4))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)) == (2)))
            && (!(*(((&raw const (*(&mut hit).bind_lvalue_const().as_const_ptr()).1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool))))
    );
    key.prefix_inc();
    object!(
        inserted,
        ((BidirectionalIterator<(i32, Item)>, bool)),
        |inserted| {
            temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
            {
                let __args = (
                    <LvalueRef<i32>>::bind(&mut (*counter.prefix_inc())),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_6 = 2)),
                );
                (inserted).write((*(&mut m).bind_lvalue().as_ptr()).try_emplace(
                    copy_constructed((&mut key).bind_lvalue_const().as_const_ptr()),
                    || map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args),
                ))
            }
        }
    );
    assert!(
        ((((counter) == (7)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (1)))
            && (*(((&raw const (*(&mut inserted).bind_lvalue_const().as_const_ptr()).1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool)))
    );
    object!(
        assigned,
        ((BidirectionalIterator<(i32, Item)>, bool)),
        |assigned| {
            temporary!(__tmp_9: i32 = ZeroInitialization::zero_init());
            {
                let __args = (
                    <LvalueRef<i32>>::bind(match ({ 9 }, (&mut counter as *mut i32)) {
                        (__tmp_8, __tmp_7) => {
                            __tmp_7.write(__tmp_8);
                            __tmp_7
                        }
                    }),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_9 = 2)),
                );
                (assigned).write((*(&mut m).bind_lvalue().as_ptr()).try_emplace(
                    copy_constructed((&mut key).bind_lvalue_const().as_const_ptr()),
                    || map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args),
                ))
            }
        }
    );
    assert!(
        ((((counter) == (9)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (1)))
            && (!(*(((&raw const (*(&mut assigned).bind_lvalue_const().as_const_ptr()).1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool))))
    );
    key.prefix_inc();
    object!(
        compound,
        ((BidirectionalIterator<(i32, Item)>, bool)),
        |compound| {
            temporary!(__tmp_12: i32 = ZeroInitialization::zero_init());
            {
                let __args = (
                    <LvalueRef<i32>>::bind(match ({ 4 }, (&mut counter as *mut i32)) {
                        (__tmp_11, __tmp_10) => {
                            __tmp_10.write((*__tmp_10) + __tmp_11);
                            __tmp_10
                        }
                    }),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_12 = 2)),
                );
                (compound).write((*(&mut m).bind_lvalue().as_ptr()).try_emplace(
                    copy_constructed((&mut key).bind_lvalue_const().as_const_ptr()),
                    || map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args),
                ))
            }
        }
    );
    assert!(
        ((((counter) == (15))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (2)))
            && (*(((&raw const (*(&mut compound).bind_lvalue_const().as_const_ptr()).1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool)))
    );
    {
        temporary!(__tmp_13: *mut (i32, Item) = ZeroInitialization::zero_init());
        temporary!(__tmp_14: *mut (i32, Item) = ZeroInitialization::zero_init());
        assert!(
            ((((*(((&raw const (*(*temporary!(
                __tmp_13,
                (&raw mut __tmp_13).write(
                    Indirection::indirection(
                        (&mut (*(((&raw const (*(&mut inserted)
                            .bind_lvalue_const()
                            .as_const_ptr())
                        .0)
                            .bind_lvalue_const())
                        .as_ptr()
                            as *mut BidirectionalIterator<(i32, Item)>)))
                            .bind_lvalue_const()
                    )
                    .as_ptr()
                )
            ))
            .bind_lvalue_const()
            .as_const_ptr())
            .1)
                .bind_lvalue_const())
            .as_ptr() as *mut Item))
                .value)
                == (7))
                && (((*(((&raw const (*(*temporary!(
                    __tmp_14,
                    (&raw mut __tmp_14).write(
                        Indirection::indirection(
                            (&mut (*(((&raw const (*(&mut compound)
                                .bind_lvalue_const()
                                .as_const_ptr())
                            .0)
                                .bind_lvalue_const())
                            .as_ptr()
                                as *mut BidirectionalIterator<(i32, Item)>)))
                                .bind_lvalue_const()
                        )
                        .as_ptr()
                    )
                ))
                .bind_lvalue_const()
                .as_const_ptr())
                .1)
                    .bind_lvalue_const())
                .as_ptr() as *mut Item))
                    .value)
                    == (15)))
        )
    };
    let mut array: [i32; 2] = [0, 0];
    let mut index: i32 = 0;
    key.prefix_inc();
    {
        temporary!(__tmp_15: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (BidirectionalIterator<(i32, Item)>, bool) =
                ZeroInitialization::zero_init();
            {
                let __args = (
                    <LvalueRef<i32>>::bind(
                        &mut (*array[(index.postfix_inc()) as usize].prefix_inc()),
                    ),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_15 = 3)),
                );
                (&raw mut __v).write((*(&mut m).bind_lvalue().as_ptr()).try_emplace(
                    copy_constructed((&mut key).bind_lvalue_const().as_const_ptr()),
                    || map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args),
                ))
            };
        }
    };
    assert!(
        ((((index) == (1)) && ((array[(0) as usize]) == (4)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (3)))
    );
    key.prefix_inc();
    {
        temporary!(__tmp_18: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (BidirectionalIterator<(i32, Item)>, bool) =
                ZeroInitialization::zero_init();
            {
                let __args = (
                    <LvalueRef<i32>>::bind(
                        match (
                            { 5 },
                            (&mut array[(index.postfix_inc()) as usize] as *mut i32),
                        ) {
                            (__tmp_17, __tmp_16) => {
                                __tmp_16.write(__tmp_17);
                                __tmp_16
                            }
                        },
                    ),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_18 = 3)),
                );
                (&raw mut __v).write((*(&mut m).bind_lvalue().as_ptr()).try_emplace(
                    copy_constructed((&mut key).bind_lvalue_const().as_const_ptr()),
                    || map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args),
                ))
            };
        }
    };
    assert!(
        ((((index) == (2)) && ((array[(1) as usize]) == (8)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4)))
    );
    {
        temporary!(__tmp_21: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (BidirectionalIterator<(i32, Item)>, bool) =
                ZeroInitialization::zero_init();
            {
                let __args = (
                    <LvalueRef<i32>>::bind(
                        match ({ ((counter) + (1)) }, (&mut counter as *mut i32)) {
                            (__tmp_20, __tmp_19) => {
                                __tmp_19.write(__tmp_20);
                                __tmp_19
                            }
                        },
                    ),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_21 = 3)),
                );
                (&raw mut __v).write((*(&mut m).bind_lvalue().as_ptr()).try_emplace(
                    copy_constructed((&mut key).bind_lvalue_const().as_const_ptr()),
                    || map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args),
                ))
            };
        }
    };
    assert!(
        (((counter) == (16)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4)))
    );
    let mut a: i32 = 0;
    let mut b: i32 = 0;
    let mut choose: bool = false;
    {
        temporary!(__tmp_22: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (BidirectionalIterator<(i32, Item)>, bool) =
                ZeroInitialization::zero_init();
            {
                let __args = (
                    <LvalueRef<i32>>::bind(if choose {
                        (&mut (*a.prefix_inc()) as *mut i32)
                    } else {
                        (&mut (*b.prefix_inc()) as *mut i32)
                    }),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_22 = 3)),
                );
                (&raw mut __v).write((*(&mut m).bind_lvalue().as_ptr()).try_emplace(
                    copy_constructed((&mut key).bind_lvalue_const().as_const_ptr()),
                    || map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args),
                ))
            };
        }
    };
    assert!(
        ((((a) == (0)) && ((b) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4)))
    );
    choose = true;
    {
        temporary!(__tmp_23: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (BidirectionalIterator<(i32, Item)>, bool) =
                ZeroInitialization::zero_init();
            {
                let __args = (
                    <LvalueRef<i32>>::bind(if choose {
                        (&mut (*a.prefix_inc()) as *mut i32)
                    } else {
                        (&mut (*b.prefix_inc()) as *mut i32)
                    }),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_23 = 3)),
                );
                (&raw mut __v).write((*(&mut m).bind_lvalue().as_ptr()).try_emplace(
                    copy_constructed((&mut key).bind_lvalue_const().as_const_ptr()),
                    || map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args),
                ))
            };
        }
    };
    assert!(
        ((((a) == (1)) && ((b) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4)))
    );
    {
        temporary!(__tmp_24: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (BidirectionalIterator<(i32, Item)>, bool) =
                ZeroInitialization::zero_init();
            {
                let __args = (
                    <LvalueRef<i32>>::bind(
                        &mut (*({
                            counter.postfix_inc();
                            &mut counter
                        })),
                    ),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_24 = 3)),
                );
                (&raw mut __v).write((*(&mut m).bind_lvalue().as_ptr()).try_emplace(
                    copy_constructed((&mut key).bind_lvalue_const().as_const_ptr()),
                    || map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args),
                ))
            };
        }
    };
    assert!(
        (((counter) == (17)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4)))
    );
    object!(unsigned_map, (Map<i32, (i32, u32)>), |unsigned_map| {
        (unsigned_map).write(Map::new())
    });
    let mut n: u32 = !0_u32;
    object!(
        wrapped,
        ((BidirectionalIterator<(i32, u32)>, bool)),
        |wrapped| {
            let __args = {
                n = (n).wrapping_add(1_u32);
                n
            };
            (wrapped).write((*(&mut unsigned_map).bind_lvalue().as_ptr()).try_emplace(
                copy_constructed((&mut key).bind_lvalue_const().as_const_ptr()),
                || map_emplace_constructed::<u32, CxxAllocator<(i32, u32)>, _, _>(__args),
            ))
        }
    );
    {
        temporary!(__tmp_25: *mut (i32, u32) = ZeroInitialization::zero_init());
        assert!(
            (((n) == (0_u32))
                && ((*(((&raw const (*(*temporary!(
                    __tmp_25,
                    (&raw mut __tmp_25).write(
                        Indirection::indirection(
                            (&mut (*(((&raw const (*(&mut wrapped)
                                .bind_lvalue_const()
                                .as_const_ptr())
                            .0)
                                .bind_lvalue_const())
                            .as_ptr()
                                as *mut BidirectionalIterator<(i32, u32)>)))
                                .bind_lvalue_const()
                        )
                        .as_ptr()
                    )
                ))
                .bind_lvalue_const()
                .as_const_ptr())
                .1)
                    .bind_lvalue_const())
                .as_ptr() as *mut u32))
                    == (0_u32)))
        )
    };
    let mut bytes: [u8; 2] = [255_u8, 0_u8];
    index = 0;
    key.prefix_inc();
    object!(
        narrowed,
        ((BidirectionalIterator<(i32, u32)>, bool)),
        |narrowed| {
            let __args = (match ({ 2 }, &mut (bytes[(index.postfix_inc()) as usize])) {
                (__tmp_26, __tmp_27) => {
                    (*__tmp_27) = (((*__tmp_27) as i32) + __tmp_26) as u8;
                    (*__tmp_27)
                }
            } as u32);
            (narrowed).write((*(&mut unsigned_map).bind_lvalue().as_ptr()).try_emplace(
                copy_constructed((&mut key).bind_lvalue_const().as_const_ptr()),
                || map_emplace_constructed::<u32, CxxAllocator<(i32, u32)>, _, _>(__args),
            ))
        }
    );
    {
        temporary!(__tmp_28: *mut (i32, u32) = ZeroInitialization::zero_init());
        assert!(
            ((((index) == (1)) && ((bytes[(0) as usize] as i32) == (1)))
                && ((*(((&raw const (*(*temporary!(
                    __tmp_28,
                    (&raw mut __tmp_28).write(
                        Indirection::indirection(
                            (&mut (*(((&raw const (*(&mut narrowed)
                                .bind_lvalue_const()
                                .as_const_ptr())
                            .0)
                                .bind_lvalue_const())
                            .as_ptr()
                                as *mut BidirectionalIterator<(i32, u32)>)))
                                .bind_lvalue_const()
                        )
                        .as_ptr()
                    )
                ))
                .bind_lvalue_const()
                .as_const_ptr())
                .1)
                    .bind_lvalue_const())
                .as_ptr() as *mut u32))
                    == (1_u32)))
        )
    };
    object!(changed, (Map<i32, (i32, i32)>), |changed| (changed)
        .write(Map::new()));
    (*(((*(&mut changed).bind_lvalue().as_ptr())
        .subscript(&*(&mut key).bind_lvalue_const().as_const_ptr(), || 0_i32))
    .as_ptr() as *mut i32)) = 10;
    let mut effects: i32 = 0;
    object!(
        erased,
        ((BidirectionalIterator<(i32, i32)>, bool)),
        |erased| {
            let __args = {
                (*(&mut changed).bind_lvalue().as_ptr())
                    .erase_key(&*(&mut key).bind_lvalue_const().as_const_ptr());
                (*effects.prefix_inc())
            };
            (erased).write((*(&mut changed).bind_lvalue().as_ptr()).try_emplace(
                copy_constructed((&mut key).bind_lvalue_const().as_const_ptr()),
                || map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args),
            ))
        }
    );
    {
        temporary!(__tmp_29: *mut (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            ((((effects) == (1))
                && (*(((&raw const (*(&mut erased).bind_lvalue_const().as_const_ptr()).1)
                    .bind_lvalue_const())
                .as_ptr() as *mut bool)))
                && ((*(((&raw const (*(*temporary!(
                    __tmp_29,
                    (&raw mut __tmp_29).write(
                        Indirection::indirection(
                            (&mut (*(((&raw const (*(&mut erased)
                                .bind_lvalue_const()
                                .as_const_ptr())
                            .0)
                                .bind_lvalue_const())
                            .as_ptr()
                                as *mut BidirectionalIterator<(i32, i32)>)))
                                .bind_lvalue_const()
                        )
                        .as_ptr()
                    )
                ))
                .bind_lvalue_const()
                .as_const_ptr())
                .1)
                    .bind_lvalue_const())
                .as_ptr() as *mut i32))
                    == (1)))
        )
    };
    object!(
        updated,
        ((BidirectionalIterator<(i32, i32)>, bool)),
        |updated| {
            let __args = {
                (*(((*(&mut changed).bind_lvalue().as_ptr())
                    .subscript(&*(&mut key).bind_lvalue_const().as_const_ptr(), || 0_i32))
                .as_ptr() as *mut i32))
                    .prefix_inc();
                (*effects.prefix_inc())
            };
            (updated).write((*(&mut changed).bind_lvalue().as_ptr()).try_emplace(
                copy_constructed((&mut key).bind_lvalue_const().as_const_ptr()),
                || map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args),
            ))
        }
    );
    {
        temporary!(__tmp_30: *mut (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            ((((effects) == (2))
                && (!(*(((&raw const (*(&mut updated).bind_lvalue_const().as_const_ptr()).1)
                    .bind_lvalue_const())
                .as_ptr() as *mut bool))))
                && ((*(((&raw const (*(*temporary!(
                    __tmp_30,
                    (&raw mut __tmp_30).write(
                        Indirection::indirection(
                            (&mut (*(((&raw const (*(&mut updated)
                                .bind_lvalue_const()
                                .as_const_ptr())
                            .0)
                                .bind_lvalue_const())
                            .as_ptr()
                                as *mut BidirectionalIterator<(i32, i32)>)))
                                .bind_lvalue_const()
                        )
                        .as_ptr()
                    )
                ))
                .bind_lvalue_const()
                .as_const_ptr())
                .1)
                    .bind_lvalue_const())
                .as_ptr() as *mut i32))
                    == (2)))
        )
    };
    object!(pointers, (Map<i32, (i32, *mut i32)>), |pointers| (pointers)
        .write(Map::new()));
    let mut p: *mut i32 = array.as_mut_ptr();
    object!(
        pointer,
        ((BidirectionalIterator<(i32, *mut i32)>, bool)),
        |pointer| {
            let __args = {
                p = (p).wrapping_add((1 as i32) as usize);
                p
            };
            (pointer).write((*(&mut pointers).bind_lvalue().as_ptr()).try_emplace(
                copy_constructed((&mut key).bind_lvalue_const().as_const_ptr()),
                || map_emplace_constructed::<*mut i32, CxxAllocator<(i32, *mut i32)>, _, _>(__args),
            ))
        }
    );
    {
        temporary!(__tmp_31: *mut (i32, *mut i32) = ZeroInitialization::zero_init());
        assert!(
            (((p) == (array.as_mut_ptr().offset((1) as isize)))
                && ((*(((&raw const (*(*temporary!(
                    __tmp_31,
                    (&raw mut __tmp_31).write(
                        Indirection::indirection(
                            (&mut (*(((&raw const (*(&mut pointer)
                                .bind_lvalue_const()
                                .as_const_ptr())
                            .0)
                                .bind_lvalue_const())
                            .as_ptr()
                                as *mut BidirectionalIterator<(i32, *mut i32)>)))
                                .bind_lvalue_const()
                        )
                        .as_ptr()
                    )
                ))
                .bind_lvalue_const()
                .as_const_ptr())
                .1)
                    .bind_lvalue_const())
                .as_ptr() as *mut *mut i32))
                    == (p)))
        )
    };
    {
        let mut hit: i32 = 0;
        'loop_: while ((hit) < (2)) {
            'for_body: {
                object!(values, (Map<i32, (i32, i32)>), |values| (values)
                    .write(Map::new()));
                let keys: [i32; 6] = [0, 1, 2, 3, 4, 5];
                if (hit != 0) {
                    {
                        let mut __begin3: *const i32 = keys.as_ptr();
                        let mut __end3: *const i32 = keys.as_ptr().offset((6_i64) as isize);
                        'loop_: for _ in Iterator::new(
                            (&mut __begin3).bind_lvalue(),
                            (&mut __end3).bind_lvalue_const(),
                        ) {
                            let mut k: i32 = (*__begin3);
                            (*(((*(&mut values).bind_lvalue().as_ptr())
                                .subscript(&*(&mut k).bind_lvalue_const().as_const_ptr(), || 0_i32))
                            .as_ptr() as *mut i32)) = 42;
                        }
                    }
                }
                let mut moved: i32 = 0;
                let mut forwarded: i32 = 0;
                let mut xvalue: i32 = 0;
                let mut lvalue: i32 = 0;
                let mut assigned: i32 = 0;
                let mut nested: i32 = 0;
                object!(r0, ((BidirectionalIterator<(i32, i32)>, bool)), |r0| {
                    let __args = (*moved.prefix_inc());
                    (r0).write((*(&mut values).bind_lvalue().as_ptr()).try_emplace(
                        copy_constructed((&keys[(0) as usize]).bind_lvalue_const().as_const_ptr()),
                        || map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args),
                    ))
                });
                object!(r1, ((BidirectionalIterator<(i32, i32)>, bool)), |r1| {
                    let __args = (*forwarded.prefix_inc());
                    (r1).write((*(&mut values).bind_lvalue().as_ptr()).try_emplace(
                        copy_constructed((&keys[(1) as usize]).bind_lvalue_const().as_const_ptr()),
                        || map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args),
                    ))
                });
                object!(r2, ((BidirectionalIterator<(i32, i32)>, bool)), |r2| {
                    let __args = (*xvalue.prefix_inc());
                    (r2).write((*(&mut values).bind_lvalue().as_ptr()).try_emplace(
                        copy_constructed((&keys[(2) as usize]).bind_lvalue_const().as_const_ptr()),
                        || map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args),
                    ))
                });
                object!(r3, ((BidirectionalIterator<(i32, i32)>, bool)), |r3| {
                    let __args = (*lvalue.prefix_inc());
                    (r3).write((*(&mut values).bind_lvalue().as_ptr()).try_emplace(
                        copy_constructed((&keys[(3) as usize]).bind_lvalue_const().as_const_ptr()),
                        || map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args),
                    ))
                });
                object!(r4, ((BidirectionalIterator<(i32, i32)>, bool)), |r4| {
                    let __args = {
                        assigned = 5;
                        assigned
                    };
                    (r4).write((*(&mut values).bind_lvalue().as_ptr()).try_emplace(
                        copy_constructed((&keys[(4) as usize]).bind_lvalue_const().as_const_ptr()),
                        || map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args),
                    ))
                });
                object!(r5, ((BidirectionalIterator<(i32, i32)>, bool)), |r5| {
                    let __args = {
                        nested += 1;
                        nested
                    };
                    (r5).write((*(&mut values).bind_lvalue().as_ptr()).try_emplace(
                        copy_constructed((&keys[(5) as usize]).bind_lvalue_const().as_const_ptr()),
                        || map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args),
                    ))
                });
                assert!(
                    (((((((moved) == (1)) && ((forwarded) == (1))) && ((xvalue) == (1)))
                        && ((lvalue) == (1)))
                        && ((assigned) == (5)))
                        && ((nested) == (1)))
                );
                assert!(
                    ((((((((*(((&raw const (*(&mut r0).bind_lvalue_const().as_const_ptr()).1)
                        .bind_lvalue_const())
                    .as_ptr() as *mut bool)) as i32)
                        == (!(hit != 0) as i32))
                        && (((*(((&raw const (*(&mut r1).bind_lvalue_const().as_const_ptr()).1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut r2).bind_lvalue_const().as_const_ptr()).1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut r3).bind_lvalue_const().as_const_ptr()).1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut r4).bind_lvalue_const().as_const_ptr()).1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut r5).bind_lvalue_const().as_const_ptr()).1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                );
                {
                    let mut __begin2: *const i32 = keys.as_ptr();
                    let mut __end2: *const i32 = keys.as_ptr().offset((6_i64) as isize);
                    'loop_: for _ in Iterator::new(
                        (&mut __begin2).bind_lvalue(),
                        (&mut __end2).bind_lvalue_const(),
                    ) {
                        let mut k: i32 = (*__begin2);
                        assert!(
                            (((*(&mut values).bind_lvalue().as_ptr())
                                .subscript(&*(&mut k).bind_lvalue_const().as_const_ptr(), || 0_i32)
                                .read())
                                == (if (hit != 0) {
                                    42
                                } else {
                                    if ((k) == (4)) { 5 } else { 1 }
                                }))
                        );
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    {
        let mut hit: i32 = 0;
        'loop_: while ((hit) < (2)) {
            'for_body: {
                {
                    let mut choose: i32 = 0;
                    'loop_: while ((choose) < (2)) {
                        'for_body: {
                            object!(selected, (Map<i32, (i32, Item)>), |selected| (selected)
                                .write(Map::new()));
                            let keys: [i32; 3] = [0, 1, 2];
                            if (hit != 0) {
                                {
                                    let mut __begin4: *const i32 = keys.as_ptr();
                                    let mut __end4: *const i32 =
                                        keys.as_ptr().offset((3_i64) as isize);
                                    'loop_: for _ in Iterator::new(
                                        (&mut __begin4).bind_lvalue(),
                                        (&mut __end4).bind_lvalue_const(),
                                    ) {
                                        let mut k: i32 = (*__begin4);
                                        (*(((*(&mut selected).bind_lvalue().as_ptr()).subscript(
                                            &*(&mut k).bind_lvalue_const().as_const_ptr(),
                                            || <Item>::default_constructed(),
                                        ))
                                        .as_ptr()
                                            as *mut Item))
                                            .value = 42;
                                    }
                                }
                            }
                            let mut a: i32 = 0;
                            let mut b: i32 = 0;
                            let mut c: i32 = 0;
                            let mut d: i32 = 0;
                            let mut e: i32 = 0;
                            let mut f: i32 = 0;
                            object!(
                                prefix,
                                ((BidirectionalIterator<(i32, Item)>, bool)),
                                |prefix| {
                                    temporary!(__tmp_32: i32 = ZeroInitialization::zero_init());
                                    {
                                        let __args = (
                                            <LvalueRef<i32>>::bind(if (choose != 0) {
                                                (&mut (*a.prefix_inc()) as *mut i32)
                                            } else {
                                                (&mut (*b.prefix_inc()) as *mut i32)
                                            }),
                                            <RvalueRef<i32>>::bind(temporary!(__tmp_32 = 2)),
                                        );
                                        (prefix).write(
                                            (*(&mut selected).bind_lvalue().as_ptr()).try_emplace(
                                                copy_constructed(
                                                    (&keys[(0) as usize])
                                                        .bind_lvalue_const()
                                                        .as_const_ptr(),
                                                ),
                                                || {
                                                    map_emplace_constructed::<
                                                        Item,
                                                        CxxAllocator<(i32, Item)>,
                                                        _,
                                                        _,
                                                    >(
                                                        __args
                                                    )
                                                },
                                            ),
                                        )
                                    }
                                }
                            );
                            object!(
                                assignment,
                                ((BidirectionalIterator<(i32, Item)>, bool)),
                                |assignment| {
                                    temporary!(__tmp_37: i32 = ZeroInitialization::zero_init());
                                    {
                                        let __args = (
                                            <LvalueRef<i32>>::bind(if (choose != 0) {
                                                (&mut (*(match ({ 5 }, (&mut c as *mut i32)) {
                                                    (__tmp_34, __tmp_33) => {
                                                        __tmp_33.write(__tmp_34);
                                                        __tmp_33
                                                    }
                                                }))
                                                    as *mut i32)
                                            } else {
                                                (&mut (*(match ({ 6 }, (&mut d as *mut i32)) {
                                                    (__tmp_36, __tmp_35) => {
                                                        __tmp_35.write(__tmp_36);
                                                        __tmp_35
                                                    }
                                                }))
                                                    as *mut i32)
                                            }),
                                            <RvalueRef<i32>>::bind(temporary!(__tmp_37 = 2)),
                                        );
                                        (assignment).write(
                                            (*(&mut selected).bind_lvalue().as_ptr()).try_emplace(
                                                copy_constructed(
                                                    (&keys[(1) as usize])
                                                        .bind_lvalue_const()
                                                        .as_const_ptr(),
                                                ),
                                                || {
                                                    map_emplace_constructed::<
                                                        Item,
                                                        CxxAllocator<(i32, Item)>,
                                                        _,
                                                        _,
                                                    >(
                                                        __args
                                                    )
                                                },
                                            ),
                                        )
                                    }
                                }
                            );
                            object!(
                                compound,
                                ((BidirectionalIterator<(i32, Item)>, bool)),
                                |compound| {
                                    temporary!(__tmp_42: i32 = ZeroInitialization::zero_init());
                                    {
                                        let __args = (
                                            <LvalueRef<i32>>::bind(if (choose != 0) {
                                                (&mut (*(match ({ 1 }, (&mut e as *mut i32)) {
                                                    (__tmp_39, __tmp_38) => {
                                                        __tmp_38.write((*__tmp_38) + __tmp_39);
                                                        __tmp_38
                                                    }
                                                }))
                                                    as *mut i32)
                                            } else {
                                                (&mut (*(match ({ 2 }, (&mut f as *mut i32)) {
                                                    (__tmp_41, __tmp_40) => {
                                                        __tmp_40.write((*__tmp_40) + __tmp_41);
                                                        __tmp_40
                                                    }
                                                }))
                                                    as *mut i32)
                                            }),
                                            <RvalueRef<i32>>::bind(temporary!(__tmp_42 = 2)),
                                        );
                                        (compound).write(
                                            (*(&mut selected).bind_lvalue().as_ptr()).try_emplace(
                                                copy_constructed(
                                                    (&keys[(2) as usize])
                                                        .bind_lvalue_const()
                                                        .as_const_ptr(),
                                                ),
                                                || {
                                                    map_emplace_constructed::<
                                                        Item,
                                                        CxxAllocator<(i32, Item)>,
                                                        _,
                                                        _,
                                                    >(
                                                        __args
                                                    )
                                                },
                                            ),
                                        )
                                    }
                                }
                            );
                            assert!(
                                (((a)
                                    == (if (choose != 0) {
                                        (if (hit != 0) { 1 } else { 3 })
                                    } else {
                                        0
                                    }))
                                    && ((b)
                                        == (if (choose != 0) {
                                            0
                                        } else {
                                            (if (hit != 0) { 1 } else { 3 })
                                        })))
                            );
                            assert!(
                                (((c)
                                    == (if (choose != 0) {
                                        (if (hit != 0) { 5 } else { 7 })
                                    } else {
                                        0
                                    }))
                                    && ((d)
                                        == (if (choose != 0) {
                                            0
                                        } else {
                                            (if (hit != 0) { 6 } else { 8 })
                                        })))
                            );
                            assert!(
                                (((e)
                                    == (if (choose != 0) {
                                        (if (hit != 0) { 1 } else { 3 })
                                    } else {
                                        0
                                    }))
                                    && ((f)
                                        == (if (choose != 0) {
                                            0
                                        } else {
                                            (if (hit != 0) { 2 } else { 4 })
                                        })))
                            );
                            assert!(
                                (((((*(((&raw const (*(&mut prefix)
                                    .bind_lvalue_const()
                                    .as_const_ptr())
                                .1)
                                    .bind_lvalue_const())
                                .as_ptr() as *mut bool))
                                    as i32)
                                    == (!(hit != 0) as i32))
                                    && (((*(((&raw const (*(&mut assignment)
                                        .bind_lvalue_const()
                                        .as_const_ptr())
                                    .1)
                                        .bind_lvalue_const())
                                    .as_ptr()
                                        as *mut bool))
                                        as i32)
                                        == (!(hit != 0) as i32)))
                                    && (((*(((&raw const (*(&mut compound)
                                        .bind_lvalue_const()
                                        .as_const_ptr())
                                    .1)
                                        .bind_lvalue_const())
                                    .as_ptr()
                                        as *mut bool))
                                        as i32)
                                        == (!(hit != 0) as i32)))
                            );
                            {
                                temporary!(__tmp_43: *mut (i32, Item) = ZeroInitialization::zero_init());
                                assert!(
                                    (((*(((&raw const (*(*temporary!(
                                        __tmp_43,
                                        (&raw mut __tmp_43).write(
                                            Indirection::indirection(
                                                (&mut (*(((&raw const (*(&mut prefix)
                                                    .bind_lvalue_const()
                                                    .as_const_ptr())
                                                .0)
                                                    .bind_lvalue_const())
                                                .as_ptr()
                                                    as *mut BidirectionalIterator<(i32, Item)>)))
                                                    .bind_lvalue_const()
                                            )
                                            .as_ptr()
                                        )
                                    ))
                                    .bind_lvalue_const()
                                    .as_const_ptr())
                                    .1)
                                        .bind_lvalue_const())
                                    .as_ptr()
                                        as *mut Item))
                                        .value)
                                        == (if (hit != 0) { 42 } else { 3 }))
                                )
                            };
                            {
                                temporary!(__tmp_44: *mut (i32, Item) = ZeroInitialization::zero_init());
                                assert!(
                                    (((*(((&raw const (*(*temporary!(
                                        __tmp_44,
                                        (&raw mut __tmp_44).write(
                                            Indirection::indirection(
                                                (&mut (*(((&raw const (*(&mut assignment)
                                                    .bind_lvalue_const()
                                                    .as_const_ptr())
                                                .0)
                                                    .bind_lvalue_const())
                                                .as_ptr()
                                                    as *mut BidirectionalIterator<(i32, Item)>)))
                                                    .bind_lvalue_const()
                                            )
                                            .as_ptr()
                                        )
                                    ))
                                    .bind_lvalue_const()
                                    .as_const_ptr())
                                    .1)
                                        .bind_lvalue_const())
                                    .as_ptr()
                                        as *mut Item))
                                        .value)
                                        == (if (hit != 0) {
                                            42
                                        } else {
                                            if (choose != 0) { 7 } else { 8 }
                                        }))
                                )
                            };
                            {
                                temporary!(__tmp_45: *mut (i32, Item) = ZeroInitialization::zero_init());
                                assert!(
                                    (((*(((&raw const (*(*temporary!(
                                        __tmp_45,
                                        (&raw mut __tmp_45).write(
                                            Indirection::indirection(
                                                (&mut (*(((&raw const (*(&mut compound)
                                                    .bind_lvalue_const()
                                                    .as_const_ptr())
                                                .0)
                                                    .bind_lvalue_const())
                                                .as_ptr()
                                                    as *mut BidirectionalIterator<(i32, Item)>)))
                                                    .bind_lvalue_const()
                                            )
                                            .as_ptr()
                                        )
                                    ))
                                    .bind_lvalue_const()
                                    .as_const_ptr())
                                    .1)
                                        .bind_lvalue_const())
                                    .as_ptr()
                                        as *mut Item))
                                        .value)
                                        == (if (hit != 0) {
                                            42
                                        } else {
                                            if (choose != 0) { 3 } else { 4 }
                                        }))
                                )
                            };
                        }
                        choose.prefix_inc();
                    }
                }
                object!(values, (Map<i32, (i32, i32)>), |values| (values)
                    .write(Map::new()));
                let keys: [i32; 3] = [0, 1, 2];
                if (hit != 0) {
                    {
                        let mut __begin3: *const i32 = keys.as_ptr();
                        let mut __end3: *const i32 = keys.as_ptr().offset((3_i64) as isize);
                        'loop_: for _ in Iterator::new(
                            (&mut __begin3).bind_lvalue(),
                            (&mut __end3).bind_lvalue_const(),
                        ) {
                            let mut k: i32 = (*__begin3);
                            (*(((*(&mut values).bind_lvalue().as_ptr())
                                .subscript(&*(&mut k).bind_lvalue_const().as_const_ptr(), || 0_i32))
                            .as_ptr() as *mut i32)) = 42;
                        }
                    }
                }
                let mut before: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4));
                let mut index: i32 = 0;
                object!(
                    member,
                    ((BidirectionalIterator<(i32, i32)>, bool)),
                    |member| {
                        let __args = make_temporary_5().n;
                        (member).write((*(&mut values).bind_lvalue().as_ptr()).try_emplace(
                            copy_constructed(
                                (&keys[(0) as usize]).bind_lvalue_const().as_const_ptr(),
                            ),
                            || {
                                map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(
                                    __args,
                                )
                            },
                        ))
                    }
                );
                object!(
                    nested,
                    ((BidirectionalIterator<(i32, i32)>, bool)),
                    |nested| {
                        let __args = make_nested_6().inner.n;
                        (nested).write((*(&mut values).bind_lvalue().as_ptr()).try_emplace(
                            copy_constructed(
                                (&keys[(1) as usize]).bind_lvalue_const().as_const_ptr(),
                            ),
                            || {
                                map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(
                                    __args,
                                )
                            },
                        ))
                    }
                );
                object!(
                    element,
                    ((BidirectionalIterator<(i32, i32)>, bool)),
                    |element| {
                        let __args = make_temporary_5().data[(index.postfix_inc()) as usize];
                        (element).write((*(&mut values).bind_lvalue().as_ptr()).try_emplace(
                            copy_constructed(
                                (&keys[(2) as usize]).bind_lvalue_const().as_const_ptr(),
                            ),
                            || {
                                map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(
                                    __args,
                                )
                            },
                        ))
                    }
                );
                assert!(
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4))
                        == ((before) + (3)))
                        && ((index) == (1)))
                );
                assert!(
                    (((((*(((&raw const (*(&mut member).bind_lvalue_const().as_const_ptr()).1)
                        .bind_lvalue_const())
                    .as_ptr() as *mut bool)) as i32)
                        == (!(hit != 0) as i32))
                        && (((*(((&raw const (*(&mut nested).bind_lvalue_const().as_const_ptr()).1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut element).bind_lvalue_const().as_const_ptr())
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                );
                {
                    temporary!(__tmp_46: *mut (i32, i32) = ZeroInitialization::zero_init());
                    temporary!(__tmp_47: *mut (i32, i32) = ZeroInitialization::zero_init());
                    temporary!(__tmp_48: *mut (i32, i32) = ZeroInitialization::zero_init());
                    assert!(
                        ((((*(((&raw const (*(*temporary!(
                            __tmp_46,
                            (&raw mut __tmp_46).write(
                                Indirection::indirection(
                                    (&mut (*(((&raw const (*(&mut member)
                                        .bind_lvalue_const()
                                        .as_const_ptr())
                                    .0)
                                        .bind_lvalue_const())
                                    .as_ptr()
                                        as *mut BidirectionalIterator<(i32, i32)>)))
                                        .bind_lvalue_const()
                                )
                                .as_ptr()
                            )
                        ))
                        .bind_lvalue_const()
                        .as_const_ptr())
                        .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut i32))
                            == (if (hit != 0) { 42 } else { 5 }))
                            && ((*(((&raw const (*(*temporary!(
                                __tmp_47,
                                (&raw mut __tmp_47).write(
                                    Indirection::indirection(
                                        (&mut (*(((&raw const (*(&mut nested)
                                            .bind_lvalue_const()
                                            .as_const_ptr())
                                        .0)
                                            .bind_lvalue_const())
                                        .as_ptr()
                                            as *mut BidirectionalIterator<(i32, i32)>)))
                                            .bind_lvalue_const()
                                    )
                                    .as_ptr()
                                )
                            ))
                            .bind_lvalue_const()
                            .as_const_ptr())
                            .1)
                                .bind_lvalue_const())
                            .as_ptr() as *mut i32))
                                == (if (hit != 0) { 42 } else { 5 })))
                            && ((*(((&raw const (*(*temporary!(
                                __tmp_48,
                                (&raw mut __tmp_48).write(
                                    Indirection::indirection(
                                        (&mut (*(((&raw const (*(&mut element)
                                            .bind_lvalue_const()
                                            .as_const_ptr())
                                        .0)
                                            .bind_lvalue_const())
                                        .as_ptr()
                                            as *mut BidirectionalIterator<(i32, i32)>)))
                                            .bind_lvalue_const()
                                    )
                                    .as_ptr()
                                )
                            ))
                            .bind_lvalue_const()
                            .as_const_ptr())
                            .1)
                                .bind_lvalue_const())
                            .as_ptr() as *mut i32))
                                == (if (hit != 0) { 42 } else { 6 })))
                    )
                };
                {
                    let mut choose: i32 = 0;
                    'loop_: while ((choose) < (2)) {
                        'for_body: {
                            object!(references, (Map<i32, (i32, Held)>), |references| {
                                (references).write(Map::new())
                            });
                            let mut ordinary: i32 = 9;
                            if (hit != 0) {
                                {
                                    let mut __v: (BidirectionalIterator<(i32, Held)>, bool) =
                                        ZeroInitialization::zero_init();
                                    {
                                        let __args = (<LvalueRef<i32>>::bind(&mut ordinary),);
                                        (&raw mut __v).write(
                                            (*(&mut references).bind_lvalue().as_ptr())
                                                .try_emplace(
                                                    copy_constructed(
                                                        (&mut key)
                                                            .bind_lvalue_const()
                                                            .as_const_ptr(),
                                                    ),
                                                    || {
                                                        map_emplace_constructed::<
                                                            Held,
                                                            CxxAllocator<(i32, Held)>,
                                                            _,
                                                            _,
                                                        >(
                                                            __args
                                                        )
                                                    },
                                                ),
                                        )
                                    };
                                };
                            }
                            before =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4));
                            index = 0;
                            let mut value: i32 = 0;
                            {
                                temporary!(__tmp_49: Temporary = ZeroInitialization::zero_init());
                                {
                                    {
                                        let mut __v: (BidirectionalIterator<(i32, Held)>, bool) =
                                            ZeroInitialization::zero_init();
                                        {
                                            let __args = (<RvalueRef<i32>>::bind(
                                                &mut (*if (choose != 0) {
                                                    (&mut make_nested_6().inner.n as *mut i32)
                                                } else {
                                                    (&mut (*(temporary!(
                                                        __tmp_49 = make_temporary_5()
                                                    )))
                                                    .data
                                                        [(index.postfix_inc()) as usize]
                                                        as *mut i32)
                                                }),
                                            ),);
                                            (&raw mut __v).write(
                                                (*(&mut references).bind_lvalue().as_ptr())
                                                    .try_emplace(
                                                        copy_constructed(
                                                            (&mut key)
                                                                .bind_lvalue_const()
                                                                .as_const_ptr(),
                                                        ),
                                                        || {
                                                            map_emplace_constructed::<
                                                                Held,
                                                                CxxAllocator<(i32, Held)>,
                                                                _,
                                                                _,
                                                            >(
                                                                __args
                                                            )
                                                        },
                                                    ),
                                            )
                                        };
                                    };
                                    value = (*(*(((*(&mut references).bind_lvalue().as_ptr())
                                        .subscript(
                                            &*(&mut key).bind_lvalue_const().as_const_ptr(),
                                            || <Held>::default_constructed(),
                                        ))
                                    .as_ptr()
                                        as *mut Held))
                                        .ptr)
                                }
                            };
                            assert!(
                                (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut temporary_calls_4
                                )) == ((before) + (1)))
                                    && ((index) == (if (choose != 0) { 0 } else { 1 })))
                            );
                            assert!(
                                ((value)
                                    == (if (hit != 0) {
                                        9
                                    } else {
                                        if (choose != 0) { 5 } else { 6 }
                                    }))
                            );
                            object!(arrays, (Map<i32, (i32, Held)>), |arrays| (arrays)
                                .write(Map::new()));
                            let ordinary_array: [i32; 2] = [9, 10];
                            if (hit != 0) {
                                {
                                    let mut __v: (BidirectionalIterator<(i32, Held)>, bool) =
                                        ZeroInitialization::zero_init();
                                    {
                                        let __args = {
                                            let mut __v: Held = ZeroInitialization::zero_init();
                                            Held::constructor_3(&raw mut __v, &ordinary_array, 0);
                                            __v
                                        };
                                        (&raw mut __v).write(
                                            (*(&mut arrays).bind_lvalue().as_ptr()).try_emplace(
                                                copy_constructed(
                                                    (&mut key).bind_lvalue_const().as_const_ptr(),
                                                ),
                                                || {
                                                    map_emplace_constructed::<
                                                        Held,
                                                        CxxAllocator<(i32, Held)>,
                                                        _,
                                                        _,
                                                    >(
                                                        __args
                                                    )
                                                },
                                            ),
                                        )
                                    };
                                };
                            }
                            before =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4));
                            {
                                temporary!(__tmp_50: Temporary = ZeroInitialization::zero_init());
                                temporary!(__tmp_51: i32 = ZeroInitialization::zero_init());
                                {
                                    {
                                        let mut __v: (BidirectionalIterator<(i32, Held)>, bool) =
                                            ZeroInitialization::zero_init();
                                        {
                                            let __args = (
                                                (if (choose != 0) {
                                                    (&mut make_nested_6().inner.data
                                                        as *mut [i32; 2])
                                                } else {
                                                    (&mut (*temporary!(
                                                        __tmp_50 = make_temporary_5()
                                                    ))
                                                    .data
                                                        as *mut [i32; 2])
                                                }
                                                    as *mut [i32; 2]),
                                                <RvalueRef<i32>>::bind(temporary!(__tmp_51 = 0)),
                                            );
                                            (&raw mut __v).write(
                                                (*(&mut arrays).bind_lvalue().as_ptr())
                                                    .try_emplace(
                                                        copy_constructed(
                                                            (&mut key)
                                                                .bind_lvalue_const()
                                                                .as_const_ptr(),
                                                        ),
                                                        || {
                                                            map_emplace_constructed::<
                                                                Held,
                                                                CxxAllocator<(i32, Held)>,
                                                                _,
                                                                _,
                                                            >(
                                                                __args
                                                            )
                                                        },
                                                    ),
                                            )
                                        };
                                    };
                                    value = (*(*(((*(&mut arrays).bind_lvalue().as_ptr())
                                        .subscript(
                                            &*(&mut key).bind_lvalue_const().as_const_ptr(),
                                            || <Held>::default_constructed(),
                                        ))
                                    .as_ptr()
                                        as *mut Held))
                                        .ptr
                                        .offset((1) as isize))
                                }
                            };
                            assert!(
                                (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut temporary_calls_4
                                )) == ((before) + (1)))
                                    && ((value) == (if (hit != 0) { 10 } else { 7 })))
                            );
                        }
                        choose.prefix_inc();
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    {
        let mut hit: i32 = 0;
        'loop_: while ((hit) < (2)) {
            'for_body: {
                object!(values, (Map<i32, (i32, i32)>), |values| (values)
                    .write(Map::new()));
                let keys: [i32; 6] = [0, 1, 2, 3, 4, 5];
                if (hit != 0) {
                    {
                        let mut __begin3: *const i32 = keys.as_ptr();
                        let mut __end3: *const i32 = keys.as_ptr().offset((6_i64) as isize);
                        'loop_: for _ in Iterator::new(
                            (&mut __begin3).bind_lvalue(),
                            (&mut __end3).bind_lvalue_const(),
                        ) {
                            let mut k: i32 = (*__begin3);
                            (*(((*(&mut values).bind_lvalue().as_ptr())
                                .subscript(&*(&mut k).bind_lvalue_const().as_const_ptr(), || 0_i32))
                            .as_ptr() as *mut i32)) = 42;
                        }
                    }
                }
                let mut before: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4));
                let mut index: i32 = 0;
                object!(
                    arrow,
                    ((BidirectionalIterator<(i32, i32)>, bool)),
                    |arrow| {
                        temporary!(__tmp_52: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                        {
                            let __args = (*(*(temporary!(
                                __tmp_52,
                                (&raw mut __tmp_52).write(Some(new_object::<Temporary, _, _>(())))
                            ))
                            .bind_lvalue_const()
                            .as_const_ptr())
                            .as_deref()
                            .map_or(::std::ptr::null_mut(), |v| {
                                v as *const Temporary as *mut Temporary
                            }))
                            .n;
                            (arrow).write((*(&mut values).bind_lvalue().as_ptr()).try_emplace(
                                copy_constructed(
                                    (&keys[(0) as usize]).bind_lvalue_const().as_const_ptr(),
                                ),
                                || {
                                    map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(
                                        __args,
                                    )
                                },
                            ))
                        }
                    }
                );
                object!(
                    nested,
                    ((BidirectionalIterator<(i32, i32)>, bool)),
                    |nested| {
                        temporary!(__tmp_53: Option<Box<Nested>> = ZeroInitialization::zero_init());
                        {
                            let __args = (*(*(temporary!(
                                __tmp_53,
                                (&raw mut __tmp_53).write(Some(new_object::<Nested, _, _>(())))
                            ))
                            .bind_lvalue_const()
                            .as_const_ptr())
                            .as_deref()
                            .map_or(::std::ptr::null_mut(), |v| {
                                v as *const Nested as *mut Nested
                            }))
                            .inner
                            .n;
                            (nested).write((*(&mut values).bind_lvalue().as_ptr()).try_emplace(
                                copy_constructed(
                                    (&keys[(1) as usize]).bind_lvalue_const().as_const_ptr(),
                                ),
                                || {
                                    map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(
                                        __args,
                                    )
                                },
                            ))
                        }
                    }
                );
                object!(
                    element,
                    ((BidirectionalIterator<(i32, i32)>, bool)),
                    |element| {
                        temporary!(__tmp_54: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                        {
                            let __args = (*(*(temporary!(
                                __tmp_54,
                                (&raw mut __tmp_54).write(Some(new_object::<Temporary, _, _>(())))
                            ))
                            .bind_lvalue_const()
                            .as_const_ptr())
                            .as_deref()
                            .map_or(::std::ptr::null_mut(), |v| {
                                v as *const Temporary as *mut Temporary
                            }))
                            .data[(index.postfix_inc()) as usize];
                            (element).write((*(&mut values).bind_lvalue().as_ptr()).try_emplace(
                                copy_constructed(
                                    (&keys[(2) as usize]).bind_lvalue_const().as_const_ptr(),
                                ),
                                || {
                                    map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(
                                        __args,
                                    )
                                },
                            ))
                        }
                    }
                );
                object!(get, ((BidirectionalIterator<(i32, i32)>, bool)), |get| {
                    temporary!(__tmp_55: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                    {
                        let __args = (*(*(temporary!(
                            __tmp_55,
                            (&raw mut __tmp_55).write(Some(new_object::<Temporary, _, _>(())))
                        ))
                        .bind_lvalue_const()
                        .as_const_ptr()
                        .cast_mut())
                        .as_deref_mut()
                        .map_or(::std::ptr::null_mut(), |v| v as *mut Temporary))
                        .n;
                        (get).write((*(&mut values).bind_lvalue().as_ptr()).try_emplace(
                            copy_constructed(
                                (&keys[(3) as usize]).bind_lvalue_const().as_const_ptr(),
                            ),
                            || {
                                map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(
                                    __args,
                                )
                            },
                        ))
                    }
                });
                object!(
                    deref,
                    ((BidirectionalIterator<(i32, i32)>, bool)),
                    |deref| {
                        temporary!(__tmp_56: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                        {
                            let __args = (*(((*(temporary!(
                                __tmp_56,
                                (&raw mut __tmp_56).write(Some(new_object::<Temporary, _, _>(())))
                            ))
                            .bind_lvalue_const()
                            .as_const_ptr())
                            .as_deref()
                            .map_or(::std::ptr::null_mut(), |v| {
                                v as *const Temporary as *mut Temporary
                            })
                            .bind_lvalue())
                            .as_ptr()
                                as *mut Temporary))
                                .n;
                            (deref).write((*(&mut values).bind_lvalue().as_ptr()).try_emplace(
                                copy_constructed(
                                    (&keys[(4) as usize]).bind_lvalue_const().as_const_ptr(),
                                ),
                                || {
                                    map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(
                                        __args,
                                    )
                                },
                            ))
                        }
                    }
                );
                object!(
                    indirect,
                    ((BidirectionalIterator<(i32, i32)>, bool)),
                    |indirect| {
                        temporary!(__tmp_58: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                        temporary!(__tmp_57: Option<Box<Option<Box<Temporary>>>> = ZeroInitialization::zero_init());
                        {
                            let __args = (*(((*(((*(temporary!(
                                __tmp_57,
                                (&raw mut __tmp_57).write(Some(new_object::<
                                    Option<Box<Temporary>>,
                                    _,
                                    _,
                                >(
                                    (
                                    <RvalueRef<Option<Box<Temporary>>>>::bind(temporary!(
                                        __tmp_58,
                                        (&raw mut __tmp_58).write(Some(new_object::<
                                            Temporary,
                                            _,
                                            _,
                                        >(
                                            ()
                                        )))
                                    )),
                                )
                                )))
                            ))
                            .bind_lvalue_const()
                            .as_const_ptr())
                            .as_deref()
                            .map_or(::std::ptr::null_mut(), |v| {
                                v as *const Option<Box<Temporary>> as *mut Option<Box<Temporary>>
                            })
                            .bind_lvalue())
                            .as_ptr()
                                as *mut Option<Box<Temporary>>)
                                .bind_lvalue_const()
                                .as_const_ptr())
                            .as_deref()
                            .map_or(::std::ptr::null_mut(), |v| {
                                v as *const Temporary as *mut Temporary
                            })
                            .bind_lvalue())
                            .as_ptr()
                                as *mut Temporary))
                                .n;
                            (indirect).write((*(&mut values).bind_lvalue().as_ptr()).try_emplace(
                                copy_constructed(
                                    (&keys[(5) as usize]).bind_lvalue_const().as_const_ptr(),
                                ),
                                || {
                                    map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(
                                        __args,
                                    )
                                },
                            ))
                        }
                    }
                );
                assert!(
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4))
                        == ((before) + (6)))
                        && ((index) == (1)))
                );
                assert!(
                    ((((((((*(((&raw const (*(&mut arrow).bind_lvalue_const().as_const_ptr()).1)
                        .bind_lvalue_const())
                    .as_ptr() as *mut bool)) as i32)
                        == (!(hit != 0) as i32))
                        && (((*(((&raw const (*(&mut nested).bind_lvalue_const().as_const_ptr()).1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut element).bind_lvalue_const().as_const_ptr())
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut get).bind_lvalue_const().as_const_ptr()).1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut deref).bind_lvalue_const().as_const_ptr()).1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut indirect).bind_lvalue_const().as_const_ptr())
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                );
                {
                    let mut __begin2: *const i32 = keys.as_ptr();
                    let mut __end2: *const i32 = keys.as_ptr().offset((6_i64) as isize);
                    'loop_: for _ in Iterator::new(
                        (&mut __begin2).bind_lvalue(),
                        (&mut __end2).bind_lvalue_const(),
                    ) {
                        let mut k: i32 = (*__begin2);
                        assert!(
                            (((*(&mut values).bind_lvalue().as_ptr())
                                .subscript(&*(&mut k).bind_lvalue_const().as_const_ptr(), || 0_i32)
                                .read())
                                == (if (hit != 0) {
                                    42
                                } else {
                                    if ((k) == (2)) { 6 } else { 5 }
                                }))
                        );
                    }
                }
                {
                    let mut choose: i32 = 0;
                    'loop_: while ((choose) < (2)) {
                        'for_body: {
                            object!(references, (Map<i32, (i32, Held)>), |references| {
                                (references).write(Map::new())
                            });
                            let mut ordinary: i32 = 9;
                            if (hit != 0) {
                                {
                                    let mut __v: (BidirectionalIterator<(i32, Held)>, bool) =
                                        ZeroInitialization::zero_init();
                                    {
                                        let __args = (<LvalueRef<i32>>::bind(&mut ordinary),);
                                        (&raw mut __v).write(
                                            (*(&mut references).bind_lvalue().as_ptr())
                                                .try_emplace(
                                                    copy_constructed(
                                                        (&mut key)
                                                            .bind_lvalue_const()
                                                            .as_const_ptr(),
                                                    ),
                                                    || {
                                                        map_emplace_constructed::<
                                                            Held,
                                                            CxxAllocator<(i32, Held)>,
                                                            _,
                                                            _,
                                                        >(
                                                            __args
                                                        )
                                                    },
                                                ),
                                        )
                                    };
                                };
                            }
                            before =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4));
                            index = 0;
                            let mut value: i32 = 0;
                            {
                                temporary!(__tmp_59: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                                temporary!(__tmp_60: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                                {
                                    {
                                        let mut __v: (BidirectionalIterator<(i32, Held)>, bool) =
                                            ZeroInitialization::zero_init();
                                        {
                                            let __args =
                                                (<LvalueRef<i32>>::bind(if (choose != 0) {
                                                    (&mut (*(*(temporary!(
                                                        __tmp_59,
                                                        (&raw mut __tmp_59).write(Some(
                                                            new_object::<Temporary, _, _>(())
                                                        ))
                                                    ))
                                                    .bind_lvalue_const()
                                                    .as_const_ptr())
                                                    .as_deref()
                                                    .map_or(::std::ptr::null_mut(), |v| {
                                                        v as *const Temporary as *mut Temporary
                                                    }))
                                                    .n
                                                        as *mut i32)
                                                } else {
                                                    (&mut (*(*(temporary!(
                                                        __tmp_60,
                                                        (&raw mut __tmp_60).write(Some(
                                                            new_object::<Temporary, _, _>(())
                                                        ))
                                                    ))
                                                    .bind_lvalue_const()
                                                    .as_const_ptr())
                                                    .as_deref()
                                                    .map_or(::std::ptr::null_mut(), |v| {
                                                        v as *const Temporary as *mut Temporary
                                                    }))
                                                    .data
                                                        [(index.postfix_inc()) as usize]
                                                        as *mut i32)
                                                }),);
                                            (&raw mut __v).write(
                                                (*(&mut references).bind_lvalue().as_ptr())
                                                    .try_emplace(
                                                        copy_constructed(
                                                            (&mut key)
                                                                .bind_lvalue_const()
                                                                .as_const_ptr(),
                                                        ),
                                                        || {
                                                            map_emplace_constructed::<
                                                                Held,
                                                                CxxAllocator<(i32, Held)>,
                                                                _,
                                                                _,
                                                            >(
                                                                __args
                                                            )
                                                        },
                                                    ),
                                            )
                                        };
                                    };
                                    value = (*(*(((*(&mut references).bind_lvalue().as_ptr())
                                        .subscript(
                                            &*(&mut key).bind_lvalue_const().as_const_ptr(),
                                            || <Held>::default_constructed(),
                                        ))
                                    .as_ptr()
                                        as *mut Held))
                                        .ptr)
                                }
                            };
                            assert!(
                                (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut temporary_calls_4
                                )) == ((before) + (1)))
                                    && ((index) == (if (choose != 0) { 0 } else { 1 })))
                            );
                            assert!(
                                ((value)
                                    == (if (hit != 0) {
                                        9
                                    } else {
                                        if (choose != 0) { 5 } else { 6 }
                                    }))
                            );
                            object!(owners, (Map<i32, (i32, Held)>), |owners| (owners)
                                .write(Map::new()));
                            {
                                temporary!(__tmp_61: Owner = ZeroInitialization::zero_init());
                                {
                                    {
                                        let mut __v: (BidirectionalIterator<(i32, Held)>, bool) =
                                            ZeroInitialization::zero_init();
                                        {
                                            let __args = (<LvalueRef<Const<i32>>>::bind(
                                                ((Owner::value(LvalueRef::bind(
                                                    &mut (*(temporary!(
                                                        __tmp_61,
                                                        Owner::constructor_1(&raw mut __tmp_61)
                                                    ))),
                                                )))
                                                .as_ptr()
                                                    as *const i32),
                                            ),);
                                            (&raw mut __v).write(
                                                (*(&mut owners).bind_lvalue().as_ptr())
                                                    .try_emplace(
                                                        copy_constructed(
                                                            (&mut key)
                                                                .bind_lvalue_const()
                                                                .as_const_ptr(),
                                                        ),
                                                        || {
                                                            map_emplace_constructed::<
                                                                Held,
                                                                CxxAllocator<(i32, Held)>,
                                                                _,
                                                                _,
                                                            >(
                                                                __args
                                                            )
                                                        },
                                                    ),
                                            )
                                        };
                                    };
                                    value = (*(*(((*(&mut owners).bind_lvalue().as_ptr())
                                        .subscript(
                                            &*(&mut key).bind_lvalue_const().as_const_ptr(),
                                            || <Held>::default_constructed(),
                                        ))
                                    .as_ptr()
                                        as *mut Held))
                                        .ptr)
                                }
                            };
                            assert!(((value) == (5)));
                        }
                        choose.prefix_inc();
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    object!(
        move_only,
        (Map<i32, (i32, (Option<Box<Noncopy>>, i32))>),
        |move_only| (move_only).write(Map::new())
    );
    object!(
        move_new,
        (
            (
                BidirectionalIterator<(i32, (Option<Box<Noncopy>>, i32))>,
                bool
            )
        ),
        |move_new| {
            temporary!(__tmp_62: Option<Box<Noncopy>> = ZeroInitialization::zero_init());
            temporary!(__tmp_63: i32 = ZeroInitialization::zero_init());
            {
                let __args = (
                    <RvalueRef<Option<Box<Noncopy>>>>::bind(temporary!(
                        __tmp_62,
                        (&raw mut __tmp_62).write(Some(new_object::<Noncopy, _, _>(())))
                    )),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_63 = 7)),
                );
                (move_new).write((*(&mut move_only).bind_lvalue().as_ptr()).try_emplace(
                    copy_constructed((&mut key).bind_lvalue_const().as_const_ptr()),
                    || {
                        map_emplace_constructed::<
                            (Option<Box<Noncopy>>, i32),
                            CxxAllocator<(i32, (Option<Box<Noncopy>>, i32))>,
                            _,
                            _,
                        >(__args)
                    },
                ))
            }
        }
    );
    object!(
        move_hit,
        (
            (
                BidirectionalIterator<(i32, (Option<Box<Noncopy>>, i32))>,
                bool
            )
        ),
        |move_hit| {
            temporary!(__tmp_64: Option<Box<Noncopy>> = ZeroInitialization::zero_init());
            temporary!(__tmp_65: i32 = ZeroInitialization::zero_init());
            {
                let __args = (
                    <RvalueRef<Option<Box<Noncopy>>>>::bind(temporary!(
                        __tmp_64,
                        (&raw mut __tmp_64).write(Some(new_object::<Noncopy, _, _>(())))
                    )),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_65 = 9)),
                );
                (move_hit).write((*(&mut move_only).bind_lvalue().as_ptr()).try_emplace(
                    copy_constructed((&mut key).bind_lvalue_const().as_const_ptr()),
                    || {
                        map_emplace_constructed::<
                            (Option<Box<Noncopy>>, i32),
                            CxxAllocator<(i32, (Option<Box<Noncopy>>, i32))>,
                            _,
                            _,
                        >(__args)
                    },
                ))
            }
        }
    );
    assert!(
        ((*(((&raw const (*(&mut move_new).bind_lvalue_const().as_const_ptr()).1)
            .bind_lvalue_const())
        .as_ptr() as *mut bool))
            && (!(*(((&raw const (*(&mut move_hit).bind_lvalue_const().as_const_ptr()).1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool))))
    );
    {
        temporary!(__tmp_66: *mut (i32, (Option<Box<Noncopy>>, i32)) = ZeroInitialization::zero_init());
        temporary!(__tmp_67: *mut (i32, (Option<Box<Noncopy>>, i32)) = ZeroInitialization::zero_init());
        assert!(
            ((((*(*(&mut (*(((&raw const (*(&mut (*(((&raw const (*(*temporary!(
                __tmp_66,
                (&raw mut __tmp_66).write(
                    Indirection::indirection(
                        (&mut (*(((&raw const (*(&mut move_new)
                            .bind_lvalue_const()
                            .as_const_ptr())
                        .0)
                            .bind_lvalue_const())
                        .as_ptr()
                            as *mut BidirectionalIterator<(i32, (Option<Box<Noncopy>>, i32))>)))
                            .bind_lvalue_const()
                    )
                    .as_ptr()
                )
            ))
            .bind_lvalue_const()
            .as_const_ptr())
            .1)
                .bind_lvalue_const())
            .as_ptr()
                as *mut (Option<Box<Noncopy>>, i32))))
                .bind_lvalue_const()
                .as_const_ptr())
            .0)
                .bind_lvalue_const())
            .as_ptr() as *mut Option<Box<Noncopy>>)))
                .bind_lvalue_const()
                .as_const_ptr())
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const Noncopy
                as *mut Noncopy))
            .n) == (5))
                && ((*(((&raw const (*(&mut (*(((&raw const (*(*temporary!(
                    __tmp_67,
                    (&raw mut __tmp_67).write(
                        Indirection::indirection(
                            (&mut (*(((&raw const (*(&mut move_hit)
                                .bind_lvalue_const()
                                .as_const_ptr())
                            .0)
                                .bind_lvalue_const())
                            .as_ptr()
                                as *mut BidirectionalIterator<(
                                    i32,
                                    (Option<Box<Noncopy>>, i32)
                                )>)))
                                .bind_lvalue_const()
                        )
                        .as_ptr()
                    )
                ))
                .bind_lvalue_const()
                .as_const_ptr())
                .1)
                    .bind_lvalue_const())
                .as_ptr()
                    as *mut (Option<Box<Noncopy>>, i32))))
                    .bind_lvalue_const()
                    .as_const_ptr())
                .1)
                    .bind_lvalue_const())
                .as_ptr() as *mut i32))
                    == (7)))
        )
    };
    object!(strings, (Map<i32, (i32, Vec<libc::c_char>)>), |strings| {
        (strings).write(Map::new())
    });
    object!(text, (Vec<libc::c_char>), |text| (text).write(
        std::slice::from_raw_parts(
            (c"value".as_ptr()),
            (0..)
                .take_while(|&i| *(c"value".as_ptr()).add(i) != 0)
                .count()
                + 1
        )
        .to_vec(),
    ));
    {
        let mut __v: (BidirectionalIterator<(i32, Vec<libc::c_char>)>, bool) =
            ZeroInitialization::zero_init();
        {
            let __args =
                ((c"original".as_ptr().cast::<[libc::c_char; 9]>() as *const [libc::c_char; 9]),);
            (&raw mut __v).write((*(&mut strings).bind_lvalue().as_ptr()).try_emplace(
                copy_constructed((&mut key).bind_lvalue_const().as_const_ptr()),
                || {
                    map_emplace_constructed::<
                        Vec<libc::c_char>,
                        CxxAllocator<(i32, Vec<libc::c_char>)>,
                        _,
                        _,
                    >(__args)
                },
            ))
        };
    };
    object!(
        string_hit,
        ((BidirectionalIterator<(i32, Vec<libc::c_char>)>, bool)),
        |string_hit| {
            let __args = (<RvalueRef<Vec<libc::c_char>>>::bind(
                &mut (*({
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)).prefix_inc();
                    &mut text
                })),
            ),);
            (string_hit).write((*(&mut strings).bind_lvalue().as_ptr()).try_emplace(
                copy_constructed((&mut key).bind_lvalue_const().as_const_ptr()),
                || {
                    map_emplace_constructed::<
                        Vec<libc::c_char>,
                        CxxAllocator<(i32, Vec<libc::c_char>)>,
                        _,
                        _,
                    >(__args)
                },
            ))
        }
    );
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)) == (3))
            && (!(*(((&raw const (*(&mut string_hit).bind_lvalue_const().as_const_ptr()).1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool))))
            && (*(&mut text).bind_lvalue_const().as_const_ptr() == {
                std::slice::from_raw_parts(
                    (c"value".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"value".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            }))
    );
    key.prefix_inc();
    object!(
        string_new,
        ((BidirectionalIterator<(i32, Vec<libc::c_char>)>, bool)),
        |string_new| {
            let __args = (<RvalueRef<Vec<libc::c_char>>>::bind(
                &mut (*({
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)).prefix_inc();
                    &mut text
                })),
            ),);
            (string_new).write((*(&mut strings).bind_lvalue().as_ptr()).try_emplace(
                copy_constructed((&mut key).bind_lvalue_const().as_const_ptr()),
                || {
                    map_emplace_constructed::<
                        Vec<libc::c_char>,
                        CxxAllocator<(i32, Vec<libc::c_char>)>,
                        _,
                        _,
                    >(__args)
                },
            ))
        }
    );
    {
        temporary!(__tmp_68: *mut (i32, Vec<libc::c_char>) = ZeroInitialization::zero_init());
        assert!(
            ((((*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)) == (4))
                && (*(((&raw const (*(&mut string_new).bind_lvalue_const().as_const_ptr()).1)
                    .bind_lvalue_const())
                .as_ptr() as *mut bool)))
                && (*(&mut (*(((&raw const (*(*temporary!(
                    __tmp_68,
                    (&raw mut __tmp_68).write(
                        Indirection::indirection(
                            (&mut (*(((&raw const (*(&mut string_new)
                                .bind_lvalue_const()
                                .as_const_ptr())
                            .0)
                                .bind_lvalue_const())
                            .as_ptr()
                                as *mut BidirectionalIterator<(i32, Vec<libc::c_char>)>)))
                                .bind_lvalue_const()
                        )
                        .as_ptr()
                    )
                ))
                .bind_lvalue_const()
                .as_const_ptr())
                .1)
                    .bind_lvalue_const())
                .as_ptr() as *mut Vec<libc::c_char>)))
                    .bind_lvalue_const()
                    .as_const_ptr()
                    == {
                        std::slice::from_raw_parts(
                            (c"value".as_ptr()),
                            (0..)
                                .take_while(|&i| *(c"value".as_ptr()).add(i) != 0)
                                .count()
                                + 1,
                        )
                        .to_vec()
                    }))
        )
    };
    return 0;
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(), OrphanRuleMarker> for Temporary {
    unsafe fn construct_from(p: *mut Self, __args: ()) {
        let () = __args;
        &({
            let __p: *mut Self = ((p as *const ::libc::c_void).cast_mut()).cast();
            Temporary::constructor_1(__p);
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, Self)>,
        (LvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for Item
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Self)>>,
        p: *mut Self,
        __args: (LvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Self)>);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let args_3 = (args_3.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Item::constructor_2(__p, LvalueRef::bind(args_2), (*args_3));
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<(i32, Self)>, (LvalueRef<i32>,), OrphanRuleMarker>
    for Held
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Self)>>,
        p: *mut Self,
        __args: (LvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Self)>);
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Held::constructor_2(__p, LvalueRef::bind(args));
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<(i32, Self)>, (RvalueRef<i32>,), OrphanRuleMarker>
    for Held
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Self)>>,
        p: *mut Self,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Self)>);
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Held::constructor_2(__p, LvalueRef::bind(args));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, Self)>,
        (*mut [i32; 2], RvalueRef<i32>),
        OrphanRuleMarker,
    > for Held
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Self)>>,
        p: *mut Self,
        __args: (*mut [i32; 2], RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Self)>);
        let args_3 = (args_3.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Held::constructor_3(__p, args_2, (*args_3));
            __p
        });
    }
}
impl ConstructibleFrom<(), OrphanRuleMarker> for Nested {
    unsafe fn construct_from(p: *mut Self, __args: ()) {
        let () = __args;
        &({
            let __p: *mut Self = ((p as *const ::libc::c_void).cast_mut()).cast();
            Nested::constructor_1(__p);
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<Option<Box<Temporary>>>,), OrphanRuleMarker>
    for Option<Box<Temporary>>
{
    unsafe fn construct_from(
        p: *mut Option<Box<Temporary>>,
        __args: (RvalueRef<Option<Box<Temporary>>>,),
    ) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Option<Box<Temporary>>);
        &({
            let __p: *mut Option<Box<Temporary>> = ((p as *const ::libc::c_void).cast_mut()).cast();
            (__p).write((*(args).bind_rvalue().as_ptr()).take());
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<CxxAllocator<(i32, Self)>, (LvalueRef<Const<i32>>,), OrphanRuleMarker>
    for Held
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Self)>>,
        p: *mut Self,
        __args: (LvalueRef<Const<i32>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Self)>);
        let args = (args.as_ptr() as *const i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Held::constructor_2(__p, LvalueRef::bind(args));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, (Option<Box<Noncopy>>, i32))>,
        (RvalueRef<Option<Box<Noncopy>>>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for (Option<Box<Noncopy>>, i32)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, (Option<Box<Noncopy>>, i32))>>,
        p: *mut (Option<Box<Noncopy>>, i32),
        __args: (RvalueRef<Option<Box<Noncopy>>>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, (Option<Box<Noncopy>>, i32))>);
        let args_2 = (args_2.as_ptr() as *mut Option<Box<Noncopy>>);
        let args_3 = (args_3.as_ptr() as *mut i32);
        &({
            let __p: *mut (Option<Box<Noncopy>>, i32) = (p as *mut ::libc::c_void).cast();
            {
                <Option<Box<Noncopy>> as ConstructibleFrom<_, _>>::construct_from(
                    &raw mut (*(__p)).0,
                    (args_2).bind_rvalue(),
                );
                <i32 as ConstructibleFrom<_, _>>::construct_from(
                    &raw mut (*(__p)).1,
                    (args_3).bind_rvalue(),
                )
            };
            __p
        });
    }
}
impl ConstructibleFrom<(), OrphanRuleMarker> for Noncopy {
    unsafe fn construct_from(p: *mut Self, __args: ()) {
        let () = __args;
        &({
            let __p: *mut Self = ((p as *const ::libc::c_void).cast_mut()).cast();
            (__p).write(<Self>::default());
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, Vec<libc::c_char>)>,
        (*const [libc::c_char; 9],),
        OrphanRuleMarker,
    > for Vec<libc::c_char>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Vec<libc::c_char>)>>,
        p: *mut Vec<libc::c_char>,
        __args: (*const [libc::c_char; 9],),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Vec<libc::c_char>)>);
        &({
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            {
                let mut __tmp_69 = { (*args).as_ptr() };
                (__p).write(
                    std::slice::from_raw_parts(
                        (__tmp_69),
                        (0..).take_while(|&i| *(__tmp_69).add(i) != 0).count() + 1,
                    )
                    .to_vec(),
                )
            };
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, Vec<libc::c_char>)>,
        (RvalueRef<Vec<libc::c_char>>,),
        OrphanRuleMarker,
    > for Vec<libc::c_char>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Vec<libc::c_char>)>>,
        p: *mut Vec<libc::c_char>,
        __args: (RvalueRef<Vec<libc::c_char>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Vec<libc::c_char>)>);
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        &({
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            (__p).write(std::mem::replace(
                &mut *(args).bind_rvalue().as_ptr(),
                vec![0],
            ));
            __p
        });
    }
}
impl Constructor<()> for Item {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<()> for Held {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const made_0);
    std::cell::LazyCell::force(&*&raw const visits_1);
    std::cell::LazyCell::force(&*&raw const temporary_calls_4);
    std::cell::LazyCell::force(&*&raw const global_values_7);
    std::cell::LazyCell::force(&*&raw const global_key_8);
    std::cell::LazyCell::force(&*&raw const conditional_key_9);
    std::cell::LazyCell::force(&*&raw const owned_key_10);
    std::cell::LazyCell::force(&*&raw const global_a_11);
    std::cell::LazyCell::force(&*&raw const global_b_12);
    std::cell::LazyCell::force(&*&raw const global_choose_13);
    std::cell::LazyCell::force(&*&raw const global_temporary_14);
    std::cell::LazyCell::force(&*&raw const global_conditional_15);
    std::cell::LazyCell::force(&*&raw const global_owned_16);
}
