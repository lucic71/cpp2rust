extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn push_0(v: LvalueRef<CxxVector<Vec<i8>>>, s: LvalueRef<Const<Vec<i8>>>) {
    CxxVector::push_back(
        ((v.as_pointer()).clone()).bind_lvalue(),
        ((s.as_pointer()).clone()).bind_lvalue_const(),
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, (CxxVector<Vec<CxxVector<Vec<i8>>>>), |v| {
        Constructor::construct((v.clone()), ())
    });
    CxxVector::emplace_back((v.as_pointer()).bind_lvalue(), ());
    CxxVector::emplace_back((v.as_pointer()).bind_lvalue(), ());
    object!(row, (CxxVector<Vec<i8>>), |row| Constructor::construct(
        (row.clone()),
        ()
    ));
    {
        temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (row.as_pointer()).bind_lvalue(),
            (temporary!(__tmp_0, {
                let mut __bytes =
                    (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"a").bind_lvalue_const()))
                        .to_c_bytes();
                __bytes.push(0);
                (__tmp_0.as_pointer()).write(__bytes)
            }))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (row.as_pointer()).bind_lvalue(),
            (temporary!(__tmp_1, {
                let mut __bytes =
                    (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"bc").bind_lvalue_const()))
                        .to_c_bytes();
                __bytes.push(0);
                (__tmp_1.as_pointer()).write(__bytes)
            }))
            .bind_rvalue(),
        )
    };
    {
        let __dst = ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
            .bind_lvalue()
            .as_pointer();
        let __value = copy_constructed((row.as_pointer()).bind_lvalue_const().as_pointer());
        __dst.with_mut(|__v| __v.push(__value))
    };
    {
        temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (row.as_pointer()).bind_lvalue(),
            (temporary!(__tmp_2, {
                let mut __bytes =
                    (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"def").bind_lvalue_const()))
                        .to_c_bytes();
                __bytes.push(0);
                (__tmp_2.as_pointer()).write(__bytes)
            }))
            .bind_rvalue(),
        )
    };
    {
        let __dst = ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize))).as_pointer())
            .bind_lvalue()
            .as_pointer();
        let __value = copy_constructed((row.as_pointer()).bind_lvalue_const().as_pointer());
        __dst.with_mut(|__v| __v.push(__value))
    };
    deque_emplace_back::<CxxVector<Vec<i8>>, CxxAllocator<CxxVector<Vec<i8>>>, _, _>(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize))).as_pointer())
            .bind_lvalue(),
        (),
    )
    .bind_lvalue();
    {
        temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (({
                let __p = ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)))
                    .as_pointer())
                .bind_lvalue()
                .as_pointer();
                let __n = __p.with(|__v| __v.len()) - 1;
                __p.decay().offset(__n).bind_lvalue()
            })
            .as_pointer())
            .bind_lvalue(),
            (temporary!(__tmp_3, {
                let mut r = ((CxxVector::element(
                    ((((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)))
                        .as_pointer())
                    .bind_lvalue()
                    .as_pointer()
                    .decay()
                    .bind_lvalue())
                    .as_pointer())
                    .bind_lvalue(),
                    (1_usize),
                ))
                .as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__v| __v.clone());
                r.pop();
                (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"x").bind_lvalue_const()))
                    .with_c_str(|__s| r.extend_from_slice(__s));
                r.push(0);
                (__tmp_3.as_pointer()).write(r)
            }))
            .bind_rvalue(),
        )
    };
    assert!(
        (CxxVector::size(
            ((((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
                .bind_lvalue()
                .as_pointer()
                .decay()
                .bind_lvalue())
            .as_pointer())
            .bind_lvalue_const()
        ) == 2_usize)
    );
    assert!(
        ((CxxVector::size(
            ((((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize))).as_pointer())
                .bind_lvalue()
                .as_pointer()
                .decay()
                .bind_lvalue())
            .as_pointer())
            .bind_lvalue_const()
        ) == 3_usize)
            && (((CxxVector::element(
                ((((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize))).as_pointer())
                    .bind_lvalue()
                    .as_pointer()
                    .decay()
                    .bind_lvalue())
                .as_pointer())
                .bind_lvalue(),
                (2_usize)
            ))
            .as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"def").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s))))
    );
    assert!(
        (((CxxVector::element(
            (({
                let __p = ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)))
                    .as_pointer())
                .bind_lvalue()
                .as_pointer();
                let __n = __p.with(|__v| __v.len()) - 1;
                __p.decay().offset(__n).bind_lvalue()
            })
            .as_pointer())
            .bind_lvalue(),
            (0_usize)
        ))
        .as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__v| (decay_copy(
            Ptr::<Box<[i8]>>::from_string_literal(b"bcx").bind_lvalue_const()
        ))
        .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
    );
    object!(copy, (CxxVector<Vec<CxxVector<Vec<i8>>>>), |copy| {
        Constructor::construct((copy.clone()), ((v.as_pointer()).bind_lvalue_const(),))
    });
    {
        temporary!(__tmp_5: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (<LvalueRef<Vec<i8>>>::bind(temporary!(__tmp_5, {
            let mut __bytes =
                (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"z").bind_lvalue_const()))
                    .to_c_bytes();
            __bytes.push(0);
            (__tmp_5.as_pointer()).write(__bytes)
        })),)
        {
            (__tmp_4,) => {
                let __value: Vec<i8> = ((__tmp_4.as_pointer()).clone())
                    .bind_rvalue()
                    .as_pointer()
                    .with_mut(|__v| std::mem::replace(__v, vec![0]));
                let __this = ((CxxVector::element(
                    ((((CxxVector::element((copy.as_pointer()).bind_lvalue(), (0_usize)))
                        .as_pointer())
                    .bind_lvalue()
                    .as_pointer()
                    .decay()
                    .bind_lvalue())
                    .as_pointer())
                    .bind_lvalue(),
                    (0_usize),
                ))
                .as_pointer())
                .bind_lvalue()
                .as_pointer();
                __this.write(__value);
                __this.bind_lvalue()
            }
        }
    };
    ({
        let __n: usize = (0_usize);
        let __this = ((CxxVector::element(
            ((((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
                .bind_lvalue()
                .as_pointer()
                .decay()
                .bind_lvalue())
            .as_pointer())
            .bind_lvalue(),
            (1_usize),
        ))
        .as_pointer())
        .bind_lvalue()
        .as_pointer();
        if __n >= __this.with(|__v| __v.len()) - 1 {
            panic!("out of bounds access")
        }
        __this.decay().offset(__n).bind_lvalue()
    })
    .as_pointer()
    .write(('B' as i8));
    assert!(
        ((((CxxVector::element(
            ((((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
                .bind_lvalue()
                .as_pointer()
                .decay()
                .bind_lvalue())
            .as_pointer())
            .bind_lvalue(),
            (0_usize)
        ))
        .as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__v| (decay_copy(
            Ptr::<Box<[i8]>>::from_string_literal(b"a").bind_lvalue_const()
        ))
        .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
            && (((CxxVector::element(
                ((((CxxVector::element((copy.as_pointer()).bind_lvalue(), (0_usize)))
                    .as_pointer())
                .bind_lvalue()
                .as_pointer()
                .decay()
                .bind_lvalue())
                .as_pointer())
                .bind_lvalue(),
                (0_usize)
            ))
            .as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"z").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s))))
    );
    assert!(
        ((((CxxVector::element(
            ((((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
                .bind_lvalue()
                .as_pointer()
                .decay()
                .bind_lvalue())
            .as_pointer())
            .bind_lvalue(),
            (1_usize)
        ))
        .as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__v| (decay_copy(
            Ptr::<Box<[i8]>>::from_string_literal(b"Bc").bind_lvalue_const()
        ))
        .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
            && (((CxxVector::element(
                ((((CxxVector::element((copy.as_pointer()).bind_lvalue(), (0_usize)))
                    .as_pointer())
                .bind_lvalue()
                .as_pointer()
                .decay()
                .bind_lvalue())
                .as_pointer())
                .bind_lvalue(),
                (1_usize)
            ))
            .as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"bc").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s))))
    );
    ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize))).as_pointer())
        .bind_lvalue()
        .as_pointer()
        .with_mut(|__v| __v.remove(0));
    assert!(
        (((CxxVector::element(
            ((((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize))).as_pointer())
                .bind_lvalue()
                .as_pointer()
                .decay()
                .bind_lvalue())
            .as_pointer())
            .bind_lvalue(),
            (0_usize)
        ))
        .as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__v| (decay_copy(
            Ptr::<Box<[i8]>>::from_string_literal(b"bcx").bind_lvalue_const()
        ))
        .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
    );
    assert!(
        (CxxVector::size(
            ((((CxxVector::element((copy.as_pointer()).bind_lvalue(), (1_usize))).as_pointer())
                .bind_lvalue()
                .as_pointer()
                .decay()
                .bind_lvalue())
            .as_pointer())
            .bind_lvalue_const()
        ) == 3_usize)
    );
    assert!((CxxVector::size((row.as_pointer()).bind_lvalue_const()) == 3_usize));
    object!(d, (Vec<i32>), |d| (d.clone()).write(Vec::new()));
    let first: Value<i32> = Rc::new(RefCell::new(1));
    let last: Value<i32> = Rc::new(RefCell::new(2));
    {
        let __dst = (d.as_pointer()).bind_lvalue().as_pointer();
        let __value = copy_constructed((first.as_pointer()).bind_lvalue_const().as_pointer());
        __dst.with_mut(|__v| __v.push(__value))
    };
    {
        let __dst = (d.as_pointer()).bind_lvalue().as_pointer();
        let __value = copy_constructed((last.as_pointer()).bind_lvalue_const().as_pointer());
        __dst.with_mut(|__v| __v.push(__value))
    };
    let r: LvalueRef<i32> = (((d.as_pointer())
        .bind_lvalue()
        .as_pointer()
        .decay()
        .bind_lvalue())
    .clone())
    .bind_lvalue();
    r.write(5);
    let c: LvalueRef<Const<i32>> = (({
        let __p = (d.as_pointer()).bind_lvalue().as_pointer();
        let __n = __p.with(|__v| __v.len()) - 1;
        __p.decay().offset(__n).bind_lvalue()
    })
    .clone())
    .bind_lvalue_const();
    assert!(
        ((((d.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .bind_lvalue()
            .read())
            == 5)
            && ((c.read()) == 2))
    );
    object!(ints, (Vec<i32>), |ints| Constructor::construct(
        (ints.clone()),
        ((d.as_pointer()).bind_lvalue_const(),)
    ));
    ((ints.as_pointer())
        .bind_lvalue()
        .as_pointer()
        .decay()
        .bind_lvalue())
    .as_pointer()
    .write(7);
    assert!(
        (((((ints.as_pointer())
            .bind_lvalue()
            .as_pointer()
            .decay()
            .bind_lvalue()
            .read())
            == 7)
            && (({
                let __p = (ints.as_pointer()).bind_lvalue().as_pointer();
                let __n = __p.with(|__v| __v.len()) - 1;
                __p.decay().offset(__n).bind_lvalue()
            }
            .read())
                == 2))
            && (((d.as_pointer())
                .bind_lvalue()
                .as_pointer()
                .decay()
                .bind_lvalue()
                .read())
                == 5))
    );
    object!(text, (Vec<i8>), |text| {
        let mut __bytes =
            (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"text").bind_lvalue_const()))
                .to_c_bytes();
        __bytes.push(0);
        (text.clone()).write(__bytes)
    });
    ({
        push_0(
            <LvalueRef<CxxVector<Vec<i8>>>>::bind(row.as_pointer()),
            <LvalueRef<Const<Vec<i8>>>>::bind(text.as_pointer()),
        )
    });
    ((text.as_pointer())
        .bind_lvalue()
        .as_pointer()
        .decay()
        .offset((0_usize))
        .bind_lvalue())
    .as_pointer()
    .write(('n' as i8));
    ({
        push_0(
            <LvalueRef<CxxVector<Vec<i8>>>>::bind(row.as_pointer()),
            <LvalueRef<Const<Vec<i8>>>>::bind(text.as_pointer()),
        )
    });
    ({
        push_0(
            <LvalueRef<CxxVector<Vec<i8>>>>::bind(row.as_pointer()),
            ((CxxVector::element((row.as_pointer()).bind_lvalue(), (3_usize))).clone())
                .bind_lvalue_const(),
        )
    });
    assert!(
        (((CxxVector::size((row.as_pointer()).bind_lvalue_const()) == 6_usize)
            && (((CxxVector::element((row.as_pointer()).bind_lvalue(), (3_usize))).as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__v| (decay_copy(
                    Ptr::<Box<[i8]>>::from_string_literal(b"text").bind_lvalue_const()
                ))
                .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s))))
            && (((CxxVector::element((row.as_pointer()).bind_lvalue(), (4_usize))).as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__v| (decay_copy(
                    Ptr::<Box<[i8]>>::from_string_literal(b"next").bind_lvalue_const()
                ))
                .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s))))
    );
    assert!(
        ((((CxxVector::element((row.as_pointer()).bind_lvalue(), (5_usize))).as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__v| (decay_copy(
                Ptr::<Box<[i8]>>::from_string_literal(b"text").bind_lvalue_const()
            ))
            .with_c_str(|__s| __v[..__v.len().saturating_sub(1)] == *__s)))
            && (((CxxVector::element((row.as_pointer()).bind_lvalue(), (5_usize))).as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__v| __v.len() - 1)
                == 4_usize))
    );
    return 0;
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Vec<CxxVector<Vec<i8>>>>, (), OrphanRuleMarker>
    for Vec<CxxVector<Vec<i8>>>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<CxxVector<Vec<i8>>>>>,
        mut p: Ptr<Vec<CxxVector<Vec<i8>>>>,
        __args: (),
    ) {
        let () = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Vec<CxxVector<Vec<i8>>>>();
            (__p.clone()).write(Vec::new());
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<CxxVector<Vec<i8>>>, (), OrphanRuleMarker>
    for CxxVector<Vec<i8>>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxVector<Vec<i8>>>>,
        mut p: Ptr<CxxVector<Vec<i8>>>,
        __args: (),
    ) {
        let () = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<CxxVector<Vec<i8>>>();
            Constructor::construct((__p.clone()), ());
            __p
        });
    }
}
pub fn __cpp2rust_init_globals() {}
