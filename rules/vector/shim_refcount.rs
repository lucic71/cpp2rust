// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![forbid(unsafe_code)]

use crate::{
    AllocatorTraits, ArgRepr, AsPointer, AssignableFrom, ByteRepr, Const, ConstPtr, ConstructIn,
    Constructor, ConvertibleTo, CopyAssignable, CopyConstructible, Cpp17AllocatorConstruct,
    Cpp17CopyInsertable, Cpp17DefaultInsertable, Cpp17EmplaceConstructible,
    Cpp17EqualityComparable, Cpp17Erasable, Cpp17InsertableFrom, Cpp17MoveInsertable,
    CppInputIterator, CxxAllocator, CxxInitializerList, DefaultConstructible, Destructible,
    Disjunction, FalseType, FnPtrArg, ForwardIteratorCategory, Indirection, InputIteratorTag,
    IsThreeWayComparable, IteratorTraits, LessThanComparable, LocalObject, LvalueRef,
    MoveAssignable, MoveConstructible, MoveIfNoexceptType, NotEqualComparable, ObjectAccess,
    ParameterObject, Predicate, PrefixIncrement, PropagateCopyAssignment, PropagateMoveAssignment,
    PropagateSwap, Ptr, RandomAccessIterator, ReferenceBinding, ReferenceFrom, RvalueRef,
    StrongOrdering, Swappable, SynthThreeWay, SynthThreeWayResult, ThreeWayComparable, TrueType,
    Value, ZeroInitialization, is_neq, move_if_noexcept, record_from_repr, synth_three_way,
};
use std::cell::RefCell;
use std::rc::Rc;

// std::vector<T, A> in the refcount model. The elements are in an array of
// `cap` objects from alloc, of which the first `len` are alive and the others
// are zero initialized.
pub struct CxxVector<T: ByteRepr, A = CxxAllocator<T>> {
    start: Ptr<T>,
    len: usize,
    cap: usize,
    alloc: Value<A>,
}

impl<T: ByteRepr, A: ByteRepr> CxxVector<T, A> {
    pub fn size(&self) -> usize {
        self.len
    }

    pub fn capacity(&self) -> usize {
        self.cap
    }

    pub fn empty(&self) -> bool {
        self.len == 0
    }

    pub fn data(&self) -> Ptr<T> {
        self.start.clone()
    }

    pub fn element(&self, n: usize) -> Ptr<T> {
        self.start.offset(n)
    }

    pub fn at(&self, n: usize) -> Ptr<T> {
        checked_element(&self.start, self.len, n)
    }

    pub fn front(&self) -> Ptr<T> {
        self.start.clone()
    }

    pub fn back(&self) -> Ptr<T> {
        self.start.offset(self.len - 1)
    }

    pub fn begin(&self) -> RandomAccessIterator<T> {
        RandomAccessIterator::Vec(self.start.clone())
    }

    pub fn end(&self) -> RandomAccessIterator<T> {
        RandomAccessIterator::Vec(self.start.offset(self.len))
    }
}

impl<
    T: Cpp17Erasable<A> + ZeroInitialization + ByteRepr,
    A: AllocatorTraits<ValueType = T, SizeType = usize>,
> CxxVector<T, A>
{
    pub fn clear(mut this: impl ObjectAccess<Self>) {
        let alloc = this.with(Self::allocator);
        let (start, len) = this.with(Self::live);
        for i in 0..len {
            destroy_at(alloc.clone(), start.offset(i));
        }
        Self::set_len(&mut this, 0);
    }

    pub fn pop_back(mut this: impl ObjectAccess<Self>) {
        let alloc = this.with(Self::allocator);
        let (start, len) = this.with(Self::live);
        destroy_at(alloc, start.offset(len - 1));
        Self::set_len(&mut this, len - 1);
    }

    pub fn reserve(mut this: impl ObjectAccess<Self>, n: usize)
    where
        T: Cpp17MoveInsertable<A>,
    {
        if n > this.with(Self::capacity) {
            Self::reallocate(&mut this, n);
        }
    }

    pub fn shrink_to_fit(mut this: impl ObjectAccess<Self>)
    where
        T: Cpp17MoveInsertable<A>,
    {
        let (_, len, cap) = this.with(Self::raw);
        if cap > len {
            Self::reallocate(&mut this, len);
        }
    }

    pub fn resize(mut this: impl ObjectAccess<Self>, n: usize)
    where
        T: Cpp17DefaultInsertable<A> + Cpp17MoveInsertable<A>,
    {
        let (_, len, cap) = this.with(Self::raw);
        if n <= len {
            Self::truncate(&mut this, n);
            return;
        }
        if n > cap {
            Self::reallocate(&mut this, grown_capacity(len, n - len));
        }
        let alloc = this.with(Self::allocator);
        let start = this.with(Self::data);
        for i in len..n {
            default_insert_at(alloc.clone(), start.offset(i));
        }
        Self::set_len(&mut this, n);
    }

    pub fn resize_value<S>(mut this: impl ObjectAccess<Self>, n: usize, value: S)
    where
        T: Cpp17CopyInsertable<A> + ReferenceFrom<S>,
    {
        let value = T::reference_from(value);
        let len = this.with(Self::size);
        if n <= len {
            Self::truncate(&mut this, n);
            return;
        }
        let alloc = this.with(Self::allocator);
        Self::append_with(&mut this, n - len, |dst| {
            copy_insert_at(
                alloc.clone(),
                dst,
                LvalueRef::<Const<T>>::bind(value.as_pointer()),
            )
        });
    }

    pub fn push_back<S>(mut this: impl ObjectAccess<Self>, src: S)
    where
        T: Cpp17InsertableFrom<A, S> + Cpp17MoveInsertable<A>,
    {
        Self::emplace_back_with(&mut this, |alloc, p| {
            T::insert_from(LvalueRef::bind(alloc), p, src)
        });
    }

    pub fn emplace_back<O, Args>(mut this: impl ObjectAccess<Self>, args: Args) -> Ptr<T>
    where
        T: Cpp17EmplaceConstructible<A, Args, O> + Cpp17MoveInsertable<A>,
    {
        Self::emplace_back_with(&mut this, |alloc, p| {
            emplace_at::<O, _, _, _>(alloc, p, args)
        })
    }

    fn emplace_back_with(
        this: &mut impl ObjectAccess<Self>,
        construct: impl FnOnce(Ptr<A>, Ptr<T>),
    ) -> Ptr<T>
    where
        T: Cpp17MoveInsertable<A>,
    {
        let alloc = this.with(Self::allocator);
        let (start, len, cap) = this.with(Self::raw);
        if len < cap {
            construct(alloc, start.offset(len));
            Self::set_len(this, len + 1);
            return start.offset(len);
        }
        // The new element is constructed before the others are moved, since
        // its arguments may refer to them.
        let new_cap = grown_capacity(len, 1);
        let new_start = allocate_with(alloc.clone(), new_cap);
        construct(alloc.clone(), new_start.offset(len));
        relocate(alloc.clone(), start.clone(), new_start.clone(), len);
        deallocate_with(alloc, start, cap);
        Self::set(this, new_start.clone(), len + 1, new_cap);
        new_start.offset(len)
    }

    pub fn emplace<O, Args>(
        mut this: impl ObjectAccess<Self>,
        pos: ParameterObject<RandomAccessIterator<T>>,
        args: Args,
    ) -> RandomAccessIterator<T>
    where
        T: Cpp17EmplaceConstructible<A, Args, O> + MoveAssignable + Cpp17MoveInsertable<A>,
    {
        Self::insert_one(&mut this, pos, |alloc, dst| {
            emplace_at::<O, _, _, _>(alloc, dst, args)
        })
    }

    pub fn insert<S>(
        mut this: impl ObjectAccess<Self>,
        pos: ParameterObject<RandomAccessIterator<T>>,
        src: S,
    ) -> RandomAccessIterator<T>
    where
        T: Cpp17InsertableFrom<A, S> + MoveAssignable + Cpp17MoveInsertable<A>,
    {
        Self::insert_one(&mut this, pos, |alloc, dst| {
            T::insert_from(LvalueRef::bind(alloc), dst, src)
        })
    }

    // [vector.cons]/9: the vector that args construct, with the elements of
    // [first, last).
    pub fn construct_range<Args, I: CppInputIterator<U> + IteratorTraits, U: ByteRepr>(
        mut this: impl ObjectAccess<Self>,
        first: ParameterObject<I>,
        last: ParameterObject<I>,
        args: Args,
    ) where
        Self: ConstructIn<Args>,
        I::IteratorCategory: RangeInsertion<T, A, I, U>,
    {
        Self::construct_in(&mut this, args);
        <I::IteratorCategory as RangeInsertion<T, A, I, U>>::insert(&mut this, 0, first, last);
    }

    // Inserts the elements of [first, last), each constructed from the element
    // that the iterator points to.
    pub fn insert_iterators<I: CppInputIterator<U> + IteratorTraits, U: ByteRepr>(
        mut this: impl ObjectAccess<Self>,
        pos: ParameterObject<RandomAccessIterator<T>>,
        first: ParameterObject<I>,
        last: ParameterObject<I>,
    ) -> RandomAccessIterator<T>
    where
        I::IteratorCategory: RangeInsertion<T, A, I, U>,
    {
        let p = pos.as_pointer().with(RandomAccessIterator::index);
        <I::IteratorCategory as RangeInsertion<T, A, I, U>>::insert(&mut this, p, first, last);
        RandomAccessIterator::Vec(this.with(|v| v.element(p)))
    }

    pub fn insert_fill<S>(
        mut this: impl ObjectAccess<Self>,
        pos: ParameterObject<RandomAccessIterator<T>>,
        n: usize,
        value: S,
    ) -> RandomAccessIterator<T>
    where
        T: Cpp17CopyInsertable<A> + ReferenceFrom<S> + MoveAssignable,
    {
        let value = T::reference_from(value);
        let p = pos.as_pointer().with(RandomAccessIterator::index);
        let alloc = this.with(Self::allocator);
        Self::insert_with(&mut this, p, n, |dst| {
            copy_insert_at(
                alloc.clone(),
                dst,
                LvalueRef::<Const<T>>::bind(value.as_pointer()),
            )
        });
        RandomAccessIterator::Vec(this.with(|v| v.element(p)))
    }

    pub fn insert_list(
        mut this: impl ObjectAccess<Self>,
        pos: ParameterObject<RandomAccessIterator<T>>,
        list: ParameterObject<CxxInitializerList<T>>,
    ) -> RandomAccessIterator<T>
    where
        T: Cpp17CopyInsertable<A> + MoveAssignable,
    {
        let p = pos.as_pointer().with(RandomAccessIterator::index);
        let list = list.as_pointer();
        let (from, n) = (
            list.with(CxxInitializerList::begin),
            list.with(CxxInitializerList::size),
        );
        let alloc = this.with(Self::allocator);
        let mut k = 0;
        Self::insert_with(&mut this, p, n, |dst| {
            copy_insert_at(
                alloc.clone(),
                dst,
                LvalueRef::<Const<T>>::bind(from.offset(k)),
            );
            k += 1;
        });
        RandomAccessIterator::Vec(this.with(|v| v.element(p)))
    }

    pub fn erase(
        mut this: impl ObjectAccess<Self>,
        pos: ParameterObject<RandomAccessIterator<T>>,
    ) -> RandomAccessIterator<T>
    where
        T: MoveAssignable,
    {
        let p = pos.as_pointer().with(RandomAccessIterator::index);
        let alloc = this.with(Self::allocator);
        let (start, len) = this.with(Self::live);
        for i in p + 1..len {
            T::move_assign(
                LvalueRef::bind(start.offset(i - 1)),
                RvalueRef::bind(start.offset(i)),
            );
        }
        destroy_at(alloc, start.offset(len - 1));
        Self::set_len(&mut this, len - 1);
        RandomAccessIterator::Vec(start.offset(p))
    }
}

impl<T: ByteRepr, A: ByteRepr> CxxVector<T, A> {
    pub fn get_allocator(&self) -> LvalueRef<Const<A>> {
        LvalueRef::bind(self.alloc.as_pointer())
    }
}

impl<T: ByteRepr, A: AllocatorTraits<SizeType = usize>> CxxVector<T, A> {
    // [container.reqmts]/57
    pub fn max_size(&self) -> usize {
        A::max_size(self.get_allocator()).min(isize::MAX as usize / size_of::<T>().max(1))
    }
}

impl<
    T: Cpp17Erasable<A> + ZeroInitialization + ByteRepr,
    A: AllocatorTraits<ValueType = T, SizeType = usize>,
> CxxVector<T, A>
{
    // [sequence.reqmts]/51-52, [vector.modifiers]/5
    pub fn erase_range(
        mut this: impl ObjectAccess<Self>,
        first: ParameterObject<RandomAccessIterator<T>>,
        last: ParameterObject<RandomAccessIterator<T>>,
    ) -> RandomAccessIterator<T>
    where
        T: MoveAssignable,
    {
        let f = first.as_pointer().with(RandomAccessIterator::index);
        let l = last.as_pointer().with(RandomAccessIterator::index);
        let (start, len) = this.with(Self::live);
        for i in l..len {
            T::move_assign(
                LvalueRef::bind(start.offset(f + i - l)),
                RvalueRef::bind(start.offset(i)),
            );
        }
        Self::truncate(&mut this, len - (l - f));
        RandomAccessIterator::Vec(start.offset(f))
    }

    // [vector.erasure]/1
    pub fn erase_value<U: ReferenceFrom<S>, S>(mut this: impl ObjectAccess<Self>, value: S) -> usize
    where
        T: MoveAssignable + Cpp17EqualityComparable<U>,
    {
        let value = U::reference_from(value);
        let value = value.as_pointer();
        let (start, len) = this.with(Self::live);
        let mut kept = 0;
        for i in 0..len {
            if T::is_equal(
                LvalueRef::bind(start.offset(i)),
                LvalueRef::bind(value.clone()),
            ) {
                continue;
            }
            if kept != i {
                T::move_assign(
                    LvalueRef::bind(start.offset(kept)),
                    RvalueRef::bind(start.offset(i)),
                );
            }
            kept += 1;
        }
        Self::truncate(&mut this, kept);
        len - kept
    }

    // [vector.erasure]/2
    pub fn erase_if<P>(mut this: impl ObjectAccess<Self>, pred: ParameterObject<P>) -> usize
    where
        T: MoveAssignable,
        P: Predicate<LvalueRef<T>>,
    {
        let pred = pred.as_pointer();
        let (start, len) = this.with(Self::live);
        let mut kept = 0;
        for i in 0..len {
            let result: Value<P::InvocableResult> = Rc::new(RefCell::new(P::invoke(
                LvalueRef::bind(pred.clone()),
                (LvalueRef::bind(start.offset(i)),),
            )));
            let value: Value<bool> = Rc::new(RefCell::new(false));
            <P::InvocableResult as ConvertibleTo<bool>>::convert(
                value.as_pointer(),
                RvalueRef::bind(result.as_pointer()),
            );
            if *value.borrow() {
                continue;
            }
            if kept != i {
                T::move_assign(
                    LvalueRef::bind(start.offset(kept)),
                    RvalueRef::bind(start.offset(i)),
                );
            }
            kept += 1;
        }
        Self::truncate(&mut this, kept);
        len - kept
    }

    // [sequence.reqmts]/65-67
    pub fn assign_fill<S>(mut this: impl ObjectAccess<Self>, n: usize, value: S)
    where
        T: Cpp17CopyInsertable<A> + ReferenceFrom<S> + CopyAssignable,
    {
        let value = T::reference_from(value);
        let value = value.as_pointer();
        Self::assign_with(&mut this, n, |_| value.clone());
    }

    // [sequence.reqmts]/16-18, /64
    pub fn assign_list(
        mut this: impl ObjectAccess<Self>,
        list: ParameterObject<CxxInitializerList<T>>,
    ) where
        T: Cpp17CopyInsertable<A> + CopyAssignable,
    {
        let list = list.as_pointer();
        let (from, n) = (
            list.with(CxxInitializerList::begin),
            list.with(CxxInitializerList::size),
        );
        Self::assign_with(&mut this, n, |i| from.offset(i).into());
    }

    // [sequence.reqmts]/60-63
    pub fn assign_iterators<I: CppInputIterator<U> + IteratorTraits, U: ByteRepr>(
        mut this: impl ObjectAccess<Self>,
        first: ParameterObject<I>,
        last: ParameterObject<I>,
    ) where
        I::IteratorCategory: RangeAssignment<T, A, I, U>,
    {
        <I::IteratorCategory as RangeAssignment<T, A, I, U>>::assign(&mut this, first, last);
    }

    // Replaces the elements with copies of src(0), ..., src(n - 1).
    fn assign_with(this: &mut impl ObjectAccess<Self>, n: usize, src: impl Fn(usize) -> ConstPtr<T>)
    where
        T: Cpp17CopyInsertable<A> + CopyAssignable,
    {
        Self::assign_n(
            this,
            n,
            src,
            |dst, src| {
                T::copy_assign(LvalueRef::bind(dst), LvalueRef::bind(src));
            },
            |alloc, dst, src| copy_insert_at(alloc, dst, LvalueRef::<Const<T>>::bind(src)),
        );
    }

    // Replaces the elements with n elements made from src(0), ..., src(n - 1):
    // assigns to the existing elements and destroys or constructs the rest.
    fn assign_n<S>(
        this: &mut impl ObjectAccess<Self>,
        n: usize,
        mut src: impl FnMut(usize) -> S,
        assign: impl Fn(Ptr<T>, S),
        construct: impl Fn(Ptr<A>, Ptr<T>, S),
    ) {
        let alloc = this.with(Self::allocator);
        let (start, len, cap) = this.with(Self::raw);
        if n > cap {
            let new_start = allocate_with(alloc.clone(), n);
            for i in 0..n {
                construct(alloc.clone(), new_start.offset(i), src(i));
            }
            destroy_range(alloc.clone(), start.clone(), len);
            deallocate_with(alloc, start, cap);
            Self::set(this, new_start, n, n);
            return;
        }
        for i in 0..n.min(len) {
            assign(start.offset(i), src(i));
        }
        if n <= len {
            Self::truncate(this, n);
            return;
        }
        for i in len..n {
            construct(alloc.clone(), start.offset(i), src(i));
        }
        Self::set_len(this, n);
    }
}

impl<T: ByteRepr, A: ByteRepr> ByteRepr for CxxVector<T, A> {
    fn byte_size() -> usize {
        std::mem::size_of::<Self>()
    }
}

impl<T: ByteRepr, A> crate::IsNothrowMoveConstructible for CxxVector<T, A> {
    type Type = crate::TrueType;
}

impl<T: ByteRepr, A> crate::IsCopyConstructible for CxxVector<T, A> {
    type Type = crate::TrueType;
}

impl<T: ByteRepr, A> crate::IsThreeWayComparable for CxxVector<T, A> {
    type Type = crate::TrueType;
}

// TODO: remove, once records and copies of library objects use
// CopyConstructible instead of Clone.
impl<
    T: Cpp17CopyInsertable<A> + ZeroInitialization,
    A: AllocatorTraits<ValueType = T, SizeType = usize> + CopyConstructible + ZeroInitialization,
> Clone for CxxVector<T, A>
{
    fn clone(&self) -> Self {
        let alloc: Value<A> = Rc::new(RefCell::new(A::zero_init()));
        A::select_on_container_copy_construction(
            alloc.as_pointer(),
            LvalueRef::bind(self.alloc.as_pointer()),
        );
        let start = allocate_with(alloc.as_pointer(), self.len);
        for i in 0..self.len {
            copy_insert_at(
                alloc.as_pointer(),
                start.offset(i),
                LvalueRef::<Const<T>>::bind(self.start.offset(i)),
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

impl<T: ByteRepr, A: ZeroInitialization> ZeroInitialization for CxxVector<T, A> {
    fn zero_init() -> Self {
        Self {
            start: Ptr::null(),
            len: 0,
            cap: 0,
            alloc: Rc::new(RefCell::new(A::zero_init())),
        }
    }
}

// Rules are written over references.
impl<T: ByteRepr, A: ByteRepr> ObjectAccess<CxxVector<T, A>> for &mut CxxVector<T, A> {
    fn with<R>(&self, f: impl FnOnce(&CxxVector<T, A>) -> R) -> R {
        f(self)
    }

    fn with_mut<R>(&mut self, f: impl FnOnce(&mut CxxVector<T, A>) -> R) -> R {
        f(self)
    }
}

impl<
    T: Cpp17Erasable<A> + ByteRepr,
    A: AllocatorTraits<ValueType = T, SizeType = usize> + Destructible,
> LocalObject for CxxVector<T, A>
{
    fn destroy_in(this: &mut impl ObjectAccess<Self>) {
        let alloc = this.with(Self::allocator);
        let (start, len, cap) = Self::take(this);
        destroy_range(alloc.clone(), start.clone(), len);
        deallocate_with(alloc.clone(), start, cap);
        <A as Destructible>::destroy(LvalueRef::bind(alloc));
    }
}

impl<T: ByteRepr, A: ByteRepr> Destructible for CxxVector<T, A>
where
    Self: LocalObject,
{
    fn destroy(this: LvalueRef<Self>) {
        Self::destroy_in(&mut this.as_pointer())
    }
}

impl<T: ByteRepr, A: ByteRepr, Args> Constructor<Args> for CxxVector<T, A>
where
    Self: ConstructIn<Args>,
{
    fn construct(mut this: Ptr<Self>, args: Args) {
        Self::construct_in(&mut this, args)
    }
}

impl<T: ByteRepr, A: ByteRepr> CxxVector<T, A> {
    pub fn construct<Args>(mut this: impl ObjectAccess<Self>, args: Args)
    where
        Self: ConstructIn<Args>,
    {
        Self::construct_in(&mut this, args)
    }
}

impl<T: ByteRepr, A: DefaultConstructible + ByteRepr> ConstructIn<()> for CxxVector<T, A> {
    fn construct_in(this: &mut impl ObjectAccess<Self>, _: ()) {
        Constructor::construct(this.with(Self::allocator), ());
        Self::set(this, Ptr::null(), 0, 0);
    }
}

impl<
    T: Cpp17DefaultInsertable<A>,
    A: AllocatorTraits<ValueType = T, SizeType = usize> + DefaultConstructible,
> ConstructIn<(usize,)> for CxxVector<T, A>
{
    fn construct_in(this: &mut impl ObjectAccess<Self>, (n,): (usize,)) {
        Constructor::construct(this.with(Self::allocator), ());
        Self::construct_n(this, n, |alloc, dst, _| default_insert_at(alloc, dst));
    }
}

impl<
    T: Cpp17CopyInsertable<A> + ReferenceFrom<S>,
    S,
    A: AllocatorTraits<ValueType = T, SizeType = usize> + DefaultConstructible,
> ConstructIn<(usize, S)> for CxxVector<T, A>
{
    fn construct_in(this: &mut impl ObjectAccess<Self>, (n, value): (usize, S)) {
        let value = T::reference_from(value);
        Constructor::construct(this.with(Self::allocator), ());
        Self::construct_n(this, n, |alloc, dst, _| {
            copy_insert_at(alloc, dst, LvalueRef::<Const<T>>::bind(value.as_pointer()))
        });
    }
}

impl<
    T: Cpp17CopyInsertable<A>,
    A: AllocatorTraits<ValueType = T, SizeType = usize> + DefaultConstructible,
> ConstructIn<(ParameterObject<CxxInitializerList<T>>,)> for CxxVector<T, A>
{
    fn construct_in(
        this: &mut impl ObjectAccess<Self>,
        (list,): (ParameterObject<CxxInitializerList<T>>,),
    ) {
        let list = list.as_pointer();
        let (from, n) = (
            list.with(CxxInitializerList::begin),
            list.with(CxxInitializerList::size),
        );
        Constructor::construct(this.with(Self::allocator), ());
        Self::construct_n(this, n, |alloc, dst, i| {
            copy_insert_at(alloc, dst, LvalueRef::<Const<T>>::bind(from.offset(i)))
        });
    }
}

impl<
    T: Cpp17CopyInsertable<A>,
    A: AllocatorTraits<ValueType = T, SizeType = usize> + CopyConstructible,
> ConstructIn<(LvalueRef<Const<Self>>,)> for CxxVector<T, A>
{
    fn construct_in(this: &mut impl ObjectAccess<Self>, (src,): (LvalueRef<Const<Self>>,)) {
        let alloc = this.with(Self::allocator);
        A::select_on_container_copy_construction(
            alloc.clone(),
            LvalueRef::bind(src.as_pointer().with(Self::allocator)),
        );
        let (start, len) = Self::copied(alloc, src);
        Self::set(this, start, len, len);
    }
}

impl<T: ByteRepr, A: MoveConstructible> ConstructIn<(RvalueRef<Self>,)> for CxxVector<T, A> {
    fn construct_in(this: &mut impl ObjectAccess<Self>, (src,): (RvalueRef<Self>,)) {
        <A as Constructor<(RvalueRef<A>,)>>::construct(
            this.with(Self::allocator),
            (RvalueRef::bind(src.as_pointer().with(Self::allocator)),),
        );
        let (start, len, cap) = Self::take(&mut src.as_pointer());
        Self::set(this, start, len, cap);
    }
}

// [vector.cons]/1
impl<T: ByteRepr, A: CopyConstructible> ConstructIn<(LvalueRef<Const<A>>,)> for CxxVector<T, A> {
    fn construct_in(this: &mut impl ObjectAccess<Self>, (alloc,): (LvalueRef<Const<A>>,)) {
        Constructor::construct(this.with(Self::allocator), (alloc,));
        Self::set(this, Ptr::null(), 0, 0);
    }
}

impl<
    T: Cpp17DefaultInsertable<A>,
    A: AllocatorTraits<ValueType = T, SizeType = usize> + CopyConstructible,
> CxxVector<T, A>
{
    // [vector.cons]/4
    pub fn constructor_count_allocator(
        mut this: impl ObjectAccess<Self>,
        n: usize,
        alloc: LvalueRef<Const<A>>,
    ) {
        Constructor::construct(this.with(Self::allocator), (alloc,));
        Self::construct_n(&mut this, n, |alloc, dst, _| default_insert_at(alloc, dst));
    }
}

// [vector.cons]/7
impl<
    T: Cpp17CopyInsertable<A> + ReferenceFrom<S>,
    S,
    A: AllocatorTraits<ValueType = T, SizeType = usize> + CopyConstructible,
> ConstructIn<(usize, S, LvalueRef<Const<A>>)> for CxxVector<T, A>
{
    fn construct_in(
        this: &mut impl ObjectAccess<Self>,
        (n, value, alloc): (usize, S, LvalueRef<Const<A>>),
    ) {
        let value = T::reference_from(value);
        Constructor::construct(this.with(Self::allocator), (alloc,));
        Self::construct_n(this, n, |alloc, dst, _| {
            copy_insert_at(alloc, dst, LvalueRef::<Const<T>>::bind(value.as_pointer()))
        });
    }
}

impl<
    T: Cpp17CopyInsertable<A>,
    A: AllocatorTraits<ValueType = T, SizeType = usize> + CopyConstructible,
> ConstructIn<(ParameterObject<CxxInitializerList<T>>, LvalueRef<Const<A>>)> for CxxVector<T, A>
{
    fn construct_in(
        this: &mut impl ObjectAccess<Self>,
        (list, alloc): (ParameterObject<CxxInitializerList<T>>, LvalueRef<Const<A>>),
    ) {
        let list = list.as_pointer();
        let (from, n) = (
            list.with(CxxInitializerList::begin),
            list.with(CxxInitializerList::size),
        );
        Constructor::construct(this.with(Self::allocator), (alloc,));
        Self::construct_n(this, n, |alloc, dst, i| {
            copy_insert_at(alloc, dst, LvalueRef::<Const<T>>::bind(from.offset(i)))
        });
    }
}

// [container.alloc.reqmts]/13-14
impl<
    T: Cpp17CopyInsertable<A>,
    A: AllocatorTraits<ValueType = T, SizeType = usize> + CopyConstructible,
> ConstructIn<(LvalueRef<Const<Self>>, LvalueRef<Const<A>>)> for CxxVector<T, A>
{
    fn construct_in(
        this: &mut impl ObjectAccess<Self>,
        (src, alloc): (LvalueRef<Const<Self>>, LvalueRef<Const<A>>),
    ) {
        let this_alloc = this.with(Self::allocator);
        Constructor::construct(this_alloc.clone(), (alloc,));
        let (start, len) = Self::copied(this_alloc, src);
        Self::set(this, start, len, len);
    }
}

// [container.alloc.reqmts]/18-20: X u(rv, m) takes the storage of rv if m ==
// rv.get_allocator(), and move constructs its elements otherwise.
impl<T: ByteRepr, A: AllocatorTraits<ValueType = T, SizeType = usize> + CopyConstructible>
    ConstructIn<(RvalueRef<Self>, LvalueRef<Const<A>>)> for CxxVector<T, A>
where
    A::IsAlwaysEqual: MoveConstructStorage<T, A>,
{
    fn construct_in(
        this: &mut impl ObjectAccess<Self>,
        (src, alloc): (RvalueRef<Self>, LvalueRef<Const<A>>),
    ) {
        Constructor::construct(this.with(Self::allocator), (alloc,));
        Self::set(this, Ptr::null(), 0, 0);
        <A::IsAlwaysEqual as MoveConstructStorage<T, A>>::move_construct(this, src);
    }
}

pub trait MoveConstructStorage<T: ByteRepr, A: ByteRepr> {
    fn move_construct(
        this: &mut impl ObjectAccess<CxxVector<T, A>>,
        src: RvalueRef<CxxVector<T, A>>,
    );
}

impl<T: ByteRepr, A: AllocatorTraits<ValueType = T, SizeType = usize>> MoveConstructStorage<T, A>
    for TrueType
{
    fn move_construct(
        this: &mut impl ObjectAccess<CxxVector<T, A>>,
        src: RvalueRef<CxxVector<T, A>>,
    ) {
        let mut src = src.as_pointer();
        let (start, len, cap) = CxxVector::take(&mut src);
        CxxVector::set(this, start, len, cap);
    }
}

impl<
    T: Cpp17MoveInsertable<A> + ByteRepr,
    A: AllocatorTraits<ValueType = T, SizeType = usize> + Cpp17EqualityComparable,
> MoveConstructStorage<T, A> for FalseType
{
    fn move_construct(
        this: &mut impl ObjectAccess<CxxVector<T, A>>,
        src: RvalueRef<CxxVector<T, A>>,
    ) {
        let mut src = src.as_pointer();
        if A::is_equal(
            LvalueRef::bind(this.with(CxxVector::allocator)),
            LvalueRef::bind(src.with(CxxVector::allocator)),
        ) {
            let (start, len, cap) = CxxVector::take(&mut src);
            CxxVector::set(this, start, len, cap);
            return;
        }
        let (from, n) = src.with(CxxVector::live);
        CxxVector::construct_n(this, n, |alloc, dst, i| {
            move_insert_at(alloc, dst, RvalueRef::<T>::bind(from.offset(i)))
        });
    }
}

// [container.reqmts]/64.2: a = rv moves the allocator of rv into a if
// propagate_on_container_move_assignment is true, and takes the storage of rv
// if the allocators are then equal; otherwise it move assigns the elements.
impl<T: Cpp17Erasable<A> + ByteRepr, A: AllocatorTraits<ValueType = T, SizeType = usize>>
    MoveAssignable for CxxVector<T, A>
where
    Disjunction<A::PropagateOnContainerMoveAssignment, A::IsAlwaysEqual>: MoveAssignStorage<T, A>,
{
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        <Disjunction<A::PropagateOnContainerMoveAssignment, A::IsAlwaysEqual> as MoveAssignStorage<
            T,
            A,
        >>::move_assign(LvalueRef::bind(this.as_pointer()), src);
        this
    }
}

pub trait MoveAssignStorage<T: ByteRepr, A: ByteRepr> {
    fn move_assign(this: LvalueRef<CxxVector<T, A>>, src: RvalueRef<CxxVector<T, A>>);
}

impl<T: Cpp17Erasable<A> + ByteRepr, A: AllocatorTraits<ValueType = T, SizeType = usize>>
    MoveAssignStorage<T, A> for TrueType
where
    A::PropagateOnContainerMoveAssignment: PropagateMoveAssignment<A>,
{
    fn move_assign(this: LvalueRef<CxxVector<T, A>>, src: RvalueRef<CxxVector<T, A>>) {
        CxxVector::steal::<A::PropagateOnContainerMoveAssignment>(&mut this.as_pointer(), src);
    }
}

impl<
    T: Cpp17Erasable<A> + ZeroInitialization + MoveAssignable + Cpp17MoveInsertable<A> + ByteRepr,
    A: AllocatorTraits<ValueType = T, SizeType = usize> + Cpp17EqualityComparable,
> MoveAssignStorage<T, A> for FalseType
{
    fn move_assign(this: LvalueRef<CxxVector<T, A>>, src: RvalueRef<CxxVector<T, A>>) {
        let (mut this, src) = (this.as_pointer(), src.as_pointer());
        if A::is_equal(
            LvalueRef::bind(this.with(CxxVector::allocator)),
            LvalueRef::bind(src.with(CxxVector::allocator)),
        ) {
            CxxVector::<T, A>::steal::<FalseType>(&mut this, RvalueRef::bind(src));
        } else {
            CxxVector::<T, A>::move_elements(&mut this, RvalueRef::bind(src));
        }
    }
}

// [container.reqmts]/64.1: a = t frees the storage of a with its allocator and
// copies the allocator of t into a if propagate_on_container_copy_assignment
// is true.
impl<
    T: Cpp17CopyInsertable<A> + Cpp17Erasable<A>,
    A: AllocatorTraits<ValueType = T, SizeType = usize>,
> CopyAssignable for CxxVector<T, A>
where
    Disjunction<A::PropagateOnContainerMoveAssignment, A::IsAlwaysEqual>: MoveAssignStorage<T, A>,
    A::PropagateOnContainerCopyAssignment: PropagateCopyAssignment<A>,
{
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        let src = src.as_pointer();
        if src == this.as_pointer() {
            return this;
        }
        let alloc = this.as_pointer().with(Self::allocator);
        let (old, old_len, old_cap) = Self::take(&mut this.as_pointer());
        destroy_range(alloc.clone(), old.clone(), old_len);
        deallocate_with(alloc.clone(), old, old_cap);
        <A::PropagateOnContainerCopyAssignment as PropagateCopyAssignment<A>>::propagate(
            LvalueRef::bind(alloc.clone()),
            LvalueRef::bind(src.with(Self::allocator)),
        );
        let (start, len) = Self::copied(alloc, LvalueRef::bind(src));
        Self::set(&mut this.as_pointer(), start, len, len);
        this
    }
}

// [container.reqmts]/64.3, /65: swap exchanges the allocators too if
// propagate_on_container_swap is true.
impl<T: ByteRepr, A: AllocatorTraits> Swappable for CxxVector<T, A>
where
    A::PropagateOnContainerSwap: PropagateSwap<A>,
{
    fn swap(this: LvalueRef<Self>, other: LvalueRef<Self>) {
        let mut this = this.as_pointer();
        let mut other = other.as_pointer();
        let (a, a_len, a_cap) = Self::take(&mut this);
        let (b, b_len, b_cap) = Self::take(&mut other);
        Self::set(&mut this, b, b_len, b_cap);
        Self::set(&mut other, a, a_len, a_cap);
        <A::PropagateOnContainerSwap as PropagateSwap<A>>::propagate(
            LvalueRef::bind(this.with(Self::allocator)),
            LvalueRef::bind(other.with(Self::allocator)),
        );
    }
}

crate::operators!(
    <T: Cpp17EqualityComparable + ByteRepr, A: ByteRepr> CxxVector<T, A>,
    is_equal = |a, b| {
        let (x, m) = a.with(Self::live);
        let (y, n) = b.with(Self::live);
        m == n
            && (0..m)
                .all(|i| T::is_equal(LvalueRef::bind(x.offset(i)), LvalueRef::bind(y.offset(i))))
    },
    is_not_equal = |a, b| !Self::is_equal(LvalueRef::bind(a), LvalueRef::bind(b)),
);

crate::operators!(
    <T: LessThanComparable + ByteRepr, A: ByteRepr> CxxVector<T, A>,
    is_less = |a, b| {
        let (x, m) = a.with(Self::live);
        let (y, n) = b.with(Self::live);
        for i in 0..m.min(n) {
            if T::is_less(LvalueRef::bind(x.offset(i)), LvalueRef::bind(y.offset(i))) {
                return true;
            }
            if T::is_less(LvalueRef::bind(y.offset(i)), LvalueRef::bind(x.offset(i))) {
                return false;
            }
        }
        m < n
    },
    is_greater = |a, b| Self::is_less(LvalueRef::bind(b), LvalueRef::bind(a)),
    is_less_equal = |a, b| !Self::is_less(LvalueRef::bind(b), LvalueRef::bind(a)),
    is_greater_equal = |a, b| !Self::is_less(LvalueRef::bind(a), LvalueRef::bind(b)),
);

impl<T: IsThreeWayComparable + ByteRepr, A: ByteRepr> CxxVector<T, A>
where
    T::Type: SynthThreeWay<T>,
{
    // [container.opt.reqmts]/4: a <=> b is lexicographical_compare_three_way
    // over the elements with synth-three-way.
    pub fn compare_three_way(
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<Self>>,
    ) -> SynthThreeWayResult<T> {
        let (x, m) = a.as_pointer().with(Self::live);
        let (y, n) = b.as_pointer().with(Self::live);
        for i in 0..m.min(n) {
            let order =
                synth_three_way::<T>(LvalueRef::bind(x.offset(i)), LvalueRef::bind(y.offset(i)));
            if is_neq(order) {
                return order;
            }
        }
        StrongOrdering::from(m.cmp(&n)).into()
    }
}

impl<T, A: ByteRepr> ThreeWayComparable for CxxVector<T, A>
where
    T: Cpp17EqualityComparable + LessThanComparable + IsThreeWayComparable + ByteRepr,
    T::Type: SynthThreeWay<T>,
{
    type Category = SynthThreeWayResult<T>;

    fn three_way(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) -> Self::Category {
        Self::compare_three_way(a, b)
    }
}

impl<T: ByteRepr, A: ByteRepr> FnPtrArg for CxxVector<T, A> {
    #[inline]
    fn to_repr(self) -> ArgRepr {
        ArgRepr::Record(Box::new(self))
    }
    fn from_repr(r: ArgRepr) -> Self {
        record_from_repr(r)
    }
}

impl<T: ByteRepr, A: ByteRepr> CxxVector<T, A> {
    fn allocator(&self) -> Ptr<A> {
        self.alloc.as_pointer()
    }

    fn live(&self) -> (Ptr<T>, usize) {
        (self.start.clone(), self.len)
    }

    fn raw(&self) -> (Ptr<T>, usize, usize) {
        (self.start.clone(), self.len, self.cap)
    }

    fn set(this: &mut impl ObjectAccess<Self>, start: Ptr<T>, len: usize, cap: usize) {
        this.with_mut(|v| {
            v.start = start;
            v.len = len;
            v.cap = cap;
        })
    }

    fn set_len(this: &mut impl ObjectAccess<Self>, len: usize) {
        this.with_mut(|v| v.len = len)
    }

    // The storage of the vector that this points to, which is left empty.
    fn take(this: &mut impl ObjectAccess<Self>) -> (Ptr<T>, usize, usize) {
        this.with_mut(|v| {
            let raw = (std::mem::replace(&mut v.start, Ptr::null()), v.len, v.cap);
            v.len = 0;
            v.cap = 0;
            raw
        })
    }
}

impl<T: Cpp17Erasable<A> + ByteRepr, A: AllocatorTraits<ValueType = T, SizeType = usize>>
    CxxVector<T, A>
{
    fn steal<P: PropagateMoveAssignment<A>>(
        this: &mut impl ObjectAccess<Self>,
        src: RvalueRef<Self>,
    ) {
        let mut src = src.as_pointer();
        let alloc = this.with(Self::allocator);
        let (start, len, cap) = Self::take(&mut src);
        let (old, old_len, old_cap) = Self::take(this);
        destroy_range(alloc.clone(), old.clone(), old_len);
        deallocate_with(alloc.clone(), old, old_cap);
        P::propagate(
            LvalueRef::bind(alloc),
            RvalueRef::bind(src.with(Self::allocator)),
        );
        Self::set(this, start, len, cap);
    }
}

impl<T: ByteRepr, A: AllocatorTraits<ValueType = T, SizeType = usize>> CxxVector<T, A> {
    fn construct_n(
        this: &mut impl ObjectAccess<Self>,
        n: usize,
        mut construct: impl FnMut(Ptr<A>, Ptr<T>, usize),
    ) {
        let alloc = this.with(Self::allocator);
        let start = allocate_with(alloc.clone(), n);
        for i in 0..n {
            construct(alloc.clone(), start.offset(i), i);
        }
        Self::set(this, start, n, n);
    }
}

impl<T: Cpp17CopyInsertable<A>, A: AllocatorTraits<ValueType = T, SizeType = usize>>
    CxxVector<T, A>
{
    // A copy of the elements of src, in storage from alloc.
    fn copied(alloc: Ptr<A>, src: LvalueRef<Const<Self>>) -> (Ptr<T>, usize) {
        let src = src.as_pointer();
        let (from, len) = src.with(Self::live);
        let start = allocate_with(alloc.clone(), len);
        for i in 0..len {
            copy_insert_at(
                alloc.clone(),
                start.offset(i),
                LvalueRef::<Const<T>>::bind(from.offset(i)),
            );
        }
        (start, len)
    }
}

impl<
    T: Cpp17Erasable<A> + ZeroInitialization + ByteRepr,
    A: AllocatorTraits<ValueType = T, SizeType = usize>,
> CxxVector<T, A>
{
    fn truncate(this: &mut impl ObjectAccess<Self>, n: usize) {
        let alloc = this.with(Self::allocator);
        let (start, len) = this.with(Self::live);
        for i in n..len {
            destroy_at(alloc.clone(), start.offset(i));
        }
        Self::set_len(this, n);
    }

    fn move_elements(this: &mut impl ObjectAccess<Self>, src: RvalueRef<Self>)
    where
        T: MoveAssignable + Cpp17MoveInsertable<A>,
    {
        let src = src.as_pointer();
        let alloc = this.with(Self::allocator);
        let (from, n) = src.with(Self::live);
        let (start, len) = this.with(Self::live);
        for i in 0..len.min(n) {
            T::move_assign(
                LvalueRef::bind(start.offset(i)),
                RvalueRef::bind(from.offset(i)),
            );
        }
        if n <= len {
            Self::truncate(this, n);
            return;
        }
        let mut k = len;
        Self::insert_with(this, len, n - len, |dst| {
            move_insert_at(alloc.clone(), dst, RvalueRef::<T>::bind(from.offset(k)));
            k += 1;
        });
    }

    fn reallocate(this: &mut impl ObjectAccess<Self>, new_cap: usize)
    where
        T: Cpp17MoveInsertable<A>,
    {
        let alloc = this.with(Self::allocator);
        let (start, len, cap) = this.with(Self::raw);
        let new_start = allocate_with(alloc.clone(), new_cap);
        relocate(alloc.clone(), start.clone(), new_start.clone(), len);
        deallocate_with(alloc, start, cap);
        Self::set(this, new_start, len, new_cap);
    }

    fn insert_one(
        this: &mut impl ObjectAccess<Self>,
        pos: ParameterObject<RandomAccessIterator<T>>,
        construct: impl FnOnce(Ptr<A>, Ptr<T>),
    ) -> RandomAccessIterator<T>
    where
        T: MoveAssignable + Cpp17MoveInsertable<A>,
    {
        let p = pos.as_pointer().with(RandomAccessIterator::index);
        let alloc = this.with(Self::allocator);
        let mut construct = Some(construct);
        Self::insert_with(this, p, 1, |dst| {
            (construct.take().unwrap())(alloc.clone(), dst)
        });
        RandomAccessIterator::Vec(this.with(|v| v.element(p)))
    }

    // [vector.capacity]/18: appends sz - size() copies of c to the sequence.
    fn append_with(this: &mut impl ObjectAccess<Self>, n: usize, mut construct: impl FnMut(Ptr<T>))
    where
        T: Cpp17MoveInsertable<A>,
    {
        let alloc = this.with(Self::allocator);
        let (start, len, cap) = this.with(Self::raw);
        if len + n <= cap {
            for k in 0..n {
                construct(start.offset(len + k));
            }
            Self::set_len(this, len + n);
        } else {
            let new_cap = grown_capacity(len, n);
            let new_start = allocate_with(alloc.clone(), new_cap);
            for k in 0..n {
                construct(new_start.offset(len + k));
            }
            relocate(alloc.clone(), start.clone(), new_start.clone(), len);
            deallocate_with(alloc, start, cap);
            Self::set(this, new_start, len + n, new_cap);
        }
    }

    // [sequence.reqmts]/34: inserts n copies of t before p.
    fn insert_with(
        this: &mut impl ObjectAccess<Self>,
        pos: usize,
        n: usize,
        mut construct: impl FnMut(Ptr<T>),
    ) where
        T: MoveAssignable + Cpp17MoveInsertable<A>,
    {
        if n == 0 {
            return;
        }
        let alloc = this.with(Self::allocator);
        let (start, len, cap) = this.with(Self::raw);
        if pos == len {
            Self::append_with(this, n, construct);
            return;
        }
        let tmp = allocate_with(alloc.clone(), n);
        for k in 0..n {
            construct(tmp.offset(k));
        }
        if len + n > cap {
            let new_cap = grown_capacity(len, n);
            let new_start = allocate_with(alloc.clone(), new_cap);
            relocate(alloc.clone(), start.clone(), new_start.clone(), pos);
            relocate(alloc.clone(), tmp.clone(), new_start.offset(pos), n);
            relocate(
                alloc.clone(),
                start.offset(pos),
                new_start.offset(pos + n),
                len - pos,
            );
            deallocate_with(alloc.clone(), start, cap);
            Self::set(this, new_start, len + n, new_cap);
        } else {
            for i in (pos..len).rev() {
                let (src, dst) = (start.offset(i), start.offset(i + n));
                if i + n >= len {
                    move_insert_at(alloc.clone(), dst, RvalueRef::<T>::bind(src));
                } else {
                    T::move_assign(LvalueRef::bind(dst), RvalueRef::bind(src));
                }
            }
            for k in 0..n {
                let (src, dst) = (tmp.offset(k), start.offset(pos + k));
                if pos + k < len {
                    T::move_assign(LvalueRef::bind(dst), RvalueRef::bind(src));
                } else {
                    move_insert_at(alloc.clone(), dst, RvalueRef::<T>::bind(src));
                }
            }
            destroy_range(alloc.clone(), tmp.clone(), n);
            Self::set_len(this, len + n);
        }
        deallocate_with(alloc, tmp, n);
    }
}

// The capacity after inserting n elements into a vector of len elements.
fn checked_element<T: ByteRepr>(start: &Ptr<T>, len: usize, n: usize) -> Ptr<T> {
    if n >= len {
        panic!("out of bounds access")
    }
    start.offset(n)
}

// [vector.cons]/10: a vector is constructed from a range of forward iterators
// with no reallocations, and from a range of input iterators one element at a
// time.
pub trait RangeInsertion<T: ByteRepr, A: ByteRepr, I: Indirection + ByteRepr, U: ByteRepr> {
    fn insert(
        this: &mut impl ObjectAccess<CxxVector<T, A>>,
        pos: usize,
        first: ParameterObject<I>,
        last: ParameterObject<I>,
    );
}

impl<
    T: Cpp17MoveInsertable<A> + MoveAssignable + Cpp17Erasable<A> + ZeroInitialization + ByteRepr,
    A: AllocatorTraits<ValueType = T, SizeType = usize>
        + Cpp17AllocatorConstruct<T, (<I as Indirection>::IndirectionResult,)>,
    I: CppInputIterator<U>,
    U: ByteRepr,
> RangeInsertion<T, A, I, U> for InputIteratorTag
{
    fn insert(
        this: &mut impl ObjectAccess<CxxVector<T, A>>,
        pos: usize,
        first: ParameterObject<I>,
        last: ParameterObject<I>,
    ) {
        let (_, old_len, _) = this.with(CxxVector::<T, A>::raw);
        let it = first.as_pointer();
        let last = last.as_pointer();
        let alloc = this.with(CxxVector::<T, A>::allocator);
        while <I as NotEqualComparable>::is_not_equal(
            LvalueRef::bind(it.clone()),
            LvalueRef::bind(last.clone()),
        ) {
            let mut from = Some(Indirection::indirection(LvalueRef::<Const<I>>::bind(
                it.clone(),
            )));
            CxxVector::<T, A>::append_with(this, 1, |dst| {
                construct_at(alloc.clone(), dst, (from.take().unwrap(),))
            });
            PrefixIncrement::prefix_increment(LvalueRef::<I>::bind(it.clone()));
        }
        let (start, len, _) = this.with(CxxVector::<T, A>::raw);
        let n = len - old_len;
        if pos == old_len || n == 0 {
            return;
        }
        let tmp = allocate_with(alloc.clone(), n);
        relocate(alloc.clone(), start.offset(old_len), tmp.clone(), n);
        CxxVector::<T, A>::set_len(this, old_len);
        let mut k = 0;
        CxxVector::<T, A>::insert_with(this, pos, n, |dst| {
            move_insert_at(alloc.clone(), dst, RvalueRef::<T>::bind(tmp.offset(k)));
            k += 1;
        });
        destroy_range(alloc.clone(), tmp.clone(), n);
        deallocate_with(alloc, tmp, n);
    }
}

impl<
    C: ForwardIteratorCategory,
    T: Cpp17MoveInsertable<A> + MoveAssignable + Cpp17Erasable<A> + ZeroInitialization + ByteRepr,
    A: AllocatorTraits<ValueType = T, SizeType = usize>
        + Cpp17AllocatorConstruct<T, (<I as Indirection>::IndirectionResult,)>,
    I: CppInputIterator<U>,
    U: ByteRepr,
> RangeInsertion<T, A, I, U> for C
{
    fn insert(
        this: &mut impl ObjectAccess<CxxVector<T, A>>,
        pos: usize,
        first: ParameterObject<I>,
        last: ParameterObject<I>,
    ) {
        let it = first.as_pointer();
        let last = last.as_pointer();
        let mut from = Vec::new();
        while <I as NotEqualComparable>::is_not_equal(
            LvalueRef::bind(it.clone()),
            LvalueRef::bind(last.clone()),
        ) {
            from.push(Indirection::indirection(LvalueRef::<Const<I>>::bind(
                it.clone(),
            )));
            PrefixIncrement::prefix_increment(LvalueRef::<I>::bind(it.clone()));
        }
        let mut from = from.into_iter();
        let alloc = this.with(CxxVector::<T, A>::allocator);
        CxxVector::<T, A>::insert_with(this, pos, from.len(), |dst| {
            construct_at(alloc.clone(), dst, (from.next().unwrap(),))
        });
    }
}

// [sequence.reqmts]/60-63: a range of forward iterators is assigned with at
// most one allocation, and a range of input iterators one element at a time,
// which needs T to be Cpp17MoveInsertable too.
pub trait RangeAssignment<T: ByteRepr, A: ByteRepr, I: Indirection + ByteRepr, U: ByteRepr> {
    fn assign(
        this: &mut impl ObjectAccess<CxxVector<T, A>>,
        first: ParameterObject<I>,
        last: ParameterObject<I>,
    );
}

impl<
    T: AssignableFrom<<I as Indirection>::IndirectionResult>
        + Cpp17MoveInsertable<A>
        + Cpp17Erasable<A>
        + ZeroInitialization
        + ByteRepr,
    A: AllocatorTraits<ValueType = T, SizeType = usize>
        + Cpp17AllocatorConstruct<T, (<I as Indirection>::IndirectionResult,)>,
    I: CppInputIterator<U>,
    U: ByteRepr,
> RangeAssignment<T, A, I, U> for InputIteratorTag
{
    fn assign(
        this: &mut impl ObjectAccess<CxxVector<T, A>>,
        first: ParameterObject<I>,
        last: ParameterObject<I>,
    ) {
        let alloc = this.with(CxxVector::<T, A>::allocator);
        let (start, len) = this.with(CxxVector::<T, A>::live);
        let it = first.as_pointer();
        let last = last.as_pointer();
        let mut n = 0;
        while <I as NotEqualComparable>::is_not_equal(
            LvalueRef::bind(it.clone()),
            LvalueRef::bind(last.clone()),
        ) {
            let from = Indirection::indirection(LvalueRef::<Const<I>>::bind(it.clone()));
            if n < len {
                <T as AssignableFrom<<I as Indirection>::IndirectionResult>>::assign_from(
                    LvalueRef::bind(start.offset(n)),
                    from,
                );
            } else {
                let mut from = Some(from);
                CxxVector::<T, A>::append_with(this, 1, |dst| {
                    construct_at(alloc.clone(), dst, (from.take().unwrap(),))
                });
            }
            n += 1;
            PrefixIncrement::prefix_increment(LvalueRef::<I>::bind(it.clone()));
        }
        if n < len {
            CxxVector::<T, A>::truncate(this, n);
        }
    }
}

impl<
    C: ForwardIteratorCategory,
    T: AssignableFrom<<I as Indirection>::IndirectionResult>
        + Cpp17Erasable<A>
        + ZeroInitialization
        + ByteRepr,
    A: AllocatorTraits<ValueType = T, SizeType = usize>
        + Cpp17AllocatorConstruct<T, (<I as Indirection>::IndirectionResult,)>,
    I: CppInputIterator<U>,
    U: ByteRepr,
> RangeAssignment<T, A, I, U> for C
{
    fn assign(
        this: &mut impl ObjectAccess<CxxVector<T, A>>,
        first: ParameterObject<I>,
        last: ParameterObject<I>,
    ) {
        let it = first.as_pointer();
        let last = last.as_pointer();
        let mut from = Vec::new();
        while <I as NotEqualComparable>::is_not_equal(
            LvalueRef::bind(it.clone()),
            LvalueRef::bind(last.clone()),
        ) {
            from.push(Indirection::indirection(LvalueRef::<Const<I>>::bind(
                it.clone(),
            )));
            PrefixIncrement::prefix_increment(LvalueRef::<I>::bind(it.clone()));
        }
        let mut from = from.into_iter();
        CxxVector::<T, A>::assign_n(
            this,
            from.len(),
            |_| from.next().unwrap(),
            |dst, from| {
                <T as AssignableFrom<<I as Indirection>::IndirectionResult>>::assign_from(
                    LvalueRef::bind(dst),
                    from,
                );
            },
            |alloc, dst, from| construct_at(alloc, dst, (from,)),
        );
    }
}

pub(crate) fn grown_capacity(len: usize, n: usize) -> usize {
    len + len.max(n)
}

// Storage for n objects from the allocator that alloc points to; null if n is
// 0.
fn allocate_with<A: AllocatorTraits<SizeType = usize>>(
    alloc: Ptr<A>,
    n: usize,
) -> Ptr<A::ValueType> {
    if n == 0 {
        return Ptr::null();
    }
    A::allocate(LvalueRef::bind(alloc), n)
}

// Frees the storage for n objects at start, which allocate_with(alloc, n)
// returned.
fn deallocate_with<A: AllocatorTraits<SizeType = usize>>(
    alloc: Ptr<A>,
    start: Ptr<A::ValueType>,
    n: usize,
) {
    if !start.is_null() {
        A::deallocate(LvalueRef::bind(alloc), start, n);
    }
}

fn construct_at<T: ByteRepr, A: AllocatorTraits + Cpp17AllocatorConstruct<T, Args>, Args>(
    alloc: Ptr<A>,
    p: Ptr<T>,
    args: Args,
) {
    <A as AllocatorTraits>::construct(LvalueRef::bind(alloc), p, args)
}

fn default_insert_at<T: Cpp17DefaultInsertable<A>, A: AllocatorTraits>(alloc: Ptr<A>, p: Ptr<T>) {
    T::default_insert(LvalueRef::bind(alloc), p)
}

fn move_insert_at<T: Cpp17MoveInsertable<A>, A: AllocatorTraits>(
    alloc: Ptr<A>,
    p: Ptr<T>,
    rv: RvalueRef<T>,
) {
    T::move_insert(LvalueRef::bind(alloc), p, rv)
}

fn move_if_noexcept_insert_at<T: Cpp17MoveInsertable<A>, A: AllocatorTraits>(
    alloc: Ptr<A>,
    p: Ptr<T>,
    rv: MoveIfNoexceptType<T>,
) {
    T::move_if_noexcept_insert(LvalueRef::bind(alloc), p, rv)
}

fn copy_insert_at<T: Cpp17CopyInsertable<A>, A: AllocatorTraits>(
    alloc: Ptr<A>,
    p: Ptr<T>,
    v: LvalueRef<Const<T>>,
) {
    T::copy_insert(LvalueRef::bind(alloc), p, v)
}

fn emplace_at<O, T: Cpp17EmplaceConstructible<A, Args, O>, A: AllocatorTraits, Args>(
    alloc: Ptr<A>,
    p: Ptr<T>,
    args: Args,
) {
    <T as Cpp17EmplaceConstructible<A, Args, O>>::emplace_construct(LvalueRef::bind(alloc), p, args)
}

fn destroy_with<T: Cpp17Erasable<A>, A: AllocatorTraits>(alloc: Ptr<A>, p: Ptr<T>) {
    <T as Cpp17Erasable<A>>::erase(LvalueRef::bind(alloc), p)
}

// Destroys the object that p points to, which leaves its storage zero
// initialized.
fn destroy_at<T: Cpp17Erasable<A> + ZeroInitialization, A: AllocatorTraits>(
    alloc: Ptr<A>,
    p: Ptr<T>,
) {
    destroy_with(alloc, p.clone());
    p.write(T::zero_init());
}

// Destroys the n objects at start, whose storage is about to be freed.
fn destroy_range<T: Cpp17Erasable<A>, A: AllocatorTraits>(alloc: Ptr<A>, start: Ptr<T>, n: usize) {
    for i in 0..n {
        destroy_with(alloc.clone(), start.offset(i));
    }
}

// Moves the n objects at from, whose storage is about to be freed, to the
// storage at to.
fn relocate<T: Cpp17MoveInsertable<A> + Cpp17Erasable<A>, A: AllocatorTraits>(
    alloc: Ptr<A>,
    from: Ptr<T>,
    to: Ptr<T>,
    n: usize,
) {
    for i in 0..n {
        move_if_noexcept_insert_at(
            alloc.clone(),
            to.offset(i),
            move_if_noexcept(from.offset(i).bind_lvalue()),
        );
        destroy_with(alloc.clone(), from.offset(i));
    }
}

impl<T: ByteRepr> ByteRepr for Vec<T> {
    #[inline]
    fn len_at_offset(&self, offset: usize) -> Option<usize> {
        (offset == 0).then_some(self.len())
    }
}

impl<T> crate::IsNothrowMoveConstructible for Vec<T> {
    type Type = crate::TrueType;
}

impl<T: crate::IsCopyConstructible> crate::IsCopyConstructible for Vec<T> {
    type Type = T::Type;
}

impl<T: 'static> FnPtrArg for Vec<T> {
    #[inline]
    fn to_repr(self) -> ArgRepr {
        ArgRepr::Record(Box::new(self))
    }
    fn from_repr(r: ArgRepr) -> Self {
        record_from_repr(r)
    }
}

crate::impl_move_by_take!(refcount: <T> Vec<T>);

// TODO: destroy the elements; this destructor does nothing.
impl<T: ByteRepr> crate::Destructible for Vec<T> {
    fn destroy(_this: LvalueRef<Self>) {}
}

// A vector is copied by copying its elements, each with its copy constructor.
impl<T: CopyConstructible + ZeroInitialization + ByteRepr> Constructor<(LvalueRef<Const<Self>>,)>
    for Vec<T>
{
    fn construct(this: Ptr<Self>, (src,): (LvalueRef<Const<Self>>,)) {
        this.write(T::copied_elems(&src.as_pointer()));
    }
}

impl<T: CopyConstructible + ZeroInitialization + ByteRepr> CopyAssignable for Vec<T> {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        this.as_pointer().write(T::copied_elems(&src.as_pointer()));
        this
    }
}
