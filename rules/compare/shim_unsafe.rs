// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{PartialOrdering, StrongOrdering, WeakOrdering};

crate::impl_trivial_copy_move!(unsafe: StrongOrdering, WeakOrdering, PartialOrdering,);

macro_rules! comparison_category_unsafe {
    ($($name:ident),*) => {$(
        impl crate::ZeroInitializationUnsafe for $name {
            #[inline]
            unsafe fn zero_init() -> Self {
                Self::default()
            }
        }
    )*};
}

comparison_category_unsafe!(StrongOrdering, WeakOrdering, PartialOrdering);
