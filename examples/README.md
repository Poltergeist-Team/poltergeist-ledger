# Poltergeist Ledger Examples

Practical examples demonstrating how to interact with the Poltergeist Ledger smart contract.

## Prerequisites

1. **Node.js v18+** installed
2. **Stellar testnet account** with XLM:
   - Generate key: `stellar keys generate my-analyst --network testnet`
   - Fund account: Visit [Friendbot](https://friendbot.stellar.org)
3. **Install dependencies**:
   ```bash
   npm install
   ```

## Examples

### 1. Anchor Single Report

Anchor a single investigation report hash on-chain.

```bash
# Edit anchor-single-report.js and add your secret key
node anchor-single-report.js
```

**What it does:**
- Calculates SHA-256 hash of report content
- Calls `anchor()` function on contract
- Records analyst, timestamp, severity, findings on-chain

**Use case:** Individual investigation completed, need timestamped proof.

---

### 2. Batch Anchor Multiple Reports

Anchor up to 50 reports in a single transaction (10-20x cheaper).

```bash
# Edit batch-anchor-reports.js and add your secret key
node batch-anchor-reports.js
```

**What it does:**
- Prepares array of ReportMetadata structs
- Calls `batch_anchor()` function
- Anchors all reports with single timestamp

**Use case:** Weekly SOC reports, compliance audits, bulk historical data.

---

### 3. Investigation Chain (Parent-Child Reports)

Link follow-up investigations to parent reports, creating audit trails.

```bash
# Edit investigation-chain.js and add your secret key
node investigation-chain.js
```

**What it does:**
- Anchors initial breach investigation (high severity)
- Links follow-up investigation to parent
- Links final verification to follow-up
- Creates: `Initial → Follow-up → Resolution` chain

**Use case:** Complex investigations with multiple phases, compliance audits requiring timeline proof.

---

### 4. Emergency Pause/Unpause (Phase 1) 🛡️

Demonstrates governance emergency controls for admin users.

```bash
# Edit emergency-pause.js and add admin secret key
node emergency-pause.js [command]

# Commands:
node emergency-pause.js workflow  # Full pause/unpause workflow
node emergency-pause.js pause     # Pause contract
node emergency-pause.js unpause   # Resume operations
node emergency-pause.js check     # Check governance state
```

**What it does:**
- Calls `pause()` to halt all anchor operations
- Calls `unpause()` to resume operations
- Calls `get_governance()` to check status
- Demonstrates emergency incident response workflow

**Use case:** Security incidents, critical bugs, scheduled maintenance, regulatory compliance.

---

### 5. Analyst Management (Phase 1) 👥

Demonstrates analyst deactivation and reactivation controls.

```bash
# Edit analyst-management.js and add admin secret key
node analyst-management.js [command] [analyst-address]

# Commands:
node analyst-management.js workflow <analyst>    # Full deactivate/reactivate flow
node analyst-management.js deactivate <analyst>  # Deactivate analyst
node analyst-management.js reactivate <analyst>  # Reactivate analyst
node analyst-management.js check <analyst>       # Check analyst status
node analyst-management.js bulk                  # Bulk deactivation
```

**What it does:**
- Calls `deactivate_analyst()` to revoke permissions
- Calls `reactivate_analyst()` to restore permissions
- Calls `is_analyst_active()` to verify status
- Demonstrates bulk deactivation workflow

**Use case:** Remove compromised accounts, suspend policy violators, restore permissions after review.

---

### 6. Report Search & Discovery (Phase 1) 🔍

Demonstrates report search and filtering using on-chain indices.

```bash
node report-search.js [command] [args]

# Commands:
node report-search.js dashboard              # Severity distribution
node report-search.js analyst <address>      # Build analyst portfolio
node report-search.js severity <1|2|3>       # Find by severity
node report-search.js critical               # Find high-severity reports
node report-search.js compare <addr1> <addr2>  # Compare analysts
```

**What it does:**
- Calls `get_analyst_reports()` for paginated analyst search
- Calls `get_reports_by_severity()` for severity filtering
- Builds severity dashboards and analyst portfolios
- Demonstrates pagination patterns (100 results per page)

**Use case:** Analyst portfolios, severity analytics, report discovery, leaderboards.

---

### 7. Query Report by Hash

Retrieve an anchored report's metadata.

```bash
node query-report.js <report-hash>
```

**What it does:**
- Calls `get_report()` with SHA-256 hash
- Displays analyst, timestamp, severity, findings
- Shows StellarExpert link

**Use case:** Verify a report exists on-chain, audit trail validation.

---

### 8. Query Analyst Statistics

Get analyst reputation metrics.

```bash
node query-analyst-stats.js <analyst-address>
```

**What it does:**
- Calls `get_analyst_count()` - total reports anchored
- Calls `get_analyst_reputation()` - reputation score
- Calls `get_analyst_severity()` - severity distribution
- Displays analyst credibility metrics

**Use case:** Analyst leaderboards, credibility verification, analytics dashboards.

---

## Configuration

All examples use these defaults:

```javascript
const CONTRACT_ID = 'CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R';
const NETWORK_PASSPHRASE = StellarSdk.Networks.TESTNET;
const HORIZON_URL = 'https://horizon-testnet.stellar.org';
```

For **mainnet** (after audit):
1. Update `CONTRACT_ID` to mainnet deployment
2. Change to `StellarSdk.Networks.PUBLIC`
3. Update Horizon URL to `https://horizon.stellar.org`

---

## Error Handling

Common errors and solutions:

### `AlreadyAnchored` (Error Code 1)
Report hash already exists on-chain.
- **Solution:** Use different report content or check if already anchored

### `InvalidSeverity` (Error Code 2)
Severity not in range [1, 3].
- **Solution:** Use 1 (Low), 2 (Medium), or 3 (High)

### `InvalidFindingsCount` (Error Code 3)
Findings count is 0 or exceeds 1,000,000.
- **Solution:** Provide positive findings count ≤ 1,000,000

### `ParentNotFound` (Error Code 7)
Parent hash doesn't exist (for `anchor_with_parent`).
- **Solution:** Anchor parent report first, then link child

### `ContractPaused` (Error Code 14) 🛡️
Contract is paused by admin (emergency halt).
- **Solution:** Wait for admin to unpause, check status with `get_governance()`

### `NotAuthorized` (Error Code 15) 🛡️
Admin authorization required for governance operations.
- **Solution:** Verify you're using admin account from `get_governance()`

### `AnalystDeactivated` (Error Code 16) 👥
Analyst has been deactivated by admin.
- **Solution:** Check status with `is_analyst_active()`, contact admin for reactivation

### `Account not found`
Testnet account has no XLM.
- **Solution:** Fund account via Friendbot

---

## Best Practices

### 1. Hash Calculation
Always use SHA-256 for report hashes:
```javascript
const crypto = require('crypto');
const hash = crypto.createHash('sha256').update(reportContent).digest();
```

### 2. Scenario Selection
Use predefined scenarios for consistency:
- `upload` - Unauthorized data upload
- `port_scan` - Network reconnaissance
- `brute_force` - Password guessing
- `data_exfiltration` - Data theft
- `stellar_account` - Stellar account compromise
- `stellar_demo` - Demo investigation

### 3. Severity Levels
Choose appropriate severity:
- **1 (Low):** Informational, minimal risk
- **2 (Medium):** Notable findings, requires attention
- **3 (High):** Critical, immediate action required

### 4. Batch Operations
Use batch anchoring when:
- Anchoring 2+ reports at once
- Weekly/monthly compliance reports
- Historical data migration
- Cost optimization important

### 5. Investigation Chains
Link reports when:
- Follow-up investigation needed
- Multi-phase incident response
- Audit trail must show timeline
- Collaboration across teams

---

## Integration Patterns

### Pattern 1: Automated SOC Integration
```javascript
// Triggered by SIEM alert
async function onSecurityAlert(alert) {
  const reportContent = generateReport(alert);
  const hash = calculateHash(reportContent);
  
  await contract.anchor(
    analystAddress,
    hash,
    alert.severity,
    alert.findingsCount,
    alert.scenario
  );
  
  // Store report content off-chain (database, IPFS, etc.)
  await saveReportOffChain(hash, reportContent);
}
```

### Pattern 2: Weekly Batch Compliance
```javascript
// Scheduled job: Every Friday at 5 PM
async function weeklyComplianceAnchor() {
  const reports = await database.getWeeklyReports();
  
  const reportMetadata = reports.map(r => ({
    hash: calculateHash(r.content),
    severity: r.severity,
    findings: r.findings,
    scenario: r.type
  }));
  
  await contract.batchAnchor(analystAddress, reportMetadata);
}
```

### Pattern 3: Investigation Workflow
```javascript
// Step 1: Initial investigation
const { hash: initialHash } = await anchorInitial(initialReport);

// ... days later, after remediation ...

// Step 2: Follow-up linked to initial
const { hash: followupHash } = await anchorWithParent(
  followupReport,
  initialHash
);

// ... after verification ...

// Step 3: Final resolution linked to follow-up
await anchorWithParent(finalReport, followupHash);
```

---

## Testing

Test examples without spending XLM:

```bash
# Dry-run mode (simulation)
NODE_ENV=test node anchor-single-report.js
```

---

## Troubleshooting

### "Cannot find module '@stellar/stellar-sdk'"
```bash
npm install
```

### "Account sequence mismatch"
Wait 5 seconds between transactions or reload account:
```javascript
const account = await server.loadAccount(publicKey);
```

### "Transaction failed with result code: op_no_source_account"
Fund your testnet account with XLM via Friendbot.

---

## Next Steps

1. **Run examples** - Try each example script
2. **Modify parameters** - Experiment with different severity/findings
3. **Build your integration** - Adapt patterns for your app
4. **Read the docs** - See [../docs/INTEGRATION.md](../docs/INTEGRATION.md)

---

## Support

- **Issues:** [GitHub Issues](https://github.com/Poltergeist-Team/poltergeist-ledger/issues)
- **Docs:** [Main README](../README.md)
- **API Reference:** [docs/API.md](../docs/API.md)
