use m07_lifetimes::exercises::*;

#[test]
fn longest_picks_longer_and_prefers_first_on_tie() {
    assert_eq!(longest("abc", "de"), "abc");
    assert_eq!(longest("a", "bcd"), "bcd");
    assert_eq!(longest("same", "SAME"), "same");
    assert_eq!(longest("", ""), "");
}

#[test]
fn longest_result_may_not_outlive_the_shorter_input_but_works_inside_it() {
    let outer = String::from("outer string");
    {
        let inner = String::from("in");
        assert_eq!(longest(&outer, &inner), "outer string");
    }
}

#[test]
fn longest_line_takes_first_of_equals() {
    assert_eq!(longest_line(""), "");
    assert_eq!(longest_line("a\nbbb\ncc"), "bbb");
    assert_eq!(longest_line("xx\nyy\nz"), "xx");
    assert_eq!(longest_line("only one line"), "only one line");
}

#[test]
fn highlighter_sentences() {
    assert_eq!(
        Highlighter::new("Hello world. Second one.").first_sentence(),
        "Hello world."
    );
    assert_eq!(Highlighter::new("Really? Yes!").first_sentence(), "Really?");
    assert_eq!(Highlighter::new("Stop! Now").first_sentence(), "Stop!");
    assert_eq!(Highlighter::new("no punctuation").first_sentence(), "no punctuation");
    assert_eq!(Highlighter::new("").first_sentence(), "");
}

#[test]
fn highlighter_words() {
    let h = Highlighter::new("  the quick\tbrown\nfox ");
    assert_eq!(h.words(), vec!["the", "quick", "brown", "fox"]);
    assert!(Highlighter::new("   ").words().is_empty());
}

#[test]
fn results_outlive_the_highlighter() {
    // This only compiles if the methods return `&'a str` instead of a `&self`-bound lifetime.
    let text = String::from("First sentence. Another one.");
    let sentence;
    let words;
    {
        let h = Highlighter::new(&text);
        sentence = h.first_sentence();
        words = h.words();
    } // `h` dropped here, `text` still alive
    assert_eq!(sentence, "First sentence.");
    assert_eq!(words, vec!["First", "sentence.", "Another", "one."]);
}

#[test]
fn words_iterator() {
    let words: Vec<&str> = Words::new("  alpha  beta\tgamma\n delta ").collect();
    assert_eq!(words, vec!["alpha", "beta", "gamma", "delta"]);
    assert_eq!(Words::new("").count(), 0);
    assert_eq!(Words::new("   \n ").count(), 0);
    assert_eq!(Words::new("solo").collect::<Vec<_>>(), vec!["solo"]);
}

#[test]
fn words_are_slices_of_the_input() {
    let text = String::from("zero-copy words");
    let first = Words::new(&text).next().unwrap();
    assert_eq!(first.as_ptr(), text.as_ptr());
    // Iterator adaptors work as usual.
    assert_eq!(Words::new("a bb ccc").map(str::len).sum::<usize>(), 6);
}

#[test]
fn setting_parsing() {
    assert_eq!(
        Setting::parse("name = Ferris"),
        Some(Setting {
            name: "name",
            value: "Ferris"
        })
    );
    assert_eq!(
        Setting::parse("  a=b=c "),
        Some(Setting {
            name: "a",
            value: "b=c"
        })
    );
    assert_eq!(
        Setting::parse("empty="),
        Some(Setting {
            name: "empty",
            value: ""
        })
    );
    assert_eq!(Setting::parse("no equals"), None);
    assert_eq!(Setting::parse(" = value"), None);
}

#[test]
fn setting_borrows_from_the_line() {
    let line = String::from("key = value");
    let s = Setting::parse(&line).unwrap();
    assert_eq!(s.name.as_ptr(), line.as_ptr());
}
