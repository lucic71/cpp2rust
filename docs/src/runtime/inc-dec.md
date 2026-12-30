# Increment and Decrement

C's `++` and `--` are expressions: `x++` yields the old value and `++x` the new
one, and both can appear inside a larger expression. Rust only has the `x += 1`
statement, so `inc_dec.rs` defines one trait per operator form:

```rust
pub trait PostfixInc { fn postfix_inc(&mut self) -> Self; }
pub trait PrefixInc  { fn prefix_inc(&mut self) -> &mut Self; }
pub trait PostfixDec { fn postfix_dec(&mut self) -> Self; }
pub trait PrefixDec  { fn prefix_dec(&mut self) -> &mut Self; }
```

Each method updates its operand and returns what the C expression
evaluates to: the postfix forms return a copy of the old value, the prefix forms
a mutable reference to the updated operand, which is an lvalue in C++.

```c
int x = 0;
while (x++ < 100 && x != 50) {
  ++x;
}
```

```rust
let mut x: i32 = 0;
'loop_: while (x.postfix_inc() < 100) && (x != 50) {
    x.prefix_inc();
}
```

The traits are implemented for the integer types (`i8` to `i128`, `u8` to
`u128`, `isize`, `usize`) with wrapping arithmetic, so overflow behaves as C's
unsigned wraparound and never panics, and for `f32` and `f64`.
[`Ptr<T>`](./rc.md#arithmetic) implements them by moving its offset one element:

```c
int *q = p;
++q;
q--;
int y = *q++;
```

```rust
let mut q: Ptr<i32> = (p).clone();
q.prefix_inc();
q.postfix_dec();
let mut y: i32 = (q.postfix_inc().read());
```

A C enum is translated as an integer type alias, so it uses the integer impls:

```rust
pub type Color = u32;
pub const Color_Red: Color = 0;

let mut c: Color = Color_Red;
c.postfix_inc();
```

These four traits are for built-in `++` and `--` only. The overloaded
`operator++` and `operator--` of a user class are translated like its other
methods, and those of library types, iterators included, are requirement traits
defined in `rules/requirements` (`PrefixIncrement`, `PostfixIncrement`,
`PrefixDecrement`, `PostfixDecrement`), which take the operand as a reference:

```cpp
struct It {
  int v;
  It &operator++() { ++v; return *this; }
};

It it{0};
++it;
```

```rust
let it: Value<It> = Rc::new(RefCell::new(It { v: 0 }));
It::operator_inc_1(LvalueRef::bind(it.as_pointer()));
```

The unsafe model uses the same traits for integers and floats. For raw pointers
the same method names come from separate `Unsafe*` traits (`UnsafePrefixInc` and
so on), whose methods are `unsafe fn` and step the pointer with `offset(1)`, so
the generated code reads the same in both models:

```rust
let mut q: *mut i32 = p;
q.prefix_inc();
q.postfix_dec();
let mut y: i32 = (*q.postfix_inc());
```
