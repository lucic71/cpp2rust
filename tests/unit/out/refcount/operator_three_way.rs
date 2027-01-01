extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl S {
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<S>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_pointer();
        if ({ this.with(|__s| __s.v) } < { o.with(|__s| __s.v) }) {
            return (*(libcc2rs::strong_ordering_less())
                .as_pointer()
                .upgrade()
                .deref());
        }
        if ({ this.with(|__s| __s.v) } > { o.with(|__s| __s.v) }) {
            return (*(libcc2rs::strong_ordering_greater())
                .as_pointer()
                .upgrade()
                .deref());
        }
        return (*(libcc2rs::strong_ordering_equal())
            .as_pointer()
            .upgrade()
            .deref());
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = this.as_pointer();
        return ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) });
    }
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Defaulted {
    #[offset(0)]
    pub n: i32,
}
impl Defaulted {
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<Defaulted>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_pointer();
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(this.with(|__s| __s.n)), &(_a0.with(|__s| __s.n))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        return (*(libcc2rs::strong_ordering_equal())
            .as_pointer()
            .upgrade()
            .deref());
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Defaulted>>) -> bool {
        let this = this.as_pointer();
        return ({ this.with(|__s| __s.n) } == { _a0.with(|__s| __s.n) });
    }
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Descending {
    #[offset(0)]
    pub n: i32,
}
impl Descending {
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<Descending>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_pointer();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(o.with(|__s| __s.n)),
            &(this.with(|__s| __s.n)),
        ));
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Descending>>) -> bool {
        let this = this.as_pointer();
        return ({ this.with(|__s| __s.n) } == { o.with(|__s| __s.n) });
    }
}
pub fn min_max_three_way_0() {
    let a: Value<Defaulted> = Rc::new(RefCell::new(Defaulted { n: 1 }));
    let b: Value<Defaulted> = Rc::new(RefCell::new(Defaulted { n: 2 }));
    assert!(
        ((({
            let __a = (a.as_pointer()).bind_lvalue_const().as_pointer();
            let __b = (b.as_pointer()).bind_lvalue_const().as_pointer();
            if LessThanComparable::is_less(
                __a.clone().bind_lvalue_const(),
                __b.clone().bind_lvalue_const(),
            ) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        })
        .as_pointer()
        .with(|__s| __s.n)
            == 2)
            && (({
                let __a = (a.as_pointer()).bind_lvalue_const().as_pointer();
                let __b = (b.as_pointer()).bind_lvalue_const().as_pointer();
                if LessThanComparable::is_less(
                    __b.clone().bind_lvalue_const(),
                    __a.clone().bind_lvalue_const(),
                ) {
                    __b.bind_lvalue_const()
                } else {
                    __a.bind_lvalue_const()
                }
            })
            .as_pointer()
            .with(|__s| __s.n)
                == 1))
    );
    let c: Value<Descending> = Rc::new(RefCell::new(Descending { n: 1 }));
    let d: Value<Descending> = Rc::new(RefCell::new(Descending { n: 2 }));
    assert!(
        ((({
            let __a = (c.as_pointer()).bind_lvalue_const().as_pointer();
            let __b = (d.as_pointer()).bind_lvalue_const().as_pointer();
            if LessThanComparable::is_less(
                __a.clone().bind_lvalue_const(),
                __b.clone().bind_lvalue_const(),
            ) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        })
        .as_pointer()
        .with(|__s| __s.n)
            == 1)
            && (({
                let __a = (c.as_pointer()).bind_lvalue_const().as_pointer();
                let __b = (d.as_pointer()).bind_lvalue_const().as_pointer();
                if LessThanComparable::is_less(
                    __b.clone().bind_lvalue_const(),
                    __a.clone().bind_lvalue_const(),
                ) {
                    __b.bind_lvalue_const()
                } else {
                    __a.bind_lvalue_const()
                }
            })
            .as_pointer()
            .with(|__s| __s.n)
                == 2))
    );
    let e: Value<CxxArray<Descending, 2>> = {
        temporary!(__tmp_0: Value<Box<[ Descending ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        Rc::new(RefCell::new(CxxArray {
            elems: (temporary!(
                __tmp_0 = Rc::new(RefCell::new(Box::<[_]>::from([
                    Descending { n: 1 },
                    Descending { n: 2 },
                ])))
            ))
            .bind_rvalue()
            .as_pointer()
            .with_mut(std::mem::take),
        }))
    };
    let f: Value<CxxArray<Descending, 2>> = {
        temporary!(__tmp_1: Value<Box<[ Descending ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        Rc::new(RefCell::new(CxxArray {
            elems: (temporary!(
                __tmp_1 = Rc::new(RefCell::new(Box::<[_]>::from([
                    Descending { n: 1 },
                    Descending { n: 3 },
                ])))
            ))
            .bind_rvalue()
            .as_pointer()
            .with_mut(std::mem::take),
        }))
    };
    assert!(
        (((CxxArray::data(
            &(({
                let __a = (e.as_pointer()).bind_lvalue_const().as_pointer();
                let __b = (f.as_pointer()).bind_lvalue_const().as_pointer();
                if LessThanComparable::is_less(
                    __a.clone().bind_lvalue_const(),
                    __b.clone().bind_lvalue_const(),
                ) {
                    __b.bind_lvalue_const()
                } else {
                    __a.bind_lvalue_const()
                }
            })
            .as_pointer())
            .bind_lvalue_const()
            .as_pointer()
        )
        .offset((1_usize))
        .bind_lvalue_const())
        .as_pointer()
        .with(|__s| __s.n)
            == 2)
            && ((CxxArray::data(
                &(({
                    let __a = (e.as_pointer()).bind_lvalue_const().as_pointer();
                    let __b = (f.as_pointer()).bind_lvalue_const().as_pointer();
                    if LessThanComparable::is_less(
                        __b.clone().bind_lvalue_const(),
                        __a.clone().bind_lvalue_const(),
                    ) {
                        __b.bind_lvalue_const()
                    } else {
                        __a.bind_lvalue_const()
                    }
                })
                .as_pointer())
                .bind_lvalue_const()
                .as_pointer()
            )
            .offset((1_usize))
            .bind_lvalue_const())
            .as_pointer()
            .with(|__s| __s.n)
                == 3))
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<S> = Rc::new(RefCell::new(S { v: 1 }));
    let b: Value<S> = Rc::new(RefCell::new(S { v: 2 }));
    assert!(
        (libcc2rs::is_lt(
            ({
                S::operator_cmp(
                    LvalueRef::bind(a.as_pointer()),
                    <LvalueRef<Const<S>>>::bind(b.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            ({
                S::operator_cmp(
                    LvalueRef::bind(b.as_pointer()),
                    <LvalueRef<Const<S>>>::bind(a.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_lteq(
            ({
                S::operator_cmp(
                    LvalueRef::bind(a.as_pointer()),
                    <LvalueRef<Const<S>>>::bind(b.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_gteq(
            ({
                S::operator_cmp(
                    LvalueRef::bind(b.as_pointer()),
                    <LvalueRef<Const<S>>>::bind(a.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (!({
            S::operator_eq(
                LvalueRef::bind(a.as_pointer()),
                <LvalueRef<Const<S>>>::bind(b.as_pointer()),
            )
        }))
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    S::operator_cmp(
                        LvalueRef::bind(a.as_pointer()),
                        <LvalueRef<Const<S>>>::bind(b.as_pointer()),
                    )
                }),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::strong_ordering_less())
                        .as_pointer()
                        .upgrade()
                        .deref())
                }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    ({ min_max_three_way_0() });
    return 0;
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Defaulted {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(libcc2rs::is_lt(
            ({
                Self::operator_cmp(
                    LvalueRef::bind((a.as_pointer()).clone()),
                    ((b).clone()).bind_lvalue_const(),
                )
            }),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Descending {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(libcc2rs::is_lt(
            ({
                Self::operator_cmp(
                    LvalueRef::bind((a.as_pointer()).clone()),
                    ((b).clone()).bind_lvalue_const(),
                )
            }),
        ));
    }
}
impl IsThreeWayComparable for Descending {
    type Type = TrueType;
}
impl ThreeWayComparable for Descending {
    type Category = libcc2rs::StrongOrdering;
    fn three_way(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) -> libcc2rs::StrongOrdering {
        ({
            Self::operator_cmp(
                LvalueRef::bind((a.as_pointer()).clone()),
                ((b).clone()).bind_lvalue_const(),
            )
        })
    }
}
impl GreaterThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Descending {
    type GreaterResult = bool;
    fn greater(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(libcc2rs::is_gt(
            ({
                Self::operator_cmp(
                    LvalueRef::bind((a.as_pointer()).clone()),
                    ((b).clone()).bind_lvalue_const(),
                )
            }),
        ));
    }
}
impl LessEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Descending {
    type LessEqualResult = bool;
    fn less_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(libcc2rs::is_lteq(
            ({
                Self::operator_cmp(
                    LvalueRef::bind((a.as_pointer()).clone()),
                    ((b).clone()).bind_lvalue_const(),
                )
            }),
        ));
    }
}
impl GreaterEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Descending {
    type GreaterEqualResult = bool;
    fn greater_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(libcc2rs::is_gteq(
            ({
                Self::operator_cmp(
                    LvalueRef::bind((a.as_pointer()).clone()),
                    ((b).clone()).bind_lvalue_const(),
                )
            }),
        ));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Descending {
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(
            ({
                Self::operator_eq(
                    LvalueRef::bind((a.as_pointer()).clone()),
                    ((b).clone()).bind_lvalue_const(),
                )
            }),
        );
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Descending {
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(
            !({
                Self::operator_eq(
                    LvalueRef::bind((a.as_pointer()).clone()),
                    ((b).clone()).bind_lvalue_const(),
                )
            }),
        );
    }
}
pub fn __cpp2rust_init_globals() {}
