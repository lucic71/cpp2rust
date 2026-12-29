# Rule Rewriting

When a rule [matches](./matching.md), the converter does not call the target
function. It expands the body of the target at the use, substituting the
translated arguments for the parameters `a0`, `a1`, ... and the bound types for
the generics `T1`, `T2`, ... The body is the list of fragments that the
[Rules IR](./ir.md#rust-ir-ir_unsafejson-and-ir_refcountjson) stores, and the
same expansion code serves both models. A rule body is written against Rust
references and values; what the converter puts in their stead depends on the
declared parameter type, on what the body does with the parameter, and on what
the argument is at the use.

All Rust on this page that is not a rule is output of the converter for the
rules in the repository, with `-std=c++23`.

## Arguments

The arguments of a rule are numbered like the parameters of the source rule:

- For a member call or a member access, `a0` is the object and the call
  arguments follow. For `p->f(x)`, `a0` is the pointer `p`; the converter
  dereferences it where the rule expects the object.
- For a free function call, a construction or a braced initialization, the
  arguments are those of the use.
- For a rewritten comparison, the two operands as written.
- Default arguments of the use are arguments like the others.

## Fragments

| Fragment | Emitted as |
| --- | --- |
| `text` | the text, verbatim |
| `generic` `Tn` | the translation of its [binding](./matching.md#bindings): a Rust type, a reference marker such as `LvalueRef<Const<i32>>`, or a value |
| `placeholder` `aN` | the translated argument, see below, in parentheses |
| `method_call` | the receiver fragments followed by the body fragments; rewritten in the refcount model, see [The `with_mut` rewrite](#the-with_mut-rewrite) |
| `ref_expr` | the reference that the rule returns, see [Returning references](#returning-references) |
| `generic_call` `Tn::method(args)` | `<Type>::method(args)`, or `<Type as Trait<_, ...>>::method(args)` when a bound on `Tn` names a trait whose requirement declares `method` |
| `va_args` | `Box::<[VaArg]>::from([...])` of the arguments after the last fixed parameter |
| `ret` | the storage that the result is constructed in, for constructor rules that take `ret` |

`T1::default_constructed()` is special: unless the type is a user-defined class
with a non-trivial default constructor, it is emitted as the default value of
the type instead of the call.

A body with several statements is wrapped in `{ }` so that it stays one
expression.

## How a placeholder is filled

### By the declared parameter type

```cpp
void add(std::vector<int> &v, int floor) {
  v.push_back(floor);
}
```

```rust
// rules/vector/tgt_refcount.rs, same text in tgt_unsafe.rs
fn f80<T1: ..., T2: ..., T3>(a0: &mut CxxVector<T1, T2>, a1: T3) {
    CxxVector::push_back(a0, a1)
}
```

```rust
// refcount
CxxVector::push_back(((v).clone()).bind_lvalue(), (floor));
// unsafe
CxxVector::push_back((v).bind_lvalue(), (floor));
```

| Declared parameter | What the placeholder becomes |
| --- | --- |
| `T` (a value) that the body moves | the value of the argument; an object of a user-defined class is copy or move constructed, as C++ would |
| `&T` that the body reads | the object, read through whatever reaches it: `(*a).size()` in unsafe, `(*v.upgrade().deref()).size()` or `(*v.borrow()).size()` in refcount, `(v1).size()` for an unboxed local |
| `&mut T` that the body modifies | the object as an lvalue; in refcount this is where the [rewrites below](#refcount-borrowing-the-object) apply |
| `&T` or `&mut T` that the body passes on as a reference (`f(a0)`) | `&` or `&mut` of the object |
| `&mut T` that the body passes to a function that also accepts a pointer (`impl ObjectAccess<T>` in the shim; the IR marks the parameter `accepts_pointer`) | a pointer to the object with `.bind_lvalue()`, as above; in refcount, `&mut local` instead when the argument is a local variable that no pointer is ever made to: `CxxVector::push_back((&mut v1), (1))` |
| `Ptr<T>`, `*mut T`, `*const T` where C++ passes a reference | a pointer to the argument |
| `LvalueRef<T>`, `LvalueRef<Const<T>>`, `RvalueRef<T>`, `RvalueRef<Const<T>>` | a pointer to the argument followed by `.bind_lvalue()`, `.bind_lvalue_const()`, `.bind_rvalue()`, `.bind_rvalue_const()` |
| `ParameterObject<T>` | a pointer to the argument followed by `.bind_parameter_object()` |
| a generic that only the target has | the value, or a pointer and the `bind_*` method of the reference type that the generic is [bound to](./matching.md#generics-that-only-the-target-has) |
| a pointer type where C++ passes a pointer by value | the translated pointer |

When a pointer to the argument is needed:

- an array argument gives a pointer to its first element;
- an argument with no address (a literal, a call result) is first stored in a
  [temporary](../codegen/temporaries.md), converted to the C++ parameter type,
  and the pointer is to that temporary;
- an argument whose Rust type differs from that of the parameter although the
  C++ types are the same (`size_t` and `unsigned long`) gets a pointer cast.

The last parameter of a rule whose source ends in a parameter pack receives all
remaining arguments as one tuple, each reference bound to its marker, followed
by a tag that selects the constructor overload when there are several; or the
constructed object itself when C++ code could not tell the difference. See
[Emitted trait implementations](./loading.md#emitted-trait-implementations).

### By the access

The IR records, for each placeholder, how the body uses it. For parameters that
are not passed as pointers:

- `borrow`: the argument is read. Scalars are read by value, with the implicit
  conversion to the C++ parameter type if there is one.
- `borrow_mut`: the argument is converted as an lvalue.
- `move`: the argument is converted as a fresh value. For a user-defined class
  the move or copy constructor that C++ would pick is called.
- `take`: a temporary or a trivially copyable argument is just its value;
  otherwise `std::mem::take(&mut <lvalue>)`, or
  `<ptr>.with_mut(std::mem::take)` in refcount when the object is reached
  through a pointer.

A placeholder that the IR marks `conditional` (inside a closure, a loop or a
branch) counts as evaluated any number of times, which matters below.

## Evaluating arguments once and in order

C++ evaluates each argument once, before the call. A body may mention a
parameter several times, not at all, or in another order. The converter binds
an argument to a variable before the body when it has side effects and the body
would not evaluate it exactly once and in order, when it is a computed value or
a temporary that the body uses more than once, or when it is a string literal
used more than once. Arguments evaluated before such an argument are bound too,
to keep the order. For an assignment operator the order is right to left.

Values are bound with `let` in a block around the body; if any bound argument
is an object that the rule refers to, all are bound by a `match`, objects as
pointers, which keeps their temporaries alive until the end of the statement:

```rust
{ let mut __tmp_0 = { ... }; <body> }
match (<ptr>, <value>,) { (__tmp_0, mut __tmp_1,) => { <body> } }
```

Rule bodies therefore need no local variables just to avoid evaluating a
parameter twice.

## Refcount: borrowing the object

In the refcount model an object that is not an unboxed local lives in a
`RefCell`, and is reached through a `Value` or a `Ptr`. A `&mut T` parameter
then stands for a mutable borrow. The unsafe converter needs none of the
following and emits the body as is.

### The `with_mut` rewrite

A method call in a rule body is stored as a `method_call` fragment, receiver
and rest apart. When the receiver is a parameter with `borrow_mut` or `take`
access, and the argument is a C++ pointer or is reached through a pointer (a
reference, a dereference), the call is emitted inside a closure over the
pointee, typed with the declared parameter type:

```cpp
std::unique_ptr<int> steal(std::unique_ptr<int> &u) { return std::move(u); }
```

```rust
// rules/unique_ptr/tgt_refcount.rs
fn f12<T1>(a0: &mut Option<Value<T1>>) -> Option<Value<T1>> {
    a0.take()
}
```

```rust
// refcount
__return.write(u.with_mut(|__v: &mut Option<Value<i32>>| __v.take()));
// unsafe
__return.write((*u).take());
```

If the receiver has several placeholders the first one is used. With `borrow`
or `move` access, for a local value, or when the object is already borrowed for
the whole call, receiver and body are simply concatenated.

### Borrowing for the whole call

If the body uses a parameter two or more times, at least once mutably, the
parameter is not passed as a pointer, and the argument has no side effects, the
object is borrowed once around the whole body and every use of the parameter
becomes `(*__bN)`. This applies to objects reached through a pointer and to
boxed locals:

```cpp
void grow(std::string &s) { s.append(2, s[0]); }
```

```rust
// rules/string/tgt_refcount.rs
fn f21(a0: &mut Vec<i8>, a1: usize, a2: i8) -> &mut Vec<i8> {
    a0.pop();
    a0.resize(a0.len() + a1, a2);
    a0.push(0);
    a0
}
```

```rust
{
    let mut __tmp_0 = { (index!(s, 0_usize).read()) };
    s.with_mut(|__b0| {
        (*__b0).pop();
        (*__b0).resize((*__b0).len() + (2_usize), (__tmp_0));
        (*__b0).push(0);
    })
};
```

A boxed local whose result is used on the spot is not borrowed this way; each
use then borrows separately, `(*local.borrow_mut()).pop();`.

### Evaluating the other arguments first

The example above also shows the third rewrite. While the body holds a mutable
borrow, evaluating another argument that borrows the same `RefCell` would
panic. So the arguments that the body only reads are evaluated before the
borrow and bound to variables, here `s[0]` into `__tmp_0`. Exempt are arguments
that borrow nothing: constants, and the values of local scalars and of unboxed
locals. An object is copied first only if the rule moves it; otherwise a
pointer to it is taken first, if the rule takes one.

Both models also do this, independently of `RefCell`, for an argument that the
body reads after a statement that modified a `&mut` parameter, when the two may
be the same object.

### Rules that assign

A body that only assigns a parameter, `*a0 = <value>;`, optionally followed by
returning `a0`, is translated like a C++ assignment to the argument: the value
is computed first, then the object is borrowed and written.

```cpp
std::unique_ptr<int> p, q;
p = std::move(q);
```

```rust
// rules/unique_ptr/tgt_unsafe.rs
fn f14<'a, T1>(a0: &'a mut Option<Box<T1>>, a1: &mut Option<Box<T1>>) -> &'a mut Option<Box<T1>> {
    *a0 = a1.take();
    a0
}
```

```rust
// refcount
{ (*p.borrow_mut()) = { (*q.borrow_mut()).take() }; };
// unsafe
{ p = (q).take(); };
```

The value must not mention `a0` again, and the body must have no other
statement.

## Returning references

A rule whose source returns a reference ends its body with the reference:
the parameter alone (`a0`), or an element of it (`&mut a0[i]`, `&a0[i]`). The
IR stores it as a trailing `ref_expr` fragment; the statements before it are
the effect of the rule. In the refcount model this shape is mandatory for a
target that returns a Rust reference (see
[Registering the rules](./loading.md#registering-the-rules)). The converter
picks a translation by how the result is used:

```cpp
std::size_t f(std::string &s) {
  std::string local = "a";
  local.append(2, 'x');                         // 1. result unused
  std::string &r = s.append(2, 'y');            // 2. a pointer is needed
  std::size_t n = local.append(1, 'z').size();  // 3. used on the spot
  return r.size() + n;
}
```

1. **Unused.** Only the effect is emitted.
2. **A pointer to the object is needed.** In unsafe, when the address of the
   result is taken or a reference is bound to it, the reference becomes
   `&raw mut` or `&raw const`. In refcount, whenever the argument is not an
   unboxed local, or the address is taken, the effect is followed by a pointer
   to the argument itself; for an element, by the pointer to the elements of
   the argument offset by the index that the rule wrote between `[` and `]`.

   ```rust
   // refcount
   let r: Ptr<Vec<i8>> = s.with_mut(|__b0| {
       (*__b0).pop();
       (*__b0).resize((*__b0).len() + (2_usize), ('y' as i8));
       (*__b0).push(0);
       s
   });
   // unsafe
   let r: *mut Vec<libc::c_char> = {
       (*s).splice(...);
       &raw mut (*s)
   };
   ```

3. **Used on the spot.** The body is emitted as a block that ends in the
   reference, and dereferenced. If the rule has no effect and no argument had
   to be bound, the operand of the reference is emitted directly.

   ```rust
   // unsafe
   let mut n: usize = ((*{
       (local).splice(...);
       &mut (local)
   })
   .len() - 1);
   ```

A rule may also return a pointer type (`Ptr<T>`, `*mut T`); the converter then
dereferences the result where the C++ expression is used as an object. A rule
that returns a value or a generic where C++ returns a reference (as the
refcount `std::max` does) has its result turned into a pointer with
`.as_pointer()`, or `.const_cast()` for a reference to const, unless the
generic was bound to the object type.

## Preprocessor-side rewrites

A few properties of the fragments that the converter relies on are decided by
`rule-preprocessor` (see [The Rule Preprocessors](./preprocessors.md)):

- For a parameter declared `&T` or `&mut T`, a `*` written directly in front
  of the parameter is dropped from the text, since the substituted argument is
  already the object: `*a0 = x` and `a0.len()` both see the object.
- A use of such a parameter that is not `*a0`, `a0.f`, `a0.f()` or `a0[i]` is
  a use of the reference itself: `f(a0)`, `f(&mut *a0)`, a trailing `a0`. The
  placeholder is marked `by_ref`, and the converter passes a reference or a
  pointer there, as the tables above say.
- `libcc2rs::move_constructed(&mut aN)` (`move_constructed_unsafe` in the unsafe
  model; `move_constructed(&aN)` on a refcount pointer parameter) gives the
  placeholder the `take` access. When the parameter is declared `&mut T` or is
  a refcount pointer, the `move_constructed(...)` call is dropped from the
  text and the converter emits the take shown above in its stead.
- A method call on a parameter is split into receiver and body, which is what
  makes the `with_mut` rewrite possible.

## What a rule author can rely on

- The body is expanded textually at the use. Translated arguments are spliced
  into it, so a local variable of the body can capture a name that an argument
  uses; locals use reserved-looking names (`__s`, `__len`).
- Each argument is evaluated once and in C++ order whatever the body does.
- In refcount, the converter evaluates the arguments that the body reads before
  it borrows a `&mut T` parameter.
- The same target text is expanded in both models unless `tgt_refcount.rs` has
  its own version of the rule.
