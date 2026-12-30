# I/O and Formatting

`io.rs`, `format.rs`, and `fd.rs` support the stdio stream functions,
`printf`-style formatting, and descriptor-based I/O.

## C Streams

A C `FILE` is more than a file handle: it carries sticky end-of-file and error
flags that `feof` and `ferror` report long after the read that set them.
`std::fs::File` keeps no such state, so the refcount model translates `FILE *`
as a `Ptr<CFile>`, a [libc shim](./libc-shims.md) that holds the file descriptor
together with these two flags. `CFile` is not defined in the core: it is in
`rules/stdio/shim_refcount.rs`, and `io.rs` uses `CFile::new(fd)`,
`CFile::read(&mut self, &mut [u8]) -> usize` and
`CFile::write(&mut self, &[u8]) -> usize` from it. `CFile` does no buffering:
every read or write on it is a system call on the descriptor.

`stdin`, `stdout` and `stderr` are variables of type `FILE *`, which a program
can read and also assign. The runtime keeps each as a thread-local
`Value<Ptr<CFile>>` (`C_STDIN`, `C_STDOUT`, `C_STDERR`), initialized with a
pointer to a heap-allocated `CFile` over descriptor 0, 1 or 2. The rules for the
three names give a reference to the variable, and a use of the stream reads the
pointer through it:

```c
FILE *out = stdout;
```

```rust
// rules/stdio/tgt_refcount.rs
fn f8() -> LvalueRef<Ptr<CFile>> {
    libcc2rs::C_STDOUT
        .with(|__f| __f.as_pointer())
        .bind_lvalue()
}
```

```rust
let mut out: Ptr<CFile> = ((libcc2rs::C_STDOUT
    .with(|__f| __f.as_pointer())
    .bind_lvalue())
.as_pointer()
.read());
```

`c_stdin`, `c_stdout`, and `c_stderr` return the current value of the variable,
for runtime code and rules that only need the stream.

In the unsafe model streams stay raw. `c_stdin_unsafe`, `c_stdout_unsafe`, and
`c_stderr_unsafe` return the process's `*mut libc::FILE` handles, whose symbol
names differ per platform (`stdin` on Linux, `__stdinp` on macOS), and
`c_stdin_var_unsafe`, `c_stdout_var_unsafe`, and `c_stderr_var_unsafe` return
the addresses of the libc variables themselves, which is what the rules for the
three names bind a reference to. `unsafe_model` exports all six without the
`_unsafe` suffix:

```rust
let mut out: *mut ::libc::FILE =
    (*((c_stdout_var().bind_lvalue()).as_ptr() as *mut *mut ::libc::FILE));
```

`fread` and `fwrite` exist in both models as named functions, because translated
programs take their address:

```rust
pub fn c_fread(
    a0: AnyPtr,
    a1: usize,
    a2: usize,
    a3: Ptr<CFile>,
) -> usize;
pub unsafe fn c_fread_unsafe(
    a0: *mut c_void,
    a1: usize,
    a2: usize,
    a3: *mut libc::FILE,
) -> usize;
```

The refcount variant reinterprets the destination as a byte array and reads
through the `CFile`; the unsafe variant forwards to `libc::fread`. `c_fwrite`
and `c_fwrite_unsafe` are the same for `fwrite`.

```c
size_t (*w)(const void *, size_t, size_t, FILE *) = fwrite;
```

```rust
let mut w: FnPtr<fn(AnyPtr, usize, usize, Ptr<CFile>) -> usize> =
    FnPtr::<fn(AnyPtr, usize, usize, Ptr<CFile>) -> usize>::new(c_fwrite);
```

## C++ Streams

In the refcount model `cin`, `cout`, and `cerr` are translated as
`Ptr<std::fs::File>` values over duplicates of the standard descriptors,
returned by the `cin`, `cout`, and `cerr` functions. `Ptr<T>` implements
`write_fmt` and `write_all` whenever `T: Write`, forwarding to the pointee
through `with_mut`, so a chain of `<<` becomes a `write!`, and bytes can be
written with `cout().write_all(..)`:

```cpp
std::cout << i << "s" << 'c' << std::endl;
```

```rust
write!((libcc2rs::cout().bind_lvalue()).as_pointer(), "{:}sc\n", i,);
```

In the unsafe model `cin_unsafe`, `cout_unsafe`, and `cerr_unsafe` return raw
pointers to thread-local `std::fs::File` values, and the `write!` goes to the
`File` itself:

```rust
write!(
    (*((libcc2rs::cout_unsafe().bind_lvalue()).as_ptr() as *mut std::fs::File)),
    "{:}sc\n",
    i,
);
```

`istream_get(&mut File) -> i32`
reads the next byte of a stream, or gives -1 at the end, as
`std::istream::get`. C++ streams do not map fully onto `std::fs::File`.

## Formatting

C strings and formats are bytes, which need not be UTF-8, so the `printf` family
is not translated into `print!` and `println!`, which write a `str`. In the
refcount model, it is formatted by `format_c`, and `printf` and `fprintf` write
the result to the `CFile`, as `fputs` does; the unsafe model calls libc
directly. A call to `printf` or `fprintf` with a literal format becomes the
`printf!` or `fprintf!` macro, which reads like `print!`:

```c
printf("%d: %s\n", i, name);
fprintf(stderr, "error %d\n", i);
```

```rust
printf!(b"%d: %s\n", i, (name).clone());
fprintf!(
    ((libcc2rs::C_STDERR
        .with(|__f| __f.as_pointer())
        .bind_lvalue())
    .as_pointer()
    .read()),
    b"error %d\n",
    i
);
```

Both expand to the function `fprintf`, with the literal interned by
[`from_string_literal`](./cstr.md) and each argument converted with
`VaArg::from`; `printf!` passes `c_stdout()` as the stream.

Other calls, and the other functions of the family, go through their rules. A
`printf` whose format is not a literal is the rule body, with the arguments
collected in a `Box<[VaArg]>`:

```c
const char *fmt = "%d\n";
printf(fmt, i);
```

```rust
libcc2rs::fprintf(
    libcc2rs::c_stdout(),
    ((fmt).clone()),
    &Box::<[VaArg]>::from([(i).into()]),
);
```

The unsafe model gives:

```rust
libc::printf(fmt as *const libc::c_char, (i));
```

`format_c` evaluates a C format string against a slice of
[variadic arguments](./va-args.md) and returns the formatted bytes:

```rust
pub fn format_c(fmt: &[u8], va: &[VaArg]) -> Vec<u8>;
```

`%s` and `%c` are formatted by `format_c` itself, which copies the bytes and
counts widths and precisions in bytes, as C does. The numeric conversions are
rendered by the `sprintf` crate, one conversion at a time. A malformed format
string or an argument of the wrong kind is a panic. `%p` and the hexadecimal
and octal conversions render a pointer argument through its
[integer cast](./rc.md#integer-casts). Two things are not supported:

1. `%n` is not handled, and panics.
2. A `*` width or precision (`%*d`, `%.*s`) is a panic.

## File descriptors

Rust tracks descriptor ownership in the type system: an `OwnedFd` closes the
descriptor when dropped, and a `BorrowedFd` grants temporary access to one. C
has no such distinction: a descriptor is a plain `int`, mixed freely with
integer arithmetic, so the translator cannot tell which `int` values are
descriptors. The refcount model therefore leaves descriptors as integers in the
translated program and keeps the ownership in a single table, the thread-local
`FdRegistry`, a table from each integer to the open descriptor it names.

The registry follows the descriptor's life. When a rule opens a file,
`FdRegistry::register` stores the resulting `OwnedFd` and hands the program its
raw number. When a rule performs I/O on that number, `FdRegistry::with_fd` looks
the entry up and lends it out as a `BorrowedFd` for the duration of the call.
When the program calls `close`, `FdRegistry::close` removes the entry, which
closes the descriptor. The registry starts out holding duplicates of the
standard descriptors under the numbers 0, 1, and 2.

In the `fstat` rule, the descriptor argument goes through `with_fd`:

```rust
// rules/stat/tgt_refcount.rs
fn f2(a0: i32, a1: Ptr<Stat>) -> i32 {
    match FdRegistry::with_fd(a0, |__fd| nix::sys::stat::fstat(__fd)) {
        Ok(__s) => {
            a1.with_mut(|__st| *__st = Stat::from_libc(&__s));
            0
        }
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    }
}
```

`with_fds` borrows several descriptors at once for `select`-style calls. The
`select` rule collects every descriptor set in the `fd_set` arguments and
borrows them all for the duration of the call:

```rust
// rules/select/tgt_refcount.rs
FdRegistry::with_fds(&__wanted, |__b| {
    let __rn = __r_fds.len();
    let __wn = __w_fds.len();
    let mut __rs = nix::sys::select::FdSet::new();
    // ...
    for __bfd in &__b[..__rn] {
        __rs.insert(*__bfd);
    }
    // ... build the write and except sets the same way, and call select ...
})
```

Using a descriptor that was never opened, or using it after it was closed, is a
bug in the original program. The registry turns such a use into a panic (with a
message prefixed `ub:`) so the bug surfaces instead of going unnoticed.
