# Casts

Casts are of two kinds: scalar casts, which both models spell with Rust's `as`
or with a small expression, and pointer casts, where the models diverge. Most
casts in the input are implicit, inserted by clang, and are translated the same
way as explicit ones.

## Scalar casts

```cpp
int i = 300;
unsigned char uc = (unsigned char)i;
unsigned char uc2 = 1;
long lg = i;
double d = i;
int tr = static_cast<int>(d);
bool b1 = i;
bool b2 = bytes;   // uint8_t *bytes
bool b3 = d;
Color c = (Color)i;
int ci = c;
double fb = b1;
```

Both models produce

```rust
let mut i: i32 = 300;
let mut uc: u8 = (i as u8);
let mut uc2: u8 = 1_u8;
let mut lg: i64 = (i as i64);
let mut d: f64 = (i as f64);
let mut tr: i32 = (d as i32);
let mut b1: bool = (i != 0);
let mut b2: bool = !(bytes).is_null();
let mut b3: bool = (d != 0.0);
let mut c: Color = ((i) as Color);
let mut ci: i32 = (c as i32);
let mut fb: f64 = (b1 as u8 as f64);
```

An integer or floating conversion becomes `(expr as T)`. An integer literal is
instead printed with the suffix of the target type: `1` converted to
`unsigned char` prints as `1_u8`. A conversion is dropped when source and target
map to the same Rust type. Rust casts `bool` only to integers, so `bool` to a
floating type is `as u8 as f64`. The other scalar casts have their own
spellings:

- Integer or floating to `bool`: `(x != 0)`, `(x != 0.0)`. A comparison or
  logical operator, which already yields `bool`, is left alone; a literal
  becomes `true` or `false`; an enum whose underlying type is `bool` is used as
  is.
- Pointer to `bool`: `!(p).is_null()`. A function pointer is `!(f).is_none()`
  in the unsafe model and `!(f).is_null()` in the refcount model. A pointer to
  data member is `!(mp).is_null()`.
- `&&`, `||`, `!` and the conditions of statements convert their operands this
  way too: `if (i && bytes) { i = !d; }` is

  ```rust
  if (i != 0) && (!(bytes).is_null()) {
      i = (!(d != 0.0) as i32);
  }
  ```

- Integer to enum and enum to integer are `as`, since an enum is an alias of its
  underlying integer type (see [Enums](./enums.md)): `((i) as Color)`,
  `(c as i32)`. When the operand is itself an enumerator of the target enum,
  which C sees as an `int` converted back to the enum, the cast is dropped and
  the constant is printed directly: `enum Color c = RED;` is
  `let mut c: Color = Color_RED;`.
- A cast to `void` of an expression without side effects prints nothing. With
  side effects, it is a statement that evaluates the operand:
  `&(take_ulong_0(1_u64));`.

Explicit `static_cast`, C-style, functional and `reinterpret_cast` between
scalars follow the same rules; a cast to the operand's own type is elided, and
an explicit cast of an integer to `bool` is `(x != 0)`.

### Implicit conversions to `usize` and `isize`

Typedefs that have a type rule, such as `size_t`, `ptrdiff_t` and `ssize_t`,
are translated as the rule says (`usize`, `isize`) rather than as the
`u64`/`i64` of the `unsigned long`/`long` they are typedefs of; the type rule is
looked up on the sugared type before it is desugared. This keeps rules and
output free of `as usize` casts on lengths and indexes, but it splits one C type
in two: clang inserts no conversion between `size_t` and `unsigned long`, while
`usize` and `u64` do not mix in Rust. Given

```cpp
unsigned long take_ulong(unsigned long x);
void take_ref(unsigned long &x);

size_t sz = 20;
unsigned long r = take_ulong(sz);
unsigned long m = sz + r;
take_ref(sz);
```

the unsafe model produces

```rust
let mut sz: usize = 20_usize;
let mut r: u64 = take_ulong_0((sz as u64));
let mut m: u64 = (sz as u64).wrapping_add(r);
take_ref_1(<LvalueRef<u64>>::bind(&mut *(&raw mut sz).cast::<u64>()));
```

and the refcount model

```rust
let sz: Value<usize> = Rc::new(RefCell::new(20_usize));
let mut r: u64 = ({ take_ulong_0({ ((*sz.borrow()) as u64) }) });
let mut m: u64 = ((*sz.borrow()) as u64).wrapping_add(r);
({
    take_ref_1(<LvalueRef<u64>>::bind(
        (sz.as_pointer()).reinterpret_cast::<u64>(),
    ))
});
```

`Convert(expr, implicit_convert_to)` is the single point where such a cast is
added: the caller passes the type the context expects, `NeedsImplicitScalarCast`
checks that it is the same C type as the expression's but maps to a different
Rust type, and if so the expression is wrapped in `(... as <target>)`. Callers
that pass a target are assignments and initializations (the variable's type),
call arguments (the parameter type of the callee or of the rule,
`GetParamImplicitConvertTarget`), and binary operators, which pick one Rust type
for both operands (`GetOperandImplicitConversionTarget`).

The same happens for a pointer or reference to such an object
(`NeedsImplicitPointeeCast`), as for `take_ref(sz)` above: the pointer is cast
to the pointee type that the context expects (`ConvertPointeeCast`), with
`.cast::<u64>()` in the unsafe model and `.reinterpret_cast::<u64>()` in the
refcount model.

## Pointer casts

Given

```cpp
uint32_t value = 0x04030201;
uint8_t *bytes = (uint8_t *)&value;
void *any = bytes;
uint8_t *back = (uint8_t *)any;
uint16_t *w = reinterpret_cast<uint16_t *>(bytes);
const uint8_t *cb = bytes;
uint8_t *mb = const_cast<uint8_t *>(cb);
uintptr_t addr = (uintptr_t)bytes;
uint8_t *fromint = (uint8_t *)addr;
long l = (long)bytes;
int arr[4] = {1, 2, 3, 4};
void *va = &arr;
```

the unsafe model produces

```rust
let mut value: u32 = 67305985_u32;
let mut bytes: *mut u8 = ((&mut value as *mut u32) as *mut u8);
let mut any: *mut ::libc::c_void = (bytes as *mut ::libc::c_void);
let mut back: *mut u8 = (any as *mut u8);
let mut w: *mut u16 = (bytes as *mut u16);
let mut cb: *const u8 = (bytes).cast_const();
let mut mb: *mut u8 = (cb).cast_mut();
let mut addr: usize = (bytes as usize);
let mut fromint: *mut u8 = (addr as *mut u8);
let mut l: i64 = (bytes as i64);
let mut arr: [i32; 4] = [1, 2, 3, 4];
let mut va: *mut ::libc::c_void = ((&mut arr as *mut [i32; 4]) as *mut ::libc::c_void);
```

and the refcount model produces

```rust
let value: Value<u32> = Rc::new(RefCell::new(67305985_u32));
let mut bytes: Ptr<u8> = (value.as_pointer()).reinterpret_cast::<u8>();
let mut any: AnyPtr = (bytes).to_any();
let mut back: Ptr<u8> = any.reinterpret_cast::<u8>();
let mut w: Ptr<u16> = bytes.reinterpret_cast::<u16>();
let mut cb: Ptr<u8> = (bytes).clone();
let mut mb: Ptr<u8> = (cb).clone();
let mut addr: usize = bytes.to_int();
let mut fromint: Ptr<u8> = <Ptr<u8>>::from_int(addr);
let mut l: i64 = (bytes.to_int() as i64);
let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4])));
let mut va: AnyPtr = (decay_copy(arr.as_pointer().bind_lvalue())).to_any();
```

### Unsafe model

Every pointer cast, whether written as a C cast, `static_cast`, or
`reinterpret_cast`, is a Rust `as` between raw pointer types. A conversion that
only adds or removes `const` changes the Rust type too, since `T *` is `*mut T`
and `const T *` is `*const T`, and becomes `.cast_const()` or `.cast_mut()`;
this covers the implicit conversion and `const_cast`. A cast that changes
nothing in Rust, such as a `typedef` to its underlying type, is not emitted.
Casts between pointers and integers are also `as`. An upcast to an abstract base
class is the unsizing coercion of the raw pointer:
`let mut bp: *mut dyn Base = (&mut der as *mut Der);`.

### Refcount model

A `Ptr<T>` is a weak reference to a `RefCell<T>`, so it cannot simply be
relabeled as a `Ptr<U>`: the cell it points to holds a `T`. A cast to another
pointee type therefore produces a different kind of pointer, one that views the
allocation as bytes. The library names emitted are:

- `p.reinterpret_cast::<U>()`, for any cast between pointers to different types,
  produces a `Ptr<U>` that is a
  [byte-level view](../../runtime/reinterpret.md) over the original allocation.
  Reads and writes through it go through the `ByteRepr` impls of `T` and `U`.
- `(p).to_any()` erases the type into an [`AnyPtr`](../../runtime/void.md), the
  translation of `void *`. A pointer to an array is first made a pointer to its
  first element, with `decay_copy`.
- `any.reinterpret_cast::<T>()` recovers a `Ptr<T>` from an `AnyPtr`.
- `p.to_int()` gives the address as a `usize`, which is then cast with `as` if
  the integer type is another one, and `<Ptr<T>>::from_int(n)` makes a pointer
  from a `usize`.
- `p.to_dyn::<dyn Base>(|w| w)` is an upcast from a derived class to an abstract
  base (see [Virtual Classes](../../runtime/ptr-dyn.md)):
  `let mut bp: PtrDyn<dyn Base> = (der.as_pointer()).to_dyn::<dyn Base>(|w| w);`.
- An array decaying to a pointer is `decay_copy(...)` (see
  [Pointers and References](./pointers.md#address-of)).

Constness is not part of `Ptr`, so a conversion that only changes `const`,
including `const_cast`, prints the operand, cloned where a new pointer is
needed. `dynamic_cast` is not supported.

### Casts to reference types

A cast to a reference type of the operand's own type, such as
`static_cast<Val &>(v)` or `(const Val &)v`, converts nothing and prints the
operand. Two forms make a new pointer to the object:

```cpp
uint32_t &ref = reinterpret_cast<uint32_t &>(*w);  // uint16_t *w
const int ci2 = 4;
int &nc = const_cast<int &>(ci2);
```

```rust
// unsafe
let mut ref_: LvalueRef<u32> = (&raw mut (*w) as *mut u32).bind_lvalue();
let ci2: i32 = 4;
let mut nc: LvalueRef<i32> = <LvalueRef<i32>>::bind(&mut (*(&raw const ci2 as *mut i32)));
// refcount
let ref_: LvalueRef<u32> = (w.reinterpret_cast::<u32>()).bind_lvalue();
let ci2: Value<i32> = Rc::new(RefCell::new(4));
let nc: LvalueRef<i32> = <LvalueRef<i32>>::bind(ci2.as_pointer());
```

### Function pointers

In the unsafe model a cast from or to a function pointer type is
`std::mem::transmute::<From, To>(f)`. In the refcount model a cast between
function pointer types is `f.cast::<fn(A) -> R>()`, a cast to `void *` is
`f.to_any()`, and a cast from `void *` is
`any.cast_fn::<fn(A) -> R>().expect("ub:wrong fn type")`. See
[Function Pointers](./fn-pointers.md#casts).

```cpp
int (*f)(int) = idf;
long (*g)(long) = (long (*)(long))f;
void *e = (void *)f;
int (*h)(int) = (int (*)(int))vp;   // void *vp
```

```rust
// unsafe
let mut f: Option<unsafe fn(i32) -> i32> = Some(idf_2 as unsafe fn(i32) -> i32);
let mut g: Option<unsafe fn(i64) -> i64> =
    std::mem::transmute::<Option<unsafe fn(i32) -> i32>, Option<unsafe fn(i64) -> i64>>(f);
let mut e: *mut ::libc::c_void =
    std::mem::transmute::<Option<unsafe fn(i32) -> i32>, *mut ::libc::c_void>(f);
let mut h: Option<unsafe fn(i32) -> i32> =
    std::mem::transmute::<*mut ::libc::c_void, Option<unsafe fn(i32) -> i32>>(vp);
// refcount
let mut f: FnPtr<fn(i32) -> i32> = FnPtr::<fn(i32) -> i32>::new(idf_2);
let mut g: FnPtr<fn(i64) -> i64> = f.cast::<fn(i64) -> i64>();
let mut e: AnyPtr = f.to_any();
let mut h: FnPtr<fn(i32) -> i32> = vp.cast_fn::<fn(i32) -> i32>().expect("ub:wrong fn type");
```

### Pointers to members

A `reinterpret_cast` between pointer-to-member types prints the operand. A
conversion of a pointer to member between a base and a derived class is a fatal
error:

```
LLVM ERROR: conversions of pointers to members between classes are not supported
```
