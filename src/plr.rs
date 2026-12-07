use std::io::{Stdin, Stdout};

use crate::{
    states::State,
    world::{GameTime, Phases},
};
use rand::RngExt;

type Wood = i32;
type Food = i32;
type Coins = i32;

pub struct GameInventory {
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
    // Player commands
    pub fn gather(&mut self) {
        println!("I went out for to gather some sticks.");
        let mut rng = rand::rng();

        if rng.random_range(0..=10) <= 6 {
            let amount = rng.random_range(1..4);

            println!(
                "I happen to come across {} sticks, maybe I could use that to craft something?",
                amount
            );

            self.inventory.wood += amount;
        } else {
            println!("I came across nothing.");
        }
    }

    pub fn eat(&mut self, s: &Stdin) {
        if self.inventory.food <= 0 {
            println!("I can't eat if I don't have anything to damn eat");
            return;
        }

        println!("I have this amount of food - {}", self.inventory.food);

        let mut amount = String::new();
        println!("I wonder how much should I eat >");

        s.read_line(&mut amount).unwrap();

        let amount = amount.trim().to_lowercase();

        match amount.parse::<i32>() {
            Ok(n) => {
                if n <= 0 {
                    println!("Can't do that now can we good sir?");
                    return;
                }
                if n > self.inventory.food {
                    println!(
                        "Alright alright, easy there, you don't have that much of food to eat."
                    );
                    return;
                }
                if self.hunger < 15 {
                    println!("You barely even feel hungry to eat");
                    return;
                }

                self.inventory.food -= n;
                self.deplete_hunger(2 * n);
                self.heal(1 + n);
            }
            Err(_) => println!("Not a valid number there good sir."),
        }
    }

    pub fn forage(&mut self) {
        println!("I went out for to forage something to eat.");
        let mut rng = rand::rng();

        if rng.random_range(0..=10) <= 2 {
            let amount = rng.random_range(1..4);

            println!(
                "I happen to come across {} berries, I should probably eat that.",
                amount
            );

            self.inventory.food += amount;
        } else {
            println!("I came across nothing.");
        }
    }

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

        self.increase_hunger(2);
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

    pub fn heal(&mut self, increasement: i32) {
        self.health = (self.health + increasement).clamp(0, 100);
        println!("You healed up by {}", increasement);
    }

    fn increase_hunger(&mut self, increasement: i32) {
        self.hunger = (self.hunger + increasement).clamp(0, 100);
    }

    fn deplete_hunger(&mut self, by: i32) {
        self.hunger = (self.hunger - by).clamp(0, 100);
    }

    pub fn is_dead(&self) -> bool {
        if self.state != State::Dead {
            false
        } else {
            true
        }
    }

    pub fn get_inventory(&mut self) -> &mut GameInventory {
        &mut self.inventory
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
            "Health: {}, Hunger: {}\nBody Temperature: {}, Coins: {}",
            self.health, self.hunger, self.body_temperature, self.coins
        );
        println!("Current State: {}", State::describe(&self.state));
    }
}
