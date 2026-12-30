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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p1_convertible_to_Meters {
    pub value: i32,
}
impl p1_convertible_to_Meters {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p1_convertible_to_Celsius {
    pub degrees: i32,
}
impl p1_convertible_to_Celsius {
    pub unsafe fn constructor_1(this: *mut Self, mut d: i32) {
        (&raw mut (*this).degrees).write(d);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_convertible_to_Ratio {
    pub numerator: i32,
    pub denominator: i32,
}
impl p1_convertible_to_Ratio {
    pub unsafe fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const p1_convertible_to_Ratio);
        return (((*this).numerator) / ((*this).denominator));
    }
}
const _: () = assert!(true, "std::convertible_to<int, Meters>");
const _: () = assert!(!(false), "!std::convertible_to<int, Celsius>");
const _: () = assert!(true, "std::convertible_to<const Ratio &, int>");
pub unsafe fn to_meters_0(mut meters: p1_convertible_to_Meters) -> p1_convertible_to_Meters {
    return meters;
}
pub unsafe fn test_1() {
    let mut meters: p1_convertible_to_Meters = to_meters_0({
        let mut __v: p1_convertible_to_Meters = ZeroInitialization::zero_init();
        p1_convertible_to_Meters::constructor_1(&raw mut __v, 7);
        __v
    });
    assert!(((meters.value) == (7)));
    let mut ratio: p1_convertible_to_Ratio = p1_convertible_to_Ratio {
        numerator: 8,
        denominator: 4,
    };
    let mut value: i32 = p1_convertible_to_Ratio::to_i32(LvalueRef::bind(&raw const ratio));
    assert!(((value) == (2)));
    object!(converted, ((p1_convertible_to_Meters, i32)), |converted| {
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_2: p1_convertible_to_Ratio = ZeroInitialization::zero_init());
        temporary!(__tmp_0: (i32, p1_convertible_to_Ratio) = ZeroInitialization::zero_init());
        Constructor::construct(
            (converted),
            ((temporary!(__tmp_0, {
                <i32 as ConstructibleFrom<_, _>>::construct_from(
                    &raw mut (*(&raw mut __tmp_0)).0,
                    (temporary!(__tmp_1 = 3)).bind_rvalue(),
                );
                <p1_convertible_to_Ratio as ConstructibleFrom<_, _>>::construct_from(
                    &raw mut (*(&raw mut __tmp_0)).1,
                    (temporary!(
                        __tmp_2 = p1_convertible_to_Ratio {
                            numerator: 10,
                            denominator: 5,
                        }
                    ))
                    .bind_rvalue(),
                )
            }))
            .bind_rvalue(),),
        )
    });
    assert!(
        ((((*(((&raw const (*(&mut converted).bind_lvalue_const().as_const_ptr()).0)
            .bind_lvalue_const())
        .as_ptr() as *mut p1_convertible_to_Meters))
            .value)
            == (3))
            && ((*(((&raw const (*(&mut converted).bind_lvalue_const().as_const_ptr()).1)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (2)))
    );
}
pub unsafe fn test_2() {
    object!(source, ((i32, i16)), |source| {
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        {
            <i32 as ConstructibleFrom<_, _>>::construct_from(
                &raw mut (*(source)).0,
                (temporary!(__tmp_3 = 1)).bind_rvalue(),
            );
            <i16 as ConstructibleFrom<_, _>>::construct_from(
                &raw mut (*(source)).1,
                (temporary!(__tmp_4 = 2)).bind_rvalue(),
            )
        }
    });
    object!(converted, ((i64, i32)), |converted| Constructor::construct(
        (converted),
        ((&mut source).bind_lvalue(),)
    ));
    assert!(
        (((*(((&raw const (*(&mut converted).bind_lvalue_const().as_const_ptr()).0)
            .bind_lvalue_const())
        .as_ptr() as *mut i64))
            == (1_i64))
            && ((*(((&raw const (*(&mut converted).bind_lvalue_const().as_const_ptr()).1)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (2)))
    );
    object!(flags, ((bool, f64)), |flags| {
        temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_5: (i32, i32) = ZeroInitialization::zero_init());
        Constructor::construct(
            (flags),
            ((temporary!(__tmp_5, {
                <i32 as ConstructibleFrom<_, _>>::construct_from(
                    &raw mut (*(&raw mut __tmp_5)).0,
                    (temporary!(__tmp_6 = 3)).bind_rvalue(),
                );
                <i32 as ConstructibleFrom<_, _>>::construct_from(
                    &raw mut (*(&raw mut __tmp_5)).1,
                    (temporary!(__tmp_7 = 4)).bind_rvalue(),
                )
            }))
            .bind_rvalue(),),
        )
    });
    assert!(
        ((*(((&raw const (*(&mut flags).bind_lvalue_const().as_const_ptr()).0).bind_lvalue_const())
            .as_ptr() as *mut bool))
            && ((*(((&raw const (*(&mut flags).bind_lvalue_const().as_const_ptr()).1)
                .bind_lvalue_const())
            .as_ptr() as *mut f64))
                == (4_f64)))
    );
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
    return 0;
}
impl Constructor<(RvalueRef<i32>,)> for p1_convertible_to_Meters {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut i32);
        p1_convertible_to_Meters::constructor_1(__return, (*args));
    }
}
impl ConstructibleFrom<(Self,)> for p1_convertible_to_Ratio {
    unsafe fn construct_from(p: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        &({
            let __p: *mut Self = ((p as *const ::libc::c_void).cast_mut()).cast();
            (__p).write((*args));
            __p
        });
    }
}
impl ConversionFunction<i32> for p1_convertible_to_Ratio {
    unsafe fn convert(__return: *mut i32, from: RvalueRef<Self>) {
        let from = (from.as_ptr() as *mut Self);
        __return.write(Self::to_i32(LvalueRef::bind(&(*from))));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
