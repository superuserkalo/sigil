# The Doorman changes in every Deadlock patch

> Every Deadlock update that changed The Doorman, newest first: 51 updates since 18 Aug 2025, each value old to new from the game files. Buffed in 7, nerfed in 14. Latest: 22 Dec 2026.

51 Deadlock updates changed The Doorman between 18 August 2025 and 22 December 2026, read from the game files. The latest, build 6938, adjusted The Doorman.

## 22 December 2026, build 6938 (adjusted)

Hotel Guest's modifier state mask shows as changed, but the visible text is identical and truncated. Real impact cannot be judged.

Hotel Guest:

- Hotel modifier: Enabled state mask: MODIFIER_STATE_INVALID_TELEPORT_TARGET | MODIFIER_STATE_IGNORE_OUT_OF_PLAY_AREA_CHECK to MODIFIER_STATE_INVALID_TELEPORT_TARGET | MODIFIER_STATE_IGNORE_OUT_OF_PLAY_AREA_CHECK | MODIFIER_STATE_ESCAPABLE_BY_TELEPORT

Update page: https://sigilmods.app/patches/2026-12-22-6938

## 19 December 2026, build 6915 (buffed)

Doorway cooldown drops from 45s to 30s, so the utility can be reused much more often in a match.

Doorway:

- Ability properties: Ability cooldown: Street brawl value: none to 30

Update page: https://sigilmods.app/patches/2026-12-19-6915

## 29 November 2026, build 6889 (buffed)

Weapon:

- Bullet damage: 24 to 24.96

Shared with most heroes:

- Max health: 690 to 715

Update page: https://sigilmods.app/patches/2026-11-29-6889

## 26 November 2026, build 6871 (changed)

Shared with most heroes:

- Bullet damage per boon: 1.25 to 1.313
- Health per boon: 42 to 44
- Max health: 755 to 690

Update page: https://sigilmods.app/patches/2026-11-26-6871

## 30 October 2026, build 6826 (buffed)

Luggage Cart T2 wall impact damage rises from 75 to 90 and T3 cooldown reduction grows from -15s to -18s.

Melee:

- Ability target types: CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_TROPHY_ENEMY to CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_PICKUP_ENEMY

Luggage Cart:

- Wall impact damage (upgrade 2): 75 to 90
- Cooldown (upgrade 3): -15s to -18s

Update page: https://sigilmods.app/patches/2026-10-30-6826

## 20 October 2026, build 6801 (adjusted)

Doorway shows three values added with no detail, and Call Bell and Luggage Cart projectile data is restructured.

Call Bell:

- M projectile info: block of 12 values to removed
- Projectile infos: none to block of 1 value

Doorway:

- Doorway timer modifier: Duration reducible: none to no
- M projectile info: block of 0 values to removed
- Portal barrier modifier: Duration extendible: none to yes
- Projectile infos: none to block of 1 value

Luggage Cart:

- M projectile info: block of 9 values to removed
- Projectile infos: none to block of 1 value

Update page: https://sigilmods.app/patches/2026-10-20-6801

## 29 September 2026, build 6711 (adjusted)

Base stats:

- Assigned players only: no to removed
- Prerelease only: no to removed
- Purchase bonuses: block of 3 values to removed

Weapon:

- Weapon info: block of 71 values to removed
- Weapon infos: none to block of 1 value

Melee:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Call Bell:

- Aura modifier: Los check: ELOSCheck_Bounds to Bounds
- Weapon info: bullet speed 2000.0, bullet travel tracer particle resource_name:particles/abilities/chrono/chrono_time_bomb_projectile.vpcf to removed
- Weapon infos: none to block of 1 value

Doorway:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Hotel Guest:

- Track enemy: Enabled state mask: MODIFIER_STATE_SINCLAIR_TAX_ULT_ACTIVE to removed
- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Luggage Cart:

- Modifier drag: Enabled state mask: MODIFIER_STATE_IGNORE_PORTALS to removed
- Modifier drag: Offset basis: none to EDragOffset_SourceFacing
- Modifier drag: Slow modifier: block of 0 values to removed
- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Update page: https://sigilmods.app/patches/2026-09-29-6711

## 16 September 2026, build 6694 (nerfed)

Call Bell:

- Move Speed: 35% to 28%

Update page: https://sigilmods.app/patches/2026-09-16-6694

## 12 August 2026, build 6677 (nerfed)

Doorway:

- Doorway Distance: 70m to 65m

Luggage Cart:

- Modifier drag: Stomp ignore linger duration: none to 0.5
- New modifier: luggage drag stomp ignore linger (modifier drag: stomp ignore linger modifier)

Update page: https://sigilmods.app/patches/2026-08-12-6677

## 6 August 2026, build 6670 (adjusted)

Hotel Guest:

- Damage modifier: Attributes: MODIFIER_ATTRIBUTE_CANNOT_BE_PURGED to MODIFIER_ATTRIBUTE_IGNORE_INVULNERABLE | MODIFIER_ATTRIBUTE_CANNOT_BE_PURGED
- Hotel modifier: Attributes: MODIFIER_ATTRIBUTE_CANNOT_BE_PURGED to MODIFIER_ATTRIBUTE_IGNORE_INVULNERABLE | MODIFIER_ATTRIBUTE_CANNOT_BE_PURGED
- Imposter modifier: Attributes: MODIFIER_ATTRIBUTE_CANNOT_BE_PURGED to MODIFIER_ATTRIBUTE_IGNORE_INVULNERABLE | MODIFIER_ATTRIBUTE_CANNOT_BE_PURGED

Update page: https://sigilmods.app/patches/2026-08-06-6670

## 28 July 2026, build 6643 (buffed)

Luggage Cart:

- M projectile info: Speed: 900 to 1000

Update page: https://sigilmods.app/patches/2026-07-28-6643

## 28 July 2026, build 6642 (nerfed)

Base stats:

- Bullet damage per boon: 1.19 to 1.25

Weapon:

- Bullet damage: 26 to 24

Doorway:

- Duration: 20s to 15s
- Duration (upgrade 1): 15s to 20s
- Doorway Distance (upgrade 3): 45m to 40m

Hotel Guest:

- New block: late checkout duration scale function (ability properties: late checkout stun: m subclass scale function)

Luggage Cart:

- Cart damage: 80 to 60
- Cast Range: 25m to 20m
- M projectile info: Speed: 1000 to 900
- Cart damage (upgrade 1): 60 to 80
- Cast Range (upgrade 2): 20m to 25m

Update page: https://sigilmods.app/patches/2026-07-28-6642

## 9 July 2026, build 6627 (adjusted)

Base stats:

- Bullet damage per boon: 1.1 to 1.19
- Headshot damage bonus: 0.75x to 0.7x

Weapon:

- Bullet damage: 29.26 to 26

Hotel Guest:

- Late checkout cooldown (upgrade 3): 13 to 15

Update page: https://sigilmods.app/patches/2026-07-09-6627

## 8 July 2026, build 6624 (adjusted)

Luggage Cart:

- M projectile info: Behaviors: none to PBF_TouchAllEntitiesEachTick

Update page: https://sigilmods.app/patches/2026-07-08-6624

## 30 June 2026, build 6601 (nerfed)

Doorway cooldown rises from 40s to 45s and Hotel Guest from 120s to 140s. Its first upgrade cut is smaller, from -25s to -20s.

Base stats:

- Level info: 38 values changed

Doorway:

- Cooldown: 40s to 45s

Hotel Guest:

- Cooldown: 120s to 140s
- Cooldown (upgrade 1): -25s to -20s

Shared with most heroes:

- Health per boon: 44 to 42

Update page: https://sigilmods.app/patches/2026-06-30-6601

## 11 June 2026, build 6572 (nerfed)

Call Bell explosion spirit scaling drops from 1.3 to 1.2 and T3 scaling from 0.4 to 0.35. Less payoff from spirit builds.

Call Bell:

- Explosion Damage spirit scaling: 1.3 to 1.2
- Explosion Damage spirit scaling (upgrade 3): 0.4 to 0.35
- Impact Damage spirit scaling (upgrade 3): 0.4 to 0.35

Update page: https://sigilmods.app/patches/2026-06-11-6572

## 3 June 2026, build 6541 (adjusted)

Base stats:

- Purchase bonuses: E item slot type weapon mod 1: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 2: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 3: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 4: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 5: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE

Update page: https://sigilmods.app/patches/2026-06-03-6541

## 22 May 2026, build 6514 (nerfed)

Base stats:

- Map mod cost bonuses: 60 values changed

Call Bell:

- Explosion Damage spirit scaling: 1.4 to 1.3
- Inaccuracy modifier: Inaccuracy curve scale: M spline 1: Slope incoming: 14.6169 to 0
- Inaccuracy modifier: Inaccuracy curve scale: M spline 1: Slope outgoing: 14.6169 to 0
- Inaccuracy modifier: Inaccuracy curve scale: M spline 1: Y: 0 to 1
- Inaccuracy modifier: Inaccuracy curve scale: M spline 2: Slope incoming: 5.1069 to 0
- Inaccuracy modifier: Inaccuracy curve scale: M spline 2: Slope outgoing: 0.4316 to 0.3405
- Inaccuracy modifier: Inaccuracy curve scale: M spline 3: Slope incoming: -3.4077 to 0
- Inaccuracy modifier: Inaccuracy curve scale: M spline 3: Slope outgoing: -3.4077 to 0
- Inaccuracy modifier: Inaccuracy curve scale: M spline 3: X: 0.1642 to 0.1898
- Inaccuracy modifier: Inaccuracy curve scale: M spline 3: Y: 0.8385 to 1
- Inaccuracy modifier: Inaccuracy curve scale: M spline 4: Slope incoming: -2.5343 to 0
- Inaccuracy modifier: Inaccuracy curve scale: M spline 4: Slope outgoing: -2.5343 to 0
- Inaccuracy modifier: Inaccuracy curve scale: M spline 4: X: 0.2612 to 0.3188
- Inaccuracy modifier: Inaccuracy curve scale: M spline 4: Y: 0.343 to 1
- Inaccuracy modifier: Inaccuracy curve scale: M spline 5: Slope incoming: -0.4642 to 0
- Inaccuracy modifier: Inaccuracy curve scale: M spline 5: Slope outgoing: -0.4642 to 0
- Inaccuracy modifier: Inaccuracy curve scale: M spline 5: X: 0.495 to 0.5408
- Inaccuracy modifier: Inaccuracy curve scale: M spline 5: Y: 0 to 1
- Inaccuracy modifier: Inaccuracy curve scale: M spline 6: X: 1.0001 to 0.8739
- Inaccuracy modifier: Inaccuracy curve scale: M spline 6: Y: 0 to 1
- Inaccuracy modifier: Inaccuracy curve scale: M spline 7: X: 1.0002 to 1.0003
- Inaccuracy modifier: Inaccuracy curve scale: M spline 7: Y: 0 to 1
- Inaccuracy modifier: Inaccuracy curve scale: M tangents 6: Incoming tangent: CURVE_TANGENT_FREE to CURVE_TANGENT_SPLINE
- Inaccuracy modifier: Inaccuracy curve scale: M tangents 7: Incoming tangent: CURVE_TANGENT_SPLINE to CURVE_TANGENT_FREE
- Radius: 6m to 5.5m
- State after cast: busy with action: on to off
- State after cast: in ability allow zoom: off to on
- State before cast: busy with action: on to off
- State before cast: in ability allow zoom: off to on
- Weapon Accuracy: -100% to -40%
- Radius (upgrade 3): 4m to 4.5m

Doorway:

- Doorway close cooldown: none to 8
- Placement wall test extents solid scale: 0.9 to 1

Luggage Cart:

- Modifier drag: Duration reducible: none to no
- State after cast: busy with action: on to off
- State after cast: in ability allow zoom: off to on
- State before cast: busy with action: on to off
- State before cast: in ability allow zoom: off to on

Shared with most heroes:

- Health per boon: 47 to 44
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

Shared with most heroes:

- Health per boon: 54 to 47

Update page: https://sigilmods.app/patches/2026-04-30-6468

## 11 April 2026, build 6447 (adjusted)

Luggage Cart:

- Modifier drag: Duration reducible by crowd control diminish: none to no

Update page: https://sigilmods.app/patches/2026-04-11-6447

## 10 April 2026, build 6446 (adjusted)

Luggage Cart:

- Modifier drag: Debuff type: MODIFIER_DEBUFF_NO to removed

Update page: https://sigilmods.app/patches/2026-04-10-6446

## 10 April 2026, build 6444 (adjusted)

Call Bell:

- Behaviour flag: dont interrupt slide on cast: off to on

Luggage Cart:

- Behaviour flag: dont interrupt slide on cast: off to on
- Cart speed fast: none to 1000
- M projectile info: Trigger radius: 76 to 68.4
- Modifier drag: Debuff type: none to MODIFIER_DEBUFF_NO

Update page: https://sigilmods.app/patches/2026-04-10-6444

## 25 March 2026, build 6413 (buffed)

Call Bell:

- Move Speed: 30% to 35%
- Radius: 5m to 6m

Doorway:

- Doorway Distance: 60m to 70m

Luggage Cart:

- Ability upgrades 2: Property upgrades 2: none to bonus 75, property name WallImpactDamage
- Ability upgrades 2: Property upgrades 3: none to scale stat filter ETechPower, upgrade type EAddToScale, bonus 0.6, property name WallImpactDamage
- Wall impact damage (upgrade 2): none to 75
- Wall impact damage spirit scaling (upgrade 2): none to 0.6
- Stun Duration (upgrade 3): 1.5s to 1.25s

Update page: https://sigilmods.app/patches/2026-03-25-6413

## 21 March 2026, build 6403 (nerfed)

Doorway distance at upgrade 3 drops 50m to 45m and its spirit scaling falls 0.25 to 0.15. Call Bell changes are not quantified.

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

Call Bell:

- Ability upgrades 1: Property upgrades: ability charges: none to bonus 1, property name AbilityCharges
- Ability upgrades 1: Property upgrades: radius: bonus 3m, property name Radius to removed
- Ability upgrades 3: Property upgrades: ability charges: bonus 1, property name AbilityCharges to removed
- Ability upgrades 3: Property upgrades: enable aura: bonus 1, property name EnableAura to removed
- Ability upgrades 3: Property upgrades: explosion damage: none to scale stat filter ETechPower, upgrade type EAddToScale, bonus 0.4, property name ExplosionDamage
- Ability upgrades 3: Property upgrades: radius: none to bonus 4m, property name Radius
- Ability upgrades 3: Property upgrades: slow percent: bonus 15, property name SlowPercent to removed
- Enable aura: 0 to 1
- Explosion Damage spirit scaling: 1.7 to 1.4
- Impact Damage spirit scaling: 1 to 0.7
- Charges (upgrade 1): none to 1
- Radius (upgrade 1): 3m to removed
- Charges (upgrade 3): 1 to removed
- Enable aura (upgrade 3): 1 to removed
- Explosion Damage spirit scaling (upgrade 3): none to 0.4
- Impact Damage spirit scaling (upgrade 3): none to 0.4
- Move Speed (upgrade 3): 15% to removed
- Projectile fuse (upgrade 3): 22 to 26
- Radius (upgrade 3): none to 4m

Doorway:

- Doorway Distance (upgrade 3): 50m to 45m
- Doorway Distance spirit scaling (upgrade 3): 0.25 to 0.15

Shared with most heroes:

- Health per boon: 49 to 54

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

Call Bell:

- Ability upgrades 2: Property upgrades 2: Scale stat filter: ETechPower to removed
- Ability upgrades 3: Property upgrades: slow percent: none to bonus 15, property name SlowPercent
- Explosion Damage: 85 to 55
- Explosion Damage spirit scaling: 1.4 to 1.7
- Impact Damage: 0 to 40
- Impact Damage spirit scaling: 0 to 1
- Explosion Damage (upgrade 2): 75 to 40
- Explosion Damage spirit scaling (upgrade 2): 0.6 to removed
- Impact Damage (upgrade 2): none to 30
- Move Speed (upgrade 3): none to 15%

Shared with most heroes:

- Health per boon: 42 to 49
- Max health: 725 to 765

Update page: https://sigilmods.app/patches/2026-03-10-6384

## 7 March 2026, build 6373 (nerfed)

Hotel Guest late checkout cooldown on upgrade 3 rises from 10 to 13, so the upgrade can be reused less often in a fight.

Hotel Guest:

- Late checkout cooldown (upgrade 3): 10 to 13

Update page: https://sigilmods.app/patches/2026-03-07-6373

## 6 March 2026, build 6359 (buffed)

Weapon:

- Weapon info: Penetration percent: none to 50

Call Bell:

- Ability upgrades 2: Property upgrades 2: Scale stat filter: none to ETechPower
- Ability upgrades 3: Property upgrades: ability charges: none to bonus 1, property name AbilityCharges
- Ability upgrades 3: Property upgrades: enable aura: none to bonus 1, property name EnableAura
- Ability upgrades 3: Property upgrades: projectile fuse: none to bonus 22, property name ProjectileFuse
- Explosion Damage: 55 to 85
- Explosion Damage spirit scaling: 1.7 to 1.4
- Impact Damage: 40 to 0
- Impact Damage spirit scaling: 1 to 0
- Inaccuracy modifier: Auto register modifier value from ability property name: SlowPercent
- Inaccuracy modifier: Script values: none to removed
- New block: projectile fuse scale function (ability properties: projectile fuse: m subclass scale function)
- New modifier: doorman bell aura (aura modifier)
- Projectile drag curve: 30 values changed
- Removed modifier: doorman bomb slow (slow modifier)
- Radius (upgrade 1): 2m to 3m
- Explosion Damage (upgrade 2): 40 to 75
- Explosion Damage spirit scaling (upgrade 2): none to 0.6
- Impact Damage (upgrade 2): 27 to removed
- Charges (upgrade 3): none to 1
- Enable aura (upgrade 3): none to 1
- Explode on impact (upgrade 3): 1 to removed
- Projectile fuse (upgrade 3): none to 22

Doorway:

- Ability properties: Doorway distance: M subclass scale function: Scaling stats: none to ETechRange, ETechPower
- Ability upgrades 3: Property upgrades 3: none to scale stat filter ETechPower, upgrade type EAddToScale, bonus 0.25, property name DoorwayDistance
- New modifier: doorway timer modifier
- Duration (upgrade 1): 10s to 15s
- Barrier Duration (upgrade 2): 8s to 12s
- Doorway Distance spirit scaling (upgrade 3): none to 0.25

Hotel Guest:

- Ability upgrades 1: Property upgrades: ability cast range: bonus 2m, property name AbilityCastRange to removed
- Ability upgrades 1: Property upgrades: ability cooldown: none to bonus -25, property name AbilityCooldown
- Ability upgrades 1: Property upgrades: stamina drain: none to bonus 1, property name StaminaDrain
- Ability upgrades 2: Property upgrades: damage: none to bonus 150, property name Damage
- Ability upgrades 2: Property upgrades: late checkout damage: none to bonus 150, property name LateCheckoutDamage
- Ability upgrades 2: Property upgrades: late checkout stun: none to bonus 1.5, property name LateCheckoutStun
- Ability upgrades 2: Property upgrades: unstoppable while channeling: bonus 1, property name UnstoppableWhileChanneling to removed
- Ability upgrades 3: Property upgrades: ability cooldown: bonus -50, property name AbilityCooldown to removed
- Ability upgrades 3: Property upgrades: late checkout cooldown: none to bonus 10, property name LateCheckoutCooldown
- Ability upgrades 3: Property upgrades: unstoppable while hotel occupied: none to bonus 1, property name UnstoppableWhileHotelOccupied
- Behaviour flag: can set quick cast: off to on
- Behaviour flag: use instant cast unit target ui: off to on
- Cast Range: 5m to 7m
- Damage: 150 to 75
- Late checkout damage: 250 to 125
- New modifier: doorman exit timeslow (timeslow modifier)
- No draw modifier: Script event handlers: none to removed
- Time slow duration: none to 1
- Time slow percentage: none to 100
- Cast Range (upgrade 1): 2m to removed
- Cooldown (upgrade 1): none to -25s
- Stamina Drain per Second (upgrade 1): none to 1
- Damage (upgrade 2): none to 150
- Late checkout damage (upgrade 2): none to 150
- Late checkout stun (upgrade 2): none to 1.5
- Unstoppable while channeling (upgrade 2): 1 to removed
- Cooldown (upgrade 3): -50s to removed
- Late checkout cooldown (upgrade 3): none to 10
- Unstoppable while hotel occupied (upgrade 3): none to 1

Luggage Cart:

- Ability upgrades 1: Property upgrades: ability cooldown: bonus -8, property name AbilityCooldown to removed
- Ability upgrades 1: Property upgrades: cart damage: none to bonus 60, property name CartDamage
- Ability upgrades 3: Property upgrades 3: bonus 117.0, property name WallImpactDamage to removed
- Ability upgrades 3: Property upgrades 4: upgrade type EAddToScale, bonus 0.75, property name WallImpactDamage to removed
- M projectile info: Trigger radius: 64 to 76
- Cart damage (upgrade 1): none to 60
- Cooldown (upgrade 1): -8s to removed
- Cast Range (upgrade 2): 15m to 20m
- Cart damage (upgrade 3): 45 to removed
- Cooldown (upgrade 3): none to -15s
- Stun Duration (upgrade 3): 1.2s to 1.5s
- Wall impact damage (upgrade 3): 117 to removed
- Wall impact damage spirit scaling (upgrade 3): 0.75 to removed

Update page: https://sigilmods.app/patches/2026-03-06-6359

## 19 February 2026, build 6329 (adjusted)

Item draft weight block cleared to null. No stat value changed, so combat numbers are the same.

Base stats:

- Item draft weights: block of 176 values to removed

Update page: https://sigilmods.app/patches/2026-02-19-6329

## 12 February 2026, build 6283 (adjusted)

Hotel Guest's Track enemy state tag changes to the Sinclair tax ult state; no numbers change.

Hotel Guest:

- Track enemy: Enabled state mask: MODIFIER_STATE_ULTING to MODIFIER_STATE_SINCLAIR_TAX_ULT_ACTIVE

Update page: https://sigilmods.app/patches/2026-02-12-6283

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

Doorway has a deploy-object flag change only, with no numbers, so its practical impact is unclear.

Base stats:

- Item draft weights: Upgrade acolytes glove: 2.2 to 1.8
- Item draft weights: Upgrade boxing glove: 2.2 to 1.8
- Item draft weights: Upgrade crushing fists: 2.2 to 1.8
- Item draft weights: Upgrade melee charge: 2.2 to 1.8
- Item draft weights: Upgrade spirit snatch: 2.2 to 1.8

Doorway:

- Behaviour flag: deploy object: on to off

Update page: https://sigilmods.app/patches/2026-02-02-6224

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

Hotel Guest gains a track enemy modifier, and melee loses parry stun. The tracking effect is a small utility addition.

Base stats:

- Added time: 1756501200 to removed
- Item draft weights: none to block of 176 values

Weapon:

- Ability properties: Ability charges: Disable value: 0 to -1
- Weapon info: Damage force: none to 50
- Weapon info: Zoom fov relative: none to -40

Melee:

- Effects attach name: palm_r to palm_l
- Melee damage taken scale: 35 to removed
- Removed modifier: parried stun (parry victim modifier)

Call Bell:

- Ability properties: Ability charges: Disable value: 0 to -1

Doorway:

- Ability properties: Ability charges: Disable value: 0 to -1
- Dependent abilities: none to ability doorman doorway close None
- Dependent abilities: ability_doorman_doorway_close to removed

Hotel Guest:

- Ability properties: Ability charges: Disable value: 0 to -1
- New modifier: track enemy

Luggage Cart:

- Ability properties: Ability charges: Disable value: 0 to -1

Update page: https://sigilmods.app/patches/2026-01-22-6127

## 20 January 2026, build 6104 (adjusted)

Base stat values removed and collision height 80 to null; no readable net direction from the notes.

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

- Move speed: 8m/s to 7.9m/s
- Sprint speed: 2m/s to 1.6m/s

Update page: https://sigilmods.app/patches/2025-12-16-6044

## 15 December 2025, build 6038 (adjusted)

Hotel Guest:

- Hotel modifier: Enabled state mask: MODIFIER_STATE_INVALID_TELEPORT_TARGET to MODIFIER_STATE_INVALID_TELEPORT_TARGET | MODIFIER_STATE_IGNORE_OUT_OF_PLAY_AREA_CHECK

Update page: https://sigilmods.app/patches/2025-12-15-6038

## 23 November 2025, build 6008 (changed)

Shared with most heroes:

- Max health: 675 to 725

Update page: https://sigilmods.app/patches/2025-11-23-6008

## 22 November 2025, build 6001 (nerfed)

Bullet damage 30.8 to 29.26 (-5%). His high per-shot number drops, so kill speed on gun builds slows a bit.

Weapon:

- Bullet damage: 30.8 to 29.26

Shared with most heroes:

- Stamina cooldown: 5.263s to 5s

Update page: https://sigilmods.app/patches/2025-11-22-6001

## 21 November 2025, build 5983 (adjusted)

Base stats:

- Health regen: 2/s to 1/s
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

Call Bell:

- Damage spirit scaling: 0.7 to 1
- Explosion Damage: 60 to 55
- Damage (upgrade 2): 30 to 27
- Explosion Damage (upgrade 2): 50 to 40

Luggage Cart:

- Cart damage (upgrade 3): 50 to 45
- Wall impact damage (upgrade 3): 130 to 117

Shared with most heroes:

- Bullet damage per boon: 1 to 1.1
- Stamina cooldown: 5s to 5.263s
- Bullet damage: 28 to 30.8

Update page: https://sigilmods.app/patches/2025-11-21-5983

## 24 October 2025, build 5958 (nerfed)

Base stats:

- Bullet damage per boon: 1.15 to 1
- Headshot damage bonus: 1x to 0.75x

Call Bell:

- Explosion Damage spirit scaling: 1.5 to 1.7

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

Call Bell explosion damage falls 70 to 60, though spirit scaling rises 1.4 to 1.5, leaving a net reduction in burst.

Call Bell:

- Explosion Damage: 70 to 60
- Explosion Damage spirit scaling: 1.4 to 1.5

Update page: https://sigilmods.app/patches/2025-09-04-5902

## 28 August 2025, build 5869 (nerfed)

Call Bell cooldown 16s to 18s and Luggage Cart upgraded stun 1.5s to 1.2s both reduce his tools.

Call Bell:

- Cooldown: 16s to 18s

Luggage Cart:

- Stun Duration (upgrade 3): 1.5s to 1.2s

Update page: https://sigilmods.app/patches/2025-08-28-5869

## 22 August 2025, build 5818 (nerfed)

Dash 0.68s to 0.62s and air dash 0.47s to 0.43s both drop about 9%. Escape and repositioning are slightly shorter than first set.

Base stats:

- Air dash duration: 0.47s to 0.43s
- Dash duration: 0.68s to 0.62s
- Prerelease only: yes to no

Weapon:

- New ability

Melee:

- New ability

Call Bell:

- New ability

Doorway:

- New ability

Hotel Guest:

- New ability

Luggage Cart:

- New ability

Update page: https://sigilmods.app/patches/2025-08-22-5818

## 20 August 2025, build 5789 (buffed)

Ground dash 0.65s to 0.68s (+5%) and air dash 0.45s to 0.47s (+4%) give slightly more reach and escape distance.

Base stats:

- Air dash duration: 0.45s to 0.47s
- Dash duration: 0.65s to 0.68s

Update page: https://sigilmods.app/patches/2025-08-20-5789

## 18 August 2025, build 5747 (added)

- New hero

Weapon:

- Ability removed
- Ability removed

ability_doorman_ability03:

- Ability removed

ability_doorman_ult:

- Ability removed

Doorway:

- Ability removed

Luggage Drop:

- Ability removed

Update page: https://sigilmods.app/patches/2025-08-18-5747

All updates: https://sigilmods.app/patches

---

Sigil is a fan project and is not affiliated with Valve. Deadlock, its game data and names are Valve's; values here are read from the game files as published.
