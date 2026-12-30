// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    AssignableFromUnsafe, Const, ConstReferenceBinding, ConstructorUnsafe, LvalueRefUnsafe,
    ReferenceBinding, RvalueRefUnsafe, pair_requirements,
};

macro_rules! pair_requirements_unsafe {
    ($($reference:ident, $cv:ident, $raw:ident, $bind:ident;)*) => {$(
        impl<A, B, U1, U2> ConstructorUnsafe<($reference<pair_requirements!(@cv $cv, (U1, U2))>,)>
            for (A, B)
        where
            A: ConstructorUnsafe<($reference<pair_requirements!(@cv $cv, U1)>,)>,
            B: ConstructorUnsafe<($reference<pair_requirements!(@cv $cv, U2)>,)>,
        {
            unsafe fn construct(
                this: *mut Self,
                (from,): ($reference<pair_requirements!(@cv $cv, (U1, U2))>,),
            ) {
                let from = from.as_ptr().cast::<(U1, U2)>();
                unsafe {
                    A::construct(&raw mut (*this).0, ((&raw $raw (*from).0).$bind(),));
                    B::construct(&raw mut (*this).1, ((&raw $raw (*from).1).$bind(),));
                }
            }
        }

        impl<A, B, U1, U2> AssignableFromUnsafe<$reference<pair_requirements!(@cv $cv, (U1, U2))>>
            for (A, B)
        where
            A: AssignableFromUnsafe<$reference<pair_requirements!(@cv $cv, U1)>>,
            B: AssignableFromUnsafe<$reference<pair_requirements!(@cv $cv, U2)>>,
        {
            unsafe fn assign_from(
                this: LvalueRefUnsafe<Self>,
                rhs: $reference<pair_requirements!(@cv $cv, (U1, U2))>,
            ) -> LvalueRefUnsafe<Self> {
                let lhs = this.as_ptr();
                let rhs = rhs.as_ptr().cast::<(U1, U2)>();
                unsafe {
                    A::assign_from((&raw mut (*lhs).0).bind_lvalue(), (&raw $raw (*rhs).0).$bind());
                    B::assign_from((&raw mut (*lhs).1).bind_lvalue(), (&raw $raw (*rhs).1).$bind());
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
