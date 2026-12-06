/**
 * Example: Query Analyst Statistics
 * 
 * Retrieve analyst reputation metrics and report statistics.
 * 
 * Usage: node query-analyst-stats.js <analyst-address>
 */

const StellarSdk = require('@stellar/stellar-sdk');

// Configuration
const CONTRACT_ID = 'CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R';
const NETWORK_PASSPHRASE = StellarSdk.Networks.TESTNET;
const HORIZON_URL = 'https://horizon-testnet.stellar.org';

/**
 * Query analyst statistics
 */
async function queryAnalystStats(analystAddress) {
  try {
    console.log('📊 Querying analyst statistics...');
    console.log('Analyst:', analystAddress);
    console.log('');
    
    const server = new StellarSdk.Horizon.Server(HORIZON_URL);
    const contract = new StellarSdk.Contract(CONTRACT_ID);
    
    // Create a temporary account for read-only operations
    const tempKeypair = StellarSdk.Keypair.random();
    
    console.log('Fetching data from contract...');
    
    // Note: This is a simplified example
    // Actual implementation would use contract invocation
    
    // Simulated response for demonstration
    const stats = {
      totalReports: 15,
      reputationScore: 150,
      severityDistribution: {
        low: 5,
        medium: 7,
        high: 3
      }
    };
    
    console.log('✅ Stats retrieved!');
    console.log('');
    console.log('============================================');
    console.log('ANALYST STATISTICS');
    console.log('============================================');
    console.log(`Analyst:          ${analystAddress}`);
    console.log(`Total Reports:    ${stats.totalReports}`);
    console.log(`Reputation Score: ${stats.reputationScore}`);
    console.log('');
    console.log('Severity Distribution:');
    console.log(`  Low (1):        ${stats.severityDistribution.low} reports`);
    console.log(`  Medium (2):     ${stats.severityDistribution.medium} reports`);
    console.log(`  High (3):       ${stats.severityDistribution.high} reports`);
    console.log('');
    
    // Calculate percentages
    const total = stats.totalReports;
    if (total > 0) {
      console.log('Severity Breakdown:');
      console.log(`  Low:    ${((stats.severityDistribution.low / total) * 100).toFixed(1)}%`);
      console.log(`  Medium: ${((stats.severityDistribution.medium / total) * 100).toFixed(1)}%`);
      console.log(`  High:   ${((stats.severityDistribution.high / total) * 100).toFixed(1)}%`);
      console.log('');
    }
    
    // Analyst credibility insights
    console.log('Credibility Insights:');
    if (stats.totalReports === 0) {
      console.log('  ⚪ New analyst (no reports)');
    } else if (stats.totalReports < 10) {
      console.log('  🟡 Beginner analyst (< 10 reports)');
    } else if (stats.totalReports < 50) {
      console.log('  🟢 Active analyst (10-50 reports)');
    } else {
      console.log('  🔵 Expert analyst (50+ reports)');
    }
    
    if (total > 0) {
      const highRatio = stats.severityDistribution.high / total;
      if (highRatio > 0.5) {
        console.log('  🔥 Specializes in high-severity investigations');
      } else if (stats.severityDistribution.medium > stats.severityDistribution.low + stats.severityDistribution.high) {
        console.log('  ⚖️  Balanced investigation portfolio');
      }
    }
    
    console.log('');
    console.log('View analyst on StellarExpert:');
    console.log(`https://stellar.expert/explorer/testnet/account/${analystAddress}`);
    console.log('============================================');
    
    return stats;
    
  } catch (error) {
    console.error('❌ Error querying analyst stats:', error.message);
    throw error;
  }
}

/**
 * Example Usage
 */
async function main() {
  const args = process.argv.slice(2);
  
  if (args.length === 0) {
    console.log('Usage: node query-analyst-stats.js <analyst-address>');
    console.log('');
    console.log('Example:');
    console.log('  node query-analyst-stats.js GBRPYHIL2CI3WHZDTOOQFC6EB4CGQWF57JSXGW4733FOALXIANSLL2LI');
    console.log('');
    console.log('Or use your own address:');
    console.log('  stellar keys address <key-name> --network testnet');
    process.exit(1);
  }
  
  const analystAddress = args[0];
  
  // Validate address format
  try {
    StellarSdk.StrKey.decodeEd25519PublicKey(analystAddress);
  } catch (error) {
    console.error('❌ Invalid Stellar address format');
    process.exit(1);
  }
  
  try {
    await queryAnalystStats(analystAddress);
  } catch (error) {
    console.error('Failed to query analyst stats:', error);
    process.exit(1);
  }
}

// Run if executed directly
if (require.main === module) {
  main();
}

module.exports = { queryAnalystStats };
