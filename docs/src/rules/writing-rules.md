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
(`rules/cctype` is `src.cpp` plus `tgt_unsafe.rs`): a rule that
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
| scalar by value (`int`, `size_t`, an enum)      | its Rust type (`i32`, `usize`) | the same                   |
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

`T` in the right columns is the Rust type that `T` translates to in that model.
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

When the pattern's type cannot be named, e.g., for a function that returns an
unspecified type, the rule uses a trailing return type:
`auto fN(...) -> decltype(expr) { return expr; }`.

## Methods

There is no special syntax for member functions: write a free function that
takes the receiver as its first parameter and calls the method on it. On the
Rust side the receiver is `a0`. The converter passes the receiver as the
reference that the C++ side declares for it, e.g., a reference to const, see
[Reference parameters](#reference-parameters).

Template rules use generic parameters named `T1`, `T2`, ... on both sides. The
rule is written against the open class template, so a single rule covers every
instantiation: clang deduces the template arguments from the receiver in the
input program, and the target is emitted with the Rust types of those. See
[Template parameters](#template-parameters).

## Static member functions

Call the static member on the class, with no receiver parameter.

Only the bodies of the rules are emitted, so anything the emitted code must
name, such as a helper trait that the body of a rule calls, is defined in a
shim (see [Shims](#shims)), not in the target file. Every function of a target
file whose name starts with `f` or `t` is taken as a rule.

## Constructors

A constructor rule returns the type by value, one rule per overload. On the
Rust side the rule constructs the object in the storage that the converter
gives it, through a first parameter named `ret`, and returns nothing: the body
writes the object with `ret.write(value)`, or passes `ret` on to a shim
function that constructs it. The converter declares the variable with the
`object!` macro and passes the rule body to it as a closure, with the storage
in the position of `ret`. See
[Results built in storage](#results-built-in-storage) for which rules have
`ret`.

Overloads that differ in value category are distinct rules: one whose parameter
is a `const T1 &`, and one whose parameter is a `T1 &&` and whose `return`
expression passes it on as an rvalue.

A destructor is a rule too, written as an explicit destructor call on its
parameter. It is needed for a type whose Rust `Drop` does not do the work.

## Results built in storage

An object of class type is not returned by the Rust body. The converter
allocates the storage of the result (the variable being initialized, a
temporary, the element of a container, ...) and the rule initializes it through
`ret`, a pointer to that storage: a `Ptr<T>` in the refcount model and a
`*mut T` in the unsafe model. This is what C++ does, and it is what lets a
constructor run user code, or store the address of the object, before the
object is used.

A rule has `ret` when its C++ side is one of:

- the construction of a library class that is a template specialization, or of
  one that C++ does not pass in registers;
- a call that returns such a class by value;
- a call whose rule declares a dependent type as the result, by value, e.g.,
  `T1` for a template parameter `T1` of the rule.

A result that initializes a variable is built in the storage of the variable,
and a result that is not the initializer of a variable is built in a temporary.

The rules of `ret`:

- `ret` is the first parameter ("`ret` must be the first parameter"), and `a0`
  is still the first C++ parameter.
- A rule with `ret` has no return type ("a rule with `ret` returns ()").
- The body writes the object with `ret.write(value)`, or passes `ret` on to a
  function that constructs it, e.g., `Constructor::construct(ret, (a0, a1))`,
  or to one that constructs a field of it, through `field_ptr!`.
- Every use of `ret` is a fresh copy of the pointer, so the body may use it
  several times. `ret.clone()` is the same as `ret`.

Every other rule returns its result: scalars, pointers, references (see
[Returning references](#returning-references)), and classes that are none of
the above.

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

For an `int k`, the argument of a `const T1 &` parameter is
`(k.as_pointer()).bind_lvalue_const()` in the refcount model and
`(&mut k).bind_lvalue_const()` in the unsafe model. A prvalue `3` that binds to
a `T1 &&` parameter is
`((Rc::new(RefCell::new(3))).as_pointer()).bind_rvalue()` and
`(&mut (3)).bind_rvalue()`.

The two targets of a rule declare the same marker types: `LvalueRef`,
`RvalueRef` and `Const` are the names of both models.

A reference to an array is a marker of the array type: a parameter
`const T1 (&a0)[T2]` is `a0: LvalueRef<Const<Box<[T1]>>>` in the refcount
model.

A forwarding reference (`T3 &&a0` for a template parameter `T3` of the rule) is
the reference that its argument deduces: an lvalue argument is passed with
`bind_lvalue()` or `bind_lvalue_const()`, and an rvalue with `bind_rvalue()`.
One that the rule forwards to a constructor is passed differently, see
[Constructing from forwarded arguments](#constructing-from-forwarded-arguments).

What a body does with a marker:

| operation                        | refcount                         | unsafe                              |
| -------------------------------- | -------------------------------- | ----------------------------------- |
| pass it on to a shim function    | `a0`                             | the same                            |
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
code, such as the copy constructor of an element of a container, does so
without holding a borrow of the container. In the refcount model the object is
borrowed only inside `with` and `with_mut`.

### Parameters passed by value

A scalar or a pointer that C++ passes by value is taken by value: `a1: usize`
for a `size_t`, `a1: Ptr<i8>` for a `const char *`. So is a class that C++
passes in registers and that is not a template specialization.

Any other parameter that is passed by value is a _parameter object_: the object
that C++ initializes from the argument before the call and that the callee owns.
The rule takes a `ParameterObject<T>`, and the converter passes a pointer to the
initialized object with `.bind_parameter_object()`. This is the case when the
C++ side declares the parameter as:

- a dependent type by value: `T1`, or a member type of a class template that
  depends on the template parameters of the rule;
- a library class that is a template specialization, or a class that C++ does
  not pass in registers.

The parameter object is the rule's own: a body that modifies it does not change
the argument of the caller. The converter copy constructs an lvalue argument
into a temporary and binds the temporary. A prvalue argument is built directly
in the temporary.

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

The converter takes the object from the marker: through `.as_pointer()` in the
refcount model, and by dereferencing `.as_ptr()` in the unsafe model. A result
that is the argument of another rule is bound again: in a chain of calls on the
same object, the marker that the inner rule returns is the `a0` of the outer
one.

In the refcount model, a body copies what its pointer parameters point to
before it borrows the object with `with_mut`: a pointer argument may point into
the same object.

A reference that initializes a C++ reference variable stays a marker: an
`int &r` is declared as `r: LvalueRef<i32>` in both models.

## Operators

Write the operator in its natural syntax (`return a0[a1];`, `return a0 == a1;`,
`return a0 = a1;`), or with an explicit `operator` call
(`return a0.operator[](a1);`).

The rule matches the uses that resolve to the same operator function as the
rule's expression does. The other spellings in use:

- Pre and post increment are `++a0` and `a0++`.
- A conversion operator is called explicitly: `a0.operator T1 &()` matches the
  conversion of the class of `a0` to a reference.
- A dependent member template needs the `template` keyword before its name.

A public field of a library class needs no rule: the class is mapped to a shim
struct with fields of the same names.

## Callable arguments

A callable parameter is a template parameter of the rule, taken by value as in
the library, so it is a parameter object. The target states what the callable
must accept with a requirement bound, e.g.,
`T2: BinaryPredicate<LvalueRef<T3>, LvalueRef<T3>>`, and the shim calls it
through the trait that the bound is made of, with a reference to the callable
and the tuple of its arguments.

The converter passes a lambda or a function as an `FnPtr` in the refcount
model, e.g., a
`FnPtr::<fn(LvalueRef<Const<i32>>, LvalueRef<Const<i32>>) -> bool>::new(...)`
for one that takes two `const int &` and returns `bool`. In the unsafe model a
function is passed as
`Some(f as unsafe fn(LvalueRef<Const<i32>>, LvalueRef<Const<i32>>) -> bool)`.
Both are bound with `.bind_parameter_object()`.

A generic that the C++ side does not declare and that is an argument of a bound
whose trait name ends with `Iterator` (e.g., `T1: CppRandomAccessIterator<T3>`)
is bound to the `value_type` of that iterator, so `T3` above may be the element
type of an iterator parameter of type `T1`.

## Iterators

Iterator types are not mapped per container: one type rule for each iterator
category maps every iterator of the category to a shim type. Such a rule is an
alias template whose parameter is the iterator type itself, constrained on the
iterator category of that type with a defaulted template parameter that fails
to substitute for the other categories. Only the template parameters named
`T<n>` have a Rust generic: the parameter that is the type being matched has
another name, and a `T1` with a default argument computes the element type from
it.

The operations are written once for every iterator too. Such a rule is a
template whose parameter `T1` is the iterator type, with the same kind of
constraint, and its target bounds `T1` by the requirement trait of the category
(e.g., `T1: CppIterator<T2>`).

A template rule like these, whose pattern names no class, is keyed on "any
class". It is loaded when the program uses an iterator class, it is a candidate
for every such operation on a class, and the constraint decides whether it
applies.

Dependent member types are named with `typename`, in the alias of a type rule
as anywhere else.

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
the requirements of the type (see [Requirements](#requirements)).

When the program leaves trailing template arguments at their defaults, the
converter leaves the corresponding trailing generics out of the Rust type, so
the Rust type must declare the same defaults.

A type rule whose return type is one of its generics maps the C++ type to
whatever that template argument maps to.

A member type that is a reference maps to the marker, e.g.,
`LvalueRef<Const<T1>>` for a reference to a const `T1`. A pointer to a mapped
type may be a rule of its own, with an alias of its own.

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
constructor instead of the variable. The target returns the marker of the
reference, an `LvalueRef<Const<T>>` that is bound to the Rust object, and the
converter reads through it where the program uses the value.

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

A function that forwards its arguments to a constructor takes them as a pack on
the C++ side, which must be the last parameter and which the `return`
expression forwards. The Rust side takes the pack as a single value of a
generic type, which a trait constructs the object from: the parameter is
`a0: T2`, with a bound such as `T1: ConstructibleFrom<T2, OrphanRuleMarker>` on
the type that is constructed. A target file that names the marker has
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
`rules/requirements/concepts.rs`). For example, an `int` constructed from `8`
is passed as `8`. With
`struct Pt { int x, y; Pt(int x, int y) : x(x), y(y) {} };`, a `Pt` constructed
from `1` and `2` is passed, in the unsafe model, as

```rust
{
    let mut __v: Pt = ZeroInitialization::zero_init();
    Pt::constructor_1(&raw mut __v, 1, 2);
    __v
}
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
when its generic is an argument of a bound: the parameter is `a0: T3`, with a
bound such as `T1: ConstructibleFrom<T3, OrphanRuleMarker>`, and the body
passes it to `T1::construct_from` together with a pointer to the storage of
what is constructed, e.g., a field of the result.

A call `T1::method(...)` on a generic of the rule, such as
`T1::construct_from(...)`, is emitted as a qualified call on the translated
type (`<i32 as ConstructibleFrom<_, _>>::construct_from(...)`), through the
trait of the rule's bounds that has the method.

Rules don't need to do anything for either form of the forwarded arguments, but
should pass them on as they are.

## Rules that differ by C++ standard

A rule in `src.cpp` is used for every standard. A rule that exists, or has a
different signature or meaning, only from or until some standard goes into a
file whose name states the range: `src_cxx<N>.cpp` is parsed as C++N and used
for C++N and later, `src_until_cxx<M>.cpp` is used for standards before C++M,
and `src_cxx<N>_until_cxx<M>.cpp` combines both. Rule names stay unique across
all the files of the directory, and the target files are not split.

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
  substitutes `T<digit>` in the target, so a rule has at most 9. A template
  parameter with another name, or without a name, such as the defaulted
  parameter of a constraint, has no Rust generic.
- A non-type template parameter is a `const Tn: usize` generic on the Rust side
  and is used as a value: the body is emitted with the value of the template
  argument for it.
- A template parameter that the program gives explicitly comes first, before
  the ones that clang deduces from the arguments.
- A template parameter with a default argument computes a type for the target:
  a `T2` that defaults to a member type of a trait of `T1` makes that type
  available as `T2`.
- Every generic that the body, the parameter types or the return type of the
  target use must be declared by the C++ rule, or be an argument of a bound on
  another generic. Anything else is a fatal error when the rule is used
  ("generic T3 used by the target but missing from src"). A generic that only
  the Rust side declares, and that is an argument of a bound whose trait name
  ends with `Iterator`, is the element type of that iterator, see
  [Callable arguments](#callable-arguments).
- The Rust generics of an expression rule are numbered from `T1` without gaps;
  the rule-preprocessor checks this ("generics: not consecutive"). Trailing
  template parameters that the target does not use are left out. Type rules are
  not checked.

## Requirements

A C++ template states what it requires of its arguments, e.g., that a type is
_Cpp17LessThanComparable_, or _Cpp17CopyInsertable_ into a container. A rule
states the same thing with the bounds of its target, and three pieces with the
same name make it work.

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

**3. The bound** in a rule target names the trait
(`fn fN<T1: LessThanComparable>(...)`), and the body, or the shim function that
it calls, uses the methods of the trait (`LessThanComparable::is_less(a, b)`).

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
  program builds a default value of the type, so a class template is usable
  with an argument that has no default constructor.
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
`Unsafe` (`LessThanComparableUnsafe`, `LvalueRefUnsafe`,
`ParameterObjectUnsafe`) or, for a function, `_unsafe`
(`cpp2rust_errno_unsafe`), and `libcc2rs::unsafe_model` re-exports it under the
plain name (`pub use crate::LessThanComparableUnsafe as LessThanComparable;`).
This list of re-exports is written by hand in `libcc2rs/src/lib.rs`, outside
`rules/`: an `XUnsafe` item needs a line there before unsafe targets can name
it `X`. An item that both models share is re-exported as it is.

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
the type of the refcount model in `shim_refcount.rs`, and its `Unsafe` twin in
`shim_unsafe.rs`.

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

A shim may also be a helper function or trait with no C++ counterpart.
