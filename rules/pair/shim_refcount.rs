// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![forbid(unsafe_code)]

use crate::{
    AssignableFrom, ByteRepr, Const, ConstReferenceBinding, Constructor, CppRecord, ForwardLvalue,
    LvalueRef, Ptr, ReferenceBinding, RvalueRef,
};

#[repr(C)]
#[derive(CppRecord)]
#[byte_size(std::mem::size_of::<Self>().max(1))]
pub struct CxxPair<T1, T2> {
    #[offset(std::mem::offset_of!(Self, first))]
    pub first: T1,
    #[offset(std::mem::offset_of!(Self, second))]
    pub second: T2,
}

// std::get<N>: a pointer to member N of the pair that `this` points to.
pub trait TupleElement<const N: usize>: Sized {
    type Type: ForwardLvalue;

    fn element(this: &Ptr<Self>) -> Ptr<Self::Type>;
}

impl<T1: ForwardLvalue, T2: ByteRepr> TupleElement<0> for CxxPair<T1, T2> {
    type Type = T1;

    fn element(this: &Ptr<Self>) -> Ptr<T1> {
        crate::field_ptr!(this, first)
    }
}

impl<T1: ByteRepr, T2: ForwardLvalue> TupleElement<1> for CxxPair<T1, T2> {
    type Type = T2;

    fn element(this: &Ptr<Self>) -> Ptr<T2> {
        crate::field_ptr!(this, second)
    }
}

impl<A, B> crate::Decay for CxxPair<A, B> {
    type Type = Self;
}

impl<A: crate::IsNothrowMoveConstructible, B: crate::IsNothrowMoveConstructible>
    crate::IsNothrowMoveConstructible for CxxPair<A, B>
{
    type Type = crate::Conjunction<A::Type, B::Type>;
}

impl<A: crate::IsCopyConstructible, B: crate::IsCopyConstructible> crate::IsCopyConstructible
    for CxxPair<A, B>
{
    type Type = crate::Conjunction<A::Type, B::Type>;
}

// [pairs.pair]: a pair is initialized from, and assigned, a pair memberwise,
// with the value category and the constness of the other pair.
macro_rules! pair_requirements {
    ($($reference:ident, $cv:ident, $bind:ident;)*) => {$(
        impl<A, B, U1, U2> Constructor<($reference<pair_requirements!(@cv $cv, CxxPair<U1, U2>)>,)>
            for CxxPair<A, B>
        where
            A: Constructor<($reference<pair_requirements!(@cv $cv, U1)>,)> + ByteRepr,
            B: Constructor<($reference<pair_requirements!(@cv $cv, U2)>,)> + ByteRepr,
            U1: ByteRepr,
            U2: ByteRepr,
        {
            fn construct(
                this: Ptr<Self>,
                (from,): ($reference<pair_requirements!(@cv $cv, CxxPair<U1, U2>)>,),
            ) {
                let from = from.as_pointer();
                A::construct(crate::field_ptr!(this, first), (crate::field_ptr!(from, first).$bind(),));
                B::construct(crate::field_ptr!(this, second), (crate::field_ptr!(from, second).$bind(),));
            }
        }

        impl<A, B, U1, U2> AssignableFrom<$reference<pair_requirements!(@cv $cv, CxxPair<U1, U2>)>>
            for CxxPair<A, B>
        where
            A: AssignableFrom<$reference<pair_requirements!(@cv $cv, U1)>>,
            B: AssignableFrom<$reference<pair_requirements!(@cv $cv, U2)>>,
            U1: ByteRepr,
            U2: ByteRepr,
        {
            fn assign_from(
                this: LvalueRef<Self>,
                rhs: $reference<pair_requirements!(@cv $cv, CxxPair<U1, U2>)>,
            ) -> LvalueRef<Self> {
                let lhs = this.as_pointer();
                let rhs = rhs.as_pointer();
                A::assign_from(crate::field_ptr!(lhs, first).bind_lvalue(), crate::field_ptr!(rhs, first).$bind());
                B::assign_from(crate::field_ptr!(lhs, second).bind_lvalue(), crate::field_ptr!(rhs, second).$bind());
                this
            }
        }
    )*};
    (@cv mutable, $ty:ty) => { $ty };
    (@cv constant, $ty:ty) => { Const<$ty> };
}
pub(crate) use pair_requirements;

pair_requirements!(
    LvalueRef, mutable, bind_lvalue;
    LvalueRef, constant, bind_lvalue_const;
    RvalueRef, mutable, bind_rvalue;
    RvalueRef, constant, bind_rvalue_const;
);
