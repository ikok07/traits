use std::fmt::{Display, Formatter};

trait Investment<T>: Display {
    fn amount(&self) -> T;
    fn set_amount(&mut self, new_amount: T);

    fn double_amount(&mut self);
}

trait Taxable: Investment<f64> {
    const TAX_RATE: f64 = 0.25;

    fn tax_bill(&self) -> f64 {
        return self.amount() * Self::TAX_RATE;
    }
}

struct Income {
    amount: f64
}

impl Display for Income {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        return write!(f, "The income is {}", self.amount());
    }
}

impl Investment<f64> for Income {
    fn amount(&self) -> f64 {
        return self.amount;
    }

    fn set_amount(&mut self, new_amount: f64) {
        self.amount = new_amount;
    }

    fn double_amount(&mut self) {
        self.amount = self.amount * 2.0;
    }
}

impl Taxable for Income {}

struct QualityTime {
    minutes: u32
}

impl Display for QualityTime {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        return write!(f, "The minutes are {}", self.amount());
    }
}

impl Investment<u32> for QualityTime {
    fn amount(&self) -> u32 {
        self.minutes
    }

    fn set_amount(&mut self, new_amount: u32) {
        self.minutes = new_amount;
    }

    fn double_amount(&mut self) {
        self.minutes = self.minutes * 2;
    }
}

fn main() {
    let income = Income {amount: 1000.0};
    let weekend = QualityTime {minutes: 120};

    println!("{income}");
    println!("{weekend}");
}