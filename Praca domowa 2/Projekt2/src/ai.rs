use crate::game_state::GameState;
use crate::troops::Troop;
use crate::movement::{calculate_reachable_tiles, execute_move};

pub fn execute_turn(game_state: &mut GameState) {
    let player_idx = game_state.get_current_player_index();
    
    if !buy_ai_units(game_state, player_idx) { return; }
    
    move_ai_troops(game_state, player_idx);
}

fn buy_ai_units(game_state: &mut GameState, player_idx: usize) -> bool {
    if let Some(player) = game_state.players.get_mut(player_idx) {
        if !player.player_type.is_ai() { return false; }
        
        let nation_info = player.nation.clone(); 
        let unit_cost = nation_info.nation_stats.cost;
         
        for i in 0..player.buildings.len() {
            let building = player.buildings[i];
            purchase_units_for_building(player, &nation_info, unit_cost, building);
        }
        true
    } else {
        false
    }
}

fn purchase_units_for_building(
    player: &mut crate::models::Player,
    nation_info: &crate::nations::Nation,
    unit_cost: u32,
    building: crate::models::Building,
) {
    let quantities = [10, 5, 1];
    
    for &qty in &quantities {
        let cost = unit_cost * qty;
        if player.gold >= cost {
            player.gold -= cost;
            player.troops.push(Troop::new(
                nation_info.nation_type, qty, building.level, building.x, building.y
            ));
            break; 
        }
    }
}

fn move_ai_troops(game_state: &mut GameState, player_idx: usize) {
    let mut iterations = 0;
    loop {
        iterations += 1;
        if iterations > 1000 { break; } 
        
        if !move_single_troop(game_state, player_idx) { break; }
    }
}

fn move_single_troop(game_state: &mut GameState, player_idx: usize) -> bool {
    let troop_data = get_movable_troop(game_state, player_idx);
    
    let (t_idx, t_x, t_y, t_moves) = match troop_data {
        Some(data) => data,
        None => return false,
    };
    
    let owner_id = game_state.players[player_idx].id;
    let target_pos = find_best_target(game_state, player_idx, t_x, t_y);
    let reachable = calculate_reachable_tiles(game_state, t_x, t_y, t_moves, owner_id);
    
    let best_move = find_best_move(&reachable, target_pos);
    
    match best_move {
        Some(move_tile) => execute_ai_move(game_state, player_idx, t_idx, t_x, t_y, t_moves, move_tile),
        None => zero_troop_moves(game_state, player_idx, t_idx),
    }
    
    true
}

fn get_movable_troop(game_state: &GameState, player_idx: usize) -> Option<(usize, u32, u32, u32)> {
    let player = &game_state.players[player_idx];
    player.troops.iter().enumerate()
        .find(|(_, t)| t.remaining_move > 0)
        .map(|(i, t)| (i, t.x, t.y, t.remaining_move))
}

fn find_best_target(game_state: &GameState, player_idx: usize, t_x: u32, t_y: u32) -> (u32, u32) {
    let mut best_target: Option<(u32, u32)> = None;
    let mut min_dist_sq = f32::MAX;
    
    for (p_idx, p) in game_state.players.iter().enumerate() {
        if p_idx == player_idx { continue; } 
        
        for b in &p.buildings {
            let d_sq = distance_squared(b.x, b.y, t_x, t_y);
            if d_sq < min_dist_sq { min_dist_sq = d_sq; best_target = Some((b.x, b.y)); }
        }
        
        for t in &p.troops {
            let d_sq = distance_squared(t.x, t.y, t_x, t_y);
            if d_sq < min_dist_sq { min_dist_sq = d_sq; best_target = Some((t.x, t.y)); }
        }
    }
    
    match best_target {
        Some(target) => target,
        None => (t_x, t_y),
    }
}

fn distance_squared(x1: u32, y1: u32, x2: u32, y2: u32) -> f32 {
    let dx = x1 as f32 - x2 as f32;
    let dy = y1 as f32 - y2 as f32;
    dx*dx + dy*dy
}

fn find_best_move(reachable: &[crate::movement::ReachableTile], target_pos: (u32, u32)) -> Option<&crate::movement::ReachableTile> {
    reachable.iter().min_by(|a, b| {
        let dist_a = distance_squared(a.x, a.y, target_pos.0, target_pos.1);
        let dist_b = distance_squared(b.x, b.y, target_pos.0, target_pos.1);
        dist_a.total_cmp(&dist_b)
    })
}

fn execute_ai_move(
    game_state: &mut GameState,
    player_idx: usize,
    t_idx: usize,
    t_x: u32,
    t_y: u32,
    t_moves: u32,
    move_tile: &crate::movement::ReachableTile,
) {
    let cost_to_move = t_moves - move_tile.remaining_after;
    
    if move_tile.x == t_x && move_tile.y == t_y {
        zero_troop_moves(game_state, player_idx, t_idx);
    } else {
        execute_move(game_state, player_idx, t_idx, move_tile.x, move_tile.y, cost_to_move);
    }
}

fn zero_troop_moves(game_state: &mut GameState, player_idx: usize, t_idx: usize) {
    if let Some(p) = game_state.players.get_mut(player_idx) && let Some(tr) = p.troops.get_mut(t_idx) {
        tr.remaining_move = 0;
    }
}
