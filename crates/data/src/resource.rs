//! Resource types and amounts.

use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Resource {
    Food,
    Wood,
    Stone,
    Gold,
    Iron,
}

impl Resource {
    pub const ALL: [Self; 5] = [Self::Food, Self::Wood, Self::Stone, Self::Gold, Self::Iron];

    /// The lowercase name, as in the game data ("food").
    pub fn name(self) -> &'static str {
        match self {
            Self::Food => "food",
            Self::Wood => "wood",
            Self::Stone => "stone",
            Self::Gold => "gold",
            Self::Iron => "iron",
        }
    }
}

/// An amount of every resource: a price, or a player's stockpile.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Cost {
    pub food: u32,
    pub wood: u32,
    pub stone: u32,
    pub gold: u32,
    pub iron: u32,
}

impl Cost {
    fn slot(&mut self, r: Resource) -> &mut u32 {
        match r {
            Resource::Food => &mut self.food,
            Resource::Wood => &mut self.wood,
            Resource::Stone => &mut self.stone,
            Resource::Gold => &mut self.gold,
            Resource::Iron => &mut self.iron,
        }
    }

    pub fn get(&self, r: Resource) -> u32 {
        let mut copy = *self;
        *copy.slot(r)
    }

    pub fn add(&mut self, r: Resource, amount: u32) {
        *self.slot(r) += amount;
    }

    pub fn covers(&self, price: &Cost) -> bool {
        Resource::ALL.into_iter().all(|r| self.get(r) >= price.get(r))
    }

    /// Pays `price` if affordable; returns whether it was paid.
    pub fn pay(&mut self, price: &Cost) -> bool {
        let ok = self.covers(price);
        if ok {
            for r in Resource::ALL {
                *self.slot(r) -= price.get(r);
            }
        }
        ok
    }
}

#[cfg(test)]
#[path = "../../../tests/crates/data/src/resource.rs"]
mod tests;
