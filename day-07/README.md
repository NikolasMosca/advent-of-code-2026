# Day 7: Lava Flows

https://adventofcode.com/2026/day/7

## Part 1

The emergency backup shovel is buried near the volcano. Its location is described by a list of
instructions (the puzzle input), full of extra unrelated instructions. Each location is named by a
unique sequence of capital letters. Three kinds of instruction:

- `X is at 123,456`: location X is at coordinates `123,456`.
- `Y is -2,+8 from X`: start at X and go `-2,+8` from there (X at `123,456` gives Y at `121,464`).
- `Z is between X and Y`: Z is exactly halfway between X and Y (X at `123,456` and Y at `121,464`
  give Z at `122,460`).

Example (`input/example1.txt`):

```
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
```

Resolving it: B = `10623,13546`, D = `10501,13717`, C = `10410,13777`,
SHOVEL = `10185,13797`. (`G` and `H` are unrelated and never resolved.)

Question: *What are the coordinates of the SHOVEL?*

Notes from the text:
- The instructions are in arbitrary order: a location can be used before it is defined.
- Unrelated instructions may be impossible to resolve (such as `G`, which depends on the unknown `H`);
  they must not prevent finding the SHOVEL.
- The answer is written like the coordinates in the text: `x,y`.
- The text does not say what to do when a midpoint is not on integer coordinates: no test covers this case.

## Part 2

The Elves found the shovel under a pile of rocks, but they don't know where the barrel of quantum
uncertainty was buried. One Elf remembers one important detail: it was buried under a giant `X`.

Question: *Checking the location instructions again, what are the coordinates of the `X`?*

Notes from the text:
- The `X` is a location named `X` in the same instructions as part 1. The text gives no new example.
- The rules for resolving locations are the same as in part 1: the instructions come in any order,
  and unrelated instructions may be impossible to resolve.
- The answer is written like the coordinates in the text: `x,y`.
- Location names are sequences of capital letters, so names that merely contain an `X` (such as `XY`)
  are different locations.
