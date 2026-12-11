# Apollo changes in every Deadlock patch

> Every Deadlock update that changed Apollo, newest first: 32 updates since 22 Jan 2026, each value old to new from the game files. Buffed in 14, nerfed in 5. Latest: 29 Nov 2026.

32 Deadlock updates changed Apollo between 22 January 2026 and 29 November 2026, read from the game files. The latest, build 6889, nerfed Apollo.

## 29 November 2026, build 6889 (nerfed)

Weapon:

- Bullet damage: 18.5 to 19.24

Riposte:

- Pommel knock back speed: 250 to 150

Shared with most heroes:

- Max health: 705 to 730

Update page: https://sigilmods.app/patches/2026-11-29-6889

## 27 November 2026, build 6882 (buffed)

Riposte:

- Cooldown: 22s to 20s
- Slow Duration (upgrade 2): 1s to 1.25s

Update page: https://sigilmods.app/patches/2026-11-27-6882

## 26 November 2026, build 6871 (buffed)

Riposte gets a -9s cooldown on T1 and reflects all bullets. Flawless Advance cooldown rises from 26s to 30s, a real cost.

Base stats:

- Alt fire damage per boon: 0.5 to 0.525

Disengaging Sigil:

- Cooldown: 12s to 11s

Flawless Advance:

- Cooldown: 26s to 30s

Riposte:

- Ability upgrades 2: Property upgrades: damage: none to bonus 100, property name Damage
- Ability upgrades 2: Property upgrades: melee resist reduction: bonus -25, property name MeleeResistReduction to removed
- Ability upgrades 2: Property upgrades: slow duration: none to bonus 1, property name SlowDuration
- Ability upgrades 2: Property upgrades: stun duration: bonus 0.7, property name StunDuration to removed
- Ammo: none to 10
- Behaviour flag: castable while busy: off to on
- Bullet gravity: none to 0.01x
- Bullet lifetime: none to 2s
- Bullet radius: none to 7
- Bullet speed: 10000 to 64000
- Bullets per shot: none to 1
- Cast Range: 0m to 35m
- Damage: none to 100
- Damage at falloff end: none to 10%
- Damage at falloff start: none to 100%
- Damage spirit scaling: none to 1.5
- Dash grace window: 1.3 to 1.8
- Dash Range: 35m to removed
- Falloff end range: none to 2500
- Falloff start range: none to 800
- Headshot bonus end range: none to 1500
- Headshot bonus start range: none to 500
- Headshot multiplier (far): none to 1.65x
- Headshot multiplier (near): none to 1.65x
- Melee Resist: -25% to removed
- Melee Resist Reduction Duration: 3s to removed
- Move Speed: 40% to 50%
- Move speed while shooting: none to 75%
- Move speed while zoomed: none to 100%
- Multibase: weapon_info_base
- New modifier: fencer riposte pommel debuff (pommel debuff modifier)
- Pommel knock back speed: none to 250
- Pommel knock up speed: none to 300
- Range: none to 2500
- Reload time: none to 1.5s
- Removed modifier: fencer riposte attack debuff (debuff modifier)
- Removed modifier: fencer riposte immobilize (immobilize modifier)
- Shots per burst: none to 1
- Slow Duration: 4s to 2s
- Spread: none to 0.5
- Spread (standing): none to 1.5
- Stun Duration: 1.5s to removed
- Time between shots: none to 0.3s
- Weapon infos: 29 values changed
- Cooldown (upgrade 1): -8s to -9s
- Damage (upgrade 2): none to 100
- Melee Resist (upgrade 2): -25% to removed
- Slow Duration (upgrade 2): none to 1s
- Stun Duration (upgrade 2): 0.7s to removed

Shared with most heroes:

- Bullet damage per boon: 0.825 to 0.866
- Health per boon: 45 to 47
- Max health: 770 to 705

Update page: https://sigilmods.app/patches/2026-11-26-6871

## 5 November 2026, build 6851 (buffed)

Itani Lo Sahn:

- Bonus Damage (upgrade 3): 50% to 60%

Riposte:

- Immobilize modifier: Enabled state mask: MODIFIER_STATE_PARRY_DISABLED to MODIFIER_STATE_PARRY_DISABLED | MODIFIER_STATE_DISARMED
- Stun Duration (upgrade 2): 0.6s to 0.7s

Update page: https://sigilmods.app/patches/2026-11-05-6851

## 30 October 2026, build 6826 (buffed)

Riposte Pommel Hit stun goes from 0.8s to 1.5s and T2 goes from 0.4s to 0.6s, a major increase in punish and peel reliability.

Melee:

- Ability target types: CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_TROPHY_ENEMY to CITADEL_UNIT_TARGET_ALL_ENEMY | CITADEL_UNIT_TARGET_PICKUP_ENEMY

Flawless Advance:

- Ability target types: CITADEL_UNIT_TARGET_TROPHY_FRIENDLY | CITADEL_UNIT_TARGET_ALL_ENEMY to CITADEL_UNIT_TARGET_PICKUP_FRIENDLY | CITADEL_UNIT_TARGET_ALL_ENEMY

Itani Lo Sahn:

- Ability target types: CITADEL_UNIT_TARGET_TROPHY_FRIENDLY | CITADEL_UNIT_TARGET_ALL_ENEMY to CITADEL_UNIT_TARGET_PICKUP_FRIENDLY | CITADEL_UNIT_TARGET_ALL_ENEMY
- Interrupted by: is asleep: on to off

Riposte:

- New modifier: fencer riposte immobilize (immobilize modifier)
- Stun Duration: 0.8s to 1.5s
- Stun Duration (upgrade 2): 0.4s to 0.6s

Update page: https://sigilmods.app/patches/2026-10-30-6826

## 20 October 2026, build 6801 (adjusted)

Flawless Advance and Disengaging Sigil gain duration and rush-scale flags. No values change; the dash feel should be the same.

Disengaging Sigil:

- Buff modifier: Duration extendible: none to yes

Flawless Advance:

- Affected by rush movement time scale: none to yes
- Dash buff modifier: Duration extendible: none to yes

Update page: https://sigilmods.app/patches/2026-10-20-6801

## 29 September 2026, build 6711 (adjusted)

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

Disengaging Sigil:

- Ability properties block 1: Ability properties 1: Requires ability upgrade: yes to removed
- Ability properties block 1: Ability properties 2: Requires ability upgrade: yes to removed
- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Flawless Advance:

- State after cast: movement ability restricted: on to off
- State after cast: movement input disabled: off to on
- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Itani Lo Sahn:

- State after cast: movement ability restricted: on to off
- State after cast: movement input disabled: off to on
- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Riposte:

- Weapon info: bullet speed 10000.0 to removed
- Weapon infos: none to block of 1 value

Update page: https://sigilmods.app/patches/2026-09-29-6711

## 16 September 2026, build 6694 (adjusted)

Disengaging Sigil:

- Move Speed: 30% to 24%

Itani Lo Sahn:

- Dash Distance: -30% to -26%

Update page: https://sigilmods.app/patches/2026-09-16-6694

## 12 August 2026, build 6677 (buffed)

Riposte T3 lifesteal rises from 60% for 7s to 75% for 13s. The T2 resist cut to -25% is offset by a stun, so the net is positive.

Itani Lo Sahn:

- Interrupted by: immobilized: on to off

Riposte:

- Ability upgrades 2: Property upgrades: stun duration: none to bonus 0.4, property name StunDuration
- Melee Resist: -22% to -25%
- Melee Resist (upgrade 2): -30% to -25%
- Stun Duration (upgrade 2): none to 0.4s
- Bullet &amp; Spirit Lifesteal vs Target (upgrade 3): 60% to 75%
- Lifesteal Duration (upgrade 3): 7s to 13s

Update page: https://sigilmods.app/patches/2026-08-12-6677

## 28 July 2026, build 6642 (buffed)

Riposte stun rises from 0.6s to 0.8s, and T3 swaps a stun for 60% lifesteal on the target for 7s, which helps sustain in duels.

Riposte:

- Ability upgrades 3: Property upgrades: stun duration: bonus 1.6, property name StunDuration to removed
- Ability upgrades 3: Property upgrades: target lifesteal: none to bonus 60, property name TargetLifesteal
- Ability upgrades 3: Property upgrades: target lifesteal duration: none to bonus 7, property name TargetLifestealDuration
- New modifier: fencer riposte target lifesteal (target lifesteal modifier)
- Stun Duration: 0.6s to 0.8s
- Bullet &amp; Spirit Lifesteal vs Target (upgrade 3): none to 60%
- Lifesteal Duration (upgrade 3): none to 7s
- Stun Duration (upgrade 3): 1.6s to removed

Update page: https://sigilmods.app/patches/2026-07-28-6642

## 1 July 2026, build 6611 (buffed)

Riposte dash range rises from 20m to 35m, a large gain in reach that lets him engage or disengage from farther out.

Riposte:

- Dash Range: 20m to 35m

Update page: https://sigilmods.app/patches/2026-07-01-6611

## 30 June 2026, build 6601 (buffed)

Base stats:

- Level info: 38 values changed

Flawless Advance:

- Heal on hero hit spirit scaling (upgrade 1): 1 to 1.3

Itani Lo Sahn:

- Cooldown: 125s to 145s
- Cooldown (upgrade 2): -40s to -35s
- Bonus Damage (upgrade 3): 40% to 50%

Riposte:

- Dash grace window: 1 to 1.3
- Cooldown (upgrade 1): -7s to -8s

Shared with most heroes:

- Health per boon: 47 to 45

Update page: https://sigilmods.app/patches/2026-06-30-6601

## 11 June 2026, build 6572 (buffed)

Disengaging Sigil:

- Ability upgrades 1: Property upgrades: bonus bullet speed percent: none to bonus 25, property name BonusBulletSpeedPercent
- Ability upgrades 1: Property upgrades: bonus fire rate: none to bonus 25, property name BonusFireRate
- Ability upgrades 1: Property upgrades: buff duration: none to bonus 8, property name BuffDuration
- Ability upgrades 1: Property upgrades: damage: bonus 30, property name Damage to removed
- Ability upgrades 2: Property upgrades: bonus bullet speed percent: bonus 50, property name BonusBulletSpeedPercent to removed
- Ability upgrades 2: Property upgrades: bonus fire rate: bonus 30, property name BonusFireRate to removed
- Ability upgrades 2: Property upgrades: buff duration: bonus 10, property name BuffDuration to removed
- Ability upgrades 2: Property upgrades: resets air limit: none to bonus 1, property name ResetsAirLimit
- Ability upgrades 2: Property upgrades: stamina to restore: none to bonus 1, property name StaminaToRestore
- Ability upgrades 3: Property upgrades: recast time: none to bonus 4, property name RecastTime
- Ability upgrades 3: Property upgrades: resets air limit: bonus 1, property name ResetsAirLimit to removed
- Ability upgrades 3: Property upgrades: stamina to restore: bonus 2, property name StaminaToRestore to removed
- Jump velocity hidden: 10.5 to 16
- Min disengage amount back: none to 0.5
- New modifier: greater withering whip debuff (disarm modifier)
- Sigil height: 15 to removed
- Buff Duration (upgrade 1): none to 8s
- Bullet Velocity (upgrade 1): none to 25%
- Damage (upgrade 1): 30 to removed
- Fire Rate (upgrade 1): none to 25%
- Buff Duration (upgrade 2): 10s to removed
- Bullet Velocity (upgrade 2): 50% to removed
- Fire Rate (upgrade 2): 30% to removed
- Reset Air Limit (upgrade 2): none to 1
- Stamina Restored (upgrade 2): none to 1
- Recast time (upgrade 3): none to 4
- Reset Air Limit (upgrade 3): 1 to removed
- Stamina Restored (upgrade 3): 2 to removed

Update page: https://sigilmods.app/patches/2026-06-11-6572

## 3 June 2026, build 6542 (nerfed)

Riposte melee resist flips from 22% to -22%, upgraded 30% to -30%: takes extra melee damage while active. Verify sign.

Riposte:

- Melee Resist: 22% to -22%
- Melee Resist (upgrade 2): 30% to -30%

Update page: https://sigilmods.app/patches/2026-06-03-6542

## 3 June 2026, build 6541 (adjusted)

Base stats:

- Purchase bonuses: E item slot type weapon mod 1: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 2: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 3: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 4: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE
- Purchase bonuses: E item slot type weapon mod 5: Value type: MODIFIER_VALUE_BASEATTACK_DAMAGE_PERCENT to MODIFIER_VALUE_WEAPON_DAMAGE_INCREASE

Riposte:

- Ability properties: Melee resist reduction: Provided property type: MODIFIER_VALUE_MELEE_DAMAGE_INCREASE_PERCENT to MODIFIER_VALUE_MELEE_RESIST_REDUCTION

Update page: https://sigilmods.app/patches/2026-06-03-6541

## 31 May 2026, build 6539 (buffed)

Sigil fire rate 20% to 30%, Advance heal 30 to 35 and cooldown -10s to -12s at T2. Itani Lo Sahn rises 190 to 200.

Disengaging Sigil:

- Fire Rate (upgrade 2): 20% to 30%

Flawless Advance:

- Heal on hero hit (upgrade 1): 30 to 35
- Heal on hero hit spirit scaling (upgrade 1): 0.75 to 1
- Cooldown (upgrade 2): -10s to -12s

Itani Lo Sahn:

- Delayed Damage: 190 to 200
- Delayed Damage spirit scaling: 2.3 to 2.6

Update page: https://sigilmods.app/patches/2026-05-31-6539

## 22 May 2026, build 6514 (nerfed)

Base stats:

- Health regen: 2/s to 1/s
- Map mod cost bonuses: 60 values changed

Flawless Advance:

- Ability properties: Heal fixed health: M subclass scale function: Scaling stats: ETechPower, EHealingOutput to removed
- Slash collision radius: 4.5 to 4.05

Riposte:

- Dash grace window: none to 1
- Dash Speed: 2400m to 3000m
- Dependent abilities: Ability fencer riposte target select

Shared with most heroes:

- Health per boon: 50 to 47
- Max health: 780 to 770

Update page: https://sigilmods.app/patches/2026-05-22-6514

## 30 April 2026, build 6468 (adjusted)

Bullet damage per boon rises 0.75 to 0.825, a real late-game gain, but Disengaging Sigil damage falls from 100 to 85.

Base stats:

- Bullet damage per boon: 0.75 to 0.825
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

Disengaging Sigil:

- Damage: 100 to 85

Itani Lo Sahn:

- Target modifier: Enabled state mask: MODIFIER_STATE_HEALING_DISABLED | MODIFIER_STATE_DISARMED | MODIFIER_STATE_SILENCED | MODIFIER_STATE_MUTED | MODIFIER_STATE_DASH_DISABLED_DEBUFF | MODIFIER_S... to MODIFIER_STATE_MOD_NO_CLEANSE | MODIFIER_STATE_HEALING_DISABLED | MODIFIER_STATE_DISARMED | MODIFIER_STATE_SILENCED | MODIFIER_STATE_MUTED | MODIFIER_STATE_D...

Shared with most heroes:

- Health per boon: 57 to 50

Update page: https://sigilmods.app/patches/2026-04-30-6468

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

Weapon:

- Bullet damage: 17 to 18.5

Riposte:

- Melee Resist (upgrade 2): 22% to 30%
- Stun Duration (upgrade 3): 1.2s to 1.6s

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

Flawless Advance gains a new upgrade 3 dash speed of 550m, adding mobility where none was before.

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

Flawless Advance:

- Ability upgrades 3: Property upgrades 8: none to bonus 550, property name DashSpeed
- Dash Speed (upgrade 3): none to 550m

Shared with most heroes:

- Health per boon: 44 to 52
- Max health: 740 to 780

Update page: https://sigilmods.app/patches/2026-03-10-6384

## 6 March 2026, build 6359 (adjusted)

Flawless Advance:

- Ability upgrades 2: Property upgrades: dash speed: bonus 550, property name DashSpeed to removed
- Dash Speed (upgrade 2): 550m to removed

Itani Lo Sahn:

- Ability properties: Dash radius: M subclass scale function: Class: scale_function_single_stat to removed
- Ability properties: Dash radius: M subclass scale function: Function disabled: none to yes
- Chase cam offset: 160 to removed
- Chase cam offset time: 1 to removed
- Chase cam speed: 1200 to removed
- Delayed Damage: 225 to 190
- Delayed Damage spirit scaling: 1.6 to 2.3
- Finish offset: 200.0, -100, 100.0 to removed
- Holding duration: none to 1.2
- New modifier: cursed non hero (target non hero modifier)
- Non hero damage delay: none to 0.1
- On hit distance extension: 200 to removed
- Only turn on hit: yes to removed
- Sweeping duration: none to 1.4
- Target modifier: Damage time offset: 0.4 to 0.3
- Use chase cam: 0 to removed

Riposte:

- Ability properties: Melee resist reduction: Provided property type: MODIFIER_VALUE_MELEE_DAMAGE_REDUCTION_PERCENT to MODIFIER_VALUE_MELEE_DAMAGE_INCREASE_PERCENT
- Dependent abilities: Ability fencer riposte attack
- Melee Resist: -22% to 22%
- New modifier: fencer riposte attack debuff (debuff modifier)
- Removed modifier: fencer riposte ability lifesteal (buff modifier)
- Removed modifier: riposte slow (slow modifier)
- Melee Resist (upgrade 2): -22% to 22%

Update page: https://sigilmods.app/patches/2026-03-06-6359

## 19 February 2026, build 6329 (adjusted)

Item draft weight block cleared to null. No stat value changed, so combat numbers are the same.

Base stats:

- Item draft weights: block of 176 values to removed

Update page: https://sigilmods.app/patches/2026-02-19-6329

## 17 February 2026, build 6323 (nerfed)

Disengaging Sigil:

- Behaviour flag: movement: off to on

Flawless Advance:

- Base Damage: 30 to 25
- Base Damage spirit scaling: 0.7 to 0.55
- Max Hold Damage: 45 to 40
- Max Hold Damage spirit scaling: 1.1 to 0.9
- Perfect Damage: 75 to 65
- Perfect Damage spirit scaling: 1.65 to 1.55
- Radius: 2m to 1.85m
- Slash collision radius: 5 to 4.5
- Slash Radius: 1.75m to 1.6m
- Heal on hero hit (upgrade 1): 35 to 30
- Perfect Damage (upgrade 3): 75 to 65

Itani Lo Sahn:

- Delayed Damage: 250 to 225
- Delayed Damage spirit scaling: 1.75 to 1.6

Riposte:

- Ability upgrades 2: Property upgrades: bullet resist reduction: bonus -15, property name BulletResistReduction to removed
- Ability upgrades 2: Property upgrades: melee resist reduction: none to bonus -22, property name MeleeResistReduction
- Bullet Resist: -15% to removed
- Bullet Resist Reduction Duration: 3s to removed
- Melee Resist: none to -22%
- Melee Resist Reduction Duration: none to 3s
- Bullet Resist (upgrade 2): -15% to removed
- Melee Resist (upgrade 2): none to -22%

Update page: https://sigilmods.app/patches/2026-02-17-6323

## 16 February 2026, build 6316 (adjusted)

Base stats:

- Added time: 1768852800 to removed

Itani Lo Sahn:

- Healing Reduction: 100% to removed
- Healing Reduction: 100% to removed
- Target modifier: Auto register modifier value from ability property name: HealAmpReceivePenaltyPercent
- Target modifier: Auto register modifier value from ability property name: HealAmpRegenPenaltyPercent
- Target modifier: Enabled state mask: MODIFIER_STATE_DISARMED | MODIFIER_STATE_SILENCED | MODIFIER_STATE_MUTED | MODIFIER_STATE_DASH_DISABLED_DEBUFF | MODIFIER_STATE_SILENCE_MOVEMENT_ABILITES to MODIFIER_STATE_HEALING_DISABLED | MODIFIER_STATE_DISARMED | MODIFIER_STATE_SILENCED | MODIFIER_STATE_MUTED | MODIFIER_STATE_DASH_DISABLED_DEBUFF | MODIFIER_S...

Update page: https://sigilmods.app/patches/2026-02-16-6316

## 14 February 2026, build 6304 (adjusted)

Itani Lo Sahn:

- Target modifier: Enabled state mask: MODIFIER_STATE_DISARMED | MODIFIER_STATE_SILENCED | MODIFIER_STATE_MUTED | MODIFIER_STATE_GLITCHED | MODIFIER_STATE_DASH_DISABLED_DEBUFF | MODIFIER_STATE_SIL... to MODIFIER_STATE_DISARMED | MODIFIER_STATE_SILENCED | MODIFIER_STATE_MUTED | MODIFIER_STATE_DASH_DISABLED_DEBUFF | MODIFIER_STATE_SILENCE_MOVEMENT_ABILITES

Update page: https://sigilmods.app/patches/2026-02-14-6304

## 13 February 2026, build 6301 (buffed)

Base stats:

- Bullet damage per boon: 0.6 to 0.75

Flawless Advance:

- Ability upgrades 2: Property upgrades: bullet resist: none to bonus 60, property name BulletResist
- Ability upgrades 2: Property upgrades: dash buff duration: none to bonus 1.5, property name DashBuffDuration
- New modifier: dashmodifier (dash buff modifier)
- Bullet Resist (upgrade 2): none to 60%
- Dash buff duration (upgrade 2): none to 1.5

Update page: https://sigilmods.app/patches/2026-02-13-6301

## 12 February 2026, build 6283 (buffed)

Max health 700 to 740 and health per boon 41 to 44 make the new fencer harder to burst down than his baseline stats would suggest.

Base stats:

- Health per boon: 41 to 44
- Max health: 700 to 740
- Prerelease only: yes to no

Weapon:

- New ability

Melee:

- New ability

Disengaging Sigil:

- New ability

Flawless Advance:

- New ability

Itani Lo Sahn:

- New ability

Riposte:

- New ability

Update page: https://sigilmods.app/patches/2026-02-12-6283

## 9 February 2026, build 6267 (nerfed)

Bullet damage per boon drops from 1.2 to 0.6 (-50%), halving the payoff of stacking boons on his gun damage.

Base stats:

- Bullet damage per boon: 1.2 to 0.6

Update page: https://sigilmods.app/patches/2026-02-09-6267

## 5 February 2026, build 6245 (adjusted)

Base stats:

- Item draft weights: Upgrade mystic reverb: none to 1
- Item draft weights: Upgrade tech bleed: 1 to removed

Update page: https://sigilmods.app/patches/2026-02-05-6245

## 2 February 2026, build 6224 (adjusted)

Base stats:

- Item draft weights: Upgrade crushing fists: 2.2 to 1.8
- Item draft weights: Upgrade melee charge: 2.2 to 1.8

Update page: https://sigilmods.app/patches/2026-02-02-6224

## 22 January 2026, build 6127 (added)

- New hero

Update page: https://sigilmods.app/patches/2026-01-22-6127

All updates: https://sigilmods.app/patches

---

Sigil is a fan project and is not affiliated with Valve. Deadlock, its game data and names are Valve's; values here are read from the game files as published.
