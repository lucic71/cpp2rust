# Function Pointers

Given

```cpp
typedef int (*op_t)(int);

int inc(int x) { return x + 1; }

op_t pick() { return inc; }

int apply(op_t f) {
  if (f == nullptr) {
    return 0;
  }
  return f(10);
}
```

the unsafe model produces

```rust
pub unsafe fn inc_0(mut x: i32) -> i32 {
    return ((x) + (1));
}
pub unsafe fn pick_1() -> Option<unsafe fn(i32) -> i32> {
    return Some(inc_0 as unsafe fn(i32) -> i32);
}
pub unsafe fn apply_2(mut f: Option<unsafe fn(i32) -> i32>) -> i32 {
    if (f).is_none() {
        return 0;
    }
    return (f).unwrap()(10);
}
```

and the refcount model produces

```rust
pub fn inc_0(mut x: i32) -> i32 {
    return (x + 1);
}
pub fn pick_1() -> FnPtr<fn(i32) -> i32> {
    return FnPtr::<fn(i32) -> i32>::new(inc_0);
}
pub fn apply_2(mut f: FnPtr<fn(i32) -> i32>) -> i32 {
    if (f).is_null() {
        return 0;
    }
    return ({ f.call(10) });
}
```

## The signature type

Both models spell the pointee as a Rust `fn` type built from the C++ prototype
(`ConvertFunctionPointerType`):

- A parameter of reference type is a reference marker:
  `int (*)(const int &, int &)` is
  `fn(LvalueRef<Const<i32>>, LvalueRef<i32>) -> i32`, and `int &&` is
  `RvalueRef<i32>` (see [Pointers and References](./pointers.md#references)).
- A class passed by value that C++ does not pass in registers (one with a
  non-trivial copy constructor or destructor, such as `Big`) is a
  `ParameterObject`: `int (*)(Big)` is `fn(ParameterObject<Big>) -> i32`. So
  is a specialization of a library class template, such as `std::vector<int>`.
  Other classes are passed as themselves: `int (*)(Pod)` is `fn(Pod) -> i32`.
- A result of reference type is a marker too: `int &(*)(int &)` is
  `fn(LvalueRef<i32>) -> LvalueRef<i32>`.
- A result of such a class is returned through the `__return` pointer, which
  is added as the first parameter, and the return type is dropped:
  `Big (*)(int)` is
  `fn(*mut Big, i32)` in the unsafe model and `fn(Ptr<Big>, i32)` in the
  refcount model (see
  [Returning class objects](./classes.md#returning-class-objects)).
- A variadic prototype ends with a `Box<[VaArg]>` parameter:
  `int (*)(int, ...)` is `fn(i32, Box<[VaArg]>) -> i32`.
- Other parameters and results have their usual type, never boxed in a `Value`.

A reference to a function, `int (&f)(int)`, has the type of the pointer.

## Unsafe model

A function pointer is `Option<unsafe fn(A) -> R>`: `Option` because it can be
null, `unsafe fn` because every translated function is `unsafe`.

| C++                         | Rust                                             |
| --------------------------- | ------------------------------------------------ |
| `op_t f = inc;`, `&dec`     | `Some(inc_0 as unsafe fn(i32) -> i32)`           |
| `nullptr`                   | `None`                                           |
| `f == nullptr`              | `(f).is_none()`                                  |
| `f != nullptr`              | `!((f).is_none())`                               |
| `f` as a condition, `!f`    | `!(f).is_none()`, `!(!(f).is_none())`            |
| `f(10)`, `(*f)(10)`         | `(f).unwrap()(10)`                               |
| `f == g`                    | `((f) == (g))`                                   |
| `t.cb(1)`, `table[1](3)`    | `(t.cb).unwrap()(1)`, `(table[(1) as usize]).unwrap()(3)` |

Arguments of a call through a pointer are passed like those of a direct call. A
reference argument is bound, a class object passed by value is copied into a
temporary that is bound to a `ParameterObject`, and a result returned through
`__return` is constructed in the variable with `object!`:

```cpp
int (*rp)(const int &, int &) = refs;
rp(a, b);
int (*tk)(Big) = take;
tk(b);
Big (*mk)(int) = make;
Big b = mk(1);
```

```rust
(rp).unwrap()(
    <LvalueRef<Const<i32>>>::bind(&a),
    <LvalueRef<i32>>::bind(&mut b),
)
{
    temporary!(
        __tmp_0,
        Big::constructor_2(&raw mut __tmp_0, <LvalueRef<Const<Big>>>::bind(&b))
    );
    (tk).unwrap()(ParameterObject::bind(&mut __tmp_0))
}
object!(b, (Big), |b| (mk).unwrap()(b, 1,));
```

## Refcount model

A function pointer is [`FnPtr<fn(A) -> R>`](../../runtime/fn-ptr.md).

| C++                         | Rust                                             |
| --------------------------- | ------------------------------------------------ |
| `op_t f = inc;`, `&dec`     | `FnPtr::<fn(i32) -> i32>::new(inc_0)`            |
| `nullptr`                   | `FnPtr::<fn(i32) -> i32>::null()`                |
| `f == nullptr`              | `(f).is_null()`                                  |
| `f != nullptr`              | `!((f).is_null())`                               |
| `f` as a condition, `!f`    | `!(f).is_null()`, `!(!(f).is_null())`            |
| `f(10)`, `(*f)(10)`         | `f.call(10)`                                     |
| `f = g`, passing `f`        | `(g).clone()`                                    |
| `f == g`                    | `({ (f).clone() } == { (g).clone() })`           |
| `t.cb(1)`, `t` in a `Value` | `{ (*t.borrow()).cb.clone() }.call(1)`           |
| `tp->cb(2)`                 | `tp.with(\|__s\| __s.cb.clone()).call(2)`        |
| `table[1](3)`               | `table[(1) as usize].call(3)`                    |

`FnPtr` is not `Copy`, so storing or passing one that already lives in a
variable clones it.

Arguments are passed as in the unsafe model, with pointers instead of Rust
references:

```rust
rp.call(
    <LvalueRef<Const<i32>>>::bind(a.as_pointer()),
    <LvalueRef<i32>>::bind(b.as_pointer()),
)
tk.call(ParameterObject::bind(__tmp_0.as_pointer()))
object!(b, (Big), |b| ({ mk.call(b.clone(), 1,) }));
```

## Lambdas

A lambda is an `FnPtr` in both models (see [Lambdas](./lambdas.md)). Converting
a capture-less lambda to a function pointer gives, in the unsafe model, the
closure in `Some(...)`, and in the refcount model a clone of the lambda:

```cpp
auto lam = [](int x) { return x * 2; };
op_t fl = lam;
```

```rust
// unsafe
let mut lam: FnPtr<fn(i32) -> i32> = FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
    unsafe {
        return ((x) * (2));
    }
});
let mut fl: Option<unsafe fn(i32) -> i32> = Some(|mut x: i32| -> i32 {
    unsafe {
        return ((x) * (2));
    }
});
// refcount
let mut fl: FnPtr<fn(i32) -> i32> = (*lam.borrow()).clone();
```

## Casts

```cpp
void *vp = (void *)f;
op_t back = (op_t)vp;
long (*lf)(long) = (long (*)(long))f;
```

```rust
// unsafe
let mut vp: *mut ::libc::c_void =
    std::mem::transmute::<Option<unsafe fn(i32) -> i32>, *mut ::libc::c_void>(f);
let mut back: Option<unsafe fn(i32) -> i32> =
    std::mem::transmute::<*mut ::libc::c_void, Option<unsafe fn(i32) -> i32>>(vp);
let mut lf: Option<unsafe fn(i64) -> i64> =
    std::mem::transmute::<Option<unsafe fn(i32) -> i32>, Option<unsafe fn(i64) -> i64>>(f);
// refcount
let mut vp: AnyPtr = f.to_any();
let mut back: FnPtr<fn(i32) -> i32> = vp.cast_fn::<fn(i32) -> i32>().expect("ub:wrong fn type");
let mut lf: FnPtr<fn(i64) -> i64> = f.cast::<fn(i64) -> i64>();
```

The unsafe model transmutes. The refcount model uses `FnPtr::cast`,
`FnPtr::to_any`, and `AnyPtr::cast_fn`, which returns an `Option` (see
[Function Pointers](../../runtime/fn-ptr.md) on the runtime side).

## Pointers to members

A pointer to a data member is a `DataMemberPointer` in both models: the byte
offset of the member. Pointers to member functions are not supported; the
converter stops with the fatal error
`pointers to member functions are not supported`.

```cpp
struct T { int a; int b; };
int T::*mp = &T::b;
T *tp = &t;
r += t.*mp + tp->*mp;
t.*mp = 5;
int T::*nmp = nullptr;
bool mpn = nmp == nullptr;
```

```rust
// unsafe
let mut mp: DataMemberPointer =
    DataMemberPointer::from_offset(::std::mem::offset_of!(T, b) as isize);
r += ((*(&mut t as *mut T)
    .wrapping_byte_offset((mp).offset())
    .cast::<i32>())
    + (*(tp).wrapping_byte_offset((mp).offset()).cast::<i32>()));
(*(&mut t as *mut T)
    .wrapping_byte_offset((mp).offset())
    .cast::<i32>()) = 5;
let mut nmp: DataMemberPointer = DataMemberPointer::null();
let mut mpn: bool = (nmp).is_null();
// refcount
let mut mp: DataMemberPointer = DataMemberPointer::from_offset(offset_of_field!(T, b) as isize);
r += ({ ((t.as_pointer()).member::<i32>(mp).read()) } + { ((tp).member::<i32>(mp).read()) });
(t.as_pointer()).member::<i32>(mp).write(5);
let mut nmp: DataMemberPointer = DataMemberPointer::null();
let mut mpn: bool = (nmp).is_null();
```

The names used are `DataMemberPointer::from_offset(isize)`,
`DataMemberPointer::null()`, `.is_null()`, `.offset()`, the macro
`offset_of_field!(Record, field)` and `Ptr::member::<T>(mp)`, which gives the
`Ptr<T>` to the member. A member reached through nested anonymous records has
the offsets of the fields on its path added, and a field of a union contributes
no offset:

```cpp
struct In { int a; struct { int p; int q; }; union { int u1; int u2; }; };
int In::*m1 = &In::q;
int In::*m2 = &In::u2;
```

```rust
// refcount
let mut m1: DataMemberPointer = DataMemberPointer::from_offset(
    (offset_of_field!(In, anon_1) + offset_of_field!(anon_1, q)) as isize,
);
let mut m2: DataMemberPointer =
    DataMemberPointer::from_offset(offset_of_field!(In, anon_2) as isize);
```
