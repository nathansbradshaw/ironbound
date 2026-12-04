//! Encounter policy: reviewed roles first; compare supported attack windows,
//! not normalized unrelated stats. Tolerances are planner policy, not Wiki claims.
use crate::{
    account::Member,
    planner::{self, Boss, Options},
};
use std::collections::BTreeMap;

// Use stocked, ordinary ammo when the expected kill time is close. Ruby
// procs fall with target HP and spend the player's HP as well.
pub(crate) const SLAYER_TIME_TOLERANCE: f64 = 1.10;

pub(crate) fn ammo_preference(ammo: Option<i32>) -> u8 {
    use crate::rules::AmmoEffect;
    match ammo.map(crate::rules::ammunition) {
        None | Some(AmmoEffect::None | AmmoEffect::Seeking) => 0,
        Some(AmmoEffect::Ruby) => 2,
        _ => 1,
    }
}

pub fn enabled(o: &Options) -> bool {
    o.recommended
        .unwrap_or(o.ranking.weights == crate::ranking::Weights::default())
}
pub fn targets(o: &Options) -> Vec<(i32, &str)> {
    match o.boss {
        Boss::Toa => vec![
            (11778, "Melee"),
            (11719, "Melee"),
            (11730, "Ranged"),
            (11789, "Magic"),
            (11789, "Ranged"),
            (11789, "Melee"),
        ],
        Boss::Barrows => vec![
            (1673, "Magic"),
            (1674, "Magic"),
            (1676, "Magic"),
            (1677, "Magic"),
            (1675, "Magic"),
            (1672, "Ranged"),
        ],
        Boss::Custom => o.targets.iter().map(|t| (t.id, t.style.as_str())).collect(),
    }
}
#[derive(Clone, Copy)]
pub struct Assessment {
    pub time: f64,
    pub damage: Option<f64>,
    pub coverage: usize,
}
pub fn assess(
    m: &Member,
    set: &[Option<i32>],
    style: &str,
    o: &Options,
    owned: &BTreeMap<i32, u32>,
) -> Option<Assessment> {
    let mut time = 0.0;
    let mut damage = 0.0;
    let mut coverage = 0;
    let mut complete = true;
    let titan_adds = style == "Magic" && crate::royal_titans::active(o);
    let routine_ranged = style == "Ranged" && crate::slayer::routine_ranged(o);
    for (id, _) in targets(o).into_iter().filter(|(_, s)| *s == style) {
        let Some(target) = planner::monster(id) else {
            complete = false;
            continue;
        };
        let titan_add = titan_adds && crate::royal_titans::element(id).is_some();
        let spell = if titan_add {
            let Some(spell) = crate::royal_titans::spell_for_add(m, set, owned, &o.combat, id)
            else {
                complete = false;
                continue;
            };
            spell
        } else {
            crate::rules::spell_name_for_target(m, set, owned, &o.combat, target, o.raid_level)
        };
        let Ok(mut out) = crate::combat::calculate_configured(
            m,
            set,
            style,
            target,
            spell,
            o.raid_level,
            &o.combat,
        ) else {
            complete = false;
            continue;
        };
        let mut attack_set = set.to_vec();
        for weapon in crate::guidance::phase_weapon_ids(o, id) {
            if o.gear_overrides.contains_key(&format!("{style}:3"))
                || owned.get(&weapon).copied().unwrap_or(0) == 0
                || !planner::can_use(weapon, m)
            {
                continue;
            }
            let mut phase = set.to_vec();
            phase[3] = Some(weapon);
            if planner::gear(weapon).is_some_and(|g| g.two_handed) {
                phase[5] = None;
            }
            if let Ok(candidate) = crate::combat::calculate_configured(
                m,
                &phase,
                style,
                target,
                crate::rules::spell_name_for_target(
                    m,
                    &phase,
                    owned,
                    &o.combat,
                    target,
                    o.raid_level,
                ),
                o.raid_level,
                &o.combat,
            ) {
                if candidate.dps > out.dps {
                    out = candidate;
                    attack_set = phase;
                }
            }
        }
        let incoming = crate::defence::profile(id)
            .filter(|p| p.automatic)
            .and_then(|_| {
                crate::defence::attacks(target)
                    .first()
                    .and_then(|a| crate::defence::estimate(m, set, target, a, &o.combat).ok())
            });
        let net = out.dps
            - incoming
                .as_ref()
                .filter(|r| r.healing_modelled)
                .map(|r| r.healing_per_second)
                .unwrap_or(0.0);
        if net <= 0.0 {
            return None;
        }
        let weight = o.phase_priorities.get(&id).copied().unwrap_or(1).min(10) as f64;
        let progress = crate::encounters::progress_hp(id, style)
            .unwrap_or_else(|| target.skills.get("hp").copied().unwrap_or(100) as f64);
        let finite = (routine_ranged
            || crate::huey::is_tail(id)
            || crate::rules::base_style(style) == "Ranged"
                && (out.burn.is_some() || crate::attack_budget::eclipse_available(m, owned, o)))
            && incoming
                .as_ref()
                .is_none_or(|r| r.healing_per_second == 0.0);
        let duration = if titan_add {
            let Ok(hp) = crate::combat::current_target_hp(target, o.raid_level, &o.combat) else {
                continue;
            };
            let Ok(timing) = crate::attack_budget::for_hp(&out, hp, 0) else {
                continue;
            };
            timing.seconds
        } else if finite {
            let budget = if crate::encounters::window(id).is_some_and(|w| w.hp_scaling.is_some()) {
                crate::attack_budget::for_dynamic_window(
                    m,
                    &attack_set,
                    style,
                    target,
                    crate::rules::spell_name_for_target(
                        m,
                        &attack_set,
                        owned,
                        &o.combat,
                        target,
                        o.raid_level,
                    ),
                    o,
                )
            } else {
                crate::attack_budget::for_window(target, &out, o, &attack_set)
            };
            match budget {
                Ok(b) => b.seconds,
                Err(_) if out.burn.is_some() => return None,
                Err(_) => crate::yama::window_attack_time(id, &out).unwrap_or(progress / net),
            }
        } else {
            crate::yama::window_attack_time(id, &out).unwrap_or(progress / net)
        } * weight;
        time += duration;
        coverage += 1;
        if let Some(r) = incoming {
            damage += r.damage_per_second * duration;
        } else {
            complete = false;
        }
    }
    (coverage > 0).then_some(Assessment {
        time,
        damage: complete.then_some(damage),
        coverage,
    })
}
/// Pick one competitive set. Known normal-attack models prefer less damage
/// within15% of the fastest set; partial models allow only3% for gear-role quality
/// and free prayer/defence gains. Unknown DPS preserves the reviewed seed.
pub fn choose(
    trials: &[Vec<Option<i32>>],
    style: &str,
    m: &Member,
    o: &Options,
    owned: &BTreeMap<i32, u32>,
) -> usize {
    let rows: Vec<_> = trials
        .iter()
        .map(|s| assess(m, s, style, o, owned))
        .collect();
    let coverage = rows.iter().flatten().map(|r| r.coverage).max().unwrap_or(0);
    if coverage == 0 {
        return 0;
    }
    let fastest = rows
        .iter()
        .flatten()
        .filter(|r| r.coverage == coverage)
        .map(|r| r.time)
        .fold(f64::INFINITY, f64::min);
    let full = rows
        .iter()
        .flatten()
        .filter(|r| r.coverage == coverage)
        .all(|r| r.damage.is_some());
    let routine_ranged = style == "Ranged" && crate::slayer::routine_ranged(o);
    let tolerance = if routine_ranged {
        SLAYER_TIME_TOLERANCE
    } else if full {
        1.15
    } else if crate::guidance::profile(o).is_some() {
        1.03
    } else {
        1.0 + 1e-9
    };
    let mut best = None;
    for (i, row) in rows.iter().enumerate() {
        let Some(row) = row else { continue };
        if row.coverage != coverage || row.time > fastest * tolerance {
            continue;
        }
        let quality = crate::guidance::quality(style, &trials[i], o);
        let prayer = crate::prayer::bonus(&trials[i]);
        let defence = crate::ranking::equipment_metrics(&trials[i], None, o.ranking.defence)
            .defence
            .unwrap_or(0.0);
        let useful_prayer = crate::prayer::drain_per_minute(0, &o.combat) > 0.0;
        let prayer_tradeoff = useful_prayer && crate::guidance::profile(o).is_some();
        let key = (
            if routine_ranged {
                ammo_preference(trials[i][13])
            } else {
                0
            },
            quality,
            if full {
                row.damage.unwrap_or(f64::INFINITY)
            } else {
                0.0
            },
            if prayer_tradeoff { -prayer } else { 0 },
            // The Slayer ammo tolerance should not make raw armour bonuses
            // outweigh a faster setup when incoming damage is unavailable.
            if routine_ranged && !full {
                row.time
            } else {
                0.0
            },
            -defence,
            row.time,
            -prayer,
        );
        if best.as_ref().is_none_or(|(_, k)| key < *k) {
            best = Some((i, key));
        }
    }
    best.map(|(i, _)| i).unwrap_or(0)
}
pub fn cost(
    m: &Member,
    set: &[Option<i32>],
    reference: &[Option<i32>],
    style: &str,
    o: &Options,
    owned: &BTreeMap<i32, u32>,
) -> Option<f64> {
    let a = assess(m, set, style, o, owned)?;
    let b = assess(m, reference, style, o, owned)?;
    if a.coverage < b.coverage {
        return None;
    }
    if let (Some(d), Some(base)) = (a.damage, b.damage) {
        if a.time > b.time * 1.15 {
            return None;
        }
        Some(b.time * d / base.max(0.000001))
    } else {
        Some(a.time)
    }
}
pub fn summary(o: &Options) -> &'static str {
    if !enabled(o) {
        "Custom priorities"
    } else if crate::slayer::routine_ranged(o) {
        "Recommended · practical Slayer ammo"
    } else if crate::guidance::profile(o).is_some() {
        "Recommended · encounter gear roles"
    } else {
        "Recommended · combat baseline"
    }
}
