# Day 06 — Obscured Airfield

## Part 1

The airfield lighting system is a large, square grid of lights. Each light is connected to the
orthogonally (not diagonally) adjacent lights by wires. The puzzle input is an instruction manual:
each line holds the ID of a light, a dash, and a comma-separated list of the lights it is
connected to. Connections are not directional (`1-2` means the same as `2-1`).

Example:

```
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
```

Unfolded, it becomes:

```
4--9--2
|  |  |
1--6--5
|  |  |
3--8--7
```

Question: what is the ID of the light exactly in the middle of the grid? (Example answer: `6`.)

## Part 2

The grid has been untangled: directly connected lights are all the same distance apart and the
wires form squares. The orientation of the grid is unknown, though. The lighting system fixes it by
placing three lights at specific coordinates:

- the light with ID 1 goes at `47,30`
- the light with ID 2 goes at `29,59`
- the light with ID 3 goes at `56,35`

The grid is flipped and rotated as needed to line those three lights up.

In the example above, if the light with ID 1 is placed at `11,20`, ID 2 at `10,22` and ID 3 at
`12,20`, then the light with ID 7 ends up at `12,22`. (The example uses much smaller coordinates;
the real input uses the three coordinates in the list above.)

Question: once the lighting system is correctly positioned, what are the coordinates of the light
with ID 2026?
