#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn print_moved_from_0(
    mut label: *const libc::c_char,
    from: LvalueRef<Const<Vec<libc::c_char>>>,
    to: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    object!(sub, (Vec<libc::c_char>), |sub| {
        let __s = &*(from.as_ptr() as *const Vec<libc::c_char>)
            .bind_lvalue_const()
            .as_const_ptr();
        let __range = (0_usize)..::std::cmp::min((0_usize) + (0_usize), __s.len() - 1);
        let mut __tmp1 = __s[__range].to_vec();
        __tmp1.push(0);
        (sub).write(__tmp1)
    });
    libc::printf(
        c"%s: %zu %zu %d %zu %d [%s]\n".as_ptr() as *const libc::c_char,
        (label),
        ((&*(from.as_ptr() as *const Vec<libc::c_char>)
            .bind_lvalue_const()
            .as_const_ptr())
            .len()
            - 1),
        ((&*(&mut sub).bind_lvalue_const().as_const_ptr()).len() - 1),
        ((*(&*(from.as_ptr() as *const Vec<libc::c_char>)
            .bind_lvalue_const()
            .as_const_ptr())
            .as_ptr()
            .offset((0) as isize)) as i32),
        ((&*(to.as_ptr() as *const Vec<libc::c_char>)
            .bind_lvalue_const()
            .as_const_ptr())
            .len()
            - 1),
        ((*(&*(&mut sub).bind_lvalue_const().as_const_ptr())
            .as_ptr()
            .offset((0) as isize)) as i32),
        ((&*(to.as_ptr() as *const Vec<libc::c_char>)
            .bind_lvalue_const()
            .as_const_ptr())
            .as_ptr()),
    );
}
pub unsafe fn return_local_1(__return: *mut Vec<libc::c_char>) {
    object!(word, (Vec<libc::c_char>), |word| (word).write(
        std::slice::from_raw_parts(
            (c"returned local".as_ptr()),
            (0..)
                .take_while(|&i| *(c"returned local".as_ptr()).add(i) != 0)
                .count()
                + 1
        )
        .to_vec(),
    ));
    (__return).write(std::mem::replace(
        &mut *(&mut word).bind_rvalue().as_ptr(),
        vec![0],
    ));
    return;
}
pub unsafe fn return_parameter_2(
    __return: *mut Vec<libc::c_char>,
    mut word: ParameterObject<Vec<libc::c_char>>,
) {
    (__return).write(std::mem::replace(
        &mut *(word.as_ptr() as *mut Vec<libc::c_char>)
            .bind_rvalue()
            .as_ptr(),
        vec![0],
    ));
    return;
}
pub unsafe fn return_reference_3(
    __return: *mut Vec<libc::c_char>,
    mut word: LvalueRef<Vec<libc::c_char>>,
) {
    (__return).write(std::mem::replace(
        &mut *(((word.as_ptr() as *mut Vec<libc::c_char>).bind_lvalue()).as_ptr()
            as *mut Vec<libc::c_char>)
            .bind_rvalue()
            .as_ptr(),
        vec![0],
    ));
    return;
}
pub unsafe fn return_rvalue_reference_4(
    __return: *mut Vec<libc::c_char>,
    mut word: RvalueRef<Vec<libc::c_char>>,
) {
    (__return).write(std::mem::replace(
        &mut *(word.as_ptr() as *mut Vec<libc::c_char>)
            .bind_rvalue()
            .as_ptr(),
        vec![0],
    ));
    return;
}
pub unsafe fn assign_moved_5(
    mut to: LvalueRef<Vec<libc::c_char>>,
    mut from: LvalueRef<Vec<libc::c_char>>,
) {
    {
        let __value: Vec<libc::c_char> = std::mem::replace(
            &mut *(((from.as_ptr() as *mut Vec<libc::c_char>).bind_lvalue()).as_ptr()
                as *mut Vec<libc::c_char>)
                .bind_rvalue()
                .as_ptr(),
            vec![0],
        );
        let __this = (to.as_ptr() as *mut Vec<libc::c_char>)
            .bind_lvalue()
            .as_ptr();
        *__this = __value;
        __this.bind_lvalue()
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(empty, (Vec<libc::c_char>), |empty| (empty).write(vec![0]));
    object!(from_empty, (Vec<libc::c_char>), |from_empty| (from_empty)
        .write(std::mem::replace(
            &mut *(((&mut empty).bind_lvalue()).as_ptr() as *mut Vec<libc::c_char>)
                .bind_rvalue()
                .as_ptr(),
            vec![0]
        )));
    print_moved_from_0(
        c"construct empty".as_ptr(),
        <LvalueRef<Const<Vec<libc::c_char>>>>::bind(&empty),
        <LvalueRef<Const<Vec<libc::c_char>>>>::bind(&from_empty),
    );
    object!(word, (Vec<libc::c_char>), |word| (word).write(
        std::slice::from_raw_parts(
            (c"hello".as_ptr()),
            (0..)
                .take_while(|&i| *(c"hello".as_ptr()).add(i) != 0)
                .count()
                + 1
        )
        .to_vec(),
    ));
    object!(from_word, (Vec<libc::c_char>), |from_word| (from_word)
        .write(std::mem::replace(
            &mut *(((&mut word).bind_lvalue()).as_ptr() as *mut Vec<libc::c_char>)
                .bind_rvalue()
                .as_ptr(),
            vec![0]
        )));
    print_moved_from_0(
        c"construct word".as_ptr(),
        <LvalueRef<Const<Vec<libc::c_char>>>>::bind(&word),
        <LvalueRef<Const<Vec<libc::c_char>>>>::bind(&from_word),
    );
    object!(long_word, (Vec<libc::c_char>), |long_word| (long_word)
        .write(
            std::slice::from_raw_parts(
                (c"a string that does not fit in place".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"a string that does not fit in place".as_ptr()).add(i) != 0)
                    .count()
                    + 1
            )
            .to_vec(),
        ));
    object!(assigned, (Vec<libc::c_char>), |assigned| (assigned).write(
        std::slice::from_raw_parts(
            (c"x".as_ptr()),
            (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
        )
        .to_vec(),
    ));
    {
        let __value: Vec<libc::c_char> = std::mem::replace(
            &mut *(((&mut long_word).bind_lvalue()).as_ptr() as *mut Vec<libc::c_char>)
                .bind_rvalue()
                .as_ptr(),
            vec![0],
        );
        let __this = (&mut assigned).bind_lvalue().as_ptr();
        *__this = __value;
        __this.bind_lvalue()
    };
    print_moved_from_0(
        c"assign long".as_ptr(),
        <LvalueRef<Const<Vec<libc::c_char>>>>::bind(&long_word),
        <LvalueRef<Const<Vec<libc::c_char>>>>::bind(&assigned),
    );
    object!(short_word, (Vec<libc::c_char>), |short_word| (short_word)
        .write(
            std::slice::from_raw_parts(
                (c"ab".as_ptr()),
                (0..).take_while(|&i| *(c"ab".as_ptr()).add(i) != 0).count() + 1
            )
            .to_vec(),
        ));
    object!(assigned_short, (Vec<libc::c_char>), |assigned_short| {
        (assigned_short).write(vec![0])
    });
    {
        let __value: Vec<libc::c_char> = std::mem::replace(
            &mut *(((&mut short_word).bind_lvalue()).as_ptr() as *mut Vec<libc::c_char>)
                .bind_rvalue()
                .as_ptr(),
            vec![0],
        );
        let __this = (&mut assigned_short).bind_lvalue().as_ptr();
        *__this = __value;
        __this.bind_lvalue()
    };
    print_moved_from_0(
        c"assign short".as_ptr(),
        <LvalueRef<Const<Vec<libc::c_char>>>>::bind(&short_word),
        <LvalueRef<Const<Vec<libc::c_char>>>>::bind(&assigned_short),
    );
    {
        let __s = &mut *(&mut word).bind_lvalue().as_ptr();
        __s.splice(__s.len().saturating_sub(1)..__s.len(), {
            let mut v = ::std::slice::from_raw_parts((c"again".as_ptr()), (5_usize)).to_vec();
            v.push(0);
            v
        });
        (&raw mut *__s).bind_lvalue()
    };
    libc::printf(
        c"reuse: %zu %s\n".as_ptr() as *const libc::c_char,
        ((&*(&mut word).bind_lvalue_const().as_const_ptr()).len() - 1),
        ((&*(&mut word).bind_lvalue_const().as_const_ptr()).as_ptr()),
    );
    object!(local, (Vec<libc::c_char>), |local| return_local_1(local,));
    object!(parameter, (Vec<libc::c_char>), |parameter| {
        temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_0,
                (&raw mut __tmp_0).write(
                    std::slice::from_raw_parts(
                        (c"returned parameter".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"returned parameter".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec(),
                )
            );
            return_parameter_2(parameter, ParameterObject::bind(&mut __tmp_0))
        })
    });
    libc::printf(
        c"returns: %s %s\n".as_ptr() as *const libc::c_char,
        ((&*(&mut local).bind_lvalue_const().as_const_ptr()).as_ptr()),
        ((&*(&mut parameter).bind_lvalue_const().as_const_ptr()).as_ptr()),
    );
    object!(source, (Vec<libc::c_char>), |source| (source).write(
        std::slice::from_raw_parts(
            (c"returned reference".as_ptr()),
            (0..)
                .take_while(|&i| *(c"returned reference".as_ptr()).add(i) != 0)
                .count()
                + 1
        )
        .to_vec(),
    ));
    object!(reference, (Vec<libc::c_char>), |reference| {
        return_reference_3(reference, <LvalueRef<Vec<libc::c_char>>>::bind(&mut source))
    });
    print_moved_from_0(
        c"return reference".as_ptr(),
        <LvalueRef<Const<Vec<libc::c_char>>>>::bind(&source),
        <LvalueRef<Const<Vec<libc::c_char>>>>::bind(&reference),
    );
    {
        let __s = &mut *(&mut source).bind_lvalue().as_ptr();
        __s.splice(__s.len().saturating_sub(1)..__s.len(), {
            let mut v =
                ::std::slice::from_raw_parts((c"rvalue reference".as_ptr()), (16_usize)).to_vec();
            v.push(0);
            v
        });
        (&raw mut *__s).bind_lvalue()
    };
    object!(rvalue_reference, (Vec<libc::c_char>), |rvalue_reference| {
        return_rvalue_reference_4(
            rvalue_reference,
            ((&mut source).bind_lvalue()).bind_rvalue(),
        )
    });
    print_moved_from_0(
        c"return rvalue reference".as_ptr(),
        <LvalueRef<Const<Vec<libc::c_char>>>>::bind(&source),
        <LvalueRef<Const<Vec<libc::c_char>>>>::bind(&rvalue_reference),
    );
    ({
        let mut _to: LvalueRef<Vec<libc::c_char>> =
            <LvalueRef<Vec<libc::c_char>>>::bind(&mut rvalue_reference);
        let mut _from: LvalueRef<Vec<libc::c_char>> =
            <LvalueRef<Vec<libc::c_char>>>::bind(&mut rvalue_reference);
        assign_moved_5(_to, _from)
    });
    assign_moved_5(
        <LvalueRef<Vec<libc::c_char>>>::bind(&mut rvalue_reference),
        <LvalueRef<Vec<libc::c_char>>>::bind(&mut reference),
    );
    libc::printf(
        c"self move: %s\n".as_ptr() as *const libc::c_char,
        ((&*(&mut rvalue_reference).bind_lvalue_const().as_const_ptr()).as_ptr()),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
