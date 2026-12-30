// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![forbid(unsafe_code)]

use crate::{
    ByteRepr, Const, Constructor, CopyAssignable, Destructible, LvalueRef, MoveAssignable, Ptr,
    RvalueRef, ZeroInitialization,
};

// std::initializer_list<T> in the refcount model: a view of an array of
// constant elements, which its copies share ([support.initlist]/1).
pub struct CxxInitializerList<T: ByteRepr> {
    elems: Ptr<T>,
    len: usize,
}

impl<T: ByteRepr> CxxInitializerList<T> {
    pub fn new(elems: Ptr<T>, len: usize) -> Self {
        Self { elems, len }
    }

    fn empty() -> Self {
        Self::new(Ptr::null(), 0)
    }

    pub fn size(this: LvalueRef<Const<Self>>) -> usize
    where
        T: ByteRepr,
    {
        this.as_pointer().with(|l| l.len)
    }

    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<T>
    where
        T: ByteRepr,
    {
        this.as_pointer().with(|l| l.elems.clone())
    }

    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<T>
    where
        T: ByteRepr,
    {
        this.as_pointer().with(|l| l.elems.offset(l.len))
    }

    fn shared(this: LvalueRef<Const<Self>>) -> Self
    where
        T: ByteRepr,
    {
        this.as_pointer().with(Self::clone)
    }
}

impl<T: ByteRepr> ZeroInitialization for CxxInitializerList<T> {
    fn zero_init() -> Self {
        Self::empty()
    }
}

impl<T: ByteRepr> ByteRepr for CxxInitializerList<T> {}

// TODO: remove, once records and copies of library objects use
// CopyConstructible instead of Clone.
impl<T: ByteRepr> Clone for CxxInitializerList<T> {
    fn clone(&self) -> Self {
        Self::new(self.elems.clone(), self.len)
    }
}

impl<T: ByteRepr> Destructible for CxxInitializerList<T> {
    fn destroy(_this: LvalueRef<Self>) {}
}

impl<T: ByteRepr> Constructor<()> for CxxInitializerList<T> {
    fn construct(this: Ptr<Self>, _: ()) {
        this.write(Self::empty());
    }
}

impl<T: ByteRepr> Constructor<(LvalueRef<Const<Self>>,)> for CxxInitializerList<T> {
    fn construct(this: Ptr<Self>, (src,): (LvalueRef<Const<Self>>,)) {
        this.write(Self::shared(LvalueRef::bind(src.as_pointer())));
    }
}

impl<T: ByteRepr> Constructor<(RvalueRef<Self>,)> for CxxInitializerList<T> {
    fn construct(this: Ptr<Self>, (src,): (RvalueRef<Self>,)) {
        this.write(Self::shared(LvalueRef::bind(src.as_pointer())));
    }
}

impl<T: ByteRepr> CopyAssignable for CxxInitializerList<T> {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        this.as_pointer()
            .write(Self::shared(LvalueRef::bind(src.as_pointer())));
        this
    }
}

impl<T: ByteRepr> MoveAssignable for CxxInitializerList<T> {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        this.as_pointer()
            .write(Self::shared(LvalueRef::bind(src.as_pointer())));
        this
    }
}
