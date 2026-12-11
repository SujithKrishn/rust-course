//! Module 09 exercises. Replace every `todo!()` and make `cargo test -p m09_smart_pointers` pass.
#![allow(unused_variables, unused_imports, dead_code)]

use std::cell::RefCell;
use std::rc::{Rc, Weak};

// ------------------------------------------------------------ 1. Box: cons list

#[derive(Debug, PartialEq)]
pub enum List {
    Cons(i32, Box<List>),
    Nil,
}

use List::{Cons, Nil};

impl List {
    /// Build a list holding `items` in order. `from_slice(&[])` is `Nil`.
    pub fn from_slice(items: &[i32]) -> List {
        todo!()
    }

    /// Sum of all values (`Nil` sums to 0).
    pub fn sum(&self) -> i32 {
        todo!()
    }

    /// PROVIDED (clippy wants an `is_empty` next to `len`): is this the empty list?
    pub fn is_empty(&self) -> bool {
        matches!(self, Nil)
    }

    /// Number of `Cons` cells.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Collect the values into a `Vec`, front to back.
    pub fn to_vec(&self) -> Vec<i32> {
        todo!()
    }
}

// ----------------------------------------------------- 2. Box: binary search tree

#[derive(Debug)]
struct Node {
    value: i32,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

/// A binary search tree of distinct `i32`s. Smaller values go left, larger go right.
#[derive(Debug, Default)]
pub struct Bst {
    root: Option<Box<Node>>,
}

impl Bst {
    pub fn new() -> Self {
        todo!()
    }

    /// Insert `value`. Returns `true` if it was added, `false` if it was already present.
    pub fn insert(&mut self, value: i32) -> bool {
        todo!()
    }

    pub fn contains(&self, value: i32) -> bool {
        todo!()
    }

    /// All values in ascending order.
    pub fn in_order(&self) -> Vec<i32> {
        todo!()
    }

    /// Height of the tree: an empty tree has height 0, a single node has height 1.
    pub fn height(&self) -> usize {
        todo!()
    }
}

// ----------------------------------------------- 3. Rc<RefCell<T>>: shared state

pub type Shared = Rc<RefCell<i32>>;

/// A new shared counter holding `n`.
pub fn make_shared(n: i32) -> Shared {
    todo!()
}

/// Add 1 to every counter.
pub fn bump_all(handles: &[Shared]) {
    todo!()
}

/// Return `n` new handles to the *same* counter (not copies of the number).
pub fn clone_handles(handle: &Shared, n: usize) -> Vec<Shared> {
    todo!()
}

// ------------------------------------------------------------ 4. Drop

/// Records its lifetime in a shared log:
/// * `Guard::new(log, "a")` pushes `"create a"`
/// * dropping it pushes `"drop a"`
pub struct Guard<'a> {
    log: &'a RefCell<Vec<String>>,
    name: String,
}

impl<'a> Guard<'a> {
    pub fn new(log: &'a RefCell<Vec<String>>, name: &str) -> Self {
        todo!()
    }
}

// TODO: implement `Drop for Guard<'_>`.

// ------------------------------------------------------ 5. Rc + Weak: a tree

/// A tree node that owns its children (`Rc`) but only *weakly* points at its parent,
/// so parent <-> child links don't form a leak-causing cycle.
#[derive(Debug)]
pub struct TreeNode {
    pub name: String,
    parent: RefCell<Weak<TreeNode>>,
    children: RefCell<Vec<Rc<TreeNode>>>,
}

impl TreeNode {
    /// A new, parentless, childless node.
    pub fn new(name: &str) -> Rc<TreeNode> {
        todo!()
    }

    /// Attach `child` under `parent`: store it in `parent.children` and point `child.parent`
    /// back at `parent` with a `Weak` (use `Rc::downgrade`).
    pub fn add_child(parent: &Rc<TreeNode>, child: Rc<TreeNode>) {
        todo!()
    }

    /// The parent's name, or `None` for a root or if the parent has been dropped.
    pub fn parent_name(&self) -> Option<String> {
        todo!()
    }

    pub fn child_count(&self) -> usize {
        todo!()
    }

    /// `"root/child/grandchild"`: the names from the root down to this node, joined by `/`.
    pub fn path(&self) -> String {
        todo!()
    }
}
