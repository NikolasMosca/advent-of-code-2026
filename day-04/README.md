# Day 4: Perilous Pier

https://adventofcode.com/2026/day/4

## Part 1

Each line of the puzzle input is a damaged barcode: an ordered list of colors red (`r`), orange (`o`),
yellow (`y`), green (`g`), blue (`b`) and violet (`v`), where an unreadable color is written as `?`.

A barcode printer reprints a barcode from a list of **instructions** (one color each). Once "print" is
pushed, it **repeats that list** until the barcode has the desired length (the tail is cut off).
It charges per instruction, so for each barcode we want the **fewest instructions** whose repetition matches
every readable color. A `?` can be printed as any color.

Examples (`input/example*.txt`):

| Barcode      | Fewest instructions | Example instructions |
| ------------ | ------------------- | -------------------- |
| `rgbrgbrgbr` | 3                   | `rgb`                |
| `?rv`        | 2                   | `vr`                 |
| `o??v???y`   | 5                   | `ovyvo`              |
| `??bg?v??`   | 4                   | `bvbg`               |
| `??b?????`   | 1                   | `b`                  |
| `???`        | 1                   | `r`                  |

`input/example1.txt` has all six barcodes: total `16` (3 + 2 + 5 + 4 + 1 + 1).
`input/example2.txt` ... `example7.txt` have one barcode each.

Question: *What is the total number of instructions required to reprint every barcode in the list?*

Notes from the text:
- The instructions may be at most as many as the barcode length (repeating nothing).
- The text does not say what an empty line or a character other than the six colors and `?` should do:
  no test covers these cases.

## Part 2

The document is **one single barcode**, not a list: the newlines are noise. Remove every newline to get the actual
(very long) barcode, then find the fewest instructions whose repetition produces it, exactly as in part 1.

Example (`input/example8.txt`, 14 lines) becomes the 70-character barcode in `input/example9.txt`:

```
rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r
```

The minimum is `16` instructions, such as `rrovbrgogryybvro`.

Question: *What is the fewest number of instructions required to reprint the single giant barcode?*

Notes from the text:
- `input/example9.txt` holds the already-joined barcode: part 2 gives `16` on both example files.
- The text does not say what blank lines or characters other than the six colors and `?` should do:
  no test covers these cases.
