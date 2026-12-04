# Item catalog coverage

Ironbound uses RuneLite's public item IDs, names and icons to show bank items. The Wiki calculator supplies equipment slots, variants and base combat stats. The weapon registry separately supplies usable attack styles, ammo compatibility and modeled effects. A named, wearable weapon can therefore appear in your bank or gear picker while still missing from automatic gear recommendations.

The 3 December 2026 audit matched every named ID in [RuneLite's 1 December snapshot](https://github.com/runelite/static.runelite.net/tree/92945c767b0fd557e8986ed24e631f871669f010/cache/item) and all 5,100 equipment IDs and their base stats in the [Wiki calculator's 23 November snapshot](https://github.com/weirdgloop/osrs-dps-calc/blob/69eb3b45194c34c35a7f6aa976baea4f9b925ac4/cdn/json/equipment.json). Ironbound keeps four legacy names that RuneLite currently omits. Recent game items can enter the client cache before equipment details reach the Wiki export.

The matching snapshots establish item and stat coverage. The audit also lists weapon IDs with no attack rule, including cosmetic items, broken variants and specialized weapons. Review the item's wear and charge requirements, legal ammo and unique mechanics before enabling automatic selection. Retain distinct IDs for each exact variant.

## Refresh and check

Run these commands from the repository root. Use the same RuneLite revision for names and icons. Save the full RuneLite `cache/item/names.json` and Wiki `cdn/json/equipment.json` to `.local` using the pinned URLs above or newer revisions.

```sh
cargo run --locked --bin site -- catalog-check .local/runelite-names.json .local/wiki-equipment.json
cargo run --locked --bin site -- assets-inventory 92945c767b0fd557e8986ed24e631f871669f010
cargo run --locked --bin site -- catalog-sync .local/runelite-names.json .local/wiki-equipment.json
cargo run --locked --bin site -- catalog-check .local/runelite-names.json .local/wiki-equipment.json --details
```

The first check reports new or renamed RuneLite IDs and missing Wiki equipment. Sync preserves existing IDs and requirements and adds new equipment with unconfirmed requirements. Both commands require review when existing Wiki stats or slots change. The source-free check runs in each site build and verifies the bundled names, icons, equipment rows and weapon and ammo references. `--details` lists individual unregistered weapon and ammo-slot IDs. Some ammo-slot items, including blessings and grapples, serve a different purpose from combat ammunition.

## Reviewed additions

- Standard attacks for the Dorgeshuun crossbow and the original Hunters' crossbow use their separate ammo pools and level requirements. Dorgeshuun's Snipe special is outside this change. [Dorgeshuun crossbow](https://oldschool.runescape.wiki/w/Dorgeshuun_crossbow), [Hunters' crossbow](https://oldschool.runescape.wiki/w/Hunters%27_crossbow), [Dizana's quiver](https://oldschool.runescape.wiki/w/Dizana%27s_quiver)
- The Painted shortsword, Painted shortbow and Painted kiteshield use their starter gear equivalents. The Amulet of sight has no level requirements. The pinned Wiki snapshot supplies their stats and weights. [Jagex's November quest announcements](https://steamcommunity.com/app/1343370/announcements/)
