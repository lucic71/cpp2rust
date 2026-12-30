extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static made_0: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn make_1(__return: Ptr<Vec<i8>>, mut s: Ptr<i8>) {
    (*made_0.with(Value::clone).borrow_mut()).prefix_inc();
    {
        let mut __bytes = ((s).clone()).to_c_bytes();
        __bytes.push(0);
        (__return.clone()).write(__bytes)
    };
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(vec_, (CxxVector<u8>), |vec_| Constructor::construct(
        (vec_.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            decay_copy(
                ((Rc::new(RefCell::new(Box::<[_]>::from([195_u8, 167_u8,])))).as_pointer())
                    .bind_lvalue_const()
            ),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let mut i: i32 = 27;
    object!(str, (Vec<i8>), |str| {
        let mut __bytes =
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"foo.").bind_lvalue_const()))
                .to_c_bytes();
        __bytes.push(0);
        (str.clone()).write(__bytes)
    });
    write!((libcc2rs::cout().bind_lvalue()).as_pointer(), "{:} a", i,);
    (libcc2rs::cout().bind_lvalue()).as_pointer().write_all(
        &([
            (&[(CxxVector::element((vec_.as_pointer()).bind_lvalue(), (0_usize)).read()) as u8]
                as &[u8]),
            (&[(CxxVector::element((vec_.as_pointer()).bind_lvalue(), (1_usize)).read()) as u8]
                as &[u8]),
            (&[('o' as i8) as u8] as &[u8]),
            (&(*str.borrow())
                .split_last()
                .unwrap()
                .1
                .iter()
                .map(|&c| c as u8)
                .collect::<Vec<u8>>() as &[u8]),
            (b"\n" as &[u8]),
        ]
        .concat()),
    );
    write!((libcc2rs::cout().bind_lvalue()).as_pointer(), "0x{:x}", 27,);
    (libcc2rs::cout().bind_lvalue()).as_pointer().write_all(
        &([
            (b" a\xc3\xa7ordas?" as &[u8]),
            (&[('\n' as i8) as u8] as &[u8]),
            (b"Sim, 0x" as &[u8]),
        ]
        .concat()),
    );
    write!((libcc2rs::cout().bind_lvalue()).as_pointer(), "{:x}.\n", i,);
    write!(
        (libcc2rs::cout().bind_lvalue()).as_pointer(),
        "Hello, World!\n",
    );
    (libcc2rs::cout().bind_lvalue()).as_pointer().write_all(
        &([
            (&[(CxxVector::element((vec_.as_pointer()).bind_lvalue(), (0_usize)).read()) as u8]
                as &[u8]),
            (&[('\n' as i8) as u8] as &[u8]),
            (&[(CxxVector::element((vec_.as_pointer()).bind_lvalue(), (1_usize)).read()) as u8]
                as &[u8]),
            (&[('\n' as i8) as u8] as &[u8]),
        ]
        .concat()),
    );
    {
        temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (libcc2rs::cout().bind_lvalue()).as_pointer().write_all(
            &([
                (&(*temporary!(
                    __tmp_0,
                    ({
                        make_1(
                            __tmp_0.as_pointer(),
                            decay_copy(
                                Ptr::<Box<[i8]>>::from_string_literal(b"once").bind_lvalue_const(),
                            ),
                        )
                    })
                )
                .upgrade()
                .deref())
                .split_last()
                .unwrap()
                .1
                .iter()
                .map(|&c| c as u8)
                .collect::<Vec<u8>>() as &[u8]),
                (&[('\n' as i8) as u8] as &[u8]),
            ]
            .concat()),
        );
    };
    {
        temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (libcc2rs::cout().bind_lvalue()).as_pointer().write_all(
            &(*temporary!(
                __tmp_1,
                ({
                    make_1(
                        __tmp_1.as_pointer(),
                        decay_copy(
                            Ptr::<Box<[i8]>>::from_string_literal(b"alone").bind_lvalue_const(),
                        ),
                    )
                })
            )
            .upgrade()
            .deref())
            .split_last()
            .unwrap()
            .1
            .iter()
            .map(|&c| c as u8)
            .collect::<Vec<u8>>(),
        );
    };
    write!((libcc2rs::cout().bind_lvalue()).as_pointer(), "\n",);
    assert!((made_0.with(|rc| *rc.borrow()) == 2));
    let mut bytes: Ptr<i8> =
        decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"\xe9\xc3\xa9").bind_lvalue_const());
    let mut ubytes: Ptr<u8> = bytes.reinterpret_cast::<u8>();
    (libcc2rs::cout().bind_lvalue()).as_pointer().write_all(
        &([
            (&(bytes).to_c_u8_bytes() as &[u8]),
            (&[('|' as i8) as u8] as &[u8]),
            (&(ubytes).to_c_u8_bytes() as &[u8]),
            (&[('|' as i8) as u8] as &[u8]),
            (b"\xff" as &[u8]),
            (b"\n" as &[u8]),
        ]
        .concat()),
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = made_0.with(|_| ());
}
