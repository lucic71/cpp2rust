// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![allow(clippy::missing_safety_doc)]

use crate::reference::{LvalueRef, LvalueRefUnsafe};
use crate::reinterpret::ByteRepr;

// [func.require]: `F::invoke(f, (args,...))` is INVOKE(f, args...).
pub trait Invocable<Args>: ByteRepr + Sized {
    type InvocableResult;

    fn invoke(this: LvalueRef<Self>, args: Args) -> Self::InvocableResult;
}

pub trait InvocableUnsafe<Args>: Sized {
    type InvocableResult;

    /// # Safety
    /// `this` and `args` refer to live objects.
    unsafe fn invoke(this: LvalueRefUnsafe<Self>, args: Args) -> Self::InvocableResult;
}
