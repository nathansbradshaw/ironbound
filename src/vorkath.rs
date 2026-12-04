use crate::{
    account::Member,
    planner::{Boss, Check, Options, Packed, Plan},
};
use std::collections::BTreeMap;

pub(crate) const POST_QUEST: i32 = 8059;
const QUEST: i32 = 8058;
const TRIP_CASTS: u32 = 10;
const DUST_RECIPE: &[(i32, u32)] = &[(4696, 2), (562, 1)];
const SINGLE_RUNES: &[(i32, u32)] = &[(556, 2), (557, 2), (562, 1)];
const RECIPES: [&[(i32, u32)]; 2] = [DUST_RECIPE, SINGLE_RUNES];
const NAME: &str = "Crumble Undead for Vorkath's spawn";

fn active(options: &Options) -> bool {
    options.boss == Boss::Custom
        && options
            .targets
            .iter()
            .any(|target| [QUEST, POST_QUEST].contains(&target.id))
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
        if let Some(stack) = plan.inventory.iter_mut().find(|stack| stack.id == id) {
            stack.quantity += quantity;
            stack.purpose.push_str(" + Crumble Undead");
        } else {
            plan.inventory.push(Packed {
                id,
                quantity,
                purpose: NAME.into(),
            });
        }
        *allocated.entry(id).or_default() += quantity;
    }
}

pub(crate) fn check(
    plan: &mut Plan,
    options: &Options,
    member: &Member,
    main_spell_runes: &BTreeMap<i32, u32>,
) {
    if !active(options) {
        return;
    }
    let packed = |id| {
        plan.inventory
            .iter()
            .filter(|stack| stack.id == id)
            .fold(0u32, |sum, stack| sum.saturating_add(stack.quantity))
            .saturating_sub(main_spell_runes.get(&id).copied().unwrap_or(0))
    };
    let elemental_casts = packed(4696) / 2 + (packed(556) / 2).min(packed(557) / 2);
    let ready = elemental_casts.min(packed(562));
    let magic = member.level("Magic").is_some_and(|level| level >= 39);
    let detail = if !magic {
        "Confirm at least 39 Magic to cast Crumble Undead on the Standard spellbook.".into()
    } else if ready == 0 {
        "Pack 1 chaos rune and either 2 dust runes or 2 air plus 2 earth runes per cast. Check your rune pouch and bank quantities.".into()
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
}
