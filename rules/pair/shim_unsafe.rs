// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    ArgRepr, AssignableFromUnsafe, ByteRepr, Const, ConstReferenceBinding, ConstructorUnsafe,
    FnPtrArg, ForwardLvalueUnsafe, LvalueRefUnsafe, ReferenceBinding, RvalueRefUnsafe,
    pair_requirements, record_from_repr,
};

#[repr(C)]
pub struct CxxPairUnsafe<T1, T2> {
    pub first: T1,
    pub second: T2,
}

// std::get<N>: a pointer to member N of the pair that `this` points to.
pub trait TupleElementUnsafe<const N: usize>: Sized {
    type Type: ForwardLvalueUnsafe;

    /// # Safety
    /// `this` points to a pair.
    unsafe fn element(this: *mut Self) -> *mut Self::Type;
}

impl<T1: ForwardLvalueUnsafe, T2> TupleElementUnsafe<0> for CxxPairUnsafe<T1, T2> {
    type Type = T1;

    unsafe fn element(this: *mut Self) -> *mut T1 {
        unsafe { &raw mut (*this).first }
    }
}

impl<T1, T2: ForwardLvalueUnsafe> TupleElementUnsafe<1> for CxxPairUnsafe<T1, T2> {
    type Type = T2;

    unsafe fn element(this: *mut Self) -> *mut T2 {
        unsafe { &raw mut (*this).second }
    }
}

impl<A: ByteRepr, B: ByteRepr> ByteRepr for CxxPairUnsafe<A, B> {}

impl<A, B> crate::Decay for CxxPairUnsafe<A, B> {
    type Type = Self;
}

impl<A: crate::IsNothrowMoveConstructible, B: crate::IsNothrowMoveConstructible>
    crate::IsNothrowMoveConstructible for CxxPairUnsafe<A, B>
{
    type Type = crate::Conjunction<A::Type, B::Type>;
}

impl<A: crate::IsCopyConstructible, B: crate::IsCopyConstructible> crate::IsCopyConstructible
    for CxxPairUnsafe<A, B>
{
    type Type = crate::Conjunction<A::Type, B::Type>;
}

impl<A: 'static, B: 'static> FnPtrArg for CxxPairUnsafe<A, B> {
    #[inline]
    fn to_repr(self) -> ArgRepr {
        ArgRepr::Record(Box::new(self))
    }
    fn from_repr(r: ArgRepr) -> Self {
        record_from_repr(r)
    }
}

macro_rules! pair_requirements_unsafe {
    ($($reference:ident, $cv:ident, $raw:ident, $bind:ident;)*) => {$(
        impl<A, B, U1, U2> ConstructorUnsafe<($reference<pair_requirements!(@cv $cv, CxxPairUnsafe<U1, U2>)>,)>
            for CxxPairUnsafe<A, B>
        where
            A: ConstructorUnsafe<($reference<pair_requirements!(@cv $cv, U1)>,)>,
            B: ConstructorUnsafe<($reference<pair_requirements!(@cv $cv, U2)>,)>,
        {
            unsafe fn construct(
                this: *mut Self,
                (from,): ($reference<pair_requirements!(@cv $cv, CxxPairUnsafe<U1, U2>)>,),
            ) {
                let from = from.as_ptr().cast::<CxxPairUnsafe<U1, U2>>();
                unsafe {
                    A::construct(&raw mut (*this).first, ((&raw $raw (*from).first).$bind(),));
                    B::construct(&raw mut (*this).second, ((&raw $raw (*from).second).$bind(),));
                }
            }
        }

        impl<A, B, U1, U2> AssignableFromUnsafe<$reference<pair_requirements!(@cv $cv, CxxPairUnsafe<U1, U2>)>>
            for CxxPairUnsafe<A, B>
        where
            A: AssignableFromUnsafe<$reference<pair_requirements!(@cv $cv, U1)>>,
            B: AssignableFromUnsafe<$reference<pair_requirements!(@cv $cv, U2)>>,
        {
            unsafe fn assign_from(
                this: LvalueRefUnsafe<Self>,
                rhs: $reference<pair_requirements!(@cv $cv, CxxPairUnsafe<U1, U2>)>,
            ) -> LvalueRefUnsafe<Self> {
                let lhs = this.as_ptr();
                let rhs = rhs.as_ptr().cast::<CxxPairUnsafe<U1, U2>>();
                unsafe {
                    A::assign_from((&raw mut (*lhs).first).bind_lvalue(), (&raw $raw (*rhs).first).$bind());
                    B::assign_from((&raw mut (*lhs).second).bind_lvalue(), (&raw $raw (*rhs).second).$bind());
                }
                this
            }
        }
    )*};
}

pair_requirements_unsafe!(
    LvalueRefUnsafe, mutable, mut, bind_lvalue;
    LvalueRefUnsafe, constant, const, bind_lvalue_const;
    RvalueRefUnsafe, mutable, mut, bind_rvalue;
    RvalueRefUnsafe, constant, const, bind_rvalue_const;
);
