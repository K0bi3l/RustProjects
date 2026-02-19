use std::sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use std::sync::mpsc::{channel, Sender, Receiver};
use crate::game_state::GameState;
use crate::commands::GameCommand;
use crate::movement::{calculate_reachable_tiles, execute_move};


pub struct SharedGameState {
    state: Arc<Mutex<GameState>>,
    logic_running: Arc<AtomicBool>,
    logic_handle: Option<JoinHandle<()>>,
    command_sender: Option<Sender<GameCommand>>,
}

impl SharedGameState {
    pub fn new(game_state: GameState) -> Self {
        Self {
            state: Arc::new(Mutex::new(game_state)),
            logic_running: Arc::new(AtomicBool::new(false)),
            logic_handle: None,
            command_sender: None,
        }
    }

    pub fn start_logic_thread(&mut self) {
        if self.logic_running.load(Ordering::SeqCst) { return; }

        self.logic_running.store(true, Ordering::SeqCst);
        
        let state_clone = Arc::clone(&self.state);
        let running_clone = Arc::clone(&self.logic_running);
        
        let (tx, rx) = channel();
        self.command_sender = Some(tx);

        let handle = thread::spawn(move || {
            logic_thread_loop(state_clone, running_clone, rx);
        });

        self.logic_handle = Some(handle);
    }

    pub fn stop_logic_thread(&mut self) {
        self.logic_running.store(false, Ordering::SeqCst);
        if let Some(handle) = self.logic_handle.take() { let _ = handle.join(); }
        self.command_sender = None;
    }

    pub fn send_command(&self, command: GameCommand) {
        if let Some(sender) = &self.command_sender { let _ = sender.send(command).ok(); }
    }

    pub fn with_state<F, R>(&self, f: F) -> R
    where F: FnOnce(&GameState) -> R,
    {
        let guard = match self.state.lock() {
            Ok(g) => g,
            Err(e) => e.into_inner(),
        };
        f(&guard)
    }

    pub fn with_state_mut<F, R>(&self, f: F) -> R
    where F: FnOnce(&mut GameState) -> R,
    {
        let mut guard = match self.state.lock() {
            Ok(g) => g,
            Err(e) => e.into_inner(),
        };
        f(&mut guard)
    }

    pub fn is_logic_running(&self) -> bool {
        self.logic_running.load(Ordering::SeqCst)
    }
}

impl Drop for SharedGameState {
    fn drop(&mut self) { self.stop_logic_thread(); }
}

fn logic_thread_loop(state: Arc<Mutex<GameState>>, running: Arc<AtomicBool>, receiver: Receiver<GameCommand>) {
    const LOGIC_TICK_MS: u64 = 16; 

    while running.load(Ordering::SeqCst) {
        while let Ok(command) = receiver.try_recv() {
            if let Ok(mut game_state) = state.lock() { process_command(&mut game_state, command); }
        }
        
        if let Ok(mut game_state) = state.lock() { update_game_logic(&mut game_state); }

        thread::sleep(Duration::from_millis(LOGIC_TICK_MS));
    }
}

fn process_command(game_state: &mut GameState, command: GameCommand) {
    match command {
        GameCommand::SelectTroop(player_idx, troop_idx) => handle_select_troop(game_state, player_idx, troop_idx),
        GameCommand::MoveTroop(target_x, target_y) => handle_move_troop(game_state, target_x, target_y),
        GameCommand::DeselectTroop => handle_deselect_troop(game_state),
        GameCommand::NextTurn => handle_next_turn(game_state),
        GameCommand::SaveGame => { let _ = game_state.save(); }
        GameCommand::ToggleDisplayMode => { game_state.toggle_display_type(); }
        GameCommand::UpgradeCastle(building_idx) => handle_upgrade_castle(game_state, building_idx),
        GameCommand::BuyUnits(building_idx, quantity) => handle_buy_units(game_state, building_idx, quantity),
        GameCommand::DeclareWar => { game_state.is_at_war = true; }
        GameCommand::ProposePeace => handle_propose_peace(game_state),
        _ => {}
    }
}

fn handle_select_troop(game_state: &mut GameState, player_idx: usize, troop_idx: usize) {
    game_state.selected_troop = Some((player_idx, troop_idx));
    
    if let Some(player) = game_state.players.get(player_idx) && let Some(troop) = player.troops.get(troop_idx) {
        game_state.reachable_tiles = calculate_reachable_tiles(game_state, troop.x, troop.y, troop.remaining_move, player.id);
    }
}

fn handle_move_troop(game_state: &mut GameState, target_x: u32, target_y: u32) {
    if let Some((player_idx, troop_idx)) = game_state.selected_troop && let Some(tile) = game_state.reachable_tiles.iter().find(|t| t.x == target_x && t.y == target_y) {
        let remaining_after = tile.remaining_after;
        let current_remaining = get_current_remaining(game_state, player_idx, troop_idx);
        
        if current_remaining >= remaining_after {
            let cost = current_remaining - remaining_after;
            execute_move(game_state, player_idx, troop_idx, target_x, target_y, cost);
            let _ = game_state.check_winner();
        }
    }
    game_state.selected_troop = None;
    game_state.reachable_tiles.clear();
}

fn get_current_remaining(game_state: &GameState, player_idx: usize, troop_idx: usize) -> u32 {
    if let Some(p) = game_state.players.get(player_idx) && let Some(t) = p.troops.get(troop_idx) {
        return t.remaining_move;
    }
    0
}

fn handle_deselect_troop(game_state: &mut GameState) {
    game_state.selected_troop = None;
    game_state.reachable_tiles.clear();
}

fn handle_next_turn(game_state: &mut GameState) {
    let mut turn_changed = true;
    
    while turn_changed {
         let _is_new_round = game_state.advance_turn();
         
         let player_idx = game_state.get_current_player_index();
         if let Some(player) = game_state.players.get(player_idx) {
             if player.player_type.is_ai() {
                 crate::ai::execute_turn(game_state);
                 turn_changed = true;
             } else { turn_changed = false; }
         } else { turn_changed = false; }
    }
}

fn handle_upgrade_castle(game_state: &mut GameState, building_idx: usize) {
    use crate::castle_popup::castle_upgrade_cost;
    if let Some(player) = game_state.players.first_mut() && let Some(building) = player.buildings.get_mut(building_idx) {
        let cost = castle_upgrade_cost(building.level);
        if player.gold >= cost && building.level < 3 {
            player.gold -= cost;
            building.level += 1;
        }
    }
}

fn handle_buy_units(game_state: &mut GameState, building_idx: usize, quantity: u32) {
    use crate::troops::Troop;
    if let Some(player) = game_state.players.first_mut() && let Some(building) = player.buildings.get(building_idx) {
        let unit_cost = player.nation.nation_stats.cost;
        let total_cost = unit_cost * quantity;
        
        if player.gold >= total_cost {
            player.gold -= total_cost;
            let (bx, by, bl) = (building.x, building.y, building.level);
            let nation_type = player.nation.nation_type;
            player.troops.push(Troop::new(nation_type, quantity, bl, bx, by));
        }
    }
}

fn handle_propose_peace(game_state: &mut GameState) {
     let player_idx = game_state.get_current_player_index(); 
     if let Some(player) = game_state.players.get_mut(player_idx) && player.gold >= 30 {
         player.gold -= 30;
         game_state.is_at_war = false;
     }
}

fn update_game_logic(_game_state: &mut GameState) {}
