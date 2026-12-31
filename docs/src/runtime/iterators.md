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

The shim files under `rules/` define:

- the iterator types that the container shims return from `begin()` and
  `end()`, and their `...Unsafe` twins;
- the category traits `CppIterator<T>`, `CppInputIterator<T>`,
  `CppForwardIterator<T>`, `CppBidirectionalIterator<T>` and
  `CppRandomAccessIterator<T>`, and the iterator tags;
- `Iterator<I, S>`, the adapter that drives a range-based `for`.

The operators of these iterators (`*`, `++`, `==`, `!=`, ...) are impls of the
operator requirement traits of `rules/requirements`, which take their operands
as [references](./rc.md#references). A range-based `for` hence keeps the two
C++ iterators in `Value`s, binds references to them, and passes the references
to the adapter in a Rust `for` loop.

`Iterator::new(begin: LvalueRef<I>, end: LvalueRef<Const<S>>)` is a Rust
iterator whose items are `()`: each call of `next` increments `begin` with
`PrefixIncrement` (except the first) and stops when `NotEqualComparable` says
that it is no longer different from `end`. The loop body reads the element
through the begin iterator itself, with `Indirection`. Because `Iterator` is
glob-imported from `libcc2rs`, the bare name `Iterator` means this adapter in
translated code; the core spells the standard trait as `std::iter::Iterator`.
