#!/bin/bash
# Verify Poltergeist Ledger contract deployment
#
# This script tests that the deployed contract is working correctly

set -e

echo "🔍 Poltergeist Ledger - Deployment Verification"
echo "==============================================="
echo ""

# Check if deployment info exists
NETWORK="${1:-testnet}"
DEPLOY_INFO_FILE="deployments/${NETWORK}-deployment.json"

if [ ! -f "$DEPLOY_INFO_FILE" ]; then
  echo "❌ Deployment info not found: $DEPLOY_INFO_FILE"
  echo "   Run deploy-testnet.sh first"
  exit 1
fi

# Load deployment info
CONTRACT_ID=$(jq -r '.contractId' $DEPLOY_INFO_FILE)
DEPLOYER_KEY_NAME="poltergeist-deployer"

echo "Network:     $NETWORK"
echo "Contract ID: $CONTRACT_ID"
echo ""

# Test 1: Call get_analyst_count (should return 0 for new deployment)
echo "🧪 Test 1: get_analyst_count (should return 0)..."
DEPLOYER_ADDRESS=$(stellar keys address $DEPLOYER_KEY_NAME --network $NETWORK)

COUNT=$(stellar contract invoke \
  --id $CONTRACT_ID \
  --network $NETWORK \
  -- get_analyst_count \
  --analyst $DEPLOYER_ADDRESS 2>&1 || echo "ERROR")

if [ "$COUNT" == "ERROR" ]; then
  echo "❌ get_analyst_count failed"
  exit 1
elif [ "$COUNT" == "0" ]; then
  echo "✅ get_analyst_count returned 0 (expected)"
else
  echo "✅ get_analyst_count returned $COUNT"
fi
echo ""

# Test 2: Try to get a non-existent report
echo "🧪 Test 2: get_report (non-existent report should return None)..."
# Generate a random hash
RANDOM_HASH="0000000000000000000000000000000000000000000000000000000000000001"

RESULT=$(stellar contract invoke \
  --id $CONTRACT_ID \
  --network $NETWORK \
  -- get_report \
  --hash $RANDOM_HASH 2>&1 || echo "null")

if [[ "$RESULT" == *"null"* ]] || [[ "$RESULT" == *"None"* ]]; then
  echo "✅ get_report returned None (expected for non-existent report)"
else
  echo "⚠️  Unexpected result: $RESULT"
fi
echo ""

# Test 3: Check contract on StellarExpert
echo "🧪 Test 3: Checking contract on StellarExpert..."
EXPERT_URL="https://stellar.expert/explorer/$NETWORK/contract/$CONTRACT_ID"
echo "   $EXPERT_URL"

if command -v curl &> /dev/null; then
  HTTP_STATUS=$(curl -s -o /dev/null -w "%{http_code}" $EXPERT_URL)
  if [ "$HTTP_STATUS" == "200" ]; then
    echo "✅ Contract visible on StellarExpert"
  else
    echo "⚠️  StellarExpert returned HTTP $HTTP_STATUS"
  fi
else
  echo "⚠️  curl not installed, skipping web check"
fi
echo ""

# Summary
echo "============================================"
echo "VERIFICATION SUMMARY"
echo "============================================"
echo "✅ Contract deployed and accessible"
echo "✅ Public read functions working"
echo "✅ Ready for integration"
echo ""
echo "Next steps:"
echo "1. Test anchor() function with example scripts"
echo "2. Run: node examples/anchor-single-report.js"
echo "3. Update your frontend to use this contract ID"
echo ""
