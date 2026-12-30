# Pointers and References

The unsafe model keeps C++ pointers as raw pointers and dereferences them
directly. The refcount model replaces every pointer with
[`Ptr<T>`](../../runtime/rc.md), a weak reference plus an offset, and every
dereference with a short-lived borrow of the pointee. Given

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

The generated file starts with `use libcc2rs::unsafe_model::*;` in the unsafe
model and `use libcc2rs::*;` in the refcount model. `libcc2rs::unsafe_model`
re-exports the items of the unsafe model without their `Unsafe` suffix
(`LvalueRefUnsafe as LvalueRef`, `ParameterObjectUnsafe as ParameterObject`,
`DestructibleUnsafe as Destructible`, `temporary_unsafe as temporary`, ...), so
both models spell the same names in the output. Every name on this page is the
name as emitted.

## Pointer types

| C++                               | unsafe                           | refcount                 |
| --------------------------------- | -------------------------------- | ------------------------ |
| `T *`                             | `*mut T`                         | `Ptr<T>`                 |
| `const T *`                       | `*const T`                       | `Ptr<T>`                 |
| `void *`                          | `*mut ::libc::c_void`            | `AnyPtr`                 |
| `Base *`, `Base` an abstract class | `*mut dyn Base`                  | `PtrDyn<dyn Base>`       |
| `R (*)(A)`                        | `Option<unsafe fn(A) -> R>`      | `FnPtr<fn(A) -> R>`      |
| `int T::*`                        | `DataMemberPointer`              | `DataMemberPointer`      |
| `T (*)[N]`                        | `*mut [T; N]`                    | `Ptr<Box<[T]>>`          |

The refcount model does not record `const` in the pointer type. The null pointer
is `std::ptr::null_mut()`, `std::ptr::null()` for a pointer to `const`, `None`
for a function pointer and `DataMemberPointer::null()` in the unsafe model, and
`Ptr::<T>::null()`, `FnPtr::<fn(A) -> R>::null()` and
`DataMemberPointer::null()` in the refcount model, where a `nullptr` that is
not converted to a pointer type is `Ptr::<()>::null().to_any()`.

Function pointers and pointers to members have their own page,
[Function Pointers](./fn-pointers.md).

## Address-of

```cpp
struct S { int x; int a[3]; };
int g;

int *px = &s->x;       // S *s
const int *cx = &cs->x; // const S *cs
int *pg = &g;
int *pa = arr;         // int arr[4]
int *pe = &arr[n];
int *pf = s->a;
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
```

`&x` is `&mut x as *mut T`, or `&x as *const T` when the pointer is to `const`.
A global uses `&raw mut` (`&raw const`), so that no Rust reference to the
`static` is made. An array decays with `.as_mut_ptr()`, or `.as_ptr()` to a
pointer to `const`; a string literal decays with `.as_ptr()`, followed by
`.cast_mut()` when the pointer is not to `const`. An element of a flexible array
member is reached with `.as_mut_ptr().add((i) as usize)`.

Refcount model:

```rust
let mut px: Ptr<i32> = (field_ptr!(s, x));
let mut cx: Ptr<i32> = (field_ptr!(cs, x));
let mut pg: Ptr<i32> = (g_0.with(|v| v.as_pointer()));
let mut pa: Ptr<i32> = arr.decay();
let mut pe: Ptr<i32> = (arr.decay().offset(n));
let mut pf: Ptr<i32> = array_field_ptr!(s, a);
```

- `&x` is `x.as_pointer()` on the `Value` of the variable (trait `AsPointer`).
  The address of a global is taken inside its `thread_local` accessor.
- `&s.field` and `&p->field` are `field_ptr!(ptr_to_struct, field)`, a pointer to
  the struct projected to the field: `field_ptr!(o.as_pointer(), rows)` for a
  local `o`, `field_ptr!(p, x)` for a pointer `p`.
- An array decays with `.decay()` (trait `Decay`), which gives a `Ptr<T>` to
  element 0, and `&arr[i]` is `arr.decay().offset(i)`. An array field decays
  with `array_field_ptr!(p, a)`; a row of a two-dimensional array field is
  `array_field_ptr!(r, m).offset(2).decay()`.
- A field whose type has a container type rule (e.g., `std::vector`) is
  `field_ref!(p, v).as_pointer()`, or `field_ref!(p, v).decay()` when a pointer
  to the elements is wanted.
- A string literal is `Ptr::<i8>::from_string_literal(b"...")` (the element type
  is that of the literal).
- `&r`, for `r` a reference to an array of `N` elements, and the address of a
  string literal are the pointer to the first element followed by
  `.to_array(N)`.

Both models push the address down to the innermost object expression:
`&(cond ? x : y)` and a reference bound to `cond ? x : y` become an `if` with
the address taken in each branch.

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

When a dereference is the base of an index that Rust's `Index` would have to
auto-reference, the converter prints the reference itself: `(&mut (*p))[i]`, or
`(&(*p))[i]` for a `const` `operator[]`. This happens for the base of an
overloaded subscript that has no rule and is not user-defined, and for a rule
placeholder that the rule indexes.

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
  cloned, `s.with(|__s| __s.next.clone())`.
- A whole record pointee, and a pointee that is not a plain scalar, is
  `(*p.upgrade().deref())`, cloned when it is copied:
  `let mut copy: S = (*s.upgrade().deref()).clone();`. A method that a rule
  translates is called on it: `(*p.upgrade().deref()).element((0_usize))`.
- A virtual method is called through `(*bp.upgrade().deref_mut()).f()` on a
  `PtrDyn`.
- A local stored in a `Value` is read with `(*b.borrow())` and a field of it
  with `{ (*t1.borrow()).x }`; the block ends the borrow. A global is read with
  `g_0.with(|rc| *rc.borrow())`.
- `p[i]` is `elem!(p, i).read()`, `p->a[i]` is `array_elem!(p, a, i).read()`, an
  element of a vector field is `vec_elem!(p, v, i)`, and an element of a
  container reached through a pointer is `index!(ptr, i)`. An element of a local
  array is `(*a.borrow())[(i) as usize]`.

Writes: the converter does not print a dereference that is assigned to at once.
It keeps the pointer expression and the construct that writes wraps it:

| C++                         | refcount                                                    |
| --------------------------- | ----------------------------------------------------------- |
| `*p = v`                    | `p.write(v)`                                                |
| `p->x = v`                  | `field!(p, x).write(v)`                                     |
| `p->a.b = v`                | `field!(field!(p, a), b).write(v)`                          |
| `p[i] = v`                  | `elem!(p, i).write(v)`                                      |
| `*p += v`                   | `p.with_mut(\|__v\| *__v = *__v + v)`                       |
| `*pp += 1`, `*pp` a pointer | `{ let _ptr = pp.clone(); _ptr.write(_ptr.read() + 1) }`    |
| `++*q`                      | `q.with_mut(\|__v\| { __v.prefix_inc(); })`                 |
| `(*q)++` (value used)       | `q.with_mut(\|__v\| __v.postfix_inc())`                     |
| `*up += 2`, unsigned        | `up.write({ (up.read()).wrapping_add(2_u32) })`             |
| `x = v`, `x` in a `Value`   | `(*x.borrow_mut()) = v`                                     |
| `g = v`, `g` a global       | `g_0.with(\|rc\| *rc.borrow_mut() = v)`                     |

When the assigned value may read what the write borrows, it is computed first,
into `let __rhs = ...;` in a block around the write.

An address-of use prints the pointer itself: `&*p` is `p`, cloned
(`(p).clone()`) where a new pointer value is needed, since `Ptr` is not `Copy`.

`with` and `with_mut` work on any pointer, including a
[reinterpreted](../../runtime/reinterpret.md) one, whose pointee is decoded from
the bytes of the original allocation and, for `with_mut`, encoded back into them
before the closure returns.

The library names used are the methods `read`, `write`, `with`, `with_mut`,
`upgrade`, `offset`, `decay`, `to_array`, `clone` of `Ptr`, and the macros
`field!`, `field_ptr!`, `field_ref!`, `array_field_ptr!`, `array_elem!`,
`vec_elem!`, `elem!` and `index!`.

## Arithmetic and comparison

```cpp
int *q = pa + n;
q = q - 1;
q += 2;
q++;
long d = q - pa;
bool isn = q == nullptr;
bool lt = q < pa;
if (q) { d++; }
```

Unsafe model:

```rust
let mut q: *mut i32 = pa.offset((n) as isize);
q = q.offset(-((1) as isize));
q = (q).wrapping_add((2 as i32) as usize);
q.postfix_inc();
let mut d: i64 = ((q as usize).wrapping_sub(pa as usize).cast_signed()
    / ::std::mem::size_of::<i32>().cast_signed()) as i64;
let mut isn: bool = (q).is_null();
let mut lt: bool = ((q) < (pa));
if !(q).is_null() {
    d.postfix_inc();
}
```

`p -= n` is `wrapping_sub`. The difference of two `void *` is not divided by a
size. `p != nullptr` is `!((p).is_null())`.

Refcount model:

```rust
let mut q: Ptr<i32> = pa.offset((n) as isize);
q = q.offset(-((1) as isize));
q += 2;
q.postfix_inc();
let mut d: i64 = ((q).clone() - (pa).clone()) as i64;
let mut isn: bool = (q).is_null();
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
`x.prefix_dec()` and `x.postfix_dec()` (traits `PrefixInc`, `PostfixInc`,
`PrefixDec`, `PostfixDec`, and their `UnsafePrefixInc`... twins for raw
pointers, see [Increment and Decrement](../../runtime/inc-dec.md)). When the
value of a prefix form is used, the call is dereferenced: `(*c.prefix_inc())`.

### Other built-in operators

Built-in operators on scalars are printed as Rust operators, with every operand
in parentheses in the unsafe model (`((x) + (1))`). The converter does not emit
the operator requirement traits (`Addition`, `PrefixIncrement`, ...) for them;
those names appear only in rule targets and in the `impl`s that the converter
generates for a requirement (see [Traits](./traits.md)). The exceptions:

- Unsigned `+`, `-`, `*`, `/`, `%` and their compound forms are
  `(a).wrapping_add(b)`, `wrapping_sub`, `wrapping_mul`, `wrapping_div` and
  `wrapping_rem`; unary minus on an unsigned value is `(x).wrapping_neg()`.
- A comparison or logical operator whose C type is `int` is cast:
  `(((a) < (b)) as i32)`.
- `&&`, `||` and `!` convert their operands to `bool` first (see
  [Casts](./casts.md)).
- A compound assignment that C++ computes in another type than the left operand
  is `lhs = ((lhs as T) op rhs) as L`.
- The built-in `a <=> b` is
  `<ordering type>::from(std::cmp::Ord::cmp(&(a), &(b)))`, or
  `std::cmp::PartialOrd::partial_cmp` for a partial ordering.
- The comma operator is a block, `{ lhs; rhs }`.

A call to a user-defined operator is a call to the method or function that the
operator was translated to, `V::operator_add(LvalueRef::bind(&raw const a),
LvalueRef::bind(&b))`, with the receiver and the arguments passed as described
below. The copy and move assignment operators of a class are called the same way,
as `CopyAssignable::copy_assign` and `MoveAssignable::move_assign`.

## References

A C++ reference is a pointer that cannot be made to point elsewhere. Inside a
function body both models hold it as a pointer; at function boundaries it is
passed as a reference marker type.

### Reference variables and fields

```cpp
int &r = a;
const int &cr = b;
const int &tmp = 5;
r = cr + tmp;
struct Holder { int &r; int *p; };
```

```rust
// unsafe
let r: *mut i32 = &mut a;
let cr: *const i32 = &b;
temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
let tmp: *const i32 = temporary!(__tmp_0 = 5);
(*r) = ((*cr) + (*tmp));
pub struct Holder {
    pub r: *mut i32,
    pub p: *mut i32,
}
// refcount
let r: Ptr<i32> = a.as_pointer();
let cr: Ptr<i32> = b.as_pointer();
temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
let tmp: Ptr<i32> = temporary!(__tmp_0 = Rc::new(RefCell::new(5)));
r.write(({ (cr.read()) } + { (tmp.read()) }));
pub struct Holder {
    pub r: Ptr<i32>,
    pub p: Ptr<i32>,
}
```

A reference variable or field has the type of a pointer to the referred type,
and every use of it is a dereference as in the sections above. A temporary that
a reference is bound to is declared with the `temporary!` macro (see
[Temporaries](../temporaries.md)). Taking the address of a reference, or binding
another reference to it, copies the pointer (`(r)` in the unsafe model,
`(r).clone()` in the refcount model).

### Reference parameters, receivers and results

In translated code, a parameter, a result or an implicit object parameter of
reference type is spelled with a marker type. Targets of rules are not bound
by this convention: each declares its parameters as it likes, and the
converter adapts the arguments (see
[References passed to rule targets](#references-passed-to-rule-targets)).

| C++                   | Rust (both models)                   |
| --------------------- | ------------------------------------ |
| `T &`                 | `LvalueRef<T>`                       |
| `const T &`           | `LvalueRef<Const<T>>`                |
| `T &&`                | `RvalueRef<T>`                       |
| `const T &&`          | `RvalueRef<Const<T>>`                |
| `volatile T &`        | `LvalueRef<Volatile<T>>`             |
| `const volatile T &`  | `LvalueRef<Const<Volatile<T>>>`      |

`T` is the type of the object as a field or an unboxed variable has it. The
function body starts by turning each marker back into a pointer of the same name:

```cpp
int &pick(int &a, int &b) { return a < b ? a : b; }
int rd(const int &a) { return a; }
int take(int &&a) { return a; }
```

```rust
// unsafe
pub unsafe fn pick_0(a: LvalueRef<i32>, b: LvalueRef<i32>) -> LvalueRef<i32> {
    let a = (a.as_ptr() as *mut i32);
    let b = (b.as_ptr() as *mut i32);
    return LvalueRef::bind(if ((*a) < (*b)) { (a) } else { (b) });
}
pub unsafe fn rd_1(a: LvalueRef<Const<i32>>) -> i32 {
    let a = (a.as_ptr() as *const i32);
    return (*a);
}
pub unsafe fn take_2(a: RvalueRef<i32>) -> i32 {
    let a = (a.as_ptr() as *mut i32);
    return (*a);
}
// refcount
pub fn pick_0(a: LvalueRef<i32>, b: LvalueRef<i32>) -> LvalueRef<i32> {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return LvalueRef::bind(if ({ (a.read()) } < { (b.read()) }) {
        (a).clone()
    } else {
        (b).clone()
    });
}
pub fn rd_1(a: LvalueRef<Const<i32>>) -> i32 {
    let a = a.const_cast();
    return (a.read());
}
pub fn take_2(a: RvalueRef<i32>) -> i32 {
    let a = a.as_pointer();
    return (a.read());
}
```

The names the converter hardcodes are:

- `LvalueRef`, `RvalueRef`, `Const`, `Volatile` as types.
- `LvalueRef::bind(ptr)` and `RvalueRef::bind(ptr)` to make a marker from a
  pointer, at every call and `return`. When a temporary is returned by
  reference, the pointer type is given explicitly, e.g.,
  `LvalueRef::bind::<*const T>(...)` in the unsafe model.
- Unsafe model: `r.as_ptr()`, cast with `as *mut T` or `as *const T`, to get the
  pointer back.
- Refcount model: `r.as_pointer()` for a reference to a non-`const` object and
  `r.const_cast()` for a reference to `const`; both must give a `Ptr<T>`, since
  generated code does not tell `const T *` from `T *`. (In `libcc2rs`,
  `as_pointer()` of a reference to `const` gives a read-only `ConstPtr<T>`,
  which only rule shims see.)

A call binds each reference argument and unwraps a reference result:

```cpp
pick(a, b) = 9;
int v = rd(a) + rd(3) + take(std::move(b));
```

```rust
// unsafe
(*((pick_0(LvalueRef::bind(&mut a), LvalueRef::bind(&mut b))).as_ptr() as *mut i32)) = 9;
... rd_1(LvalueRef::bind(&a)) ...
... {
    temporary!(__tmp_2 = 3);
    rd_1(LvalueRef::bind(&mut __tmp_2))
} ...
... take_2(RvalueRef::bind(&mut b)) ...
// refcount
({
    pick_0(
        LvalueRef::bind(a.as_pointer()),
        LvalueRef::bind(b.as_pointer()),
    )
})
.as_pointer()
.write(9);
... rd_1(LvalueRef::bind(a.as_pointer())) ...
... {
    temporary!(__tmp_2 = Rc::new(RefCell::new(3)));
    rd_1(LvalueRef::bind(__tmp_2.as_pointer()))
} ...
... take_2(RvalueRef::bind(b.as_pointer())) ...
```

In the unsafe model `bind` is given a Rust reference or a raw pointer (`&mut a`,
`&a`, `&raw mut (*p)`, a `*mut T` variable); in the refcount model it is given a
`Ptr<T>`. `std::move` and `std::forward` are transparent: the argument is bound
as an `RvalueRef` only because the parameter is one. In the unsafe model, when
two arguments name the same variable, they are evaluated first, into bindings
such as `let _a: *mut i32 = &mut y;`, and the names are bound:
`twice_4(LvalueRef::bind(_a), _b)`.

The object of a non-static member function is passed the same way, as the first
argument, named `this`:

```cpp
struct S {
  int x;
  int get() const { return x; }
  void set(int v) { x = v; }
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
}
S::set(LvalueRef::bind(&raw mut s), 2);
S::set(LvalueRef::bind(&raw mut (*sp)), 3);
// refcount
impl S {
    pub fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return this.with(|__s| __s.x);
    }
    pub fn set(this: LvalueRef<Self>, mut v: i32) {
        let this = this.as_pointer();
        field!(this, x).write(v);
    }
}
({ S::set(LvalueRef::bind(s.as_pointer()), 2) });
({ S::set(LvalueRef::bind((sp).clone()), 3) });
```

The receiver is `RvalueRef` for a `&&`-qualified member function. A virtual
method other than a destructor takes `&self` or `&mut self`, a constructor takes
`this: *mut Self` (`this: Ptr<Self>`), and the call operator of a lambda is a
closure; none of these use a marker. Inside a method, `this` is the pointer, so
`return *this;` is `return LvalueRef::bind(&mut (*this));` in the unsafe model
and `return LvalueRef::bind((this).clone());` in the refcount model.

Four kinds of reference are not marker types and stay pointers in signatures:

- A reference to a function is the function pointer type.
- A reference to an array is `*mut [T; N]` in the unsafe model, passed as
  `&mut arr`, and a `Ptr<T>` to the first element in the refcount model, passed
  as `arr.decay()`.
- A reference to a `va_list`.
- A reference to an abstract class, `*mut dyn Base` and `PtrDyn<dyn Base>`.

### Class objects passed by value

A parameter of a class type that C++ does not pass in registers (it has a
non-trivial copy or move constructor or destructor), or of a library type whose
type rule does not list `TriviallyCopyable`, is passed as `ParameterObject<T>`: a pointer to
a temporary that the caller constructs.

```cpp
struct Big { int x; Big(int v); Big(const Big &o); ~Big(); };
int bg(Big b) { return b.x; }
bg(big);
```

```rust
// unsafe
pub unsafe fn bg_3(b: ParameterObject<Big>) -> i32 {
    let b = (b.as_ptr() as *mut Big);
    return (*b).x;
}
{
    temporary!(__tmp_4: Big = ZeroInitialization::zero_init());
    ... {
        temporary!(
            __tmp_4,
            Big::constructor_2(&raw mut __tmp_4, LvalueRef::bind(&big))
        );
        bg_3(ParameterObject::bind(&mut __tmp_4))
    } ...
};
// refcount
pub fn bg_3(b: ParameterObject<Big>) -> i32 {
    let b = b.as_pointer();
    return b.with(|__s| __s.x);
}
... bg_3(ParameterObject::bind(__tmp_4.as_pointer())) ...
```

`ParameterObject::bind`, `.as_ptr()` (unsafe) and `.as_pointer()` (refcount) are
the names used. Such a type is also returned through a pointer parameter named
`__return` instead of a Rust return value (see
[Classes and Structs](./classes.md)).

### References passed to rule targets

When a call is translated by a rule, the converter passes each reference
argument in the form that the parameter of the rule's target function declares:

| target parameter type                                  | emitted argument                  |
| ------------------------------------------------------ | --------------------------------- |
| `LvalueRef<T>`                                         | `(ptr).bind_lvalue()`             |
| `LvalueRef<Const<T>>`                                  | `(ptr).bind_lvalue_const()`       |
| `RvalueRef<T>`                                         | `(ptr).bind_rvalue()`             |
| `RvalueRef<Const<T>>`                                  | `(ptr).bind_rvalue_const()`       |
| `ParameterObject<T>`                                   | `(ptr).bind_parameter_object()`   |
| `&T`, `&mut T`                                         | `(&x)`, `(&mut x)`                |
| a pointer type (`*mut T`, `Ptr<T>`)                    | the pointer                       |
| a value                                                | the value, read out of the object |

`ptr` is the pointer to the argument as in [Address-of](#address-of): `&mut v`
or a raw pointer in the unsafe model, `v.as_pointer()` or a `Ptr` in the refcount
model, and a `temporary!` for a prvalue. A parameter whose type is a generic that
only the target has is passed as the marker that corresponds to the C++
reference type the generic is bound to, or as the object itself. The `bind_*`
methods belong to the traits `ReferenceBinding` (`bind_lvalue`, `bind_rvalue`),
`ConstReferenceBinding` (`bind_lvalue_const`, `bind_rvalue_const`) and
`ParameterObjectBinding` (`bind_parameter_object`), which must be implemented
for `*mut T`, `*const T`, `&mut T`, `&T` and `Ptr<T>`.

```cpp
std::vector<int> vec;
vec.push_back(a);
int &e = vec[0];
```

```rust
// unsafe
CxxVector::push_back((&mut vec_).bind_lvalue(), (a));
let e: *mut i32 = &mut (*(vec_).element((0_usize)));
// refcount
CxxVector::push_back((&mut vec_), ({ (*a.borrow()) }));
let e: Ptr<i32> = (vec_).element((0_usize));
```

A rule whose target returns a marker for a C++ reference result has the result
unwrapped like that of a translated function: `((...).as_ptr() as *mut T)` in
the unsafe model, `(...).as_pointer()` or `(...).const_cast()` in the refcount
model. When the C++ function returns a reference to an object that is itself a
reference marker, the converter collapses the two:
`(*((r).as_ptr() as *mut T))` in the unsafe model and
`r.with(|__r| __r.as_pointer())` in the refcount model. How a target declares
its parameters is described in [Writing Rules](../../rules/writing-rules.md).

A destructor is run with
`Destructible::destroy(ReferenceBinding::bind_lvalue(ptr))`.

## Heap

```cpp
int *p = new int(5);
int *arr = new int[3];
D *d = new D(2);      // D has a constructor and a destructor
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
let p: Value<Ptr<i32>> = Rc::new(RefCell::new(Ptr::alloc(5)));
let mut arr: Ptr<i32> = Ptr::alloc_array((0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>());
let mut d: Ptr<D> = {
    let __p = Ptr::alloc(<D>::zero_init());
    D::constructor_1(__p.clone(), 2);
    __p
};
(*p.borrow()).delete();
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
the pointer. Placement `new (buf) T(...)` uses `(buf).cast()` in the unsafe model
and `(buf).reinterpret_cast::<T>()` in the refcount model instead of the
allocation. `delete[]` of a type with a destructor destroys the elements in
reverse order first; their number is
`libcc2rs::malloc_usable_size(...) / size_of::<T>()` in the unsafe model and
`__p.len()` in the refcount model. `new T` without an initializer is
`Ptr::alloc(Default::default())` in the refcount model.
