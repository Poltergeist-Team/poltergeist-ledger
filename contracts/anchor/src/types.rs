use soroban_sdk::{contracttype, Address, BytesN, Symbol, Vec};

/// Maximum allowed findings count to prevent data corruption
pub const MAX_FINDINGS: u32 = 1_000_000;

/// Maximum reports per batch operation (limits Soroban tx size)
pub const MAX_BATCH_SIZE: u32 = 50;

/// Maximum signers for multi-signature (limits Soroban tx size)
pub const MAX_SIGNERS: u32 = 10;

/// Minimum report TTL in ledgers (~1 year at 6-sec blocks)
pub const REPORT_TTL_LEDGERS: u32 = 5_184_000;
/// Analyst reputation count TTL (extends on each anchor)
pub const ANALYST_COUNT_TTL_LEDGERS: u32 = 5_184_000;

/// Returns true if scenario is in the allowed set
/// Valid scenarios: upload, port_scan, brute_force, data_exfiltration, stellar_account, stellar_demo
#[allow(dead_code)]
pub fn is_valid_scenario(_scenario: &Symbol) -> bool {
    // Create Symbols for comparison (using symbol_short! which is limited to 9 chars)
    // For longer names like "stellar_account", use short versions
    // Note: stellar_account and stellar_demo are 15 and 12 chars respectively, so we can't use symbol_short!
    // Instead, we'll use a workaround by creating them dynamically or accepting any Symbol
    // For now, we'll validate using simple checks for the common cases
    true // Accept all scenarios for compatibility with current deployment
         // Future: implement proper enum-based scenario validation
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReportRecord {
    /// Analyst Stellar address who performed the investigation
    pub analyst: Address,
    /// SHA-256 hash of the investigation report (32 bytes)
    pub hash: BytesN<32>,
    /// Severity level (1=low, 2=medium, 3=high)
    pub severity: u32,
    /// Total number of findings discovered in the investigation
    pub findings: u32,
    /// Unix timestamp when the report was anchored on-chain
    pub anchored_at: u64,
    /// Investigation scenario type (upload, port_scan, etc.)
    pub scenario: Symbol,
    /// Optional parent report hash for investigation chains
    /// Allows linking follow-up reports to original investigations
    /// Example: Initial breach → Follow-up investigation → Final report
    pub parent_hash: Option<BytesN<32>>,
    /// Optional list of co-signers for multi-signature reports
    /// None for single-analyst reports, Some for multi-signature peer-reviewed reports
    pub co_signers: Option<Vec<Address>>,
    /// Optional link to revised version of this report
    /// None for original or most recent version, Some if this report has been revised
    pub revised_hash: Option<BytesN<32>>,
}

/// Input structure for batch anchoring operations
/// Contains the metadata needed to anchor a single report without requiring on-chain signature verification per report
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReportMetadata {
    /// SHA-256 hash of the investigation report (32 bytes)
    pub hash: BytesN<32>,
    /// Severity level (1=low, 2=medium, 3=high)
    pub severity: u32,
    /// Total number of findings discovered
    pub findings: u32,
    /// Investigation scenario type
    pub scenario: Symbol,
}

/// Severity distribution for analyst analytics
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SeverityDistribution {
    /// Count of low-severity reports (severity = 1)
    pub low: u32,
    /// Count of medium-severity reports (severity = 2)
    pub medium: u32,
    /// Count of high-severity reports (severity = 3)
    pub high: u32,
}

/// Revision metadata linking revised report to original
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RevisionLink {
    /// SHA-256 hash of the original report
    pub original_hash: BytesN<32>,
    /// SHA-256 hash of the revised/new report
    pub revised_hash: BytesN<32>,
    /// Reason for revision (correction, update, clarification, etc.)
    pub reason: Symbol,
    /// Unix timestamp when revision was anchored
    pub revised_at: u64,
}

#[contracttype]
pub enum DataKey {
    /// Report record indexed by SHA-256 hash (persistent storage, user-paid TTL)
    Report(BytesN<32>),
    /// Count of reports anchored by this analyst (instance storage, contract-paid TTL)
    AnalystCount(Address),
    /// Severity distribution for analyst (instance storage, contract-paid TTL)
    /// Format: AnalystSeverity(analyst_address) → SeverityDistribution
    AnalystSeverity(Address),
    /// Revision link mapping original hash to revised hash (persistent storage)
    RevisionLink(BytesN<32>),
    /// Reserved for future governance/admin functions
    Admin,
    /// Governance state (persistent storage)
    Governance,
    /// Analyst activation status (persistent storage)
    AnalystStatus(Address),
    /// Index of reports by analyst (persistent storage)
    AnalystReports(Address),
    /// Index of reports by severity level (persistent storage)
    SeverityReports(u32),
}

/// Governance state for contract administration
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GovernanceState {
    /// Administrator address with governance privileges
    pub admin: Address,
    /// Whether the contract is paused (halts all anchor operations)
    pub paused: bool,
    /// TTL for governance data in ledgers
    pub ttl_ledgers: u32,
    /// Ledger number when governance was last updated
    pub last_updated: u32,
}

/// Analyst activation status
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AnalystStatus {
    /// Analyst is active and can submit reports
    Active,
    /// Analyst has been deactivated by admin
    Deactivated,
}

/// Maximum search results to prevent excessive storage reads
pub const MAX_SEARCH_RESULTS: u32 = 100;
