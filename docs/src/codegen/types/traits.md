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
themselves are defined on the Rust side: the reference markers and
`ReferenceBinding` in `libcc2rs/src`, the special-member and requirement
traits (`Constructor`, `CopyAssignable`, `MoveAssignable`, `Destructible`,
`ZeroInitialization`, ...) in `rules/requirements/*.rs`, and `IteratorTraits`
in the `shim_refcount.rs` and `shim_unsafe.rs` files of
`rules/iterator_category`. `libcc2rs/build.rs` includes every
`rules/requirements/*.rs` file and every `rules/<dir>/shim_<model>.rs` file
into the `libcc2rs` crate and re-exports their items from its root. Whoever
rewrites those files must keep the names and method signatures listed here.

## The derive list

For a struct or class the list is built in a fixed order. For the classes used
as examples on this page and in [Classes and Structs](./classes.md), the
results are

| Class                                                  | Derives (unsafe model)                                                                               |
| ------------------------------------------------------ | ---------------------------------------------------------------------------------------------------- |
| `Point`: aggregate of two `int`                        | `Copy, Clone, VaArg, CppRecord, Trivial`                                                             |
| `P2`: one `int`, user constructor `P2(int)`            | `Copy, Clone, VaArg, CppRecord, TriviallyCopyable`                                                   |
| `Sq`: user constructor, virtual methods                | `Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable` |
| `Buf`: user copy/move ctor, copy assign, dtor          | `CppRecord, MoveAssignable`                                                                          |
| `Holder`: has a `Buf` field, nothing user-written      | `CppRecord, Destructible, Memberwise` with `#[memberwise(copy_assign, move_assign)]`                 |
| `Item`: user copy ctor and dtor                        | `CppRecord, Memberwise, MoveAssignable` with `#[memberwise(copy_assign)]`                            |
| `Node`: user dtor only                                 | `Clone, VaArg, CppRecord, Memberwise, MoveAssignable` with `#[memberwise(copy_assign)]`              |
| `W`: user copy ctor, `operator=(W)` by value           | `CppRecord, Destructible, TriviallyDestructible`                                                     |
| `Decl`: declares `operator=(const Decl &)` and `~Decl` | `Clone, VaArg, CppRecord, TriviallyDefaultConstructible, MoveAssignable`                             |

The refcount model produces the same sets, with `CppRecord` before `VaArg`
(`Copy, Clone, CppRecord, VaArg, Trivial`), and without `Copy` for a class
that has a pointer or an array field.

The rules, in emission order:

| Derive                          | Emitted when                                                                                                                                 |
| ------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| `Copy`                          | The copy constructor is defaulted, no field has a user copy constructor, the class needs no destruction, and every field is `Copy` in Rust. A field of class type is `Copy` when its own derive list, or the type rule of its library type, has `Copy`. In the refcount model pointers (`Ptr`) and arrays (`Box<[T]>`) are not. |
| `Clone`                         | The copy constructor is defaulted and no field has a user copy constructor.                                                                  |
| `VaArg`                         | The class is copyable and has no user copy constructor.                                                                                      |
| `CppRecord`                     | Always.                                                                                                                                      |
| `TriviallyDefaultConstructible` | Trivially default constructible but not trivially copyable.                                                                                  |
| `Destructible`                  | No user-provided destructor, and not trivially copyable.                                                                                     |
| `TriviallyDestructible`         | Together with `Destructible`, when the C++ destructor is trivial.                                                                            |
| `Memberwise`                    | The class has a copy or move assignment operator that is not user-provided and that cannot be done by assigning a clone: the class is not passed in registers, has a user-defined copy constructor, or has a field with a translated assignment operator. `#[memberwise(...)]` lists which of `copy_assign`, `move_assign`. |
| `Trivial`                       | Trivially copyable and trivially default constructible. Ends the list.                                                                       |
| `TriviallyCopyable`             | Trivially copyable but not trivially default constructible. Ends the list.                                                                   |
| `CopyAssignable`                | Not trivially copyable, copies with `Clone` (see `VaArg`), and no copy assignment is written or memberwise.                                  |
| `MoveAssignable`                | Not trivially copyable, no move assignment is written or memberwise, and the class has some copy assignment.                                 |

A union derives `Copy, Clone, VaArg, CppRecord` in the unsafe model and
`VaArg, FnPtrArg` in the refcount model, followed by the special-member
derives of the table (see [Unions](./unions.md)).

### What each derive provides

`CppRecord`

In the refcount model it is `Record + ByteRepr + ZeroInitialization +
FnPtrArg`: field pointers by byte offset (`field!`, `field_ptr!`, using the
`#[offset]` attributes), the byte representation of the struct (using
`#[byte_size]` and `#[byte_align]`), `zero_init()` (the `zero_init()` of each
field, using `#[array_len]` to size array fields), and use as a function
pointer argument. In the unsafe model it is the unsafe `ByteRepr`,
`ZeroInitialization` (`unsafe fn zero_init() -> Self`, a value with all its
bytes zero) and `FnPtrArg`.

`Trivial`

`TriviallyDefaultConstructible` plus `TriviallyCopyable`.

`TriviallyDefaultConstructible`

The marker trait of that name, and `impl Default` returning `zero_init()`.

`TriviallyCopyable`

`CopyAssignable` and `MoveAssignable` as derived below, a `Destructible`
whose `destroy` does nothing, `TriviallyCopyConstructible::trivial_copy` and
`TriviallyMoveConstructible::trivial_move`, which return a clone of the
source, and the marker traits `TriviallyCopyAssignable`,
`TriviallyMoveAssignable` and `TriviallyDestructible`. A type with all of
these is `TriviallyCopyable` through a blanket impl.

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
`CopyAssignable::copy_assign(ReferenceBinding::bind_lvalue(<field of this>), LvalueRef::bind(<field of src>))`
or the `MoveAssignable` equivalent with `RvalueRef::bind`. This is the C++
defaulted assignment operator for classes whose fields have user-written
assignment.

`VaArg`

Lets a value of the type be passed through C variadic arguments (see
[Variadic Functions](../../runtime/va-args.md)).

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

| C++ member                | Trait            | Method (unsafe model adds `unsafe`)                                                     |
| ------------------------- | ---------------- | --------------------------------------------------------------------------------------- |
| `T &operator=(const T &)` | `CopyAssignable` | `fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self>` |
| `T &operator=(T &&)`      | `MoveAssignable` | `fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self>`        |
| `~T()`                    | `Destructible`   | `fn destroy(this: LvalueRef<Self>)`                                                     |

In an impl translated from a user-written operator, the parameter keeps its
C++ name and the class is spelled by name (`o: LvalueRef<Const<Buf>>`), which
is the same type. Examples are in
[Classes and Structs](./classes.md#assignment).

`Default` is written, not derived, for a class with a non-trivial default
constructor that only gives values to the fields (see
[Default constructors](./classes.md#default-constructors)).

Constructors are not trait methods. They are the inherent functions
`constructor_N`, and reach library code through `Constructor<Args>`
requirement impls, described next.

## Requirement impls

A library rule is generic Rust code with trait bounds, for example the rule
for `std::vector<T>::push_back(T &&)`, which needs to move a `T` into the
vector's storage and to destroy it:

```rust
unsafe fn f73<
    T1: Cpp17Erasable<T2> + Cpp17MoveInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: RvalueRef<T1>,
) {
    CxxVector::push_back_rvalue(a0, a1)
}
```

The converter does not know these traits. It learns them from the rules:

- A requirement trait is declared in C++ as a namespace
  `cpp2rust_requirements::<Trait>` (in `rules/requirements/*.cpp`). Its
  function templates are the trait's methods; the first template parameter is
  `Self`, the others are the trait's generic arguments, and each body is one
  statement that states what the method does in C++.
- A namespace `cpp2rust_concepts::<Trait>` declares a trait that has no
  method of its own to translate. Its `check` template only calls the
  requirement templates that the trait is made of.
- The Rust trait with the same name and method names is defined in
  `rules/requirements/*.rs`.
- The bounds of a rule name these traits.

When the translated program uses a rule, the converter instantiates the
templates of the namespaces named by the rule's bounds with the program's
types, follows the calls that the instantiated bodies make to other
requirement templates, translates the single statement of each requirement
method like any other C++ code, and emits the result as an impl. For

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
where `Item` has the copy constructor `constructor_3`, the bound
`Cpp17MoveInsertable` leads to `Constructor::construct<Item, Item &&>` and
`Constructor::construct<Item, const Item &>`, and the unsafe model emits

```rust
impl Constructor<(RvalueRef<Self>,)> for Item {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (mut args,) = __args;
        Item::constructor_3(__return, (args.as_ptr() as *mut Self).bind_lvalue_const());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Item {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        Item::constructor_3(__return, (args.as_ptr() as *const Self).bind_lvalue_const());
    }
}
```

and the refcount model emits

```rust
impl Constructor<(RvalueRef<Self>,)> for Item {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        Item::constructor_3(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_lvalue_const(),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Item {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        Item::constructor_3(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_lvalue_const(),
        );
    }
}
```

The C++ statement `Self t(args...)` went through ordinary overload
resolution, which is why moving an `Item` calls its copy constructor: `Item`
has no move constructor. This is the general mechanism by which the inherent
functions of a class (`constructor_N`, `operator_eq`, `operator_lt`,
`operator_cmp`, `to_bool`, ...) meet the bounds of library rules. For a
user-defined iterator `It` that is passed to `std::find`, the requirements

```cpp
namespace Indirection {
template <class Self, class L = const Self &>
using IndirectionResult = decltype(*static_cast<L (*)()>(nullptr)());

template <class Self, class L = const Self &>
auto indirection(L a) -> IndirectionResult<Self, L> {
  return *a;
}
} // namespace Indirection

namespace Cpp17EqualityComparable {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using EqualResult = decltype(static_cast<L (*)()>(nullptr)() ==
                             static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
void equal(L a, R b) {
  EqualResult<Self, U, L, R> t = a == b;
}
} // namespace Cpp17EqualityComparable
```

become, in the unsafe model,

```rust
impl Indirection<LvalueRef<Const<Self>>> for It {
    type IndirectionResult = LvalueRef<i32>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        <LvalueRef<i32>>::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *mut i32)),
        )
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for It {
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(Self::operator_eq(
            LvalueRef::bind(&raw const (*a)),
            (b).bind_lvalue_const(),
        ));
    }
}
```

The shape of an emitted impl:

- Header: `impl Trait<Args> for SelfType`. `Args` are the template arguments
  after `Self`, defaulted ones included. A reference type is spelled with its
  marker (`LvalueRef<Const<T>>`, `RvalueRef<T>`). A parameter pack becomes one
  tuple argument. Inside the impl the class itself is spelled `Self`.
- An alias template in the requirement namespace becomes an associated type:
  `type EqualResult = bool;`.
- Method name: the name of the C++ function template.
- `__return: *mut T` (unsafe) or `__return: Ptr<T>` (refcount) comes first
  when the body of the requirement is a declaration, that is, when the method
  builds an object. The object is built in `__return`. A body that is a
  `return` statement gives the method a return type instead.
- The fixed parameters follow, with the same types as in any translated
  function.
- A parameter pack is one parameter `__args` of tuple type, destructured by
  `let (a, b,) = __args;` as the first statement.

Impls are emitted only when `Self` is a user-defined class that is not a
lambda, with the exception of the forwarding impls described next. Scalars,
pointers and library types must get their impls from the Rust side (blanket
or concrete impls next to the trait definitions).

### Forwarded arguments

A rule such as the one for `emplace_back` passes a parameter pack through to
a bound:

```rust
unsafe fn f114<
    T1: Cpp17EmplaceConstructible<T2, T3, OrphanRuleMarker>
        + Cpp17Erasable<T2>
        + Cpp17MoveInsertable<T2>
        + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
    T3,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: T3,
) -> LvalueRef<T1> {
    CxxVector::emplace_back(a0, a1)
}
```

The call passes the arguments as one tuple of bound references, and the impl
of the bound receives it. Such an impl is emitted for any `Self` type, not
only for user classes. Rust's orphan rule rejects an impl of a library trait
for a library type unless one of the trait's arguments is a type of the
output crate, so the converter adds a last generic argument
`OrphanRuleMarker` to every such impl and declares
`pub struct OrphanRuleMarker;` once in the output. For `v.emplace_back(2)` on
a `std::vector<Item>`:

```rust
CxxVector::emplace_back((&mut v).bind_lvalue(), (<RvalueRef<i32>>::bind(&mut (2)),));

pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<i32>,), OrphanRuleMarker> for Item {
    unsafe fn emplace_construct(
        mut a: LvalueRef<CxxAllocator<Self>>,
        mut p: *mut Self,
        __args: (RvalueRef<i32>,),
    ) {
        let (mut args,) = __args;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Item::constructor_2(__p, (*args));
            __p
        });
    }
}
```

The requirement body is a `::new (p) Self(args...)` expression, which clang
resolved to `Item(int)`.

When two calls with the same Rust argument types select different
constructors, the tuple of the later one ends with `OverloadMarker::<N>` to
keep the impls apart. With `Two(long)` as `constructor_1` and
`Two(long long)` as `constructor_2`, both of which take an `i64`:

```cpp
tv.emplace_back(1L);
tv.emplace_back(2LL);
```

```rust
CxxVector::emplace_back(
    (&mut tv).bind_lvalue(),
    (<RvalueRef<i64>>::bind(&mut (1_i64)),),
);
CxxVector::emplace_back(
    (&mut tv).bind_lvalue(),
    (<RvalueRef<i64>>::bind(&mut (2_i64)), OverloadMarker::<1>),
);

impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<i64>,), OrphanRuleMarker> for Two {
    unsafe fn emplace_construct(
        mut a: LvalueRef<CxxAllocator<Self>>,
        mut p: *mut Self,
        __args: (RvalueRef<i64>,),
    ) {
        let (mut args,) = __args;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Two::constructor_1(__p, (*args));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Self>,
        (RvalueRef<i64>, OverloadMarker<1>),
        OrphanRuleMarker,
    > for Two
{
    unsafe fn emplace_construct(
        mut a: LvalueRef<CxxAllocator<Self>>,
        mut p: *mut Self,
        __args: (RvalueRef<i64>, OverloadMarker<1>),
    ) {
        let (mut args, _) = __args;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Two::constructor_2(__p, (*args));
            __p
        });
    }
}
```

No forwarding impl is emitted when C++ code cannot tell whether the object is
built in the container's storage or built first and moved there: the class is
passed in registers, the arguments have no side effects, and the selected
constructor is trivial or has an empty body and initializes its fields only
from constants and its parameters. The call then builds the object and passes
it as the argument. For
`struct P2 { int a; P2(int x) : a(x) {} };` and `pv.emplace_back(3)`:

```rust
// unsafe
CxxVector::emplace_back((&mut pv).bind_lvalue(), {
    let mut __v: P2 = ZeroInitialization::zero_init();
    P2::constructor_1(&raw mut __v, 3);
    __v
});
// refcount
CxxVector::emplace_back((pv.as_pointer()).bind_lvalue(), {
    let __v: Value<P2> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
    P2::constructor_1(__v.as_pointer(), 3);
    Rc::try_unwrap(__v).ok().unwrap().into_inner()
});
```

### Optional parts and failures

A requirement namespace can contain nested namespaces. Templates in
`optional_clauses` are instantiated only to check that they compile, and to
follow the requirement calls in their bodies; a failure is logged and
ignored. Templates in any other nested namespace (named `optional_members` in
the rules) are optional methods: they are added to the impl when they
instantiate.

A failure to instantiate a top-level template is fatal. A class `It` that is
used as an iterator but has no postfix `operator++` stops the translation
with clang's diagnostics followed by the name of the requirement:

```
<cpp2rust-rules>:477:72: error: cannot increment value of type 'It'
  477 | using PostfixIncrementResult = decltype(static_cast<L (*)()>(nullptr)()++);
      |                                         ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~^
<cpp2rust-rules>:480:3: note: in instantiation of template type alias 'PostfixIncrementResult' requested here
  480 |   PostfixIncrementResult<Self, L> t = a++;
      |   ^
...
LLVM ERROR: the requirement is not met: PostfixIncrement::postfix_increment<struct It, struct It &>
```

The hardcoded names in this mechanism are `cpp2rust_requirements`,
`cpp2rust_concepts`, `optional_clauses`, `OrphanRuleMarker`,
`OverloadMarker`, `__return`, `__args`, the reference markers, and the bound
name `DefaultConstructible`, which is skipped for a type that is only named
and never default-constructed. Every other trait and method name comes from
the rules.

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
impl IteratorTraits for It {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = ForwardIteratorTag;
}
```

and the refcount model the same with `type Pointer = Ptr<i32>;`.
