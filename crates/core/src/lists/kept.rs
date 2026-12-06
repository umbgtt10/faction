// Copyright (c) 2025-2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

// The items a test keeps, in the order given. The test is taken by reference
// to its trait, and the loop is kept out of line, so every list of one kind of
// item -- peers, misses, changes -- is filtered by one loop, where a filter
// collected at each call compiled one of its own for every test, and a loop
// inlined into each call compiled one there.
pub struct Kept;

impl Kept {
    #[must_use]
    #[inline(never)]
    pub fn of<T: Copy>(items: &[T], keep: &dyn Fn(&T) -> bool) -> Vec<T> {
        let mut kept = Vec::new();
        for item in items {
            if keep(item) {
                kept.push(*item);
            }
        }
        kept
    }
}
