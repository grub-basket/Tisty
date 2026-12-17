use crate::platform::{Chimes, Current};

impl Chimes for Current {
    fn ready(&self) {}

    fn rang(&self, _tone: &str) -> bool {
        false
    }
}
