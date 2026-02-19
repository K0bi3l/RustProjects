use macroquad::prelude::*;
use serde::{Serialize, Deserialize};
use std::fs;
use anyhow::Result;

use crate::models::{DisplayType, TerrainType, Province, PlayerType, Player, Building};
use crate::nations::{Nation, NationType};
use crate::movement::ReachableTile;

const SAVE_FILE: &str = "game_save.json";

#[derive(Serialize, Deserialize)]
pub struct GameState {
    pub map_width: u32,
    pub map_height: u32,
    provinces: Vec<Province>,
    pub current_turn: u32,
    player_turn: u32,
    pub display_type: DisplayType,
    pub players: Vec<Player>,
    
    #[serde(skip)]
    pub selected_troop: Option<(usize, usize)>,
    #[serde(skip)]
    pub reachable_tiles: Vec<ReachableTile>,
    #[serde(default)]
    pub is_at_war: bool,
    #[serde(default)]
    pub winner: Option<usize>,
}

impl GameState {
    pub fn new(width: u32, height: u32, player_name: String, nation: Nation) -> Self {
        let provinces = generate_map(width, height);
        let valid_tiles = collect_valid_tiles(&provinces, width, height);
        
        let (player, start_x, start_y) = create_player(player_name, nation.clone(), &valid_tiles, &provinces, width);
        let ai_player = create_ai_player(&nation, &valid_tiles, start_x, start_y, &provinces, width, height);
        
        Self {
            map_width: width,
            map_height: height,
            provinces: finalize_provinces(provinces, start_x, start_y, &ai_player, width),
            current_turn: 1,
            player_turn: 0,
            display_type: DisplayType::Terrain,
            players: vec![player, ai_player],
            selected_troop: None,
            reachable_tiles: Vec::new(),
            is_at_war: false,
            winner: None,
        }
    }

    pub fn get_province(&self, x: u32, y: u32) -> Option<&Province> {
        if x < self.map_width && y < self.map_height {
            self.provinces.get((y * self.map_width + x) as usize)
        } else {
            None
        }
    }
    
    pub fn toggle_display_type(&mut self) {
        self.display_type = match self.display_type {
            DisplayType::Terrain => DisplayType::Players,
            DisplayType::Players => DisplayType::Terrain,
        };
    }
    
    pub fn get_player_color(&self) -> Color {
        match self.players.first() {
            Some(p) => p.color(),
            None => GRAY,
        }
    }
    
    pub fn save(&self) -> Result<()> {
        let json = serde_json::to_string_pretty(self)?;
        fs::write(SAVE_FILE, json)?;
        Ok(())
    }
    
    pub fn load() -> Result<Self> {
        let json = fs::read_to_string(SAVE_FILE)?;
        let game_state = serde_json::from_str(&json)?;
        Ok(game_state)
    }
    
    pub fn save_exists() -> bool {
        std::path::Path::new(SAVE_FILE).exists()
    }
    
    pub fn set_province_owner(&mut self, x: u32, y: u32, owner_id: crate::models::PlayerId) {
        if x < self.map_width && y < self.map_height {
            let index = (y * self.map_width + x) as usize;
            if let Some(province) = self.provinces.get_mut(index) {
                province.owner = Some(owner_id);
            }
        }
    }
    
    pub fn get_current_player_index(&self) -> usize {
        self.player_turn as usize
    }
    
    pub fn advance_turn(&mut self) -> bool {
        self.player_turn += 1;
        if self.player_turn as usize >= self.players.len() {
            self.player_turn = 0;
            self.current_turn += 1;
            self.process_economy();
            true
        } else {
            false
        }
    }
    
    fn process_economy(&mut self) {        
        for player in &mut self.players {
            for troop in &mut player.troops { troop.new_turn(); }
        }
        
        let is_war = self.is_at_war;
        for player in &mut self.players {
            apply_economy(player, is_war);
        }
    }

    pub fn check_winner(&mut self) -> Option<usize> {
        let (p0_has_land, p1_has_land) = check_land_ownership(&self.provinces, &self.players);
        
        if p0_has_land && !p1_has_land {
            self.winner = Some(0);
            Some(0)
        } else if !p0_has_land && p1_has_land {
            self.winner = Some(1);
            Some(1)
        } else {
            self.winner = None;
            None
        }
    }
}

fn generate_map(width: u32, height: u32) -> Vec<Province> {
    loop {
        let mut provinces = Vec::new();
        let mut water_count = 0;
        for _ in 0..width * height {
            let terrain = TerrainType::random();
            if matches!(terrain, TerrainType::Water) { water_count += 1; }
            provinces.push(Province::new(terrain));
        }
        if water_count <= 10 { return provinces; }
    }
}

fn collect_valid_tiles(provinces: &[Province], width: u32, height: u32) -> Vec<(u32, u32)> {
    let mut valid = Vec::new();
    for y in 0..height {
        for x in 0..width {
            let idx = (y * width + x) as usize;
            if !matches!(provinces[idx].terrain, TerrainType::Water) {
                valid.push((x, y));
            }
        }
    }
    valid
}

fn create_player(name: String, nation: Nation, valid_tiles: &[(u32, u32)], _provinces: &[Province], _width: u32) -> (Player, u32, u32) {
    use ::rand::seq::SliceRandom;
    let mut rng = ::rand::thread_rng();
    
    let player_pos = valid_tiles.choose(&mut rng).copied();
    let (start_x, start_y) = player_pos.unwrap_or_default();
    
    let mut player = Player::new(0, name, PlayerType::Player, nation.clone());
    
    let building_type = if matches!(nation.nation_type, NationType::OttomanEmpire) {
        crate::models::BuildingType::Mosque
    } else {
        crate::models::BuildingType::Castle
    };
    
    player.buildings.push(Building::new(building_type, start_x, start_y, 0));
    (player, start_x, start_y)
}

fn create_ai_player(player_nation: &Nation, valid_tiles: &[(u32, u32)], start_x: u32, start_y: u32, _provinces: &[Province], width: u32, height: u32) -> Player {
    let ai_nation = if matches!(player_nation.nation_type, NationType::Crusaders) {
        Nation::new(NationType::OttomanEmpire)
    } else {
        Nation::new(NationType::Crusaders)
    };
    
    let mut ai_player = Player::new(1, "AI Opponent".to_string(), PlayerType::AI, ai_nation.clone());
    
    let ai_pos = valid_tiles.iter()
        .max_by_key(|(x, y)| {
            let dx = *x as i32 - start_x as i32;
            let dy = *y as i32 - start_y as i32;
            dx*dx + dy*dy
        })
        .copied();
        
    let (ai_x, ai_y) = match ai_pos {
        Some(pos) => pos,
        None => (width - 1, height - 1),
    };

    let ai_building_type = if matches!(ai_nation.nation_type, NationType::OttomanEmpire) {
        crate::models::BuildingType::Mosque
    } else {
        crate::models::BuildingType::Castle
    };

    ai_player.buildings.push(Building::new(ai_building_type, ai_x, ai_y, 1));
    ai_player
}

fn finalize_provinces(mut provinces: Vec<Province>, start_x: u32, start_y: u32, ai_player: &Player, width: u32) -> Vec<Province> {
    if let Some(p) = provinces.get_mut((start_y * width + start_x) as usize) {
        p.owner = Some(0);
    }
    
    if let Some(ai_building) = ai_player.buildings.first() {
        let ai_idx = (ai_building.y * width + ai_building.x) as usize;
        if let Some(p) = provinces.get_mut(ai_idx) {
            p.owner = Some(1);
        }
    }
    
    provinces
}

fn apply_economy(player: &mut Player, is_war: bool) {
    let buildings_count = player.buildings.iter()
        .filter(|b| matches!(b.building_type, crate::models::BuildingType::Castle | crate::models::BuildingType::Mosque))
        .count() as u32; 
    let income = buildings_count * 50;
    
    let upkeep = if is_war {
        let total_units: u32 = player.troops.iter().map(|t| t.quantity).sum();
        (total_units as f32 * 0.1).floor() as u32
    } else { 0 };
    
    let net_income = income as i32 - upkeep as i32;
    let new_gold = player.gold as i32 + net_income;
    player.gold = new_gold.max(0) as u32;
}

fn check_land_ownership(provinces: &[Province], players: &[Player]) -> (bool, bool) {
    let mut p0_has_land = false;
    let mut p1_has_land = false;
    
    let p0_id = players.first().map(|p| p.id);
    let p1_id = players.get(1).map(|p| p.id);
    
    for p in provinces {
        if let Some(owner) = p.owner {
            if p0_id == Some(owner) { p0_has_land = true; }
            if p1_id == Some(owner) { p1_has_land = true; }
        }
    }
    
    (p0_has_land, p1_has_land)
}