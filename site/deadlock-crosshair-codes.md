# Deadlock crosshair codes

> Ready Deadlock crosshairs with a preview of each, the console line to paste and the DL share code, plus every crosshair setting and how to apply one.

Deadlock's crosshair is a set of twenty console settings. Paste a crosshair's console line into your autoexec or the game's console, or paste its share code into Sigil.

## How crosshairs work in Deadlock

- Each setting starts with `citadel_crosshair_`. The game reads them at launch and after a change in its own crosshair editor.
- Set the whole set at once. A partial set leaves the rest of your old crosshair in place.
- A share code starts with `DL.` and carries the same values as one line of text. Sigil makes and reads codes through deadlock-api.

The settings, each with the `citadel_crosshair_` prefix:

- `pip_gap` (0 to 64) and `pip_gap_static` (true or false): the distance of the four lines from the centre, and whether it stays fixed while you move.
- `pip_height` and `pip_width` (0 to 64): the length and thickness of the lines.
- `pip_opacity` (0 to 1): how solid the lines are.
- `pip_outline_border`, `pip_outline_gap` (0 to 16) and `pip_outline_opacity` (0 to 1): the outline around the lines.
- `dot_size` (0 to 64), `dot_opacity` (0 to 1), and `dot_outline_border`, `dot_outline_gap`, `dot_outline_opacity`: the centre dot and its outline.
- `color_r`, `color_g`, `color_b` and `outline_color_r`, `outline_color_g`, `outline_color_b` (0 to 255): the colour, and the outline colour.
- `disable_hero_specific_crosshairs` (true or false): one crosshair for every hero.

## Ready crosshairs

These are the crosshairs Sigil ships in its community library. Sigil Default and Game Default carry the default values from Grimoire's crosshair code (MIT); Game Default is what a fresh install of the game uses. Each preview is drawn from the same numbers as the config builder, at 1080p scale and twice the size. None is ranked, and none is a pro player's.

### Big Dot No Outline

Console line:

```
citadel_crosshair_pip_gap 5; citadel_crosshair_pip_gap_static true; citadel_crosshair_pip_height 10; citadel_crosshair_pip_width 2; citadel_crosshair_pip_opacity 0.00; citadel_crosshair_pip_outline_border 1; citadel_crosshair_pip_outline_gap 0; citadel_crosshair_pip_outline_opacity 0.00; citadel_crosshair_dot_size 6; citadel_crosshair_dot_opacity 1.00; citadel_crosshair_dot_outline_border 0; citadel_crosshair_dot_outline_gap 0; citadel_crosshair_dot_outline_opacity 0.00; citadel_crosshair_color_r 0; citadel_crosshair_color_g 255; citadel_crosshair_color_b 0; citadel_crosshair_outline_color_r 0; citadel_crosshair_outline_color_g 0; citadel_crosshair_outline_color_b 0; citadel_crosshair_disable_hero_specific_crosshairs false
```

Share code:

```
DL.AQBnbfXiAQK4NAL5AQIOAQWik5vGAgIFZmFsc2UCDQEFxvj3.gYCBHRydWUCCgEF7Z_qpgYCATICCwEFtMTW8wwCAjEwAgoBBcuk0ekHAgE1AgoBBeXdmdIEAgEwAgoBBfOHp7YDAgExAgoBBffx1KAFAgEwAgoBBdbB3b4MAgEwAgoBBZLCyfAJAgE2AgkBBNXlh3kCATECCgEFnbr69w8CATACCgEF3OCm0A8CATACCgEF2bKFqQgCATACCgEFnMH9hgECATACDAEFgYiAmQcCAzI1NQIKAQWzmvLjBAIBMAIKAQWZqNP3BwIBMAIKAQXb0OChAwIBMAIKAQXsz4voBQIBMA==
```

### Bold

Console line:

```
citadel_crosshair_pip_gap 6; citadel_crosshair_pip_gap_static true; citadel_crosshair_pip_height 12; citadel_crosshair_pip_width 4; citadel_crosshair_pip_opacity 1.00; citadel_crosshair_pip_outline_border 1; citadel_crosshair_pip_outline_gap 0; citadel_crosshair_pip_outline_opacity 1.00; citadel_crosshair_dot_size 8; citadel_crosshair_dot_opacity 0.00; citadel_crosshair_dot_outline_border 2; citadel_crosshair_dot_outline_gap 0; citadel_crosshair_dot_outline_opacity 0.00; citadel_crosshair_color_r 255; citadel_crosshair_color_g 60; citadel_crosshair_color_b 60; citadel_crosshair_outline_color_r 0; citadel_crosshair_outline_color_g 0; citadel_crosshair_outline_color_b 0; citadel_crosshair_disable_hero_specific_crosshairs false
```

Share code:

```
DL.AQD6ABFtAQK4NAL7AQIOAQWik5vGAgIFZmFsc2UCDQEFxvj3.gYCBHRydWUCCgEF7Z_qpgYCATQCCwEFtMTW8wwCAjEyAgoBBcuk0ekHAgE2AgoBBeXdmdIEAgExAgoBBfOHp7YDAgExAgoBBffx1KAFAgEwAgoBBdbB3b4MAgExAgoBBZLCyfAJAgE4AgkBBNXlh3kCATACCgEFnbr69w8CATICCgEF3OCm0A8CATACCgEF2bKFqQgCATACDAEFnMH9hgECAzI1NQILAQWBiICZBwICNjACCwEFs5ry4wQCAjYwAgoBBZmo0_cHAgEwAgoBBdvQ4KEDAgEwAgoBBezPi.gFAgEw
```

### Boxed Dot

Console line:

```
citadel_crosshair_pip_gap 5; citadel_crosshair_pip_gap_static true; citadel_crosshair_pip_height 10; citadel_crosshair_pip_width 2; citadel_crosshair_pip_opacity 0.00; citadel_crosshair_pip_outline_border 1; citadel_crosshair_pip_outline_gap 0; citadel_crosshair_pip_outline_opacity 0.00; citadel_crosshair_dot_size 2; citadel_crosshair_dot_opacity 1.00; citadel_crosshair_dot_outline_border 1; citadel_crosshair_dot_outline_gap 8; citadel_crosshair_dot_outline_opacity 1.00; citadel_crosshair_color_r 255; citadel_crosshair_color_g 255; citadel_crosshair_color_b 255; citadel_crosshair_outline_color_r 255; citadel_crosshair_outline_color_g 255; citadel_crosshair_outline_color_b 255; citadel_crosshair_disable_hero_specific_crosshairs false
```

Share code:

```
DL.AQDyYAgiAQK4NAKDAgIOAQWik5vGAgIFZmFsc2UCDQEFxvj3.gYCBHRydWUCCgEF7Z_qpgYCATICCwEFtMTW8wwCAjEwAgoBBcuk0ekHAgE1AgoBBeXdmdIEAgEwAgoBBfOHp7YDAgExAgoBBffx1KAFAgEwAgoBBdbB3b4MAgEwAgoBBZLCyfAJAgEyAgkBBNXlh3kCATECCgEFnbr69w8CATECCgEF3OCm0A8CATgCCgEF2bKFqQgCATECDAEFnMH9hgECAzI1NQIMAQWBiICZBwIDMjU1AgwBBbOa8uMEAgMyNTUCDAEFmajT9wcCAzI1NQIMAQXb0OChAwIDMjU1AgwBBezPi.gFAgMyNTU=
```

### Clean Green

Console line:

```
citadel_crosshair_pip_gap 5; citadel_crosshair_pip_gap_static true; citadel_crosshair_pip_height 10; citadel_crosshair_pip_width 2; citadel_crosshair_pip_opacity 1.00; citadel_crosshair_pip_outline_border 0; citadel_crosshair_pip_outline_gap 0; citadel_crosshair_pip_outline_opacity 0.00; citadel_crosshair_dot_size 8; citadel_crosshair_dot_opacity 0.00; citadel_crosshair_dot_outline_border 2; citadel_crosshair_dot_outline_gap 0; citadel_crosshair_dot_outline_opacity 0.00; citadel_crosshair_color_r 0; citadel_crosshair_color_g 255; citadel_crosshair_color_b 0; citadel_crosshair_outline_color_r 0; citadel_crosshair_outline_color_g 0; citadel_crosshair_outline_color_b 0; citadel_crosshair_disable_hero_specific_crosshairs false
```

Share code:

```
DL.AQDfmSttAQK4NAL5AQIOAQWik5vGAgIFZmFsc2UCDQEFxvj3.gYCBHRydWUCCgEF7Z_qpgYCATICCwEFtMTW8wwCAjEwAgoBBcuk0ekHAgE1AgoBBeXdmdIEAgExAgoBBfOHp7YDAgEwAgoBBffx1KAFAgEwAgoBBdbB3b4MAgEwAgoBBZLCyfAJAgE4AgkBBNXlh3kCATACCgEFnbr69w8CATICCgEF3OCm0A8CATACCgEF2bKFqQgCATACCgEFnMH9hgECATACDAEFgYiAmQcCAzI1NQIKAQWzmvLjBAIBMAIKAQWZqNP3BwIBMAIKAQXb0OChAwIBMAIKAQXsz4voBQIBMA==
```

### Cross and Dot

Console line:

```
citadel_crosshair_pip_gap 4; citadel_crosshair_pip_gap_static true; citadel_crosshair_pip_height 8; citadel_crosshair_pip_width 2; citadel_crosshair_pip_opacity 1.00; citadel_crosshair_pip_outline_border 1; citadel_crosshair_pip_outline_gap 0; citadel_crosshair_pip_outline_opacity 1.00; citadel_crosshair_dot_size 2; citadel_crosshair_dot_opacity 1.00; citadel_crosshair_dot_outline_border 1; citadel_crosshair_dot_outline_gap 0; citadel_crosshair_dot_outline_opacity 1.00; citadel_crosshair_color_r 0; citadel_crosshair_color_g 255; citadel_crosshair_color_b 255; citadel_crosshair_outline_color_r 0; citadel_crosshair_outline_color_g 0; citadel_crosshair_outline_color_b 0; citadel_crosshair_disable_hero_specific_crosshairs false
```

Share code:

```
DL.AQBjzOd7AQK4NAL6AQIOAQWik5vGAgIFZmFsc2UCDQEFxvj3.gYCBHRydWUCCgEF7Z_qpgYCATICCgEFtMTW8wwCATgCCgEFy6TR6QcCATQCCgEF5d2Z0gQCATECCgEF84entgMCATECCgEF9_HUoAUCATACCgEF1sHdvgwCATECCgEFksLJ8AkCATICCQEE1eWHeQIBMQIKAQWduvr3DwIBMQIKAQXc4KbQDwIBMAIKAQXZsoWpCAIBMQIKAQWcwf2GAQIBMAIMAQWBiICZBwIDMjU1AgwBBbOa8uMEAgMyNTUCCgEFmajT9wcCATACCgEF29DgoQMCATACCgEF7M.L6AUCATA=
```

### Sigil Default

Console line:

```
citadel_crosshair_pip_gap 5; citadel_crosshair_pip_gap_static true; citadel_crosshair_pip_height 10; citadel_crosshair_pip_width 2; citadel_crosshair_pip_opacity 1.00; citadel_crosshair_pip_outline_border 1; citadel_crosshair_pip_outline_gap 0; citadel_crosshair_pip_outline_opacity 1.00; citadel_crosshair_dot_size 8; citadel_crosshair_dot_opacity 0.00; citadel_crosshair_dot_outline_border 2; citadel_crosshair_dot_outline_gap 0; citadel_crosshair_dot_outline_opacity 0.00; citadel_crosshair_color_r 0; citadel_crosshair_color_g 255; citadel_crosshair_color_b 0; citadel_crosshair_outline_color_r 0; citadel_crosshair_outline_color_g 0; citadel_crosshair_outline_color_b 0; citadel_crosshair_disable_hero_specific_crosshairs false
```

Share code:

```
DL.AQAiFvB_AQK4NAL5AQIOAQWik5vGAgIFZmFsc2UCDQEFxvj3.gYCBHRydWUCCgEF7Z_qpgYCATICCwEFtMTW8wwCAjEwAgoBBcuk0ekHAgE1AgoBBeXdmdIEAgExAgoBBfOHp7YDAgExAgoBBffx1KAFAgEwAgoBBdbB3b4MAgExAgoBBZLCyfAJAgE4AgkBBNXlh3kCATACCgEFnbr69w8CATICCgEF3OCm0A8CATACCgEF2bKFqQgCATACCgEFnMH9hgECATACDAEFgYiAmQcCAzI1NQIKAQWzmvLjBAIBMAIKAQWZqNP3BwIBMAIKAQXb0OChAwIBMAIKAQXsz4voBQIBMA==
```

### Dot

Console line:

```
citadel_crosshair_pip_gap 5; citadel_crosshair_pip_gap_static true; citadel_crosshair_pip_height 10; citadel_crosshair_pip_width 2; citadel_crosshair_pip_opacity 0.00; citadel_crosshair_pip_outline_border 1; citadel_crosshair_pip_outline_gap 0; citadel_crosshair_pip_outline_opacity 0.00; citadel_crosshair_dot_size 4; citadel_crosshair_dot_opacity 1.00; citadel_crosshair_dot_outline_border 1; citadel_crosshair_dot_outline_gap 0; citadel_crosshair_dot_outline_opacity 1.00; citadel_crosshair_color_r 255; citadel_crosshair_color_g 255; citadel_crosshair_color_b 255; citadel_crosshair_outline_color_r 0; citadel_crosshair_outline_color_g 0; citadel_crosshair_outline_color_b 0; citadel_crosshair_disable_hero_specific_crosshairs false
```

Share code:

```
DL.AQCfNnV6AQK4NAL9AQIOAQWik5vGAgIFZmFsc2UCDQEFxvj3.gYCBHRydWUCCgEF7Z_qpgYCATICCwEFtMTW8wwCAjEwAgoBBcuk0ekHAgE1AgoBBeXdmdIEAgEwAgoBBfOHp7YDAgExAgoBBffx1KAFAgEwAgoBBdbB3b4MAgEwAgoBBZLCyfAJAgE0AgkBBNXlh3kCATECCgEFnbr69w8CATECCgEF3OCm0A8CATACCgEF2bKFqQgCATECDAEFnMH9hgECAzI1NQIMAQWBiICZBwIDMjU1AgwBBbOa8uMEAgMyNTUCCgEFmajT9wcCATACCgEF29DgoQMCATACCgEF7M.L6AUCATA=
```

### Dynamic Spread

Console line:

```
citadel_crosshair_pip_gap 4; citadel_crosshair_pip_gap_static false; citadel_crosshair_pip_height 10; citadel_crosshair_pip_width 2; citadel_crosshair_pip_opacity 1.00; citadel_crosshair_pip_outline_border 1; citadel_crosshair_pip_outline_gap 0; citadel_crosshair_pip_outline_opacity 1.00; citadel_crosshair_dot_size 8; citadel_crosshair_dot_opacity 0.00; citadel_crosshair_dot_outline_border 2; citadel_crosshair_dot_outline_gap 0; citadel_crosshair_dot_outline_opacity 0.00; citadel_crosshair_color_r 100; citadel_crosshair_color_g 200; citadel_crosshair_color_b 255; citadel_crosshair_outline_color_r 0; citadel_crosshair_outline_color_g 0; citadel_crosshair_outline_color_b 0; citadel_crosshair_disable_hero_specific_crosshairs false
```

Share code:

```
DL.AQCsxy3aAQK4NAL.AQIOAQWik5vGAgIFZmFsc2UCDgEFxvj3.gYCBWZhbHNlAgoBBe2f6qYGAgEyAgsBBbTE1vMMAgIxMAIKAQXLpNHpBwIBNAIKAQXl3ZnSBAIBMQIKAQXzh6e2AwIBMQIKAQX38dSgBQIBMAIKAQXWwd2.DAIBMQIKAQWSwsnwCQIBOAIJAQTV5Yd5AgEwAgoBBZ26.vcPAgEyAgoBBdzgptAPAgEwAgoBBdmyhakIAgEwAgwBBZzB_YYBAgMxMDACDAEFgYiAmQcCAzIwMAIMAQWzmvLjBAIDMjU1AgoBBZmo0_cHAgEwAgoBBdvQ4KEDAgEwAgoBBezPi.gFAgEw
```

### Game Default

Console line:

```
citadel_crosshair_pip_gap 4; citadel_crosshair_pip_gap_static false; citadel_crosshair_pip_height 16; citadel_crosshair_pip_width 2; citadel_crosshair_pip_opacity 0.50; citadel_crosshair_pip_outline_border 1; citadel_crosshair_pip_outline_gap 1; citadel_crosshair_pip_outline_opacity 0.70; citadel_crosshair_dot_size 4; citadel_crosshair_dot_opacity 0.70; citadel_crosshair_dot_outline_border 2; citadel_crosshair_dot_outline_gap 2; citadel_crosshair_dot_outline_opacity 0.70; citadel_crosshair_color_r 255; citadel_crosshair_color_g 255; citadel_crosshair_color_b 255; citadel_crosshair_outline_color_r 0; citadel_crosshair_outline_color_g 0; citadel_crosshair_outline_color_b 0; citadel_crosshair_disable_hero_specific_crosshairs false
```

Share code:

```
DL.AQC2j0ihAQK4NAKGAgIOAQWik5vGAgIFZmFsc2UCDgEFxvj3.gYCBWZhbHNlAgoBBe2f6qYGAgEyAgsBBbTE1vMMAgIxNgIKAQXLpNHpBwIBNAIMAQXl3ZnSBAIDMC41AgoBBfOHp7YDAgExAgoBBffx1KAFAgExAgwBBdbB3b4MAgMwLjcCCgEFksLJ8AkCATQCCwEE1eWHeQIDMC43AgoBBZ26.vcPAgEyAgoBBdzgptAPAgEyAgwBBdmyhakIAgMwLjcCDAEFnMH9hgECAzI1NQIMAQWBiICZBwIDMjU1AgwBBbOa8uMEAgMyNTUCCgEFmajT9wcCATACCgEF29DgoQMCATACCgEF7M.L6AUCATA=
```

### Hairline

Console line:

```
citadel_crosshair_pip_gap 3; citadel_crosshair_pip_gap_static true; citadel_crosshair_pip_height 8; citadel_crosshair_pip_width 1; citadel_crosshair_pip_opacity 0.90; citadel_crosshair_pip_outline_border 0; citadel_crosshair_pip_outline_gap 0; citadel_crosshair_pip_outline_opacity 0.00; citadel_crosshair_dot_size 8; citadel_crosshair_dot_opacity 0.00; citadel_crosshair_dot_outline_border 2; citadel_crosshair_dot_outline_gap 0; citadel_crosshair_dot_outline_opacity 0.00; citadel_crosshair_color_r 255; citadel_crosshair_color_g 255; citadel_crosshair_color_b 255; citadel_crosshair_outline_color_r 0; citadel_crosshair_outline_color_g 0; citadel_crosshair_outline_color_b 0; citadel_crosshair_disable_hero_specific_crosshairs false
```

Share code:

```
DL.AQAq6dLzAQK4NAL.AQIOAQWik5vGAgIFZmFsc2UCDQEFxvj3.gYCBHRydWUCCgEF7Z_qpgYCATECCgEFtMTW8wwCATgCCgEFy6TR6QcCATMCDAEF5d2Z0gQCAzAuOQIKAQXzh6e2AwIBMAIKAQX38dSgBQIBMAIKAQXWwd2.DAIBMAIKAQWSwsnwCQIBOAIJAQTV5Yd5AgEwAgoBBZ26.vcPAgEyAgoBBdzgptAPAgEwAgoBBdmyhakIAgEwAgwBBZzB_YYBAgMyNTUCDAEFgYiAmQcCAzI1NQIMAQWzmvLjBAIDMjU1AgoBBZmo0_cHAgEwAgoBBdvQ4KEDAgEwAgoBBezPi.gFAgEw
```

### Heavy Outline

Console line:

```
citadel_crosshair_pip_gap 5; citadel_crosshair_pip_gap_static true; citadel_crosshair_pip_height 10; citadel_crosshair_pip_width 2; citadel_crosshair_pip_opacity 1.00; citadel_crosshair_pip_outline_border 2; citadel_crosshair_pip_outline_gap 1; citadel_crosshair_pip_outline_opacity 1.00; citadel_crosshair_dot_size 8; citadel_crosshair_dot_opacity 0.00; citadel_crosshair_dot_outline_border 2; citadel_crosshair_dot_outline_gap 0; citadel_crosshair_dot_outline_opacity 0.00; citadel_crosshair_color_r 255; citadel_crosshair_color_g 255; citadel_crosshair_color_b 255; citadel_crosshair_outline_color_r 0; citadel_crosshair_outline_color_g 0; citadel_crosshair_outline_color_b 0; citadel_crosshair_disable_hero_specific_crosshairs false
```

Share code:

```
DL.AQBXO9K3AQK4NAL9AQIOAQWik5vGAgIFZmFsc2UCDQEFxvj3.gYCBHRydWUCCgEF7Z_qpgYCATICCwEFtMTW8wwCAjEwAgoBBcuk0ekHAgE1AgoBBeXdmdIEAgExAgoBBfOHp7YDAgEyAgoBBffx1KAFAgExAgoBBdbB3b4MAgExAgoBBZLCyfAJAgE4AgkBBNXlh3kCATACCgEFnbr69w8CATICCgEF3OCm0A8CATACCgEF2bKFqQgCATACDAEFnMH9hgECAzI1NQIMAQWBiICZBwIDMjU1AgwBBbOa8uMEAgMyNTUCCgEFmajT9wcCATACCgEF29DgoQMCATACCgEF7M.L6AUCATA=
```

### Long Lines

Console line:

```
citadel_crosshair_pip_gap 8; citadel_crosshair_pip_gap_static true; citadel_crosshair_pip_height 24; citadel_crosshair_pip_width 2; citadel_crosshair_pip_opacity 1.00; citadel_crosshair_pip_outline_border 1; citadel_crosshair_pip_outline_gap 0; citadel_crosshair_pip_outline_opacity 1.00; citadel_crosshair_dot_size 8; citadel_crosshair_dot_opacity 0.00; citadel_crosshair_dot_outline_border 2; citadel_crosshair_dot_outline_gap 0; citadel_crosshair_dot_outline_opacity 0.00; citadel_crosshair_color_r 255; citadel_crosshair_color_g 140; citadel_crosshair_color_b 0; citadel_crosshair_outline_color_r 0; citadel_crosshair_outline_color_g 0; citadel_crosshair_outline_color_b 0; citadel_crosshair_disable_hero_specific_crosshairs false
```

Share code:

```
DL.AQAnx99DAQK4NAL7AQIOAQWik5vGAgIFZmFsc2UCDQEFxvj3.gYCBHRydWUCCgEF7Z_qpgYCATICCwEFtMTW8wwCAjI0AgoBBcuk0ekHAgE4AgoBBeXdmdIEAgExAgoBBfOHp7YDAgExAgoBBffx1KAFAgEwAgoBBdbB3b4MAgExAgoBBZLCyfAJAgE4AgkBBNXlh3kCATACCgEFnbr69w8CATICCgEF3OCm0A8CATACCgEF2bKFqQgCATACDAEFnMH9hgECAzI1NQIMAQWBiICZBwIDMTQwAgoBBbOa8uMEAgEwAgoBBZmo0_cHAgEwAgoBBdvQ4KEDAgEwAgoBBezPi.gFAgEw
```

### Micro Dot

Console line:

```
citadel_crosshair_pip_gap 5; citadel_crosshair_pip_gap_static true; citadel_crosshair_pip_height 10; citadel_crosshair_pip_width 2; citadel_crosshair_pip_opacity 0.00; citadel_crosshair_pip_outline_border 1; citadel_crosshair_pip_outline_gap 0; citadel_crosshair_pip_outline_opacity 0.00; citadel_crosshair_dot_size 2; citadel_crosshair_dot_opacity 1.00; citadel_crosshair_dot_outline_border 1; citadel_crosshair_dot_outline_gap 0; citadel_crosshair_dot_outline_opacity 1.00; citadel_crosshair_color_r 255; citadel_crosshair_color_g 255; citadel_crosshair_color_b 255; citadel_crosshair_outline_color_r 0; citadel_crosshair_outline_color_g 0; citadel_crosshair_outline_color_b 0; citadel_crosshair_disable_hero_specific_crosshairs false
```

Share code:

```
DL.AQAEV8BGAQK4NAL9AQIOAQWik5vGAgIFZmFsc2UCDQEFxvj3.gYCBHRydWUCCgEF7Z_qpgYCATICCwEFtMTW8wwCAjEwAgoBBcuk0ekHAgE1AgoBBeXdmdIEAgEwAgoBBfOHp7YDAgExAgoBBffx1KAFAgEwAgoBBdbB3b4MAgEwAgoBBZLCyfAJAgEyAgkBBNXlh3kCATECCgEFnbr69w8CATECCgEF3OCm0A8CATACCgEF2bKFqQgCATECDAEFnMH9hgECAzI1NQIMAQWBiICZBwIDMjU1AgwBBbOa8uMEAgMyNTUCCgEFmajT9wcCATACCgEF29DgoQMCATACCgEF7M.L6AUCATA=
```

### Red Dot

Console line:

```
citadel_crosshair_pip_gap 5; citadel_crosshair_pip_gap_static true; citadel_crosshair_pip_height 10; citadel_crosshair_pip_width 2; citadel_crosshair_pip_opacity 0.00; citadel_crosshair_pip_outline_border 1; citadel_crosshair_pip_outline_gap 0; citadel_crosshair_pip_outline_opacity 0.00; citadel_crosshair_dot_size 4; citadel_crosshair_dot_opacity 1.00; citadel_crosshair_dot_outline_border 1; citadel_crosshair_dot_outline_gap 0; citadel_crosshair_dot_outline_opacity 1.00; citadel_crosshair_color_r 255; citadel_crosshair_color_g 40; citadel_crosshair_color_b 40; citadel_crosshair_outline_color_r 0; citadel_crosshair_outline_color_g 0; citadel_crosshair_outline_color_b 0; citadel_crosshair_disable_hero_specific_crosshairs false
```

Share code:

```
DL.AQDPyZY8AQK4NAL7AQIOAQWik5vGAgIFZmFsc2UCDQEFxvj3.gYCBHRydWUCCgEF7Z_qpgYCATICCwEFtMTW8wwCAjEwAgoBBcuk0ekHAgE1AgoBBeXdmdIEAgEwAgoBBfOHp7YDAgExAgoBBffx1KAFAgEwAgoBBdbB3b4MAgEwAgoBBZLCyfAJAgE0AgkBBNXlh3kCATECCgEFnbr69w8CATECCgEF3OCm0A8CATACCgEF2bKFqQgCATECDAEFnMH9hgECAzI1NQILAQWBiICZBwICNDACCwEFs5ry4wQCAjQwAgoBBZmo0_cHAgEwAgoBBdvQ4KEDAgEwAgoBBezPi.gFAgEw
```

### Small Cross

Console line:

```
citadel_crosshair_pip_gap 2; citadel_crosshair_pip_gap_static true; citadel_crosshair_pip_height 6; citadel_crosshair_pip_width 2; citadel_crosshair_pip_opacity 1.00; citadel_crosshair_pip_outline_border 1; citadel_crosshair_pip_outline_gap 0; citadel_crosshair_pip_outline_opacity 1.00; citadel_crosshair_dot_size 8; citadel_crosshair_dot_opacity 0.00; citadel_crosshair_dot_outline_border 2; citadel_crosshair_dot_outline_gap 0; citadel_crosshair_dot_outline_opacity 0.00; citadel_crosshair_color_r 255; citadel_crosshair_color_g 255; citadel_crosshair_color_b 255; citadel_crosshair_outline_color_r 0; citadel_crosshair_outline_color_g 0; citadel_crosshair_outline_color_b 0; citadel_crosshair_disable_hero_specific_crosshairs false
```

Share code:

```
DL.AQCUGX1.AQK4NAL8AQIOAQWik5vGAgIFZmFsc2UCDQEFxvj3.gYCBHRydWUCCgEF7Z_qpgYCATICCgEFtMTW8wwCATYCCgEFy6TR6QcCATICCgEF5d2Z0gQCATECCgEF84entgMCATECCgEF9_HUoAUCATACCgEF1sHdvgwCATECCgEFksLJ8AkCATgCCQEE1eWHeQIBMAIKAQWduvr3DwIBMgIKAQXc4KbQDwIBMAIKAQXZsoWpCAIBMAIMAQWcwf2GAQIDMjU1AgwBBYGIgJkHAgMyNTUCDAEFs5ry4wQCAzI1NQIKAQWZqNP3BwIBMAIKAQXb0OChAwIBMAIKAQXsz4voBQIBMA==
```

### Soft Pink

Console line:

```
citadel_crosshair_pip_gap 4; citadel_crosshair_pip_gap_static true; citadel_crosshair_pip_height 8; citadel_crosshair_pip_width 2; citadel_crosshair_pip_opacity 0.80; citadel_crosshair_pip_outline_border 1; citadel_crosshair_pip_outline_gap 0; citadel_crosshair_pip_outline_opacity 0.60; citadel_crosshair_dot_size 2; citadel_crosshair_dot_opacity 0.80; citadel_crosshair_dot_outline_border 1; citadel_crosshair_dot_outline_gap 0; citadel_crosshair_dot_outline_opacity 0.60; citadel_crosshair_color_r 255; citadel_crosshair_color_g 130; citadel_crosshair_color_b 200; citadel_crosshair_outline_color_r 0; citadel_crosshair_outline_color_g 0; citadel_crosshair_outline_color_b 0; citadel_crosshair_disable_hero_specific_crosshairs false
```

Share code:

```
DL.AQCbCpyiAQK4NAKEAgIOAQWik5vGAgIFZmFsc2UCDQEFxvj3.gYCBHRydWUCCgEF7Z_qpgYCATICCgEFtMTW8wwCATgCCgEFy6TR6QcCATQCDAEF5d2Z0gQCAzAuOAIKAQXzh6e2AwIBMQIKAQX38dSgBQIBMAIMAQXWwd2.DAIDMC42AgoBBZLCyfAJAgEyAgsBBNXlh3kCAzAuOAIKAQWduvr3DwIBMQIKAQXc4KbQDwIBMAIMAQXZsoWpCAIDMC42AgwBBZzB_YYBAgMyNTUCDAEFgYiAmQcCAzEzMAIMAQWzmvLjBAIDMjAwAgoBBZmo0_cHAgEwAgoBBdvQ4KEDAgEwAgoBBezPi.gFAgEw
```

### Thick

Console line:

```
citadel_crosshair_pip_gap 6; citadel_crosshair_pip_gap_static true; citadel_crosshair_pip_height 14; citadel_crosshair_pip_width 6; citadel_crosshair_pip_opacity 1.00; citadel_crosshair_pip_outline_border 2; citadel_crosshair_pip_outline_gap 0; citadel_crosshair_pip_outline_opacity 1.00; citadel_crosshair_dot_size 8; citadel_crosshair_dot_opacity 0.00; citadel_crosshair_dot_outline_border 2; citadel_crosshair_dot_outline_gap 0; citadel_crosshair_dot_outline_opacity 0.00; citadel_crosshair_color_r 255; citadel_crosshair_color_g 255; citadel_crosshair_color_b 255; citadel_crosshair_outline_color_r 0; citadel_crosshair_outline_color_g 0; citadel_crosshair_outline_color_b 0; citadel_crosshair_disable_hero_specific_crosshairs false
```

Share code:

```
DL.AQAD7AAmAQK4NAL9AQIOAQWik5vGAgIFZmFsc2UCDQEFxvj3.gYCBHRydWUCCgEF7Z_qpgYCATYCCwEFtMTW8wwCAjE0AgoBBcuk0ekHAgE2AgoBBeXdmdIEAgExAgoBBfOHp7YDAgEyAgoBBffx1KAFAgEwAgoBBdbB3b4MAgExAgoBBZLCyfAJAgE4AgkBBNXlh3kCATACCgEFnbr69w8CATICCgEF3OCm0A8CATACCgEF2bKFqQgCATACDAEFnMH9hgECAzI1NQIMAQWBiICZBwIDMjU1AgwBBbOa8uMEAgMyNTUCCgEFmajT9wcCATACCgEF29DgoQMCATACCgEF7M.L6AUCATA=
```

### Thin

Console line:

```
citadel_crosshair_pip_gap 4; citadel_crosshair_pip_gap_static true; citadel_crosshair_pip_height 12; citadel_crosshair_pip_width 1; citadel_crosshair_pip_opacity 1.00; citadel_crosshair_pip_outline_border 0; citadel_crosshair_pip_outline_gap 0; citadel_crosshair_pip_outline_opacity 0.00; citadel_crosshair_dot_size 8; citadel_crosshair_dot_opacity 0.00; citadel_crosshair_dot_outline_border 2; citadel_crosshair_dot_outline_gap 0; citadel_crosshair_dot_outline_opacity 0.00; citadel_crosshair_color_r 255; citadel_crosshair_color_g 60; citadel_crosshair_color_b 220; citadel_crosshair_outline_color_r 0; citadel_crosshair_outline_color_g 0; citadel_crosshair_outline_color_b 0; citadel_crosshair_disable_hero_specific_crosshairs false
```

Share code:

```
DL.AQBB1tHlAQK4NAL8AQIOAQWik5vGAgIFZmFsc2UCDQEFxvj3.gYCBHRydWUCCgEF7Z_qpgYCATECCwEFtMTW8wwCAjEyAgoBBcuk0ekHAgE0AgoBBeXdmdIEAgExAgoBBfOHp7YDAgEwAgoBBffx1KAFAgEwAgoBBdbB3b4MAgEwAgoBBZLCyfAJAgE4AgkBBNXlh3kCATACCgEFnbr69w8CATICCgEF3OCm0A8CATACCgEF2bKFqQgCATACDAEFnMH9hgECAzI1NQILAQWBiICZBwICNjACDAEFs5ry4wQCAzIyMAIKAQWZqNP3BwIBMAIKAQXb0OChAwIBMAIKAQXsz4voBQIBMA==
```

### Tight Plus

Console line:

```
citadel_crosshair_pip_gap 0; citadel_crosshair_pip_gap_static true; citadel_crosshair_pip_height 8; citadel_crosshair_pip_width 2; citadel_crosshair_pip_opacity 1.00; citadel_crosshair_pip_outline_border 1; citadel_crosshair_pip_outline_gap 0; citadel_crosshair_pip_outline_opacity 1.00; citadel_crosshair_dot_size 8; citadel_crosshair_dot_opacity 0.00; citadel_crosshair_dot_outline_border 2; citadel_crosshair_dot_outline_gap 0; citadel_crosshair_dot_outline_opacity 0.00; citadel_crosshair_color_r 255; citadel_crosshair_color_g 255; citadel_crosshair_color_b 0; citadel_crosshair_outline_color_r 0; citadel_crosshair_outline_color_g 0; citadel_crosshair_outline_color_b 0; citadel_crosshair_disable_hero_specific_crosshairs false
```

Share code:

```
DL.AQC.5HcBAQK4NAL6AQIOAQWik5vGAgIFZmFsc2UCDQEFxvj3.gYCBHRydWUCCgEF7Z_qpgYCATICCgEFtMTW8wwCATgCCgEFy6TR6QcCATACCgEF5d2Z0gQCATECCgEF84entgMCATECCgEF9_HUoAUCATACCgEF1sHdvgwCATECCgEFksLJ8AkCATgCCQEE1eWHeQIBMAIKAQWduvr3DwIBMgIKAQXc4KbQDwIBMAIKAQXZsoWpCAIBMAIMAQWcwf2GAQIDMjU1AgwBBYGIgJkHAgMyNTUCCgEFs5ry4wQCATACCgEFmajT9wcCATACCgEF29DgoQMCATACCgEF7M.L6AUCATA=
```

### Wide Cross

Console line:

```
citadel_crosshair_pip_gap 10; citadel_crosshair_pip_gap_static true; citadel_crosshair_pip_height 16; citadel_crosshair_pip_width 2; citadel_crosshair_pip_opacity 1.00; citadel_crosshair_pip_outline_border 1; citadel_crosshair_pip_outline_gap 0; citadel_crosshair_pip_outline_opacity 1.00; citadel_crosshair_dot_size 8; citadel_crosshair_dot_opacity 0.00; citadel_crosshair_dot_outline_border 2; citadel_crosshair_dot_outline_gap 0; citadel_crosshair_dot_outline_opacity 0.00; citadel_crosshair_color_r 255; citadel_crosshair_color_g 255; citadel_crosshair_color_b 255; citadel_crosshair_outline_color_r 0; citadel_crosshair_outline_color_g 0; citadel_crosshair_outline_color_b 0; citadel_crosshair_disable_hero_specific_crosshairs false
```

Share code:

```
DL.AQDXgR87AQK4NAL.AQIOAQWik5vGAgIFZmFsc2UCDQEFxvj3.gYCBHRydWUCCgEF7Z_qpgYCATICCwEFtMTW8wwCAjE2AgsBBcuk0ekHAgIxMAIKAQXl3ZnSBAIBMQIKAQXzh6e2AwIBMQIKAQX38dSgBQIBMAIKAQXWwd2.DAIBMQIKAQWSwsnwCQIBOAIJAQTV5Yd5AgEwAgoBBZ26.vcPAgEyAgoBBdzgptAPAgEwAgoBBdmyhakIAgEwAgwBBZzB_YYBAgMyNTUCDAEFgYiAmQcCAzI1NQIMAQWzmvLjBAIDMjU1AgoBBZmo0_cHAgEwAgoBBdvQ4KEDAgEwAgoBBezPi.gFAgEw
```

### Wide Gap

Console line:

```
citadel_crosshair_pip_gap 14; citadel_crosshair_pip_gap_static true; citadel_crosshair_pip_height 10; citadel_crosshair_pip_width 2; citadel_crosshair_pip_opacity 1.00; citadel_crosshair_pip_outline_border 1; citadel_crosshair_pip_outline_gap 0; citadel_crosshair_pip_outline_opacity 1.00; citadel_crosshair_dot_size 8; citadel_crosshair_dot_opacity 0.00; citadel_crosshair_dot_outline_border 2; citadel_crosshair_dot_outline_gap 0; citadel_crosshair_dot_outline_opacity 0.00; citadel_crosshair_color_r 255; citadel_crosshair_color_g 190; citadel_crosshair_color_b 0; citadel_crosshair_outline_color_r 0; citadel_crosshair_outline_color_g 0; citadel_crosshair_outline_color_b 0; citadel_crosshair_disable_hero_specific_crosshairs false
```

Share code:

```
DL.AQAUSej.AQK4NAL8AQIOAQWik5vGAgIFZmFsc2UCDQEFxvj3.gYCBHRydWUCCgEF7Z_qpgYCATICCwEFtMTW8wwCAjEwAgsBBcuk0ekHAgIxNAIKAQXl3ZnSBAIBMQIKAQXzh6e2AwIBMQIKAQX38dSgBQIBMAIKAQXWwd2.DAIBMQIKAQWSwsnwCQIBOAIJAQTV5Yd5AgEwAgoBBZ26.vcPAgEyAgoBBdzgptAPAgEwAgoBBdmyhakIAgEwAgwBBZzB_YYBAgMyNTUCDAEFgYiAmQcCAzE5MAIKAQWzmvLjBAIBMAIKAQWZqNP3BwIBMAIKAQXb0OChAwIBMAIKAQXsz4voBQIBMA==
```

## Apply a crosshair by hand

1. Close Deadlock: the game may overwrite `autoexec.cfg` when it exits.
2. Open `game/citadel/cfg/autoexec.cfg` in a text editor, or create it.
3. Paste the console line on a line of its own and save.
4. Start the game. It reads the autoexec when it starts.

To try one first, paste the line into the game's console. The console runs only the first line of a paste, which is why each crosshair is one line.

## Apply a code with Sigil

On Sigil's [Crosshair page](https://sigilmods.app/crosshair), press Import and paste a share code or a console line. Apply writes it into a marked block of `autoexec.cfg` and backs the file up first; Apply to hero settings writes it into the settings the game keeps itself.

## Make your own

The [config builder's crosshair step](https://sigilmods.app/deadlock-config#crosshair) draws your crosshair at true scale in the browser, at 1080p, 1440p or 4K, and gives you its console line. Sigil's editor does the same over a game scene and also makes a share code.

## Questions

### Which Deadlock crosshair is best?

None is ranked here. Paste a few console lines into the console, look at each in a match, and keep the one you can see on every map.

### Does a share code include the hero-specific setting?

No. A code carries the lines, gap, dot, outlines and colours. `disable_hero_specific_crosshairs` is not part of it, so only the console line has the full set.

### Why does my crosshair change back?

The game also keeps a crosshair in its own hero settings, and values saved there by the in-game editor can win over your autoexec. Set the same crosshair there too, or use Apply to hero settings in Sigil.

## Download Sigil

- [Download Sigil for Windows (installer, .exe)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-Setup.exe)
- [Download Sigil for Linux (AppImage, x86_64)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-linux-x86_64.AppImage)

A free, open-source mod manager for Deadlock.

## Related pages

- [Crosshair](https://sigilmods.app/crosshair): Edit at true scale, share and import
- [Config builder](https://sigilmods.app/deadlock-config): FPS configs, crosshair, binds and FOV in your browser
- [Autoexec](https://sigilmods.app/autoexec): autoexec.cfg, commands and launch options

---

Sigil is a fan project and is not affiliated with Valve. Deadlock is a trademark of Valve Corporation. Mods come from GameBanana and belong to their creators.
