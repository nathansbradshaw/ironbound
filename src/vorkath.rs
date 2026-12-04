use crate::{
    account::Member,
    planner::{self, Boss, Check, Options, Packed, Plan},
    rules,
};
use std::collections::BTreeMap;

pub(crate) const POST_QUEST: i32 = 8059;
const QUEST: i32 = 8058;
const TRIP_CASTS: u32 = 10;
const DUST_RECIPE: &[(i32, u32)] = &[(4696, 2), (562, 1)];
const SINGLE_RUNES: &[(i32, u32)] = &[(556, 2), (557, 2), (562, 1)];
const RECIPES: [&[(i32, u32)]; 2] = [DUST_RECIPE, SINGLE_RUNES];
const NAME: &str = "Crumble Undead for Vorkath's spawn";
pub(crate) const BOLT_SWITCH: &str = "Vorkath bolt switch";
const BOLTS: [([i32; 2], &str, &str); 2] = [
    (
        [21944, 9242],
        "Ruby bolts (e)",
        "Ruby bolts for the opening",
    ),
    (
        [21946, 9243],
        "Diamond bolts (e)",
        "Diamond bolts for the last third",
    ),
];
const SUPER_ANTIFIRE: &[i32] = &[22209, 22212, 22215, 22218, 21978, 21981, 21984, 21987];
const ANTIFIRE: &[i32] = &[11951, 11953, 11955, 11957, 2452, 2454, 2456, 2458];
const VENOM_SUPPLIES: &[i32] = &[
    29824, 29827, 29830, 29833, 12913, 12915, 12917, 12919, 12905, 12907, 12909, 12911, 5952, 5954,
    5956, 5943, 5945, 5947, 2448, 181, 183, 2446, 175, 177,
];

fn active(options: &Options) -> bool {
    options.boss == Boss::Custom
        && options
            .targets
            .iter()
            .any(|target| [QUEST, POST_QUEST].contains(&target.id))
}

fn vorkath_set<'a>(plan: &'a Plan, options: &Options, ranged: bool) -> Option<&'a [Option<i32>]> {
    if options.boss != Boss::Custom {
        return None;
    }
    let target = options.targets.iter().find(|target| {
        [QUEST, POST_QUEST].contains(&target.id) && (!ranged || target.style == "Ranged")
    })?;
    let name = target.name();
    plan.phases
        .iter()
        .find(|phase| phase.name == name && phase.style == target.style)
        .map(|phase| phase.equipment.as_slice())
}

fn bolt_weapon(plan: &Plan, options: &Options) -> Option<(i32, Option<i32>)> {
    let set = vorkath_set(plan, options, true)?;
    let weapon = set[3]?;
    let allowed = rules::ammo_ids(weapon);
    BOLTS
        .iter()
        .all(|(ids, _, _)| ids.iter().any(|id| allowed.contains(id)))
        .then_some((weapon, set[13]))
}

fn bolt_choices(weapon: i32, ids: [i32; 2], member: &Member) -> impl Iterator<Item = i32> + '_ {
    ids.into_iter()
        .filter(move |id| rules::ammo_ids(weapon).contains(id) && planner::can_use(*id, member))
}

pub(crate) fn pack_bolts(
    plan: &mut Plan,
    options: &Options,
    member: &Member,
    owned: &BTreeMap<i32, u32>,
    allocated: &mut BTreeMap<i32, u32>,
) {
    let Some((weapon, worn)) = bolt_weapon(plan, options) else {
        return;
    };
    for (ids, _, purpose) in BOLTS {
        if worn.is_some_and(|id| bolt_choices(weapon, ids, member).any(|candidate| candidate == id))
        {
            continue;
        }
        let best = bolt_choices(weapon, ids, member)
            .map(|id| {
                let already_packed = packed_quantity(plan, id);
                let spare = owned
                    .get(&id)
                    .copied()
                    .unwrap_or_default()
                    .saturating_sub(allocated.get(&id).copied().unwrap_or_default());
                let quantity = already_packed
                    .saturating_add(spare)
                    .min(options.combat.ammo_shots);
                (id, quantity, quantity.saturating_sub(already_packed))
            })
            .max_by_key(|&(id, quantity, _)| (quantity, id));
        if let Some((id, _, extra)) = best
            && extra > 0
        {
            pack_stack(plan, allocated, id, extra, purpose);
        }
    }
}

fn packed_quantity(plan: &Plan, id: i32) -> u32 {
    plan.inventory
        .iter()
        .filter(|stack| stack.id == id)
        .fold(0, |sum: u32, stack| sum.saturating_add(stack.quantity))
}

fn pack_stack(
    plan: &mut Plan,
    allocated: &mut BTreeMap<i32, u32>,
    id: i32,
    quantity: u32,
    purpose: &str,
) {
    if let Some(stack) = plan.inventory.iter_mut().find(|stack| stack.id == id) {
        stack.quantity += quantity;
        stack.purpose.push_str(" + ");
        stack.purpose.push_str(purpose);
    } else {
        plan.inventory.push(Packed {
            id,
            quantity,
            purpose: purpose.into(),
        });
    }
    *allocated.entry(id).or_default() += quantity;
}

fn check_bolts(plan: &mut Plan, options: &Options, member: &Member) {
    let Some((weapon, _)) = bolt_weapon(plan, options) else {
        return;
    };
    let budget = options.combat.ammo_shots;
    let count = |id| {
        packed_quantity(plan, id).saturating_add(if plan.equipment[13] == Some(id) {
            budget
        } else {
            0
        })
    };
    let gaps: Vec<_> = BOLTS
        .into_iter()
        .filter_map(|(ids, label, _)| {
            let available = bolt_choices(weapon, ids, member)
                .map(count)
                .max()
                .unwrap_or(0);
            let dragon_option = if rules::ammo_ids(weapon).contains(&ids[0]) {
                " or its dragon variant"
            } else {
                ""
            };
            (available < budget)
                .then(|| format!("{label}{dragon_option} ({available}/{budget} carried)"))
        })
        .collect();
    let detail = if gaps.is_empty() {
        "Start with enchanted ruby bolts. Equip enchanted diamond bolts for the last third of the fight.".into()
    } else {
        format!(
            "For the ruby-to-diamond switch, bring {}.",
            gaps.join(" and ")
        )
    };
    plan.checks.push(Check {
        name: BOLT_SWITCH.into(),
        state: Some(gaps.is_empty()),
        detail,
    });
}

fn protection(plan: &Plan, options: &Options, member: &Member) -> Option<(bool, bool)> {
    let set = vorkath_set(plan, options, false)?;
    let shield = set[5].is_some_and(|id| {
        [1540, 11283, 11284, 21633, 21634, 22002, 22003].contains(&id)
            && planner::can_use(id, member)
    });
    let venom_helm = set[0]
        .is_some_and(|id| [12931, 13197, 13199].contains(&id) && planner::can_use(id, member));
    Some((shield, venom_helm))
}

pub(crate) fn pack_protection(
    plan: &mut Plan,
    options: &Options,
    member: &Member,
    owned: &BTreeMap<i32, u32>,
    allocated: &mut BTreeMap<i32, u32>,
) {
    let Some((shield, venom_helm)) = protection(plan, options, member) else {
        return;
    };
    for (ids, fallback, purpose) in [
        (
            SUPER_ANTIFIRE,
            if shield { ANTIFIRE } else { &[] },
            "Vorkath antifire",
        ),
        (
            if venom_helm { &[] } else { VENOM_SUPPLIES },
            &[][..],
            "Vorkath venom cure",
        ),
    ] {
        if let Some(&id) = ids.iter().chain(fallback).find(|id| {
            owned.get(id).copied().unwrap_or(0) > allocated.get(id).copied().unwrap_or(0)
        }) {
            pack_stack(plan, allocated, id, 1, purpose);
        }
    }
}

fn check_protection(plan: &mut Plan, options: &Options, member: &Member) {
    let Some((shield, venom_helm)) = protection(plan, options, member) else {
        return;
    };
    let packed = |ids: &[i32]| {
        ids.iter()
            .copied()
            .find(|&id| packed_quantity(plan, id) > 0)
    };
    let antifire = packed(SUPER_ANTIFIRE).or_else(|| shield.then(|| packed(ANTIFIRE)).flatten());
    let venom = packed(VENOM_SUPPLIES);
    plan.checks.push(Check {
        name: "Vorkath dragonfire protection".into(),
        state: Some(antifire.is_some()),
        detail: antifire.map_or_else(|| {
            if shield {
                "Bring an antifire potion to use with your dragonfire shield.".into()
            } else {
                "Bring a super antifire potion for this setup, or use a dragonfire shield with a regular antifire potion.".into()
            }
        }, planner::item_name),
    });
    plan.checks.push(Check {
        name: "Vorkath venom protection".into(),
        state: Some(venom_helm || venom.is_some()),
        detail: if venom_helm {
            "Keep the equipped serpentine helm charged.".into()
        } else if let Some(id) = venom {
            planner::item_name(id)
        } else {
            "Bring anti-venom, at least two doses of antipoison, or a charged serpentine helm."
                .into()
        },
    });
}

fn casts(recipe: &[(i32, u32)], stock: &impl Fn(i32) -> u32) -> u32 {
    recipe
        .iter()
        .map(|&(id, n)| stock(id) / n)
        .min()
        .unwrap_or(0)
}

pub(crate) fn cast_runes(stock: impl Fn(i32) -> u32) -> &'static [(i32, u32)] {
    RECIPES
        .into_iter()
        .find(|recipe| casts(recipe, &stock) > 0)
        .unwrap_or(SINGLE_RUNES)
}

pub(crate) fn pack(
    plan: &mut Plan,
    options: &Options,
    member: &Member,
    owned: &BTreeMap<i32, u32>,
    allocated: &mut BTreeMap<i32, u32>,
) {
    if !active(options) || member.level("Magic").is_none_or(|level| level < 39) {
        return;
    }
    let available = |id| {
        owned
            .get(&id)
            .copied()
            .unwrap_or(0)
            .saturating_sub(allocated.get(&id).copied().unwrap_or(0))
    };
    let by_recipe = RECIPES.map(|recipe| casts(recipe, &available).min(TRIP_CASTS));
    let index = usize::from(by_recipe[1] > by_recipe[0]);
    let count = by_recipe[index];
    if count == 0 {
        return;
    }
    for &(id, per_cast) in RECIPES[index] {
        let quantity = per_cast * count;
        pack_stack(plan, allocated, id, quantity, NAME);
    }
}

pub(crate) fn check(
    plan: &mut Plan,
    options: &Options,
    member: &Member,
    owned: &BTreeMap<i32, u32>,
    main_spell_runes: &BTreeMap<i32, u32>,
) {
    if !active(options) {
        return;
    }
    let packed = |id| {
        packed_quantity(plan, id).saturating_sub(main_spell_runes.get(&id).copied().unwrap_or(0))
    };
    let elemental_casts = packed(4696) / 2 + (packed(556) / 2).min(packed(557) / 2);
    let ready = elemental_casts.min(packed(562));
    let magic = member.level("Magic").is_some_and(|level| level >= 39);
    let detail = if !magic {
        "Confirm at least 39 Magic to cast Crumble Undead on the Standard spellbook.".into()
    } else if ready == 0 {
        let stock = |id| {
            owned
                .get(&id)
                .copied()
                .unwrap_or(0)
                .saturating_sub(main_spell_runes.get(&id).copied().unwrap_or(0))
        };
        let mut missing = Vec::new();
        if stock(562) == 0 {
            missing.push("1 chaos rune");
        }
        if stock(4696) < 2 {
            match (stock(556) < 2, stock(557) < 2) {
                (true, true) => missing.push("2 air and 2 earth runes, or 2 dust runes"),
                (true, false) => missing.push("2 air runes, or 2 dust runes"),
                (false, true) => missing.push("2 earth runes, or 2 dust runes"),
                (false, false) => {}
            }
        }
        if missing.is_empty() {
            "Pack 1 chaos rune and either 2 dust runes or 2 air plus 2 earth runes per cast.".into()
        } else {
            format!(
                "Needs {} per cast. Check your rune pouch and bank quantities.",
                missing.join(" plus ")
            )
        }
    } else {
        format!(
            "{ready} casts packed. Use the Standard spellbook and keep your Magic attack bonus above −64 when casting on the spawn."
        )
    };
    if !magic || ready == 0 {
        plan.warnings.push(format!("{NAME}. {detail}"));
    }
    plan.checks.push(Check {
        name: NAME.into(),
        state: Some(magic && ready > 0),
        detail,
    });
    check_bolts(plan, options, member);
    check_protection(plan, options, member);
}
