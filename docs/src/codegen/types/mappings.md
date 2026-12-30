# Type Mappings

The table gives the spelling of each C++ type in both models, before any
refcount boxing (see [Boxing](./boxing.md)). `T` stands for the translated
inner type. "By rule" means the converter has no spelling of its own: the
text comes from the Rust target of a type rule, and the value shown is what
the rules of the repository produce.

| C++                                      | Unsafe model                         | Refcount model                                       |
| ---------------------------------------- | ------------------------------------ | ---------------------------------------------------- |
| `bool`, `int`, `double`, ...             | by rule (`bool`, `i32`, `f64`, ...)  | by rule, same                                        |
| `char`                                   | by rule (`libc::c_char`)             | by rule (`i8`)                                       |
| `size_t` and other typedefs              | by rule (`usize`), else desugared    | same                                                 |
| `T[N]`                                   | `[T; N]`                             | `[T; N]` unboxed, `Box<[T]>` in a field or a `Value` |
| `T[]`                                    | `[T; 0]`                             | `Box<[T]>`                                           |
| `struct S`                               | `S`                                  | `S`                                                  |
| `enum E`                                 | `E`, an alias of its underlying type | same                                                 |
| `T *`                                    | `*mut T`                             | [`Ptr<T>`](../../runtime/rc.md)                      |
| `const T *`                              | `*const T`                           | `Ptr<T>`                                             |
| `T &`                                    | `LvalueRef<T>`                       | same                                                 |
| `const T &`                              | `LvalueRef<Const<T>>`                | same                                                 |
| `T &&`                                   | `RvalueRef<T>`                       | same                                                 |
| `T (&)[N]`                               | `*mut [T; N]`                        | `Ptr<Box<[T]>>`                                      |
| `R (&)(A)`                               | as `R (*)(A)`                        | as `R (*)(A)`                                        |
| class `C` passed by value, see below     | `ParameterObject<C>`                 | same                                                 |
| `Abstract *`                             | `*mut dyn Abstract`                  | [`PtrDyn<dyn Abstract>`](../../runtime/ptr-dyn.md)   |
| `void *`                                 | `*mut` + by rule (`::libc::c_void`)  | [`AnyPtr`](../../runtime/void.md)                    |
| `R (*)(A)`                               | `Option<unsafe fn(A) -> R>`          | [`FnPtr<fn(A) -> R>`](../../runtime/fn-ptr.md)       |
| `int S::*`                               | `DataMemberPointer`                  | `DataMemberPointer`                                  |
| `va_list`                                | `*const VaArg`                       | `Ptr<VaArg>`                                         |
| `...` (variadic parameters)              | `__args: Box<[VaArg]>`               | same                                                 |
| lambda closure type                      | `FnPtr<fn(A) -> R>`                  | `FnPtr<fn(A) -> R>`                                  |
| generic lambda closure type              | `FnPtr<Generic>`                     | `FnPtr<Generic>`                                     |
| `std::vector<T>` and other library types | by rule (`CxxVector<T>`)             | by rule (`CxxVector<T>`)                             |

A pointer to a member function stops the translation with `pointers to
member functions are not supported`.

## Built-in types

The converter has no fallback for a built-in type. Every built-in type that a
program uses needs a type rule, and a missing one is fatal: `no type rule for
builtin type: <name>`. With the rules of the repository, on x86-64 Linux:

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
let mut str: Ptr<i8> =
    decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"hi").bind_lvalue_const());
let mut buf: [i8; 4] = b"abc\0".map(i8::from_byte);
```

## References

A reference to an object is a marker type over a pointer to the object:
`LvalueRef<T>` for `T &` and `RvalueRef<T>` for `T &&`. The qualifiers of the
referred type are markers too, `Const<T>` and `Volatile<T>`, nested as
`Const<Volatile<T>>`. The same spelling is used for variables, fields,
parameters and return types, in both models:

```cpp
struct Holder { int &r; const S &cs; int *p; };
int &pick(int &a, int &b);
const S &same(const S &s);
int rdvol(volatile int &v, const volatile int &cv);
```

```rust
// unsafe
pub struct Holder {
    pub r: LvalueRef<i32>,
    pub cs: LvalueRef<Const<S>>,
    pub p: *mut i32,
}
pub unsafe fn pick_1(mut a: LvalueRef<i32>, mut b: LvalueRef<i32>) -> LvalueRef<i32>
pub unsafe fn same_2(s: LvalueRef<Const<S>>) -> LvalueRef<Const<S>>
pub unsafe fn rdvol_7(mut v: LvalueRef<Volatile<i32>>, cv: LvalueRef<Const<Volatile<i32>>>) -> i32
```

A reference is created with `bind`, from a pointer to the object:

```cpp
S s{1};
S &rs = s;
const S &crs = s;
S &&rrs = S{2};
```

```rust
// unsafe
let mut rs: LvalueRef<S> = <LvalueRef<S>>::bind(&mut s);
let crs: LvalueRef<Const<S>> = <LvalueRef<Const<S>>>::bind(&s);
temporary!(__tmp_0: S = ZeroInitialization::zero_init());
let mut rrs: RvalueRef<S> = <RvalueRef<S>>::bind(temporary!(__tmp_0 = S { x: 2 }));
// refcount
let rs: LvalueRef<S> = <LvalueRef<S>>::bind(s.as_pointer());
let crs: LvalueRef<Const<S>> = <LvalueRef<Const<S>>>::bind(s.as_pointer());
temporary!(__tmp_0: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
let rrs: RvalueRef<S> =
    <RvalueRef<S>>::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(S { x: 2 }))));
```

The object parameter of a method is a reference too, `this: LvalueRef<Self>`
or `this: LvalueRef<Const<Self>>` for a `const` method. A constructor
receives the storage to initialize as a pointer instead, `this: *mut Self` or
`this: Ptr<Self>`.

References to arrays and to functions are not markers. A reference to an
array is a pointer to the array, and a reference to a function is spelled as
the pointer to that function:

```cpp
int arrr(int (&arr)[3]);
int twice(int (&f)(int));
```

```rust
// unsafe
pub unsafe fn arrr_4(arr: *mut [i32; 3]) -> i32
pub unsafe fn twice_5(f: Option<unsafe fn(i32) -> i32>) -> i32
// refcount
pub fn arrr_4(arr: Ptr<Box<[i32]>>) -> i32
pub fn twice_4(f: FnPtr<fn(i32) -> i32>) -> i32
```

The [Pointers and References](./pointers.md) page covers how values of
pointer and reference types are read and written.

## Class objects passed and returned by value

A class type is passed and returned as a plain Rust value when C++ can pass
it in registers, that is, when its copy constructor, move constructor and
destructor are trivial. Any other class type, and every specialization of a
library class template, goes through storage that the caller provides:

- a parameter is a `ParameterObject<T>`, a pointer to the argument object,
  which the caller materializes (see
  [Temporary Materialization](../temporaries.md));
- the result is constructed through a first parameter named `__return`, a
  pointer to the storage of the result, and the function returns nothing.

```cpp
struct S { int x; };
struct Big {
  int x;
  Big(int v) : x(v) {}
  Big(const Big &o) : x(o.x) {}
  ~Big() {}
};
S plain(S s);
Big make(int v);
std::vector<int> mk();
int sz(std::vector<int> v, const std::vector<S> &w);
// Big g = make(1);
```

```rust
// unsafe
pub unsafe fn plain_4(mut s: S) -> S
pub unsafe fn make_3(__return: *mut Big, mut v: i32)
pub unsafe fn mk_8(__return: *mut CxxVector<i32>)
object!(g, (Big), |g| make_3(g, 1,));
// refcount
pub fn plain_3(mut s: S) -> S
pub fn make_2(__return: Ptr<Big>, mut v: i32)
pub fn mk_7(__return: Ptr<CxxVector<i32>>)
pub fn sz_8(v: ParameterObject<CxxVector<i32>>, w: LvalueRef<Const<CxxVector<S>>>) -> i32
object!(g, (Big), |g| ({ make_2(g.clone(), 1,) }));
```

The same rule gives the parameter and result types inside a function pointer
type.

## User-defined types

A record is spelled by its Rust name (see [Naming](./naming.md)). No rule is
involved, and the converter does not register user types with the rules. A
library type instantiated with a user type, such as `std::vector<Item>`, is
translated by matching the rule for `std::vector<T1, T2>` and substituting
the converter's spelling of `Item` for `T1`: `CxxVector<Item>`. The Rust type
that a rule maps to must therefore accept any translated user class as a
type argument, subject to the trait bounds the rule declares (see
[Traits](./traits.md)).

When the Rust type of a type rule ends in type arguments that are generics
of the rule, such as `CxxVector<T1, T2>`, the rule also carries the spellings
without those trailing arguments. The converter drops the trailing arguments
that the C++ type takes from the defaults of its template, which is why
`std::vector<int>`, whose allocator is the default one, is `CxxVector<i32>`
and not `CxxVector<i32, ...>`.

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

In the unsafe model a constant array is `[T; N]` everywhere, and an array of
unknown bound (a flexible array member) is `[T; 0]`.

In the refcount model a constant array is `[T; N]` only for a local variable
that no pointer is made to. In a field, in a `Value`, or as an element of
another array it is `Box<[T]>`, dropping the length: `Ptr<T>` carries only
the element type, not `N`, so a `[T; N]` could not be pointed to without a
`Ptr` per length. The length is kept in the `#[array_len(N)]` attribute of a
field.

```cpp
int a[3] = {1, 2, 3};       // only indexed
int arr2[3] = {1, 2, 3};    // decays to a pointer
int *pa = arr2;
int m[2][2] = {};           // an array of arrays
struct Holder { int a[3]; int u[]; };
```

```rust
// unsafe
let mut a: [i32; 3] = [1, 2, 3];
let mut arr2: [i32; 3] = [1, 2, 3];
let mut pa: *mut i32 = arr2.as_mut_ptr();
let mut m: [[i32; 2]; 2] = [[0; 2], [0; 2]];
pub struct Holder {
    pub a: [i32; 3],
    pub u: [i32; 0],
}
```

```rust
// refcount
let mut a: [i32; 3] = [1, 2, 3];
let arr2: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
let mut pa: Ptr<i32> = decay_copy(arr2.as_pointer().bind_lvalue());
let m: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
    Box::<[_]>::from([0; 2]),
    Box::<[_]>::from([0; 2]),
])));
pub struct Holder {
    #[offset(0)]
    #[byte_size(12)]
    #[array_len(3)]
    pub a: Box<[i32]>,
    #[offset(12)]
    #[byte_size(0)]
    #[array_len(0)]
    pub u: Box<[i32]>,
}
```

Array parameters decay to pointers as in C: `int arr[3]` is `*mut i32` or
`Ptr<i32>`.

## Typedefs and qualifiers

Typedef names are looked up as type rules before being desugared, which is
how `size_t` maps to `usize` instead of the underlying `unsigned long`.

Constness appears in three forms: `*const` on unsafe-model pointers, the
`Const<T>` marker inside `LvalueRef<...>` and `RvalueRef<...>`, and a missing
`mut` on bindings. `Ptr<T>` has no const variant. `volatile` appears only as
the `Volatile<T>` marker inside a reference.
