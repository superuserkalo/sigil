# Haze changes in every Deadlock patch

> Every Deadlock update that changed Haze, newest first: 73 updates since 15 Aug 2024, each value old to new from the game files. Buffed in 14, nerfed in 13. Latest: 1 Dec 2026.

73 Deadlock updates changed Haze between 15 August 2024 and 1 December 2026, read from the game files. The latest, build 6894, buffed Haze.

## 1 December 2026, build 6894 (buffed)

Smoke Bomb's upgrade 2 loses its 7s between-charge delay, so the second charge is available much sooner.

Smoke Bomb:

- Ability upgrades 2: Property upgrades: ability cooldown between charge: bonus 7, property name AbilityCooldownBetweenCharge to removed
- Charge Delay (upgrade 2): 7s to removed

Update page: https://sigilmods.app/patches/2026-12-01-6894

## 29 November 2026, build 6889 (changed)

Shared with most heroes:

- Max health: 670 to 695

Update page: https://sigilmods.app/patches/2026-11-29-6889

## 26 November 2026, build 6871 (changed)

Shared with most heroes:

- Health per boon: 33 to 35
- Max health: 730 to 670

Update page: https://sigilmods.app/patches/2026-11-26-6871

## 30 October 2026, build 6826 (adjusted)

Melee:

- Ability target types: CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_TROPHY_ENEMY to CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_PICKUP_ENEMY

Update page: https://sigilmods.app/patches/2026-10-30-6826

## 20 October 2026, build 6801 (adjusted)

Smoke Bomb's buff and invisibility modifiers gain extendable flags. No values change, so the bomb's duration stays the same.

Smoke Bomb:

- Buff modifier: Duration extendible: none to yes
- Invis modifier: Duration extendible: none to yes

Update page: https://sigilmods.app/patches/2026-10-20-6801

## 29 September 2026, build 6711 (buffed)

Bullet Dance gains a minimum of 5 rounds per second, a floor that helps the ability keep its fire rate.

Base stats:

- Assigned players only: no to removed
- Prerelease only: no to removed
- Purchase bonuses: block of 3 values to removed

Weapon:

- Weapon info: block of 65 values to removed
- Weapon infos: none to block of 1 value

Melee:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Bullet Dance:

- Min rounds per second: none to 5
- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Fixation:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Sleep Dagger:

- Weapon info: block of 10 values to removed
- Weapon infos: none to block of 1 value

Smoke Bomb:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Update page: https://sigilmods.app/patches/2026-09-29-6711

## 16 September 2026, build 6694 (buffed)

Fixation headshot stacks go from null to +3, and its T3 weapon scaling rises from 0.0003 to 0.00035.

Fixation:

- Headshot stacks: none to 3
- Move Speed (upgrade 1): 15% to 12%
- Weapon Damage spirit scaling (upgrade 3): 0.0003 to 0.0003

Sleep Dagger:

- Dash Distance (upgrade 3): -50% to -45%
- Move Speed (upgrade 3): 50% to 40%

Update page: https://sigilmods.app/patches/2026-09-16-6694

## 28 July 2026, build 6642 (nerfed)

Fixation:

- Ability properties: Damage bonus fixed per stack: M subclass scale function: Class: scale_function_single_stat to scale_function_ability_weapon_damage
- Ability upgrades 3: Property upgrades 2: none to scale stat filter EBaseWeaponDamageIncrease, upgrade type EAddToScale, bonus 0.0003, property name DamageBonusFixedPerStack
- Weapon Damage (upgrade 3): 0.14 to 0.11
- Weapon Damage spirit scaling (upgrade 3): none to 0.0003

Sleep Dagger:

- Ability upgrades 2: Property upgrades: ability cooldown: bonus -17.0, property name AbilityCooldown to removed
- Ability upgrades 2: Property upgrades: sleep duration: none to bonus 1, property name SleepDuration
- Ability upgrades 3: Property upgrades: ability cooldown: none to bonus -17.0, property name AbilityCooldown
- Ability upgrades 3: Property upgrades: sleep duration: bonus 1, property name SleepDuration to removed
- Damage spirit scaling: 2.8 to 2.2
- Wake Up Delay spirit scaling: 0.003 to 0.002
- Cooldown (upgrade 2): -17s to removed
- Sleep Duration (upgrade 2): none to 1s
- Cooldown (upgrade 3): none to -17s
- Sleep Duration (upgrade 3): 1s to removed

Update page: https://sigilmods.app/patches/2026-07-28-6642

## 9 July 2026, build 6627 (buffed)

Sleep Dagger T2 now applies 15 Fixation Stacks, a real gain, offset slightly by its cooldown going from -18s to -17s.

Sleep Dagger:

- Ability upgrades 2: Property upgrades: fixation stacks: none to bonus 15, property name FixationStacks
- Cooldown (upgrade 2): -18s to -17s
- Fixation stacks (upgrade 2): none to 15

Update page: https://sigilmods.app/patches/2026-07-09-6627

## 30 June 2026, build 6601 (adjusted)

Base stats:

- Level info: 38 values changed

Bullet Dance:

- Cooldown: 145s to 165s
- Cooldown (upgrade 3): -75s to -65s

Sleep Dagger:

- Bullet Resist (upgrade 1): -8% to -10%
- Cooldown (upgrade 2): -17s to -18s

Smoke Bomb:

- Bullet lifesteal (upgrade 3): 40 to 50

Shared with most heroes:

- Health per boon: 35 to 33

Update page: https://sigilmods.app/patches/2026-06-30-6601

## 3 June 2026, build 6541 (adjusted)

Base stats:

- Purchase bonuses: E item slot type weapon mod 1: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 2: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 3: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 4: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 5: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE

Bullet Dance:

- Ability properties: Weapon damage bonus: Provided property type: MODIFIER_VALUE_ATTACK_DAMAGE_ADDITIVE_ONLY to MODIFIER_VALUE_FLAT_BULLET_DAMAGE_POST_SCALE

Sleep Dagger:

- Ability properties: Bullet resist reduction: Provided property type: MODIFIER_VALUE_BULLET_ARMOR_DAMAGE_RESIST_REDUCTION to MODIFIER_VALUE_BULLET_AND_MELEE_RESIST_REDUCTION

Update page: https://sigilmods.app/patches/2026-06-03-6541

## 22 May 2026, build 6518 (adjusted)

Sleep Dagger:

- State after cast: busy with action: off to on
- State before cast: busy with action: off to on

Update page: https://sigilmods.app/patches/2026-05-22-6518

## 22 May 2026, build 6514 (buffed)

Fixation weapon damage at upgrade 3 0.12 to 0.14 is a clean small gain for her gun-damage build.

Base stats:

- Map mod cost bonuses: 60 values changed

Fixation:

- Weapon Damage (upgrade 3): 0.12 to 0.14

Shared with most heroes:

- Health per boon: 38 to 35
- Max health: 740 to 730

Update page: https://sigilmods.app/patches/2026-05-22-6514

## 30 April 2026, build 6468 (buffed)

Bullet Dance adds a 30% base evasion and a 16m range, with a reworked T2 and T3 that trade cooldown for mobility and evasion.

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

Bullet Dance:

- Ability upgrades 2: Property upgrades: ability cooldown: bonus -45, property name AbilityCooldown to removed
- Ability upgrades 2: Property upgrades: channel move speed: none to bonus 3m, property name ChannelMoveSpeed
- Ability upgrades 3: Property upgrades: ability cooldown: none to bonus -75, property name AbilityCooldown
- Ability upgrades 3: Property upgrades: channel move speed: bonus 4m, property name ChannelMoveSpeed to removed
- Bullet Evasion: 0% to 30%
- Bullet flurry modifier: Enabled state mask: MODIFIER_STATE_SILENCED_HIDDEN | MODIFIER_STATE_INFINITE_CLIP | MODIFIER_STATE_SLIDING_DISABLED to MODIFIER_STATE_SILENCED_HIDDEN | MODIFIER_STATE_INFINITE_CLIP
- Radius: 15m to 16m
- Channel move speed (upgrade 2): none to 3
- Cooldown (upgrade 2): -45s to removed
- Bullet Evasion (upgrade 3): 60% to 40%
- Channel move speed (upgrade 3): 4 to removed
- Cooldown (upgrade 3): none to -75s

Shared with most heroes:

- Health per boon: 45 to 38

Update page: https://sigilmods.app/patches/2026-04-30-6468

## 10 April 2026, build 6444 (buffed)

Bullet Dance:

- Ability targeting location: CITADEL_ABILITY_TARGETING_LOCATION_SELF to CITADEL_ABILITY_TARGETING_LOCATION_CUSTOM
- Ability upgrades 3: Property upgrades: evasion percent: none to bonus 60.0, property name EvasionPercent
- Ability upgrades 3: Property upgrades: targets per tick: bonus 1, property name TargetsPerTick to removed
- Bullet Evasion: 60% to 0%
- Bullet flurry modifier: Enabled state mask: MODIFIER_STATE_SILENCED_HIDDEN | MODIFIER_STATE_INFINITE_CLIP to MODIFIER_STATE_SILENCED_HIDDEN | MODIFIER_STATE_INFINITE_CLIP | MODIFIER_STATE_SLIDING_DISABLED
- Cooldown: 165s to 145s
- Duration: 3s to 3.5s
- Duration spirit scaling: 0.08 to 0.03
- Fire Rate: 20% to 25%
- Radius min: none to 0.75
- Targeting cone angle: none to 65
- Bullet Evasion (upgrade 3): none to 60%
- Channel move speed (upgrade 3): 3 to 4
- Targets Hit Per Shot (upgrade 3): 1 to removed

Fixation:

- Weapon Damage: 0.18 to 0.2
- Weapon Damage (upgrade 3): 0.14 to 0.12

Sleep Dagger:

- Ability properties: Sleep wake up delay: M subclass scale function: Scaling stats: none to ETechPower, ETechDuration
- Behaviour flag: dont interrupt slide on cast: off to on
- Damage spirit scaling: 2.6 to 2.8
- State after cast: busy with action: on to off
- State after cast: in ability allow zoom: off to on
- State before cast: busy with action: on to off
- State before cast: in ability allow zoom: off to on
- Wake Up Delay spirit scaling: none to 0.003
- Cooldown (upgrade 2): -15s to -17s
- Debuff Duration (upgrade 3): 2.5s to 3s
- Sleep Duration (upgrade 3): 0.75s to 1s

Smoke Bomb:

- Duration spirit scaling: 0.08 to 0.1
- Bullet lifesteal (upgrade 3): 30 to 40

Update page: https://sigilmods.app/patches/2026-04-10-6444

## 1 April 2026, build 6428 (adjusted)

Fixation:

- Stacking modifier: Attributes: none to MODIFIER_ATTRIBUTE_MULTIPLE

Update page: https://sigilmods.app/patches/2026-04-01-6428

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

- Health per boon: 40 to 45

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

- Health per boon: 33 to 40
- Max health: 700 to 740

Update page: https://sigilmods.app/patches/2026-03-10-6384

## 6 March 2026, build 6359 (adjusted)

Spirit power per boon 1.1 to 0.5 halves her spirit build, while Bullet Dance gains 60% evasion but fire rate drops 30% to 20%.

Base stats:

- Spirit power per boon: 1.1 to 0.5

Bullet Dance:

- Ability upgrades 2: Property upgrades: bonus fire rate: none to bonus 10, property name BonusFireRate
- Ability upgrades 3: Property upgrades: evasion percent: bonus 60, property name EvasionPercent to removed
- Ability upgrades 3: Property upgrades: targets per tick: none to bonus 1, property name TargetsPerTick
- Bullet Evasion: 0% to 60%
- Duration spirit scaling: 0.0609 to 0.08
- Fire Rate: 30% to 20%
- Weapon Damage: 6 to 7
- Weapon Damage (upgrade 1): 4 to 7
- Fire Rate (upgrade 2): none to 10%
- Bullet Evasion (upgrade 3): 60% to removed
- Targets Hit Per Shot (upgrade 3): none to 1

Fixation:

- Weapon Damage: 0.2 to 0.18
- Spirit Damage (upgrade 1): 49.5 to 40
- Spirit Damage spirit scaling (upgrade 1): 0.3656 to 0.8
- Weapon Damage (upgrade 3): 0.12 to 0.14

Sleep Dagger:

- Ability properties: Sleep wake up delay: M subclass scale function: Scaling stats: ETechPower, ETechDuration to removed
- Ability upgrades 1: Property upgrades: bullet resist reduction: none to bonus -8.0, property name BulletResistReduction
- Ability upgrades 1: Property upgrades: bullet resist reduction duration: none to bonus 6, property name BulletResistReductionDuration
- Ability upgrades 1: Property upgrades: stamina reduction: bonus 1, property name StaminaReduction to removed
- Ability upgrades 2: Property upgrades: stamina recovery disabled duration: bonus 6, property name StaminaRecoveryDisabledDuration to removed
- Ability upgrades 2: Property upgrades: stamina recovery reduction: bonus -60, property name StaminaRecoveryReduction to removed
- Ability upgrades 3: Property upgrades: bullet resist reduction: bonus -12, property name BulletResistReduction to removed
- Ability upgrades 3: Property upgrades: bullet resist reduction duration: bonus 6, property name BulletResistReductionDuration to removed
- Ability upgrades 3: Property upgrades: debuff duration: none to bonus 2.5, property name DebuffDuration
- Ability upgrades 3: Property upgrades: fire rate slow: bonus 35, property name FireRateSlow to removed
- Ability upgrades 3: Property upgrades: ground dash reduction percent: none to bonus -50, property name GroundDashReductionPercent
- Ability upgrades 3: Property upgrades: sleep duration: none to bonus 0.75, property name SleepDuration
- Ability upgrades 3: Property upgrades: slow percent: none to bonus 50, property name SlowPercent
- Cooldown: 26s to 30s
- New block: ricochet radius scale function (ability properties: ricochet radius: m subclass scale function)
- New modifier: bullet shred postsleep (sleep modifier: post sleep bullet shred modifier)
- Ricochet Range: 20m to 0m
- Sleep Duration: 3s to 2.75s
- Sleep modifier: Post sleep modifier: Auto register modifier value from ability property name: BulletResistReduction
- Sleep modifier: Post sleep modifier: Auto register modifier value from ability property name: FireRateSlow
- Sleep modifier: Post sleep modifier: Auto register modifier value from ability property name: GroundDashReductionPercent
- Sleep modifier: Post sleep modifier: Auto register modifier value from ability property name: SlowPercent
- Sleep Movespeed: 2m to 1.5m
- Wake Up Delay spirit scaling: 0.003 to removed
- Bullet Resist (upgrade 1): none to -8%
- Bullet resist reduction duration (upgrade 1): none to 6
- Stamina Reduction (upgrade 1): 1 to removed
- Cooldown (upgrade 2): -12s to -15s
- Stamina recovery disabled duration (upgrade 2): 6 to removed
- Stamina recovery reduction (upgrade 2): -60 to removed
- Bullet Resist (upgrade 3): -12% to removed
- Bullet resist reduction duration (upgrade 3): 6 to removed
- Dash Distance (upgrade 3): none to -50%
- Debuff Duration (upgrade 3): none to 2.5s
- Fire Rate (upgrade 3): 35% to removed
- Move Speed (upgrade 3): none to 50%
- Sleep Duration (upgrade 3): none to 0.75s

Smoke Bomb:

- Ability upgrades 2: Property upgrades: ability charges: none to bonus 2, property name AbilityCharges
- Ability upgrades 2: Property upgrades: ability cooldown between charge: none to bonus 7, property name AbilityCooldownBetweenCharge
- Ability upgrades 2: Property upgrades: bullet lifesteal: bonus 10, property name BulletLifesteal to removed
- Ability upgrades 2: Property upgrades: post invis buff duration: bonus 8, property name PostInvisBuffDuration to removed
- Ability upgrades 3: Property upgrades: ability charges: bonus 1, property name AbilityCharges to removed
- Ability upgrades 3: Property upgrades: ability cooldown between charge: bonus 7, property name AbilityCooldownBetweenCharge to removed
- Ability upgrades 3: Property upgrades: bullet lifesteal: none to bonus 30, property name BulletLifesteal
- Ability upgrades 3: Property upgrades: dispel on use: none to bonus 1, property name DispelOnUse
- Ability upgrades 3: Property upgrades: phase out duration: bonus 0.5, property name PhaseOutDuration to removed
- Ability upgrades 3: Property upgrades: post invis buff duration: none to bonus 5, property name PostInvisBuffDuration
- Cooldown: 30s to 33s
- Duration spirit scaling: 0.1828 to 0.08
- Invis Sprint Speed: 2m to 0m
- Invis Sprint Speed (upgrade 1): 5m to 7m
- Bullet lifesteal (upgrade 2): 10 to removed
- Charge Delay (upgrade 2): none to 7s
- Charges (upgrade 2): none to 2
- Post invis buff duration (upgrade 2): 8 to removed
- Bullet lifesteal (upgrade 3): none to 30
- Charge Delay (upgrade 3): 7s to removed
- Charges (upgrade 3): 1 to removed
- Dispel on use (upgrade 3): none to 1
- Invincible Duration (upgrade 3): 0.5s to removed
- Post invis buff duration (upgrade 3): none to 5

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

## 4 February 2026, build 6236 (adjusted)

Base stats:

- Item draft weights: Upgrade lifestrike gauntlets: 2.2 to 1.8

Update page: https://sigilmods.app/patches/2026-02-04-6236

## 2 February 2026, build 6226 (adjusted)

Fixation:

- New block: fixation scale function (ability properties: damage bonus fixed per stack: m subclass scale function)

Update page: https://sigilmods.app/patches/2026-02-02-6226

## 2 February 2026, build 6224 (adjusted)

Base stats:

- Item draft weights: Upgrade acolytes glove: 2.2 to 1.8
- Item draft weights: Upgrade boxing glove: 2.2 to 1.8
- Item draft weights: Upgrade crushing fists: 2.2 to 1.8
- Item draft weights: Upgrade melee charge: 2.2 to 1.8
- Item draft weights: Upgrade spirit snatch: 2.2 to 1.8

Update page: https://sigilmods.app/patches/2026-02-02-6224

## 30 January 2026, build 6211 (nerfed)

Bullet Dance fire rate falls from 35% to 30% and Sleep Dagger's upgrade 3 from 40% to 35%. Both cut her gun output directly.

Bullet Dance:

- Fire Rate: 35% to 30%

Sleep Dagger:

- Fire Rate (upgrade 3): 40% to 35%

Update page: https://sigilmods.app/patches/2026-01-30-6211

## 29 January 2026, build 6198 (adjusted)

Base stats:

- Item draft weights: Upgrade endurance: 2.4 to 0.4

Update page: https://sigilmods.app/patches/2026-01-29-6198

## 26 January 2026, build 6169 (adjusted)

Melee target flag change only; truncated flag value means the effect on melee can't be judged.

Melee:

- Ability target flags: CITADEL_UNIT_TARGET_FLAG_PENETRATE_INVULNERABLE to CITADEL_UNIT_TARGET_FLAG_PENETRATE_INVULNERABLE | CITADEL_UNIT_TARGET_FLAG_ALLOW_SMALL_DEPLOYABLES

Update page: https://sigilmods.app/patches/2026-01-26-6169

## 23 January 2026, build 6146 (adjusted)

Base stats:

- Item draft weights: Upgrade blood tribute: 1 to 2.4
- Item draft weights: Upgrade improved spirit: 2.4 to 1
- Item draft weights: Upgrade intensifying clip: 1 to 2.4
- Item draft weights: Upgrade magic storm: 2.4 to 1

Update page: https://sigilmods.app/patches/2026-01-23-6146

## 22 January 2026, build 6127 (adjusted)

Base stats:

- Item draft weights: none to block of 176 values

Weapon:

- Ability properties: Ability charges: Disable value: 0 to -1
- Weapon info: Damage force: none to 50
- Weapon info: Zoom fov relative: none to -40

Melee:

- Melee damage taken scale: 35 to removed
- Removed modifier: parried stun (parry victim modifier)

Bullet Dance:

- Ability properties: Ability charges: Disable value: 0 to -1
- Ag2 cast completed action: none to bullet_flurry_cast_completed
- Ag2 casting action: none to bullet_flurry_casting
- Ag2 channeling action: none to bullet_flurry_channeling
- Auto cast delay modifier: Ag2 hero state: none to param name bullet_flurry_intro
- Behaviour flag: can cancel during cast delay: on to off
- Bullet flurry modifier: Ag2 hero state: none to param name bullet_flurry

Fixation:

- Ability properties: Ability charges: Disable value: 0 to -1

Sleep Dagger:

- Ability properties: Ability charges: Disable value: 0 to -1
- Ag2 cast completed action: none to dagger_cast_completed
- Ag2 casting action: none to dagger_casting
- Ag2 channeling action: none to dagger_channeling

Smoke Bomb:

- Ability properties: Ability charges: M subclass scale function: Class: scale_function_single_stat to scale_function_ability_charges
- Ability upgrades 3: Property upgrades 2: Scale stat filter: EMaxChargesIncrease to removed
- Ability upgrades 3: Property upgrades 4: bonus 0.5, property name PhaseOutDuration to removed
- Ag2 cast completed action: none to smoke_cast_completed
- Ag2 casting action: none to smoke_casting
- Ag2 channeling action: none to smoke_channeling
- Invis modifier: Ag2 hero state: none to param name 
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

- Move speed: 8.3m/s to 8.2m/s
- Sprint speed: 2m/s to 1.6m/s

Update page: https://sigilmods.app/patches/2025-12-16-6044

## 23 November 2025, build 6008 (changed)

Shared with most heroes:

- Max health: 650 to 700

Update page: https://sigilmods.app/patches/2025-11-23-6008

## 22 November 2025, build 6001 (changed)

Shared with most heroes:

- Stamina cooldown: 5.263s to 5s
- Bullet damage: 5.544 to 5.26

Update page: https://sigilmods.app/patches/2025-11-22-6001

## 21 November 2025, build 5983 (nerfed)

Fixation spirit damage at upgrade 1 falls from 55 to 49.5. The headshot multiplier change also applies to Haze's gun.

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

Fixation:

- Spirit Damage (upgrade 1): 55 to 49.5

Shared with most heroes:

- Bullet damage per boon: 0.13 to 0.143
- Stamina cooldown: 5s to 5.263s
- Bullet damage: 5.04 to 5.544

Update page: https://sigilmods.app/patches/2025-11-21-5983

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

## 22 August 2025, build 5818 (adjusted)

Melee:

- Ability type: EAbilityType_Weapon to EAbilityType_Melee

Update page: https://sigilmods.app/patches/2025-08-22-5818

## 18 August 2025, build 5747 (buffed)

Base stats:

- Hero tags: none to #Citadel_Haze_HeroTag_1, #Citadel_Haze_HeroTag_2, #Citadel_Haze_HeroTag_3
- Hero type: none to ECitadelHeroType_Assassin
- Prerelease only: none to no

Weapon:

- Back dash dodge dist: 55 to 50
- Bullet speed: none to 10000
- Bullet speed: 8000 to 30000
- Side dash dodge dist: 50 to 45
- Weapon info: Bullet first segment min length: 800 to removed
- Weapon info: Bullet speed curve: block of 4 values to removed
- Weapon info: Bullet speed curve: block of 4 values to removed
- Weapon info: Standing shoot spread penalty: 0.0, 1.0 to removed

Bullet Dance:

- Bullet speed: none to 10000
- Weapon info: Bullet speed curve: block of 4 values to removed

Fixation:

- Ability properties: Proc damage: Is ability damage property: none to yes
- Bullet speed: none to 10000
- Weapon info: Bullet speed curve: block of 4 values to removed

Sleep Dagger:

- Ability properties: Damage: Is ability damage property: none to yes
- Bullet speed: none to 3500
- Weapon info: Bullet speed curve: block of 4 values to removed

Smoke Bomb:

- Bullet speed: none to 10000
- Weapon info: Bullet speed curve: block of 4 values to removed

Update page: https://sigilmods.app/patches/2025-08-18-5747

## 1 August 2025, build 5714 (adjusted)

Weapon:

- State before cast: busy with action: off to on
- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on
- State while channeling: busy with action: off to on

Bullet Dance:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Fixation:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Sleep Dagger:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Smoke Bomb:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Update page: https://sigilmods.app/patches/2025-08-01-5714

## 29 July 2025, build 5706 (adjusted)

Only shared changes apply: shooting move speed 70% to 75% against light melee 63 to 50. Small net effect.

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

Shared with most heroes:

- Light melee damage: 63 to 50

Update page: https://sigilmods.app/patches/2025-07-29-5706

## 4 July 2025, build 5688 (nerfed)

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

- Time between shots: 0.1s to 0.105s

Bullet Dance:

- Boss damage scale: 0.7 to 1
- Cooldown: 150s to 165s
- Cooldown (upgrade 2): -50s to -45s

Fixation:

- Spirit Damage (upgrade 1): 60 to 55

Sleep Dagger:

- Boss damage scale: 0.7 to 1
- Damage: 70 to 65

Smoke Bomb:

- Boss damage scale: 0.7 to 1

Shared with most heroes:

- Spirit power per boon: 1.25 to 1.1

Update page: https://sigilmods.app/patches/2025-07-04-5688

## 17 June 2025, build 5668 (adjusted)

Headshot multiplier 1.9 to 1.8 is a small cut. Boss damage scale rises from 0.6 to 0.7 on three abilities.

Base stats:

- Level info: 48 values changed

Weapon:

- Headshot multiplier (far): 1.9x to 1.8x
- Headshot multiplier (near): 1.9x to 1.8x

Bullet Dance:

- Boss damage scale: 0.6 to 0.7

Sleep Dagger:

- Boss damage scale: 0.6 to 0.7

Smoke Bomb:

- Boss damage scale: 0.6 to 0.7

Shared with most heroes:

- Bullet damage per boon: 0.2015 to 0.13
- Health per boon: 53 to 33
- Melee damage per boon: 2.53 to 1.58
- Spirit power per boon: 2 to 1.25

Update page: https://sigilmods.app/patches/2025-06-17-5668

## 27 May 2025, build 5648 (nerfed)

Sleep Dagger spirit scaling is trimmed 2.604 to 2.6, a very small reduction on a single number.

Base stats:

- Level info 26: Use standard upgrade: no to yes

Sleep Dagger:

- Damage spirit scaling: 2.604 to 2.6

Update page: https://sigilmods.app/patches/2025-05-27-5648

## 21 May 2025, build 5636 (changed)

Shared with most heroes:

- Melee damage per boon: 2.6714 to 2.53

Update page: https://sigilmods.app/patches/2025-05-21-5636

## 19 May 2025, build 5624 (buffed)

Boss damage scale rises 0.5 to 0.6 on Bullet Dance, Sleep Dagger and Smoke Bomb; boss fights only.

Bullet Dance:

- Boss damage scale: 0.5 to 0.6

Sleep Dagger:

- Boss damage scale: 0.5 to 0.6

Smoke Bomb:

- Boss damage scale: 0.5 to 0.6

Update page: https://sigilmods.app/patches/2025-05-19-5624

## 13 May 2025, build 5599 (buffed)

Smoke Bomb upgrade 3 spirit scaling rises from 0.93 to 1 (+8%). Slightly more damage from spirit investment in the late game.

Smoke Bomb:

- Charges spirit scaling (upgrade 3): 0.93 to 1

Update page: https://sigilmods.app/patches/2025-05-13-5599

## 11 May 2025, build 5583 (nerfed)

Sleep Dagger damage scaling drops 2.8 to 2.604 and its wake-up time scaling falls 0.0033 to 0.003, weakening sleep duration.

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

Bullet Dance:

- Duration spirit scaling: 0.0655 to 0.0609

Fixation:

- Spirit Damage spirit scaling (upgrade 1): 0.3931 to 0.3656

Sleep Dagger:

- Damage spirit scaling: 2.8 to 2.604
- Wake Up Time spirit scaling: 0.0033 to 0.003

Smoke Bomb:

- Duration spirit scaling: 0.1966 to 0.1828
- Charges spirit scaling (upgrade 3): 1 to 0.93

Update page: https://sigilmods.app/patches/2025-05-11-5583

## 8 May 2025, build 5554 (nerfed)

Smoke Bomb bullet lifesteal 15 to 10 at upgrade 2 reduces sustain in her damage loop.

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

- Weapon info: Bullet whiz distance: 150 to 80
- Weapon info: Bullets to fully claim orb: 3 to removed

Sleep Dagger:

- Behaviour flag: dont trigger spell block: on to off

Smoke Bomb:

- Bullet lifesteal (upgrade 2): 15 to 10

Shared with most heroes:

- Health per boon: 27 to 53
- Max health: 500 to 650

Update page: https://sigilmods.app/patches/2025-05-08-5554

## 17 April 2025, build 5530 (buffed)

Bullet Dance:

- Fire Rate: 30% to 35%
- Cooldown (upgrade 2): -40s to -50s

Sleep Dagger:

- Ability upgrades 2: Property upgrades: stamina recovery disabled duration: none to bonus 6, property name StaminaRecoveryDisabledDuration
- Ability upgrades 2: Property upgrades: stamina recovery reduction: none to bonus -60, property name StaminaRecoveryReduction
- New modifier: no stam recovery (sleep modifier: post sleep stamina modifier)
- Stamina recovery disabled duration (upgrade 2): none to 6
- Stamina recovery reduction (upgrade 2): none to -60

Update page: https://sigilmods.app/patches/2025-04-17-5530

## 4 April 2025, build 5524 (changed)

Shared with most heroes:

- Sprint speed: 1.5m/s to 2m/s

Update page: https://sigilmods.app/patches/2025-04-04-5524

## 19 March 2025, build 5517 (changed)

Shared with most heroes:

- Sprint speed: 1m/s to 1.5m/s

Update page: https://sigilmods.app/patches/2025-03-19-5517

## 13 March 2025, build 5510 (adjusted)

Bullet Dance:

- Ability upgrades 1: Property upgrades: spirit damage: bonus 6, property name SpiritDamage to removed
- Ability upgrades 1: Property upgrades: weapon damage bonus: none to bonus 4, property name WeaponDamageBonus
- Bullet flurry modifier: Ability target types: CITADEL_UNIT_TARGET_ALL_ENEMY to removed
- Bullet flurry modifier: Auto register modifier value from ability property name: WeaponDamageBonus
- Bullet flurry modifier: Can be evaded: no to removed
- Bullet flurry modifier: Can proc multiple times from same shot: no to removed
- Bullet flurry modifier: Can proc multiple times on one target: no to removed
- Bullet flurry modifier: Max bullets to proc in shot: 1 to removed
- Bullet flurry modifier: Requires target filter: yes to removed
- Bullet flurry modifier: Roll once for all bullets in a shot: no to removed
- Bullet flurry modifier: Should apply ability cooldown: no to removed
- Spirit Damage: 6 to removed
- Spirit Damage spirit scaling: 0.1 to removed
- Weapon Damage: none to 6
- Spirit Damage (upgrade 1): 6 to removed
- Weapon Damage (upgrade 1): none to 4

Update page: https://sigilmods.app/patches/2025-03-13-5510

## 25 February 2025, build 5496 (adjusted)

Smoke Bomb's phase out duration gains a new scaling function. The notes do not give values, so the real effect is unclear.

Base stats:

- Readability: 5 to removed

Weapon:

- Ag2 source name: none to melee
- Ag2 source name: none to weapon
- Attacks: E attack type slide: Speed bonus curve: none to removed
- Cancel ability key: +in_cancel_ability to removed
- Cancel ability key: +in_cancel_ability to removed

Bullet Dance:

- Cancel ability key: +in_cancel_ability to removed
- Explode Damage: 250 to removed
- Explode Damage spirit scaling: 1.638 to removed

Fixation:

- Cancel ability key: +in_cancel_ability to removed

Sleep Dagger:

- Cancel ability key: +in_cancel_ability to removed

Smoke Bomb:

- Cancel ability key: +in_cancel_ability to removed
- New block: phase out duration scale function (ability properties: phase out duration: m subclass scale function)

Shared with most heroes:

- Sprint speed: 0.5m/s to 1m/s

Update page: https://sigilmods.app/patches/2025-02-25-5496

## 29 January 2025, build 5488 (nerfed)

Fixation:

- Boss damage pct: 20 to removed
- Boss damage scale: 0.5 to 0.2

Update page: https://sigilmods.app/patches/2025-01-29-5488

## 28 January 2025, build 5481 (adjusted)

Weapon:

- Boss damage scale: none to 1

Bullet Dance:

- Boss damage scale: none to 0.5

Fixation:

- Boss damage scale: none to 0.5

Sleep Dagger:

- Boss damage scale: none to 0.5

Smoke Bomb:

- Boss damage scale: none to 0.5

Update page: https://sigilmods.app/patches/2025-01-28-5481

## 27 January 2025, build 5477 (buffed)

Bullet Dance evasion upgrade rises from 40% to 60% and channel move speed from 2 to 3, making the channel far more mobile.

Bullet Dance:

- Bullet Evasion (upgrade 3): 40% to 60%
- Channel move speed (upgrade 3): 2 to 3

Update page: https://sigilmods.app/patches/2025-01-27-5477

## 19 January 2025, build 5474 (changed)

Shared with most heroes:

- Bullet damage per boon: 0.2239 to 0.2015
- Bullet damage: 5.6 to 5.04

Update page: https://sigilmods.app/patches/2025-01-19-5474

## 17 January 2025, build 5458 (adjusted)

Base stats:

- Seasonal bodygroup: hat to removed

Update page: https://sigilmods.app/patches/2025-01-17-5458

## 17 December 2024, build 5437 (adjusted)

Base stats:

- Seasonal bodygroup: none to hat

Update page: https://sigilmods.app/patches/2024-12-17-5437

## 14 December 2024, build 5433 (nerfed)

Weapon:

- Ability properties: Melee damage taken scale: Stats usage flags: none to ConditionallyApplied
- Ability properties: Melee damage taken scale: Usage flags: APUsageFlag_ModifierConditional to removed

Bullet Dance:

- Ability properties: Bonus fire rate: Stats usage flags: none to ConditionallyApplied
- Ability properties: Bonus fire rate: Usage flags: APUsageFlag_ModifierConditional to removed
- Behaviour flag: deactivate crouch toggle on cast: off to on
- Cooldown: 138s to 150s
- Spirit Damage (upgrade 1): 7 to 6
- Cooldown (upgrade 2): -38s to -40s

Fixation:

- Ability properties: Slow percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Slow percent: Usage flags: APUsageFlag_ModifierConditional to removed
- Weapon Damage (upgrade 3): 0.15 to 0.12

Sleep Dagger:

- Ability properties: Bullet resist reduction: Stats usage flags: none to ConditionallyApplied
- Ability properties: Bullet resist reduction: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Fire rate slow: Stats usage flags: none to ConditionallyApplied
- Ability properties: Fire rate slow: Usage flags: APUsageFlag_ModifierConditional to removed
- Bomb fall height: 1.5 to removed
- Drowsy duration: 0.35 to removed
- Drowsy move slow percent: 60 to removed
- New modifier: sleep dagger asleep (sleep modifier)
- Removed modifier: sleep bomb (sleep bomb modifier)
- Removed modifier: sleep dagger drowsy (drowsy modifier)
- Sleep move speed: none to 2
- Tick rate: 0.5 to removed

Smoke Bomb:

- Ability properties: Bullet lifesteal: Stats usage flags: none to ConditionallyApplied
- Ability properties: Bullet lifesteal: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Movement speed while shoot: Stats usage flags: none to ConditionallyApplied
- Ability properties: Movement speed while shoot: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Movement speed while zoom: Stats usage flags: none to ConditionallyApplied
- Ability properties: Movement speed while zoom: Usage flags: APUsageFlag_ModifierConditional to removed
- Invis Sprint Speed (upgrade 1): 6 to 5
- Charge Delay (upgrade 3): 10s to 7s

Shared with most heroes:

- Sprint speed: 0m/s to 0.5m/s

Update page: https://sigilmods.app/patches/2024-12-14-5433

## 26 November 2024, build 5402 (adjusted)

Melee back dash dodge distance set from none to 55 and side dash from none to 50. Slightly more reliable dodging, no other change.

Weapon:

- Back dash dodge dist: none to 55
- Side dash dodge dist: none to 50

Update page: https://sigilmods.app/patches/2024-11-26-5402

## 21 November 2024, build 5375 (adjusted)

Fixation boss damage 30 to 20 is the only clear number. Bullet Dance and Smoke Bomb were reworked with values not shown.

Base stats:

- Boon count per boon: none to 1

Weapon:

- Falloff start range: 866 to 787
- Weapon info: Bullets to fully claim orb: none to 3

Bullet Dance:

- Ability upgrades 1: Property upgrades: spirit damage: none to bonus 7, property name SpiritDamage
- Ability upgrades 1: Property upgrades: weapon damage bonus: bonus 7, property name WeaponDamageBonus to removed
- Bullet flurry modifier: Ability target types: none to CITADEL_UNIT_TARGET_ALL_ENEMY
- Bullet flurry modifier: Auto register modifier value from ability property name: WeaponDamageBonus
- Bullet flurry modifier: Can be evaded: none to no
- Bullet flurry modifier: Can proc multiple times from same shot: none to no
- Bullet flurry modifier: Can proc multiple times on one target: none to no
- Bullet flurry modifier: Max bullets to proc in shot: none to 1
- Bullet flurry modifier: Requires target filter: none to yes
- Bullet flurry modifier: Roll once for all bullets in a shot: none to no
- Bullet flurry modifier: Should apply ability cooldown: none to no
- Explode Damage: none to 250
- Explode Damage spirit scaling: none to 1.638
- Interrupted by: in self bubble: off to on
- Interrupted by: out of game: on to off
- Proc Chance: none to 100%
- Spirit Damage: none to 6
- Spirit Damage spirit scaling: none to 0.1
- Weapon Damage: 5 to removed
- Spirit Damage (upgrade 1): none to 7
- Weapon Damage (upgrade 1): 7 to removed

Fixation:

- Boss damage pct: 30 to 20

Smoke Bomb:

- Ability properties: Ability charges: Disable value: 0 to -1
- Ability upgrades 1: Property upgrades: ability cooldown: bonus -14.0, property name AbilityCooldown to removed
- Ability upgrades 1: Property upgrades: invis move speed mod: none to bonus 6m, property name InvisMoveSpeedMod
- Ability upgrades 2: Property upgrades: bullet lifesteal: none to bonus 15, property name BulletLifesteal
- Ability upgrades 2: Property upgrades: invis move speed mod: bonus 6m, property name InvisMoveSpeedMod to removed
- Ability upgrades 2: Property upgrades: post invis buff duration: none to bonus 8, property name PostInvisBuffDuration
- Ability upgrades 3: Property upgrades 2: Scale stat filter: none to EMaxChargesIncrease
- Ability upgrades 3: Property upgrades 3: none to bonus 10, property name AbilityCooldownBetweenCharge
- Ability upgrades 3: Property upgrades 4: none to bonus 0.5, property name PhaseOutDuration
- Cooldown: 37s to 30s
- Invis modifier: Break on item use: none to no
- New modifier: phaseout modifier (phase out modifier)
- Cooldown (upgrade 1): -14s to removed
- Invis Sprint Speed (upgrade 1): none to 6
- Bullet lifesteal (upgrade 2): none to 15
- Invis Sprint Speed (upgrade 2): 6 to removed
- Post invis buff duration (upgrade 2): none to 8
- Bullet lifesteal (upgrade 3): 30 to removed
- Charge Delay (upgrade 3): none to 10s
- Charges (upgrade 3): none to 1
- Charges spirit scaling (upgrade 3): none to 1
- Phase out duration (upgrade 3): none to 0.5
- Post invis buff duration (upgrade 3): 8 to removed

Update page: https://sigilmods.app/patches/2024-11-21-5375

## 13 November 2024, build 5362 (buffed)

Bullet Dance:

- Weapon Damage: 2 to 5

Update page: https://sigilmods.app/patches/2024-11-13-5362

## 7 November 2024, build 5339 (adjusted)

Bullet Dance now hits 1 target per shot instead of 2, but it can be used without a channel, which helps mobility.

Bullet Dance:

- Ability properties: Ability channel time: M subclass scale function: Scaling stats: ETechPower
- Ability properties: Ability duration: M subclass scale function: Scaling stats: none to ETechPower, EChannelDuration, ETechDuration
- Behaviour flag: channelled: on to off
- Bullet flurry modifier: Auto register modifier value from ability property name: BonusFireRate
- Bullet flurry modifier: Enabled state mask: MODIFIER_STATE_BUSY_WITH_ACTION | MODIFIER_STATE_INFINITE_CLIP to MODIFIER_STATE_SILENCED_HIDDEN | MODIFIER_STATE_INFINITE_CLIP
- Channel Duration: 3s to 0s
- Channel Duration spirit scaling: 0.0655 to removed
- Duration: 0s to 3s
- Duration spirit scaling: none to 0.0655
- Fire Rate: none to 30%
- Interrupted by: out of game: off to on
- Targets Hit Per Shot: 2 to 1

Sleep Dagger:

- Ability upgrades 3: Property upgrades: fire rate slow: none to bonus 40, property name FireRateSlow
- Drowsy modifier: Sleep modifier: Post sleep modifier: Auto register modifier value from ability property name: FireRateSlow
- Fire Rate Slow (upgrade 3): none to 40%

Update page: https://sigilmods.app/patches/2024-11-07-5339

## 24 October 2024, build 5297 (adjusted)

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

Update page: https://sigilmods.app/patches/2024-10-24-5297

## 10 October 2024, build 5249 (nerfed)

Bullet Evasion drops from 25% to 0%, so Bullet Dance no longer protects her from incoming bullets while active.

Bullet Dance:

- Bullet Evasion: 25% to 0%

Update page: https://sigilmods.app/patches/2024-10-10-5249

## 10 October 2024, build 5247 (adjusted)

Fixation max stacks 30 to 40 is a real gain. Upgrade 3 weapon damage falls 0.2 to 0.15, so the stacking reward is weaker there.

Base stats:

- Headshot damage bonus: none to 1x

Bullet Dance:

- Ability properties: Weapon damage bonus: Stat type: none to EBulletDamage
- Ability upgrades 3: Property upgrades: channel move speed: none to bonus 2m, property name ChannelMoveSpeed
- Ability upgrades 3: Property upgrades: evasion percent: none to bonus 40, property name EvasionPercent
- Ability upgrades 3: Property upgrades: targets per tick: bonus 1, property name TargetsPerTick to removed
- Bullet flurry modifier: Auto register modifier value from ability property name: BonusFireRate
- Fire Rate: 15% to removed
- Targets Hit Per Shot: 1 to 2
- Channel move speed (upgrade 3): none to 2
- Evasion Chance (upgrade 3): none to 40%
- Targets Hit Per Shot (upgrade 3): 1 to removed

Fixation:

- Ability properties: Damage bonus fixed per stack: Damage affected by effectiveness: yes to removed
- Max Stacks: 30 to 40
- Weapon Damage (upgrade 3): 0.2 to 0.15

Shared with most heroes:

- Move speed: 8m/s to 8.3m/s

Update page: https://sigilmods.app/patches/2024-10-10-5247

## 26 September 2024, build 5201 (nerfed)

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

Bullet Dance:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_CHANNELLED|CITADEL_ABILITY_BEHAVIOR_EXCLUSIVE_USE|CITADEL_ABILITY_BEHAVIOR_NO_TARGET|CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT... to removed
- Behaviour flag: can cancel during cast delay: off to on
- Behaviour flag: channelled: off to on
- Behaviour flag: cleave disabled: off to on
- Behaviour flag: displays damage impact: off to on
- Behaviour flag: exclusive use: off to on
- Behaviour flag: no target: off to on
- Evasion Chance: 50% to 25%
- Fire Rate: 25% to 15%
- Override bullet radius: none to 10

Sleep Dagger:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_PROJECTILE | CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_DAMAGE_DOESNT_WAKE_FROM_SLEEP | CITADEL_ABILITY_BEHAVIOR_... to removed
- Behaviour flag: damage doesnt wake from sleep: off to on
- Behaviour flag: displays damage impact: off to on
- Behaviour flag: dont trigger spell block: off to on
- Behaviour flag: no target: off to on
- Behaviour flag: projectile: off to on
- Bullet radius: 27 to 24.5

Smoke Bomb:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_DAMAGE_DOESNT_WAKE_FROM_SLEEP | CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_DONT_INTERRUPT_SPRINT | CITADEL_ABILIT... to removed
- Behaviour flag: can cast on zipline: off to on
- Behaviour flag: cleave disabled: off to on
- Behaviour flag: damage doesnt wake from sleep: off to on
- Behaviour flag: dont interrupt sprint: off to on
- Behaviour flag: no target: off to on

Shared with most heroes:

- Bullet damage per boon: 0.285 to 0.2239
- Melee damage per boon: 3.4 to 2.6714

Update page: https://sigilmods.app/patches/2024-09-26-5201

## 12 September 2024, build 5136 (nerfed)

Bullet Dance 130s to 138s, Smoke Bomb 35s to 37s, Sleep Dagger 25s to 26s. Pure cooldown increases with no offsetting gain.

Weapon:

- Cancel ability key: none to +in_cancel_ability
- Cancel ability key: none to +in_cancel_ability

Bullet Dance:

- Cooldown: 130s to 138s
- Cooldown (upgrade 2): -40s to -38s

Sleep Dagger:

- Cooldown: 25s to 26s
- Cooldown (upgrade 2): -13s to -12s

Smoke Bomb:

- Cooldown: 35s to 37s
- Cooldown (upgrade 1): -15s to -14s

Update page: https://sigilmods.app/patches/2024-09-12-5136

## 29 August 2024, build 5100 (buffed)

Base stats:

- Bound abilities: E slot ability climb rope: none to citadel_ability_climb_rope
- Level info: 38 values changed

Weapon:

- Bullet damage: 5.3 to 5.6

Bullet Dance:

- Weapon Damage: 0 to 2

Fixation:

- Max Stacks (upgrade 2): 30 to 40

Sleep Dagger:

- Cooldown: 27s to 25s
- Drowsy duration: 0.25 to 0.35

Smoke Bomb:

- Spot Radius: 20m to 18m

Update page: https://sigilmods.app/patches/2024-08-29-5100

## 15 August 2024, build 5059 (nerfed)

Base stats:

- Ability duration scale: none to 1
- Ability range scale: none to 1

Bullet Dance:

- Cancel ability key: +in_mantle to +in_cancel_ability
- Weapon Damage (upgrade 1): 6 to 7

Fixation:

- Cancel ability key: +in_mantle to +in_cancel_ability
- Duration (upgrade 2): 6s to 5s
- Weapon Damage (upgrade 3): 0.25 to 0.2

Sleep Dagger:

- Cancel ability key: +in_mantle to +in_cancel_ability
- Drowsy duration: none to 0.25
- Drowsy move slow percent: none to 60
- New modifier: sleep dagger drowsy (drowsy modifier)
- Removed modifier: sleep dagger asleep (sleep modifier)

Smoke Bomb:

- Cancel ability key: +in_mantle to +in_cancel_ability

Update page: https://sigilmods.app/patches/2024-08-15-5059

All updates: https://sigilmods.app/patches

---

Sigil is a fan project and is not affiliated with Valve. Deadlock, its game data and names are Valve's; values here are read from the game files as published.
