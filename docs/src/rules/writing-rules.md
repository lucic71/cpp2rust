# Writing Rules

This page shows how to write rules for each kind of C++ construct. In every case
the recipe is the same: write an `fN` (or `tN`) declaration on the C++ side
whose single `return` statement exercises the construct, and a same-named
function on the Rust side giving the translation.

## A rule directory

A rule directory is `rules/<name>/`. The tools look for these files:

```text
rules/<name>/
	src.c                      C rules; also used for C++ programs
	src.cpp                    C++ rules, for every standard from C++11
	src_cxx17.cpp              rules for C++17 and later
	src_until_cxx20.cpp        rules for standards before C++20
	src_cxx17_until_cxx20.cpp  rules for C++17 only
	tgt_unsafe.rs              Rust targets of the unsafe model
	tgt_refcount.rs            Rust targets of the refcount model
	shim_refcount.rs           Rust types and functions the refcount targets call
	shim_unsafe.rs             Rust types and functions the unsafe targets call
```

A `src_*.cpp` file whose name does not have this form is rejected ("unexpected
rule file"). Only one source file and `tgt_unsafe.rs` are needed
(`rules/iomanip` is `src.cpp` plus `tgt_unsafe.rs`): a rule that
`tgt_refcount.rs` does not define uses the function of `tgt_unsafe.rs` in both
models. The rule names of all the source files of a directory share one
namespace.

Three facts about how the tools consume these files explain most of the
restrictions below:

- **The source text of a rule is parsed again inside the translated program.**
  The indexer records the text of each rule declaration, and the converter
  pastes the rules it needs into the user's translation unit, inside
  `namespace cpp2rust_rules::cpp2rust_rules_<name>` (in C, each name is prefixed
  instead). The `#include` lines and everything else in the source file are not
  carried over: only `<new>`, `<type_traits>` and `<utility>` (and `<compare>`
  from C++20) are added. A rule is loaded only when the program uses the entity
  the rule is keyed on, so the program has already included the header that
  declares it. Hence a rule must be a single self-contained declaration, and a
  source file must not declare helpers ("declaration 'X' in rule dir D is not a
  rule").
- **Matching is done by clang.** The converter deduces the template parameters
  of the rule from the operands of the expression in the program, substitutes
  them into the rule's `return` expression, and the rule matches if that
  expression resolves to the same declaration (the same overload, constructor,
  ...) as the program's expression. If several rules match, the most specialized
  one wins; two equally good rules are a fatal error ("use matches several
  rules, none more specialized").
- **The Rust body is spliced inline** at the use, with `a0`, `a1`, ...
  substituted by the translated arguments, `ret` by a pointer to the storage of
  the result, and `T1`, `T2`, ... by the translated types. A body of several
  statements is wrapped in a block. The signature of the Rust function is not
  emitted: it is what `rustc` checks the body against when the rules are built,
  so it must declare each parameter with the type of what the converter passes.

## Parameter and result types

The converter decides how to pass an argument from the type that the **C++
side** of the rule declares for the parameter, and how to use the result from
the return type that the C++ side declares. The Rust side has to declare the
matching type. Both models use the same names: `tgt_refcount.rs` starts with
`use libcc2rs::*;` and `tgt_unsafe.rs` with `use libcc2rs::unsafe_model::*;`.

| C++ parameter                                   | refcount target                | unsafe target              |
| ----------------------------------------------- | ------------------------------ | -------------------------- |
| scalar by value (`int`, `std::size_t`, an enum) | its Rust type (`i32`, `usize`) | the same                   |
| `T *`, `const T *`                              | `Ptr<T>` (`AnyPtr` for `void`) | `*mut T`, `*const T`       |
| `T &`                                           | `LvalueRef<T>`                 | `LvalueRef<T>`             |
| `const T &`                                     | `LvalueRef<Const<T>>`          | `LvalueRef<Const<T>>`      |
| `T &&`                                          | `RvalueRef<T>`                 | `RvalueRef<T>`             |
| `const T &&`                                    | `RvalueRef<Const<T>>`          | `RvalueRef<Const<T>>`      |
| class or dependent type by value                | `ParameterObject<T>`           | `ParameterObject<T>`       |
| forwarded pack `T2 &&...`                       | a bare generic, `a0: T2`       | the same                   |
| C variadic arguments `...`                      | `va: Box<[VaArg]>`             | `...` in an `extern` block |

| C++ result                       | refcount target                   | unsafe target                  |
| -------------------------------- | --------------------------------- | ------------------------------ |
| `void`                           | no return type                    | the same                       |
| scalar                           | its Rust type                     | the same                       |
| pointer                          | `Ptr<T>`                          | `*mut T`, `*const T`           |
| `T &`, `const T &`, `T &&`       | the marker, as for a parameter    | the same                       |
| class or dependent type by value | a first parameter `ret: Ptr<T>`   | a first parameter `ret: *mut T` |

`T` in the right columns is the Rust type that `T` translates to in that model,
e.g., `Vec<i8>` and `Vec<libc::c_char>` for `std::string`, `CxxVector<T1, T2>`
for `std::vector<T1, T2>`, `Box<[T1]>` and `[T1; T2]` for `std::array<T1, T2>`.
The sections below explain each row.

## Free functions

```c
// rules/stat/src.c
int f1(const char *pathname, struct stat *statbuf) {
  return stat(pathname, statbuf);
}
```

```rust
// rules/stat/tgt_unsafe.rs
unsafe fn f1(a0: *const libc::c_char, a1: *mut ::libc::stat) -> i32 {
    libc::stat(a0, a1)
}
```

```rust
// rules/stat/tgt_refcount.rs
fn f1(a0: Ptr<i8>, a1: Ptr<Stat>) -> i32 {
    match a0.with_c_bytes(nix::sys::stat::stat) {
        Ok(__s) => {
            a1.with_mut(|__st| *__st = Stat::from_libc(&__s));
            0
        }
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    }
}
```

For `int rc = stat("f", &st);` in a C++ program the unsafe model emits

```rust
let mut rc: i32 = libc::stat((c"f".as_ptr()), (&mut st as *mut ::libc::stat));
```

and the refcount model emits the `match` as a block expression:

```rust
let mut rc: i32 = {
    let mut __tmp_0 = { (st.as_pointer()) };
    match (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"f").bind_lvalue_const()))
        .with_c_bytes(nix::sys::stat::stat)
    {
        Ok(__s) => {
            ((__tmp_0).clone()).with_mut(|__st| *__st = Stat::from_libc(&__s));
            0
        }
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    }
};
```

Each argument is evaluated once and in the order of the C++ call, however the
body uses its parameters. An argument that has side effects or is computed from
other values, and that the body would evaluate more than once, out of order, or
only on some paths, is bound to a variable before the body, as `__tmp_0` above:
`a1` is used in an arm of the `match`.

Produce the result as a tail expression. The body is not emitted as a function
of its own, so a `return` would not end the rule, it would return from whatever
generated function the rule happens to be expanded in.

A rule is an `unsafe fn` exactly when its body does an unsafe operation: `f1`
of `tgt_unsafe.rs` calls `libc::stat`, and `f1` of `tgt_refcount.rs` does
nothing unsafe. The rule-preprocessor checks both directions, and rejects
`unsafe` blocks inside a body ("rules must not have unsafe blocks; mark the rule
unsafe instead"). A rule of `tgt_unsafe.rs` that the refcount model uses, for
lack of one in `tgt_refcount.rs`, must not be unsafe.

When the pattern's type cannot be named, the rule uses a trailing return type:
`rules/iomanip` writes
`auto f1(int n) -> decltype(std::setw(n)) { return std::setw(n); }` because
`std::setw` returns an unspecified type.

## Methods

There is no special syntax for member functions: write a free function that
takes the receiver as its first parameter and calls the method on it. On the
Rust side the receiver is `a0`.

```cpp
// rules/vector/src.cpp
template <typename T1, typename T2 = std::allocator<T1>>
std::size_t f61(const std::vector<T1, T2> &o) {
  return o.size();
}
```

```rust
// rules/vector/tgt_refcount.rs
fn f61<T1: ByteRepr, T2: ByteRepr>(a0: LvalueRef<Const<CxxVector<T1, T2>>>) -> usize {
    CxxVector::size(a0)
}

// rules/vector/tgt_unsafe.rs
unsafe fn f61<T1, T2>(a0: LvalueRef<Const<CxxVector<T1, T2>>>) -> usize {
    CxxVector::size(a0)
}
```

`std::size_t n = v.size();` becomes

```rust
let mut n: usize = CxxVector::size((v.as_pointer()).bind_lvalue_const());  // refcount
let mut n: usize = CxxVector::size((&mut v).bind_lvalue_const());          // unsafe
```

The receiver is declared `const std::vector<T1, T2> &`, so the converter passes
a reference to const, see [Reference parameters](#reference-parameters).

Template rules use generic parameters named `T1`, `T2`, ... on both sides. The
rule is written against the open template `std::vector<T1, T2>`, so a single
rule covers every instantiation: when the input program calls `size()` on a
`std::vector<int>`, clang deduces `T1 = int`, `T2 = std::allocator<int>`, and
the target is emitted with the Rust types of those. See
[Template parameters](#template-parameters).

## Static member functions

Call the static member on the class, with no receiver parameter:

```cpp
// rules/limits/src.cpp
template <typename T1> T1 f1() { return std::numeric_limits<T1>::max(); }
```

```rust
// rules/limits/tgt_unsafe.rs
unsafe fn f1<T1: NumericLimits>(ret: *mut T1) {
    ret.write(NumericLimits::max())
}
```

`int mx = std::numeric_limits<int>::max();` becomes, in the unsafe model,

```rust
object!(mx, (i32), |mx| (mx).write(NumericLimits::max()));
```

The C++ side returns the dependent type `T1` by value, so the rule builds its
result in storage, see [Results built in storage](#results-built-in-storage).
`NumericLimits` is a trait of `rules/limits/shim_refcount.rs`: only the bodies
of the rules are emitted, so anything the emitted code must name is defined in a
shim (see [Shims](#shims)), not in the target file. Every function of a target
file whose name starts with `f` or `t` is taken as a rule.

## Constructors

A constructor rule returns the type by value, one rule per overload:

```cpp
// rules/string/src.cpp
std::string f7(const char *s, std::size_t n) { return std::string(s, n); }
std::string f23() { return std::string(); }

// rules/vector/src.cpp
template <typename T1, typename T2 = std::allocator<T1>>
std::vector<T1, T2> f63() {
  return std::vector<T1, T2>();
}
```

On the Rust side the rule constructs the object in the storage that the
converter gives it, through a first parameter named `ret`, and returns nothing:

```rust
// rules/string/tgt_refcount.rs
fn f23(ret: Ptr<Vec<i8>>) {
    ret.write(vec![0])
}

// rules/vector/tgt_refcount.rs
fn f63<T1: ByteRepr, T2: DefaultConstructible + ByteRepr>(ret: Ptr<CxxVector<T1, T2>>) {
    Constructor::construct(ret, ())
}

// rules/vector/tgt_unsafe.rs
unsafe fn f63<T1, T2: DefaultConstructible>(ret: *mut CxxVector<T1, T2>) {
    Constructor::construct(ret, ())
}
```

`std::string t;` and `std::vector<int> v;` are emitted as

```rust
// refcount
object!(t, (Vec<i8>), |t| (t.clone()).write(vec![0]));
object!(v, (CxxVector<i32>), |v| Constructor::construct((v.clone()), ()));
// unsafe
object!(t, (Vec<libc::c_char>), |t| (t).write(vec![0]));
object!(v, (CxxVector<i32>), |v| Constructor::construct((v), ()));
```

Overloads that differ in value category are distinct rules: `rules/vector` has
`f80` for `push_back(const T1 &)` and `f73` for `push_back(T1 &&)`, the latter
written `return o.push_back(std::move(value));`.

A destructor is a rule too, written as an explicit destructor call. It is needed
for a type whose Rust `Drop` does not do the work, such as a container that
destroys its elements through the allocator:

```cpp
// rules/vector/src.cpp
template <typename T1, typename T2 = std::allocator<T1>>
void f154(std::vector<T1, T2> &a0) {
  return a0.~vector();
}
```

```rust
// rules/vector/tgt_refcount.rs
fn f154<
    T1: Cpp17Erasable<T2> + ByteRepr,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize> + Destructible,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
) {
    Destructible::destroy(a0)
}
```

## Results built in storage

An object of class type is not returned by the Rust body. The converter
allocates the storage of the result (the variable being initialized, a
temporary, the element of a container, ...) and the rule initializes it through
`ret`, a pointer to that storage: a `Ptr<T>` in the refcount model and a
`*mut T` in the unsafe model. This is what C++ does, and it is what lets a
constructor run user code, or store the address of the object, before the
object is used.

A rule has `ret` when its C++ side is one of:

- the construction of a library class that is a template specialization
  (`std::string`, `std::vector<T1, T2>`, `std::pair<T1, T2>`, ...), or of one
  that C++ does not pass in registers;
- a call that returns such a class by value, e.g., `std::vector::begin`:

  ```cpp
  // rules/vector/src.cpp
  template <typename T1, typename T2 = std::allocator<T1>>
  typename std::vector<T1, T2>::iterator f72(std::vector<T1, T2> &o) {
    return o.begin();
  }
  ```

  ```rust
  // rules/vector/tgt_refcount.rs
  fn f72<T1: ByteRepr, T2: ByteRepr>(
      ret: Ptr<RandomAccessIterator<T1>>,
      a0: LvalueRef<CxxVector<T1, T2>>,
  ) {
      ret.write(CxxVector::begin(a0))
  }
  ```

- a call whose rule declares a dependent type as the result, by value: `T1` of
  `std::numeric_limits<T1>::max()` above, or `T1` of
  `template <typename T1> T1 f8(T1 first, T1 last)` for `std::max_element`.

`auto it = v.begin();` is, in the refcount model,

```rust
object!(it, (RandomAccessIterator<i32>), |it| (it.clone())
    .write(CxxVector::begin((v.as_pointer()).bind_lvalue())));
```

and a result that is not the initializer of a variable is built in a temporary.
`return std::numeric_limits<int>::max() - 1;` is:

```rust
{
    temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    return ((temporary!(__tmp_0, (__tmp_0.as_pointer()).write(NumericLimits::max())).read())
        - 1);
};
```

The rules of `ret`:

- `ret` is the first parameter ("`ret` must be the first parameter"), and `a0`
  is still the first C++ parameter.
- A rule with `ret` has no return type ("a rule with `ret` returns ()").
- The body writes the object with `ret.write(value)`, or passes `ret` on to a
  function that constructs it, e.g., `Constructor::construct(ret, (a0, a1))` or
  `T1::construct_from(field_ptr!(ret, first), a0)` for a field of it.
- Every use of `ret` is a fresh copy of the pointer, so the body may use it
  several times. `ret.clone()` is the same as `ret`.

Every other rule returns its result: scalars, pointers, references (see
[Returning references](#returning-references)), and classes that are none of
the above, e.g., a `std::weak_ordering`
(`fn f30(a0: LvalueRef<Const<StrongOrdering>>) -> WeakOrdering` in
`rules/compare/tgt_refcount.rs`).

## Reference parameters

A parameter that the C++ side declares as a reference, the receiver included,
is passed as a reference marker that says which reference it is:

| C++          | marker                | the converter passes                |
| ------------ | --------------------- | ----------------------------------- |
| `T &`        | `LvalueRef<T>`        | `(pointer).bind_lvalue()`           |
| `const T &`  | `LvalueRef<Const<T>>` | `(pointer).bind_lvalue_const()`     |
| `T &&`       | `RvalueRef<T>`        | `(pointer).bind_rvalue()`           |
| `const T &&` | `RvalueRef<Const<T>>` | `(pointer).bind_rvalue_const()`     |

where the pointer is to the object that the C++ reference binds to. If the
argument is a prvalue, it is a pointer to the temporary that C++ materializes.

```cpp
// rules/vector/src.cpp
template <typename T1, typename T2 = std::allocator<T1>>
void f73(std::vector<T1, T2> &o, T1 &&value) {
  return o.push_back(std::move(value));
}

template <typename T1, typename T2 = std::allocator<T1>>
void f80(std::vector<T1, T2> &o, const T1 &value) {
  return o.push_back(value);
}
```

```rust
// rules/vector/tgt_refcount.rs
fn f73<
    T1: Cpp17Erasable<T2> + Cpp17MoveInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: RvalueRef<T1>,
) {
    CxxVector::push_back_rvalue(a0, a1)
}

fn f80<
    T1: Cpp17Erasable<T2> + Cpp17CopyInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: LvalueRef<Const<T1>>,
) {
    CxxVector::push_back(a0, a1)
}
```

`v.push_back(3);` and, for an `int k`, `v.push_back(k);` are emitted as

```rust
// refcount
CxxVector::push_back_rvalue(
    (v.as_pointer()).bind_lvalue(),
    ((Rc::new(RefCell::new(3))).as_pointer()).bind_rvalue(),
);
CxxVector::push_back(
    (v.as_pointer()).bind_lvalue(),
    (k.as_pointer()).bind_lvalue_const(),
);
// unsafe
CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (3)).bind_rvalue());
CxxVector::push_back((&mut v).bind_lvalue(), (&mut k).bind_lvalue_const());
```

The unsafe targets of `f73` and `f80` have the same parameter types and bodies;
`LvalueRef`, `RvalueRef` and `Const` are the names of both models.

A reference to an array is a marker of the array type:
`template <class T1, std::size_t T2> const T1 *f40(T1 const (&a0)[T2])` has
`a0: LvalueRef<Const<Box<[T1]>>>` in the refcount model.

A forwarding reference (`T3 &&a0` for a template parameter `T3` of the rule) is
the reference that its argument deduces: an lvalue argument is passed with
`bind_lvalue()` or `bind_lvalue_const()`, and an rvalue with `bind_rvalue()`.
One that the rule forwards to a constructor is passed differently, see
[Constructing from forwarded arguments](#constructing-from-forwarded-arguments).

What a body does with a marker:

| operation                        | refcount                         | unsafe                              |
| -------------------------------- | -------------------------------- | ----------------------------------- |
| pass it on to a shim function    | `CxxVector::size(a0)`            | the same                            |
| pointer to the object            | `a0.as_pointer()`, a `Ptr<T>`    | `a0.as_ptr()`, a `*mut T`           |
| pointer to a const object        | `a0.as_pointer()`                | `a0.as_const_ptr()`, a `*const T`   |
| read a trivially copyable object | `a0.read()`                      | `a0.read()`                         |
| access the object                | `a0.as_pointer().with(\|v\| ..)` | `(*a0.as_ptr()).field`, `&*a0.as_const_ptr()` |
| make a marker from a pointer     | `p.bind_lvalue()`, `LvalueRef::bind(p)` | the same                     |

In the refcount model a marker holds a `Ptr` to the object and dereferences to
it, so the methods of `Ptr` (`with`, `with_mut`, `read`, `write`, ...) can be
called on the marker. In the unsafe model it holds a raw pointer, is `Copy`, and
dereferences to the object. A marker of a less qualified type converts to one of
a more qualified type with `into()`, e.g., an `LvalueRef<T>` or an
`RvalueRef<T>` to an `LvalueRef<Const<T>>`.

A marker is the address of the object, not a borrow of it: a body that runs user
code, such as the copy constructor of the element that `push_back` copies, does
so without holding a borrow of the container. In the refcount model the object
is borrowed only inside `with` and `with_mut`.

### Parameters passed by value

A scalar or a pointer that C++ passes by value is taken by value: `a1: usize`
for a `std::size_t`, `a1: Ptr<i8>` for a `const char *`. So is a class that C++
passes in registers and that is not a template specialization, e.g.,
`a0: libcc2rs::StrongOrdering` for a `std::strong_ordering`.

Any other parameter that is passed by value is a _parameter object_: the object
that C++ initializes from the argument before the call and that the callee owns.
The rule takes a `ParameterObject<T>`, and the converter passes a pointer to the
initialized object with `.bind_parameter_object()`. This is the case when the
C++ side declares the parameter as:

- a dependent type by value: `T1`, or
  `typename std::vector<T1, T2>::const_iterator`;
- a library class that is a template specialization
  (`std::istreambuf_iterator<char>`), or a class that C++ does not pass in
  registers.

```cpp
// rules/algorithm/src.cpp
template <typename T1> T1 f8(T1 first, T1 last) {
  return std::max_element(first, last);
}
```

```rust
// rules/algorithm/tgt_refcount.rs (body shortened)
fn f8<
    T1: CppForwardIterator<T2> + ZeroInitialization,
    T2: LessThanComparable<
            T2,
            <T1 as Indirection>::IndirectionResult,
            <T1 as Indirection>::IndirectionResult,
        >,
>(
    ret: Ptr<T1>,
    a0: ParameterObject<T1>,
    a1: ParameterObject<T1>,
) {
    let __it = a0;
    let __last = a1;
    ...
        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
    ...
}
```

The parameter object is the rule's own: the body above increments `__it`, which
does not change the iterator of the caller. For
`auto best = std::max_element(first, last);`, with iterators `first` and `last`
of a `std::vector<int>`, the refcount model copy constructs each argument into a
temporary and binds it:

```rust
let __it = (temporary!(
    __tmp_0,
    Constructor::construct(
        (__tmp_0.as_pointer()),
        ((first.as_pointer()).bind_lvalue_const(),)
    )
))
.bind_parameter_object();
```

A prvalue argument, such as `v.begin()`, is built directly in the temporary:

```rust
(temporary!(
    __tmp_3,
    (__tmp_3.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
))
.bind_parameter_object()
```

A refcount `ParameterObject<T>` holds a `Ptr<T>` and dereferences to it;
`as_pointer()` gives the pointer. An unsafe `ParameterObject<T>` holds a
`*mut T`, is `Copy`, and dereferences to the object; `as_ptr()` gives the
pointer, and `bind_lvalue()` and the other binding methods make a reference to
the object.

## Returning references

A rule whose C++ side returns a reference returns the marker of that reference:
an `LvalueRef<T>` for `T &`, an `LvalueRef<Const<T>>` for `const T &`, an
`RvalueRef<T>` for `T &&`. The marker is bound to the object that the C++
reference refers to: a reference parameter itself, an element of it, or any
other object that outlives the call. Statements may come first.

```cpp
// rules/string/src.cpp
std::string &f4(std::string &s, const char *p, std::size_t n) {
  return s.append(p, n);
}

char &f26(std::string &o, std::size_t idx) { return o.at(idx); }
```

```rust
// rules/string/tgt_refcount.rs
fn f4(a0: LvalueRef<Vec<i8>>, a1: Ptr<i8>, a2: usize) -> LvalueRef<Vec<i8>> {
    let __bytes = a1.with_slice(a2, |__s| __s.to_vec());
    let __this = a0.as_pointer();
    __this.with_mut(|__v| {
        __v.pop();
        __v.extend_from_slice(&__bytes);
        __v.push(0);
    });
    __this.bind_lvalue()
}

fn f26(a0: LvalueRef<Vec<i8>>, a1: usize) -> LvalueRef<i8> {
    let __n: usize = a1;
    let __this = a0.as_pointer();
    if __n >= __this.with(|__v| __v.len()) - 1 {
        panic!("out of bounds access")
    }
    __this.decay().offset(__n).bind_lvalue()
}

// rules/string/tgt_unsafe.rs
unsafe fn f26(a0: LvalueRef<Vec<libc::c_char>>, a1: usize) -> LvalueRef<libc::c_char> {
    let __s = &mut *a0.as_ptr();
    if a1 >= __s.len() - 1 {
        panic!("out of bounds access")
    }
    (&mut __s[a1]).bind_lvalue()
}
```

The converter takes the object from the marker. `s.at(1) = 'x';` is, in the
refcount model:

```rust
({
    let __n: usize = (1_usize);
    let __this = (s.as_pointer()).bind_lvalue().as_pointer();
    if __n >= __this.with(|__v| __v.len()) - 1 {
        panic!("out of bounds access")
    }
    __this.decay().offset(__n).bind_lvalue()
})
.as_pointer()
.write(('x' as i8));
```

and in the unsafe model:

```rust
(*(({
    let __s = &mut *(&mut s).bind_lvalue().as_ptr();
    if (1_usize) >= __s.len() - 1 {
        panic!("out of bounds access")
    }
    (&mut __s[(1_usize)]).bind_lvalue()
})
.as_ptr() as *mut libc::c_char)) = ('x' as libc::c_char);
```

A result that is the argument of another rule is bound again. In
`s.append("cd", 2).append("ef", 2)` the marker that the inner `f4` returns is
the `a0` of the outer one:

```rust
{
    let __bytes =
        (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"ef").bind_lvalue_const()))
            .with_slice((2_usize), |__s| __s.to_vec());
    let __this = (({
        let __bytes =
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"cd").bind_lvalue_const()))
                .with_slice((2_usize), |__s| __s.to_vec());
        let __this = (s.as_pointer()).bind_lvalue().as_pointer();
        __this.with_mut(|__v| {
            __v.pop();
            __v.extend_from_slice(&__bytes);
            __v.push(0);
        });
        __this.bind_lvalue()
    })
    .as_pointer())
    .bind_lvalue()
    .as_pointer();
    __this.with_mut(|__v| {
        __v.pop();
        __v.extend_from_slice(&__bytes);
        __v.push(0);
    });
    __this.bind_lvalue()
};
```

The body of `f4` copies the bytes that `a1` points to before it borrows the
string with `with_mut`: `a1` may point into the same string, as in
`s.append(s.c_str(), 1)`.

A reference that initializes a C++ reference variable stays a marker:
`int &r = v[0];` is

```rust
// refcount
let r: LvalueRef<i32> =
    ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize))).clone()).bind_lvalue();
// unsafe
let mut r: LvalueRef<i32> = <LvalueRef<i32>>::bind(
    &mut (*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr() as *mut i32)),
);
```

with `rules/vector` `f123`:

```rust
// rules/vector/tgt_refcount.rs
fn f123<T1: ByteRepr, T2: ByteRepr>(a0: LvalueRef<CxxVector<T1, T2>>, a1: usize) -> LvalueRef<T1> {
    CxxVector::element(a0, a1)
}
```

## Operators

Write the operator in its natural syntax, or with an explicit `operator` call:

```cpp
// rules/map/src.cpp
template <typename T1, typename T2> T2 &f1(std::map<T1, T2> &o, const T1 &key) {
  return o[key];
}

// rules/vector/src.cpp
template <typename T1, typename T2 = std::allocator<T1>>
bool f126(const std::vector<T1, T2> &a0, const std::vector<T1, T2> &a1) {
  return a0 == a1;
}

template <typename T1, typename T2 = std::allocator<T1>>
T1 &f123(std::vector<T1, T2> &o, std::size_t idx) {
  return o.operator[](idx);
}

// rules/string/src.cpp
std::string &f29(std::string &dst, const std::string &src) { return dst = src; }
```

The rule matches the uses that resolve to the same operator function as the
rule's expression does. `bool eq = v == v;` becomes, in the refcount model,

```rust
let mut eq: bool = Cpp17EqualityComparable::is_equal(
    (v.as_pointer()).bind_lvalue_const(),
    (v.as_pointer()).bind_lvalue_const(),
);
```

The other spellings in use:

- Pre and post increment are `++a0` and `a0++` (`rules/iterator_category`).
- A conversion operator is called explicitly: `a0.operator T1 &()` in
  `rules/functional` matches the conversion of a `std::reference_wrapper<T1>`
  back to a reference.
- A dependent member template needs `template`:
  `return a0.template emplace<T5...>(std::forward<T5>(a1)...);` (`rules/map`).
- The allocation functions are called by their names:
  `void *f1(std::size_t a0) { return ::operator new(a0); }` (`rules/new`).

A public field of a library class needs no rule: the class is mapped to a shim
struct with fields of the same names. `std::pair<T1, T2>` is
`CxxPair<T1, T2>` (`rules/pair/shim_refcount.rs`), and `int sec = pr.second;`
becomes `let mut sec: i32 = pr.second;` in the unsafe model and
`let mut sec: i32 = { (*pr.borrow()).second };` in the refcount model.

## Callable arguments

A callable parameter is a template parameter of the rule, taken by value as in
the library, so it is a parameter object:

```cpp
// rules/algorithm/src.cpp
template <typename T1, typename T2> void f6(T1 first, T1 last, T2 comp) {
  return std::stable_sort(first, last, comp);
}
```

```rust
// rules/algorithm/tgt_refcount.rs
fn f6<T1: CppRandomAccessIterator<T3>, T2, T3: ByteRepr>(
    a0: ParameterObject<T1>,
    a1: ParameterObject<T1>,
    a2: ParameterObject<T2>,
) where
    T2: BinaryPredicate<LvalueRef<T3>, LvalueRef<T3>>,
{
    stable_sort(a0, a1, a2)
}
```

The target states what the callable must accept with a requirement bound,
`T2: BinaryPredicate<LvalueRef<T3>, LvalueRef<T3>>`, and the shim calls it
through the trait that the bound is made of:

```rust
// rules/algorithm/shim_refcount.rs
C::invoke(
    comp.as_pointer().bind_lvalue(),
    (a.bind_lvalue(), b.bind_lvalue()),
)
```

The converter passes a lambda or a function as an `FnPtr` in the refcount model:

```rust
// std::stable_sort(v.begin(), v.end(), [](const int &a, const int &b) { return a > b; });
{
    temporary!(__tmp_3: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    temporary!(__tmp_4: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    stable_sort(
        (temporary!(
            __tmp_3,
            (__tmp_3.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
        ))
        .bind_parameter_object(),
        (temporary!(
            __tmp_4,
            (__tmp_4.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()))
        ))
        .bind_parameter_object(),
        ((Rc::new(RefCell::new(FnPtr::<
            fn(LvalueRef<Const<i32>>, LvalueRef<Const<i32>>) -> bool,
        >::new(
            |a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>| -> bool {
                {
                    return ({ (a.read()) } > { (b.read()) });
                }
            },
        ))))
        .as_pointer())
        .bind_parameter_object(),
    )
};
```

With a function `bool greater(const int &, const int &)` as the comparator, the
last argument is `FnPtr::<...>::new(greater_0)` in the refcount model and, in
the unsafe model,

```rust
(&mut (Some(
    greater_0 as unsafe fn(LvalueRef<Const<i32>>, LvalueRef<Const<i32>>) -> bool,
)))
    .bind_parameter_object(),
```

`T3` is the element type of the iterator `T1`: a generic that the C++ side does
not declare and that is an argument of a bound whose trait name ends with
`Iterator` (here `T1: CppRandomAccessIterator<T3>`) is bound to the
`value_type` of that iterator.

## Iterators

Iterator types are not mapped per container. `rules/iterator_category` has one
type rule for each category, constrained with `std::enable_if` on
`std::iterator_traits`, that maps every iterator of the category to a shim type:

```cpp
// rules/iterator_category/src.cpp (constraint shortened)
template <
    typename It, typename T1 = typename std::iterator_traits<It>::value_type,
    typename = typename std::enable_if<
        (std::is_base_of<
             std::random_access_iterator_tag,
             typename std::iterator_traits<It>::iterator_category>::value && ...) &&
        !std::is_pointer<It>::value>::type>
using t5 = It;
```

```rust
// rules/iterator_category/tgt_refcount.rs
fn t5<T1: ByteRepr>() -> RandomAccessIterator<T1> {
    RandomAccessIterator::default()
}
```

`std::vector<int>::iterator` is a `RandomAccessIterator<i32>`. Only the template
parameters named `T<n>` have a Rust generic: `It` is the type being matched, and
`T1`, which has a default argument, computes the element type from it.

The operations are written once for every iterator too:

```cpp
// rules/iterator_category/src.cpp (constraint shortened)
template <
    typename T1, typename T2 = typename std::iterator_traits<T1>::value_type,
    typename = typename std::enable_if<...>::type>
T1 &f3(T1 &a0, const T1 &a1) {
  return a0 = a1;
}
```

```rust
// rules/iterator_category/tgt_refcount.rs
fn f3<T1: CppIterator<T2>, T2: ByteRepr>(
    a0: LvalueRef<T1>,
    a1: LvalueRef<Const<T1>>,
) -> LvalueRef<T1> {
    CopyAssignable::copy_assign(a0, a1)
}
```

`++it;` on a vector iterator becomes
`PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue());` and
`PrefixIncrement::prefix_increment((&mut it).bind_lvalue());`. A template rule
like these, whose pattern names no class, is keyed on "any class". It is loaded
when the program uses a class that has `std::iterator_traits`, it is a candidate
for every such operation on a class, and the constraint decides whether it
applies.

Dependent member types are named with `typename`:

```cpp
// rules/vector/src.cpp
template <typename T1, typename T2 = std::allocator<T1>>
using t9 = typename std::vector<T1, T2>::size_type;
```

## Types

A type rule has two halves. On the C++ side, declare a type alias named `tN` for
the C++ type being mapped (`typedef`, `using`, or an alias template). On the
Rust side, write a function with the same name that takes no arguments: its
_return type_ is the Rust type that the C++ type maps to, and its _body_ is the
default value the generated code uses when it needs to construct one (e.g. for
an uninitialized variable). The body is a single expression, with no statements
("Type rules mustn't contain anything in the body besides the tail expression").

```c
// rules/stat/src.c
typedef struct stat t1;
```

```rust
// rules/stat/tgt_unsafe.rs
unsafe fn t1() -> ::libc::stat {
    std::mem::zeroed()
}

// rules/stat/tgt_refcount.rs
fn t1() -> libcc2rs::Stat {
    Default::default()
}
```

`struct stat st;` becomes `let mut st: ::libc::stat = std::mem::zeroed();` and
`let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));`.

A template type is an alias template, and the bounds of the Rust function are
the requirements of the type (see [Requirements](#requirements)):

```cpp
// rules/vector/src.cpp
template <typename T1, typename T2 = std::allocator<T1>>
using t5 = std::vector<T1, T2>;
```

```rust
// rules/vector/tgt_refcount.rs
fn t5<
    T1: Cpp17Erasable<T2> + ByteRepr,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize> + ZeroInitialization,
>() -> CxxVector<T1, T2> {
    CxxVector::zero_init()
}
```

When the program leaves trailing template arguments at their defaults, the
converter leaves the corresponding trailing generics out of the Rust type, so
`std::vector<int>` is spelled `CxxVector<i32>` and the Rust type supplies its
own default (`pub struct CxxVector<T: ByteRepr, A = CxxAllocator<T>>`).

A type rule whose return type is one of its generics maps the C++ type to
whatever that template argument maps to:

```cpp
// rules/vector/src.cpp
template <typename T1, typename T2 = std::allocator<T1>>
using t10 = typename std::vector<T1, T2>::value_type;
```

```rust
// rules/vector/tgt_refcount.rs
fn t10<T1: ZeroInitialization>() -> T1 {
    ZeroInitialization::zero_init()
}
```

A member type that is a reference maps to the marker:
`using t14 = typename std::vector<T1, T2>::const_reference;` has the target
`fn t14<T1: ByteRepr>() -> LvalueRef<Const<T1>>`. A pointer to a mapped type may
be a rule of its own: `rules/iostream` has `using t1 = std::ostream;` and
`using t3 = std::ostream *;`.

A type rule may map to the sentinel type `libcc2rs::IgnoreRule`, meaning "this
model has no special mapping for the type"; the converter then falls back to its
normal type conversion. No rule uses it at the moment.

## Enum values, constants, and macros

Constants are `fN` functions that take no arguments and return the constant, one
rule per value:

```c
// rules/fcntl/src.c
int f3(void) { return O_CREAT; }
```

```rust
// rules/fcntl/tgt_unsafe.rs
fn f3() -> i32 {
    ::libc::O_CREAT
}
```

`int flags = O_CREAT | O_TRUNC;` becomes
`let mut flags: i32 = ((::libc::O_CREAT) | (::libc::O_TRUNC));`.

A macro that expands to a literal is keyed on the _macro name_ rather than the
value, so `O_CREAT` in the input matches this rule by name. A macro without a
rule is translated as its expansion (`F_GETFL`, which has no rule, becomes `3`).
Enum constants and global variables are keyed on the declaration.

A variable of class type, such as `std::cout` or `std::strong_ordering::less`,
must be returned _by reference_. Returned by value, the pattern is a copy
construction, so the rule would be keyed on the copy constructor instead of the
variable:

```cpp
// rules/compare/src_cxx20.cpp
const std::strong_ordering &f1() { return std::strong_ordering::less; }
```

```rust
// rules/compare/tgt_unsafe.rs
fn f1() -> LvalueRef<Const<libcc2rs::StrongOrdering>> {
    (&raw const libcc2rs::STRONG_ORDERING_LESS).bind_lvalue_const()
}

// rules/compare/tgt_refcount.rs
fn f1() -> LvalueRef<Const<StrongOrdering>> {
    libcc2rs::strong_ordering_less()
}
```

`std::strong_ordering l = std::strong_ordering::less;` becomes, in the refcount
model,

```rust
let l: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
    (*(libcc2rs::strong_ordering_less())
        .as_pointer()
        .upgrade()
        .deref()),
));
```

Literal macros are the only macros matched directly. Macros whose expansions are
platform internals with no stable callee, such as `errno` or `FD_SET`, are first
rewritten into calls to `cpp2rust_*` functions by the
[compat headers](./compat.md); rules then match that call.

## Variadic functions

A function that takes `...` cannot forward its variadic arguments, so the rule
is not a function. It is a variable named `fN`, of the function pointer type,
initialized with the function:

```c
// rules/fcntl/src.c
int (*f1)(int, int, ...) = fcntl;
int (*f2)(const char *, int, ...) = open;
```

The rule matches calls to that function. The Rust side takes the fixed
parameters as `a0`, `a1`, ..., and then a trailing parameter that must be typed
`Box<[VaArg]>` and named `va` ("variadic argument parameter must be named
`va`"):

```rust
// rules/fcntl/tgt_refcount.rs
fn f1(a0: i32, a1: i32, va: Box<[VaArg]>) -> i32 { ... i32::get(&va[0]) ... }
```

At a call, `va` is `Box::<[VaArg]>::from([(420).into()])` for one variadic
argument and `Box::<[VaArg]>::from([])` for none. A body reads an argument with
the `get` function of its type, as above.

## Passthrough rules

When a call should be forwarded verbatim to the same-named function in Rust's
`libc` crate, the Rust target can be a declaration in an `extern` block instead
of a function with a body:

```rust
// rules/fcntl/tgt_unsafe.rs
unsafe extern "C" {
    fn f1(a0: i32, a1: i32, ...) -> i32;
    fn f2(a0: *const i8, a1: i32, ...) -> i32;
}
```

The converter then emits a direct call, with each fixed argument cast to the
declared parameter type: `fcntl(fd, F_GETFL)` becomes
`libc::fcntl(fd as i32, 3 as i32)`, and `fcntl(fd, F_SETFL, fl)` becomes
`libc::fcntl(fd as i32, 4 as i32, (fl))`. This works only for a function
declared in a system header.

## Constructing from forwarded arguments

Functions like `emplace_back` forward their arguments to a constructor. The C++
side forwards a pack, which must be the last parameter, and the Rust side takes
it as a single value of a generic type, which a trait constructs the object
from:

```cpp
// rules/unique_ptr/src_cxx14.cpp
template <typename T1, typename... T2> std::unique_ptr<T1> f8(T2 &&...a0) {
  return std::make_unique<T1>(std::forward<T2>(a0)...);
}
```

```rust
// rules/unique_ptr/tgt_unsafe.rs
unsafe fn f8<T1: ConstructibleFrom<T2, OrphanRuleMarker> + ZeroInitialization, T2>(
    ret: *mut Option<Box<T1>>,
    a0: T2,
) {
    ret.write(Some(new_object::<T1, _, _>(a0)))
}
```

A target file that names the marker has `use crate::OrphanRuleMarker;`.

The pack is a tuple of references to the arguments, and the converter implements
the trait for their types, with the constructor that clang selects. For
`struct W { int a; W(int a, int b) : a(a + b) {} };` and
`std::unique_ptr<W> w = std::make_unique<W>(1, 2);`, the unsafe model emits:

```rust
object!(w, (Option<Box<W>>), |w| (w).write(Some(new_object::<
    W,
    _,
    _,
>((
    <RvalueRef<i32>>::bind(&mut (1)),
    <RvalueRef<i32>>::bind(&mut (2)),
)))));
// ...
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(RvalueRef<i32>, RvalueRef<i32>), OrphanRuleMarker> for W {
    unsafe fn construct_from(mut p: *mut Self, __args: (RvalueRef<i32>, RvalueRef<i32>)) {
        let (mut args_1, mut args_2) = __args;
        &({
            let __p: *mut Self = ((p as *const ::libc::c_void).cast_mut()).cast();
            W::constructor_1(__p, (*args_1), (*args_2));
            __p
        });
    }
}
```

If C++ code can't tell the difference, the pack is the constructed object
instead, which needs no implementation: the traits are implemented for `T` from
`T`, with `()` where the emitted implementations have `OrphanRuleMarker`
(`impl<T: Destructible + ByteRepr> ConstructibleFrom<T, ()> for T` in
`rules/requirements/concepts.rs`). For example, `std::make_unique<int>(8)` is
`Some(new_object::<i32, _, _>(8))`. With
`struct Pt { int x, y; Pt(int x, int y) : x(x), y(y) {} };`,
`ps.emplace_back(1, 2)` on a `std::vector<Pt>` is, in the unsafe model,

```rust
CxxVector::emplace_back((&mut ps).bind_lvalue(), {
    let mut __v: Pt = ZeroInitialization::zero_init();
    Pt::constructor_1(&raw mut __v, 1, 2);
    __v
});
```

That is the case when:

- the trait's requirement does nothing but construct the object in the given
  storage with a `new` expression;
- the constructor is trivial, or has an empty body and only sets fields to its
  parameters and constants;
- C++ passes the class in registers;
- the arguments have no side effects, if there is more than one.

If C++ arguments of different types select different constructors but have the
same Rust types, like `char *` and `const char *` in the refcount model, the
tuple of the second one ends with an `OverloadMarker<1>`, and so on.

A single parameter that is a forwarding reference is forwarded in the same way,
when its generic is an argument of a bound:

```cpp
// rules/pair/src.cpp
template <typename T1, typename T2, typename T3, typename T4>
std::pair<T1, T2> f7(T3 &&a0, T4 &&a1) {
  return std::pair<T1, T2>(std::forward<T3>(a0), std::forward<T4>(a1));
}
```

```rust
// rules/pair/tgt_refcount.rs
fn f7<
    T1: ConstructibleFrom<T3, OrphanRuleMarker> + ZeroInitialization + ByteRepr,
    T2: ConstructibleFrom<T4, OrphanRuleMarker> + ZeroInitialization + ByteRepr,
    T3,
    T4,
>(
    ret: Ptr<CxxPair<T1, T2>>,
    a0: T3,
    a1: T4,
) {
    T1::construct_from(field_ptr!(ret, first), a0);
    T2::construct_from(field_ptr!(ret, second), a1)
}
```

`std::pair<int, int> pr(1, 2);` becomes, in the refcount model,

```rust
object!(pr, (CxxPair<i32, i32>), |pr| {
    <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((pr.clone()), first), 1);
    <i32 as ConstructibleFrom<_, _>>::construct_from(field_ptr!((pr.clone()), second), 2)
});
```

A call `T1::method(...)` on a generic of the rule, as `T1::construct_from`
above, is emitted as a qualified call on the translated type, through the trait
of the rule's bounds that has the method.

Rules don't need to do anything for either form of the forwarded arguments, but
should pass them on as they are.

## Rules that differ by C++ standard

A rule in `src.cpp` is used for every standard. A rule that exists, or has a
different signature or meaning, only from or until some standard goes into a
file whose name states the range: `src_cxx<N>.cpp` is parsed as C++N and used
for C++N and later, `src_until_cxx<M>.cpp` is used for standards before C++M,
and `src_cxx<N>_until_cxx<M>.cpp` combines both. Rule names stay unique across
all the files of the directory, and the target files are not split.

`operator<` of `std::vector` is a function of its own until C++20, and is
synthesized from `operator<=>` from C++20:

```cpp
// rules/vector/src_until_cxx20.cpp
template <typename T1, typename T2 = std::allocator<T1>>
bool f128(const std::vector<T1, T2> &a0, const std::vector<T1, T2> &a1) {
  return a0 < a1;
}

// rules/vector/src_cxx20.cpp
template <typename T1, typename T2 = std::allocator<T1>>
bool f133(const std::vector<T1, T2> &a0, const std::vector<T1, T2> &a1) {
  return a0 < a1;
}
```

```rust
// rules/vector/tgt_refcount.rs
fn f128<T1: LessThanComparable + ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> bool {
    LessThanComparable::is_less(a0, a1)
}

fn f133<T1: IsThreeWayComparable + ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> bool
where
    T1::Type: SynthThreeWay<T1>,
{
    is_lt(CxxVector::compare_three_way(a0, a1))
}
```

`bool lt = v < v;` on a `std::vector<int>` uses `f128` when compiled as C++17
and `f133` when compiled as C++23:

```rust
// -std=c++17
let mut lt: bool = LessThanComparable::is_less(
    (v.as_pointer()).bind_lvalue_const(),
    (v.as_pointer()).bind_lvalue_const(),
);
// -std=c++23
let mut lt: bool = is_lt(CxxVector::compare_three_way(
    (v.as_pointer()).bind_lvalue_const(),
    (v.as_pointer()).bind_lvalue_const(),
));
```

Other examples: `emplace_back` returns `void` until C++17
(`rules/vector/src_until_cxx17.cpp`) and a reference from C++17
(`src_cxx17.cpp`); `std::make_unique` exists from C++14
(`rules/unique_ptr/src_cxx14.cpp`); the comparison categories exist from C++20
(`rules/compare/src_cxx20.cpp`).

## Platform-specific rules

Gate the C++ side with the usual preprocessor conditionals and the Rust side
with `#[cfg(...)]`; the two must agree so that the rule name sets line up:

```c
// rules/socket/src.c
#ifdef __linux__
int f4(void) { return SOCK_CLOEXEC; }
#endif
```

```rust
// rules/socket/tgt_unsafe.rs
#[cfg(target_os = "linux")]
fn f4() -> i32 {
    libc::SOCK_CLOEXEC
}
```

The rule-preprocessor evaluates `#[cfg]` attributes against the host target
(only `target_os = linux|macos` and `target_arch = x86_64|x86` are accepted) and
drops non-matching rules.

Mutually exclusive platform branches use `#elif` with disjoint rule numbers:
`rules/errno` defines `f91` to `f135` under `#if defined(__linux__)` and the
rules from `f136` under `#elif defined(__APPLE__)`. Feature-test macros a
pattern needs must come before the includes, as with `#define _GNU_SOURCE` in
`rules/socket/src.c`.

A directory may have both `src.c` and `src.cpp` (`rules/cstring`). `src.c` is
indexed twice, as C and as C++11, so its rules apply to C++ programs too. A rule
that is only right in C is put under `#ifndef __cplusplus`, and its C++
counterpart gets another name in `src.cpp`:

```c
// rules/cstring/src.c
#ifndef __cplusplus
char *f5(const char *a0, int a1) { return (strchr)(a0, a1); }
#endif

// rules/cstring/src.cpp
const char *f6(const char *a0, int a1) { return strchr(a0, a1); }
```

## Template parameters

- Template parameters are named `T1`, `T2`, ... on the C++ side, and the Rust
  generic of the same name stands for the same parameter. The converter
  substitutes `T<digit>` in the target, so a rule has at most 9. A template
  parameter with another name (`It` in `rules/iterator_category`, or the unnamed
  parameter of an `std::enable_if` constraint) has no Rust generic.
- A non-type template parameter is a `const Tn: usize` generic on the Rust side
  and is used as a value:

  ```cpp
  // rules/array/src.cpp
  template <typename T1, std::size_t T2>
  std::size_t f2(const std::array<T1, T2> &o) {
    return o.size();
  }
  ```

  ```rust
  // rules/array/tgt_refcount.rs
  fn f2<T1: ByteRepr, const T2: usize>(a0: LvalueRef<Const<Box<[T1]>>>) -> usize {
      T2
  }
  ```

  `a.size()` on a `std::array<int, 3>` becomes `3`.

- A template parameter that the program gives explicitly comes first, as in
  `std::get<T1>(a0)` of `rules/array` `f9`:

  ```cpp
  // rules/array/src.cpp
  template <std::size_t T1, typename T2, std::size_t T3>
  T2 &f9(std::array<T2, T3> &a0) {
    return std::get<T1>(a0);
  }
  ```

  ```rust
  // rules/array/tgt_refcount.rs
  fn f9<const T1: usize, T2: ByteRepr>(a0: LvalueRef<Box<[T2]>>) -> LvalueRef<T2> {
      decay_copy(a0).offset(T1).bind_lvalue()
  }
  ```

  `std::get<1>(a) = 5;` becomes

  ```rust
  (decay_copy((a.as_pointer()).bind_lvalue())
      .offset(1)
      .bind_lvalue())
  .as_pointer()
  .write(5);
  ```

- A template parameter with a default argument computes a type for the target:
  `typename T2 = typename std::iterator_traits<T1>::value_type` makes the
  element type of the iterator `T1` available as `T2`.
- Every generic that the body, the parameter types or the return type of the
  target use must be declared by the C++ rule, or be an argument of a bound on
  another generic. Anything else is a fatal error when the rule is used
  ("generic T3 used by the target but missing from src"). A generic that only
  the Rust side declares, and that is an argument of a bound whose trait name
  ends with `Iterator`, is the element type of that iterator, see
  [Callable arguments](#callable-arguments).
- The Rust generics of an expression rule are numbered from `T1` without gaps;
  the rule-preprocessor checks this ("generics: not consecutive"). Trailing
  template parameters that the target does not use are left out (the refcount
  `f9` above has no `T3`). Type rules are not checked:
  `rules/array/tgt_unsafe.rs` has `fn t6<T2>()`.

## Requirements

A C++ template states what it requires of its arguments: `std::max` requires
`T` to be _Cpp17LessThanComparable_, `std::vector<T, A>::push_back` requires `T`
to be _Cpp17CopyInsertable_ into the vector. A rule states the same thing with
the bounds of its target, and three pieces with the same name make it work.

**1. The Rust trait**, in `rules/requirements/<section>.rs`, is what shim code
and rule bodies call:

```rust
// rules/requirements/utility.requirements.rs (refcount model)
pub trait LessThanComparable<
    U: ByteRepr = Self,
    L: RemoveCvref<Type = Self> = LvalueRef<Const<Self>>,
    R: RemoveCvref<Type = U> = LvalueRef<Const<U>>,
>: ByteRepr + Sized
{
    type Result: BooleanTestable + ZeroInitialization;

    fn less(__return: Ptr<Self::Result>, a: L, b: R);

    fn is_less(a: L, b: R) -> bool { ... }
}
```

**2. The C++ requirement**, in `rules/requirements/<section>.cpp`, is a
namespace of the same name inside `namespace cpp2rust_requirements`. It says, in
C++, how a type meets the requirement:

```cpp
// rules/requirements/utility.requirements.cpp
namespace cpp2rust_requirements {
namespace LessThanComparable {
template <class Self, class U = Self, class L = const Self &, class R = const U &>
using Result = decltype(static_cast<L (*)()>(nullptr)() < static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &, class R = const U &>
void less(L a, R b) {
  Result<Self, U, L, R> t = a < b;
}
} // namespace LessThanComparable
} // namespace cpp2rust_requirements
```

**3. The bound** in a rule target names the trait:

```cpp
// rules/algorithm/src.cpp
template <typename T1> const T1 &f17(const T1 &a, const T1 &b) {
  return std::max(a, b);
}
```

```rust
// rules/algorithm/tgt_refcount.rs
fn f17<T1: LessThanComparable>(
    a0: LvalueRef<Const<T1>>,
    a1: LvalueRef<Const<T1>>,
) -> LvalueRef<Const<T1>> {
    let __a = a0.as_pointer();
    let __b = a1.as_pointer();
    if LessThanComparable::is_less(
        __a.clone().bind_lvalue_const(),
        __b.clone().bind_lvalue_const(),
    ) {
        __b.bind_lvalue_const()
    } else {
        __a.bind_lvalue_const()
    }
}
```

When the converter uses a rule, it looks at each bound of the target whose trait
has a C++ requirement of the same name. It instantiates every function template
of that namespace with the bound's types as explicit template arguments: the
type the bound is on first (`Self`), then the arguments of the trait. If an
instantiation fails, the translation stops with "the requirement is not met: "
and the name of the instantiation. If the type is a class of the program, the
converter then emits the `impl` of the trait for it, translating each
instantiated function as one trait method:

```rust
// struct Point { int x; bool operator<(const Point &o) const { return x < o.x; } };
// ... const Point &big = std::max(p, q); ...
let big: LvalueRef<Const<Point>> = (({
    let __a = (p.as_pointer()).bind_lvalue_const().as_pointer();
    let __b = (q.as_pointer()).bind_lvalue_const().as_pointer();
    if LessThanComparable::is_less(
        __a.clone().bind_lvalue_const(),
        __b.clone().bind_lvalue_const(),
    ) {
        __b.bind_lvalue_const()
    } else {
        __a.bind_lvalue_const()
    }
})
.clone())
.bind_lvalue_const();
// ...
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Point {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(
            ({
                Self::operator_lt(
                    LvalueRef::bind((a.as_pointer()).clone()),
                    ((b).clone()).bind_lvalue_const(),
                )
            }),
        );
    }
}
```

In the unsafe model the same `impl` has

```rust
unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
```

How the two sides of a requirement correspond:

| C++ requirement                                    | Rust trait                                                |
| -------------------------------------------------- | --------------------------------------------------------- |
| namespace name                                     | trait name                                                |
| first template parameter `Self`                    | the implementing type                                     |
| the other template parameters, with their defaults | the trait's generic parameters, with the same defaults    |
| alias template `Name`                              | associated type `type Name`                               |
| function template `name`                           | method `fn name`, without a `self` receiver               |
| parameter `T &`, `const T &`, `T &&`               | `LvalueRef<T>`, `LvalueRef<Const<T>>`, `RvalueRef<T>`     |
| body `return expr;`                                | the method returns the translated value                   |
| body `Result t = expr;` (a declaration)            | first parameter `__return: Ptr<T>` (`*mut T`), no result  |
| trailing pack `Args &&...args`                     | one parameter `__args`, a tuple                           |
| function in a nested `namespace optional_members`  | a provided method, overridden only if the type has it     |
| function in a nested `namespace optional_clauses`  | nothing: it is only instantiated                          |

A requirement function follows the same convention as a rule: a result of class
type is built in storage, here through `__return`, and references are markers.

The details that matter when writing one:

- The body of a requirement function is one statement.
- The types a bound passes are translated back to C++ for the instantiation:
  `LvalueRef<X>` is `X &`, `RvalueRef<X>` is `X &&`, `Const<X>` is `const X`, a
  tuple is flattened into a pack, and a projection `<T1 as Trait>::Name` is the
  alias template `Name` of the requirement `Trait`. Associated type bindings
  such as `ValueType = T1` and the `OrphanRuleMarker` argument are skipped. A
  generic that is a forwarded pack, or the generic of a forwarding reference,
  stands for the types of the forwarded arguments: an lvalue argument of type
  `X` is `X &`, any other is `X &&`.
- A bound on a generic that is bound to a reference type is not instantiated: a
  reference is bound to an object, and is not one.
- The `DefaultConstructible` bound of a type rule is instantiated only where the
  program builds a default value of the type, so `std::pair<T, U>` is usable
  with a `T` that has no default constructor.
- A requirement function may call the function of another requirement, e.g.,
  `ConvertibleTo::convert<Result<Self, U, L, R>, bool>(a < b);`. That
  instantiates the other requirement for those types, and emits its `impl` too.
  `optional_clauses` holds functions that exist only for this purpose: they
  state that an associated type meets another requirement (the bound on the
  associated type on the Rust side).
- `namespace cpp2rust_concepts` holds requirements that are only checked: they
  are instantiated, and no `impl` is emitted, because the Rust trait has a
  blanket implementation over the traits it is made of. For example
  `Cpp17CopyInsertable` is

  ```cpp
  // rules/requirements/container.requirements.cpp
  namespace Cpp17CopyInsertable {
  template <class Self, class A> void check() {
    return Cpp17MoveInsertable::check<Self, A>(),
           Cpp17AllocatorConstruct::check<A, Self, const Self &>();
  }
  } // namespace Cpp17CopyInsertable
  ```

  with a blanket `impl<T, A> Cpp17CopyInsertable<A> for T` in
  `rules/requirements/container.requirements.rs`.
- The converter emits an `impl` only for the classes of the program, and for the
  types that forwarded arguments construct. Every other type the rules can pass
  (primitives, pointers, shim types) needs an `impl` written in Rust, next to
  the trait or in the shim of the type.
- A requirement is included in the translated program as text, like a rule,
  when a loaded rule has a bound of that name, together with the requirements
  that it uses. A file may `#include` another requirement file of the directory
  (they use `#pragma once`); a file named `<section>-cxx20.cpp` is only for
  C++20 and later (`cmp-cxx20.cpp`). The `.cpp` and `.rs` files do not have to
  pair up by name, only the namespace and the trait do.
- A rule source file may contain `namespace cpp2rust_requirements` and
  `namespace cpp2rust_concepts` too. These are the only declarations a source
  file may have besides rules.

### The two models

`rules/requirements/*.rs`, every `shim_refcount.rs` and every `shim_unsafe.rs`
are compiled as private modules of the `libcc2rs` crate, and their public items
are re-exported from its root, so:

- inside them, other runtime items are `crate::Name`;
- targets and emitted code name them `libcc2rs::Name`, or just `Name`:
  `tgt_refcount.rs` starts with `use libcc2rs::*;`, `tgt_unsafe.rs` with
  `use libcc2rs::unsafe_model::*;`, and the emitted program has the same import
  for its model.

Each trait and shim type therefore exists twice, with the unsafe one suffixed
`Unsafe` (`LessThanComparableUnsafe`, `CxxVectorUnsafe`, `LvalueRefUnsafe`,
`ParameterObjectUnsafe`) or, for a function, `_unsafe` (`stable_sort_unsafe`),
and `libcc2rs::unsafe_model` re-exports it under the plain name
(`pub use crate::LessThanComparableUnsafe as LessThanComparable;`). This list of
re-exports is written by hand in `libcc2rs/src/lib.rs`, outside `rules/`: an
`XUnsafe` item needs a line there before unsafe targets can name it `X`. An
item that both models share, such as `NumericLimits`, is re-exported as it is.

The two traits of a requirement are in the same `rules/requirements/*.rs` file.
The two halves of a shim are in separate files: every `shim_refcount.rs` starts
with `#![forbid(unsafe_code)]`, and everything that needs `unsafe` goes to
`shim_unsafe.rs`.

### Adding a requirement

1. Write the namespace in `rules/requirements/<section>.cpp`, named after the
   standard's section, with `Self` as the first template parameter.
2. Write `pub trait Name` and `pub trait NameUnsafe` in
   `rules/requirements/<section>.rs` with methods of the same names and the
   signatures of the table above, and the `impl`s for the non-class types.
3. Add the `unsafe_model` re-export.
4. Use `Name` as a bound in the targets and in the shim functions they call.

### Shims

A C++ class that needs its own Rust type gets it in the shims of its directory:

```rust
// rules/vector/shim_refcount.rs
pub struct CxxVector<T: ByteRepr, A = CxxAllocator<T>> {
    start: Ptr<T>,
    len: usize,
    cap: usize,
    alloc: Value<A>,
}

impl<T: ByteRepr, A: ByteRepr> CxxVector<T, A> {
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        this.as_pointer().with(|v| v.len)
    }
    ...
}

impl<...> CxxVector<T, A> {
    pub fn push_back(this: LvalueRef<Self>, value: LvalueRef<Const<T>>)
    where
        T: Cpp17CopyInsertable<A>,
    {
        Self::emplace_back_with(this, |alloc, p| copy_insert_at(alloc, p, value));
    }
    ...
}

impl<T: ByteRepr, A: DefaultConstructible + ByteRepr> Constructor<()> for CxxVector<T, A> {
    fn construct(this: Ptr<Self>, _: ()) { ... }
}
```

```rust
// rules/vector/shim_unsafe.rs
pub struct CxxVectorUnsafe<T, A = CxxAllocatorUnsafe<T>> {
    start: *mut T,
    len: usize,
    cap: usize,
    alloc: A,
}

impl<T, A> CxxVectorUnsafe<T, A> {
    pub unsafe fn size(this: LvalueRefUnsafe<Const<Self>>) -> usize {
        let this = this.as_const_ptr();
        unsafe { (*this).len }
    }
    ...
}
```

The functions of a shim take what the rules take: reference markers for the
C++ references, the receiver included (there is no `self`), parameter objects
for class types passed by value, and a pointer to the storage of the object for
a constructor.

To add one:

1. Define the type in `shim_refcount.rs`, and its `Unsafe` twin in
   `shim_unsafe.rs`, with the operations as `pub` functions. They are ordinary
   Rust: generic code calls user code through the requirement traits.
2. Map the C++ type to it with a type rule, whose bounds are the requirements of
   the class template.
3. Write one rule per member function, whose body calls the shim and whose
   bounds include the bounds of the shim function it calls, so that the
   converter checks them and emits the `impl`s.
4. Implement for the type the requirement traits that other rules may ask of it
   (`Constructor<Args>` for each constructor, `Destructible`, `CopyAssignable`,
   `Swappable`, ...), since the converter only writes `impl`s for the classes of
   the program.
5. Add the `unsafe_model` re-export of the `Unsafe` twin.

A shim may also be a helper function or trait with no C++ counterpart, such as
`stable_sort` in `rules/algorithm/shim_refcount.rs`, `new_object` in
`rules/unique_ptr/shim_refcount.rs` and `NumericLimits` in
`rules/limits/shim_refcount.rs`.
