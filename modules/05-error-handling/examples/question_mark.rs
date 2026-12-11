//! The `?` operator on `Option` and `Result`, with automatic error conversion.

use std::error::Error;
use std::fs;
use std::num::ParseIntError;

// `?` on Option: return None early.
fn middle_initial(full_name: &str) -> Option<char> {
    let mut parts = full_name.split_whitespace();
    let _first = parts.next()?;
    let middle = parts.next()?;
    parts.next()?; // require a last name too
    middle.chars().next()
}

// `?` on Result: return Err early.
fn sum_pair(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = a.parse()?;
    let y: i32 = b.parse()?;
    Ok(x + y)
}

// Different error types are unified by Box<dyn Error>.
fn count_lines_as_number(path: &str) -> Result<usize, Box<dyn Error>> {
    let text = fs::read_to_string(path)?; // io::Error -> Box<dyn Error>
    let n: usize = text.trim().parse()?; // ParseIntError -> Box<dyn Error>
    if n == 0 {
        return Err("the file contains zero".into()); // &str -> Box<dyn Error>
    }
    Ok(n)
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("{:?}", middle_initial("Ada Augusta Lovelace"));
    println!("{:?}", middle_initial("Ada Lovelace"));

    println!("{:?}", sum_pair("2", "40"));
    println!("{:?}", sum_pair("2", "forty"));

    match count_lines_as_number("/definitely/not/here.txt") {
        Ok(n) => println!("n = {n}"),
        Err(e) => println!("expected failure: {e}"),
    }

    // Write then read a real temp file to show the happy path.
    let path = std::env::temp_dir().join("rust_course_m05_number.txt");
    fs::write(&path, "42\n")?;
    let n = count_lines_as_number(path.to_str().ok_or("temp path is not valid UTF-8")?)?;
    println!("read {n} from {}", path.display());
    fs::remove_file(&path)?;

    // Returning Err from main prints `Error: ...` and exits with status 1.
    Ok(())
}
