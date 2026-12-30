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
pub struct p2_non_const_conversion_function_Gauge {
    pub value: i64,
}
impl p2_non_const_conversion_function_Gauge {
    pub unsafe fn to_i64(this: LvalueRef<Self>) -> i64 {
        let this = (this.as_ptr() as *mut p2_non_const_conversion_function_Gauge);
        return (*(*this).value.prefix_inc());
    }
}
pub unsafe fn test_0() {
    let mut gauge: p2_non_const_conversion_function_Gauge =
        p2_non_const_conversion_function_Gauge { value: 20_i64 };
    let mut converted: i64 =
        p2_non_const_conversion_function_Gauge::to_i64(LvalueRef::bind(&raw mut gauge));
    assert!(((converted) == (21_i64)));
    assert!(((gauge.value) == (21_i64)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_implicit_conversion_function_Ratio {
    pub numerator: i32,
    pub denominator: i32,
}
impl p2_implicit_conversion_function_Ratio {
    pub unsafe fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        return (((*this).numerator) / ((*this).denominator));
    }
}
pub unsafe fn test_1() {
    let mut ratio: p2_implicit_conversion_function_Ratio = p2_implicit_conversion_function_Ratio {
        numerator: 9,
        denominator: 3,
    };
    let mut value: i32 =
        p2_implicit_conversion_function_Ratio::to_i32(LvalueRef::bind(&raw const ratio));
    assert!(((value) == (3)));
    object!(
        source,
        ((
            p2_implicit_conversion_function_Ratio,
            p2_implicit_conversion_function_Ratio
        )),
        |source| {
            temporary!(__tmp_0: p2_implicit_conversion_function_Ratio = ZeroInitialization::zero_init());
            temporary!(__tmp_1: p2_implicit_conversion_function_Ratio = ZeroInitialization::zero_init());
            {
                <p2_implicit_conversion_function_Ratio as ConstructibleFrom<_, _>>::construct_from(
                    &raw mut (*(source)).0,
                    (temporary!(
                        __tmp_0 = p2_implicit_conversion_function_Ratio {
                            numerator: 8,
                            denominator: 2,
                        }
                    ))
                    .bind_rvalue(),
                );
                <p2_implicit_conversion_function_Ratio as ConstructibleFrom<_, _>>::construct_from(
                    &raw mut (*(source)).1,
                    (temporary!(
                        __tmp_1 = p2_implicit_conversion_function_Ratio {
                            numerator: 6,
                            denominator: 3,
                        }
                    ))
                    .bind_rvalue(),
                )
            }
        }
    );
    object!(converted, ((i32, i64)), |converted| Constructor::construct(
        (converted),
        ((&mut source).bind_lvalue(),)
    ));
    assert!(
        (((*(((&raw const (*(&mut converted).bind_lvalue_const().as_const_ptr()).0)
            .bind_lvalue_const())
        .as_ptr() as *mut i32))
            == (4))
            && ((*(((&raw const (*(&mut converted).bind_lvalue_const().as_const_ptr()).1)
                .bind_lvalue_const())
            .as_ptr() as *mut i64))
                == (2_i64)))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_explicit_conversion_function_Flag {
    pub value: i32,
}
impl p2_explicit_conversion_function_Flag {
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const p2_explicit_conversion_function_Flag);
        return (((*this).value) != (0));
    }
}
pub unsafe fn test_2() {
    let mut on: p2_explicit_conversion_function_Flag =
        p2_explicit_conversion_function_Flag { value: 1 };
    let mut off: p2_explicit_conversion_function_Flag =
        p2_explicit_conversion_function_Flag { value: 0 };
    assert!((p2_explicit_conversion_function_Flag::to_bool(LvalueRef::bind(&raw const on),)));
    assert!((!(p2_explicit_conversion_function_Flag::to_bool(LvalueRef::bind(&raw const off),))));
    let mut cast: bool =
        p2_explicit_conversion_function_Flag::to_bool(LvalueRef::bind(&raw const on));
    assert!((cast));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct p2_conversion_function_to_class_Celsius {
    pub degrees: i32,
}
impl p2_conversion_function_to_class_Celsius {
    pub unsafe fn constructor_1(this: *mut Self, mut d: i32) {
        (&raw mut (*this).degrees).write(d);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<p2_conversion_function_to_class_Celsius>>,
    ) {
        let other = (other.as_ptr() as *const p2_conversion_function_to_class_Celsius);
        (&raw mut (*this).degrees).write((((*other).degrees) + (100)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_conversion_function_to_class_Kelvin {
    pub degrees: i32,
}
impl p2_conversion_function_to_class_Kelvin {
    pub unsafe fn to_p2_conversion_function_to_class_Celsius(
        this: LvalueRef<Const<Self>>,
        __return: *mut p2_conversion_function_to_class_Celsius,
    ) {
        let this = (this.as_ptr() as *const p2_conversion_function_to_class_Kelvin);
        p2_conversion_function_to_class_Celsius::constructor_1(
            __return,
            (((*this).degrees) - (273)),
        );
        return;
    }
}
pub unsafe fn test_3() {
    let mut kelvin: p2_conversion_function_to_class_Kelvin =
        p2_conversion_function_to_class_Kelvin { degrees: 300 };
    object!(
        celsius,
        (p2_conversion_function_to_class_Celsius),
        |celsius| {
            p2_conversion_function_to_class_Kelvin::to_p2_conversion_function_to_class_Celsius(
                LvalueRef::bind(&raw const kelvin),
                celsius,
            )
        }
    );
    assert!(((celsius.degrees) == (27)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_conversion_function_to_reference_Holder {
    pub value: i32,
}
impl p1_conversion_function_to_reference_Holder {
    pub unsafe fn to_pmuti32(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut p1_conversion_function_to_reference_Holder);
        return LvalueRef::bind(&mut (*this).value);
    }
}
pub unsafe fn test_4() {
    let mut holder: p1_conversion_function_to_reference_Holder =
        p1_conversion_function_to_reference_Holder { value: 1 };
    let ref_: *mut i32 =
        ((p1_conversion_function_to_reference_Holder::to_pmuti32(LvalueRef::bind(&raw mut holder)))
            .as_ptr() as *mut i32);
    (*ref_) = 5;
    assert!(((holder.value) == (5)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_1();
    test_2();
    test_3();
    test_4();
    return 0;
}
impl ConstructibleFrom<(Self,)> for p2_implicit_conversion_function_Ratio {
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
impl ConversionFunction<i32> for p2_implicit_conversion_function_Ratio {
    unsafe fn convert(__return: *mut i32, from: RvalueRef<Self>) {
        let from = (from.as_ptr() as *mut Self);
        __return.write(Self::to_i32(LvalueRef::bind(&(*from))));
    }
}
impl ConversionFunction<i64> for p2_implicit_conversion_function_Ratio {
    unsafe fn convert(__return: *mut i64, from: RvalueRef<Self>) {
        let from = (from.as_ptr() as *mut Self);
        __return.write((Self::to_i32(LvalueRef::bind(&(*from))) as i64));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
