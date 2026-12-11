# Vyper changes in every Deadlock patch

> Every Deadlock update that changed Vyper, newest first: 52 updates since 17 Jan 2025, each value old to new from the game files. Buffed in 8, nerfed in 11. Latest: 29 Nov 2026.

52 Deadlock updates changed Vyper between 17 January 2025 and 29 November 2026, read from the game files. The latest, build 6889, changed Vyper.

## 29 November 2026, build 6889 (changed)

Shared with most heroes:

- Max health: 715 to 740

Update page: https://sigilmods.app/patches/2026-11-29-6889

## 26 November 2026, build 6871 (changed)

Shared with most heroes:

- Bullet damage per boon: 0.178 to 0.187
- Health per boon: 35 to 37
- Max health: 780 to 715

Update page: https://sigilmods.app/patches/2026-11-26-6871

## 30 October 2026, build 6826 (adjusted)

Melee:

- Ability target types: CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_TROPHY_ENEMY to CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_PICKUP_ENEMY

Update page: https://sigilmods.app/patches/2026-10-30-6826

## 20 October 2026, build 6801 (adjusted)

Slither's viper slide buff gains an extendable flag. Petrifying Bola and Screwjab Dagger projectile data is restructured.

Petrifying Bola:

- M projectile info: block of 31 values to removed
- Projectile infos: none to block of 1 value

Screwjab Dagger:

- M projectile info: block of 32 values to removed
- Projectile infos: none to block of 1 value

Slither:

- Auto intrinsic modifiers: viper slidebuff modifier: Buff modifier: Duration extendible: none to yes

Update page: https://sigilmods.app/patches/2026-10-20-6801

## 29 September 2026, build 6711 (adjusted)

Base stats:

- Assigned players only: no to removed
- Prerelease only: no to removed
- Purchase bonuses: block of 3 values to removed

Weapon:

- Weapon info: block of 66 values to removed
- Weapon infos: none to block of 1 value

Melee:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Lethal Venom:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Petrifying Bola:

- Weapon info: block of 86 values to removed
- Weapon infos: none to block of 1 value

Screwjab Dagger:

- Weapon info: block of 86 values to removed
- Weapon infos: none to block of 1 value

Slither:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Update page: https://sigilmods.app/patches/2026-09-29-6711

## 16 September 2026, build 6694 (nerfed)

Petrifying Bola cooldown 105s to 115s and Slither T3 barrier duration 5s to 4s reduce his disruption and survivability.

Petrifying Bola:

- Cooldown: 105s to 115s
- Move Speed: 50% to 40%

Screwjab Dagger:

- Move Speed: 35% to 28%
- Slow percent per stack: 15% to 12%

Slither:

- Buff Duration (upgrade 3): 5s to 4s

Update page: https://sigilmods.app/patches/2026-09-16-6694

## 12 August 2026, build 6677 (buffed)

Petrifying Bola:

- Petrify Duration: 2s to 2.2s
- Radius: 8m to 12m

Update page: https://sigilmods.app/patches/2026-08-12-6677

## 1 July 2026, build 6611 (nerfed)

Petrifying Bola:

- Cooldown: 90s to 105s
- Cooldown (upgrade 2): -25s to -20s

Update page: https://sigilmods.app/patches/2026-07-01-6611

## 30 June 2026, build 6601 (buffed)

Screwjab Dagger gets a 2s charge delay reduction at T3, and Slither barrier spirit scaling rises from 0.6 to 0.8.

Base stats:

- Level info: 38 values changed

Screwjab Dagger:

- Ability upgrades 3: Property upgrades: ability cooldown between charge: none to bonus -2, property name AbilityCooldownBetweenCharge
- Charge Delay (upgrade 3): none to -2s

Slither:

- Barrier spirit scaling (upgrade 3): 0.6 to 0.8

Shared with most heroes:

- Health per boon: 37 to 35

Update page: https://sigilmods.app/patches/2026-06-30-6601

## 3 June 2026, build 6541 (adjusted)

Base stats:

- Purchase bonuses: E item slot type weapon mod 1: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 2: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 3: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 4: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 5: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE

Update page: https://sigilmods.app/patches/2026-06-03-6541

## 22 May 2026, build 6518 (adjusted)

Screwjab Dagger:

- State after cast: busy with action: off to on
- State before cast: busy with action: off to on

Update page: https://sigilmods.app/patches/2026-05-22-6518

## 22 May 2026, build 6514 (buffed)

Screwjab Dagger bullet resist shred per stack -5% to -6% and max stacks 2 added at upgrade 3 make his debuff stronger.

Base stats:

- Map mod cost bonuses: 60 values changed

Lethal Venom:

- State after cast: in ability allow zoom: off to on
- State before cast: busy with action: on to off
- State before cast: in ability allow zoom: off to on

Screwjab Dagger:

- Ability upgrades 3: Property upgrades: max stacks: none to bonus 2, property name MaxStacks
- Bullet Resist per Stack (upgrade 2): -5% to -6%
- Max Stacks (upgrade 3): none to 2

Shared with most heroes:

- Health per boon: 40 to 37
- Max health: 790 to 780

Update page: https://sigilmods.app/patches/2026-05-22-6514

## 30 April 2026, build 6468 (nerfed)

Base stats:

- Bullet damage per boon: 0.198 to 0.178
- Level info 19: Required gold: 15000 to 14500
- Level info 20: Required gold: 17000 to 16000
- Level info 21: Required gold: 19000 to 17500
- Level info 22: Required gold: 21000 to 19000
- Level info 23: Required gold: 23000 to 20500
- Level info 24: Required gold: 25000 to 22000
- Level info 25: Required gold: 27000 to 23500
- Level info 26: Required gold: 29000 to 25000
- Level info 27: Required gold: 31000 to 26500
- Level info 28: Required gold: 33000 to 28000
- Level info 29: Required gold: 35000 to 29500
- Level info 30: Required gold: 37000 to 31000
- Level info 31: Required gold: 39000 to 32500
- Level info 32: Required gold: 41000 to 34000
- Level info 33: Required gold: 43000 to 35500
- Level info 34: Required gold: 45000 to 37000
- Level info 35: Required gold: 47000 to 38500
- Level info 36: Required gold: 49000 to 40000
- Map mod cost bonuses: E item slot type armor 10: Bonus: 56 to 62
- Map mod cost bonuses: E item slot type armor 1: Bonus: 8 to 9
- Map mod cost bonuses: E item slot type armor 2: Bonus: 10 to 12
- Map mod cost bonuses: E item slot type armor 3: Bonus: 13 to 15
- Map mod cost bonuses: E item slot type armor 4: Bonus: 17 to 20
- Map mod cost bonuses: E item slot type armor 5: Bonus: 34 to 38
- Map mod cost bonuses: E item slot type armor 6: Bonus: 39 to 42
- Map mod cost bonuses: E item slot type armor 7: Bonus: 44 to 46
- Map mod cost bonuses: E item slot type armor 8: Bonus: 48 to 50
- Map mod cost bonuses: E item slot type armor 9: Bonus: 52 to 56
- Map mod cost bonuses: E item slot type weapon mod 10: Bonus: 135 to 115
- Map mod cost bonuses: E item slot type weapon mod 1: Bonus: 7 to 9
- Map mod cost bonuses: E item slot type weapon mod 2: Bonus: 9 to 12
- Map mod cost bonuses: E item slot type weapon mod 3: Bonus: 13 to 15
- Map mod cost bonuses: E item slot type weapon mod 4: Bonus: 20 to 18
- Map mod cost bonuses: E item slot type weapon mod 5: Bonus: 49 to 46
- Map mod cost bonuses: E item slot type weapon mod 6: Bonus: 60 to 55
- Map mod cost bonuses: E item slot type weapon mod 7: Bonus: 80 to 70
- Map mod cost bonuses: E item slot type weapon mod 8: Bonus: 95 to 85
- Map mod cost bonuses: E item slot type weapon mod 9: Bonus: 115 to 100

Lethal Venom:

- Ability properties: Ability cast range: M subclass scale function: Class: scale_function_single_stat to scale_function_multi_stats
- Ability properties: Ability cast range: M subclass scale function: Scaling stats: none to ETechRange, ELevelUpBoons
- Cast Range: 15m to 10m
- Cast Range scaling with level up boons: none to 0.2
- Cooldown: 24s to 28s
- Cooldown (upgrade 2): -8s to -12s

Shared with most heroes:

- Health per boon: 47 to 40

Update page: https://sigilmods.app/patches/2026-04-30-6468

## 10 April 2026, build 6444 (buffed)

Slither slide distance 10% to 15% gives more mobility on a standard movement tool.

Screwjab Dagger:

- State after cast: busy with action: on to off
- State after cast: in ability allow zoom: off to on
- State before cast: busy with action: on to off
- State before cast: in ability allow zoom: off to on

Slither:

- Slide Distance: 10% to 15%

Update page: https://sigilmods.app/patches/2026-04-10-6444

## 21 March 2026, build 6403 (adjusted)

Base stats:

- Map mod cost bonuses: E item slot type armor 10: Bonus: 1570 to 56
- Map mod cost bonuses: E item slot type armor 1: Bonus: 85 to 8
- Map mod cost bonuses: E item slot type armor 2: Bonus: 140 to 10
- Map mod cost bonuses: E item slot type armor 3: Bonus: 225 to 13
- Map mod cost bonuses: E item slot type armor 4: Bonus: 310 to 17
- Map mod cost bonuses: E item slot type armor 5: Bonus: 590 to 34
- Map mod cost bonuses: E item slot type armor 6: Bonus: 700 to 39
- Map mod cost bonuses: E item slot type armor 7: Bonus: 840 to 44
- Map mod cost bonuses: E item slot type armor 8: Bonus: 1120 to 48
- Map mod cost bonuses: E item slot type armor 9: Bonus: 1345 to 52
- Map mod cost bonuses: E item slot type tech 10: Bonus: 101 to 100
- Map mod cost bonuses: E item slot type tech 6: Bonus: 52 to 48
- Map mod cost bonuses: E item slot type tech 7: Bonus: 64 to 57
- Map mod cost bonuses: E item slot type tech 8: Bonus: 76 to 66
- Map mod cost bonuses: E item slot type tech 9: Bonus: 89 to 75

Shared with most heroes:

- Health per boon: 42 to 47

Update page: https://sigilmods.app/patches/2026-03-21-6403

## 19 March 2026, build 6398 (adjusted)

Base stats:

- Map mod cost bonuses: E item slot type armor 10: Bonus: 1568 to 1570
- Map mod cost bonuses: E item slot type armor 1: Bonus: 84 to 85
- Map mod cost bonuses: E item slot type armor 3: Bonus: 224 to 225
- Map mod cost bonuses: E item slot type armor 4: Bonus: 308 to 310
- Map mod cost bonuses: E item slot type armor 5: Bonus: 588 to 590
- Map mod cost bonuses: E item slot type armor 9: Bonus: 1344 to 1345

Update page: https://sigilmods.app/patches/2026-03-19-6398

## 10 March 2026, build 6384 (adjusted)

Base stats:

- Map mod cost bonuses: E item slot type armor 10: Bonus: 1400 to 1568
- Map mod cost bonuses: E item slot type armor 1: Bonus: 75 to 84
- Map mod cost bonuses: E item slot type armor 2: Bonus: 125 to 140
- Map mod cost bonuses: E item slot type armor 3: Bonus: 200 to 224
- Map mod cost bonuses: E item slot type armor 4: Bonus: 275 to 308
- Map mod cost bonuses: E item slot type armor 5: Bonus: 525 to 588
- Map mod cost bonuses: E item slot type armor 6: Bonus: 625 to 700
- Map mod cost bonuses: E item slot type armor 7: Bonus: 750 to 840
- Map mod cost bonuses: E item slot type armor 8: Bonus: 1000 to 1120
- Map mod cost bonuses: E item slot type armor 9: Bonus: 1200 to 1344

Shared with most heroes:

- Health per boon: 35 to 42
- Max health: 750 to 790

Update page: https://sigilmods.app/patches/2026-03-10-6384

## 19 February 2026, build 6329 (adjusted)

Item draft weight block cleared to null. No stat value changed, so combat numbers are the same.

Base stats:

- Item draft weights: block of 176 values to removed

Update page: https://sigilmods.app/patches/2026-02-19-6329

## 5 February 2026, build 6245 (adjusted)

Base stats:

- Item draft weights: Upgrade mystic reverb: none to 1
- Item draft weights: Upgrade tech bleed: 1 to removed

Update page: https://sigilmods.app/patches/2026-02-05-6245

## 30 January 2026, build 6211 (buffed)

Base stats:

- Item draft weights: Upgrade acolytes glove: 2.2 to 1
- Item draft weights: Upgrade boxing glove: 2.2 to 1
- Item draft weights: Upgrade crushing fists: 2.2 to 1
- Item draft weights: Upgrade lifestrike gauntlets: 2.2 to 1
- Item draft weights: Upgrade melee charge: 2.2 to 1
- Item draft weights: Upgrade spirit snatch: 2.2 to 1

Lethal Venom:

- Ability upgrades 2: Property upgrades: ability cooldown: none to bonus -8, property name AbilityCooldown
- Cooldown: 20s to 24s
- Health for Max Damage: 25% to 30%
- Max Venom Damage: 165 to 140
- Cooldown (upgrade 2): none to -8s

Petrifying Bola:

- Damage: 45 to 50
- Petrify Damage: 165 to 180

Screwjab Dagger:

- Cooldown Refund (upgrade 3): 40% to 55%

Update page: https://sigilmods.app/patches/2026-01-30-6211

## 29 January 2026, build 6198 (adjusted)

Base stats:

- Item draft weights: Upgrade endurance: 2.4 to 0.4

Update page: https://sigilmods.app/patches/2026-01-29-6198

## 26 January 2026, build 6169 (adjusted)

Melee target flag change only; the new flag text is cut off, so the impact is uncertain.

Melee:

- Ability target flags: CITADEL_UNIT_TARGET_FLAG_PENETRATE_INVULNERABLE to CITADEL_UNIT_TARGET_FLAG_PENETRATE_INVULNERABLE | CITADEL_UNIT_TARGET_FLAG_ALLOW_SMALL_DEPLOYABLES

Update page: https://sigilmods.app/patches/2026-01-26-6169

## 22 January 2026, build 6127 (adjusted)

Petrifying Bola and Screwjab Dagger gain -5 zoom and Slither gets dependent abilities. Small and mostly neutral.

Base stats:

- Added time: 1737133200 to removed
- Item draft weights: none to block of 176 values

Weapon:

- Ability properties: Ability charges: Disable value: 0 to -1
- Weapon info: Damage force: none to 50
- Weapon info: Zoom fov relative: none to -40

Melee:

- Melee damage taken scale: 35 to removed
- Removed modifier: parried stun (parry victim modifier)

Lethal Venom:

- Ability properties: Ability charges: Disable value: 0 to -1

Petrifying Bola:

- Ability properties: Ability charges: Disable value: 0 to -1
- Weapon info: Zoom fov relative: none to -5

Screwjab Dagger:

- Ability properties: Ability charges: Disable value: 0 to -1
- Weapon info: Zoom fov relative: none to -5

Slither:

- Ability properties: Ability charges: Disable value: 0 to -1
- Dependent abilities: none to ability viper slide None
- Dependent abilities: ability_viper_slide to removed

Update page: https://sigilmods.app/patches/2026-01-22-6127

## 20 January 2026, build 6104 (adjusted)

Base stat values removed and collision height 80 to null; no readable net direction from the notes.

Base stats:

- Collision height: 80 to removed
- Collision radius: 20 to removed
- Step height: 32 to removed

Update page: https://sigilmods.app/patches/2026-01-20-6104

## 29 December 2025, build 6064 (changed)

Shared with most heroes:

- Stamina cooldown: 4.545s to 4.5s

Update page: https://sigilmods.app/patches/2025-12-29-6064

## 17 December 2025, build 6056 (changed)

Shared with most heroes:

- Stamina cooldown: 5s to 4.545s

Update page: https://sigilmods.app/patches/2025-12-17-6056

## 16 December 2025, build 6044 (nerfed)

Move speed spirit scaling 0.023 to 0.0138 (-40%) plus the game-wide move cut. Spirit-scaled mobility takes a clear hit.

Base stats:

- Map mod cost bonuses: E item slot type armor 10: Bonus: 56 to 1400
- Map mod cost bonuses: E item slot type armor 1: Bonus: 8 to 75
- Map mod cost bonuses: E item slot type armor 2: Bonus: 10 to 125
- Map mod cost bonuses: E item slot type armor 3: Bonus: 13 to 200
- Map mod cost bonuses: E item slot type armor 4: Bonus: 17 to 275
- Map mod cost bonuses: E item slot type armor 5: Bonus: 34 to 525
- Map mod cost bonuses: E item slot type armor 6: Bonus: 39 to 625
- Map mod cost bonuses: E item slot type armor 7: Bonus: 44 to 750
- Map mod cost bonuses: E item slot type armor 8: Bonus: 48 to 1000
- Map mod cost bonuses: E item slot type armor 9: Bonus: 52 to 1200
- Map mod cost bonuses: E item slot type tech 5: Bonus: 45 to 38
- Move speed spirit scaling: 0.023 to 0.0138

Shared with most heroes:

- Move speed: 7m/s to 6.9m/s
- Sprint speed: 2m/s to 1.6m/s

Update page: https://sigilmods.app/patches/2025-12-16-6044

## 23 November 2025, build 6008 (changed)

Shared with most heroes:

- Max health: 700 to 750

Update page: https://sigilmods.app/patches/2025-11-23-6008

## 22 November 2025, build 6001 (changed)

Shared with most heroes:

- Stamina cooldown: 5.263s to 5s
- Bullet damage: 6.93 to 6.58

Update page: https://sigilmods.app/patches/2025-11-22-6001

## 21 November 2025, build 5983 (adjusted)

Health per boon rises from 33 to 35, but Lethal Venom and Petrifying Bola each lose 10% damage at upgrade 1.

Base stats:

- Health per boon: 33 to 35
- Level info 35: none to block of 3 values
- Level info 36: none to block of 3 values
- Map mod cost bonuses: E item slot type armor 10: Bonus: 44 to 56
- Map mod cost bonuses: E item slot type armor 5: Bonus: 22 to 34
- Map mod cost bonuses: E item slot type armor 6: Bonus: 27 to 39
- Map mod cost bonuses: E item slot type armor 7: Bonus: 32 to 44
- Map mod cost bonuses: E item slot type armor 8: Bonus: 36 to 48
- Map mod cost bonuses: E item slot type armor 9: Bonus: 40 to 52
- Map mod cost bonuses: E item slot type tech 10: Bonus: 81 to 101
- Map mod cost bonuses: E item slot type tech 5: Bonus: 25 to 45
- Map mod cost bonuses: E item slot type tech 6: Bonus: 32 to 52
- Map mod cost bonuses: E item slot type tech 7: Bonus: 44 to 64
- Map mod cost bonuses: E item slot type tech 8: Bonus: 56 to 76
- Map mod cost bonuses: E item slot type tech 9: Bonus: 69 to 89
- Map mod cost bonuses: E item slot type weapon mod 10: Bonus: 115 to 135
- Map mod cost bonuses: E item slot type weapon mod 5: Bonus: 29 to 49
- Map mod cost bonuses: E item slot type weapon mod 6: Bonus: 40 to 60
- Map mod cost bonuses: E item slot type weapon mod 7: Bonus: 60 to 80
- Map mod cost bonuses: E item slot type weapon mod 8: Bonus: 75 to 95
- Map mod cost bonuses: E item slot type weapon mod 9: Bonus: 95 to 115

Weapon:

- Headshot multiplier (far): 1.8x to 1.65x
- Headshot multiplier (near): 1.8x to 1.65x

Lethal Venom:

- Max Venom Damage (upgrade 1): 35 to 31.5

Petrifying Bola:

- Petrify Damage (upgrade 1): 55 to 49.5

Shared with most heroes:

- Bullet damage per boon: 0.18 to 0.198
- Stamina cooldown: 5s to 5.263s
- Bullet damage: 6.3 to 6.93

Update page: https://sigilmods.app/patches/2025-11-21-5983

## 24 October 2025, build 5958 (buffed)

Screwjab Dagger spirit scaling rises (damage 0.65 to 0.8, per stack 0.33 to 0.4), making spirit builds stronger on this ability.

Screwjab Dagger:

- Damage per Stack spirit scaling: 0.33 to 0.4
- Damage spirit scaling: 0.65 to 0.8

Update page: https://sigilmods.app/patches/2025-10-24-5958

## 2 October 2025, build 5920 (adjusted)

Base stats:

- Bound abilities: E slot ability slide: ability_viper_slide to citadel_ability_slide
- Level info 15: Required gold: 10200 to 10000
- Level info 16: Required gold: 11600 to 11000
- Level info 17: Required gold: 13200 to 12000
- Level info 18: Required gold: 15000 to 13200
- Level info 19: Required gold: 17000 to 15000
- Level info 1: Bonus currencies: E ability unlocks: 0 to 1
- Level info 20: Required gold: 19000 to 17000
- Level info 21: Required gold: 21000 to 19000
- Level info 22: Required gold: 23000 to 21000
- Level info 23: Required gold: 25000 to 23000
- Level info 24: Required gold: 27000 to 25000
- Level info 25: Required gold: 29000 to 27000
- Level info 26: Required gold: 31000 to 29000
- Level info 27: Required gold: 33000 to 31000
- Level info 28: Required gold: 35000 to 33000
- Level info 29: Required gold: 37000 to 35000
- Level info 30: Required gold: 39000 to 37000
- Level info 31: Required gold: 41000 to 39000
- Level info 32: Required gold: 43000 to 41000
- Level info 33: Required gold: 45000 to 43000
- Level info 34: none to block of 3 values
- Map mod cost bonuses: E item slot type weapon mod 10: Bonus: 93 to 115
- Map mod cost bonuses: E item slot type weapon mod 7: Bonus: 58 to 60
- Map mod cost bonuses: E item slot type weapon mod 8: Bonus: 72 to 75
- Map mod cost bonuses: E item slot type weapon mod 9: Bonus: 83 to 95

Lethal Venom:

- Ability target types: CITADEL_UNIT_TARGET_HERO_ENEMY to CITADEL_UNIT_TARGET_HERO_ENEMY | CITADEL_UNIT_TARGET_BOSS_ENEMY | CITADEL_UNIT_TARGET_BUILDING_ENEMY | CITADEL_UNIT_TARGET_PROP_ENEMY | CITADEL_UNIT_TARGET_M...
- Auto intrinsic modifiers: venom proc watcher: Ability target types: none to CITADEL_UNIT_TARGET_ALL_ENEMY
- Build up per shot (upgrade 3): 5 to 4.5

Screwjab Dagger:

- Ability upgrades 1: Property upgrades: ability charges: none to bonus 1, property name AbilityCharges
- Ability upgrades 1: Property upgrades: ability cooldown: bonus -4, property name AbilityCooldown to removed
- Ability upgrades 2: Property upgrades: bullet resist reduction: none to bonus -8, property name BulletResistReduction
- Ability upgrades 2: Property upgrades: bullet resist reduction per stack: none to bonus -5, property name BulletResistReductionPerStack
- Ability upgrades 2: Property upgrades: damage: bonus 50, property name Damage to removed
- Ability upgrades 3: Property upgrades: cooldown refund percent: none to bonus 40, property name CooldownRefundPercent
- Ability upgrades 3: Property upgrades: slow duration: bonus 2s, property name SlowDuration to removed
- Ability upgrades 3: Property upgrades: stamina reduction: bonus 1, property name StaminaReduction to removed
- Bullet speed: 3500 to 4200
- Charges: 0 to 2
- Cooldown: 9s to 10s
- Damage per Stack: none to 25
- Damage per Stack spirit scaling: none to 0.33
- Damage spirit scaling: 1 to 0.65
- Debuff modifier: Auto register modifier value from ability property name: none to removed
- Debuff modifier: Class: modifier_diminishing_slow to modifier_citadel_viper_stackingdebuff
- Max Stacks: none to 3
- Move Speed: 50% to 35%
- New modifier: debuffdagger debuff (slow modifier)
- Slow Duration: 1s to 2s
- Slow percent per stack: none to 15%
- Stack Duration: none to 10s
- Charges (upgrade 1): none to 1
- Cooldown (upgrade 1): -4s to removed
- Bullet Resist (upgrade 2): none to -8%
- Bullet Resist per Stack (upgrade 2): none to -5%
- Damage (upgrade 2): 50 to removed
- Cooldown Refund (upgrade 3): none to 40%
- Slow Duration (upgrade 3): 2s to removed
- Stamina Reduction (upgrade 3): 1 to removed

Slither:

- Ability properties: Ability cooldown: Disable value: 0 to -1
- Ability upgrades 3: Property upgrades 2: none to bonus 180, property name CombatBarrier
- Ability upgrades 3: Property upgrades 3: none to bonus 8, property name AbilityCooldown
- Ability upgrades 3: Property upgrades 4: none to scale stat filter ETechPower, upgrade type EAddToScale, bonus 0.6, property name CombatBarrier
- Base slide ability: none to citadel_ability_slide
- Dependent abilities: none to ability_viper_slide
- In development: no to removed
- New modifier: slidebarrier (auto intrinsic modifiers: viper slidebuff modifier: buff modifier)
- New modifier: viperslide intrinsic (auto intrinsic modifiers)
- Removed modifier: viper slide intrinsic (auto intrinsic modifiers)
- Start trained: yes to no
- Viper slide ability: none to ability_viper_slide
- Barrier (upgrade 3): none to 180
- Barrier spirit scaling (upgrade 3): none to 0.6
- Buff Duration (upgrade 3): none to 5s
- Cooldown (upgrade 3): none to 8s
- Slide resist (upgrade 3): 20 to removed

Update page: https://sigilmods.app/patches/2025-10-02-5920

## 4 September 2025, build 5902 (buffed)

Lethal Venom cooldown 26s to 20s, Petrifying Bola 110s to 90s with radius 6m to 8m, and Screwjab scaling 0.744 to 1.

Weapon:

- Falloff start range: 500 to 590

Lethal Venom:

- Cooldown: 26s to 20s

Petrifying Bola:

- Cooldown: 110s to 90s
- Radius: 6m to 8m

Screwjab Dagger:

- Cooldown: 10s to 9s
- Damage spirit scaling: 0.744 to 1
- Slow Duration (upgrade 3): 1s to 2s

Update page: https://sigilmods.app/patches/2025-09-04-5902

## 22 August 2025, build 5818 (adjusted)

Melee:

- Ability type: EAbilityType_Weapon to EAbilityType_Melee

Update page: https://sigilmods.app/patches/2025-08-22-5818

## 18 August 2025, build 5747 (nerfed)

Base stats:

- Hero tags: none to #Citadel_Viper_HeroTag_1, #Citadel_Viper_HeroTag_2, #Citadel_Viper_HeroTag_3
- Hero type: none to ECitadelHeroType_Assassin
- Prerelease only: none to no

Weapon:

- Back dash dodge dist: 55 to 50
- Bullet speed: none to 10000
- Bullet speed: none to 16200
- Side dash dodge dist: 50 to 45
- Spread (standing): 0.2 to 1.5
- Weapon info: Bullet speed curve: block of 4 values to removed
- Weapon info: Bullet speed curve: block of 4 values to removed
- Weapon info: Standing shoot spread penalty: 0.0, 2.0 to removed

ability_viper_slide:

- Bullet speed: none to 10000
- Weapon info: Bullet speed curve: block of 4 values to removed

Lethal Venom:

- Ability properties: Venom max damage: Is ability damage property: none to yes
- Ability properties: Venom min damage: Is ability damage property: none to yes
- Ag2 cast completed action: none to venom_cast_completed
- Ag2 casting action: none to venom_casting
- Ag2 channeling action: none to venom_channeling
- Bullet speed: none to 10000
- Weapon info: Bullet speed curve: block of 4 values to removed

Petrifying Bola:

- Ability properties: Damage: Is ability damage property: none to yes
- Ability properties: Petrify damage: Is ability damage property: none to yes
- Ag2 casting action: none to bola_casting
- Bullet speed: none to 2000
- Spread (standing): 0.8 to removed
- Weapon info: Bullet speed curve: block of 4 values to removed
- Weapon info: Standing shoot spread penalty: 0 to removed

Screwjab Dagger:

- Ag2 casting action: none to dagger_casting
- Bullet speed: none to 3500
- Spread (standing): 0.8 to removed
- Weapon info: Bullet speed curve: block of 4 values to removed
- Weapon info: Standing shoot spread penalty: 0 to removed

Slither:

- Bullet speed: none to 10000
- Weapon info: Bullet speed curve: block of 4 values to removed

Update page: https://sigilmods.app/patches/2025-08-18-5747

## 8 August 2025, build 5721 (nerfed)

Headshot bonus 0.8 to 0.7, slide upgrade 25% to 20%, shot interval 0.063s to 0.07s. Less burst, weaker slide, slower fire.

Base stats:

- Headshot damage bonus: 0.8x to 0.7x

Weapon:

- Time between shots: 0.063s to 0.07s

Slither:

- Slide Distance (upgrade 1): 25% to 20%

Update page: https://sigilmods.app/patches/2025-08-08-5721

## 1 August 2025, build 5714 (adjusted)

Weapon:

- State before cast: busy with action: off to on
- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on
- State while channeling: busy with action: off to on

ability_viper_slide:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Lethal Venom:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Petrifying Bola:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Screwjab Dagger:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Slither:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Update page: https://sigilmods.app/patches/2025-08-01-5714

## 29 July 2025, build 5706 (adjusted)

Petrifying Bola and Screwjab Dagger lose their 70% move speed overrides (now null), so the shooting speed effect is unclear.

Base stats:

- Air dash distance: none to 8m
- Air dash duration: none to 0.47s
- Dash distance: none to 10m
- Dash duration: none to 0.68s
- M ground dash position curve: none to block of 4 values

Weapon:

- Attacks: E attack type heavy air: Cooldown on hit: 0.9 to 1
- Attacks: E attack type heavy air: Cooldown on miss: 0.9 to 1.3
- Attacks: E attack type heavy: Cooldown on hit: 0.9 to 1
- Attacks: E attack type heavy: Cooldown on miss: 0.9 to 1.3
- Heavy melee max turn rate: none to 700
- Heavy turn speed curve: none to block of 4 values
- Move speed while shooting: 70% to 75%

Petrifying Bola:

- Move speed while shooting: 70% to removed
- Move speed while zoomed: 70% to removed

Screwjab Dagger:

- Move speed while shooting: 70% to removed
- Move speed while zoomed: 70% to removed

Shared with most heroes:

- Light melee damage: 63 to 50

Update page: https://sigilmods.app/patches/2025-07-29-5706

## 4 July 2025, build 5688 (nerfed)

Petrifying Bola cooldown 100s to 110s and damage 50 to 45; Lethal Venom max 180 to 165. Lower damage and slower use.

Base stats:

- Level info 2: Bonus currencies: E ability points: none to 1
- Level info 2: Bonus currencies: E ability unlocks: 1 to removed
- Level info 3: Bonus currencies: E ability points: 1 to removed
- Level info 3: Bonus currencies: E ability unlocks: none to 1
- Map mod cost bonuses: E item slot type tech 10: Bonus: 65 to 81
- Map mod cost bonuses: E item slot type tech 1: Bonus: 6 to 7
- Map mod cost bonuses: E item slot type tech 2: Bonus: 9 to 11
- Map mod cost bonuses: E item slot type tech 3: Bonus: 12 to 15
- Map mod cost bonuses: E item slot type tech 4: Bonus: 15 to 19
- Map mod cost bonuses: E item slot type tech 5: Bonus: 20 to 25
- Map mod cost bonuses: E item slot type tech 6: Bonus: 25 to 32
- Map mod cost bonuses: E item slot type tech 7: Bonus: 35 to 44
- Map mod cost bonuses: E item slot type tech 8: Bonus: 45 to 56
- Map mod cost bonuses: E item slot type tech 9: Bonus: 55 to 69

Weapon:

- Time between shots: 0.06s to 0.063s

Lethal Venom:

- Boss damage scale: 0.7 to 1
- Max Venom Damage: 180 to 165
- Max Venom Damage (upgrade 1): 40 to 35

Petrifying Bola:

- Boss damage scale: 0.7 to 1
- Cooldown: 100s to 110s
- Damage: 50 to 45
- Petrify Damage: 180 to 165
- Petrify Damage (upgrade 1): 60 to 55
- Cooldown (upgrade 2): -30s to -25s

Screwjab Dagger:

- Boss damage scale: 0.7 to 1

Slither:

- Boss damage scale: 0.7 to 1

Shared with most heroes:

- Spirit power per boon: 1.25 to 1.1

Update page: https://sigilmods.app/patches/2025-07-04-5688

## 17 June 2025, build 5668 (adjusted)

Headshot multiplier 1.9 to 1.8 is a small cut. Boss damage scale rises from 0.6 to 0.7 on four abilities.

Base stats:

- Level info: 48 values changed

Weapon:

- Headshot multiplier (far): 1.9x to 1.8x
- Headshot multiplier (near): 1.9x to 1.8x

Lethal Venom:

- Boss damage scale: 0.6 to 0.7

Petrifying Bola:

- Boss damage scale: 0.6 to 0.7

Screwjab Dagger:

- Boss damage scale: 0.6 to 0.7

Slither:

- Boss damage scale: 0.6 to 0.7

Shared with most heroes:

- Bullet damage per boon: 0.28 to 0.18
- Health per boon: 53 to 33
- Melee damage per boon: 2.53 to 1.58
- Spirit power per boon: 2 to 1.25

Update page: https://sigilmods.app/patches/2025-06-17-5668

## 27 May 2025, build 5648 (adjusted)

Base stats:

- Level info 26: Use standard upgrade: no to yes

Update page: https://sigilmods.app/patches/2025-05-27-5648

## 21 May 2025, build 5636 (changed)

Shared with most heroes:

- Melee damage per boon: 2.6714 to 2.53

Update page: https://sigilmods.app/patches/2025-05-21-5636

## 19 May 2025, build 5624 (nerfed)

Bullet damage per boon 0.33 to 0.28, headshot bonus 1 to 0.8 and health per boon 64 to 53 hit her gun and survivability at once.

Base stats:

- Bullet damage per boon: 0.33 to 0.28
- Headshot damage bonus: 1x to 0.8x
- Health per boon: 64 to 53

Lethal Venom:

- Boss damage scale: 0.5 to 0.6

Petrifying Bola:

- Boss damage scale: 0.5 to 0.6

Screwjab Dagger:

- Boss damage scale: 0.5 to 0.6

Slither:

- Boss damage scale: 0.5 to 0.6

Update page: https://sigilmods.app/patches/2025-05-19-5624

## 11 May 2025, build 5583 (nerfed)

Base stats:

- Map mod cost bonuses: E item slot type weapon mod 10: Bonus: 88 to 93
- Map mod cost bonuses: E item slot type weapon mod 1: Bonus: 6 to 7
- Map mod cost bonuses: E item slot type weapon mod 2: Bonus: 8 to 9
- Map mod cost bonuses: E item slot type weapon mod 3: Bonus: 12 to 13
- Map mod cost bonuses: E item slot type weapon mod 4: Bonus: 18 to 20
- Map mod cost bonuses: E item slot type weapon mod 5: Bonus: 26 to 29
- Map mod cost bonuses: E item slot type weapon mod 6: Bonus: 36 to 40
- Map mod cost bonuses: E item slot type weapon mod 7: Bonus: 52 to 58
- Map mod cost bonuses: E item slot type weapon mod 8: Bonus: 68 to 72
- Map mod cost bonuses: E item slot type weapon mod 9: Bonus: 78 to 83

Lethal Venom:

- Max Venom Damage spirit scaling: 3 to 2.79
- Minimum Venom Damage spirit scaling: 0.7 to 0.651
- Healing Reduction (upgrade 2): -60% to -40%
- Healing Reduction (upgrade 2): -60% to -40%

Petrifying Bola:

- Damage spirit scaling: 0.8 to 0.744
- Petrify Damage spirit scaling: 2.2 to 2.046

Screwjab Dagger:

- Damage spirit scaling: 0.8 to 0.744

Slither:

- Slide resist (upgrade 3): 25 to 20

Update page: https://sigilmods.app/patches/2025-05-11-5583

## 8 May 2025, build 5554 (nerfed)

Bullet damage per boon 0.36 to 0.33 is a small cut to his scaling.

Base stats:

- Bullet damage per boon: 0.36 to 0.33
- Hero bullet lifesteal effectiveness: none to 1
- Hero spirit lifesteal effectiveness: none to 1
- Level info: 30 values changed
- Map mod cost bonuses: none to block of 3 values
- Purchase bonuses: E item slot type armor 1: Value: 11 to 7
- Purchase bonuses: E item slot type armor 2: Value: 14 to 8
- Purchase bonuses: E item slot type armor 3: Value: 17 to 9
- Purchase bonuses: E item slot type armor 4: Value: 20 to 10
- Purchase bonuses: E item slot type armor 5: none to value type MODIFIER_VALUE_BASE_HEALTH_PERCENT, tier 5, value 11
- Purchase bonuses: E item slot type tech 2: Value: 8 to 7
- Purchase bonuses: E item slot type tech 3: Value: 12 to 10
- Purchase bonuses: E item slot type tech 4: Value: 16 to 13
- Purchase bonuses: E item slot type tech 5: none to value type MODIFIER_VALUE_TECH_POWER, tier 5, value 16
- Purchase bonuses: E item slot type weapon mod 1: Value: 6 to 4
- Purchase bonuses: E item slot type weapon mod 2: Value: 10 to 8
- Purchase bonuses: E item slot type weapon mod 3: Value: 14 to 13
- Purchase bonuses: E item slot type weapon mod 5: none to value type MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT, tier 5, value 23
- Spirit power per boon: none to 2

Weapon:

- M deployment info: Ground check height offset: 0 to removed
- Weapon info: Bullet whiz distance: 150 to 80

Petrifying Bola:

- Weapon info: Bullet whiz distance: none to 250

Slither:

- Ability properties: Slide scale: Stats usage flags: IntrinsicallyProvidedInModifier to removed
- Ability properties: Stamina: Stats usage flags: IntrinsicallyProvidedInModifier to removed

Shared with most heroes:

- Health per boon: 30 to 64
- Max health: 550 to 700

Update page: https://sigilmods.app/patches/2025-05-08-5554

## 4 April 2025, build 5524 (changed)

Shared with most heroes:

- Sprint speed: 1.5m/s to 2m/s

Update page: https://sigilmods.app/patches/2025-04-04-5524

## 19 March 2025, build 5517 (changed)

Shared with most heroes:

- Sprint speed: 1m/s to 1.5m/s

Update page: https://sigilmods.app/patches/2025-03-19-5517

## 25 February 2025, build 5496 (adjusted)

Base stats:

- Readability: 5 to removed

Weapon:

- Ag2 source name: none to melee
- Ag2 source name: none to weapon
- Attacks: E attack type slide: Speed bonus curve: none to removed
- Cancel ability key: +in_cancel_ability to removed
- Cancel ability key: +in_cancel_ability to removed

ability_viper_slide:

- Cancel ability key: +in_cancel_ability to removed

Lethal Venom:

- Cancel ability key: +in_cancel_ability to removed

Petrifying Bola:

- Cancel ability key: +in_cancel_ability to removed

Screwjab Dagger:

- Cancel ability key: +in_cancel_ability to removed

Slither:

- Cancel ability key: +in_cancel_ability to removed

Shared with most heroes:

- Sprint speed: 0.5m/s to 1m/s

Update page: https://sigilmods.app/patches/2025-02-25-5496

## 28 January 2025, build 5481 (adjusted)

Weapon:

- Boss damage scale: none to 1

Lethal Venom:

- Boss damage scale: none to 0.5

Petrifying Bola:

- Boss damage scale: none to 0.5

Screwjab Dagger:

- Boss damage scale: none to 0.5

Slither:

- Boss damage scale: none to 0.5

Update page: https://sigilmods.app/patches/2025-01-28-5481

## 27 January 2025, build 5477 (buffed)

Bullet damage per boon rises from 0.324 to 0.36. Lethal Venom gains a heal amp penalty, which may partly offset the gain.

Base stats:

- Bullet damage per boon: 0.324 to 0.36

Lethal Venom:

- Venom modifier: Auto register modifier value from ability property name: none to HealAmpReceivePenaltyPercent, HealAmpRegenPenaltyPercent

Update page: https://sigilmods.app/patches/2025-01-27-5477

## 19 January 2025, build 5474 (nerfed)

Gun damage falls 30%, Lethal Venom max damage drops from 200 to 180, and move speed and Slither's slide resist are also reduced.

Base stats:

- Move speed: 7.3m/s to 7m/s

Weapon:

- Bullet damage: 9 to 6.3

Lethal Venom:

- Max Venom Damage: 200 to 180

Slither:

- Slide resist (upgrade 3): 30 to 25

Shared with most heroes:

- Bullet damage per boon: 0.36 to 0.324

Update page: https://sigilmods.app/patches/2025-01-19-5474

## 17 January 2025, build 5458 (added)

- New hero

Weapon:

- Spread (standing): 0 to 0.2
- Weapon info: Aiming move spread penalty: 0.0, 0.15 to removed
- Weapon info: Shoot spread penalty decay: 1 to 3
- Weapon info: Shoot spread penalty decay delay: 0 to 0.3
- Weapon info: Shoot spread penalty per shot: 0.055 to 0.02
- Weapon info: Spread decay: 2.5 to removed
- Weapon info: Spread per shot: 0 to removed
- Weapon info: Standing move spread penalty: 0.0, 0.5 to removed

ability_viper_slide:

- Sliding recoil reduction: none to 50

Lethal Venom:

- Ability upgrades 3: Property upgrades: build up per shot: none to bonus 5, property name BuildUpPerShot
- Ability upgrades 3: Property upgrades: venom missing health damage percentage: bonus 8, property name VenomMissingHealthDamagePercentage to removed
- Auto intrinsic modifiers: none to list of 1
- Build up duration: none to 5
- New modifier: base buildup (build up modifier)
- Venom buildup per shot: none to 1
- Venom modifier: Is buildup: yes to no
- Build up per shot (upgrade 3): none to 5
- Missing Health Damage (upgrade 3): 8% to removed

Petrifying Bola:

- New block: petrify range sf (ability properties: radius: m subclass scale function)
- New block: petrify sf (ability properties: petrify duration: m subclass scale function)
- New block: slow duration sf (ability properties: slow duration: m subclass scale function)
- Petrify Radius: 3m to removed
- Slow Duration: 3.5s to 1.5s
- Petrify Duration (upgrade 3): 1.5s to 1s

Screwjab Dagger:

- Weapon info: Bullet whiz distance: none to 200

Update page: https://sigilmods.app/patches/2025-01-17-5458

All updates: https://sigilmods.app/patches

---

Sigil is a fan project and is not affiliated with Valve. Deadlock, its game data and names are Valve's; values here are read from the game files as published.
