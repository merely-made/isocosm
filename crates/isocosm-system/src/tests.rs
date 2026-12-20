use super::*;

mod actions;
mod generator;
mod packs;
mod pf2e;
mod pf2e_creation;

fn duel(target_ac: i64, target_hp: i64) -> (System, SheetData, SheetData) {
    let sys = srd_5e();
    let mut knight = sys.default_sheet();
    knight.set_text("name", "Knight");
    knight.set_int("str", 16);
    let mut goblin = sys.default_sheet();
    goblin.set_text("name", "Goblin");
    goblin.set_int("ac", target_ac);
    goblin.set_int("hp_current", target_hp);
    goblin.set_int("hp_max", target_hp);
    (sys, knight, goblin)
}

const KNIGHT: TokenId = TokenId(1);
const GOBLIN: TokenId = TokenId(2);
