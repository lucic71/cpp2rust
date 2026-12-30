#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: u32 = (-1_i32 as u32);
    {
        temporary!(__tmp_0: u32 = ZeroInitialization::zero_init());
        assert!(((x) == (*temporary!(__tmp_0, (&raw mut __tmp_0).write(NumericLimits::max())))))
    };
    let mut v1: i32 = (((x) & (1_u32)) as i32);
    let mut v2: u32 = ((x) & (1_u32));
    let mut p: *mut u32 = (&mut x as *mut u32);
    let mut b: bool = (((*p) & (255_u32)) != 0);
    let mut a: i32 = (((*p) & (255_u32)) as i32);
    assert!(((a) == (255)));
    {
        temporary!(__tmp_1: u32 = ZeroInitialization::zero_init());
        assert!(
            ((((&mut (0_u32)).bind_parameter_object().bit_width() as i32) == (0))
                && (((temporary!(__tmp_1 = x))
                    .bind_parameter_object()
                    .bit_width() as i32)
                    == (32)))
        )
    };
    {
        temporary!(__tmp_2: u32 = ZeroInitialization::zero_init());
        temporary!(__tmp_3: u32 = ZeroInitialization::zero_init());
        assert!(
            (((*temporary!(
                __tmp_2,
                (&raw mut __tmp_2)
                    .write((&mut (0_u32)).bind_parameter_object().isolate_highest_one())
            )) == (0_u32))
                && ((*temporary!(
                    __tmp_3,
                    (&raw mut __tmp_3).write(
                        (&mut (100_u32))
                            .bind_parameter_object()
                            .isolate_highest_one()
                    )
                )) == (64_u32)))
        )
    };
    {
        temporary!(__tmp_4: u32 = ZeroInitialization::zero_init());
        temporary!(__tmp_5: u32 = ZeroInitialization::zero_init());
        assert!(
            (((*temporary!(
                __tmp_4,
                (&raw mut __tmp_4)
                    .write((&mut (0_u32)).bind_parameter_object().next_power_of_two())
            )) == (1_u32))
                && ((*temporary!(
                    __tmp_5,
                    (&raw mut __tmp_5)
                        .write((&mut (100_u32)).bind_parameter_object().next_power_of_two())
                )) == (128_u32)))
        )
    };
    assert!(
        (((&mut (64_u32)).bind_parameter_object().is_power_of_two())
            && (!((&mut (0_u32)).bind_parameter_object().is_power_of_two())))
    );
    let mut byte: u8 = 129_u8;
    {
        temporary!(__tmp_7: u8 = ZeroInitialization::zero_init());
        temporary!(__tmp_6: u8 = ZeroInitialization::zero_init());
        temporary!(__tmp_9: u8 = ZeroInitialization::zero_init());
        temporary!(__tmp_8: u8 = ZeroInitialization::zero_init());
        assert!(
            ((((*temporary!(
                __tmp_6,
                (&raw mut __tmp_6).write(
                    (temporary!(__tmp_7 = byte))
                        .bind_parameter_object()
                        .rotate_left((1) as u32)
                )
            )) as i32)
                == (3))
                && (((*temporary!(
                    __tmp_8,
                    (&raw mut __tmp_8).write(
                        (temporary!(__tmp_9 = byte))
                            .bind_parameter_object()
                            .rotate_left((-1_i32) as u32)
                    )
                )) as i32)
                    == (192)))
        )
    };
    {
        temporary!(__tmp_11: u8 = ZeroInitialization::zero_init());
        temporary!(__tmp_10: u8 = ZeroInitialization::zero_init());
        temporary!(__tmp_13: u8 = ZeroInitialization::zero_init());
        temporary!(__tmp_12: u8 = ZeroInitialization::zero_init());
        assert!(
            ((((*temporary!(
                __tmp_10,
                (&raw mut __tmp_10).write(
                    (temporary!(__tmp_11 = byte))
                        .bind_parameter_object()
                        .rotate_right((1) as u32)
                )
            )) as i32)
                == (192))
                && (((*temporary!(
                    __tmp_12,
                    (&raw mut __tmp_12).write(
                        (temporary!(__tmp_13 = byte))
                            .bind_parameter_object()
                            .rotate_right((9) as u32)
                    )
                )) as i32)
                    == (192)))
        )
    };
    {
        temporary!(__tmp_14: u8 = ZeroInitialization::zero_init());
        assert!(
            ((((&mut (1_u8)).bind_parameter_object().leading_zeros() as i32) == (7))
                && (((temporary!(__tmp_14 = byte))
                    .bind_parameter_object()
                    .leading_ones() as i32)
                    == (1)))
        )
    };
    let mut wide: u64 = 240_u64;
    {
        temporary!(__tmp_15: u64 = ZeroInitialization::zero_init());
        assert!(
            ((((temporary!(__tmp_15 = wide))
                .bind_parameter_object()
                .trailing_zeros() as i32)
                == (4))
                && (((&mut ((wide) >> (4)))
                    .bind_parameter_object()
                    .trailing_ones() as i32)
                    == (4)))
        )
    };
    {
        temporary!(__tmp_16: u64 = ZeroInitialization::zero_init());
        assert!(
            ((((temporary!(__tmp_16 = wide))
                .bind_parameter_object()
                .count_ones() as i32)
                == (4))
                && (((&mut (0_u64)).bind_parameter_object().leading_zeros() as i32) == (64)))
        )
    };
    object!(floor_byte, (u8), |floor_byte| {
        temporary!(__tmp_17: u8 = ZeroInitialization::zero_init());
        (floor_byte).write(
            (temporary!(__tmp_17 = byte))
                .bind_parameter_object()
                .isolate_highest_one(),
        )
    });
    object!(ceil_wide, (u64), |ceil_wide| (ceil_wide).write(
        (&mut ((wide).wrapping_add(1_u64)))
            .bind_parameter_object()
            .next_power_of_two()
    ));
    object!(rot_wide, (u64), |rot_wide| {
        temporary!(__tmp_18: u64 = ZeroInitialization::zero_init());
        (rot_wide).write(
            (temporary!(__tmp_18 = wide))
                .bind_parameter_object()
                .rotate_left((60) as u32),
        )
    });
    assert!(
        ((((floor_byte as i32) == (128)) && ((ceil_wide) == (256_u64)))
            && ((rot_wide) == (15_u64)))
    );
    let mut ul: u64 = (((1_u64) << (40)) | (1_u64));
    {
        temporary!(__tmp_19: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_20: u64 = ZeroInitialization::zero_init());
        assert!(
            ((((temporary!(__tmp_19 = ul))
                .bind_parameter_object()
                .count_ones() as i32)
                == (2))
                && (((temporary!(__tmp_20 = ul))
                    .bind_parameter_object()
                    .leading_zeros() as i32)
                    == (23)))
        )
    };
    {
        temporary!(__tmp_21: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_23: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_22: u64 = ZeroInitialization::zero_init());
        assert!(
            ((((temporary!(__tmp_21 = ul))
                .bind_parameter_object()
                .bit_width() as i32)
                == (41))
                && ((*temporary!(
                    __tmp_22,
                    (&raw mut __tmp_22).write(
                        (temporary!(__tmp_23 = ul))
                            .bind_parameter_object()
                            .isolate_highest_one()
                    )
                )) == ((1_u64) << (40))))
        )
    };
    {
        temporary!(__tmp_25: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_24: u64 = ZeroInitialization::zero_init());
        assert!(
            ((*temporary!(
                __tmp_24,
                (&raw mut __tmp_24).write(
                    (temporary!(__tmp_25 = ul))
                        .bind_parameter_object()
                        .rotate_right((1) as u32)
                )
            )) == (((1_u64) << (39)) | ((1_u64) << (63))))
        )
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
