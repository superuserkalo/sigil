# Calico changes in every Deadlock patch

> Every Deadlock update that changed Calico, newest first: 58 updates since 17 Jan 2025, each value old to new from the game files. Buffed in 10, nerfed in 19. Latest: 29 Nov 2026.

58 Deadlock updates changed Calico between 17 January 2025 and 29 November 2026, read from the game files. The latest, build 6889, buffed Calico.

## 29 November 2026, build 6889 (buffed)

Weapon:

- Bullet damage: 1.84 to 1.91

Shared with most heroes:

- Max health: 670 to 695

Update page: https://sigilmods.app/patches/2026-11-29-6889

## 26 November 2026, build 6871 (buffed)

Leaping Slash impact damage 90 to 100 and cooldown refund 50% to 60% at upgrade 3 make the slash more rewarding.

Leaping Slash:

- Enemy stop check radius: none to 60
- Cooldown Refund (upgrade 3): 50% to 60%
- Impact Damage (upgrade 3): 90 to 100

Shared with most heroes:

- Bullet damage per boon: 0.043 to 0.045
- Health per boon: 37 to 39
- Max health: 730 to 670

Update page: https://sigilmods.app/patches/2026-11-26-6871

## 30 October 2026, build 6826 (buffed)

Leaping Slash T3 impact damage rises from 60 to 90 and Ava T3 duration from 6s to 8s, giving more burst and more damage amp.

Melee:

- Ability target types: CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_TROPHY_ENEMY to CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_PICKUP_ENEMY

Ava:

- Damage amp duration (upgrade 3): 6 to 8

Leaping Slash:

- Impact Damage (upgrade 3): 60 to 90

Update page: https://sigilmods.app/patches/2026-10-30-6826

## 20 October 2026, build 6801 (adjusted)

Ava's buff and damage amp modifiers gain extendable flags, and Leaping Slash gets a rush-scale flag. No values change.

Ava:

- Buff modifier: Duration extendible: none to yes
- Damage amp modifier: Duration extendible: none to yes

Gloom Bombs:

- M projectile info: block of 16 values to removed
- Projectile infos: none to block of 1 value

Leaping Slash:

- Affected by rush movement time scale: none to yes

Update page: https://sigilmods.app/patches/2026-10-20-6801

## 29 September 2026, build 6711 (adjusted)

Base stats:

- Assigned players only: no to removed
- Prerelease only: no to removed
- Purchase bonuses: block of 3 values to removed

Weapon:

- Weapon info: block of 67 values to removed
- Weapon infos: none to block of 1 value

Melee:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Ava:

- Behaviour flag: inhibit soft camera collision: on to off
- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Gloom Bombs:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Leaping Slash:

- State after cast: movement ability restricted: on to off
- State after cast: movement input disabled: off to on
- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Return to Shadows:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Update page: https://sigilmods.app/patches/2026-09-29-6711

## 28 July 2026, build 6642 (nerfed)

Ava T2 move speed falls from 45% to 40% and T3 damage amp from 20% to 18%, weakening her mobility and damage.

Ava:

- Max bonus move speed percent (upgrade 2): 45% to 40%
- Damage (upgrade 3): 20% to 18%

Update page: https://sigilmods.app/patches/2026-07-28-6642

## 30 June 2026, build 6601 (nerfed)

Return to Shadows cooldown rises from 100s to 115s, and its first upgrade reduces it less, from -25s to -20s.

Base stats:

- Level info: 38 values changed

Return to Shadows:

- Cooldown: 100s to 115s
- Cooldown (upgrade 1): -25s to -20s

Shared with most heroes:

- Health per boon: 39 to 37

Update page: https://sigilmods.app/patches/2026-06-30-6601

## 11 June 2026, build 6572 (buffed)

Gloom Bombs:

- Debuff modifier: Attributes: MODIFIER_ATTRIBUTE_MULTIPLE to removed
- Debuff modifier: Auto register modifier value from ability property name: MeleeResistReduction to removed
- Debuff modifier: Class: modifier_base to modifier_nano_cluster_grenade_debuff
- Melee Resist (upgrade 2): -5% to -6%
- Melee Resist Reduction Duration (upgrade 2): 5s to 6s

Return to Shadows:

- Damage: 140 to 150
- Damage (upgrade 2): 65 to 75
- Heal Amount (upgrade 3): 350 to 450

Update page: https://sigilmods.app/patches/2026-06-11-6572

## 3 June 2026, build 6542 (nerfed)

Gloom Bombs upgraded melee resist flips from 5% to -5%: a minor added melee vulnerability, rarely decisive.

Gloom Bombs:

- Melee Resist (upgrade 2): 5% to -5%

Update page: https://sigilmods.app/patches/2026-06-03-6542

## 3 June 2026, build 6541 (adjusted)

Base stats:

- Purchase bonuses: E item slot type weapon mod 1: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 2: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 3: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 4: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 5: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE

Ava:

- Ability properties: Cat form damage dealt reduction: Provided property type: MODIFIER_VALUE_MELEEATTACK_DAMAGE_PERCENTAGE to MODIFIER_VALUE_MELEE_DAMAGE_MULTIPLIER

Gloom Bombs:

- Ability properties: Melee resist reduction: Provided property type: MODIFIER_VALUE_MELEE_DAMAGE_INCREASE_PERCENT to MODIFIER_VALUE_MELEE_RESIST_REDUCTION

Return to Shadows:

- Ability properties: Outgoing damage percent: Provided property type: MODIFIER_VALUE_DAMAGE_PERCENT to MODIFIER_VALUE_ALL_DAMAGE_MULTIPLIER

Update page: https://sigilmods.app/patches/2026-06-03-6541

## 22 May 2026, build 6518 (adjusted)

Gloom Bombs:

- State after cast: busy with action: off to on
- State before cast: busy with action: off to on

Update page: https://sigilmods.app/patches/2026-05-22-6518

## 22 May 2026, build 6514 (nerfed)

Gloom Bombs lose their bonus damage vs barrier (75 to removed), which weakens its answer to shielded targets.

Base stats:

- Allowed in tunnels: none to yes
- Map mod cost bonuses: 60 values changed

Gloom Bombs:

- Ability upgrades 2: Property upgrades: bonus damage vs barrier: bonus 75, property name BonusDamageVsBarrier to removed
- Ability upgrades 2: Property upgrades: melee resist reduction: none to bonus 5, property name MeleeResistReduction
- Ability upgrades 2: Property upgrades: melee resist reduction duration: none to bonus 5, property name MeleeResistReductionDuration
- New modifier: nano gloom bomb debuff (debuff modifier)
- State after cast: busy with action: on to off
- State after cast: in ability allow zoom: off to on
- State before cast: busy with action: on to off
- State before cast: in ability allow zoom: off to on
- Bonus damage vs barrier (upgrade 2): 75 to removed
- Melee Resist (upgrade 2): none to 5%
- Melee Resist Reduction Duration (upgrade 2): none to 5s

Leaping Slash:

- Ability properties: Heal amount: M subclass scale function: Scaling stats: ETechPower, EHealingOutput to removed

Shared with most heroes:

- Health per boon: 42 to 39
- Max health: 740 to 730

Update page: https://sigilmods.app/patches/2026-05-22-6514

## 30 April 2026, build 6468 (adjusted)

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

Shared with most heroes:

- Health per boon: 49 to 42

Update page: https://sigilmods.app/patches/2026-04-30-6468

## 25 March 2026, build 6413 (buffed)

Leaping Slash gains 10 impact damage, a flat addition that helps its engage and chase without changing its rhythm.

Leaping Slash:

- Impact Damage: 0 to 10

Update page: https://sigilmods.app/patches/2026-03-25-6413

## 21 March 2026, build 6403 (nerfed)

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

Leaping Slash:

- Cooldown: 11s to 13s
- Impact Damage scaling with light melee damage: 1.2 to 0.8
- Bonus Souls Per Assassination (upgrade 2): 225 to 200
- Bounty Duration (upgrade 2): 4s to 3s

Return to Shadows:

- Cooldown: 90s to 100s
- Move Speed: 30% to 20%

Shared with most heroes:

- Health per boon: 44 to 49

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

## 10 March 2026, build 6384 (nerfed)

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
- Move speed: 7.2m/s to 6.8m/s

Leaping Slash:

- Impact Damage scaling with light melee damage: 1.5 to 1.2
- Bonus Souls Per Assassination (upgrade 2): 300 to 225

Shared with most heroes:

- Health per boon: 37 to 44
- Max health: 700 to 740

Update page: https://sigilmods.app/patches/2026-03-10-6384

## 8 March 2026, build 6377 (nerfed)

Gloom Bombs loses its damage upgrade (15 bonus removed), trimming the ability's burst damage.

Gloom Bombs:

- Ability upgrades 2: Property upgrades: damage: bonus 15, property name Damage to removed
- Damage (upgrade 2): 15 to removed

Update page: https://sigilmods.app/patches/2026-03-08-6377

## 6 March 2026, build 6359 (adjusted)

Base stats:

- Bullet damage per boon: 0.0484 to 0.043

Weapon:

- Bullet damage: 2.09 to 1.84
- Bullet gravity: 0.8x to 0x
- Bullets per shot: 8 to 9
- Weapon info: Aiming shoot spread penalty 2: 0.5 to 0.4
- Weapon info: Scatter offsets 1 2: 1.5 to 0
- Weapon info: Scatter offsets 2 1: 1.5 to 0
- Weapon info: Scatter offsets 2 2: 0 to 1.5
- Weapon info: Scatter offsets 3 1: -1.5 to 1.5
- Weapon info: Scatter offsets 4 1: 0 to -1.5
- Weapon info: Scatter offsets 4 2: -1.5 to 0
- Weapon info: Scatter offsets 5 1: 0.75 to 0
- Weapon info: Scatter offsets 5 2: 0.75 to -1.5
- Weapon info: Scatter offsets 6 1: -0.75 to 0.75
- Weapon info: Scatter offsets 6 2: -0.75 to 0.75
- Weapon info: Scatter offsets 7 1: 0.75 to -0.75
- Weapon info: Scatter offsets 8 1: -0.75 to 0.75
- Weapon info: Scatter offsets 8 2: 0.75 to -0.75
- Weapon info: Scatter offsets 9: none to -0.75, 0.75
- Weapon info: Shoot spread penalty per shot: 0.5 to 1

Ava:

- Ability upgrades 2: Property upgrades: bonus move speed percent: bonus 45, property name BonusMoveSpeedPercent to removed
- Ability upgrades 2: Property upgrades: health regen: none to bonus 15, property name HealthRegen
- Ability upgrades 2: Property upgrades: max bonus move speed percent: none to bonus 45, property name MaxBonusMoveSpeedPercent
- Ability upgrades 3: Property upgrades: ability cooldown: bonus -20, property name AbilityCooldown to removed
- Ability upgrades 3: Property upgrades: damage amp build duration: none to bonus 10, property name DamageAmpBuildDuration
- Ability upgrades 3: Property upgrades: damage amp duration: none to bonus 6, property name DamageAmpDuration
- Ability upgrades 3: Property upgrades: health regen: bonus 35, property name HealthRegen to removed
- Ability upgrades 3: Property upgrades: outgoing damage percent: none to bonus 20, property name OutgoingDamagePercent
- Buff Duration: 16s to 15s
- Cooldown: 45s to 30s
- Max bonus move speed percent: none to 65%
- Min bonus move speed percent: none to 30%
- Move Speed: 65% to removed
- New modifier: damageamp (damage amp modifier)
- Speed build duration: none to 4s
- Speed lost duration: 2 to removed
- Buff Duration (upgrade 1): 14s to 15s
- Health Regen (upgrade 2): none to 15
- Max bonus move speed percent (upgrade 2): none to 45%
- Move Speed (upgrade 2): 45% to removed
- Cooldown (upgrade 3): -20s to removed
- Damage (upgrade 3): none to 20%
- Damage amp build duration (upgrade 3): none to 10
- Damage amp duration (upgrade 3): none to 6
- Health Regen (upgrade 3): 35 to removed

Gloom Bombs:

- Ability properties: Grenade count: M subclass scale function: none to block of 0 values
- Ability upgrades 2: Property upgrades: bonus damage vs barrier: none to bonus 75, property name BonusDamageVsBarrier
- M projectile info: Trigger radius: 10 to 15
- Bonus damage vs barrier (upgrade 2): none to 75
- Damage (upgrade 2): 16.2 to 15

Leaping Slash:

- Ability target types: CITADEL_UNIT_TARGET_TROPHY_FRIENDLY | CITADEL_UNIT_TARGET_ALL_ENEMY to CITADEL_UNIT_TARGET_HERO_ENEMY | CITADEL_UNIT_TARGET_BUILDING_ENEMY
- Ability targeting location: CITADEL_ABILITY_TARGETING_LOCATION_SELF to CITADEL_ABILITY_TARGETING_LOCATION_UNIT
- Ability targeting shape: CITADEL_ABILITY_TARGETING_SHAPE_LINE to CITADEL_ABILITY_TARGETING_SHAPE_CONE
- Ability upgrades 2: Property upgrades: bonus gold on kill: none to bonus 300, property name BonusGoldOnKill
- Ability upgrades 2: Property upgrades: bounty duration: none to bonus 4, property name BountyDuration
- Behaviour flag: no target: off to on
- Cast Range: 0m to 9m
- Dash Range: 9m to removed
- Ground break off angle: none to 6
- Include extra2 d cone: none to no
- M deployment info: none to cast from center False
- New modifier: bounty (bounty modifier)
- Slash Radius: 4.5m to 4m
- Speed curve: none to block of 4 values
- Targeting cone angle: none to 60
- Targeting cone half width: none to 10
- Bonus Souls Per Assassination (upgrade 2): none to 300
- Bounty Duration (upgrade 2): none to 4s
- Impact Damage (upgrade 2): 49.5 to removed
- Impact Damage (upgrade 3): none to 60

Return to Shadows:

- Ability upgrades 3: Property upgrades: buff duration: bonus 6s, property name BuffDuration to removed
- Ability upgrades 3: Property upgrades: heal amount: none to bonus 350, property name HealAmount
- Ability upgrades 3: Property upgrades: outgoing damage percent: bonus 18, property name OutgoingDamagePercent to removed
- Ability upgrades 3: Property upgrades: refund cooldowns: none to bonus 1, property name RefundCooldowns
- Debuff modifier: Auto register modifier value from ability property name: CombatBarrier
- State while channeling: ducking disabled: off to on
- State while channeling: flying: off to on
- Uses flight controls: none to yes
- Z acceleration: none to 800
- Damage (upgrade 2): 67.5 to 65
- Buff Duration (upgrade 3): 6s to removed
- Damage (upgrade 3): 18% to removed
- Heal Amount (upgrade 3): none to 350
- Refund cooldowns (upgrade 3): none to 1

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

## 2 February 2026, build 6224 (adjusted)

Base stats:

- Item draft weights: Upgrade melee charge: 2.2 to 1.8

Update page: https://sigilmods.app/patches/2026-02-02-6224

## 30 January 2026, build 6211 (adjusted)

Only a Street Brawl cooldown value of 60 was added to Return to Shadows. No direct effect on standard matches.

Return to Shadows:

- Ability properties: Ability cooldown: Street brawl value: none to 60

Update page: https://sigilmods.app/patches/2026-01-30-6211

## 26 January 2026, build 6169 (adjusted)

Melee target flag change only; effect is unclear because the flag value is cut off in the data.

Melee:

- Ability target flags: CITADEL_UNIT_TARGET_FLAG_PENETRATE_INVULNERABLE to CITADEL_UNIT_TARGET_FLAG_PENETRATE_INVULNERABLE | CITADEL_UNIT_TARGET_FLAG_ALLOW_SMALL_DEPLOYABLES

Update page: https://sigilmods.app/patches/2026-01-26-6169

## 22 January 2026, build 6127 (adjusted)

Leaping Slash gains three values and Gloom Bombs gains four, with Ava's dependent abilities reshuffled. Direction is unclear.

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

Ava:

- Ability properties: Ability charges: Disable value: 0 to -1
- Dependent abilities: none to ability nano catform pounce None, ability nano catform trigger None
- Dependent abilities: ability_nano_catform_trigger, ability_nano_catform_pounce to removed

Gloom Bombs:

- Ability properties: Ability charges: Disable value: 0 to -1
- Ag2 cast completed action: none to ability_gloom_bombs_cast_completed
- Ag2 casting action: none to ability_gloom_bombs_casting
- Ag2 source name: none to calico_ability_gloom_bombs
- Dependent abilities: none to block of 0 values
- Dependent abilities: none to removed

Leaping Slash:

- Ability properties: Ability charges: Disable value: 0 to -1
- Ag2 cast completed action: none to ability_leaping_slash_cast_completed
- Ag2 casting action: none to ability_leaping_slash_casting
- Ag2 source name: none to calico_ability_leaping_slash

Return to Shadows:

- Ability properties: Ability charges: Disable value: 0 to -1

Update page: https://sigilmods.app/patches/2026-01-22-6127

## 20 January 2026, build 6104 (adjusted)

Ava gains a tiny-character state flag and base stats lose values; the data does not state the effect on targeting or hits.

Base stats:

- Collision height: 80 to removed
- Collision radius: 20 to removed
- Step height: 32 to removed

Ava:

- Buff modifier: Enabled state mask: none to MODIFIER_STATE_IS_TINY_CHARACTER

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

- Move speed: 7.3m/s to 7.2m/s
- Sprint speed: 2m/s to 1.6m/s

Update page: https://sigilmods.app/patches/2025-12-16-6044

## 23 November 2025, build 6008 (changed)

Shared with most heroes:

- Max health: 650 to 700

Update page: https://sigilmods.app/patches/2025-11-23-6008

## 22 November 2025, build 6001 (nerfed)

Bullet damage 2.2 to 2.09 (-5%). Small drop on a low base gun value, so the practical effect is minor.

Weapon:

- Bullet damage: 2.2 to 2.09

Shared with most heroes:

- Stamina cooldown: 5.263s to 5s

Update page: https://sigilmods.app/patches/2025-11-22-6001

## 21 November 2025, build 5983 (nerfed)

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

- Ammo: 10 to 12
- Headshot multiplier (far): 1.8x to 1.65x
- Headshot multiplier (near): 1.8x to 1.65x
- Reload time: 2.5s to 2.6s

Gloom Bombs:

- Cooldown: 12s to 14s
- Damage (upgrade 2): 18 to 16.2

Leaping Slash:

- Damage (upgrade 2): 55 to 49.5

Return to Shadows:

- Damage (upgrade 2): 75 to 67.5
- Buff Duration (upgrade 3): 5s to 6s
- Damage (upgrade 3): 24% to 18%

Shared with most heroes:

- Bullet damage per boon: 0.044 to 0.0484
- Stamina cooldown: 5s to 5.263s
- Bullet damage: 2 to 2.2

Update page: https://sigilmods.app/patches/2025-11-21-5983

## 24 October 2025, build 5958 (nerfed)

Gloom Bombs:

- Cooldown: 10s to 12s
- Damage: 55 to 45
- Damage spirit scaling: 0.744 to 0.644
- Multi hit penalty percentage: 50 to 65

Update page: https://sigilmods.app/patches/2025-10-24-5958

## 8 October 2025, build 5944 (adjusted)

Return to Shadows:

- New modifier: channeling (auto channel modifier)
- State while channeling: do not draw model: on to off

Update page: https://sigilmods.app/patches/2025-10-08-5944

## 2 October 2025, build 5920 (buffed)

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

Weapon:

- Bullet damage: 1.9 to 2

Ava:

- Buff Duration: 14s to 16s

Gloom Bombs:

- Radius: 2.5m to 3m

Leaping Slash:

- Slash height: 1.5 to 2.5

Return to Shadows:

- Cooldown: 100s to 90s
- Radius: 7m to 7.5m

Update page: https://sigilmods.app/patches/2025-10-02-5920

## 4 September 2025, build 5902 (buffed)

Ava regen 25 to 35 and cooldown reduction improve, Gloom Bombs gain a third charge, and Return to Shadows drops 110s to 100s.

Ava:

- Cooldown (upgrade 3): -15s to -20s
- Health Regen (upgrade 3): 25 to 35

Gloom Bombs:

- Bomb Count (upgrade 3): 2 to 3

Leaping Slash:

- Damage scaling with light melee damage: 1.3 to 1.5
- Heal Amount spirit scaling: 1.209 to 1.4

Return to Shadows:

- Cooldown: 110s to 100s

Update page: https://sigilmods.app/patches/2025-09-04-5902

## 22 August 2025, build 5818 (adjusted)

Melee:

- Ability type: EAbilityType_Weapon to EAbilityType_Melee

Update page: https://sigilmods.app/patches/2025-08-22-5818

## 18 August 2025, build 5747 (adjusted)

Base stats:

- Hero tags: none to #Citadel_Nano_HeroTag_1, #Citadel_Nano_HeroTag_2, #Citadel_Nano_HeroTag_3
- Hero type: none to ECitadelHeroType_Assassin
- Prerelease only: none to no

Weapon:

- Back dash dodge dist: 55 to 50
- Bullet speed: none to 10000
- Bullet speed: none to 12500
- Side dash dodge dist: 50 to 45
- Spread (standing): 0.5 to 1.5
- Weapon info: Aiming move spread penalty: 0.0, 2.5 to removed
- Weapon info: Bullet speed curve: block of 4 values to removed
- Weapon info: Bullet speed curve: block of 4 values to removed
- Weapon info: Standing move spread penalty: 0.0, 0.5 to removed
- Weapon info: Standing shoot spread penalty: 0.0, 0.1 to removed

Ava:

- Bullet speed: none to 10000
- Weapon info: Bullet speed curve: block of 4 values to removed

Gloom Bombs:

- Ability properties: Damage: Is ability damage property: none to yes
- Bullet speed: none to 10000
- Weapon info: Bullet speed curve: block of 4 values to removed

Leaping Slash:

- Bullet speed: none to 10000
- Weapon info: Bullet speed curve: block of 4 values to removed

Return to Shadows:

- Ability properties: Damage: Is ability damage property: none to yes
- Air drag: none to 4
- Behaviour flag: inhibit soft camera collision: off to on
- Bullet speed: none to 10000
- Removed modifier: nano shadowpulse (escape modifier)
- State while channeling: do not draw model: off to on
- State while channeling: invulnerable: off to on
- State while channeling: knockdown immune: off to on
- State while channeling: shooting disabled: off to on
- State while channeling: tech untargetable by enemies: off to on
- State while channeling: unit status health hidden: off to on
- Weapon info: Bullet speed curve: block of 4 values to removed

Update page: https://sigilmods.app/patches/2025-08-18-5747

## 1 August 2025, build 5714 (adjusted)

Weapon:

- State before cast: busy with action: off to on
- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on
- State while channeling: busy with action: off to on

Ava:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Gloom Bombs:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Leaping Slash:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Return to Shadows:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Update page: https://sigilmods.app/patches/2025-08-01-5714

## 29 July 2025, build 5706 (buffed)

Shooting move speed 70% to 75% is her only hero-specific change. Small quality-of-life gain, with no melee or kit changes.

Base stats:

- Air dash distance: none to 8m
- Air dash duration: none to 0.43s
- Dash distance: none to 10m
- Dash duration: none to 0.62s
- M ground dash position curve: none to block of 4 values

Weapon:

- Attacks: E attack type heavy air: Cooldown on hit: 0.9 to 1
- Attacks: E attack type heavy air: Cooldown on miss: 0.9 to 1.3
- Attacks: E attack type heavy: Cooldown on hit: 0.9 to 1
- Attacks: E attack type heavy: Cooldown on miss: 0.9 to 1.3
- Heavy melee max turn rate: none to 700
- Heavy turn speed curve: none to block of 4 values
- Move speed while shooting: 70% to 75%

Update page: https://sigilmods.app/patches/2025-07-29-5706

## 4 July 2025, build 5688 (nerfed)

Return to Shadows cooldown 100s to 110s and damage 150 to 140; Gloom Bombs 60 to 55. Her burst and escape ability both lose value.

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

- Time between shots: 0.2s to 0.21s

Ava:

- Boss damage scale: 0.7 to 1

Gloom Bombs:

- Boss damage scale: 0.7 to 1
- Damage: 60 to 55
- Damage (upgrade 2): 20 to 18

Leaping Slash:

- Boss damage scale: 0.7 to 1
- Damage (upgrade 2): 60 to 55

Return to Shadows:

- Boss damage scale: 0.7 to 1
- Cooldown: 100s to 110s
- Damage: 150 to 140
- Cooldown (upgrade 1): -30s to -25s
- Damage (upgrade 2): 80 to 75

Shared with most heroes:

- Spirit power per boon: 1.25 to 1.1

Update page: https://sigilmods.app/patches/2025-07-04-5688

## 19 June 2025, build 5675 (adjusted)

Ava:

- Dependent abilities: ability_melee_nano_catform
- Dependent abilities: ability_nano_catform_pounce

Update page: https://sigilmods.app/patches/2025-06-19-5675

## 17 June 2025, build 5668 (nerfed)

Base stats:

- Level info: 48 values changed
- Max health: 700 to 650

Weapon:

- Headshot multiplier (far): 1.9x to 1.8x
- Headshot multiplier (near): 1.9x to 1.8x

Ava:

- Behaviour flag: require ability button to cancel: off to on
- Boss damage scale: 0.6 to 0.7
- Buff modifier: Auto register modifier value from ability property name: CatFormDamageDealtReduction
- Cat form damage dealt reduction: none to -100
- Dependent abilities: ability_melee_nano_catform

Gloom Bombs:

- Boss damage scale: 0.6 to 0.7

Leaping Slash:

- Boss damage scale: 0.6 to 0.7
- Damage scaling with light melee damage: 1.6 to 1.3

Return to Shadows:

- Boss damage scale: 0.6 to 0.7
- Damage (upgrade 3): 30% to 24%

Shared with most heroes:

- Bullet damage per boon: 0.07 to 0.044
- Health per boon: 69 to 37
- Melee damage per boon: 2.53 to 1.58
- Spirit power per boon: 2 to 1.25

Update page: https://sigilmods.app/patches/2025-06-17-5668

## 27 May 2025, build 5648 (nerfed)

Base stats:

- Level info 26: Use standard upgrade: no to yes

Weapon:

- Ammo: 9 to 10

Ava:

- Behaviour flag: movement: off to on
- Behaviour flag: prevent bot usage: off to on
- Buff Duration: 15s to 14s
- Enemy damage speed penalty: 50 to 65
- Interrupt cooldown: 5 to 6
- Interrupted by: immobilized: off to on
- Interrupted by: is asleep: off to on
- Speed lost duration: 1.5 to 2
- Buff Duration (upgrade 1): 20s to 14s

Update page: https://sigilmods.app/patches/2025-05-27-5648

## 21 May 2025, build 5636 (changed)

Shared with most heroes:

- Melee damage per boon: 2.6714 to 2.53

Update page: https://sigilmods.app/patches/2025-05-21-5636

## 19 May 2025, build 5624 (buffed)

Boss damage scale rises 0.5 to 0.6 on Ava, Gloom Bombs, Leaping Slash and Return to Shadows; helps only against bosses.

Ava:

- Boss damage scale: 0.5 to 0.6

Gloom Bombs:

- Boss damage scale: 0.5 to 0.6

Leaping Slash:

- Boss damage scale: 0.5 to 0.6

Return to Shadows:

- Boss damage scale: 0.5 to 0.6

Update page: https://sigilmods.app/patches/2025-05-19-5624

## 11 May 2025, build 5583 (nerfed)

Leaping Slash heal scaling drops 1.3 to 1.209 and Gloom Bombs and Return to Shadows lose 7% each.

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

Gloom Bombs:

- Damage spirit scaling: 0.8 to 0.744

Leaping Slash:

- Heal Amount spirit scaling: 1.3 to 1.209

Return to Shadows:

- Damage spirit scaling: 0.6552 to 0.6093

Update page: https://sigilmods.app/patches/2025-05-11-5583

## 8 May 2025, build 5554 (nerfed)

Bullet damage per boon 0.084 to 0.07 and Weapon bullet damage 1.98 to 1.9. Small but across her whole kit.

Base stats:

- Bullet damage per boon: 0.084 to 0.07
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

- Bullet damage: 1.98 to 1.9
- Weapon info: Bullet whiz distance: 150 to 80
- Weapon info: Bullets to fully claim orb: 3 to removed

Ava:

- Ability upgrades 2: Property upgrades: bonus move speed percent: none to bonus 45, property name BonusMoveSpeedPercent
- Ability upgrades 2: Property upgrades: move speed bonus pct: bonus 45, property name MoveSpeedBonusPct to removed
- Behaviour flag: inhibit soft camera collision: off to on
- Move Speed: none to 65%
- Move Speed bonus: 65% to removed
- Move Speed (upgrade 2): none to 45%
- Move Speed bonus (upgrade 2): 45% to removed
- Health Regen (upgrade 3): 30 to 25

Leaping Slash:

- Ability upgrades 3: Property upgrades: cooldown reduction percent on hit: bonus 50, property name CooldownReductionPercentOnHit to removed
- Ability upgrades 3: Property upgrades: cooldown refund percent: none to bonus 50, property name CooldownRefundPercent
- Cooldown reduction percent on hit: 0.5 to removed
- Heal Amount spirit scaling: 1.1 to 1.3
- Heal Amount (upgrade 1): 30 to 25
- Cooldown reduction percent on hit (upgrade 3): 50 to removed
- Cooldown Refund (upgrade 3): none to 50%

Return to Shadows:

- Ability upgrades 2: Property upgrades: bonus move speed percent: none to bonus 20, property name BonusMoveSpeedPercent
- Ability upgrades 2: Property upgrades: move speed bonus pct: bonus 20, property name MoveSpeedBonusPct to removed
- Ability upgrades 3: Property upgrades: damage amp: bonus 30, property name DamageAmp to removed
- Ability upgrades 3: Property upgrades: outgoing damage percent: none to bonus 30, property name OutgoingDamagePercent
- Debuff modifier: Auto register modifier value from ability property name: DamageAmp
- Debuff modifier: Auto register modifier value from ability property name: OutgoingDamagePercent
- Escape modifier: Auto register modifier value from ability property name: AirSpeedMax
- Escape modifier: Auto register modifier value from ability property name: MoveSpeedBonusPct
- Move Speed: none to 30%
- Move Speed bonus: 30% to removed
- Move Speed (upgrade 2): none to 20%
- Move Speed bonus (upgrade 2): 20% to removed
- Damage (upgrade 3): none to 30%
- Damage Amp (upgrade 3): 30% to removed

Shared with most heroes:

- Health per boon: 34 to 69
- Max health: 550 to 700

Update page: https://sigilmods.app/patches/2025-05-08-5554

## 17 April 2025, build 5530 (nerfed)

Ammo cut from 12 to 9 and bullet damage per boon down (0.1124 to 0.084). Fewer shots per reload and less gun scaling.

Base stats:

- Bullet damage per boon: 0.1124 to 0.084

Weapon:

- Ammo: 12 to 9

Gloom Bombs:

- Ability upgrades 1: Property upgrades: ability cooldown: none to bonus -3, property name AbilityCooldown
- Ability upgrades 1: Property upgrades: damage: bonus 20, property name Damage to removed
- Ability upgrades 2: Property upgrades: ability cooldown: bonus -3, property name AbilityCooldown to removed
- Ability upgrades 2: Property upgrades: damage: none to bonus 20, property name Damage
- Cooldown (upgrade 1): none to -3s
- Damage (upgrade 1): 20 to removed
- Cooldown (upgrade 2): -3s to removed
- Damage (upgrade 2): none to 20

Update page: https://sigilmods.app/patches/2025-04-17-5530

## 4 April 2025, build 5524 (nerfed)

Base stats:

- Health per boon: 41 to 34

Leaping Slash:

- Heal Amount: 50 to 40
- Heal Amount spirit scaling: 1.6 to 1.1

Shared with most heroes:

- Sprint speed: 1.5m/s to 2m/s

Update page: https://sigilmods.app/patches/2025-04-04-5524

## 19 March 2025, build 5517 (changed)

Shared with most heroes:

- Sprint speed: 1m/s to 1.5m/s

Update page: https://sigilmods.app/patches/2025-03-19-5517

## 25 February 2025, build 5496 (adjusted)

Base stats:

- Readability: 4 to removed

Weapon:

- Ag2 source name: none to melee
- Ag2 source name: none to weapon
- Attacks: E attack type slide: Speed bonus curve: none to removed
- Cancel ability key: +in_cancel_ability to removed
- Cancel ability key: +in_cancel_ability to removed

Ava:

- Cancel ability key: +in_cancel_ability to removed

Gloom Bombs:

- Cancel ability key: +in_cancel_ability to removed

Leaping Slash:

- Cancel ability key: +in_cancel_ability to removed

Return to Shadows:

- Cancel ability key: +in_cancel_ability to removed

Shared with most heroes:

- Sprint speed: 0.5m/s to 1m/s

Update page: https://sigilmods.app/patches/2025-02-25-5496

## 11 February 2025, build 5491 (nerfed)

Leaping Slash:

- Damage (upgrade 2): 75 to 60

Return to Shadows:

- Ability upgrades 2: Property upgrades: move speed bonus pct: none to bonus 20, property name MoveSpeedBonusPct
- Cooldown: 90s to 100s
- Move Speed bonus: 50% to 30%
- Move Speed bonus (upgrade 2): none to 20%

Update page: https://sigilmods.app/patches/2025-02-11-5491

## 28 January 2025, build 5481 (adjusted)

Weapon:

- Boss damage scale: none to 1

Ava:

- Boss damage scale: none to 0.5

Gloom Bombs:

- Boss damage scale: none to 0.5

Leaping Slash:

- Boss damage scale: none to 0.5

Return to Shadows:

- Boss damage scale: none to 0.5

Update page: https://sigilmods.app/patches/2025-01-28-5481

## 27 January 2025, build 5477 (nerfed)

Ava's move speed falls from 75% to 65% and its buff lasts 15s instead of 20s. Return to Shadows cooldown rises from 80s to 90s.

Ava:

- Ability properties: Move speed bonus pct: Provided property type: MODIFIER_VALUE_MOVEMENT_SPEED_MAX_PERCENT to removed
- Buff Duration: 20s to 15s
- Buff modifier: Auto register modifier value from ability property name: MoveSpeedBonusPct
- Cooldown: 50s to 45s
- Enemy damage speed penalty: none to 50
- Move Speed bonus: 75% to 65%
- Speed lost duration: none to 1.5
- Move Speed bonus (upgrade 2): 35% to 45%

Return to Shadows:

- Cooldown: 80s to 90s

Update page: https://sigilmods.app/patches/2025-01-27-5477

## 19 January 2025, build 5474 (buffed)

Leaping Slash gets a wider radius and a much stronger second upgrade, and Ava's move speed bonus rises. Her gun drop is only 1%.

Weapon:

- Bullet damage: 2 to 1.98

Ava:

- Move Speed bonus (upgrade 2): 25% to 35%

Leaping Slash:

- Slash Radius: 4m to 4.5m
- Damage (upgrade 2): 50 to 75

Shared with most heroes:

- Bullet damage per boon: 0.1249 to 0.1124

Update page: https://sigilmods.app/patches/2025-01-19-5474

## 17 January 2025, build 5462 (adjusted)

Leaping Slash:

- Ability properties: Heal amount: M subclass scale function: Scaling stats: none to ETechPower, EHealingOutput

Update page: https://sigilmods.app/patches/2025-01-17-5462

## 17 January 2025, build 5458 (added)

- New hero

Weapon:

- Ammo: 16 to 12
- Bullet damage: 3 to 2
- Bullets per shot: 5 to 8
- Reload time: 3s to 2.5s
- Weapon info: Can zoom: no to yes
- Weapon info: Npc aiming spread: 0.6, 1.2 to removed
- Weapon info: Scatter offsets 1 2: 0 to 1.5
- Weapon info: Scatter offsets 2 1: 0.75 to 1.5
- Weapon info: Scatter offsets 3 1: -0.75 to -1.5
- Weapon info: Scatter offsets 4 1: 1.5 to 0
- Weapon info: Scatter offsets 4 2: 0 to -1.5
- Weapon info: Scatter offsets 5 1: -1.5 to 0.75
- Weapon info: Scatter offsets 5 2: 0 to 0.75
- Weapon info: Scatter offsets 6: none to -0.75, -0.75
- Weapon info: Scatter offsets 7: none to 0.75, -0.75
- Weapon info: Scatter offsets 8: none to -0.75, 0.75

Ava:

- New ability

Gloom Bombs:

- New ability

Leaping Slash:

- New ability

Return to Shadows:

- New ability

Update page: https://sigilmods.app/patches/2025-01-17-5458

All updates: https://sigilmods.app/patches

---

Sigil is a fan project and is not affiliated with Valve. Deadlock, its game data and names are Valve's; values here are read from the game files as published.
