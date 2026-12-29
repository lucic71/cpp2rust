# Type Mappings

The table gives the spelling of each C++ type in both models, before any
refcount boxing (see [Boxing](./boxing.md)). `T` stands for the translated
inner type. "By rule" means the converter has no spelling of its own: the
text comes from the Rust target of a type rule, and the value shown is what
the current rules produce.

| C++                              | Unsafe model                         | Refcount model                                       |
| -------------------------------- | ------------------------------------ | ---------------------------------------------------- |
| `bool`, `int`, `double`, ...     | by rule (`bool`, `i32`, `f64`, ...)  | by rule, same                                        |
| `char`                           | by rule (`libc::c_char`)             | by rule (`i8`)                                       |
| `size_t` and other typedefs      | by rule (`usize`), else desugared    | same                                                 |
| `T[N]`                           | `[T; N]`                             | `[T; N]` unboxed, `Box<[T]>` in a field or a `Value` |
| `T[]`                            | `[T; 0]`                             | `Box<[T]>`                                           |
| `struct S`                       | `S`                                  | `S`                                                  |
| `enum E`                         | `E`, an alias of its underlying type | same                                                 |
| `T *`                            | `*mut T`                             | [`Ptr<T>`](../../runtime/rc.md#values-and-pointers)  |
| `const T *`                      | `*const T`                           | `Ptr<T>`                                             |
| `T &`, `T &&` (variable)         | `*mut T`, `*const T` for `const T &` | `Ptr<T>`                                             |
| `T &`, `T &&` (parameter, return) | `LvalueRef<T>`, `RvalueRef<T>`      | same                                                 |
| `const T &` (parameter, return)  | `LvalueRef<Const<T>>`                | same                                                 |
| `Abstract *`                     | `*mut dyn Abstract`                  | [`PtrDyn<dyn Abstract>`](../../runtime/ptr-dyn.md)   |
| `void *`                         | by rule (`*mut ::libc::c_void`)      | [`AnyPtr`](../../runtime/void.md)                    |
| `R (*)(A)`                       | `Option<unsafe fn(A) -> R>`          | [`FnPtr<fn(A) -> R>`](../../runtime/fn-ptr.md)       |
| `int S::*`                       | `DataMemberPointer`                  | `DataMemberPointer`                                  |
| `va_list`                        | `*const VaArg`                       | `Ptr<VaArg>`                                         |
| lambda closure type              | `FnPtr<fn(A) -> R>`                  | `FnPtr<fn(A) -> R>`                                  |
| generic lambda closure type      | `FnPtr<Generic>`                     | `FnPtr<Generic>`                                     |
| `std::vector<T>` and other library types | by rule (`CxxVector<T>`)     | by rule (`CxxVector<T>`)                             |

Pointers to member functions are not supported.

## Built-in types

The converter has no fallback for a built-in type. Every built-in type that a
program uses needs a type rule, and a missing one is fatal: `no type rule for
builtin type: <name>`. With the current rules, on x86-64 Linux:

```cpp
int f(char c, signed char sc, unsigned char uc, short s, unsigned u, long l,
      unsigned long ul, long long ll, float fl, double d, bool b, size_t z,
      uint8_t u8, wchar_t w);
```

```rust
// unsafe
pub unsafe fn f_0(
    mut c: libc::c_char, mut sc: i8, mut uc: u8, mut s: i16, mut u: u32, mut l: i64,
    mut ul: u64, mut ll: i64, mut fl: f32, mut d: f64, mut b: bool, mut z: usize,
    mut u8: u8, mut w: i32,
) -> i32
// refcount: the same, except
    mut c: i8,
```

The converter itself hardcodes the character type in one case, string
literals, where it must agree with the rule for `char`: `libc::c_char` in the
unsafe model and `i8` in the refcount model.

```cpp
const char *str = "hi";
char buf[4] = "abc";
```

```rust
// unsafe
let mut str: *const libc::c_char = c"hi".as_ptr();
let mut buf: [libc::c_char; 4] = std::mem::transmute(*b"abc\0");
// refcount
let mut str: Ptr<i8> = Ptr::<i8>::from_string_literal(b"hi");
let mut buf: [i8; 4] = b"abc\0".map(i8::from_byte);
```

## User-defined types

A record is spelled by its Rust name (see [Naming](./naming.md)). No rule is
involved, and the converter does not register user types with the rules. A
library type instantiated with a user type, such as `std::vector<Item>`, is
translated by matching the rule for `std::vector<T1>` and substituting the
converter's spelling of `Item` for `T1`: `CxxVector<Item>`. The Rust type
that a rule maps to must therefore accept any translated user class as a
type argument, subject to the trait bounds the rule declares (see
[Requirement impls](./traits.md#requirement-impls)).

An enum is not a Rust `enum`. It is an alias of its underlying integer type
and one constant per enumerator, named `<Enum>_<Enumerator>`:

```cpp
enum Color { Red, Green = 5 };
enum class Mode : unsigned char { A, B };
Color c = Green;
```

```rust
pub type Color = u32;
pub const Color_Red: Color = 0;
pub const Color_Green: Color = 5;
pub type Mode = u8;
pub const Mode_A: Mode = 0;
pub const Mode_B: Mode = 1;
let mut c: Color = Color_Green;
```

## Arrays

In the unsafe model a constant array is `[T; N]` everywhere.

In the refcount model a constant array is `[T; N]` only for a local variable
that no pointer is made to. In a field, in a `Value`, or as an element of
another array it is `Box<[T]>`, dropping the length: `Ptr<T>` carries only
the element type, not `N`, so a `[T; N]` could not be pointed to without a
`Ptr` per length. The length is kept in the `#[array_len(N)]` attribute of a
field.

```cpp
int a[3] = {1, 2, 3};       // only indexed
int arr2[3] = {1, 2, 3};    // decays to a pointer
int m[2][2] = {};
```

```rust
// refcount
let mut a: [i32; 3] = [1, 2, 3];
let arr2: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
let mut pa: Ptr<i32> = arr2.decay();
let m: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
    Box::<[_]>::from([0; 2]),
    Box::<[_]>::from([0; 2]),
])));
```

Array parameters decay to pointers as in C: `int arr[3]` is `*mut i32` or
`Ptr<i32>`. A reference to an array is a pointer to its first element in the
refcount model.

## Typedefs and qualifiers

Typedef names are looked up as type rules before being desugared, which is
how `size_t` maps to `usize` instead of the underlying `unsigned long`.

Constness appears in three forms: `*const` on unsafe-model pointers, the
`Const<T>` marker inside `LvalueRef<...>` in signatures, and a missing `mut`
on bindings. `Ptr<T>` has no const variant.

The [Pointers and References](./pointers.md) page covers how values of
pointer types are read and written.
