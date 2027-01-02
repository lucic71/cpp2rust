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

When the pattern's type cannot be named, e.g., for a function that returns an
unspecified type, the rule uses a trailing return type:
`auto fN(...) -> decltype(expr) { return expr; }`.

## Methods

There is no special syntax for member functions: write a free function that
takes the receiver as its first parameter and calls the method on it. On the
Rust side the receiver is `a0`.

Template rules use generic parameters named `T1`, `T2`, ... on both sides. The
rule is written against the open class template, so a single rule covers every
instantiation: clang deduces the template arguments from the receiver in the
input program, and the target is emitted with the Rust types of those. See
[Template parameters](#template-parameters).

A template parameter that has a default argument in C++ is still named by the
rule on both sides: a default argument of the Rust type is not relied on.

## Static member functions

Call the static member on the class, with no receiver parameter.

A target file may contain other Rust items besides the rules, such as a helper
trait that the bound of a rule names, but only the bodies of the rules are
emitted, so a helper the emitted code must name belongs in `shim_refcount.rs`
instead (see [Shim types](#shim-types)). A helper function must not have a name
that starts with `f` or `t`: every such function is taken as a rule.

## Constructors

A constructor rule returns the type by value, one rule per overload. It has two
forms on the Rust side.

A rule that returns the object, for types that are plain Rust values: the Rust
function returns the Rust type, and its body is the value. The converter uses
the body as the initializer of the variable.

A rule that constructs the object in the storage the converter gives it, through
a first parameter named `ret`, and returns nothing. This is the form for a type
whose constructors run user code or whose address matters. The converter
declares such a variable with the `object!` macro, and passes the rule body to
it as a closure, with the storage in the position of `ret`.

The rules of `ret`, which the rule-preprocessor checks:

- `ret` is the first parameter, and `a0` is still the first C++ parameter.
- A rule with `ret` has no return type.
- `ret` is a `&mut T` if the rule does not need the address of the result, and a
  `Ptr<T>` (refcount) or `*mut T` (unsafe) if it does. It must be one of these.
- `ret` is not limited to constructors: any rule whose C++ side returns an
  object by value may use it.

Overloads that differ in value category are distinct rules: one whose parameter
is a `const T1 &`, and one whose parameter is a `T1 &&` and whose `return`
expression passes it on as an rvalue.

A destructor is a rule too, written as an explicit destructor call on its
parameter. It is needed for a type whose Rust `Drop` does not do the work.

## Taking references

The type of a parameter says what the rule does with the C++ object, and the
converter decides how to pass it. For a parameter that is a reference in C++,
the receiver included, it is:

- `&T` if the rule only reads the object.
- `&mut T` if the rule modifies it.
- `T` if the rule moves it. The converter makes the copy. A scalar may be taken
  by value too.
- `Ptr<T>`, `*mut T`, `LvalueRef<T>`, `LvalueRef<Const<T>>` or `RvalueRef<T>`
  only if the rule needs the address of the object: it keeps or returns it, or
  passes it to a function that takes such a type, e.g., a constructor or an
  assignment operator of `T`.
- A generic type that only the Rust side has, if the parameter is only read, or
  is what an object is copied or moved from.

Such a generic is not a template parameter of the C++ rule. It is allowed only
when it types a parameter (or is an argument of a bound on another generic), and
the converter binds it to what it passes. That is the object itself if C++ code
can't tell the difference, so that no address of the argument is needed, and the
reference marker (`LvalueRef<Const<T>>`, ...) otherwise. It is the object if:

- it is trivially copyable, or primitive if user code may implement a bound on
  it, e.g., `LessThanComparable`;
- no bound relates it to another user-defined type, e.g., an allocator;
- the result is only read, if the rule returns the generic type;
- the arguments are different local variables, if the parameter is a `T &`;
  they are then passed as `&mut T`.

A rule that needs a reference to the object either way, e.g., to compare it with
others, makes one with `T1::reference_from(a1)`, for `T1: ReferenceFrom<T3>`,
where `T3` is the generic type of `a1`.

References are used as in any Rust function: `a0.len()`, `*a0 = a1`, `a0[a1]`,
or `f(a0)` to pass them on, with `f(&mut *a0)` if `f` is generic and `a0` is
used again. The rule-preprocessor checks these types, see
[Parameter types](./conventions.md#parameter-types).

### Order of preference

When more than one of these types fits a reference parameter, take the first
that does:

1. `&T`, `&mut T` or `T`, by what the rule does with the object.
2. A generic type that only the Rust side has, with `ReferenceFrom`, if the
   parameter is only read or copied from and the rule must work for a primitive
   argument as well as for a class.
3. `Ptr<T>`, `*mut T` or a reference marker, only if the rule keeps or returns
   the address.

The earlier a type is in this list, the less the call site pays: the converter
passes a local variable that no pointer is made to without boxing it, and a
primitive argument as the value itself. A marker makes every argument
addressable.

The functions of a shim that the rules call take their parameters by the same
rules. A shim function that only reads `value` takes a `&T` or a generic with
`ReferenceFrom`, not a `LvalueRef<Const<T>>`. Writing the shim function with a
marker does not make the rule need the address: that a rule "passes it to a
function that takes such a type" is for the functions whose signature the core
or the standard fixes, such as a constructor or an assignment operator of `T`,
not for the functions written for the rule.

### Parameters passed by value

A C++ parameter passed by value is taken by value: a scalar as its Rust type, a
class as the Rust type its type rule maps it to. A rule whose shim needs the
parameter object itself takes a `ParameterObject<T>` instead, and the converter
passes the argument with `.bind_parameter_object()`.

### Objects that user code may access

In the refcount model, an object that is not a local variable of its own is
borrowed while the rule uses a `&mut T` to it. A shim function that runs user
code that may access the same object, such as the copy constructor of an element
of a container, takes an `impl ObjectAccess<T>` instead of a `&mut T`. The
object is then only borrowed inside `with` and `with_mut`. Rules pass such
functions their `&mut T` parameter as usual. The converter passes a `&mut` to a
local variable that no pointer is made to, which is then not boxed, and a
pointer to the object otherwise. For that, the constructors of `T` take `ret` as
`&mut T` too, and the shim of `T` implements `LocalObject` for `T` and
`ObjectAccess<T>` for `&mut T`, so that the rules type-check. The core
implements `ObjectAccess<T>` only for `Ptr<T>`, `LvalueRef<T>` and
`&mut Local<T>`, so each shim type adds its own.

In the unsafe model the trait is `ObjectAccessUnsafe<T>`, which the core
implements for every `&mut T`, and a pointer is always passed.

## Returning references

A rule whose C++ side returns a reference returns a Rust reference to the object
the C++ reference refers to: a reference parameter itself, written as the
parameter alone, or an element of it, written `&mut a0[...]` (`&a0[...]` for a
const reference). Statements may come first. The rule is written against
`&mut T` whatever the call-site argument is: an unboxed local, a value in a
`Value`, or one reached through a `Ptr` or a raw pointer.

The converter decides what the reference becomes at each call site:

- If the result is discarded, only the statements are emitted, without the
  trailing `let` statements whose variables only the returned element uses, such
  as a `let __n` that computes its index. Those must have no side effects.
- If the result is the argument of another rule, as in a chain of calls on the
  same object, the statements are emitted first and the argument is passed to
  the other rule instead of the result.
- If the result is used as an object and the argument is a local that is not
  boxed, the element itself is used.
- Otherwise, the result is a pointer to the argument, or to its element: a `Ptr`
  in the refcount model and a raw pointer in the unsafe model.

A rule that only assigns the object, `*a0 = ...; a0`, is translated like an
assignment of the C++ code, which borrows the object only after the value is
computed.

A rule that needs a lifetime, because it takes more than one reference, declares
it as usual (`fn fN<'a>(a0: &'a mut T1, a1: &mut T1) -> &'a mut T1`); the
rule-preprocessor drops lifetimes from the types it records.

In the refcount model a Rust reference to anything else, which the converter
can't make a pointer of, is a fatal error ("return a Ptr instead"). Such rules
return a `Ptr` in the refcount model. In the unsafe model they return a Rust
reference that they make from a raw pointer, with a lifetime the rule declares.

## Operators

Write the operator in its natural syntax (`return a0[a1];`, `return a0 == a1;`,
`return a0 = a1;`), or with an explicit `operator` call
(`return a0.operator[](a1);`).

The rule matches the uses that resolve to the same operator function as the
rule's expression does. The other spellings in use:

- Pre and post increment are `++a0` and `a0++`.
- A conversion operator is called explicitly: `a0.operator T1 &()` matches the
  conversion of the class of `a0` to a reference.
- A field access is a rule keyed on the field: the `return` expression is the
  member access on the parameter, and the target gives the Rust expression for
  the field.
- A dependent member template needs the `template` keyword before its name.

## Callable arguments

A callable parameter is a template parameter of the rule, taken by value as in
the library: see [Parameters passed by value](#parameters-passed-by-value). The
target states what the callable must accept with a requirement bound, e.g.,
`T2: BinaryPredicate<LvalueRef<T3>, LvalueRef<T3>>`, and the shim calls it
through that trait. The converter passes a lambda or a function as an `FnPtr`.

A generic that the C++ side does not declare and that is an argument of a bound
whose trait name ends with `Iterator` (e.g., `T1: CppRandomAccessIterator<T3>`)
is bound to the `value_type` of that iterator, so `T3` above may be the element
type of an iterator parameter of type `T1`.

## Iterators

An iterator type gets a type rule that maps it to a shim type. Its operations
are not written per container: one set of rules covers every iterator of a
category. Such a rule is a template whose parameter is the iterator type `T1`
itself, constrained on the iterator category of `T1` with a defaulted template
parameter that fails to substitute for the other categories. The target bounds
`T1` by the requirement trait of the category.

A template rule like this, whose pattern names no class, is keyed on "any
class": it is a candidate for every such operation on a class in the program,
and the constraint decides whether it applies.

Dependent member types are named with `typename`, in the alias of a type rule
as anywhere else.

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
the requirements of the type (see [Requirements](#requirements)).

Reference and pointer variants of a type may be rules of their own, each an
alias of its own.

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

A variable of class type must be returned _by reference_. Returned by value, the
pattern is a copy construction, so the rule would be keyed on the copy
constructor instead of the variable. The target returns a pointer to the Rust
object, a `*const T` in the unsafe model and a `Ptr<T>` in the refcount model,
and the converter reads through it where the program uses the value.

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

A function that forwards its arguments to a constructor takes them as a pack on
the C++ side, which must be the last parameter and which the `return` expression
forwards. The Rust side takes the pack as a single value of a generic type,
which a trait constructs the object from: the parameter is `a0: T2`, with a
bound such as `T1: ConstructibleFrom<T2, OrphanRuleMarker>` on the type that is
constructed. A target file that names the marker has
`use crate::OrphanRuleMarker;`.

The pack is a tuple of references to the arguments, and the converter implements
the trait for their types, with the constructor that clang selects. For
`struct W { int a; W(int a, int b) : a(a + b) {} };` constructed from `1` and
`2`, the unsafe model passes
`(<RvalueRef<i32>>::bind(&mut (1)), <RvalueRef<i32>>::bind(&mut (2)))` and
emits:

```rust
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
`T` from `T`. That is the case when:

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

A function that is declared until some standard and synthesized from another
one from that standard on, or whose return type changes with a standard, has a
rule in each of the two files, under different names, and each rule has its own
target. The pattern of the two rules may be the same expression: the file it is
in decides which declaration it resolves to.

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
  and is used as a value.
- A template parameter that the program gives explicitly comes first.
- Every generic the target uses must be declared by the C++ rule, or type a
  parameter, or be an argument of a bound on another generic. Anything else is a
  fatal error when the rule is used ("generic T3 used by the target but missing
  from src").
- The Rust generics of an expression rule are numbered from `T1` without gaps;
  the rule-preprocessor checks this. Trailing template parameters that the
  target does not use are left out. Type rules are not checked.

## Requirements

A C++ template states what it requires of its arguments, e.g., that a type is
_Cpp17LessThanComparable_, or _Cpp17CopyInsertable_ into a container. A rule
states the same thing with the bounds of its target, and three pieces with the
same name make it work.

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
`fn fN<T1: LessThanComparable, ...>`.

When the converter uses a rule, it looks at each bound of the target whose trait
has a C++ requirement of the same name. It instantiates every function template
of that namespace with the bound's types as explicit template arguments: the
type the bound is on first (`Self`), then the arguments of the trait. If an
instantiation fails, the translation stops with "the requirement is not met". If
the type is a class of the program, the converter then emits the `impl` of the
trait for it, translating each instantiated function as one trait method:

```rust
// struct Point { int x; bool operator<(const Point &o) const { return x < o.x; } };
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
`Unsafe` (`LessThanComparableUnsafe`), and `libcc2rs::unsafe_model` re-exports
it under the plain name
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

A C++ class that needs its own Rust type gets it in
`rules/<name>/shim_refcount.rs`, and the type of the unsafe model in
`rules/<name>/shim_unsafe.rs`.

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

A shim may also be a helper function or trait with no C++ counterpart.
