use acts_as_list::{List, ScopedLists};

fn build(ids: &[u32]) -> List<u32> {
    let mut list = List::new();
    for id in ids {
        list.push(*id);
    }
    list
}

#[test]
fn positions_are_one_based_and_dense() {
    let list = build(&[10, 20, 30]);
    assert_eq!(list.len(), 3);
    assert!(!list.is_empty());
    assert_eq!(list.items(), &[10, 20, 30]);
    assert_eq!(list.first(), Some(&10));
    assert_eq!(list.last(), Some(&30));
    assert_eq!(list.position(&20), Some(2));
    assert_eq!(list.item_at(1), Some(&10));
    assert_eq!(list.item_at(3), Some(&30));
    assert_eq!(list.item_at(0), None);
    assert_eq!(list.item_at(4), None);
    assert!(list.contains(&20));
    assert!(!list.contains(&99));
    assert!(list.is_first(&10));
    assert!(list.is_last(&30));
    assert!(!list.is_first(&20));
    assert!(!list.is_last(&20));
}

#[test]
fn push_and_insert_keep_the_list_dense() {
    let mut list = build(&[1, 2, 3]);
    assert_eq!(list.insert(4, 2), 2);
    assert_eq!(list.items(), &[1, 4, 2, 3]);
    assert_eq!(list.insert(5, 0), 1);
    assert_eq!(list.items(), &[5, 1, 4, 2, 3]);
    assert_eq!(list.insert(6, 99), 6);
    assert_eq!(list.items(), &[5, 1, 4, 2, 3, 6]);
    assert_eq!(list.insert(4, 1), 1);
    assert_eq!(list.items(), &[4, 5, 1, 2, 3, 6]);
    assert_eq!(list.push(4), 6);
    assert_eq!(list.items(), &[5, 1, 2, 3, 6, 4]);
    assert_eq!(list.len(), 6);
}

#[test]
fn move_methods_reorder_without_gaps() {
    let mut list = build(&[1, 2, 3, 4]);
    assert_eq!(list.move_higher(&3), Some(2));
    assert_eq!(list.items(), &[1, 3, 2, 4]);
    assert_eq!(list.move_higher(&1), Some(1));
    assert_eq!(list.items(), &[1, 3, 2, 4]);
    assert_eq!(list.move_lower(&3), Some(3));
    assert_eq!(list.items(), &[1, 2, 3, 4]);
    assert_eq!(list.move_lower(&4), Some(4));
    assert_eq!(list.items(), &[1, 2, 3, 4]);
    assert_eq!(list.move_to_top(&2), Some(1));
    assert_eq!(list.items(), &[2, 1, 3, 4]);
    assert_eq!(list.move_to_bottom(&2), Some(4));
    assert_eq!(list.items(), &[1, 3, 4, 2]);
    assert_eq!(list.move_higher(&99), None);
    assert_eq!(list.move_lower(&99), None);
    assert_eq!(list.move_to_top(&99), None);
    assert_eq!(list.move_to_bottom(&99), None);
}

#[test]
fn remove_closes_the_gap_and_neighbors_follow() {
    let mut list = build(&[1, 2, 3, 4]);
    assert_eq!(list.higher(&3), Some(&2));
    assert_eq!(list.lower(&3), Some(&4));
    assert_eq!(list.higher(&1), None);
    assert_eq!(list.lower(&4), None);
    assert_eq!(list.above(&3), Some([1, 2].as_slice()));
    assert_eq!(list.below(&3), Some([4].as_slice()));
    assert!(list.above(&1).expect("above").is_empty());
    assert!(list.below(&4).expect("below").is_empty());
    assert_eq!(list.above(&99), None);
    assert_eq!(list.below(&99), None);
    assert_eq!(list.remove(&2), Some(2));
    assert_eq!(list.items(), &[1, 3, 4]);
    assert_eq!(list.position(&3), Some(2));
    assert_eq!(list.position(&4), Some(3));
    assert_eq!(list.remove(&2), None);
    assert_eq!(list.remove(&99), None);
}

#[test]
fn an_empty_list_has_no_first_or_last_item() {
    let list: List<u32> = List::default();
    assert!(list.is_empty());
    assert_eq!(list.len(), 0);
    assert_eq!(list.first(), None);
    assert_eq!(list.last(), None);
    assert_eq!(list.item_at(1), None);
}

#[test]
fn a_single_item_is_both_first_and_last() {
    let mut list = List::new();
    assert_eq!(list.push(7), 1);
    assert!(list.is_first(&7));
    assert!(list.is_last(&7));
    assert_eq!(list.move_higher(&7), Some(1));
    assert_eq!(list.move_lower(&7), Some(1));
    assert_eq!(list.higher(&7), None);
    assert_eq!(list.lower(&7), None);
    assert_eq!(list.remove(&7), Some(1));
    assert!(list.is_empty());
}

#[test]
fn scoped_lists_are_independent() {
    let mut scoped: ScopedLists<&str, u32> = ScopedLists::new();
    scoped.list_mut("work").push(1);
    scoped.list_mut("work").push(2);
    scoped.list_mut("home").push(9);
    assert_eq!(scoped.scope_count(), 2);
    assert_eq!(scoped.get(&"work").expect("work list").items(), &[1, 2]);
    assert_eq!(scoped.get(&"home").expect("home list").items(), &[9]);
    assert!(scoped.get(&"missing").is_none());
    let work = scoped.list_mut("work");
    assert_eq!(work.move_to_bottom(&1), Some(2));
    assert_eq!(work.items(), &[2, 1]);
    assert_eq!(scoped.get(&"home").expect("home list").items(), &[9]);
}
