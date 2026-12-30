# Naming

The output is one flat Rust file and Rust has no overloading, so C++ names
are flattened and disambiguated when they are emitted.

## Records and enums

Records and enums are named by `Printer::ToRustName` from their qualified C++
spelling:

| In the C++ spelling                                         | Becomes |
| ----------------------------------------------------------- | ------- |
| `::`                                                        | `_`     |
| `*`                                                         | `ptr`   |
| `&`                                                         | `ref`   |
| `[`, `]`                                                    | `arr`   |
| `-`                                                         | `neg`   |
| any other non-alphanumeric character (`<`, `>`, `,`, space) | `_`     |

So `ns::Foo` is `ns_Foo`, the specialization `Box<int>` is `Box_int_`, and a
struct `Level1` nested in `Level0` is `Level0_Level1`. The same name is used
for the struct, its `impl` blocks, and every mention of the type.

A record whose name, ignoring trailing underscores, is `Ptr`, `Value` or
`Box` gets one more trailing underscore (`Ptr_`, `Value__`), so it cannot
collide with the runtime's `Ptr` and `Value` or with Rust's `Box`.

A record or enum declared in a function body or in an anonymous namespace
gets the same numeric suffix as functions do (`Hidden_0`, `Local_9`).

An anonymous struct, union, or enum is named `anon_N`, with a number from the
same counter. In C, an anonymous tag that is only reachable through a
typedef (`typedef struct { ... } Point;`) is emitted as `Point_struct` (or
`Point_enum`), because C keeps tags and ordinary identifiers in separate
namespaces and `Point` may already be a variable or function.

Enumerators are constants named `<Enum>_<Enumerator>` (`Color_Green`,
`anon_3_AnonB`).

## Keywords

Names that are Rust keywords get a trailing underscore: a variable `type`
becomes `type_`, and `gen` becomes `gen_`. The same applies to a keyword
followed only by underscores, so a C++ identifier that was already `type_`
becomes `type__` and cannot collide with the renamed `type`. A name that
consists only of underscores gets one more.

## Functions and globals

Free functions and global variables get a numeric suffix (`counter_0`,
`bump_6`, `bump_7`) from one process-wide counter, in order of first
appearance. The key is the mangled name, which keeps overloads apart, plus
the source location for names with internal linkage, which keeps same-named
`static` functions from different files apart. Static data members are named
the same way, without the class name (`Item::count` is `count_4`). A
user-defined literal operator is `operator_literal_<suffix>` with the numeric
suffix of a function (`operator""_km` is `operator_literal__km_5`).

Unnamed parameters are `_a<index>` (`_a0`). When the expansion of a parameter
pack gives several parameters the same name, each gets its index appended.
The entry point is always `main_0`, wrapped by a generated `main`.

## Methods

A method keeps its C++ name inside the `impl` of its class. If the class
declares several methods with that name, each gets the 1-based index of its
declaration among the methods and method templates of the class. A
specialization of a method template has the index of the template, followed
by its template arguments:

```cpp
struct Item {
  static int count;
  int i;
  Item();                 // 1
  Item(int i);            // 2
  Item(const Item &o);    // 3
  template <typename U> Item(U a, U b);              // 4
  ~Item();                // 5
  auto operator<=>(const Item &o) const = default;  // 6
  explicit operator bool() const;                   // 7
  operator int() const;   // 8
  int f(int a);           // 9
  int f(double a);        // 10
  template <typename U> U g(U u);                    // 11
  ...
  int single();
};
```

```rust
// unsafe
pub unsafe fn f_9(this: LvalueRef<Self>, mut a: i32) -> i32
pub unsafe fn f_10(this: LvalueRef<Self>, mut a: f64) -> i32
pub unsafe fn g_11_int(this: LvalueRef<Self>, mut u: i32) -> i32
pub unsafe fn g_11_double(this: LvalueRef<Self>, mut u: f64) -> f64
pub unsafe fn single(this: LvalueRef<Self>) -> i32
```

The template arguments are spelled with the name mangling of records above,
from the C++ spelling of a type argument or the value of an integral one.

### Constructors

Constructors are named `constructor_N`. For a constructor written in the
class, `N` is its 1-based position among the declarations written in the
class that are constructors or constructor templates. Implicit constructors
come after the `D` written ones: the default constructor is
`constructor_<D+1>`, the copy constructor `constructor_<D+2>` and the move
constructor `constructor_<D+3>`. `Holder`, which declares none, has
`constructor_1` (default), `constructor_2` (copy) and `constructor_3` (move).

A specialization of a constructor template is `constructor_N_M`, where `N`
is the position of the template and `M` numbers its specializations in order
of first use. `Item(1, 2)` above is `constructor_4_1`.

The constructors that do not follow this scheme, variadic constructors and
the constructors of unions and abstract classes that are not default, copy
or move constructors, are named `construct`, or `construct_N` when the class
has several.

### Special members

| C++ member                | Rust name                                |
| ------------------------- | ---------------------------------------- |
| copy assignment operator  | `copy_assign`                            |
| move assignment operator  | `move_assign`                            |
| destructor                | `destroy` (in `impl Destructible`)       |
| copy of a lambda          | `copy_from`                              |
| move of a lambda          | `move_from`                              |

`copy_assign` and `move_assign` are used whether the operator becomes the
trait method or stays an inherent method, as long as the class has only one
operator of that kind and no other method with that name; otherwise the
operator is named `operator_assign`, with the method index when overloaded.
[Traits](./traits.md) says when the operator becomes the trait method.

### Operators

| C++ operator       | Rust name                          |
| ------------------ | ---------------------------------- |
| `==` `!=`          | `operator_eq` `operator_ne`        |
| `<` `>` `<=` `>=`  | `operator_lt` `operator_gt` `operator_le` `operator_ge` |
| `<=>`              | `operator_cmp`                     |
| binary `+` `-` `*` `/` `%` | `operator_add` `operator_sub` `operator_mul` `operator_div` `operator_rem` |
| unary `+` `-` `*` `&` | `operator_pos` `operator_neg` `operator_deref` `operator_addr` |
| binary `&` `\|` `^`, unary `~` | `operator_bitand` `operator_bitor` `operator_bitxor` `operator_bitnot` |
| `<<` `>>`          | `operator_shl` `operator_shr`      |
| `!` `&&` `\|\|` `,` | `operator_not` `operator_and` `operator_or` `operator_comma` |
| `=`                | `operator_assign` (see above)      |
| `+=` `-=` `*=` `/=` `%=` `^=` `&=` `\|=` `<<=` `>>=` | the binary name plus `_assign`, e.g. `operator_add_assign`, `operator_shl_assign` |
| prefix `++` `--`   | `operator_inc` `operator_dec`      |
| postfix `++` `--`  | `operator_post_inc` `operator_post_dec` |
| `->`               | `operator_arrow`                   |
| `()`               | `operator_call`                    |
| `[]`               | `operator_index`                   |
| `new` `delete` `new[]` `delete[]` | `operator_new` `operator_delete` `operator_new_arr` `operator_delete_arr` |

Two operators of a class with the same C++ name are overloads of each other,
so a class with both the prefix and the postfix `++` has, for example,
`operator_inc_16` and `operator_post_inc_17`, and likewise for a unary and a
binary `-`.

A conversion operator is `to_<type>`, where `<type>` is the unsafe-model
spelling of the target type made into an identifier (`to_bool`, `to_i32`).
When the class has a method with that name, the operator is
`operator_<type>` instead, from the C++ spelling of the type. When two
conversion operators of a class get the same name, the method index is
appended.

## Other generated names

| Name                         | Meaning                                                     |
| ---------------------------- | ----------------------------------------------------------- |
| `this`                       | the object parameter of a method or constructor             |
| `this_`                      | the lambda capture of `this` or `*this`                     |
| `self`                       | an unnamed explicit object parameter                        |
| `__return`                   | the storage of a class object returned by value             |
| `__args`                     | variadic arguments; the tuple of a requirement method       |
| `__tmp_N`                    | a temporary; also loop variables of element-wise array code |
| `_dtor_<name>`               | the destructor guard of the variable `name`                 |
| `__decomp_N`                 | the hidden variable of a structured binding                 |
| `__static`                   | a global with a destructor, inside its initializer          |
| `__o`, `__p`, `__v`, `__s`, `__i`, `__idxN`, `__rhs` | locals of emitted helper blocks and closures |
| `__empty`                    | the field of an empty struct in the unsafe model            |
| `OrphanRuleMarker`           | a unit struct used as a type argument of requirement impls  |
| `__cpp2rust_init_globals`    | the function that initializes globals                       |
| `'loop_`, `'for_body`, `'switch`, `'__entry` | labels of loops, `switch` statements and `goto` blocks |
