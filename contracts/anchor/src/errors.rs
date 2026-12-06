use soroban_sdk::contracterror;

/// Errors returned by the Poltergeist Ledger contract
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum AnchorError {
    /// Report with this hash already anchored; prevent duplicates (error code 1)
    AlreadyAnchored = 1,
    /// Severity must be 1 (low), 2 (medium), or 3 (high) (error code 2)
    InvalidSeverity = 2,
    /// Findings count must be greater than 0 (error code 3)
    InvalidFindingsCount = 3,
    /// Findings count exceeds maximum allowed (1,000,000) (error code 4)
    FindingsCountTooHigh = 4,
    /// Batch size exceeds maximum allowed (50) (error code 5)
    BatchSizeTooLarge = 5,
    /// Batch is empty (error code 6)
    BatchEmpty = 6,
    /// Parent report hash does not exist on-chain (error code 7)
    ParentNotFound = 7,
    /// Multi-signature requires 2+ signers (error code 8)
    InsufficientSigners = 8,
    /// Multi-signature threshold is invalid (must be <= signers count) (error code 9)
    InvalidThreshold = 9,
    /// Multi-signature threshold not met (error code 10)
    ThresholdNotMet = 10,
    /// Duplicate signer in multi-signature (error code 11)
    DuplicateSigner = 11,
    /// Original report for revision does not exist (error code 12)
    OriginalNotFound = 12,
    /// Report already has a revision (error code 13)
    RevisionAlreadyExists = 13,
    /// Contract is paused; anchoring disabled (error code 14)
    ContractPaused = 14,
    /// Not authorized to perform this operation (error code 15)
    NotAuthorized = 15,
    /// Analyst is deactivated; cannot anchor reports (error code 16)
    AnalystDeactivated = 16,
}
