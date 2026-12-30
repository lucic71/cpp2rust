// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![allow(clippy::missing_safety_doc)]

use crate::fn_ptr::{FnPtr, FnSig};
use crate::member_ptr::DataMemberPointer;
use crate::rc::{AsPointer, Ptr, Value};
use crate::reference::{
    Const, Cv, CvUnsafe, LvalueRef, LvalueRefUnsafe, RvalueRef, RvalueRefUnsafe, Volatile,
};
use crate::reinterpret::ByteRepr;
use crate::void::AnyPtr;
use crate::*;

pub trait TriviallyDestructible: Destructible {}

pub trait TriviallyDestructibleUnsafe: DestructibleUnsafe {}

// [meta.unary.prop]/9: `T::construct(this, (args,...))` direct-initializes
// the object that `this` points to from `args`.
pub trait Constructor<Args>: ByteRepr + Sized {
    fn construct(this: Ptr<Self>, args: Args);
}

pub trait ConstructorUnsafe<Args>: Sized {
    /// # Safety
    /// `this` is storage for an object, and `args` refer to live objects.
    unsafe fn construct(this: *mut Self, args: Args);
}

// [concept.convertible]: `From::convert(to, from)` copy-initializes the
// object that `to` points to from the xvalue `from`.
pub trait ConvertibleTo<To>: ByteRepr + Sized {
    fn convert(to: Ptr<To>, from: RvalueRef<Self>);
}

pub trait ConvertibleToUnsafe<To>: Sized {
    /// # Safety
    /// `to` is storage for an object, and `from` refers to a live object.
    unsafe fn convert(to: *mut To, from: RvalueRefUnsafe<Self>);
}

pub trait DefaultConstructible: Constructor<()> + Sized {
    // TODO: remove me.
    fn default_constructed() -> Self
    where
        Self: ZeroInitialization,
    {
        let dst: Value<Self> = std::rc::Rc::new(std::cell::RefCell::new(Self::zero_init()));
        Self::construct(AsPointer::<Self>::as_pointer(&dst), ());
        std::rc::Rc::try_unwrap(dst).ok().unwrap().into_inner()
    }
}

impl<T: Constructor<()>> DefaultConstructible for T {}

pub trait TriviallyMoveConstructible: ByteRepr + Sized {
    fn trivial_move(src: &mut Self) -> Self;
}

pub trait TriviallyCopyConstructible: ByteRepr + Sized {
    fn trivial_copy(src: &Self) -> Self;
}

pub trait TriviallyCopyAssignable: CopyAssignable {}

pub trait TriviallyMoveAssignable: MoveAssignable {}

pub trait TriviallyDefaultConstructible: Sized {}

// [dcl.init]/9: to value-initialize an object is to zero-initialize it and then
// default-initialize it.
pub trait ValueInitialization: ZeroInitialization + DefaultConstructible + ByteRepr {
    fn value_init(this: Ptr<Self>) {
        this.write(Self::zero_init());
        Self::construct(this, ());
    }
}

impl<T: ZeroInitialization + DefaultConstructible + ByteRepr> ValueInitialization for T {}

pub trait TriviallyCopyable:
    TriviallyCopyConstructible
    + TriviallyMoveConstructible
    + TriviallyCopyAssignable
    + TriviallyMoveAssignable
    + TriviallyDestructible
{
}

impl<
    T: TriviallyCopyConstructible
        + TriviallyMoveConstructible
        + TriviallyCopyAssignable
        + TriviallyMoveAssignable
        + TriviallyDestructible,
> TriviallyCopyable for T
{
}

pub trait DefaultConstructibleUnsafe: ConstructorUnsafe<()> + Sized {
    // TODO: remove me.
    fn default_constructed() -> Self {
        let mut dst = std::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            Self::construct(dst.as_mut_ptr(), ());
            dst.assume_init()
        }
    }
}

impl<T: ConstructorUnsafe<()>> DefaultConstructibleUnsafe for T {}

pub trait TriviallyMoveConstructibleUnsafe: Sized {
    /// # Safety
    /// `src` must point to a live value.
    unsafe fn trivial_move(src: *mut Self) -> Self;
}

pub trait TriviallyCopyConstructibleUnsafe: Sized {
    /// # Safety
    /// `src` must point to a live value.
    unsafe fn trivial_copy(src: *const Self) -> Self;
}

pub trait TriviallyCopyAssignableUnsafe: CopyAssignableUnsafe {}

pub trait TriviallyMoveAssignableUnsafe: MoveAssignableUnsafe {}

pub trait TriviallyDefaultConstructibleUnsafe: Sized {}

pub trait ValueInitializationUnsafe: ZeroInitializationUnsafe + DefaultConstructibleUnsafe {
    /// # Safety
    /// `this` is storage for an object.
    unsafe fn value_init(this: *mut Self) {
        unsafe {
            this.write(Self::zero_init());
            Self::construct(this, ());
        }
    }
}

impl<T: ZeroInitializationUnsafe + DefaultConstructibleUnsafe> ValueInitializationUnsafe for T {}

pub trait TriviallyCopyableUnsafe:
    TriviallyCopyConstructibleUnsafe
    + TriviallyMoveConstructibleUnsafe
    + TriviallyCopyAssignableUnsafe
    + TriviallyMoveAssignableUnsafe
    + TriviallyDestructibleUnsafe
{
}

impl<
    T: TriviallyCopyConstructibleUnsafe
        + TriviallyMoveConstructibleUnsafe
        + TriviallyCopyAssignableUnsafe
        + TriviallyMoveAssignableUnsafe
        + TriviallyDestructibleUnsafe,
> TriviallyCopyableUnsafe for T
{
}

// [meta.help]
pub trait BoolConstant {
    type Negation: BoolConstant;
    type Conjunction<B: BoolConstant>: BoolConstant;
    type Disjunction<B: BoolConstant>: BoolConstant;
    type Conditional<X, Y>;

    fn conditional<X, Y>(x: impl FnOnce() -> X, y: impl FnOnce() -> Y) -> Self::Conditional<X, Y>;
}

// [meta.unary.prop]
pub trait IsNothrowMoveConstructible {
    type Type: BoolConstant;
}

pub trait IsCopyConstructible {
    type Type: BoolConstant;
}

pub struct TrueType;

pub struct FalseType;

impl BoolConstant for TrueType {
    type Negation = FalseType;
    type Conjunction<B: BoolConstant> = B;
    type Disjunction<B: BoolConstant> = TrueType;
    type Conditional<X, Y> = X;

    fn conditional<X, Y>(x: impl FnOnce() -> X, _y: impl FnOnce() -> Y) -> X {
        x()
    }
}

impl BoolConstant for FalseType {
    type Negation = TrueType;
    type Conjunction<B: BoolConstant> = FalseType;
    type Disjunction<B: BoolConstant> = B;
    type Conditional<X, Y> = Y;

    fn conditional<X, Y>(_x: impl FnOnce() -> X, y: impl FnOnce() -> Y) -> Y {
        y()
    }
}

// [meta.logical]
pub type Negation<B> = <B as BoolConstant>::Negation;

pub type Conjunction<A, B> = <A as BoolConstant>::Conjunction<B>;

pub type Disjunction<A, B> = <A as BoolConstant>::Disjunction<B>;

// [meta.trans.ref]
pub trait AddLvalueReference {
    type Type;
}

pub trait AddLvalueReferenceUnsafe {
    type Type;
}

// [forward]: `std::forward<Self &>(v)`.
pub trait ForwardLvalue: AddLvalueReference + ByteRepr + Sized {
    fn forward_lvalue(v: LvalueRef<Self>) -> Self::Type;
}

pub trait ForwardLvalueUnsafe: AddLvalueReferenceUnsafe + Sized {
    /// # Safety
    /// `v` refers to a live object.
    unsafe fn forward_lvalue(v: LvalueRefUnsafe<Self>) -> Self::Type;
}

macro_rules! impl_forward_lvalue {
    ($([$($param:tt)*] $ty:ty),* $(,)?) => {$(
        impl<$($param)*> AddLvalueReference for $ty {
            type Type = LvalueRef<$ty>;
        }

        impl<$($param)*> ForwardLvalue for $ty {
            fn forward_lvalue(v: LvalueRef<$ty>) -> LvalueRef<$ty> {
                v
            }
        }
    )*};
}

macro_rules! impl_forward_lvalue_unsafe {
    ($([$($param:tt)*] $ty:ty),* $(,)?) => {$(
        impl<$($param)*> AddLvalueReferenceUnsafe for $ty {
            type Type = LvalueRefUnsafe<$ty>;
        }

        impl<$($param)*> ForwardLvalueUnsafe for $ty {
            unsafe fn forward_lvalue(v: LvalueRefUnsafe<$ty>) -> LvalueRefUnsafe<$ty> {
                v
            }
        }
    )*};
}

impl_forward_lvalue!(
    [] bool, [] i8, [] i16, [] i32, [] i64, [] isize, [] u8, [] u16, [] u32, [] u64, [] usize,
    [] f32, [] f64, [T: ByteRepr] Ptr<T>,
);

impl_forward_lvalue_unsafe!(
    [] bool, [] i8, [] i16, [] i32, [] i64, [] isize, [] u8, [] u16, [] u32, [] u64, [] usize,
    [] f32, [] f64, [T] *const T, [T] *mut T,
);

pub trait AddRvalueReference {
    type Type;
}

// [meta.trans.other]
pub type Conditional<B, X, Y> = <B as BoolConstant>::Conditional<X, Y>;

pub trait Decay {
    type Type;
}

pub type DecayT<T> = <T as Decay>::Type;

// [expos.only.entity]: decay-copy, `decay_t<T>(std::forward<T>(v))`.
pub trait DecayCopy: Decay {
    fn decay_copy(self) -> Self::Type;
}

pub fn decay_copy<T: DecayCopy>(v: T) -> DecayT<T> {
    v.decay_copy()
}

// [conv.array]: an array decays to the pointer to its first element.
macro_rules! impl_array_decay_copy {
    ($($reference:ty),+ $(,)?) => {$(
        impl<T: crate::ByteRepr> DecayCopy for $reference {
            fn decay_copy(self) -> Ptr<T> {
                self.as_pointer().decay()
            }
        }
    )+};
}

impl_array_decay_copy!(
    LvalueRef<Box<[T]>>,
    LvalueRef<Const<Box<[T]>>>,
    RvalueRef<Box<[T]>>,
    RvalueRef<Const<Box<[T]>>>,
);

pub trait RemoveCvref {
    type Type;
}

// [basic.types.general]
macro_rules! impl_bool_trait {
    ($trait:ident = $value:ty; $([$($param:tt)*] $ty:ty),* $(,)?) => {$(
        impl<$($param)*> $trait for $ty {
            type Type = $value;
        }
    )*};
}

macro_rules! scalar_types {
    ($m:ident!($($args:tt)*)) => {
        $m!(
            $($args)*;
            [] bool,
            [] char,
            [] i8,
            [] i16,
            [] i32,
            [] i64,
            [] i128,
            [] isize,
            [] u8,
            [] u16,
            [] u32,
            [] u64,
            [] u128,
            [] usize,
            [] f32,
            [] f64,
            [T: ?Sized] *const T,
            [T: ?Sized] *mut T,
            [T: crate::ByteRepr] crate::Ptr<T>,
            [T: crate::fn_ptr::FnSig] crate::FnPtr<T>,
        );
    };
}

scalar_types!(impl_bool_trait!(IsNothrowMoveConstructible = TrueType));

scalar_types!(impl_bool_trait!(IsCopyConstructible = TrueType));

scalar_types!(impl_bool_trait!(IsThreeWayComparable = TrueType));

macro_rules! impl_decay {
    ($($([$($param:tt)*] $ty:ty => $decayed:ty),+ $(,)?)?; $($([$($self_param:tt)*] $self_ty:ty),+ $(,)?)?) => {
        $($(impl<$($param)*> Decay for $ty {
            type Type = $decayed;
        })+)?
        $($(impl<$($self_param)*> Decay for $self_ty {
            type Type = $self_ty;
        })+)?
    };
}

scalar_types!(impl_decay!());

impl_decay!(
    [T: Decay] Const<T> => T::Type,
    [T: Decay] Volatile<T> => T::Type,
    [T: Cv<Object: Decay>] LvalueRef<T> => DecayT<T::Object>,
    [T: Cv<Object: Decay>] RvalueRef<T> => DecayT<T::Object>,
    [T: CvUnsafe<Object: Decay>] LvalueRefUnsafe<T> => DecayT<T::Object>,
    [T: CvUnsafe<Object: Decay>] RvalueRefUnsafe<T> => DecayT<T::Object>,
    [T] Box<[T]> => Ptr<T>,
    [T, const N: usize] [T; N] => *mut T;
);

// [array.overview]
impl<T: IsNothrowMoveConstructible, const N: usize> IsNothrowMoveConstructible for [T; N] {
    type Type = T::Type;
}

impl<T: IsCopyConstructible, const N: usize> IsCopyConstructible for [T; N] {
    type Type = T::Type;
}

impl<T: IsNothrowMoveConstructible> IsNothrowMoveConstructible for Box<[T]> {
    type Type = T::Type;
}

impl<T: IsCopyConstructible> IsCopyConstructible for Box<[T]> {
    type Type = T::Type;
}

// [forward]
type MoveIfNoexceptCopies<T> = Conjunction<
    Negation<<T as IsNothrowMoveConstructible>::Type>,
    <T as IsCopyConstructible>::Type,
>;

pub type MoveIfNoexceptType<T> =
    Conditional<MoveIfNoexceptCopies<T>, LvalueRef<Const<T>>, RvalueRef<T>>;

pub type MoveIfNoexceptTypeUnsafe<T> =
    Conditional<MoveIfNoexceptCopies<T>, LvalueRefUnsafe<Const<T>>, RvalueRefUnsafe<T>>;

pub fn move_if_noexcept<T: ByteRepr + IsNothrowMoveConstructible + IsCopyConstructible>(
    src: LvalueRef<T>,
) -> MoveIfNoexceptType<T> {
    let ptr = src.as_pointer();
    <MoveIfNoexceptCopies<T> as BoolConstant>::conditional(
        || LvalueRef::bind(ptr.clone()),
        || RvalueRef::bind(ptr.clone()),
    )
}

pub fn move_if_noexcept_unsafe<T: IsNothrowMoveConstructible + IsCopyConstructible>(
    src: LvalueRefUnsafe<T>,
) -> MoveIfNoexceptTypeUnsafe<T> {
    let ptr = src.as_ptr();
    <MoveIfNoexceptCopies<T> as BoolConstant>::conditional(
        || LvalueRefUnsafe::bind(ptr),
        || RvalueRefUnsafe::bind(ptr),
    )
}

macro_rules! impl_copy_construct_by_clone {
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {
        $crate::impl_copy_construct_by_clone!(refcount: $(<$($param $(: $bound)?),*> $ty),*);
        $crate::impl_copy_construct_by_clone!(unsafe: $(<$($param $(: $bound)?),*> $ty),*);
    };
    (refcount: $(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> $crate::Constructor<($crate::LvalueRef<$crate::Const<Self>>,)> for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
    fn construct(this: $crate::Ptr<Self>, (src,): ($crate::LvalueRef<$crate::Const<Self>>,)) {
                this.write(src.as_pointer().with(Self::clone));
            }
}
    )*};
    (unsafe: $(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> $crate::ConstructorUnsafe<($crate::LvalueRefUnsafe<$crate::Const<Self>>,)> for $ty
        where
            $ty: Clone,
        {
    unsafe fn construct(this: *mut Self, (src,): ($crate::LvalueRefUnsafe<$crate::Const<Self>>,)) {
 let src = src.as_const_ptr();
                unsafe { std::ptr::write(this, (*src).clone()) }
            }
}
    )*};
}
pub(crate) use impl_copy_construct_by_clone;

macro_rules! impl_move_construct_by_clone {
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {
        $crate::impl_move_construct_by_clone!(refcount: $(<$($param $(: $bound)?),*> $ty),*);
        $crate::impl_move_construct_by_clone!(unsafe: $(<$($param $(: $bound)?),*> $ty),*);
    };
    (refcount: $(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> $crate::Constructor<($crate::RvalueRef<Self>,)> for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
    fn construct(this: $crate::Ptr<Self>, (src,): ($crate::RvalueRef<Self>,)) {
                this.write(src.as_pointer().with(Self::clone));
            }
}
    )*};
    (unsafe: $(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> $crate::ConstructorUnsafe<($crate::RvalueRefUnsafe<Self>,)> for $ty
        where
            $ty: Clone,
        {
    unsafe fn construct(this: *mut Self, (src,): ($crate::RvalueRefUnsafe<Self>,)) {
 let src = src.as_ptr();
                unsafe { std::ptr::write(this, (*src).clone()) }
            }
}
    )*};
}
pub(crate) use impl_move_construct_by_clone;

macro_rules! impl_copy_by_clone {
    (refcount: $(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> $crate::CopyAssignable for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
            fn copy_assign(this: $crate::LvalueRef<Self>, src: $crate::LvalueRef<$crate::Const<Self>>) -> $crate::LvalueRef<Self> {
                this.as_pointer().write(src.as_pointer().with(Self::clone));
                this
            }
        }
    )*};
    (unsafe: $(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> $crate::CopyAssignableUnsafe for $ty
        where
            $ty: Clone,
        {
            unsafe fn copy_assign(this: $crate::LvalueRefUnsafe<Self>, src: $crate::LvalueRefUnsafe<$crate::Const<Self>>) -> $crate::LvalueRefUnsafe<Self> {
 let src = src.as_const_ptr();
                unsafe { *this.as_ptr() = (*src).clone() };
                this
            }
        }
    )*};
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {
        $crate::impl_copy_by_clone!(refcount: $(<$($param $(: $bound)?),*> $ty),*);
        $crate::impl_copy_by_clone!(unsafe: $(<$($param $(: $bound)?),*> $ty),*);
    };
}
pub(crate) use impl_copy_by_clone;

macro_rules! impl_move_by_clone {
    (refcount: $(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> $crate::MoveAssignable for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
            fn move_assign(this: $crate::LvalueRef<Self>, src: $crate::RvalueRef<Self>) -> $crate::LvalueRef<Self> {
                this.as_pointer().write(src.as_pointer().with(Self::clone));
                this
            }
        }

        impl<$($param $(: $bound)?),*> $crate::Swappable for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
            fn swap(this: $crate::LvalueRef<Self>, other: $crate::LvalueRef<Self>) {
                this.as_pointer().swap_with(&other.as_pointer(), |p| p.with(Self::clone));
            }
        }
    )*};
    (unsafe: $(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> $crate::MoveAssignableUnsafe for $ty
        where
            $ty: Clone,
        {
            unsafe fn move_assign(this: $crate::LvalueRefUnsafe<Self>, src: $crate::RvalueRefUnsafe<Self>) -> $crate::LvalueRefUnsafe<Self> {
 let src = src.as_ptr();
                unsafe { *this.as_ptr() = (*src).clone() };
                this
            }
        }

        impl<$($param $(: $bound)?),*> $crate::SwappableUnsafe for $ty {
            unsafe fn swap(this: $crate::LvalueRefUnsafe<Self>, other: $crate::LvalueRefUnsafe<Self>) {
                unsafe { std::ptr::swap(this.as_ptr(), other.as_ptr()) }
            }
        }
    )*};
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {
        $crate::impl_move_by_clone!(refcount: $(<$($param $(: $bound)?),*> $ty),*);
        $crate::impl_move_by_clone!(unsafe: $(<$($param $(: $bound)?),*> $ty),*);
    };
}
pub(crate) use impl_move_by_clone;

macro_rules! impl_trivially_copyable_by_clone {
    (refcount: $(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> $crate::TriviallyCopyConstructible for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
            fn trivial_copy(src: &Self) -> Self {
                src.clone()
            }
        }

        impl<$($param $(: $bound)?),*> $crate::TriviallyMoveConstructible for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
            fn trivial_move(src: &mut Self) -> Self {
                src.clone()
            }
        }

        impl<$($param $(: $bound)?),*> $crate::TriviallyCopyAssignable for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
        }

        impl<$($param $(: $bound)?),*> $crate::TriviallyMoveAssignable for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
        }

        impl<$($param $(: $bound)?),*> $crate::Destructible for $ty
        where
            $ty: $crate::ByteRepr,
        {
            fn destroy(_this: $crate::LvalueRef<Self>) {}
        }

        impl<$($param $(: $bound)?),*> $crate::TriviallyDestructible for $ty where $ty: $crate::ByteRepr {}
    )*};
    (unsafe: $(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> $crate::TriviallyCopyConstructibleUnsafe for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
            unsafe fn trivial_copy(src: *const Self) -> Self {
                unsafe { (*src).clone() }
            }
        }

        impl<$($param $(: $bound)?),*> $crate::TriviallyMoveConstructibleUnsafe for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
            unsafe fn trivial_move(src: *mut Self) -> Self {
                unsafe { (*src).clone() }
            }
        }

        impl<$($param $(: $bound)?),*> $crate::TriviallyCopyAssignableUnsafe for $ty
        where
            $ty: Clone,
        {
        }

        impl<$($param $(: $bound)?),*> $crate::TriviallyMoveAssignableUnsafe for $ty
        where
            $ty: Clone,
        {
        }

        impl<$($param $(: $bound)?),*> $crate::DestructibleUnsafe for $ty {
            unsafe fn destroy(_this: $crate::LvalueRefUnsafe<Self>) {}
        }

        impl<$($param $(: $bound)?),*> $crate::TriviallyDestructibleUnsafe for $ty {}
    )*};
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {
        $crate::impl_trivially_copyable_by_clone!(refcount: $(<$($param $(: $bound)?),*> $ty),*);
        $crate::impl_trivially_copyable_by_clone!(unsafe: $(<$($param $(: $bound)?),*> $ty),*);
    };
}
pub(crate) use impl_trivially_copyable_by_clone;

macro_rules! impl_trivial_copy_move {
    (refcount: $(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {
        $crate::impl_copy_construct_by_clone!(refcount: $(<$($param $(: $bound)?),*> $ty),*);
        $crate::impl_move_construct_by_clone!(refcount: $(<$($param $(: $bound)?),*> $ty),*);
        $crate::impl_copy_by_clone!(refcount: $(<$($param $(: $bound)?),*> $ty),*);
        $crate::impl_move_by_clone!(refcount: $(<$($param $(: $bound)?),*> $ty),*);
        $crate::impl_trivially_copyable_by_clone!(refcount: $(<$($param $(: $bound)?),*> $ty),*);
    };
    (refcount: $($ty:ty),* $(,)?) => {
        $crate::impl_trivial_copy_move!(refcount: $(<> $ty),*);
    };
    (unsafe: $(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {
        $crate::impl_copy_construct_by_clone!(unsafe: $(<$($param $(: $bound)?),*> $ty),*);
        $crate::impl_move_construct_by_clone!(unsafe: $(<$($param $(: $bound)?),*> $ty),*);
        $crate::impl_copy_by_clone!(unsafe: $(<$($param $(: $bound)?),*> $ty),*);
        $crate::impl_move_by_clone!(unsafe: $(<$($param $(: $bound)?),*> $ty),*);
        $crate::impl_trivially_copyable_by_clone!(unsafe: $(<$($param $(: $bound)?),*> $ty),*);
    };
    (unsafe: $($ty:ty),* $(,)?) => {
        $crate::impl_trivial_copy_move!(unsafe: $(<> $ty),*);
    };
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {
        $crate::impl_trivial_copy_move!(refcount: $(<$($param $(: $bound)?),*> $ty),*);
        $crate::impl_trivial_copy_move!(unsafe: $(<$($param $(: $bound)?),*> $ty),*);
    };
    ($($ty:ty),* $(,)?) => {
        $crate::impl_trivial_copy_move!($(<> $ty),*);
    };
}
pub(crate) use impl_trivial_copy_move;

// The library types whose move leaves the source empty.
macro_rules! impl_move_by_take {
    (refcount: $(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> $crate::Constructor<($crate::RvalueRef<Self>,)> for $ty
        where
            $ty: Default + $crate::ByteRepr,
        {
    fn construct(this: $crate::Ptr<Self>, (src,): ($crate::RvalueRef<Self>,)) {
                let value = src.as_pointer().with_mut(std::mem::take);
                this.with_mut(|dst| *dst = value);
            }
}

        impl<$($param $(: $bound)?),*> $crate::MoveAssignable for $ty
        where
            $ty: Default + $crate::ByteRepr,
        {
            fn move_assign(this: $crate::LvalueRef<Self>, src: $crate::RvalueRef<Self>) -> $crate::LvalueRef<Self> {
                let value = src.as_pointer().with_mut(std::mem::take);
                this.as_pointer().with_mut(|dst| *dst = value);
                this
            }
        }

        impl<$($param $(: $bound)?),*> $crate::Swappable for $ty
        where
            $ty: Default + $crate::ByteRepr,
        {
            fn swap(this: $crate::LvalueRef<Self>, other: $crate::LvalueRef<Self>) {
                this.as_pointer().swap_with(&other.as_pointer(), |p| p.with_mut(std::mem::take));
            }
        }
    )*};
    (unsafe: $(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> $crate::ConstructorUnsafe<($crate::RvalueRefUnsafe<Self>,)> for $ty
        where
            $ty: Default,
        {
    unsafe fn construct(this: *mut Self, (src,): ($crate::RvalueRefUnsafe<Self>,)) {
 let src = src.as_ptr();
                unsafe { std::ptr::write(this, std::mem::take(&mut *src)) }
            }
}

        impl<$($param $(: $bound)?),*> $crate::MoveAssignableUnsafe for $ty
        where
            $ty: Default,
        {
            unsafe fn move_assign(this: $crate::LvalueRefUnsafe<Self>, src: $crate::RvalueRefUnsafe<Self>) -> $crate::LvalueRefUnsafe<Self> {
 let src = src.as_ptr();
                unsafe { *this.as_ptr() = std::mem::take(&mut *src) };
                this
            }
        }

        impl<$($param $(: $bound)?),*> $crate::SwappableUnsafe for $ty {
            unsafe fn swap(this: $crate::LvalueRefUnsafe<Self>, other: $crate::LvalueRefUnsafe<Self>) {
                unsafe { std::ptr::swap(this.as_ptr(), other.as_ptr()) }
            }
        }
    )*};
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {
        $crate::impl_move_by_take!(refcount: $(<$($param $(: $bound)?),*> $ty),*);
        $crate::impl_move_by_take!(unsafe: $(<$($param $(: $bound)?),*> $ty),*);
    };
}
pub(crate) use impl_move_by_take;

macro_rules! impl_default_by_zeroed {
    ($($ty:ty),* $(,)?) => {$(
        impl $crate::ConstructorUnsafe<()> for $ty {
    unsafe fn construct(this: *mut Self, _: ()) {
                unsafe { std::ptr::write(this, std::mem::zeroed()) }
            }
}

        impl $crate::TriviallyDefaultConstructibleUnsafe for $ty {}

        impl $crate::ZeroInitializationUnsafe for $ty {
            #[inline]
            unsafe fn zero_init() -> Self {
                unsafe { std::mem::zeroed() }
            }
        }
    )*};
}
pub(crate) use impl_default_by_zeroed;

macro_rules! impl_trivially_default_constructible {
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> Constructor<()> for $ty
        where
            $ty: Default + ByteRepr,
        {
    fn construct(this: Ptr<Self>, _: ()) {
                this.write(Self::default());
            }
}

        impl<$($param $(: $bound)?),*> TriviallyDefaultConstructible for $ty where $ty: Default + ByteRepr {}

        impl<$($param $(: $bound)?),*> ConstructorUnsafe<()> for $ty
        where
            $ty: Default,
        {
    unsafe fn construct(this: *mut Self, _: ()) {
                unsafe { std::ptr::write(this, Self::default()) }
            }
}

        impl<$($param $(: $bound)?),*> TriviallyDefaultConstructibleUnsafe for $ty where $ty: Default {}
    )*};
}

impl_trivially_default_constructible!(
    <> (),
    <> bool,
    <> i8,
    <> u8,
    <> i16,
    <> u16,
    <> i32,
    <> u32,
    <> i64,
    <> u64,
    <> i128,
    <> u128,
    <> isize,
    <> usize,
    <> f32,
    <> f64,
    <> AnyPtr,
    <T: ByteRepr> Ptr<T>,
);

impl<T: FnSig> TriviallyDefaultConstructible for FnPtr<T> {}

impl<T: FnSig> TriviallyDefaultConstructibleUnsafe for FnPtr<T> {}

impl<T: TriviallyDefaultConstructible + ByteRepr> TriviallyDefaultConstructible for Box<[T]> {}

impl<T: TriviallyDefaultConstructibleUnsafe, const N: usize> TriviallyDefaultConstructibleUnsafe
    for [T; N]
{
}

impl<T> TriviallyDefaultConstructibleUnsafe for *mut T {}

impl<T> TriviallyDefaultConstructibleUnsafe for *const T {}

impl<T: FnSig> Constructor<()> for FnPtr<T> {
    fn construct(this: Ptr<Self>, _: ()) {
        this.with_mut(|dst| *dst = <Self as ZeroInitialization>::zero_init());
    }
}

impl<T: FnSig> ConstructorUnsafe<()> for FnPtr<T> {
    unsafe fn construct(this: *mut Self, _: ()) {
        unsafe { std::ptr::write(this, <Self as ZeroInitialization>::zero_init()) }
    }
}

impl TriviallyDefaultConstructible for DataMemberPointer {}

impl TriviallyDefaultConstructibleUnsafe for DataMemberPointer {}

impl Constructor<()> for DataMemberPointer {
    fn construct(this: Ptr<Self>, _: ()) {
        this.write(DataMemberPointer::null());
    }
}

impl ConstructorUnsafe<()> for DataMemberPointer {
    unsafe fn construct(this: *mut Self, _: ()) {
        unsafe { std::ptr::write(this, DataMemberPointer::null()) }
    }
}

impl<T: DefaultConstructible + ByteRepr> Constructor<()> for Box<[T]> {
    fn construct(this: Ptr<Self>, _: ()) {
        let len = this.with(|elems| elems.len());
        let dst = this.decay();
        for i in 0..len {
            <T as Constructor<()>>::construct(dst.offset(i), ());
        }
    }
}

impl<A: DefaultConstructible, B: DefaultConstructible> Constructor<()> for CxxPair<A, B> {
    fn construct(this: Ptr<Self>, _: ()) {
        A::construct(crate::field_ptr!(this, first), ());
        B::construct(crate::field_ptr!(this, second), ());
    }
}

impl<A: DefaultConstructibleUnsafe, B: DefaultConstructibleUnsafe> ConstructorUnsafe<()>
    for CxxPairUnsafe<A, B>
{
    unsafe fn construct(this: *mut Self, _: ()) {
        unsafe {
            A::construct(&raw mut (*this).first, ());
            B::construct(&raw mut (*this).second, ());
        }
    }
}

impl<T: DefaultConstructibleUnsafe, const N: usize> ConstructorUnsafe<()> for [T; N] {
    unsafe fn construct(this: *mut Self, _: ()) {
        for elem in unsafe { (*this).iter_mut() } {
            unsafe { <T as ConstructorUnsafe<()>>::construct(elem, ()) }
        }
    }
}

impl<T> ConstructorUnsafe<()> for *mut T {
    unsafe fn construct(this: *mut Self, _: ()) {
        unsafe { std::ptr::write(this, std::ptr::null_mut()) }
    }
}

impl<T> ConstructorUnsafe<()> for *const T {
    unsafe fn construct(this: *mut Self, _: ()) {
        unsafe { std::ptr::write(this, std::ptr::null()) }
    }
}

// A scalar is constructed from a reference to any type that converts to it,
// which includes its copy and move.
macro_rules! impl_scalar_copy_move {
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {
        impl_copy_by_clone!($(<$($param $(: $bound)?),*> $ty),*);
        impl_move_by_clone!($(<$($param $(: $bound)?),*> $ty),*);
        impl_trivially_copyable_by_clone!($(<$($param $(: $bound)?),*> $ty),*);
    };
}

impl_scalar_copy_move!(
    <> bool,
    <> i8,
    <> u8,
    <> i16,
    <> u16,
    <> i32,
    <> u32,
    <> i64,
    <> u64,
    <> isize,
    <> usize,
    <> f32,
    <> f64,
    <T: ByteRepr> Ptr<T>,
    <T> *mut T,
    <T> *const T,
);

// The conversions of a pointer are only in its own model.
impl_copy_construct_by_clone!(unsafe: <T: ByteRepr> Ptr<T>);
impl_move_construct_by_clone!(unsafe: <T: ByteRepr> Ptr<T>);
impl_copy_construct_by_clone!(refcount: <T> *mut T, <T> *const T);
impl_move_construct_by_clone!(refcount: <T> *mut T, <T> *const T);

impl_trivial_copy_move!(
    (),
    i128,
    u128,
    AnyPtr,
    DataMemberPointer,
    crate::VaArg,
    std::rc::Rc<dyn std::any::Any>,
);

// TODO: remove Clone from LvalueRef and RvalueRef.
impl<A: CopyAssignable + ByteRepr, B: CopyAssignable + ByteRepr> CopyAssignable for CxxPair<A, B> {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        let (a, b) = pair_members(&this.as_pointer());
        let (src_a, src_b) = pair_members(&src.as_pointer());
        A::copy_assign(LvalueRef::bind(a), LvalueRef::bind(src_a));
        B::copy_assign(LvalueRef::bind(b), LvalueRef::bind(src_b));
        this
    }
}

impl<A: MoveAssignable + ByteRepr, B: MoveAssignable + ByteRepr> MoveAssignable for CxxPair<A, B> {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        let (a, b) = pair_members(&this.as_pointer());
        let (src_a, src_b) = pair_members(&src.as_pointer());
        A::move_assign(LvalueRef::bind(a), RvalueRef::bind(src_a));
        B::move_assign(LvalueRef::bind(b), RvalueRef::bind(src_b));
        this
    }
}

impl<A: Swappable, B: Swappable> Swappable for CxxPair<A, B> {
    fn swap(this: LvalueRef<Self>, other: LvalueRef<Self>) {
        let (a, b) = pair_members(&this.as_pointer());
        let (other_a, other_b) = pair_members(&other.as_pointer());
        A::swap(LvalueRef::bind(a), LvalueRef::bind(other_a));
        B::swap(LvalueRef::bind(b), LvalueRef::bind(other_b));
    }
}

fn pair_members<A: ByteRepr, B: ByteRepr>(pair: &Ptr<CxxPair<A, B>>) -> (Ptr<A>, Ptr<B>) {
    (
        crate::field_ptr!(pair, first),
        crate::field_ptr!(pair, second),
    )
}

impl<A: CopyAssignableUnsafe, B: CopyAssignableUnsafe> CopyAssignableUnsafe
    for CxxPairUnsafe<A, B>
{
    unsafe fn copy_assign(
        this: LvalueRefUnsafe<Self>,
        src: LvalueRefUnsafe<Const<Self>>,
    ) -> LvalueRefUnsafe<Self> {
        let (dst, src) = (this.as_ptr(), src.as_const_ptr());
        unsafe {
            A::copy_assign(
                LvalueRefUnsafe::bind(&raw mut (*dst).first),
                LvalueRefUnsafe::bind(&raw const (*src).first),
            );
            B::copy_assign(
                LvalueRefUnsafe::bind(&raw mut (*dst).second),
                LvalueRefUnsafe::bind(&raw const (*src).second),
            );
        }
        this
    }
}

impl<A: MoveAssignableUnsafe, B: MoveAssignableUnsafe> MoveAssignableUnsafe
    for CxxPairUnsafe<A, B>
{
    unsafe fn move_assign(
        this: LvalueRefUnsafe<Self>,
        src: RvalueRefUnsafe<Self>,
    ) -> LvalueRefUnsafe<Self> {
        let (dst, src) = (this.as_ptr(), src.as_ptr());
        unsafe {
            A::move_assign(
                LvalueRefUnsafe::bind(&raw mut (*dst).first),
                RvalueRefUnsafe::bind(&raw mut (*src).first),
            );
            B::move_assign(
                LvalueRefUnsafe::bind(&raw mut (*dst).second),
                RvalueRefUnsafe::bind(&raw mut (*src).second),
            );
        }
        this
    }
}

impl<A, B> SwappableUnsafe for CxxPairUnsafe<A, B> {
    unsafe fn swap(this: LvalueRefUnsafe<Self>, other: LvalueRefUnsafe<Self>) {
        unsafe { std::ptr::swap(this.as_ptr(), other.as_ptr()) }
    }
}

impl<A: TriviallyCopyConstructible, B: TriviallyCopyConstructible> TriviallyCopyConstructible
    for CxxPair<A, B>
{
    fn trivial_copy(src: &Self) -> Self {
        CxxPair {
            first: A::trivial_copy(&src.first),
            second: B::trivial_copy(&src.second),
        }
    }
}

impl<A: TriviallyMoveConstructible, B: TriviallyMoveConstructible> TriviallyMoveConstructible
    for CxxPair<A, B>
{
    fn trivial_move(src: &mut Self) -> Self {
        CxxPair {
            first: A::trivial_move(&mut src.first),
            second: B::trivial_move(&mut src.second),
        }
    }
}

impl<A: TriviallyCopyConstructibleUnsafe, B: TriviallyCopyConstructibleUnsafe>
    TriviallyCopyConstructibleUnsafe for CxxPairUnsafe<A, B>
where
    A: Clone,
    B: Clone,
{
    unsafe fn trivial_copy(src: *const Self) -> Self {
        unsafe {
            CxxPairUnsafe {
                first: A::trivial_copy(&raw const (*src).first),
                second: B::trivial_copy(&raw const (*src).second),
            }
        }
    }
}

impl<A: TriviallyMoveConstructibleUnsafe, B: TriviallyMoveConstructibleUnsafe>
    TriviallyMoveConstructibleUnsafe for CxxPairUnsafe<A, B>
where
    A: Clone,
    B: Clone,
{
    unsafe fn trivial_move(src: *mut Self) -> Self {
        unsafe {
            CxxPairUnsafe {
                first: A::trivial_move(&raw mut (*src).first),
                second: B::trivial_move(&raw mut (*src).second),
            }
        }
    }
}

impl<A: TriviallyCopyAssignable + ByteRepr, B: TriviallyCopyAssignable + ByteRepr>
    TriviallyCopyAssignable for CxxPair<A, B>
{
}

impl<A: TriviallyMoveAssignable + ByteRepr, B: TriviallyMoveAssignable + ByteRepr>
    TriviallyMoveAssignable for CxxPair<A, B>
{
}

impl<A: TriviallyCopyAssignableUnsafe, B: TriviallyCopyAssignableUnsafe>
    TriviallyCopyAssignableUnsafe for CxxPairUnsafe<A, B>
{
}

impl<A: TriviallyMoveAssignableUnsafe, B: TriviallyMoveAssignableUnsafe>
    TriviallyMoveAssignableUnsafe for CxxPairUnsafe<A, B>
{
}

// TODO: destroy the members; this destructor does nothing.
impl<A: ByteRepr, B: ByteRepr> Destructible for CxxPair<A, B> {
    fn destroy(_this: LvalueRef<Self>) {}
}

impl<A: TriviallyDestructible, B: TriviallyDestructible> TriviallyDestructible for CxxPair<A, B> {}

// TODO: destroy the members; this destructor does nothing.
impl<A, B> DestructibleUnsafe for CxxPairUnsafe<A, B> {
    unsafe fn destroy(_this: LvalueRefUnsafe<Self>) {}
}

impl<A: TriviallyDestructibleUnsafe, B: TriviallyDestructibleUnsafe> TriviallyDestructibleUnsafe
    for CxxPairUnsafe<A, B>
{
}

impl<T: FnSig> Constructor<(RvalueRef<Self>,)> for FnPtr<T> {
    fn construct(this: Ptr<Self>, (src,): (RvalueRef<Self>,)) {
        let value = src.as_pointer().with(FnPtr::move_from);
        this.with_mut(|dst| *dst = value);
    }
}

impl<T: FnSig> TriviallyMoveConstructible for FnPtr<T> {
    fn trivial_move(src: &mut Self) -> Self {
        src.move_from()
    }
}

impl<T: FnSig> Constructor<(LvalueRef<Const<Self>>,)> for FnPtr<T> {
    fn construct(this: Ptr<Self>, (src,): (LvalueRef<Const<Self>>,)) {
        let value = src.as_pointer().with(FnPtr::copy_from);
        this.with_mut(|dst| *dst = value);
    }
}

impl<T: FnSig> TriviallyCopyConstructible for FnPtr<T> {
    fn trivial_copy(src: &Self) -> Self {
        src.copy_from()
    }
}

impl<T: FnSig> MoveAssignable for FnPtr<T> {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        <Self as Constructor<(RvalueRef<Self>,)>>::construct(this.as_pointer(), (src,));
        this
    }
}

impl<T: FnSig> TriviallyMoveAssignable for FnPtr<T> {}

impl<T: FnSig> CopyAssignable for FnPtr<T> {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        <Self as Constructor<(LvalueRef<Const<Self>>,)>>::construct(this.as_pointer(), (src,));
        this
    }
}

impl<T: FnSig> TriviallyCopyAssignable for FnPtr<T> {}

impl<T: FnSig> Swappable for FnPtr<T> {
    fn swap(this: LvalueRef<Self>, other: LvalueRef<Self>) {
        this.as_pointer()
            .swap_with(&other.as_pointer(), |p| p.with(FnPtr::move_from));
    }
}

impl<T: FnSig> SwappableUnsafe for FnPtr<T> {
    unsafe fn swap(this: LvalueRefUnsafe<Self>, other: LvalueRefUnsafe<Self>) {
        unsafe { std::ptr::swap(this.as_ptr(), other.as_ptr()) }
    }
}

impl<T: FnSig> ConstructorUnsafe<(RvalueRefUnsafe<Self>,)> for FnPtr<T> {
    unsafe fn construct(this: *mut Self, (src,): (crate::RvalueRefUnsafe<Self>,)) {
        let src = src.as_ptr();
        unsafe { std::ptr::write(this, (*src).move_from()) }
    }
}

impl<T: FnSig> ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for FnPtr<T> {
    unsafe fn construct(this: *mut Self, (src,): (crate::LvalueRefUnsafe<crate::Const<Self>>,)) {
        let src = src.as_const_ptr();
        unsafe { std::ptr::write(this, (*src).copy_from()) }
    }
}

impl<T: FnSig> TriviallyMoveConstructibleUnsafe for FnPtr<T> {
    unsafe fn trivial_move(src: *mut Self) -> Self {
        unsafe { (*src).move_from() }
    }
}

impl<T: FnSig> TriviallyCopyConstructibleUnsafe for FnPtr<T> {
    unsafe fn trivial_copy(src: *const Self) -> Self {
        unsafe { (*src).copy_from() }
    }
}

impl<T: FnSig> MoveAssignableUnsafe for FnPtr<T> {
    unsafe fn move_assign(
        this: crate::LvalueRefUnsafe<Self>,
        src: crate::RvalueRefUnsafe<Self>,
    ) -> crate::LvalueRefUnsafe<Self> {
        let src = src.as_ptr();
        unsafe { *this.as_ptr() = (*src).move_from() };
        this
    }
}

impl<T: FnSig> CopyAssignableUnsafe for FnPtr<T> {
    unsafe fn copy_assign(
        this: crate::LvalueRefUnsafe<Self>,
        src: crate::LvalueRefUnsafe<crate::Const<Self>>,
    ) -> crate::LvalueRefUnsafe<Self> {
        let src = src.as_const_ptr();
        unsafe { *this.as_ptr() = (*src).copy_from() };
        this
    }
}

impl<T: FnSig> TriviallyMoveAssignableUnsafe for FnPtr<T> {}

impl<T: FnSig> TriviallyCopyAssignableUnsafe for FnPtr<T> {}

fn construct_elems<T: ZeroInitialization + ByteRepr>(
    this: &Ptr<Box<[T]>>,
    src: &Ptr<Box<[T]>>,
    construct: fn(Ptr<T>, Ptr<T>),
) {
    let len = src.with(|elems| elems.len());
    this.with_mut(|elems| *elems = (0..len).map(|_| T::zero_init()).collect());
    let (dst, src) = (this.decay(), src.decay());
    for i in 0..len {
        construct(dst.offset(i), src.offset(i));
    }
}

fn assign_elems<T: ByteRepr>(
    this: &Ptr<Box<[T]>>,
    src: &Ptr<Box<[T]>>,
    assign: fn(Ptr<T>, Ptr<T>) -> Ptr<T>,
) -> Ptr<Box<[T]>> {
    let len = src.with(|elems| elems.len());
    let (dst, src) = (this.decay(), src.decay());
    for i in 0..len {
        assign(dst.offset(i), src.offset(i));
    }
    this.clone()
}

impl<T: MoveConstructible + ZeroInitialization + ByteRepr> Constructor<(RvalueRef<Self>,)>
    for Box<[T]>
{
    fn construct(this: Ptr<Self>, (src,): (RvalueRef<Self>,)) {
        construct_elems(&this, &src.as_pointer(), |dst, src| {
            <T as Constructor<(RvalueRef<T>,)>>::construct(dst, (RvalueRef::bind(src),))
        });
    }
}

impl<T: TriviallyMoveConstructible + ZeroInitialization + ByteRepr> TriviallyMoveConstructible
    for Box<[T]>
{
    fn trivial_move(src: &mut Self) -> Self {
        src.iter_mut().map(T::trivial_move).collect()
    }
}

impl<T: CopyConstructible + ZeroInitialization + ByteRepr> Constructor<(LvalueRef<Const<Self>>,)>
    for Box<[T]>
{
    fn construct(this: Ptr<Self>, (src,): (LvalueRef<Const<Self>>,)) {
        construct_elems(&this, &src.as_pointer(), |dst, src| {
            <T as Constructor<(LvalueRef<Const<T>>,)>>::construct(dst, (LvalueRef::bind(src),))
        });
    }
}

impl<T: TriviallyCopyConstructible + ZeroInitialization + ByteRepr> TriviallyCopyConstructible
    for Box<[T]>
{
    fn trivial_copy(src: &Self) -> Self {
        src.iter().map(T::trivial_copy).collect()
    }
}

impl<T: MoveAssignable + ByteRepr> MoveAssignable for Box<[T]> {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        assign_elems(&this.as_pointer(), &src.as_pointer(), |dst, src| {
            T::move_assign(LvalueRef::bind(dst), RvalueRef::bind(src)).as_pointer()
        });
        this
    }
}

impl<T: TriviallyMoveAssignable + ByteRepr> TriviallyMoveAssignable for Box<[T]> {}

impl<T: CopyAssignable + ByteRepr> CopyAssignable for Box<[T]> {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        assign_elems(&this.as_pointer(), &src.as_pointer(), |dst, src| {
            T::copy_assign(LvalueRef::bind(dst), LvalueRef::bind(src)).as_pointer()
        });
        this
    }
}

impl<T: TriviallyCopyAssignable + ByteRepr> TriviallyCopyAssignable for Box<[T]> {}

impl<T: Swappable + ByteRepr> Swappable for Box<[T]> {
    fn swap(this: LvalueRef<Self>, other: LvalueRef<Self>) {
        let other = other.as_pointer();
        let len = other.with(|elems| elems.len());
        let (dst, src) = (this.as_pointer().decay(), other.decay());
        for i in 0..len {
            T::swap(
                LvalueRef::bind(dst.offset(i)),
                LvalueRef::bind(src.offset(i)),
            );
        }
    }
}

impl<T: SwappableUnsafe, const N: usize> SwappableUnsafe for [T; N] {
    unsafe fn swap(this: LvalueRefUnsafe<Self>, other: LvalueRefUnsafe<Self>) {
        let other = other.as_ptr() as *mut T;
        let this = this.as_ptr() as *mut T;
        for i in 0..N {
            unsafe {
                T::swap(
                    LvalueRefUnsafe::bind(this.add(i)),
                    LvalueRefUnsafe::bind(other.add(i)),
                )
            }
        }
    }
}

impl<T: MoveConstructibleUnsafe, const N: usize> ConstructorUnsafe<(RvalueRefUnsafe<Self>,)>
    for [T; N]
{
    unsafe fn construct(this: *mut Self, (src,): (crate::RvalueRefUnsafe<Self>,)) {
        let src = src.as_ptr();
        let src = src as *mut T;
        for (i, elem) in unsafe { (*this).iter_mut() }.enumerate() {
            unsafe {
                <T as ConstructorUnsafe<(RvalueRefUnsafe<T>,)>>::construct(
                    elem,
                    (RvalueRefUnsafe::bind(src.add(i)),),
                )
            }
        }
    }
}

impl<T: CopyConstructibleUnsafe, const N: usize> ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)>
    for [T; N]
{
    unsafe fn construct(this: *mut Self, (src,): (crate::LvalueRefUnsafe<crate::Const<Self>>,)) {
        let src = src.as_const_ptr();
        let src = src as *const T;
        for (i, elem) in unsafe { (*this).iter_mut() }.enumerate() {
            unsafe {
                <T as ConstructorUnsafe<(LvalueRefUnsafe<Const<T>>,)>>::construct(
                    elem,
                    (LvalueRefUnsafe::bind(src.add(i)),),
                )
            }
        }
    }
}

impl<T: TriviallyMoveConstructibleUnsafe, const N: usize> TriviallyMoveConstructibleUnsafe
    for [T; N]
{
    unsafe fn trivial_move(src: *mut Self) -> Self {
        let src = src as *mut T;
        std::array::from_fn(|i| unsafe { T::trivial_move(src.add(i)) })
    }
}

impl<T: TriviallyCopyConstructibleUnsafe, const N: usize> TriviallyCopyConstructibleUnsafe
    for [T; N]
{
    unsafe fn trivial_copy(src: *const Self) -> Self {
        let src = src as *const T;
        std::array::from_fn(|i| unsafe { T::trivial_copy(src.add(i)) })
    }
}

impl<T: MoveAssignableUnsafe, const N: usize> MoveAssignableUnsafe for [T; N] {
    unsafe fn move_assign(
        this: crate::LvalueRefUnsafe<Self>,
        src: crate::RvalueRefUnsafe<Self>,
    ) -> crate::LvalueRefUnsafe<Self> {
        let src = src.as_ptr();
        let src = src as *mut T;
        for (i, elem) in unsafe { (*this.as_ptr()).iter_mut() }.enumerate() {
            unsafe {
                T::move_assign(
                    crate::LvalueRefUnsafe::bind(elem),
                    crate::RvalueRefUnsafe::bind(src.add(i)),
                )
            };
        }
        this
    }
}

impl<T: CopyAssignableUnsafe, const N: usize> CopyAssignableUnsafe for [T; N] {
    unsafe fn copy_assign(
        this: crate::LvalueRefUnsafe<Self>,
        src: crate::LvalueRefUnsafe<crate::Const<Self>>,
    ) -> crate::LvalueRefUnsafe<Self> {
        let src = src.as_const_ptr();
        let src = src as *const T;
        for (i, elem) in unsafe { (*this.as_ptr()).iter_mut() }.enumerate() {
            unsafe {
                T::copy_assign(
                    crate::LvalueRefUnsafe::bind(elem),
                    crate::LvalueRefUnsafe::bind(src.add(i)),
                )
            };
        }
        this
    }
}

impl<T: TriviallyMoveAssignableUnsafe, const N: usize> TriviallyMoveAssignableUnsafe for [T; N] {}

impl<T: TriviallyCopyAssignableUnsafe, const N: usize> TriviallyCopyAssignableUnsafe for [T; N] {}
