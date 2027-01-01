#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn push_0(
    mut v: LvalueRef<CxxVector<Vec<libc::c_char>>>,
    s: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    CxxVector::push_back(
        (v.as_ptr() as *mut CxxVector<Vec<libc::c_char>>).bind_lvalue(),
        (s.as_ptr() as *const Vec<libc::c_char>).bind_lvalue_const(),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<Vec<CxxVector<Vec<libc::c_char>>>>), |v| {
        Constructor::construct((v), ())
    });
    CxxVector::emplace_back((&mut v).bind_lvalue(), ());
    CxxVector::emplace_back((&mut v).bind_lvalue(), ());
    object!(row, (CxxVector<Vec<libc::c_char>>), |row| {
        Constructor::construct((row), ())
    });
    {
        temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut row).bind_lvalue(),
            (temporary!(
                __tmp_0,
                (&raw mut __tmp_0).write(
                    std::slice::from_raw_parts(
                        (c"a".as_ptr()),
                        (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec(),
                )
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut row).bind_lvalue(),
            (temporary!(
                __tmp_1,
                (&raw mut __tmp_1).write(
                    std::slice::from_raw_parts(
                        (c"bc".as_ptr()),
                        (0..).take_while(|&i| *(c"bc".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec(),
                )
            ))
            .bind_rvalue(),
        )
    };
    (&mut *((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr()
        as *mut Vec<CxxVector<Vec<libc::c_char>>>)
        .bind_lvalue()
        .as_ptr())
        .push(copy_constructed(
            (&mut row).bind_lvalue_const().as_const_ptr(),
        ));
    {
        temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut row).bind_lvalue(),
            (temporary!(
                __tmp_2,
                (&raw mut __tmp_2).write(
                    std::slice::from_raw_parts(
                        (c"def".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"def".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec(),
                )
            ))
            .bind_rvalue(),
        )
    };
    (&mut *((CxxVector::element((&mut v).bind_lvalue(), (1_usize))).as_ptr()
        as *mut Vec<CxxVector<Vec<libc::c_char>>>)
        .bind_lvalue()
        .as_ptr())
        .push(copy_constructed(
            (&mut row).bind_lvalue_const().as_const_ptr(),
        ));
    deque_emplace_back::<
        CxxVector<Vec<libc::c_char>>,
        CxxAllocator<CxxVector<Vec<libc::c_char>>>,
        _,
        _,
    >(
        &mut *((CxxVector::element((&mut v).bind_lvalue(), (1_usize))).as_ptr()
            as *mut Vec<CxxVector<Vec<libc::c_char>>>)
            .bind_lvalue()
            .as_ptr(),
        (),
    )
    .bind_lvalue();
    {
        temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (({
                let __v = &mut *((CxxVector::element((&mut v).bind_lvalue(), (1_usize))).as_ptr()
                    as *mut Vec<CxxVector<Vec<libc::c_char>>>)
                    .bind_lvalue()
                    .as_ptr();
                let __n = __v.len() - 1;
                (&mut __v[__n]).bind_lvalue()
            })
            .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                .bind_lvalue(),
            (temporary!(__tmp_3, {
                let mut __tmp2 = (*((CxxVector::element(
                    (({
                        let __v = &mut *((CxxVector::element((&mut v).bind_lvalue(), (0_usize)))
                            .as_ptr()
                            as *mut Vec<CxxVector<Vec<libc::c_char>>>)
                            .bind_lvalue()
                            .as_ptr();
                        (&mut __v[0]).bind_lvalue()
                    })
                    .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                        .bind_lvalue(),
                    (1_usize),
                ))
                .as_ptr() as *mut Vec<libc::c_char>)
                    .bind_lvalue_const()
                    .as_const_ptr())
                .clone();
                __tmp2.pop();
                __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                    (c"x".as_ptr()),
                    (0..).position(|i| *(c"x".as_ptr()).add(i) == 0).unwrap(),
                ));
                __tmp2.push(0);
                (&raw mut __tmp_3).write(__tmp2)
            }))
            .bind_rvalue(),
        )
    };
    assert!(
        ((CxxVector::size(
            (({
                let __v = &mut *((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr()
                    as *mut Vec<CxxVector<Vec<libc::c_char>>>)
                    .bind_lvalue()
                    .as_ptr();
                (&mut __v[0]).bind_lvalue()
            })
            .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                .bind_lvalue_const()
        )) == (2_usize))
    );
    assert!(
        (((CxxVector::size(
            (({
                let __v = &mut *((CxxVector::element((&mut v).bind_lvalue(), (1_usize))).as_ptr()
                    as *mut Vec<CxxVector<Vec<libc::c_char>>>)
                    .bind_lvalue()
                    .as_ptr();
                (&mut __v[0]).bind_lvalue()
            })
            .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                .bind_lvalue_const()
        )) == (3_usize))
            && (*((CxxVector::element(
                (({
                    let __v = &mut *((CxxVector::element((&mut v).bind_lvalue(), (1_usize)))
                        .as_ptr()
                        as *mut Vec<CxxVector<Vec<libc::c_char>>>)
                        .bind_lvalue()
                        .as_ptr();
                    (&mut __v[0]).bind_lvalue()
                })
                .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                    .bind_lvalue(),
                (2_usize)
            ))
            .as_ptr() as *mut Vec<libc::c_char>)
                .bind_lvalue_const()
                .as_const_ptr()
                == {
                    std::slice::from_raw_parts(
                        (c"def".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"def".as_ptr()).add(i) != 0)
                            .count()
                            + 1,
                    )
                    .to_vec()
                }))
    );
    assert!(
        (*((CxxVector::element(
            (({
                let __v = &mut *((CxxVector::element((&mut v).bind_lvalue(), (1_usize))).as_ptr()
                    as *mut Vec<CxxVector<Vec<libc::c_char>>>)
                    .bind_lvalue()
                    .as_ptr();
                let __n = __v.len() - 1;
                (&mut __v[__n]).bind_lvalue()
            })
            .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                .bind_lvalue(),
            (0_usize)
        ))
        .as_ptr() as *mut Vec<libc::c_char>)
            .bind_lvalue_const()
            .as_const_ptr()
            == {
                std::slice::from_raw_parts(
                    (c"bcx".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"bcx".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            })
    );
    object!(
        copy,
        (CxxVector<Vec<CxxVector<Vec<libc::c_char>>>>),
        |copy| Constructor::construct((copy), ((&mut v).bind_lvalue_const(),))
    );
    {
        temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
        match (<LvalueRef<Vec<libc::c_char>>>::bind(
            (temporary!(
                __tmp_5,
                (&raw mut __tmp_5).write(
                    std::slice::from_raw_parts(
                        (c"z".as_ptr()),
                        (0..).take_while(|&i| *(c"z".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec(),
                )
            ) as *mut Vec<libc::c_char>),
        ),)
        {
            (__tmp_4,) => {
                let __value: Vec<libc::c_char> = std::mem::replace(
                    &mut *(__tmp_4.as_ptr() as *mut Vec<libc::c_char>)
                        .bind_rvalue()
                        .as_ptr(),
                    vec![0],
                );
                let __this = ((CxxVector::element(
                    (({
                        let __v = &mut *((CxxVector::element((&mut copy).bind_lvalue(), (0_usize)))
                            .as_ptr()
                            as *mut Vec<CxxVector<Vec<libc::c_char>>>)
                            .bind_lvalue()
                            .as_ptr();
                        (&mut __v[0]).bind_lvalue()
                    })
                    .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                        .bind_lvalue(),
                    (0_usize),
                ))
                .as_ptr() as *mut Vec<libc::c_char>)
                    .bind_lvalue()
                    .as_ptr();
                *__this = __value;
                __this.bind_lvalue()
            }
        }
    };
    (*(({
        let __s = &mut *((CxxVector::element(
            (({
                let __v = &mut *((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr()
                    as *mut Vec<CxxVector<Vec<libc::c_char>>>)
                    .bind_lvalue()
                    .as_ptr();
                (&mut __v[0]).bind_lvalue()
            })
            .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                .bind_lvalue(),
            (1_usize),
        ))
        .as_ptr() as *mut Vec<libc::c_char>)
            .bind_lvalue()
            .as_ptr();
        if (0_usize) >= __s.len() - 1 {
            panic!("out of bounds access")
        }
        (&mut __s[(0_usize)]).bind_lvalue()
    })
    .as_ptr() as *mut libc::c_char)) = ('B' as libc::c_char);
    assert!(
        ((*((CxxVector::element(
            (({
                let __v = &mut *((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr()
                    as *mut Vec<CxxVector<Vec<libc::c_char>>>)
                    .bind_lvalue()
                    .as_ptr();
                (&mut __v[0]).bind_lvalue()
            })
            .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                .bind_lvalue(),
            (0_usize)
        ))
        .as_ptr() as *mut Vec<libc::c_char>)
            .bind_lvalue_const()
            .as_const_ptr()
            == {
                std::slice::from_raw_parts(
                    (c"a".as_ptr()),
                    (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            })
            && (*((CxxVector::element(
                (({
                    let __v = &mut *((CxxVector::element((&mut copy).bind_lvalue(), (0_usize)))
                        .as_ptr()
                        as *mut Vec<CxxVector<Vec<libc::c_char>>>)
                        .bind_lvalue()
                        .as_ptr();
                    (&mut __v[0]).bind_lvalue()
                })
                .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                    .bind_lvalue(),
                (0_usize)
            ))
            .as_ptr() as *mut Vec<libc::c_char>)
                .bind_lvalue_const()
                .as_const_ptr()
                == {
                    std::slice::from_raw_parts(
                        (c"z".as_ptr()),
                        (0..).take_while(|&i| *(c"z".as_ptr()).add(i) != 0).count() + 1,
                    )
                    .to_vec()
                }))
    );
    assert!(
        ((*((CxxVector::element(
            (({
                let __v = &mut *((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr()
                    as *mut Vec<CxxVector<Vec<libc::c_char>>>)
                    .bind_lvalue()
                    .as_ptr();
                (&mut __v[0]).bind_lvalue()
            })
            .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                .bind_lvalue(),
            (1_usize)
        ))
        .as_ptr() as *mut Vec<libc::c_char>)
            .bind_lvalue_const()
            .as_const_ptr()
            == {
                std::slice::from_raw_parts(
                    (c"Bc".as_ptr()),
                    (0..).take_while(|&i| *(c"Bc".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            })
            && (*((CxxVector::element(
                (({
                    let __v = &mut *((CxxVector::element((&mut copy).bind_lvalue(), (0_usize)))
                        .as_ptr()
                        as *mut Vec<CxxVector<Vec<libc::c_char>>>)
                        .bind_lvalue()
                        .as_ptr();
                    (&mut __v[0]).bind_lvalue()
                })
                .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                    .bind_lvalue(),
                (1_usize)
            ))
            .as_ptr() as *mut Vec<libc::c_char>)
                .bind_lvalue_const()
                .as_const_ptr()
                == {
                    std::slice::from_raw_parts(
                        (c"bc".as_ptr()),
                        (0..).take_while(|&i| *(c"bc".as_ptr()).add(i) != 0).count() + 1,
                    )
                    .to_vec()
                }))
    );
    (&mut *((CxxVector::element((&mut v).bind_lvalue(), (1_usize))).as_ptr()
        as *mut Vec<CxxVector<Vec<libc::c_char>>>)
        .bind_lvalue()
        .as_ptr())
        .remove(0);
    assert!(
        (*((CxxVector::element(
            (({
                let __v = &mut *((CxxVector::element((&mut v).bind_lvalue(), (1_usize))).as_ptr()
                    as *mut Vec<CxxVector<Vec<libc::c_char>>>)
                    .bind_lvalue()
                    .as_ptr();
                (&mut __v[0]).bind_lvalue()
            })
            .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                .bind_lvalue(),
            (0_usize)
        ))
        .as_ptr() as *mut Vec<libc::c_char>)
            .bind_lvalue_const()
            .as_const_ptr()
            == {
                std::slice::from_raw_parts(
                    (c"bcx".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"bcx".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            })
    );
    assert!(
        ((CxxVector::size(
            (({
                let __v =
                    &mut *((CxxVector::element((&mut copy).bind_lvalue(), (1_usize))).as_ptr()
                        as *mut Vec<CxxVector<Vec<libc::c_char>>>)
                        .bind_lvalue()
                        .as_ptr();
                (&mut __v[0]).bind_lvalue()
            })
            .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                .bind_lvalue_const()
        )) == (3_usize))
    );
    assert!(((CxxVector::size((&mut row).bind_lvalue_const())) == (3_usize)));
    object!(d, (Vec<i32>), |d| (d).write(Vec::new()));
    let mut first: i32 = 1;
    let mut last: i32 = 2;
    (&mut *(&mut d).bind_lvalue().as_ptr()).push(copy_constructed(
        (&mut first).bind_lvalue_const().as_const_ptr(),
    ));
    (&mut *(&mut d).bind_lvalue().as_ptr()).push(copy_constructed(
        (&mut last).bind_lvalue_const().as_const_ptr(),
    ));
    let mut r: LvalueRef<i32> = ({
        let __v = &mut *(&mut d).bind_lvalue().as_ptr();
        (&mut __v[0]).bind_lvalue()
    })
    .bind_lvalue();
    (*r) = 5;
    let c: LvalueRef<Const<i32>> = ({
        let __v = &mut *(&mut d).bind_lvalue().as_ptr();
        let __n = __v.len() - 1;
        (&mut __v[__n]).bind_lvalue()
    })
    .bind_lvalue_const();
    assert!(
        ((({
            let __v = &mut *(&mut d).bind_lvalue().as_ptr();
            (&mut __v[0]).bind_lvalue()
        }
        .read())
            == (5))
            && ((*c) == (2)))
    );
    object!(ints, (Vec<i32>), |ints| Constructor::construct(
        (ints),
        ((&mut d).bind_lvalue_const(),)
    ));
    (*(({
        let __v = &mut *(&mut ints).bind_lvalue().as_ptr();
        (&mut __v[0]).bind_lvalue()
    })
    .as_ptr() as *mut i32)) = 7;
    assert!(
        (((({
            let __v = &mut *(&mut ints).bind_lvalue().as_ptr();
            (&mut __v[0]).bind_lvalue()
        }
        .read())
            == (7))
            && (({
                let __v = &mut *(&mut ints).bind_lvalue().as_ptr();
                let __n = __v.len() - 1;
                (&mut __v[__n]).bind_lvalue()
            }
            .read())
                == (2)))
            && (({
                let __v = &mut *(&mut d).bind_lvalue().as_ptr();
                (&mut __v[0]).bind_lvalue()
            }
            .read())
                == (5)))
    );
    object!(text, (Vec<libc::c_char>), |text| (text).write(
        std::slice::from_raw_parts(
            (c"text".as_ptr()),
            (0..)
                .take_while(|&i| *(c"text".as_ptr()).add(i) != 0)
                .count()
                + 1
        )
        .to_vec(),
    ));
    push_0(
        <LvalueRef<CxxVector<Vec<libc::c_char>>>>::bind(&mut row),
        <LvalueRef<Const<Vec<libc::c_char>>>>::bind(&text),
    );
    (*(((&mut *(&mut text).bind_lvalue().as_ptr())
        .as_mut_ptr()
        .add((0_usize))
        .bind_lvalue())
    .as_ptr() as *mut libc::c_char)) = ('n' as libc::c_char);
    push_0(
        <LvalueRef<CxxVector<Vec<libc::c_char>>>>::bind(&mut row),
        <LvalueRef<Const<Vec<libc::c_char>>>>::bind(&text),
    );
    ({
        let mut _v: LvalueRef<CxxVector<Vec<libc::c_char>>> =
            <LvalueRef<CxxVector<Vec<libc::c_char>>>>::bind(&mut row);
        let _s: LvalueRef<Const<Vec<libc::c_char>>> = <LvalueRef<Const<Vec<libc::c_char>>>>::bind(
            &(*((CxxVector::element((&mut row).bind_lvalue(), (3_usize))).as_ptr()
                as *mut Vec<libc::c_char>)),
        );
        push_0(_v, _s)
    });
    assert!(
        ((((CxxVector::size((&mut row).bind_lvalue_const())) == (6_usize))
            && (*((CxxVector::element((&mut row).bind_lvalue(), (3_usize))).as_ptr()
                as *mut Vec<libc::c_char>)
                .bind_lvalue_const()
                .as_const_ptr()
                == {
                    std::slice::from_raw_parts(
                        (c"text".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"text".as_ptr()).add(i) != 0)
                            .count()
                            + 1,
                    )
                    .to_vec()
                }))
            && (*((CxxVector::element((&mut row).bind_lvalue(), (4_usize))).as_ptr()
                as *mut Vec<libc::c_char>)
                .bind_lvalue_const()
                .as_const_ptr()
                == {
                    std::slice::from_raw_parts(
                        (c"next".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"next".as_ptr()).add(i) != 0)
                            .count()
                            + 1,
                    )
                    .to_vec()
                }))
    );
    assert!(
        ((*((CxxVector::element((&mut row).bind_lvalue(), (5_usize))).as_ptr()
            as *mut Vec<libc::c_char>)
            .bind_lvalue_const()
            .as_const_ptr()
            == {
                std::slice::from_raw_parts(
                    (c"text".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"text".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            })
            && (((&*((CxxVector::element((&mut row).bind_lvalue(), (5_usize))).as_ptr()
                as *mut Vec<libc::c_char>)
                .bind_lvalue_const()
                .as_const_ptr())
                .len()
                - 1)
                == (4_usize)))
    );
    return 0;
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<CxxAllocator<Vec<CxxVector<Vec<libc::c_char>>>>, (), OrphanRuleMarker>
    for Vec<CxxVector<Vec<libc::c_char>>>
{
    unsafe fn emplace_construct(
        mut a: LvalueRef<CxxAllocator<Vec<CxxVector<Vec<libc::c_char>>>>>,
        mut p: *mut Vec<CxxVector<Vec<libc::c_char>>>,
        __args: (),
    ) {
        let () = __args;
        &({
            let __p: *mut Vec<CxxVector<Vec<libc::c_char>>> = (p as *mut ::libc::c_void).cast();
            (__p).write(Vec::new());
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<CxxVector<Vec<libc::c_char>>>, (), OrphanRuleMarker>
    for CxxVector<Vec<libc::c_char>>
{
    unsafe fn emplace_construct(
        mut a: LvalueRef<CxxAllocator<CxxVector<Vec<libc::c_char>>>>,
        mut p: *mut CxxVector<Vec<libc::c_char>>,
        __args: (),
    ) {
        let () = __args;
        &({
            let __p: *mut CxxVector<Vec<libc::c_char>> = (p as *mut ::libc::c_void).cast();
            Constructor::construct((__p), ());
            __p
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
