# Billy changes in every Deadlock patch

> Every Deadlock update that changed Billy, newest first: 46 updates since 18 Aug 2025, each value old to new from the game files. Buffed in 8, nerfed in 12. Latest: 29 Nov 2026.

46 Deadlock updates changed Billy between 18 August 2025 and 29 November 2026, read from the game files. The latest, build 6889, buffed Billy.

## 29 November 2026, build 6889 (buffed)

Weapon:

- Bullet damage: 6.3 to 6.55

Shared with most heroes:

- Max health: 750 to 775

Update page: https://sigilmods.app/patches/2026-11-29-6889

## 26 November 2026, build 6871 (changed)

Shared with most heroes:

- Bullet damage per boon: 0.127 to 0.133
- Health per boon: 53 to 55
- Max health: 820 to 750

Update page: https://sigilmods.app/patches/2026-11-26-6871

## 30 October 2026, build 6826 (buffed)

Blasted cooldown falls from 27s to 25s and Rising Ram T3 rises to +15% max health for 20s from 10% for 16s.

Melee:

- Ability target types: CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_TROPHY_ENEMY to CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_PICKUP_ENEMY

Blasted:

- Cooldown: 27s to 25s

Rising Ram:

- Max health buff duration (upgrade 3): 16s to 20s
- Max health buff pct (upgrade 3): 10% to 15%

Update page: https://sigilmods.app/patches/2026-10-30-6826

## 20 October 2026, build 6801 (adjusted)

Rising Ram's damage and max health buffs gain extendable flags. Chain Gang projectile data is restructured. No values change.

Blasted:

- Blasted modifier: Duration extendible: none to yes

Chain Gang:

- M projectile info: block of 9 values to removed
- Projectile infos: none to block of 1 value

Rising Ram:

- Damage buff: Duration extendible: none to yes
- Max health buff: Duration extendible: none to yes

Update page: https://sigilmods.app/patches/2026-10-20-6801

## 29 September 2026, build 6711 (adjusted)

Weapon cast range goes from 500m to 0m, which may be a data change rather than a felt one, so the real effect is unclear.

Base stats:

- Assigned players only: no to removed
- Prerelease only: no to removed
- Purchase bonuses: block of 3 values to removed

Weapon:

- Cast Range: 500m to 0m
- Weapon info: block of 69 values to removed
- Weapon infos: none to block of 1 value

Melee:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

ability_punkgoat_slide:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Bashdown:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Blasted:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Chain Gang:

- Removed block: dmg increase scale function (ability properties: damage increase pct: m subclass scale function)
- Weapon info: block of 102 values to removed
- Weapon infos: none to block of 1 value

Rising Ram:

- Removed block: deal max health damage pct scale function (ability properties: deal max health damage pct: m subclass scale function)
- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Update page: https://sigilmods.app/patches/2026-09-29-6711

## 12 August 2026, build 6677 (adjusted)

Base stats:

- Health regen: 2.5/s to 2/s

Chain Gang:

- Damage spirit scaling: 1 to 0.7

Rising Ram:

- New modifier: maxhealthbuff (max health buff)
- Deal max health damage pct (upgrade 3): 7% to removed
- Deal max health damage pct spirit scaling (upgrade 3): 0.03 to removed
- Max health buff duration (upgrade 3): none to 16s
- Max health buff pct (upgrade 3): none to 10%

Update page: https://sigilmods.app/patches/2026-08-12-6677

## 28 July 2026, build 6642 (nerfed)

Rising Ram T3 drops from 8% to 7% max health damage, a modest cut to his burst on tanky targets.

Rising Ram:

- Deal max health damage pct (upgrade 3): 8% to 7%

Update page: https://sigilmods.app/patches/2026-07-28-6642

## 9 July 2026, build 6627 (nerfed)

Rising Ram's spirit scaling on max health damage drops from 0.035 to 0.03, a small cut to its late-game burst.

Rising Ram:

- Deal max health damage pct spirit scaling (upgrade 3): 0.035 to 0.03

Update page: https://sigilmods.app/patches/2026-07-09-6627

## 30 June 2026, build 6601 (nerfed)

Base stats:

- Bullet damage per boon: 0.142 to 0.127
- Health per boon: 56 to 53
- Level info: 38 values changed

Bashdown:

- Melee Damage scaling with light melee damage: 1.1 to 0.9
- Heavy melee damage spirit scaling (upgrade 3): 0.6 to 0.5

Chain Gang:

- Cooldown: 150s to 175s
- Cooldown (upgrade 2): -50s to -40s

Rising Ram:

- Deal max health damage pct (upgrade 3): 10% to 8%
- Deal max health damage pct spirit scaling (upgrade 3): 0.017 to 0.035

Update page: https://sigilmods.app/patches/2026-06-30-6601

## 3 June 2026, build 6541 (adjusted)

Base stats:

- Purchase bonuses: E item slot type weapon mod 1: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 2: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 3: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 4: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 5: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE

Bashdown:

- Ability properties: Bullet resist reduction: Provided property type: MODIFIER_VALUE_BULLET_ARMOR_DAMAGE_RESIST_REDUCTION to MODIFIER_VALUE_BULLET_AND_MELEE_RESIST_REDUCTION

Blasted:

- Ability properties: Bullet damage amp: Provided property type: MODIFIER_VALUE_BULLET_DAMAGE_TAKEN_INCREASE_PERCENT to MODIFIER_VALUE_BULLET_DAMAGE_TAKEN_INCREASE

Chain Gang:

- Ability properties: Tech resist: Provided property type: MODIFIER_VALUE_TECH_ARMOR_DAMAGE_RESIST to MODIFIER_VALUE_TECH_RESIST

Update page: https://sigilmods.app/patches/2026-06-03-6541

## 22 May 2026, build 6518 (adjusted)

Blasted:

- State after cast: busy with action: off to on
- State before cast: busy with action: off to on

Update page: https://sigilmods.app/patches/2026-05-22-6518

## 22 May 2026, build 6514 (adjusted)

Base stats:

- Bullet damage per boon: 0.165 to 0.142
- Health per boon: 48 to 56
- Map mod cost bonuses: 60 values changed

Blasted:

- State after cast: busy with action: on to off
- State after cast: in ability allow zoom: off to on
- State before cast: busy with action: on to off
- State before cast: in ability allow zoom: off to on

Rising Ram:

- Cooldown: 30s to 32s
- Duration (upgrade 2): 0.3s to 0.4s
- Cooldown (upgrade 3): -10s to -13s

Shared with most heroes:

- Max health: 830 to 820

Update page: https://sigilmods.app/patches/2026-05-22-6514

## 30 April 2026, build 6468 (buffed)

Rising Ram at upgrade 3 now cuts its cooldown by 10s, improving how often he can reposition and engage.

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

Rising Ram:

- Ability upgrades 3: Property upgrades 3: none to bonus -10, property name AbilityCooldown
- Cooldown (upgrade 3): none to -10s

Shared with most heroes:

- Health per boon: 55 to 48

Update page: https://sigilmods.app/patches/2026-04-30-6468

## 23 April 2026, build 6455 (adjusted)

Chain Gang:

- Weapon info: Max lag compensation: 340282346638529010927431635313163763712 to 340282346638528859811704183484516925440

Update page: https://sigilmods.app/patches/2026-04-23-6455

## 10 April 2026, build 6444 (buffed)

Rising Ram max health damage 8% to 10% at upgrade 3 is a clear gain. Bashdown charge delay change is ambiguous and not tagged.

Bashdown:

- Charge Delay (upgrade 3): -2s to -3s

Blasted:

- Behaviour flag: dont interrupt slide on cast: off to on

Rising Ram:

- Deal max health damage pct (upgrade 3): 8% to 10%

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

Rising Ram:

- Ground break off angle: none to 6

Shared with most heroes:

- Health per boon: 50 to 55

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

- Health per boon: 43 to 50
- Max health: 790 to 830

Update page: https://sigilmods.app/patches/2026-03-10-6384

## 6 March 2026, build 6359 (nerfed)

Blasted loses its 14% to 0% fire rate and its max health scaling drops 0.8 to 0.6; Bashdown cast range 4.5m to 4m is also lower.

Bashdown:

- Ability upgrades 2: Property upgrades: ability charges: none to bonus 1, property name AbilityCharges
- Ability upgrades 3: Property upgrades 7: none to bonus -2, property name AbilityCooldownBetweenCharge
- Cast Range: 4.5m to 4m
- Cast Range (upgrade 2): 1.3m to 2m
- Charges (upgrade 2): none to 1
- Charge Delay (upgrade 3): none to -2s

Blasted:

- Ability upgrades 3: Property upgrades 2: none to scale stat filter ETechPower, upgrade type EAddToScale, bonus 0.6, property name MaxHealthMelee
- Blasted extend by bullet duration: 0.2 to 0
- Fire Rate: 14% to 0%
- Max health melee spirit scaling: 0.8 to 0.6
- Max health melee spirit scaling (upgrade 3): none to 0.6

Chain Gang:

- Ability upgrades 1: Property upgrades: ability cooldown: bonus -25, property name AbilityCooldown to removed
- Ability upgrades 1: Property upgrades: bullet resist: none to bonus 40, property name BulletResist
- Ability upgrades 1: Property upgrades: tech resist: none to bonus 40, property name TechResist
- Ability upgrades 2: Property upgrades: ability cooldown: none to bonus -50, property name AbilityCooldown
- Ability upgrades 2: Property upgrades: bullet resist: bonus 15, property name BulletResist to removed
- Ability upgrades 2: Property upgrades: tech resist: bonus 15, property name TechResist to removed
- Ability upgrades 3: Property upgrades: ability cast range: none to bonus 5m, property name AbilityCastRange
- Ability upgrades 3: Property upgrades: damage: bonus 90.0, property name Damage to removed
- Ability upgrades 3: Property upgrades: unstoppable on pull duration: bonus 2.0, property name UnstoppableOnPullDuration to removed
- Ability upgrades 3: Property upgrades: unstoppable per hero: none to bonus 1.3, property name UnstoppablePerHero
- Bullet Resist: 15% to 0%
- Cast Range: 13m to 12m
- Spirit Resist: 15% to 0%
- Unstoppable modifier: Ag2 base action: param name  to removed
- Unstoppable modifier: Ag2 base state: param name  to removed
- Unstoppable modifier: Ag2 hero state: param name  to removed
- Unstoppable modifier: Enabled state mask: MODIFIER_STATE_UNSTOPPABLE to MODIFIER_STATE_STATUS_IMMUNE | MODIFIER_STATE_SLOW_IMMUNE | MODIFIER_STATE_KNOCKDOWN_IMMUNE | MODIFIER_STATE_UNSTOPPABLE
- Bullet Resist (upgrade 1): none to 40%
- Cooldown (upgrade 1): -25s to removed
- Spirit Resist (upgrade 1): none to 40%
- Bullet Resist (upgrade 2): 15% to removed
- Cooldown (upgrade 2): none to -50s
- Spirit Resist (upgrade 2): 15% to removed
- Cast Range (upgrade 3): none to 5m
- Damage (upgrade 3): 90 to removed
- Unstoppable on pull duration (upgrade 3): 2 to removed
- Unstoppable per hero (upgrade 3): none to 1.3

Rising Ram:

- Ability upgrades 1: Property upgrades: reduce cooldown on hit pct: bonus 50, property name ReduceCooldownOnHitPct to removed
- Ability upgrades 1: Property upgrades: weapon damage burst: none to bonus 25, property name WeaponDamageBurst
- Ability upgrades 1: Property upgrades: weapon damage burst duration: none to bonus 5, property name WeaponDamageBurstDuration
- Ability upgrades 2: Property upgrades: ability duration: none to bonus 0.3, property name AbilityDuration
- Ability upgrades 2: Property upgrades: weapon damage burst: bonus 35, property name WeaponDamageBurst to removed
- Ability upgrades 2: Property upgrades: weapon damage burst duration: bonus 5, property name WeaponDamageBurstDuration to removed
- Damage: 55 to 40
- Damage spirit scaling: 1.7 to 1.9
- Duration: 0.51s to 0.3s
- Reduce cooldown on hit pct: 0 to 50
- Reduce cooldown on hit pct (upgrade 1): 50 to removed
- Weapon damage burst (upgrade 1): none to 25%
- Weapon damage burst duration (upgrade 1): none to 5s
- Duration (upgrade 2): none to 0.3s
- Weapon damage burst (upgrade 2): 35% to removed
- Weapon damage burst duration (upgrade 2): 5s to removed
- Deal max health damage pct (upgrade 3): 6.5% to 8%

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

## 30 January 2026, build 6211 (nerfed)

Base stats:

- Bullet damage per boon: 0.176 to 0.165

Blasted:

- Bullet damage amp: 9% to 10%
- Fire Rate: 15% to 14%
- Max health melee: 80 to 70
- Max health melee spirit scaling: 0.7 to 0.8

Chain Gang:

- Behaviour flag: cooldown on channel end: on to off
- Damage: 150 to 120

Update page: https://sigilmods.app/patches/2026-01-30-6211

## 29 January 2026, build 6198 (adjusted)

Base stats:

- Item draft weights: Upgrade endurance: 2.4 to 0.4

Update page: https://sigilmods.app/patches/2026-01-29-6198

## 26 January 2026, build 6169 (adjusted)

Melee target flag change only; truncated flag value means the impact can't be judged from the data.

Melee:

- Ability target flags: CITADEL_UNIT_TARGET_FLAG_PENETRATE_INVULNERABLE to CITADEL_UNIT_TARGET_FLAG_PENETRATE_INVULNERABLE | CITADEL_UNIT_TARGET_FLAG_ALLOW_SMALL_DEPLOYABLES

Update page: https://sigilmods.app/patches/2026-01-26-6169

## 22 January 2026, build 6127 (adjusted)

Chain Gang gains three values, Weapon zoom goes from null to -15, and Bashdown is tagged as heavy melee damage. Mostly neutral.

Base stats:

- Added time: 1756501200 to removed
- Item draft weights: none to block of 176 values

Weapon:

- Ability properties: Ability charges: Disable value: 0 to -1
- Weapon info: Damage force: none to 50
- Weapon info: Zoom fov relative: none to -15

Melee:

- Melee damage taken scale: 35 to removed
- Removed modifier: parried stun (parry victim modifier)

ability_punkgoat_slide:

- Ability properties: Ability charges: Disable value: 0 to -1

Bashdown:

- Ability properties: Ability charges: Disable value: 0 to -1
- Ability properties: Heavy melee damage: Is ability damage property: none to yes

Blasted:

- Ability properties: Ability charges: Disable value: 0 to -1

Chain Gang:

- Ability properties: Ability charges: Disable value: 0 to -1
- Ability properties: Damage: Is ability damage property: none to yes
- Ability properties: Dps: Is ability damage property: none to yes
- Weapon info: Zoom fov relative: none to -5

Rising Ram:

- Ability properties: Ability charges: Disable value: 0 to -1

Update page: https://sigilmods.app/patches/2026-01-22-6127

## 20 January 2026, build 6104 (adjusted)

Only base stat values removed, with no replacement shown, so the real effect cannot be read from the notes.

Base stats:

- Collision height: 80 to removed
- Collision radius: 20 to removed
- Step height: 32 to removed

Update page: https://sigilmods.app/patches/2026-01-20-6104

## 30 December 2025, build 6071 (nerfed)

Bullet damage falls from 6.79 to 6.3, roughly 7% less damage per shot from his main weapon, which lowers his core damage output.

Weapon:

- Bullet damage: 6.79 to 6.3

Update page: https://sigilmods.app/patches/2025-12-30-6071

## 29 December 2025, build 6064 (changed)

Shared with most heroes:

- Stamina cooldown: 4.545s to 4.5s

Update page: https://sigilmods.app/patches/2025-12-29-6064

## 17 December 2025, build 6056 (changed)

Shared with most heroes:

- Stamina cooldown: 5s to 4.545s

Update page: https://sigilmods.app/patches/2025-12-17-6056

## 16 December 2025, build 6044 (nerfed)

Regen 3 to 2.5 plus Blasted scaling cut to 40% melee and 25% non-player. Less sustain and weaker ability damage.

Base stats:

- Health regen: 3/s to 2.5/s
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

Blasted:

- Light melee scale pct: 50% to 40%
- Non player resource scale pct: 35% to 25%

Chain Gang:

- Rope snap no LOS duration: 0.65 to 0.5

Shared with most heroes:

- Move speed: 7.1m/s to 7m/s
- Sprint speed: 2m/s to 1.6m/s

Update page: https://sigilmods.app/patches/2025-12-16-6044

## 3 December 2025, build 6018 (nerfed)

Blasted:

- Max health melee spirit scaling: 0.78 to 0.7

Chain Gang:

- Rope snap no LOS duration: 0.8 to 0.65

Update page: https://sigilmods.app/patches/2025-12-03-6018

## 23 November 2025, build 6008 (changed)

Shared with most heroes:

- Max health: 740 to 790

Update page: https://sigilmods.app/patches/2025-11-23-6008

## 22 November 2025, build 6001 (nerfed)

Bullet damage 7.15 to 6.79 (-5%). Minor trim to a close-range gunner, so his trade speed slips slightly.

Weapon:

- Bullet damage: 7.15 to 6.79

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

Chain Gang:

- Damage (upgrade 3): 100 to 90

Rising Ram:

- Ability properties: Deal max health damage pct: Is ability damage property: yes to removed
- Weapon damage burst (upgrade 2): 25% to 35%
- Deal max health damage pct (upgrade 3): 6% to 6.5%

Shared with most heroes:

- Bullet damage per boon: 0.16 to 0.176
- Stamina cooldown: 5s to 5.263s
- Bullet damage: 6.5 to 7.15

Update page: https://sigilmods.app/patches/2025-11-21-5983

## 2 October 2025, build 5920 (adjusted)

Base move speed 7.3 to 7.1 slows his approach, while Blasted move speed 1.75 to 2.25 helps the follow-up.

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
- Move speed: 7.3m/s to 7.1m/s

Melee:

- Effects attach name: none to melee_fx

ability_punkgoat_slide:

- Suppress out of combat on cast: none to no

Blasted:

- Move Speed (upgrade 1): 1.75 to 2.25

Update page: https://sigilmods.app/patches/2025-10-02-5920

## 4 September 2025, build 5902 (buffed)

Rising Ram cooldown falls 33s to 30s, Blasted damage amp rises 5% to 7%, and max health goes 730 to 740.

Base stats:

- Max health: 730 to 740

Blasted:

- Bullet damage amp (upgrade 2): 5% to 7%

Rising Ram:

- Cooldown: 33s to 30s

Update page: https://sigilmods.app/patches/2025-09-04-5902

## 28 August 2025, build 5869 (nerfed)

Bashdown damage 40 to 35, spirit scaling 1.2 to 1.1 and range 7 to 6.2. Light melee scaling rising to 1.1 is a partial offset.

Bashdown:

- Damage: 40 to 35
- Damage spirit scaling: 1.2 to 1.1
- Melee Damage scaling with light melee damage: 1 to 1.1
- Place distance in front of caster: 7 to 6.2

Chain Gang:

- Rope snap no LOS duration: 0.85 to 0.8

Update page: https://sigilmods.app/patches/2025-08-28-5869

## 25 August 2025, build 5837 (adjusted)

Blasted:

- Behaviour flag: do not allow spam proc: on to off

Update page: https://sigilmods.app/patches/2025-08-25-5837

## 25 August 2025, build 5831 (buffed)

Blasted:

- Light melee scale pct: none to 50%

Chain Gang:

- Rope snap distance: 40m to 45m

Update page: https://sigilmods.app/patches/2025-08-25-5831

## 22 August 2025, build 5825 (nerfed)

Base stats:

- Health per boon: 44 to 43
- Health regen: 2.5/s to 3/s

Blasted:

- Bullet damage amp: 8% to 9%
- Cooldown: 30s to 27s
- Duration: 8.5s to 8s
- Duration per heavy melee: 5s to 4.5s
- Duration per light melee: 3s to 2.8s
- Max health melee: 75 to 80
- Max health melee spirit scaling: 0.88 to 0.78
- Non player resource scale: 0.35 to removed
- Non player resource scale pct: none to 35%
- Max health melee (upgrade 3): 65 to 50

Chain Gang:

- Rope snap no LOS duration: 0.75 to 0.85

Update page: https://sigilmods.app/patches/2025-08-22-5825

## 22 August 2025, build 5818 (adjusted)

Melee:

- Ability type: EAbilityType_Weapon to EAbilityType_Melee

Update page: https://sigilmods.app/patches/2025-08-22-5818

## 20 August 2025, build 5794 (buffed)

Blasted:

- Max duration: 9s to 35s

Chain Gang:

- Pull modifier: Debuff type: MODIFIER_DEBUFF_NO to MODIFIER_DEBUFF_YES
- Pull modifier: Duration reducible: none to no

Update page: https://sigilmods.app/patches/2025-08-20-5794

## 20 August 2025, build 5789 (adjusted)

Longer dashes help a gap-closing brawler engage, but bullet damage per boon drops 0.17 to 0.16 (-6%), which cuts stacked damage.

Base stats:

- Air dash duration: 0.45s to 0.47s
- Bound abilities: E slot ability slide: citadel_ability_slide to ability_punkgoat_slide
- Bullet damage per boon: 0.17 to 0.16
- Dash duration: 0.65s to 0.68s
- Prerelease only: yes to no

Weapon:

- New ability
- New ability

ability_punkgoat_slide:

- New ability

Bashdown:

- New ability

Blasted:

- New ability

Chain Gang:

- New ability

Rising Ram:

- New ability

Update page: https://sigilmods.app/patches/2025-08-20-5789

## 18 August 2025, build 5763 (nerfed)

Base stats:

- Bullet damage per boon: 0.18 to 0.17

Update page: https://sigilmods.app/patches/2025-08-18-5763

## 18 August 2025, build 5747 (added)

- New hero

Weapon:

- Ability removed
- Ability removed

ability_punkgoat_ability01:

- Ability removed

ability_punkgoat_ability02:

- Ability removed

ability_punkgoat_ability03:

- Ability removed

ability_punkgoat_ult:

- Ability removed

Update page: https://sigilmods.app/patches/2025-08-18-5747

All updates: https://sigilmods.app/patches

---

Sigil is a fan project and is not affiliated with Valve. Deadlock, its game data and names are Valve's; values here are read from the game files as published.
