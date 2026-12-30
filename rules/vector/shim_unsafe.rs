// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    AllocatorTraitsUnsafe, ArgRepr, AssignableFromUnsafe, ByteRepr, Const, ConstructorUnsafe,
    ConvertibleToUnsafe, CopyAssignableUnsafe, CopyConstructibleUnsafe,
    Cpp17AllocatorConstructUnsafe, Cpp17CopyInsertableUnsafe, Cpp17DefaultInsertableUnsafe,
    Cpp17EmplaceConstructibleUnsafe, Cpp17EqualityComparableUnsafe, Cpp17ErasableUnsafe,
    Cpp17MoveInsertableUnsafe, CppInputIteratorUnsafe, CppRange, CxxAllocatorUnsafe,
    CxxInitializerListUnsafe, DefaultConstructibleUnsafe, DestructibleUnsafe, Disjunction,
    FalseType, FnPtrArg, ForwardIteratorCategory, IndirectionUnsafe, InputIteratorTag,
    IsThreeWayComparable, IteratorTraits, LessThanComparableUnsafe, LvalueRefUnsafe,
    MoveAssignableUnsafe, MoveConstructibleUnsafe, MoveIfNoexceptTypeUnsafe,
    NotEqualComparableUnsafe, ParameterObjectUnsafe, PredicateUnsafe, PrefixIncrementUnsafe,
    PropagateCopyAssignmentUnsafe, PropagateMoveAssignmentUnsafe, PropagateSwapUnsafe,
    RandomAccessIteratorUnsafe, ReferenceBinding, RvalueRefUnsafe, StrongOrdering, SwappableUnsafe,
    SynthThreeWayResultUnsafe, SynthThreeWayUnsafe, ThreeWayComparableUnsafe, TrueType,
    ZeroInitializationUnsafe, copy_constructed_unsafe, grown_capacity, is_neq,
    iterator_copy_move_unsafe, move_if_noexcept_unsafe, record_from_repr, step_operators_unsafe,
    synth_three_way_unsafe,
};
use std::marker::PhantomData;

// std::vector<T, A> in the unsafe model. The elements are in an allocation of
// `cap` objects from alloc, of which the first `len` are alive and the others
// are uninitialized.
pub struct CxxVectorUnsafe<T, A = CxxAllocatorUnsafe<T>> {
    start: *mut T,
    len: usize,
    cap: usize,
    alloc: A,
}

impl<T, A> CxxVectorUnsafe<T, A> {
    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn size(this: LvalueRefUnsafe<Const<Self>>) -> usize {
        let this = this.as_const_ptr();
        unsafe { (*this).len }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn capacity(this: LvalueRefUnsafe<Const<Self>>) -> usize {
        let this = this.as_const_ptr();
        unsafe { (*this).cap }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn empty(this: LvalueRefUnsafe<Const<Self>>) -> bool {
        let this = this.as_const_ptr();
        unsafe { (*this).len == 0 }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn data(this: LvalueRefUnsafe<Self>) -> *mut T {
        let this = this.as_ptr();
        unsafe { (*this).start }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn data_const(this: LvalueRefUnsafe<Const<Self>>) -> *const T {
        let this = this.as_const_ptr();
        unsafe { (*this).start.cast_const() }
    }

    /// # Safety
    /// `this` points to a live vector with more than `n` elements.
    pub unsafe fn element(this: LvalueRefUnsafe<Self>, n: usize) -> LvalueRefUnsafe<T> {
        let this = this.as_ptr();
        unsafe { LvalueRefUnsafe::bind((*this).start.add(n)) }
    }

    /// # Safety
    /// `this` points to a live vector with more than `n` elements.
    pub unsafe fn element_const(
        this: LvalueRefUnsafe<Const<Self>>,
        n: usize,
    ) -> LvalueRefUnsafe<Const<T>> {
        let this = this.as_const_ptr();
        unsafe { LvalueRefUnsafe::bind((*this).start.add(n)) }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn at(this: LvalueRefUnsafe<Self>, n: usize) -> LvalueRefUnsafe<T> {
        let this = this.as_ptr();
        unsafe { LvalueRefUnsafe::bind(checked_element_unsafe((*this).start, (*this).len, n)) }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn at_const(
        this: LvalueRefUnsafe<Const<Self>>,
        n: usize,
    ) -> LvalueRefUnsafe<Const<T>> {
        let this = this.as_const_ptr();
        unsafe { LvalueRefUnsafe::bind(checked_element_unsafe((*this).start, (*this).len, n)) }
    }

    /// # Safety
    /// `this` points to a live, nonempty vector.
    pub unsafe fn front(this: LvalueRefUnsafe<Self>) -> LvalueRefUnsafe<T> {
        let this = this.as_ptr();
        unsafe { LvalueRefUnsafe::bind((*this).start) }
    }

    /// # Safety
    /// `this` points to a live, nonempty vector.
    pub unsafe fn front_const(this: LvalueRefUnsafe<Const<Self>>) -> LvalueRefUnsafe<Const<T>> {
        let this = this.as_const_ptr();
        unsafe { LvalueRefUnsafe::bind((*this).start) }
    }

    /// # Safety
    /// `this` points to a live, nonempty vector.
    pub unsafe fn back(this: LvalueRefUnsafe<Self>) -> LvalueRefUnsafe<T> {
        let this = this.as_ptr();
        unsafe { LvalueRefUnsafe::bind((*this).start.add((*this).len - 1)) }
    }

    /// # Safety
    /// `this` points to a live, nonempty vector.
    pub unsafe fn back_const(this: LvalueRefUnsafe<Const<Self>>) -> LvalueRefUnsafe<Const<T>> {
        let this = this.as_const_ptr();
        unsafe { LvalueRefUnsafe::bind((*this).start.add((*this).len - 1)) }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn begin(this: LvalueRefUnsafe<Self>) -> RandomAccessIteratorUnsafe<T> {
        let this = this.as_ptr();
        unsafe { RandomAccessIteratorUnsafe::Vec((*this).start) }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn begin_const(this: LvalueRefUnsafe<Const<Self>>) -> RandomAccessIteratorUnsafe<T> {
        let this = this.as_const_ptr();
        unsafe { RandomAccessIteratorUnsafe::Vec((*this).start) }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn end(this: LvalueRefUnsafe<Self>) -> RandomAccessIteratorUnsafe<T> {
        let this = this.as_ptr();
        unsafe { RandomAccessIteratorUnsafe::Vec((*this).start.wrapping_add((*this).len)) }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn end_const(this: LvalueRefUnsafe<Const<Self>>) -> RandomAccessIteratorUnsafe<T> {
        let this = this.as_const_ptr();
        unsafe { RandomAccessIteratorUnsafe::Vec((*this).start.wrapping_add((*this).len)) }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn get_allocator(this: LvalueRefUnsafe<Const<Self>>) -> LvalueRefUnsafe<Const<A>> {
        let this = this.as_const_ptr();
        unsafe { LvalueRefUnsafe::bind(&raw const (*this).alloc) }
    }
}

impl<
    T: Cpp17ErasableUnsafe<A> + ZeroInitializationUnsafe,
    A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize>,
> CxxVectorUnsafe<T, A>
{
    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn clear(this: LvalueRefUnsafe<Self>) {
        let this = this.as_ptr();
        unsafe {
            destroy_range_unsafe(&raw mut (*this).alloc, (*this).start, (*this).len);
            (*this).len = 0;
        }
    }

    /// # Safety
    /// `this` points to a live, nonempty vector.
    pub unsafe fn pop_back(this: LvalueRefUnsafe<Self>) {
        let this = this.as_ptr();
        unsafe {
            (*this).len -= 1;
            destroy_at_unsafe(&raw mut (*this).alloc, (*this).start.add((*this).len));
        }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn reserve(this: LvalueRefUnsafe<Self>, n: usize)
    where
        T: Cpp17MoveInsertableUnsafe<A>,
    {
        let this = this.as_ptr();
        unsafe {
            if n > (*this).cap {
                Self::reallocate(LvalueRefUnsafe::bind(this), n);
            }
        }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn shrink_to_fit(this: LvalueRefUnsafe<Self>)
    where
        T: Cpp17MoveInsertableUnsafe<A>,
    {
        let this = this.as_ptr();
        unsafe {
            if (*this).cap > (*this).len {
                Self::reallocate(LvalueRefUnsafe::bind(this), (*this).len);
            }
        }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn resize(this: LvalueRefUnsafe<Self>, n: usize)
    where
        T: Cpp17DefaultInsertableUnsafe<A> + Cpp17MoveInsertableUnsafe<A>,
    {
        let this = this.as_ptr();
        unsafe {
            let len = (*this).len;
            if n <= len {
                Self::truncate(LvalueRefUnsafe::bind(this), n);
                return;
            }
            if n > (*this).cap {
                Self::reallocate(LvalueRefUnsafe::bind(this), grown_capacity(len, n - len));
            }
            for i in len..n {
                prepare_unsafe((*this).start.add(i));
                default_insert_at_unsafe(&raw mut (*this).alloc, (*this).start.add(i));
            }
            (*this).len = n;
        }
    }

    /// # Safety
    /// `this` points to a live vector, and `value` refers to a live object.
    pub unsafe fn resize_value(
        this: LvalueRefUnsafe<Self>,
        n: usize,
        value: LvalueRefUnsafe<Const<T>>,
    ) where
        T: Cpp17CopyInsertableUnsafe<A>,
    {
        let this = this.as_ptr();
        unsafe {
            let len = (*this).len;
            if n <= len {
                Self::truncate(LvalueRefUnsafe::bind(this), n);
                return;
            }
            let alloc = &raw mut (*this).alloc;
            Self::append_with(LvalueRefUnsafe::bind(this), n - len, |dst| {
                copy_insert_at_unsafe(
                    alloc,
                    dst,
                    LvalueRefUnsafe::<Const<T>>::bind(value.as_const_ptr()),
                )
            });
        }
    }

    /// # Safety
    /// `this` points to a live vector, and `value` refers to a live object.
    pub unsafe fn push_back(this: LvalueRefUnsafe<Self>, value: LvalueRefUnsafe<Const<T>>)
    where
        T: Cpp17CopyInsertableUnsafe<A>,
    {
        unsafe {
            Self::emplace_back_with(this, |alloc, p| copy_insert_at_unsafe(alloc, p, value));
        }
    }

    /// # Safety
    /// `this` points to a live vector, and `value` to a live object.
    pub unsafe fn push_back_rvalue(this: LvalueRefUnsafe<Self>, value: RvalueRefUnsafe<T>)
    where
        T: Cpp17MoveInsertableUnsafe<A>,
    {
        unsafe {
            Self::emplace_back_with(this, |alloc, p| move_insert_at_unsafe(alloc, p, value));
        }
    }

    /// # Safety
    /// `this` points to a live vector, and `args` refer to live objects.
    pub unsafe fn emplace_back<O, Args>(
        this: LvalueRefUnsafe<Self>,
        args: Args,
    ) -> LvalueRefUnsafe<T>
    where
        T: Cpp17EmplaceConstructibleUnsafe<A, Args, O> + Cpp17MoveInsertableUnsafe<A>,
    {
        unsafe {
            Self::emplace_back_with(this, |alloc, p| {
                emplace_at_unsafe::<O, _, _, _>(alloc, p, args)
            })
        }
    }

    /// # Safety
    /// `this` points to a live vector, and `construct` constructs an object
    /// in the storage it is given.
    unsafe fn emplace_back_with(
        this: LvalueRefUnsafe<Self>,
        construct: impl FnOnce(*mut A, *mut T),
    ) -> LvalueRefUnsafe<T>
    where
        T: Cpp17MoveInsertableUnsafe<A>,
    {
        let this = this.as_ptr();
        unsafe {
            let alloc = &raw mut (*this).alloc;
            let (start, len, cap) = ((*this).start, (*this).len, (*this).cap);
            if len < cap {
                prepare_unsafe(start.add(len));
                construct(alloc, start.add(len));
                (*this).len = len + 1;
                return LvalueRefUnsafe::bind(start.add(len));
            }
            // The new element is constructed before the others are moved,
            // since its arguments may refer to them.
            let new_cap = grown_capacity(len, 1);
            let new_start = allocate_with_unsafe(alloc, new_cap);
            prepare_unsafe(new_start.add(len));
            construct(alloc, new_start.add(len));
            relocate_unsafe(alloc, start, new_start, len);
            deallocate_with_unsafe(alloc, start, cap);
            Self::set(LvalueRefUnsafe::bind(this), new_start, len + 1, new_cap);
            LvalueRefUnsafe::bind(new_start.add(len))
        }
    }

    /// # Safety
    /// `this` points to a live vector, `pos` into it, and `args` refer to live
    /// objects.
    pub unsafe fn emplace<O, Args>(
        this: LvalueRefUnsafe<Self>,
        pos: ParameterObjectUnsafe<RandomAccessIteratorUnsafe<T>>,
        args: Args,
    ) -> RandomAccessIteratorUnsafe<T>
    where
        T: Cpp17EmplaceConstructibleUnsafe<A, Args, O>
            + MoveAssignableUnsafe
            + Cpp17MoveInsertableUnsafe<A>,
    {
        let this = this.as_ptr();
        unsafe {
            let p = Self::position(LvalueRefUnsafe::bind(this), &*pos.as_ptr());
            let alloc = &raw mut (*this).alloc;
            let mut args = Some(args);
            Self::insert_with(LvalueRefUnsafe::bind(this), p, 1, |dst| {
                emplace_at_unsafe::<O, _, _, _>(alloc, dst, args.take().unwrap())
            });
            RandomAccessIteratorUnsafe::Vec((*this).start.add(p))
        }
    }

    /// # Safety
    /// `this` points to a live vector, `pos` into it, and `value` refers to a
    /// live object.
    pub unsafe fn insert(
        this: LvalueRefUnsafe<Self>,
        pos: ParameterObjectUnsafe<RandomAccessIteratorUnsafe<T>>,
        value: LvalueRefUnsafe<Const<T>>,
    ) -> RandomAccessIteratorUnsafe<T>
    where
        T: Cpp17CopyInsertableUnsafe<A> + MoveAssignableUnsafe,
    {
        unsafe {
            Self::insert_one(this, pos, |alloc, dst| {
                copy_insert_at_unsafe(alloc, dst, value)
            })
        }
    }

    /// # Safety
    /// `this` points to a live vector, `pos` into it, and `value` to a live
    /// object.
    pub unsafe fn insert_rvalue(
        this: LvalueRefUnsafe<Self>,
        pos: ParameterObjectUnsafe<RandomAccessIteratorUnsafe<T>>,
        value: RvalueRefUnsafe<T>,
    ) -> RandomAccessIteratorUnsafe<T>
    where
        T: MoveAssignableUnsafe + Cpp17MoveInsertableUnsafe<A>,
    {
        unsafe {
            Self::insert_one(this, pos, |alloc, dst| {
                move_insert_at_unsafe(alloc, dst, value)
            })
        }
    }

    /// # Safety
    /// `this` points to a live vector, `pos` into it, and `[first, last)` is
    /// a range of live objects outside of it.
    pub unsafe fn insert_iterators<I: CppInputIteratorUnsafe<U> + IteratorTraits, U>(
        this: LvalueRefUnsafe<Self>,
        pos: ParameterObjectUnsafe<RandomAccessIteratorUnsafe<T>>,
        first: ParameterObjectUnsafe<I>,
        last: ParameterObjectUnsafe<I>,
    ) -> RandomAccessIteratorUnsafe<T>
    where
        I::IteratorCategory: RangeInsertionUnsafe<T, A, I, U>,
    {
        let this = this.as_ptr();
        unsafe {
            let p = Self::position(LvalueRefUnsafe::bind(this), &*pos.as_ptr());
            <I::IteratorCategory as RangeInsertionUnsafe<T, A, I, U>>::insert(
                LvalueRefUnsafe::bind(this),
                p,
                first,
                last,
            );
            RandomAccessIteratorUnsafe::Vec((*this).start.add(p))
        }
    }

    /// # Safety
    /// `this` points to a live vector, `pos` into it, and `value` refers to a
    /// live object.
    pub unsafe fn insert_fill(
        this: LvalueRefUnsafe<Self>,
        pos: ParameterObjectUnsafe<RandomAccessIteratorUnsafe<T>>,
        n: usize,
        value: LvalueRefUnsafe<Const<T>>,
    ) -> RandomAccessIteratorUnsafe<T>
    where
        T: Cpp17CopyInsertableUnsafe<A> + MoveAssignableUnsafe,
    {
        let this = this.as_ptr();
        unsafe {
            let p = Self::position(LvalueRefUnsafe::bind(this), &*pos.as_ptr());
            let alloc = &raw mut (*this).alloc;
            Self::insert_with(LvalueRefUnsafe::bind(this), p, n, |dst| {
                copy_insert_at_unsafe(
                    alloc,
                    dst,
                    LvalueRefUnsafe::<Const<T>>::bind(value.as_const_ptr()),
                )
            });
            RandomAccessIteratorUnsafe::Vec((*this).start.add(p))
        }
    }

    /// # Safety
    /// `this` points to a live vector, `pos` into it, and `list` to a live
    /// list.
    pub unsafe fn insert_list(
        this: LvalueRefUnsafe<Self>,
        pos: ParameterObjectUnsafe<RandomAccessIteratorUnsafe<T>>,
        list: ParameterObjectUnsafe<CxxInitializerListUnsafe<T>>,
    ) -> RandomAccessIteratorUnsafe<T>
    where
        T: Cpp17CopyInsertableUnsafe<A> + MoveAssignableUnsafe,
    {
        let this = this.as_ptr();
        unsafe {
            let p = Self::position(LvalueRefUnsafe::bind(this), &*pos.as_ptr());
            let list = list.as_ptr();
            let (from, n) = (
                CxxInitializerListUnsafe::<T>::begin(LvalueRefUnsafe::bind(list)),
                CxxInitializerListUnsafe::<T>::size(LvalueRefUnsafe::bind(list)),
            );
            let alloc = &raw mut (*this).alloc;
            let mut k = 0;
            Self::insert_with(LvalueRefUnsafe::bind(this), p, n, |dst| {
                copy_insert_at_unsafe(alloc, dst, LvalueRefUnsafe::<Const<T>>::bind(from.add(k)));
                k += 1;
            });
            RandomAccessIteratorUnsafe::Vec((*this).start.add(p))
        }
    }

    /// # Safety
    /// `this` points to a live vector, and `pos` to one of its elements.
    pub unsafe fn erase(
        this: LvalueRefUnsafe<Self>,
        pos: ParameterObjectUnsafe<RandomAccessIteratorUnsafe<T>>,
    ) -> RandomAccessIteratorUnsafe<T>
    where
        T: MoveAssignableUnsafe,
    {
        let this = this.as_ptr();
        unsafe {
            let p = Self::position(LvalueRefUnsafe::bind(this), &*pos.as_ptr());
            let (start, len) = ((*this).start, (*this).len);
            for i in p + 1..len {
                T::move_assign(
                    LvalueRefUnsafe::bind(start.add(i - 1)),
                    RvalueRefUnsafe::bind(start.add(i)),
                );
            }
            destroy_at_unsafe(&raw mut (*this).alloc, start.add(len - 1));
            (*this).len = len - 1;
            RandomAccessIteratorUnsafe::Vec(start.add(p))
        }
    }
}

impl<T, A: ZeroInitializationUnsafe> ZeroInitializationUnsafe for CxxVectorUnsafe<T, A> {
    unsafe fn zero_init() -> Self {
        Self {
            start: std::ptr::null_mut(),
            len: 0,
            cap: 0,
            alloc: unsafe { A::zero_init() },
        }
    }
}

impl<T, A: AllocatorTraitsUnsafe<SizeType = usize>> CxxVectorUnsafe<T, A> {
    // [container.reqmts]/57
    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn max_size(this: LvalueRefUnsafe<Const<Self>>) -> usize {
        let this = this.as_const_ptr();
        unsafe {
            A::max_size(LvalueRefUnsafe::bind(&raw const (*this).alloc))
                .min(isize::MAX as usize / size_of::<T>().max(1))
        }
    }
}

impl<
    T: Cpp17ErasableUnsafe<A> + ZeroInitializationUnsafe,
    A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize>,
> CxxVectorUnsafe<T, A>
{
    // [sequence.reqmts]/51-52, [vector.modifiers]/5
    /// # Safety
    /// `this` points to a live vector, and `first` and `last` to a range of
    /// its elements.
    pub unsafe fn erase_range(
        this: LvalueRefUnsafe<Self>,
        first: ParameterObjectUnsafe<RandomAccessIteratorUnsafe<T>>,
        last: ParameterObjectUnsafe<RandomAccessIteratorUnsafe<T>>,
    ) -> RandomAccessIteratorUnsafe<T>
    where
        T: MoveAssignableUnsafe,
    {
        let this = this.as_ptr();
        unsafe {
            let f = Self::position(LvalueRefUnsafe::bind(this), &*first.as_ptr());
            let l = Self::position(LvalueRefUnsafe::bind(this), &*last.as_ptr());
            let (start, len) = ((*this).start, (*this).len);
            for i in l..len {
                T::move_assign(
                    LvalueRefUnsafe::bind(start.add(f + i - l)),
                    RvalueRefUnsafe::bind(start.add(i)),
                );
            }
            Self::truncate(LvalueRefUnsafe::bind(this), len - (l - f));
            RandomAccessIteratorUnsafe::Vec(start.wrapping_add(f))
        }
    }

    // [vector.erasure]/1
    /// # Safety
    /// `this` points to a live vector, and `value` to a live object.
    pub unsafe fn erase_value<U: ByteRepr>(
        this: LvalueRefUnsafe<Self>,
        value: LvalueRefUnsafe<Const<U>>,
    ) -> usize
    where
        T: MoveAssignableUnsafe + Cpp17EqualityComparableUnsafe<U>,
    {
        let this = this.as_ptr();
        let value = value.as_const_ptr();
        unsafe {
            let (start, len) = ((*this).start, (*this).len);
            let mut kept = 0;
            for i in 0..len {
                if T::is_equal(
                    LvalueRefUnsafe::bind(start.add(i)),
                    LvalueRefUnsafe::bind(value),
                ) {
                    continue;
                }
                if kept != i {
                    T::move_assign(
                        LvalueRefUnsafe::bind(start.add(kept)),
                        RvalueRefUnsafe::bind(start.add(i)),
                    );
                }
                kept += 1;
            }
            Self::truncate(LvalueRefUnsafe::bind(this), kept);
            len - kept
        }
    }

    // [vector.erasure]/2
    /// # Safety
    /// `this` points to a live vector, and `pred` to a live object.
    pub unsafe fn erase_if<P>(this: LvalueRefUnsafe<Self>, pred: ParameterObjectUnsafe<P>) -> usize
    where
        T: MoveAssignableUnsafe,
        P: PredicateUnsafe<LvalueRefUnsafe<T>>,
    {
        let this = this.as_ptr();
        let pred = pred.as_ptr();
        unsafe {
            let (start, len) = ((*this).start, (*this).len);
            let mut kept = 0;
            for i in 0..len {
                let mut result = P::invoke(
                    LvalueRefUnsafe::bind(pred),
                    (LvalueRefUnsafe::bind(start.add(i)),),
                );
                let mut value = false;
                <P::InvocableResult as ConvertibleToUnsafe<bool>>::convert(
                    &raw mut value,
                    RvalueRefUnsafe::bind(&raw mut result),
                );
                if value {
                    continue;
                }
                if kept != i {
                    T::move_assign(
                        LvalueRefUnsafe::bind(start.add(kept)),
                        RvalueRefUnsafe::bind(start.add(i)),
                    );
                }
                kept += 1;
            }
            Self::truncate(LvalueRefUnsafe::bind(this), kept);
            len - kept
        }
    }

    // [sequence.reqmts]/65-67
    /// # Safety
    /// `this` points to a live vector, and `value` to a live object outside
    /// it.
    pub unsafe fn assign_fill(
        this: LvalueRefUnsafe<Self>,
        n: usize,
        value: LvalueRefUnsafe<Const<T>>,
    ) where
        T: Cpp17CopyInsertableUnsafe<A> + CopyAssignableUnsafe,
    {
        let value = value.as_const_ptr();
        unsafe { Self::assign_with(this, n, |_| value) }
    }

    // [sequence.reqmts]/16-18, /64
    /// # Safety
    /// `this` points to a live vector, and `list` to a live list.
    pub unsafe fn assign_list(
        this: LvalueRefUnsafe<Self>,
        list: ParameterObjectUnsafe<CxxInitializerListUnsafe<T>>,
    ) where
        T: Cpp17CopyInsertableUnsafe<A> + CopyAssignableUnsafe,
    {
        unsafe {
            let list = list.as_ptr();
            let (from, n) = (
                CxxInitializerListUnsafe::<T>::begin(LvalueRefUnsafe::bind(list)),
                CxxInitializerListUnsafe::<T>::size(LvalueRefUnsafe::bind(list)),
            );
            Self::assign_with(this, n, |i| from.add(i))
        }
    }

    // [sequence.reqmts]/60-63
    /// # Safety
    /// `this` points to a live vector, and `[first, last)` is a range of
    /// live objects outside of it.
    pub unsafe fn assign_iterators<I: CppInputIteratorUnsafe<U> + IteratorTraits, U>(
        this: LvalueRefUnsafe<Self>,
        first: ParameterObjectUnsafe<I>,
        last: ParameterObjectUnsafe<I>,
    ) where
        I::IteratorCategory: RangeAssignmentUnsafe<T, A, I, U>,
    {
        unsafe {
            <I::IteratorCategory as RangeAssignmentUnsafe<T, A, I, U>>::assign(this, first, last)
        }
    }

    // Replaces the elements with copies of src(0), ..., src(n - 1).
    unsafe fn assign_with(this: LvalueRefUnsafe<Self>, n: usize, src: impl Fn(usize) -> *const T)
    where
        T: Cpp17CopyInsertableUnsafe<A> + CopyAssignableUnsafe,
    {
        unsafe {
            Self::assign_n(
                this,
                n,
                src,
                |dst, src| {
                    T::copy_assign(LvalueRefUnsafe::bind(dst), LvalueRefUnsafe::bind(src));
                },
                |alloc, dst, src| {
                    copy_insert_at_unsafe(alloc, dst, LvalueRefUnsafe::<Const<T>>::bind(src))
                },
            )
        }
    }

    // Replaces the elements with n elements made from src(0), ..., src(n - 1):
    // assigns to the existing elements and destroys or constructs the rest.
    unsafe fn assign_n<S>(
        this: LvalueRefUnsafe<Self>,
        n: usize,
        mut src: impl FnMut(usize) -> S,
        assign: impl Fn(*mut T, S),
        construct: impl Fn(*mut A, *mut T, S),
    ) {
        let this = this.as_ptr();
        unsafe {
            let alloc = &raw mut (*this).alloc;
            let (start, len, cap) = ((*this).start, (*this).len, (*this).cap);
            if n > cap {
                let new_start = allocate_with_unsafe(alloc, n);
                for i in 0..n {
                    prepare_unsafe(new_start.add(i));
                    construct(alloc, new_start.add(i), src(i));
                }
                destroy_range_unsafe(alloc, start, len);
                deallocate_with_unsafe(alloc, start, cap);
                Self::set(LvalueRefUnsafe::bind(this), new_start, n, n);
                return;
            }
            for i in 0..n.min(len) {
                assign(start.add(i), src(i));
            }
            if n <= len {
                Self::truncate(LvalueRefUnsafe::bind(this), n);
                return;
            }
            for i in len..n {
                prepare_unsafe(start.add(i));
                construct(alloc, start.add(i), src(i));
            }
            (*this).len = n;
        }
    }
}

impl<T: 'static, A: 'static> ByteRepr for CxxVectorUnsafe<T, A> {}

impl<T, A> crate::IsNothrowMoveConstructible for CxxVectorUnsafe<T, A> {
    type Type = crate::TrueType;
}

impl<T, A> crate::IsCopyConstructible for CxxVectorUnsafe<T, A> {
    type Type = crate::TrueType;
}

impl<T, A> crate::Decay for CxxVectorUnsafe<T, A> {
    type Type = Self;
}

impl<T, A> crate::IsThreeWayComparable for CxxVectorUnsafe<T, A> {
    type Type = crate::TrueType;
}

// TODO: remove, once records and copies of library objects use
// CopyConstructible instead of Clone.
impl<
    T: Cpp17CopyInsertableUnsafe<A> + ZeroInitializationUnsafe,
    A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize>
        + CopyConstructibleUnsafe
        + ZeroInitializationUnsafe,
> Clone for CxxVectorUnsafe<T, A>
{
    fn clone(&self) -> Self {
        unsafe {
            let mut alloc = A::zero_init();
            A::select_on_container_copy_construction(
                &raw mut alloc,
                LvalueRefUnsafe::bind(&raw const self.alloc),
            );
            let start = allocate_with_unsafe(&raw mut alloc, self.len);
            for i in 0..self.len {
                prepare_unsafe(start.add(i));
                copy_insert_at_unsafe(
                    &raw mut alloc,
                    start.add(i),
                    LvalueRefUnsafe::<Const<T>>::bind(self.start.add(i)),
                );
            }
            Self {
                start,
                len: self.len,
                cap: self.len,
                alloc,
            }
        }
    }
}

impl<
    T: Cpp17ErasableUnsafe<A> + ZeroInitializationUnsafe,
    A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize> + DestructibleUnsafe,
> DestructibleUnsafe for CxxVectorUnsafe<T, A>
{
    unsafe fn destroy(this: LvalueRefUnsafe<Self>) {
        let this = this.as_ptr();
        unsafe {
            let alloc = &raw mut (*this).alloc;
            let (start, len, cap) = Self::take(LvalueRefUnsafe::bind(this));
            destroy_range_unsafe(alloc, start, len);
            deallocate_with_unsafe(alloc, start, cap);
            <A as DestructibleUnsafe>::destroy(LvalueRefUnsafe::bind(alloc));
        }
    }
}

impl<T, A: DefaultConstructibleUnsafe> ConstructorUnsafe<()> for CxxVectorUnsafe<T, A> {
    unsafe fn construct(this: *mut Self, _: ()) {
        unsafe {
            ConstructorUnsafe::construct(&raw mut (*this).alloc, ());
            Self::set(LvalueRefUnsafe::bind(this), std::ptr::null_mut(), 0, 0)
        }
    }
}

impl<
    T: Cpp17DefaultInsertableUnsafe<A> + ZeroInitializationUnsafe,
    A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize> + DefaultConstructibleUnsafe,
> ConstructorUnsafe<(usize,)> for CxxVectorUnsafe<T, A>
{
    unsafe fn construct(this: *mut Self, (n,): (usize,)) {
        unsafe {
            ConstructorUnsafe::construct(&raw mut (*this).alloc, ());
            Self::construct_n(this, n, |alloc, dst, _| {
                default_insert_at_unsafe(alloc, dst)
            });
        }
    }
}

impl<
    T: Cpp17CopyInsertableUnsafe<A> + ZeroInitializationUnsafe,
    A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize> + DefaultConstructibleUnsafe,
> ConstructorUnsafe<(usize, LvalueRefUnsafe<Const<T>>)> for CxxVectorUnsafe<T, A>
{
    unsafe fn construct(this: *mut Self, (n, value): (usize, LvalueRefUnsafe<Const<T>>)) {
        unsafe {
            ConstructorUnsafe::construct(&raw mut (*this).alloc, ());
            Self::construct_n(this, n, |alloc, dst, _| {
                copy_insert_at_unsafe(
                    alloc,
                    dst,
                    LvalueRefUnsafe::<Const<T>>::bind(value.as_const_ptr()),
                )
            });
        }
    }
}

impl<
    T: Cpp17CopyInsertableUnsafe<A> + ZeroInitializationUnsafe,
    A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize> + DefaultConstructibleUnsafe,
> ConstructorUnsafe<(ParameterObjectUnsafe<CxxInitializerListUnsafe<T>>,)>
    for CxxVectorUnsafe<T, A>
{
    unsafe fn construct(
        this: *mut Self,
        (list,): (ParameterObjectUnsafe<CxxInitializerListUnsafe<T>>,),
    ) {
        unsafe {
            let list = list.as_ptr();
            let (from, n) = (
                CxxInitializerListUnsafe::<T>::begin(LvalueRefUnsafe::bind(list)),
                CxxInitializerListUnsafe::<T>::size(LvalueRefUnsafe::bind(list)),
            );
            ConstructorUnsafe::construct(&raw mut (*this).alloc, ());
            Self::construct_n(this, n, |alloc, dst, i| {
                copy_insert_at_unsafe(alloc, dst, LvalueRefUnsafe::<Const<T>>::bind(from.add(i)))
            });
        }
    }
}

impl<
    T: Cpp17CopyInsertableUnsafe<A> + ZeroInitializationUnsafe,
    A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize> + CopyConstructibleUnsafe,
> ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for CxxVectorUnsafe<T, A>
{
    unsafe fn construct(this: *mut Self, (src,): (LvalueRefUnsafe<Const<Self>>,)) {
        unsafe {
            let alloc = &raw mut (*this).alloc;
            A::select_on_container_copy_construction(
                alloc,
                LvalueRefUnsafe::bind(&raw const (*src.as_const_ptr()).alloc),
            );
            let (start, len) = Self::copied(alloc, src);
            Self::set(LvalueRefUnsafe::bind(this), start, len, len);
        }
    }
}

impl<T, A: MoveConstructibleUnsafe> ConstructorUnsafe<(RvalueRefUnsafe<Self>,)>
    for CxxVectorUnsafe<T, A>
{
    unsafe fn construct(this: *mut Self, (src,): (RvalueRefUnsafe<Self>,)) {
        unsafe {
            <A as ConstructorUnsafe<(RvalueRefUnsafe<A>,)>>::construct(
                &raw mut (*this).alloc,
                (RvalueRefUnsafe::bind(&raw mut (*src.as_ptr()).alloc),),
            );
            let (start, len, cap) = Self::take(LvalueRefUnsafe::bind(src.as_ptr()));
            Self::set(LvalueRefUnsafe::bind(this), start, len, cap);
        }
    }
}

// [vector.cons]/1
impl<T, A: CopyConstructibleUnsafe> ConstructorUnsafe<(LvalueRefUnsafe<Const<A>>,)>
    for CxxVectorUnsafe<T, A>
{
    unsafe fn construct(this: *mut Self, (alloc,): (LvalueRefUnsafe<Const<A>>,)) {
        unsafe {
            ConstructorUnsafe::construct(&raw mut (*this).alloc, (alloc,));
            Self::set(LvalueRefUnsafe::bind(this), std::ptr::null_mut(), 0, 0)
        }
    }
}

impl<
    T: Cpp17DefaultInsertableUnsafe<A> + ZeroInitializationUnsafe,
    A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize> + CopyConstructibleUnsafe,
> CxxVectorUnsafe<T, A>
{
    // [vector.cons]/4
    /// # Safety
    /// `this` is storage for a vector, and `alloc` refers to a live allocator.
    pub unsafe fn constructor_count_allocator(
        this: *mut Self,
        n: usize,
        alloc: LvalueRefUnsafe<Const<A>>,
    ) {
        unsafe {
            ConstructorUnsafe::construct(&raw mut (*this).alloc, (alloc,));
            Self::construct_n(this, n, |alloc, dst, _| {
                default_insert_at_unsafe(alloc, dst)
            });
        }
    }
}

// [vector.cons]/7
impl<
    T: Cpp17CopyInsertableUnsafe<A> + ZeroInitializationUnsafe,
    A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize> + CopyConstructibleUnsafe,
> ConstructorUnsafe<(usize, LvalueRefUnsafe<Const<T>>, LvalueRefUnsafe<Const<A>>)>
    for CxxVectorUnsafe<T, A>
{
    unsafe fn construct(
        this: *mut Self,
        (n, value, alloc): (usize, LvalueRefUnsafe<Const<T>>, LvalueRefUnsafe<Const<A>>),
    ) {
        unsafe {
            ConstructorUnsafe::construct(&raw mut (*this).alloc, (alloc,));
            Self::construct_n(this, n, |alloc, dst, _| {
                copy_insert_at_unsafe(
                    alloc,
                    dst,
                    LvalueRefUnsafe::<Const<T>>::bind(value.as_const_ptr()),
                )
            });
        }
    }
}

impl<
    T: Cpp17CopyInsertableUnsafe<A> + ZeroInitializationUnsafe,
    A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize> + CopyConstructibleUnsafe,
>
    ConstructorUnsafe<(
        ParameterObjectUnsafe<CxxInitializerListUnsafe<T>>,
        LvalueRefUnsafe<Const<A>>,
    )> for CxxVectorUnsafe<T, A>
{
    unsafe fn construct(
        this: *mut Self,
        (list, alloc): (
            ParameterObjectUnsafe<CxxInitializerListUnsafe<T>>,
            LvalueRefUnsafe<Const<A>>,
        ),
    ) {
        unsafe {
            let list = list.as_ptr();
            let (from, n) = (
                CxxInitializerListUnsafe::<T>::begin(LvalueRefUnsafe::bind(list)),
                CxxInitializerListUnsafe::<T>::size(LvalueRefUnsafe::bind(list)),
            );
            ConstructorUnsafe::construct(&raw mut (*this).alloc, (alloc,));
            Self::construct_n(this, n, |alloc, dst, i| {
                copy_insert_at_unsafe(alloc, dst, LvalueRefUnsafe::<Const<T>>::bind(from.add(i)))
            });
        }
    }
}

// [container.alloc.reqmts]/13-14
impl<
    T: Cpp17CopyInsertableUnsafe<A> + ZeroInitializationUnsafe,
    A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize> + CopyConstructibleUnsafe,
> ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>, LvalueRefUnsafe<Const<A>>)>
    for CxxVectorUnsafe<T, A>
{
    unsafe fn construct(
        this: *mut Self,
        (src, alloc): (LvalueRefUnsafe<Const<Self>>, LvalueRefUnsafe<Const<A>>),
    ) {
        unsafe {
            let this_alloc = &raw mut (*this).alloc;
            ConstructorUnsafe::construct(this_alloc, (alloc,));
            let (start, len) = Self::copied(this_alloc, src);
            Self::set(LvalueRefUnsafe::bind(this), start, len, len);
        }
    }
}

// [container.alloc.reqmts]/18-20: X u(rv, m) takes the storage of rv if m ==
// rv.get_allocator(), and move constructs its elements otherwise.
impl<
    T: ZeroInitializationUnsafe,
    A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize> + CopyConstructibleUnsafe,
> ConstructorUnsafe<(RvalueRefUnsafe<Self>, LvalueRefUnsafe<Const<A>>)> for CxxVectorUnsafe<T, A>
where
    A::IsAlwaysEqual: MoveConstructStorageUnsafe<T, A>,
{
    unsafe fn construct(
        this: *mut Self,
        (src, alloc): (RvalueRefUnsafe<Self>, LvalueRefUnsafe<Const<A>>),
    ) {
        unsafe {
            ConstructorUnsafe::construct(&raw mut (*this).alloc, (alloc,));
            Self::set(LvalueRefUnsafe::bind(this), std::ptr::null_mut(), 0, 0);
            <A::IsAlwaysEqual as MoveConstructStorageUnsafe<T, A>>::move_construct(this, src);
        }
    }
}

pub trait MoveConstructStorageUnsafe<T, A> {
    /// # Safety
    /// `this` points to an empty vector, and `src` refers to a live vector.
    unsafe fn move_construct(
        this: *mut CxxVectorUnsafe<T, A>,
        src: RvalueRefUnsafe<CxxVectorUnsafe<T, A>>,
    );
}

impl<T: ZeroInitializationUnsafe, A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize>>
    MoveConstructStorageUnsafe<T, A> for TrueType
{
    unsafe fn move_construct(
        this: *mut CxxVectorUnsafe<T, A>,
        src: RvalueRefUnsafe<CxxVectorUnsafe<T, A>>,
    ) {
        let src = src.as_ptr();
        unsafe {
            let (start, len, cap) = CxxVectorUnsafe::<T, A>::take(LvalueRefUnsafe::bind(src));
            CxxVectorUnsafe::<T, A>::set(LvalueRefUnsafe::bind(this), start, len, cap);
        }
    }
}

impl<
    T: Cpp17MoveInsertableUnsafe<A> + ZeroInitializationUnsafe,
    A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize> + Cpp17EqualityComparableUnsafe,
> MoveConstructStorageUnsafe<T, A> for FalseType
{
    unsafe fn move_construct(
        this: *mut CxxVectorUnsafe<T, A>,
        src: RvalueRefUnsafe<CxxVectorUnsafe<T, A>>,
    ) {
        let src = src.as_ptr();
        unsafe {
            if A::is_equal(
                LvalueRefUnsafe::bind(&raw const (*this).alloc),
                LvalueRefUnsafe::bind(&raw const (*src).alloc),
            ) {
                let (start, len, cap) = CxxVectorUnsafe::<T, A>::take(LvalueRefUnsafe::bind(src));
                CxxVectorUnsafe::<T, A>::set(LvalueRefUnsafe::bind(this), start, len, cap);
                return;
            }
            let from = (*src).start;
            CxxVectorUnsafe::<T, A>::construct_n(this, (*src).len, |alloc, dst, i| {
                move_insert_at_unsafe(alloc, dst, RvalueRefUnsafe::<T>::bind(from.add(i)))
            });
        }
    }
}

// [container.reqmts]/64.2: a = rv moves the allocator of rv into a if
// propagate_on_container_move_assignment is true, and takes the storage of rv
// if the allocators are then equal; otherwise it move assigns the elements.
impl<
    T: Cpp17ErasableUnsafe<A> + ZeroInitializationUnsafe,
    A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize>,
> MoveAssignableUnsafe for CxxVectorUnsafe<T, A>
where
    Disjunction<A::PropagateOnContainerMoveAssignment, A::IsAlwaysEqual>:
        MoveAssignStorageUnsafe<T, A>,
{
    unsafe fn move_assign(
        this: LvalueRefUnsafe<Self>,
        src: RvalueRefUnsafe<Self>,
    ) -> LvalueRefUnsafe<Self> {
        unsafe {
            <Disjunction<A::PropagateOnContainerMoveAssignment, A::IsAlwaysEqual> as
                MoveAssignStorageUnsafe<T, A>>::move_assign(LvalueRefUnsafe::bind(this.as_ptr()), src);
        }
        this
    }
}

pub trait MoveAssignStorageUnsafe<T, A> {
    /// # Safety
    /// `this` and `src` refer to live vectors.
    unsafe fn move_assign(
        this: LvalueRefUnsafe<CxxVectorUnsafe<T, A>>,
        src: RvalueRefUnsafe<CxxVectorUnsafe<T, A>>,
    );
}

impl<
    T: Cpp17ErasableUnsafe<A> + ZeroInitializationUnsafe,
    A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize>,
> MoveAssignStorageUnsafe<T, A> for TrueType
where
    A::PropagateOnContainerMoveAssignment: PropagateMoveAssignmentUnsafe<A>,
{
    unsafe fn move_assign(
        this: LvalueRefUnsafe<CxxVectorUnsafe<T, A>>,
        src: RvalueRefUnsafe<CxxVectorUnsafe<T, A>>,
    ) {
        unsafe { CxxVectorUnsafe::steal::<A::PropagateOnContainerMoveAssignment>(this, src) }
    }
}

impl<
    T: Cpp17ErasableUnsafe<A>
        + ZeroInitializationUnsafe
        + MoveAssignableUnsafe
        + Cpp17MoveInsertableUnsafe<A>,
    A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize> + Cpp17EqualityComparableUnsafe,
> MoveAssignStorageUnsafe<T, A> for FalseType
{
    unsafe fn move_assign(
        this: LvalueRefUnsafe<CxxVectorUnsafe<T, A>>,
        src: RvalueRefUnsafe<CxxVectorUnsafe<T, A>>,
    ) {
        let (this, src) = (this.as_ptr(), src.as_ptr());
        unsafe {
            if A::is_equal(
                LvalueRefUnsafe::bind(&raw const (*this).alloc),
                LvalueRefUnsafe::bind(&raw const (*src).alloc),
            ) {
                CxxVectorUnsafe::<T, A>::steal::<FalseType>(
                    LvalueRefUnsafe::bind(this),
                    RvalueRefUnsafe::bind(src),
                );
            } else {
                CxxVectorUnsafe::<T, A>::move_elements(
                    LvalueRefUnsafe::bind(this),
                    RvalueRefUnsafe::bind(src),
                );
            }
        }
    }
}

// [container.reqmts]/64.1: a = t frees the storage of a with its allocator and
// copies the allocator of t into a if propagate_on_container_copy_assignment
// is true.
impl<
    T: Cpp17CopyInsertableUnsafe<A> + Cpp17ErasableUnsafe<A> + ZeroInitializationUnsafe,
    A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize>,
> CopyAssignableUnsafe for CxxVectorUnsafe<T, A>
where
    Disjunction<A::PropagateOnContainerMoveAssignment, A::IsAlwaysEqual>:
        MoveAssignStorageUnsafe<T, A>,
    A::PropagateOnContainerCopyAssignment: PropagateCopyAssignmentUnsafe<A>,
{
    unsafe fn copy_assign(
        this: LvalueRefUnsafe<Self>,
        src: LvalueRefUnsafe<Const<Self>>,
    ) -> LvalueRefUnsafe<Self> {
        let src = src.as_const_ptr();
        if std::ptr::eq(this.as_ptr(), src) {
            return this;
        }
        unsafe {
            let alloc = &raw mut (*this.as_ptr()).alloc;
            let (old, old_len, old_cap) = Self::take(LvalueRefUnsafe::bind(this.as_ptr()));
            destroy_range_unsafe(alloc, old, old_len);
            deallocate_with_unsafe(alloc, old, old_cap);
            <A::PropagateOnContainerCopyAssignment as PropagateCopyAssignmentUnsafe<A>>::propagate(
                LvalueRefUnsafe::bind(alloc),
                LvalueRefUnsafe::bind(&raw const (*src).alloc),
            );
            let (start, len) = Self::copied(alloc, LvalueRefUnsafe::bind(src));
            Self::set(LvalueRefUnsafe::bind(this.as_ptr()), start, len, len);
        }
        this
    }
}

// [container.reqmts]/64.3, /65: swap exchanges the allocators too if
// propagate_on_container_swap is true.
impl<T, A: AllocatorTraitsUnsafe> SwappableUnsafe for CxxVectorUnsafe<T, A>
where
    A::PropagateOnContainerSwap: PropagateSwapUnsafe<A>,
{
    unsafe fn swap(this: LvalueRefUnsafe<Self>, other: LvalueRefUnsafe<Self>) {
        unsafe {
            let this = this.as_ptr();
            let other = other.as_ptr();
            let (a, a_len, a_cap) = Self::take(LvalueRefUnsafe::bind(this));
            let (b, b_len, b_cap) = Self::take(LvalueRefUnsafe::bind(other));
            Self::set(LvalueRefUnsafe::bind(this), b, b_len, b_cap);
            Self::set(LvalueRefUnsafe::bind(other), a, a_len, a_cap);
            <A::PropagateOnContainerSwap as PropagateSwapUnsafe<A>>::propagate(
                LvalueRefUnsafe::bind(&raw mut (*this).alloc),
                LvalueRefUnsafe::bind(&raw mut (*other).alloc),
            );
        }
    }
}

crate::operators_unsafe!(
    <T: Cpp17EqualityComparableUnsafe, A: ZeroInitializationUnsafe + 'static> CxxVectorUnsafe<T, A>,
    is_equal = |a, b| unsafe {
        let (x, m, y, n) = ((*a).start, (*a).len, (*b).start, (*b).len);
        m == n
            && (0..m).all(|i| {
                T::is_equal(
                    LvalueRefUnsafe::bind(x.add(i)),
                    LvalueRefUnsafe::bind(y.add(i)),
                )
            })
    },
    is_not_equal = |a, b| unsafe {
        !Self::is_equal(LvalueRefUnsafe::bind(a.cast_mut()), LvalueRefUnsafe::bind(b.cast_mut()))
    },
);

crate::operators_unsafe!(
    <T: LessThanComparableUnsafe, A: ZeroInitializationUnsafe + 'static> CxxVectorUnsafe<T, A>,
    is_less = |a, b| unsafe {
        let (x, m, y, n) = ((*a).start, (*a).len, (*b).start, (*b).len);
        for i in 0..m.min(n) {
            if T::is_less(
                LvalueRefUnsafe::bind(x.add(i)),
                LvalueRefUnsafe::bind(y.add(i)),
            ) {
                return true;
            }
            if T::is_less(
                LvalueRefUnsafe::bind(y.add(i)),
                LvalueRefUnsafe::bind(x.add(i)),
            ) {
                return false;
            }
        }
        m < n
    },
    is_greater = |a, b| unsafe {
        Self::is_less(LvalueRefUnsafe::bind(b), LvalueRefUnsafe::bind(a))
    },
    is_less_equal = |a, b| unsafe {
        !Self::is_less(LvalueRefUnsafe::bind(b), LvalueRefUnsafe::bind(a))
    },
    is_greater_equal = |a, b| unsafe {
        !Self::is_less(LvalueRefUnsafe::bind(a), LvalueRefUnsafe::bind(b))
    },
);

impl<T: IsThreeWayComparable, A> CxxVectorUnsafe<T, A>
where
    T::Type: SynthThreeWayUnsafe<T>,
{
    /// # Safety
    /// `a` and `b` must refer to live vectors.
    pub unsafe fn compare_three_way(
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) -> SynthThreeWayResultUnsafe<T> {
        unsafe {
            let (a, b) = (a.as_const_ptr(), b.as_const_ptr());
            let (x, m, y, n) = ((*a).start, (*a).len, (*b).start, (*b).len);
            for i in 0..m.min(n) {
                let order = synth_three_way_unsafe::<T>(
                    LvalueRefUnsafe::bind(x.add(i)),
                    LvalueRefUnsafe::bind(y.add(i)),
                );
                if is_neq(order) {
                    return order;
                }
            }
            StrongOrdering::from(m.cmp(&n)).into()
        }
    }
}

impl<T, A: ZeroInitializationUnsafe + 'static> ThreeWayComparableUnsafe for CxxVectorUnsafe<T, A>
where
    T: Cpp17EqualityComparableUnsafe + LessThanComparableUnsafe + IsThreeWayComparable,
    T::Type: SynthThreeWayUnsafe<T>,
{
    type Category = SynthThreeWayResultUnsafe<T>;

    unsafe fn three_way(
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) -> Self::Category {
        unsafe { Self::compare_three_way(a, b) }
    }
}

impl<T, A> CppRange for CxxVectorUnsafe<T, A> {
    type Iter = RandomAccessIteratorUnsafe<T>;
    fn begin(&self) -> Self::Iter {
        RandomAccessIteratorUnsafe::Vec(self.start)
    }
    fn end(&self) -> Self::Iter {
        RandomAccessIteratorUnsafe::Vec(self.start.wrapping_add(self.len))
    }
}

impl<T: 'static, A: 'static> FnPtrArg for CxxVectorUnsafe<T, A> {
    #[inline]
    fn to_repr(self) -> ArgRepr {
        ArgRepr::Record(Box::new(self))
    }
    fn from_repr(r: ArgRepr) -> Self {
        record_from_repr(r)
    }
}

impl<T, A> CxxVectorUnsafe<T, A> {
    unsafe fn set(this: LvalueRefUnsafe<Self>, start: *mut T, len: usize, cap: usize) {
        let this = this.as_ptr();
        unsafe {
            (*this).start = start;
            (*this).len = len;
            (*this).cap = cap;
        }
    }

    // The storage of the vector that this points to, which is left empty.
    unsafe fn take(this: LvalueRefUnsafe<Self>) -> (*mut T, usize, usize) {
        let this = this.as_ptr();
        unsafe {
            let raw = ((*this).start, (*this).len, (*this).cap);
            Self::set(LvalueRefUnsafe::bind(this), std::ptr::null_mut(), 0, 0);
            raw
        }
    }

    unsafe fn position(
        this: LvalueRefUnsafe<Const<Self>>,
        pos: &RandomAccessIteratorUnsafe<T>,
    ) -> usize {
        let this = this.as_const_ptr();
        let RandomAccessIteratorUnsafe::Vec(p) = pos;
        let start = unsafe { (*this).start };
        p.addr().wrapping_sub(start.addr()) / std::mem::size_of::<T>().max(1)
    }
}

impl<
    T: Cpp17ErasableUnsafe<A> + ZeroInitializationUnsafe,
    A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize>,
> CxxVectorUnsafe<T, A>
{
    /// # Safety
    /// `this` and `src` refer to live vectors.
    unsafe fn steal<P: PropagateMoveAssignmentUnsafe<A>>(
        this: LvalueRefUnsafe<Self>,
        src: RvalueRefUnsafe<Self>,
    ) {
        let (this, src) = (this.as_ptr(), src.as_ptr());
        unsafe {
            let alloc = &raw mut (*this).alloc;
            let (start, len, cap) = Self::take(LvalueRefUnsafe::bind(src));
            let (old, old_len, old_cap) = Self::take(LvalueRefUnsafe::bind(this));
            destroy_range_unsafe(alloc, old, old_len);
            deallocate_with_unsafe(alloc, old, old_cap);
            P::propagate(
                LvalueRefUnsafe::bind(alloc),
                RvalueRefUnsafe::bind(&raw mut (*src).alloc),
            );
            Self::set(LvalueRefUnsafe::bind(this), start, len, cap);
        }
    }

    /// # Safety
    /// `this` and `src` refer to distinct live vectors.
    unsafe fn move_elements(this: LvalueRefUnsafe<Self>, src: RvalueRefUnsafe<Self>)
    where
        T: MoveAssignableUnsafe + Cpp17MoveInsertableUnsafe<A>,
    {
        let (this, src) = (this.as_ptr(), src.as_ptr());
        unsafe {
            let alloc = &raw mut (*this).alloc;
            let (from, n) = ((*src).start, (*src).len);
            let (start, len) = ((*this).start, (*this).len);
            for i in 0..len.min(n) {
                T::move_assign(
                    LvalueRefUnsafe::bind(start.add(i)),
                    RvalueRefUnsafe::bind(from.add(i)),
                );
            }
            if n <= len {
                Self::truncate(LvalueRefUnsafe::bind(this), n);
                return;
            }
            let mut k = len;
            Self::insert_with(LvalueRefUnsafe::bind(this), len, n - len, |dst| {
                move_insert_at_unsafe(alloc, dst, RvalueRefUnsafe::<T>::bind(from.add(k)));
                k += 1;
            });
        }
    }
}

impl<T: ZeroInitializationUnsafe, A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize>>
    CxxVectorUnsafe<T, A>
{
    /// # Safety
    /// `this` points to a vector whose allocator is live, and `args` returns
    /// arguments that refer to live objects.
    unsafe fn construct_n(
        this: *mut Self,
        n: usize,
        mut construct: impl FnMut(*mut A, *mut T, usize),
    ) {
        unsafe {
            let alloc = &raw mut (*this).alloc;
            let start = allocate_with_unsafe(alloc, n);
            for i in 0..n {
                prepare_unsafe(start.add(i));
                construct(alloc, start.add(i), i);
            }
            Self::set(LvalueRefUnsafe::bind(this), start, n, n);
        }
    }
}

impl<
    T: Cpp17CopyInsertableUnsafe<A> + ZeroInitializationUnsafe,
    A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize>,
> CxxVectorUnsafe<T, A>
{
    // A copy of the elements of src, in storage from alloc.
    unsafe fn copied(alloc: *mut A, src: LvalueRefUnsafe<Const<Self>>) -> (*mut T, usize) {
        let src = src.as_const_ptr();
        unsafe {
            let (from, len) = ((*src).start, (*src).len);
            let start = allocate_with_unsafe(alloc, len);
            for i in 0..len {
                prepare_unsafe(start.add(i));
                copy_insert_at_unsafe(
                    alloc,
                    start.add(i),
                    LvalueRefUnsafe::<Const<T>>::bind(from.add(i)),
                );
            }
            (start, len)
        }
    }
}

impl<
    T: Cpp17ErasableUnsafe<A> + ZeroInitializationUnsafe,
    A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize>,
> CxxVectorUnsafe<T, A>
{
    unsafe fn truncate(this: LvalueRefUnsafe<Self>, n: usize) {
        let this = this.as_ptr();
        unsafe {
            destroy_range_unsafe(
                &raw mut (*this).alloc,
                (*this).start.add(n),
                (*this).len - n,
            );
            (*this).len = n;
        }
    }

    unsafe fn reallocate(this: LvalueRefUnsafe<Self>, new_cap: usize)
    where
        T: Cpp17MoveInsertableUnsafe<A>,
    {
        let this = this.as_ptr();
        unsafe {
            let alloc = &raw mut (*this).alloc;
            let (start, len, cap) = ((*this).start, (*this).len, (*this).cap);
            let new_start = allocate_with_unsafe(alloc, new_cap);
            relocate_unsafe(alloc, start, new_start, len);
            deallocate_with_unsafe(alloc, start, cap);
            Self::set(LvalueRefUnsafe::bind(this), new_start, len, new_cap);
        }
    }

    unsafe fn insert_one(
        this: LvalueRefUnsafe<Self>,
        pos: ParameterObjectUnsafe<RandomAccessIteratorUnsafe<T>>,
        construct: impl FnOnce(*mut A, *mut T),
    ) -> RandomAccessIteratorUnsafe<T>
    where
        T: MoveAssignableUnsafe + Cpp17MoveInsertableUnsafe<A>,
    {
        let this = this.as_ptr();
        unsafe {
            let p = Self::position(LvalueRefUnsafe::bind(this), &*pos.as_ptr());
            let alloc = &raw mut (*this).alloc;
            let mut construct = Some(construct);
            Self::insert_with(LvalueRefUnsafe::bind(this), p, 1, |dst| {
                (construct.take().unwrap())(alloc, dst)
            });
            RandomAccessIteratorUnsafe::Vec((*this).start.add(p))
        }
    }

    // [vector.capacity]/18: appends sz - size() copies of c to the sequence.
    unsafe fn append_with(this: LvalueRefUnsafe<Self>, n: usize, mut construct: impl FnMut(*mut T))
    where
        T: Cpp17MoveInsertableUnsafe<A>,
    {
        let this = this.as_ptr();
        unsafe {
            let alloc = &raw mut (*this).alloc;
            let (start, len, cap) = ((*this).start, (*this).len, (*this).cap);
            if len + n <= cap {
                for k in 0..n {
                    prepare_unsafe(start.add(len + k));
                    construct(start.add(len + k));
                }
                (*this).len = len + n;
            } else {
                let new_cap = grown_capacity(len, n);
                let new_start = allocate_with_unsafe(alloc, new_cap);
                for k in 0..n {
                    prepare_unsafe(new_start.add(len + k));
                    construct(new_start.add(len + k));
                }
                relocate_unsafe(alloc, start, new_start, len);
                deallocate_with_unsafe(alloc, start, cap);
                Self::set(LvalueRefUnsafe::bind(this), new_start, len + n, new_cap);
            }
        }
    }

    // [sequence.reqmts]/34: inserts n copies of t before p.
    unsafe fn insert_with(
        this: LvalueRefUnsafe<Self>,
        pos: usize,
        n: usize,
        mut construct: impl FnMut(*mut T),
    ) where
        T: MoveAssignableUnsafe + Cpp17MoveInsertableUnsafe<A>,
    {
        let this = this.as_ptr();
        if n == 0 {
            return;
        }
        unsafe {
            let alloc = &raw mut (*this).alloc;
            let (start, len, cap) = ((*this).start, (*this).len, (*this).cap);
            if pos == len {
                Self::append_with(LvalueRefUnsafe::bind(this), n, construct);
                return;
            }
            let tmp = allocate_with_unsafe(alloc, n);
            for k in 0..n {
                prepare_unsafe(tmp.add(k));
                construct(tmp.add(k));
            }
            if len + n > cap {
                let new_cap = grown_capacity(len, n);
                let new_start = allocate_with_unsafe(alloc, new_cap);
                relocate_unsafe(alloc, start, new_start, pos);
                relocate_unsafe(alloc, tmp, new_start.add(pos), n);
                relocate_unsafe(
                    alloc,
                    start.wrapping_add(pos),
                    new_start.add(pos + n),
                    len - pos,
                );
                deallocate_with_unsafe(alloc, start, cap);
                Self::set(LvalueRefUnsafe::bind(this), new_start, len + n, new_cap);
            } else {
                for i in (pos..len).rev() {
                    let (src, dst) = (start.add(i), start.add(i + n));
                    if i + n >= len {
                        prepare_unsafe(dst);
                        move_insert_at_unsafe(alloc, dst, RvalueRefUnsafe::<T>::bind(src));
                    } else {
                        T::move_assign(LvalueRefUnsafe::bind(dst), RvalueRefUnsafe::bind(src));
                    }
                }
                for k in 0..n {
                    let (src, dst) = (tmp.add(k), start.add(pos + k));
                    if pos + k < len {
                        T::move_assign(LvalueRefUnsafe::bind(dst), RvalueRefUnsafe::bind(src));
                    } else {
                        prepare_unsafe(dst);
                        move_insert_at_unsafe(alloc, dst, RvalueRefUnsafe::<T>::bind(src));
                    }
                }
                destroy_range_unsafe(alloc, tmp, n);
                (*this).len = len + n;
            }
            deallocate_with_unsafe(alloc, tmp, n);
        }
    }
}

pub trait RangeInsertionUnsafe<T, A, I: IndirectionUnsafe, U> {
    /// # Safety
    /// `this` points to a live vector, `pos` is at most its length, and
    /// `[first, last)` is a range of live objects outside of it.
    unsafe fn insert(
        this: LvalueRefUnsafe<CxxVectorUnsafe<T, A>>,
        pos: usize,
        first: ParameterObjectUnsafe<I>,
        last: ParameterObjectUnsafe<I>,
    );
}

impl<
    T: Cpp17MoveInsertableUnsafe<A>
        + MoveAssignableUnsafe
        + Cpp17ErasableUnsafe<A>
        + ZeroInitializationUnsafe,
    A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize>
        + Cpp17AllocatorConstructUnsafe<T, (<I as IndirectionUnsafe>::IndirectionResult,)>,
    I: CppInputIteratorUnsafe<U>,
    U,
> RangeInsertionUnsafe<T, A, I, U> for InputIteratorTag
{
    unsafe fn insert(
        this: LvalueRefUnsafe<CxxVectorUnsafe<T, A>>,
        pos: usize,
        first: ParameterObjectUnsafe<I>,
        last: ParameterObjectUnsafe<I>,
    ) {
        let this = this.as_ptr();
        unsafe {
            let old_len = (*this).len;
            let alloc = &raw mut (*this).alloc;
            let it = first.as_ptr();
            let last = last.as_ptr();
            while <I as NotEqualComparableUnsafe>::is_not_equal(
                LvalueRefUnsafe::bind(it),
                LvalueRefUnsafe::bind(last),
            ) {
                let mut from = Some(IndirectionUnsafe::indirection(
                    LvalueRefUnsafe::<Const<I>>::bind(it),
                ));
                CxxVectorUnsafe::<T, A>::append_with(LvalueRefUnsafe::bind(this), 1, |dst| {
                    construct_at_unsafe(alloc, dst, (from.take().unwrap(),))
                });
                PrefixIncrementUnsafe::prefix_increment(LvalueRefUnsafe::<I>::bind(it));
            }
            let n = (*this).len - old_len;
            if pos == old_len || n == 0 {
                return;
            }
            let tmp = allocate_with_unsafe(alloc, n);
            relocate_unsafe(alloc, (*this).start.add(old_len), tmp, n);
            (*this).len = old_len;
            let mut k = 0;
            CxxVectorUnsafe::<T, A>::insert_with(LvalueRefUnsafe::bind(this), pos, n, |dst| {
                move_insert_at_unsafe(alloc, dst, RvalueRefUnsafe::<T>::bind(tmp.add(k)));
                k += 1;
            });
            destroy_range_unsafe(alloc, tmp, n);
            deallocate_with_unsafe(alloc, tmp, n);
        }
    }
}

impl<
    C: ForwardIteratorCategory,
    T: Cpp17MoveInsertableUnsafe<A>
        + MoveAssignableUnsafe
        + Cpp17ErasableUnsafe<A>
        + ZeroInitializationUnsafe,
    A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize>
        + Cpp17AllocatorConstructUnsafe<T, (<I as IndirectionUnsafe>::IndirectionResult,)>,
    I: CppInputIteratorUnsafe<U>,
    U,
> RangeInsertionUnsafe<T, A, I, U> for C
{
    unsafe fn insert(
        this: LvalueRefUnsafe<CxxVectorUnsafe<T, A>>,
        pos: usize,
        first: ParameterObjectUnsafe<I>,
        last: ParameterObjectUnsafe<I>,
    ) {
        unsafe {
            let it = first.as_ptr();
            let last = last.as_ptr();
            let mut from = Vec::new();
            while <I as NotEqualComparableUnsafe>::is_not_equal(
                LvalueRefUnsafe::bind(it),
                LvalueRefUnsafe::bind(last),
            ) {
                from.push(IndirectionUnsafe::indirection(
                    LvalueRefUnsafe::<Const<I>>::bind(it),
                ));
                PrefixIncrementUnsafe::prefix_increment(LvalueRefUnsafe::<I>::bind(it));
            }
            let mut from = from.into_iter();
            let this = this.as_ptr();
            let alloc = &raw mut (*this).alloc;
            CxxVectorUnsafe::<T, A>::insert_with(
                LvalueRefUnsafe::bind(this),
                pos,
                from.len(),
                |dst| construct_at_unsafe(alloc, dst, (from.next().unwrap(),)),
            );
        }
    }
}

pub trait RangeAssignmentUnsafe<T, A, I: IndirectionUnsafe, U> {
    /// # Safety
    /// `this` points to a live vector, and `[first, last)` is a range of
    /// live objects outside of it.
    unsafe fn assign(
        this: LvalueRefUnsafe<CxxVectorUnsafe<T, A>>,
        first: ParameterObjectUnsafe<I>,
        last: ParameterObjectUnsafe<I>,
    );
}

impl<
    T: AssignableFromUnsafe<<I as IndirectionUnsafe>::IndirectionResult>
        + Cpp17MoveInsertableUnsafe<A>
        + Cpp17ErasableUnsafe<A>
        + ZeroInitializationUnsafe,
    A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize>
        + Cpp17AllocatorConstructUnsafe<T, (<I as IndirectionUnsafe>::IndirectionResult,)>,
    I: CppInputIteratorUnsafe<U>,
    U,
> RangeAssignmentUnsafe<T, A, I, U> for InputIteratorTag
{
    unsafe fn assign(
        this: LvalueRefUnsafe<CxxVectorUnsafe<T, A>>,
        first: ParameterObjectUnsafe<I>,
        last: ParameterObjectUnsafe<I>,
    ) {
        let this = this.as_ptr();
        unsafe {
            let alloc = &raw mut (*this).alloc;
            let (start, len) = ((*this).start, (*this).len);
            let it = first.as_ptr();
            let last = last.as_ptr();
            let mut n = 0;
            while <I as NotEqualComparableUnsafe>::is_not_equal(
                LvalueRefUnsafe::bind(it),
                LvalueRefUnsafe::bind(last),
            ) {
                let from = IndirectionUnsafe::indirection(LvalueRefUnsafe::<Const<I>>::bind(it));
                if n < len {
                    <T as AssignableFromUnsafe<<I as IndirectionUnsafe>::IndirectionResult>>::assign_from(
                        LvalueRefUnsafe::bind(start.add(n)),
                        from,
                    );
                } else {
                    let mut from = Some(from);
                    CxxVectorUnsafe::<T, A>::append_with(LvalueRefUnsafe::bind(this), 1, |dst| {
                        construct_at_unsafe(alloc, dst, (from.take().unwrap(),))
                    });
                }
                n += 1;
                PrefixIncrementUnsafe::prefix_increment(LvalueRefUnsafe::<I>::bind(it));
            }
            if n < len {
                CxxVectorUnsafe::<T, A>::truncate(LvalueRefUnsafe::bind(this), n);
            }
        }
    }
}

impl<
    C: ForwardIteratorCategory,
    T: AssignableFromUnsafe<<I as IndirectionUnsafe>::IndirectionResult>
        + Cpp17ErasableUnsafe<A>
        + ZeroInitializationUnsafe,
    A: AllocatorTraitsUnsafe<ValueType = T, SizeType = usize>
        + Cpp17AllocatorConstructUnsafe<T, (<I as IndirectionUnsafe>::IndirectionResult,)>,
    I: CppInputIteratorUnsafe<U>,
    U,
> RangeAssignmentUnsafe<T, A, I, U> for C
{
    unsafe fn assign(
        this: LvalueRefUnsafe<CxxVectorUnsafe<T, A>>,
        first: ParameterObjectUnsafe<I>,
        last: ParameterObjectUnsafe<I>,
    ) {
        unsafe {
            let it = first.as_ptr();
            let last = last.as_ptr();
            let mut from = Vec::new();
            while <I as NotEqualComparableUnsafe>::is_not_equal(
                LvalueRefUnsafe::bind(it),
                LvalueRefUnsafe::bind(last),
            ) {
                from.push(IndirectionUnsafe::indirection(
                    LvalueRefUnsafe::<Const<I>>::bind(it),
                ));
                PrefixIncrementUnsafe::prefix_increment(LvalueRefUnsafe::<I>::bind(it));
            }
            let mut from = from.into_iter();
            CxxVectorUnsafe::<T, A>::assign_n(
                this,
                from.len(),
                |_| from.next().unwrap(),
                |dst, from| {
                    <T as AssignableFromUnsafe<<I as IndirectionUnsafe>::IndirectionResult>>::assign_from(
                        LvalueRefUnsafe::bind(dst),
                        from,
                    );
                },
                |alloc, dst, from| construct_at_unsafe(alloc, dst, (from,)),
            );
        }
    }
}

/// # Safety
/// `start` points to `len` objects.
unsafe fn checked_element_unsafe<T>(start: *mut T, len: usize, n: usize) -> *mut T {
    if n >= len {
        panic!("out of bounds access")
    }
    unsafe { start.add(n) }
}

// Storage for n objects from the allocator that alloc points to; null if n is
// 0.
/// # Safety
/// `alloc` points to a live allocator.
unsafe fn allocate_with_unsafe<A: AllocatorTraitsUnsafe<SizeType = usize>>(
    alloc: *mut A,
    n: usize,
) -> *mut A::ValueType {
    if n == 0 {
        return std::ptr::null_mut();
    }
    unsafe { A::allocate(LvalueRefUnsafe::bind(alloc), n) }
}

// Frees the storage for n objects at start, which allocate_with_unsafe(alloc,
// n) returned.
/// # Safety
/// `alloc` points to a live allocator, and none of the objects is alive.
unsafe fn deallocate_with_unsafe<A: AllocatorTraitsUnsafe<SizeType = usize>>(
    alloc: *mut A,
    start: *mut A::ValueType,
    n: usize,
) {
    if !start.is_null() {
        unsafe { A::deallocate(LvalueRefUnsafe::bind(alloc), start, n) }
    }
}

// Makes the uninitialized storage that p points to hold a zero-initialized
// object, which a constructor overwrites.
/// # Safety
/// `p` points to uninitialized storage.
unsafe fn prepare_unsafe<T: ZeroInitializationUnsafe>(p: *mut T) {
    unsafe { p.write(T::zero_init()) }
}

/// # Safety
/// `alloc` points to a live allocator, `p` to storage for an object, and
/// `args` refer to live objects.
unsafe fn construct_at_unsafe<
    T,
    A: AllocatorTraitsUnsafe + Cpp17AllocatorConstructUnsafe<T, Args>,
    Args,
>(
    alloc: *mut A,
    p: *mut T,
    args: Args,
) {
    unsafe { <A as AllocatorTraitsUnsafe>::construct(LvalueRefUnsafe::bind(alloc), p, args) }
}

/// # Safety
/// `alloc` points to a live allocator, and `p` to storage for an object.
unsafe fn default_insert_at_unsafe<T: Cpp17DefaultInsertableUnsafe<A>, A: AllocatorTraitsUnsafe>(
    alloc: *mut A,
    p: *mut T,
) {
    unsafe { T::default_insert(LvalueRefUnsafe::bind(alloc), p) }
}

/// # Safety
/// `alloc` points to a live allocator, `p` to storage for an object, and
/// `rv` refers to a live object.
unsafe fn move_insert_at_unsafe<T: Cpp17MoveInsertableUnsafe<A>, A: AllocatorTraitsUnsafe>(
    alloc: *mut A,
    p: *mut T,
    rv: RvalueRefUnsafe<T>,
) {
    unsafe { T::move_insert(LvalueRefUnsafe::bind(alloc), p, rv) }
}

/// # Safety
/// `alloc` points to a live allocator, `p` to storage for an object, and
/// `rv` refers to a live object.
unsafe fn move_if_noexcept_insert_at_unsafe<
    T: Cpp17MoveInsertableUnsafe<A>,
    A: AllocatorTraitsUnsafe,
>(
    alloc: *mut A,
    p: *mut T,
    rv: MoveIfNoexceptTypeUnsafe<T>,
) {
    unsafe { T::move_if_noexcept_insert(LvalueRefUnsafe::bind(alloc), p, rv) }
}

/// # Safety
/// `alloc` points to a live allocator, `p` to storage for an object, and
/// `v` refers to a live object.
unsafe fn copy_insert_at_unsafe<T: Cpp17CopyInsertableUnsafe<A>, A: AllocatorTraitsUnsafe>(
    alloc: *mut A,
    p: *mut T,
    v: LvalueRefUnsafe<Const<T>>,
) {
    unsafe { T::copy_insert(LvalueRefUnsafe::bind(alloc), p, v) }
}

/// # Safety
/// `alloc` points to a live allocator, `p` to storage for an object, and
/// `args` refer to live objects.
unsafe fn emplace_at_unsafe<
    O,
    T: Cpp17EmplaceConstructibleUnsafe<A, Args, O>,
    A: AllocatorTraitsUnsafe,
    Args,
>(
    alloc: *mut A,
    p: *mut T,
    args: Args,
) {
    unsafe {
        <T as Cpp17EmplaceConstructibleUnsafe<A, Args, O>>::emplace_construct(
            LvalueRefUnsafe::bind(alloc),
            p,
            args,
        )
    }
}

/// # Safety
/// `alloc` points to a live allocator, and `p` to a live object, whose
/// storage is left uninitialized.
unsafe fn destroy_at_unsafe<T: Cpp17ErasableUnsafe<A>, A: AllocatorTraitsUnsafe>(
    alloc: *mut A,
    p: *mut T,
) {
    unsafe {
        <T as Cpp17ErasableUnsafe<A>>::erase(LvalueRefUnsafe::bind(alloc), p);
        std::ptr::drop_in_place(p);
    }
}

/// # Safety
/// `alloc` points to a live allocator, and `start` to `n` live objects, or
/// `n` is 0.
unsafe fn destroy_range_unsafe<T: Cpp17ErasableUnsafe<A>, A: AllocatorTraitsUnsafe>(
    alloc: *mut A,
    start: *mut T,
    n: usize,
) {
    for i in 0..n {
        unsafe { destroy_at_unsafe(alloc, start.add(i)) };
    }
}

/// # Safety
/// `alloc` points to a live allocator, `from` to `n` live objects, and `to`
/// to storage for `n` objects.
unsafe fn relocate_unsafe<
    T: Cpp17MoveInsertableUnsafe<A> + Cpp17ErasableUnsafe<A> + ZeroInitializationUnsafe,
    A: AllocatorTraitsUnsafe,
>(
    alloc: *mut A,
    from: *mut T,
    to: *mut T,
    n: usize,
) {
    for i in 0..n {
        unsafe {
            prepare_unsafe(to.add(i));
            move_if_noexcept_insert_at_unsafe(
                alloc,
                to.add(i),
                move_if_noexcept_unsafe(from.add(i).bind_lvalue()),
            );
            destroy_at_unsafe(alloc, from.add(i));
        }
    }
}

crate::impl_move_by_take!(unsafe: <T> Vec<T>);

// TODO: destroy the elements; this destructor does nothing.
impl<T> crate::DestructibleUnsafe for Vec<T> {
    unsafe fn destroy(_this: LvalueRefUnsafe<Self>) {}
}

unsafe fn copied_elems_unsafe<T: CopyConstructibleUnsafe>(src: *const Vec<T>) -> Vec<T> {
    unsafe {
        (*src)
            .iter()
            .map(|elem| copy_constructed_unsafe(elem))
            .collect()
    }
}

impl<T: CopyConstructibleUnsafe> ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for Vec<T> {
    unsafe fn construct(this: *mut Self, (src,): (LvalueRefUnsafe<Const<Self>>,)) {
        let src = src.as_const_ptr();
        unsafe { std::ptr::write(this, copied_elems_unsafe(src)) }
    }
}

impl<T: CopyConstructibleUnsafe> CopyAssignableUnsafe for Vec<T> {
    unsafe fn copy_assign(
        this: LvalueRefUnsafe<Self>,
        src: LvalueRefUnsafe<Const<Self>>,
    ) -> LvalueRefUnsafe<Self> {
        let src = src.as_const_ptr();
        unsafe { *this.as_ptr() = copied_elems_unsafe(src) };
        this
    }
}

pub struct VectorBoolReferenceUnsafe {
    element: *mut bool,
}

impl VectorBoolReferenceUnsafe {
    pub fn new(element: *mut bool) -> Self {
        Self { element }
    }

    /// # Safety
    /// `this` refers to a live object, whose element is alive.
    pub unsafe fn operator_bool(this: LvalueRefUnsafe<Const<Self>>) -> bool {
        unsafe { (*this.as_const_ptr()).element.read() }
    }

    /// # Safety
    /// `this` refers to a live object, whose element is alive.
    pub unsafe fn assign(this: LvalueRefUnsafe<Self>, value: bool) -> LvalueRefUnsafe<Self> {
        unsafe { (*this.as_ptr()).element.write(value) };
        this
    }

    /// # Safety
    /// `this` refers to a live object, whose element is alive.
    pub unsafe fn assign_const(
        this: LvalueRefUnsafe<Const<Self>>,
        value: bool,
    ) -> LvalueRefUnsafe<Const<Self>> {
        unsafe { (*this.as_const_ptr()).element.write(value) };
        this
    }

    /// # Safety
    /// `this` refers to a live object, whose element is alive.
    pub unsafe fn flip(this: LvalueRefUnsafe<Self>) {
        unsafe {
            let element = (*this.as_ptr()).element;
            element.write(!element.read());
        }
    }
}

impl Default for VectorBoolReferenceUnsafe {
    fn default() -> Self {
        Self::new(std::ptr::null_mut())
    }
}

impl ZeroInitializationUnsafe for VectorBoolReferenceUnsafe {
    unsafe fn zero_init() -> Self {
        Self::default()
    }
}

impl ByteRepr for VectorBoolReferenceUnsafe {}

impl ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for VectorBoolReferenceUnsafe {
    unsafe fn construct(this: *mut Self, (src,): (LvalueRefUnsafe<Const<Self>>,)) {
        unsafe { this.write(Self::new((*src.as_const_ptr()).element)) }
    }
}

impl ConstructorUnsafe<(RvalueRefUnsafe<Self>,)> for VectorBoolReferenceUnsafe {
    unsafe fn construct(this: *mut Self, (src,): (RvalueRefUnsafe<Self>,)) {
        unsafe { this.write(Self::new((*src.as_ptr()).element)) }
    }
}

impl CopyAssignableUnsafe for VectorBoolReferenceUnsafe {
    unsafe fn copy_assign(
        this: LvalueRefUnsafe<Self>,
        src: LvalueRefUnsafe<Const<Self>>,
    ) -> LvalueRefUnsafe<Self> {
        unsafe { Self::assign(this, Self::operator_bool(src)) }
    }
}

impl MoveAssignableUnsafe for VectorBoolReferenceUnsafe {
    unsafe fn move_assign(
        this: LvalueRefUnsafe<Self>,
        src: RvalueRefUnsafe<Self>,
    ) -> LvalueRefUnsafe<Self> {
        unsafe { Self::assign(this, (*src.as_ptr()).element.read()) }
    }
}

impl DestructibleUnsafe for VectorBoolReferenceUnsafe {
    unsafe fn destroy(_this: LvalueRefUnsafe<Self>) {}
}

pub struct VectorBoolIteratorUnsafe<R> {
    element: *mut bool,
    reference: PhantomData<R>,
}

impl<R> VectorBoolIteratorUnsafe<R> {
    fn new(element: *mut bool) -> Self {
        Self {
            element,
            reference: PhantomData,
        }
    }

    pub fn from_vector_iterator(it: RandomAccessIteratorUnsafe<bool>) -> Self {
        let RandomAccessIteratorUnsafe::Vec(element) = it;
        Self::new(element)
    }
}

impl<R> Default for VectorBoolIteratorUnsafe<R> {
    fn default() -> Self {
        Self::new(std::ptr::null_mut())
    }
}

impl<R> ZeroInitializationUnsafe for VectorBoolIteratorUnsafe<R> {
    unsafe fn zero_init() -> Self {
        Self::default()
    }
}

impl<R: 'static> ByteRepr for VectorBoolIteratorUnsafe<R> {}

impl<R: 'static> ConstructorUnsafe<()> for VectorBoolIteratorUnsafe<R> {
    unsafe fn construct(this: *mut Self, _: ()) {
        unsafe { this.write(Self::default()) }
    }
}

impl
    ConstructorUnsafe<
        (LvalueRefUnsafe<Const<VectorBoolIteratorUnsafe<VectorBoolReferenceUnsafe>>>,),
    > for VectorBoolIteratorUnsafe<bool>
{
    unsafe fn construct(
        this: *mut Self,
        (src,): (LvalueRefUnsafe<Const<VectorBoolIteratorUnsafe<VectorBoolReferenceUnsafe>>>,),
    ) {
        unsafe { this.write(Self::new((*src.as_const_ptr()).element)) }
    }
}

impl<R> IteratorTraits for VectorBoolIteratorUnsafe<R> {
    type DifferenceType = isize;
    type ValueType = bool;
    type Pointer = *mut R;
    type Reference = R;
    type IteratorCategory = InputIteratorTag;
}

iterator_copy_move_unsafe!(VectorBoolIteratorUnsafe<T>, |it| {
    VectorBoolIteratorUnsafe::new(it.element)
});

step_operators_unsafe!(increment VectorBoolIteratorUnsafe<T>, |it| it.element = it.element.wrapping_add(1));

crate::operators_unsafe!(
    VectorBoolIteratorUnsafe<VectorBoolReferenceUnsafe>,
    indirection = |this| -> VectorBoolReferenceUnsafe {
        unsafe { VectorBoolReferenceUnsafe::new((*this).element) }
    },
);

crate::operators_unsafe!(
    VectorBoolIteratorUnsafe<bool>,
    indirection = |this| -> bool { unsafe { (*this).element.read() } },
);

crate::operators_unsafe!(
    <R: 'static, S: 'static> VectorBoolIteratorUnsafe<R>,
    VectorBoolIteratorUnsafe<S>,
    is_equal = |this, rhs| unsafe { (*this).element == (*rhs).element },
    is_not_equal = |this, rhs| unsafe { (*this).element != (*rhs).element },
);
