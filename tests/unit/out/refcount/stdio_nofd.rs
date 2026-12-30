extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_fputc_fputs_0() {
    let mut path: Ptr<i8> = decay_copy(
        Ptr::<Box<[i8]>>::from_string_literal(b"cpp2rust_stdio_nofd_puts.tmp").bind_lvalue(),
    );
    let mut fp: Ptr<CFile> = match CFile::open(
        &((path).clone()).to_c_u8_bytes(),
        &(decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"wb").bind_lvalue())).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    assert!(
        ({
            let __c = ('A' as i32) as u8;
            match ((fp).clone()).with_mut(|__f| __f.write(&[__c])) {
                1 => __c as i32,
                _ => -1,
            }
        } == ('A' as i32))
    );
    assert!(
        (match (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"BCD\n").bind_lvalue()))
            .with_c_bytes(
                |__bytes| ((fp).clone()).with_mut(|__f| __f.write(__bytes)) == __bytes.len()
            ) {
            true => 0,
            false => -1,
        } >= 0)
    );
    assert!(
        ({
            let __r = ((fp).clone()).with(|__f| __f.close());
            ((fp).clone()).delete();
            __r
        } == 0)
    );
    fp = match CFile::open(
        &((path).clone()).to_c_u8_bytes(),
        &(decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"rb").bind_lvalue())).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 16])));
    assert!(
        (libcc2rs::c_fread(
            ((decay_copy(buf.as_pointer().bind_lvalue())).to_any()),
            (1_usize),
            (16_usize),
            ((fp).clone())
        ) == 5_usize)
    );
    assert!(
        (((decay_copy(buf.as_pointer().bind_lvalue())).to_any()).memcmp(
            &((decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"ABCD\n").bind_lvalue()))
                .to_any()),
            (5_usize)
        ) == 0)
    );
    (*buf.borrow_mut())[(0) as usize] = 2_i8;
    assert!(
        ({
            let __offset = (0_i64);
            let __whence = (::libc::SEEK_SET);
            match ((fp).clone()).with_mut(|__f| __f.seek(__offset, __whence)) {
                -1 => -1,
                _ => 0,
            }
        } == 0)
    );
    assert!(
        (libcc2rs::c_fread(
            ((decay_copy(buf.as_pointer().bind_lvalue()).offset((1) as isize)).to_any()),
            (1_usize),
            ({ ((*buf.borrow())[(0) as usize] as usize) }),
            ((fp).clone())
        ) == 2_usize)
    );
    assert!(
        (((decay_copy(buf.as_pointer().bind_lvalue())).to_any()).memcmp(
            &((decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"\x02AB").bind_lvalue()))
                .to_any()),
            (3_usize)
        ) == 0)
    );
    assert!(
        ({
            let __r = ((fp).clone()).with(|__f| __f.close());
            ((fp).clone()).delete();
            __r
        } == 0)
    );
    assert!(
        (match ((path).clone()).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        } == 0)
    );
}
pub fn test_puts_1() {
    assert!(
        ({
            let mut __bytes = (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"hello from puts").bind_lvalue(),
            ))
            .to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().with_mut(|__f| __f.write(&__bytes)) == __bytes.len() {
                true => 0,
                false => -1,
            }
        } >= 0)
    );
}
pub fn test_fgets_getc_2() {
    let mut path: Ptr<i8> = decay_copy(
        Ptr::<Box<[i8]>>::from_string_literal(b"cpp2rust_stdio_nofd_gets.tmp").bind_lvalue(),
    );
    let mut fp: Ptr<CFile> = match CFile::open(
        &((path).clone()).to_c_u8_bytes(),
        &(decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"wb").bind_lvalue())).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    assert!(
        (match (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"line1\nline2\n").bind_lvalue()))
            .with_c_bytes(
                |__bytes| ((fp).clone()).with_mut(|__f| __f.write(__bytes)) == __bytes.len()
            ) {
            true => 0,
            false => -1,
        } >= 0)
    );
    assert!(
        ({
            let __r = ((fp).clone()).with(|__f| __f.close());
            ((fp).clone()).delete();
            __r
        } == 0)
    );
    fp = match CFile::open(
        &((path).clone()).to_c_u8_bytes(),
        &(decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"rb").bind_lvalue())).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new((0..8).map(|_| 0_i8).collect::<Box<[i8]>>()));
    assert!(
        (!(({
            let mut __tmp_0 = { decay_copy(buf.as_pointer().bind_lvalue()) };
            if (8) <= 0 {
                Ptr::null()
            } else {
                let __max = ((8) - 1) as usize;
                let mut __dst = ((__tmp_0).clone()).clone();
                let mut __count: usize = 0;
                let __failed = ((fp).clone()).with_mut(|__f| {
                    let __prev_err = __f.err;
                    __f.err = false;
                    while __count < __max {
                        let __c = __f.getc();
                        if __c < 0 {
                            break;
                        }
                        __dst.write(__c as i8);
                        __dst += 1;
                        __count += 1;
                        if __c as u8 == b'\n' {
                            break;
                        }
                    }
                    let __read_err = __f.err;
                    __f.err |= __prev_err;
                    __read_err
                });
                if __failed || (__max > 0 && __count == 0) {
                    Ptr::null()
                } else {
                    __dst.write(0);
                    ((__tmp_0).clone())
                }
            }
        })
        .is_null()))
    );
    assert!(
        (((decay_copy(buf.as_pointer().bind_lvalue())).to_any()).memcmp(
            &((decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"line1\n").bind_lvalue()))
                .to_any()),
            (7_usize)
        ) == 0)
    );
    assert!((((fp).clone()).with_mut(|__f| __f.getc()) == ('l' as i32)));
    assert!(
        (!(({
            let mut __tmp_1 = { decay_copy(buf.as_pointer().bind_lvalue()) };
            if (4) <= 0 {
                Ptr::null()
            } else {
                let __max = ((4) - 1) as usize;
                let mut __dst = ((__tmp_1).clone()).clone();
                let mut __count: usize = 0;
                let __failed = ((fp).clone()).with_mut(|__f| {
                    let __prev_err = __f.err;
                    __f.err = false;
                    while __count < __max {
                        let __c = __f.getc();
                        if __c < 0 {
                            break;
                        }
                        __dst.write(__c as i8);
                        __dst += 1;
                        __count += 1;
                        if __c as u8 == b'\n' {
                            break;
                        }
                    }
                    let __read_err = __f.err;
                    __f.err |= __prev_err;
                    __read_err
                });
                if __failed || (__max > 0 && __count == 0) {
                    Ptr::null()
                } else {
                    __dst.write(0);
                    ((__tmp_1).clone())
                }
            }
        })
        .is_null()))
    );
    assert!(
        (((decay_copy(buf.as_pointer().bind_lvalue())).to_any()).memcmp(
            &((decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"ine").bind_lvalue())).to_any()),
            (4_usize)
        ) == 0)
    );
    assert!(
        (!(({
            let mut __tmp_2 = { decay_copy(buf.as_pointer().bind_lvalue()) };
            if (8) <= 0 {
                Ptr::null()
            } else {
                let __max = ((8) - 1) as usize;
                let mut __dst = ((__tmp_2).clone()).clone();
                let mut __count: usize = 0;
                let __failed = ((fp).clone()).with_mut(|__f| {
                    let __prev_err = __f.err;
                    __f.err = false;
                    while __count < __max {
                        let __c = __f.getc();
                        if __c < 0 {
                            break;
                        }
                        __dst.write(__c as i8);
                        __dst += 1;
                        __count += 1;
                        if __c as u8 == b'\n' {
                            break;
                        }
                    }
                    let __read_err = __f.err;
                    __f.err |= __prev_err;
                    __read_err
                });
                if __failed || (__max > 0 && __count == 0) {
                    Ptr::null()
                } else {
                    __dst.write(0);
                    ((__tmp_2).clone())
                }
            }
        })
        .is_null()))
    );
    assert!(
        (((decay_copy(buf.as_pointer().bind_lvalue())).to_any()).memcmp(
            &((decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"2\n").bind_lvalue())).to_any()),
            (3_usize)
        ) == 0)
    );
    assert!(
        (({
            let mut __tmp_3 = { decay_copy(buf.as_pointer().bind_lvalue()) };
            if (8) <= 0 {
                Ptr::null()
            } else {
                let __max = ((8) - 1) as usize;
                let mut __dst = ((__tmp_3).clone()).clone();
                let mut __count: usize = 0;
                let __failed = ((fp).clone()).with_mut(|__f| {
                    let __prev_err = __f.err;
                    __f.err = false;
                    while __count < __max {
                        let __c = __f.getc();
                        if __c < 0 {
                            break;
                        }
                        __dst.write(__c as i8);
                        __dst += 1;
                        __count += 1;
                        if __c as u8 == b'\n' {
                            break;
                        }
                    }
                    let __read_err = __f.err;
                    __f.err |= __prev_err;
                    __read_err
                });
                if __failed || (__max > 0 && __count == 0) {
                    Ptr::null()
                } else {
                    __dst.write(0);
                    ((__tmp_3).clone())
                }
            }
        })
        .is_null())
    );
    let mut writer: Ptr<CFile> = match CFile::open(
        &((path).clone()).to_c_u8_bytes(),
        &(decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"ab").bind_lvalue())).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((writer).is_null())));
    assert!(
        ({
            let __c = (255) as u8;
            match ((writer).clone()).with_mut(|__f| __f.write(&[__c])) {
                1 => __c as i32,
                _ => -1,
            }
        } == 255)
    );
    assert!(
        ({
            let __r = ((writer).clone()).with(|__f| __f.close());
            ((writer).clone()).delete();
            __r
        } == 0)
    );
    assert!((((fp).clone()).with_mut(|__f| __f.getc()) == (-1_i32)));
    (*buf.borrow_mut())[(0) as usize] = (('x' as i32) as i8);
    assert!(
        (libcc2rs::c_fread(
            ((decay_copy(buf.as_pointer().bind_lvalue())).to_any()),
            (1_usize),
            (1_usize),
            ((fp).clone())
        ) == 0_usize)
    );
    assert!(({ (((*buf.borrow())[(0) as usize] as i32) == ('x' as i32)) }));
    assert!(
        ((((fp).clone()).with(|__f| __f.eof) as i32 != 0)
            && (!(((fp).clone()).with(|__f| __f.err) as i32 != 0)))
    );
    assert!((((fp).clone()).with(|__f| __f.tell()) == 12_i64));
    assert!(
        ({
            let __offset = (0_i64);
            let __whence = (::libc::SEEK_CUR);
            match ((fp).clone()).with_mut(|__f| __f.seek(__offset, __whence)) {
                -1 => -1,
                _ => 0,
            }
        } == 0)
    );
    assert!((!(((fp).clone()).with(|__f| __f.eof) as i32 != 0)));
    assert!((((fp).clone()).with_mut(|__f| __f.getc()) == 255));
    assert!(
        ({
            let __r = ((fp).clone()).with(|__f| __f.close());
            ((fp).clone()).delete();
            __r
        } == 0)
    );
    assert!(
        (match ((path).clone()).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        } == 0)
    );
}
pub fn test_fgets_size_one_and_error_flag_3() {
    let mut path: Ptr<i8> = decay_copy(
        Ptr::<Box<[i8]>>::from_string_literal(b"cpp2rust_stdio_nofd_gets_flag.tmp").bind_lvalue(),
    );
    let mut fp: Ptr<CFile> = match CFile::open(
        &((path).clone()).to_c_u8_bytes(),
        &(decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"wb").bind_lvalue())).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    assert!(
        (match (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"line1\n").bind_lvalue()))
            .with_c_bytes(
                |__bytes| ((fp).clone()).with_mut(|__f| __f.write(__bytes)) == __bytes.len()
            ) {
            true => 0,
            false => -1,
        } >= 0)
    );
    assert!(
        ({
            let __r = ((fp).clone()).with(|__f| __f.close());
            ((fp).clone()).delete();
            __r
        } == 0)
    );
    fp = match CFile::open(
        &((path).clone()).to_c_u8_bytes(),
        &(decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"rb").bind_lvalue())).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new((0..8).map(|_| 0_i8).collect::<Box<[i8]>>()));
    (*buf.borrow_mut())[(0) as usize] = (('x' as i32) as i8);
    assert!(
        ({
            {
                let mut __tmp_4 = { decay_copy(buf.as_pointer().bind_lvalue()) };
                if (1) <= 0 {
                    Ptr::null()
                } else {
                    let __max = ((1) - 1) as usize;
                    let mut __dst = ((__tmp_4).clone()).clone();
                    let mut __count: usize = 0;
                    let __failed = ((fp).clone()).with_mut(|__f| {
                        let __prev_err = __f.err;
                        __f.err = false;
                        while __count < __max {
                            let __c = __f.getc();
                            if __c < 0 {
                                break;
                            }
                            __dst.write(__c as i8);
                            __dst += 1;
                            __count += 1;
                            if __c as u8 == b'\n' {
                                break;
                            }
                        }
                        let __read_err = __f.err;
                        __f.err |= __prev_err;
                        __read_err
                    });
                    if __failed || (__max > 0 && __count == 0) {
                        Ptr::null()
                    } else {
                        __dst.write(0);
                        ((__tmp_4).clone())
                    }
                }
            }
        } == { decay_copy(buf.as_pointer().bind_lvalue()) })
    );
    assert!(({ (((*buf.borrow())[(0) as usize] as i32) == ('\0' as i32)) }));
    assert!(
        (match (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"x").bind_lvalue())).with_c_bytes(
            |__bytes| ((fp).clone()).with_mut(|__f| __f.write(__bytes)) == __bytes.len()
        ) {
            true => 0,
            false => -1,
        } == (-1_i32))
    );
    assert!((((fp).clone()).with(|__f| __f.err) as i32 != 0));
    assert!(
        ({
            {
                let mut __tmp_5 = { decay_copy(buf.as_pointer().bind_lvalue()) };
                if (8) <= 0 {
                    Ptr::null()
                } else {
                    let __max = ((8) - 1) as usize;
                    let mut __dst = ((__tmp_5).clone()).clone();
                    let mut __count: usize = 0;
                    let __failed = ((fp).clone()).with_mut(|__f| {
                        let __prev_err = __f.err;
                        __f.err = false;
                        while __count < __max {
                            let __c = __f.getc();
                            if __c < 0 {
                                break;
                            }
                            __dst.write(__c as i8);
                            __dst += 1;
                            __count += 1;
                            if __c as u8 == b'\n' {
                                break;
                            }
                        }
                        let __read_err = __f.err;
                        __f.err |= __prev_err;
                        __read_err
                    });
                    if __failed || (__max > 0 && __count == 0) {
                        Ptr::null()
                    } else {
                        __dst.write(0);
                        ((__tmp_5).clone())
                    }
                }
            }
        } == { decay_copy(buf.as_pointer().bind_lvalue()) })
    );
    assert!(
        (((decay_copy(buf.as_pointer().bind_lvalue())).to_any()).memcmp(
            &((decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"line1\n").bind_lvalue()))
                .to_any()),
            (7_usize)
        ) == 0)
    );
    assert!((((fp).clone()).with(|__f| __f.err) as i32 != 0));
    assert!(
        ({
            let __r = ((fp).clone()).with(|__f| __f.close());
            ((fp).clone()).delete();
            __r
        } == 0)
    );
    assert!(
        (match ((path).clone()).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        } == 0)
    );
}
pub fn test_freopen_4() {
    let mut path: Ptr<i8> = decay_copy(
        Ptr::<Box<[i8]>>::from_string_literal(b"cpp2rust_stdio_nofd_reopen.tmp").bind_lvalue(),
    );
    let mut fp: Ptr<CFile> = match CFile::open(
        &((path).clone()).to_c_u8_bytes(),
        &(decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"wb").bind_lvalue())).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    assert!(
        (match (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"hello").bind_lvalue()))
            .with_c_bytes(
                |__bytes| ((fp).clone()).with_mut(|__f| __f.write(__bytes)) == __bytes.len()
            ) {
            true => 0,
            false => -1,
        } >= 0)
    );
    let mut fp2: Ptr<CFile> = {
        let __old = ((fp).clone()).with(|__f| __f.fd);
        match __old {
            0..=2 => {}
            __fd => {
                FdRegistry::close(__fd);
            }
        }
        match CFile::open(
            &((path).clone()).to_c_u8_bytes(),
            &(decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"rb").bind_lvalue()))
                .to_c_u8_bytes(),
        ) {
            Some(__f) => {
                ((fp).clone()).write(__f);
                ((fp).clone())
            }
            None => Ptr::null(),
        }
    };
    assert!((!((fp2).is_null())));
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 8])));
    assert!(
        (libcc2rs::c_fread(
            ((decay_copy(buf.as_pointer().bind_lvalue())).to_any()),
            (1_usize),
            (8_usize),
            ((fp2).clone())
        ) == 5_usize)
    );
    assert!(
        (((decay_copy(buf.as_pointer().bind_lvalue())).to_any()).memcmp(
            &((decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"hello").bind_lvalue())).to_any()),
            (5_usize)
        ) == 0)
    );
    assert!(
        ({
            let __r = ((fp2).clone()).with(|__f| __f.close());
            ((fp2).clone()).delete();
            __r
        } == 0)
    );
    assert!(
        (match ((path).clone()).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        } == 0)
    );
}
pub fn test_fseeko_5() {
    let mut path: Ptr<i8> = decay_copy(
        Ptr::<Box<[i8]>>::from_string_literal(b"cpp2rust_stdio_nofd_seek.tmp").bind_lvalue(),
    );
    let mut fp: Ptr<CFile> = match CFile::open(
        &((path).clone()).to_c_u8_bytes(),
        &(decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"wb").bind_lvalue())).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    assert!(
        (match (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"hello world").bind_lvalue()))
            .with_c_bytes(
                |__bytes| ((fp).clone()).with_mut(|__f| __f.write(__bytes)) == __bytes.len()
            ) {
            true => 0,
            false => -1,
        } >= 0)
    );
    assert!(
        ({
            let __r = ((fp).clone()).with(|__f| __f.close());
            ((fp).clone()).delete();
            __r
        } == 0)
    );
    fp = match CFile::open(
        &((path).clone()).to_c_u8_bytes(),
        &(decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"rb").bind_lvalue())).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    assert!(
        (match ((fp).clone()).with_mut(|__f| __f.seek((6 as ::libc::off_t), (::libc::SEEK_SET))) {
            -1 => -1,
            _ => 0,
        } == 0)
    );
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 8])));
    assert!(
        (libcc2rs::c_fread(
            ((decay_copy(buf.as_pointer().bind_lvalue())).to_any()),
            (1_usize),
            (5_usize),
            ((fp).clone())
        ) == 5_usize)
    );
    assert!(
        (((decay_copy(buf.as_pointer().bind_lvalue())).to_any()).memcmp(
            &((decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"world").bind_lvalue())).to_any()),
            (5_usize)
        ) == 0)
    );
    assert!(
        (match ((fp).clone())
            .with_mut(|__f| __f.seek((-5_i32 as ::libc::off_t), (::libc::SEEK_END)))
        {
            -1 => -1,
            _ => 0,
        } == 0)
    );
    assert!((((fp).clone()).with_mut(|__f| __f.getc()) == ('w' as i32)));
    assert!(
        (match ((fp).clone()).with_mut(|__f| __f.seek((1 as ::libc::off_t), (::libc::SEEK_CUR))) {
            -1 => -1,
            _ => 0,
        } == 0)
    );
    assert!((((fp).clone()).with_mut(|__f| __f.getc()) == ('r' as i32)));
    assert!(
        ({
            let __r = ((fp).clone()).with(|__f| __f.close());
            ((fp).clone()).delete();
            __r
        } == 0)
    );
    assert!(
        (match ((path).clone()).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        } == 0)
    );
}
pub fn test_rename_6() {
    let mut from: Ptr<i8> = decay_copy(
        Ptr::<Box<[i8]>>::from_string_literal(b"cpp2rust_stdio_nofd_from.tmp").bind_lvalue(),
    );
    let mut to: Ptr<i8> = decay_copy(
        Ptr::<Box<[i8]>>::from_string_literal(b"cpp2rust_stdio_nofd_to.tmp").bind_lvalue(),
    );
    let mut fp: Ptr<CFile> = match CFile::open(
        &((from).clone()).to_c_u8_bytes(),
        &(decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"wb").bind_lvalue())).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    assert!(
        (match (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"data").bind_lvalue()))
            .with_c_bytes(
                |__bytes| ((fp).clone()).with_mut(|__f| __f.write(__bytes)) == __bytes.len()
            ) {
            true => 0,
            false => -1,
        } >= 0)
    );
    assert!(
        ({
            let __r = ((fp).clone()).with(|__f| __f.close());
            ((fp).clone()).delete();
            __r
        } == 0)
    );
    assert!(
        (match ((from).clone()).with_c_os_str(
            |__from| ((to).clone()).with_c_os_str(|__to| ::std::fs::rename(__from, __to))
        ) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
                -1
            }
        } == 0)
    );
    assert!(
        ((match CFile::open(
            &((from).clone()).to_c_u8_bytes(),
            &(decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"rb").bind_lvalue()))
                .to_c_u8_bytes()
        ) {
            Some(__f) => Ptr::alloc(__f),
            None => Ptr::null(),
        })
        .is_null())
    );
    fp = match CFile::open(
        &((to).clone()).to_c_u8_bytes(),
        &(decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"rb").bind_lvalue())).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    assert!(
        ({
            let __r = ((fp).clone()).with(|__f| __f.close());
            ((fp).clone()).delete();
            __r
        } == 0)
    );
    assert!(
        (match ((from).clone()).with_c_os_str(
            |__from| ((to).clone()).with_c_os_str(|__to| ::std::fs::rename(__from, __to))
        ) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
                -1
            }
        } == -1_i32)
    );
    assert!(
        (match ((to).clone()).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        } == 0)
    );
}
pub fn test_setvbuf_7() {
    let mut path: Ptr<i8> = decay_copy(
        Ptr::<Box<[i8]>>::from_string_literal(b"cpp2rust_stdio_nofd_vbuf.tmp").bind_lvalue(),
    );
    let mut fp: Ptr<CFile> = match CFile::open(
        &((path).clone()).to_c_u8_bytes(),
        &(decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"wb").bind_lvalue())).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    assert!((0 == 0));
    assert!(
        (match (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"x").bind_lvalue())).with_c_bytes(
            |__bytes| ((fp).clone()).with_mut(|__f| __f.write(__bytes)) == __bytes.len()
        ) {
            true => 0,
            false => -1,
        } >= 0)
    );
    assert!(
        ({
            let __r = ((fp).clone()).with(|__f| __f.close());
            ((fp).clone()).delete();
            __r
        } == 0)
    );
    assert!(
        (match ((path).clone()).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        } == 0)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_fputc_fputs_0() });
    ({ test_puts_1() });
    ({ test_fgets_getc_2() });
    ({ test_fgets_size_one_and_error_flag_3() });
    ({ test_freopen_4() });
    ({ test_fseeko_5() });
    ({ test_rename_6() });
    ({ test_setvbuf_7() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
