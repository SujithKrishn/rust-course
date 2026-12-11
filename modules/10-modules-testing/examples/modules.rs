//! Nested modules, privacy rules, `super`, `pub(crate)`, `use` and re-exports.

mod restaurant {
    // Re-export so users see `restaurant::Dish`, not `restaurant::menu::Dish`.
    pub use self::menu::Dish;

    pub mod menu {
        #[derive(Debug)]
        pub struct Dish {
            pub name: String,
            price_cents: u32, // private: only code in `menu` (and its children) can touch it
        }

        impl Dish {
            pub fn new(name: &str, price_cents: u32) -> Self {
                Dish {
                    name: name.to_string(),
                    price_cents,
                }
            }

            pub fn price(&self) -> String {
                format!("${}.{:02}", self.price_cents / 100, self.price_cents % 100)
            }

            // Visible anywhere inside this crate, but not to other crates.
            pub(crate) fn raw_cents(&self) -> u32 {
                self.price_cents
            }
        }

        // `pub enum`: all variants are public automatically.
        #[derive(Debug)]
        pub enum Course {
            Starter,
            Main,
            Dessert,
        }

        pub fn standard_menu() -> Vec<(Course, Dish)> {
            vec![
                (Course::Starter, Dish::new("Soup", 650)),
                (Course::Main, Dish::new("Risotto", 1495)),
                (Course::Dessert, Dish::new("Tiramisu", 725)),
            ]
        }
    }

    pub mod kitchen {
        use super::menu::Dish; // `super` = the parent module (`restaurant`)

        pub fn cook(dish: &Dish) -> String {
            // A child module may use its ancestor's private helper, reached via `super::`:
            format!("{} ({})", dish.name, super::helper_label())
        }
    }

    fn helper_label() -> &'static str {
        "freshly cooked" // private to `restaurant`, but visible in its children
    }

    pub fn open() -> &'static str {
        // Siblings reach each other through paths.
        let _ = self::menu::standard_menu();
        "the restaurant is open"
    }
}

mod billing {
    use crate::restaurant::Dish; // absolute path through the re-export

    pub fn total_cents(dishes: &[Dish]) -> u32 {
        dishes.iter().map(|d| d.raw_cents()).sum() // pub(crate) is reachable here
    }
}

use restaurant::{kitchen, menu};

fn main() {
    println!("{}", restaurant::open());

    let menu = menu::standard_menu();
    for (course, dish) in &menu {
        println!("{course:?}: {} - {} - {}", dish.name, dish.price(), kitchen::cook(dish));
    }

    let dishes: Vec<restaurant::Dish> = menu.into_iter().map(|(_, d)| d).collect();
    println!("total: {} cents", billing::total_cents(&dishes));

    // These would NOT compile (try uncommenting):
    // println!("{}", dishes[0].price_cents);        // error[E0616]: field `price_cents` is private
    // restaurant::helper_label();                   // error[E0603]: function `helper_label` is private
}
