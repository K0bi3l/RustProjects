use macroquad::prelude::*;
use ::rand::{thread_rng, Rng};
use serde::{Serialize, Deserialize};

pub type PlayerId = u32;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum PlayerType {
    Player,
    AI,
}

impl PlayerType {
    pub fn color(&self) -> Color {
        match self {
            PlayerType::Player => PURPLE,
            PlayerType::AI => ORANGE,
        }
    }

    pub fn is_ai(&self) -> bool {
        matches!(self, PlayerType::AI)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum DisplayType {
    Terrain,
    Players,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum BuildingType {
    Castle,
    Mosque,
}

impl BuildingType {
    pub fn name(&self) -> &'static str {
        match self {
            BuildingType::Castle => "Castle",
            BuildingType::Mosque => "Mosque",
        }
    }
    
    pub fn texture_path(&self) -> &'static str {
        match self {
            BuildingType::Castle => "assets/castle.png",
            BuildingType::Mosque => "assets/mosque.png",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum UnitType {
    Knight,
    Arabian,
}

impl UnitType {
    pub fn name(&self) -> &'static str {
        match self {
            UnitType::Knight => "Knight",
            UnitType::Arabian => "Arabian",
        }
    }
    
    pub fn texture_path(&self) -> &'static str {
        match self {
            UnitType::Knight => "assets/knight.png",
            UnitType::Arabian => "assets/arabian.png",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Building {
    pub building_type: BuildingType,
    pub x: u32,
    pub y: u32,
    pub owner: PlayerId,
    pub level: u32,
}

impl Building {
    pub fn new(building_type: BuildingType, x: u32, y: u32, owner: PlayerId) -> Self {
        Self { building_type, x, y, owner, level: 1 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum TerrainType {
    Mountain,
    Forest,
    Water,
    Sand,
    Plain
}

impl TerrainType {
    pub fn random() -> Self {
        let mut rng = thread_rng();
        match rng.gen_range(0..5) {
            0 => TerrainType::Mountain,
            1 => TerrainType::Forest,
            2 => TerrainType::Water,
            3 => TerrainType::Sand,
            _ => TerrainType::Plain,
        }
    }
    
    pub fn color(&self) -> Color {
        match self {
            TerrainType::Mountain => DARKGRAY,
            TerrainType::Forest => DARKGREEN,
            TerrainType::Water => BLUE,
            TerrainType::Sand => GOLD, 
            TerrainType::Plain => GREEN,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Player {
    pub id: PlayerId,
    pub name: String,
    pub player_type: PlayerType,
    pub nation: crate::nations::Nation,
    pub buildings: Vec<Building>,
    pub troops: Vec<crate::troops::Troop>,
    pub gold: u32,
}

impl Player {
    pub fn new(id: PlayerId, name: String, player_type: PlayerType, nation: crate::nations::Nation) -> Self {
        Self {
            id,
            name,
            player_type,
            nation,
            buildings: Vec::new(),
            troops: Vec::new(),
            gold: 100,
        }
    }

    pub fn color(&self) -> Color {
        self.player_type.color()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Troops {
    pub owner: PlayerId,
    pub count: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Province {
    pub terrain: TerrainType,
    pub owner: Option<PlayerId>,    
    pub armies: Vec<Troops>, 
}

impl Province {
    pub fn new(terrain: TerrainType) -> Self {
        Self {
            terrain,
            owner: None,
            armies: Vec::new(),
        }
    }
    
    pub fn get_players_color(&self) -> Color {
        match self.owner {
            Some(_user_id) => PlayerType::Player.color(),
            None => GRAY,
        }
    }
    
    pub fn get_terrain_color(&self) -> Color {
        self.terrain.color()
    }
}
