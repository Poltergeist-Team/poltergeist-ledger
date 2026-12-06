/**
 * Example: Report Search and Discovery
 * 
 * This example demonstrates how to search and filter reports using
 * the new indexing functions.
 * 
 * Use Cases:
 * - Find all reports by specific analyst
 * - Filter reports by severity level
 * - Build analyst portfolios
 * - Generate severity dashboards
 * - Paginated report retrieval
 * 
 * Prerequisites:
 * - Node.js v18+
 * - stellar-sdk installed: npm install @stellar/stellar-sdk
 */

const StellarSdk = require('@stellar/stellar-sdk');

// Configuration
const CONTRACT_ID = 'CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R';
const NETWORK_PASSPHRASE = StellarSdk.Networks.TESTNET;
const HORIZON_URL = 'https://horizon-testnet.stellar.org';

/**
 * Get paginated reports by analyst
 * @param {string} analystAddress - Analyst's Stellar public key
 * @param {number} limit - Maximum reports per page (1-100)
 * @param {number} offset - Number of reports to skip
 * @returns {Array<string>} Array of report hashes (hex strings)
 */
async function getAnalystReports(analystAddress, limit = 10, offset = 0) {
  try {
    const server = new StellarSdk.Horizon.Server(HORIZON_URL);
    const contract = new StellarSdk.Contract(CONTRACT_ID);
    
    console.log(`📋 Fetching reports for analyst: ${analystAddress}`);
    console.log(`   Limit: ${limit}, Offset: ${offset}`);
    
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
          'get_analyst_reports',
          StellarSdk.Address.fromString(analystAddress).toScVal(),
          StellarSdk.nativeToScVal(limit, { type: 'u32' }),
          StellarSdk.nativeToScVal(offset, { type: 'u32' })
        )
      )
      .setTimeout(30)
      .build();
    
    // Simulate transaction
    const response = await server.simulateTransaction(transaction);
    
    if (response.results && response.results.length > 0) {
      const result = response.results[0].xdr;
      // Parse Vec<BytesN<32>> result (simplified)
      const hashes = []; // Actual parsing would extract hashes from XDR
      console.log(`✅ Found ${hashes.length} reports`);
      return hashes;
    }
    
    return [];
  } catch (error) {
    console.error('❌ Error fetching analyst reports:', error.message);
    throw error;
  }
}

/**
 * Get paginated reports by severity
 * @param {number} severity - Severity level (1=Low, 2=Medium, 3=High)
 * @param {number} limit - Maximum reports per page (1-100)
 * @param {number} offset - Number of reports to skip
 * @returns {Array<string>} Array of report hashes (hex strings)
 */
async function getReportsBySeverity(severity, limit = 10, offset = 0) {
  try {
    const server = new StellarSdk.Horizon.Server(HORIZON_URL);
    const contract = new StellarSdk.Contract(CONTRACT_ID);
    
    const severityLabels = { 1: 'Low', 2: 'Medium', 3: 'High' };
    console.log(`🔍 Searching ${severityLabels[severity]} severity reports`);
    console.log(`   Limit: ${limit}, Offset: ${offset}`);
    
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
          'get_reports_by_severity',
          StellarSdk.nativeToScVal(severity, { type: 'u32' }),
          StellarSdk.nativeToScVal(limit, { type: 'u32' }),
          StellarSdk.nativeToScVal(offset, { type: 'u32' })
        )
      )
      .setTimeout(30)
      .build();
    
    // Simulate transaction
    const response = await server.simulateTransaction(transaction);
    
    if (response.results && response.results.length > 0) {
      const result = response.results[0].xdr;
      // Parse Vec<BytesN<32>> result (simplified)
      const hashes = []; // Actual parsing would extract hashes from XDR
      console.log(`✅ Found ${hashes.length} reports`);
      return hashes;
    }
    
    return [];
  } catch (error) {
    console.error('❌ Error fetching reports by severity:', error.message);
    throw error;
  }
}

/**
 * Fetch ALL reports for an analyst (handles pagination automatically)
 * @param {string} analystAddress - Analyst's Stellar public key
 * @returns {Array<string>} All report hashes by this analyst
 */
async function getAllAnalystReports(analystAddress) {
  console.log('📚 Fetching ALL analyst reports (paginated)...');
  console.log('Analyst:', analystAddress);
  
  const allReports = [];
  let offset = 0;
  const limit = 100; // Max per page
  
  while (true) {
    console.log(`\n🔄 Fetching page (offset: ${offset})...`);
    const page = await getAnalystReports(analystAddress, limit, offset);
    
    if (page.length === 0) {
      console.log('✅ No more reports (reached end)');
      break;
    }
    
    allReports.push(...page);
    console.log(`   Got ${page.length} reports (total: ${allReports.length})`);
    
    // If we got fewer than limit, we've reached the last page
    if (page.length < limit) {
      console.log('✅ Reached last page');
      break;
    }
    
    offset += limit;
  }
  
  console.log(`\n✅ Total reports found: ${allReports.length}`);
  return allReports;
}

/**
 * Build severity distribution dashboard
 * @returns {Object} { low: number, medium: number, high: number, total: number }
 */
async function getSeverityDashboard() {
  console.log('📊 SEVERITY DISTRIBUTION DASHBOARD');
  console.log('=' .repeat(50));
  
  try {
    // Fetch counts for each severity (first page only for demo)
    const [lowReports, mediumReports, highReports] = await Promise.all([
      getReportsBySeverity(1, 100, 0),
      getReportsBySeverity(2, 100, 0),
      getReportsBySeverity(3, 100, 0),
    ]);
    
    const dashboard = {
      low: lowReports.length,
      medium: mediumReports.length,
      high: highReports.length,
      total: lowReports.length + mediumReports.length + highReports.length,
    };
    
    console.log('\nResults:');
    console.log(`  🟢 Low Severity:    ${dashboard.low} reports`);
    console.log(`  🟡 Medium Severity: ${dashboard.medium} reports`);
    console.log(`  🔴 High Severity:   ${dashboard.high} reports`);
    console.log(`  📊 Total:           ${dashboard.total} reports`);
    
    // Calculate percentages
    if (dashboard.total > 0) {
      console.log('\nPercentages:');
      console.log(`  Low:    ${((dashboard.low / dashboard.total) * 100).toFixed(1)}%`);
      console.log(`  Medium: ${((dashboard.medium / dashboard.total) * 100).toFixed(1)}%`);
      console.log(`  High:   ${((dashboard.high / dashboard.total) * 100).toFixed(1)}%`);
    }
    
    console.log('\n' + '='.repeat(50));
    
    return dashboard;
  } catch (error) {
    console.error('❌ Error building dashboard:', error);
    throw error;
  }
}

/**
 * Build analyst portfolio/profile
 * @param {string} analystAddress - Analyst's Stellar public key
 */
async function buildAnalystPortfolio(analystAddress) {
  console.log('👤 ANALYST PORTFOLIO');
  console.log('=' .repeat(50));
  console.log('Analyst:', analystAddress);
  
  try {
    // Fetch all reports by analyst
    const reports = await getAllAnalystReports(analystAddress);
    
    if (reports.length === 0) {
      console.log('\n⚠️  No reports found for this analyst');
      return;
    }
    
    console.log('\n📊 PORTFOLIO SUMMARY:');
    console.log(`  Total Reports: ${reports.length}`);
    
    // In a real implementation, we'd fetch full ReportRecord for each hash
    // and analyze severity distribution, scenarios, timestamps, etc.
    console.log('\n📋 Recent Reports (sample):');
    reports.slice(0, 5).forEach((hash, i) => {
      console.log(`  ${i + 1}. ${hash}`);
    });
    
    if (reports.length > 5) {
      console.log(`  ... and ${reports.length - 5} more`);
    }
    
    console.log('\n' + '='.repeat(50));
    
    return {
      analyst: analystAddress,
      totalReports: reports.length,
      reportHashes: reports,
    };
  } catch (error) {
    console.error('❌ Error building portfolio:', error);
    throw error;
  }
}

/**
 * Search for high-severity reports across all analysts
 */
async function findCriticalReports() {
  console.log('🚨 CRITICAL REPORTS SEARCH');
  console.log('=' .repeat(50));
  console.log('Searching for high-severity (3) reports...');
  
  try {
    const criticalReports = await getReportsBySeverity(3, 100, 0);
    
    console.log(`\n✅ Found ${criticalReports.length} critical reports`);
    
    if (criticalReports.length === 0) {
      console.log('No critical reports found');
      return [];
    }
    
    console.log('\n🔴 CRITICAL REPORTS:');
    criticalReports.forEach((hash, i) => {
      console.log(`  ${i + 1}. ${hash}`);
    });
    
    console.log('\n' + '='.repeat(50));
    
    return criticalReports;
  } catch (error) {
    console.error('❌ Error finding critical reports:', error);
    throw error;
  }
}

/**
 * Compare two analysts
 * @param {string} analyst1 - First analyst address
 * @param {string} analyst2 - Second analyst address
 */
async function compareAnalysts(analyst1, analyst2) {
  console.log('📊 ANALYST COMPARISON');
  console.log('=' .repeat(50));
  
  try {
    console.log('\n🔄 Fetching data...');
    const [reports1, reports2] = await Promise.all([
      getAnalystReports(analyst1, 100, 0),
      getAnalystReports(analyst2, 100, 0),
    ]);
    
    console.log('\nResults:');
    console.log(`\n👤 Analyst 1: ${analyst1}`);
    console.log(`   Reports: ${reports1.length}`);
    
    console.log(`\n👤 Analyst 2: ${analyst2}`);
    console.log(`   Reports: ${reports2.length}`);
    
    console.log('\n📊 Comparison:');
    if (reports1.length > reports2.length) {
      console.log(`   Analyst 1 has ${reports1.length - reports2.length} more reports`);
    } else if (reports2.length > reports1.length) {
      console.log(`   Analyst 2 has ${reports2.length - reports1.length} more reports`);
    } else {
      console.log('   Both analysts have equal number of reports');
    }
    
    console.log('\n' + '='.repeat(50));
    
    return {
      analyst1: { address: analyst1, reports: reports1.length },
      analyst2: { address: analyst2, reports: reports2.length },
    };
  } catch (error) {
    console.error('❌ Error comparing analysts:', error);
    throw error;
  }
}

/**
 * Example Usage
 */
async function main() {
  const ANALYST_ADDRESS = 'GXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX';
  
  const args = process.argv.slice(2);
  const command = args[0] || 'dashboard';
  
  try {
    switch (command) {
      case 'analyst':
        const analyst = args[1] || ANALYST_ADDRESS;
        await buildAnalystPortfolio(analyst);
        break;
        
      case 'severity':
        const severity = parseInt(args[1]) || 2;
        await getReportsBySeverity(severity, 10, 0);
        break;
        
      case 'critical':
        await findCriticalReports();
        break;
        
      case 'compare':
        const analyst1 = args[1] || ANALYST_ADDRESS;
        const analyst2 = args[2] || ANALYST_ADDRESS;
        await compareAnalysts(analyst1, analyst2);
        break;
        
      case 'dashboard':
      default:
        await getSeverityDashboard();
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
║  POLTERGEIST LEDGER - REPORT SEARCH EXAMPLE           ║
║                                                        ║
║  Usage:                                                ║
║    node report-search.js [command] [args]              ║
║                                                        ║
║  Commands:                                             ║
║    dashboard         - Severity distribution           ║
║    analyst <addr>    - Build analyst portfolio         ║
║    severity <1|2|3>  - Find reports by severity        ║
║    critical          - Find all high-severity reports  ║
║    compare <a1> <a2> - Compare two analysts            ║
║                                                        ║
║  📖 All queries are public (no auth required)          ║
╚════════════════════════════════════════════════════════╝
  `);
  
  main();
}

module.exports = {
  getAnalystReports,
  getReportsBySeverity,
  getAllAnalystReports,
  getSeverityDashboard,
  buildAnalystPortfolio,
  findCriticalReports,
  compareAnalysts,
};
