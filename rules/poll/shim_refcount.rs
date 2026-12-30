// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![forbid(unsafe_code)]

use crate::{
    ByteRepr, CopyConstructible, DefaultConstructible, MoveConstructible, Record, Swappable,
    TriviallyCopyable, TriviallyDefaultConstructible, ZeroInitialization,
};
use std::mem::{offset_of, size_of};

#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(size_of::<::libc::pollfd>())]
pub struct Pollfd {
    #[offset(offset_of!(::libc::pollfd, fd))]
    pub fd: i32,
    #[offset(offset_of!(::libc::pollfd, events))]
    pub events: i16,
    #[offset(offset_of!(::libc::pollfd, revents))]
    pub revents: i16,
}

impl ByteRepr for ::libc::pollfd {}

crate::impl_trivial_copy_move!(refcount: ::libc::pollfd,);
