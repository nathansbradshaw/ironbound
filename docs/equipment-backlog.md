# Equipment mechanics backlog

Requested 13 November 2026. Catalog presence and ordinary stats do not establish
support for a passive, set effect, special attack or trip model. Formula,
browser, live-calculator and gameplay evidence remain separate.

See the [item catalog audit](item-catalog.md) for snapshot coverage and commands
that report equipment IDs with missing attack rules.

## 1. Incorrectly blocked Berserker rings

- [x] Remove the unsupported-passive gate for imbued IDs 25264 and 26770.
- [x] Verify equal stats and outgoing results with the other imbued variant.

## 2. Barrows and Amulet of the damned

Integrated from [PR #36](https://github.com/nathansbradshaw/ironbound/pull/36).
See [armour coverage](armour-sets.md) for exact support and limitations.

- [x] Verify weapons, active variants and complete-set discovery.
- [x] Verify Dharok health scaling, Verac bypass, Torag twin hits, Karil/Ahrim
  amulet effects, Guthan healing potential and amulet prayer bonuses.
- [x] Keep unsupported incoming effects, PvP drains, overhealing and reflect
  timing explicit. Potential healing is not a complete sustain simulation.
- [x] Model Torag's amulet Defence bonus using explicit current Hitpoints.
- [ ] Reflected damage and dynamic NPC drains.

## 3. Obsidian and Berserker necklace

- [x] Integrate PR #36's joint weapon/armour/necklace discovery and verified
  ordering, partial sets, variants, ownership and switch constraints.

## 4. Inquisitor armour and mace

- [x] Integrate PR #36's current piece contributions, crush-only application,
  set search and mace support against the pinned independent reference.

## 5. Moon equipment

- [x] Add Dual macuahuitl normal melee, Eclipse atlatl normal ranged and Blue
  Moon spear elemental casts, with requirements, ammo and damage-stat selection.
- [x] Verify macuahuitl dependent hit rolls and per-splat armour/acid rounding.
- [x] Model Blood Moon's expected attack timing and jointly discover owned sets.
- [x] Pack the chosen Atlatl dart budget; retain exact armour variants, including
  wearable broken Moon pieces with zero stats and a working set effect.
- [x] Eclipse sustained burn DPS, five-stack blocking and strong-burn immunities.
- [x] Eclipse initial buildup, target-local pulse clocks, expiry, target death and
  finite-HP timing, with seeded estimates and sampling uncertainty.
- [x] Full-fight burn state, explicit clear/retain phase boundaries, expiry without
  damage during immune downtime, target isolation and fresh fights.
- [ ] Gameplay calibration of each encounter's phase-clearing behaviour; the
  full-fight setting remains an explicit scenario assumption, not a claimed game script.
- [x] Inspect Eclipse-specific acid gameplay and remove blanket Vorkath acid
  entry/exit clearing. [Observed persistence](eclipse-burn-gameplay.md) is scoped to
  the 2024 recording; current-patch repeat and other boundaries remain open.
- [x] Blue Moon melee, binding/Ice/Grasp spells and conditional spell/melee follow-ups.
- [x] Explicit Blue Moon free-melee setting, reach/style immunities, per-style NPC
  transforms, rune packing, persistence and exported assumptions.
- [x] Supported Ice spells enable Virtus's extra 3% damage per piece and full
  Ahrim/Amulet casting; remaining Ancient spell secondary/AoE effects stay outside scope.
- [ ] Macuahuitl guaranteed-hit and special-phase transforms; specials remain open.

## 6. Scythe, Soulreaper and other weapons

- [x] Scythe: charged variants, target-size hit count, independent accuracy,
  per-hit damage floors/armour, acid rounding and finite-HP distributions.
- [x] Soulreaper: explicit bounded held stacks, prayer ordering and sustained
  normal attacks. Stack build-up/loss, self-damage, healing and specials are excluded.
- [ ] Independently verify Soulreaper boost combinations and dynamic stacks.
- [ ] Audit remaining catalog weapons by family. Never accidentally enable
  uncharged, broken, cosmetic or incompatible variants.

Recent-equipment follow-up: [reviewed weapons, armour and remaining gaps](recent-equipment.md).
Added normal attacks for Twinflame/smoke staves, dragon hunter wand, Eye of Ayak,
Zorya's tome, Scorching bow, Burning claws, Noxious halberd, Arkan blade, Crimson
kisten and all three Nagua weapons. Charged-quiver bonuses and recent armour wear
requirements are explicit. [Obligator and Ascension ammunition](obligator-ascension.md)
now have reviewed normal attacks, stance selection, proc distributions and Seeking
arrow clamps. Charged Thrust with Inquisitor/encounter minimum hits and special
rotations remain open; catalog stats do not imply unverified effects are supported.

## 7. Defensive passives

- [x] Elysian: proc probability and per-hit floors for ordinary unprotected hits.
- [x] Full Justiciar: style-specific defence and per-hit reduction in that scope.
- [x] Justiciar typed prayer-chip hits, non-increasing negative Magic bonuses,
  typeless Moon-chain exclusion and full-set joint search in all combat styles.
- [x] Dinh's: explicit settled Block assumption, reduction and attack lockout.
- [x] Rondache: flat reduction; equipment penalties remain in defensive stats.
- [ ] Extend the other defensive passives to chained hits, prayer chip, boss healing and
  specials only after independently verifying their ordering.
- [ ] Dinh's activation delay and defence-based offensive scaling.
- [ ] Spectral prayer drain, reflected damage and healing need explicit
  scenarios. Basic-hit estimates are not whole-fight survival or trip length.

## 8. Enchanted bolts

- [x] Opal, pearl, dragonstone and onyx ordinary-hit distributions, diary/Zaryte
  modifiers, attribute immunities, misses and accurate-zero ordering.
- [x] Preserve ruby changing-HP and diamond regression coverage.
- [ ] Verify the new effects' flat-armour and guaranteed/special-phase transforms;
  these combinations remain gated.
- [ ] Jade stun, topaz drains, sapphire prayer effects and emerald poison.
- [ ] Onyx healing, ruby self-damage and actual ammunition consumption.

## 9. Specials, energy and rotations

- [x] Add normal-attack-only coverage and exported preparation notes, including
  held Soulreaper stacks, Block lockout, onyx healing and Lightbearer limits.
- [x] Distinguish manually confirmed successful reductions from the probability,
  damage, energy and time needed to land them.
- [ ] Inventory special weapons separately from normal-attack support.
- [x] Add [Zorya and Crimson kisten special distributions](zorya-kisten.md):
  one paid activation or explicitly held empowerment, exact hit/death state,
  four-roll kisten mixture, separate cooldown and energy budgets.
- [ ] Remaining special distributions and unreviewed encounter interactions.
- [x] Natural recovery and Lightbearer's tick clock, full-energy pauses and
  equip/removal timing; compare the actual cost of replacing an owned ring.
- [x] [Bounded fixed-equipment rotations](energy-rotations.md) for reviewed Zorya
  and kisten specials, normal fillers, held buffs, energy, death and uncertainty.
- [x] Normal filler ↔ reviewed special-weapon swaps, actual stance/gear stats,
  shield removal/return, cooldown preservation and declared execution overhead.
- [x] Explicit one-dose Surge/cooldown, confirmed Energy Transfer arrival, and
  pre-cast Death Charge at an eligible target kill; resource checks and traces.
- [ ] Additional restores, arbitrary multi-spec sequences, automatic rotation-bag
  packing, add-kill/recast Death Charge, travel, phase downtime and
  gameplay calibration before claiming whole-fight special DPS or gear rankings.

## Reference and verification

Pinned upstream calculator revision
[`74958b1`](https://github.com/weirdgloop/osrs-dps-calc/tree/74958b18f6559cf1bf58f7ac74e7a442a7ac8e2f):
[outgoing stages](https://github.com/weirdgloop/osrs-dps-calc/blob/74958b18f6559cf1bf58f7ac74e7a442a7ac8e2f/src/lib/PlayerVsNPCCalc.ts),
[bolts](https://github.com/weirdgloop/osrs-dps-calc/blob/74958b18f6559cf1bf58f7ac74e7a442a7ac8e2f/src/lib/dists/bolts.ts),
[incoming stages](https://github.com/weirdgloop/osrs-dps-calc/blob/74958b18f6559cf1bf58f7ac74e7a442a7ac8e2f/src/lib/NPCVsPlayerCalc.ts)
and [NPC sizes](https://github.com/weirdgloop/osrs-dps-calc/blob/74958b18f6559cf1bf58f7ac74e7a442a7ac8e2f/cdn/json/monsters.json).
Rust implements the arithmetic independently. These are formula regressions,
not additional live-calculator captures or gameplay verification.

`cargo run --locked --bin equipment_data -- /path/to/monsters.json` refreshes
2,835 unambiguous factual sizes. Missing/conflicting sizes are withheld; attack
windows resolve to source NPCs. Never assume every target takes three Scythe hits.

`tests/equipment_effects.rs` covers rings, variants, target sizes, misses, finite
HP, multi-hit floors, Soulreaper prayer ordering, Moon attacks/timing, owned
search/ammunition, bolt immunities/diary/Zaryte, incoming floors, unsupported
scenarios and saved/shared settings. Existing armour and reference tests also apply.

## Release evidence

First follow-up (13 November 2026): 422 integrated Rust tests, including 17 new
equipment regressions, and all 24 independent reference loadouts pass. The release
Wasm build passes. Disposable browser checks confirm the formerly blocked ring,
Soulreaper's 0→5 stacks changing max hit 33→42 with that ring, reload/shared-link
persistence, full Blood Moon's 3.47 expected ticks, Scythe's three-hit maximum 39,
onyx damage, Elysian incoming damage, the full Eclipse burn gate and Dinh's Block
toggle/attack lockout. These are synthetic/model/browser checks; gameplay and
the unchecked mechanics above remain open. Remote-main/publication evidence is
recorded with the equipment follow-up pull request.

Moon/Justiciar follow-up (13 November 2026): 465 integrated Rust tests and all
24 independent reference cases pass; the optimized Wasm build passes. Synthetic
browser checks show Blue Moon's melee setting changing Undead Grasp from 4.098
to 5.984 DPS, surviving reload; Eclipse displays 1.023 delayed burn DPS within
6.183 total DPS and withholds finite-HP burn timing; Bloodrager displays 3.472
expected ticks. These values describe those synthetic fixtures, not gameplay
measurements. See [armour coverage](armour-sets.md) for supported effects and
remaining finite-state/special-attack limits.

Eclipse timing follow-up (13 November 2026): 547 integrated Rust tests, including
24 independent reference cases, and the optimized Wasm build pass. Fixed timelines
and an independently calculated probability tree cover buildup, expiry, cap
discard, current HP, phase clearing, target death and finishing cooldowns.
Browser checks show zero credited burn at 1 HP and different Vorkath timelines
under clear/retain phase assumptions. These are model checks; encounter reset
calibration remains open. The HP-dependent accuracy follow-up below supersedes
that release's dynamic-window gate.

HP-dependent accuracy follow-up: Eclipse's finite model selects joint hit/proc
outcomes from the target's current HP on every attack. Vardorvis recommendations
and switch comparisons use changing Defence for both sides, without dropping
Eclipse or substituting a stationary snapshot. Fixed timelines test HP changes
from pulses between shots, per-HP pulse reductions and death. Real-set regressions
cover competing weapons, current HP, full comparison workloads and cache changes.
All 566 integrated Rust tests, including 24 independent reference cases, and the
optimized Wasm build pass. Browser fixtures verify the 700-HP dynamic budget and
zero credited burn at 1 HP; these checks are separate from gameplay calibration.
