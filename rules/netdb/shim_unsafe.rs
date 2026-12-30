// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

crate::impl_trivial_copy_move!(unsafe: ::libc::addrinfo,);

crate::impl_default_by_zeroed!(::libc::addrinfo,);
