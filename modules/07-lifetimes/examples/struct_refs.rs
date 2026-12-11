//! Structs and iterators that borrow: the foundation of zero-copy parsing.

/// Holds a slice of someone else's text. It cannot outlive that text.
#[derive(Debug)]
struct Excerpt<'a> {
    part: &'a str,
}

impl<'a> Excerpt<'a> {
    fn new(text: &'a str) -> Self {
        Excerpt {
            part: text.split('.').next().unwrap_or(text),
        }
    }

    /// Returns `&'a str`: tied to the original text, may outlive `self`.
    fn part(&self) -> &'a str {
        self.part
    }

    /// Elided: tied to the borrow of `&self` (rule 3).
    fn announce(&self, msg: &str) -> &str {
        println!("attention: {msg}");
        self.part
    }
}

/// A hand-written iterator that yields borrowed `&str` slices.
struct CsvFields<'a> {
    rest: Option<&'a str>,
}

impl<'a> CsvFields<'a> {
    fn new(line: &'a str) -> Self {
        CsvFields { rest: Some(line) }
    }
}

impl<'a> Iterator for CsvFields<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        let rest = self.rest?;
        match rest.split_once(',') {
            Some((field, tail)) => {
                self.rest = Some(tail);
                Some(field.trim())
            }
            None => {
                self.rest = None;
                Some(rest.trim())
            }
        }
    }
}

/// Zero-copy "parser": the result borrows from the input line, nothing is allocated.
#[derive(Debug)]
struct Header<'a> {
    name: &'a str,
    value: &'a str,
}

fn parse_header(line: &str) -> Option<Header<'_>> {
    let (name, value) = line.split_once(':')?;
    Some(Header {
        name: name.trim(),
        value: value.trim(),
    })
}

fn main() {
    let novel = String::from("Call me Ishmael. Some years ago, never mind how long precisely.");

    // `part()` can outlive the Excerpt because it is tied to `novel`, not to the struct.
    let kept: &str;
    {
        let e = Excerpt::new(&novel);
        kept = e.part();
        println!("{}", e.announce("reading"));
    }
    println!("kept after the struct is gone: {kept:?}");

    let fields: Vec<&str> = CsvFields::new("ada, 36 ,london").collect();
    println!("{fields:?}");

    let raw = String::from("Content-Type:  text/html ");
    if let Some(h) = parse_header(&raw) {
        println!("{} => {}", h.name, h.value);
        println!("{h:?}");
    }
}
