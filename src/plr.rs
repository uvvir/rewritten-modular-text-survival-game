use crate::{
    states::State,
    world::{GameTime, Phases},
};

type Wood = i32;
type Food = i32;
type Coins = i32;

struct GameInventory {
    wood: Wood,
    food: Food,
}

pub struct Player {
    health: i32,
    max_health: i32,
    hunger: i32,
    body_temperature: i32,
    state: State,
    inventory: GameInventory,
    coins: Coins,
    //placements: Vec<>
}

pub struct PlayerBuilder {
    health: i32,
    max_health: i32,
    hunger: i32,
    body_temperature: i32,
    state: State,
    inventory: GameInventory,
    coins: Coins,
    //placements: Vec<>
}

impl PlayerBuilder {
    pub fn new() -> Self {
        Self {
            max_health: 100,
            health: 100.clamp(0, 100),
            hunger: 0,
            body_temperature: 37,
            state: State::Fine,
            inventory: GameInventory { wood: 0, food: 0 },
            coins: 45,
        }
    }

    pub fn set_health(mut self, health: i32, max_health: i32) -> Self {
        self.max_health = max_health;
        self.health = health.clamp(0, self.max_health);
        self
    }

    pub fn set_default_hunger(mut self, hunger: i32) -> Self {
        self.hunger = hunger;
        self
    }

    pub fn set_default_temperature(mut self, temp: i32) -> Self {
        self.body_temperature = temp;
        self
    }

    pub fn set_default_state(mut self, state: State) -> Self {
        self.state = state;
        self
    }

    pub fn set_default_coins(mut self, coins: i32) -> Self {
        self.coins = coins;
        self
    }

    pub fn build(self) -> Player {
        Player {
            max_health: self.max_health,
            health: self.health,
            hunger: self.hunger,
            body_temperature: self.body_temperature,
            state: self.state,
            inventory: self.inventory,
            coins: self.coins,
        }
    }
}

impl Player {
    // Important functions
    pub fn simulate(&mut self) {
        let state = match (self.health, self.body_temperature, self.hunger) {
            (..=0, _, _) => State::Dead,
            (_, ..=0, _) => State::Freezing,
            (_, _, 70..) => State::Starving,
            (_, _, 20..) => State::Hungry,
            _ => State::Fine,
        };
        self.state = state;

        self.hunger = (self.hunger + 2).clamp(0, 100);
        self.consequences();
    }

    pub fn environmental_changes(&mut self, time: &GameTime) {
        match time.get_phase() {
            Phases::Day => self.body_temperature += 2,
            Phases::Evening => self.body_temperature += 1,
            Phases::Night => self.body_temperature -= 4,
        }
    }

    // Sub important functions
    fn consequences(&mut self) {
        match self.state {
            State::Freezing => self.take_damage(5),
            State::Starving => self.take_damage(2),
            _ => {}
        }
    }

    // Helper functions
    pub fn take_damage(&mut self, damage: i32) {
        self.health = (self.health - damage).clamp(0, 100);
        println!("Hurt by {}", damage);
    }

    pub fn is_dead(&self) -> bool {
        if self.state != State::Dead {
            false
        } else {
            true
        }
    }

    pub fn debugmode(&mut self) {
        self.hunger = 0;
        self.max_health = 1000;
        self.health = 1000;
        self.coins = 1000000;
        self.body_temperature = 37;
        self.state = State::Fine;
    }

    pub fn list_status(&self) {
        println!("Player - Status");
        println!(
            "Health: {}\nHunger: {}\nBody Temperature: {}\nCoins: {}",
            self.health, self.hunger, self.body_temperature, self.coins
        );
        println!("Current State: {}", State::describe(&self.state));
    }
}
