// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![allow(clippy::missing_safety_doc)]

use crate::rc::Ptr;
use crate::reference::{Const, LvalueRef, LvalueRefUnsafe, RvalueRef, RvalueRefUnsafe};
use crate::reinterpret::ByteRepr;
use crate::*;

// The C++ destructor of a type, in the refcount model.
pub trait Destructible: ByteRepr + Sized {
    fn destroy(this: crate::LvalueRef<Self>);
}

// The C++ destructor of a type, in the unsafe model.
pub trait DestructibleUnsafe: Sized {
    /// # Safety
    /// `self` must be a live value.
    unsafe fn destroy(this: crate::LvalueRefUnsafe<Self>);
}

// [concept.constructible]: destructible<T> && is_constructible_v<T, Args...>.
pub trait ConstructibleFrom<Args, O>: Destructible {
    fn construct_from(p: Ptr<Self>, args: Args);
}

pub trait ConstructibleFromUnsafe<Args, O>: DestructibleUnsafe {
    /// # Safety
    /// `p` is storage for an object, and `args` refer to live objects.
    unsafe fn construct_from(p: *mut Self, args: Args);
}

// The arguments may be the object that they construct.
impl<T: Destructible + ByteRepr> ConstructibleFrom<T, ()> for T {
    fn construct_from(p: Ptr<T>, object: T) {
        p.write(object)
    }
}

impl<T: DestructibleUnsafe> ConstructibleFromUnsafe<T, ()> for T {
    unsafe fn construct_from(p: *mut T, object: T) {
        unsafe { p.write(object) }
    }
}

// [dcl.init.ref]: a reference to const binds to an object that is not const.
impl<T: ByteRepr> ConstructibleFrom<LvalueRef<T>, ()> for LvalueRef<Const<T>>
where
    LvalueRef<Const<T>>: Destructible + ByteRepr,
{
    fn construct_from(p: Ptr<Self>, reference: LvalueRef<T>) {
        p.write(reference.into())
    }
}

impl<T> ConstructibleFromUnsafe<LvalueRefUnsafe<T>, ()> for LvalueRefUnsafe<Const<T>> {
    unsafe fn construct_from(p: *mut Self, reference: LvalueRefUnsafe<T>) {
        unsafe { p.write(LvalueRefUnsafe::bind(reference.as_ptr())) }
    }
}

// [concept.assignable]: `{ lhs = std::forward<Rhs>(rhs) } -> same_as<T &>`.
// `T::assign_from(this, rhs)` assigns `rhs` to the object that `this` refers
// to, and returns `this`.
pub trait AssignableFrom<Rhs>: ByteRepr + Sized {
    fn assign_from(this: LvalueRef<Self>, rhs: Rhs) -> LvalueRef<Self>;
}

pub trait AssignableFromUnsafe<Rhs>: Sized {
    /// # Safety
    /// `this` and `rhs` refer to live objects.
    unsafe fn assign_from(this: LvalueRefUnsafe<Self>, rhs: Rhs) -> LvalueRefUnsafe<Self>;
}

// [concept.booleantestable]
pub trait BooleanTestable: ConvertibleTo<bool> {}

impl<T: ConvertibleTo<bool>> BooleanTestable for T {}

pub trait BooleanTestableUnsafe: ConvertibleToUnsafe<bool> {}

impl<T: ConvertibleToUnsafe<bool>> BooleanTestableUnsafe for T {}

pub trait MoveConstructible: Constructor<(RvalueRef<Self>,)> + ByteRepr + Sized {}

impl<T: Constructor<(RvalueRef<T>,)> + ByteRepr> MoveConstructible for T {}

pub trait CopyConstructible: MoveConstructible + Constructor<(LvalueRef<Const<Self>>,)> {
    // TODO: remove me.
    // A copy of the value that src points to, made by the copy constructor,
    // which a type with Clone clones.
    fn copied(src: Ptr<Self>) -> Self
    where
        Self: ZeroInitialization,
    {
        crate::copy_constructed_in_storage(src)
    }

    // TODO: remove me.
    // A copy of the elements of the vector that src points to, made by the
    // copy constructor, which a type with Clone clones.
    fn copied_elems(src: &Ptr<Vec<Self>>) -> Vec<Self>
    where
        Self: ZeroInitialization + ByteRepr,
    {
        let len = src.with(|elems| elems.len());
        let elems = src.decay();
        (0..len).map(|i| Self::copied(elems.offset(i))).collect()
    }
}

impl<T: MoveConstructible + Constructor<(LvalueRef<Const<T>>,)>> CopyConstructible for T {}

pub trait DefaultInitializable: DefaultConstructible + Destructible {}

impl<T: DefaultConstructible + Destructible> DefaultInitializable for T {}

pub trait Movable: MoveConstructible + MoveAssignable + Swappable + Destructible {}

impl<T: MoveConstructible + MoveAssignable + Swappable + Destructible> Movable for T {}

pub trait Copyable: CopyConstructible + CopyAssignable + Movable {}

impl<T: CopyConstructible + CopyAssignable + Movable> Copyable for T {}

pub trait MoveConstructibleUnsafe: ConstructorUnsafe<(RvalueRefUnsafe<Self>,)> + Sized {}

impl<T: ConstructorUnsafe<(RvalueRefUnsafe<T>,)>> MoveConstructibleUnsafe for T {}

pub trait CopyConstructibleUnsafe:
    MoveConstructibleUnsafe + ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)>
{
}

impl<T: MoveConstructibleUnsafe + ConstructorUnsafe<(LvalueRefUnsafe<Const<T>>,)>>
    CopyConstructibleUnsafe for T
{
}

pub trait DefaultInitializableUnsafe: DefaultConstructibleUnsafe + DestructibleUnsafe {}

impl<T: DefaultConstructibleUnsafe + DestructibleUnsafe> DefaultInitializableUnsafe for T {}

pub trait MovableUnsafe:
    MoveConstructibleUnsafe + MoveAssignableUnsafe + SwappableUnsafe + DestructibleUnsafe
{
}

impl<T: MoveConstructibleUnsafe + MoveAssignableUnsafe + SwappableUnsafe + DestructibleUnsafe>
    MovableUnsafe for T
{
}

pub trait CopyableUnsafe: CopyConstructibleUnsafe + CopyAssignableUnsafe + MovableUnsafe {}

impl<T: CopyConstructibleUnsafe + CopyAssignableUnsafe + MovableUnsafe> CopyableUnsafe for T {}

pub trait WeaklyEqualityComparableWith<U: ByteRepr = Self>:
    Cpp17EqualityComparable<U> + NotEqualComparable<U>
{
}

impl<T, U> WeaklyEqualityComparableWith<U> for T
where
    T: Cpp17EqualityComparable<U> + NotEqualComparable<U>,
    U: Cpp17EqualityComparable<T> + NotEqualComparable<T>,
{
}

pub trait WeaklyEqualityComparableWithUnsafe<U: ByteRepr = Self>:
    Cpp17EqualityComparableUnsafe<U> + NotEqualComparableUnsafe<U>
{
}

impl<T, U: ByteRepr> WeaklyEqualityComparableWithUnsafe<U> for T
where
    T: Cpp17EqualityComparableUnsafe<U> + NotEqualComparableUnsafe<U>,
    U: Cpp17EqualityComparableUnsafe<T> + NotEqualComparableUnsafe<T>,
{
}

pub trait EqualityComparable: WeaklyEqualityComparableWith<Self> {}

impl<T: WeaklyEqualityComparableWith<T>> EqualityComparable for T {}

pub trait EqualityComparableUnsafe: WeaklyEqualityComparableWithUnsafe<Self> {}

impl<T: WeaklyEqualityComparableWithUnsafe<T>> EqualityComparableUnsafe for T {}

pub trait EqualityComparableWith<U: EqualityComparable + WeaklyEqualityComparableWith<Self>>:
    EqualityComparable + WeaklyEqualityComparableWith<U>
{
}

impl<T, U> EqualityComparableWith<U> for T
where
    T: EqualityComparable + WeaklyEqualityComparableWith<U>,
    U: EqualityComparable + WeaklyEqualityComparableWith<T>,
{
}

pub trait EqualityComparableWithUnsafe<
    U: EqualityComparableUnsafe + WeaklyEqualityComparableWithUnsafe<Self>,
>: EqualityComparableUnsafe + WeaklyEqualityComparableWithUnsafe<U>
{
}

impl<T, U> EqualityComparableWithUnsafe<U> for T
where
    T: EqualityComparableUnsafe + WeaklyEqualityComparableWithUnsafe<U>,
    U: EqualityComparableUnsafe + WeaklyEqualityComparableWithUnsafe<T>,
{
}

pub trait TotallyOrdered: EqualityComparable + PartiallyOrderedWith<Self> {}

impl<T: EqualityComparable + PartiallyOrderedWith<T>> TotallyOrdered for T {}

pub trait TotallyOrderedUnsafe:
    EqualityComparableUnsafe + PartiallyOrderedWithUnsafe<Self>
{
}

impl<T: EqualityComparableUnsafe + PartiallyOrderedWithUnsafe<T>> TotallyOrderedUnsafe for T {}

pub trait TotallyOrderedWith<
    U: TotallyOrdered + WeaklyEqualityComparableWith<Self> + PartiallyOrderedWith<Self>,
>: TotallyOrdered + EqualityComparableWith<U> + PartiallyOrderedWith<U>
{
}

impl<T, U> TotallyOrderedWith<U> for T
where
    T: TotallyOrdered + EqualityComparableWith<U> + PartiallyOrderedWith<U>,
    U: TotallyOrdered + WeaklyEqualityComparableWith<T> + PartiallyOrderedWith<T>,
{
}

pub trait TotallyOrderedWithUnsafe<
    U: TotallyOrderedUnsafe
        + WeaklyEqualityComparableWithUnsafe<Self>
        + PartiallyOrderedWithUnsafe<Self>,
>: TotallyOrderedUnsafe + EqualityComparableWithUnsafe<U> + PartiallyOrderedWithUnsafe<U>
{
}

impl<T, U> TotallyOrderedWithUnsafe<U> for T
where
    T: TotallyOrderedUnsafe + EqualityComparableWithUnsafe<U> + PartiallyOrderedWithUnsafe<U>,
    U: TotallyOrderedUnsafe + WeaklyEqualityComparableWithUnsafe<T> + PartiallyOrderedWithUnsafe<T>,
{
}
