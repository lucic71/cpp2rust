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
pub struct Inner {
    pub x: i32,
}
#[repr(C)]
#[derive(Clone, VaArg, CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Explicit {
    pub v: i32,
    pub inner: Inner,
    pub arr: [i32; 2],
}
impl Explicit {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        (&raw mut (*this).inner).write(Inner { x: ((v) * (10)) });
        (&raw mut (*this).arr).write([v, ((v) + (1))]);
    }
}
impl Destructible for Explicit {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Explicit);
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Implicit {
    pub v: i32,
    pub inner: Inner,
    pub arr: [i32; 2],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign)]
pub struct DefaultCopyUserMove {
    pub v: i32,
}
impl DefaultCopyUserMove {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_3(this: *mut Self, mut o: RvalueRef<DefaultCopyUserMove>) {
        (&raw mut (*this).v).write((*o).v);
        (*o).v = 0;
    }
}
impl MoveAssignable for DefaultCopyUserMove {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        mut o: RvalueRef<DefaultCopyUserMove>,
    ) -> LvalueRef<DefaultCopyUserMove> {
        let this = (this.as_ptr() as *mut DefaultCopyUserMove);
        (*this).v = (*o).v;
        (*o).v = 0;
        return <LvalueRef<DefaultCopyUserMove>>::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign)]
pub struct UserCopyDefaultMove {
    pub v: i32,
}
impl UserCopyDefaultMove {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<UserCopyDefaultMove>>) {
        (&raw mut (*this).v).write((((*o).v) + (100)));
    }
    pub unsafe fn constructor_3(this: *mut Self, mut _a0: RvalueRef<UserCopyDefaultMove>) {
        (&raw mut (*this).v).write((*_a0).v);
    }
}
impl CopyAssignable for UserCopyDefaultMove {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<UserCopyDefaultMove>>,
    ) -> LvalueRef<UserCopyDefaultMove> {
        let this = (this.as_ptr() as *mut UserCopyDefaultMove);
        (*this).v = (((*o).v) + (100));
        return <LvalueRef<UserCopyDefaultMove>>::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Buffer {
    pub data: CxxVector<i32>,
    pub rows: CxxVector<CxxVector<i32>>,
    pub n: i32,
    pub arr: [i32; 2],
}
impl Buffer {
    pub unsafe fn constructor_1(this: *mut Self, mut n: i32) {
        Constructor::construct(
            (&raw mut (*this).data),
            ((n as usize), (&mut n).bind_lvalue_const()),
        );
        Constructor::construct((&raw mut (*this).rows), ());
        (&raw mut (*this).n).write(n);
        (&raw mut (*this).arr).write([n, ((n) + (1))]);
        CxxVector::push_back(
            (&mut (*this).rows).bind_lvalue(),
            (&mut (*this).data).bind_lvalue_const(),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, mut _a0: RvalueRef<Buffer>) {
        Constructor::construct((&raw mut (*this).data), ((&mut (*_a0).data).bind_rvalue(),));
        Constructor::construct((&raw mut (*this).rows), ((&mut (*_a0).rows).bind_rvalue(),));
        (&raw mut (*this).n).write((*_a0).n);
        (&raw mut (*this).arr).write(std::array::from_fn::<_, 2, _>(|__i: usize| {
            (*_a0).arr[(__i)]
        }));
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Owner {
    pub data: CxxVector<i32>,
    pub n: i32,
    pub arr: [i32; 2],
    pub p: Option<Box<i32>>,
}
impl Owner {
    pub unsafe fn constructor_3(this: *mut Self, mut _a0: RvalueRef<Owner>) {
        Constructor::construct((&raw mut (*this).data), ((&mut (*_a0).data).bind_rvalue(),));
        (&raw mut (*this).n).write((*_a0).n);
        (&raw mut (*this).arr).write(std::array::from_fn::<_, 2, _>(|__i: usize| {
            (*_a0).arr[(__i)]
        }));
        (&raw mut (*this).p).write((*(&mut (*_a0).p).bind_rvalue().as_ptr()).take());
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).data), ());
        (&raw mut (*this).n).write(0_i32);
        (&raw mut (*this).arr).write([0_i32; 2]);
        (&raw mut (*this).p).write(None);
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Copyable {
    pub data: CxxVector<i32>,
}
impl Copyable {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Copyable>>) {
        Constructor::construct(
            (&raw mut (*this).data),
            ((&(*_a0).data).bind_lvalue_const(),),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, mut _a0: RvalueRef<Copyable>) {
        Constructor::construct((&raw mut (*this).data), ((&mut (*_a0).data).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).data), ());
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Holder {
    pub inner: Inner,
    pub e: Explicit,
    pub p: Option<Box<i32>>,
}
impl Holder {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).inner).write(Inner { x: v });
        Explicit::constructor_1(&raw mut (*this).e, v);
        (&raw mut (*this).p).write(None);
    }
    pub unsafe fn constructor_4(this: *mut Self, mut _a0: RvalueRef<Holder>) {
        (&raw mut (*this).inner).write((*_a0).inner);
        (&raw mut (*this).e).write((*_a0).e.clone());
        (&raw mut (*this).p).write((*(&mut (*_a0).p).bind_rvalue().as_ptr()).take());
    }
}
pub unsafe fn same_0(a: LvalueRef<Const<Explicit>>, b: LvalueRef<Const<Explicit>>) -> bool {
    return (((((*a).v) == ((*b).v)) && (((*a).inner.x) == ((*b).inner.x)))
        && (((*a).arr[(0) as usize]) == ((*b).arr[(0) as usize])))
        && (((*a).arr[(1) as usize]) == ((*b).arr[(1) as usize]));
}
#[repr(C)]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct SeesThis {
    pub self_: *mut SeesThis,
}
impl SeesThis {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl CopyAssignable for SeesThis {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<SeesThis>>,
    ) -> LvalueRef<SeesThis> {
        let this = (this.as_ptr() as *mut SeesThis);
        (*this).self_ = this;
        return <LvalueRef<SeesThis>>::bind(&mut (*this));
    }
}
impl MoveAssignable for SeesThis {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        mut _a0: RvalueRef<SeesThis>,
    ) -> LvalueRef<SeesThis> {
        let this = (this.as_ptr() as *mut SeesThis);
        (*this).self_ = this;
        return <LvalueRef<SeesThis>>::bind(&mut (*this));
    }
}
impl Default for SeesThis {
    fn default() -> Self {
        unsafe {
            SeesThis {
                self_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct HasSeesThis {
    pub s: SeesThis,
    pub v: CxxVector<i32>,
}
impl HasSeesThis {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).s).write(<SeesThis>::default());
        Constructor::construct((&raw mut (*this).v), ());
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct Counted_int_ {
    pub v: i32,
    pub moves: i32,
}
impl Counted_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut o: RvalueRef<Counted_int_>) {
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).moves).write((((*o).moves) + (1)));
    }
}
impl MoveAssignable for Counted_int_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        mut o: RvalueRef<Counted_int_>,
    ) -> LvalueRef<Counted_int_> {
        let this = (this.as_ptr() as *mut Counted_int_);
        (*this).v = (*o).v;
        (*this).moves = (((*o).moves) + (1));
        return <LvalueRef<Counted_int_>>::bind(&mut (*this));
    }
}
impl Default for Counted_int_ {
    fn default() -> Self {
        unsafe { Counted_int_ { v: 0_i32, moves: 0 } }
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct HasCounted {
    pub c: Counted_int_,
    pub w: CxxVector<i32>,
}
impl HasCounted {
    pub unsafe fn constructor_3(this: *mut Self, mut _a0: RvalueRef<HasCounted>) {
        Counted_int_::constructor_2(
            &raw mut (*this).c,
            <RvalueRef<Counted_int_>>::bind(&mut (*_a0).c),
        );
        Constructor::construct((&raw mut (*this).w), ((&mut (*_a0).w).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).c).write(<Counted_int_>::default());
        Constructor::construct((&raw mut (*this).w), ());
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct CtorSeesThis {
    pub self_: *mut CtorSeesThis,
    pub id: i32,
}
impl CtorSeesThis {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).self_).write(this);
        (&raw mut (*this).id).write(0);
    }
    pub unsafe fn constructor_2(this: *mut Self, mut id: i32) {
        CtorSeesThis::constructor_1(this);
        (*this).id = id;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<CtorSeesThis>>) {
        (&raw mut (*this).self_).write(this);
        (&raw mut (*this).id).write(0);
    }
    pub unsafe fn constructor_4(this: *mut Self, mut _a0: RvalueRef<CtorSeesThis>) {
        (&raw mut (*this).self_).write(this);
        (&raw mut (*this).id).write(0);
    }
}
impl CopyAssignable for CtorSeesThis {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<CtorSeesThis>>,
    ) -> LvalueRef<CtorSeesThis> {
        let this = (this.as_ptr() as *mut CtorSeesThis);
        return <LvalueRef<CtorSeesThis>>::bind(&mut (*this));
    }
}
impl MoveAssignable for CtorSeesThis {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        mut _a0: RvalueRef<CtorSeesThis>,
    ) -> LvalueRef<CtorSeesThis> {
        let this = (this.as_ptr() as *mut CtorSeesThis);
        return <LvalueRef<CtorSeesThis>>::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct HasCtorSeesThis {
    pub x: CtorSeesThis,
    pub v: CxxVector<i32>,
}
impl HasCtorSeesThis {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<HasCtorSeesThis>>) {
        CtorSeesThis::constructor_3(
            &raw mut (*this).x,
            <LvalueRef<Const<CtorSeesThis>>>::bind(&(*_a0).x),
        );
        Constructor::construct((&raw mut (*this).v), ((&(*_a0).v).bind_lvalue_const(),));
    }
    pub unsafe fn constructor_3(this: *mut Self, mut _a0: RvalueRef<HasCtorSeesThis>) {
        CtorSeesThis::constructor_4(
            &raw mut (*this).x,
            <RvalueRef<CtorSeesThis>>::bind(&mut (*_a0).x),
        );
        Constructor::construct((&raw mut (*this).v), ((&mut (*_a0).v).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        CtorSeesThis::constructor_1(&raw mut (*this).x);
        Constructor::construct((&raw mut (*this).v), ());
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct InitsCtorSeesThis {
    pub x: CtorSeesThis,
    pub y: CtorSeesThis,
}
impl InitsCtorSeesThis {
    pub unsafe fn constructor_1(this: *mut Self) {
        CtorSeesThis::constructor_2(&raw mut (*this).x, 1);
        CtorSeesThis::constructor_2(&raw mut (*this).y, 2);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<InitsCtorSeesThis>>) {
        CtorSeesThis::constructor_3(
            &raw mut (*this).x,
            <LvalueRef<Const<CtorSeesThis>>>::bind(&(*_a0).x),
        );
        CtorSeesThis::constructor_3(
            &raw mut (*this).y,
            <LvalueRef<Const<CtorSeesThis>>>::bind(&(*_a0).y),
        );
    }
    pub unsafe fn constructor_4(this: *mut Self, mut _a0: RvalueRef<InitsCtorSeesThis>) {
        CtorSeesThis::constructor_4(
            &raw mut (*this).x,
            <RvalueRef<CtorSeesThis>>::bind(&mut (*_a0).x),
        );
        CtorSeesThis::constructor_4(
            &raw mut (*this).y,
            <RvalueRef<CtorSeesThis>>::bind(&mut (*_a0).y),
        );
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct OutOfLineDefaulted {
    pub x: CtorSeesThis,
    pub v: i32,
}
impl OutOfLineDefaulted {
    pub unsafe fn construct(this: *mut Self) {
        CtorSeesThis::constructor_1(&raw mut (*this).x);
        (&raw mut (*this).v).write(1);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<OutOfLineDefaulted>>) {
        CtorSeesThis::constructor_3(
            &raw mut (*this).x,
            <LvalueRef<Const<CtorSeesThis>>>::bind(&(*_a0).x),
        );
        (&raw mut (*this).v).write((*_a0).v);
    }
}
impl OutOfLineDefaulted {}
impl OutOfLineDefaulted {}
#[repr(C)]
#[derive(CppRecord, Destructible)]
pub struct OutOfLineAssign {
    pub s: SeesThis,
    pub v: i32,
    pub w: CxxVector<i32>,
}
impl OutOfLineAssign {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).s).write(<SeesThis>::default());
        (&raw mut (*this).v).write(1);
        Constructor::construct((&raw mut (*this).w), ());
    }
}
impl CopyAssignable for OutOfLineAssign {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<OutOfLineAssign>>,
    ) -> LvalueRef<OutOfLineAssign> {
        let this = (this.as_ptr() as *mut OutOfLineAssign);
        ({
            let _arg0: LvalueRef<Const<SeesThis>> = <LvalueRef<Const<SeesThis>>>::bind(&(*_a0).s);
            <SeesThis as CopyAssignable>::copy_assign(LvalueRef::bind(&raw mut (*this).s), _arg0)
        });
        (*this).v = (*_a0).v;
        CopyAssignable::copy_assign(
            (&mut (*this).w).bind_lvalue(),
            (&(*_a0).w).bind_lvalue_const(),
        );
        return <LvalueRef<OutOfLineAssign>>::bind(&mut (*this));
    }
}
impl MoveAssignable for OutOfLineAssign {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        mut _a0: RvalueRef<OutOfLineAssign>,
    ) -> LvalueRef<OutOfLineAssign> {
        let this = (this.as_ptr() as *mut OutOfLineAssign);
        ({
            let mut _arg0: RvalueRef<SeesThis> = <RvalueRef<SeesThis>>::bind(&mut (*_a0).s);
            <SeesThis as MoveAssignable>::move_assign(LvalueRef::bind(&raw mut (*this).s), _arg0)
        });
        (*this).v = (*_a0).v;
        MoveAssignable::move_assign(
            (&mut (*this).w).bind_lvalue(),
            (&mut (*_a0).w).bind_rvalue(),
        );
        return <LvalueRef<OutOfLineAssign>>::bind(&mut (*this));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, Explicit::constructor_1(1));
    let mut b: Explicit = a.clone();
    let _dtor_b = DestroyGuard::new(&raw mut b);
    let mut c: Explicit = a.clone();
    let _dtor_c = DestroyGuard::new(&raw mut c);
    let mut d: Explicit = (*(((&mut a).bind_lvalue()).as_ptr() as *mut Explicit)).clone();
    let _dtor_d = DestroyGuard::new(&raw mut d);
    assert!(
        (((same_0(
            <LvalueRef<Const<Explicit>>>::bind(&b),
            <LvalueRef<Const<Explicit>>>::bind(&a),
        )) && (same_0(
            <LvalueRef<Const<Explicit>>>::bind(&c),
            <LvalueRef<Const<Explicit>>>::bind(&a),
        ))) && (same_0(
            <LvalueRef<Const<Explicit>>>::bind(&d),
            <LvalueRef<Const<Explicit>>>::bind(&a),
        )))
    );
    object!(e, Explicit::constructor_1(2));
    object!(f, Explicit::constructor_1(3));
    <Explicit as CopyAssignable>::copy_assign(
        LvalueRef::bind(&raw mut e),
        <LvalueRef<Const<Explicit>>>::bind(&b),
    );
    <Explicit as MoveAssignable>::move_assign(
        LvalueRef::bind(&raw mut f),
        ((&mut c).bind_lvalue()).bind_rvalue(),
    );
    assert!(
        ((same_0(
            <LvalueRef<Const<Explicit>>>::bind(&e),
            <LvalueRef<Const<Explicit>>>::bind(&b),
        )) && (same_0(
            <LvalueRef<Const<Explicit>>>::bind(&f),
            <LvalueRef<Const<Explicit>>>::bind(&c),
        )))
    );
    object!(g, Explicit::constructor_1(4));
    <Explicit as CopyAssignable>::copy_assign(
        LvalueRef::bind(&raw mut g),
        <LvalueRef<Const<Explicit>>>::bind(
            &(*((<Explicit as CopyAssignable>::copy_assign(
                LvalueRef::bind(&raw mut e),
                <LvalueRef<Const<Explicit>>>::bind(&f),
            ))
            .as_ptr() as *mut Explicit)),
        ),
    );
    assert!(
        ((same_0(
            <LvalueRef<Const<Explicit>>>::bind(&g),
            <LvalueRef<Const<Explicit>>>::bind(&f),
        )) && (same_0(
            <LvalueRef<Const<Explicit>>>::bind(&e),
            <LvalueRef<Const<Explicit>>>::bind(&f),
        )))
    );
    let mut i: Implicit = Implicit {
        v: 5,
        inner: Inner { x: 50 },
        arr: [5, 6],
    };
    let mut j: Implicit = i;
    let mut k: Implicit = (*(((&mut i).bind_lvalue()).as_ptr() as *mut Implicit));
    assert!(((((j.v) == (5)) && ((j.inner.x) == (50))) && ((j.arr[(1) as usize]) == (6))));
    assert!((((i.v) == (5)) && ((k.v) == (5))));
    let mut l: Implicit = Implicit {
        v: 0,
        inner: Inner { x: 0 },
        arr: [0, 0],
    };
    l = j;
    assert!(((((l.v) == (5)) && ((l.inner.x) == (50))) && ((l.arr[(0) as usize]) == (5))));
    object!(vec_, (CxxVector<Explicit>), |vec_| Constructor::construct(
        (vec_),
        ()
    ));
    CxxVector::push_back((&mut vec_).bind_lvalue(), (&mut b).bind_lvalue_const());
    {
        temporary!(__tmp_0: Explicit = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut vec_).bind_lvalue(),
            (temporary!(__tmp_0, Explicit::constructor_1(&raw mut __tmp_0, 9))).bind_rvalue(),
        )
    };
    assert!(
        ((((*((CxxVector::element((&mut vec_).bind_lvalue(), (0_usize))).as_ptr()
            as *mut Explicit))
            .v)
            == (1))
            && (((*((CxxVector::element((&mut vec_).bind_lvalue(), (1_usize))).as_ptr()
                as *mut Explicit))
                .v)
                == (9)))
    );
    object!(m, DefaultCopyUserMove::constructor_1(7));
    let mut m1: DefaultCopyUserMove = m;
    object!(
        m2,
        DefaultCopyUserMove::constructor_3(((&mut m).bind_lvalue()).bind_rvalue())
    );
    assert!(((((m1.v) == (7)) && ((m2.v) == (7))) && ((m.v) == (0))));
    object!(m3, DefaultCopyUserMove::constructor_1(1));
    object!(m4, DefaultCopyUserMove::constructor_1(1));
    <DefaultCopyUserMove as CopyAssignable>::copy_assign(
        LvalueRef::bind(&raw mut m3),
        <LvalueRef<Const<DefaultCopyUserMove>>>::bind(&m1),
    );
    <DefaultCopyUserMove as MoveAssignable>::move_assign(
        LvalueRef::bind(&raw mut m4),
        ((&mut m1).bind_lvalue()).bind_rvalue(),
    );
    assert!(((((m3.v) == (7)) && ((m4.v) == (7))) && ((m1.v) == (0))));
    object!(u, UserCopyDefaultMove::constructor_1(8));
    object!(
        u1,
        UserCopyDefaultMove::constructor_2(<LvalueRef<Const<UserCopyDefaultMove>>>::bind(&u))
    );
    object!(
        u2,
        UserCopyDefaultMove::constructor_3(((&mut u).bind_lvalue()).bind_rvalue())
    );
    assert!(((((u1.v) == (108)) && ((u2.v) == (8))) && ((u.v) == (8))));
    object!(u3, UserCopyDefaultMove::constructor_1(1));
    object!(u4, UserCopyDefaultMove::constructor_1(1));
    <UserCopyDefaultMove as CopyAssignable>::copy_assign(
        LvalueRef::bind(&raw mut u3),
        <LvalueRef<Const<UserCopyDefaultMove>>>::bind(&u2),
    );
    <UserCopyDefaultMove as MoveAssignable>::move_assign(
        LvalueRef::bind(&raw mut u4),
        ((&mut u2).bind_lvalue()).bind_rvalue(),
    );
    assert!((((u3.v) == (108)) && ((u4.v) == (8))));
    object!(p, Buffer::constructor_1(3));
    object!(
        q,
        Buffer::constructor_3(((&mut p).bind_lvalue()).bind_rvalue())
    );
    assert!(
        (((((q.n) == (3)) && ((CxxVector::size((&mut q.data).bind_lvalue_const())) == (3_usize)))
            && ((CxxVector::element((&mut q.data).bind_lvalue(), (2_usize)).read()) == (3)))
            && (CxxVector::empty((&mut p.data).bind_lvalue_const())))
    );
    object!(r, Buffer::constructor_1(1));
    <Buffer as MoveAssignable>::move_assign(
        LvalueRef::bind(&raw mut r),
        ((&mut q).bind_lvalue()).bind_rvalue(),
    );
    assert!(
        (((((r.n) == (3)) && ((CxxVector::size((&mut r.data).bind_lvalue_const())) == (3_usize)))
            && ((r.arr[(1) as usize]) == (4)))
            && (CxxVector::empty((&mut q.data).bind_lvalue_const())))
    );
    assert!(
        ((((CxxVector::size((&mut r.rows).bind_lvalue_const())) == (1_usize))
            && ((CxxVector::size(
                ((CxxVector::element((&mut r.rows).bind_lvalue(), (0_usize))).as_ptr()
                    as *mut CxxVector<i32>)
                    .bind_lvalue_const()
            )) == (3_usize)))
            && (CxxVector::empty((&mut q.rows).bind_lvalue_const())))
    );
    object!(bufs, (CxxVector<Buffer>), |bufs| Constructor::construct(
        (bufs),
        ()
    ));
    CxxVector::push_back_rvalue(
        (&mut bufs).bind_lvalue(),
        (((&mut r).bind_lvalue()).as_ptr() as *mut Buffer).bind_rvalue(),
    );
    CxxVector::emplace_back(
        (&mut bufs).bind_lvalue(),
        (
            (((CxxVector::element((&mut bufs).bind_lvalue(), (0_usize))).as_ptr() as *mut Buffer)
                .bind_lvalue())
            .bind_rvalue(),
        ),
    );
    assert!(
        (((((*((CxxVector::element((&mut bufs).bind_lvalue(), (1_usize))).as_ptr()
            as *mut Buffer))
            .n)
            == (3))
            && ((CxxVector::size(
                (&mut (*((CxxVector::element((&mut bufs).bind_lvalue(), (1_usize))).as_ptr()
                    as *mut Buffer))
                    .data)
                    .bind_lvalue_const()
            )) == (3_usize)))
            && (CxxVector::empty(
                (&mut (*((CxxVector::element((&mut bufs).bind_lvalue(), (0_usize))).as_ptr()
                    as *mut Buffer))
                    .data)
                    .bind_lvalue_const()
            )))
    );
    object!(o1, Owner::constructor_1());
    CxxVector::push_back_rvalue((&mut o1.data).bind_lvalue(), (&mut (5)).bind_rvalue());
    o1.n = 5;
    o1.arr[(0) as usize] = 5;
    o1.arr[(1) as usize] = 6;
    {
        let mut __tmp_1 = { (Box::leak(Box::new(7)) as *mut i32) };
        *(&mut o1.p).bind_lvalue().as_ptr() = if (__tmp_1).is_null() {
            None
        } else {
            Some(Box::from_raw((__tmp_1)))
        }
    };
    object!(
        o2,
        Owner::constructor_3(((&mut o1).bind_lvalue()).bind_rvalue())
    );
    assert!(
        (((((o2.n) == (5))
            && ((CxxVector::size((&mut o2.data).bind_lvalue_const())) == (1_usize)))
            && ((o2.arr[(1) as usize]) == (6)))
            && (((*(&mut o2.p).bind_lvalue_const().as_const_ptr())
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)
                .bind_lvalue()
                .read())
                == (7)))
    );
    assert!(
        ((CxxVector::empty((&mut o1.data).bind_lvalue_const()))
            && (((*(&mut o1.p).bind_lvalue_const().as_const_ptr().cast_mut())
                .as_deref_mut()
                .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
            .is_null()))
    );
    object!(o3, Owner::constructor_1());
    <Owner as MoveAssignable>::move_assign(
        LvalueRef::bind(&raw mut o3),
        ((&mut o2).bind_lvalue()).bind_rvalue(),
    );
    assert!(
        (((((o3.n) == (5))
            && ((CxxVector::element((&mut o3.data).bind_lvalue(), (0_usize)).read()) == (5)))
            && ((o3.arr[(0) as usize]) == (5)))
            && (((*(&mut o3.p).bind_lvalue_const().as_const_ptr())
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)
                .bind_lvalue()
                .read())
                == (7)))
    );
    assert!(
        ((CxxVector::empty((&mut o2.data).bind_lvalue_const()))
            && (((*(&mut o2.p).bind_lvalue_const().as_const_ptr().cast_mut())
                .as_deref_mut()
                .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
            .is_null()))
    );
    object!(c1, (Copyable), |c1| {
        Constructor::construct(
            (&raw mut (*c1).data),
            ((&mut (CxxInitializerList::new(
                (&mut ([1, 2]))
                    .bind_lvalue_const()
                    .as_const_ptr()
                    .cast::<i32>(),
                2,
            )))
                .bind_parameter_object(),),
        );
    });
    object!(
        c2,
        Copyable::constructor_2(<LvalueRef<Const<Copyable>>>::bind(&c1))
    );
    object!(
        c3,
        Copyable::constructor_3(((&mut c1).bind_lvalue()).bind_rvalue())
    );
    assert!(
        (((CxxVector::size((&mut c2.data).bind_lvalue_const())) == (2_usize))
            && ((CxxVector::size((&mut c3.data).bind_lvalue_const())) == (2_usize)))
    );
    assert!((CxxVector::empty((&mut c1.data).bind_lvalue_const())));
    object!(c4, Copyable::constructor_1());
    <Copyable as MoveAssignable>::move_assign(
        LvalueRef::bind(&raw mut c4),
        ((&mut c3).bind_lvalue()).bind_rvalue(),
    );
    assert!(
        (((CxxVector::element((&mut c4.data).bind_lvalue(), (1_usize)).read()) == (2))
            && (CxxVector::empty((&mut c3.data).bind_lvalue_const())))
    );
    object!(h1, Holder::constructor_1(4));
    {
        let mut __tmp_2 = { (Box::leak(Box::new(9)) as *mut i32) };
        *(&mut h1.p).bind_lvalue().as_ptr() = if (__tmp_2).is_null() {
            None
        } else {
            Some(Box::from_raw((__tmp_2)))
        }
    };
    object!(
        h2,
        Holder::constructor_4(((&mut h1).bind_lvalue()).bind_rvalue())
    );
    assert!(
        (((((h2.inner.x) == (4)) && ((h2.e.v) == (4)))
            && (((*(&mut h2.p).bind_lvalue_const().as_const_ptr())
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)
                .bind_lvalue()
                .read())
                == (9)))
            && (((*(&mut h1.p).bind_lvalue_const().as_const_ptr().cast_mut())
                .as_deref_mut()
                .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
            .is_null()))
    );
    object!(h3, Holder::constructor_1(1));
    <Holder as MoveAssignable>::move_assign(
        LvalueRef::bind(&raw mut h3),
        ((&mut h2).bind_lvalue()).bind_rvalue(),
    );
    assert!(
        (((((h3.inner.x) == (4)) && ((h3.e.arr[(1) as usize]) == (5)))
            && (((*(&mut h3.p).bind_lvalue_const().as_const_ptr())
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)
                .bind_lvalue()
                .read())
                == (9)))
            && (((*(&mut h2.p).bind_lvalue_const().as_const_ptr().cast_mut())
                .as_deref_mut()
                .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
            .is_null()))
    );
    object!(t1, HasSeesThis::constructor_1());
    object!(t2, HasSeesThis::constructor_1());
    object!(t3, HasSeesThis::constructor_1());
    <HasSeesThis as MoveAssignable>::move_assign(
        LvalueRef::bind(&raw mut t2),
        ((&mut t1).bind_lvalue()).bind_rvalue(),
    );
    assert!(((t2.s.self_) == (&mut t2.s as *mut SeesThis)));
    <HasSeesThis as CopyAssignable>::copy_assign(
        LvalueRef::bind(&raw mut t3),
        <LvalueRef<Const<HasSeesThis>>>::bind(&t2),
    );
    assert!(((t3.s.self_) == (&mut t3.s as *mut SeesThis)));
    object!(k1, HasCounted::constructor_1());
    object!(
        k2,
        HasCounted::constructor_3(((&mut k1).bind_lvalue()).bind_rvalue())
    );
    assert!(((k2.c.moves) == (1)));
    object!(k3, HasCounted::constructor_1());
    <HasCounted as MoveAssignable>::move_assign(
        LvalueRef::bind(&raw mut k3),
        ((&mut k2).bind_lvalue()).bind_rvalue(),
    );
    assert!(((k3.c.moves) == (2)));
    {
        object!(d, CtorSeesThis::constructor_1());
        assert!(((d.self_) == (&mut d as *mut CtorSeesThis)));
        object!(
            e,
            CtorSeesThis::constructor_3(<LvalueRef<Const<CtorSeesThis>>>::bind(&d))
        );
        assert!(((e.self_) == (&mut e as *mut CtorSeesThis)));
        object!(f, CtorSeesThis::constructor_2(3));
        assert!((((f.self_) == (&mut f as *mut CtorSeesThis)) && ((f.id) == (3))));
        object!(h1, HasCtorSeesThis::constructor_1());
        assert!(((h1.x.self_) == (&mut h1.x as *mut CtorSeesThis)));
        object!(
            h2,
            HasCtorSeesThis::constructor_2(<LvalueRef<Const<HasCtorSeesThis>>>::bind(&h1))
        );
        assert!(((h2.x.self_) == (&mut h2.x as *mut CtorSeesThis)));
        object!(
            h3,
            HasCtorSeesThis::constructor_3(((&mut h1).bind_lvalue()).bind_rvalue())
        );
        assert!(((h3.x.self_) == (&mut h3.x as *mut CtorSeesThis)));
        <HasCtorSeesThis as MoveAssignable>::move_assign(
            LvalueRef::bind(&raw mut h2),
            ((&mut h3).bind_lvalue()).bind_rvalue(),
        );
        assert!(((h2.x.self_) == (&mut h2.x as *mut CtorSeesThis)));
        <HasCtorSeesThis as CopyAssignable>::copy_assign(
            LvalueRef::bind(&raw mut h2),
            <LvalueRef<Const<HasCtorSeesThis>>>::bind(&h1),
        );
        assert!(((h2.x.self_) == (&mut h2.x as *mut CtorSeesThis)));
        object!(i, InitsCtorSeesThis::constructor_1());
        assert!((((i.x.self_) == (&mut i.x as *mut CtorSeesThis)) && ((i.x.id) == (1))));
        assert!((((i.y.self_) == (&mut i.y as *mut CtorSeesThis)) && ((i.y.id) == (2))));
        let mut p: *mut CtorSeesThis = {
            let __p: *mut CtorSeesThis = Box::leak(Box::new(<CtorSeesThis>::zero_init()));
            CtorSeesThis::constructor_2(__p, 4);
            __p
        };
        assert!(((((*p).self_) == (p)) && (((*p).id) == (4))));
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        object!(o1, OutOfLineDefaulted());
        assert!((((o1.v) == (1)) && ((o1.x.self_) == (&mut o1.x as *mut CtorSeesThis))));
        o1.v = 2;
        object!(
            o2,
            OutOfLineDefaulted::constructor_2(<LvalueRef<Const<OutOfLineDefaulted>>>::bind(&o1))
        );
        assert!((((o2.v) == (2)) && ((o2.x.self_) == (&mut o2.x as *mut CtorSeesThis))));
        object!(a1, OutOfLineAssign::constructor_1());
        object!(a2, OutOfLineAssign::constructor_1());
        object!(a3, OutOfLineAssign::constructor_1());
        a1.v = 3;
        CxxVector::push_back_rvalue((&mut a1.w).bind_lvalue(), (&mut (4)).bind_rvalue());
        <OutOfLineAssign as CopyAssignable>::copy_assign(
            LvalueRef::bind(&raw mut a2),
            <LvalueRef<Const<OutOfLineAssign>>>::bind(&a1),
        );
        assert!(
            ((((a2.v) == (3))
                && ((CxxVector::size((&mut a2.w).bind_lvalue_const())) == (1_usize)))
                && ((CxxVector::size((&mut a1.w).bind_lvalue_const())) == (1_usize)))
        );
        assert!(((a2.s.self_) == (&mut a2.s as *mut SeesThis)));
        <OutOfLineAssign as MoveAssignable>::move_assign(
            LvalueRef::bind(&raw mut a3),
            ((&mut a2).bind_lvalue()).bind_rvalue(),
        );
        assert!(
            ((((a3.v) == (3))
                && ((CxxVector::size((&mut a3.w).bind_lvalue_const())) == (1_usize)))
                && ((a3.s.self_) == (&mut a3.s as *mut SeesThis)))
        );
        let mut r: LvalueRef<OutOfLineAssign> = <LvalueRef<OutOfLineAssign>>::bind(
            &mut (*((<OutOfLineAssign as CopyAssignable>::copy_assign(
                LvalueRef::bind(&raw mut a1),
                <LvalueRef<Const<OutOfLineAssign>>>::bind(&a3),
            ))
            .as_ptr() as *mut OutOfLineAssign)),
        );
        assert!(((r.as_ptr() as *mut OutOfLineAssign) == (&mut a1 as *mut OutOfLineAssign)));
    }
    return 0;
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<Self>,), OrphanRuleMarker>
    for Buffer
{
    unsafe fn emplace_construct(
        mut a: LvalueRef<CxxAllocator<Self>>,
        mut p: *mut Self,
        __args: (RvalueRef<Self>,),
    ) {
        let (mut args,) = __args;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Buffer::constructor_3(__p, (args.as_ptr() as *mut Self).bind_rvalue());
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
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        __return.write((*args).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Explicit {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (mut args,) = __args;
        __return.write((*args).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Buffer {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (mut args,) = __args;
        Buffer::constructor_3(__return, (args.as_ptr() as *mut Self).bind_rvalue());
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
