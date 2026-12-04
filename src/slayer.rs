//! Task settings and explanations share the calculator's eligibility/effect rules.
use crate::{
    account::Member,
    defence::Settings,
    effects, encounters,
    planner::{self, Check, Monster, Options, Packed, Plan},
    rules,
};
use std::collections::BTreeMap;

pub const SHAMANS: &[i32] = &[6766, 8565];
pub const DUST_DEVILS: &[i32] = &[423, 7249, 11238];
pub const BASILISK_KNIGHTS: &[i32] = &[9293];
pub const GARGOYLES: &[i32] = &[412, 1543];
pub const GARGOYLE_TOOLS: &[i32] = &[4162, 21742, 21754];
pub const SHAMAN_ANTIPOISON: &[i32] = &[
    29824, 29827, 29830, 29833, 12913, 12915, 12917, 12919, 12905, 12907, 12909, 12911, 5952, 5954,
    5956, 5958, 5943, 5945, 5947, 5949, 2448, 181, 183, 185, 2446, 175, 177, 179, 10925, 10927,
    10929, 10931,
];
const SHAYZIEN: [(usize, i32); 5] = [(0, 13379), (4, 13381), (7, 13380), (9, 13377), (10, 13378)];

pub struct Encounter {
    pub name: &'static str,
    pub guide: &'static str,
    pub baseline: Option<(i32, &'static str)>,
    pub styles: &'static [&'static str],
    pub level: u32,
    pub search_terms: &'static str,
    pub note: &'static str,
}

pub const ENCOUNTERS: &[Encounter] = &[
    Encounter {
        name: "Lizardman shaman",
        guide: "Lizardman_shaman/Strategies",
        baseline: Some((6766, "Ranged")),
        styles: &["Ranged", "Melee"],
        level: 0,
        search_terms: "lizard shaman lizardmen dragon warhammer",
        note: "Farm the dragon warhammer. Wear tier 5 Shayzien protection and bring a poison cure. Canyon and the Temple can be used off task. The Settlement caves require a Lizardmen task. The cannon is a Canyon option.",
    },
    Encounter {
        name: "Basilisk Knights",
        guide: "Basilisk_Knight/Strategies",
        baseline: Some((9293, "Ranged")),
        styles: &["Ranged", "Melee", "Magic"],
        level: 60,
        search_terms: "basilisk knight basilisk jaw neitiznot faceguard",
        note: "Farm the basilisk jaw for a Neitiznot faceguard. Wear a mirror shield or V's shield and use a one-handed weapon. The Fremennik Exiles is required. The jaw is more common on a Basilisk task.",
    },
    Encounter {
        name: "Dust devils",
        guide: "Slayer_task/Dust_devils",
        baseline: Some((7249, "Magic")),
        styles: &["Magic", "Melee"],
        level: 65,
        search_terms: "dust devil catacombs",
        note: "Catacombs baseline. Wear a facemask or Slayer helmet. A Slayer assignment requires starting Desert Treasure I. Single-target damage estimates exclude grouping, bursting and barrage splash damage.",
    },
    Encounter {
        name: "Gargoyles",
        guide: "Slayer_task/Gargoyles",
        baseline: Some((412, "Crush")),
        styles: &["Melee"],
        level: 75,
        search_terms: "gargoyle slayer tower granite maul",
        note: "Slayer Tower upstairs baseline. Bring a finishing hammer. Check Priest in Peril access and bring nose protection if travelling past aberrant spectres. Finisher timing and superiors are outside the damage estimate.",
    },
    Encounter {
        name: "Kurasks",
        guide: "Slayer_task/Kurask",
        baseline: None,
        styles: &["Melee", "Ranged", "Magic"],
        level: 70,
        search_terms: "kurask",
        note: "Use a leaf-bladed weapon, supported broad ammunition or Magic Dart. Check Slayer access and task location separately.",
    },
    Encounter {
        name: "Turoths",
        guide: "Slayer_task/Turoth",
        baseline: None,
        styles: &["Melee", "Ranged", "Magic"],
        level: 55,
        search_terms: "turoth",
        note: "Use a leaf-bladed weapon, supported broad ammunition or Magic Dart. Check Slayer access and task location separately.",
    },
];

pub fn encounter(name: &str) -> Option<&'static Encounter> {
    ENCOUNTERS.iter().find(|entry| entry.name == name)
}

pub fn targets_any(options: &Options, ids: &[i32]) -> bool {
    options.boss == planner::Boss::Custom
        && options
            .targets
            .iter()
            .any(|t| ids.contains(&encounters::source_npc_id(t.id)))
}

/// One ammunition setup serves every target using Ranged. Keep boss ammo
/// eligible at full priority when that style is also needed for a boss.
pub(crate) fn routine_ranged(options: &Options) -> bool {
    if options.boss != planner::Boss::Custom {
        return false;
    }
    let mut targets = options
        .targets
        .iter()
        .filter(|target| target.style == "Ranged");
    let ordinary = |target: &planner::Target| {
        let id = encounters::source_npc_id(target.id);
        SHAMANS.contains(&id)
            || BASILISK_KNIGHTS.contains(&id)
            || DUST_DEVILS.contains(&id)
            || GARGOYLES.contains(&id)
    };
    targets.next().is_some_and(ordinary) && targets.all(ordinary)
}

fn is_slayer_helmet(id: i32) -> bool {
    planner::gear(id)
        .is_some_and(|g| g.slot == "head" && g.name.to_ascii_lowercase().contains("slayer helmet"))
}

pub fn gear_requirement(target: i32, slot: usize, settings: &Settings) -> Option<&'static str> {
    let id = encounters::source_npc_id(target);
    if SHAMANS.contains(&id) {
        let (_, item) = SHAYZIEN.iter().find(|(index, _)| *index == slot)?;
        return Some(match item {
            13379 if settings.shayzien_helmet => "Shayzien helm (5) or Slayer helmet",
            13379 => "Shayzien helm (5)",
            13381 => "Shayzien body (5)",
            13380 => "Shayzien greaves (5)",
            13377 => "Shayzien gloves (5)",
            _ => "Shayzien boots (5)",
        });
    }
    if slot == 5 && BASILISK_KNIGHTS.contains(&id) {
        return Some("Mirror shield or V's shield");
    }
    (slot == 0 && DUST_DEVILS.contains(&id)).then_some("Facemask or Slayer helmet")
}

pub fn satisfies_gear(target: i32, slot: usize, item: i32, settings: &Settings) -> bool {
    let id = encounters::source_npc_id(target);
    if SHAMANS.contains(&id)
        && let Some((_, required)) = SHAYZIEN.iter().find(|(index, _)| *index == slot)
    {
        return item == *required
            || slot == 0 && settings.shayzien_helmet && is_slayer_helmet(item);
    }
    if slot == 5 && BASILISK_KNIGHTS.contains(&id) {
        return matches!(item, 4156 | 24265 | 24266);
    }
    slot != 0 || !DUST_DEVILS.contains(&id) || item == 4164 || is_slayer_helmet(item)
}

pub(crate) fn protected_slot(options: &Options, style: &str, slot: usize) -> bool {
    options.boss == planner::Boss::Custom
        && options
            .targets
            .iter()
            .any(|t| t.style == style && gear_requirement(t.id, slot, &options.combat).is_some())
}

pub(crate) fn fits_protected_setup(options: &Options, style: &str, slot: usize, id: i32) -> bool {
    if options.boss != planner::Boss::Custom {
        return true;
    }
    if slot == 3 && planner::is_two_handed(id) && protected_slot(options, style, 5) {
        return false;
    }
    options
        .targets
        .iter()
        .filter(|target| target.style == style)
        .all(|target| satisfies_gear(target.id, slot, id, &options.combat))
}

/// Add automatic protection constraints to the transient planner options.
/// Explicit pins take precedence and are reviewed against the final outfit.
pub(crate) fn protect(options: &mut Options, member: &Member, owned: &BTreeMap<i32, u32>) {
    if !targets_any(options, SHAMANS)
        && !targets_any(options, DUST_DEVILS)
        && !targets_any(options, BASILISK_KNIGHTS)
    {
        return;
    }
    for style in rules::STYLES {
        let targets: Vec<_> = options
            .targets
            .iter()
            .filter(|t| t.style == style)
            .collect();
        for slot in [0, 4, 5, 7, 9, 10] {
            let key = format!("{style}:{slot}");
            if options.gear_overrides.contains_key(&key)
                || !targets
                    .iter()
                    .any(|t| gear_requirement(t.id, slot, &options.combat).is_some())
            {
                continue;
            }
            let prefer_task_bonus = targets.iter().any(|t| on_task(&options.combat, t.id));
            let chosen = owned
                .keys()
                .copied()
                .filter(|id| {
                    targets
                        .iter()
                        .all(|t| satisfies_gear(t.id, slot, *id, &options.combat))
                })
                .filter(|id| planner::can_use(*id, member))
                .max_by_key(|id| {
                    let bonus = slot == 0
                        && prefer_task_bonus
                        && is_slayer_helmet(*id)
                        && rules::equipment_effect(
                            *id,
                            if rules::base_style(style) == "Melee" {
                                "slayer_melee"
                            } else {
                                "slayer_imbued"
                            },
                        );
                    // Off task, prefer the encounter's default headgear when it is owned.
                    let default_head = *id == 13379 || *id == 4164;
                    let upgraded_shield = matches!(*id, 24265 | 24266);
                    (bonus, default_head, upgraded_shield, std::cmp::Reverse(*id))
                });
            if let Some(id) = chosen {
                options.gear_overrides.insert(key, id);
            }
        }
    }
}

pub fn missing_gear(
    target: i32,
    equipment: &[Option<i32>],
    settings: &Settings,
) -> Vec<&'static str> {
    [0, 4, 5, 7, 9, 10]
        .into_iter()
        .filter_map(|slot| {
            let requirement = gear_requirement(target, slot, settings)?;
            let has_piece = equipment
                .get(slot)
                .copied()
                .flatten()
                .is_some_and(|id| satisfies_gear(target, slot, id, settings));
            (!has_piece).then_some(requirement)
        })
        .collect()
}

pub fn level_requirement(target: i32) -> Option<u32> {
    let id = encounters::source_npc_id(target);
    if DUST_DEVILS.contains(&id) {
        Some(65)
    } else if BASILISK_KNIGHTS.contains(&id) {
        Some(60)
    } else if GARGOYLES.contains(&id) {
        Some(75)
    } else {
        None
    }
}

pub(crate) fn pack_supplies(
    plan: &mut Plan,
    options: &Options,
    owned: &BTreeMap<i32, u32>,
    allocated: &mut BTreeMap<i32, u32>,
) {
    for (targets, items, purpose) in [
        (SHAMANS, SHAMAN_ANTIPOISON, "Shaman poison protection"),
        (GARGOYLES, GARGOYLE_TOOLS, "Gargoyle finisher"),
    ] {
        if !targets_any(options, targets) || carries_supply(plan, items) {
            continue;
        }
        if let Some(id) = items.iter().copied().find(|id| {
            owned.get(id).copied().unwrap_or(0) > allocated.get(id).copied().unwrap_or(0)
        }) {
            plan.inventory.push(Packed {
                id,
                quantity: 1,
                purpose: purpose.into(),
            });
            *allocated.entry(id).or_default() += 1;
        }
    }
}

fn carries_supply(plan: &Plan, items: &[i32]) -> bool {
    plan.equipment.iter().flatten().any(|id| items.contains(id))
        || plan
            .inventory
            .iter()
            .any(|item| item.quantity > 0 && items.contains(&item.id))
}

pub(crate) fn check_plan(plan: &mut Plan, options: &Options, member: &Member) {
    if options.boss != planner::Boss::Custom {
        return;
    }
    let mut shaman_armour = true;
    for (target, phase) in options
        .targets
        .iter()
        .filter(|t| t.valid())
        .zip(&plan.phases)
    {
        let missing = missing_gear(target.id, &phase.equipment, &options.combat);
        if SHAMANS.contains(&encounters::source_npc_id(target.id)) {
            shaman_armour &= missing.is_empty();
        }
        if !missing.is_empty() {
            plan.missing.push(format!(
                "{} protection needs {}.",
                phase.name,
                missing.join(", ")
            ));
        }
        if let Some(level) = level_requirement(target.id) {
            let actual = member.level("Slayer");
            if !actual.is_some_and(|n| n >= level) {
                plan.missing.push(match actual {
                    Some(actual) => format!(
                        "{} requires {level} Slayer. Your level is {actual}.",
                        phase.name
                    ),
                    None => format!(
                        "Enter your Slayer level to check the {level} Slayer requirement for {}.",
                        phase.name
                    ),
                });
            }
        }
    }
    if targets_any(options, SHAMANS) {
        plan.checks.push(Check {
            name: "Shayzien acid protection".into(),
            state: Some(shaman_armour),
            detail: "Wear all five tier 5 pieces. A Slayer helmet substitutes for the tier 5 helm only after Captain Cleive unlocks its protection.".into(),
        });
        let packed = carries_supply(plan, SHAMAN_ANTIPOISON);
        plan.checks.push(Check {
            name: "Shaman poison protection".into(),
            state: Some(packed),
            detail: "Shayzien protection blocks the acid hit but you can still be poisoned. Carry an antipoison, antivenom or equivalent.".into(),
        });
        if !packed {
            plan.missing
                .push("Pack a poison cure for Lizardman shamans.".into());
        }
        plan.warnings.push("Lizardman shamans: use Protect from Missiles at range and dodge jumps and purple spawns. Canyon cannon damage and special attacks are outside the estimates. The Settlement caves require a Lizardmen task.".into());
    }
    if targets_any(options, GARGOYLES) && !carries_supply(plan, GARGOYLE_TOOLS) {
        plan.missing.push(
            "Pack a rock hammer, rock thrownhammer or granite hammer to finish gargoyles.".into(),
        );
    }
    if targets_any(options, BASILISK_KNIGHTS) {
        let quest = member.quest("The Fremennik Exiles").map(|state| state == 2);
        plan.checks.push(Check {
            name: "The Fremennik Exiles".into(),
            state: quest,
            detail: "Quest completion is needed to fight Basilisk Knights in Jormungand's Prison."
                .into(),
        });
        if quest == Some(false) {
            plan.missing
                .push("Complete The Fremennik Exiles to fight Basilisk Knights.".into());
        }
        plan.warnings.push("Basilisk Knights require The Fremennik Exiles. A Basilisk task improves the jaw drop rate. The gaze, special attacks and the effect of weapon speed on incoming attacks are outside the estimate.".into());
    }
}

pub fn set_task(settings: &mut Settings, target: i32, on_task: bool) {
    let target = encounters::source_npc_id(target);
    settings
        .slayer_targets
        .retain(|id| encounters::source_npc_id(*id) != target);
    if on_task && encounters::slayer_eligible(target) {
        settings.slayer_targets.insert(target);
    } else {
        settings.slayer_targets.remove(&target);
    }
}

pub fn on_task(settings: &Settings, target: i32) -> bool {
    let target = encounters::source_npc_id(target);
    settings
        .slayer_targets
        .iter()
        .any(|id| encounters::source_npc_id(*id) == target)
}

pub fn bonus_note(
    settings: &Settings,
    target: &Monster,
    set: &[Option<i32>],
    style: &str,
) -> &'static str {
    if !encounters::slayer_eligible(target.id) {
        return "This target cannot receive a Slayer task bonus.";
    }
    if !on_task(settings, target.id) {
        return "Off task · no Slayer bonus. On task reranks owned gear with eligible helmet and mask bonuses.";
    }
    let style = rules::base_style(style);
    if let Some(bonus) = effects::target_bonus(set, style, target, settings) {
        if bonus.slayer_task {
            return if style == "Melee" {
                "Slayer bonus active · +16.67% melee accuracy and damage."
            } else {
                "Slayer bonus active · +15% accuracy and damage from your imbued helmet or mask."
            };
        }
        return "On task · Salve takes priority for this style; Slayer and Salve bonuses do not stack.";
    }
    if style != "Melee" && rules::equipped_effect(set, "slayer_melee") {
        "On task · Ranged and Magic need an imbued Slayer helmet or black mask for the bonus."
    } else {
        "On task · equip an eligible Slayer helmet or black mask to receive the bonus."
    }
}
