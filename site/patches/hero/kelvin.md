# Kelvin changes in every Deadlock patch

> Every Deadlock update that changed Kelvin, newest first: 74 updates since 15 Aug 2024, each value old to new from the game files. Buffed in 13, nerfed in 22. Latest: 22 Dec 2026.

74 Deadlock updates changed Kelvin between 15 August 2024 and 22 December 2026, read from the game files. The latest, build 6938, buffed Kelvin.

## 22 December 2026, build 6938 (buffed)

Arctic Beam:

- Buildup modifier: Enabled state mask: MODIFIER_STATE_SLOWED to MODIFIER_STATE_SLOWED | MODIFIER_STATE_COLD

Frost Grenade:

- Enemy aura modifier: M modifier provided by aura: Enabled state mask: none to MODIFIER_STATE_COLD
- Ice grenade slow modifier: Enabled state mask: none to MODIFIER_STATE_COLD

Frozen Shelter:

- Ice dome modifier: Enemy aura modifier: M modifier provided by aura: Enabled state mask: MODIFIER_STATE_SLOWED to MODIFIER_STATE_SLOWED | MODIFIER_STATE_COLD
- Ice dome modifier: Enemy freeze aura modifier: M modifier provided by aura: Enabled state mask: MODIFIER_STATE_COMMAND_RESTRICTED to MODIFIER_STATE_COMMAND_RESTRICTED | MODIFIER_STATE_COLD

Update page: https://sigilmods.app/patches/2026-12-22-6938

## 29 November 2026, build 6889 (nerfed)

Base stats:

- Move speed: 6.7m/s to 6.5m/s

Arctic Beam:

- Min effectiveness percent: none to 25
- Min slow percent: 24 to removed

Shared with most heroes:

- Max health: 805 to 830

Update page: https://sigilmods.app/patches/2026-11-29-6889

## 26 November 2026, build 6871 (nerfed)

Base stats:

- Health per boon: 60 to 63

Arctic Beam:

- Cooldown: 28s to 29s
- Damage Per Second spirit scaling: 0.38 to 0.32
- Time To Max Debuff: 2s to 2.5s
- Damage Per Second spirit scaling (upgrade 2): 0.6 to 0.5

Ice Path:

- Bonus spirit pct (upgrade 3): 35 to 30

Shared with most heroes:

- Bullet damage per boon: 0.418 to 0.439
- Max health: 880 to 805

Update page: https://sigilmods.app/patches/2026-11-26-6871

## 30 October 2026, build 6826 (buffed)

Base stats:

- Hero type: ECitadelHeroType_Brawler to ECitadelHeroType_Healer

Melee:

- Ability target types: CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_TROPHY_ENEMY to CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_PICKUP_ENEMY

Frozen Shelter:

- Ability upgrades 2: Property upgrades: fire rate slow: none to bonus 20, property name FireRateSlow
- Cooldown: 185s to 190s
- Cooldown (upgrade 1): -20s to -30s
- Fire Rate (upgrade 2): none to 20%
- Health Regen (upgrade 3): 65 to 75

Update page: https://sigilmods.app/patches/2026-10-30-6826

## 20 October 2026, build 6801 (adjusted)

Arctic Beam:

- Ice beam modifier: Duration extendible: none to yes
- Ice beam modifier: Duration reducible: none to no

Ice Path:

- Ice path modifier: Bonus spirit linger modifier: Duration extendible: none to yes
- Ice path modifier: Duration extendible: none to yes
- Ice path modifier: Friendly aura modifier: M modifier provided by aura: Duration extendible: none to yes

Update page: https://sigilmods.app/patches/2026-10-20-6801

## 13 October 2026, build 6779 (adjusted)

Frost Grenade:

- Behaviour flag: ability is cold: off to on

Update page: https://sigilmods.app/patches/2026-10-13-6779

## 29 September 2026, build 6711 (buffed)

Base stats:

- Assigned players only: no to removed
- Prerelease only: no to removed
- Purchase bonuses: block of 3 values to removed

Weapon:

- Weapon info: block of 63 values to removed
- Weapon infos: none to block of 1 value

Melee:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Arctic Beam:

- Beam heal per second spirit scaling: none to 0.6
- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Frost Grenade:

- Aura HPS spirit scaling: none to 0.8
- Aura slow amount: none to -75
- New modifier: enemy aura (enemy aura modifier)
- New modifier: friendly aura (friendly aura modifier)
- Weapon info: block of 9 values to removed
- Weapon infos: none to block of 1 value

Frozen Shelter:

- New modifier: freeze aura (ice dome modifier: enemy freeze aura modifier)
- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Ice Path:

- Explode Damage spirit scaling: none to 0.8
- Explode interval: none to 0.15
- Explosion Radius: none to 5m
- New modifier: explode (ice path modifier: explode modifier)
- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Update page: https://sigilmods.app/patches/2026-09-29-6711

## 16 September 2026, build 6694 (buffed)

Arctic Beam:

- Max Dash Slow: -20% to -18%
- Max Move Speed: 20% to 16%
- Min slow percent: 30 to 24
- Max Move Speed (upgrade 1): 25% to 20%

Frost Grenade:

- Move Speed: 40% to 32%

Frozen Shelter:

- Health Regen spirit scaling: 0 to 0.2
- Move Speed: 35% to 28%

Update page: https://sigilmods.app/patches/2026-09-16-6694

## 28 July 2026, build 6642 (buffed)

Frozen Shelter cooldown falls from 195s to 185s, and his dash rises from 0.7s to 0.72s, giving more frequent protection.

Base stats:

- Air dash duration: 0.49s to 0.51s
- Dash duration: 0.7s to 0.72s

Frozen Shelter:

- Cooldown: 195s to 185s

Update page: https://sigilmods.app/patches/2026-07-28-6642

## 30 June 2026, build 6601 (nerfed)

Base stats:

- Health per boon: 63 to 60
- Level info: 38 values changed

Frozen Shelter:

- Cooldown: 170s to 195s
- Cooldown (upgrade 1): -25s to -20s

Update page: https://sigilmods.app/patches/2026-06-30-6601

## 3 June 2026, build 6541 (adjusted)

Base stats:

- Purchase bonuses: E item slot type weapon mod 1: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 2: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 3: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 4: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 5: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Spirit resist per boon: none to 0.625%
- Tech armor damage resist per boon: 0.625 to removed

Ice Path:

- Ability properties: Bonus tech damage percent: Provided property type: MODIFIER_VALUE_TECH_DAMAGE_PERCENT to MODIFIER_VALUE_TECH_DAMAGE_MULTIPLIER

Update page: https://sigilmods.app/patches/2026-06-03-6541

## 22 May 2026, build 6514 (nerfed)

Arctic Beam spirit scaling 0.5 to 0.38 and Frost Grenade spirit scaling 0.7 to 0.6 cut both of his main spirit damage sources.

Base stats:

- Map mod cost bonuses: 60 values changed

Arctic Beam:

- Damage Per Second spirit scaling: 0.5 to 0.38

Frost Grenade:

- Ability properties: Heal amount: M subclass scale function: Scaling stats: ETechPower, EHealingOutput to removed
- Damage spirit scaling: 0.7 to 0.6

Frozen Shelter:

- Ability properties: Bonus health regen: M subclass scale function: Scaling stats: ETechPower, EHealingOutput to removed

Ice Path:

- State after cast: busy with action: on to off
- State after cast: in ability allow zoom: off to on
- State before cast: busy with action: on to off
- State before cast: in ability allow zoom: off to on

Shared with most heroes:

- Health per boon: 66 to 63
- Max health: 890 to 880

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

Frost Grenade:

- Ability properties: Radius: Street brawl value: none to 5.52
- Ability upgrades 3: Property upgrades: radius: Street brawl bonus: none to 1.7

Shared with most heroes:

- Health per boon: 73 to 66

Update page: https://sigilmods.app/patches/2026-04-30-6468

## 10 April 2026, build 6444 (nerfed)

Frost Grenade heal spirit scaling 0.9 to 0.8, and upgrade 3 from 1 to 0.9. Less healing per spirit for a support-leaning kit.

Frost Grenade:

- Behaviour flag: dont interrupt slide on cast: off to on
- Heal Amount spirit scaling: 0.9 to 0.8
- Heal Amount spirit scaling (upgrade 3): 1 to 0.9

Frozen Shelter:

- Behaviour flag: dont interrupt slide on cast: off to on

Update page: https://sigilmods.app/patches/2026-04-10-6444

## 25 March 2026, build 6413 (nerfed)

Frost Grenade:

- Damage spirit scaling: 0.8 to 0.7
- Damage spirit scaling (upgrade 3): 0.9 to 0.8

Update page: https://sigilmods.app/patches/2026-03-25-6413

## 21 March 2026, build 6403 (adjusted)

Base stats:

- Health per boon: 67 to 73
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

Frost Grenade:

- Damage spirit scaling: 0.914 to 0.8
- Radius: 6m to 6.5m
- Damage spirit scaling (upgrade 3): 1 to 0.9

Frozen Shelter:

- Health Regen (upgrade 3): 50 to 65
- Health Regen spirit scaling (upgrade 3): 1.023 to 1

Ice Path:

- Ability upgrades 3: Property upgrades: bonus spirit: none to bonus 20, property name BonusSpirit
- Cooldown (upgrade 2): -20s to -25s
- Spirit Power (upgrade 3): none to 20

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

- Health per boon: 58 to 67
- Max health: 850 to 890

Update page: https://sigilmods.app/patches/2026-03-10-6384

## 6 March 2026, build 6364 (adjusted)

Frozen Shelter:

- Ability activation: CITADEL_ABILITY_ACTIVATION_ON_BUTTON_RELEASE to CITADEL_ABILITY_ACTIVATION_PRESS
- Ability targeting shape: CITADEL_ABILITY_TARGETING_SHAPE_CIRCLE to CITADEL_ABILITY_TARGETING_SHAPE_CONE
- Behaviour flag: use instant cast unit target ui: off to on

Update page: https://sigilmods.app/patches/2026-03-06-6364

## 6 March 2026, build 6359 (nerfed)

Arctic Beam:

- Ability upgrades 1: Property upgrades: ability cooldown: bonus -7, property name AbilityCooldown to removed
- Ability upgrades 1: Property upgrades: max fire rate slow percent: none to bonus 25, property name MaxFireRateSlowPercent
- Ability upgrades 1: Property upgrades: max slow percent: none to bonus 25, property name MaxSlowPercent
- Ability upgrades 2: Property upgrades 2: none to scale stat filter ETechPower, upgrade type EAddToScale, bonus 0.6, property name DPS
- Ability upgrades 3: Property upgrades 4: none to bonus -13, property name AbilityCooldown
- Behaviour flag: channelled: on to off
- Behaviour flag: require ability button to cancel: off to on
- Channel Duration: 5s to 0s
- Cooldown: 25s to 28s
- Damage Per Second spirit scaling: 0.837 to 0.5
- Duration: 0s to 5s
- Max Fire Rate: 35% to 20%
- Max Move Speed: 40% to 20%
- New modifier: icebeaming (ice beam modifier)
- Removed modifier: channel (auto channel modifier)
- Split beam width: none to 0.5
- Cooldown (upgrade 1): -7s to removed
- Max Fire Rate (upgrade 1): none to 25%
- Max Move Speed (upgrade 1): none to 25%
- Damage Per Second (upgrade 2): 33.3 to 20
- Damage Per Second spirit scaling (upgrade 2): none to 0.6
- Cooldown (upgrade 3): none to -13s

Frost Grenade:

- Ability upgrades 1: Property upgrades: ability charges: bonus 1, property name AbilityCharges to removed
- Ability upgrades 1: Property upgrades: damage: none to bonus 30, property name Damage
- Ability upgrades 1: Property upgrades: heal amount: none to bonus 30, property name HealAmount
- Ability upgrades 2: Property upgrades 2: Scale stat filter: ETechPower to removed
- Ability upgrades 3: Property upgrades: damage: Scale stat filter: none to ETechPower
- Ability upgrades 3: Property upgrades: heal amount: none to scale stat filter ETechPower, upgrade type EAddToScale, bonus 1, property name HealAmount
- Ability upgrades 3: Property upgrades: radius: none to bonus 2m, property name Radius
- Ability upgrades 3: Property upgrades: stamina cooldown increase: bonus -30, property name StaminaCooldownIncrease to removed
- Charges: 1 to 2
- Cooldown: 20s to 30s
- Heal Amount: 0 to 60
- Heal Amount spirit scaling: 0 to 0.9
- Ice grenade slow modifier: Auto register modifier value from ability property name: StaminaCooldownIncrease
- Radius: 6.5m to 6m
- Stamina Regen: -40% to removed
- Charges (upgrade 1): 1 to removed
- Damage (upgrade 1): none to 30
- Heal Amount (upgrade 1): none to 30
- Cooldown (upgrade 2): none to -10s
- Heal Amount (upgrade 2): 80 to removed
- Heal Amount spirit scaling (upgrade 2): 1.488 to removed
- Pause stamina regen (upgrade 2): none to 1
- Damage (upgrade 3): 144 to removed
- Damage spirit scaling (upgrade 3): none to 1
- Heal Amount spirit scaling (upgrade 3): none to 1
- Radius (upgrade 3): none to 2m
- Stamina Regen (upgrade 3): -30% to removed

Frozen Shelter:

- Ability targeting location: CITADEL_ABILITY_TARGETING_LOCATION_SELF to CITADEL_ABILITY_TARGETING_LOCATION_UNIT
- Ability upgrades 1: Property upgrades: ability cooldown: none to bonus -25, property name AbilityCooldown
- Ability upgrades 1: Property upgrades: fire rate slow: bonus 35, property name FireRateSlow to removed
- Ability upgrades 3: Property upgrades 3: none to bonus 1, property name PurgeOnCast
- Behaviour flag: allow self cast: off to on
- Cast Range: 0m to 8m
- Duration: 5.25s to 5s
- Targeting cone angle: none to 45
- Cooldown (upgrade 1): none to -25s
- Fire Rate (upgrade 1): 35% to removed
- Duration (upgrade 2): 1s to 1.5s
- Purge on cast (upgrade 3): none to 1

Ice Path:

- Ability upgrades 1: Property upgrades: bullet resist: none to bonus 35, property name BulletResist
- Ability upgrades 1: Property upgrades: move speed bonus: none to bonus 2m, property name MoveSpeedBonus
- Ability upgrades 1: Property upgrades: sprint speed bonus: bonus 4m, property name SprintSpeedBonus to removed
- Ability upgrades 3: Property upgrades: bonus spirit linger duration: bonus 9, property name BonusSpiritLingerDuration to removed
- Ability upgrades 3: Property upgrades: bonus spirit max: bonus 90, property name BonusSpiritMax to removed
- Ability upgrades 3: Property upgrades: bonus spirit meter: bonus 1, property name BonusSpiritMeter to removed
- Ability upgrades 3: Property upgrades: bonus spirit pct: none to bonus 35, property name BonusSpiritPct
- Behaviour flag: require ability button to cancel: off to on
- Cooldown: 46s to 50s
- Max pitch down: 15 to 22
- Max pitch up: 15 to 22
- Bullet Resist (upgrade 1): none to 35%
- Move Speed (upgrade 1): none to 2m
- Sprint Speed (upgrade 1): 4m to removed
- Cooldown (upgrade 2): -17s to -20s
- Bonus spirit linger duration (upgrade 3): 9 to removed
- Bonus spirit max (upgrade 3): 90 to removed
- Bonus spirit meter (upgrade 3): 1 to removed
- Bonus spirit pct (upgrade 3): none to 35

Update page: https://sigilmods.app/patches/2026-03-06-6359

## 19 February 2026, build 6329 (adjusted)

Item draft weight block cleared to null. No stat value changed, so combat numbers are the same.

Base stats:

- Item draft weights: block of 176 values to removed

Update page: https://sigilmods.app/patches/2026-02-19-6329

## 12 February 2026, build 6283 (adjusted)

Frozen Shelter's ice dome state tag changes to the Sinclair tax ult state; no numeric values change.

Frozen Shelter:

- Ice dome modifier: Enabled state mask: MODIFIER_STATE_ULTING to MODIFIER_STATE_SINCLAIR_TAX_ULT_ACTIVE

Update page: https://sigilmods.app/patches/2026-02-12-6283

## 5 February 2026, build 6245 (adjusted)

Base stats:

- Item draft weights: Upgrade mystic reverb: none to 2.4
- Item draft weights: Upgrade tech bleed: 2.4 to removed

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

## 30 January 2026, build 6211 (adjusted)

Base stats:

- Item draft weights: Upgrade ability refresher: 1 to 2.4
- Item draft weights: Upgrade bulletshredimbue: 1 to 2.4
- Item draft weights: Upgrade critshot: 2.4 to 1
- Item draft weights: Upgrade damage recycler: 1 to 2.4
- Item draft weights: Upgrade fervor: 2.4 to 1
- Item draft weights: Upgrade fury trance: 2.4 to 1
- Item draft weights: Upgrade glass cannon: 2.4 to 1
- Item draft weights: Upgrade health stimpak: 1 to 2.4
- Item draft weights: Upgrade hollow point rounds: 2.4 to 1
- Item draft weights: Upgrade infuser: 1 to 2.4
- Item draft weights: Upgrade intensifying clip: 2.4 to 1
- Item draft weights: Upgrade mystic regeneration: 1 to 2.4
- Item draft weights: Upgrade resonant healing: 1 to 2.4
- Item draft weights: Upgrade siphon bullets: 2.4 to 1
- Item draft weights: Upgrade spirit burn: 1 to 2.4
- Item draft weights: Upgrade tech bleed: 1 to 2.4

Arctic Beam:

- Max Fire Rate: 40% to 35%

Frozen Shelter:

- Duration: 5s to 5.25s
- Fire Rate (upgrade 1): 40% to 35%

Ice Path:

- Cooldown (upgrade 2): -15s to -17s
- Bonus spirit linger duration (upgrade 3): 8 to 9
- Bonus spirit max (upgrade 3): 75 to 90

Update page: https://sigilmods.app/patches/2026-01-30-6211

## 26 January 2026, build 6169 (adjusted)

Melee target flag change only; truncated flag value makes the real effect uncertain.

Melee:

- Ability target flags: CITADEL_UNIT_TARGET_FLAG_PENETRATE_INVULNERABLE to CITADEL_UNIT_TARGET_FLAG_PENETRATE_INVULNERABLE | CITADEL_UNIT_TARGET_FLAG_ALLOW_SMALL_DEPLOYABLES

Update page: https://sigilmods.app/patches/2026-01-26-6169

## 22 January 2026, build 6127 (adjusted)

Frozen Shelter's ice dome gains an ultimate state flag, and the rest are technical flags plus the loss of parry stun on melee.

Base stats:

- Item draft weights: none to block of 176 values

Weapon:

- Ability properties: Ability charges: Disable value: 0 to -1
- Weapon info: Damage force: none to 50
- Weapon info: Zoom fov relative: none to -40

Melee:

- Melee damage taken scale: 35 to removed
- Removed modifier: parried stun (parry victim modifier)

Arctic Beam:

- Ability properties: Ability charges: Disable value: 0 to -1

Frost Grenade:

- Ability properties: Ability charges: Disable value: 0 to -1

Frozen Shelter:

- Ability properties: Ability charges: Disable value: 0 to -1
- Dependent abilities: none to ability ice dome trigger None
- Dependent abilities: ability_ice_dome_trigger to removed
- Ice dome modifier: Enabled state mask: none to MODIFIER_STATE_ULTING

Ice Path:

- Ability properties: Ability charges: Disable value: 0 to -1

Update page: https://sigilmods.app/patches/2026-01-22-6127

## 20 January 2026, build 6104 (adjusted)

Only base stat values removed, with no replacement shown, so the real effect cannot be read from the notes.

Base stats:

- Collision height: 80 to removed
- Collision radius: 20 to removed
- Step height: 32 to removed

Update page: https://sigilmods.app/patches/2026-01-20-6104

## 29 December 2025, build 6064 (buffed)

Ice Path bonus spirit linger 6 to 8 and bonus spirit max 55 to 75 at upgrade 3. Stamina cooldown 5.464s to 5.5s is a tiny offset.

Base stats:

- Stamina cooldown: 5.464s to 5.5s

Frost Grenade:

- Ability upgrades 3: Property upgrades: stamina cooldown increase: none to bonus -30, property name StaminaCooldownIncrease
- Stamina Regen (upgrade 3): none to -30%

Ice Path:

- Bonus spirit linger duration (upgrade 3): 6 to 8
- Bonus spirit max (upgrade 3): 55 to 75

Update page: https://sigilmods.app/patches/2025-12-29-6064

## 17 December 2025, build 6056 (buffed)

Base stats:

- Stamina cooldown: 6.002s to 5.464s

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
- Sprint speed: 1.5m/s to 1.1m/s

Update page: https://sigilmods.app/patches/2025-12-16-6044

## 23 November 2025, build 6008 (changed)

Shared with most heroes:

- Max health: 800 to 850

Update page: https://sigilmods.app/patches/2025-11-23-6008

## 22 November 2025, build 6001 (nerfed)

Bullet damage 19.58 to 18.6 (-5%). Reduced per-shot damage slows his gun trades in short fights.

Weapon:

- Bullet damage: 19.58 to 18.6

Shared with most heroes:

- Stamina cooldown: 6.318s to 6.002s

Update page: https://sigilmods.app/patches/2025-11-22-6001

## 21 November 2025, build 5983 (nerfed)

Bullet speed drops from 10000 to 6300 and Frost Grenade damage from 74 to 60. Frozen Shelter duration falls from 5.5s to 5s.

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

- Bullet speed: 10000 to 6300
- Headshot multiplier (far): 1.8x to 1.65x
- Headshot multiplier (near): 1.8x to 1.65x

Arctic Beam:

- Damage Per Second (upgrade 2): 37 to 33.3

Frost Grenade:

- Damage: 74 to 60
- Damage (upgrade 3): 160 to 144

Frozen Shelter:

- Ability upgrades 2: Property upgrades: ability cooldown: bonus -45.0, property name AbilityCooldown to removed
- Ability upgrades 2: Property upgrades: ability duration: none to bonus 1.0, property name AbilityDuration
- Duration: 5.5s to 5s
- Cooldown (upgrade 2): -45s to removed
- Duration (upgrade 2): none to 1s

Shared with most heroes:

- Bullet damage per boon: 0.38 to 0.418
- Stamina cooldown: 6.002s to 6.318s
- Bullet damage: 17.8 to 19.58

Update page: https://sigilmods.app/patches/2025-11-21-5983

## 24 October 2025, build 5958 (nerfed)

Frozen Shelter cooldown 150s to 170s, health regen 2 to 1 and headshot bonus 0.8 to 0.75 reduce his defensive and damage output.

Base stats:

- Headshot damage bonus: 0.8x to 0.75x
- Health regen: 2/s to 1/s

Frozen Shelter:

- Cooldown: 150s to 170s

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
- Spirit power per boon: 1.1 to 1.3

Weapon:

- Ammo: 15 to 14
- Bullet damage: 18.9 to 17.8

Update page: https://sigilmods.app/patches/2025-10-02-5920

## 4 September 2025, build 5902 (buffed)

Frost Grenade cooldown falls 22s to 20s, giving more frequent slow and control.

Frost Grenade:

- Cooldown: 22s to 20s

Update page: https://sigilmods.app/patches/2025-09-04-5902

## 22 August 2025, build 5818 (adjusted)

Melee:

- Ability type: EAbilityType_Weapon to EAbilityType_Melee

Update page: https://sigilmods.app/patches/2025-08-22-5818

## 18 August 2025, build 5747 (adjusted)

Base stats:

- Hero tags: none to #Citadel_Kelvin_HeroTag_1, #Citadel_Kelvin_HeroTag_2, #Citadel_Kelvin_HeroTag_3
- Hero type: none to ECitadelHeroType_Brawler
- Prerelease only: none to no

Weapon:

- Back dash dodge dist: 55 to 50
- Bullet speed: none to 10000
- Bullet speed: none to 10000
- Side dash dodge dist: 50 to 45
- Weapon info: Aiming move spread penalty: 0.0, 0.15 to removed
- Weapon info: Bullet speed curve: block of 4 values to removed
- Weapon info: Bullet speed curve: block of 4 values to removed
- Weapon info: Standing move spread penalty: 0.0, 0.2 to removed
- Weapon info: Standing shoot spread penalty: 0.0, 1.0 to removed

Arctic Beam:

- Ability properties: Dps: Is ability damage property: none to yes
- Ag2 cast completed action: none to removed
- Ag2 casting action: none to removed
- Bullet speed: none to 10000
- Weapon info: Bullet speed curve: block of 4 values to removed

Frost Grenade:

- Ability properties: Damage: Is ability damage property: none to yes
- Ag2 cast completed action: none to throw_completed
- Bullet speed: none to 1600
- M projectile info: hide warning particle False, speed 800.0, up speed 100.0, behaviors , m particle resource_name: to removed
- Weapon info: Bullet speed curve: block of 4 values to removed

Frozen Shelter:

- Ag2 cast completed action: none to removed
- Ag2 channeling action: none to removed
- Bullet speed: none to 10000
- Weapon info: Bullet speed curve: block of 4 values to removed

Ice Path:

- Ag2 cast completed action: none to removed
- Ag2 channeling action: none to removed
- Bullet speed: none to 10000
- Weapon info: Bullet speed curve: block of 4 values to removed

Update page: https://sigilmods.app/patches/2025-08-18-5747

## 8 August 2025, build 5721 (nerfed)

Dash cut from 0.74s to 0.7s and air dash from 0.51s to 0.49s. Slightly less mobility in movement and escapes.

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

Arctic Beam:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Frost Grenade:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Frozen Shelter:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Ice Path:

- State before cast: busy with action: off to on
- State while channeling: busy with action: off to on

Update page: https://sigilmods.app/patches/2025-08-01-5714

## 29 July 2025, build 5706 (adjusted)

Only shared changes apply: shooting move speed 70% to 75% against light melee 63 to 50. Small net effect.

Base stats:

- Air dash distance: none to 8m
- Air dash duration: none to 0.51s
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

Shared with most heroes:

- Light melee damage: 63 to 50

Update page: https://sigilmods.app/patches/2025-07-29-5706

## 4 July 2025, build 5688 (nerfed)

Frozen Shelter cooldown 140s to 150s; Frost Grenade 80 to 74 and Arctic Beam 50 to 45 DPS. Lower damage across the kit.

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

- Time between shots: 0.25s to 0.2625s

Arctic Beam:

- Boss damage scale: 0.7 to 1
- Damage Per Second: 50 to 45
- Damage Per Second (upgrade 2): 40 to 37

Frost Grenade:

- Boss damage scale: 0.7 to 1
- Damage: 80 to 74
- Damage (upgrade 3): 175 to 160

Frozen Shelter:

- Boss damage scale: 0.7 to 1
- Cooldown: 140s to 150s
- Cooldown (upgrade 2): -50s to -45s

Ice Path:

- Boss damage scale: 0.7 to 1

Shared with most heroes:

- Spirit power per boon: 1.25 to 1.1

Update page: https://sigilmods.app/patches/2025-07-04-5688

## 17 June 2025, build 5668 (nerfed)

Base stats:

- Level info: 48 values changed
- Tech armor damage resist per boon: 1 to 0.625

Weapon:

- Headshot multiplier (far): 1.9x to 1.8x
- Headshot multiplier (near): 1.9x to 1.8x

Arctic Beam:

- Boss damage scale: 0.6 to 0.7
- Cooldown: 24s to 25s
- Cooldown (upgrade 1): -7.5s to -7s
- Extra Beam Range (upgrade 3): 13m to 10m

Frost Grenade:

- Boss damage scale: 0.6 to 0.7

Frozen Shelter:

- Boss damage scale: 0.6 to 0.7

Ice Path:

- Boss damage scale: 0.6 to 0.7

Shared with most heroes:

- Bullet damage per boon: 0.6 to 0.38
- Health per boon: 92 to 58
- Melee damage per boon: 2.53 to 1.58
- Spirit power per boon: 2 to 1.25

Update page: https://sigilmods.app/patches/2025-06-17-5668

## 27 May 2025, build 5648 (adjusted)

Base stats:

- Level info 26: Use standard upgrade: no to yes

Update page: https://sigilmods.app/patches/2025-05-27-5648

## 21 May 2025, build 5636 (changed)

Shared with most heroes:

- Melee damage per boon: 2.6714 to 2.53

Update page: https://sigilmods.app/patches/2025-05-21-5636

## 19 May 2025, build 5624 (nerfed)

Stamina cooldown 5s to 6.002s makes his mobility recover more slowly; boss damage gain is minor.

Base stats:

- Stamina cooldown: 5s to 6.002s

Arctic Beam:

- Boss damage scale: 0.5 to 0.6

Frost Grenade:

- Boss damage scale: 0.5 to 0.6

Frozen Shelter:

- Boss damage scale: 0.5 to 0.6

Ice Path:

- Boss damage scale: 0.5 to 0.6

Update page: https://sigilmods.app/patches/2025-05-19-5624

## 11 May 2025, build 5583 (nerfed)

Arctic Beam base damage per second drops 60 to 50 on top of a 0.9 to 0.837 scaling cut, a clear loss in sustained beam damage.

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

Arctic Beam:

- Damage Per Second: 60 to 50
- Damage Per Second spirit scaling: 0.9 to 0.837
- Extra Beam Range spirit scaling (upgrade 3): 1 to 0.93

Frost Grenade:

- Damage spirit scaling: 0.9828 to 0.914
- Heal Amount spirit scaling (upgrade 2): 1.6 to 1.488

Frozen Shelter:

- Health Regen spirit scaling (upgrade 3): 1.1 to 1.023

Update page: https://sigilmods.app/patches/2025-05-11-5583

## 8 May 2025, build 5554 (nerfed)

Frozen Shelter health regen 110 to 90 and Frost Grenade heal 100 to 80 reduce her healing across the kit.

Base stats:

- Bullet damage per boon: 0.639 to 0.6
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

Frost Grenade:

- Heal Amount (upgrade 2): 100 to 80
- Heal Amount spirit scaling (upgrade 2): 1.9656 to 1.6

Frozen Shelter:

- Health Regen: 110 to 90
- Health Regen (upgrade 3): 60 to 50
- Health Regen spirit scaling (upgrade 3): 1.4 to 1.1

Shared with most heroes:

- Health per boon: 50 to 92
- Max health: 650 to 800

Update page: https://sigilmods.app/patches/2025-05-08-5554

## 17 April 2025, build 5530 (nerfed)

Base stats:

- Spirit resist: 15% to removed
- Sprint speed: 2m/s to 1.5m/s
- Tech armor damage resist per boon: 0 to 1

Frozen Shelter:

- Cooldown: 130s to 140s
- Cooldown (upgrade 2): -40s to -50s

Update page: https://sigilmods.app/patches/2025-04-17-5530

## 4 April 2025, build 5524 (buffed)

Ice Path:

- Ice path modifier: Friendly aura modifier: M modifier provided by aura: Auto register modifier value from ability property name: SlideScale
- Slide Distance: none to 50%

Shared with most heroes:

- Sprint speed: 1.5m/s to 2m/s

Update page: https://sigilmods.app/patches/2025-04-04-5524

## 19 March 2025, build 5517 (changed)

Shared with most heroes:

- Sprint speed: 1m/s to 1.5m/s

Update page: https://sigilmods.app/patches/2025-03-19-5517

## 25 February 2025, build 5496 (adjusted)

Base stats:

- Readability: 3 to removed

Weapon:

- Ag2 source name: none to melee
- Ag2 source name: none to weapon
- Attacks: E attack type slide: Speed bonus curve: none to removed
- Cancel ability key: +in_cancel_ability to removed
- Cancel ability key: +in_cancel_ability to removed

Arctic Beam:

- Ag2 channeling action: none to kelvin_icebeam_channeling
- Cancel ability key: +in_cancel_ability to removed

Frost Grenade:

- Ag2 casting action: none to throw
- Cancel ability key: +in_cancel_ability to removed

Frozen Shelter:

- Ag2 casting action: none to kelvin_icedome_casting
- Cancel ability key: +in_cancel_ability to removed
- Dependent abilities: none to ability_ice_dome_trigger

Ice Path:

- Ag2 casting action: none to kelvin_icepath_casting
- Cancel ability key: +in_cancel_ability to removed
- Ice path modifier: Ag2 hero state: none to priority 0, param name icepathing
- Ice path modifier: Enabled state mask: none to MODIFIER_STATE_ABILITY_MOVEMENT
- Suppress out of combat on cast: none to no

Shared with most heroes:

- Sprint speed: 0.5m/s to 1m/s

Update page: https://sigilmods.app/patches/2025-02-25-5496

## 28 January 2025, build 5481 (adjusted)

Weapon:

- Boss damage scale: none to 1

Arctic Beam:

- Boss damage scale: none to 0.5

Frost Grenade:

- Boss damage scale: none to 0.5

Frozen Shelter:

- Boss damage scale: none to 0.5

Ice Path:

- Boss damage scale: none to 0.5

Update page: https://sigilmods.app/patches/2025-01-28-5481

## 27 January 2025, build 5477 (adjusted)

Arctic Beam gains a max ground dash reduction of -20. The direction for play is unclear from the data alone.

Arctic Beam:

- Max ground dash reduction percent: none to -20

Update page: https://sigilmods.app/patches/2025-01-27-5477

## 19 January 2025, build 5474 (buffed)

Max health rises from 600 to 650, a modest durability gain that helps him survive trades and sustain.

Base stats:

- Max health: 600 to 650

Shared with most heroes:

- Bullet damage per boon: 0.71 to 0.639
- Bullet damage: 21 to 18.9

Update page: https://sigilmods.app/patches/2025-01-19-5474

## 17 January 2025, build 5458 (adjusted)

Base stats:

- Seasonal bodygroup: hat to removed

Update page: https://sigilmods.app/patches/2025-01-17-5458

## 31 December 2024, build 5451 (adjusted)

Spirit resist rises 10% to 15%, a real defensive gain. Ice Path cooldown rises 42s to 46s, so it is used less often.

Base stats:

- Spirit resist: 10% to 15%

Ice Path:

- Cooldown: 42s to 46s

Update page: https://sigilmods.app/patches/2024-12-31-5451

## 17 December 2024, build 5437 (adjusted)

Base stats:

- Seasonal bodygroup: none to hat

Update page: https://sigilmods.app/patches/2024-12-17-5437

## 14 December 2024, build 5433 (adjusted)

Frozen Shelter cooldown 127s to 130s is a small nerf, offset by upgrade 2 cooldown -38s to -40s.

Weapon:

- Ability properties: Melee damage taken scale: Stats usage flags: none to ConditionallyApplied
- Ability properties: Melee damage taken scale: Usage flags: APUsageFlag_ModifierConditional to removed

Arctic Beam:

- Ability properties: Channel slow percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Channel slow percent: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Max fire rate slow percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Max fire rate slow percent: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Max slow percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Max slow percent: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability target types: CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_GOLD_ORBS to CITADEL_UNIT_TARGET_HERO_ENEMY | CITADEL_UNIT_TARGET_CREEP_ENEMY | CITADEL_UNIT_TARGET_BUILDING_ENEMY | CITADEL_UNIT_TARGET_MINION_ENEMY | CITADEL_UNIT_TARGE...

Frost Grenade:

- Ability properties: Slow percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Slow percent: Usage flags: APUsageFlag_ModifierConditional to removed
- Ice grenade slow modifier: Auto register modifier value from ability property name: StaminaCooldownIncrease
- Stamina cooldown increase: none to -40

Frozen Shelter:

- Ability activation: CITADEL_ABILITY_ACTIVATION_INSTANT_CAST to CITADEL_ABILITY_ACTIVATION_ON_BUTTON_RELEASE
- Ability properties: Fire rate slow: Stats usage flags: none to ConditionallyApplied
- Ability properties: Fire rate slow: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Slow percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Slow percent: Usage flags: APUsageFlag_ModifierConditional to removed
- Cooldown: 127s to 130s
- Cooldown (upgrade 2): -38s to -40s

Ice Path:

- Ability properties: Bonus tech damage percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Bonus tech damage percent: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Move speed bonus: Stats usage flags: none to ConditionallyApplied
- Ability properties: Move speed bonus: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Move while shooting speed penalty reduction percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Move while shooting speed penalty reduction percent: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Move while zoomed speed penalty reduction percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Move while zoomed speed penalty reduction percent: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Slow resistance percent: Stats usage flags: none to ConditionallyApplied
- Ability properties: Slow resistance percent: Usage flags: APUsageFlag_ModifierConditional to removed
- Ability properties: Sprint speed bonus: Stats usage flags: none to ConditionallyApplied
- Ability properties: Sprint speed bonus: Usage flags: APUsageFlag_ModifierConditional to removed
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

## 21 November 2024, build 5375 (nerfed)

Frozen Shelter regen 120 to 110 and spirit scaling 1.638 to 1.4 cut her main heal. Frost Grenade heal 125 to 100 also drops.

Base stats:

- Boon count per boon: none to 1

Weapon:

- Bullet damage: 20.9 to 21
- Falloff start range: 866 to 787

Frost Grenade:

- Heal Amount (upgrade 2): 125 to 100

Frozen Shelter:

- Health Regen: 120 to 110
- Health Regen (upgrade 3): 70 to 60
- Health Regen spirit scaling (upgrade 3): 1.638 to 1.4

Update page: https://sigilmods.app/patches/2024-11-21-5375

## 15 November 2024, build 5363 (adjusted)

Frozen Shelter:

- Behaviour flag: interrupt melee on cast: off to on

Ice Path:

- Behaviour flag: interrupt melee on cast: off to on

Update page: https://sigilmods.app/patches/2024-11-15-5363

## 7 November 2024, build 5339 (buffed)

Bullet damage per boon 0.707 to 0.71 is effectively a rounding-level change.

Base stats:

- Bullet damage per boon: 0.707 to 0.71

Update page: https://sigilmods.app/patches/2024-11-07-5339

## 27 October 2024, build 5313 (nerfed)

Ice Path cooldown rises from 38s to 42s, so the key zoning and repositioning tool is available noticeably less often.

Ice Path:

- Cooldown: 38s to 42s

Update page: https://sigilmods.app/patches/2024-10-27-5313

## 24 October 2024, build 5297 (nerfed)

Arctic Beam max slow 50% to 40% and Frost Grenade heal at upgrade 2 145 to 125 weaken both her control and sustain.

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

Arctic Beam:

- Buildup modifier: Status effect priority: none to 50
- Max Slow: 50% to 40%

Frost Grenade:

- Heal Amount (upgrade 2): 145 to 125

Ice Path:

- Uses flight controls: none to yes

Update page: https://sigilmods.app/patches/2024-10-24-5297

## 10 October 2024, build 5247 (buffed)

Gains a headshot damage bonus of 0.8 and loses the -20 crit scale penalty. Weapon is noticeably stronger on accurate shots.

Base stats:

- Headshot damage bonus: none to 0.8x

Weapon:

- Auto intrinsic modifiers: list of 1 to removed
- Crit scale percent: -20 to removed

Shared with most heroes:

- Move speed: 6.5m/s to 6.8m/s

Update page: https://sigilmods.app/patches/2024-10-10-5247

## 26 September 2024, build 5201 (nerfed)

Bullet damage per boon falls 1.2 to 0.707 (-41%) on top of the game-wide cut, and Arctic Beam's max slow drops 70% to 50%.

Base stats:

- Bullet damage per boon: 1.2 to 0.707
- Level info 21: Use standard upgrade: none to yes
- Level info 22: Use standard upgrade: none to yes
- Level info 23: Use standard upgrade: none to yes

Weapon:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_HIDDEN | CITADEL_ABILITY_BEHAVIOR_SILENT_CAST_FAILURE_FEEDBACK  | CITADEL_ABILITY_BEHAVIOR_NOT_SILENCABLE | CITADEL_ABILITY_BEHAVIOR... to removed
- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_DONT_INTERRUPT_SPRINT | CITADEL_ABILITY_BEHAVIOR_IS_PRIMARY_WEAPON | CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_S... to removed
- Attacks: E attack type heavy: Attack event time: 0.95 to removed
- Attacks: E attack type slide: none to block of 9 values
- Auto intrinsic modifiers: none to list of 1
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
- Crit scale percent: none to -20

Arctic Beam:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_CHANNELLED|CITADEL_ABILITY_BEHAVIOR_NO_TARGET|CITADEL_ABILITY_BEHAVIOR_DONT_AIM_FACING_ENEMY to removed
- Behaviour flag: channelled: off to on
- Behaviour flag: dont aim facing enemy: off to on
- Behaviour flag: no target: off to on
- Max Slow: 70% to 50%

Frost Grenade:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_PROJECTILE | CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVIOR_CAN_HEAL_PLAYERS | CITADEL_ABILITY_BEHAVIOR_... to removed
- Behaviour flag: can heal players: off to on
- Behaviour flag: can set quick cast: off to on
- Behaviour flag: displays damage impact: off to on
- Behaviour flag: projectile: off to on
- Behaviour flag: projectile fired as bullet: off to on

Frozen Shelter:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_CASTABLE_WHILE_BUSY | CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVIOR_REQUIRE_ABILITY_BUTTON_TO_CANCEL to removed
- Behaviour flag: can set quick cast: off to on
- Behaviour flag: castable while busy: off to on
- Behaviour flag: displays damage impact: off to on
- Behaviour flag: require ability button to cancel: off to on

Ice Path:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_DONT_INTERRUPT_SPRINT | CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_PREVENT_BOT_USAGE |  CITADEL_ABILITY_BEHAVIOR_... to removed
- Behaviour flag: castable while busy: off to on
- Behaviour flag: dont interrupt sprint: off to on
- Behaviour flag: movement: off to on
- Behaviour flag: no target: off to on
- Behaviour flag: prevent bot usage: off to on

Shared with most heroes:

- Melee damage per boon: 3.4 to 2.6714

Update page: https://sigilmods.app/patches/2024-09-26-5201

## 16 September 2024, build 5165 (adjusted)

Frozen Shelter:

- Ice dome modifier: Enemy aura modifier: M modifier provided by aura: Duration: none to 0.5
- Ice dome modifier: Friendly aura modifier: M modifier provided by aura: Duration: none to 0.5

Update page: https://sigilmods.app/patches/2024-09-16-5165

## 13 September 2024, build 5145 (adjusted)

Frozen Shelter:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVIOR_CASTABLE_WHILE_BUSY to CITADEL_ABILITY_BEHAVIOR_CASTABLE_WHILE_BUSY | CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVIOR_REQUIRE_ABILITY_BUTTON_TO_CANCEL

Update page: https://sigilmods.app/patches/2024-09-13-5145

## 12 September 2024, build 5136 (nerfed)

Arctic Beam max slow 80% to 70% and cooldown 23s to 24s. Frozen Shelter 120s to 127s and Ice Path 36s to 38s also slower.

Weapon:

- Cancel ability key: none to +in_cancel_ability
- Cancel ability key: none to +in_cancel_ability

Arctic Beam:

- Cooldown: 23s to 24s
- Max Fire Rate Slow: none to 40%
- Max Slow: 80% to 70%
- Cooldown (upgrade 1): -8s to -7.5s

Frost Grenade:

- Cooldown: 21s to 22s

Frozen Shelter:

- Cooldown: 120s to 127s
- Dependent abilities: ability_ice_dome_cancel to removed
- Ice dome modifier: Enemy aura modifier: M modifier provided by aura: Enabled state mask: none to MODIFIER_STATE_SLOWED
- Cooldown (upgrade 2): -40s to -38s

Ice Path:

- Cooldown: 36s to 38s
- Has movement controls: yes to removed
- Cooldown (upgrade 2): -16s to -15s

Update page: https://sigilmods.app/patches/2024-09-12-5136

## 29 August 2024, build 5100 (buffed)

Arctic Beam max slow 60% to 80%, health per boon 45 to 50, and bullet radius 5 to 6. Extra beam range upgrade drops 15m to 13m.

Base stats:

- Bound abilities: E slot ability climb rope: none to citadel_ability_climb_rope
- Health per boon: 45 to 50
- Level info: 38 values changed

Weapon:

- Bullet radius: 5 to 6

Arctic Beam:

- Ability target types: CITADEL_UNIT_TARGET_ALL_ENEMY to CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_GOLD_ORBS
- Max Slow: 60% to 80%
- Extra Beam Range (upgrade 3): 15m to 13m

Frost Grenade:

- Heal Amount (upgrade 2): 135 to 145

Update page: https://sigilmods.app/patches/2024-08-29-5100

## 15 August 2024, build 5059 (adjusted)

Base stats:

- Ability duration scale: none to 1
- Ability range scale: none to 1

Arctic Beam:

- Cancel ability key: +in_mantle to +in_cancel_ability
- Max Slow Build Time: 1.2s to 2s
- Max Slow Percent: 90% to 60%
- Removed modifier: disarmed (buildup modifier: disarm modifier)
- Extra Beam Range spirit scaling (upgrade 3): 0.6552 to 1

Frost Grenade:

- Cancel ability key: +in_mantle to +in_cancel_ability

Frozen Shelter:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT to CITADEL_ABILITY_BEHAVIOR_DISPLAYS_DAMAGE_IMPACT | CITADEL_ABILITY_BEHAVIOR_CASTABLE_WHILE_BUSY
- Cancel ability key: +in_mantle to +in_cancel_ability

Ice Path:

- Ability behaviors: CITADEL_ABILITY_BEHAVIOR_DONT_INTERRUPT_SPRINT | CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_PREVENT_BOT_USAGE |  CITADEL_ABILITY_BEHAVIOR_... to CITADEL_ABILITY_BEHAVIOR_DONT_INTERRUPT_SPRINT | CITADEL_ABILITY_BEHAVIOR_NO_TARGET | CITADEL_ABILITY_BEHAVIOR_PREVENT_BOT_USAGE |  CITADEL_ABILITY_BEHAVIOR_...
- Cancel ability key: +in_mantle to +in_cancel_ability
- Interrupted by: silence movement abilites: on to off

Update page: https://sigilmods.app/patches/2024-08-15-5059

All updates: https://sigilmods.app/patches

---

Sigil is a fan project and is not affiliated with Valve. Deadlock, its game data and names are Valve's; values here are read from the game files as published.
