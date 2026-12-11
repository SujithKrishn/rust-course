//! Shared and mutable references, and the aliasing rules.

// Deliberately `&String` to show a plain shared borrow; real code should take `&str` (see slices.rs).
#[allow(clippy::ptr_arg)]
fn calculate_length(s: &String) -> usize {
    s.len()
}

fn shout(s: &mut String) {
    s.make_ascii_uppercase();
    s.push('!');
}

fn main() {
    let mut s = String::from("hello");

    // Any number of shared borrows is fine.
    let r1 = &s;
    let r2 = &s;
    println!("{r1} {r2} len={}", calculate_length(&s));

    // r1 and r2 are no longer used, so a mutable borrow is allowed (NLL).
    let m = &mut s;
    m.push_str(", world");
    println!("{m}");

    // Mutate via a function taking `&mut`.
    shout(&mut s);
    println!("{s}");

    // Mutable borrows of *different* data can coexist.
    let mut a = 1;
    let mut b = 2;
    let (ra, rb) = (&mut a, &mut b);
    *ra += 10;
    *rb += 20;
    println!("a={a} b={b}");

    // Borrowing disjoint fields at once is also fine.
    struct Pair {
        left: Vec<i32>,
        right: Vec<i32>,
    }
    let mut p = Pair {
        left: vec![1],
        right: vec![2],
    };
    let l = &mut p.left;
    let r = &mut p.right;
    l.push(10);
    r.push(20);
    println!("{:?} {:?}", p.left, p.right);

    // This would not compile - uncomment to read the error:
    //
    // let mut v = vec![1, 2, 3];
    // let first = &v[0];
    // v.push(4);
    // println!("{first}");
}
