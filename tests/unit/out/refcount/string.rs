extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn counted_string_0(__return: Ptr<Vec<i8>>, calls: LvalueRef<i32>) {
    calls.with_mut(|__v| {
        __v.prefix_inc();
    });
    {
        let mut __bytes =
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"hello").bind_lvalue_const()))
                .to_c_bytes();
        __bytes.push(0);
        (__return.clone()).write(__bytes)
    };
    return;
}
pub fn counted_ref_1(s: LvalueRef<Vec<i8>>, calls: LvalueRef<i32>) -> LvalueRef<Vec<i8>> {
    calls.with_mut(|__v| {
        __v.prefix_inc();
    });
    return ((s).clone()).bind_lvalue();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(empty, (Vec<i8>), |empty| (empty.clone()).write(vec![0]));
    assert!(
        ((empty.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1)
            == 0_usize)
    );
    object!(s1, (Vec<i8>), |s1| {
        let mut __bytes =
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"hello").bind_lvalue_const()))
                .to_c_bytes();
        __bytes.push(0);
        (s1.clone()).write(__bytes)
    });
    assert!(
        ((s1.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1)
            == 5_usize)
    );
    assert!(
        ((s1.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1)
            == (s1.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__v| __v.len() - 1))
    );
    assert!(
        ((((s1.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((0_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('h' as i8) as i32))
    );
    assert!(
        ((((s1.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((1_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('e' as i8) as i32))
    );
    assert!(
        ((((s1.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((2_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('l' as i8) as i32))
    );
    assert!(
        ((((s1.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((3_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('l' as i8) as i32))
    );
    assert!(
        ((((s1.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((4_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('o' as i8) as i32))
    );
    assert!(
        ((s1.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"hello").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
    );
    assert!(
        (!((s1.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"world").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s))))
    );
    assert!(
        (!(!((s1.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"hello").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))))
    );
    let mut p1: Ptr<i8> = (s1.as_pointer()).bind_lvalue().as_pointer().decay();
    assert!((((elem!(p1, 0).read()) as i32) == (('h' as i8) as i32)));
    assert!((((elem!(p1, 1).read()) as i32) == (('e' as i8) as i32)));
    assert!((((elem!(p1, 2).read()) as i32) == (('l' as i8) as i32)));
    assert!((((elem!(p1, 3).read()) as i32) == (('l' as i8) as i32)));
    assert!((((elem!(p1, 4).read()) as i32) == (('o' as i8) as i32)));
    object!(s2, (Vec<i8>), |s2| (s2.clone()).write(
        vec![('a' as i8); (10_usize) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect(),
    ));
    let mut p2: Ptr<i8> = (s2.as_pointer()).bind_lvalue().as_pointer().decay();
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize)
            < (s2.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__v| __v.len() - 1))
        {
            'for_body: {
                assert!(
                    ((((elem!(p2, i).read()) as i32) == (('a' as i8) as i32))
                        && ((((s2.as_pointer())
                            .bind_lvalue()
                            .as_pointer()
                            .decay()
                            .offset((i as usize))
                            .bind_lvalue()
                            .read()) as i32)
                            == (('a' as i8) as i32)))
                );
            }
            i.prefix_inc();
        }
    }
    assert!(
        ((s2.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1)
            == 10_usize)
    );
    assert!(
        ((s2.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1)
            == (s2.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__v| __v.len() - 1))
    );
    ((s2.as_pointer())
        .bind_lvalue()
        .as_pointer()
        .decay()
        .offset((0_usize))
        .bind_lvalue())
    .as_pointer()
    .write(('b' as i8));
    ((s2.as_pointer())
        .bind_lvalue()
        .as_pointer()
        .decay()
        .offset((1_usize))
        .bind_lvalue())
    .as_pointer()
    .write(('c' as i8));
    assert!(
        ((((s2.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((0_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('b' as i8) as i32))
    );
    assert!(
        ((((s2.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((1_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('c' as i8) as i32))
    );
    {
        let mut i: u32 = 2_u32;
        'loop_: while ((i as usize)
            < (s2.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__v| __v.len() - 1))
        {
            'for_body: {
                assert!(
                    ((((elem!(p2, i).read()) as i32) == (('a' as i8) as i32))
                        && ((((s2.as_pointer())
                            .bind_lvalue()
                            .as_pointer()
                            .decay()
                            .offset((i as usize))
                            .bind_lvalue()
                            .read()) as i32)
                            == (('a' as i8) as i32)))
                );
            }
            i.prefix_inc();
        }
    }
    object!(s3, (Vec<i8>), |s3| (s3.clone()).write(
        (s2.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__s: &Vec<i8>| {
                let mut __tmp1 = __s[(2_usize)
                    ..::std::cmp::min((2_usize) + (5_usize), __s.len().saturating_sub(1))]
                    .to_vec();
                __tmp1.push(0);
                __tmp1
            })
    ));
    assert!(
        ((s3.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1)
            == 5_usize)
    );
    assert!(
        ((s3.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1)
            == (s3.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__v| __v.len() - 1))
    );
    let mut p3: Ptr<i8> = (s3.as_pointer()).bind_lvalue().as_pointer().decay();
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize)
            < (s3.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__v| __v.len() - 1))
        {
            'for_body: {
                assert!(
                    ({ ((elem!(p3, i).read()) as i32) } == {
                        (((s3.as_pointer())
                            .bind_lvalue()
                            .as_pointer()
                            .decay()
                            .offset((i as usize))
                            .bind_lvalue()
                            .read()) as i32)
                    })
                );
            }
            i.prefix_inc();
        }
    }
    object!(s4, (Vec<i8>), |s4| {
        let mut __tmp_0 = {
            (s1.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__v| {
                    (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"l").bind_lvalue_const()))
                        .with_c_str(|__lookup| {
                            __v.iter()
                                .take(__v.len().saturating_sub(1))
                                .rposition(|&x| __lookup.contains(&x))
                                .unwrap_or(usize::MAX)
                        })
                })
        };
        (s4.clone()).write((s1.as_pointer()).bind_lvalue_const().as_pointer().with(
            |__s: &Vec<i8>| {
                let mut __tmp1 = __s[(1_usize)
                    ..::std::cmp::min((1_usize) + (__tmp_0), __s.len().saturating_sub(1))]
                    .to_vec();
                __tmp1.push(0);
                __tmp1
            },
        ))
    });
    assert!(
        ((s4.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1)
            == 3_usize)
    );
    assert!(
        ((s4.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1)
            == (s4.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__v| __v.len() - 1))
    );
    let mut p4: Ptr<i8> = (s4.as_pointer()).bind_lvalue().as_pointer().decay();
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize)
            < (s4.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__v| __v.len() - 1))
        {
            'for_body: {
                assert!(
                    ({ ((elem!(p4, i).read()) as i32) } == {
                        (((s4.as_pointer())
                            .bind_lvalue()
                            .as_pointer()
                            .decay()
                            .offset((i as usize))
                            .bind_lvalue()
                            .read()) as i32)
                    })
                );
            }
            i.prefix_inc();
        }
    }
    object!(s5, (Vec<i8>), |s5| {
        let mut r = (s1.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.clone());
        r.pop();
        (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b", world").bind_lvalue_const()))
            .with_c_str(|__s| r.extend_from_slice(__s));
        r.push(0);
        (s5.clone()).write(r)
    });
    assert!(
        ((s5.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1)
            == 12_usize)
    );
    assert!(
        ((s5.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1)
            == (s5.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__v| __v.len() - 1))
    );
    let mut p5: Ptr<i8> = (s5.as_pointer()).bind_lvalue().as_pointer().decay();
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize)
            < (s5.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__v| __v.len() - 1))
        {
            'for_body: {
                assert!(
                    ({ ((elem!(p5, i).read()) as i32) } == {
                        (((s5.as_pointer())
                            .bind_lvalue()
                            .as_pointer()
                            .decay()
                            .offset((i as usize))
                            .bind_lvalue()
                            .read()) as i32)
                    })
                );
            }
            i.prefix_inc();
        }
    }
    let arr: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        ('b' as i8),
        ('a' as i8),
        ('r' as i8),
        (' ' as i8),
        ('f' as i8),
        ('o' as i8),
        ('o' as i8),
    ])));
    object!(string, (Vec<i8>), |string| {
        let mut __v = Vec::with_capacity((3_usize) + 1);
        (decay_copy(arr.as_pointer().bind_lvalue()))
            .with_slice((3_usize), |__s| __v.extend_from_slice(__s));
        __v.push(0);
        (string.clone()).write(__v)
    });
    assert!(
        ((string.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1)
            == 3_usize)
    );
    assert!(
        ((((string.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((0_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('b' as i8) as i32))
    );
    assert!(
        ((((string.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((1_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('a' as i8) as i32))
    );
    assert!(
        ((((string.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((2_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('r' as i8) as i32))
    );
    assert!(
        ((string.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"bar").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
    );
    {
        let __n: usize = (3_usize);
        (string.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .with_mut(|__v| {
                __v.pop();
                __v.resize(__n, 0);
                __v.push(0)
            })
    };
    assert!(
        ((string.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1)
            == 3_usize)
    );
    assert!(
        ((((string.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((0_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('b' as i8) as i32))
    );
    assert!(
        ((((string.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((1_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('a' as i8) as i32))
    );
    assert!(
        ((((string.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((2_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('r' as i8) as i32))
    );
    assert!(
        ((string.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"bar").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
    );
    {
        let __n: usize = (5_usize);
        (string.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .with_mut(|__v| {
                __v.pop();
                __v.resize(__n, 0);
                __v.push(0)
            })
    };
    assert!(
        ((string.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1)
            == 5_usize)
    );
    assert!(
        ((((string.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((0_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('b' as i8) as i32))
    );
    assert!(
        ((((string.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((1_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('a' as i8) as i32))
    );
    assert!(
        ((((string.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((2_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('r' as i8) as i32))
    );
    assert!(
        ((((string.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((3_usize))
            .bind_lvalue()
            .read()) as i32)
            == 0)
    );
    assert!(
        ((((string.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((4_usize))
            .bind_lvalue()
            .read()) as i32)
            == 0)
    );
    ((string.as_pointer())
        .bind_lvalue()
        .as_pointer()
        .decay()
        .offset((3_usize))
        .bind_lvalue())
    .as_pointer()
    .write(('a' as i8));
    ((string.as_pointer())
        .bind_lvalue()
        .as_pointer()
        .decay()
        .offset((4_usize))
        .bind_lvalue())
    .as_pointer()
    .write(('b' as i8));
    assert!(
        ((((string.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((3_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('a' as i8) as i32))
    );
    assert!(
        ((((string.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((4_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('b' as i8) as i32))
    );
    ((string.as_pointer())
        .bind_lvalue()
        .as_pointer()
        .decay()
        .offset((3_usize))
        .bind_lvalue())
    .as_pointer()
    .write(0_i8);
    ((string.as_pointer())
        .bind_lvalue()
        .as_pointer()
        .decay()
        .offset((4_usize))
        .bind_lvalue())
    .as_pointer()
    .write(0_i8);
    {
        let __n: usize = (4_usize);
        (string.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .with_mut(|__v| {
                __v.pop();
                __v.resize(__n, 0);
                __v.push(0)
            })
    };
    assert!(
        ((string.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1)
            == 4_usize)
    );
    assert!(
        ((((string.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((0_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('b' as i8) as i32))
    );
    assert!(
        ((((string.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((1_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('a' as i8) as i32))
    );
    assert!(
        ((((string.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((2_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('r' as i8) as i32))
    );
    assert!(
        ((((string.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((3_usize))
            .bind_lvalue()
            .read()) as i32)
            == 0)
    );
    object!(result, (Vec<i8>), |result| {
        let mut r = (string.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.clone());
        r.pop();
        (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b" foo").bind_lvalue_const()))
            .with_c_str(|__s| r.extend_from_slice(__s));
        r.push(0);
        (result.clone()).write(r)
    });
    assert!(
        ((result.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1)
            == 8_usize)
    );
    assert!(
        ((((result.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((0_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('b' as i8) as i32))
    );
    assert!(
        ((((result.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((1_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('a' as i8) as i32))
    );
    assert!(
        ((((result.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((2_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('r' as i8) as i32))
    );
    assert!(
        ((((result.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((3_usize))
            .bind_lvalue()
            .read()) as i32)
            == 0)
    );
    assert!(
        ((((result.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((4_usize))
            .bind_lvalue()
            .read()) as i32)
            == ((' ' as i8) as i32))
    );
    assert!(
        ((((result.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((5_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('f' as i8) as i32))
    );
    assert!(
        ((((result.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((6_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('o' as i8) as i32))
    );
    assert!(
        ((((result.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((7_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('o' as i8) as i32))
    );
    object!(substr_0, (Vec<i8>), |substr_0| (substr_0.clone()).write(
        (result.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__s: &Vec<i8>| {
                let mut __tmp1 = __s[(5_usize)
                    ..::std::cmp::min((5_usize) + (3_usize), __s.len().saturating_sub(1))]
                    .to_vec();
                __tmp1.push(0);
                __tmp1
            })
    ));
    assert!(
        ((substr_0.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1)
            == 3_usize)
    );
    assert!(
        ((((substr_0.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((0_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('f' as i8) as i32))
    );
    assert!(
        ((((substr_0.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((1_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('o' as i8) as i32))
    );
    assert!(
        ((((substr_0.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((2_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('o' as i8) as i32))
    );
    object!(substr_1, (Vec<i8>), |substr_1| (substr_1.clone()).write(
        (result.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__s: &Vec<i8>| {
                let mut __tmp1 = __s[(0_usize)
                    ..::std::cmp::min((0_usize) + (5_usize), __s.len().saturating_sub(1))]
                    .to_vec();
                __tmp1.push(0);
                __tmp1
            })
    ));
    assert!(
        ((substr_1.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1)
            == 5_usize)
    );
    assert!(
        ((((substr_1.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((0_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('b' as i8) as i32))
    );
    assert!(
        ((((substr_1.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((1_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('a' as i8) as i32))
    );
    assert!(
        ((((substr_1.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((2_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('r' as i8) as i32))
    );
    assert!(
        ((((substr_1.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((3_usize))
            .bind_lvalue()
            .read()) as i32)
            == 0)
    );
    assert!(
        ((((substr_1.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((4_usize))
            .bind_lvalue()
            .read()) as i32)
            == ((' ' as i8) as i32))
    );
    object!(substr_2, (Vec<i8>), |substr_2| (substr_2.clone()).write(
        (result.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__s: &Vec<i8>| {
                let mut __tmp1 = __s[(0_usize)
                    ..::std::cmp::min((0_usize) + (15_usize), __s.len().saturating_sub(1))]
                    .to_vec();
                __tmp1.push(0);
                __tmp1
            })
    ));
    assert!(
        ((substr_2.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1)
            == 8_usize)
    );
    assert!(
        ((((substr_2.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((0_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('b' as i8) as i32))
    );
    assert!(
        ((((substr_2.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((1_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('a' as i8) as i32))
    );
    assert!(
        ((((substr_2.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((2_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('r' as i8) as i32))
    );
    assert!(
        ((((substr_2.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((3_usize))
            .bind_lvalue()
            .read()) as i32)
            == 0)
    );
    assert!(
        ((((substr_2.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((4_usize))
            .bind_lvalue()
            .read()) as i32)
            == ((' ' as i8) as i32))
    );
    assert!(
        ((((substr_2.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((5_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('f' as i8) as i32))
    );
    assert!(
        ((((substr_2.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((6_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('o' as i8) as i32))
    );
    assert!(
        ((((substr_2.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((7_usize))
            .bind_lvalue()
            .read()) as i32)
            == (('o' as i8) as i32))
    );
    let mut pos: usize = (result.as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__v| {
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"b").bind_lvalue_const()))
                .with_c_str(|__lookup| {
                    __v.iter()
                        .take(__v.len().saturating_sub(1))
                        .rposition(|&x| __lookup.contains(&x))
                        .unwrap_or(usize::MAX)
                })
        });
    assert!((pos == 0_usize));
    pos = (result.as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__v| {
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"f").bind_lvalue_const()))
                .with_c_str(|__lookup| {
                    __v.iter()
                        .take(__v.len().saturating_sub(1))
                        .rposition(|&x| __lookup.contains(&x))
                        .unwrap_or(usize::MAX)
                })
        });
    assert!((pos == 5_usize));
    pos = (result.as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__v| {
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"o").bind_lvalue_const()))
                .with_c_str(|__lookup| {
                    __v.iter()
                        .take(__v.len().saturating_sub(1))
                        .rposition(|&x| __lookup.contains(&x))
                        .unwrap_or(usize::MAX)
                })
        });
    assert!((pos == 7_usize));
    pos = (result.as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__v| {
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"x").bind_lvalue_const()))
                .with_c_str(|__lookup| {
                    __v.iter()
                        .take(__v.len().saturating_sub(1))
                        .rposition(|&x| __lookup.contains(&x))
                        .unwrap_or(usize::MAX)
                })
        });
    assert!((pos == ((-1_i64 as u64) as usize)));
    object!(bytes, (Vec<i8>), |bytes| {
        let mut __bytes =
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"a\xe9").bind_lvalue_const()))
                .to_c_bytes();
        __bytes.push(0);
        (bytes.clone()).write(__bytes)
    });
    assert!(
        ((bytes.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| {
                (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"\xe9").bind_lvalue_const()))
                    .with_c_str(|__lookup| {
                        __v.iter()
                            .take(__v.len().saturating_sub(1))
                            .rposition(|&x| __lookup.contains(&x))
                            .unwrap_or(usize::MAX)
                    })
            })
            == 1_usize)
    );
    assert!(
        ((bytes.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| {
                (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"\xc3").bind_lvalue_const()))
                    .with_c_str(|__lookup| {
                        __v.iter()
                            .take(__v.len().saturating_sub(1))
                            .rposition(|&x| __lookup.contains(&x))
                            .unwrap_or(usize::MAX)
                    })
            })
            == ((-1_i64 as u64) as usize))
    );
    pos = (result.as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__v| {
            let __hay = &__v[..__v.len().saturating_sub(1)];
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"f").bind_lvalue_const()))
                .with_c_str(|__needle| {
                    ((0_usize)..=__hay.len().saturating_sub(__needle.len()))
                        .find(|&__i| __hay[__i..].starts_with(__needle))
                        .unwrap_or(usize::MAX)
                })
        });
    assert!((pos == 5_usize));
    pos = (result.as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__v| {
            let __hay = &__v[..__v.len().saturating_sub(1)];
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"oo").bind_lvalue_const()))
                .with_c_str(|__needle| {
                    ((0_usize)..=__hay.len().saturating_sub(__needle.len()))
                        .find(|&__i| __hay[__i..].starts_with(__needle))
                        .unwrap_or(usize::MAX)
                })
        });
    assert!((pos == 6_usize));
    pos = (result.as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__v| {
            let __hay = &__v[..__v.len().saturating_sub(1)];
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"x").bind_lvalue_const()))
                .with_c_str(|__needle| {
                    ((0_usize)..=__hay.len().saturating_sub(__needle.len()))
                        .find(|&__i| __hay[__i..].starts_with(__needle))
                        .unwrap_or(usize::MAX)
                })
        });
    assert!((pos == ((-1_i64 as u64) as usize)));
    object!(string_to_cast, (Vec<i8>), |string_to_cast| {
        let mut __bytes =
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"cast").bind_lvalue_const()))
                .to_c_bytes();
        __bytes.push(0);
        (string_to_cast.clone()).write(__bytes)
    });
    let mut output_data: Ptr<u8> = (((string_to_cast.as_pointer())
        .bind_lvalue()
        .as_pointer()
        .decay()
        .offset((0_usize))
        .bind_lvalue())
    .as_pointer())
    .reinterpret_cast::<u8>();
    assert!((((output_data.read()) as i32) == (('c' as i8) as i32)));
    assert!((((elem!(output_data, 1).read()) as i32) == (('a' as i8) as i32)));
    assert!((((elem!(output_data, 2).read()) as i32) == (('s' as i8) as i32)));
    assert!((((elem!(output_data, 3).read()) as i32) == (('t' as i8) as i32)));
    let mut diff: i64 = (-3_i32 as i64);
    assert!((diff < 0_i64));
    diff += 6_i64;
    assert!((diff == 3_i64));
    let mut substr_pos: usize = 1_usize;
    object!(once, (Vec<i8>), |once| {
        let mut __tmp_1 = { substr_pos.postfix_inc() };
        (once.clone()).write((s1.as_pointer()).bind_lvalue_const().as_pointer().with(
            |__s: &Vec<i8>| {
                let mut __tmp1 = __s[(__tmp_1)
                    ..::std::cmp::min((__tmp_1) + (2_usize), __s.len().saturating_sub(1))]
                    .to_vec();
                __tmp1.push(0);
                __tmp1
            },
        ))
    });
    printf!(
        b"position: %s %zu\n",
        (once.as_pointer()).bind_lvalue_const().as_pointer().decay(),
        substr_pos
    );
    let mut substr_count: usize = 2_usize;
    {
        temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (<LvalueRef<Vec<i8>>>::bind(temporary!(__tmp_3, {
            let mut __tmp_4 = { substr_count.postfix_inc() };
            (__tmp_3.as_pointer()).write((s1.as_pointer()).bind_lvalue_const().as_pointer().with(
                |__s: &Vec<i8>| {
                    let mut __tmp1 = __s[(1_usize)
                        ..::std::cmp::min((1_usize) + (__tmp_4), __s.len().saturating_sub(1))]
                        .to_vec();
                    __tmp1.push(0);
                    __tmp1
                },
            ))
        })),)
        {
            (__tmp_2,) => {
                let __value: Vec<i8> = ((__tmp_2.as_pointer()).clone())
                    .bind_rvalue()
                    .as_pointer()
                    .with_mut(|__v| std::mem::replace(__v, vec![0]));
                let __this = (once.as_pointer()).bind_lvalue().as_pointer();
                __this.write(__value);
                __this.bind_lvalue()
            }
        }
    };
    printf!(
        b"count: %s %zu\n",
        (once.as_pointer()).bind_lvalue_const().as_pointer().decay(),
        substr_count
    );
    let receiver_calls: Value<i32> = Rc::new(RefCell::new(0));
    {
        temporary!(__tmp_7: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (<LvalueRef<Vec<i8>>>::bind(temporary!(
            __tmp_6,
            (__tmp_6.as_pointer()).write(
                (temporary!(
                    __tmp_7,
                    ({
                        counted_string_0(
                            __tmp_7.as_pointer(),
                            <LvalueRef<i32>>::bind(receiver_calls.as_pointer()),
                        )
                    })
                ))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__s: &Vec<i8>| {
                    let mut __tmp1 = __s[(1_usize)
                        ..::std::cmp::min((1_usize) + (2_usize), __s.len().saturating_sub(1))]
                        .to_vec();
                    __tmp1.push(0);
                    __tmp1
                })
            )
        )),)
        {
            (__tmp_5,) => {
                let __value: Vec<i8> = ((__tmp_5.as_pointer()).clone())
                    .bind_rvalue()
                    .as_pointer()
                    .with_mut(|__v| std::mem::replace(__v, vec![0]));
                let __this = (once.as_pointer()).bind_lvalue().as_pointer();
                __this.write(__value);
                __this.bind_lvalue()
            }
        }
    };
    printf!(
        b"receiver: %s %d\n",
        (once.as_pointer()).bind_lvalue_const().as_pointer().decay(),
        (*receiver_calls.borrow())
    );
    let ref_calls: Value<i32> = Rc::new(RefCell::new(0));
    object!(target, (Vec<i8>), |target| {
        let mut __bytes =
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"ab").bind_lvalue_const()))
                .to_c_bytes();
        __bytes.push(0);
        (target.clone()).write(__bytes)
    });
    {
        let __n: usize = (1_usize);
        (({
            counted_ref_1(
                <LvalueRef<Vec<i8>>>::bind(target.as_pointer()),
                <LvalueRef<i32>>::bind(ref_calls.as_pointer()),
            )
        })
        .as_pointer())
        .bind_lvalue()
        .as_pointer()
        .with_mut(|__v| {
            __v.pop();
            __v.resize(__n, 0);
            __v.push(0)
        })
    };
    ({
        let __n: usize = (0_usize);
        let __this = (({
            counted_ref_1(
                <LvalueRef<Vec<i8>>>::bind(target.as_pointer()),
                <LvalueRef<i32>>::bind(ref_calls.as_pointer()),
            )
        })
        .as_pointer())
        .bind_lvalue()
        .as_pointer();
        if __n >= __this.with(|__v| __v.len()) - 1 {
            panic!("out of bounds access")
        }
        __this.decay().offset(__n).bind_lvalue()
    })
    .as_pointer()
    .write(('A' as i8));
    printf!(
        b"reference receiver: %s %d\n",
        (target.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .decay(),
        (*ref_calls.borrow())
    );
    {
        temporary!(__tmp_8: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"copy: %s\n",
            (temporary!(
                __tmp_8,
                Constructor::construct(
                    (__tmp_8.as_pointer()),
                    ((target.as_pointer()).bind_lvalue_const(),)
                )
            ))
            .bind_lvalue_const()
            .as_pointer()
            .decay()
        )
    };
    let targets: Value<Box<[Vec<i8>]>> = Rc::new(RefCell::new(
        (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        {
            let mut __bytes =
                (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"cd").bind_lvalue_const()))
                    .to_c_bytes();
            __bytes.push(0);
            (decay_copy(targets.as_pointer().bind_lvalue()).offset(0)).write(__bytes)
        };
        {
            let mut __bytes =
                (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"ef").bind_lvalue_const()))
                    .to_c_bytes();
            __bytes.push(0);
            (decay_copy(targets.as_pointer().bind_lvalue()).offset(1)).write(__bytes)
        };
    };
    let _dtor_targets = DestroyGuard::new(&targets);
    let mut target_index: i32 = 0;
    {
        let __n: usize = (1_usize);
        (decay_copy(targets.as_pointer().bind_lvalue()).offset(target_index.postfix_inc()))
            .bind_lvalue()
            .as_pointer()
            .with_mut(|__v| {
                __v.pop();
                __v.resize(__n, 0);
                __v.push(0)
            })
    };
    printf!(
        b"element receiver: %s %s %d\n",
        (decay_copy(targets.as_pointer().bind_lvalue()).offset(0))
            .bind_lvalue_const()
            .as_pointer()
            .decay(),
        (decay_copy(targets.as_pointer().bind_lvalue()).offset(1))
            .bind_lvalue_const()
            .as_pointer()
            .decay(),
        target_index
    );
    object!(chained, (Vec<i8>), |chained| (chained.clone())
        .write(vec![0]));
    {
        let __start: usize = (0_usize);
        let __count: usize = (1_usize);
        let __bytes = (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"X").bind_lvalue_const()))
            .with_slice((1_usize), |__s| __s.to_vec());
        let __this = (({
            let __bytes =
                (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"bc").bind_lvalue_const()))
                    .with_slice((2_usize), |__s| __s.to_vec());
            let __this = (({
                let __value: Vec<i8> = (target.as_pointer())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__v| __v.clone());
                let __this = (chained.as_pointer()).bind_lvalue().as_pointer();
                __this.write(__value);
                __this.bind_lvalue()
            })
            .as_pointer())
            .bind_lvalue()
            .as_pointer();
            __this.with_mut(|__v| {
                __v.pop();
                __v.extend_from_slice(&__bytes);
                __v.push(0);
            });
            __this.bind_lvalue()
        })
        .as_pointer())
        .bind_lvalue()
        .as_pointer();
        __this.with_mut(|__v| {
            let __end = std::cmp::min(__start + __count, __v.len().saturating_sub(1));
            __v.splice(__start..__end, __bytes);
        });
        __this.bind_lvalue()
    };
    assert!(
        (((chained.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"Xbc").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
            && ((target.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__v| (decay_copy(
                    Ptr::<Box<[i8]>>::from_string_literal(b"A").bind_lvalue_const()
                ))
                .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s))))
    );
    {
        let __bytes = (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"!").bind_lvalue_const()))
            .with_slice((1_usize), |__s| __s.to_vec());
        let __this = (({
            let __value: Vec<i8> = (((once.as_pointer()).bind_lvalue()).as_pointer())
                .bind_rvalue()
                .as_pointer()
                .with_mut(|__v| std::mem::replace(__v, vec![0]));
            let __this = (chained.as_pointer()).bind_lvalue().as_pointer();
            __this.write(__value);
            __this.bind_lvalue()
        })
        .as_pointer())
        .bind_lvalue()
        .as_pointer();
        __this.with_mut(|__v| {
            __v.pop();
            __v.extend_from_slice(&__bytes);
            __v.push(0);
        });
        __this.bind_lvalue()
    };
    assert!(
        ((chained.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"el!").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
    );
    object!(self_, (Vec<i8>), |self_| {
        let mut __bytes =
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"ab").bind_lvalue_const()))
                .to_c_bytes();
        __bytes.push(0);
        (self_.clone()).write(__bytes)
    });
    let mut self_ptr: Ptr<Vec<i8>> = (self_.as_pointer());
    {
        let __count: usize = (2_usize);
        let __c: i8 = ((self_.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((0_usize))
            .bind_lvalue()
            .read());
        let __this = (self_.as_pointer()).bind_lvalue().as_pointer();
        __this.with_mut(|__v| {
            __v.pop();
            __v.resize(__v.len() + __count, __c);
            __v.push(0);
        });
        __this.bind_lvalue()
    };
    {
        let __count: usize = (1_usize);
        let __c: i8 = (((self_ptr).clone())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((1_usize))
            .bind_lvalue()
            .read());
        let __this = ((self_ptr).clone()).bind_lvalue().as_pointer();
        __this.with_mut(|__v| {
            __v.pop();
            __v.resize(__v.len() + __count, __c);
            __v.push(0);
        });
        __this.bind_lvalue()
    };
    assert!(
        ((self_.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"abaab").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
    );
    {
        let __count: usize = (1_usize);
        let __c: i8 = ('d' as i8);
        let __this = (({
            let __count: usize = (1_usize);
            let __c: i8 = ('c' as i8);
            let __this = ((self_ptr).clone()).bind_lvalue().as_pointer();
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
    let self_ref: LvalueRef<Vec<i8>> = (({
        let __count: usize = (1_usize);
        let __c: i8 = ('e' as i8);
        let __this = (self_.as_pointer()).bind_lvalue().as_pointer();
        __this.with_mut(|__v| {
            __v.pop();
            __v.resize(__v.len() + __count, __c);
            __v.push(0);
        });
        __this.bind_lvalue()
    })
    .clone())
    .bind_lvalue();
    {
        let __count: usize = (1_usize);
        let __c: i8 = ('f' as i8);
        let __this = ((self_ref.as_pointer()).clone()).bind_lvalue().as_pointer();
        __this.with_mut(|__v| {
            __v.pop();
            __v.resize(__v.len() + __count, __c);
            __v.push(0);
        });
        __this.bind_lvalue()
    };
    assert!(
        ((self_.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"abaabcdef").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
    );
    object!(local, (Vec<i8>), |local| {
        let mut __bytes =
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"x").bind_lvalue_const()))
                .to_c_bytes();
        __bytes.push(0);
        (local.clone()).write(__bytes)
    });
    {
        let __count: usize = (1_usize);
        let __c: i8 = ('y' as i8);
        let __this = (({
            let __count: usize = (1_usize);
            let __c: i8 = ((local.as_pointer())
                .bind_lvalue()
                .as_pointer()
                .decay()
                .offset((0_usize))
                .bind_lvalue()
                .read());
            let __this = (local.as_pointer()).bind_lvalue().as_pointer();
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
    {
        let __value: Vec<i8> = (local.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.clone());
        let __this = (local.as_pointer()).bind_lvalue().as_pointer();
        __this.write(__value);
        __this.bind_lvalue()
    };
    assert!(
        ((local.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"xxy").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
    );
    object!(pushed, (Vec<i8>), |pushed| {
        let mut __bytes =
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"a").bind_lvalue_const()))
                .to_c_bytes();
        __bytes.push(0);
        (pushed.clone()).write(__bytes)
    });
    {
        let __c: i8 = ('b' as i8);
        (pushed.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .with_mut(|__v| {
                __v.pop();
                __v.push(__c);
                __v.push(0)
            })
    };
    {
        let __c: i8 = ((pushed.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((0_usize))
            .bind_lvalue()
            .read());
        (pushed.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .with_mut(|__v| {
                __v.pop();
                __v.push(__c);
                __v.push(0)
            })
    };
    let mut pushed_ptr: Ptr<Vec<i8>> = (pushed.as_pointer());
    {
        let __c: i8 = ('c' as i8);
        ((pushed_ptr).clone())
            .bind_lvalue()
            .as_pointer()
            .with_mut(|__v| {
                __v.pop();
                __v.push(__c);
                __v.push(0)
            })
    };
    {
        let __c: i8 = (((pushed_ptr).clone())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .offset((1_usize))
            .bind_lvalue()
            .read());
        ((pushed_ptr).clone())
            .bind_lvalue()
            .as_pointer()
            .with_mut(|__v| {
                __v.pop();
                __v.push(__c);
                __v.push(0)
            })
    };
    let pushed_ref: LvalueRef<Vec<i8>> = <LvalueRef<Vec<i8>>>::bind(pushed.as_pointer());
    {
        let __c: i8 = ('d' as i8);
        ((pushed_ref.as_pointer()).clone())
            .bind_lvalue()
            .as_pointer()
            .with_mut(|__v| {
                __v.pop();
                __v.push(__c);
                __v.push(0)
            })
    };
    assert!(
        (((pushed.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"abacbd").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
            && ((pushed.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__v| __v.len() - 1)
                == 6_usize))
    );
    let mut t0: usize = (s1.as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__v| __v.len() - 1);
    let mut t1: usize = (t0).wrapping_add(((p1.read()) as usize));
    let mut t2: usize = (t1).wrapping_add(
        (s2.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1),
    );
    let mut t3: usize = (t2).wrapping_add(
        (s3.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1),
    );
    let mut t4: usize = (t3).wrapping_add(
        (s4.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1),
    );
    assert!(
        ((t4).wrapping_add(
            (s5.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__v| __v.len() - 1)
        ) == 139_usize)
    );
    {
        temporary!(__tmp_9: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_9,
                (__tmp_9.as_pointer()).write(
                    (-42_i32)
                        .format_into(&mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>(),
                )
            ))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"-42").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
        )
    };
    {
        temporary!(__tmp_10: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_10,
                (__tmp_10.as_pointer()).write(
                    (-9223372036854775807_i64 - 1_i64)
                        .format_into(&mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>(),
                )
            ))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"-9223372036854775808").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
        )
    };
    {
        temporary!(__tmp_11: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_11,
                (__tmp_11.as_pointer()).write(
                    (1_i64 << 40)
                        .format_into(&mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>(),
                )
            ))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"1099511627776").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
        )
    };
    {
        temporary!(__tmp_12: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_12,
                (__tmp_12.as_pointer()).write(
                    (4294967295_u32)
                        .format_into(&mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>(),
                )
            ))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"4294967295").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
        )
    };
    {
        temporary!(__tmp_13: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_13,
                (__tmp_13.as_pointer()).write(
                    (18446744073709551615_u64)
                        .format_into(&mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>(),
                )
            ))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"18446744073709551615").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
        )
    };
    {
        temporary!(__tmp_14: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_14,
                (__tmp_14.as_pointer()).write(
                    (0_u64)
                        .format_into(&mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>(),
                )
            ))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"0").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
        )
    };
    {
        temporary!(__tmp_15: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_15,
                (__tmp_15.as_pointer()).write(
                    libcc2rs::format_c(b"%f", &[VaArg::Double((1.5_f32) as f64)])
                        .into_iter()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>(),
                )
            ))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"1.500000").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
        )
    };
    {
        temporary!(__tmp_16: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_16,
                (__tmp_16.as_pointer()).write(
                    libcc2rs::format_c(b"%f", &[VaArg::Double((-0.25_f64) as f64)])
                        .into_iter()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>(),
                )
            ))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"-0.250000").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
        )
    };
    object!(label, (Vec<i8>), |label| (label.clone()).write(
        (t0 as u64)
            .format_into(&mut std::fmt::NumBuffer::new())
            .bytes()
            .map(|__b| __b as i8)
            .chain([0])
            .collect::<Vec<_>>(),
    ));
    assert!(
        ((label.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"5").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
    );
    let mut five: i32 = (t0 as i32);
    let mut bits: u32 = 4294967280_u32;
    {
        temporary!(__tmp_17: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((temporary!(
                __tmp_17,
                (__tmp_17.as_pointer()).write(
                    (-five)
                        .format_into(&mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>(),
                )
            ))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"-5").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
                && ((temporary!(
                    __tmp_18,
                    (__tmp_18.as_pointer()).write(
                        (!bits)
                            .format_into(&mut std::fmt::NumBuffer::new())
                            .bytes()
                            .map(|__b| __b as i8)
                            .chain([0])
                            .collect::<Vec<_>>(),
                    )
                ))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__v| (decay_copy(
                    Ptr::<Box<[i8]>>::from_string_literal(b"15").bind_lvalue_const()
                ))
                .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s))))
        )
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
