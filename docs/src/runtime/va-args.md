# Variadic Functions

Rust has no `...` parameters and no `va_list`. A variadic C function is
translated as a function whose last parameter is a `Box<[VaArg]>`, where `VaArg`
is an enum with one variant per kind of value C's default argument promotions
can produce:

```rust
#[derive(Clone)]
pub enum VaArg {
    Int(i32),
    UInt(u32),
    Long(i64),
    ULong(u64),
    Double(f64),
    RawPtr(*mut c_void),
    Ptr(AnyPtr),
    Record(Rc<dyn Any>),
}
```

At a call site every extra argument is converted with `.into()`, which performs
the promotions (`i8` and `i16` to `Int`, `u8` and `u16` to `UInt`, `f32` to
`Double`, `isize` to `Long`, `usize` to `ULong`) and erases pointers to `AnyPtr`
in the refcount model (`Ptr<T>`, `FnPtr<T>`) or `*mut c_void` in the unsafe
model. A struct passed by value becomes a `Record`; `#[derive(VaArg)]`, which
every translated struct has, implements the `From` and `VaArgGet` impls for it.

Inside the function, a `va_list` is a pointer into the argument array:
`Ptr<VaArg>` in the refcount model and `*const VaArg` in the unsafe model. The
`VaArgs` trait gives both an `arg` method that reads the argument that the
pointer points to and advances the pointer; the `VaArgGet` trait converts a
`VaArg` to the requested type.

`va_start` becomes a pointer to the first element of the array (`decay()` in the
refcount model, `as_ptr()` in the unsafe model), `va_arg(ap, T)` becomes
`ap.arg::<T>()`, `va_copy` is a copy of the pointer, and `va_end` is a no-op:

```c
int sum(int count, ...) {
  va_list ap;
  va_start(ap, count);
  int total = 0;
  for (int i = 0; i < count; i++)
    total += va_arg(ap, int);
  va_end(ap);
  return total;
}

sum(3, 10, 20, 30);
```

```rust
pub fn sum_0(count: i32, __args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let count: Value<i32> = Rc::new(RefCell::new(count));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    let mut total: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i < (*count.borrow())) {
            'for_body: {
                total += (*ap.borrow_mut()).arg::<i32>();
            }
            i.postfix_inc();
        }
    }
    return total;
}

sum_0(3, Box::new([(10).into(), (20).into(), (30).into()]))
```

The unsafe model keeps the box as it is and points into it with a raw pointer:

```rust
pub unsafe fn sum_0(mut count: i32, __args: Box<[VaArg]>) -> i32 {
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    let mut total: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                total += ap.arg::<i32>();
            }
            i.postfix_inc();
        }
    }
    return total;
}
```

`VaArgGet` is implemented for `i8` to `i64`, `u8` to `u64`, `f32`, `f64`, raw
pointers, `Ptr<T>`, `AnyPtr`, and `FnPtr<T>`, and by `#[derive(VaArg)]` for
structs (through `va_record_get`, which clones the record). Integer variants
convert freely among the integer types, as `va_arg` does with types of the same
rank, and a float can be read from an `Int` or a `Long`. A `Ptr<T>` is recovered
with `AnyPtr::reinterpret_cast`, and an `FnPtr<T>` with `AnyPtr::cast_fn`.
Asking for a pointer where an integer was passed, or the reverse, panics.
Reading past the last argument is an out-of-bounds dereference of the pointer,
which panics in the refcount model.

Variadic libc functions such as `printf` and `fcntl` are handled by
[variadic rules](../rules/writing-rules.md#variadic-functions), whose bodies
receive the same `Box<[VaArg]>`; `format_c`
([Formatting](./io.md#formatting)) consumes a slice of them to evaluate a
format string. `Box<[VaArg]>` implements `FnPtrArg`, so a variadic function can
be called through an [`FnPtr`](./fn-ptr.md).
