// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    AdditionAssignmentUnsafe, AdditionUnsafe, BidirectionalIteratorTag, ByteRepr, Const,
    CopyAssignableUnsafe, CopyConstructibleUnsafe, CppRange, DefaultConstructibleUnsafe,
    DestructibleUnsafe, EqualityComparableUnsafe, IndirectionUnsafe, IteratorTraits,
    LvalueRefUnsafe, MapNodeUnsafe, PostfixDecrementUnsafe, PostfixIncrementUnsafe,
    PrefixDecrementUnsafe, PrefixIncrementUnsafe, Ptr, RandomAccessIterator,
    RandomAccessIteratorTag, SubscriptingUnsafe, SubtractionAssignmentUnsafe, SubtractionUnsafe,
    SwappableUnsafe, TotallyOrderedUnsafe, iterator_traits, random_access_iterator,
};

iterator_traits!(<T> *mut T, *mut T, LvalueRefUnsafe<T>, RandomAccessIteratorTag);
iterator_traits!(
    <T> *const T,
    *const T,
    LvalueRefUnsafe<Const<T>>,
    RandomAccessIteratorTag
);

pub trait CppIteratorUnsafe<T>:
    ByteRepr
    + CopyConstructibleUnsafe
    + CopyAssignableUnsafe
    + DestructibleUnsafe
    + SwappableUnsafe
    + IteratorTraits<ValueType = T>
    + IndirectionUnsafe
    + PrefixIncrementUnsafe<PrefixIncrementResult = LvalueRefUnsafe<Self>>
    + PostfixIncrementUnsafe<PostfixIncrementResult = Self>
{
}

impl<I, T> CppIteratorUnsafe<T> for I where
    I: ByteRepr
        + CopyConstructibleUnsafe
        + CopyAssignableUnsafe
        + DestructibleUnsafe
        + SwappableUnsafe
        + IteratorTraits<ValueType = T>
        + IndirectionUnsafe
        + PrefixIncrementUnsafe<PrefixIncrementResult = LvalueRefUnsafe<Self>>
        + PostfixIncrementUnsafe<PostfixIncrementResult = Self>
{
}

pub trait CppInputIteratorUnsafe<T>: CppIteratorUnsafe<T> + EqualityComparableUnsafe {}

impl<I, T> CppInputIteratorUnsafe<T> for I where I: CppIteratorUnsafe<T> + EqualityComparableUnsafe {}

pub trait CppOutputIteratorUnsafe<T>: CppIteratorUnsafe<T> {}

impl<I, T> CppOutputIteratorUnsafe<T> for I where I: CppIteratorUnsafe<T> {}

pub trait CppForwardIteratorUnsafe<T>:
    CppInputIteratorUnsafe<T>
    + DefaultConstructibleUnsafe
    + IndirectionUnsafe<IndirectionResult = LvalueRefUnsafe<T>>
{
}

impl<I, T> CppForwardIteratorUnsafe<T> for I where
    I: CppInputIteratorUnsafe<T>
        + DefaultConstructibleUnsafe
        + IndirectionUnsafe<IndirectionResult = LvalueRefUnsafe<T>>
{
}

pub trait CppBidirectionalIteratorUnsafe<T>:
    CppForwardIteratorUnsafe<T>
    + PrefixDecrementUnsafe<PrefixDecrementResult = LvalueRefUnsafe<Self>>
    + PostfixDecrementUnsafe<PostfixDecrementResult = Self>
{
}

impl<I, T> CppBidirectionalIteratorUnsafe<T> for I where
    I: CppForwardIteratorUnsafe<T>
        + PrefixDecrementUnsafe<PrefixDecrementResult = LvalueRefUnsafe<Self>>
        + PostfixDecrementUnsafe<PostfixDecrementResult = Self>
{
}

pub trait CppRandomAccessIteratorUnsafe<T>:
    CppBidirectionalIteratorUnsafe<T>
    + TotallyOrderedUnsafe
    + AdditionAssignmentUnsafe<isize, AdditionAssignmentResult = LvalueRefUnsafe<Self>>
    + SubtractionAssignmentUnsafe<isize, SubtractionAssignmentResult = LvalueRefUnsafe<Self>>
    + AdditionUnsafe<isize, AdditionResult = Self>
    + SubtractionUnsafe<isize, SubtractionResult = Self>
    + SubtractionUnsafe<Self, SubtractionResult = isize>
    + SubscriptingUnsafe<isize, SubscriptingResult = LvalueRefUnsafe<T>>
{
}

impl<I, T> CppRandomAccessIteratorUnsafe<T> for I where
    I: CppBidirectionalIteratorUnsafe<T>
        + TotallyOrderedUnsafe
        + AdditionAssignmentUnsafe<isize, AdditionAssignmentResult = LvalueRefUnsafe<Self>>
        + SubtractionAssignmentUnsafe<isize, SubtractionAssignmentResult = LvalueRefUnsafe<Self>>
        + AdditionUnsafe<isize, AdditionResult = Self>
        + SubtractionUnsafe<isize, SubtractionResult = Self>
        + SubtractionUnsafe<Self, SubtractionResult = isize>
        + SubscriptingUnsafe<isize, SubscriptingResult = LvalueRefUnsafe<T>>
{
}

macro_rules! step_operators_unsafe {
    (increment $($rest:tt)*) => {
        step_operators_unsafe!(@impl prefix_increment postfix_increment $($rest)*);
    };
    (decrement $($rest:tt)*) => {
        step_operators_unsafe!(@impl prefix_decrement postfix_decrement $($rest)*);
    };
    (@impl $prefix_fn:ident $postfix_fn:ident $ty:ty, |$it:ident| $step:expr) => {
        crate::operators_unsafe!(
            <T: 'static> $ty,
            $prefix_fn = |this| -> LvalueRefUnsafe<Self> {
                let $it: &mut Self = unsafe { &mut *this };
                $step;
                LvalueRefUnsafe::bind(this)
            },
            $postfix_fn = |__return, this| -> Self {
                unsafe {
                    <Self as crate::ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)>>::construct(__return, (LvalueRefUnsafe::bind(this),));
                }
                let $it: &mut Self = unsafe { &mut *this };
                $step;
            },
        );
    };
}

pub(crate) use step_operators_unsafe;

macro_rules! bidirectional_operators_unsafe {
    ($ty:ty, |$it:ident| deref: $deref:expr, next: $next:expr, prev: $prev:expr) => {
        crate::operators_unsafe!(
            <T: 'static> $ty,
            indirection = |this| -> LvalueRefUnsafe<T> {
                let $it: &Self = unsafe { &*this };
                LvalueRefUnsafe::bind($deref)
            },
        );

        step_operators_unsafe!(increment $ty, |$it| $next);
        step_operators_unsafe!(decrement $ty, |$it| $prev);

    };
}

macro_rules! iterator_copy_move_unsafe {
    ($ty:ty, |$src:ident| $copy:expr) => {
        impl<T> crate::ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for $ty {
            unsafe fn construct(this: *mut Self, (src,): (LvalueRefUnsafe<Const<Self>>,)) {
                let $src: &Self = unsafe { &*src.as_const_ptr() };
                unsafe { std::ptr::write(this, $copy) }
            }
        }

        impl<T> crate::ConstructorUnsafe<(crate::RvalueRefUnsafe<Self>,)> for $ty {
            unsafe fn construct(this: *mut Self, (src,): (crate::RvalueRefUnsafe<Self>,)) {
                let $src: &Self = unsafe { &*src.as_ptr() };
                unsafe { std::ptr::write(this, $copy) }
            }
        }

        impl<T> CopyAssignableUnsafe for $ty {
            unsafe fn copy_assign(
                this: LvalueRefUnsafe<Self>,
                src: LvalueRefUnsafe<Const<Self>>,
            ) -> LvalueRefUnsafe<Self> {
                let $src: &Self = unsafe { &*src.as_const_ptr() };
                unsafe { *this.as_ptr() = $copy };
                this
            }
        }

        impl<T> crate::MoveAssignableUnsafe for $ty {
            unsafe fn move_assign(
                this: crate::LvalueRefUnsafe<Self>,
                src: crate::RvalueRefUnsafe<Self>,
            ) -> crate::LvalueRefUnsafe<Self> {
                let $src: &Self = unsafe { &*src.as_ptr() };
                unsafe { *this.as_ptr() = $copy };
                this
            }
        }

        impl<T> SwappableUnsafe for $ty {
            unsafe fn swap(this: LvalueRefUnsafe<Self>, other: LvalueRefUnsafe<Self>) {
                unsafe { std::ptr::swap(this.as_ptr(), other.as_ptr()) }
            }
        }

        impl<T> DestructibleUnsafe for $ty {
            unsafe fn destroy(_this: LvalueRefUnsafe<Self>) {}
        }
    };
}

pub(crate) use iterator_copy_move_unsafe;

pub enum BidirectionalIteratorUnsafe<T> {
    Map(*mut MapNodeUnsafe<T>),
}

impl<T: 'static> ByteRepr for BidirectionalIteratorUnsafe<T> {}

impl<T> Default for BidirectionalIteratorUnsafe<T> {
    fn default() -> Self {
        Self::Map(std::ptr::null_mut())
    }
}

impl<T> crate::ConstructorUnsafe<()> for BidirectionalIteratorUnsafe<T> {
    unsafe fn construct(this: *mut Self, _: ()) {
        unsafe { std::ptr::write(this, Self::default()) }
    }
}

impl<T> crate::ZeroInitializationUnsafe for BidirectionalIteratorUnsafe<T> {
    unsafe fn zero_init() -> Self {
        Self::default()
    }
}

iterator_copy_move_unsafe!(BidirectionalIteratorUnsafe<T>, |it| match it {
    BidirectionalIteratorUnsafe::Map(node) => BidirectionalIteratorUnsafe::Map(*node),
});

iterator_traits!(
    <T> BidirectionalIteratorUnsafe<T>,
    *mut T,
    LvalueRefUnsafe<T>,
    BidirectionalIteratorTag
);

crate::operators_unsafe!(
    <T: 'static> BidirectionalIteratorUnsafe<T>,
    is_equal = |this, rhs| unsafe {
        match (&*this, &*rhs) {
            (Self::Map(a), Self::Map(b)) => a == b,
        }
    },
    is_not_equal = |this, rhs| unsafe {
        match (&*this, &*rhs) {
            (Self::Map(a), Self::Map(b)) => a != b,
        }
    },
);

bidirectional_operators_unsafe!(
    BidirectionalIteratorUnsafe<T>,
    |it| deref: match it {
        Self::Map(node) => MapNodeUnsafe::value(*node),
    },
    next: match it {
        Self::Map(node) => *node = MapNodeUnsafe::next(*node),
    },
    prev: match it {
        Self::Map(node) => *node = MapNodeUnsafe::prev(*node),
    }
);

random_access_iterator!(
    RandomAccessIteratorUnsafe,
    Sized,
    *mut T,
    std::ptr::null_mut(),
    |p: &*mut T, n: isize| p.wrapping_offset(n),
    |a: &*mut T, b: &*mut T| unsafe { a.offset_from(*b) }
);

iterator_copy_move_unsafe!(RandomAccessIteratorUnsafe<T>, |it| match it {
    RandomAccessIteratorUnsafe::Vec(p) => RandomAccessIteratorUnsafe::Vec(*p),
});
iterator_traits!(
    <T> RandomAccessIteratorUnsafe<T>,
    *mut T,
    LvalueRefUnsafe<T>,
    RandomAccessIteratorTag
);

bidirectional_operators_unsafe!(
    RandomAccessIteratorUnsafe<T>,
    |it| deref: it.pointer(),
    next: *it = it.advanced(1),
    prev: *it = it.advanced(-1)
);

crate::operators_unsafe!(
    <T: 'static> RandomAccessIteratorUnsafe<T>,
    isize,
    addition_assignment = |lhs, rhs| -> LvalueRefUnsafe<Self> {
        unsafe { *lhs = (*lhs).advanced(*rhs) };
        LvalueRefUnsafe::bind(lhs)
    },
    subtraction_assignment = |lhs, rhs| -> LvalueRefUnsafe<Self> {
        unsafe { *lhs = (*lhs).advanced(-*rhs) };
        LvalueRefUnsafe::bind(lhs)
    },
    addition = |__return, lhs, rhs| -> Self { unsafe { __return.write((*lhs).advanced(*rhs)) } },
    subtraction = |__return, lhs, rhs| -> Self {
        unsafe { __return.write((*lhs).advanced(-*rhs)) }
    },
    subscripting = |lhs, rhs| -> LvalueRefUnsafe<T> {
        LvalueRefUnsafe::bind(unsafe { (*lhs).advanced(*rhs) }.pointer())
    },
);

crate::operators_unsafe!(
    <T: 'static> isize,
    RandomAccessIteratorUnsafe<T>,
    addition = |__return, lhs, rhs| -> RandomAccessIteratorUnsafe<T> {
        unsafe { __return.write((*rhs).advanced(*lhs)) }
    },
);

crate::operators_unsafe!(
    <T: 'static> RandomAccessIteratorUnsafe<T>,
    subtraction = |__return, this, rhs| -> isize {
        unsafe { __return.write((*this).distance(&*rhs)) }
    },
    is_equal = |this, rhs| unsafe {
        match (&*this, &*rhs) {
            (Self::Vec(a), Self::Vec(b)) => a == b,
        }
    },
    is_not_equal = |this, rhs| unsafe {
        match (&*this, &*rhs) {
            (Self::Vec(a), Self::Vec(b)) => a != b,
        }
    },
    is_less = |this, rhs| unsafe {
        match (&*this, &*rhs) {
            (Self::Vec(a), Self::Vec(b)) => a < b,
        }
    },
    is_greater = |this, rhs| unsafe {
        match (&*this, &*rhs) {
            (Self::Vec(a), Self::Vec(b)) => a > b,
        }
    },
    is_less_equal = |this, rhs| unsafe {
        match (&*this, &*rhs) {
            (Self::Vec(a), Self::Vec(b)) => a <= b,
        }
    },
    is_greater_equal = |this, rhs| unsafe {
        match (&*this, &*rhs) {
            (Self::Vec(a), Self::Vec(b)) => a >= b,
        }
    },
);

pub struct IteratorUnsafe<I, S = I> {
    begin: LvalueRefUnsafe<I>,
    end: LvalueRefUnsafe<Const<S>>,
    started: bool,
}

impl<I, S> IteratorUnsafe<I, S> {
    pub fn new(begin: LvalueRefUnsafe<I>, end: LvalueRefUnsafe<Const<S>>) -> Self {
        Self {
            begin,
            end,
            started: false,
        }
    }
}

impl<I, S> std::iter::Iterator for IteratorUnsafe<I, S>
where
    I: PrefixIncrementUnsafe + crate::NotEqualComparableUnsafe<S>,
    S: ByteRepr,
{
    type Item = ();

    fn next(&mut self) -> Option<()> {
        unsafe {
            if std::mem::replace(&mut self.started, true) {
                PrefixIncrementUnsafe::prefix_increment(self.begin);
            }
            if !crate::NotEqualComparableUnsafe::is_not_equal(
                LvalueRefUnsafe::<Const<I>>::bind(self.begin.as_ptr()),
                self.end,
            ) {
                return None;
            }
        }
        Some(())
    }
}

impl<T> CppRange for Vec<T> {
    type Iter = RandomAccessIteratorUnsafe<T>;
    fn begin(&self) -> Self::Iter {
        RandomAccessIteratorUnsafe::Vec(self.as_ptr().cast_mut())
    }
    fn end(&self) -> Self::Iter {
        RandomAccessIteratorUnsafe::Vec(self.as_ptr().wrapping_add(self.len()).cast_mut())
    }
}

macro_rules! random_access_iterator_unsafe {
    ($name:ident, $bound:tt) => {
        impl<T: $bound> crate::ConstructorUnsafe<()> for $name<T> {
            unsafe fn construct(this: *mut Self, _: ()) {
                unsafe { std::ptr::write(this, Self::default()) }
            }
        }

        impl<T: $bound> crate::ZeroInitializationUnsafe for $name<T> {
            unsafe fn zero_init() -> Self {
                Self::default()
            }
        }
    };
}

random_access_iterator_unsafe!(RandomAccessIterator, ByteRepr);
random_access_iterator_unsafe!(RandomAccessIteratorUnsafe, Sized);
