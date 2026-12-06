# Day 5: Rhythmic Factory

https://adventofcode.com/2026/day/5

## Part 1

A fancy microwave has a screen that initially displays `0` and unusual buttons (the puzzle input). `A` and `B`
are placeholders for numbers:

| Button   | Effect |
| -------- | ------ |
| `[A]`    | Appends `A` to the displayed value (if it was `0`, it is replaced with `A`). `0` + `[3]` = `3`, then `33`. |
| `[*A]`   | Multiplies the value by `A`. `0` stays `0`; `123` with `[*11]` = `1353`. |
| `[/A]`   | Divides the value by `A`, rounded down. `118` with `[/7]` = `16`, then `2`. |
| `[A->B]` | Replaces all instances of `A` in the displayed value with `B`. `101` with `[1->8]` = `808`; `0` with `[0->8]` = `8`. |
| `[oct]`  | Replaces the value with the digits of its octal representation. `123` = `173`, then `255`. |
| `[bksp]` | Removes the rightmost digit (a single digit becomes `0`). `26` = `2`, then `0`, then `0`. |

The Elves want every number reachable with **at most three button presses**, starting from the screen showing `0`.

Example (`input/example1.txt`): buttons `[9] [*9] [/2] [1->9] [oct] [bksp]` reach these 22 numbers, each counted once:
`0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891, 999`, whose sum is `4268`.

Question: *What is the sum of every number reachable in at most three button presses?*

Notes from the text:
- `0` (no button pressed) counts as reachable, and each distinct number is counted once.
- The example input is a single line with the buttons separated by spaces; the text does not say how the real
  input is laid out, so the tests only use that format.
- The text does not say what `[/0]`, multi-digit `A` / `B` in `[A->B]`, or a replacement that creates a leading
  zero should do: no test covers these cases.

## Part 2

The Elves want every number they can make with the same buttons using **any number of button presses**.

The screen can display **at most four digits**. As a safety feature, if a button would make the displayed value exceed
four digits, that button **does nothing** and the value stays as it was. For example, with `4096` on the screen,
`[*2]` gives `8192`; with `8192`, `[*2]` has no effect.

Example (`input/example1.txt`, the same buttons as part 1): the sum of every distinct reachable number is `35332647`.

Question: *What is the sum of every number reachable in any number of button presses?*

Notes from the text:
- As in part 1, `0` (no button pressed) counts as reachable and each distinct number is counted once.
- The four-digit limit applies to every button, including `[A]`, `[A->B]` and `[*A]`.
- The text does not say what `[/0]` or a replacement that creates a leading zero should do:
  no test covers these cases.
