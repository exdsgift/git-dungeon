# Security Policy

## Supported Versions

The latest release receives security fixes. Older releases do not.

## Reporting a Vulnerability

Report a vulnerability privately through GitHub: open the repository's Security
tab and choose "Report a vulnerability", or go straight to
<https://github.com/exdsgift/git-dungeon/security/advisories/new>. Do not open a
public issue for a vulnerability.

Include the command or workflow that triggers the problem and what an attacker
gains from it. You will hear back within seven days, and the fix ships in a
release with credit to you unless you ask otherwise.

## Scope

`git-dungeon LOGIN` reads only an account's profile, its projects and its pull
requests, through the GitHub CLI and the token the caller supplies, and keeps
nothing of the private repositories: one made private leaves `dungeon.json` at the next
reading, unless `dungeon.toml` names it. From the disk it reads `dungeon.toml`, the
folder `dungeon`, or the ones named in their place, and the `dungeon.json` of an
earlier run. When GitHub cannot be read it draws the profile in that file, which may
show what you have hidden since. It writes only inside the folder the caller names,
and without a login it reads nothing from the network. The Action runs inside the
calling workflow with that workflow's permissions and pushes nothing. It changes one
thing at GitHub: if it may, it keeps the workflow it runs in turned on, unless you
turned it off by hand. What pushes is the workflow `play.yml` of this repository, which
the example workflow calls: it replaces the branch `dungeon` of the repository it runs
in, only if an earlier run made it, and touches no other. A report that shows any of
them reading, writing, or sending anything beyond that is in scope, and so is a pull
request, a project or a screen file whose text makes them misbehave.

Whatever token a workflow passes the Action, the Action's process holds it, so
the token bounds what a compromised release could do. The default, the
workflow's built-in token, reaches only the calling repository, for one job,
with the workflow's permissions. A personal access token would hand over
everything it can reach, and with one GitHub may count private contributions that
your profile hides, so keep the default.

The example workflow takes `play.yml` from this repository at `v0`, a tag that moves to
each new release, and `play.yml` takes the Action from its own commit. To choose
yourself when they change, write the full SHA of a release's commit in place of `v0`:
it pins the workflow and the Action together.

In `play.yml` every step of the job may use that token, also the ones that do not need
it. With `contents: write` it can change the repository's branches, tags
and releases. With `actions: write` it can start, approve, cancel and delete the
runs of its workflows, turn them on and off, and delete their logs, artifacts and
caches. You may leave `actions: write` out. The picture is drawn all the same, but
the Action can no longer ask GitHub to keep the daily runs on, and each run says so:
if GitHub turns them off after 60 days without activity, you turn them on again in
the Actions tab.

The Action runs a binary only after GitHub's attestation shows this
repository's release workflow built it from the version's tag.
