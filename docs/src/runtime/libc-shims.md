# libc Shims

> [!NOTE]
>
> Nothing on this page is part of the core. The shims are defined in
> `rules/<dir>/shim_refcount.rs`, next to the rules that use them, and are
> compiled into `libcc2rs` by its build script (see
> [Overview](./overview.md#the-core-and-the-rules)). The page is a guide to how
> a shim is built on the core. The only shim that the core itself names is
> `CFile` (see [I/O and Formatting](./io.md#c-streams)).

libc structs hold raw pointers, which are incompatible with the refcounted
pointers the refcount model uses, so a libc struct cannot be used directly. The
shim files therefore define Rust counterparts for the libc types translated
programs use. A shim struct mirrors its C struct member by member, like a
translated struct: fields are stored inline, and an array member is a
`Box<[T]>` (see [Boxing](../codegen/types/boxing.md)). A shim converts to or
from the underlying libc or nix type at the call boundary.

`Stat` is a typical shim:

```rust
// rules/stat/shim_refcount.rs
#[derive(
    Clone,
    Record,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
// The fields have the sizes of those of libc::stat only in x86-64 Linux.
#[cfg_attr(
    all(target_os = "linux", target_arch = "x86_64"),
    derive(ByteRepr),
    byte_size(size_of::<::libc::stat>())
)]
pub struct Stat {
    #[offset(offset_of!(::libc::stat, st_dev))]
    pub st_dev: u64,
    #[offset(offset_of!(::libc::stat, st_ino))]
    pub st_ino: u64,
    // ...
    #[offset(offset_of!(::libc::stat, st_size))]
    pub st_size: i64,
}

impl Stat {
    pub fn from_libc(s: &::libc::stat) -> Self { /* ... */ }
}
```

A `stat` call in the source program becomes a `nix::sys::stat::stat` call. On
success nix returns a raw `libc::stat`, so the result goes through
`Stat::from_libc` before it is written into the translated struct:

```c
struct stat st;
if (stat("/tmp", &st) != 0)
  return 1;
```

```rust
let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
if ({
    let mut __tmp_0 = { (st.as_pointer()) };
    match (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"/tmp").bind_lvalue()))
        .with_c_bytes(nix::sys::stat::stat)
    {
        Ok(__s) => {
            ((__tmp_0).clone()).with_mut(|__st| *__st = Stat::from_libc(&__s));
            0
        }
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    }
} != 0)
{
    return 1;
}
```

Like translated structs, shims derive `Record`, so that pointers to their fields
can be taken (see [Pointers to fields](./rc.md#pointers-to-fields)), and the
requirement traits that a C struct satisfies, so that they can be
zero-initialized, copied and read with `Ptr::read`. The offsets
of the fields are those of the libc struct, given by `offset_of!`, and their
`ByteRepr` gives the size of the libc struct, which locates the fields of the
elements of an array of shims, like an array of `pollfd`. The `sockaddr` family,
whose byte representation has a layout of its own, uses the offsets of that
layout.

## The shim files

Each shim lives next to the rules that use it, as
`rules/<dir>/shim_refcount.rs`. The libcc2rs build script finds every such file
and includes it in the crate, re-exported at the crate root, so a shim refers to
other runtime items through `crate::` and translated code reaches it as
`libcc2rs::Stat`. The refcount shim files of the libc types start with
`#![forbid(unsafe_code)]`.

The unsafe model needs no counterpart types: it uses the `libc` structs
themselves and calls libc directly. A `rules/<dir>/shim_unsafe.rs` next to a
libc shim only gives the `libc` struct the requirement traits that the unsafe
model asks of a C struct:

```rust
// rules/stat/shim_unsafe.rs
crate::impl_trivial_copy_move!(unsafe: ::libc::stat,);

crate::impl_default_by_zeroed!(::libc::stat,);
```

```rust
let mut st: ::libc::stat = std::mem::zeroed();
if ((libc::stat(
    ((c"/tmp".as_ptr().cast_mut()).cast_const()),
    (&mut st as *mut ::libc::stat),
)) != (0))
{
    return 1;
}
```

The rule directories with libc shims (other rule directories have shims for C++
library types, such as `vector`, `map` and `iterator_category`):

| Rule dir  | C types                                                                                          |
| --------- | ------------------------------------------------------------------------------------------------ |
| `stdio`   | `FILE` (`CFile`)                                                                                 |
| `dirent`  | `struct dirent`, `DIR` (`Dirent`, `CDir`)                                                        |
| `select`  | `fd_set` (`CFdSet`)                                                                              |
| `ifaddrs` | `struct ifaddrs` (`Ifaddrs`)                                                                     |
| `ip`      | `struct in_addr`, `struct in6_addr` (`InAddr`, `In6Addr`)                                        |
| `netdb`   | `struct addrinfo` (`Addrinfo`)                                                                   |
| `poll`    | `struct pollfd` (`Pollfd`)                                                                       |
| `pwd`     | `struct passwd` (`Passwd`)                                                                       |
| `socket`  | the `sockaddr` family (`Sockaddr`, `SockaddrIn`, `SockaddrIn6`, `SockaddrUn`, `SockaddrStorage`) |
| `stat`    | `struct stat` (`Stat`)                                                                           |
| `termios` | `struct termios`, `struct winsize` (`Termios`, `Winsize`)                                        |
| `time`    | `struct tm`, `struct timeval`, `struct timespec` (`Tm`, `Timeval`, `Timespec`)                   |

Most shims are plain data plus conversions like `Stat`. `CFile` carries the
stdio stream logic (see [I/O and Formatting](./io.md)), and the `time` shims
convert through the `jiff` crate. `CFdSet` and the `sockaddr` family need more
than a field-by-field mirror and are described in their own sections below.

Each shim file also gives the raw `libc` struct it mirrors an empty `ByteRepr`
impl (`impl ByteRepr for ::libc::stat {}`), whose methods panic. These exist so
that the generated `ByteRepr` implementation of a translated struct with a libc
struct member still compiles; reinterpreting such a struct is not supported.

## CFdSet

nix has its own `FdSet`, but it is stricter than the C one: it ties the set to
the lifetimes of the descriptors it holds. A C `fd_set` is just a set of
integers that accepts anything; whether the descriptors are valid is only
checked by the `select` call that eventually receives the set. `CFdSet` keeps
the C behavior by storing plain integers, and the `select` rule builds the nix
`FdSet` from it at call time. The `FD_ZERO`, `FD_SET`, `FD_CLR` and `FD_ISSET`
macros become calls of its `zero`, `set`, `clr` and `isset` methods:

```c
fd_set rs;
FD_ZERO(&rs);
FD_SET(fd, &rs);
```

```rust
let rs: Value<CFdSet> = Rc::new(RefCell::new(Default::default()));
(rs.as_pointer()).with_mut(|__s| __s.zero());
(rs.as_pointer()).with_mut(|__s| __s.set((fd)));
```

## The sockaddr family

C socket code reinterprets one address struct as another: the program fills in a
`struct sockaddr_in`, passes it to `bind` as a `struct sockaddr *`, and casts
back to the concrete type on the way out of `accept`. The address shims keep
this pattern working by implementing [`ByteRepr`](./reinterpret.md) with the
exact byte layout of their C structs: the family in the first two bytes, the
remaining members at their C offsets. A cast in the source program becomes a
[`reinterpret_cast`](./reinterpret.md) on the refcounted pointer, which reads
the struct through that byte layout as the target type, so any member of the
family can be viewed as any other, exactly as in C:

```c
struct sockaddr_in sin;
sin.sin_family = AF_INET;
bind(fd, (struct sockaddr *)&sin, sizeof(sin));
```

```rust
let sin: Value<libcc2rs::SockaddrIn> = Rc::new(RefCell::new(Default::default()));
(*sin.borrow_mut()).sin_family = 2_u16;
match Sockaddr::decode(
    &((sin.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>()),
    (16usize as libc::socklen_t),
) {
    Some(__addr) => match nix::sys::socket::bind((fd), &*__addr) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    },
    None => {
        libcc2rs::cpp2rust_errno().write(::libc::EAFNOSUPPORT);
        -1
    }
};
```

The call boundary works the same way. `Sockaddr::decode` reads the family from
the first two bytes and reinterprets the pointer as the concrete type before
handing nix a typed address:

```rust
// rules/socket/shim_refcount.rs
pub fn decode(
    addr: &Ptr<Sockaddr>,
    _len: u32,
) -> Option<Box<dyn nix::sys::socket::SockaddrLike>> {
    let family = addr.reinterpret_cast::<u16>().read();
    if family == ::libc::AF_INET as u16 {
        let m = addr.reinterpret_cast::<SockaddrIn>().read();
        Some(Box::new(nix::sys::socket::SockaddrIn::from(m.to_libc())))
    }
    // ... AF_INET6 and AF_UNIX in the same way ...
}
```

`Sockaddr::encode` goes the other way, writing an address returned by nix into
the caller's buffer through the concrete shim. `Ifaddrs` hands out its addresses
as `Ptr<Sockaddr>` values ready to be reinterpreted.

## Non-uniform fields

Some struct fields are not spelled the same on every platform. `struct stat`
keeps the modification time in a nested `struct timespec`, named `st_mtim` on
Linux and `st_mtimespec` on macOS, while the `Stat` shim has a single `st_mtime`
field, at the offset of `st_mtime` in `libc::stat`. `struct in6_addr` hides its
bytes behind the internal `__in6_u` union on Linux, while the `In6Addr` shim has
an `s6_addr` field. A shim picks one uniform spelling for such a member.
