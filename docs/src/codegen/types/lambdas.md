# Lambdas

A lambda becomes an [`FnPtr`](../../runtime/fn-ptr.md) in both models. Its type
is `FnPtr<fn(A) -> R>`, with the signature of the lambda's call operator, so it
can be written wherever C++ names the closure type: a variable, a struct field,
a parameter of an instantiated template, or `decltype`. A call is
`f.call(args)`.

Given

```cpp
int total = 0;
auto accumulate = [total](int x) mutable {
  total += x;
  return total;
};
accumulate(1);
```

the unsafe model produces

```rust
let mut total: i32 = 0;
let mut accumulate: FnPtr<fn(i32) -> i32> = lambda!(
    {
        let total: i32 = total;
    },
    |mut x: i32| -> i32 {
        total += x;
        return total;
    }
);
accumulate.call(1);
```

and the refcount model produces

```rust
let total: Value<i32> = Rc::new(RefCell::new(0));
let accumulate: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(lambda!(
    {
        let total: Value<i32> = Rc::new(RefCell::new((*total.borrow())));
    },
    |mut x: i32| -> i32 {
        (*total.borrow_mut()) += x;
        return (*total.borrow());
    }
)));
({ (*accumulate.borrow()).call(1) });
```

## The lambda macro

A lambda with captures, or a generic lambda, is written with `lambda!` in
both models. The unsafe model gets it from `libcc2rs::unsafe_model`, where it
is the macro `lambda_unsafe!`. The names `lambda!`, `Generic`, `FnPtr`,
`.call`, `.spec`, `.copy_from()` and `.move_from()` are hardcoded in the
converter. The macro takes:

- a block with one `let` per capture, giving its name, its type and the value
  it is initialized with when the lambda is created;
- a closure with the lambda's parameters, its return type and the translated
  body.

The macro declares a hidden struct with one field per capture, and makes the
body the `call` method of that struct. The body is written with the names of
the captures, as the C++ body is, so the macro adds `self.` in front of each
capture name in it, which makes the name refer to the field of the struct.
The refcount `lambda!` above expands to (paths shortened)

```rust
{
    struct __Lambda {
        total: Value<i32>,
    }
    impl __Lambda {
        fn call(&self, mut x: i32) -> i32 {
            (*self.total.borrow_mut()) += x;
            return (*self.total.borrow());
        }
        fn copy_from(&self) -> Self { /* copies each capture */ }
        fn move_from(&self) -> Self { /* moves each capture */ }
        fn destroy(&self) { /* destroys the captures in reverse order */ }
    }
    FnPtr::<fn(i32) -> i32>::from_lambda(
        __Lambda {
            total: Rc::new(RefCell::new((*total.borrow()))),
        },
        __Lambda::call,
        __Lambda::copy_from,
        __Lambda::move_from,
        __Lambda::destroy,
    )
}
```

The struct is local to the expression and its type is erased by the `FnPtr`,
so it never appears in the translated program. The initializers are not part
of the method: they are evaluated where the lambda is written, so `total`
there is the enclosing variable, while `total` in the body is `self.total`.

The two macros differ in how the methods receive the struct. `lambda!` takes
it by `&self`, since the captures of the refcount model are `Value`s and are
written through their cells, and builds the `FnPtr` with `from_lambda`.
`lambda_unsafe!` takes it by `&mut self`, since the captures of the unsafe
model are plain fields, wraps the body in `unsafe`, and builds the `FnPtr`
with `from_lambda_unsafe`.

Every use of a capture name in the body gets the `self.`, so the body cannot
give that name to something else. A variable declared in the body, or a
parameter of a closure in it, with the name of a capture is the compile error

```text
`total` shadows a capture of the lambda
```

## Captures

The captures are the ones of the C++ closure type, which clang computes also for
`[=]` and `[&]`.

| Capture      | Unsafe model   | Refcount model  |
| ------------ | -------------- | --------------- |
| `[x]`        | `T`            | `Value<T>`      |
| `[&x]`       | `LvalueRef<T>` | `LvalueRef<T>`  |
| `[n = expr]` | `T`            | `Value<T>`      |
| `[this]`     | `*mut S`       | `Value<Ptr<S>>` |
| `[*this]`    | `S`            | `Value<S>`      |

A capture by copy holds its own copy, made when the lambda is created, and keeps
its value between calls. A capture by reference holds a reference marker bound
to the variable and is dereferenced in the body:

```cpp
int base = 10;
auto add_base = [&base](int x) { return x + base; };
```

```rust
// unsafe
let mut base: i32 = 10;
let mut add_base: FnPtr<fn(i32) -> i32> = lambda!(
    {
        let base: LvalueRef<i32> = <LvalueRef<i32>>::bind(&mut base);
    },
    |mut x: i32| -> i32 {
        return ((x) + (*base));
    }
);
// refcount
let base: Value<i32> = Rc::new(RefCell::new(10));
let add_base: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(lambda!(
    {
        let base: LvalueRef<i32> = <LvalueRef<i32>>::bind(base.as_pointer());
    },
    |mut x: i32| -> i32 {
        return (x + (base.read()));
    }
)));
```

An init-capture is initialized with its expression: `[n = base + 1]` is
`let n: i32 = ((base) + (1));` in the unsafe model and
`let n: Value<i32> = Rc::new(RefCell::new(((*base.borrow()) + 1)));` in the
refcount model.

A captured `this` or `*this` is the capture `this_`, and members are accessed
through it:

```cpp
auto a = [this](int x) { return x + k; };
auto b = [*this](int x) { return x + k; };
```

```rust
// unsafe
let this_: *mut S = this;          // body: (*this_).k
let this_: S = (*this);            // body: (*(&raw mut this_)).k
// refcount
let this_: Value<Ptr<S>> = Rc::new(RefCell::new((this).clone()));
                                   // body: (*this_.borrow()).with(|__s| __s.k)
let this_: Value<S> = Rc::new(RefCell::new((*this.upgrade().deref())));
                                   // body: this_.as_pointer().with(|__s| __s.k)
```

A local constant that the body uses without capturing it is replaced by its
initializer:

```cpp
const int k = 5;
auto usek = [](int x) { return x + k; };
```

```rust
let mut usek: FnPtr<fn(i32) -> i32> = FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
    unsafe {
        return ((x) + (5));
    }
});
```

### Captures of class type

A by-copy capture whose class has a translated copy or move constructor is
initialized in its own storage and annotated with the constructors, which the
macro calls when the lambda itself is copied or moved:

```cpp
Item it;
auto cap = [&n, it](int a) { return a + n + it.id; };
```

```rust
// unsafe
let mut cap: FnPtr<fn(i32) -> i32> = lambda!(
    {
        let n: LvalueRef<i32> = <LvalueRef<i32>>::bind(&mut n);
        #[copy_constructor(Item::constructor_2)]
        let it: Item = {
            let mut __v: Item = ZeroInitialization::zero_init();
            Item::constructor_2(&raw mut __v, <LvalueRef<Const<Item>>>::bind(&it));
            __v
        };
    },
    |mut a: i32| -> i32 {
        return (((a) + (*n)) + (it.id));
    }
);
let _dtor_cap = DestroyGuard::new(&raw mut cap);
// refcount
#[copy_constructor(Item::constructor_2)]
let it: Value<Item> = Rc::new(RefCell::new({
    let __v: Value<Item> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
    Item::constructor_2(
        __v.as_pointer(),
        <LvalueRef<Const<Item>>>::bind(it.as_pointer()),
    );
    Rc::try_unwrap(__v).ok().unwrap().into_inner()
}));
```

The attributes are `#[copy_constructor(path)]` and `#[move_constructor(path)]`;
for a captured array of class objects the path is followed by the array
dimensions, `#[copy_constructor(Item::constructor_2, 2)]` for `Item arr[2]`.
Captures without an attribute are copied, moved and destroyed according to
their type by helper traits in `libcc2rs::__capture`: a capture that is itself
a lambda is copied and moved with the lambda's own constructors, a type with a
C++ move constructor is moved with it, any other type is copied with `Clone`,
also when it is moved, and a capture with a C++ destructor is destroyed with
it. A lambda whose captures need destruction gets a `DestroyGuard` like any
other local.

Copying a lambda object calls `copy_from()` and moving it `move_from()`:

```cpp
auto c2 = accumulate;
```

```rust
// unsafe
let mut c2: FnPtr<fn(i32) -> i32> = accumulate.copy_from();
// refcount
let c2: Value<FnPtr<fn(i32) -> i32>> =
    Rc::new(RefCell::new((*accumulate.borrow()).copy_from()));
```

## Lambdas without captures

A lambda without captures needs no struct and is a function pointer built from a
closure:

```cpp
auto one = [](int x) { return x + 1; };
```

```rust
// unsafe
let mut one: FnPtr<fn(i32) -> i32> = FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
    unsafe {
        return ((x) + (1));
    }
});
// refcount
let one: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::new(
    |mut x: i32| -> i32 {
        {
            return (x + 1);
        }
    },
)));
```

Converting it to a function pointer gives, in the refcount model, a clone of
the lambda, which already has the type of the function pointer:
`apply_0({ (*one.borrow()).clone() }, 1)`. The unsafe model translates
function pointers as `Option<unsafe fn(A) -> R>`, so the conversion emits
`Some(|mut x: i32| -> i32 { unsafe { ... } })` with the closure again (see
[Function Pointers](./fn-pointers.md)).

A lambda without captures can be default-constructed since C++20. The
translation of `decltype(one) other;` emits the closure again.

## Generic lambdas

A generic lambda has the type `FnPtr<Generic>`. The macro gets the marker
`Generic` first, and one closure per specialization of the call operator that
the program instantiates. A call selects the specialization by its signature
and index:

```cpp
auto gen = [](auto a) { return a; };
gen(1);
```

```rust
// unsafe
let mut gen_: FnPtr<Generic> = lambda!(Generic, {}, |mut a: i32| -> i32 {
    return a;
});
gen_.spec::<fn(i32) -> i32>(0).call(1)
// refcount
let gen_: Value<FnPtr<Generic>> =
    Rc::new(RefCell::new(lambda!(Generic, {}, |mut a: i32| -> i32 {
        return a;
    })));
(*gen_.borrow()).spec::<fn(i32) -> i32>(0).call(1)
```

A generic lambda uses `lambda!` even when it has no captures. With two
specializations the macro gets two closures, and each call names its own:

```cpp
auto g2 = [y](auto a, auto b) { return a + b + y; };
double d = g2(1, 2.0) + g2(1, 2);
```

```rust
// unsafe
let mut g2: FnPtr<Generic> = lambda!(
    Generic,
    {
        let y: i32 = y;
    },
    |mut a: i32, mut b: f64| -> f64 {
        return (((a as f64) + (b)) + (y as f64));
    },
    |mut a: i32, mut b: i32| -> i32 {
        return (((a) + (b)) + (y));
    }
);
let mut d: f64 = ((g2.spec::<fn(i32, f64) -> f64>(0).call(1, 2_f64))
    + (g2.spec::<fn(i32, i32) -> i32>(1).call(1, 2) as f64));
```

## Return slots

A lambda that returns a class object by value follows the same convention as
a function (see
[Returning class objects](./classes.md#returning-class-objects)): the closure
has a first parameter `__return` and no return type.

```cpp
auto mk = [](int x) { Item i; i.id = x; return i; };
Item made = mk(3);
```

```rust
// unsafe
let mut mk: FnPtr<fn(*mut Item, i32)> =
    FnPtr::<fn(*mut Item, i32)>::new(|__return: *mut Item, mut x: i32| unsafe {
        let mut i: Item = <Item>::default();
        let _dtor_i = DestroyGuard::new(&raw mut i);
        i.id = x;
        Item::constructor_3(__return, <RvalueRef<Item>>::bind(&mut i));
        return;
    });
object!(made, (Item), |made| mk.call(made, 3,));
// refcount
object!(made, (Item), |made| ({
    (*mk.borrow()).call(made.clone(), 3)
}));
```
