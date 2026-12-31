# Add a place

A place is how a project looks from above: a tower on an island, a ruin in the woods. Each one is a
text file with a map drawn in letters. You need no programming to make one, only a text editor and a
quarter of an hour.

This guide goes from an empty map to this harbour:

<p align="center">
  <img src="harbour.gif" width="320" alt="A house with a chest and a skull in it, two agents and you on the shore, a pier, and a boat on the water" />
</p>

## Before you start

1. Download the program from the [releases page](https://github.com/exdsgift/git-dungeon/releases)
   and unpack it in a place of its own, such as your downloads. The end of the name tells the system:

   | System                 | Archive                              |
   | ---------------------- | ------------------------------------ |
   | Windows                | `x86_64-pc-windows-msvc.zip`         |
   | Mac with an Apple chip | `aarch64-apple-darwin.tar.gz`        |
   | Mac with an Intel chip | `x86_64-apple-darwin.tar.gz`         |
   | Linux                  | `x86_64-unknown-linux-musl.tar.gz`   |

2. Make an empty folder to work in; if you use git, your copy of your profile repository will do, too.
   From what you unpacked, copy only `git-dungeon` into it, or `git-dungeon.exe` on Windows. Leave the
   other files there: one is a `README.md`, and would replace yours.
3. In the folder you work in, make one named `dungeon`, and in that one another named `places`.
4. Open a terminal in the folder you work in, not in `dungeon`:
   - on Windows, open the folder, click the address bar at the top of the window, type `powershell`
     and press Enter;
   - on a Mac, open Terminal, type `cd` and a space, drag the folder into the window and press Return.

Where this guide writes `git-dungeon`, write `./git-dungeon`.

macOS may refuse to open a program from the web the first time. If it does, allow it in System
Settings, under Privacy & Security.

## 1. Start from an empty map

With a plain text editor, make a file named `harbour.toml` in `dungeon/places` and copy this into it.
The name of the file is the name of the place: if you choose another, write it in the commands, too.

```toml places/harbour.toml
kind = "place"
title = "{repo.name}"
count = "{repo.stars}"
wall = ["mauve", "dusk", "ash"]
floor = "dusk"
trees = ["moss", "pine", "olive", "ink", "moss"]
seed = 21
map = """
..............
..............
..............
..............
..............
..............
.......@......
..............
..............
..............
..............
..............
..............
..............
"""
```

Each line gives a name to something: `floor` is a colour, `map` is all that stands between the two
`"""`. Words go between quotes. `{repo.name}` and `{repo.stars}` are filled in with the name and the
stars of the project that gets the place, so leave them as they are.

## 2. Look at it

```sh
git-dungeon --example --screen harbour --output-dir out
```

This draws your place with an invented profile and reads nothing from GitHub. Open `out/dungeon.gif`
in a browser: you should see a dark ground with small dots, and yourself, green, in the middle. The
name at the top is that of an invented project. There is never any weather here; in a game there
[may be](configuration.md#encounters-and-weather).

From now on, each time you change the file, run the same command and reload the picture. The program
says that it left `dungeon.json` as it was: that is as it should be.

## 3. Draw the map

The map is 14 rows of 14 letters, always. Type over the dots, so that a row keeps its length:

| Letter  | What it draws                              | Letter | What it draws                                   |
| ------- | ------------------------------------------ | ------ | ----------------------------------------------- |
| `.`     | Ground                                     | `@`    | You                                             |
| `:`     | A path                                     | `&`    | A spot for one of your agents                   |
| `t`     | Wood                                       | `!`    | A spot for a skull, one for each open issue     |
| `~`     | Water                                      | `D`    | A door                                          |
| `#`     | Wall                                       | `=`    | Planks, for a bridge or a pier                  |
| `,`     | Floor, inside the walls                    |        |                                                 |

The harbour has woods at the top, a house, the shore and a pier. Put this in place of the old map,
and look at it again:

```toml part of places/tower.toml
map = """
tttttttttttttt
tt.....ttttttt
t.#####..tt.tt
t.#,!,#......t
..#,,,#.&..!..
..##D##.......
....:...@..&..
....::::::....
~~~~~~~~=~~~~~
~~~~~~~~=~~~~~
~~~~~~~===~~~~
~~~~~~~~~~~~~~
~~~~~~~~~~~~~~
~~~~~~~~~~~~~~
"""
```

You draw no shadows, waves or feet: they come by themselves. A few things make a map read well:

- Leave most of it dark. Ground and wood are the rest for the eye.
- Put one `@`, two `&` and two or more `!`.
- Below each of them leave a cell of ground or floor, for the feet, and one between them. Keep them off
  the last row.

There are as many skulls as the project has open issues. The harbour goes to an invented project with
14, so there is one on each `!`. A place with another name may go to a project with fewer, and some of
its `!` stay empty. To see them all, write this in a file named `try.toml`, next to the program, with
the name of your place instead of `harbour`:

```toml try.toml
[places]
"octo-hero/the-incredibly-patient-scheduler" = "harbour"
```

Then add the file to the command:

```sh
git-dungeon --example --screen harbour --config try.toml --output-dir out
```

## 4. Add things of your own

Any letter that is not in the table can be a thing: a barrel, a chest, a lamp. Put the letter on the
map, then say below the map what it is. This is the finished harbour:

```toml places/harbour.toml
kind = "place"
title = "{repo.name}"
count = "{repo.stars}"
wall = ["mauve", "dusk", "ash"]   # the top, the front, the shadow on the floor
floor = "dusk"
trees = ["moss", "pine", "olive", "ink", "moss"]   # a colour named twice shows more
seed = 21                         # another number grows another wood
map = """
tttttttttttttt
tt.....ttttttt
t.#####..tt.tt
t.#,!,#......t
..#,,c#.&..!..
..##D##.......
....:...@..&..
.b..::::::l...
~~~~~~~~=~~~~~
~~~~~~~~=~~~~~
~~~~~~~===~~~~
~~~~~~~~~~~~~~
~~~~~~~~~~~~~~
~~~~~~~~~~~~~~
"""

[things]
b = { glyph = "⚱", ink = "wood" }
c = { glyph = "⧇", ink = "gold" }
l = { glyph = "⟁", ink = "cream" }

[[art]]
at = [3, 12]
glyphs = ["◢", "▀"]
inks = ["W", "w"]
grounds = ["b", "b"]
```

Under `[things]`, each letter gets a character and a colour:

- `glyph` is one of the [characters of the font](screen-files.md#characters), to copy from there. The
  flame `⟁` flickers by itself.
- `ink` is one of the 24 colours, by name:

<p align="center">
  <img src="colours.gif" width="320" alt="The 24 colours, each beside its name: black, pine, navy, olive, ink, dusk, ash, teal, moss, stone, clay, khaki, mauve, wood, wine, pink, gold, cream, indigo, blue, violet, green, ice, white" />
</p>

Things stand on the ground, on black. The boat is on the water, so it is an `[[art]]`, a small picture
laid over the map. It is optional:

- `at` is the column and the row of its top left character, counted from 1 on the map;
- `glyphs` are its rows, here a sail over a hull;
- `inks` are the colours of the characters, and `grounds` those behind them, by
  [their letters](screen-files.md#colours). Water is indigo, `I`, up to two cells from the shore, and
  blue, `b`, farther out.

## 5. Change the colours

`wall`, `floor` and `trees` take the same names. The dark ones, in the left column of the picture, suit
floors and woods; keep the bright ones for what should be seen first. Try some numbers in `seed`, too,
until you like the wood.

## 6. Put it on your profile

Add `dungeon/places/harbour.toml` to your profile repository, on its main branch. On github.com, choose
Add file, Create new file, type that whole path as the name, paste the text and press Commit changes.
With git, commit that file alone and push: the program, `try.toml` and the folder `out` stay on your
computer. The workflow runs, and the harbour joins the places that projects can get.

A project keeps the place it has, so only a new one may get the harbour by itself. To give it to a
project now, name both in `dungeon.toml`, a file in the root of the repository, with your project
instead of the invented one:

```toml dungeon.toml
[places]
"octo-hero/lantern" = "harbour"
```

Each run draws a new game with the next two projects, so the harbour shows when the turn of its project
comes. To see it at every run, and nothing else, write `show = ["places/harbour"]` in the same file,
above `[places]`.

Each project also has a room, a new one in each game. For the harbour to have always the same, you can
[draw it](screen-files.md#rooms) too, in `dungeon/rooms/harbour.toml`.

## When something is wrong

The program draws nothing until the file is right, and says what to fix, as in:

```text
git-dungeon: dungeon/places/harbour.toml, map row 5: 13 letters, it needs 14
```

| It says                                                                 | What to do                                                                                       |
| ----------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| `map row 5: 13 letters, it needs 14`                                    | Count the fifth row of the map, from the top: a letter is missing                                |
| `map: 13 rows, it needs 14`                                             | A whole row is missing, or there is one too many                                                 |
| `"x" is no map letter and [things] does not define it`                  | Add `x = { … }` under `[things]`, or correct the letter                                          |
| `"t" is a letter of every map; choose another`                          | Give your thing a letter that is not in the table. Capitals are other letters: `T` is free       |
| `"grey" is no colour; use one of …`                                     | Take a name from the 24                                                                          |
| `the font has no "é"`                                                   | Use one of the [characters of the font](screen-files.md#characters); accents and emoji are not there |
| `floor: write a word in quotes, as "dusk"; numbers, true and false go without` | As it says, with straight quotes: curly ones, `“dusk”`, do not count                              |
| `seed: it is below [things]; move it above the first table`             | Move the line up, with `floor` and the others, before the map                                    |
| `write [[art]] with double brackets, one block an art`                  | As it says                                                                                       |
| `no screen is called "harbour"`                                         | Run the command in the folder that holds `dungeon`. The file goes in `dungeon/places` and ends in `.toml`; Windows may have added a `.txt` that it hides |

If a thing on the water has a black square around it, draw it as an `[[art]]`, as the boat, with the
colour of the water in `grounds`: `I` near the shore, `b` farther out.

All that a file can say, for places and for the other screens, is in [Screen files](screen-files.md).
