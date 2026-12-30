# Type Reinterpretation

C code reads the same memory at different types: a `long` is inspected byte by
byte through a `char *`, a byte buffer from `malloc` is used as an array of
structs, a `struct sockaddr_in` is passed where a `struct sockaddr` is expected.
In the refcount model there are no raw bytes to point at: values are typed Rust
data behind refcounted cells. The `reinterpret` module supplies the byte view
these programs expect.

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

The core implements the trait for:

- the integer and floating types, with their native-endian bytes, and `bool`;
- `Ptr<T>`, `AnyPtr`, `LvalueRef`, `RvalueRef` and `ParameterObject`, as the
  integer of the pointer (see [Integer casts](./rc.md#integer-casts));
- `DataMemberPointer`, as an `isize`;
- `Rc<T>` and `RefCell<T>`, as their contents, and `Box<[T]>`, as its elements
  one after the other (`VARIABLE_SIZE` is true);
- with the panicking defaults: `()`, `Option<T>`, `Box<T>`, `[T; N]`,
  `*const T`, `*mut T`, `FnPtr<T>`, `VaArg`, and the unsafe reference types.

Impls for library types, such as `Vec<T>` or the [libc shims](./libc-shims.md),
are in the `shim_refcount.rs` files under `rules/`.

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
#[derive(Clone, CppRecord, VaArg, Trivial)]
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
reads such a buffer back into a fresh struct.

In the unsafe model, `#[derive(CppRecordUnsafe)]` implements `ByteRepr` with the
defaults.

## Views over the original allocation

`reinterpret_cast` copies nothing. It produces a `Ptr` in the `Reinterpreted`
kind: a handle to the original allocation plus a byte offset, stepping by the
target type's size. A read serializes the overlapping elements of the original
into bytes and parses the target value out of them; a write is a
read-modify-write back into the original. The data always lives in the original
allocation, so writes through the original are visible through every view and
writes through a view are visible everywhere else:

```rust
let p: Ptr<u64> = Ptr::alloc(0x0807060504030201);
// A view over p's allocation at byte offset 0, stepping by 1 byte.
let bytes: Ptr<u8> = p.reinterpret_cast::<u8>();

// Read: p.to_bytes() gives the 8 bytes, u8::from_bytes parses byte 0.
assert_eq!(bytes.read(), 0x01);
// Write: p.to_bytes(), replace byte 7 with 0xAA, u64::from_bytes back into p.
bytes.offset(7).write(0xAA);
// The write went into the original allocation.
assert_eq!(p.read(), 0xAA07060504030201);
```

A cast to the pointer's own type returns the pointer unchanged, a cast of a null
pointer is null, and a cast of a pointer that holds only an
[address](./rc.md#integer-casts) keeps the address.

A reinterpreted pointer counts its offset in bytes, so its arithmetic matches
the C cast exactly. Casting a view again does not stack views: the new pointer
keeps the handle to the original allocation.

Deleting through a reinterpreted pointer frees the original allocation. That is
how `free` works on a buffer that has been cast around: the pointer is
reinterpreted to bytes and the original allocation is deleted.

### Cost

A cast allocates exactly one small object, the view, which holds a weak
reference to the original allocation, the size of the target type, and a
reference to a stateless table of the byte-level operations for the original's
storage type (a single value, a `Vec`, a boxed slice, or a field of a struct,
whose bytes are found through the struct's allocation as for a
[field pointer](./rc.md#pointers-to-fields)). Copying or offsetting the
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
one of its fields is a reinterpreted pointer into the original allocation.

A translated union is a struct of bytes whose member accessors reinterpret the
pointer to the union, so they stay views of the original allocation too:

```rust
// tests/unit/out/refcount/union_basic.rs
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
}
```

## AnyPtr casts

`AnyPtr::reinterpret_cast` first tries to recover the pointer as it was erased:
casting a `void *` back to the type it came from returns the original `Ptr<T>`,
with no byte view involved. Only a cast to a different type goes through the
byte representation:

```rust
let p: Ptr<u64> = Ptr::alloc(0x0807060504030201);
let any: AnyPtr = p.to_any();

// Same type as erased: the original Ptr<u64> comes back.
let back: Ptr<u64> = any.reinterpret_cast::<u64>();
assert!(back == p);

// Different type: a byte view over p's allocation, as with
// Ptr::reinterpret_cast.
let bytes: Ptr<u8> = any.reinterpret_cast::<u8>();
assert_eq!(bytes.read(), 0x01);
```
