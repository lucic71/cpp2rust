# void Pointers

`void *` is translated as `AnyPtr`, a type-erased `Ptr`. `to_any` erases the
element type and `reinterpret_cast` recovers it:

```c
char data[] = "hi";
void *vp = data;
char *cp = vp;
```

```rust
let data: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"hi\0")));
let mut vp: AnyPtr = (decay_copy(data.as_pointer().bind_lvalue())).to_any();
let mut cp: Ptr<i8> = vp.reinterpret_cast::<i8>();
```

`AnyPtr` is `Clone`; `AnyPtr::default()` is the null pointer. It holds an
`Rc<dyn ErasedPtr>`, the trait that `Ptr<T>` and [`FnPtr<T>`](./fn-ptr.md)
implement to be erased.

`reinterpret_cast` returns the original pointer when the requested type matches
the erased one, and a [byte-level view](./reinterpret.md) otherwise, because C
code commonly casts `A *` to `void *` and reads it back as `B *`.

The `malloc` family allocates and frees through `AnyPtr`, so the returned
pointer is cast to the requested type and cast back to free it:

```c
int *p = malloc(sizeof(int));
*p = 42;
free(p);
```

```rust
// c_malloc(n) is
// Ptr::alloc_array(vec![0u8; n].into_boxed_slice()).to_any()
let mut p: Ptr<i32> =
    libcc2rs::c_malloc((::std::mem::size_of::<i32>())).reinterpret_cast::<i32>();
p.write(42);
libcc2rs::c_free(((p).to_any()));
```

`AnyPtr` also carries `memcpy`, `memset`, and `memcmp`. When the pointers were
erased from `Ptr<i8>`, they forward to the `Ptr<i8>` versions from
[C Strings](./cstr.md); otherwise they work over the byte view of the pointee.
`memcpy` between two pointers of the same type whose values have different
sizes, such as the rows of a two-dimensional array, copies whole values.

```c
int a[2] = {1, 2};
int b[2];
memcpy(b, a, sizeof(a));
```

```rust
{
    let mut __tmp_0 = { (decay_copy(b.as_pointer().bind_lvalue())).to_any() };
    ((__tmp_0).clone()).memcpy(
        &((decay_copy(a.as_pointer().bind_lvalue())).to_any()),
        (::std::mem::size_of::<[i32; 2]>()),
    );
    ((__tmp_0).clone())
};
```

Two `AnyPtr` values are equal when they point to the same byte, whatever types
they were erased from: a `void *` obtained from a `Ptr<i32>` and one obtained
from a `Ptr<u8>` into the same allocation at the same byte offset compare equal,
as in C. An erased function pointer on the left of `==` is equal only to an
erased function pointer of the same type and address; with an erased data
pointer on the left and an erased function pointer on the right, the comparison
panics (`byte view not supported on fn pointer`). The relational operators,
`<=>` and `!` on `AnyPtr` are implemented through `operators!`, so they are
requirement-trait impls (`rules/requirements`) and not `PartialOrd`.

Casts between `AnyPtr` and integers use the same `to_int` and `from_int` as
[`Ptr<T>`](./rc.md#integer-casts); `AnyPtr::from_int` gives a pointer to bytes,
which is cast to the type it is accessed as. `to_int` of an erased function
pointer panics.

```c
unsigned long addr = (unsigned long)vp;
```

```rust
let mut addr: u64 = (vp.to_int() as u64);
```

In the unsafe model `void *` is `*mut ::libc::c_void` and every cast above is an
`as` cast:

```rust
let mut vp: *mut ::libc::c_void = (data.as_mut_ptr() as *mut ::libc::c_void);
let mut cp: *mut libc::c_char = (vp as *mut libc::c_char);
let mut p: *mut i32 = (c_malloc((::std::mem::size_of::<i32>())) as *mut i32);
```
