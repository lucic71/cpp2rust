// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// TODO: close the file; this destructor does nothing.
impl crate::DestructibleUnsafe for std::fs::File {
    unsafe fn destroy(_this: crate::LvalueRefUnsafe<Self>) {}
}
