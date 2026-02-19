use macroquad::prelude::*;
use macroquad::audio::{load_sound, play_sound, stop_sound, PlaySoundParams, Sound};
use projekt2::game_state::GameState;
use projekt2::shared_state::SharedGameState;
use projekt2::rendering::{render, render_menu, render_setup, MenuAction, GameAction, SetupAction, NewGameSetup};
use projekt2::castle_popup::{CastlePopup, CastlePopupAction, render_castle_popup};
use projekt2::commands::GameCommand;

struct GameResources {
    shared_state: SharedGameState,
    coat_of_arms: Option<Texture2D>,
    bg_music: Option<Sound>,
    war_sound: Option<Sound>,
    click_sound: Option<Sound>, 
    steps_sound: Option<Sound>,
    castle_texture: Option<Texture2D>,
    mosque_texture: Option<Texture2D>,
    knight_texture: Option<Texture2D>,
    arabian_texture: Option<Texture2D>,
    active_popup: Option<CastlePopup>,
}

enum AppState { Menu, NewGameSetup(NewGameSetup), InGame(GameResources) }

#[macroquad::main("Random_map")]
async fn main() {
    let mut app_state = AppState::Menu;
    let click_sound = load_audio_file("assets/button_click.ogg").await;

    loop {
        let new_state = match &mut app_state {
            AppState::Menu => handle_menu_state(click_sound.as_ref()).await,
            AppState::NewGameSetup(setup) => handle_setup_state(setup, click_sound.as_ref()).await,
            AppState::InGame(resources) => handle_game_state(resources),
        };

        if let Some(state) = new_state { app_state = transition_state(app_state, state); }
        next_frame().await
    }
}

async fn handle_menu_state(click_sound: Option<&Sound>) -> Option<AppState> {
    match render_menu(click_sound) {
        Some(MenuAction::NewGame) => Some(AppState::NewGameSetup(NewGameSetup::new())),
        Some(MenuAction::LoadGame) => Some(load_game_state().await),
        Some(MenuAction::Exit) => std::process::exit(0),
        None => None,
    }
}

async fn handle_setup_state(setup: &mut NewGameSetup, click_sound: Option<&Sound>) -> Option<AppState> {
    match render_setup(setup, click_sound) {
        SetupAction::StartGame(name, nation) => Some(create_new_game(name, nation).await),
        SetupAction::Back => Some(AppState::Menu),
        SetupAction::None => None,
    }
}

fn handle_game_state(resources: &mut GameResources) -> Option<AppState> {
    if resources.active_popup.is_some() {
        return handle_popup(resources);
    }
    handle_game_action(resources)
}

fn handle_popup(resources: &mut GameResources) -> Option<AppState> {
    resources.active_popup.as_ref()?;
    
    update_popup_data(resources);
    
    let (player_gold, nation_type) = get_player_economy_data(resources);
    
    let popup = resources.active_popup.as_mut()?;
    let building_idx = popup.building_index;
    
    match render_castle_popup(popup, player_gold, nation_type) {
        CastlePopupAction::Close => { resources.active_popup = None; }
        CastlePopupAction::UpgradeCastle => { resources.shared_state.send_command(GameCommand::UpgradeCastle(building_idx)); }
        CastlePopupAction::BuyUnits(qty) => { 
            resources.shared_state.send_command(GameCommand::BuyUnits(building_idx, qty)); 
            resources.active_popup = None; 
        }
        CastlePopupAction::None => {}
    }
    None
}

fn update_popup_data(resources: &mut GameResources) {
    if let Some(popup) = &mut resources.active_popup {
        let b_idx = popup.building_index;
        resources.shared_state.with_state(|gs| {
            if let Some(player) = gs.players.first() && let Some(building) = player.buildings.get(b_idx) {
                popup.building = *building;
            }
        });
    }
}

fn get_player_economy_data(resources: &GameResources) -> (u32, projekt2::nations::NationType) {
    resources.shared_state.with_state(|gs| {
        match gs.players.first() {
            Some(player) => (player.gold, player.nation.nation_type),
            None => (0, projekt2::nations::NationType::Crusaders),
        }
    })
}

fn handle_game_action(resources: &mut GameResources) -> Option<AppState> {
    let action = resources.shared_state.with_state(|gs| render(gs, resources.coat_of_arms.as_ref(), resources.castle_texture.as_ref(), resources.mosque_texture.as_ref(), resources.knight_texture.as_ref(), resources.arabian_texture.as_ref()));
    
    match action {
        GameAction::Save => { resources.shared_state.send_command(GameCommand::SaveGame); None }
        GameAction::SaveAndExit => { resources.shared_state.send_command(GameCommand::SaveGame); resources.shared_state.stop_logic_thread(); Some(AppState::Menu) }
        GameAction::ReturnToMenu => { resources.shared_state.stop_logic_thread(); Some(AppState::Menu) }
        GameAction::ToggleDisplay => { resources.shared_state.send_command(GameCommand::ToggleDisplayMode); None }
        GameAction::NextTurn => { play_optional_sound(&resources.click_sound); resources.shared_state.send_command(GameCommand::NextTurn); None }
        GameAction::OpenBuildingPopup(idx) => { open_building_popup(resources, idx); None }
        GameAction::SelectTroop(p, t) => { resources.shared_state.send_command(GameCommand::SelectTroop(p, t)); None }
        GameAction::MoveTroop(x, y) => { play_optional_sound(&resources.steps_sound); resources.shared_state.send_command(GameCommand::MoveTroop(x, y)); None }
        GameAction::DeselectTroop => { resources.shared_state.send_command(GameCommand::DeselectTroop); None }
        GameAction::DeclareWar => { play_optional_sound(&resources.war_sound); resources.shared_state.send_command(GameCommand::DeclareWar); None }
        GameAction::ProposePeace => { resources.shared_state.send_command(GameCommand::ProposePeace); None }
        GameAction::None => None,
    }
}

fn open_building_popup(resources: &mut GameResources, idx: usize) {
    let popup_data = resources.shared_state.with_state(|gs| {
        gs.players.get(gs.get_current_player_index()).and_then(|p| p.buildings.get(idx).map(|b| (*b, p.id)))
    });
    
    if let Some((building, player_id)) = popup_data {
        resources.active_popup = Some(CastlePopup::new(building, idx, player_id));
    }
}

fn play_optional_sound(sound: &Option<Sound>) {
    if let Some(s) = sound { play_sound(s, PlaySoundParams { looped: false, volume: 1.0 }); }
}

fn transition_state(old_state: AppState, new_state: AppState) -> AppState {
    if let AppState::InGame(mut res) = old_state {
        res.shared_state.stop_logic_thread();
        if let Some(music) = &res.bg_music { stop_sound(music); }
    }
    
    match new_state {
        AppState::InGame(mut res) => {
            res.shared_state.start_logic_thread();
            if let Some(music) = &res.bg_music { play_sound(music, PlaySoundParams { looped: true, volume: 0.5 }); }
            AppState::InGame(res)
        }
        other => other,
    }
}

async fn load_game_state() -> AppState {
    match GameState::load() {
        Ok(game_state) => AppState::InGame(create_resources(game_state).await),
        Err(e) => {
            println!("Failed to load game: {}", e);
            AppState::Menu
        }
    }
}

async fn create_new_game(player_name: String, nation: projekt2::nations::Nation) -> AppState {
    let game_state = GameState::new(9, 9, player_name, nation);
    AppState::InGame(create_resources(game_state).await)
}

async fn create_resources(game_state: GameState) -> GameResources {
    let texture_path = get_texture_path(&game_state);
    
    GameResources {
        shared_state: SharedGameState::new(game_state),
        coat_of_arms: load_texture(texture_path).await.ok(),
        bg_music: load_audio_file("assets/background_game_music.ogg").await,
        war_sound: load_audio_file("assets/o-bogowie-walka.ogg").await,
        click_sound: load_audio_file("assets/button_click.ogg").await,
        steps_sound: load_audio_file("assets/steps.ogg").await,
        castle_texture: load_texture("assets/castle.png").await.ok(),
        mosque_texture: load_texture("assets/mosque.png").await.ok(),
        knight_texture: load_texture("assets/knight.png").await.ok(),
        arabian_texture: load_texture("assets/arabian.png").await.ok(),
        active_popup: None,
    }
}

fn get_texture_path(game_state: &GameState) -> &'static str {
    match game_state.players.first() {
        Some(p) => p.nation.nation_type.coat_of_arms_path(),
        None => "assets/TeutonicOrder.png",
    }
}

async fn load_audio_file(path: &str) -> Option<Sound> {
    load_sound(path).await.ok()
}
