use std::io::{Stdin, Stdout};

use crate::{
    crafting::{Craft, ItemKind, Recipe},
    states::State,
    villages::{Offer, Village},
    world::{GameTime, Phases},
};

use rand::RngExt;
pub struct GameInventory {
    wood: i32,
    food: i32,
    tools: Vec<Recipe>,
}

pub struct Player {
    health: i32,
    max_health: i32,
    hunger: i32,
    body_temperature: i32,
    state: State,
    inventory: GameInventory,
    coins: i32,
    placements: Vec<Recipe>,
    pub village: Option<Village>,
}

pub struct PlayerBuilder {
    health: i32,
    max_health: i32,
    hunger: i32,
    body_temperature: i32,
    state: State,
    inventory: GameInventory,
    coins: i32,
}

impl PlayerBuilder {
    pub fn new() -> Self {
        Self {
            max_health: 100,
            health: 100.clamp(0, 100),
            hunger: 0,
            body_temperature: 37,
            state: State::Fine,
            inventory: GameInventory {
                wood: 31,
                food: 0,
                tools: Vec::new(),
            },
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
            placements: Vec::new(),
            village: None,
        }
    }
}

impl Player {
    // Player commands
    pub fn purchase(&mut self, s: &Stdin) {
        let Some(v) = &self.village else {
            println!(
                "You're not in a village now to initiate a purchase, perhaps you can use the (walk) command?"
            );
            return;
        };

        v.get_poffers();

        let mut input = String::new();
        println!("Oh so you wish to initiate a purchase with the village?");

        println!("Enter what kind of item you wish to buy then > ");

        s.read_line(&mut input).unwrap();
        let input = input.trim().to_lowercase();

        if input.is_empty() {
            println!("You cannot just enter nothing lad, awful.");
            return;
        }

        let item = ItemKind::translate(&input);

        if item == ItemKind::Unknown {
            println!("This is not a valid item.");
            return;
        }

        let Some(offer) = &v.find_item(&item) else {
            println!("Ah the village doesn't have this item that you wish for.");
            return;
        };

        let mut amount = String::new();
        println!("So, how much of the item do you want to buy? > ");

        s.read_line(&mut amount).unwrap();

        let amount = amount.trim();

        match amount.parse::<i32>() {
            Ok(n) => {
                if n <= 0 {
                    println!(
                        "You can't just put on negatives or zero then get away with it, I know my stuff!"
                    );
                    return;
                }

                let price = offer.purchase_offer * n;

                if self.coins < price {
                    println!("Too low on money to buy that/that much.");
                    return;
                }

                match item {
                    ItemKind::Food => {
                        self.coins -= price;
                        self.inventory.food += n;
                        println!(
                            "{} has been deducted from your coins in exchange you have obtained {} of food",
                            price, n
                        );
                    }
                    ItemKind::Wood => {
                        self.coins -= price;
                        self.inventory.wood += n;
                        println!(
                            "{} has been deducted from your coins in exchange you have obtained {} of wood",
                            price, n
                        );
                    }
                    _ => {}
                }
            }
            Err(_) => {
                println!("Ah this is not a valid number you entered there");
            }
        }
    }

    pub fn sell(&mut self, s: &Stdin) {
        let Some(v) = &self.village else {
            println!(
                "You're not in a village now to sell your items, perhaps you can use the (walk) command?"
            );
            return;
        };

        v.get_poffers();

        let mut input = String::new();
        println!("Oh so you wish to sell your items to the village?");

        println!("Enter what kind of item you wish to sell then > ");

        s.read_line(&mut input).unwrap();
        let input = input.trim().to_lowercase();

        if input.is_empty() {
            println!("You cannot just enter nothing lad, awful.");
            return;
        }

        let item = ItemKind::translate(&input);

        if item == ItemKind::Unknown {
            println!("This is not a valid item.");
            return;
        }

        let Some(offer) = &v.find_item(&item) else {
            println!("Ah the village doesn't buy this item.");
            return;
        };

        let mut amount = String::new();
        println!("So, how much of the item do you want to sell? > ");

        s.read_line(&mut amount).unwrap();

        let amount = amount.trim();

        match amount.parse::<i32>() {
            Ok(n) => {
                if n <= 0 {
                    println!(
                        "You can't just put on negatives or zero then get away with it, I know my stuff!"
                    );
                    return;
                }

                let gain = offer.sell_offer * n;

                match item {
                    ItemKind::Food => {
                        if self.inventory.food < n {
                            println!("You don't have enough to sell now do ya?");
                            return;
                        }

                        self.coins += gain;
                        self.inventory.food -= n;
                        println!(
                            "{} has been added to your coins in exchange you have lost {} of food",
                            gain, n
                        );
                    }
                    ItemKind::Wood => {
                        if self.inventory.wood < n {
                            println!("You don't have enough to sell now do ya?");
                            return;
                        }

                        self.coins += gain;
                        self.inventory.wood -= n;
                        println!(
                            "{} has been added to your coins in exchange you have lost {} of wood",
                            gain, n
                        );
                    }
                    _ => {}
                }
            }
            Err(_) => {
                println!("Ah this is not a valid number you entered there");
            }
        }
    }

    pub fn walk(&mut self, time: &mut GameTime) {
        println!("Time for a good walk.");

        let mut rng = rand::rng();
        for _ in 0..5 {
            self.environmental_changes(time);
            self.simulate();
            time.advance();
        }

        if rng.random_range(1..=10) <= 3 {
            let village = Village::new();
            println!(
                "I happen to come across a village by the name of {}, perhaps I should trade with them?",
                village.get_name()
            );

            self.village = Some(village);
            return;
        }

        self.village = None;
        println!("I came across nothing");
    }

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
        self.increase_hunger(2);
        self.update_state();
        self.consequences();
        self.update_state();

        for r in self.placements.iter_mut().chain(&mut self.inventory.tools) {
            r.deteriorate();

            if r.call == "campfire" {
                self.body_temperature += 6;
            }
        }

        if let Some(v) = &self.village {
            self.body_temperature -= v.heat_increasement;
        }

        self.placements.retain(|r| r.durable_ticks > 0);
        self.inventory.tools.retain(|r| r.durable_ticks > 0);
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

    pub fn update_state(&mut self) {
        let state = match (self.health, self.body_temperature, self.hunger) {
            (..=0, _, _) => State::Dead,
            (_, ..=0, _) => State::Freezing,
            (_, _, 70..) => State::Starving,
            (_, _, 20..) => State::Hungry,
            _ => State::Fine,
        };
        self.state = state;
    }

    // Helper functions

    pub fn in_village(&self) -> Option<&Village> {
        self.village.as_ref()
    }

    pub fn has_resources(&self, kind: &ItemKind, amount: i32) -> bool {
        match kind {
            ItemKind::Wood => self.inventory.wood >= amount,
            ItemKind::Food => self.inventory.food >= amount,
            ItemKind::Stones => false,
            _ => false,
        }
    }

    pub fn consume_ingredients(&mut self, ingredients: &[(ItemKind, i32)]) -> bool {
        let has_all = ingredients
            .iter()
            .all(|(kind, amount)| self.has_resources(kind, *amount));

        if !has_all {
            return false;
        }

        for (kind, amount) in ingredients {
            match kind {
                ItemKind::Wood => self.inventory.wood -= amount,
                ItemKind::Stones => {}
                ItemKind::Food => self.inventory.food -= amount,
                ItemKind::Unknown => println!("Unknown Ingredient."),
            }
        }

        true
    }

    pub fn take_damage(&mut self, damage: i32) {
        self.health = (self.health - damage).clamp(0, self.max_health);
        println!("Hurt by {}", damage);
    }

    pub fn heal(&mut self, increasement: i32) {
        self.health = (self.health + increasement).clamp(0, self.max_health);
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

    pub fn get_current_wood(&self) -> i32 {
        self.inventory.wood
    }

    pub fn get_current_food(&self) -> i32 {
        self.inventory.food
    }

    pub fn push_tools(&mut self, r: Recipe) {
        self.inventory.tools.push(r);
    }

    pub fn push_placements(&mut self, recipe: Recipe) {
        self.placements.push(recipe);
    }

    pub fn debugmode(&mut self) {
        self.hunger = 0;
        self.max_health = 1000;
        self.health = 1000;
        self.coins = 1000000;
        self.body_temperature = 37;
        self.state = State::Fine;
        self.inventory.wood = 100000;
        self.inventory.food = 100000;
    }

    pub fn list_status(&self) {
        println!("Player - Status");
        println!(
            "Health: {}, Hunger: {}\nBody Temperature: {}, Coins: {}",
            self.health, self.hunger, self.body_temperature, self.coins
        );
        println!("Current State: {}", State::describe(&self.state));
        println!(
            "Resources: Wood - {}, Food - {}",
            self.inventory.wood, self.inventory.food
        );

        self.list_inventory();
    }

    pub fn list_inventory(&self) {
        if !self.placements.is_empty() || !self.inventory.tools.is_empty() {
            for t in &self.inventory.tools {
                println!(
                    "Tool - {} - Disappears in {} ticks",
                    t.call, t.durable_ticks
                );
            }

            for p in &self.placements {
                println!(
                    "Placement - {} - Disappears in {} ticks",
                    p.call, p.durable_ticks
                );
            }
        }
    }
}
