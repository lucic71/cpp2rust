extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct MoveOnly {
    #[offset(0)]
    pub v: i32,
}
impl MoveOnly {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<MoveOnly>) {
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
    }
}
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct ConstMove {
    #[offset(0)]
    pub mark: i32,
}
impl ConstMove {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, o: RvalueRef<ConstMove>) {
        field!(this, mark).write((o.with(|__s| __s.mark) + 1));
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Const<ConstMove>>) {
        field!(this, mark).write((o.with(|__s| __s.mark) + 10));
    }
}
impl Default for ConstMove {
    fn default() -> Self {
        { ConstMove { mark: 0 } }
    }
}
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(12)]
pub struct ThrowingMove {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub copies: i32,
    #[offset(8)]
    pub moves: i32,
}
impl ThrowingMove {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
        field!(this, copies).write(0);
        field!(this, moves).write(0);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<ThrowingMove>>) {
        field!(this, v).write(o.with(|__s| __s.v));
        field!(this, copies).write((o.with(|__s| __s.copies) + 1));
        field!(this, moves).write(o.with(|__s| __s.moves));
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<ThrowingMove>) {
        field!(this, v).write(o.with(|__s| __s.v));
        field!(this, copies).write(o.with(|__s| __s.copies));
        field!(this, moves).write((o.with(|__s| __s.moves) + 1));
        field!(o, v).write(0);
    }
}
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(12)]
pub struct NoexceptMove {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub copies: i32,
    #[offset(8)]
    pub moves: i32,
}
impl NoexceptMove {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
        field!(this, copies).write(0);
        field!(this, moves).write(0);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<NoexceptMove>>) {
        field!(this, v).write(o.with(|__s| __s.v));
        field!(this, copies).write((o.with(|__s| __s.copies) + 1));
        field!(this, moves).write(o.with(|__s| __s.moves));
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<NoexceptMove>) {
        field!(this, v).write(o.with(|__s| __s.v));
        field!(this, copies).write(o.with(|__s| __s.copies));
        field!(this, moves).write((o.with(|__s| __s.moves) + 1));
        field!(o, v).write(0);
    }
}
pub fn by_value_0(m: ParameterObject<MoveOnly>) -> i32 {
    return m.with(|__s| __s.v);
}
pub fn make_1(__return: Ptr<MoveOnly>, mut v: i32) {
    object!(m, MoveOnly::constructor_1(v));
    MoveOnly::constructor_3(
        __return.clone(),
        (((m.as_pointer()).bind_lvalue()).clone()).bind_rvalue(),
    );
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, MoveOnly::constructor_1(1));
    object!(
        b,
        MoveOnly::constructor_3((((a.as_pointer()).bind_lvalue()).clone()).bind_rvalue())
    );
    assert!(({ (*b.borrow()).v } == 1));
    assert!(({ (*a.borrow()).v } == 0));
    object!(
        c,
        MoveOnly::constructor_3((((b.as_pointer()).bind_lvalue()).clone()).bind_rvalue())
    );
    assert!(({ (*c.borrow()).v } == 1));
    assert!(({ (*b.borrow()).v } == 0));
    object!(
        d,
        MoveOnly::constructor_3((((c.as_pointer()).bind_lvalue()).clone()).bind_rvalue())
    );
    assert!(({ (*d.borrow()).v } == 1));
    assert!(({ (*c.borrow()).v } == 0));
    object!(e, (MoveOnly), |e| ({ make_1(e.clone(), 5,) }));
    assert!(({ (*e.borrow()).v } == 5));
    {
        temporary!(__tmp_0: Value<MoveOnly > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_0, MoveOnly::constructor_1(__tmp_0.as_pointer(), 6));
                by_value_0(ParameterObject::bind(__tmp_0.as_pointer()))
            }) == 6)
        )
    };
    {
        temporary!(__tmp_1: Value<MoveOnly > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(
                    __tmp_1,
                    MoveOnly::constructor_3(
                        __tmp_1.as_pointer(),
                        (((e.as_pointer()).bind_lvalue()).clone()).bind_rvalue()
                    )
                );
                by_value_0(ParameterObject::bind(__tmp_1.as_pointer()))
            }) == 5)
        )
    };
    assert!(({ (*e.borrow()).v } == 0));
    object!(vec_, (CxxVector<MoveOnly>), |vec_| Constructor::construct(
        (vec_.clone()),
        ()
    ));
    {
        temporary!(__tmp_2: Value<MoveOnly > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (vec_.as_pointer()).bind_lvalue(),
            (temporary!(__tmp_2, MoveOnly::constructor_1(__tmp_2.as_pointer(), 7))).bind_rvalue(),
        )
    };
    object!(f, MoveOnly::constructor_1(8));
    CxxVector::push_back_rvalue(
        (vec_.as_pointer()).bind_lvalue(),
        (((f.as_pointer()).bind_lvalue()).as_pointer()).bind_rvalue(),
    );
    assert!(
        (((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.v)
            == 7)
            && ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.v)
                == 8))
    );
    assert!(({ (*f.borrow()).v } == 0));
    let m: Value<ConstMove> = Rc::new(RefCell::new(<ConstMove>::default()));
    object!(
        m1,
        ConstMove::constructor_2((((m.as_pointer()).bind_lvalue()).clone()).bind_rvalue())
    );
    let cm: Value<ConstMove> = Rc::new(RefCell::new(<ConstMove>::default()));
    object!(
        m2,
        ConstMove::constructor_3(
            (((cm.as_pointer()).bind_lvalue_const()).clone()).bind_rvalue_const()
        )
    );
    assert!(({ (*m1.borrow()).mark } == 1));
    assert!(({ (*m2.borrow()).mark } == 10));
    object!(t, ThrowingMove::constructor_1(1));
    object!(
        t1,
        ThrowingMove::constructor_2(
            ((move_if_noexcept((t.as_pointer()).bind_lvalue())).clone()).bind_lvalue_const()
        )
    );
    assert!(({ (*t1.borrow()).v } == 1));
    assert!(({ (*t1.borrow()).copies } == 1));
    assert!(({ (*t1.borrow()).moves } == 0));
    assert!(({ (*t.borrow()).v } == 1));
    object!(n, NoexceptMove::constructor_1(2));
    object!(
        n1,
        NoexceptMove::constructor_3(
            ((move_if_noexcept((n.as_pointer()).bind_lvalue())).clone()).bind_rvalue()
        )
    );
    assert!(({ (*n1.borrow()).v } == 2));
    assert!(({ (*n1.borrow()).copies } == 0));
    assert!(({ (*n1.borrow()).moves } == 1));
    assert!(({ (*n.borrow()).v } == 0));
    object!(g, MoveOnly::constructor_1(3));
    object!(
        g1,
        MoveOnly::constructor_3(
            ((move_if_noexcept((g.as_pointer()).bind_lvalue())).clone()).bind_rvalue()
        )
    );
    assert!(({ (*g1.borrow()).v } == 3));
    assert!(({ (*g.borrow()).v } == 0));
    object!(nv, (CxxVector<NoexceptMove>), |nv| Constructor::construct(
        (nv.clone()),
        ()
    ));
    {
        temporary!(__tmp_3: Value<NoexceptMove > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (nv.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_3,
                NoexceptMove::constructor_1(__tmp_3.as_pointer(), 4)
            ))
            .bind_rvalue(),
        )
    };
    assert!(
        ((((CxxVector::element((nv.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.v)
            == 4)
            && ((CxxVector::element((nv.as_pointer()).bind_lvalue(), (0_usize)))
                .as_pointer()
                .with(|__s| __s.moves)
                == 1))
            && ((CxxVector::element((nv.as_pointer()).bind_lvalue(), (0_usize)))
                .as_pointer()
                .with(|__s| __s.copies)
                == 0))
    );
    return 0;
}
impl IsNothrowMoveConstructible for ThrowingMove {
    type Type = FalseType;
}
impl IsCopyConstructible for ThrowingMove {
    type Type = TrueType;
}
impl IsNothrowMoveConstructible for NoexceptMove {
    type Type = TrueType;
}
impl IsCopyConstructible for NoexceptMove {
    type Type = TrueType;
}
impl IsNothrowMoveConstructible for MoveOnly {
    type Type = FalseType;
}
impl IsCopyConstructible for MoveOnly {
    type Type = FalseType;
}
impl Constructor<(RvalueRef<Self>,)> for MoveOnly {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        MoveOnly::constructor_3(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_rvalue(),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for NoexceptMove {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        NoexceptMove::constructor_3(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_rvalue(),
        );
    }
}
pub fn __cpp2rust_init_globals() {}
