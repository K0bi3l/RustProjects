#[derive(Debug, Clone)]
pub enum GameCommand {
    SelectTroop(usize, usize), 
    MoveTroop(u32, u32),       
    DeselectTroop,
    NextTurn,
    SaveGame,
    ToggleDisplayMode,
    OpenBuildingPopup(usize), 
    UpgradeCastle(usize),     
    BuyUnits(usize, u32),     
    DeclareWar,
    ProposePeace,
    None,
}
