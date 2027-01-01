<h1 align="center">
  <img src="docs/hero.gif" width="840" alt="git-dungeon, written as the walls of a keep by a lake: a chest, a fire and a skull live in its letters, and a small party walks by" />
</h1>

<p align="center">
  <a href="https://github.com/exdsgift/git-dungeon/releases"><img src="https://img.shields.io/github/v/release/exdsgift/git-dungeon?style=flat-square&color=8957e5" alt="Latest release" /></a>
  <a href="https://github.com/exdsgift/git-dungeon/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/exdsgift/git-dungeon/ci.yml?branch=main&style=flat-square" alt="CI status" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/exdsgift/git-dungeon?style=flat-square&color=6f92e8" alt="MIT license" /></a>
</p>

<p align="center">
  <a href="#set-it-up">Set it up</a> ·
  <a href="#let-your-coding-agent-do-it">Let your agent do it</a> ·
  <a href="#what-is-what">What is what</a> ·
  <a href="#places">Places</a> ·
  <a href="#foes">Foes</a> ·
  <a href="#your-party">Your party</a> ·
  <a href="#make-it-yours">Make it yours</a>
</p>

git-dungeon turns your GitHub profile into a small dungeon game that plays itself. Your projects are
places to explore, their open issues are skulls, the coding agents you work with are your party, and
your week is a fight. Every day it plays a new game, with your next two projects.

<p align="center">
  <img src="docs/game.gif" width="320" alt="A game: a title by the fire, the party with its levels, a tower on an island in the snow, its room where a star falls beside the chest, a fight won against Loop in the forge, which leaves three pieces of loot, a village in the snow, its room with a fountain, the spells and a map" />
</p>

You do your work as always, and the game follows it:

| What you did decides                                | Chance decides                                       |
| --------------------------------------------------- | ---------------------------------------------------- |
| How the fight of the week ends, blow by blow        | How the foe looks, and what it leaves when it falls  |
| Your level, your streak and the floor you are on    | The room inside each place, nearly always a new one  |
| Who is in your party, and at what level             | Rain, snow, fog or night over the places             |
| What is new: a star, an issue closed, another floor | Whom you meet on the way                             |

**A day off is never punished.** Levels and floors never go down, nobody gets hurt, and in a quiet week the
party [rests](#foes), by a fire or at a lake.

## Set it up

It takes a few minutes and no secret: the workflow's built-in token reads your public profile.

1. **Open your profile repository**, the public one named after you, such as `octo-hero/octo-hero`.
   If you have none, [create it](https://github.com/new) with a README.
2. **Add the workflow.** Copy the lines below, which are also in
   [examples/profile-workflow.yml](examples/profile-workflow.yml), into a file named
   `.github/workflows/git-dungeon.yml`. On github.com, choose Add file, Create new file, type that
   whole path as the name, paste and commit.

```yaml
name: git-dungeon

on:
  schedule:
    # In UTC. "50 0 * * *" is every day just after midnight, "50 0 * * 1" every Monday.
    - cron: "50 0 * * *"
  workflow_dispatch:
  push:
    paths: [.github/workflows/git-dungeon.yml, dungeon.toml, "dungeon/**"]

permissions:
  contents: write # to publish the picture, on the branch dungeon
  actions: write # to ask GitHub to keep the daily runs on

jobs:
  dungeon:
    uses: exdsgift/git-dungeon/.github/workflows/play.yml@v0
```

3. **Add the picture** to its `README.md`, where you want it, with your username in place of both
   `LOGIN`:

   ```html
   <p align="center">
     <img src="https://raw.githubusercontent.com/LOGIN/LOGIN/dungeon/dungeon.gif" width="320" alt="My GitHub as a dungeon">
   </p>
   ```

4. **Push**, if you worked on your computer. The workflow runs at once, then every day. The game starts
   when the first run ends, after a minute or two: your pull requests take a while to read.

The picture lives on a branch of its own, `dungeon`, with a single commit that each run replaces, so
your profile's history does not grow. The workflow is short because the work is done by
[one kept here](.github/workflows/play.yml): when a release corrects it, you have nothing to copy again.

You can also show the picture [on a website, in a portfolio or in another
repository](docs/configuration.md#the-picture-elsewhere).

### Let your coding agent do it

<p align="center">
  <img src="docs/chest.gif" width="420" alt="In a room of ice on floor 26 you call, Claude and Codex go to a chest, and a star comes out of it" />
</p>

Paste this into Claude Code, Codex, Cursor or any agent that can use `git` and the
[GitHub CLI](https://cli.github.com):

```text
Set up git-dungeon on my GitHub profile: https://github.com/exdsgift/git-dungeon

1. Read its README, then ask me the questions under "What it will ask you", all
   at once and with the defaults marked.
2. Clone my profile repository, the public one named after my username. If it
   does not exist, ask me before you create it.
3. Copy examples/profile-workflow.yml into it as
   .github/workflows/git-dungeon.yml, and add the picture to README.md where I
   said, with my username in its address. Write a dungeon.toml only if my
   answers need one. Change nothing else.
4. Show me the diff, and push only after I say yes.
5. Wait for the git-dungeon workflow to end, check that the dungeon branch holds
   dungeon.gif, and give me the link to my profile. If the run failed, or warns
   that it drew nothing, tell me why and what you suggest.
```

#### What it will ask you

| Question                            | Default                                           | You could say                     | What it sets                         |
| ----------------------------------- | ------------------------------------------------- | --------------------------------- | ------------------------------------ |
| Which projects should be in it?     | the six you committed to most in the last 90 days | "Always show `octo-hero/lantern`" | `projects` in `dungeon.toml`         |
| How long should a game be?          | two projects, about 50 seconds                    | "One project, I like it short"    | `show` in `dungeon.toml`             |
| Which agents are in the party?      | those found in your pull requests                 | "Add Codex to them"               | `agents` in `dungeon.toml`           |
| How often should it play a new one? | every day                                         | "Every Monday"                    | `cron: "50 0 * * 1"` in the workflow |
| Where in your README, and how wide? | on top, centred, 320 pixels                       | "Under my bio"                    | the picture in `README.md`           |

Answer "the defaults" to skip them all.

### If the picture does not show

- **The first run has not ended, or it failed.** The Actions tab of your profile repository says which,
  and why.
- **The address is wrong.** Both `LOGIN` in it are your username.
- **You already had a branch named `dungeon`.** The workflow stops rather than replace it. Rename that
  branch, then run it again: Actions, git-dungeon, Run workflow.

There are [a few more cases](docs/configuration.md#when-something-is-wrong). Run it by hand also when you
cannot wait for the next game.

## What is what

Woods and water are scenery. The rest stands for something real.

<table>
  <tr>
    <td align="center" width="56"><img src="docs/glyphs/you.png" width="30" alt="" /></td>
    <td><b>You.</b> Your level, <code>Lv</code>, grows with all your contributions and never goes down</td>
    <td align="center" width="56"><img src="docs/glyphs/agent.png" width="30" alt="" /></td>
    <td><b>Your party.</b> The coding agents that signed your pull requests</td>
  </tr>
  <tr>
    <td align="center" width="56"><img src="docs/glyphs/skull.png" width="30" alt="" /></td>
    <td><b>An open issue</b> of the project you are in. Close it, and the party beats a skull</td>
    <td align="center" width="56"><img src="docs/glyphs/heart.png" width="30" alt="" /></td>
    <td><b>Friendship.</b> A heart at 1, 5, 20, 50 and 100 pull requests merged with an agent</td>
  </tr>
  <tr>
    <td align="center" width="56"><img src="docs/glyphs/chest.png" width="30" alt="" /></td>
    <td><b>A chest</b> in the room of each project</td>
    <td align="center" width="56"><img src="docs/glyphs/dagger.png" width="30" alt="" /></td>
    <td><b>Pull requests merged</b> with that agent</td>
  </tr>
  <tr>
    <td align="center" width="56"><img src="docs/glyphs/star.png" width="30" alt="" /></td>
    <td><b>A star</b> comes out of the chest, if the project has any</td>
    <td align="center" width="56"><img src="docs/glyphs/spell.png" width="30" alt="" /></td>
    <td><b>A spell</b> is one of the four languages you have most code in</td>
  </tr>
  <tr>
    <td align="center" width="56"><img src="docs/glyphs/tree.png" width="30" alt="" /></td>
    <td><b>A day on the map.</b> The more you did, the taller what grows there</td>
    <td align="center" width="56"><img src="docs/glyphs/bug.png" width="30" alt="" /></td>
    <td><b>The foe of the week.</b> On each of the last seven whole days, the party strikes it with your contributions</td>
  </tr>
  <tr>
    <td align="center" width="56"><img src="docs/glyphs/floor.png" width="30" alt="" /></td>
    <td><b>The floor</b> you are on: one deeper for every 7 days with contributions, never back up</td>
    <td align="center" width="56"><img src="docs/glyphs/torch.png" width="30" alt="" /></td>
    <td><b>Your streak</b>, in days with contributions. Only 7 empty days in a row put the torch out</td>
  </tr>
</table>

### What is new

<p align="center">
  <img src="docs/news.gif" width="840" alt="Three rooms: a star falls beside a chest and the count goes from 341 to 342, the party beats a skull with the words Issue closed, and the party goes down the stairs from floor 30, of ice, to floor 31, of embers" />
</p>

What happened since the last game happens in this one. A star falls into the room of its project, a closed
issue is a skull beaten, and a new floor has its stairs. A new project has a door that opens, a level goes up
before your eyes, and the blow of your best day in eight weeks is of gold. Two a game at most:
[all of them](docs/configuration.md#what-is-new-since-the-last-game).

## Places

Every project gets one of these, and keeps it while you work on it. You see it from above, then the party goes in.

<table>
  <tr>
    <td align="center" width="33%"><img src="docs/places/hold.png" width="260" alt="A stone keep in the woods, with a gate and a lake" /><br /><code>hold</code></td>
    <td align="center" width="33%"><img src="docs/places/arena.png" width="260" alt="A round arena with two banners" /><br /><code>arena</code></td>
    <td align="center" width="33%"><img src="docs/places/ruins.png" width="260" alt="Broken walls in a thick wood" /><br /><code>ruins</code></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/places/tower.png" width="260" alt="A tower on an island" /><br /><code>tower</code></td>
    <td align="center"><img src="docs/places/garden.png" width="260" alt="A red pavilion, two ponds with a bridge and a gate" /><br /><code>garden</code></td>
    <td align="center"><img src="docs/places/cells.png" width="260" alt="Three round green enclosures with an eye in each" /><br /><code>cells</code></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/places/lighthouse.png" width="260" alt="A striped lighthouse on a rock by the sea, its lamp lit, with a boat below" /><br /><code>lighthouse</code></td>
    <td align="center"><img src="docs/places/mine.png" width="260" alt="A mine in a green hillside, with rails that come out of it and a cart of gold" /><br /><code>mine</code></td>
    <td align="center"><img src="docs/places/village.png" width="260" alt="Four houses with lit windows round a well" /><br /><code>village</code></td>
  </tr>
</table>

### Inside

<p align="center">
  <img src="docs/rooms.gif" width="840" alt="Six rooms, each deeper than the one before: a merchant in the caves of floor 6, a trap among the roots of floor 16, a secret passage in the ice of floor 26, a fountain in the embers of floor 36, a chest that bites in the caves of floor 46 and an animal that comes along on floor 56" />
</p>

The room is nearly always a new one: a hall, a cave or twin chambers, a library, a crypt or a garden, with a
chest to find. In about half of the games the party meets something in it: a merchant, a trap, a secret passage,
a fountain, a chest that bites, or an animal that comes along.

You go one floor deeper for every 7 days with contributions, and every ten floors the colours change: caves,
roots, ice, embers, and then caves again.

### Weather

<p align="center">
  <img src="docs/weather.gif" width="560" alt="Rain over a keep, snow over a tower on an island, fog over an arena and night over a village, where the windows stay lit" />
</p>

Half of the games are clear. The others have rain, snow, fog or night over their places, and snow comes more
often in winter.

### Draw your own

A place is a text file. You draw its map with letters, and the shadows, the waves and the shape of the
walls come by themselves. This is the whole map of `tower`:

<table>
  <tr>
    <td>
<pre>
~~~~~~~~~~~~~~
~~~~tttt~~~~~~
~~tt....tt~~~~
~tt.#####.t~~~
~t..##D##.tt~~
~t!.#,c,#.!t~~
~t..#,,,#..t~~
~tt.##,##f.t~~
~~t...:..o.~~~
~~~t..@.&amp;t~~~~
~~~~~~=..~~~~~
~~~~~~=~~~~~~~
ttt.&amp;.:..ttttt
tttt..:.ttt.tt
</pre>
    </td>
    <td><img src="docs/places/tower.png" width="320" alt="The tower on its island, drawn from the letters beside it" /></td>
  </tr>
</table>

`~` is water, `t` a tree, `#` a wall, `&` an agent, `!` a skull, `@` you. Save yours in your profile
repository as `dungeon/places/NAME.toml`, and give it to a project in the configuration: nothing to
program, nothing to build. [Add a place](docs/add-a-place.md) takes you from an empty map to a harbour
with a boat.

## Foes

<p align="center">
  <img src="docs/foes.gif" width="840" alt="The fourteen foes, Legacy, Bug, Flaky, Overdue, Timeout, Leak, Null, Tangle, Loop, Depends, Relapse, Clash, Zombie and Backlog, each as it is and then in other colours, with something more such as horns or a crown, and an aura" />
</p>

A new one comes each week. Legacy is the code nobody dares to touch, Flaky goes dark now and then, Loop
bites its tail, and Zombie will not end. The same foe may come back tomorrow in other colours, with a crown,
horns or little ones at its feet.

It waits at an altar, in a crypt or in a forge. You and your first two agents fight it over the last seven whole
days. Each day strikes with its contributions, the best one hardest, and how it ends depends on what your weeks
are like:

<p align="center">
  <img src="docs/week.gif" width="840" alt="Three fights. Triumph, at the altar: Timeout bursts and leaves three pieces of loot. Won, in the forge: Relapse falls and leaves one. Retreat, in the crypt: Zombie still stands, and the party is in one piece" />
</p>

| Your week, beside your usual one | What happens                                                             |
| -------------------------------- | ------------------------------------------------------------------------ |
| Half as much again, or more      | **Triumph.** The foe bursts, and leaves three pieces of loot             |
| About the same                   | **Victory.** The foe falls, and often leaves a piece of loot. So it does if you are new, or did nothing in most of the eight weeks before |
| Less than two fifths             | **Retreat.** The foe stands, and everybody leaves in one piece           |
| Less than a fifth, or nothing    | **Rest.** No fight, but one of the six scenes below, another one in each game |

<p align="center">
  <img src="docs/rest.gif" width="840" alt="Six scenes of rest: a camp in the woods, fishing at a lake, a snowman by a cabin, a night's sleep, the dawn over the sea, and a tree with fireflies that make a heart" />
</p>

Nobody ever falls, and next week is another week. Only 7 empty days in a row put out the torch of your streak.
A long one gives the foe an aura, from 7, 30, 100 and 365 days on: it looks mightier, and is never harder to beat.
It also brings better loot, which is common, rare or, if you are lucky, legendary.

## Your party

<p align="center">
  <img src="docs/agents.gif" width="840" alt="You and the 27 agents, each with its name" />
</p>

The agents found in your public pull requests join by themselves. You can also
[name them](docs/configuration.md#which-agents): `agents = "auto, codex"` adds Codex to the ones found.

<p align="center">
  <img src="docs/party.gif" width="320" alt="The party: octo-hero goes up to level 23, with a streak of 112 days; Claude, level 15, in a box of gold with a star; Codex, which goes up to level 8, and Copilot, level 6, in boxes of bronze; each with its hearts and the pull requests merged" />
</p>

Each has a level, which grows with the pull requests it signed. Its box turns bronze at level 5, silver at 10,
and gold with a star at 15. On top are your own level and the torch of your streak.

## Make it yours

Put a file named `dungeon.toml` beside your profile's `README.md`, with only the lines you need. Here
`octo-hero/lantern` stands for a project of yours:

```toml dungeon.toml
show = ["title", "project", "fight", "project", "chart"]
projects = ["octo-hero/lantern", "auto"]
agents = "auto, codex"
hero = { glyph = "⚉", ink = "pink" }

[places]
"octo-hero/lantern" = "tower"
```

`show` is the script of the game: its screens, in order. Each `project` is the next one of yours, first
its place and then its room. Without yours, it is `title`, `party`, `project`, `fight`, `project`,
`spells`, `chart`.

| `show`                                        | What you get                               |
| --------------------------------------------- | ------------------------------------------ |
| `["title", "project", "fight"]`               | A short game, one project a day            |
| `["project", "project", "project"]`           | Only exploring, three projects a day       |
| `["party", "spells"]`                         | You and your friends, no dungeon           |
| `["chart"]`                                   | One screen alone: your last eight weeks    |

[Configuration](docs/configuration.md) explains every key, how to show several pictures side by side, the
options of the workflow and the command line. [Screen files](docs/screen-files.md) tells how to write rooms, foes and
lists of your own.

## What it reads

Only what anyone can see on your profile: projects, stars, issues, languages, contributions and your
public pull requests. No private repository, no secret, and no text of a pull request is kept. How far you
have come is written in `dungeon.json`, beside the picture and as public as it is:
[what is read, in detail](docs/configuration.md#what-is-read).

## Credits

The font and the colours are those of [DUNGEON.mode](https://datagoblin.itch.io/dungeonmode) by
datagoblin, released under [CC0](https://creativecommons.org/publicdomain/zero/1.0/). The names of agents
and languages belong to their owners, who have no part in this project.

It has two siblings: [git-bots](https://github.com/exdsgift/git-bots), your coding agents as tiny pets,
and [git-cells](https://github.com/exdsgift/git-cells), the projects you contribute to as a colony of
cells.

## Author

**Gabriele Durante**

- GitHub: [@exdsgift](https://github.com/exdsgift)

## License

MIT. See [LICENSE](LICENSE).
