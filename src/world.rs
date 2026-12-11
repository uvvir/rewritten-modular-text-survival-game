use crate::events::{Event, EventCarrier};

pub struct GameTime {
    hour: i32,
    day: i32,
    pub time_scale: i32,
    phase: Phases,
    current_event: Event,
    pub ticks: i32,
}

#[derive(PartialEq, Eq)]
pub enum Phases {
    Day,
    Evening,
    Night,
}

impl GameTime {
    pub fn new(day: i32, hour: i32, time_scale: i32, phase: Phases) -> Self {
        Self {
            day: day,
            hour: hour,
            time_scale: time_scale,
            phase: phase,
            current_event: Event::Normal,
            ticks: 100,
        }
    }

    pub fn get_time(&self) -> (i32, i32) {
        (self.day, self.hour)
    }
    pub fn get_phase(&self) -> &Phases {
        &self.phase
    }

    pub fn advance(&mut self, event: &mut EventCarrier) {
        self.hour += 1 * self.time_scale;
        self.phase = self.time_state();
        self.ticks += 1;

        if self.hour >= 24 {
            self.hour = 0;
            self.day += 1;
            self.current_event = event.set_current_event(self.day);
        }

        if self.current_event == Event::Darkness {
            self.phase = Phases::Night;
        }
    }

    pub fn get_current_event(&self) -> Event {
        self.current_event
    }

    pub fn time_state(&self) -> Phases {
        match self.hour {
            ..12 => Phases::Night,
            12..16 => Phases::Day,
            16.. => Phases::Evening,
        }
    }
}

impl Phases {
    pub fn parse(&self) -> &str {
        match self {
            Self::Day => "Shining morning, lovely.",
            Self::Evening => "Ah, almost night there. - Evening",
            Self::Night => "It's nighty night.",
        }
    }
}
