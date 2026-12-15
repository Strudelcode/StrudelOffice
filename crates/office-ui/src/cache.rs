//! Small, deterministic cache primitives shared by all StrudelOffice apps.
//!
//! Cache contents are disposable. The byte cost is supplied by the owner and
//! must include heap allocations owned by the cached value (not just size_of).
use std::collections::HashMap;
use std::hash::Hash;

/// A cache whose retained entries are bounded by both estimated bytes and count.
#[derive(Debug)]
pub struct BoundedCache<K, V> {
    entries: HashMap<K, (V, usize, u64)>,
    clock: u64,
    bytes: usize,
    max_bytes: usize,
    max_entries: usize,
    evictions: u64,
}

impl<K, V> BoundedCache<K, V>
where
    K: Eq + Hash + Clone,
{
    pub fn new(max_bytes: usize, max_entries: usize) -> Self {
        Self {
            entries: HashMap::new(),
            clock: 0,
            bytes: 0,
            max_bytes,
            max_entries,
            evictions: 0,
        }
    }

    /// Returns a cached value and marks its key as recently used.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        let stamp = self.next_stamp();
        self.entries.get_mut(key).map(|(value, _, last_used)| {
            *last_used = stamp;
            &*value
        })
    }

    /// Inserts an entry, evicting least-recently-used entries until it fits.
    /// Oversized values are returned to the caller and are never cached.
    pub fn insert(&mut self, key: K, value: V, estimated_bytes: usize) -> Result<(), V> {
        if self.max_entries == 0 || estimated_bytes > self.max_bytes {
            return Err(value);
        }

        self.remove(&key);
        while self.bytes.saturating_add(estimated_bytes) > self.max_bytes
            || self.entries.len() >= self.max_entries
        {
            if !self.evict_oldest() {
                return Err(value);
            }
        }

        self.bytes = self.bytes.saturating_add(estimated_bytes);
        let stamp = self.next_stamp();
        self.entries.insert(key, (value, estimated_bytes, stamp));
        debug_assert!(self.bytes <= self.max_bytes);
        debug_assert!(self.entries.len() <= self.max_entries);
        Ok(())
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        self.entries.remove(key).map(|(value, bytes, _)| {
            self.bytes = self.bytes.saturating_sub(bytes);
            value
        })
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.bytes = 0;
    }

    pub fn len(&self) -> usize { self.entries.len() }
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }
    pub fn estimated_bytes(&self) -> usize { self.bytes }
    pub fn max_bytes(&self) -> usize { self.max_bytes }
    pub fn max_entries(&self) -> usize { self.max_entries }
    pub fn evictions(&self) -> u64 { self.evictions }

    /// Advances the LRU clock. If the counter ever reaches its limit, compact
    /// timestamps in their existing order so recently-used ordering is retained.
    fn next_stamp(&mut self) -> u64 {
        if self.clock == u64::MAX {
            let mut ordered: Vec<_> = self.entries.iter()
                .map(|(key, (_, _, stamp))| (key.clone(), *stamp))
                .collect();
            ordered.sort_by_key(|(_, stamp)| *stamp);
            for (rank, (key, _)) in ordered.into_iter().enumerate() {
                if let Some((_, _, stamp)) = self.entries.get_mut(&key) {
                    *stamp = rank as u64 + 1;
                }
            }
            self.clock = self.entries.len() as u64;
        }
        self.clock += 1;
        self.clock
    }

    fn evict_oldest(&mut self) -> bool {
        let Some(oldest_key) = self.entries.iter()
            .min_by_key(|(_, (_, _, last_used))| *last_used)
            .map(|(key, _)| key.clone()) else { return false; };
        if let Some((_, bytes, _)) = self.entries.remove(&oldest_key) {
            self.bytes = self.bytes.saturating_sub(bytes);
            self.evictions = self.evictions.saturating_add(1);
            true
        } else {
            false
        }
    }
}

/// A point-in-time accounting snapshot. Values are estimates supplied by each
/// document engine; this is intentionally not presented as process RSS.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MemorySnapshot {
    pub document_bytes: usize,
    pub undo_bytes: usize,
    pub cache_bytes: usize,
    pub decoded_asset_bytes: usize,
    pub live_items: usize,
}

impl MemorySnapshot {
    pub fn tracked_bytes(self) -> usize {
        self.document_bytes
            .saturating_add(self.undo_bytes)
            .saturating_add(self.cache_bytes)
            .saturating_add(self.decoded_asset_bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evicts_least_recently_used_entry_to_respect_byte_budget() {
        let mut cache = BoundedCache::new(10, 8);
        cache.insert("a", "A", 4).unwrap();
        cache.insert("b", "B", 4).unwrap();
        assert_eq!(cache.get(&"a"), Some(&"A"));
        cache.insert("c", "C", 6).unwrap();
        assert!(cache.get(&"b").is_none());
        assert_eq!(cache.get(&"a"), Some(&"A"));
        assert_eq!(cache.get(&"c"), Some(&"C"));
        assert_eq!(cache.estimated_bytes(), 10);
        assert_eq!(cache.evictions(), 1);
    }

    #[test]
    fn enforces_entry_limit_and_replacement_accounting() {
        let mut cache = BoundedCache::new(100, 1);
        cache.insert(1, "old", 10).unwrap();
        cache.insert(1, "new", 20).unwrap();
        assert_eq!(cache.estimated_bytes(), 20);
        cache.insert(2, "other", 5).unwrap();
        assert!(cache.get(&1).is_none());
        assert_eq!(cache.len(), 1);
        assert_eq!(cache.estimated_bytes(), 5);
    }

    #[test]
    fn oversized_entries_are_returned_without_mutating_cache() {
        let mut cache = BoundedCache::new(8, 2);
        assert_eq!(cache.insert(1, String::from("large"), 9), Err(String::from("large")));
        assert!(cache.is_empty());
        assert_eq!(cache.estimated_bytes(), 0);
    }

    #[test]
    fn lru_clock_compacts_without_reversing_recent_use_order() {
        let mut cache = BoundedCache::new(10, 4);
        cache.insert("old", "old", 2).unwrap();
        cache.insert("new", "new", 2).unwrap();
        assert_eq!(cache.get(&"old"), Some(&"old"));
        cache.clock = u64::MAX;
        assert_eq!(cache.get(&"new"), Some(&"new"));
        cache.insert("next", "next", 8).unwrap();
        assert!(cache.get(&"old").is_none());
        assert_eq!(cache.get(&"new"), Some(&"new"));
        assert_eq!(cache.get(&"next"), Some(&"next"));
    }

    #[test]
    fn remove_and_clear_release_accounted_bytes() {
        let mut cache = BoundedCache::new(32, 4);
        cache.insert(1, 10, 10).unwrap();
        assert_eq!(cache.remove(&1), Some(10));
        cache.insert(2, 20, 20).unwrap();
        cache.clear();
        assert_eq!(cache.estimated_bytes(), 0);
        assert!(cache.is_empty());
    }

    #[test]
    fn memory_snapshot_uses_saturating_accounting() {
        let snapshot = MemorySnapshot {
            document_bytes: 10,
            undo_bytes: 20,
            cache_bytes: 30,
            decoded_asset_bytes: 40,
            live_items: 3,
        };
        assert_eq!(snapshot.tracked_bytes(), 100);
    }
}
