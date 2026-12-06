/**
 * Example: Anchor a Single Investigation Report
 * 
 * This example demonstrates how to anchor a forensic investigation
 * report hash on the Stellar blockchain using the Poltergeist Ledger contract.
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
 * Calculate SHA-256 hash of investigation report
 * @param {string} reportContent - The full investigation report text
 * @returns {Buffer} 32-byte hash
 */
function calculateReportHash(reportContent) {
  return crypto.createHash('sha256').update(reportContent).digest();
}

/**
 * Anchor a report hash on-chain
 * @param {string} analystSecretKey - Analyst's Stellar secret key
 * @param {string} reportContent - Investigation report content
 * @param {number} severity - 1=Low, 2=Medium, 3=High
 * @param {number} findings - Number of findings discovered
 * @param {string} scenario - Investigation type (e.g., 'port_scan')
 */
async function anchorReport(analystSecretKey, reportContent, severity, findings, scenario) {
  try {
    // Step 1: Setup
    const sourceKeypair = StellarSdk.Keypair.fromSecret(analystSecretKey);
    const server = new StellarSdk.Horizon.Server(HORIZON_URL);
    
    console.log('📋 Preparing to anchor report...');
    console.log('Analyst:', sourceKeypair.publicKey());
    
    // Step 2: Calculate report hash
    const reportHash = calculateReportHash(reportContent);
    console.log('Hash:', reportHash.toString('hex'));
    
    // Step 3: Load account
    const account = await server.loadAccount(sourceKeypair.publicKey());
    
    // Step 4: Build transaction to call anchor() function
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
    
    // Step 5: Sign transaction
    transaction.sign(sourceKeypair);
    
    // Step 6: Submit to network
    console.log('📤 Submitting transaction...');
    const response = await server.submitTransaction(transaction);
    
    console.log('✅ Report anchored successfully!');
    console.log('Transaction Hash:', response.hash);
    console.log('Ledger:', response.ledger);
    console.log('View on StellarExpert:', `https://stellar.expert/explorer/testnet/tx/${response.hash}`);
    
    return response;
    
  } catch (error) {
    console.error('❌ Error anchoring report:', error.message);
    throw error;
  }
}

/**
 * Example Usage
 */
async function main() {
  // Example investigation report
  const investigationReport = `
INVESTIGATION REPORT
====================
Date: 2024-01-15
Analyst: John Doe
Type: Port Scan Detection

FINDINGS:
1. Unauthorized port scan from IP 192.168.1.100
2. Scan targeted ports 22, 80, 443, 3306, 5432
3. Activity lasted 2 hours
4. Source: Internal network

RECOMMENDATION:
Block source IP and investigate workstation.
`;

  // Replace with your actual testnet secret key
  const ANALYST_SECRET_KEY = 'SXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX';
  
  // Anchor parameters
  const severity = 2;      // Medium severity
  const findings = 4;      // 4 findings discovered
  const scenario = 'port_scan';
  
  try {
    await anchorReport(
      ANALYST_SECRET_KEY,
      investigationReport,
      severity,
      findings,
      scenario
    );
  } catch (error) {
    console.error('Failed to anchor report:', error);
    process.exit(1);
  }
}

// Run if executed directly
if (require.main === module) {
  main();
}

module.exports = { anchorReport, calculateReportHash };
