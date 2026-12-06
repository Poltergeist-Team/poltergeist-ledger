# API Reference

Complete reference for the Poltergeist Ledger contract functions, types, and events.

## Contract Address

| Network | Address |
|---------|---------|
| **Testnet** | `CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R` |
| **Mainnet** | Pending audit |

## Functions

### `anchor()`

Records a report hash on-chain with metadata.

**Signature:**
```rust
pub fn anchor(
    env: Env,
    analyst: Address,
    hash: BytesN<32>,
    severity: u32,
    findings: u32,
    scenario: Symbol,
) -> Result<ReportRecord, AnchorError>
```

**Parameters:**

| Name | Type | Description | Constraints |
|------|------|-------------|-------------|
| `analyst` | `Address` | Stellar account performing the analysis | Must sign transaction |
| `hash` | `BytesN<32>` | SHA-256 hash of the investigation report | Exactly 32 bytes; use `sha256(report)` |
| `severity` | `u32` | Risk level of findings | `1`, `2`, or `3` only |
| `findings` | `u32` | Number of findings discovered | Must be `> 0` |
| `scenario` | `Symbol` | Type of investigation | See Scenarios below |

**Returns:**
```rust
ReportRecord {
    analyst: Address,
    hash: BytesN<32>,
    severity: u32,
    findings: u32,
    anchored_at: u64,
    scenario: Symbol,
}
```

**Errors:**

| Error | Code | Meaning |
|-------|------|---------|
| `AlreadyAnchored` | 1 | Report hash already exists on-chain |
| `InvalidSeverity` | 2 | Severity must be 1, 2, or 3 |
| `InvalidFindingsCount` | 3 | Findings must be greater than 0 |

**Events:**
Emits `anchor` event with analyst address and full `ReportRecord`.

**Example:**

```bash
# CLI
stellar contract invoke \
  --id CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R \
  --source analyst-key \
  --network testnet \
  -- anchor \
  --analyst GBRPYHIL2CI3WHZDTOOQFC6EB4CGQWF57JSXGW4733FOALXIANSLL2LI \
  --hash 0xa1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1 \
  --severity 2 \
  --findings 15 \
  --scenario port_scan
```

```typescript
// TypeScript SDK
const result = await contract.anchor({
  analyst: 'GBRPYHIL2CI3WHZDTOOQFC6EB4CGQWF57JSXGW4733FOALXIANSLL2LI',
  hash: Buffer.from('a1b2c3d4...', 'hex'),
  severity: 2,
  findings: 15,
  scenario: Symbol.short('port_scan'),
});

console.log('Anchored:', result.anchored_at);
```

---

### `get_report()`

Retrieves a report record by its hash.

**Signature:**
```rust
pub fn get_report(env: Env, hash: BytesN<32>) -> Option<ReportRecord>
```

**Parameters:**

| Name | Type | Description |
|------|------|-------------|
| `hash` | `BytesN<32>` | SHA-256 hash of the report |

**Returns:**
```
Some(ReportRecord) if found, None if not found
```

**Example:**

```bash
stellar contract invoke \
  --id CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R \
  --network testnet \
  -- get_report \
  --hash 0xa1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1
```

```typescript
const report = await contract.getReport(
  Buffer.from('a1b2c3d4...', 'hex')
);

if (report) {
  console.log(`Report by ${report.analyst}, severity: ${report.severity}`);
} else {
  console.log('Report not found');
}
```

---

### `get_analyst_count()`

Retrieves how many reports an analyst has anchored.

**Signature:**
```rust
pub fn get_analyst_count(env: Env, analyst: Address) -> u32
```

**Parameters:**

| Name | Type | Description |
|------|------|-------------|
| `analyst` | `Address` | Stellar account to query |

**Returns:**
```
u32: Total number of anchored reports for this analyst
```

**Example:**

```bash
stellar contract invoke \
  --id CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R \
  --network testnet \
  -- get_analyst_count \
  --analyst GBRPYHIL2CI3WHZDTOOQFC6EB4CGQWF57JSXGW4733FOALXIANSLL2LI
```

```typescript
const count = await contract.getAnalystCount(
  'GBRPYHIL2CI3WHZDTOOQFC6EB4CGQWF57JSXGW4733FOALXIANSLL2LI'
);

console.log(`${count} reports anchored by this analyst`);
```

---

## Data Types

### `ReportRecord`

Immutable record of an anchored investigation.

```rust
pub struct ReportRecord {
    pub analyst: Address,          // Analyst who performed analysis
    pub hash: BytesN<32>,          // SHA-256 hash of report
    pub severity: u32,             // 1=Low, 2=Medium, 3=High
    pub findings: u32,             // Number of findings
    pub anchored_at: u64,          // Timestamp (Unix seconds)
    pub scenario: Symbol,          // Type of investigation
}
```

### Error Codes

```rust
pub enum AnchorError {
    AlreadyAnchored = 1,      // Hash already exists
    InvalidSeverity = 2,      // Severity not in 1..=3
    InvalidFindingsCount = 3, // Findings == 0
}
```

---

## Events

### `anchor` Event

Emitted when a report is successfully anchored.

**Topics:**
- `anchor` (event name)
- `analyst` (Address) — the analyst who signed

**Data:**
Full `ReportRecord` struct (analyst, hash, severity, findings, anchored_at, scenario)

**Example:**
```
Event: anchor
Topics: ["anchor", "GBRPYHIL2CI3WHZDTOOQFC6EB4CGQWF57JSXGW4733FOALXIANSLL2LI"]
Data: ReportRecord { analyst: ..., hash: ..., severity: 2, findings: 15, anchored_at: 1702099200, scenario: "port_scan" }
```

---

## Scenarios

Investigation types supported:

| Scenario | Description |
|----------|-------------|
| `upload` | Unauthorized data upload detected |
| `port_scan` | Network reconnaissance activity |
| `brute_force` | Password guessing / brute force attempt |
| `data_exfiltration` | Unauthorized data transfer |
| `stellar_account` | Stellar account compromise analysis |
| `stellar_demo` | Demo investigation for testing |

Use `Symbol::short("port_scan")` or `symbol_short!("port_scan")` to create scenario symbols.

---

## Storage Model

### Persistent Storage (User-Paid TTL)

Reports are stored persistently with 1-year TTL.

```
Key: Report(hash)
Value: ReportRecord
TTL: 5,184,000 ledgers (~1 year at 6-sec blocks)
Cost: Paid by analyst at anchor time
```

### Instance Storage (Contract-Paid TTL)

Analyst counts are stored in instance storage.

```
Key: AnalystCount(analyst)
Value: u32 (report count)
TTL: 5,184,000 ledgers (~1 year)
Cost: Paid by contract
```

---

## Authorization

### `anchor()` Function

**Requires**: `analyst` must sign the transaction
- Uses Stellar's ed25519 signature verification
- Call via SDK or `stellar contract invoke --source analyst-key`

### `get_report()` and `get_analyst_count()`

**Public**: No authorization required
- Anyone can read reports and analyst counts
- Fully transparent and verifiable

---

## Gas Costs

Approximate costs (testnet, subject to change):

| Operation | Cost (XLM) |
|-----------|-----------|
| `anchor()` write | ~0.00001 |
| `get_report()` read | ~0.000001 |
| `get_analyst_count()` read | ~0.000001 |
| Contract deployment | ~1 |

---

## Best Practices

1. **Always use SHA-256 for hashes**
   ```typescript
   import crypto from 'crypto';
   const hash = crypto.createHash('sha256').update(report).digest();
   ```

2. **Validate before anchoring**
   - Check report is complete
   - Verify analyst identity
   - Ensure findings > 0

3. **Cache important records**
   - Don't rely only on on-chain storage for critical records
   - TTL expires after 1 year; cache off-chain

4. **Use correct scenario**
   - Choose from predefined scenarios for consistency
   - Makes indexing and querying easier

5. **Handle errors gracefully**
   ```typescript
   try {
     const result = await contract.anchor(...);
   } catch (e) {
     if (e.message.includes('AlreadyAnchored')) {
       console.log('Report already anchored');
     }
   }
   ```

---

## Related Documentation

- [DEPLOYMENT.md](./DEPLOYMENT.md) — Deploying the contract
- [INTEGRATION.md](./INTEGRATION.md) — Integrating with applications
- [../README.md](../README.md) — Project overview
