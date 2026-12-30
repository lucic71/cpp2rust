# Overview

This part of the book documents the code generator: for each C++ construct,
the Rust text that the converter emits in each of the two models, and the
names of the runtime library that this text refers to.

The converter (`cpp2rust/converter/`) decides the shape of everything that
comes from the program itself: functions, classes, constructors, destructors,
assignment, references, pointers, lambdas, globals and control flow. Anything
that comes from a library (a standard type, a libc function, an operator on a
built-in type that a rule covers) is emitted from the Rust target of a
[translation rule](../rules/overview.md). The two meet in a fixed vocabulary:

- names that the converter hardcodes in its output, such as `LvalueRef`,
  `RvalueRef`, `Const`, `ParameterObject`, `Constructor`, `Destructible`,
  `ZeroInitialization`, `object!`, `assign!` and `temporary!`, which the
  runtime library must define with the documented meaning;
- names that only rules mention, such as `CxxVector` or `StrongOrdering`,
  which rule authors are free to choose.

Each page says which names are of the first kind:

- [The Translation Pipeline](./pipeline.md): the driver, its flags, the two
  models, the file preamble, `main`, and what is emitted at the end of the
  file.
- [Types](./types.md) and its subpages: how each C++ type is spelled.
- [Classes and Structs](./types/classes.md): methods, constructors,
  destructors, assignment, operators, inheritance and templates.
- [Traits](./types/traits.md): the derives and trait impls of a class, and
  how a class meets the trait bounds of library rules.
- [Lambdas](./types/lambdas.md).
- [Global Variables](./globals.md): statics, their lazy initializers and
  their destructors.
- [Temporary Materialization](./temporaries.md): the storage of the
  temporaries that references and by-value class parameters bind to.

Examples marked `// unsafe` and `// refcount` are the output of
`--model=unsafe` and `--model=refcount` for the C++ shown above them.
