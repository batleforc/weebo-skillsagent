#!/bin/sh
# Copies the vendored Claude Code Game Studios template into the project in the
# current directory. Run by wska ([installers.ccgs] in vendor.toml).
#
#   install.sh            adds what is missing, never overwrites a file
#   install.sh --update   also replaces the framework files under .claude/
#
# settings.json is merged, CLAUDE.md and .gitignore get one block appended, and
# everything outside .claude/ belongs to the project once created.
set -eu

src=$(CDPATH='' cd -- "$(dirname -- "$0")/upstream" && pwd)
update=0
[ "${1:-}" = "--update" ] && update=1

command -v jq >/dev/null || { echo "ccgs: jq is required to merge .claude/settings.json" >&2; exit 1; }
if [ -f .claude/settings.json ] && ! jq -e 'type == "object"' .claude/settings.json >/dev/null 2>&1; then
    echo "ccgs: .claude/settings.json is not a JSON object, nothing was changed" >&2
    exit 1
fi

framework="agents docs engines genres hooks rules scripts skills"

if [ "$update" = 1 ]; then
    # Committed customisations can be recovered from git, uncommitted ones cannot.
    for d in $framework; do
        (cd "$src/claude" && find "$d" -type f) | while IFS= read -r f; do
            [ ! -f ".claude/$f" ] || cmp -s "$src/claude/$f" ".claude/$f" || printf '%s\n' ".claude/$f"
        done
    done | grep -vx '.claude/docs/technical-preferences.md' > .claude/.ccgs-stale || true
    dirty=$(while IFS= read -r f; do git status --porcelain --ignored -- "$f" 2>/dev/null || echo "?? $f"; done < .claude/.ccgs-stale)
    rm -f .claude/.ccgs-stale
    if [ -n "$dirty" ]; then
        printf 'ccgs: commit these files first, the update replaces them:\n%s\n' "$dirty" >&2
        exit 1
    fi
fi

# copy <source dir> <destination dir> <replace: 0|1>
copy() {
    (cd "$1" && find . -type f) | while IFS= read -r f; do
        dest="$2/${f#./}"
        if [ -e "$dest" ] && [ "$3" = 0 ]; then continue; fi
        mkdir -p "$(dirname "$dest")"
        cp "$1/${f#./}" "$dest"
    done
}

mkdir -p .claude
prefs=.claude/docs/technical-preferences.md
[ ! -f "$prefs" ] || cp "$prefs" .claude/.ccgs-prefs
for d in $framework; do copy "$src/claude/$d" ".claude/$d" "$update"; done
[ ! -f .claude/.ccgs-prefs ] || mv .claude/.ccgs-prefs "$prefs"
cp "$src/LICENSE" .claude/CCGS-LICENSE

for d in docs design production src; do copy "$src/$d" "$d" 0; done
[ -e project.yaml ] || cp "$src/project.yaml" project.yaml
[ -e .worktreeinclude ] || cp "$src/worktreeinclude" .worktreeinclude

if [ ! -e CLAUDE.md ]; then
    cp "$src/CLAUDE.template.md" CLAUDE.md
elif ! grep -q '^# Claude Code Game Studios' CLAUDE.md; then
    { echo; cat "$src/CLAUDE.template.md"; } >> CLAUDE.md
fi

if ! grep -qsxF '# Claude Code Game Studios' .gitignore; then
    cat >> .gitignore <<'EOF'

# Claude Code Game Studios
.claude/settings.local.json
.claude/agent-memory/
.claude/worktrees/
CLAUDE.local.md
project.local.yaml
production/session-logs/
production/session-state/
.scratch/
EOF
fi

# The project's own values win; upstream's hooks are recognised by the `# <#`
# every one of them carries, and replaced. Its statusLine is dropped: it would
# hide the user's own (weebo-hud).
[ -f .claude/settings.json ] || echo '{}' > .claude/settings.json
jq --slurpfile t "$src/claude/settings.json" '
    . as $mine | ($t[0] | del(.statusLine)) as $ccgs
    | def ours: map(select([.hooks[]?.command // ""] | any(contains("# <#")) | not));
      def union($a; $b): $a + ($b - $a);
      ($ccgs * $mine)
    | .permissions.allow = union($mine.permissions.allow // []; $ccgs.permissions.allow)
    | .permissions.deny = union($mine.permissions.deny // []; $ccgs.permissions.deny)
    | .hooks = reduce ($ccgs.hooks | keys_unsorted[]) as $e
        ($mine.hooks // {}; .[$e] = ((.[$e] // []) | ours) + $ccgs.hooks[$e])
' .claude/settings.json > .claude/settings.json.ccgs-tmp
mv .claude/settings.json.ccgs-tmp .claude/settings.json

echo "ccgs: $(sed -n 's/^UPDATE_CHECK_VERSION="\(.*\)"/\1/p' .claude/hooks/update-check.sh) installed; start a new session and run /start"
