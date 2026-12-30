// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f2(a0: LvalueRef<Const<u32>>) -> u32 {
    a0.read()
}
