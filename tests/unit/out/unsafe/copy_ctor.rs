#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut copies_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Counted {
    pub v: i32,
}
impl Counted {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Counted>>) {
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct NonConst {
    pub mark: i32,
}
impl NonConst {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut o: LvalueRef<NonConst>) {
        (&raw mut (*this).mark).write((((*o).mark) + (1)));
    }
    pub unsafe fn constructor_3(this: *mut Self, o: LvalueRef<Const<NonConst>>) {
        (&raw mut (*this).mark).write((((*o).mark) + (10)));
    }
}
impl Default for NonConst {
    fn default() -> Self {
        unsafe { NonConst { mark: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Ignored {
    pub v: i32,
}
impl Ignored {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Ignored>>) {
        (&raw mut (*this).v).write(-1_i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct Holder {
    pub c: Counted,
    pub arr: [Counted; 2],
}
impl Holder {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Holder>>) {
        Counted::constructor_2(
            &raw mut (*this).c,
            <LvalueRef<Const<Counted>>>::bind(&(*_a0).c),
        );
        for __tmp_0 in 0..2 {
            Counted::constructor_2(
                &raw mut (*&raw mut (*this).arr)[__tmp_0],
                <LvalueRef<Const<Counted>>>::bind(&(*_a0).arr[(__tmp_0)]),
            );
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, mut _a0: RvalueRef<Holder>) {
        Counted::constructor_2(
            &raw mut (*this).c,
            <LvalueRef<Const<Counted>>>::bind(&(*_a0).c),
        );
        for __tmp_1 in 0..2 {
            Counted::constructor_2(
                &raw mut (*&raw mut (*this).arr)[__tmp_1],
                <LvalueRef<Const<Counted>>>::bind(&(*_a0).arr[(__tmp_1)]),
            );
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct Box_int_ {
    pub val: i32,
}
impl Box_int_ {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).val).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Box_int_>>) {
        (&raw mut (*this).val).write((*o).val);
    }
    pub unsafe fn constructor_3(this: *mut Self, mut _a0: RvalueRef<Box_int_>) {
        (&raw mut (*this).val).write((*_a0).val);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct Owner {
    pub box_: Box_int_,
}
impl Owner {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Owner>>) {
        Box_int_::constructor_2(
            &raw mut (*this).box_,
            <LvalueRef<Const<Box_int_>>>::bind(&(*_a0).box_),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, mut _a0: RvalueRef<Owner>) {
        Box_int_::constructor_3(
            &raw mut (*this).box_,
            <RvalueRef<Box_int_>>::bind(&mut (*_a0).box_),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct OutOfLine {
    pub v: i32,
}
impl OutOfLine {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<OutOfLine>>) {
        (&raw mut (*this).v).write((((*o).v) + (100)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
impl OutOfLine {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, MoveAssignable)]
pub struct Tracked {
    pub copied_from: i32,
}
impl Tracked {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Tracked>>) {
        (&raw mut (*this).copied_from).write(0);
        (*(&raw const (*o).copied_from).cast_mut()).prefix_inc();
    }
}
impl CopyAssignable for Tracked {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<Tracked>>,
    ) -> LvalueRef<Tracked> {
        let this = (this.as_ptr() as *mut Tracked);
        (*(&raw const (*o).copied_from).cast_mut()).prefix_inc();
        return <LvalueRef<Tracked>>::bind(&mut (*this));
    }
}
impl Default for Tracked {
    fn default() -> Self {
        unsafe { Tracked { copied_from: 0 } }
    }
}
pub unsafe fn touch_1(mut t: *const Tracked) {
    (*(&raw const (*t).copied_from).cast_mut()).prefix_inc();
}
pub unsafe fn by_value_2(mut c: ParameterObject<Counted>) -> i32 {
    return (*c).v;
}
pub unsafe fn make_3(__return: *mut Counted, mut v: i32) {
    object!(c, Counted::constructor_1(v));
    Counted::constructor_2(__return, <LvalueRef<Const<Counted>>>::bind(&c));
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct SelfPtr {
    pub self_: *mut SelfPtr,
}
impl SelfPtr {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).self_).write(this);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<SelfPtr>>) {
        (&raw mut (*this).self_).write(this);
    }
    pub unsafe fn constructor_3(this: *mut Self, mut _a0: RvalueRef<SelfPtr>) {
        (&raw mut (*this).self_).write(this);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct EmptyBase {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct Derived {
    pub c: Counted,
}
impl Derived {
    pub unsafe fn constructor_1(this: *mut Self) {
        Counted::constructor_1(&raw mut (*this).c, 20);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Derived>>) {
        Counted::constructor_2(
            &raw mut (*this).c,
            <LvalueRef<Const<Counted>>>::bind(&(*_a0).c),
        );
    }
    pub unsafe fn constructor_4(this: *mut Self, mut _a0: RvalueRef<Derived>) {
        Counted::constructor_2(
            &raw mut (*this).c,
            <LvalueRef<Const<Counted>>>::bind(&(*_a0).c),
        );
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, Counted::constructor_1(1));
    object!(
        b,
        Counted::constructor_2(<LvalueRef<Const<Counted>>>::bind(&a))
    );
    object!(
        c,
        Counted::constructor_2(<LvalueRef<Const<Counted>>>::bind(&a))
    );
    object!(
        d,
        Counted::constructor_2(<LvalueRef<Const<Counted>>>::bind(&a))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (3)));
    assert!(((((b.v) == (1)) && ((c.v) == (1))) && ((d.v) == (1))));
    {
        temporary!(__tmp_2: Counted = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(
                    __tmp_2,
                    Counted::constructor_2(&raw mut __tmp_2, <LvalueRef<Const<Counted>>>::bind(&a))
                );
                by_value_2(ParameterObject::bind(&mut __tmp_2))
            }) == (1))
        )
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (4)));
    object!(e, (Counted), |e| make_3(e, 5,));
    assert!(((e.v) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (5)));
    object!(f, Counted::constructor_1(6));
    assert!(((f.v) == (6)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (5)));
    object!(g, Counted::constructor_1(7));
    object!(
        h,
        Counted::constructor_2(<LvalueRef<Const<Counted>>>::bind(&g))
    );
    assert!(((h.v) == (7)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (6)));
    object!(hold, (Holder), |hold| {
        Counted::constructor_1(&raw mut (*hold).c, 8);
        {
            Counted::constructor_1(&raw mut (*&raw mut (*hold).arr)[0], 9);
            Counted::constructor_1(&raw mut (*&raw mut (*hold).arr)[1], 10);
        };
    });
    object!(
        hold2,
        Holder::constructor_2(<LvalueRef<Const<Holder>>>::bind(&hold))
    );
    assert!(
        ((((hold2.c.v) == (8)) && ((hold2.arr[(0) as usize].v) == (9)))
            && ((hold2.arr[(1) as usize].v) == (10)))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (9)));
    object!(vec_, (CxxVector<Counted>), |vec_| Constructor::construct(
        (vec_),
        ()
    ));
    CxxVector::push_back((&mut vec_).bind_lvalue(), (&mut a).bind_lvalue_const());
    assert!(
        (((*((CxxVector::element((&mut vec_).bind_lvalue(), (0_usize))).as_ptr()
            as *mut Counted))
            .v)
            == (1))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (10)));
    object!(i1, Ignored::constructor_1(1));
    object!(
        i2,
        Ignored::constructor_2(<LvalueRef<Const<Ignored>>>::bind(&i1))
    );
    assert!((((i1.v) == (1)) && ((i2.v) == (-1_i32))));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (11)));
    object!(o, (Owner), |o| {
        Box_int_::constructor_1(&raw mut (*o).box_, 3);
    });
    object!(o2, Owner::constructor_3(<RvalueRef<Owner>>::bind(&mut o)));
    assert!(((o2.box_.val) == (3)));
    object!(ol1, OutOfLine::constructor_1(5));
    object!(
        ol2,
        OutOfLine::constructor_2(<LvalueRef<Const<OutOfLine>>>::bind(&ol1))
    );
    assert!(((ol2.v) == (105)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (12)));
    let mut n: NonConst = <NonConst>::default();
    object!(
        n1,
        NonConst::constructor_2(<LvalueRef<NonConst>>::bind(&mut n))
    );
    let cn: NonConst = <NonConst>::default();
    object!(
        n2,
        NonConst::constructor_3(<LvalueRef<Const<NonConst>>>::bind(&cn))
    );
    assert!(((n1.mark) == (1)));
    assert!(((n2.mark) == (10)));
    let mut t1: Tracked = <Tracked>::default();
    object!(
        t2,
        Tracked::constructor_2(<LvalueRef<Const<Tracked>>>::bind(&t1))
    );
    assign!(t2 = t1);
    assert!(((t1.copied_from) == (2)));
    let ct: Tracked = <Tracked>::default();
    object!(
        t3,
        Tracked::constructor_2(<LvalueRef<Const<Tracked>>>::bind(&ct))
    );
    touch_1((&ct as *const Tracked));
    assert!(((ct.copied_from) == (2)));
    let mut before: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0));
    object!(der, Derived::constructor_1());
    object!(
        der2,
        Derived::constructor_3(<LvalueRef<Const<Derived>>>::bind(&der))
    );
    assert!(
        (((der2.c.v) == (20))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((before) + (1))))
    );
    object!(range, (CxxVector<Counted>), |range| {
        temporary!(__tmp_3: RandomAccessIterator<Counted> = ZeroInitialization::zero_init());
        temporary!(__tmp_4: RandomAccessIterator<Counted> = ZeroInitialization::zero_init());
        {
            Constructor::construct((range), ());
            let mut __pos = CxxVector::<Counted, CxxAllocator<Counted>>::end((range).bind_lvalue());
            CxxVector::<Counted, CxxAllocator<Counted>>::insert_iterators(
                (range).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(
                    __tmp_3,
                    (&raw mut __tmp_3).write(CxxVector::begin((&mut vec_).bind_lvalue()))
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_4,
                    (&raw mut __tmp_4).write(CxxVector::end((&mut vec_).bind_lvalue()))
                ))
                .bind_parameter_object(),
            );
        }
    });
    assert!(
        ((((*((CxxVector::element((&mut range).bind_lvalue(), (0_usize))).as_ptr()
            as *mut Counted))
            .v)
            == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((before) + (2))))
    );
    object!(selfs, (CxxVector<SelfPtr>), |selfs| Constructor::construct(
        (selfs),
        ()
    ));
    CxxVector::reserve((&mut selfs).bind_lvalue(), (2_usize));
    {
        temporary!(__tmp_5: SelfPtr = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut selfs).bind_lvalue(),
            (temporary!(__tmp_5, SelfPtr::constructor_1(&raw mut __tmp_5))).bind_rvalue(),
        )
    };
    object!(self_src, SelfPtr::constructor_1());
    CxxVector::push_back(
        (&mut selfs).bind_lvalue(),
        (&mut self_src).bind_lvalue_const(),
    );
    assert!(
        ((((*((CxxVector::element((&mut selfs).bind_lvalue(), (0_usize))).as_ptr()
            as *mut SelfPtr))
            .self_)
            == (&mut (*((CxxVector::element((&mut selfs).bind_lvalue(), (0_usize))).as_ptr()
                as *mut SelfPtr)) as *mut SelfPtr))
            && (((*((CxxVector::element((&mut selfs).bind_lvalue(), (1_usize))).as_ptr()
                as *mut SelfPtr))
                .self_)
                == (&mut (*((CxxVector::element((&mut selfs).bind_lvalue(), (1_usize))).as_ptr()
                    as *mut SelfPtr)) as *mut SelfPtr)))
    );
    object!(temps, (CxxVector<Counted>), |temps| Constructor::construct(
        (temps),
        ()
    ));
    CxxVector::reserve((&mut temps).bind_lvalue(), (1_usize));
    {
        temporary!(__tmp_6: Counted = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut temps).bind_lvalue(),
            (temporary!(__tmp_6, Counted::constructor_1(&raw mut __tmp_6, 30))).bind_rvalue(),
        )
    };
    assert!(
        ((((*((CxxVector::element((&mut temps).bind_lvalue(), (0_usize))).as_ptr()
            as *mut Counted))
            .v)
            == (30))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((before) + (3))))
    );
    return 0;
}
impl Constructor<(LvalueRef<Self>,)> for Counted {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Self>,)) {
        let (mut args,) = __args;
        Counted::constructor_2(__return, (args.as_ptr() as *mut Self).bind_lvalue_const());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Counted {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        Counted::constructor_2(__return, (args.as_ptr() as *const Self).bind_lvalue_const());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Counted {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (mut args,) = __args;
        Counted::constructor_2(__return, (args.as_ptr() as *mut Self).bind_lvalue_const());
    }
}
impl Constructor<(RvalueRef<Self>,)> for SelfPtr {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (mut args,) = __args;
        SelfPtr::constructor_3(__return, (args.as_ptr() as *mut Self).bind_rvalue());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for SelfPtr {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        SelfPtr::constructor_2(__return, (args.as_ptr() as *const Self).bind_lvalue_const());
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
}
