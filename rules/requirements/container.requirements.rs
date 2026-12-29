// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![allow(clippy::missing_safety_doc)]

use crate::rc::Ptr;
use crate::reference::{Const, LvalueRef, LvalueRefUnsafe, RvalueRef, RvalueRefUnsafe};
use crate::reinterpret::ByteRepr;
use crate::*;

// [container.alloc.reqmts]/2.5
pub trait Cpp17EmplaceConstructible<A: ByteRepr, Args, O>: ByteRepr + Sized {
    fn emplace_construct(a: LvalueRef<A>, p: Ptr<Self>, args: Args);
}

// The arguments may be the object that they construct.
impl<T: ByteRepr, A: ByteRepr> Cpp17EmplaceConstructible<A, T, ()> for T {
    fn emplace_construct(_a: LvalueRef<A>, p: Ptr<T>, object: T) {
        p.write(object)
    }
}

// [container.alloc.reqmts]/2.1
pub trait Cpp17DefaultInsertable<A: ByteRepr>: ByteRepr + Sized {
    fn default_insert(a: LvalueRef<A>, p: Ptr<Self>);
}

impl<T: ByteRepr, A> Cpp17DefaultInsertable<A> for T
where
    A: AllocatorTraits + Cpp17AllocatorConstruct<T, ()>,
{
    fn default_insert(a: LvalueRef<A>, p: Ptr<T>) {
        <A as AllocatorTraits>::construct(a, p, ())
    }
}

// [container.alloc.reqmts]/2.3
pub trait Cpp17MoveInsertable<A: ByteRepr>:
    IsNothrowMoveConstructible + IsCopyConstructible + ByteRepr + Sized
{
    fn move_insert(a: LvalueRef<A>, p: Ptr<Self>, rv: RvalueRef<Self>);

    fn move_if_noexcept_insert(a: LvalueRef<A>, p: Ptr<Self>, rv: MoveIfNoexceptType<Self>);
}

impl<T, A> Cpp17MoveInsertable<A> for T
where
    T: IsNothrowMoveConstructible + IsCopyConstructible + ByteRepr,
    A: AllocatorTraits
        + Cpp17AllocatorConstruct<T, (RvalueRef<T>,)>
        + Cpp17AllocatorConstruct<T, (MoveIfNoexceptType<T>,)>,
{
    fn move_insert(a: LvalueRef<A>, p: Ptr<T>, rv: RvalueRef<T>) {
        <A as AllocatorTraits>::construct(a, p, (rv,))
    }

    fn move_if_noexcept_insert(a: LvalueRef<A>, p: Ptr<T>, rv: MoveIfNoexceptType<T>) {
        <A as AllocatorTraits>::construct(a, p, (rv,))
    }
}

// [container.alloc.reqmts]/2.4
pub trait Cpp17CopyInsertable<A: ByteRepr>: Cpp17MoveInsertable<A> {
    fn copy_insert(a: LvalueRef<A>, p: Ptr<Self>, v: LvalueRef<Const<Self>>);
}

impl<T, A> Cpp17CopyInsertable<A> for T
where
    T: Cpp17MoveInsertable<A>,
    A: AllocatorTraits + Cpp17AllocatorConstruct<T, (LvalueRef<Const<T>>,)>,
{
    fn copy_insert(a: LvalueRef<A>, p: Ptr<T>, v: LvalueRef<Const<T>>) {
        <A as AllocatorTraits>::construct(a, p, (v,))
    }
}

// The insertion of an object into a container, [container.alloc.reqmts]/2.3 and
// /2.4, from the reference that C++ copies or moves it from, or from the object
// itself if C++ code can't tell the difference.
pub trait Cpp17InsertableFrom<A: ByteRepr, S>: ByteRepr + Sized {
    fn insert_from(a: LvalueRef<A>, p: Ptr<Self>, src: S);
}

impl<T: ByteRepr, A: ByteRepr> Cpp17InsertableFrom<A, T> for T {
    fn insert_from(_a: LvalueRef<A>, p: Ptr<T>, src: T) {
        p.write(src)
    }
}

impl<T: Cpp17CopyInsertable<A>, A: ByteRepr> Cpp17InsertableFrom<A, LvalueRef<Const<T>>> for T {
    fn insert_from(a: LvalueRef<A>, p: Ptr<T>, src: LvalueRef<Const<T>>) {
        T::copy_insert(a, p, src)
    }
}

impl<T: Cpp17MoveInsertable<A>, A: ByteRepr> Cpp17InsertableFrom<A, RvalueRef<T>> for T {
    fn insert_from(a: LvalueRef<A>, p: Ptr<T>, src: RvalueRef<T>) {
        T::move_insert(a, p, src)
    }
}

// [container.alloc.reqmts]/2.6
pub trait Cpp17Erasable<A: ByteRepr>: ByteRepr + Sized {
    fn erase(a: LvalueRef<A>, p: Ptr<Self>);
}

impl<T: ByteRepr, A> Cpp17Erasable<A> for T
where
    T: Destructible,
    A: AllocatorTraits + Cpp17AllocatorDestroy<T>,
{
    fn erase(a: LvalueRef<A>, p: Ptr<T>) {
        <A as AllocatorTraits>::destroy(a, p)
    }
}

// [container.alloc.reqmts]/2.5
pub trait Cpp17EmplaceConstructibleUnsafe<A, Args, O>: Sized {
    /// # Safety
    /// `a` refers to a live allocator, `p` is storage for an object, and `args` refer to live
    /// objects.
    unsafe fn emplace_construct(a: LvalueRefUnsafe<A>, p: *mut Self, args: Args);
}

impl<T, A> Cpp17EmplaceConstructibleUnsafe<A, T, ()> for T {
    unsafe fn emplace_construct(_a: LvalueRefUnsafe<A>, p: *mut T, object: T) {
        unsafe { p.write(object) }
    }
}

// [container.alloc.reqmts]/2.1
pub trait Cpp17DefaultInsertableUnsafe<A>: Sized {
    /// # Safety
    /// `a` refers to a live allocator, and `p` is storage for an object.
    unsafe fn default_insert(a: LvalueRefUnsafe<A>, p: *mut Self);
}

impl<T, A> Cpp17DefaultInsertableUnsafe<A> for T
where
    A: AllocatorTraitsUnsafe + Cpp17AllocatorConstructUnsafe<T, ()>,
{
    unsafe fn default_insert(a: LvalueRefUnsafe<A>, p: *mut T) {
        unsafe { <A as AllocatorTraitsUnsafe>::construct(a, p, ()) }
    }
}

// [container.alloc.reqmts]/2.3
pub trait Cpp17MoveInsertableUnsafe<A>:
    IsNothrowMoveConstructible + IsCopyConstructible + Sized
{
    /// # Safety
    /// `a` refers to a live allocator, `p` is storage for an object, and `rv` refers to a live
    /// object.
    unsafe fn move_insert(a: LvalueRefUnsafe<A>, p: *mut Self, rv: RvalueRefUnsafe<Self>);

    /// # Safety
    /// `a` refers to a live allocator, `p` is storage for an object, and `rv` refers to a live
    /// object.
    unsafe fn move_if_noexcept_insert(
        a: LvalueRefUnsafe<A>,
        p: *mut Self,
        rv: MoveIfNoexceptTypeUnsafe<Self>,
    );
}

impl<T, A> Cpp17MoveInsertableUnsafe<A> for T
where
    T: IsNothrowMoveConstructible + IsCopyConstructible,
    A: AllocatorTraitsUnsafe
        + Cpp17AllocatorConstructUnsafe<T, (RvalueRefUnsafe<T>,)>
        + Cpp17AllocatorConstructUnsafe<T, (MoveIfNoexceptTypeUnsafe<T>,)>,
{
    unsafe fn move_insert(a: LvalueRefUnsafe<A>, p: *mut T, rv: RvalueRefUnsafe<T>) {
        unsafe { <A as AllocatorTraitsUnsafe>::construct(a, p, (rv,)) }
    }

    unsafe fn move_if_noexcept_insert(
        a: LvalueRefUnsafe<A>,
        p: *mut T,
        rv: MoveIfNoexceptTypeUnsafe<T>,
    ) {
        unsafe { <A as AllocatorTraitsUnsafe>::construct(a, p, (rv,)) }
    }
}

// [container.alloc.reqmts]/2.4
pub trait Cpp17CopyInsertableUnsafe<A>: Cpp17MoveInsertableUnsafe<A> {
    /// # Safety
    /// `a` refers to a live allocator, `p` is storage for an object, and `v` refers to a live
    /// object.
    unsafe fn copy_insert(a: LvalueRefUnsafe<A>, p: *mut Self, v: LvalueRefUnsafe<Const<Self>>);
}

impl<T, A> Cpp17CopyInsertableUnsafe<A> for T
where
    T: Cpp17MoveInsertableUnsafe<A>,
    A: AllocatorTraitsUnsafe + Cpp17AllocatorConstructUnsafe<T, (LvalueRefUnsafe<Const<T>>,)>,
{
    unsafe fn copy_insert(a: LvalueRefUnsafe<A>, p: *mut T, v: LvalueRefUnsafe<Const<T>>) {
        unsafe { <A as AllocatorTraitsUnsafe>::construct(a, p, (v,)) }
    }
}

pub trait Cpp17InsertableFromUnsafe<A, S>: Sized {
    /// # Safety
    /// `a` refers to a live allocator, `p` is storage for an object, and `src` is an object or
    /// refers to a live one.
    unsafe fn insert_from(a: LvalueRefUnsafe<A>, p: *mut Self, src: S);
}

impl<T, A> Cpp17InsertableFromUnsafe<A, T> for T {
    unsafe fn insert_from(_a: LvalueRefUnsafe<A>, p: *mut T, src: T) {
        unsafe { p.write(src) }
    }
}

impl<T: Cpp17CopyInsertableUnsafe<A>, A> Cpp17InsertableFromUnsafe<A, LvalueRefUnsafe<Const<T>>>
    for T
{
    unsafe fn insert_from(a: LvalueRefUnsafe<A>, p: *mut T, src: LvalueRefUnsafe<Const<T>>) {
        unsafe { T::copy_insert(a, p, src) }
    }
}

impl<T: Cpp17MoveInsertableUnsafe<A>, A> Cpp17InsertableFromUnsafe<A, RvalueRefUnsafe<T>> for T {
    unsafe fn insert_from(a: LvalueRefUnsafe<A>, p: *mut T, src: RvalueRefUnsafe<T>) {
        unsafe { T::move_insert(a, p, src) }
    }
}

// [container.alloc.reqmts]/2.6
pub trait Cpp17ErasableUnsafe<A>: Sized {
    /// # Safety
    /// `a` refers to a live allocator, and `p` points to a live object.
    unsafe fn erase(a: LvalueRefUnsafe<A>, p: *mut Self);
}

impl<T, A> Cpp17ErasableUnsafe<A> for T
where
    T: DestructibleUnsafe,
    A: AllocatorTraitsUnsafe + Cpp17AllocatorDestroyUnsafe<T>,
{
    unsafe fn erase(a: LvalueRefUnsafe<A>, p: *mut T) {
        unsafe { <A as AllocatorTraitsUnsafe>::destroy(a, p) }
    }
}
