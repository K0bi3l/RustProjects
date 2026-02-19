use macroquad::prelude::*;
use crate::models::{Building, PlayerId};
use crate::nations::NationType;
use crate::troops::TroopStats;

#[derive(Clone, Debug)]
pub struct CastlePopup {
    pub building: Building,
    pub building_index: usize,
    pub owner_id: PlayerId,
    pub unit_quantity_input: String,
}

impl CastlePopup {
    pub fn new(building: Building, building_index: usize, owner_id: PlayerId) -> Self {
        Self { building, building_index, owner_id, unit_quantity_input: "1".to_string() }
    }
    
    pub fn get_unit_quantity(&self) -> u32 {
        self.unit_quantity_input.parse().unwrap_or_default()
    }
}

#[derive(Clone, Debug)]
pub enum CastlePopupAction { Close, UpgradeCastle, BuyUnits(u32), None }

pub fn render_castle_popup(popup: &mut CastlePopup, player_gold: u32, nation_type: NationType) -> CastlePopupAction {
    let (screen_w, screen_h) = (screen_width(), screen_height());
    let (popup_w, popup_h) = (400.0, 300.0);
    let (popup_x, popup_y) = ((screen_w - popup_w) / 2.0, (screen_h - popup_h) / 2.0);
    
    draw_popup_background(popup_x, popup_y, popup_w, popup_h, screen_w, screen_h);
    draw_popup_title(popup, popup_x, popup_y);
    
    if draw_close_button(popup_x + popup_w - 30.0, popup_y + 10.0) { return CastlePopupAction::Close; }
    
    if let Some(action) = draw_upgrade_section(popup, popup_x, popup_y, player_gold) { return action; }
    if let Some(action) = draw_unit_section(popup, popup_x, popup_y, player_gold, nation_type) { return action; }
    draw_gold_info(popup_x, popup_y, player_gold);
    
    CastlePopupAction::None
}

fn draw_popup_background(popup_x: f32, popup_y: f32, popup_w: f32, popup_h: f32, screen_w: f32, screen_h: f32) {
    draw_rectangle(0.0, 0.0, screen_w, screen_h, Color::new(0.0, 0.0, 0.0, 0.5));
    draw_rectangle(popup_x, popup_y, popup_w, popup_h, DARKGRAY);
    draw_rectangle_lines(popup_x, popup_y, popup_w, popup_h, 3.0, WHITE);
}

fn draw_popup_title(popup: &CastlePopup, popup_x: f32, popup_y: f32) {
    draw_text(&format!("Zamek (Poziom {})", popup.building.level), popup_x + 20.0, popup_y + 30.0, 24.0, WHITE);
}

fn draw_close_button(x: f32, y: f32) -> bool {
    draw_button("X", x, y, 20.0, 20.0, true)
}

fn draw_upgrade_section(popup: &CastlePopup, popup_x: f32, popup_y: f32, player_gold: u32) -> Option<CastlePopupAction> {
    draw_text("--- Ulepszenie ---", popup_x + 20.0, popup_y + 70.0, 18.0, YELLOW);
    
    let upgrade_cost = get_upgrade_cost(popup.building.level);
    let can_upgrade = popup.building.level < 3 && player_gold >= upgrade_cost;
    
    if popup.building.level >= 3 {
        draw_text("Maksymalny poziom!", popup_x + 20.0, popup_y + 95.0, 16.0, GRAY);
    } else {
        draw_text(&format!("Koszt: {} zlota", upgrade_cost), popup_x + 20.0, popup_y + 95.0, 16.0, WHITE);
        if draw_button("Ulepsz", popup_x + 200.0, popup_y + 80.0, 80.0, 25.0, can_upgrade) {
            return Some(CastlePopupAction::UpgradeCastle);
        }
    }
    None
}

fn draw_unit_section(popup: &mut CastlePopup, popup_x: f32, popup_y: f32, player_gold: u32, nation_type: NationType) -> Option<CastlePopupAction> {
    draw_text("--- Kup jednostki ---", popup_x + 20.0, popup_y + 140.0, 18.0, YELLOW);
    
    let unit_stats = TroopStats::for_nation(nation_type);
    let unit_cost = unit_stats.cost;
    let unit_name = get_unit_name(nation_type);
    
    draw_text(&format!("{}: {} zlota/szt", unit_name, unit_cost), popup_x + 20.0, popup_y + 165.0, 16.0, WHITE);
    draw_quantity_input(popup, popup_x, popup_y);
    
    let quantity = popup.get_unit_quantity();
    let total_cost = quantity * unit_cost;
    let can_buy = quantity > 0 && player_gold >= total_cost;
    
    draw_text(&format!("Razem: {} zlota", total_cost), popup_x + 150.0, popup_y + 195.0, 16.0, if can_buy { GREEN } else { RED });
    
    if draw_button("Kup", popup_x + 280.0, popup_y + 180.0, 80.0, 25.0, can_buy) {
        return Some(CastlePopupAction::BuyUnits(quantity));
    }
    
    draw_level_preview(popup, popup_x, popup_y, nation_type, unit_stats);
    None
}

fn get_unit_name(nation_type: NationType) -> &'static str {
    match nation_type { NationType::Crusaders => "Rycerz", NationType::OttomanEmpire => "Arab" }
}

fn draw_quantity_input(popup: &mut CastlePopup, popup_x: f32, popup_y: f32) {
    draw_text("Ilosc:", popup_x + 20.0, popup_y + 195.0, 16.0, WHITE);
    
    let (input_x, input_y) = (popup_x + 80.0, popup_y + 180.0);
    draw_rectangle(input_x, input_y, 60.0, 22.0, WHITE);
    draw_text(&popup.unit_quantity_input, input_x + 5.0, input_y + 17.0, 16.0, BLACK);
    
    handle_quantity_input(&mut popup.unit_quantity_input);
}

fn draw_level_preview(popup: &CastlePopup, popup_x: f32, popup_y: f32, nation_type: NationType, mut stats: TroopStats) {
    draw_text(&format!("Jednostki beda na poziomie {}", popup.building.level), popup_x + 20.0, popup_y + 230.0, 14.0, LIGHTGRAY);
    
    for _ in 1..popup.building.level { stats.apply_upgrade(nation_type); }
    
    draw_text(&format!("Atak: {} | Zdrowie: {} | Szybkosc: {}", stats.attack, stats.health, stats.speed), popup_x + 20.0, popup_y + 250.0, 14.0, LIGHTGRAY);
}

fn draw_gold_info(popup_x: f32, popup_y: f32, player_gold: u32) {
    draw_text(&format!("Twoje zloto: {}", player_gold), popup_x + 20.0, popup_y + 280.0, 16.0, GOLD);
}

fn handle_quantity_input(input: &mut String) {
    if let Some(c) = get_char_pressed() && c.is_ascii_digit() && input.len() < 4 {
        input.push(c);
    }
    if is_key_pressed(KeyCode::Backspace) && !input.is_empty() { input.pop(); }
}

fn draw_button(text: &str, x: f32, y: f32, w: f32, h: f32, enabled: bool) -> bool {
    let mouse = mouse_position();
    let hovered = mouse.0 >= x && mouse.0 <= x + w && mouse.1 >= y && mouse.1 <= y + h;
    
    let bg_color = if !enabled { DARKGRAY } else if hovered { BLUE } else { Color::new(0.3, 0.3, 0.5, 1.0) };
    
    draw_rectangle(x, y, w, h, bg_color);
    draw_rectangle_lines(x, y, w, h, 1.0, WHITE);
    draw_text(text, x + (w - text.len() as f32 * 7.0) / 2.0, y + h / 2.0 + 5.0, 14.0, if enabled { WHITE } else { GRAY });
    
    enabled && hovered && is_mouse_button_pressed(MouseButton::Left)
}

fn get_upgrade_cost(current_level: u32) -> u32 {
    match current_level { 1 => 80, 2 => 150, _ => 999999 }
}

pub fn castle_upgrade_cost(current_level: u32) -> u32 { get_upgrade_cost(current_level) }
