// Copyright (c) 2025-2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use faction::lists::kept::Kept;

#[test]
fn of_items_is_those_the_test_keeps_in_the_order_given() {
    // Arrange & Act
    let kept = Kept::of(&[5_u64, 3, 8, 3, 1], &|item| *item != 3);

    // Assert
    assert_eq!(kept, vec![5, 8, 1]);
}

#[test]
fn of_no_items_is_none() {
    // Arrange & Act
    let kept = Kept::of(&[] as &[u64], &|_| true);

    // Assert
    assert_eq!(kept, Vec::<u64>::new());
}
