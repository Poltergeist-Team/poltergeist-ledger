/**
 * Example: Investigation Chain (Parent-Child Reports)
 * 
 * Demonstrates linking follow-up investigations to parent reports,
 * creating a complete audit trail:
 * 
 * Initial breach (high) → Follow-up (medium) → Final verification (low)
 * 
 * Prerequisites:
 * - Node.js v18+
 * - stellar-sdk installed: npm install @stellar/stellar-sdk
 * - Testnet account with XLM
 */

const StellarSdk = require('@stellar/stellar-sdk');
const crypto = require('crypto');

// Configuration
const CONTRACT_ID = 'CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R';
const NETWORK_PASSPHRASE = StellarSdk.Networks.TESTNET;
const HORIZON_URL = 'https://horizon-testnet.stellar.org';

function calculateHash(content) {
  return crypto.createHash('sha256').update(content).digest();
}

/**
 * Anchor a report linked to a parent investigation
 */
async function anchorWithParent(
  analystSecretKey,
  reportContent,
  severity,
  findings,
  scenario,
  parentHash
) {
  try {
    const sourceKeypair = StellarSdk.Keypair.fromSecret(analystSecretKey);
    const server = new StellarSdk.Horizon.Server(HORIZON_URL);
    
    const reportHash = calculateHash(reportContent);
    console.log('Child Hash:', reportHash.toString('hex').substring(0, 32) + '...');
    console.log('Parent Hash:', parentHash.toString('hex').substring(0, 32) + '...');
    
    const account = await server.loadAccount(sourceKeypair.publicKey());
    const contract = new StellarSdk.Contract(CONTRACT_ID);
    
    const transaction = new StellarSdk.TransactionBuilder(account, {
      fee: StellarSdk.BASE_FEE,
      networkPassphrase: NETWORK_PASSPHRASE,
    })
      .addOperation(
        contract.call(
          'anchor_with_parent',
          StellarSdk.Address.fromString(sourceKeypair.publicKey()).toScVal(),
          StellarSdk.xdr.ScVal.scvBytes(reportHash),
          StellarSdk.nativeToScVal(severity, { type: 'u32' }),
          StellarSdk.nativeToScVal(findings, { type: 'u32' }),
          StellarSdk.xdr.ScVal.scvSymbol(scenario),
          StellarSdk.xdr.ScVal.scvBytes(parentHash)
        )
      )
      .setTimeout(30)
      .build();
    
    transaction.sign(sourceKeypair);
    
    console.log('📤 Submitting linked report...');
    const response = await server.submitTransaction(transaction);
    
    console.log('✅ Linked report anchored!');
    console.log('Transaction:', response.hash);
    
    return { response, hash: reportHash };
    
  } catch (error) {
    console.error('❌ Error anchoring linked report:', error.message);
    throw error;
  }
}

/**
 * Anchor initial report (no parent)
 */
async function anchorInitialReport(analystSecretKey, reportContent, severity, findings, scenario) {
  try {
    const sourceKeypair = StellarSdk.Keypair.fromSecret(analystSecretKey);
    const server = new StellarSdk.Horizon.Server(HORIZON_URL);
    
    const reportHash = calculateHash(reportContent);
    console.log('Initial Hash:', reportHash.toString('hex').substring(0, 32) + '...');
    
    const account = await server.loadAccount(sourceKeypair.publicKey());
    const contract = new StellarSdk.Contract(CONTRACT_ID);
    
    const transaction = new StellarSdk.TransactionBuilder(account, {
      fee: StellarSdk.BASE_FEE,
      networkPassphrase: NETWORK_PASSPHRASE,
    })
      .addOperation(
        contract.call(
          'anchor',
          StellarSdk.Address.fromString(sourceKeypair.publicKey()).toScVal(),
          StellarSdk.xdr.ScVal.scvBytes(reportHash),
          StellarSdk.nativeToScVal(severity, { type: 'u32' }),
          StellarSdk.nativeToScVal(findings, { type: 'u32' }),
          StellarSdk.xdr.ScVal.scvSymbol(scenario)
        )
      )
      .setTimeout(30)
      .build();
    
    transaction.sign(sourceKeypair);
    
    console.log('📤 Submitting initial report...');
    const response = await server.submitTransaction(transaction);
    
    console.log('✅ Initial report anchored!');
    console.log('Transaction:', response.hash);
    
    return { response, hash: reportHash };
    
  } catch (error) {
    console.error('❌ Error anchoring initial report:', error.message);
    throw error;
  }
}

/**
 * Example Usage: Security Breach Investigation Chain
 */
async function main() {
  const ANALYST_SECRET_KEY = 'SXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX';
  
  console.log('🔗 Creating Investigation Chain: Breach → Follow-up → Resolution\n');
  
  try {
    // Step 1: Initial breach investigation (high severity)
    console.log('--- STEP 1: Initial Breach Investigation ---');
    const initialReport = `
BREACH INVESTIGATION - INITIAL
===============================
Date: 2024-01-15 10:00
Severity: HIGH
Analyst: Jane Smith

FINDINGS:
1. Unauthorized access detected from IP 203.0.113.42
2. Credentials compromised: admin@company.com
3. Data accessed: customer database (500K records)
4. Access lasted 2 hours before detection
5. Attacker downloaded 50MB of data

IMMEDIATE ACTIONS:
- Disabled compromised account
- Blocked source IP
- Initiated forensic data capture
- Notified legal/compliance teams
`;
    
    const { hash: initialHash } = await anchorInitialReport(
      ANALYST_SECRET_KEY,
      initialReport,
      3,  // High severity
      5,  // 5 findings
      'breach'
    );
    
    console.log('\n⏳ Waiting 5 seconds before follow-up...\n');
    await new Promise(resolve => setTimeout(resolve, 5000));
    
    // Step 2: Follow-up investigation (medium severity)
    console.log('--- STEP 2: Follow-up Investigation ---');
    const followupReport = `
BREACH INVESTIGATION - FOLLOW-UP
=================================
Date: 2024-01-16 14:00
Severity: MEDIUM
Analyst: Jane Smith
Parent Investigation: ${initialHash.toString('hex')}

FINDINGS:
1. Source IP traced to known threat actor group
2. Attack vector: phishing email from Jan 10
3. Malware found on 2 workstations
4. No additional data exfiltration detected
5. Forensic timeline established

REMEDIATION:
- Cleaned infected workstations
- Updated email filters
- Mandatory security training scheduled
- Password reset for all admin accounts
`;
    
    const { hash: followupHash } = await anchorWithParent(
      ANALYST_SECRET_KEY,
      followupReport,
      2,  // Medium severity
      5,  // 5 findings
      'breach',
      initialHash
    );
    
    console.log('\n⏳ Waiting 5 seconds before final report...\n');
    await new Promise(resolve => setTimeout(resolve, 5000));
    
    // Step 3: Final verification (low severity)
    console.log('--- STEP 3: Final Verification ---');
    const finalReport = `
BREACH INVESTIGATION - FINAL VERIFICATION
==========================================
Date: 2024-01-20 09:00
Severity: LOW
Analyst: Jane Smith
Parent Investigation: ${followupHash.toString('hex')}

FINDINGS:
1. All compromised systems cleaned and verified
2. No suspicious activity for 72 hours
3. All staff completed security training
4. Enhanced monitoring in place

CONCLUSION:
Incident fully resolved. Customer notification sent.
No evidence of ongoing compromise.
Case closed.
`;
    
    await anchorWithParent(
      ANALYST_SECRET_KEY,
      finalReport,
      1,  // Low severity
      4,  // 4 findings
      'breach',
      followupHash
    );
    
    console.log('\n🎉 Investigation chain complete!');
    console.log('Full audit trail anchored on Stellar blockchain.');
    
  } catch (error) {
    console.error('Failed to create investigation chain:', error);
    process.exit(1);
  }
}

// Run if executed directly
if (require.main === module) {
  main();
}

module.exports = { anchorWithParent, anchorInitialReport };
