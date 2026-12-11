# Drifter changes in every Deadlock patch

> Every Deadlock update that changed Drifter, newest first: 49 updates since 18 Aug 2025, each value old to new from the game files. Buffed in 9, nerfed in 13. Latest: 29 Nov 2026.

49 Deadlock updates changed Drifter between 18 August 2025 and 29 November 2026, read from the game files. The latest, build 6889, buffed Drifter.

## 29 November 2026, build 6889 (buffed)

Weapon:

- Bullet damage: 20.1 to 20.9

Shared with most heroes:

- Max health: 690 to 715

Update page: https://sigilmods.app/patches/2026-11-29-6889

## 26 November 2026, build 6871 (changed)

Shared with most heroes:

- Bullet damage per boon: 0.49 to 0.515
- Health per boon: 41 to 43
- Max health: 755 to 690

Update page: https://sigilmods.app/patches/2026-11-26-6871

## 30 October 2026, build 6826 (buffed)

Base gun damage up 3%, Bloodscent T3 amp rises from 11% to 12%, and Eternal Night T3 duration from 2.5s to 2.75s.

Weapon:

- Bullet damage: 19.5 to 20.1

Melee:

- Ability target types: CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_TROPHY_ENEMY to CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_PICKUP_ENEMY

Bloodscent:

- Amplified Damage (upgrade 3): 11% to 12%

Eternal Night:

- Duration (upgrade 3): 2.5s to 2.75s

Update page: https://sigilmods.app/patches/2026-10-30-6826

## 20 October 2026, build 6801 (adjusted)

Bloodscent gains an extendable flag and Eternal Night's projectile data is restructured. No values change.

Bloodscent:

- Buff modifier: Duration extendible: none to yes

Eternal Night:

- M projectile info: block of 6 values to removed
- Projectile infos: none to block of 1 value

Update page: https://sigilmods.app/patches/2026-10-20-6801

## 29 September 2026, build 6711 (nerfed)

Stalker's Mark teleport damage spirit scaling goes from 0.5 to null, so the teleport hits harder less often in long fights.

Base stats:

- Assigned players only: no to removed
- Prerelease only: no to removed
- Purchase bonuses: block of 3 values to removed

Weapon:

- Weapon info: block of 69 values to removed
- Weapon infos: none to block of 1 value

Melee:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Bloodscent:

- Auto intrinsic modifiers: none to list of 1
- Target modifier: Debuff type: none to MODIFIER_DEBUFF_NO
- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Eternal Night:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Rend:

- Targetting los check: ELOSCheck_Bounds_IgnoreObscureBlockers to Bounds_IgnoreObscureBlockers
- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Stalker's Mark:

- Removed block: teleport damage scale function (ability properties: teleport damage: m subclass scale function)
- Teleport damage spirit scaling: 0.5 to removed
- Weapon info: block of 11 values to removed
- Weapon infos: none to block of 1 value

Update page: https://sigilmods.app/patches/2026-09-29-6711

## 12 August 2026, build 6677 (nerfed)

Rend:

- Bonus Damage spirit scaling: 1.7 to 1.4

Stalker's Mark:

- Cooldown: 24s to 26s
- Cooldown (upgrade 2): -12s to -10s

Update page: https://sigilmods.app/patches/2026-08-12-6677

## 28 July 2026, build 6642 (nerfed)

Rend spirit scaling drops from 1.8 to 1.7 and its T3 silence falls from 2.3s to 2s.

Rend:

- Bonus Damage spirit scaling: 1.8 to 1.7
- Debuff Duration (upgrade 3): 2.3s to 2s

Update page: https://sigilmods.app/patches/2026-07-28-6642

## 9 July 2026, build 6627 (nerfed)

Base stats:

- Bullet damage per boon: 0.616 to 0.49

Bloodscent:

- Amplified Damage (upgrade 3): 12% to 11%

Stalker's Mark:

- Cooldown: 20s to 24s
- Cooldown (upgrade 2): -8s to -12s
- Bleed Damage (upgrade 3): 2 to 1.5

Update page: https://sigilmods.app/patches/2026-07-09-6627

## 30 June 2026, build 6601 (buffed)

Rend casts faster at 0.4s and Bloodscent gets +3m/s speed and 24% healing. Health per boon rises from 41 to 43.

Base stats:

- Level info: 38 values changed

Bloodscent:

- Move Speed (upgrade 1): 2m to 3m
- Missing Health as Healing (upgrade 2): 18% to 24%

Eternal Night:

- Cooldown: 125s to 145s
- Cooldown (upgrade 2): -45s to -40s

Rend:

- Cast Delay: 0.5s to 0.4s
- Cooldown (upgrade 2): -7s to -8s

Update page: https://sigilmods.app/patches/2026-06-30-6601

## 3 June 2026, build 6541 (adjusted)

Base stats:

- Purchase bonuses: E item slot type weapon mod 1: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 2: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 3: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 4: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 5: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE

Bloodscent:

- Ability properties: Amp damage percent: Provided property type: MODIFIER_VALUE_DAMAGE_PERCENT to MODIFIER_VALUE_ALL_DAMAGE_MULTIPLIER
- Ability properties: Weapon dmg per isolation kill: Provided property type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE

Stalker's Mark:

- Ability properties: Bullet resist reduction: Provided property type: MODIFIER_VALUE_BULLET_ARMOR_DAMAGE_RESIST_REDUCTION to MODIFIER_VALUE_BULLET_AND_MELEE_RESIST_REDUCTION

Update page: https://sigilmods.app/patches/2026-06-03-6541

## 22 May 2026, build 6514 (nerfed)

Rend loses its upgrade 3 spirit scaling (0.4 to removed), so the late spirit build gets less out of the ability.

Base stats:

- Map mod cost bonuses: 60 values changed

Bloodscent:

- Ability properties: Heal on kill pct: M subclass scale function: Scaling stats: EHealingOutput, ETechPower to removed

Rend:

- Ability upgrades 3: Property upgrades: damage heavy melee: none to upgrade type EAddToScale, bonus 0.55, property name DamageHeavyMelee
- Ability upgrades 3: Property upgrades: use heavy melee: none to bonus 1, property name UseHeavyMelee
- Damage spirit scaling (upgrade 3): 0.4 to removed
- Damage spirit scaling (upgrade 3): none to 0.55
- Use heavy melee (upgrade 3): none to 1

Stalker's Mark:

- State after cast: busy with action: on to off
- State after cast: in ability allow zoom: off to on
- State before cast: busy with action: on to off
- State before cast: in ability allow zoom: off to on

Shared with most heroes:

- Health per boon: 44 to 41
- Max health: 765 to 755

Update page: https://sigilmods.app/patches/2026-05-22-6514

## 30 April 2026, build 6468 (buffed)

Bloodscent at upgrade 3 rises from 10% to 12% Amplified Damage, and Rend at upgrade 3 adds melee scaling of 0.4.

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

Bloodscent:

- Amplified Damage (upgrade 3): 10% to 12%

Rend:

- Ability upgrades 3: Property upgrades: damage: none to upgrade type EAddToScale, bonus 0.4, property name Damage
- Damage spirit scaling (upgrade 3): none to 0.4

Shared with most heroes:

- Health per boon: 51 to 44

Update page: https://sigilmods.app/patches/2026-04-30-6468

## 10 April 2026, build 6444 (adjusted)

Rend:

- Behaviour flag: dont interrupt slide on cast: off to on

Stalker's Mark:

- Behaviour flag: dont interrupt slide on cast: off to on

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

- Health per boon: 46 to 51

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

- Health per boon: 39 to 46
- Max health: 725 to 765

Update page: https://sigilmods.app/patches/2026-03-10-6384

## 6 March 2026, build 6359 (adjusted)

Bloodscent:

- Ability upgrades 2: Property upgrades: cooldown reduction on kill: bonus 15, property name CooldownReductionOnKill to removed
- Ability upgrades 2: Property upgrades: heal on kill pct: none to bonus 18, property name HealOnKillPct
- Isolation assist percent value: 40 to 100
- Permanent Weapon Damage: 4% to 3%
- Cooldown Reduction (upgrade 2): 15s to removed
- Missing Health as Healing (upgrade 2): none to 18%
- Stamina Restored (upgrade 2): 3 to 2

Eternal Night:

- Ability upgrades 1: Property upgrades: bonus sprint speed: none to bonus 10m, property name BonusSprintSpeed
- Ability upgrades 1: Property upgrades: spirit damage per attack: bonus 6.3, property name SpiritDamagePerAttack to removed
- Ability upgrades 2: Property upgrades: bonus sprint speed: bonus 3m, property name BonusSprintSpeed to removed
- Bonus sprint acceleration: none to 12
- Caster modifier: Auto register modifier value from ability property name: BonusSprintAcceleration
- Cooldown: 120s to 125s
- Duration: 7s to 6.5s
- Spirit Damage Proc: 7 to removed
- Spirit Damage Proc spirit scaling: 0.2 to removed
- Sprint Speed: 3m to 2m
- Vision distance: 35 to removed
- Spirit Damage Proc (upgrade 1): 6.3 to removed
- Sprint Speed (upgrade 1): none to 10m
- Cooldown (upgrade 2): -30s to -45s
- Sprint Speed (upgrade 2): 3m to removed
- Duration (upgrade 3): 2s to 2.5s

Rend:

- Ability upgrades 3: Property upgrades: bullet lifesteal percent hero: bonus 45, property name BulletLifestealPercentHero to removed
- Ability upgrades 3: Property upgrades: debuff duration: none to bonus 2.3, property name DebuffDuration
- Ability upgrades 3: Property upgrades: lifesteal duration: bonus 4.0, property name LifestealDuration to removed
- Bonus Damage spirit scaling: 1.4 to 1.8
- Cast Range: 18m to 16m
- Cooldown: 13s to 16s
- New modifier: debuff (debuff modifier)
- Bonus Damage (upgrade 1): 31.5 to 40
- Bullet Lifesteal (upgrade 3): 45% to removed
- Debuff Duration (upgrade 3): none to 2.3s
- Lifesteal Duration (upgrade 3): 4s to removed

Stalker's Mark:

- Ability upgrades 1: Property upgrades: bullet resist reduction: none to bonus -8, property name BulletResistReduction
- Ability upgrades 1: Property upgrades: dot health percent: bonus 1.0, property name DotHealthPercent to removed
- Ability upgrades 2: Property upgrades: ability cooldown: none to bonus -8, property name AbilityCooldown
- Ability upgrades 2: Property upgrades: ability duration: none to bonus 3, property name AbilityDuration
- Ability upgrades 2: Property upgrades: bonus fire rate: bonus 22, property name BonusFireRate to removed
- Ability upgrades 2: Property upgrades: buff duration: bonus 6, property name BuffDuration to removed
- Ability upgrades 3: Property upgrades: ability charges: bonus 2, property name AbilityCharges to removed
- Ability upgrades 3: Property upgrades: ability cooldown between charge: bonus 5, property name AbilityCooldownBetweenCharge to removed
- Ability upgrades 3: Property upgrades: ability duration: bonus 2, property name AbilityDuration to removed
- Ability upgrades 3: Property upgrades: dot health percent: none to bonus 2.0, property name DotHealthPercent
- Ability upgrades 3: Property upgrades: heal amp receive penalty percent: none to bonus -40, property name HealAmpReceivePenaltyPercent
- Ability upgrades 3: Property upgrades: heal amp regen penalty percent: none to bonus -40, property name HealAmpRegenPenaltyPercent
- Duration: 6s to 5s
- Target modifier: Auto register modifier value from ability property name: BulletResistReduction
- Target modifier: Auto register modifier value from ability property name: HealAmpReceivePenaltyPercent
- Target modifier: Auto register modifier value from ability property name: HealAmpRegenPenaltyPercent
- Bleed Damage (upgrade 1): 1 to removed
- Bullet Resist (upgrade 1): none to -8%
- Buff Duration (upgrade 2): 6s to removed
- Cooldown (upgrade 2): none to -8s
- Duration (upgrade 2): none to 3s
- Fire Rate (upgrade 2): 22% to removed
- Bleed Damage (upgrade 3): none to 2
- Charge Delay (upgrade 3): 5s to removed
- Charges (upgrade 3): 2 to removed
- Duration (upgrade 3): 2s to removed
- Healing Reduction (upgrade 3): none to -40%
- Healing Reduction (upgrade 3): none to -40%

Update page: https://sigilmods.app/patches/2026-03-06-6359

## 19 February 2026, build 6329 (adjusted)

Item draft weight block cleared to null. No stat value changed, so combat numbers are the same.

Base stats:

- Item draft weights: block of 176 values to removed

Update page: https://sigilmods.app/patches/2026-02-19-6329

## 12 February 2026, build 6283 (adjusted)

Eternal Night:

- Caster modifier: Enabled state mask: MODIFIER_STATE_ULTING to MODIFIER_STATE_SINCLAIR_TAX_ULT_ACTIVE

Update page: https://sigilmods.app/patches/2026-02-12-6283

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

Bloodscent:

- Ability properties: Isolation range: Street brawl value: none to 10
- Isolation Range: 25m to 20m

Eternal Night:

- Cooldown: 130s to 120s

Stalker's Mark:

- Ability properties: Ability charges: M subclass scale function: Class: scale_function_single_stat to scale_function_ability_charges
- Ability upgrades 3: Property upgrades: ability duration: none to bonus 2, property name AbilityDuration
- Fire Rate (upgrade 2): 25% to 22%
- Duration (upgrade 3): none to 2s

Update page: https://sigilmods.app/patches/2026-01-30-6211

## 29 January 2026, build 6198 (adjusted)

Base stats:

- Item draft weights: Upgrade endurance: 2.4 to 0.4

Update page: https://sigilmods.app/patches/2026-01-29-6198

## 26 January 2026, build 6169 (adjusted)

Melee target flag change only; the truncated flag makes the real effect uncertain.

Melee:

- Ability target flags: CITADEL_UNIT_TARGET_FLAG_PENETRATE_INVULNERABLE to CITADEL_UNIT_TARGET_FLAG_PENETRATE_INVULNERABLE | CITADEL_UNIT_TARGET_FLAG_ALLOW_SMALL_DEPLOYABLES

Update page: https://sigilmods.app/patches/2026-01-26-6169

## 22 January 2026, build 6127 (adjusted)

Base stats:

- Added time: 1756501200 to removed
- Item draft weights: none to block of 176 values

Weapon:

- Ability properties: Ability charges: Disable value: 0 to -1
- Auto intrinsic modifiers: none to list of 1
- Weapon info: Damage force: none to 50
- Weapon info: Zoom fov relative: none to -40

Melee:

- Melee damage taken scale: 35 to removed
- Removed modifier: parried stun (parry victim modifier)

Bloodscent:

- Ability properties: Ability charges: Disable value: 0 to -1
- Ability properties: Weapon dmg per isolation kill: Is ability damage property: none to yes

Eternal Night:

- Ability properties: Ability charges: Disable value: 0 to -1
- Ability properties: Spirit damage per attack: Is ability damage property: none to yes
- Caster modifier: Enabled state mask: none to MODIFIER_STATE_ULTING

Rend:

- Ability properties: Ability charges: Disable value: 0 to -1

Stalker's Mark:

- Ability upgrades 3: Property upgrades 2: Scale stat filter: EMaxChargesIncrease to removed
- Ability upgrades 3: Property upgrades 3: bonus 5, property name AbilityCooldownBetweenCharge to removed
- Dependent abilities: none to drifter shadow mark teleport None
- Dependent abilities: drifter_shadow_mark_teleport to removed
- Charges spirit scaling (upgrade 3): 1 to removed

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

- Move speed: 7m/s to 6.9m/s
- Sprint speed: 2m/s to 1.6m/s

Update page: https://sigilmods.app/patches/2025-12-16-6044

## 3 December 2025, build 6018 (nerfed)

Weapon bullet damage falls 22.25 to 19.5 (-12%), a direct cut to his core gun damage that every build relies on.

Weapon:

- Bullet damage: 22.25 to 19.5

Update page: https://sigilmods.app/patches/2025-12-03-6018

## 23 November 2025, build 6008 (changed)

Shared with most heroes:

- Max health: 675 to 725

Update page: https://sigilmods.app/patches/2025-11-23-6008

## 22 November 2025, build 6001 (nerfed)

Max health 750 to 675 (-10%) and bullet damage 23.43 to 22.25 (-5%). Less health and less gun damage in every fight.

Base stats:

- Max health: 750 to 675

Weapon:

- Bullet damage: 23.43 to 22.25

Shared with most heroes:

- Stamina cooldown: 5.263s to 5s

Update page: https://sigilmods.app/patches/2025-11-22-6001

## 21 November 2025, build 5994 (buffed)

Bloodscent:

- Ability properties: Amp damage percent: Is ability damage property: yes to removed
- Amplified Damage (upgrade 3): 9% to 10%

Update page: https://sigilmods.app/patches/2025-11-21-5994

## 21 November 2025, build 5983 (adjusted)

Base stats:

- Health regen: 2.5/s to 3.5/s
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

Bloodscent:

- Amplified Damage (upgrade 3): 10% to 9%

Eternal Night:

- Spirit Damage Proc (upgrade 1): 7 to 6.3

Rend:

- Cooldown: 15s to 13s
- Bonus Damage (upgrade 1): 35 to 31.5

Stalker's Mark:

- Ability properties: Dot health percent: Is ability damage property: yes to removed

Shared with most heroes:

- Bullet damage per boon: 0.56 to 0.616
- Stamina cooldown: 5s to 5.263s
- Bullet damage: 21.3 to 23.43

Update page: https://sigilmods.app/patches/2025-11-21-5983

## 24 October 2025, build 5958 (buffed)

Gun damage rises slightly (bullet damage 20.9 to 21.3, per boon 0.52 to 0.56), partly offset by Bloodscent weapon damage 5% to 4%.

Base stats:

- Bullet damage per boon: 0.52 to 0.56

Weapon:

- Bullet damage: 20.9 to 21.3

Bloodscent:

- Permanent Weapon Damage: 5% to 4%

Update page: https://sigilmods.app/patches/2025-10-24-5958

## 6 October 2025, build 5940 (buffed)

Faster Stalker's Mark bullets (3500 to 3900) make the mark easier to land at range and reduce misses on moving targets.

Stalker's Mark:

- Bullet speed: 3500 to 3900

Update page: https://sigilmods.app/patches/2025-10-06-5940

## 2 October 2025, build 5920 (adjusted)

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

Update page: https://sigilmods.app/patches/2025-10-02-5920

## 5 September 2025, build 5906 (adjusted)

Weapon:

- Weapon info: Bullet creation delay: none to 0.09

Stalker's Mark:

- New modifier: drifter shadow mark teleport target (target teleport modifier)

Update page: https://sigilmods.app/patches/2025-09-05-5906

## 4 September 2025, build 5902 (nerfed)

Boon scaling trims: bullet damage 0.55 to 0.52 and health 41 to 39 per boon, plus Bloodscent amp 11% to 10%.

Base stats:

- Bullet damage per boon: 0.55 to 0.52
- Health per boon: 41 to 39

Weapon:

- Falloff start range: 945 to 866

Bloodscent:

- Amplified Damage (upgrade 3): 11% to 10%

Rend:

- Air speed max: none to 70
- Fall speed max: none to 1

Update page: https://sigilmods.app/patches/2025-09-04-5902

## 29 August 2025, build 5883 (nerfed)

Eternal Night proc drops 9 to 7 and its upgraded proc 11 to 7. Weapon falloff end drops 80% to 60%, shrinking effective range.

Weapon:

- Damage at falloff end: 80% to 60%

Eternal Night:

- Spirit Damage Proc: 9 to 7
- Spirit Damage Proc spirit scaling: 0.25 to 0.2
- Spirit Damage Proc (upgrade 1): 11 to 7

Rend:

- Bonus Damage spirit scaling: 1.5 to 1.4
- Bonus Damage (upgrade 1): 40 to 35

Update page: https://sigilmods.app/patches/2025-08-29-5883

## 29 August 2025, build 5878 (adjusted)

Weapon:

- Bullet radius: 5 to 6
- Bullets per shot: 5 to 3
- Origin offsets left 2 1: -12 to -22
- Origin offsets left 2 2: 10 to 18
- Origin offsets left 3 1: -24 to 22
- Origin offsets left 3 2: 20 to -18
- Origin offsets left 4: 12, -10 to removed
- Origin offsets left 5: 24, -20 to removed
- Weapon info: Origin offsets 2 1: 12 to 22
- Weapon info: Origin offsets 2 2: 6.5 to 11
- Weapon info: Origin offsets 3 1: 24 to -16
- Weapon info: Origin offsets 3 2: 13 to -11
- Weapon info: Origin offsets 4: -9, -6.5 to removed
- Weapon info: Origin offsets 5: -18, -13 to removed
- Weapon info: Scatter offsets 4: 0, 0 to removed
- Weapon info: Scatter offsets 5: 0, 0 to removed

Update page: https://sigilmods.app/patches/2025-08-29-5878

## 28 August 2025, build 5869 (nerfed)

Base stats:

- Bullet damage per boon: 0.693 to 0.55
- Health per boon: 43 to 41

Weapon:

- Bullet damage: 20.3 to 20.9
- Delayed attack time: none to 0.09
- Time between burst shots: 0.09s to removed
- Time between shots: 0.42s to 0.441s

Bloodscent:

- Amplified Damage (upgrade 3): 13% to 11%

Rend:

- Bullet Lifesteal (upgrade 3): 55% to 45%

Update page: https://sigilmods.app/patches/2025-08-28-5869

## 27 August 2025, build 5860 (buffed)

Stalker's Mark bullet gravity drops from 0.2 to 0, so marked shots drop less over distance and land more reliably on far targets.

Stalker's Mark:

- Bullet gravity: 0.2x to 0x

Update page: https://sigilmods.app/patches/2025-08-27-5860

## 27 August 2025, build 5852 (adjusted)

Base stats:

- Max health: 725 to 750
- Prerelease only: yes to no

Weapon:

- New ability

Melee:

- New ability

Bloodscent:

- New ability

Eternal Night:

- New ability

Rend:

- New ability

Stalker's Mark:

- New ability

Update page: https://sigilmods.app/patches/2025-08-27-5852

## 22 August 2025, build 5818 (nerfed)

Bullet damage per boon 0.716 to 0.693 (-3%) trims his gun scaling a little. Gun-focused builds feel it most.

Base stats:

- Bullet damage per boon: 0.716 to 0.693

Update page: https://sigilmods.app/patches/2025-08-22-5818

## 20 August 2025, build 5797 (nerfed)

Per-boon bullet damage falls 0.77 to 0.716 (-7%). Every boon stack hits a little softer, which matters most late.

Base stats:

- Bullet damage per boon: 0.77 to 0.716

Update page: https://sigilmods.app/patches/2025-08-20-5797

## 20 August 2025, build 5789 (buffed)

Ground dash 0.65s to 0.68s (+5%) and air dash 0.45s to 0.47s (+4%) add reach and escape distance with no offsetting cost.

Base stats:

- Air dash duration: 0.45s to 0.47s
- Dash duration: 0.65s to 0.68s

Update page: https://sigilmods.app/patches/2025-08-20-5789

## 18 August 2025, build 5757 (nerfed)

Trims gun damage per boon and the headshot bonus. Hurts precision players most; the rest of his kit is untouched.

Base stats:

- Bullet damage per boon: 0.786 to 0.77
- Headshot damage bonus: 0.6x to 0.55x

Update page: https://sigilmods.app/patches/2025-08-18-5757

## 18 August 2025, build 5747 (added)

- New hero

Weapon:

- Ability removed
- Ability removed

ability_drifter_ability01:

- Ability removed

ability_drifter_ability02:

- Ability removed

ability_drifter_ult:

- Ability removed

The Hunger:

- Ability removed

Update page: https://sigilmods.app/patches/2025-08-18-5747

All updates: https://sigilmods.app/patches

---

Sigil is a fan project and is not affiliated with Valve. Deadlock, its game data and names are Valve's; values here are read from the game files as published.
