# Writing Rules

This page shows how to write rules for each kind of C++ construct. In every case
the recipe is the same: write an `fN` (or `tN`) declaration on the C++ side
whose single `return` statement exercises the construct, and a same-named
function on the Rust side giving the translation.

## A rule directory

A rule directory is `rules/<name>/`. The tools look for these files and reject
any other file whose name starts with `src` ("unexpected rule file"):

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

Only one source file and `tgt_unsafe.rs` are needed (`rules/assert` is `src.c`
plus `tgt_unsafe.rs`). The rule names of all the source files of a directory
share one namespace, and each name has one Rust function per target file.

Three facts about how the tools consume these files explain most of the
restrictions below:

- **The source text of a rule is parsed again inside the translated program.**
  The indexer records the text of each rule declaration, and the converter
  pastes the rules it needs into the user's translation unit, inside
  `namespace cpp2rust_rules::cpp2rust_rules_<name>` (in C, each name is prefixed
  instead). The `#include` lines and everything else in the source file are not
  carried over: only `<type_traits>` and `<utility>` (and `<compare>` from
  C++20) are added. A rule is loaded only when the program uses the entity the
  rule is keyed on, so the program has already included the header that declares
  it. Hence a rule must be a single self-contained declaration, and a source
  file must not declare helpers.
- **Matching is done by clang.** The converter deduces the template parameters
  of the rule from the operands of the expression in the program, substitutes
  them into the rule's `return` expression, and the rule matches if that
  expression resolves to the same declaration (the same overload, constructor,
  field, ...) as the program's expression. If several rules match, the most
  specialized one wins; two equally good rules are a fatal error.
- **The Rust body is spliced inline** at the use, with `a0`, `a1`, ...
  substituted by the translated arguments and `T1`, `T2`, ... by the translated
  types. A body of several statements is wrapped in a block.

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

For `int rc = stat("f", &st);` the unsafe model emits

```rust
let mut rc: i32 = libc::stat((c"f".as_ptr()), (&mut st as *mut ::libc::stat));
```

and the refcount model emits the `match` above as a block expression, with the
arguments in the positions of `a0` and `a1`.

`return` statements are prohibited in Rust rule bodies (the rule-preprocessor
rejects them); produce the result as a tail expression instead. The body is not
emitted as a function of its own, so a `return` would not end the rule, it would
return from whatever generated function the rule happens to be expanded in.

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
// rules/vector/tgt_unsafe.rs
fn f61<T1, T2>(a0: &CxxVector<T1, T2>) -> usize {
    a0.size()
}
```

`std::size_t n = v.size();` becomes `let mut n: usize = (v).size();`.

Template rules use generic parameters named `T1`, `T2`, ... on both sides. The
rule is written against the open template `std::vector<T1, T2>`, so a single
rule covers every instantiation: when the input program calls `size()` on a
`std::vector<int>`, clang deduces `T1 = int`, `T2 = std::allocator<int>`, and
the target is emitted with the Rust types of those. See
[Template parameters](#template-parameters).

`T2` above is the allocator. The default argument of the Rust `CxxVector` is not
relied on: the rule names both parameters.

## Static member functions

Call the static member on the class, with no receiver parameter:

```cpp
// rules/limits/src.cpp
template <typename T1> T1 f1() { return std::numeric_limits<T1>::max(); }
```

```rust
// rules/limits/tgt_unsafe.rs
fn f1<T1: HasMinMax>() -> T1 {
    <T1>::MAX
}
```

`std::numeric_limits<int>::max()` becomes `<i32>::MAX`. `HasMinMax` is a helper
trait defined in the same target file: a target file may contain other Rust
items besides the rules, but only the bodies of the rules are emitted, so a
helper the emitted code must name belongs in `shim_refcount.rs` instead (see
[Shim types](#shim-types)). A helper function must not have a name that starts
with `f` or `t`: every such function is taken as a rule.

## Constructors

A constructor rule returns the type by value, one rule per overload. It has two
forms on the Rust side.

A rule that returns the object, for types that are plain Rust values:

```cpp
// rules/string/src.cpp
std::string f7(const char *s, std::size_t n) { return std::string(s, n); }
std::string f23() { return std::string(); }
```

```rust
// rules/string/tgt_refcount.rs
fn f23() -> Vec<i8> {
    vec![0]
}
```

`std::string t;` becomes
`let t: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));`.

A rule that constructs the object in the storage the converter gives it, through
a first parameter named `ret`, and returns nothing. This is the form for a type
whose constructors run user code or whose address matters:

```cpp
// rules/vector/src.cpp
template <typename T1, typename T2 = std::allocator<T1>>
std::vector<T1, T2> f63() {
  return std::vector<T1, T2>();
}
```

```rust
// rules/vector/tgt_refcount.rs
fn f63<T1: ByteRepr, T2: DefaultConstructible + ByteRepr>(ret: &mut CxxVector<T1, T2>) {
    CxxVector::construct(ret, ())
}

// rules/vector/tgt_unsafe.rs
unsafe fn f63<T1, T2: DefaultConstructible>(ret: *mut CxxVector<T1, T2>) {
    Constructor::construct(ret, ())
}
```

`std::vector<int> v;` is emitted as

```rust
object!(mut v, (CxxVector<i32>), |v| CxxVector::construct((v), ()));  // refcount
object!(v, (CxxVector<i32>), |v| Constructor::construct((v), ()));    // unsafe
```

The rules of `ret`, which the rule-preprocessor checks:

- `ret` is the first parameter, and `a0` is still the first C++ parameter.
- A rule with `ret` has no return type.
- `ret` is a `&mut T` if the rule does not need the address of the result, and a
  `Ptr<T>` (refcount) or `*mut T` (unsafe) if it does. It must be one of these.
- `ret` is not limited to constructors: any rule whose C++ side returns an
  object by value may use it, e.g., `std::vector::get_allocator` and the
  algorithms that return an iterator.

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

## Taking references

The type of a parameter says what the rule does with the C++ object, and the
converter decides how to pass it. For a parameter that is a reference in C++,
the receiver included, it is:

- `&T` if the rule only reads the object, e.g., `a0: &CxxVector<T1, T2>` for
  `std::vector::size`.
- `&mut T` if the rule modifies it, e.g., `a0: &mut CxxVector<T1, T2>` for
  `std::vector::push_back`.
- `T` if the rule moves it, e.g., `a1: Vec<i8>` for the source of the copy
  assignment of `std::string`. The converter makes the copy. A scalar may be
  taken by value too.
- `Ptr<T>`, `*mut T`, `LvalueRef<T>`, `LvalueRef<Const<T>>` or `RvalueRef<T>`
  only if the rule needs the address of the object: it keeps or returns it, or
  passes it to a function that takes such a type, e.g., a constructor or an
  assignment operator of `T`.
- A generic type that only the Rust side has, if the parameter is only read, or
  is what an object is copied or moved from:

```rust
// rules/vector/tgt_unsafe.rs
// void f80(std::vector<T1, T2> &o, const T1 &value) { return o.push_back(value); }
unsafe fn f80<
    T1: Cpp17Erasable<T2>
        + Cpp17CopyInsertable<T2>
        + Cpp17InsertableFrom<T2, T3>
        + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
    T3,
>(
    a0: &mut CxxVector<T1, T2>,
    a1: T3,
) {
    CxxVector::push_back(a0, a1)
}
```

`v.push_back(3)` on a local `std::vector<int>` is emitted as

```rust
CxxVector::push_back((&mut v), (3));                 // refcount
CxxVector::push_back((&mut v).bind_lvalue(), (3));   // unsafe
```

`T3` is not a template parameter of the C++ rule. Such a generic is allowed only
when it types a parameter (or is an argument of a bound on another generic), and
the converter binds it to what it passes. That is the object itself if C++ code
can't tell the difference, so `v.push_back(x)` needs no address of `x`, and the
reference marker (`LvalueRef<Const<T>>`, ...) otherwise. It is the object if:

- it is trivially copyable, or primitive if user code may implement a bound on
  it, e.g., `LessThanComparable`;
- no bound relates it to another user-defined type, e.g., an allocator;
- the result is only read, if the rule returns the generic type, as `std::max`
  does;
- the arguments are different local variables, if the parameter is a `T &`, as
  those of `std::swap`, which are then passed as `&mut T`.

`std::max` shows both outcomes:

```cpp
// rules/algorithm/src.cpp
template <typename T1> const T1 &f17(const T1 &a, const T1 &b) {
  return std::max(a, b);
}
```

```rust
// rules/algorithm/tgt_refcount.rs
fn f17<T1: LessThanComparable, T2: LessThanOperand>(a0: T2, a1: T2) -> T2 {
    libcc2rs::max(a0, a1)
}
```

```rust
// int m = std::max(1, 2);
let mut m: i32 = libcc2rs::max((1), (2));
// const Point &big = std::max(p, q);   (Point has a user operator<)
let big: Ptr<Point> = (libcc2rs::max(
    (p.as_pointer()).bind_lvalue_const(),
    (q.as_pointer()).bind_lvalue_const(),
))
.const_cast();
```

A rule that needs a reference to the object either way, e.g., to compare it with
others, makes one with `T1::reference_from(a1)`, for `T1: ReferenceFrom<T3>`.

References are used as in any Rust function: `a0.len()`, `*a0 = a1`, `a0[a1]`,
or `f(a0)` to pass them on, with `f(&mut *a0)` if `f` is generic and `a0` is
used again. The rule-preprocessor checks these types, see
[Parameter types](./conventions.md#parameter-types).

### Parameters passed by value

A C++ parameter passed by value is taken by value: a scalar as its Rust type, a
class as the Rust type its type rule maps it to. A rule whose shim needs the
parameter object itself takes a `ParameterObject<T>` instead, and the converter
passes the argument with `.bind_parameter_object()`:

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

### Objects that user code may access

In the refcount model, an object that is not a local variable of its own is
borrowed while the rule uses a `&mut T` to it. A function that runs user code
that may access the same object, such as the copy constructor of an element that
`std::vector::push_back` runs, takes an `impl ObjectAccess<T>` in the shim,
instead of a `&mut T`:

```rust
// rules/vector/shim_refcount.rs
pub fn push_back<S>(mut this: impl ObjectAccess<Self>, src: S) { ... }
```

The object is then only borrowed inside `with` and `with_mut`. Rules pass such
functions their `&mut T` parameter as usual. The converter passes a `&mut` to a
local variable that no pointer is made to, which is then not boxed, and a
pointer to the object otherwise. For that, the constructors of `T` take `ret` as
`&mut T` too, and the shim of `T` implements `LocalObject` for `T` and
`ObjectAccess<T>` for `&mut T`, so that the rules type-check. The core
implements `ObjectAccess<T>` only for `Ptr<T>`, `LvalueRef<T>` and
`&mut Local<T>`, so each shim type adds its own:

```rust
// rules/vector/shim_refcount.rs
impl<T: ByteRepr, A: ByteRepr> ObjectAccess<CxxVector<T, A>> for &mut CxxVector<T, A> {
```

In the unsafe model the trait is `ObjectAccessUnsafe<T>`, which the core
implements for every `&mut T`, and a pointer is always passed.

## Returning references

A rule whose C++ side returns a reference returns a Rust reference to the object
the C++ reference refers to: a reference parameter itself, written as the
parameter alone, or an element of it, written `&mut a0[...]` (`&a0[...]` for a
const reference). Statements may come first. The rule is written against
`&mut T` whatever the call-site argument is: an unboxed local, a value in a
`Value`, or one reached through a `Ptr` or a raw pointer.

```cpp
// rules/string/src.cpp
std::string &f4(std::string &s, const char *p, std::size_t n) {
  return s.append(p, n);
}

char &f26(std::string &s, std::size_t pos) { return s.at(pos); }
```

```rust
// rules/string/tgt_refcount.rs
fn f4(a0: &mut Vec<i8>, a1: Ptr<i8>, a2: usize) -> &mut Vec<i8> {
    let __s = a1.with_slice(a2, |__s| __s.to_vec());
    a0.append_chars(&__s);
    a0
}

fn f26(a0: &mut Vec<i8>, a1: usize) -> &mut i8 {
    if a1 >= a0.len() - 1 {
        panic!("out of bounds access")
    }
    &mut a0[a1]
}
```

The converter decides what the reference becomes at each call site:

- If the result is discarded, as in `s.append(p, n);`, only the statements are
  emitted, without the trailing `let` statements whose variables only the
  returned element uses, such as a `let __n` that computes its index. Those must
  have no side effects.
- If the result is the argument of another rule, as in
  `s.append("cd", 2).append("ef", 2)`, the statements are emitted first and the
  argument is passed to the other rule instead of the result:

  ```rust
  {
      {
          let __s =
              (Ptr::<i8>::from_string_literal(b"cd")).with_slice((2_usize), |__s| __s.to_vec());
          (*s.borrow_mut()).append_chars(&__s);
      };
      {
          let __s =
              (Ptr::<i8>::from_string_literal(b"ef")).with_slice((2_usize), |__s| __s.to_vec());
          (*s.borrow_mut()).append_chars(&__s);
      }
  };
  ```

- If the result is used as an object and the argument is a local that is not
  boxed, the element itself is used. With `rules/array`'s
  `fn f9<const T1: usize, T2>(a0: &mut Box<[T2]>) -> &mut T2 { &mut a0[T1] }`,
  the unsafe model turns `std::get<1>(a) = 5` into `((a)[1]) = 5`.
- Otherwise, the result is a pointer to the argument, or to its element: a `Ptr`
  in the refcount model and a raw pointer in the unsafe model. `s.at(1) = 'x'`
  on a `std::string &s` is, in the refcount model:

  ```rust
  {
      if (1_usize) >= (*s.upgrade().deref()).len() - 1 {
          panic!("out of bounds access")
      }
      s.decay().offset((1_usize) as isize)
  }
  .write(('x' as i8));
  ```

A rule that only assigns the object, `*a0 = ...; a0`, is translated like an
assignment of the C++ code, which borrows the object only after the value is
computed (`rules/string` `f29`: `*a0 = a1; a0`).

A rule that needs a lifetime, because it takes more than one reference, declares
it as usual
(`fn f30<'a>(a0: &'a mut Vec<i8>, a1: &mut Vec<i8>) -> &'a mut Vec<i8>`); the
rule-preprocessor drops lifetimes from the types it records.

In the refcount model a Rust reference to anything else, which the converter
can't make a pointer of, is a fatal error ("return a Ptr instead"). Such rules
return a `Ptr`:

```cpp
// rules/vector/src.cpp
template <typename T1, typename T2 = std::allocator<T1>>
T1 &f123(std::vector<T1, T2> &o, std::size_t idx) {
  return o.operator[](idx);
}
```

```rust
// rules/vector/tgt_refcount.rs
fn f123<T1: ByteRepr, T2: ByteRepr>(a0: &CxxVector<T1, T2>, a1: usize) -> Ptr<T1> {
    a0.element(a1)
}

// rules/vector/tgt_unsafe.rs
unsafe fn f123<'a, T1, T2>(a0: &CxxVector<T1, T2>, a1: usize) -> &'a mut T1 {
    &mut *a0.element(a1)
}
```

`int &r = v[0];` becomes `let r: Ptr<i32> = (v).element((0_usize));` and
`let r: *mut i32 = &mut (*(v).element((0_usize)));`.

## Operators

Write the operator in its natural syntax, or with an explicit `operator` call:

```cpp
// rules/map/src.cpp
template <typename T1, typename T2>
T2 &f1(std::map<T1, T2> &o, const T1 &key) {
  return o[key];
}

// rules/vector/src.cpp
template <typename T1, typename T2 = std::allocator<T1>>
bool f126(const std::vector<T1, T2> &a0, const std::vector<T1, T2> &a1) {
  return a0 == a1;
}

// rules/string/src.cpp
std::string &f29(std::string &dst, const std::string &src) { return dst = src; }
```

The rule matches the uses that resolve to the same operator function as the
rule's expression does. The other spellings in use:

- Pre and post increment are `++a0` and `a0++` (`rules/iterator_category`).
- A conversion operator is called explicitly: `a0.operator T1 &()` in
  `rules/functional` matches the conversion of a `std::reference_wrapper<T1>`
  back to a reference.
- A field access is a rule keyed on the field:
  `const T2 &f15(const std::pair<T1, T2> &a0) { return a0.second; }` in
  `rules/pair`, with target `fn f15<T1, T2>(a0: (T1, T2)) -> T2 { a0.1 }`.
  `int s = p.second;` becomes `let mut s: i32 = (p).1;`.
- A dependent member template needs `template`:
  `return a0.template emplace<T5...>(std::forward<T5>(a1)...);` (`rules/map`).

## Callable arguments

A callable parameter is a template parameter of the rule, taken by value as in
the library: see `f6` in
[Parameters passed by value](#parameters-passed-by-value). The target states
what the callable must accept with a requirement bound,
`T2: BinaryPredicate<LvalueRef<T3>, LvalueRef<T3>>`, and the shim calls it
through that trait. The converter passes a lambda or a function as an `FnPtr`:

```rust
// std::stable_sort(v.begin(), v.end(), [](const int &a, const int &b) { return a > b; });
stable_sort(
    ((Rc::new(RefCell::new((v).begin()))).as_pointer()).bind_parameter_object(),
    ((Rc::new(RefCell::new((v).end()))).as_pointer()).bind_parameter_object(),
    ((Rc::new(RefCell::new(FnPtr::<
        fn(LvalueRef<Const<i32>>, LvalueRef<Const<i32>>) -> bool,
    >::new(
        |a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>| -> bool { ... },
    ))))
    .as_pointer())
    .bind_parameter_object(),
);
```

`T3` is the element type of the iterator `T1`: a generic that the C++ side does
not declare and that is an argument of a bound whose trait name ends with
`Iterator` (here `T1: CppRandomAccessIterator<T3>`) is bound to the
`value_type` of that iterator.

## Iterators

An iterator type gets a type rule that maps it to a shim type, e.g.,
`std::vector<T>::iterator` to `RandomAccessIterator<T>`. Its operations are not
written per container. `rules/iterator_category` has one set of rules for every
iterator of a category, constrained with `std::enable_if` on
`std::iterator_traits<T1>::iterator_category`:

```cpp
// rules/iterator_category/src.cpp (constraint shortened)
template <typename T1, typename T2 = typename std::iterator_traits<T1>::value_type,
          typename = typename std::enable_if<...>::type>
T1 &f6(T1 &a0) {
  return ++a0;
}
```

```rust
// rules/iterator_category/tgt_refcount.rs
fn f6<T1: CppIterator<T2>, T2: ByteRepr>(a0: LvalueRef<T1>) -> Ptr<T1> {
    PrefixIncrement::prefix_increment(a0).as_pointer()
}
```

`++it;` becomes
`PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();`.
A template rule like this, whose pattern names no class, is keyed on "any
class": it is a candidate for every such operation on a class in the program,
and the constraint decides whether it applies.

Dependent member types are named with `typename`:

```cpp
// rules/map/src.cpp
template <typename T1, typename T2, typename T3, typename T4>
using t4 = typename std::map<T1, T2, T3, T4>::size_type;
```

## Types

A type rule has two halves. On the C++ side, declare a type alias named `tN` for
the C++ type being mapped (`typedef`, `using`, or an alias template). On the
Rust side, write a function with the same name that takes no arguments: its
_return type_ is the Rust type that the C++ type maps to, and its _body_ is the
default value the generated code uses when it needs to construct one (e.g. for
an uninitialized variable). The body is a single expression, with no statements.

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

Reference and pointer variants of a type may be rules of their own:
`rules/iostream` has `using t1 = std::ostream;`, `using t2 = std::ostream &;`
and `using t3 = std::ostream *;`.

Unlike an expression rule, a type rule may be repeated unchanged in
`tgt_refcount.rs`: the check for duplicates only covers `fN` rules.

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
// rules/compare/src.cpp
const std::strong_ordering &f1() { return std::strong_ordering::less; }
```

```rust
// rules/compare/tgt_unsafe.rs
fn f1() -> *const libcc2rs::StrongOrdering {
    &raw const libcc2rs::STRONG_ORDERING_LESS
}

// rules/compare/tgt_refcount.rs
fn f1() -> Ptr<StrongOrdering> {
    libcc2rs::strong_ordering_less()
}
```

`std::strong_ordering l = std::strong_ordering::less;` becomes, in the unsafe
model, `let mut l: libcc2rs::StrongOrdering = (libcc2rs::STRONG_ORDERING_LESS);`.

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
```

The rule matches calls to that function. The Rust side takes the fixed
parameters as `a0`, `a1`, ..., and then a trailing parameter that must be typed
`Box<[VaArg]>` and named `va`:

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

The converter then emits a direct call, with each argument cast to the declared
parameter type: `fcntl(fd, F_GETFL)` becomes
`libc::fcntl(fd as i32, 3 as i32)`. This works only for a function declared in a
system header.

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
    a0: T2,
) -> Option<Box<T1>> {
    Some(new_object::<T1, _, _>(a0))
}
```

A target file that names the marker has `use crate::OrphanRuleMarker;`.

The pack is a tuple of references to the arguments, and the converter implements
the trait for their types, with the constructor that clang selects. For
`struct W { int a; W(int a, int b) : a(a + b) {} };` and
`std::make_unique<W>(1, 2)`, the unsafe model emits:

```rust
let mut w: Option<Box<W>> = Some(new_object::<W, _, _>((
    <RvalueRef<i32>>::bind(&mut (1)),
    <RvalueRef<i32>>::bind(&mut (2)),
)));
// ...
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(RvalueRef<i32>, RvalueRef<i32>), OrphanRuleMarker> for W {
    unsafe fn construct_from(p: *mut Self, __args: (RvalueRef<i32>, RvalueRef<i32>)) {
        let (args_1, args_2) = __args;
        // ... calls W::constructor_1(p, *args_1, *args_2)
    }
}
```

If C++ code can't tell the difference, the pack is the constructed object
instead, which needs no implementation: `libcc2rs` implements these traits for
`T` from `T`. For example, `std::make_unique<int>(8)` is
`Some(new_object::<i32, _, _>(8))`. That is the case when:

- the trait's requirement does nothing but construct the object with a new
  expression in the given storage;
- the constructor is trivial, or has an empty body and only sets fields to its
  parameters and constants;
- copying, moving, and destroying the object is trivial;
- the arguments have no side effects, if there is more than one.

If C++ arguments of different types select different constructors but have the
same Rust types, like `char *` and `const char *` in the refcount model, the
tuple of the second one ends with an `OverloadMarker<1>`, and so on.

Rules don't need to do anything for either, but should pass the pack on as it
is.

## Rules that differ by C++ standard

A rule in `src.cpp` is used for every standard. A rule that exists, or has a
different signature or meaning, only from or until some standard goes into a
file whose name states the range: `src_cxx<N>.cpp` is parsed as C++N and used
for C++N and later, `src_until_cxx<M>.cpp` is used for standards before C++M,
and `src_cxx<N>_until_cxx<M>.cpp` combines both. Rule names stay unique across
all the files of the directory, and the target files are not split: every name
has its function in `tgt_unsafe.rs`.

`operator<` of `std::array` is a function of its own until C++20, and is
synthesized from `operator<=>` from C++20:

```cpp
// rules/array/src_until_cxx20.cpp
template <typename T1, std::size_t T2>
bool f15(const std::array<T1, T2> &a0, const std::array<T1, T2> &a1) {
  return a0 < a1;
}

// rules/array/src_cxx20.cpp
template <typename T1, std::size_t T2>
bool f20(const std::array<T1, T2> &a0, const std::array<T1, T2> &a1) {
  return a0 < a1;
}
```

```rust
// rules/array/tgt_refcount.rs
fn f15<T1: LessThanComparable, const T2: usize>(
    a0: LvalueRef<Const<Box<[T1]>>>,
    a1: LvalueRef<Const<Box<[T1]>>>,
) -> bool {
    LessThanComparable::is_less(a0, a1)
}

fn f20<T1: LessThanComparable + IsThreeWayComparable + ByteRepr, const T2: usize>(
    a0: LvalueRef<Const<Box<[T1]>>>,
    a1: LvalueRef<Const<Box<[T1]>>>,
) -> bool
where
    T1::Type: SynthThreeWay<T1>,
{
    is_lt(array_three_way(a0, a1))
}
```

Compiled as C++23, `bool lt = a < a;` on a `std::array<int, 3>` uses `f20`:

```rust
let mut lt: bool = is_lt(array_three_way(
    (a.as_pointer()).bind_lvalue_const(),
    (a.as_pointer()).bind_lvalue_const(),
));
```

Other examples: `emplace_back` returns `void` until C++17
(`rules/vector/src_until_cxx17.cpp`) and a reference from C++17
(`src_cxx17.cpp`); `std::make_unique` exists from C++14
(`rules/unique_ptr/src_cxx14.cpp`); `std::random_shuffle` exists until C++17
(`rules/algorithm/src_until_cxx17.cpp`).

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
  substitutes `T<digit>` in the target, so a rule has at most 9.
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
  fn f2<T1: ByteRepr, const T2: usize>(a0: &CxxArray<T1, T2>) -> usize {
      T2
  }
  ```

  `a.size()` on a `std::array<int, 3>` becomes `3`.

- A template parameter that the program gives explicitly comes first, as in
  `std::get<T1>(a0)` of `rules/array` `f9`:
  `template <std::size_t T1, typename T2, std::size_t T3> T2 &f9(std::array<T2, T3> &a0)`.
- Every generic the target uses must be declared by the C++ rule, or type a
  parameter, or be an argument of a bound on another generic. Anything else is a
  fatal error when the rule is used ("generic T3 used by the target but missing
  from src").
- The Rust generics of an expression rule are numbered from `T1` without gaps;
  the rule-preprocessor checks this. Trailing template parameters that the
  target does not use are left out (`f9` above has no `T3` on the Rust side).
  Type rules are not checked: `rules/array/tgt_unsafe.rs` has `fn t6<T2>()`.

## Requirements

A C++ template states what it requires of its arguments: `std::max` requires
`T` to be _Cpp17LessThanComparable_, `std::vector<T, A>::push_back` requires `T`
to be _Cpp17CopyInsertable_ into the vector. A rule states the same thing with
the bounds of its target, and three pieces with the same name make it work.

**1. The Rust trait**, in `rules/requirements/<section>.rs`, is what shim code
calls:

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
`fn f17<T1: LessThanComparable, ...>` for `std::max` above.

When the converter uses a rule, it looks at each bound of the target whose trait
has a C++ requirement of the same name. It instantiates every function template
of that namespace with the bound's types as explicit template arguments: the
type the bound is on first (`Self`), then the arguments of the trait. If an
instantiation fails, the translation stops with "the requirement is not met". If
the type is a class of the program, the converter then emits the `impl` of the
trait for it, translating each instantiated function as one trait method:

```rust
// struct Point { int x; bool operator<(const Point &o) const { return x < o.x; } };
// ... std::max(p, q) ...
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Point {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            ({ Self::operator_lt(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
```

In the unsafe model the same `impl` has
`unsafe fn less(__return: *mut bool, ...)`.

How the two sides of a requirement correspond:

| C++ requirement                                    | Rust trait                                               |
| -------------------------------------------------- | -------------------------------------------------------- |
| namespace name                                     | trait name                                               |
| first template parameter `Self`                    | the implementing type                                    |
| the other template parameters, with their defaults | the trait's generic parameters, with the same defaults   |
| alias template `Name`                              | associated type `type Name`                              |
| function template `name`                           | method `fn name`, without a `self` receiver              |
| parameter `T &`, `const T &`, `T &&`               | `LvalueRef<T>`, `LvalueRef<Const<T>>`, `RvalueRef<T>`    |
| body `return expr;`                                | the method returns the translated value                  |
| body `Result t = expr;` (a declaration)            | first parameter `__return: Ptr<T>` (`*mut T`), no result |
| trailing pack `Args &&...args`                     | one parameter `__args`, a tuple                          |
| function in a nested `namespace optional_members`  | a provided method, overridden only if the type has it    |
| function in a nested `namespace optional_clauses`  | nothing: it is only instantiated                         |

The details that matter when writing one:

- The body of a requirement function is one statement.
- The types a bound passes are translated back to C++ for the instantiation:
  `LvalueRef<X>` is `X &`, `RvalueRef<X>` is `X &&`, `Const<X>` is `const X`, a
  tuple is flattened into a pack, and a projection `<T1 as Trait>::Name` is the
  alias template `Name` of the requirement `Trait`. Associated type bindings
  such as `ValueType = T1` and the `OrphanRuleMarker` argument are skipped.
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
  `template <class Self, class A> void check() { return Cpp17MoveInsertable::check<Self, A>(), ...; }`
  with a blanket `impl` in `rules/requirements/container.requirements.rs`.
- The converter emits an `impl` only for the classes of the program. Every
  other type the rules can pass (primitives, pointers, shim types) needs an
  `impl` written in Rust, next to the trait or in the `shim_refcount.rs` of the type.
- A requirement is included in the translated program as text, like a rule,
  when a loaded rule has a bound of that name. A file may `#include` another
  requirement file of the directory (they use `#pragma once`); a file named
  `<section>-cxx20.cpp` is only for C++20 and later (`cmp-cxx20.cpp` has
  `ThreeWayComparable`). The `.cpp` and `.rs` files do not have to pair up by
  name, only the namespace and the trait do.
- A rule source file may contain `namespace cpp2rust_requirements` and
  `namespace cpp2rust_concepts` too. These are the only declarations a source
  file may have besides rules.

### The two models

`rules/requirements/*.rs` and every `shim_refcount.rs` are compiled as modules of the
`libcc2rs` crate and re-exported from its root, so:

- inside them, other runtime items are `crate::Name`;
- targets and emitted code name them `libcc2rs::Name`, or just `Name`:
  `tgt_refcount.rs` starts with `use libcc2rs::*;`, `tgt_unsafe.rs` with
  `use libcc2rs::unsafe_model::*;`, and the emitted program has the same import
  for its model.

Each trait and shim type therefore exists twice, with the unsafe one suffixed
`Unsafe` (`LessThanComparableUnsafe`, `CxxVectorUnsafe`), and
`libcc2rs::unsafe_model` re-exports it under the plain name
(`pub use crate::LessThanComparableUnsafe as LessThanComparable;`). This list of
re-exports is written by hand in `libcc2rs/src/lib.rs`, outside `rules/`: a new
`XUnsafe` item needs a line there before unsafe targets can name it `X`.

### Adding a requirement

1. Write the namespace in `rules/requirements/<section>.cpp`, named after the
   standard's section, with `Self` as the first template parameter.
2. Write `pub trait Name` and `pub trait NameUnsafe` in
   `rules/requirements/<section>.rs` with methods of the same names and the
   signatures of the table above, and the `impl`s for the non-class types.
3. Add the `unsafe_model` re-export.
4. Use `Name` as a bound in the targets and in the shim functions they call.

### Shim types

A C++ class that needs its own Rust type gets it in `rules/<name>/shim_refcount.rs`:

```rust
// rules/vector/shim_refcount.rs
pub struct CxxVector<T: ByteRepr, A = CxxAllocator<T>> { ... }

impl<...> CxxVector<T, A> {
    pub fn size(&self) -> usize {
        self.len
    }

    pub fn push_back<S>(mut this: impl ObjectAccess<Self>, src: S)
    where
        T: Cpp17InsertableFrom<A, S> + Cpp17MoveInsertable<A>,
    { ... }
}

pub struct CxxVectorUnsafe<T, A = CxxAllocatorUnsafe<T>> { ... }
```

To add one:

1. Define the type in `shim_refcount.rs`, and its `Unsafe` twin in
   `shim_unsafe.rs`, with the operations as
   `pub` methods or functions. They are ordinary Rust: generic code calls user
   code through the requirement traits.
2. Map the C++ type to it with a type rule, whose bounds are the requirements of
   the class template.
3. Write one rule per member function, whose body calls the shim and whose
   bounds include the bounds of the shim function it calls, so that the
   converter checks them and emits the `impl`s.
4. Implement for the type the requirement traits that other rules may ask of it
   (`Swappable`, `CopyConstructible`, `Destructible`, ...), since the converter
   only writes `impl`s for the classes of the program.
5. Add the `unsafe_model` re-export of the `Unsafe` twin.

A shim may also be a helper function or trait with no C++ counterpart, such as
`libcc2rs::max` and `LessThanOperand` in `rules/algorithm/shim_refcount.rs`.
