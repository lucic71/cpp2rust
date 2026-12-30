// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![forbid(unsafe_code)]

use crate::{
    AsPointer, BidirectionalIterator, ByteRepr, Const, ConstPtr, Constructor, CopyAssignable,
    CopyConstructible, CxxPair, LessThanComparable, LvalueRef, MoveConstructible, ParameterObject,
    Ptr, ReferenceFrom, Value, ZeroInitialization, copy_constructed, cpp_cmp, move_constructed,
};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::ops::Bound;
use std::rc::{Rc, Weak};

impl<K: 'static, V: 'static> ByteRepr for BTreeMap<K, V> {}

// A map keeps a single copy of each key, as C++ does, since copying a key may
// have side effects. Its index points to the keys of the entries, is ordered
// by them with operator< (LessThanComparable), and is searched for a key through a
// pointer to it.
struct MapKey<K: ByteRepr>(ConstPtr<K>);

impl<K: LessThanComparable> Ord for MapKey<K> {
    fn cmp(&self, other: &Self) -> Ordering {
        cpp_cmp(&self.0, &other.0)
    }
}

impl<K: LessThanComparable> PartialOrd for MapKey<K> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<K: LessThanComparable> PartialEq for MapKey<K> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl<K: LessThanComparable> Eq for MapKey<K> {}

pub struct MapNode<T> {
    value: Option<Value<T>>,
    prev: Weak<RefCell<MapNode<T>>>,
    next: Weak<RefCell<MapNode<T>>>,
}

impl<T> MapNode<T> {
    pub(crate) fn header() -> Value<Self> {
        let header = Rc::new(RefCell::new(MapNode {
            value: None,
            prev: Weak::new(),
            next: Weak::new(),
        }));
        {
            let mut node = header.borrow_mut();
            node.prev = Rc::downgrade(&header);
            node.next = Rc::downgrade(&header);
        }
        header
    }

    pub(crate) fn next(node: &Value<Self>) -> Value<Self> {
        node.borrow()
            .next
            .upgrade()
            .expect("ub: increment of an invalid map iterator")
    }

    pub(crate) fn prev(node: &Value<Self>) -> Value<Self> {
        node.borrow()
            .prev
            .upgrade()
            .expect("ub: decrement of an invalid map iterator")
    }

    pub(crate) fn value(node: &Value<Self>) -> Ptr<T>
    where
        T: ByteRepr,
    {
        node.borrow()
            .value
            .as_ref()
            .expect("ub: dereference of end iterator")
            .as_pointer()
    }
}

pub struct Map<K: ByteRepr, T> {
    nodes: BTreeMap<MapKey<K>, Value<MapNode<T>>>,
    header: Value<MapNode<T>>,
}

impl<K: ByteRepr, T> crate::ZeroInitialization for Map<K, T> {
    fn zero_init() -> Self {
        Self::default()
    }
}

impl<K: ByteRepr, T> Default for Map<K, T> {
    fn default() -> Self {
        Self {
            nodes: BTreeMap::new(),
            header: MapNode::header(),
        }
    }
}

impl<K: ByteRepr, T: ByteRepr> ByteRepr for Map<K, T> {}

impl<K: ByteRepr, T> crate::IsNothrowMoveConstructible for Map<K, T> {
    type Type = crate::TrueType;
}

impl<K: ByteRepr, T> crate::IsCopyConstructible for Map<K, T> {
    type Type = crate::TrueType;
}

// A map is copied by copying its keys and values, each with its copy
// constructor.
impl<K, V> Constructor<(LvalueRef<Const<Self>>,)> for Map<K, CxxPair<K, V>>
where
    K: LessThanComparable + CopyConstructible + ZeroInitialization + ByteRepr,
    V: CopyConstructible + ZeroInitialization + ByteRepr,
{
    fn construct(this: Ptr<Self>, (src,): (LvalueRef<Const<Self>>,)) {
        this.write(Self::copied(src.as_pointer()));
    }
}

impl<K, V> Map<K, CxxPair<K, V>>
where
    K: LessThanComparable + CopyConstructible + ZeroInitialization + ByteRepr,
    V: CopyConstructible + ZeroInitialization + ByteRepr,
{
    fn copied(src: ConstPtr<Self>) -> Self {
        let mut map = Self::default();
        let mut prev = map.header.clone();
        let nodes: Vec<_> = src.with(|src| src.nodes.values().cloned().collect());
        for node in nodes {
            let value = node
                .borrow()
                .value
                .clone()
                .expect("map node without a value");
            let entry = CxxPair {
                first: copy_constructed(crate::field_ptr!(value, first)),
                second: copy_constructed(crate::field_ptr!(value, second)),
            };
            prev = map.link_after(prev, entry);
        }
        map
    }
}

impl<K, V> CopyAssignable for Map<K, CxxPair<K, V>>
where
    K: LessThanComparable + CopyConstructible + ZeroInitialization + ByteRepr,
    V: CopyConstructible + ZeroInitialization + ByteRepr,
{
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        let map = Self::copied(src.as_pointer());
        this.as_pointer().write(map);
        this
    }
}

impl<K: LessThanComparable + Clone + ByteRepr, V: Clone + ByteRepr> Clone
    for Map<K, CxxPair<K, V>>
{
    fn clone(&self) -> Self {
        let mut map = Self::default();
        let mut prev = map.header.clone();
        for node in self.nodes.values() {
            let entry = {
                let node = node.borrow();
                let entry = node
                    .value
                    .as_ref()
                    .expect("map node without a value")
                    .borrow();
                CxxPair {
                    first: entry.first.clone(),
                    second: entry.second.clone(),
                }
            };
            prev = map.link_after(prev, entry);
        }
        map
    }
}

impl<K: ByteRepr, T> Map<K, T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
}

impl<K: ByteRepr, T: ByteRepr> Map<K, T> {
    pub fn begin(map: Ptr<Self>) -> BidirectionalIterator<T> {
        BidirectionalIterator::Map(map.with(|map: &Self| MapNode::next(&map.header)))
    }

    pub fn end(map: Ptr<Self>) -> BidirectionalIterator<T> {
        BidirectionalIterator::Map(map.with(|map: &Self| map.header.clone()))
    }
}

type Entry<K, V> = CxxPair<K, V>;
type EntryNode<K, V> = Value<MapNode<Entry<K, V>>>;

impl<K: LessThanComparable + ByteRepr, V: ByteRepr> Map<K, Entry<K, V>> {
    fn link_after(
        &mut self,
        prev: Value<MapNode<Entry<K, V>>>,
        entry: Entry<K, V>,
    ) -> Value<MapNode<Entry<K, V>>> {
        let value = Rc::new(RefCell::new(entry));
        let key = MapKey(crate::field_ptr!(value, first).into());
        let next = MapNode::next(&prev);
        let node = Rc::new(RefCell::new(MapNode {
            value: Some(value),
            prev: Rc::downgrade(&prev),
            next: Rc::downgrade(&next),
        }));
        prev.borrow_mut().next = Rc::downgrade(&node);
        next.borrow_mut().prev = Rc::downgrade(&node);
        self.nodes.insert(key, node.clone());
        node
    }

    // The node with the given key, or else the node after which it goes.
    fn search(&self, key: &ConstPtr<K>) -> Result<EntryNode<K, V>, EntryNode<K, V>> {
        let key = MapKey(key.clone());
        match self
            .nodes
            .range((Bound::Unbounded, Bound::Included(&key)))
            .next_back()
        {
            Some((k, node)) if *k == key => Ok(node.clone()),
            Some((_, node)) => Err(node.clone()),
            None => Err(self.header.clone()),
        }
    }

    fn mapped(node: &Value<MapNode<Entry<K, V>>>) -> Ptr<V> {
        let value = node
            .borrow()
            .value
            .clone()
            .expect("map node without a value");
        crate::field_ptr!(value, second)
    }

    fn insert_after(&mut self, prev: Value<MapNode<Entry<K, V>>>, key: K, value: V) -> Ptr<V> {
        let entry = CxxPair {
            first: key,
            second: value,
        };
        Self::mapped(&self.link_after(prev, entry))
    }

    pub fn get<S>(&self, key: S) -> Option<Value<Entry<K, V>>>
    where
        K: ReferenceFrom<S>,
    {
        let key = K::reference_from(key);
        self.nodes.get(&MapKey(key.as_pointer())).map(|node| {
            node.borrow()
                .value
                .clone()
                .expect("map node without a value")
        })
    }

    fn unlink(node: &Value<MapNode<Entry<K, V>>>) -> Value<MapNode<Entry<K, V>>> {
        let prev = MapNode::prev(node);
        let next = MapNode::next(node);
        prev.borrow_mut().next = Rc::downgrade(&next);
        next.borrow_mut().prev = Rc::downgrade(&prev);
        next
    }
}

// The functions that modify a map take a pointer to it, and borrow it after
// their arguments are evaluated, which may access the map.
impl<K: LessThanComparable + ByteRepr, V: ByteRepr> Map<K, Entry<K, V>> {
    // operator[] with a key that is copied, and a value made by new_value, if
    // inserted.
    pub fn subscript<S>(&mut self, key: S, new_value: impl FnOnce() -> V) -> Ptr<V>
    where
        K: ReferenceFrom<S> + ZeroInitialization + CopyConstructible,
    {
        let key = K::reference_from(key);
        let key = key.as_pointer();
        match self.search(&key) {
            Ok(node) => Self::mapped(&node),
            Err(prev) => self.insert_after(prev, copy_constructed(key), new_value()),
        }
    }

    // operator[] with a key that is moved, and a value made by new_value, if
    // inserted.
    pub fn subscript_move(&mut self, key: Ptr<K>, new_value: impl FnOnce() -> V) -> Ptr<V>
    where
        K: ZeroInitialization + MoveConstructible,
    {
        match self.search(&key.clone().into()) {
            Ok(node) => Self::mapped(&node),
            Err(prev) => self.insert_after(prev, move_constructed(&key), new_value()),
        }
    }

    // emplace and try_emplace: inserts the entry that `entry` makes, unless
    // the map has `key`, and returns an iterator to the entry with the key
    // and whether it was inserted.
    pub fn emplace(
        map: Ptr<Self>,
        key: &ConstPtr<K>,
        entry: impl FnOnce() -> Entry<K, V>,
    ) -> (BidirectionalIterator<Entry<K, V>>, bool) {
        map.with_mut(|map| match map.search(key) {
            Ok(node) => (BidirectionalIterator::Map(node), false),
            Err(prev) => (
                BidirectionalIterator::Map(map.link_after(prev, entry())),
                true,
            ),
        })
    }

    // emplace with an entry that is already made, which is dropped if the map
    // has its key.
    pub fn emplace_entry(
        map: Ptr<Self>,
        entry: Entry<K, V>,
    ) -> (BidirectionalIterator<Entry<K, V>>, bool) {
        let entry = Rc::new(RefCell::new(entry));
        let key: ConstPtr<K> = crate::field_ptr!(entry, first).into();
        let found = map.with(|map| map.search(&key));
        drop(key);
        match found {
            Ok(node) => (BidirectionalIterator::Map(node), false),
            Err(prev) => {
                let entry = Rc::try_unwrap(entry).ok().unwrap().into_inner();
                let node = map.with_mut(|map| map.link_after(prev, entry));
                (BidirectionalIterator::Map(node), true)
            }
        }
    }

    // try_emplace with a key that is copied, and a value made by new_value, if
    // inserted.
    pub fn try_emplace<S>(
        map: Ptr<Self>,
        key: S,
        new_value: impl FnOnce() -> V,
    ) -> (BidirectionalIterator<Entry<K, V>>, bool)
    where
        K: ReferenceFrom<S> + ZeroInitialization + CopyConstructible,
    {
        let key = K::reference_from(key);
        let key = key.as_pointer();
        Self::emplace(map, &key, || CxxPair {
            first: copy_constructed(key.clone()),
            second: new_value(),
        })
    }

    pub fn find<S>(map: Ptr<Self>, key: S) -> BidirectionalIterator<Entry<K, V>>
    where
        K: ReferenceFrom<S>,
    {
        let key = K::reference_from(key);
        BidirectionalIterator::Map(map.with(|map: &Self| {
            let node = map.nodes.get(&MapKey(key.as_pointer()));
            node.unwrap_or(&map.header).clone()
        }))
    }

    pub fn erase(
        map: Ptr<Self>,
        it: ParameterObject<BidirectionalIterator<Entry<K, V>>>,
    ) -> BidirectionalIterator<Entry<K, V>> {
        let node = it
            .as_pointer()
            .with(|BidirectionalIterator::Map(node)| node.clone());
        let value = node
            .borrow()
            .value
            .clone()
            .expect("ub: erase of end iterator");
        let key = crate::field_ptr!(value, first);
        let next = Self::unlink(&node);
        map.with_mut(|map| map.nodes.remove(&MapKey(key.into())));
        BidirectionalIterator::Map(next)
    }

    pub fn erase_key<S>(map: Ptr<Self>, key: S) -> usize
    where
        K: ReferenceFrom<S>,
    {
        let key = K::reference_from(key);
        match map.with_mut(|map| map.nodes.remove(&MapKey(key.as_pointer()))) {
            Some(node) => {
                Self::unlink(&node);
                1
            }
            None => 0,
        }
    }
}

crate::impl_copy_by_clone!(refcount: <K, V> BTreeMap<K, V>);
crate::impl_copy_construct_by_clone!(refcount: <K, V> BTreeMap<K, V>);
crate::impl_move_by_take!(refcount:
    <K, V> BTreeMap<K, V>,
    <K: ByteRepr, T> Map<K, T>,
);

// TODO: destroy the elements; this destructor does nothing.
impl<K: 'static, V: 'static> crate::Destructible for BTreeMap<K, V> {
    fn destroy(_this: LvalueRef<Self>) {}
}

// TODO: destroy the elements; this destructor does nothing.
impl<K: ByteRepr, T: ByteRepr> crate::Destructible for Map<K, T> {
    fn destroy(_this: LvalueRef<Self>) {}
}

// TODO: remove me.
pub fn map_emplace_constructed<T, A, O, Args>(args: Args) -> T
where
    T: crate::Cpp17EmplaceConstructible<A, Args, O> + ZeroInitialization,
    A: ByteRepr + ZeroInitialization,
{
    let alloc: Value<A> = Rc::new(RefCell::new(A::zero_init()));
    let dst: Value<T> = Rc::new(RefCell::new(T::zero_init()));
    <T as crate::Cpp17EmplaceConstructible<A, Args, O>>::emplace_construct(
        LvalueRef::bind(alloc.as_pointer()),
        dst.as_pointer(),
        args,
    );
    Rc::try_unwrap(dst).ok().unwrap().into_inner()
}
