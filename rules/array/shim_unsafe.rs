// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    ArgRepr, ByteRepr, Const, ConstructorUnsafe, CopyAssignableUnsafe, CopyConstructibleUnsafe,
    Cpp17EqualityComparableUnsafe, DefaultConstructibleUnsafe, DestructibleUnsafe, FnPtrArg,
    IsThreeWayComparable, LessThanComparableUnsafe, LvalueRefUnsafe, MoveAssignableUnsafe,
    MoveConstructibleUnsafe, NotEqualComparableUnsafe, RvalueRefUnsafe, StrongOrdering,
    SwappableUnsafe, SynthThreeWayResultUnsafe, SynthThreeWayUnsafe, TriviallyCopyAssignableUnsafe,
    TriviallyCopyConstructibleUnsafe, TriviallyDefaultConstructibleUnsafe,
    TriviallyDestructibleUnsafe, TriviallyMoveAssignableUnsafe, TriviallyMoveConstructibleUnsafe,
    ZeroInitializationUnsafe, is_neq, record_from_repr, synth_three_way_unsafe,
};

// [array]: an array of N elements, which are those of a built-in array.
#[repr(transparent)]
pub struct CxxArrayUnsafe<T, const N: usize> {
    pub elems: [T; N],
}

impl<T, const N: usize> CxxArrayUnsafe<T, N> {
    // [array.members]: a pointer to the first element of the array that
    // `this` points to.
    pub fn data(this: *const Self) -> *mut T {
        this.cast_mut().cast::<T>()
    }
}

impl<T: ByteRepr, const N: usize> ByteRepr for CxxArrayUnsafe<T, N> {}

impl<T: 'static, const N: usize> FnPtrArg for CxxArrayUnsafe<T, N> {
    #[inline]
    fn to_repr(self) -> ArgRepr {
        ArgRepr::Record(Box::new(self))
    }
    fn from_repr(r: ArgRepr) -> Self {
        record_from_repr(r)
    }
}

impl<T: crate::IsNothrowMoveConstructible, const N: usize> crate::IsNothrowMoveConstructible
    for CxxArrayUnsafe<T, N>
{
    type Type = T::Type;
}

impl<T: crate::IsCopyConstructible, const N: usize> crate::IsCopyConstructible
    for CxxArrayUnsafe<T, N>
{
    type Type = T::Type;
}

// [array.overview]: an array is an aggregate, so it is initialized, assigned,
// compared and destroyed as its elements are.
impl<T: ZeroInitializationUnsafe, const N: usize> ZeroInitializationUnsafe
    for CxxArrayUnsafe<T, N>
{
    #[inline]
    unsafe fn zero_init() -> Self {
        CxxArrayUnsafe {
            elems: unsafe { ZeroInitializationUnsafe::zero_init() },
        }
    }
}

impl<T: DefaultConstructibleUnsafe, const N: usize> ConstructorUnsafe<()> for CxxArrayUnsafe<T, N> {
    unsafe fn construct(this: *mut Self, _: ()) {
        unsafe { ConstructorUnsafe::construct(this.cast::<[T; N]>(), ()) }
    }
}

impl<T: TriviallyDefaultConstructibleUnsafe, const N: usize> TriviallyDefaultConstructibleUnsafe
    for CxxArrayUnsafe<T, N>
{
}

impl<T: MoveConstructibleUnsafe, const N: usize> ConstructorUnsafe<(RvalueRefUnsafe<Self>,)>
    for CxxArrayUnsafe<T, N>
{
    unsafe fn construct(this: *mut Self, (src,): (RvalueRefUnsafe<Self>,)) {
        unsafe {
            ConstructorUnsafe::construct(
                this.cast::<[T; N]>(),
                (RvalueRefUnsafe::<[T; N]>::bind(
                    src.as_ptr().cast::<[T; N]>(),
                ),),
            )
        }
    }
}

impl<T: TriviallyMoveConstructibleUnsafe, const N: usize> TriviallyMoveConstructibleUnsafe
    for CxxArrayUnsafe<T, N>
{
    unsafe fn trivial_move(src: *mut Self) -> Self {
        CxxArrayUnsafe {
            elems: unsafe { TriviallyMoveConstructibleUnsafe::trivial_move(src.cast::<[T; N]>()) },
        }
    }
}

impl<T: CopyConstructibleUnsafe, const N: usize> ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)>
    for CxxArrayUnsafe<T, N>
{
    unsafe fn construct(this: *mut Self, (src,): (LvalueRefUnsafe<Const<Self>>,)) {
        unsafe {
            ConstructorUnsafe::construct(
                this.cast::<[T; N]>(),
                (LvalueRefUnsafe::<Const<[T; N]>>::bind(
                    src.as_const_ptr().cast::<[T; N]>(),
                ),),
            )
        }
    }
}

impl<T: TriviallyCopyConstructibleUnsafe, const N: usize> TriviallyCopyConstructibleUnsafe
    for CxxArrayUnsafe<T, N>
{
    unsafe fn trivial_copy(src: *const Self) -> Self {
        CxxArrayUnsafe {
            elems: unsafe { TriviallyCopyConstructibleUnsafe::trivial_copy(src.cast::<[T; N]>()) },
        }
    }
}

impl<T: MoveAssignableUnsafe, const N: usize> MoveAssignableUnsafe for CxxArrayUnsafe<T, N> {
    unsafe fn move_assign(
        this: LvalueRefUnsafe<Self>,
        src: RvalueRefUnsafe<Self>,
    ) -> LvalueRefUnsafe<Self> {
        unsafe {
            MoveAssignableUnsafe::move_assign(
                LvalueRefUnsafe::<[T; N]>::bind(this.as_ptr().cast::<[T; N]>()),
                RvalueRefUnsafe::<[T; N]>::bind(src.as_ptr().cast::<[T; N]>()),
            )
        };
        this
    }
}

impl<T: TriviallyMoveAssignableUnsafe, const N: usize> TriviallyMoveAssignableUnsafe
    for CxxArrayUnsafe<T, N>
{
}

impl<T: CopyAssignableUnsafe, const N: usize> CopyAssignableUnsafe for CxxArrayUnsafe<T, N> {
    unsafe fn copy_assign(
        this: LvalueRefUnsafe<Self>,
        src: LvalueRefUnsafe<Const<Self>>,
    ) -> LvalueRefUnsafe<Self> {
        unsafe {
            CopyAssignableUnsafe::copy_assign(
                LvalueRefUnsafe::<[T; N]>::bind(this.as_ptr().cast::<[T; N]>()),
                LvalueRefUnsafe::<Const<[T; N]>>::bind(src.as_const_ptr().cast::<[T; N]>()),
            )
        };
        this
    }
}

impl<T: TriviallyCopyAssignableUnsafe, const N: usize> TriviallyCopyAssignableUnsafe
    for CxxArrayUnsafe<T, N>
{
}

impl<T: SwappableUnsafe, const N: usize> SwappableUnsafe for CxxArrayUnsafe<T, N> {
    unsafe fn swap(this: LvalueRefUnsafe<Self>, other: LvalueRefUnsafe<Self>) {
        unsafe {
            SwappableUnsafe::swap(
                LvalueRefUnsafe::<[T; N]>::bind(this.as_ptr().cast::<[T; N]>()),
                LvalueRefUnsafe::<[T; N]>::bind(other.as_ptr().cast::<[T; N]>()),
            )
        }
    }
}

impl<T: DestructibleUnsafe, const N: usize> DestructibleUnsafe for CxxArrayUnsafe<T, N> {
    unsafe fn destroy(this: LvalueRefUnsafe<Self>) {
        unsafe {
            DestructibleUnsafe::destroy(LvalueRefUnsafe::<[T; N]>::bind(
                this.as_ptr().cast::<[T; N]>(),
            ))
        }
    }
}

impl<T: TriviallyDestructibleUnsafe, const N: usize> TriviallyDestructibleUnsafe
    for CxxArrayUnsafe<T, N>
{
}

impl<T: LessThanComparableUnsafe, const N: usize> LessThanComparableUnsafe
    for CxxArrayUnsafe<T, N>
{
    type Result = bool;

    unsafe fn less(
        __return: *mut bool,
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { __return.write(Self::is_less(a, b)) }
    }

    unsafe fn is_less(a: LvalueRefUnsafe<Const<Self>>, b: LvalueRefUnsafe<Const<Self>>) -> bool {
        unsafe {
            LessThanComparableUnsafe::is_less(
                LvalueRefUnsafe::<Const<[T; N]>>::bind(a.as_const_ptr().cast::<[T; N]>()),
                LvalueRefUnsafe::<Const<[T; N]>>::bind(b.as_const_ptr().cast::<[T; N]>()),
            )
        }
    }
}

impl<T: Cpp17EqualityComparableUnsafe, const N: usize> Cpp17EqualityComparableUnsafe
    for CxxArrayUnsafe<T, N>
{
    type EqualResult = bool;

    unsafe fn equal(
        __return: *mut bool,
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { __return.write(Self::is_equal(a, b)) }
    }

    unsafe fn is_equal(a: LvalueRefUnsafe<Const<Self>>, b: LvalueRefUnsafe<Const<Self>>) -> bool {
        unsafe {
            Cpp17EqualityComparableUnsafe::is_equal(
                LvalueRefUnsafe::<Const<[T; N]>>::bind(a.as_const_ptr().cast::<[T; N]>()),
                LvalueRefUnsafe::<Const<[T; N]>>::bind(b.as_const_ptr().cast::<[T; N]>()),
            )
        }
    }
}

impl<T: Cpp17EqualityComparableUnsafe, const N: usize> NotEqualComparableUnsafe
    for CxxArrayUnsafe<T, N>
{
    type NotEqualResult = bool;

    unsafe fn not_equal(
        __return: *mut bool,
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { __return.write(Self::is_not_equal(a, b)) }
    }

    unsafe fn is_not_equal(
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) -> bool {
        unsafe { !Self::is_equal(a, b) }
    }
}

/// # Safety
/// `a` and `b` must refer to live arrays.
pub unsafe fn array_three_way_unsafe<T: IsThreeWayComparable, const N: usize>(
    a: LvalueRefUnsafe<Const<CxxArrayUnsafe<T, N>>>,
    b: LvalueRefUnsafe<Const<CxxArrayUnsafe<T, N>>>,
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
