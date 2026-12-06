#!/bin/bash
# Deploy Poltergeist Ledger contract to Stellar Testnet
#
# Prerequisites:
# - stellar-cli installed: cargo install stellar-cli
# - Rust toolchain with wasm32-unknown-unknown target
# - Testnet account with XLM

set -e

echo "🚀 Poltergeist Ledger - Testnet Deployment"
echo "=========================================="
echo ""

# Configuration
NETWORK="testnet"
DEPLOYER_KEY_NAME="poltergeist-deployer"
CONTRACT_NAME="poltergeist-anchor-contract"

# Step 1: Build contract
echo "📦 Step 1: Building contract..."
stellar contract build
echo "✅ Contract built successfully"
echo ""

# Step 2: Check if deployer key exists
echo "🔑 Step 2: Checking deployer key..."
if stellar keys show $DEPLOYER_KEY_NAME --network $NETWORK 2>/dev/null; then
  echo "✅ Deployer key '$DEPLOYER_KEY_NAME' found"
  DEPLOYER_ADDRESS=$(stellar keys address $DEPLOYER_KEY_NAME --network $NETWORK)
  echo "   Address: $DEPLOYER_ADDRESS"
else
  echo "⚠️  Deployer key not found. Generating new key..."
  stellar keys generate $DEPLOYER_KEY_NAME --network $NETWORK
  DEPLOYER_ADDRESS=$(stellar keys address $DEPLOYER_KEY_NAME --network $NETWORK)
  echo "✅ New key generated: $DEPLOYER_ADDRESS"
  echo ""
  echo "⚠️  IMPORTANT: Fund this account with testnet XLM"
  echo "   Visit: https://laboratory.stellar.org/#account-creator"
  echo "   Or use Friendbot: https://friendbot.stellar.org/?addr=$DEPLOYER_ADDRESS"
  echo ""
  read -p "Press Enter after funding the account..."
fi
echo ""

# Step 3: Check account balance
echo "💰 Step 3: Checking account balance..."
BALANCE=$(stellar account balance --id $DEPLOYER_ADDRESS --network $NETWORK 2>/dev/null || echo "0")
echo "   Balance: $BALANCE XLM"
if [ "$BALANCE" == "0" ]; then
  echo "❌ Account has no balance. Please fund it first."
  exit 1
fi
echo ""

# Step 4: Deploy contract
echo "🚀 Step 4: Deploying contract to $NETWORK..."
WASM_PATH="target/wasm32-unknown-unknown/release/${CONTRACT_NAME}.wasm"

if [ ! -f "$WASM_PATH" ]; then
  echo "❌ WASM file not found at $WASM_PATH"
  exit 1
fi

CONTRACT_ID=$(stellar contract deploy \
  --wasm $WASM_PATH \
  --source $DEPLOYER_KEY_NAME \
  --network $NETWORK)

echo ""
echo "✅ Contract deployed successfully!"
echo ""
echo "============================================"
echo "CONTRACT DETAILS"
echo "============================================"
echo "Network:      $NETWORK"
echo "Contract ID:  $CONTRACT_ID"
echo "Deployer:     $DEPLOYER_ADDRESS"
echo "WASM Path:    $WASM_PATH"
echo ""
echo "StellarExpert:"
echo "https://stellar.expert/explorer/$NETWORK/contract/$CONTRACT_ID"
echo ""
echo "============================================"
echo ""

# Step 5: Save deployment info
DEPLOY_INFO_FILE="deployments/${NETWORK}-deployment.json"
mkdir -p deployments

cat > $DEPLOY_INFO_FILE <<EOF
{
  "network": "$NETWORK",
  "contractId": "$CONTRACT_ID",
  "deployerAddress": "$DEPLOYER_ADDRESS",
  "wasmPath": "$WASM_PATH",
  "deployedAt": "$(date -u +%Y-%m-%dT%H:%M:%SZ)",
  "stellarExpert": "https://stellar.expert/explorer/$NETWORK/contract/$CONTRACT_ID"
}
EOF

echo "📝 Deployment info saved to: $DEPLOY_INFO_FILE"
echo ""
echo "🎉 Deployment complete! You can now interact with the contract."
echo ""
echo "Example: Anchor a report"
echo "stellar contract invoke \\"
echo "  --id $CONTRACT_ID \\"
echo "  --source $DEPLOYER_KEY_NAME \\"
echo "  --network $NETWORK \\"
echo "  -- anchor \\"
echo "  --analyst $DEPLOYER_ADDRESS \\"
echo "  --hash <32-byte-hash> \\"
echo "  --severity 2 \\"
echo "  --findings 5 \\"
echo "  --scenario port_scan"
echo ""
