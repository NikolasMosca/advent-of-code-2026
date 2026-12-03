# Day 3: Foggy Forest

https://adventofcode.com/2026/day/3

## Part 1

The puzzle input is a map: a grid where each position is a tree (`#`) or ground (`.`).
Count the number of times four trees occur exactly at the four corners of a **grid-aligned square**.

Examples (`input/example*.txt`):

| Example files | Squares |
| ------------- | ------- |
| 1-4           | 1 each  |
| 5-8           | 2 each  |
| 9             | 5 (four small, one large) |
| 10 (5x5 full) | 30      |

Question: *How many squares does the map contain?*

Notes from the text:
- Squares are grid-aligned, so their sides are parallel to the grid axes; they can be of any size,
  and the same tree can be a corner of several squares.
- The map is not necessarily square (the text does not say so): rectangular maps are tested.
- The text does not say what an empty map should do: no test covers this case.

## Part 2

Same question, but squares may now be **rotated** (any angle). Count every square whose four corners are trees.

Examples (`input/example*.txt`):

| Example files                    | Squares |
| -------------------------------- | ------- |
| 11-14 (rotated maps)             | 1 each  |
| 15, 16                           | 6 each (four small, one medium, one large) |
| 4 (same map as part 1)           | 5       |
| 17 (7x7 full map)                | 196     |

Question: *Allowing for rotated squares, how many squares does the map contain?*

Notes from the text:
- The corners of a square are always on grid positions, but its sides need not be parallel to the axes.
- Axis-aligned squares are still counted, so the part 2 result is never lower than the part 1 result.
- The text does not say what an empty map should do: no test covers this case.
