# Day 1: Dusty Shed

https://adventofcode.com/2026/day/1

## Part 1

Given a list of IDs (one per line, the puzzle input), identify the **three most common IDs**
and multiply them together.

Example (`input/example1.txt`): the most common IDs are `76`, `57` and `43`
(actual frequencies: 57 → 6, 43 → 5, 76 → 4, 78 → 3, 45 → 2, 55 → 1).
Product: `186276`.

Question: *What do you get if you multiply together the three IDs which appear most often?*

Notes from the text:
- The order in which the text lists the three IDs (76, 57, 43) is not the frequency order:
  the order is unspecified, so the tests ignore it.
- The text does not say what to do with ties for third place or with fewer than 3 distinct IDs:
  no test covers these cases.

## Part 2

Identify the **three least common IDs** in the list and multiply them together.

Example (`input/example1.txt`): the three least common IDs are `45`, `78` and `55`
(frequencies: 55 → 1, 45 → 2, 78 → 3). Product: `193050`.

Question: *What do you get if you multiply together the three IDs which appear least often?*

Notes from the text:
- As in part 1, the text does not say what to do with ties at the boundary or with fewer than 3
  distinct IDs: no test covers these cases.
