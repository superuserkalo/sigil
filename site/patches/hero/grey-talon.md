# Grey Talon changes in every Deadlock patch

> Every Deadlock update that changed Grey Talon, newest first: 73 updates since 15 Aug 2024, each value old to new from the game files. Buffed in 10, nerfed in 18. Latest: 29 Nov 2026.

73 Deadlock updates changed Grey Talon between 15 August 2024 and 29 November 2026, read from the game files. The latest, build 6889, buffed Grey Talon.

## 29 November 2026, build 6889 (buffed)

Weapon:

- Bullet damage: 23.51 to 24.45

Shared with most heroes:

- Max health: 715 to 740

Update page: https://sigilmods.app/patches/2026-11-29-6889

## 26 November 2026, build 6871 (adjusted)

Rain of Arrows:

- Behaviour flag: flying: off to on

Shared with most heroes:

- Bullet damage per boon: 0.85 to 0.893
- Health per boon: 38 to 40
- Max health: 780 to 715

Update page: https://sigilmods.app/patches/2026-11-26-6871

## 30 October 2026, build 6826 (adjusted)

T2 gains -2s charge delay and T3 gets a wall bounce but loses -3s charge delay, while Guided Owl can now aim steeply downward.

Base stats:

- Hero type: ECitadelHeroType_Marksman to ECitadelHeroType_Mystic

Melee:

- Ability target types: CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_TROPHY_ENEMY to CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_PICKUP_ENEMY

Charged Shot:

- Ability upgrades 2: Property upgrades: ability cooldown between charge: none to bonus -2, property name AbilityCooldownBetweenCharge
- Ability upgrades 3: Property upgrades: ability cooldown between charge: bonus -3, property name AbilityCooldownBetweenCharge to removed
- Ability upgrades 3: Property upgrades: wall ricochet: none to bonus 1, property name WallRicochet
- Wall ricochet max normal z: none to 1
- Wall ricochet speed scale: none to 0.5
- Charge Delay (upgrade 2): none to -2s
- Charge Delay (upgrade 3): -3s to removed
- Wall ricochet (upgrade 3): none to 1

Guided Owl:

- Arrow initial pitch: -45 to 89

Rain of Arrows:

- Interrupted by: pulldown to ground: off to on

Update page: https://sigilmods.app/patches/2026-10-30-6826

## 20 October 2026, build 6801 (adjusted)

Guided Owl:

- M projectile info: block of 9 values to removed
- Projectile infos: none to block of 1 value

Rain of Arrows:

- In air modifier: Duration extendible: none to yes
- Power jump modifier: Duration extendible: none to yes

Spirit Snare:

- M projectile info: block of 10 values to removed
- Projectile infos: none to block of 1 value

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

Charged Shot:

- Ability target types: CITADEL_UNIT_TARGET_MINION_FRIENDLY | CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_GOLD_ORBS | CITADEL_UNIT_TARGET_ABILLITY_TRIGGER to CITADEL_UNIT_TARGET_MINION_FRIENDLY | CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_GOLD_ORBS | CITADEL_UNIT_TARGET_ABILITY_TRIGGER
- Dependent abilities: none to block of 0 values
- Weapon info: block of 57 values to removed
- Weapon infos: none to block of 1 value

Guided Owl:

- Ability properties: Bonus tech power per kill: Required upgrade bits: none to removed
- Auto intrinsic modifiers: none to list of 1
- Guiding modifier: Enabled state mask: MODIFIER_STATE_JUMP_DISABLED | MODIFIER_STATE_ZIPLINE_DISABLED | MODIFIER_STATE_DASH_DISABLED to MODIFIER_STATE_JUMP_DISABLED | MODIFIER_STATE_ZIPLINE_DISABLED | MODIFIER_STATE_DASH_DISABLED | MODIFIER_STATE_AIR_JUMPS_DISABLED
- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Rain of Arrows:

- In air modifier: Enabled state mask: MODIFIER_STATE_DISABLE_AIR_SPREAD_PENALTY | MODIFIER_STATE_UNLIMITED_AIR_DASHES to MODIFIER_STATE_DISABLE_AIR_SPREAD_PENALTY | MODIFIER_STATE_UNLIMITED_AIR_DASHES | MODIFIER_STATE_FLYING
- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Spirit Snare:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Update page: https://sigilmods.app/patches/2026-09-29-6711

## 16 September 2026, build 6694 (nerfed)

Rain of Arrows:

- Move Speed (upgrade 1): 30% to 24%

Spirit Snare:

- Move Speed: 30% to 24%

Update page: https://sigilmods.app/patches/2026-09-16-6694

## 30 June 2026, build 6601 (nerfed)

Guided Owl cooldown rises from 110s to 125s and spirit per kill drops from 10 to 8. Rain of Arrows cooldown rises from 23s to 25s.

Base stats:

- Level info: 38 values changed

Guided Owl:

- Cooldown: 110s to 125s
- Spirit Power Per Kill: 10 to 8
- Cooldown (upgrade 2): -45s to -40s

Rain of Arrows:

- Cooldown: 23s to 25s

Shared with most heroes:

- Health per boon: 40 to 38

Update page: https://sigilmods.app/patches/2026-06-30-6601

## 11 June 2026, build 6572 (nerfed)

Gun cycle slows from 0.5775 to 0.6, bullet growth drops from 1.001 to 0.85, and Rain of Arrows cooldown rises from 22s to 23s.

Base stats:

- Bullet damage per boon: 1.001 to 0.85

Weapon:

- Time between shots: 0.5775s to 0.6s

Rain of Arrows:

- Cooldown: 22s to 23s
- Cooldown (upgrade 2): -13s to -12s

Update page: https://sigilmods.app/patches/2026-06-11-6572

## 3 June 2026, build 6541 (adjusted)

Base stats:

- Purchase bonuses: E item slot type weapon mod 1: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 2: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 3: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 4: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 5: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE

Rain of Arrows:

- Ability properties: Weapon damage bonus: Provided property type: MODIFIER_VALUE_ATTACK_DAMAGE_ADDITIVE_ONLY to MODIFIER_VALUE_FLAT_BULLET_DAMAGE_POST_SCALE

Spirit Snare:

- Ability properties: Bullet armor reduction: Provided property type: MODIFIER_VALUE_BULLET_ARMOR_DAMAGE_RESIST_REDUCTION to MODIFIER_VALUE_BULLET_AND_MELEE_RESIST_REDUCTION

Update page: https://sigilmods.app/patches/2026-06-03-6541

## 22 May 2026, build 6514 (adjusted)

Rain of Arrows has many value changes in the data that cannot be read cleanly. Net effect is unclear from the numbers given.

Base stats:

- Map mod cost bonuses: 60 values changed

Rain of Arrows:

- Ability upgrades 1: Property upgrades: ability cooldown: bonus -14.0, property name AbilityCooldown to removed
- Ability upgrades 1: Property upgrades: slow duration: none to bonus 1.5, property name SlowDuration
- Ability upgrades 1: Property upgrades: slow percent: none to bonus 30, property name SlowPercent
- Ability upgrades 1: Property upgrades: weapon damage bonus: none to bonus 3, property name WeaponDamageBonus
- Ability upgrades 2: Property upgrades: ability cooldown: none to bonus -13.0, property name AbilityCooldown
- Ability upgrades 2: Property upgrades: slow duration: bonus 1.5, property name SlowDuration to removed
- Ability upgrades 2: Property upgrades: slow percent: bonus 40, property name SlowPercent to removed
- Ability upgrades 2: Property upgrades: weapon damage bonus: bonus 5, property name WeaponDamageBonus to removed
- Air Jump/Dash Distance: -9% to 25%
- Air speed max: 161.417 to 261.417
- Cast Delay: 0.5s to 0.2s
- Cooldown: 30s to 22s
- Duration: 7s to 4s
- Fall speed max: 15 to 25
- In air modifier: Auto register modifier value from ability property name: BonusStamina
- Weapon Damage: 4 to 3
- Cooldown (upgrade 1): -14s to removed
- Move Speed (upgrade 1): none to 30%
- Slow Duration (upgrade 1): none to 1.5s
- Weapon Damage (upgrade 1): none to 3
- Cooldown (upgrade 2): none to -13s
- Move Speed (upgrade 2): 40% to removed
- Slow Duration (upgrade 2): 1.5s to removed
- Weapon Damage (upgrade 2): 5 to removed

Shared with most heroes:

- Health per boon: 43 to 40
- Max health: 790 to 780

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

- Health per boon: 50 to 43

Update page: https://sigilmods.app/patches/2026-04-30-6468

## 10 April 2026, build 6444 (buffed)

Base stats:

- Spirit power per boon: 1.1 to 1.6

Charged Shot:

- Behaviour flag: dont interrupt slide on cast: off to on

Guided Owl:

- Base projectile speed: 700 to 590.551
- Channel Duration: 18s to 20s
- Max projectile speed: 1400 to 1417.32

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

## 6 March 2026, build 6359 (adjusted)

Guided Owl:

- Fade hold time: none to 0.2
- Fade in: none to 0.1
- Fade out: none to 0.1
- Fade to black time: 0.3 to removed

Update page: https://sigilmods.app/patches/2026-03-06-6359

## 19 February 2026, build 6329 (adjusted)

Item draft weight block cleared to null. No stat value changed, so combat numbers are the same.

Base stats:

- Item draft weights: block of 176 values to removed

Update page: https://sigilmods.app/patches/2026-02-19-6329

## 5 February 2026, build 6245 (adjusted)

Base stats:

- Item draft weights: Upgrade mystic reverb: none to 2.4
- Item draft weights: Upgrade tech bleed: 2.4 to removed

Update page: https://sigilmods.app/patches/2026-02-05-6245

## 30 January 2026, build 6211 (buffed)

Base stats:

- Item draft weights: Upgrade acolytes glove: 2.2 to 1
- Item draft weights: Upgrade blitz bullets: 2.4 to 1
- Item draft weights: Upgrade boxing glove: 2.2 to 1
- Item draft weights: Upgrade bulletshredimbue: 1 to 2.4
- Item draft weights: Upgrade burst fire: 2.4 to 1
- Item draft weights: Upgrade crushing fists: 2.2 to 1
- Item draft weights: Upgrade glass cannon: 2.4 to 1
- Item draft weights: Upgrade health stealing magic: 1 to 2.4
- Item draft weights: Upgrade infuser: 1 to 2.4
- Item draft weights: Upgrade kinetic sash: 2.4 to 1
- Item draft weights: Upgrade lifestrike gauntlets: 2.2 to 1
- Item draft weights: Upgrade long range: 2.4 to 1
- Item draft weights: Upgrade magic slow: 1 to 2.4
- Item draft weights: Upgrade melee charge: 2.2 to 1
- Item draft weights: Upgrade mystic regeneration: 1 to 2.4
- Item draft weights: Upgrade resonant healing: 1 to 2.4
- Item draft weights: Upgrade self bubble: 1 to 2.4
- Item draft weights: Upgrade sharpshooter: 2.4 to 1
- Item draft weights: Upgrade spirit snatch: 2.2 to 1
- Item draft weights: Upgrade surging power: 2.4 to 1
- Item draft weights: Upgrade warp stone: 1 to 2.4

Charged Shot:

- Air speed max: 150 to 161.417

Guided Owl:

- Cooldown: 120s to 110s
- Spirit Power Per Kill: 8 to 10

Rain of Arrows:

- Air speed max: 150 to 161.417

Spirit Snare:

- Lifetime: 20s to 22s

Update page: https://sigilmods.app/patches/2026-01-30-6211

## 26 January 2026, build 6169 (adjusted)

Melee target flag change only; the new flag text is cut off, so the impact can't be confirmed.

Melee:

- Ability target flags: CITADEL_UNIT_TARGET_FLAG_PENETRATE_INVULNERABLE to CITADEL_UNIT_TARGET_FLAG_PENETRATE_INVULNERABLE | CITADEL_UNIT_TARGET_FLAG_ALLOW_SMALL_DEPLOYABLES

Update page: https://sigilmods.app/patches/2026-01-26-6169

## 23 January 2026, build 6146 (adjusted)

Base stats:

- Item draft weights: Upgrade ability refresher: 1 to 2.4
- Item draft weights: Upgrade aprounds: 2.4 to 1
- Item draft weights: Upgrade arcane surge: 1 to 2.4
- Item draft weights: Upgrade critshot: 2.4 to 1
- Item draft weights: Upgrade escalating exposure: 1 to 2.4
- Item draft weights: Upgrade headhunter: 2.4 to 1
- Item draft weights: Upgrade headshot booster: 2.4 to 1
- Item draft weights: Upgrade hollow point rounds: 2.4 to 1
- Item draft weights: Upgrade magic vulnerability: 1 to 2.4
- Item draft weights: Upgrade rechargingbullets: 1 to 2.4
- Item draft weights: Upgrade slowing bullets: 2.4 to 1
- Item draft weights: Upgrade tech range: 1 to 2.4
- Item draft weights: Upgrade thermal detonator: 1 to 2.4
- Item draft weights: Upgrade ultimate burst: 1 to 2.4
- Item draft weights: Upgrade vampire: 2.4 to 1
- Item draft weights: Upgrade warp stone: 2.4 to 1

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

Charged Shot:

- Ability properties: Ability charges: Disable value: 0 to -1
- Ag2 cast completed action: none to charged_shot_cast_completed
- Ag2 casting action: none to charged_shot_casting
- Ag2 channeling action: none to charged_shot_channeling
- Weapon info: Zoom fov relative: none to -40

Guided Owl:

- Ability properties: Ability charges: Disable value: 0 to -1
- Ag2 cast completed action: none to guided_arrow_cast_completed
- Ag2 casting action: none to guided_arrow_casting
- Ag2 channeling action: none to guided_arrow_channeling
- Behaviour flag: can cancel during cast delay: on to off

Rain of Arrows:

- Ability properties: Ability charges: Disable value: 0 to -1
- Ag2 cast completed action: none to power_jump_cast_completed
- Ag2 casting action: none to power_jump_casting
- Ag2 channeling action: none to power_jump_channeling
- In air modifier: Ag2 hero state: none to param name power_jump

Spirit Snare:

- Ability properties: Ability charges: Disable value: 0 to -1
- Ag2 cast completed action: none to throw_completed
- Ag2 casting action: none to spirit_snare_casting
- Ag2 channeling action: none to spirit_snare_channeling

Update page: https://sigilmods.app/patches/2026-01-22-6127

## 20 January 2026, build 6104 (adjusted)

Only base stat values removed, with no replacement shown, so the real effect cannot be read from the notes.

Base stats:

- Collision height: 80 to removed
- Collision radius: 20 to removed
- Step height: 32 to removed

Update page: https://sigilmods.app/patches/2026-01-20-6104

## 29 December 2025, build 6067 (adjusted)

Rain of Arrows:

- Ability properties: Evasion percent: Provided property type: none to MODIFIER_VALUE_BULLET_EVASION
- Ability properties: Evasion percent: Stats usage flags: none to ConditionallyApplied

Update page: https://sigilmods.app/patches/2025-12-29-6067

## 29 December 2025, build 6064 (buffed)

Guided Owl:

- Channel Duration: 16s to 18s
- Spirit Power Per Kill: 5 to 8
- Damage (upgrade 1): 81 to 85

Rain of Arrows:

- Ability upgrades 3: Property upgrades: evasion percent: none to bonus 30, property name EvasionPercent
- Cooldown: 35s to 30s
- In air modifier: Auto register modifier value from ability property name: EvasionPercent
- Bullet Evasion (upgrade 3): none to 30%

Shared with most heroes:

- Stamina cooldown: 4.545s to 4.5s

Update page: https://sigilmods.app/patches/2025-12-29-6064

## 17 December 2025, build 6056 (changed)

Shared with most heroes:

- Stamina cooldown: 5s to 4.545s

Update page: https://sigilmods.app/patches/2025-12-17-6056

## 16 December 2025, build 6044 (nerfed)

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
- Move speed spirit scaling: 0.014 to 0.0084

Shared with most heroes:

- Sprint speed: 2m/s to 1.6m/s

Update page: https://sigilmods.app/patches/2025-12-16-6044

## 23 November 2025, build 6008 (changed)

Shared with most heroes:

- Max health: 700 to 750

Update page: https://sigilmods.app/patches/2025-11-23-6008

## 22 November 2025, build 6001 (nerfed)

Bullet damage 24.75 to 23.51 (-5%). Lower per-shot damage hurts her burst windows where the gun finishes kills.

Weapon:

- Bullet damage: 24.75 to 23.51

Shared with most heroes:

- Stamina cooldown: 5.263s to 5s

Update page: https://sigilmods.app/patches/2025-11-22-6001

## 21 November 2025, build 5983 (nerfed)

Charged Shot headshot multiplier drops from 1.8 to 1.65 and its damage from 60 to 54. Guided Owl damage drops from 90 to 81.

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

Charged Shot:

- Headshot multiplier (far): 1.8x to 1.65x
- Headshot multiplier (near): 1.8x to 1.65x
- Damage (upgrade 2): 60 to 54

Guided Owl:

- Damage (upgrade 1): 90 to 81

Shared with most heroes:

- Bullet damage per boon: 0.91 to 1.001
- Stamina cooldown: 5s to 5.263s
- Bullet damage: 22.5 to 24.75

Update page: https://sigilmods.app/patches/2025-11-21-5983

## 2 October 2025, build 5922 (adjusted)

Spirit Snare:

- M projectile info: Bullet only trigger radius: none to 60

Update page: https://sigilmods.app/patches/2025-10-02-5922

## 2 October 2025, build 5920 (nerfed)

Charged Shot damage spirit scaling 1.116 to 1 cuts his main burst at every stage, including upgrade 3.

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

Charged Shot:

- Damage spirit scaling: 1.116 to 1
- Damage spirit scaling (upgrade 3): 1.116 to 1

Update page: https://sigilmods.app/patches/2025-10-02-5920

## 4 September 2025, build 5902 (buffed)

Bullet damage spirit scaling rises 0.07 to 0.08, a modest gain; the Spirit Snare value rework is not quantified in the data.

Base stats:

- Bullet damage spirit scaling: 0.07 to 0.08

Spirit Snare:

- Ability upgrades 2: Property upgrades: bullet armor reduction: none to bonus -15, property name BulletArmorReduction
- Ability upgrades 2: Property upgrades: debuff duration: none to bonus 10, property name DebuffDuration
- Ability upgrades 2: Property upgrades: tether duration: bonus 0.75, property name TetherDuration to removed
- Ability upgrades 3: Property upgrades: bullet vulnerbility: bonus 30, property name BulletVulnerbility to removed
- Ability upgrades 3: Property upgrades: debuff duration: bonus 10, property name DebuffDuration to removed
- Ability upgrades 3: Property upgrades: radius: none to bonus 1.5m, property name Radius
- Ability upgrades 3: Property upgrades: tether duration: none to bonus 1, property name TetherDuration
- Debuff modifier: Auto register modifier value from ability property name: none to BulletArmorReduction
- Tether Duration: 2s to 2.25s
- Bullet Resist (upgrade 2): none to -15%
- Debuff Duration (upgrade 2): none to 10s
- Tether Duration (upgrade 2): 0.75s to removed
- Bullet Damage Amp (upgrade 3): 30% to removed
- Debuff Duration (upgrade 3): 10s to removed
- Radius (upgrade 3): none to 1.5m
- Tether Duration (upgrade 3): none to 1s

Update page: https://sigilmods.app/patches/2025-09-04-5902

## 22 August 2025, build 5818 (adjusted)

Melee:

- Ability type: EAbilityType_Weapon to EAbilityType_Melee

Update page: https://sigilmods.app/patches/2025-08-22-5818

## 18 August 2025, build 5747 (nerfed)

Base stats:

- Hero tags: none to #Citadel_Orion_HeroTag_1, #Citadel_Orion_HeroTag_2, #Citadel_Orion_HeroTag_3
- Hero type: none to ECitadelHeroType_Marksman
- Prerelease only: none to no

Weapon:

- Back dash dodge dist: 55 to 50
- Bullet speed: none to 10000
- Bullet speed: none to 19500
- Side dash dodge dist: 50 to 45
- Spread (standing): 1 to 1.5
- Weapon info: Aiming move spread penalty: 0.0, 0.15 to removed
- Weapon info: Bullet speed curve: block of 4 values to removed
- Weapon info: Bullet speed curve: block of 4 values to removed
- Weapon info: Standing move spread penalty: 0.0, 0.8 to removed
- Weapon info: Standing shoot spread penalty: 0.0, 1.8 to removed

Charged Shot:

- Ability properties: Damage: Is ability damage property: none to yes
- Bullet speed: none to 8000
- Weapon info: Bullet speed curve: block of 4 values to removed

Guided Owl:

- Ability properties: Damage: Is ability damage property: none to yes
- Bullet speed: none to 10000
- Weapon info: Bullet speed curve: block of 4 values to removed

Rain of Arrows:

- Bullet speed: none to 10000
- Weapon info: Bullet speed curve: block of 4 values to removed

Spirit Snare:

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

Charged Shot:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Guided Owl:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Rain of Arrows:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Spirit Snare:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Update page: https://sigilmods.app/patches/2025-08-01-5714

## 29 July 2025, build 5706 (buffed)

Guided Owl cooldown 135s to 120s, Spirit Snare tether 1.75s to 2s and Charged Shot move speed 70% to 75% give a stronger kit.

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

Charged Shot:

- Move speed while shooting: 70% to 75%

Guided Owl:

- Cooldown: 135s to 120s

Spirit Snare:

- Tether Duration: 1.75s to 2s

Shared with most heroes:

- Light melee damage: 63 to 50

Update page: https://sigilmods.app/patches/2025-07-29-5706

## 4 July 2025, build 5688 (nerfed)

Guided Owl cooldown 125s to 135s and damage 250 to 230; Charged Shot 90 to 80. Both main damage sources drop at once.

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

- Time between shots: 0.55s to 0.5775s

Charged Shot:

- Boss damage scale: 0.7 to 1
- Damage: 90 to 80
- Damage (upgrade 2): 65 to 60

Guided Owl:

- Boss damage scale: 0.7 to 1
- Cooldown: 125s to 135s
- Damage: 250 to 230
- Damage (upgrade 1): 100 to 90
- Cooldown (upgrade 2): -50s to -45s

Rain of Arrows:

- Boss damage scale: 0.7 to 1

Spirit Snare:

- Boss damage scale: 0.7 to 1
- Damage: 30 to 25

Shared with most heroes:

- Spirit power per boon: 1.25 to 1.1

Update page: https://sigilmods.app/patches/2025-07-04-5688

## 17 June 2025, build 5668 (nerfed)

Charged Shot headshot multiplier 1.9 to 1.8 on near and far. Boss damage scale rises to 0.7, a small offset.

Base stats:

- Level info: 48 values changed

Weapon:

- Headshot multiplier (far): 1.9x to 1.8x
- Headshot multiplier (near): 1.9x to 1.8x

Charged Shot:

- Boss damage scale: 0.6 to 0.7
- Headshot multiplier (far): 1.9x to 1.8x
- Headshot multiplier (near): 1.9x to 1.8x

Guided Owl:

- Boss damage scale: 0.6 to 0.7

Rain of Arrows:

- Boss damage scale: 0.6 to 0.7

Spirit Snare:

- Boss damage scale: 0.6 to 0.7

Shared with most heroes:

- Bullet damage per boon: 1.458 to 0.91
- Health per boon: 60 to 38
- Melee damage per boon: 2.53 to 1.58
- Spirit power per boon: 2 to 1.25

Update page: https://sigilmods.app/patches/2025-06-17-5668

## 27 May 2025, build 5648 (buffed)

Guided Owl channel rises 14s to 16s and its cooldown drops 127s to 125s; Spirit Snare radius also grows 6.2m to 6.5m.

Base stats:

- Level info 26: Use standard upgrade: no to yes

Guided Owl:

- Channel Duration: 14s to 16s
- Cooldown: 127s to 125s
- Cooldown (upgrade 2): -47s to -50s

Spirit Snare:

- Radius: 6.2m to 6.5m

Update page: https://sigilmods.app/patches/2025-05-27-5648

## 21 May 2025, build 5636 (changed)

Shared with most heroes:

- Melee damage per boon: 2.6714 to 2.53

Update page: https://sigilmods.app/patches/2025-05-21-5636

## 19 May 2025, build 5624 (buffed)

Boss damage scale rises 0.5 to 0.6 on Charged Shot, Guided Owl, Rain of Arrows and Spirit Snare; boss fights only.

Charged Shot:

- Boss damage scale: 0.5 to 0.6

Guided Owl:

- Boss damage scale: 0.5 to 0.6

Rain of Arrows:

- Boss damage scale: 0.5 to 0.6

Spirit Snare:

- Boss damage scale: 0.5 to 0.6

Update page: https://sigilmods.app/patches/2025-05-19-5624

## 11 May 2025, build 5583 (nerfed)

Charged Shot damage scaling drops 1.2 to 1.116 at base and upgrade 3, and Guided Owl scaling falls 1.008 to 0.9374.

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

Charged Shot:

- Damage spirit scaling: 1.2 to 1.116
- Damage spirit scaling (upgrade 3): 1.2 to 1.116

Guided Owl:

- Damage spirit scaling: 1.008 to 0.9374

Update page: https://sigilmods.app/patches/2025-05-11-5583

## 8 May 2025, build 5571 (adjusted)

Guided Owl:

- Kill check modifier: Caster counts as assister: none to no

Update page: https://sigilmods.app/patches/2025-05-08-5571

## 8 May 2025, build 5568 (adjusted)

Charged Shot:

- Ability target types: CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_GOLD_ORBS | CITADEL_UNIT_TARGET_ABILLITY_TRIGGER to CITADEL_UNIT_TARGET_MINION_FRIENDLY | CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_GOLD_ORBS | CITADEL_UNIT_TARGET_ABILLITY_TRIGGER

Update page: https://sigilmods.app/patches/2025-05-08-5568

## 8 May 2025, build 5554 (nerfed)

Bullet damage spirit scaling 0.12 to 0.07 and Rain of Arrows lifesteal 40% to 30% at upgrade 3 cut his spirit and sustain.

Base stats:

- Bullet damage spirit scaling: 0.12 to 0.07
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

Charged Shot:

- Behaviour flag: dont trigger spell block: on to off
- Weapon info: Bullet whiz distance: 150 to 80
- Damage spirit scaling (upgrade 3): 1.3 to 1.2

Guided Owl:

- Kill check modifier: Debuff type: none to MODIFIER_DEBUFF_NO

Rain of Arrows:

- Bullet Lifesteal (upgrade 3): 40% to 30%
- Spirit Lifesteal (upgrade 3): 40% to 30%

Shared with most heroes:

- Health per boon: 29 to 60
- Max health: 550 to 700

Update page: https://sigilmods.app/patches/2025-05-08-5554

## 17 April 2025, build 5530 (nerfed)

Base stats:

- Health regen: 2.5/s to 1.5/s
- Move speed spirit scaling: 0.025 to 0.014

Charged Shot:

- Damage: 100 to 90
- Damage spirit scaling: 1.6 to 1.2
- Damage spirit scaling (upgrade 3): 0.9173 to 1.3

Update page: https://sigilmods.app/patches/2025-04-17-5530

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

Charged Shot:

- Cancel ability key: +in_cancel_ability to removed

Guided Owl:

- Cancel ability key: +in_cancel_ability to removed

Rain of Arrows:

- Cancel ability key: +in_cancel_ability to removed
- Power jump modifier: Enabled state mask: MODIFIER_STATE_ZIPLINE_DISABLED | MODIFIER_STATE_JUMP_DISABLED to MODIFIER_STATE_ABILITY_MOVEMENT | MODIFIER_STATE_ZIPLINE_DISABLED | MODIFIER_STATE_JUMP_DISABLED

Spirit Snare:

- Cancel ability key: +in_cancel_ability to removed

Shared with most heroes:

- Sprint speed: 0.5m/s to 1m/s

Update page: https://sigilmods.app/patches/2025-02-25-5496

## 28 January 2025, build 5481 (adjusted)

Weapon:

- Boss damage scale: none to 1

Charged Shot:

- Boss damage scale: none to 0.5

Guided Owl:

- Boss damage scale: none to 0.5

Rain of Arrows:

- Boss damage scale: none to 0.5

Spirit Snare:

- Boss damage scale: none to 0.5

Update page: https://sigilmods.app/patches/2025-01-28-5481

## 27 January 2025, build 5477 (buffed)

Charged Shot:

- Boss damage percent: 25 to removed

Spirit Snare:

- Cooldown: 37s to 34s
- Tether Duration (upgrade 2): 0.5s to 0.75s

Update page: https://sigilmods.app/patches/2025-01-27-5477

## 19 January 2025, build 5474 (changed)

Shared with most heroes:

- Bullet damage per boon: 1.62 to 1.458
- Bullet damage: 25 to 22.5

Update page: https://sigilmods.app/patches/2025-01-19-5474

## 17 January 2025, build 5458 (adjusted)

Base stats:

- Seasonal bodygroup: hat to removed

Update page: https://sigilmods.app/patches/2025-01-17-5458

## 17 December 2024, build 5437 (adjusted)

Base stats:

- Seasonal bodygroup: none to hat

Update page: https://sigilmods.app/patches/2024-12-17-5437

## 14 December 2024, build 5433 (adjusted)

Immobilizing Trap and Rain of Arrows have value edits and a removed slow modifier, with no clear net direction.

Weapon:

- Ability properties: Melee damage taken scale: Stats usage flags: none to ConditionallyApplied
- Ability properties: Melee damage taken scale: Usage flags: APUsageFlag_ModifierConditional to removed

Charged Shot:

- Ability target types: CITADEL_UNIT_TARGET_ALL_ENEMY to CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_GOLD_ORBS | CITADEL_UNIT_TARGET_ABILLITY_TRIGGER

Guided Owl:

- Ability properties: Bonus tech power per kill: Provided property type: MODIFIER_VALUE_TECH_POWER to removed
- Ability properties: Bonus tech power per kill: Usage flags: APUsageFlag_ModifierConditional to removed
- Behaviour flag: deactivate crouch toggle on cast: off to on

Immobilizing Trap:

- Ability properties: Slow percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Slow percent: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability upgrades 2: Property upgrades: slow duration: bonus 1, property name SlowDuration to removed
- Charged shot hit radius scale: none to 30
- Removed modifier: containment victim (tether modifier)
- Removed modifier: slow base (slow modifier)
- Skip frames: none to 6
- Slow Duration: 3.5s to removed
- Tether Duration: 1.5s to 1.75s
- Slow Duration (upgrade 2): 1s to removed
- Tether Duration (upgrade 2): 1s to 0.5s

Rain of Arrows:

- Ability properties: Air move increase percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Air move increase percent: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Bullet lifesteal percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Bullet lifesteal percent: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Slow percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Slow percent: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Tech lifesteal percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Tech lifesteal percent: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Weapon damage bonus: Stats usage flags: none to ConditionallyApplied
- Ability properties: Weapon damage bonus: Usage flags: APUsageFlag_ModifierConditional to removed
- Behaviour flag: deactivate crouch toggle on cast: off to on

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

Base stats:

- Boon count per boon: none to 1
- Health per boon: 27 to 29

Weapon:

- Bullet damage: 24 to 25

Immobilizing Trap:

- Ability upgrades 2: Property upgrades: tether duration: none to bonus 1, property name TetherDuration
- Immobilize Duration: 1.25s to removed
- Movement Slow: 50% to 30%
- New modifier: containment victim (tether modifier)
- Radius: 6m to 6.2m
- Removed modifier: immobilize trap immobilize (trap modifier)
- Slow Duration: 1s to 3.5s
- Tether Duration: none to 1.5s
- Tether radius: none to 6m
- Cooldown (upgrade 1): -19s to -20s
- Slow Duration (upgrade 2): 2s to 1s
- Tether Duration (upgrade 2): none to 1s

Rain of Arrows:

- Bullet Lifesteal (upgrade 3): 50% to 40%
- Spirit Lifesteal (upgrade 3): 50% to 40%

Update page: https://sigilmods.app/patches/2024-11-21-5375

## 7 November 2024, build 5339 (adjusted)

Base stats:

- Bullet damage per boon: 1.4143 to 1.62

Weapon:

- Bullet damage: 27 to 24
- Falloff end range: 2264 to 2125.98
- Falloff start range: 866 to 708.661

Rain of Arrows:

- Air Jump/Dash Distance: 30% to -9%

Update page: https://sigilmods.app/patches/2024-11-07-5339

## 1 November 2024, build 5318 (nerfed)

Bullet damage 30.25 to 27 and spirit move speed scaling 0.032 to 0.025 cut both his gun damage and his mobility.

Base stats:

- Move speed spirit scaling: 0.032 to 0.025

Weapon:

- Bullet damage: 30.25 to 27

Update page: https://sigilmods.app/patches/2024-11-01-5318

## 27 October 2024, build 5313 (nerfed)

Bullet damage spirit scaling 0.13 to 0.12 and move speed spirit scaling 0.04 to 0.032 reduce scaling from items at every stage.

Base stats:

- Bullet damage spirit scaling: 0.13 to 0.12
- Move speed spirit scaling: 0.04 to 0.032

Update page: https://sigilmods.app/patches/2024-10-27-5313

## 25 October 2024, build 5309 (adjusted)

Rain of Arrows alt-cast is enabled, adding a casting option. No numbers shown, so the net effect on strength is unclear.

Rain of Arrows:

- Behaviour flag: allow alt cast: off to on

Update page: https://sigilmods.app/patches/2024-10-25-5309

## 24 October 2024, build 5300 (nerfed)

Rain of Arrows can no longer be self cast (allow self cast on to off), removing a niche positioning option.

Rain of Arrows:

- Behaviour flag: allow self cast: on to off

Update page: https://sigilmods.app/patches/2024-10-24-5300

## 24 October 2024, build 5297 (buffed)

Spirit bullet scaling 0.1 to 0.13 and health regen 2 to 2.5 add damage and sustain; Rain of Arrows gains 30% air dash distance.

Base stats:

- Bullet damage spirit scaling: 0.1 to 0.13
- Health regen: 2/s to 2.5/s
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
- Move speed spirit scaling: none to 0.04
- Scaling stats: E max move speed: none to scaling stat ETechPower, scale 0.04

Rain of Arrows:

- Air Jump/Dash Distance: none to 30%
- In air modifier: Auto register modifier value from ability property name: AirMoveIncreasePercent

Update page: https://sigilmods.app/patches/2024-10-24-5297

## 11 October 2024, build 5259 (adjusted)

Guided Owl:

- Behaviour flag: require ability button to cancel: on to off

Update page: https://sigilmods.app/patches/2024-10-11-5259

## 11 October 2024, build 5257 (adjusted)

Removes the air spread penalty for Rain of Arrows, but Power Jump now disables jump and zipline. Truncated data limits the read.

Rain of Arrows:

- In air modifier: Enabled state mask: MODIFIER_STATE_ZIPLINE_DISABLED | MODIFIER_STATE_JUMP_DISABLED | MODIFIER_STATE_DISABLE_AIR_SPREAD_PENALTY | MODIFIER_STATE_UNLIMITED_AIR_DASHES to MODIFIER_STATE_DISABLE_AIR_SPREAD_PENALTY | MODIFIER_STATE_UNLIMITED_AIR_DASHES
- Power jump modifier: Enabled state mask: none to MODIFIER_STATE_ZIPLINE_DISABLED | MODIFIER_STATE_JUMP_DISABLED

Update page: https://sigilmods.app/patches/2024-10-11-5257

## 10 October 2024, build 5247 (adjusted)

Base stats:

- Bullet damage spirit scaling: none to 0.1
- Fire rate spirit scaling: 0.25 to removed
- Headshot damage bonus: none to 1x
- Move speed spirit scaling: 0.04 to removed
- Rounds per second spirit scaling: 0.0063 to removed
- Scaling stats: E bullet damage: none to scaling stat ETechPower, scale 0.1
- Scaling stats: E fire rate: scaling stat ETechPower, scale 0.25 to removed
- Scaling stats: E max move speed: scaling stat ETechPower, scale 0.04 to removed
- Scaling stats: E rounds per second: scaling stat ETechPower, scale 0.00625 to removed
- Stamina: 3 to 4

Weapon:

- Bullet damage: 24.75 to 30.25
- Time between shots: 0.45s to 0.55s

Guided Owl:

- Behaviour flag: require ability button to cancel: off to on
- Kill check window: 3 to 4
- World collide grace window: none to 0.5

Immobilizing Trap:

- Removed modifier: trap dot modifier (dot modifier)

Rain of Arrows:

- Alt jump speed: 10 to 12
- Fall speed max: 30 to 15

Shared with most heroes:

- Move speed: 6m/s to 6.3m/s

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
- Bullet damage: 22 to 24.75
- Time between shots: 0.4s to 0.45s

Charged Shot:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_CHANNELLED | CITADEL_ABILITY_BEHAVIOR_PROJECTILE | CITADEL_ABILITY_BEHAVIOR_DONT_TRIGGER_SPELL_... to removed
- Behaviour flag: channelled: off to on
- Behaviour flag: displays damage impact: off to on
- Behaviour flag: dont trigger spell block: off to on
- Behaviour flag: no target: off to on
- Behaviour flag: projectile: off to on

Guided Owl:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_CHANNELLED | CITADEL_ABILITY_BEHAVIOR_PROJECTILE | CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMP... to removed
- Behaviour flag: can cancel during cast delay: off to on
- Behaviour flag: channelled: off to on
- Behaviour flag: displays damage impact: off to on
- Behaviour flag: no target: off to on
- Behaviour flag: projectile: off to on
- Kill check window: none to 3
- New modifier: killcheck modifier (kill check modifier)
- Removed modifier: slow (debuff modifier)

Immobilizing Trap:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_PROJECTILE | CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVIOR_PREVENT_TRAINING_BOT_USAGE to removed
- Behaviour flag: can set quick cast: off to on
- Behaviour flag: displays damage impact: off to on
- Behaviour flag: prevent training bot usage: off to on
- Behaviour flag: projectile: off to on

Rain of Arrows:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_INPUT_DIRECTIONAL_2D | CITADEL_ABILITY_BEHAVIOR_MOVEMENT to removed
- Alt jump speed: none to 10
- Behaviour flag: allow self cast: off to on
- Behaviour flag: input directional 2d: off to on
- Behaviour flag: movement: off to on
- Behaviour flag: no target: off to on

Shared with most heroes:

- Bullet damage per boon: 1.8 to 1.4143
- Melee damage per boon: 3.4 to 2.6714

Update page: https://sigilmods.app/patches/2024-09-26-5201

## 13 September 2024, build 5145 (adjusted)

Guided Owl:

- Guiding modifier: Enabled state mask: none to MODIFIER_STATE_JUMP_DISABLED | MODIFIER_STATE_ZIPLINE_DISABLED | MODIFIER_STATE_DASH_DISABLED

Rain of Arrows:

- In air modifier: Enabled state mask: MODIFIER_STATE_JUMP_DISABLED | MODIFIER_STATE_DISABLE_AIR_SPREAD_PENALTY | MODIFIER_STATE_UNLIMITED_AIR_DASHES to MODIFIER_STATE_ZIPLINE_DISABLED | MODIFIER_STATE_JUMP_DISABLED | MODIFIER_STATE_DISABLE_AIR_SPREAD_PENALTY | MODIFIER_STATE_UNLIMITED_AIR_DASHES

Update page: https://sigilmods.app/patches/2024-09-13-5145

## 12 September 2024, build 5136 (adjusted)

Bullet damage per boon 1.46 to 1.8 helps, but Rain of Arrows weapon damage 7 to 4 and Guided Owl 110s to 127s offset it.

Base stats:

- Bullet damage per boon: 1.46 to 1.8

Weapon:

- Cancel ability key: none to +in_cancel_ability
- Cancel ability key: none to +in_cancel_ability

Charged Shot:

- Cooldown: 16s to 17s

Guided Owl:

- Cooldown: 110s to 127s
- Cooldown (upgrade 2): -50s to -47s

Immobilizing Trap:

- Cooldown: 35s to 37s
- Cooldown (upgrade 1): -20s to -19s

Rain of Arrows:

- Cooldown: 33s to 35s
- Weapon Damage: 7 to 4
- Cooldown (upgrade 1): -15s to -14s
- Weapon Damage (upgrade 2): 7 to 5

Update page: https://sigilmods.app/patches/2024-09-12-5136

## 29 August 2024, build 5103 (adjusted)

Rain of Arrows air modifier mask reads the same before and after, so the data shows no actual change to play.

Rain of Arrows:

- In air modifier: Enabled state mask: MODIFIER_STATE_JUMP_DISABLED | MODIFIER_STATE_DISABLE_AIR_SPREAD_PENALTY | MODIFIER_STATE_ADDITIONAL_AIR_MOVES to MODIFIER_STATE_JUMP_DISABLED | MODIFIER_STATE_DISABLE_AIR_SPREAD_PENALTY | MODIFIER_STATE_UNLIMITED_AIR_DASHES

Update page: https://sigilmods.app/patches/2024-08-29-5103

## 29 August 2024, build 5100 (nerfed)

Immobilize Duration 2s to 1.25s, with a slow added in its place. Charged Shot damage 105 to 100 also drops.

Base stats:

- Bound abilities: E slot ability climb rope: none to citadel_ability_climb_rope
- Fire rate spirit scaling: none to 0.25
- Level info: 38 values changed
- Rounds per second spirit scaling: none to 0.0063
- Scaling stats: E fire rate: none to scaling stat ETechPower, scale 0.25
- Scaling stats: E rounds per second: none to scaling stat ETechPower, scale 0.00625

Charged Shot:

- Bullet radius: 26 to 24
- Damage: 105 to 100
- Damage (upgrade 2): 70 to 65

Immobilizing Trap:

- Ability upgrades 2: Property upgrades: immobilize duration: bonus 1, property name ImmobilizeDuration to removed
- Ability upgrades 2: Property upgrades: slow duration: none to bonus 2.0, property name SlowDuration
- Immobilize Duration: 2s to 1.25s
- Movement Slow: none to 50%
- New modifier: slow base (slow modifier)
- Slow Duration: none to 1s
- Immobilize Duration (upgrade 2): 1s to removed
- Slow Duration (upgrade 2): none to 2s

Rain of Arrows:

- In air modifier: Enabled state mask: MODIFIER_STATE_JUMP_DISABLED | MODIFIER_STATE_DISABLE_AIR_SPREAD_PENALTY to MODIFIER_STATE_JUMP_DISABLED | MODIFIER_STATE_DISABLE_AIR_SPREAD_PENALTY | MODIFIER_STATE_ADDITIONAL_AIR_MOVES

Update page: https://sigilmods.app/patches/2024-08-29-5100

## 15 August 2024, build 5059 (nerfed)

Charged Shot bullet radius shrinks from 29 to 26, making the arrow harder to land at range. No other numeric changes.

Base stats:

- Ability duration scale: none to 1
- Ability range scale: none to 1

Charged Shot:

- Bullet radius: 29 to 26
- Cancel ability key: +in_mantle to +in_cancel_ability

Guided Owl:

- Cancel ability key: +in_mantle to +in_cancel_ability

Immobilizing Trap:

- Cancel ability key: +in_mantle to +in_cancel_ability

Rain of Arrows:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_INPUT_DIRECTIONAL_2D to CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_INPUT_DIRECTIONAL_2D | CITADEL_ABILITY_BEHAVIOR_MOVEMENT
- Cancel ability key: +in_mantle to +in_cancel_ability
- In air modifier: Enabled state mask: MODIFIER_STATE_DISABLE_AIR_SPREAD_PENALTY to MODIFIER_STATE_JUMP_DISABLED | MODIFIER_STATE_DISABLE_AIR_SPREAD_PENALTY
- Interrupted by: silence movement abilites: on to off

Update page: https://sigilmods.app/patches/2024-08-15-5059

All updates: https://sigilmods.app/patches

---

Sigil is a fan project and is not affiliated with Valve. Deadlock, its game data and names are Valve's; values here are read from the game files as published.
