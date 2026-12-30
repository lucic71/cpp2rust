// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

crate::impl_trivial_copy_move!(unsafe: ::libc::tm, ::libc::timeval, ::libc::timespec,);

crate::impl_default_by_zeroed!(::libc::tm, ::libc::timeval, ::libc::timespec,);
