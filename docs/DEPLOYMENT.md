# Deployment Guide

This guide covers deploying the Poltergeist Ledger contract to Stellar testnet and mainnet.

## Prerequisites

- Rust toolchain with `wasm32-unknown-unknown` target
- `stellar-cli` v22.0.0 or later (`cargo install stellar-cli`)
- Stellar testnet or mainnet account with XLM balance
- Contract built: `cargo build --release --target wasm32-unknown-unknown`

## Testnet Deployment

### Step 1: Create a Deployer Key

```bash
# Generate a new keypair for testnet (first time only)
stellar keys generate poltergeist --network testnet
# Output: Public Key (starts with G...)
```

### Step 2: Get Testnet XLM

Testnet accounts need XLM to pay for contract deployment.

**Option A: Friendbot (Easiest)**
1. Visit https://laboratory.stellar.org/#account-creator
2. Paste your public key (from Step 1)
3. Click "Get test network lumens"
4. Verify: `stellar account info -s poltergeist --network testnet`

**Option B: Stellar CLI**
```bash
# Create account on testnet with Friendbot
stellar account create -s poltergeist --network testnet
```

### Step 3: Build WASM Contract

```bash
# Build release WASM (optimized)
cargo build --release --target wasm32-unknown-unknown

# Output location:
# target/wasm32-unknown-unknown/release/poltergeist_anchor_contract.wasm
```

### Step 4: Deploy to Testnet

```bash
# Deploy contract (this creates the contract on the network)
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/poltergeist_anchor_contract.wasm \
  --source poltergeist \
  --network testnet

# Output: Contract ID like CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R
```

**Save this Contract ID** — you'll need it for all contract interactions.

### Step 5: Verify Deployment

```bash
# Check contract exists on testnet
stellar contract info --id CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R --network testnet

# Or view on StellarExpert:
# https://stellar.expert/explorer/testnet/contract/CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R
```

## Mainnet Deployment

### ⚠️ Prerequisites

- **Security Audit Required**: This contract is unaudited
- Do NOT deploy significant funds until audit is complete
- Testnet deployment must be fully tested first
- Mainnet account with XLM balance for deployment fee (~1 XLM)

### Deployment Steps

Mainnet deployment is identical to testnet, except for the network flag:

```bash
# 1. Create mainnet key (if not already created)
stellar keys generate poltergeist-main --network mainnet

# 2. Fund account with real XLM (at least 1 XLM)
#    Use an exchange or transfer from another mainnet account

# 3. Build contract
cargo build --release --target wasm32-unknown-unknown

# 4. Deploy to mainnet
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/poltergeist_anchor_contract.wasm \
  --source poltergeist-main \
  --network mainnet

# 5. Verify deployment on mainnet
stellar contract info --id <CONTRACT_ID> --network mainnet
```

## Contract Invocation

### Using stellar-cli

#### Anchor a Report

```bash
stellar contract invoke \
  --id CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R \
  --source poltergeist \
  --network testnet \
  -- anchor \
  --analyst GBRPYHIL2CI3WHZDTOOQFC6EB4CGQWF57JSXGW4733FOALXIANSLL2LI \
  --hash 0xabcd1234... \
  --severity 2 \
  --findings 15 \
  --scenario port_scan
```

#### Get Report

```bash
stellar contract invoke \
  --id CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R \
  --network testnet \
  -- get_report \
  --hash 0xabcd1234...
```

#### Get Analyst Count

```bash
stellar contract invoke \
  --id CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R \
  --network testnet \
  -- get_analyst_count \
  --analyst GBRPYHIL2CI3WHZDTOOQFC6EB4CGQWF57JSXGW4733FOALXIANSLL2LI
```

### Using JavaScript/TypeScript SDK

See [poltergeist-kit](https://github.com/Poltergeist-Team/poltergeist-kit) for SDK usage:

```typescript
import { Client } from '@poltergeist-team/poltergeist-kit';

const client = new Client({
  contractId: 'CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R',
  network: 'testnet',
});

// Anchor a report
const result = await client.anchor({
  analyst: 'GBRPYHIL2CI3WHZDTOOQFC6EB4CGQWF57JSXGW4733FOALXIANSLL2LI',
  hash: Buffer.from('abcd1234...', 'hex'),
  severity: 2,
  findings: 15,
  scenario: 'port_scan',
});

console.log('Anchored at:', result.anchored_at);
```

## Deployment Checklist

- [ ] Contract builds without warnings (`cargo build --release --target wasm32-unknown-unknown`)
- [ ] All tests pass (`cargo test`)
- [ ] No clippy warnings (`cargo clippy --all-targets`)
- [ ] Code formatted (`cargo fmt`)
- [ ] Testnet deployment successful
- [ ] Contract invocations work (anchor, get_report, get_analyst_count)
- [ ] Events are properly emitted (check on StellarExpert)
- [ ] Security audit completed (before mainnet)
- [ ] Mainnet deployment tested on separate account first

## Monitoring & Maintenance

### Watch Contract Events

```bash
# View events on StellarExpert (live)
# https://stellar.expert/explorer/testnet/contract/<CONTRACT_ID>/events

# Or via SDK
const events = await client.getEvents();
console.log(events);
```

### Storage Management

The contract uses persistent and instance storage with 1-year TTL:

- **Persistent**: Report hashes (user-pays)
- **Instance**: Analyst counts (contract-pays)

After 1 year, entries expire. Clients should:
1. Cache important records off-chain (recommended)
2. Re-anchor reports before TTL expires if keeping on-chain

## Troubleshooting

### "Contract Not Found"
- Verify Contract ID is correct
- Confirm network (testnet vs mainnet)
- Check on StellarExpert to see if deployed

### "Insufficient Balance"
- Need ~1 XLM for deployment fee
- Use Friendbot for testnet: https://laboratory.stellar.org/#account-creator

### "Invalid WASM"
- Build with correct target: `--target wasm32-unknown-unknown`
- Ensure soroban-sdk version matches (22.0.0)

### "Authorization Required"
- The `anchor()` function requires the analyst to sign
- Call with `--source` as the analyst's key
- Use `stellar-cli` or SDK to handle signing

## Related Resources

- **Stellar Docs**: https://developers.stellar.org/
- **Soroban Docs**: https://soroban.stellar.org/
- **StellarExpert**: https://stellar.expert/
- **Contract Explorer**: https://stellar.expert/explorer/testnet/contract/CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R

## Support

Questions? Open an issue or contact @k-deejah on Telegram.
