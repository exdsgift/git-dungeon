# Screen files

Every screen but the chart and the scenes of a week of rest is a text file, and you can add your own or
replace the ones that come with git-dungeon. This page lists all that a file can say. To draw your first place, start with
[Add a place](add-a-place.md).

- [Where files go](#where-files-go)
- [How a file is written](#how-a-file-is-written)
- [What every screen says](#what-every-screen-says)
- [Places](#places)
- [Rooms](#rooms)
- [The title](#the-title)
- [Pictures and texts](#pictures-and-texts)
- [Lists](#lists)
- [Foes](#foes)
- [The room of the fight](#the-room-of-the-fight)
- [Slots](#slots)
- [Colours](#colours)
- [Characters](#characters)

## Where files go

In a folder named `dungeon` in your profile repository, by kind:

| File                        | What it is                               | When it shows                                                  |
| --------------------------- | ---------------------------------------- | -------------------------------------------------------------- |
| `dungeon/places/NAME.toml`  | A project seen from above                | When a project has that place                                  |
| `dungeon/rooms/NAME.toml`   | The room of a project                    | Always, for a project with the place of the same name          |
| `dungeon/lists/NAME.toml`   | Your agents or your languages            | When `show` in `dungeon.toml` says `NAME`                      |
| `dungeon/foes/NAME.toml`    | A foe                                    | In its week: foes take turns, in the order of their file names |
| `dungeon/titles/NAME.toml`  | A title                                  | In its game: titles take turns, in the order of their file names |
| `dungeon/fights/NAME.toml`  | A room where foes are fought             | With the foes that name it in `arena`                          |

- A file with the name of a [shipped one](../assets) takes its place.
- A list cannot be called `title`, `project`, `place`, `room`, `chart` or `fight`: those are other
  screens.
- Other files and folders in `dungeon/` are left alone, and so are files whose name begins with a dot.

To look at a file, draw it with an invented profile, in the folder that holds `dungeon`:

```sh
git-dungeon --example --screen rooms/tower --output-dir out
```

`--screen` takes the name of the file: `tower` for a place, `rooms/tower` for a room, `party` for a
list, `bug` for a foe, `title` for the title. If a place has the name of a list, that shows the list:
`places/NAME` is always the place. A room of the fight shows with any of its foes. With more titles, add
`--turn 1` for the second, and so on. A foe drawn so, without `--turn`, is as its file says, and with `--turn 1`,
`--turn 2` and on it comes in some of its [variants](#foes). It always has the aura of the invented
profile's streak.

Places and rooms are plain there, as you drew them. In a game there may be
[weather or an encounter](configuration.md#encounters-and-weather) in them.

A mistake in any file stops the program before it draws. It tells the file, the place and what to do,
for all the mistakes it finds.

## How a file is written

In [TOML](https://toml.io), saved as UTF-8. This is all you need of it:

| You write                          | What it is                                                                 |
| ---------------------------------- | -------------------------------------------------------------------------- |
| `floor = "navy"`                   | A key and its value; words go between quotes                               |
| `seed = 21`, `shine = true`        | Numbers and `true` go without                                              |
| `at = [4, 12]`                     | A list                                                                     |
| `map = """` … `"""`                | A text of many lines                                                       |
| `'\ /'`                            | Single quotes: a `\` in it is just a `\`; between double quotes write `\\` |
| `[things]`                         | A table: the keys below belong to it, up to the next one                   |
| `[[art]]`                          | One block of a kind that can come many times                               |
| `# a note`                         | A note, up to the end of the line; not inside quotes or a map              |

Keys that belong to the whole file go above the first table. In the tables of this page, what follows
a "no" is what you get when you leave the key out.

Positions are a column and a row. The screen has 16 of each, from 0 to 15, and the first and the
last are its frame. A map fills what is inside, so its columns and rows go from 1 to 14, and a cell
of the map has the same numbers on the screen.

Time is counted in moments. One is a tenth of a second.

## What every screen says

A foe is no screen, and [has keys of its own](#foes).

| Key        | Needed                | What it is                                                                                          |
| ---------- | --------------------- | --------------------------------------------------------------------------------------------------- |
| `kind`     | always                | `"place"`, `"room"`, `"title"`, `"list"` or `"fight"`, as the folder says                           |
| `title`    | in places and rooms   | What is written on the frame, with [slots](#slots) such as `{repo.name}`; a long name is shortened |
| `count`    | no                    | The number at the end of the frame: the slot of a number, or a number between quotes                |
| `sign`     | no, `★`               | The character before the count                                                                      |
| `[[art]]`  | no                    | [Pictures](#pictures-and-texts) made of characters                                                  |
| `[[text]]` | no                    | [Texts](#pictures-and-texts)                                                                        |

A count below 100 gets dim zeros in front, if the title leaves room. From a thousand on it is written in
thousands, as in `11k`.

## Places

[Add a place](add-a-place.md) goes through one step by step, and its harbour is a whole file.

| Key        | Needed                 | What it is                                                                                           |
| ---------- | ---------------------- | ---------------------------------------------------------------------------------------------------- |
| `map`      | always                 | 14 rows of 14 letters                                                                                |
| `floor`    | always                 | The colour of the floor                                                                              |
| `trees`    | always                 | One or more colours for the woods; name one twice to see more of it                                  |
| `seed`     | always                 | Any whole number: another one grows another wood, with other stones and cracks                       |
| `wall`     | if the map has a `#`   | Three colours: the top of a wall, its front in the shade, its shadow on the floor                    |
| `[things]` | if the map uses them   | What your own letters stand for                                                                      |

### The letters of a map

| Letter | What it draws                                                                                    |
| ------ | ------------------------------------------------------------------------------------------------ |
| `.`    | Ground: sparse dots and a few stones                                                             |
| `:`    | A path: ground without stones                                                                    |
| `t`    | Wood                                                                                             |
| `~`    | Water: indigo up to two cells from the shore, blue farther out                                   |
| `#`    | Wall                                                                                             |
| `,`    | Floor                                                                                            |
| `D`    | A door                                                                                           |
| `=`    | Planks, for a bridge or a pier                                                                   |
| `>`    | Rock, in a room; black elsewhere                                                                 |
| `!`    | A spot for a skull. There is one for each open issue, in the order of the map, as spots allow    |
| `&`    | A spot for an agent. The first goes to the first of your `agents`, and so on                     |
| `@`    | You                                                                                              |

Capitals are other letters: `d` and `T` are free. A spot nobody takes looks like the ground around it.

Figures and things stand on floor if there is floor above, below or beside them, else on ground.
Shadows, waves and the feet of the figures come by themselves. The feet are in the cell below, so
leave it free, and keep figures off the last row, where the frame hides them.

### Things

Any other letter is a thing of yours, one character that stands in its cell on black. A digit will do,
too, and also a sign, but between quotes: `"+" = { … }`.

```toml part of places/tower.toml
[things]
c = { glyph = "⧇", ink = "gold" }
g = { glyph = "∿", ink = "violet", flicker = ["violet", "indigo", "violet"] }
```

| Key       | Needed | What it is                                                                                      |
| --------- | ------ | ----------------------------------------------------------------------------------------------- |
| `glyph`   | always | One of the [characters](#characters) of the font                                                |
| `ink`     | always | Its [colour](#colours)                                                                          |
| `flicker` | no     | Colours it takes in turn instead, about 8 moments each; things side by side do not change at once |

The flame `⟁` trembles towards gold by itself. With `flicker` it goes through those colours only, 3
moments each.

## Rooms

Without a file of yours, a project has a new room in each game. With one, the projects that have the place
of the same name always have your room. It is written as a place, with these differences:

| Key     | Needed | What it is                                                                                                    |
| ------- | ------ | ------------------------------------------------------------------------------------------------------------- |
| `path`  | always | Two points or more, on the map: the party walks from one to the next, along the row first if they are not in line. 120 steps at most |
| `chest` | always | The cell of the chest. The party stops where the path is nearest to it                                        |
| `trees` | no     | The colours of the woods, if it has any                                                                       |
| `wall`  | never  | A room draws its walls by itself, as double lines                                                             |

- The four columns by three rows at the top left are rock, `>`: the minimap goes there.
- The [floor](configuration.md#how-far-you-have-come) is written below it, on row 4 from column 1: `↓7`, `↓46`,
  and from 100 on the number alone. Leave rock in three cells there to see it; with anything else in the
  cells it needs, also a picture or a text, it is left out.
- `floor` is the colour of the floor in the caves, that is on floors 1 to 10, 41 to 50 and so on. In the other
  [zones](configuration.md#how-far-you-have-come) the rock, the walls, the ground and the floor have the
  colours of the zone. Your things keep theirs, but for one
  with the colour of the ground there, teal, indigo or clay, which turns khaki.
- Leave out `&` and `@`, which are refused: you and the first two agents walk the path.
- Water is indigo in its first row and blue below it.
- The chest opens and shows a star in the cell above, if the project has any. Leave that cell free.
- In some games the party [meets something](configuration.md#encounters-and-weather) there, if there is space:
  cells of ground or floor with nothing in them near the path, for a merchant or a fountain three by three, and
  rock on row 14 for the line that says what it is. Fill that row to have none.
- Where the path ends by the chest nobody leaves. Nothing checks that the path is free of walls: look
  at it.

Save this as `dungeon/rooms/harbour.toml`:

```toml rooms/harbour.toml
kind = "room"
title = "{repo.name}"
count = "{repo.stars}"
floor = "navy"
seed = 12
path = [[1, 7], [14, 7]]
chest = [9, 5]
map = """
>>>>>>>>>>>>>>
>>>>>#######>>
>>>>>#l...!#>>
>>>>>#.....#>>
######.....###
.....,,,,,....
.....,,,,,....
..............
####.!....b###
>>>#..~~~~#>>>
>>>###~~~~#>>>
>>>>>######>>>
>>>>>>>>>>>>>>
>>>>>>>>>>>>>>
"""

[things]
b = { glyph = "⚱", ink = "wood" }
l = { glyph = "⟁", ink = "cream" }
```

## The title

A file in `dungeon/titles`, with `kind = "title"`, is written as a place, too. `title` may be left
out, and `!` must be: it is refused. Each flame `⟁` in `[things]` lights the ground around it in the colour of
`floor`, and where no light reaches there is a dot in every cell. For a sky without dots, give a
letter to nothing:

```toml part of titles/fire.toml
[things]
n = { glyph = " ", ink = "black" }
```

The [shipped one](../assets/titles/fire.toml) is a good start. Call yours `fire.toml` to replace it, or
anything else to have both, one a game.

## Pictures and texts

Any screen can have as many as you like. They go over the map, the figures and the frame: first the
pictures, then the texts, each in the order of the file.

### `[[art]]`

```toml part of fights/altar.toml
[[art]]
at = [1, 4]
glyphs  = ["╱⋰⋱╲", "│◉◉│"]
inks    = ["IIvv", "IggI"]
grounds = ["    ", " nn "]
```

| Key       | Needed               | What it is                                                                                        |
| --------- | -------------------- | ------------------------------------------------------------------------------------------------- |
| `at`      | always               | The column and the row of its top left corner                                                     |
| `glyphs`  | always               | Its rows. A space lets what is under it show                                                      |
| `inks`    | one of these three   | The [letter of a colour](#colours) for each character                                             |
| `ink`     | one of these three   | The name of one colour for all                                                                    |
| `flicker` | one of these three   | Names of colours that all of it takes in turn, 3 moments each                                     |
| `grounds` | no                   | The letter of the colour behind each character; a space is black                                  |
| `beat`    | no                   | When it shows: `[1, 2]` is the first of two beats, `[2, 2]` the second. After the last, the first |
| `every`   | no, 12               | How many moments a beat lasts, 600 at most; only with `beat`                                      |

`inks` and `grounds` have as many rows as `glyphs`, each as long.

In a place the pictures go dark at [night](configuration.md#encounters-and-weather) with all the rest, but for what
is near you. Gold, cream, pink, white, ice, green and violet stay as they are: good for a lit window. No rain, snow or
fog lies on them.

With `beat` a picture moves or changes: one block for each beat, with the same number of beats and the
same `every`. This flame jumps up and down:

```toml part of fights/altar.toml
[[art]]
at = [11, 7]
glyphs = ["⟁"]
flicker = ["wine", "pink"]
every = 10
beat = [1, 2]

[[art]]
at = [11, 6]
glyphs = ["⟁"]
flicker = ["wine", "pink"]
every = 10
beat = [2, 2]
```

A screen starts again after some time, and a beat that begins later is never seen:

| Screen             | Alone, in moments                                | In a game       |
| ------------------ | ------------------------------------------------ | --------------- |
| A place, the title | 96                                               | the first 40    |
| A room             | 2 for each cell of the path, and 20 by the chest | the same        |
| A list             | its `every` for each item                        | one page        |
| A fight            | 70, or up to 96 with its end; 72 when the foe sleeps | the same    |

In a game no screen stays less than 36 moments: a shorter one, such as a page with a single agent, goes on
with its end.

A picture over water needs its colour in `grounds`: see [the letters of a map](#the-letters-of-a-map),
and [rooms](#rooms) for the water in a room.

### `[[text]]`

```toml part of titles/fire.toml
[[text]]
at = [8, 2]
center = true
ink = "cream"
say = "{login}"
shine = true

[[text]]
at = [4, 13]
ink = "gold"
say = "{stars} stars"
zero = "ash"
blink = "stone"
```

| Key      | Needed | What it is                                                                                               |
| -------- | ------ | -------------------------------------------------------------------------------------------------------- |
| `at`     | always | The column and the row where it starts                                                                   |
| `ink`    | always | The name of its colour                                                                                   |
| `say`    | always | The words, with [slots](#slots)                                                                          |
| `center` | no     | With `true`, the column of `at` is its middle                                                            |
| `shine`  | no     | With `true`, a gleam runs over the letters                                                               |
| `blink`  | no     | A colour it takes for 3 moments out of 12, `"black"` to disappear. Rows blink at different times         |
| `zero`   | no     | A colour for when all the numbers its slots give are zero. A flame `⟁` stands still then                 |

A text that starts inside the frame has the columns from 1 to 14, one on the frame all 16. If the data
make it too long, the name in it is shortened and ends in `…`, and what follows the name stays. Words
of your own that do not fit are a mistake.

### What lives by itself

In a picture, a text or a pose, a flame `⟁` trembles towards gold and an eye `◉` closes for 3 moments
out of 48. That holds for what the file writes, not for what comes from a slot.

## Lists

One screen of your agents, or of your four main languages. Each is active in its turn, and the pages
turn with it. Among other screens a list shows one page, and the next page in the next game. Save this
as `dungeon/lists/tongues.toml`:

```toml lists/tongues.toml
kind = "list"
title = "languages"
of = "languages"
per_page = 4
at = [2, 2]
step = [0, 3]

[item]
box = [3, 3]
box_ink = "ash"
box_active = "cream"
text = [
  { at = [1, 1], ink = "{language.ink}", say = "{language.glyph}" },
  { at = [4, 0], ink = "{language.ink}", say = "{language.name}" },
  { at = [4, 1], ink = "cream", say = "{language.percent}%" },
]

[cursor]
at = [-1, 1]
glyph = "►"
ink = "cream"
```

| Where           | Key            | Needed | What it is                                                   |
| --------------- | -------------- | ------ | ------------------------------------------------------------ |
| the whole file  | `of`           | always | `"agents"` or `"languages"`                                  |
|                 | `per_page`     | always | How many go on a page                                        |
|                 | `at`           | always | The corner of the first item, on the screen                  |
|                 | `step`         | always | From one item to the next, in columns and rows               |
|                 | `every`        | no, 12 | How many moments an item stays active, 600 at most           |
| `[item]`        | `box`          | always | Columns and rows of the box around it, two or more of each   |
|                 | `box_ink`      | always | The colour of the box                                        |
|                 | `box_active`   | always | Its colour while the item is active                          |
|                 | `text`         | no     | [Texts](#text) of the item, over its box; `[[item.text]]` blocks are the same |
| `[[item.art]]`  |                | no     | [Pictures](#art) of the item, under its box                  |
| `[cursor]`      | `at`           | always | Where the mark beside the active item goes                   |
|                 | `glyph`, `ink` | always | Its character and its colour                                 |

In `[item]` and `[cursor]`, `at` counts from the corner of the item, and may be below zero as long as
it stays on the screen. The title, the `[[art]]` and the `[[text]]` of the whole screen speak of the
active item: `{language.name}` there is the language the cursor is on.

In a list of agents what is [new](configuration.md#what-is-new-since-the-last-game) shows by itself: a number that
has gone up gleams, and an arrow comes after it if the cell there is free. The `♡` just before `{agent.hearts}` fills, a
text that is only `{agent.glyph}` hops, and the light of the streak starts from a `⟁` on the frame.

Then name the list in `dungeon.toml`:

```toml dungeon.toml
show = ["title", "project", "tongues"]
```

## Foes

Save this as `dungeon/foes/typo.toml`:

```toml foes/typo.toml
name = "Typo"
ink = "green"
every = 6

[[pose]]
glyphs = ['◢█◣', '█?█', '█▄█', '▼ ▼']
inks   = ['GGm', 'GyG', 'GGm', 'm m']

[[pose]]
glyphs = ['◢█◣', '█!█', '█▄█', '▼ ▼']
inks   = ['GGm', 'GyG', 'GGm', 'm m']

[[art]]
at = [4, 8]
glyphs = ["~       ≈"]
ink = "navy"
```

| Key        | Needed      | What it is                                                                                                          |
| ---------- | ----------- | ------------------------------------------------------------------------------------------------------------------- |
| `name`     | always      | Seven letters at most                                                                                               |
| `ink`      | always      | The colour of the name                                                                                              |
| `[[pose]]` | one or more | What it looks like, up to 5 columns by 4 rows: `glyphs`, `inks` or `ink` or `flicker`, and `grounds`, as in [`[[art]]`](#art) |
| `every`    | no, 12      | How many moments a pose lasts, 600 at most, if there are more than one                                              |
| `arena`    | no, `altar` | The name of the [room it is fought in](#the-room-of-the-fight)                                                      |
| `[[art]]`  | no          | What it brings into the room, drawn over it, with `at`, `beat` and `every` of its own                               |

A foe has no `kind`. The last row of a pose goes on row 9, above the altar, and its columns depend on
how wide it is: 7 to 9 for three, 6 to 9 for four, 6 to 10 for five.

A foe comes in variants, and its file has nothing to say about it. In two games out of three, on average, each
colour becomes another one, but for white and the darkest; its name takes the light one; and it has something more:
a crown, horns, wings, a scar, a shadow, a flame, arms or little ones. That takes the row above the pose and a column on each
side, over the `[[art]]` that is there. The [streak](configuration.md#how-a-fight-looks) lights an aura around all of it,
in rows 4 to 9 and columns 5 to 11, over what is dark there; a blow puts it out for a moment.

The program draws the rest of the fight. In a week of rest the foe sleeps in its first pose, and its eyes, `◉`
and `•`, are closed:

| Cells               | What goes there                                                  |
| ------------------- | ---------------------------------------------------------------- |
| Rows 1 to 3         | The seven days and the name; an `[[art]]` of the foe would cover them |
| Rows 11 to 14, columns 2 to 8 | The party, who hops up to row 11 to strike, and a word below it |
| Rows 12 and 13, columns 10 to 13 | The life and the damage                             |
| Rows 6 and 7, from column 8 | The blow and its number, for two moments, over everything; that of the best day is larger, from row 4 to 9 |
| Rows 7 to 10, columns 5 to 11 | The star and the loot, once the foe is beaten |
| Rows 4 to 9         | The end, once the foe is beaten: neither its poses nor its `[[art]]` are there any more |

A day lasts 10 moments and the seven 70; the end takes 26, from the last blow that counts. With `every = 10`, a `beat` changes with each day.

## The room of the fight

A file in `dungeon/fights`, with `kind = "fight"`, holds only what
[every screen](#what-every-screen-says) can say. Its pictures and texts stand behind the foe and all
that the program draws. Leave free the cells of the two boxes at the bottom, rows 12 to 14: the party goes in
columns 2 to 8 and the numbers in 10 to 13, over what is there. Three come with git-dungeon, and the first is a good start:

| Room                                   | Who is fought there                                                                |
| -------------------------------------- | ---------------------------------------------------------------------------------- |
| [`altar`](../assets/fights/altar.toml) | Backlog, Bug, Clash, Depends, Flaky, Leak, Timeout, and any foe that names no room |
| [`crypt`](../assets/fights/crypt.toml) | Legacy, Null, Overdue, Zombie                                                      |
| [`forge`](../assets/fights/forge.toml) | Loop, Relapse, Tangle                                                              |

Call yours as one of them and it takes its place, for all the foes that are fought there. With a
name of its own, as `bridge.toml`, it is one more: write `arena = "bridge"` in the files of the foes that are
fought there, above their first `[[pose]]`. A room that no foe names is a mistake, as nothing would show it.

## Slots

A slot is a name between braces that your data fill. Used where it means nothing, it is a mistake.

| Slot                 | What it gives                                                             | Where            |
| -------------------- | ------------------------------------------------------------------------- | ---------------- |
| `{login}`            | Your username                                                             | every screen     |
| `{level}`            | Your [level](configuration.md#how-far-you-have-come), from 1 up           | every screen     |
| `{streak}`           | The days with contributions since the last 7 empty ones in a row          | every screen     |
| `{floor}`            | 1, and one more for every 7 days with contributions                       | every screen     |
| `{stars}`            | The stars of all your public repositories, without forks                  | every screen     |
| `{year}`             | The year your account was created                                         | every screen     |
| `{repo.name}`        | The project, without its owner                                            | places and rooms |
| `{repo.stars}`       | Its stars                                                                 | places and rooms |
| `{repo.issues}`      | Its open issues                                                           | places and rooms |
| `{repo.language}`    | Its main language, or nothing                                             | places and rooms |
| `{agent.name}`       | The agent                                                                 | lists of agents  |
| `{agent.glyph}`      | Its portrait, one character                                               | lists of agents  |
| `{agent.ink}`        | Its colour                                                                | lists of agents  |
| `{agent.level}`      | Its level, from 1 up: the square root of the pull requests it signed      | lists of agents  |
| `{agent.rank.ink}`   | The colour of its rank: ash, wood from level 5, ice from 10, gold from 15 | lists of agents  |
| `{agent.rank.glyph}` | `★` from level 15, nothing before                                         | lists of agents  |
| `{agent.merged}`     | Your merged pull requests it signed                                       | lists of agents  |
| `{agent.hearts}`     | Its hearts, from 0 to 5: one at 1, 5, 20, 50 and 100 merged pull requests | lists of agents  |
| `{language.name}`    | The language; JavaScript and TypeScript are `JS` and `TS`                 | lists of languages |
| `{language.glyph}`   | Its icon, one character                                                   | lists of languages |
| `{language.ink}`     | Its colour                                                                | lists of languages |
| `{language.percent}` | Its part of your code, from 0 to 100                                      | lists of languages |
| `{page}`, `{pages}`  | The page shown, and how many there are                                    | lists            |

- `{agent.ink}`, `{agent.rank.ink}` and `{language.ink}` go where the name of a colour goes, alone between the quotes:
  `ink`, `blink`, `zero`, `box_ink`, `box_active`.
- `{agent.glyph}`, `{agent.rank.glyph}` and `{language.glyph}` go in a text, not in a `title`.
- A `count` takes one slot that is a number. `{year}` is not one.

## Colours

There are 24. Most keys take the name; `inks` and `grounds` take the letter, one for each character.
Capitals matter: `p` is pine and `P` is pink.

<img src="colours.gif" width="320" alt="The 24 colours, each beside its name, on the screen" />

| Letter | Name  | Letter | Name  | Letter | Name  | Letter | Name   |
| ------ | ----- | ------ | ----- | ------ | ----- | ------ | ------ |
| `k`    | black | `a`    | ash   | `u`    | mauve | `I`    | indigo |
| `p`    | pine  | `t`    | teal  | `w`    | wood  | `b`    | blue   |
| `n`    | navy  | `m`    | moss  | `r`    | wine  | `v`    | violet |
| `o`    | olive | `s`    | stone | `P`    | pink  | `G`    | green  |
| `i`    | ink   | `c`    | clay  | `g`    | gold  | `e`    | ice    |
| `d`    | dusk  | `h`    | khaki | `y`    | cream | `W`    | white  |

The shipped screens keep to the dark ones, and leave most of the screen black. The bright ones are for
what matters: figures, flames, numbers.

## Characters

The font has the letters without accents, the digits and the signs of an English keyboard, but for
the backtick, the vertical bar and the two braces. It also has these:

<img src="font.gif" width="480" alt="The other characters of the font as the screen draws them, in the order of the text below" />

The same ones in the same order, to copy. Your computer may lack some and show a box: copy it all the
same.

```text
 ⚉•♥♦♣♠∙♂♀⬚⭦→←↑↓
█✕∘♡◇⩌⸙…♪♫⸬☝►◄▲▼
⒑⁈⁉≈₲Ŀ◢◣◤◥▀▌

│─▗▖╱╲🭋🭀🭊🬿⌂♖□⩀⟏⟎
║═▝▘⋱⋰🭅🭐🭈🭆🭑🬽†⛨☥⚱

▄▐╳┌┬┐╔╦╗🭽▔🭾⧇⊔⊙⚷
░▒▓├┼┤╠╬╣▏⛶▕★‸◉⊶

▛🮎▜└┴┘╚╩╝🭼▁🭿⛼∿🝙🝚
🮌🮕🮍╓╥╖╒╤╕◲◱◨⚇🕱⫙⌤
▙🮏▟╟╫╢╞╪╡◳◰⬓⛑☠⋒⟁
▤▥˭╙╨╜╘╧╛⊥⊤⊡¨ˆʺ∵
```
