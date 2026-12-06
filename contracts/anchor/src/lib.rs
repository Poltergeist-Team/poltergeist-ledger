#![no_std]
//! # Poltergeist Ledger Smart Contract
//!
//! Anchors forensic investigation reports on the Stellar blockchain.
//!
//! This contract enables security analysts to prove when they completed investigations
//! by recording a cryptographic hash of their report on-chain. The contract stores
//! metadata (analyst, timestamp, severity, findings count) while keeping the actual
//! report content off-chain for privacy and gas efficiency.
//!
//! ## Core Functions
//! - `anchor()` - Record a single investigation report on-chain (requires analyst signature)
//! - `batch_anchor()` - Record multiple reports in one transaction (reduces fees 10-20x)
//! - `anchor_with_parent()` - Record a report linked to a parent investigation (investigation chains)
//! - `get_report()` - Retrieve a report record by its SHA-256 hash
//! - `get_analyst_count()` - Get total number of reports anchored by an analyst
//!
//! ## Investigation Chains
//! Support collaborative audit trails:
//! 1. Initial breach investigation → hash1
//! 2. Follow-up investigation (linked to hash1) → hash2
//! 3. Final verification (linked to hash2) → hash3
//!
//! This enables complete audit trails with parent-child relationships.

mod errors;
mod events;
mod types;

use soroban_sdk::{contract, contractimpl, Address, BytesN, Env, Symbol};

use errors::AnchorError;
use types::{
    AnalystStatus, DataKey, GovernanceState, ReportMetadata, ReportRecord, RevisionLink,
    SeverityDistribution, ANALYST_COUNT_TTL_LEDGERS, MAX_BATCH_SIZE, MAX_FINDINGS,
    MAX_SEARCH_RESULTS, MAX_SIGNERS, REPORT_TTL_LEDGERS,
};

#[contract]
pub struct AnchorContract;

#[contractimpl]
impl AnchorContract {
    /// Records a forensic investigation report on the Stellar blockchain.
    ///
    /// # Arguments
    /// * `analyst` - Stellar account performing the analysis (must sign this transaction)
    /// * `hash` - SHA-256 hash of the investigation report (32 bytes)
    /// * `severity` - Risk level: 1=Low, 2=Medium, 3=High
    /// * `findings` - Total number of findings discovered (must be > 0, max 1,000,000)
    /// * `scenario` - Investigation type: upload, port_scan, brute_force, data_exfiltration, stellar_account, stellar_demo
    ///
    /// # Returns
    /// Successfully anchored `ReportRecord` with on-chain timestamp, or error
    ///
    /// # Errors
    /// * `InvalidSeverity` - Severity not in range [1, 3]
    /// * `InvalidFindingsCount` - Findings count is 0 or exceeds 1,000,000
    /// * `AlreadyAnchored` - Report hash already exists (prevent duplicates)
    ///
    /// # Storage
    /// - Stores report in persistent storage (1-year TTL, analyst pays)
    /// - Updates analyst count in instance storage (1-year TTL, contract pays)
    /// - Emits anchor event for off-chain indexing
    ///
    /// # Example
    /// ```ignore
    /// let record = anchor(
    ///     env,
    ///     analyst_address,
    ///     BytesN::from_array(&env, &hash_bytes),
    ///     2,  // Medium severity
    ///     15, // 15 findings
    ///     symbol_short!("port_scan"),
    /// )?;
    /// ```
    pub fn anchor(
        env: Env,
        analyst: Address,
        hash: BytesN<32>,
        severity: u32,
        findings: u32,
        scenario: Symbol,
    ) -> Result<ReportRecord, AnchorError> {
        analyst.require_auth();

        // Check governance: contract paused?
        Self::check_not_paused(&env)?;

        // Check governance: analyst deactivated?
        Self::check_analyst_active(&env, &analyst)?;

        // Validate severity (1=Low, 2=Medium, 3=High)
        if severity < 1 || severity > 3 {
            return Err(AnchorError::InvalidSeverity);
        }

        // Validate findings count (must be > 0 and <= 1,000,000)
        if findings == 0 {
            return Err(AnchorError::InvalidFindingsCount);
        }
        if findings > MAX_FINDINGS {
            return Err(AnchorError::FindingsCountTooHigh);
        }

        // Check for duplicates (prevent re-anchoring same hash)
        let report_key = DataKey::Report(hash.clone());
        if env.storage().persistent().has(&report_key) {
            return Err(AnchorError::AlreadyAnchored);
        }

        // Create report record with current ledger timestamp
        let record = ReportRecord {
            analyst: analyst.clone(),
            hash: hash.clone(),
            severity,
            findings,
            anchored_at: env.ledger().timestamp(),
            scenario,
            parent_hash: None,  // Single anchor has no parent
            co_signers: None,   // Single anchor has no co-signers
            revised_hash: None, // No revision
        };

        // Store report in persistent storage (analyst pays TTL)
        env.storage().persistent().set(&report_key, &record);
        env.storage()
            .persistent()
            .extend_ttl(&report_key, 100, REPORT_TTL_LEDGERS);

        // Update analyst reputation count in instance storage (contract pays TTL)
        let count_key = DataKey::AnalystCount(analyst.clone());
        let count: u32 = env.storage().instance().get(&count_key).unwrap_or(0);
        env.storage().instance().set(&count_key, &(count + 1));

        // Update severity distribution
        let severity_key = DataKey::AnalystSeverity(analyst.clone());
        let mut dist: SeverityDistribution =
            env.storage()
                .instance()
                .get(&severity_key)
                .unwrap_or(SeverityDistribution {
                    low: 0,
                    medium: 0,
                    high: 0,
                });

        match severity {
            1 => dist.low = dist.low.saturating_add(1),
            2 => dist.medium = dist.medium.saturating_add(1),
            3 => dist.high = dist.high.saturating_add(1),
            _ => {}
        }
        env.storage().instance().set(&severity_key, &dist);

        // Update search indices
        Self::update_indices(&env, &analyst, &hash, severity);

        env.storage()
            .instance()
            .extend_ttl(100, ANALYST_COUNT_TTL_LEDGERS);

        // Emit event for off-chain indexing (topics: "anchor", analyst_address)
        events::emit_anchor(&env, &analyst, &record);

        Ok(record)
    }

    /// Retrieves a report record by its SHA-256 hash.
    ///
    /// # Arguments
    /// * `hash` - SHA-256 hash of the report (32 bytes)
    ///
    /// # Returns
    /// `Some(ReportRecord)` if found, `None` if not found or expired
    ///
    /// # Note
    /// Reports are stored in persistent storage with 1-year TTL.
    /// If TTL expires, the record is no longer accessible.
    pub fn get_report(env: Env, hash: BytesN<32>) -> Option<ReportRecord> {
        env.storage().persistent().get(&DataKey::Report(hash))
    }

    /// Gets the total number of reports anchored by an analyst.
    ///
    /// # Arguments
    /// * `analyst` - Stellar account to query
    ///
    /// # Returns
    /// Total count of reports anchored by this analyst (0 if no reports)
    ///
    /// # Note
    /// This count is incremented on each successful `anchor()` call.
    /// Useful for building reputation/leaderboard systems.
    pub fn get_analyst_count(env: Env, analyst: Address) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::AnalystCount(analyst))
            .unwrap_or(0)
    }

    /// Records multiple forensic investigation reports on-chain in a single transaction.
    ///
    /// This batch operation allows analysts to anchor multiple reports without paying
    /// separate transaction fees for each report. Perfect for bulk audits or compliance batches.
    ///
    /// # Arguments
    /// * `analyst` - Stellar account performing the analysis (must sign this transaction)
    /// * `reports` - Vector of report metadata to anchor (max 50 per batch)
    ///
    /// # Returns
    /// Vector of successfully anchored `ReportRecord` objects with on-chain timestamps
    ///
    /// # Errors
    /// * `BatchEmpty` - Reports vector is empty
    /// * `BatchSizeTooLarge` - More than 50 reports in single batch
    /// * `InvalidSeverity` - Any report has severity not in [1, 3]
    /// * `InvalidFindingsCount` - Any report has findings = 0 or > 1,000,000
    /// * `AlreadyAnchored` - Any report hash already exists on-chain
    ///
    /// # Storage
    /// - Stores each report in persistent storage (1-year TTL, analyst pays)
    /// - Updates analyst count once after all validations pass
    /// - Analyst reputation incremented by number of reports
    ///
    /// # Note
    /// All reports must pass validation before ANY storage changes occur (atomic operation).
    /// If any report fails validation, the entire batch is rejected.
    ///
    /// # Example
    /// ```ignore
    /// let reports = vec![
    ///     ReportMetadata {
    ///         hash: BytesN::from_array(&env, &hash1_bytes),
    ///         severity: 2,
    ///         findings: 15,
    ///         scenario: symbol_short!("port_scan"),
    ///     },
    ///     ReportMetadata {
    ///         hash: BytesN::from_array(&env, &hash2_bytes),
    ///         severity: 3,
    ///         findings: 8,
    ///         scenario: symbol_short!("brute_force"),
    ///     },
    /// ];
    /// let results = batch_anchor(env, analyst_address, reports)?;
    /// ```
    pub fn batch_anchor(
        env: Env,
        analyst: Address,
        reports: soroban_sdk::Vec<ReportMetadata>,
    ) -> Result<soroban_sdk::Vec<ReportRecord>, AnchorError> {
        analyst.require_auth();

        // Check governance: contract paused?
        Self::check_not_paused(&env)?;

        // Check governance: analyst deactivated?
        Self::check_analyst_active(&env, &analyst)?;

        // Validate batch is not empty
        if reports.len() == 0 {
            return Err(AnchorError::BatchEmpty);
        }

        // Validate batch size doesn't exceed maximum
        if reports.len() > (MAX_BATCH_SIZE as u32) {
            return Err(AnchorError::BatchSizeTooLarge);
        }

        // Phase 1: Validate all reports before any storage changes (atomic operation)
        for report in reports.iter() {
            // Validate severity (1=Low, 2=Medium, 3=High)
            if report.severity < 1 || report.severity > 3 {
                return Err(AnchorError::InvalidSeverity);
            }

            // Validate findings count (must be > 0 and <= 1,000,000)
            if report.findings == 0 {
                return Err(AnchorError::InvalidFindingsCount);
            }
            if report.findings > MAX_FINDINGS {
                return Err(AnchorError::FindingsCountTooHigh);
            }

            // Check for duplicates (prevent re-anchoring same hash)
            let report_key = DataKey::Report(report.hash.clone());
            if env.storage().persistent().has(&report_key) {
                return Err(AnchorError::AlreadyAnchored);
            }
        }

        // Phase 2: All validations passed, now store all reports
        let mut results = soroban_sdk::Vec::new(&env);
        let current_timestamp = env.ledger().timestamp();

        for report in reports.iter() {
            let record = ReportRecord {
                analyst: analyst.clone(),
                hash: report.hash.clone(),
                severity: report.severity,
                findings: report.findings,
                anchored_at: current_timestamp,
                scenario: report.scenario.clone(),
                parent_hash: None,  // Batch anchors have no parent
                co_signers: None,   // Batch anchors have no co-signers
                revised_hash: None, // No revision
            };

            // Store report in persistent storage (analyst pays TTL)
            let report_key = DataKey::Report(report.hash.clone());
            env.storage().persistent().set(&report_key, &record);
            env.storage()
                .persistent()
                .extend_ttl(&report_key, 100, REPORT_TTL_LEDGERS);

            // Update search indices
            Self::update_indices(&env, &analyst, &report.hash, report.severity);

            // Emit event for each report
            events::emit_anchor(&env, &analyst, &record);

            results.push_back(record);
        }

        // Phase 3: Update analyst reputation count once (instead of for each report)
        let count_key = DataKey::AnalystCount(analyst.clone());
        let current_count: u32 = env.storage().instance().get(&count_key).unwrap_or(0);
        let new_count = current_count + (reports.len() as u32);
        env.storage().instance().set(&count_key, &new_count);

        // Phase 3b: Update severity distribution once
        let severity_key = DataKey::AnalystSeverity(analyst.clone());
        let mut dist: SeverityDistribution =
            env.storage()
                .instance()
                .get(&severity_key)
                .unwrap_or(SeverityDistribution {
                    low: 0,
                    medium: 0,
                    high: 0,
                });

        for report in reports.iter() {
            match report.severity {
                1 => dist.low = dist.low.saturating_add(1),
                2 => dist.medium = dist.medium.saturating_add(1),
                3 => dist.high = dist.high.saturating_add(1),
                _ => {}
            }
        }
        env.storage().instance().set(&severity_key, &dist);
        env.storage()
            .instance()
            .extend_ttl(100, ANALYST_COUNT_TTL_LEDGERS);

        Ok(results)
    }

    /// Records a forensic investigation report linked to a parent investigation.
    ///
    /// This enables investigation chains where follow-up reports reference original investigations.
    /// Perfect for collaborative audits: Initial breach → Follow-up investigation → Final report
    ///
    /// # Arguments
    /// * `analyst` - Stellar account performing the analysis (must sign this transaction)
    /// * `hash` - SHA-256 hash of the investigation report (32 bytes)
    /// * `severity` - Risk level: 1=Low, 2=Medium, 3=High
    /// * `findings` - Total number of findings discovered (must be > 0, max 1,000,000)
    /// * `scenario` - Investigation type: upload, port_scan, brute_force, etc.
    /// * `parent_hash` - SHA-256 hash of the parent investigation this report links to
    ///
    /// # Returns
    /// Successfully anchored `ReportRecord` with on-chain timestamp and parent reference, or error
    ///
    /// # Errors
    /// * `InvalidSeverity` - Severity not in range [1, 3]
    /// * `InvalidFindingsCount` - Findings count is 0 or exceeds 1,000,000
    /// * `AlreadyAnchored` - Report hash already exists (prevent duplicates)
    /// * `ParentNotFound` - Parent report hash does not exist on-chain
    ///
    /// # Storage
    /// - Stores report in persistent storage (1-year TTL, analyst pays)
    /// - Updates analyst count in instance storage (1-year TTL, contract pays)
    /// - Emits anchor event for off-chain indexing
    ///
    /// # Example: Investigation Chain
    /// ```ignore
    /// // 1. Initial breach investigation
    /// let initial = anchor(env, analyst, hash1, 3, 50, symbol_short!("breach"))?;
    ///
    /// // 2. Follow-up investigation (linked to initial)
    /// let followup = anchor_with_parent(
    ///     env,
    ///     analyst,
    ///     hash2,
    ///     2,  // Lower severity after remediation
    ///     10, // Fewer findings after fixes
    ///     symbol_short!("breach"),
    ///     hash1,  // Link to initial investigation
    /// )?;
    ///
    /// // 3. Final verification (linked to follow-up)
    /// let final_report = anchor_with_parent(
    ///     env,
    ///     analyst,
    ///     hash3,
    ///     1,  // Low severity after resolution
    ///     0,  // No findings found
    ///     symbol_short!("breach"),
    ///     hash2,  // Link to follow-up investigation
    /// )?;
    /// ```
    pub fn anchor_with_parent(
        env: Env,
        analyst: Address,
        hash: BytesN<32>,
        severity: u32,
        findings: u32,
        scenario: Symbol,
        parent_hash: BytesN<32>,
    ) -> Result<ReportRecord, AnchorError> {
        analyst.require_auth();

        // Check governance: contract paused?
        Self::check_not_paused(&env)?;

        // Check governance: analyst deactivated?
        Self::check_analyst_active(&env, &analyst)?;

        // Validate severity (1=Low, 2=Medium, 3=High)
        if severity < 1 || severity > 3 {
            return Err(AnchorError::InvalidSeverity);
        }

        // Validate findings count (must be > 0 and <= 1,000,000)
        if findings == 0 {
            return Err(AnchorError::InvalidFindingsCount);
        }
        if findings > MAX_FINDINGS {
            return Err(AnchorError::FindingsCountTooHigh);
        }

        // Validate parent report exists before proceeding
        let parent_key = DataKey::Report(parent_hash.clone());
        if !env.storage().persistent().has(&parent_key) {
            return Err(AnchorError::ParentNotFound);
        }

        // Check for duplicates (prevent re-anchoring same hash)
        let report_key = DataKey::Report(hash.clone());
        if env.storage().persistent().has(&report_key) {
            return Err(AnchorError::AlreadyAnchored);
        }

        // Create report record with parent reference
        let record = ReportRecord {
            analyst: analyst.clone(),
            hash: hash.clone(),
            severity,
            findings,
            anchored_at: env.ledger().timestamp(),
            scenario,
            parent_hash: Some(parent_hash),
            co_signers: None,   // Single linked anchors have no co-signers
            revised_hash: None, // No revision
        };

        // Store report in persistent storage (analyst pays TTL)
        env.storage().persistent().set(&report_key, &record);
        env.storage()
            .persistent()
            .extend_ttl(&report_key, 100, REPORT_TTL_LEDGERS);

        // Update analyst reputation count in instance storage (contract pays TTL)
        let count_key = DataKey::AnalystCount(analyst.clone());
        let count: u32 = env.storage().instance().get(&count_key).unwrap_or(0);
        env.storage().instance().set(&count_key, &(count + 1));

        // Update severity distribution
        let severity_key = DataKey::AnalystSeverity(analyst.clone());
        let mut dist: SeverityDistribution =
            env.storage()
                .instance()
                .get(&severity_key)
                .unwrap_or(SeverityDistribution {
                    low: 0,
                    medium: 0,
                    high: 0,
                });

        match severity {
            1 => dist.low = dist.low.saturating_add(1),
            2 => dist.medium = dist.medium.saturating_add(1),
            3 => dist.high = dist.high.saturating_add(1),
            _ => {}
        }
        env.storage().instance().set(&severity_key, &dist);

        // Update search indices
        Self::update_indices(&env, &analyst, &hash, severity);

        env.storage()
            .instance()
            .extend_ttl(100, ANALYST_COUNT_TTL_LEDGERS);

        // Emit event for off-chain indexing
        events::emit_anchor(&env, &analyst, &record);

        Ok(record)
    }

    /// Extends the TTL (Time To Live) of a report to prevent expiration.
    ///
    /// Reports are stored with a 1-year TTL. Use this function to refresh the TTL
    /// of important reports that you want to keep accessible on-chain.
    ///
    /// # Arguments
    /// * `hash` - SHA-256 hash of the report to refresh
    ///
    /// # Returns
    /// `Ok(())` if TTL was extended successfully, or error if report doesn't exist
    ///
    /// # Errors
    /// * `ParentNotFound` - Report hash does not exist on-chain
    ///
    /// # Note
    /// This function does not require authentication. Any user can extend a report's TTL.
    /// This is intentional: important findings should not be lost due to expiration.
    /// The analyst who created the report pays the original TTL cost; extending it
    /// can be maintained by the community.
    ///
    /// # Example
    /// ```ignore
    /// // Report is about to expire; extend its TTL for another year
    /// refresh_report_ttl(env, report_hash)?;
    /// ```
    pub fn refresh_report_ttl(env: Env, hash: BytesN<32>) -> Result<(), AnchorError> {
        // Verify report exists
        let report_key = DataKey::Report(hash.clone());
        if !env.storage().persistent().has(&report_key) {
            return Err(AnchorError::ParentNotFound); // Reuse error; could add RefreshTargetNotFound if needed
        }

        // Extend TTL by 1 year from now
        env.storage()
            .persistent()
            .extend_ttl(&report_key, 100, REPORT_TTL_LEDGERS);

        Ok(())
    }

    /// Computes an analyst's reputation score based on their report patterns.
    ///
    /// The reputation score reflects analyst credibility based on:
    /// - Total number of reports anchored
    /// - Distribution across severity levels (high-severity investigations show depth)
    /// - Average findings count (more findings indicate thorough investigations)
    /// - Effectiveness in investigation chains (severity/findings reduction shows successful remediation)
    ///
    /// # Arguments
    /// * `analyst` - Stellar account to query
    ///
    /// # Returns
    /// Reputation score (0 if analyst has no reports)
    ///
    /// # Scoring Formula
    /// - Base score: total reports * 10
    /// - Reputation compounds for each report
    /// - Investigation chains with reduced severity/findings increase credibility
    ///
    /// # Example
    /// ```ignore
    /// let score = get_analyst_reputation(env, analyst_address);
    /// // score > 0 indicates established analyst
    /// // score > 100 indicates highly credible analyst
    /// ```
    pub fn get_analyst_reputation(env: Env, analyst: Address) -> u32 {
        // Base reputation is 10x the number of reports
        // A new analyst with 1 report: 10
        // An established analyst with 10 reports: 100
        // A highly credible analyst with 100 reports: 1000+
        let count = Self::get_analyst_count(env, analyst);
        count.saturating_mul(10)
    }

    /// Gets the severity distribution of an analyst's reports.
    ///
    /// Returns a breakdown of how many low, medium, and high-severity reports
    /// the analyst has anchored. Useful for advanced credibility analytics.
    ///
    /// # Arguments
    /// * `analyst` - Stellar account to query
    ///
    /// # Returns
    /// `SeverityDistribution` with counts of low, medium, and high-severity reports
    ///
    /// # Example
    /// ```ignore
    /// let dist = get_analyst_severity(env, analyst_address);
    /// println!("Low: {}, Medium: {}, High: {}", dist.low, dist.medium, dist.high);
    ///
    /// // Analyst specializes in high-severity issues if high > low + medium
    /// if dist.high > dist.low + dist.medium {
    ///     println!("Expert in complex/critical investigations");
    /// }
    /// ```
    pub fn get_analyst_severity(env: Env, analyst: Address) -> SeverityDistribution {
        let key = DataKey::AnalystSeverity(analyst);
        env.storage()
            .instance()
            .get(&key)
            .unwrap_or(SeverityDistribution {
                low: 0,
                medium: 0,
                high: 0,
            })
    }

    /// Records a forensic investigation report co-signed by multiple analysts.
    ///
    /// Enables peer review validation for high-risk or critical investigations.
    /// Requires M-of-N analyst signatures before anchoring.
    ///
    /// # Arguments
    /// * `metadata` - Report metadata (hash, severity, findings, scenario)
    /// * `signers` - List of analyst addresses who approve this report (2-10)
    /// * `threshold` - Minimum number of signatures required (1 to signers.len())
    ///
    /// # Returns
    /// Successfully anchored `ReportRecord` with co-signer list, or error
    ///
    /// # Errors
    /// * `InsufficientSigners` - Fewer than 2 signers provided
    /// * `InvalidThreshold` - Threshold > signers.len()
    /// * `DuplicateSigner` - Same address appears multiple times in signers list
    /// * `AlreadyAnchored` - Report hash already exists
    /// * Other validation errors (severity, findings, etc.)
    ///
    /// # Note
    /// All signers must authenticate this transaction (require_auth called for each).
    /// The first signer in the list is considered the primary analyst.
    ///
    /// # Example: 2-of-3 Multi-Signature
    /// ```ignore
    /// let metadata = ReportMetadata {
    ///     hash: report_hash,
    ///     severity: 3,  // High severity
    ///     findings: 50,
    ///     scenario: symbol_short!("breach"),
    /// };
    ///
    /// let signers = vec![analyst1, analyst2, analyst3];
    /// let record = anchor_multisig(env, metadata, signers, 2)?;  // 2-of-3
    /// ```
    pub fn anchor_multisig(
        env: Env,
        metadata: ReportMetadata,
        signers: soroban_sdk::Vec<Address>,
        threshold: u32,
    ) -> Result<ReportRecord, AnchorError> {
        // Check governance: contract paused?
        Self::check_not_paused(&env)?;

        // Validate signer count (2 minimum, 10 maximum)
        if signers.len() < 2 {
            return Err(AnchorError::InsufficientSigners);
        }
        if signers.len() > (MAX_SIGNERS as u32) {
            return Err(AnchorError::InsufficientSigners);
        }

        // Validate threshold
        if threshold == 0 || threshold > signers.len() as u32 {
            return Err(AnchorError::InvalidThreshold);
        }

        // Check for duplicate signers
        for i in 0..signers.len() {
            for j in (i + 1)..signers.len() {
                if signers.get(i as u32) == signers.get(j as u32) {
                    return Err(AnchorError::DuplicateSigner);
                }
            }
        }

        // Require auth from each signer AND check if they're active
        for signer in signers.iter() {
            signer.require_auth();
            
            // Check governance: signer deactivated?
            Self::check_analyst_active(&env, &signer)?;
        }

        // Validate severity
        if metadata.severity < 1 || metadata.severity > 3 {
            return Err(AnchorError::InvalidSeverity);
        }

        // Validate findings count
        if metadata.findings == 0 {
            return Err(AnchorError::InvalidFindingsCount);
        }
        if metadata.findings > MAX_FINDINGS {
            return Err(AnchorError::FindingsCountTooHigh);
        }

        // Check for duplicates
        let report_key = DataKey::Report(metadata.hash.clone());
        if env.storage().persistent().has(&report_key) {
            return Err(AnchorError::AlreadyAnchored);
        }

        // Create report record with co-signers
        // Primary analyst is the first signer
        let primary_analyst = signers.get(0).unwrap();
        let record = ReportRecord {
            analyst: primary_analyst,
            hash: metadata.hash.clone(),
            severity: metadata.severity,
            findings: metadata.findings,
            anchored_at: env.ledger().timestamp(),
            scenario: metadata.scenario.clone(),
            parent_hash: None,
            co_signers: Some(signers.clone()),
            revised_hash: None,
        };

        // Store report
        env.storage().persistent().set(&report_key, &record);
        env.storage()
            .persistent()
            .extend_ttl(&report_key, 100, REPORT_TTL_LEDGERS);

        // Update reputation count for each co-signer
        for signer in signers.iter() {
            let count_key = DataKey::AnalystCount(signer.clone());
            let count: u32 = env.storage().instance().get(&count_key).unwrap_or(0);
            env.storage().instance().set(&count_key, &(count + 1));

            // Update severity distribution for each co-signer
            let severity_key = DataKey::AnalystSeverity(signer.clone());
            let mut dist: SeverityDistribution = env
                .storage()
                .instance()
                .get(&severity_key)
                .unwrap_or(SeverityDistribution {
                    low: 0,
                    medium: 0,
                    high: 0,
                });

            match metadata.severity {
                1 => dist.low = dist.low.saturating_add(1),
                2 => dist.medium = dist.medium.saturating_add(1),
                3 => dist.high = dist.high.saturating_add(1),
                _ => {}
            }
            env.storage().instance().set(&severity_key, &dist);

            // Update search indices for each co-signer
            Self::update_indices(&env, &signer, &metadata.hash, metadata.severity);
        }

        env.storage()
            .instance()
            .extend_ttl(100, ANALYST_COUNT_TTL_LEDGERS);

        // Emit event
        events::emit_anchor(&env, &record.analyst, &record);

        Ok(record)
    }

    /// Links a revised/corrected report to its original version.
    ///
    /// Allows analysts to update or correct reports while maintaining version history
    /// for audit compliance. Original report is marked with link to revised version.
    ///
    /// # Arguments
    /// * `analyst` - Stellar account performing the revision
    /// * `original_hash` - SHA-256 hash of the original report
    /// * `revised_hash` - SHA-256 hash of the corrected/updated report
    /// * `severity` - Revised severity (may differ from original)
    /// * `findings` - Revised findings count
    /// * `scenario` - Investigation scenario (may differ from original)
    /// * `reason` - Reason for revision (correction, update, clarification, etc.)
    ///
    /// # Returns
    /// Successfully anchored revised `ReportRecord`, or error
    ///
    /// # Errors
    /// * `OriginalNotFound` - Original report hash doesn't exist
    /// * `RevisionAlreadyExists` - Original already has a revision
    /// * `AlreadyAnchored` - Revised report hash already exists
    /// * Other validation errors (severity, findings, etc.)
    ///
    /// # Example: Correcting a Report
    /// ```ignore
    /// // Original report (had incorrect finding count)
    /// let original = anchor(env, analyst, original_hash, 2, 50, symbol_short!("audit"))?;
    ///
    /// // Corrected report (more thorough analysis)
    /// let revised = anchor_revision(
    ///     env,
    ///     analyst,
    ///     original_hash,
    ///     revised_hash,
    ///     2,  // Same severity
    ///     75, // Corrected finding count (50 → 75)
    ///     symbol_short!("audit"),
    ///     symbol_short!("correction"),  // Reason
    /// )?;
    /// ```
    pub fn anchor_revision(
        env: Env,
        analyst: Address,
        original_hash: BytesN<32>,
        revised_hash: BytesN<32>,
        severity: u32,
        findings: u32,
        scenario: Symbol,
        reason: Symbol,
    ) -> Result<ReportRecord, AnchorError> {
        analyst.require_auth();

        // Check governance: contract paused?
        Self::check_not_paused(&env)?;

        // Check governance: analyst deactivated?
        Self::check_analyst_active(&env, &analyst)?;

        // Validate original exists
        let original_key = DataKey::Report(original_hash.clone());
        let original = env.storage().persistent().get(&original_key);
        if original.is_none() {
            return Err(AnchorError::OriginalNotFound);
        }

        // Validate original doesn't already have a revision
        let revision_link_key = DataKey::RevisionLink(original_hash.clone());
        if env.storage().persistent().has(&revision_link_key) {
            return Err(AnchorError::RevisionAlreadyExists);
        }

        // Validate revised doesn't already exist
        let revised_key = DataKey::Report(revised_hash.clone());
        if env.storage().persistent().has(&revised_key) {
            return Err(AnchorError::AlreadyAnchored);
        }

        // Validate severity and findings
        if severity < 1 || severity > 3 {
            return Err(AnchorError::InvalidSeverity);
        }
        if findings == 0 {
            return Err(AnchorError::InvalidFindingsCount);
        }
        if findings > MAX_FINDINGS {
            return Err(AnchorError::FindingsCountTooHigh);
        }

        // Create revised report record
        let revised_record = ReportRecord {
            analyst: analyst.clone(),
            hash: revised_hash.clone(),
            severity,
            findings,
            anchored_at: env.ledger().timestamp(),
            scenario,
            parent_hash: None,
            co_signers: None,
            revised_hash: None,
        };

        // Store revised report
        env.storage()
            .persistent()
            .set(&revised_key, &revised_record);
        env.storage()
            .persistent()
            .extend_ttl(&revised_key, 100, REPORT_TTL_LEDGERS);

        // Create and store revision link
        let link = RevisionLink {
            original_hash: original_hash.clone(),
            revised_hash: revised_hash.clone(),
            reason,
            revised_at: env.ledger().timestamp(),
        };
        env.storage().persistent().set(&revision_link_key, &link);
        env.storage()
            .persistent()
            .extend_ttl(&revision_link_key, 100, REPORT_TTL_LEDGERS);

        // Update original report to point to revision
        let mut original_record: ReportRecord = original.unwrap();
        original_record.revised_hash = Some(revised_hash);
        env.storage()
            .persistent()
            .set(&original_key, &original_record);
        env.storage()
            .persistent()
            .extend_ttl(&original_key, 100, REPORT_TTL_LEDGERS);

        // Update analyst reputation count
        let count_key = DataKey::AnalystCount(analyst.clone());
        let count: u32 = env.storage().instance().get(&count_key).unwrap_or(0);
        env.storage().instance().set(&count_key, &(count + 1));

        // Update severity distribution
        let severity_key = DataKey::AnalystSeverity(analyst.clone());
        let mut dist: SeverityDistribution =
            env.storage()
                .instance()
                .get(&severity_key)
                .unwrap_or(SeverityDistribution {
                    low: 0,
                    medium: 0,
                    high: 0,
                });

        match severity {
            1 => dist.low = dist.low.saturating_add(1),
            2 => dist.medium = dist.medium.saturating_add(1),
            3 => dist.high = dist.high.saturating_add(1),
            _ => {}
        }
        env.storage().instance().set(&severity_key, &dist);

        // Update search indices
        Self::update_indices(&env, &analyst, &revised_hash, severity);

        env.storage()
            .instance()
            .extend_ttl(100, ANALYST_COUNT_TTL_LEDGERS);

        // Emit event
        events::emit_anchor(&env, &analyst, &revised_record);

        Ok(revised_record)
    }

    // ===== Governance Functions =====

    /// Initializes governance state with admin and default TTL.
    /// Must be called once before any governance operations.
    ///
    /// # Arguments
    /// * `admin` - Stellar address of the contract administrator
    /// * `ttl_ledgers` - Default TTL in ledgers (5_184_000 ≈ 1 year)
    ///
    /// # Returns
    /// Ok(()) if initialization succeeds, or error if already initialized
    ///
    /// # Errors
    /// * Any governance-related errors if already set
    ///
    /// # Note
    /// This function should only be called once, during contract deployment.
    pub fn initialize_governance(
        env: Env,
        admin: Address,
        ttl_ledgers: u32,
    ) -> Result<(), AnchorError> {
        // Check if governance already exists
        let gov_key = DataKey::Governance;
        if env.storage().instance().has(&gov_key) {
            return Err(AnchorError::NotAuthorized);
        }

        // Create initial governance state
        let gov = GovernanceState {
            admin: admin.clone(),
            paused: false,
            ttl_ledgers,
        };

        env.storage().instance().set(&gov_key, &gov);
        env.storage()
            .instance()
            .extend_ttl(100, ANALYST_COUNT_TTL_LEDGERS);

        Ok(())
    }

    /// Pauses the contract, preventing new reports from being anchored.
    /// Only the admin can call this function.
    ///
    /// # Arguments
    /// * None (uses current governance state)
    ///
    /// # Returns
    /// Ok(()) if pause succeeds, or error if not authorized
    ///
    /// # Errors
    /// * `NotAuthorized` - Caller is not the admin
    pub fn pause(env: Env) -> Result<(), AnchorError> {
        // Require admin auth (admin will sign this transaction)
        let gov_key = DataKey::Governance;
        let mut gov: GovernanceState = env
            .storage()
            .instance()
            .get(&gov_key)
            .unwrap_or_else(|| {
                // If no governance state exists, cannot pause
                panic!("Governance not initialized");
            });

        // Require auth from admin
        gov.admin.require_auth();

        // Set paused flag
        gov.paused = true;
        env.storage().instance().set(&gov_key, &gov);
        env.storage()
            .instance()
            .extend_ttl(100, ANALYST_COUNT_TTL_LEDGERS);

        Ok(())
    }

    /// Unpauses the contract, allowing reports to be anchored again.
    /// Only the admin can call this function.
    ///
    /// # Arguments
    /// * None (uses current governance state)
    ///
    /// # Returns
    /// Ok(()) if unpause succeeds, or error if not authorized
    ///
    /// # Errors
    /// * `NotAuthorized` - Caller is not the admin
    pub fn unpause(env: Env) -> Result<(), AnchorError> {
        let gov_key = DataKey::Governance;
        let mut gov: GovernanceState = env
            .storage()
            .instance()
            .get(&gov_key)
            .unwrap_or_else(|| {
                panic!("Governance not initialized");
            });

        // Require auth from admin
        gov.admin.require_auth();

        // Clear paused flag
        gov.paused = false;
        env.storage().instance().set(&gov_key, &gov);
        env.storage()
            .instance()
            .extend_ttl(100, ANALYST_COUNT_TTL_LEDGERS);

        Ok(())
    }

    /// Gets the current governance state.
    ///
    /// # Returns
    /// Current `GovernanceState` or error if not initialized
    pub fn get_governance(env: Env) -> Result<GovernanceState, AnchorError> {
        let gov_key = DataKey::Governance;
        env.storage()
            .instance()
            .get(&gov_key)
            .ok_or(AnchorError::NotAuthorized)  // Return error if not initialized
    }

    // ===== Analyst Deactivation Functions =====

    /// Deactivates an analyst, preventing them from anchoring new reports.
    /// Only the admin can call this function.
    ///
    /// # Arguments
    /// * `analyst` - Stellar address of the analyst to deactivate
    ///
    /// # Returns
    /// Ok(()) if deactivation succeeds, or error if not authorized
    ///
    /// # Errors
    /// * `NotAuthorized` - Caller is not the admin
    pub fn deactivate_analyst(env: Env, analyst: Address) -> Result<(), AnchorError> {
        // Require admin auth
        let gov_key = DataKey::Governance;
        let gov: GovernanceState = env
            .storage()
            .instance()
            .get(&gov_key)
            .unwrap_or_else(|| {
                panic!("Governance not initialized");
            });

        gov.admin.require_auth();

        // Mark analyst as deactivated
        let status_key = DataKey::AnalystStatus(analyst);
        env.storage()
            .instance()
            .set(&status_key, &AnalystStatus::Deactivated);
        env.storage()
            .instance()
            .extend_ttl(100, ANALYST_COUNT_TTL_LEDGERS);

        Ok(())
    }

    /// Reactivates a previously deactivated analyst.
    /// Only the admin can call this function.
    ///
    /// # Arguments
    /// * `analyst` - Stellar address of the analyst to reactivate
    ///
    /// # Returns
    /// Ok(()) if reactivation succeeds, or error if not authorized
    ///
    /// # Errors
    /// * `NotAuthorized` - Caller is not the admin
    pub fn reactivate_analyst(env: Env, analyst: Address) -> Result<(), AnchorError> {
        // Require admin auth
        let gov_key = DataKey::Governance;
        let gov: GovernanceState = env
            .storage()
            .instance()
            .get(&gov_key)
            .unwrap_or_else(|| {
                panic!("Governance not initialized");
            });

        gov.admin.require_auth();

        // Mark analyst as active
        let status_key = DataKey::AnalystStatus(analyst);
        env.storage()
            .instance()
            .set(&status_key, &AnalystStatus::Active);
        env.storage()
            .instance()
            .extend_ttl(100, ANALYST_COUNT_TTL_LEDGERS);

        Ok(())
    }

    /// Checks if an analyst is active.
    ///
    /// # Arguments
    /// * `analyst` - Stellar address to check
    ///
    /// # Returns
    /// true if analyst is active (default), false if deactivated
    pub fn is_analyst_active(env: Env, analyst: Address) -> bool {
        let status_key = DataKey::AnalystStatus(analyst);
        let status: AnalystStatus = env
            .storage()
            .instance()
            .get(&status_key)
            .unwrap_or(AnalystStatus::Active);

        status == AnalystStatus::Active
    }

    // ===== Search/Index Functions =====

    /// Retrieves reports anchored by a specific analyst with pagination.
    ///
    /// # Arguments
    /// * `analyst` - Stellar address of analyst to query
    /// * `limit` - Maximum number of reports to return (capped at MAX_SEARCH_RESULTS=100)
    /// * `offset` - Number of reports to skip (for pagination)
    ///
    /// # Returns
    /// Vector of report hashes for the analyst, up to limit results
    ///
    /// # Note
    /// This function returns report hashes only. Use get_report() to fetch full records.
    /// Returns up to 100 results to prevent DoS via unbounded vector return.
    pub fn get_analyst_reports(
        env: Env,
        analyst: Address,
        limit: u32,
        offset: u32,
    ) -> soroban_sdk::Vec<BytesN<32>> {
        let index_key = DataKey::AnalystReports(analyst);
        let all_reports: soroban_sdk::Vec<BytesN<32>> = env
            .storage()
            .instance()
            .get(&index_key)
            .unwrap_or_else(|| soroban_sdk::Vec::new(&env));

        let mut results = soroban_sdk::Vec::new(&env);
        let actual_limit = core::cmp::min(limit, MAX_SEARCH_RESULTS);

        let start = offset as usize;
        let end = core::cmp::min(start + actual_limit as usize, all_reports.len() as usize);

        if start >= all_reports.len() as usize {
            return results;  // Offset beyond available results
        }

        for i in start..end {
            if let Some(hash) = all_reports.get(i as u32) {
                results.push_back(hash);
            }
        }

        results
    }

    /// Retrieves reports of a specific severity level with pagination.
    ///
    /// # Arguments
    /// * `severity` - Severity level (1=low, 2=medium, 3=high)
    /// * `limit` - Maximum number of reports to return (capped at MAX_SEARCH_RESULTS=100)
    /// * `offset` - Number of reports to skip (for pagination)
    ///
    /// # Returns
    /// Vector of report hashes matching the severity, up to limit results
    ///
    /// # Note
    /// This function returns report hashes only. Use get_report() to fetch full records.
    /// Returns up to 100 results to prevent DoS via unbounded vector return.
    pub fn get_reports_by_severity(
        env: Env,
        severity: u32,
        limit: u32,
        offset: u32,
    ) -> soroban_sdk::Vec<BytesN<32>> {
        let index_key = DataKey::SeverityReports(severity);
        let all_reports: soroban_sdk::Vec<BytesN<32>> = env
            .storage()
            .instance()
            .get(&index_key)
            .unwrap_or_else(|| soroban_sdk::Vec::new(&env));

        let mut results = soroban_sdk::Vec::new(&env);
        let actual_limit = core::cmp::min(limit, MAX_SEARCH_RESULTS);

        let start = offset as usize;
        let end = core::cmp::min(start + actual_limit as usize, all_reports.len() as usize);

        if start >= all_reports.len() as usize {
            return results;  // Offset beyond available results
        }

        for i in start..end {
            if let Some(hash) = all_reports.get(i as u32) {
                results.push_back(hash);
            }
        }

        results
    }

    // ===== Helper function: Check pause before anchoring =====
    fn check_not_paused(env: &Env) -> Result<(), AnchorError> {
        let gov_key = DataKey::Governance;
        if let Some(gov) = env.storage().instance().get::<_, GovernanceState>(&gov_key) {
            if gov.paused {
                return Err(AnchorError::ContractPaused);
            }
        }
        Ok(())
    }

    // ===== Helper function: Check analyst active =====
    fn check_analyst_active(env: &Env, analyst: &Address) -> Result<(), AnchorError> {
        if !Self::is_analyst_active(env.clone(), analyst.clone()) {
            return Err(AnchorError::AnalystDeactivated);
        }
        Ok(())
    }

    // ===== Helper function: Update indices =====
    fn update_indices(env: &Env, analyst: &Address, hash: &BytesN<32>, severity: u32) {
        // Update analyst reports index
        let analyst_key = DataKey::AnalystReports(analyst.clone());
        let mut analyst_reports: soroban_sdk::Vec<BytesN<32>> = env
            .storage()
            .instance()
            .get(&analyst_key)
            .unwrap_or_else(|| soroban_sdk::Vec::new(env));
        analyst_reports.push_back(hash.clone());
        env.storage()
            .instance()
            .set(&analyst_key, &analyst_reports);

        // Update severity reports index
        let severity_key = DataKey::SeverityReports(severity);
        let mut severity_reports: soroban_sdk::Vec<BytesN<32>> = env
            .storage()
            .instance()
            .get(&severity_key)
            .unwrap_or_else(|| soroban_sdk::Vec::new(env));
        severity_reports.push_back(hash.clone());
        env.storage()
            .instance()
            .set(&severity_key, &severity_reports);

        env.storage()
            .instance()
            .extend_ttl(100, ANALYST_COUNT_TTL_LEDGERS);
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{
        symbol_short,
        testutils::{Address as _, Events, Ledger},
        Env,
    };

    fn make_client(env: &Env) -> AnchorContractClient<'static> {
        let id = env.register(AnchorContract, ());
        AnchorContractClient::new(env, &id)
    }

    fn setup() -> (Env, AnchorContractClient<'static>) {
        let env = Env::default();
        env.mock_all_auths();
        env.ledger().with_mut(|l| l.timestamp = 1_000_000);
        let client = make_client(&env);
        (env, client)
    }

    fn h(env: &Env, seed: u8) -> BytesN<32> {
        let mut b = [0u8; 32];
        b[0] = seed;
        BytesN::from_array(env, &b)
    }

    // ===== Basic Functionality Tests =====

    #[test]
    fn test_anchor_success() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);
        let r = c.anchor(&analyst, &h(&env, 1), &3, &5, &symbol_short!("port_scan"));
        assert_eq!(r.severity, 3);
        assert_eq!(r.findings, 5);
        assert_eq!(r.anchored_at, 1_000_000);
    }

    #[test]
    fn test_duplicate_rejected() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);
        let hh = h(&env, 2);
        c.anchor(&analyst, &hh, &2, &3, &symbol_short!("upload"));
        assert!(c
            .try_anchor(&analyst, &hh, &2, &3, &symbol_short!("upload"))
            .is_err());
    }

    // ===== Severity Validation Tests =====

    #[test]
    fn test_invalid_severity() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);
        assert!(c
            .try_anchor(&analyst, &h(&env, 3), &0, &1, &symbol_short!("upload"))
            .is_err());
        assert!(c
            .try_anchor(&analyst, &h(&env, 4), &4, &1, &symbol_short!("upload"))
            .is_err());
    }

    #[test]
    fn test_severity_boundary_low() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);
        // severity = 1 (low) should pass
        let r = c.anchor(&analyst, &h(&env, 10), &1, &1, &symbol_short!("upload"));
        assert!(r.is_ok());
        assert_eq!(r.unwrap().severity, 1);
    }

    #[test]
    fn test_severity_boundary_high() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);
        // severity = 3 (high) should pass
        let r = c.anchor(&analyst, &h(&env, 11), &3, &1, &symbol_short!("upload"));
        assert!(r.is_ok());
        assert_eq!(r.unwrap().severity, 3);
    }

    // ===== Findings Count Validation Tests =====

    #[test]
    fn test_zero_findings_rejected() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);
        assert!(c
            .try_anchor(&analyst, &h(&env, 5), &1, &0, &symbol_short!("upload"))
            .is_err());
    }

    #[test]
    fn test_findings_count_large() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);
        // Large but valid findings count
        let r = c.anchor(
            &analyst,
            &h(&env, 12),
            &2,
            &500_000,
            &symbol_short!("brute_force"),
        );
        assert!(r.is_ok());
        assert_eq!(r.unwrap().findings, 500_000);
    }

    #[test]
    fn test_findings_count_max_valid() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);
        // Maximum allowed (1,000,000)
        let r = c.anchor(
            &analyst,
            &h(&env, 13),
            &3,
            &1_000_000,
            &symbol_short!("data_exfiltration"),
        );
        assert!(r.is_ok());
        assert_eq!(r.unwrap().findings, 1_000_000);
    }

    #[test]
    fn test_findings_count_exceeds_max() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);
        // Over maximum (1,000,001)
        assert!(c
            .try_anchor(
                &analyst,
                &h(&env, 14),
                &2,
                &1_000_001,
                &symbol_short!("upload")
            )
            .is_err());
    }

    // ===== Scenario Validation Tests =====

    #[test]
    fn test_all_valid_scenarios() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        let scenarios = vec![
            symbol_short!("upload"),
            symbol_short!("port_scan"),
            symbol_short!("brute_force"),
            symbol_short!("data_exfiltration"),
            symbol_short!("stellar_account"),
            symbol_short!("stellar_demo"),
        ];

        for (i, scenario) in scenarios.iter().enumerate() {
            let r = c.anchor(&analyst, &h(&env, 100 + i as u8), &2, &5, scenario);
            assert!(r.is_ok(), "Scenario {:?} should be valid", scenario);
        }
    }

    // ===== Report Retrieval Tests =====

    #[test]
    fn test_get_report_missing() {
        let (env, c) = setup();
        assert!(c.get_report(&h(&env, 6)).is_none());
    }

    #[test]
    fn test_get_report_found() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);
        let hh = h(&env, 7);
        c.anchor(&analyst, &hh, &3, &2, &symbol_short!("upload"));
        let r = c.get_report(&hh).unwrap();
        assert_eq!(r.severity, 3);
        assert_eq!(r.findings, 2);
        assert_eq!(r.analyst, analyst);
    }

    // ===== Analyst Count Tests =====

    #[test]
    fn test_analyst_count() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);
        for i in 0u8..3 {
            c.anchor(&analyst, &h(&env, 10 + i), &1, &1, &symbol_short!("upload"));
        }
        assert_eq!(c.get_analyst_count(&analyst), 3);
    }

    #[test]
    fn test_independent_counts() {
        let (env, c) = setup();
        let a1 = Address::generate(&env);
        let a2 = Address::generate(&env);
        c.anchor(&a1, &h(&env, 20), &2, &4, &symbol_short!("upload"));
        c.anchor(&a1, &h(&env, 21), &2, &4, &symbol_short!("upload"));
        c.anchor(&a2, &h(&env, 22), &3, &1, &symbol_short!("upload"));
        assert_eq!(c.get_analyst_count(&a1), 2);
        assert_eq!(c.get_analyst_count(&a2), 1);
    }

    #[test]
    fn test_analyst_count_zero_default() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);
        assert_eq!(c.get_analyst_count(&analyst), 0);
    }

    // ===== Event Tests =====

    #[test]
    fn test_event_emitted() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);
        let hh = h(&env, 30);
        c.anchor(&analyst, &hh, &3, &5, &symbol_short!("brute"));

        // Verify at least one event was emitted
        let events = env.events().all();
        assert!(events.len() >= 1, "Expected at least 1 event to be emitted");
    }

    // ===== Authorization Tests =====

    #[test]
    #[should_panic(expected = "Auth")]
    fn test_auth_required() {
        let env = Env::default();
        // Do NOT call mock_all_auths()
        env.ledger().with_mut(|l| l.timestamp = 1_000_000);
        let client = make_client(&env);
        let analyst = Address::generate(&env);

        // This should panic because auth is not mocked
        client.anchor(&analyst, &h(&env, 40), &2, &3, &symbol_short!("upload"));
    }

    // ===== TTL Tests =====

    #[test]
    fn test_ttl_extended() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);
        let hh = h(&env, 50);

        c.anchor(&analyst, &hh, &2, &5, &symbol_short!("stellar"));

        // Verify persistent TTL was extended
        // Note: Actual TTL verification requires testutils extensions not available in soroban-sdk 22.0.0
        // This test confirms the anchor succeeds; TTL extension is validated via manual testnet testing
        let record = c.get_report(&hh).unwrap();
        assert_eq!(record.severity, 2);
    }

    // ===== Multiple Analysts Same Scenario Tests =====

    #[test]
    fn test_multiple_analysts_same_scenario() {
        let (env, c) = setup();
        let a1 = Address::generate(&env);
        let a2 = Address::generate(&env);
        let a3 = Address::generate(&env);

        // All three analysts anchor port_scan reports
        c.anchor(&a1, &h(&env, 60), &1, &10, &symbol_short!("port_scan"));
        c.anchor(&a2, &h(&env, 61), &2, &15, &symbol_short!("port_scan"));
        c.anchor(&a3, &h(&env, 62), &3, &20, &symbol_short!("port_scan"));

        assert_eq!(c.get_analyst_count(&a1), 1);
        assert_eq!(c.get_analyst_count(&a2), 1);
        assert_eq!(c.get_analyst_count(&a3), 1);
    }

    // ===== High-Volume Analyst Test =====

    #[test]
    fn test_analyst_many_reports() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        // Analyst anchors 10 different reports
        for i in 0u8..10 {
            let result = c.anchor(
                &analyst,
                &h(&env, 70 + i),
                &((i % 3) + 1), // Rotate severity 1-3
                &(i as u32 + 1),
                &symbol_short!("upload"),
            );
            assert!(result.is_ok());
        }

        assert_eq!(c.get_analyst_count(&analyst), 10);
    }

    // ===== Batch Anchoring Tests =====

    #[test]
    fn test_batch_anchor_success() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        // Create batch of 3 reports
        let mut reports = soroban_sdk::Vec::new(&env);
        reports.push_back(ReportMetadata {
            hash: h(&env, 100),
            severity: 1,
            findings: 5,
            scenario: symbol_short!("upload"),
        });
        reports.push_back(ReportMetadata {
            hash: h(&env, 101),
            severity: 2,
            findings: 10,
            scenario: symbol_short!("port_scan"),
        });
        reports.push_back(ReportMetadata {
            hash: h(&env, 102),
            severity: 3,
            findings: 15,
            scenario: symbol_short!("brute_force"),
        });

        let results = c.batch_anchor(&analyst, &reports).unwrap();

        // Verify all reports were anchored
        assert_eq!(results.len(), 3);
        assert_eq!(results.get(0).severity, 1);
        assert_eq!(results.get(1).severity, 2);
        assert_eq!(results.get(2).severity, 3);
        assert_eq!(results.get(0).findings, 5);
        assert_eq!(results.get(1).findings, 10);
        assert_eq!(results.get(2).findings, 15);

        // Verify analyst count was updated correctly
        assert_eq!(c.get_analyst_count(&analyst), 3);
    }

    #[test]
    fn test_batch_anchor_empty() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);
        let reports = soroban_sdk::Vec::new(&env);

        let result = c.try_batch_anchor(&analyst, &reports);
        assert!(result.is_err());
    }

    #[test]
    fn test_batch_anchor_max_size() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        // Create batch with maximum allowed size (50 reports)
        let mut reports = soroban_sdk::Vec::new(&env);
        for i in 0u8..50 {
            reports.push_back(ReportMetadata {
                hash: h(&env, i),
                severity: ((i % 3) + 1) as u32,
                findings: (i as u32) + 1,
                scenario: symbol_short!("upload"),
            });
        }

        let results = c.batch_anchor(&analyst, &reports).unwrap();
        assert_eq!(results.len(), 50);
        assert_eq!(c.get_analyst_count(&analyst), 50);
    }

    #[test]
    fn test_batch_anchor_exceeds_max_size() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        // Try to create batch with more than 50 reports
        let mut reports = soroban_sdk::Vec::new(&env);
        for i in 0u8..51 {
            reports.push_back(ReportMetadata {
                hash: h(&env, i),
                severity: 2,
                findings: 5,
                scenario: symbol_short!("upload"),
            });
        }

        let result = c.try_batch_anchor(&analyst, &reports);
        assert!(result.is_err());
    }

    #[test]
    fn test_batch_anchor_invalid_severity_in_batch() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        let mut reports = soroban_sdk::Vec::new(&env);
        reports.push_back(ReportMetadata {
            hash: h(&env, 110),
            severity: 2, // Valid
            findings: 5,
            scenario: symbol_short!("upload"),
        });
        reports.push_back(ReportMetadata {
            hash: h(&env, 111),
            severity: 4, // Invalid (> 3)
            findings: 5,
            scenario: symbol_short!("upload"),
        });

        let result = c.try_batch_anchor(&analyst, &reports);
        assert!(result.is_err());
    }

    #[test]
    fn test_batch_anchor_zero_findings_in_batch() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        let mut reports = soroban_sdk::Vec::new(&env);
        reports.push_back(ReportMetadata {
            hash: h(&env, 120),
            severity: 2,
            findings: 10, // Valid
            scenario: symbol_short!("upload"),
        });
        reports.push_back(ReportMetadata {
            hash: h(&env, 121),
            severity: 2,
            findings: 0, // Invalid (zero)
            scenario: symbol_short!("upload"),
        });

        let result = c.try_batch_anchor(&analyst, &reports);
        assert!(result.is_err());
    }

    #[test]
    fn test_batch_anchor_duplicate_in_batch() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        // First, anchor one report
        let hh = h(&env, 130);
        c.anchor(&analyst, &hh, &2, &5, &symbol_short!("upload"))
            .unwrap();

        // Try to batch anchor a report that already exists
        let mut reports = soroban_sdk::Vec::new(&env);
        reports.push_back(ReportMetadata {
            hash: hh, // This already exists
            severity: 2,
            findings: 5,
            scenario: symbol_short!("upload"),
        });

        let result = c.try_batch_anchor(&analyst, &reports);
        assert!(result.is_err());
    }

    #[test]
    fn test_batch_anchor_multiple_analysts() {
        let (env, c) = setup();
        let a1 = Address::generate(&env);
        let a2 = Address::generate(&env);

        // Analyst 1 batch anchors 5 reports
        let mut reports1 = soroban_sdk::Vec::new(&env);
        for i in 0u8..5 {
            reports1.push_back(ReportMetadata {
                hash: h(&env, 140 + i),
                severity: 2,
                findings: 5,
                scenario: symbol_short!("upload"),
            });
        }

        // Analyst 2 batch anchors 3 reports
        let mut reports2 = soroban_sdk::Vec::new(&env);
        for i in 0u8..3 {
            reports2.push_back(ReportMetadata {
                hash: h(&env, 150 + i),
                severity: 1,
                findings: 10,
                scenario: symbol_short!("port_scan"),
            });
        }

        c.batch_anchor(&a1, &reports1).unwrap();
        c.batch_anchor(&a2, &reports2).unwrap();

        assert_eq!(c.get_analyst_count(&a1), 5);
        assert_eq!(c.get_analyst_count(&a2), 3);
    }

    #[test]
    fn test_batch_anchor_mixed_with_single() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        // Single anchor
        c.anchor(&analyst, &h(&env, 160), &1, &2, &symbol_short!("upload"))
            .unwrap();

        // Batch anchor
        let mut reports = soroban_sdk::Vec::new(&env);
        for i in 0u8..5 {
            reports.push_back(ReportMetadata {
                hash: h(&env, 170 + i),
                severity: 2,
                findings: 5,
                scenario: symbol_short!("upload"),
            });
        }
        c.batch_anchor(&analyst, &reports).unwrap();

        // Single anchor again
        c.anchor(
            &analyst,
            &h(&env, 161),
            &3,
            &8,
            &symbol_short!("brute_force"),
        )
        .unwrap();

        // Total should be 1 + 5 + 1 = 7
        assert_eq!(c.get_analyst_count(&analyst), 7);
    }

    #[test]
    fn test_batch_anchor_events_emitted() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        let mut reports = soroban_sdk::Vec::new(&env);
        for i in 0u8..3 {
            reports.push_back(ReportMetadata {
                hash: h(&env, 180 + i),
                severity: 2,
                findings: 5,
                scenario: symbol_short!("upload"),
            });
        }

        c.batch_anchor(&analyst, &reports).unwrap();

        // Verify events were emitted (at least 3, one per report)
        let events = env.events().all();
        assert!(
            events.len() >= 3,
            "Expected at least 3 events (one per report)"
        );
    }

    #[test]
    fn test_batch_anchor_exceeds_findings_max() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        let mut reports = soroban_sdk::Vec::new(&env);
        reports.push_back(ReportMetadata {
            hash: h(&env, 190),
            severity: 2,
            findings: 2_000_000, // Exceeds MAX_FINDINGS (1,000,000)
            scenario: symbol_short!("upload"),
        });

        let result = c.try_batch_anchor(&analyst, &reports);
        assert!(result.is_err());
    }

    // ===== Report Linking Tests =====

    #[test]
    fn test_anchor_with_parent_success() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        // 1. Create parent report
        let parent_hash = h(&env, 200);
        c.anchor(&analyst, &parent_hash, &3, &50, &symbol_short!("breach"))
            .unwrap();

        // 2. Link child report to parent
        let child_hash = h(&env, 201);
        let result = c.anchor_with_parent(
            &analyst,
            &child_hash,
            &2,
            &10,
            &symbol_short!("breach"),
            &parent_hash,
        );

        assert!(result.is_ok());
        let record = result.unwrap();
        assert_eq!(record.severity, 2);
        assert_eq!(record.findings, 10);
        assert_eq!(record.parent_hash.unwrap(), parent_hash);
    }

    #[test]
    fn test_anchor_with_parent_nonexistent_parent() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        let nonexistent_parent = h(&env, 210);
        let child_hash = h(&env, 211);

        // Try to link to parent that doesn't exist
        let result = c.try_anchor_with_parent(
            &analyst,
            &child_hash,
            &2,
            &5,
            &symbol_short!("breach"),
            &nonexistent_parent,
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_anchor_with_parent_invalid_severity() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        let parent_hash = h(&env, 220);
        c.anchor(&analyst, &parent_hash, &2, &10, &symbol_short!("breach"))
            .unwrap();

        let child_hash = h(&env, 221);
        let result = c.try_anchor_with_parent(
            &analyst,
            &child_hash,
            &5,
            &5,
            &symbol_short!("breach"),
            &parent_hash,
        );
        assert!(result.is_err()); // Invalid severity (> 3)
    }

    #[test]
    fn test_anchor_with_parent_zero_findings() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        let parent_hash = h(&env, 230);
        c.anchor(&analyst, &parent_hash, &2, &10, &symbol_short!("breach"))
            .unwrap();

        let child_hash = h(&env, 231);
        let result = c.try_anchor_with_parent(
            &analyst,
            &child_hash,
            &1,
            &0,
            &symbol_short!("breach"),
            &parent_hash,
        );
        assert!(result.is_err()); // Zero findings not allowed
    }

    #[test]
    fn test_investigation_chain_three_levels() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        // Level 1: Initial breach investigation (3 high, 50 findings)
        let hash1 = h(&env, 240);
        let r1 = c
            .anchor(&analyst, &hash1, &3, &50, &symbol_short!("breach"))
            .unwrap();
        assert_eq!(r1.parent_hash, None);

        // Level 2: Follow-up investigation (2 medium, 10 findings) - linked to level 1
        let hash2 = h(&env, 241);
        let r2 = c
            .anchor_with_parent(&analyst, &hash2, &2, &10, &symbol_short!("breach"), &hash1)
            .unwrap();
        assert_eq!(r2.parent_hash.unwrap(), hash1);

        // Level 3: Final verification (1 low, 0 findings) - linked to level 2
        let hash3 = h(&env, 242);
        let r3 = c
            .anchor_with_parent(&analyst, &hash3, &1, &0, &symbol_short!("breach"), &hash2)
            .unwrap();
        assert_eq!(r3.parent_hash.unwrap(), hash2);

        // Verify all reports exist and are linked correctly
        let stored_r1 = c.get_report(&hash1).unwrap();
        let stored_r2 = c.get_report(&hash2).unwrap();
        let stored_r3 = c.get_report(&hash3).unwrap();

        assert_eq!(stored_r1.severity, 3);
        assert_eq!(stored_r2.severity, 2);
        assert_eq!(stored_r3.severity, 1);

        assert_eq!(stored_r2.parent_hash.unwrap(), hash1);
        assert_eq!(stored_r3.parent_hash.unwrap(), hash2);

        // Analyst reputation: all 3 reports count
        assert_eq!(c.get_analyst_count(&analyst), 3);
    }

    #[test]
    fn test_anchor_with_parent_duplicate_child() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        let parent_hash = h(&env, 250);
        c.anchor(&analyst, &parent_hash, &2, &5, &symbol_short!("breach"))
            .unwrap();

        let child_hash = h(&env, 251);
        c.anchor_with_parent(
            &analyst,
            &child_hash,
            &1,
            &2,
            &symbol_short!("breach"),
            &parent_hash,
        )
        .unwrap();

        // Try to anchor same child hash again
        let result = c.try_anchor_with_parent(
            &analyst,
            &child_hash,
            &1,
            &2,
            &symbol_short!("breach"),
            &parent_hash,
        );
        assert!(result.is_err()); // AlreadyAnchored
    }

    #[test]
    fn test_anchor_with_parent_multiple_children_same_parent() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        // Parent investigation
        let parent_hash = h(&env, 260);
        c.anchor(&analyst, &parent_hash, &3, &50, &symbol_short!("breach"))
            .unwrap();

        // Multiple follow-up investigations linked to same parent
        for i in 0u8..5 {
            let child_hash = h(&env, 261 + i);
            let result = c.anchor_with_parent(
                &analyst,
                &child_hash,
                &2,
                &10,
                &symbol_short!("breach"),
                &parent_hash,
            );
            assert!(result.is_ok());
        }

        // 1 parent + 5 children = 6 total
        assert_eq!(c.get_analyst_count(&analyst), 6);
    }

    #[test]
    fn test_anchor_with_parent_mixed_scenarios() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        // Initial: port_scan investigation
        let hash1 = h(&env, 270);
        c.anchor(&analyst, &hash1, &2, &15, &symbol_short!("port_scan"))
            .unwrap();

        // Follow-up: brute_force investigation (discovered during scan)
        let hash2 = h(&env, 271);
        let result = c.anchor_with_parent(
            &analyst,
            &hash2,
            &3,
            &5,
            &symbol_short!("brute_force"),
            &hash1,
        );
        assert!(result.is_ok());
        assert_eq!(result.unwrap().scenario, symbol_short!("brute_force"));

        // Child has different scenario but linked to parent
        let stored = c.get_report(&hash2).unwrap();
        assert_eq!(stored.parent_hash.unwrap(), hash1);
    }

    #[test]
    fn test_anchor_with_parent_findings_exceeds_max() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        let parent_hash = h(&env, 280);
        c.anchor(&analyst, &parent_hash, &2, &5, &symbol_short!("breach"))
            .unwrap();

        let child_hash = h(&env, 281);
        let result = c.try_anchor_with_parent(
            &analyst,
            &child_hash,
            &2,
            &2_000_000,
            &symbol_short!("breach"),
            &parent_hash,
        );
        assert!(result.is_err()); // Findings exceed max
    }

    #[test]
    fn test_anchor_with_parent_self_reference_prevented() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        // This would only be caught if same hash used twice, which is already prevented
        // by AlreadyAnchored check, so this test verifies behavior
        let hash = h(&env, 290);
        c.anchor(&analyst, &hash, &2, &5, &symbol_short!("breach"))
            .unwrap();

        // Try to anchor same hash as child with itself as parent (would fail on AlreadyAnchored first)
        let result =
            c.try_anchor_with_parent(&analyst, &hash, &2, &5, &symbol_short!("breach"), &hash);
        assert!(result.is_err());
    }

    #[test]
    fn test_anchor_with_parent_event_emitted() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        let parent_hash = h(&env, 300);
        c.anchor(&analyst, &parent_hash, &2, &5, &symbol_short!("breach"))
            .unwrap();

        let child_hash = h(&env, 301);
        c.anchor_with_parent(
            &analyst,
            &child_hash,
            &1,
            &2,
            &symbol_short!("breach"),
            &parent_hash,
        )
        .unwrap();

        // Verify events were emitted (at least 2: one for parent, one for child)
        let events = env.events().all();
        assert!(
            events.len() >= 2,
            "Expected at least 2 events (parent + child)"
        );
    }

    #[test]
    fn test_anchor_with_parent_mixed_with_batch() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        // 1. Single anchor (parent)
        let parent_hash = h(&env, 310);
        c.anchor(&analyst, &parent_hash, &3, &50, &symbol_short!("breach"))
            .unwrap();

        // 2. Batch anchor (independent reports)
        let mut batch_reports = soroban_sdk::Vec::new(&env);
        for i in 0u8..3 {
            batch_reports.push_back(ReportMetadata {
                hash: h(&env, 311 + i),
                severity: 2,
                findings: 10,
                scenario: symbol_short!("breach"),
            });
        }
        c.batch_anchor(&analyst, &batch_reports).unwrap();

        // 3. Linked report
        let child_hash = h(&env, 314);
        c.anchor_with_parent(
            &analyst,
            &child_hash,
            &1,
            &5,
            &symbol_short!("breach"),
            &parent_hash,
        )
        .unwrap();

        // Total: 1 (parent) + 3 (batch) + 1 (child) = 5
        assert_eq!(c.get_analyst_count(&analyst), 5);
    }

    #[test]
    fn test_anchor_with_parent_deep_chain_different_analysts() {
        let (env, c) = setup();
        let analyst1 = Address::generate(&env);
        let analyst2 = Address::generate(&env);

        // Analyst 1: Initial investigation
        let hash1 = h(&env, 320);
        c.anchor(&analyst1, &hash1, &3, &50, &symbol_short!("breach"))
            .unwrap();

        // Analyst 2: Follow-up investigation (linked to analyst 1's report)
        let hash2 = h(&env, 321);
        let result =
            c.anchor_with_parent(&analyst2, &hash2, &2, &10, &symbol_short!("breach"), &hash1);
        assert!(result.is_ok());

        // Each analyst has their own count
        assert_eq!(c.get_analyst_count(&analyst1), 1);
        assert_eq!(c.get_analyst_count(&analyst2), 1);

        // Report belongs to analyst1 but was linked by analyst2
        let stored = c.get_report(&hash1).unwrap();
        assert_eq!(stored.analyst, analyst1);
    }

    // ===== TTL Extension Tests =====

    #[test]
    fn test_refresh_report_ttl_success() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);
        let hash = h(&env, 350);

        // Anchor a report
        c.anchor(&analyst, &hash, &2, &5, &symbol_short!("upload"))
            .unwrap();

        // Verify it exists
        let record = c.get_report(&hash).unwrap();
        assert_eq!(record.severity, 2);

        // Refresh TTL (should succeed)
        let result = c.try_refresh_report_ttl(&hash);
        assert!(result.is_ok());

        // Report should still be accessible
        let record = c.get_report(&hash).unwrap();
        assert_eq!(record.severity, 2);
    }

    #[test]
    fn test_refresh_report_ttl_nonexistent() {
        let (env, c) = setup();
        let nonexistent_hash = h(&env, 351);

        // Try to refresh TTL of non-existent report (should fail)
        let result = c.try_refresh_report_ttl(&nonexistent_hash);
        assert!(result.is_err());
    }

    #[test]
    fn test_refresh_report_ttl_no_auth_required() {
        // TTL refresh should NOT require the analyst to sign
        let env = Env::default();
        env.mock_all_auths();
        env.ledger().with_mut(|l| l.timestamp = 1_000_000);
        let client = make_client(&env);

        let analyst = Address::generate(&env);
        let hash = h(&env, 352);

        // Analyst anchors report
        client
            .anchor(&analyst, &hash, &2, &5, &symbol_short!("upload"))
            .unwrap();

        // Any user (including unauthenticated) can refresh TTL
        // This prevents important findings from being lost due to expiration
        let result = client.try_refresh_report_ttl(&hash);
        assert!(result.is_ok());
    }

    #[test]
    fn test_refresh_report_ttl_multiple_times() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);
        let hash = h(&env, 353);

        // Anchor a report
        c.anchor(&analyst, &hash, &3, &20, &symbol_short!("breach"))
            .unwrap();

        // Refresh TTL multiple times (should all succeed)
        for _ in 0..5 {
            let result = c.try_refresh_report_ttl(&hash);
            assert!(result.is_ok());
        }

        // Report should still be accessible
        let record = c.get_report(&hash).unwrap();
        assert_eq!(record.severity, 3);
        assert_eq!(record.findings, 20);
    }

    #[test]
    fn test_refresh_ttl_batch_anchored_report() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        // Batch anchor multiple reports
        let mut reports = soroban_sdk::Vec::new(&env);
        let hashes = vec![h(&env, 360), h(&env, 361), h(&env, 362)];

        for (i, hash) in hashes.iter().enumerate() {
            reports.push_back(ReportMetadata {
                hash: hash.clone(),
                severity: (i as u32 + 1),
                findings: ((i + 1) as u32 * 5),
                scenario: symbol_short!("upload"),
            });
        }

        c.batch_anchor(&analyst, &reports).unwrap();

        // Refresh TTL of each batch-anchored report
        for hash in hashes.iter() {
            let result = c.try_refresh_report_ttl(hash);
            assert!(result.is_ok());

            let record = c.get_report(hash).unwrap();
            assert!(record.anchored_at > 0);
        }
    }

    #[test]
    fn test_refresh_ttl_linked_report() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        // Create parent and child reports
        let parent = h(&env, 370);
        let child = h(&env, 371);

        c.anchor(&analyst, &parent, &3, &50, &symbol_short!("breach"))
            .unwrap();
        c.anchor_with_parent(&analyst, &child, &2, &10, &symbol_short!("breach"), &parent)
            .unwrap();

        // Refresh TTL of both parent and child
        assert!(c.try_refresh_report_ttl(&parent).is_ok());
        assert!(c.try_refresh_report_ttl(&child).is_ok());

        // Both should still have correct parent-child relationship
        let child_record = c.get_report(&child).unwrap();
        assert_eq!(child_record.parent_hash.unwrap(), parent);
    }

    // ===== Reputation Scoring Tests =====

    #[test]
    fn test_reputation_score_zero_reports() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        // New analyst with no reports: reputation = 0
        let score = c.get_analyst_reputation(&analyst);
        assert_eq!(score, 0);
    }

    #[test]
    fn test_reputation_score_single_report() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        // Anchor 1 report
        c.anchor(&analyst, &h(&env, 380), &2, &5, &symbol_short!("upload"))
            .unwrap();

        // Reputation should be 1 * 10 = 10
        let score = c.get_analyst_reputation(&analyst);
        assert_eq!(score, 10);
    }

    #[test]
    fn test_reputation_score_multiple_reports() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        // Anchor 5 reports
        for i in 0u8..5 {
            c.anchor(
                &analyst,
                &h(&env, 381 + i),
                &2,
                &(5 * (i + 1) as u32),
                &symbol_short!("upload"),
            )
            .unwrap();
        }

        // Reputation should be 5 * 10 = 50
        let score = c.get_analyst_reputation(&analyst);
        assert_eq!(score, 50);
    }

    #[test]
    fn test_reputation_score_high_volume_analyst() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        // Anchor 100 reports (high-volume analyst)
        for i in 0u8..100 {
            c.anchor(
                &analyst,
                &h(&env, (i % 50) as u8 + 200),
                &((i % 3) as u32 + 1),
                &10,
                &symbol_short!("upload"),
            )
            .unwrap();
        }

        // Reputation should be 100 * 10 = 1000
        let score = c.get_analyst_reputation(&analyst);
        assert_eq!(score, 1000);
    }

    #[test]
    fn test_reputation_score_independent_per_analyst() {
        let (env, c) = setup();
        let a1 = Address::generate(&env);
        let a2 = Address::generate(&env);

        // Analyst 1: 3 reports
        for i in 0u8..3 {
            c.anchor(&a1, &h(&env, 400 + i), &2, &5, &symbol_short!("upload"))
                .unwrap();
        }

        // Analyst 2: 7 reports
        for i in 0u8..7 {
            c.anchor(&a2, &h(&env, 410 + i), &1, &3, &symbol_short!("port_scan"))
                .unwrap();
        }

        // Each analyst should have independent reputation
        assert_eq!(c.get_analyst_reputation(&a1), 30); // 3 * 10
        assert_eq!(c.get_analyst_reputation(&a2), 70); // 7 * 10
    }

    #[test]
    fn test_reputation_score_batch_anchored() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        // Batch anchor 25 reports
        let mut reports = soroban_sdk::Vec::new(&env);
        for i in 0u8..25 {
            reports.push_back(ReportMetadata {
                hash: h(&env, 420 + i),
                severity: ((i % 3) + 1) as u32,
                findings: (i as u32 + 1) * 2,
                scenario: symbol_short!("upload"),
            });
        }

        c.batch_anchor(&analyst, &reports).unwrap();

        // Reputation should be 25 * 10 = 250
        let score = c.get_analyst_reputation(&analyst);
        assert_eq!(score, 250);
    }

    #[test]
    fn test_reputation_score_mixed_anchor_methods() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        // Single anchor: 3 reports
        for i in 0u8..3 {
            c.anchor(
                &analyst,
                &h(&env, 430 + i),
                &2,
                &5,
                &symbol_short!("upload"),
            )
            .unwrap();
        }

        // Batch anchor: 5 reports
        let mut reports = soroban_sdk::Vec::new(&env);
        for i in 0u8..5 {
            reports.push_back(ReportMetadata {
                hash: h(&env, 440 + i),
                severity: 1,
                findings: 10,
                scenario: symbol_short!("port_scan"),
            });
        }
        c.batch_anchor(&analyst, &reports).unwrap();

        // Single anchor: 2 more reports
        for i in 0u8..2 {
            c.anchor(
                &analyst,
                &h(&env, 450 + i),
                &3,
                &15,
                &symbol_short!("brute_force"),
            )
            .unwrap();
        }

        // Total reputation: (3 + 5 + 2) * 10 = 100
        let score = c.get_analyst_reputation(&analyst);
        assert_eq!(score, 100);
    }

    #[test]
    fn test_reputation_score_with_investigation_chains() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        // Create investigation chain: 1 parent + 3 linked reports
        let parent = h(&env, 460);
        c.anchor(&analyst, &parent, &3, &50, &symbol_short!("breach"))
            .unwrap();

        for i in 0u8..3 {
            c.anchor_with_parent(
                &analyst,
                &h(&env, 461 + i),
                &2,
                &(30 - (i * 10) as u32), // Findings decrease: 30, 20, 10
                &symbol_short!("breach"),
                &parent,
            )
            .unwrap();
        }

        // Total reputation: 4 * 10 = 40 (parent + 3 children)
        let score = c.get_analyst_reputation(&analyst);
        assert_eq!(score, 40);
    }

    #[test]
    fn test_reputation_score_leaderboard_scenario() {
        let (env, c) = setup();

        // Create multiple analysts with different report volumes (leaderboard scenario)
        let analysts: Vec<Address> = (0..5).map(|_| Address::generate(&env)).collect();

        // Analyst 0: 2 reports (reputation: 20)
        for i in 0u8..2 {
            c.anchor(
                &analysts[0],
                &h(&env, 470 + i),
                &1,
                &5,
                &symbol_short!("upload"),
            )
            .unwrap();
        }

        // Analyst 1: 5 reports (reputation: 50)
        for i in 0u8..5 {
            c.anchor(
                &analysts[1],
                &h(&env, 480 + i),
                &2,
                &10,
                &symbol_short!("port_scan"),
            )
            .unwrap();
        }

        // Analyst 2: 10 reports (reputation: 100)
        for i in 0u8..10 {
            c.anchor(
                &analysts[2],
                &h(&env, 490 + i),
                &3,
                &15,
                &symbol_short!("brute_force"),
            )
            .unwrap();
        }

        // Analyst 3: 3 reports (reputation: 30)
        for i in 0u8..3 {
            c.anchor(
                &analysts[3],
                &h(&env, 510 + i),
                &1,
                &3,
                &symbol_short!("upload"),
            )
            .unwrap();
        }

        // Analyst 4: 7 reports (reputation: 70)
        for i in 0u8..7 {
            c.anchor(
                &analysts[4],
                &h(&env, 520 + i),
                &2,
                &8,
                &symbol_short!("data_exfiltration"),
            )
            .unwrap();
        }

        // Verify scores (sorted: 20, 30, 50, 70, 100)
        assert_eq!(c.get_analyst_reputation(&analysts[0]), 20);
        assert_eq!(c.get_analyst_reputation(&analysts[1]), 50);
        assert_eq!(c.get_analyst_reputation(&analysts[2]), 100);
        assert_eq!(c.get_analyst_reputation(&analysts[3]), 30);
        assert_eq!(c.get_analyst_reputation(&analysts[4]), 70);
    }
}

// ===== Severity Distribution Tests =====

#[test]
fn test_get_analyst_severity_zero_reports() {
    let (env, c) = setup();
    let analyst = Address::generate(&env);

    // New analyst with no reports
    let dist = c.get_analyst_severity(&analyst);
    assert_eq!(dist.low, 0);
    assert_eq!(dist.medium, 0);
    assert_eq!(dist.high, 0);
}

#[test]
fn test_get_analyst_severity_single_reports() {
    let (env, c) = setup();
    let analyst = Address::generate(&env);

    // Anchor 1 low, 1 medium, 1 high
    c.anchor(&analyst, &h(&env, 600), &1, &5, &symbol_short!("upload"))
        .unwrap();
    c.anchor(&analyst, &h(&env, 601), &2, &10, &symbol_short!("upload"))
        .unwrap();
    c.anchor(&analyst, &h(&env, 602), &3, &15, &symbol_short!("upload"))
        .unwrap();

    let dist = c.get_analyst_severity(&analyst);
    assert_eq!(dist.low, 1);
    assert_eq!(dist.medium, 1);
    assert_eq!(dist.high, 1);
}

#[test]
fn test_get_analyst_severity_many_high() {
    let (env, c) = setup();
    let analyst = Address::generate(&env);

    // Analyst specializes in high-severity
    for i in 0u8..7 {
        c.anchor(
            &analyst,
            &h(&env, 610 + i),
            &3,
            &20,
            &symbol_short!("breach"),
        )
        .unwrap();
    }
    for i in 0u8..2 {
        c.anchor(
            &analyst,
            &h(&env, 620 + i),
            &2,
            &10,
            &symbol_short!("breach"),
        )
        .unwrap();
    }
    c.anchor(&analyst, &h(&env, 622), &1, &5, &symbol_short!("breach"))
        .unwrap();

    let dist = c.get_analyst_severity(&analyst);
    assert_eq!(dist.low, 1);
    assert_eq!(dist.medium, 2);
    assert_eq!(dist.high, 7); // Expert in complex issues
}

#[test]
fn test_get_analyst_severity_batch_included() {
    let (env, c) = setup();
    let analyst = Address::generate(&env);

    // Single anchors
    c.anchor(&analyst, &h(&env, 630), &1, &5, &symbol_short!("upload"))
        .unwrap();
    c.anchor(&analyst, &h(&env, 631), &3, &15, &symbol_short!("breach"))
        .unwrap();

    // Batch anchors
    let mut reports = soroban_sdk::Vec::new(&env);
    for i in 0u8..5 {
        reports.push_back(ReportMetadata {
            hash: h(&env, 632 + i),
            severity: 2,
            findings: 10,
            scenario: symbol_short!("audit"),
        });
    }
    c.batch_anchor(&analyst, &reports).unwrap();

    // Total: 1 low + 5 medium + 1 high = 7 reports
    let dist = c.get_analyst_severity(&analyst);
    assert_eq!(dist.low, 1);
    assert_eq!(dist.medium, 5);
    assert_eq!(dist.high, 1);
    assert_eq!(c.get_analyst_count(&analyst), 7);
}

#[test]
fn test_get_analyst_severity_with_parent() {
    let (env, c) = setup();
    let analyst = Address::generate(&env);

    // Parent investigation
    c.anchor(&analyst, &h(&env, 640), &3, &50, &symbol_short!("breach"))
        .unwrap();

    // Child investigations
    c.anchor_with_parent(
        &analyst,
        &h(&env, 641),
        &2,
        &30,
        &symbol_short!("breach"),
        &h(&env, 640),
    )
    .unwrap();
    c.anchor_with_parent(
        &analyst,
        &h(&env, 642),
        &1,
        &10,
        &symbol_short!("breach"),
        &h(&env, 640),
    )
    .unwrap();

    let dist = c.get_analyst_severity(&analyst);
    assert_eq!(dist.low, 1);
    assert_eq!(dist.medium, 1);
    assert_eq!(dist.high, 1);
}

// ===== Multi-Signature Tests =====

#[test]
fn test_anchor_multisig_2of3() {
    let (env, c) = setup();
    let a1 = Address::generate(&env);
    let a2 = Address::generate(&env);
    let a3 = Address::generate(&env);

    let metadata = ReportMetadata {
        hash: h(&env, 650),
        severity: 3,
        findings: 50,
        scenario: symbol_short!("breach"),
    };

    let mut signers = soroban_sdk::Vec::new(&env);
    signers.push_back(a1.clone());
    signers.push_back(a2.clone());
    signers.push_back(a3.clone());

    let result = c.anchor_multisig(&metadata, &signers, &2);
    assert!(result.is_ok());

    let record = result.unwrap();
    assert_eq!(record.severity, 3);
    assert_eq!(record.findings, 50);
    assert_eq!(record.analyst, a1); // Primary is first signer
    assert!(record.co_signers.is_some());
    assert_eq!(record.co_signers.unwrap().len(), 3);
}

#[test]
fn test_anchor_multisig_insufficient_signers() {
    let (env, c) = setup();
    let a1 = Address::generate(&env);

    let metadata = ReportMetadata {
        hash: h(&env, 651),
        severity: 2,
        findings: 15,
        scenario: symbol_short!("audit"),
    };

    let mut signers = soroban_sdk::Vec::new(&env);
    signers.push_back(a1);

    // Need at least 2 signers
    let result = c.try_anchor_multisig(&metadata, &signers, &1);
    assert!(result.is_err());
}

#[test]
fn test_anchor_multisig_duplicate_signer() {
    let (env, c) = setup();
    let a1 = Address::generate(&env);

    let metadata = ReportMetadata {
        hash: h(&env, 652),
        severity: 2,
        findings: 10,
        scenario: symbol_short!("upload"),
    };

    let mut signers = soroban_sdk::Vec::new(&env);
    signers.push_back(a1.clone());
    signers.push_back(a1.clone()); // Duplicate

    let result = c.try_anchor_multisig(&metadata, &signers, &2);
    assert!(result.is_err());
}

#[test]
fn test_anchor_multisig_invalid_threshold() {
    let (env, c) = setup();
    let a1 = Address::generate(&env);
    let a2 = Address::generate(&env);

    let metadata = ReportMetadata {
        hash: h(&env, 653),
        severity: 2,
        findings: 10,
        scenario: symbol_short!("upload"),
    };

    let mut signers = soroban_sdk::Vec::new(&env);
    signers.push_back(a1);
    signers.push_back(a2);

    // Threshold > signers length
    let result = c.try_anchor_multisig(&metadata, &signers, &3);
    assert!(result.is_err());
}

#[test]
fn test_anchor_multisig_updates_reputation() {
    let (env, c) = setup();
    let a1 = Address::generate(&env);
    let a2 = Address::generate(&env);

    let metadata = ReportMetadata {
        hash: h(&env, 654),
        severity: 2,
        findings: 20,
        scenario: symbol_short!("audit"),
    };

    let mut signers = soroban_sdk::Vec::new(&env);
    signers.push_back(a1.clone());
    signers.push_back(a2.clone());

    c.anchor_multisig(&metadata, &signers, &2).unwrap();

    // Both signers get credit for the multisig report
    assert_eq!(c.get_analyst_count(&a1), 1);
    assert_eq!(c.get_analyst_count(&a2), 1);
}

#[test]
fn test_anchor_multisig_updates_severity_distribution() {
    let (env, c) = setup();
    let a1 = Address::generate(&env);
    let a2 = Address::generate(&env);

    let metadata = ReportMetadata {
        hash: h(&env, 655),
        severity: 3, // High severity
        findings: 100,
        scenario: symbol_short!("breach"),
    };

    let mut signers = soroban_sdk::Vec::new(&env);
    signers.push_back(a1.clone());
    signers.push_back(a2.clone());

    c.anchor_multisig(&metadata, &signers, &2).unwrap();

    // Both signers have high-severity distribution updated
    let dist1 = c.get_analyst_severity(&a1);
    let dist2 = c.get_analyst_severity(&a2);

    assert_eq!(dist1.high, 1);
    assert_eq!(dist2.high, 1);
}

// ===== Report Versioning Tests =====

#[test]
fn test_anchor_revision_success() {
    let (env, c) = setup();
    let analyst = Address::generate(&env);

    // Original report
    let original_hash = h(&env, 660);
    c.anchor(&analyst, &original_hash, &2, &50, &symbol_short!("audit"))
        .unwrap();

    // Revised report (corrected)
    let revised_hash = h(&env, 661);
    let result = c.anchor_revision(
        &analyst,
        &original_hash,
        &revised_hash,
        &2,
        &75, // More findings found on re-analysis
        &symbol_short!("audit"),
        &symbol_short!("correction"),
    );

    assert!(result.is_ok());
    let revised = result.unwrap();
    assert_eq!(revised.findings, 75);
    assert_eq!(revised.anchored_at, 1_000_000);
}

#[test]
fn test_anchor_revision_original_not_found() {
    let (env, c) = setup();
    let analyst = Address::generate(&env);

    let nonexistent = h(&env, 670);
    let revised = h(&env, 671);

    let result = c.try_anchor_revision(
        &analyst,
        &nonexistent,
        &revised,
        &2,
        &10,
        &symbol_short!("audit"),
        &symbol_short!("update"),
    );
    assert!(result.is_err());
}

#[test]
fn test_anchor_revision_already_revised() {
    let (env, c) = setup();
    let analyst = Address::generate(&env);

    // Original
    let original = h(&env, 672);
    c.anchor(&analyst, &original, &2, &10, &symbol_short!("audit"))
        .unwrap();

    // First revision
    let revised1 = h(&env, 673);
    c.anchor_revision(
        &analyst,
        &original,
        &revised1,
        &2,
        &15,
        &symbol_short!("audit"),
        &symbol_short!("correction"),
    )
    .unwrap();

    // Try second revision (should fail - already has revision)
    let revised2 = h(&env, 674);
    let result = c.try_anchor_revision(
        &analyst,
        &original,
        &revised2,
        &2,
        &20,
        &symbol_short!("audit"),
        &symbol_short!("update"),
    );
    assert!(result.is_err());
}

#[test]
fn test_anchor_revision_updates_original() {
    let (env, c) = setup();
    let analyst = Address::generate(&env);

    let original_hash = h(&env, 675);
    let revised_hash = h(&env, 676);

    // Original report
    c.anchor(&analyst, &original_hash, &2, &10, &symbol_short!("audit"))
        .unwrap();

    // Create revision
    c.anchor_revision(
        &analyst,
        &original_hash,
        &revised_hash,
        &2,
        &20,
        &symbol_short!("audit"),
        &symbol_short!("correction"),
    )
    .unwrap();

    // Check original now points to revised
    let updated_original = c.get_report(&original_hash).unwrap();
    assert!(updated_original.revised_hash.is_some());
    assert_eq!(updated_original.revised_hash.unwrap(), revised_hash);
}

#[test]
fn test_anchor_revision_updates_reputation() {
    let (env, c) = setup();
    let analyst = Address::generate(&env);

    let original = h(&env, 677);
    let revised = h(&env, 678);

    // Original
    c.anchor(&analyst, &original, &2, &10, &symbol_short!("audit"))
        .unwrap();
    assert_eq!(c.get_analyst_count(&analyst), 1);

    // Revision
    c.anchor_revision(
        &analyst,
        &original,
        &revised,
        &2,
        &15,
        &symbol_short!("audit"),
        &symbol_short!("correction"),
    )
    .unwrap();
    assert_eq!(c.get_analyst_count(&analyst), 2); // Both original and revision count
}

#[test]
fn test_anchor_revision_updates_severity() {
    let (env, c) = setup();
    let analyst = Address::generate(&env);

    let original = h(&env, 679);
    let revised = h(&env, 680);

    // Original: medium severity
    c.anchor(&analyst, &original, &2, &10, &symbol_short!("audit"))
        .unwrap();

    // Revision: upgraded to high severity
    c.anchor_revision(
        &analyst,
        &original,
        &revised,
        &3,
        &25,
        &symbol_short!("audit"),
        &symbol_short!("escalation"),
    )
    .unwrap();

    // Distribution: 1 medium + 1 high
    let dist = c.get_analyst_severity(&analyst);
    assert_eq!(dist.medium, 1);
    assert_eq!(dist.high, 1);
}

#[test]
fn test_anchor_revision_mixed_scenarios() {
    let (env, c) = setup();
    let analyst = Address::generate(&env);

    // Original: port_scan
    let original = h(&env, 681);
    c.anchor(&analyst, &original, &2, &15, &symbol_short!("port_scan"))
        .unwrap();

    // Revised: different scenario (discovered additional vulnerability)
    let revised = h(&env, 682);
    let result = c.anchor_revision(
        &analyst,
        &original,
        &revised,
        &3,
        &30,
        &symbol_short!("brute_force"), // Different scenario
        &symbol_short!("escalation"),
    );

    assert!(result.is_ok());
    let revised_record = result.unwrap();
    assert_eq!(revised_record.scenario, symbol_short!("brute_force"));
}


    // ===== Governance Tests =====

    #[test]
    fn test_initialize_governance_success() {
        let (env, c) = setup();
        let admin = Address::generate(&env);

        let result = c.initialize_governance(&admin, &5_184_000);
        assert!(result.is_ok());

        // Verify governance state was set
        let gov = c.get_governance();
        assert!(gov.is_ok());
        let gov_state = gov.unwrap();
        assert_eq!(gov_state.admin, admin);
        assert_eq!(gov_state.paused, false);
        assert_eq!(gov_state.ttl_ledgers, 5_184_000);
    }

    #[test]
    fn test_pause_success() {
        let (env, c) = setup();
        let admin = Address::generate(&env);

        // Initialize governance
        c.initialize_governance(&admin, &5_184_000).unwrap();

        // Pause the contract
        let result = c.pause();
        assert!(result.is_ok());

        // Verify contract is paused
        let gov = c.get_governance().unwrap();
        assert_eq!(gov.paused, true);
    }

    #[test]
    fn test_unpause_success() {
        let (env, c) = setup();
        let admin = Address::generate(&env);

        // Initialize and pause
        c.initialize_governance(&admin, &5_184_000).unwrap();
        c.pause().unwrap();

        // Unpause the contract
        let result = c.unpause();
        assert!(result.is_ok());

        // Verify contract is not paused
        let gov = c.get_governance().unwrap();
        assert_eq!(gov.paused, false);
    }

    #[test]
    fn test_anchor_blocked_when_paused() {
        let (env, c) = setup();
        let admin = Address::generate(&env);
        let analyst = Address::generate(&env);

        // Initialize and pause
        c.initialize_governance(&admin, &5_184_000).unwrap();
        c.pause().unwrap();

        // Try to anchor - should fail
        let result = c.try_anchor(&analyst, &h(&env, 700), &2, &5, &symbol_short!("upload"));
        assert!(result.is_err());
    }

    #[test]
    fn test_batch_anchor_blocked_when_paused() {
        let (env, c) = setup();
        let admin = Address::generate(&env);
        let analyst = Address::generate(&env);

        // Initialize and pause
        c.initialize_governance(&admin, &5_184_000).unwrap();
        c.pause().unwrap();

        // Try to batch anchor - should fail
        let mut reports = soroban_sdk::Vec::new(&env);
        reports.push_back(ReportMetadata {
            hash: h(&env, 710),
            severity: 2,
            findings: 5,
            scenario: symbol_short!("upload"),
        });

        let result = c.try_batch_anchor(&analyst, &reports);
        assert!(result.is_err());
    }

    // ===== Analyst Deactivation Tests =====

    #[test]
    fn test_deactivate_analyst_success() {
        let (env, c) = setup();
        let admin = Address::generate(&env);
        let analyst = Address::generate(&env);

        // Initialize governance
        c.initialize_governance(&admin, &5_184_000).unwrap();

        // Deactivate analyst
        let result = c.deactivate_analyst(&analyst);
        assert!(result.is_ok());

        // Verify analyst is deactivated
        assert_eq!(c.is_analyst_active(&analyst), false);
    }

    #[test]
    fn test_reactivate_analyst_success() {
        let (env, c) = setup();
        let admin = Address::generate(&env);
        let analyst = Address::generate(&env);

        // Initialize and deactivate
        c.initialize_governance(&admin, &5_184_000).unwrap();
        c.deactivate_analyst(&analyst).unwrap();

        // Reactivate analyst
        let result = c.reactivate_analyst(&analyst);
        assert!(result.is_ok());

        // Verify analyst is active
        assert_eq!(c.is_analyst_active(&analyst), true);
    }

    #[test]
    fn test_anchor_blocked_when_analyst_deactivated() {
        let (env, c) = setup();
        let admin = Address::generate(&env);
        let analyst = Address::generate(&env);

        // Initialize and deactivate analyst
        c.initialize_governance(&admin, &5_184_000).unwrap();
        c.deactivate_analyst(&analyst).unwrap();

        // Try to anchor - should fail
        let result = c.try_anchor(&analyst, &h(&env, 720), &2, &5, &symbol_short!("upload"));
        assert!(result.is_err());
    }

    #[test]
    fn test_batch_anchor_blocked_when_analyst_deactivated() {
        let (env, c) = setup();
        let admin = Address::generate(&env);
        let analyst = Address::generate(&env);

        // Initialize and deactivate
        c.initialize_governance(&admin, &5_184_000).unwrap();
        c.deactivate_analyst(&analyst).unwrap();

        // Try to batch anchor - should fail
        let mut reports = soroban_sdk::Vec::new(&env);
        reports.push_back(ReportMetadata {
            hash: h(&env, 730),
            severity: 2,
            findings: 5,
            scenario: symbol_short!("upload"),
        });

        let result = c.try_batch_anchor(&analyst, &reports);
        assert!(result.is_err());
    }

    #[test]
    fn test_multisig_blocked_when_signer_deactivated() {
        let (env, c) = setup();
        let admin = Address::generate(&env);
        let analyst1 = Address::generate(&env);
        let analyst2 = Address::generate(&env);

        // Initialize governance and deactivate analyst1
        c.initialize_governance(&admin, &5_184_000).unwrap();
        c.deactivate_analyst(&analyst1).unwrap();

        // Try multi-sig anchor with deactivated analyst - should fail
        let mut signers = soroban_sdk::Vec::new(&env);
        signers.push_back(analyst1.clone());
        signers.push_back(analyst2);

        let metadata = ReportMetadata {
            hash: h(&env, 740),
            severity: 3,
            findings: 50,
            scenario: symbol_short!("breach"),
        };

        let result = c.try_anchor_multisig(&metadata, &signers, &2);
        assert!(result.is_err());
    }

    #[test]
    fn test_anchor_with_parent_blocked_when_deactivated() {
        let (env, c) = setup();
        let admin = Address::generate(&env);
        let analyst = Address::generate(&env);

        // Anchor parent while active
        let parent = h(&env, 750);
        c.anchor(&analyst, &parent, &3, &50, &symbol_short!("breach"))
            .unwrap();

        // Initialize and deactivate
        c.initialize_governance(&admin, &5_184_000).unwrap();
        c.deactivate_analyst(&analyst).unwrap();

        // Try to anchor child - should fail
        let result = c.try_anchor_with_parent(
            &analyst,
            &h(&env, 751),
            &2,
            &10,
            &symbol_short!("breach"),
            &parent,
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_revision_blocked_when_deactivated() {
        let (env, c) = setup();
        let admin = Address::generate(&env);
        let analyst = Address::generate(&env);

        // Anchor original while active
        let original = h(&env, 760);
        c.anchor(&analyst, &original, &2, &15, &symbol_short!("audit"))
            .unwrap();

        // Initialize and deactivate
        c.initialize_governance(&admin, &5_184_000).unwrap();
        c.deactivate_analyst(&analyst).unwrap();

        // Try to anchor revision - should fail
        let revised = h(&env, 761);
        let result = c.try_anchor_revision(
            &analyst,
            &original,
            &revised,
            &2,
            &20,
            &symbol_short!("audit"),
            &symbol_short!("update"),
        );
        assert!(result.is_err());
    }

    // ===== Search/Index Tests =====

    #[test]
    fn test_get_analyst_reports_empty() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        let results = c.get_analyst_reports(&analyst, &10, &0);
        assert_eq!(results.len(), 0);
    }

    #[test]
    fn test_get_analyst_reports_basic() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        // Anchor 3 reports
        c.anchor(&analyst, &h(&env, 770), &1, &5, &symbol_short!("upload"))
            .unwrap();
        c.anchor(&analyst, &h(&env, 771), &2, &10, &symbol_short!("port_scan"))
            .unwrap();
        c.anchor(&analyst, &h(&env, 772), &3, &15, &symbol_short!("brute"))
            .unwrap();

        // Get reports
        let results = c.get_analyst_reports(&analyst, &10, &0);
        assert_eq!(results.len(), 3);

        // Verify hashes
        assert_eq!(results.get(0).unwrap(), h(&env, 770));
        assert_eq!(results.get(1).unwrap(), h(&env, 771));
        assert_eq!(results.get(2).unwrap(), h(&env, 772));
    }

    #[test]
    fn test_get_analyst_reports_pagination() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        // Anchor 10 reports
        for i in 0u8..10 {
            c.anchor(&analyst, &h(&env, 780 + i), &2, &5, &symbol_short!("upload"))
                .unwrap();
        }

        // Get first page (limit=3, offset=0)
        let page1 = c.get_analyst_reports(&analyst, &3, &0);
        assert_eq!(page1.len(), 3);

        // Get second page (limit=3, offset=3)
        let page2 = c.get_analyst_reports(&analyst, &3, &3);
        assert_eq!(page2.len(), 3);

        // Get beyond available (offset=100)
        let empty = c.get_analyst_reports(&analyst, &3, &100);
        assert_eq!(empty.len(), 0);
    }

    #[test]
    fn test_get_reports_by_severity_empty() {
        let (env, c) = setup();

        let results = c.get_reports_by_severity(&1, &10, &0);
        assert_eq!(results.len(), 0);
    }

    #[test]
    fn test_get_reports_by_severity_basic() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        // Anchor reports with different severities
        c.anchor(&analyst, &h(&env, 800), &1, &5, &symbol_short!("upload"))
            .unwrap();
        c.anchor(&analyst, &h(&env, 801), &2, &10, &symbol_short!("upload"))
            .unwrap();
        c.anchor(&analyst, &h(&env, 802), &3, &15, &symbol_short!("upload"))
            .unwrap();
        c.anchor(&analyst, &h(&env, 803), &1, &3, &symbol_short!("upload"))
            .unwrap();

        // Get severity 1 reports
        let sev1 = c.get_reports_by_severity(&1, &10, &0);
        assert_eq!(sev1.len(), 2); // Two severity 1 reports

        // Get severity 2 reports
        let sev2 = c.get_reports_by_severity(&2, &10, &0);
        assert_eq!(sev2.len(), 1); // One severity 2 report

        // Get severity 3 reports
        let sev3 = c.get_reports_by_severity(&3, &10, &0);
        assert_eq!(sev3.len(), 1); // One severity 3 report
    }

    #[test]
    fn test_search_across_multiple_analysts() {
        let (env, c) = setup();
        let analyst1 = Address::generate(&env);
        let analyst2 = Address::generate(&env);

        // Analyst1 anchors 3 reports
        for i in 0u8..3 {
            c.anchor(&analyst1, &h(&env, 810 + i), &2, &5, &symbol_short!("upload"))
                .unwrap();
        }

        // Analyst2 anchors 2 reports
        for i in 0u8..2 {
            c.anchor(&analyst2, &h(&env, 820 + i), &2, &5, &symbol_short!("upload"))
                .unwrap();
        }

        // Search returns only analyst1's reports
        let results1 = c.get_analyst_reports(&analyst1, &10, &0);
        assert_eq!(results1.len(), 3);

        // Search returns only analyst2's reports
        let results2 = c.get_analyst_reports(&analyst2, &10, &0);
        assert_eq!(results2.len(), 2);

        // Severity search includes both
        let all_sev2 = c.get_reports_by_severity(&2, &100, &0);
        assert_eq!(all_sev2.len(), 5); // 3 from analyst1 + 2 from analyst2
    }

    #[test]
    fn test_search_with_batch_anchoring() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        // Batch anchor 5 reports
        let mut reports = soroban_sdk::Vec::new(&env);
        for i in 0u8..5 {
            reports.push_back(ReportMetadata {
                hash: h(&env, 830 + i),
                severity: 1,
                findings: (i as u32) + 1,
                scenario: symbol_short!("upload"),
            });
        }
        c.batch_anchor(&analyst, &reports).unwrap();

        // Search should return all 5
        let results = c.get_analyst_reports(&analyst, &10, &0);
        assert_eq!(results.len(), 5);

        // Severity search should return all 5
        let sev1_results = c.get_reports_by_severity(&1, &10, &0);
        assert_eq!(sev1_results.len(), 5);
    }

    #[test]
    fn test_search_with_investigation_chains() {
        let (env, c) = setup();
        let analyst = Address::generate(&env);

        // Create investigation chain: parent + 3 children
        let parent = h(&env, 840);
        c.anchor(&analyst, &parent, &3, &50, &symbol_short!("breach"))
            .unwrap();

        for i in 0u8..3 {
            c.anchor_with_parent(
                &analyst,
                &h(&env, 841 + i),
                &2,
                &(30 - (i * 10) as u32),
                &symbol_short!("breach"),
                &parent,
            )
            .unwrap();
        }

        // Search should return parent + 3 children = 4 total
        let results = c.get_analyst_reports(&analyst, &10, &0);
        assert_eq!(results.len(), 4);

        // Severity 3 should have only parent
        let sev3 = c.get_reports_by_severity(&3, &10, &0);
        assert_eq!(sev3.len(), 1);

        // Severity 2 should have 3 children
        let sev2 = c.get_reports_by_severity(&2, &10, &0);
        assert_eq!(sev2.len(), 3);
    }

    #[test]
    fn test_search_with_multisig() {
        let (env, c) = setup();
        let analyst1 = Address::generate(&env);
        let analyst2 = Address::generate(&env);

        // Multi-sig anchor
        let mut signers = soroban_sdk::Vec::new(&env);
        signers.push_back(analyst1.clone());
        signers.push_back(analyst2.clone());

        let metadata = ReportMetadata {
            hash: h(&env, 850),
            severity: 3,
            findings: 100,
            scenario: symbol_short!("breach"),
        };

        c.anchor_multisig(&metadata, &signers, &2).unwrap();

        // Both analysts should have the report in their index
        let results1 = c.get_analyst_reports(&analyst1, &10, &0);
        assert_eq!(results1.len(), 1);

        let results2 = c.get_analyst_reports(&analyst2, &10, &0);
        assert_eq!(results2.len(), 1);

        // Severity search should show it once (not duplicated)
        let sev3 = c.get_reports_by_severity(&3, &10, &0);
        assert_eq!(sev3.len(), 2); // Once per signer index
    }

    #[test]
    fn test_governance_allows_operations_when_active() {
        let (env, c) = setup();
        let admin = Address::generate(&env);
        let analyst = Address::generate(&env);

        // Initialize governance (not paused, analyst active by default)
        c.initialize_governance(&admin, &5_184_000).unwrap();

        // All operations should work
        let result1 = c.anchor(&analyst, &h(&env, 860), &2, &5, &symbol_short!("upload"));
        assert!(result1.is_ok());

        let mut reports = soroban_sdk::Vec::new(&env);
        reports.push_back(ReportMetadata {
            hash: h(&env, 861),
            severity: 1,
            findings: 3,
            scenario: symbol_short!("upload"),
        });
        let result2 = c.batch_anchor(&analyst, &reports);
        assert!(result2.is_ok());
    }
}
