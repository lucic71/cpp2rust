# Overview

Translation rules describe how C and C++ library APIs are mapped to Rust. They
live in the `rules/` directory. Each rule directory `rules/<dir>/` pairs C or
C++ source files (`src.c`, `src.cpp`, `src_cxxNN.cpp`, ...) with the Rust
translation of each rule for each model (`tgt_unsafe.rs` and
`tgt_refcount.rs`), and optionally with runtime support code (`shim_refcount.rs`).

Every rule is expressed as ordinary, compilable C++ and Rust source code. Both
sides are run through real compilers at build time, so a rule that does not
compile fails the build.

The `rules/` tree holds four kinds of files, each consumed by a different tool:

```text
rules/
	Cargo.toml, build.rs, src/lib.rs	the `rules` crate (all tgt_*.rs files)
	<dir>/
		src.c				rules for C and C++ input
		src.cpp				rules for C++ input, any standard
		src_cxxNN.cpp			rules for C++NN and later
		src_until_cxxNN.cpp		rules for standards before C++NN
		*.h				headers the sources above include
		tgt_unsafe.rs			Rust side, unsafe model
		tgt_refcount.rs			Rust side, refcount model
		shim_refcount.rs		Rust support code of the refcount model, compiled into libcc2rs
		shim_unsafe.rs			Rust support code of the unsafe model, compiled into libcc2rs
	requirements/
		<section>.cpp			C++ requirements of the traits rules are bound by
		<section>-cxxNN.cpp		the same, for C++NN and later
		<section>.rs			Rust traits, compiled into libcc2rs
```

Rules go through a build-time pipeline before `cpp2rust` can use them:

1. `libcc2rs` is built. Its build script compiles every `rules/<dir>/shim_refcount.rs`
   and every `rules/requirements/<section>.rs` as a module inside the
   `libcc2rs` crate, so the rule targets can call them as `libcc2rs::...`.
2. `cpp-rule-indexer` parses the C and C++ side of every rule directory and of
   `rules/requirements/`, and writes the rules index: `<build>/rules_index/c.json`
   and `<build>/rules_index/cpp.json`. The index holds the source text of each
   rule under a key derived from the C++ construct the rule uses.
3. The `rules` crate, which contains every `tgt_*.rs`, is built, so all rule
   targets type-check.
4. `rule-preprocessor` compiles the Rust side of each rule directory into
   `<build>/rules/<dir>/ir_unsafe.json` and `<build>/rules/<dir>/ir_refcount.json`,
   and checks the rule conventions against the C++ signatures from step 2.
5. When translating a file, `cpp2rust` looks up in the index the keys of what
   the input uses, appends the source text of those rules to the translation
   unit so that clang parses them together with the input, and joins each
   parsed rule with its Rust side by rule directory and rule name.

There is no intermediate file for the C++ side other than the index: the C++
rules are re-parsed from their source text in every translation unit that uses
them.

The rest of this part covers each stage:

- [Rule Format](./format.md): the files that make up a rule directory, the
  requirements directory, shims, and how the two models are layered.
- [Writing Rules](./writing-rules.md): how to write rules for functions,
  methods, operators, types, constants, and variadics.
- [Compat Shims](./compat.md): how macro-based libc APIs like `errno` and
  `FD_SET` are rewritten into matchable function calls.
- [Conventions](./conventions.md): naming and style conventions rule authors
  must follow.
- [The Rule Preprocessors](./preprocessors.md): the two build-time tools, what
  they accept, and what they reject.
- [The Rules IR](./ir.md): the JSON formats the two tools emit.
- [Loading and Matching](./loading.md): how `cpp2rust` selects the rules and
  requirements a translation unit needs, appends them to it, and registers
  them.
- [The Matching Engine](./matching.md): when a rule is consulted, how one is
  chosen for a use, and what is emitted when none matches.
- [Rule Rewriting](./rewriting.md): how a rule's target body is expanded at a
  use, including the `with_mut` rewrite.
