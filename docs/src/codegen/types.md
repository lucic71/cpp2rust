# Types

Every type the converter prints goes through `Convert(QualType)`. It first
asks the [type rules](../rules/writing-rules.md) for a mapping, so library
types, typedef names such as `size_t`, and all built-in scalar types are
resolved by rules. Only the type constructors of the language (pointers,
references, arrays, function types) and user-defined types are handled by the
converter's own `Visit*Type` methods, described in the subpages.

Given

```cpp
struct Item {
  int id;
  char name[8];
  std::vector<int> refs;
};

int count(Item &item) { return item.id; }
int byval(Item item) { return item.id; }
int deref(int a) { int *p = &a; return *p; }
```

the unsafe model produces (attributes and constructors omitted)

```rust
pub struct Item {
    pub id: i32,
    pub name: [libc::c_char; 8],
    pub refs: CxxVector<i32>,
}
pub unsafe fn count_0(mut item: LvalueRef<Item>) -> i32 {
    return (*item).id;
}
pub unsafe fn byval_2(mut item: ParameterObject<Item>) -> i32 {
    return (*item).id;
}
pub unsafe fn deref_1(mut a: i32) -> i32 {
    let mut p: *mut i32 = (&mut a as *mut i32);
    return (*p);
}
```

and the refcount model produces

```rust
pub struct Item {
    #[offset(0)]
    pub id: i32,
    #[offset(4)]
    #[byte_size(8)]
    #[array_len(8)]
    pub name: Box<[i8]>,
    #[offset(16)]
    #[byte_size(24)]
    pub refs: CxxVector<i32>,
}
pub fn count_0(item: LvalueRef<Item>) -> i32 {
    return item.with(|__s| __s.id);
}
pub fn byval_2(item: ParameterObject<Item>) -> i32 {
    return item.with(|__s| __s.id);
}
pub fn deref_1(a: i32) -> i32 {
    let a: Value<i32> = Rc::new(RefCell::new(a));
    let mut p: Ptr<i32> = (a.as_pointer());
    return (p.read());
}
```

`i32`, `libc::c_char`, `i8` and `CxxVector<i32>` come from type rules; the
rest of the shape comes from the converter:

- A reference is a marker type, `LvalueRef<T>` or `RvalueRef<T>`, over a
  pointer to the object. Both models spell it the same way.
- `Item` has a non-trivial copy constructor and destructor because of its
  vector field, so C++ passes it by value through a pointer to an object of
  the caller. The parameter is a `ParameterObject<Item>`, bound to a
  temporary that the caller creates (see
  [Temporary Materialization](./temporaries.md)).
- A scalar parameter is a plain Rust value. In the refcount model `a` is
  rebound to a `Value<i32>` because its address is taken (see
  [Boxing](types/boxing.md)).

Fields are stored inline in their struct, arrays and library containers
included, so a whole struct lives in a single `Value` in the refcount model,
like the elements of an array. A pointer to a field records the allocation of
the struct plus the byte offset of the field in it, which the `#[offset(N)]`
attributes give (see [Reference Counting](../runtime/rc.md)).

The subpages:

- [Type Mappings](types/mappings.md): the spelling of each C++ type.
- [Boxing](types/boxing.md): when a refcount-model variable is a `Value`.
- [Naming](types/naming.md): the Rust names of records, functions, methods
  and generated helpers.
- [Classes and Structs](types/classes.md), [Traits](types/traits.md),
  [Enums](types/enums.md), [Unions](types/unions.md),
  [Bit-fields](types/bitfields.md).
- [Pointers and References](types/pointers.md), [Casts](types/casts.md),
  [Function Pointers](types/fn-pointers.md), [Lambdas](types/lambdas.md).
- [Special-cased Library Types](types/special-types.md): the few library
  entities that the converter knows by name.
