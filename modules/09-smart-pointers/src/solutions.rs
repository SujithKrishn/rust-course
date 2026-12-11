//! Reference solutions for module 09. Try the exercises first!

use std::cell::RefCell;
use std::cmp::Ordering;
use std::rc::{Rc, Weak};

#[derive(Debug, PartialEq)]
pub enum List {
    Cons(i32, Box<List>),
    Nil,
}

use List::{Cons, Nil};

impl List {
    pub fn from_slice(items: &[i32]) -> List {
        match items {
            [] => Nil,
            [first, rest @ ..] => Cons(*first, Box::new(List::from_slice(rest))),
        }
    }

    pub fn sum(&self) -> i32 {
        match self {
            Cons(value, rest) => value + rest.sum(),
            Nil => 0,
        }
    }

    pub fn is_empty(&self) -> bool {
        matches!(self, Nil)
    }

    pub fn len(&self) -> usize {
        match self {
            Cons(_, rest) => 1 + rest.len(),
            Nil => 0,
        }
    }

    pub fn to_vec(&self) -> Vec<i32> {
        let mut out = Vec::new();
        let mut current = self;
        while let Cons(value, next) = current {
            out.push(*value);
            current = next;
        }
        out
    }
}

#[derive(Debug)]
struct Node {
    value: i32,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

#[derive(Debug, Default)]
pub struct Bst {
    root: Option<Box<Node>>,
}

fn insert_into(slot: &mut Option<Box<Node>>, value: i32) -> bool {
    match slot {
        None => {
            *slot = Some(Box::new(Node {
                value,
                left: None,
                right: None,
            }));
            true
        }
        Some(node) => match value.cmp(&node.value) {
            Ordering::Less => insert_into(&mut node.left, value),
            Ordering::Greater => insert_into(&mut node.right, value),
            Ordering::Equal => false,
        },
    }
}

fn collect(node: &Option<Box<Node>>, out: &mut Vec<i32>) {
    if let Some(n) = node {
        collect(&n.left, out);
        out.push(n.value);
        collect(&n.right, out);
    }
}

fn height_of(node: &Option<Box<Node>>) -> usize {
    match node {
        None => 0,
        Some(n) => 1 + height_of(&n.left).max(height_of(&n.right)),
    }
}

impl Bst {
    pub fn new() -> Self {
        Bst { root: None }
    }

    pub fn insert(&mut self, value: i32) -> bool {
        insert_into(&mut self.root, value)
    }

    pub fn contains(&self, value: i32) -> bool {
        let mut current = &self.root;
        while let Some(node) = current {
            match value.cmp(&node.value) {
                Ordering::Less => current = &node.left,
                Ordering::Greater => current = &node.right,
                Ordering::Equal => return true,
            }
        }
        false
    }

    pub fn in_order(&self) -> Vec<i32> {
        let mut out = Vec::new();
        collect(&self.root, &mut out);
        out
    }

    pub fn height(&self) -> usize {
        height_of(&self.root)
    }
}

pub type Shared = Rc<RefCell<i32>>;

pub fn make_shared(n: i32) -> Shared {
    Rc::new(RefCell::new(n))
}

pub fn bump_all(handles: &[Shared]) {
    for handle in handles {
        *handle.borrow_mut() += 1;
    }
}

pub fn clone_handles(handle: &Shared, n: usize) -> Vec<Shared> {
    (0..n).map(|_| Rc::clone(handle)).collect()
}

pub struct Guard<'a> {
    log: &'a RefCell<Vec<String>>,
    name: String,
}

impl<'a> Guard<'a> {
    pub fn new(log: &'a RefCell<Vec<String>>, name: &str) -> Self {
        log.borrow_mut().push(format!("create {name}"));
        Guard {
            log,
            name: name.to_string(),
        }
    }
}

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        self.log.borrow_mut().push(format!("drop {}", self.name));
    }
}

#[derive(Debug)]
pub struct TreeNode {
    pub name: String,
    parent: RefCell<Weak<TreeNode>>,
    children: RefCell<Vec<Rc<TreeNode>>>,
}

impl TreeNode {
    pub fn new(name: &str) -> Rc<TreeNode> {
        Rc::new(TreeNode {
            name: name.to_string(),
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(Vec::new()),
        })
    }

    pub fn add_child(parent: &Rc<TreeNode>, child: Rc<TreeNode>) {
        *child.parent.borrow_mut() = Rc::downgrade(parent);
        parent.children.borrow_mut().push(child);
    }

    pub fn parent_name(&self) -> Option<String> {
        self.parent.borrow().upgrade().map(|p| p.name.clone())
    }

    pub fn child_count(&self) -> usize {
        self.children.borrow().len()
    }

    pub fn path(&self) -> String {
        match self.parent.borrow().upgrade() {
            Some(parent) => format!("{}/{}", parent.path(), self.name),
            None => self.name.clone(),
        }
    }
}
