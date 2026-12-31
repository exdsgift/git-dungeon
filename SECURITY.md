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
nothing of the private repositories. From the disk it reads `dungeon.toml`, the
folder `dungeon`, or the ones named in their place, and the `dungeon.json` of an
earlier run. It writes only inside the folder the caller names, and without a login
it reads nothing from the network. The Action runs inside the calling workflow with
that workflow's permissions and pushes nothing. It changes one thing at GitHub: if
it may, it turns on the workflow it runs in. The example workflow does push: it
replaces the branch `dungeon` of the repository it runs in, only if an earlier run
made it, and touches no other. A report that shows any of them reading, writing, or
sending anything beyond that is in scope, and so is a pull request, a project or a
screen file whose text makes them misbehave.

Whatever token a workflow passes the Action, the Action's process holds it, so
the token bounds what a compromised release could do. The default, the
workflow's built-in token, reaches only the calling repository, for one job,
with the workflow's permissions. A personal access token would hand over
everything it can reach, and with one GitHub may count private contributions that
your profile hides, so keep the default.

The Action runs a binary only after GitHub's attestation shows this
repository's release workflow built it from the version's tag.
