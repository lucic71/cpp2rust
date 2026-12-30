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
    let b1: Value<u8> = Rc::new(RefCell::new(1_u8));
    let mut ushift1: u32 = 3_u32;
    let mut shl1: u8 = ((({ (*b1.borrow()) }) as u32)
        << ((Rc::new(RefCell::new(ushift1))).as_pointer())
            .bind_parameter_object()
            .read()) as u8;
    assert!((shl1 == ((8) as u8)));
    let mut ushift2: u32 = 2_u32;
    let mut shr1: u8 = (((shl1) as u32)
        >> ((Rc::new(RefCell::new(ushift2))).as_pointer())
            .bind_parameter_object()
            .read()) as u8;
    assert!((shr1 == ((2) as u8)));
    let mut ushift3: u32 = 5_u32;
    {
        temporary!(__tmp_0: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __byte = (b1.as_pointer()).bind_lvalue().as_pointer();
            __byte.write(
                ((__byte.read() as u32)
                    << (temporary!(__tmp_0 = Rc::new(RefCell::new(ushift3))))
                        .bind_parameter_object()
                        .read()) as u8,
            );
            __byte.bind_lvalue()
        }
    };
    assert!(({ ((*b1.borrow()) == ((32) as u8)) }));
    let mut ushift4: u32 = 3_u32;
    {
        temporary!(__tmp_1: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __byte = (b1.as_pointer()).bind_lvalue().as_pointer();
            __byte.write(
                ((__byte.read() as u32)
                    >> (temporary!(__tmp_1 = Rc::new(RefCell::new(ushift4))))
                        .bind_parameter_object()
                        .read()) as u8,
            );
            __byte.bind_lvalue()
        }
    };
    assert!(({ ((*b1.borrow()) == ((4) as u8)) }));
    let mut ishift: i32 = 1;
    let mut shl2: u8 = ((({ (*b1.borrow()) }) as u32)
        << ((Rc::new(RefCell::new(ishift))).as_pointer())
            .bind_parameter_object()
            .read()) as u8;
    assert!((shl2 == ((8) as u8)));
    let b2: Value<u8> = Rc::new(RefCell::new(129_u8));
    let mut ushift5: u32 = 8_u32;
    let mut shl3: u8 = ((({ (*b2.borrow()) }) as u32)
        << ((Rc::new(RefCell::new(ushift5))).as_pointer())
            .bind_parameter_object()
            .read()) as u8;
    assert!((shl3 == ((0) as u8)));
    let mut ushift6: u32 = 9_u32;
    let mut shr2: u8 = ((({ (*b2.borrow()) }) as u32)
        >> ((Rc::new(RefCell::new(ushift6))).as_pointer())
            .bind_parameter_object()
            .read()) as u8;
    assert!((shr2 == ((0) as u8)));
    let mut ushift7: u32 = 9_u32;
    {
        temporary!(__tmp_2: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __byte = (b2.as_pointer()).bind_lvalue().as_pointer();
            __byte.write(
                ((__byte.read() as u32)
                    << (temporary!(__tmp_2 = Rc::new(RefCell::new(ushift7))))
                        .bind_parameter_object()
                        .read()) as u8,
            );
            __byte.bind_lvalue()
        }
    };
    assert!(({ ((*b2.borrow()) == ((0) as u8)) }));
    let b3: Value<u8> = Rc::new(RefCell::new(129_u8));
    let mut ushift8: u32 = 8_u32;
    {
        temporary!(__tmp_3: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __byte = (b3.as_pointer()).bind_lvalue().as_pointer();
            __byte.write(
                ((__byte.read() as u32)
                    >> (temporary!(__tmp_3 = Rc::new(RefCell::new(ushift8))))
                        .bind_parameter_object()
                        .read()) as u8,
            );
            __byte.bind_lvalue()
        }
    };
    assert!(({ ((*b3.borrow()) == ((0) as u8)) }));
    let mut b4: u8 = 255_u8;
    let mut ishift2: i32 = 12;
    let mut shl4: u8 = (((b4) as u32)
        << ((Rc::new(RefCell::new(ishift2))).as_pointer())
            .bind_parameter_object()
            .read()) as u8;
    assert!((shl4 == ((0) as u8)));
    let mut lshift: u64 = 10_u64;
    let mut shl5: u8 = (((b4) as u32)
        << ((Rc::new(RefCell::new(lshift))).as_pointer())
            .bind_parameter_object()
            .read()) as u8;
    assert!((shl5 == ((0) as u8)));
    let b5: Value<u8> = Rc::new(RefCell::new(1_u8));
    {
        temporary!(__tmp_4: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __byte = (({
                let __byte = (({
                    let __byte = (b5.as_pointer()).bind_lvalue().as_pointer();
                    __byte.write(
                        ((__byte.read() as u32)
                            << (temporary!(__tmp_4 = Rc::new(RefCell::new(ushift3))))
                                .bind_parameter_object()
                                .read()) as u8,
                    );
                    __byte.bind_lvalue()
                })
                .as_pointer())
                .bind_lvalue()
                .as_pointer();
                __byte.write(
                    ((__byte.read() as u32)
                        >> (temporary!(__tmp_5 = Rc::new(RefCell::new(ushift4))))
                            .bind_parameter_object()
                            .read()) as u8,
                );
                __byte.bind_lvalue()
            })
            .as_pointer())
            .bind_lvalue()
            .as_pointer();
            __byte.write(
                ((__byte.read() as u32)
                    << (temporary!(__tmp_6 = Rc::new(RefCell::new(ushift2))))
                        .bind_parameter_object()
                        .read()) as u8,
            );
            __byte.bind_lvalue()
        }
    };
    assert!(({ ((*b5.borrow()) == ((16) as u8)) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
