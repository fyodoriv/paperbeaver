# shellcheck shell=bash
# The Node versions the web page needs. Source it; do not run it.
# Build: web/package.json "engines", from Vite. Unit tests: from jsdom, which asks for more.
SITE=https://fyodoriv.github.io/paperbeaver/

# node_is MAJOR MINOR PATCH : the Node on PATH is in that major, at that release or later.
node_is() {
  local v major minor patch
  v="$(node --version 2>/dev/null)"
  IFS=. read -r major minor patch <<<"${v#v}"
  [ "$major" = "$1" ] && { [ "$minor" -gt "$2" ] || { [ "$minor" -eq "$2" ] && [ "${patch%%-*}" -ge "$3" ]; }; }
}
node_major() { local v; v="$(node --version 2>/dev/null)"; v="${v#v}"; echo "${v%%.*}"; }

# ^20.19.0 || >=22.12.0
node_builds_page() { node_is 20 19 0 || node_is 22 12 0 || [ "$(node_major)" -gt 22 ] 2>/dev/null; }
# ^22.22.2 || ^24.15.0 || >=26.0.0
node_runs_tests() { node_is 22 22 2 || node_is 24 15 0 || [ "$(node_major)" -ge 26 ] 2>/dev/null; }

# Also for a Node that prints no version, as a version manager with no version set does.
old_node_message() {
  local v what fix="Update Node (brew upgrade node)"
  v="$(node --version 2>/dev/null)" || true
  what="Node $v is too old to build the web page."
  if [ -z "$v" ]; then what="Node did not report a version, so the web page cannot be built." fix="Check that 'node --version' works"; fi
  echo "$what It needs 20.19 or newer in the 20 line, or 22.12 or newer."
  echo "$fix, or use the page at $SITE. The tracker needs no Node."
}
