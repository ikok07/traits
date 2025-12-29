use std::fmt::{write, Debug, Display, Formatter};
use std::fs;
use std::ops::Drop;

enum AppleType {
    GrannySmith,
    RedDelicious
}

impl Display for AppleType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            AppleType::GrannySmith => write!(f, "Granny Smith 🍏"),
            AppleType::RedDelicious => write!(f, "Delicious 🍎")
        }
    }
}

impl Debug for AppleType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            AppleType::GrannySmith => write!(f, "AppleType::GrannySmith"),
            AppleType::RedDelicious => write!(f, "AppleType::RedDelicious")
        }
    }
}

struct Apple {
    kind: AppleType,
    price: f64
}

impl Display for Apple {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        return write!(f, "{} for {}", self.kind, self.price);
    }
}

impl Debug for Apple {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f
            .debug_struct("** Apple **")
            .field("Kind", &self.kind)
            .field("Price", &self.price)
            .finish()
    }
}

impl Drop for Apple {
    fn drop(&mut self) {
        match fs::remove_file("apple.txt") {
            Ok(_) => println!("Apple file deleted!"),
            Err(err) => eprintln!("Failed to delete apple file! {err}")
        }
    }
}

fn main() {
    let lunch_snack = Apple {
        kind: AppleType::GrannySmith,
        price: 1.04
    };

    println!("{:?}", lunch_snack);
}