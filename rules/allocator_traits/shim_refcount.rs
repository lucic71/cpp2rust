// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![forbid(unsafe_code)]

use crate::{
    AnyPtr, BoolConstant, ByteRepr, Const, Constructor, CopyAssignable, CopyConstructible,
    Cpp17EqualityComparable, Destructible, FalseType, LvalueRef, MoveAssignable, NumericLimits,
    Ptr, RvalueRef, Swappable, TrueType,
};
use std::ops::Div;

// [allocator.requirements.general]: an allocator class. The member types are
// those of allocator_traits<A>, and the optional member functions default to
// what allocator_traits<A> does without them.
pub trait Cpp17Allocator: CopyConstructible {
    type ValueType: ByteRepr;
    type SizeType: Copy + NumericLimits + Div<Output = Self::SizeType> + TryFrom<usize>;
    type DifferenceType: Copy;
    type PropagateOnContainerCopyAssignment: BoolConstant;
    type PropagateOnContainerMoveAssignment: BoolConstant;
    type PropagateOnContainerSwap: BoolConstant;
    type IsAlwaysEqual: BoolConstant;

    fn allocate(this: LvalueRef<Self>, n: Self::SizeType) -> Ptr<Self::ValueType>;

    fn deallocate(this: LvalueRef<Self>, p: Ptr<Self::ValueType>, n: Self::SizeType);

    fn allocate_hint(
        this: LvalueRef<Self>,
        n: Self::SizeType,
        _hint: AnyPtr,
    ) -> Ptr<Self::ValueType> {
        Self::allocate(this, n)
    }

    fn max_size(_this: LvalueRef<Const<Self>>) -> Self::SizeType {
        default_max_size::<Self::SizeType, Self::ValueType>()
    }

    fn select_on_container_copy_construction(__return: Ptr<Self>, this: LvalueRef<Const<Self>>) {
        Constructor::construct(__return, (this,))
    }
}

// [allocator.traits.members]/6: `construct` is a.construct(p, args...) if the
// allocator class has it, and construct_at(p, args...) otherwise.
pub trait Cpp17AllocatorConstruct<C: ByteRepr, Args>: ByteRepr + Sized {
    fn construct(this: LvalueRef<Self>, p: Ptr<C>, args: Args) {
        Self::construct_at(p, this, args)
    }

    // C is not constructible from Args, and the class overrides `construct`.
    fn construct_at(__return: Ptr<C>, _this: LvalueRef<Self>, _args: Args) {
        unreachable!("C is not constructible from Args")
    }
}

// [allocator.traits.members]/7: a.destroy(p) if the allocator class has it, and
// destroy_at(p) otherwise.
pub trait Cpp17AllocatorDestroy<C: ByteRepr>: ByteRepr + Sized {
    fn destroy(_this: LvalueRef<Self>, p: Ptr<C>)
    where
        C: Destructible,
    {
        C::destroy(LvalueRef::bind(p))
    }
}

// numeric_limits<size_type>::max() / sizeof(value_type), with an unsigned
// size_type.
pub(crate) fn default_max_size<S: NumericLimits + Div<Output = S> + TryFrom<usize>, T>() -> S {
    match S::try_from(size_of::<T>().max(1)) {
        Ok(size) => S::max() / size,
        Err(_) => S::min(),
    }
}

// [allocator.traits]
pub trait AllocatorTraits: ByteRepr + Sized {
    type ValueType: ByteRepr;
    type SizeType: Copy;
    type DifferenceType: Copy;
    type PropagateOnContainerCopyAssignment: BoolConstant;
    type PropagateOnContainerMoveAssignment: BoolConstant;
    type PropagateOnContainerSwap: BoolConstant;
    type IsAlwaysEqual: BoolConstant;

    fn allocate(a: LvalueRef<Self>, n: Self::SizeType) -> Ptr<Self::ValueType>;

    fn allocate_hint(a: LvalueRef<Self>, n: Self::SizeType, hint: AnyPtr) -> Ptr<Self::ValueType>;

    fn allocate_at_least(
        a: LvalueRef<Self>,
        n: Self::SizeType,
    ) -> AllocationResult<Ptr<Self::ValueType>, Self::SizeType>;

    fn deallocate(a: LvalueRef<Self>, p: Ptr<Self::ValueType>, n: Self::SizeType);

    fn construct<C: ByteRepr, Args>(a: LvalueRef<Self>, p: Ptr<C>, args: Args)
    where
        Self: Cpp17AllocatorConstruct<C, Args>;

    fn destroy<C: Destructible + ByteRepr>(a: LvalueRef<Self>, p: Ptr<C>)
    where
        Self: Cpp17AllocatorDestroy<C>;

    fn max_size(a: LvalueRef<Const<Self>>) -> Self::SizeType;

    fn select_on_container_copy_construction(__return: Ptr<Self>, a: LvalueRef<Const<Self>>);
}

impl<A: Cpp17Allocator> AllocatorTraits for A {
    type ValueType = A::ValueType;
    type SizeType = A::SizeType;
    type DifferenceType = A::DifferenceType;
    type PropagateOnContainerCopyAssignment = A::PropagateOnContainerCopyAssignment;
    type PropagateOnContainerMoveAssignment = A::PropagateOnContainerMoveAssignment;
    type PropagateOnContainerSwap = A::PropagateOnContainerSwap;
    type IsAlwaysEqual = A::IsAlwaysEqual;

    fn allocate(a: LvalueRef<Self>, n: Self::SizeType) -> Ptr<Self::ValueType> {
        <A as Cpp17Allocator>::allocate(a, n)
    }

    fn allocate_hint(a: LvalueRef<Self>, n: Self::SizeType, hint: AnyPtr) -> Ptr<Self::ValueType> {
        <A as Cpp17Allocator>::allocate_hint(a, n, hint)
    }

    fn allocate_at_least(
        a: LvalueRef<Self>,
        n: Self::SizeType,
    ) -> AllocationResult<Ptr<Self::ValueType>, Self::SizeType> {
        AllocationResult {
            ptr: <A as Cpp17Allocator>::allocate(a, n),
            count: n,
        }
    }

    fn deallocate(a: LvalueRef<Self>, p: Ptr<Self::ValueType>, n: Self::SizeType) {
        <A as Cpp17Allocator>::deallocate(a, p, n)
    }

    fn construct<C: ByteRepr, Args>(a: LvalueRef<Self>, p: Ptr<C>, args: Args)
    where
        Self: Cpp17AllocatorConstruct<C, Args>,
    {
        <Self as Cpp17AllocatorConstruct<C, Args>>::construct(a, p, args)
    }

    fn destroy<C: Destructible + ByteRepr>(a: LvalueRef<Self>, p: Ptr<C>)
    where
        Self: Cpp17AllocatorDestroy<C>,
    {
        <Self as Cpp17AllocatorDestroy<C>>::destroy(a, p)
    }

    fn max_size(a: LvalueRef<Const<Self>>) -> Self::SizeType {
        <A as Cpp17Allocator>::max_size(a)
    }

    fn select_on_container_copy_construction(__return: Ptr<Self>, a: LvalueRef<Const<Self>>) {
        <A as Cpp17Allocator>::select_on_container_copy_construction(__return, a)
    }
}

// [allocator.traits.other]
pub struct AllocationResult<Pointer, SizeType> {
    pub ptr: Pointer,
    pub count: SizeType,
}

// [container.reqmts]
pub trait PropagateCopyAssignment<A: ByteRepr> {
    fn propagate(this: LvalueRef<A>, src: LvalueRef<Const<A>>);
}

impl<A: ByteRepr> PropagateCopyAssignment<A> for FalseType {
    fn propagate(_: LvalueRef<A>, _: LvalueRef<Const<A>>) {}
}

impl<A: CopyAssignable> PropagateCopyAssignment<A> for TrueType {
    fn propagate(this: LvalueRef<A>, src: LvalueRef<Const<A>>) {
        A::copy_assign(LvalueRef::bind(this.as_pointer()), src);
    }
}

pub trait PropagateMoveAssignment<A: ByteRepr> {
    fn propagate(this: LvalueRef<A>, src: RvalueRef<A>);
}

impl<A: ByteRepr> PropagateMoveAssignment<A> for FalseType {
    fn propagate(_: LvalueRef<A>, _: RvalueRef<A>) {}
}

impl<A: MoveAssignable> PropagateMoveAssignment<A> for TrueType {
    fn propagate(this: LvalueRef<A>, src: RvalueRef<A>) {
        A::move_assign(LvalueRef::bind(this.as_pointer()), src);
    }
}

pub trait PropagateSwap<A: ByteRepr> {
    fn propagate(this: LvalueRef<A>, other: LvalueRef<A>);
}

impl<A: ByteRepr> PropagateSwap<A> for FalseType {
    fn propagate(_: LvalueRef<A>, _: LvalueRef<A>) {}
}

impl<A: Swappable> PropagateSwap<A> for TrueType {
    fn propagate(this: LvalueRef<A>, other: LvalueRef<A>) {
        A::swap(this, other);
    }
}

pub trait AllocatorsEqual<A: ByteRepr> {
    fn equal(a: LvalueRef<Const<A>>, b: LvalueRef<Const<A>>) -> bool;
}

impl<A: ByteRepr> AllocatorsEqual<A> for TrueType {
    fn equal(_: LvalueRef<Const<A>>, _: LvalueRef<Const<A>>) -> bool {
        true
    }
}

impl<A: Cpp17EqualityComparable> AllocatorsEqual<A> for FalseType {
    fn equal(a: LvalueRef<Const<A>>, b: LvalueRef<Const<A>>) -> bool {
        A::is_equal(a, b)
    }
}
