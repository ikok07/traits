use std::cmp::Ordering;
use std::cmp::Ordering::{Equal, Greater, Less};

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Duration {
    hours: u32,
    minutes: u32,
    seconds: u32
}

impl Duration {
    fn new(hours: u32, minutes: u32, seconds: u32) -> Duration {
        return Duration {hours, minutes, seconds};
    }
}

// impl PartialEq for Duration {
//     fn eq(&self, other: &Self) -> bool {
//         return self.hours == other.hours && self.minutes == other.minutes && self.seconds == other.seconds;
//     }
// }
//
// impl PartialOrd for Duration {
//     fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
//         if self == other {
//             return Some(Equal);
//         }
//
//         if  (self.hours < other.hours) ||
//             (self.hours == other.hours && self.minutes < other.minutes) ||
//             (self.hours == other.hours && self.minutes == other.minutes && self.seconds < other.seconds) {
//             return Some(Less);
//         }
//
//         return Some(Greater);
//     }
// }

// impl Copy for Duration {}

fn main() {
    let duration1 = Duration::new(1, 0, 0);
    let duration2 = duration1;
    if duration1 == duration2 {
        println!("{duration1:?} {duration2:?}");
    }

    let duration3 = Duration::new(2, 20, 30);

    let mut durations = vec![duration3, duration2, duration1];
    println!("{durations:?}");
    durations.sort();
    println!("{durations:?}");
}