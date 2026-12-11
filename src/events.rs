use rand::RngExt;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Event {
    WolfAttack,
    Darkness,
    ButcherDay,
    Normal,
}

#[derive(PartialEq, Eq)]
pub struct DefinedEvent {
    call: String,
    event: Event,
    interval: i32,
    every_days: i32,
    chance: i32,
}

#[derive(PartialEq, Eq)]
pub struct EventCarrier {
    events: Vec<DefinedEvent>,
}

impl Event {
    pub fn parse(&self) -> &str {
        match self {
            Self::WolfAttack => "Wolf Attack Day",
            Self::Darkness => "Darkness",
            Self::ButcherDay => "Butcher Day",
            Self::Normal => "Normal",
        }
    }
}

impl EventCarrier {
    pub fn new() -> Self {
        Self {
            events: vec![
                DefinedEvent {
                    call: Event::WolfAttack.parse().to_string(),
                    event: Event::WolfAttack,
                    interval: 8,
                    every_days: 8,
                    chance: 1,
                },
                DefinedEvent {
                    call: Event::Darkness.parse().to_string(),
                    event: Event::Darkness,
                    interval: 60,
                    every_days: 60,
                    chance: 2,
                },
                DefinedEvent {
                    call: Event::ButcherDay.parse().to_string(),
                    event: Event::ButcherDay,
                    interval: 50,
                    every_days: 50,
                    chance: 7,
                },
            ],
        }
    }

    pub fn chance_event(&mut self, day: i32) -> Option<Event> {
        let mut rng = rand::rng();

        let randomized_chances = rng.random_range(0..10);

        for event in &mut self.events {
            if event.chance == randomized_chances && day >= event.every_days {
                event.every_days += event.interval;
                return Some(event.event);
            }
        }

        None
    }

    pub fn set_current_event(&mut self, day: i32) -> Event {
        let Some(event) = self.chance_event(day) else {
            return Event::Normal;
        };

        event
    }
}
