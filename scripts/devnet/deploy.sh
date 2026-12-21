#!/usr/bin/env bash
# Deploys the escrow program to Solana Devnet from the spare laptop, checks the
# upgrade authority, then runs the scripted pass and fail jobs.
#   scripts/spare run 'bash scripts/devnet/deploy.sh'
#
# Devnet only deploys SBPF v3 programs (since SIMD-0500, Dec 2026), and
# `anchor build` (Anchor 1.1, platform-tools v1.52) makes v0. So the deploy
# build is `cargo build-sbf --arch v3` with platform-tools v1.58, and the deploy
# itself uses Solana CLI 4.5.1. The active CLI stays 3.1.10 so `anchor build`
# and the LiteSVM tests keep working. See docs/decisions.md, 2026-12-21.
set -euo pipefail
RELEASES="$HOME/.local/share/solana/install/releases"
BUILD_CLI="$RELEASES/3.1.10/solana-release/bin"
DEPLOY_CLI="$RELEASES/4.5.1/solana-release/bin"
PLATFORM_TOOLS="${PLATFORM_TOOLS:-v1.58}"
export PATH="$BUILD_CLI:$HOME/.cargo/bin:$HOME/.avm/bin:$PATH"
. "$HOME/.nvm/nvm.sh" >/dev/null
cd "$(dirname "$0")/../.."
DEPLOYER="${DEPLOYER:-$HOME/.config/solana/agentgrid-devnet.json}"
PROGRAM_KEY=target/deploy/agentgrid_escrow-keypair.json
SO=target/deploy-v3/agentgrid_escrow.so
PROGRAM_ID=$(solana-keygen pubkey "$PROGRAM_KEY")
AUTHORITY=$(solana-keygen pubkey "$DEPLOYER")
SOLANA="$DEPLOY_CLI/solana"

echo "program   $PROGRAM_ID"
echo "deployer  $AUTHORITY ($("$SOLANA" balance "$AUTHORITY" -u devnet))"
anchor build # IDL for the job script
(cd programs/agentgrid_escrow &&
  cargo build-sbf --tools-version "$PLATFORM_TOOLS" --arch v3 --sbf-out-dir ../../target/deploy-v3)
"$SOLANA" program deploy -u devnet --keypair "$DEPLOYER" --program-id "$PROGRAM_KEY" "$SO"
SHOWN=$("$SOLANA" program show "$PROGRAM_ID" -u devnet --keypair "$DEPLOYER")
echo "$SHOWN"
echo "$SHOWN" | grep -q "Authority: $AUTHORITY" || { echo "upgrade authority is not the deployer" >&2; exit 1; }
cd scripts/devnet && node run-job.mjs "$DEPLOYER"
