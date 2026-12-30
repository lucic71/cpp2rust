# The Rule Preprocessors

Two build-time tools process the `rules/` tree:

- `cpp-rule-indexer` parses the C and C++ side (`src.c`, `src.cpp`,
  `src_*.cpp`, `rules/requirements/*.cpp`) and writes the rules index,
  `<build>/rules_index/c.json` and `<build>/rules_index/cpp.json`.
- `rule-preprocessor` compiles the Rust side (`tgt_unsafe.rs`,
  `tgt_refcount.rs`) of each rule directory into
  `<build>/rules/<dir>/ir_unsafe.json` and `<build>/rules/<dir>/ir_refcount.json`.

The index holds the source text of each C or C++ rule; the Rules IR holds the
Rust side, keyed by rule name. `cpp2rust` joins the two by rule directory and
rule name when it translates. Both formats are described in
[The Rules IR](./ir.md). The paths of the two output directories are compiled
into the `cpp2rust` binary.

## How the build drives them

CMake globs `rules/*` when it configures, so a new rule directory, a new source
file in one, or a new `shim_refcount.rs` needs no change to any build file. The steps,
in dependency order:

1. `libcc2rs` is built by cargo. Its `build.rs` generates a file that declares
   every `rules/<dir>/shim_refcount.rs` and every `rules/requirements/*.rs` as a module
   of the crate and re-exports it (see [Shims](./format.md#shims)). A compile
   error in a shim is thus an error of `libcc2rs`.
2. For every `rules/<dir>` that has `src.c`, `src.cpp` or a `src_*.cpp`,
   `cpp-rule-indexer --dir rules/<dir> -o <build>/rules_index/parts/<dir>.json`
   writes the part of the index of that directory. A directory without any of
   these files is skipped entirely, target files included.
3. `cpp-rule-indexer --requirements rules/requirements -o <build>/rules_index/parts/requirements.json`
   writes the part of the requirements.
4. `cpp-rule-indexer -o <build>/rules_index <parts...>` merges all the parts
   into `c.json` and `cpp.json`. This is the `index-cpp-rules` target.
5. The `rules` crate is built with the stable toolchain. This is what gates the
   build on every `tgt_*.rs` type-checking.
6. `rule-preprocessor` itself is built with the nightly toolchain.
7. For every rule directory of step 2 that has a `tgt_unsafe.rs` or a
   `tgt_refcount.rs`,
   `rule-preprocessor <build>/rules/<dir> rules/<dir> <build>/rules_index/parts/<dir>.json`
   writes the Rules IR of that directory. This is the `preprocess-rust-rules`
   target.

A change to a `shim_refcount.rs` or to a requirement `.rs` file rebuilds `libcc2rs`, the
`rules` crate, the preprocessor, and the Rules IR of every directory.

## cpp-rule-indexer

A clang tool (`cpp2rust/rule_preprocessing/cpp_rule_indexer.cpp`). It shares
with the converter the code that derives a key from a declaration, so that the
key of a rule and the key of a use in an input program are computed the same
way.

### Parsing

Rule sources are compiled with the fixed flag set that is also used to parse
input programs (see [Compat Shims](./compat.md)), plus:

- `-isystem <rule directory>`, so that a source can include the headers next to
  it;
- for `src.c` as C: nothing else, the language is C;
- for every file as C++, `src.c` included: `-xc++ -std=c++NN`, where `NN` is 11
  unless the file is named `src_cxxNN...` (see
  [Standard versions](./format.md#standard-versions));
- for requirement files: `-xc++ -std=c++NN -Wno-pragma-once-outside-header`.

There is no compilation database. A file that does not parse without errors
stops the build (`ERROR: cannot parse <file>`).

### What is a rule

In a rule source, the tool looks at each top-level declaration that is written
in the file itself, not in a header it includes, and that is not one of the
namespaces `cpp2rust_requirements` and `cpp2rust_concepts`:

1. Its name must be `f` or `t` followed by digits
   (`ERROR: declaration '<name>' in rule dir <dir> is not a rule`).
2. If it is a function or a function template, its body must be one `return`
   statement
   (`ERROR: body of rule '<name>' in rule dir <dir> is not a single return statement`).
3. A key is derived for it (see below). If none can be derived, the build stops
   (`ERROR: cannot derive the key of rule '<name>' in rule dir <dir>`).
4. Its source text, from the start of the declaration to its end, including a
   `template <...>` header and the closing `;`, is stored under the key.

The tool does not check that a name is used only once in a directory, nor that
the rule has a Rust side.

### Keys

A key is a path of names separated by `/`: the enclosing namespaces (inline and
anonymous ones left out), the enclosing classes and scoped enums, then the
name. Template arguments, parameter types, and return types are not part of it.
A key only decides which rules are [loaded](./loading.md) for a translation
unit; which loaded rule applies to a use is decided by
[the matching engine](./matching.md).

| Rule                                              | Key                                |
| ------------------------------------------------- | ---------------------------------- |
| `return unlink(pathname);`                        | `unlink`                           |
| `return std::make_pair(std::move(a0), a1);`       | `std/make_pair`                    |
| `return a0.push_back(a1);` on a `std::vector<T1>` | `std/vector/push_back`             |
| `return a0.first;` on a `std::pair<T1, T2>`       | `std/pair/first`                   |
| `return std::pair<T1, T2>(a0);`                   | `std/pair/pair` (a constructor)    |
| `return a0.template operator= <T3, T4>(a1);`      | `std/pair/operator=`               |
| a conversion operator of class `std::X`           | `std/X/operator`                   |
| `return O_CREAT;`, where `O_CREAT` is a macro     | `O_CREAT`                          |
| `int (*f1)(int, int, ...) = fcntl;`               | `fcntl`                            |
| `typedef size_t t2;`                              | `size_t`                           |
| `typedef unsigned long t150;`                     | `unsigned long`                    |
| `template <...> using t1 = std::pair<T1, T2>;`    | `std/pair`                         |
| `using t2 = typename std::array<T1, T2>::size_type;` | `std/array`                     |
| `using t1 = std::string;`                         | `std/string`                       |

For an expression rule the key comes from the returned expression, after
implicit nodes, explicit casts, and unary operators are stripped: the callee of
a call, the constructor of a construction, the member of a member access, the
declaration that a name refers to, or the name of the macro that an integer
literal is expanded from.

For a type rule the key is that of the typedef that the alias names, if it names
one; otherwise the name of the builtin type, or the key of the class or enum.
Pointers and references around a class template are ignored, and a member type
of a class template has the key of the class.

When the returned expression gives no key, which is the case for an operator
written in infix form on dependent types (`return dst = src;`,
`return a0 < a1;`), the key is that of the class of the first parameter that
has a class type (`std/pair`). When that fails too and the rule is a template,
the rule gets the key `*`: it is a candidate for every translation unit that
uses an iterator. This is how the rules of `rules/iterator_category`, whose
parameters are of a bare template parameter type, are keyed.

### `requires`

Besides its key, a rule records the keys of all the classes that its signature
mentions (the parameter and return types of a function, the aliased type of an
alias, and their template arguments). The rule is loaded into a translation
unit only if the unit uses its key and every one of these classes. A rule with
the key `*` requires `std/iterator_traits` instead.

### Signatures

For every expression rule the tool also records, in the part of the directory,
how C++ passes each parameter, for `rule-preprocessor` to check the Rust side
against: `value`, `lvalue_ref`, `const_lvalue_ref`, or `rvalue_ref`, whether the
rule returns a reference, and the names of the type rules of the same file that
were declared before the rule and that map the class of the parameter. A type
rule in another file of the directory is not seen: `rules/array/src_cxx20.cpp`
has no type rule, so its rules record none. See
[the index part](./ir.md#index-parts).

### Requirements

In `--requirements` mode, and for the C++ sources of a rule directory as well,
the tool collects every namespace directly inside a top-level
`cpp2rust_requirements` or `cpp2rust_concepts` namespace of the file itself. It
stores the text of the namespace under its name, with the standard range of the
file and the names of the other requirements that its body refers to. Something
other than a named namespace directly inside the two is rejected
(`ERROR: <file> declares something outside a requirement`).

The standard of a requirement file comes from a `-cxxNN` suffix of its name
(`cmp-cxx20.cpp`); without one it is C++11. A suffix that is not a number is
rejected (`ERROR: unexpected requirement file <file>`). There is no `until` form
for requirement files.

## rule-preprocessor

A Rust binary crate (`rule-preprocessor/`) built with the nightly toolchain
because it links the compiler's own libraries (`rustc_driver`,
`rustc_middle`, ...). It is run once per rule directory:

```bash
RULE_PREPROCESSOR_ARTIFACTS=<target>/artifacts.json \
    rule-preprocessor <out-dir> <rule-dir> <index part of the rule-dir>
```

It reads `<rule-dir>/tgt_refcount.rs` and `<rule-dir>/tgt_unsafe.rs`, whichever
exist, and writes `<out-dir>/ir_refcount.json` and `<out-dir>/ir_unsafe.json`.
It also writes `<out-dir>/crate_root.rs`, the root of the crate that it
compiles in phase 2.

The environment is load-bearing:

- `RULE_PREPROCESSOR_ARTIFACTS` must be set (the tool aborts otherwise): it
  points to the JSON output of the cargo build of the preprocessor, from which
  the compiled libraries of the rule dependencies are taken. The crate list is
  hardcoded in `rule-preprocessor/src/semantic.rs`: `libcc2rs`,
  `libcc2rs_macros`, `libc`, `nix`, `jiff`, `xattr`. A rule target can use these
  crates and the standard library, nothing else; a new dependency needs an
  entry there and in `rules/Cargo.toml`.
- The sysroot comes from running `rustc --print=sysroot`, so the `rustc` that
  is found must be the nightly the preprocessor was built with. CMake sets
  `RUSTUP_TOOLCHAIN` for this.

The preprocessor works in two phases.

### Phase 1, syntactic

Each target file is parsed with rust-analyzer's parser. For every function in
the file, at any depth:

- a function whose `#[cfg(...)]` does not hold on the host is dropped. Only
  `target_os` (`linux`, `macos`) and `target_arch` (`x86_64`, `x86`) are
  understood; anything else aborts;
- a function whose name starts with `t` becomes a type rule, one whose name
  starts with `f` an expression rule, and any other is ignored.

If the directory has both target files, an expression rule of `tgt_refcount.rs`
whose tokens are the same as those of the rule of that name in `tgt_unsafe.rs`
aborts the run:

```text
<dir>/tgt_refcount.rs: remove f7, f9, which the refcount model takes from <dir>/tgt_unsafe.rs
```

For an expression rule, the parameters are read first. These are rejected, with
a panic that names the problem:

- a parameter that is not a plain identifier pattern;
- a parameter of an `impl Trait` type;
- a parameter of type `Box<[VaArg]>` that is not named `va`;
- a parameter named `ret` that is not the first one, or whose type is not a
  `Ptr<...>`, a raw pointer, or a `&mut`;
- a rule that has a `ret` parameter and a return type;
- parameters, other than `ret` and `va`, that are not named `a0`, `a1`, ...
  without gaps;
- generic parameters that are not named `T1`, `T2`, ... without gaps (`const`
  generics count too);
- an empty body, unless the function is in an `extern` block;
- a `return` expression around a use of a parameter
  (`return statements are not supported in rule bodies`).

The body is then turned into a list of _fragments_, whose kinds are described
in [The Rules IR](./ir.md#rust-ir-ir_unsafejson-and-ir_refcountjson). Comments
are dropped and every run of whitespace with a line break becomes one space.
Each use of a parameter becomes a placeholder fragment, each use of a generic
parameter a generic fragment, and all other source text is kept as is. A method
call becomes a fragment that separates the receiver from the rest. The
reference that a body ends with (`&mut a0.0`, or a reference parameter returned
as is) becomes a fragment of its own.

Each placeholder is tagged with an _access_. Some uses give the access away
syntactically:

- the left side of an assignment, and the operand of `&mut`, are `borrow_mut`;
- the operand of `&` is `borrow`;
- the receiver of a method call is `borrow` if the parameter is a `Ptr<...>`;
- a parameter of a reference type that is used as the reference, and not as the
  object (`*a0`, `a0.field`, `a0[i]`, `a0.method()`), is `borrow` or
  `borrow_mut` after its type.

All others are left as `unknown` for phase 2. This phase also applies the
[preprocessor-side rewrites](./rewriting.md#preprocessor-side-rewrites).

For a type rule, the function must have a return type, no statements, and a
tail expression, which becomes the initializer. Parameter and generic names are
not checked.

Whether a type is a pointer is decided from its spelling alone: `*mut T` and
`*const T` are unsafe pointers, and a path whose last segment is `Ptr` is a
refcount pointer; a reference is what it refers to. In the same way, a
parameter whose type is `LvalueRef<...>`, `RvalueRef<...>`, `LvalueRefUnsafe<...>`
or `RvalueRefUnsafe<...>` is recorded as a reference marker, const if the first
type argument is `Const<...>`, and one whose type is `ParameterObject<...>` or
`ParameterObjectUnsafe<...>` as a parameter object. A type alias for one of
these is not recognized.

### Phase 2, semantic

The preprocessor compiles the target files of the directory in-process with
`rustc`, as a library crate named `rules` of edition 2024, and walks the typed
HIR. A target file that does not compile aborts the run
(`the rules must compile`).

Knowing the real signature of every callee resolves the `unknown` accesses:

- an argument passed to a `&mut` or `*mut` parameter is `borrow_mut`, and to
  any other parameter `borrow`; the same holds for the receiver of a method
  call, after the type of `self`;
- the argument of `libcc2rs::move_constructed` or
  `libcc2rs::move_constructed_unsafe` is `take`;
- a parameter that is used by value in a `borrow` context, and whose type is not
  `Copy`, is `move`;
- a body that consists of a parameter alone is `borrow`.

A placeholder still `unknown` after this phase aborts the run
(`unresolved access="unknown" in <rule> (<file>)`), and so does an expression
kind that the walk does not handle (`visit_expr: unhandled ...`).

For a type rule this phase records the traits that the mapped type implements:
of the nine standard derivable traits (`Copy`, `Clone`, `Debug`, `Default`,
`PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash`), and of every trait that is
visible at the root of `libcc2rs` (for `tgt_refcount.rs`) or in
`libcc2rs::unsafe_model` (for `tgt_unsafe.rs`) and whose generic parameters are
all types. For a trait with type parameters, the check is made with the mapped
type in every parameter.

This phase also checks the [conventions](./conventions.md). All the violations
of a directory are reported at once, each as
`error: <rule> (<file>): <message>`, and the run fails. The messages:

| Message | Meaning |
| ------- | ------- |
| `rules must not have unsafe blocks; mark the rule unsafe instead` | the body has an `unsafe { }` block of its own |
| `the refcount model uses this rule, so it must not be unsafe` | an `unsafe fn` in `tgt_refcount.rs`, or in `tgt_unsafe.rs` with no rule of that name in `tgt_refcount.rs` |
| `the rule does no unsafe operation, so it must not be unsafe` | an `unsafe fn` whose body needs no `unsafe` |
| `the rule does an unsafe operation, so it must be unsafe` | a safe `fn` whose body calls an unsafe function, dereferences a raw pointer, reads a union field, or uses a mutable or extern static |
| ``parameter `ret`: `ret` is taken by `&mut` if, and only if, the rule doesn't need its address`` | `ret` is a pointer but is only passed to functions that take any `ObjectAccess`, or the other way around |
| ``parameter `aN`: C++ passes it by value, so the rule must not take a reference to it`` | `&T` or `&mut T` for a by-value C++ parameter |
| ``parameter `aN`: it is a reference to const, so the rule must take it by `&` `` | `&mut T` for a `const T &` parameter (allowed in the unsafe model if the body modifies it) |
| ``parameter `aN`: it is only read, so the rule must take it by `&` `` | `&mut T` that is not modified, not returned, and whose address is not taken |
| ``parameter `aN`: its address is only returned, so the rule must take a reference and return it`` | a pointer that is only returned, where C++ returns a reference |
| ``parameter `aN`: its address is not needed, so the rule must take it by `&mut` `` | a pointer whose object is only modified |
| ``parameter `aN`: its address is not needed, so the rule must take it by `&` `` | a pointer whose object is only read |
| ``parameter `aN`: it is not moved, so the rule must take it by `&` `` | a non-`Copy` value that the body does not consume |

The parameter checks compare Rust parameter `aN` with C++ parameter N of the
rule of the same name, as recorded in the index part. They apply only where C++
passes a reference, except for the first one. "Pointer" here means a raw
pointer or one of the `libcc2rs` types `Ptr`, `ConstPtr`, `LvalueRef`,
`LvalueRefUnsafe`, `RvalueRef`, `RvalueRefUnsafe`. A pointer parameter is exempt
if the class of the C++ parameter has a type rule in the same directory whose
Rust type is spelled exactly as the type of the parameter: the pointer is then
the object itself. A rule with no C++ side of the same name gets no parameter
checks.

The result is one `ir_<model>.json` per target file, keyed by rule name.
