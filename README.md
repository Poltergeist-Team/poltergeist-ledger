# POLTERGEIST LEDGER

[![License](https://img.shields.io/badge/License-Apache%202.0-blue.svg)](LICENSE)
[![Stellar](https://img.shields.io/badge/Stellar-Network-7D00FF)](https://stellar.org)
[![CI](https://github.com/Poltergeist-Team/poltergeist-ledger/actions/workflows/ci.yml/badge.svg)](https://github.com/Poltergeist-Team/poltergeist-ledger/actions/workflows/ci.yml)

> Anchor investigation reports on the Stellar blockchain. Prove when an analyst completed a forensic investigation. Immutable, verifiable, low-cost.

[![POLTERGEIST](./public/images/poltergeist-logo.png)](./public/images/poltergeist-logo.png)

---

## The Problem

Security analysts, forensic teams, and compliance officers need cryptographic proof that an investigation was completed at a specific time. Email timestamps can be forged. Spreadsheets go missing. Insurance claims get disputed over dates.

Poltergeist Ledger fixes this: anchor a SHA-256 hash of your report on Stellar. The blockchain records who, when, and severity—permanently.

## How It Works

1. **Analyst** completes investigation in Poltergeist app
2. **App** calculates SHA-256 hash of report (stays off-chain)
3. **Contract** anchors hash + metadata on Stellar
4. **Blockchain** records: analyst address, timestamp, severity, findings count
5. **Proof** lives forever on Stellar ledger

No intermediary. No signature verification. No trust required.

## Features

### 🛡️ **Governance & Access Control**

Admin controls for production deployments:
- **Emergency Pause/Unpause**: Halt all anchor operations during security incidents or maintenance
- **Analyst Deactivation**: Revoke permissions from compromised or inactive analyst accounts
- **Role-Based Access**: Admin-only operations for governance, public read access for reports

### 🔍 **Report Search & Discovery**

Efficient on-chain indexing for fast report lookups:
- **Analyst Search**: Get paginated list of all reports by specific analyst (up to 100 per page)
- **Severity Filter**: Find reports by severity level (Low/Medium/High)
- **Active Status Check**: Verify if analyst is currently authorized to anchor reports

### 🚀 **Batch Operations**

Anchor up to 50 reports in a single transaction, reducing fees by 10-20x for bulk audits.

### 🔗 **Investigation Chains**

Link follow-up reports to parent investigations, creating complete audit trails:

```
Initial breach (high severity) → Follow-up (medium) → Final verification (low)
```

### 👥 **Multi-Signature Support**

Peer-reviewed investigations with 2-10 co-signers for high-risk analysis validation.

### 📝 **Report Revisions**

Link corrected/updated reports to originals while maintaining full version history.

### 📊 **Reputation & Analytics**

- Track analyst report counts
- Analyze severity distributions
- Calculate reputation scores
- Build transparent leaderboards

### ⏱️ **TTL Management**

1-year report storage with community-driven TTL extension for critical findings.

## Use Cases

- **Compliance audits**: Timestamped evidence of investigation completion
- **Insurance claims**: Cryptographic proof of incident response timeline
- **Platform moderation**: Deactivate analysts who violate policies; pause during security reviews
- **Enterprise deployments**: Admin controls for production incident response workflows
- **Analyst reputation**: Build on-chain portfolio of verified investigations
- **Dispute resolution**: Blockchain timestamp ends "when did you actually start?" arguments
- **SOC reports**: Anchored findings for incident response playbooks
- **Report discovery**: Search historical investigations by analyst or severity level

## Stack

- **Rust**: 2021 edition
- **soroban-sdk**: 22.0.0
- **Target**: wasm32-unknown-unknown
- **Stellar**: Protocol 23+ (parallel execution ready)

## Contract Interface

### Core Anchor Functions

| Function               | Purpose                                        | Auth            |
| ---------------------- | ---------------------------------------------- | --------------- |
| `anchor()`             | Record single report hash on-chain             | ✅ Requires     |
| `batch_anchor()`       | Record up to 50 reports in one transaction     | ✅ Requires     |
| `anchor_with_parent()` | Record report linked to parent investigation   | ✅ Requires     |
| `anchor_multisig()`    | Record report with 2+ co-signers (peer review) | ✅ Requires All |
| `anchor_revision()`    | Link corrected/updated report to original      | ✅ Requires     |

### Governance Functions (Phase 1)

| Function                   | Purpose                                 | Auth           |
| -------------------------- | --------------------------------------- | -------------- |
| `initialize_governance()`  | Set admin and TTL settings              | ✅ Admin       |
| `pause()`                  | Emergency halt (stop all anchors)       | ✅ Admin       |
| `unpause()`                | Resume operations after pause           | ✅ Admin       |
| `get_governance()`         | Query admin and paused status           | ❌ Public      |
| `deactivate_analyst()`     | Revoke analyst permissions              | ✅ Admin       |
| `reactivate_analyst()`     | Restore analyst permissions             | ✅ Admin       |
| `is_analyst_active()`      | Check if analyst can anchor reports     | ❌ Public      |

### Search & Discovery Functions (Phase 1)

| Function                   | Purpose                                 | Auth           |
| -------------------------- | --------------------------------------- | -------------- |
| `get_analyst_reports()`    | Get paginated reports by analyst        | ❌ Public      |
| `get_reports_by_severity()`| Filter reports by severity (1/2/3)      | ❌ Public      |

### Query Functions

| Function                   | Purpose                             | Auth      |
| -------------------------- | ----------------------------------- | --------- |
| `get_report()`             | Retrieve report record by hash      | ❌ Public |
| `get_analyst_count()`      | Get total reports by analyst        | ❌ Public |
| `get_analyst_reputation()` | Get analyst reputation score        | ❌ Public |
| `get_analyst_severity()`   | Get analyst severity distribution   | ❌ Public |
| `refresh_report_ttl()`     | Extend report TTL before expiration | ❌ Public |

### Severity Levels

- `1` = Low
- `2` = Medium
- `3` = High

### Investigation Scenarios

`upload` | `port_scan` | `brute_force` | `data_exfiltration` | `stellar_account` | `stellar_demo`

## Deployed Contracts

| Network     | Contract ID                                                | Status  | Explorer                                                                                                                   |
| ----------- | ---------------------------------------------------------- | ------- | -------------------------------------------------------------------------------------------------------------------------- |
| **Testnet** | `CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R` | ✅ Live | [StellarExpert](https://stellar.expert/explorer/testnet/contract/CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R) |
| **Mainnet** | Pending audit                                              | —       | —                                                                                                                          |

## Quick Start

### Prerequisites

- Rust toolchain + `wasm32-unknown-unknown` target
- stellar-cli (`cargo install stellar-cli`)
- Stellar testnet account with XLM (use [Friendbot](https://developers.stellar.org/docs/build/guides/get-credentials#friendbot))

### Build

```bash
stellar contract build
# Output: target/wasm32-unknown-unknown/release/poltergeist_anchor_contract.wasm
```

### Test

```bash
cargo test
# Expected: 50+ tests passing (comprehensive test suite)
```

### Deploy to Testnet

```bash
# Step 1: Create deployer key (first time only)
stellar keys generate poltergeist --network testnet

# Step 2: Get testnet XLM
# Visit https://laboratory.stellar.org/#account-creator with your public key

# Step 3: Deploy contract
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/poltergeist_anchor_contract.wasm \
  --source poltergeist \
  --network testnet
# Output: Contract ID like CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R
```

### Connect to Frontend

```bash
# In poltergeist-core or poltergeist-app repo:
export VITE_POLTERGEIST_CONTRACT_ID=CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R
```

## Storage Design

### Persistent Storage (User-Paid TTL)

- **Key**: `Report(hash)` — indexed by SHA-256 hash
- **Value**: `ReportRecord` with analyst, timestamp, severity, findings count
- **TTL**: ~1 year (5,184,000 ledgers at 6-sec blocks)
- **Cost**: Analyst pays for report storage at anchor time

### Instance Storage (Contract-Paid TTL)

- **Key**: `AnalystCount(address)` — analyst reputation
- **Value**: `u32` count of anchored reports
- **TTL**: ~1 year (extends on every anchor)

## Error Handling

| Error                  | Code | Meaning                                         |
| ---------------------- | ---- | ----------------------------------------------- |
| `AlreadyAnchored`      | 1    | Report hash already exists (prevent duplicates) |
| `InvalidSeverity`      | 2    | Severity must be 1, 2, or 3                     |
| `InvalidFindingsCount` | 3    | Findings must be > 0                            |
| `ContractPaused`       | 14   | Contract paused by admin (emergency halt)       |
| `NotAuthorized`        | 15   | Admin authorization required                    |
| `AnalystDeactivated`   | 16   | Analyst has been deactivated by admin           |

## Events

**`anchor` Event** (emitted on successful anchor)

- **Topics**: `("anchor", analyst_address)`
- **Data**: Full `ReportRecord` struct
- **Use**: Off-chain indexers consume events to build analytics, leaderboards, alerting

## Project Structure

```
poltergeist-ledger/
  contracts/
    anchor/
      src/
        lib.rs         # Contract implementation + 50+ tests
        types.rs       # Data structures & constants
        events.rs      # Event emission helpers
        errors.rs      # Error definitions
      Cargo.toml
  Cargo.toml           # Workspace root
  README.md
  CONTRIBUTING.md
  SECURITY.md
  LICENSE
```

## Development

### Run Tests

```bash
cargo test                      # Run all 50+ tests
cargo test -- --nocapture       # With output
cargo test test_anchor_success  # Specific test
```

### Lint

```bash
cargo clippy --all-targets
```

### Format

```bash
cargo fmt --check
```

## Related Repos

| Repo                                                                         | Purpose                          |
| ---------------------------------------------------------------------------- | -------------------------------- |
| [poltergeist](https://github.com/Poltergeist-Team/poltergeist)               | React frontend + backend indexer |
| [poltergeist-kit](https://github.com/Poltergeist-Team/poltergeist-kit)       | TypeScript/JavaScript SDK        |
| [poltergeist-astral](https://github.com/Poltergeist-Team/poltergeist-astral) | Indexer + analytics API          |

## Documentation

- **[Architecture Decisions](docs/ARCHITECTURE.md)** — Storage patterns, TTL strategy, event design
- **[API Reference](docs/API.md)** — Full function signatures with examples
- **[Deployment Guide](docs/DEPLOYMENT.md)** — Testnet and mainnet instructions
- **[Integration Guide](docs/INTEGRATION.md)** — SDK usage patterns, RPC call examples

## Security

⚠️ **Testnet-Only Release** — This contract is unaudited and deployed on Stellar testnet only.

- **Audit Status**: Pending security review
- **Responsible Disclosure**: See [SECURITY.md](SECURITY.md)
- **Mainnet Readiness**: Post-audit only

## Why Contribute?

This repo participates in **[Drips Network Stellar Wave](https://www.drips.network/wave/stellar)** — contributors earn rewards for merged PRs!

### Open Contribution Opportunities

#### 🐛 **Good First Issues**

- Add input validation tests for edge cases
- Improve error messages for better DX
- Add more scenario types (DDoS, phishing, etc.)
- Document gas optimization strategies

#### 🔧 **Medium Complexity**

- Implement report search/filter functions
- Add event filtering by severity/scenario
- Build CLI tool for batch operations
- Create TypeScript SDK integration examples

#### 🚀 **Advanced Features**

- Cross-contract report verification
- Reputation-weighted analyst rankings
- Investigation timeline visualization queries
- Zero-knowledge proof integration for private reports

#### 📚 **Documentation**

- Write integration guides for different languages (Python, Go, JavaScript)
- Create tutorial: "Anchor Your First Report"
- Document best practices for investigation chains
- Add diagrams for storage architecture

#### 🧪 **Testing & Security**

- Fuzz testing for all public functions
- Security audit preparation
- Gas optimization benchmarks
- Load testing for batch operations

**All contributions matter** — documentation, tests, code reviews, and feature development all qualify for Drips rewards.

## Contributing

We welcome contributions from the Stellar and Drips community.

**This repo participates in [Drips Network Stellar Wave](https://www.drips.network/wave/stellar)** — contributors can earn rewards for merged PRs.

### Code of Conduct

This project follows the [Contributor Covenant Code of Conduct](CODE_OF_CONDUCT.md). By participating, you agree to uphold this code.

### How to Contribute

1. Read [CONTRIBUTING.md](CONTRIBUTING.md) for workflow
2. Check [open issues](https://github.com/Poltergeist-Team/poltergeist-ledger/issues)
3. Work on an issue, push commits, open a PR
4. Apply to Drips Wave for contributor rewards

### Contribution Areas

- Rust/Soroban developers (new features, optimizations)
- Security researchers (audit prep, hardening)
- Technical writers (docs, examples)
- Integration builders (SDK improvements)

## Maintainers

| Maintainer                               | Role           | Telegram |
| ---------------------------------------- | -------------- | -------- |
| [@k-deejah](https://github.com/k-deejah) | Lead Developer | @kdeejah |

## License

Apache-2.0 — See [LICENSE](LICENSE) for details.

## Community & Resources

- 📖 **[Getting Started Guide](GETTING_STARTED.md)** — Quick start for contributors
- 📋 **[Code of Conduct](CODE_OF_CONDUCT.md)** — Community standards
- 🔒 **[Security Policy](SECURITY.md)** — Responsible disclosure
- 📂 **[Project Structure](PROJECT_STRUCTURE.md)** — Repository organization
- 💬 **[GitHub Discussions](https://github.com/Poltergeist-Team/poltergeist-ledger/discussions)** — Ask questions
- 🐛 **[Report Issues](https://github.com/Poltergeist-Team/poltergeist-ledger/issues)** — Bug reports & feature requests

## Contributors

[![Contributors](https://contrib.rocks/image?repo=Poltergeist-Team/poltergeist-ledger)](https://github.com/Poltergeist-Team/poltergeist-ledger/graphs/contributors)

Made with [contrib.rocks](https://contrib.rocks).

---

**Status**: v0.1.0 — Testnet deployment live. Ready for Drips Wave program.
