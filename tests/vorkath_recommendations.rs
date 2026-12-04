//! Public synthetic regression bank; no user bank or character data.
use ironbound::{
    account, combat, encounters, guidance,
    planner::{self, Boss, Options, Target},
    rules,
};
use std::collections::BTreeMap;
fn bank() -> account::Snapshot {
    let mut s = account::demo();
    let mut stock = s.available(false);
    for id in [
        26219, 29280, 29283, 21012, 11664, 13072, 13073, 8842, 12018, 10588, 1540, 22109, 6570,
        7462, 6585, 11840, 11773,
    ] {
        stock.insert(id, 1);
    }
    stock.insert(21944, 1000);
    stock.insert(21946, 1000);
    s.members[0].bank = Some(
        stock
            .into_iter()
            .flat_map(|(id, q)| [i64::from(id), i64::from(q)])
            .collect(),
    );
    s.members[0].inventory = None;
    s.members[0].equipment = None;
    s.members[0].quests = None;
    for skill in account::SKILLS {
        s.members[0].level_overrides.insert(skill.into(), 99);
    }
    s
}
fn options() -> Options {
    Options {
        boss: Boss::Custom,
        targets: vec![Target {
            id: 8059,
            style: "Stab".into(),
        }],
        recommended: Some(true),
        food: 0,
        prayer_potions: 0,
        ..Default::default()
    }
}
#[test]
fn ranged_salve_seed_requires_an_imbued_owned_variant() {
    // Unimbued Salve(e) gives no ranged bonus: Vorkath/Strategies.
    let s = bank();
    let m = s.selected().unwrap();
    let mut set = vec![None; 14];
    set[3] = Some(21012);
    set[2] = Some(6585);
    guidance::seed(
        &mut set,
        "Ranged",
        m,
        &BTreeMap::from([(10588, 1), (6585, 1)]),
        &options(),
    );
    assert_eq!(set[2], Some(6585));
    guidance::seed(
        &mut set,
        "Ranged",
        m,
        &BTreeMap::from([(10588, 1), (12018, 1), (6585, 1)]),
        &options(),
    );
    assert_eq!(set[2], Some(12018));
}
#[test]
fn partial_void_is_not_a_reviewed_full_set_or_a_joint_candidate() {
    let s = bank();
    let m = s.selected().unwrap();
    let mut seed = vec![None; 14];
    seed[3] = Some(21012);
    seed[0] = Some(11664);
    let partial = BTreeMap::from([(11664, 1), (13072, 1), (13073, 1)]);
    assert!(guidance::joint_sets(&seed, "Ranged", m, &partial, &options()).is_empty());
    assert!(guidance::item_tier("Ranged", 0, 11664, &options(), &seed).is_none());
}
#[test]
fn complete_void_candidates_preserve_owned_weapon_and_eligible_full_set() {
    let s = bank();
    let m = s.selected().unwrap();
    let mut seed = vec![None; 14];
    seed[3] = Some(21012);
    seed[13] = Some(21944);
    seed[2] = Some(12018);
    let rows = guidance::joint_sets(&seed, "Ranged", m, &s.available(false), &options());
    assert_eq!(rows.len(), 1);
    let set = &rows[0];
    for (slot, id) in [(0, 11664), (4, 13072), (7, 13073), (9, 8842)] {
        assert_eq!(set[slot], Some(id));
        assert!(guidance::item_tier("Ranged", slot, id, &options(), set).is_some());
    }
    assert_eq!(set[3], seed[3]);
    assert_eq!(set[13], seed[13]);
    assert_eq!(set[2], seed[2]);
    let mut excluded = options();
    excluded.excluded.insert(8842);
    assert!(guidance::joint_sets(&seed, "Ranged", m, &s.available(false), &excluded).is_empty());
}
#[test]
fn quest_vorkath_does_not_silently_borrow_the_postquest_profile() {
    let mut o = options();
    assert_eq!(guidance::profile(&o).unwrap().id, "vorkath");
    o.targets[0].id = 8058;
    assert!(guidance::profile(&o).is_none());
}
#[test]
fn whole_owned_vorkath_comparison_discovers_dhcb_void_and_salve() {
    // The Wiki's post-quest crossbow progression compares full sets, not isolated
    // zero-stat Void pieces: https://oldschool.runescape.wiki/w/Vorkath/Strategies
    let s = bank();
    let mut o = options();
    let target = encounters::catalog()
        .iter()
        .find(|e| e.name == "Vorkath")
        .unwrap();
    o.targets = planner::recommend_encounter(&s, &o, &target.targets);
    assert_eq!(o.targets.len(), 1);
    assert_eq!(rules::base_style(&o.targets[0].style), "Ranged");
    let set = planner::equipment_for_style(&s, &o, "Ranged");
    assert_eq!(set[3], Some(21012));
    assert_eq!(set[2], Some(12018));
    for (slot, id) in [(0, 11664), (4, 13072), (7, 13073), (9, 8842)] {
        assert_eq!(set[slot], Some(id));
    }
    assert_eq!(set[13], Some(21944));
    let result = combat::calculate_configured(
        s.selected().unwrap(),
        &set,
        "Ranged",
        planner::monster(8059).unwrap(),
        "",
        0,
        &o.combat,
    )
    .unwrap();
    assert!(result.dps > 0.0);
}
#[test]
fn yama_guidance_does_not_leak_into_contract_or_unrelated_groups() {
    let mut o = options();
    o.targets = vec![Target {
        id: 14176,
        style: "Slash".into(),
    }];
    assert_eq!(guidance::profile(&o).unwrap().id, "yama");
    o.targets.push(Target {
        id: 100001,
        style: "Slash".into(),
    });
    assert!(guidance::profile(&o).is_none());
}

#[test]
fn comparing_styles_preserves_the_boss_identity_and_guide_link() {
    let entry = encounters::catalog()
        .iter()
        .find(|e| e.name == "Vorkath")
        .unwrap();
    let mut selected = entry.targets.clone();
    selected[0].style = "Ranged".into();
    assert!(entry.matches(&selected));
    selected[0].style = "not a combat style".into();
    assert!(!entry.matches(&selected));
    selected[0].style = "Ranged".into();
    selected[0].id = 11778;
    assert!(!entry.matches(&selected));
}

#[test]
fn custom_gear_weights_still_compare_owned_vorkath_styles() {
    let mut o = options();
    o.recommended = Some(false);
    let selected = planner::recommend_encounter(&bank(), &o, &o.targets);
    assert_eq!(selected[0].style, "Ranged");
    assert!(!ironbound::recommendation::enabled(&o));
}

#[test]
fn vorkath_packs_crumble_runes_and_rechecks_manual_removal() {
    let mut s = bank();
    s.members[0].bank.as_mut().unwrap().extend([4696, 100]);
    for id in [8058, 8059] {
        for style in ["Stab", "Ranged"] {
            let mut o = options();
            o.targets[0] = Target {
                id,
                style: style.into(),
            };
            let plan = planner::plan(&s, &o);
            let dust = plan
                .inventory
                .iter()
                .position(|item| item.id == 4696)
                .unwrap();
            assert_eq!(plan.inventory[dust].quantity, 20);
            assert!(
                plan.inventory
                    .iter()
                    .any(|i| i.id == 562 && i.quantity == 10)
            );
            assert!(
                plan.checks
                    .iter()
                    .any(|c| c.name.contains("Crumble Undead") && c.state == Some(true))
            );
            let exportable = plan.exportable();
            o.inventory_overrides.insert(dust, 0);
            let plan = planner::plan(&s, &o);
            assert!(
                plan.checks.iter().any(
                    |check| check.name.contains("Crumble Undead") && check.state == Some(false)
                )
            );
            assert_eq!(plan.exportable(), exportable);
        }
    }
}

#[test]
fn vorkath_packs_separate_elemental_runes_and_reports_missing_stock() {
    let mut s = bank();
    let o = options();
    let missing = planner::plan(&s, &o);
    assert!(
        missing
            .warnings
            .iter()
            .any(|issue| issue.contains("Crumble Undead"))
    );
    s.members[0].bank.as_mut().unwrap().extend([557, 100]);
    let plan = planner::plan(&s, &o);
    for (id, quantity) in [(556, 20), (557, 20), (562, 10)] {
        assert!(
            plan.inventory
                .iter()
                .any(|i| i.id == id && i.quantity == quantity)
        );
    }
    assert!(
        !plan
            .warnings
            .iter()
            .any(|issue| issue.contains("Crumble Undead"))
    );
}

#[test]
fn vorkath_packs_and_exports_the_compatible_diamond_switch() {
    let mut s = bank();
    s.members[0].bank.as_mut().unwrap().extend([9243, 1000]);
    for (weapon, ruby, diamond) in [(9185, 9242, 9243), (21012, 21944, 21946)] {
        let mut o = options();
        o.targets[0].style = "Ranged".into();
        o.pin_gear("Ranged:3".into(), weapon, true);
        o.pin_gear("Ranged:13".into(), ruby, true);
        let plan = planner::plan(&s, &o);
        assert_eq!(plan.equipment[13], Some(ruby));
        let slot = plan
            .inventory
            .iter()
            .position(|item| item.id == diamond)
            .unwrap();
        assert_eq!(plan.inventory[slot].quantity, o.combat.ammo_shots);
        assert!(
            plan.checks
                .iter()
                .any(|c| c.name == "Vorkath bolt switch" && c.state == Some(true))
        );
        let exported = ironbound::export::inventory_setup(&plan, &o, "").unwrap();
        assert!(exported.contains(&format!(r#""id":{diamond},"q":100"#)));

        o.inventory_overrides.insert(slot, 0);
        let edited = planner::plan(&s, &o);
        assert!(edited.checks.iter().any(|c| c.name == "Vorkath bolt switch"
            && c.state == Some(false)
            && c.detail.contains("0/100")));
        assert!(edited.exportable());
    }
}

#[test]
fn vorkath_flags_short_bolts_and_uses_owned_protection() {
    let mut s = bank();
    s.members[0]
        .bank
        .as_mut()
        .unwrap()
        .extend([9243, 17, 2452, 1, 12913, 1]);
    let mut o = options();
    o.targets[0].style = "Ranged".into();
    o.pin_gear("Ranged:3".into(), 9185, true);
    o.pin_gear("Ranged:5".into(), 1540, true);
    o.pin_gear("Ranged:13".into(), 9242, true);
    let plan = planner::plan(&s, &o);
    assert!(
        plan.inventory
            .iter()
            .any(|item| item.id == 9243 && item.quantity == 17)
    );
    assert!(
        plan.checks
            .iter()
            .any(|c| c.name == "Vorkath bolt switch" && c.detail.contains("17/100"))
    );
    for (id, name) in [
        (2452, "Vorkath dragonfire protection"),
        (12913, "Vorkath venom protection"),
    ] {
        assert!(plan.inventory.iter().any(|item| item.id == id));
        assert!(
            plan.checks
                .iter()
                .any(|c| c.name == name && c.state == Some(true))
        );
    }
    o.pin_gear("Ranged:5".into(), 3842, true);
    assert!(
        planner::plan(&s, &o)
            .checks
            .iter()
            .any(|c| c.name == "Vorkath dragonfire protection" && c.state == Some(false))
    );
    o.targets[0].id = 6766;
    assert!(
        !planner::plan(&s, &o)
            .checks
            .iter()
            .any(|c| c.name.starts_with("Vorkath "))
    );
}
