# Temporary Materialization

A C++ prvalue has no address. Where C++ needs one, for example to bind a
reference to `5` or to `Item(2)`, the compiler materializes a temporary object.
The converter does the same: it declares storage for the temporary, constructs
the object in it where C++ evaluates the expression, and passes a pointer to it.

The `temporary!` macro (`libcc2rs-macros`; described from the library side
under [Objects](../runtime/rc.md#objects)) has three forms:

| Form                          | Effect                                                              |
| ----------------------------- | ------------------------------------------------------------------- |
| `temporary!(t: T = init);`    | declares the storage `t` and an empty slot for its destructor guard |
| `temporary!(t, construct)`    | runs `construct`, arms the guard, evaluates to a pointer to `t`     |
| `temporary!(t = value)`       | assigns `value` to `t`, arms the guard, evaluates to a pointer to `t` |

The pointer is `&mut t` in the unsafe model and `t.as_pointer()` in the
refcount model. The guard calls `Destructible::destroy` on the temporary when
the block that holds the storage ends, and only if the temporary was
constructed, since C++ may skip its evaluation (`a && f(T())`). Temporaries are
named `__tmp_N`.

The examples on this page are converter output for:

```cpp
struct Item {
  int v;
  Item(int x) : v(x) {}
  ~Item() {}
};
int get(const int &x) { return x; }
int use(const Item &i) { return i.v; }

int a = get(5);
int b = use(Item(2));
const int &r = 40 + 2;
const Item &kept = Item(9);
```

## Temporaries of a full-expression

A temporary lives until the end of its full-expression. The converter wraps the
full-expression in a block, declares the storage at the start of that block,
and constructs the temporary at its use:

```rust
// unsafe
let mut a: i32 = {
    temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
    ({
        temporary!(__tmp_0 = 5);
        get_7(LvalueRef::bind(&mut __tmp_0))
    })
};
let mut b: i32 = {
    temporary!(__tmp_1: Item = ZeroInitialization::zero_init());
    ({
        temporary!(__tmp_1, Item::constructor_1(&raw mut __tmp_1, 2));
        use_8(LvalueRef::bind(&mut __tmp_1))
    })
};
```

```rust
// refcount
let mut a: i32 = {
    temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    ({
        temporary!(__tmp_0 = Rc::new(RefCell::new(5)));
        get_7(LvalueRef::bind(__tmp_0.as_pointer()))
    })
};
let mut b: i32 = {
    temporary!(__tmp_1: Value<Item > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    ({
        temporary!(__tmp_1, Item::constructor_1(__tmp_1.as_pointer(), 2));
        use_8(LvalueRef::bind(__tmp_1.as_pointer()))
    })
};
```

A scalar is assigned (`temporary!(t = value)`); a class object is constructed
in the storage by its constructor (`temporary!(t, construct)`), as every class
object is (see [Classes and Structs](./types/classes.md)). In the refcount
model the storage is always a `Value<T>`, because a pointer to it is made.

The storage starts as `ZeroInitialization::zero_init()`, so the type of every
temporary must implement `ZeroInitialization`. This includes the Rust types
that type rules map library types to.

## Temporaries bound to a reference

A temporary bound to a reference variable lives as long as the reference
([class.temporary]/6). Its storage is declared in the enclosing block, before
the declaration of the reference, so its guard runs when that block ends:

```rust
// unsafe
temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
let r: *const i32 = temporary!(__tmp_2 = ((40) + (2)));
temporary!(__tmp_3: Item = ZeroInitialization::zero_init());
let kept: *const Item = temporary!(__tmp_3, Item::constructor_1(&raw mut __tmp_3, 9));
```

```rust
// refcount
temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
let r: Ptr<i32> = temporary!(__tmp_2 = Rc::new(RefCell::new((40 + 2))));
temporary!(__tmp_3: Value<Item > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
let kept: Ptr<Item> = temporary!(__tmp_3, Item::constructor_1(__tmp_3.as_pointer(), 9));
```

When the reference is a global, the temporary is emitted as a `static` of its
own in the form that [Global Variables](./globals.md) describes, with a
registered static destructor if its type has a destructor.

```rust
// const int &g = 5;   unsafe
static mut __tmp_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 5 });
pub static mut g_0: std::cell::LazyCell<*const i32> =
    std::cell::LazyCell::new(|| unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut __tmp_0) });
```

```rust
// const int &g = 5;   refcount
thread_local!(
    static __tmp_0: Value<i32> = Rc::new(RefCell::new(5));
    pub static g_0: Ptr<i32> = __tmp_0.with(Value::as_pointer);
);
```

## Arguments of rules

Whether a prvalue argument of a rule is materialized depends on how the target
of the rule declares the parameter, which
[Rule Rewriting](../rules/rewriting.md#how-a-placeholder-is-filled) describes.
A target that takes the argument by value gets the value itself, and no
temporary exists:

```rust
// v.push_back(3);   both models: the target takes the element by value
CxxVector::push_back((&mut v).bind_lvalue(), (3));   // unsafe
CxxVector::push_back((&mut v), (3));                 // refcount
```

A target that takes a pointer gets a pointer to a materialized temporary, like
a call of a translated function. Here the unsafe target of `std::max` takes
pointers and the refcount one takes values:

```rust
// int m = std::max(1, 2);   unsafe
let mut m: i32 = {
    temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
    temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
    {
        temporary!(__tmp_0 = 1);
        temporary!(__tmp_1 = 2);
        (*{
            let __a: *const _ = (&mut __tmp_0);
            let __b: *const _ = (&mut __tmp_1);
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        })
    }
};
```

```rust
// int m = std::max(1, 2);   refcount
let mut m: i32 = libcc2rs::max((1), (2));
```

Either way the storage is created by the converter, never by the rule target.
