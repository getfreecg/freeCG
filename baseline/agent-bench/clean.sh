#!/bin/bash
# Copyright 2026 NotoriousPyro
#
# Use of this source code is governed by an MIT-style
# license that can be found in the LICENSE file or at
# https://opensource.org/licenses/MIT.

# clean.sh CONFIG RULES COMMAND...: run Codex or Vibe under Linux without the rules, settings,
# plugins and other projects of the user. They are hidden from this process only and the
# login stays. CONFIG takes the place of ~/.vibe/config.toml, and RULES that of AGENTS.md in the
# folder of the agent. Both can be /dev/null.
#
# The agent can run any command, so it can write only to the working directory of the test,
# two folders above the clone, to a /tmp of its own and to its own settings folder. Whatever
# it starts ends with it. An agent once installed packages into the account of the user.
if [ -z "$FREECG_BENCH_INSIDE" ]; then
  FREECG_BENCH_INSIDE=1 exec unshare --map-current-user --keep-caps -m --pid --fork --kill-child --mount-proc bash "$0" "$@"
fi
set -e
unset FREECG_BENCH_INSIDE
config=$1 rules=$2; shift 2
for folder in ~/src ~/.agents ~/.codex/plugins ~/.vibe/plugin-data; do
  [ -d "$folder" ] && mount -t tmpfs none "$folder"
done
for file in ~/.vibe/hooks.toml ~/.codex/config.toml; do
  [ -e "$file" ] && mount --bind /dev/null "$(readlink -f "$file")"
done
[ -e ~/.vibe/config.toml ] && mount --bind "$config" "$(readlink -f ~/.vibe/config.toml)"
for file in ~/.vibe/AGENTS.md ~/.codex/AGENTS.md; do
  [ -L "$file" ] || [ -e "$file" ] || { echo "$file must exist, it can be empty" >&2; exit 1; }
  target=$(readlink -m "$file")
  case $target in
    # A link into a folder that is hidden now.
    ~/.agents/*|~/src/*) cat "$rules" > "$target" ;;
    *) mount --bind "$rules" "$target" ;;
  esac
  cmp -s "$file" "$rules" || [ ! -s "$file" ] || { echo "$file is not hidden" >&2; exit 1; }
done
keep=("$(readlink -f ../..)")
for folder in ~/.codex ~/.vibe; do
  [ -d "$folder" ] && keep+=("$(readlink -f "$folder")")
done
for folder in "${keep[@]}"; do mount --rbind "$folder" "$folder"; done
mount -t tmpfs none /tmp
while read -r _ _ _ _ point options _; do
  for folder in "${keep[@]}" /tmp /dev /proc; do
    [[ $point == "$folder" || $point == "$folder"/* ]] && continue 2
  done
  # The kernel wants the flags that the mount has already.
  flags=$(tr , '\n' <<< "$options" | grep -xE 'nosuid|nodev|noexec|noatime|nodiratime|relatime' | paste -sd,)
  mount -o "remount,bind,ro${flags:+,$flags}" "$(printf %b "$point")" 2>/dev/null || true
done < <(cat /proc/self/mountinfo)
if touch ~/.freecg-bench 2>/dev/null; then echo "the home folder is not read-only" >&2; exit 1; fi
cd "$PWD"
exec setpriv --ambient-caps -all --inh-caps -all "$@"
