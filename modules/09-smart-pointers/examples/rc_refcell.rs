//! `Rc`, `RefCell`, `Cell` and `Weak`.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

#[derive(Debug)]
struct Owner {
    name: String,
    gadgets: RefCell<Vec<Weak<Gadget>>>, // weak: owners don't keep gadgets alive
}

#[derive(Debug)]
struct Gadget {
    id: u32,
    owner: Rc<Owner>, // strong: a gadget keeps its owner alive
}

fn main() {
    // ---- Rc: several owners of one immutable value ---------------------------
    let a = Rc::new(String::from("shared text"));
    println!("count after new   = {}", Rc::strong_count(&a));
    let b = Rc::clone(&a);
    {
        let _c = Rc::clone(&a);
        println!("count in scope    = {}", Rc::strong_count(&a));
    }
    println!("count after scope = {}", Rc::strong_count(&a));
    println!("same allocation? {}", Rc::ptr_eq(&a, &b));

    // ---- Rc<RefCell<T>>: shared *and* mutable (single thread) ----------------
    let counter = Rc::new(RefCell::new(0));
    let handles: Vec<_> = (0..3).map(|_| Rc::clone(&counter)).collect();
    for (i, h) in handles.iter().enumerate() {
        *h.borrow_mut() += i + 1;
    }
    println!("counter = {}", counter.borrow());

    // ---- Cell: interior mutability for Copy values, no borrow guards --------
    struct Stats {
        reads: Cell<u32>,
    }
    impl Stats {
        fn read(&self) -> u32 {
            self.reads.set(self.reads.get() + 1); // mutate through &self
            self.reads.get()
        }
    }
    let stats = Stats { reads: Cell::new(0) };
    stats.read();
    println!("reads = {}", stats.read());

    // ---- RefCell enforces borrow rules at *runtime* ----------------------------
    let cell = RefCell::new(vec![1, 2, 3]);
    {
        let r1 = cell.borrow();
        let r2 = cell.borrow(); // many shared borrows are fine
        println!("two readers: {} {}", r1.len(), r2.len());
        println!("try_borrow_mut while borrowed: {}", cell.try_borrow_mut().is_err());
    }
    cell.borrow_mut().push(4); // fine now
    println!("{:?}", cell.borrow());
    // The next line would PANIC at runtime with "already borrowed":
    // let _w1 = cell.borrow_mut();
    // let _w2 = cell.borrow_mut();

    // ---- Weak: break reference cycles -----------------------------------------
    let owner = Rc::new(Owner {
        name: "Gizmo Corp".into(),
        gadgets: RefCell::new(vec![]),
    });
    let g1 = Rc::new(Gadget {
        id: 1,
        owner: Rc::clone(&owner),
    });
    let g2 = Rc::new(Gadget {
        id: 2,
        owner: Rc::clone(&owner),
    });
    owner.gadgets.borrow_mut().push(Rc::downgrade(&g1));
    owner.gadgets.borrow_mut().push(Rc::downgrade(&g2));

    println!(
        "owner strong={} weak={}",
        Rc::strong_count(&owner),
        Rc::weak_count(&owner)
    );
    println!("g1 strong={} weak={}", Rc::strong_count(&g1), Rc::weak_count(&g1));
    for w in owner.gadgets.borrow().iter() {
        match w.upgrade() {
            Some(g) => println!("gadget {} belongs to {}", g.id, g.owner.name),
            None => println!("a gadget was dropped"),
        }
    }
    drop(g2);
    let alive = owner.gadgets.borrow().iter().filter(|w| w.upgrade().is_some()).count();
    println!("gadgets still alive: {alive}");
}
