#!/usr/bin/env bash
# install.sh — Portable DSH + GODMODE installation script
# This script sets up DSH with the GODMODE overlay on a target machine.
# It is designed to be run on each node (Mac, WSL2, VPS) sequentially.
#
# Security: Never copy secrets between nodes. All keys must be entered per-node
# from the node's keychain or a local .env with 600 permissions.
#
# Prerequisites: DSH 0.2.3-alpha.4 must be installed, and this script must
# run on a machine with 127.0.0.1 port 3080 available.

set -euo pipefail

DSH_HOME="${DSH_HOME:-$HOME/.dsh}"
PROFILE="web"
PATCH_DIR="$(cd "$(dirname "$0")/.." && pwd)"

echo "=== DSH + GODMODE Portable Installer ==="
echo "Working directory: $PATCH_DIR"
echo ""

# Step 0: Backup existing DSH state
echo "[0/7] Backing up existing DSH state..."
if [ -d "$DSH_HOME" ]; then
    backup_dir="$DSH_HOME/.bak-$(date +%Y%m%d-%H%M%S)"
    cp -a "$DSH_HOME" "$backup_dir"
    echo "  Backup created at: $backup_dir"
else
    echo "  No existing DSH home found; skipping backup."
fi

# Step 1: Create profile directory structure
echo "[1/7] Setting up profile directory..."
mkdir -p "$DSH_HOME/profiles/$PROFILE"

# Step 2: Copy core configuration files
echo "[2/7] Copying core configuration..."
cp -f "$PATCH_DIR/config/AGENTS.md" "$DSH_HOME/AGENTS.md"
cp -f "$PATCH_DIR/config/.credentials.yaml" "$DSH_HOME/.credentials.yaml"
cp -f "$PATCH_DIR/config/render-local.env" "$DSH_HOME/render-local.env"
cp -f "$PATCH_DIR/config/cordis.patch.yml" "$DSH_HOME/profiles/$PROFILE/cordis.patch.yml"
cp -f "$PATCH_DIR/config/package.json" "$DSH_HOME/profiles/$PROFILE/package.json"
cp -f "$PATCH_DIR/config/pnpm-lock.yaml" "$DSH_HOME/profiles/$PROFILE/pnpm-lock.yaml"

# Step 3: Copy skills
echo "[3/7] Installing skills..."
mkdir -p "$DSH_HOME/skills"
cp -r -f "$PATCH_DIR/skills/"* "$DSH_HOME/skills/" 2>/dev/null || true
echo "  Skills copied from: $PATCH_DIR/skills/"

# Step 4: Apply GODMODE overlay
echo "[4/7] Applying GODMODE overlay..."
if [ -f "$PATCH_DIR/config/t27-godmode.patch.yml" ]; then
    echo "  Applying t27-godmode.patch.yml..."
    dsh --profile "$PROFILE" --patch "$PATCH_DIR/config/t27-godmode.patch.yml" "$PROFILE"
else
    echo "  WARNING: t27-godmode.patch.yml not found; skipping GODMODE overlay."
fi

# Step 5: Set up environment variable references (no values)
echo "[5/7] Configuring environment variable references..."
# render-local.env provides the variable names; values are per-node
if [ -f "$DSH_HOME/render-local.env" ]; then
    echo "  render-local.env present — owner to populate keys per-node."
    echo "  Ensure 600 permissions: chmod 600 $DSH_HOME/render-local.env"
fi

# Step 6: Verify no secret leakage
echo "[6/7] Verifying no secrets leak..."
SECRET_PATTERN='sk-|token=|api[_-]?key=|BEGIN .*PRIVATE'
if grep -rniE "$SECRET_PATTERN" "$DSH_HOME" --include='*.yaml' --include='*.yml' --include='*.md' --include='*.json' --include='*.toml' --include='*.sh' 2>/dev/null | grep -v '^\*\*REDACTED\*\*' | grep -v 'example'; then
    echo "  WARNING: Potential secrets detected! Review the output above."
    grep -rniE "$SECRET_PATTERN" "$DSH_HOME" --include='*.yaml' --include='*.yml' --include='*.md' --include='*.json' --include='*.toml' --include='*.sh' 2>/dev/null | grep -v '^\*\*REDACTED\*\*' | grep -v 'example'
    exit 1
else
    echo "  No secrets detected. Configuration is clean."
fi

# Step 7: Final verification
echo "[7/7] Final verification..."
dsh --version 2>/dev/null || echo "  NOTE: dsh version check exit code may vary"

echo ""
echo "=== Installation Complete ==="
echo "DSH profile: $PROFILE"
echo "GODMODE overlay applied (if patch available)"
echo "Configuration located at: $DSH_HOME"
echo "Review render-local.env and populate per-node keys from keychain/.env with 600 permissions."
echo "External access via: ssh -L 3080:127.0.0.1:3080 <host>"
echo "Web UI: http://127.0.0.1:3080/?token=<token-from-dsh-web.log>"
