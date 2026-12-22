# Ivy changes in every Deadlock patch

> Every Deadlock update that changed Ivy, newest first: 75 updates since 15 Aug 2024, each value old to new from the game files. Buffed in 14, nerfed in 21. Latest: 22 Dec 2026.

75 Deadlock updates changed Ivy between 15 August 2024 and 22 December 2026, read from the game files. The latest, build 6938, buffed Ivy.

## 22 December 2026, build 6938 (buffed)

Air Drop targeting now ignores obscuring blockers, so it can be placed on targets hidden behind smoke or fog.

Air Drop:

- Targetting los check: none to Bounds_IgnoreObscureBlockers

Update page: https://sigilmods.app/patches/2026-12-22-6938

## 29 November 2026, build 6889 (buffed)

Weapon:

- Bullet damage: 4.45 to 4.63

Shared with most heroes:

- Max health: 690 to 715

Update page: https://sigilmods.app/patches/2026-11-29-6889

## 26 November 2026, build 6871 (nerfed)

Health per boon 45 to 44 and no bullet growth bump. Air Drop and Stone Form values changed, but the detail is not shown here.

Base stats:

- Health per boon: 45 to 44

Air Drop:

- Ability upgrades 1: Property upgrades 2: Scale stat filter: ETechPower to removed
- Ability upgrades 2: Property upgrades 2: Scale stat filter: none to ETechPower
- Behaviour flag: flying: off to on
- Barrier (upgrade 1): 300 to removed
- Barrier spirit scaling (upgrade 1): 0.7 to removed
- Debuff Duration (upgrade 1): none to 3s
- Move Speed (upgrade 1): none to 32%
- Barrier (upgrade 2): none to 300
- Barrier spirit scaling (upgrade 2): none to 0.7
- Debuff Duration (upgrade 2): 3s to removed
- Move Speed (upgrade 2): 32% to removed

Stone Form:

- Ability upgrades 2: Property upgrades: ability cooldown: bonus -25, property name AbilityCooldown to removed
- Ability upgrades 2: Property upgrades: stun duration: none to bonus 0.75, css class duration, property name StunDuration
- Ability upgrades 3: Property upgrades: ability cooldown: none to bonus -25, property name AbilityCooldown
- Ability upgrades 3: Property upgrades: stun duration: bonus 0.75, css class duration, property name StunDuration to removed
- Cooldown (upgrade 2): -25s to removed
- Stun Duration (upgrade 2): none to 0.75s
- Cooldown (upgrade 3): none to -25s
- Damage spirit scaling (upgrade 3): 1.5 to 1.2
- Stun Duration (upgrade 3): 0.75s to removed

Shared with most heroes:

- Bullet damage per boon: 0.08 to 0.084
- Max health: 755 to 690

Update page: https://sigilmods.app/patches/2026-11-26-6871

## 30 October 2026, build 6826 (adjusted)

Base stats:

- Hero type: ECitadelHeroType_Marksman to ECitadelHeroType_Healer

Melee:

- Ability target types: CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_TROPHY_ENEMY to CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_PICKUP_ENEMY

Update page: https://sigilmods.app/patches/2026-10-30-6826

## 20 October 2026, build 6801 (adjusted)

Kudzu Connection's tether modifier gains an extendable flag. No values change.

Kudzu Connection:

- Tether modifier: Duration extendible: none to yes

Update page: https://sigilmods.app/patches/2026-10-20-6801

## 29 September 2026, build 6711 (adjusted)

Air Drop has values removed and added with no readable before and after, so the balance direction cannot be judged.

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

Air Drop:

- Flying modifier: Enabled state mask: MODIFIER_STATE_ABILITY_MOVEMENT | MODIFIER_STATE_SPRINTING | MODIFIER_STATE_DASH_DISABLED | MODIFIER_STATE_SHOOTING_DISABLED | MODIFIER_STATE_JUMP_DISABLED |... to MODIFIER_STATE_ABILITY_MOVEMENT | MODIFIER_STATE_SPRINTING | MODIFIER_STATE_DASH_DISABLED | MODIFIER_STATE_AIR_JUMPS_DISABLED | MODIFIER_STATE_SHOOTING_DISAB...
- Grab modifier: Ally possible stuck distance: 320 to removed
- Grab modifier: Apply drag state flags to enemies: none to no
- Grab modifier: Break on parent stunned: none to no
- Grab modifier: Chase at least source speed: none to yes
- Grab modifier: Damping factor: none to 20
- Grab modifier: Drag distance: none to -60
- Grab modifier: Duration reducible: none to yes
- Grab modifier: Duration reducible by crowd control diminish: none to yes
- Grab modifier: Enabled state mask: MODIFIER_STATE_ABILITY_MOVEMENT | MODIFIER_STATE_SHOOTING_DISABLED | MODIFIER_STATE_MELEE_DISABLED | MODIFIER_STATE_IGNORE_PORTALS to MODIFIER_STATE_ABILITY_MOVEMENT | MODIFIER_STATE_SHOOTING_DISABLED | MODIFIER_STATE_MELEE_DISABLED
- Grab modifier: Follow damping factor: 20 to removed
- Grab modifier: Follow distance: -60 to removed
- Grab modifier: Horizontal offset: none to 0
- Grab modifier: Lift height: -120 to removed
- Grab modifier: Lift horizontal: 0 to removed
- Grab modifier: Offset basis: none to EDragOffset_SourceVelocity
- Grab modifier: Stuck distance: none to 320
- Grab modifier: Vertical offset: none to -120
- Grab modifier: Zero velocity on end: none to no
- Weapon info: block of 8 values to removed
- Weapon infos: none to block of 1 value

Entangling Thorns:

- Weapon info: block of 9 values to removed
- Weapon infos: none to block of 1 value

Kudzu Connection:

- Targetting los check: ELOSCheck_Bounds_IgnoreObscureBlockers to Bounds_IgnoreObscureBlockers
- Weapon info: block of 16 values to removed
- Weapon infos: none to block of 1 value

Stone Form:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Update page: https://sigilmods.app/patches/2026-09-29-6711

## 16 September 2026, build 6694 (nerfed)

Stone Form radius 6m to 5.75m and T1 max health heal 7% to 6% make her defensive form weaker.

Air Drop:

- Move Speed (upgrade 2): 40% to 32%

Entangling Thorns:

- Move Speed: 35% to 28%

Stone Form:

- Radius: 6m to 5.75m
- Max Health Heal (upgrade 1): 7% to 6%

Update page: https://sigilmods.app/patches/2026-09-16-6694

## 12 August 2026, build 6677 (nerfed)

Stone Form:

- Stun Duration (upgrade 3): 1s to 0.75s

Update page: https://sigilmods.app/patches/2026-08-12-6677

## 28 July 2026, build 6642 (nerfed)

Stone Form T3 spirit scaling drops from 1.7 to 1.5, reducing its damage with spirit builds.

Stone Form:

- Damage spirit scaling (upgrade 3): 1.7 to 1.5

Update page: https://sigilmods.app/patches/2026-07-28-6642

## 30 June 2026, build 6601 (buffed)

Base stats:

- Level info: 38 values changed

Air Drop:

- Cooldown: 85s to 100s
- Cooldown reduction pct on others: 25 to 30

Entangling Thorns:

- Damage Per Second spirit scaling: 0.45 to 0.55

Kudzu Connection:

- Replicated Healing scaling with level up boons: 0.5 to 0.85

Shared with most heroes:

- Health per boon: 47 to 45

Update page: https://sigilmods.app/patches/2026-06-30-6601

## 3 June 2026, build 6541 (adjusted)

Base stats:

- Purchase bonuses: E item slot type weapon mod 1: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 2: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 3: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 4: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 5: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE

Air Drop:

- Ability properties: Air drop outgoing damage percent: Provided property type: MODIFIER_VALUE_DAMAGE_PERCENT to MODIFIER_VALUE_ALL_DAMAGE_MULTIPLIER
- Ability properties: Ally outgoing damage percent: Provided property type: MODIFIER_VALUE_DAMAGE_PERCENT to MODIFIER_VALUE_ALL_DAMAGE_MULTIPLIER
- Ability properties: Bullet armor reduction: Provided property type: MODIFIER_VALUE_BULLET_ARMOR_DAMAGE_RESIST_REDUCTION to MODIFIER_VALUE_BULLET_AND_MELEE_RESIST_REDUCTION

Update page: https://sigilmods.app/patches/2026-06-03-6541

## 22 May 2026, build 6514 (adjusted)

Base stats:

- Map mod cost bonuses: 60 values changed

Kudzu Connection:

- Ability properties: Bullet lifesteal percent: M subclass scale function: Scaling stats: EHealingOutput, ETechPower to removed
- Targetting los check: none to ELOSCheck_Bounds_IgnoreObscureBlockers

Shared with most heroes:

- Health per boon: 50 to 47
- Max health: 765 to 755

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

Entangling Thorns:

- Ability properties: Radius: Street brawl value: none to 5.1
- Ability upgrades 2: Property upgrades: radius: Street brawl bonus: none to 1.7

Shared with most heroes:

- Health per boon: 57 to 50

Update page: https://sigilmods.app/patches/2026-04-30-6468

## 10 April 2026, build 6444 (adjusted)

Entangling Thorns:

- Behaviour flag: dont interrupt slide on cast: off to on

Update page: https://sigilmods.app/patches/2026-04-10-6444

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

Air Drop:

- Cast Range: 18m to 22m
- Cooldown: 65s to 85s
- Cooldown reduction pct on others: none to 25

Stone Form:

- Damage spirit scaling: 0.8 to 0.6
- Damage spirit scaling (upgrade 3): 2 to 1.7

Shared with most heroes:

- Health per boon: 52 to 57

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

## 14 March 2026, build 6395 (buffed)

Stone Form:

- Duration: 0s to 3s

Update page: https://sigilmods.app/patches/2026-03-14-6395

## 10 March 2026, build 6384 (adjusted)

Base stats:

- Bullet damage per boon: 0.06 to 0.08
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

Air Drop:

- Explode Damage spirit scaling: 1 to 0.7
- Barrier spirit scaling (upgrade 1): 1 to 0.7
- Move Speed (upgrade 2): 50% to 40%

Kudzu Connection:

- New modifier: tether no connection (tether modifier: no connection modifier)
- Removed modifier: has target modifier (tether modifier: has target modifier)

Shared with most heroes:

- Health per boon: 44 to 52
- Max health: 725 to 765

Update page: https://sigilmods.app/patches/2026-03-10-6384

## 10 March 2026, build 6379 (adjusted)

Air Drop:

- New modifier: airdrop bulletresist (bullet resist modifier)
- New modifier: airlift slow (slow modifier)
- New modifier: silenced (silence modifier)
- Removed modifier: airlift explode aura (ao e modifier)

Kudzu Connection:

- New modifier: has target modifier (tether modifier: has target modifier)

Update page: https://sigilmods.app/patches/2026-03-10-6379

## 7 March 2026, build 6373 (nerfed)

Entangling Thorns:

- Damage Per Second spirit scaling: 0.55 to 0.45

Update page: https://sigilmods.app/patches/2026-03-07-6373

## 6 March 2026, build 6359 (nerfed)

Bullet damage per boon 0.121 to 0.06 halves her per-boon scaling, and Air Drop lost many values in the update, adding uncertainty.

Base stats:

- Bullet damage per boon: 0.121 to 0.06

Weapon:

- Auto intrinsic modifiers: none to list of 1
- Bullet damage: 4.59 to 4.45

Air Drop:

- Ability upgrades 1: Property upgrades 2: Scale stat filter: none to ETechPower
- Ability upgrades 2: Property upgrades: air drop bullet shield: bonus 200, property name AirDropBulletShield to removed
- Ability upgrades 2: Property upgrades: debuff duration: none to bonus 3, property name DebuffDuration
- Ability upgrades 2: Property upgrades: on land damage radius: bonus 5m, property name OnLandDamageRadius to removed
- Ability upgrades 2: Property upgrades: slow percent: none to bonus 50, property name SlowPercent
- Ability upgrades 3: Property upgrades: air drop bullet shield: none to scale stat filter ETechPower, upgrade type EAddToScale, bonus 1.0, property name AirDropBulletShield
- Ability upgrades 3: Property upgrades: explode damage: none to scale stat filter ETechPower, upgrade type EAddToScale, bonus 1.5, property name ExplodeDamage
- Ally cast delay: 0.2 to 0.1
- Barrier: 150 to 0
- Barrier spirit scaling: 1.395 to 0
- Buff Duration: 5s to 8s
- Cast Delay: 1.3s to 0.1s
- Cast Range: 14m to 18m
- Cooldown: 100s to 65s
- Debuff Duration: 3s to 0s
- Dropped buff modifier: Auto register modifier value from ability property name: AirDropOutgoingDamagePercent
- Duration: 16s to 21s
- Explode Damage spirit scaling: 2.325 to 1
- Interrupt Cooldown: none to 3.5s
- Landing Radius: 12m to 20m
- Move collide speed: 433.071 to 393.701
- Move Speed: 30% to 0%
- On land damage radius start: 4 to 16
- Outgoing Damage Bonus: none to 20%
- Target air speed base: 433.071 to 393.701
- Target air speed fast: 708.661 to 866.142
- Toss duration: 1s to removed
- Toss speed: 400 to removed
- Barrier (upgrade 1): none to 300
- Barrier spirit scaling (upgrade 1): none to 1
- Bullet Resist (upgrade 1): -20% to removed
- Duration (upgrade 1): 8s to removed
- Barrier (upgrade 2): 200 to removed
- Debuff Duration (upgrade 2): none to 3s
- Landing Radius (upgrade 2): 5m to removed
- Move Speed (upgrade 2): none to 50%
- Barrier spirit scaling (upgrade 3): none to 1
- Explode Damage spirit scaling (upgrade 3): none to 1.5

Entangling Thorns:

- Ability upgrades 2: Property upgrades: ability duration: bonus 2, property name AbilityDuration to removed
- Ability upgrades 2: Property upgrades: DPS: none to scale stat filter ETechPower, upgrade type EAddToScale, bonus 0.5, property name DPS
- Ability upgrades 2: Property upgrades: radius: none to bonus 2m, property name Radius
- Ability upgrades 3: Property upgrades: DPS: bonus 36.0, property name DPS to removed
- Ability upgrades 3: Property upgrades: entangle duration: none to bonus 1.6, property name EntangleDuration
- Ability upgrades 3: Property upgrades: radius: bonus 2m, property name Radius to removed
- Ability upgrades 3: Property upgrades: time to entangle: none to bonus 2, property name TimeToEntangle
- Damage Per Second spirit scaling: 0.65 to 0.55
- New modifier: immobilize (aura modifier: m modifier provided by aura: entangle modifier)
- Damage Per Second spirit scaling (upgrade 2): none to 0.5
- Duration (upgrade 2): 2s to removed
- Radius (upgrade 2): none to 2m
- Damage Per Second (upgrade 3): 36 to removed
- Entangle duration (upgrade 3): none to 1.6
- Radius (upgrade 3): 2m to removed
- Time to entangle (upgrade 3): none to 2

Kudzu Connection:

- Ability upgrades 1: Property upgrades: bonus fire rate: bonus 8, property name BonusFireRate to removed
- Ability upgrades 1: Property upgrades: move speed bonus: none to bonus 2m, property name MoveSpeedBonus
- Ability upgrades 2: Property upgrades: bonus fire rate: none to bonus 8, property name BonusFireRate
- Ability upgrades 2: Property upgrades: bullet lifesteal percent: none to bonus 8, property name BulletLifestealPercent
- Ability upgrades 2: Property upgrades: move speed bonus: bonus 2.0m, property name MoveSpeedBonus to removed
- Ability upgrades 3: Property upgrades: ability cooldown: none to bonus -37, property name AbilityCooldown
- Ability upgrades 3: Property upgrades: ability duration: none to bonus -13, property name AbilityDuration
- Ability upgrades 3: Property upgrades: total tether targets: bonus 1, property name TotalTetherTargets to removed
- Bullet Lifesteal spirit scaling: 0.186 to 0.15
- Fire Rate spirit scaling: 0.25 to 0.18
- Fire Rate (upgrade 1): 8% to removed
- Move Speed (upgrade 1): none to 2m
- Bullet Lifesteal (upgrade 2): none to 8%
- Fire Rate (upgrade 2): none to 8%
- Move Speed (upgrade 2): 2m to removed
- Cooldown (upgrade 3): none to -37s
- Duration (upgrade 3): none to -13s
- Tether Count (upgrade 3): 1 to removed

Stone Form:

- Ability upgrades 1: Property upgrades: ability cooldown: bonus -19.0, property name AbilityCooldown to removed
- Ability upgrades 1: Property upgrades: max health regen: none to bonus 7.0, property name MaxHealthRegen
- Ability upgrades 2: Property upgrades: ability cooldown: none to bonus -25, property name AbilityCooldown
- Ability upgrades 2: Property upgrades: damage: bonus 67.5, css class tech_damage, property name Damage to removed
- Ability upgrades 2: Property upgrades: stun duration: bonus 0.5, css class duration, property name StunDuration to removed
- Ability upgrades 3: Property upgrades: damage: none to scale stat filter ETechPower, upgrade type EAddToScale, bonus 2.0, property name Damage
- Ability upgrades 3: Property upgrades: max health regen: bonus 13, property name MaxHealthRegen to removed
- Ability upgrades 3: Property upgrades: stun duration: none to bonus 1, css class duration, property name StunDuration
- Cooldown: 37s to 40s
- Damage spirit scaling: 1.5 to 0.8
- Statue scale: 1 to removed
- Cooldown (upgrade 1): -19s to removed
- Max Health Heal (upgrade 1): none to 7%
- Cooldown (upgrade 2): none to -25s
- Damage (upgrade 2): 67.5 to removed
- Stun Duration (upgrade 2): 0.5s to removed
- Damage spirit scaling (upgrade 3): none to 2
- Max Health Heal (upgrade 3): 13% to removed
- Stun Duration (upgrade 3): none to 1s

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

## 2 February 2026, build 6224 (adjusted)

Base stats:

- Item draft weights: Upgrade acolytes glove: 2.2 to 1.8
- Item draft weights: Upgrade boxing glove: 2.2 to 1.8
- Item draft weights: Upgrade crushing fists: 2.2 to 1.8
- Item draft weights: Upgrade melee charge: 2.2 to 1.8
- Item draft weights: Upgrade spirit snatch: 2.2 to 1.8

Update page: https://sigilmods.app/patches/2026-02-02-6224

## 30 January 2026, build 6211 (buffed)

Base stats:

- Heavy melee damage: 99 to 116
- Light melee damage: 43 to 50
- Melee damage per boon: 1.34 to 1.58

Watcher's Covenant:

- Fire Rate spirit scaling: 0.279 to 0.25
- Fire Rate (upgrade 1): 10% to 8%

Update page: https://sigilmods.app/patches/2026-01-30-6211

## 29 January 2026, build 6198 (adjusted)

Base stats:

- Item draft weights: Upgrade endurance: 2.4 to 0.4

Update page: https://sigilmods.app/patches/2026-01-29-6198

## 26 January 2026, build 6169 (adjusted)

Melee target flag change only; the new flag text is cut off, so the impact can't be judged.

Melee:

- Ability target flags: CITADEL_UNIT_TARGET_FLAG_PENETRATE_INVULNERABLE to CITADEL_UNIT_TARGET_FLAG_PENETRATE_INVULNERABLE | CITADEL_UNIT_TARGET_FLAG_ALLOW_SMALL_DEPLOYABLES

Update page: https://sigilmods.app/patches/2026-01-26-6169

## 22 January 2026, build 6127 (adjusted)

Changes are mostly technical flags and dependent ability swaps, plus the loss of parry stun on melee. No clear value shift.

Base stats:

- Item draft weights: none to block of 176 values

Weapon:

- Ability properties: Ability charges: Disable value: 0 to -1
- Weapon info: Damage force: none to 50
- Weapon info: Zoom fov relative: none to -40

Melee:

- Melee damage taken scale: 35 to removed
- Removed modifier: parried stun (parry victim modifier)

Air Drop:

- Ability properties: Ability charges: Disable value: 0 to -1

Kudzu Bomb:

- Ability properties: Ability charges: Disable value: 0 to -1

Stone Form:

- Ability properties: Ability charges: Disable value: 0 to -1

Watcher's Covenant:

- Ability properties: Ability charges: Disable value: 0 to -1
- Dependent abilities: none to citadel ability tangotether trigger None
- Dependent abilities: citadel_ability_tangotether_trigger to removed

Update page: https://sigilmods.app/patches/2026-01-22-6127

## 20 January 2026, build 6104 (adjusted)

Only base stat values removed, with no replacement shown, so the real effect cannot be read from the notes.

Base stats:

- Collision height: 80 to removed
- Collision radius: 20 to removed
- Step height: 32 to removed

Update page: https://sigilmods.app/patches/2026-01-20-6104

## 29 December 2025, build 6064 (buffed)

Air Drop:

- Ally outgoing damage percent: -30 to -20

Watcher's Covenant:

- New block: tether heal scale function (ability properties: tether shared heal pct: m subclass scale function)
- Replicated Healing: 25% to 35%
- Replicated Healing scaling with level up boons: none to 0.5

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

- Max health: 675 to 725

Update page: https://sigilmods.app/patches/2025-11-23-6008

## 22 November 2025, build 6001 (nerfed)

Bullet damage 4.84 to 4.59 (-5%). Small per-shot trim; her output leans more on ability damage.

Weapon:

- Bullet damage: 4.84 to 4.59

Shared with most heroes:

- Stamina cooldown: 5.263s to 5s

Update page: https://sigilmods.app/patches/2025-11-22-6001

## 21 November 2025, build 5983 (buffed)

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

Air Drop:

- Ally outgoing damage percent: -50 to -30
- Cast Range: 12m to 14m

Kudzu Bomb:

- Damage Per Second: 50 to 40
- Damage Per Second spirit scaling: 0.558 to 0.65
- Damage Per Second (upgrade 3): 40 to 36

Stone Form:

- Cooldown: 42s to 37s
- Damage (upgrade 2): 75 to 67.5

Watcher's Covenant:

- Bullet Lifesteal: 10% to 15%

Shared with most heroes:

- Bullet damage per boon: 0.11 to 0.121
- Stamina cooldown: 5s to 5.263s
- Bullet damage: 4.4 to 4.84

Update page: https://sigilmods.app/patches/2025-11-21-5983

## 2 October 2025, build 5920 (adjusted)

Bullet damage per boon 0.15 to 0.11 and Kudzu DPS 55 to 50 hurt, but Stone Form spirit scaling 0.9749 to 1.5 is a large gain.

Base stats:

- Bullet damage per boon: 0.15 to 0.11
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
- Spirit power per boon: 1.1 to 1.2

Air Drop:

- Bullet Resist: 40% to removed
- Grab modifier: Auto register modifier value from ability property name: FlyingBulletResist

Kudzu Bomb:

- Damage Per Second: 55 to 50
- Damage Per Second (upgrade 3): 46 to 40

Stone Form:

- Damage spirit scaling: 0.9749 to 1.5

Update page: https://sigilmods.app/patches/2025-10-02-5920

## 22 August 2025, build 5818 (adjusted)

Melee:

- Ability type: EAbilityType_Weapon to EAbilityType_Melee

Update page: https://sigilmods.app/patches/2025-08-22-5818

## 18 August 2025, build 5747 (nerfed)

Stone Form duration 2s to 0s removes her defensive window, and standing spread 0 to 1.5 makes her weapon less accurate when still.

Base stats:

- Hero tags: none to #Citadel_Tengu_HeroTag_1, #Citadel_Tengu_HeroTag_2, #Citadel_Tengu_HeroTag_3
- Hero type: none to ECitadelHeroType_Marksman
- Prerelease only: none to no

Weapon:

- Back dash dodge dist: 55 to 50
- Bullet speed: none to 10000
- Bullet speed: none to 22500
- Side dash dodge dist: 50 to 45
- Spread (standing): 0 to 1.5
- Weapon info: Aiming move spread penalty: 0.0, 0.0 to removed
- Weapon info: Bullet speed curve: block of 4 values to removed
- Weapon info: Bullet speed curve: block of 4 values to removed
- Weapon info: Standing move spread penalty: 0.0, 0.0 to removed
- Weapon info: Standing shoot spread penalty: 0.0, 0.0 to removed

Air Drop:

- Ability properties: Explode damage: Is ability damage property: none to yes
- Bullet speed: none to 1000
- Grab modifier: Enabled state mask: MODIFIER_STATE_ABILITY_MOVEMENT | MODIFIER_STATE_SHOOTING_DISABLED | MODIFIER_STATE_MELEE_DISABLED to MODIFIER_STATE_ABILITY_MOVEMENT | MODIFIER_STATE_SHOOTING_DISABLED | MODIFIER_STATE_MELEE_DISABLED | MODIFIER_STATE_IGNORE_PORTALS
- Toss duration: none to 1s
- Weapon info: Bullet speed curve: block of 4 values to removed

Kudzu Bomb:

- Ability properties: Dps: Is ability damage property: none to yes
- Ag2 cast completed action: none to throw_completed
- Bullet speed: none to 1800
- Weapon info: Bullet speed curve: block of 4 values to removed

Stone Form:

- Ability properties: Damage: Is ability damage property: none to yes
- Bullet speed: none to 10000
- Duration: 2s to 0s
- Weapon info: Bullet speed curve: block of 4 values to removed

Watcher's Covenant:

- Bullet speed: none to 4000
- Weapon info: Bullet speed curve: block of 4 values to removed

Update page: https://sigilmods.app/patches/2025-08-18-5747

## 1 August 2025, build 5714 (adjusted)

Weapon:

- State before cast: busy with action: off to on
- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on
- State while channeling: busy with action: off to on

Air Drop:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Kudzu Bomb:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Stone Form:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Watcher's Covenant:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Update page: https://sigilmods.app/patches/2025-08-01-5714

## 29 July 2025, build 5706 (adjusted)

Light melee 54 to 43 is her main hero-specific cut, partly offset by shooting move speed 70% to 75%.

Base stats:

- Air dash distance: none to 8m
- Air dash duration: none to 0.43s
- Dash distance: none to 10m
- Dash duration: none to 0.62s
- Light melee damage: 54 to 43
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

Base stats:

- Bullet damage per boon: 0.16 to 0.15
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

- Move speed while shooting: 100% to 70%
- Time between shots: 0.07s to 0.0735s

Air Drop:

- Boss damage scale: 0.7 to 1
- Cooldown: 90s to 100s
- Explode Damage: 125 to 115

Kudzu Bomb:

- Boss damage scale: 0.7 to 1
- Damage Per Second: 60 to 55
- Damage Per Second (upgrade 3): 50 to 46

Stone Form:

- Boss damage scale: 0.7 to 1
- Damage: 80 to 75
- Damage (upgrade 2): 80 to 75

Watcher's Covenant:

- Boss damage scale: 0.7 to 1
- Move while shooting speed penalty reduction percent: none to 100
- Move while zoomed speed penalty reduction percent: none to 100
- Tether modifier: Buff modifier: Auto register modifier value from ability property name: MoveWhileShootingSpeedPenaltyReductionPercent
- Tether modifier: Buff modifier: Auto register modifier value from ability property name: MoveWhileZoomedSpeedPenaltyReductionPercent

Shared with most heroes:

- Spirit power per boon: 1.25 to 1.1

Update page: https://sigilmods.app/patches/2025-07-04-5688

## 17 June 2025, build 5668 (nerfed)

Base stats:

- Level info: 48 values changed
- Melee damage per boon: 2.15 to 1.34

Weapon:

- Headshot multiplier (far): 1.9x to 1.8x
- Headshot multiplier (near): 1.9x to 1.8x

Air Drop:

- Boss damage scale: 0.6 to 0.7

Kudzu Bomb:

- Boss damage scale: 0.6 to 0.7

Stone Form:

- Boss damage scale: 0.6 to 0.7

Watcher's Covenant:

- Boss damage scale: 0.6 to 0.7

Shared with most heroes:

- Bullet damage per boon: 0.26 to 0.16
- Health per boon: 71 to 44
- Spirit power per boon: 2 to 1.25

Update page: https://sigilmods.app/patches/2025-06-17-5668

## 27 May 2025, build 5648 (adjusted)

Base stats:

- Level info 26: Use standard upgrade: no to yes

Update page: https://sigilmods.app/patches/2025-05-27-5648

## 21 May 2025, build 5636 (changed)

Shared with most heroes:

- Melee damage per boon: 2.27 to 2.15

Update page: https://sigilmods.app/patches/2025-05-21-5636

## 19 May 2025, build 5624 (buffed)

Boss damage scale rises 0.5 to 0.6 on Air Drop, Kudzu Bomb, Stone Form and Watcher's Covenant; boss fights only.

Air Drop:

- Boss damage scale: 0.5 to 0.6

Kudzu Bomb:

- Boss damage scale: 0.5 to 0.6

Stone Form:

- Boss damage scale: 0.5 to 0.6

Watcher's Covenant:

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

Air Drop:

- Combat Barrier spirit scaling: 1.5 to 1.395
- Explode Damage spirit scaling: 2.5 to 2.325

Kudzu Bomb:

- Damage Per Second spirit scaling: 0.6 to 0.558

Stone Form:

- Damage spirit scaling: 1.0483 to 0.9749

Watcher's Covenant:

- Bullet Lifesteal spirit scaling: 0.2 to 0.186
- Fire Rate spirit scaling: 0.3 to 0.279

Update page: https://sigilmods.app/patches/2025-05-11-5583

## 8 May 2025, build 5554 (nerfed)

Base stats:

- Bullet damage per boon: 0.306 to 0.26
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

- Bullet damage: 4.68 to 4.4
- Weapon info: Bullet whiz distance: 150 to 80
- Weapon info: Bullets to fully claim orb: 4 to removed

Air Drop:

- Ability properties: Air drop bullet shield: Provided property type: MODIFIER_VALUE_BULLET_SHIELD_HEALTH_MAX to MODIFIER_VALUE_BARRIER_HEALTH
- Ag2 casting action: none to ivy_airlift_casting
- Ao e modifier: Ag2 hero state: none to param name 
- Buff Duration: 12s to 5s
- Cast Range: 8m to 12m
- Combat Barrier: 200 to 150
- Combat Barrier spirit scaling: 2.5 to 1.5
- Debuff Duration: 4s to 3s
- Dropped buff modifier: Ag2 hero state: none to param name 
- Dropped buff modifier: Class: modifier_temp_bullet_shield to modifier_base
- Exploding ally modifier: Ag2 hero state: none to param name 
- Flying modifier: Ag2 base state: none to param name 
- Flying modifier: Ag2 hero state: none to param name 
- Grab modifier: Ag2 base state: none to param name 
- Grab modifier: Ag2 hero state: none to param name 
- Landing Radius: 14m to 12m
- Targeting cone angle: 60 to 40
- Duration (upgrade 1): 12s to 8s
- Combat Barrier (upgrade 2): 300 to 200
- Silence Duration (upgrade 3): 4.5s to 3s

Kudzu Bomb:

- Ag2 casting action: none to throw

Stone Form:

- Max Health Heal: 8% to 6%
- Max Health Heal (upgrade 3): 16% to 13%

Watcher's Covenant:

- Bullet Lifesteal: 12% to 10%
- Bullet Lifesteal spirit scaling: 0.3 to 0.2
- Replicated Healing: 30% to 25%

Shared with most heroes:

- Health per boon: 35 to 71
- Max health: 525 to 675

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

- Readability: 0 to removed

Weapon:

- Ag2 source name: none to melee
- Ag2 source name: none to weapon
- Attacks: E attack type slide: Speed bonus curve: none to removed
- Cancel ability key: +in_cancel_ability to removed
- Cancel ability key: +in_cancel_ability to removed

Air Drop:

- Cancel ability key: +in_cancel_ability to removed
- Flying modifier: Enabled state mask: MODIFIER_STATE_SPRINTING | MODIFIER_STATE_DASH_DISABLED | MODIFIER_STATE_SHOOTING_DISABLED | MODIFIER_STATE_JUMP_DISABLED | MODIFIER_STATE_DUCKING_DISABLED |... to MODIFIER_STATE_ABILITY_MOVEMENT | MODIFIER_STATE_SPRINTING | MODIFIER_STATE_DASH_DISABLED | MODIFIER_STATE_SHOOTING_DISABLED | MODIFIER_STATE_JUMP_DISABLED |...
- Grab modifier: Enabled state mask: MODIFIER_STATE_SHOOTING_DISABLED | MODIFIER_STATE_MELEE_DISABLED to MODIFIER_STATE_ABILITY_MOVEMENT | MODIFIER_STATE_SHOOTING_DISABLED | MODIFIER_STATE_MELEE_DISABLED

Kudzu Bomb:

- Cancel ability key: +in_cancel_ability to removed

Stone Form:

- Cancel ability key: +in_cancel_ability to removed

Watcher's Covenant:

- Cancel ability key: +in_cancel_ability to removed

Shared with most heroes:

- Sprint speed: 0.5m/s to 1m/s

Update page: https://sigilmods.app/patches/2025-02-25-5496

## 28 January 2025, build 5481 (adjusted)

Weapon:

- Boss damage scale: none to 1

Air Drop:

- Boss damage scale: none to 0.5

Kudzu Bomb:

- Boss damage scale: none to 0.5

Stone Form:

- Boss damage scale: none to 0.5

Watcher's Covenant:

- Boss damage scale: none to 0.5

Update page: https://sigilmods.app/patches/2025-01-28-5481

## 27 January 2025, build 5477 (buffed)

Kudzu Bomb drops its boss damage percent from 50 to null, improving its value against objectives.

Kudzu Bomb:

- Boss damage percent: 50 to removed

Update page: https://sigilmods.app/patches/2025-01-27-5477

## 19 January 2025, build 5474 (changed)

Shared with most heroes:

- Bullet damage per boon: 0.34 to 0.306
- Bullet damage: 5.2 to 4.68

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

Heavy melee 116 to 99, light melee 63 to 54 and max health 550 to 525 weaken her melee-focused kit across the board.

Base stats:

- Heavy melee damage: 116 to 99
- Light melee damage: 63 to 54
- Max health: 550 to 525
- Melee damage per boon: 2.6714 to 2.27

Weapon:

- Ability properties: Melee damage taken scale: Stats usage flags: none to ConditionallyApplied
- Ability properties: Melee damage taken scale: Usage flags: APUsageFlag_ModifierConditional to removed

Air Drop:

- Ability properties: Air drop bullet shield: Stats usage flags: none to ConditionallyApplied
- Ability properties: Air drop bullet shield: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Ally outgoing damage percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Ally outgoing damage percent: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Bullet armor reduction: Stats usage flags: none to ConditionallyApplied
- Ability properties: Bullet armor reduction: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Flying bullet resist: Stats usage flags: none to ConditionallyApplied
- Ability properties: Flying bullet resist: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Slow percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Slow percent: Usage flags: APUsageFlag_ModifierConditional to removed
- Behaviour flag: deactivate crouch toggle on cast: off to on
- Boost end vertical speed: none to 50
- Boost time: 1 to removed
- Explode Damage: 150 to 125
- Flying modifier: Enabled state mask: MODIFIER_STATE_AIM_FORWARD_WITH_PITCH | MODIFIER_STATE_DASH_DISABLED | MODIFIER_STATE_SPRINTING | MODIFIER_STATE_MANTLE_DISABLED | MODIFIER_STATE_SLIDING_DIS... to MODIFIER_STATE_SPRINTING | MODIFIER_STATE_DASH_DISABLED | MODIFIER_STATE_SHOOTING_DISABLED | MODIFIER_STATE_JUMP_DISABLED | MODIFIER_STATE_DUCKING_DISABLED |...

Kudzu Bomb:

- Ability properties: Slow percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Slow percent: Usage flags: APUsageFlag_ModifierConditional to removed

Stone Form:

- Behaviour flag: deactivate crouch toggle on cast: off to on

Watcher's Covenant:

- Ability properties: Bonus fire rate: Stats usage flags: none to ConditionallyApplied
- Ability properties: Bonus fire rate: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Bullet lifesteal percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Bullet lifesteal percent: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Move speed bonus: Stats usage flags: none to ConditionallyApplied
- Ability properties: Move speed bonus: Usage flags: APUsageFlag_ModifierConditional to removed

Shared with most heroes:

- Sprint speed: 0m/s to 0.5m/s

Update page: https://sigilmods.app/patches/2024-12-14-5433

## 26 November 2024, build 5402 (adjusted)

Melee back dash dodge distance set from none to 55 and side dash from none to 50. Slightly more reliable dodging, no other change.

Weapon:

- Back dash dodge dist: none to 55
- Side dash dodge dist: none to 50

Update page: https://sigilmods.app/patches/2024-11-26-5402

## 21 November 2024, build 5375 (nerfed)

Air Drop cooldown 85s to 90s, bullet damage per boon 0.36 to 0.34, and Stone Form heal 10% to 8% are all lower.

Base stats:

- Boon count per boon: none to 1
- Bullet damage per boon: 0.36 to 0.34

Weapon:

- Bullet damage: 5 to 5.2
- Falloff start range: 866 to 787
- Weapon info: Bullets to fully claim orb: none to 4

Air Drop:

- Ability properties: Air drop bullet shield: Provided property type: none to MODIFIER_VALUE_BULLET_SHIELD_HEALTH_MAX
- Ability properties: Air drop bullet shield: Usage flags: none to APUsageFlag_ModifierConditional
- Cooldown: 85s to 90s
- Crouch launch reduction: none to 0.6
- Dropped buff modifier: Auto register modifier value from ability property name: none to AirDropBulletShield
- Dropped buff modifier: Class: modifier_airlift_landbuff to modifier_temp_bullet_shield
- Duration: 17s to 16s
- Max pitch down: none to 89
- Min fly height: 120 to 80

Stone Form:

- Collide radius: 80 to 120
- Max Health Heal: 10% to 8%
- Max Health Heal (upgrade 3): 20% to 16%

Watcher's Covenant:

- Bullet Lifesteal: 15% to 12%

Update page: https://sigilmods.app/patches/2024-11-21-5375

## 15 November 2024, build 5363 (adjusted)

Stone Form:

- Behaviour flag: interrupt melee on cast: off to on

Update page: https://sigilmods.app/patches/2024-11-15-5363

## 7 November 2024, build 5339 (buffed)

Watcher's Covenant lifesteal scaling 0.18 to 0.3 and fire rate scaling 0.2 to 0.3 make her sustained damage better late game.

Watcher's Covenant:

- Bullet Lifesteal spirit scaling: 0.18 to 0.3
- Fire Rate spirit scaling: 0.2 to 0.3

Update page: https://sigilmods.app/patches/2024-11-07-5339

## 24 October 2024, build 5297 (nerfed)

Air Drop slow 35% to 30% and bullet damage per boon 0.3929 to 0.36 outweigh the base bullet damage gain of 4.5 to 5.

Base stats:

- Bullet damage per boon: 0.3929 to 0.36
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

- Bullet damage: 4.5 to 5

Air Drop:

- Movement Slow: 35% to 30%
- Uses flight controls: none to yes

Watcher's Covenant:

- Tether modifier: Status effect priority: none to 50

Update page: https://sigilmods.app/patches/2024-10-24-5297

## 10 October 2024, build 5247 (adjusted)

Air Drop min fly height 240 to 120 and move collide speed up 57%. Mostly untagged changes, reads as a tuning pass on the drop.

Base stats:

- Headshot damage bonus: none to 1x

Air Drop:

- Behaviour flag: require ability button to cancel: off to on
- Min fly height: 240 to 120
- Move collide speed: 275.591 to 433.071

Shared with most heroes:

- Move speed: 7m/s to 7.3m/s

Update page: https://sigilmods.app/patches/2024-10-10-5247

## 2 October 2024, build 5234 (nerfed)

Kudzu Bomb DPS drops from 60 to 50 on upgrade 3 and spirit scaling falls from 0.7 to 0.6, cutting its main damage source.

Kudzu Bomb:

- DPS spirit scaling: 0.7 to 0.6
- DPS (upgrade 3): 60 to 50

Update page: https://sigilmods.app/patches/2024-10-02-5234

## 30 September 2024, build 5231 (nerfed)

Kudzu Bomb height cut from 3 to 2 gives a flatter arc, so it clears less cover and loses some of its lob utility.

Kudzu Bomb:

- Height: 3 to 2

Update page: https://sigilmods.app/patches/2024-09-30-5231

## 29 September 2024, build 5224 (buffed)

Stone Form:

- Behaviour flag: castable while busy: off to on
- Behaviour flag: channelled: on to off
- Targeting cone angle: 45 to removed

Update page: https://sigilmods.app/patches/2024-09-29-5224

## 26 September 2024, build 5201 (buffed)

Kudzu Bomb DPS spirit scaling rises 0.6 to 0.7 (+17%), and the upgrade 3 radius gain adds a bit more area on the bomb.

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

Air Drop:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVIOR_ALLOW_SELF_CAST | CITADEL_ABILITY_BEHAVIOR_MOVEMENT to removed
- Behaviour flag: allow self cast: off to on
- Behaviour flag: can set quick cast: off to on
- Behaviour flag: displays damage impact: off to on
- Behaviour flag: movement: off to on
- Behaviour flag: use instant cast unit target ui: off to on

Kudzu Bomb:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_PROJECTILE | CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVIOR_PROJECTILE_FIRED_AS_BULLET to removed
- Ability upgrades 3: Property upgrades: radius: none to bonus 2m, property name Radius
- Behaviour flag: can set quick cast: off to on
- Behaviour flag: displays damage impact: off to on
- Behaviour flag: projectile: off to on
- Behaviour flag: projectile fired as bullet: off to on
- DPS spirit scaling: 0.6 to 0.7
- Radius (upgrade 3): none to 2m

Stone Form:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_CHANNELLED | CITADEL_ABILITY_BEHAVIOR_CASTABLE_WHILE_BUSY to removed
- Ability target types: none to CITADEL_UNIT_TARGET_ALL_ENEMY
- Behaviour flag: channelled: off to on
- Collide radius: none to 80
- New modifier: charge drag enemy (drag modifier)

Watcher's Covenant:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT to removed
- Behaviour flag: displays damage impact: off to on

Shared with most heroes:

- Bullet damage per boon: 0.5 to 0.3929
- Melee damage per boon: 3.4 to 2.6714

Update page: https://sigilmods.app/patches/2024-09-26-5201

## 12 September 2024, build 5136 (nerfed)

Air Drop cooldown 80s to 85s and debuff 4.5s to 4s. Kudzu Bomb 30s to 32s and Stone Form 40s to 42s also rise.

Weapon:

- Cancel ability key: none to +in_cancel_ability
- Cancel ability key: none to +in_cancel_ability

Air Drop:

- Cooldown: 80s to 85s
- Debuff Duration: 4.5s to 4s
- Flying modifier: Enabled state mask: MODIFIER_STATE_AIM_FORWARD_WITH_PITCH | MODIFIER_STATE_CHARGING | MODIFIER_STATE_DASH_DISABLED | MODIFIER_STATE_DAMAGE_MOVEMENT_PENALTY_IMMUNE | MODIFIER_STA... to MODIFIER_STATE_AIM_FORWARD_WITH_PITCH | MODIFIER_STATE_DASH_DISABLED | MODIFIER_STATE_SPRINTING | MODIFIER_STATE_MANTLE_DISABLED | MODIFIER_STATE_SLIDING_DIS...
- Move collide speed: none to 275.591

Kudzu Bomb:

- Cooldown: 30s to 32s

Stone Form:

- Cooldown: 40s to 42s
- Cooldown (upgrade 1): -20s to -19s

Watcher's Covenant:

- Cooldown: 35s to 37s

Update page: https://sigilmods.app/patches/2024-09-12-5136

## 2 September 2024, build 5119 (adjusted)

Air Drop:

- Flying modifier: Enabled state mask: MODIFIER_STATE_AIM_FORWARD_WITH_PITCH | MODIFIER_STATE_CHARGING | MODIFIER_STATE_SLOW_IMMUNE | MODIFIER_STATE_DASH_DISABLED | MODIFIER_STATE_DAMAGE_MOVEMENT_... to MODIFIER_STATE_AIM_FORWARD_WITH_PITCH | MODIFIER_STATE_CHARGING | MODIFIER_STATE_DASH_DISABLED | MODIFIER_STATE_DAMAGE_MOVEMENT_PENALTY_IMMUNE | MODIFIER_STA...

Update page: https://sigilmods.app/patches/2024-09-02-5119

## 1 September 2024, build 5118 (buffed)

Air Drop cast delay drops from 2s to 1.3s. Faster activation makes her airborne repositioning harder to punish and more reliable.

Air Drop:

- Cast Delay: 2s to 1.3s

Update page: https://sigilmods.app/patches/2024-09-01-5118

## 29 August 2024, build 5100 (nerfed)

Base stats:

- Bound abilities: E slot ability climb rope: none to citadel_ability_climb_rope
- Bullet damage per boon: 0.55 to 0.5
- Health per boon: 41 to 35
- Level info: 38 values changed

Air Drop:

- Ally outgoing damage percent: none to -50
- Cast Delay: 1s to 2s
- Grab modifier: Auto register modifier value from ability property name: AllyOutgoingDamagePercent
- Grab modifier: Enabled state mask: MODIFIER_STATE_SHOOTING_DISABLED | MODIFIER_STATE_MELEE_DISABLED | MODIFIER_STATE_SILENCED to MODIFIER_STATE_SHOOTING_DISABLED | MODIFIER_STATE_MELEE_DISABLED
- Target air speed fast: 787.402 to 708.661
- Track amount: none to 150

Watcher's Covenant:

- Move Speed (upgrade 2): 3 to 2

Update page: https://sigilmods.app/patches/2024-08-29-5100

## 22 August 2024, build 5090 (buffed)

Air Drop:

- Grab modifier: Enabled state mask: MODIFIER_STATE_SHOOTING_DISABLED to MODIFIER_STATE_SHOOTING_DISABLED | MODIFIER_STATE_MELEE_DISABLED | MODIFIER_STATE_SILENCED

Update page: https://sigilmods.app/patches/2024-08-22-5090

## 17 August 2024, build 5085 (adjusted)

Air Drop:

- Flying modifier: Enabled state mask: MODIFIER_STATE_AIM_FORWARD_WITH_PITCH | MODIFIER_STATE_CHARGING | MODIFIER_STATE_SLOW_IMMUNE | MODIFIER_STATE_DASH_DISABLED | MODIFIER_STATE_DAMAGE_MOVEMENT_... to MODIFIER_STATE_AIM_FORWARD_WITH_PITCH | MODIFIER_STATE_CHARGING | MODIFIER_STATE_SLOW_IMMUNE | MODIFIER_STATE_DASH_DISABLED | MODIFIER_STATE_DAMAGE_MOVEMENT_...

Update page: https://sigilmods.app/patches/2024-08-17-5085

## 16 August 2024, build 5075 (adjusted)

Air Drop:

- Ability upgrades 2: Property upgrades: on land damage radius: none to bonus 5m, property name OnLandDamageRadius
- Ability upgrades 3: Property upgrades: debuff duration: bonus 2, property name DebuffDuration to removed
- Ability upgrades 3: Property upgrades: on land damage radius: bonus 12m, property name OnLandDamageRadius to removed
- Ability upgrades 3: Property upgrades: silence duration: none to bonus 4.5, property name SilenceDuration
- Ao e modifier: M modifier provided by aura: Silence modifier: Auto register modifier value from ability property name: SlowPercent to removed
- Cooldown: 70s to 80s
- Debuff Duration: 3s to 4.5s
- Duration: 20s to 17s
- New modifier: airlift slow (ao e modifier: m modifier provided by aura: slow modifier)
- Landing Radius (upgrade 2): none to 5m
- Debuff Duration (upgrade 3): 2s to removed
- Landing Radius (upgrade 3): 12m to removed
- Silence Duration (upgrade 3): none to 4.5

Update page: https://sigilmods.app/patches/2024-08-16-5075

## 15 August 2024, build 5059 (nerfed)

Base stats:

- Ability duration scale: none to 1
- Ability range scale: none to 1
- Wip abilities: E slot signature 4: citadel_ability_tengu_airlift to removed

Air Drop:

- Ability activation: CITADEL_ABILITY_ACTIVATION_INSTANT_CAST to CITADEL_ABILITY_ACTIVATION_PRESS
- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVIOR_USE_INSTANT_CAST_UNIT_TARGET_UI to CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVIOR_ALLOW_SELF_CAST | CITADEL_ABILITY_BEHAVIOR_MOVEMENT
- Ability target types: CITADEL_UNIT_TARGET_HERO_FRIENDLY | CITADEL_UNIT_TARGET_TROOPER_FRIENDLY to CITADEL_UNIT_TARGET_HERO_FRIENDLY
- Ability upgrades 1: Property upgrades: ability duration: bonus 4, property name AbilityDuration to removed
- Ability upgrades 1: Property upgrades: buff duration: bonus 3, property name BuffDuration to removed
- Ability upgrades 1: Property upgrades: bullet armor reduction: none to bonus -20, property name BulletArmorReduction
- Ability upgrades 1: Property upgrades: bullet armor reduction duration: none to bonus 12, property name BulletArmorReductionDuration
- Ability upgrades 2: Property upgrades: ability cooldown: bonus -30, property name AbilityCooldown to removed
- Ability upgrades 2: Property upgrades: air drop bullet shield: none to bonus 300, property name AirDropBulletShield
- Angle pitch bias: none to 15
- Bomb drop release offset: none to 0
- Bomb release pitch: none to 10
- Bomb release speed: none to 1200
- Cancel ability key: +in_mantle to +in_cancel_ability
- Grab modifier: Auto register modifier value from ability property name: none to FlyingBulletResist
- Hold bomb offset x: none to 60
- Hold bomb offset y: none to 30
- Hold bomb offset z: none to -20
- Min fly height: 320 to 240
- New ability
- New modifier: airlift explode aura (ao e modifier)
- New modifier: airlift landbuff (dropped buff modifier)
- Removed modifier: airlift explode aura (exploding ally modifier: aoe modifier)
- Removed modifier: buff modifier
- Targeting cone angle: 90 to 60
- Weapon info: Bullet radius vs world: none to 1.5
- Weapon info: Bullet speed curve: Domain maxs 2: 10000 to 1000
- Weapon info: Bullet speed curve: M spline 1: Y: 10000 to 1000
- Weapon info: Bullet speed curve: M spline 2: Y: 10000 to 1000

Falling Grace:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVIOR_CHANNELLED to CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVIOR_CHANNELLED | CITADEL_ABILITY_BEHAVIOR_MOVEMENT
- Ability removed
- Cancel ability key: +in_mantle to +in_cancel_ability

Kudzu Bomb:

- Cancel ability key: +in_mantle to +in_cancel_ability

Stone Form:

- Cancel ability key: +in_mantle to +in_cancel_ability
- Stun Duration (upgrade 2): 0.75s to 0.5s

Watcher's Covenant:

- Cancel ability key: +in_mantle to +in_cancel_ability
- Interrupted by: silence movement abilites: on to off
- Fire Rate (upgrade 1): 15% to 10%

Update page: https://sigilmods.app/patches/2024-08-15-5059

All updates: https://sigilmods.app/patches

---

Sigil is a fan project and is not affiliated with Valve. Deadlock, its game data and names are Valve's; values here are read from the game files as published.
