use std::fmt::{write, Debug, Display, Formatter};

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
            AppleType::GrannySmith => write!(f, "GrannySmith"),
            AppleType::RedDelicious => write!(f, "RedDelicious")
        }
    }
}

#[derive(Debug)]
struct Apple {
    kind: AppleType,
    price: f64
}

impl Display for Apple {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        return write!(f, "{} for {}", self.kind, self.price);
    }
}

fn main() {
    let lunch_snack = Apple {
        kind: AppleType::GrannySmith,
        price: 1.04
    };

    println!("{:?}", lunch_snack);
}