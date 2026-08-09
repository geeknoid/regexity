use core::borrow::Borrow;
use core::hash::Hash;
use std::collections::VecDeque;

use crate::fast_hash::FastHashMap;

const CAPACITY: usize = 64;

#[derive(Debug)]
pub(crate) struct BoundedCache<K, V> {
    entries: FastHashMap<K, V>,
    order: VecDeque<K>,
}

impl<K: Eq + Hash, V> Default for BoundedCache<K, V> {
    fn default() -> Self {
        Self {
            entries: FastHashMap::default(),
            order: VecDeque::new(),
        }
    }
}

impl<K: Eq + Hash + Clone, V> BoundedCache<K, V> {
    pub(crate) fn get<Q: Eq + Hash + ?Sized>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
    {
        self.entries.get(key)
    }

    pub(crate) fn insert(&mut self, key: K, value: V) {
        if let Some(existing) = self.entries.get_mut(&key) {
            *existing = value;
            return;
        }
        if self.entries.len() == CAPACITY {
            let oldest = self
                .order
                .pop_front()
                .expect("full cache has an oldest key");
            self.entries.remove(&oldest);
        }
        self.order.push_back(key.clone());
        self.entries.insert(key, value);
    }
}

#[cfg(test)]
mod tests {
    use super::BoundedCache;

    #[test]
    fn duplicate_keys_do_not_grow_or_reorder_the_fifo() {
        let mut cache = BoundedCache::default();
        for key in 0..64 {
            cache.insert(key, key);
        }
        cache.insert(1, 200);
        assert_eq!(cache.get(&1), Some(&200));
        cache.insert(64, 64);
        assert_eq!(cache.get(&0), None);
        assert_eq!(cache.get(&1), Some(&200));
        cache.insert(65, 65);
        assert_eq!(cache.get(&1), None);
        assert_eq!(cache.get(&2), Some(&2));
        assert_eq!(cache.get(&65), Some(&65));
    }

    #[test]
    fn owned_keys_support_borrowed_lookup() {
        let mut cache = BoundedCache::default();
        cache.insert(String::from("warm"), 42);
        assert_eq!(cache.get("warm"), Some(&42));
        assert_eq!(cache.get("cold"), None);
    }
}
