#!/usr/bin/env bash
# A header for the script.

# shellcheck disable=SC2034
set -euo pipefail # strict mode

PORT=8080 # must stay below 10000
NAME="sample" # name
MODE=fast # unquoted
RETRIES=(1 2 3) # array
sleep 5 # seconds

# never run as root:
# the files end up unreadable
if [[ "$(id -u)" == 0 ]]; then # check
  exit 1
fi

cat <<TEXT
# not a comment
TEXT
echo "# not a comment" "${NAME#s}" "$#" # but this is

# one
# two
# three
case "$MODE" in
  fast) ;; # quick
  # TODO(#3): do not drop
  # TODO raise
  *) ;;
esac
