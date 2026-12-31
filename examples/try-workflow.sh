#!/usr/bin/env bash
# Tries the shell steps of profile-workflow.yml, read from the workflow itself, on a
# temporary repository, with a stand-in for the Action between them:
#   bash examples/try-workflow.sh
set -euo pipefail

workflow="$(cd "$(dirname "$0")" && pwd)/profile-workflow.yml"
temp=$(mktemp -d)
trap 'cd /; rm -rf "$temp"' EXIT
# Nothing of whoever runs this counts: no repository, no name, no hooks, no ignored files.
unset "${!GIT_@}"
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export RUNNER_TEMP="$temp/runner"

# Each `run: |` becomes a file, step-1 and so on.
awk -v out="$temp/step-" '
  { indent = match($0, /[^ ]/) - 1 }
  reading && (indent < 0 || indent > key) { print substr($0, key + 3) > file; next }
  { reading = 0 }
  /^ *run: \|$/ { reading = 1; key = indent; steps++; file = out steps }
' "$workflow"
if [ ! -s "$temp/step-3" ] || [ -e "$temp/step-4" ]; then
  echo "$workflow no longer has three shell steps; change this script with it" >&2
  exit 1
fi

# Runs a step the way GitHub does for `shell: bash`.
step() {
  bash --noprofile --norc -eo pipefail "$temp/step-$1"
}

# A new runner with a new checkout.
checkout() {
  cd "$temp"
  rm -rf runner work
  mkdir runner
  git clone --quiet --depth 1 "$url" work
  cd work
}

# What the Action leaves in out/: run NUMBER, PICTURES. Places that are there stay, and so does
# the whole dungeon.json when GitHub is DOWN.
draw() {
  local places
  mkdir -p out
  if [ -z "${DOWN:-}" ]; then
    places=$(head -n 1 out/dungeon.json 2> /dev/null || echo "places of run $1")
    printf '%s\n' "$places" "read by run $1" > out/dungeon.json
  fi
  for picture in "${@:2}"; do
    echo "GIF89a of run $1" > "out/$picture"
  done
}

expect() {
  if [ "$2" != "$3" ]; then
    printf 'FAILED: %s\n--- expected\n%s\n--- found\n%s\n' "$1" "$3" "$2" >&2
    exit 1
  fi
  echo "ok: $1"
}

# Git as the person of the profile.
person() {
  git -c user.name=someone -c user.email=someone@example.com "$@"
}

# The whole workflow: run NUMBER, PICTURES. Only out/ is its own to change.
run() {
  checkout
  # actions/checkout leaves main in FETCH_HEAD, which a first run must not publish.
  git fetch --quiet --depth 1 origin main
  step 1
  draw "$@"
  step 2
  expect "run $1 leaves the checkout as it was" \
    "$(git status --porcelain -- . ':!out'; git diff --cached --name-only; git branch --format='%(refname:short)'; git rev-parse HEAD)" \
    "main
$main"
  expect "run $1 pushes no other branch, and leaves main alone" \
    "$(git -C "$origin" for-each-ref --format='%(refname)'; git -C "$origin" rev-parse main)" \
    "refs/heads/dungeon
refs/heads/main
$main"
}

# A branch dungeon that somebody else made stays, and the run says what to do: refused WHAT.
refused() {
  local refs
  refs=$(git -C "$origin" for-each-ref)
  checkout
  if step 1 > "$temp/said"; then
    draw 0 dungeon.gif
    step 2
  fi
  expect "$1 is left as it was" "$(git -C "$origin" for-each-ref)" "$refs"
  expect "$1 comes with a remedy" "$(grep -c '^::error.*Rename' "$temp/said")" 1
}

published() {
  git -C "$origin" show "dungeon:$1"
}

git init --quiet --initial-branch main "$temp/profile"
cd "$temp/profile"
echo "# Hello" > README.md
# Whoever ignores the pictures on main still gets them on their own branch.
printf '/out/\n*.gif\n' > .gitignore
git add --all
person commit --quiet --message "a profile"
main=$(git rev-parse HEAD)
git clone --quiet --bare . "$temp/origin.git"
# As git writes it, which on Windows is not how Bash does.
origin=$(git -C "$temp/origin.git" rev-parse --absolute-git-dir)
url="file://$origin"

run 1 dungeon.gif week.gif
expect "the first run publishes everything" "$(git -C "$origin" ls-tree --name-only dungeon)" \
  "dungeon.gif
dungeon.json
week.gif"

run 2 dungeon.gif
expect "the places are kept" "$(published dungeon.json)" "places of run 1
read by run 2"
expect "the picture is the new one" "$(published dungeon.gif)" "GIF89a of run 2"
expect "a picture that was not drawn stays" "$(published week.gif)" "GIF89a of run 1"
expect "nothing else is published" "$(git -C "$origin" ls-tree --name-only dungeon)" \
  "dungeon.gif
dungeon.json
week.gif"
expect "the branch has one commit" "$(git -C "$origin" rev-list --count dungeon)" 1

# The last step comes after the one that publishes, and has the word of the Action.
expect "the last step reads what the Action says" \
  "$(grep -A 99 'uses: exdsgift/git-dungeon@' "$workflow" | grep -o 'id: game$\|git push\|OLD: .*')" \
  'id: game
git push
OLD: ${{ steps.game.outputs.old }}'
# An older Action says nothing.
for old in false ""; do
  expect "a profile that is not old is no failure (${old:-nothing})" "$(OLD=$old step 3 2>&1)" ""
done
if OLD=true step 3 > "$temp/said"; then
  echo "FAILED: a profile that is too old passes in silence" >&2
  exit 1
fi
expect "a profile that is too old fails and says so" "$(grep -c '^::error.*7 days' "$temp/said")" 1

# The pictures of the branch, with what is in them.
pictures() {
  git -C "$origin" ls-tree dungeon | grep -v 'dungeon\.json$'
}

before=$(pictures)
run 3
expect "without a new picture the last ones stay" "$(pictures)" "$before"
expect "without a new picture the reading is published" "$(published dungeon.json)" \
  "places of run 1
read by run 3"

before=$(git -C "$origin" rev-parse "dungeon^{tree}")
DOWN=yes run 3
expect "without a picture nor GitHub nothing changes" \
  "$(git -C "$origin" rev-parse "dungeon^{tree}")" "$before"

run 4 Party.GIF
expect "a picture may have any name" "$(published Party.GIF)" "GIF89a of run 4"

# Somebody tried the program in the repository, and kept what it wrote.
cd "$temp/profile"
mkdir out
echo "GIF89a of long ago" > out/dungeon.gif
echo "places of long ago" > out/dungeon.json
echo "a note" > out/note.md
git add --force out
person commit --quiet --message "a try"
git push --quiet "$url" main
main=$(git rev-parse HEAD)
before=$(pictures)
run 5
expect "a picture kept on main is not one of today" "$(pictures)" "$before"
git -C "$origin" update-ref -d refs/heads/dungeon
run 6 dungeon.gif
expect "nothing kept on main is published" "$(git -C "$origin" ls-tree --name-only dungeon)" \
  "dungeon.gif
dungeon.json"
expect "nor are its places" "$(published dungeon.json)" "places of run 6
read by run 6"

git -C "$origin" update-ref -d refs/heads/dungeon
run 7
expect "a first run without a picture publishes the reading" \
  "$(git -C "$origin" ls-tree --name-only dungeon)" "dungeon.json"
run 8 dungeon.gif
expect "the next run goes on from it" "$(published dungeon.json)" "places of run 7
read by run 8"

before=$(git -C "$origin" rev-parse dungeon)
checkout
git remote set-url origin "$url-gone"
for number in 1 2; do
  if step "$number" 2> /dev/null; then
    echo "FAILED: step $number goes on without its remote" >&2
    exit 1
  fi
  echo "ok: step $number stops without its remote"
  draw 9 dungeon.gif
done
expect "a broken run publishes nothing" "$(git -C "$origin" rev-parse dungeon)" "$before"

theirs=$(person -C "$origin" commit-tree "dungeon^{tree}" -p dungeon -m "more")
git -C "$origin" update-ref refs/heads/dungeon "$theirs"
refused "a branch with a history"

theirs=$(person -C "$origin" commit-tree "main^{tree}" -m "a single commit")
git -C "$origin" update-ref refs/heads/dungeon "$theirs"
refused "a branch without a dungeon.json"

git -C "$origin" branch --force --move main dungeon
refused "a default branch called dungeon"
