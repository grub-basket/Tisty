/// The core's own sounds: reminders and closings the window did not ring. `false` leaves the tone to the page.
pub trait Chimes {
    fn ready(&self);
    fn rang(&self, tone: &str) -> bool;
}
