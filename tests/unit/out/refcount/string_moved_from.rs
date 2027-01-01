extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn print_moved_from_0(
    mut label: Ptr<i8>,
    from: LvalueRef<Const<Vec<i8>>>,
    to: LvalueRef<Const<Vec<i8>>>,
) {
    object!(sub, (Vec<i8>), |sub| (sub.clone()).write(
        ((from.as_pointer()).clone())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__s: &Vec<i8>| {
                let mut __tmp1 = __s[(0_usize)
                    ..::std::cmp::min((0_usize) + (0_usize), __s.len().saturating_sub(1))]
                    .to_vec();
                __tmp1.push(0);
                __tmp1
            })
    ));
    printf!(
        b"%s: %zu %zu %d %zu %d [%s]\n",
        (label).clone(),
        ((from.as_pointer()).clone())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1),
        (sub.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1),
        ((elem!(
            ((from.as_pointer()).clone())
                .bind_lvalue_const()
                .as_pointer()
                .decay(),
            0
        )
        .read()) as i32),
        ((to.as_pointer()).clone())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1),
        ((elem!(
            (sub.as_pointer()).bind_lvalue_const().as_pointer().decay(),
            0
        )
        .read()) as i32),
        ((to.as_pointer()).clone())
            .bind_lvalue_const()
            .as_pointer()
            .decay()
    );
}
pub fn return_local_1(__return: Ptr<Vec<i8>>) {
    object!(word, (Vec<i8>), |word| {
        let mut __bytes = (decay_copy(
            Ptr::<Box<[i8]>>::from_string_literal(b"returned local").bind_lvalue_const(),
        ))
        .to_c_bytes();
        __bytes.push(0);
        (word.clone()).write(__bytes)
    });
    (__return.clone()).write(
        (word.as_pointer())
            .bind_rvalue()
            .as_pointer()
            .with_mut(|__v| std::mem::replace(__v, vec![0])),
    );
    return;
}
pub fn return_parameter_2(__return: Ptr<Vec<i8>>, word: ParameterObject<Vec<i8>>) {
    (__return.clone()).write(
        ((word.as_pointer()).clone())
            .bind_rvalue()
            .as_pointer()
            .with_mut(|__v| std::mem::replace(__v, vec![0])),
    );
    return;
}
pub fn return_reference_3(__return: Ptr<Vec<i8>>, word: LvalueRef<Vec<i8>>) {
    (__return.clone()).write(
        ((((word.as_pointer()).clone()).bind_lvalue()).as_pointer())
            .bind_rvalue()
            .as_pointer()
            .with_mut(|__v| std::mem::replace(__v, vec![0])),
    );
    return;
}
pub fn return_rvalue_reference_4(__return: Ptr<Vec<i8>>, word: RvalueRef<Vec<i8>>) {
    (__return.clone()).write(
        ((word.as_pointer()).clone())
            .bind_rvalue()
            .as_pointer()
            .with_mut(|__v| std::mem::replace(__v, vec![0])),
    );
    return;
}
pub fn assign_moved_5(to: LvalueRef<Vec<i8>>, from: LvalueRef<Vec<i8>>) {
    {
        let __value: Vec<i8> = ((((from.as_pointer()).clone()).bind_lvalue()).as_pointer())
            .bind_rvalue()
            .as_pointer()
            .with_mut(|__v| std::mem::replace(__v, vec![0]));
        let __this = ((to.as_pointer()).clone()).bind_lvalue().as_pointer();
        __this.write(__value);
        __this.bind_lvalue()
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(empty, (Vec<i8>), |empty| (empty.clone()).write(vec![0]));
    object!(from_empty, (Vec<i8>), |from_empty| (from_empty.clone())
        .write(
            (((empty.as_pointer()).bind_lvalue()).as_pointer())
                .bind_rvalue()
                .as_pointer()
                .with_mut(|__v| std::mem::replace(__v, vec![0])),
        ));
    ({
        print_moved_from_0(
            decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"construct empty").bind_lvalue_const(),
            ),
            <LvalueRef<Const<Vec<i8>>>>::bind(empty.as_pointer()),
            <LvalueRef<Const<Vec<i8>>>>::bind(from_empty.as_pointer()),
        )
    });
    object!(word, (Vec<i8>), |word| {
        let mut __bytes =
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"hello").bind_lvalue_const()))
                .to_c_bytes();
        __bytes.push(0);
        (word.clone()).write(__bytes)
    });
    object!(from_word, (Vec<i8>), |from_word| (from_word.clone()).write(
        (((word.as_pointer()).bind_lvalue()).as_pointer())
            .bind_rvalue()
            .as_pointer()
            .with_mut(|__v| std::mem::replace(__v, vec![0])),
    ));
    ({
        print_moved_from_0(
            decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"construct word").bind_lvalue_const(),
            ),
            <LvalueRef<Const<Vec<i8>>>>::bind(word.as_pointer()),
            <LvalueRef<Const<Vec<i8>>>>::bind(from_word.as_pointer()),
        )
    });
    object!(long_word, (Vec<i8>), |long_word| {
        let mut __bytes = (decay_copy(
            Ptr::<Box<[i8]>>::from_string_literal(b"a string that does not fit in place")
                .bind_lvalue_const(),
        ))
        .to_c_bytes();
        __bytes.push(0);
        (long_word.clone()).write(__bytes)
    });
    object!(assigned, (Vec<i8>), |assigned| {
        let mut __bytes =
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"x").bind_lvalue_const()))
                .to_c_bytes();
        __bytes.push(0);
        (assigned.clone()).write(__bytes)
    });
    {
        let __value: Vec<i8> = (((long_word.as_pointer()).bind_lvalue()).as_pointer())
            .bind_rvalue()
            .as_pointer()
            .with_mut(|__v| std::mem::replace(__v, vec![0]));
        let __this = (assigned.as_pointer()).bind_lvalue().as_pointer();
        __this.write(__value);
        __this.bind_lvalue()
    };
    ({
        print_moved_from_0(
            decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"assign long").bind_lvalue_const()),
            <LvalueRef<Const<Vec<i8>>>>::bind(long_word.as_pointer()),
            <LvalueRef<Const<Vec<i8>>>>::bind(assigned.as_pointer()),
        )
    });
    object!(short_word, (Vec<i8>), |short_word| {
        let mut __bytes =
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"ab").bind_lvalue_const()))
                .to_c_bytes();
        __bytes.push(0);
        (short_word.clone()).write(__bytes)
    });
    object!(assigned_short, (Vec<i8>), |assigned_short| (assigned_short
        .clone())
    .write(vec![0]));
    {
        let __value: Vec<i8> = (((short_word.as_pointer()).bind_lvalue()).as_pointer())
            .bind_rvalue()
            .as_pointer()
            .with_mut(|__v| std::mem::replace(__v, vec![0]));
        let __this = (assigned_short.as_pointer()).bind_lvalue().as_pointer();
        __this.write(__value);
        __this.bind_lvalue()
    };
    ({
        print_moved_from_0(
            decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"assign short").bind_lvalue_const()),
            <LvalueRef<Const<Vec<i8>>>>::bind(short_word.as_pointer()),
            <LvalueRef<Const<Vec<i8>>>>::bind(assigned_short.as_pointer()),
        )
    });
    {
        let __bytes =
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"again").bind_lvalue_const()))
                .with_slice((5_usize), |__s| __s.to_vec());
        let __this = (word.as_pointer()).bind_lvalue().as_pointer();
        __this.with_mut(|__v| {
            __v.pop();
            __v.extend_from_slice(&__bytes);
            __v.push(0);
        });
        __this.bind_lvalue()
    };
    printf!(
        b"reuse: %zu %s\n",
        (word.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| __v.len() - 1),
        (word.as_pointer()).bind_lvalue_const().as_pointer().decay()
    );
    object!(local, (Vec<i8>), |local| ({
        return_local_1(local.clone())
    }));
    object!(parameter, (Vec<i8>), |parameter| {
        temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_0, {
                let mut __bytes = (decay_copy(
                    Ptr::<Box<[i8]>>::from_string_literal(b"returned parameter")
                        .bind_lvalue_const(),
                ))
                .to_c_bytes();
                __bytes.push(0);
                (__tmp_0.as_pointer()).write(__bytes)
            });
            return_parameter_2(
                parameter.clone(),
                ParameterObject::bind(__tmp_0.as_pointer()),
            )
        })
    });
    printf!(
        b"returns: %s %s\n",
        (local.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .decay(),
        (parameter.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .decay()
    );
    object!(source, (Vec<i8>), |source| {
        let mut __bytes = (decay_copy(
            Ptr::<Box<[i8]>>::from_string_literal(b"returned reference").bind_lvalue_const(),
        ))
        .to_c_bytes();
        __bytes.push(0);
        (source.clone()).write(__bytes)
    });
    object!(reference, (Vec<i8>), |reference| ({
        return_reference_3(
            reference.clone(),
            <LvalueRef<Vec<i8>>>::bind(source.as_pointer()),
        )
    }));
    ({
        print_moved_from_0(
            decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"return reference").bind_lvalue_const(),
            ),
            <LvalueRef<Const<Vec<i8>>>>::bind(source.as_pointer()),
            <LvalueRef<Const<Vec<i8>>>>::bind(reference.as_pointer()),
        )
    });
    {
        let __bytes = (decay_copy(
            Ptr::<Box<[i8]>>::from_string_literal(b"rvalue reference").bind_lvalue_const(),
        ))
        .with_slice((16_usize), |__s| __s.to_vec());
        let __this = (source.as_pointer()).bind_lvalue().as_pointer();
        __this.with_mut(|__v| {
            __v.pop();
            __v.extend_from_slice(&__bytes);
            __v.push(0);
        });
        __this.bind_lvalue()
    };
    object!(rvalue_reference, (Vec<i8>), |rvalue_reference| ({
        return_rvalue_reference_4(
            rvalue_reference.clone(),
            (((source.as_pointer()).bind_lvalue()).clone()).bind_rvalue(),
        )
    }));
    ({
        print_moved_from_0(
            decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"return rvalue reference")
                    .bind_lvalue_const(),
            ),
            <LvalueRef<Const<Vec<i8>>>>::bind(source.as_pointer()),
            <LvalueRef<Const<Vec<i8>>>>::bind(rvalue_reference.as_pointer()),
        )
    });
    ({
        assign_moved_5(
            <LvalueRef<Vec<i8>>>::bind(rvalue_reference.as_pointer()),
            <LvalueRef<Vec<i8>>>::bind(rvalue_reference.as_pointer()),
        )
    });
    ({
        assign_moved_5(
            <LvalueRef<Vec<i8>>>::bind(rvalue_reference.as_pointer()),
            <LvalueRef<Vec<i8>>>::bind(reference.as_pointer()),
        )
    });
    printf!(
        b"self move: %s\n",
        (rvalue_reference.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .decay()
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
