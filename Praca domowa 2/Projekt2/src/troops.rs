use serde::{Serialize, Deserialize};
use crate::nations::NationType;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Troop {
    pub nation_type: NationType,
    pub level: u32,
    pub stats: TroopStats,
    pub quantity: u32,
    pub x: u32,
    pub y: u32,
    pub remaining_move: u32
}

impl Troop {
    pub fn new(nation_type: NationType, quantity: u32, castle_level: u32, x: u32, y: u32) -> Self {
        let mut stats = TroopStats::for_nation(nation_type);
        let level = castle_level;
        
        for _ in 1..castle_level {
            stats.apply_upgrade(nation_type);
        }
        
        Self {
            nation_type,
            stats,
            quantity,
            level,
            x,
            y,
            remaining_move: stats.speed,
        }
    }

    pub fn upgrade(&mut self) {
        if self.level >= 3 { return; }
        self.stats.apply_upgrade(self.nation_type);
        self.level += 1;
    }
    
    pub fn new_turn(&mut self) {
        self.remaining_move = self.stats.speed;
    }
    
    pub fn move_to(&mut self, _x: u32, _y: u32) {
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct TroopStats {
    pub attack: u32,
    pub health: u32,
    pub speed: u32,
    pub cost: u32,
}

impl TroopStats {
    pub fn for_nation(nation_type: NationType) -> Self {
        match nation_type {
            NationType::Crusaders => Self::crusaders(),
            NationType::OttomanEmpire => Self::ottoman_empire(),
        }
    }
    
    pub fn apply_upgrade(&mut self, nation_type: NationType) {
        match nation_type {
            NationType::Crusaders => {
                self.attack += 3;
                self.health += 8;
            }
            NationType::OttomanEmpire => {
                self.attack += 2;
                self.health += 6;
                self.speed += 1;
            }
        }
    }
    
    fn crusaders() -> Self {
        Self {
            attack: 8,
            health: 50,
            speed: 3,
            cost: 2,
        }
    }
    
    fn ottoman_empire() -> Self {
        Self {
            attack: 5,
            health: 30,
            speed: 5,
            cost: 1,
        }
    }
}
