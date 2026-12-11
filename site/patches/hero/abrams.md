# Abrams changes in every Deadlock patch

> Every Deadlock update that changed Abrams, newest first: 62 updates since 15 Aug 2024, each value old to new from the game files. Buffed in 13, nerfed in 14. Latest: 29 Nov 2026.

62 Deadlock updates changed Abrams between 15 August 2024 and 29 November 2026, read from the game files. The latest, build 6889, changed Abrams.

## 29 November 2026, build 6889 (changed)

Shared with most heroes:

- Max health: 735 to 760

Update page: https://sigilmods.app/patches/2026-11-29-6889

## 26 November 2026, build 6871 (buffed)

Bug fixes: Shoulder Charge now slows stunned targets, and Seismic Impact no longer fires mid-air off Carbine or Grapple Arm.

Shared with most heroes:

- Bullet damage per boon: 0.1 to 0.105
- Health per boon: 49 to 51
- Max health: 800 to 735

Update page: https://sigilmods.app/patches/2026-11-26-6871

## 30 October 2026, build 6826 (buffed)

Base gun damage up 5% and Siphon Life T3 rises from 18 to 22 DPS, adding sustained damage and healing in extended fights.

Weapon:

- Bullet damage: 3.6 to 3.78

Melee:

- Ability target types: CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_TROPHY_ENEMY to CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_PICKUP_ENEMY

Siphon Life:

- Damage Per Second (upgrade 3): 18 to 22

Update page: https://sigilmods.app/patches/2026-10-30-6826

## 20 October 2026, build 6801 (adjusted)

Shoulder Charge and Siphon Life gain duration-extendable and rush-scale flags. No values change, so the feel stays the same.

Shoulder Charge:

- Affected by rush movement time scale: none to yes
- Modifier weapon power increase: Duration extendible: none to yes

Siphon Life:

- Aura modifier: Duration extendible: none to yes

Update page: https://sigilmods.app/patches/2026-10-20-6801

## 29 September 2026, build 6711 (adjusted)

Mostly engine state and weapon-info cleanup; Shoulder Charge's enemy drag state mask changes with no readable value shift.

Base stats:

- Assigned players only: no to removed
- Prerelease only: no to removed
- Purchase bonuses: block of 3 values to removed

Weapon:

- Weapon info: block of 73 values to removed
- Weapon infos: none to block of 1 value

Melee:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Infernal Resilience:

- Ability properties: Bonus health regen: Stats usage flags: IntrinsicallyProvidedInAbility to removed
- Auto intrinsic modifiers: intrinsic base: Auto register modifier value from ability property name: BonusHealthRegen
- Auto intrinsic modifiers: intrinsic base: Auto register modifier value from ability property name: BonusMaxHealth
- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Seismic Impact:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Shoulder Charge:

- Modifier charge drag enemy: Enabled state mask: MODIFIER_STATE_ABILITY_MOVEMENT_DEBUFF | MODIFIER_STATE_IGNORE_PORTALS to MODIFIER_STATE_ABILITY_MOVEMENT_DEBUFF
- Modifier toss air control lockout: Enabled state mask: MODIFIER_STATE_MOVEMENT_ABILITY_RESTRICTED to MODIFIER_STATE_MOVEMENT_INPUT_DISABLED | MODIFIER_STATE_MOVEMENT_ABILITY_ACTIVATION_RESTRICTED
- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Siphon Life:

- Aura modifier: Los check: ELOSCheck_Bounds to Bounds
- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Update page: https://sigilmods.app/patches/2026-09-29-6711

## 16 September 2026, build 6694 (adjusted)

Infernal Resilience 8% to 9% helps sustain, but Seismic Impact immunity 6s to 5s and Shoulder Charge speed 40% to 32% trim him.

Infernal Resilience:

- Damage Regenerated (upgrade 3): 8% to 9%

Seismic Impact:

- Immunity Duration (upgrade 3): 6s to 5s

Shoulder Charge:

- Move Speed (upgrade 1): 40% to 32%

Update page: https://sigilmods.app/patches/2026-09-16-6694

## 28 July 2026, build 6642 (buffed)

Dash rises from 0.7s to 0.72s as part of the slowest stamina bucket change, a small mobility improvement.

Base stats:

- Air dash duration: 0.49s to 0.51s
- Dash duration: 0.7s to 0.72s

Update page: https://sigilmods.app/patches/2026-07-28-6642

## 30 June 2026, build 6601 (nerfed)

Seismic Impact cooldown rises from 185s to 215s and health per boon drops from 52 to 49. Only a small T1 cooldown cut offsets it.

Base stats:

- Health per boon: 52 to 49
- Level info: 38 values changed

Seismic Impact:

- Cooldown: 185s to 215s
- Cooldown (upgrade 1): -35s to -30s

Shoulder Charge:

- Cooldown (upgrade 3): -20s to -18s

Siphon Life:

- Radius (upgrade 3): 3m to 2m

Update page: https://sigilmods.app/patches/2026-06-30-6601

## 3 June 2026, build 6541 (adjusted)

Base stats:

- Purchase bonuses: E item slot type weapon mod 1: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 2: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 3: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 4: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 5: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE

Shoulder Charge:

- Ability properties: Weapon damage bonus: Provided property type: MODIFIER_VALUE_ATTACK_DAMAGE_ADDITIVE_ONLY to MODIFIER_VALUE_FLAT_BULLET_DAMAGE_POST_SCALE

Update page: https://sigilmods.app/patches/2026-06-03-6541

## 22 May 2026, build 6514 (buffed)

Seismic Impact stun 0.7s to 0.8s and immunity 5s to 6s make its engage land more reliably. Modest but clean.

Base stats:

- Map mod cost bonuses: 60 values changed

Infernal Resilience:

- Ability target types: CITADEL_UNIT_TARGET_HERO_FRIENDLY to CITADEL_UNIT_TARGET_ALL_ENEMY
- Ability upgrades 1: Property upgrades: bonus health regen: bonus 1.5, property name BonusHealthRegen to removed
- Ability upgrades 1: Property upgrades: bonus max health: none to bonus 200, property name BonusMaxHealth
- Ability upgrades 2: Property upgrades: bonus max health: bonus 200, property name BonusMaxHealth to removed
- Ability upgrades 2: Property upgrades: melee lifesteal: none to bonus 18, property name MeleeLifesteal
- New modifier: infernal resilience melee (auto intrinsic modifiers)
- Non hero heal pct: none to 40
- Health Regen (upgrade 1): 1.5 to removed
- Max Health (upgrade 1): none to 200
- Max Health (upgrade 2): 200 to removed
- Melee Lifesteal (upgrade 2): none to 18%

Seismic Impact:

- Stun Duration (upgrade 2): 0.7s to 0.8s
- Immunity Duration (upgrade 3): 5s to 6s

Shoulder Charge:

- Modifier charge drag enemy: Duration reducible: none to no
- Modifier charge drag enemy: Duration reducible by crowd control diminish: none to no

Shared with most heroes:

- Health per boon: 55 to 52
- Max health: 810 to 800

Update page: https://sigilmods.app/patches/2026-05-22-6514

## 30 April 2026, build 6468 (nerfed)

Siphon Life heal drops from 80% to 70% vs heroes and 40% to 35% vs non-heroes, so his sustain in extended fights is weaker.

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

Siphon Life:

- Lifesteal: 80% to 70%
- Lifesteal vs Non-Heroes: 40% to 35%

Shared with most heroes:

- Health per boon: 62 to 55

Update page: https://sigilmods.app/patches/2026-04-30-6468

## 21 March 2026, build 6403 (buffed)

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
- Melee damage per boon: 1.58 to 1.738

Infernal Resilience:

- Damage Regenerated (upgrade 3): 7% to 8%

Seismic Impact:

- Impact height: 4 to 6
- Stun Duration (upgrade 2): 0.6s to 0.7s
- Immunity Duration (upgrade 3): 4s to 5s

Siphon Life:

- Radius: 7.5m to 8m
- Radius (upgrade 3): 3.5m to 3m

Shared with most heroes:

- Health per boon: 57 to 62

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

- Health per boon: 49 to 57
- Max health: 770 to 810

Update page: https://sigilmods.app/patches/2026-03-10-6384

## 6 March 2026, build 6359 (nerfed)

Base stats:

- Bullet damage per boon: 0.13 to 0.1

Weapon:

- Bullet damage: 3.86 to 3.6

Infernal Resilience:

- Ability upgrades 3: Property upgrades: status resistance percent: none to bonus 20, property name StatusResistancePercent
- Auto intrinsic modifiers: none to list of 1
- Max Health (upgrade 2): 150 to 200
- Debuff Resist (upgrade 3): none to 20%

Seismic Impact:

- Ability upgrades 2: Property upgrades: bonus fire rate per hero: bonus 14, property name BonusFireRatePerHero to removed
- Ability upgrades 2: Property upgrades: bonus max health per hero: bonus 100, property name BonusMaxHealthPerHero to removed
- Ability upgrades 2: Property upgrades: landing bonuses duration: bonus 25, property name LandingBonusesDuration to removed
- Ability upgrades 2: Property upgrades: stun duration: none to bonus 0.6, property name StunDuration
- Crash down input buffer: none to 0.5
- Damage: 75 to 100
- Impact Radius: 10.5m to 9m
- Buff Duration (upgrade 2): 25s to removed
- Fire Rate (upgrade 2): 14% to removed
- Max Health (upgrade 2): 100 to removed
- Stun Duration (upgrade 2): none to 0.6s
- Impact Radius (upgrade 3): none to 6m

Shoulder Charge:

- Ability upgrades 1: Property upgrades: slow duration: none to bonus 3, property name SlowDuration
- Ability upgrades 1: Property upgrades: slow percent: none to bonus 40, property name SlowPercent
- Ability upgrades 1: Property upgrades: weapon damage bonus: bonus 2.2, property name WeaponDamageBonus to removed
- Ability upgrades 1: Property upgrades: weapon power increase duration: bonus 8, property name WeaponPowerIncreaseDuration to removed
- Ability upgrades 3: Property upgrades: weapon damage bonus: none to bonus 1.5, property name WeaponDamageBonus
- Ability upgrades 3: Property upgrades: weapon power increase duration: none to bonus 6, property name WeaponPowerIncreaseDuration
- Damage: 37 to 30
- Damage spirit scaling: 1.9 to 1.4
- Stun Duration: 0.6s to 0.3s
- Move Speed (upgrade 1): none to 40%
- Slow Duration (upgrade 1): none to 3s
- Weapon Damage (upgrade 1): 2.2 to removed
- Weapon Damage Duration (upgrade 1): 8s to removed
- Stun Duration (upgrade 2): 0.45s to 0.8s
- Cooldown (upgrade 3): -18s to -20s
- Weapon Damage (upgrade 3): none to 1.5
- Weapon Damage Duration (upgrade 3): none to 6s

Siphon Life:

- Ability properties: Radius: M subclass scale function: Class: scale_function_multi_stats to scale_function_single_stat
- Ability properties: Radius: M subclass scale function: Scaling stats: ETechPower, ETechRange to removed
- Ability upgrades 3: Property upgrades 3: none to bonus 3.5m, property name Radius
- Aura modifier: Aura targeting cone angle: 100 to removed
- Aura modifier: Aura targeting cone half width: 80 to removed
- Damage Per Second: 29 to 22
- Damage Per Second spirit scaling: 0.54 to 0.6
- Lifesteal: 66% to 80%
- Lifesteal vs Non-Heroes: 33% to 40%
- Radius: 10m to 7.5m
- Radius spirit scaling: 0.0465 to removed
- Cooldown (upgrade 1): -19s to -20s
- Damage Per Second (upgrade 3): 20 to 18
- Radius (upgrade 3): none to 3.5m

Update page: https://sigilmods.app/patches/2026-03-06-6359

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

## 30 January 2026, build 6211 (nerfed)

Base stats:

- Bullet damage per boon: 0.154 to 0.13

Weapon:

- Falloff end range: 1800 to 1574.8
- Falloff start range: 787.402 to 669.291

Seismic Impact:

- Collide radius: none to 160
- Crash modifier: Collide radius: 140 to removed
- Damage: 55 to 75
- New modifier: charge drag enemy (drag modifier)
- Removed modifier: charge drag enemy (crash modifier: drag modifier)
- Stun Duration: 1.5s to 1.6s
- Fire Rate (upgrade 2): 15% to 14%

Siphon Life:

- Ability upgrades 3: Property upgrades 2: none to scale stat filter ETechPower, upgrade type EAddToScale, bonus 0.12, property name DPS
- Damage Per Second (upgrade 3): 30.6 to 20
- Damage Per Second spirit scaling (upgrade 3): none to 0.12

Update page: https://sigilmods.app/patches/2026-01-30-6211

## 29 January 2026, build 6198 (adjusted)

Base stats:

- Item draft weights: Upgrade endurance: 2.4 to 0.4

Update page: https://sigilmods.app/patches/2026-01-29-6198

## 26 January 2026, build 6169 (adjusted)

Melee target flag change only; new flag text is truncated, so the net effect on melee interactions is unclear.

Melee:

- Ability target flags: CITADEL_UNIT_TARGET_FLAG_PENETRATE_INVULNERABLE to CITADEL_UNIT_TARGET_FLAG_PENETRATE_INVULNERABLE | CITADEL_UNIT_TARGET_FLAG_ALLOW_SMALL_DEPLOYABLES

Update page: https://sigilmods.app/patches/2026-01-26-6169

## 22 January 2026, build 6127 (adjusted)

Base stats:

- Item draft weights: none to block of 176 values

Weapon:

- Ability properties: Ability charges: Disable value: 0 to -1
- Weapon info: Damage force: none to 150
- Weapon info: Zoom fov relative: none to -40

Melee:

- Melee damage taken scale: 35 to removed
- Parry victim modifier: Auto register modifier value from ability property name: MeleeDamageTakenScale to removed
- Parry victim modifier: Class: modifier_citadel_stunned to removed
- Parry victim modifier: On create response: concept TLK_CITADEL_INTERACT_WITH_ABILITY, speaker type MODIFIER_RR_SPEAKER_CASTER to removed

Infernal Resilience:

- Ability properties: Ability charges: Disable value: 0 to -1

Seismic Impact:

- Ability properties: Ability charges: Disable value: 0 to -1

Shoulder Charge:

- Ability properties: Ability charges: Disable value: 0 to -1

Siphon Life:

- Ability properties: Ability charges: Disable value: 0 to -1

Update page: https://sigilmods.app/patches/2026-01-22-6127

## 20 January 2026, build 6104 (adjusted)

Only base stat values removed, with no replacement shown, so the real effect cannot be read from the notes.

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

## 16 December 2025, build 6044 (adjusted)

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

Shared with most heroes:

- Move speed: 6.5m/s to 6.4m/s
- Sprint speed: 2m/s to 1.6m/s

Update page: https://sigilmods.app/patches/2025-12-16-6044

## 23 November 2025, build 6008 (changed)

Shared with most heroes:

- Max health: 720 to 770

Update page: https://sigilmods.app/patches/2025-11-23-6008

## 22 November 2025, build 6001 (nerfed)

Bullet damage 4.07 to 3.86 (-5%). Small gun cut on a tank; most of his pressure comes from abilities.

Weapon:

- Bullet damage: 4.07 to 3.86

Shared with most heroes:

- Stamina cooldown: 5.263s to 5s

Update page: https://sigilmods.app/patches/2025-11-22-6001

## 21 November 2025, build 5983 (adjusted)

Base stats:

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

Seismic Impact:

- Immunity Duration (upgrade 3): 3s to 4s

Shoulder Charge:

- Ability properties: Weapon damage bonus: Is ability damage property: yes to removed
- Cooldown: 37s to 33s
- Cooldown (upgrade 3): -22s to -18s

Siphon Life:

- Damage Per Second (upgrade 3): 34 to 30.6

Shared with most heroes:

- Bullet damage per boon: 0.14 to 0.154
- Stamina cooldown: 5s to 5.263s
- Bullet damage: 3.7 to 4.07

Update page: https://sigilmods.app/patches/2025-11-21-5983

## 2 October 2025, build 5920 (adjusted)

Lifesteal 60% to 66% sustains him better, but Siphon Life DPS 32 to 29 cuts his damage output by a similar amount.

Base stats:

- Level info 15: Required gold: 10200 to 10000
- Level info 16: Required gold: 11600 to 11000
- Level info 17: Required gold: 13200 to 12000
- Level info 18: Required gold: 15000 to 13200
- Level info 19: Required gold: 17000 to 15000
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

Shoulder Charge:

- Ability upgrades 1: Property upgrades: base attack damage percent: bonus 25, property name BaseAttackDamagePercent to removed
- Ability upgrades 1: Property upgrades: weapon damage bonus: none to bonus 2.2, property name WeaponDamageBonus
- Damage spirit scaling: 1.9499 to 1.9
- Modifier weapon power increase: Auto register modifier value from ability property name: BaseAttackDamagePercent
- Modifier weapon power increase: Auto register modifier value from ability property name: WeaponDamageBonus
- Weapon Damage (upgrade 1): 25% to removed
- Weapon Damage (upgrade 1): none to 2.2

Siphon Life:

- Damage Per Second: 32 to 29
- Damage Per Second spirit scaling: 0.6045 to 0.54
- Lifesteal: 60% to 66%
- Lifesteal vs Non-Heroes: 30% to 33%
- Damage Per Second (upgrade 3): 38 to 34

Update page: https://sigilmods.app/patches/2025-10-02-5920

## 4 September 2025, build 5902 (buffed)

Infernal Resilience damage regen rises from 12% to 13%, a small sustain gain for a durable frontliner.

Infernal Resilience:

- Damage Regenerated: 12% to 13%

Update page: https://sigilmods.app/patches/2025-09-04-5902

## 22 August 2025, build 5818 (adjusted)

Melee:

- Ability type: EAbilityType_Weapon to EAbilityType_Melee

Update page: https://sigilmods.app/patches/2025-08-22-5818

## 18 August 2025, build 5747 (buffed)

Base stats:

- Hero tags: none to #Citadel_Abrams_HeroTag_1, #Citadel_Abrams_HeroTag_2, #Citadel_Abrams_HeroTag_3
- Hero type: none to ECitadelHeroType_Brawler
- Prerelease only: none to no

Weapon:

- Back dash dodge dist: 55 to 50
- Bullet speed: none to 10000
- Bullet speed: none to 24000
- Parry victim modifier: Ag2 hero state: none to block of 0 values
- Side dash dodge dist: 50 to 45
- Spread (standing): 2 to 1.5
- Weapon info: Bullet speed curve: block of 4 values to removed
- Weapon info: Bullet speed curve: block of 4 values to removed
- Weapon info: Standing shoot spread penalty: 0.0, 2.0 to removed

Infernal Resilience:

- Bullet speed: none to 10000
- Weapon info: Bullet speed curve: block of 4 values to removed

Seismic Impact:

- Ability properties: Damage: Is ability damage property: none to yes
- Active modifier: Ag2 base action: none to param name 
- Active modifier: Ag2 base state: none to param name 
- Active modifier: Ag2 hero state: none to param name bull_leap_rising
- Ag2 cast completed action: none to bull_leap_cast
- Ag2 casting action: none to removed
- Ag2 channeling action: none to removed
- Boost modifier: Ag2 base action: none to param name 
- Boost modifier: Ag2 base state: none to param name 
- Boost modifier: Ag2 hero state: none to param name bull_leap_hover
- Bullet speed: none to 10000
- Crash modifier: Ag2 base action: none to param name 
- Crash modifier: Ag2 base state: none to param name 
- Crash modifier: Ag2 hero state: none to param name bull_leap_dive
- Crash modifier: Drag modifier: Ag2 base action: none to param name 
- Crash modifier: Drag modifier: Ag2 base state: none to param name 
- Crash modifier: Drag modifier: Ag2 hero state: none to param name 
- Immunity modifier: Ag2 base action: none to param name 
- Immunity modifier: Ag2 base state: none to param name 
- Immunity modifier: Ag2 hero state: none to param name 
- Landing bonuses modifier: Ag2 base action: none to param name 
- Landing bonuses modifier: Ag2 base state: none to param name 
- Landing bonuses modifier: Ag2 hero state: none to param name 
- Weapon info: Bullet speed curve: block of 4 values to removed

Shoulder Charge:

- Ability properties: Damage: Is ability damage property: none to yes
- Ag2 cast completed action: none to bull_charge_cast
- Bullet speed: none to 10000
- Modifier bull charging: Ag2 hero state: none to param name abrams_bull_charge_active
- Modifier bull charging: Enabled state mask: MODIFIER_STATE_ABILITY_MOVEMENT | MODIFIER_STATE_MANTLE_DISABLED | MODIFIER_STATE_MELEE_DISABLED | MODIFIER_STATE_SLIDING_DISABLED | MODIFIER_STATE_DUCKING_D... to MODIFIER_STATE_ABILITY_MOVEMENT | MODIFIER_STATE_MANTLE_DISABLED | MODIFIER_STATE_MELEE_DISABLED | MODIFIER_STATE_SLIDING_DISABLED | MODIFIER_STATE_DUCKING_D...
- Modifier charge drag enemy: Enabled state mask: MODIFIER_STATE_ABILITY_MOVEMENT_DEBUFF to MODIFIER_STATE_ABILITY_MOVEMENT_DEBUFF | MODIFIER_STATE_IGNORE_PORTALS
- Modifier toss air control lockout: Ag2 hero state: none to param name 
- Weapon info: Bullet speed curve: block of 4 values to removed

Siphon Life:

- Ability properties: Dps: Is ability damage property: none to yes
- Ag2 cast completed action: none to removed
- Ag2 casting action: none to removed
- Ag2 channeling action: none to removed
- Aura modifier: Ag2 hero state: none to param name syphon_active
- Bullet speed: none to 10000
- Weapon info: Bullet speed curve: block of 4 values to removed

Update page: https://sigilmods.app/patches/2025-08-18-5747

## 8 August 2025, build 5721 (nerfed)

Dash cut from 0.74s to 0.7s and air dash from 0.51s to 0.49s. Slightly less reach for closing and escaping.

Base stats:

- Air dash duration: 0.51s to 0.49s
- Dash duration: 0.74s to 0.7s

Update page: https://sigilmods.app/patches/2025-08-08-5721

## 1 August 2025, build 5714 (adjusted)

Weapon:

- State before cast: busy with action: off to on
- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on
- State while channeling: busy with action: off to on

Infernal Resilience:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Seismic Impact:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Shoulder Charge:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Siphon Life:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Update page: https://sigilmods.app/patches/2025-08-01-5714

## 29 July 2025, build 5706 (adjusted)

Shooting move speed 70% to 75% helps, but light melee 63 to 50 trims his melee brawl. Net close to even.

Base stats:

- Air dash distance: none to 8m
- Air dash duration: none to 0.51s
- Dash distance: none to 10m
- Dash duration: none to 0.74s
- M ground dash position curve: none to block of 4 values

Weapon:

- Attacks: E attack type heavy air: Cooldown on hit: 0.9 to 1
- Attacks: E attack type heavy air: Cooldown on miss: 0.9 to 1.3
- Attacks: E attack type heavy: Cooldown on hit: 0.9 to 1
- Attacks: E attack type heavy: Cooldown on miss: 0.9 to 1.3
- Heavy melee max turn rate: none to 700
- Heavy turn speed curve: none to block of 4 values
- Move speed while shooting: 70% to 75%

Shared with most heroes:

- Light melee damage: 63 to 50

Update page: https://sigilmods.app/patches/2025-07-29-5706

## 4 July 2025, build 5688 (nerfed)

Seismic Impact cooldown 170s to 185s and damage 60 to 55; Siphon Life 35 to 32 DPS. Only regen and Shoulder Charge cooldown help.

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

- Time between shots: 0.6s to 0.63s

Infernal Resilience:

- Boss damage scale: 0.7 to 1
- Damage Regenerated (upgrade 3): 6% to 7%

Seismic Impact:

- Boss damage scale: 0.7 to 1
- Cooldown: 170s to 185s
- Damage: 60 to 55
- Cooldown (upgrade 1): -40s to -35s

Shoulder Charge:

- Boss damage scale: 0.7 to 1
- Damage: 40 to 37
- Cooldown (upgrade 3): -18s to -22s

Siphon Life:

- Boss damage scale: 0.7 to 1
- Damage Per Second: 35 to 32
- Damage Per Second (upgrade 3): 40 to 38

Shared with most heroes:

- Spirit power per boon: 1.25 to 1.1

Update page: https://sigilmods.app/patches/2025-07-04-5688

## 17 June 2025, build 5668 (adjusted)

Headshot multiplier 1.9 to 1.8 is a small cut. Boss damage scale rises from 0.6 to 0.7 on several abilities.

Base stats:

- Level info: 48 values changed

Weapon:

- Headshot multiplier (far): 1.9x to 1.8x
- Headshot multiplier (near): 1.9x to 1.8x

Infernal Resilience:

- Boss damage scale: 0.6 to 0.7

Seismic Impact:

- Boss damage scale: 0.6 to 0.7

Shoulder Charge:

- Boss damage scale: 0.6 to 0.7

Siphon Life:

- Boss damage scale: 0.6 to 0.7

Shared with most heroes:

- Bullet damage per boon: 0.2263 to 0.14
- Health per boon: 78 to 49
- Melee damage per boon: 2.53 to 1.58
- Spirit power per boon: 2 to 1.25

Update page: https://sigilmods.app/patches/2025-06-17-5668

## 30 May 2025, build 5655 (buffed)

Seismic Impact:

- Toss speed: 330 to 450

Update page: https://sigilmods.app/patches/2025-05-30-5655

## 27 May 2025, build 5648 (adjusted)

Infernal Resilience regen rises 10% to 12%, but Seismic Impact cooldown goes 160s to 170s and health per boon drops 81 to 78.

Base stats:

- Health per boon: 81 to 78
- Level info 26: Use standard upgrade: no to yes

Infernal Resilience:

- Damage Regenerated: 10% to 12%
- Damage Regenerated (upgrade 3): 5% to 6%

Seismic Impact:

- Cooldown: 160s to 170s

Shoulder Charge:

- Ability upgrades 2: Property upgrades: ability cooldown: bonus -12, property name AbilityCooldown to removed
- Ability upgrades 2: Property upgrades: stun duration: none to bonus 0.45, property name StunDuration
- Ability upgrades 3: Property upgrades: ability cooldown: none to bonus -18, property name AbilityCooldown
- Ability upgrades 3: Property upgrades: slow duration: bonus 4, property name SlowDuration to removed
- Ability upgrades 3: Property upgrades: slow percent: bonus 40, property name SlowPercent to removed
- Ability upgrades 3: Property upgrades: stun duration: bonus 0.2, property name StunDuration to removed
- Stun Duration: 0.85s to 0.6s
- Cooldown (upgrade 2): -12s to removed
- Stun Duration (upgrade 2): none to 0.45s
- Cooldown (upgrade 3): none to -18s
- Debuff Duration (upgrade 3): 4s to removed
- Move Speed (upgrade 3): 40% to removed
- Stun Duration (upgrade 3): 0.2s to removed

Update page: https://sigilmods.app/patches/2025-05-27-5648

## 21 May 2025, build 5636 (changed)

Shared with most heroes:

- Melee damage per boon: 2.6714 to 2.53

Update page: https://sigilmods.app/patches/2025-05-21-5636

## 19 May 2025, build 5624 (nerfed)

Base move speed 6.8 to 6.5 slows his chase and escape; the boss damage gain only matters in objective fights.

Base stats:

- Move speed: 6.8m/s to 6.5m/s

Infernal Resilience:

- Boss damage scale: 0.5 to 0.6

Seismic Impact:

- Boss damage scale: 0.5 to 0.6

Shoulder Charge:

- Boss damage scale: 0.5 to 0.6

Siphon Life:

- Boss damage scale: 0.5 to 0.6

Update page: https://sigilmods.app/patches/2025-05-19-5624

## 11 May 2025, build 5583 (nerfed)

Seismic Impact, Shoulder Charge and Siphon Life each lose 7% of spirit scaling, trimming his bruiser damage and sustain.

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

Seismic Impact:

- Damage spirit scaling: 2.5 to 2.325

Shoulder Charge:

- Damage spirit scaling: 2.0966 to 1.9499

Siphon Life:

- Damage Per Second spirit scaling: 0.65 to 0.6045
- Radius spirit scaling: 0.05 to 0.0465

Update page: https://sigilmods.app/patches/2025-05-11-5583

## 8 May 2025, build 5554 (adjusted)

Base stats:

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

- Bullet damage: 4.05 to 3.7
- Weapon info: Bullet whiz distance: 150 to 80
- Weapon info: Bullets to fully claim orb: 4 to 1

Infernal Resilience:

- Damage Regenerated: 12% to 10%
- Damage Regenerated (upgrade 3): 5.5% to 5%

Seismic Impact:

- Cooldown: 159s to 160s
- Crash modifier: Enabled state mask: MODIFIER_STATE_AIR_DUCKING_FORCED to removed
- Crash speed: 2400 to 6000
- Crash speed scale curve: Domain maxs 1: 1 to 3
- Crash speed scale curve: M spline 1: Slope incoming: 0.1363 to 0
- Crash speed scale curve: M spline 1: Slope outgoing: 0.1363 to 0
- Crash speed scale curve: M spline 1: X: 0.0001 to 0.0003
- Crash speed scale curve: M spline 2: Slope incoming: 0.931 to 0.297
- Crash speed scale curve: M spline 2: Slope outgoing: 0.931 to 0.297
- Crash speed scale curve: M spline 2: X: 0.1348 to 0.275
- Crash speed scale curve: M spline 2: Y: 0.0184 to 0
- Crash speed scale curve: M spline 3: Slope incoming: 3.7589 to 1.2669
- Crash speed scale curve: M spline 3: Slope outgoing: 3.7589 to 1.2669
- Crash speed scale curve: M spline 3: X: 0.2171 to 0.5042
- Crash speed scale curve: M spline 3: Y: 0.202 to 0.1496
- Crash speed scale curve: M spline 4: Slope incoming: 10.9132 to 1.5181
- Crash speed scale curve: M spline 4: Slope outgoing: 10.9132 to 1.5181
- Crash speed scale curve: M spline 4: X: 0.2765 to 1.0643
- Crash speed scale curve: M spline 4: Y: 0.5509 to 1
- Crash speed scale curve: M spline 5: slope incoming 32.75547, slope outgoing 32.75547, x 0.290204, y 1.0 to removed
- Crash speed scale curve: M tangents 5: incoming tangent CURVE_TANGENT_SPLINE, outgoing tangent CURVE_TANGENT_SPLINE to removed
- Damage: 150 to 60
- Damage spirit scaling: 0.9173 to 2.5
- Impact Radius: 9m to 10.5m
- Landing time: 0.3 to 0.7
- New modifier: leap active (active modifier)
- Stun Duration: 1s to 1.5s
- Toss speed: none to 330
- Cooldown (upgrade 1): -38s to -40s

Shoulder Charge:

- Ability upgrades 1: Property upgrades: ability cooldown: bonus -19.0, property name AbilityCooldown to removed
- Ability upgrades 1: Property upgrades: base attack damage percent: none to bonus 25, property name BaseAttackDamagePercent
- Ability upgrades 1: Property upgrades: weapon power increase duration: none to bonus 8, property name WeaponPowerIncreaseDuration
- Ability upgrades 2: Property upgrades: ability cooldown: none to bonus -12, property name AbilityCooldown
- Ability upgrades 2: Property upgrades: ability duration: bonus 0.5, property name AbilityDuration to removed
- Ability upgrades 3: Property upgrades: slow duration: none to bonus 4, property name SlowDuration
- Ability upgrades 3: Property upgrades: slow percent: none to bonus 40, property name SlowPercent
- Ability upgrades 3: Property upgrades: stun duration: none to bonus 0.2, property name StunDuration
- Ability upgrades 3: Property upgrades: weapon damage bonus: bonus 5.5, property name WeaponDamageBonus to removed
- Ability upgrades 3: Property upgrades: weapon power increase duration: bonus 8, property name WeaponPowerIncreaseDuration to removed
- Duration: 1.2s to 1.4s
- Modifier weapon power increase: Auto register modifier value from ability property name: BaseAttackDamagePercent
- Modifier weapon power increase: Auto register modifier value from ability property name: WeaponDamageBonus
- New modifier: wall slam slow (slow modifier)
- Cooldown (upgrade 1): -19s to removed
- Weapon Damage (upgrade 1): none to 25%
- Weapon Damage Duration (upgrade 1): none to 8s
- Cooldown (upgrade 2): none to -12s
- Duration (upgrade 2): 0.5s to removed
- Debuff Duration (upgrade 3): none to 4s
- Move Speed (upgrade 3): none to 40%
- Stun Duration (upgrade 3): none to 0.2s
- Weapon Damage (upgrade 3): 5.5 to removed
- Weapon Damage Duration (upgrade 3): 8s to removed

Siphon Life:

- Ability upgrades 3: Property upgrades: DPS: none to bonus 40, property name DPS
- Ability upgrades 3: Property upgrades: life drain per second: bonus 40, property name LifeDrainPerSecond to removed
- Damage Per Second: none to 35
- Damage Per Second: 35 to removed
- Damage Per Second spirit scaling: none to 0.65
- Damage Per Second spirit scaling: 0.65 to removed
- Lifesteal: 75% to 60%
- Lifesteal vs Non-Heroes: 40% to 30%
- Damage Per Second (upgrade 3): none to 40
- Damage Per Second (upgrade 3): 40 to removed

Shared with most heroes:

- Health per boon: 34 to 81
- Max health: 570 to 720

Update page: https://sigilmods.app/patches/2025-05-08-5554

## 4 April 2025, build 5524 (changed)

Shared with most heroes:

- Sprint speed: 1.5m/s to 2m/s

Update page: https://sigilmods.app/patches/2025-04-04-5524

## 19 March 2025, build 5517 (changed)

Shared with most heroes:

- Sprint speed: 1m/s to 1.5m/s

Update page: https://sigilmods.app/patches/2025-03-19-5517

## 25 February 2025, build 5496 (buffed)

Shoulder Charge now applies a movement debuff to enemies it drags, which should help him hold targets after engaging.

Base stats:

- Readability: 4 to removed

Weapon:

- Ag2 source name: none to melee
- Ag2 source name: none to weapon
- Attacks: E attack type slide: Speed bonus curve: none to removed
- Cancel ability key: +in_cancel_ability to removed
- Cancel ability key: +in_cancel_ability to removed

Infernal Resilience:

- Cancel ability key: +in_cancel_ability to removed

Seismic Impact:

- Cancel ability key: +in_cancel_ability to removed

Shoulder Charge:

- Cancel ability key: +in_cancel_ability to removed
- Modifier bull charging: Enabled state mask: MODIFIER_STATE_MANTLE_DISABLED | MODIFIER_STATE_MELEE_DISABLED | MODIFIER_STATE_SLIDING_DISABLED | MODIFIER_STATE_DUCKING_DISABLED to MODIFIER_STATE_ABILITY_MOVEMENT | MODIFIER_STATE_MANTLE_DISABLED | MODIFIER_STATE_MELEE_DISABLED | MODIFIER_STATE_SLIDING_DISABLED | MODIFIER_STATE_DUCKING_D...
- Modifier charge drag enemy: Enabled state mask: none to MODIFIER_STATE_ABILITY_MOVEMENT_DEBUFF

Siphon Life:

- Cancel ability key: +in_cancel_ability to removed

Shared with most heroes:

- Sprint speed: 0.5m/s to 1m/s

Update page: https://sigilmods.app/patches/2025-02-25-5496

## 28 January 2025, build 5481 (adjusted)

Weapon:

- Boss damage scale: none to 1

Infernal Resilience:

- Boss damage scale: none to 0.5

Seismic Impact:

- Boss damage scale: none to 0.5

Shoulder Charge:

- Boss damage scale: none to 0.5

Siphon Life:

- Boss damage scale: none to 0.5

Update page: https://sigilmods.app/patches/2025-01-28-5481

## 27 January 2025, build 5477 (buffed)

Infernal Resilience regeneration rises from 11% to 12%, a small sustain gain in extended fights.

Infernal Resilience:

- Damage regenerated: 11% to 12%

Update page: https://sigilmods.app/patches/2025-01-27-5477

## 19 January 2025, build 5474 (changed)

Shared with most heroes:

- Bullet damage per boon: 0.2514 to 0.2263
- Bullet damage: 4.5 to 4.05

Update page: https://sigilmods.app/patches/2025-01-19-5474

## 17 January 2025, build 5458 (adjusted)

Base stats:

- Seasonal bodygroup: hat to removed

Update page: https://sigilmods.app/patches/2025-01-17-5458

## 17 December 2024, build 5437 (adjusted)

Base stats:

- Seasonal bodygroup: none to hat

Update page: https://sigilmods.app/patches/2024-12-17-5437

## 14 December 2024, build 5433 (buffed)

Siphon Life DPS spirit scaling 0.5 to 0.65 is a clear buff. Bullet damage 4.675 to 4.5 partly offsets it in basic attacks.

Weapon:

- Ability properties: Melee damage taken scale: Stats usage flags: none to ConditionallyApplied
- Ability properties: Melee damage taken scale: Usage flags: APUsageFlag_ModifierConditional to removed
- Bullet damage: 4.675 to 4.5

Infernal Resilience:

- Ability properties: Bonus health regen: Stats usage flags: none to IntrinsicallyProvidedInAbility
- Ability properties: Bonus max health: Provided property type: none to MODIFIER_VALUE_HEALTH_MAX
- Ability properties: Bonus max health: Stats usage flags: none to IntrinsicallyProvidedInAbility

Seismic Impact:

- Ability properties: Bonus fire rate per hero: Stats usage flags: none to ConditionallyApplied
- Ability properties: Bonus fire rate per hero: Usage flags: APUsageFlag_ModifierConditional to removed
- Behaviour flag: deactivate crouch toggle on cast: off to on

Shoulder Charge:

- Ability properties: Weapon damage bonus: Stats usage flags: none to ConditionallyApplied
- Ability properties: Weapon damage bonus: Usage flags: APUsageFlag_ModifierConditional to removed
- Behaviour flag: deactivate crouch toggle on cast: off to on

Siphon Life:

- Damage Per Second spirit scaling: 0.5 to 0.65

Shared with most heroes:

- Sprint speed: 0m/s to 0.5m/s

Update page: https://sigilmods.app/patches/2024-12-14-5433

## 26 November 2024, build 5402 (nerfed)

Siphon Life gains a line-of-sight check, so enemies behind walls are no longer drained. Also gets the 55/50 dodge distances.

Weapon:

- Back dash dodge dist: none to 55
- Side dash dodge dist: none to 50

Siphon Life:

- Aura modifier: Los check: none to ELOSCheck_Bounds

Update page: https://sigilmods.app/patches/2024-11-26-5402

## 21 November 2024, build 5375 (adjusted)

Base regen 1 to 1.5 helps, but Siphon Life heal vs heroes 100% to 75% and Infernal Resilience 14% to 11% trim his core healing.

Base stats:

- Boon count per boon: none to 1
- Health regen: 1/s to 1.5/s

Weapon:

- Weapon info: Bullets to fully claim orb: none to 4

Infernal Resilience:

- Damage regenerated: 14% to 11%
- Damage regenerated (upgrade 3): 7% to 5.5%

Seismic Impact:

- Crash modifier: Collide radius: 120 to 140

Siphon Life:

- Ability properties: Radius: M subclass scale function: Scaling stats: none to ETechPower, ETechRange
- Damage Per Second spirit scaling: 0.36 to 0.5
- Heal vs Heroes: 100% to 75%
- Heal vs Non-Heroes: 50% to 40%
- Radius spirit scaling: none to 0.05

Update page: https://sigilmods.app/patches/2024-11-21-5375

## 15 November 2024, build 5363 (adjusted)

Siphon Life:

- Behaviour flag: dont interrupt melee on cast: on to off

Update page: https://sigilmods.app/patches/2024-11-15-5363

## 7 November 2024, build 5339 (buffed)

Siphon Life spirit scaling 0.3 to 0.36 and faster melee attack cooldowns outweigh Infernal Resilience regen dropping 15% to 14%.

Weapon:

- Attacks: E attack type heavy air: Cooldown on hit: 1.035 to 0.9
- Attacks: E attack type heavy air: Cooldown on miss: 1.035 to 0.9
- Attacks: E attack type heavy: Cooldown on hit: 1.035 to 0.9
- Attacks: E attack type heavy: Cooldown on miss: 1.035 to 0.9
- Attacks: E attack type light: Cooldown on hit: 0.8625 to 0.75
- Attacks: E attack type light: Cooldown on miss: 0.8625 to 0.75
- Attacks: E attack type slide: Cooldown on hit: 1.15 to 1
- Attacks: E attack type slide: Cooldown on miss: 1.15 to 1

Infernal Resilience:

- Damage regenerated: 15% to 14%
- Regeneration Time: 18s to 20s
- Damage regenerated (upgrade 3): 8% to 7%

Shoulder Charge:

- End charge velocity scale: none to 1

Siphon Life:

- Damage Per Second spirit scaling: 0.3 to 0.36

Update page: https://sigilmods.app/patches/2024-11-07-5339

## 24 October 2024, build 5297 (nerfed)

Base stats:

- Level info 17: Required gold: 12000 to 11500
- Level info 18: Bonus currencies: none to e ability points 1
- Level info 18: Required gold: 13000 to 12500
- Level info 22: Required gold: 18000 to 17000
- Level info 23: Required gold: 20000 to 18000
- Level info 24: Required gold: 22000 to 19000
- Level info 24: Use standard upgrade: none to yes
- Level info 25: Required gold: 24000 to 21500
- Level info 26: Required gold: 27000 to 23500
- Level info 27: Required gold: 30000 to 25500
- Level info 28: Required gold: 33000 to 27500
- Level info 29: Required gold: 36000 to 30000
- Level info 30: Required gold: 39000 to 33000
- Level info 31: Required gold: 42000 to 35000
- Level info 32: Required gold: 45000 to 37000
- Level info 33: Required gold: 48000 to 39000
- Level info 34: none to block of 2 values
- Level info 35: none to block of 2 values
- Level info 36: none to block of 2 values
- Level info 37: none to block of 2 values

Weapon:

- Attacks: E attack type heavy air: Cooldown on hit: 0.9 to 1.035
- Attacks: E attack type heavy air: Cooldown on miss: 0.9 to 1.035
- Attacks: E attack type heavy: Cooldown on hit: 0.9 to 1.035
- Attacks: E attack type heavy: Cooldown on miss: 0.9 to 1.035
- Attacks: E attack type light: Cooldown on hit: 0.75 to 0.8625
- Attacks: E attack type light: Cooldown on miss: 0.75 to 0.8625
- Attacks: E attack type slide: Cooldown on hit: 1 to 1.15
- Attacks: E attack type slide: Cooldown on miss: 1 to 1.15
- Falloff start range: 866 to 787.402

Update page: https://sigilmods.app/patches/2024-10-24-5297

## 10 October 2024, build 5247 (adjusted)

Boon health up 32 to 34 but base max health down 600 to 570. Tankier in long fights, slightly squishier when first spawned.

Base stats:

- Headshot damage bonus: none to 1x
- Health per boon: 32 to 34
- Max health: 600 to 570

Seismic Impact:

- Hover input acceleration: none to 20
- Hover input speed max: none to 200
- Hover speed decay: none to 0.9

Shoulder Charge:

- Camera distance: 450 to removed
- Camera turn rate max: none to 200

Siphon Life:

- Behaviour flag: dont interrupt melee on cast: off to on

Shared with most heroes:

- Move speed: 6.5m/s to 6.8m/s

Update page: https://sigilmods.app/patches/2024-10-10-5247

## 26 September 2024, build 5201 (buffed)

Siphon Life DPS spirit scaling rises 0.2359 to 0.3 (+27%), a clear gain that outweighs the small Infernal Resilience regen trim.

Base stats:

- Level info 21: Use standard upgrade: none to yes
- Level info 22: Use standard upgrade: none to yes
- Level info 23: Use standard upgrade: none to yes

Weapon:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_HIDDEN | CITADEL_ABILITY_BEHAVIOR_SILENT_CAST_FAILURE_FEEDBACK  | CITADEL_ABILITY_BEHAVIOR_NOT_SILENCABLE | CITADEL_ABILITY_BEHAVIOR... to removed
- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_DONT_INTERRUPT_SPRINT | CITADEL_ABILITY_BEHAVIOR_IS_PRIMARY_WEAPON | CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_S... to removed
- Attacks: E attack type heavy: Attack event time: 0.95 to removed
- Attacks: E attack type slide: none to block of 9 values
- Behaviour flag: castable while hidden: off to on
- Behaviour flag: disarmable: off to on
- Behaviour flag: dont interrupt sprint: off to on
- Behaviour flag: hidden: off to on
- Behaviour flag: is primary weapon: off to on
- Behaviour flag: no target: off to on
- Behaviour flag: no target: off to on
- Behaviour flag: not silencable: off to on
- Behaviour flag: not silencable: off to on
- Behaviour flag: silent cast failure feedback: off to on
- Behaviour flag: silent cast failure feedback: off to on
- Behaviour flag: weapon toggle: off to on

Infernal Resilience:

- Damage regenerated: 16% to 15%
- Damage regenerated (upgrade 3): 9% to 8%

Seismic Impact:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVIOR_MOVEMENT to removed
- Behaviour flag: displays damage impact: off to on
- Behaviour flag: movement: off to on
- Behaviour flag: no target: off to on

Shoulder Charge:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_DONT_TRIGGER_POST_CAST_ON_CAST_COMPLETE | CITADEL_ABILITY_BEHAVIOR_MOVEMENT to removed
- Behaviour flag: dont trigger post cast on cast complete: off to on
- Behaviour flag: movement: off to on
- Behaviour flag: no target: off to on

Siphon Life:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_CASTABLE_WHILE_BUSY to removed
- Behaviour flag: castable while busy: off to on
- Behaviour flag: no target: off to on
- Damage Per Second spirit scaling: 0.2359 to 0.3

Shared with most heroes:

- Bullet damage per boon: 0.32 to 0.2514
- Melee damage per boon: 3.4 to 2.6714

Update page: https://sigilmods.app/patches/2024-09-26-5201

## 12 September 2024, build 5136 (nerfed)

Ult 150s to 159s, Shoulder Charge stun 1s to 0.85s and turn rate 180 to 140, regen 17% to 16%. Weaker across the kit.

Weapon:

- Cancel ability key: none to +in_cancel_ability
- Cancel ability key: none to +in_cancel_ability

Infernal Resilience:

- Damage regenerated: 17% to 16%

Seismic Impact:

- Cooldown: 150s to 159s
- Cooldown (upgrade 1): -40s to -38s

Shoulder Charge:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_MOVEMENT to CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_DONT_TRIGGER_POST_CAST_ON_CAST_COMPLETE | CITADEL_ABILITY_BEHAVIOR_MOVEMENT
- Cooldown: 35s to 37s
- Stun Duration: 1s to 0.85s
- Turn rate max: 180 to 140
- Cooldown (upgrade 1): -20s to -19s

Siphon Life:

- Cooldown: 40s to 42s
- Cooldown (upgrade 1): -20s to -19s

Update page: https://sigilmods.app/patches/2024-09-12-5136

## 29 August 2024, build 5100 (nerfed)

Infernal Resilience regeneration time 16s to 18s, so the health regen begins later after taking damage.

Base stats:

- Bound abilities: E slot ability climb rope: none to citadel_ability_climb_rope
- Level info: 38 values changed

Infernal Resilience:

- Regeneration Time: 16s to 18s

Update page: https://sigilmods.app/patches/2024-08-29-5100

## 15 August 2024, build 5059 (nerfed)

Base stats:

- Ability duration scale: none to 1
- Ability range scale: none to 1

Infernal Resilience:

- Cancel ability key: +in_mantle to +in_cancel_ability

Seismic Impact:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT to CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVIOR_MOVEMENT
- Cancel ability key: +in_mantle to +in_cancel_ability
- Charge drag vertical offset: -30 to removed
- Charge radius: 75 to removed
- Crash modifier: Collide radius: none to 120
- Crash modifier: Drag modifier: Forward offset: none to 200
- Crash modifier: Drag modifier: Vertical offset: none to 0
- Damage: 175 to 150
- Drag speed: 2000 to removed

Shoulder Charge:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_NO_TARGET to CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_MOVEMENT
- Cancel ability key: +in_mantle to +in_cancel_ability
- Interrupted by: silence movement abilites: on to off
- Modifier charge drag enemy: Forward offset: none to 120
- Modifier charge drag enemy: Vertical offset: none to 30
- Toss speed: 300 to 0
- Wall stun look ahead dist: none to 100

Siphon Life:

- Cancel ability key: +in_mantle to +in_cancel_ability

Update page: https://sigilmods.app/patches/2024-08-15-5059

All updates: https://sigilmods.app/patches

---

Sigil is a fan project and is not affiliated with Valve. Deadlock, its game data and names are Valve's; values here are read from the game files as published.
