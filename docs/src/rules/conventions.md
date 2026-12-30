# Conventions

Many of these conventions are enforced by the tools that read the rules, and
violating them fails the build or the translation; the notes below call out the
ones that are not checked.

## Naming

| Element               | C++ side                                            | Rust side                                           |
| --------------------- | --------------------------------------------------- | --------------------------------------------------- |
| Expression rule       | `f1`, `f2`, ... (function, or variable if variadic) | `fn` of the same name                               |
| Type rule             | `t1`, `t2`, ... via `using`/`typedef`               | `fn tN() -> RustType` with no arguments             |
| Parameters            | free-form (`o`, `it`, `key`, `dst`, `n`, ...)       | must be `a0`, `a1`, ... consecutive from 0          |
| Result storage        |                                                     | optional first parameter `ret`                      |
| Generics              | `T1`, `T2`, ... (type and non-type params)          | `T1`, `T2`, ... consecutive from 1                  |
| C variadic arguments  | `int (*f1)(int, int, ...) = fcntl;`                 | trailing `va: Box<[VaArg]>`, or `...` if `extern`   |
| Forwarded pack        | `typename... T3`, `T3 &&...a1`, last parameter      | trailing parameter of a generic type, `a1: T3`      |
| Locals in Rust bodies |                                                     | double-underscore prefix: `__v`, `__fd`, `__e`, ... |

Notes:

- Every top-level declaration of a source file must be named `f<digits>` or
  `t<digits>`; anything else is rejected ("is not a rule"), except
  `namespace cpp2rust_requirements` and `namespace cpp2rust_concepts`. So a
  source file has no helper structs, variables or functions.
- Rule numbering is per rule directory, and gaps are allowed. Names must be
  unique across all the `src*` files of the directory, since they share the
  target files. This is not checked.
- On the Rust side, every function whose name starts with `f` is taken as an
  expression rule and every one whose name starts with `t` as a type rule,
  nested functions included. Name helpers differently.
- On the C++ side parameter names are free, but the _order_ defines the indices:
  the first parameter is `a0` on the Rust side, the second is `a1`, and so on.
  The receiver of a method rule is always the first parameter, hence `a0`. A
  misnamed or skipped parameter is rejected by the rule-preprocessor, because
  the converter substitutes arguments by these names:

  ```text
  Rule <file>:f4 params: invalid name 'path', expected a0, a1, a2, ...
  Rule <file>:f4 params: not consecutive. Got: ["a0", "a2"]
  ```

- `T1` in the Rust target means "whatever `T1` was deduced as in the C++
  pattern". Consecutive numbering of the Rust generics is checked for expression
  rules only. A generic that the Rust side of an expression rule uses must be a
  template parameter of the C++ side, unless it is a type argument of a bound
  on another generic, such as the element type of an iterator; otherwise the
  translation of a program that loads the rule stops:

  ```text
  <dir>::<name>: generic T3 used by the target but missing from src
  LLVM ERROR: Absent generic from src
  ```

- A parameter of type `Box<[VaArg]>` must be named `va`
  ("variadic argument parameter must be named `va`").
- Locals introduced inside Rust rule bodies use a `__` prefix. This is not
  checked by the build, but it is needed: rule bodies are spliced inline into
  the generated code, so an unprefixed local could collide with a variable name
  from the translated program.

## Function qualifiers

The rule-preprocessor checks where a rule is `unsafe`:

- A rule is `unsafe fn` if, and only if, its body does an unsafe operation: a
  call of an unsafe function or method, a dereference of a raw pointer, an
  access to a field of a union or to a mutable or foreign static, inline
  assembly, or a macro that expands to an `unsafe` block.

  ```text
  f4 (<file>): the rule does an unsafe operation, so it must be unsafe
  f4 (<file>): the rule does no unsafe operation, so it must not be unsafe
  ```

- A rule must not have `unsafe` blocks of its own:

  ```text
  f4 (<file>): rules must not have unsafe blocks; mark the rule unsafe instead
  ```

- The rules that the refcount model uses are safe: those in `tgt_refcount.rs`,
  and those in `tgt_unsafe.rs` that it has no version of
  ("the refcount model uses this rule, so it must not be unsafe"). A rule whose
  unsafe translation needs `unsafe` therefore has a refcount version.

These checks apply to type rules too: `rules/select` has
`unsafe fn t1() -> ::libc::fd_set` in `tgt_unsafe.rs`, whose initializer calls
`std::mem::zeroed`, and a safe `t1` in `tgt_refcount.rs`.

A rule declared in an `unsafe extern "C"` block has no body, see
[Passthrough rules](./writing-rules.md#passthrough-rules). Any other expression
rule needs a non-empty body ("body must not be empty").

## Parameter types

How the converter passes an argument follows from the C++ declaration of the
rule alone, so the Rust parameter must have the type that this way of passing
produces. This is not checked when the rules are built: a mismatch shows up as
a type error in the translated program.

| C++ parameter of the rule                                 | What the converter passes       | Rust parameter type   |
| --------------------------------------------------------- | ------------------------------- | --------------------- |
| `T &`                                                     | `(arg).bind_lvalue()`           | `LvalueRef<T>`        |
| `const T &`                                               | `(arg).bind_lvalue_const()`     | `LvalueRef<Const<T>>` |
| `T &&`                                                    | `(arg).bind_rvalue()`           | `RvalueRef<T>`        |
| `const T &&`                                              | `(arg).bind_rvalue_const()`     | `RvalueRef<Const<T>>` |
| by value, of a type that depends on a template parameter  | `(arg).bind_parameter_object()` | `ParameterObject<T>`  |
| by value, of a class that is passed in memory (see below) | `(arg).bind_parameter_object()` | `ParameterObject<T>`  |
| any other by value (number, pointer, enum, ...)           | `(arg)`                         | the type of the value |

Notes:

- A reference to a function, to a `va_list` or to an abstract class of the
  input program is not passed as a reference marker.
- A forwarding reference (`T1 &&a0` with `T1` a template parameter of the rule)
  is passed as the reference that its argument deduces: an lvalue binds with
  `bind_lvalue` or `bind_lvalue_const`, anything else with `bind_rvalue` or
  `bind_rvalue_const`.
- A class is passed in memory if it is an instantiation of a library class
  template, or if C++ does not pass it in registers, e.g., because it has a
  copy constructor or a destructor that is not trivial. A type that depends on
  a template parameter and is neither a pointer nor a reference is passed the
  same way, whatever it is instantiated with.
  `std::bit_ceil(5u)` uses `template <typename T1> T1 f2(T1 x)` and is
  translated, in the refcount model, to:

  ```rust
  object!(c, (u32), |c| (c.clone()).write(
      ((Rc::new(RefCell::new(5_u32))).as_pointer())
          .bind_parameter_object()
          .read()
          .next_power_of_two()
  ));
  ```

- A parameter that forwards its argument to a requirement is of the generic
  type itself (`a0: T3`), see
  [Constructing from forwarded arguments](./writing-rules.md#constructing-from-forwarded-arguments).

The special parameters:

- `ret`, if present, is the first parameter ("`ret` must be the first
  parameter"), and the rule then returns nothing ("a rule with `ret` returns
  ()"). It is a `*mut T` in the unsafe model and a `Ptr<T>` in the refcount
  model. A rule has it if, and only if, C++ builds the result of the pattern in
  storage of the caller: the pattern constructs, or returns by value, an object
  of a library class that is passed in memory, or the declared return type of
  the rule depends on a template parameter and is neither a pointer nor a
  reference. See
  [Constructors](./writing-rules.md#constructors).
- `va` is typed `Box<[VaArg]>` and stands for the arguments after the named
  ones. See [Variadic functions](./writing-rules.md#variadic-functions).

## C++ pattern shape

- An `fN` function body must be exactly one `return` statement. The indexer
  rejects anything else. A function returning `void` still writes
  `return o.push_back(value);`.
- A rule is one declaration that must parse on its own inside the translated
  program, where the includes of the source file are not repeated. It may use
  the entities of the header it is about, and those of `<new>`,
  `<type_traits>` and `<utility>` (and `<compare>` from C++20 on).
- The indexer must be able to tell what the rule is about: the entity that the
  returned expression or the alias names, or else the class of a parameter. A
  template for which neither works is offered to every translation unit that
  uses an iterator class. A non-template rule for which neither works is
  rejected ("cannot derive the key of rule").
- `return` statements are not allowed inside Rust rule bodies; write the result
  as a tail expression instead. This is not checked: the body is spliced into
  the function that uses the rule, which the `return` would leave.
- A type rule's Rust body is a single expression.
- Exercise exactly one construct per rule. If an API has several overloads,
  write one rule per overload (including separate rules for `const T &` versus
  `T &&` parameters).
- Two rules must not match the same use equally well: that is a fatal error
  when the program is translated
  ("use matches several rules, none more specialized", and
  "type matches several rules, none more specialized" for type rules). A more
  specialized rule next to a general one is fine (`rules/vector` has rules for
  `std::vector<bool>` next to those for `std::vector<T1, T2>`). In particular,
  a rule of `src.c` also applies to C++ input, so it needs
  `#ifndef __cplusplus` when `src.cpp` has a rule for the same function.

## Argument uses

Every occurrence of an `aN` parameter in a rule body is a hole that the
converter fills with the translated argument, and every occurrence of a `TN`
generic one that it fills with the translated template argument. A body may
therefore name an argument several times, or not at all:

- An argument whose evaluation the body would repeat, skip, or reorder in a way
  that the program could observe (for example, it has side effects or creates a
  temporary) is bound to a variable before the body, and the body uses the
  variable. A use inside a closure, a loop, or a branch counts as other than
  once.
- `ret` is filled with a pointer to the storage of the result, each time
  afresh. `ret.clone()` is the same as `ret`.

For example, `__builtin_mul_overflow(a, next(), r)` in a C program with the
unsafe rule `builtin/f12`, whose body is
`let (val, ovf) = a0.overflowing_mul(a1); *a2 = val; ovf`, becomes:

```rust
let mut o: bool = {
    let (val, ovf) = (a).overflowing_mul((next_1()));
    *(r) = val;
    ovf
};
```

See [Rule Rewriting](./rewriting.md) for how a body is expanded.

## Type checking

All `tgt_*.rs` files are compiled as part of the `rules` crate, so a rule body
that does not type-check breaks the build. The crates a target may name are
`libcc2rs`, `libcc2rs_macros`, `libc`, `nix`, `jiff` and `xattr`. This list is
hardcoded in the rule-preprocessor (`rule-preprocessor/src/semantic.rs`), and
`rules/Cargo.toml` lists the dependencies of the crate, so a crate that is added
needs a change in both.

The shim files and `rules/requirements/*.rs` are not part of the `rules` crate:
they are modules of `libcc2rs`. Targets name their items `libcc2rs::Name`, and
the files themselves name the rest of the runtime `crate::Name`. See
[Shims](./format.md#shims).
