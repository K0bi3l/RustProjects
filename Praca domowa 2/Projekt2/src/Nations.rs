use macroquad::prelude::*;
use serde::{Serialize, Deserialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum NationType {
    Crusaders,
    OttomanEmpire,
}

impl NationType {
    pub fn color(&self) -> Color {
        match self {
            NationType::Crusaders => RED,
            NationType::OttomanEmpire => GREEN,
        }
    }
    
    pub fn name(&self) -> &'static str {
        match self {
            NationType::Crusaders => "Krzyzowcy",
            NationType::OttomanEmpire => "Imperium Osmanskie",
        }
    }
    
    pub fn coat_of_arms_path(&self) -> &'static str {
        match self {
            NationType::Crusaders => "assets/TeutonicOrder.png",
            NationType::OttomanEmpire => "assets/OttomanEmpireCoatOfArms.png",
        }
    }
    
    pub fn building_type(&self) -> crate::models::BuildingType {
        match self {
            NationType::Crusaders => crate::models::BuildingType::Castle,
            NationType::OttomanEmpire => crate::models::BuildingType::Mosque,
        }
    }
    
    pub fn unit_type(&self) -> crate::models::UnitType {
        match self {
            NationType::Crusaders => crate::models::UnitType::Knight,
            NationType::OttomanEmpire => crate::models::UnitType::Arabian,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Nation {
    pub nation_type: NationType,
    pub nation_stats: NationStats,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NationStats {
    pub attack: u32,
    pub health: u32,
    pub speed: u32,
    pub cost: u32,
}

impl NationStats {
    pub fn crusaders() -> Self {
        Self {
            attack: 8,
            health: 50,
            speed: 3,
            cost: 2,
        }
    }
    
    pub fn ottoman_empire() -> Self {
        Self {
            attack: 5,
            health: 30,
            speed: 5,
            cost: 1,
        }
    }
}

impl Nation {
    pub fn new(nation_type: NationType) -> Self {
        match nation_type {
            NationType::Crusaders => Self::crusaders(),
            NationType::OttomanEmpire => Self::ottoman_empire(),
        }
    }
    
    pub fn crusaders() -> Self {
        Self {
            nation_type: NationType::Crusaders,
            nation_stats: NationStats::crusaders(),
        }
    }
    
    pub fn ottoman_empire() -> Self {
        Self {
            nation_type: NationType::OttomanEmpire,
            nation_stats: NationStats::ottoman_empire(),
        }
    }
    
    pub fn all() -> Vec<Nation> {
        vec![Self::crusaders(), Self::ottoman_empire()]
    }
    
    pub fn name(&self) -> &'static str {
        self.nation_type.name()
    }
    
    pub fn color(&self) -> Color {
        self.nation_type.color()
    }
}
