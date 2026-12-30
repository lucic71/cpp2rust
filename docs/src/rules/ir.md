# The Rules IR

The build produces two sets of JSON files from the `rules/` tree:

- the _rules index_, from
  [`cpp-rule-indexer`](./preprocessors.md#cpp-rule-indexer): the C and C++ side
  of all the rules.
  - `<build>/rules_index/parts/<dir>.json`: the part of one rule directory.
  - `<build>/rules_index/parts/requirements.json`: the part of
    `rules/requirements/`.
  - `<build>/rules_index/c.json` and `<build>/rules_index/cpp.json`: all the
    parts merged, for C and for C++ input programs. These two are what
    `cpp2rust` reads.
- the _Rust IR_, from [`rule-preprocessor`](./preprocessors.md#rule-preprocessor):
  the Rust side of each rule directory.
  - `<build>/rules/<dir>/ir_unsafe.json`, from `tgt_unsafe.rs`.
  - `<build>/rules/<dir>/ir_refcount.json`, from `tgt_refcount.rs`, only if the
    directory has one.

There is no JSON file for the parsed C++ side of a rule. The index stores the
source text of each rule, and `cpp2rust` parses that text again, with clang, in
each translation unit that uses the rule. The two sides are joined by the pair
of rule directory and rule name.

## Index parts

The part of a rule directory is an object with three fields:

```json
{
  "c": { "<key>": [ <rule>, ... ], ... },
  "cpp": { "<key>": [ <rule>, ... ], ... },
  "requirements": { "<Trait>": [ <requirement>, ... ], ... }
}
```

`c` holds the rules of `src.c` parsed as C. `cpp` holds the rules of `src.c`
parsed as C++, of `src.cpp`, and of the `src_*.cpp` files. Both map a
[key](./preprocessors.md#keys) to the list of rules that have it.

A rule entry, here of `rules/vector/src_until_cxx20.cpp`, under the key
`std/vector`:

```json
{
  "dir": "vector",
  "name": "f131",
  "requires": ["std/vector"],
  "since": 11,
  "until": 20,
  "text": "template <typename T1, typename T2 = std::allocator<T1>>\nbool f131(const std::vector<T1, T2> &a0, const std::vector<T1, T2> &a1) {\n  return a0 >= a1;\n}\n"
}
```

- `dir`: the name of the rule directory.
- `name`: the rule name.
- `text`: the source text of the declaration.
- `requires` (optional): keys that the translation unit must use as well for the
  rule to be loaded (see [`requires`](./preprocessors.md#requires)).
- `since` (C++ only): the first C++ standard that the rule is loaded for, as a
  number: 11, 14, 17, 20, 23, 26. A rule of `c` has no `since`.
- `until` (optional): the first C++ standard that the rule is not loaded for.

A rule is loaded for an input compiled as C++S if `since <= S` and, when there
is an `until`, `S < until`.

The same rule of `src.c` appears in both `c` and `cpp`, e.g., for
`rules/fcntl/src.c`:

```json
"c":   { "fcntl": [ { "dir": "fcntl", "name": "f1",
                      "text": "int (*f1)(int, int, ...) = fcntl;\n" } ] },
"cpp": { "fcntl": [ { "dir": "fcntl", "name": "f1", "since": 11,
                      "text": "int (*f1)(int, int, ...) = fcntl;\n" } ] }
```

A requirement entry, here the two of `ThreeWayComparable`, from
`rules/requirements/cmp-cxx20.cpp`:

```json
"ThreeWayComparable": [
  {
    "namespace": "cpp2rust_requirements",
    "since": 20,
    "text": "namespace ThreeWayComparable {\ntemplate <class Self>\nusing Category = decltype(static_cast<const Self &(*)()>(nullptr)() <=>\n                          static_cast<const Self &(*)()>(nullptr)());\n\ntemplate <class Self>\nauto three_way(const Self &a, const Self &b) -> Category<Self> {\n  return a <=> b;\n}\n}\n",
    "uses": []
  },
  {
    "namespace": "cpp2rust_concepts",
    "since": 20,
    "text": "namespace ThreeWayComparable {\ntemplate <class Self> void check(Self &a) {\n  return EqualityComparable::check<Self>(a),\n         PartiallyOrderedWith::check<Self, Self>(a, a);\n}\n}\n",
    "uses": ["EqualityComparable", "PartiallyOrderedWith"]
  }
]
```

- `namespace`: `cpp2rust_requirements` or `cpp2rust_concepts`, the top-level
  namespace that the requirement is declared in.
- `text`: the source text of the requirement namespace.
- `since`, and `until` if there is one: as for rules.
- `uses`: the names of the other requirements that the text refers to. They are
  loaded before it.

The part of `rules/requirements/` has the same shape, with `c` and `cpp` empty.

## The merged index

`c.json` and `cpp.json` concatenate the lists of all the parts, key by key.
`cpp.json` is:

```json
{
  "common": "",
  "rules": { "<key>": [ <rule>, ... ], ... },
  "requirements": { "<Trait>": [ <requirement>, ... ], ... }
}
```

and `c.json` has only `common`, which is always empty, and `rules`.

`rules` is the union of the `c` fields in `c.json` and of the `cpp` fields in
`cpp.json`. `common` of `cpp.json` is one `#include "<header>"` line for each
header of `rules/common/*.h`; there is no such directory, so it is empty.

When `cpp2rust` loads a rule from `cpp.json`, it wraps the `text` as

```cpp
namespace cpp2rust_rules {
namespace cpp2rust_rules_<dir> {
<text>}
}
```

and a rule from `c.json` as

```c
#define <name> cpp2rust_rules_<dir>_<name>
<text>#undef <name>
```

A requirement is wrapped as `namespace <namespace> {` `<text>` `}`. The wrapped
texts are parsed after the whole input program, so the text of a rule or of a
requirement must be valid in that context, without the `#include`s of the file
it came from.

## Rust IR (`ir_unsafe.json` and `ir_refcount.json`)

Each file is one object that maps a rule name to an expression rule or a type
rule. There is no tag that tells the two apart: an entry with `body` is an
expression rule, and one with `init` and `type` a type rule. Fields that are
false, empty, or unset are omitted throughout.

### Expression rules

For `rules/builtin/tgt_unsafe.rs`

```rust
unsafe fn f9(a0: i64, a1: i64, a2: *mut i64) -> bool {
    let (val, ovf) = a0.overflowing_mul(a1);
    *a2 = val;
    ovf
}
```

the entry is:

```json
"f9": {
  "body": [
    { "text": "let (val, ovf) = " },
    { "method_call": {
        "receiver": [ { "placeholder": { "arg": 0 } } ],
        "body": [
          { "text": ".overflowing_mul(" },
          { "placeholder": { "arg": 1 } },
          { "text": ")" } ] } },
    { "text": "; *" },
    { "placeholder": { "arg": 2 } },
    { "text": " = val; ovf" }
  ],
  "multi_statement": true,
  "params": {
    "a0": { "type": "i64" },
    "a1": { "type": "i64" },
    "a2": { "type": "*mut i64" }
  },
  "return_type": { "type": "bool" }
}
```

The fields of an expression rule:

- `body`: the body as a list of fragments (below). Empty for an extern rule.
- `generics`: the names of the generic parameters, sorted: `["T1", "T2"]`.
  `const` generics are included.
- `bounds`: the trait bounds of the rule (below).
- `multi_statement`: the body has more than one statement, or a statement
  followed by a tail expression, and must be wrapped in a block to stay a
  single expression.
- `params`: a map from parameter name (`a0`, `a1`, ..., and `ret`) to its
  `TypeInfo`. A `va` parameter is not listed.
- `return_type`: the `TypeInfo` of the return type; omitted for `()`.
- `is_extern`: the rule is a function of an `extern` block.

An extern rule has no body. For `fn f1(a0: i32, a1: i32, ...) -> i32;` in the
`unsafe extern "C"` block of `rules/fcntl/tgt_unsafe.rs`:

```json
"f1": {
  "body": [],
  "params": { "a0": { "type": "i32" }, "a1": { "type": "i32" } },
  "return_type": { "type": "i32" },
  "is_extern": true
}
```

The fragment kinds, each an object with one field:

- `{"text": "..."}`: literal Rust source, emitted verbatim.
- `{"placeholder": {...}}`: a use of parameter `aN`; the converter substitutes
  the translated argument. Its fields:
  - `arg`: the parameter index N.
  - `conditional`: the use is in a closure, a loop, a branch of an `if` or a
    `match`, or the right operand of `&&` or `||`, so it may be evaluated
    other than once.
- `{"generic": N}`: a use of generic parameter `TN`, substituted with the Rust
  type that it is bound to.
- `{"generic_call": {"generic": N, "method": "...", "args": [[...], ...]}}`: a
  call of an associated function of `TN`, `TN::method(args)` or
  `<TN>::method(args)`; each argument is a list of fragments.
- `{"method_call": {"receiver": [...], "body": [...]}}`: a method call split
  into the fragments of the receiver and those of the rest, from the `.` on, so
  that the code generator can handle the pair (see
  [Rule Rewriting](./rewriting.md)).
- `{"ret": null}`: a use of the `ret` parameter. `ret.clone()` is a `ret`
  fragment as well.
- `{"va_args": null}`: a use of the `va` parameter, the expansion point of a
  variadic tail.

A rule with `ret`, `f24` of `rules/iterator_category/tgt_refcount.rs`:

```json
"f24": {
  "body": [
    { "text": "Constructor::construct(" },
    { "ret": null },
    { "text": ", (" },
    { "placeholder": { "arg": 0 } },
    { "text": ",))" }
  ],
  "generics": ["T1", "T2"],
  "bounds": [ ... ],
  "params": {
    "a0": { "type": "LvalueRef<Const<T2>>" },
    "ret": { "type": "Ptr<T1>" }
  }
}
```

And the start of the body of `f1` of `rules/fcntl/tgt_refcount.rs`, which is
`let __res = match a1 { ::libc::F_GETFL => FdRegistry::with_fd(a0, |__fd| {`
`...`: `a1` is the scrutinee of the `match` and `a0` is in one of its arms.

```json
{ "text": "let __res = match " },
{ "placeholder": { "arg": 1 } },
{ "text": " { ::libc::F_GETFL => FdRegistry::with_fd(" },
{ "placeholder": { "arg": 0, "conditional": true } },
```

### Bounds

`bounds` lists every trait bound of the generic parameter list and of the
`where` clause; lifetime bounds are left out. For `rules/pair/tgt_unsafe.rs`

```rust
unsafe fn f17<
    const T1: usize,
    T2: AddLvalueReference + ForwardLvalue,
    T3: AddLvalueReference + ForwardLvalue,
>(
    a0: LvalueRef<CxxPair<T2, T3>>,
) -> <<CxxPair<T2, T3> as TupleElement<T1>>::Type as AddLvalueReference>::Type
where
    CxxPair<T2, T3>: TupleElement<T1>,
```

the entry has:

```json
"generics": ["T1", "T2", "T3"],
"bounds": [
  { "self": { "generic": 2 }, "trait": "AddLvalueReference", "args": [] },
  { "self": { "generic": 2 }, "trait": "ForwardLvalue", "args": [] },
  { "self": { "generic": 3 }, "trait": "AddLvalueReference", "args": [] },
  { "self": { "generic": 3 }, "trait": "ForwardLvalue", "args": [] },
  {
    "self": { "path": { "name": "CxxPair",
                        "args": [ { "generic": 2 }, { "generic": 3 } ] } },
    "trait": "TupleElement",
    "args": [ { "generic": 1 } ]
  }
]
```

- `self`: the bounded type.
- `trait`: the last segment of the path of the trait, without its arguments.
- `args`: the generic arguments of the trait.

`self` and each element of `args` is one of:

- `{"generic": N}`: the generic parameter `TN`.
- `{"tuple": [...]}`: a tuple type.
- `{"path": {"name": "...", "args": [...]}}`: any other unqualified path type,
  with its type arguments, e.g., `LvalueRef<T1>` or `usize`.
- `{"projection": {"self": ..., "trait": "...", "name": "..."}}`: an associated
  type `<Self as Trait>::Name`.
- `{"assoc": {"name": "...", "type": ...}}`: an associated type binding
  `Name = Type` among the arguments of the trait.
- `{"other": "..."}`: anything else, as source text, e.g., the qualified path
  `libc::c_char`.

Some bounds of `rules/algorithm/tgt_unsafe.rs` and of
`rules/iterator_category/tgt_unsafe.rs` that show the other kinds:

```json
{ "self": { "generic": 2 }, "trait": "Indirection",
  "args": [ { "assoc": { "name": "IndirectionResult",
                         "type": { "path": { "name": "LvalueRef",
                                             "args": [ { "generic": 4 } ] } } } } ] }

{ "self": { "projection": { "self": { "generic": 1 }, "trait": "Indirection",
                            "name": "IndirectionResult" } },
  "trait": "ConvertibleTo",
  "args": [ { "other": "libc::c_char" } ] }

{ "self": { "generic": 1 }, "trait": "Constructor",
  "args": [ { "tuple": [ { "path": { "name": "LvalueRef",
      "args": [ { "path": { "name": "Const",
                            "args": [ { "generic": 2 } ] } } ] } } ] } ] }
```

The first is `T2: Indirection<IndirectionResult = LvalueRef<T4>>`, the second
`<T1 as Indirection>::IndirectionResult: ConvertibleTo<libc::c_char>`, and the
third `T1: Constructor<(LvalueRef<Const<T2>>,)>`.

The trait names of `bounds`, and those of the projections inside them, are what
selects the [requirements](./format.md#requirements) that are loaded with the
rule.

### TypeInfo

Every type in the Rust IR (in `params`, in `return_type`, and of a type rule)
is a `TypeInfo` object:

- `type`: the source text of the type. Lifetimes are removed from parameter and
  return types.
- `generic` (parameters only): N, if the type of the parameter is exactly the
  generic parameter `TN`. `a0: T3` is `{ "type": "T3", "generic": 3 }`.
- `derives` (type rules only): the names of the traits that the mapped type
  implements (see [phase 2](./preprocessors.md#phase-2-semantic)).

The type is not classified any further: whether it is a pointer, a reference
marker such as `LvalueRef<T>`, or a parameter object is not recorded.

### Type rules

A type rule is its `TypeInfo`, with these fields added to the same object:

- `init`: the initializer expression, as a list of fragments.
- `generics`, `bounds`: as for expression rules.
- `generic`: N, if the mapped type is exactly the generic parameter `TN`.
- `defaulted`: for a mapped type whose trailing type arguments are generic
  parameters of the rule, the spelling of the type with those arguments left
  off, for each number of them.

For `rules/pair/tgt_unsafe.rs`

```rust
fn t1<T1: DefaultConstructible, T2: DefaultConstructible>() -> CxxPair<T1, T2> {
    CxxPair {
        first: <T1>::default_constructed(),
        second: <T2>::default_constructed(),
    }
}
```

the entry is:

```json
"t1": {
  "init": [
    { "text": "CxxPair { first: " },
    { "generic_call": { "generic": 1, "method": "default_constructed", "args": [] } },
    { "text": ", second: " },
    { "generic_call": { "generic": 2, "method": "default_constructed", "args": [] } },
    { "text": ", }" }
  ],
  "generics": ["T1", "T2"],
  "bounds": [
    { "self": { "generic": 1 }, "trait": "DefaultConstructible", "args": [] },
    { "self": { "generic": 2 }, "trait": "DefaultConstructible", "args": [] }
  ],
  "defaulted": [
    { "generics": [2], "type": "CxxPair<T1>" },
    { "generics": [2, 1], "type": "CxxPair" }
  ],
  "type": "CxxPair<T1, T2>",
  "derives": ["DefaultConstructible", "DefaultInitializable", "Destructible", "Swappable"]
}
```

(`derives` is cut short here.) Each entry of `defaulted` has the numbers of the
generic parameters that were left off, last one first, and the resulting
spelling. A rule whose mapped type is a bare generic parameter, such as
`fn t2<T1>() -> T1 { unimplemented!() }` of the same file, is:

```json
"t2": {
  "init": [ { "text": "unimplemented!()" } ],
  "generics": ["T1"],
  "generic": 1,
  "type": "T1"
}
```

## In-memory form

`cpp2rust` mirrors the Rust IR in C++ structs, defined in
`cpp2rust/converter/translation_rule.h`: `ParseExprRuleJSON` reads an entry
into an `ExprRule` and `ParseTypeRuleJSON` into a `TypeRule`.

- In an `ExprRule` the name-keyed `params` map becomes a positional vector:
  parameter `aN` is entry N. The `ret` parameter is kept apart, in the field
  `ret`.
- A `Bound` holds the `self` type, the trait name, all the arguments of the
  trait (`types`) and, apart, the numbers of those arguments that are plain
  generic parameters (`args`).
- A `TypeRule` holds the `TypeInfo` of the mapped type, the `initializer`
  fragments, the `bounds`, and the `defaulted` spellings.
- The top-level `generics` list is not read.
- A rule supports at most 9 generic parameters (`kMaxGenerics`).

The entry of a rule is taken from `ir_unsafe.json` of its directory; when the
refcount model is selected and `ir_refcount.json` of the directory has an entry
of that name, that one is taken instead. How the converter picks the rules of a
translation unit from the index and matches them is covered in
[Loading and Matching](./loading.md).
