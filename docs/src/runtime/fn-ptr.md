# Function Pointers

A C function pointer can be null, compared for equality, cast to another
function pointer type and back, and stored in a `void *`. A Rust `fn` value can
be called and compared, but it is never null and its type is fixed, so the
refcount model translates function pointers as `FnPtr<T>` (`fn_ptr.rs`), where
`T` is the Rust `fn` type of the target. `FnPtr::new(f)` wraps a function and
`FnPtr::null()` is the null pointer.

A call through the pointer is `fp.call(args)`. Calling a null pointer panics
with `ub: null fn pointer call`.

`T` is bounded by the crate-private trait `FnSig`, which is implemented for
safe `fn` types of zero to 24 parameters whose parameter and return types
implement [`FnPtrArg`](#casts). Rust has no way to write an impl for every `fn`
arity at once, so the impls come from a macro. A function with more parameters,
or with a parameter type that is not `FnPtrArg`, cannot be wrapped in an
`FnPtr`.

`FnPtr` stores the function inline, together with its address, which is how
pointers are compared. Creating, copying, and calling a function pointer does
not allocate.

```cpp
typedef int (*int_fn)(int);
int double_it(int x) { return x * 2; }

int_fn fn = double_it;
int rr = fn(5);
```

```rust
let mut fn_: FnPtr<fn(i32) -> i32> = FnPtr::<fn(i32) -> i32>::new(double_it_0);
let mut rr: i32 = ({ fn_.call(5) });
```

`FnPtr<T>` is `Clone`, `Default` (null), `PartialEq` and `Eq` (by address), and
implements `ByteRepr` (with the panicking defaults), `FnPtrArg`, `VaArg`
conversions, and `ErasedPtr`. It also implements requirement traits from
`rules/requirements`: `ZeroInitialization` (null), `Destructible`,
`Cpp17EqualityComparable`, `NotEqualComparable`, the relational operators and
`<=>` by address, `!`, and `Invocable<Args>`, which copy-initializes each
parameter from its argument and calls the function.

## Casts

C code casts function pointers to a different type and calls through that
type. When the two types are not compatible this is undefined behavior, but the
argument types involved usually have the same representation, so implementations
accept the call and programs rely on it. Below, `add_offset` takes an `int *`,
but is called through a pointer that takes a `void *`:

```c
typedef int (*generic_int_fn)(void *, int);
int add_offset(int *base, int offset) { return *base + offset; }

generic_int_fn gfn = (generic_int_fn)add_offset;
int result = gfn(&val, 42);
```

In Rust `fn(Ptr<i32>, i32) -> i32` and `fn(AnyPtr, i32) -> i32` are unrelated
types. `cast` keeps the function that the pointer was created with,
type-erased, and a call through the cast pointer converts each argument to a
common representation, calls the original function, and converts the result
back:

```rust
let mut gfn: FnPtr<fn(AnyPtr, i32) -> i32> =
    FnPtr::<fn(Ptr<i32>, i32) -> i32>::new(add_offset_1).cast::<fn(AnyPtr, i32) -> i32>();
let val: Value<i32> = Rc::new(RefCell::new(100));
let mut result: i32 = ({ gfn.call((val.as_pointer()).to_any(), 42) });
```

The common representation is `ArgRepr`, and the `FnPtrArg` trait
(`fn_ptr_arg.rs`) converts a type to and from it. An `ArgRepr` is either the
bytes of a scalar (`Bytes`), a pointer (`Ptr`), or a value of any other type,
kept by its exact type (`Record`):

- The integer and floating types, `bool` and `()` are `Bytes`. They convert to a
  type of the same size only.
- `Ptr<T>`, `AnyPtr` and `ParameterObject<T>` are `Ptr`. A `Ptr<T>` is recovered
  with `AnyPtr::reinterpret_cast`, so a pointer parameter can change its pointee
  type.
- A translated struct is a `Record`: `#[derive(FnPtrArg)]`, which
  `#[derive(CppRecord)]` includes, boxes the value, and `record_from_repr`
  recovers it if the type is the same. `Box<[VaArg]>`, `FnPtr<T>` and
  `DataMemberPointer` (as its offset) implement the trait too.
- `LvalueRef` and `RvalueRef` implement it by panicking: a function with a
  reference parameter can be called through its own type, but not through a
  cast.
- For the unsafe model, raw pointers, `ParameterObjectUnsafe<T>` and
  `Option<unsafe fn(...) -> R>` implement it.

A mismatch in the number of arguments, in the kind of an argument or in its
size panics with `ub: calling through incompatible fn pointer type` when the
call is made, not when the cast is made. A call through a cast takes at most 16
arguments.

Casting back to a type that the pointer already had (the type it was created
with, or its current one) recovers the function itself, and the call is direct
again. A cast to a different type allocates once, to keep the original function;
direct calls never allocate. Equality compares the address of the function the
pointer was created with, so a cast pointer is equal to the original.

Casting a function pointer to `void *` is `to_any`, and `AnyPtr::cast_fn::<T>`
recovers it, as `Some` only if `T` is the type that was erased:

```c
void *v = (void *)double_it;
int_fn back = (int_fn)v;
```

```rust
let mut v: AnyPtr = FnPtr::<fn(i32) -> i32>::new(double_it_0).to_any();
let mut back: FnPtr<fn(i32) -> i32> = v.cast_fn::<fn(i32) -> i32>().expect("ub:wrong fn type");
```

`reinterpret_cast` and `to_int` on an `AnyPtr` that holds a function panic.

## Lambdas

A lambda is an `FnPtr` too, in both models (see
[Lambdas](../codegen/types/lambdas.md)). The `lambda!` and `lambda_unsafe!`
macros of `libcc2rs-macros` take a block of `let` statements, one per capture,
and the body as a closure with typed parameters:

```cpp
int factor = 3;
auto scale = [factor](int x) { return x * factor; };
assert(scale(4) == 12);
```

```rust
let scale: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(lambda!(
    {
        let factor: Value<i32> = Rc::new(RefCell::new((*factor.borrow())));
    },
    |mut x: i32| -> i32 {
        return (x * (*factor.borrow()));
    }
)));
assert!(({ (({ (*scale.borrow()).call(4,) }) == 12) }));
```

The macro declares a struct `__Lambda` with one field per capture, turns the
body into its `call` method (a use of a capture name in the body becomes
`self.name`), and passes the struct to `FnPtr::from_lambda`, together with the
`call` function and the functions that copy, move and destroy the captures.

In the refcount model a capture by value is a `Value<T>`, initialized with a
copy, and a capture by reference is an `LvalueRef<T>` bound to the captured
variable:

```cpp
int total = 0;
auto add = [&total](int x) { total += x; };
```

```rust
let add: Value<FnPtr<fn(i32)>> = Rc::new(RefCell::new(lambda!(
    {
        let total: LvalueRef<i32> = <LvalueRef<i32>>::bind(total.as_pointer());
    },
    |mut x: i32| {
        {
            total.with_mut(|__v| *__v = *__v + x)
        };
    }
)));
```

A lambda without captures does not need the macro: its body is a Rust closure
that coerces to a `fn`, wrapped by `FnPtr::new` like a named function:

```rust
let plain: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::new(
    |mut x: i32| -> i32 {
        {
            return (x + 1);
        }
    },
)));
```

### Copying, moving and destroying captures

A C++ closure object has a copy constructor, a move constructor and a
destructor, which copy, move and destroy each capture. `FnPtr::copy_from`,
`move_from` and `destroy` run them: for a plain function they do nothing more
than `clone`, and for a lambda they call the `copy_from`, `move_from` and
`destroy` functions that `from_lambda` was given. `clone` itself shares the
captures. Copy-initializing one closure object from another is a `copy_from`:

```cpp
auto g = add;
```

```rust
let g: Value<FnPtr<fn(i32)>> = Rc::new(RefCell::new((*add.borrow()).copy_from()));
```

`lambda!` generates these three functions from the type of each capture, with
the helper traits of `capture.rs`, exported as `libcc2rs::__capture` for the
macro only. For each capture it picks the first that applies:

- A capture declared with `#[copy_constructor(path)]` or
  `#[move_constructor(path)]` is copied or moved by calling `path(dst, src)` on
  zero-initialized storage, with `src` an `LvalueRef` (copy) or `RvalueRef`
  (move). A move falls back to the copy constructor when only that is given. For
  an array capture, the attribute also lists the array dimensions:
  `#[copy_constructor(path, 2, 3)]`.

  ```cpp
  auto own = [h = static_cast<Owner &&>(o)]() { return *h.p; };
  ```

  ```rust
  #[move_constructor(Owner::constructor_2)]
  let h: Value<Owner> = Rc::new(RefCell::new({
      let __v: Value<Owner> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
      Owner::constructor_2(__v.as_pointer(), <RvalueRef<Owner>>::bind(o.as_pointer()));
      Rc::try_unwrap(__v).ok().unwrap().into_inner()
  }));
  ```

- A capture that is itself a lambda (`Value<FnPtr<S>>`) is copied with the
  `Constructor<(LvalueRef<Const<FnPtr<S>>>,)>` of `FnPtr`.
- On a move, a `Value<T>` whose `T` is `MoveConstructible` is moved with
  `Constructor<(RvalueRef<T>,)>`.
- A `Value<T>` whose `T` is `Clone` is cloned into a new `Value`, also when it
  is moved; a `Ptr<T>` is cloned.
- On a copy, a `Value<T>` whose `T` is `CopyConstructible` but not `Clone` is
  copied with `Constructor<(LvalueRef<Const<T>>,)>`.
- Otherwise the lambda is not copyable (or movable), and the function is
  `unreachable!`. The impls above are for `Value<T>` and `Ptr<T>` captures only,
  so this is also what a capture of any other type gets, an `LvalueRef<T>`
  included.

The destructor destroys the captures in reverse order: the elements of a
`Value<Box<[T]>>` with `T: Destructible` in reverse, a `Value<T>` with
`T: Destructible` with `T::destroy`, and nothing for any other capture.

`Constructor`, `CopyConstructible`, `MoveConstructible` and `Destructible` are
requirement traits from `rules/requirements`. `capture.rs` also implements
`Destructible` and `TriviallyDestructible` for `FnPtr<T>` and for `Box<[T]>`
(which destroys the elements in reverse order), and the unsafe twins for
`FnPtr<T>`, `[T; N]` and `Option<unsafe fn(...) -> R>` of up to 8 parameters.

### Generic lambdas

A generic lambda is an `FnPtr<Generic>`: `lambda!(Generic, { captures },
closure, closure, ...)` takes one closure per instantiation that the program
uses. `spec::<U>(index)` gives the `FnPtr<U>` of the instantiation at `index`:

```cpp
auto twice = [](auto x) { return x + x; };
int a = twice(4);
double b = twice(1.5);
```

```rust
let twice: Value<FnPtr<Generic>> = Rc::new(RefCell::new(lambda!(
    Generic,
    {},
    |mut x: i32| -> i32 {
        return (x + x);
    },
    |mut x: f64| -> f64 {
        return (x + x);
    }
)));
let mut a: i32 = ({ (*twice.borrow()).spec::<fn(i32) -> i32>(0).call(4) });
let mut b: f64 = ({ (*twice.borrow()).spec::<fn(f64) -> f64>(1).call(1.5_f64) });
```

Calling an `FnPtr<Generic>` itself, or asking `spec` for a type that is not the
one at that index, panics.

### The unsafe model

The unsafe model translates function pointers as `Option<unsafe fn(...) -> R>`,
where `None` is the null pointer, a call unwraps the option, and a cast is a
`transmute`:

```rust
let mut fn_: Option<unsafe fn(i32) -> i32> = Some(double_it_0 as unsafe fn(i32) -> i32);
let mut rr: i32 = (fn_).unwrap()(5);
let mut gfn: Option<unsafe fn(*mut ::libc::c_void, i32) -> i32> =
    std::mem::transmute::<
        Option<unsafe fn(*mut i32, i32) -> i32>,
        Option<unsafe fn(*mut ::libc::c_void, i32) -> i32>,
    >(Some(add_offset_1 as unsafe fn(*mut i32, i32) -> i32));
```

It uses `FnPtr` only for lambdas. The converter writes `lambda!` in both models;
in the unsafe model that name is the `unsafe_model` alias of `lambda_unsafe!`,
which builds the `FnPtr` with `from_lambda_unsafe`, whose captures are plain
values accessed through `&mut self`, and a capture by reference is an
`LvalueRefUnsafe<T>` (spelled `LvalueRef<T>` through `unsafe_model`):

```rust
let mut scale: FnPtr<fn(i32) -> i32> = lambda!(
    {
        let factor: i32 = factor;
    },
    |mut x: i32| -> i32 {
        return ((x) * (factor));
    }
);
assert!(((scale.call(4,)) == (12)));
let mut total: i32 = 0;
let mut add: FnPtr<fn(i32)> = lambda!(
    {
        let total: LvalueRef<i32> = <LvalueRef<i32>>::bind(&mut total);
    },
    |mut x: i32| {
        (*total) += x;
    }
);
```
