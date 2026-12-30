# The Rule Preprocessors

Two build-time tools process the `rules/` tree:

- `cpp-rule-indexer` parses the C and C++ side (`src.c`, `src.cpp`,
  `src_*.cpp`, `rules/requirements/*.cpp`) and writes the rules index,
  `<build>/rules_index/c.json` and `<build>/rules_index/cpp.json`.
- `rule-preprocessor` processes the Rust side (`tgt_unsafe.rs`,
  `tgt_refcount.rs`) of each rule directory into
  `<build>/rules/<dir>/ir_unsafe.json` and `<build>/rules/<dir>/ir_refcount.json`.

The index holds the source text of each C or C++ rule; the Rust IR holds the
Rust side, keyed by rule name. `cpp2rust` joins the two by rule directory and
rule name when it translates. Both formats are described in
[The Rules IR](./ir.md). The paths of the two output directories are compiled
into the `cpp2rust` binary (`RULES_INDEX_DIR` and `RULES_IR_DIR`).

## How the build drives them

CMake globs `rules/*` when it configures, so adding a rule directory, a source
file to one, or a shim file needs no change to any build file. The steps, in
dependency order:

1. For every `rules/<dir>` that has `src.c`, `src.cpp` or a `src_*.cpp`,
   `cpp-rule-indexer --dir rules/<dir> -o <build>/rules_index/parts/<dir>.json`
   writes the part of the index of that directory. A directory without any of
   these files is skipped: it gets no index part and no Rust IR.
2. `cpp-rule-indexer --requirements rules/requirements -o <build>/rules_index/parts/requirements.json`
   writes the part of the requirements.
3. `cpp-rule-indexer -o <build>/rules_index <parts...>` merges all the parts
   into `c.json` and `cpp.json`. This is the `index-cpp-rules` target.
4. The `rules` crate is built with the stable toolchain. Its `build.rs`
   declares every `tgt_*.rs` under `rules/` as a module of the crate, so this
   is what gates the build on every target file type-checking. The crate
   depends on `libcc2rs`, whose `build.rs` generates a file that declares every
   `rules/<dir>/shim_refcount.rs`, every `rules/<dir>/shim_unsafe.rs` and every
   `rules/requirements/*.rs` as a module of `libcc2rs` and re-exports it (see
   [Shims](./format.md#shims)). A compile error in a shim is thus an error of
   `libcc2rs`.
5. `rule-preprocessor` itself is built with the nightly toolchain, with
   `--message-format=json-render-diagnostics`; the output of cargo is saved as
   `<build>/rule-preprocessor-target/artifacts.json`.
6. For every rule directory of step 1 that has a `tgt_unsafe.rs` or a
   `tgt_refcount.rs`,
   `rule-preprocessor <build>/rules/<dir> rules/<dir>` writes the Rust IR of
   that directory. This is the `preprocess-rust-rules` target.

A change to a shim file, to a requirement `.rs` file, or to a source of
`libcc2rs` rebuilds the `rules` crate, the preprocessor, and the Rust IR of
every directory.

## cpp-rule-indexer

A clang tool (`cpp2rust/rule_preprocessing/cpp_rule_indexer.cpp`). It shares
with the converter the code that derives a key from a declaration
(`cpp2rust/converter/rules/rules_loader.cpp`), so that the key of a rule and
the key of a use in an input program are computed the same way.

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

The name of a C++ rule source gives the range of standards of its rules: `src`,
then an optional `_cxxNN` (the first standard, 11 without it), then an optional
`_until_cxxMM` (the first standard that the rules are not loaded for). Any
other name of the form `src_*.cpp` is rejected
(`ERROR: unexpected rule file <file>`).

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

| Rule                                                 | Key                              |
| ---------------------------------------------------- | -------------------------------- |
| `return unlink(pathname);`                           | `unlink`                         |
| `return std::make_pair(std::move(a0), a1);`          | `std/make_pair`                  |
| `return std::get<T1>(a0);`                           | `std/get`                        |
| `return ::operator new(a0);`                         | `operator new`                   |
| `return o.push_back(std::move(value));` on a vector  | `std/vector/push_back`           |
| `return a0.operator[](a1);` on a `std::array`        | `std/array/operator[]`           |
| `return a0.template operator= <T3, T4>(a1);`         | `std/pair/operator=`             |
| `return std::pair<T1, T2>(a0);`                      | `std/pair/pair` (a constructor)  |
| `return a0.operator T1 &();` on a reference wrapper  | `std/reference_wrapper/operator` |
| `return a == b;` on a `std::string` and a `char *`   | `std/operator==`                 |
| `return O_CREAT;`, where `O_CREAT` is a macro        | `O_CREAT`                        |
| `int (*f1)(int, int, ...) = fcntl;`                  | `fcntl`                          |
| `typedef size_t t2;`                                 | `size_t`                         |
| `typedef unsigned long t150;`                        | `unsigned long`                  |
| `template <...> using t1 = std::pair<T1, T2>;`       | `std/pair`                       |
| `using t2 = typename std::array<T1, T2>::size_type;` | `std/array`                      |
| `using t1 = std::string;`                            | `std/string`                     |

For an expression rule the key comes from the returned expression (the
initializer, for a rule that is a variable), after implicit nodes, explicit
casts, and unary operators are stripped: the callee of a call, the constructor
of a construction, the member of a member access, the declaration that a name
refers to, or the name of the macro that an integer literal is expanded from. A
conversion operator has the name `operator`, without the type.

For a type rule the key is that of the typedef that the alias names, if it names
one; otherwise the name of the builtin type, or the key of the class or enum.
Pointers and references around the aliased type are ignored, and a member type
of a class template has the key of the class.

When the returned expression gives no key, which is the case for an operator
written in infix form on dependent types (`return dst = src;`,
`return a0 >= a1;`), the key is that of the class of the first parameter that
has a class type (`std/pair`, `std/vector`). When that fails too and the rule
is a template, the rule gets the key `*`: it is a candidate for every
translation unit. This is how the rules of `rules/iterator_category`, whose
parameters are of a bare template parameter type, are keyed.

### `requires`

Besides its key, a rule records the keys of all the classes and enums that its
signature mentions (the parameter and return types of a function, the type of a
variable, the aliased type of an alias, and their template arguments). The rule
is loaded into a translation unit only if the unit uses its key and every one
of these. `using t1 = std::string;` requires `std/basic_string`, and the C rule
`BrotliDecoderErrorCode f34(void)` requires `BrotliDecoderErrorCode`. A member
type of a class template, as in `typename std::array<T1, T2>::size_type`, does
not make the rule require the class.

A rule with the key `*` requires `std/iterator_traits` instead. A translation
unit has that key when it uses a class type whose `std::iterator_traits` has an
`iterator_category`.

### Requirements

In `--requirements` mode, and for the C++ sources of a rule directory as well,
the tool collects every namespace directly inside a top-level
`cpp2rust_requirements` or `cpp2rust_concepts` namespace of the file itself. It
stores the text of the namespace under its name, with the standard range of the
file and the names of the other requirements that its body refers to. Something
other than a named namespace directly inside the two is rejected
(`ERROR: <file> declares something outside a requirement`).

The standard of a file of `rules/requirements/` comes from a `-cxxNN` suffix of
its name (`cmp-cxx20.cpp`); without one it is C++11. A suffix that is not a
number is rejected (`ERROR: unexpected requirement file <file>`). There is no
`until` form for these files.

## rule-preprocessor

A Rust binary crate (`rule-preprocessor/`) built with the nightly toolchain
because it links the compiler's own libraries (`rustc_driver`,
`rustc_middle`, ...). It is run once per rule directory:

```bash
RULE_PREPROCESSOR_ARTIFACTS=<target>/artifacts.json \
    rule-preprocessor <out-dir> <rule-dir>
```

It reads `<rule-dir>/tgt_refcount.rs` and `<rule-dir>/tgt_unsafe.rs`, whichever
exist, and writes `<out-dir>/ir_refcount.json` and `<out-dir>/ir_unsafe.json`.
It also writes `<out-dir>/crate_root.rs`, the root of the crate that it
compiles in phase 2. It does not read the rules index: the C++ side of a rule
is not known to it.

The environment is load-bearing:

- `RULE_PREPROCESSOR_ARTIFACTS` must be set (the tool aborts otherwise): it
  points to the JSON output of the cargo build of the preprocessor, from which
  the compiled libraries of the rule dependencies are taken. The target
  directory is not scanned, because it may hold stale copies of the same
  crates. The crate list is hardcoded in `rule-preprocessor/src/semantic.rs`:
  `libcc2rs`, `libcc2rs_macros`, `libc`, `nix`, `jiff`, `xattr`. A rule target
  can use these crates and the standard library, nothing else; another
  dependency needs an entry there and in `rules/Cargo.toml`.
- The sysroot comes from running `rustc --print=sysroot`, so the `rustc` that
  is found must be the nightly the preprocessor was built with. CMake sets
  `RUSTUP_TOOLCHAIN` for this, and the library path to the `lib` directory of
  that sysroot.

The preprocessor works in two phases.

### Phase 1, syntactic

Each target file is parsed with rust-analyzer's parser. For every function in
the file, at any depth:

- a function whose `#[cfg(...)]` does not hold on the host is dropped. Only
  `target_os` (`linux`, `macos`) and `target_arch` (`x86_64`, `x86`) are
  understood; anything else aborts
  (``unsupported cfg predicate in `...` ``);
- a function whose name starts with `t` becomes a type rule, one whose name
  starts with `f` an expression rule, and any other is ignored.

For an expression rule, the parameters are read first. These are rejected, with
a panic that names the problem:

- a parameter that is not a plain identifier pattern
  (`param is not an IdentPat`);
- a parameter of type `Box<[VaArg]>` that is not named `va`
  (``variadic argument parameter must be named `va`, found `args` ``);
- a parameter named `ret` that is not the first one
  (`` `ret` must be the first parameter``);
- a rule that has a `ret` parameter and a return type other than `()`
  (``a rule with `ret` returns ()``);
- parameters, other than `ret` and `va`, that are not named `a0`, `a1`, ...
  without gaps (`params: not consecutive. Got: ["a0", "a2"]`);
- generic parameters that are not named `T1`, `T2`, ... without gaps (`const`
  generics count too);
- an empty body, unless the function is in an `extern` block
  (`body must not be empty`).

The body is then turned into a list of _fragments_, whose kinds are described
in [The Rules IR](./ir.md#rust-ir-ir_unsafejson-and-ir_refcountjson):

- Comments are dropped, and every run of whitespace with a line break becomes
  one space. All other source text is kept as is.
- Each identifier that is spelled as a parameter `aN` becomes a `placeholder`
  fragment, wherever it is in the body. It is marked `conditional` if it is in
  a closure, a `loop` or a `while`, the body of a `for`, a branch of an `if` or
  an arm of a `match`, or the right operand of `&&` or `||`. The condition of
  an `if` and the scrutinee of a `match` are not conditional.
- Each identifier that is spelled as a generic parameter becomes a `generic`
  fragment.
- A use of `ret`, and `ret.clone()` as a whole, becomes a `ret` fragment; a use
  of `va` becomes a `va_args` fragment.
- A call `TN::method(...)` or `<TN>::method(...)` becomes a `generic_call`
  fragment, with one fragment list per argument.
- Any other method call becomes a `method_call` fragment that separates the
  receiver from the rest.

Since the identifiers are found by spelling alone, a local variable of a body
must not have the name of a parameter or of a generic parameter.

`multi_statement` is set when the body has more than one statement, or one
statement and a tail expression.

The types are recorded as source text. Lifetimes are removed from the types of
parameters and from the return type. A parameter whose type is exactly a
generic parameter records its number. The trait bounds of the generic parameter
list and of the `where` clause are recorded in a structured form (see
[Bounds](./ir.md#bounds)); lifetime bounds are skipped.

For a type rule, the function must have a return type
(`Type rules must declare a return type`), no statements
(`Type rules mustn't contain anything in the body besides the tail expression`),
and a tail expression (`Type rules must yield an initializer`), which becomes
the initializer, fragmented like a body. Parameter and generic names are not
checked. When the trailing type arguments of the mapped type are generic
parameters of the rule, the spellings of the type without them are recorded as
`defaulted`.

### Phase 2, semantic

The preprocessor compiles the target files of the directory in-process with
`rustc`, as a library crate named `rules` of edition 2024, and visits every
function of the crate that phase 1 made a rule of. The root of that crate,
`crate_root.rs`, defines `OrphanRuleMarker` and declares the target files as
the modules `rule_tgt_refcount` and `rule_tgt_unsafe`:

```rust
#![allow(warnings)]
pub struct OrphanRuleMarker;
#[path = r#"<repo>/rules/pair/tgt_refcount.rs"#]
pub mod rule_tgt_refcount;
#[path = r#"<repo>/rules/pair/tgt_unsafe.rs"#]
pub mod rule_tgt_unsafe;
```

A target file that does not compile only gives the warning
`warning: rustc compilation had errors during semantic analysis`: the IR is
written as phase 1 left it, without the results of this phase. The build of the
`rules` crate, which comes first, is what stops on such a file.

For a type rule this phase records, as `derives`, the traits that the mapped
type implements under the bounds of the rule: of the nine standard derivable
traits (`Copy`, `Clone`, `Debug`, `Default`, `PartialEq`, `Eq`, `PartialOrd`,
`Ord`, `Hash`), and of every trait that is visible at the root of `libcc2rs`
(for `tgt_refcount.rs`) or in `libcc2rs::unsafe_model` (for `tgt_unsafe.rs`)
and whose generic parameters are all types. For a trait with type parameters,
the check is made with the mapped type in every parameter.

This phase also checks how the rules, type rules included, use `unsafe` (see
[Conventions](./conventions.md)). The first violation aborts the run with a
panic of the form `<rule> (<file>): <message>`. The messages:

| Message | Meaning |
| ------- | ------- |
| `rules must not have unsafe blocks; mark the rule unsafe instead` | the body has an `unsafe { }` block of its own |
| `the refcount model uses this rule, so it must not be unsafe` | an `unsafe fn` in `tgt_refcount.rs`, or in `tgt_unsafe.rs` with no rule of that name in `tgt_refcount.rs` |
| `the rule does no unsafe operation, so it must not be unsafe` | an `unsafe fn` whose body needs no `unsafe` |
| `the rule does an unsafe operation, so it must be unsafe` | a safe `fn` whose body does an unsafe operation |

An unsafe operation is a call of an unsafe function or method, a dereference of
a raw pointer, an access to a union field, a use of a mutable or extern static,
inline assembly, or a macro that expands to an `unsafe` block. The `unsafe`
blocks of macros that are allowed internal unsafe, such as `panic!`, do not
count. A function declared in an `extern` block is not checked.

The result is one `ir_<model>.json` per target file, keyed by rule name.
