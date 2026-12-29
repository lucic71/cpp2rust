// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![allow(clippy::missing_safety_doc)]

use crate::rc::Ptr;
use crate::reference::{RvalueRef, RvalueRefUnsafe};
use crate::reinterpret::ByteRepr;

// [class.conv.fct], [dcl.init.general]/16.6.3: `From::convert(to, from)`
// direct-initializes the scalar that `to` points to from the xvalue `from`,
// which calls a conversion function of a class, an explicit one too.
pub trait ConversionFunction<To>: ByteRepr + Sized {
    fn convert(to: Ptr<To>, from: RvalueRef<Self>);
}

pub trait ConversionFunctionUnsafe<To>: Sized {
    /// # Safety
    /// `to` is storage for an object, and `from` refers to a live object.
    unsafe fn convert(to: *mut To, from: RvalueRefUnsafe<Self>);
}
