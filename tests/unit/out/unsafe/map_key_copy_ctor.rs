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
pub static mut moves_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut made_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct Key {
    pub k: i32,
}
impl Key {
    pub unsafe fn constructor_1(this: *mut Self, mut k: i32) {
        (&raw mut (*this).k).write(k);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Key>>) {
        let o = (o.as_ptr() as *const Key);
        (&raw mut (*this).k).write((*o).k);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Key>) {
        let o = (o.as_ptr() as *mut Key);
        (&raw mut (*this).k).write((*o).k);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)).prefix_inc();
    }
    pub unsafe fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Key>>) -> bool {
        let this = (this.as_ptr() as *const Key);
        let o = (o.as_ptr() as *const Key);
        return (((*this).k) < ((*o).k));
    }
}
pub unsafe fn make_key_3(__return: *mut Key, mut k: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut made_2)).prefix_inc();
    Key::constructor_1(__return, k);
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut ok: bool = true;
    object!(m, (Map<Key, (Key, i32)>), |m| (m).write(Map::new()));
    object!(a, Key::constructor_1(1));
    object!(b, Key::constructor_1(2));
    object!(c, Key::constructor_1(3));
    (*(((*(&mut m).bind_lvalue().as_ptr())
        .subscript(&*(&mut a).bind_lvalue_const().as_const_ptr(), || 0_i32))
    .as_ptr() as *mut i32)) = 10;
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (1)) as i32))
        != 0;
    (*(((*(&mut m).bind_lvalue().as_ptr())
        .subscript(&*(&mut b).bind_lvalue_const().as_const_ptr(), || 0_i32))
    .as_ptr() as *mut i32)) = 20;
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (2)) as i32))
        != 0;
    (*(((*(&mut m).bind_lvalue().as_ptr())
        .subscript(&*(&mut a).bind_lvalue_const().as_const_ptr(), || 0_i32))
    .as_ptr() as *mut i32)) = 11;
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (2)) as i32))
        != 0;
    {
        temporary!(__tmp_1: BidirectionalIterator<(Key, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_0: *mut (Key, i32) = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & (((*(((&raw const (*(*temporary!(
                __tmp_0,
                (&raw mut __tmp_0).write(
                    Indirection::indirection(
                        (temporary!(
                            __tmp_1,
                            (&raw mut __tmp_1).write(
                                (*(&mut m).bind_lvalue().as_ptr())
                                    .find(&*(&mut a).bind_lvalue_const().as_const_ptr())
                            )
                        ))
                        .bind_lvalue_const()
                    )
                    .as_ptr()
                )
            ))
            .bind_lvalue_const()
            .as_const_ptr())
            .1)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (11)) as i32))
            != 0
    };
    ok = ((ok as i32)
        & ((({
            let __entry = (*(&mut m).bind_lvalue().as_ptr())
                .get(&*(&mut b).bind_lvalue_const().as_const_ptr())
                .expect("out of range!");
            (&raw mut (*__entry).1).bind_lvalue()
        }
        .read())
            == (20)) as i32))
        != 0;
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (2)) as i32))
        != 0;
    {
        temporary!(__tmp_2: Key = ZeroInitialization::zero_init());
        (*(((*(&mut m).bind_lvalue().as_ptr()).subscript_move(
            (temporary!(__tmp_2, make_key_3(&raw mut __tmp_2, 4,)))
                .bind_rvalue()
                .as_ptr(),
            || 0_i32,
        ))
        .as_ptr() as *mut i32)) = 40
    };
    {
        temporary!(__tmp_3: Key = ZeroInitialization::zero_init());
        (*(((*(&mut m).bind_lvalue().as_ptr()).subscript_move(
            (temporary!(__tmp_3, make_key_3(&raw mut __tmp_3, 4,)))
                .bind_rvalue()
                .as_ptr(),
            || 0_i32,
        ))
        .as_ptr() as *mut i32)) = 41
    };
    ok = ((ok as i32)
        & (((((*std::cell::LazyCell::force_mut(&mut *&raw mut made_2)) == (2))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (2)))
            as i32))
        != 0;
    (*(((*(&mut m).bind_lvalue().as_ptr())
        .subscript_move((&mut c).bind_rvalue().as_ptr(), || 0_i32))
    .as_ptr() as *mut i32)) = 30;
    (*(((*(&mut m).bind_lvalue().as_ptr())
        .subscript_move((&mut c).bind_rvalue().as_ptr(), || 0_i32))
    .as_ptr() as *mut i32)) = 31;
    ok = ((ok as i32)
        & (((((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (2))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (2)))
            && ((c.k) == (3))) as i32))
        != 0;
    ok = ((ok as i32)
        & ((((*(&mut m).bind_lvalue_const().as_const_ptr()).len()) == (4_usize)) as i32))
        != 0;
    {
        temporary!(__tmp_5: BidirectionalIterator<(Key, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_4: *mut (Key, i32) = ZeroInitialization::zero_init());
        (*(((*(&mut m).bind_lvalue().as_ptr()).subscript(
            &*(&(*(((&raw const (*(*temporary!(
                __tmp_4,
                (&raw mut __tmp_4).write(
                    Indirection::indirection(
                        (temporary!(
                            __tmp_5,
                            (&raw mut __tmp_5).write((*(&mut m).bind_lvalue().as_ptr()).begin())
                        ))
                        .bind_lvalue_const()
                    )
                    .as_ptr()
                )
            ))
            .bind_lvalue_const()
            .as_const_ptr())
            .0)
                .bind_lvalue_const())
            .as_ptr() as *const Key)))
                .bind_lvalue_const()
                .as_const_ptr(),
            || 0_i32,
        ))
        .as_ptr() as *mut i32)) += 1
    };
    ok = ((ok as i32)
        & ((((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (2))
            && (((*(&mut m).bind_lvalue().as_ptr())
                .subscript(&*(&mut a).bind_lvalue_const().as_const_ptr(), || 0_i32)
                .read())
                == (12))) as i32))
        != 0;
    let mut first: *const Key = {
        temporary!(__tmp_7: BidirectionalIterator<(Key, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_6: *mut (Key, i32) = ZeroInitialization::zero_init());
        (&(*(((&raw const (*(*temporary!(
            __tmp_6,
            (&raw mut __tmp_6).write(
                Indirection::indirection(
                    (temporary!(
                        __tmp_7,
                        (&raw mut __tmp_7).write((*(&mut m).bind_lvalue().as_ptr()).begin())
                    ))
                    .bind_lvalue_const()
                )
                .as_ptr()
            )
        ))
        .bind_lvalue_const()
        .as_const_ptr())
        .0)
            .bind_lvalue_const())
        .as_ptr() as *const Key)) as *const Key)
    };
    {
        temporary!(__tmp_8: Key = ZeroInitialization::zero_init());
        (*(((*(&mut m).bind_lvalue().as_ptr()).subscript_move(
            (temporary!(__tmp_8, Key::constructor_1(&raw mut __tmp_8, 0)))
                .bind_rvalue()
                .as_ptr(),
            || 0_i32,
        ))
        .as_ptr() as *mut i32)) = 0
    };
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (3)) as i32))
        != 0;
    {
        temporary!(__tmp_10: BidirectionalIterator<(Key, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: *mut (Key, i32) = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & (((&(*(((&raw const (*(*temporary!(
                __tmp_9,
                (&raw mut __tmp_9).write(
                    Indirection::indirection(
                        (temporary!(
                            __tmp_10,
                            (&raw mut __tmp_10).write(
                                (*(&mut m).bind_lvalue().as_ptr())
                                    .find(&*(&mut a).bind_lvalue_const().as_const_ptr())
                            )
                        ))
                        .bind_lvalue_const()
                    )
                    .as_ptr()
                )
            ))
            .bind_lvalue_const()
            .as_const_ptr())
            .0)
                .bind_lvalue_const())
            .as_ptr() as *const Key)) as *const Key)
                == (first)) as i32))
            != 0
    };
    object!(n, (Map<Key, (Key, i32)>), |n| Constructor::construct(
        (n),
        ((&mut m).bind_lvalue_const(),)
    ));
    ok = ((ok as i32)
        & (((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((2) + (5))) as i32))
        != 0;
    ok = ((ok as i32)
        & (((((*(&mut n).bind_lvalue_const().as_const_ptr()).len()) == (5_usize))
            && (((*(&mut n).bind_lvalue().as_ptr())
                .subscript(&*(&mut a).bind_lvalue_const().as_const_ptr(), || 0_i32)
                .read())
                == (12))) as i32))
        != 0;
    {
        temporary!(__tmp_11: BidirectionalIterator<(Key, i32)> = ZeroInitialization::zero_init());
        {
            let mut __v: BidirectionalIterator<(Key, i32)> = ZeroInitialization::zero_init();
            (&raw mut __v).write(
                (*(&mut m).bind_lvalue().as_ptr()).erase(
                    &*(temporary!(
                        __tmp_11,
                        (&raw mut __tmp_11).write(
                            (*(&mut m).bind_lvalue().as_ptr())
                                .find(&*(&mut a).bind_lvalue_const().as_const_ptr())
                        )
                    ))
                    .bind_parameter_object()
                    .as_ptr(),
                ),
            );
        }
    };
    ok = ((ok as i32)
        & ((((*(&mut m).bind_lvalue().as_ptr())
            .erase_key(&*(&mut b).bind_lvalue_const().as_const_ptr()))
            == (1_usize)) as i32))
        != 0;
    ok = ((ok as i32)
        & ((((*(&mut m).bind_lvalue().as_ptr())
            .erase_key(&*(&mut b).bind_lvalue_const().as_const_ptr()))
            == (0_usize)) as i32))
        != 0;
    {
        temporary!(__tmp_13: BidirectionalIterator<(Key, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: *mut (Key, i32) = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & ((((*(&mut m).bind_lvalue().as_ptr()).erase_key(
                &*(&(*(((&raw const (*(*temporary!(
                    __tmp_12,
                    (&raw mut __tmp_12).write(
                        Indirection::indirection(
                            (temporary!(
                                __tmp_13,
                                (&raw mut __tmp_13)
                                    .write((*(&mut m).bind_lvalue().as_ptr()).begin())
                            ))
                            .bind_lvalue_const()
                        )
                        .as_ptr()
                    )
                ))
                .bind_lvalue_const()
                .as_const_ptr())
                .0)
                    .bind_lvalue_const())
                .as_ptr() as *const Key)))
                    .bind_lvalue_const()
                    .as_const_ptr(),
            )) == (1_usize)) as i32))
            != 0
    };
    ok = ((ok as i32)
        & ((((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (7))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (3)))
            as i32))
        != 0;
    ok = ((ok as i32)
        & (((((*(&mut m).bind_lvalue_const().as_const_ptr()).len()) == (2_usize))
            && (((*(&mut n).bind_lvalue_const().as_const_ptr()).len()) == (5_usize)))
            as i32))
        != 0;
    let mut sum: i32 = 0;
    {
        object!(__begin1, (BidirectionalIterator<(Key, i32)>), |__begin1| {
            (__begin1).write((*(&mut m).bind_lvalue().as_ptr()).begin())
        });
        object!(__end1, (BidirectionalIterator<(Key, i32)>), |__end1| {
            (__end1).write((*(&mut m).bind_lvalue().as_ptr()).end())
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let entry: *const (Key, i32) =
                &(*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut (Key, i32)));
            sum += (((*(((&raw const (*(entry).bind_lvalue_const().as_const_ptr()).0)
                .bind_lvalue_const())
            .as_ptr() as *const Key))
                .k)
                * (*(((&raw const (*(entry).bind_lvalue_const().as_const_ptr()).1)
                    .bind_lvalue_const())
                .as_ptr() as *const i32)));
        }
    }
    ok = ((ok as i32) & (((sum) == (((3) * (31)) + ((4) * (41)))) as i32)) != 0;
    ok = ((ok as i32)
        & ((((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (7))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (3)))
            as i32))
        != 0;
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_2)),
    );
    return if ok { 0 } else { 1 };
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Key {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_lt(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Key {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        Key::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Key {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Key::constructor_3(__return, RvalueRef::bind(args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
    std::cell::LazyCell::force(&*&raw const moves_1);
    std::cell::LazyCell::force(&*&raw const made_2);
}
