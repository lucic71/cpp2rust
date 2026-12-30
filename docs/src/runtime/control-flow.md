# Control Flow Macros

Rust has no `goto`, and a `match` arm never falls into the next one. The
`libcc2rs-macros` crate provides the procedural macros `goto_block!` and
`switch!` (and `goto!`, which is only valid inside them), re-exported by
`libcc2rs`, that express these C constructs as a state machine. Both models use
them.

## goto_block

`goto_block!` takes a sequence of labeled blocks. Execution starts in the first
block and falls through from each block into the next; `goto!('label)` jumps to
the block with that label, forwards or backwards:

```c
int retry(int n) {
  int count = 0;
  int acc = 0;
again:
  count += 1;
  acc += n;
  if (count < 3)
    goto again;
  return acc;
}
```

```rust
pub fn retry_0(mut n: i32) -> i32 {
    let mut count: i32 = 0_i32;
    let mut acc: i32 = 0_i32;
    goto_block!({
        '__entry: {
            count = 0;
            acc = 0;
        }
        'again: {
            count += 1;
            acc += n;
            if (count < 3) {
                goto!('again);
            }
            return acc;
        }
    });
    panic!("ub: non-void function does not return a value")
}
```

The code generator puts the statements that precede the first C label in an
`'__entry` block. The `panic!` after the block is there for the Rust compiler:
the function returns from inside the state machine, but the compiler cannot see
that every path does, so without a final diverging statement it rejects the
function for not returning a value.

The macro expands to a `loop` over a `match` on a state variable, one arm per
block. Each arm ends by setting the next state and continuing the loop, and
`goto!('label)` sets the target state instead. In outline, the block above
becomes:

```rust
let mut __s: u32 = 0;
'__sm: loop {
    match __s {
        0u32 => {
            /* entry body */
            __s = 1;
            continue '__sm;
        }
        1u32 => {
            /* again body, with goto!('again) as */
            {
                __s = 1;
                continue '__sm;
            }
            break '__sm;
        }
        _ => break '__sm,
    }
}
```

The names of the state variable and of the loop label are made unique per
expansion, so that state machines nest.

`break` and `continue` written inside a block (outside any loop nested in it)
still refer to the loop enclosing the `goto_block!`: the macro records them in a
flag, leaves the state machine loop, and re-issues them after it. `goto!`
outside a `goto_block!` is a compile error.

Supported `goto` patterns:

- labels at the top level of a block: a function body, a loop body, or a
  compound statement;
- a `goto` anywhere inside that block, including in nested `if`s, loops, and
  `switch` cases;
- forward and backward jumps.

Not supported:

- a jump to a label that is not at the top level of a block enclosing the
  `goto`, such as from outside a loop to a label in its body;
- a jump to a label inside an `if` branch.

## switch

A `switch` in which every case ends in a `break`, `continue`, `return` or `goto`
is translated as a plain `match` inside a block labeled `'switch`, where `break`
becomes `break 'switch`:

```c
switch (x) {
case 1:
  r += 10;
  break;
default:
  r = -1;
  break;
}
```

```rust
'switch: {
    match { x } {
        __v if __v == 1 => {
            r += 10;
            break 'switch;
        }
        _ => {
            r = -1_i32;
            break 'switch;
        }
    }
};
```

When some case falls into the next, falls off the end of the `switch`, or
carries a `goto` label, the code generator uses `switch!` instead. It is written
like a `match`, but an arm whose body does not end in `break` continues into the
body of the following arm, as C does:

```c
switch (x) {
case 1:
  r += 10;
case 2:
  r += 20;
  break;
default:
  r = -1;
  break;
}
```

```rust
switch!(match x {
    __v if __v == 1 => {
        r += 10;
    }
    __v if __v == 2 => {
        r += 20;
        break;
    }
    _ => {
        r = -1_i32;
        break;
    }
});
```

The arms of a `switch!` stay in source order, `default` included, because the
order decides what a case falls into. Case labels that share a body become one
arm with the guard `__v == 2 || __v == 3`. A `switch` without a `default` gets
an empty `_ => {}` arm.

`switch!` desugars to a `goto_block!` whose first block dispatches on the
condition to the block of the matching case; the case bodies follow as
consecutive blocks, so falling off the end of one enters the next, and `break`
leaves the whole `switch!`. A `continue` in a case is not captured by the
`switch!`: as in C, it continues the loop enclosing the `switch`, and is a
compile error when there is none. `goto` and `switch` mix freely: a `switch!`
can be nested in a `goto_block!`, a `goto!` inside a case can target a label of
the enclosing block, and a label attached to a `case` is supported. Statements
between the `switch` and its first `case` are not translated.

## Hoisted declarations

Each block of a `goto_block!` becomes a separate `match` arm, so a variable
declared in one block is not visible in the others, while in C all of them
belong to the same scope. The code generator hence hoists every local variable
declared at the top level of the block above the macro, initialized to its
default or zero value, and leaves an assignment where the declaration was, as
`count` and `acc` above show. The macros themselves do not move declarations: a
`let` inside an arm of `goto_block!` or `switch!` is local to that arm.
