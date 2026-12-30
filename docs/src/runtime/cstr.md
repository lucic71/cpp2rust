# C Strings

C and C++ strings are byte strings: programs manipulate individual bytes and the
contents need not be valid UTF-8, so strings are translated as buffers of
characters rather than Rust `String` values. `char` and `signed char` are `i8`,
and `unsigned char` is `u8`; the `CChar` trait (`cstr.rs`) is implemented for
these two types, and the string functions are defined on `Ptr<T: CChar>`.

A string literal is an array. It becomes a per-thread interned buffer with a
trailing zero, and `Ptr::<Box<[T]>>::from_string_literal` hands out a pointer to
that array as a whole, a `Ptr<Box<[T]>>`. Narrow literals are written as Rust
byte strings, as Rust has no literal syntax for `[i8]`; `Ptr<Box<[u8]>>`,
`Ptr<Box<[u16]>>`, `Ptr<Box<[u32]>>` and `Ptr<Box<[i32]>>` have a
`from_string_literal` over a slice of their own element type, for the other
character widths. Two evaluations of the same literal give pointers to the same
buffer.

Where C++ converts the literal to a pointer to its first character, the code
generator binds a reference to the array and passes it to `decay_copy`
(`rules/requirements/type.traits.rs`), which calls `decay` on the pointer and
gives the `Ptr<T>`. An array initialized by a literal is built by
`array_from_literal`, which takes the literal with its terminator:

```cpp
const char *lit = "abc";
char data[] = "hi";
const char16_t *c16 = u"a";
```

```rust
let mut lit: Ptr<i8> =
    decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"abc").bind_lvalue_const());
let data: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"hi\0")));
let mut c16: Ptr<u16> = decay_copy(
    Ptr::<Box<[u16]>>::from_string_literal(&[97 as u16, 0 as u16]).bind_lvalue_const(),
);
```

Runtime code that has no reference to bind calls `decay` itself:

```rust
// libcc2rs/src/io.rs, in fprintf!
$crate::Ptr::<Box<[i8]>>::from_string_literal($fmt).decay()
```

`Ptr<T: CChar>` carries the memory functions C strings rely on (`memcpy`, which
has `memmove` semantics on overlap, `memset`, and `memcmp`, which compares as
`unsigned char`), and the access to a null-terminated string: `with_c_str`
lends the characters before the terminator to a closure, `c_str_len` is
`strlen`, and `to_c_bytes` is a copy without the terminator. In the other
direction, `write_c_bytes` copies Rust bytes into the buffer pointed to, without
a terminator, and `Ptr::alloc_c_str` allocates a heap copy of Rust bytes
followed by a terminator.

A C string crosses into Rust APIs as bytes (`with_c_bytes`, or `to_c_u8_bytes`
for a copy), or as an `OsStr` (`with_c_os_str`) for paths and other names: never
as a `str`, which must be UTF-8. For the same reason, a C string is not
formatted with `Display`, but written as bytes. A string with no terminator
before the end of its allocation panics with `ub: unterminated string`.

```rust
// libcc2rs/src/io.rs
let s = fmt.with_c_bytes(|fmt| crate::format_c(fmt, va));
```

```rust
// rules/fstream/tgt_refcount.rs
a0.with_c_os_str(|__path| ::std::fs::File::open(__path))
```

`CStringIterator<T>` (`iterators.rs`), returned by `to_c_string_iterator`, is a
Rust iterator over the characters of a `Ptr<T>` up to the null terminator.

Copying a string does not go through the iterator, which would grow its
destination as it goes. `with_c_str` scans for the null terminator in the
backing storage and lends the characters to a closure, so measuring or borrowing
a string allocates nothing (`c_str_len`, and `count` on a `CStringIterator`, are
built on it); only a string in [reinterpreted](./reinterpret.md) memory is
collected first. `to_c_bytes`, and through it `c_strdup`, copy the string with a
single allocation. `to_c_bytes` leaves room for one more element, which callers
usually spend on the terminator or a newline.

[`with_slice` and `with_slice_mut`](./rc.md#dereferences), which lend a range of
a buffer of known length as a Rust slice, are also defined for `T: CChar` only.

In the unsafe model strings are raw pointers and none of this is used: a narrow
literal is a Rust C string literal, and the string functions are those of libc:

```rust
let mut lit: *const libc::c_char = c"abc".as_ptr();
let mut data: [libc::c_char; 3] = std::mem::transmute(*b"hi\0");
```
