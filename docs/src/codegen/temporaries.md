# Temporary Materialization

A C++ prvalue has no address. Where C++ needs one, for example to bind a
reference to `5` or to `Item(2)`, the compiler materializes a temporary object.
The converter does the same: it declares storage for the temporary, constructs
the object in it where C++ evaluates the expression, and passes a pointer to it.

The `temporary!` macro (`libcc2rs-macros/src/temporary.rs`) has three forms:

| Form                       | Effect                                                                |
| -------------------------- | --------------------------------------------------------------------- |
| `temporary!(t: T = init);` | declares the storage `t` and an empty slot for its destructor guard   |
| `temporary!(t, construct)` | runs `construct`, arms the guard, evaluates to a pointer to `t`       |
| `temporary!(t = value)`    | assigns `value` to `t`, arms the guard, evaluates to a pointer to `t` |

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
int take(Item i) { return i.v; }

int a = get(5);
int b = use(Item(2));
const int &r = 40 + 2;
const Item &kept = Item(9);
int c = take(Item(3));
int d = take(kept);
```

## Temporaries of a full-expression

A temporary lives until the end of its full-expression. The converter wraps the
full-expression in a block, declares the storage at the start of that block,
and constructs the temporary at its use:

```rust
// unsafe
let mut a: i32 = {
    temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
    ({
        temporary!(__tmp_2 = 5);
        get_0(LvalueRef::bind(&mut __tmp_2))
    })
};
let mut b: i32 = {
    temporary!(__tmp_3: Item = ZeroInitialization::zero_init());
    ({
        temporary!(__tmp_3, Item::constructor_1(&raw mut __tmp_3, 2));
        use_1(LvalueRef::bind(&mut __tmp_3))
    })
};
```

```rust
// refcount
let mut a: i32 = {
    temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    ({
        temporary!(__tmp_2 = Rc::new(RefCell::new(5)));
        get_0(LvalueRef::bind(__tmp_2.as_pointer()))
    })
};
let mut b: i32 = {
    temporary!(__tmp_3: Value<Item > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    ({
        temporary!(__tmp_3, Item::constructor_1(__tmp_3.as_pointer(), 2));
        use_1(LvalueRef::bind(__tmp_3.as_pointer()))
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

Because the storage is declared before the expression and constructed inside
it, a temporary in an operand that is not evaluated is never constructed, and
its guard does nothing:

```cpp
bool e = a && use(Item(6));
```

```rust
// unsafe
let mut e: bool = {
    temporary!(__tmp_10: Item = ZeroInitialization::zero_init());
    (a != 0)
        && (({
            temporary!(__tmp_10, Item::constructor_1(&raw mut __tmp_10, 6));
            use_1(LvalueRef::bind(&mut __tmp_10))
        }) != 0)
};
```

## Temporaries bound to a reference

A temporary bound to a reference variable lives as long as the reference
([class.temporary]/6). Its storage is declared in the enclosing block, before
the declaration of the reference, so its guard runs when that block ends:

```rust
// unsafe
temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
let r: LvalueRef<Const<i32>> =
    <LvalueRef<Const<i32>>>::bind(temporary!(__tmp_4 = ((40) + (2))));
temporary!(__tmp_5: Item = ZeroInitialization::zero_init());
let kept: LvalueRef<Const<Item>> = <LvalueRef<Const<Item>>>::bind(temporary!(
    __tmp_5,
    Item::constructor_1(&raw mut __tmp_5, 9)
));
```

```rust
// refcount
temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
let r: LvalueRef<Const<i32>> =
    <LvalueRef<Const<i32>>>::bind(temporary!(__tmp_4 = Rc::new(RefCell::new((40 + 2)))));
temporary!(__tmp_5: Value<Item > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
let kept: LvalueRef<Const<Item>> = <LvalueRef<Const<Item>>>::bind(temporary!(
    __tmp_5,
    Item::constructor_1(__tmp_5.as_pointer(), 9)
));
```

When the reference is a global, the temporary is emitted as a `static` of its
own in the form that [Global Variables](./globals.md) describes, with a
registered static destructor if its type has a destructor.

```rust
// const int &g = 5;   unsafe
static mut __tmp_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 5 });
pub static mut g_3: std::cell::LazyCell<LvalueRef<Const<i32>>> =
    std::cell::LazyCell::new(|| unsafe {
        <LvalueRef<Const<i32>>>::bind(std::cell::LazyCell::force_mut(&mut *&raw mut __tmp_0))
    });
```

```rust
// const int &g = 5;   refcount
thread_local!(
    static __tmp_0: Value<i32> = Rc::new(RefCell::new(5));
    pub static g_3: LvalueRef<Const<i32>> =
        <LvalueRef<Const<i32>>>::bind(__tmp_0.with(Value::as_pointer));
);
```

## Arguments passed by value

A parameter of class type that C++ does not pass in registers (a class with a
non-trivial copy constructor or destructor), or of a library class template
type, is declared as `ParameterObject<T>`: the callee receives a pointer to
an object that the caller owns (see [Type Mappings](./types/mappings.md)).
The caller materializes the argument in a temporary of the full-expression and
binds the parameter to it. A prvalue argument is constructed in the storage of
the temporary; any other argument is copied or moved into it:

```rust
// unsafe
let mut c: i32 = {
    temporary!(__tmp_8: Item = ZeroInitialization::zero_init());
    ({
        temporary!(__tmp_8, Item::constructor_1(&raw mut __tmp_8, 3));
        take_2(ParameterObject::bind(&mut __tmp_8))
    })
};
let mut d: i32 = {
    temporary!(__tmp_9: Item = ZeroInitialization::zero_init());
    ({
        temporary!(__tmp_9 = (*kept).clone());
        take_2(ParameterObject::bind(&mut __tmp_9))
    })
};
```

```rust
// refcount
let mut c: i32 = {
    temporary!(__tmp_8: Value<Item > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    ({
        temporary!(__tmp_8, Item::constructor_1(__tmp_8.as_pointer(), 3));
        take_2(ParameterObject::bind(__tmp_8.as_pointer()))
    })
};
let mut d: i32 = {
    temporary!(__tmp_9: Value<Item > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    ({
        temporary!(__tmp_9 = Rc::new(RefCell::new((*kept.upgrade().deref()).clone())));
        take_2(ParameterObject::bind(__tmp_9.as_pointer()))
    })
};
```

The guard of the temporary destroys the argument at the end of the
full-expression of the call, after the callee has returned. The callee does
not destroy its parameter.

## Arguments of rules

Whether a prvalue argument of a rule is materialized depends on how the C++
side of the rule declares the parameter:

- A parameter declared by value with a scalar type, such as `std::size_t`,
  gets the value itself, and no temporary exists.
- A parameter declared as a reference gets a pointer to an object, which the
  converter wraps in the binding call of the reference (`bind_lvalue`,
  `bind_lvalue_const`, `bind_rvalue`). A prvalue argument is materialized
  first.
- A parameter declared by value with a class type that is passed as a
  `ParameterObject`, or with a template parameter as its type, is bound to a
  materialized temporary, like a by-value class argument of a translated
  function.

The vector rules declare `resize(std::size_t n)` and `push_back(T1 &&value)`:

```cpp
std::vector<int> v;
v.resize(5);
v.push_back(3);
```

```rust
// unsafe
CxxVector::resize((&mut v).bind_lvalue(), (5_usize));
CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (3)).bind_rvalue());
// refcount
CxxVector::resize((v.as_pointer()).bind_lvalue(), (5_usize));
CxxVector::push_back_rvalue(
    (v.as_pointer()).bind_lvalue(),
    ((Rc::new(RefCell::new(3))).as_pointer()).bind_rvalue(),
);
```

The temporary of `3` above has no `temporary!` storage: it is the expression
`&mut (3)`, or a fresh `Value`, written where the argument is used. The
converter uses this form when all of the following hold:

- the Rust target of the rule is a single expression, without blocks or
  statements, and does not evaluate the argument conditionally;
- the call cannot hand the temporary back, that is, it does not return a
  pointer, or a reference of the type of the parameter;
- the type of the temporary has no destructor and is not constructed in its
  storage by a constructor.

Otherwise the temporary gets `temporary!` storage in the block of the
full-expression, like the argument of a translated function. A class object
with a destructor:

```cpp
std::vector<Item> items;
items.push_back(Item(1));
```

```rust
// unsafe
{
    temporary!(__tmp_0: Item = ZeroInitialization::zero_init());
    CxxVector::push_back_rvalue(
        (&mut items).bind_lvalue(),
        (temporary!(__tmp_0, Item::constructor_1(&raw mut __tmp_0, 1))).bind_rvalue(),
    )
};
```

`std::max` returns a reference of the type of its parameters, and its targets
are blocks, so its temporaries are constructed in statements before the
expansion of the rule and live until the end of the full-expression:

```rust
// int m = std::max(1, 2);   unsafe
let mut m: i32 = {
    temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
    temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
    (*{
        temporary!(__tmp_6 = 1);
        temporary!(__tmp_7 = 2);
        (({
            let __a = (&mut __tmp_6).bind_lvalue_const().as_const_ptr();
            let __b = (&mut __tmp_7).bind_lvalue_const().as_const_ptr();
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        })
        .as_ptr() as *const i32)
    })
};
```

```rust
// int m = std::max(1, 2);   refcount
let mut m: i32 = {
    temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    temporary!(__tmp_7: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    {
        temporary!(__tmp_6 = Rc::new(RefCell::new(1)));
        temporary!(__tmp_7 = Rc::new(RefCell::new(2)));
        (({
            let __a = (__tmp_6.as_pointer()).bind_lvalue_const().as_pointer();
            let __b = (__tmp_7.as_pointer()).bind_lvalue_const().as_pointer();
            if LessThanComparable::is_less(
                __a.clone().bind_lvalue_const(),
                __b.clone().bind_lvalue_const(),
            ) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        })
        .as_pointer()
        .read())
    }
};
```

Either way the storage is created by the converter, never by the rule target.
[Rule Rewriting](../rules/rewriting.md) describes how the arguments are
substituted into a rule target.
