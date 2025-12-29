use std::collections::HashMap;
use std::fmt::Display;

pub trait Description {
    fn get_description(&self) -> &str {
        return "There is no description available!";
    }
}

pub trait Accommodation {
    const MIN_NIGHTS: u32 = 1;
    fn book(&mut self, name: &str, nights: u32);
}

#[derive(Debug)]
pub struct Hotel<T> {
    name: T,
    description: String,
    reservations: HashMap<String, u32>
}

impl<T> Hotel<T> {
    pub fn new(name: T, description: String) -> Self {
        return Hotel {name, description, reservations: HashMap::new()};
    }
}

impl<T: Display> Hotel<T> {
    pub fn summarize(&self) -> String {
        return format!("{}: {}", self.name, self.get_description());
    }
}

impl<T> Description for Hotel<T> {
    fn get_description(&self) -> &str {
        return self.description.as_str();
    }
}

impl<T> Accommodation for Hotel<T> {
    fn book(&mut self, name: &str, nights: u32) {
        if nights < Self::MIN_NIGHTS {
            todo!("Case where provided nights is smaller than MIN_NIGHTS constant is not yet implemented!");
        }
        self.reservations.insert(name.to_string(), nights);
    }
}

#[derive(Debug)]
pub struct AirBNB {
    host: String,
    description: String,
    guests: Vec<(String, u32)>
}

impl AirBNB {
    pub fn new(host: String, description: String) -> AirBNB {
        return AirBNB {host, description, guests: vec![]};
    }
}

impl Description for AirBNB {
    fn get_description(&self) -> &str {
        return self.description.as_str();
    }
}

impl Accommodation for AirBNB {
    const MIN_NIGHTS: u32 = 3;
    fn book(&mut self, name: &str, nights: u32) {
        if nights < Self::MIN_NIGHTS {
            todo!("Case where provided nights is smaller than MIN_NIGHTS constant is not yet implemented!");
        }
        self.guests.push((name.to_string(), nights));
    }
}