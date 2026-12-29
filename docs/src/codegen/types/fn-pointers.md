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
pub unsafe fn pick_3() -> Option<unsafe fn(i32) -> i32> {
    return Some(inc_0 as unsafe fn(i32) -> i32);
}
pub unsafe fn apply_4(mut f: Option<unsafe fn(i32) -> i32>) -> i32 {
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
pub fn pick_3() -> FnPtr<fn(i32) -> i32> {
    return FnPtr::<fn(i32) -> i32>::new(inc_0);
}
pub fn apply_4(mut f: FnPtr<fn(i32) -> i32>) -> i32 {
    if (f).is_null() {
        return 0;
    }
    return ({ f.call(10) });
}
```

## The signature type

Both models spell the pointee as a Rust `fn` type built from the C++ prototype:

- A parameter of reference type is a reference marker, and a class passed by
  value that needs a `ParameterObject` is one (see
  [Pointers and References](./pointers.md#references)):
  `int (*)(const int &, int &)` is
  `fn(LvalueRef<Const<i32>>, LvalueRef<i32>) -> i32`.
- A result of reference type is a marker too. A result that is returned through
  the `__return` pointer adds that pointer as the first parameter and drops the
  return type.
- A variadic prototype ends with a `Box<[VaArg]>` parameter.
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

Reference arguments of a call through a pointer are bound like those of a
direct call: `(refs).unwrap()(LvalueRef::bind(_arg0), LvalueRef::bind(_arg1))`.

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

`FnPtr` is not `Copy`, so storing or passing one that already lives in a
variable clones it.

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
converter stops with a fatal error.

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
the offsets of the fields on its path added,
`DataMemberPointer::from_offset((o1 + o2) as isize)`; a field of a union
contributes no offset.
