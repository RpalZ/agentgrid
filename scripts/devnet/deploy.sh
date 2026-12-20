#!/usr/bin/env bash
# Deploys the escrow program to Solana Devnet from the spare laptop, checks the
# upgrade authority, then runs the scripted pass and fail jobs.
#   scripts/spare run 'bash scripts/devnet/deploy.sh'
set -euo pipefail
export PATH="$HOME/.local/share/solana/install/active_release/bin:$HOME/.cargo/bin:$HOME/.avm/bin:$PATH"
. "$HOME/.nvm/nvm.sh" >/dev/null
cd "$(dirname "$0")/../.."
DEPLOYER="${DEPLOYER:-$HOME/.config/solana/agentgrid-devnet.json}"
PROGRAM_KEY=target/deploy/agentgrid_escrow-keypair.json
PROGRAM_ID=$(solana-keygen pubkey "$PROGRAM_KEY")
AUTHORITY=$(solana-keygen pubkey "$DEPLOYER")

echo "program   $PROGRAM_ID"
echo "deployer  $AUTHORITY ($(solana balance "$AUTHORITY" -u devnet))"
anchor build
solana program deploy -u devnet --keypair "$DEPLOYER" --program-id "$PROGRAM_KEY" \
  target/deploy/agentgrid_escrow.so
SHOWN=$(solana program show "$PROGRAM_ID" -u devnet)
echo "$SHOWN"
echo "$SHOWN" | grep -q "Authority: $AUTHORITY" || { echo "upgrade authority is not the deployer" >&2; exit 1; }
cd scripts/devnet && node run-job.mjs "$DEPLOYER"
