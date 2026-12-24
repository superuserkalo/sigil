# Rem changes in every Deadlock patch

> Every Deadlock update that changed Rem, newest first: 38 updates since 22 Jan 2026, each value old to new from the game files. Buffed in 10, nerfed in 2. Latest: 24 Dec 2026.

38 Deadlock updates changed Rem between 22 January 2026 and 24 December 2026, read from the game files. The latest, build 6956, adjusted Rem.

## 24 December 2026, build 6956 (adjusted)

Tag Along:

- Projectile infos: Primary: Behaviors: none to PBF_TouchAllEntitiesEachTick

Update page: https://sigilmods.app/patches/2026-12-24-6956

## 29 November 2026, build 6889 (buffed)

Weapon:

- Bullet damage: 16 to 16.64

Shared with most heroes:

- Max health: 625 to 650

Update page: https://sigilmods.app/patches/2026-11-29-6889

## 26 November 2026, build 6871 (changed)

Shared with most heroes:

- Bullet damage per boon: 0.34 to 0.357
- Health per boon: 28 to 30
- Max health: 680 to 625

Update page: https://sigilmods.app/patches/2026-11-26-6871

## 30 October 2026, build 6826 (adjusted)

Base stats:

- Hero type: ECitadelHeroType_Mystic to ECitadelHeroType_Healer

Melee:

- Ability target types: CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_TROPHY_ENEMY to CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_PICKUP_ENEMY

Lil Helpers:

- Ability target types: CITADEL_UNIT_TARGET_TROOPER_FRIENDLY | CITADEL_UNIT_TARGET_HERO_FRIENDLY | CITADEL_UNIT_TARGET_MINION_FRIENDLY | CITADEL_UNIT_TARGET_NEUTRAL | CITADEL_UNIT_T... to CITADEL_UNIT_TARGET_TROOPER_FRIENDLY | CITADEL_UNIT_TARGET_HERO_FRIENDLY | CITADEL_UNIT_TARGET_MINION_FRIENDLY | CITADEL_UNIT_TARGET_NEUTRAL | CITADEL_UNIT_T...

Update page: https://sigilmods.app/patches/2026-10-30-6826

## 20 October 2026, build 6801 (adjusted)

Lil Helpers' infest modifier gains an extendable flag and Tag Along shows four values added. Projectile data is restructured.

Weapon:

- M projectile info: block of 9 values to removed
- Projectile infos: none to block of 1 value

Lil Helpers:

- Infest modifier: Duration extendible: none to yes
- M projectile info: block of 12 values to removed
- Projectile infos: none to block of 1 value

Naptime:

- M projectile info: block of 13 values to removed
- Projectile infos: none to block of 1 value

Pillow Toss:

- M projectile info: block of 10 values to removed
- Projectile infos: none to block of 1 value

Tag Along:

- Attach heal modifier: Duration extendible: none to yes
- Hop off buff modifier: Duration extendible: none to yes
- Hop out lockout modifier: Duration reducible: none to no
- M projectile info: block of 10 values to removed
- Projectile infos: none to block of 1 value

Update page: https://sigilmods.app/patches/2026-10-20-6801

## 16 October 2026, build 6790 (adjusted)

Adds an infest owner watcher modifier to Lil Helpers with no listed numbers. Its effect on the familiars is unclear from the data.

Lil Helpers:

- New modifier: familiar infest owner watcher (infest owner watcher modifier)

Update page: https://sigilmods.app/patches/2026-10-16-6790

## 2 October 2026, build 6736 (adjusted)

Hero type set to Mystic where it was previously unset. This can affect item and build interactions, with no direct stat change.

Base stats:

- Hero type: none to ECitadelHeroType_Mystic

Update page: https://sigilmods.app/patches/2026-10-02-6736

## 29 September 2026, build 6711 (adjusted)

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

Lil Helpers:

- Targetting los check: ELOSCheck_Bounds_IgnoreObscureBlockers to Bounds_IgnoreObscureBlockers
- Weapon info: block of 11 values to removed
- Weapon infos: none to block of 1 value

Naptime:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Pillow Toss:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Tag Along:

- Ag2 cast failed action: none to attach_casting_fail
- Targetting los check: ELOSCheck_Bounds_IgnoreObscureBlockers to Bounds_IgnoreObscureBlockers
- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Update page: https://sigilmods.app/patches/2026-09-29-6711

## 16 September 2026, build 6694 (adjusted)

Only a multi-helper bug fix and a target UI change for instant cast; no direct balance effect.

Lil Helpers:

- Behaviour flag: use instant cast unit target ui: off to on

Naptime:

- Move/Dash Slow: 25% to 20%

Pillow Toss:

- Fading Move Speed: 45% to 36%

Update page: https://sigilmods.app/patches/2026-09-16-6694

## 28 July 2026, build 6642 (buffed)

Dash duration rises from 0.68s to 0.72s, a small mobility gain.

Base stats:

- Air dash duration: 0.49s to 0.51s
- Dash duration: 0.68s to 0.72s

Update page: https://sigilmods.app/patches/2026-07-28-6642

## 30 June 2026, build 6601 (nerfed)

Base stats:

- Health per boon: 29 to 28
- Level info: 38 values changed

Lil Helpers:

- Ability upgrades 1: Property upgrades: bonus move speed: none to bonus 1.5m, property name BonusMoveSpeed
- Ability upgrades 2: Property upgrades: bonus move speed: bonus 1.5m, property name BonusMoveSpeed to removed
- Ability upgrades 2: Property upgrades: helper count: none to bonus 1, property name HelperCount
- Ability upgrades 2: Property upgrades: infest damage taken percent: none to bonus 15, property name InfestDamageTakenPercent
- Ability upgrades 2: Property upgrades: tech armor gain: bonus 8, property name TechArmorGain to removed
- Ability upgrades 3: Property upgrades: infest damage taken percent: bonus 20, property name InfestDamageTakenPercent to removed
- Ability upgrades 3: Property upgrades: tech armor gain: none to bonus 15, property name TechArmorGain
- Tech armor gain: 15% to 12%
- Move Speed (upgrade 1): none to 1.5m
- Helper count (upgrade 2): none to 1
- Infest damage taken percent (upgrade 2): none to 15%
- Move Speed (upgrade 2): 1.5m to removed
- Tech armor gain (upgrade 2): 8% to removed
- Helper count (upgrade 3): 2 to 1
- Infest damage taken percent (upgrade 3): 20% to removed
- Tech armor gain (upgrade 3): none to 15%

Naptime:

- Cooldown: 175s to 200s
- Cooldown (upgrade 3): -65s to -55s

Tag Along:

- Health Restored spirit scaling: 0.66 to 0.4
- Missing Health Burst spirit scaling (upgrade 3): 0.02 to 0.016

Update page: https://sigilmods.app/patches/2026-06-30-6601

## 3 June 2026, build 6541 (adjusted)

Base stats:

- Purchase bonuses: E item slot type weapon mod 1: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 2: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 3: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 4: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 5: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE

Lil Helpers:

- Ability properties: Tech armor gain: Provided property type: MODIFIER_VALUE_TECH_ARMOR_DAMAGE_RESIST to MODIFIER_VALUE_TECH_RESIST
- Removed block: infestbuilding (infest building modifier)

Update page: https://sigilmods.app/patches/2026-06-03-6541

## 22 May 2026, build 6518 (adjusted)

Pillow Toss:

- State after cast: busy with action: off to on
- State before cast: busy with action: off to on

Update page: https://sigilmods.app/patches/2026-05-22-6518

## 22 May 2026, build 6514 (buffed)

Base stats:

- Allowed in tunnels: none to yes
- Map mod cost bonuses: 60 values changed

Lil Helpers:

- Ability properties: Infest heal: M subclass scale function: Scaling stats: ETechPower, EHealingOutput to removed
- Targetting los check: none to ELOSCheck_Bounds_IgnoreObscureBlockers

Naptime:

- Damage resist pct while channeling: 0% to 30%

Pillow Toss:

- State after cast: busy with action: on to off
- State after cast: in ability allow zoom: off to on
- State before cast: busy with action: on to off
- State before cast: in ability allow zoom: off to on
- Damage (upgrade 3): 90 to 100

Tag Along:

- Ability properties: Healing per second: M subclass scale function: Scaling stats: ETechPower, EHealingOutput to removed
- Ability properties: Missing health burst pct: M subclass scale function: Scaling stats: ETechPower, EHealingOutput to removed
- Ability upgrades 3: Property upgrades: healing per second: none to scale stat filter ETechPower, upgrade type EAddToScale, bonus 0.34, property name HealingPerSecond
- Ability upgrades 3: Property upgrades: missing health burst pct: none to scale stat filter ETechPower, upgrade type EAddToScale, bonus 0.02, property name MissingHealthBurstPct
- Health Restored: 28 to 42
- Health Restored spirit scaling: 0.44 to 0.66
- Hop out lockout duration: 1 to 0.3
- Moving to attach projectile speed curve: Domain maxs 2: 1300 to 2000
- Moving to attach projectile speed curve: M spline 1: Slope incoming: 34293.6016 to 52773.6
- Moving to attach projectile speed curve: M spline 1: Slope outgoing: 34293.6016 to 52773.6
- Moving to attach projectile speed curve: M spline 2: Slope incoming: 649.5 to 999.5
- Moving to attach projectile speed curve: M spline 2: Slope outgoing: 649.5 to 999.5
- Moving to attach projectile speed curve: M spline 2: Y: 1159.9246 to 1784.4413
- Moving to attach projectile speed curve: M spline 3: Slope incoming: 73.2935 to 112.7896
- Moving to attach projectile speed curve: M spline 3: Slope outgoing: 73.2935 to 112.7896
- Moving to attach projectile speed curve: M spline 3: Y: 1300 to 2000
- New modifier: launchtoss (launch toss modifier)
- Regen Duration: 3s to 2s
- Targetting los check: none to ELOSCheck_Bounds_IgnoreObscureBlockers
- Triggered detach force: 700 to 800
- Triggered detach force up: 110 to 130
- Barrier Effectiveness (upgrade 2): 25% to 35%
- Bonus item duration percent (upgrade 2): 25% to 35%
- Bonus item range percent (upgrade 2): 25 to 35
- Health Restored spirit scaling (upgrade 3): none to 0.34
- Missing Health Burst spirit scaling (upgrade 3): none to 0.02

Shared with most heroes:

- Health per boon: 32 to 29
- Max health: 690 to 680

Update page: https://sigilmods.app/patches/2026-05-22-6514

## 1 May 2026, build 6483 (buffed)

Naptime's upgrade 2 sleep goes from 0.5s to 0.75s, a 50% longer lockdown that makes the ability land more often in fights.

Naptime:

- Sleep Duration (upgrade 2): 0.5s to 0.75s

Update page: https://sigilmods.app/patches/2026-05-01-6483

## 30 April 2026, build 6468 (adjusted)

Pillow Toss recharge falls from 10s to 9s, but Naptime now disables items while channeling, which makes it riskier to use.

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

Naptime:

- State while channeling: items disabled: off to on

Shared with most heroes:

- Health per boon: 39 to 32

Update page: https://sigilmods.app/patches/2026-04-30-6468

## 10 April 2026, build 6444 (buffed)

Naptime radius 17m to 19m makes the ability easier to land.

Lil Helpers:

- Behaviour flag: dont interrupt slide on cast: off to on

Naptime:

- Radius: 17m to 19m

Pillow Toss:

- Behaviour flag: dont interrupt slide on cast: off to on

Update page: https://sigilmods.app/patches/2026-04-10-6444

## 8 April 2026, build 6436 (adjusted)

Tag Along:

- Behaviour flag: can cancel during cast delay: on to off

Update page: https://sigilmods.app/patches/2026-04-08-6436

## 25 March 2026, build 6413 (buffed)

Naptime's upgrade 3 now makes him unstoppable while channeling, a new gain that protects his key ability from interruption.

Naptime:

- Ability upgrades 3: Property upgrades: unstoppable while channeling: none to bonus 1, property name UnstoppableWhileChanneling
- Unstoppable while channeling (upgrade 3): none to 1

Update page: https://sigilmods.app/patches/2026-03-25-6413

## 21 March 2026, build 6403 (buffed)

Health per boon 35 to 39 is the only hero-specific change. Small survivability gain.

Base stats:

- Health per boon: 35 to 39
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

- Health per boon: 29 to 35
- Max health: 650 to 690

Update page: https://sigilmods.app/patches/2026-03-10-6384

## 6 March 2026, build 6359 (adjusted)

Lil Helpers:

- Infest heal interval: 3s to 2s
- Trooper Heal: 10 to 8
- Trooper Heal spirit scaling: 0.125 to 0.14

Naptime:

- Ability upgrades 2: Property upgrades: damage resist pct while channeling: bonus 30, property name DamageResistPctWhileChanneling to removed
- Ability upgrades 2: Property upgrades: radius: none to bonus 3m, property name Radius
- Ability upgrades 2: Property upgrades: sleep duration: none to bonus 0.5, property name SleepDuration
- Ability upgrades 2: Property upgrades: unstoppable while channeling: bonus 1, property name UnstoppableWhileChanneling to removed
- Ability upgrades 3: Property upgrades: damage resist pct while channeling: none to bonus 50, property name DamageResistPctWhileChanneling
- Radius: 20m to 17m
- Sleep Duration: 4.25s to 4s
- Damage resist pct while channeling (upgrade 2): 30% to removed
- Radius (upgrade 2): none to 3m
- Sleep Duration (upgrade 2): none to 0.5s
- Unstoppable while channeling (upgrade 2): 1 to removed
- Damage resist pct while channeling (upgrade 3): none to 50%

Update page: https://sigilmods.app/patches/2026-03-06-6359

## 19 February 2026, build 6329 (adjusted)

Item draft weight block cleared to null. No stat value changed, so combat numbers are the same.

Base stats:

- Item draft weights: block of 176 values to removed

Update page: https://sigilmods.app/patches/2026-02-19-6329

## 16 February 2026, build 6316 (adjusted)

Base stats:

- Added time: 1768852800 to removed

Update page: https://sigilmods.app/patches/2026-02-16-6316

## 12 February 2026, build 6290 (buffed)

Base stats:

- Light melee damage: 50 to 58

Lil Helpers:

- Infest damage taken percent: 35% to 30%
- Trooper Heal: 14 to 10
- Trooper Heal spirit scaling: 0.1 to 0.125
- Infest damage taken percent (upgrade 3): 15% to 20%

Naptime:

- Cooldown (upgrade 3): -55s to -65s

Pillow Toss:

- Ability upgrades 2: Property upgrades: radius: none to bonus 2m, property name Radius
- Ability upgrades 3: Property upgrades: ability charges: none to bonus 1, property name AbilityCharges
- Ability upgrades 3: Property upgrades: radius: bonus 2m, property name Radius to removed
- Radius (upgrade 2): none to 2m
- Charges (upgrade 3): none to 1
- Radius (upgrade 3): 2m to removed

Update page: https://sigilmods.app/patches/2026-02-12-6290

## 11 February 2026, build 6281 (adjusted)

Naptime:

- Removed modifier: revealedaura (reveal aura modifier)

Update page: https://sigilmods.app/patches/2026-02-11-6281

## 5 February 2026, build 6245 (adjusted)

Base stats:

- Item draft weights: Upgrade mystic reverb: none to 1
- Item draft weights: Upgrade tech bleed: 1 to removed

Update page: https://sigilmods.app/patches/2026-02-05-6245

## 4 February 2026, build 6236 (adjusted)

Base stats:

- Item draft weights: Upgrade lifestrike gauntlets: 2.2 to 1.8

Update page: https://sigilmods.app/patches/2026-02-04-6236

## 3 February 2026, build 6229 (adjusted)

Tag Along:

- Ability properties: Missing health burst pct: M subclass scale function: Class: scale_function_single_stat to scale_function_multi_stats
- Ability properties: Missing health burst pct: M subclass scale function: Scaling stats: none to ETechPower, EHealingOutput
- New block: health regen duration scale function (ability properties: health regen duration: m subclass scale function)

Update page: https://sigilmods.app/patches/2026-02-03-6229

## 2 February 2026, build 6228 (buffed)

Pet speed, Naptime cooldown, Pillow Toss reduction and Tag Along all rise together, so most of his kit gets stronger at once.

Lil Helpers:

- Move Speed (upgrade 2): 1m to 1.5m

Naptime:

- Cooldown (upgrade 3): -40s to -55s

Pillow Toss:

- CD reduce on pillow hit: 4s to 5s

Tag Along:

- Barrier Effectiveness (upgrade 2): 20% to 25%
- Bonus item duration percent (upgrade 2): 20% to 25%
- Bonus item range percent (upgrade 2): 20 to 25

Update page: https://sigilmods.app/patches/2026-02-02-6228

## 2 February 2026, build 6224 (adjusted)

Base stats:

- Item draft weights: Upgrade ability refresher: 1 to 2.4
- Item draft weights: Upgrade acolytes glove: 2.2 to 1.8
- Item draft weights: Upgrade boxing glove: 2.2 to 1.8
- Item draft weights: Upgrade clip size: 2.4 to 1
- Item draft weights: Upgrade crushing fists: 2.2 to 1.8
- Item draft weights: Upgrade escalating exposure: 1 to 2.4
- Item draft weights: Upgrade magic vulnerability: 1 to 2.4
- Item draft weights: Upgrade melee charge: 2.2 to 1.8
- Item draft weights: Upgrade rechargingbullets: 2.4 to 1
- Item draft weights: Upgrade spirit burn: 1 to 2.4
- Item draft weights: Upgrade titan round: 2.4 to 1
- Item draft weights: Upgrade veil walker: 2.4 to 1

Update page: https://sigilmods.app/patches/2026-02-02-6224

## 30 January 2026, build 6211 (nerfed)

Pillow Toss's upgrade 2 fire rate falls from 40% to 35%, a small cut to his gun output.

Pillow Toss:

- Fire Rate (upgrade 2): 40% to 35%

Update page: https://sigilmods.app/patches/2026-01-30-6211

## 29 January 2026, build 6201 (adjusted)

Lil Helpers:

- New modifier: infestwaiting (infest waiting modifier)

Update page: https://sigilmods.app/patches/2026-01-29-6201

## 29 January 2026, build 6198 (adjusted)

Lil Helpers gains a sub-cast UI class and Tag Along dependencies are unchanged. Cosmetic and internal, no balance effect.

Base stats:

- Item draft weights: Upgrade endurance: 2.4 to 0.4

Lil Helpers:

- Sub cast uicss class: none to subcast_familiar

Tag Along:

- Dependent abilities: Ability familiar clonesingle
- Dependent abilities: Ability familiar clonesingle trigger

Update page: https://sigilmods.app/patches/2026-01-29-6198

## 26 January 2026, build 6175 (adjusted)

Lil Helpers:

- Behaviour flag: can set quick cast: off to on

Update page: https://sigilmods.app/patches/2026-01-26-6175

## 26 January 2026, build 6169 (buffed)

Sprint speed rises 1.6 to 4 (+150%), a huge mobility gain. Melee resist -5 and health per boon 30 to 29 are small offsets.

Base stats:

- Dash duration: 0.7s to 0.68s
- Health per boon: 30 to 29
- Item draft weights: Upgrade ability power shard: 1 to 2.4
- Item draft weights: Upgrade absorbing armor: 1 to 2.4
- Item draft weights: Upgrade aoe root: 1 to 2.4
- Item draft weights: Upgrade health stealing magic: 1 to 2.4
- Item draft weights: Upgrade magic storm: 1 to 2.4
- Item draft weights: Upgrade rechargingbullets: 1 to 2.4
- Item draft weights: Upgrade rupture: 1 to 2.4
- Item draft weights: Upgrade ultimate burst: 1 to 2.4
- Melee resist: none to -5
- Prerelease only: yes to no
- Sprint speed: 1.6m/s to 4m/s

Weapon:

- New ability

Melee:

- New ability

Lil Helpers:

- New ability

Naptime:

- New ability

Pillow Toss:

- New ability

Tag Along:

- New ability

Update page: https://sigilmods.app/patches/2026-01-26-6169

## 22 January 2026, build 6127 (added)

- New hero

Update page: https://sigilmods.app/patches/2026-01-22-6127

All updates: https://sigilmods.app/patches

---

Sigil is a fan project and is not affiliated with Valve. Deadlock, its game data and names are Valve's; values here are read from the game files as published.
