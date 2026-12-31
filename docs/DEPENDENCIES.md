<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Dependencies

What this repository takes from elsewhere, and why. `make dependencies` fails when a package has no reason here, when a reason is left over, and when a lock file names more packages than [dependency-baseline.txt](../dependency-baseline.txt) allows.

## In the program

| Package | Why it is there |
| :--- | :--- |
| `gtk4` | Draws the window, its lists, buttons and texts. It is the binding for the GTK library that the system has; every Beonux app uses it. |

## Not in the program

| Package | Why it is there |
| :--- | :--- |
| `field-offset` | Never built. GTK's macros take it, and before 0.3.6 it brought a package with a known fault; this line keeps the older one away. |
| `libfuzzer-sys` | Only for `fuzz/`, never in the program: it feeds the readers made-up input. |

## From the system

Libraries that the distribution installs and keeps up to date. The names are those of Ubuntu and Debian, for building.

| Library | Package |
| :--- | :--- |
| GTK 4 | `libgtk-4-dev` |

## Something new

A new package needs the maintainer's yes by name, before it is added. The questions are: does the standard library do it, does a package that is already here do it, and how much would it take to write it here?
