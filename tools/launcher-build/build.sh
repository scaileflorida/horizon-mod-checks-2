#!/usr/bin/env bash
# Builds native mods the way a player's launcher does: Horizon's own launcher compiles them against
# the prebuilt game of our saved build. It catches what a type-check inside the game's source can't,
# such as a patched function that calls something private.
#
#   LAUNCHER=path/to/horizon-launcher SDK_BASE=folder/with/sdk-<commit> SOURCE=horizon/checkout \
#     tools/launcher-build/build.sh WORK MOD.hmod...
#
# WORK is kept between runs, so later builds are quick. SOURCE is a git checkout that has the commit.
# The server engine with the mods in it ends up in WORK/engine.
set -euo pipefail
: "${LAUNCHER:?}" "${SDK_BASE:?}" "${SOURCE:?}"
work=$(mkdir -p "$1" && realpath "$1"); shift
# The Horizon the mods are made for: SDK_BASE can hold a newer one too.
commit=$(unzip -p "$1" horizon-mod.toml | sed -n 's/^horizon = "\(.*\)"/\1/p')
[ -d "$SDK_BASE/sdk-$commit" ] || { echo "no sdk-$commit in $SDK_BASE" >&2; exit 1; }
data=$work/launcher
# The launcher would keep the server of every version of every mod, 1.5 GB each.
rm -rf "$work"/{mods,engine} "$data"/versions "$data"/native/server-builds
mkdir -p "$work"/{home,data,config,trash,mods} "$data"/versions/{base,native-ours}
for mod in "$@"; do unzip -q "$mod" -d "$work/mods/$(basename "$mod" .hmod)"; done

source=$data/native/source/$commit
if [ ! -f "$source/.horizon-revision" ]; then
  mkdir -p "$source"
  git -C "$SOURCE" archive "$commit" | tar -x -C "$source"
  find "$source" -type l -delete
  printf '%s' "$commit" > "$source/.horizon-revision"
fi


# An empty marker stands in for the prepared Minecraft files, as in Horizon's own build check: this
# only compiles, and the result needs a real prepared copy to run.
resources=$data/versions/base/.local/horizon-client/26.4.1
mkdir -p "$resources"
echo '{}' > "$resources/horizon-resources.json"
touch "$data"/versions/{base,native-ours}/.installed
printf '{"base": "base", "horizon": "%s", "target": "server"}\n' "$commit" > "$data/versions/native-ours/native-mods.json"

# Only the launcher sees our copy of Horizon's site: the mod tool wants today's list, and gets it from the real one.
grep -v ' dl.playhorizon.dev$' /etc/hosts > "$work/hosts.before"; cp "$work/hosts.before" "$work/hosts.ours"; echo "127.0.0.1 dl.playhorizon.dev" >> "$work/hosts.ours"
sudo cp "$work/hosts.ours" /etc/hosts; trap 'sudo cp "$work/hosts.before" /etc/hosts' EXIT
env HORIZON_HOME="$work/home" HORIZON_LAUNCHER_HOME="$data" XDG_DATA_HOME="$work/data" \
  XDG_CONFIG_HOME="$work/config" HORIZON_LAUNCHER_TRASH="$work/trash" HORIZON_LAUNCHER_NO_SELF_UPDATE=1 \
  HORIZON_NO_AUDIO=1 HORIZON_SDK_BASE="$(realpath "$SDK_BASE")" \
  "$LAUNCHER" native-build "$work/mods" --server-output "$work/engine" --version native-ours \
  --profile optimized --trust-native-code
