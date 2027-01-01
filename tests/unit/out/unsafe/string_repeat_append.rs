#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn append_to_reference_0(mut s: LvalueRef<Vec<libc::c_char>>) {
    {
        let __s = &mut *(s.as_ptr() as *mut Vec<libc::c_char>)
            .bind_lvalue()
            .as_ptr();
        __s.splice(
            __s.len() - 1..__s.len() - 1,
            ::std::vec::from_elem(('r' as libc::c_char), (1_usize) as usize),
        );
        (&raw mut *__s).bind_lvalue()
    };
}
pub unsafe fn append_and_get_1(mut s: LvalueRef<Vec<libc::c_char>>) -> libc::c_char {
    {
        let __c: libc::c_char = ('n' as libc::c_char);
        let __s = &mut *(s.as_ptr() as *mut Vec<libc::c_char>)
            .bind_lvalue()
            .as_ptr();
        __s.pop();
        __s.push(__c);
        __s.push(0)
    };
    return ('q' as libc::c_char);
}
pub unsafe fn modify_from_own_size_2() {
    object!(s, (Vec<libc::c_char>), |s| (s).write(vec![0]));
    {
        let __c: libc::c_char = (((('a' as libc::c_char) as usize)
            .wrapping_add(((&*(&mut s).bind_lvalue_const().as_const_ptr()).len() - 1)))
            as libc::c_char);
        let __s = &mut *(&mut s).bind_lvalue().as_ptr();
        __s.pop();
        __s.push(__c);
        __s.push(0)
    };
    {
        let __c: libc::c_char = (((('a' as libc::c_char) as usize)
            .wrapping_add(((&*(&mut s).bind_lvalue_const().as_const_ptr()).len() - 1)))
            as libc::c_char);
        let __s = &mut *(&mut s).bind_lvalue().as_ptr();
        __s.pop();
        __s.push(__c);
        __s.push(0)
    };
    {
        let __c: libc::c_char = ((&mut *(&mut s).bind_lvalue().as_ptr())
            .as_mut_ptr()
            .add((0_usize))
            .bind_lvalue()
            .read());
        let __s = &mut *(&mut s).bind_lvalue().as_ptr();
        __s.pop();
        __s.push(__c);
        __s.push(0)
    };
    assert!(
        (*(&mut s).bind_lvalue_const().as_const_ptr() == {
            std::slice::from_raw_parts(
                (c"aba".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"aba".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    {
        let __n: usize =
            (((&*(&mut s).bind_lvalue_const().as_const_ptr()).len() - 1).wrapping_sub(1_usize));
        let __s = &mut *(&mut s).bind_lvalue().as_ptr();
        __s.pop();
        __s.resize(__n, 0);
        __s.push(0)
    };
    assert!(
        ((*(&mut s).bind_lvalue_const().as_const_ptr() == {
            std::slice::from_raw_parts(
                (c"ab".as_ptr()),
                (0..).take_while(|&i| *(c"ab".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec()
        }) && (((&*(&mut s).bind_lvalue_const().as_const_ptr()).len() - 1) == (2_usize)))
    );
    let mut p: *mut Vec<libc::c_char> = (&mut s as *mut Vec<libc::c_char>);
    {
        let __c: libc::c_char = (((('a' as libc::c_char) as usize)
            .wrapping_add(((&*((p).cast_const()).bind_lvalue_const().as_const_ptr()).len() - 1)))
            as libc::c_char);
        let __s = &mut *(p).bind_lvalue().as_ptr();
        __s.pop();
        __s.push(__c);
        __s.push(0)
    };
    {
        let __n: usize = (((&*((p).cast_const()).bind_lvalue_const().as_const_ptr()).len() - 1)
            .wrapping_sub(1_usize));
        let __s = &mut *(p).bind_lvalue().as_ptr();
        __s.pop();
        __s.resize(__n, 0);
        __s.push(0)
    };
    assert!(
        (*(&mut s).bind_lvalue_const().as_const_ptr() == {
            std::slice::from_raw_parts(
                (c"ab".as_ptr()),
                (0..).take_while(|&i| *(c"ab".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec()
        })
    );
    {
        let __c: libc::c_char = (append_and_get_1(<LvalueRef<Vec<libc::c_char>>>::bind(&mut s)));
        let __s = &mut *(&mut s).bind_lvalue().as_ptr();
        __s.pop();
        __s.push(__c);
        __s.push(0)
    };
    assert!(
        (*(&mut s).bind_lvalue_const().as_const_ptr() == {
            std::slice::from_raw_parts(
                (c"abnq".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"abnq".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let lengths: [usize; 10] = [
        0_usize, 1_usize, 2_usize, 3_usize, 7_usize, 8_usize, 15_usize, 16_usize, 31_usize,
        64_usize,
    ];
    let counts: [usize; 6] = [0_usize, 1_usize, 2_usize, 3_usize, 8_usize, 33_usize];
    let characters: [libc::c_char; 20] = [
        (0 as libc::c_char),
        (1 as libc::c_char),
        (2 as libc::c_char),
        (7 as libc::c_char),
        (9 as libc::c_char),
        (10 as libc::c_char),
        (13 as libc::c_char),
        (31 as libc::c_char),
        (32 as libc::c_char),
        (42 as libc::c_char),
        (65 as libc::c_char),
        (90 as libc::c_char),
        (97 as libc::c_char),
        (100 as libc::c_char),
        (127 as libc::c_char),
        (-128_i32 as libc::c_char),
        (-127_i32 as libc::c_char),
        (-64_i32 as libc::c_char),
        (-2_i32 as libc::c_char),
        (-1_i32 as libc::c_char),
    ];
    let initial: [libc::c_char; 5] = [
        ('a' as libc::c_char),
        (0 as libc::c_char),
        ('b' as libc::c_char),
        (-128_i32 as libc::c_char),
        (-1_i32 as libc::c_char),
    ];
    let mut cases: usize = 0_usize;
    {
        let mut __begin1: *const usize = lengths.as_ptr();
        let mut __end1: *const usize = lengths.as_ptr().offset((10_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut length: usize = (*__begin1);
            {
                let mut __begin2: *const usize = counts.as_ptr();
                let mut __end2: *const usize = counts.as_ptr().offset((6_i64) as isize);
                'loop_: for _ in Iterator::new(
                    (&mut __begin2).bind_lvalue(),
                    (&mut __end2).bind_lvalue_const(),
                ) {
                    let mut count: usize = (*__begin2);
                    {
                        let mut __begin3: *const libc::c_char = characters.as_ptr();
                        let mut __end3: *const libc::c_char =
                            characters.as_ptr().offset((20_i64) as isize);
                        'loop_: for _ in Iterator::new(
                            (&mut __begin3).bind_lvalue(),
                            (&mut __end3).bind_lvalue_const(),
                        ) {
                            let mut character: libc::c_char = (*__begin3);
                            {
                                let mut shrink: i32 = 0;
                                'loop_: while ((shrink) < (2)) {
                                    'for_body: {
                                        object!(s, (Vec<libc::c_char>), |s| (s).write(
                                            vec![('x' as libc::c_char); (length) as usize]
                                                .iter()
                                                .cloned()
                                                .chain(std::iter::once(0))
                                                .collect(),
                                        ));
                                        {
                                            let mut i: usize = 0_usize;
                                            'loop_: while ((i) < (length)) {
                                                'for_body: {
                                                    (*(((&mut *(&mut s).bind_lvalue().as_ptr())
                                                        .as_mut_ptr()
                                                        .add((i))
                                                        .bind_lvalue())
                                                    .as_ptr()
                                                        as *mut libc::c_char)) =
                                                        initial
                                                            [((i).wrapping_rem(
                                                                (::std::mem::size_of::<
                                                                    [libc::c_char; 5],
                                                                >(
                                                                )
                                                                    as usize),
                                                            ))];
                                                }
                                                i.prefix_inc();
                                            }
                                        }
                                        if (shrink != 0) {
                                            (&mut *(&mut s).bind_lvalue().as_ptr()).shrink_to_fit();
                                        }
                                        {
                                            let __s = &mut *(&mut s).bind_lvalue().as_ptr();
                                            __s.splice(
                                                __s.len() - 1..__s.len() - 1,
                                                ::std::vec::from_elem(
                                                    (character),
                                                    (count) as usize,
                                                ),
                                            );
                                            (&raw mut *__s).bind_lvalue()
                                        };
                                        assert!(
                                            (((&*(&mut s).bind_lvalue_const().as_const_ptr())
                                                .len()
                                                - 1)
                                                == ((length).wrapping_add(count)))
                                        );
                                        let mut data: *const libc::c_char =
                                            ((&mut *(&mut s).bind_lvalue().as_ptr()).as_mut_ptr())
                                                .cast_const();
                                        {
                                            let mut i: usize = 0_usize;
                                            'loop_: while ((i) < ((length).wrapping_add(count))) {
                                                'for_body: {
                                                    assert!(
                                                        (((*data.offset((i) as isize)) as i32)
                                                            == ((if ((i) < (length)) {
                                                                initial[((i).wrapping_rem(
                                                                    (::std::mem::size_of::<
                                                                        [libc::c_char; 5],
                                                                    >(
                                                                    )
                                                                        as usize),
                                                                ))]
                                                            } else {
                                                                character
                                                            })
                                                                as i32))
                                                    );
                                                }
                                                i.prefix_inc();
                                            }
                                        }
                                        assert!(
                                            (((*data.offset(
                                                ((&*(&mut s).bind_lvalue_const().as_const_ptr())
                                                    .len()
                                                    - 1)
                                                    as isize
                                            ))
                                                as i32)
                                                == (0))
                                        );
                                        cases.prefix_inc();
                                    }
                                    shrink.prefix_inc();
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    object!(unboxed, (Vec<libc::c_char>), |unboxed| (unboxed).write(
        std::slice::from_raw_parts(
            (c"a".as_ptr()),
            (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
        )
        .to_vec(),
    ));
    {
        let __s = &mut *(&mut unboxed).bind_lvalue().as_ptr();
        __s.splice(
            __s.len() - 1..__s.len() - 1,
            ::std::vec::from_elem(('b' as libc::c_char), (2_usize) as usize),
        );
        (&raw mut *__s).bind_lvalue()
    };
    assert!(
        (*(&mut unboxed).bind_lvalue_const().as_const_ptr() == {
            std::slice::from_raw_parts(
                (c"abb".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"abb".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    object!(indirect, (Vec<libc::c_char>), |indirect| (indirect).write(
        std::slice::from_raw_parts(
            (c"c".as_ptr()),
            (0..).take_while(|&i| *(c"c".as_ptr()).add(i) != 0).count() + 1
        )
        .to_vec(),
    ));
    append_to_reference_0(<LvalueRef<Vec<libc::c_char>>>::bind(&mut indirect));
    assert!(
        (*(&mut indirect).bind_lvalue_const().as_const_ptr() == {
            std::slice::from_raw_parts(
                (c"cr".as_ptr()),
                (0..).take_while(|&i| *(c"cr".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec()
        })
    );
    let mut pointer: *mut Vec<libc::c_char> = (&mut indirect as *mut Vec<libc::c_char>);
    {
        let __s = &mut *(pointer).bind_lvalue().as_ptr();
        __s.splice(
            __s.len() - 1..__s.len() - 1,
            ::std::vec::from_elem(('\0' as libc::c_char), (0_usize) as usize),
        );
        (&raw mut *__s).bind_lvalue()
    };
    assert!(
        (*(&mut indirect).bind_lvalue_const().as_const_ptr() == {
            std::slice::from_raw_parts(
                (c"cr".as_ptr()),
                (0..).take_while(|&i| *(c"cr".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec()
        })
    );
    object!(chained, (Vec<libc::c_char>), |chained| (chained).write(
        std::slice::from_raw_parts(
            (c"a".as_ptr()),
            (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
        )
        .to_vec(),
    ));
    {
        let __s = &mut *(({
            let __s = &mut *(&mut chained).bind_lvalue().as_ptr();
            __s.splice(
                __s.len() - 1..__s.len() - 1,
                ::std::vec::from_elem(('x' as libc::c_char), (3_usize) as usize),
            );
            (&raw mut *__s).bind_lvalue()
        })
        .as_ptr() as *mut Vec<libc::c_char>)
            .bind_lvalue()
            .as_ptr();
        __s.splice(
            __s.len() - 1..__s.len() - 1,
            ::std::vec::from_elem(('y' as libc::c_char), (2_usize) as usize),
        );
        (&raw mut *__s).bind_lvalue()
    };
    assert!(
        (*(&mut chained).bind_lvalue_const().as_const_ptr() == {
            std::slice::from_raw_parts(
                (c"axxxyy".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"axxxyy".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    object!(own, (Vec<libc::c_char>), |own| (own).write(
        std::slice::from_raw_parts(
            (c"abcd".as_ptr()),
            (0..)
                .take_while(|&i| *(c"abcd".as_ptr()).add(i) != 0)
                .count()
                + 1
        )
        .to_vec(),
    ));
    {
        let __s = &mut *(&mut own).bind_lvalue().as_ptr();
        __s.splice(__s.len().saturating_sub(1)..__s.len(), {
            let mut v = ::std::slice::from_raw_parts(
                ((&*(&mut own).bind_lvalue_const().as_const_ptr())
                    .as_ptr()
                    .offset((1) as isize)),
                (2_usize),
            )
            .to_vec();
            v.push(0);
            v
        });
        (&raw mut *__s).bind_lvalue()
    };
    assert!(
        (*(&mut own).bind_lvalue_const().as_const_ptr() == {
            std::slice::from_raw_parts(
                (c"abcdbc".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"abcdbc".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    {
        let __s = &mut *(&mut own).bind_lvalue().as_ptr();
        __s.splice(
            (0_usize)..(0_usize) + (1_usize),
            ::std::slice::from_raw_parts(
                ((&*(&mut own).bind_lvalue_const().as_const_ptr())
                    .as_ptr()
                    .offset((2) as isize)),
                (2_usize),
            )
            .to_vec(),
        );
        (&raw mut *__s).bind_lvalue()
    };
    assert!(
        (*(&mut own).bind_lvalue_const().as_const_ptr() == {
            std::slice::from_raw_parts(
                (c"cdbcdbc".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"cdbcdbc".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    libc::printf(
        c"checked %zu appends\n".as_ptr() as *const libc::c_char,
        (cases),
    );
    modify_from_own_size_2();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
