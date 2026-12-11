# Infernus changes in every Deadlock patch

> Every Deadlock update that changed Infernus, newest first: 73 updates since 15 Aug 2024, each value old to new from the game files. Buffed in 14, nerfed in 18. Latest: 1 Dec 2026.

73 Deadlock updates changed Infernus between 15 August 2024 and 1 December 2026, read from the game files. The latest, build 6894, buffed Infernus.

## 1 December 2026, build 6894 (buffed)

Flame Dash no longer gets the 14s between-charge delay from upgrade 3, so dash charges come back much sooner in fights.

Flame Dash:

- Ability upgrades 3: Property upgrades: ability cooldown between charge: bonus 14, property name AbilityCooldownBetweenCharge to removed
- Charge Delay (upgrade 3): 14s to removed

Update page: https://sigilmods.app/patches/2026-12-01-6894

## 29 November 2026, build 6889 (buffed)

Weapon:

- Bullet damage: 5.5 to 5.72

Shared with most heroes:

- Max health: 760 to 785

Update page: https://sigilmods.app/patches/2026-11-29-6889

## 26 November 2026, build 6871 (adjusted)

Napalm initial width 1 to 1.5 makes it easier to land, but growth per meter drops 0.5 to 0.475, weakening long casts.

Napalm:

- Growth per meter: 0.5 to 0.475
- Initial width: 1 to 1.5

Shared with most heroes:

- Bullet damage per boon: 0.088 to 0.092
- Health per boon: 39 to 41
- Max health: 830 to 760

Update page: https://sigilmods.app/patches/2026-11-26-6871

## 30 October 2026, build 6826 (buffed)

Napalm T2 lifesteal rises from 15% to 20% and Concussive Combustion T3 adds 0.4 spirit scaling to its damage.

Base stats:

- Hero type: ECitadelHeroType_Marksman to ECitadelHeroType_Mystic

Melee:

- Ability target types: CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_TROPHY_ENEMY to CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_PICKUP_ENEMY

Concussive Combustion:

- Ability upgrades 3: Property upgrades: damage: none to scale stat filter ETechPower, upgrade type EAddToScale, bonus 0.4, property name Damage
- Damage spirit scaling (upgrade 3): none to 0.4

Napalm:

- Lifesteal (upgrade 2): 15% to 20%

Update page: https://sigilmods.app/patches/2026-10-30-6826

## 20 October 2026, build 6801 (adjusted)

Flame Dash gains extendable and rush-scale flags, and Napalm's projectile data is restructured. No values change.

Flame Dash:

- Affected by rush movement time scale: none to yes
- Flame dash modifier: Duration extendible: none to yes

Napalm:

- M projectile info: block of 7 values to removed
- Projectile infos: none to block of 1 value

Update page: https://sigilmods.app/patches/2026-10-20-6801

## 29 September 2026, build 6711 (adjusted)

Base stats:

- Assigned players only: no to removed
- Prerelease only: no to removed
- Purchase bonuses: block of 3 values to removed

Weapon:

- Weapon info: block of 64 values to removed
- Weapon infos: none to block of 1 value

Melee:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Afterburn:

- Removed block: build up bullet percent per hit scale function (ability properties: build up bullet percent per hit: m subclass scale function)
- Removed block: crit buildup scale function (ability properties: crit buildup: m subclass scale function)
- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Concussive Combustion:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Flame Dash:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Napalm:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Update page: https://sigilmods.app/patches/2026-09-29-6711

## 16 September 2026, build 6694 (nerfed)

Napalm:

- Move Speed: 35% to 28%

Update page: https://sigilmods.app/patches/2026-09-16-6694

## 30 June 2026, build 6601 (nerfed)

Concussive Combustion cooldown rises from 165s to 190s, and its upgrade cut shrinks from -75s to -65s.

Base stats:

- Level info: 38 values changed

Concussive Combustion:

- Cooldown: 165s to 190s
- Cooldown (upgrade 2): -75s to -65s

Shared with most heroes:

- Health per boon: 41 to 39

Update page: https://sigilmods.app/patches/2026-06-30-6601

## 11 June 2026, build 6572 (buffed)

Afterburn:

- New block: buildup scale function (ability properties: build up duration: m subclass scale function)

Update page: https://sigilmods.app/patches/2026-06-11-6572

## 3 June 2026, build 6541 (adjusted)

Base stats:

- Purchase bonuses: E item slot type weapon mod 1: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 2: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 3: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 4: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 5: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE

Afterburn:

- Ability properties: Outgoing tech damage percent: Provided property type: MODIFIER_VALUE_TECH_DAMAGE_PERCENT to MODIFIER_VALUE_TECH_DAMAGE_MULTIPLIER

Update page: https://sigilmods.app/patches/2026-06-03-6541

## 22 May 2026, build 6518 (adjusted)

Napalm:

- State after cast: busy with action: off to on
- State before cast: busy with action: off to on

Update page: https://sigilmods.app/patches/2026-05-22-6518

## 22 May 2026, build 6514 (buffed)

Bullet radius 3 to 4 makes his gun easier to land, and Concussive Combustion stun 0.75s to 0.9s at upgrade 3 adds control.

Base stats:

- Map mod cost bonuses: 60 values changed

Weapon:

- Bullet radius: 3 to 4

Concussive Combustion:

- Stun Duration (upgrade 3): 0.75s to 0.9s

Napalm:

- State after cast: busy with action: on to off
- State after cast: in ability allow zoom: off to on
- State before cast: busy with action: on to off
- State before cast: in ability allow zoom: off to on

Shared with most heroes:

- Health per boon: 44 to 41
- Max health: 840 to 830

Update page: https://sigilmods.app/patches/2026-05-22-6514

## 30 April 2026, build 6468 (nerfed)

Flame Dash DPS spirit scaling falls from 1 to 0.7 and it now does half damage to objectives, weakening his dash pressure.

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

Flame Dash:

- Ability properties: Flame aura radius: Street brawl value: none to 3.82
- Boss damage scale: 1 to 0.5
- Damage Per Second spirit scaling: 1 to 0.7

Shared with most heroes:

- Health per boon: 51 to 44

Update page: https://sigilmods.app/patches/2026-04-30-6468

## 10 April 2026, build 6444 (adjusted)

Napalm:

- Behaviour flag: dont interrupt slide on cast: off to on

Update page: https://sigilmods.app/patches/2026-04-10-6444

## 1 April 2026, build 6428 (adjusted)

Afterburn:

- Auto intrinsic modifiers: afterburn watcher: Afterburn dot modifier: Attributes: none to MODIFIER_ATTRIBUTE_MULTIPLE
- Auto intrinsic modifiers: afterburn watcher: Build up modifier: Attributes: none to MODIFIER_ATTRIBUTE_MULTIPLE

Update page: https://sigilmods.app/patches/2026-04-01-6428

## 25 March 2026, build 6413 (buffed)

Afterburn:

- Damage Per Second: 12 to 14
- Damage Per Second (upgrade 1): 14 to 16

Concussive Combustion:

- Cooldown (upgrade 2): -65s to -75s
- Life steal percent on hit (upgrade 2): 85 to 100

Update page: https://sigilmods.app/patches/2026-03-25-6413

## 21 March 2026, build 6403 (buffed)

Weapon reload 2.491s to 2.25s is a real sustain gain, and upgrade 2 life steal rises 65 to 85.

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

Weapon:

- Reload time: 2.491s to 2.25s

Concussive Combustion:

- Life steal percent on hit (upgrade 2): 65 to 85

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
- Max health: 800 to 840

Update page: https://sigilmods.app/patches/2026-03-10-6384

## 6 March 2026, build 6359 (buffed)

Afterburn:

- Ability upgrades 1: Property upgrades: DPS: none to bonus 14, property name DPS
- Ability upgrades 1: Property upgrades: outgoing tech damage percent: bonus -20, property name OutgoingTechDamagePercent to removed
- Ability upgrades 2: Property upgrades: burn duration: bonus 1, property name BurnDuration to removed
- Ability upgrades 2: Property upgrades: outgoing tech damage percent: none to bonus -35, property name OutgoingTechDamagePercent
- Ability upgrades 3: Property upgrades: burn duration: none to bonus 3, property name BurnDuration
- Ability upgrades 3: Property upgrades: DPS: bonus 23.4, property name DPS to removed
- Auto intrinsic modifiers: afterburn watcher: Afterburn dot modifier: Enabled state mask: none to MODIFIER_STATE_AFTERBURNING
- Auto intrinsic modifiers: afterburn watcher: Heavy melee build up: none to 35
- Auto intrinsic modifiers: afterburn watcher: Heavy melee refresh: none to 3
- Auto intrinsic modifiers: afterburn watcher: Light melee build up: none to 20
- Auto intrinsic modifiers: afterburn watcher: Light melee refresh: none to 1.5
- Auto intrinsic modifiers: afterburn watcher: Proc damage types: CITADEL_DAMAGETYPE_MELEE
- Burn duration base: none to 3
- Damage Per Second (upgrade 1): none to 14
- Spirit Damage (upgrade 1): -20% to removed
- Burn Duration (upgrade 2): 1s to removed
- Spirit Damage (upgrade 2): none to -35%
- Burn Duration (upgrade 3): none to 3s
- Damage Per Second (upgrade 3): 23.4 to removed

Concussive Combustion:

- Ability upgrades 1: Property upgrades: ability cooldown: bonus -35.0, property name AbilityCooldown to removed
- Ability upgrades 1: Property upgrades: damage: none to bonus 100, property name Damage
- Ability upgrades 2: Property upgrades: ability cooldown: none to bonus -65.0, property name AbilityCooldown
- Ability upgrades 2: Property upgrades: life steal percent on hit: none to bonus 65, property name LifeStealPercentOnHit
- Ability upgrades 2: Property upgrades: radius: bonus 3m, property name Radius to removed
- Ability upgrades 2: Property upgrades: stun duration: bonus 0.5, property name StunDuration to removed
- Ability upgrades 3: Property upgrades: damage: bonus 94.5, property name Damage to removed
- Ability upgrades 3: Property upgrades: life steal percent on hit: bonus 70, property name LifeStealPercentOnHit to removed
- Ability upgrades 3: Property upgrades: radius: none to bonus 10m, property name Radius
- Ability upgrades 3: Property upgrades: stun duration: none to bonus 0.75, property name StunDuration
- Cooldown: 140s to 165s
- Damage: 150 to 125
- Explosion Delay: 3s to 3.25s
- New modifier: buff (buff modifier)
- Radius: 13m to 12m
- Cooldown (upgrade 1): -35s to removed
- Damage (upgrade 1): none to 100
- Cooldown (upgrade 2): none to -65s
- Life steal percent on hit (upgrade 2): none to 65
- Radius (upgrade 2): 3m to removed
- Stun Duration (upgrade 2): 0.5s to removed
- Damage (upgrade 3): 94.5 to removed
- Life steal percent on hit (upgrade 3): 70 to removed
- Radius (upgrade 3): none to 10m
- Stun Duration (upgrade 3): none to 0.75s

Flame Dash:

- Ability upgrades 1: Property upgrades: ability cooldown: none to bonus -12.0, property name AbilityCooldown
- Ability upgrades 1: Property upgrades: debuff duration: bonus 6, property name DebuffDuration to removed
- Ability upgrades 1: Property upgrades: fire rate slow: bonus 25, property name FireRateSlow to removed
- Ability upgrades 2: Property upgrades: ground flame duration: none to bonus 1, property name GroundFlameDuration
- Ability upgrades 3: Property upgrades: ability cooldown: bonus -15.0, property name AbilityCooldown to removed
- Damage Per Second spirit scaling: 0.8 to 1
- Cooldown (upgrade 1): none to -12s
- Debuff Duration (upgrade 1): 6s to removed
- Fire Rate (upgrade 1): 25% to removed
- Damage Per Second (upgrade 2): 27 to 20
- Trail Duration (upgrade 2): none to 1s
- Charge Delay (upgrade 3): 20s to 14s
- Charges (upgrade 3): 1 to 2
- Cooldown (upgrade 3): -15s to removed

Napalm:

- Damage: 46 to 40
- Damage spirit scaling: 0.3047 to 0.6
- Damage Taken: 20% to 16%
- Lifesteal (upgrade 2): 10% to 15%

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

## 30 January 2026, build 6211 (nerfed)

Flame Dash's first upgrade fire rate falls from 30% to 25%, a modest cut to sustained gun damage while dashing.

Flame Dash:

- Fire Rate (upgrade 1): 30% to 25%

Update page: https://sigilmods.app/patches/2026-01-30-6211

## 26 January 2026, build 6169 (adjusted)

Melee target flag change only; truncated flag value leaves the practical effect unclear.

Melee:

- Ability target flags: CITADEL_UNIT_TARGET_FLAG_PENETRATE_INVULNERABLE to CITADEL_UNIT_TARGET_FLAG_PENETRATE_INVULNERABLE | CITADEL_UNIT_TARGET_FLAG_ALLOW_SMALL_DEPLOYABLES

Update page: https://sigilmods.app/patches/2026-01-26-6169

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

Afterburn:

- Ability properties: Ability charges: Disable value: 0 to -1

Concussive Combustion:

- Ability properties: Ability charges: Disable value: 0 to -1
- Ag2 cast completed action: none to fire_bomb_cast_completed
- Ag2 casting action: none to fire_bomb_casting
- Ag2 channeling action: none to fire_bomb_channeling
- Fire bomb modifier: Ag2 hero state: none to param name 

Flame Dash:

- Ability properties: Ability charges: M subclass scale function: Class: scale_function_single_stat to scale_function_ability_charges
- Ability upgrades 3: Property upgrades 3: Scale stat filter: EMaxChargesIncrease to removed
- Ability upgrades 3: Property upgrades 4: bonus 20, property name AbilityCooldownBetweenCharge to removed
- Ag2 cast completed action: none to flame_dash_cast_completed
- Ag2 casting action: none to flame_dash_casting
- Ag2 channeling action: none to flame_dash_channeling
- Flame dash modifier: Ag2 hero state: none to param name flame_dash
- Charges spirit scaling (upgrade 3): 1 to removed

Napalm:

- Ability properties: Ability charges: Disable value: 0 to -1
- Ag2 cast completed action: none to napalm_cast_completed
- Ag2 casting action: none to napalm_casting
- Ag2 channeling action: none to napalm_channeling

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

- Move speed: 6.8m/s to 6.7m/s
- Sprint speed: 2m/s to 1.6m/s

Update page: https://sigilmods.app/patches/2025-12-16-6044

## 3 December 2025, build 6018 (nerfed)

Weapon:

- Bullet damage: 6.2 to 5.5
- Falloff end range: 2264 to 2165.35
- Falloff start range: 787 to 708.661

Afterburn:

- Refill duration: none to 0.5
- Refill duration crit: none to 1

Update page: https://sigilmods.app/patches/2025-12-03-6018

## 23 November 2025, build 6008 (changed)

Shared with most heroes:

- Max health: 750 to 800

Update page: https://sigilmods.app/patches/2025-11-23-6008

## 22 November 2025, build 6001 (changed)

Shared with most heroes:

- Stamina cooldown: 5.263s to 5s
- Bullet damage: 6.534 to 6.2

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

- Headshot multiplier (far): 1.8x to 1.65x
- Headshot multiplier (near): 1.8x to 1.65x

Afterburn:

- Buildup Per Bullet: 9% to 8.1%
- Damage Per Second (upgrade 3): 26 to 23.4

Concussive Combustion:

- Damage (upgrade 3): 105 to 94.5

Flame Dash:

- Damage Per Second (upgrade 2): 30 to 27

Napalm:

- Damage Taken (upgrade 3): 20% to 17%

Shared with most heroes:

- Bullet damage per boon: 0.08 to 0.088
- Stamina cooldown: 5s to 5.263s
- Bullet damage: 5.94 to 6.534

Update page: https://sigilmods.app/patches/2025-11-21-5983

## 24 October 2025, build 5958 (nerfed)

Base stats:

- Bullet damage per boon: 0.12 to 0.08

Afterburn:

- Spirit Damage (upgrade 1): -25% to -20%
- Damage Per Second (upgrade 3): 28 to 26

Flame Dash:

- Damage Per Second (upgrade 2): 35 to 30

Update page: https://sigilmods.app/patches/2025-10-24-5958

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

## 4 September 2025, build 5902 (nerfed)

Flame Dash damage per second drops 33 to 30, and at upgrade 2 from 37 to 35, lowering its burn pressure.

Flame Dash:

- Damage Per Second: 33 to 30
- Damage Per Second (upgrade 2): 37 to 35

Update page: https://sigilmods.app/patches/2025-09-04-5902

## 22 August 2025, build 5818 (adjusted)

Melee:

- Ability type: EAbilityType_Weapon to EAbilityType_Melee

Update page: https://sigilmods.app/patches/2025-08-22-5818

## 18 August 2025, build 5747 (nerfed)

Base stats:

- Hero tags: none to #Citadel_Inferno_HeroTag_1, #Citadel_Inferno_HeroTag_2, #Citadel_Inferno_HeroTag_3
- Hero type: none to ECitadelHeroType_Marksman
- Prerelease only: none to no

Weapon:

- Back dash dodge dist: 55 to 50
- Bullet speed: none to 10000
- Bullet speed: none to 26000
- Side dash dodge dist: 50 to 45
- Spread (standing): 1 to 1.5
- Weapon info: Aiming move spread penalty: 0.0, 0.15 to removed
- Weapon info: Bullet speed curve: block of 4 values to removed
- Weapon info: Bullet speed curve: block of 4 values to removed
- Weapon info: Standing move spread penalty: 0.0, 0.2 to removed
- Weapon info: Standing shoot spread penalty: 0.0, 1.0 to removed

Afterburn:

- Ability properties: Dps: Is ability damage property: none to yes
- Bullet speed: none to 10000
- Weapon info: Bullet speed curve: block of 4 values to removed

Concussive Combustion:

- Ability properties: Damage: Is ability damage property: none to yes
- Bullet speed: none to 10000
- Weapon info: Bullet speed curve: block of 4 values to removed

Flame Dash:

- Ability properties: Dps: Is ability damage property: none to yes
- Bullet speed: none to 10000
- Weapon info: Bullet speed curve: block of 4 values to removed

Napalm:

- Ability properties: Damage: Is ability damage property: none to yes
- Bullet speed: none to 10000
- Weapon info: Bullet speed curve: block of 4 values to removed

Update page: https://sigilmods.app/patches/2025-08-18-5747

## 1 August 2025, build 5714 (adjusted)

Weapon:

- State before cast: busy with action: off to on
- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on
- State while channeling: busy with action: off to on

Afterburn:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Concussive Combustion:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Flame Dash:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Napalm:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Update page: https://sigilmods.app/patches/2025-08-01-5714

## 29 July 2025, build 5706 (adjusted)

Only shared changes apply: shooting move speed 70% to 75% against light melee 63 to 50. Small net effect.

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

Shared with most heroes:

- Light melee damage: 63 to 50

Update page: https://sigilmods.app/patches/2025-07-29-5706

## 4 July 2025, build 5688 (nerfed)

Base stats:

- Bullet damage per boon: 0.16 to 0.12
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

Afterburn:

- Boss damage scale: 0.7 to 1
- Damage Per Second: 15 to 12
- Damage Per Second spirit scaling: 0.558 to 0.66
- Damage Per Second (upgrade 3): 30 to 28

Concussive Combustion:

- Boss damage scale: 0.7 to 1
- Cooldown: 127s to 140s
- Damage: 160 to 150
- Cooldown (upgrade 1): -38s to -35s
- Damage (upgrade 3): 115 to 105

Flame Dash:

- Boss damage scale: 0.7 to 1
- Damage Per Second: 40 to 33
- Damage Per Second spirit scaling: 0.744 to 0.8
- Damage Per Second (upgrade 2): 40 to 37

Napalm:

- Boss damage scale: 0.7 to 1
- Damage: 50 to 46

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

Afterburn:

- Boss damage scale: 0.6 to 0.7

Concussive Combustion:

- Boss damage scale: 0.6 to 0.7

Flame Dash:

- Boss damage scale: 0.6 to 0.7

Napalm:

- Boss damage scale: 0.6 to 0.7

Shared with most heroes:

- Bullet damage per boon: 0.2546 to 0.16
- Health per boon: 62 to 39
- Melee damage per boon: 2.53 to 1.58
- Spirit power per boon: 2 to 1.25

Update page: https://sigilmods.app/patches/2025-06-17-5668

## 27 May 2025, build 5648 (buffed)

Afterburn buildup per headshot rises 14% to 15.4%, rewarding accurate players.

Base stats:

- Level info 26: Use standard upgrade: no to yes

Afterburn:

- Buildup Per Headshot: 14% to 15.4%

Update page: https://sigilmods.app/patches/2025-05-27-5648

## 21 May 2025, build 5636 (changed)

Shared with most heroes:

- Melee damage per boon: 2.6714 to 2.53

Update page: https://sigilmods.app/patches/2025-05-21-5636

## 19 May 2025, build 5627 (adjusted)

Afterburn:

- Removed block: build up duration scale function (ability properties: build up duration: m subclass scale function)

Update page: https://sigilmods.app/patches/2025-05-19-5627

## 19 May 2025, build 5624 (buffed)

Boss damage scale rises 0.5 to 0.6 on Afterburn, Concussive Combustion, Flame Dash and Napalm; boss fights only.

Afterburn:

- Boss damage scale: 0.5 to 0.6

Concussive Combustion:

- Boss damage scale: 0.5 to 0.6

Flame Dash:

- Boss damage scale: 0.5 to 0.6

Napalm:

- Boss damage scale: 0.5 to 0.6

Update page: https://sigilmods.app/patches/2025-05-19-5624

## 13 May 2025, build 5599 (buffed)

Flame Dash upgrade 3 spirit scaling rises from 0.93 to 1 (+8%). Dash damage gains a little more from spirit items once built.

Flame Dash:

- Charges spirit scaling (upgrade 3): 0.93 to 1

Update page: https://sigilmods.app/patches/2025-05-13-5599

## 11 May 2025, build 5583 (nerfed)

Afterburn and Flame Dash damage per second scaling both drop 7%, and Flame Dash's charge scaling falls 1 to 0.93.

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

Afterburn:

- Damage Per Second spirit scaling: 0.6 to 0.558

Concussive Combustion:

- Damage spirit scaling: 1.0483 to 0.9749

Flame Dash:

- Damage Per Second spirit scaling: 0.8 to 0.744
- Charges spirit scaling (upgrade 3): 1 to 0.93

Napalm:

- Damage spirit scaling: 0.3276 to 0.3047

Update page: https://sigilmods.app/patches/2025-05-11-5583

## 8 May 2025, build 5554 (nerfed)

Concussive Combustion lifesteal on hit 85 to 70 at upgrade 3 lowers sustain on his main damage source.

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

Afterburn:

- Ability upgrades 1: Property upgrades: afterburn spirit damage reduction: bonus -25, property name AfterburnSpiritDamageReduction to removed
- Ability upgrades 1: Property upgrades: outgoing tech damage percent: none to bonus -25, property name OutgoingTechDamagePercent
- Auto intrinsic modifiers: afterburn watcher: Afterburn dot modifier: Auto register modifier value from ability property name: AfterburnSpiritDamageReduction
- Auto intrinsic modifiers: afterburn watcher: Afterburn dot modifier: Auto register modifier value from ability property name: OutgoingTechDamagePercent
- Afterburn spirit damage reduction (upgrade 1): -25 to removed
- Spirit Damage (upgrade 1): none to -25%

Concussive Combustion:

- Life steal percent on hit (upgrade 3): 85 to 70

Flame Dash:

- Ability upgrades 1: Property upgrades: debuff duration: none to bonus 6, property name DebuffDuration
- Ability upgrades 1: Property upgrades: flame dash debuff duration: bonus 6, property name FlameDashDebuffDuration to removed
- Ability upgrades 2: Property upgrades: DPS: none to bonus 40, property name DPS
- Ability upgrades 2: Property upgrades: flame aura DPS: bonus 40, property name FlameAuraDPS to removed
- Damage Per Second: none to 40
- Damage Per Second spirit scaling: none to 0.8
- DPS: 40 to removed
- DPS spirit scaling: 0.8 to removed
- Flame dash modifier: Auto register modifier value from ability property name: SlowResistance
- Flame dash modifier: Auto register modifier value from ability property name: SlowResistancePercent
- Slow Resist: 50% to removed
- Slow Resistance: none to 50%
- Debuff Duration (upgrade 1): none to 6s
- Debuff Duration (upgrade 1): 6s to removed
- Damage Per Second (upgrade 2): none to 40
- DPS (upgrade 2): 40 to removed

Napalm:

- Ability upgrades 3: Property upgrades: damage amplification: bonus 20, property name DamageAmplification to removed
- Ability upgrades 3: Property upgrades: incoming damage percent from caster: none to bonus 20, property name IncomingDamagePercentFromCaster
- Damage Amplification: 20% to removed
- Damage Taken: none to 20%
- Flame height off ground: 50 to removed
- Height off ground: none to 50
- M projectile info: Auto projectile modifier: Class: modifier_napalm_projectile to modifier_cone_wave_projectile
- M projectile info: Behaviors: none to PBF_StickToWorld | PBF_OnlyTouchWorld
- New modifier: incendiary debuff (debuff modifier)
- New modifier: slow (slow modifier)
- Removed modifier: incendiary debuff (m projectile info: auto projectile modifier: debuff modifier)
- Removed modifier: slow (m projectile info: auto projectile modifier: slow modifier)
- Lifesteal (upgrade 2): 12% to 10% (not in the official notes)
- Damage Amplification (upgrade 3): 20% to removed
- Damage Taken (upgrade 3): none to 20%

Shared with most heroes:

- Health per boon: 33 to 62
- Max health: 600 to 750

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

- Readability: 6 to removed

Weapon:

- Ag2 source name: none to melee
- Ag2 source name: none to weapon
- Attacks: E attack type slide: Speed bonus curve: none to removed
- Cancel ability key: +in_cancel_ability to removed
- Cancel ability key: +in_cancel_ability to removed

Afterburn:

- Cancel ability key: +in_cancel_ability to removed

Catalyst:

- Cancel ability key: +in_cancel_ability to removed

Concussive Combustion:

- Cancel ability key: +in_cancel_ability to removed

Flame Dash:

- Cancel ability key: +in_cancel_ability to removed
- Dependent abilities: ability_flame_dash_cancel_trigger to removed
- Flame dash modifier: Enabled state mask: MODIFIER_STATE_MANTLE_DISABLED | MODIFIER_STATE_MELEE_DISABLED | MODIFIER_STATE_SLIDING_DISABLED | MODIFIER_STATE_DUCKING_DISABLED to MODIFIER_STATE_ABILITY_MOVEMENT | MODIFIER_STATE_MANTLE_DISABLED | MODIFIER_STATE_MELEE_DISABLED | MODIFIER_STATE_SLIDING_DISABLED | MODIFIER_STATE_DUCKING_D...

Shared with most heroes:

- Sprint speed: 0.5m/s to 1m/s

Update page: https://sigilmods.app/patches/2025-02-25-5496

## 28 January 2025, build 5481 (adjusted)

Weapon:

- Boss damage scale: none to 1

Afterburn:

- Boss damage scale: none to 0.5

Catalyst:

- Boss damage scale: none to 0.5

Concussive Combustion:

- Boss damage scale: none to 0.5

Flame Dash:

- Boss damage scale: none to 0.5

Update page: https://sigilmods.app/patches/2025-01-28-5481

## 19 January 2025, build 5474 (changed)

Shared with most heroes:

- Bullet damage per boon: 0.2829 to 0.2546
- Bullet damage: 6.6 to 5.94

Update page: https://sigilmods.app/patches/2025-01-19-5474

## 17 January 2025, build 5458 (nerfed)

Base stats:

- Seasonal bodygroup: hat to removed

Flame Dash:

- Slide buffer speed: 216.535 to removed
- Slide buffer time: 0.5 to removed

Update page: https://sigilmods.app/patches/2025-01-17-5458

## 31 December 2024, build 5451 (nerfed)

Flame Dash cooldown rises 35s to 38s and upgrade 2 DPS falls 45 to 40. Higher spirit scaling (0.6552 to 0.8) only helps late game.

Flame Dash:

- Cooldown: 35s to 38s
- DPS spirit scaling: 0.6552 to 0.8
- DPS (upgrade 2): 45 to 40
- Charge Delay (upgrade 3): 18s to 20s

Update page: https://sigilmods.app/patches/2024-12-31-5451

## 21 December 2024, build 5448 (adjusted)

Flame Dash:

- Dash Time: 3s to removed
- Duration: 0s to 3s
- Charge Delay (upgrade 3): 15s to 18s

Update page: https://sigilmods.app/patches/2024-12-21-5448

## 17 December 2024, build 5439 (adjusted)

Base stats:

- Seasonal bodygroup: hat_xmas to hat

Update page: https://sigilmods.app/patches/2024-12-17-5439

## 17 December 2024, build 5437 (adjusted)

Base stats:

- Seasonal bodygroup: none to hat_xmas

Update page: https://sigilmods.app/patches/2024-12-17-5437

## 14 December 2024, build 5433 (buffed)

Afterburn DPS spirit scaling 0.5 to 0.6 raises his sustained burn damage for spirit builds.

Weapon:

- Ability properties: Melee damage taken scale: Stats usage flags: none to ConditionallyApplied
- Ability properties: Melee damage taken scale: Usage flags: APUsageFlag_ModifierConditional to removed

Afterburn:

- Ability properties: Afterburn spirit damage reduction: Stats usage flags: none to ConditionallyApplied
- Ability properties: Afterburn spirit damage reduction: Usage flags: APUsageFlag_ModifierConditional to removed
- DPS spirit scaling: 0.5 to 0.6

Catalyst:

- Ability properties: Heal amp receive penalty percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Heal amp receive penalty percent: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Heal amp regen penalty percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Heal amp regen penalty percent: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Lifesteal percent hero: Stats usage flags: none to ConditionallyApplied
- Ability properties: Lifesteal percent hero: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Slow percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Slow percent: Usage flags: APUsageFlag_ModifierConditional to removed

Concussive Combustion:

- Ability properties: Slow percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Slow percent: Usage flags: APUsageFlag_ModifierConditional to removed

Flame Dash:

- Ability properties: Ability charges: Disable value: 0 to -1
- Ability properties: Fire rate slow: Stats usage flags: none to ConditionallyApplied
- Ability properties: Fire rate slow: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Flame dash jump bonus: Stats usage flags: none to ConditionallyApplied
- Ability properties: Flame dash jump bonus: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Slow resistance percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Slow resistance percent: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability upgrades 3: Property upgrades 2: none to bonus 1, property name AbilityCharges
- Ability upgrades 3: Property upgrades 3: none to scale stat filter EMaxChargesIncrease, upgrade type EAddToScale, bonus 1, property name AbilityCharges
- Ability upgrades 3: Property upgrades 4: none to bonus 15, property name AbilityCooldownBetweenCharge
- Behaviour flag: deactivate crouch toggle on cast: off to on
- Cooldown: 40s to 35s
- Charge Delay (upgrade 3): none to 15s
- Charges (upgrade 3): none to 1
- Charges spirit scaling (upgrade 3): none to 1
- Cooldown (upgrade 3): -19s to -15s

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

Base stats:

- Boon count per boon: none to 1

Weapon:

- Falloff start range: 866 to 787
- Weapon info: Bullets to fully claim orb: none to 3

Afterburn:

- Build up duration: 15 to 17

Catalyst:

- Lifesteal (upgrade 2): 15% to 12%
- Healing Reduction (upgrade 3): -40% to -33%
- Healing Reduction (upgrade 3): -40% to -33%

Concussive Combustion:

- Radius: 12m to 13m
- Radius (upgrade 2): 4m to 3m
- Life steal percent on hit (upgrade 3): 100 to 85

Update page: https://sigilmods.app/patches/2024-11-21-5375

## 15 November 2024, build 5363 (adjusted)

Concussive Combustion:

- Behaviour flag: dont interrupt melee on cast: on to off

Update page: https://sigilmods.app/patches/2024-11-15-5363

## 7 November 2024, build 5339 (nerfed)

Afterburn buildup per bullet 10% to 9% and Catalyst movement slow 40% to 35% trim his sustained damage and slow.

Afterburn:

- Buildup per bullet: 10% to 9%
- Headshot Buildup: 16% to 14%

Catalyst:

- Movement Slow: 40% to 35%

Update page: https://sigilmods.app/patches/2024-11-07-5339

## 24 October 2024, build 5297 (buffed)

Afterburn spirit damage reduction at upgrade 1 goes -30 to -25, a smaller penalty. This is his only hero-specific change.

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

Afterburn:

- Afterburn spirit damage reduction (upgrade 1): -30 to -25

Update page: https://sigilmods.app/patches/2024-10-24-5297

## 10 October 2024, build 5247 (adjusted)

Base stats:

- Headshot damage bonus: none to 1x

Catalyst:

- Behaviour flag: show cast range as sat sphere while casting: off to on
- Damage Amplification: 25% to 20%
- Damage Amplification (upgrade 3): 15% to 20%

Concussive Combustion:

- Behaviour flag: dont interrupt melee on cast: off to on

Shared with most heroes:

- Move speed: 6.5m/s to 6.8m/s

Update page: https://sigilmods.app/patches/2024-10-10-5247

## 26 September 2024, build 5201 (adjusted)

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

Afterburn:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_CLEAVE_DISABLED | CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT to removed
- Behaviour flag: cleave disabled: off to on
- Behaviour flag: displays damage impact: off to on

Catalyst:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_PROJECTILE | CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVIOR_SHOW_CASTrange
		RANGE_AS_SAT_SPHERE_WHILE_C... to removed
- Behaviour flag: displays damage impact: off to on
- Behaviour flag: projectile: off to on

Concussive Combustion:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_CASTABLE_WHILE_BUSY | CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT to removed
- Behaviour flag: castable while busy: off to on
- Behaviour flag: displays damage impact: off to on
- Behaviour flag: no target: off to on

Flame Dash:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVIOR_PREVENT_BOT_USAGE | CITADEL_ABILITY_BEHAVIOR_... to removed
- Behaviour flag: displays damage impact: off to on
- Behaviour flag: movement: off to on
- Behaviour flag: no target: off to on
- Behaviour flag: prevent bot usage: off to on

Shared with most heroes:

- Bullet damage per boon: 0.36 to 0.2829
- Melee damage per boon: 3.4 to 2.6714

Update page: https://sigilmods.app/patches/2024-09-26-5201

## 12 September 2024, build 5136 (nerfed)

Max health 625 to 600 and Flame Dash cooldown 38s to 40s. Slow resist 30% to 50% is a fair offset but not enough.

Base stats:

- Max health: 625 to 600

Weapon:

- Cancel ability key: none to +in_cancel_ability
- Cancel ability key: none to +in_cancel_ability

Catalyst:

- Cooldown: 24s to 25s

Concussive Combustion:

- Cooldown: 120s to 127s
- Cooldown (upgrade 1): -40s to -38s

Flame Dash:

- Cooldown: 38s to 40s
- Movement Slow Resist: 30% to 50%
- Cooldown (upgrade 3): -20s to -19s

Update page: https://sigilmods.app/patches/2024-09-12-5136

## 1 September 2024, build 5118 (buffed)

Flame Dash now gives 30% slow resist where it had none. Helps him keep moving through slows during engages and chases.

Flame Dash:

- Flame dash modifier: Auto register modifier value from ability property name: SlowResistancePercent
- Movement Slow Resist: none to 30%

Update page: https://sigilmods.app/patches/2024-09-01-5118

## 29 August 2024, build 5100 (nerfed)

Base stats:

- Bound abilities: E slot ability climb rope: none to citadel_ability_climb_rope
- Level info: 38 values changed

Catalyst:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_PROJECTILE | CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVIOR_SHOW_CAST_RANGE_AS_SAT_SPHERE_WHILE_CASTING to CITADEL_ABILITY_BEHAVIOR_PROJECTILE | CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVIOR_SHOW_CASTrange
		RANGE_AS_SAT_SPHERE_WHILE_C...
- Damage Amplification: 30% to 25%
- Lifesteal (upgrade 2): 20% to 15%
- Damage Amplification (upgrade 3): 10% to 15%

Flame Dash:

- Flame dash modifier: Ground aura modifier: Height: none to 80
- New block: flame aura radius scale function (ability properties: flame aura radius: m subclass scale function)
- Debuff Duration (upgrade 1): 7s to 6s

Update page: https://sigilmods.app/patches/2024-08-29-5100

## 15 August 2024, build 5059 (adjusted)

Base stats:

- Ability duration scale: none to 1
- Ability range scale: none to 1

Afterburn:

- Cancel ability key: +in_mantle to +in_cancel_ability

Catalyst:

- Cancel ability key: +in_mantle to +in_cancel_ability

Concussive Combustion:

- Cancel ability key: +in_mantle to +in_cancel_ability

Flame Dash:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVIOR_PREVENT_BOT_USAGE to CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVIOR_PREVENT_BOT_USAGE | CITADEL_ABILITY_BEHAVIOR_...
- Cancel ability key: +in_mantle to +in_cancel_ability
- Interrupted by: silence movement abilites: on to off

Update page: https://sigilmods.app/patches/2024-08-15-5059

All updates: https://sigilmods.app/patches

---

Sigil is a fan project and is not affiliated with Valve. Deadlock, its game data and names are Valve's; values here are read from the game files as published.
