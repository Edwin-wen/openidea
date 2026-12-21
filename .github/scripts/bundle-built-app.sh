#!/usr/bin/env bash
set -euo pipefail

# tauri-action invokes its runner with "build" and the target arguments.
# Compile in the preceding step, before the signing environment is available.
if [[ "${1:-}" != build ]]; then
  exit 2
fi
shift

# Keep the bundler's complete output in the job log, and surface its last lines as annotations
# so fork maintainers can diagnose a failed cross-platform bundle from the API as well.
log="${RUNNER_TEMP:-/tmp}/openidea-bundle.log"
set +e
pnpm exec tauri bundle "$@" 2>&1 | tee "$log"
status=${PIPESTATUS[0]}
set -e
if (( status != 0 )); then
  echo "::error title=OpenIDEA bundle failed::pnpm exec tauri bundle $* exited with status $status"
  while IFS= read -r line; do
    line=${line//%/%25}
    line=${line//$'\r'/%0D}
    [[ -n "$line" ]] && echo "::error::$line"
  done < <(tail -n 40 "$log")
fi
exit "$status"
