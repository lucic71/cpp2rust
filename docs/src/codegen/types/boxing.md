# Boxing

In the refcount model a variable that a pointer can be made to is boxed: its
type `T` is wrapped in `Value<T>`, an alias for `Rc<RefCell<T>>` (see
[Reference Counting](../../runtime/rc.md)), and its initializer in
`Rc::new(RefCell::new(...))`. Without the box, taking the address of a
variable would need a Rust reference, and arbitrary C++ aliasing cannot be
expressed with references. `Value`, `Rc::new(RefCell::new(...))`,
`.borrow()`, `.borrow_mut()` and `.as_pointer()` are spelled by the converter.

## Which variables are boxed

A local variable or parameter stays unboxed, a plain `let mut x: T`, when
both hold:

- Its type can be stored directly: a scalar (pointers included), an array
  whose elements are not arrays, or a user-defined struct or class, and the
  type has no destructor to run (neither a user-provided one nor a field that
  needs destruction).
- No pointer to it is ever made. Any use other than reading or writing the
  variable's value, or a field or element of it, counts as making a pointer:
  `&x`, binding a reference to it (including passing it by reference and
  calling a method on it), capturing it in a lambda, array-to-pointer decay,
  and being constructed by a constructor that receives the storage of the
  object.

Everything else is boxed: globals and static locals, structured bindings,
lambda init-captures, `va_list` variables, the iterator variables of a
range-based `for`, variables of library types such as `std::vector`, and every
local that fails one of the two conditions. The analysis runs once over the
whole translation unit, before any code is printed (`BoxedVars`).

```cpp
int a[3] = {1, 2, 3};     // only indexed
int arr2[3] = {1, 2, 3};
int *pa = arr2;           // decays
int x = 1;
int *px = &x;             // address taken
double dd = 1.5;          // only read and written
int m[2][2] = {{1, 2}, {3, 4}};
static int st = 3;
```

```rust
let mut a: [i32; 3] = [1, 2, 3];
let arr2: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
let mut pa: Ptr<i32> = decay_copy(arr2.as_pointer().bind_lvalue());
let x: Value<i32> = Rc::new(RefCell::new(1));
let mut px: Ptr<i32> = (x.as_pointer());
let mut dd: f64 = 1.5_f64;
let m: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
    Box::<[_]>::from([1, 2]),
    Box::<[_]>::from([3, 4]),
])));
thread_local!(
    static st_1: Value<i32> = Rc::new(RefCell::new(3));
);
```

An unboxed variable is used by name (`dd`, `a[(0) as usize]`). A
boxed variable is read with `(*x.borrow())`, written with
`(*x.borrow_mut())`, and `x.as_pointer()` makes a `Ptr` to it. A global or
static local is accessed inside its `thread_local`:
`st_1.with(|rc| *rc.borrow())`.

A user-defined struct follows the same rule as a scalar:

```cpp
Item it = {1, {1, 2, 3}};   // struct Item { int id; int arr[3]; };
Item it2 = it;
it2.id = 4;
int &r = it2.id;            // a reference into it2
```

```rust
let mut it: Item = Item {
    id: 1,
    arr: Box::<[_]>::from([1, 2, 3]),
};
let it2: Value<Item> = Rc::new(RefCell::new((it).clone()));
(*it2.borrow_mut()).id = 4;
let r: LvalueRef<i32> = <LvalueRef<i32>>::bind(field_ptr!(it2.as_pointer(), id));
```

## Conversion kinds

Not every type position is boxed. `ConverterRefCount` keeps a stack of
conversion kinds, and the construct that owns the type pushes one before
printing it:

- `FullRefCount`: boxed variable declarations and lambda captures;
  `Convert(QualType)` wraps the result in `Value<...>`.
- `Pointee`: field declarations and the pointee of a pointer to an array; the
  bare type is printed, with arrays as `Box<[T]>`.
- `Unboxed`: parameter lists, return types, unboxed variables, and record
  names; the bare type is printed, with arrays as `[T; N]`.
- `Ptr`: pushed by a pointer type for its pointee; also printed bare.

The result by position:

| Position                           | `int`        | `Item`        | `int[3]`             |
| ---------------------------------- | ------------ | ------------- | -------------------- |
| boxed local, global                | `Value<i32>` | `Value<Item>` | `Value<Box<[i32]>>`  |
| unboxed local                      | `i32`        | `Item`        | `[i32; 3]`           |
| function parameter, return type    | `i32`        | `Item`        | decays to `Ptr<i32>` |
| struct field                       | `i32`        | `Item`        | `Box<[i32]>`         |
| pointee of `Ptr<T>`                | `i32`        | `Item`        | `Box<[i32]>`         |

A reference marker is never wrapped: a reference variable is
`let r: LvalueRef<i32>` whether or not the object it refers to is boxed.

## Parameters

Parameters arrive unboxed. A parameter that must be boxed is re-boxed by the
first statements of the function, under the same name; the others are left
alone:

```cpp
int twice(int a) { return a + a; }
int deref(int a) { int *p = &a; return *p; }
int item(Item it, Item it2) { Item *p = &it2; return it.id + p->id + it.arr[1]; }
```

```rust
pub fn twice_2(mut a: i32) -> i32 {
    return (a + a);
}
pub fn deref_3(a: i32) -> i32 {
    let a: Value<i32> = Rc::new(RefCell::new(a));
    let mut p: Ptr<i32> = (a.as_pointer());
    return (p.read());
}
pub fn item_4(mut it: Item, it2: Item) -> i32 {
    let it2: Value<Item> = Rc::new(RefCell::new(it2));
    let mut p: Ptr<Item> = (it2.as_pointer());
    return ({ ({ it.id } + { p.with(|__s| __s.id) }) } + { it.arr[(1) as usize] });
}
```

C++ passes arguments by copy, so signatures stay unboxed. Reference
parameters are never boxed: they arrive as `LvalueRef<T>` or `RvalueRef<T>`,
which already hold a `Ptr<T>` to the object (see
[Pointers and References](./pointers.md#references)). The same holds for a
class object passed as `ParameterObject<T>`. The variadic arguments of a
variadic function are boxed as
`let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));`.

## Fields and nested arrays

Struct fields are stored inline, arrays and library containers included, so
that a whole struct is a single allocation, and a pointer to a field records
the struct's allocation and the field's byte offset (see
[Pointers](pointers.md)):

```cpp
struct R { int m[2][3]; std::vector<int> v; int n; };
```

```rust
pub struct R {
    #[offset(0)]
    #[byte_size(24)]
    #[array_len(2, 3)]
    pub m: Box<[Box<[i32]>]>,
    #[offset(24)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
    #[offset(48)]
    pub n: i32,
}
```

Nested arrays store their inner levels inline too: a local `int m[2][2]` is
`Value<Box<[Box<[i32]>]>>`. As nothing inside a struct is a `Value`, copying a
struct with `clone` copies its arrays.

## Objects and temporaries

Class objects built with `object!` and temporaries built with `temporary!` are
always in a `Value` in the refcount model, since their constructor receives a
pointer to them:

```cpp
Big big(1);              // Big has a constructor and a destructor
std::vector<int> v;
bg(big);                 // int bg(Big b);
```

```rust
object!(big, Big::constructor_1(1));
object!(v, (CxxVector<i32>), |v| Constructor::construct(
    (v.clone()),
    ()
));
temporary!(__tmp_0: Value<Big > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
```

`object!(name, T::ctor(args))` declares `name` as a `Value<T>` and calls the
constructor with `name.as_pointer()`. `object!(name, (T), |name| init)` declares
the `Value<T>` and runs `init` with `name` bound to the `Ptr<T>` of the storage;
it is used when a rule or a function that returns through `__return`
initializes the object. `temporary!` is described in
[Temporaries](../temporaries.md).
