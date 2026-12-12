#!/bin/sh
# Installs the template into a throwaway project and checks what it must keep.
set -eu
install=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)/install.sh
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
cd "$dir"
fail() { echo "ccgs test: $1" >&2; exit 1; }
commit() { git add -A && git -c commit.gpgsign=false -c user.name=t -c user.email=t@t commit -qm "$1"; }

git init -q
mkdir -p .claude docs
echo '# My game' > CLAUDE.md
echo mine > docs/CLAUDE.md
echo '{"model":"m","hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"mine"}]}]}}' > .claude/settings.json

sh "$install" >/dev/null
[ "$(cat docs/CLAUDE.md)" = mine ] || fail "a project file was overwritten"
[ "$(head -1 CLAUDE.md)" = '# My game' ] || fail "CLAUDE.md lost its content"
jq -e '.model == "m" and .statusLine == null and .hooks.PreToolUse[0].hooks[0].command == "mine"
    and (.hooks.SessionStart | length > 0)' .claude/settings.json >/dev/null || fail "settings.json was not merged"
commit a

sh "$install" >/dev/null
[ -z "$(git status --porcelain)" ] || fail "a second install changed something"

echo edit >> .claude/agents/producer.md
if sh "$install" --update >/dev/null 2>&1; then fail "--update replaced an uncommitted edit"; fi
commit b
echo pref >> .claude/docs/technical-preferences.md
sh "$install" --update >/dev/null
! grep -qx edit .claude/agents/producer.md || fail "--update left a stale framework file"
grep -qx pref .claude/docs/technical-preferences.md || fail "--update lost the project's preferences"
echo "ccgs test: ok"
