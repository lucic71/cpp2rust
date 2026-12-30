# Reference Counting

The refcount model produces safe Rust, and `rc.rs` is where that safety comes
from. It defines the two types every translated program is built on: `Value<T>`,
the translation of a C++ variable, and `Ptr<T>`, the translation of a C++
pointer.

This page also covers the rest of the object model that is built on these two
types: [pointers to fields](#pointers-to-fields),
[member pointers](#member-pointers), [references](#references) and
[objects](#objects) and their lifetime. Everything described here is defined in
`libcc2rs/src` (`rc.rs`, `field.rs`, `member_ptr.rs`, `alloc.rs`, `escape.rs`,
`reference.rs`, `object.rs`, `static_storage.rs`), unless a paragraph says that
a name comes from `rules/`.

## Values and pointers

Rust requires every value to have a single owner, known at compile time, and
references to follow the borrow rules. C++ promises neither: a variable can be
aliased by any number of pointers, and any of them may write. Proving ownership
in the presence of such unrestricted aliasing is undecidable in general, so the
refcount model does not try. Instead it moves Rust's ownership and mutability
checks from compile time to run time, trading some speed for safety: `Rc` counts
references and checks lifetimes dynamically, and `RefCell` checks at each access
that readers and writers do not overlap.

A C++ variable that a pointer or a reference is made to is therefore translated
as a `Value<T>`, an alias for `Rc<RefCell<T>>`. Taking the address of a variable
becomes a call to `as_pointer`, which produces a `Ptr<T>`. A variable whose
address is never taken, like `b_ptr` below, stays a plain Rust local:

```c
int b = 2;
int *b_ptr = &b;
*b_ptr = 3;
```

```rust
let b: Value<i32> = Rc::new(RefCell::new(2));
let mut b_ptr: Ptr<i32> = (b.as_pointer());
b_ptr.write(3);
```

`as_pointer` comes from the `AsPointer<T>` trait, which is implemented for
`Value<T>` and for `Option<Value<T>>` (null for `None`).

An array variable is a `Value<Box<[T]>>`, and `as_pointer` on it gives a
`Ptr<Box<[T]>>`, the pointer to the whole array. The pointer to its first
element, which the array decays to, is `decay()` of that pointer:

```c
int data[3] = {1, 2, 3};
int *dp = data;
```

```rust
let data: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
let mut dp: Ptr<i32> = decay_copy(data.as_pointer().bind_lvalue());
```

`decay_copy` is a function of `rules/requirements/type.traits.rs`, which for a
reference to an array calls `as_pointer().decay()`. `Ptr<Box<[T]>>::decay` and
`Ptr<Vec<T>>::decay` are inherent methods of the core. The `DecayPointer` trait
gives the same pointer straight from a `Value` that holds an array or a `Vec`,
and from an array or `Vec` field (see
[Pointers into array and vector fields](#pointers-into-array-and-vector-fields)):
`data.decay()` is `data.as_pointer().decay()`. Its associated type `Pointer` is
the type of the result.

A string literal is an array as well. `Ptr::<Box<[i8]>>::from_string_literal`
gives the pointer to the whole array of the literal, which is allocated once per
thread and cached, and which decays like any other array:

```rust
let mut lit: Ptr<i8> =
    decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"hello").bind_lvalue_const());
```

## Weak references

A C++ pointer does not own what it points to, and `Ptr<T>` keeps that property:
it holds a `Weak` reference to the allocation plus an element offset. Ownership
stays with the variable binding for stack values and with the allocation itself
for the heap. When the owner goes away, every pointer into it dangles, and the
next access panics instead of reading freed memory.

The choice of weak over strong references is about destructors. C++ RAII code
relies on destructors running at precise points, such as a mutex being released
at the end of a scope; a strong reference held by a stray pointer could keep the
object alive past that point and run its destructor late. With weak references,
objects die exactly where C++ says they do, and a pointer that outlives its
object dangles.

This is the central property of the model: memory bugs of the original program,
such as use after free, double free, and null or out-of-bounds dereference,
become panics in the translated one. Their messages carry the `ub:` prefix:
`ub: null pointer`, `ub: dangling pointer`,
`ub: access at offset 1 of a single object`, `ub: invalid delete`.

## Pointer kinds

A `Ptr<T>` knows what it points into:

- `Null`: the null pointer, and the default value.
- `StackSingle` and `HeapSingle`: a single value, in a `Value<T>` or made by
  `Ptr::alloc`. It can only be accessed at offset 0.
- `StackArray` and `HeapArray`: an element of a fixed-size array, a
  `Value<Box<[T]>>` or one made by `Ptr::alloc_array`.
- `StackVec` and `HeapVec`: the elements of a `Vec<T>` held in a `Value`, which
  `decay` gives a pointer to. The length is read anew on every access, as the
  vector may grow.
- `Nested`: an inner vector or array of a nested container, such as a row of
  `int[2][3]`, or a field of a struct that is itself an element of one. The
  inner container is stored inline in the outer one, so the pointer holds the
  way to reach it, as an `Rc<dyn SliceParent<T>>`: the pointer to it, the
  `Value` and the field, or the pointer to the struct and the field (see
  [Pointers into array and vector fields](#pointers-into-array-and-vector-fields)).
  It reaches the inner container through the outer one on every access.
- `Field`: a field of a struct, or an element of an array or vector field of a
  struct (see [Pointers to fields](#pointers-to-fields)).
- `Reinterpreted`: a byte-level view produced by a cast (see
  [Type Reinterpretation](./reinterpret.md)).
- `Address`: a pointer cast from an integer that is in no live object, such as a
  sentinel (see [Integer casts](#integer-casts)). It holds only the address. It
  can be compared, offset and cast back, but not accessed.

The kind is private to the crate (`PtrKind`); code outside the core only sees
`Ptr<T>` and its methods.

An array carries one reference counter for the whole allocation, not one per
element: the pointer pairs a weak reference to the whole array with the offset
of the element it points to, which keeps the memory and performance overhead of
arrays low.

Two pointers compare equal when they point into the same allocation at the same
byte offset, whatever their kinds. Ordering compares the addresses of the
allocations, and then the byte offsets in them; null is before the pointers that
hold only an address, which are before those into objects.

## Pointers to fields

Fields are stored inline in their struct, so a struct and all of its fields
share one allocation and one `RefCell`. A pointer to a field is to a struct what
a pointer to an element is to an array: it records a weak reference to the
allocation that holds the struct, its root, together with the byte offset of the
field in it. `field_ptr!` creates one:

```c
struct point { int x; int y; int arr[3]; };
struct point p;
int *y = &p.y;
```

```rust
let p: Value<point> = Rc::new(RefCell::new(<point>::default()));
let mut y: Ptr<i32> = (field_ptr!(p.as_pointer(), y));
```

`field_ptr!(p, y)` works on a `Value` or a `Ptr` to a struct. The offsets are
those of the C layout of the struct, which the code generator gets from Clang
and writes on the fields as `#[offset(N)]` attributes (any constant expression
works, e.g., `offset_of!` in the [libc shims](./libc-shims.md));
`#[derive(Record)]` turns them into the implementation of the `Record` trait,
which holds the offset of each field and finds the object of a given type at a
given byte offset (`locate`).

A translated struct derives `CppRecord`, which is `Record`, `ByteRepr`,
`ZeroInitialization` and `FnPtrArg` in one (the last two are traits from
`rules/requirements` and [Function Pointers](./fn-ptr.md#casts)):

```rust
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(20)]
pub struct point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
    #[offset(8)]
    #[byte_size(12)]
    #[array_len(3)]
    pub arr: Box<[i32]>,
}
```

`#[byte_size(N)]` on the struct is its `sizeof` in C; on a field it gives the
byte size of a field whose size in C is not the `byte_size()` of its Rust type
(arrays, pointers and fields of class type). `#[array_len(...)]` gives the
lengths of the dimensions of an array field, outermost first, to the
`ZeroInitialization` derive. `#[byte_align(N)]` is given only by over-aligned
structs. `offset_of_field!(point, y)` is the offset of a field.

The `Record` and `ByteRepr` derives also work on a generic struct, which they
implement for type arguments that are `ByteRepr`. A field whose type is a type
parameter is looked into through the `ByteRepr` methods `object_at`,
`object_at_mut` and `len_at_offset` of its type, since what the field holds is
only known where the struct is used.

Creating a field pointer allocates nothing. The byte offset of the field is kept
in the pointer's offset, which for a field pointer counts bytes, as for a
reinterpreted pointer. Pointers to fields of fields, and to fields of elements
of arrays in `Value`s, add up the offsets, and keep the allocation of the
outermost struct or array as their root:

```c
struct inner { int a; int b; };
struct outer { inner in; inner arr[2]; };
outer o;
int *ib = &o.in.b;
int *ab = &o.arr[1].b;
```

```rust
let mut ib: Ptr<i32> = (field_ptr!(field_ptr!(o.as_pointer(), in_), b));
let mut ab: Ptr<i32> = (field_ptr!(
    decay_copy(field_ptr!(o.as_pointer(), arr).bind_lvalue()).offset((1) as isize),
    b
));
```

An access through a field pointer borrows the root, and finds the field from its
offset and its type with `Record::locate`, which the derive generates as a
comparison of the offset against those of the fields, recursing into nested
structs. A field is identified by its type too, as a struct and its first field
share an offset. An offset that doesn't find a field of the pointer's type
panics with `ub: invalid field pointer`.

Arrays and vectors are stored inline too, so a field pointer can point to a
whole array or vector field, but it always points to a single object.

### Pointers into array and vector fields

A pointer to an element of an array or vector field reaches the array or vector
through the struct's allocation on every access. When the pointer is made from a
pointer to a struct in a `Value` (a variable, an element of an array or vector
variable, or a heap allocation), whose type is known, it is a `Nested` pointer
whose parent holds a weak reference to the `Value` and a closure that projects
its contents to the field. The array or vector is then reached without looking
the field up, nor checking its type.

Otherwise, the struct is reached through a field pointer, whose root has lost
its type, and the pointer is a `Field` pointer too, with the shape `Array` or
`Vec`: it holds the byte offset of the field, in the padding of the tag of
`PtrKind`, and the pointer's offset is the index of the element. Creating one
allocates nothing, pointer arithmetic changes the index alone, and the length of
the array or vector is found anew on every use, as the vector may grow.
`Record::len_at` gives it from the offset of the field, without knowing its
type. The byte offset is kept in 32 bits, so making such a pointer for a field
that is 4 GiB or more into its root panics.

`array_field_ptr!(p, arr)` is a pointer to element 0 of the array field `arr`.
When `p` is a reinterpreted pointer, the array lives in the bytes of the
original allocation, so the result is a reinterpreted pointer to those bytes, at
the offset of the field. Writes to the elements hence reach the original
allocation, and the pointer can go past the end of the struct, as C code does
with a trailing `char name[1]` in an over-allocated struct. `field_ref!(p, v)`
is a reference to the array or vector field `v`, whose `as_pointer()` is the
pointer to the whole field and whose `decay()` (from `DecayPointer`) is the
pointer to its first element.

A struct that is an element of an array or vector field, or of a nested
container, has no byte offset in the outermost struct. A pointer to one of its
fields, or into one of its array or vector fields, is hence a `Nested` pointer,
whose parent holds the pointer to the struct and the closures that project the
struct to the field, which `field_ptr!`, `array_field_ptr!` and `field_ref!`
pass. These pointers allocate their parent once, and access the field through
the pointer to the struct without looking it up.

### Access without a pointer

A field or an element that is only read or written needs no pointer to it. A
second family of macros builds a small accessor value instead, which holds a
reference to the base pointer and closures that project the struct to the field,
and which is read and written through the base without looking the field up by
its offset:

| Macro                     | C++ expression | Accesses                                                    |
| ------------------------- | -------------- | ----------------------------------------------------------- |
| `field!(p, y)`            | `p->y`         | field `y` of the struct that `p` gives access to            |
| `elem!(p, i)`             | `p[i]`         | element `i` of the sequence that pointer `p` points into    |
| `array_elem!(p, arr, i)`  | `p->arr[i]`    | element `i` of array field `arr`                            |
| `vec_elem!(p, v, i)`      | `p->v[i]`      | element `i` of `Vec` field `v`                              |
| `index!(a, i)`            | `a[i]`         | element `i` of the array or `Vec` that accessor `a` gives   |

The base `p` of `field!` is a `Ptr`, a `Value`, a reference, or another
accessor, so they nest:

```c
outer *op = &o;
op->arr[1].a = 2;
op->m[0][1] = 3;   // int m[2][3];
```

```rust
let mut op: Ptr<outer> = (o.as_pointer());
field!(array_elem!(op, arr, 1), a).write(2);
index!(index!(field!(op, m), 0), 1).write(3);
```

All of them are accessed as a `Ptr` is, with `read`, `write`, `with` and
`with_mut` (see [Dereferences](#dereferences)).

The struct is borrowed only for the duration of the closure, as in
`p.with(|s| f(&s.arr[i]))`, so that the borrow ends before the rest of the
statement runs. `array_elem!` goes through `array_field_ptr!` instead when `p`
is reinterpreted. An accessor takes no more room than a pointer. `field_ptr!`
is only used where an actual pointer to the field is needed. `elem!`,
`array_elem!` and `vec_elem!`, and `index!` over a pointer to a `Vec`, also
have `upgrade()`, which gives a [`StrongPtr`](#strong-pointers) to the element.

A field of a reinterpreted struct is itself a reinterpreted pointer, to the
bytes of the field. Conversely, reinterpreting a field pointer views the bytes
of the field alone, as if it were its own allocation.

Since all fields share the borrow of their struct, an expression must not write
to a field while another field of the same struct is borrowed. The code
generator scopes the borrows of field reads so that they end before any write in
the same statement.

## Member pointers

A C++ pointer to data member (`int point::*`) is a `DataMemberPointer`
(`member_ptr.rs`): the byte offset of the member in its class, or -1 for null.
`obj.*pm` is `Ptr::member`, which gives the same pointer as `field_ptr!` does
for that field, found from the offset and the type of the member with
`Record::locate`:

```cpp
int point::*pm = &point::y;
p.*pm = 3;
```

```rust
let mut pm: DataMemberPointer =
    DataMemberPointer::from_offset(offset_of_field!(point, y) as isize);
(p.as_pointer()).member::<i32>(pm).write(3);
```

Going through a null member pointer panics with `ub: null member pointer`, and
an offset that is not a member of the requested type panics with
`ub: invalid member pointer` when accessed. Member pointers compare by offset.
There is no core type for pointers to member functions.

## The heap

`Ptr::alloc(value)` and `Ptr::alloc_array(boxed_slice)` allocate a single object
and an array, and `delete` frees either. The allocation's `Rc` is leaked with
`Rc::into_raw` so the object outlives the statement that created it, and
`delete` recovers the leaked reference and drops it:

```c
int *d = new int(0);
*d = 5;
delete d;
```

```rust
let mut d: Ptr<i32> = Ptr::alloc(0);
d.write(5);
d.delete();
```

`delete` only frees the memory. For a class type, the code generator constructs
the object in zero-initialized storage that `Ptr::alloc` gives, and calls the
destructor before `delete` (see
[Pointers and References](../codegen/types/pointers.md#heap)):

```cpp
Buf *hb = new Buf(2);
delete hb;
```

```rust
let mut hb: Ptr<Buf> = {
    let __p = Ptr::alloc(<Buf>::zero_init());
    Buf::constructor_1(__p.clone(), 2);
    __p
};
{
    let __p = hb;
    if !__p.is_null() {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
        __p.delete();
    }
};
```

`delete` checks that the pointer still points to a live heap allocation that
nothing else holds: freeing twice, or freeing a stack pointer, panics with
`ub: invalid delete`. Deleting a null pointer does nothing, and deleting a
reinterpreted pointer frees the allocation it views.

`alloc.rs` defines the C allocation functions as named functions over
`Ptr::alloc_array` of bytes (`c_malloc`, `c_free`, `c_realloc`, `c_calloc` and
`c_strdup`), and their `_unsafe` twins over `libc` for the unsafe model, which
`unsafe_model` exports under the same names. A pointer to one of these C
functions is translated as the name of its `c_` function. `c_malloc` returns an
[`AnyPtr`](./void.md), which the cast of the C code reinterprets:

```c
char *mem = (char *)malloc(8);
free(mem);
```

```rust
let mut mem: Ptr<i8> = libcc2rs::c_malloc((8_usize)).reinterpret_cast::<i8>();
libcc2rs::c_free(((mem).to_any()));
```

A heap allocation can also change hands instead of being freed. `to_owned_opt`
recovers the leaked reference the same way `delete` does, but returns it to the
caller as an owning `Option<Value<T>>` (or `Option<Value<Box<[T]>>>` for an
array), with `None` for the null pointer; from then on the allocation lives
exactly as long as that binding. It panics for stack, `Vec`, field, and
reinterpreted pointers.

The rules for `std::unique_ptr<T>` (in `rules/unique_ptr`, not the core) are
built on it: the smart pointer is an `Option<Value<T>>`, its constructor adopts
a raw pointer with `to_owned_opt`, and `as_pointer`, which is also implemented
for `Option<Value<T>>` and yields null for `None`, stands in for `get()`:

```cpp
std::unique_ptr<int> u(new int(1));
int *raw = u.get();
```

```rust
object!(u, (Option<Value<i32>>), |u| (u.clone())
    .write((Ptr::alloc(1)).to_owned_opt()));
let mut raw_: Ptr<i32> = (u.as_pointer())
    .bind_lvalue_const()
    .as_pointer()
    .with(|__p: &Option<Value<i32>>| __p.as_pointer());
```

## Dereferences

A dereference becomes a short-lived borrow. `read` and `write` copy a value out
of or into the allocation:

```c
*d = 5;
int v = *d;
```

```rust
d.write(5);
let mut v: i32 = (d.read());
```

`read` copies the value with `TriviallyCopyable::trivial_copy`, so it exists
only for `T: TriviallyCopyable` (a trait from `rules/requirements`); a value of
any other type is copied by its copy constructor, or accessed with `with`.

A `Ptr` cannot simply return a `&T` or `&mut T` to its pointee: the reference
would keep the `RefCell` borrowed with nothing to bound its lifetime. `with` and
`with_mut` invert the control instead: the expression that needs the reference
moves into a closure, and the borrow lasts exactly as long as the closure runs.
A read of a field of a struct is a `with`:

```c
int k = (*pp).x + pp->y;
```

```rust
let mut k: i32 = ({ pp.with(|__s| (__s).x) } + { pp.with(|__s| __s.y) });
```

They also carry the operations that need a reference to the existing value,
such as a `push_back` on a `std::string`, which is a `Vec<i8>`, reached through
a pointer (`write` could only store a whole other vector):

```cpp
sp->push_back('c');
```

```rust
{
    let __c: i8 = ('c' as i8);
    ((sp).clone()).bind_lvalue().as_pointer().with_mut(|__v| {
        __v.pop();
        __v.push(__c);
        __v.push(0)
    })
};
```

Applied rule bodies are the main producer of these calls (see
[Rule Rewriting](../rules/rewriting.md)). `write` itself is a thin wrapper: it
is defined as `with_mut(|v| *v = value)`.

Each of the four has an `_at` variant (`read_at`, `write_at`, `with_at`,
`with_mut_at`) that accesses the element at an index from the pointer, without
making the offset pointer first.

`with_slice(len, f)` and `with_slice_mut(len, f)` are the same idea over a range
of elements: they expose `len` elements starting at the pointer as a Rust slice
for the duration of a closure, which is how a C buffer is passed to Rust and nix
functions such as `read` and `write`. They exist for the character types only
(`T: CChar`, that is `i8` and `u8`, see [C Strings](./cstr.md)).

In every case the `RefCell` is borrowed only for the duration of the access,
which is what lets freely aliasing C++ pointers coexist with the borrow checker:
no borrow outlives the expression that created it. When an expression needs an
actual Rust reference, the pointer is upgraded to a
[`StrongPtr`](#strong-pointers), which holds the allocation alive and hands out
a `Ref`.

These borrows are the model's mutability checks, moved from compile time to run
time. Rust's rule still holds, any number of readers or one writer, but it is
enforced when the access happens: an expression that writes a variable while
also reading it through an alias, such as `*x.borrow_mut() = *x.borrow() + 1`,
traps. The code generator is responsible for not emitting such expressions: it
stores intermediate results in temporaries, so the reading borrow ends before
the writing borrow starts.

## Strong pointers

`upgrade` turns a `Ptr<T>` into a `StrongPtr<T>`, the same pointer holding a
strong `Rc` to its allocation instead of a weak one:

```rust
pub enum StrongPtr<T> {
    StackSingle(Rc<RefCell<T>>),
    Vec { rc: Rc<RefCell<Vec<T>>>, offset: usize },
    StackArray { rc: Rc<RefCell<Box<[T]>>>, offset: usize },
    Nested { root: SliceRoot, parent: Rc<dyn SliceParent<T>>, offset: usize },
    Field { root: Rc<dyn Root>, offset: usize, field: u32, shape: FieldShape },
    Reinterpreted {
        alloc: OriginalAlloc,
        byte_offset: usize,
        byte_size: usize,
        cell: RefCell<Option<T>>,
    },
}
```

`deref` returns a `Ref<'_, T>` to the pointee. The `Ref` borrows the
`StrongPtr`, so the borrow of the `RefCell` lasts as long as the strong pointer
does: in `p.upgrade().deref().field`, the temporary `StrongPtr` lives until the
end of the enclosing statement, and so does the borrow. The code generator
prefers the `with` and `with_mut` closures, and upgrades only where the result
of an access must borrow the pointee beyond a closure, as in the read of `val`
in this defaulted move constructor:

```rust
pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<H>) {
    Buf::constructor_3(
        field_ptr!(this, b),
        <RvalueRef<Buf>>::bind(field_ptr!(_a0.as_pointer(), b)),
    );
    field!(this, val).write({ (*_a0.upgrade().deref()).val });
}
```

There is no `deref_mut`; writes go through `write` and `with_mut`, including
those to a field of a struct reached through a pointer:
`field!(p, x).write(v)`.

For the `Reinterpreted` variant there is no value to reference, only bytes in
another allocation. `deref` reads those bytes into a local cell and hands out a
`Ref` to that copy, refreshing it on every call. `with_mut` writes the bytes
through to the original allocation before it returns, so that a write is visible
through every other pointer at once.

> [!WARNING]
>
> `StrongPtr` is set to be removed. Holding a strong reference, even briefly,
> undermines the model in two ways:
>
> 1. Nothing prevents a `StrongPtr` from outliving its statement. One that is
>    stored, returned, or bound to a local keeps the object alive past the point
>    where C++ destroys it, so its destructor runs late and dangling accesses go
>    unnoticed; a heap object held this way makes the later `delete` panic. The
>    generator only ever emits it as a temporary, but hand-edited code or a rule
>    can break that.
> 2. Even as a temporary, it lives for the whole statement. In
>    `(*p.upgrade().deref()).method()` the strong reference is alive during the
>    call, so a method that runs `delete this`, or otherwise deletes the object
>    it was called on, hits `delete`'s reference-count check and panics with a
>    spurious `ub: invalid delete`.

Where the code generator needs a different view of the same allocation, it does
not upgrade at all. `decay` turns a pointer to a whole `Vec<T>` or `Box<[T]>`
into a pointer to its first element by re-tagging the existing weak reference;
when the `Vec<T>` or `Box<[T]>` is itself an element of another container, it
instead allocates a `Nested` pointer that holds the pointer to it.
`to_array(len)` is the inverse: the `Ptr<Box<[T]>>` to the array of `len`
elements whose first one the pointer points to. When the elements are not
exactly an array of that length, it is a view of their bytes as one (see
[Arrays in views](./reinterpret.md#arrays-in-views)). `Ptr::to_dyn` (see
[Virtual Classes](./ptr-dyn.md)) re-tags the weak reference in the same way for
the upcast to a trait object.

## Arithmetic

The offset lives in the pointer, so arithmetic never touches the allocation.
`p + n`, `p - n`, `offset(n)` and the `++`/`--` forms move the offset, including
past the end of the allocation, exactly as C++ allows; bounds are checked only
when the pointer is dereferenced. Subtracting two pointers yields their element
distance and requires both to point into the same allocation; otherwise it
panics with `ub: invalid subtraction`:

```c
int *arr = new int[4];
int *end = arr + 4;
long dist = end - arr;
```

```rust
let mut arr: Ptr<i32> = Ptr::alloc_array((0..4_usize).map(|_| 0_i32).collect::<Box<[i32]>>());
let mut end: Ptr<i32> = arr.offset((4) as isize);
let mut dist: i64 = ((end).clone() - (arr).clone()) as i64;
```

The pointer also knows the extent of its allocation: `len` is the number of
elements in it, whatever the pointer's offset, and `get_offset` is the pointer's
element index within it. `to_end` and `to_last` are the pointers one past the
last element and to the last element, from which a `[first, last)` range is
turned into a count or an absolute index.

`Ptr<T>` implements the four [increment and decrement](./inc-dec.md) traits.
`Ptr::default()` is the null pointer, and `clone` copies the pointer, not the
pointee.

## Integer casts

Casts between pointers and integers are translated as `to_int` and `from_int`:

```c
uintptr_t n = (uintptr_t)b_ptr;
int *q = (int *)n;
```

```rust
let mut n: usize = b_ptr.to_int();
let mut q: Ptr<i32> = <Ptr<i32>>::from_int(n);
```

Objects have no addresses in the C sense, so `escape.rs` gives an allocation a
range of addresses, as large as its size in C, when a pointer into it is first
cast to an integer. The integer of a pointer is the address of its allocation
plus the byte offset of the pointer in it; null is 0. The fields of a struct and
the elements of an array are at their C offsets in the `Value` that holds them.
Addresses start at `0x10000`, are aligned to 16 bytes (more for an over-aligned
type), and are never reused.

`from_int` gives a pointer into the live allocation that the address is in, as a
[view of its bytes](./reinterpret.md) unless the allocation holds `T`s. There
is a byte after each allocation, so the address one past its end is in that
allocation and not in the next one. An integer that is in no live allocation,
e.g., a sentinel such as `(int *)-1`, gives an `Address` pointer, which holds
only the integer: it can be compared, offset and cast back, and accessing it
panics.

`ByteRepr` for `Ptr<T>` is built on these casts: the bytes of a pointer stored
in reinterpreted memory are those of its integer.

## References

`reference.rs` defines how C++ references are passed between functions and
stored. A C++ reference is a pointer that cannot be null or reseated, so a
reference is a `Ptr` in a wrapper type that records its value category and the
cv-qualification of what it refers to:

| C++                              | Refcount model            | Unsafe model                    |
| -------------------------------- | ------------------------- | ------------------------------- |
| `T &`                            | `LvalueRef<T>`            | `LvalueRefUnsafe<T>`            |
| `const T &`                      | `LvalueRef<Const<T>>`     | `LvalueRefUnsafe<Const<T>>`     |
| `T &&`                           | `RvalueRef<T>`            | `RvalueRefUnsafe<T>`            |
| `const T &&`                     | `RvalueRef<Const<T>>`     | `RvalueRefUnsafe<Const<T>>`     |
| a class object passed by value   | `ParameterObject<T>`      | `ParameterObjectUnsafe<T>`      |

`Const<T>` and `Volatile<T>` are marker types (`PhantomData`) that only appear
as type arguments. The `Cv` trait maps a possibly qualified type to its object
type: `<Const<T> as Cv>::Object` is `T`. A reference to `T` and a reference to
`Const<T>` both hold a `Ptr<T>`. The qualifiers exist in the types only: they
decide which reference binds as which, and they do not restrict what is done
through the pointer.

### LvalueRef and RvalueRef

`bind` binds a reference to the object that a pointer points to, and
`as_pointer` gives the pointer back. A reference also dereferences to its
pointer, so the object is accessed through the reference with the methods of
`Ptr` (`read`, `write`, `with`, `with_mut`), and a reference is a base of
`field!`:

```cpp
int read(const int &v) { return v; }
void bump(int &v) { v++; }
// ...
bump(k);
int r = read(k);
```

```rust
pub fn read_0(v: LvalueRef<Const<i32>>) -> i32 {
    return (v.read());
}
pub fn bump_1(v: LvalueRef<i32>) {
    v.with_mut(|__v| __v.postfix_inc());
}
// ...
({ bump_1(<LvalueRef<i32>>::bind(k.as_pointer())) });
let mut r: i32 = ({ read_0(<LvalueRef<Const<i32>>>::bind(k.as_pointer())) });
```

The receiver of a method is an `LvalueRef<Self>`, or an `LvalueRef<Const<Self>>`
for a const method, and the body takes the pointer out first:

```rust
pub fn get(this: LvalueRef<Const<Self>>) -> i32 {
    let this = this.as_pointer();
    return (elem!(this.with(|__s| __s.data.clone()), 0).read());
}
```

A local reference variable is a reference too, and a reference to a temporary
binds to the storage of the temporary (see
[Temporary Materialization](../codegen/temporaries.md)):

```cpp
int &lr = k;
const int &cr = 6;
```

```rust
let lr: LvalueRef<i32> = <LvalueRef<i32>>::bind(k.as_pointer());
temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
let cr: LvalueRef<Const<i32>> =
    <LvalueRef<Const<i32>>>::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(6))));
```

A reference converts to a more cv-qualified one, and an rvalue reference to a
const lvalue reference, with `.into()` (`From` impls). There is no conversion
that drops `Const` or `Volatile`, and none from an lvalue reference to an rvalue
reference.

A reference is itself an object that can be stored, e.g., a reference member of
a struct:

```cpp
struct R { int &r; };
R r{k};
r.r = 4;
```

```rust
pub struct R {
    #[offset(0)]
    #[byte_size(8)]
    pub r: LvalueRef<i32>,
}
// ...
let mut r: R = R {
    r: <LvalueRef<i32>>::bind(k.as_pointer()),
};
r.r.write(4);
```

For that, `LvalueRef` and `RvalueRef` implement `ByteRepr` (as a pointer),
`ZeroInitialization` (a reference to nothing) and the requirement traits of
`rules/requirements` for construction, destruction, assignment, swap and
comparison. Copy and move construction copy the reference. Assignment, swap and
comparison act on the objects referred to, as in C++.

Three type-level traits of `rules/requirements/type.traits.rs` are implemented
for the reference types in `reference.rs`:

- `AddLvalueReference` and `AddRvalueReference` implement reference collapsing:
  `<RvalueRef<T> as AddLvalueReference>::Type` is `LvalueRef<T>`, and
  `<LvalueRef<T> as AddRvalueReference>::Type` is `LvalueRef<T>`.
- `RemoveCvref` gives the object type: `<LvalueRef<Const<T>> as
  RemoveCvref>::Type` is `T`.
- `ForwardLvalue::forward_lvalue` is `std::forward<Self &>(v)`. For a reference
  type it takes an `LvalueRef` to a stored reference and gives an `LvalueRef` to
  the object that the stored reference refers to, since an lvalue of reference
  type is that object.

### Binding with extension methods

Generated code and rules also bind references with extension methods, so that
the same text works in both models. They come from three traits:

| Trait                    | Methods                                    |
| ------------------------ | ------------------------------------------ |
| `ReferenceBinding`       | `bind_lvalue`, `bind_rvalue`               |
| `ConstReferenceBinding`  | `bind_lvalue_const`, `bind_rvalue_const`   |
| `ParameterObjectBinding` | `bind_parameter_object`                    |

On a `Ptr<T>` they give the refcount types, and on a raw pointer or a Rust
reference the unsafe ones. The result type is an associated type of the trait
(`Lvalue`, `Rvalue`, `LvalueConst`, `RvalueConst`, `ParameterObject`), so the
call site does not name it:

```rust
// vec.push_back(1);  refcount model
CxxVector::push_back_rvalue(
    (vec_.as_pointer()).bind_lvalue(),
    ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
);
// The same call in the unsafe model.
CxxVector::push_back_rvalue((&mut vec_).bind_lvalue(), (&mut (1)).bind_rvalue());
```

A pointer to const of the unsafe model (`*const T` or `&T`) implements only
`ConstReferenceBinding`, so it binds only to a reference to const.

The traits are also implemented for the references themselves, which binds a
reference to the object that another reference refers to. A reference to a
non-const object binds as any of the four, and a reference to const only as a
reference to const:

```rust
// get(lr), where lr is an LvalueRef<i32> and get takes a const int &
get_0(((lr).clone()).bind_lvalue_const())
```

### ParameterObject

`ParameterObject<T>` is a class object that C++ passes by value: the caller
constructs the parameter in storage of its own and passes a pointer to it, as
C++ ABIs do, so that the copy or move constructor runs exactly once, in the
caller. Like a reference, it has `bind` and `as_pointer`, and it dereferences to
the pointer:

```cpp
int take(Buf b) { return b.get(); }
// ...
int t = take(a);
```

```rust
pub fn take_2(b: ParameterObject<Buf>) -> i32 {
    return ({ Buf::get(LvalueRef::bind((b.as_pointer()).clone())) });
}
// ...
let mut t: i32 = {
    temporary!(__tmp_0: Value<Buf > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    ({
        temporary!(
            __tmp_0,
            Buf::constructor_2(
                __tmp_0.as_pointer(),
                <LvalueRef<Const<Buf>>>::bind(a.as_pointer())
            )
        );
        take_2(ParameterObject::bind(__tmp_0.as_pointer()))
    })
};
```

The parameter object is a temporary of the caller, so the caller also destroys
it, at the end of the full-expression.

### References in the unsafe model

`LvalueRefUnsafe<T>` and `RvalueRefUnsafe<T>` hold a raw pointer and are `Copy`.
`bind` takes a `*const U` of any pointee type, which `&T`, `&mut T` and `*mut T`
coerce to. `as_ptr` gives the raw pointer back as a `*mut T`, and a reference to
const also has `as_const_ptr`, which gives a `*const T` to the object. They
dereference to the object (`CvUnsafe::Object`, the type without its qualifiers),
so `*v` reads and writes it:

```rust
pub unsafe fn read_0(v: LvalueRef<Const<i32>>) -> i32 {
    return (*v);
}
pub unsafe fn bump_1(mut v: LvalueRef<i32>) {
    (*v).postfix_inc();
}
// ...
bump_1(<LvalueRef<i32>>::bind(&mut k));
let mut r: i32 = read_0(<LvalueRef<Const<i32>>>::bind(&k));
```

The code above names `LvalueRef` because a file of the unsafe model imports
`libcc2rs::unsafe_model::*`, which exports `LvalueRefUnsafe` under that name
(see [Overview](./overview.md)). `ParameterObjectUnsafe<T>` holds a `*mut T`,
is `Copy`, dereferences to `T`, and binds as a reference with the extension
methods.

## Objects

`object.rs` and the `assign!` and `temporary!` macros implement the lifetime of
a C++ object of class type: its storage is zero-initialized, a constructor runs
on a pointer to the storage, and the destructor runs at the end of the scope.
The constructors and destructors themselves are the requirement traits
`Constructor<Args>` and `Destructible` from `rules/requirements`, or inherent
functions named `constructor_N` that the code generator emits for a translated
class.

### object!

`object!` declares a local variable of class type. It has three forms:

```rust
// Buf a(4);  with the constructor named
object!(a, Buf::constructor_1(4));
// The same for a type whose constructor is a function named `construct`.
object!(a, Buf(4));
// Constructed in any other way, from a pointer to the storage (`e: Ptr<T>`).
// Buf e = make();
object!(e, (Buf), |e| ({ make_0(e.clone(),) }));
```

The first form expands to the storage, the constructor call and a destructor
guard:

```rust
let a: Value<Buf> = libcc2rs::__object::storage::<Buf>(); // Rc::new(RefCell::new(Buf::zero_init()))
Buf::constructor_1(AsPointer::<Buf>::as_pointer(&a), 4);
let _dtor = libcc2rs::__object::DestroyGuard::new(&a);
```

So a constructor is a function whose first parameter is the `Ptr<Self>` of
zero-initialized storage, and `T` must implement `ZeroInitialization` and
`Destructible`. The third form runs its initializer in a block in which the
closure parameter is that `Ptr<T>`, between the storage and the guard. It is
what a function that returns a class object by value is called with, as `make_0`
above, which constructs its result in the storage that its first parameter
points to, and what a library type constructed by a rule uses:

```rust
// std::vector<int> vec;
object!(vec_, (CxxVector<i32>), |vec_| Constructor::construct(
    (vec_.clone()),
    ()
));
```

`object_unsafe!` has the same three forms. Its storage is
`let mut a: T = <T as ZeroInitializationUnsafe>::zero_init()`, the constructor
gets `&raw mut a`, and the guard is a `DestroyGuardUnsafe`.

### DestroyGuard

A `DestroyGuard` holds a reference to the `Value` of a local object and runs
its C++ destructor (`Destructible::destroy`, on an `LvalueRef` bound to the
object) when it goes out of scope, which is where C++ destroys the local; Rust
drops locals in reverse order of declaration, as C++ destroys them. The code
generator also emits it directly for a variable that it initializes without
`object!`:

```cpp
Tag arr[2];   // struct Tag { int tag; ~Tag() {} };
```

```rust
let arr: Value<Box<[Tag]>> = Rc::new(RefCell::new(
    (0..2).map(|_| <Tag>::default()).collect::<Box<[Tag]>>(),
));
let _dtor_arr = DestroyGuard::new(&arr);
```

`DestroyGuardUnsafe` is the same over a `*mut T`.

### assign! and temporary!

`assign!(a = b)` calls the C++ copy assignment of the class
(`CopyAssignable::copy_assign`), and `assign!(a = RvalueRef(b))` the move
assignment (`MoveAssignable::move_assign`). Each operand is a variable
(`Value<T>`), a reference (`Ptr<T>`), or `*p` for the object that pointer `p`
points to. The source is evaluated first, and the result is what `operator=`
returns:

```cpp
d = a;
d = std::move(a);
*p = a;
```

```rust
assign!(d = a);
assign!(d = RvalueRef(a));
assign!(*p = a);
```

`temporary!` declares and constructs a C++ temporary. It has three forms:

```rust
temporary!(t: T = init);    // let mut t: T = init; and an unarmed guard
temporary!(t, construct);   // { construct; arm the guard; t.as_pointer() }
temporary!(t = value);      // { t = value; arm the guard; t.as_pointer() }
```

The first declares the storage at the start of the full-expression, with a guard
that destroys the temporary at the end of the full-expression only if it was
constructed. The other two construct it where C++ evaluates it, in its storage
or by assignment, arm the guard, and give the pointer to it (see
[Temporary Materialization](../codegen/temporaries.md)). The call of `take`
under [ParameterObject](#parameterobject) uses the first two.
`assign_unsafe!` and `temporary_unsafe!` are the same in the unsafe model, where
the result of `temporary_unsafe!` is `&mut t`.

### Static storage

A global or static object is a `thread_local!` `Value<T>`. `static_storage.rs`
runs the destructors of such objects at exit: the initializer of the object
registers its destructor with `register_static_destructor`, and the translated
`main` ends with `libcc2rs::cpp2rust_exit(main_0())`, which runs the registered
destructors in reverse order of registration and exits (see
[Global Variables](../codegen/globals.md)):

```cpp
Buf g(3);
```

```rust
thread_local!(
    pub static g_4: Value<Buf> = {
        let __static: Value<Buf> = Rc::new(RefCell::new({
            let __v: Value<Buf> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Buf::constructor_1(__v.as_pointer(), 3);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                g_4.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
```
