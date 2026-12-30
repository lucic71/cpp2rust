// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f1(a0: ParameterObject<u32>) -> bool {
    a0.read().is_power_of_two()
}

fn f2(ret: Ptr<u32>, a0: ParameterObject<u32>) {
    ret.write(a0.read().next_power_of_two())
}

fn f3(ret: Ptr<u32>, a0: ParameterObject<u32>) {
    ret.write(a0.read().isolate_highest_one())
}

fn f4(a0: ParameterObject<u32>) -> i32 {
    a0.read().bit_width() as i32
}

fn f5(ret: Ptr<u32>, a0: ParameterObject<u32>, a1: i32) {
    ret.write(a0.read().rotate_left(a1 as u32))
}

fn f6(ret: Ptr<u32>, a0: ParameterObject<u32>, a1: i32) {
    ret.write(a0.read().rotate_right(a1 as u32))
}

fn f7(a0: ParameterObject<u32>) -> i32 {
    a0.read().leading_zeros() as i32
}

fn f8(a0: ParameterObject<u32>) -> i32 {
    a0.read().leading_ones() as i32
}

fn f9(a0: ParameterObject<u32>) -> i32 {
    a0.read().trailing_zeros() as i32
}

fn f10(a0: ParameterObject<u32>) -> i32 {
    a0.read().trailing_ones() as i32
}

fn f11(a0: ParameterObject<u32>) -> i32 {
    a0.read().count_ones() as i32
}
