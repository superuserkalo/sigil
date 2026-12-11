# Venator changes in every Deadlock patch

> Every Deadlock update that changed Venator, newest first: 30 updates since 22 Jan 2026, each value old to new from the game files. Buffed in 5, nerfed in 3. Latest: 1 Dec 2026.

30 Deadlock updates changed Venator between 22 January 2026 and 1 December 2026, read from the game files. The latest, build 6894, buffed Venator.

## 1 December 2026, build 6894 (buffed)

Consecrating Grenade upgrade 3 loses a 3s between-charge delay, so grenades can be thrown back to back more quickly.

Consecrating Grenade:

- Ability upgrades 3: Property upgrades: ability cooldown between charge: bonus 3, property name AbilityCooldownBetweenCharge to removed
- Charge Delay (upgrade 3): 3s to removed

Update page: https://sigilmods.app/patches/2026-12-01-6894

## 29 November 2026, build 6889 (changed)

Shared with most heroes:

- Max health: 750 to 775

Update page: https://sigilmods.app/patches/2026-11-29-6889

## 26 November 2026, build 6871 (buffed)

Gutshot cooldown 23s to 20s. Hex-Lined Snap Trap changes from a line to a circle, with climb height 1 to 18.

Consecrating Grenade:

- Ability properties: Dps: M subclass scale function: Scaling stats: EDamageScale
- Climb height: none to 18

Gutshot:

- Cooldown: 23s to 20s

Hex-Lined Snap Trap:

- Ability targeting shape: CITADEL_ABILITY_TARGETING_SHAPE_LINE to CITADEL_ABILITY_TARGETING_SHAPE_CIRCLE
- Climb height: 1 to 18

Ira Domini:

- Ability properties: Bonus damage: M subclass scale function: Scaling stats: EDamageScale
- Behaviour flag: counts as ability use: off to on

Shared with most heroes:

- Health per boon: 43 to 45
- Max health: 820 to 750

Update page: https://sigilmods.app/patches/2026-11-26-6871

## 30 October 2026, build 6826 (adjusted)

Ira Domini bonus damage falls from 115 to 95 while its scaling with level boons rises from 3 to 3.6.

Melee:

- Ability target types: CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_TROPHY_ENEMY to CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_PICKUP_ENEMY

Ira Domini:

- Bonus Damage: 115 to 95
- Bonus Damage scaling with level up boons: 3 to 3.6

Update page: https://sigilmods.app/patches/2026-10-30-6826

## 20 October 2026, build 6801 (adjusted)

Gutshot's buff gains an extendable flag. Consecrating Grenade and Hex-Lined Snap Trap projectile data is restructured.

Consecrating Grenade:

- M projectile info: block of 11 values to removed
- Projectile infos: none to block of 1 value

Gutshot:

- Buff modifier: Duration extendible: none to yes

Hex-Lined Snap Trap:

- M projectile info: block of 10 values to removed
- Projectile infos: none to block of 1 value

Update page: https://sigilmods.app/patches/2026-10-20-6801

## 30 September 2026, build 6723 (adjusted)

Hex-Lined Snap Trap:

- New modifier: untargetable (untargetable modifier)

Update page: https://sigilmods.app/patches/2026-09-30-6723

## 29 September 2026, build 6711 (adjusted)

Base stats:

- Assigned players only: no to removed
- Prerelease only: no to removed
- Purchase bonuses: block of 3 values to removed

Weapon:

- Weapon info: block of 68 values to removed
- Weapon infos: none to block of 1 value

Melee:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Consecrating Grenade:

- Weapon info: block of 12 values to removed
- Weapon infos: none to block of 1 value

Gutshot:

- Targetting los check: ELOSCheck_Bounds_IgnoreObscureBlockers to Bounds_IgnoreObscureBlockers
- Weapon info: block of 11 values to removed
- Weapon infos: none to block of 1 value

Hex-Lined Snap Trap:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Ira Domini:

- Weapon info: block of 12 values to removed
- Weapon infos: none to block of 1 value

Update page: https://sigilmods.app/patches/2026-09-29-6711

## 28 July 2026, build 6642 (adjusted)

Base stats:

- Air dash duration: 0.49s to 0.51s
- Dash duration: 0.7s to 0.72s
- Sprint speed: 1.5m/s to 1m/s

Weapon:

- Falloff end range: 2000 to 1850.394
- Falloff start range: 787 to 708.661

Ira Domini:

- Bonus Damage: 100 to 115

Update page: https://sigilmods.app/patches/2026-07-28-6642

## 30 June 2026, build 6601 (nerfed)

Ira Domini cooldown rises from 140s to 160s, so the ultimate comes up noticeably less often.

Base stats:

- Level info: 38 values changed

Ira Domini:

- Cooldown: 140s to 160s

Shared with most heroes:

- Health per boon: 45 to 43

Update page: https://sigilmods.app/patches/2026-06-30-6601

## 3 June 2026, build 6541 (adjusted)

Base stats:

- Purchase bonuses: E item slot type weapon mod 1: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 2: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 3: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 4: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 5: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE

Hex-Lined Snap Trap:

- Ability properties: Bullet armor reduction: Provided property type: MODIFIER_VALUE_BULLET_ARMOR_DAMAGE_RESIST_REDUCTION to MODIFIER_VALUE_BULLET_AND_MELEE_RESIST_REDUCTION

Update page: https://sigilmods.app/patches/2026-06-03-6541

## 22 May 2026, build 6518 (adjusted)

Consecrating Grenade:

- State after cast: in ability allow zoom: off to on
- State before cast: in ability allow zoom: off to on

Hex-Lined Snap Trap:

- State after cast: busy with action: off to on
- State before cast: busy with action: off to on

Update page: https://sigilmods.app/patches/2026-05-22-6518

## 22 May 2026, build 6514 (buffed)

Base stats:

- Health per boon: 43 to 45
- Map mod cost bonuses: 60 values changed
- Max health: 790 to 820

Gutshot:

- State after cast: busy with action: on to off
- State after cast: in ability allow zoom: off to on
- State before cast: busy with action: on to off
- State before cast: in ability allow zoom: off to on

Hex-Lined Snap Trap:

- Ability upgrades 3: Property upgrades: ability charges: none to bonus 1, property name AbilityCharges
- State after cast: busy with action: on to off
- State after cast: in ability allow zoom: off to on
- State before cast: busy with action: on to off
- State before cast: in ability allow zoom: off to on
- Charges (upgrade 3): none to 1
- Damage Taken (upgrade 3): 25% to 30%

Ira Domini:

- State after cast: in ability allow zoom: off to on
- State before cast: in ability allow zoom: off to on

Update page: https://sigilmods.app/patches/2026-05-22-6514

## 30 April 2026, build 6468 (nerfed)

Gutshot damage scaling falls from 0.8 to 0.7 and its wall-hit scaling from 0.9 to 0.8, reducing his main damage source.

Base stats:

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

Gutshot:

- Bonus Damage scaling with base weapon damage increase: 0.9 to 0.8
- Damage scaling with base weapon damage increase: 0.8 to 0.7

Shared with most heroes:

- Health per boon: 50 to 43

Update page: https://sigilmods.app/patches/2026-04-30-6468

## 10 April 2026, build 6444 (adjusted)

Hex-Lined Snap Trap:

- Behaviour flag: dont interrupt slide on cast: off to on
- Cooldown: 25s to 28s
- Immobilize Duration: 1.5s to 1.25s
- Cooldown (upgrade 1): -8s to -11s
- Immobilize Duration (upgrade 2): 0.75s to 1s

Update page: https://sigilmods.app/patches/2026-04-10-6444

## 25 March 2026, build 6413 (nerfed)

Consecrating Grenade:

- Damage scaling with base weapon damage increase: 1.2 to 1

Gutshot:

- Damage scaling with base weapon damage increase: 1 to 0.8
- Stun Duration: 0.65s to 0.6s

Update page: https://sigilmods.app/patches/2026-03-25-6413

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

- Health per boon: 45 to 50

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

## 11 March 2026, build 6387 (adjusted)

Gutshot:

- Min travel time: 0.15 to 0.05

Update page: https://sigilmods.app/patches/2026-03-11-6387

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

- Health per boon: 38 to 45
- Max health: 750 to 790

Update page: https://sigilmods.app/patches/2026-03-10-6384

## 19 February 2026, build 6329 (adjusted)

Item draft weight block cleared to null. No stat value changed, so combat numbers are the same.

Base stats:

- Item draft weights: block of 176 values to removed

Update page: https://sigilmods.app/patches/2026-02-19-6329

## 16 February 2026, build 6316 (adjusted)

Gutshot gains three new values, but the data does not show what they are, so no clear buff or nerf can be called.

Base stats:

- Added time: 1768852800 to removed

Gutshot:

- Bullets per shot: none to 12
- Spread: none to 30
- Weapon info: Uses spread pattern: none to no

Update page: https://sigilmods.app/patches/2026-02-16-6316

## 15 February 2026, build 6307 (buffed)

Gutshot:

- Wall Stun Range: 6.5m to 7m

Update page: https://sigilmods.app/patches/2026-02-15-6307

## 13 February 2026, build 6295 (adjusted)

Hex-Lined Snap Trap:

- M projectile info: Physics radius: 1.5 to 0.1

Update page: https://sigilmods.app/patches/2026-02-13-6295

## 13 February 2026, build 6293 (adjusted)

Ira Domini gained three values with no old or new numbers shown, so buff or nerf can't be judged yet.

Ira Domini:

- Headshot multiplier (far): none to 1.3x
- Headshot multiplier (near): none to 1.3x
- Weapon info: Crit bonus against np cs: none to 0.2

Update page: https://sigilmods.app/patches/2026-02-13-6293

## 12 February 2026, build 6290 (adjusted)

Snap Trap cooldown 30s to 25s and spirit scaling 1.6 to 2.2 help, but Ira Domini upgrade 2 bonus damage 150 to 65 is a major cut.

Base stats:

- Max health: 720 to 750

Consecrating Grenade:

- Ability upgrades 2: Property upgrades: burn duration: none to bonus 1.0, property name BurnDuration, street brawl bonus 
- Behaviour flag: can heal players: on to off
- Behaviour flag: can set quick cast: on to off
- Burn Duration: none to 3.5s
- Debuff Duration: 3.5s to removed
- Burn Duration (upgrade 2): none to 1s

Gutshot:

- Ability upgrades 2: Property upgrades: ability cast range: bonus 2.5m, property name AbilityCastRange to removed
- Ability upgrades 2: Property upgrades: stun duration: none to bonus 0.4, property name StunDuration
- Bonus Damage scaling with base weapon damage increase: 0.4 to 0.9
- Cooldown: 26s to 23s
- Trace distance for stun: 6.5 to removed
- Wall Stun Range: none to 6.5m
- Cast Range (upgrade 2): 2.5m to removed
- Cooldown (upgrade 2): -8s to -10s
- Stun Duration (upgrade 2): none to 0.4s

Hex-Lined Snap Trap:

- Cast Delay: 0.1s to 0.2s
- Cooldown: 30s to 25s
- Damage spirit scaling: 1.6 to 2.2
- Debuff Duration: 5s to removed
- Horizontal spawn offset: none to -40
- Reveal Duration: none to 6s
- Vertical spawn offset: -2 to 150
- Cooldown (upgrade 1): -12s to -8s
- Damage Taken (upgrade 3): 20% to 25%

Ira Domini:

- Damage scaling with base weapon damage increase: 1.7 to 1.5
- Bonus Damage (upgrade 2): 150 to 65

Update page: https://sigilmods.app/patches/2026-02-12-6290

## 12 February 2026, build 6283 (adjusted)

Ira Domini's self modifier swaps the ULTING state for a Sinclair tax state while keeping ammo-change disable; no numbers change.

Ira Domini:

- Self modifier: Enabled state mask: MODIFIER_STATE_AMMO_CHANGES_DISABLED | MODIFIER_STATE_ULTING to MODIFIER_STATE_AMMO_CHANGES_DISABLED | MODIFIER_STATE_SINCLAIR_TAX_ULT_ACTIVE

Update page: https://sigilmods.app/patches/2026-02-12-6283

## 5 February 2026, build 6245 (adjusted)

Base stats:

- Item draft weights: Upgrade aprounds: 1 to 2.4
- Item draft weights: Upgrade arcane extension: 2.4 to 1
- Item draft weights: Upgrade burst fire: 1 to 2.4
- Item draft weights: Upgrade dps aura: 1 to 2.4
- Item draft weights: Upgrade fleetfoot boots: 1 to 2.4
- Item draft weights: Upgrade imbued duration extender: 2.4 to 1
- Item draft weights: Upgrade magic reach: 2.4 to 1
- Item draft weights: Upgrade mystic reverb: none to 1
- Item draft weights: Upgrade tech bleed: 1 to removed
- Prerelease only: yes to no

Weapon:

- New ability

Melee:

- New ability

Consecrating Grenade:

- New ability

Gutshot:

- New ability

Hex-Lined Snap Trap:

- New ability

Ira Domini:

- New ability

Update page: https://sigilmods.app/patches/2026-02-05-6245

## 4 February 2026, build 6236 (adjusted)

Base stats:

- Item draft weights: Upgrade lifestrike gauntlets: 2.2 to 1.8

Update page: https://sigilmods.app/patches/2026-02-04-6236

## 2 February 2026, build 6224 (buffed)

Heavy melee damage 116 to 125 (+8%) and melee damage per boon 1.58 to 1.7 (+8%) raise the payoff of his melee-focused play.

Base stats:

- Heavy melee damage: 116 to 125
- Item draft weights: Upgrade acolytes glove: 2.2 to 1.8
- Item draft weights: Upgrade boxing glove: 2.2 to 1.8
- Item draft weights: Upgrade crushing fists: 2.2 to 1.8
- Item draft weights: Upgrade melee charge: 2.2 to 1.8
- Item draft weights: Upgrade spirit snatch: 2.2 to 1.8
- Melee damage per boon: 1.58 to 1.7

Update page: https://sigilmods.app/patches/2026-02-02-6224

## 22 January 2026, build 6127 (added)

- New hero

Weapon:

- Ability removed

Melee:

- Ability removed

ability_priest_flashbang:

- Ability removed

ability_priest_knockback:

- Ability removed

ability_priest_stackingdefense:

- Ability removed

ability_priest_weaponswap:

- Ability removed

Update page: https://sigilmods.app/patches/2026-01-22-6127

All updates: https://sigilmods.app/patches

---

Sigil is a fan project and is not affiliated with Valve. Deadlock, its game data and names are Valve's; values here are read from the game files as published.
