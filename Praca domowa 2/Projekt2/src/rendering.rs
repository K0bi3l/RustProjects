use macroquad::prelude::*;
use macroquad::audio::{play_sound, PlaySoundParams, Sound};
use crate::game_state::GameState;
use crate::models::DisplayType;
use crate::nations::{Nation, NationType};

#[derive(Clone, Copy)]
pub enum MenuAction { NewGame, LoadGame, Exit }

#[derive(Clone)]
pub enum GameAction {
    None, Save, SaveAndExit, ToggleDisplay, NextTurn,
    OpenBuildingPopup(usize), SelectTroop(usize, usize), MoveTroop(u32, u32),
    DeselectTroop, DeclareWar, ProposePeace, ReturnToMenu,
}

#[derive(Clone)]
pub enum SetupAction { StartGame(String, Nation), Back, None }

pub struct NewGameSetup {
    pub player_name: String,
    pub selected_nation: Option<NationType>,
}

impl NewGameSetup {
    pub fn new() -> Self { Self { player_name: String::new(), selected_nation: None } }
}

impl Default for NewGameSetup {
    fn default() -> Self { Self::new() }
}

pub fn render_setup(setup: &mut NewGameSetup, click_sound: Option<&Sound>) -> SetupAction {
    clear_background(DARKGRAY);
    let screen_w = screen_width();
    let screen_h = screen_height();
    
    draw_setup_title(screen_w);
    handle_name_input(setup);
    draw_nations_selection(setup, click_sound);
    
    let can_start = !setup.player_name.is_empty() && setup.selected_nation.is_some();
    let start_clicked = draw_start_button(screen_h, can_start);
    let back_clicked = draw_back_button(screen_h);

    if start_clicked || back_clicked { play_click(click_sound); }
    
    if start_clicked && can_start && let Some(nation_type) = setup.selected_nation {
        let nation = create_nation_from_type(nation_type);
        return SetupAction::StartGame(setup.player_name.clone(), nation);
    }
    
    if back_clicked { return SetupAction::Back; }
    SetupAction::None
}

fn create_nation_from_type(nation_type: NationType) -> Nation {
    match nation_type {
        NationType::Crusaders => Nation::crusaders(),
        NationType::OttomanEmpire => Nation::ottoman_empire(),
    }
}

fn draw_setup_title(screen_w: f32) {
    let title = "NOWA GRA";
    let title_size = 50.0;
    let title_width = title.len() as f32 * title_size * 0.5;
    draw_text(title, (screen_w - title_width) / 2.0, 60.0, title_size, WHITE);
}

fn handle_name_input(setup: &mut NewGameSetup) {
    draw_text("Nazwa gracza:", 50.0, 120.0, 25.0, WHITE);
    
    draw_rectangle(50.0, 140.0, 300.0, 40.0, WHITE);
    draw_rectangle_lines(50.0, 140.0, 300.0, 40.0, 2.0, BLACK);
    draw_text(&setup.player_name, 60.0, 168.0, 25.0, BLACK);
    
    if let Some(c) = get_char_pressed() && (c.is_alphanumeric() || c == ' ') && setup.player_name.len() < 20 {
        setup.player_name.push(c);
    }
    if is_key_pressed(KeyCode::Backspace) && !setup.player_name.is_empty() {
        setup.player_name.pop();
    }
}

fn draw_nations_selection(setup: &mut NewGameSetup, click_sound: Option<&Sound>) {
    draw_text("Wybierz nacje:", 50.0, 220.0, 25.0, WHITE);
    for (i, nation) in Nation::all().iter().enumerate() {
        draw_nation_button(setup, nation, i, click_sound);
    }
}

fn draw_nation_button(setup: &mut NewGameSetup, nation: &Nation, index: usize, click_sound: Option<&Sound>) {
    let btn_y = 250.0 + (index as f32) * 80.0;
    let is_selected = setup.selected_nation == Some(nation.nation_type);
    let mouse_pos = mouse_position();
    let is_hovered = mouse_pos.0 >= 50.0 && mouse_pos.0 <= 250.0 && mouse_pos.1 >= btn_y && mouse_pos.1 <= btn_y + 60.0;
    
    let bg_color = get_nation_button_color(nation, is_selected, is_hovered);
    
    draw_rectangle(50.0, btn_y, 200.0, 60.0, bg_color);
    draw_rectangle_lines(50.0, btn_y, 200.0, 60.0, 3.0, if is_selected { WHITE } else { DARKGRAY });
    draw_text(nation.name(), 60.0, btn_y + 38.0, 22.0, if is_selected { WHITE } else { BLACK });
    
    if is_hovered && is_mouse_button_pressed(MouseButton::Left) {
        setup.selected_nation = Some(nation.nation_type);
        play_click(click_sound);
    }
}

fn get_nation_button_color(nation: &Nation, is_selected: bool, is_hovered: bool) -> Color {
    if is_selected { nation.color() }
    else if is_hovered { let c = nation.color(); Color::new(c.r * 0.7, c.g * 0.7, c.b * 0.7, 1.0) }
    else { GRAY }
}

fn draw_start_button(screen_h: f32, can_start: bool) -> bool {
    let start_btn_y = screen_h - 120.0;
    let mouse_pos = mouse_position();
    let is_hovered = can_start && mouse_pos.0 >= 50.0 && mouse_pos.0 <= 250.0 && mouse_pos.1 >= start_btn_y && mouse_pos.1 <= start_btn_y + 50.0;
    
    let bg = if !can_start { Color::new(0.3, 0.3, 0.3, 0.5) } else if is_hovered { DARKGREEN } else { GREEN };
    
    draw_rectangle(50.0, start_btn_y, 200.0, 50.0, bg);
    draw_rectangle_lines(50.0, start_btn_y, 200.0, 50.0, 2.0, if can_start { WHITE } else { GRAY });
    draw_text("Rozpocznij", 80.0, start_btn_y + 35.0, 25.0, if can_start { WHITE } else { DARKGRAY });
    
    is_hovered && is_mouse_button_pressed(MouseButton::Left)
}

fn draw_back_button(screen_h: f32) -> bool {
    let back_btn_y = screen_h - 60.0;
    let mouse_pos = mouse_position();
    let is_hovered = mouse_pos.0 >= 50.0 && mouse_pos.0 <= 200.0 && mouse_pos.1 >= back_btn_y && mouse_pos.1 <= back_btn_y + 40.0;
    
    draw_rectangle(50.0, back_btn_y, 150.0, 40.0, if is_hovered { MAROON } else { RED });
    draw_rectangle_lines(50.0, back_btn_y, 150.0, 40.0, 2.0, WHITE);
    draw_text("Powrot", 80.0, back_btn_y + 28.0, 22.0, WHITE);
    
    is_hovered && is_mouse_button_pressed(MouseButton::Left)
}

pub fn render_menu(click_sound: Option<&Sound>) -> Option<MenuAction> {
    clear_background(DARKGRAY);
    let screen_w = screen_width();
    let screen_h = screen_height();
    
    draw_menu_title(screen_w, screen_h);
    let (new_game, load_game, exit) = draw_menu_buttons(screen_w, screen_h);
    if new_game || load_game || exit { play_click(click_sound); }
    
    if new_game { Some(MenuAction::NewGame) }
    else if load_game { Some(MenuAction::LoadGame) }
    else if exit { Some(MenuAction::Exit) }
    else { None }
}

fn draw_menu_title(screen_w: f32, screen_h: f32) {
    let title = "WIELKA STRATEGIA";
    let title_width = title.len() as f32 * 30.0;
    draw_text(title, (screen_w - title_width) / 2.0, screen_h * 0.3, 60.0, WHITE);
}

fn draw_menu_buttons(screen_w: f32, screen_h: f32) -> (bool, bool, bool) {
    let btn_x = (screen_w - 200.0) / 2.0;
    
    let new_game = draw_menu_button("Nowa Gra", btn_x, screen_h * 0.5, 200.0, 50.0);
    let save_exists = GameState::save_exists();
    let load_game = draw_menu_button_conditional("Wczytaj gre", btn_x, screen_h * 0.5 + 70.0, 200.0, 50.0, save_exists) && save_exists;
    let exit = draw_exit_button(btn_x, screen_h * 0.5 + 140.0, 200.0, 50.0);
    
    (new_game, load_game, exit)
}

fn draw_exit_button(x: f32, y: f32, width: f32, height: f32) -> bool {
    let mouse_pos = mouse_position();
    let is_hovered = mouse_pos.0 >= x && mouse_pos.0 <= x + width && mouse_pos.1 >= y && mouse_pos.1 <= y + height;
    
    draw_rectangle(x, y, width, height, if is_hovered { MAROON } else { RED });
    draw_rectangle_lines(x, y, width, height, 2.0, WHITE);
    draw_text("Wyjdz", x + 60.0, y + 35.0, 25.0, WHITE);
    
    is_hovered && is_mouse_button_pressed(MouseButton::Left)
}

fn draw_menu_button(text: &str, x: f32, y: f32, width: f32, height: f32) -> bool {
    draw_menu_button_conditional(text, x, y, width, height, true)
}

fn draw_menu_button_conditional(text: &str, x: f32, y: f32, width: f32, height: f32, enabled: bool) -> bool {
    let mouse_pos = mouse_position();
    let is_hovered = enabled && mouse_pos.0 >= x && mouse_pos.0 <= x + width && mouse_pos.1 >= y && mouse_pos.1 <= y + height;
    
    let bg_color = if !enabled { Color::new(0.2, 0.2, 0.2, 0.5) } else if is_hovered { LIGHTGRAY } else { GRAY };
    let text_color = if enabled { BLACK } else { Color::new(0.4, 0.4, 0.4, 1.0) };
    let border_color = if enabled { WHITE } else { Color::new(0.4, 0.4, 0.4, 1.0) };
    
    draw_rectangle(x, y, width, height, bg_color);
    draw_rectangle_lines(x, y, width, height, 2.0, border_color);
    draw_text(text, x + 20.0, y + 35.0, 25.0, text_color);
    
    is_hovered && is_mouse_button_pressed(MouseButton::Left)
}

pub fn render(game_state: &GameState, coat_of_arms: Option<&Texture2D>, castle_texture: Option<&Texture2D>, mosque_texture: Option<&Texture2D>, knight_texture: Option<&Texture2D>, arabian_texture: Option<&Texture2D>) -> GameAction {
    clear_background(WHITE);
    let (screen_w, screen_h) = (screen_width(), screen_height());
    let (map_w, map_h) = (screen_w * 0.75, screen_h);
    
    if let Some(action) = handle_input(game_state, map_w, map_h) { return action; }

    draw_map(game_state, map_w, map_h, castle_texture, mosque_texture, knight_texture, arabian_texture);
    let action = draw_panel(game_state, screen_w, screen_h, map_w, coat_of_arms);
    
    if let Some(winner_id) = game_state.winner {
        return draw_winner_overlay(winner_id, screen_w, screen_h);
    }
    
    action
}

fn handle_input(game_state: &GameState, map_w: f32, map_h: f32) -> Option<GameAction> {
    if let Some(idx) = check_building_click(game_state, map_w, map_h) { return Some(GameAction::OpenBuildingPopup(idx)); }
    
    if game_state.selected_troop.is_none() && let Some((p, t)) = check_troop_click(game_state, map_w, map_h) {
        return Some(GameAction::SelectTroop(p, t));
    }
    
    if game_state.selected_troop.is_some() && is_mouse_button_pressed(MouseButton::Left) && let Some(action) = handle_move_click(game_state, map_w, map_h) {
        return Some(action);
    }
    
    None
}

fn handle_move_click(game_state: &GameState, map_w: f32, map_h: f32) -> Option<GameAction> {
    let (mouse_x, mouse_y) = mouse_position();
    if mouse_x >= map_w || mouse_y >= map_h { return None; }
    
    let tile_size = (map_w / game_state.map_width as f32).min(map_h / game_state.map_height as f32);
    let (target_x, target_y) = ((mouse_x / tile_size) as u32, (mouse_y / tile_size) as u32);
    
    if game_state.reachable_tiles.iter().any(|t| t.x == target_x && t.y == target_y) {
        Some(GameAction::MoveTroop(target_x, target_y))
    } else {
        Some(GameAction::DeselectTroop)
    }
}

fn draw_winner_overlay(winner_id: usize, screen_w: f32, screen_h: f32) -> GameAction {
    draw_rectangle(0.0, 0.0, screen_w, screen_h, Color::new(0.0, 0.0, 0.0, 0.7));
    
    let (text, color) = if winner_id == 0 { ("ZWYCIESTWO!", GREEN) } else { ("PORAZKA...", RED) };
    let text_dims = measure_text(text, None, 80, 1.0);
    draw_text(text, (screen_w - text_dims.width) / 2.0, screen_h * 0.4, 80.0, color);
    
    let (btn_x, btn_y) = ((screen_w - 200.0) / 2.0, screen_h * 0.6);
    if draw_menu_button("Menu Glowne", btn_x, btn_y, 200.0, 60.0) { return GameAction::ReturnToMenu; }
    
    GameAction::None
}

fn draw_map(game_state: &GameState, map_w: f32, map_h: f32, castle_tex: Option<&Texture2D>, mosque_tex: Option<&Texture2D>, knight_tex: Option<&Texture2D>, arabian_tex: Option<&Texture2D>) {
    let tile_size = (map_w / game_state.map_width as f32).min(map_h / game_state.map_height as f32);
    draw_rectangle(0.0, 0.0, map_w, map_h, BLACK);
    
    draw_tiles(game_state, tile_size);
    draw_buildings(game_state, tile_size, castle_tex, mosque_tex);
    draw_troops(game_state, tile_size, knight_tex, arabian_tex);
}

fn draw_tiles(game_state: &GameState, tile_size: f32) {
    for y in 0..game_state.map_height {
        for x in 0..game_state.map_width {
            if let Some(province) = game_state.get_province(x, y) {
                let (dx, dy) = (x as f32 * tile_size, y as f32 * tile_size);
                let tile_color = get_tile_color(game_state, province);
                draw_rectangle(dx, dy, tile_size, tile_size, tile_color);
                draw_rectangle_lines(dx, dy, tile_size, tile_size, 1.0, Color::new(0.0, 0.0, 0.0, 0.5));
                draw_reachable_highlight(game_state, x, y, dx, dy, tile_size);
            }
        }
    }
}

fn get_tile_color(game_state: &GameState, province: &crate::models::Province) -> Color {
    match game_state.display_type {
        DisplayType::Terrain => province.get_terrain_color(),
        DisplayType::Players => match province.owner {
            Some(owner_id) => {
                match game_state.players.iter().find(|p| p.id == owner_id) {
                    Some(p) => p.player_type.color(),
                    None => GRAY,
                }
            }
            None => GRAY,
        }
    }
}

fn draw_reachable_highlight(game_state: &GameState, x: u32, y: u32, dx: f32, dy: f32, tile_size: f32) {
    if let Some(tile) = game_state.reachable_tiles.iter().find(|t| t.x == x && t.y == y) {
        let color = if tile.is_enemy_territory { Color::new(1.0, 0.5, 0.0, 0.4) } else { Color::new(0.0, 1.0, 0.0, 0.4) };
        draw_rectangle(dx, dy, tile_size, tile_size, color);
    }
}

fn draw_buildings(game_state: &GameState, tile_size: f32, castle_tex: Option<&Texture2D>, mosque_tex: Option<&Texture2D>) {
    for player in &game_state.players {
        for building in &player.buildings {
            let (dx, dy) = (building.x as f32 * tile_size, building.y as f32 * tile_size);
            let texture = match building.building_type {
                crate::models::BuildingType::Castle => castle_tex,
                crate::models::BuildingType::Mosque => mosque_tex,
            };
            
            if let Some(tex) = texture {
                draw_texture_ex(tex, dx, dy, WHITE, DrawTextureParams { dest_size: Some(vec2(tile_size, tile_size)), ..Default::default() });
            } else {
                draw_building_fallback(dx, dy, tile_size, player.nation.color(), building.building_type);
            }
        }
    }
}

fn draw_building_fallback(dx: f32, dy: f32, tile_size: f32, color: Color, building_type: crate::models::BuildingType) {
    let size = tile_size * 0.8;
    let offset = (tile_size - size) / 2.0;
    draw_rectangle(dx + offset, dy + offset, size, size, color);
    draw_rectangle_lines(dx + offset, dy + offset, size, size, 2.0, WHITE);
    let initial = match building_type { crate::models::BuildingType::Castle => "C", crate::models::BuildingType::Mosque => "M" };
    draw_text(initial, dx + offset + 5.0, dy + offset + size - 5.0, 20.0, WHITE);
}

fn draw_troops(game_state: &GameState, tile_size: f32, knight_tex: Option<&Texture2D>, arabian_tex: Option<&Texture2D>) {
    for (p_idx, player) in game_state.players.iter().enumerate() {
        for (t_idx, troop) in player.troops.iter().enumerate() {
            let (dx, dy) = (troop.x as f32 * tile_size, troop.y as f32 * tile_size);
            let texture = match troop.nation_type { crate::nations::NationType::Crusaders => knight_tex, crate::nations::NationType::OttomanEmpire => arabian_tex };
            
            let (troop_size, offset_x, offset_y) = (tile_size * 0.5, tile_size * 0.4, tile_size * 0.4);
            
            if game_state.selected_troop == Some((p_idx, t_idx)) {
                draw_rectangle_lines(dx, dy, tile_size, tile_size, 3.0, YELLOW);
            }
            
            if let Some(tex) = texture {
                draw_texture_ex(tex, dx + offset_x, dy + offset_y, WHITE, DrawTextureParams { dest_size: Some(vec2(troop_size, troop_size)), ..Default::default() });
            } else {
                draw_circle(dx + offset_x + troop_size / 2.0, dy + offset_y + troop_size / 2.0, troop_size * 0.4, troop.nation_type.color());
            }
            
            draw_text(&troop.quantity.to_string(), dx + offset_x + 5.0, dy + offset_y + troop_size - 2.0, 16.0, WHITE);
        }
    }
}

fn draw_panel(game_state: &GameState, screen_w: f32, screen_h: f32, map_w: f32, coat_of_arms: Option<&Texture2D>) -> GameAction {
    draw_line(map_w, 0.0, map_w, screen_h, 3.0, GRAY);
    let ui_x = map_w + 20.0;
    let btn_w = screen_w * 0.25 - 40.0;
    
    draw_player_info(game_state, ui_x, coat_of_arms);
    
    if draw_toggle_display_button(game_state, ui_x, btn_w, 200.0) { return GameAction::ToggleDisplay; }
    if let Some(action) = draw_diplomacy_section(game_state, ui_x, btn_w) { return action; }
    if let Some(action) = draw_action_buttons(ui_x, btn_w, screen_h) { return action; }
    
    GameAction::None
}

fn draw_player_info(game_state: &GameState, ui_x: f32, coat_of_arms: Option<&Texture2D>) {
    if let Some(player) = game_state.players.get(game_state.get_current_player_index()) {
        draw_text(&format!("Tura: {}", game_state.current_turn), ui_x, 30.0, 30.0, BLACK);
        draw_text(&format!("Gracz: {}", player.name), ui_x, 70.0, 20.0, player.color());
        draw_text(&format!("Zloto: {}", player.gold), ui_x, 100.0, 20.0, GOLD);
        
        if let Some(tex) = coat_of_arms {
            draw_texture_ex(tex, ui_x, 120.0, WHITE, DrawTextureParams { dest_size: Some(vec2(100.0, 100.0)), ..Default::default() });
        }
    }
}

fn draw_toggle_display_button(game_state: &GameState, ui_x: f32, btn_w: f32, y_pos: f32) -> bool {
    let small_w = btn_w * 0.6;
    let mouse_pos = mouse_position();
    let is_hovered = mouse_pos.0 >= ui_x && mouse_pos.0 <= ui_x + small_w && mouse_pos.1 >= y_pos && mouse_pos.1 <= y_pos + 30.0;
    
    draw_rectangle(ui_x, y_pos, small_w, 30.0, if is_hovered { SKYBLUE } else { BLUE });
    draw_rectangle_lines(ui_x, y_pos, small_w, 30.0, 2.0, DARKBLUE);
    let label = match game_state.display_type { DisplayType::Terrain => "Teren", DisplayType::Players => "Gracze" };
    draw_text(label, ui_x + 10.0, y_pos + 22.0, 18.0, WHITE);
    
    is_hovered && is_mouse_button_pressed(MouseButton::Left)
}

fn draw_diplomacy_section(game_state: &GameState, ui_x: f32, btn_w: f32) -> Option<GameAction> {
    let diplomacy_y = 250.0;
    draw_text("DYPLOMACJA", ui_x, diplomacy_y, 25.0, BLACK);
    
    let current_player_id = game_state.players[game_state.get_current_player_index()].id;
    let enemy_name = match game_state.players.iter().find(|p| p.id != current_player_id) {
        Some(p) => p.nation.nation_type.name(),
        None => "Unknown",
    };
    draw_text(&format!("Nacja: {}", enemy_name), ui_x, diplomacy_y + 30.0, 20.0, DARKGRAY);
    
    let (status_text, status_color) = if game_state.is_at_war { ("STAN: WOJNA", RED) } else { ("STAN: POKOJ", GREEN) };
    draw_text(status_text, ui_x, diplomacy_y + 55.0, 20.0, status_color);
    
    if draw_menu_button_conditional("Wypowiedz Wojne", ui_x, diplomacy_y + 70.0, btn_w, 50.0, !game_state.is_at_war) && !game_state.is_at_war {
        return Some(GameAction::DeclareWar);
    }
    if draw_menu_button_conditional("Popros o Pokoj (30zl)", ui_x, diplomacy_y + 130.0, btn_w, 50.0, game_state.is_at_war) && game_state.is_at_war {
        return Some(GameAction::ProposePeace);
    }
    
    None
}

fn draw_action_buttons(ui_x: f32, btn_w: f32, screen_h: f32) -> Option<GameAction> {
    if draw_menu_button("Zapisz gre", ui_x, screen_h - 180.0, btn_w, 50.0) { return Some(GameAction::Save); }
    if draw_menu_button("Zapisz i Wyjdz", ui_x, screen_h - 120.0, btn_w, 50.0) { return Some(GameAction::SaveAndExit); }
    if draw_menu_button("Koniec Tury", ui_x, screen_h - 60.0, btn_w, 50.0) { return Some(GameAction::NextTurn); }
    None
}

fn play_click(sound: Option<&Sound>) {
    if let Some(s) = sound { play_sound(s, PlaySoundParams { looped: false, volume: 1.0 }); }
}

fn check_building_click(game_state: &GameState, map_w: f32, map_h: f32) -> Option<usize> {
    if !is_mouse_button_pressed(MouseButton::Right) { return None; }
    let (mouse_x, mouse_y) = mouse_position();
    if mouse_x >= map_w || mouse_y >= map_h { return None; }
    
    let tile_size = (map_w / game_state.map_width as f32).min(map_h / game_state.map_height as f32);
    
    let player = game_state.players.first()?;
    for (idx, building) in player.buildings.iter().enumerate() {
        let (bx, by) = (building.x as f32 * tile_size, building.y as f32 * tile_size);
        if mouse_x >= bx && mouse_x <= bx + tile_size && mouse_y >= by && mouse_y <= by + tile_size {
            return Some(idx);
        }
    }
    None
}

fn check_troop_click(game_state: &GameState, map_w: f32, map_h: f32) -> Option<(usize, usize)> {
    if !is_mouse_button_pressed(MouseButton::Left) { return None; }
    let (mouse_x, mouse_y) = mouse_position();
    if mouse_x >= map_w || mouse_y >= map_h { return None; }
    
    let tile_size = (map_w / game_state.map_width as f32).min(map_h / game_state.map_height as f32);
    
    for (p_idx, player) in game_state.players.iter().enumerate() {
        if player.player_type.is_ai() { continue; }
        for (t_idx, troop) in player.troops.iter().enumerate() {
            let (tx, ty) = (troop.x as f32 * tile_size, troop.y as f32 * tile_size);
            if mouse_x >= tx && mouse_x <= tx + tile_size && mouse_y >= ty && mouse_y <= ty + tile_size {
                return Some((p_idx, t_idx));
            }
        }
    }
    None
}
