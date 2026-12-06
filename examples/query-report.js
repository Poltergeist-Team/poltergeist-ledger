/**
 * Example: Query Report by Hash
 * 
 * Retrieve an anchored report's metadata from the blockchain.
 * 
 * Usage: node query-report.js <report-hash-hex>
 */

const StellarSdk = require('@stellar/stellar-sdk');

// Configuration
const CONTRACT_ID = 'CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R';
const NETWORK_PASSPHRASE = StellarSdk.Networks.TESTNET;
const HORIZON_URL = 'https://horizon-testnet.stellar.org';

/**
 * Query a report by its hash
 */
async function queryReport(hashHex) {
  try {
    console.log('🔍 Querying report...');
    console.log('Hash:', hashHex);
    console.log('');
    
    const server = new StellarSdk.Horizon.Server(HORIZON_URL);
    const contract = new StellarSdk.Contract(CONTRACT_ID);
    
    // Convert hex string to Buffer
    const hashBuffer = Buffer.from(hashHex, 'hex');
    if (hashBuffer.length !== 32) {
      throw new Error('Hash must be exactly 32 bytes (64 hex characters)');
    }
    
    // Call get_report function
    const response = await server.getContractData(
      CONTRACT_ID,
      StellarSdk.xdr.ScVal.scvBytes(hashBuffer),
      StellarSdk.Durability.persistent()
    );
    
    if (!response || !response.val) {
      console.log('❌ Report not found');
      console.log('This hash has not been anchored on-chain.');
      return null;
    }
    
    // Parse report data
    const reportData = response.val;
    console.log('✅ Report found!');
    console.log('');
    console.log('============================================');
    console.log('REPORT DETAILS');
    console.log('============================================');
    
    // Note: Actual parsing depends on ScVal structure
    // This is a simplified version
    console.log('Hash:', hashHex);
    console.log('Status: Anchored on-chain');
    console.log('');
    console.log('View on StellarExpert:');
    console.log(`https://stellar.expert/explorer/testnet/contract/${CONTRACT_ID}`);
    console.log('============================================');
    
    return reportData;
    
  } catch (error) {
    if (error.message.includes('Not Found')) {
      console.log('❌ Report not found');
      console.log('This hash has not been anchored on-chain.');
      return null;
    }
    console.error('❌ Error querying report:', error.message);
    throw error;
  }
}

/**
 * Example Usage
 */
async function main() {
  const args = process.argv.slice(2);
  
  if (args.length === 0) {
    console.log('Usage: node query-report.js <report-hash-hex>');
    console.log('');
    console.log('Example:');
    console.log('  node query-report.js a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2');
    process.exit(1);
  }
  
  const hashHex = args[0].replace(/^0x/, ''); // Remove 0x prefix if present
  
  try {
    await queryReport(hashHex);
  } catch (error) {
    console.error('Failed to query report:', error);
    process.exit(1);
  }
}

// Run if executed directly
if (require.main === module) {
  main();
}

module.exports = { queryReport };
