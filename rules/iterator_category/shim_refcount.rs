// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![forbid(unsafe_code)]

use crate::{
    Addition, AdditionAssignment, ByteRepr, Const, CopyAssignable, CopyConstructible,
    DefaultConstructible, Destructible, EqualityComparable, Indirection, LvalueRef, MapNode,
    PostfixDecrement, PostfixIncrement, PrefixDecrement, PrefixIncrement, Ptr, Subscripting,
    Subtraction, SubtractionAssignment, Swappable, TotallyOrdered, Value,
};
use std::rc::Rc;

pub trait CppIterator<T: ByteRepr>:
    CopyConstructible
    + CopyAssignable
    + Destructible
    + Swappable
    + ByteRepr
    + IteratorTraits<ValueType = T>
    + Indirection
    + PrefixIncrement<PrefixIncrementResult = LvalueRef<Self>>
    + PostfixIncrement<PostfixIncrementResult = Self>
{
}

impl<I, T: ByteRepr> CppIterator<T> for I where
    I: CopyConstructible
        + CopyAssignable
        + Destructible
        + Swappable
        + ByteRepr
        + IteratorTraits<ValueType = T>
        + Indirection
        + PrefixIncrement<PrefixIncrementResult = LvalueRef<Self>>
        + PostfixIncrement<PostfixIncrementResult = Self>
{
}

pub trait CppInputIterator<T: ByteRepr>: CppIterator<T> + EqualityComparable {}

impl<I, T: ByteRepr> CppInputIterator<T> for I where I: CppIterator<T> + EqualityComparable {}

pub trait CppOutputIterator<T: ByteRepr>: CppIterator<T> {}

impl<I, T: ByteRepr> CppOutputIterator<T> for I where I: CppIterator<T> {}

pub trait CppForwardIterator<T: ByteRepr>:
    CppInputIterator<T> + DefaultConstructible + Indirection<IndirectionResult = LvalueRef<T>>
{
}

impl<I, T: ByteRepr> CppForwardIterator<T> for I where
    I: CppInputIterator<T> + DefaultConstructible + Indirection<IndirectionResult = LvalueRef<T>>
{
}

pub trait CppBidirectionalIterator<T: ByteRepr>:
    CppForwardIterator<T>
    + PrefixDecrement<PrefixDecrementResult = LvalueRef<Self>>
    + PostfixDecrement<PostfixDecrementResult = Self>
{
}

impl<I, T: ByteRepr> CppBidirectionalIterator<T> for I where
    I: CppForwardIterator<T>
        + PrefixDecrement<PrefixDecrementResult = LvalueRef<Self>>
        + PostfixDecrement<PostfixDecrementResult = Self>
{
}

pub trait CppRandomAccessIterator<T: ByteRepr>:
    CppBidirectionalIterator<T>
    + TotallyOrdered
    + AdditionAssignment<isize, AdditionAssignmentResult = LvalueRef<Self>>
    + SubtractionAssignment<isize, SubtractionAssignmentResult = LvalueRef<Self>>
    + Addition<isize, AdditionResult = Self>
    + Subtraction<isize, SubtractionResult = Self>
    + Subtraction<Self, SubtractionResult = isize>
    + Subscripting<isize, SubscriptingResult = LvalueRef<T>>
{
}

impl<I, T: ByteRepr> CppRandomAccessIterator<T> for I where
    I: CppBidirectionalIterator<T>
        + TotallyOrdered
        + AdditionAssignment<isize, AdditionAssignmentResult = LvalueRef<Self>>
        + SubtractionAssignment<isize, SubtractionAssignmentResult = LvalueRef<Self>>
        + Addition<isize, AdditionResult = Self>
        + Subtraction<isize, SubtractionResult = Self>
        + Subtraction<Self, SubtractionResult = isize>
        + Subscripting<isize, SubscriptingResult = LvalueRef<T>>
{
}

// [iterator.tags]: the categories of iterators. A tag derives from the tags
// of the categories that it refines, which here are its supertraits.
pub trait InputIteratorCategory {}

pub trait OutputIteratorCategory {}

pub trait ForwardIteratorCategory: InputIteratorCategory {}

pub trait BidirectionalIteratorCategory: ForwardIteratorCategory {}

pub trait RandomAccessIteratorCategory: BidirectionalIteratorCategory {}

pub trait ContiguousIteratorCategory: RandomAccessIteratorCategory {}

pub struct InputIteratorTag;

pub struct OutputIteratorTag;

pub struct ForwardIteratorTag;

pub struct BidirectionalIteratorTag;

pub struct RandomAccessIteratorTag;

pub struct ContiguousIteratorTag;

macro_rules! iterator_tag {
    ($tag:ty: $($category:ident),*) => {
        $(impl $category for $tag {})*
    };
}

iterator_tag!(InputIteratorTag: InputIteratorCategory);
iterator_tag!(OutputIteratorTag: OutputIteratorCategory);
iterator_tag!(ForwardIteratorTag: InputIteratorCategory, ForwardIteratorCategory);
iterator_tag!(
    BidirectionalIteratorTag: InputIteratorCategory,
    ForwardIteratorCategory,
    BidirectionalIteratorCategory
);
iterator_tag!(
    RandomAccessIteratorTag: InputIteratorCategory,
    ForwardIteratorCategory,
    BidirectionalIteratorCategory,
    RandomAccessIteratorCategory
);
iterator_tag!(
    ContiguousIteratorTag: InputIteratorCategory,
    ForwardIteratorCategory,
    BidirectionalIteratorCategory,
    RandomAccessIteratorCategory,
    ContiguousIteratorCategory
);

// [iterator.traits]: std::iterator_traits<I>.
pub trait IteratorTraits {
    type DifferenceType;
    type ValueType;
    type Pointer;
    type Reference;
    type IteratorCategory;
}

macro_rules! iterator_traits {
    (<$t:ident $(: $bound:path)?> $ty:ty, $pointer:ty, $reference:ty, $category:ty) => {
        impl<$t $(: $bound)?> IteratorTraits for $ty {
            type DifferenceType = isize;
            type ValueType = $t;
            type Pointer = $pointer;
            type Reference = $reference;
            type IteratorCategory = $category;
        }
    };
}
pub(crate) use iterator_traits;

// [iterator.traits]/5: the iterator category of a pointer is
// random_access_iterator_tag.
iterator_traits!(<T: ByteRepr> Ptr<T>, Ptr<T>, LvalueRef<T>, RandomAccessIteratorTag);

macro_rules! step_operators {
    (increment $($rest:tt)*) => {
        step_operators!(@impl prefix_increment postfix_increment $($rest)*);
    };
    (decrement $($rest:tt)*) => {
        step_operators!(@impl prefix_decrement postfix_decrement $($rest)*);
    };
    (@impl $prefix_fn:ident $postfix_fn:ident $ty:ty, |$it:ident| $step:expr) => {
        crate::operators!(
            <T: ByteRepr> $ty,
            $prefix_fn = |this| -> LvalueRef<Self> {
                this.with_mut(|$it: &mut Self| $step);
                LvalueRef::bind(this)
            },
            $postfix_fn = |__return, this| -> Self {
                <Self as crate::Constructor<(LvalueRef<Const<Self>>,)>>::construct(__return, (LvalueRef::bind(this.clone()),));
                this.with_mut(|$it: &mut Self| $step);
            },
        );
    };
}

pub(crate) use step_operators;

macro_rules! bidirectional_operators {
    ($ty:ty, |$it:ident| deref: $deref:expr, next: $next:expr, prev: $prev:expr) => {
        crate::operators!(
            <T: ByteRepr> $ty,
            indirection = |this| -> LvalueRef<T> { LvalueRef::bind(this.with(|$it: &Self| $deref)) },
        );

        step_operators!(increment $ty, |$it| $next);
        step_operators!(decrement $ty, |$it| $prev);

    };
}

// The copy and move operations of an iterator copy the position it holds,
// whose copy is $copy; the destructor does nothing.
macro_rules! iterator_copy_move {
    (<T: $bound:tt> $ty:ty, |$src:ident| $copy:expr) => {
        impl<T: $bound> crate::Constructor<(LvalueRef<Const<Self>>,)> for $ty {
            fn construct(this: Ptr<Self>, (src,): (LvalueRef<Const<Self>>,)) {
                this.write(src.as_pointer().with(|$src: &Self| $copy));
            }
        }

        impl<T: $bound> crate::Constructor<(crate::RvalueRef<Self>,)> for $ty {
            fn construct(this: Ptr<Self>, (src,): (crate::RvalueRef<Self>,)) {
                this.write(src.as_pointer().with(|$src: &Self| $copy));
            }
        }

        impl<T: $bound> CopyAssignable for $ty {
            fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
                let value = src.as_pointer().with(|$src: &Self| $copy);
                this.as_pointer().with_mut(|dst| *dst = value);
                this
            }
        }

        impl<T: $bound> crate::MoveAssignable for $ty {
            fn move_assign(
                this: crate::LvalueRef<Self>,
                src: crate::RvalueRef<Self>,
            ) -> crate::LvalueRef<Self> {
                let value = src.as_pointer().with(|$src: &Self| $copy);
                this.as_pointer().with_mut(|dst| *dst = value);
                this
            }
        }

        impl<T: $bound> Swappable for $ty {
            fn swap(this: LvalueRef<Self>, other: LvalueRef<Self>) {
                this.as_pointer()
                    .swap_with(&other.as_pointer(), |p| p.with(|$src: &Self| $copy));
            }
        }

        impl<T: $bound> Destructible for $ty {
            fn destroy(_this: LvalueRef<Self>) {}
        }
    };
}

pub(crate) use iterator_copy_move;

pub enum BidirectionalIterator<T> {
    Map(Value<MapNode<T>>),
}

impl<T> crate::ZeroInitialization for BidirectionalIterator<T> {
    fn zero_init() -> Self {
        Self::default()
    }
}

impl<T> Default for BidirectionalIterator<T> {
    fn default() -> Self {
        Self::Map(MapNode::header())
    }
}

impl<T: 'static> crate::Constructor<()> for BidirectionalIterator<T> {
    fn construct(this: Ptr<Self>, _: ()) {
        this.write(Self::default());
    }
}

iterator_copy_move!(<T: 'static> BidirectionalIterator<T>, |it| match it {
    BidirectionalIterator::Map(node) => BidirectionalIterator::Map(node.clone()),
});

impl<T: 'static> ByteRepr for BidirectionalIterator<T> {}

iterator_traits!(
    <T: ByteRepr> BidirectionalIterator<T>,
    Ptr<T>,
    LvalueRef<T>,
    BidirectionalIteratorTag
);

crate::operators!(
    <T: 'static> BidirectionalIterator<T>,
    is_equal = |this, rhs| this.with(|a| {
        rhs.with(|b| match (a, b) {
            (Self::Map(a), Self::Map(b)) => Rc::ptr_eq(a, b),
        })
    }),
    is_not_equal = |this, rhs| this.with(|a| {
        rhs.with(|b| match (a, b) {
            (Self::Map(a), Self::Map(b)) => !Rc::ptr_eq(a, b),
        })
    }),
);

bidirectional_operators!(
    BidirectionalIterator<T>,
    |it| deref: match it {
        Self::Map(node) => MapNode::value(node),
    },
    next: match it {
        Self::Map(node) => *node = MapNode::next(node),
    },
    prev: match it {
        Self::Map(node) => *node = MapNode::prev(node),
    }
);

macro_rules! random_access_iterator {
    ($name:ident, $bound:tt, $ptr:ty, $null:expr, $offset:expr, $distance:expr) => {
        pub enum $name<T: $bound> {
            Vec($ptr),
        }

        impl<T: $bound> Default for $name<T> {
            fn default() -> Self {
                Self::Vec($null)
            }
        }

        impl<T: $bound + 'static> crate::Constructor<()> for $name<T> {
            fn construct(this: Ptr<Self>, _: ()) {
                this.write(Self::default());
            }
        }

        impl<T: $bound> crate::ZeroInitialization for $name<T> {
            fn zero_init() -> Self {
                Self::default()
            }
        }

        impl<T: $bound + 'static> ByteRepr for $name<T> {}

        impl<T: $bound> $name<T> {
            fn pointer(&self) -> $ptr {
                match self {
                    Self::Vec(p) => p.clone(),
                }
            }

            fn advanced(&self, n: isize) -> Self {
                match self {
                    Self::Vec(p) => Self::Vec(($offset)(p, n)),
                }
            }

            fn distance(&self, from: &Self) -> isize {
                match (self, from) {
                    (Self::Vec(a), Self::Vec(b)) => ($distance)(a, b),
                }
            }
        }
    };
}
pub(crate) use random_access_iterator;

random_access_iterator!(
    RandomAccessIterator,
    ByteRepr,
    Ptr<T>,
    Ptr::null(),
    |p: &Ptr<T>, n: isize| p.offset(n),
    |a: &Ptr<T>, b: &Ptr<T>| a.get_offset() as isize - b.get_offset() as isize
);

iterator_copy_move!(<T: ByteRepr> RandomAccessIterator<T>, |it| match it {
    RandomAccessIterator::Vec(p) => RandomAccessIterator::Vec(p.clone()),
});

impl<T: ByteRepr> RandomAccessIterator<T> {
    pub fn index(&self) -> usize {
        match self {
            Self::Vec(p) => p.get_offset(),
        }
    }
}

iterator_traits!(
    <T: ByteRepr> RandomAccessIterator<T>,
    Ptr<T>,
    LvalueRef<T>,
    RandomAccessIteratorTag
);

bidirectional_operators!(
    RandomAccessIterator<T>,
    |it| deref: it.pointer(),
    next: *it = it.advanced(1),
    prev: *it = it.advanced(-1)
);

crate::operators!(
    <T: ByteRepr> RandomAccessIterator<T>,
    isize,
    addition_assignment = |lhs, rhs| -> LvalueRef<Self> {
        let n = rhs.read();
        lhs.with_mut(|it| *it = it.advanced(n));
        LvalueRef::bind(lhs)
    },
    subtraction_assignment = |lhs, rhs| -> LvalueRef<Self> {
        let n = rhs.read();
        lhs.with_mut(|it| *it = it.advanced(-n));
        LvalueRef::bind(lhs)
    },
    addition = |__return, lhs, rhs| -> Self {
        let n = rhs.read();
        __return.write(lhs.with(|it| it.advanced(n)));
    },
    subtraction = |__return, lhs, rhs| -> Self {
        let n = rhs.read();
        __return.write(lhs.with(|it| it.advanced(-n)));
    },
    subscripting = |lhs, rhs| -> LvalueRef<T> {
        let n = rhs.read();
        LvalueRef::bind(lhs.with(|it| it.advanced(n).pointer()))
    },
);

crate::operators!(
    <T: ByteRepr> isize,
    RandomAccessIterator<T>,
    addition = |__return, lhs, rhs| -> RandomAccessIterator<T> {
        let n = lhs.read();
        __return.write(rhs.with(|it| it.advanced(n)));
    },
);

crate::operators!(
    <T: ByteRepr> RandomAccessIterator<T>,
    subtraction = |__return, this, rhs| -> isize {
        __return.write(this.with(|a| rhs.with(|b| a.distance(b))));
    },
    is_equal = |this, rhs| this.with(|a| {
        rhs.with(|b| match (a, b) {
            (Self::Vec(a), Self::Vec(b)) => a == b,
        })
    }),
    is_not_equal = |this, rhs| this.with(|a| {
        rhs.with(|b| match (a, b) {
            (Self::Vec(a), Self::Vec(b)) => a != b,
        })
    }),
    is_less = |this, rhs| this.with(|a| {
        rhs.with(|b| match (a, b) {
            (Self::Vec(a), Self::Vec(b)) => a < b,
        })
    }),
    is_greater = |this, rhs| this.with(|a| {
        rhs.with(|b| match (a, b) {
            (Self::Vec(a), Self::Vec(b)) => a > b,
        })
    }),
    is_less_equal = |this, rhs| this.with(|a| {
        rhs.with(|b| match (a, b) {
            (Self::Vec(a), Self::Vec(b)) => a <= b,
        })
    }),
    is_greater_equal = |this, rhs| this.with(|a| {
        rhs.with(|b| match (a, b) {
            (Self::Vec(a), Self::Vec(b)) => a >= b,
        })
    }),
);

pub struct Iterator<I: ByteRepr, S: ByteRepr = I> {
    begin: LvalueRef<I>,
    end: LvalueRef<Const<S>>,
    started: bool,
}

impl<I: ByteRepr, S: ByteRepr> Iterator<I, S> {
    pub fn new(begin: LvalueRef<I>, end: LvalueRef<Const<S>>) -> Self {
        Self {
            begin,
            end,
            started: false,
        }
    }
}

impl<I, S> std::iter::Iterator for Iterator<I, S>
where
    I: PrefixIncrement + crate::NotEqualComparable<S> + ByteRepr,
    S: ByteRepr,
{
    type Item = ();

    fn next(&mut self) -> Option<()> {
        if std::mem::replace(&mut self.started, true) {
            PrefixIncrement::prefix_increment(LvalueRef::<I>::bind(self.begin.as_pointer()));
        }
        if !crate::NotEqualComparable::is_not_equal(
            LvalueRef::<Const<I>>::bind(self.begin.as_pointer()),
            LvalueRef::<Const<S>>::bind(self.end.as_pointer()),
        ) {
            return None;
        }
        Some(())
    }
}

pub trait CppRange {
    type Iter;
    fn begin(&self) -> Self::Iter;
    fn end(&self) -> Self::Iter;
}

impl<T: ByteRepr> CppRange for Ptr<T> {
    type Iter = RandomAccessIterator<T>;
    fn begin(&self) -> Self::Iter {
        RandomAccessIterator::Vec(self.clone())
    }
    fn end(&self) -> Self::Iter {
        RandomAccessIterator::Vec(self.to_end())
    }
}
