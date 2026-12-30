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
    let x: Value<u32> = Rc::new(RefCell::new((-1_i32 as u32)));
    {
        temporary!(__tmp_0: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                ((*x.borrow())
                    == (temporary!(__tmp_0, (__tmp_0.as_pointer()).write(NumericLimits::max()))
                        .read()))
            })
        )
    };
    let mut v1: i32 = (((*x.borrow()) & 1_u32) as i32);
    let mut v2: u32 = ((*x.borrow()) & 1_u32);
    let mut p: Ptr<u32> = (x.as_pointer());
    let mut b: bool = (((p.read()) & 255_u32) != 0);
    let mut a: i32 = (((p.read()) & 255_u32) as i32);
    assert!((a == 255));
    assert!(
        ((((Rc::new(RefCell::new(0_u32))).as_pointer())
            .bind_parameter_object()
            .read()
            .bit_width() as i32
            == 0)
            && (((Rc::new(RefCell::new((*x.borrow())))).as_pointer())
                .bind_parameter_object()
                .read()
                .bit_width() as i32
                == 32))
    );
    {
        temporary!(__tmp_1: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((temporary!(
                __tmp_1,
                (__tmp_1.as_pointer()).write(
                    ((Rc::new(RefCell::new(0_u32))).as_pointer())
                        .bind_parameter_object()
                        .read()
                        .isolate_highest_one()
                )
            )
            .read())
                == 0_u32)
                && ((temporary!(
                    __tmp_2,
                    (__tmp_2.as_pointer()).write(
                        ((Rc::new(RefCell::new(100_u32))).as_pointer())
                            .bind_parameter_object()
                            .read()
                            .isolate_highest_one()
                    )
                )
                .read())
                    == 64_u32))
        )
    };
    {
        temporary!(__tmp_3: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((temporary!(
                __tmp_3,
                (__tmp_3.as_pointer()).write(
                    ((Rc::new(RefCell::new(0_u32))).as_pointer())
                        .bind_parameter_object()
                        .read()
                        .next_power_of_two()
                )
            )
            .read())
                == 1_u32)
                && ((temporary!(
                    __tmp_4,
                    (__tmp_4.as_pointer()).write(
                        ((Rc::new(RefCell::new(100_u32))).as_pointer())
                            .bind_parameter_object()
                            .read()
                            .next_power_of_two()
                    )
                )
                .read())
                    == 128_u32))
        )
    };
    assert!(
        ((((Rc::new(RefCell::new(64_u32))).as_pointer())
            .bind_parameter_object()
            .read()
            .is_power_of_two())
            && (!(((Rc::new(RefCell::new(0_u32))).as_pointer())
                .bind_parameter_object()
                .read()
                .is_power_of_two())))
    );
    let mut byte: u8 = 129_u8;
    {
        temporary!(__tmp_5: Value<u8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<u8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((((temporary!(
                __tmp_5,
                (__tmp_5.as_pointer()).write(
                    ((Rc::new(RefCell::new(byte))).as_pointer())
                        .bind_parameter_object()
                        .read()
                        .rotate_left((1) as u32)
                )
            )
            .read()) as i32)
                == 3)
                && (((temporary!(
                    __tmp_6,
                    (__tmp_6.as_pointer()).write(
                        ((Rc::new(RefCell::new(byte))).as_pointer())
                            .bind_parameter_object()
                            .read()
                            .rotate_left((-1_i32) as u32)
                    )
                )
                .read()) as i32)
                    == 192))
        )
    };
    {
        temporary!(__tmp_7: Value<u8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<u8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((((temporary!(
                __tmp_7,
                (__tmp_7.as_pointer()).write(
                    ((Rc::new(RefCell::new(byte))).as_pointer())
                        .bind_parameter_object()
                        .read()
                        .rotate_right((1) as u32)
                )
            )
            .read()) as i32)
                == 192)
                && (((temporary!(
                    __tmp_8,
                    (__tmp_8.as_pointer()).write(
                        ((Rc::new(RefCell::new(byte))).as_pointer())
                            .bind_parameter_object()
                            .read()
                            .rotate_right((9) as u32)
                    )
                )
                .read()) as i32)
                    == 192))
        )
    };
    assert!(
        ((((Rc::new(RefCell::new(1_u8))).as_pointer())
            .bind_parameter_object()
            .read()
            .leading_zeros() as i32
            == 7)
            && (((Rc::new(RefCell::new(byte))).as_pointer())
                .bind_parameter_object()
                .read()
                .leading_ones() as i32
                == 1))
    );
    let mut wide: u64 = 240_u64;
    assert!(
        ((((Rc::new(RefCell::new(wide))).as_pointer())
            .bind_parameter_object()
            .read()
            .trailing_zeros() as i32
            == 4)
            && (((Rc::new(RefCell::new((wide >> 4)))).as_pointer())
                .bind_parameter_object()
                .read()
                .trailing_ones() as i32
                == 4))
    );
    assert!(
        ((((Rc::new(RefCell::new(wide))).as_pointer())
            .bind_parameter_object()
            .read()
            .count_ones() as i32
            == 4)
            && (((Rc::new(RefCell::new(0_u64))).as_pointer())
                .bind_parameter_object()
                .read()
                .leading_zeros() as i32
                == 64))
    );
    object!(floor_byte, (u8), |floor_byte| (floor_byte.clone()).write(
        ((Rc::new(RefCell::new(byte))).as_pointer())
            .bind_parameter_object()
            .read()
            .isolate_highest_one()
    ));
    object!(ceil_wide, (u64), |ceil_wide| (ceil_wide.clone()).write(
        ((Rc::new(RefCell::new((wide).wrapping_add(1_u64)))).as_pointer())
            .bind_parameter_object()
            .read()
            .next_power_of_two()
    ));
    object!(rot_wide, (u64), |rot_wide| (rot_wide.clone()).write(
        ((Rc::new(RefCell::new(wide))).as_pointer())
            .bind_parameter_object()
            .read()
            .rotate_left((60) as u32)
    ));
    assert!(
        ({
            ((((*floor_byte.borrow()) as i32) == 128) && ((*ceil_wide.borrow()) == 256_u64))
                && ((*rot_wide.borrow()) == 15_u64)
        })
    );
    let mut ul: u64 = ((1_u64 << 40) | 1_u64);
    assert!(
        ((((Rc::new(RefCell::new(ul))).as_pointer())
            .bind_parameter_object()
            .read()
            .count_ones() as i32
            == 2)
            && (((Rc::new(RefCell::new(ul))).as_pointer())
                .bind_parameter_object()
                .read()
                .leading_zeros() as i32
                == 23))
    );
    {
        temporary!(__tmp_9: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((((Rc::new(RefCell::new(ul))).as_pointer())
                .bind_parameter_object()
                .read()
                .bit_width() as i32
                == 41)
                && ((temporary!(
                    __tmp_9,
                    (__tmp_9.as_pointer()).write(
                        ((Rc::new(RefCell::new(ul))).as_pointer())
                            .bind_parameter_object()
                            .read()
                            .isolate_highest_one()
                    )
                )
                .read())
                    == (1_u64 << 40)))
        )
    };
    {
        temporary!(__tmp_10: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((temporary!(
                __tmp_10,
                (__tmp_10.as_pointer()).write(
                    ((Rc::new(RefCell::new(ul))).as_pointer())
                        .bind_parameter_object()
                        .read()
                        .rotate_right((1) as u32)
                )
            )
            .read())
                == ((1_u64 << 39) | (1_u64 << 63)))
        )
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
