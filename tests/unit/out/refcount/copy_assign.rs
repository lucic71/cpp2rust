extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static assigns_0: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(CppRecord, Destructible, TriviallyDestructible, MoveAssignable)]
#[byte_size(8)]
pub struct Partial {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub keep: i32,
}
impl Partial {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32, mut keep: i32) {
        field!(this, v).write(v);
        field!(this, keep).write(keep);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Partial>>) {
        field!(this, v).write(o.with(|__s| __s.v));
        field!(this, keep).write(o.with(|__s| __s.keep));
    }
}
impl CopyAssignable for Partial {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<Partial>>) -> LvalueRef<Partial> {
        let this = this.as_pointer();
        if (this == (o.as_pointer())) {
            return <LvalueRef<Partial>>::bind((this).clone());
        }
        field!(this, v).write(o.with(|__s| __s.v));
        (*assigns_0.with(Value::clone).borrow_mut()).prefix_inc();
        return <LvalueRef<Partial>>::bind((this).clone());
    }
}
#[derive(
    Copy,
    Clone,
    CppRecord,
    VaArg,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
#[byte_size(4)]
pub struct NonConstAssign {
    #[offset(0)]
    pub mark: i32,
}
impl NonConstAssign {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn operator_assign_2(
        this: LvalueRef<Self>,
        o: LvalueRef<NonConstAssign>,
    ) -> LvalueRef<NonConstAssign> {
        let this = this.as_pointer();
        field!(this, mark).write((o.with(|__s| __s.mark) + 1));
        return <LvalueRef<NonConstAssign>>::bind((this).clone());
    }
    pub fn operator_assign_3(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<NonConstAssign>>,
    ) -> LvalueRef<NonConstAssign> {
        let this = this.as_pointer();
        field!(this, mark).write((o.with(|__s| __s.mark) + 10));
        return <LvalueRef<NonConstAssign>>::bind((this).clone());
    }
}
impl Default for NonConstAssign {
    fn default() -> Self {
        { NonConstAssign { mark: 0 } }
    }
}
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, MoveAssignable)]
#[byte_size(4)]
pub struct RefQualified {
    #[offset(0)]
    pub mark: i32,
}
impl RefQualified {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl CopyAssignable for RefQualified {
    fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<RefQualified>>,
    ) -> LvalueRef<RefQualified> {
        let this = this.as_pointer();
        field!(this, mark).write((o.with(|__s| __s.mark) + 1));
        return <LvalueRef<RefQualified>>::bind((this).clone());
    }
}
impl Default for RefQualified {
    fn default() -> Self {
        { RefQualified { mark: 0 } }
    }
}
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Partial,
    #[offset(8)]
    #[byte_size(16)]
    #[array_len(2)]
    pub arr: Box<[Partial]>,
}
impl Holder {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Holder>>) {
        Partial::constructor_2(
            field_ptr!(this, p),
            <LvalueRef<Const<Partial>>>::bind(field_ptr!(_a0.as_pointer(), p)),
        );
        for __tmp_0 in 0..2 {
            Partial::constructor_2(
                decay_copy(field_ptr!(this, arr).bind_lvalue()).offset(__tmp_0),
                <LvalueRef<Const<Partial>>>::bind(
                    decay_copy(field_ptr!(_a0.as_pointer(), arr).bind_lvalue_const())
                        .offset(__tmp_0),
                ),
            );
        }
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Holder>) {
        Partial::constructor_2(
            field_ptr!(this, p),
            <LvalueRef<Const<Partial>>>::bind(field_ptr!(_a0.as_pointer(), p)),
        );
        for __tmp_1 in 0..2 {
            Partial::constructor_2(
                decay_copy(field_ptr!(this, arr).bind_lvalue()).offset(__tmp_1),
                <LvalueRef<Const<Partial>>>::bind(
                    decay_copy(field_ptr!(_a0.as_pointer(), arr).bind_lvalue()).offset(__tmp_1),
                ),
            );
        }
    }
}
thread_local!(
    pub static copies_1: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct CopyCounted {
    #[offset(0)]
    pub v: i32,
}
impl CopyCounted {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<CopyCounted>>) {
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(12)]
pub struct HasCopyCounted {
    #[offset(0)]
    #[byte_size(4)]
    pub c: CopyCounted,
    #[offset(4)]
    #[byte_size(8)]
    #[array_len(2)]
    pub arr: Box<[CopyCounted]>,
}
impl HasCopyCounted {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<HasCopyCounted>>) {
        CopyCounted::constructor_2(
            field_ptr!(this, c),
            <LvalueRef<Const<CopyCounted>>>::bind(field_ptr!(_a0.as_pointer(), c)),
        );
        for __tmp_2 in 0..2 {
            CopyCounted::constructor_2(
                decay_copy(field_ptr!(this, arr).bind_lvalue()).offset(__tmp_2),
                <LvalueRef<Const<CopyCounted>>>::bind(
                    decay_copy(field_ptr!(_a0.as_pointer(), arr).bind_lvalue_const())
                        .offset(__tmp_2),
                ),
            );
        }
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<HasCopyCounted>) {
        CopyCounted::constructor_2(
            field_ptr!(this, c),
            <LvalueRef<Const<CopyCounted>>>::bind(field_ptr!(_a0.as_pointer(), c)),
        );
        for __tmp_3 in 0..2 {
            CopyCounted::constructor_2(
                decay_copy(field_ptr!(this, arr).bind_lvalue()).offset(__tmp_3),
                <LvalueRef<Const<CopyCounted>>>::bind(
                    decay_copy(field_ptr!(_a0.as_pointer(), arr).bind_lvalue()).offset(__tmp_3),
                ),
            );
        }
    }
}
#[derive(CppRecord, Destructible, MoveAssignable)]
#[byte_size(24)]
pub struct ExplicitOperatorCall {
    #[offset(0)]
    #[byte_size(24)]
    pub w: CxxVector<i32>,
}
impl ExplicitOperatorCall {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<ExplicitOperatorCall>>) {
        Constructor::construct(
            (field_ptr!(this, w)),
            ((field_ptr!(_a0.as_pointer(), w)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Constructor::construct((field_ptr!(this, w)), ());
    }
}
impl CopyAssignable for ExplicitOperatorCall {
    fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<ExplicitOperatorCall>>,
    ) -> LvalueRef<ExplicitOperatorCall> {
        let this = this.as_pointer();
        CopyAssignable::copy_assign(
            (field_ptr!(this, w)).bind_lvalue(),
            (field_ptr!(o.as_pointer(), w)).bind_lvalue_const(),
        );
        return <LvalueRef<ExplicitOperatorCall>>::bind((this).clone());
    }
}
thread_local!(
    pub static swap_copies_2: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct Swapped {
    #[offset(0)]
    pub v: i32,
}
impl Swapped {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Swapped>>) {
        field!(this, v).write(o.with(|__s| __s.v));
        (*swap_copies_2.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn copy_assign(this: LvalueRef<Self>, o: ParameterObject<Swapped>) -> LvalueRef<Swapped> {
        let this = this.as_pointer();
        let mut t: i32 = this.with(|__s| __s.v);
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(t);
        return <LvalueRef<Swapped>>::bind((this).clone());
    }
}
impl CopyAssignable for Swapped {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        object!(
            __o,
            Swapped::constructor_2(LvalueRef::bind(src.as_pointer()))
        );
        Swapped::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        this
    }
}
impl MoveAssignable for Swapped {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            Swapped::constructor_2(LvalueRef::bind(src.as_pointer()))
        );
        Swapped::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        this
    }
}
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(4)]
pub struct HoldsSwapped {
    #[offset(0)]
    #[byte_size(4)]
    pub s: Swapped,
}
impl HoldsSwapped {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<HoldsSwapped>>) {
        Swapped::constructor_2(
            field_ptr!(this, s),
            <LvalueRef<Const<Swapped>>>::bind(field_ptr!(_a0.as_pointer(), s)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<HoldsSwapped>) {
        Swapped::constructor_2(
            field_ptr!(this, s),
            <LvalueRef<Const<Swapped>>>::bind(field_ptr!(_a0.as_pointer(), s)),
        );
    }
}
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct VoidAssign {
    #[offset(0)]
    pub x: i32,
}
impl VoidAssign {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<VoidAssign>>) {
        let this = this.as_pointer();
        field!(this, x).write((o.with(|__s| __s.x) + 5));
    }
}
impl CopyAssignable for VoidAssign {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        VoidAssign::copy_assign(this.clone(), LvalueRef::bind(src.as_pointer()));
        this
    }
}
impl MoveAssignable for VoidAssign {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        VoidAssign::copy_assign(this.clone(), LvalueRef::bind(src.as_pointer()));
        this
    }
}
impl Default for VoidAssign {
    fn default() -> Self {
        { VoidAssign { x: 0 } }
    }
}
#[derive(
    Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, Memberwise, MoveAssignable,
)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct HoldsVoidAssign {
    #[offset(0)]
    #[byte_size(4)]
    pub v: VoidAssign,
}
impl HoldsVoidAssign {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for HoldsVoidAssign {
    fn default() -> Self {
        {
            HoldsVoidAssign {
                v: <VoidAssign>::default(),
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, Partial::constructor_1(1, 100));
    object!(b, Partial::constructor_1(2, 200));
    object!(c, Partial::constructor_1(3, 300));
    <Partial as CopyAssignable>::copy_assign(
        LvalueRef::bind(a.as_pointer()),
        <LvalueRef<Const<Partial>>>::bind(b.as_pointer()),
    );
    assert!((({ (*a.borrow()).v } == 2) && ({ (*a.borrow()).keep } == 100)));
    assert!((assigns_0.with(|rc| *rc.borrow()) == 1));
    <Partial as CopyAssignable>::copy_assign(
        LvalueRef::bind(c.as_pointer()),
        (({
            <Partial as CopyAssignable>::copy_assign(
                LvalueRef::bind(a.as_pointer()),
                <LvalueRef<Const<Partial>>>::bind(b.as_pointer()),
            )
        })
        .clone())
        .bind_lvalue_const(),
    );
    assert!((({ (*c.borrow()).v } == 2) && ({ (*c.borrow()).keep } == 300)));
    assert!((assigns_0.with(|rc| *rc.borrow()) == 3));
    <Partial as CopyAssignable>::copy_assign(
        LvalueRef::bind(a.as_pointer()),
        <LvalueRef<Const<Partial>>>::bind(a.as_pointer()),
    );
    assert!((assigns_0.with(|rc| *rc.borrow()) == 3));
    {
        temporary!(__tmp_4: Value<Partial > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_4,
                Partial::constructor_1(__tmp_4.as_pointer(), 9, 900)
            );
            <Partial as CopyAssignable>::copy_assign(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(__tmp_4.as_pointer()),
            )
        })
    };
    assert!((({ (*a.borrow()).v } == 9) && ({ (*a.borrow()).keep } == 100)));
    assert!((assigns_0.with(|rc| *rc.borrow()) == 4));
    let ra: LvalueRef<Partial> = <LvalueRef<Partial>>::bind(a.as_pointer());
    <Partial as CopyAssignable>::copy_assign(
        LvalueRef::bind((ra.as_pointer()).clone()),
        <LvalueRef<Const<Partial>>>::bind(c.as_pointer()),
    );
    assert!(({ (*a.borrow()).v } == 2));
    let mut pa: Ptr<Partial> = (a.as_pointer());
    <Partial as CopyAssignable>::copy_assign(
        LvalueRef::bind((pa).clone()),
        <LvalueRef<Const<Partial>>>::bind(b.as_pointer()),
    );
    assert!(({ (*a.borrow()).v } == 2));
    assert!((assigns_0.with(|rc| *rc.borrow()) == 6));
    object!(h, (Holder), |h| {
        Partial::constructor_1(field_ptr!(h.clone(), p), 4, 40);
        {
            Partial::constructor_1(
                decay_copy(field_ptr!(h.clone(), arr).bind_lvalue()).offset(0),
                5,
                50,
            );
            Partial::constructor_1(
                decay_copy(field_ptr!(h.clone(), arr).bind_lvalue()).offset(1),
                6,
                60,
            );
        };
    });
    <Partial as CopyAssignable>::copy_assign(
        LvalueRef::bind(field_ptr!(h.as_pointer(), p)),
        <LvalueRef<Const<Partial>>>::bind(b.as_pointer()),
    );
    <Partial as CopyAssignable>::copy_assign(
        LvalueRef::bind(
            decay_copy(field_ptr!(h.as_pointer(), arr).bind_lvalue()).offset((1) as isize),
        ),
        <LvalueRef<Const<Partial>>>::bind(c.as_pointer()),
    );
    assert!((({ (*h.borrow()).p.v } == 2) && ({ (*h.borrow()).p.keep } == 40)));
    assert!(
        ((array_elem!(h.as_pointer(), arr, 1).with(|__s| __s.v) == 2)
            && (array_elem!(h.as_pointer(), arr, 1).with(|__s| __s.keep) == 60))
    );
    assert!((assigns_0.with(|rc| *rc.borrow()) == 8));
    let n: Value<NonConstAssign> = Rc::new(RefCell::new(<NonConstAssign>::default()));
    let n1: Value<NonConstAssign> = Rc::new(RefCell::new(<NonConstAssign>::default()));
    let n2: Value<NonConstAssign> = Rc::new(RefCell::new(<NonConstAssign>::default()));
    let cn: Value<NonConstAssign> = Rc::new(RefCell::new(<NonConstAssign>::default()));
    NonConstAssign::operator_assign_2(
        LvalueRef::bind(n1.as_pointer()),
        <LvalueRef<NonConstAssign>>::bind(n.as_pointer()),
    );
    NonConstAssign::operator_assign_3(
        LvalueRef::bind(n2.as_pointer()),
        <LvalueRef<Const<NonConstAssign>>>::bind(cn.as_pointer()),
    );
    assert!(({ (*n1.borrow()).mark } == 1));
    assert!(({ (*n2.borrow()).mark } == 10));
    let r: Value<RefQualified> = Rc::new(RefCell::new(<RefQualified>::default()));
    let r1: Value<RefQualified> = Rc::new(RefCell::new(<RefQualified>::default()));
    <RefQualified as CopyAssignable>::copy_assign(
        LvalueRef::bind(r1.as_pointer()),
        <LvalueRef<Const<RefQualified>>>::bind(r.as_pointer()),
    );
    assert!(({ (*r1.borrow()).mark } == 1));
    object!(h2, (Holder), |h2| {
        Partial::constructor_1(field_ptr!(h2.clone(), p), 7, 70);
        {
            Partial::constructor_1(
                decay_copy(field_ptr!(h2.clone(), arr).bind_lvalue()).offset(0),
                8,
                80,
            );
            Partial::constructor_1(
                decay_copy(field_ptr!(h2.clone(), arr).bind_lvalue()).offset(1),
                9,
                90,
            );
        };
    });
    <Holder as CopyAssignable>::copy_assign(
        LvalueRef::bind(h2.as_pointer()),
        <LvalueRef<Const<Holder>>>::bind(h.as_pointer()),
    );
    assert!((({ (*h2.borrow()).p.v } == 2) && ({ (*h2.borrow()).p.keep } == 70)));
    assert!(
        ((array_elem!(h2.as_pointer(), arr, 1).with(|__s| __s.v) == 2)
            && (array_elem!(h2.as_pointer(), arr, 1).with(|__s| __s.keep) == 90))
    );
    assert!((assigns_0.with(|rc| *rc.borrow()) == 11));
    object!(cc1, CopyCounted::constructor_1(1));
    object!(cc2, CopyCounted::constructor_1(2));
    <CopyCounted as CopyAssignable>::copy_assign(
        LvalueRef::bind(cc1.as_pointer()),
        <LvalueRef<Const<CopyCounted>>>::bind(cc2.as_pointer()),
    );
    assert!(({ (*cc1.borrow()).v } == 2));
    object!(hc1, (HasCopyCounted), |hc1| {
        CopyCounted::constructor_1(field_ptr!(hc1.clone(), c), 1);
        {
            CopyCounted::constructor_1(
                decay_copy(field_ptr!(hc1.clone(), arr).bind_lvalue()).offset(0),
                2,
            );
            CopyCounted::constructor_1(
                decay_copy(field_ptr!(hc1.clone(), arr).bind_lvalue()).offset(1),
                3,
            );
        };
    });
    object!(hc2, (HasCopyCounted), |hc2| {
        CopyCounted::constructor_1(field_ptr!(hc2.clone(), c), 4);
        {
            CopyCounted::constructor_1(
                decay_copy(field_ptr!(hc2.clone(), arr).bind_lvalue()).offset(0),
                5,
            );
            CopyCounted::constructor_1(
                decay_copy(field_ptr!(hc2.clone(), arr).bind_lvalue()).offset(1),
                6,
            );
        };
    });
    <HasCopyCounted as CopyAssignable>::copy_assign(
        LvalueRef::bind(hc1.as_pointer()),
        <LvalueRef<Const<HasCopyCounted>>>::bind(hc2.as_pointer()),
    );
    assert!(
        ((({ (*hc1.borrow()).c.v } == 4)
            && (array_elem!(hc1.as_pointer(), arr, 0).with(|__s| __s.v) == 5))
            && (array_elem!(hc1.as_pointer(), arr, 1).with(|__s| __s.v) == 6))
    );
    assert!((copies_1.with(|rc| *rc.borrow()) == 0));
    object!(e1, ExplicitOperatorCall::constructor_1());
    object!(e2, ExplicitOperatorCall::constructor_1());
    CxxVector::push_back_rvalue(
        (field_ptr!(e1.as_pointer(), w)).bind_lvalue(),
        ((Rc::new(RefCell::new(5))).as_pointer()).bind_rvalue(),
    );
    <ExplicitOperatorCall as CopyAssignable>::copy_assign(
        LvalueRef::bind(e2.as_pointer()),
        <LvalueRef<Const<ExplicitOperatorCall>>>::bind(e1.as_pointer()),
    );
    assert!(
        (((CxxVector::size((field_ptr!(e2.as_pointer(), w)).bind_lvalue_const()) == 1_usize)
            && ((CxxVector::element((field_ptr!(e2.as_pointer(), w)).bind_lvalue(), (0_usize))
                .read())
                == 5))
            && (CxxVector::size((field_ptr!(e1.as_pointer(), w)).bind_lvalue_const()) == 1_usize))
    );
    object!(sw1, Swapped::constructor_1(1));
    object!(sw2, Swapped::constructor_1(2));
    {
        temporary!(__tmp_5: Value<Swapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_5,
                Swapped::constructor_2(
                    __tmp_5.as_pointer(),
                    <LvalueRef<Const<Swapped>>>::bind(sw2.as_pointer())
                )
            );
            Swapped::copy_assign(
                LvalueRef::bind(sw1.as_pointer()),
                ParameterObject::bind(__tmp_5.as_pointer()),
            )
        })
    };
    assert!((({ (*sw1.borrow()).v } == 2) && (swap_copies_2.with(|rc| *rc.borrow()) == 1)));
    object!(hs1, (HoldsSwapped), |hs1| {
        Swapped::constructor_1(field_ptr!(hs1.clone(), s), 3);
    });
    object!(hs2, (HoldsSwapped), |hs2| {
        Swapped::constructor_1(field_ptr!(hs2.clone(), s), 4);
    });
    <HoldsSwapped as CopyAssignable>::copy_assign(
        LvalueRef::bind(hs1.as_pointer()),
        <LvalueRef<Const<HoldsSwapped>>>::bind(hs2.as_pointer()),
    );
    assert!((({ (*hs1.borrow()).s.v } == 4) && (swap_copies_2.with(|rc| *rc.borrow()) == 2)));
    let hv1: Value<HoldsVoidAssign> = Rc::new(RefCell::new(<HoldsVoidAssign>::default()));
    let hv2: Value<HoldsVoidAssign> = Rc::new(RefCell::new(<HoldsVoidAssign>::default()));
    <HoldsVoidAssign as CopyAssignable>::copy_assign(
        LvalueRef::bind(hv1.as_pointer()),
        <LvalueRef<Const<HoldsVoidAssign>>>::bind(hv2.as_pointer()),
    );
    assert!(({ (*hv1.borrow()).v.x } == 5));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = assigns_0.with(|_| ());
    let _ = copies_1.with(|_| ());
    let _ = swap_copies_2.with(|_| ());
}
