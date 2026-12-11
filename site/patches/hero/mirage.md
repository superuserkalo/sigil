# Mirage changes in every Deadlock patch

> Every Deadlock update that changed Mirage, newest first: 77 updates since 26 Sep 2024, each value old to new from the game files. Buffed in 12, nerfed in 27. Latest: 29 Nov 2026.

77 Deadlock updates changed Mirage between 26 September 2024 and 29 November 2026, read from the game files. The latest, build 6889, buffed Mirage.

## 29 November 2026, build 6889 (buffed)

Weapon:

- Bullet damage: 14.8 to 15.39

Shared with most heroes:

- Max health: 670 to 695

Update page: https://sigilmods.app/patches/2026-11-29-6889

## 26 November 2026, build 6871 (adjusted)

Traveler:

- Behaviour flag: allow alt cast: off to on

Shared with most heroes:

- Bullet damage per boon: 0.3 to 0.315
- Health per boon: 45 to 47
- Max health: 730 to 670

Update page: https://sigilmods.app/patches/2026-11-26-6871

## 30 October 2026, build 6826 (adjusted)

Melee:

- Ability target types: CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_TROPHY_ENEMY to CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_PICKUP_ENEMY

Traveler:

- Ability upgrades 1: Property upgrades: movement speed bonus duration: bonus 12, property name MovementSpeedBonusDuration to removed
- Ability upgrades 2: Property upgrades 2: scale stat filter ETechPower, upgrade type EAddToScale, bonus 0.6, property name CombatBarrier to removed
- Ability upgrades 3: Property upgrades: ability cooldown: bonus -90, property name AbilityCooldown to removed
- Ability upgrades 3: Property upgrades: combat barrier: none to scale stat filter ETechPower, upgrade type EAddToScale, bonus 0.8, property name CombatBarrier
- Ability upgrades 3: Property upgrades: uninterruptible by damage: none to bonus 1, property name UninterruptibleByDamage
- Barrier: 0 to 400
- Interrupt Cooldown: 4s to 5s
- Interrupted by: glitched: off to on
- Interrupted by: immobilized: off to on
- Interrupted by: is asleep: off to on
- Interrupted by: silence movement abilites: off to on
- Move Speed Duration: 0s to 12s
- Wait Time: 2s to 3s
- Move Speed Duration (upgrade 1): 12s to removed
- Barrier (upgrade 2): 400 to removed
- Barrier spirit scaling (upgrade 2): 0.6 to removed
- Cooldown (upgrade 2): none to -65s
- Barrier spirit scaling (upgrade 3): none to 0.8
- Cooldown (upgrade 3): -90s to removed
- Uninterruptible by damage (upgrade 3): none to 1

Update page: https://sigilmods.app/patches/2026-10-30-6826

## 20 October 2026, build 6801 (adjusted)

Dust Devil's evasion modifier gains an extendable flag and Fire Scarabs projectile data is restructured. No values change.

Dust Devil:

- Whirlwind evasion modifier: Duration extendible: none to yes

Fire Scarabs:

- M projectile info: block of 5 values to removed
- Projectile infos: none to block of 1 value

Update page: https://sigilmods.app/patches/2026-10-20-6801

## 29 September 2026, build 6711 (adjusted)

Djinn's Mark gains a reveal effect, a plus, while Traveler loses its unstoppable immunity, a minus; the net is close.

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

Djinn's Mark:

- New modifier: reveal modifier (auto intrinsic modifiers: mirage sand phantom proc: passive victim modifier: reveal modifier)
- Weapon info: block of 2 values to removed
- Weapon infos: none to block of 1 value

Dust Devil:

- New modifier: mover (additional tornado mover)
- Tornado aura: M modifier provided by aura: Lift modifier: Hold in place modifier: Enabled state mask: MODIFIER_STATE_IMMOBILIZED | MODIFIER_STATE_MOVEMENT_ABILITY_RESTRICTED | MODIFIER_STATE_SILENCE_MOVEMENT_ABILITES | MODIFIER_STATE_DASH_DISABLED_DEBUFF | MO... to MODIFIER_STATE_IMMOBILIZED | MODIFIER_STATE_MOVEMENT_ABILITY_ACTIVATION_RESTRICTED | MODIFIER_STATE_SILENCE_MOVEMENT_ABILITES | MODIFIER_STATE_DASH_DISABLED_...
- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Fire Scarabs:

- Num beetles: none to 1
- Spread angle degrees: none to 60
- Weapon info: block of 10 values to removed
- Weapon infos: none to block of 1 value

Traveler:

- Removed modifier: unstoppable (immunity modifier)
- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Update page: https://sigilmods.app/patches/2026-09-29-6711

## 16 September 2026, build 6694 (nerfed)

Djinn's Mark:

- Move Speed (upgrade 1): 60% to 48%

Dust Devil:

- Move Speed: 30% to 24%

Update page: https://sigilmods.app/patches/2026-09-16-6694

## 28 July 2026, build 6642 (nerfed)

Djinn's Mark:

- Max Frequency (upgrade 3): -1s to -0.75s

Dust Devil:

- Ability upgrades 3: Property upgrades: hold in place duration: bonus 0.3, property name HoldInPlaceDuration to removed
- Lift Duration (upgrade 3): 0.3s to removed

Fire Scarabs:

- Ability upgrades 2: Property upgrades: steal duration: none to bonus 2, property name StealDuration
- Steal Duration: 7s to 5s
- Charges (upgrade 2): 2 to 1
- Steal Duration (upgrade 2): none to 2s

Update page: https://sigilmods.app/patches/2026-07-28-6642

## 9 July 2026, build 6627 (nerfed)

Djinn's Mark:

- Cooldown: 3s to 2.75s
- Max Frequency: 3s to 2.75s
- Cooldown (upgrade 3): -1s to -0.75s

Dust Devil:

- Damage spirit scaling (upgrade 3): 1 to 0.6

Fire Scarabs:

- Damage Per Second spirit scaling (upgrade 3): 0.17 to 0.13

Traveler:

- Cooldown (upgrade 3): -70s to -90s

Update page: https://sigilmods.app/patches/2026-07-09-6627

## 30 June 2026, build 6601 (nerfed)

Traveler cooldown rises from 120s to 140s, and its T3 cut shrinks from -80s to -70s. Teleport access is a core tool.

Base stats:

- Level info: 38 values changed

Traveler:

- Ability properties: Ability cooldown: Street brawl value: 95 to 110
- Cooldown: 120s to 140s
- Cooldown (upgrade 3): -80s to -70s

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

Dust Devil:

- Ability properties: Tech armor damage reduction: Provided property type: MODIFIER_VALUE_TECH_ARMOR_DAMAGE_RESIST_REDUCTION to MODIFIER_VALUE_TECH_RESIST_REDUCTION

Update page: https://sigilmods.app/patches/2026-06-03-6541

## 22 May 2026, build 6514 (adjusted)

Base stats:

- Map mod cost bonuses: 60 values changed

Fire Scarabs:

- State after cast: busy with action: on to off
- State after cast: in ability allow zoom: off to on
- State before cast: busy with action: on to off
- State before cast: in ability allow zoom: off to on

Shared with most heroes:

- Health per boon: 50 to 47
- Max health: 740 to 730

Update page: https://sigilmods.app/patches/2026-05-22-6514

## 30 April 2026, build 6468 (nerfed)

Base health regen falls from 2 to 1.5 and Fire Scarabs steal duration drops from 8s to 7s, weakening his sustain and disruption.

Base stats:

- Health regen: 2/s to 1.5/s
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

Fire Scarabs:

- Steal Duration: 8s to 7s

Shared with most heroes:

- Health per boon: 57 to 50

Update page: https://sigilmods.app/patches/2026-04-30-6468

## 10 April 2026, build 6444 (nerfed)

Djinn's Mark:

- Base Damage spirit scaling: 0.38 to 0.35

Fire Scarabs:

- Damage Per Second: 9 to 8
- Damage Per Second spirit scaling: 0.12 to 0.1

Update page: https://sigilmods.app/patches/2026-04-10-6444

## 1 April 2026, build 6428 (adjusted)

Djinn's Mark:

- Auto intrinsic modifiers: mirage sand phantom proc: Passive victim modifier: Attributes: none to MODIFIER_ATTRIBUTE_MULTIPLE

Update page: https://sigilmods.app/patches/2026-04-01-6428

## 25 March 2026, build 6413 (nerfed)

Djinn's Mark:

- Base Damage spirit scaling: 0.44 to 0.38

Dust Devil:

- Ability upgrades 3: Property upgrades: hold in place duration: none to bonus 0.3, property name HoldInPlaceDuration
- Cooldown: 32s to 36s
- Cooldown (upgrade 2): -8s to -12s
- Lift Duration (upgrade 3): none to 0.3s

Fire Scarabs:

- Damage Per Second: 10 to 9
- Damage Per Second (upgrade 1): 8 to 7
- Damage Per Second spirit scaling (upgrade 3): 0.23 to 0.17

Update page: https://sigilmods.app/patches/2026-03-25-6413

## 21 March 2026, build 6403 (buffed)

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

Djinn's Mark:

- Base Damage spirit scaling: 0.5115 to 0.44
- Slow Duration (upgrade 1): 0.5s to 0.8s
- Djinn's Mark Duration (upgrade 2): 2.5s to 3s

Dust Devil:

- Radius: 3.5m to 4m
- Recast Window (upgrade 3): 5s to 6s

Fire Scarabs:

- Ability upgrades 1: Property upgrades: DPS: none to bonus 8, property name DPS
- Ability upgrades 1: Property upgrades: health steal: bonus 50, property name HealthSteal to removed
- Ability upgrades 3: Property upgrades: DPS: none to scale stat filter ETechPower, upgrade type EAddToScale, bonus 0.23, property name DPS
- Ability upgrades 3: Property upgrades: health steal: scale stat filter ETechPower, upgrade type EAddToScale, bonus 1.2, property name HealthSteal to removed
- Ability upgrades 3: Property upgrades: incoming damage percent from caster: bonus 10, property name IncomingDamagePercentFromCaster to removed
- Ability upgrades 3: Property upgrades: outgoing damage penalty percent: none to bonus -15, property name OutgoingDamagePenaltyPercent
- Cast Range: 20m to 0m
- Damage Penalty: none to -20%
- Damage Per Second: none to 10
- Damage Per Second spirit scaling: none to 0.12
- Damage Taken: 10% to removed
- Max HP Steal Per Bullet: 70 to removed
- Max HP Steal Per Bullet spirit scaling: 0.8 to removed
- New modifier: mirage fire scarabs health loss (stat stolen debuff modifier)
- Removed modifier: mirage fire scarabs watcher (steal watcher modifier)
- Steal Duration: 14s to 8s
- Damage Per Second (upgrade 1): none to 8
- Max HP Steal Per Bullet (upgrade 1): 50 to removed
- Damage Penalty (upgrade 3): none to -15%
- Damage Per Second spirit scaling (upgrade 3): none to 0.23
- Damage Taken (upgrade 3): 10% to removed
- Max HP Steal Per Bullet spirit scaling (upgrade 3): 1.2 to removed

Traveler:

- Behaviour flag: can cancel during cast delay: off to on
- Behaviour flag: require ability button to cancel: off to on
- Cooldown: 145s to 120s
- Interrupt Cooldown: 6s to 4s
- Objective offset: none to 300
- Wait Time: 3s to 2s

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

## 10 March 2026, build 6384 (buffed)

Fire Scarabs cooldown falls 45s to 35s, and Traveler adds 20% bonus fire rate at upgrade 1. Clearly more pressure on both fronts.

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

Fire Scarabs:

- Cooldown: 45s to 35s

Traveler:

- Ability upgrades 1: Property upgrades: bonus fire rate: none to bonus 20, property name BonusFireRate
- Buff modifier: Auto register modifier value from ability property name: BonusFireRate
- Fire Rate (upgrade 1): none to 20%

Shared with most heroes:

- Health per boon: 44 to 52
- Max health: 700 to 740

Update page: https://sigilmods.app/patches/2026-03-10-6384

## 6 March 2026, build 6364 (buffed)

Djinn's Mark gets a -1s max frequency and a bonus -1 proc cooldown at upgrade 3, so the mark procs more often in late fights.

Djinn's Mark:

- Ability upgrades 3: Property upgrades: proc cooldown: none to bonus -1, property name ProcCooldown
- Max Frequency (upgrade 3): none to -1s

Update page: https://sigilmods.app/patches/2026-03-06-6364

## 6 March 2026, build 6362 (adjusted)

Traveler:

- Ability properties: Ability cooldown: Street brawl value: 60 to 95

Update page: https://sigilmods.app/patches/2026-03-06-6362

## 6 March 2026, build 6359 (adjusted)

Base stats:

- Bullet damage per boon: 0.5 to 0.3

Weapon:

- Bullet damage: 15.25 to 14.8

Djinn's Mark:

- Ability upgrades 3: Property upgrades: stun duration: none to bonus 0.5, property name StunDuration
- Auto intrinsic modifiers: mirage sand phantom proc: Passive victim modifier: Slow modifier: Auto register modifier value from ability property name: MovementSpeedSlow to removed
- Cooldown: 2.6s to 3s
- Damage Per Mark: none to 2
- Djinn's Mark Duration: 4.5s to 5s
- Max Frequency: none to 3s
- Max Stacks: 8 to 4
- Removed modifier: mirage sand phantom (sand phantom modifier)
- Removed modifier: mirage sand phantom whirlwind evasion (whirlwind evasion modifier)
- Reveal Duration: 3s to 6s
- Base Damage (upgrade 2): 8.1 to 20
- Cooldown (upgrade 3): -0.75s to -1s
- Max Stacks (upgrade 3): 4 to 1
- Stun Duration (upgrade 3): none to 0.5s

Dust Devil:

- Ability upgrades 1: Property upgrades: damage: none to bonus 60, property name Damage
- Ability upgrades 1: Property upgrades: hold in place duration: bonus 0.4, property name HoldInPlaceDuration to removed
- Ability upgrades 2: Property upgrades: whirlwind evasion chance: none to bonus 30, property name WhirlwindEvasionChance
- Ability upgrades 3: Property upgrades: damage: none to scale stat filter ETechPower, upgrade type EAddToScale, bonus 1.0, property name Damage
- Ability upgrades 3: Property upgrades: recast window: none to bonus 5, property name RecastWindow
- Ability upgrades 3: Property upgrades: whirlwind evasion chance: bonus 20, property name WhirlwindEvasionChance to removed
- Bullet Evasion Chance: 25% to 30%
- Bullet Evasion Duration: 3.5s to 4s
- Damage spirit scaling: 0.651 to 0.3
- Damping factor: 0.3 to 0.1
- Lift Duration: 1s to 0.3s
- Move Speed: none to 30%
- New modifier: slow (tornado aura: m modifier provided by aura: slow modifier)
- Slow Duration: none to 3s
- Whirlwind evasion modifier: Class: modifier_mirage_sand_phantom_whirlwind_evasion to modifier_mirage_tornado_evasion
- Damage (upgrade 1): none to 60
- Lift Duration (upgrade 1): 0.4s to removed
- Bullet Evasion Chance (upgrade 2): none to 30%
- Cooldown (upgrade 2): -14s to -8s
- Bullet Evasion Chance (upgrade 3): 20% to removed
- Damage spirit scaling (upgrade 3): none to 1
- Recast Window (upgrade 3): none to 5s

Fire Scarabs:

- Ability charges conditionally: 1 to removed
- Ability targeting shape: CITADEL_ABILITY_TARGETING_SHAPE_CIRCLE to CITADEL_ABILITY_TARGETING_SHAPE_SPHERE
- Ability upgrades 1: Property upgrades: ability cooldown: bonus -15, property name AbilityCooldown to removed
- Ability upgrades 1: Property upgrades: health steal: none to bonus 50, property name HealthSteal
- Ability upgrades 1: Property upgrades: launch window cooldown: bonus -15, property name LaunchWindowCooldown to removed
- Ability upgrades 2: Property upgrades: ability charges: none to bonus 2, property name AbilityCharges
- Ability upgrades 2: Property upgrades: bullet armor reduction: bonus -8, property name BulletArmorReduction to removed
- Ability upgrades 3: Property upgrades: health steal: Scale stat filter: none to ETechPower
- Ability upgrades 3: Property upgrades: incoming damage percent from caster: none to bonus 10, property name IncomingDamagePercentFromCaster
- Behaviour flag: dont interrupt slide on cast: off to on
- Behaviour flag: no target: off to on
- Behaviour flag: projectile fired as bullet: on to off
- Bullet radius: 35 to 50
- Bullet Resist: -8% to removed
- Cast Range: 0m to 20m
- Charges: 4 to 2
- Cooldown: 40s to 45s
- Cooldown: 40s to removed
- Damage Taken: none to 10%
- Debuff Duration: 14s to removed
- Health Stealing Duration: 4s to removed
- Hero stack: 3 to removed
- Launch Window: 8s to removed
- M projectile info: Speed: none to 2106
- M projectile info: Trigger radius: none to 15
- Max HP Steal Per Bullet: 45 to 70
- Max HP Steal Per Bullet spirit scaling: 1.023 to 0.8
- Non hero stack: 1 to removed
- Radius: 1m to removed
- Removed modifier: mirage fire beetles debuff (debuff modifier)
- Removed modifier: mirage fire beetles launch window (caster modifier)
- Removed modifier: mirage stat steal debuff (stat steal modifier)
- Stat steal damage instances: 5 to removed
- Steal watcher modifier: Heal modifier: Enabled state mask: none to MODIFIER_STATE_DO_NOT_ADJUST_HEALTH_ON_MAXHEALTH_CHANGE
- Steal watcher modifier: Stat stolen debuff modifier: Attributes: MODIFIER_ATTRIBUTE_MULTIPLE to removed
- Steal watcher modifier: Stat stolen debuff modifier: Enabled state mask: MODIFIER_STATE_SIPHON_BULLET_LOSS to MODIFIER_STATE_HAS_FIREBEETLES_DEBUFF
- Steal watcher modifier: Stat stolen debuff modifier: Heal modifier: Enabled state mask: none to MODIFIER_STATE_DO_NOT_ADJUST_HEALTH_ON_MAXHEALTH_CHANGE
- Weapon info: Penetration percent: 100 to removed
- Cooldown (upgrade 1): -15s to removed
- Cooldown (upgrade 1): -15s to removed
- Max HP Steal Per Bullet (upgrade 1): none to 50
- Bullet Resist (upgrade 2): -8% to removed
- Charges (upgrade 2): none to 2
- Damage Taken (upgrade 3): none to 10%
- Max HP Steal Per Bullet (upgrade 3): 63 to removed
- Max HP Steal Per Bullet spirit scaling (upgrade 3): none to 1.2

Traveler:

- Ability properties: Ability channel time: M subclass scale function: Function disabled: yes to removed
- Ability target types: CITADEL_UNIT_TARGET_HERO | CITADEL_UNIT_TARGET_BOSS_FRIENDLY | CITADEL_UNIT_TARGET_BUILDING_FRIENDLY to removed
- Ability targeting location: CITADEL_ABILITY_TARGETING_LOCATION_MINIMAP_UNIT to CITADEL_ABILITY_TARGETING_LOCATION_MINIMAP_GROUND
- Ability upgrades 1: Property upgrades: ability cooldown: bonus -35, property name AbilityCooldown to removed
- Ability upgrades 1: Property upgrades: movement speed bonus duration: none to bonus 12, property name MovementSpeedBonusDuration
- Ability upgrades 2: Property upgrades 2: none to scale stat filter ETechPower, upgrade type EAddToScale, bonus 0.6, property name CombatBarrier
- Ability upgrades 3: Property upgrades: ability cooldown: none to bonus -80, property name AbilityCooldown
- Ability upgrades 3: Property upgrades: immunity duration: bonus 3, property name ImmunityDuration to removed
- Behaviour flag: can cast on zipline: off to on
- Behaviour flag: castable while busy: off to on
- Behaviour flag: channelled: on to off
- Buff modifier: Auto register modifier value from ability property name: CombatBarrier
- Cast Delay: 0.01s to 0s
- Channel Duration: 2.5s to 0s
- Cooldown: 155s to 145s
- Fire Rate: 26% to removed
- Fire rate max duration: 10 to removed
- Interrupt Cooldown: none to 6s
- Move Speed: 2m to 0m
- Move Speed Duration: 4s to 0s
- New modifier: notification (interrupt notification modifier)
- Removed modifier: mirage traveler fire rate (fire rate modifier)
- Wait Time: none to 3s
- Cooldown (upgrade 1): -35s to removed
- Move Speed (upgrade 1): 2m to 3m
- Move Speed Duration (upgrade 1): none to 12s
- Barrier (upgrade 2): none to 400
- Barrier spirit scaling (upgrade 2): none to 0.6
- Buff target (upgrade 2): 1 to removed
- Cooldown (upgrade 3): none to -80s
- Immunity Duration (upgrade 3): 3s to removed

Update page: https://sigilmods.app/patches/2026-03-06-6359

## 20 February 2026, build 6332 (adjusted)

Fire Scarabs get a cast-completed action hook with no value change, so there is no balance effect in the data.

Fire Scarabs:

- Ag2 cast completed action: none to scarab_cast_completed

Update page: https://sigilmods.app/patches/2026-02-20-6332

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

Traveler's fire rate falls from 30% to 26%, a small cut to her gun output.

Traveler:

- Ability properties: Ability cooldown: Street brawl value: none to 60
- Fire Rate: 30% to 26%

Update page: https://sigilmods.app/patches/2026-01-30-6211

## 26 January 2026, build 6169 (adjusted)

Melee target flag change only; the new flag text is cut off, so the real impact is unclear.

Melee:

- Ability target flags: CITADEL_UNIT_TARGET_FLAG_PENETRATE_INVULNERABLE to CITADEL_UNIT_TARGET_FLAG_PENETRATE_INVULNERABLE | CITADEL_UNIT_TARGET_FLAG_ALLOW_SMALL_DEPLOYABLES

Update page: https://sigilmods.app/patches/2026-01-26-6169

## 23 January 2026, build 6152 (nerfed)

Fire Scarabs:

- Ability upgrades 1: Property upgrades: ability cooldown: none to bonus -15, property name AbilityCooldown
- Cooldown: 0s to 40s
- Cooldown (upgrade 1): none to -15s

Update page: https://sigilmods.app/patches/2026-01-23-6152

## 22 January 2026, build 6127 (adjusted)

A new Melee ability is added, and the rest are technical flags with a draft weight. The new melee cannot be judged from the data.

Base stats:

- Item draft weights: none to block of 176 values

Weapon:

- Ability properties: Ability charges: Disable value: 0 to -1
- Weapon info: Damage force: none to 50
- Weapon info: Zoom fov relative: none to -40

Melee:

- New ability

Djinn's Mark:

- Ability properties: Ability charges: Disable value: 0 to -1

Fire Scarabs:

- Ability properties: Ability charges: Disable value: 0 to -1

Tornado:

- Ability properties: Ability charges: Disable value: 0 to -1

Traveler:

- Ability properties: Ability charges: Disable value: 0 to -1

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

## 16 December 2025, build 6044 (nerfed)

Bullet damage per boon 0.616 to 0.5 (-19%) hits her core scaling. Djinn's Mark range 45m to 40m and move speed 7.3 to 7 also drop.

Base stats:

- Bullet damage per boon: 0.616 to 0.5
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
- Move speed: 7.3m/s to 7m/s

Djinn's Mark:

- Cooldown: 2.5s to 2.6s
- Proc Max Range: 45m to 40m

Traveler:

- Cooldown: 145s to 155s
- Cooldown (upgrade 1): -25s to -35s

Shared with most heroes:

- Sprint speed: 2m/s to 1.6m/s

Update page: https://sigilmods.app/patches/2025-12-16-6044

## 23 November 2025, build 6008 (changed)

Shared with most heroes:

- Max health: 650 to 700

Update page: https://sigilmods.app/patches/2025-11-23-6008

## 22 November 2025, build 6001 (nerfed)

Bullet damage 16.06 to 15.25 (-5%). Small trim to his gun, which matters less than his ability damage.

Weapon:

- Bullet damage: 16.06 to 15.25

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

Djinn's Mark:

- Base Damage (upgrade 2): 9 to 8.1

Fire Scarabs:

- Max HP Steal Per Bullet: 37 to 45
- Max HP Steal Per Bullet (upgrade 3): 70 to 63

Traveler:

- Ability target types: CITADEL_UNIT_TARGET_HERO to CITADEL_UNIT_TARGET_HERO | CITADEL_UNIT_TARGET_BOSS_FRIENDLY | CITADEL_UNIT_TARGET_BUILDING_FRIENDLY
- Ability upgrades 1: Property upgrades: ability cooldown: none to bonus -25, property name AbilityCooldown
- Cooldown: 160s to 145s
- Cooldown (upgrade 1): none to -25s

Shared with most heroes:

- Bullet damage per boon: 0.56 to 0.616
- Stamina cooldown: 5s to 5.263s
- Bullet damage: 14.6 to 16.06

Update page: https://sigilmods.app/patches/2025-11-21-5983

## 2 October 2025, build 5920 (buffed)

Djinn's Mark upgrade 3 gains a -0.75s cooldown reduction, which helps reuse.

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

Djinn's Mark:

- Ability properties: Ability cooldown: M subclass scale function: Function disabled: yes to removed
- Ability upgrades 3: Property upgrades: ability cooldown: none to bonus -0.75, property name AbilityCooldown
- Ability upgrades 3: Property upgrades: proc cooldown: bonus -0.75, property name ProcCooldown to removed
- Max Frequency: 2.5s to removed
- Cooldown (upgrade 3): none to -0.75s
- Max Frequency (upgrade 3): -0.75s to removed

Update page: https://sigilmods.app/patches/2025-10-02-5920

## 4 September 2025, build 5902 (buffed)

Fire Scarabs max HP steal per bullet at upgrade 3 rises from 60 to 70, a modest sustain increase.

Fire Scarabs:

- Max HP Steal Per Bullet (upgrade 3): 60 to 70

Update page: https://sigilmods.app/patches/2025-09-04-5902

## 18 August 2025, build 5747 (nerfed)

Base stats:

- Hero tags: none to #Citadel_Mirage_HeroTag_1, #Citadel_Mirage_HeroTag_2, #Citadel_Mirage_HeroTag_3
- Hero type: none to ECitadelHeroType_Assassin
- Prerelease only: none to no

Weapon:

- Bullet speed: none to 32600
- Spread (standing): 1.2 to 1.5
- Weapon info: Aiming move spread penalty: 0.0, 0.15 to removed
- Weapon info: Bullet speed curve: block of 4 values to removed
- Weapon info: Standing move spread penalty: 0.0, 1.2 to removed
- Weapon info: Standing shoot spread penalty: 0.0, 0.5 to removed

Djinn's Mark:

- Ability properties: Proc damage base: Is ability damage property: none to yes
- Bullet speed: none to 10000
- Weapon info: Bullet speed curve: block of 4 values to removed

Fire Scarabs:

- Ability properties: Health steal: Is ability damage property: none to yes
- Bullet speed: none to 3000
- New block: stat steal duration scale function (ability properties: stat steal duration: m subclass scale function)
- Weapon info: Bullet speed curve: block of 4 values to removed

Tornado:

- Ability properties: Damage: Is ability damage property: none to yes
- Bullet speed: none to 10000
- Weapon info: Bullet speed curve: block of 4 values to removed

Traveler:

- Bullet speed: none to 10000
- Weapon info: Bullet speed curve: block of 4 values to removed

Update page: https://sigilmods.app/patches/2025-08-18-5747

## 1 August 2025, build 5714 (adjusted)

Weapon:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Djinn's Mark:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Fire Scarabs:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Tornado:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Traveler:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Update page: https://sigilmods.app/patches/2025-08-01-5714

## 29 July 2025, build 5706 (nerfed)

Base stats:

- Air dash distance: none to 8m
- Air dash duration: none to 0.47s
- Dash distance: none to 10m
- Dash duration: none to 0.68s
- M ground dash position curve: none to block of 4 values

Weapon:

- Bullet damage: 16.2 to 14.6
- Move speed while shooting: 70% to 75%

Shared with most heroes:

- Light melee damage: 63 to 50

Update page: https://sigilmods.app/patches/2025-07-29-5706

## 4 July 2025, build 5688 (nerfed)

Tornado damage 70 to 65 and travel speed 945 to 24; Traveler cooldown 145s to 160s. Djinn's Mark base damage 12 to 11 also drops.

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

- Time between shots: 0.35s to 0.3675s

Djinn's Mark:

- Base Damage: 12 to 11
- Boss damage scale: 0.7 to 1
- Proc Max Range: none to 45m
- Base Damage (upgrade 2): 10 to 9

Fire Scarabs:

- Boss damage scale: 0.7 to 1
- Max HP Steal Per Bullet: 40 to 37
- Max HP Steal Per Bullet (upgrade 3): 65 to 60

Tornado:

- Boss damage scale: 0.7 to 1
- Damage: 70 to 65
- M projectile info: block of 7 values to removed
- Removed modifier: mirage tornado caster (caster modifier)
- Tornado speed: 945 to 24

Traveler:

- Boss damage scale: 0.7 to 1
- Cooldown: 145s to 160s

Shared with most heroes:

- Spirit power per boon: 1.25 to 1.1

Update page: https://sigilmods.app/patches/2025-07-04-5688

## 19 June 2025, build 5674 (nerfed)

Tornado lift falls from 2 to 0.5 (-75%), so enemies are barely raised and its airborne setup and disruption are much weaker.

Tornado:

- Distance above ground: 2 to 0.5

Update page: https://sigilmods.app/patches/2025-06-19-5674

## 17 June 2025, build 5668 (adjusted)

Headshot multiplier 1.9 to 1.8 is a small cut. Boss damage scale rises from 0.6 to 0.7 on four abilities.

Base stats:

- Level info: 48 values changed

Weapon:

- Headshot multiplier (far): 1.9x to 1.8x
- Headshot multiplier (near): 1.9x to 1.8x

Djinn's Mark:

- Boss damage scale: 0.6 to 0.7

Fire Scarabs:

- Boss damage scale: 0.6 to 0.7

Tornado:

- Boss damage scale: 0.6 to 0.7

Traveler:

- Boss damage scale: 0.6 to 0.7

Shared with most heroes:

- Bullet damage per boon: 0.9 to 0.56
- Health per boon: 71 to 44
- Melee damage per boon: 2.53 to 1.58
- Spirit power per boon: 2 to 1.25

Update page: https://sigilmods.app/patches/2025-06-17-5668

## 30 May 2025, build 5657 (nerfed)

Djinn's Mark multiplier duration 4s to 2.5s (-38%) shortens the window where his damage boost applies, cutting burst follow-up.

Djinn's Mark:

- Multiplier Duration (upgrade 2): 4s to 2.5s

Update page: https://sigilmods.app/patches/2025-05-30-5657

## 28 May 2025, build 5652 (adjusted)

Traveler:

- Removed modifier: test (teleport modifier)

Update page: https://sigilmods.app/patches/2025-05-28-5652

## 27 May 2025, build 5648 (adjusted)

Base stats:

- Level info 26: Use standard upgrade: no to yes

Update page: https://sigilmods.app/patches/2025-05-27-5648

## 21 May 2025, build 5636 (changed)

Shared with most heroes:

- Melee damage per boon: 2.6714 to 2.53

Update page: https://sigilmods.app/patches/2025-05-21-5636

## 19 May 2025, build 5624 (buffed)

Boss damage scale rises 0.5 to 0.6 on Djinn's Mark, Fire Scarabs, Tornado and Traveler; boss fights only.

Djinn's Mark:

- Boss damage scale: 0.5 to 0.6

Fire Scarabs:

- Boss damage scale: 0.5 to 0.6

Tornado:

- Boss damage scale: 0.5 to 0.6

Traveler:

- Boss damage scale: 0.5 to 0.6

Update page: https://sigilmods.app/patches/2025-05-19-5624

## 11 May 2025, build 5583 (nerfed)

Djinn's Mark base damage scaling drops 0.55 to 0.5115 and Tornado damage scaling falls 0.7 to 0.651.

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

Djinn's Mark:

- Base Damage spirit scaling: 0.55 to 0.5115

Fire Scarabs:

- Max HP Steal Per Bullet spirit scaling: 1.1 to 1.023

Tornado:

- Damage spirit scaling: 0.7 to 0.651

Update page: https://sigilmods.app/patches/2025-05-11-5583

## 9 May 2025, build 5577 (buffed)

Tornado:

- Tornado aura: M modifier provided by aura: Lift modifier: Duration reducible: none to no

Update page: https://sigilmods.app/patches/2025-05-09-5577

## 8 May 2025, build 5554 (adjusted)

Fire Scarabs max HP steal per bullet 50 to 40 and spirit scaling 1.4 to 1.1 reduce steal; Djinn's Mark duration 2.5s to 4s helps.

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

Djinn's Mark:

- Behaviour flag: do not allow spam proc: off to on
- Multiplier Duration (upgrade 2): 2.5s to 4s

Fire Scarabs:

- Ag2 casting action: none to scarab_casting
- Max HP Steal Per Bullet: 50 to 40
- Max HP Steal Per Bullet spirit scaling: 1.4 to 1.1
- Max HP Steal Per Bullet (upgrade 3): 80 to 65

Tornado:

- Ag2 casting action: none to tornado_casting
- Ag2 channeling action: none to tornado_channeling
- Behaviour flag: dont trigger spell block: on to off

Traveler:

- Ag2 casting action: none to teleport_casting
- Ag2 channeling action: none to teleport_channeling

Shared with most heroes:

- Health per boon: 37 to 71
- Max health: 500 to 650

Update page: https://sigilmods.app/patches/2025-05-08-5554

## 17 April 2025, build 5530 (nerfed)

Base stats:

- Max health: 550 to 500

Djinn's Mark:

- Movement Slow (upgrade 1): 80% to 60%

Fire Scarabs:

- Bullet Resist: -10% to -8%

Update page: https://sigilmods.app/patches/2025-04-17-5530

## 4 April 2025, build 5524 (nerfed)

Djinn's Mark:

- Multiplier Duration (upgrade 2): 4s to 2.5s

Shared with most heroes:

- Sprint speed: 1.5m/s to 2m/s

Update page: https://sigilmods.app/patches/2025-04-04-5524

## 19 March 2025, build 5517 (changed)

Shared with most heroes:

- Sprint speed: 1m/s to 1.5m/s

Update page: https://sigilmods.app/patches/2025-03-19-5517

## 25 February 2025, build 5496 (nerfed)

Tornado gains a 0.1s cast delay and is now interrupted by chained abilities, making its timing less reliable.

Base stats:

- Readability: 1 to removed

Weapon:

- Ag2 source name: none to weapon
- Cancel ability key: +in_cancel_ability to removed

Djinn's Mark:

- Cancel ability key: +in_cancel_ability to removed

Fire Scarabs:

- Cancel ability key: +in_cancel_ability to removed

Tornado:

- Cancel ability key: +in_cancel_ability to removed
- Cast Delay: 0s to 0.1s
- Caster modifier: Enabled state mask: none to MODIFIER_STATE_ABILITY_MOVEMENT
- Interrupted by: chained: off to on

Traveler:

- Cancel ability key: +in_cancel_ability to removed

Shared with most heroes:

- Sprint speed: 0.5m/s to 1m/s

Update page: https://sigilmods.app/patches/2025-02-25-5496

## 28 January 2025, build 5481 (adjusted)

Weapon:

- Boss damage scale: none to 1

Djinn's Mark:

- Boss damage scale: none to 0.5

Fire Scarabs:

- Boss damage scale: none to 0.5

Tornado:

- Boss damage scale: none to 0.5

Traveler:

- Boss damage scale: none to 0.5

Update page: https://sigilmods.app/patches/2025-01-28-5481

## 27 January 2025, build 5477 (buffed)

Tornado drops its boss damage percent from 50 to null, improving its value against objectives.

Tornado:

- Boss damage percent: 50 to removed

Update page: https://sigilmods.app/patches/2025-01-27-5477

## 19 January 2025, build 5474 (adjusted)

Fire Scarabs loses base HP steal but gains much more spirit scaling. It is weaker early and stronger for high-spirit builds.

Fire Scarabs:

- Max HP Steal Per Bullet: 75 to 50
- Max HP Steal Per Bullet spirit scaling: 0.9 to 1.4

Shared with most heroes:

- Bullet damage per boon: 1 to 0.9
- Bullet damage: 18 to 16.2

Update page: https://sigilmods.app/patches/2025-01-19-5474

## 17 January 2025, build 5458 (adjusted)

Base stats:

- Seasonal bodygroup: hat to removed

Update page: https://sigilmods.app/patches/2025-01-17-5458

## 31 December 2024, build 5451 (nerfed)

Fire Scarabs max HP steal per bullet falls 90 to 75, cutting the sustain Mirage gets from each hit.

Fire Scarabs:

- Max HP Steal Per Bullet: 90 to 75

Update page: https://sigilmods.app/patches/2024-12-31-5451

## 21 December 2024, build 5448 (nerfed)

Fire Scarabs:

- Bullet Resist (upgrade 2): -10% to -8%

Update page: https://sigilmods.app/patches/2024-12-21-5448

## 17 December 2024, build 5437 (adjusted)

Base stats:

- Seasonal bodygroup: none to hat

Update page: https://sigilmods.app/patches/2024-12-17-5437

## 14 December 2024, build 5433 (adjusted)

Fire Scarabs and Traveler changed with unlabeled values and a new stat steal debuff. Net direction is unclear.

Djinn's Mark:

- Ability properties: Movement speed slow: Stats usage flags: none to ConditionallyApplied
- Ability properties: Movement speed slow: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Whirlwind evasion chance: Stats usage flags: none to ConditionallyApplied
- Ability properties: Whirlwind evasion chance: Usage flags: APUsageFlag_ModifierConditional to removed

Fire Scarabs:

- Ability properties: Bullet armor reduction: Stats usage flags: none to ConditionallyApplied
- Ability properties: Bullet armor reduction: Usage flags: APUsageFlag_ModifierConditional to removed
- Damage interval: 0.5s to removed
- Heal vs Non-Heroes: 25% to removed
- Launch Window: 5s to 8s
- Max Stacks: 1 to 100
- New modifier: mirage stat steal debuff (stat steal modifier)
- Removed modifier: mirage fire beetles recently debuffed (recently debuffed modifier)
- Stat steal damage instances: none to 5
- Stat steal duration: none to 4

Tornado:

- Ability properties: Target bullet evasion chance: Stats usage flags: none to ConditionallyApplied
- Ability properties: Target bullet evasion chance: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Tech armor damage reduction: Stats usage flags: none to ConditionallyApplied
- Ability properties: Tech armor damage reduction: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Whirlwind evasion chance: Stats usage flags: none to ConditionallyApplied
- Ability properties: Whirlwind evasion chance: Usage flags: APUsageFlag_ModifierConditional to removed
- Behaviour flag: deactivate crouch toggle on cast: off to on

Traveler:

- Ability properties: Bonus fire rate: Stats usage flags: none to ConditionallyApplied
- Ability properties: Bonus fire rate: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Bonus move speed: Stats usage flags: none to ConditionallyApplied
- Ability properties: Bonus move speed: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability upgrades 2: Property upgrades: ability cooldown: bonus -55.0, property name AbilityCooldown to removed
- Ability upgrades 2: Property upgrades: buff target: none to bonus 1, property name BuffTarget
- Immunity modifier: Status effect priority: 25 to 0
- Buff target (upgrade 2): none to 1
- Cooldown (upgrade 2): -55s to removed

Shared with most heroes:

- Sprint speed: 0m/s to 0.5m/s

Update page: https://sigilmods.app/patches/2024-12-14-5433

## 21 November 2024, build 5375 (nerfed)

Tornado speed 1050 to 945 and Traveler cooldown 130s to 145s weaken his escape. Upgrade 2 -40s to -55s partly offsets it.

Base stats:

- Boon count per boon: none to 1

Weapon:

- Falloff start range: 866 to 787

Tornado:

- Interrupted by: immobilized: off to on
- Interrupted by: is asleep: off to on
- Tornado speed: 1050 to 945

Traveler:

- Cooldown: 130s to 145s
- Cooldown (upgrade 2): -40s to -55s

Update page: https://sigilmods.app/patches/2024-11-21-5375

## 7 November 2024, build 5339 (adjusted)

Fire Scarabs debuff eased from -15% to -10%, but Tornado lift 1.1s to 1s and bullet radius 6 to 5 make his kit a bit weaker.

Weapon:

- Bullet radius: 6 to 5

Fire Scarabs:

- Bullet Resist (upgrade 2): -15% to -10%

Tornado:

- Lift Duration: 1.1s to 1s

Update page: https://sigilmods.app/patches/2024-11-07-5339

## 1 November 2024, build 5318 (nerfed)

Fire Scarabs cooldown 32s to 40s and health per boon 41 to 37 weaken his summons and sustain.

Base stats:

- Health per boon: 41 to 37

Fire Scarabs:

- Cooldown: 32s to 40s

Update page: https://sigilmods.app/patches/2024-11-01-5318

## 24 October 2024, build 5297 (buffed)

Traveler fire rate 20% to 30% and upgrade 2 cooldown -30s to -40s. Fire Scarabs steal 70 to 80 at upgrade 3.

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

Djinn's Mark:

- Auto intrinsic modifiers: mirage sand phantom proc: Ability target types: CITADEL_UNIT_TARGET_ALL_ENEMY to removed
- Auto intrinsic modifiers: mirage sand phantom proc: Can proc multiple times on one target: no to removed
- Auto intrinsic modifiers: mirage sand phantom proc: Should apply ability cooldown: yes to removed
- Max Frequency (upgrade 3): -0.5s to -0.75s

Fire Scarabs:

- Max HP Steal Per Bullet (upgrade 3): 70 to 80

Traveler:

- Ability upgrades 3: Property upgrades: bonus fire rate: bonus 30, property name BonusFireRate to removed
- Ability upgrades 3: Property upgrades: immunity duration: none to bonus 3, property name ImmunityDuration
- Fire Rate: 20% to 30%
- New modifier: unstoppable (immunity modifier)
- Cooldown (upgrade 2): -30s to -40s
- Fire Rate (upgrade 3): 30% to removed
- Immunity duration (upgrade 3): none to 3s

Update page: https://sigilmods.app/patches/2024-10-24-5297

## 11 October 2024, build 5259 (buffed)

Fire Scarabs:

- Weapon info: Penetration percent: none to 100

Update page: https://sigilmods.app/patches/2024-10-11-5259

## 10 October 2024, build 5247 (adjusted)

Djinn's Mark base damage 16 to 12 but spirit scaling 0.4 to 0.55 and reveal 2s to 3s. Fire Scarabs lose spirit scaling entirely.

Base stats:

- Headshot damage bonus: none to 1x

Djinn's Mark:

- Base Damage: 16 to 12
- Base Damage spirit scaling: 0.4 to 0.55
- Reveal Duration: 2s to 3s

Fire Scarabs:

- DPS spirit scaling: 0.35 to removed

Tornado:

- Ability properties: Ability duration: Scale type: ETechDuration to removed
- Cast Range: 0m to 20m
- Duration: 0.75s to 0s
- Forward offset: 125 to removed

Traveler:

- Ability upgrades 1: Property upgrades: ability cooldown: bonus -20.0, property name AbilityCooldown to removed
- Ability upgrades 1: Property upgrades: bonus move speed: none to bonus 2m, property name BonusMoveSpeed
- Ability upgrades 2: Property upgrades: ability cooldown: none to bonus -30.0, property name AbilityCooldown
- Ability upgrades 2: Property upgrades: bonus move speed: bonus 2m, property name BonusMoveSpeed to removed
- Cooldown (upgrade 1): -20s to removed
- Move Speed (upgrade 1): none to 2
- Cooldown (upgrade 2): none to -30s
- Move Speed (upgrade 2): 2 to removed
- Fire Rate (upgrade 3): 20% to 30%

Shared with most heroes:

- Move speed: 7m/s to 7.3m/s

Update page: https://sigilmods.app/patches/2024-10-10-5247

## 2 October 2024, build 5234 (nerfed)

Weapon:

- Bullet radius: 8 to 6

Tornado:

- Behaviour flag: castable while busy: on to off
- Lift Duration: 1.2s to 1.1s
- Lift Up Time: 0.3s to 0.2s

Update page: https://sigilmods.app/patches/2024-10-02-5234

## 27 September 2024, build 5219 (nerfed)

Djinn's Mark:

- Ability upgrades 3: Property upgrades: proc cooldown: none to bonus -0.5, property name ProcCooldown
- Max Frequency (upgrade 3): none to -0.5s

Tornado:

- Bullet Evasion Chance: 30% to 25%
- Lift Duration: 1.5s to 1.2s
- Lift Duration (upgrade 1): 0.5s to 0.4s

Update page: https://sigilmods.app/patches/2024-09-27-5219

## 27 September 2024, build 5216 (adjusted)

Djinn's Mark:

- Behaviour flag: castable while busy: on to off

Fire Scarabs:

- Behaviour flag: castable while busy: on to off

Update page: https://sigilmods.app/patches/2024-09-27-5216

## 26 September 2024, build 5205 (adjusted)

Djinn's Mark cooldown scale function is disabled, but the data does not show the direction. Impact on cooldown timing is unclear.

Djinn's Mark:

- Ability properties: Ability cooldown: M subclass scale function: Function disabled: none to yes

Update page: https://sigilmods.app/patches/2024-09-26-5205

## 26 September 2024, build 5202 (nerfed)

Djinn's Mark:

- Cooldown: 0.5s to 2.5s

Update page: https://sigilmods.app/patches/2024-09-26-5202

## 26 September 2024, build 5201 (added)

New hero with a full kit rebuild. The file shows no clean old-to-new pairs, so the balance read is mostly unknown and untested.

- New hero

Weapon:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_DONT_INTERRUPT_SPRINT | CITADEL_ABILITY_BEHAVIOR_IS_PRIMARY_WEAPON | CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_S... to removed
- Ammo: 14 to 16
- Behaviour flag: disarmable: off to on
- Behaviour flag: dont interrupt sprint: off to on
- Behaviour flag: is primary weapon: off to on
- Behaviour flag: no target: off to on
- Behaviour flag: not silencable: off to on
- Behaviour flag: silent cast failure feedback: off to on
- Behaviour flag: weapon toggle: off to on
- Bullet damage: 4.7 to 18
- Bullet radius: 3 to 8
- Bullets per shot: 4 to 1
- Reload time: 2.35s to 2.6s
- Spread (standing): 1.5 to 1.2
- Time between shots: 0.27s to 0.35s
- Vertical recoil: 0 to 0.2
- Weapon info: Aiming shoot spread penalty 2: 0.9 to 0.5
- Weapon info: Bullet speed curve: Domain maxs 2: 12600 to 26600
- Weapon info: Bullet speed curve: M spline 1: Y: 12600 to 32600
- Weapon info: Bullet speed curve: M spline 2: Y: 12600 to 32600
- Weapon info: Recoil recovery delay factor: none to 0.8
- Weapon info: Recoil recovery speed: 10 to 5
- Weapon info: Recoil seed: 14235 to removed
- Weapon info: Recoil speed: 1 to 6
- Weapon info: Scatter offsets: list of 4 to removed
- Weapon info: Shoot spread penalty decay: 5 to 2.5
- Weapon info: Standing move spread penalty 2: 0.2 to 1.2
- Weapon info: Standing shoot spread penalty 2: 0.9 to 0.5

Djinn Bomb:

- Ability removed

Djinn's Mark:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_DONT_INTERRUPT_SPRINT | CITADEL_ABILITY_BEHAVIOR_CASTABLE_WHILE_BUSY | CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR... to removed
- Ability upgrades 1: Property upgrades: movement speed slow: none to bonus 80, property name MovementSpeedSlow
- Ability upgrades 1: Property upgrades: slow duration: none to bonus 0.5, property name SlowDuration
- Ability upgrades 1: Property upgrades: whirlwind evasion chance: bonus 30, property name WhirlwindEvasionChance to removed
- Ability upgrades 2: Property upgrades: proc bonus magic damage escalation: bonus 10, property name ProcBonusMagicDamageEscalation to removed
- Ability upgrades 2: Property upgrades: proc damage base: none to bonus 10, property name ProcDamageBase
- Ability upgrades 2: Property upgrades: victim stack duration: none to bonus 4.0, property name VictimStackDuration
- Ability upgrades 3: Property upgrades: ability cooldown: bonus -19.0, property name AbilityCooldown to removed
- Ability upgrades 3: Property upgrades: max stacks: none to bonus 4, property name MaxStacks
- Base Damage: none to 16
- Base Damage spirit scaling: none to 0.4
- Behaviour flag: can cast on zipline: off to on
- Behaviour flag: castable while busy: off to on
- Behaviour flag: displays damage impact: off to on
- Behaviour flag: dont interrupt sprint: off to on
- Behaviour flag: no target: off to on
- Bullet Evasion Chance: 50% to 0%
- Bullet Evasion Duration: 3.5s to 0s
- Cooldown: 37s to 0.5s
- Escalating Spirit Damage: 15 to removed
- Escalating Spirit Damage spirit scaling: 0.15 to removed
- Max Frequency: 2s to 2.5s
- Max Stacks: 5 to 8
- Multiplier Duration: 8s to 4.5s
- New modifier: mirage djinns mark slow (auto intrinsic modifiers: mirage sand phantom proc: passive victim modifier: slow modifier)
- New modifier: mirage sand phantom proc ready (auto intrinsic modifiers: mirage sand phantom proc: proc ready modifier)
- Radius: 10m to removed
- Reveal Duration: none to 2s
- Spirit Damage: 20 to removed
- Spirit Damage spirit scaling: 0.2 to removed
- Bullet Evasion Chance (upgrade 1): 30% to removed
- Movement Slow (upgrade 1): none to 80%
- Slow Duration (upgrade 1): none to 0.5s
- Base Damage (upgrade 2): none to 10
- Escalating Spirit Damage (upgrade 2): 10 to removed
- Multiplier Duration (upgrade 2): none to 4s
- Cooldown (upgrade 3): -19s to removed
- Max Stacks (upgrade 3): none to 4

Fire Scarabs:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_PROJECTILE | CITADEL_ABILITY_BEHAVIOR_CASTABLE_WHILE_BUSY | CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVI... to removed
- Ability upgrades 1: Property upgrades: ability charges: bonus 2, property name AbilityCharges to removed
- Ability upgrades 1: Property upgrades: launch window cooldown: none to bonus -15, property name LaunchWindowCooldown
- Ability upgrades 2: Property upgrades: bullet armor reduction: none to bonus -15, property name BulletArmorReduction
- Ability upgrades 2: Property upgrades: healing factor: bonus 40, property name HealingFactor to removed
- Ability upgrades 2: Property upgrades: non hero healing factor: bonus 15, property name NonHeroHealingFactor to removed
- Ability upgrades 3: Property upgrades: DPS: bonus 40, property name DPS to removed
- Ability upgrades 3: Property upgrades: health steal: none to bonus 70, property name HealthSteal
- Behaviour flag: castable while busy: off to on
- Behaviour flag: displays damage impact: off to on
- Behaviour flag: projectile: off to on
- Behaviour flag: projectile fired as bullet: off to on
- Bullet radius: 26 to 35
- Bullet Resist: none to -10%
- Charges: 3 to 4
- Cooldown: 35s to 32s
- Debuff Duration: 4s to 14s
- Debuff modifier: Auto register modifier value from ability property name: none to BulletArmorReduction
- DPS: 20 to 0
- DPS spirit scaling: 0.3 to 0.35
- Heal vs Heroes: 40% to 0%
- Heal vs Non-Heroes: 15% to 25%
- Hero stack: none to 3
- Launch Window: 20s to 5s
- Max HP Steal Per Bullet: none to 90
- Max HP Steal Per Bullet spirit scaling: none to 0.9
- Max Stacks: none to 1
- New block: launch window cooldown scale function (ability properties: launch window cooldown: m subclass scale function)
- New modifier: mirage fire beetles recently debuffed (recently debuffed modifier)
- New modifier: mirage fire scarabs watcher (steal watcher modifier)
- Non hero stack: none to 1
- Radius: 4m to 1m
- Steal Duration: none to 14s
- Charges (upgrade 1): 2 to removed
- Cooldown (upgrade 1): none to -15s
- Bullet Resist (upgrade 2): none to -15%
- Heal vs Heroes (upgrade 2): 40% to removed
- Heal vs Non-Heroes (upgrade 2): 15% to removed
- DPS (upgrade 3): 40 to removed
- Max HP Steal Per Bullet (upgrade 3): none to 70

Tornado:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_DONT_INTERRUPT_SPRINT | CITADEL_ABILITY_BEHAVIOR_CASTABLE_WHILE_BUSY | CITADEL_ABILITY_BEHAVIOR_PROJECTILE | CITADEL_ABILITY_BEHAVIO... to removed
- Ability properties: Enemy lift duration: Scale type: ETechDuration to removed
- Ability upgrades 3: Property upgrades: tech armor damage reduction: bonus -15, property name TechArmorDamageReduction to removed
- Ability upgrades 3: Property upgrades: whirlwind evasion chance: none to bonus 20, property name WhirlwindEvasionChance
- Behaviour flag: castable while busy: off to on
- Behaviour flag: displays damage impact: off to on
- Behaviour flag: dont interrupt sprint: off to on
- Behaviour flag: dont trigger spell block: off to on
- Behaviour flag: movement: off to on
- Behaviour flag: no target: off to on
- Behaviour flag: projectile: off to on
- Bullet Evasion Chance: none to 30%
- Bullet Evasion Duration: none to 3.5s
- Cast Delay: 0.3s to 0s
- Damage: 60 to 70
- Damage spirit scaling: 0.9828 to 0.7
- Duration: 2s to 0.75s
- Lift Duration: 1.25s to 1.5s
- Lift Up Time: 0.6s to 0.3s
- New modifier: mirage sand phantom whirlwind evasion (whirlwind evasion modifier)
- New modifier: mirage tornado caster (caster modifier)
- Projectile think interval: none to 0.01
- Removed block: enemy lift duration scale function (ability properties: enemy lift duration: m subclass scale function)
- Target bullet evasion chance: 100 to 0
- Tornado speed: 1200 to 1050
- Lift Duration (upgrade 1): 0.75s to 0.5s
- Bullet Evasion Chance (upgrade 3): none to 20%
- Tech armor damage reduction (upgrade 3): -15% to removed

Traveler:

- New ability

Update page: https://sigilmods.app/patches/2024-09-26-5201

All updates: https://sigilmods.app/patches

---

Sigil is a fan project and is not affiliated with Valve. Deadlock, its game data and names are Valve's; values here are read from the game files as published.
