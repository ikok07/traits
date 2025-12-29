
#[derive(Clone, Debug)]
struct Appointment {
    doctor: String,
    start_time: String,
    end_time: String
}

impl Appointment {
    fn new(doctor: &str, start_time: &str, end_time: &str) -> Appointment {
        return Appointment {doctor: doctor.to_string(), start_time: start_time.to_string(), end_time: end_time.to_string()};
    }
}

// impl Clone for Appointment {
//     fn clone(&self) -> Self {
//         return Appointment {doctor: self.doctor.clone(), start_time: self.start_time.clone(), end_time: self.end_time.clone()};
//     }
// }

fn main() {
    let morning_apt = Appointment::new("Dr. Andrews", "9:00AM", "10:00AM");
    let afternoon_apt = morning_apt.clone();
}