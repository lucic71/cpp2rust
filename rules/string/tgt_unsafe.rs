// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn t1() -> Vec<libc::c_char> {
    vec![0]
}

fn t4() -> Vec<libc::c_char> {
    vec![0]
}

fn t5() -> LvalueRef<libc::c_char> {
    Default::default()
}

fn t6() -> LvalueRef<Const<libc::c_char>> {
    Default::default()
}

fn t3() -> usize {
    0_usize
}

fn t7() -> libc::c_char {
    0 as libc::c_char
}

unsafe fn f1(
    ret: *mut Vec<libc::c_char>,
    a0: LvalueRef<Const<Vec<libc::c_char>>>,
    a1: usize,
    a2: usize,
) {
    let __s = &*a0.as_const_ptr();
    let __range = a1..::std::cmp::min(a1 + a2, __s.len() - 1);
    let mut __tmp1 = __s[__range].to_vec();
    __tmp1.push(0);
    ret.write(__tmp1)
}
unsafe fn f2(a0: LvalueRef<Const<Vec<libc::c_char>>>) -> usize {
    ((&*a0.as_const_ptr()).len() - 1)
}
unsafe fn f3(
    ret: *mut Vec<libc::c_char>,
    a0: LvalueRef<Const<Vec<libc::c_char>>>,
    a1: *const libc::c_char,
) {
    let mut __tmp2 = (*a0.as_const_ptr()).clone();
    __tmp2.pop();
    __tmp2.extend_from_slice(::std::slice::from_raw_parts(
        a1,
        (0..).position(|i| *a1.add(i) == 0).unwrap(),
    ));
    __tmp2.push(0);
    ret.write(__tmp2)
}
unsafe fn f4(
    a0: LvalueRef<Vec<libc::c_char>>,
    a1: *mut libc::c_char,
    a2: usize,
) -> LvalueRef<Vec<libc::c_char>> {
    let __s = &mut *a0.as_ptr();
    __s.splice(__s.len().saturating_sub(1)..__s.len(), {
        let mut v = ::std::slice::from_raw_parts(a1, a2).to_vec();
        v.push(0);
        v
    });
    (&raw mut *__s).bind_lvalue()
}
unsafe fn f5(a0: LvalueRef<Const<Vec<libc::c_char>>>) -> *const libc::c_char {
    (&*a0.as_const_ptr()).as_ptr()
}
unsafe fn f6(a0: LvalueRef<Vec<libc::c_char>>) -> *const libc::c_char {
    (&mut *a0.as_ptr()).as_mut_ptr()
}
unsafe fn f7(ret: *mut Vec<libc::c_char>, a0: *const libc::c_char, a1: usize) {
    ret.write(
        std::slice::from_raw_parts(a0, a1)
            .to_vec()
            .iter()
            .copied()
            .chain(std::iter::once(0))
            .collect(),
    )
}
// TODO: this does not care for a1
use std::io::Read;

unsafe fn f8(
    ret: *mut Vec<libc::c_char>,
    a0: ParameterObject<*mut std::fs::File>,
    a1: ParameterObject<*mut std::fs::File>,
) {
    let mut __bytes: Vec<u8> = Vec::new();
    (&**a0)
        .read_to_end(&mut __bytes)
        .expect("couldn't read the file");
    let mut __buf: Vec<libc::c_char> = __bytes.iter().map(|&b| b as libc::c_char).collect();
    __buf.push(0);
    ret.write(__buf)
}

unsafe fn f9(ret: *mut Vec<libc::c_char>, a0: usize, a1: libc::c_char) {
    ret.write(
        vec![a1; (a0) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect(),
    )
}
unsafe fn f10(ret: *mut Vec<libc::c_char>, a0: *const libc::c_char) {
    ret.write(
        std::slice::from_raw_parts(a0, (0..).take_while(|&i| *a0.add(i) != 0).count() + 1).to_vec(),
    )
}
unsafe fn f11(a0: LvalueRef<Const<Vec<libc::c_char>>>) -> *const libc::c_char {
    (&*a0.as_const_ptr()).as_ptr()
}
unsafe fn f12(ret: *mut RandomAccessIterator<libc::c_char>, a0: LvalueRef<Vec<libc::c_char>>) {
    ret.write(RandomAccessIterator::Vec((&mut *a0.as_ptr()).as_mut_ptr()))
}
unsafe fn f13(a0: LvalueRef<Vec<libc::c_char>>, a1: usize) {
    let __s = &mut *a0.as_ptr();
    __s.pop();
    __s.resize((a1) as usize, 0);
    __s.push(0)
}
unsafe fn f14(
    a0: LvalueRef<Vec<libc::c_char>>,
    a1: usize,
    a2: usize,
    a3: *const libc::c_char,
    a4: usize,
) -> LvalueRef<Vec<libc::c_char>> {
    let __s = &mut *a0.as_ptr();
    __s.splice(a1..a1 + a2, ::std::slice::from_raw_parts(a3, a4).to_vec());
    (&raw mut *__s).bind_lvalue()
}
unsafe fn f15(ret: *mut RandomAccessIterator<libc::c_char>, a0: LvalueRef<Vec<libc::c_char>>) {
    let __s = &mut *a0.as_ptr();
    ret.write(RandomAccessIterator::Vec(
        __s.as_mut_ptr().add(__s.len() - 1),
    ))
}
unsafe fn f16(a0: LvalueRef<Const<Vec<libc::c_char>>>, a1: *const libc::c_char) -> usize {
    match (&*a0.as_const_ptr()).iter().rposition(|&c| {
        ::std::ffi::CStr::from_ptr(a1)
            .to_bytes()
            .contains(&(c as u8))
    }) {
        Some(idx) => idx,
        None => usize::MAX,
    }
}
unsafe fn f17(
    ret: *mut Vec<libc::c_char>,
    a0: RvalueRef<Vec<libc::c_char>>,
    a1: *const libc::c_char,
) {
    let mut __tmp2 = (*a0.as_ptr()).clone();
    __tmp2.pop();
    __tmp2.extend_from_slice(::std::slice::from_raw_parts(
        a1,
        (0..).position(|i| *a1.add(i) == 0).unwrap(),
    ));
    __tmp2.push(0);
    ret.write(__tmp2)
}
unsafe fn f18(a0: LvalueRef<Const<Vec<libc::c_char>>>, a1: *const libc::c_char) -> bool {
    *a0.as_const_ptr() == {
        std::slice::from_raw_parts(a1, (0..).take_while(|&i| *a1.add(i) != 0).count() + 1).to_vec()
    }
}
unsafe fn f19(a0: LvalueRef<Const<Vec<libc::c_char>>>) -> usize {
    ((&*a0.as_const_ptr()).len() - 1)
}
unsafe fn f21(
    a0: LvalueRef<Vec<libc::c_char>>,
    a1: usize,
    a2: libc::c_char,
) -> LvalueRef<Vec<libc::c_char>> {
    let __s = &mut *a0.as_ptr();
    __s.splice(
        __s.len() - 1..__s.len() - 1,
        ::std::vec::from_elem(a2, a1 as usize),
    );
    (&raw mut *__s).bind_lvalue()
}

unsafe fn f22(a0: LvalueRef<Const<Vec<libc::c_char>>>) -> bool {
    (&*a0.as_const_ptr()).len() <= 1
}

unsafe fn f23(ret: *mut Vec<libc::c_char>) {
    ret.write(vec![0])
}

unsafe fn f24(a0: LvalueRef<Vec<libc::c_char>>) {
    let __s = &mut *a0.as_ptr();
    __s.clear();
    __s.push(0)
}

unsafe fn f41(a0: LvalueRef<Vec<libc::c_char>>, a1: libc::c_char) {
    let __s = &mut *a0.as_ptr();
    __s.pop();
    __s.push(a1);
    __s.push(0)
}

unsafe fn f25(a0: LvalueRef<Vec<libc::c_char>>) {
    (&mut *a0.as_ptr()).shrink_to_fit()
}

unsafe fn f26(a0: LvalueRef<Vec<libc::c_char>>, a1: usize) -> LvalueRef<libc::c_char> {
    let __s = &mut *a0.as_ptr();
    if a1 >= __s.len() - 1 {
        panic!("out of bounds access")
    }
    (&mut __s[a1]).bind_lvalue()
}

unsafe fn f27(ret: *mut Vec<libc::c_char>, a0: LvalueRef<Const<Vec<libc::c_char>>>) {
    Constructor::construct(ret, (a0,))
}

unsafe fn f28(ret: *mut Vec<libc::c_char>, a0: RvalueRef<Vec<libc::c_char>>) {
    ret.write(std::mem::replace(&mut *a0.as_ptr(), vec![0]))
}

unsafe fn f29(
    a0: LvalueRef<Vec<libc::c_char>>,
    a1: LvalueRef<Const<Vec<libc::c_char>>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let __value: Vec<libc::c_char> = (*a1.as_const_ptr()).clone();
    let __this = a0.as_ptr();
    *__this = __value;
    __this.bind_lvalue()
}

unsafe fn f30(
    a0: LvalueRef<Vec<libc::c_char>>,
    a1: RvalueRef<Vec<libc::c_char>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let __value: Vec<libc::c_char> = std::mem::replace(&mut *a1.as_ptr(), vec![0]);
    let __this = a0.as_ptr();
    *__this = __value;
    __this.bind_lvalue()
}

unsafe fn f31(a0: LvalueRef<Const<Vec<libc::c_char>>>, a1: *const libc::c_char) -> bool {
    *a0.as_const_ptr() != {
        std::slice::from_raw_parts(a1, (0..).take_while(|&i| *a1.add(i) != 0).count() + 1).to_vec()
    }
}

unsafe fn f32(
    a0: LvalueRef<Const<Vec<libc::c_char>>>,
    a1: *const libc::c_char,
    a2: usize,
) -> usize {
    let __s = &*a0.as_const_ptr();
    let __hay = &__s[..__s.len() - 1];
    let __needle = ::std::slice::from_raw_parts(a1, libc::strlen(a1));
    (a2..=__hay.len().saturating_sub(__needle.len()))
        .find(|&__i| __hay[__i..].starts_with(__needle))
        .unwrap_or(usize::MAX)
}

// The digits, and the terminator.
unsafe fn f33(ret: *mut Vec<libc::c_char>, a0: i32) {
    ret.write(
        a0.format_into(&mut std::fmt::NumBuffer::new())
            .bytes()
            .map(|__b| __b as libc::c_char)
            .chain([0])
            .collect::<Vec<_>>(),
    )
}

unsafe fn f34(ret: *mut Vec<libc::c_char>, a0: i64) {
    ret.write(
        a0.format_into(&mut std::fmt::NumBuffer::new())
            .bytes()
            .map(|__b| __b as libc::c_char)
            .chain([0])
            .collect::<Vec<_>>(),
    )
}

unsafe fn f35(ret: *mut Vec<libc::c_char>, a0: i64) {
    ret.write(
        a0.format_into(&mut std::fmt::NumBuffer::new())
            .bytes()
            .map(|__b| __b as libc::c_char)
            .chain([0])
            .collect::<Vec<_>>(),
    )
}

unsafe fn f36(ret: *mut Vec<libc::c_char>, a0: u32) {
    ret.write(
        a0.format_into(&mut std::fmt::NumBuffer::new())
            .bytes()
            .map(|__b| __b as libc::c_char)
            .chain([0])
            .collect::<Vec<_>>(),
    )
}

unsafe fn f37(ret: *mut Vec<libc::c_char>, a0: u64) {
    ret.write(
        a0.format_into(&mut std::fmt::NumBuffer::new())
            .bytes()
            .map(|__b| __b as libc::c_char)
            .chain([0])
            .collect::<Vec<_>>(),
    )
}

unsafe fn f38(ret: *mut Vec<libc::c_char>, a0: u64) {
    ret.write(
        a0.format_into(&mut std::fmt::NumBuffer::new())
            .bytes()
            .map(|__b| __b as libc::c_char)
            .chain([0])
            .collect::<Vec<_>>(),
    )
}

// As sprintf's %f.
unsafe fn f39(ret: *mut Vec<libc::c_char>, a0: f32) {
    ret.write(
        libcc2rs::format_c(b"%f", &[VaArg::Double(a0 as f64)])
            .into_iter()
            .map(|__b| __b as libc::c_char)
            .chain([0])
            .collect::<Vec<_>>(),
    )
}

unsafe fn f40(ret: *mut Vec<libc::c_char>, a0: f64) {
    ret.write(
        libcc2rs::format_c(b"%f", &[VaArg::Double(a0 as f64)])
            .into_iter()
            .map(|__b| __b as libc::c_char)
            .chain([0])
            .collect::<Vec<_>>(),
    )
}

unsafe fn f42(a0: LvalueRef<Vec<libc::c_char>>, a1: usize) -> LvalueRef<libc::c_char> {
    (&mut *a0.as_ptr()).as_mut_ptr().add(a1).bind_lvalue()
}

unsafe fn f43(
    a0: LvalueRef<Const<Vec<libc::c_char>>>,
    a1: usize,
) -> LvalueRef<Const<libc::c_char>> {
    (&*a0.as_const_ptr()).as_ptr().add(a1).bind_lvalue_const()
}
