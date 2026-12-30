# Enums

An enum is not a Rust `enum`. It becomes a type alias of its underlying integer
type and one constant per enumerator, so every integer value is representable,
as in C. Given

```cpp
enum Color { RED, GREEN, BLUE };
enum class Mode : unsigned char { A = 1, B = 2 };
```

both models produce

```rust
pub type Color = u32;
pub const Color_RED: Color = 0;
pub const Color_GREEN: Color = 1;
pub const Color_BLUE: Color = 2;
pub type Mode = u8;
pub const Mode_A: Mode = 1;
pub const Mode_B: Mode = 2;
```

No trait impl is emitted for an enum: it has the impls of the integer type
(`ByteRepr`, the increment traits, `Default`, ...).

- The alias is the Rust type of the underlying type that clang computes
  (`u32` for `Color`, `u8` for `: unsigned char`, `bool` for `: bool`, whose
  constants are `true` and `false`).
- An enumerator is named `<Enum>_<enumerator>`, scoped or not, and is printed
  that way wherever it is used.
- An enum that has a type rule is not emitted; the rule's type is used.
- In C, an anonymous enum named only through a typedef
  (`typedef enum { ... } Tag;`) is emitted as `Tag_enum` with constants
  `Tag_enum_TAG_ZERO`, ...; in C++ it is `Tag`. An anonymous enum with no name
  at all is `anon_N` (see [Naming](./naming.md)).
- An enum declared inside a record is emitted before the record and carries the
  record's name: `Holder::Inner` is `Holder_Inner`, with constants
  `Holder_Inner_X`, ...

## Uses

```cpp
Color c;
Mode m = Mode::B;
c = GREEN;
c = static_cast<Color>(c + 1);
int v = arr[c] + arr[BLUE];
bool lt = c < BLUE;
bool eq = m == Mode::A;
int ci = c;
bool b = c;
```

```rust
// unsafe
let mut c: Color = 0_u32;
let mut m: Mode = Mode_B;
c = Color_GREEN;
c = (((c as i32) + (1)) as Color);
let mut v: i32 = ((arr[(c) as usize]) + (arr[(Color_BLUE) as usize]));
let mut lt: bool = ((c as i32) < (Color_BLUE as i32));
let mut eq: bool = ((m) == (Mode_A));
let mut ci: i32 = (c as i32);
let mut b: bool = (c != 0);
// refcount
let mut c: Color = <Color>::default();
let mut m: Mode = Mode_B;
c = Color_GREEN;
c = (((c as i32) + 1) as Color);
let mut v: i32 = (arr[(c) as usize] + arr[(Color_BLUE) as usize]);
let mut lt: bool = ((c as i32) < (Color_BLUE as i32));
let mut eq: bool = (m == Mode_A);
let mut ci: i32 = (c as i32);
let mut b: bool = (c != 0);
```

- Enum to integer and integer to enum are `as` casts, `(c as i32)` and
  `((i) as Color)`. An unscoped enum is promoted by C++ before arithmetic and
  comparison, hence `(c as i32) < (Color_BLUE as i32)`; a scoped enum is
  compared directly.
- In C an enumerator has type `int`, so it is printed as `(Color_GREEN as i32)`
  when it is used as an integer (`int i = GREEN;`), and as the bare constant
  when it initializes a value of the enum.
- In C, an integer cast to an enum whose operand is an enumerator of that same
  enum prints the constant alone: `(enum Color)RED` is `Color_RED`.
- An uninitialized or value-initialized enum variable holds the default of the
  underlying type: `0_u32` or `false` in the unsafe model, `<Color>::default()`
  in the refcount model.
- `++` and `--`, which C allows on an enum, are the integer increment methods,
  `c.postfix_inc()`, `c.prefix_inc()` (see
  [Increment and Decrement](../../runtime/inc-dec.md)).
- In the refcount model the address of an array element indexed by an enum
  casts the index: `&arr[c]` is
  `decay_copy(arr.as_pointer().bind_lvalue()).offset((c) as isize)`.
- A `switch` on an enum matches on the integer value, with one guard per
  `case`:

```cpp
switch (c) {
case RED:
  v = 1;
  break;
default:
  v = 3;
  break;
}
```

```rust
'switch: {
    match { (c as i32) } {
        __v if __v == (Color_RED as i32) => {
            v = 1;
            break 'switch;
        }
        _ => {
            v = 3;
            break 'switch;
        }
    }
};
```
