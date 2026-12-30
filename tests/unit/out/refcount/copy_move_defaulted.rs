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
pub struct Inner {
    #[offset(0)]
    pub x: i32,
}
#[derive(Clone, CppRecord, VaArg, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Explicit {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    #[byte_size(4)]
    pub inner: Inner,
    #[offset(8)]
    #[byte_size(8)]
    #[array_len(2)]
    pub arr: Box<[i32]>,
}
impl Explicit {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
        field!(this, inner).write(Inner { x: (v * 10) });
        field!(this, arr).write(Box::<[_]>::from([v, (v + 1)]));
    }
}
impl Destructible for Explicit {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Implicit {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    #[byte_size(4)]
    pub inner: Inner,
    #[offset(8)]
    #[byte_size(8)]
    #[array_len(2)]
    pub arr: Box<[i32]>,
}
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct DefaultCopyUserMove {
    #[offset(0)]
    pub v: i32,
}
impl DefaultCopyUserMove {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<DefaultCopyUserMove>) {
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
    }
}
impl MoveAssignable for DefaultCopyUserMove {
    fn move_assign(
        this: LvalueRef<Self>,
        o: RvalueRef<DefaultCopyUserMove>,
    ) -> LvalueRef<DefaultCopyUserMove> {
        let this = this.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
        return <LvalueRef<DefaultCopyUserMove>>::bind((this).clone());
    }
}
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(4)]
pub struct UserCopyDefaultMove {
    #[offset(0)]
    pub v: i32,
}
impl UserCopyDefaultMove {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<UserCopyDefaultMove>>) {
        field!(this, v).write((o.with(|__s| __s.v) + 100));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<UserCopyDefaultMove>) {
        field!(this, v).write({ (*_a0.upgrade().deref()).v });
    }
}
impl CopyAssignable for UserCopyDefaultMove {
    fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<UserCopyDefaultMove>>,
    ) -> LvalueRef<UserCopyDefaultMove> {
        let this = this.as_pointer();
        field!(this, v).write((o.with(|__s| __s.v) + 100));
        return <LvalueRef<UserCopyDefaultMove>>::bind((this).clone());
    }
}
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(64)]
pub struct Buffer {
    #[offset(0)]
    #[byte_size(24)]
    pub data: CxxVector<i32>,
    #[offset(24)]
    #[byte_size(24)]
    pub rows: CxxVector<CxxVector<i32>>,
    #[offset(48)]
    pub n: i32,
    #[offset(52)]
    #[byte_size(8)]
    #[array_len(2)]
    pub arr: Box<[i32]>,
}
impl Buffer {
    pub fn constructor_1(this: Ptr<Self>, n: i32) {
        let n: Value<i32> = Rc::new(RefCell::new(n));
        Constructor::construct(
            (field_ptr!(this, data)),
            (
                ({ ((*n.borrow()) as usize) }),
                (n.as_pointer()).bind_lvalue_const(),
            ),
        );
        Constructor::construct((field_ptr!(this, rows)), ());
        field!(this, n).write((*n.borrow()));
        field!(this, arr).write(Box::<[_]>::from([(*n.borrow()), ((*n.borrow()) + 1)]));
        CxxVector::push_back(
            (field_ptr!(this, rows)).bind_lvalue(),
            (field_ptr!(this, data)).bind_lvalue_const(),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Buffer>) {
        Constructor::construct(
            (field_ptr!(this, data)),
            ((field_ptr!(_a0.as_pointer(), data)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, rows)),
            ((field_ptr!(_a0.as_pointer(), rows)).bind_rvalue(),),
        );
        field!(this, n).write({ (*_a0.upgrade().deref()).n });
        field!(this, arr).write(Box::<[_]>::from(std::array::from_fn::<_, 2, _>(
            |__i: usize| (*_a0.upgrade().deref()).arr[(__i) as usize],
        )));
    }
}
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(48)]
pub struct Owner {
    #[offset(0)]
    #[byte_size(24)]
    pub data: CxxVector<i32>,
    #[offset(24)]
    pub n: i32,
    #[offset(28)]
    #[byte_size(8)]
    #[array_len(2)]
    pub arr: Box<[i32]>,
    #[offset(40)]
    #[byte_size(8)]
    pub p: Option<Value<i32>>,
}
impl Owner {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Owner>) {
        Constructor::construct(
            (field_ptr!(this, data)),
            ((field_ptr!(_a0.as_pointer(), data)).bind_rvalue(),),
        );
        field!(this, n).write({ (*_a0.upgrade().deref()).n });
        field!(this, arr).write(Box::<[_]>::from(std::array::from_fn::<_, 2, _>(
            |__i: usize| (*_a0.upgrade().deref()).arr[(__i) as usize],
        )));
        (field_ptr!(this, p)).write(
            (field_ptr!(_a0.as_pointer(), p))
                .bind_rvalue()
                .as_pointer()
                .with_mut(Option::take),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Constructor::construct((field_ptr!(this, data)), ());
        field!(this, n).write(0_i32);
        field!(this, arr).write((0..2).map(|_| 0_i32).collect::<Box<[i32]>>());
        (field_ptr!(this, p)).write(None);
    }
}
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Copyable {
    #[offset(0)]
    #[byte_size(24)]
    pub data: CxxVector<i32>,
}
impl Copyable {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Copyable>>) {
        Constructor::construct(
            (field_ptr!(this, data)),
            ((field_ptr!(_a0.as_pointer(), data)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Copyable>) {
        Constructor::construct(
            (field_ptr!(this, data)),
            ((field_ptr!(_a0.as_pointer(), data)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Constructor::construct((field_ptr!(this, data)), ());
    }
}
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(4)]
    pub inner: Inner,
    #[offset(4)]
    #[byte_size(16)]
    pub e: Explicit,
    #[offset(24)]
    #[byte_size(8)]
    pub p: Option<Value<i32>>,
}
impl Holder {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, inner).write(Inner { x: v });
        Explicit::constructor_1(field_ptr!(this, e), v);
        (field_ptr!(this, p)).write(None);
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Holder>) {
        field!(this, inner).write({ (*_a0.upgrade().deref()).inner });
        field!(this, e).write({ (*_a0.upgrade().deref()).e.clone() });
        (field_ptr!(this, p)).write(
            (field_ptr!(_a0.as_pointer(), p))
                .bind_rvalue()
                .as_pointer()
                .with_mut(Option::take),
        );
    }
}
pub fn same_0(a: LvalueRef<Const<Explicit>>, b: LvalueRef<Const<Explicit>>) -> bool {
    return ((({ a.with(|__s| __s.v) } == { b.with(|__s| __s.v) })
        && ({ a.with(|__s| __s.inner.x) } == { b.with(|__s| __s.inner.x) }))
        && ({ (array_elem!(a.as_pointer(), arr, 0).read()) } == {
            (array_elem!(b.as_pointer(), arr, 0).read())
        }))
        && ({ (array_elem!(a.as_pointer(), arr, 1).read()) } == {
            (array_elem!(b.as_pointer(), arr, 1).read())
        });
}
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct SeesThis {
    #[offset(0)]
    #[byte_size(8)]
    pub self_: Ptr<SeesThis>,
}
impl SeesThis {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl CopyAssignable for SeesThis {
    fn copy_assign(this: LvalueRef<Self>, _a0: LvalueRef<Const<SeesThis>>) -> LvalueRef<SeesThis> {
        let this = this.as_pointer();
        field!(this, self_).write((this).clone());
        return <LvalueRef<SeesThis>>::bind((this).clone());
    }
}
impl MoveAssignable for SeesThis {
    fn move_assign(this: LvalueRef<Self>, _a0: RvalueRef<SeesThis>) -> LvalueRef<SeesThis> {
        let this = this.as_pointer();
        field!(this, self_).write((this).clone());
        return <LvalueRef<SeesThis>>::bind((this).clone());
    }
}
impl Default for SeesThis {
    fn default() -> Self {
        {
            SeesThis {
                self_: Ptr::<SeesThis>::null(),
            }
        }
    }
}
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct HasSeesThis {
    #[offset(0)]
    #[byte_size(8)]
    pub s: SeesThis,
    #[offset(8)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
}
impl HasSeesThis {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, s).write(<SeesThis>::default());
        Constructor::construct((field_ptr!(this, v)), ());
    }
}
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct Counted_int_ {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub moves: i32,
}
impl Counted_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, o: RvalueRef<Counted_int_>) {
        field!(this, v).write(o.with(|__s| __s.v));
        field!(this, moves).write((o.with(|__s| __s.moves) + 1));
    }
}
impl MoveAssignable for Counted_int_ {
    fn move_assign(this: LvalueRef<Self>, o: RvalueRef<Counted_int_>) -> LvalueRef<Counted_int_> {
        let this = this.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(this, moves).write((o.with(|__s| __s.moves) + 1));
        return <LvalueRef<Counted_int_>>::bind((this).clone());
    }
}
impl Default for Counted_int_ {
    fn default() -> Self {
        { Counted_int_ { v: 0_i32, moves: 0 } }
    }
}
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct HasCounted {
    #[offset(0)]
    #[byte_size(8)]
    pub c: Counted_int_,
    #[offset(8)]
    #[byte_size(24)]
    pub w: CxxVector<i32>,
}
impl HasCounted {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<HasCounted>) {
        Counted_int_::constructor_2(
            field_ptr!(this, c),
            <RvalueRef<Counted_int_>>::bind(field_ptr!(_a0.as_pointer(), c)),
        );
        Constructor::construct(
            (field_ptr!(this, w)),
            ((field_ptr!(_a0.as_pointer(), w)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, c).write(<Counted_int_>::default());
        Constructor::construct((field_ptr!(this, w)), ());
    }
}
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct CtorSeesThis {
    #[offset(0)]
    #[byte_size(8)]
    pub self_: Ptr<CtorSeesThis>,
    #[offset(8)]
    pub id: i32,
}
impl CtorSeesThis {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, self_).write((this).clone());
        field!(this, id).write(0);
    }
    pub fn constructor_2(this: Ptr<Self>, mut id: i32) {
        CtorSeesThis::constructor_1(this.clone());
        field!(this, id).write(id);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<CtorSeesThis>>) {
        field!(this, self_).write((this).clone());
        field!(this, id).write(0);
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<CtorSeesThis>) {
        field!(this, self_).write((this).clone());
        field!(this, id).write(0);
    }
}
impl CopyAssignable for CtorSeesThis {
    fn copy_assign(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<CtorSeesThis>>,
    ) -> LvalueRef<CtorSeesThis> {
        let this = this.as_pointer();
        return <LvalueRef<CtorSeesThis>>::bind((this).clone());
    }
}
impl MoveAssignable for CtorSeesThis {
    fn move_assign(this: LvalueRef<Self>, _a0: RvalueRef<CtorSeesThis>) -> LvalueRef<CtorSeesThis> {
        let this = this.as_pointer();
        return <LvalueRef<CtorSeesThis>>::bind((this).clone());
    }
}
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct HasCtorSeesThis {
    #[offset(0)]
    #[byte_size(16)]
    pub x: CtorSeesThis,
    #[offset(16)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
}
impl HasCtorSeesThis {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<HasCtorSeesThis>>) {
        CtorSeesThis::constructor_3(
            field_ptr!(this, x),
            <LvalueRef<Const<CtorSeesThis>>>::bind(field_ptr!(_a0.as_pointer(), x)),
        );
        Constructor::construct(
            (field_ptr!(this, v)),
            ((field_ptr!(_a0.as_pointer(), v)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<HasCtorSeesThis>) {
        CtorSeesThis::constructor_4(
            field_ptr!(this, x),
            <RvalueRef<CtorSeesThis>>::bind(field_ptr!(_a0.as_pointer(), x)),
        );
        Constructor::construct(
            (field_ptr!(this, v)),
            ((field_ptr!(_a0.as_pointer(), v)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CtorSeesThis::constructor_1(field_ptr!(this, x));
        Constructor::construct((field_ptr!(this, v)), ());
    }
}
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct InitsCtorSeesThis {
    #[offset(0)]
    #[byte_size(16)]
    pub x: CtorSeesThis,
    #[offset(16)]
    #[byte_size(16)]
    pub y: CtorSeesThis,
}
impl InitsCtorSeesThis {
    pub fn constructor_1(this: Ptr<Self>) {
        CtorSeesThis::constructor_2(field_ptr!(this, x), 1);
        CtorSeesThis::constructor_2(field_ptr!(this, y), 2);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<InitsCtorSeesThis>>) {
        CtorSeesThis::constructor_3(
            field_ptr!(this, x),
            <LvalueRef<Const<CtorSeesThis>>>::bind(field_ptr!(_a0.as_pointer(), x)),
        );
        CtorSeesThis::constructor_3(
            field_ptr!(this, y),
            <LvalueRef<Const<CtorSeesThis>>>::bind(field_ptr!(_a0.as_pointer(), y)),
        );
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<InitsCtorSeesThis>) {
        CtorSeesThis::constructor_4(
            field_ptr!(this, x),
            <RvalueRef<CtorSeesThis>>::bind(field_ptr!(_a0.as_pointer(), x)),
        );
        CtorSeesThis::constructor_4(
            field_ptr!(this, y),
            <RvalueRef<CtorSeesThis>>::bind(field_ptr!(_a0.as_pointer(), y)),
        );
    }
}
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(24)]
pub struct OutOfLineDefaulted {
    #[offset(0)]
    #[byte_size(16)]
    pub x: CtorSeesThis,
    #[offset(16)]
    pub v: i32,
}
impl OutOfLineDefaulted {
    pub fn construct(this: Ptr<Self>) {
        CtorSeesThis::constructor_1(field_ptr!(this, x));
        field!(this, v).write(1);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<OutOfLineDefaulted>>) {
        CtorSeesThis::constructor_3(
            field_ptr!(this, x),
            <LvalueRef<Const<CtorSeesThis>>>::bind(field_ptr!(_a0.as_pointer(), x)),
        );
        field!(this, v).write(_a0.with(|__s| __s.v));
    }
}
impl OutOfLineDefaulted {}
impl OutOfLineDefaulted {}
#[derive(CppRecord, Destructible)]
#[byte_size(40)]
pub struct OutOfLineAssign {
    #[offset(0)]
    #[byte_size(8)]
    pub s: SeesThis,
    #[offset(8)]
    pub v: i32,
    #[offset(16)]
    #[byte_size(24)]
    pub w: CxxVector<i32>,
}
impl OutOfLineAssign {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, s).write(<SeesThis>::default());
        field!(this, v).write(1);
        Constructor::construct((field_ptr!(this, w)), ());
    }
}
impl CopyAssignable for OutOfLineAssign {
    fn copy_assign(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<OutOfLineAssign>>,
    ) -> LvalueRef<OutOfLineAssign> {
        let this = this.as_pointer();
        ({
            <SeesThis as CopyAssignable>::copy_assign(
                LvalueRef::bind(field_ptr!(this, s)),
                <LvalueRef<Const<SeesThis>>>::bind(field_ptr!(_a0.as_pointer(), s)),
            )
        });
        field!(this, v).write(_a0.with(|__s| __s.v));
        CopyAssignable::copy_assign(
            (field_ptr!(this, w)).bind_lvalue(),
            (field_ptr!(_a0.as_pointer(), w)).bind_lvalue_const(),
        );
        return <LvalueRef<OutOfLineAssign>>::bind((this).clone());
    }
}
impl MoveAssignable for OutOfLineAssign {
    fn move_assign(
        this: LvalueRef<Self>,
        _a0: RvalueRef<OutOfLineAssign>,
    ) -> LvalueRef<OutOfLineAssign> {
        let this = this.as_pointer();
        ({
            <SeesThis as MoveAssignable>::move_assign(
                LvalueRef::bind(field_ptr!(this, s)),
                <RvalueRef<SeesThis>>::bind(field_ptr!(_a0.as_pointer(), s)),
            )
        });
        field!(this, v).write({ (*_a0.upgrade().deref()).v });
        MoveAssignable::move_assign(
            (field_ptr!(this, w)).bind_lvalue(),
            (field_ptr!(_a0.as_pointer(), w)).bind_rvalue(),
        );
        return <LvalueRef<OutOfLineAssign>>::bind((this).clone());
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, Explicit::constructor_1(1));
    let b: Value<Explicit> = Rc::new(RefCell::new((*a.borrow()).clone()));
    let _dtor_b = DestroyGuard::new(&b);
    let c: Value<Explicit> = Rc::new(RefCell::new((*a.borrow()).clone()));
    let _dtor_c = DestroyGuard::new(&c);
    let d: Value<Explicit> = Rc::new(RefCell::new(
        (*((a.as_pointer()).bind_lvalue())
            .as_pointer()
            .upgrade()
            .deref())
        .clone(),
    ));
    let _dtor_d = DestroyGuard::new(&d);
    assert!(
        ((({
            same_0(
                <LvalueRef<Const<Explicit>>>::bind(b.as_pointer()),
                <LvalueRef<Const<Explicit>>>::bind(a.as_pointer()),
            )
        }) && ({
            same_0(
                <LvalueRef<Const<Explicit>>>::bind(c.as_pointer()),
                <LvalueRef<Const<Explicit>>>::bind(a.as_pointer()),
            )
        })) && ({
            same_0(
                <LvalueRef<Const<Explicit>>>::bind(d.as_pointer()),
                <LvalueRef<Const<Explicit>>>::bind(a.as_pointer()),
            )
        }))
    );
    object!(e, Explicit::constructor_1(2));
    object!(f, Explicit::constructor_1(3));
    <Explicit as CopyAssignable>::copy_assign(
        LvalueRef::bind(e.as_pointer()),
        <LvalueRef<Const<Explicit>>>::bind(b.as_pointer()),
    );
    <Explicit as MoveAssignable>::move_assign(
        LvalueRef::bind(f.as_pointer()),
        (((c.as_pointer()).bind_lvalue()).clone()).bind_rvalue(),
    );
    assert!(
        (({
            same_0(
                <LvalueRef<Const<Explicit>>>::bind(e.as_pointer()),
                <LvalueRef<Const<Explicit>>>::bind(b.as_pointer()),
            )
        }) && ({
            same_0(
                <LvalueRef<Const<Explicit>>>::bind(f.as_pointer()),
                <LvalueRef<Const<Explicit>>>::bind(c.as_pointer()),
            )
        }))
    );
    object!(g, Explicit::constructor_1(4));
    <Explicit as CopyAssignable>::copy_assign(
        LvalueRef::bind(g.as_pointer()),
        (({
            <Explicit as CopyAssignable>::copy_assign(
                LvalueRef::bind(e.as_pointer()),
                <LvalueRef<Const<Explicit>>>::bind(f.as_pointer()),
            )
        })
        .clone())
        .bind_lvalue_const(),
    );
    assert!(
        (({
            same_0(
                <LvalueRef<Const<Explicit>>>::bind(g.as_pointer()),
                <LvalueRef<Const<Explicit>>>::bind(f.as_pointer()),
            )
        }) && ({
            same_0(
                <LvalueRef<Const<Explicit>>>::bind(e.as_pointer()),
                <LvalueRef<Const<Explicit>>>::bind(f.as_pointer()),
            )
        }))
    );
    let i: Value<Implicit> = Rc::new(RefCell::new(Implicit {
        v: 5,
        inner: Inner { x: 50 },
        arr: Box::<[_]>::from([5, 6]),
    }));
    let mut j: Implicit = (*i.borrow()).clone();
    let mut k: Implicit = (*((i.as_pointer()).bind_lvalue())
        .as_pointer()
        .upgrade()
        .deref())
    .clone();
    assert!((((j.v == 5) && (j.inner.x == 50)) && (j.arr[(1) as usize] == 6)));
    assert!((({ (*i.borrow()).v } == 5) && (k.v == 5)));
    let mut l: Implicit = Implicit {
        v: 0,
        inner: Inner { x: 0 },
        arr: Box::<[_]>::from([0, 0]),
    };
    l = (j).clone();
    assert!((((l.v == 5) && (l.inner.x == 50)) && (l.arr[(0) as usize] == 5)));
    object!(vec_, (CxxVector<Explicit>), |vec_| Constructor::construct(
        (vec_.clone()),
        ()
    ));
    CxxVector::push_back(
        (vec_.as_pointer()).bind_lvalue(),
        (b.as_pointer()).bind_lvalue_const(),
    );
    {
        temporary!(__tmp_0: Value<Explicit > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (vec_.as_pointer()).bind_lvalue(),
            (temporary!(__tmp_0, Explicit::constructor_1(__tmp_0.as_pointer(), 9))).bind_rvalue(),
        )
    };
    assert!(
        (((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.v)
            == 1)
            && ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.v)
                == 9))
    );
    object!(m, DefaultCopyUserMove::constructor_1(7));
    let m1: Value<DefaultCopyUserMove> = Rc::new(RefCell::new((*m.borrow())));
    object!(
        m2,
        DefaultCopyUserMove::constructor_3(
            (((m.as_pointer()).bind_lvalue()).clone()).bind_rvalue()
        )
    );
    assert!(
        ((({ (*m1.borrow()).v } == 7) && ({ (*m2.borrow()).v } == 7))
            && ({ (*m.borrow()).v } == 0))
    );
    object!(m3, DefaultCopyUserMove::constructor_1(1));
    object!(m4, DefaultCopyUserMove::constructor_1(1));
    <DefaultCopyUserMove as CopyAssignable>::copy_assign(
        LvalueRef::bind(m3.as_pointer()),
        <LvalueRef<Const<DefaultCopyUserMove>>>::bind(m1.as_pointer()),
    );
    <DefaultCopyUserMove as MoveAssignable>::move_assign(
        LvalueRef::bind(m4.as_pointer()),
        (((m1.as_pointer()).bind_lvalue()).clone()).bind_rvalue(),
    );
    assert!(
        ((({ (*m3.borrow()).v } == 7) && ({ (*m4.borrow()).v } == 7))
            && ({ (*m1.borrow()).v } == 0))
    );
    object!(u, UserCopyDefaultMove::constructor_1(8));
    object!(
        u1,
        UserCopyDefaultMove::constructor_2(<LvalueRef<Const<UserCopyDefaultMove>>>::bind(
            u.as_pointer()
        ))
    );
    object!(
        u2,
        UserCopyDefaultMove::constructor_3(
            (((u.as_pointer()).bind_lvalue()).clone()).bind_rvalue()
        )
    );
    assert!(
        ((({ (*u1.borrow()).v } == 108) && ({ (*u2.borrow()).v } == 8))
            && ({ (*u.borrow()).v } == 8))
    );
    object!(u3, UserCopyDefaultMove::constructor_1(1));
    object!(u4, UserCopyDefaultMove::constructor_1(1));
    <UserCopyDefaultMove as CopyAssignable>::copy_assign(
        LvalueRef::bind(u3.as_pointer()),
        <LvalueRef<Const<UserCopyDefaultMove>>>::bind(u2.as_pointer()),
    );
    <UserCopyDefaultMove as MoveAssignable>::move_assign(
        LvalueRef::bind(u4.as_pointer()),
        (((u2.as_pointer()).bind_lvalue()).clone()).bind_rvalue(),
    );
    assert!((({ (*u3.borrow()).v } == 108) && ({ (*u4.borrow()).v } == 8)));
    object!(p, Buffer::constructor_1(3));
    object!(
        q,
        Buffer::constructor_3((((p.as_pointer()).bind_lvalue()).clone()).bind_rvalue())
    );
    assert!(
        (((({ (*q.borrow()).n } == 3)
            && (CxxVector::size((field_ptr!(q.as_pointer(), data)).bind_lvalue_const())
                == 3_usize))
            && ((CxxVector::element(
                (field_ptr!(q.as_pointer(), data)).bind_lvalue(),
                (2_usize)
            )
            .read())
                == 3))
            && (CxxVector::empty((field_ptr!(p.as_pointer(), data)).bind_lvalue_const())))
    );
    object!(r, Buffer::constructor_1(1));
    <Buffer as MoveAssignable>::move_assign(
        LvalueRef::bind(r.as_pointer()),
        (((q.as_pointer()).bind_lvalue()).clone()).bind_rvalue(),
    );
    assert!(
        (((({ (*r.borrow()).n } == 3)
            && (CxxVector::size((field_ptr!(r.as_pointer(), data)).bind_lvalue_const())
                == 3_usize))
            && ((array_elem!(r.as_pointer(), arr, 1).read()) == 4))
            && (CxxVector::empty((field_ptr!(q.as_pointer(), data)).bind_lvalue_const())))
    );
    assert!(
        (((CxxVector::size((field_ptr!(r.as_pointer(), rows)).bind_lvalue_const()) == 1_usize)
            && (CxxVector::size(
                ((CxxVector::element((field_ptr!(r.as_pointer(), rows)).bind_lvalue(), (0_usize)))
                    .as_pointer())
                .bind_lvalue_const()
            ) == 3_usize))
            && (CxxVector::empty((field_ptr!(q.as_pointer(), rows)).bind_lvalue_const())))
    );
    object!(bufs, (CxxVector<Buffer>), |bufs| Constructor::construct(
        (bufs.clone()),
        ()
    ));
    CxxVector::push_back_rvalue(
        (bufs.as_pointer()).bind_lvalue(),
        (((r.as_pointer()).bind_lvalue()).as_pointer()).bind_rvalue(),
    );
    CxxVector::emplace_back(
        (bufs.as_pointer()).bind_lvalue(),
        (
            ((((CxxVector::element((bufs.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
                .bind_lvalue())
            .clone())
            .bind_rvalue(),
        ),
    );
    assert!(
        ((((CxxVector::element((bufs.as_pointer()).bind_lvalue(), (1_usize)))
            .as_pointer()
            .with(|__s| __s.n)
            == 3)
            && (CxxVector::size(
                (field_ptr!(
                    (CxxVector::element((bufs.as_pointer()).bind_lvalue(), (1_usize))).as_pointer(),
                    data
                ))
                .bind_lvalue_const()
            ) == 3_usize))
            && (CxxVector::empty(
                (field_ptr!(
                    (CxxVector::element((bufs.as_pointer()).bind_lvalue(), (0_usize))).as_pointer(),
                    data
                ))
                .bind_lvalue_const()
            )))
    );
    object!(o1, Owner::constructor_1());
    CxxVector::push_back_rvalue(
        (field_ptr!(o1.as_pointer(), data)).bind_lvalue(),
        ((Rc::new(RefCell::new(5))).as_pointer()).bind_rvalue(),
    );
    (*o1.borrow_mut()).n = 5;
    array_elem!(o1.as_pointer(), arr, 0).write(5);
    array_elem!(o1.as_pointer(), arr, 1).write(6);
    (field_ptr!(o1.as_pointer(), p))
        .bind_lvalue()
        .as_pointer()
        .write((Ptr::alloc(7)).to_owned_opt());
    object!(
        o2,
        Owner::constructor_3((((o1.as_pointer()).bind_lvalue()).clone()).bind_rvalue())
    );
    assert!(
        (((({ (*o2.borrow()).n } == 5)
            && (CxxVector::size((field_ptr!(o2.as_pointer(), data)).bind_lvalue_const())
                == 1_usize))
            && ((array_elem!(o2.as_pointer(), arr, 1).read()) == 6))
            && (((field_ptr!(o2.as_pointer(), p))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<i32>>| __p.as_pointer())
                .bind_lvalue()
                .read())
                == 7))
    );
    assert!(
        ((CxxVector::empty((field_ptr!(o1.as_pointer(), data)).bind_lvalue_const()))
            && (((field_ptr!(o1.as_pointer(), p))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<i32>>| __p.as_pointer()))
            .is_null()))
    );
    object!(o3, Owner::constructor_1());
    <Owner as MoveAssignable>::move_assign(
        LvalueRef::bind(o3.as_pointer()),
        (((o2.as_pointer()).bind_lvalue()).clone()).bind_rvalue(),
    );
    assert!(
        (((({ (*o3.borrow()).n } == 5)
            && ((CxxVector::element(
                (field_ptr!(o3.as_pointer(), data)).bind_lvalue(),
                (0_usize)
            )
            .read())
                == 5))
            && ((array_elem!(o3.as_pointer(), arr, 0).read()) == 5))
            && (((field_ptr!(o3.as_pointer(), p))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<i32>>| __p.as_pointer())
                .bind_lvalue()
                .read())
                == 7))
    );
    assert!(
        ((CxxVector::empty((field_ptr!(o2.as_pointer(), data)).bind_lvalue_const()))
            && (((field_ptr!(o2.as_pointer(), p))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<i32>>| __p.as_pointer()))
            .is_null()))
    );
    object!(c1, (Copyable), |c1| {
        Constructor::construct(
            (field_ptr!(c1.clone(), data)),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                decay_copy(
                    ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2])))).as_pointer())
                        .bind_lvalue_const(),
                ),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
    });
    object!(
        c2,
        Copyable::constructor_2(<LvalueRef<Const<Copyable>>>::bind(c1.as_pointer()))
    );
    object!(
        c3,
        Copyable::constructor_3((((c1.as_pointer()).bind_lvalue()).clone()).bind_rvalue())
    );
    assert!(
        ((CxxVector::size((field_ptr!(c2.as_pointer(), data)).bind_lvalue_const()) == 2_usize)
            && (CxxVector::size((field_ptr!(c3.as_pointer(), data)).bind_lvalue_const())
                == 2_usize))
    );
    assert!((CxxVector::empty((field_ptr!(c1.as_pointer(), data)).bind_lvalue_const())));
    object!(c4, Copyable::constructor_1());
    <Copyable as MoveAssignable>::move_assign(
        LvalueRef::bind(c4.as_pointer()),
        (((c3.as_pointer()).bind_lvalue()).clone()).bind_rvalue(),
    );
    assert!(
        (((CxxVector::element((field_ptr!(c4.as_pointer(), data)).bind_lvalue(), (1_usize))
            .read())
            == 2)
            && (CxxVector::empty((field_ptr!(c3.as_pointer(), data)).bind_lvalue_const())))
    );
    object!(h1, Holder::constructor_1(4));
    (field_ptr!(h1.as_pointer(), p))
        .bind_lvalue()
        .as_pointer()
        .write((Ptr::alloc(9)).to_owned_opt());
    object!(
        h2,
        Holder::constructor_4((((h1.as_pointer()).bind_lvalue()).clone()).bind_rvalue())
    );
    assert!(
        (((({ (*h2.borrow()).inner.x } == 4) && ({ (*h2.borrow()).e.v } == 4))
            && (((field_ptr!(h2.as_pointer(), p))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<i32>>| __p.as_pointer())
                .bind_lvalue()
                .read())
                == 9))
            && (((field_ptr!(h1.as_pointer(), p))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<i32>>| __p.as_pointer()))
            .is_null()))
    );
    object!(h3, Holder::constructor_1(1));
    <Holder as MoveAssignable>::move_assign(
        LvalueRef::bind(h3.as_pointer()),
        (((h2.as_pointer()).bind_lvalue()).clone()).bind_rvalue(),
    );
    assert!(
        (((({ (*h3.borrow()).inner.x } == 4)
            && ((array_elem!(field_ptr!(h3.as_pointer(), e), arr, 1).read()) == 5))
            && (((field_ptr!(h3.as_pointer(), p))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<i32>>| __p.as_pointer())
                .bind_lvalue()
                .read())
                == 9))
            && (((field_ptr!(h2.as_pointer(), p))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<i32>>| __p.as_pointer()))
            .is_null()))
    );
    object!(t1, HasSeesThis::constructor_1());
    object!(t2, HasSeesThis::constructor_1());
    object!(t3, HasSeesThis::constructor_1());
    <HasSeesThis as MoveAssignable>::move_assign(
        LvalueRef::bind(t2.as_pointer()),
        (((t1.as_pointer()).bind_lvalue()).clone()).bind_rvalue(),
    );
    assert!(({ { (*t2.borrow()).s.self_.clone() } } == { (field_ptr!(t2.as_pointer(), s)) }));
    <HasSeesThis as CopyAssignable>::copy_assign(
        LvalueRef::bind(t3.as_pointer()),
        <LvalueRef<Const<HasSeesThis>>>::bind(t2.as_pointer()),
    );
    assert!(({ { (*t3.borrow()).s.self_.clone() } } == { (field_ptr!(t3.as_pointer(), s)) }));
    object!(k1, HasCounted::constructor_1());
    object!(
        k2,
        HasCounted::constructor_3((((k1.as_pointer()).bind_lvalue()).clone()).bind_rvalue())
    );
    assert!(({ (*k2.borrow()).c.moves } == 1));
    object!(k3, HasCounted::constructor_1());
    <HasCounted as MoveAssignable>::move_assign(
        LvalueRef::bind(k3.as_pointer()),
        (((k2.as_pointer()).bind_lvalue()).clone()).bind_rvalue(),
    );
    assert!(({ (*k3.borrow()).c.moves } == 2));
    {
        object!(d, CtorSeesThis::constructor_1());
        assert!(({ { (*d.borrow()).self_.clone() } } == { (d.as_pointer()) }));
        object!(
            e,
            CtorSeesThis::constructor_3(<LvalueRef<Const<CtorSeesThis>>>::bind(d.as_pointer()))
        );
        assert!(({ { (*e.borrow()).self_.clone() } } == { (e.as_pointer()) }));
        object!(f, CtorSeesThis::constructor_2(3));
        assert!(
            (({ { (*f.borrow()).self_.clone() } } == { (f.as_pointer()) })
                && ({ (*f.borrow()).id } == 3))
        );
        object!(h1, HasCtorSeesThis::constructor_1());
        assert!(({ { (*h1.borrow()).x.self_.clone() } } == { (field_ptr!(h1.as_pointer(), x)) }));
        object!(
            h2,
            HasCtorSeesThis::constructor_2(<LvalueRef<Const<HasCtorSeesThis>>>::bind(
                h1.as_pointer()
            ))
        );
        assert!(({ { (*h2.borrow()).x.self_.clone() } } == { (field_ptr!(h2.as_pointer(), x)) }));
        object!(
            h3,
            HasCtorSeesThis::constructor_3(
                (((h1.as_pointer()).bind_lvalue()).clone()).bind_rvalue()
            )
        );
        assert!(({ { (*h3.borrow()).x.self_.clone() } } == { (field_ptr!(h3.as_pointer(), x)) }));
        <HasCtorSeesThis as MoveAssignable>::move_assign(
            LvalueRef::bind(h2.as_pointer()),
            (((h3.as_pointer()).bind_lvalue()).clone()).bind_rvalue(),
        );
        assert!(({ { (*h2.borrow()).x.self_.clone() } } == { (field_ptr!(h2.as_pointer(), x)) }));
        <HasCtorSeesThis as CopyAssignable>::copy_assign(
            LvalueRef::bind(h2.as_pointer()),
            <LvalueRef<Const<HasCtorSeesThis>>>::bind(h1.as_pointer()),
        );
        assert!(({ { (*h2.borrow()).x.self_.clone() } } == { (field_ptr!(h2.as_pointer(), x)) }));
        object!(i, InitsCtorSeesThis::constructor_1());
        assert!(
            (({ { (*i.borrow()).x.self_.clone() } } == { (field_ptr!(i.as_pointer(), x)) })
                && ({ (*i.borrow()).x.id } == 1))
        );
        assert!(
            (({ { (*i.borrow()).y.self_.clone() } } == { (field_ptr!(i.as_pointer(), y)) })
                && ({ (*i.borrow()).y.id } == 2))
        );
        let mut p: Ptr<CtorSeesThis> = {
            let __p = Ptr::alloc(<CtorSeesThis>::zero_init());
            CtorSeesThis::constructor_2(__p.clone(), 4);
            __p
        };
        assert!(
            (({ p.with(|__s| __s.self_.clone()) } == { (p).clone() })
                && (p.with(|__s| __s.id) == 4))
        );
        p.delete();
        object!(o1, OutOfLineDefaulted());
        assert!(
            (({ (*o1.borrow()).v } == 1)
                && ({ { (*o1.borrow()).x.self_.clone() } } == {
                    (field_ptr!(o1.as_pointer(), x))
                }))
        );
        (*o1.borrow_mut()).v = 2;
        object!(
            o2,
            OutOfLineDefaulted::constructor_2(<LvalueRef<Const<OutOfLineDefaulted>>>::bind(
                o1.as_pointer()
            ))
        );
        assert!(
            (({ (*o2.borrow()).v } == 2)
                && ({ { (*o2.borrow()).x.self_.clone() } } == {
                    (field_ptr!(o2.as_pointer(), x))
                }))
        );
        object!(a1, OutOfLineAssign::constructor_1());
        object!(a2, OutOfLineAssign::constructor_1());
        object!(a3, OutOfLineAssign::constructor_1());
        (*a1.borrow_mut()).v = 3;
        CxxVector::push_back_rvalue(
            (field_ptr!(a1.as_pointer(), w)).bind_lvalue(),
            ((Rc::new(RefCell::new(4))).as_pointer()).bind_rvalue(),
        );
        <OutOfLineAssign as CopyAssignable>::copy_assign(
            LvalueRef::bind(a2.as_pointer()),
            <LvalueRef<Const<OutOfLineAssign>>>::bind(a1.as_pointer()),
        );
        assert!(
            ((({ (*a2.borrow()).v } == 3)
                && (CxxVector::size((field_ptr!(a2.as_pointer(), w)).bind_lvalue_const())
                    == 1_usize))
                && (CxxVector::size((field_ptr!(a1.as_pointer(), w)).bind_lvalue_const())
                    == 1_usize))
        );
        assert!(({ { (*a2.borrow()).s.self_.clone() } } == { (field_ptr!(a2.as_pointer(), s)) }));
        <OutOfLineAssign as MoveAssignable>::move_assign(
            LvalueRef::bind(a3.as_pointer()),
            (((a2.as_pointer()).bind_lvalue()).clone()).bind_rvalue(),
        );
        assert!(
            ((({ (*a3.borrow()).v } == 3)
                && (CxxVector::size((field_ptr!(a3.as_pointer(), w)).bind_lvalue_const())
                    == 1_usize))
                && ({ { (*a3.borrow()).s.self_.clone() } } == {
                    (field_ptr!(a3.as_pointer(), s))
                }))
        );
        let r: LvalueRef<OutOfLineAssign> = <LvalueRef<OutOfLineAssign>>::bind(
            (({
                <OutOfLineAssign as CopyAssignable>::copy_assign(
                    LvalueRef::bind(a1.as_pointer()),
                    <LvalueRef<Const<OutOfLineAssign>>>::bind(a3.as_pointer()),
                )
            })
            .as_pointer()),
        );
        assert!(({ (r.as_pointer()).clone() } == { (a1.as_pointer()) }));
    }
    return 0;
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<Self>,), OrphanRuleMarker>
    for Buffer
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        mut p: Ptr<Self>,
        __args: (RvalueRef<Self>,),
    ) {
        let (args,) = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Buffer::constructor_3(__p.clone(), ((args.as_pointer()).clone()).bind_rvalue());
            __p
        });
    }
}
impl IsNothrowMoveConstructible for Explicit {
    type Type = TrueType;
}
impl IsCopyConstructible for Explicit {
    type Type = TrueType;
}
impl IsNothrowMoveConstructible for Buffer {
    type Type = TrueType;
}
impl IsCopyConstructible for Buffer {
    type Type = FalseType;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Explicit {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        __return.write((*args.upgrade().deref()).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Explicit {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        __return.write((*args.upgrade().deref()).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Buffer {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        Buffer::constructor_3(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_rvalue(),
        );
    }
}
pub fn __cpp2rust_init_globals() {}
