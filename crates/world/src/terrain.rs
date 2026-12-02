/// Surface type of one tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Terrain {
    Water,
    Grass,
    Dirt,
    Rock,
}

impl Terrain {
    /// Whether ground units may stand on this terrain.
    pub const fn walkable(self) -> bool {
        matches!(self, Self::Grass | Self::Dirt)
    }
}
