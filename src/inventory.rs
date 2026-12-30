//! Local bank item grouping. Unknown names remain available in Other.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Category {
    Food,
    Potions,
    Equipment,
    Runes,
    Ammunition,
    Teleports,
    Tools,
    Other,
}
impl Category {
    pub const ALL: [Self; 8] = [
        Self::Food,
        Self::Potions,
        Self::Equipment,
        Self::Runes,
        Self::Ammunition,
        Self::Teleports,
        Self::Tools,
        Self::Other,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Food => "Food",
            Self::Potions => "Potions",
            Self::Equipment => "Equipment",
            Self::Runes => "Runes",
            Self::Ammunition => "Ammunition",
            Self::Teleports => "Teleports",
            Self::Tools => "Tools",
            Self::Other => "Other",
        }
    }
}
pub(crate) fn public_names() -> &'static std::collections::BTreeMap<i32, String> {
    static NAMES: std::sync::OnceLock<std::collections::BTreeMap<i32, String>> =
        std::sync::OnceLock::new();
    NAMES.get_or_init(|| {
        serde_json::from_str(include_str!("../assets/item-names.json")).expect("public item names")
    })
}
pub fn public_name(id: i32) -> Option<String> {
    public_names().get(&id).cloned()
}

// This is a prefilter. The bank editor ranks exact, prefix and substring
// matches using the current account's display name and the public alias.
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) fn bank_candidates(
    query: &str,
    member: Option<&crate::account::Member>,
    quantities: &std::collections::BTreeMap<i32, u32>,
) -> Vec<i32> {
    static INDEX: std::sync::OnceLock<Vec<(i32, String)>> = std::sync::OnceLock::new();
    let names = public_names();
    let index = INDEX.get_or_init(|| {
        names
            .iter()
            .map(|(&id, name)| {
                let mut searchable = name.to_lowercase();
                if let Some(g) = crate::planner::gear(id).filter(|g| !g.version.is_empty()) {
                    searchable.push('\n');
                    searchable.push_str(&format!("{} ({})", g.name, g.version).to_lowercase());
                }
                (id, searchable)
            })
            .collect()
    });
    let mut ids: Vec<_> = index
        .iter()
        .filter(|(_, text)| text.contains(query))
        .map(|&(id, _)| id)
        .collect();
    // Imported aliases are private and can change independently of the catalog.
    if let Some(member) = member {
        ids.extend(member.item_names.iter().filter_map(|(&id, name)| {
            (name.to_lowercase().contains(query) && names.contains_key(&id)).then_some(id)
        }));
        ids.sort_unstable();
        ids.dedup();
    }
    ids.extend(
        quantities
            .keys()
            .filter(|id| !names.contains_key(id))
            .copied(),
    );
    ids
}

#[test]
fn bank_candidates_preserve_aliases_and_uncatalogued_stock() {
    let mut member = crate::account::Member::default();
    member.item_names.insert(4151, "Private Whip Alias".into());
    let quantities = [(4151, 1), (999_999, 2)].into();
    let search = |query| bank_candidates(query, Some(&member), &quantities);
    assert!(search("abyssal").contains(&4151));
    assert!(search("private whip").contains(&4151));
    assert_eq!(search("whip").iter().filter(|&&id| id == 4151).count(), 1);
    assert!(search("unknown").contains(&999_999));
    assert!(!bank_candidates("private whip", None, &quantities).contains(&4151));
    let gear = crate::planner::equipment()
        .iter()
        .find(|g| !g.version.is_empty() && public_names().contains_key(&g.id))
        .unwrap();
    assert!(search(&format!("{} ({})", gear.name, gear.version).to_lowercase()).contains(&gear.id));
}

pub fn category(id: i32, name: &str) -> Category {
    let n = name.to_lowercase();
    if n.ends_with(" rune") || n.ends_with(" runes") {
        return Category::Runes;
    }
    if [
        "potion",
        "brew",
        "restore",
        "antipoison",
        "anti-venom",
        "antidote",
        "sanfew",
        "serum",
        "combat mix",
        "energy mix",
        "stamina mix",
        " mix(",
        "antifire",
        "magic essence",
        "remedy",
        "balm",
        "guthix rest",
    ]
    .iter()
    .any(|v| n.contains(v))
        || (n.starts_with("super ")
            && ["(1)", "(2)", "(3)", "(4)"]
                .iter()
                .any(|dose| n.ends_with(dose)))
    {
        return Category::Potions;
    }
    if n.contains("teleport") || n.ends_with(" tablet") {
        return Category::Teleports;
    }
    if crate::supplies::food(id).is_some() {
        return Category::Food;
    }
    if n.contains("pickaxe")
        || n.ends_with(" axe")
        || [
            "spade",
            "hammer",
            "chisel",
            "tinderbox",
            "knife",
            "rope",
            "pestle and mortar",
        ]
        .contains(&n.as_str())
    {
        return Category::Tools;
    }
    if let Some(gear) = crate::planner::gear(id) {
        return if gear.slot == "ammo" && !n.contains("blessing") {
            Category::Ammunition
        } else {
            Category::Equipment
        };
    }
    if ["bolt", "arrow", "dart", "javelin", "chinchompa"]
        .iter()
        .any(|v| n.contains(v))
    {
        return Category::Ammunition;
    }
    if !n.starts_with("raw ")
        && !n.contains("uncooked")
        && !n.contains("burnt")
        && !n.contains("dough")
        && ([
            "shark",
            "cooked karambwan",
            "lobster",
            "swordfish",
            "tuna",
            "trout",
            "salmon",
            "monkfish",
            "anglerfish",
            "manta ray",
            "sea turtle",
            "dark crab",
            "bass",
            "sardine",
            "herring",
            "pike",
            "shrimps",
            "anchovies",
            "bread",
            "stew",
            "curry",
            "banana",
            "orange",
            "pineapple",
            "peach",
        ]
        .contains(&n.as_str())
            || ["pie", "pizza", "cake", "potato"]
                .iter()
                .any(|v| n.contains(v)))
    {
        return Category::Food;
    }
    Category::Other
}
