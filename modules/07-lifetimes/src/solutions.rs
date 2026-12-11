//! Reference solutions for module 07. Try the exercises first!

pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.len() > a.len() { b } else { a }
}

pub fn longest_line(text: &str) -> &str {
    text.lines()
        .fold("", |best, line| if line.len() > best.len() { line } else { best })
}

pub struct Highlighter<'a> {
    text: &'a str,
}

impl<'a> Highlighter<'a> {
    pub fn new(text: &'a str) -> Self {
        Highlighter { text }
    }

    pub fn first_sentence(&self) -> &'a str {
        match self.text.find(['.', '!', '?']) {
            Some(i) => &self.text[..=i], // terminators are ASCII, so `i + 1` is a char boundary
            None => self.text,
        }
    }

    pub fn words(&self) -> Vec<&'a str> {
        self.text.split_whitespace().collect()
    }
}

pub struct Words<'a> {
    rest: &'a str,
}

impl<'a> Words<'a> {
    pub fn new(text: &'a str) -> Self {
        Words { rest: text }
    }
}

impl<'a> Iterator for Words<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        let trimmed = self.rest.trim_start();
        if trimmed.is_empty() {
            self.rest = trimmed;
            return None;
        }
        let end = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
        let (word, rest) = trimmed.split_at(end);
        self.rest = rest;
        Some(word)
    }
}

#[derive(Debug, PartialEq)]
pub struct Setting<'a> {
    pub name: &'a str,
    pub value: &'a str,
}

impl<'a> Setting<'a> {
    pub fn parse(line: &'a str) -> Option<Setting<'a>> {
        let (name, value) = line.split_once('=')?;
        let name = name.trim();
        if name.is_empty() {
            return None;
        }
        Some(Setting {
            name,
            value: value.trim(),
        })
    }
}
