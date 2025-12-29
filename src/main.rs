use traits::lodging::{Hotel, AirBNB, Description, Accommodation};
use traits::utils;

fn main() {
    let mut hotel = Hotel::new("A luxury hotel".to_string(), "A very luxury hotel".to_string());
    let mut airbnb = AirBNB::new("A luxury apartment".to_string(), "An apartment located in the suburbs".to_string());

    println!("{}", hotel.get_description());
    println!("{}", airbnb.get_description());

    hotel.book("Christian", 0);
    airbnb.book("Jake", 3);

    println!("{}", hotel.summarize());

    utils::book_for_one_night(&mut airbnb, "Michael");
    utils::mix_and_match(&mut hotel, &mut airbnb, "John");

    println!("{hotel:?}");
    println!("{airbnb:?}");

    // let stays: Vec<&dyn Accommodation> = vec![&hotel, &airbnb];
}