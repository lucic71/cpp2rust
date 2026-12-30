// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    AssignableFromUnsafe, ConstructibleFromUnsafe, ConstructorUnsafe, LvalueRefUnsafe,
    MoveAssignableUnsafe, RvalueRefUnsafe, SwappableUnsafe, ZeroInitializationUnsafe,
};

/// # Safety
/// `args` refer to live objects.
pub unsafe fn new_object_unsafe<T, O, Args>(args: Args) -> Box<T>
where
    T: ConstructibleFromUnsafe<Args, O> + ZeroInitializationUnsafe,
{
    unsafe {
        let mut object = Box::new(T::zero_init());
        T::construct_from(&raw mut *object, args);
        object
    }
}

// TODO: destroy the owned object; this destructor does nothing.
impl<T: ?Sized> crate::DestructibleUnsafe for Option<Box<T>> {
    unsafe fn destroy(_this: LvalueRefUnsafe<Self>) {}
}

impl<T: ?Sized> ConstructorUnsafe<()> for Option<Box<T>> {
    unsafe fn construct(this: *mut Self, _: ()) {
        unsafe { this.write(None) }
    }
}

impl<T: ?Sized> ConstructorUnsafe<(RvalueRefUnsafe<Self>,)> for Option<Box<T>> {
    unsafe fn construct(this: *mut Self, (src,): (RvalueRefUnsafe<Self>,)) {
        let src = src.as_ptr();
        unsafe { std::ptr::write(this, (*src).take()) }
    }
}

impl<T: ?Sized> MoveAssignableUnsafe for Option<Box<T>> {
    unsafe fn move_assign(
        this: LvalueRefUnsafe<Self>,
        src: RvalueRefUnsafe<Self>,
    ) -> LvalueRefUnsafe<Self> {
        let src = src.as_ptr();
        unsafe { *this.as_ptr() = (*src).take() };
        this
    }
}

impl<T: ?Sized> AssignableFromUnsafe<RvalueRefUnsafe<Self>> for Option<Box<T>> {
    unsafe fn assign_from(
        this: LvalueRefUnsafe<Self>,
        rhs: RvalueRefUnsafe<Self>,
    ) -> LvalueRefUnsafe<Self> {
        unsafe {
            <Self as MoveAssignableUnsafe>::move_assign(LvalueRefUnsafe::bind(this.as_ptr()), rhs)
        };
        this
    }
}

impl<T: ?Sized> SwappableUnsafe for Option<Box<T>> {
    unsafe fn swap(this: LvalueRefUnsafe<Self>, other: LvalueRefUnsafe<Self>) {
        unsafe { std::ptr::swap(this.as_ptr(), other.as_ptr()) }
    }
}
