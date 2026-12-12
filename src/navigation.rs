//! Back-stack policy: each back press unwinds one meaningful layer before exit.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Destination {
    Studio,
    Scene,
    Party,
    Profile,
    Chat { conversation_id: String },
    PartyRoom { room_code: String },
    Settings,
}

#[derive(Debug, Clone)]
pub struct Navigation {
    stack: Vec<Destination>,
}

impl Default for Navigation {
    fn default() -> Self { Self { stack: vec![Destination::Studio] } }
}

impl Navigation {
    pub fn current(&self) -> &Destination {
        self.stack.last().expect("navigation always has a root destination")
    }

    pub fn push(&mut self, destination: Destination) {
        if self.current() != &destination { self.stack.push(destination); }
    }

    pub fn back(&mut self) -> BackResult {
        if self.stack.len() > 1 {
            self.stack.pop();
            BackResult::Popped(self.current().clone())
        } else {
            BackResult::ExitRequested
        }
    }

    pub fn depth(&self) -> usize { self.stack.len() }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackResult {
    Popped(Destination),
    ExitRequested,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn back_unwinds_one_screen_at_a_time_then_requests_exit() {
        let mut nav = Navigation::default();
        nav.push(Destination::Profile);
        nav.push(Destination::Settings);
        assert_eq!(nav.back(), BackResult::Popped(Destination::Profile));
        assert_eq!(nav.back(), BackResult::Popped(Destination::Studio));
        assert_eq!(nav.back(), BackResult::ExitRequested);
    }
}
