# Day 8: Word Pass

https://adventofcode.com/2026/day/8

## Part 1

The password of the mountain pass is generated from a seed and some parameters (the puzzle input).
The seed is a small string of letters. The algorithm extends it into a much longer string in steps.

On each step `N` (starting with `N = 1`), take the `N` letters that start from the `N`-th letter of the
string (counting from 1) and append them to the end of the string **in reverse order**. Step 1 uses just the
first letter, step 2 the 2 letters starting at the 2nd letter, step 3 the 3 letters starting at the 3rd, and so on.

The parameters say which letters of the long string are the password: the letter it starts from
("Password start", counting from 1) and how many letters it has ("Password length").

Example (`input/example1.txt`):

```
Seed: abcde
Password start: 60
Password length: 8
```

The steps build, one after another:

```
step 1:  abcdea
step 2:  abcdeacb
step 3:  abcdeacbedc
step 4:  abcdeacbedccaed
...
step 11: abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc
```

The string is extended only until it contains the whole password. The password starts at the 60th letter and has
8 letters: `dceacbed`.

Question: *Using the seed, password start and password length given to you by the Elves, what is the password?*

Notes from the text:
- Positions are counted from 1, and the string only grows at its end, so the first letters never change:
  the password does not depend on how many extra steps are made.
- The input is three lines in the format of the example: `Seed: ...`, `Password start: ...`, `Password length: ...`.
  The text does not describe the real input layout, so the tests use that format.
- The text does not say what happens when step `N` has fewer than `N` letters available from the `N`-th
  letter (it cannot happen with the 5-letter seed of the example), nor what to do with a password length of 0:
  no test covers these cases.

## Part 2

The pass facility warden says the password does not pass: the Elves forgot a recent change to the
security protocol. You must add `100000000000000` (10^14) to the "Password start" value.

Example (`input/example1.txt`, the same seed and parameters as part 1): the password start that must
actually be used is `100000000000060`. After running the extension algorithm a bit longer, the
8 letters starting with the 100000000000060th letter are `edebcaac`.

Question: *Adding 100000000000000 to the password start, what is the new password?*

Notes from the text:
- The only value given for part 2 is the example: letters 100000000000060 to 100000000000067 of the long
  string are `e d e b c a a c`. The tests check that value and its substrings.
- The 8 letters of the example fix positions 100000000000060..=100000000000067 only. Tests with a different
  start can only check the letters inside that range (the other letters are unknown without a solver).
- The input format is the same as part 1, and the same seed algorithm applies.
