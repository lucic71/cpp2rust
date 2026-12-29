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
int deref(int a) { int *p = &a; return *p; }
```

the unsafe model produces (attributes and constructors omitted)

```rust
pub struct Item {
    pub id: i32,
    pub name: [libc::c_char; 8],
    pub refs: CxxVector<i32>,
}
pub unsafe fn count_0(item: LvalueRef<Item>) -> i32 {
    let item = (item.as_ptr() as *mut Item);
    return (*item).id;
}
pub unsafe fn deref_2(mut a: i32) -> i32 {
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
    let item = item.as_pointer();
    return item.with(|__s| __s.id);
}
pub fn deref_2(a: i32) -> i32 {
    let a: Value<i32> = Rc::new(RefCell::new(a));
    let mut p: Ptr<i32> = (a.as_pointer());
    return (p.read());
}
```

`i32`, `libc::c_char`, `i8` and `CxxVector<i32>` come from type rules; the
rest of the shape comes from the converter.

Fields are stored inline in their struct, arrays and library containers
included, so a whole struct lives in a single `Value` in the refcount model,
like the elements of an array (see [Boxing](types/boxing.md)). A pointer to a
field records the allocation of the struct plus the byte offset of the field
in it, which the `#[offset(N)]` attributes give (see
[Pointers to fields](../runtime/rc.md#pointers-to-fields)).
