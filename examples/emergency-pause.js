/**
 * Example: Emergency Pause/Unpause Contract
 * 
 * This example demonstrates how to use the governance functions to pause
 * and unpause the Poltergeist Ledger contract during emergencies.
 * 
 * Use Cases:
 * - Security incident detected
 * - Critical bug discovered
 * - Scheduled maintenance
 * - Regulatory compliance
 * 
 * Prerequisites:
 * - Node.js v18+
 * - stellar-sdk installed: npm install @stellar/stellar-sdk
 * - Admin account with XLM (must be initialized via initialize_governance)
 */

const StellarSdk = require('@stellar/stellar-sdk');

// Configuration
const CONTRACT_ID = 'CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R';
const NETWORK_PASSPHRASE = StellarSdk.Networks.TESTNET;
const HORIZON_URL = 'https://horizon-testnet.stellar.org';

/**
 * Check current governance state
 * @returns {Object} { admin: string, paused: boolean }
 */
async function checkGovernanceState() {
  try {
    const server = new StellarSdk.Horizon.Server(HORIZON_URL);
    const contract = new StellarSdk.Contract(CONTRACT_ID);
    
    // Create a temporary account for read-only operation
    const sourceKeypair = StellarSdk.Keypair.random();
    const account = await server.loadAccount(sourceKeypair.publicKey()).catch(() => {
      // If account doesn't exist, create a fake account for simulation
      return new StellarSdk.Account(sourceKeypair.publicKey(), '0');
    });
    
    const transaction = new StellarSdk.TransactionBuilder(account, {
      fee: StellarSdk.BASE_FEE,
      networkPassphrase: NETWORK_PASSPHRASE,
    })
      .addOperation(contract.call('get_governance'))
      .setTimeout(30)
      .build();
    
    // Simulate transaction to get result without submitting
    const response = await server.simulateTransaction(transaction);
    
    if (response.results && response.results.length > 0) {
      const result = response.results[0].xdr;
      // Parse result (simplified - actual parsing depends on response structure)
      console.log('📊 Governance State:', result);
      return result;
    }
    
    return null;
  } catch (error) {
    console.error('❌ Error checking governance:', error.message);
    throw error;
  }
}

/**
 * Pause the contract (admin-only)
 * @param {string} adminSecretKey - Admin's Stellar secret key
 */
async function pauseContract(adminSecretKey) {
  try {
    const sourceKeypair = StellarSdk.Keypair.fromSecret(adminSecretKey);
    const server = new StellarSdk.Horizon.Server(HORIZON_URL);
    
    console.log('⏸️  Pausing contract...');
    console.log('Admin:', sourceKeypair.publicKey());
    
    // Load account
    const account = await server.loadAccount(sourceKeypair.publicKey());
    
    // Build transaction to call pause()
    const contract = new StellarSdk.Contract(CONTRACT_ID);
    
    const transaction = new StellarSdk.TransactionBuilder(account, {
      fee: StellarSdk.BASE_FEE,
      networkPassphrase: NETWORK_PASSPHRASE,
    })
      .addOperation(contract.call('pause'))
      .setTimeout(30)
      .build();
    
    // Sign and submit
    transaction.sign(sourceKeypair);
    
    console.log('📤 Submitting transaction...');
    const response = await server.submitTransaction(transaction);
    
    console.log('✅ Contract paused successfully!');
    console.log('Transaction Hash:', response.hash);
    console.log('Ledger:', response.ledger);
    console.log('⚠️  All anchor operations are now blocked until unpause');
    console.log('View on StellarExpert:', `https://stellar.expert/explorer/testnet/tx/${response.hash}`);
    
    return response;
    
  } catch (error) {
    if (error.message.includes('NotAuthorized')) {
      console.error('❌ Error: Only admin can pause the contract');
    } else {
      console.error('❌ Error pausing contract:', error.message);
    }
    throw error;
  }
}

/**
 * Unpause the contract (admin-only)
 * @param {string} adminSecretKey - Admin's Stellar secret key
 */
async function unpauseContract(adminSecretKey) {
  try {
    const sourceKeypair = StellarSdk.Keypair.fromSecret(adminSecretKey);
    const server = new StellarSdk.Horizon.Server(HORIZON_URL);
    
    console.log('▶️  Resuming contract operations...');
    console.log('Admin:', sourceKeypair.publicKey());
    
    // Load account
    const account = await server.loadAccount(sourceKeypair.publicKey());
    
    // Build transaction to call unpause()
    const contract = new StellarSdk.Contract(CONTRACT_ID);
    
    const transaction = new StellarSdk.TransactionBuilder(account, {
      fee: StellarSdk.BASE_FEE,
      networkPassphrase: NETWORK_PASSPHRASE,
    })
      .addOperation(contract.call('unpause'))
      .setTimeout(30)
      .build();
    
    // Sign and submit
    transaction.sign(sourceKeypair);
    
    console.log('📤 Submitting transaction...');
    const response = await server.submitTransaction(transaction);
    
    console.log('✅ Contract unpaused successfully!');
    console.log('Transaction Hash:', response.hash);
    console.log('Ledger:', response.ledger);
    console.log('✓ Normal operations resumed');
    console.log('View on StellarExpert:', `https://stellar.expert/explorer/testnet/tx/${response.hash}`);
    
    return response;
    
  } catch (error) {
    if (error.message.includes('NotAuthorized')) {
      console.error('❌ Error: Only admin can unpause the contract');
    } else {
      console.error('❌ Error unpausing contract:', error.message);
    }
    throw error;
  }
}

/**
 * Emergency pause workflow
 * 
 * Demonstrates complete pause → verify → unpause flow
 */
async function emergencyPauseWorkflow(adminSecretKey) {
  console.log('🚨 EMERGENCY PAUSE WORKFLOW');
  console.log('=' .repeat(50));
  
  try {
    // Step 1: Check current state
    console.log('\n📊 Step 1: Check current governance state');
    await checkGovernanceState();
    
    // Step 2: Pause contract
    console.log('\n⏸️  Step 2: Pause contract (emergency halt)');
    await pauseContract(adminSecretKey);
    
    // Step 3: Verify pause
    console.log('\n🔍 Step 3: Verify contract is paused');
    await checkGovernanceState();
    
    // Step 4: Wait for issue resolution (simulated)
    console.log('\n⏳ Step 4: Resolving issue...');
    console.log('(In production: fix vulnerability, deploy patch, verify)');
    await new Promise(resolve => setTimeout(resolve, 2000));
    
    // Step 5: Unpause contract
    console.log('\n▶️  Step 5: Resume operations');
    await unpauseContract(adminSecretKey);
    
    // Step 6: Verify unpause
    console.log('\n✅ Step 6: Verify contract is active');
    await checkGovernanceState();
    
    console.log('\n' + '='.repeat(50));
    console.log('✅ Emergency workflow completed successfully!');
    
  } catch (error) {
    console.error('\n❌ Emergency workflow failed:', error);
    process.exit(1);
  }
}

/**
 * Example Usage
 */
async function main() {
  // Replace with your actual admin secret key
  const ADMIN_SECRET_KEY = 'SXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX';
  
  const args = process.argv.slice(2);
  const command = args[0] || 'workflow';
  
  try {
    switch (command) {
      case 'pause':
        await pauseContract(ADMIN_SECRET_KEY);
        break;
        
      case 'unpause':
        await unpauseContract(ADMIN_SECRET_KEY);
        break;
        
      case 'check':
        await checkGovernanceState();
        break;
        
      case 'workflow':
      default:
        await emergencyPauseWorkflow(ADMIN_SECRET_KEY);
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
║  POLTERGEIST LEDGER - EMERGENCY PAUSE EXAMPLE         ║
║                                                        ║
║  Usage:                                                ║
║    node emergency-pause.js [command]                   ║
║                                                        ║
║  Commands:                                             ║
║    workflow  - Run full pause/unpause workflow         ║
║    pause     - Pause contract (emergency halt)         ║
║    unpause   - Resume contract operations              ║
║    check     - Check current governance state          ║
║                                                        ║
║  ⚠️  Admin authorization required                      ║
╚════════════════════════════════════════════════════════╝
  `);
  
  main();
}

module.exports = { pauseContract, unpauseContract, checkGovernanceState };
