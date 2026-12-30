// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    ByteRepr, Const, ConstructorUnsafe, CopyAssignableUnsafe, DestructibleUnsafe, LvalueRefUnsafe,
    MoveAssignableUnsafe, RvalueRefUnsafe, ZeroInitializationUnsafe,
};

// std::initializer_list<T> in the unsafe model.
pub struct CxxInitializerListUnsafe<T> {
    elems: *const T,
    len: usize,
}

impl<T> CxxInitializerListUnsafe<T> {
    pub fn new(elems: *const T, len: usize) -> Self {
        Self { elems, len }
    }

    fn empty() -> Self {
        Self {
            elems: std::ptr::null(),
            len: 0,
        }
    }

    /// # Safety
    /// `this` points to a live list.
    pub unsafe fn size(this: LvalueRefUnsafe<Const<Self>>) -> usize {
        unsafe { (*this.as_const_ptr()).len }
    }

    /// # Safety
    /// `this` points to a live list.
    pub unsafe fn begin(this: LvalueRefUnsafe<Const<Self>>) -> *const T {
        unsafe { (*this.as_const_ptr()).elems }
    }

    /// # Safety
    /// `this` points to a live list.
    pub unsafe fn end(this: LvalueRefUnsafe<Const<Self>>) -> *const T {
        let list = unsafe { &*this.as_const_ptr() };
        list.elems.wrapping_add(list.len)
    }
}

impl<T> ZeroInitializationUnsafe for CxxInitializerListUnsafe<T> {
    unsafe fn zero_init() -> Self {
        Self::empty()
    }
}

impl<T: 'static> ByteRepr for CxxInitializerListUnsafe<T> {}

// TODO: remove, once records and copies of library objects use
// CopyConstructible instead of Clone.
impl<T> Clone for CxxInitializerListUnsafe<T> {
    fn clone(&self) -> Self {
        Self {
            elems: self.elems,
            len: self.len,
        }
    }
}

impl<T> DestructibleUnsafe for CxxInitializerListUnsafe<T> {
    unsafe fn destroy(_this: LvalueRefUnsafe<Self>) {}
}

impl<T> ConstructorUnsafe<()> for CxxInitializerListUnsafe<T> {
    unsafe fn construct(this: *mut Self, _: ()) {
        unsafe { this.write(Self::empty()) }
    }
}

impl<T> ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for CxxInitializerListUnsafe<T> {
    unsafe fn construct(this: *mut Self, (src,): (LvalueRefUnsafe<Const<Self>>,)) {
        unsafe { this.write((*src.as_const_ptr()).clone()) }
    }
}

impl<T> ConstructorUnsafe<(RvalueRefUnsafe<Self>,)> for CxxInitializerListUnsafe<T> {
    unsafe fn construct(this: *mut Self, (src,): (RvalueRefUnsafe<Self>,)) {
        unsafe { this.write((*src.as_ptr()).clone()) }
    }
}

impl<T> CopyAssignableUnsafe for CxxInitializerListUnsafe<T> {
    unsafe fn copy_assign(
        this: LvalueRefUnsafe<Self>,
        src: LvalueRefUnsafe<Const<Self>>,
    ) -> LvalueRefUnsafe<Self> {
        unsafe { this.as_ptr().write((*src.as_const_ptr()).clone()) };
        this
    }
}

impl<T> MoveAssignableUnsafe for CxxInitializerListUnsafe<T> {
    unsafe fn move_assign(
        this: LvalueRefUnsafe<Self>,
        src: RvalueRefUnsafe<Self>,
    ) -> LvalueRefUnsafe<Self> {
        unsafe { this.as_ptr().write((*src.as_ptr()).clone()) };
        this
    }
}
