// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![allow(clippy::missing_safety_doc, private_bounds)]

use std::cell::RefCell;
use std::mem::MaybeUninit;
use std::rc::Rc;

use crate::rc::{AsPointer, Ptr, Value};
use crate::reference::{
    Const, LvalueRef, LvalueRefUnsafe, RemoveCvref, RvalueRef, RvalueRefUnsafe,
};
use crate::reinterpret::ByteRepr;
use crate::*;

pub trait CopyAssignable: MoveAssignable {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self>;
}

pub trait MoveAssignable: ByteRepr + Sized {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self>;
}

pub trait Swappable: ByteRepr + Sized {
    fn swap(this: LvalueRef<Self>, other: LvalueRef<Self>);
}

pub trait CopyAssignableUnsafe: MoveAssignableUnsafe {
    /// # Safety
    /// `src` must point to a live value.
    unsafe fn copy_assign(
        this: crate::LvalueRefUnsafe<Self>,
        src: crate::LvalueRefUnsafe<crate::Const<Self>>,
    ) -> crate::LvalueRefUnsafe<Self>;
}

pub trait MoveAssignableUnsafe: Sized {
    /// # Safety
    /// `src` must point to a live value.
    unsafe fn move_assign(
        this: crate::LvalueRefUnsafe<Self>,
        src: crate::RvalueRefUnsafe<Self>,
    ) -> crate::LvalueRefUnsafe<Self>;
}

pub trait SwappableUnsafe: Sized {
    /// # Safety
    /// `other` must point to a live value.
    unsafe fn swap(this: LvalueRefUnsafe<Self>, other: LvalueRefUnsafe<Self>);
}

pub trait LessThanComparable<
    U: ByteRepr = Self,
    L: RemoveCvref<Type = Self> = LvalueRef<Const<Self>>,
    R: RemoveCvref<Type = U> = LvalueRef<Const<U>>,
>: ByteRepr + Sized
{
    type Result: BooleanTestable + ZeroInitialization;

    fn less(__return: Ptr<Self::Result>, a: L, b: R);

    fn is_less(a: L, b: R) -> bool {
        let __r: Value<Self::Result> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Self::less(__r.as_pointer(), a, b);
        let __v: Value<bool> = Rc::new(RefCell::new(false));
        <Self::Result as ConvertibleTo<bool>>::convert(
            __v.as_pointer(),
            RvalueRef::bind(__r.as_pointer()),
        );
        __v.as_pointer().read()
    }
}

pub trait LessThanComparableUnsafe<
    U: ByteRepr = Self,
    L: RemoveCvref<Type = Self> = LvalueRefUnsafe<Const<Self>>,
    R: RemoveCvref<Type = U> = LvalueRefUnsafe<Const<U>>,
>: ByteRepr + Sized
{
    type Result: BooleanTestableUnsafe + ZeroInitializationUnsafe;

    /// # Safety
    /// `__return` must point to writable storage for the result, and `a` and `b` must refer to
    /// live values.
    unsafe fn less(__return: *mut Self::Result, a: L, b: R);
    /// # Safety
    /// `a` and `b` must refer to live values.
    unsafe fn is_less(a: L, b: R) -> bool {
        unsafe {
            let mut __r: Self::Result = ZeroInitializationUnsafe::zero_init();
            Self::less(&raw mut __r, a, b);
            let mut __v = false;
            <Self::Result as ConvertibleToUnsafe<bool>>::convert(
                &raw mut __v,
                RvalueRefUnsafe::bind(&raw mut __r),
            );
            __v
        }
    }
}

pub trait Cpp17EqualityComparable<
    U: ByteRepr = Self,
    L: RemoveCvref<Type = Self> = LvalueRef<Const<Self>>,
    R: RemoveCvref<Type = U> = LvalueRef<Const<U>>,
>: ByteRepr + Sized
{
    type EqualResult: BooleanTestable + ZeroInitialization;

    fn equal(__return: Ptr<Self::EqualResult>, a: L, b: R);

    fn is_equal(a: L, b: R) -> bool {
        let __r: Value<Self::EqualResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Self::equal(__r.as_pointer(), a, b);
        let __v: Value<bool> = Rc::new(RefCell::new(false));
        <Self::EqualResult as ConvertibleTo<bool>>::convert(
            __v.as_pointer(),
            RvalueRef::bind(__r.as_pointer()),
        );
        __v.as_pointer().read()
    }
}

pub trait Cpp17EqualityComparableUnsafe<
    U: ByteRepr = Self,
    L: RemoveCvref<Type = Self> = LvalueRefUnsafe<Const<Self>>,
    R: RemoveCvref<Type = U> = LvalueRefUnsafe<Const<U>>,
>: ByteRepr + Sized
{
    type EqualResult: BooleanTestableUnsafe + ZeroInitializationUnsafe;

    /// # Safety
    /// `__return` must point to writable storage for the result, and `a` and `b` must refer to
    /// live values.
    unsafe fn equal(__return: *mut Self::EqualResult, a: L, b: R);
    /// # Safety
    /// `a` and `b` must refer to live values.
    unsafe fn is_equal(a: L, b: R) -> bool {
        unsafe {
            let mut __r: Self::EqualResult = ZeroInitializationUnsafe::zero_init();
            Self::equal(&raw mut __r, a, b);
            let mut __v = false;
            <Self::EqualResult as ConvertibleToUnsafe<bool>>::convert(
                &raw mut __v,
                RvalueRefUnsafe::bind(&raw mut __r),
            );
            __v
        }
    }
}

pub(crate) fn pointer<T: ByteRepr>(value: &Value<T>) -> Ptr<T> {
    <Value<T> as AsPointer<T>>::as_pointer(value)
}

// TODO: remove me.
pub fn move_constructed<T: ZeroInitialization + MoveConstructible>(src: &Ptr<T>) -> T {
    let dst: Value<T> = Rc::new(RefCell::new(T::zero_init()));
    <T as crate::Constructor<(crate::RvalueRef<T>,)>>::construct(
        pointer(&dst),
        (crate::RvalueRef::bind(src.clone()),),
    );
    Rc::try_unwrap(dst).ok().unwrap().into_inner()
}

// TODO: remove me.
// A copy of the value that src points to, by its copy constructor, which a
// type with Clone clones.
pub fn copy_constructed<T: ZeroInitialization + CopyConstructible>(
    src: impl Into<ConstPtr<T>>,
) -> T {
    T::copied(src.into())
}

// TODO: remove me.
pub(crate) fn copy_constructed_in_storage<T: ZeroInitialization + CopyConstructible>(
    src: ConstPtr<T>,
) -> T {
    let dst: Value<T> = Rc::new(RefCell::new(T::zero_init()));
    <T as crate::Constructor<(crate::LvalueRef<crate::Const<T>>,)>>::construct(
        pointer(&dst),
        (crate::LvalueRef::bind(src),),
    );
    Rc::try_unwrap(dst).ok().unwrap().into_inner()
}

// TODO: remove me.
/// # Safety
/// `src` must point to a live value.
pub unsafe fn copy_constructed_unsafe<T: CopyConstructibleUnsafe>(src: *const T) -> T {
    let mut dst = std::mem::MaybeUninit::<T>::uninit();
    unsafe {
        <T as crate::ConstructorUnsafe<(crate::LvalueRefUnsafe<crate::Const<T>>,)>>::construct(
            &mut *dst.as_mut_ptr(),
            (crate::LvalueRefUnsafe::bind(src),),
        );
        dst.assume_init()
    }
}

// TODO: remove me.
pub unsafe fn move_constructed_unsafe<T: MoveConstructibleUnsafe>(src: *mut T) -> T {
    let mut dst = std::mem::MaybeUninit::<T>::uninit();
    unsafe {
        <T as crate::ConstructorUnsafe<(crate::RvalueRefUnsafe<T>,)>>::construct(
            &mut *dst.as_mut_ptr(),
            (crate::RvalueRefUnsafe::bind(src),),
        );
        dst.assume_init()
    }
}

// What std::swap is passed: references, or two different variables with scalars.
pub trait SwapOperand {
    fn swap_with(self, other: Self);
}

impl<T> SwapOperand for &mut T {
    fn swap_with(self, other: Self) {
        std::mem::swap(self, other)
    }
}

impl<T> SwapOperand for crate::LvalueRef<T>
where
    T: MoveConstructible + MoveAssignable + Destructible + ZeroInitialization,
{
    fn swap_with(self, other: Self) {
        let storage: Value<T> = Rc::new(RefCell::new(T::zero_init()));
        let tmp = AsPointer::<T>::as_pointer(&storage);
        <T as crate::Constructor<(crate::RvalueRef<T>,)>>::construct(
            tmp.clone(),
            (crate::RvalueRef::bind(self.as_pointer()),),
        );
        T::move_assign(self, crate::RvalueRef::bind(other.as_pointer()));
        T::move_assign(other, crate::RvalueRef::bind(tmp.clone()));
        T::destroy(crate::LvalueRef::bind(tmp.clone()));
    }
}

pub fn swap<S: SwapOperand>(this: S, other: S) {
    this.swap_with(other)
}

/// # Safety
/// `other` must point to a live value.
pub unsafe fn swap_unsafe<T>(this: crate::LvalueRefUnsafe<T>, other: crate::LvalueRefUnsafe<T>)
where
    T: MoveConstructibleUnsafe + MoveAssignableUnsafe + DestructibleUnsafe,
{
    let mut tmp = MaybeUninit::<T>::uninit();
    unsafe {
        <T as crate::ConstructorUnsafe<(crate::RvalueRefUnsafe<T>,)>>::construct(
            tmp.as_mut_ptr(),
            (crate::RvalueRefUnsafe::bind(this.as_ptr()),),
        );
        MoveAssignableUnsafe::move_assign(this, crate::RvalueRefUnsafe::bind(other.as_ptr()));
        MoveAssignableUnsafe::move_assign(other, crate::RvalueRefUnsafe::bind(tmp.as_mut_ptr()));
        T::destroy(crate::LvalueRefUnsafe::bind(tmp.as_mut_ptr()));
    }
}
