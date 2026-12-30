// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{Cpp17EmplaceConstructibleUnsafe, LvalueRefUnsafe, ZeroInitializationUnsafe};

/// # Safety
/// `args` refer to live objects.
pub unsafe fn deque_emplace_back_unsafe<T, A, O, Args>(this: &mut Vec<T>, args: Args) -> &mut T
where
    T: Cpp17EmplaceConstructibleUnsafe<A, Args, O> + ZeroInitializationUnsafe,
    A: ZeroInitializationUnsafe,
{
    unsafe {
        let mut alloc = A::zero_init();
        let mut value = T::zero_init();
        <T as Cpp17EmplaceConstructibleUnsafe<A, Args, O>>::emplace_construct(
            LvalueRefUnsafe::bind(&raw mut alloc),
            &raw mut value,
            args,
        );
        this.push_mut(value)
    }
}
