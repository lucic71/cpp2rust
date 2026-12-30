# Unions

Given

```cpp
union Number {
  int i;
  float f;
  unsigned char bytes[4];
};

Number u;
u.i = 42;
u.f = 1.5f;
Number *up = &u;
up->i = 7;
int *ip = &u.i;
unsigned char b0 = u.bytes[0];
Number u2 = {3};
Number u3 = u;
```

the unsafe model produces

```rust
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union Number {
    pub i: i32,
    pub f: f32,
    pub bytes: [u8; 4],
}

let mut u: Number = <Number>::default();
u.i = 42;
u.f = 1.5_f32;
let mut up: *mut Number = (&mut u as *mut Number);
(*up).i = 7;
let mut ip: *mut i32 = (&mut u.i as *mut i32);
let mut b0: u8 = u.bytes[(0) as usize];
let mut u2: Number = Number { i: 3 };
let mut u3: Number = u;
```

and the refcount model produces

```rust
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct Number {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl Number {
    pub fn i(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn f(this: Ptr<Self>) -> Ptr<f32> {
        this.reinterpret_cast()
    }
    pub fn bytes(this: Ptr<Self>) -> Ptr<u8> {
        this.reinterpret_cast()
    }
}

let u: Value<Number> = Rc::new(RefCell::new(<Number>::default()));
Number::i(u.as_pointer()).write(42);
Number::f(u.as_pointer()).write(1.5_f32);
let mut up: Ptr<Number> = (u.as_pointer());
Number::i(up.clone()).write(7);
let mut ip: Ptr<i32> = (Number::i(u.as_pointer())).clone();
let mut b0: u8 = (elem!(Number::bytes(u.as_pointer()), 0).read());
let u2: Value<Number> = Rc::new(RefCell::new({
    let __u: Value<Number> = Rc::new(RefCell::new(<Number>::default()));
    Number::i(__u.as_pointer()).write(3);
    Rc::try_unwrap(__u).ok().unwrap().into_inner()
}));
let u3: Value<Number> = Rc::new(RefCell::new((*u.borrow()).clone()));
```

(The `#[derive(TypeTraits)]` group is emitted in C++ only.)

## Unsafe model

A union is a Rust `union` with `#[repr(C)]` and the same derive attributes as a
struct (see [Classes and Structs](./classes.md)), one field per member with the
types a struct would have. A union without members gets the field
`__empty: u8`. Members are read and written like struct fields; the whole
function is `unsafe`, so no extra block is needed. An initializer list is
`Number { i: 3 }`, naming the member that C++ initializes, and a union without
an initializer is `<Number>::default()`.

## Refcount model

Rust unions are unusable from safe code, so the refcount model stores the union
as one byte buffer, `__bytes: Box<[u8]>`, of the size of the union, and emits
one accessor function per member. Each accessor takes a pointer to the union and
[reinterprets](../../runtime/reinterpret.md) it as the member type, returning a
`Ptr<T>`; for an array member, a `Ptr` to the element type.

The struct is declared with
`#[derive(ByteRepr, Clone, ZeroInitialization)] #[byte_size(N)]`, after the
usual record derives, and its field with
`#[offset(0)] #[byte_size(N)] #[array_len(N)]`, where `N` is `sizeof` the union.

A member access is a call of the accessor on a pointer to the union, and the
read or write goes through the returned pointer as described in
[Pointers and References](./pointers.md#dereference-and-member-access):

| C++                     | Rust                                                   |
| ----------------------- | ------------------------------------------------------ |
| `u.i = 42`              | `Number::i(u.as_pointer()).write(42)`                  |
| `u.i` (read)            | `Number::i(u.as_pointer()).read()`                     |
| `up->i = 7`             | `Number::i(up.clone()).write(7)`                       |
| `&u.i`                  | `Number::i(u.as_pointer())`                            |
| `u.bytes[0]`            | `elem!(Number::bytes(u.as_pointer()), 0).read()`       |
| `s.v.list.count = 3`    | `field!(anon_1::list(field_ptr!(s.as_pointer(), v)), count).write(3_i64)` |
| `s.v.list.count` (read) | `anon_1::list(field_ptr!(s.as_pointer(), v)).with(\|__s\| __s.count)` |

The last two rows are a field `v` of a struct `s` whose type is an unnamed
union, emitted as `anon_1`, and whose member `list` is a struct.

Because every member views the same bytes, writing through one member and
reading through another has C's semantics: the bytes are reinterpreted, not
converted. The member types must therefore implement `ByteRepr`. Since the
accessors work on a pointer, they also work on a union that is itself reached
through a reinterpreted pointer, e.g., a `char` buffer cast to a union pointer:

```cpp
char buf[8] = {0};
Number *np = (Number *)buf;
np->i = 4;
```

```rust
let buf: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 8])));
let mut np: Ptr<Number> =
    decay_copy(buf.as_pointer().bind_lvalue()).reinterpret_cast::<Number>();
Number::i(np.clone()).write(4);
```

An initializer list builds the union in a temporary `Value`, writes the
initialized member through its accessor, and takes the value out with
`Rc::try_unwrap(__u).ok().unwrap().into_inner()`. A copy is a `clone()`.

## Anonymous unions

An anonymous union member of a struct is a union type named `anon_N` and a field
of the same name:

```cpp
struct W { Color c; union { int i; float f; }; };
w.i = 3;
```

```rust
// unsafe
pub struct W {
    pub c: Color,
    pub anon_0: anon_0,
}
w.anon_0.i = 3;
// refcount
pub struct W {
    #[offset(0)]
    pub c: Color,
    #[offset(4)]
    #[byte_size(4)]
    pub anon_0: anon_0,
}
anon_0::i(field_ptr!(w.as_pointer(), anon_0)).write(3);
```
