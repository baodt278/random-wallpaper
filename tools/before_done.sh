#!/bin/bash
# Claude Code runs this when the AI is about to say it is done (see .claude/settings.json).
# If something changed and ./check.sh fails, the AI gets the last lines back and has to go on.
# One time only per answer, so that a check that cannot run on this computer never locks anyone in.
grep -q '"stop_hook_active": *true' && exit 0
cd "$(dirname "$(realpath "$0")")/.." || exit 0
[ -n "$(git status --porcelain 2>/dev/null)" ] || exit 0
out="$(./check.sh 2>&1)" && exit 0
{ echo "./check.sh failed. Fix the code, not the check. If it cannot run here, say so."; tail -n 25 <<< "$out"; } >&2
exit 2
