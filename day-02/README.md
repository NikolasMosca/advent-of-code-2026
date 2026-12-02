# Day 2: Fulminating Farmland

https://adventofcode.com/2026/day/2

## Part 1

Waypoints repeat forever in a pattern of six colors: red (`r`), orange (`o`), yellow (`y`),
green (`g`), blue (`b`), violet (`v`):

```
roygbvroygbvroygbv...
```

A robot starts at a **red** waypoint. The program (the puzzle input) is a sequence of colors.
For each instruction the robot goes to the **very next** waypoint of that color, travelling a
distance equal to the number of waypoints it moves forward. If it is already on a waypoint of
that color, the next one of the same color is `6` steps ahead.

Example, program `obbvb`: distances 1, 3, 6, 1, 5 → total `16`.

More examples (`input/example*.txt`):

| Program  | Total distance |
| -------- | -------------- |
| `obbvb`  | 16             |
| `roygbv` | 11             |
| `vbgyor` | 30             |
| `vvvvvv` | 35             |

Question: *Starting at a red waypoint, what distance would the program cause the robot to travel?*

Notes from the text:
- The text does not say what an empty program or an invalid character should do:
  no test covers these cases.

## Part 2

The program is too short to take the robot far enough. The Elves cannot add letters, but they can
**rearrange** the existing instructions. Their trick: whenever the robot is about to move, it gets the
remaining instruction that would make it move the **furthest**. For example, from an orange waypoint
the best instruction is `o` (distance 6); if no `o` is left, the next best is `r` (distance 5), and so on.

Example, program `rybryb`, starting on red:
- `r` (6), `r` (6), then no `r` is left: `b` (4), `b` (6), then only `y` remains: `y` (4), `y` (6).
- Rearranged into `rrbbyy`, total distance `32`.

More examples (`input/example5..8.txt`):

| Program              | Total distance |
| -------------------- | -------------- |
| `rybryb`             | 32             |
| `vrvbvg`             | 33 (`rvvvbg`)  |
| `groovyyoyo`         | 55             |
| `roygbvroygbvroygbv` | 103            |

Question: *Using the Elves' trick to rearrange the instructions, starting at a red waypoint, what distance would
the rearranged program cause the robot to travel?*

Notes from the text:
- The distances from a given waypoint to the six colors are all different (1 to 6), so
  "the furthest remaining instruction" is never a tie.
- The text does not say what an empty program or an invalid character should do:
  no test covers these cases.
