use std::sync::atomic::{AtomicUsize, Ordering};

use crate::in_parallel;

#[test]
fn results_keep_the_order_of_the_items() {
    let items: Vec<usize> = (0..1000).collect();
    let doubled: Vec<usize> = items.iter().map(|item| item * 2).collect();
    assert_eq!(in_parallel(&items, |item| item * 2), doubled);
    assert_eq!(in_parallel(&items[..1], |item| item + 1), [1]);
    assert!(in_parallel(&items[..0], |item| item + 1).is_empty());
}

#[test]
fn every_item_is_worked_on_once() {
    let items = [(); 1000];
    let calls = AtomicUsize::new(0);
    in_parallel(&items, |()| calls.fetch_add(1, Ordering::Relaxed));
    assert_eq!(calls.into_inner(), items.len());
}
