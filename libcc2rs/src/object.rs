// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The lifetime of a C++ object: construction picks its constructor from its
// source as C++ overload resolution does, and a local object is destroyed at
// the end of its scope.
//
//     object!(a, Buffer(4));                        // Buffer a(4);
//     object!(a, Buffer::construct_2(4, 5));        // an overload of many
//     object!(b, Buffer::constructor_3(LvalueRef::bind(a.as_pointer())));  // Buffer b = a;
//     object!(e, Buffer, |e| make(Ptr::clone(e)));  // Buffer e = make();
//
// The last form constructs the object in any other way, from a reference to
// its storage (&Ptr<T>).
//
// object_unsafe! is the same in the unsafe model, whose object sources are
// LvalueRefUnsafe::bind(&a) and RvalueRefUnsafe::bind(&mut a), and whose
// storage is &mut T.

#![allow(private_bounds, clippy::missing_safety_doc)]

use std::cell::RefCell;
use std::rc::Rc;

use crate::rc::{AsPointer, Value};
use crate::{Destructible, DestructibleUnsafe, ZeroInitialization};

#[inline(always)]
pub fn storage<T: ZeroInitialization>() -> Value<T> {
    Rc::new(RefCell::new(T::zero_init()))
}

// The destructor call at the end of the scope of a local object.
pub struct DestroyGuard<'a, T: Destructible>(&'a Value<T>);

impl<'a, T: Destructible> DestroyGuard<'a, T> {
    #[inline(always)]
    pub fn new(object: &'a Value<T>) -> Self {
        Self(object)
    }
}

impl<T: Destructible> Drop for DestroyGuard<'_, T> {
    #[inline(always)]
    fn drop(&mut self) {
        T::destroy(crate::LvalueRef::bind(self.0.as_pointer()))
    }
}

pub struct DestroyGuardUnsafe<T: DestructibleUnsafe>(*mut T);

impl<T: DestructibleUnsafe> DestroyGuardUnsafe<T> {
    #[inline(always)]
    pub fn new(object: *mut T) -> Self {
        Self(object)
    }
}

impl<T: DestructibleUnsafe> Drop for DestroyGuardUnsafe<T> {
    #[inline(always)]
    fn drop(&mut self) {
        unsafe { T::destroy(crate::LvalueRefUnsafe::bind(self.0)) }
    }
}

#[macro_export]
macro_rules! object {
    ($name:ident, $ty:ident :: $ctor:ident ($($arg:expr),* $(,)?)) => {
        let $name: $crate::Value<$ty> = $crate::__object::storage::<$ty>();
        $ty::$ctor($crate::AsPointer::<$ty>::as_pointer(&$name), $($arg),*);
        $crate::object!(@guard $name);
    };
    ($name:ident, $ty:ident ($($arg:expr),* $(,)?)) => {
        $crate::object!($name, $ty::construct($($arg),*));
    };
    ($name:ident, $ty:ty, |$this:ident| $init:expr) => {
        let $name: $crate::Value<$ty> = $crate::__object::storage::<$ty>();
        {
            let $this: $crate::Ptr<$ty> = $crate::AsPointer::<$ty>::as_pointer(&$name);
            $init;
        }
        $crate::object!(@guard $name);
    };
    (@guard $name:ident) => {
        let _dtor = $crate::__object::DestroyGuard::new(&$name);
    };
}

#[macro_export]
macro_rules! object_unsafe {
    ($name:ident, $ty:ident :: $ctor:ident ($($arg:expr),* $(,)?)) => {
        let mut $name: $ty = <$ty as $crate::ZeroInitializationUnsafe>::zero_init();
        #[allow(unused_unsafe)]
        unsafe {
            <$ty>::$ctor(&raw mut $name, $($arg),*)
        };
        $crate::object_unsafe!(@guard $name);
    };
    ($name:ident, $ty:ident ($($arg:expr),* $(,)?)) => {
        $crate::object_unsafe!($name, $ty::construct($($arg),*));
    };
    ($name:ident, $ty:ty, |$this:ident| $init:expr) => {
        let mut $name: $ty = <$ty as $crate::ZeroInitializationUnsafe>::zero_init();
        {
            let $this: *mut $ty = &raw mut $name;
            $init;
        }
        $crate::object_unsafe!(@guard $name);
    };
    (@guard $name:ident) => {
        let _dtor = $crate::__object::DestroyGuardUnsafe::new(&raw mut $name);
    };
}
