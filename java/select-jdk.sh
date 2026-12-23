#!/usr/bin/env bash
# Select an installed JDK with the final Foreign Function and Memory API.
set -euo pipefail
for variable in $(compgen -v JAVA_HOME); do
  candidate=${!variable}
  [ -x "$candidate/bin/javac" ] || continue
  version=$("$candidate/bin/javac" -version 2>&1)
  version=${version#javac }
  major=${version%%.*}
  if [[ "$major" =~ ^[0-9]+$ ]] && [ "$major" -ge 22 ]; then
    printf '%s\n' "$candidate/bin" >> "$GITHUB_PATH"
    printf 'JAVA_HOME=%s\n' "$candidate" >> "$GITHUB_ENV"
    printf 'Selected %s\n' "$version"
    exit 0
  fi
done
printf 'ERROR: Java 22 or newer is required; no suitable JAVA_HOME is installed on this runner.\n' >&2
exit 1
