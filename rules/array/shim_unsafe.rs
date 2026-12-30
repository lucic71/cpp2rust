// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    Const, IsThreeWayComparable, LvalueRefUnsafe, StrongOrdering, SynthThreeWayResultUnsafe,
    SynthThreeWayUnsafe, is_neq, synth_three_way_unsafe,
};

/// # Safety
/// `a` and `b` must refer to live arrays.
pub unsafe fn array_three_way_unsafe<T: IsThreeWayComparable, const N: usize>(
    a: LvalueRefUnsafe<Const<[T; N]>>,
    b: LvalueRefUnsafe<Const<[T; N]>>,
) -> SynthThreeWayResultUnsafe<T>
where
    T::Type: SynthThreeWayUnsafe<T>,
{
    let (a, b) = (a.as_const_ptr().cast::<T>(), b.as_const_ptr().cast::<T>());
    for i in 0..N {
        let order = unsafe {
            synth_three_way_unsafe::<T>(
                LvalueRefUnsafe::bind(a.add(i)),
                LvalueRefUnsafe::bind(b.add(i)),
            )
        };
        if is_neq(order) {
            return order;
        }
    }
    StrongOrdering::from(std::cmp::Ordering::Equal).into()
}
