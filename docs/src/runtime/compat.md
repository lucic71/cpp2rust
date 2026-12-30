# Compat Helpers

Some C interfaces are macros or platform-specific symbols rather than plain
functions. On the source side, `cpp2rust` rewrites them into ordinary calls (see
[Compat Shims](../rules/compat.md)); `compat.rs` is the runtime side of
that rewrite.

`errno` expands to a platform-specific function call (`__errno_location` on
Linux, `__error` on macOS). The compat header `cpp2rust/compat/errno.h`
redefines it as `(*cpp2rust_errno())`, and the rule for `cpp2rust_errno` in
`rules/errno` maps that call to one of the two functions below.

In the unsafe model, `cpp2rust_errno_unsafe` binds both platform symbols under
one name and returns the real libc `errno` location:

```rust
pub unsafe fn cpp2rust_errno_unsafe() -> *mut i32;
```

In the refcount model, `errno` is a thread-local refcounted `i32` that the
runtime maintains itself:

```rust
pub fn cpp2rust_errno() -> Ptr<i32>;
```

Refcount code reaches the operating system through the libc shims and nix, so
libc's `errno` is never read by this model. Keeping the cell current is a
discipline of the rules: every rule that translates a call that can fail must
write the error code into `cpp2rust_errno()` on the failure path (see
[Compat Shims](../rules/compat.md)); nothing enforces this, and a rule that
skips the write breaks programs that check `errno`.

A rule sets `errno` like this:

```rust
// rules/stat/tgt_refcount.rs
Err(__e) => {
    libcc2rs::cpp2rust_errno().write(__e as i32);
    -1
}
```

`malloc_usable_size` is bound under one name for both platforms (the symbol is
`malloc_size` on macOS). The unsafe model uses it to translate `delete[]`: an
array made by `new[]` is a leaked `Box<[T]>`, and the number of elements to
destroy and to free is the size of the allocation divided by the size of an
element:

```cpp
int *a = new int[4];
delete[] a;
```

```rust
let mut a: *mut i32 =
    Box::leak((0..4_usize).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr();
{
    let __p = a;
    if !__p.is_null() {
        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
            __p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                / ::std::mem::size_of::<i32>(),
        )))
    }
};
```
