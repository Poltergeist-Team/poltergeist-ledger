# Changelog

All notable changes to the Poltergeist Smart Contract are documented here.

## [0.2.0] - 2026-12-07

### 🚀 Major: Upgraded to soroban-sdk v30.0

**BREAKING CHANGE (Dependencies Only)**
- Upgraded from soroban-sdk v22.0 to v30.0 (Protocol 30, Bell)
- **No code changes required** - SDK v30 is backward compatible
- Resolves all edition2024 dependency conflicts permanently
- Enables Protocol 30 features and improvements

**Benefits:**
- ✅ No more CI dependency errors
- ✅ Modern SDK with latest features
- ✅ Better performance and bug fixes
- ✅ Future-proof dependency management
- ✅ Support for Protocol 30 (Bell)

**Migration:**
- Contracts built with this version require SDK v30
- Testnet: Ready to deploy
- Mainnet: Deploy after Protocol 30 upgrade

### 🛡️ Phase 1: Governance & Discovery

**Major release** adding admin controls, analyst management, and report search/discovery features.

#### Added

- **Governance Functions (Admin Controls)**
  - `initialize_governance()` — Set admin address and TTL settings
  - `pause()` — Emergency halt all anchor operations (admin-only)
  - `unpause()` — Resume operations after emergency pause (admin-only)
  - `get_governance()` — Query current admin and paused status (public)
  - Defense-in-depth: All 5 anchor functions now check pause state before execution

- **Analyst Management (Access Control)**
  - `deactivate_analyst()` — Revoke analyst permissions (admin-only)
  - `reactivate_analyst()` — Restore analyst permissions (admin-only)
  - `is_analyst_active()` — Check if analyst can anchor reports (public)
  - Multi-signature protection: `anchor_multisig()` now checks ALL co-signers for deactivation

- **Report Search & Discovery (Indexing)**
  - `get_analyst_reports()` — Paginated search by analyst (up to 100 results per page)
  - `get_reports_by_severity()` — Filter reports by severity level (1/2/3)
  - Automatic indexing: All 5 anchor functions now maintain search indices
  - MAX_SEARCH_RESULTS constant: 100 results per query

- **New Data Types**
  - `GovernanceState` struct: { admin: Address, paused: bool }
  - `AnalystStatus` enum: Active(0) | Deactivated(1)
  - `DataKey` variants: Governance, AnalystStatus, AnalystReportIndex, SeverityIndex

- **New Error Codes**
  - `ContractPaused` (Code 14) — Anchor operations blocked during emergency
  - `NotAuthorized` (Code 15) — Admin authorization required
  - `AnalystDeactivated` (Code 16) — Analyst permissions revoked

- **Integration Points**
  - Governance checks integrated into: `anchor()`, `batch_anchor()`, `anchor_with_parent()`, `anchor_multisig()`, `anchor_revision()`
  - Index updates integrated into all 5 anchor functions
  - Fail-fast validation: Pause check → Deactivation check → Business logic

#### Testing

- **25 new comprehensive tests** (99 total, up from 74)
  - **Governance Tests (5)**: initialization, pause/unpause, unauthorized access, state queries
  - **Deactivation Tests (8)**: single analyst, multi-sig (all co-signers), reactivation, batch operations
  - **Search Tests (11)**: pagination, analyst filtering, severity filtering, empty results, edge cases
  - **Integration Test (1)**: Full workflow (initialize → anchor → deactivate → verify blocked)

#### Documentation

- **API.md**: Added 8 governance functions with full signatures, parameters, examples
- **INTEGRATION.md**: Added governance error handling guide, 6 new integration patterns
- **README.md**: Updated feature tables (governance, search/discovery sections), use cases, error codes

#### Examples

- **emergency-pause.js**: Demonstrates pause/unpause workflow with 4 commands (workflow, pause, unpause, check)
- **analyst-management.js**: Demonstrates deactivate/reactivate with bulk operations (5 commands)
- **report-search.js**: Demonstrates search, filtering, pagination (5 commands: dashboard, analyst, severity, critical, compare)
- **examples/README.md**: Updated with 3 new examples, governance error codes

#### Technical Changes

- **Contract Growth**: ~900 → ~3,200 lines (+255%)
- **Function Count**: 8 → 19 functions (+137%)
- **Storage Keys**: 3 → 7 DataKey variants
- **Governance Integration**: All anchor operations now atomic (pause check + deactivation check + index update)

#### Security Improvements

- Admin-only operations enforce authorization via `admin.require_auth()`
- Deactivated analysts blocked from anchoring (checked in all functions)
- Multi-signature deactivation checks ALL co-signers (not just primary)
- Pause state blocks all anchoring (emergency circuit breaker)

#### Breaking Changes

None — 100% backward compatible with v0.1.0:
- All existing functions maintain original signatures
- New functions are additive (opt-in governance)
- No changes to ReportRecord structure
- Storage model extended (not replaced)

---

## [0.1.0] - 2026-12-04

### 🎉 Initial Release

**Poltergeist Contract** is a Stellar Soroban smart contract for on-chain report anchoring and analyst reputation tracking.

#### Added

- **Core Functions**
  - `anchor()` — Anchor a network forensics report hash on-chain (requires auth)
    - Accepts: analyst address, SHA-256 hash, severity level, findings count, scenario type
    - Returns: ReportRecord (immutable proof of analysis)
    - Storage: Persistent (1-year TTL)
  - `get_report()` — Retrieve a report record by hash (public read)
  - `get_analyst_count()` — Query how many reports an analyst has anchored (public read)

- **Features**
  - Immutable audit trails for investigation completion
  - Analyst reputation system (tracked by address → report count)
  - Severity encoding (1=Low, 2=Medium, 3=High)
  - Scenario tagging for context (upload, port_scan, brute_force, data_exfiltration, stellar_account, stellar_demo)
  - Error codes: AlreadyAnchored, InvalidSeverity, InvalidFindingsCount
  - Persistent storage with 1-year TTL (extendable)
  - Instance storage for analyst counts

- **Testing**
  - 12/12 tests passing
    - anchor_success: Basic anchoring workflow
    - duplicate_anchor_error: Prevents double-anchoring same hash
    - analyst_count_increments: Tracks analyst report count
    - analyst_count_zero_default: New analysts start at zero
    - various_scenarios: Tests all 6 scenario types
    - event_emitted: Verifies proper event emission
    - auth_required: Enforces authorization
    - ttl_extended: Confirms 1-year storage TTL

- **Build & Deployment**
  - Rust 2021 edition
  - soroban-sdk 22.0.0
  - Builds to 3,995 bytes WASM
  - Deployed to Stellar testnet
  - Contract ID: `CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R`

#### Technical Specifications

- **Language**: Rust 2021
- **Framework**: soroban-sdk 22.0.0
- **Target**: wasm32-unknown-unknown
- **Storage Model**
  - Persistent: Reports with key `hash` (1-year TTL)
  - Instance: Analyst counts with key `analyst_address` (1-year TTL)
- **Authorization**: ed25519 signature required for `anchor()`
- **Build Time**: ~15 seconds
- **Contract Size**: 3,995 bytes WASM

#### Known Limitations

- **Report Content Not Stored**: Only SHA-256 hash + metadata (gas efficiency)
- **Testnet Only**: Currently deployed to Stellar testnet; mainnet deployment pending
- **No Auth Delegation**: Each anchor requires direct authorization from analyst address
- **TTL Management**: Storage entries expire after 1 year (requires re-anchoring for persistent records)

#### Breaking Changes

None — this is the initial release.

---

## Planned for Future Releases

- **Phase 2 (v0.3.0)**
  - Mainnet deployment
  - Analyst reputation scoring (weighted by severity of anchored reports)
  - Admin transfer/rotation functions
  - Governance event emission

- **Phase 3 (v0.4.0)**
  - Report versioning (track updates to investigations)
  - Integration with Stellar trustlines for analyst verification
  - Cross-contract report verification

- **Phase 4 (v0.5.0)**
  - Cross-chain bridging support
  - Oracle integration for external data feeds
  - Governance token for community rule voting

- **Phase 5 (v1.0.0)**
  - Production security audit by third-party firm
  - SLA guarantees for uptime & storage
  - Commercial incentive structure

---

## References

- **GitHub**: https://github.com/Poltergeist-Team/poltergeist-contract
- **Explorer (Testnet)**: https://stellar.expert/explorer/testnet/contract/CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R
- **Stellar Docs**: https://developers.stellar.org/
- **Soroban Docs**: https://soroban.stellar.org/
- **Frontend Repo**: https://github.com/Poltergeist-Team/poltergeist

---

## Contributing

See [CONTRIBUTING.md](./CONTRIBUTING.md) for how to report issues, request features, and submit pull requests.

## Security

Found a security issue? See [SECURITY.md](./SECURITY.md) for responsible disclosure.

## License

Apache 2.0 — See [LICENSE](./LICENSE) file.
