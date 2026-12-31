# Configuration

Without a file of yours everything is automatic. To change something, put a file named `dungeon.toml` in
the root of your profile repository, beside `README.md`, with only the lines you need. The workflow runs
when that file changes on the main branch.

- [dungeon.toml](#dungeontoml)
- [The script of a game](#the-script-of-a-game)
- [More pictures](#more-pictures)
- [Which agents](#which-agents)
- [How a project gets its place](#how-a-project-gets-its-place)
- [Encounters and weather](#encounters-and-weather)
- [What is new since the last game](#what-is-new-since-the-last-game)
- [In the workflow](#in-the-workflow)
- [The picture elsewhere](#the-picture-elsewhere)
- [On the command line](#on-the-command-line)
- [What is read](#what-is-read)
- [When something is wrong](#when-something-is-wrong)

## dungeon.toml

This one has every key. `octo-hero/lantern` stands for a project of yours:

```toml dungeon.toml
show = ["title", "party", "project", "fight", "project", "spells", "chart"]
projects = ["octo-hero/lantern", "auto"]
agents = "auto, codex, cursor"
hero = { glyph = "⚇", ink = "green" }
skip_languages = ["Jupyter Notebook", "HTML"]

[places]
"octo-hero/lantern" = "tower"

[languages]
Zig = { glyph = "⟁", ink = "gold" }
"C#" = { glyph = "♣", ink = "violet" }

[[picture]]
file = "dungeon.gif"

[[picture]]
file = "dungeon-2.gif"
show = ["chart"]
```

| Key              | Without it                                           | What it says                                                                                                                                 |
| ---------------- | ---------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| `show`           | as above                                             | The [script of a game](#the-script-of-a-game)                                                                                                |
| `projects`       | `["auto"]`                                           | Up to six public projects, as `owner/name`, also of others. `"auto"` fills what is left with those you committed to most in the last 90 days |
| `agents`         | `"auto"`                                             | Your party, separated by commas; see [Which agents](#which-agents)                                                                           |
| `hero`           | `⚇` in green                                         | You: one of the [characters](screen-files.md#characters) and one of the [colours](screen-files.md#colours)                                   |
| `skip_languages` | `["Jupyter Notebook", "HTML"]`                       | Languages that do not count. Your list takes the place of this one; `[]` counts them all                                                     |
| `[places]`       | [the program chooses](#how-a-project-gets-its-place) | The place of a project                                                                                                                       |
| `[languages]`    | an icon for the common ones, a cross for the rest    | The icon of a language: a character and a colour                                                                                             |
| `[[picture]]`    | one, `dungeon.gif`                                   | A picture, once for each; see [More pictures](#more-pictures)                                                                                |

What follows `[places]`, `[languages]` or `[[picture]]` belongs to it, so keep the other keys above them. A
name with spaces or signs, such as `"C#"`, goes between quotes.

## The script of a game

`show` lists the screens of a game, in their order:

| Name             | What it shows                                                                                       |
| ---------------- | --------------------------------------------------------------------------------------------------- |
| `title`          | You and your first three agents by the fire                                                         |
| `party`          | Three of your agents, with their level, their hearts and the pull requests merged; the next three in the next game. On top, your [level](#how-far-you-have-come), `Lv`, and the torch of your streak |
| `project`        | Your next project: its place from above, then its room. A skull is an open issue, as far as there is room for them. The small map in the corner of the room tells which project it is, and the number below it the [floor](#how-far-you-have-come) |
| `place`, `room`  | Your next project, only from above or only in its room                                              |
| `fight`          | Your last seven whole days against the foe of the week; in a week of rest, one of six quiet scenes instead, the next one in the next game |
| `spells`         | Your four languages                                                                                 |
| `chart`          | Your last eight weeks on a map. On the left, for the last seven whole days: how many you were active, and the pull requests merged. Below, the open issues of the projects shown |
| `places/tower`   | One place, with the project that has it; `rooms/tower` is its room                                  |
| `foes/bug`       | Your last seven whole days against one foe, in its [look](#how-a-fight-looks) of that game; in a week of rest it sleeps |
| a list of yours  | By the name of its [file](screen-files.md)                                                          |

The usual week that a fight is measured by is the middle one of the eight before the last seven days, or of the
whole ones there are. Today is on the map, but counts in the fight and in the numbers beside the map only from
tomorrow, when it is over.

The name of a file is enough, as in `show = ["tower", "bug"]`. If two have the same one, it is the list, or
else the place, the room and the foe, in this order; with its folder before it, a name is only one of them.

Each `project`, `place` or `room` takes the next one of your projects. The game of the day after goes on
from there, and after the last project comes the first. A screen without data is left out.

One name alone, as in `show = ["chart"]`, makes a picture of that screen only.

A longer game is a heavier picture: 3 to 4 MB with two projects, and twice that with six.

## More pictures

Each `[[picture]]` is a game of its own. `file` is its name; its screens are those of its own `show`, or
else of the one at the top. Add them all to your `README.md`, with their names at the end of the address:

```html
<p align="center">
  <img src="https://raw.githubusercontent.com/LOGIN/LOGIN/dungeon/dungeon.gif" width="320" alt="My GitHub as a dungeon">
  <img src="https://raw.githubusercontent.com/LOGIN/LOGIN/dungeon/dungeon-2.gif" width="320" alt="My last eight weeks on a map">
</p>
```

## Which agents

`auto` finds the agents that signed your public pull requests since 2023: a co-author trailer, the link one
adds to a description, the name it gives a branch, or a review by its bot. A pull request that only
mentions an agent does not count. The one found most comes first.

Name agents to add them or to choose them all yourself: `"auto, codex"`, or `"claude, codex"`. There are 27:

> aider, amp, antigravity, claude, cline, codex, copilot, cursor, devin, droid, gemini, goose, grok, jules,
> junie, kilocode, kimi, kiro, mistral, opencode, openhands, pi, qwen, replit, roocode, trae, windsurf

Cline leaves no signature, and Kilo Code and Windsurf only sign reviews, so name them if you use them.

## How a project gets its place

Nine places come with git-dungeon: `arena`, `cells`, `garden`, `hold`, `lighthouse`, `mine`, `ruins`, `tower` and
`village`. Yours join them.

If `dungeon.toml` names a place for it under `[places]`, it has that one. Otherwise it gets the place that
the fewest of your projects have, and keeps it as long as it is one of the six shown. What each one has is written
under `places` in `dungeon.json`, beside the picture on the `dungeon` branch: if you delete the branch, the places
are given out again. A project that you rename on GitHub keeps its place too, as long as GitHub
still answers to the old name: not if another repository has taken that name before the next run, nor if the project
had already been forgotten, as below.

One that leaves those six finds its place again if it comes back while you still have commits to it in the last 90
days, or if `projects` names it. Any other is forgotten at the next reading: that file is public, and the project may
be private by now. If it comes back later it gets a place anew. To fix one for good, name it under `[places]`.

## How a project gets its room

The place stays, and the room inside changes. In each game each project has a new one, made for that person,
project, day and turn: the same data and turn always give the same room. About one room in seven is one of
the nine shipped ones instead: each project has its own turns for them, so a game may well show none.

If your folder has a room with the name of the place, such as `dungeon/rooms/tower.toml`, the projects of
that place always have that one. To see the room of a file, name it: `rooms/tower`. For a place of yours
without a room, `rooms/NAME` borrows a shipped one, always the same for that project.

What the program prints, and the summary of a run, name the screens of each picture. A new room is only `room`
there: it has no file to ask for.

## Encounters and weather

They come by chance, made of your name, the day of the reading and the turn: the same data and turn always give
the same ones. They change nothing of what your numbers say.

**Encounters.** In about half of the games the party meets something in one of the rooms, and a line at the bottom
says what: a merchant, a trap, a secret passage, a fountain, a chest that is a mimic, or an animal that comes
along. Two games running never have the same one. In a room that has a file, shipped or yours, it comes only
where nothing else is.

**Weather.** Half of the games are clear. In the others there is rain, snow, fog or night over the places, the same
for the whole game. Snow is likelier from December to February. Where there is
[something new](#what-is-new-since-the-last-game) a room has no encounter, and a game with a new
place, a new floor, a best day or a milestone of the streak is clear.

Whatever you ask for by the name of its file, as `places/tower` or `rooms/tower`, is plain, without weather,
encounter or news. So is all that `--screen` shows, `place` and `room` too: whoever draws a place sees what they drew.

## How far you have come

Four numbers say it. The first three count whole days only, those before the day of the reading; the level of
an agent counts the pull requests up to the reading itself:

| Number           | How it grows                                                                 | Does it go down?                  |
| ---------------- | ---------------------------------------------------------------------------- | --------------------------------- |
| Your level       | 1, plus the square root of a quarter of all your contributions, rounded down | Never                             |
| The floor        | 1, plus one for every 7 days with contributions                              | Never                             |
| The streak       | One for each day with contributions                                          | To 0, after 7 empty days in a row |
| An agent's level | The square root of the pull requests it signed, rounded down, and at least 1 | Never                             |

So 7900 contributions are level 45. The party shows the levels and the streak, whose torch is out at 0, and the
rooms show the floor. A [screen of yours](screen-files.md#slots) can show them all.

**Zones.** The colours of the rooms tell how deep you are, and change every ten floors: caves from floor 1, roots
from 11, ice from 21, embers from 31, and from 41 the caves again. A `hero` with the colour of the ground, which
is navy, teal, indigo or clay in this order, is khaki in those rooms, to be seen.

**Ranks.** The box of an agent in the party is bronze from level 5, silver from 10, and gold from 15, with a star
beside it.

GitHub shows a year, so the first run counts from there, and each one after goes on. The last 30 days are
counted again every time, as a branch merged late adds days that are past. Days without a run are caught up,
as long as they are still in that year.

The numbers are kept under `progress` in `dungeon.json`, on the `dungeon` branch. They are counted again
from the last year, and may be lower, if you delete the branch, rename your account, play once with an older
version of git-dungeon that does not know them, or if they are damaged.

Beside them, under `seen`, is what the last games showed: your numbers on the day before, the levels and hearts of
the agents, and of your six projects the stars, the open issues and whether anybody has seen their place yet. It is
there to tell what is new, and without it, or after the same events as above, nothing is new until the next day.

## What is new since the last game

What happened to you since the last game happens in this one:

| What happened                                       | What you see                                                                | On which screen    |
| --------------------------------------------------- | --------------------------------------------------------------------------- | ------------------ |
| Yesterday was your best day of the last eight weeks | The blow of that day is of gold                                             | The fight          |
| A project that no game had shown                    | The door of its place opens for the first time                              | Its place          |
| The streak has reached 7, 30, 100 or 365 days       | The light of the torch runs along the frame                                 | The party          |
| You are on a new floor                              | The party comes down the stairs. In a new zone the rock changes its colours | The first room     |
| Your level has gone up, or that of an agent         | The number goes up, with an arrow beside it                                 | The party          |
| Another heart with an agent                         | It fills, and the agent hops                                                | The party          |
| An issue was closed                                 | The party beats a skull, which vanishes                                     | The project's room |
| A project got a star                                | It falls beside the chest, and counts                                       | The project's room |

A game shows two of them at most, the first in this order, and only those that have their screen in it: a party of
your own that does not write a level, or the hearts, tells nothing of them. What is about
a project or an agent waits for a game with that screen; the rest is lost. Another game in the same day has the same
news. There are none in the first game, in one played while GitHub cannot be read, and in what you ask for by name:
`--screen`, `places/NAME` and `rooms/NAME`. In a week of rest nobody strikes, so no blow is of gold.

## How a fight looks

What you did decides how a fight ends: who wins, each blow and the life left. Chance decides only how it looks,
and draws again for each account, day and game. The same three always give the same picture, and
the next game never has the same variant of the foe, nor the same piece of loot.

- **The foe.** One game in three, on average, has the foe as its file says, and never two in a row. The others
  change its colours, give it something more and have it take a blow in another way.
- **Its aura.** It tells your streak: bronze from 7 days on, silver from 30, gold from 100, and gold that
  shines from 365. The foe is no harder to beat.
- **The loot.** Three pieces after a triumph, and one after two victories out of three. A common piece has the
  colour of bone; a rare one that of a gem, with a line of light below it; a legendary one is of gold, with rays. Only
  the first piece may be legendary. These are its chances, which grow with the streak; the other two pieces of a
  triumph are common as often, and else rare:

| Streak      | Common | Rare | Legendary |
| ----------- | ------ | ---- | --------- |
| Below 7     | 75%    | 22%  | 3%        |
| From 7      | 68%    | 27%  | 5%        |
| From 30     | 60%    | 32%  | 8%        |
| From 100    | 50%    | 38%  | 12%       |
| From 365    | 35%    | 45%  | 20%       |

## In the workflow

You rarely need these. They go under `with:`, at the end of the workflow, in line with `uses`:

```yaml
jobs:
  dungeon:
    uses: exdsgift/git-dungeon/.github/workflows/play.yml@v0
    with:
      turn: "3"
```

Keep the quotes around a number. A name that is not in this table is an error, and nothing runs.

| Input     | Default              | What it does                                                    |
| --------- | -------------------- | --------------------------------------------------------------- |
| `login`   | the repository owner | The account to read                                             |
| `config`  | `dungeon.toml`       | The configuration, if it has another name                       |
| `screens` | `dungeon`            | The folder of your own screens, if it has another name          |
| `turn`    | the run's number     | Which game to play, counted from 0; a fixed number keeps one    |

With another `config` or `screens`, change the names under `paths:` too, or the workflow will not run when
you push them.

### The Action by itself

For steps of your own, or another runner, call the Action in a job of yours, after the checkout that brings your
`dungeon.toml` and your screens. It draws the pictures and publishes nothing:

```yaml
- uses: actions/checkout@v7
- uses: exdsgift/git-dungeon@v0
```

It takes the inputs above and two more: `output-dir`, the folder for the pictures and `dungeon.json`, which is
`out` without it, and `token`. Keep the default token; see [What is read](#what-is-read).

It has one output, `old`. It is `true` when the profile it played was read more than 7 days ago, because GitHub
could not be read since, and `false` otherwise.

To publish them too, start from
[the long workflow of 0.2.0](https://github.com/exdsgift/git-dungeon/blob/v0.2.0/examples/profile-workflow.yml),
which is whole and goes on working. It also fails on `old`, so that GitHub writes to you. Fixes to its steps do not
reach a copy.

## The picture elsewhere

The picture is a file with an address, so a website, a portfolio or the README of another project can show it.

**If the game is already on your profile**, you need no other workflow. Use the same address, with your
username in place of both `LOGIN`:

```html
<img src="https://raw.githubusercontent.com/LOGIN/LOGIN/dungeon/dungeon.gif" width="320" loading="lazy" alt="My GitHub as a dungeon">
```

Or in Markdown:

```markdown
![My GitHub as a dungeon](https://raw.githubusercontent.com/LOGIN/LOGIN/dungeon/dungeon.gif)
```

**If it is not**, put [the same workflow](../README.md#set-it-up) in any public repository of yours, such as the
one of your website, and `dungeon.toml` too, if you want one. The address has the owner and the name of that
repository: `https://raw.githubusercontent.com/OWNER/REPOSITORY/dungeon/dungeon.gif`.

**If the repository belongs to an organization**, write your username as the `login`
[in the workflow](#in-the-workflow), as the default is the owner of the repository. The organization must also
allow public reusable workflows, in its settings for Actions.

Good to know:

- The picture is [3 to 4 MB with two projects](#the-script-of-a-game). With `loading="lazy"`, a browser takes it
  only when the reader comes near it.
- GitHub keeps a picture for 5 minutes, so a new game may take that long to show.
- A website with a Content Security Policy must allow `raw.githubusercontent.com` under `img-src`.
- The picture of a private repository does not show.
- If the host of your website builds every branch, as Vercel does, tell it to leave `dungeon` out.

## On the command line

Take a binary from the [releases page](https://github.com/exdsgift/git-dungeon/releases), or build one with
Rust at or above the `rust-version` in [Cargo.toml](../Cargo.toml). Reading a profile takes the
[GitHub CLI](https://cli.github.com), authenticated: it uses your own token, so your contributions may be
more than the workflow counts.

```sh
# Read a profile and play its first game:
git-dungeon LOGIN --output-dir out
# Play another one from out/dungeon.json, without the network:
git-dungeon --output-dir out --turn 1
# Draw one screen by its name, with an invented profile:
git-dungeon --example --screen tower --output-dir out
```

| Option             | What it does                                                                                               |
| ------------------ | ---------------------------------------------------------------------------------------------------------- |
| `LOGIN`            | The account to read. It comes first; without it the program draws again what it read last, and also when GitHub cannot be read, with a warning |
| `--output-dir DIR` | The folder that receives the pictures and `dungeon.json`. Always needed                                    |
| `--turn N`         | Which game to play, counted from 0, the default                                                            |
| `--screen NAME`    | One screen alone, by any name that `show` takes: `title`, `party`, `tower`, `rooms/tower`, `bug`. Only `project` is two: its place, then its room. With `room`, `--turn` says which one. Always without [weather or encounters](#encounters-and-weather) |
| `--example`        | An invented profile instead of yours                                                                       |
| `--config FILE`    | The configuration, if it is not `dungeon.toml`                                                             |
| `--screens FOLDER` | Your own screens, if they are not in `dungeon`                                                             |

In a folder with the `dungeon.json` of a real profile, `--example` leaves that file as it is and replaces
the picture. Draw again without `--example` to have yours back.

## What is read

Only public data, through the GitHub CLI:

- the year your account was created and the contribution calendar of the last year, as anyone sees them on
  your profile;
- the public repositories you committed to in the last 90 days, and those you name: stars, open issues, main
  language;
- your own public repositories, without forks: stars and languages;
- your public pull requests since 2023: descriptions, commit messages, branch names and reviewers, to find
  the agents, and the dates of the merges.

Names, numbers and dates are kept, in `dungeon.json`, which is as public as the picture. No text of a pull
request is.

The workflow's own token is enough, and the one to keep. It sees what anyone sees, and works for that run
alone. With a personal token GitHub may count private contributions that you chose not to show, and the
program would hold a key to all that the token opens.

## When something is wrong

- **You already had a branch named `dungeon`.** The workflow stops rather than replace it, and says so.
  Rename that branch, or delete it if you do not need it, and run the workflow again: Actions, git-dungeon, Run
  workflow.
- **A file of yours has a mistake.** The run stops and tells the file, the line or the key, and what to do.
  Until you fix it, the last picture stays.
- **GitHub could not be read.** The program tries again, then the game goes on with your profile as it was last read, and
  the run warns you. `collected`, in the `dungeon.json` beside the picture, is the day of that. The
  warning says what is wrong, and the next run that reads your profile puts it right. After more than 7 days
  the run also fails, once the picture is published. If your workflow is an older and longer copy, it may only warn:
  put [the short one](../README.md#set-it-up) in its place. Only the first run cannot do without GitHub.
- **A project of yours is gone.** One that you named in `projects` and that was deleted or made private is left out,
  and each run warns you until you take it out of `dungeon.toml`. If it was never found, the run stops instead, as
  the name is probably mistyped.
- **There was nothing to draw.** `show` names only screens that your profile has no data for, such as `party`
  when no agent was found. The last picture stays, if there is one. Add another screen, such as `title`.
- **It shows the old one.** GitHub keeps a picture for a few minutes after it changes.
- **It stopped changing.** GitHub turns off the daily runs of a public repository after 60 days without
  activity, and does not say whether the pictures on the `dungeon` branch count as such. So at each run the
  Action asks GitHub to keep the workflow on, which takes a permission. If your workflow does not have the
  line `actions: write` under `permissions:`, add it. GitHub does not say either whether this starts the 60
  days again, so it may not be enough: when the runs are off, the Actions tab says so, and has a button to turn
  them on again.
- **Your agent cannot push the workflow.** The GitHub CLI needs leave to change workflows:
  `gh auth refresh -h github.com -s workflow`.
