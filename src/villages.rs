use rand::RngExt;

use crate::crafting::ItemKind;

pub struct Offer {
    pub item: ItemKind,
    pub purchase_offer: i32,
    pub sell_offer: i32,
}

pub struct Village {
    name: String,
    description: String,
    pub offers: Vec<Offer>,
    pub heat_increasement: i32,
}

impl Village {
    pub fn new() -> Village {
        let mut rng = rand::rng();
        let list_of_names = [
            "Edinborourgh",
            "Whiteridge",
            "Longdale",
            "Harmstead",
            "Wolfden",
            "Erast",
        ];
        let list_of_description = ["
            There once lived a man with no name, he was hated by his own village for not having a name.
            One day, The village have decided to exile him, he pleaded 'Oh people, Oh people, Please let me stay'
            They said 'You do not belong in our village, How so and when you do not have a name'
            The man was exiled.
            ",
            "Established on the Eastern side of a grotto, the metropolis of Tirianae is home to wood elves lead by Lady Alluin.
            This metropolis wasn't built by a grotto by accident, as it has an abundance of minerals, which is of great importance to the people of Tirianae and its success.",
            "The metropolis itself looks gorgeous. With its cypress wood rooftops, silky oak wood walls and aromatic flowers, Tirianae has a enchanting atmosphere.
            The main attraction is the dueling arena, which was built 23 years ago and designed by barbarians."
        ];

        Village {
            name: String::from(list_of_names[rng.random_range(0..list_of_names.len())]),
            description: String::from(
                list_of_description[rng.random_range(0..list_of_description.len())],
            ),
            offers: vec![
                Offer {
                    item: ItemKind::Wood,
                    purchase_offer: 7,
                    sell_offer: 4,
                },
                Offer {
                    item: ItemKind::Food,
                    purchase_offer: 10,
                    sell_offer: 6,
                },
            ],
            heat_increasement: 1,
        }
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn get_description(&self) -> &str {
        &self.description
    }

    // p stands for printed
    pub fn get_poffers(&self) {
        if self.offers.is_empty() {
            println!("The village has no offers.");
            return;
        }

        for o in &self.offers {
            println!(
                "Offered item: {} - Purchase price: {} - Selling price: {}",
                o.item.parse(),
                o.purchase_offer,
                o.sell_offer
            );

            println!(
                "purchase {} x 5 = {} - sell {} x 5 = {}",
                o.item.parse(),
                o.purchase_offer * 5,
                o.item.parse(),
                o.sell_offer * 5
            );
            println!(
                "purchase {} x 10 = {} - sell {} x 10 = {}",
                o.item.parse(),
                o.purchase_offer * 10,
                o.item.parse(),
                o.sell_offer * 10
            );
        }
    }

    pub fn get_offers(&mut self) -> &Vec<Offer> {
        &self.offers
    }

    pub fn find_item(&self, item: &ItemKind) -> Option<&Offer> {
        for o in &self.offers {
            if o.item == *item {
                return Some(&o);
            }
        }
        None
    }
}
