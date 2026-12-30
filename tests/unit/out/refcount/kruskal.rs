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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Edge {
    #[offset(0)]
    pub u: i32,
    #[offset(4)]
    pub v: i32,
    #[offset(8)]
    pub weight: f64,
}
pub fn partition_0(
    arr: LvalueRef<Option<Value<Box<[Edge]>>>>,
    mut start: i32,
    mut end: i32,
) -> i32 {
    let pivot: LvalueRef<Edge> = ((((arr.as_pointer()).clone())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
            None => Ptr::null(),
            Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
        })
        .offset((start as usize))
        .bind_lvalue())
    .clone())
    .bind_lvalue();
    let mut count: i32 = 0;
    {
        let mut i: i32 = (start + 1);
        'loop_: while (i <= end) {
            'for_body: {
                if ({
                    (((arr.as_pointer()).clone())
                        .bind_lvalue_const()
                        .as_pointer()
                        .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
                            None => Ptr::null(),
                            Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                        })
                        .offset((i as usize))
                        .bind_lvalue())
                    .as_pointer()
                    .with(|__s| __s.weight)
                } <= { pivot.with(|__s| __s.weight) })
                {
                    count.postfix_inc();
                }
            }
            i.prefix_inc();
        }
    }
    let mut pidx: i32 = (start + count);
    let mut tmp: Edge = Edge {
        u: (((arr.as_pointer()).clone())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
                None => Ptr::null(),
                Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
            })
            .offset((pidx as usize))
            .bind_lvalue())
        .as_pointer()
        .with(|__s| __s.u),
        v: (((arr.as_pointer()).clone())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
                None => Ptr::null(),
                Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
            })
            .offset((pidx as usize))
            .bind_lvalue())
        .as_pointer()
        .with(|__s| __s.v),
        weight: (((arr.as_pointer()).clone())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
                None => Ptr::null(),
                Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
            })
            .offset((pidx as usize))
            .bind_lvalue())
        .as_pointer()
        .with(|__s| __s.weight),
    };
    (((arr.as_pointer()).clone())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
            None => Ptr::null(),
            Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
        })
        .offset((pidx as usize))
        .bind_lvalue())
    .as_pointer()
    .write(Edge {
        u: (((arr.as_pointer()).clone())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
                None => Ptr::null(),
                Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
            })
            .offset((start as usize))
            .bind_lvalue())
        .as_pointer()
        .with(|__s| __s.u),
        v: (((arr.as_pointer()).clone())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
                None => Ptr::null(),
                Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
            })
            .offset((start as usize))
            .bind_lvalue())
        .as_pointer()
        .with(|__s| __s.v),
        weight: (((arr.as_pointer()).clone())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
                None => Ptr::null(),
                Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
            })
            .offset((start as usize))
            .bind_lvalue())
        .as_pointer()
        .with(|__s| __s.weight),
    });
    (((arr.as_pointer()).clone())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
            None => Ptr::null(),
            Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
        })
        .offset((start as usize))
        .bind_lvalue())
    .as_pointer()
    .write(Edge {
        u: tmp.u,
        v: tmp.v,
        weight: tmp.weight,
    });
    let mut i: i32 = start;
    let mut j: i32 = end;
    'loop_: while (i < pidx) && (j > pidx) {
        'loop_: while ({
            (((arr.as_pointer()).clone())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
                    None => Ptr::null(),
                    Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                })
                .offset((i as usize))
                .bind_lvalue())
            .as_pointer()
            .with(|__s| __s.weight)
        } <= { pivot.with(|__s| __s.weight) })
        {
            i.prefix_inc();
        }
        'loop_: while ({
            (((arr.as_pointer()).clone())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
                    None => Ptr::null(),
                    Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                })
                .offset((j as usize))
                .bind_lvalue())
            .as_pointer()
            .with(|__s| __s.weight)
        } > { pivot.with(|__s| __s.weight) })
        {
            j.prefix_dec();
        }
        if (i < pidx) && (j > pidx) {
            tmp = Edge {
                u: (((arr.as_pointer()).clone())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
                        None => Ptr::null(),
                        Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                    })
                    .offset((i as usize))
                    .bind_lvalue())
                .as_pointer()
                .with(|__s| __s.u),
                v: (((arr.as_pointer()).clone())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
                        None => Ptr::null(),
                        Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                    })
                    .offset((i as usize))
                    .bind_lvalue())
                .as_pointer()
                .with(|__s| __s.v),
                weight: (((arr.as_pointer()).clone())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
                        None => Ptr::null(),
                        Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                    })
                    .offset((i as usize))
                    .bind_lvalue())
                .as_pointer()
                .with(|__s| __s.weight),
            };
            (((arr.as_pointer()).clone())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
                    None => Ptr::null(),
                    Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                })
                .offset((i as usize))
                .bind_lvalue())
            .as_pointer()
            .write(Edge {
                u: (((arr.as_pointer()).clone())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
                        None => Ptr::null(),
                        Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                    })
                    .offset((j as usize))
                    .bind_lvalue())
                .as_pointer()
                .with(|__s| __s.u),
                v: (((arr.as_pointer()).clone())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
                        None => Ptr::null(),
                        Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                    })
                    .offset((j as usize))
                    .bind_lvalue())
                .as_pointer()
                .with(|__s| __s.v),
                weight: (((arr.as_pointer()).clone())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
                        None => Ptr::null(),
                        Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                    })
                    .offset((j as usize))
                    .bind_lvalue())
                .as_pointer()
                .with(|__s| __s.weight),
            });
            (((arr.as_pointer()).clone())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
                    None => Ptr::null(),
                    Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                })
                .offset((j as usize))
                .bind_lvalue())
            .as_pointer()
            .write(Edge {
                u: tmp.u,
                v: tmp.v,
                weight: tmp.weight,
            });
            i.postfix_inc();
            j.postfix_dec();
        }
    }
    return pidx;
}
pub fn quicksort_1(arr: LvalueRef<Option<Value<Box<[Edge]>>>>, mut start: i32, mut end: i32) {
    if (start >= end) {
        return;
    }
    let mut p: i32 = ({ partition_0(((arr).clone()).bind_lvalue(), start, end) });
    ({ quicksort_1(((arr).clone()).bind_lvalue(), start, (p - 1)) });
    ({ quicksort_1(((arr).clone()).bind_lvalue(), (p + 1), end) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct DisjointSet {
    #[offset(0)]
    #[byte_size(8)]
    pub rank: Option<Value<Box<[i32]>>>,
    #[offset(8)]
    #[byte_size(8)]
    pub parent: Option<Value<Box<[i32]>>>,
    #[offset(16)]
    pub n: i32,
}
impl DisjointSet {
    pub fn makeSet(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let mut i: i32 = 0;
            'loop_: while (i < this.with(|__s| __s.n)) {
                'for_body: {
                    ((field_ptr!(this, parent))
                        .bind_lvalue_const()
                        .as_pointer()
                        .with(|__p: &Option<Value<Box<[i32]>>>| match __p {
                            None => Ptr::null(),
                            Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                        })
                        .offset((i as usize))
                        .bind_lvalue())
                    .as_pointer()
                    .write(i);
                    ((field_ptr!(this, rank))
                        .bind_lvalue_const()
                        .as_pointer()
                        .with(|__p: &Option<Value<Box<[i32]>>>| match __p {
                            None => Ptr::null(),
                            Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                        })
                        .offset((i as usize))
                        .bind_lvalue())
                    .as_pointer()
                    .write(1);
                }
                i.postfix_inc();
            }
        }
    }
    pub fn find(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = this.as_pointer();
        if (((field_ptr!(this, parent))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[i32]>>>| match __p {
                None => Ptr::null(),
                Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
            })
            .offset((x as usize))
            .bind_lvalue()
            .read())
            != x)
        {
            let __rhs = ({
                DisjointSet::find(
                    LvalueRef::bind(this.clone()),
                    ((field_ptr!(this, parent))
                        .bind_lvalue_const()
                        .as_pointer()
                        .with(|__p: &Option<Value<Box<[i32]>>>| match __p {
                            None => Ptr::null(),
                            Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                        })
                        .offset((x as usize))
                        .bind_lvalue()
                        .read()),
                )
            });
            ((field_ptr!(this, parent))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[i32]>>>| match __p {
                    None => Ptr::null(),
                    Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                })
                .offset((x as usize))
                .bind_lvalue())
            .as_pointer()
            .write(__rhs);
        }
        return ((field_ptr!(this, parent))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[i32]>>>| match __p {
                None => Ptr::null(),
                Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
            })
            .offset((x as usize))
            .bind_lvalue()
            .read());
    }
    pub fn merge(this: LvalueRef<Self>, mut x: i32, mut y: i32) {
        let this = this.as_pointer();
        let mut xset: i32 = ({ DisjointSet::find(LvalueRef::bind(this.clone()), x) });
        let mut yset: i32 = ({ DisjointSet::find(LvalueRef::bind(this.clone()), y) });
        if (xset == yset) {
            return;
        }
        if (((field_ptr!(this, rank))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[i32]>>>| match __p {
                None => Ptr::null(),
                Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
            })
            .offset((xset as usize))
            .bind_lvalue()
            .read())
            < ((field_ptr!(this, rank))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[i32]>>>| match __p {
                    None => Ptr::null(),
                    Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                })
                .offset((yset as usize))
                .bind_lvalue()
                .read()))
        {
            ((field_ptr!(this, parent))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[i32]>>>| match __p {
                    None => Ptr::null(),
                    Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                })
                .offset((xset as usize))
                .bind_lvalue())
            .as_pointer()
            .write(yset);
        } else if (((field_ptr!(this, rank))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[i32]>>>| match __p {
                None => Ptr::null(),
                Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
            })
            .offset((xset as usize))
            .bind_lvalue()
            .read())
            > ((field_ptr!(this, rank))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[i32]>>>| match __p {
                    None => Ptr::null(),
                    Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                })
                .offset((yset as usize))
                .bind_lvalue()
                .read()))
        {
            ((field_ptr!(this, parent))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[i32]>>>| match __p {
                    None => Ptr::null(),
                    Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                })
                .offset((yset as usize))
                .bind_lvalue())
            .as_pointer()
            .write(xset);
        } else {
            ((field_ptr!(this, parent))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[i32]>>>| match __p {
                    None => Ptr::null(),
                    Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                })
                .offset((yset as usize))
                .bind_lvalue())
            .as_pointer()
            .write(xset);
            ((field_ptr!(this, rank))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[i32]>>>| match __p {
                    None => Ptr::null(),
                    Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                })
                .offset((xset as usize))
                .bind_lvalue())
            .as_pointer()
            .write(
                (((field_ptr!(this, rank))
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[i32]>>>| match __p {
                        None => Ptr::null(),
                        Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                    })
                    .offset((xset as usize))
                    .bind_lvalue()
                    .read())
                    + 1),
            );
        }
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<DisjointSet>) {
        (field_ptr!(this, rank)).write(
            (field_ptr!(_a0.as_pointer(), rank))
                .bind_rvalue()
                .as_pointer()
                .with_mut(Option::take),
        );
        (field_ptr!(this, parent)).write(
            (field_ptr!(_a0.as_pointer(), parent))
                .bind_rvalue()
                .as_pointer()
                .with_mut(Option::take),
        );
        field!(this, n).write({ (*_a0.upgrade().deref()).n });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        (field_ptr!(this, rank)).write(None);
        (field_ptr!(this, parent)).write(None);
        field!(this, n).write(0_i32);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(16)]
pub struct Graph {
    #[offset(0)]
    #[byte_size(8)]
    pub edges: Option<Value<Box<[Edge]>>>,
    #[offset(8)]
    pub V: i32,
    #[offset(12)]
    pub E: i32,
}
impl Graph {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Graph>) {
        (field_ptr!(this, edges)).write(
            (field_ptr!(_a0.as_pointer(), edges))
                .bind_rvalue()
                .as_pointer()
                .with_mut(Option::take),
        );
        field!(this, V).write({ (*_a0.upgrade().deref()).V });
        field!(this, E).write({ (*_a0.upgrade().deref()).E });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        (field_ptr!(this, edges)).write(None);
        field!(this, V).write(0_i32);
        field!(this, E).write(0_i32);
    }
}
pub fn MSTKruskal_2(graph: LvalueRef<Graph>) -> f64 {
    ({
        quicksort_1(
            <LvalueRef<Option<Value<Box<[Edge]>>>>>::bind(field_ptr!(graph.as_pointer(), edges)),
            0,
            (graph.with(|__s| __s.E) - 1),
        )
    });
    object!(set, (DisjointSet), |set| {
        (field_ptr!(set.clone(), rank)).write(Some(Rc::new(RefCell::new(
            (0..(graph.with(|__s| __s.V) as usize))
                .map(|_| 0_i32)
                .collect::<Box<[_]>>(),
        ))));
        (field_ptr!(set.clone(), parent)).write(Some(Rc::new(RefCell::new(
            (0..(graph.with(|__s| __s.V) as usize))
                .map(|_| 0_i32)
                .collect::<Box<[_]>>(),
        ))));
        (field_ptr!(set.clone(), n)).write(graph.with(|__s| __s.V));
    });
    ({ DisjointSet::makeSet(LvalueRef::bind(set.as_pointer())) });
    let mut total_weight: f64 = 0_f64;
    {
        let mut i: i32 = 0;
        'loop_: while ({ i } < { graph.with(|__s| __s.E) }) {
            'for_body: {
                let mut x: i32 = ((field_ptr!(graph.as_pointer(), edges))
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
                        None => Ptr::null(),
                        Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                    })
                    .offset((i as usize))
                    .bind_lvalue())
                .as_pointer()
                .with(|__s| __s.u);
                let mut y: i32 = ((field_ptr!(graph.as_pointer(), edges))
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
                        None => Ptr::null(),
                        Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                    })
                    .offset((i as usize))
                    .bind_lvalue())
                .as_pointer()
                .with(|__s| __s.v);
                let mut w: f64 = ((field_ptr!(graph.as_pointer(), edges))
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
                        None => Ptr::null(),
                        Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
                    })
                    .offset((i as usize))
                    .bind_lvalue())
                .as_pointer()
                .with(|__s| __s.weight);
                if (({ DisjointSet::find(LvalueRef::bind(set.as_pointer()), x) })
                    != ({ DisjointSet::find(LvalueRef::bind(set.as_pointer()), y) }))
                {
                    ({ DisjointSet::merge(LvalueRef::bind(set.as_pointer()), x, y) });
                    total_weight += w;
                }
            }
            i.prefix_inc();
        }
    }
    return total_weight;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut V: i32 = 4;
    let mut E: i32 = 5;
    object!(graph, (Graph), |graph| {
        (field_ptr!(graph.clone(), edges)).write(Some(Rc::new(RefCell::new(
            (0..(E as usize))
                .map(|_| <Edge>::default())
                .collect::<Box<[_]>>(),
        ))));
        (field_ptr!(graph.clone(), V)).write(V);
        (field_ptr!(graph.clone(), E)).write(E);
    });
    ((field_ptr!(graph.as_pointer(), edges))
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
            None => Ptr::null(),
            Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
        })
        .offset((0_usize))
        .bind_lvalue())
    .as_pointer()
    .write(Edge {
        u: 0,
        v: 1,
        weight: 10_f64,
    });
    ((field_ptr!(graph.as_pointer(), edges))
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
            None => Ptr::null(),
            Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
        })
        .offset((1_usize))
        .bind_lvalue())
    .as_pointer()
    .write(Edge {
        u: 1,
        v: 3,
        weight: 15_f64,
    });
    ((field_ptr!(graph.as_pointer(), edges))
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
            None => Ptr::null(),
            Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
        })
        .offset((2_usize))
        .bind_lvalue())
    .as_pointer()
    .write(Edge {
        u: 2,
        v: 3,
        weight: 4_f64,
    });
    ((field_ptr!(graph.as_pointer(), edges))
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
            None => Ptr::null(),
            Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
        })
        .offset((3_usize))
        .bind_lvalue())
    .as_pointer()
    .write(Edge {
        u: 2,
        v: 0,
        weight: 6_f64,
    });
    ((field_ptr!(graph.as_pointer(), edges))
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<Box<[Edge]>>>| match __p {
            None => Ptr::null(),
            Some(__array) => decay_copy(__array.as_pointer().bind_lvalue()),
        })
        .offset((4_usize))
        .bind_lvalue())
    .as_pointer()
    .write(Edge {
        u: 0,
        v: 3,
        weight: 5_f64,
    });
    let mut total_weight: f64 = ({ MSTKruskal_2(<LvalueRef<Graph>>::bind(graph.as_pointer())) });
    assert!((total_weight == 19_f64));
    return 0;
}
impl Constructor<()> for Edge {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub fn __cpp2rust_init_globals() {}
