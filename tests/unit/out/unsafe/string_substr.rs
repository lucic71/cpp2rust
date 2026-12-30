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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Text {
    pub value: LvalueRef<Vec<libc::c_char>>,
}
pub unsafe fn receiver_0(
    mut s: LvalueRef<Vec<libc::c_char>>,
    mut calls: LvalueRef<i32>,
) -> LvalueRef<Vec<libc::c_char>> {
    (*calls).prefix_inc();
    return (s).bind_lvalue();
}
pub unsafe fn temporary_1(__return: *mut Vec<libc::c_char>, mut calls: LvalueRef<i32>) {
    (*calls).prefix_inc();
    (__return).write(
        std::slice::from_raw_parts(
            (c"hello".as_ptr()),
            (0..)
                .take_while(|&i| *(c"hello".as_ptr()).add(i) != 0)
                .count()
                + 1,
        )
        .to_vec(),
    );
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(s, (Vec<libc::c_char>), |s| (s).write(
        std::slice::from_raw_parts(
            (c"hello".as_ptr()),
            (0..)
                .take_while(|&i| *(c"hello".as_ptr()).add(i) != 0)
                .count()
                + 1
        )
        .to_vec(),
    ));
    let mut calls: i32 = 0;
    object!(out, (Vec<libc::c_char>), |out| match (
        <LvalueRef<Const<Vec<libc::c_char>>>>::bind(
            (((receiver_0(
                <LvalueRef<Vec<libc::c_char>>>::bind(&mut s),
                <LvalueRef<i32>>::bind(&mut calls),
            ))
            .as_ptr() as *mut Vec<libc::c_char>) as *const Vec<libc::c_char>)
        ),
        { (calls as usize) },
    ) {
        (__tmp_0, mut __tmp_1) => {
            {
                let __s = &*(__tmp_0.as_ptr() as *const Vec<libc::c_char>)
                    .bind_lvalue_const()
                    .as_const_ptr();
                let __range = (__tmp_1)..::std::cmp::min((__tmp_1) + (2_usize), __s.len() - 1);
                let mut __tmp1 = __s[__range].to_vec();
                __tmp1.push(0);
                (out).write(__tmp1)
            }
        }
    });
    libc::printf(
        c"receiver: %s %d\n".as_ptr() as *const libc::c_char,
        ((&*(&mut out).bind_lvalue_const().as_const_ptr()).as_ptr()),
        (calls),
    );
    calls = 0;
    {
        temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
        match (<LvalueRef<Vec<libc::c_char>>>::bind(
            (temporary!(__tmp_3, {
                let __s = &*(temporary!(
                    __tmp_4,
                    temporary_1(&raw mut __tmp_4, <LvalueRef<i32>>::bind(&mut calls),)
                ))
                .bind_lvalue_const()
                .as_const_ptr();
                let __range = (1_usize)..::std::cmp::min((1_usize) + (2_usize), __s.len() - 1);
                let mut __tmp1 = __s[__range].to_vec();
                __tmp1.push(0);
                (&raw mut __tmp_3).write(__tmp1)
            }) as *mut Vec<libc::c_char>),
        ),)
        {
            (__tmp_2,) => {
                let __value: Vec<libc::c_char> = std::mem::replace(
                    &mut *(__tmp_2.as_ptr() as *mut Vec<libc::c_char>)
                        .bind_rvalue()
                        .as_ptr(),
                    vec![0],
                );
                let __this = (&mut out).bind_lvalue().as_ptr();
                *__this = __value;
                __this.bind_lvalue()
            }
        }
    };
    libc::printf(
        c"temporary: %s %d\n".as_ptr() as *const libc::c_char,
        ((&*(&mut out).bind_lvalue_const().as_const_ptr()).as_ptr()),
        (calls),
    );
    {
        temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
        match (<LvalueRef<Vec<libc::c_char>>>::bind(
            (temporary!(__tmp_6, {
                let mut __tmp_7 = {
                    ({
                        (*(((&mut *(&mut s).bind_lvalue().as_ptr())
                            .as_mut_ptr()
                            .add((0_usize))
                            .bind_lvalue())
                        .as_ptr() as *mut libc::c_char)) = ('j' as libc::c_char);
                        0
                    } as usize)
                };
                let __s = &*(&mut s).bind_lvalue_const().as_const_ptr();
                let __range = (__tmp_7)..::std::cmp::min((__tmp_7) + (2_usize), __s.len() - 1);
                let mut __tmp1 = __s[__range].to_vec();
                __tmp1.push(0);
                (&raw mut __tmp_6).write(__tmp1)
            }) as *mut Vec<libc::c_char>),
        ),)
        {
            (__tmp_5,) => {
                let __value: Vec<libc::c_char> = std::mem::replace(
                    &mut *(__tmp_5.as_ptr() as *mut Vec<libc::c_char>)
                        .bind_rvalue()
                        .as_ptr(),
                    vec![0],
                );
                let __this = (&mut out).bind_lvalue().as_ptr();
                *__this = __value;
                __this.bind_lvalue()
            }
        }
    };
    libc::printf(
        c"position mutation: %s %s\n".as_ptr() as *const libc::c_char,
        ((&*(&mut out).bind_lvalue_const().as_const_ptr()).as_ptr()),
        ((&*(&mut s).bind_lvalue_const().as_const_ptr()).as_ptr()),
    );
    {
        temporary!(__tmp_9: Vec<libc::c_char> = ZeroInitialization::zero_init());
        match (<LvalueRef<Vec<libc::c_char>>>::bind(
            (temporary!(__tmp_9, {
                let __s = &*(&mut s).bind_lvalue_const().as_const_ptr();
                let __range = (0_usize)
                    ..::std::cmp::min(
                        (0_usize)
                            + ({
                                (*(((&mut *(&mut s).bind_lvalue().as_ptr())
                                    .as_mut_ptr()
                                    .add((1_usize))
                                    .bind_lvalue())
                                .as_ptr()
                                    as *mut libc::c_char)) = ('a' as libc::c_char);
                                2
                            } as usize),
                        __s.len() - 1,
                    );
                let mut __tmp1 = __s[__range].to_vec();
                __tmp1.push(0);
                (&raw mut __tmp_9).write(__tmp1)
            }) as *mut Vec<libc::c_char>),
        ),)
        {
            (__tmp_8,) => {
                let __value: Vec<libc::c_char> = std::mem::replace(
                    &mut *(__tmp_8.as_ptr() as *mut Vec<libc::c_char>)
                        .bind_rvalue()
                        .as_ptr(),
                    vec![0],
                );
                let __this = (&mut out).bind_lvalue().as_ptr();
                *__this = __value;
                __this.bind_lvalue()
            }
        }
    };
    libc::printf(
        c"count mutation: %s %s\n".as_ptr() as *const libc::c_char,
        ((&*(&mut out).bind_lvalue_const().as_const_ptr()).as_ptr()),
        ((&*(&mut s).bind_lvalue_const().as_const_ptr()).as_ptr()),
    );
    (*(((&mut *(&mut out).bind_lvalue().as_ptr())
        .as_mut_ptr()
        .add((0_usize))
        .bind_lvalue())
    .as_ptr() as *mut libc::c_char)) = ('X' as libc::c_char);
    (*(((&mut *(&mut s).bind_lvalue().as_ptr())
        .as_mut_ptr()
        .add((1_usize))
        .bind_lvalue())
    .as_ptr() as *mut libc::c_char)) = ('b' as libc::c_char);
    libc::printf(
        c"independent: %s %s\n".as_ptr() as *const libc::c_char,
        ((&*(&mut out).bind_lvalue_const().as_const_ptr()).as_ptr()),
        ((&*(&mut s).bind_lvalue_const().as_const_ptr()).as_ptr()),
    );
    let mut p: *const Vec<libc::c_char> = (&mut s as *mut Vec<libc::c_char>).cast_const();
    {
        temporary!(__tmp_11: Vec<libc::c_char> = ZeroInitialization::zero_init());
        match (<LvalueRef<Vec<libc::c_char>>>::bind(
            (temporary!(__tmp_11, {
                let __s = &*(p).bind_lvalue_const().as_const_ptr();
                let __range = (1_usize)..::std::cmp::min((1_usize) + (2_usize), __s.len() - 1);
                let mut __tmp1 = __s[__range].to_vec();
                __tmp1.push(0);
                (&raw mut __tmp_11).write(__tmp1)
            }) as *mut Vec<libc::c_char>),
        ),)
        {
            (__tmp_10,) => {
                let __value: Vec<libc::c_char> = std::mem::replace(
                    &mut *(__tmp_10.as_ptr() as *mut Vec<libc::c_char>)
                        .bind_rvalue()
                        .as_ptr(),
                    vec![0],
                );
                let __this = (&mut out).bind_lvalue().as_ptr();
                *__this = __value;
                __this.bind_lvalue()
            }
        }
    };
    libc::printf(
        c"pointer: %s\n".as_ptr() as *const libc::c_char,
        ((&*(&mut out).bind_lvalue_const().as_const_ptr()).as_ptr()),
    );
    {
        temporary!(__tmp_15: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_14: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: Vec<libc::c_char> = ZeroInitialization::zero_init());
        match (<LvalueRef<Vec<libc::c_char>>>::bind(
            (temporary!(__tmp_13, {
                let __s = &*(temporary!(__tmp_14, {
                    let __s = &*(temporary!(
                        __tmp_15,
                        (&raw mut __tmp_15).write(
                            std::slice::from_raw_parts(
                                (c"hello".as_ptr()),
                                (0..)
                                    .take_while(|&i| *(c"hello".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec(),
                        )
                    ))
                    .bind_lvalue_const()
                    .as_const_ptr();
                    let __range = (1_usize)..::std::cmp::min((1_usize) + (3_usize), __s.len() - 1);
                    let mut __tmp1 = __s[__range].to_vec();
                    __tmp1.push(0);
                    (&raw mut __tmp_14).write(__tmp1)
                }))
                .bind_lvalue_const()
                .as_const_ptr();
                let __range = (1_usize)..::std::cmp::min((1_usize) + (1_usize), __s.len() - 1);
                let mut __tmp1 = __s[__range].to_vec();
                __tmp1.push(0);
                (&raw mut __tmp_13).write(__tmp1)
            }) as *mut Vec<libc::c_char>),
        ),)
        {
            (__tmp_12,) => {
                let __value: Vec<libc::c_char> = std::mem::replace(
                    &mut *(__tmp_12.as_ptr() as *mut Vec<libc::c_char>)
                        .bind_rvalue()
                        .as_ptr(),
                    vec![0],
                );
                let __this = (&mut out).bind_lvalue().as_ptr();
                *__this = __value;
                __this.bind_lvalue()
            }
        }
    };
    libc::printf(
        c"nested: %s\n".as_ptr() as *const libc::c_char,
        ((&*(&mut out).bind_lvalue_const().as_const_ptr()).as_ptr()),
    );
    {
        temporary!(__tmp_17: Vec<libc::c_char> = ZeroInitialization::zero_init());
        match (<LvalueRef<Vec<libc::c_char>>>::bind(
            (temporary!(__tmp_17, {
                let mut __tmp_18 = { ((&*(&mut s).bind_lvalue_const().as_const_ptr()).len() - 1) };
                let __s = &*(&mut s).bind_lvalue_const().as_const_ptr();
                let __range = (__tmp_18)..::std::cmp::min((__tmp_18) + (0_usize), __s.len() - 1);
                let mut __tmp1 = __s[__range].to_vec();
                __tmp1.push(0);
                (&raw mut __tmp_17).write(__tmp1)
            }) as *mut Vec<libc::c_char>),
        ),)
        {
            (__tmp_16,) => {
                let __value: Vec<libc::c_char> = std::mem::replace(
                    &mut *(__tmp_16.as_ptr() as *mut Vec<libc::c_char>)
                        .bind_rvalue()
                        .as_ptr(),
                    vec![0],
                );
                let __this = (&mut out).bind_lvalue().as_ptr();
                *__this = __value;
                __this.bind_lvalue()
            }
        }
    };
    libc::printf(
        c"empty: %zu\n".as_ptr() as *const libc::c_char,
        ((&*(&mut out).bind_lvalue_const().as_const_ptr()).len() - 1),
    );
    object!(field, (Vec<libc::c_char>), |field| (field).write(
        std::slice::from_raw_parts(
            (c"hello".as_ptr()),
            (0..)
                .take_while(|&i| *(c"hello".as_ptr()).add(i) != 0)
                .count()
                + 1
        )
        .to_vec(),
    ));
    let mut text: Text = Text {
        value: <LvalueRef<Vec<libc::c_char>>>::bind(&mut field),
    };
    {
        temporary!(__tmp_20: Vec<libc::c_char> = ZeroInitialization::zero_init());
        match (<LvalueRef<Vec<libc::c_char>>>::bind(
            (temporary!(__tmp_20, {
                let __s = &*(text.value.as_ptr() as *mut Vec<libc::c_char>)
                    .bind_lvalue_const()
                    .as_const_ptr();
                let __range = (1_usize)..::std::cmp::min((1_usize) + (2_usize), __s.len() - 1);
                let mut __tmp1 = __s[__range].to_vec();
                __tmp1.push(0);
                (&raw mut __tmp_20).write(__tmp1)
            }) as *mut Vec<libc::c_char>),
        ),)
        {
            (__tmp_19,) => {
                let __value: Vec<libc::c_char> = std::mem::replace(
                    &mut *(__tmp_19.as_ptr() as *mut Vec<libc::c_char>)
                        .bind_rvalue()
                        .as_ptr(),
                    vec![0],
                );
                let __this = (&mut out).bind_lvalue().as_ptr();
                *__this = __value;
                __this.bind_lvalue()
            }
        }
    };
    libc::printf(
        c"field: %s %s\n".as_ptr() as *const libc::c_char,
        ((&*(&mut out).bind_lvalue_const().as_const_ptr()).as_ptr()),
        ((&*(text.value.as_ptr() as *mut Vec<libc::c_char>)
            .bind_lvalue_const()
            .as_const_ptr())
            .as_ptr()),
    );
    object!(strings, (CxxVector<Vec<libc::c_char>>), |strings| {
        temporary!(__tmp_21: [ Vec<libc::c_char> ; 2] = ZeroInitialization::zero_init());
        Constructor::construct(
            (strings),
            ((&mut (CxxInitializerList::new(
                (temporary!(__tmp_21, {
                    (&raw mut (*&raw mut __tmp_21)[0]).write(
                        std::slice::from_raw_parts(
                            (c"hello".as_ptr()),
                            (0..)
                                .take_while(|&i| *(c"hello".as_ptr()).add(i) != 0)
                                .count()
                                + 1,
                        )
                        .to_vec(),
                    );
                    (&raw mut (*&raw mut __tmp_21)[1]).write(
                        std::slice::from_raw_parts(
                            (c"world".as_ptr()),
                            (0..)
                                .take_while(|&i| *(c"world".as_ptr()).add(i) != 0)
                                .count()
                                + 1,
                        )
                        .to_vec(),
                    );
                }))
                .bind_lvalue_const()
                .as_const_ptr()
                .cast::<Vec<libc::c_char>>(),
                2,
            )))
                .bind_parameter_object(),),
        )
    });
    let mut index: usize = 0_usize;
    {
        temporary!(__tmp_23: Vec<libc::c_char> = ZeroInitialization::zero_init());
        match (<LvalueRef<Vec<libc::c_char>>>::bind(
            (temporary!(__tmp_23, {
                let __s =
                    &*((CxxVector::element((&mut strings).bind_lvalue(), (index.postfix_inc())))
                        .as_ptr() as *mut Vec<libc::c_char>)
                        .bind_lvalue_const()
                        .as_const_ptr();
                let __range = (1_usize)..::std::cmp::min((1_usize) + (2_usize), __s.len() - 1);
                let mut __tmp1 = __s[__range].to_vec();
                __tmp1.push(0);
                (&raw mut __tmp_23).write(__tmp1)
            }) as *mut Vec<libc::c_char>),
        ),)
        {
            (__tmp_22,) => {
                let __value: Vec<libc::c_char> = std::mem::replace(
                    &mut *(__tmp_22.as_ptr() as *mut Vec<libc::c_char>)
                        .bind_rvalue()
                        .as_ptr(),
                    vec![0],
                );
                let __this = (&mut out).bind_lvalue().as_ptr();
                *__this = __value;
                __this.bind_lvalue()
            }
        }
    };
    libc::printf(
        c"element: %s %zu\n".as_ptr() as *const libc::c_char,
        ((&*(&mut out).bind_lvalue_const().as_const_ptr()).as_ptr()),
        (index),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
