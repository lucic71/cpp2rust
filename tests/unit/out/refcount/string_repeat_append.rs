extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn append_to_reference_0(s: LvalueRef<Vec<i8>>) {
    {
        let __count: usize = (1_usize);
        let __c: i8 = ('r' as i8);
        let __this = ((s.as_pointer()).clone()).bind_lvalue().as_pointer();
        __this.with_mut(|__v| {
            __v.pop();
            __v.resize(__v.len() + __count, __c);
            __v.push(0);
        });
        __this.bind_lvalue()
    };
}
pub fn append_and_get_1(s: LvalueRef<Vec<i8>>) -> i8 {
    {
        let __c: i8 = ('n' as i8);
        ((s.as_pointer()).clone())
            .bind_lvalue()
            .as_pointer()
            .with_mut(|__v| {
                __v.pop();
                __v.push(__c);
                __v.push(0)
            })
    };
    return ('q' as i8);
}
pub fn modify_from_own_size_2() {
    object!(s, (Vec<i8>), |s| (s.clone()).write(vec![0]));
    {
        let __c: i8 = (((('a' as i8) as usize).wrapping_add(
            (s.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__v| __v.len() - 1),
        )) as i8);
        (s.as_pointer()).bind_lvalue().as_pointer().with_mut(|__v| {
            __v.pop();
            __v.push(__c);
            __v.push(0)
        })
    };
    {
        let __c: i8 = (((('a' as i8) as usize).wrapping_add(
            (s.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__v| __v.len() - 1),
        )) as i8);
        (s.as_pointer()).bind_lvalue().as_pointer().with_mut(|__v| {
            __v.pop();
            __v.push(__c);
            __v.push(0)
        })
    };
    {
        let __c: i8 = ((s.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((0_usize))
            .bind_lvalue()
            .read());
        (s.as_pointer()).bind_lvalue().as_pointer().with_mut(|__v| {
            __v.pop();
            __v.push(__c);
            __v.push(0)
        })
    };
    assert!(
        ((s.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"aba").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
    );
    {
        let __n: usize = (((s.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1))
        .wrapping_sub(1_usize));
        (s.as_pointer()).bind_lvalue().as_pointer().with_mut(|__v| {
            __v.pop();
            __v.resize(__n, 0);
            __v.push(0)
        })
    };
    assert!(
        (((s.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"ab").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
            && ((s.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__v| __v.len() - 1)
                == 2_usize))
    );
    let mut p: Ptr<Vec<i8>> = (s.as_pointer());
    {
        let __c: i8 = (((('a' as i8) as usize).wrapping_add(
            ((p).clone())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__v| __v.len() - 1),
        )) as i8);
        ((p).clone()).bind_lvalue().as_pointer().with_mut(|__v| {
            __v.pop();
            __v.push(__c);
            __v.push(0)
        })
    };
    {
        let __n: usize = ((((p).clone())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1))
        .wrapping_sub(1_usize));
        ((p).clone()).bind_lvalue().as_pointer().with_mut(|__v| {
            __v.pop();
            __v.resize(__n, 0);
            __v.push(0)
        })
    };
    assert!(
        ((s.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"ab").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
    );
    {
        let __c: i8 = ({ append_and_get_1(<LvalueRef<Vec<i8>>>::bind(s.as_pointer())) });
        (s.as_pointer()).bind_lvalue().as_pointer().with_mut(|__v| {
            __v.pop();
            __v.push(__c);
            __v.push(0)
        })
    };
    assert!(
        ((s.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"abnq").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let lengths: Value<Box<[usize]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        0_usize, 1_usize, 2_usize, 3_usize, 7_usize, 8_usize, 15_usize, 16_usize, 31_usize,
        64_usize,
    ])));
    let counts: Value<Box<[usize]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        0_usize, 1_usize, 2_usize, 3_usize, 8_usize, 33_usize,
    ])));
    let characters: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        0_i8,
        1_i8,
        2_i8,
        7_i8,
        9_i8,
        10_i8,
        13_i8,
        31_i8,
        32_i8,
        42_i8,
        65_i8,
        90_i8,
        97_i8,
        100_i8,
        127_i8,
        (-128_i32 as i8),
        (-127_i32 as i8),
        (-64_i32 as i8),
        (-2_i32 as i8),
        (-1_i32 as i8),
    ])));
    let mut initial: [i8; 5] = [
        ('a' as i8),
        0_i8,
        ('b' as i8),
        (-128_i32 as i8),
        (-1_i32 as i8),
    ];
    let mut cases: usize = 0_usize;
    {
        let __begin1: Value<Ptr<usize>> = Rc::new(RefCell::new(decay_copy(
            lengths.as_pointer().bind_lvalue_const(),
        )));
        let __end1: Value<Ptr<usize>> = Rc::new(RefCell::new(
            decay_copy(lengths.as_pointer().bind_lvalue_const()).offset((10_i64) as isize),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut length: usize = ((*__begin1.borrow()).read());
            {
                let __begin2: Value<Ptr<usize>> = Rc::new(RefCell::new(decay_copy(
                    counts.as_pointer().bind_lvalue_const(),
                )));
                let __end2: Value<Ptr<usize>> = Rc::new(RefCell::new(
                    decay_copy(counts.as_pointer().bind_lvalue_const()).offset((6_i64) as isize),
                ));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let mut count: usize = ((*__begin2.borrow()).read());
                    {
                        let __begin3: Value<Ptr<i8>> = Rc::new(RefCell::new(decay_copy(
                            characters.as_pointer().bind_lvalue_const(),
                        )));
                        let __end3: Value<Ptr<i8>> = Rc::new(RefCell::new(
                            decay_copy(characters.as_pointer().bind_lvalue_const())
                                .offset((20_i64) as isize),
                        ));
                        'loop_: for _ in Iterator::new(
                            (__begin3.as_pointer()).bind_lvalue(),
                            (__end3.as_pointer()).bind_lvalue_const(),
                        ) {
                            let mut character: i8 = ((*__begin3.borrow()).read());
                            {
                                let mut shrink: i32 = 0;
                                'loop_: while (shrink < 2) {
                                    'for_body: {
                                        object!(s, (Vec<i8>), |s| (s.clone()).write(
                                            vec![('x' as i8); (length) as usize]
                                                .iter()
                                                .cloned()
                                                .chain(std::iter::once(0))
                                                .collect(),
                                        ));
                                        {
                                            let mut i: usize = 0_usize;
                                            'loop_: while (i < length) {
                                                'for_body: {
                                                    ((s.as_pointer())
                                                        .bind_lvalue()
                                                        .as_pointer()
                                                        .decay()
                                                        .offset((i))
                                                        .bind_lvalue())
                                                    .as_pointer()
                                                    .write(
                                                        initial[((i).wrapping_rem(
                                                            (::std::mem::size_of::<[i8; 5]>()
                                                                as usize),
                                                        ))
                                                            as usize],
                                                    );
                                                }
                                                i.prefix_inc();
                                            }
                                        }
                                        if (shrink != 0) {
                                            (s.as_pointer())
                                                .bind_lvalue()
                                                .as_pointer()
                                                .with_mut(|__v| __v.shrink_to_fit());
                                        }
                                        {
                                            let __count: usize = (count);
                                            let __c: i8 = (character);
                                            let __this =
                                                (s.as_pointer()).bind_lvalue().as_pointer();
                                            __this.with_mut(|__v| {
                                                __v.pop();
                                                __v.resize(__v.len() + __count, __c);
                                                __v.push(0);
                                            });
                                            __this.bind_lvalue()
                                        };
                                        assert!(
                                            ((s.as_pointer())
                                                .bind_lvalue_const()
                                                .as_pointer()
                                                .with(|__v| __v.len() - 1)
                                                == (length).wrapping_add(count))
                                        );
                                        let mut data: Ptr<i8> =
                                            (s.as_pointer()).bind_lvalue().as_pointer().decay();
                                        {
                                            let mut i: usize = 0_usize;
                                            'loop_: while (i < (length).wrapping_add(count)) {
                                                'for_body: {
                                                    assert!(
                                                        ({ ((elem!(data, i).read()) as i32) } == {
                                                            ((if (i < length) {
                                                                initial[((i).wrapping_rem(
                                                                    (::std::mem::size_of::<[i8; 5]>(
                                                                    )
                                                                        as usize),
                                                                ))
                                                                    as usize]
                                                            } else {
                                                                character
                                                            })
                                                                as i32)
                                                        })
                                                    );
                                                }
                                                i.prefix_inc();
                                            }
                                        }
                                        assert!(
                                            (((elem!(
                                                data,
                                                (s.as_pointer())
                                                    .bind_lvalue_const()
                                                    .as_pointer()
                                                    .with(|__v| __v.len() - 1)
                                            )
                                            .read())
                                                as i32)
                                                == 0)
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
    object!(unboxed, (Vec<i8>), |unboxed| {
        let mut __bytes =
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"a").bind_lvalue_const()))
                .to_c_bytes();
        __bytes.push(0);
        (unboxed.clone()).write(__bytes)
    });
    {
        let __count: usize = (2_usize);
        let __c: i8 = ('b' as i8);
        let __this = (unboxed.as_pointer()).bind_lvalue().as_pointer();
        __this.with_mut(|__v| {
            __v.pop();
            __v.resize(__v.len() + __count, __c);
            __v.push(0);
        });
        __this.bind_lvalue()
    };
    assert!(
        ((unboxed.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"abb").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
    );
    object!(indirect, (Vec<i8>), |indirect| {
        let mut __bytes =
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"c").bind_lvalue_const()))
                .to_c_bytes();
        __bytes.push(0);
        (indirect.clone()).write(__bytes)
    });
    ({ append_to_reference_0(<LvalueRef<Vec<i8>>>::bind(indirect.as_pointer())) });
    assert!(
        ((indirect.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"cr").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
    );
    let mut pointer: Ptr<Vec<i8>> = (indirect.as_pointer());
    {
        let __count: usize = (0_usize);
        let __c: i8 = ('\0' as i8);
        let __this = ((pointer).clone()).bind_lvalue().as_pointer();
        __this.with_mut(|__v| {
            __v.pop();
            __v.resize(__v.len() + __count, __c);
            __v.push(0);
        });
        __this.bind_lvalue()
    };
    assert!(
        ((indirect.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"cr").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
    );
    object!(chained, (Vec<i8>), |chained| {
        let mut __bytes =
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"a").bind_lvalue_const()))
                .to_c_bytes();
        __bytes.push(0);
        (chained.clone()).write(__bytes)
    });
    {
        let __count: usize = (2_usize);
        let __c: i8 = ('y' as i8);
        let __this = (({
            let __count: usize = (3_usize);
            let __c: i8 = ('x' as i8);
            let __this = (chained.as_pointer()).bind_lvalue().as_pointer();
            __this.with_mut(|__v| {
                __v.pop();
                __v.resize(__v.len() + __count, __c);
                __v.push(0);
            });
            __this.bind_lvalue()
        })
        .as_pointer())
        .bind_lvalue()
        .as_pointer();
        __this.with_mut(|__v| {
            __v.pop();
            __v.resize(__v.len() + __count, __c);
            __v.push(0);
        });
        __this.bind_lvalue()
    };
    assert!(
        ((chained.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"axxxyy").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
    );
    object!(own, (Vec<i8>), |own| {
        let mut __bytes =
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"abcd").bind_lvalue_const()))
                .to_c_bytes();
        __bytes.push(0);
        (own.clone()).write(__bytes)
    });
    {
        let __bytes = ((own.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .decay()
            .offset((1) as isize))
        .with_slice((2_usize), |__s| __s.to_vec());
        let __this = (own.as_pointer()).bind_lvalue().as_pointer();
        __this.with_mut(|__v| {
            __v.pop();
            __v.extend_from_slice(&__bytes);
            __v.push(0);
        });
        __this.bind_lvalue()
    };
    assert!(
        ((own.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"abcdbc").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
    );
    {
        let __start: usize = (0_usize);
        let __count: usize = (1_usize);
        let __bytes = ((own.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .decay()
            .offset((2) as isize))
        .with_slice((2_usize), |__s| __s.to_vec());
        let __this = (own.as_pointer()).bind_lvalue().as_pointer();
        __this.with_mut(|__v| {
            let __end = std::cmp::min(__start + __count, __v.len().saturating_sub(1));
            __v.splice(__start..__end, __bytes);
        });
        __this.bind_lvalue()
    };
    assert!(
        ((own.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"cdbcdbc").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
    );
    printf!(b"checked %zu appends\n", cases);
    ({ modify_from_own_size_2() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
