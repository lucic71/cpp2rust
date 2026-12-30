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
- a construction, a braced initialization of a class
  (`std::array<int, 2>{1, 2}`), a `std::initializer_list`;
- a member access, including a member name that is an object-like macro (the
  use is then keyed by the macro);
- a reference to a declaration: a global variable, an enum constant, a
  function whose address is not taken;
- an integer literal that comes from a macro (`O_CREAT`).

It asks for a type rule whenever it prints a C++ type, and to decide properties
of a type (which traits it derives, its default value, the bounds whose
requirements are instantiated).

Uses that never match:

- Anything whose callee, constructor, member or referenced declaration is
  defined in the user's code.
- A user-defined class, struct, union or enum as a type.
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
| rewritten comparison | (operator name) |
| macro | (macro name) |
| braced initialization of a class | (class template), as a constructor |

The key of a rule is the key of the expression it returns. A function rule must
have a body that is exactly one `return` statement; a variable rule
(`int (*f1)(int, int, ...) = fcntl;`) is keyed by its initializer. A rule that
returns `T(args...)` for a dependent `T`:

- if `T` is a template parameter, is a candidate for every construction of a
  library class;
- if `T` is a member type such as `typename std::vector<T1, T2>::iterator`, is
  keyed by the constructor of each class that the member type can name.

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
that is a member type (`typename std::vector<T1, T2>::size_type`) is keyed by
the class that qualifies it, and also by the implementation-internal classes
that the member can resolve to. A use is looked up under the key of its
canonical type, and, when it is spelled with a member typedef
(`std::vector<int>::size_type`), under the class that owns the typedef.

## Matching an expression rule

Take these rules and this use:

```cpp
// rules/vector/src.cpp
template <typename T1, typename T2 = std::allocator<T1>>
void f80(std::vector<T1, T2> &o, const T1 &value) {
  return o.push_back(value);
}

template <typename T1, typename T2 = std::allocator<T1>>
void f73(std::vector<T1, T2> &o, T1 &&value) {
  return o.push_back(std::move(value));
}
```

```cpp
void add(std::vector<int> &v, int floor) {
  v.push_back(floor);
  v.push_back(3);
}
```

1. **Resolve the use** to what it refers to: the declaration that the call
   calls (`std::vector<int>::push_back(const int &)`), the constructor, the
   member, the referenced declaration, the macro name, or, for a braced
   initialization, the class. Implicit casts, temporaries, elided copies and
   explicit casts around the use are ignored.
2. **Collect the operands** of the use: the object of a member call or member
   access first, as an lvalue of the class type (a pointer receiver `p->f()`
   counts as `*p`), then the arguments. Trailing default arguments that the
   rule has no parameter for are dropped. For the first call: `v`, `floor`.
3. **Deduce** the template arguments of the rule from the operands, exactly as
   if the rule were called with them: `T1 = int`,
   `T2 = std::allocator<int>`. If deduction fails the rule does not match.
4. **Substitute** them into the expression that the rule returns and resolve
   it. `f80` gives `o.push_back(value)` with a `const int &`, which calls
   `push_back(const int &)`: the same declaration as the use, so `f80` matches.
   For `f73` deduction already fails: `T1 &&` cannot take the lvalue `floor`
   with `T1 = int`. For `v.push_back(3)` it is the other way around: `f73`
   resolves to `push_back(int &&)`, which is what the use calls, and `f80`
   resolves to the other overload and is rejected.

The two calls are therefore translated by different rules (unsafe model):

```rust
CxxVector::push_back(
    (v.as_ptr() as *mut CxxVector<i32>).bind_lvalue(),
    (&mut floor).bind_lvalue_const(),
);
CxxVector::push_back_rvalue(
    (v.as_ptr() as *mut CxxVector<i32>).bind_lvalue(),
    (&mut (3)).bind_rvalue(),
);
```

So overloads are told apart by Clang's own overload resolution, applied to the
body of the rule. A rule author controls which overload a rule stands for
through the parameter types and the expression of the source rule, not through
its name or key.

Rules that are not templates skip steps 3 and 4: the returned expression must
refer to the same declaration as the use and, when both are calls, have the same
number of arguments with the same types. Variable rules only compare the
declaration:

```c
// rules/fcntl/src.c
int (*f1)(int, int, ...) = fcntl;   // matches every use of fcntl
int f3(void) { return O_CREAT; }    // matches the literal that O_CREAT expands to
```

A braced initialization of a class and a `std::initializer_list` are matched by
class instead of by declaration: a template rule matches when deduction
succeeds and the expression it returns initializes the same class template.

### Template parameters that operands cannot give

Some parameters cannot be deduced from the operands, for example the result
type of `std::make_unique<T1>(...)` or the `N` of `std::get<N>(t)`. Before
deduction the converter fills the leading template parameters of the rule, in
order, from:

- the return type of the rule against the type of the use;
- the explicit template arguments that the rule writes on its callee against
  the template arguments of the function that the use calls;
- parameters whose type is a member type
  (`typename std::vector<T1, T2>::const_iterator`) against the operand;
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
end here, and so do two rules that are not templates and match the same use.
Rules for different standards do not conflict, since only one of them is loaded.

## Matching a type rule

Type rules are typedefs and alias templates. Spelling matters: a rule can ask
for a typedef by name.

```cpp
typedef size_t t2;                                   // rules/cstddef
typedef int t90;                                     // rules/builtin_types
template <typename T1, typename T2 = std::allocator<T1>>
using t5 = std::vector<T1, T2>;                      // rules/vector
template <typename T1, typename T2 = std::allocator<T1>>
using t9 = typename std::vector<T1, T2>::size_type;  // rules/vector
```

The type is first stripped of sugar down to the outermost typedef, then:

- A rule that is not a template and whose pattern is a typedef matches only a
  type spelled with that same typedef (`t2` matches `size_t`, not
  `unsigned long`).
- A rule that is not a template and whose pattern is not a typedef matches only
  a type that is not spelled with a typedef and is the same type, ignoring
  qualifiers (`t90` matches `int`).
- An alias template whose pattern is a member type (`t9`) matches a type
  spelled with a member typedef of that name whose class deduces the template
  parameters (`std::vector<int>::size_type` gives `T1 = int`). If the type is
  not spelled that way, it still matches when all template parameters of the
  rule appear directly as arguments of the qualifying class, taking their
  defaults, and the member then names the same type.
- Any other alias template (`t5`) matches a type that is not spelled with a
  typedef and from which the template parameters can be deduced. A pattern that
  is a bare template parameter also accepts typedef spellings.
- Template parameters that deduction leaves open take their default arguments;
  if a default does not apply (an `enable_if` that fails), the rule does not
  match. This is how the rules keyed `*` select by iterator category.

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

With `-std=c++23`, unsafe model:

```cpp
typedef unsigned long word;
std::size_t n = a.size();              // let mut n: usize
unsigned long m = 1;                   // let mut m: u64
std::vector<int>::size_type k = 2;     // let mut k: usize
word w = 3;                            // let mut w: u64
uint8_t byte = 4;                      // let mut byte: u8
```

When several type rules match: a rule that is not a template wins over a
template; between two alias templates, the one whose pattern is an instance of
the other's wins. Otherwise translation stops:
`type matches several rules, none more specialized`.

A type rule whose target is just one of its generics (`fn t10<T1>() -> T1` for
`typename std::vector<T1, T2>::value_type`) is transparent: the result is the
rule of the type bound to that generic, with that rule's bindings.

## Bindings

A match binds the template parameters of the source rule to template arguments:
types, integers, or a pack. The binding of generic `n` is the argument of the
template parameter that is literally named `Tn`. Parameters with any other name
(`It`, unnamed `enable_if` parameters) take part in matching but are invisible
to the target.

### Generics that only the target has

A target may declare a generic that the source does not have, as an argument
of a bound on an iterator generic: a bound whose `Self` is a generic and whose
trait name ends in `Iterator`, or is `CppArray`. The generic is then the
element type of that iterator: the pointee of a pointer, the element of an
array, else `std::iterator_traits<It>::value_type`.

```cpp
// rules/algorithm/src.cpp
template <typename T1> void f1(T1 first, T1 last) {
  return std::sort(first, last);
}
```

```rust
// rules/algorithm/tgt_unsafe.rs
unsafe fn f1<T1: CppRandomAccessIterator<T2>, T2: LessThanComparable>(
    a0: ParameterObject<T1>,
    a1: ParameterObject<T1>,
) {
    ...
    let __at = |__i: isize| -> *mut T2 {
        Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const()).as_ptr()
    };
    ...
}
```

For `std::sort(v.begin(), v.end())` on a `std::vector<int>`, `T2` is `int`, and
for `std::sort(first, last)` on two `long *`, `T2` is `long`:

```rust
let __at = |__i: isize| -> *mut i32 {
let __at = |__i: isize| -> *mut i64 {
```

A generic of the target that is neither a template parameter of the source nor
an argument of a bound on a generic is rejected when the rule is registered
(see [Registering the rules](./loading.md#registering-the-rules)). One that is
an argument of a bound of another kind passes that check, but has no type: the
assertion `generic is neither bound by the src nor the element of an iterator`
fails when the target uses it.

## Instantiating a target type

The Rust type of a type rule is a string with `T1`...`T9` in it. Each `Tn` is
substituted by the translation of its binding:

- a type is translated recursively, through the type rules again, so
  `T1 = std::vector<int>` becomes `CxxVector<i32>` and
  `std::vector<std::vector<int>>` prints as `CxxVector<CxxVector<i32>>`;
- a reference type becomes a marker, `LvalueRef<i32>`,
  `LvalueRef<Const<i32>>`, `RvalueRef<i32>`;
- an integer becomes its value (`std::array<int, 4>` prints as
  `CxxArray<i32, 4>`), other values the translation of the constant.

The substitution is textual and takes any `T` followed by one digit, so target
type strings must not contain such a pair for another reason, and type rules
are limited to nine generics.

If the target type ends in generics that the pattern passes as template
arguments with default arguments, and the use takes those defaults, the shorter
spelling is used: the target of `t5` is `CxxVector<T1, T2>`, and
`std::vector<int>` prints as `CxxVector<i32>`.

A type rule whose target type is `libcc2rs::IgnoreRule` matches but is not used
to print the type, which is then translated structurally.

The default value of a mapped type is the body of its type rule (the `init`
fragments), with generics substituted the same way.

## When nothing matches

For most constructs there is no diagnostic at translation time. The converter
falls back to translating the construct as if it were user code, and the output
does not compile:

```cpp
std::iota(v.begin(), v.end(), 0);  // no rule for std::iota

std::size_t count(std::list<int> *l) { return l->size(); }  // nor for std::list
```

```rust
iota_1(
    ParameterObject::bind(&mut __tmp_0),
    ParameterObject::bind(&mut __tmp_1),
    0,
)
pub unsafe fn count_0(mut l: *mut std_list_int__std_allocator_int__) -> usize {
    return ((*(l).cast_const()).size() as usize);
}
```

Neither `iota_1` nor `std_list_int__std_allocator_int__` is defined in the
output. An undefined name of this shape in the generated Rust means a missing
rule, or a rule that was not loaded or did not match.

The exceptions are fatal:

- a builtin type with no type rule: `no type rule for builtin type: ...`;
- the construction of an object of a library class template, or of a library
  class that is not passed in registers, with no rule:
  `no rule for the constructor of a library class`, after a dump of the
  construction;
- a braced initialization or `std::initializer_list` of a library class with no
  rule fails an assertion.

A rule whose target is declared in an `extern "C"` block and whose use refers
to a declaration of a system header is not expanded either: the call is emitted
as a direct call. With `int (*f1)(int, int, ...) = fcntl;` and the unsafe
target `fn f1(a0: i32, a1: i32, ...) -> i32;`, `fcntl(fd, F_GETFL)` becomes

```rust
libc::fcntl(fd as i32, 3 as i32)
```
