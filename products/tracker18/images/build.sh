#!/usr/bin/env bash
# build.sh — builds every image definition that sits in a folder beside it, into the store of the
# container runtime that answers at one socket.
# Version: 1.0.0 — first version: one command that builds every images/*/Dockerfile through the
# Engine API.
#
# WHY THIS EXISTS
# The end-to-end suite runs each browser from an image it never builds itself, so a person builds
# the images once, with this command, and again to catch up with a vendor's release. The command
# holds no image name, base or install step: each definition names its own image on one comment
# line, so replacing a browser, a base or a name changes that definition and nothing here.
#
# WHY IT SPEAKS THE ENGINE API WITH curl
# A runtime client follows its own selected context, and so can build into a runtime other than the
# one the suite later runs against. This command reaches one socket only, the one DOCKER_HOST names
# or /var/run/docker.sock, and uses no runtime client, so a Mac with a Podman machine and nothing
# else installed can run it. curl is the one collaborator, reached through BUILD_CURL so a test
# harness could hand in another. Every call passes --disable first so no .curlrc adds options.
#
# WHY THE VERDICT IS THE IMAGE ID
# The engine moves an image's name only when every step of its build passes, so a build succeeded
# exactly when the name now names an image ID it did not name before. The stream's wording differs
# between runtimes, so the stream supplies progress and the last error text, and nothing else.
#
# WHY NO CACHE
# A cached layer would keep yesterday's browser, so every build runs every step.
#
# USAGE
#   images/build.sh
#
# Takes no argument and works from any working directory. DOCKER_HOST, when set and not empty, is
# either unix:// followed by an absolute path, or an absolute path alone; otherwise the socket is
# /var/run/docker.sock. Exits 0 when every definition found was built, and 1 otherwise.

set -euo pipefail

NAME="build.sh"
CURL="${BUILD_CURL:-curl}"
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
DEFAULT_SOCKET="/var/run/docker.sock"
IMAGE_NAME_MARKER="# tracker18-image:"
PING_CONNECT_SECONDS=5
PING_TOTAL_SECONDS=10
CONNECT_SECONDS=5
LOOKUP_TOTAL_SECONDS=30
ENGINE_HOST="http://engine"

die() { echo "$NAME: $*" >&2; exit 1; }

# --- the socket ---
docker_host="${DOCKER_HOST:-}"
socket_names="the socket DOCKER_HOST names"
case "$docker_host" in
  "")
    socket_path="$DEFAULT_SOCKET"
    socket_names="the socket used when DOCKER_HOST is empty or not set"
    ;;
  unix:///*) socket_path="${docker_host#unix://}" ;;
  /*) socket_path="$docker_host" ;;
  *)
    die "DOCKER_HOST is set to '$docker_host', which isn't a form the build command reads. Nothing was built, and no image was changed. Set DOCKER_HOST to the full path of your runtime's socket, with or without unix:// before it."
    ;;
esac

# --- the definitions ---
definitions=""
for definition in "$SCRIPT_DIR"/*/Dockerfile; do
  [ -f "$definition" ] && definitions="${definitions}${definition}"$'\n'
done
[ -n "$definitions" ] || die "The build command found no build definition in the folders inside $SCRIPT_DIR. Nothing was built, and no image was changed."

# --- one call to the engine, over the one socket ---
engine() {
  "$CURL" --disable --noproxy '*' --unix-socket "$socket_path" --connect-timeout "$CONNECT_SECONDS" "$@"
}

# --- is a runtime there ---
ping_reply="$(engine --connect-timeout "$PING_CONNECT_SECONDS" --max-time "$PING_TOTAL_SECONDS" --silent "$ENGINE_HOST/_ping" 2>/dev/null || true)"
if [ "$ping_reply" != "OK" ]; then
  if [ -z "$docker_host" ]; then
    die "No container runtime answered at $socket_path, $socket_names. Nothing was built, and no image was changed. Start your container runtime, or set DOCKER_HOST to the full path of its socket."
  fi
  die "No container runtime answered at $socket_path, $socket_names. Nothing was built, and no image was changed. Start the container runtime that offers that socket, or set DOCKER_HOST to the full path of your runtime's socket."
fi

work_dir="$(mktemp -d)"
trap 'rm -rf "$work_dir"' EXIT

# The image ID the name names now, or nothing when no image holds the name. grep -o is one match
# per line, so the first "Id" is the image's own and never one nested in its configuration.
image_id() {
  local body
  body="$(engine --silent --fail --max-time "$LOOKUP_TOTAL_SECONDS" "$ENGINE_HOST/images/$1/json" 2>/dev/null || true)"
  printf '%s' "$body" | grep -o '"Id": *"[^"]*"' | sed -n '1s/.*"\([^"]*\)"$/\1/p' || true
}

summary=""
failed=0

note_failure() {
  failed=1
  summary="${summary}$NAME: $1"$'\n'
}

build_one() {
  local definition="$1" image_lines image_count image before after context stream last_error
  image_count="$(grep -c "^$IMAGE_NAME_MARKER" "$definition" || true)"
  if [ "$image_count" = "0" ]; then
    note_failure "The build definition at $definition names no image, so it wasn't built. Give it one line that starts '$IMAGE_NAME_MARKER' followed by the image's name and tag."
    return 0
  fi
  if [ "$image_count" != "1" ]; then
    note_failure "The build definition at $definition has more than one line that starts '$IMAGE_NAME_MARKER', so it wasn't built. Keep one of those lines and remove the others."
    return 0
  fi
  image_lines="$(grep "^$IMAGE_NAME_MARKER" "$definition")"
  image="$(printf '%s' "${image_lines#"$IMAGE_NAME_MARKER"}" | sed 's/^[[:space:]]*//; s/[[:space:]]*$//')"

  before="$(image_id "$image")"
  context="$work_dir/context-$$-$RANDOM.tar"
  stream="$work_dir/stream-$$-$RANDOM.txt"
  COPYFILE_DISABLE=1 tar -cf "$context" -C "$(dirname "$definition")" Dockerfile

  # The pipeline's own status is not read: the verdict is the image ID below.
  engine --silent --show-error --no-buffer \
    -H 'Content-Type: application/x-tar' --data-binary "@$context" \
    "$ENGINE_HOST/build?t=$image&nocache=1&rm=1&forcerm=1" \
    | tee "$stream" \
    | sed -n 's/^{"stream":"\(.*\)"}[[:space:]]*$/  \1/p' \
    | sed -e 's/\\r//g' -e 's/\\n$//' -e 's/\\n/\
  /g' >&2 || true

  after="$(image_id "$image")"
  if [ -n "$after" ] && [ "$after" != "$before" ]; then
    echo "The image $image is built and stored in the container runtime at $socket_path."
    return 0
  fi

  if [ -n "$before" ]; then
    echo "$NAME: The image $image wasn't built, and the image already stored under that name is kept." >&2
  else
    echo "$NAME: The image $image wasn't built, and no image is stored under that name." >&2
  fi
  last_error="$(sed -n 's/.*"error":"\(.*\)"}[[:space:]]*$/\1/p' "$stream" | tail -n 1 \
    | sed -e 's/\\n$//' -e 's/\\"/"/g' -e 's/\\u0026/\&/g' -e 's/\\u003c/</g' -e 's/\\u003e/>/g')"
  [ -z "$last_error" ] || echo "$last_error" >&2
  note_failure "The image $image wasn't built."
}

# --- the builds, one after the other, every one attempted ---
while IFS= read -r definition; do
  [ -n "$definition" ] || continue
  build_one "$definition"
done <<EOF
$definitions
EOF

printf '%s' "$summary" >&2
exit "$failed"
