# Integration Guide

How to integrate Poltergeist Ledger into your application.

## Quick Start

### 1. Install SDK

```bash
npm install @poltergeist-team/poltergeist-kit
```

### 2. Initialize Contract Client

```typescript
import { Client } from '@poltergeist-team/poltergeist-kit';

const contract = new Client({
  contractId: 'CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R',
  network: 'testnet', // or 'mainnet'
  rpcUrl: 'https://soroban-testnet.stellar.org', // optional
});
```

### 3. Anchor a Report

```typescript
import crypto from 'crypto';

// 1. Generate hash of your report
const report = JSON.stringify({
  analyst: 'John Doe',
  findings: ['SQL injection', 'XSS vulnerability'],
  date: '2026-12-05',
  account: 'example.com',
});

const hash = crypto
  .createHash('sha256')
  .update(report)
  .digest(); // Buffer

// 2. Call anchor() on contract
const result = await contract.anchor({
  analyst: 'GBRPYHIL2CI3WHZDTOOQFC6EB4CGQWF57JSXGW4733FOALXIANSLL2LI',
  hash,
  severity: 2, // 1=Low, 2=Medium, 3=High
  findings: 2, // Number of findings
  scenario: 'upload', // Type of investigation
});

console.log('Report anchored!');
console.log('Timestamp:', new Date(result.anchored_at * 1000));
console.log('Hash:', result.hash.toString('hex'));
```

### 4. Retrieve and Verify

```typescript
// Get report by hash
const report = await contract.getReport(hash);

if (report) {
  console.log('Found report:');
  console.log(`  Analyst: ${report.analyst}`);
  console.log(`  Severity: ${report.severity}`);
  console.log(`  Findings: ${report.findings}`);
  console.log(`  Anchored: ${new Date(report.anchored_at * 1000).toISOString()}`);
} else {
  console.log('Report not found on-chain');
}

// Get analyst stats
const count = await contract.getAnalystCount(
  'GBRPYHIL2CI3WHZDTOOQFC6EB4CGQWF57JSXGW4733FOALXIANSLL2LI'
);
console.log(`Total reports by analyst: ${count}`);
```

---

## Full Example: React App

```typescript
import React, { useState } from 'react';
import { Client } from '@poltergeist-team/poltergeist-kit';
import crypto from 'crypto';

const contract = new Client({
  contractId: 'CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R',
  network: 'testnet',
});

export default function AnchorReport() {
  const [loading, setLoading] = useState(false);
  const [result, setResult] = useState(null);
  const [error, setError] = useState(null);

  const handleAnchor = async (formData) => {
    try {
      setLoading(true);
      setError(null);

      // 1. Validate analyst has wallet connected
      const userAddress = window.stellar?.publicKey;
      if (!userAddress) {
        throw new Error('Please connect your Stellar wallet');
      }

      // 2. Generate hash of report
      const reportContent = JSON.stringify({
        title: formData.title,
        findings: formData.findings,
        severity: formData.severity,
        timestamp: new Date().toISOString(),
      });

      const hash = crypto
        .createHash('sha256')
        .update(reportContent)
        .digest();

      // 3. Call contract
      const tx = await contract.anchor({
        analyst: userAddress,
        hash,
        severity: parseInt(formData.severity),
        findings: formData.findings.split('\n').length,
        scenario: formData.scenario,
      });

      // 4. Show success
      setResult({
        success: true,
        hash: hash.toString('hex'),
        timestamp: new Date(tx.anchored_at * 1000).toISOString(),
        txLink: `https://stellar.expert/explorer/testnet/tx/${tx.id}`,
      });
    } catch (err) {
      setError(err.message);
    } finally {
      setLoading(false);
    }
  };

  if (result?.success) {
    return (
      <div className="success">
        <h2>✓ Report Anchored!</h2>
        <p>Hash: <code>{result.hash}</code></p>
        <p>Timestamp: {result.timestamp}</p>
        <a href={result.txLink} target="_blank" rel="noopener noreferrer">
          View on Stellar
        </a>
      </div>
    );
  }

  return (
    <form onSubmit={(e) => {
      e.preventDefault();
      const formData = new FormData(e.target);
      handleAnchor(Object.fromEntries(formData));
    }}>
      <input
        type="text"
        name="title"
        placeholder="Report Title"
        required
      />

      <textarea
        name="findings"
        placeholder="Findings (one per line)"
        required
      />

      <select name="severity" required>
        <option value="">Select Severity</option>
        <option value="1">Low</option>
        <option value="2">Medium</option>
        <option value="3">High</option>
      </select>

      <select name="scenario" required>
        <option value="">Select Scenario</option>
        <option value="upload">Unauthorized Upload</option>
        <option value="port_scan">Port Scan</option>
        <option value="brute_force">Brute Force</option>
        <option value="data_exfiltration">Data Exfiltration</option>
        <option value="stellar_account">Stellar Account</option>
      </select>

      <button type="submit" disabled={loading}>
        {loading ? 'Anchoring...' : 'Anchor Report'}
      </button>

      {error && <div className="error">{error}</div>}
    </form>
  );
}
```

---

## Backend Integration (Node.js/Express)

```typescript
import express from 'express';
import { Client } from '@poltergeist-team/poltergeist-kit';
import crypto from 'crypto';

const app = express();
app.use(express.json());

const contract = new Client({
  contractId: 'CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R',
  network: 'testnet',
});

// Store reports in database
interface StoredReport {
  id: string;
  hash: string;
  analyst: string;
  content: string;
  anchored_at: number;
  created_at: Date;
}

const reports: Map<string, StoredReport> = new Map();

app.post('/api/reports', async (req, res) => {
  try {
    const { analyst, title, findings, severity, scenario, content } = req.body;

    // Validate input
    if (!analyst || !title || !content) {
      return res.status(400).json({ error: 'Missing required fields' });
    }

    // Generate report hash
    const reportHash = crypto
      .createHash('sha256')
      .update(content)
      .digest();

    // Anchor on-chain
    const result = await contract.anchor({
      analyst,
      hash: reportHash,
      severity: parseInt(severity),
      findings: findings.length,
      scenario,
    });

    // Store in local database
    const report: StoredReport = {
      id: reportHash.toString('hex'),
      hash: reportHash.toString('hex'),
      analyst,
      content,
      anchored_at: result.anchored_at,
      created_at: new Date(),
    };

    reports.set(report.id, report);

    return res.json({
      id: report.id,
      anchored_at: new Date(result.anchored_at * 1000),
      onChain: true,
    });
  } catch (error) {
    console.error('Error anchoring report:', error);
    res.status(500).json({ error: error.message });
  }
});

app.get('/api/reports/:hash', async (req, res) => {
  try {
    const { hash } = req.params;

    // Check local database first
    const cached = reports.get(hash);
    if (cached) {
      return res.json(cached);
    }

    // Query blockchain
    const buffer = Buffer.from(hash, 'hex');
    const record = await contract.getReport(buffer);

    if (!record) {
      return res.status(404).json({ error: 'Report not found' });
    }

    return res.json({
      hash,
      analyst: record.analyst,
      severity: record.severity,
      findings: record.findings,
      anchored_at: new Date(record.anchored_at * 1000),
      scenario: record.scenario,
    });
  } catch (error) {
    res.status(500).json({ error: error.message });
  }
});

app.get('/api/analysts/:address/stats', async (req, res) => {
  try {
    const { address } = req.params;

    const count = await contract.getAnalystCount(address);

    return res.json({
      analyst: address,
      total_reports: count,
      reputation_score: count * 10, // Example scoring
    });
  } catch (error) {
    res.status(500).json({ error: error.message });
  }
});

app.listen(3000, () => console.log('Server running on port 3000'));
```

---

## Error Handling

### Standard Errors

```typescript
import { AnchorError } from '@poltergeist-team/poltergeist-kit';

try {
  await contract.anchor({
    analyst,
    hash,
    severity: 2,
    findings: 15,
    scenario: 'port_scan',
  });
} catch (error) {
  if (error.code === 1) {
    console.log('Report already anchored at this hash');
  } else if (error.code === 2) {
    console.log('Invalid severity (must be 1, 2, or 3)');
  } else if (error.code === 3) {
    console.log('Invalid findings count (must be > 0)');
  } else if (error.code === 14) {
    console.log('Contract is paused (emergency maintenance)');
  } else if (error.code === 15) {
    console.log('Not authorized (admin-only operation)');
  } else if (error.code === 16) {
    console.log('Analyst has been deactivated');
  } else {
    console.log('Unexpected error:', error.message);
  }
}
```

### Governance Errors

#### ContractPaused (Code 14)

Occurs when attempting to anchor reports while contract is paused by admin.

**Handling:**
```typescript
try {
  await contract.anchor(params);
} catch (error) {
  if (error.code === 14) {
    // Show user-friendly message
    alert('Service temporarily unavailable. Please try again later.');
    
    // Check governance state
    const state = await contract.getGovernance();
    console.log(`Contract paused: ${state.paused}`);
    
    // Retry logic (poll until unpause)
    await waitForUnpause(contract);
    return contract.anchor(params);
  }
}

async function waitForUnpause(contract, interval = 5000) {
  while (true) {
    const state = await contract.getGovernance();
    if (!state.paused) return;
    await new Promise(resolve => setTimeout(resolve, interval));
  }
}
```

#### AnalystDeactivated (Code 16)

Occurs when a deactivated analyst attempts to anchor reports.

**Handling:**
```typescript
try {
  await contract.anchor(params);
} catch (error) {
  if (error.code === 16) {
    // Check analyst status
    const active = await contract.isAnalystActive(analyst);
    
    if (!active) {
      alert('Your account has been deactivated. Contact admin.');
      
      // Log incident
      console.error(`Deactivated analyst attempted anchor: ${analyst}`);
      
      // Redirect to support
      window.location.href = '/support';
    }
  }
}
```

**Pre-flight Check (Recommended):**
```typescript
// Before allowing analyst to submit report
async function checkAnalystStatus(analyst) {
  const active = await contract.isAnalystActive(analyst);
  
  if (!active) {
    throw new Error('Account deactivated. Please contact admin.');
  }
  
  return true;
}

// In form submission
const handleSubmit = async (formData) => {
  await checkAnalystStatus(userAddress); // Check first
  await contract.anchor(formData);       // Then anchor
};
```

#### NotAuthorized (Code 15)

Occurs when non-admin attempts admin-only operations.

**Handling:**
```typescript
try {
  await contract.pause(); // Admin-only
} catch (error) {
  if (error.code === 15) {
    // Verify admin status
    const state = await contract.getGovernance();
    const isAdmin = state.admin === userAddress;
    
    if (!isAdmin) {
      alert('Admin privileges required');
      console.log(`Admin: ${state.admin}, User: ${userAddress}`);
    }
  }
}
```

---

## Wallet Integration

### Freighter (Browser Extension)

```typescript
import { RequestNetworkError, submitTx } from '@stellar/freighter-api';

// User connects wallet
const publicKey = await window.freighter.getPublicKey();

// Sign transaction
const signedXDR = await window.freighter.signTransaction(xdr, {
  networkPassphrase: 'Test SDF Network ; September 2015',
});

// Submit
const tx = await submitTx(signedXDR, 'https://soroban-testnet.stellar.org');
```

### Albedo (Remote Signing)

```typescript
import albedo from '@albedo/sdk';

// Request signing
const result = await albedo.tx({
  xdr: txXdr,
  network: 'test',
});

// Submit signed transaction
```

---

## Testing

### Unit Test Example

```typescript
import { Client } from '@poltergeist-team/poltergeist-kit';
import crypto from 'crypto';

describe('Poltergeist Integration', () => {
  let contract: Client;

  beforeAll(() => {
    contract = new Client({
      contractId: 'CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R',
      network: 'testnet',
    });
  });

  test('anchors report successfully', async () => {
    const hash = crypto.randomBytes(32);
    const analyst = 'GBRPYHIL2CI3WHZDTOOQFC6EB4CGQWF57JSXGW4733FOALXIANSLL2LI';

    const result = await contract.anchor({
      analyst,
      hash,
      severity: 2,
      findings: 5,
      scenario: 'port_scan',
    });

    expect(result.severity).toBe(2);
    expect(result.findings).toBe(5);
    expect(result.anchored_at).toBeGreaterThan(0);
  });

  test('retrieves anchored report', async () => {
    const hash = crypto.randomBytes(32);
    const analyst = 'GBRPYHIL2CI3WHZDTOOQFC6EB4CGQWF57JSXGW4733FOALXIANSLL2LI';

    // Anchor
    await contract.anchor({
      analyst,
      hash,
      severity: 3,
      findings: 10,
      scenario: 'data_exfiltration',
    });

    // Retrieve
    const report = await contract.getReport(hash);

    expect(report).toBeDefined();
    expect(report?.severity).toBe(3);
    expect(report?.findings).toBe(10);
  });

  test('prevents duplicate anchoring', async () => {
    const hash = crypto.randomBytes(32);
    const analyst = 'GBRPYHIL2CI3WHZDTOOQFC6EB4CGQWF57JSXGW4733FOALXIANSLL2LI';

    // First anchor
    await contract.anchor({
      analyst,
      hash,
      severity: 1,
      findings: 2,
      scenario: 'upload',
    });

    // Second anchor should fail
    await expect(
      contract.anchor({
        analyst,
        hash,
        severity: 1,
        findings: 2,
        scenario: 'upload',
      })
    ).rejects.toThrow('AlreadyAnchored');
  });
});
```

---

## Performance Considerations

1. **Caching**
   - Cache report lookups to reduce RPC calls
   - TTL entries expire after 1 year; store important records off-chain

2. **Batch Operations**
   - Queue multiple anchors and submit as batch if possible
   - Reduces number of transactions

3. **Network Selection**
   - Use testnet for development
   - Use mainnet for production (after audit)

4. **RPC Optimization**
   - Use public RPC endpoint or private node
   - Consider rate limits and retry logic

---

## Common Patterns

### Pattern 1: Governance-Aware Anchoring
```typescript
// Check governance before anchoring
async function safeAnchor(params) {
  // 1. Check if contract is paused
  const governance = await contract.getGovernance();
  if (governance.paused) {
    throw new Error('Contract is currently paused');
  }
  
  // 2. Check if analyst is active
  const active = await contract.isAnalystActive(params.analyst);
  if (!active) {
    throw new Error('Analyst account is deactivated');
  }
  
  // 3. Proceed with anchor
  return await contract.anchor(params);
}
```

### Pattern 2: Report Verification
```typescript
// User provides hash to verify
const userHash = Buffer.from(userProvidedHash, 'hex');
const report = await contract.getReport(userHash);

if (report) {
  console.log('✓ Report verified on-chain');
  console.log(`  Analyst: ${report.analyst}`);
  console.log(`  Severity: ${report.severity}`);
} else {
  console.log('✗ Report not found on-chain');
}
```

### Pattern 3: Analyst Leaderboard
```typescript
// Get top analysts by report count
const analysts = [...]; // Your analyst list

const stats = await Promise.all(
  analysts.map(async (address) => ({
    address,
    reports: await contract.getAnalystCount(address),
  }))
);

const top10 = stats
  .sort((a, b) => b.reports - a.reports)
  .slice(0, 10);
```

### Pattern 4: Analyst Report Search
```typescript
// Search all reports by specific analyst
async function getAnalystReports(analyst) {
  const reports = [];
  let offset = 0;
  const limit = 100; // Max per page
  
  while (true) {
    const page = await contract.getAnalystReports({
      analyst,
      limit,
      offset,
    });
    
    if (page.length === 0) break;
    
    reports.push(...page);
    offset += limit;
    
    if (page.length < limit) break; // Last page
  }
  
  return reports;
}
```

### Pattern 5: Severity Filter Dashboard
```typescript
// Build severity-based dashboard
async function getSeverityBreakdown() {
  const [low, medium, high] = await Promise.all([
    contract.getReportsBySeverity({ severity: 1, limit: 100, offset: 0 }),
    contract.getReportsBySeverity({ severity: 2, limit: 100, offset: 0 }),
    contract.getReportsBySeverity({ severity: 3, limit: 100, offset: 0 }),
  ]);
  
  return {
    low: low.length,
    medium: medium.length,
    high: high.length,
    total: low.length + medium.length + high.length,
  };
}
```

### Pattern 6: Event-Driven Indexing
```typescript
// Watch for new anchor events
contract.on('anchor', (analyst, record) => {
  console.log(`New report anchored by ${analyst}`);
  
  // Index in database
  db.reports.insert({
    hash: record.hash.toString('hex'),
    analyst,
    severity: record.severity,
    findings: record.findings,
    anchored_at: new Date(record.anchored_at * 1000),
    indexed_at: new Date(),
  });
});
```

---

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Contract not found" | Verify Contract ID and network (testnet vs mainnet) |
| "Authorization required" | Ensure analyst is connected and signing |
| "Invalid hash" | Hash must be exactly 32 bytes, generated via SHA-256 |
| "RPC timeout" | Check network connectivity; try different RPC endpoint |
| "Already anchored" | Report with that hash exists; use different report or hash |
| "Contract paused" (Code 14) | Contract in emergency maintenance; check `getGovernance()` and retry when unpaused |
| "Analyst deactivated" (Code 16) | Analyst account revoked by admin; use `isAnalystActive()` to verify status |
| "Not authorized" (Code 15) | Operation requires admin privileges; verify with `getGovernance()` |

---

## Support & Resources

- **Documentation**: See [API.md](./API.md) and [DEPLOYMENT.md](./DEPLOYMENT.md)
- **SDK**: https://github.com/Poltergeist-Team/poltergeist-kit
- **Issues**: https://github.com/Poltergeist-Team/poltergeist-ledger/issues
- **Contact**: @k-deejah on Telegram
