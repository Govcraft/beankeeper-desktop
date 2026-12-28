# Changelog

## [Unreleased]

- Tell your agent how to prepare tax records, payroll and loan payments, and how to match a statement that closes on any day of the month.
- Start the 1099 page at the IRS minimum for the year, $600 through 2025 and $2,000 from 2026, as `bk report 1099` does.
- List the payments the 1099 page does not count, with the reason and total for each, so you can spot a missing vendor.
- Name each imported row that was skipped because a transaction with the same date, description and amount is already in the books, so a second identical purchase is no longer lost behind a count. After you confirm it, your agent imports it with `import_skipped`, and `bk import` accepts `--import-skipped KEY`. Overlapping files still never record a purchase twice.

## [1.5.0] - 2026-12-26

- Adopt Beankeeper Core 0.47.0. The ledger schema advances to 61.
- Import CSV statements that include $0.00 rows, such as RSU deposits, staking rewards and wallet transfers, without stopping the rest of the file.
- Settle an investment buy or sell against cash already imported from a brokerage statement, so that cash is not posted twice, and record RSU vests and staking rewards at fair market value without moving cash.
- Reverse the latest investment trade for a security and account, restoring the lots it sold, and keep `bk verify` passing afterward.
- Keep the statement description as the payee on CSV and OFX imports, so the 1099 report is no longer empty after a statement import, and prepare the contractor-tax worksheet, preview and export for tax year 2026 with the IRS $2,000 Form 1099-NEC threshold.
- Refresh the issuer-signed revocation snapshot.

## [1.4.0] - 2026-12-04

- Adopt Beankeeper Core 0.46.0. The ledger schema advances to 60.
- Let your agent close a period and tell you in plain words what changed when you reopen and close it again, with a link to the matching register. `bk verify` now checks the balances saved at each close, and closes made before this release still verify.
- Refuse a period close dated after today.
- Refuse a posting retry that reuses a reference with a different journal, with the named error `REFERENCE_CONFLICT`, instead of reporting it as skipped.
- Let your agent look up a transaction by its reference, post both sides of an intercompany transaction in one step, chart spending and refunds for a single expense account, and scope categorization rules to a source bank or card account and a description pattern.
- Show unresolved suspense and uncategorized entries in financial summaries, and show which posting lines match a filtered transaction list.
- Let your agent recategorize the live destination of an earlier correction, with its own receipt.
- Refresh the issuer-signed revocation snapshot.

## [1.3.1] - 2026-11-30

- Stop agent tool descriptions from pointing to approval, funding and setup tools the agent's connection does not list, such as `txn_approve`, `document_approve` and `payroll_fund`.
- Say what the contractor tax preview, VAT report, financial summary, audit receipts, project creation and inform preference tools return, and when to use each instead of its neighbors.
- Adopt Beankeeper Core 0.45.1. The ledger schema stays at 58.
- Refresh the issuer-signed revocation snapshot.

## [1.3.0] - 2026-11-30

- Describe every input of every agent tool, including where each ID, revision or token comes from and its default, and say when to use each tool instead of its neighbors and how to correct what it records.
- Record where an installation came from with `bk setup --source`, `bk service install --source`, or the `source` argument of the `setup` and `service_install` tools, and send that channel with the trial request.
- Keep CI and test runs off the production license service: they use staging, and Desktop refuses production trials on GitHub Actions unless production is selected explicitly.
- Adopt Beankeeper Core 0.45.0. The ledger schema stays at 58.
- Refresh the issuer-signed revocation snapshot.

## [1.2.0] - 2026-11-28

- Make the Claude plugin guide-only so it can be listed in Claude's plugin directory, and teach the guide to send Cowork owners to the Claude app download instead of installing from a sandboxed task.
- Let your agent correct many postings in one step, with a preview you confirm first and one receipt that undoes the whole batch.
- Let your agent write categorization rules that match direction, amount and customer or vendor, link the party and assign a project as they categorize, and apply rules to lines already posted.
- Age receivables and payables by the invoice each payment covers. Aging applies invoice and bill allocations and payment links first, reports how each payment was matched, and explains any link it could not apply.
- Show the links behind each payment in the settlement reconciliation view, with the transaction each one resolved to.
- Guide your agent to ask which invoice a payment covers and to record that link as it posts.
- Date demo books around today and fill them with typed invoices, bills and applied payments, so reports and aging show current activity.
- Say how many moves were reversed, and which rule-made links stay, when you undo a batch correction in the browser.
- Adopt Beankeeper Core 0.44.0 and back up existing books before migrating their ledger schema from 55 to 58.
- Refresh the issuer-signed revocation snapshot.

## [1.1.0] - 2026-11-28

- Let your agent create and link customers, vendors, and projects and allocate posted activity for project profitability.
- Show corrections and proposed bookkeeping changes in the browser review queue.
- Guide agents to check setup, permissions, and version when an expected tool is missing.
- Update the extension-managed background service when Claude loads a newer extension.
- Review proposed account renames and invoice or bill changes in the same browser queue as transaction and bookkeeping proposals.
- Let the agent clear entries, finish monthly statements, maintain customer and vendor records, and update project budgets and cash classifications.
- Refresh authorized bank feeds from the agent connection and store provider credentials in the Desktop credential store.
- Record Stripe evidence read by the agent, track its source, and reconcile it against the bank deposit.
- Adopt Beankeeper Core 0.43.0 and back up existing books before migrating their ledger schema.
- Refresh the issuer-signed revocation snapshot.
- Name the Desktop licensor as DIAM General Services LLC, doing business as Beankeeper.

## [1.0.4] - 2026-11-27

- Adopt Beankeeper core 0.41.0, including cross-company statements before eliminations and atomic MCP journal imports with previews and retry references.
- Update the bundled agent guide for both workflows and publish the generated Claude marketplace tree as a packaging artifact.
- Fix automatic core release discovery and pin both core crates to beankeeper-cli-v0.41.0.
- Back up existing books before automatically migrating ledger schema 39 to 51.
- Refresh the issuer-signed revocation snapshot.
- Advertise ledger and Desktop tools before extension setup so cached clients can use them immediately afterward, with recoverable NOT_SET_UP errors.
- Point the README at the current install pages and correct public license and contribution facts.
- Keep Linux service installation working with spaces or quotes in log folders by falling back to the system journal and reporting the destination through CLI/MCP.
- Align the linked Claude setup guide with current installation steps and remove a private issuer link from the public license reference.
- Launch Claude directly for Linux extension installation and ship a Claude Code/local Cowork plugin with prepared marketplace content.
- Keep demo books free of trial setup and owner provisioning, and clarify when the real-books trial starts.
- Give sandboxed agents read-only folder plans and resumable write-denied errors through CLI/MCP, prefer the Linux session bus, and repair systemd log redirects.
- Fetch and verify a temporary cosign automatically when signed installation needs it.
- Explain locked or missing keyrings in plain words, expose safe agent diagnostics, and verify Linux extension bundle architecture.
- Keep trial notices specific to their books so a second set cannot show a bound-elsewhere warning on the licensed books.

## [1.0.3] - 2026-11-26

- Use plainer wording in return messages, license-update docs, and the shipped skill.
- Start an email-free 30-day trial automatically through setup, CLI and MCP, report expiry and days left, and preserve access to books after expiry.
- Remove local licenses through CLI and MCP without a refund or changes to books, and show revoked licenses in status.
- Expose cached Desktop update status through CLI and MCP with release notes and nonblocking agent guidance.
- Refresh the embedded issuer-signed revocation snapshot.

## [1.0.2] - 2026-11-26

- Report stale Claude extensions through CLI and MCP and open signed upgrades with in-process verification, trust-rotation recovery, and restart guidance.
- Report absent and already-returned licenses with receipt evidence through CLI and MCP, and give CLI-specific return retry guidance.
- Show the canonical two-bean Beankeeper mark in the Claude Desktop extension with a crisp 512×512 icon.
- Fail stable release preflight before packaging when the issuer-signed revocation snapshot is missing or invalid, and refresh the embedded snapshot.

## [1.0.1] - 2026-11-26

- Embed the license issuer's signed revocation snapshot so official stable builds package; 1.0.0 was tagged but never published, so 1.0.1 is the first stable release.

## [1.0.0] - 2026-11-26

- Release Beankeeper Desktop 1.0, the first stable release: a $79 one-time license per computer covers all 1.x releases, with a 60-day in-app return.

## [0.1.0-rc.33] - 2026-11-26

- Guide conversation charts to distinguish debt from cash and use neutral or warning colors for negative net worth.
- Request a license return and automatic refund through CLI or MCP with one confirmation, a receipt, and untouched books.
- Count cash by each account's saved cash class instead of its name, and name which account needs which month's statement checked (Beankeeper core update).

## [0.1.0-rc.32] - 2026-11-25

- Check and activate Desktop licenses in chat using a signed license, saved file, or claim code.

## [0.1.0-rc.31] - 2026-11-25

- Verify Beankeeper in the current local Codex chat before asking for a restart, and report when a Codex connection is turned off.
- Activate Desktop offline by pasting a PASETO license token or supplying the downloaded license file.
- Require an active license for ordinary writes per ledger in official stable Desktop releases from 1.0, with reads, exports, and audited undo available through the CLI and MCP.
- Verify schema 2 Desktop licenses offline and authorize signed self-updates by the major version covered by any active license.
- Use verified local backups to open older books for CLI and MCP, and report schema mismatches with a named error and version details.
- Publish the approved Beankeeper Desktop 1.0 license and align the licensing documentation.
- Resume interrupted standalone Desktop MCP streams and prepare named-ledger backups from Beankeeper's validated CLI bindings.
- Automatically back up local books and attachments before Desktop and CLI migrations or upgrades, protect the newest migration or upgrade backup, and list, restore, or undo backups through Desktop MCP and the CLI.

## [0.1.0-rc.30] - 2026-11-25

- Register and diagnose Beankeeper for local Codex in the ChatGPT desktop app with `bk agents connect chatgpt-codex` and `bk agents doctor chatgpt-codex`.
- Open the latest signed Claude Desktop extension or get its verified local path with `bk agents extension` or the `agents_extension` MCP tool.
- Import CSV, OFX, and QFX attachments over local MCP, track larger imports as Tasks, and get the same audited receipt and counts with `bk import`.
- Deliver Beankeeper's setup, correction, and reporting guide through Skills over MCP in the Claude extension and the `beankeeper` stdio connection. Managed stdio keeps practice calls on the demo books until the demo is removed.
- Install Desktop from beankeeper.app by default, with an optional download mirror and required Sigstore and SHA-256 verification.
- Set up encrypted local books or start practice books from the installed Claude extension, with one Mac download for Apple Silicon and Intel.
- Use plain language, exact amounts, receipts, and suggested next questions in Beankeeper chat, with a clearer Claude extension description.
- Build Desktop against current Beankeeper main, preserving named setup and audit errors and exposing structured statement discrepancy details through the upstream CLI and MCP tools.
- The transaction register hides reversed and cancelled pairs by default, with a checkbox and shareable links to include both entries.
- Discover signed Desktop releases on Linux and macOS without `jq`, and opt in to GitHub provenance verification when `cosign` is unavailable for a regular install.
- Tailor encrypted fictional demo books to a short chat interview with `demo_start` or `bk demo start --profile`.
- Open and pair the default browser on demand with `bk open` or the local `service_open` MCP tool. Desktop restores the requested view after pairing.
- Agents can correct posted categories in chat with `txn_recategorize` or `bk txn recategorize`, then undo the audited move by receipt.

## [0.1.0-rc.29] - 2026-11-24

- Desktop now uses Beankeeper where the bookkeeper agent can undo its own changes by receipt with `audit_undo` and reverse postings with `txn_reverse` in chat (Govcraft/beankeeper#287); propose-only agents get pending corrections for sign-off.
- Guide agents to correct their own work in chat with audited undo or reversal, report pending sign-off, and offer Desktop links for viewing.

## [0.1.0-rc.28] - 2026-11-24

- Teach agents to rename accounts with the rename tool, never create-and-transfer, and to settle typed card holds with `txn_settle_hold`.
- Desktop now uses Beankeeper with audited account renames: `account_rename` changes only the display name and returns a one-step undo receipt. Imports can settle a matching pending hold, and the Changes page names a restored account label.

## [0.1.0-rc.27] - 2026-11-24

- Teach agents to tag entries, record and settle pending card holds, and recover from tool errors in chat.
- Desktop now uses Beankeeper with typed transaction annotations: `txn_meta_set` accepts `{"status":"pending"}`, errors explain how to retry, and annotation edits can be undone.
- Desktop now uses Beankeeper with typed pending card holds: record a hold with `status: pending` on `txn_post`, then settle it atomically when the charge posts, so it isn't counted twice. The Changes page reports any undo kind.

## [0.1.0-rc.26] - 2026-11-23

- If a setup or posting tool fails, the agent reports the error and retries; it never asks the owner to add accounts or enter data in a Beankeeper app screen. Desktop now uses Beankeeper with inlined MCP schemas and propose-only setup.

## [0.1.0-rc.25] - 2026-11-23

- Set up books and accounts, post opening balances, and import statements in the existing agent chat, with an audited Undo link after each change.

## [0.1.0-rc.24] - 2026-11-23

- Collect changes under Unreleased and validate release versions, changelog sections, and tags when cutting a release.
- Try encrypted fictional books in the existing managed MCP session and discard them in chat or with `bk demo remove`. The CLI also supports `bk demo start`.
- The Desktop skill interviews owners in chat, saves categorization rules, tax and fee policies, and update preferences through ledger tools, and flags low-confidence categorizations in the next update.
- Explain which Beankeeper connection to use when Claude Desktop also shows Claude Code's managed connections.

## [0.1.0-rc.23] - 2026-11-23

### Added

- Report grouped audit receipts through `bk audit since` and `changes_since`.
  Agents can mark each delivered page seen for the local owner.
- Open a receipt in a paired browser and undo supported changes in one step.
  The ledger records a reversal or account archive and preserves the history.

## [0.1.0-rc.22] - 2026-11-23

### Fixed

- Claude Desktop and local MCP clients explain verified posting access. Owners
  can request an access change in chat or keep their read-only choice.

## [0.1.0-rc.21] - 2026-11-22

### Fixed

- Upgrade the original managed read-only default to direct bookkeeper access
  and preserve recorded owner choices.
- Change managed access from chat or the CLI and refresh the MCP tool list
  after a credential rotation.
- Read financial summaries on enforced books from a paired browser session,
  with owner access recorded in the Desktop service log.

## [0.1.0-rc.20] - 2026-11-22

### Changed

- Desktop setup status uses upstream ledger counts and keeps the suggested next
  step and verified agent access. Book profiles and account details are
  available through the per-book setup command and tool.
- Service lifecycle tools and commands use the same typed operations.
  `service_install` accepts `file_store` and `no_agents`, and lifecycle failures
  report named errors.

## [0.1.0-rc.19] - 2026-11-22

### Changed

- Fresh managed installs and standalone setup with `--preset bookkeeper` issue
  direct-posting credentials without spend caps. Standalone setup removes
  `--max-post` and `--daily-limit`.
- Setup and service status derive their plain-language guidance from the
  verified preset and signed write mode.
- Document optional sign-off and owner undo through audited reversal.

## [0.1.0-rc.18] - 2026-11-22

### Fixed

- Recognize Claude Code registrations that explicitly declare stdio or an empty
  environment. Install the managed skill and name custom fields in registration
  conflicts.

## [0.1.0-rc.17] - 2026-11-22

### Fixed

- Resolve CLI detail links against the live Desktop instance serving the
  requested books, including managed services on fallback ports.
- Remember the fallback port for future service starts and report a competing
  Desktop listener in service status and agent doctor.
- Serve the original bound socket so Windows can verify the managed listener
  during installation and startup.

## [0.1.0-rc.16] - 2026-11-22

### Changed

- Track Beankeeper main and use its typed company scopes and audited grants.
- Issue browser approval credentials using the private owner credential on
  enforced ledgers.

## [0.1.0-rc.15] - 2026-11-22

### Fixed

- Use the same validated session environment for every Linux systemd user
  command, preserving the launcher's explicit settings. Cover service status
  from Claude Desktop's minimal environment in native Linux CI.

## [0.1.0-rc.14] - 2026-11-22

### Fixed

- Advertise `ui_get_link` as a read-only tool on the managed ledger MCP
  connection and build its URL from the same typed view as `bk ui link`.

## [0.1.0-rc.13] - 2026-11-22

### Fixed

- Discover the Linux owner's session bus for lifecycle commands. Let managed
  bridges use a verified running endpoint without the login environment and
  report distinct session, endpoint and authentication failures.

## [0.1.0-rc.11] - 2026-11-21

### Added

- Per-user background hosting through `bk service install`, `uninstall`, `start`,
  `stop` and `status --json`, using systemd user units, macOS LaunchAgents and
  Windows logon tasks, with crash recovery and persistent stop controls.
- Local stdio lifecycle MCP tools, authenticated runtime endpoint discovery for
  the ledger bridge, IPv4 loopback port fallback and OS-standard data/log paths.
- Installer integration with opt-out, private file fallback when a new service
  ledger cannot use the native secret store, and private owner recovery material.
- Native lifecycle CI for Linux, macOS and Windows, including crash restart,
  binary replacement, book preservation and uninstall.

## [0.1.0-rc.10] - 2026-11-21

### Added

- Optional credential-free view links through the read-only `ui_get_link` MCP
  tool and `bk ui link`, using the same validation as agent navigation.
- Settings in the stable view catalog, exact register tax-category/payee filters,
  and explicit comparison periods in register and period-report links.
- Restore an unpaired browser's requested view after human pairing confirmation,
  with bounded destination storage and a same-origin continuation for paired
  browsers arriving from external links.

## [0.1.0-rc.9] - 2026-11-21

### Fixed

- Keep browser pairing links usable across duplicate or speculative GET/HEAD
  requests. Pairing now requires selecting **Pair this browser** to submit a
  same-origin POST. Only that POST consumes the five-minute, single-use token
  and issues a browser session cookie.

## [0.1.0-rc.8] - 2026-11-21

### Fixed

- Refresh update results after the running Desktop version changes, including
  caches from older releases without a recorded version. Settings ignores stale
  results without contacting the feed. Daily retry limits still apply within
  each version, including failed checks.

## [0.1.0-rc.7] - 2026-11-21

### Fixed

- Distinguish browser channel readiness from agent association in the live
  navigation notice, including association changes in already-open tabs.
- Return explicit `NO_CONNECTED_TAB` errors with recovery links when navigation
  or highlights have no matching live associated tab. Status queries and missing
  highlight targets in connected tabs retain their existing behavior.

## [0.1.0-rc.6] - 2026-11-20

### Fixed

- Show resolved income statement dates in the form and reporting-period summary.
  Empty ranges explain that no revenue or expense activity matches the selected
  dates and currency, with a link to company transactions across all dates.
  Offsetting postings are treated as activity, and JSON downloads retain the
  displayed period.

## [0.1.0-rc.5] - 2026-11-20

### Fixed

- Show exact, grouped major-unit currency amounts on the dashboard, register,
  transaction details, reports and proposal review, including spend caps and
  approval buttons. Report HTML prefers upstream decimal display fields and
  hides duplicate raw amount columns. JSON/CSV downloads and raw audit/payload
  details retain their original units.

## [0.1.0-rc.4] - 2026-11-20

### Fixed

- Discover published stable and RC releases for RC update checks without relying
  on GitHub's stable-only latest release. Select by semantic version and verify
  the manifest and bundle from the same exact tag. Stable clients stay on stable
  releases; signed RC manifests and self-update archives are now supported.

## [0.1.0-rc.3] - 2026-11-20

### Fixed

- Explicit active/valid, missing and unavailable license status in the CLI and
  paired browser settings. Display the update window separately from perpetual
  use, retaining signed release dates for update eligibility.

## [0.1.0-rc.2] - 2026-11-20

### Fixed

- Show readable UTC update-check times in the CLI and Settings, distinguish
  incomplete checks from successful results, and explain HTTP failures without
  assuming a connectivity problem. Existing update caches remain readable.

## [0.1.0-rc.1] - 2026-11-20

Prerelease of 0.1.0. The git tag `beankeeper-desktop-v0.1.0-rc.1` is published
as a GitHub prerelease and is not marked latest. Release artifacts embed the
production license public key `prod-2026` and
`https://license.beankeeper.govcraft.ai` from `packaging/license-embed.json`.

Update checks accept a prerelease *local* version (for example `0.1.0-rc.1`)
so an rc binary can compare itself to a stable manifest. Published update
manifests remain stable-only.

## [0.1.0] - 2026-11-20

Release tags use `beankeeper-desktop-vX.Y.Z`. There is no paid Apple or Windows
signing yet; installers may show Gatekeeper or SmartScreen warnings. Verify
artifacts with cosign and GitHub attestations as described in the README.

### Added

- Build-time `BEANKEEPER_LICENSE_PUBLIC_KEYS_JSON` and
  `BEANKEEPER_LICENSE_SERVICE_URL` (via `build.rs` / `option_env!`), with
  runtime overrides. A loopback HTTP license service is accepted so a locally
  built `bk` can `license activate` against a self-run issuer.
- A README "Unsigned builds" section covering Gatekeeper, SmartScreen, and
  Sigstore / provenance verification.
- Pin `beankeeper-cli` to git tag `beankeeper-cli-v0.27.0`.

- Isolated offline Ed25519 Desktop license activation compatible with D10,
  perpetual entitlements and inclusive update windows, plus optional HTTPS
  storefront-key or claim-code redemption.
- Daily opt-out signed release checks in CLI and paired browser settings, and
  explicit self-update requiring matching SHA-256 checksums and mandatory
  Sigstore bundles before binary replacement. Release packaging emits and signs
  the update manifest; no ledger or schema changes.
- Authenticated `ui_show_view`, `ui_highlight` and `ui_status` MCP host tools with
  separate upstream UI grants, D3-associated tab selection, bounded SSE events,
  confirmed browser state, readable no-tab pairing links and invalid-view errors.
- Embedded same-origin browser receiver, stable row highlight IDs and navigation
  catalog; no frontend build dependency, ledger handlers or schema changes.

- Company-scoped browser review queue and proposal deep links with complete
  posting details, proposer identity and current spend caps. Paired, CSRF/Origin
  protected human approval and rejection use upstream atomic audited operations.
- Full `bk verify` status with check time and explicit recheck, plus fresh
  verification before decisions. Enforced ledgers use an ephemeral server-only
  local-human identity; incoming agent credentials never authorize browser review.

- URL-addressable income statement, balance sheet, cash flow, spending/net-worth
  trends and budget variance using upstream's CLI report contract.
- Schedule C and 1099 summary tables and paired-browser CSV/JSON downloads, with
  bookkeeping-only disclaimers and preserved report filters.
- Read-only bank and settlement reconciliation with account, statement, as-of
  date and currency filters. Stable report view IDs for agent navigation.
- Per-launch, expiring, single-use browser pairing links, host-bound human
  session cookies, CSRF/Origin checks, and browser unpairing and additional links.
- Agent association invites issued only after successful upstream MCP
  authentication, with human confirmation and routing APIs for D4 navigation.
- Read-only dashboard, company-scoped accounts, filterable transaction register
  and transaction details with entries, metadata, audit and agent identity.
- Stable view URLs, bounded register pagination, explicit empty/error states and
  D3 paired human sessions on every ledger page. No schema changes.
- `bk setup` for encrypted onboarding, native OS passphrase storage, private
  recovery kits, least-privilege agent presets with spend limits, merged MCP
  client configuration and local server/browser startup. Added a stdio-to-HTTP
  `bk mcp bridge` and automatic stored-passphrase lookup for enrolled ledgers.
- Cross-platform release packaging with Linux tarballs and Debian packages,
  per-architecture macOS packages, and Windows ZIP/EXE installers. Unsigned CI
  dry runs, optional Apple/Azure signing hooks, and shared SHA-256, Sigstore and
  provenance coverage for all final release assets.
- Checksum-verifying shell and PowerShell installers with optional Sigstore
  bundle verification and documented fallback for older unsigned releases.
- Cargo workspace for the source-available Desktop `bk` binary, with stable
  format/lint/test CI and a Rust 1.91 compatibility check.
- `bk serve` hosting embedded status and placeholder views beside upstream's
  authenticated `/mcp` router, with loopback defaults, explicit remote-bind
  consent, port-specific Host/Origin validation and graceful MCP cancellation.
- `bk open` probing the running Desktop server before launching the browser.
- Frontend build and local server documentation. No ledger or schema changes.

### Fixed

- Navigate to real report and reconciliation views with URL-restorable filters
  and highlight their filter/results regions after integrating D6.

- Pass the resolved ledger secret directly to upstream's public host-tool router,
  preserving one-shot sources and removing the Unix-only passphrase pipe bridge.
