# Pointers and References

The unsafe model keeps C++ pointers as raw pointers and dereferences them
directly. The refcount model translates every pointer to
[`Ptr<T>`](../../runtime/rc.md), a weak reference plus an offset, and every
dereference to a short-lived borrow of the pointee. Given

```cpp
int f(int *q) {
  int b = 2;
  int *p = &b;
  *p = *q;
  return b;
}
```

the unsafe model produces

```rust
pub unsafe fn f_1(mut q: *mut i32) -> i32 {
    let mut b: i32 = 2;
    let mut p: *mut i32 = (&mut b as *mut i32);
    (*p) = (*q);
    return b;
}
```

and the refcount model produces

```rust
pub fn f_1(mut q: Ptr<i32>) -> i32 {
    let b: Value<i32> = Rc::new(RefCell::new(2));
    let mut p: Ptr<i32> = (b.as_pointer());
    p.write((q.read()));
    return (*b.borrow());
}
```

In the refcount model only a variable that a pointer or reference is made to is
stored in a `Value<T>`, which is `Rc<RefCell<T>>` (`b` above, see
[Boxing](./boxing.md)). The other variables, `p` and `q` here, are plain Rust
variables.

A C++ reference is not a pointer in the output: it is a reference marker,
`LvalueRef<T>` or `RvalueRef<T>`, in both models (see
[References](#references)).

The generated file starts with `use libcc2rs::unsafe_model::*;` in the unsafe
model and `use libcc2rs::*;` in the refcount model. `libcc2rs::unsafe_model`
re-exports the items of the unsafe model without their `Unsafe` suffix
(`LvalueRefUnsafe as LvalueRef`, `ParameterObjectUnsafe as ParameterObject`,
`DestructibleUnsafe as Destructible`, `temporary_unsafe as temporary`, ...), so
both models spell the same names in the output. Every name on this page is the
name as emitted.

## Pointer types

| C++                                | unsafe                           | refcount                 |
| ---------------------------------- | -------------------------------- | ------------------------ |
| `T *`                              | `*mut T`                         | `Ptr<T>`                 |
| `const T *`                        | `*const T`                       | `Ptr<T>`                 |
| `void *`                           | `*mut ::libc::c_void`            | `AnyPtr`                 |
| `const void *`                     | `*const ::libc::c_void`          | `AnyPtr`                 |
| `Base *`, `Base` an abstract class | `*mut dyn Base`                  | `PtrDyn<dyn Base>`       |
| `R (*)(A)`                         | `Option<unsafe fn(A) -> R>`      | `FnPtr<fn(A) -> R>`      |
| `int T::*`                         | `DataMemberPointer`              | `DataMemberPointer`      |
| `T (*)[N]`                         | `*mut [T; N]`                    | `Ptr<Box<[T]>>`          |

The refcount model does not record `const` in the pointer type. The null pointer
is `std::ptr::null_mut()`, `std::ptr::null()` for a pointer to `const`, `None`
for a function pointer and `DataMemberPointer::null()` in the unsafe model, and
`Ptr::<T>::null()`, `AnyPtr::default()`, `FnPtr::<fn(A) -> R>::null()` and
`DataMemberPointer::null()` in the refcount model.

Function pointers and pointers to members have their own page,
[Function Pointers](./fn-pointers.md).

## Address-of

```cpp
struct S { int x; int a[3]; };
int g;

int *px = &s->x;        // S *s
const int *cx = &cs->x; // const S *cs
int *pg = &g;
int *pa = arr;          // int arr[4]
int *pe = &arr[n];
int *pf = s->a;
const char *str = "hi";
int *pl = &loc.x;       // S loc
```

Unsafe model:

```rust
let mut px: *mut i32 = (&mut (*s).x as *mut i32);
let mut cx: *const i32 = (&(*cs).x as *const i32);
let mut pg: *mut i32 =
    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut g_0)) as *mut i32);
let mut pa: *mut i32 = arr.as_mut_ptr();
let mut pe: *mut i32 = (&mut arr[(n) as usize] as *mut i32);
let mut pf: *mut i32 = (*s).a.as_mut_ptr();
let mut str: *const libc::c_char = c"hi".as_ptr();
let mut pl: *mut i32 = (&mut loc.x as *mut i32);
```

`&x` is `&mut x as *mut T`, or `&x as *const T` when the pointer is to `const`.
A global uses `&raw mut` (`&raw const`), so that no Rust reference to the
`static` is made. An array decays with `.as_mut_ptr()`, or `.as_ptr()` to a
pointer to `const`; a string literal decays with `.as_ptr()`, followed by
`.cast_mut()` when the pointer is not to `const`. An element of a flexible array
member is reached with `(*fp).data.as_mut_ptr().add((i) as usize)`. The address
of a whole array, `&arr`, is `(&mut arr as *mut [i32; 4])`.

Refcount model:

```rust
let mut px: Ptr<i32> = (field_ptr!(s, x));
let mut cx: Ptr<i32> = (field_ptr!(cs, x));
let mut pg: Ptr<i32> = (g_0.with(|v| v.as_pointer()));
let mut pa: Ptr<i32> = decay_copy(arr.as_pointer().bind_lvalue());
let mut pe: Ptr<i32> = (decay_copy(arr.as_pointer().bind_lvalue()).offset(n));
let mut pf: Ptr<i32> = decay_copy(field_ptr!(s, a).bind_lvalue());
let mut str: Ptr<i8> =
    decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"hi").bind_lvalue_const());
let mut pl: Ptr<i32> = (field_ptr!(loc.as_pointer(), x));
```

- `&x` is `x.as_pointer()` on the `Value` of the variable (trait `AsPointer`).
  The address of a global is taken inside its `thread_local` accessor.
- `&s.field` and `&p->field` are `field_ptr!(ptr_to_struct, field)`, a pointer
  to the struct projected to the field: `field_ptr!(loc.as_pointer(), x)` for a
  local `loc`, `field_ptr!(s, x)` for a pointer `s`. A field of a library type,
  such as a `std::vector`, is addressed the same way:
  `let mut vp: Ptr<CxxVector<i32>> = (field_ptr!(r, v));`.
- A pointer to an array is a `Ptr<Box<[T]>>`: `arr.as_pointer()` for a variable,
  `field_ptr!(s, a)` for a field. The array decays to a `Ptr<T>` to element 0
  with `decay_copy(...)`, which takes an lvalue reference to the array, hence
  the `.bind_lvalue()` (`.bind_lvalue_const()` when the elements are `const`).
  `&arr[i]` is the decayed pointer followed by `.offset(i)`. A row of a
  two-dimensional array field decays twice:
  `decay_copy(decay_copy(field_ptr!(g, rows).bind_lvalue()).offset(1).bind_lvalue())`.
- A string literal is `Ptr::<Box<[i8]>>::from_string_literal(b"...")`, a pointer
  to the array of code units (the element type is that of the literal), which
  decays like any other array.

Both models push the address down to the innermost object expression:
`&(cond ? x : y)` becomes an `if` with the address taken in each branch.

```cpp
int *ap = &(a > b ? a : b);
```

```rust
// unsafe
let mut ap: *mut i32 = (if ((a) > (b)) {
    (&mut a as *mut i32)
} else {
    (&mut b as *mut i32)
});
// refcount
let mut ap: Ptr<i32> = (if ((*a.borrow()) > (*b.borrow())) {
    (a.as_pointer())
} else {
    (b.as_pointer())
});
```

## Dereference and member access

```cpp
s->x = 3;
s->a[1] = cs->a[2];
*pa += 1;
pa[2] = pe[1];
int v = (*s).x + s->x + *px;
```

Unsafe model: `*p` is `(*p)`, `p->x` is `(*p).x`, `p[i]` is
`(*p.offset((i) as isize))`, and an array element is `arr[(i) as usize]`.

```rust
(*s).x = 3;
(*s).a[(1) as usize] = (*cs).a[(2) as usize];
(*pa) += 1;
(*pa.offset((2) as isize)) = (*pe.offset((1) as isize));
let mut v: i32 = ((((*s).x) + ((*s).x)) + (*px));
```

Refcount model: a dereference never hands out a Rust reference that outlives
the expression. What is emitted depends on how the enclosing construct uses the
dereferenced object.

```rust
field!(s, x).write(3);
array_elem!(s, a, 1).write((array_elem!(cs, a, 2).read()));
{
    pa.with_mut(|__v| *__v = *__v + 1)
};
elem!(pa, 2).write((elem!(pe, 1).read()));
let mut v: i32 = ({ (s.with(|__s| (__s).x) + s.with(|__s| __s.x)) } + { (px.read()) });
```

Reads:

- A scalar or pointer pointee is `p.read()`.
- A field of a record pointee is copied out in a closure that borrows the
  record: `p->x` is `p.with(|__s| __s.x)`. A field that is not `Copy` in Rust is
  cloned, `nd.with(|__s| __s.next.clone())`.
- A whole record pointee is `(*s.upgrade().deref())`, cloned when it is copied:
  `let mut copy: S = (*s.upgrade().deref()).clone();`.
- A virtual method is called on a `PtrDyn` through
  `(*bp.upgrade().deref_mut()).g()`, or `(*bp.upgrade().deref()).f()` for a
  `const` method.
- A local stored in a `Value` is read with `(*b.borrow())` and a field of it
  with `{ (*t1.borrow()).x }`; the block ends the borrow. A global is read with
  `g_0.with(|rc| *rc.borrow())`.
- `p[i]` is `elem!(p, i).read()` and `p->a[i]` is `array_elem!(p, a, i).read()`.
  An element of an array reached through a pointer to the array, `(*pa)[2]`, is
  `(pa.read())[(2) as usize]`. An element of an unboxed local array is
  `a[(i) as usize]`, and of a boxed one `(*m.borrow())[(1) as usize]`.

Writes: the converter does not print a dereference that is assigned to at once.
It keeps the pointer expression and the construct that writes wraps it:

| C++                         | refcount                                                    |
| --------------------------- | ----------------------------------------------------------- |
| `*p = v`                    | `p.write(v)`                                                |
| `p->x = v`                  | `field!(p, x).write(v)`                                     |
| `p[i] = v`                  | `elem!(p, i).write(v)`                                      |
| `p->a[1] = v`               | `array_elem!(p, a, 1).write(v)`                             |
| `(*pa)[1] = v`              | `index!(pa, 1).write(v)`                                    |
| `g->rows[1][2] = v`         | `index!(index!(field!(g, rows), 1), 2).write(v)`            |
| `*p += v`                   | `p.with_mut(\|__v\| *__v = *__v + v)`                       |
| `*pp += 1`, `*pp` a pointer | `{ let _ptr = pp.clone(); _ptr.write(_ptr.read() + 1) }`    |
| `++*q`                      | `q.with_mut(\|__v\| { __v.prefix_inc(); })`                 |
| `(*q)++` (value used)       | `q.with_mut(\|__v\| __v.postfix_inc())`                     |
| `*up += 2`, unsigned        | `up.write({ (up.read()).wrapping_add(2_u32) })`             |
| `x.id = v`, `x` in a `Value` | `(*x.borrow_mut()).id = v`                                 |
| `g = v`, `g` a global       | `g_0.with(\|rc\| *rc.borrow_mut() = v)`                     |

When the assigned value may read what the write borrows, it is computed first,
into `let __rhs = ...;` in a block around the write. `r->n += r->n;` is

```rust
{
    let __rhs = r.with(|__s| __s.n);
    field!(r, n).with_mut(|__v| *__v = *__v + __rhs)
};
```

An address-of use prints the pointer itself: `&*p` is `p`, cloned
(`(p).clone()`) where a new pointer value is needed, since `Ptr` is not `Copy`.

`with` and `with_mut` work on any pointer, including a
[reinterpreted](../../runtime/reinterpret.md) one, whose pointee is decoded from
the bytes of the original allocation and, for `with_mut`, encoded back into them
before the closure returns.

The library names used are the methods `read`, `write`, `with`, `with_mut`,
`upgrade`, `offset`, `clone` of `Ptr`, the function `decay_copy`, and the macros
`field!`, `field_ptr!`, `array_elem!`, `elem!` and `index!`.

## Arithmetic and comparison

```cpp
int *q = pa + n;
q = q - 1;
q += 2;
q -= 1;
q++;
long d = q - pa;
bool isn = q == nullptr;
bool nn = q != nullptr;
bool lt = q < pa;
if (q) { d++; }
```

Unsafe model:

```rust
let mut q: *mut i32 = pa.offset((n) as isize);
q = q.offset(-((1) as isize));
q = (q).wrapping_add((2 as i32) as usize);
q = (q).wrapping_sub((1 as i32) as usize);
q.postfix_inc();
let mut d: i64 = ((q as usize).wrapping_sub(pa as usize).cast_signed()
    / ::std::mem::size_of::<i32>().cast_signed()) as i64;
let mut isn: bool = (q).is_null();
let mut nn: bool = !((q).is_null());
let mut lt: bool = ((q) < (pa));
if !(q).is_null() {
    d.postfix_inc();
}
```

Refcount model:

```rust
let mut q: Ptr<i32> = pa.offset((n) as isize);
q = q.offset(-((1) as isize));
q += 2;
q -= 1;
q.postfix_inc();
let mut d: i64 = ((q).clone() - (pa).clone()) as i64;
let mut isn: bool = (q).is_null();
let mut nn: bool = !((q).is_null());
let mut lt: bool = ({ (q).clone() } < { (pa).clone() });
if !(q).is_null() {
    d.postfix_inc();
}
```

`Ptr` therefore needs `offset`, `is_null`, `AddAssign` and `SubAssign` with
integers, `Sub` of two pointers (the operands are cloned, since `Sub` takes them
by value), `PartialEq` and `PartialOrd`.

### Increment and decrement

`++x`, `x++`, `--x` and `x--` on integers, floating-point values, enums and
pointers become the method calls `x.prefix_inc()`, `x.postfix_inc()`,
`x.prefix_dec()` and `x.postfix_dec()` (see
[Increment and Decrement](../../runtime/inc-dec.md)). When the value of a prefix
form is used, the call is dereferenced: `let mut pre: i32 = (*c.prefix_inc());`.

### Other built-in operators

Built-in operators on scalars are printed as Rust operators, with every operand
in parentheses in the unsafe model (`((a) + (a))`). The exceptions:

- Unsigned `+`, `-`, `*`, `/`, `%` and their compound forms are
  `(a).wrapping_add(b)`, `wrapping_sub`, `wrapping_mul`, `wrapping_div` and
  `wrapping_rem`; unary minus on an unsigned value is `(x).wrapping_neg()`.
- A comparison or logical operator whose C type is `int` is cast:
  `(((i) < (3)) as i32)`.
- `&&`, `||` and `!` convert their operands to `bool` first (see
  [Casts](./casts.md)).
- A compound assignment that C++ computes in another type than the left operand
  is `lhs = ((lhs as T) op rhs) as L`: `s += a`, with `short s` and `int a`, is
  `s = ((s as i32) + a) as i16`.
- The built-in `a <=> b` is
  `libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(a), &(b)))`, or
  `libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(&(d), &(1_f64)))`
  for a partial ordering.
- The comma operator is a block, `{ a.postfix_inc(); b }`.

A call to a user-defined operator is a call to the method or function that the
operator was translated to,
`V::operator_add(LvalueRef::bind(&raw const v1), <LvalueRef<Const<V>>>::bind(&v2))`,
with the receiver and the arguments passed as described below. The copy and
move assignment operators of a class are called through the `assign!` macro,
`assign!(w1 = w2);`.

## References

A C++ reference to an object is translated to a reference marker type, in every
position: variables, fields, parameters, results and the implicit object
parameter of a member function.

| C++                   | Rust (both models)                   |
| --------------------- | ------------------------------------ |
| `T &`                 | `LvalueRef<T>`                       |
| `const T &`           | `LvalueRef<Const<T>>`                |
| `T &&`                | `RvalueRef<T>`                       |
| `const T &&`          | `RvalueRef<Const<T>>`                |
| `volatile T &`        | `LvalueRef<Volatile<T>>`             |
| `const volatile T &`  | `LvalueRef<Const<Volatile<T>>>`      |

`T` is the type of the object as a field or an unboxed variable has it. A marker
holds the pointer to the object, a raw pointer in the unsafe model and a
`Ptr<T>` in the refcount model, and the object is accessed through it:

- Unsafe model: the marker dereferences to the object (`Deref`, `DerefMut`), so
  a use of the reference `r` is `(*r)`, and a field of the object is `(*r).x`.
  `r.as_ptr()`, cast with `as *mut T` or `as *const T`, gives the pointer back.
- Refcount model: the marker dereferences to the `Ptr<T>`, so every form of the
  [dereference section](#dereference-and-member-access) applies to the
  reference itself: `r.read()`, `r.write(v)`, `r.with(|__s| __s.x)`,
  `field!(r, x).write(v)`. `r.as_pointer()` gives the `Ptr<T>` back.

### Reference variables and fields

```cpp
int &r = a;
const int &cr = b;
const int &tmp = 5;
r = cr + tmp;
int &r2 = r;
int *pr = &r;
struct Holder { int &r; int *p; };
```

```rust
// unsafe
let mut r: LvalueRef<i32> = <LvalueRef<i32>>::bind(&mut a);
let cr: LvalueRef<Const<i32>> = <LvalueRef<Const<i32>>>::bind(&b);
temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
let tmp: LvalueRef<Const<i32>> = <LvalueRef<Const<i32>>>::bind(temporary!(__tmp_0 = 5));
(*r) = ((*cr) + (*tmp));
let mut r2: LvalueRef<i32> = (r).bind_lvalue();
let mut pr: *mut i32 = (r.as_ptr() as *mut i32);
pub struct Holder {
    pub r: LvalueRef<i32>,
    pub p: *mut i32,
}
// refcount
let r: LvalueRef<i32> = <LvalueRef<i32>>::bind(a.as_pointer());
let cr: LvalueRef<Const<i32>> = <LvalueRef<Const<i32>>>::bind(b.as_pointer());
temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
let tmp: LvalueRef<Const<i32>> =
    <LvalueRef<Const<i32>>>::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(5))));
r.write(({ (cr.read()) } + { (tmp.read()) }));
let r2: LvalueRef<i32> = ((r).clone()).bind_lvalue();
let mut pr: Ptr<i32> = (r.as_pointer()).clone();
pub struct Holder {
    pub r: LvalueRef<i32>,
    pub p: Ptr<i32>,
}
```

A reference is bound in one of two ways:

- To an object, with `<Marker>::bind(ptr)`, where the marker type is written in
  full and `ptr` is the address of the object as in [Address-of](#address-of):
  a Rust reference or a raw pointer in the unsafe model, a `Ptr<T>` in the
  refcount model. A temporary that a reference is bound to is declared with the
  `temporary!` macro (see [Temporaries](../temporaries.md)).
- To the object that another reference refers to, or that a call returns by
  reference, with `(ref).bind_lvalue()`, `bind_lvalue_const()`, `bind_rvalue()`
  or `bind_rvalue_const()`, according to the type of the reference that is
  bound (traits `ReferenceBinding` and `ConstReferenceBinding`).

Taking the address of what a reference refers to gives the pointer that the
marker holds: `(r.as_ptr() as *mut i32)` in the unsafe model and
`(r.as_pointer()).clone()` in the refcount model.

A reference field is read out of its struct and then used like a reference
variable. `h.r = 1;`, with `Holder &h`, is `(*(*h).r) = 1;` in the unsafe model
and `h.with(|__s| __s.r.clone()).write(1);` in the refcount model.

### Reference parameters, receivers and results

```cpp
int &pick(int &a, int &b) { return a < b ? a : b; }
int rd(const int &a) { return a; }
int take(int &&a) { return a; }
```

```rust
// unsafe
pub unsafe fn pick_2(mut a: LvalueRef<i32>, mut b: LvalueRef<i32>) -> LvalueRef<i32> {
    return <LvalueRef<i32>>::bind(if ((*a) < (*b)) {
        (a.as_ptr() as *mut i32)
    } else {
        (b.as_ptr() as *mut i32)
    });
}
pub unsafe fn rd_3(a: LvalueRef<Const<i32>>) -> i32 {
    return (*a);
}
pub unsafe fn take_4(mut a: RvalueRef<i32>) -> i32 {
    return (*a);
}
// refcount
pub fn pick_0(a: LvalueRef<i32>, b: LvalueRef<i32>) -> LvalueRef<i32> {
    return <LvalueRef<i32>>::bind(if ({ (a.read()) } < { (b.read()) }) {
        (a.as_pointer()).clone()
    } else {
        (b.as_pointer()).clone()
    });
}
pub fn rd_1(a: LvalueRef<Const<i32>>) -> i32 {
    return (a.read());
}
pub fn take_2(a: RvalueRef<i32>) -> i32 {
    return (a.read());
}
```

A reference parameter is used as it arrives, like a reference variable. A
`return` of a reference binds the marker of the return type to the address of
the returned object.

A call binds each reference argument and uses the reference that it returns:

```cpp
pick(a, b) = 9;
int v = rd(a) + rd(3) + take(std::move(b));
int &pr = pick(a, b);
```

```rust
// unsafe
(*((pick_2(
    <LvalueRef<i32>>::bind(&mut a),
    <LvalueRef<i32>>::bind(&mut b),
))
.as_ptr() as *mut i32)) = 9;
... rd_3(<LvalueRef<Const<i32>>>::bind(&a)) ...
... {
    temporary!(__tmp_1 = 3);
    rd_3(LvalueRef::bind(&mut __tmp_1))
} ...
... take_4(<RvalueRef<i32>>::bind(&mut b)) ...
let mut pr: LvalueRef<i32> = (pick_2(
    <LvalueRef<i32>>::bind(&mut a),
    <LvalueRef<i32>>::bind(&mut b),
))
.bind_lvalue();
// refcount
({
    pick_0(
        <LvalueRef<i32>>::bind(a.as_pointer()),
        <LvalueRef<i32>>::bind(b.as_pointer()),
    )
})
.as_pointer()
.write(9);
... rd_1(<LvalueRef<Const<i32>>>::bind(a.as_pointer())) ...
... {
    temporary!(__tmp_0 = Rc::new(RefCell::new(3)));
    rd_1(LvalueRef::bind(__tmp_0.as_pointer()))
} ...
... take_2(<RvalueRef<i32>>::bind(b.as_pointer())) ...
let pr: LvalueRef<i32> = (({
    pick_0(
        <LvalueRef<i32>>::bind(a.as_pointer()),
        <LvalueRef<i32>>::bind(b.as_pointer()),
    )
})
.clone())
.bind_lvalue();
```

`std::move` and `std::forward` are transparent: the argument is bound as an
`RvalueRef` only because the parameter is one. An argument that is itself a
reference is rebound, `rd_0((a).bind_lvalue_const())`. In the unsafe model, when
two arguments name the same variable, they are evaluated first, into bindings,
and the names are passed:

```rust
let mut _a: LvalueRef<i32> = <LvalueRef<i32>>::bind(&mut y);
let mut _b: LvalueRef<i32> = <LvalueRef<i32>>::bind(&mut y);
twice_7(_a, _b)
```

The object of a non-static member function is passed the same way, as the first
argument, named `this`. The body starts by turning `this` back into a pointer of
the same name:

```cpp
struct S {
  int x;
  int get() const { return x; }
  void set(int v) { x = v; }
  S &self() { return *this; }
};
s.set(2);    // S s
sp->set(3);  // S *sp
```

```rust
// unsafe
impl S {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const S);
        return (*this).x;
    }
    pub unsafe fn set(this: LvalueRef<Self>, mut v: i32) {
        let this = (this.as_ptr() as *mut S);
        (*this).x = v;
    }
    pub unsafe fn self_(this: LvalueRef<Self>) -> LvalueRef<S> {
        let this = (this.as_ptr() as *mut S);
        return <LvalueRef<S>>::bind(&mut (*this));
    }
}
S::set(LvalueRef::bind(&raw mut s), 2);
S::set(LvalueRef::bind(&raw mut (*sp)), 3);
// refcount
impl S {
    pub fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_pointer();
        return this.with(|__s| __s.x);
    }
    pub fn set(this: LvalueRef<Self>, mut v: i32) {
        let this = this.as_pointer();
        field!(this, x).write(v);
    }
    pub fn self_(this: LvalueRef<Self>) -> LvalueRef<S> {
        let this = this.as_pointer();
        return <LvalueRef<S>>::bind((this).clone());
    }
}
({ S::set(LvalueRef::bind(s.as_pointer()), 2) });
({ S::set(LvalueRef::bind((sp).clone()), 3) });
```

The receiver is `RvalueRef<Self>` for a `&&`-qualified member function, bound
with `RvalueRef::bind(...)`. A virtual method takes `&self` or `&mut self`, a
constructor takes `this: *mut Self` (`this: Ptr<Self>`), and the call operator
of a lambda is a closure; none of these use a marker.

Three kinds of reference are not marker types:

- A reference to a function is the function pointer type,
  `Option<unsafe fn(i32) -> i32>` and `FnPtr<fn(i32) -> i32>`.
- A reference to an array, `int (&ar)[3]`, is `*mut [i32; 3]` in the unsafe
  model, passed as `&mut a3`, and `Ptr<Box<[i32]>>` in the refcount model,
  passed as `a3.as_pointer()`.
- A reference to a `va_list`.

### Class objects passed by value

A parameter of a class type that C++ does not pass in registers (it has a
non-trivial copy or move constructor or destructor), or of a library type that
is an instantiation of a class template, is passed as `ParameterObject<T>`: a
pointer to a temporary that the caller constructs. Like a reference marker, it
dereferences to the object in the unsafe model and to the `Ptr<T>` in the
refcount model.

```cpp
struct Big { int x; Big(int v); Big(const Big &o); ~Big(); };
int bg(Big b) { return b.x; }
bg(big);
```

```rust
// unsafe
pub unsafe fn bg_0(mut b: ParameterObject<Big>) -> i32 {
    return (*b).x;
}
{
    temporary!(__tmp_0: Big = ZeroInitialization::zero_init());
    ({
        temporary!(
            __tmp_0,
            Big::constructor_2(&raw mut __tmp_0, <LvalueRef<Const<Big>>>::bind(&big))
        );
        bg_0(ParameterObject::bind(&mut __tmp_0))
    })
};
// refcount
pub fn bg_0(b: ParameterObject<Big>) -> i32 {
    return b.with(|__s| __s.x);
}
{
    temporary!(__tmp_0: Value<Big > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    ({
        temporary!(
            __tmp_0,
            Big::constructor_2(
                __tmp_0.as_pointer(),
                <LvalueRef<Const<Big>>>::bind(big.as_pointer())
            )
        );
        bg_0(ParameterObject::bind(__tmp_0.as_pointer()))
    })
};
```

Such a type is also returned through a pointer parameter named `__return`
instead of a Rust return value, and the caller passes the storage of the object
that the call initializes:

```cpp
Big mk(int v) { return Big(v); }
Big b = mk(2);
```

```rust
// unsafe
pub unsafe fn mk_1(__return: *mut Big, mut v: i32) {
    Big::constructor_1(__return, v);
    return;
}
object!(b, (Big), |b| mk_1(b, 2,));
// refcount
pub fn mk_1(__return: Ptr<Big>, mut v: i32) {
    Big::constructor_1(__return.clone(), v);
    return;
}
object!(b, (Big), |b| ({ mk_1(b.clone(), 2,) }));
```

### References passed to rule targets

When a call is translated by a rule, the converter passes each argument in the
form that the parameter of the rule's C++ function (`fN` in the `src` file)
declares:

| C++ parameter of the rule                               | emitted argument                  |
| ------------------------------------------------------- | --------------------------------- |
| `T &`                                                   | `(ptr).bind_lvalue()`             |
| `const T &`                                             | `(ptr).bind_lvalue_const()`       |
| `T &&`                                                  | `(ptr).bind_rvalue()`             |
| `const T &&`                                            | `(ptr).bind_rvalue_const()`       |
| a class passed as `ParameterObject`, or a value of a dependent type such as `T1` | `(ptr).bind_parameter_object()` |
| anything else                                           | `(value)`                         |

`ptr` is the pointer to the argument as in [Address-of](#address-of): `&mut v`
or a raw pointer in the unsafe model, `v.as_pointer()` or a `Ptr` in the
refcount model, and a `temporary!` for a prvalue. A forwarding reference,
`T1 &&` with `T1` a template parameter of the rule, is bound as the reference
that the argument deduces: `bind_lvalue` or `bind_lvalue_const` for an lvalue,
`bind_rvalue` or `bind_rvalue_const` otherwise. The `bind_*` methods belong to
the traits `ReferenceBinding` (`bind_lvalue`, `bind_rvalue`),
`ConstReferenceBinding` (`bind_lvalue_const`, `bind_rvalue_const`) and
`ParameterObjectBinding` (`bind_parameter_object`), which are implemented for
`*mut T`, `*const T`, `&mut T` and `&T` in the unsafe model, for `Ptr<T>` in the
refcount model, and for the markers themselves.

```cpp
std::vector<int> v;
v.push_back(a);
int &e = v[0];
int n = v[0];
v[0] = 7;
```

```rust
// unsafe
CxxVector::push_back((&mut v).bind_lvalue(), (&mut a).bind_lvalue_const());
let mut e: LvalueRef<i32> = <LvalueRef<i32>>::bind(
    &mut (*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr() as *mut i32)),
);
let mut n: i32 = (CxxVector::element((&mut v).bind_lvalue(), (0_usize)).read());
(*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr() as *mut i32)) = 7;
// refcount
CxxVector::push_back(
    (v.as_pointer()).bind_lvalue(),
    (a.as_pointer()).bind_lvalue_const(),
);
let e: LvalueRef<i32> =
    ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize))).clone()).bind_lvalue();
let mut n: i32 = (CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read());
(CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
    .as_pointer()
    .write(7);
```

A rule whose target returns a marker for a C++ reference result has the result
used like that of a translated function: it is read with `.read()`, written
through `(...).as_ptr() as *mut T` in the unsafe model and through
`(...).as_pointer()` in the refcount model, and bound to another reference as
shown for `e`. How a rule declares its
parameters is described in [Writing Rules](../../rules/writing-rules.md).

A destructor is run with
`Destructible::destroy(ReferenceBinding::bind_lvalue(ptr))`.

## Heap

```cpp
int *p = new int(5);
int *arr = new int[3];
D *d = new D(2);      // D has a constructor and a destructor
int *q = new int;
delete p;
delete[] arr;
delete d;
```

Unsafe model:

```rust
let mut p: *mut i32 = (Box::leak(Box::new(5)) as *mut i32);
let mut arr: *mut i32 =
    Box::leak((0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr();
let mut d: *mut D = {
    let __p: *mut D = Box::leak(Box::new(<D>::zero_init()));
    D::constructor_1(__p, 2);
    __p
};
let mut q: *mut i32 = (Box::leak(Box::new(0_i32)) as *mut i32);
{
    let __p = p;
    if !__p.is_null() {
        ::std::mem::drop(Box::from_raw(__p))
    }
};
{
    let __p = arr;
    if !__p.is_null() {
        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
            __p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                / ::std::mem::size_of::<i32>(),
        )))
    }
};
{
    let __p = d;
    if !__p.is_null() {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
        ::std::mem::drop(Box::from_raw(__p))
    }
};
```

Refcount model:

```rust
let mut p: Ptr<i32> = Ptr::alloc(5);
let mut arr: Ptr<i32> = Ptr::alloc_array((0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>());
let mut d: Ptr<D> = {
    let __p = Ptr::alloc(<D>::zero_init());
    D::constructor_1(__p.clone(), 2);
    __p
};
let mut q: Ptr<i32> = Ptr::alloc(Default::default());
p.delete();
arr.delete();
{
    let __p = d;
    if !__p.is_null() {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
        __p.delete();
    }
};
```

An object whose initializer constructs it in storage is allocated zeroed, with
`<T>::zero_init()` (trait `ZeroInitialization`), and then constructed through
the pointer. `new (buf) T(...)` uses the given storage instead of an
allocation: the pointer is `(buf as *mut ::libc::c_void).cast()` in the unsafe
model and `((buf).to_any()).reinterpret_cast::<T>()` in the refcount model.
`delete[]` of a type with a destructor destroys the elements in reverse order
first:

```rust
// unsafe
for __i in (0..libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
    / ::std::mem::size_of::<D>())
    .rev()
{
    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(__i)));
}
// refcount
for __i in (0..__p.len()).rev() {
    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(__i as isize)));
}
```
