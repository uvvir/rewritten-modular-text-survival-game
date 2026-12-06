use crate::states::State;

type Wood = i32;
type Food = i32;
type Coins = i32;

struct GAME_INVENTORY {
    wood: Wood,
    food: Food,
}

pub struct Player {
    health: i32,
    maxHealth: i32,
    hunger: i32,
    body_temperature: i32,
    state: State,
    inventory: GAME_INVENTORY,
    coins: Coins,
    //placements: Vec<>
}

pub struct PlayerBuilder {
    health: i32,
    maxHealth: i32,
    hunger: i32,
    body_temperature: i32,
    state: State,
    inventory: GAME_INVENTORY,
    coins: Coins,
    //placements: Vec<>
}

impl PlayerBuilder {
    pub fn new() -> Self {
        Self {
            maxHealth: 100,
            health: 100.clamp(0, 100),
            hunger: 0,
            body_temperature: 37,
            state: State::Fine,
            inventory: GAME_INVENTORY { wood: 0, food: 0 },
            coins: 45,
        }
    }

    pub fn set_health(mut self, health: i32, maxhealth: i32) -> Self {
        self.maxHealth = maxhealth;
        self.health = health.clamp(0, self.maxHealth);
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
            maxHealth: self.maxHealth,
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
    // Secondary
    pub fn debugmode(&mut self) {
        loop {
            self.hunger = 0;
            self.maxHealth = 1000;
            self.health = 1000;
            self.coins = 1000000;
            self.body_temperature = 37;
            self.state = State::Fine;
        }
    }

    pub fn list_status(&self) {
        println!("Player - Status");
        println!(
            "Health: {}\nHunger: {}\nBody Temperature: {}\nCoins: {}",
            self.health, self.hunger, self.body_temperature, self.coins
        );
    }
}
