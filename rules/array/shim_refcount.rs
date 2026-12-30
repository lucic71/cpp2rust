// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![forbid(unsafe_code)]

use crate::{
    ByteRepr, Const, ConstReferenceBinding, Constructor, CopyAssignable, CopyConstructible,
    Cpp17EqualityComparable, CppRecord, DefaultConstructible, Destructible, IsThreeWayComparable,
    LessThanComparable, LvalueRef, MoveAssignable, MoveConstructible, NotEqualComparable, Ptr,
    ReferenceBinding, RvalueRef, StrongOrdering, Swappable, SynthThreeWay, SynthThreeWayResult,
    TriviallyCopyAssignable, TriviallyCopyConstructible, TriviallyDefaultConstructible,
    TriviallyDestructible, TriviallyMoveAssignable, TriviallyMoveConstructible, ZeroInitialization,
    is_neq, synth_three_way,
};

// [array]: an array of N elements. The elements are those of a built-in
// array, whose length is not part of its type.
#[derive(CppRecord)]
#[byte_size((N * <T as ByteRepr>::byte_size()).max(1))]
pub struct CxxArray<T, const N: usize> {
    #[offset(0)]
    #[byte_size(N * <T as ByteRepr>::byte_size())]
    #[array_len(N)]
    pub elems: Box<[T]>,
}

impl<T: ByteRepr, const N: usize> CxxArray<T, N> {
    // [array.members]: a pointer to the first element of the array that
    // `this` points to.
    pub fn data(this: &Ptr<Self>) -> Ptr<T> {
        crate::array_field_ptr!(this, elems)
    }
}

impl<T: crate::IsNothrowMoveConstructible, const N: usize> crate::IsNothrowMoveConstructible
    for CxxArray<T, N>
{
    type Type = T::Type;
}

impl<T: crate::IsCopyConstructible, const N: usize> crate::IsCopyConstructible for CxxArray<T, N> {
    type Type = T::Type;
}

// [array.overview]: an array is an aggregate, so it is initialized, assigned,
// compared and destroyed as its elements are.
impl<T: DefaultConstructible + ByteRepr, const N: usize> Constructor<()> for CxxArray<T, N> {
    fn construct(this: Ptr<Self>, _: ()) {
        Constructor::construct(crate::field_ptr!(this, elems), ());
    }
}

impl<T: TriviallyDefaultConstructible + ByteRepr, const N: usize> TriviallyDefaultConstructible
    for CxxArray<T, N>
{
}

impl<T: MoveConstructible + ZeroInitialization + ByteRepr, const N: usize>
    Constructor<(RvalueRef<Self>,)> for CxxArray<T, N>
{
    fn construct(this: Ptr<Self>, (src,): (RvalueRef<Self>,)) {
        let src = src.as_pointer();
        Constructor::construct(
            crate::field_ptr!(this, elems),
            (crate::field_ptr!(src, elems).bind_rvalue(),),
        );
    }
}

impl<T: TriviallyMoveConstructible + ZeroInitialization + ByteRepr, const N: usize>
    TriviallyMoveConstructible for CxxArray<T, N>
{
    fn trivial_move(src: &mut Self) -> Self {
        CxxArray {
            elems: TriviallyMoveConstructible::trivial_move(&mut src.elems),
        }
    }
}

impl<T: CopyConstructible + ZeroInitialization + ByteRepr, const N: usize>
    Constructor<(LvalueRef<Const<Self>>,)> for CxxArray<T, N>
{
    fn construct(this: Ptr<Self>, (src,): (LvalueRef<Const<Self>>,)) {
        let src = src.as_pointer();
        Constructor::construct(
            crate::field_ptr!(this, elems),
            (crate::field_ptr!(src, elems).bind_lvalue_const(),),
        );
    }
}

impl<T: TriviallyCopyConstructible + ZeroInitialization + ByteRepr, const N: usize>
    TriviallyCopyConstructible for CxxArray<T, N>
{
    fn trivial_copy(src: &Self) -> Self {
        CxxArray {
            elems: TriviallyCopyConstructible::trivial_copy(&src.elems),
        }
    }
}

impl<T: MoveAssignable + ByteRepr, const N: usize> MoveAssignable for CxxArray<T, N> {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        let (dst, src) = (this.as_pointer(), src.as_pointer());
        MoveAssignable::move_assign(
            crate::field_ptr!(dst, elems).bind_lvalue(),
            crate::field_ptr!(src, elems).bind_rvalue(),
        );
        this
    }
}

impl<T: TriviallyMoveAssignable + ByteRepr, const N: usize> TriviallyMoveAssignable
    for CxxArray<T, N>
{
}

impl<T: CopyAssignable + ByteRepr, const N: usize> CopyAssignable for CxxArray<T, N> {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        let (dst, src) = (this.as_pointer(), src.as_pointer());
        CopyAssignable::copy_assign(
            crate::field_ptr!(dst, elems).bind_lvalue(),
            crate::field_ptr!(src, elems).bind_lvalue_const(),
        );
        this
    }
}

impl<T: TriviallyCopyAssignable + ByteRepr, const N: usize> TriviallyCopyAssignable
    for CxxArray<T, N>
{
}

impl<T: Swappable + ByteRepr, const N: usize> Swappable for CxxArray<T, N> {
    fn swap(this: LvalueRef<Self>, other: LvalueRef<Self>) {
        let (this, other) = (this.as_pointer(), other.as_pointer());
        Swappable::swap(
            crate::field_ptr!(this, elems).bind_lvalue(),
            crate::field_ptr!(other, elems).bind_lvalue(),
        );
    }
}

impl<T: Destructible + ByteRepr, const N: usize> Destructible for CxxArray<T, N> {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        Destructible::destroy(crate::field_ptr!(this, elems).bind_lvalue());
    }
}

impl<T: TriviallyDestructible + ByteRepr, const N: usize> TriviallyDestructible for CxxArray<T, N> {}

impl<T: LessThanComparable + ByteRepr, const N: usize> LessThanComparable for CxxArray<T, N> {
    type Result = bool;

    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(Self::is_less(a, b));
    }

    fn is_less(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) -> bool {
        let (a, b) = (a.as_pointer(), b.as_pointer());
        LessThanComparable::is_less(
            crate::field_ptr!(a, elems).bind_lvalue_const(),
            crate::field_ptr!(b, elems).bind_lvalue_const(),
        )
    }
}

impl<T: Cpp17EqualityComparable + ByteRepr, const N: usize> Cpp17EqualityComparable
    for CxxArray<T, N>
{
    type EqualResult = bool;

    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(Self::is_equal(a, b));
    }

    fn is_equal(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) -> bool {
        let (a, b) = (a.as_pointer(), b.as_pointer());
        Cpp17EqualityComparable::is_equal(
            crate::field_ptr!(a, elems).bind_lvalue_const(),
            crate::field_ptr!(b, elems).bind_lvalue_const(),
        )
    }
}

impl<T: Cpp17EqualityComparable + ByteRepr, const N: usize> NotEqualComparable for CxxArray<T, N> {
    type NotEqualResult = bool;

    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(Self::is_not_equal(a, b));
    }

    fn is_not_equal(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) -> bool {
        !Self::is_equal(a, b)
    }
}

// [container.opt.reqmts]/4: a <=> b compares the elements of two arrays of the
// same size with synth-three-way.
pub fn array_three_way<T: IsThreeWayComparable + ByteRepr, const N: usize>(
    a: LvalueRef<Const<CxxArray<T, N>>>,
    b: LvalueRef<Const<CxxArray<T, N>>>,
) -> SynthThreeWayResult<T>
where
    T::Type: SynthThreeWay<T>,
{
    let a = CxxArray::data(&a.as_pointer().const_cast());
    let b = CxxArray::data(&b.as_pointer().const_cast());
    for i in 0..N {
        let order =
            synth_three_way::<T>(LvalueRef::bind(a.offset(i)), LvalueRef::bind(b.offset(i)));
        if is_neq(order) {
            return order;
        }
    }
    StrongOrdering::from(std::cmp::Ordering::Equal).into()
}
