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

The part of a rule directory is an object with four fields:

```json
{
  "signatures": { "f13": { ... }, ... },
  "c": { "<key>": [ <rule>, ... ], ... },
  "cpp": { "<key>": [ <rule>, ... ], ... },
  "requirements": { "<Trait>": [ <requirement>, ... ], ... }
}
```

`c` holds the rules of `src.c` parsed as C. `cpp` holds the rules of `src.c`
parsed as C++, of `src.cpp`, and of the `src_*.cpp` files. Both map a
[key](./preprocessors.md#keys) to the list of rules that have it.

A rule entry, here of `rules/array/src_until_cxx20.cpp`:

```json
{
  "dir": "array",
  "name": "f18",
  "requires": ["std/array"],
  "since": 11,
  "until": 20,
  "text": "template <typename T1, std::size_t T2>\nbool f18(const std::array<T1, T2> &a0, const std::array<T1, T2> &a1) {\n  return a0 >= a1;\n}\n"
}
```

- `dir`: the name of the rule directory.
- `name`: the rule name.
- `text`: the source text of the declaration.
- `requires` (optional): keys that the translation unit must use as well for the
  rule to be loaded (see [`requires`](./preprocessors.md#requires)).
- `since` (C++ only): the first C++ standard that the rule is loaded for, as a
  number: 11, 14, 17, 20, 23, 26. A rule of `c` has no `since`.
- `until` (optional): the first C++ standard that the rule is no longer loaded
  for.

A rule is loaded for an input compiled as C++S if `since <= S` and, when there
is an `until`, `S < until`.

`signatures` maps the name of each expression rule of the directory to how C++
passes its parameters. It is only read by `rule-preprocessor`, and it is not
merged into `c.json` and `cpp.json`. For
`std::pair<T1, T2> &f13(std::pair<T1, T2> &dst, const std::pair<T1, T2> &src)`
of `rules/pair/src.cpp`:

```json
"f13": {
  "params": [
    { "passing": "lvalue_ref", "types": ["t1"] },
    { "passing": "const_lvalue_ref", "types": ["t1"] }
  ],
  "returns_ref": true
}
```

- `passing`: `value`, `lvalue_ref` (`T &`), `const_lvalue_ref` (`const T &`), or
  `rvalue_ref` (`T &&`). A parameter pack has the passing of its pattern.
- `types` (optional): the names of the type rules, declared earlier in the same
  file, of the class of the parameter (`t1` is `std::pair<T1, T2>`), or of the
  member type that the parameter is of.
- `returns_ref`: whether the return type of the rule is a reference.

A requirement entry, here one of the two of `ThreeWayComparable`, from
`rules/requirements/cmp-cxx20.cpp`:

```json
{
  "namespace": "cpp2rust_concepts",
  "since": 20,
  "text": "namespace ThreeWayComparable {\ntemplate <class Self> void check(Self &a) {\n  return EqualityComparable::check<Self>(a),\n         PartiallyOrderedWith::check<Self, Self>(a, a);\n}\n}\n",
  "uses": ["EqualityComparable", "PartiallyOrderedWith"]
}
```

- `namespace`: `cpp2rust_requirements` or `cpp2rust_concepts`, the top-level
  namespace that the requirement is declared in.
- `text`: the source text of the requirement namespace.
- `since`, and `until` if there is one: as for rules.
- `uses`: the names of the other requirements that the text refers to. They are
  loaded before it.

The part of `rules/requirements/` has the same shape, with `c` and `cpp` empty
and no `signatures`.

## The merged index

`c.json` and `cpp.json` concatenate the lists of all the parts, key by key:

```json
{
  "common": "",
  "rules": { "<key>": [ <rule>, ... ], ... },
  "requirements": { "<Trait>": [ <requirement>, ... ], ... }
}
```

`rules` is the union of the `c` fields in `c.json` and of the `cpp` fields in
`cpp.json`. `requirements` is only in `cpp.json`. `common` is `#include` lines
for the headers of `rules/common/*.h`, a directory that does not exist at
present, so it is empty.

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

A requirement is wrapped as `namespace <namespace> {` `<text>` `}`. The text of a
rule or of a requirement must therefore be valid in that context, after the
whole input program, without the `#include`s of the file it came from.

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
        "receiver": [ { "placeholder": { "arg": 0, "access": "borrow" } } ],
        "body": [
          { "text": ".overflowing_mul(" },
          { "placeholder": { "arg": 1, "access": "borrow" } },
          { "text": ")" } ] } },
    { "text": "; *" },
    { "placeholder": { "arg": 2, "access": "borrow_mut" } },
    { "text": " = val; ovf" }
  ],
  "multi_statement": true,
  "params": {
    "a0": { "type": "i64" },
    "a1": { "type": "i64" },
    "a2": { "type": "*mut i64", "is_unsafe_pointer": true }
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
- `returns_place`: the body is a lone tail expression that is a field or an
  element of a parameter, possibly dereferenced, such as `a0.1`.

The fragment kinds, each an object with one field:

- `{"text": "..."}`: literal Rust source, emitted verbatim.
- `{"placeholder": {...}}`: a use of parameter `aN`; the converter substitutes
  the translated argument. Its fields:
  - `arg`: the parameter index N.
  - `access`: `borrow`, `borrow_mut`, `move`, or `take` (see
    [the preprocessor](./preprocessors.md#phase-1-syntactic) for how each is
    decided). `take` is the argument of `move_constructed`.
  - `is_index_base`: the placeholder is the base of an index expression,
    `a0[...]`.
  - `by_ref`: the parameter is a Rust reference and this use is of the
    reference itself, not of the object.
  - `conditional`: the use is in a closure, a loop, a branch of an `if` or a
    `match`, or the right operand of `&&` or `||`, so it may be evaluated
    other than once.
- `{"generic": N}`: a use of generic parameter `TN`, replaced with the Rust type
  that it is bound to.
- `{"generic_call": {"generic": N, "method": "...", "args": [[...], ...]}}`: a
  call of an associated function of `TN`, `TN::method(args)` or
  `<TN>::method(args)`; each argument is a list of fragments.
- `{"method_call": {"receiver": [...], "body": [...]}}`: a method call split
  into the fragments of the receiver and those of the rest, so that the code
  generator can rewrite the pair (see [Rule Rewriting](./rewriting.md)).
- `{"ref_expr": {"prefix": "...", "setup": [...], "inner": [...]}}`: the
  reference that a body ends with, `&mut a0.0`, split into the `prefix` (`&`,
  `&mut`, `&raw const`, `&raw mut`) and the `inner` fragments of its operand. A
  reference parameter returned as is, `a0` in a rule returning `&mut T`, is a
  `ref_expr` too. The fragments before it are the statements that compute it;
  its optional `setup` holds the trailing `let` statements whose variables only
  the operand uses, e.g., `let __n = a0.len() - 1;` for `&mut a0[__n]`. See
  [Returning references](./writing-rules.md#returning-references).
- `{"ret": null}`: a use of the `ret` parameter. `ret.clone()` is a `ret`
  fragment as well.
- `{"va_args": null}`: a use of the `va` parameter, the expansion point of a
  variadic tail.

### Bounds

`bounds` lists every trait bound of the generic parameter list and of the
`where` clause; lifetime bounds are left out. For `rules/pair/tgt_unsafe.rs`

```rust
fn f17<const T1: usize, T2, T3>(a0: &mut (T2, T3)) -> *mut <(T2, T3) as TupleElement<T1>>::Type
where
    (T2, T3): TupleElement<T1>,
```

the entry has:

```json
"generics": ["T1", "T2", "T3"],
"bounds": [
  {
    "self": { "tuple": [ { "generic": 2 }, { "generic": 3 } ] },
    "trait": "TupleElement",
    "args": [ { "generic": 1 } ]
  }
]
```

and `T1: CopyConstructible` is
`{ "self": { "generic": 1 }, "trait": "CopyConstructible", "args": [] }`.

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
- `{"other": "..."}`: anything else, as source text.

The trait names of `bounds`, and those of the projections inside them, are what
selects the [requirements](./format.md#requirements) that are loaded with the
rule.

### TypeInfo

Every type in the Rust IR (in `params`, in `return_type`, and of a type rule)
is a `TypeInfo` object:

- `type`: the source text of the type. Lifetimes are removed from parameter and
  return types.
- `is_refcount_pointer`: the type is `Ptr<...>`, or a reference to one.
- `is_unsafe_pointer`: the type is `*mut` or `*const`, or a reference to one.
- `is_reference`: for a return type, it is `&` or `&mut`. For a parameter, the
  body passes `&aN` to `move_constructed`; `is_refcount_pointer` is then
  cleared.
- `reference_marker` (parameters only): `lvalue`, `lvalue_const`, `rvalue`, or
  `rvalue_const`, for a parameter of type `LvalueRef<T>`,
  `LvalueRef<Const<T>>`, `RvalueRef<T>`, or `RvalueRef<Const<T>>`, and their
  `...Unsafe` forms.
- `is_parameter_object` (parameters only): the type is `ParameterObject<...>`
  or `ParameterObjectUnsafe<...>`.
- `accepts_pointer` (parameters only): the parameter is a `&mut` that the body
  does nothing with but pass it to functions that are generic over
  `ObjectAccess` or `ObjectAccessUnsafe`.
- `generic` (parameters only): N, if the type of the parameter is exactly the
  generic parameter `TN`.
- `derives` (type rules only): the names of the traits that the mapped type
  implements (see [phase 2](./preprocessors.md#phase-2-semantic)).
- `elems` (type rules only): `{"kind": "vec", "type": "T"}` for `Vec<T>`, and
  `{"kind": "array", "type": "T"}` for `[T; N]` and `Box<[T]>`.

The two pointer flags are mutually exclusive.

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
fn t1<T1: DefaultConstructible, T2: DefaultConstructible>() -> (T1, T2) {
    (<T1>::default_constructed(), <T2>::default_constructed())
}
```

the entry is:

```json
"t1": {
  "init": [
    { "text": "(" },
    { "generic_call": { "generic": 1, "method": "default_constructed", "args": [] } },
    { "text": ", " },
    { "generic_call": { "generic": 2, "method": "default_constructed", "args": [] } },
    { "text": ")" }
  ],
  "generics": ["T1", "T2"],
  "bounds": [
    { "self": { "generic": 1 }, "trait": "DefaultConstructible", "args": [] },
    { "self": { "generic": 2 }, "trait": "DefaultConstructible", "args": [] }
  ],
  "type": "(T1, T2)",
  "derives": ["Cpp17InsertableFrom", "DefaultConstructible", "DefaultInitializable", "Destructible"]
}
```

(`derives` is cut short here.) And for `t5` of `rules/vector/tgt_unsafe.rs`,
which returns `CxxVector<T1, T2>`, where `T2` is the allocator:

```json
"defaulted": [
  { "generics": [2], "type": "CxxVector<T1>" },
  { "generics": [2, 1], "type": "CxxVector" }
]
```

## In-memory form

`cpp2rust` mirrors the Rust IR in C++ structs, defined in
`cpp2rust/converter/translation_rule.h`: `ParseExprRuleJSON` reads an entry
into an `ExprRule` and `ParseTypeRuleJSON` into a `TypeRule`.

- In an `ExprRule` the name-keyed `params` map becomes a positional vector:
  parameter `aN` is entry N. The `ret` parameter is kept apart, in the field
  `ret`.
- A `TypeRule` holds the `TypeInfo` of the mapped type and the `initializer`
  fragments.
- A rule supports at most 9 generic parameters (`kMaxGenerics`).

How the converter picks the rules of a translation unit from the index and
matches them is covered in [Loading and Matching](./loading.md).
