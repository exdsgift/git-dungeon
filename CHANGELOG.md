# Changelog

All notable changes to git-dungeon are recorded here, following
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.0] - 2027-01-01

If you copied the example workflow, replace it once with the
[short one](https://github.com/exdsgift/git-dungeon#set-it-up): from then on you have nothing to
copy again. Keep your own `cron` and `paths` and, under `with:`, only `login`, `config`, `screens`
and `turn`, with quotes around a number; any other name there is an error. The long copy goes on
working. Keep it if you use `token` or `output-dir`, another runner or steps of your own.

### Added

- A workflow that others can call, `.github/workflows/play.yml`. It does what the example
  workflow did: it brings back the last game, draws the next one and publishes it.
- A guide for the picture outside a profile: on a website, in a portfolio or in another public
  repository.
- Three more places, each with its drawn room: `lighthouse`, on a rock by the sea, `mine`, in
  a hillside with its rails and a cart, and `village`, four houses round a well. A project
  that has a place keeps it; `[places]` in `dungeon.toml` gives it another.
- Four more foes, for fourteen in all: Timeout, an hourglass whose sand runs out with the
  week, Null, which is hardly there, Loop, a snake that bites its tail, and Zombie, the
  process that will not end. As the foes are more, the first game after the update may have
  another foe of the week.
- Two more rooms for the fight: `forge`, where Loop, Relapse and Tangle are fought, and
  `crypt`, for Legacy, Null, Overdue and Zombie. The others stay at the altar. If you have a
  room named `forge` or `crypt` in `dungeon/fights`, these foes now come to yours.
- Files of your own named as the new ones keep taking their place. In `show`, a short name such
  as `mine` now means the place: if you have a room or a foe of that name, write `rooms/mine` or
  `foes/mine`.

### Changed

- The example workflow is a few lines that call that one at `v0`, so its fixes reach you with each
  release. The README shows it whole.
- The pictures are lighter, by 14 to 16 percent: the games of the example go from 3.5 to 3.7 MB
  down to 3.0 to 3.2. The glow round what moves is drawn again only where one could see the
  difference.
- At night the pictures of a place go dark as the rest does. Bright colours, such as the gold of a
  lit window, stay.

## [0.2.0] - 2026-12-31

The game follows your work more closely, and is another one each day. What your week was like
decides how the fight ends, you go down floors and up levels, and chance gives each game its
rooms, encounters, weather, foes and loot. It also goes on when GitHub cannot be read.

If you copied the example workflow, it has changed: see `actions: write`, `timeout-minutes`,
`id: game` with its new last step, and the publishing of `dungeon.json` below. The game works
without these changes.

### Added

- `show` takes every name that `--screen` does: `foes/bug` for the fight with one foe,
  and the name of a file alone, as `tower` or `bug`. The names it took before mean what
  they did.
- More rooms for the fight: a file in `fights/` with a name of its own is where the foes
  that say `arena = "its-name"` are fought. The others stay at the altar.
- More titles: each file in `titles/` has its game, in the order of their names.
- Rooms that nobody drew: each project has a new one in each game, a hall, a cave or
  twin chambers, with a chest, skulls, sometimes water, and things that belong together,
  such as the shelves of a library or the graves of a crypt. About one room in
  seven, each project having its own turns, is still one of the six shipped ones. A room
  of your own is always the one of its place, and `rooms/tower` is still the room in
  that file. The report calls a new room `room`, as no file has it.
- Encounters: in about half of the games the party meets something in one of the rooms, a
  merchant, a trap, a secret passage, a fountain, a chest that is a mimic or an animal that
  comes along, with a line at the bottom that says what it is. Nobody is hurt, the star is
  the same, and no two games running have the same one. In a room of yours it comes only
  where there is space for it, and moves nothing.
- Weather over the places: half of the games are clear, the others have rain, snow, fog
  or night, one for the whole game. A game with a new place, a new floor, a best day or
  a milestone of the streak is clear. Snow is likelier from December to February, by the
  date of the reading. `--screen`, and the names `places/NAME` and `rooms/NAME`, always
  show the plain place and room.
- What is new since the last game happens in this one, two things at most: a star falls by the
  chest of its project, the party beats the skull of an issue that was closed, a new floor has
  its stairs, the door of a new project's place opens, levels go up and hearts fill on the
  party screen, the light of the torch runs along the frame at 7, 30, 100 and 365 days, and the
  blow of the best day of eight weeks is of gold. A star, an issue, a new project and what is
  about an agent wait for a game that has their screen. The first game after the update has
  none, and neither has what is asked for by its name.
- The slots `{streak}`, `{floor}` and `{agent.level}`, for screens of your own: the days
  with contributions since the last seven empty ones in a row, a floor for every seven
  days with contributions, and the level of an agent, from the pull requests it signed. Floors and
  levels never go down.
- Zones: every ten floors the rooms change their colours, from caves to roots, ice and
  embers, and then from the caves again. It holds for every room, yours too: rock, walls,
  ground and floor take the colours of the zone. In the caves, on floors 1 to 10, 41 to 50
  and so on, the floor has the colour its file says. A thing that would look like the
  ground of a zone turns khaki, and so does a `hero`, in the caves too.
- The floor you are on is written in the rooms, below the minimap: `↓46`, and from floor 100
  on the number alone. A room of yours that has something there does not show it.
- The party shows the level of each agent beside its hearts, and its rank as the colour of
  its box: bronze from level 5, silver from 10, gold with a star from 15. The torch beside
  your level is your streak, and is out when that is 0. A `party.toml` of yours stays as it
  is.
- The slots `{agent.rank.ink}` and `{agent.rank.glyph}`, for lists of your own: the colour of
  the rank, and the star of the highest.
- `dungeon.json` keeps how far you have come, under `progress`, and each run goes on
  from there. One without it, as 0.1.0 wrote, is still read: the first run counts the
  last year.
- At each run the Action asks GitHub to keep the workflow on, as GitHub turns off
  scheduled workflows after 60 days without activity in a repository. This takes a
  permission: if you copied the example workflow before, add the line `actions: write`
  under `permissions:`. Without it the run says so and goes on. A workflow that you
  turn off by hand stays off. GitHub does not document whether this starts the 60
  days again.
- The example workflow gives up after 30 minutes, not after GitHub's six hours. In a
  copy, add `timeout-minutes: 30` below `runs-on:`.
- The Action has an output, `old`: whether GitHub could not be read for more than 7
  days. The example workflow fails on it, after it has published the picture, so that
  GitHub writes to you. A copy made before only warns. To have it fail too, add
  `id: game` below `- uses: exdsgift/git-dungeon@v0`, in line with `uses`, and this as
  the last step:

  ```yaml
  - name: Tell when the profile is too old
    shell: bash
    env:
      OLD: ${{ steps.game.outputs.old }}
    run: |
      if [ "$OLD" = true ]; then
        echo "::error title=git-dungeon has not read your profile for more than 7 days::Until it can, the game is of the profile as it was then. The warning of this run says why"
        exit 1
      fi
  ```
- The example workflow publishes `dungeon.json` also when no picture was drawn, so that its
  date is that of the last reading. In a copy, take out the first `if` of the step
  `Publish the picture on the branch dungeon`, down to its `fi`.
- Weeks of rest have a scene of their own instead of the fight: a camp in the woods, a lake,
  a snowman, a night's sleep, the dawn over the sea or a meadow with fireflies. They take
  turns by game, so they change also while nothing else does.
- Foes in many variants: in two games out of three, on average, the foe of the week comes in other
  colours, with something more, such as a crown, horns, a scar or little ones at its feet,
  and takes a blow in another way. It holds for foes of your own too, whose files need
  nothing new. Two games in a row never have the same variant.
- A long streak makes the foe look mightier, never harder to beat: from 7, 30, 100 and 365
  days on, an aura grows around it and around its name.
- Loot in twenty pieces, common, rare and legendary: three after a triumph, and one after two
  victories out of three. A common piece has the colour of bone, a rare one that of a gem, and lights
  the altar below it, and a legendary one is of gold, with rays. The longer your streak, the
  likelier the better ones.

### Changed

- `dungeon.json` forgets the name and the place of a project that is no longer shown, once it is
  private or you had no commits to it for 90 days, unless `projects` names it. If it comes back it
  gets a place anew; `[places]` fixes one for good.
- A project renamed on GitHub keeps its place, where it got another one. GitHub is asked about
  the old names only when a project comes that no earlier run knew, and again at the next
  run if it does not say.
- `dungeon.json` keeps under `seen` what the last games showed, to know what is new in the
  next one. A file without it is still read.
- The box of the active agent is no longer lit: it has the colour of the rank, and the
  cursor tells who is active.
- A flame `⟁` in a text stands still while the text has the colour of its `zero`.
- What your week was like decides how the fight ends. Beside your usual week, the middle one
  of the eight before, it is a triumph from one and a half times on, a retreat below two
  fifths and a rest below one fifth; else it is a victory, also if you are new or did
  nothing in most of those eight. Nobody falls, and an empty day costs nothing.
- The party is in the fight, where the menu was: you and your first two agents. On each day
  with contributions one of you strikes, and the best day is a larger blow, by the agent with
  the most pull requests merged. On a weak day the foe answers, and somebody staggers for a
  moment.
- A foe asked for by its name, as `foes/bug`, sleeps in a week of rest.
- The week is that of the last seven days that are over, for the fight, for the foe and for the
  numbers beside the map. Today counts from tomorrow.
- In a room of the fight of your own, the party and its word go over rows 12 to 14, columns 2
  to 8. The word is on row 14, where the program drew nothing before.
- `Lv`, and the slot `{level}`, has another meaning. It was the contributions of the last
  year divided by 100, from 1 to 99, and could go down. It is now 1 plus the square root
  of a quarter of all the contributions counted, without the 99, and never goes down.
  Yours may be lower than it was: with 7900 contributions it goes from 79 to 45. From
  there it only rises.
- A passing trouble at GitHub or on the network no longer costs the day's picture: a
  question that fails is asked up to three times, and so is the download of the
  release. A wrong name, a refused token and a rate limit are still told at once.
- When GitHub cannot be read all the same, the next game is played with the profile as it
  was last read, from the `dungeon.json` in the output folder, and a warning says so. A
  login that does not exist and a mistake in your files are still errors, and so is a
  first run without GitHub.
- A project named in `projects` that is deleted or made private no longer stops the game:
  it is left out with a warning, if an earlier run found it. One that was never found is
  still an error, as it is probably a typing mistake.
- In the library, `collect` also takes the places of the projects known, and also
  returns what became of them: the names that are gone, and those that changed.
  `Snapshot` has `progress`, what an earlier run left, and `advance`, which goes on from
  it. It also has `seen`, with `compare` before the games of a run and `remember` after
  them, which takes what `play` now returns besides the pictures: what the game told of
  what is new.

## [0.1.0] - 2026-12-30

### Added

- A GitHub profile as a small retro exploration game that plays itself, in a GIF
  that loops: some three quarters of a minute in which each screen dissolves into the
  next. Two of your projects are in each game, and the next two in the next one.
- The screens, drawn with the glyphs of a font on a phosphor screen: the title by the
  fire, a project from above and from inside, the party of coding agents, the
  languages as spells, the last eight weeks as a map, and the last seven days as a
  fight. One without data is left out.
- Six places and their rooms, with a skull for each open issue. A project keeps its
  place from one run to the next.
- 27 coding agents, each with a portrait of its own, and ten foes, a new one each
  week.
- An optional `dungeon.toml` that says which screens, projects, agents and places to
  show, in one picture or several.
- Screens of your own as text files in the folder `dungeon`, with errors that say
  what to do. A picture in them may move and change its colours.
- The `git-dungeon` command, which reads a profile through the GitHub CLI, draws it
  again without the network, or draws an invented one to try a screen.
- A GitHub Action, and a workflow to copy that draws the next game every day and
  publishes it on a branch of its own, so the profile's history does not grow.

[Unreleased]: https://github.com/exdsgift/git-dungeon/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/exdsgift/git-dungeon/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/exdsgift/git-dungeon/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/exdsgift/git-dungeon/releases/tag/v0.1.0
