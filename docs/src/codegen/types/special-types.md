# Special-cased Library Types

Library types are translated by [type rules](../../rules/overview.md), and
the converter does nothing for them beyond applying the rule. It has no code
that knows `std::unique_ptr`, `std::string`, `std::vector`, `std::map`, their
iterators, or `std::move` by name: their types, constructors, methods,
operators, default values and destruction all come from rules and from the
requirement impls that connect them to user classes (see
[Traits](./traits.md)).

What the rules of the repository produce for a few common declarations, as a
reference for the shapes that rules are substituted into:

```cpp
std::string st = "x";
std::unique_ptr<int> up = std::make_unique<int>(1);
std::vector<Item> v;
Item b(1), c(2);
b = std::move(c);
```

```rust
// unsafe
object!(st, (Vec<libc::c_char>), |st| (st).write(
    std::slice::from_raw_parts(
        (c"x".as_ptr()),
        (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
    )
    .to_vec(),
));
object!(up, (Option<Box<i32>>), |up| (up).write(Some(new_object::<
    i32,
    _,
    _,
>(1))));
object!(v, (CxxVector<Item>), |v| Constructor::construct((v), ()));
object!(b, Item::constructor_1(1));
object!(c, Item::constructor_1(2));
assign!(b = RvalueRef(c));
```

```rust
// refcount
object!(st, (Vec<i8>), |st| {
    let mut __bytes =
        (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"x").bind_lvalue_const()))
            .to_c_bytes();
    __bytes.push(0);
    (st.clone()).write(__bytes)
});
object!(up, (Option<Value<i32>>), |up| (up.clone())
    .write(Some(new_object::<i32, _, _>(1))));
object!(v, (CxxVector<Item>), |v| Constructor::construct(
    (v.clone()),
    ()
));
object!(b, Item::constructor_1(1));
object!(c, Item::constructor_1(2));
assign!(b = RvalueRef(c));
```

The converter's part in these lines is the declaration form. `object!`
declares zero-initialized storage, runs the initializer on a pointer to it,
and adds a guard that destroys the object when the block ends. The text of
the initializer comes from the Rust target of the rule of the constructor or
of the initializing call. The Rust type that a rule maps such a type to must
therefore implement `ZeroInitialization` and `Destructible`.

The few library entities that the converter does treat specially are listed
below.

## Output streams

A chain of `<<` whose result type is `std::basic_ostream` is not translated
operator by operator. The converter collects the operands of the whole chain
and emits `write!` calls on the translated stream expression, with one
format string for the chain:

```cpp
std::cout << true << '\n';
std::cout << "n=" << sa[0] << " " << 1.5 << std::endl;
```

```rust
// unsafe
write!(
    (*((libcc2rs::cout_unsafe().bind_lvalue()).as_ptr() as *mut std::fs::File)),
    "{:}\n",
    (true as u8),
);
write!(
    (*((libcc2rs::cout_unsafe().bind_lvalue()).as_ptr() as *mut std::fs::File)),
    "n={:} {:}\n",
    ((&raw mut (*(&mut sa).bind_lvalue().as_ptr())[(0_usize)])
        .bind_lvalue()
        .read()),
    1.5_f64,
);
// refcount
write!(
    (libcc2rs::cout().bind_lvalue()).as_pointer(),
    "{:}\n",
    (true as u8),
);
```

The stream expression itself (`std::cout`) is translated by its rule.
Operands that are `char` pointer values, such as the result of `c_str()`,
are not formatted, since their bytes need not be UTF-8: they are written
with `.write_all(...)` on the same stream, between the `write!` calls of the
operands around them.

## `std::array`

`std::array<T, N>` has no special handling in the converter. Its type rule
maps it to `CxxArray<T, N>`, a struct of the `rules/array` shims whose only
field holds the elements as a built-in array does: a `Box<[T]>` in the
refcount model and a `[T; N]` in the unsafe model. In the refcount model the
length of a built-in array is not part of its type, so `N` in `CxxArray` is
what gives a zero-initialized `std::array` field its `N` elements:

```rust
// rules/array/shim_refcount.rs
#[derive(CppRecord)]
#[byte_size((N * <T as ByteRepr>::byte_size()).max(1))]
pub struct CxxArray<T, const N: usize> {
    #[offset(0)]
    #[byte_size(N * <T as ByteRepr>::byte_size())]
    #[array_len(N)]
    pub elems: Box<[T]>,
}
```

```rust
// rules/array/shim_unsafe.rs
#[repr(transparent)]
pub struct CxxArrayUnsafe<T, const N: usize> {
    pub elems: [T; N],
}
```

## User-defined iterators

For a user class that a rule in use bounds by `IteratorTraits`, the converter
emits an `IteratorTraits` impl with the five member types of
`std::iterator_traits<T>`:

```cpp
struct Input {
  using iterator_category = std::input_iterator_tag;
  using value_type = int;
  using difference_type = std::ptrdiff_t;
  using pointer = int *;
  using reference = int &;
  ...
};
```

```rust
// unsafe
impl IteratorTraits for Input {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = InputIteratorTag;
}
// refcount: the same, except
    type Pointer = Ptr<i32>;
```

The trait name and the five associated type names are hardcoded; the types
on the right-hand side, such as `InputIteratorTag`, come from type rules.

## Calls that are transparent

A call whose rule target is just one of its arguments, such as `std::move(x)`
or `std::forward<T>(x)`, is looked through by the converter when it decides
whether an expression designates an existing object or a temporary. This is
why `b = std::move(c)` above is emitted as `assign!(b = RvalueRef(c))` with
`c` itself as the operand. The converter recognizes such a rule by its
shape, not by the name of the function.

## `std::is_constant_evaluated`

A call to `std::is_constant_evaluated` (or `__builtin_is_constant_evaluated`)
is emitted as the literal `true` or `false`, according to whether the
converter is translating a constant-evaluated expression:

```cpp
constexpr int pick() { return std::is_constant_evaluated() ? 1 : 2; }
```

```rust
pub unsafe fn pick_0() -> i32 {
    return if false { 1 } else { 2 };
}
```

## Pointers to library functions

Taking the address of a library function that has a rule yields the name
`c_<function>`, a function that the runtime library must provide under that
name in both models:

```cpp
size_t (*len)(const char *) = strlen;
```

```rust
// unsafe
let mut len: Option<unsafe fn(*const libc::c_char) -> usize> =
    (Some(c_strlen as unsafe fn(*const libc::c_char) -> usize)
        as Option<unsafe fn(*const libc::c_char) -> usize>);
// refcount
let mut len: FnPtr<fn(Ptr<i8>) -> usize> = FnPtr::<fn(Ptr<i8>) -> usize>::new(c_strlen);
```
