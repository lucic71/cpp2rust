# Traits

The converter gives a user class its C++ behavior in three ways:

- derives on the struct, expanded by the proc macros in `libcc2rs-macros`;
- trait impls written out from the special members that the class defines
  (see [Classes and Structs](./classes.md));
- requirement impls, emitted at the end of the file, which connect the class
  to the traits that library rules bound on.

The converter does not emit `impl Drop`, `impl Clone`, `impl PartialEq`,
`impl PartialOrd`, `impl Ord` or any `std::ops` impl for a user class. The
only standard Rust traits it uses are the `Copy` and `Clone` derives and a
written `impl Default`.

The trait names on this page are hardcoded in the converter. The traits
themselves are defined on the Rust side: the fundamental ones in `libcc2rs`,
and the requirement traits in `rules/requirements/*.rs`, which are built into
`libcc2rs`. Whoever rewrites those files must keep the names and method
signatures listed here.

## The derive list

For a struct or class the list is built in this order. Given the classes of
[Classes and Structs](./classes.md), the results are

| Class                                             | Derives (unsafe model)                                                                    |
| ------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| `Point`: aggregate of two `int`                   | `Copy, Clone, VaArg, CppRecord, Trivial`                                                  |
| `Sq`: user constructor, virtual methods           | `Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable` |
| `Buf`: user copy/move ctor, copy assign, dtor     | `CppRecord, MoveAssignable`                                                               |
| `Holder`: has a `Buf` field, nothing user-written | `CppRecord, Destructible, Memberwise` with `#[memberwise(copy_assign, move_assign)]`      |
| `Item`: user copy ctor and dtor                   | `CppRecord, Memberwise, MoveAssignable` with `#[memberwise(copy_assign)]`                 |
| `W`: user copy ctor, `operator=(W)` by value      | `CppRecord, Destructible, TriviallyDestructible`                                          |

The refcount model produces the same sets, with `CppRecord` before `VaArg`
(`Copy, Clone, CppRecord, VaArg, Trivial`).

The rules, in emission order:

| Derive                          | Emitted when                                                                                                                                 |
| ------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| `Copy`                          | The copy constructor is defaulted, no field has a user copy constructor, the class needs no destruction, and every field is `Copy` in Rust. In the refcount model pointers (`Ptr`) and arrays (`Box<[T]>`) are not. |
| `Clone`                         | The copy constructor is defaulted and no field has a user copy constructor.                                                                  |
| `VaArg`                         | The class is copyable and has no user copy constructor.                                                                                      |
| `CppRecord`                     | Always.                                                                                                                                      |
| `TriviallyDefaultConstructible` | Trivially default constructible but not trivially copyable.                                                                                  |
| `Destructible`                  | No user-provided destructor, and not trivially copyable.                                                                                     |
| `TriviallyDestructible`         | Together with `Destructible`, when the C++ destructor is trivial.                                                                            |
| `Memberwise`                    | The class has a copy or move assignment operator that is not user-provided and is not trivial or deleted. `#[memberwise(...)]` lists which of `copy_assign`, `move_assign`. |
| `Trivial`                       | Trivially copyable and trivially default constructible. Ends the list.                                                                       |
| `TriviallyCopyable`             | Trivially copyable but not trivially default constructible. Ends the list.                                                                   |
| `CopyAssignable`                | Not trivially copyable, copies with `Clone` (see `VaArg`), and no copy assignment is written or memberwise.                                  |
| `MoveAssignable`                | Not trivially copyable, no move assignment is written or memberwise, and the class has some copy assignment.                                 |

A union derives `Copy, Clone, VaArg, CppRecord` in the unsafe model and
`VaArg, FnPtrArg` in the refcount model, followed by the special-member
derives of the table.

### What each derive provides

`CppRecord`

In the refcount model it is `Record + ByteRepr + ZeroInitialization +
FnPtrArg`: field pointers by byte offset (`field!`, `field_ptr!`, using the
`#[offset]` attributes), the byte representation of the struct (using
`#[byte_size]` and `#[byte_align]`), `zero_init()` (using `#[array_len]` to
size array fields), and use as a function pointer argument. In the unsafe
model it is the unsafe `ByteRepr`, `ZeroInitialization` (`unsafe fn
zero_init() -> Self`, every field zero-initialized) and `FnPtrArg`.

`Trivial`

`TriviallyDefaultConstructible` plus `TriviallyCopyable`.

`TriviallyDefaultConstructible`

The marker trait of that name, and `impl Default` returning `zero_init()`.

`TriviallyCopyable`

`CopyAssignable` and `MoveAssignable` that write a clone of the source, a
`Destructible` whose `destroy` does nothing,
`TriviallyCopyConstructible::trivial_copy`,
`TriviallyMoveConstructible::trivial_move`, and the marker traits
`TriviallyCopyAssignable`, `TriviallyMoveAssignable`, `TriviallyDestructible`
and `TriviallyCopyable`.

<a id="destructible"></a>`Destructible`

`impl Destructible` whose `destroy` calls `Destructible::destroy` on each
field, in reverse declaration order.

`TriviallyDestructible`

The marker trait only.

<a id="assignment"></a>`CopyAssignable`, `MoveAssignable`

`copy_assign` writes a clone of the source into the destination;
`move_assign` forwards to `copy_assign`.

`Memberwise`

For each name in `#[memberwise(...)]`, the trait impl that assigns each field
in declaration order with
`CopyAssignable::copy_assign(ReferenceBinding::bind_lvalue(<field of this>), ...)`
or the `MoveAssignable` equivalent. This is the C++ defaulted assignment
operator for classes whose fields have user-written assignment.

`VaArg`

Lets a value of the type be passed through C variadic arguments (see
[Variadic Arguments](../../runtime/va-args.md)).

### Type traits

`IsNothrowMoveConstructible`, `IsCopyConstructible` and `IsThreeWayComparable`
are requirements whose only member is an alias template named `Type`:

```cpp
// rules/requirements/type.traits.cpp
namespace IsNothrowMoveConstructible {
template <class Self>
using Type = typename std::is_nothrow_move_constructible<Self>::type;
} // namespace IsNothrowMoveConstructible
```

They are not derived. When a rule that the program uses bounds a class by one
of them, the converter instantiates the alias for that class and emits the
impl with the result, `TrueType` or `FalseType` (see
[Requirement impls](#requirement-impls)):

```rust
impl IsNothrowMoveConstructible for Item {
    type Type = TrueType;
}
impl IsCopyConstructible for Item {
    type Type = TrueType;
}
```

Rule shims use the associated type to choose between code paths at compile
time, as `std::move_if_noexcept` does.

## Written trait impls

These three traits are implemented from user-written members. The signatures
are fixed in the converter.

| C++ member              | Trait            | Method (unsafe model adds `unsafe`)                                              |
| ----------------------- | ---------------- | -------------------------------------------------------------------------------- |
| `T &operator=(const T &)` | `CopyAssignable` | `fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self>` |
| `T &operator=(T &&)`    | `MoveAssignable` | `fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self>` |
| `~T()`                  | `Destructible`   | `fn destroy(this: LvalueRef<Self>)`                                              |

In an impl translated from a user-written operator, the parameter keeps its
C++ name and the class is spelled by name (`o: LvalueRef<Const<Buf>>`), which
is the same type. Examples are in
[Classes and Structs](./classes.md#assignment).

`Default` is written, not derived, for a class with a non-trivial default
constructor that only initializes fields (see
[Default constructors](./classes.md#default-constructors)).

Constructors are not trait methods. They are the inherent functions
`constructor_N`, and reach library code through `Constructor<Args>`
requirement impls, described next.

## Requirement impls

A library rule is generic Rust code with trait bounds, for example the rule
for `std::vector<T>::push_back` needs to copy or move a `T` into the vector's
storage. The converter does not know these traits. It learns them from the
rules:

- A requirement trait is declared in C++ as a namespace
  `cpp2rust_requirements::<Trait>` (in `rules/requirements/*.cpp`). Its
  function templates are the trait's methods; the first template parameter is
  `Self`, the others are the trait's generic arguments, and each body is one
  statement that states what the method does in C++.
- The Rust trait with the same name and method names is defined in
  `rules/requirements/*.rs`.
- The bounds of a rule name these traits.

When the translated program uses a rule, the converter instantiates the
requirement templates named by the rule's bounds with the program's types,
translates the single statement like any other C++ code, and emits the result
as an impl. For

```cpp
namespace cpp2rust_requirements {
namespace Constructor {
template <class Self, class... Args> void construct(Args &&...args) {
  Self t(static_cast<Args &&>(args)...);
}
}
}
```

and a program that calls `v.push_back(Item(1))` on a `std::vector<Item>`,
where `Item` has the copy constructor `constructor_3`, the unsafe model emits

```rust
impl Constructor<(RvalueRef<Self>,)> for Item {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Item::constructor_3(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Item {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        Item::constructor_3(__return, LvalueRef::bind(args));
    }
}
```

and the refcount model emits

```rust
impl Constructor<(RvalueRef<Self>,)> for Item {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Item::constructor_3(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
```

The C++ statement `Self t(args...)` went through ordinary overload
resolution, which is why moving an `Item` calls its copy constructor: `Item`
has no move constructor. This is the general mechanism by which the inherent
functions of a class (`constructor_N`, `operator_eq`, `operator_lt`,
`operator_cmp`, `to_bool`, ...) meet the bounds of library rules.

The shape of an emitted impl:

- Header: `impl Trait<Args> for SelfType`. `Args` are the template arguments
  after `Self`. A reference type is spelled with its marker
  (`LvalueRef<Const<T>>`, `RvalueRef<T>`). A parameter pack becomes one tuple
  argument. Inside the impl the class itself is spelled `Self`.
- Method name: the name of the C++ function template.
- `__return: *mut T` (unsafe) or `__return: Ptr<T>` (refcount) comes first
  when the body of the requirement is a declaration, that is, when the method
  builds an object. The object is built in `__return`.
- The fixed parameters follow, with the same types as in any translated
  function.
- A parameter pack is one parameter `__args` of tuple type, destructured by
  `let (a, b,) = __args;` as the first statement.
- Reference parameters are then unwrapped as in any function.
- An alias template in the requirement namespace becomes an associated type:
  `type EqualResult = bool;`.

Impls are emitted only when `Self` is a user-defined class that is not a
lambda, with the exception of the forwarding impls described next. Scalars,
pointers and library types must get their impls from the Rust side (blanket
or concrete impls next to the trait definitions).

Rust's orphan rule would reject an impl whose trait arguments forward to a
library type. For a bound that passes a parameter pack through, the converter
adds a last generic argument `OrphanRuleMarker` and declares
`pub struct OrphanRuleMarker;` once in the output:

```rust
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<i32>,), OrphanRuleMarker> for Item {
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Self>);
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Item::constructor_2(__p, (*args));
            __p
        });
    }
}
```

This one comes from `v.emplace_back(2)`: the requirement body is a
`::new (p) Self(args...)` expression, which clang resolved to `Item(int)`.
When two calls with the same argument types select different constructors,
the tuple of the later one ends with `OverloadMarker::<N>` to keep the impls
apart.

A requirement namespace can contain two nested namespaces. Templates in
`optional_clauses` are instantiated only to check that they compile; a
failure is logged and ignored. Templates in any other nested namespace are
optional methods: they are added to the impl when they instantiate. A failure
to instantiate a top-level template is fatal: `the requirement is not met:
Trait::method<types>`.

The hardcoded names in this mechanism are `OrphanRuleMarker`,
`OverloadMarker`, `__return`, `__args`, the reference markers, and the bound
name `DefaultConstructible`, which is skipped for a type that is only named
and never default-constructed. Every trait and method name comes from the
rules.

## IteratorTraits

`IteratorTraits` is a requirement with five alias templates, one per member
type of `std::iterator_traits<T>`
(`rules/requirements/iterator.cpp17.cpp`). When a rule that the program uses
bounds a user class by it, the converter emits `impl IteratorTraits` with the
five types, in the order of the aliases. Given

```cpp
struct It {
  using iterator_category = std::forward_iterator_tag;
  using value_type = int;
  using difference_type = long;
  using pointer = int *;
  using reference = int &;
  int *p;
  ...
};
```

the unsafe model produces

```rust
impl IteratorTraits for Name {
    type DifferenceType = ...;
    type ValueType = ...;
    type Pointer = ...;
    type Reference = ...;
    type IteratorCategory = ...;
}
```

with the five member types of `std::iterator_traits<T>`, in this order.
