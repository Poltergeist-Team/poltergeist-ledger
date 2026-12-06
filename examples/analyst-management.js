/**
 * Example: Analyst Activation Management
 * 
 * This example demonstrates how to manage analyst permissions using
 * deactivation and reactivation functions.
 * 
 * Use Cases:
 * - Remove compromised analyst accounts
 * - Suspend analysts for policy violations
 * - Restore permissions after review
 * - Verify analyst status before anchoring
 * 
 * Prerequisites:
 * - Node.js v18+
 * - stellar-sdk installed: npm install @stellar/stellar-sdk
 * - Admin account with XLM
 */

const StellarSdk = require('@stellar/stellar-sdk');

// Configuration
const CONTRACT_ID = 'CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R';
const NETWORK_PASSPHRASE = StellarSdk.Networks.TESTNET;
const HORIZON_URL = 'https://horizon-testnet.stellar.org';

/**
 * Check if an analyst is currently active
 * @param {string} analystAddress - Analyst's Stellar public key
 * @returns {boolean} true if active, false if deactivated
 */
async function isAnalystActive(analystAddress) {
  try {
    const server = new StellarSdk.Horizon.Server(HORIZON_URL);
    const contract = new StellarSdk.Contract(CONTRACT_ID);
    
    // Create temporary account for read-only operation
    const sourceKeypair = StellarSdk.Keypair.random();
    const account = await server.loadAccount(sourceKeypair.publicKey()).catch(() => {
      return new StellarSdk.Account(sourceKeypair.publicKey(), '0');
    });
    
    const transaction = new StellarSdk.TransactionBuilder(account, {
      fee: StellarSdk.BASE_FEE,
      networkPassphrase: NETWORK_PASSPHRASE,
    })
      .addOperation(
        contract.call(
          'is_analyst_active',
          StellarSdk.Address.fromString(analystAddress).toScVal()
        )
      )
      .setTimeout(30)
      .build();
    
    // Simulate transaction
    const response = await server.simulateTransaction(transaction);
    
    if (response.results && response.results.length > 0) {
      const result = response.results[0].xdr;
      // Parse boolean result (simplified)
      console.log('Status:', result ? '✅ Active' : '❌ Deactivated');
      return result;
    }
    
    return false;
  } catch (error) {
    console.error('❌ Error checking analyst status:', error.message);
    throw error;
  }
}

/**
 * Deactivate an analyst (admin-only)
 * @param {string} adminSecretKey - Admin's Stellar secret key
 * @param {string} analystAddress - Analyst to deactivate
 */
async function deactivateAnalyst(adminSecretKey, analystAddress) {
  try {
    const sourceKeypair = StellarSdk.Keypair.fromSecret(adminSecretKey);
    const server = new StellarSdk.Horizon.Server(HORIZON_URL);
    
    console.log('🚫 Deactivating analyst...');
    console.log('Admin:', sourceKeypair.publicKey());
    console.log('Target Analyst:', analystAddress);
    
    // Load account
    const account = await server.loadAccount(sourceKeypair.publicKey());
    
    // Build transaction to call deactivate_analyst()
    const contract = new StellarSdk.Contract(CONTRACT_ID);
    
    const transaction = new StellarSdk.TransactionBuilder(account, {
      fee: StellarSdk.BASE_FEE,
      networkPassphrase: NETWORK_PASSPHRASE,
    })
      .addOperation(
        contract.call(
          'deactivate_analyst',
          StellarSdk.Address.fromString(analystAddress).toScVal()
        )
      )
      .setTimeout(30)
      .build();
    
    // Sign and submit
    transaction.sign(sourceKeypair);
    
    console.log('📤 Submitting transaction...');
    const response = await server.submitTransaction(transaction);
    
    console.log('✅ Analyst deactivated successfully!');
    console.log('Transaction Hash:', response.hash);
    console.log('Ledger:', response.ledger);
    console.log('⚠️  Analyst can no longer anchor reports');
    console.log('View on StellarExpert:', `https://stellar.expert/explorer/testnet/tx/${response.hash}`);
    
    return response;
    
  } catch (error) {
    if (error.message.includes('NotAuthorized')) {
      console.error('❌ Error: Only admin can deactivate analysts');
    } else {
      console.error('❌ Error deactivating analyst:', error.message);
    }
    throw error;
  }
}

/**
 * Reactivate an analyst (admin-only)
 * @param {string} adminSecretKey - Admin's Stellar secret key
 * @param {string} analystAddress - Analyst to reactivate
 */
async function reactivateAnalyst(adminSecretKey, analystAddress) {
  try {
    const sourceKeypair = StellarSdk.Keypair.fromSecret(adminSecretKey);
    const server = new StellarSdk.Horizon.Server(HORIZON_URL);
    
    console.log('✅ Reactivating analyst...');
    console.log('Admin:', sourceKeypair.publicKey());
    console.log('Target Analyst:', analystAddress);
    
    // Load account
    const account = await server.loadAccount(sourceKeypair.publicKey());
    
    // Build transaction to call reactivate_analyst()
    const contract = new StellarSdk.Contract(CONTRACT_ID);
    
    const transaction = new StellarSdk.TransactionBuilder(account, {
      fee: StellarSdk.BASE_FEE,
      networkPassphrase: NETWORK_PASSPHRASE,
    })
      .addOperation(
        contract.call(
          'reactivate_analyst',
          StellarSdk.Address.fromString(analystAddress).toScVal()
        )
      )
      .setTimeout(30)
      .build();
    
    // Sign and submit
    transaction.sign(sourceKeypair);
    
    console.log('📤 Submitting transaction...');
    const response = await server.submitTransaction(transaction);
    
    console.log('✅ Analyst reactivated successfully!');
    console.log('Transaction Hash:', response.hash);
    console.log('Ledger:', response.ledger);
    console.log('✓ Analyst can now anchor reports');
    console.log('View on StellarExpert:', `https://stellar.expert/explorer/testnet/tx/${response.hash}`);
    
    return response;
    
  } catch (error) {
    if (error.message.includes('NotAuthorized')) {
      console.error('❌ Error: Only admin can reactivate analysts');
    } else {
      console.error('❌ Error reactivating analyst:', error.message);
    }
    throw error;
  }
}

/**
 * Complete analyst management workflow
 * 
 * Demonstrates: check status → deactivate → verify → reactivate → verify
 */
async function analystManagementWorkflow(adminSecretKey, analystAddress) {
  console.log('👥 ANALYST MANAGEMENT WORKFLOW');
  console.log('=' .repeat(50));
  
  try {
    // Step 1: Check initial status
    console.log('\n📊 Step 1: Check initial analyst status');
    console.log('Analyst:', analystAddress);
    await isAnalystActive(analystAddress);
    
    // Step 2: Deactivate analyst
    console.log('\n🚫 Step 2: Deactivate analyst');
    console.log('Reason: Policy violation / Security incident');
    await deactivateAnalyst(adminSecretKey, analystAddress);
    
    // Step 3: Verify deactivation
    console.log('\n🔍 Step 3: Verify analyst is deactivated');
    await isAnalystActive(analystAddress);
    
    // Step 4: Simulate review period
    console.log('\n⏳ Step 4: Review period...');
    console.log('(In production: investigate incident, verify resolution)');
    await new Promise(resolve => setTimeout(resolve, 2000));
    
    // Step 5: Reactivate analyst
    console.log('\n✅ Step 5: Reactivate analyst');
    console.log('Resolution: Issue resolved, analyst cleared');
    await reactivateAnalyst(adminSecretKey, analystAddress);
    
    // Step 6: Verify reactivation
    console.log('\n✓ Step 6: Verify analyst is active');
    await isAnalystActive(analystAddress);
    
    console.log('\n' + '='.repeat(50));
    console.log('✅ Analyst management workflow completed!');
    
  } catch (error) {
    console.error('\n❌ Workflow failed:', error);
    process.exit(1);
  }
}

/**
 * Bulk deactivation example
 * 
 * Deactivate multiple analysts in one workflow
 */
async function bulkDeactivation(adminSecretKey, analystAddresses) {
  console.log('🚫 BULK ANALYST DEACTIVATION');
  console.log('=' .repeat(50));
  console.log(`Deactivating ${analystAddresses.length} analysts...`);
  
  const results = [];
  
  for (const analyst of analystAddresses) {
    try {
      console.log(`\n🔄 Processing: ${analyst}`);
      await deactivateAnalyst(adminSecretKey, analyst);
      results.push({ analyst, success: true });
    } catch (error) {
      console.error(`❌ Failed for ${analyst}:`, error.message);
      results.push({ analyst, success: false, error: error.message });
    }
  }
  
  console.log('\n' + '='.repeat(50));
  console.log('📊 BULK DEACTIVATION SUMMARY');
  console.log('=' .repeat(50));
  
  const successful = results.filter(r => r.success).length;
  const failed = results.filter(r => !r.success).length;
  
  console.log(`✅ Successful: ${successful}/${analystAddresses.length}`);
  console.log(`❌ Failed: ${failed}/${analystAddresses.length}`);
  
  if (failed > 0) {
    console.log('\nFailed Analysts:');
    results.filter(r => !r.success).forEach(r => {
      console.log(`  - ${r.analyst}: ${r.error}`);
    });
  }
  
  return results;
}

/**
 * Example Usage
 */
async function main() {
  // Replace with your actual keys
  const ADMIN_SECRET_KEY = 'SXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX';
  const ANALYST_ADDRESS = 'GXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX';
  
  const args = process.argv.slice(2);
  const command = args[0] || 'workflow';
  const targetAnalyst = args[1] || ANALYST_ADDRESS;
  
  try {
    switch (command) {
      case 'deactivate':
        await deactivateAnalyst(ADMIN_SECRET_KEY, targetAnalyst);
        break;
        
      case 'reactivate':
        await reactivateAnalyst(ADMIN_SECRET_KEY, targetAnalyst);
        break;
        
      case 'check':
        console.log('Checking analyst:', targetAnalyst);
        await isAnalystActive(targetAnalyst);
        break;
        
      case 'bulk':
        // Example: deactivate multiple analysts
        const analysts = [
          'GANALYST1XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX',
          'GANALYST2XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX',
          'GANALYST3XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX',
        ];
        await bulkDeactivation(ADMIN_SECRET_KEY, analysts);
        break;
        
      case 'workflow':
      default:
        await analystManagementWorkflow(ADMIN_SECRET_KEY, targetAnalyst);
        break;
    }
  } catch (error) {
    console.error('Failed:', error.message);
    process.exit(1);
  }
}

// Run if executed directly
if (require.main === module) {
  console.log(`
╔════════════════════════════════════════════════════════╗
║  POLTERGEIST LEDGER - ANALYST MANAGEMENT EXAMPLE      ║
║                                                        ║
║  Usage:                                                ║
║    node analyst-management.js [command] [analyst]      ║
║                                                        ║
║  Commands:                                             ║
║    workflow    - Run full deactivate/reactivate flow   ║
║    deactivate  - Deactivate analyst                    ║
║    reactivate  - Reactivate analyst                    ║
║    check       - Check analyst status                  ║
║    bulk        - Bulk deactivate multiple analysts     ║
║                                                        ║
║  ⚠️  Admin authorization required                      ║
╚════════════════════════════════════════════════════════╝
  `);
  
  main();
}

module.exports = {
  deactivateAnalyst,
  reactivateAnalyst,
  isAnalystActive,
  bulkDeactivation,
};
