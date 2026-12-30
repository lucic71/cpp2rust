#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn receiver_0(
    mut m: *mut Map<i32, CxxPair<i32, CxxVector<i32>>>,
    mut v: *mut CxxVector<i32>,
    mut calls: *mut i32,
) -> *mut Map<i32, CxxPair<i32, CxxVector<i32>>> {
    (*calls).prefix_inc();
    (*((CxxVector::element((v).bind_lvalue(), (2_usize))).as_ptr() as *mut i32)) = 9;
    return m;
}
pub unsafe fn hint_1(
    __return: *mut BidirectionalIterator<CxxPair<i32, CxxVector<i32>>>,
    mut m: *mut Map<i32, CxxPair<i32, CxxVector<i32>>>,
    mut v: *mut CxxVector<i32>,
    mut calls: *mut i32,
) {
    (*calls).prefix_inc();
    (*((CxxVector::element((v).bind_lvalue(), (2_usize))).as_ptr() as *mut i32)) = 7;
    (__return).write((*(m).bind_lvalue().as_ptr()).end());
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        let mut select_receiver: i32 = 1;
        'loop_: while ((select_receiver) >= (0)) {
            'for_body: {
                object!(m, (Map<i32, CxxPair<i32, CxxVector<i32>>>), |m| (m)
                    .write(Map::new()));
                object!(v, (CxxVector<i32>), |v| Constructor::construct(
                    (v),
                    ((&mut (CxxInitializerList::new(
                        (&mut ([1, 2, 3,]))
                            .bind_lvalue_const()
                            .as_const_ptr()
                            .cast::<i32>(),
                        3
                    )))
                        .bind_parameter_object(),)
                ));
                let mut a: i32 = 0;
                let mut b: i32 = 0;
                if (select_receiver != 0) {
                    {
                        temporary!(__tmp_2: BidirectionalIterator<CxxPair<i32, CxxVector<i32>>> = ZeroInitialization::zero_init());
                        temporary!(__tmp_1: BidirectionalIterator<CxxPair<i32, CxxVector<i32>>> = ZeroInitialization::zero_init());
                        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
                        {
                            let mut __v: BidirectionalIterator<CxxPair<i32, CxxVector<i32>>> =
                                ZeroInitialization::zero_init();
                            {
                                let mut __tmp_0 = {
                                    receiver_0(
                                        (&mut m as *mut Map<i32, CxxPair<i32, CxxVector<i32>>>),
                                        (&mut v as *mut CxxVector<i32>),
                                        (&mut a as *mut i32),
                                    )
                                };
                                let _ = (temporary!(
                                    __tmp_1,
                                    Constructor::construct(
                                        (&raw mut __tmp_1),
                                        ((temporary!(
                                            __tmp_2,
                                            hint_1(
                                                &raw mut __tmp_2,
                                                (&mut m
                                                    as *mut Map<i32, CxxPair<i32, CxxVector<i32>>>),
                                                (&mut v as *mut CxxVector<i32>),
                                                (&mut b as *mut i32),
                                            )
                                        ))
                                        .bind_lvalue_const(),)
                                    )
                                ))
                                .bind_parameter_object();
                                (&raw mut __v).write(
                                    (*(__tmp_0).bind_lvalue().as_ptr())
                                        .emplace(map_emplace_constructed::<
                                            CxxPair<i32, CxxVector<i32>>,
                                            CxxAllocator<CxxPair<i32, CxxVector<i32>>>,
                                            _,
                                            _,
                                        >((
                                            <RvalueRef<i32>>::bind(temporary!(__tmp_3 = 1)),
                                            <LvalueRef<CxxVector<i32>>>::bind(&mut v),
                                        )))
                                        .first,
                                )
                            };
                        }
                    };
                } else {
                    {
                        temporary!(__tmp_5: BidirectionalIterator<CxxPair<i32, CxxVector<i32>>> = ZeroInitialization::zero_init());
                        temporary!(__tmp_4: BidirectionalIterator<CxxPair<i32, CxxVector<i32>>> = ZeroInitialization::zero_init());
                        temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
                        {
                            let mut __v: BidirectionalIterator<CxxPair<i32, CxxVector<i32>>> =
                                ZeroInitialization::zero_init();
                            {
                                let _ = (temporary!(
                                    __tmp_4,
                                    Constructor::construct(
                                        (&raw mut __tmp_4),
                                        ((temporary!(
                                            __tmp_5,
                                            hint_1(
                                                &raw mut __tmp_5,
                                                (&mut m
                                                    as *mut Map<i32, CxxPair<i32, CxxVector<i32>>>),
                                                (&mut v as *mut CxxVector<i32>),
                                                (&mut b as *mut i32),
                                            )
                                        ))
                                        .bind_lvalue_const(),)
                                    )
                                ))
                                .bind_parameter_object();
                                (&raw mut __v).write(
                                    (*(&mut m).bind_lvalue().as_ptr())
                                        .emplace(map_emplace_constructed::<
                                            CxxPair<i32, CxxVector<i32>>,
                                            CxxAllocator<CxxPair<i32, CxxVector<i32>>>,
                                            _,
                                            _,
                                        >((
                                            <RvalueRef<i32>>::bind(temporary!(__tmp_6 = 1)),
                                            <LvalueRef<CxxVector<i32>>>::bind(&mut v),
                                        )))
                                        .first,
                                )
                            };
                        }
                    };
                }
                let inserted: LvalueRef<Const<CxxVector<i32>>> = ({
                    temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
                    {
                        temporary!(__tmp_7 = 1);
                        (({
                            let __entry = (*(&mut m).bind_lvalue().as_ptr())
                                .get(&*(&mut __tmp_7).bind_lvalue_const().as_const_ptr())
                                .expect("out of range!");
                            (&raw mut (*__entry).second).bind_lvalue()
                        })
                        .as_ptr() as *mut CxxVector<i32>)
                    }
                })
                .bind_lvalue_const();
                libc::printf(
                    c"receiver=%d hint=%d source=%d inserted=%d\n".as_ptr() as *const libc::c_char,
                    (a),
                    (b),
                    (CxxVector::element((&mut v).bind_lvalue(), (2_usize)).read()),
                    (CxxVector::element_const(
                        (inserted.as_ptr() as *const CxxVector<i32>).bind_lvalue_const(),
                        (2_usize),
                    )
                    .read()),
                );
            }
            select_receiver.prefix_dec();
        }
    }
    0
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxPair<i32, CxxVector<i32>>>,
        (RvalueRef<i32>, LvalueRef<CxxVector<i32>>),
        OrphanRuleMarker,
    > for CxxPair<i32, CxxVector<i32>>
{
    unsafe fn emplace_construct(
        mut a: LvalueRef<CxxAllocator<CxxPair<i32, CxxVector<i32>>>>,
        mut p: *mut CxxPair<i32, CxxVector<i32>>,
        __args: (RvalueRef<i32>, LvalueRef<CxxVector<i32>>),
    ) {
        let (mut args_2, mut args_3) = __args;
        &({
            let __p: *mut CxxPair<i32, CxxVector<i32>> = (p as *mut ::libc::c_void).cast();
            {
                <i32 as ConstructibleFrom<_, _>>::construct_from(
                    &raw mut (*(__p)).first,
                    (*args_2),
                );
                <CxxVector<i32> as ConstructibleFrom<_, _>>::construct_from(
                    &raw mut (*(__p)).second,
                    ((args_3.as_ptr() as *mut CxxVector<i32>).bind_lvalue(),),
                )
            };
            __p
        });
    }
}
impl ConstructibleFrom<(LvalueRef<CxxVector<i32>>,), OrphanRuleMarker> for CxxVector<i32> {
    unsafe fn construct_from(mut p: *mut CxxVector<i32>, __args: (LvalueRef<CxxVector<i32>>,)) {
        let (mut args,) = __args;
        &({
            let __p: *mut CxxVector<i32> = ((p as *const ::libc::c_void).cast_mut()).cast();
            Constructor::construct(
                (__p),
                ((args.as_ptr() as *mut CxxVector<i32>).bind_lvalue_const(),),
            );
            __p
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
