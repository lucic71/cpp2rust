// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

impl crate::ZeroInitializationUnsafe for std::fs::File {
    unsafe fn zero_init() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

// TODO: close the file; this destructor does nothing.
impl crate::DestructibleUnsafe for std::fs::File {
    unsafe fn destroy(_this: crate::LvalueRefUnsafe<Self>) {}
}
