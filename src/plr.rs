use crate::{
    crafting::{
        ItemKind::{self, Wood},
        Recipe,
    },
    events::{Event, EventCarrier},
    states::State,
    villages::Village,
    world::{GameTime, Phases},
};
use std::io::{Read, Stdin};

use rand::RngExt;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Animal {
    Sheep,
    Cow,
    Chicken,
    Goose,
    Bunny,
    Unknown,
}

impl Animal {
    pub fn translate(&self) -> &str {
        match self {
            Self::Bunny => "bunny",
            Self::Chicken => "chicken",
            Self::Cow => "cow",
            Self::Goose => "goose",
            Self::Sheep => "sheep",
            Self::Unknown => "unknown",
        }
    }

    pub fn parse(&self, input: &str) -> Self {
        match input {
            "bunny" => Self::Bunny,
            "chicken" => Self::Chicken,
            "cow" => Self::Cow,
            "goose" => Self::Goose,
            "sheep" => Self::Sheep,
            _ => Self::Unknown
        }
    }

    pub fn amount_of_meat(&self, input: &str) -> i32 {
        match self.parse(input) {
            Self::Bunny => 15,
            Self::Chicken => 25,
            Self::Goose => 30,
            Self::Cow => 50,
            Self::Sheep => 40,
            _ => 0
        }
    }
}

pub struct GameInventory {
    wood: i32,
    food: i32,
    stone: i32,
    tools: Vec<Recipe>,
}

pub struct Player {
    health: i32,
    max_health: i32,
    hunger: i32,
    exhaustion: i32,
    body_temperature: i32,
    state: State,
    inventory: GameInventory,
    coins: i32,
    placements: Vec<Recipe>,
    animals: Vec<Animal>,
    pub village: Option<Village>,
}

pub struct PlayerBuilder {
    health: i32,
    max_health: i32,
    hunger: i32,
    exhaustion: i32,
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
            exhaustion: 0,
            body_temperature: 37,
            state: State::Fine,
            inventory: GameInventory {
                wood: 0,
                food: 0,
                stone: 0,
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

    pub fn set_default_wood(mut self, wood: i32) -> Self {
        self.inventory.wood = wood;
        self
    }

    pub fn set_default_food(mut self, food: i32) -> Self {
        self.inventory.food = food;
        self
    }

    pub fn set_default_stone(mut self, stone: i32) -> Self {
        self.inventory.stone = stone;
        self
    }

    pub fn build(self) -> Player {
        Player {
            max_health: self.max_health,
            health: self.health,
            hunger: self.hunger,
            exhaustion: self.exhaustion,
            body_temperature: self.body_temperature,
            state: self.state,
            inventory: self.inventory,
            coins: self.coins,
            placements: Vec::new(),
            animals: Vec::new(),
            village: None,
        }
    }
}

impl Player {
    pub fn new() -> Self {
        Self {
            max_health: 100,
            health: 100.clamp(0, 100),
            hunger: 0,
            exhaustion: 0,
            body_temperature: 37,
            state: State::Fine,
            inventory: GameInventory {
                wood: 40,
                food: 25,
                stone: 15,
                tools: Vec::new(),
            },
            coins: 45,
            placements: Vec::new(),
            animals: Vec::new(),
            village: None,
        }
    }

    pub fn butcher(&mut self, s: &Stdin) {
        if self.is_exhausted() {
            println!("Too exhausted to do such a demanding task.");
            return;
        }

        if self.animals.is_empty() {
            println!("You don't have any animals to butcher, maybe try (hunt)ing?");
            return;
        }

        if self.inventory.tools.iter().find(|r| r.call == "butchering knife").is_none() {
            println!("You don't have a butchering knife to proceed with this action");
            return;
        }

        let mut input = String::new();

        println!("The animals you currently have:");
        for animal in &self.animals {
            println!("{}", animal.translate());
        }

        println!("What animal would you like to butcher? > ");

        s.read_line(&mut input).unwrap();

        let input = input.trim().to_lowercase();

        if input.is_empty() {
            println!("You've passed nothing, awful..");
            return;
        }

        for i in 0..self.animals.len() {
            let selected_animal = self.animals[i].translate();

            if input == selected_animal {
                let animal = self.animals.remove(i);
                let amount = animal.amount_of_meat(&input);

                println!("Great, now butcher your {}.", input);

                for _ in 0..4 {
                    println!("Butchering...");
                    s.read_line(&mut String::new()).unwrap();
                }

                println!("You've recieved {} from butchering, Great job!", amount);
                self.inventory.food += amount;
                return;
            }
        }
    }

    pub fn hunt(&mut self, s: &Stdin, time: &mut GameTime, event: &mut EventCarrier) {
        if self.is_exhausted() {
            println!("Too exhausted to do such a demanding task.");
            return;
        }

        if self.inventory.tools.iter().find(|r| r.call == "bow" || r.call == "sword").is_none(){
            println!("Can't hunt without a bow or a sword now can ya?");
            return;
        }

        let mut rng = rand::rng();

        let chances_of_success = rng.random_range(0.. 10);

        let animals = [Animal::Sheep, Animal::Bunny, Animal::Cow, Animal::Chicken, Animal::Goose];
        let selected_animal = animals[rng.random_range(0.. animals.len())];

        println!("Going out in a hunt aren't ya?");
        println!("Alrighty");

        for _ in 0..3 {
            time.advance(event);
            self.simulate(time);

            s.read_line(&mut String::new()).unwrap();
            println!("Search.");
        }

        if chances_of_success <= 8 && time.get_current_event() == Event::ButcherDay || chances_of_success <= 3 {
            println!("You've captured a {}! congrats.", selected_animal.translate());
            self.animals.push(selected_animal);
            return;
        }

        println!("You've got nothing, better luck next time lad.");
    }

    // Player commands
    pub fn sleep(&mut self, time: &mut GameTime, event: &mut EventCarrier) {
        if self.exhaustion <= 30 {
            println!("You are not sleepy enough yet!");
            return;
        }

        if self.placements.iter().any(|r| r.call == "bed") || self.village.is_some() {
            println!(
                "feeling your eyes already dropping down, You lay down on your bed and fall asleep..."
            );
            println!("Zzzzzzz");

            for _ in 0..=7 {
                self.environmental_changes(time);
                self.simulate(time);
                time.advance(event);
                self.decrease_exhaustion(10);
            }
        } else {
            println!("What a rough sleep spot... Yet you decide to sleep anyways.");
            println!("Zzzzzz..");

            for _ in 0..=7 {
                self.environmental_changes(time);
                self.simulate(time);
                time.advance(event);
                self.decrease_exhaustion(3);
            }
        }
    }
    pub fn chop(&mut self, s: &Stdin) {
        if self.is_exhausted() {
            println!("You're too exhausted for that.");
            return;
        }

        if self.village.is_some() {
            println!("You're in a village now aren't ya? the town folks wouldn't love this.");
            println!(
                "The trees are their goddess or something, they always go on rambling about nameless heretics."
            );
            return;
        }

        let Some(axe) = self.inventory.tools.iter_mut().find(|r| r.call == "axe") else {
            println!("You can't just go around trying to punch some trees like a maniac.");
            return;
        };

        let mut rng = rand::rng();

        println!("So you're trying to chop some trees?");
        println!("Alright then.");

        let mut input = String::new();

        s.read_line(&mut input).unwrap();
        println!("Chop!");
        s.read_line(&mut input).unwrap();
        println!("Chop!");
        s.read_line(&mut input).unwrap();
        println!("Chop!");

        let chances = rng.random_range(0..=1);
        let amount = rng.random_range(6..20);

        match chances {
            1 => {
                println!("You successfully chopped down a tree! here is your reward bud");
                println!("{} of wood has been added to your inventory", amount);
                self.inventory.wood += amount;
                axe.durable_ticks -= 35;
            }
            0 => {
                println!(
                    "Oops... you didn't really chop down the tree huh... well here is something at least"
                );
                println!("2 of sticks has been added to your inventory");
                self.inventory.wood += 2;
                return;
            }
            _ => {
                println!("Some kind of failure retardation happened there");
            }
        }
    }

    pub fn mining(&mut self, s: &Stdin) {
        if self.is_exhausted() {
            println!("You're too exhausted for that.");
            return;
        }
        if self.village.is_some() {
            println!("You're in a village now aren't ya? the town folks wouldn't love this.");
            println!(
                "The trees are their goddess or something, they always go on rambling about nameless heretics."
            );
            return;
        }

        let Some(pickaxe) = self
            .inventory
            .tools
            .iter_mut()
            .find(|r| r.call == "pickaxe")
        else {
            println!("You can't just go around trying to punch some stones like a maniac.");
            return;
        };

        let mut rng = rand::rng();

        println!("So you're trying to mine some stones now huh?");
        println!("Alright then.");

        let mut input = String::new();

        s.read_line(&mut input).unwrap();
        println!("Mine!");
        s.read_line(&mut input).unwrap();
        println!("Mine!");
        s.read_line(&mut input).unwrap();
        println!("Mine!");

        let chances = rng.random_range(0..=1);
        let amount = rng.random_range(8..35);

        match chances {
            1 => {
                println!("You successfully mined a stone! here is your reward bud");
                println!("{} of stones has been added to your inventory", amount);
                self.inventory.stone += amount;
                pickaxe.durable_ticks -= 45;
            }
            0 => {
                println!(
                    "Oops... you didn't really mine down the stone huh... well better luck next time"
                );
                return;
            }
            _ => {
                println!("Some kind of failure retardation happened there");
            }
        }
    }

    pub fn purchase(&mut self, s: &Stdin) {
        if self.is_exhausted() {
            println!("You're too exhausted for that.");
            return;
        }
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
                    ItemKind::Stone => {
                        self.coins -= price;
                        self.inventory.stone += n;
                        println!(
                            "{} has been deducted from your coins in exchange you have obtained {} of stones",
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
        if self.is_exhausted() {
            println!("You're too exhausted for that.");
            return;
        }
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
                    ItemKind::Stone => {
                        if self.inventory.stone < n {
                            println!("You don't have enough to sell now do ya?");
                            return;
                        }

                        self.coins += gain;
                        self.inventory.stone -= n;
                        println!(
                            "{} has been added to your coins in exchange you have lost {} of stones",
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

    pub fn walk(&mut self, time: &mut GameTime, event: &mut EventCarrier) {
        if self.is_exhausted() {
            println!("You're too exhausted for that.");
            return;
        }
        println!("Time for a good walk.");

        let mut rng = rand::rng();
        self.ticks_passing(10, time, event);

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
        if self.is_exhausted() {
            println!("You're too exhausted for that.");
            return;
        }

        println!("I went out for to gather.");
        let mut rng = rand::rng();

        if rng.random_range(0..=10) <= 6 {
            let amount = rng.random_range(1..4);
            let selector_list = [ItemKind::Wood, ItemKind::Stone];
            let selected_type = &selector_list[rng.random_range(0..selector_list.len())];

            match selected_type {
                ItemKind::Wood => {
                    println!(
                        "I happen to come across {} sticks, maybe I could use that to craft something?",
                        amount
                    );
                    self.inventory.wood += amount;
                }
                ItemKind::Stone => {
                    println!(
                        "I happen to come across {} stones, maybe I could use that to craft something?",
                        amount
                    );
                    self.inventory.stone += amount;
                }
                _ => {}
            }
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
        if self.is_exhausted() {
            println!("You're too exhausted for that.");
            return;
        }
        println!("I went out for to forage something to eat.");
        let mut rng = rand::rng();

        if rng.random_range(0..=10) <= 8 {
            let amount = rng.random_range(4..10);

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
    pub fn simulate(&mut self, time: &mut GameTime) {
        self.increase_hunger(2);
        self.update_state();
        self.consequences(time);
        self.update_state();

        self.placements.retain(|r| r.durable_ticks > 0);
        self.inventory.tools.retain(|r| r.durable_ticks > 0);

        for r in self.placements.iter_mut().chain(&mut self.inventory.tools) {
            r.deteriorate();

            if r.call == "campfire" {
                self.body_temperature += 6;
            }
        }

        if let Some(v) = &self.village {
            self.body_temperature += v.heat_increasement;
        }

        if self.body_temperature >= 75 {
            self.take_damage(7);
        }

        if self.exhaustion >= 100 {
            self.take_damage(3);
        }
    }

    pub fn environmental_changes(&mut self, time: &GameTime) {
        match time.get_phase() {
            Phases::Day => {
                self.body_temperature += 2;
                self.increase_exhaustion(1);
            }
            Phases::Evening => self.body_temperature += 1,
            Phases::Night => {
                self.body_temperature -= 4;
                self.increase_exhaustion(3);
            }
        }
    }

    // Sub important functions
    fn consequences(&mut self, time: &mut GameTime) {
        let mut rng = rand::rng();

        match self.state {
            State::Freezing => self.take_damage(5),
            State::Starving => self.take_damage(2),
            _ => {}
        }

        match time.get_current_event() {
            Event::WolfAttack => {
                let chances_of_attack = rng.random_range(0..=10);

                if chances_of_attack > 3 {
                    return;
                }

                if self.is_exhausted() {
                    println!("A wolf have ambushed you while you are exhausted!");
                    self.take_damage(70);
                    return;
                }

                let Some(sword) = self.inventory.tools.iter_mut().find(|r| r.call == "sword")
                else {
                    println!("You've been attacked by a wolf but you managed to escape.");
                    self.take_damage(rng.random_range(5..30));
                    return;
                };

                let chances_of_killing = rng.random_range(0..=10);

                if chances_of_killing <= 7 {
                    let amount = rng.random_range(5..35);
                    sword.durable_ticks -= 15;
                    self.inventory.food += amount;

                    println!(
                        "You managed to kill a wolf, and as a reward you will be granted {} of food",
                        amount
                    );
                    return;
                }

                println!("You managed to scare off the wolf but you were slightly hurt.");
                self.take_damage(5);
            }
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
    pub fn ticks_passing(
        &mut self,
        tick_amount: i32,
        time: &mut GameTime,
        event: &mut EventCarrier,
    ) {
        for _ in 0..tick_amount {
            self.environmental_changes(time);
            self.simulate(time);
            time.advance(event);
        }
    }

    pub fn is_exhausted(&self) -> bool {
        if self.exhaustion >= 45 {
            return true;
        }
        false
    }

    pub fn increase_exhaustion(&mut self, amount: i32) {
        self.exhaustion = (self.exhaustion + amount).clamp(0, 100);
    }

    pub fn decrease_exhaustion(&mut self, amount: i32) {
        self.exhaustion = (self.exhaustion - amount).clamp(0, 100);
    }

    pub fn has_resources(&self, kind: &ItemKind, amount: i32) -> bool {
        match kind {
            ItemKind::Wood => self.inventory.wood >= amount,
            ItemKind::Food => self.inventory.food >= amount,
            ItemKind::Stone => self.inventory.stone >= amount,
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
                ItemKind::Stone => self.inventory.stone -= amount,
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
        self.inventory.stone = 100000;
    }

    pub fn list_status(&self) {
        println!("Player - Status");
        println!(
            "Health: {}, Hunger: {}\nBody Temperature: {}, Coins: {}, \nExhaustion: {}",
            self.health, self.hunger, self.body_temperature, self.coins, self.exhaustion
        );
        println!("Current State: {}", State::describe(&self.state));
        println!(
            "Resources: Wood - {}, Food - {}, Stones - {}",
            self.inventory.wood, self.inventory.food, self.inventory.stone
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
