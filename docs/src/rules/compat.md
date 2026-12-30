# Compat Shims

Rule matching needs a resolvable callee. Every expression rule is keyed on the
function, method, constructor, constant, or global that the pattern's `return`
expression resolves to, and the only macros that can be keyed on are those that
[expand to an integer literal](./writing-rules.md#enum-values-constants-and-macros),
which match by macro name. Any other macro is invisible to the rule system: by
the time clang has built the AST, the macro is gone and only its expansion
remains.

That is a problem for a small set of libc APIs that are specified as macros over
platform internals:

- `errno` is an object-like macro; glibc expands it to `(*__errno_location())`,
  macOS to `(*__error())`.
- `assert` expands to a conditional that stringifies the condition and calls a
  platform-specific failure handler with file and line arguments.
- `FD_SET`, `FD_CLR`, `FD_ISSET`, and `FD_ZERO` expand to bit manipulation on
  the `fd_set` representation, through helpers that differ per platform.
- `ntohl`, `ntohs`, `htonl`, and `htons` expand to byte-swap builtins or to
  nothing at all, depending on endianness.

There is no stable, platform-independent callee here to key a rule on. The
_compat headers_ in `cpp2rust/compat/` fix this by rewriting each such macro
into a call to a synthetic, well-known function before matching happens.

## How the compat headers work

`cpp2rust/compat` is injected as a system include directory ahead of the
platform headers in every clang invocation the project makes: both when
`cpp2rust` parses the input program and when the rule indexer parses rule
sources. The shared flag list lives in `cpp2rust/compat/platform_flags.h`
(`getPlatformClangBeginFlags`), and the directory path is baked in at build time
via the `COMPAT_INCLUDE_DIR` definition.

A compat header sits at the same relative path as the real header it shadows
(`errno.h`, `sys/select.h`, `arpa/inet.h`, ...), so an ordinary
`#include <errno.h>` finds the compat header first. The header then:

1. pulls in the real platform header with `#include_next` (a GNU extension; the
   shared flags pass `-Wno-gnu-include-next` for it),
2. `#undef`s the macro,
3. declares a `cpp2rust_*` shim function,
4. redefines the macro to call the shim.

`cpp2rust/compat/errno.h` in full:

```c
#include_next <errno.h>

#undef errno

#ifdef __cplusplus
extern "C" {
#endif
int *cpp2rust_errno(void);
#ifdef __cplusplus
}
#endif

#define errno (*cpp2rust_errno())
```

The redefinition keeps `errno` an lvalue by dereferencing the returned pointer,
so both reads and assignments like `errno = 0` still parse; what the matcher
sees in either case is a call to `int *cpp2rust_errno()`.

Because the input program and the rule sources are compiled with the same compat
headers, both sides resolve to the same declaration, and an ordinary
[expression rule](./format.md#expression-rules) matches it:

```c
// rules/errno/src.c
#include <errno.h>

int *f1(void) { return cpp2rust_errno(); }
```

The shim functions are declared but never defined on the C side. They only exist
so that the callee resolves; translation emits the rule body instead of the
call, so no C implementation is ever linked. The one exception is
`cpp2rust_assert_fail` in C++, which `assert.h` defines as a `constexpr`
function so that `assert` stays usable in constant expressions. Whatever the
shim is supposed to _do_ is supplied by the Rust targets:

```rust
// rules/errno/tgt_unsafe.rs
unsafe fn f1() -> *mut i32 {
    libcc2rs::cpp2rust_errno_unsafe()
}
```

```rust
// rules/errno/tgt_refcount.rs
fn f1() -> Ptr<i32> {
    libcc2rs::cpp2rust_errno()
}
```

In the unsafe model `libcc2rs::cpp2rust_errno_unsafe` wraps the real platform
errno location (`__errno_location` on Linux, `__error` on macOS). The refcount
model instead _virtualizes_ errno as a thread-local `Value<i32>` inside
`libcc2rs`. Nothing else writes that cell, so it is a discipline of the rules:
every refcount rule that translates a call that can fail must write the error
code into it on the failure path, as
`libcc2rs::cpp2rust_errno().write(__e as i32)` in the
[`unlink` rule](./format.md#expression-rules); a rule that skips the write
breaks programs that check `errno`.

A rule pattern may spell either the macro or the shim directly; the two are
identical after expansion. `rules/errno` and `rules/assert` call the shim by
name, while `rules/arpa_inet` and `rules/select` write the macro form:

```c
// rules/select/src.c
void f2(int fd, fd_set *set) { return FD_SET(fd, set); }
```

```rust
// rules/select/tgt_unsafe.rs
unsafe fn f2(a0: i32, a1: *mut ::libc::fd_set) {
    libc::FD_SET(a0, a1);
}
```

```rust
// rules/select/tgt_refcount.rs
fn f2(a0: i32, a1: Ptr<CFdSet>) {
    a1.with_mut(|__s| __s.set(a0));
}
```

What the translated program looks like, for `size_t n` and `fd_set fds`:

| C or C++           | unsafe model                                             | refcount model                                          |
| ------------------ | -------------------------------------------------------- | ------------------------------------------------------- |
| `errno = 0;`       | `(*libcc2rs::cpp2rust_errno_unsafe()) = 0;`              | `libcc2rs::cpp2rust_errno().write(0);`                  |
| `int e = errno;`   | `let mut e: i32 = (*libcc2rs::cpp2rust_errno_unsafe());` | `let mut e: i32 = (libcc2rs::cpp2rust_errno().read());` |
| `assert(n == 1);`  | `assert!(((n) == (1_usize)));`                           | `assert!((n == 1_usize));`                              |
| `FD_SET(0, &fds);` | `libc::FD_SET((0), (&mut fds as *mut ::libc::fd_set));`  | `(fds.as_pointer()).with_mut(\|__s\| __s.set((0)));`    |
| `htons(80)`        | `u16::to_be((80_u16))`                                   | `u16::to_be((80_u16))`                                  |

## The current shims

| Header         | Macros                                    | Shim functions                  | Rules                                                                                   |
| -------------- | ----------------------------------------- | ------------------------------- | --------------------------------------------------------------------------------------- |
| `assert.h`     | `assert`                                  | `cpp2rust_assert_fail(bool)`    | `rules/assert` maps it to `assert!(a0)`                                                 |
| `errno.h`      | `errno`                                   | `cpp2rust_errno()`              | `rules/errno`, see above                                                                |
| `arpa/inet.h`  | `ntohl`, `ntohs`, `htonl`, `htons`        | `cpp2rust_ntohl(x)`, ...        | `rules/arpa_inet` maps them to `u32::from_be`, `u16::to_be`, ...                        |
| `sys/select.h` | `FD_SET`, `FD_CLR`, `FD_ISSET`, `FD_ZERO` | `cpp2rust_fd_set(fd, set)`, ... | `rules/select` maps them to `libc::FD_SET(...)` (unsafe) or `CFdSet` methods (refcount) |

`sys/cdefs.h` is there too. It defines no function: it undefines
`__glibc_const_generic`, a macro that glibc 2.43 and later wrap `string.h`
functions such as `strchr` in, so that calls resolve to the plain functions
again.

Note how the shim also normalizes the _shape_ of the API. C's `assert` is a
macro precisely so it can stringify its condition and capture file and line; the
compat header reduces it to a plain function of a `bool`, and the Rust side
regains the diagnostics by mapping it to the `assert!` macro:

```c
// rules/assert/src.c
bool f1(bool condition) { return cpp2rust_assert_fail(condition); }
```

```rust
// rules/assert/tgt_unsafe.rs
fn f1(a0: bool) {
    assert!(a0)
}
```

`CFdSet`, the type that the refcount model maps `fd_set` to, shows where the
runtime support of a compat rule lives when it belongs to one rule directory:
in its shim, `rules/select/shim_refcount.rs`.

## Adding a compat header

The compat headers are part of the converter (`cpp2rust/compat/`), not of
`rules/`. The converter and the rule indexer read them from the source tree
each time they parse a file. The build does not list them as inputs of the
rules index, so after a change the rule directories whose sources include the
header must be indexed again. To make another macro-based API matchable:

1. Create the header in `cpp2rust/compat/` at the same relative path as the
   platform header that defines the macro.
2. Follow the pattern above: `#include_next` the real header, `#undef` the
   macro, declare a `cpp2rust_<name>` function with the macro's effective
   signature, inside `extern "C"` for C++, and redefine the macro to call it.
3. Write rules for the function in a rule directory as for any other function,
   including the corresponding header in `src.c`/`src.cpp`.
4. If a model needs runtime support (as refcount errno does), implement it in
   `libcc2rs`, or in a [shim](./format.md#shims) of the rule directory, and
   call it from the rule target.

Keep the shim's signature platform-independent; the whole point is that both
sides of every rule see one canonical declaration on every platform.

## Related normalization

The same shared flag list also passes `-D_FORTIFY_SOURCE=0`, which keeps glibc
from substituting fortified variants (`__printf_chk` and friends) for standard
calls. Like the shims, this ensures that calls in the input program resolve to
the standard declarations the rules are written against.
