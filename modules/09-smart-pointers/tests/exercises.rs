use m09_smart_pointers::exercises::*;
use std::cell::RefCell;
use std::rc::Rc;

// ------------------------------------------------------------------ List

#[test]
fn cons_list() {
    let list = List::from_slice(&[1, 2, 3]);
    assert_eq!(list.sum(), 6);
    assert_eq!(list.len(), 3);
    assert_eq!(list.to_vec(), vec![1, 2, 3]);

    let empty = List::from_slice(&[]);
    assert_eq!(empty, List::Nil);
    assert_eq!(empty.sum(), 0);
    assert_eq!(empty.len(), 0);
    assert!(empty.to_vec().is_empty());

    assert_eq!(List::from_slice(&[7]), List::Cons(7, Box::new(List::Nil)));
}

#[test]
fn cons_list_handles_long_lists_in_to_vec() {
    // 5_000 cells: fine for an iterative `to_vec` (and for recursive `sum`/`len` on the default stack).
    let items: Vec<i32> = (0..5_000).collect();
    let list = List::from_slice(&items);
    assert_eq!(list.to_vec(), items);
}

// ------------------------------------------------------------------- Bst

#[test]
fn bst_insert_contains() {
    let mut t = Bst::new();
    assert!(!t.contains(5));
    assert!(t.insert(5));
    assert!(t.insert(3));
    assert!(t.insert(8));
    assert!(!t.insert(5), "duplicates are rejected");
    for v in [3, 5, 8] {
        assert!(t.contains(v));
    }
    for v in [0, 4, 9] {
        assert!(!t.contains(v));
    }
}

#[test]
fn bst_in_order_is_sorted() {
    let mut t = Bst::new();
    for v in [50, 30, 70, 20, 40, 60, 80, 30, 65] {
        t.insert(v);
    }
    assert_eq!(t.in_order(), vec![20, 30, 40, 50, 60, 65, 70, 80]);
}

#[test]
fn bst_height() {
    let mut t = Bst::new();
    assert_eq!(t.height(), 0);
    t.insert(2);
    assert_eq!(t.height(), 1);
    t.insert(1);
    t.insert(3);
    assert_eq!(t.height(), 2);
    // A degenerate (sorted) insertion order makes a linked list.
    let mut chain = Bst::new();
    for v in 1..=10 {
        chain.insert(v);
    }
    assert_eq!(chain.height(), 10);
}

// ------------------------------------------------------------ Rc<RefCell>

#[test]
fn shared_counters() {
    let a = make_shared(10);
    let b = make_shared(20);
    bump_all(&[a.clone(), b.clone(), a.clone()]);
    assert_eq!(*a.borrow(), 12); // bumped twice through two handles
    assert_eq!(*b.borrow(), 21);
}

#[test]
fn cloned_handles_share_state() {
    let counter = make_shared(0);
    let handles = clone_handles(&counter, 3);
    assert_eq!(handles.len(), 3);
    assert_eq!(Rc::strong_count(&counter), 4);
    *handles[1].borrow_mut() = 99;
    assert_eq!(*counter.borrow(), 99);
    assert!(handles.iter().all(|h| Rc::ptr_eq(h, &counter)));
    drop(handles);
    assert_eq!(Rc::strong_count(&counter), 1);
}

// ------------------------------------------------------------------ Drop

#[test]
fn guards_log_creation_and_destruction_in_order() {
    let log = RefCell::new(Vec::new());
    {
        let _a = Guard::new(&log, "a");
        let _b = Guard::new(&log, "b");
        assert_eq!(*log.borrow(), ["create a", "create b"]);
    }
    assert_eq!(*log.borrow(), ["create a", "create b", "drop b", "drop a"]);
}

#[test]
fn explicit_drop_runs_immediately() {
    let log = RefCell::new(Vec::new());
    let g = Guard::new(&log, "temp");
    drop(g);
    assert_eq!(*log.borrow(), ["create temp", "drop temp"]);
    let _moved;
    {
        let g2 = Guard::new(&log, "moved");
        _moved = g2; // moving must not trigger a drop
    }
    assert_eq!(log.borrow().len(), 3);
}

// ------------------------------------------------------------- Rc + Weak

#[test]
fn tree_structure_and_paths() {
    let root = TreeNode::new("root");
    let usr = TreeNode::new("usr");
    let bin = TreeNode::new("bin");
    TreeNode::add_child(&root, usr.clone());
    TreeNode::add_child(&usr, bin.clone());

    assert_eq!(root.child_count(), 1);
    assert_eq!(usr.child_count(), 1);
    assert_eq!(bin.child_count(), 0);
    assert_eq!(root.parent_name(), None);
    assert_eq!(usr.parent_name().as_deref(), Some("root"));
    assert_eq!(bin.parent_name().as_deref(), Some("usr"));
    assert_eq!(root.path(), "root");
    assert_eq!(bin.path(), "root/usr/bin");
}

#[test]
fn tree_uses_weak_parent_links() {
    let root = TreeNode::new("root");
    let leaf = TreeNode::new("leaf");
    TreeNode::add_child(&root, leaf.clone());

    // `leaf` is owned by our variable *and* by root's child list.
    assert_eq!(Rc::strong_count(&leaf), 2);
    // `root` is owned only by our variable; the child holds a Weak.
    assert_eq!(Rc::strong_count(&root), 1);
    assert_eq!(Rc::weak_count(&root), 1);

    drop(root);
    // The parent is gone and the weak link simply stops resolving.
    assert_eq!(leaf.parent_name(), None);
    assert_eq!(leaf.path(), "leaf");
    assert_eq!(Rc::strong_count(&leaf), 1);
}
