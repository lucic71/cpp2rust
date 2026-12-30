# Conventions

Most of these conventions are enforced by the tools that read the rules, and
violating them fails the build or the translation; the notes below call out the
ones that are not checked.

## Naming

| Element               | C++ side                                           | Rust side                                           |
| --------------------- | -------------------------------------------------- | --------------------------------------------------- |
| Expression rule       | `f1`, `f2`, ... (function, or variable if variadic) | `fn` of the same name                               |
| Type rule             | `t1`, `t2`, ... via `using`/`typedef`              | `fn tN() -> RustType` with no arguments             |
| Parameters            | free-form (`o`, `it`, `key`, `dst`, `n`, ...)      | must be `a0`, `a1`, ... consecutive from 0          |
| Result storage        |                                                    | optional first parameter `ret`                      |
| Generics              | `T1`, `T2`, ... (type and non-type params)         | `T1`, `T2`, ... consecutive from 1, at most `T9`    |
| C variadic arguments  | `int (*f1)(int, int, ...) = fcntl;`                | trailing `va: Box<[VaArg]>`                         |
| Forwarded pack        | `typename... T2`, `T2 &&...a1`, last parameter     | trailing parameter of a generic type                |
| Locals in Rust bodies |                                                    | double-underscore prefix: `__v`, `__fd`, `__e`, ... |

Notes:

- Every top-level declaration of a source file must be named `f<digits>` or
  `t<digits>`; anything else is rejected ("is not a rule"), except
  `namespace cpp2rust_requirements` and `namespace cpp2rust_concepts`. So a
  source file has no helper structs, variables or functions.
- Rule numbering is per rule directory, and gaps are allowed. Names must be
  unique across all the `src*` files of the directory, since they share the
  target files. The indexer does not check this.
- On the Rust side, every function whose name starts with `f` is taken as an
  expression rule and every one whose name starts with `t` as a type rule,
  nested functions included. Name helpers differently.
- On the C++ side parameter names are free, but the _order_ defines the indices:
  the first parameter is `a0` on the Rust side, the second is `a1`, and so on.
  The receiver of a method rule is always the first parameter, hence `a0`. A
  misnamed or skipped parameter is rejected by the rule-preprocessor, because
  the converter substitutes arguments by these names.
- `T1` in the Rust target means "whatever `T1` was deduced as in the C++
  pattern". Consecutive numbering of the Rust generics is checked for expression
  rules only.
- Locals introduced inside Rust rule bodies use a `__` prefix. This is not
  checked by the build, but it is needed: rule bodies are spliced inline into
  the generated code, so an unprefixed local could collide with a variable name
  from the translated program.

## Function qualifiers

- A rule is `unsafe fn` if, and only if, its body does an unsafe operation. It
  must not have `unsafe` blocks.
- The rules that the refcount model uses are safe: those in `tgt_refcount.rs`,
  and those in `tgt_unsafe.rs` that it has no version of.
- An expression rule that is the same in both models is written only in
  `tgt_unsafe.rs`: the refcount model takes from there every rule that
  `tgt_refcount.rs` does not have, and a rule repeated token for token is
  rejected ("remove ..., which the refcount model takes from ...").
- A rule declared in an `unsafe extern "C"` block has no body, see
  [Passthrough rules](./writing-rules.md#passthrough-rules). Any other rule
  needs a non-empty body.

## Parameter types

A parameter takes a C++ reference as
[Taking references](./writing-rules.md#taking-references) says. The
rule-preprocessor compares what the body does with the parameter to its type,
and rejects:

- a `&` or `&mut` if C++ passes the parameter by value;
- a `&mut` that is only read, or that is to a const object, except in the unsafe
  model, where the pointers that a const `std::unique_ptr` gives are mutable;
- a pointer or a reference marker whose address is not needed, because the body
  only accesses the object, or passes it to functions that take any
  `ObjectAccess`;
- a pointer that is only returned where C++ returns a reference: the rule must
  take and return a Rust reference;
- a value that is not moved, unless it is `Copy`;
- a type of the form `impl Trait`.

A C++ class that maps to a pointer, e.g., `std::reference_wrapper`, is a value.

The special parameters:

- `ret`, if present, is the first parameter, is a `&mut T`, a `Ptr<T>` or a
  `*mut T`, and the rule then returns nothing. It is a `&mut T` if, and only if,
  the rule does not need the address of the result. See
  [Constructors](./writing-rules.md#constructors).
- `va` is the last parameter, typed `Box<[VaArg]>`. See
  [Variadic functions](./writing-rules.md#variadic-functions).

## C++ pattern shape

- An `fN` function body must be exactly one `return` statement. The indexer
  rejects anything else. A function returning `void` still writes
  `return o.push_back(value);`.
- A rule is one declaration that must parse on its own inside the translated
  program, where the includes of the source file are not repeated. It may use
  the entities of the header it is about, and `<type_traits>` and `<utility>`.
- The indexer must be able to tell what the rule is about: the entity that the
  returned expression or the alias names, or else the class of a parameter. A
  template for which neither works is tried on every class. A non-template rule
  for which neither works is rejected ("cannot derive the key of rule").
- `return` statements are not allowed inside Rust rule bodies; write the result
  as a tail expression instead.
- A type rule's Rust body is a single expression.
- Exercise exactly one construct per rule. If an API has several overloads,
  write one rule per overload (including separate rules for `const T &` versus
  `T &&` parameters).
- Two rules must not match the same use equally well: that is a fatal error
  when the program is translated. A more specialized rule next to a general one
  is fine (`rules/vector` has rules for `std::vector<bool>` next to those for
  `std::vector<T1, T2>`).

## Argument accesses

Every use of an `aN` parameter in a rule body is classified by the
rule-preprocessor, and the checks of [Parameter types](#parameter-types) follow
from it:

- _borrow_: the parameter is only read, e.g., `a0.len()`, or a pointer's `read`
  and `with...` methods;
- _borrow_mut_: it is modified, e.g., `a0.push(x)`, `*a0 = x`, or a pointer's
  `write...` and `with_mut...` methods;
- _move_: a parameter that is not `Copy` is used by value;
- _take_: the object is moved out and left in its moved-from state, with
  `libcc2rs::move_constructed(&mut aN)` (`move_constructed_unsafe` in the unsafe
  model).

`&mut *a0` counts as a use of `a0` itself.

## Type checking

All `tgt_*.rs` files are compiled as part of the `rules` crate, so a rule body
that does not type-check breaks the build. The crates a target may name are
`libcc2rs`, `libcc2rs_macros`, `libc`, `nix`, `jiff` and `xattr`. This list is
hardcoded in the rule-preprocessor (`rule-preprocessor/src/semantic.rs`), and
`rules/Cargo.toml` lists the dependencies of the crate, so a new crate needs a
change in both.

`shim_refcount.rs` files and `rules/requirements/*.rs` are not part of the `rules` crate:
they are modules of `libcc2rs`. Targets name their items `libcc2rs::Name`, and
the files themselves name the rest of the runtime `crate::Name`. See
[The two models](./writing-rules.md#the-two-models).
