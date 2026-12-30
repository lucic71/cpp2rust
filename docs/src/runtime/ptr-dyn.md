# Virtual Classes

A pointer to a virtual class cannot be a `Ptr<T>`. `Ptr<T>` requires `T: Sized`,
the implicit bound on every generic parameter, and a virtual class is translated
as a Rust trait, whose trait object `dyn T` is unsized and cannot satisfy that
bound. The runtime provides a dedicated `PtrDyn<dyn T>` type, declared with
`T: ?Sized`, for these pointers, kept separate so the generic `Ptr` pays no cost
for dynamic dispatch.

A `PtrDyn` is created at the point where C++ converts a derived pointer to a
base pointer. `Ptr::to_dyn` takes the weak reference out of the `Ptr<Derived>`
and applies Rust's unsized coercion to it, turning a `Weak<RefCell<Derived>>`
into a `Weak<RefCell<dyn Base>>`, without ever upgrading it. The coercion itself
is written by the code generator as the closure `|w| w`, whose return type
selects the target trait object.

> [!NOTE]
>
> This coercion is why the pointee cell is a plain `RefCell` behind `Weak`
> rather than a struct of the runtime's own: `Weak` already implements it, and a
> new type could only opt in through the nightly-only `CoerceUnsized` trait.

The conversion looks like this:

```cpp
struct Base { virtual int f() const = 0; };
struct Derived : Base { int f() const override { return 1; } };

Derived d;
Base *b = &d;
int r = b->f();
```

```rust
pub trait Base {
    fn f(&self) -> i32;
}

object!(d, Derived::constructor_1());
let mut b: PtrDyn<dyn Base> = (d.as_pointer()).to_dyn::<dyn Base>(|w| w);
let mut r: i32 = ({ (*b.upgrade().deref()).f() });
```

`PtrDyn::default()` is the null pointer; a virtual call through it panics with
`ub: null pointer`.

An object made by `new` is converted in the same way, from the `Ptr<Derived>`
that the allocation gives:

```cpp
Base *h = new Derived();
```

```rust
let mut h: PtrDyn<dyn Base> = {
    let __p = Ptr::alloc(<Derived>::zero_init());
    Derived::constructor_1(__p.clone());
    __p
}
.to_dyn::<dyn Base>(|w| w);
```

A virtual call goes through `upgrade`, which returns a `StrongPtrDyn<dyn T>`
holding the strong reference; its `deref` and `deref_mut` borrow the object and
the call dispatches through the trait's vtable.

> [!WARNING]
>
> `StrongPtrDyn` has the hazards of [`StrongPtr`](./rc.md#strong-pointers): it
> holds a strong reference that can outlive the object's C++ lifetime, and even
> as a temporary it spans the whole virtual call, so a method that deletes its
> own object panics on `delete` (`ub: invalid delete`).

`PtrDyn` is far smaller than `Ptr`: it is either null or a weak reference to a
single object, and it does not record whether the object is on the stack or on
the heap. It has no arithmetic, no comparison, no `delete`, no array kinds, and
no byte view, and no method that tests for null. `to_dyn` is only defined for
null pointers and for pointers to a single `Value` at offset 0 (a variable or a
`Ptr::alloc` allocation); for any other pointer it panics with
`ub: invalid upcast`, so a base pointer to a field, or into an array of
polymorphic objects (a `Derived arr[N]` walked through a `Base *`), cannot be
formed.
