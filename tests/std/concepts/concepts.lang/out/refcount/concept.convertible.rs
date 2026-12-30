extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p1_convertible_to_Meters {
    #[offset(0)]
    pub value: i32,
}
impl p1_convertible_to_Meters {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, value).write(v);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p1_convertible_to_Celsius {
    #[offset(0)]
    pub degrees: i32,
}
impl p1_convertible_to_Celsius {
    pub fn constructor_1(this: Ptr<Self>, mut d: i32) {
        field!(this, degrees).write(d);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p1_convertible_to_Ratio {
    #[offset(0)]
    pub numerator: i32,
    #[offset(4)]
    pub denominator: i32,
}
impl p1_convertible_to_Ratio {
    pub fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_pointer();
        return (this.with(|__s| __s.numerator) / this.with(|__s| __s.denominator));
    }
}
const _: () = assert!(true, "std::convertible_to<int, Meters>");
const _: () = assert!(!(false), "!std::convertible_to<int, Celsius>");
const _: () = assert!(true, "std::convertible_to<const Ratio &, int>");
pub fn to_meters_0(mut meters: p1_convertible_to_Meters) -> p1_convertible_to_Meters {
    return meters;
}
pub fn test_1() {
    let mut meters: p1_convertible_to_Meters = ({
        to_meters_0({
            let __v: Value<p1_convertible_to_Meters> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            p1_convertible_to_Meters::constructor_1(__v.as_pointer(), 7);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
    });
    assert!((meters.value == 7));
    let ratio: Value<p1_convertible_to_Ratio> = Rc::new(RefCell::new(p1_convertible_to_Ratio {
        numerator: 8,
        denominator: 4,
    }));
    let mut value: i32 = ({ p1_convertible_to_Ratio::to_i32(LvalueRef::bind(ratio.as_pointer())) });
    assert!((value == 2));
    object!(
        converted,
        (CxxPair<p1_convertible_to_Meters, i32>),
        |converted| {
            temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_2: Value<p1_convertible_to_Ratio > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_0: Value<CxxPair<i32, p1_convertible_to_Ratio> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Constructor::construct(
                (converted.clone()),
                ((temporary!(__tmp_0, {
                    <i32 as ConstructibleFrom<_, _>>::construct_from(
                        field_ptr!((__tmp_0.as_pointer()), first),
                        (temporary!(__tmp_1 = Rc::new(RefCell::new(3)))).bind_rvalue(),
                    );
                    <p1_convertible_to_Ratio as ConstructibleFrom<_, _>>::construct_from(
                        field_ptr!((__tmp_0.as_pointer()), second),
                        (temporary!(
                            __tmp_2 = Rc::new(RefCell::new(p1_convertible_to_Ratio {
                                numerator: 10,
                                denominator: 5,
                            }))
                        ))
                        .bind_rvalue(),
                    )
                }))
                .bind_rvalue(),),
            )
        }
    );
    assert!(
        (({ (*converted.borrow()).first.value } == 3) && ({ (*converted.borrow()).second } == 2))
    );
}
pub fn test_2() {
    object!(source, (CxxPair<i32, i16>), |source| {
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            <i32 as ConstructibleFrom<_, _>>::construct_from(
                field_ptr!((source.clone()), first),
                (temporary!(__tmp_3 = Rc::new(RefCell::new(1)))).bind_rvalue(),
            );
            <i16 as ConstructibleFrom<_, _>>::construct_from(
                field_ptr!((source.clone()), second),
                (temporary!(__tmp_4 = Rc::new(RefCell::new(2)))).bind_rvalue(),
            )
        }
    });
    object!(converted, (CxxPair<i64, i32>), |converted| {
        Constructor::construct((converted.clone()), ((source.as_pointer()).bind_lvalue(),))
    });
    assert!(
        (({ (*converted.borrow()).first } == 1_i64) && ({ (*converted.borrow()).second } == 2))
    );
    object!(flags, (CxxPair<bool, f64>), |flags| {
        temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<CxxPair<i32, i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Constructor::construct(
            (flags.clone()),
            ((temporary!(__tmp_5, {
                <i32 as ConstructibleFrom<_, _>>::construct_from(
                    field_ptr!((__tmp_5.as_pointer()), first),
                    (temporary!(__tmp_6 = Rc::new(RefCell::new(3)))).bind_rvalue(),
                );
                <i32 as ConstructibleFrom<_, _>>::construct_from(
                    field_ptr!((__tmp_5.as_pointer()), second),
                    (temporary!(__tmp_7 = Rc::new(RefCell::new(4)))).bind_rvalue(),
                )
            }))
            .bind_rvalue(),),
        )
    });
    assert!((({ (*flags.borrow()).first }) && ({ (*flags.borrow()).second } == 4_f64)));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_1() });
    ({ test_2() });
    return 0;
}
impl Constructor<(RvalueRef<i32>,)> for p1_convertible_to_Meters {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        p1_convertible_to_Meters::constructor_1(__return.clone(), (args.read()));
    }
}
impl ConstructibleFrom<(Self,)> for p1_convertible_to_Ratio {
    fn construct_from(p: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            (__p.clone()).write(args.read());
            __p
        });
    }
}
impl ConversionFunction<i32> for p1_convertible_to_Ratio {
    fn convert(__return: Ptr<i32>, from: RvalueRef<Self>) {
        let from = from.as_pointer();
        __return.write(({ Self::to_i32(LvalueRef::bind((from).clone())) }));
    }
}
pub fn __cpp2rust_init_globals() {}
