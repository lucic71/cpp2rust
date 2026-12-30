# Global Variables

A variable with static storage duration (a namespace-scope variable, a `static`
data member, or a `static` local) becomes a Rust `static`. Its initializer runs
lazily in Rust, so the converter also emits a function that forces every
namespace-scope variable and static data member in declaration order before
`main` runs, which gives the C++ order of dynamic initialization within a
translation unit.

The examples on this page are converter output for:

```cpp
struct Item {
  int v;
  Item(int x) : v(x) {}
  ~Item() {}
};
int counter = 3;
const int limit = 10;
int table[3] = {1, 2, 3};
Item item(7);
static int hidden = counter + 1;
int next() {
  static int calls = 0;
  return ++calls;
}
```

## The unsafe model

Each variable is a `static mut` holding a `std::cell::LazyCell`:

```rust
pub static mut counter_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 3 });
pub static mut table_2: std::cell::LazyCell<[i32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [1, 2, 3] });
pub static mut hidden_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    ((*std::cell::LazyCell::force_mut(&mut *&raw mut counter_0)) + (1))
});
```

Every use goes through `LazyCell::force_mut`:

| C++                 | Rust                                                                                 |
| ------------------- | ------------------------------------------------------------------------------------ |
| `counter += 1`      | `(*std::cell::LazyCell::force_mut(&mut *&raw mut counter_0)) += 1`                   |
| `int *p = &counter` | `(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_0)) as *mut i32)` |
| `table[1]`          | `(*std::cell::LazyCell::force_mut(&mut *&raw mut table_2))[(1) as usize]`            |
| `item.v`            | `(*std::cell::LazyCell::force_mut(&mut *&raw mut item_3)).v`                         |

## The refcount model

A `Value<T>` cannot be a true Rust global. A global must be `Sync`, since every
thread can reach it, and both `Rc` and `RefCell` are single-threaded types: the
reference counter and the borrow checks are not atomic. Each variable is
therefore a `thread_local!` holding a `Value<T>`, which gives each thread its
own copy. That matches the original semantics because `cpp2rust` does not
support multi-threaded code. `thread_local!` initializers are lazy too.

```rust
thread_local!(
    pub static counter_0: Value<i32> = Rc::new(RefCell::new(3));
);
thread_local!(
    pub static table_2: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
);
thread_local!(
    pub static hidden_4: Value<i32> =
        Rc::new(RefCell::new((counter_0.with(|rc| *rc.borrow()) + 1)));
);
```

Uses go through `LocalKey::with`:

| C++                 | Rust                                                                            |
| ------------------- | ------------------------------------------------------------------------------- |
| `counter` (read)    | `counter_0.with(\|rc\| *rc.borrow())`                                           |
| `counter += limit`  | `counter_0.with(\|rc\| *rc.borrow_mut() += limit_1.with(\|rc\| *rc.borrow()))`  |
| `int *p = &counter` | `(counter_0.with(\|v\| v.as_pointer()))`                                        |
| `table[1]`          | `{ let __idx0 = (1) as usize; table_2.with(\|rc\| rc.borrow()[__idx0]) }`       |
| `item.v`            | `{ (*item_3.with(Value::clone).borrow()).v }`                                   |

Unlike locals (see [Boxing](./types/boxing.md)), every global object is boxed
in a `Value`, whether its address is taken or not.

## References

A global of reference type holds the reference marker that a local reference
holds (see [Type Mappings](./types/mappings.md)), bound in the initializer.
In the refcount model it is not boxed in a `Value`, and a use clones the
marker out of the thread-local:

```cpp
int base = 1;
int &alias = base;
// alias = 5;
```

```rust
// unsafe
pub static mut alias_2: std::cell::LazyCell<LvalueRef<i32>> = std::cell::LazyCell::new(|| unsafe {
    <LvalueRef<i32>>::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut base_1)))
});
(*(*std::cell::LazyCell::force_mut(&mut *&raw mut alias_2))) = 5;
```

```rust
// refcount
thread_local!(
    pub static alias_2: LvalueRef<i32> = <LvalueRef<i32>>::bind(base_1.with(|v| v.as_pointer()));
);
alias_2.with(Clone::clone).write(5);
```

A reference global that binds to a temporary is described in
[Temporary Materialization](./temporaries.md).

## Class objects and their destructors

A global of class type is constructed inside the initializer, over
zero-initialized storage, like any other object (see
[Classes and Structs](./types/classes.md)). If the type has a non-trivial
destructor, the initializer also registers a closure that destroys the object:

```rust
// unsafe
pub static mut item_3: std::cell::LazyCell<Item> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Item = {
            let mut __v: Item = ZeroInitialization::zero_init();
            Item::constructor_1(&raw mut __v, 7);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                std::cell::LazyCell::force_mut(&mut *&raw mut item_3),
            ))
        });
        __static
    }
});
```

```rust
// refcount
thread_local!(
    pub static item_3: Value<Item> = {
        let __static: Value<Item> = Rc::new(RefCell::new({
            let __v: Value<Item> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Item::constructor_1(__v.as_pointer(), 7);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                item_3.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
```

The same form is used for a global of a library type whose C++ destructor is
not trivial. For `std::vector<int> gv;` the construction line is the rule's
`Constructor::construct((&raw mut __v), ());` and the rest is identical, so the
Rust type that the rule maps to must implement `ZeroInitialization` and
`Destructible`.

`libcc2rs::register_static_destructor` (`libcc2rs/src/static_storage.rs`)
pushes the closure on a stack. `libcc2rs::cpp2rust_exit`, which the generated
`main` calls with the result of the translated `main`, pops and runs the
closures, so that objects are destroyed in the reverse order of their
construction, and then exits the process.

## Static locals

A `static` local is emitted as a `static` item next to its function, without
`pub`, and is used the same way. It is not forced at startup, so it is
initialized on its first use, as in C++:

```rust
// unsafe
pub unsafe fn next_5() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut calls_6)).prefix_inc());
}
static mut calls_6: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
```

```rust
// refcount
pub fn next_5() -> i32 {
    return (*(*calls_6.with(Value::clone).borrow_mut()).prefix_inc());
}
thread_local!(
    static calls_6: Value<i32> = Rc::new(RefCell::new(0));
);
```

## Initialization order

At the end of the file the converter emits `__cpp2rust_init_globals`, which
forces the namespace-scope variables and static data members in the order of
their declarations. The generated `main` calls it first:

```rust
// unsafe
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const counter_0);
    std::cell::LazyCell::force(&*&raw const limit_1);
    std::cell::LazyCell::force(&*&raw const table_2);
    std::cell::LazyCell::force(&*&raw const item_3);
    std::cell::LazyCell::force(&*&raw const hidden_4);
}
```

```rust
// refcount
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
pub fn __cpp2rust_init_globals() {
    let _ = counter_0.with(|_| ());
    let _ = limit_1.with(|_| ());
    let _ = table_2.with(|_| ());
    let _ = item_3.with(|_| ());
    let _ = hidden_4.with(|_| ());
}
```

An initializer that reads another global, such as `hidden` above, forces that
global on the way, whatever the order.

When a compilation database is translated, the function forces the globals of
all translation units, in the order in which the units are converted. A global
that several units declare is emitted, and forced, once.
