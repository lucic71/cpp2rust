#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<S>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const S);
        if (((*this).v) < ((*o).v)) {
            return (*(((&raw const libcc2rs::STRONG_ORDERING_LESS).bind_lvalue_const()).as_ptr()
                as *const libcc2rs::StrongOrdering));
        }
        if (((*this).v) > ((*o).v)) {
            return (*(((&raw const libcc2rs::STRONG_ORDERING_GREATER).bind_lvalue_const()).as_ptr()
                as *const libcc2rs::StrongOrdering));
        }
        return (*(((&raw const libcc2rs::STRONG_ORDERING_EQUAL).bind_lvalue_const()).as_ptr()
            as *const libcc2rs::StrongOrdering));
    }
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = (this.as_ptr() as *const S);
        return (((*this).v) == ((*o).v));
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Defaulted {
    pub n: i32,
}
impl Defaulted {
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<Defaulted>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const Defaulted);
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).n), &((*_a0).n)));
            if !(libcc2rs::is_eq((cmp))) {
                return cmp;
            }
        }
        return (*(((&raw const libcc2rs::STRONG_ORDERING_EQUAL).bind_lvalue_const()).as_ptr()
            as *const libcc2rs::StrongOrdering));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<Defaulted>>,
    ) -> bool {
        let this = (this.as_ptr() as *const Defaulted);
        return (((*this).n) == ((*_a0).n));
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Descending {
    pub n: i32,
}
impl Descending {
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<Descending>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const Descending);
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*o).n), &((*this).n)));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<Descending>>,
    ) -> bool {
        let this = (this.as_ptr() as *const Descending);
        return (((*this).n) == ((*o).n));
    }
}
pub unsafe fn min_max_three_way_0() {
    let mut a: Defaulted = Defaulted { n: 1 };
    let mut b: Defaulted = Defaulted { n: 2 };
    assert!(
        ((((*(({
            let __a = (&mut a).bind_lvalue_const().as_const_ptr();
            let __b = (&mut b).bind_lvalue_const().as_const_ptr();
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        })
        .as_ptr() as *const Defaulted))
            .n)
            == (2))
            && (((*(({
                let __a = (&mut a).bind_lvalue_const().as_const_ptr();
                let __b = (&mut b).bind_lvalue_const().as_const_ptr();
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b.bind_lvalue_const()
                } else {
                    __a.bind_lvalue_const()
                }
            })
            .as_ptr() as *const Defaulted))
                .n)
                == (1)))
    );
    let mut c: Descending = Descending { n: 1 };
    let mut d: Descending = Descending { n: 2 };
    assert!(
        ((((*(({
            let __a = (&mut c).bind_lvalue_const().as_const_ptr();
            let __b = (&mut d).bind_lvalue_const().as_const_ptr();
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        })
        .as_ptr() as *const Descending))
            .n)
            == (1))
            && (((*(({
                let __a = (&mut c).bind_lvalue_const().as_const_ptr();
                let __b = (&mut d).bind_lvalue_const().as_const_ptr();
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b.bind_lvalue_const()
                } else {
                    __a.bind_lvalue_const()
                }
            })
            .as_ptr() as *const Descending))
                .n)
                == (2)))
    );
    let mut e: CxxArray<Descending, 2> = {
        temporary!(__tmp_0: [ Descending ; 2] = ZeroInitialization::zero_init());
        CxxArray {
            elems: (temporary!(__tmp_0 = [Descending { n: 1 }, Descending { n: 2 },]))
                .bind_rvalue()
                .as_ptr()
                .read(),
        }
    };
    let mut f: CxxArray<Descending, 2> = {
        temporary!(__tmp_1: [ Descending ; 2] = ZeroInitialization::zero_init());
        CxxArray {
            elems: (temporary!(__tmp_1 = [Descending { n: 1 }, Descending { n: 3 },]))
                .bind_rvalue()
                .as_ptr()
                .read(),
        }
    };
    assert!(
        ((((*(((&raw const (*(({
            let __a = (&mut e).bind_lvalue_const().as_const_ptr();
            let __b = (&mut f).bind_lvalue_const().as_const_ptr();
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        })
        .as_ptr() as *const CxxArray<Descending, 2>)
            .bind_lvalue_const()
            .as_const_ptr())
        .elems[(1_usize)])
            .bind_lvalue_const())
        .as_ptr() as *const Descending))
            .n)
            == (2))
            && (((*(((&raw const (*(({
                let __a = (&mut e).bind_lvalue_const().as_const_ptr();
                let __b = (&mut f).bind_lvalue_const().as_const_ptr();
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b.bind_lvalue_const()
                } else {
                    __a.bind_lvalue_const()
                }
            })
            .as_ptr() as *const CxxArray<Descending, 2>)
                .bind_lvalue_const()
                .as_const_ptr())
            .elems[(1_usize)])
                .bind_lvalue_const())
            .as_ptr() as *const Descending))
                .n)
                == (3)))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: S = S { v: 1 };
    let mut b: S = S { v: 2 };
    assert!(
        (libcc2rs::is_lt(
            (S::operator_cmp(
                LvalueRef::bind(&raw const a),
                <LvalueRef<Const<S>>>::bind(&b),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            (S::operator_cmp(
                LvalueRef::bind(&raw const b),
                <LvalueRef<Const<S>>>::bind(&a),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_lteq(
            (S::operator_cmp(
                LvalueRef::bind(&raw const a),
                <LvalueRef<Const<S>>>::bind(&b),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_gteq(
            (S::operator_cmp(
                LvalueRef::bind(&raw const b),
                <LvalueRef<Const<S>>>::bind(&a),
            ))
        ))
    );
    assert!(
        (!(S::operator_eq(
            LvalueRef::bind(&raw const a),
            <LvalueRef<Const<S>>>::bind(&b),
        )))
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                (S::operator_cmp(
                    LvalueRef::bind(&raw const a),
                    <LvalueRef<Const<S>>>::bind(&b),
                )),
            );
            let __b = libcc2rs::PartialOrdering::from(
                (*(((&raw const libcc2rs::STRONG_ORDERING_LESS).bind_lvalue_const()).as_ptr()
                    as *const libcc2rs::StrongOrdering)),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    min_max_three_way_0();
    return 0;
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Defaulted {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(libcc2rs::is_lt(
            (Self::operator_cmp(LvalueRef::bind(&raw const (*a)), (b).bind_lvalue_const())),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Descending {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(libcc2rs::is_lt(
            (Self::operator_cmp(LvalueRef::bind(&raw const (*a)), (b).bind_lvalue_const())),
        ));
    }
}
impl IsThreeWayComparable for Descending {
    type Type = TrueType;
}
impl ThreeWayComparable for Descending {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<Self>>,
    ) -> libcc2rs::StrongOrdering {
        Self::operator_cmp(LvalueRef::bind(&raw const (*a)), (b).bind_lvalue_const())
    }
}
impl GreaterThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Descending {
    type GreaterResult = bool;
    unsafe fn greater(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(libcc2rs::is_gt(
            (Self::operator_cmp(LvalueRef::bind(&raw const (*a)), (b).bind_lvalue_const())),
        ));
    }
}
impl LessEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Descending {
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut bool,
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<Self>>,
    ) {
        __return.write(libcc2rs::is_lteq(
            (Self::operator_cmp(LvalueRef::bind(&raw const (*a)), (b).bind_lvalue_const())),
        ));
    }
}
impl GreaterEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Descending {
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut bool,
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<Self>>,
    ) {
        __return.write(libcc2rs::is_gteq(
            (Self::operator_cmp(LvalueRef::bind(&raw const (*a)), (b).bind_lvalue_const())),
        ));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Descending {
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(Self::operator_eq(
            LvalueRef::bind(&raw const (*a)),
            (b).bind_lvalue_const(),
        ));
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Descending {
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return
            .write(!(Self::operator_eq(LvalueRef::bind(&raw const (*a)), (b).bind_lvalue_const())));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
