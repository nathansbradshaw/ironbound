use ironbound::{combat::EquipmentStats, planner::Gear, rules::Registry};
use serde::{Serialize, de::DeserializeOwned};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
    path::Path,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
type Names = BTreeMap<i32, String>;

struct Equipment {
    gear: Vec<Gear>,
    stats: Vec<EquipmentStats>,
}

impl Equipment {
    fn read(gear: &Path, stats: &Path) -> Result<Self> {
        Ok(Self {
            gear: read(gear)?,
            stats: read(stats)?,
        })
    }

    fn validate(&self) -> Result<()> {
        let gear_ids: BTreeSet<_> = self.gear.iter().map(|item| item.id).collect();
        let stats_ids: BTreeSet<_> = self.stats.iter().map(|item| item.id).collect();
        if gear_ids.len() != self.gear.len()
            || stats_ids.len() != self.stats.len()
            || gear_ids != stats_ids
            || self.gear.iter().any(|item| {
                item.id <= 0
                    || item.name.trim().is_empty()
                    || item.slot.is_empty()
                    || !ironbound::planner::SLOT_KEYS.contains(&item.slot.as_str())
            })
        {
            return Err(
                "Equipment rows must have unique IDs, valid slots and matching stats".into(),
            );
        }
        Ok(())
    }

    fn check_upstream_stats(&self, upstream: &Self) -> Result<()> {
        let stats: BTreeMap<_, _> = self.stats.iter().map(|item| (item.id, item)).collect();
        let gear: BTreeMap<_, _> = self.gear.iter().map(|item| (item.id, item)).collect();
        let different: BTreeSet<_> = upstream
            .stats
            .iter()
            .filter(|item| {
                stats.get(&item.id).is_some_and(|local| {
                    local.speed != item.speed
                        || local.category != item.category
                        || local.bonuses != item.bonuses
                        || local.offensive != item.offensive
                        || local.defensive != item.defensive
                })
            })
            .map(|item| item.id)
            .chain(
                upstream
                    .gear
                    .iter()
                    .filter(|item| {
                        gear.get(&item.id).is_some_and(|local| {
                            local.slot != item.slot || local.two_handed != item.two_handed
                        })
                    })
                    .map(|item| item.id),
            )
            .collect();
        if different.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "Changed Wiki equipment stats or slots require review for IDs {different:?}"
            )
            .into())
        }
    }
}

fn read<T: DeserializeOwned>(path: &Path) -> Result<T> {
    serde_json::from_slice(&fs::read(path)?)
        .map_err(|err| format!("{}: {err}", path.display()).into())
}

fn write<T: Serialize>(path: &Path, data: &T) -> Result<()> {
    let updated = serde_json::to_vec(data)?;
    if fs::read(path)? != updated {
        fs::write(path, updated)?;
    }
    Ok(())
}

fn register_new_equipment(local: &mut Equipment, upstream: Equipment) {
    let existing: BTreeSet<_> = local.gear.iter().map(|item| item.id).collect();
    local.gear.extend(
        upstream
            .gear
            .into_iter()
            .filter(|item| !existing.contains(&item.id)),
    );
    local.stats.extend(
        upstream
            .stats
            .into_iter()
            .filter(|item| !existing.contains(&item.id)),
    );
}

fn check_references(names: &Names, equipment: &Equipment, registry: &Registry) -> Result<()> {
    registry.validate()?;
    let missing_names: Vec<_> = equipment
        .gear
        .iter()
        .map(|item| item.id)
        .filter(|id| names.get(id).is_none_or(|name| name.trim().is_empty()))
        .collect();
    if !missing_names.is_empty() {
        return Err(format!("Equipment IDs missing a public item name {missing_names:?}").into());
    }
    let slots: BTreeMap<_, _> = equipment
        .gear
        .iter()
        .map(|item| (item.id, item.slot.as_str()))
        .collect();
    for rule in &registry.weapons {
        for id in &rule.ids {
            if slots.get(id) != Some(&"weapon") {
                return Err(
                    format!("Weapon rule ID {id} has no weapon in the item catalog").into(),
                );
            }
        }
    }
    for (name, family) in &registry.families {
        for id in &family.ammo {
            if slots.get(id) != Some(&"ammo") {
                return Err(format!("{name} ammo ID {id} is missing from the ammo slot").into());
            }
        }
        for id in &family.internal_ammo {
            if !slots.contains_key(id) {
                return Err(
                    format!("{name} internal ammo ID {id} is missing from the catalog").into(),
                );
            }
        }
    }
    Ok(())
}

fn print_coverage(equipment: &Equipment, registry: &Registry, details: bool) {
    let weapons: BTreeSet<_> = registry.weapons.iter().flat_map(|rule| &rule.ids).collect();
    let ammunition: BTreeSet<_> = registry
        .families
        .values()
        .flat_map(|family| &family.ammo)
        .collect();
    let limitations: BTreeMap<_, _> = registry
        .equipment_effects
        .iter()
        .filter(|effect| effect.effect == "unsupported")
        .flat_map(|effect| {
            effect
                .ids
                .iter()
                .map(move |id| (id, effect.reason.as_str()))
        })
        .collect();
    let mut unknown_weapons = 0;
    let mut unknown_ammo = 0;
    for item in &equipment.gear {
        let status = match item.slot.as_str() {
            "weapon" if !weapons.contains(&item.id) => {
                unknown_weapons += 1;
                Some("weapon without an attack rule")
            }
            "ammo" if !ammunition.contains(&item.id) => {
                unknown_ammo += 1;
                Some("ammo slot without a firing rule")
            }
            _ => None,
        };
        if details {
            for reason in limitations.get(&item.id).copied().into_iter().chain(status) {
                println!("{}\t{}\t{}\t{reason}", item.id, item.name, item.version);
            }
        }
    }
    println!(
        "{} weapon IDs have attack rules. {unknown_weapons} cataloged weapon IDs have no attack rule.",
        weapons.len()
    );
    println!(
        "{} ammo IDs have compatible-weapon rules. {unknown_ammo} other ammo-slot IDs include blessings and other unfired equipment.",
        ammunition.len()
    );
    println!(
        "{} equipment IDs have explicit unsupported-mechanic warnings.",
        limitations.len()
    );
}

pub(super) fn run(args: &[String], sync: bool) -> Result<()> {
    let details = args.last().is_some_and(|arg| arg == "--details");
    let inputs = if details {
        &args[..args.len() - 1]
    } else {
        args
    };
    let sources = match inputs {
        [] if !sync => None,
        [names, equipment] => Some((Path::new(names), Path::new(equipment))),
        _ => return Err("Usage: site catalog-check [runelite-names.json wiki-equipment.json] [--details] or site catalog-sync runelite-names.json wiki-equipment.json".into()),
    };
    let names_path = Path::new("assets/item-names.json");
    let gear_path = Path::new("assets/equipment.json");
    let stats_path = Path::new("assets/combat-equipment.json");
    let mut names: Names = read(names_path)?;
    let mut equipment = Equipment::read(gear_path, stats_path)?;
    equipment.validate()?;
    let registry: Registry = read(Path::new("assets/weapon-rules.json"))?;
    let icons: BTreeSet<i32> = read(Path::new("assets/item-icons.json"))?;

    if let Some((names_source, wiki_source)) = sources {
        let public_names: Names = read(names_source)?;
        let wiki = Equipment::read(wiki_source, wiki_source)?;
        wiki.validate()?;
        if public_names.len() < 20_000 || wiki.gear.len() < 4_000 {
            return Err("Provide the complete public item and equipment snapshots".into());
        }
        equipment.check_upstream_stats(&wiki)?;
        let different_names: Vec<_> = public_names
            .iter()
            .filter(|(id, name)| names.get(id) != Some(name))
            .map(|(id, _)| *id)
            .collect();
        let gear_ids: BTreeSet<_> = equipment.gear.iter().map(|item| item.id).collect();
        let missing_gear: Vec<_> = wiki
            .gear
            .iter()
            .filter(|item| !gear_ids.contains(&item.id))
            .map(|item| item.id)
            .collect();
        if sync {
            let missing_icons: Vec<_> = public_names
                .keys()
                .filter(|&&id| id > 0 && !icons.contains(&id))
                .collect();
            if !missing_icons.is_empty() {
                return Err(format!(
                    "Update the public icon snapshot first. Missing icon IDs {missing_icons:?}"
                )
                .into());
            }
            names.extend(public_names);
            register_new_equipment(&mut equipment, wiki);
            equipment.validate()?;
            check_references(&names, &equipment, &registry)?;
            write(names_path, &names)?;
            write(gear_path, &equipment.gear)?;
            write(stats_path, &equipment.stats)?;
            println!(
                "Updated {} public names and imported {} new equipment IDs. New equipment requirements need review.",
                different_names.len(),
                missing_gear.len()
            );
        } else if !different_names.is_empty() || !missing_gear.is_empty() {
            return Err(format!(
                "Public catalog drift. New or renamed RuneLite IDs {different_names:?}. Missing Wiki equipment IDs {missing_gear:?}."
            )
            .into());
        }
    }

    check_references(&names, &equipment, &registry)?;
    let missing_icons: Vec<_> = names
        .keys()
        .filter(|&&id| id > 0 && !icons.contains(&id))
        .collect();
    if !missing_icons.is_empty() {
        return Err(format!("Named item IDs missing icons {missing_icons:?}").into());
    }
    println!(
        "{} public item names, {} equipment IDs with stats, {} public icons.",
        names.len(),
        equipment.gear.len(),
        icons.len()
    );
    print_coverage(&equipment, &registry, details);
    Ok(())
}
