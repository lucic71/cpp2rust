# Iterators

A C++ iterator is a pointer-like object: it is dereferenced, compared against
`end()`, and moved with `++` and `--`, and it stays usable across the statements
of a loop body. Rust iterators are consumed by a `for` loop and cannot be
compared or stepped backwards, so C++ iterators are represented by values of
their own.

The core defines only one iterator, `CStringIterator`. The iterator types of the
library containers, the iterator category traits and the loop adapter are
defined under `rules/` and are described here only as far as they use the core.

## CStringIterator

`iterators.rs` defines a Rust iterator over the characters of a C string, up to
the null terminator:

```rust
pub struct CStringIterator<T: CChar = u8> { /* a Ptr<T> */ }

impl<T: CChar> std::iter::Iterator for CStringIterator<T> {
    type Item = T;
    // next() reads the character, stops at T::default(), and advances.
    // count() is the length of the string, without walking it.
}
```

It is made by `Ptr::<T>::to_c_string_iterator()` (see [C Strings](./cstr.md)).

## Pointers as iterators

A [`Ptr<T>`](./rc.md) has everything a C++ random access iterator over a
contiguous buffer needs: `offset`, `+`, `-`, `+=`, `-=`, the difference of two
pointers, `==` and ordering, the [`++`/`--` traits](./inc-dec.md), `to_end()`
for the pointer one past the last element, `get_offset()` for the index, and
`read`, `write`, `with` and `with_mut` for the dereference. Moving a pointer
never touches the allocation, and going out of bounds is caught only when the
pointer is dereferenced.

`Ptr<T>` does not implement Rust's `Iterator`.

## Iterators defined under rules

`rules/iterator_category/shim_refcount.rs` defines:

- `RandomAccessIterator<T>`, an enum whose one variant `Vec` holds a `Ptr<T>`,
  and `BidirectionalIterator<T>`, whose one variant `Map` holds a map node: the
  iterator types that the vector and map shims return from `begin()` and
  `end()`. `shim_unsafe.rs` has their `...Unsafe` twins;
- the category traits `CppIterator<T>`, `CppInputIterator<T>`,
  `CppOutputIterator<T>`, `CppForwardIterator<T>`,
  `CppBidirectionalIterator<T>` and `CppRandomAccessIterator<T>`, the iterator
  tags and `IteratorTraits`;
- `Iterator<I, S>`, the adapter that drives a range-based `for`.

The iterator of `std::vector<bool>`, `VectorBoolIterator`, is in
`rules/vector/shim_refcount.rs`.

The operators of these iterators (`*`, `++`, `==`, `!=`, ...) are impls of the
operator requirement traits of `rules/requirements`, which take their operands
as [references](./rc.md#references). A range-based `for` hence keeps the two
C++ iterators in objects of their own and binds references to them:

```cpp
std::vector<int> v;
for (auto x : v)
  sum += x;
```

```rust
{
    object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1
        .clone())
    .write(CxxVector::begin((v.as_pointer()).bind_lvalue())));
    object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1
        .clone())
    .write(CxxVector::end((v.as_pointer()).bind_lvalue())));
    'loop_: for _ in Iterator::new(
        (__begin1.as_pointer()).bind_lvalue(),
        (__end1.as_pointer()).bind_lvalue_const(),
    ) {
        let mut x: i32 =
            (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()).read());
        sum += x;
    }
}
```

`Iterator::new(begin: LvalueRef<I>, end: LvalueRef<Const<S>>)` is a Rust
iterator whose items are `()`: each call of `next` increments `begin` with
`PrefixIncrement` (except the first) and stops once `NotEqualComparable` says
that it is not different from `end`. The loop body reads the element
through `__begin1` itself. Because `Iterator` is glob-imported from `libcc2rs`,
the bare name `Iterator` means this adapter in translated code; the core spells
the standard trait as `std::iter::Iterator`.

A pointer satisfies the same two requirement traits, so the loop over a
built-in array has the same shape, with `Ptr<T>` as the iterator type:

```cpp
int arr[3] = {1, 2, 3};
for (int &y : arr)
  sum += y;
```

```rust
{
    let __begin1: Value<Ptr<i32>> =
        Rc::new(RefCell::new(decay_copy(arr.as_pointer().bind_lvalue())));
    let __end1: Value<Ptr<i32>> = Rc::new(RefCell::new(
        decay_copy(arr.as_pointer().bind_lvalue()).offset((3_i64) as isize),
    ));
    'loop_: for _ in Iterator::new(
        (__begin1.as_pointer()).bind_lvalue(),
        (__end1.as_pointer()).bind_lvalue_const(),
    ) {
        let y: LvalueRef<i32> = <LvalueRef<i32>>::bind((*__begin1.borrow()).clone());
        sum += (y.read());
    }
}
```

The unsafe model writes the same loop with `IteratorUnsafe`, under the name
`Iterator` through `unsafe_model`, over references to raw pointers:

```rust
{
    let mut __begin1: *mut i32 = arr.as_mut_ptr();
    let mut __end1: *mut i32 = arr.as_mut_ptr().offset((3_i64) as isize);
    'loop_: for _ in Iterator::new(
        (&mut __begin1).bind_lvalue(),
        (&mut __end1).bind_lvalue_const(),
    ) {
        let mut y: LvalueRef<i32> = <LvalueRef<i32>>::bind(&mut (*__begin1));
        sum += (*y);
    }
}
```
