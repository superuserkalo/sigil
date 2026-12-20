# Bebop changes in every Deadlock patch

> Every Deadlock update that changed Bebop, newest first: 84 updates since 15 Aug 2024, each value old to new from the game files. Buffed in 20, nerfed in 21. Latest: 19 Dec 2026.

84 Deadlock updates changed Bebop between 15 August 2024 and 19 December 2026, read from the game files. The latest, build 6915, buffed Bebop.

## 19 December 2026, build 6915 (buffed)

Sticky Bomb bonus damage rises from 1% to 1.3% on hit and from 2.5% to 3.25% on kill, a modest damage increase.

Sticky Bomb:

- Ability properties: Bonus damage pct per player hit: Street brawl value: none to 1.3
- Ability properties: Bonus damage pct per player killed: Street brawl value: none to 3.25

Update page: https://sigilmods.app/patches/2026-12-19-6915

## 10 December 2026, build 6905 (buffed)

Base stats:

- Slippery accel resistance: none to 0.5

Sticky Bomb:

- New modifier: sticky bomb bonus damage (auto intrinsic modifiers)

Update page: https://sigilmods.app/patches/2026-12-10-6905

## 29 November 2026, build 6889 (buffed)

Weapon:

- Bullet damage: 4.98 to 5.18

Shared with most heroes:

- Max health: 805 to 830

Update page: https://sigilmods.app/patches/2026-11-29-6889

## 26 November 2026, build 6871 (buffed)

Health per boon 52 to 55 is a clear gain, only partly offset by the 8% cut to base health.

Base stats:

- Health per boon: 52 to 55

Shared with most heroes:

- Bullet damage per boon: 0.115 to 0.121
- Max health: 880 to 805

Update page: https://sigilmods.app/patches/2026-11-26-6871

## 30 October 2026, build 6826 (adjusted)

Melee:

- Ability target types: CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_TROPHY_ENEMY to CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_PICKUP_ENEMY

Update page: https://sigilmods.app/patches/2026-10-30-6826

## 20 October 2026, build 6801 (adjusted)

Melee:

- M projectile info: looping sound soundevent: to removed
- Projectile infos: none to block of 1 value

Exploding Uppercut:

- Buff modifier: Duration extendible: none to yes

Grapple Arm:

- M projectile info: block of 11 values to removed
- Projectile infos: none to block of 1 value

Sticky Bomb:

- M projectile info: block of 10 values to removed
- Projectile infos: none to block of 1 value
- Self buff modifier: Duration extendible: none to yes

Update page: https://sigilmods.app/patches/2026-10-20-6801

## 29 September 2026, build 6711 (adjusted)

Base stats:

- Assigned players only: no to removed
- Prerelease only: no to removed
- Purchase bonuses: block of 3 values to removed

Weapon:

- Weapon info: block of 62 values to removed
- Weapon infos: none to block of 1 value

Melee:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Exploding Uppercut:

- Melee lockout duration: none to 0.8
- Toss duration enemy: 1.1 to removed
- Toss duration friendly: 0.3 to removed
- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Grapple Arm:

- Ability target types: CITADEL_UNIT_TARGET_HERO | CITADEL_UNIT_TARGET_TROOPER_ENEMY to CITADEL_UNIT_TARGET_HERO | CITADEL_UNIT_TARGET_TROOPER_ENEMY | CITADEL_UNIT_TARGET_NEUTRAL
- Target modifier: Restriction modifier: Enabled state mask: MODIFIER_STATE_SILENCE_MOVEMENT_ABILITES | MODIFIER_STATE_MOVEMENT_ABILITY_RESTRICTED | MODIFIER_STATE_DASH_DISABLED | MODIFIER_STATE_SLOWED to MODIFIER_STATE_SILENCE_MOVEMENT_ABILITES | MODIFIER_STATE_MOVEMENT_ABILITY_ACTIVATION_RESTRICTED | MODIFIER_STATE_MOVEMENT_INPUT_DISABLED | MODIFIER_STATE_DA...
- Weapon info: block of 15 values to removed
- Weapon infos: none to block of 1 value

Hyper Beam:

- Weapon info: bullet speed 10000.0, bullets to fully claim orb 1 to removed
- Weapon infos: none to block of 1 value

Sticky Bomb:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Update page: https://sigilmods.app/patches/2026-09-29-6711

## 16 September 2026, build 6694 (adjusted)

Grapple Arm:

- Move Speed: 90% to 72%

Hyper Beam:

- Dash Distance: -40% to -36%
- Move Speed: 25% to 20%

Update page: https://sigilmods.app/patches/2026-09-16-6694

## 28 July 2026, build 6642 (buffed)

Dash rises from 0.7s to 0.72s as part of the slowest stamina bucket change, a small mobility improvement.

Base stats:

- Air dash duration: 0.49s to 0.51s
- Dash duration: 0.7s to 0.72s

Update page: https://sigilmods.app/patches/2026-07-28-6642

## 30 June 2026, build 6601 (nerfed)

Base stats:

- Health per boon: 55 to 52
- Level info: 38 values changed

Hyper Beam:

- Cooldown: 105s to 120s
- Cooldown (upgrade 1): -25s to -20s

Update page: https://sigilmods.app/patches/2026-06-30-6601

## 11 June 2026, build 6572 (buffed)

Exploding Uppercut:

- Missing HP Heal (upgrade 3): 17% to 18%

Sticky Bomb:

- Ability upgrades 3: Property upgrades: bonus fire rate: bonus 20, property name BonusFireRate to removed
- Ability upgrades 3: Property upgrades: status resistance percent: none to bonus 25, property name StatusResistancePercent
- Self buff modifier: Auto register modifier value from ability property name: BonusFireRate
- Self buff modifier: Auto register modifier value from ability property name: StatusResistancePercent
- Debuff Resist (upgrade 3): none to 25%
- Fire Rate (upgrade 3): 20% to removed
- Move Speed Duration (upgrade 3): 5s to 6s

Update page: https://sigilmods.app/patches/2026-06-11-6572

## 3 June 2026, build 6541 (adjusted)

Base stats:

- Purchase bonuses: E item slot type weapon mod 1: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 2: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 3: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 4: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 5: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE

Exploding Uppercut:

- Ability properties: Buff base weapon pct: Provided property type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE

Sticky Bomb:

- Ability properties: Outgoing damage percent: Provided property type: MODIFIER_VALUE_DAMAGE_PERCENT to MODIFIER_VALUE_ALL_DAMAGE_MULTIPLIER

Update page: https://sigilmods.app/patches/2026-06-03-6541

## 22 May 2026, build 6514 (adjusted)

Bullet damage per boon 0.139 to 0.115 is a real cut, partly offset by Sticky Bomb damage 75 to 85 at upgrade 2.

Base stats:

- Bullet damage per boon: 0.139 to 0.115
- Map mod cost bonuses: 60 values changed

Exploding Uppercut:

- Buff base weapon pct (upgrade 2): 40 to 30

Sticky Bomb:

- Damage (upgrade 2): 75 to 85

Shared with most heroes:

- Health per boon: 58 to 55
- Max health: 890 to 880

Update page: https://sigilmods.app/patches/2026-05-22-6514

## 30 April 2026, build 6468 (nerfed)

Bullet damage per boon falls from 0.154 to 0.139, weakening his scaling into the mid and late game.

Base stats:

- Bullet damage per boon: 0.154 to 0.139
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

- Health per boon: 65 to 58

Update page: https://sigilmods.app/patches/2026-04-30-6468

## 10 April 2026, build 6444 (buffed)

Weapon:

- No wind up time: 0.1 to 0.05
- Wind up time: 0.5s to 0.3s

Grapple Arm:

- Behaviour flag: dont interrupt slide on cast: off to on
- Damage scaling with light melee damage: none to 0.7

Sticky Bomb:

- Behaviour flag: allow self cast: off to on
- Radius: 10m to 8m
- Self damage percent: none to 20

Update page: https://sigilmods.app/patches/2026-04-10-6444

## 1 April 2026, build 6428 (adjusted)

Sticky Bomb:

- Kill check modifier: Attributes: none to MODIFIER_ATTRIBUTE_MULTIPLE

Update page: https://sigilmods.app/patches/2026-04-01-6428

## 25 March 2026, build 6413 (buffed)

Health regen rises from 1.5 to 2.5, a large jump in sustain that makes him harder to burst down between fights.

Base stats:

- Health regen: 1.5/s to 2.5/s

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

Hyper Beam:

- Ability properties: Ability channel time: Street brawl value: 7 to 6

Shared with most heroes:

- Health per boon: 60 to 65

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

- Health per boon: 52 to 60
- Max health: 850 to 890

Update page: https://sigilmods.app/patches/2026-03-10-6384

## 6 March 2026, build 6359 (adjusted)

Grapple Arm:

- Self modifier: Enabled state mask: MODIFIER_STATE_BUSY_WITH_ACTION to MODIFIER_STATE_CASTING_HOOK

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

## 4 February 2026, build 6236 (nerfed)

Sticky Bomb gets a longer fuse and duration, but a smaller radius, lower kill window and reduced spirit scaling. Net weaker bomb.

Base stats:

- Item draft weights: Upgrade lifestrike gauntlets: 2.2 to 1.8

Exploding Uppercut:

- Missing HP Heal (upgrade 3): 20% to 17%

Sticky Bomb:

- Duration: 3s to 3.5s
- Fuse Time: 3s to 3.5s
- Kill check window: 12 to 10
- Radius: 12m to 10m
- Sticky Bomb Damage spirit scaling: 0.002 to 0.0015
- Sticky Bomb Damage spirit scaling: 0.012 to 0.01

Update page: https://sigilmods.app/patches/2026-02-04-6236

## 2 February 2026, build 6228 (buffed)

Sticky Bomb:

- Ability target types: CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_TROOPER_FRIENDLY | CITADEL_UNIT_TARGET_HERO_FRIENDLY to CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_TROOPER_FRIENDLY | CITADEL_UNIT_TARGET_HERO_FRIENDLY | CITADEL_UNIT_TARGET_MINION_FRIENDLY
- Ability upgrades 3: Property upgrades: bonus fire rate: none to bonus 20, property name BonusFireRate
- Self buff modifier: Auto register modifier value from ability property name: BonusFireRate
- Sticky Bomb Damage spirit scaling: 0.0025 to 0.002
- Sticky Bomb Damage spirit scaling: 0.015 to 0.012
- Fire Rate (upgrade 3): none to 20%
- Move Speed Duration (upgrade 3): 3s to 5s

Update page: https://sigilmods.app/patches/2026-02-02-6228

## 2 February 2026, build 6224 (nerfed)

Sticky Bomb outgoing damage now applies only if imbued, so non-imbued bombs lose the intrinsic bonus they had before.

Base stats:

- Item draft weights: Upgrade boxing glove: 2.2 to 1.8
- Item draft weights: Upgrade crushing fists: 2.2 to 1.8
- Item draft weights: Upgrade melee charge: 2.2 to 1.8

Sticky Bomb:

- Ability properties: Outgoing damage percent: Apply filter: none to EApplyFilter_OnlyIfImbued
- Ability properties: Outgoing damage percent: Stats usage flags: none to IntrinsicallyProvidedInAbility
- Removed modifier: intrinsic base (auto intrinsic modifiers)

Update page: https://sigilmods.app/patches/2026-02-02-6224

## 30 January 2026, build 6217 (adjusted)

Exploding Uppercut:

- New block: missing HP heal scale function (ability properties: missing hp heal: m subclass scale function)

Update page: https://sigilmods.app/patches/2026-01-30-6217

## 30 January 2026, build 6211 (buffed)

Exploding Uppercut:

- Ability upgrades 3: Property upgrades: clip size bonus: bonus 100, property name ClipSizeBonus to removed
- Ability upgrades 3: Property upgrades: missing HP heal: none to bonus 20, property name MissingHPHeal
- Fire Rate: -15% to -14%
- Clip size bonus (upgrade 3): 100 to removed
- Missing HP heal (upgrade 3): none to 20

Hyper Beam:

- Ability properties: Ability channel time: Street brawl value: none to 7

Sticky Bomb:

- Ability target types: CITADEL_UNIT_TARGET_ALL to CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_TROOPER_FRIENDLY | CITADEL_UNIT_TARGET_HERO_FRIENDLY
- Behaviour flag: allow self cast: on to off
- New modifier: sticky bomb on ground (bomb attached modifier: on ground modifier)
- On hit diminish: 100 to 60
- On kill diminish: 10 to 7
- Removed modifier: base (bomb attached modifier: debuff modifier)
- Damage (upgrade 2): 70 to 75

Update page: https://sigilmods.app/patches/2026-01-30-6211

## 29 January 2026, build 6201 (adjusted)

Sticky Bomb:

- Auto intrinsic modifiers: none to list of 1

Update page: https://sigilmods.app/patches/2026-01-29-6201

## 29 January 2026, build 6198 (adjusted)

Base stats:

- Item draft weights: Upgrade endurance: 2.4 to 0.4

Update page: https://sigilmods.app/patches/2026-01-29-6198

## 26 January 2026, build 6169 (adjusted)

Melee target flag change only; truncated flag value makes the real impact on melee hits uncertain.

Melee:

- Ability target flags: CITADEL_UNIT_TARGET_FLAG_PENETRATE_INVULNERABLE to CITADEL_UNIT_TARGET_FLAG_PENETRATE_INVULNERABLE | CITADEL_UNIT_TARGET_FLAG_ALLOW_SMALL_DEPLOYABLES

Update page: https://sigilmods.app/patches/2026-01-26-6169

## 22 January 2026, build 6127 (nerfed)

Hyper Beam can no longer be cancelled during its cast delay, removing an escape option. Parry stun on melee is also removed.

Base stats:

- Item draft weights: none to block of 176 values

Weapon:

- Ability properties: Ability charges: Disable value: 0 to -1
- Weapon info: Damage force: none to 50
- Weapon info: Zoom fov relative: none to -40

Melee:

- Melee damage taken scale: 35 to removed
- Removed modifier: parried stun (parry victim modifier)

Exploding Uppercut:

- Ability properties: Ability charges: Disable value: 0 to -1

Grapple Arm:

- Ability properties: Ability charges: Disable value: 0 to -1

Hyper Beam:

- Ability properties: Ability charges: Disable value: 0 to -1
- Behaviour flag: can cancel during cast delay: on to off

Sticky Bomb:

- Ability properties: Ability charges: Disable value: 0 to -1

Update page: https://sigilmods.app/patches/2026-01-22-6127

## 20 January 2026, build 6104 (adjusted)

Only base stat values removed, with no replacement shown, so the real effect cannot be read from the notes.

Base stats:

- Collision height: 80 to removed
- Collision radius: 20 to removed
- Step height: 32 to removed

Update page: https://sigilmods.app/patches/2026-01-20-6104

## 30 December 2025, build 6071 (buffed)

Base stats:

- Stamina cooldown: 6s to 5.5s

Sticky Bomb:

- Damage: 75 to 85
- On hit diminish: none to 100
- On kill diminish: none to 10
- Damage (upgrade 2): 60 to 70

Update page: https://sigilmods.app/patches/2025-12-30-6071

## 29 December 2025, build 6064 (nerfed)

Base stats:

- Health per boon: 46 to 52
- Stamina: 2 to 3
- Stamina cooldown: 4.545s to 6s

Sticky Bomb:

- Damage: 100 to 75
- Damage spirit scaling: 1.116 to 1.5
- New block: damage scale per hit (ability properties: bonus damage pct per player hit: m subclass scale function)
- New block: damage scale per kill (ability properties: bonus damage pct per player killed: m subclass scale function)
- Sticky Bomb Damage: 1.5% to 1%
- Sticky Bomb Damage: 4% to 2.5%
- Sticky Bomb Damage spirit scaling: none to 0.0025
- Sticky Bomb Damage spirit scaling: none to 0.015
- Damage (upgrade 2): 63 to 60

Update page: https://sigilmods.app/patches/2025-12-29-6064

## 17 December 2025, build 6056 (changed)

Shared with most heroes:

- Stamina cooldown: 5s to 4.545s

Update page: https://sigilmods.app/patches/2025-12-17-6056

## 16 December 2025, build 6044 (nerfed)

Sprint 4.5 to 4 (-11%), and Bebop is exempt from the game-wide sprint cut. Slower repositioning, a small but real loss.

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
- Sprint speed: 4.5m/s to 4m/s

Shared with most heroes:

- Move speed: 6.55m/s to 6.45m/s

Update page: https://sigilmods.app/patches/2025-12-16-6044

## 23 November 2025, build 6008 (changed)

Shared with most heroes:

- Max health: 800 to 850

Update page: https://sigilmods.app/patches/2025-11-23-6008

## 22 November 2025, build 6001 (changed)

Shared with most heroes:

- Stamina cooldown: 5.263s to 5s
- Bullet damage: 5.247 to 4.98

Update page: https://sigilmods.app/patches/2025-11-22-6001

## 21 November 2025, build 5983 (nerfed)

Base stats:

- Health per boon: 54 to 46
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

Exploding Uppercut:

- Area Damage spirit scaling: 0.4875 to 0.6
- Cooldown: 19s to 22s

Hyper Beam:

- Damage Per Second: 190 to 160
- Damage Per Second (upgrade 2): 90 to 108

Sticky Bomb:

- Ability upgrades 3: Property upgrades: debuff duration: bonus 5, property name DebuffDuration to removed
- Ability upgrades 3: Property upgrades: movement speed bonus: none to bonus 5m, property name MovementSpeedBonus
- Ability upgrades 3: Property upgrades: movement speed bonus duration: none to bonus 3, property name MovementSpeedBonusDuration
- Ability upgrades 3: Property upgrades: outgoing damage percent: bonus -30, property name OutgoingDamagePercent to removed
- New modifier: sticky bomb self buff (self buff modifier)
- Damage (upgrade 2): 70 to 63
- Damage (upgrade 3): -30% to removed
- Debuff Duration (upgrade 3): 5s to removed
- Move Speed Duration (upgrade 3): none to 3s
- Movement speed bonus (upgrade 3): none to 5

Shared with most heroes:

- Bullet damage per boon: 0.14 to 0.154
- Stamina cooldown: 5s to 5.263s
- Bullet damage: 4.77 to 5.247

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

## 4 September 2025, build 5902 (buffed)

Hyper Beam cooldown drops 120s to 105s and Exploding Uppercut 21s to 19s, with more boon attack range and bullet damage.

Base stats:

- Bonus attack range per boon: 48 to 59
- Bullet damage per boon: 0.13 to 0.14

Exploding Uppercut:

- Cooldown: 21s to 19s
- Cooldown (upgrade 1): -10.5s to -11s

Hyper Beam:

- Cooldown: 120s to 105s

Update page: https://sigilmods.app/patches/2025-09-04-5902

## 22 August 2025, build 5818 (adjusted)

Melee:

- Ability type: EAbilityType_Weapon to EAbilityType_Melee

Update page: https://sigilmods.app/patches/2025-08-22-5818

## 21 August 2025, build 5806 (buffed)

Grapple Arm:

- Weapon info: Dont pass through portals: yes to no

Update page: https://sigilmods.app/patches/2025-08-21-5806

## 18 August 2025, build 5747 (adjusted)

Base stats:

- Hero tags: none to #Citadel_Bebop_HeroTag_1, #Citadel_Bebop_HeroTag_2, #Citadel_Bebop_HeroTag_3
- Hero type: none to ECitadelHeroType_Brawler
- Prerelease only: none to no

Weapon:

- Back dash dodge dist: 55 to 50
- Bullet speed: none to 10000
- Bullet speed: none to 20000
- Side dash dodge dist: 50 to 45
- Weapon info: Bullet speed curve: block of 4 values to removed
- Weapon info: Bullet speed curve: block of 4 values to removed

Exploding Uppercut:

- Ability properties: Landing damage: Is ability damage property: none to yes
- Ag2 cast completed action: none to bebop_uppercut
- Ag2 casting action: none to removed
- Ag2 channeling action: none to removed
- Bullet speed: none to 10000
- Toss duration: none to 0.5s
- Toss duration friendly: none to 0.3
- Weapon info: Bullet speed curve: block of 4 values to removed

Grapple Arm:

- Ability properties: Bullet amp: Is ability damage property: yes to removed
- Ag2 cast completed action: none to removed
- Ag2 casting action: none to bebop_hook
- Ag2 channeling action: none to removed
- Bullet speed: none to 2850
- Self modifier: Ag2 base state: none to param name 
- Self modifier: Ag2 hero state: none to param name bebop_hook_attached
- Target modifier: Ag2 base state: none to param name 
- Target modifier: Ag2 hero state: none to param name 
- Weapon info: Bullet speed curve: block of 4 values to removed
- Weapon info: Dont pass through portals: none to yes

Hyper Beam:

- Ability properties: Dps: Is ability damage property: none to yes
- Ag2 cast completed action: none to removed
- Ag2 casting action: none to bebop_hyperbeam_casting
- Ag2 channeling action: none to bebop_hyperbeam_channeling
- Bullet speed: none to 10000
- Weapon info: Bullet speed curve: block of 4 values to removed

Sticky Bomb:

- Ability properties: Damage: Is ability damage property: none to yes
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

Exploding Uppercut:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Grapple Arm:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Hyper Beam:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Sticky Bomb:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Update page: https://sigilmods.app/patches/2025-08-01-5714

## 29 July 2025, build 5706 (nerfed)

Base stats:

- Air dash distance: none to 8m
- Air dash duration: none to 0.51s
- Bullet resist: 10% to removed
- Bullet resist per boon: 0% to 0.3%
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

Exploding Uppercut:

- Buff base weapon pct (upgrade 2): 50 to 40
- Uppercut buff on hit (upgrade 2): 12s to 9s

Grapple Arm:

- Bullet amp (upgrade 1): 25 to 20
- Bullet amp duration (upgrade 1): 10 to 6

Hyper Beam:

- Boss damage scale: 1 to 0.5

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

- Time between shots: 0.08s to 0.084s

Exploding Uppercut:

- Area Damage: 80 to 75
- Boss damage scale: 0.7 to 1

Grapple Arm:

- Ability properties: Bullet amp: Is ability damage property: none to yes
- Boss damage scale: 0.7 to 1

Hyper Beam:

- Boss damage scale: 0.7 to 1
- Cooldown: 110s to 120s
- Damage Per Second: 205 to 190
- Cooldown (upgrade 1): -30s to -25s
- Damage Per Second (upgrade 2): 100 to 90

Sticky Bomb:

- Boss damage scale: 0.7 to 1
- Damage: 110 to 100
- Damage (upgrade 2): 75 to 70

Shared with most heroes:

- Spirit power per boon: 1.25 to 1.1

Update page: https://sigilmods.app/patches/2025-07-04-5688

## 17 June 2025, build 5668 (nerfed)

Bonus attack range per boon 77.3341 to 48 (-38%) reduces his reach growth. The boss damage scale rise to 0.7 is a minor offset.

Base stats:

- Bonus attack range per boon: 77.3341 to 48
- Level info: 48 values changed

Weapon:

- Headshot multiplier (far): 1.9x to 1.8x
- Headshot multiplier (near): 1.9x to 1.8x

Exploding Uppercut:

- Boss damage scale: 0.6 to 0.7

Grapple Arm:

- Boss damage scale: 0.6 to 0.7

Hyper Beam:

- Boss damage scale: 0.6 to 0.7

Sticky Bomb:

- Boss damage scale: 0.6 to 0.7

Shared with most heroes:

- Bullet damage per boon: 0.2 to 0.13
- Health per boon: 87 to 54
- Melee damage per boon: 2.53 to 1.58
- Spirit power per boon: 2 to 1.25

Update page: https://sigilmods.app/patches/2025-06-17-5668

## 16 June 2025, build 5664 (adjusted)

Grapple Arm:

- Target modifier: Fail safe duration mult: none to 2
- Target modifier: Fail safe min time: none to 1

Update page: https://sigilmods.app/patches/2025-06-16-5664

## 27 May 2025, build 5648 (buffed)

Hyper Beam cooldown drops 130s to 110s, so the ultimate comes around noticeably more often.

Base stats:

- Level info 26: Use standard upgrade: no to yes

Grapple Arm:

- Weapon info: Max lag compensation: none to 0.12

Hyper Beam:

- Cooldown: 130s to 110s

Update page: https://sigilmods.app/patches/2025-05-27-5648

## 21 May 2025, build 5636 (changed)

Shared with most heroes:

- Melee damage per boon: 2.6714 to 2.53

Update page: https://sigilmods.app/patches/2025-05-21-5636

## 19 May 2025, build 5624 (buffed)

Boss damage scale rises 0.5 to 0.6 on Exploding Uppercut, Grapple Arm, Hyper Beam and Sticky Bomb; only matters against bosses.

Exploding Uppercut:

- Boss damage scale: 0.5 to 0.6

Grapple Arm:

- Boss damage scale: 0.5 to 0.6

Hyper Beam:

- Boss damage scale: 0.5 to 0.6

Sticky Bomb:

- Boss damage scale: 0.5 to 0.6

Update page: https://sigilmods.app/patches/2025-05-19-5624

## 16 May 2025, build 5610 (adjusted)

Hyper Beam:

- New modifier: bebop laser slow (restriction modifier)

Update page: https://sigilmods.app/patches/2025-05-16-5610

## 14 May 2025, build 5602 (nerfed)

Grapple Arm restriction duration no longer scales with its stat, so the hook's lockdown stays flat and loses value in late fights.

Grapple Arm:

- Ability properties: Restriction duration: M subclass scale function: Class: scale_function_single_stat to removed
- Ability properties: Restriction duration: M subclass scale function: Function disabled: none to yes

Update page: https://sigilmods.app/patches/2025-05-14-5602

## 11 May 2025, build 5583 (adjusted)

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

Exploding Uppercut:

- Area Damage spirit scaling: 0.5242 to 0.4875
- Fire Rate spirit scaling: -0.2 to -0.186

Hyper Beam:

- Damage Per Second spirit scaling: 2.7 to 2.511

Sticky Bomb:

- Damage spirit scaling: 1.2 to 1.116

Update page: https://sigilmods.app/patches/2025-05-11-5583

## 8 May 2025, build 5571 (adjusted)

Sticky Bomb:

- Kill check modifier: Caster counts as assister: none to no

Update page: https://sigilmods.app/patches/2025-05-08-5571

## 8 May 2025, build 5554 (nerfed)

Bullet damage per boon 0.297 to 0.2 and Hyper Beam lifesteal 80 to 65 at upgrade 3 lower his main damage and sustain.

Base stats:

- Bullet damage per boon: 0.297 to 0.2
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
- Weapon info: Bullets to fully claim orb: none to 1

Exploding Uppercut:

- Fire Rate: none to -15%
- Fire Rate: 15% to removed
- Fire Rate spirit scaling: none to -0.2
- Fire Rate spirit scaling: 0.2 to removed
- Uppercut modifier: Explode debuff modifier: Auto register modifier value from ability property name: BonusFireRate
- Uppercut modifier: Explode debuff modifier: Auto register modifier value from ability property name: FireRateSlow

Grapple Arm:

- Behaviour flag: deactivate crouch toggle on cast: on to off
- Bullet lifetime: none to 3s
- Bullet radius: none to 33
- Cancel hook duration: none to 0.2
- Cast Delay: 0s to 0.1s
- Damage: 10 to removed
- Damage spirit scaling: 2 to removed
- End of hook command restrict linger: 0.25 to removed
- Hook impact delay: none to 0.5
- Hooking slow speed limit: 0.001 to 5
- Move Speed: none to 90%
- New modifier: slow bases (target modifier: restriction modifier)
- Removed modifier: slow bases (target modifier: slow modifier)
- Removed modifier: temp bullet shield (shield modifier)
- Restriction duration: none to 0.5
- Target modifier: Close enough distance: none to 30
- Target modifier: Enabled state mask: MODIFIER_STATE_GLOW_TO_PROVIDER | MODIFIER_STATE_GLOW_THROUGH_WALLS_TO_PROVIDER | MODIFIER_STATE_AIR_DUCKING_FORCED | MODIFIER_STATE_SILENCE_MOVEMENT_ABILITES to removed
- Target modifier: Pull speed scale curve: none to block of 4 values
- Target modifier: Return delay: 0.5 to removed
- Target modifier: Return delay ally: 0.2 to removed
- Target modifier: Return speed: 2200 to 2000
- Target modifier: Return speed fail: none to 100
- Target modifier: Return speed non hero: 3850 to removed
- Target modifier: Return stuck time: none to 0.2
- Target modifier: Toss up speed: 160 to 0
- Weapon info: Bullet radius vs world: none to 1
- Weapon info: Bullet speed curve: Domain maxs 2: 10000 to 2850
- Weapon info: Bullet speed curve: M spline 1: Y: 10000 to 2850
- Weapon info: Bullet speed curve: M spline 2: Y: 10000 to 2850
- Weapon info: Vertical aim bias: none to 0

Hyper Beam:

- Weapon info: Bullets to fully claim orb: 3 to 1
- Beam lifesteal (upgrade 3): 80 to 65
- Beam lifesteal non hero percent (upgrade 3): 25 to 20

Sticky Bomb:

- Ability upgrades 3: Property upgrades: outgoing damage penalty percent: bonus -30, property name OutgoingDamagePenaltyPercent to removed
- Ability upgrades 3: Property upgrades: outgoing damage percent: none to bonus -30, property name OutgoingDamagePercent
- Bomb attached modifier: Debuff modifier: Auto register modifier value from ability property name: OutgoingDamagePenaltyPercent
- Bomb attached modifier: Debuff modifier: Auto register modifier value from ability property name: OutgoingDamagePercent
- Kill check modifier: Debuff type: none to MODIFIER_DEBUFF_NO
- Kill check modifier: Duration reducible: no to removed
- M projectile info: Gravity scale: none to 1.5
- M projectile info: Speed: 1600 to 1800
- Damage (upgrade 3): none to -30%
- Damage Penalty (upgrade 3): -30% to removed

Shared with most heroes:

- Health per boon: 41 to 87
- Max health: 650 to 800

Update page: https://sigilmods.app/patches/2025-05-08-5554

## 17 April 2025, build 5530 (nerfed)

Regen halved (3 to 1.5), stamina cut (3 to 2), tech armor per boon removed (1 to 0). Less sustain and durability all game.

Base stats:

- Health regen: 3/s to 1.5/s
- Stamina: 3 to 2
- Tech armor damage resist per boon: 1 to 0

Update page: https://sigilmods.app/patches/2025-04-17-5530

## 4 April 2025, build 5524 (changed)

Shared with most heroes:

- Sprint speed: 4m/s to 4.5m/s

Update page: https://sigilmods.app/patches/2025-04-04-5524

## 19 March 2025, build 5517 (changed)

Shared with most heroes:

- Sprint speed: 3.5m/s to 4m/s

Update page: https://sigilmods.app/patches/2025-03-19-5517

## 25 February 2025, build 5496 (buffed)

Exploding Uppercut now lifts enemies for 1.1s (friendly 0.3s), a large crowd control gain that makes his combo setup stronger.

Base stats:

- Readability: 2 to removed

Weapon:

- Ag2 source name: none to melee
- Ag2 source name: none to weapon
- Attacks: E attack type slide: Speed bonus curve: none to removed
- Cancel ability key: +in_cancel_ability to removed
- Cancel ability key: +in_cancel_ability to removed

Exploding Uppercut:

- Cancel ability key: +in_cancel_ability to removed
- Toss duration: 0.3 to removed
- Toss duration enemy: none to 1.1
- Toss duration friendly: none to 0.3

Hook:

- Cancel ability key: +in_cancel_ability to removed

Hyper Beam:

- Camera distance: 7 to removed
- Cancel ability key: +in_cancel_ability to removed
- Removed modifier: bebop laser beam (laser modifier)

Sticky Bomb:

- Ability properties: Ability duration: M subclass scale function: none to ability duration scale function
- Cancel ability key: +in_cancel_ability to removed

Update page: https://sigilmods.app/patches/2025-02-25-5496

## 28 January 2025, build 5481 (adjusted)

Weapon:

- Boss damage scale: none to 1

Exploding Uppercut:

- Boss damage scale: none to 0.5

Hook:

- Boss damage scale: none to 0.5

Hyper Beam:

- Boss damage scale: none to 0.5

Sticky Bomb:

- Boss damage scale: none to 0.5

Update page: https://sigilmods.app/patches/2025-01-28-5481

## 27 January 2025, build 5477 (buffed)

Exploding Uppercut:

- Toss duration: none to 0.3

Hyper Beam:

- Boss damage percent: 20 to removed

Update page: https://sigilmods.app/patches/2025-01-27-5477

## 19 January 2025, build 5474 (nerfed)

Exploding Uppercut:

- Buff base weapon pct (upgrade 2): 60 to 50

Hook:

- Bullet amp (upgrade 1): 30 to 25

Sticky Bomb:

- Damage: 120 to 110
- Damage (upgrade 2): 80 to 75

Shared with most heroes:

- Bullet damage per boon: 0.33 to 0.297
- Bullet damage: 5.3 to 4.77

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

Hook and Exploding Uppercut value rewrites are unlabeled, so the net effect is unclear from the data.

Weapon:

- Ability properties: Melee damage taken scale: Stats usage flags: none to ConditionallyApplied
- Ability properties: Melee damage taken scale: Usage flags: APUsageFlag_ModifierConditional to removed

Exploding Uppercut:

- Ability properties: Buff base weapon pct: Stats usage flags: none to ConditionallyApplied
- Ability properties: Buff base weapon pct: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Buff gun range percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Buff gun range percent: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Clip size bonus: Stats usage flags: none to ConditionallyApplied
- Ability properties: Clip size bonus: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Fire rate slow: Stats usage flags: none to ConditionallyApplied
- Ability properties: Fire rate slow: Usage flags: APUsageFlag_ModifierConditional to removed
- Behaviour flag: deactivate crouch toggle on cast: off to on

Hook:

- Ability properties: Bullet shield on hook: Stats usage flags: none to ConditionallyApplied
- Ability properties: Bullet shield on hook: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: End of hook slow target speed: Stats usage flags: none to ConditionallyApplied
- Ability properties: End of hook slow target speed: Usage flags: APUsageFlag_ModifierConditional to removed
- Behaviour flag: deactivate crouch toggle on cast: off to on
- Return delay: 0.5 to removed
- Return position forward offset: 100 to removed
- Return speed: 2200 to removed
- Return speed non player: 3850 to removed
- Target modifier: Return delay: none to 0.5
- Target modifier: Return delay ally: none to 0.2
- Target modifier: Return position forward offset: none to 100
- Target modifier: Return speed: none to 2200
- Target modifier: Return speed non hero: none to 3850

Hyper Beam:

- Ability properties: Ground dash reduction percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Ground dash reduction percent: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Slow percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Slow percent: Usage flags: APUsageFlag_ModifierConditional to removed
- Behaviour flag: deactivate crouch toggle on cast: off to on

Sticky Bomb:

- Ability properties: Outgoing damage penalty percent: Usage flags: APUsageFlag_ModifierConditional to removed
- Ally collide radius: none to 5
- Bomb drag end value: none to 0.93
- Bomb drag start range: none to 120
- Bomb drag start value: none to 0.97
- M projectile info: none to block of 9 values
- Post range gravity scale: none to 1.6

Shared with most heroes:

- Sprint speed: 3m/s to 3.5m/s

Update page: https://sigilmods.app/patches/2024-12-14-5433

## 26 November 2024, build 5402 (adjusted)

Melee back dash dodge distance set from none to 55 and side dash from none to 50. Slightly more reliable dodging, no other change.

Weapon:

- Back dash dodge dist: none to 55
- Side dash dodge dist: none to 50

Update page: https://sigilmods.app/patches/2024-11-26-5402

## 21 November 2024, build 5375 (nerfed)

Hyper Beam upgrade 3 lifesteal 100 to 80 and non-hero lifesteal 33 to 25 reduce his sustain in long fights.

Base stats:

- Boon count per boon: none to 1

Weapon:

- Falloff start range: 866 to 787

Exploding Uppercut:

- Ability properties: Buff base weapon pct: Provided property type: MODIFIER_VALUE_BASE_BULLET_DAMAGE_PERCENT to MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT

Hook:

- Ability properties: Bullet shield on hook: Provided property type: none to MODIFIER_VALUE_BULLET_SHIELD_HEALTH_MAX
- Ability properties: Bullet shield on hook: Usage flags: none to APUsageFlag_ModifierConditional
- Shield modifier: Auto register modifier value from ability property name: none to BulletShieldOnHook
- Shield modifier: Class: modifier_hook_shield to modifier_temp_bullet_shield
- Target modifier: Enabled state mask: MODIFIER_STATE_COMMAND_RESTRICTED | MODIFIER_STATE_GLOW_TO_PROVIDER | MODIFIER_STATE_GLOW_THROUGH_WALLS_TO_PROVIDER | MODIFIER_STATE_AIR_DUCKING_FORCED | MOD... to MODIFIER_STATE_GLOW_TO_PROVIDER | MODIFIER_STATE_GLOW_THROUGH_WALLS_TO_PROVIDER | MODIFIER_STATE_AIR_DUCKING_FORCED | MODIFIER_STATE_SILENCE_MOVEMENT_ABILITES

Hyper Beam:

- Weapon info: Bullets to fully claim orb: none to 3
- Beam lifesteal (upgrade 3): 100 to 80
- Beam lifesteal non hero percent (upgrade 3): 33 to 25

Update page: https://sigilmods.app/patches/2024-11-21-5375

## 7 November 2024, build 5339 (adjusted)

Hook damage 40 to 10 is a large cut, partly offset by Sticky Bomb hit bonus 1 to 1.5 and debuff duration 3.5s to 5s.

Hook:

- Damage: 40 to 10
- Damage spirit scaling: none to 2
- New block: damage scale (ability properties: damage: m subclass scale function)

Hyper Beam:

- Cancel cooldown: none to 3

Sticky Bomb:

- Ability upgrades 3: Property upgrades: outgoing damage penalty percent: none to bonus -30, property name OutgoingDamagePenaltyPercent
- Bomb attached modifier: Debuff modifier: Auto register modifier value from ability property name: none to OutgoingDamagePenaltyPercent
- Bomb attached modifier: Debuff modifier: Class: modifier_citadel_disarmed to modifier_base
- Bonus damage pct per player hit: 1 to 1.5
- Bonus damage pct per player killed: 5 to 4
- Damage Penalty (upgrade 3): none to -30%
- Debuff Duration (upgrade 3): 3.5s to 5s

Update page: https://sigilmods.app/patches/2024-11-07-5339

## 1 November 2024, build 5318 (nerfed)

Sticky Bomb per-hit bonus falls from 5 to 1; the new 5 per kill only pays on kills, so fights deal less damage.

Sticky Bomb:

- Bonus damage pct per player hit: 5 to 1
- Bonus damage pct per player killed: none to 5

Update page: https://sigilmods.app/patches/2024-11-01-5318

## 27 October 2024, build 5313 (buffed)

Sticky Bomb:

- Bonus damage pct per player hit: 3 to 5
- Bonus loss per death: 20 to removed
- Cooldown: 19s to 18s
- Damage spirit scaling: 0.9173 to 1.2
- Kill check window: none to 12
- New modifier: killcheck modifier (kill check modifier)
- Cooldown (upgrade 1): -7.5s to -8s

Update page: https://sigilmods.app/patches/2024-10-27-5313

## 24 October 2024, build 5297 (adjusted)

Bullet damage per boon 0.2931 to 0.33 is offset by bullet resist per boon 1.2571% to 0%, so durability scaling is lost.

Base stats:

- Bullet damage per boon: 0.2931 to 0.33
- Bullet resist per boon: 1.2571% to 0%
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
- Tech armor damage resist per boon: none to 1

Hook:

- Return speed non player: none to 3850

Sticky Bomb:

- Bonus loss per death: 2 to 20

Update page: https://sigilmods.app/patches/2024-10-24-5297

## 11 October 2024, build 5259 (adjusted)

Hook:

- Trooper hit radius: none to 12

Hyper Beam:

- Channel Duration: 10s to 11s

Sticky Bomb:

- Bonus damage pct per player hit: 4 to 3
- Bonus max stacks: 15 to removed

Update page: https://sigilmods.app/patches/2024-10-11-5259

## 10 October 2024, build 5247 (buffed)

Base stats:

- Headshot damage bonus: none to 1x

Exploding Uppercut:

- Fire Rate Slow: none to 15%
- Fire Rate Slow Duration: none to 5s
- Fire Rate Slow spirit scaling: none to 0.2
- New modifier: uppercut debuff (uppercut modifier: explode debuff modifier)

Hook:

- Ability target types: CITADEL_UNIT_TARGET_HERO to CITADEL_UNIT_TARGET_HERO | CITADEL_UNIT_TARGET_TROOPER_ENEMY
- Cast Range: 25m to 30m

Hyper Beam:

- Ability properties: Ability channel time: M subclass scale function: Scaling stats: EChannelDuration
- Ability properties: Ability channel time: M subclass scale function: Scaling stats: ETechPower
- Channel Duration: 8s to 10s
- Channel Duration spirit scaling: 0.06 to removed
- Movement Slow: 30% to 25%

Sticky Bomb:

- Bonus damage pct per player hit: 2.5 to 4
- Bonus loss per death: none to 2
- Bonus max stacks: none to 15

Shared with most heroes:

- Move speed: 6.25m/s to 6.55m/s

Update page: https://sigilmods.app/patches/2024-10-10-5247

## 27 September 2024, build 5213 (adjusted)

Sticky Bomb:

- Ability activation: CITADEL_ABILITY_ACTIVATION_PRESS to CITADEL_ABILITY_ACTIVATION_INSTANT_CAST

Update page: https://sigilmods.app/patches/2024-09-27-5213

## 26 September 2024, build 5201 (nerfed)

Base stats:

- Bonus attack range per boon: 98.4252 to 77.3341
- Bullet resist per boon: 1.6% to 1.2571%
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

Exploding Uppercut:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT to removed
- Behaviour flag: displays damage impact: off to on

Hook:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_PROJECTILE | CITADEL_ABILITY_BEHAVIOR_PREVENT_BOT_USAGE to removed
- Behaviour flag: prevent bot usage: off to on
- Behaviour flag: projectile: off to on
- Cast Range: 30m to 25m

Hyper Beam:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_CHANNELLED | CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVIOR_CAN_CAN... to removed
- Behaviour flag: can cancel during cast delay: off to on
- Behaviour flag: channelled: off to on
- Behaviour flag: displays damage impact: off to on
- Behaviour flag: no target: off to on
- Channel Duration spirit scaling: 0.08 to 0.06

Sticky Bomb:

- Ability activation: CITADEL_ABILITY_ACTIVATION_INSTANT_CAST to CITADEL_ABILITY_ACTIVATION_PRESS
- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVIOR_ALLOW_SELF_CAST | CITADEL_ABILITY_BEHAVIOR_USE_INSTANT_CAST_UNIT_TARGET_UI to removed
- Behaviour flag: allow self cast: off to on
- Behaviour flag: can set quick cast: off to on
- Behaviour flag: displays damage impact: off to on
- Behaviour flag: use instant cast unit target ui: off to on

Shared with most heroes:

- Bullet damage per boon: 0.373 to 0.2931
- Melee damage per boon: 3.4 to 2.6714

Update page: https://sigilmods.app/patches/2024-09-26-5201

## 14 September 2024, build 5164 (nerfed)

Hyper Beam:

- Beam end radius: 5 to 4
- Cooldown: 117s to 130s
- DPS: 220 to 205
- DPS spirit scaling: 3 to 2.7
- Movement Slow: 40% to 30%
- Cooldown (upgrade 1): -38s to -30s

Update page: https://sigilmods.app/patches/2024-09-14-5164

## 12 September 2024, build 5136 (adjusted)

Hook range 35m to 30m and cooldown 22s to 23s, but allies now ignore hook range 3 to 8, a real gain. Ult 110s to 117s.

Weapon:

- Cancel ability key: none to +in_cancel_ability
- Cancel ability key: none to +in_cancel_ability

Exploding Uppercut:

- Cooldown: 20s to 21s
- Cooldown (upgrade 1): -11s to -10.5s

Hook:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_ALLOW_ALT_CAST | CITADEL_ABILITY_BEHAVIOR_PROJECTILE | CITADEL_ABILITY_BEHAVIOR_PREVENT_BOT_USAGE to CITADEL_ABILITY_BEHAVIOR_PROJECTILE | CITADEL_ABILITY_BEHAVIOR_PREVENT_BOT_USAGE
- Ability target flags: none to removed
- Cast Range: 35m to 30m
- Cooldown: 22s to 23s
- Friendly hook ignore range: 3 to 8
- Cooldown (upgrade 3): -12s to -11.5s

Hyper Beam:

- Beam end radius: none to 5
- Cooldown: 110s to 117s
- Cooldown (upgrade 1): -40s to -38s

Sticky Bomb:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_ALLOW_ALT_CAST | CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVIOR_USE_INSTANT_CAST_UNIT_TARGET_UI to CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVIOR_ALLOW_SELF_CAST | CITADEL_ABILITY_BEHAVIOR_USE_INSTANT_CAST_UNIT_TARGET_UI
- Cooldown: 18s to 19s
- Cooldown (upgrade 1): -8s to -7.5s

Update page: https://sigilmods.app/patches/2024-09-12-5136

## 29 August 2024, build 5103 (nerfed)

Friendly hook ignore range drops from 8 to 3, so allies near his hook line are caught more often and team hooks get messier.

Hook:

- Friendly hook ignore range: 8 to 3

Update page: https://sigilmods.app/patches/2024-08-29-5103

## 29 August 2024, build 5100 (buffed)

Weapon range 1181.1 to 1259.84, a 7% gain in reach for his main attack.

Base stats:

- Bound abilities: E slot ability climb rope: none to citadel_ability_climb_rope
- Level info: 38 values changed

Weapon:

- Range: 1181.1 to 1259.84

Hook:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_PROJECTILE | CITADEL_ABILITY_BEHAVIOR_PREVENT_BOT_USAGE to CITADEL_ABILITY_BEHAVIOR_ALLOW_ALT_CAST | CITADEL_ABILITY_BEHAVIOR_PROJECTILE | CITADEL_ABILITY_BEHAVIOR_PREVENT_BOT_USAGE

Update page: https://sigilmods.app/patches/2024-08-29-5100

## 15 August 2024, build 5059 (adjusted)

Base stats:

- Ability duration scale: none to 1
- Ability range scale: none to 1
- Bonus attack range per boon: none to 98.4252
- Bullet resist: none to 10%
- Bullet resist per boon: 2.5% to 1.6%
- Health regen: 2.5/s to 3/s

Weapon:

- Move speed while shooting: 55% to 70%
- Range: 2000 to 1181.1

Exploding Uppercut:

- Can melee while zoomed: yes to removed
- Cancel ability key: +in_mantle to +in_cancel_ability
- Landing Radius: 10m to 14m
- Max pitch up: none to -80
- Cooldown (upgrade 1): -10s to -11s

Hook:

- Cancel ability key: +in_mantle to +in_cancel_ability
- Cast Range: 40m to 35m
- Cast Range (upgrade 2): 25m to 30m

Hyper Beam:

- Beam close damage percent: none to 75
- Beam close radius: 4.5 to 5
- Cancel ability key: +in_mantle to +in_cancel_ability
- DPS spirit scaling: 2.4 to 3
- Tracking speed: 49.5 to 55
- DPS (upgrade 2): 140 to 100

Sticky Bomb:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVIOR_USE_INSTANT_CAST_UNIT_TARGET_UI to CITADEL_ABILITY_BEHAVIOR_ALLOW_ALT_CAST | CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVIOR_USE_INSTANT_CAST_UNIT_TARGET_UI
- Cancel ability key: +in_mantle to +in_cancel_ability
- Radius: 10m to 12m

Update page: https://sigilmods.app/patches/2024-08-15-5059

All updates: https://sigilmods.app/patches

---

Sigil is a fan project and is not affiliated with Valve. Deadlock, its game data and names are Valve's; values here are read from the game files as published.
