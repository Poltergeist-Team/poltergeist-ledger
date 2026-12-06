# Architecture & Design Decisions

Design rationale, storage patterns, and technical decisions for Poltergeist Ledger.

## Overview

Poltergeist Ledger is a Soroban smart contract that anchors investigation reports on the Stellar blockchain. It enables analysts to prove when they completed forensic investigations without relying on intermediaries or forged timestamps.

```
┌─────────────────────────────────────────────────────────────┐
│                    Analyst (End User)                        │
├─────────────────────────────────────────────────────────────┤
│  • Completes forensic investigation (off-chain)              │
│  • Generates SHA-256 hash of report                          │
│  • Calls anchor() with metadata                              │
└─────────────────────────────────────────────────────────────┘
                            ▼
┌─────────────────────────────────────────────────────────────┐
│          Poltergeist Ledger (Smart Contract)                 │
├─────────────────────────────────────────────────────────────┤
│  • Verifies analyst signature (required auth)                │
│  • Validates input (severity, findings, scenario)            │
│  • Checks for duplicates (AlreadyAnchored)                   │
│  • Stores report + metadata on-chain                         │
│  • Increments analyst reputation count                       │
│  • Emits events for indexers                                 │
└─────────────────────────────────────────────────────────────┘
                            ▼
┌─────────────────────────────────────────────────────────────┐
│          Stellar Blockchain (Persistent Record)              │
├─────────────────────────────────────────────────────────────┤
│  • Immutable proof of analysis                               │
│  • Timestamp via ledger                                      │
│  • Cryptographic verification                                │
│  • 1-year TTL (extendable)                                   │
└─────────────────────────────────────────────────────────────┘
                            ▼
┌─────────────────────────────────────────────────────────────┐
│         Off-Chain Indexer (poltergeist-astral)               │
├─────────────────────────────────────────────────────────────┤
│  • Consumes anchor events                                    │
│  • Indexes reports in database                               │
│  • Provides analytics & search                               │
│  • Generates leaderboards                                    │
└─────────────────────────────────────────────────────────────┘
```

## Core Design Principles

### 1. Report Content Not Stored On-Chain

**Decision**: Store only the SHA-256 hash + metadata, not the full report content.

**Rationale**:
- **Gas efficiency**: Reports can be large; hashing is cheap
- **Privacy**: Sensitive investigation details remain private
- **Verification**: Users provide report content; contract verifies hash matches
- **Immutability**: Hash ties report to specific content forever

**Trade-off**:
- Users must maintain their own report content (or use off-chain storage like IPFS)
- Contract cannot verify report authenticity without external data

**Example**:
```
User provides: { analyst, hash, severity, findings, scenario }
                        ↓
Contract stores: ReportRecord { analyst, hash, severity, findings, anchored_at, scenario }
                        ↓
Report content stored: Off-chain (database, IPFS, etc.)
                        ↓
Verification: hash(actual_report) == stored_hash ✓
```

### 2. Analyst Authentication via Stellar Keys

**Decision**: Require analyst to sign transaction; no delegation.

**Rationale**:
- **Non-repudiation**: Analyst cannot deny anchoring a report
- **ed25519 strong**: Stellar's signature scheme is cryptographically sound
- **Built-in verification**: Soroban provides `require_auth()` for free
- **No intermediaries**: Analysts don't need to trust third parties

**Trade-off**:
- Each anchor requires analyst's private key
- Cannot batch reports from multiple analysts without multiple signatures
- Future: Multi-sig support planned for collaborative investigations

### 3. Persistent Storage with User-Paid TTL

**Decision**: Store reports in persistent storage; analyst pays TTL extension cost.

**Rationale**:
- **Analyst incentive**: Report owner pays for storage they want to maintain
- **Economic model**: Separates data storage from smart contract logic
- **1-year TTL**: Balances cost with practical retention needs
- **Extendable**: Users can re-anchor before expiry to extend TTL

**Trade-off**:
- Records expire after 1 year
- Requires off-chain archival for permanent records
- Must monitor TTL and re-anchor before expiry

**Cost Model**:
```
Persistent storage cost (per year):
  = (report_size * ledger_fee_rate * 5,184,000 ledgers)
  ≈ $0.0001 USD per year for typical report
```

### 4. Instance Storage for Reputation Tracking

**Decision**: Store analyst counts in instance storage; contract pays TTL.

**Rationale**:
- **Analyst reputation**: Track immutable reputation on-chain
- **Contract subsidy**: Low cost for contract to store counts
- **Leaderboards**: Enable fair and transparent rankings
- **Privacy**: No PII stored; just count per address

**Trade-off**:
- Contract pays for storage (cost borne by deployment)
- Counts expire after 1 year (less critical than reports)

### 5. Scenario Tags for Context

**Decision**: Support 6 predefined investigation scenarios.

**Rationale**:
- **Indexing**: Easier to categorize and search reports
- **Analytics**: Enable breakdowns by investigation type
- **Consistency**: Forces standardization across users
- **Future**: Foundation for specialized rules or analysis

**Supported Scenarios**:
- `upload` — Unauthorized data upload
- `port_scan` — Network reconnaissance
- `brute_force` — Password guessing
- `data_exfiltration` — Data theft
- `stellar_account` — Stellar account compromise
- `stellar_demo` — Demo investigation

### 6. Severity Levels (1-3)

**Decision**: Use 3-level severity scale (not 5-level or unlimited).

**Rationale**:
- **Simplicity**: Easy for analysts to classify
- **Storage**: Fits in u32 (can be optimized to u8 later)
- **Analysis**: Meaningful bucketing without over-granularity
- **Consensus**: Industry standard for InfoSec (CVSS-lite approach)

**Mapping**:
```
1 = Low    (informational, minimal impact)
2 = Medium (notable findings, requires mitigation)
3 = High   (critical, requires immediate action)
```

## Storage Schema

### Persistent Storage

```
Key: Report(hash: BytesN<32>)
Value: ReportRecord {
  analyst: Address,
  hash: BytesN<32>,
  severity: u32,
  findings: u32,
  anchored_at: u64,
  scenario: Symbol,
}

TTL: 5,184,000 ledgers (~1 year)
Cost: Analyst pays
Ledger Footprint: 500 bytes approx
```

**Query Pattern**:
```rust
let record = env.storage().persistent().get(&DataKey::Report(hash))?;
```

### Instance Storage

```
Key: AnalystCount(analyst: Address)
Value: u32 (report count)

TTL: 5,184,000 ledgers (~1 year)
Cost: Contract pays
Ledger Footprint: 32 bytes (Address) + 4 bytes (u32)
```

**Query Pattern**:
```rust
let count: u32 = env
  .storage()
  .instance()
  .get(&DataKey::AnalystCount(analyst))
  .unwrap_or(0);
```

## Error Handling

Three error codes prevent invalid state:

| Code | Error | Validation |
|------|-------|-----------|
| 1 | `AlreadyAnchored` | Prevents duplicate hashes |
| 2 | `InvalidSeverity` | Ensures severity ∈ {1, 2, 3} |
| 3 | `InvalidFindingsCount` | Ensures findings > 0 |

**Benefits**:
- Early validation prevents invalid states
- Clear error codes for debugging
- Prevents expensive storage writes on validation failure

## Event Emission

The contract emits events for off-chain indexing:

```
Event: anchor
Topic 1: "anchor" (event name)
Topic 2: analyst_address (indexed, enables filtering by analyst)
Data: Full ReportRecord struct

Example:
  Topics: ["anchor", "GBRPYHIL2CI3WHZDTOOQFC6EB4CGQWF57JSXGW4733FOALXIANSLL2LI"]
  Data: ReportRecord { analyst, hash, severity, findings, anchored_at, scenario }
```

**Indexer Usage**:
```go
// In poltergeist-astral
events := client.GetEvents(contractID, "anchor")
for event := range events {
  analyst := event.Topics[1]
  record := event.Data // ReportRecord
  db.reports.insert(record) // Index in database
}
```

## Concurrency & Parallel Execution

Soroban v22.1.3 supports parallel execution. This contract is parallelizable:

- **No shared state conflicts**: Each report hash is unique
- **Independent analyst counts**: Count increments are atomic
- **Non-blocking reads**: `get_report()` and `get_analyst_count()` don't block writes

**Future Optimization**: Could use optimistic concurrency or batching for high throughput.

## Security Considerations

### Authorization

- ✅ `anchor()` requires analyst signature (non-repudiation)
- ✅ `get_report()` and `get_analyst_count()` are public (intentional transparency)
- ✅ No role-based access control (not needed for this use case)

### Input Validation

- ✅ Severity checked (must be 1-3)
- ✅ Findings checked (must be > 0)
- ✅ Duplicate prevention (AlreadyAnchored check)
- ✅ No buffer overflows (Rust safety + soroban-sdk)

### Storage Safety

- ✅ All writes include TTL extension
- ✅ No unwrap() calls outside tests (all error cases handled)
- ✅ No panic!() calls outside tests (graceful error handling)

### Limitations (Acknowledged)

- ⚠️ **Unaudited**: Formal audit pending
- ⚠️ **Report content not verified**: Contract only verifies hash format, not actual report
- ⚠️ **TTL expiration**: Records disappear after 1 year (design intent, not bug)
- ⚠️ **No cross-contract calls**: Standalone (reduces attack surface)

## Future Extensibility

### Phase 2: Mainnet + Reputation Scoring

```rust
struct AnalystReputation {
  total_reports: u32,
  avg_severity: u32,  // Weighted average
  reputation_score: u32,  // Computed from contributions
  joined_at: u64,
}
```

### Phase 3: Multi-Signature Investigations

```rust
pub fn co_anchor(
  env: Env,
  primary_analyst: Address,
  co_analysts: Vec<Address>,
  hash: BytesN<32>,
  severity: u32,
  findings: u32,
  scenario: Symbol,
) -> Result<ReportRecord, AnchorError>
```

### Phase 4: Cross-Chain Bridging

```rust
pub fn anchor_cross_chain(
  env: Env,
  analyst: Address,
  hash: BytesN<32>,
  target_chain: Symbol,  // "ethereum", "polygon", etc.
  ...
) -> Result<BridgeProof, AnchorError>
```

## Gas & Performance

| Operation | Cost (XLM) | Notes |
|-----------|-----------|-------|
| `anchor()` | ~0.00001 | Write to persistent storage + instance |
| `get_report()` | ~0.000001 | Read from persistent storage |
| `get_analyst_count()` | ~0.000001 | Read from instance storage |
| Deployment | ~1 | One-time, includes contract binary upload |

**Optimization Opportunities**:
1. Use u8 for severity (save 3 bytes per report)
2. Compress scenario to enum (save 4 bytes per report)
3. Batch operations (future multi-op support)

## Comparison to Alternatives

### vs. Centralized Database
| Aspect | Poltergeist Ledger | Centralized DB |
|--------|-------------------|----------------|
| Censorship-resistant | ✓ | ✗ |
| Tamper-proof | ✓ | ✗ |
| Transparency | ✓ | ✗ |
| Cost | Low | Variable |
| Privacy | Hash-based | Full privacy |
| Control | Analyst | Database owner |

### vs. Bitcoin/Ethereum Smart Contracts
| Aspect | Poltergeist Ledger | Bitcoin | Ethereum |
|--------|-------------------|---------|----------|
| Language | Rust | Script | Solidity |
| Speed | ~6 sec | ~10 min | ~12 sec |
| Cost | XLM (~$0) | BTC (~$1-100) | ETH (~$50-500) |
| Smart contracts | Soroban | Limited | Full VM |
| Finality | High | Very high | Probabilistic |

## References

- **Stellar Docs**: https://developers.stellar.org/
- **Soroban Docs**: https://soroban.stellar.org/
- **RFC: Protocol 23**: https://github.com/stellar/stellar-protocol/blob/master/core/cap-0051.md
- **Storage TTL Design**: https://soroban.stellar.org/docs/learn/storing-data

---

## Contributing Architecture Improvements

Before proposing changes:

1. **Understand the problem**: Why change needed?
2. **Preserve principles**: Don't violate core design principles
3. **Document trade-offs**: What are the costs/benefits?
4. **Prototype**: Test on testnet first
5. **Propose via RFC**: Open an issue describing the change

See [CONTRIBUTING.md](../CONTRIBUTING.md) for contribution process.
