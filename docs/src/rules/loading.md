# Loading and Matching

This page describes how the converter finds the rules that a translation unit
needs and makes them available for matching. The two pages that follow describe
[how a rule is matched](./matching.md) and
[how its target is emitted](./rewriting.md).

The short version: the C++ source of every rule that the translation unit may
use is appended to the translation unit as C++ text and compiled by Clang
together with it. Matching then compares Clang declarations, never strings. A
rule that does not compile against the user's code and flags is a fatal error.

## What the converter reads

The build produces two things from `rules/` (see
[The Rule Preprocessors](./preprocessors.md)), and the converter binary has
their paths compiled in:

- The rules index, `<build>/rules_index/c.json` and
  `<build>/rules_index/cpp.json`: the C++ text of every source rule and of every
  requirement, grouped by key.
- The Rules IR, `<build>/rules/<dir>/ir_unsafe.json` and
  `<build>/rules/<dir>/ir_refcount.json`: the preprocessed Rust target of every
  rule, keyed by rule name (`f12`, `t5`).

`cpp2rust` also accepts `--rules <dir>`. If the flag is omitted it tries
`./rules` and then `<executable dir>/../rules`, accepts the first candidate that
contains (recursively) a directory with `ir_unsafe.json` or `ir_refcount.json`,
and prints `Using rules directory: ...`. The converter does not read rules from
that directory: both the index and the IR are read from the build directory the
binary was compiled in.

A missing or malformed index file is fatal (`cannot read the rule index`,
`cannot parse the rule index`).

## The rules index

`c.json` is used for C translation units and `cpp.json` for C++ ones. Each is
one JSON object:

```json
{
  "common": "",
  "rules": {
    "std/vector/push_back": [
      {
        "dir": "vector",
        "name": "f80",
        "requires": ["std/vector"],
        "since": 11,
        "text": "template <typename T1, typename T2 = std::allocator<T1>>\nvoid f80(std::vector<T1, T2> &o, const T1 &value) {\n  return o.push_back(value);\n}\n"
      }
    ],
    "size_t": [
      { "dir": "cstddef", "name": "t2", "since": 11, "text": "typedef size_t t2;\n" }
    ]
  },
  "requirements": {
    "Addition": [
      {
        "namespace": "cpp2rust_requirements",
        "since": 11,
        "text": "namespace Addition {\n...}\n",
        "uses": []
      }
    ]
  }
}
```

- `rules` maps a key (see below) to the rules stored under it. `text` is the
  source text of the one declaration, without the `#include` lines of its file.
  `dir` is the rule directory and `name` the rule name.
- `since` and `until` come from the file name of the source: `src.cpp` is
  `since: 11`, `src_cxx20.cpp` is `since: 20`, `src_until_cxx20.cpp` is
  `since: 11, until: 20`, `src_cxx17_until_cxx20.cpp` is both. C rules
  (`src.c`) have neither.
- `requires` lists the keys of the classes that the signature of the rule
  mentions.
- `requirements` (only in `cpp.json`) maps a trait name to the C++ text of its
  requirement, one entry per file that declares it. `namespace` is
  `cpp2rust_requirements` or `cpp2rust_concepts`, `uses` lists the other
  requirements that the text refers to. Requirement files are `since: 11`
  unless their name ends in `-cxxNN`.
- `common` holds `#include` lines for the headers in `rules/common/*.h`, if
  that directory exists.

## Keys

A key is a coarse, purely textual name: scopes joined with `/`, inline and
anonymous namespaces dropped, template arguments dropped. It only decides
which rules are loaded. It takes no part in matching.

| C++ entity | Key |
| --- | --- |
| free function or variable `std::max` | `std/max` |
| member `std::vector<T>::push_back` | `std/vector/push_back` |
| constructor of `std::vector<T>` | `std/vector/vector` |
| conversion function of `std::string` | `std/basic_string/operator` |
| class or enum `std::vector<T>` | `std/vector` |
| typedef `size_t`, `uint8_t` | `size_t`, `uint8_t` |
| builtin type | its C spelling, `int`, `unsigned long` |
| macro that expands to an integer literal | the macro name, `EAGAIN` |
| any class template (rules for a bare `T`) | `*` |

Notes:

- A class is named after its template, never after a specialization, and an
  unnamed struct after its typedef.
- A typedef that names a class or an enum has the key of that class or enum.
- Functions and variables that the user's code defines have no key: rules
  never apply to them.

### Keys of a translation unit

The converter walks the whole translation unit, template instantiations and
implicit code included, skipping the bodies of declarations in system headers,
and collects:

- for every expression, the key of what it refers to: the callee of a call,
  the member of a member access (the member found by name lookup, so a member
  brought in by `using` is keyed by the class that names it), the constructor of
  a construction or of a braced initialization of a library class, the referenced
  declaration, the macro of a literal. Explicit casts and unary operators are
  looked through.
- for every member access and every call of a member operator on a library
  class, `<class>/<member>` for the class of the object, as written.
- for every type that appears (types of expressions and declarations, written
  types, underlying types of typedefs and enums), the key of the type, and then
  recursively of what it is made of: the typedef it is spelled with and the class
  that owns that typedef, its desugared form, pointee, element, return and
  parameter types, template arguments.
- for every library class, the keys of its constructors, destructor and copy and
  move assignment operators.
- `std/iterator_traits` and the five member types of
  `std::iterator_traits<T>`, for every class `T` for which
  `std::iterator_traits<T>` declares `iterator_category`.

So mentioning `std::vector<int>` anywhere loads every rule stored under
`std/vector`, including its type rules, and every constructor rule.

### Key of a rule

The indexer derives the key of a source rule from its declaration:

- A type rule (`typedef` or `using`): the typedef that the pattern is spelled
  with, if any (`typedef size_t t2;` is keyed `size_t`); else the key of the
  type; else, for a dependent pattern, the class of the pattern
  (`typename std::vector<T1, T2>::size_type` is keyed `std/vector`).
- An expression rule: the key of the expression it returns, or that it is
  initialized with. `return o.push_back(value);` on a `std::vector<T1, T2> &`
  is keyed `std/vector/push_back`, `return std::max(a, b);` is keyed `std/max`,
  `int (*f1)(int, int, ...) = fcntl;` is keyed `fcntl`.
- If that gives nothing (an operator on dependent operands such as
  `return a0 != a1;`), the class of the first parameter that has one:
  `std/vector` for the comparison of two vectors.
- If that gives nothing either and the rule is a template, the key is `*`.
  Such rules are always candidates, and get `requires: ["std/iterator_traits"]`.
- Otherwise the indexer fails with `cannot derive the key of rule`.

## Selecting and appending the rules

The converter appends `#pragma cpp2rust_rules` to every input file. When Clang
reaches the pragma, the whole translation unit has been parsed. The pragma
handler then:

1. Collects the keys of the translation unit.
2. For every key, and for `*`, takes the index entries stored under it and
   keeps those that
   - are in the standard of the translation unit: `since <= N` and, if `until`
     is present, `N < until`, where `N` is 11, 14, 17, 20, 23 or 26. C rules
     are not filtered.
   - have all of their `requires` keys among the keys of the translation unit.
     This is what guarantees that the classes a rule names are declared.
   - were not loaded already.
3. For a C++ rule, reads the `bounds` of its target in the Rules IR (the
   refcount target if the model is refcount and one exists, else the unsafe
   one), and loads the requirement of every trait named there, and of every
   trait those requirements use. A trait with no requirement in the index is
   skipped silently. Requirements are filtered by standard like rules.
4. Wraps everything as C++ text and makes Clang parse it as if it were included
   at the pragma, as a system header.

The text is, in this order: `#include <type_traits>`, `#include <utility>` and,
from C++20, `#include <compare>`; the `common` text inside
`namespace cpp2rust_rules`; the requirements; the rules. The includes and the
common text are emitted once.

A C++ rule is wrapped in two namespaces, the inner one named after its rule
directory:

```cpp
namespace cpp2rust_rules {
namespace cpp2rust_rules_vector {
template <typename T1, typename T2 = std::allocator<T1>>
void f80(std::vector<T1, T2> &o, const T1 &value) {
  return o.push_back(value);
}
}
}
```

A requirement is wrapped in the namespace that its index entry names:

```cpp
namespace cpp2rust_requirements {
namespace ConversionFunction {
template <class Self, class To>
auto convert(Self &&from)
    -> decltype(void(static_cast<To>(static_cast<Self &&>(from)))) {
  To t(static_cast<Self &&>(from));
}
}
}
```

C has no namespaces, so a C rule is renamed with a macro instead:

```c
#define f7 cpp2rust_rules_errno_f7
int f7(void) { return EAGAIN; }
#undef f7
```

### Rounds

In C++ the appended text itself ends with `#pragma cpp2rust_rules`, so the
handler runs again once the rules are parsed. Each further round:

1. collects keys again, now including those of the requirement functions that
   were instantiated (below), whose bodies use more library entities;
2. registers all rules parsed so far, so that they can be matched;
3. instantiates the requirements of the rules that the code uses;
4. loads the rules and requirements of the new keys.

The rounds stop when nothing new is loaded and nothing new is instantiated. C
translation units get a single round and no requirements.

### Consequences for rule authors

- A rule is compiled only when its key and its `requires` keys occur in the
  translation unit. The `#include` lines of `src.cpp` matter to the indexer
  only; at translation time the declarations must come from the headers that
  the user's code includes.
- Rule text is compiled with the user's flags and standard. A rule that uses
  something that only some standards have must live in a `src_cxxNN.cpp` or
  `src_until_cxxNN.cpp` file. For example `a != b` on two vectors is matched by
  `f127` (`src_until_cxx20.cpp`) under `-std=c++17` and by `f132`
  (`src_cxx20.cpp`) under `-std=c++20`, where `!=` is rewritten from `==`.
- After parsing, any Clang error in the translation unit or in the appended
  text is fatal:
  `the translation unit and its loaded rules do not compile`.
- Every declaration directly inside `cpp2rust_rules_<dir>` must be named `f`
  or `t` followed by digits, else `declaration is not a rule`. Helper
  declarations cannot be put next to rules; they belong in `rules/common/*.h`.

## Requirements

A requirement is the C++ side of a trait bound of a rule target: a namespace
named after the trait, inside `cpp2rust_requirements` or `cpp2rust_concepts`,
whose function templates spell out what C++ needs of the types. Requirements
live in `rules/requirements/*.cpp`; a `src*.cpp` file of a rule directory may
declare such namespaces too, next to its rules.

For every call, construction, rewritten comparison, default initialization of a
class, and every complete class type in the translation unit, the converter
looks up the rule that matches it (see [The Matching Engine](./matching.md))
and, for each bound `Self: Trait<Args>` of that rule whose trait has a loaded
requirement:

1. Turns `Self` and each argument into C++ types: `Tn` is the type bound to
   the generic at this use; `LvalueRef<X>`, `RvalueRef<X>` and `Const<X>`
   become `X &`, `X &&` and `const X`; a tuple contributes its elements; a
   projection `<X as Trait>::Name` is the alias template `Name` of the
   requirement `Trait` applied to `X`; associated type constraints
   (`ValueType = T1`) and `OrphanRuleMarker` are dropped. A generic bound to a
   parameter pack contributes each element, as an rvalue reference unless it is
   an lvalue reference. Any other shape (a concrete Rust type such as
   `usize`) has no C++ type: the bound is skipped if its `Self` is not a
   generic, and is a fatal error otherwise.
2. Instantiates every function template declared directly in the requirement
   namespace with those types as explicit template arguments. If deduction
   fails, the error is fatal: `the requirement is not met: Trait::fn<types>`.
3. Instantiates the function templates in namespaces nested in the requirement
   too, but a failure there only skips the function
   (`optional clause skipped: ...` in the verbose log).

A bound on `DefaultConstructible` of a type rule is only instantiated where a
default value of the type is built. Type bounds are skipped when the type has an
incomplete template argument.

When an instantiated requirement function calls a function of another
requirement, that one is instantiated in turn with the template arguments of the
call, and the bodies of instantiated functions are scanned for keys, which is
how the rules for the constructors and operators that a container needs of its
element type get loaded.

What is kept of an instantiation depends on where the function is declared:

| Declared in | If instantiation fails | Emitted as a trait method |
| --- | --- | --- |
| `cpp2rust_requirements::Trait` | fatal | yes |
| `cpp2rust_requirements::Trait::<any nested namespace>` | skipped | yes, if it instantiates |
| `cpp2rust_requirements::Trait::optional_clauses` | skipped | never |
| `cpp2rust_concepts::Trait` and below | as above | never |

Functions that are not emitted are instantiated only for their checks and for
the keys and further requirements that their bodies add.

### Emitted trait implementations

After the user's declarations, the converter emits one `impl` per recorded
instantiation of a `cpp2rust_requirements` trait whose `Self` type is a
user-defined class, struct or union (lambdas excluded). Instantiations for
library and builtin types emit nothing: the Rust side of the rules must already
implement the trait for the types that rules map them to. Example, unsafe
model:

```cpp
// rules/requirements/utility.requirements.cpp, inside cpp2rust_requirements
namespace LessThanComparable {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using Result =
    decltype(static_cast<L (*)()>(nullptr)() < static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
void less(L a, R b) {
  Result<Self, U, L, R> t = a < b;
}

namespace optional_clauses {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
void boolean_testable(L a, R b) {
  ConvertibleTo::convert<Result<Self, U, L, R>, bool>(a < b);
}
} // namespace optional_clauses
} // namespace LessThanComparable
```

```cpp
struct Bag { int n; };
bool operator<(const Bag &a, const Bag &b) { return a.n < b.n; }
... std::max(a, b) ...   // f17 has the bound T1: LessThanComparable
```

```rust
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Bag {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: *const Self = a;
                operator_lt_0(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
```

The contract between a requirement and the Rust trait of the same name:

- The trait is named after the requirement namespace. Its generic arguments are
  the template arguments of the first emitted function after `Self`, defaults
  included, in order; reference types are spelled as markers. Template
  arguments from a parameter pack onwards are grouped in one tuple.
- Each alias template of the requirement becomes an associated type of the same
  name, applied to the instantiation types. If it cannot be applied:
  `the requirement alias ... is not met`.
- Each emitted function becomes a method of the same name, with the C++
  parameter names. Reference parameters are markers. The body is the
  translation of the single statement of the function, which must be an
  expression, a `return`, or the declaration of one object. The object, or the
  returned value, is the result: it is written through a leading `__return`
  parameter when it is built in storage, as above, and returned otherwise. A
  function parameter pack is passed as one tuple parameter `__args`.
- `optional_clauses` functions (`boolean_testable` above) add no method.
- Two instantiations that give the same `impl` header are emitted once.

A rule whose source ends in a parameter pack forwards its remaining arguments
to a requirement (for example an `emplace` to `Constructor`). The instantiation
then remembers the calls that forward to it, and its `impl` is emitted only if
one of them was translated by passing the arguments on, in which case the trait
gets a last argument `OrphanRuleMarker` and the output declares
`pub struct OrphanRuleMarker;`. Such an `impl` is emitted for any `Self` type,
not only user-defined ones.

Other fatal errors in this step:
`a requirement bound has an argument with no C++ type: ...`,
`no requirement for the trait ...`,
`the requirement ... has no alias template ...`,
`the requirement ...::... is not met by ...`.

## Registering the rules

Rules are registered from the Clang declarations of the appended text, once per
round and once more before translation starts:

- C++: every declaration inside
  `cpp2rust_rules::cpp2rust_rules_<dir>`. A namespace inside `cpp2rust_rules`
  with another name is fatal
  (`rule namespace is not named after a rule dir`).
- C: every global named `cpp2rust_rules_<dir>_<name>`.

For each one the converter reads the target `<name>` from the Rules IR of
`<dir>`: `ir_unsafe.json`, replaced by the entry of `ir_refcount.json` when the
model is refcount and that file has one. So a rule that is the same in both
models needs a target only in `tgt_unsafe.rs`. A rule with no target at all
trips the assertion `rule has no target`.

Names starting with `f` are expression rules, the others type rules. Checks on
expression rules:

- Every generic `Tn` that the target mentions (in its body, parameter types,
  return type or `ret`) must be a template parameter of the source rule, or
  the type of a parameter (see
  [generics that only the target has](./matching.md#generics-that-only-the-target-has)),
  or an argument of a bound whose `Self` is a generic. Else:
  `generic Tn used by the target but missing from src`.
- In the refcount model, if the source returns a reference and the target
  returns a Rust reference, the body must end with the parameter it returns, or
  with a reference to an element of it (`a0`, `&mut a0[...]`). Else:
  `the ... target returns a reference to neither an argument nor an element of
  one; return a Ptr instead`.
- If the last parameter of the source is a parameter pack, the last parameter
  of the target stands for the pack and is dropped from the parameter list; its
  placeholder receives all the remaining arguments.

## Seeing what was loaded

`--verbose` logs, per round, `bounds of <dir>/<name>: <traits>` for every rule
loaded, `requirements loaded, c++NN: <traits>`,
`rules loaded for this translation unit:` followed by the exact text that was
appended, and one `requirement instantiated: Trait::fn<types>` line per
instantiation. If a rule does not fire, first check that it is in that text.
