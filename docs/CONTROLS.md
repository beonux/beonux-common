<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Controls

How every button, field, list and menu of Beonux looks and behaves, and which one to take.
A person who has learned one Beonux window knows them all. That is the whole purpose of this page.

The code is in [`look/`](../look): an app takes the control from there and does not draw its own.
A window that is not written in Rust follows the same numbers.

## Eleven rules

1. **One main button.** A page or a question has one button with the accent at the most: what most people do next. It is never the one that takes something away.
2. **Chosen means accent.** What is chosen or on has the accent as its ground, in a sidebar, in tabs, in a list and in a switch. Nothing else has it, apart from the main button.
3. **One height.** A control is 34 high to see, and at least 44 by 44 to touch. Buttons that belong together have the same size: the colour says which one matters, and never the size.
4. **Words or a symbol.** Words stand in a button with corners of 8. One symbol stands in a circle. For one task the two do not stand beside each other.
5. **Off looks off.** A control that cannot be used loses its ground and keeps a thin line and quiet words. It does not move, it does not fade away, and it has no dashed line.
6. **A setting is a line.** Its name is at the left, and what changes it is at the right edge.
7. **One symbol, one meaning.** The same symbol means the same in every app, and it comes from beonux-icons. It has the colour of the words beside it. A symbol without words has a name that shows under the pointer and that a screen reader says.
8. **A press shows at once.** Every control looks different while it is pressed.
9. **Return and Escape.** Return does the main thing and Escape leaves. The main button is the last one in its row.
10. **Waiting has a place.** A control that takes a while says so where it stands. It keeps its width, and nothing beside it jumps.
11. **Large letters fit.** A person can make letters half as large again. Nothing is cut then: the words of a button take more lines, and a row that is too long becomes two. Try each page so in its narrowest window.
12. **No window buttons.** A window of Beonux draws no buttons for closing or for its size, and nobody draws them for it. Each window has one small handle at the middle of its top edge, and it offers what a person can do with the window in plain words: see [Windows](#windows). The middle of the top edge stays free.

## Which one

| A person wants to | Take | Not |
| --- | --- | --- |
| do something | a button with words | a symbol that needs an explanation |
| do something that everybody knows by its symbol: play, add, close | a round button | the same thing as words beside it |
| do the one or two things that a page is there for | large round buttons, both of one size | one large and one small |
| turn something on or off | a switch in a line | a button that changes its words |
| choose one of two to five short things, seen all the time | toggles side by side | a list that hides them |
| choose one of more, or of a setting | a choice | a field to type into |
| choose a time or a length | wheels | a field that expects a certain spelling |
| type a name or find something | a field | a field that looks like a button |
| go to another part of the app | the sidebar, or tabs in a narrow window | a menu |
| find what is used now and then | the menu behind the b | a full bar |

## Measures

| Control | To see | To touch | Corners | Ground | Line | Words |
| --- | --- | --- | --- | --- | --- | --- |
| Button with words | 34 high | 44 high | 8 | raised | 1, edge | 13, weight 500 |
| Main button | 34 high | 44 high | 8 | accent | none | 13, weight 600 |
| Button that takes away | 34 high | 44 high | 8 | raised | 1, edge | 13, weight 500, danger |
| Round button in a bar | the symbol, 21 | 44 by 44 | circle | none | none | none |
| Round button on a page | 34 | 44 by 44 | circle | raised, or accent | 1, edge | none |
| Large round button | 89 | 89 | circle | raised, or accent | 1, edge | 18, or a symbol of 29 |
| Play, on a page that only plays | 55 | 55 | circle | accent | none | a symbol of 21 |
| Field | 34 high | 44 high | 8 | raised | 1, edge | 13 |
| Choice | 34 high | 44 high | 8 | raised | 1, edge | 13, weight 500 |
| Switch | 42 by 26 | 68 by 52 | round ends | raised, or accent | 1, edge | none |
| Line of a menu or a choice | 44 high | 44 high | 8 | none, or accent | none | 13 |
| Line of settings | 44 high or more | its control | 13, the card | card | 1 between two, rim | 13 |
| Row of a list | 44 high or more | its control | none | none | 1 below, rim | 13 |
| Way in the sidebar | 34 high | 44 high | 8 | none, or accent | none | 13, weight 500 |
| Tab | 55 high | 55 high | 29 | none, or accent | none | 11, weight 600 |

On a web page a control is 44 high to see, too: no window around it gives the finger room.

The distances are steps of the golden ratio: 1, 2, 3, 5, 8, 13, 21, 34, 55 and 89. The names of the
colours are those of [`look/src/colours.rs`](../look/src/colours.rs), where a test holds words at 7 to 1
and the edge of a control at 3 to 1, in light and in dark.

## Distances

| Between | Distance |
| --- | --- |
| Two buttons side by side | 8 |
| A name and the control below it | 8 |
| A symbol and its word | 8 |
| The edge of a control or a card and what is inside | 13 |
| Two groups on a page, two cards, two rows of a form | 21 |
| The page and the edge of its window | 21 in a narrow window, 34 in a wide one with no sidebar |

Lines of settings and rows of a list have no distance between them: a thin line does it, and each keeps 5 above and
below its control. The distance is measured between what a person sees, not between the larger parts that a finger hits.

## Each state

| State | What changes |
| --- | --- |
| The pointer is over it | the line grows from 1 to 2; a control without a ground gets one |
| Pressed | the ground becomes darker or lighter, and the line has the accent |
| Chosen or on | the accent is the ground, and the words have the colour made for it |
| Reached with the keyboard | a line of 2 in the colour of the text |
| Off | no ground, a line of 1 in the colour of a divider, quiet words |
| Not understood (a field) | a line of 3 in the colour of danger, until the next letter |
| Waiting | the same place and the same width, with a word or a turning sign inside |

No state is told by a colour alone: a line, a ground or a word changes with it.

## Buttons

- Words begin with what the button does: "Save", "Remove", "Add a city". Not "OK" for something that can be named.
- The order in a row is: what takes away, then a space, then what leaves, then the main one at the end.
- "Remove" is never the main one, and Return never does it. When it cannot be undone, the app asks once, or better, it offers "Undo".
- A round button has no ground in a bar, because the bar holds it. Alone on a page it has one, so that everybody sees a button.

## Fields

- A field says inside what belongs there, with an example: "Name", "Find a city".
- Its width fits what people type. A field for two digits is not as wide as the window.
- A field that finds something begins with the magnifying glass, and it is in the bar.
- Nothing is refused while somebody types. After Return, the field shows its line, the words stay, and nothing is lost.
- No field has the keyboard when a window opens, unless typing is what the window is for. On a tablet it would open the keys over half of the page.

## Choices

- The button shows what is chosen now, and a small arrow says that there is more.
- The list opens at the button and shows the chosen one with the accent.
- One is always chosen. "None" is a choice with that name.
- A list with more than nine lines scrolls, and it opens at the chosen one.
- A choice works at once. There is no button to confirm it.

## Switches

- A switch works at once and stands at the right edge of its line.
- The name says what happens when it is on, in the same words in both positions.
- It is not for something that a person does once. That is a button.

## Lines and lists

- Settings that belong together share a card. Things that a person made, such as alarms or songs, are rows on the page, without a card around each.
- A part of a page has a heading above it, as a screen reader needs one too.
- The control of a row ends at the same edge in every row.
- Nothing hides behind a swipe or the right button only: what they do is also a button or a line of a menu.

## Windows

A person does not have to know a key or a gesture to move, hide or close a window.

- The handle is a bar of 55 by 5 at the middle of the top edge, and it is in sight all the time, not only when the pointer comes near. Only a window that fills the screen, one narrower than 144, and the view of all windows have none. It has the colour of an edge, and the accent when the pointer is over it. It hears a press in 144 by 21, and a finger in 144 by 44.
- Point at it, or tap it, and it opens to a row of words: "Width", "Keep in view", "Hide", "Close". Each one shows its key, so that a person can learn it there. Escape, a press beside it or typing in the window closes the row.
- "Width" goes through half, 0.618 and all of the screen. "Keep in view" holds the window in its place while the others scroll, and then the word is "Let it scroll". A window that floats has "Put back" in their place. "Hide" puts it away: its symbol in the dock brings it back.
- Drag the handle to move the window.
- "Close" comes last. An app with something unsaved may ask before it goes.
- The first window that a new person opens shows the row by itself, once.
- The same four can be reached with Super + Alt and F, P, Y or W, and "Close" is also in the menu of the b.
- An app has nothing to do for it but one thing: it leaves 36 free at the middle of its top edge.

## Ways through an app

- A wide window has them in a sidebar at the left, and a narrow one has tabs at its lower edge, near the thumb. Both have the same symbols, names and order.
- A sidebar can show a number at the right of a name.
- The bar at the top has the b at its left, then the title, and at most three things to do at its right.

## In code

| Control | Rust | CSS class |
| --- | --- | --- |
| Button with words | `button::words(text, Weight::Plain)`, `Main`, `Danger` | `plain`, `main`, `danger` |
| Round button | `button::round(symbol, name)`, then `ground`, `enlarge` | `round`, `solid`, `accent`, `large` |
| Toggle | `button::toggle(symbol, name)` | `round` |
| Field | `field::field(hint, name)`, `search`, `refuse` | `field`, `wrong` |
| Choice | `choice::Choice::new(name, names, chosen, heard)`, then `widen` to fill its place | `choice` |
| Switch | `gtk::Switch` | none |
| Lines | `row::sheet()`, `row::line(name, control)` | `sheet`, `line` |
| Lists | `row::part(name)` | `part`, `row` |
| Sidebar and tabs | `way::side(symbol, name)`, `way::tab(symbol, name)` | `side`, `way`, `tabs`, `tab` |
| Menu of the app | `menu::of(name, lines)` | `lines` |
| Menu with the same end in every app | `menu::whole(name, lines, end)` | `lines` |
| User guide, from that menu | `guide::open(window, title, text)` | `guide` |
| Window on the app, from that menu | `about::open(window, words)` | `tells` |

`GSK_RENDERER=cairo cargo run -p beonux-look --example pictures -- FOLDER` draws every control in light and in dark.

## Checked by a program

- Every control has room for a finger, and nothing moves when it is chosen or off: `look/tests/window.rs`.
- Every size is a step of the golden ratio, and every pair of colours reaches its contrast: the tests of `look/src`.
- GTK understands every rule of the sheet in both themes.

A person has to look at the rest: that a page has one main button, and that a symbol means the same everywhere.
