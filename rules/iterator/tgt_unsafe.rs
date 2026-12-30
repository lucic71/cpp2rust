// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn t1() -> isize {
    0_isize
}

fn t2<T1>() -> T1 {
    unimplemented!()
}

fn t3<T1>() -> LvalueRef<T1> {
    Default::default()
}
