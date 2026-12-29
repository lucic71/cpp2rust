# C Strings

C and C++ strings are byte strings: programs manipulate individual bytes and the
contents need not be valid UTF-8, so strings are translated as buffers of
characters rather than Rust `String` values. `char` and `signed char` are `i8`,
and `unsigned char` is `u8`; the `CChar` trait (`cstr.rs`) is implemented for
these two types, and the string functions are defined on `Ptr<T: CChar>`.

A string literal becomes a per-thread interned buffer with a trailing zero,
handed out as a pointer by `Ptr::from_string_literal`. Narrow literals are
written as Rust byte strings, as Rust has no literal syntax for `[i8]`;
`Ptr<u8>`, `Ptr<u16>`, `Ptr<u32>` and `Ptr<i32>` have a `from_string_literal`
over a slice of their own element type, for the other character widths. An
array initialized by a literal is built by `array_from_literal`, which takes the
literal with its terminator:

```cpp
const char *lit = "abc";
char data[] = "hi";
```

```rust
let mut lit: Ptr<i8> = Ptr::<i8>::from_string_literal(b"abc");
let data: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"hi\0")));
```

`Ptr<T: CChar>` carries the memory functions C strings rely on (`memcpy`, which
has `memmove` semantics on overlap, `memset`, and `memcmp`, which compares as
`unsigned char`), and the access to a null-terminated string: `with_c_str`
lends the characters before the terminator to a closure, `c_str_len` is
`strlen`, and `to_c_bytes` is a copy without the terminator.

A C string crosses into Rust APIs as bytes (`with_c_bytes`), or as an `OsStr`
(`with_c_os_str`) for paths and other names: never as a `str`, which must be
UTF-8. For the same reason, a C string is not formatted with `Display`, but
written as bytes. A string with no terminator before the end of its allocation
panics with `ub: unterminated string`.

```rust
// libcc2rs/src/io.rs
let s = fmt.with_c_bytes(|fmt| crate::format_c(fmt, va));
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
