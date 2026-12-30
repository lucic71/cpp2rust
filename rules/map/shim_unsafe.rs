// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    BidirectionalIteratorUnsafe, ByteRepr, Const, ConstructorUnsafe, CopyAssignableUnsafe,
    CopyConstructibleUnsafe, CxxPairUnsafe, LessThanComparableUnsafe, LvalueRef, LvalueRefUnsafe,
    Map, MoveConstructibleUnsafe, copy_constructed_unsafe, move_constructed_unsafe,
};
use std::cmp::Ordering;
use std::collections::BTreeMap;

pub struct MapNodeUnsafe<T> {
    value: Option<T>,
    prev: *mut MapNodeUnsafe<T>,
    next: *mut MapNodeUnsafe<T>,
}

impl<T> MapNodeUnsafe<T> {
    fn header() -> Box<Self> {
        let mut header = Box::new(MapNodeUnsafe {
            value: None,
            prev: std::ptr::null_mut(),
            next: std::ptr::null_mut(),
        });
        let ptr: *mut Self = &mut *header;
        header.prev = ptr;
        header.next = ptr;
        header
    }

    pub(crate) fn next(node: *mut Self) -> *mut Self {
        unsafe { (*node).next }
    }

    pub(crate) fn prev(node: *mut Self) -> *mut Self {
        unsafe { (*node).prev }
    }

    pub(crate) fn value(node: *mut Self) -> *mut T {
        unsafe {
            (*node)
                .value
                .as_mut()
                .expect("ub: dereference of end iterator") as *mut T
        }
    }
}

// The index of an MapUnsafe points to the keys of the entries, which are in
// the nodes, so that each key has a single copy, as in Map.
struct UnsafeMapKey<K>(*const K);

impl<K: LessThanComparableUnsafe> Ord for UnsafeMapKey<K> {
    fn cmp(&self, other: &Self) -> Ordering {
        unsafe {
            if K::is_less(
                LvalueRefUnsafe::<Const<K>>::bind(self.0),
                LvalueRefUnsafe::<Const<K>>::bind(other.0),
            ) {
                Ordering::Less
            } else if K::is_less(
                LvalueRefUnsafe::<Const<K>>::bind(other.0),
                LvalueRefUnsafe::<Const<K>>::bind(self.0),
            ) {
                Ordering::Greater
            } else {
                Ordering::Equal
            }
        }
    }
}

impl<K: LessThanComparableUnsafe> PartialOrd for UnsafeMapKey<K> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<K: LessThanComparableUnsafe> PartialEq for UnsafeMapKey<K> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl<K: LessThanComparableUnsafe> Eq for UnsafeMapKey<K> {}

pub struct MapUnsafe<K, T> {
    nodes: BTreeMap<UnsafeMapKey<K>, Box<MapNodeUnsafe<T>>>,
    header: Box<MapNodeUnsafe<T>>,
}

impl<K, T> Default for MapUnsafe<K, T> {
    fn default() -> Self {
        Self {
            nodes: BTreeMap::new(),
            header: MapNodeUnsafe::header(),
        }
    }
}

impl<K: 'static, T: 'static> ByteRepr for MapUnsafe<K, T> {}

impl<K, T> crate::ZeroInitializationUnsafe for MapUnsafe<K, T> {
    unsafe fn zero_init() -> Self {
        Self::default()
    }
}

impl<K, T> crate::IsNothrowMoveConstructible for MapUnsafe<K, T> {
    type Type = crate::TrueType;
}

impl<K, T> crate::IsCopyConstructible for MapUnsafe<K, T> {
    type Type = crate::TrueType;
}

impl<K, T> crate::Decay for MapUnsafe<K, T> {
    type Type = Self;
}

impl<K: LessThanComparableUnsafe + CopyConstructibleUnsafe, V: CopyConstructibleUnsafe>
    MapUnsafe<K, CxxPairUnsafe<K, V>>
{
    // A copy of the map, which copies its keys and values, each with its copy
    // constructor.
    unsafe fn copied(&self) -> Self {
        let mut map = Self::default();
        let mut prev = map.header_ptr();
        for node in self.nodes.values() {
            let entry = node.value.as_ref().expect("map node without a value");
            let entry = unsafe {
                CxxPairUnsafe {
                    first: copy_constructed_unsafe(&entry.first),
                    second: copy_constructed_unsafe(&entry.second),
                }
            };
            prev = map.link_after(prev, entry);
        }
        map
    }
}

impl<K: LessThanComparableUnsafe + CopyConstructibleUnsafe, V: CopyConstructibleUnsafe>
    ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for MapUnsafe<K, CxxPairUnsafe<K, V>>
{
    unsafe fn construct(this: *mut Self, (src,): (LvalueRefUnsafe<Const<Self>>,)) {
        let src = src.as_const_ptr();
        unsafe { std::ptr::write(this, (*src).copied()) }
    }
}

impl<K: LessThanComparableUnsafe + CopyConstructibleUnsafe, V: CopyConstructibleUnsafe>
    CopyAssignableUnsafe for MapUnsafe<K, CxxPairUnsafe<K, V>>
{
    unsafe fn copy_assign(
        this: LvalueRefUnsafe<Self>,
        src: LvalueRefUnsafe<Const<Self>>,
    ) -> LvalueRefUnsafe<Self> {
        let src = src.as_const_ptr();
        unsafe { *this.as_ptr() = (*src).copied() };
        this
    }
}

impl<K: LessThanComparableUnsafe + Clone, V: Clone> Clone for MapUnsafe<K, CxxPairUnsafe<K, V>> {
    fn clone(&self) -> Self {
        let mut map = Self::default();
        let mut prev = map.header_ptr();
        for node in self.nodes.values() {
            let entry = node.value.as_ref().expect("map node without a value");
            let entry = CxxPairUnsafe {
                first: entry.first.clone(),
                second: entry.second.clone(),
            };
            prev = map.link_after(prev, entry);
        }
        map
    }
}

impl<K, T> MapUnsafe<K, T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    fn header_ptr(&self) -> *mut MapNodeUnsafe<T> {
        &*self.header as *const MapNodeUnsafe<T> as *mut MapNodeUnsafe<T>
    }

    pub fn begin(&self) -> BidirectionalIteratorUnsafe<T> {
        BidirectionalIteratorUnsafe::Map(MapNodeUnsafe::next(self.header_ptr()))
    }

    pub fn end(&self) -> BidirectionalIteratorUnsafe<T> {
        BidirectionalIteratorUnsafe::Map(self.header_ptr())
    }
}

type UnsafeEntryNode<K, V> = *mut MapNodeUnsafe<CxxPairUnsafe<K, V>>;

impl<K: LessThanComparableUnsafe, V> MapUnsafe<K, CxxPairUnsafe<K, V>> {
    fn link_after(
        &mut self,
        prev: *mut MapNodeUnsafe<CxxPairUnsafe<K, V>>,
        entry: CxxPairUnsafe<K, V>,
    ) -> *mut MapNodeUnsafe<CxxPairUnsafe<K, V>> {
        let next = MapNodeUnsafe::next(prev);
        let mut node = Box::new(MapNodeUnsafe {
            value: Some(entry),
            prev,
            next,
        });
        let ptr: *mut MapNodeUnsafe<CxxPairUnsafe<K, V>> = &mut *node;
        unsafe {
            (*prev).next = ptr;
            (*next).prev = ptr;
        }
        let key = UnsafeMapKey(unsafe { &(*MapNodeUnsafe::value(ptr)).first });
        self.nodes.insert(key, node);
        ptr
    }

    // The node with the given key, or else the node after which it goes.
    fn search(&self, key: &K) -> Result<UnsafeEntryNode<K, V>, UnsafeEntryNode<K, V>> {
        let key = UnsafeMapKey(key);
        match self.nodes.range(..=&key).next_back() {
            Some((k, node)) => {
                let node = &**node as *const MapNodeUnsafe<CxxPairUnsafe<K, V>>
                    as *mut MapNodeUnsafe<CxxPairUnsafe<K, V>>;
                if *k == key { Ok(node) } else { Err(node) }
            }
            None => Err(self.header_ptr()),
        }
    }

    fn mapped(node: *mut MapNodeUnsafe<CxxPairUnsafe<K, V>>) -> LvalueRefUnsafe<V> {
        unsafe { LvalueRefUnsafe::bind(&raw mut (*MapNodeUnsafe::value(node)).second) }
    }

    // operator[] with a key that is copied, and a value made by new_value, if
    // inserted.
    pub fn subscript(&mut self, key: &K, new_value: impl FnOnce() -> V) -> LvalueRefUnsafe<V>
    where
        K: CopyConstructibleUnsafe,
    {
        match self.search(key) {
            Ok(node) => Self::mapped(node),
            Err(prev) => {
                let key = unsafe { copy_constructed_unsafe(key) };
                let entry = CxxPairUnsafe {
                    first: key,
                    second: new_value(),
                };
                Self::mapped(self.link_after(prev, entry))
            }
        }
    }

    /// operator[] with a key that is moved, and a value made by new_value, if
    /// inserted.
    ///
    /// # Safety
    /// `key` must point to a live key.
    pub unsafe fn subscript_move(
        &mut self,
        key: *mut K,
        new_value: impl FnOnce() -> V,
    ) -> LvalueRefUnsafe<V>
    where
        K: MoveConstructibleUnsafe,
    {
        match self.search(unsafe { &*key }) {
            Ok(node) => Self::mapped(node),
            Err(prev) => {
                let key = unsafe { move_constructed_unsafe(key) };
                let entry = CxxPairUnsafe {
                    first: key,
                    second: new_value(),
                };
                Self::mapped(self.link_after(prev, entry))
            }
        }
    }

    // emplace and try_emplace: inserts the entry, unless the map has its key,
    // and returns an iterator to the entry with the key and whether it was
    // inserted.
    pub fn emplace(
        &mut self,
        entry: CxxPairUnsafe<K, V>,
    ) -> CxxPairUnsafe<BidirectionalIteratorUnsafe<CxxPairUnsafe<K, V>>, bool> {
        match self.search(&entry.first) {
            Ok(node) => CxxPairUnsafe {
                first: BidirectionalIteratorUnsafe::Map(node),
                second: false,
            },
            Err(prev) => CxxPairUnsafe {
                first: BidirectionalIteratorUnsafe::Map(self.link_after(prev, entry)),
                second: true,
            },
        }
    }

    pub fn try_emplace(
        &mut self,
        key: K,
        new_value: impl FnOnce() -> V,
    ) -> CxxPairUnsafe<BidirectionalIteratorUnsafe<CxxPairUnsafe<K, V>>, bool> {
        match self.search(&key) {
            Ok(node) => CxxPairUnsafe {
                first: BidirectionalIteratorUnsafe::Map(node),
                second: false,
            },
            Err(prev) => {
                let entry = CxxPairUnsafe {
                    first: key,
                    second: new_value(),
                };
                CxxPairUnsafe {
                    first: BidirectionalIteratorUnsafe::Map(self.link_after(prev, entry)),
                    second: true,
                }
            }
        }
    }

    pub fn get(&self, key: &K) -> Option<*mut CxxPairUnsafe<K, V>> {
        self.nodes.get(&UnsafeMapKey(key)).map(|node| {
            MapNodeUnsafe::value(
                &**node as *const MapNodeUnsafe<CxxPairUnsafe<K, V>>
                    as *mut MapNodeUnsafe<CxxPairUnsafe<K, V>>,
            )
        })
    }

    pub fn find(&self, key: &K) -> BidirectionalIteratorUnsafe<CxxPairUnsafe<K, V>> {
        match self.nodes.get(&UnsafeMapKey(key)) {
            Some(node) => BidirectionalIteratorUnsafe::Map(
                &**node as *const MapNodeUnsafe<CxxPairUnsafe<K, V>>
                    as *mut MapNodeUnsafe<CxxPairUnsafe<K, V>>,
            ),
            None => self.end(),
        }
    }

    fn unlink(
        node: *mut MapNodeUnsafe<CxxPairUnsafe<K, V>>,
    ) -> *mut MapNodeUnsafe<CxxPairUnsafe<K, V>> {
        let prev = MapNodeUnsafe::prev(node);
        let next = MapNodeUnsafe::next(node);
        unsafe {
            (*prev).next = next;
            (*next).prev = prev;
        }
        next
    }

    pub fn erase(
        &mut self,
        it: &BidirectionalIteratorUnsafe<CxxPairUnsafe<K, V>>,
    ) -> BidirectionalIteratorUnsafe<CxxPairUnsafe<K, V>> {
        let BidirectionalIteratorUnsafe::Map(node) = *it;
        let key = UnsafeMapKey(unsafe { &(*MapNodeUnsafe::value(node)).first });
        let next = Self::unlink(node);
        self.nodes.remove(&key);
        BidirectionalIteratorUnsafe::Map(next)
    }

    pub fn erase_key(&mut self, key: &K) -> usize {
        match self.nodes.remove(&UnsafeMapKey(key)) {
            Some(mut node) => {
                Self::unlink(&mut *node);
                1
            }
            None => 0,
        }
    }
}

crate::impl_copy_by_clone!(unsafe: <K, V> BTreeMap<K, V>);
crate::impl_copy_construct_by_clone!(unsafe: <K, V> BTreeMap<K, V>);
crate::impl_move_by_take!(unsafe:
    <K, V> BTreeMap<K, V>,
    <K: ByteRepr, T> Map<K, T>,
    <K, T> MapUnsafe<K, T>,
);

// TODO: destroy the elements; this destructor does nothing.
impl<K, V> crate::DestructibleUnsafe for BTreeMap<K, V> {
    unsafe fn destroy(_this: LvalueRefUnsafe<Self>) {}
}

// TODO: destroy the elements; this destructor does nothing.
impl<K: ByteRepr, T> crate::DestructibleUnsafe for Map<K, T> {
    unsafe fn destroy(_this: LvalueRefUnsafe<Self>) {}
}

// TODO: destroy the elements; this destructor does nothing.
impl<K, T> crate::Destructible for MapUnsafe<K, T>
where
    Self: ByteRepr,
{
    fn destroy(_this: LvalueRef<Self>) {}
}

// TODO: destroy the elements; this destructor does nothing.
impl<K, T> crate::DestructibleUnsafe for MapUnsafe<K, T> {
    unsafe fn destroy(_this: LvalueRefUnsafe<Self>) {}
}

// TODO: remove me.
/// # Safety
/// `args` refer to live objects.
pub unsafe fn map_emplace_constructed_unsafe<T, A, O, Args>(args: Args) -> T
where
    T: crate::Cpp17EmplaceConstructibleUnsafe<A, Args, O> + crate::ZeroInitializationUnsafe,
    A: crate::ZeroInitializationUnsafe,
{
    unsafe {
        let mut alloc = A::zero_init();
        let mut dst = T::zero_init();
        <T as crate::Cpp17EmplaceConstructibleUnsafe<A, Args, O>>::emplace_construct(
            LvalueRefUnsafe::bind(&raw mut alloc),
            &raw mut dst,
            args,
        );
        dst
    }
}
