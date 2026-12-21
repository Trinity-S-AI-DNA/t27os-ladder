#!/usr/bin/env bash
# publish-via-relay.sh — push the working branch to the VPS relay repo,
# then (if the VPS has GitHub access) on to GitHub. Never pushes main.
#
# Run this from your own terminal on the Mac:
#   bash ~/t27os-ladder/scripts/publish-via-relay.sh
#
# Why: GitHub DNS is broken on this Mac (measured 2026-12-21), while SSH to
# the VPS works from a normal terminal session.
set -euo pipefail
cd "$(dirname "$0")/.."

BRANCH="revert/spec-keypool-8"
VPS="symbiotic-team2"
RELAY_PATH="relay/t27os-ladder-relay.git"
GH_REPO="Trinity-S-AI-DNA/t27os-ladder"

echo "=== 1. Relay repo on the VPS ==="
ssh "$VPS" "mkdir -p ~/relay && (test -d ~/$RELAY_PATH || git init --bare ~/$RELAY_PATH) && echo relay-ok"

echo "=== 2. Push the branch to the relay (not main) ==="
git remote get-url relay >/dev/null 2>&1 \
  || git remote add relay "$VPS:$RELAY_PATH"
git push relay "$BRANCH"
echo "branch pushed to relay: $BRANCH"

echo "=== 3. Optional: push from the VPS to GitHub ==="
if ssh "$VPS" "git ls-remote https://github.com/$GH_REPO.git HEAD >/dev/null 2>&1"; then
  ssh "$VPS" "cd ~/$RELAY_PATH && (git remote get-url origin >/dev/null 2>&1 || git remote add origin https://github.com/$GH_REPO.git) && git push origin $BRANCH"
  echo "branch pushed to GitHub from the VPS"
  echo "Open the PR: https://github.com/$GH_REPO/pull/new/$BRANCH"
else
  echo "VPS has no GitHub access either; the branch lives on the relay for now."
  echo "Other computers can fetch it:"
  echo "  git fetch $VPS:~/$RELAY_PATH $BRANCH:$BRANCH"
fi
