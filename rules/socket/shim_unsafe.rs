// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

crate::impl_trivial_copy_move!(unsafe:
    ::libc::sockaddr,
    ::libc::sockaddr_in,
    ::libc::sockaddr_in6,
    ::libc::sockaddr_un,
    ::libc::sockaddr_storage,
);

crate::impl_default_by_zeroed!(
    ::libc::sockaddr,
    ::libc::sockaddr_in,
    ::libc::sockaddr_in6,
    ::libc::sockaddr_un,
    ::libc::sockaddr_storage,
);
