//! Private, device-local configurations. Public sharing uses `share::Setup` instead.
use crate::{
    account::{Member, Snapshot},
    planner::Options,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub fn default_budget_caps() -> [usize; 2] {
    [4, 8]
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Saved {
    pub version: u32,
    pub snapshot: Snapshot,
    pub options: Options,
    pub pins: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub last_setup_fragment: Option<String>,
    #[serde(default)]
    pub setups: Library,
    #[serde(default = "default_budget_caps")]
    pub budget_caps: [usize; 2],
    #[serde(default)]
    pub death_risk: crate::death_risk::Settings,
}
impl Saved {
    /// Refresh from a parsed RuneLite bank table. Keep pins even if stock
    /// disappears, so the planner can use them again after a later refresh.
    pub fn replace_bank(&mut self, mut bank: Snapshot) -> (usize, bool) {
        let refresh = self.snapshot.source != "Demo" && self.snapshot.selected().is_some();
        if refresh
            && let Some(old) = self.snapshot.selected()
            && let Some(new) = bank.members.first_mut()
        {
            new.skills = old.skills.clone();
            new.level_overrides = old.level_overrides.clone();
            new.sailing_owned = old.sailing_owned.clone();
            new.last_updated = old.last_updated.clone();
            new.name = old.name.clone();
            bank.selected = old.name.clone();
        }
        self.snapshot = bank;
        self.death_risk = Default::default();
        self.options.access_override = None;
        self.options.started_barrows = None;

        if !refresh {
            self.options.clear_gear_overrides();
            self.options.switch_pool = None;
            self.options.switch_pins.clear();
            return (0, false);
        }
        self.recheck_bank_gear()
    }

    pub fn set_bank_quantity(
        &mut self,
        id: i32,
        quantity: u32,
        name: &str,
        edited_at: String,
    ) -> Result<(usize, bool), String> {
        if self.snapshot.source == "Demo" {
            let name = if name.trim().is_empty() {
                "Manual bank"
            } else {
                name.trim()
            };
            if name.len() > 30 || name == "@SHARED" {
                return Err("Enter an account name of at most 30 characters.".into());
            }
            let mut member = Member {
                name: name.into(),
                ..Default::default()
            };
            member.set_bank_quantity(id, quantity)?;
            return Ok(self.replace_bank(Snapshot {
                members: vec![member],
                selected: name.into(),
                fetched_at: edited_at,
                source: "Manual".into(),
            }));
        }
        self.snapshot
            .selected_mut()
            .ok_or("Choose an account to edit its bank.")?
            .set_bank_quantity(id, quantity)?;
        Ok(self.recheck_bank_gear())
    }

    fn recheck_bank_gear(&mut self) -> (usize, bool) {
        let observed = self.snapshot.available(self.options.shared);
        let unavailable_pins = self
            .options
            .gear_overrides
            .values()
            .filter(|&&id| id != 0 && !observed.contains_key(&id))
            .count();
        let restore_pool = self.options.switch_pool.as_ref().is_some_and(|pool| {
            let stock = crate::planner::stock_with_quest_gear(&self.snapshot, &self.options);
            pool.iter().any(|id| !stock.contains_key(id))
        });
        if restore_pool {
            self.options.switch_pool = None;
            self.options.switch_pins.clear();
        }
        (unavailable_pins, restore_pool)
    }

    pub fn parse(raw: &str) -> Result<Self, String> {
        if raw.len() > 4_000_000 {
            return Err("Account backup exceeds 4 MB.".into());
        }
        let saved: Self = serde_json::from_str(raw).map_err(|_| "Could not read saved account.")?;
        if saved.version != 1
            || saved.snapshot.selected().is_none()
            || saved.budget_caps.iter().any(|cap| *cap > 11)
        {
            return Err("This backup version or account is not supported.".into());
        }
        Snapshot::parse(
            &serde_json::to_string(&saved.snapshot).map_err(|e| e.to_string())?,
            saved.snapshot.fetched_at.clone(),
        )?;
        if !saved.death_risk.valid() {
            return Err("Risk inputs are invalid.".into());
        }
        validate_options(&saved.options)?;
        saved.setups.validate()?;
        Ok(saved)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NamedSetup {
    pub name: String,
    pub options: Options,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Library(pub Vec<NamedSetup>);
impl Library {
    pub fn validate(&self) -> Result<(), String> {
        if self.0.len() > 64 {
            return Err("Keep at most 64 named setups.".into());
        }
        for (i, entry) in self.0.iter().enumerate() {
            self.check_name(&entry.name, Some(i))?;
            validate_options(&entry.options)?;
        }
        Ok(())
    }
    fn check_name(&self, name: &str, except: Option<usize>) -> Result<String, String> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 64 || name.chars().any(char::is_control) {
            return Err("Use a setup name of 1–64 characters.".into());
        }
        if self
            .0
            .iter()
            .enumerate()
            .any(|(i, entry)| Some(i) != except && entry.name.to_lowercase() == name.to_lowercase())
        {
            return Err(
                "That name is already used. Choose another name or replace that setup.".into(),
            );
        }
        Ok(name.into())
    }
    pub fn save(&mut self, name: &str, options: &Options) -> Result<(), String> {
        if self.0.len() >= 64 {
            return Err("Keep at most 64 named setups.".into());
        }
        let name = self.check_name(name, None)?;
        validate_options(options)?;
        self.0.push(NamedSetup {
            name,
            options: options.clone(),
        });
        Ok(())
    }
    pub fn rename(&mut self, index: usize, name: &str) -> Result<(), String> {
        let name = self.check_name(name, Some(index))?;
        self.0.get_mut(index).ok_or("Setup no longer exists.")?.name = name;
        Ok(())
    }
    pub fn replace(&mut self, index: usize, options: &Options) -> Result<(), String> {
        validate_options(options)?;
        self.0
            .get_mut(index)
            .ok_or("Setup no longer exists.")?
            .options = options.clone();
        Ok(())
    }
}

pub fn validate_options(o: &Options) -> Result<(), String> {
    if !o.sailing.valid()
        || !o.huey.valid()
        || o.wilderness.as_ref().is_some_and(|kit| !kit.valid())
        || !o.combat.valid()
        || !o.simulation.valid()
        || !o.ranking.weights.valid()
        || o.food > 20
        || o.prayer_potions > 12
        || o.raid_level > 150
        || o.max_switches.is_some_and(|n| n > 11)
        || o.switch_tolerance > crate::efficient::MAX_TOLERANCE_PERCENT
        || o.damage_tolerance > crate::efficient::MAX_TOLERANCE_PERCENT
        || o.prayer_tolerance > crate::efficient::MAX_TOLERANCE_PERCENT
        || o.switch_pool.as_ref().is_some_and(|pool| {
            pool.len() > 64 || pool.iter().any(|id| crate::planner::gear(*id).is_none())
        })
        || o.switch_slots > 20
        || o.targets.len() > crate::rules::MAX_TARGETS
        || o.targets.iter().any(|t| !t.valid())
        || !(o.focus_style == "Balanced" || crate::rules::STYLES.contains(&o.focus_style.as_str()))
        || o.inventory_overrides
            .iter()
            .any(|(i, id)| *i >= 28 || *id < 0 || *id > 1_000_000)
        || o.inventory_quantities
            .iter()
            .any(|(i, q)| *i >= 28 || *q == 0 || *q > i32::MAX as u32)
        || o.phase_priorities.len() > crate::rules::MAX_TARGETS
        || o.phase_priorities
            .iter()
            .any(|(id, w)| *w > 10 || crate::planner::monster(*id).is_none())
        || o.confirmations.len() > 4
        || o.confirmations.iter().any(|(id, value)| {
            !crate::preparation::CONFIRMATIONS
                .iter()
                .any(|(key, _)| *key == id)
                || value.len() != 16
                || !value.bytes().all(|b| b.is_ascii_hexdigit())
        })
        || o.gear_overrides
            .iter()
            .chain(o.manual_gear.iter())
            .chain(o.switch_pins.iter())
            .any(|(key, id)| {
                let Some((style, slot)) = key.rsplit_once(':') else {
                    return true;
                };
                let Ok(slot) = slot.parse::<usize>() else {
                    return true;
                };
                !crate::rules::STYLES.contains(&style)
                    || slot >= 14
                    || (*id != 0
                        && crate::planner::gear(*id)
                            .is_none_or(|g| g.slot != crate::planner::SLOT_KEYS[slot]))
            })
    {
        return Err("Setup contains invalid settings. Your current account is unchanged.".into());
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveStatus {
    Pending,
    Saved,
    Unavailable,
    Unreadable,
}
impl SaveStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Pending => "Not saved yet",
            Self::Saved => "Saved on this device",
            Self::Unavailable => "Changes are not saved",
            Self::Unreadable => "Saved account could not be read",
        }
    }
}
