extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut N: i32 = 10000;
    let sentinel: Value<i32> = Rc::new(RefCell::new((N / 2)));
    object!(m, (Map<i32, (Value<i32>, Value<i32>)>), |m| (m.clone())
        .write(Map::new()));
    let __rhs = (*sentinel.borrow());
    ({
        let __map = (m.as_pointer()).bind_lvalue().as_pointer();
        let __key = (sentinel.as_pointer()).bind_lvalue_const().as_pointer();
        __map.with_mut(|__m| __m.subscript(__key, || 0_i32))
    })
    .as_pointer()
    .write(__rhs);
    object!(
        it,
        (BidirectionalIterator<(Value<i32>, Value<i32>)>),
        |it| (it.clone()).write(Map::find(
            (m.as_pointer()).bind_lvalue().as_pointer(),
            &(sentinel.as_pointer()).bind_lvalue_const().as_pointer()
        ))
    );
    let mut p: Ptr<i32> = {
        temporary!(__tmp_0: Value<Ptr< (Value<i32>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (((temporary!(
            __tmp_0,
            (__tmp_0.as_pointer()).write(
                Indirection::indirection((it.as_pointer()).bind_lvalue_const()).as_pointer()
            )
        )
        .read())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p| __p.1.as_pointer())
        .bind_lvalue_const())
        .as_pointer())
    };
    {
        temporary!(__tmp_1: Value<Ptr< (Value<i32>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                ((((temporary!(
                    __tmp_1,
                    (__tmp_1.as_pointer()).write(
                        Indirection::indirection((it.as_pointer()).bind_lvalue_const())
                            .as_pointer()
                    )
                )
                .read())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p| __p.1.as_pointer())
                .bind_lvalue_const())
                .as_pointer()
                .read())
                    == (*sentinel.borrow()))
                    && (!(decay_copy(
                        Ptr::<Box<[i8]>>::from_string_literal(
                            b"iterator does not have correct value before insert",
                        )
                        .bind_lvalue_const(),
                    ))
                    .is_null())
            })
        )
    };
    assert!(
        ({
            ({ (p.read()) } == { (*sentinel.borrow()) })
                && (!(decay_copy(
                    Ptr::<Box<[i8]>>::from_string_literal(
                        b"pointer does not have correct value before insert",
                    )
                    .bind_lvalue_const(),
                ))
                .is_null())
        })
    );
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < (*sentinel.borrow())) {
            'for_body: {
                let __rhs = (*i.borrow());
                ({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (i.as_pointer()).bind_lvalue_const().as_pointer();
                    __map.with_mut(|__m| __m.subscript(__key, || 0_i32))
                })
                .as_pointer()
                .write(__rhs);
            }
            (*i.borrow_mut()).prefix_inc();
        }
    }
    {
        let i: Value<i32> = Rc::new(RefCell::new(((*sentinel.borrow()) + 1)));
        'loop_: while ((*i.borrow()) <= N) {
            'for_body: {
                let __rhs = (*i.borrow());
                ({
                    let __map = (m.as_pointer()).bind_lvalue().as_pointer();
                    let __key = (i.as_pointer()).bind_lvalue_const().as_pointer();
                    __map.with_mut(|__m| __m.subscript(__key, || 0_i32))
                })
                .as_pointer()
                .write(__rhs);
            }
            (*i.borrow_mut()).prefix_inc();
        }
    }
    {
        temporary!(__tmp_2: Value<Ptr< (Value<i32>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((((temporary!(
                __tmp_2,
                (__tmp_2.as_pointer()).write(
                    Indirection::indirection((it.as_pointer()).bind_lvalue_const()).as_pointer()
                )
            )
            .read())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p| __p.1.as_pointer())
            .bind_lvalue_const())
            .as_pointer()
            .read())
                != 0)
                && (!(decay_copy(
                    Ptr::<Box<[i8]>>::from_string_literal(
                        b"in refcount, iterator points to index 0 instead of sentinel"
                    )
                    .bind_lvalue_const()
                ))
                .is_null()))
        )
    };
    {
        temporary!(__tmp_3: Value<Ptr< (Value<i32>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                ((((temporary!(
                    __tmp_3,
                    (__tmp_3.as_pointer()).write(
                        Indirection::indirection((it.as_pointer()).bind_lvalue_const())
                            .as_pointer()
                    )
                )
                .read())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p| __p.1.as_pointer())
                .bind_lvalue_const())
                .as_pointer()
                .read())
                    == (*sentinel.borrow()))
                    && (!(decay_copy(
                        Ptr::<Box<[i8]>>::from_string_literal(
                            b"iterator does not have correct value after insert",
                        )
                        .bind_lvalue_const(),
                    ))
                    .is_null())
            })
        )
    };
    assert!(
        ({
            ({ (p.read()) } == { (*sentinel.borrow()) })
                && (!(decay_copy(
                    Ptr::<Box<[i8]>>::from_string_literal(
                        b"pointer does not have correct value after insert",
                    )
                    .bind_lvalue_const(),
                ))
                .is_null())
        })
    );
    {
        temporary!(__tmp_4: Value<Ptr< (Value<i32>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ((temporary!(
            __tmp_4,
            (__tmp_4.as_pointer()).write(
                Indirection::indirection((it.as_pointer()).bind_lvalue_const()).as_pointer()
            )
        )
        .read())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p| __p.1.as_pointer())
        .bind_lvalue_const())
        .as_pointer()
        .write(57005)
    };
    assert!(
        (({
            let __map = (m.as_pointer()).bind_lvalue().as_pointer();
            let __key = (sentinel.as_pointer()).bind_lvalue_const().as_pointer();
            __map.with_mut(|__m| __m.subscript(__key, || 0_i32))
        }
        .read())
            == 57005)
    );
    assert!(((p.read()) == 57005));
    assert!(
        ((m.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__m| __m.len())
            == (((N + 1) as u32) as usize))
    );
    let mut prev: i32 = -1_i32;
    {
        object!(
            __begin1,
            (BidirectionalIterator<(Value<i32>, Value<i32>)>),
            |__begin1| (__begin1.clone())
                .write(Map::begin((m.as_pointer()).bind_lvalue().as_pointer()))
        );
        object!(
            __end1,
            (BidirectionalIterator<(Value<i32>, Value<i32>)>),
            |__end1| (__end1.clone()).write(Map::end((m.as_pointer()).bind_lvalue().as_pointer()))
        );
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let pair: Ptr<(Value<i32>, Value<i32>)> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            assert!(
                ({
                    ((((pair).clone())
                        .bind_lvalue_const()
                        .as_pointer()
                        .with(|__p| __p.0.as_pointer())
                        .bind_lvalue_const())
                    .as_pointer()
                    .read())
                } > { prev })
            );
            prev = ((((pair).clone())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p| __p.0.as_pointer())
                .bind_lvalue_const())
            .as_pointer()
            .read());
        }
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
