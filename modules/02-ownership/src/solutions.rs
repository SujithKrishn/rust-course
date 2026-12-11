//! Reference solutions for module 02. Try the exercises first!

pub fn longest_word_len(s: &str) -> usize {
    s.split_whitespace().map(str::len).max().unwrap_or(0)
}

pub fn first_word(s: &str) -> &str {
    let s = s.trim_start();
    match s.find(char::is_whitespace) {
        Some(i) => &s[..i],
        None => s,
    }
}

pub fn append_exclaim(s: &mut String) {
    s.push('!');
}

pub fn take_and_return_len(s: String) -> (String, usize) {
    let len = s.len();
    (s, len)
}

pub fn swap_ends(v: &mut [i32]) {
    if v.len() >= 2 {
        let last = v.len() - 1;
        v.swap(0, last);
    }
}

pub fn max_window_sum(v: &[i32], k: usize) -> Option<i32> {
    if k == 0 || k > v.len() {
        return None;
    }
    v.windows(k).map(|w| w.iter().sum()).max()
}
