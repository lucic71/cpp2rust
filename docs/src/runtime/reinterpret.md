# Type Reinterpretation

C code reads the same memory at different types: a `long` is inspected byte by
byte through a `char *`, a byte buffer from `malloc` is used as an array of
structs, a `struct sockaddr_in` is passed where a `struct sockaddr` is expected.
In the refcount model there are no raw bytes to point at: values are typed Rust
data behind refcounted cells. `reinterpret.rs` supplies the byte view these
programs expect.

## ByteRepr

`ByteRepr` gives a type its C byte representation. Nearly every generic bound
of the core is `T: ByteRepr`, so every type that is stored behind a `Ptr` has to
implement it, if only with the defaults:

```rust
pub trait ByteRepr: 'static {
    // sizeof(T) in C.
    fn byte_size() -> usize;
    fn to_bytes(&self, buf: &mut [u8]);
    fn from_bytes(buf: &[u8]) -> Self;
    // ...
}
```

Every method has a default. Those of `byte_size`, `to_bytes` and `from_bytes`
panic (`byte_size is not implemented for <type>`), so a type with no meaningful
C layout implements the trait with an empty impl, and reinterpreting it is
caught at run time:

```rust
// rules/fstream/shim_refcount.rs
impl ByteRepr for std::fs::File {}
```

The other methods are:

| Method                         | Default                               | Meaning                                                                  |
| ------------------------------ | ------------------------------------- | ------------------------------------------------------------------------ |
| `byte_align()`                 | 1                                     | the alignment in C, where it is larger than that of `malloc`             |
| `VARIABLE_SIZE`                | `false`                               | whether values of the type differ in size, as arrays do                  |
| `value_byte_size(&self)`       | `byte_size()`                         | the size of this value                                                   |
| `assign_bytes(&mut self, buf)` | `*self = from_bytes(buf)`             | writes bytes to an existing value, keeping the lengths of its arrays     |
| `object_at(&self, offset, ty)` | the value itself, at offset 0         | the object of type `ty` at a byte offset of the value                    |
| `object_at_mut`                | the same                              | the same, mutably                                                        |
| `len_at_offset(&self, offset)` | `None`                                | the length of the array or vector at a byte offset of the value          |
| `reinterpreted_at(alloc, off)` | a pointer as `reinterpret_cast` gives | the pointer to the `Self` at a byte offset of reinterpreted memory       |

`object_at`, `object_at_mut` and `len_at_offset` are what a
[field pointer](./rc.md#pointers-to-fields) uses to look into a field whose type
is a type parameter of a generic struct.

The core implements the trait for:

- the integer and floating types, with their native-endian bytes, and `bool`;
- `Ptr<T>`, `AnyPtr`, `LvalueRef`, `RvalueRef` and `ParameterObject`, as the
  integer of the pointer (see [Integer casts](./rc.md#integer-casts));
- `DataMemberPointer`, as an `isize`;
- `Rc<T>` and `RefCell<T>`, as their contents, and `Box<[T]>`, as its elements
  one after the other (`VARIABLE_SIZE` is true, and there is no `byte_size`);
- with the panicking defaults: `()`, `Option<T>`, `Box<T>`, `[T; N]`,
  `*const T`, `*mut T`, `unsafe fn(...) -> R` of up to eight parameters,
  `FnPtr<T>`, `VaArg`, and the unsafe reference types.

Impls for library types, such as `Vec<T>` and `CxxVector<T, A>` (both in
`rules/vector/shim_refcount.rs`) or the [libc shims](./libc-shims.md), are in
the `shim_refcount.rs` files under `rules/`.

### derive(ByteRepr)

`libcc2rs-macros` provides `#[derive(ByteRepr)]` for structs with named fields
and for unit structs (an enum, a union or a tuple struct is a compile-time
error). A translated struct gets it through `#[derive(CppRecord)]` (see
[Pointers to fields](./rc.md#pointers-to-fields)):

```c
struct header {
  int tag;
  int size;
};
```

```rust
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct header {
    #[offset(0)]
    pub tag: i32,
    #[offset(4)]
    pub size: i32,
}
```

The derive expands to:

```rust
impl ByteRepr for header {
    fn byte_size() -> usize {
        8
    }
    fn object_at(&self, offset: usize, ty: TypeId) -> Option<&dyn Any> {
        ::libcc2rs::__locate_field!(self, offset, ty)
    }
    fn object_at_mut(&mut self, offset: usize, ty: TypeId) -> Option<&mut dyn Any> {
        ::libcc2rs::__locate_field_mut!(self, offset, ty)
    }
    fn len_at_offset(&self, offset: usize) -> Option<usize> {
        ::libcc2rs::__len_field!(self, offset)
    }
    fn to_bytes(&self, buf: &mut [u8]) {
        ByteRepr::to_bytes(&self.tag, &mut buf[(0)..(0) + <i32 as ByteRepr>::byte_size()]);
        ByteRepr::to_bytes(&self.size, &mut buf[(4)..(4) + <i32 as ByteRepr>::byte_size()]);
    }
    fn from_bytes(buf: &[u8]) -> Self {
        Self {
            tag: <i32 as ByteRepr>::from_bytes(&buf[(0)..(0) + <i32 as ByteRepr>::byte_size()]),
            size: <i32 as ByteRepr>::from_bytes(&buf[(4)..(4) + <i32 as ByteRepr>::byte_size()]),
        }
    }
    fn assign_bytes(&mut self, buf: &[u8]) { /* assign_bytes of each field */ }
}
```

The struct attribute `#[byte_size(N)]` is required and is `sizeof` of the
struct in C. Each field needs `#[offset(N)]`, its byte offset in C, and spans
the `byte_size()` of its type, unless it has a `#[byte_size(N)]` of its own,
which arrays need. `#[byte_align(N)]` on the struct gives `byte_align()`, for
over-aligned structs. `to_bytes` writes each field at its C offset, so the
buffer holds the struct exactly as it would sit in C memory, and `from_bytes`
reads such a buffer back into a fresh struct. `object_at`, `object_at_mut` and
`len_at_offset` look into the struct with the same field lookup that
`Record::locate` and `Record::len_at` use.

On a generic struct the derive adds a `ByteRepr` bound to every type parameter
of the impl.

In the unsafe model, `#[derive(CppRecordUnsafe)]` (which `unsafe_model` exports
as `CppRecord`) implements `ByteRepr` with the defaults:

```rust
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct header {
    pub tag: i32,
    pub size: i32,
}
```

## Views over the original allocation

`reinterpret_cast` copies nothing. It produces a `Ptr` in the `Reinterpreted`
kind: a handle to the original allocation plus a byte offset, stepping by the
target type's size. A read serializes the overlapping elements of the original
into bytes and parses the target value out of them; a write is a
read-modify-write back into the original. The data always lives in the original
allocation, so writes through the original are visible through every view and
writes through a view are visible everywhere else:

```c
long v = 0x0807060504030201;
unsigned char *bytes = (unsigned char *)&v;
bytes[7] = 0xAA;
```

```rust
let v: Value<i64> = Rc::new(RefCell::new(578437695752307201_i64));
// A view over v's allocation at byte offset 0, stepping by 1 byte.
let mut bytes: Ptr<u8> = (v.as_pointer()).reinterpret_cast::<u8>();
// v.to_bytes(), store 0xAA in byte 7, i64::from_bytes back into v.
elem!(bytes, 7).write(170_u8);
```

After the write, `v` holds `0xAA07060504030201` on a little-endian target.

A cast to the pointer's own type returns the pointer unchanged, a cast of a null
pointer is null, and a cast of a pointer that holds only an
[address](./rc.md#integer-casts) keeps the address. A cast to a zero-sized type
panics with `cannot reinterpret_cast to zero-sized type`.

A reinterpreted pointer counts its offset in bytes, so its arithmetic matches
the C cast exactly. Casting a view again does not stack views: the result keeps
the handle to the original allocation. When that allocation is a `Value` that
holds values of the target type, and the byte offset is a multiple of their
size, the cast gives an ordinary pointer to those elements instead of a view, so
casting to bytes and back ends with a pointer that accesses the elements
directly.

Deleting through a reinterpreted pointer frees the original allocation. That is
how `free` works on a buffer that has been cast around: the pointer is
reinterpreted to bytes and the original allocation is deleted.

### Cost

A cast allocates exactly one small object, the view, which holds a weak
reference to the original allocation, the size of the target type, and a
reference to a stateless table of the byte-level operations for the original's
storage type (a single value, a `Vec`, a boxed slice, a nested container, or a
field of a struct, whose bytes are found through the struct's allocation as for
a [field pointer](./rc.md#pointers-to-fields)). Copying or offsetting the
resulting `Ptr` only bumps a reference count, so a loop over a `malloc`ed array
pays for the cast once, not per access.

Accessing memory through a view does not allocate: the bytes of the accessed
element are staged in a stack buffer (a heap buffer is used only for accesses
larger than 64 bytes). When the original allocation is a `u8` buffer, as it is
for everything that comes from `malloc`, reads and writes copy the bytes
directly instead of serializing the elements one by one.

## Reinterpreted structs

Reading a struct through a reinterpreted pointer builds a fresh struct with
`from_bytes`, which exists only for the duration of the `with` closure, or as
long as the `StrongPtr` that holds it. Writes to its fields go through
`with_mut`, which encodes the struct back into the original allocation before it
returns, so they are visible right away through any other pointer; a pointer to
one of its fields is a reinterpreted pointer into the original allocation:

```c
struct header *h = (struct header *)malloc(2 * sizeof(struct header));
h[1].size = 3;
int *sz = &h[1].size;
```

```rust
let mut h: Ptr<header> = libcc2rs::c_malloc(((2_usize).wrapping_mul((8usize as usize))))
    .reinterpret_cast::<header>();
field!(elem!(h, 1), size).write(3);
let mut sz: Ptr<i32> = (field_ptr!(h.offset((1) as isize), size));
```

Here `sz` views the four bytes at offset 12 of the buffer that `c_malloc`
allocated.

A translated union is a struct of bytes whose member accessors reinterpret the
pointer to the union, so they stay views of the original allocation too:

```c
union basic {
  int i;
  float f;
};
union basic u;
u.i = 42;
```

```rust
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct basic {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl basic {
    pub fn i(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn f(this: Ptr<Self>) -> Ptr<f32> {
        this.reinterpret_cast()
    }
}
// ...
let u: Value<basic> = <Value<basic>>::default();
basic::i(u.as_pointer()).write(42);
```

## Arrays in views

The length of an array is not part of its Rust type (`Box<[T]>`), and
`Box<[T]>` has no `byte_size`, so a view cannot step by "one array". Two things
make pointers to arrays work in reinterpreted memory.

A pointer to an array field of a reinterpreted struct views the first element
of the array: `<Box<[T]> as ByteRepr>::reinterpreted_at` gives a `Ptr<Box<[T]>>`
whose view steps by the size of `T`. Its `decay()` is the `Ptr<T>` at the same
byte offset:

```cpp
struct msg { int len; char name[4]; };
unsigned char buf[8] = {};
msg *m = reinterpret_cast<msg *>(buf);
char *n0 = m->name;
n0[1] = 'x';
```

```rust
let buf: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_u8; 8])));
let mut m: Ptr<msg> = decay_copy(buf.as_pointer().bind_lvalue()).reinterpret_cast::<msg>();
let mut n0: Ptr<i8> = decay_copy(field_ptr!(m, name).bind_lvalue());
elem!(n0, 1).write(('x' as i8));
```

The write stores `'x'` in byte 5 of `buf`.

`Ptr<T>::to_array(len)` gives the pointer to the array of `len` elements that
starts at the pointer. When the pointer is at the start of an actual array of
that length (an array `Value`, an array field, or a row of a nested array), the
result is the pointer to that array. Otherwise it is a view whose element is the
whole array, `len` times the size of `T`. A view made from another view
remembers the view of its element, so `decay()` of the array pointer gives back
a pointer that steps by the size the element has in the view.

## AnyPtr casts

`AnyPtr::reinterpret_cast` first tries to recover the pointer as it was erased:
casting a `void *` back to the type it came from returns the original `Ptr<T>`,
with no byte view involved. Only a cast to a different type goes through the
byte representation:

```c
void *any = h;
struct header *back = (struct header *)any;
unsigned char *raw = (unsigned char *)any;
```

```rust
let mut any: AnyPtr = (h).to_any();
// Same type as erased: the original Ptr<header> comes back.
let mut back: Ptr<header> = any.reinterpret_cast::<header>();
// Different type: a pointer to the bytes of h's allocation, as with
// Ptr::reinterpret_cast.
let mut raw_: Ptr<u8> = any.reinterpret_cast::<u8>();
```
