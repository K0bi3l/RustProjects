use std::collections::{HashMap, VecDeque};
use crate::game_state::GameState;
use crate::models::{PlayerId, TerrainType};

#[derive(Clone, Debug)]
pub struct ReachableTile {
    pub x: u32,
    pub y: u32,
    pub remaining_after: u32,
    pub is_enemy_territory: bool,
}

pub fn calculate_reachable_tiles(
    game_state: &GameState,
    troop_x: u32,
    troop_y: u32,
    remaining_move: u32,
    owner_id: PlayerId,
) -> Vec<ReachableTile> {
    let mut reachable = Vec::new();
    let mut visited: HashMap<(u32, u32), u32> = HashMap::new();
    let mut queue: VecDeque<(u32, u32, u32)> = VecDeque::new();
    
    queue.push_back((troop_x, troop_y, remaining_move));
    visited.insert((troop_x, troop_y), remaining_move);
    
    let directions: [(i32, i32); 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];
    
    while let Some((x, y, remaining)) = queue.pop_front() {
        if remaining == 0 { continue; }
        
        for (dx, dy) in directions.iter() {
            let ctx = NeighborContext { x, y, dx: *dx, dy: *dy, remaining, owner_id };
            process_neighbor(game_state, ctx, &mut visited, &mut reachable, &mut queue);
        }
    }
    
    reachable
}

struct NeighborContext {
    x: u32,
    y: u32,
    dx: i32,
    dy: i32,
    remaining: u32,
    owner_id: PlayerId,
}

#[allow(clippy::too_many_arguments)]
fn process_neighbor(
    game_state: &GameState,
    ctx: NeighborContext,
    visited: &mut HashMap<(u32, u32), u32>,
    reachable: &mut Vec<ReachableTile>,
    queue: &mut VecDeque<(u32, u32, u32)>,
) {
    if let Some((nx, ny)) = get_valid_neighbor_coords(game_state, &ctx)
        && let Some(cost) = calculate_move_cost(game_state, nx, ny, ctx.remaining, ctx.owner_id)
    {
        let new_remaining = ctx.remaining - cost;
            
            if should_visit(visited, nx, ny, new_remaining) {
                visited.insert((nx, ny), new_remaining);
                let is_enemy = game_state.get_province(nx, ny).unwrap().owner != Some(ctx.owner_id);
                
                reachable.push(ReachableTile {
                    x: nx, y: ny,
                    remaining_after: new_remaining,
                    is_enemy_territory: is_enemy,
                });
                
                if new_remaining > 0 && !is_enemy {
                    queue.push_back((nx, ny, new_remaining));
                }
            }
    }
}

fn get_valid_neighbor_coords(game_state: &GameState, ctx: &NeighborContext) -> Option<(u32, u32)> {
    let nx = ctx.x as i32 + ctx.dx;
    let ny = ctx.y as i32 + ctx.dy;
    
    if nx < 0 || ny < 0 { return None; }
    let (nx, ny) = (nx as u32, ny as u32);
    
    if nx >= game_state.map_width || ny >= game_state.map_height { return None; }
    Some((nx, ny))
}

fn calculate_move_cost(game_state: &GameState, x: u32, y: u32, remaining: u32, owner_id: PlayerId) -> Option<u32> {
    let province = game_state.get_province(x, y)?;
    if matches!(province.terrain, TerrainType::Water) { return None; }
    
    let is_enemy = province.owner != Some(owner_id);
    let cost = if is_enemy { remaining } else { 1 };
    
    if remaining < cost { None } else { Some(cost) }
}

fn should_visit(visited: &HashMap<(u32, u32), u32>, x: u32, y: u32, new_remaining: u32) -> bool {
    !matches!(visited.get(&(x, y)), Some(&prev) if prev >= new_remaining)
}

pub fn execute_move(
    game_state: &mut GameState,
    player_idx: usize,
    troop_idx: usize,
    target_x: u32,
    target_y: u32,
    path_cost: u32,
) -> bool {
    if let Some(target_idx) = find_merge_target(game_state, player_idx, troop_idx, target_x, target_y) {
        return execute_merge(game_state, player_idx, troop_idx, target_idx);
    }
    
    if let Some(enemy) = find_enemy_at(game_state, player_idx, target_x, target_y) {
        return execute_combat(game_state, player_idx, troop_idx, enemy, target_x, target_y);
    }
    
    execute_simple_move(game_state, player_idx, troop_idx, target_x, target_y, path_cost)
}

fn find_merge_target(game_state: &GameState, player_idx: usize, troop_idx: usize, target_x: u32, target_y: u32) -> Option<usize> {
    if let Some(player) = game_state.players.get(player_idx) {
        let current_troop = &player.troops[troop_idx];
        return player.troops.iter().position(|t| 
            t.x == target_x && t.y == target_y && (t.x != current_troop.x || t.y != current_troop.y)
        );
    }
    None
}

fn execute_merge(game_state: &mut GameState, player_idx: usize, troop_idx: usize, target_idx: usize) -> bool {
    let player = match game_state.players.get_mut(player_idx) {
        Some(p) => p,
        None => return false,
    };
    
    let source_troop = player.troops[troop_idx].clone();
    merge_troops(&mut player.troops[target_idx], &source_troop);
    player.troops.remove(troop_idx);
    true
}

fn merge_troops(target_troop: &mut crate::troops::Troop, source_troop: &crate::troops::Troop) {
    let source_val = source_troop.quantity * source_troop.level;
    let target_val = target_troop.quantity * target_troop.level;
    let total_val = source_val + target_val;
    
    let new_level = std::cmp::min(source_troop.level, target_troop.level);
    let new_quantity = total_val / new_level; 
    
    target_troop.quantity = new_quantity;
    target_troop.level = new_level;
    
    let mut new_stats = crate::troops::TroopStats::for_nation(target_troop.nation_type);
    for _ in 1..new_level {
        new_stats.apply_upgrade(target_troop.nation_type);
    }
    target_troop.stats = new_stats;
    target_troop.remaining_move = 0;
}

fn find_enemy_at(game_state: &GameState, player_idx: usize, target_x: u32, target_y: u32) -> Option<(usize, usize)> {
    for p_idx in 0..game_state.players.len() {
        if p_idx == player_idx { continue; }
        if let Some(p) = game_state.players.get(p_idx) && let Some(t_idx) = p.troops.iter().position(|t| t.x == target_x && t.y == target_y && t.quantity > 0) {
            return Some((p_idx, t_idx));
        }
    }
    None
}

fn execute_combat(
    game_state: &mut GameState,
    player_idx: usize,
    troop_idx: usize,
    enemy: (usize, usize),
    _target_x: u32,
    _target_y: u32,
) -> bool {
    let (enemy_p_idx, enemy_t_idx) = enemy;
    
    if !game_state.is_at_war { return false; }
    
    let (att_qty, att_pow, att_hp) = get_troop_stats(game_state, player_idx, troop_idx);
    let (def_qty, def_pow, def_hp) = get_troop_stats(game_state, enemy_p_idx, enemy_t_idx);
    
    let att_total_power = att_qty * att_pow;
    let def_total_power = def_qty * def_pow;
    
    let ctx = CombatContext {
        player_idx, troop_idx, enemy_p_idx, enemy_t_idx,
        att_qty, att_hp, def_qty, def_hp, att_total_power, def_total_power,
    };
    
    if att_total_power >= def_total_power {
        apply_attacker_wins(game_state, &ctx)
    } else {
        apply_defender_wins(game_state, &ctx)
    }
}

struct CombatContext {
    player_idx: usize,
    troop_idx: usize,
    enemy_p_idx: usize,
    enemy_t_idx: usize,
    att_qty: u32,
    att_hp: u32,
    def_qty: u32,
    def_hp: u32,
    att_total_power: u32,
    def_total_power: u32,
}

fn get_troop_stats(game_state: &GameState, player_idx: usize, troop_idx: usize) -> (u32, u32, u32) {
    let p = &game_state.players[player_idx];
    let t = &p.troops[troop_idx];
    (t.quantity, t.stats.attack, t.stats.health)
}

fn apply_attacker_wins(game_state: &mut GameState, ctx: &CombatContext) -> bool {
    game_state.players[ctx.enemy_p_idx].troops.remove(ctx.enemy_t_idx);
    
    let att_total_defense = ctx.att_qty * ctx.att_hp;
    let remaining_hp = (att_total_defense as i32 - ctx.def_total_power as i32).max(0) as u32;
    let survivors = remaining_hp.div_ceil(ctx.att_hp);
    
    if survivors > 0 {
        let attacker = &mut game_state.players[ctx.player_idx].troops[ctx.troop_idx];
        attacker.quantity = survivors;
    } else {
        game_state.players[ctx.player_idx].troops.remove(ctx.troop_idx);
    }
    true
}

fn apply_defender_wins(game_state: &mut GameState, ctx: &CombatContext) -> bool {
    game_state.players[ctx.player_idx].troops.remove(ctx.troop_idx);
    
    let def_total_defense = ctx.def_qty * ctx.def_hp;
    let remaining_hp = (def_total_defense as i32 - ctx.att_total_power as i32).max(0) as u32;
    let survivors = remaining_hp.div_ceil(ctx.def_hp);
    
    let defender = &mut game_state.players[ctx.enemy_p_idx].troops[ctx.enemy_t_idx];
    if survivors > 0 {
        defender.quantity = survivors;
    } else {
        game_state.players[ctx.enemy_p_idx].troops.remove(ctx.enemy_t_idx);
    }
    true
}

fn execute_simple_move(
    game_state: &mut GameState,
    player_idx: usize,
    troop_idx: usize,
    target_x: u32,
    target_y: u32,
    path_cost: u32,
) -> bool {
    let (owner_id, has_move) = {
        let player = match game_state.players.get_mut(player_idx) {
            Some(p) => p,
            None => return false,
        };
        let troop = match player.troops.get_mut(troop_idx) {
            Some(t) => t,
            None => return false,
        };
        if troop.remaining_move < path_cost { return false; }
        
        troop.x = target_x;
        troop.y = target_y;
        troop.remaining_move -= path_cost;
        (player.id, true)
    };

    if has_move {
        game_state.set_province_owner(target_x, target_y, owner_id);
        capture_enemy_building(game_state, player_idx, target_x, target_y, owner_id);
        true
    } else {
        false
    }
}

fn capture_enemy_building(game_state: &mut GameState, player_idx: usize, target_x: u32, target_y: u32, owner_id: PlayerId) {
    let mut captured_building: Option<crate::models::Building> = None;
    
    for p_idx in 0..game_state.players.len() {
        if p_idx == player_idx { continue; }
        
        let p = &mut game_state.players[p_idx];
        if let Some(b_idx) = p.buildings.iter().position(|b| b.x == target_x && b.y == target_y) {
             let mut b = p.buildings.remove(b_idx);
             b.owner = owner_id; 
             captured_building = Some(b);
             break; 
        }
    }
    
    if let Some(building) = captured_building && let Some(player) = game_state.players.get_mut(player_idx) {
        player.buildings.push(building);
    }
}
