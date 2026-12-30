// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn t1() -> u32 {
    0_u32
}

fn f1(a0: u32) -> u32 {
    a0
}

unsafe fn f2(a0: LvalueRef<Const<u32>>) -> u32 {
    *a0.as_const_ptr()
}
