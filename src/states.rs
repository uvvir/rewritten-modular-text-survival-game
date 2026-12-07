use crate::plr::{self, Player};

#[derive(PartialEq, Eq)]
pub enum State {
    Fine,
    Hungry,
    Sleepy,
    Starving,
    Freezing,
    Dead,
}

impl State {
    pub fn describe(&self) -> &str {
        match self {
            State::Dead => "Dead.",
            State::Fine => "All right - Perfectly fine",
            State::Hungry => "Feeling a bit hungry there, maybe try (eat)",
            State::Sleepy => "So damn sleepy...",
            State::Freezing => "Ssssoooo CCCCcold! - Freezing to death",
            State::Starving => "My stomach keeps twisting - Starving to death",
        }
    }
}
