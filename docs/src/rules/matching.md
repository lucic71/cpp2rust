# The Matching Engine

[Loading](./loading.md) appends the source rules to the translation unit, so
each rule is a Clang declaration: a function, a function template, a variable,
a typedef or an alias template. Matching works on those declarations and on the
AST of the user's code. No strings are compared. In short:

- An expression rule matches a use when Clang can deduce the template
  parameters of the rule from the operands of the use, and the expression that
  the rule returns, instantiated with them, resolves to the same declaration as
  the use.
- A type rule matches a type when Clang can deduce the template parameters of
  the alias from the type.
- The template parameters named `T1`, `T2`, ... are what the target sees as
  `T1`, `T2`, ...

## When a rule is consulted

The converter asks for an expression rule when it translates:

- a call: free function, member function, overloaded operator, call through a
  conversion function;
- a C++20 comparison that Clang rewrote (`a != b` from `operator==`, `a < b`
  from `operator<=>`), with the two operands as written;
- a construction, a braced initialization of a class, the initializer list
  object that a braced list creates;
- a member access, including members that are object-like macros such as
  `st_mtime`;
- a reference to a declaration: a global variable, an enum constant, a
  function whose address is not taken;
- an integer literal that comes from a macro (`EAGAIN`).

It asks for a type rule whenever it prints a C++ type, and to decide properties
of a type (whether it maps to a pointer, which traits it derives, its default
value).

Uses that never match:

- Anything whose callee, constructor, member or referenced declaration is
  defined in the user's code.
- A user-defined class, struct, union or enum as a type, and typedefs of them.
- Builtin operators on scalars and pointers (`a + b`, `*p`, `p[i]`): they refer
  to no declaration.
- Type-dependent expressions inside templates. Only instantiations are
  translated.

## Candidates

The registry stores rules in two hash tables. The key only narrows the search;
[matching proper](#matching-an-expression-rule) decides.

Expression keys, for rules and uses alike:

| What | Key |
| --- | --- |
| member of a class or class template | (class template, member name) |
| constructor or conversion function | (class template) |
| destructor | (class template, destructor name) |
| free function, variable, enum constant | (name), without its namespace |
| operator on dependent or builtin operands | (operator name) |
| macro | (macro name) |
| braced initialization of a class | (class template), as a constructor |

The key of a rule is the key of the expression it returns. A function rule must
have a body that is exactly one `return` statement; a variable rule
(`int (*f1)(int, int, ...) = fcntl;`) is keyed by its initializer. A rule that
returns `T(args...)` for a dependent `T`:

- if `T` is a template parameter, is a candidate for every construction of a
  library class;
- if `T` is a member type of a class template, is keyed by the constructor of
  each class that the member type can name.

A use is looked up under its own key, and also:

- a member use, under the bare member name, so that a rule written on a
  dependent operand is found: `return ++a0;` with `a0` of type `T1 &` is
  keyed by the name `operator++` alone, and is a candidate for `++it` on any
  library iterator class;
- a construction of a library class, under the any-constructor key above.

Type keys:

| Type | Key |
| --- | --- |
| class, class template specialization, or a pointer or reference to one | the class template (or the class) |
| enum | the enum |
| anything else (`int`, `char *`, `int[4]`) | the canonical type itself |

A type rule is keyed by its pattern. A pattern that is a bare template
parameter (`using t4 = It;`) is a candidate for every library class. A pattern
that is a member type of a class template is keyed by the class that qualifies
it, and also by the implementation-internal classes that the member can resolve
to. A use is looked up under the key of its canonical type, and, when it is
spelled with a member typedef, under the class that owns the typedef.

## Matching an expression rule

A candidate is matched against a use in four steps:

1. **Resolve the use** to what it refers to: the declaration that the call
   calls, the constructor, the member, the referenced declaration, the macro
   name, or, for a braced initialization, the class. Implicit casts,
   temporaries, elided copies and explicit casts around the use are ignored.
2. **Collect the operands** of the use: the object of a member call or member
   access first, as an lvalue of the class type (a pointer receiver `p->f()`
   counts as `*p`), then the arguments. Trailing default arguments that the
   rule has no parameter for are dropped.
3. **Deduce** the template arguments of the rule from the operands, exactly as
   if the rule were called with them. If deduction fails the rule does not
   match.
4. **Substitute** them into the expression that the rule returns and resolve
   it. The rule matches if the result is the same declaration as the one that
   the use refers to.

So overloads are told apart by Clang's own overload resolution, applied to the
body of the rule. Take a member function with an overload for `const T &` and
one for `T &&`, and one rule for each, whose parameter has that type. For an
lvalue argument, deduction already fails for the `T1 &&` rule. For an rvalue
argument, the `const T1 &` rule deduces, but its expression resolves to the
other overload, and the rule is rejected. A rule author controls which overload
a rule stands for through the parameter types and the expression of the source
rule, not through its name or key.

Rules that are not templates skip steps 3 and 4: the returned expression must
refer to the same declaration as the use and, when both are calls, have the same
number of arguments with the same types. Variable rules only compare the
declaration:

```c
// rules/fcntl/src.c
int (*f1)(int, int, ...) = fcntl;   // matches every use of fcntl
int f3(void) { return O_CREAT; }    // matches the literal that O_CREAT expands to
```

### Template parameters that operands cannot give

Some parameters cannot be deduced from the operands, for example a type or an
integer that the use writes as an explicit template argument and that no
parameter type mentions. Before deduction the converter fills the leading
template parameters of the rule, in order, from:

- the return type of the rule against the type of the use;
- the explicit template arguments that the rule writes on its callee against
  the template arguments of the function that the use calls;
- parameters whose type is a member type of a class template against the
  operand;
- the explicit template arguments written at the use, including integers.

It stops at the first parameter it cannot fill, or at a parameter pack; the
rest is left to deduction.

### Checks after a match

- The rule must be callable with the operands of the use, by overload
  resolution. If it is not, translation stops:
  `matched rule is not callable with the use`. This catches a rule whose
  parameter types are narrower than what its body accepts.
- If the expression of a rule that is not a template refers to nothing
  matchable, an assertion fails: `unhandled declaration in rule body`.

### Several matching rules

When more than one candidate matches, the winner is, in this order:

1. the rule that consumes fewer operands of the use, so a rule that only
   matches thanks to default arguments of the use loses to one written for the
   arguments as given;
2. a rule that is not a template over a template;
3. between templates, the more specialized one by C++ partial ordering.

If none of these decides, translation stops:
`use matches several rules, none more specialized`, with a dump of the use and
of both rules. Two rules with identical source signatures and expressions always
end here. Rules for different standards do not conflict, since only one of them
is loaded.

## Matching a type rule

Type rules are typedefs and alias templates. Spelling matters: a rule can ask
for a typedef by name.

```cpp
typedef size_t t2;                                   // rules/cstddef
typedef int t90;                                     // rules/builtin_types
```

The type is first stripped of sugar down to the outermost typedef, then:

- A rule that is not a template and whose pattern is a typedef matches only a
  type spelled with that same typedef (`t2` matches `size_t`, not
  `unsigned long`).
- A rule that is not a template and whose pattern is not a typedef matches only
  a type that is not spelled with a typedef and is the same type, ignoring
  qualifiers (`t90` matches `int`).
- An alias template whose pattern is a member type of a class template matches
  a type spelled with a member typedef of that name whose class deduces the
  template parameters. If the type is not spelled that way, it still matches
  when all template parameters of the rule appear directly as arguments of the
  qualifying class, taking their defaults, and the member then names the same
  type.
- Any other alias template matches a type that is not spelled with a typedef
  and from which the template parameters can be deduced. A pattern that is a
  bare template parameter also accepts typedef spellings.
- Template parameters that deduction leaves open take their default arguments;
  if a default does not apply (an `enable_if` that fails), the rule does not
  match.

Typedefs are peeled in this order:

1. If the type is spelled with a user-defined typedef, or with a typedef that
   is internal to the library (private, or with a reserved name such as
   `__foo`), the rules that are not templates are tried on that spelling first.
2. Those typedefs are then skipped, one at a time, down to the first public
   library typedef or to the underlying type. A user-defined class, enum or
   union ends the search here with no rule.
3. All candidates are tried on the result.
4. If nothing matches and the result is still spelled with a library typedef,
   the search restarts from the canonical type.

Verified with `-std=c++23`, unsafe model:

```cpp
typedef unsigned long word;
unsigned long m = 1;                   // let mut m: u64
word w = 3;                            // let mut w: u64
uint8_t byte = 4;                      // let mut byte: u8
```

When several type rules match: a rule that is not a template wins over a
template; between two alias templates, the one whose pattern is an instance of
the other's wins. Otherwise translation stops:
`type matches several rules, none more specialized`.

A type rule whose target is just one of its generics (`fn t10<T1>() -> T1`) is
transparent: the result is the rule of the type bound to that generic, with
that rule's bindings.

## Bindings

A match binds the template parameters of the source rule to template arguments:
types, integers, or a pack. The binding of generic `n` is the argument of the
template parameter that is literally named `Tn`. Parameters with any other name
(`It`, unnamed `enable_if` parameters) take part in matching but are invisible
to the target.

### Generics that only the target has

A target may declare a generic that the source does not have and use it as the
type of a parameter.

For a call or a construction, such a generic is bound to what is passed to the
parameters of that type: the C++ parameter type (`const int &`), or the object
type (`int`) if C++ code cannot tell the difference. It is the reference type if
any of these holds:

- the object type is not trivially copyable;
- a bound of the rule mentions the type and either the type is not a scalar or
  pointer and the trait has a loaded requirement, or the bound also mentions
  another user-defined type;
- the rule returns that generic, unless the converter knows the result is only
  read;
- the parameter is a reference to non-const, unless the type is scalar and the
  arguments are distinct local variables.

A generic that is neither a source parameter nor the type of a parameter must
be the argument of a bound on an iterator generic (a trait whose name ends in
`Iterator`, or `CppArray`); it is then the element type of that iterator: the
pointee of a pointer, the element of an array, else the `value_type` of the
iterator traits of the type.

## Instantiating a target type

The Rust type of a type rule is a string with `T1`...`T9` in it. Each `Tn` is
replaced by the translation of its binding:

- a type is translated recursively, through the type rules again;
- a reference type becomes a marker, `LvalueRef<i32>`,
  `LvalueRef<Const<i32>>`, `RvalueRef<i32>`;
- an integer becomes its value, other values the translation of the constant.

The replacement is textual and takes any `T` followed by one digit, so target
type strings must not contain such a pair for another reason, and type rules
are limited to nine generics.

If the type ends in generics that are template parameters with default
arguments, and the use takes those defaults, the shorter spelling, without
those generics, is used.

A type rule whose target type is `libcc2rs::IgnoreRule` matches but is not used
to print the type, which is then translated structurally.

The default value of a mapped type is the body of its type rule (the `init`
fragments), with generics substituted the same way.

## When nothing matches

There is no diagnostic at translation time. The converter falls back to
translating the construct as if it were user code, and the output does not
compile: a library function is called under its name with a numeric suffix, and
a library type is spelled as a mangled form of its C++ name. Neither is defined
in the output. An undefined name of this shape in the generated Rust means a
missing rule, or a rule that was not loaded or did not match.

The exceptions are fatal:

- a builtin type with no type rule: `no type rule for builtin type: ...`;
- a braced initialization or initializer list of a library class with no rule
  fails an assertion.

A rule whose target is declared in an `extern "C"` block and whose use refers
to a declaration of a system header is not expanded either: the call is emitted
as a direct call, `libc::fcntl(...)` for `int (*f1)(int, int, ...) = fcntl;`.
