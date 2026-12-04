use ironbound::{
    account, bestiary, combat, encounters, export,
    planner::{self, Boss, Options, Target},
    slayer,
};

fn bank(extra: &[i64]) -> account::Snapshot {
    let mut snapshot = account::demo();
    snapshot.members[0].bank.as_mut().unwrap().extend(extra);
    snapshot.members[0]
        .level_overrides
        .insert("Slayer".into(), 80);
    snapshot
}

fn options(id: i32, style: &str) -> Options {
    Options {
        boss: Boss::Custom,
        targets: vec![Target {
            id,
            style: style.into(),
        }],
        ..Default::default()
    }
}

#[test]
fn slayer_entries_have_guide_links_and_usable_default_targets() {
    for name in [
        "Lizardman shaman",
        "Basilisk Knights",
        "Dust devils",
        "Gargoyles",
        "Kurasks",
        "Turoths",
    ] {
        let entry = encounters::catalog()
            .iter()
            .find(|e| e.name == name)
            .unwrap();
        assert_eq!(entry.category(), "Slayer");
        assert!(!entry.targets.is_empty());
        assert!(entry.targets.iter().all(Target::valid));
        assert!(
            entry.guide_url().contains("/Strategies")
                || entry.guide_url().contains("/Slayer_task/")
        );
    }
    let catalog = encounters::catalog();
    let shaman = catalog
        .iter()
        .position(|e| e.name == "Lizardman shaman")
        .unwrap();
    assert_eq!(catalog[shaman].targets[0].id, 6766);
    let assessed = bestiary::assess_catalog(&bank(&[]), &Options::default());
    assert_eq!(assessed[shaman].readiness, bestiary::Readiness::Struggle);
    assert!(assessed[shaman].reason.contains("Shayzien"));
}

#[test]
fn shamans_keep_shayzien_and_poison_cure_through_automatic_ranking() {
    let old = bank(&[
        11865, 1, 13379, 1, 13381, 1, 13380, 1, 13377, 1, 13378, 1, 2446, 2,
    ]);
    let mut o = options(6766, "Ranged");
    slayer::set_task(&mut o.combat, 6766, true);
    for recommended in [true, false] {
        o.recommended = Some(recommended);
        let p = planner::plan(&old, &o);
        assert_eq!(p.equipment[0], Some(13379));
        assert!(slayer::missing_gear(6766, &p.equipment, &o.combat).is_empty());
        assert!(p.inventory.iter().any(|item| item.id == 2446));
        assert!(p.exportable(), "{:?}", p.missing);
    }

    o.combat.shayzien_helmet = true;
    let p = planner::plan(&old, &o);
    assert_eq!(p.equipment[0], Some(11865));
    assert!(slayer::missing_gear(6766, &p.equipment, &o.combat).is_empty());
    assert!(
        export::inventory_setup(&p, &o, "Test")
            .unwrap()
            .contains("Captain Cleive")
    );
    let task_dps = combat::calculate_configured(
        old.selected().unwrap(),
        &p.equipment,
        "Ranged",
        planner::monster(6766).unwrap(),
        "",
        0,
        &o.combat,
    )
    .unwrap()
    .dps;
    slayer::set_task(&mut o.combat, 6766, false);
    let off_task = planner::plan(&old, &o);
    assert_eq!(off_task.equipment[0], Some(13379));
    let off_dps = combat::calculate_configured(
        old.selected().unwrap(),
        &p.equipment,
        "Ranged",
        planner::monster(6766).unwrap(),
        "",
        0,
        &o.combat,
    )
    .unwrap()
    .dps;
    assert!(task_dps > off_dps);

    o.pin_gear("Ranged:7".into(), 2497, true);
    let p = planner::plan(&old, &o);
    assert_eq!(p.equipment[7], Some(2497));
    assert!(
        p.missing
            .iter()
            .any(|issue| issue.contains("Shayzien greaves (5)"))
    );
    assert!(!p.exportable());
}

#[test]
fn shaman_and_gargoyle_supplies_are_rechecked_after_manual_inventory_edits() {
    for (id, style, stock, supply, message) in [
        (
            6766,
            "Ranged",
            &[13379, 1, 13381, 1, 13380, 1, 13377, 1, 13378, 1, 2446, 1][..],
            2446,
            "poison cure",
        ),
        (412, "Crush", &[4162, 1][..], 4162, "finish gargoyles"),
    ] {
        let bank = bank(stock);
        let mut o = options(id, style);
        let p = planner::plan(&bank, &o);
        let position = p
            .inventory
            .iter()
            .position(|item| item.id == supply)
            .unwrap();
        o.inventory_overrides.insert(position, 0);
        assert!(
            planner::plan(&bank, &o)
                .missing
                .iter()
                .any(|m| m.contains(message))
        );
    }
}

#[test]
fn dust_devil_protection_and_slayer_level_are_explicit() {
    let mut bank = bank(&[4164, 1, 11865, 1]);
    let mut o = options(7249, "Magic");
    assert_eq!(planner::plan(&bank, &o).equipment[0], Some(4164));
    slayer::set_task(&mut o.combat, 7249, true);
    assert_eq!(planner::plan(&bank, &o).equipment[0], Some(11865));
    o.pin_gear("Magic:0".into(), 10828, true);
    let p = planner::plan(&bank, &o);
    assert!(
        p.missing
            .iter()
            .any(|message| message.contains("Facemask or Slayer helmet"))
    );
    assert!(
        combat::calculate_configured(
            bank.selected().unwrap(),
            &p.equipment,
            "Magic",
            planner::monster(7249).unwrap(),
            "",
            0,
            &o.combat,
        )
        .unwrap_err()
        .contains("facemask")
    );
    bank.members[0].level_overrides.insert("Slayer".into(), 64);
    assert!(
        planner::plan(&bank, &o)
            .missing
            .iter()
            .any(|message| message.contains("65 Slayer"))
    );
}

#[test]
fn basilisk_protection_uses_a_shield_and_compatible_weapon() {
    let bank = bank(&[4156, 1, 24266, 1, 861, 1, 892, 500]);
    let mut o = options(9293, "Ranged");
    let p = planner::plan(&bank, &o);
    assert_eq!(p.equipment[5], Some(24266));
    assert_eq!(p.equipment[3], Some(9185));
    o.pin_gear("Ranged:3".into(), 861, true);
    let p = planner::plan(&bank, &o);
    assert_eq!(p.equipment[3], Some(861));
    assert_eq!(p.equipment[5], None);
    assert!(
        p.missing
            .iter()
            .any(|issue| issue.contains("Mirror shield or V's shield"))
    );
    assert!(!p.exportable());
}

#[test]
fn shaman_ranking_prefers_stocked_broad_bolts_and_keeps_manual_ruby() {
    let bank = bank(&[11875, 500]);
    let mut o = options(6766, "Ranged");
    let routine = planner::plan(&bank, &o);
    assert_eq!(routine.equipment[3], Some(9185));
    assert_eq!(routine.equipment[13], Some(11875));

    o.pin_gear("Ranged:13".into(), 9242, true);
    assert_eq!(planner::plan(&bank, &o).equipment[13], Some(9242));
    o.remove_gear_override("Ranged:13");
    o.excluded.extend([11875, 9142]);
    assert_eq!(planner::plan(&bank, &o).equipment[13], Some(9242));
}

#[test]
fn shaman_ranging_can_choose_a_faster_owned_bow() {
    let bank = bank(&[11875, 500, 12788, 1, 892, 500]);
    let o = options(6766, "Ranged");
    let p = planner::plan(&bank, &o);
    assert_eq!((p.equipment[3], p.equipment[13]), (Some(12788), Some(892)));
}

#[test]
fn a_boss_in_the_same_ranged_plan_keeps_boss_ammo_available() {
    let bank = bank(&[11875, 500]);
    let mut o = options(8059, "Ranged");
    assert_eq!(planner::plan(&bank, &o).equipment[13], Some(9242));
    o.targets.push(Target {
        id: 6766,
        style: "Ranged".into(),
    });
    assert_eq!(planner::plan(&bank, &o).equipment[13], Some(9242));
}

#[test]
fn sunlight_crossbow_beats_rune_at_shamans_with_owned_compatible_bolts() {
    let mut bank = bank(&[
        11875, 500, 28869, 1, 28872, 500, 13379, 1, 13381, 1, 13380, 1, 13377, 1, 13378, 1, 2446, 2,
    ]);
    let o = options(6766, "Ranged");
    let p = planner::plan(&bank, &o);
    assert_eq!(
        (p.equipment[3], p.equipment[13]),
        (Some(28869), Some(28872))
    );

    let target = planner::monster(6766).unwrap();
    let time = |weapon, ammo| {
        let mut gear = p.equipment.clone();
        gear[3] = Some(weapon);
        gear[13] = Some(ammo);
        let result = combat::calculate_configured(
            bank.selected().unwrap(),
            &gear,
            "Ranged",
            target,
            "",
            0,
            &o.combat,
        )?;
        let budget = ironbound::attack_budget::for_window(target, &result, &o, &gear)?;
        Ok::<_, String>((result.attack_ticks, budget.seconds))
    };
    let (sunlight_ticks, sunlight_seconds) = time(28869, 28872).unwrap();
    let (rune_ticks, broad_seconds) = time(9185, 11875).unwrap();
    let (_, ruby_seconds) = time(9185, 9242).unwrap();
    assert_eq!((sunlight_ticks, rune_ticks), (3, 5));
    assert!(sunlight_seconds < broad_seconds && sunlight_seconds < ruby_seconds);
    println!(
        "Shaman expected combat time: sunlight {sunlight_seconds:.1}s, broad {broad_seconds:.1}s, ruby {ruby_seconds:.1}s"
    );
    assert!(time(28869, 9242).is_err());
    assert!(time(9185, 28872).is_err());

    bank.members[0].bank.as_mut().unwrap().extend([28878, 500]);
    assert_eq!(planner::plan(&bank, &o).equipment[13], Some(28878));
    for (skill, below, required) in [("Ranged", 65, 66), ("Hunter", 49, 50)] {
        bank.members[0].level_overrides.insert(skill.into(), below);
        let p = planner::plan(&bank, &o);
        assert_eq!((p.equipment[3], p.equipment[13]), (Some(9185), Some(11875)));
        bank.members[0]
            .level_overrides
            .insert(skill.into(), required);
    }
}

#[test]
fn shaman_crossbow_can_use_antler_guard_at_50_prayer() {
    let mut bank = bank(&[
        28869, 1, 28872, 500, 31081, 1, 23991, 1, 12610, 1, 13379, 1, 13381, 1, 13380, 1, 13377, 1,
        13378, 1, 22109, 1,
    ]);
    bank.members[0].level_overrides.insert("Ranged".into(), 89);
    bank.members[0].level_overrides.insert("Prayer".into(), 49);
    let mut o = options(6766, "Ranged");
    o.pin_gear("Ranged:3".into(), 28869, true);
    let before = planner::plan(&bank, &o);
    assert_ne!(before.equipment[5], Some(31081));

    bank.members[0].level_overrides.insert("Prayer".into(), 50);
    let after = planner::recalculate(&bank, &o);
    assert_eq!(
        (after.equipment[3], after.equipment[5]),
        (Some(28869), Some(31081))
    );
    assert_eq!(planner::plan(&bank, &o).equipment, after.equipment);

    o.pin_gear("Ranged:5".into(), 12610, true);
    let pinned = planner::recalculate(&bank, &o);
    assert_eq!(pinned.equipment[5], Some(12610));

    bank.members[0]
        .bank
        .as_mut()
        .unwrap()
        .extend([29000, 1, 28991, 500]);
    o.remove_gear_override("Ranged:5");
    o.pin_gear("Ranged:3".into(), 29000, true);
    assert_eq!(planner::recalculate(&bank, &o).equipment[5], None);
}
