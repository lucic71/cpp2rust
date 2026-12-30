# Bit-fields

Bit-fields are not fully supported. A struct with bit-fields translates, but
`VisitFieldDecl` ignores the declared width: a bit-field is emitted as a plain
field of its declared type, and reads, writes and `++` on it are those of an
ordinary field. Given

```cpp
struct Flags { unsigned a : 3; unsigned b : 5; int c; };

Flags fg{};
fg.a = 9;
fg.b++;
unsigned av = fg.a;
```

the unsafe model produces

```rust
pub struct Flags {
    pub a: u32,
    pub b: u32,
    pub c: i32,
}

let mut fg: Flags = <Flags>::default();
fg.a = 9_u32;
fg.b.postfix_inc();
let mut av: u32 = fg.a;
```

The struct compiles, but its layout, its size, and the wrap-around of the
field's value differ from C: `fg.a` holds 9 here and 1 in C.

The refcount model emits the same statements. Each field of its struct carries
its C bit offset divided by 8, so bit-fields that start in the same byte have
the same `#[offset]`, while `#[byte_size]` of the struct is the C size:

```rust
#[byte_size(8)]
pub struct Flags {
    #[offset(0)]
    pub a: u32,
    #[offset(0)]
    pub b: u32,
    #[offset(4)]
    pub c: i32,
}
```

> [!WARNING]
>
> Code that relies on bit-field layout or width (packing several fields into one
> word, `sizeof` on such a struct, storing a value wider than the field)
> translates silently to something else
> ([#312](https://github.com/Cpp2Rust/cpp2rust/issues/312)).
