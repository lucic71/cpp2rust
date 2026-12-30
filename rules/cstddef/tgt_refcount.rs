// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f1<T1: ByteRepr + TriviallyCopyable>(a0: u8, a1: ParameterObject<T1>) -> u8
where
    u32: ::std::ops::Shl<T1, Output = u32>,
{
    ((a0 as u32) << a1.read()) as u8
}

fn f2<T1: ByteRepr + TriviallyCopyable>(a0: u8, a1: ParameterObject<T1>) -> u8
where
    u32: ::std::ops::Shr<T1, Output = u32>,
{
    ((a0 as u32) >> a1.read()) as u8
}

fn f3<T1: ByteRepr + TriviallyCopyable>(a0: LvalueRef<u8>, a1: ParameterObject<T1>) -> LvalueRef<u8>
where
    u32: ::std::ops::Shl<T1, Output = u32>,
{
    let __byte = a0.as_pointer();
    __byte.write(((__byte.read() as u32) << a1.read()) as u8);
    __byte.bind_lvalue()
}

fn f4<T1: ByteRepr + TriviallyCopyable>(a0: LvalueRef<u8>, a1: ParameterObject<T1>) -> LvalueRef<u8>
where
    u32: ::std::ops::Shr<T1, Output = u32>,
{
    let __byte = a0.as_pointer();
    __byte.write(((__byte.read() as u32) >> a1.read()) as u8);
    __byte.bind_lvalue()
}
