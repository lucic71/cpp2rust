# Special-cased Library Types

Library types are translated by [type rules](../../rules/overview.md), and
the converter does nothing for them beyond applying the rule. It has no code
that knows `std::unique_ptr`, `std::string`, `std::vector`, `std::map`, their
iterators, or `std::move` by name: their types, constructors, methods,
operators, default values and destruction all come from rules and from the
[requirement impls](./traits.md#requirement-impls) that connect them to user
classes.

What the current rules produce for a few common declarations, as a reference
for the shapes that rules are substituted into:

```cpp
std::string st = "x";
std::unique_ptr<int> up = std::make_unique<int>(1);
std::array<int, 2> sa = {1, 2};
std::vector<Item> v;
```

```rust
// unsafe
let mut st: Vec<libc::c_char> = ...;
let _dtor_st = DestroyGuard::new(&raw mut st);
let mut up: Option<Box<i32>> = Some(new_object::<i32, _, _>(1));
let _dtor_up = DestroyGuard::new(&raw mut up);
let mut sa: [i32; 2] = ([1, 2]);
object!(v, (CxxVector<Item>), |v| Constructor::construct((v), ()));
// refcount
let st: Value<Vec<i8>> = Rc::new(RefCell::new(...));
let _dtor_st = DestroyGuard::new(&st);
let up: Value<Option<Value<i32>>> = Rc::new(RefCell::new(Some(new_object::<i32, _, _>(1))));
let _dtor_up = DestroyGuard::new(&up);
let sa: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[i32]>::from(([1, 2]))));
object!(mut v, (CxxVector<Item>), |v| CxxVector::construct((v), ()));
```

The converter's part in these lines is the declaration form (`let`,
`object!`, boxing in `Value`) and the `DestroyGuard`, which it adds for any
variable whose type needs destruction. A library type needs destruction
when its C++ destructor is not trivial, so the Rust type that a rule maps
such a type to must implement `Destructible`.

The few library entities that the converter does treat specially are listed
below.

## Output streams

A chain of `<<` whose result type is `std::basic_ostream` is not translated
operator by operator. The converter collects the operands of the whole chain
and emits `write!` calls on the translated stream expression, with one
format string for the chain:

```cpp
std::cout << true << '\n';
```

```rust
// unsafe
write!((*libcc2rs::cout_unsafe()), "{:}\n", (true as u8),);
// refcount
write!(libcc2rs::cout(), "{:}\n", (true as u8),);
```

The stream expression itself (`std::cout`) is translated by its rule.
Operands that are byte strings are written with `.write_all(...)` on the same
stream instead of being formatted.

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
impl IteratorTraits for p63_assign_input_iterators_Input {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = InputIteratorTag;
}
```

The trait name and the five associated type names are hardcoded; the types
on the right-hand side, such as `InputIteratorTag`, come from type rules.

## Calls that are transparent

A call that a rule translates to its first argument unchanged, such as
`std::move(x)` or `std::forward<T>(x)`, is looked through by the converter
when it decides whether an expression designates an existing object or a
temporary. This is why `b = std::move(c)` is emitted as
`assign!(b = RvalueRef(c))` with `c` itself as the operand.

## `std::is_constant_evaluated`

A call to `std::is_constant_evaluated` (or `__builtin_is_constant_evaluated`)
is emitted as the literal `true` or `false`, according to whether the
converter is translating a constant-evaluated expression.

## Pointers to library functions

Taking the address of a library function that has a rule yields the name
`c_<function>` (for example `c_strlen`), a function that the runtime library
must provide under that name in both models.
