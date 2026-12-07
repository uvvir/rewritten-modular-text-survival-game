// it is probably better to have state machine but i don't see it needed for this type of project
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
            Self::Dead => "Dead.",
            Self::Fine => "All right - Perfectly fine",
            Self::Hungry => "Feeling a bit hungry there, maybe try (eat)",
            Self::Sleepy => "So damn sleepy...",
            Self::Freezing => "Ssssoooo CCCCcold! - Freezing to death",
            Self::Starving => "My stomach keeps twisting - Starving to death",
        }
    }
}
