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

### `initialize_governance()`

Initialize contract governance with an admin and TTL settings.

**Signature:**
```rust
pub fn initialize_governance(
    env: Env,
    admin: Address,
    ttl_ledgers: u32,
) -> Result<(), AnchorError>
```

**Parameters:**

| Name | Type | Description |
|------|------|-------------|
| `admin` | `Address` | Stellar account to become contract administrator | 
| `ttl_ledgers` | `u32` | Default TTL (time-to-live) for governance data storage |

**Authorization:** Requires `admin` to sign transaction

**Returns:**
```
Ok(()) on success
```

**Errors:**

| Error | Code | Meaning |
|-------|------|---------|
| `NotAuthorized` | 15 | Admin must authorize this operation |

**Events:** None

**Example:**

```bash
stellar contract invoke \
  --id CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R \
  --source admin-key \
  --network testnet \
  -- initialize_governance \
  --admin GADMIN123... \
  --ttl_ledgers 5184000
```

```typescript
await contract.initializeGovernance({
  admin: 'GADMIN123...',
  ttl_ledgers: 5184000, // ~1 year
});
```

---

### `pause()`

Emergency halt: pause all anchor operations.

**Signature:**
```rust
pub fn pause(env: Env) -> Result<(), AnchorError>
```

**Parameters:** None (derives admin from governance state)

**Authorization:** Admin-only (address stored in governance state)

**Returns:**
```
Ok(()) on success
```

**Errors:**

| Error | Code | Meaning |
|-------|------|---------|
| `NotAuthorized` | 15 | Only admin can pause the contract |

**Events:** None

**Example:**

```bash
stellar contract invoke \
  --id CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R \
  --source admin-key \
  --network testnet \
  -- pause
```

```typescript
await contract.pause(); // Admin wallet must be connected
```

---

### `unpause()`

Resume operations after emergency pause.

**Signature:**
```rust
pub fn unpause(env: Env) -> Result<(), AnchorError>
```

**Parameters:** None (derives admin from governance state)

**Authorization:** Admin-only

**Returns:**
```
Ok(()) on success
```

**Errors:**

| Error | Code | Meaning |
|-------|------|---------|
| `NotAuthorized` | 15 | Only admin can unpause the contract |

**Events:** None

**Example:**

```bash
stellar contract invoke \
  --id CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R \
  --source admin-key \
  --network testnet \
  -- unpause
```

```typescript
await contract.unpause();
```

---

### `get_governance()`

Query current governance state (admin, paused status).

**Signature:**
```rust
pub fn get_governance(env: Env) -> Result<GovernanceState, AnchorError>
```

**Parameters:** None

**Authorization:** Public (no authorization required)

**Returns:**
```rust
GovernanceState {
    admin: Address,  // Current admin address
    paused: bool,    // true if contract is paused
}
```

**Errors:** Returns error if governance not initialized

**Example:**

```bash
stellar contract invoke \
  --id CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R \
  --network testnet \
  -- get_governance
```

```typescript
const state = await contract.getGovernance();
console.log(`Admin: ${state.admin}`);
console.log(`Paused: ${state.paused}`);
```

---

### `deactivate_analyst()`

Revoke an analyst's permission to anchor reports.

**Signature:**
```rust
pub fn deactivate_analyst(
    env: Env,
    analyst: Address,
) -> Result<(), AnchorError>
```

**Parameters:**

| Name | Type | Description |
|------|------|-------------|
| `analyst` | `Address` | Stellar account to deactivate |

**Authorization:** Admin-only

**Returns:**
```
Ok(()) on success
```

**Errors:**

| Error | Code | Meaning |
|-------|------|---------|
| `NotAuthorized` | 15 | Only admin can deactivate analysts |

**Events:** None

**Example:**

```bash
stellar contract invoke \
  --id CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R \
  --source admin-key \
  --network testnet \
  -- deactivate_analyst \
  --analyst GANALYST123...
```

```typescript
await contract.deactivateAnalyst({
  analyst: 'GANALYST123...',
});
```

---

### `reactivate_analyst()`

Restore an analyst's permission to anchor reports.

**Signature:**
```rust
pub fn reactivate_analyst(
    env: Env,
    analyst: Address,
) -> Result<(), AnchorError>
```

**Parameters:**

| Name | Type | Description |
|------|------|-------------|
| `analyst` | `Address` | Stellar account to reactivate |

**Authorization:** Admin-only

**Returns:**
```
Ok(()) on success
```

**Errors:**

| Error | Code | Meaning |
|-------|------|---------|
| `NotAuthorized` | 15 | Only admin can reactivate analysts |

**Events:** None

**Example:**

```bash
stellar contract invoke \
  --id CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R \
  --source admin-key \
  --network testnet \
  -- reactivate_analyst \
  --analyst GANALYST123...
```

```typescript
await contract.reactivateAnalyst({
  analyst: 'GANALYST123...',
});
```

---

### `is_analyst_active()`

Check if an analyst is currently active (not deactivated).

**Signature:**
```rust
pub fn is_analyst_active(env: Env, analyst: Address) -> bool
```

**Parameters:**

| Name | Type | Description |
|------|------|-------------|
| `analyst` | `Address` | Stellar account to check |

**Authorization:** Public (no authorization required)

**Returns:**
```
bool: true if active, false if deactivated or never registered
```

**Example:**

```bash
stellar contract invoke \
  --id CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R \
  --network testnet \
  -- is_analyst_active \
  --analyst GANALYST123...
```

```typescript
const active = await contract.isAnalystActive('GANALYST123...');
if (active) {
  console.log('Analyst can anchor reports');
} else {
  console.log('Analyst is deactivated');
}
```

---

### `get_analyst_reports()`

Retrieve paginated list of reports by a specific analyst.

**Signature:**
```rust
pub fn get_analyst_reports(
    env: Env,
    analyst: Address,
    limit: u32,
    offset: u32,
) -> Vec<BytesN<32>>
```

**Parameters:**

| Name | Type | Description | Constraints |
|------|------|-------------|-------------|
| `analyst` | `Address` | Analyst whose reports to retrieve | - |
| `limit` | `u32` | Maximum number of reports to return | 1-100 |
| `offset` | `u32` | Number of reports to skip (for pagination) | ≥ 0 |

**Authorization:** Public (no authorization required)

**Returns:**
```
Vec<BytesN<32>>: List of report hashes (up to `limit` items)
```

**Example:**

```bash
# Get first 10 reports by analyst
stellar contract invoke \
  --id CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R \
  --network testnet \
  -- get_analyst_reports \
  --analyst GANALYST123... \
  --limit 10 \
  --offset 0
```

```typescript
// Paginated search
const page1 = await contract.getAnalystReports({
  analyst: 'GANALYST123...',
  limit: 10,
  offset: 0,
});

const page2 = await contract.getAnalystReports({
  analyst: 'GANALYST123...',
  limit: 10,
  offset: 10,
});
```

---

### `get_reports_by_severity()`

Retrieve paginated list of reports filtered by severity level.

**Signature:**
```rust
pub fn get_reports_by_severity(
    env: Env,
    severity: u32,
    limit: u32,
    offset: u32,
) -> Vec<BytesN<32>>
```

**Parameters:**

| Name | Type | Description | Constraints |
|------|------|-------------|-------------|
| `severity` | `u32` | Severity level to filter | 1 (Low), 2 (Medium), or 3 (High) |
| `limit` | `u32` | Maximum number of reports to return | 1-100 |
| `offset` | `u32` | Number of reports to skip (for pagination) | ≥ 0 |

**Authorization:** Public (no authorization required)

**Returns:**
```
Vec<BytesN<32>>: List of report hashes matching severity (up to `limit` items)
```

**Example:**

```bash
# Get first 20 high-severity reports
stellar contract invoke \
  --id CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R \
  --network testnet \
  -- get_reports_by_severity \
  --severity 3 \
  --limit 20 \
  --offset 0
```

```typescript
// Get all high-severity reports
const highSeverity = await contract.getReportsBySeverity({
  severity: 3,
  limit: 100,
  offset: 0,
});

console.log(`Found ${highSeverity.length} high-severity reports`);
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

### `GovernanceState`

Governance configuration and status.

```rust
pub struct GovernanceState {
    pub admin: Address,    // Contract administrator
    pub paused: bool,      // true if contract is paused
}
```

### `AnalystStatus`

Analyst activation status (internal enum).

```rust
pub enum AnalystStatus {
    Active = 0,       // Can anchor reports
    Deactivated = 1,  // Cannot anchor reports
}
```

### Error Codes

```rust
pub enum AnchorError {
    AlreadyAnchored = 1,       // Hash already exists
    InvalidSeverity = 2,       // Severity not in 1..=3
    InvalidFindingsCount = 3,  // Findings == 0
    ContractPaused = 14,       // Contract is paused (emergency halt)
    NotAuthorized = 15,        // Admin authorization required
    AnalystDeactivated = 16,   // Analyst has been deactivated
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
