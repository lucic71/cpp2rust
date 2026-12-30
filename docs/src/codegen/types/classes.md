# Classes and Structs

A C++ class or struct becomes one Rust `struct` with the same fields in the
same order, an `impl` block with its methods, and a set of derives and trait
impls that give it the C++ special members. This page shows what the converter
emits; [Traits](./traits.md) lists every derive and trait and says what each
one provides. Unions have their own page, [Unions](./unions.md).

All the Rust shown here is copied from converter output. The names
`LvalueRef`, `RvalueRef`, `Const`, `ParameterObject`, `ReferenceBinding`,
`CopyAssignable`, `MoveAssignable`, `Destructible`, `DestroyGuard`,
`ZeroInitialization`, `object!`, `assign!`, `temporary!`, `field!` and
`field_ptr!` are hardcoded in the converter and must exist in the runtime
library under exactly these spellings. Both models use the same spelling: the
refcount model imports `libcc2rs::*`, and the unsafe model imports
`libcc2rs::unsafe_model::*`, which re-exports each `XUnsafe` item as `X` (see
[The Translation Pipeline](../pipeline.md#the-file-preamble)).

## The struct

Given

```cpp
struct Point {
  int x;
  int y;
  int sum() const { return x + y; }
  void set(int v) { x = v; }
};
```

the unsafe model produces

```rust
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
impl Point {
    pub unsafe fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Point);
        return (((*this).x) + ((*this).y));
    }
    pub unsafe fn set(this: LvalueRef<Self>, mut v: i32) {
        let this = (this.as_ptr() as *mut Point);
        (*this).x = v;
    }
}
```

and the refcount model produces

```rust
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Point {
    pub fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_pointer();
        return (this.with(|__s| __s.x) + this.with(|__s| __s.y));
    }
    pub fn set(this: LvalueRef<Self>, mut v: i32) {
        let this = this.as_pointer();
        field!(this, x).write(v);
    }
}
```

The pieces, in the order they are emitted for a record:

1. Nested enums, static data members and friend function definitions. Nested
   records and the specializations of nested templates are emitted as top-level
   structs (see [Naming](./naming.md)).
2. `#[repr(C)]`, or `#[repr(C, align(N))]` for a record declared with
   `alignas`, in the unsafe model only.
3. `#[derive(TypeTraits)]` with its helper attributes, for C++ records only (see
   [Traits](./traits.md#typetraits)).
4. The main `#[derive(...)]` list (see [Traits](./traits.md#the-derive-list)),
   followed by `#[memberwise(...)]` when `Memberwise` is derived.
5. In the refcount model, `#[byte_size(N)]` with `sizeof` of the record, and
   `#[byte_align(N)]` when its alignment is above 16.
6. The struct. A field is `pub` when it is public in C++ and private
   otherwise. In the refcount model each field has `#[offset(N)]` with its C++
   byte offset, `#[byte_size(N)]` unless its type is an integer, `float` or
   `double`, and `#[array_len(a, b, ...)]` with one length per dimension when
   it is an array or a `std::array`.
7. `impl Name { ... }` with constructors and non-virtual methods.
8. One `impl Trait for Name` per special member that the class defines (see
   below).
9. `impl IteratorTraits for Name` when `std::iterator_traits<Name>` has an
   `iterator_category` (see [Traits](./traits.md#iteratortraits)).
10. `impl Default for Name` when the class has a default constructor that only
    gives values to the fields (see
    [Default constructors](#default-constructors)).

The field attributes of the refcount model, on a struct with arrays, a pointer
and a union field:

```cpp
struct Arr {
  int grid[2][3];
  std::array<int, 4> arr;
  double d;
  int *p;
  U u;
};
struct alignas(32) Wide {
  int a;
};
```

```rust
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(64)]
pub struct Arr {
    #[offset(0)]
    #[byte_size(24)]
    #[array_len(2, 3)]
    pub grid: Box<[Box<[i32]>]>,
    #[offset(24)]
    #[byte_size(16)]
    #[array_len(4)]
    pub arr: Box<[i32]>,
    #[offset(40)]
    pub d: f64,
    #[offset(48)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
    #[offset(56)]
    #[byte_size(4)]
    pub u: U,
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
#[byte_align(32)]
pub struct Wide {
    #[offset(0)]
    pub a: i32,
}
```

An empty struct that still occupies a byte gets a private field
`__empty: u8` in the unsafe model; the refcount model emits `pub struct E {}`
with `#[byte_size(1)]`.

## Methods

A non-static, non-virtual method takes its object as an explicit first
parameter named `this` and is always called with the type name, never with
method-call syntax:

| C++ method qualifier | First parameter                |
| -------------------- | ------------------------------ |
| none                 | `this: LvalueRef<Self>`        |
| `const`              | `this: LvalueRef<Const<Self>>` |
| `&&`                 | `this: RvalueRef<Self>`        |

```cpp
q.set(3);
int s = p.sum();
int g = std::move(m1).get();   // int get() &&
```

```rust
// unsafe
Point::set(LvalueRef::bind(&raw mut q), 3);
let mut s: i32 = Point::sum(LvalueRef::bind(&raw const p));
let mut g: i32 = M::get(RvalueRef::bind(&raw mut m1));
// refcount
({ Point::set(LvalueRef::bind(q.as_pointer()), 3) });
let mut s: i32 = ({ Point::sum(LvalueRef::bind(p.as_pointer())) });
let mut g: i32 = ({ M::get(RvalueRef::bind(m1.as_pointer())) });
```

The first statement of the body turns the marker back into a pointer and
shadows `this`:

| Model    | Non-const                               | Const                                     |
| -------- | --------------------------------------- | ----------------------------------------- |
| unsafe   | `let this = (this.as_ptr() as *mut T);` | `let this = (this.as_ptr() as *const T);` |
| refcount | `let this = this.as_pointer();`         | `let this = this.as_pointer();`           |

Only `this` gets such a statement. The other reference parameters of a
function are used through their markers (see
[Reference parameters](#reference-parameters)).

A static method has no `this` parameter and is called as `Type::method(args)`.
Methods are `pub` when public in C++; `unsafe fn` in the unsafe model, plain
`fn` in the refcount model. Method names are covered in
[Naming](./naming.md).

In the refcount model a field is read with `this.with(|__s| __s.x)` and written
with `field!(this, x).write(v)`; a pointer to a field is
`field_ptr!(this, x)`.

### Reference parameters

A parameter or return type that is a reference to an object is spelled with a
marker type in the signature of every translated function, method and function
pointer:

| C++         | Rust                  |
| ----------- | --------------------- |
| `T &`       | `LvalueRef<T>`        |
| `const T &` | `LvalueRef<Const<T>>` |
| `T &&`      | `RvalueRef<T>`        |

The exceptions are references to functions, to arrays, to `va_list` and to
abstract classes, which are spelled as the pointer type of the model. A
`volatile` object type adds `Volatile<...>` inside `Const<...>`.

The body uses the parameter through the marker, without converting it first.
The caller binds the argument with the marker type written out:

```cpp
int bump(int &r) { r++; return r; }
bump(n);
```

```rust
// unsafe
pub unsafe fn bump_2(mut r: LvalueRef<i32>) -> i32 {
    (*r).postfix_inc();
    return (*r);
}
bump_2(<LvalueRef<i32>>::bind(&mut n));
// refcount
pub fn bump_2(r: LvalueRef<i32>) -> i32 {
    r.with_mut(|__v| __v.postfix_inc());
    return (r.read());
}
({ bump_2(<LvalueRef<i32>>::bind(n.as_pointer())) });
```

A function that returns a reference ends with
`return <LvalueRef<T>>::bind(...)`:

```cpp
int &pick(int &a, int &b) { return a < b ? a : b; }
```

```rust
// unsafe
pub unsafe fn pick_0(mut a: LvalueRef<i32>, mut b: LvalueRef<i32>) -> LvalueRef<i32> {
    return <LvalueRef<i32>>::bind(if ((*a) < (*b)) {
        (a.as_ptr() as *mut i32)
    } else {
        (b.as_ptr() as *mut i32)
    });
}
// refcount
pub fn pick_0(a: LvalueRef<i32>, b: LvalueRef<i32>) -> LvalueRef<i32> {
    return <LvalueRef<i32>>::bind(if ({ (a.read()) } < { (b.read()) }) {
        (a.as_pointer()).clone()
    } else {
        (b.as_pointer()).clone()
    });
}
```

[Pointers and References](./pointers.md#references) covers references in full.

## Constructors

A constructor is a function that writes into storage it is given. It takes a
pointer to uninitialized storage as its first parameter and returns nothing:

| Model    | First parameter   |
| -------- | ----------------- |
| unsafe   | `this: *mut Self` |
| refcount | `this: Ptr<Self>` |

It is named `constructor_N` (see [Naming](./naming.md)). The body initializes
each field in declaration order, then runs the statements of the C++ body.
Given

```cpp
class Buf {
public:
  explicit Buf(int n) : data_(new int[n]), n_(n) {}
  Buf(const Buf &o) : data_(new int[o.n_]), n_(o.n_) {}
  Buf(Buf &&o) : data_(o.data_), n_(o.n_) { o.data_ = nullptr; }
private:
  int *data_;
  int n_;
};
struct Holder {
  Buf b;
  Point p;
};
```

the unsafe model produces

```rust
pub unsafe fn constructor_2(this: *mut Self, mut n: i32) {
    (&raw mut (*this).data_).write(
        Box::leak((0..(n as usize)).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr(),
    );
    (&raw mut (*this).n_).write(n);
}
pub unsafe fn constructor_4(this: *mut Self, mut o: RvalueRef<Buf>) {
    (&raw mut (*this).data_).write((*o).data_);
    (&raw mut (*this).n_).write((*o).n_);
    (*o).data_ = std::ptr::null_mut();
}
```

and the refcount model produces

```rust
pub fn constructor_2(this: Ptr<Self>, mut n: i32) {
    field!(this, data_).write(Ptr::alloc_array(
        (0..(n as usize)).map(|_| 0_i32).collect::<Box<[i32]>>(),
    ));
    field!(this, n_).write(n);
}
pub fn constructor_4(this: Ptr<Self>, o: RvalueRef<Buf>) {
    field!(this, data_).write(o.with(|__s| __s.data_.clone()));
    field!(this, n_).write(o.with(|__s| __s.n_));
    field!(o, data_).write(Ptr::<i32>::null());
}
```

A field whose own type is constructed by a constructor is built directly in
the field's storage, by passing a pointer to the field as the receiver. The
implicit copy constructor of `Holder`, which clang defines and the converter
translates like a written one, shows both forms:

```rust
// unsafe
pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Holder>>) {
    Buf::constructor_3(&raw mut (*this).b, <LvalueRef<Const<Buf>>>::bind(&(*_a0).b));
    (&raw mut (*this).p).write((*_a0).p);
}
// refcount
pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Holder>>) {
    Buf::constructor_3(
        field_ptr!(this, b),
        <LvalueRef<Const<Buf>>>::bind(field_ptr!(_a0.as_pointer(), b)),
    );
    field!(this, p).write(_a0.with(|__s| __s.p));
}
```

A delegating constructor calls the target constructor with `this` (unsafe) or
`this.clone()` (refcount) as the receiver:

```cpp
explicit Node(int v) : Node(v, 1) {}
```

```rust
// unsafe
pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
    Node::constructor_2(this, v, 1);
}
// refcount
pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
    Node::constructor_2(this.clone(), v, 1);
}
```

Implicit default, copy and move constructors are translated only when they do
real work. A copy constructor that is not user-provided is translated when the
class, a base or a field has a user-written copy constructor; a class whose
copy constructor is trivial has no `constructor_N` for it and is copied as a
value (`let mut q: Point = p;`).

### Default constructors

A default constructor with an empty body, whose fields all have a value that
can be written as an expression, is emitted twice: as `impl Default`, which
builds the value, and as a `constructor_N` that writes that value.

```cpp
Buf() : data_(new int[4]), n_(4) {}
```

```rust
// unsafe
pub unsafe fn constructor_1(this: *mut Self) {
    this.write(<Self as Default>::default());
}
impl Default for Buf {
    fn default() -> Self {
        unsafe {
            Buf {
                data_: Box::leak((0..4_usize).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr(),
                n_: 4,
            }
        }
    }
}
// refcount
impl Default for Buf {
    fn default() -> Self {
        {
            Buf {
                data_: Ptr::alloc_array((0..4_usize).map(|_| 0_i32).collect::<Box<[i32]>>()),
                n_: 4,
            }
        }
    }
}
```

This form requires that the class has no base and no virtual method, that the
constructor is defined in the file that defines the class, that no field
initializer mentions `this`, and that every field of class type is a user
class that is default-initialized and whose default constructor is trivial or
of this form. A default-initialized variable of such a class is
`<Buf>::default()`.

A default constructor with statements in its body is an ordinary
`constructor_N`. A field without an initializer is written with the default
value of its type first:

```cpp
struct Log {
  int n;
  Log() { n = 1; }
  ~Log() {}
};
```

```rust
pub unsafe fn constructor_1(this: *mut Self) {
    (&raw mut (*this).n).write(0_i32);
    (*this).n = 1;
}
```

A class whose default constructor is trivial derives `Default` through
`Trivial` or `TriviallyDefaultConstructible`, as `zero_init()` (see
[Traits](./traits.md#what-each-derive-provides)).

## Constructing objects

How an object is created depends on whether its class has a constructor
function.

A class whose constructors are all trivial (an aggregate) is a Rust value:

```cpp
Point p{1, 2};
Point q = p;
```

```rust
// unsafe
let mut p: Point = Point { x: 1, y: 2 };
let mut q: Point = p;
// refcount, when a pointer to the variable is made
let p: Value<Point> = Rc::new(RefCell::new(Point { x: 1, y: 2 }));
let q: Value<Point> = Rc::new(RefCell::new((*p.borrow())));
```

A local object built by a constructor call uses `object!`:

```cpp
Buf a(3);
Buf b = a;
Buf c = make(5);
Agg g{Node(4), 5};       // struct Agg { Node n; int k; };
std::vector<Item> v;
```

```rust
// unsafe
object!(a, Buf::constructor_2(3));
object!(b, Buf::constructor_3(<LvalueRef<Const<Buf>>>::bind(&a)));
object!(c, (Buf), |c| make_0(c, 5,));
object!(g, (Agg), |g| {
    Node::constructor_1(&raw mut (*g).n, 4);
    (&raw mut (*g).k).write(5);
});
object!(v, (CxxVector<Item>), |v| Constructor::construct((v), ()));
// refcount
object!(a, Buf::constructor_2(3));
object!(
    b,
    Buf::constructor_3(<LvalueRef<Const<Buf>>>::bind(a.as_pointer()))
);
object!(c, (Buf), |c| ({ make_0(c.clone(), 5,) }));
object!(g, (Agg), |g| {
    Node::constructor_1(field_ptr!(g.clone(), n), 4);
    (field_ptr!(g.clone(), k)).write(5);
});
object!(v, (CxxVector<Item>), |v| Constructor::construct(
    (v.clone()),
    ()
));
```

`object!` has three forms:

- `object!(name, Type::ctor(args))`: declares `name`, calls
  `Type::ctor(<pointer to name>, args)`, and creates a guard that runs the
  destructor of `name` at the end of the scope.
- `object!(name, (Type), |name| init)`: declares `name` of type `Type`, and
  runs `init`, in which `name` is a pointer to the storage, then creates the
  guard. Used when the initializer is not a direct constructor call, for
  example a function that returns a class object, an aggregate with a field
  that is constructed, or a library type built by a rule.
- `object!(name, Type(args))`: the same as the first form with the
  constructor named `construct`, for the few constructors that have no
  `constructor_N` (see [Naming](./naming.md)).

In the unsafe model the variable is declared as
`let mut name: Type = zero_init()`, and the pointer is `&raw mut name`. In the
refcount model the variable is a `Value<Type>` and the pointer a `Ptr<Type>`
to it.

A variable that is not built with `object!` but whose type has a destructor
gets a guard right after its declaration:

```rust
// unsafe
let mut h: Holder = <Holder>::default();
let _dtor_h = DestroyGuard::new(&raw mut h);
// refcount
let h: Value<Holder> = Rc::new(RefCell::new(<Holder>::default()));
let _dtor_h = DestroyGuard::new(&h);
```

### Returning class objects

A function that returns a class object which C++ does not pass in registers (a
class with a non-trivial copy constructor or destructor), or a specialization
of a library class template, has no return type. It takes the storage of the
result as a first parameter named `__return`, and the `return` statement
constructs into it:

```cpp
Buf make(int n) { return Buf(n); }
```

```rust
// unsafe
pub unsafe fn make_0(__return: *mut Buf, mut n: i32) {
    Buf::constructor_2(__return, n);
    return;
}
// refcount
pub fn make_0(__return: Ptr<Buf>, mut n: i32) {
    Buf::constructor_2(__return.clone(), n);
    return;
}
```

A by-value parameter of such a type is `ParameterObject<T>`. The caller builds
the argument in a temporary and passes a pointer to it; the body uses the
parameter through the marker:

```cpp
int take(Buf b) { return b.size(); }
take(a);
```

```rust
// unsafe
pub unsafe fn take_1(mut b: ParameterObject<Buf>) -> i32 {
    return Buf::size(LvalueRef::bind(&raw const (*b)));
}
{
    temporary!(__tmp_0: Buf = ZeroInitialization::zero_init());
    ({
        temporary!(
            __tmp_0,
            Buf::constructor_3(&raw mut __tmp_0, <LvalueRef<Const<Buf>>>::bind(&a))
        );
        take_1(ParameterObject::bind(&mut __tmp_0))
    })
};
// refcount
pub fn take_1(b: ParameterObject<Buf>) -> i32 {
    return ({ Buf::size(LvalueRef::bind((b.as_pointer()).clone())) });
}
{
    temporary!(__tmp_0: Value<Buf > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    ({
        temporary!(
            __tmp_0,
            Buf::constructor_3(
                __tmp_0.as_pointer(),
                <LvalueRef<Const<Buf>>>::bind(a.as_pointer())
            )
        );
        take_1(ParameterObject::bind(__tmp_0.as_pointer()))
    })
};
```

A trivially copyable class such as `Point` is passed and returned as a plain
value (`mut s: S`, `-> Point`).

### Temporaries

A class temporary is declared at the start of the block of its full
expression with `temporary!(name: Type = init);` and constructed where it is
used with `temporary!(name, Type::ctor(<pointer to name>, args))` or
`temporary!(name = value)`. The second and third forms evaluate to a pointer
to the temporary, and arrange for its destructor to run at the end of the
block. Temporaries are named `__tmp_N`.
[Temporary Materialization](../temporaries.md) describes them in full.

### `new` and `delete`

```cpp
Buf *pb = new Buf(2);
delete pb;
```

```rust
// unsafe
let mut pb: *mut Buf = {
    let __p: *mut Buf = Box::leak(Box::new(<Buf>::zero_init()));
    Buf::constructor_2(__p, 2);
    __p
};
{
    let __p = pb;
    if !__p.is_null() {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
        ::std::mem::drop(Box::from_raw(__p))
    }
};
// refcount
let mut pb: Ptr<Buf> = {
    let __p = Ptr::alloc(<Buf>::zero_init());
    Buf::constructor_2(__p.clone(), 2);
    __p
};
{
    let __p = pb;
    if !__p.is_null() {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
        __p.delete();
    }
};
```

`new T[n]` is
`Box::leak((0..n).map(|_| default).collect::<Box<[T]>>()).as_mut_ptr()` in the
unsafe model and `Ptr::alloc_array(<same boxed slice>)` in the refcount model.
`delete[] p` of a scalar array is, in the unsafe model, a `Box::from_raw` of a
slice whose length is computed with `libcc2rs::malloc_usable_size`, and
`p.delete()` in the refcount model. For an array of a class with a destructor,
the elements are destroyed first, last to first:

```cpp
Node *nodes = new Node[2];
delete[] nodes;
```

```rust
// unsafe
{
    let __p = nodes;
    if !__p.is_null() {
        for __i in (0..libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
            / ::std::mem::size_of::<Node>())
            .rev()
        {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(__i)));
        }
        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
            __p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                / ::std::mem::size_of::<Node>(),
        )))
    }
};
// refcount
{
    let __p = nodes;
    if !__p.is_null() {
        for __i in (0..__p.len()).rev() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(__i as isize)));
        }
        __p.delete();
    }
};
```

[Pointers and References](./pointers.md#heap) covers heap allocation in full.

## Destructors

A user-provided destructor becomes `impl Destructible`. After the statements
of the body, each field that needs destruction is destroyed, in reverse
declaration order.

```cpp
struct Owner {
  Node a;
  Node b;
  int *p;
  Owner() : a(1), b(2), p(new int(3)) {}
  ~Owner() { delete p; }
};
```

```rust
// unsafe
impl Destructible for Owner {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Owner);
        {
            let __p = (*this).p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).b));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).a));
    }
}
// refcount
impl Destructible for Owner {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.p.clone()).delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, b)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
    }
}
```

A field needs destruction when its type, or the element type of its array
type, is a user class with a user-provided destructor or with a field that
needs destruction, or a library class whose destructor is not trivial.

A class without a user-provided destructor derives `Destructible` instead,
which destroys every field in reverse order (see
[Traits](./traits.md#what-each-derive-provides)).

The converter never emits `impl Drop`. Destructors run because the code that
owns an object calls `Destructible::destroy` on it: the guard created by
`object!`, `temporary!` or `DestroyGuard::new` for locals, the `delete`
expansion for heap objects, the enclosing destructor for fields, and
`libcc2rs::register_static_destructor(|| Destructible::destroy(...))` for
objects with static storage:

```cpp
Node g_node(7);
```

```rust
pub static mut g_node_1: std::cell::LazyCell<Node> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Node = {
            let mut __v: Node = ZeroInitialization::zero_init();
            Node::constructor_2(&raw mut __v, 7);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                std::cell::LazyCell::force_mut(&mut *&raw mut g_node_1),
            ))
        });
        __static
    }
});
```

Library containers written as rules must call `Destructible::destroy` on
their elements themselves.

## Assignment

Assigning a class object with `=` uses the user's or the derived assignment
operator through `assign!`:

```cpp
m1 = m2;
m1 = std::move(m2);
*pb = a;
```

```rust
// unsafe
assign!(m1 = m2);
assign!(m1 = RvalueRef(m2));
assign!((*pb) = a);
// refcount
assign!(m1 = m2);
assign!(m1 = RvalueRef(m2));
assign!(*pb = a);
```

`assign!(dst = src)` calls
`CopyAssignable::copy_assign(ReferenceBinding::bind_lvalue(<pointer to dst>), LvalueRef::bind(<pointer to src>))`,
and with `RvalueRef(src)` it calls `MoveAssignable::move_assign` with
`RvalueRef::bind`. The source is bound before the destination. `RvalueRef(...)`
is written when C++ overload resolution selected a move assignment operator
that the class translates as `MoveAssignable`; `b = std::move(c)` on a class
that only has a copy assignment operator is `assign!(b = c)`. Assigning a
trivially copyable class whose assignment is trivial is a plain Rust
assignment.

A user-written `operator=` with the canonical signature (takes `const T &` or
`T &&`, returns `T &`, not virtual, not deleted, the only one of its kind)
becomes the trait method:

```cpp
M &operator=(const M &o) { v = o.v; return *this; }
M &operator=(M &&o) { v = o.v; o.v = 0; return *this; }
```

```rust
// unsafe
impl CopyAssignable for M {
    unsafe fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<M>>) -> LvalueRef<M> {
        let this = (this.as_ptr() as *mut M);
        (*this).v = (*o).v;
        return <LvalueRef<M>>::bind(&mut (*this));
    }
}
impl MoveAssignable for M {
    unsafe fn move_assign(this: LvalueRef<Self>, mut o: RvalueRef<M>) -> LvalueRef<M> {
        let this = (this.as_ptr() as *mut M);
        (*this).v = (*o).v;
        (*o).v = 0;
        return <LvalueRef<M>>::bind(&mut (*this));
    }
}
// refcount
impl CopyAssignable for M {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<M>>) -> LvalueRef<M> {
        let this = this.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        return <LvalueRef<M>>::bind((this).clone());
    }
}
impl MoveAssignable for M {
    fn move_assign(this: LvalueRef<Self>, o: RvalueRef<M>) -> LvalueRef<M> {
        let this = this.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
        return <LvalueRef<M>>::bind((this).clone());
    }
}
```

An `operator=` with any other signature, such as the by-value parameter of
the copy-and-swap idiom, stays an ordinary method and is called directly. The
converter then adds trait impls that build the argument and forward to it, so
the class still meets `CopyAssignable` (and `MoveAssignable`, unless the class
declares its own move assignment):

```cpp
struct W {
  int *p;
  W() : p(nullptr) {}
  W(const W &o) : p(o.p) {}
  W &operator=(W o) { p = o.p; return *this; }
};
w1 = w2;
```

```rust
// unsafe
impl W {
    pub unsafe fn copy_assign(this: LvalueRef<Self>, mut o: ParameterObject<W>) -> LvalueRef<W> {
        let this = (this.as_ptr() as *mut W);
        (*this).p = (*o).p;
        return <LvalueRef<W>>::bind(&mut (*this));
    }
}
impl CopyAssignable for W {
    unsafe fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        object!(
            __o,
            W::constructor_2(LvalueRef::bind((src.as_ptr() as *const W)))
        );
        W::copy_assign(this, ParameterObject::bind(&raw mut __o));
        this
    }
}
impl MoveAssignable for W {
    unsafe fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            W::constructor_2(LvalueRef::bind((src.as_ptr() as *mut W)))
        );
        W::copy_assign(this, ParameterObject::bind(&raw mut __o));
        this
    }
}
{
    temporary!(__tmp_1: W = ZeroInitialization::zero_init());
    ({
        temporary!(
            __tmp_1,
            W::constructor_2(&raw mut __tmp_1, <LvalueRef<Const<W>>>::bind(&w2))
        );
        W::copy_assign(
            LvalueRef::bind(&raw mut w1),
            ParameterObject::bind(&mut __tmp_1),
        )
    })
};
// refcount
impl CopyAssignable for W {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        object!(__o, W::constructor_2(LvalueRef::bind(src.as_pointer())));
        W::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        this
    }
}
```

A class without a written assignment operator gets one from a derive (see
[Traits](./traits.md#what-each-derive-provides)).

If a class declares a destructor or assignment operator whose body is never
seen in any translation unit, the converter emits the impl at the end of the
file with a body that panics:

```cpp
struct Decl {
  Decl &operator=(const Decl &o);
  ~Decl();
  int x;
};
```

```rust
impl CopyAssignable for Decl {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("Decl::copy_assign is never defined")
    }
}
impl Destructible for Decl {
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!("Decl::destroy is never defined")
    }
}
```

## Operators

An overloaded operator is an ordinary method or function with the name of the
operator (see [Naming](./naming.md)), called like any other method. The
converter does not emit `PartialEq`, `PartialOrd`, `Ord`, `Add` or any other
`std::ops` or `std::cmp` impl for user classes.

```cpp
struct Point {
  bool operator==(const Point &o) const { return x == o.x && y == o.y; }
  bool operator<(const Point &o) const { return x < o.x; }
};
assert(!(p == q));
assert(p < q);
```

```rust
// unsafe
pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Point>>) -> bool {
    let this = (this.as_ptr() as *const Point);
    return (((*this).x) == ((*o).x)) && (((*this).y) == ((*o).y));
}
assert!(
    (!(Point::operator_eq(
        LvalueRef::bind(&raw const p),
        <LvalueRef<Const<Point>>>::bind(&q),
    )))
);
assert!(
    (Point::operator_lt(
        LvalueRef::bind(&raw const p),
        <LvalueRef<Const<Point>>>::bind(&q),
    ))
);
// refcount
pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Point>>) -> bool {
    let this = this.as_pointer();
    return ({ this.with(|__s| __s.x) } == { o.with(|__s| __s.x) })
        && ({ this.with(|__s| __s.y) } == { o.with(|__s| __s.y) });
}
Point::operator_eq(
    LvalueRef::bind(p.as_pointer()),
    <LvalueRef<Const<Point>>>::bind(q.as_pointer()),
)
```

A defaulted `operator<=>` is translated from the body that clang synthesizes,
together with the `operator==` that C++ declares implicitly with it:

```cpp
auto operator<=>(const Item &o) const = default;
```

```rust
// unsafe
pub unsafe fn operator_cmp(
    this: LvalueRef<Const<Self>>,
    o: LvalueRef<Const<Item>>,
) -> libcc2rs::StrongOrdering {
    let this = (this.as_ptr() as *const Item);
    {
        let mut cmp: libcc2rs::StrongOrdering =
            libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).id), &((*o).id)));
        if !(libcc2rs::is_eq((cmp))) {
            return cmp;
        }
    }
    return (*(((&raw const libcc2rs::STRONG_ORDERING_EQUAL).bind_lvalue_const()).as_ptr()
        as *const libcc2rs::StrongOrdering));
}
pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Item>>) -> bool {
    let this = (this.as_ptr() as *const Item);
    return (((*this).id) == ((*o).id));
}
```

The names `libcc2rs::StrongOrdering`, `libcc2rs::is_eq` and
`libcc2rs::STRONG_ORDERING_EQUAL` are not hardcoded: they are the targets of
the rules for `std::strong_ordering` and `std::is_eq`.

A conversion operator is a method named `to_<type>`:

```cpp
explicit operator bool() const { return id != 0; }
int t = it ? 1 : 0;
```

```rust
pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
    let this = (this.as_ptr() as *const Item);
    return (((*this).id) != (0));
}
let mut t: i32 = if Item::to_bool(LvalueRef::bind(&raw const it)) {
    1
} else {
    0
};
```

Library code written as rules reaches these operators through requirement
impls (see [Traits](./traits.md#requirement-impls)), not through Rust operator
traits.

## Inheritance

An abstract class becomes a trait with one method per member function that it
declares (implicit members and the destructor excluded), and a class deriving
from it implements the trait with its overrides. Given

```cpp
struct Shape {
  virtual int area() const = 0;
  virtual void grow(int k) = 0;
};
struct Sq : Shape {
  int s;
  explicit Sq(int s) : s(s) {}
  int area() const override { return s * s; }
  void grow(int k) override { s += k; }
};
Sq sq(2);
Shape *sh = &sq;
sh->grow(1);
```

the unsafe model produces (attributes omitted)

```rust
pub unsafe trait Shape {
    unsafe fn area(&self) -> i32;
    unsafe fn grow(&mut self, k: i32);
}
pub struct Sq {
    pub s: i32,
}
impl Sq {
    pub unsafe fn constructor_1(this: *mut Self, mut s: i32) {
        (&raw mut (*this).s).write(s);
    }
}
unsafe impl Shape for Sq {
    unsafe fn area(&self) -> i32 {
        return ((self.s) * (self.s));
    }
    unsafe fn grow(&mut self, k: i32) {
        self.s += k;
    }
}
object!(sq, Sq::constructor_1(2));
let mut sh: *mut dyn Shape = (&mut sq as *mut Sq);
(*sh).grow(1);
```

and the refcount model produces

```rust
pub trait Shape {
    fn area(&self) -> i32;
    fn grow(&mut self, k: i32);
}
impl Shape for Sq {
    fn area(&self) -> i32 {
        return ({ self.s } * { self.s });
    }
    fn grow(&mut self, mut k: i32) {
        self.s += k;
    }
}
object!(sq, Sq::constructor_1(2));
let mut sh: PtrDyn<dyn Shape> = (sq.as_pointer()).to_dyn::<dyn Shape>(|w| w);
({ (*sh.upgrade().deref_mut()).grow(1) });
```

Virtual methods are the only methods that take `&self` or `&mut self` and are
called with method-call syntax. The `impl Base for Derived` blocks are
collected and emitted at the end of the output file, after the requirement
impls.

Because the base is a trait, pointers to it are `*mut dyn Shape` in the unsafe
model and [`PtrDyn<dyn Shape>`](../../runtime/ptr-dyn.md) in the refcount
model. Only the first base class is considered, and only virtual methods go
through the trait; bases with data members or non-virtual methods, and
multiple inheritance, are outside the supported subset.

## Templates

Class templates are translated by full instantiation: each specialization
used by the program becomes its own struct and `impl` block, named after the
template arguments (see [Naming](./naming.md)). Given

```cpp
template <class T> struct Box {
  T v;
  T get() const { return v; }
};
Box<int> bx{4};
```

`Box<int>` becomes

```rust
pub struct Box_int_ {
    pub v: i32,
}
impl Box_int_ {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Box_int_);
        return (*this).v;
    }
}
```

Nothing is shared between specializations, and Rust generics are not used.
Function templates are handled the same way: each specialization that the
program instantiates is emitted as its own function.

## Records that are never defined

A record that is referenced (usually behind a pointer) but never defined in
any translation unit is emitted at the end of the output as a unit struct:

```rust
// unsafe
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct Fwd;
// refcount
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct Fwd;
```

## Flexible array members

A trailing array member of size 0, 1, or `[]` that C code over-indexes into
memory allocated past the struct is detected with clang's
`isFlexibleArrayMemberLike`. In the unsafe model an access to such a member is
not an array index, which Rust would bounds-check against the declared length,
but pointer arithmetic from the array's start:

```cpp
struct Flex {
  int len;
  char bytes[];
};
fx->bytes[2] = 'a';
char *q = &fx->bytes[1];
```

```rust
// unsafe, attributes omitted
pub struct Flex {
    pub len: i32,
    pub bytes: [libc::c_char; 0],
}
(*(*fx).bytes.as_mut_ptr().add((2) as usize)) = ('a' as libc::c_char);
let mut q: *mut libc::c_char = ((*fx).bytes.as_mut_ptr().add((1) as usize));
```
