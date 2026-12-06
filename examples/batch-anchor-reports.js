/**
 * Example: Batch Anchor Multiple Investigation Reports
 * 
 * This example demonstrates how to anchor up to 50 reports in a single
 * transaction, reducing fees by 10-20x for bulk audits.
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

/**
 * Calculate SHA-256 hash
 */
function calculateHash(content) {
  return crypto.createHash('sha256').update(content).digest();
}

/**
 * Batch anchor multiple reports in one transaction
 * @param {string} analystSecretKey - Analyst's Stellar secret key
 * @param {Array} reports - Array of report objects
 */
async function batchAnchorReports(analystSecretKey, reports) {
  try {
    console.log(`📦 Preparing to batch anchor ${reports.length} reports...`);
    
    // Validation
    if (reports.length === 0) {
      throw new Error('Reports array cannot be empty');
    }
    if (reports.length > 50) {
      throw new Error('Cannot batch more than 50 reports at once');
    }
    
    // Setup
    const sourceKeypair = StellarSdk.Keypair.fromSecret(analystSecretKey);
    const server = new StellarSdk.Horizon.Server(HORIZON_URL);
    
    console.log('Analyst:', sourceKeypair.publicKey());
    
    // Load account
    const account = await server.loadAccount(sourceKeypair.publicKey());
    
    // Convert reports to ReportMetadata structs
    const reportMetadataArray = reports.map(report => {
      const hash = calculateHash(report.content);
      console.log(`  - ${report.scenario}: ${hash.toString('hex').substring(0, 16)}...`);
      
      return StellarSdk.xdr.ScVal.scvMap([
        new StellarSdk.xdr.ScMapEntry({
          key: StellarSdk.xdr.ScVal.scvSymbol('hash'),
          val: StellarSdk.xdr.ScVal.scvBytes(hash)
        }),
        new StellarSdk.xdr.ScMapEntry({
          key: StellarSdk.xdr.ScVal.scvSymbol('severity'),
          val: StellarSdk.nativeToScVal(report.severity, { type: 'u32' })
        }),
        new StellarSdk.xdr.ScMapEntry({
          key: StellarSdk.xdr.ScVal.scvSymbol('findings'),
          val: StellarSdk.nativeToScVal(report.findings, { type: 'u32' })
        }),
        new StellarSdk.xdr.ScMapEntry({
          key: StellarSdk.xdr.ScVal.scvSymbol('scenario'),
          val: StellarSdk.xdr.ScVal.scvSymbol(report.scenario)
        })
      ]);
    });
    
    // Build transaction
    const contract = new StellarSdk.Contract(CONTRACT_ID);
    
    const transaction = new StellarSdk.TransactionBuilder(account, {
      fee: (StellarSdk.BASE_FEE * 10).toString(), // Higher fee for batch operations
      networkPassphrase: NETWORK_PASSPHRASE,
    })
      .addOperation(
        contract.call(
          'batch_anchor',
          StellarSdk.Address.fromString(sourceKeypair.publicKey()).toScVal(),
          StellarSdk.xdr.ScVal.scvVec(reportMetadataArray)
        )
      )
      .setTimeout(60)
      .build();
    
    // Sign and submit
    transaction.sign(sourceKeypair);
    
    console.log('📤 Submitting batch transaction...');
    const response = await server.submitTransaction(transaction);
    
    console.log('✅ All reports anchored successfully!');
    console.log('Transaction Hash:', response.hash);
    console.log('Ledger:', response.ledger);
    console.log(`Cost saved: ~${reports.length - 1} separate transactions`);
    console.log('View on StellarExpert:', `https://stellar.expert/explorer/testnet/tx/${response.hash}`);
    
    return response;
    
  } catch (error) {
    console.error('❌ Error batch anchoring reports:', error.message);
    throw error;
  }
}

/**
 * Example Usage: Batch Anchor Weekly Security Reports
 */
async function main() {
  // Example: Weekly SOC reports from automated scans
  const weeklyReports = [
    {
      content: 'Report 1: Port scan detected on Monday 10:00 AM',
      severity: 2,
      findings: 5,
      scenario: 'port_scan'
    },
    {
      content: 'Report 2: Brute force attempt on SSH Tuesday 2:00 PM',
      severity: 3,
      findings: 15,
      scenario: 'brute_force'
    },
    {
      content: 'Report 3: Unauthorized file upload Wednesday 11:00 AM',
      severity: 2,
      findings: 3,
      scenario: 'upload'
    },
    {
      content: 'Report 4: Data exfiltration attempt Thursday 9:00 AM',
      severity: 3,
      findings: 8,
      scenario: 'data_exfiltration'
    },
    {
      content: 'Report 5: Weekly summary - All incidents resolved',
      severity: 1,
      findings: 2,
      scenario: 'upload'
    }
  ];
  
  // Replace with your actual testnet secret key
  const ANALYST_SECRET_KEY = 'SXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX';
  
  try {
    await batchAnchorReports(ANALYST_SECRET_KEY, weeklyReports);
  } catch (error) {
    console.error('Failed to batch anchor reports:', error);
    process.exit(1);
  }
}

// Run if executed directly
if (require.main === module) {
  main();
}

module.exports = { batchAnchorReports };
