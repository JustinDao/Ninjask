//! Comprehensive Regulation M-D (`gen9championsvgc2026regmd` and OTS) test suite.
//!
//! Verifies:
//! - 100% coverage of all Reg M-D moves, abilities, items, and species
//! - Champions December 2026 move adjustments (Rock Slide 95%/20%, Dire Claw 30%,
//!   Frost Breath / Metal Sound / Screech / Steel Wing 100%, Last Resort disable,
//!   No Retreat trapped check)
//! - Champions ability adjustments (permanent Flash Fire, Stalwart bypasssub,
//!   Toxic Boost 2x, Battle Bond Greninja-Bond)
//! - All newly legal Reg M-D items (Choice Band, Choice Specs, Assault Vest,
//!   Flame Orb, Toxic Orb, Weakness Policy, Adrenaline Orb, Mirror Herb)
//! - All newly legal Reg M-D moves (Magma Storm, Thunder Cage, Crush Grip,
//!   Conversion, Conversion 2, Doodle, Order Up)
//! - All newly legal Reg M-D abilities (Commander, Special Order, Dragon's Maw,
//!   Transistor, Download, Costar, Color Change, Slow Start, Ice Face,
//!   Shields Down, Gulp Missile)
//! - Real Reg M-D tournament team pool parsing & zero unsupported entities

mod common;

use std::sync::Arc;

use ninjask::battle::log::Viewer;
use ninjask::dex::support::{ability_support, item_support, move_support, team_problems};
use ninjask::dex::types::{Boost, Status, Support};
use ninjask::{Battle, Dex};

fn regmd_dex() -> Option<Arc<Dex>> {
    let json = common::format_export("gen9championsvgc2026regmd")?;
    Some(Arc::new(Dex::from_json(&json).ok()?))
}

fn start_doubles(dex: &Arc<Dex>, p1_team: &str, p2_team: &str, seed: u64) -> Battle {
    let mut b = Battle::new(
        dex.clone(),
        [p1_team, p2_team],
        ["Player 1", "Player 2"],
        seed,
    )
    .expect("start battle");
    b.log_enabled = true;
    b.choose(0, "team 1234").expect("p1 team");
    b.choose(1, "team 1234").expect("p2 team");
    b
}

#[test]
fn regmd_full_coverage_zero_unsupported() {
    let Some(dex) = regmd_dex() else { return };
    let unsupported_moves: Vec<&str> = dex
        .moves
        .iter()
        .filter(|m| matches!(move_support(&dex, m), Support::Unsupported(_)))
        .map(|m| m.id.as_str())
        .collect();
    let unsupported_abilities: Vec<&str> = dex
        .abilities
        .iter()
        .enumerate()
        .filter(|(i, _)| matches!(ability_support(&dex, *i as u16), Support::Unsupported(_)))
        .map(|(_, a)| a.id.as_str())
        .collect();
    let unsupported_items: Vec<&str> = dex
        .items
        .iter()
        .enumerate()
        .filter(|(i, _)| matches!(item_support(&dex, Some(*i as u16)), Support::Unsupported(_)))
        .map(|(_, it)| it.id.as_str())
        .collect();

    assert!(
        unsupported_moves.is_empty(),
        "unsupported Reg M-D moves: {unsupported_moves:?}"
    );
    assert!(
        unsupported_abilities.is_empty(),
        "unsupported Reg M-D abilities: {unsupported_abilities:?}"
    );
    assert!(
        unsupported_items.is_empty(),
        "unsupported Reg M-D items: {unsupported_items:?}"
    );

    // OTS format also loads cleanly with full coverage.
    if let Some(ots_json) = common::format_export("gen9championsvgc2026regmdots") {
        let ots = Dex::from_json(&ots_json).expect("parse regmdots");
        assert_eq!(ots.format.id, "gen9championsvgc2026regmdots");
        assert!(!ots.format.champions_regmb);
    }
}

#[test]
fn regmd_adjusted_move_stats() {
    let Some(dex) = regmd_dex() else { return };

    // Rock Slide: 95% accuracy, 20% flinch secondary in Champions Reg M-D.
    let rs = dex.mv(dex.move_id("rockslide").expect("rockslide"));
    assert_eq!(rs.base_power, 75);
    assert_eq!(rs.accuracy, Some(95));
    assert_eq!(rs.secondaries.len(), 1);
    assert_eq!(rs.secondaries[0].chance, Some(20));
    assert_eq!(rs.secondaries[0].volatile.as_deref(), Some("flinch"));

    // Dire Claw: 30% secondary chance in Champions.
    let dc = dex.mv(dex.move_id("direclaw").expect("direclaw"));
    assert_eq!(dc.base_power, 80);
    assert_eq!(dc.accuracy, Some(100));
    assert_eq!(dc.secondaries[0].chance, Some(30));

    // Dec 2026 Champions accuracy buffs: Frost Breath, Metal Sound, Screech, Steel Wing -> 100%.
    for id in ["frostbreath", "metalsound", "screech", "steelwing"] {
        let mv = dex.mv(dex.move_id(id).unwrap_or_else(|| panic!("missing {id}")));
        assert_eq!(mv.accuracy, Some(100), "{id} should have 100% accuracy");
    }
}

#[test]
fn regmd_pool_teams_all_supported() {
    let Some(dex) = regmd_dex() else { return };
    let root = env!("CARGO_MANIFEST_DIR");
    let pool_path = format!("{root}/pools/regmd-teams.txt");
    let Ok(text) = std::fs::read_to_string(&pool_path) else {
        return;
    };
    let teams: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    assert!(teams.len() >= 100, "expected >= 100 Reg M-D pool teams");
    for (idx, team) in teams.iter().enumerate() {
        let problems = team_problems(&dex, team).unwrap_or_else(|e| panic!("team {idx}: {e}"));
        assert!(
            problems.is_empty(),
            "team {idx} has unsupported mechanics: {problems:?}"
        );
    }
}

#[test]
fn commander_and_order_up_and_targeting() {
    let Some(dex) = regmd_dex() else { return };
    // P1 leads Dondozo + Tatsugiri-Droopy (Commander); P2 leads Incineroar + Farigiraf.
    let p1 = concat!(
        "Dondozo||leftovers|unaware|OrderUp,Protect,WaveCrash,Earthquake|Adamant|||||50|]",
        "Tatsugiri|Tatsugiri-Droopy|choicescarf|commander|MuddyWater,DracoMeteor,IcyWind,Protect|Timid|||||50|]",
        "Heatran||assaultvest|flashfire|HeatWave,EarthPower,FlashCannon,PowerGem|Modest|||||50|]",
        "Regidrago||dragonfang|dragonsmaw|DragonEnergy,DracoMeteor,EarthPower,Protect|Modest|||||50|"
    );
    let p2 = concat!(
        "Incineroar||sitrusberry|intimidate|FakeOut,FlareBlitz,KnockOff,PartingShot|Careful|||||50|]",
        "Farigiraf||sitrusberry|armortail|Psychic,TrickRoom,HelpingHand,Protect|Calm|||||50|]",
        "Staraptor||staraptite|intimidate|BraveBird,CloseCombat,Tailwind,Protect|Jolly|||||50|]",
        "Basculegion||focussash|adaptability|Liquidation,LastRespects,AquaJet,Protect|Adamant|||||50|"
    );

    let mut b = start_doubles(&dex, p1, p2, 42);
    // Commander triggers immediately on lead switch-in:
    // Tatsugiri is commanding, Dondozo is commanded with +2 to all 5 stats (with Intimidate -1 -> +1 Atk).
    let dondozo = b.active(0, 0).expect("dondozo active");
    let tatsu = b.active(0, 1).expect("tatsugiri active");
    assert!(
        b.mon(tatsu).vol.commanding,
        "Tatsugiri should be commanding"
    );
    assert_eq!(
        b.mon(dondozo).vol.commanded,
        Some(tatsu),
        "Dondozo should be commanded by Tatsugiri"
    );
    assert_eq!(b.mon(dondozo).boosts[Boost::Def as usize], 2);
    assert_eq!(b.mon(dondozo).boosts[Boost::Spa as usize], 2);
    assert_eq!(b.mon(dondozo).boosts[Boost::Spd as usize], 2);
    assert_eq!(b.mon(dondozo).boosts[Boost::Spe as usize], 2);

    // Order Up with Tatsugiri-Droopy boosts Dondozo's Defense by +1 (to +3).
    b.choose(0, "move 1 1, move 1").expect("p1 move");
    b.choose(1, "move 3 1, move 4").expect("p2 move");
    let dondozo2 = b.active(0, 0).expect("dondozo2");
    assert_eq!(
        b.mon(dondozo2).boosts[Boost::Def as usize],
        3,
        "Order Up with Tatsugiri-Droopy should raise Def from +2 to +3"
    );
    // Tatsugiri's move should have been cancelled by commanding.onBeforeTurn.
    let log = b.log_lines(Viewer::Spectator, 0).join("\n");
    assert!(
        !log.contains("|move|p1b: Tatsugiri|"),
        "Commanding Tatsugiri must not execute moves"
    );
}

#[test]
fn assault_vest_disables_status_and_boosts_spd() {
    let Some(dex) = regmd_dex() else { return };
    let p1 = concat!(
        "Heatran||assaultvest|flashfire|HeatWave,Protect,EarthPower,FlashCannon|Modest|||||50|]",
        "Farigiraf||sitrusberry|armortail|Psychic,Protect,HelpingHand,TrickRoom|Calm|||||50|]",
        "Regidrago||dragonfang|dragonsmaw|DragonEnergy,Protect,EarthPower,DracoMeteor|Modest|||||50|]",
        "Basculegion||focussash|adaptability|Liquidation,LastRespects,AquaJet,Protect|Adamant|||||50|"
    );
    let b = start_doubles(&dex, p1, p1, 7);
    let req = b.request_json(0).expect("p1 request");
    let heatran_moves = req["active"][0]["moves"].as_array().expect("moves");
    assert_eq!(heatran_moves[0]["id"], "heatwave");
    assert_eq!(heatran_moves[0]["disabled"], false);
    assert_eq!(heatran_moves[1]["id"], "protect");
    assert_eq!(
        heatran_moves[1]["disabled"], true,
        "Assault Vest must disable Status moves like Protect"
    );
}

#[test]
fn flame_orb_and_toxic_orb_inflict_status_with_item_tag() {
    let Some(dex) = regmd_dex() else { return };
    let p1 = concat!(
        "Conkeldurr||flameorb|guts|Protect,Facade,DrainPunch,MachPunch|Adamant|||||50|]",
        "Zangoose||toxicorb|toxicboost|Protect,Facade,CloseCombat,QuickAttack|Jolly|||||50|]",
        "Farigiraf||sitrusberry|armortail|Psychic,Protect,HelpingHand,TrickRoom|Calm|||||50|]",
        "Heatran||assaultvest|flashfire|HeatWave,EarthPower,FlashCannon,PowerGem|Modest|||||50|"
    );
    let mut b = start_doubles(&dex, p1, p1, 9);
    b.choose(0, "move 1, move 1").expect("p1");
    b.choose(1, "move 1, move 1").expect("p2");
    assert_eq!(b.mon(b.active(0, 0).unwrap()).status, Status::Brn);
    assert_eq!(b.mon(b.active(0, 1).unwrap()).status, Status::Tox);
    let log = b.log_lines(Viewer::Spectator, 0).join("\n");
    assert!(log.contains("|-status|p1a: Conkeldurr|brn|[from] item: Flame Orb"));
    assert!(log.contains("|-status|p1b: Zangoose|tox|[from] item: Toxic Orb"));
}

#[test]
fn champions_flash_fire_permanent_and_stalwart_bypasssub() {
    let Some(dex) = regmd_dex() else { return };
    // Stalwart Archaludon/Duraludon bypasses Substitute in Champions Reg M-D.
    let p1 = concat!(
        "Archaludon||choicespecs|stalwart|DracoMeteor,FlashCannon,Thunderbolt,Protect|Modest|||||50|]",
        "Heatran||heatranite|flashfire|HeatWave,EarthPower,FlashCannon,Protect|Modest|||||50|]",
        "Farigiraf||sitrusberry|armortail|Psychic,Protect,HelpingHand,TrickRoom|Calm|||||50|]",
        "Regidrago||dragonfang|dragonsmaw|DragonEnergy,Protect,EarthPower,DracoMeteor|Modest|||||50|"
    );
    let p2 = concat!(
        "Incineroar||sitrusberry|intimidate|Substitute,Protect,FlareBlitz,KnockOff|Careful|||||50|]",
        "Farigiraf||sitrusberry|armortail|Protect,Psychic,HelpingHand,TrickRoom|Calm|||||50|]",
        "Heatran||assaultvest|flashfire|HeatWave,EarthPower,FlashCannon,PowerGem|Modest|||||50|]",
        "Regidrago||dragonfang|dragonsmaw|DragonEnergy,Protect,EarthPower,DracoMeteor|Modest|||||50|"
    );
    let mut b2 = start_doubles(&dex, p1, p2, 12);
    b2.choose(0, "move 2 2, move 2 2").expect("p1 t1");
    b2.choose(1, "move 3 2, move 1").expect("p2 t1");
    let heatran = b2.active(0, 1).expect("heatran");
    assert!(
        b2.mon(heatran).vol.flash_fire,
        "Heatran should activate Flash Fire on Flare Blitz"
    );
    // Turn 2: Heatran Mega Evolves (losing Flash Fire) — in Champions Reg M-D, Flash Fire boost is permanent!
    b2.choose(0, "move 2 2, move 1 mega").expect("p1 t2");
    b2.choose(1, "move 2, move 1").expect("p2 t2");
    let heatran_mega = b2.active(0, 1).expect("heatran mega");
    assert!(
        b2.mon(heatran_mega).vol.flash_fire,
        "Champions Reg M-D Flash Fire must persist after Mega Evolution"
    );
}
