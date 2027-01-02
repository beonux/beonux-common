# Changelog

## [0.0.1] - Unreleased

### Highlights

* **A lock for readers**: an app that opens the file of a stranger reads it in a process that has given up everything else.
* **One look**: buttons, fields, lists and menus that are the same in every Beonux app.
* **Few packages**: the lock and the translations use nothing from outside.

### Changes

- `beonux_look::guide` shows the manual of an app in a window, without a network, and `menu::whole` ends every menu in the same way: guide, window on the app, quit.
- `beonux_look::about::open` shows the name, the version, the licence and the page of an app, the same in every app.
- Words on a button stay in one line where there is room for it. Two words took two lines beside another button.
- A program that is started while the same one ends opens its window. The call went to the old one and was lost. `portal::run`
  takes a function that makes the app, and not the app. The window comes too when the portal of the desktop is silent at that moment.
- A release needs the day of its version in this file, and its tag a commit of the main branch.
- The words of a button and the name of a part take more lines where one has no room, and are never cut. `button::wrap` gives this to a button that an app makes itself.
- Letters follow the text size that a person has chosen for the desktop. Their sizes were in pixels, and GTK keeps those as they are. What is 29 or more stays as large as it is. `style::room` says how much room a window has for these letters.
- A symbol that a desktop lacks, such as the globe of Clock on GNOME, has a second one that it knows. An app of your own asks with
  `beonux_look::symbol::known`.
- `beonux_look::portal::give_back` and `context` let the programs that an app starts use the portals, also when the app goes
  without them.
- An app that starts with `beonux_look::portal::run` opens its window after a second where the portal of the desktop does not answer. GTK alone
  waits for it without an end.
- The accent by day and the quiet text by night are a shade further from their ground, so words reach 7 to 1 under the pointer too.
- The lock and the hand-over work on a Mac. The App Sandbox closes the reading process in, and the lock checks it before a file is read.
- [USER-MANUAL.md](docs/USER-MANUAL.md) shows how to use the crates in an app. Its code also stands in the crates, where the tests run it.
- The example `first_line` is a whole small program: a locked process reads a file for its window.
- A release has its list of parts as CycloneDX too, beside SPDX. Tests hold the text of a release, both lists and the form of the pages.
- [COMPARISON.md](docs/COMPARISON.md) has the steps for people who come from another crate.
- CI checks the form of every page.
- `make crates` takes all three crates by Git into an empty project and builds it. CI runs it.
- A release is described in the layout of the organisation: highlights, changes, checksums.
- `KEYS.asc` has the owner's keys, and `docs/VERIFYING.md` says how to check a commit, a tag and a file with them.
- `docs/DEPENDENCIES.md` gives the reason for each package from elsewhere, and `make dependencies` fails when one has none. A security
  report gets an answer within 14 days.
- A check for functions that are hard to read (`make complexity`). Five are over a limit; they are listed, and may not get
  worse.
- The test of the lock takes at most 64 files. Where a process has no limit of its own it took every file of the computer, and
  other programs failed for a moment.
- The crate, its page and a file beside the drawing say that the licence does not cover the Beonux symbol.
- A limit for how long each part may take, also for the controls, and CI stops at one that is slower.
- Controls: one page says how every button, field, list and menu of Beonux looks and behaves, and which one to take
  (`docs/CONTROLS.md`). `look` has each of them: buttons with words, large round buttons, fields, choices, switches, lines of
  settings, lists, the sidebar and the tabs. The user found that the windows of Beonux were not consistent.
- A choice can fill its place, and a long list of choices scrolls and opens at the chosen one.
- A rule for all windows: none has buttons for closing or for its size.
- A button that is off has a thin whole line. It had a dashed one, which looked like a fault.
- A colour for what takes something away, at 7 to 1 in both themes.
- A symbol always has the colour of the words beside it, also a check mark that a theme draws in green.
- The button that opens the menu of an app draws the Beonux symbol itself. It asked the icons of the desktop for it before, and
  with those of GNOME the foot of GNOME stood there. Found by beonux-terminal.
- The crate says what crates.io shows: its page, its words and its place. Nothing is published yet.
- The lock: a process that reads a file of a stranger gives up all other files, the network and other programs first.
- The lock also refuses what Landlock does not cover: changing rights, owner, times and notes of a file, letters and signals to other programs, shared memory, and every call that is newer than its list.
- The hand-over: finished pictures, pages, sound and other bytes go from the locked process to its window through a shared memory, and the window checks every number.
- Each event names its turn, so a window can drop a picture from before a jump that is still on its way.
- A share of the places for the sound, so that a fast sound never keeps the pictures out.
- Fields: numbers and texts one after another in bytes, such as the list of sounds of a film, and a reader that takes only what lies inside the bytes.
- Pictures can stay in the memory of the graphics card: the locked process hands each buffer of the decoder over once, and then only its number.
- Texts: an app is written in English, and a table of its own gives the French.
- Look: the light and the dark theme, the type, and round buttons with room for a finger, on the page or over a film.
- Look: the Beonux symbol at the top left of a window opens the menu of the app, and so does F10.
- A release on trial, with the source, all crates it needs, a list of parts and checksums, and a page for packagers.
- Look: text that a person marks in a label stands on the accent colour. It was grey on grey.
