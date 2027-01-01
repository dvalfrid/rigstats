# Release And CI

## Verify Workflow

The repository includes `.github/workflows/verify.yml`.

It runs on Windows for every push and pull request and executes `cargo xtask verify`:

- Validates `website/pad.xml` (well-formed XML; `Program_Version` and `Primary_Download_URL` match `src-egui/Cargo.toml`'s version; the three `File_Size_*` fields agree with each other)
- Publishes the .NET sensor sidecar
- `cargo test` on `rigstats-backend` and `src-egui`
- `cargo clippy -- -D warnings`
- `cargo fmt --check`
- `cargo deny check advisories` (RustSec; see [Supply chain](#supply-chain))
- Third-party notices: every NuGet package is named in `build/notices/sidecar.txt`, and cargo-about accepts every Rust licence (see [Supply chain](#supply-chain))

**`main` is protected:** a pull request — Dependabot's, release-please's or
anyone's — can only be merged once `Verify (Windows)` has passed (required
status check, bound to GitHub Actions). Force pushes and deleting `main` are
blocked. Admins aren't held to it (`enforce_admins: false`): the maintainer
can still push directly to `main`, and GitHub records it as a bypass.
Settings → Branches → `main` to change it.

**CodeQL is not a merge gate:** once `Verify (Windows)` is green a pull
request can be merged — don't wait for the CodeQL jobs. They keep running
and report to Security → Code scanning after the merge too. `codeql.yml`
covers GitHub Actions and C# (about a minute); `codeql-rust.yml` covers
Rust (about 20 minutes, on Windows so `#[cfg(windows)]` code is analysed)
and runs on pull requests only when `.rs` or Cargo files changed — every
push to `main` and the weekly schedule always run it.

On a pull request without Rust changes, the "Code scanning results / CodeQL"
check reports **"1 configuration not found"** and shows as skipped. That is
expected: `main` has a Rust analysis, the pull request doesn't. The
`Analyze (actions)` and `Analyze (csharp)` jobs still run and cover the
change. Nothing to fix.

### Pinned Rust toolchain

`build.yml`, `verify.yml`, and `release.yml` all install Rust via
`dtolnay/rust-toolchain` pinned to the commit of its `1.98.0` branch — a
specific version, not `@stable`. The branch fixes the version: the action
there has no `toolchain` input (only `targets`, `target`, `components`), and
passing one only gives an "Unexpected input" warning. `@stable`
floated to whatever Rust shipped that day, which twice broke CI on an
unrelated push (a new clippy lint, then a new rustc future-incompat lint)
with no code change to blame. `rust-toolchain.toml` at the repo root pins the
same version for local development, so `rustup` auto-installs it the first
time `cargo` runs in the repo — no drift between a contributor's machine and
CI. Bumping the pin is a deliberate, standalone commit with two parts:
- the action SHA, taken from the new version's branch, with the `# 1.98.0`
  comment naming that branch;
- `rust-toolchain.toml`.

### Pinned .NET SDK

`global.json` at the repo root pins the .NET SDK (`10.0.404`,
`rollForward: latestPatch`), and `verify.yml`, `build.yml`, `release.yml`
(build job) and `audit.yml` install it with `actions/setup-dotnet`
(`global-json-file`) instead of using the runner's own SDK. The runner's
SDK floated: an image update brought new analyzer rules (CA2026, CA2027),
errors through `TreatWarningsAsErrors`, and every open PR went red with no
change to blame (#767). The shipped sidecar was also built with whatever SDK
the image had (#769).

- **`latestPatch`, not `latestFeature`:** setup-dotnet turns
  `latestFeature` into "the newest `10.0`" (`getVersionFromGlobalJson` in its
  `setup-dotnet.ts`), which is exactly the float this pin removes.
  `latestPatch` installs the newest `10.0.4xx`: servicing patches only, while
  new rules come with feature bands.
- **Locally** the same file applies. `dotnet` takes any installed `10.0.4xx`
  from the one named, and says "A compatible .NET SDK was not found" when
  there is none. winget installs SDKs side by side, so upgrading doesn't
  remove the pinned one.
- **A new SDK** comes as a Dependabot PR (`dotnet-sdk`), where any new rules
  show up in that PR alone. Install the new SDK locally before merging it.

### Supply chain

`release.yml`'s sign job holds the signing credentials, so what CI runs is pinned (#224):

- **Actions** are pinned to full commit SHAs with the version as a comment
  (`uses: owner/repo@<sha> # v4.4.0`). A tag can be moved by its owner; a SHA
  can't. **Dependabot** (`.github/dependabot.yml`) opens a grouped PR weekly
  per ecosystem — GitHub Actions, Cargo, NuGet — so the pins stay current.
  `LibreHardwareMonitorLib` is excluded: it is pinned to an exact build on
  purpose and moved by hand after a hardware test.
- **NSIS** (`build.yml`, `release.yml`): `choco install nsis --version=3.13.0`,
  then `makensis /VERSION` is checked. Bump the version and the check together.
- **wingetcreate** (`winget-submit.yml`): a fixed GitHub release, checked
  against its SHA-256 (`WINGETCREATE_TAG` / `WINGETCREATE_SHA256`; the hash is
  on the release page next to `wingetcreate.exe`).
- **Dependency audit:** `cargo xtask verify` runs `cargo deny check advisories`
  (config: `deny.toml`; an exception goes in its `ignore` list with the
  advisory id and a reason). NuGet is audited by the restore itself:
  `Directory.Build.props` turns on `NuGetAudit` for both .NET projects,
  transitive packages included, and a moderate-or-worse vulnerability fails
  the build. `.github/workflows/audit.yml` runs both checks every Monday, so
  a new advisory shows up without a push. A new advisory also stops the
  release build itself, before signing (`v1.55.0-rc.1`, #752): fix or ignore
  it on `main`, then cut the next RC.
- Locally, verify skips the Rust audit with a hint when cargo-deny is missing:
  `cargo install cargo-deny --locked`. In CI it is required.
- **Third-party notices** (#649): the installer ships
  `THIRD-PARTY-NOTICES.txt` next to the exes, with the licence text of
  everything the app includes. `cargo xtask build` writes it to
  `target/THIRD-PARTY-NOTICES.txt` (`cargo xtask notices` alone does the same).
  It is never committed, so a Dependabot bump can't make it stale. The file
  has two parts:
  - **The sensor service's .NET side,** kept by hand in
    `build/notices/sidecar.txt`: the .NET runtime pack's own `LICENSE.TXT` and
    `THIRD-PARTY-NOTICES.TXT`, LibreHardwareMonitorLib and its MPL-2.0
    libraries, PawnIO.Modules (LGPL-2.1, inside LHM), HidSharp and
    Mono.Posix.
  - **The Rust crates,** from cargo-about (`build/notices/about.toml`,
    `about.hbs`).

  `cargo xtask verify` fails on a new NuGet package that `sidecar.txt`
  doesn't name, and on a Rust licence that `about.toml` doesn't accept. Check
  the licence first, then add it there. cargo-about is pinned to **0.9.2** in
  CI, the newest version the pinned `taiki-e/install-action` knows. Versions
  word the text differently, so install the same one locally:
  `cargo install cargo-about --version 0.9.2 --locked --features cli`.
  Without it, verify skips the Rust part with a hint, and `cargo xtask build`
  fails.

## Build Workflow

The repository includes `.github/workflows/build.yml`.

It runs on every push to `main` (and can be triggered manually) and:

- runs `cargo xtask verify`
- runs `cargo xtask build` (publishes sidecar + builds release egui binary)
- builds the NSIS installer
- uploads the installer as a GitHub Actions artifact (`rigstats-nsis`)

To download the built installer without triggering a release:

1. Open GitHub → Actions → Build
2. Click the latest run
3. Download `rigstats-nsis` from the Artifacts section

## Automated Changelog + Versioning

The repository uses [Release Please](https://github.com/googleapis/release-please):

- Workflow: `.github/workflows/release-please.yml`
- Config: `release-please-config.json`
- Version manifest: `.release-please-manifest.json`

What it does:

- Reads Conventional Commits on `main`
- Opens/updates a release PR
- Updates `CHANGELOG.md`
- Bumps versions in `src-egui/Cargo.toml` and `sensor-sidecar/sensor-sidecar.csproj` (marked with `x-release-please-version`) — the sensor service reports the same version as the app (`service_version` in the control pipe's `hello`)
- When the release PR is merged, creates tag + GitHub Release and triggers `release.yml`

## PAD File (Software Directory Listings)

`website/pad.xml` is a [PAD](https://www.asp-shareware.org/pad/) (Portable
Application Description) file — a standardized XML format that software
directories like Softpedia read to list and auto-refresh an app's page. It's
published at `https://rigstats.app/pad.xml` by `deploy-website.yml` whenever
`website/**` changes on `main`, and after each release. Directories that
support PAD periodically
re-crawl that URL on their own, so once a listing exists there's normally
nothing to do per release — see the sections below for what keeps the file
itself in sync.

Apart from the installer size, everything below happens inside release-please's
own release PR, before merge. No step needs to push to `main` directly
(`main` requires a PR +
review + the `Verify (Windows)` check; the default `GITHUB_TOKEN` can't
bypass that, only the repo's Admin role can).

**Version + download URL** — `Program_Version` and `Primary_Download_URL` in
`website/pad.xml` are set by the `Sync PAD version, release date and
changelog` step in `release-please.yml`, from the version release-please wrote
into `src-egui/Cargo.toml`, every time it opens or updates the release PR. The
same step sets `softwareVersion` in the website's structured data
(`website/index.html`, the JSON-LD block search engines read).

**Release date + changelog text** — `Program_Release_Month/Day/Year` and
`Program_Change_Info` aren't simple version substrings, so
`release-please.yml` has an extra step (`Sync PAD release date and
changelog`) that runs right after release-please itself: it checks out
release-please's PR branch (`release-please--branches--main`, not `main`),
reads the newest entry release-please just wrote into `CHANGELOG.md`, and
pushes a follow-up commit with the parsed date and a plain-text summary of
the bug-fix/feature bullets (markdown links stripped, joined with `; `).
That branch isn't protected the way `main` is, so this works with the
default `GITHUB_TOKEN`. It's safe to re-run on every push while the PR is
open — release-please recomputes the whole PR each time, so this step just
reapplies on top.

**Installer size** — `File_Size_Bytes/K/MB` (K and MB rounded) can't go into
the release PR: the installer is built only after it is merged. Instead
`deploy-website.yml` runs `tools/pad-file-size.ps1`, which reads the size of
the installer named by `Primary_Download_URL` from the GitHub release and
writes it into the copy being published. Nothing is pushed to `main`, so **the
published file is the one to trust**: the sizes in the repo's `pad.xml` are
only what's published if the script finds no installer, and they lag behind
after a release.

The deploy that follows the release PR's merge runs before the installer
exists, so it warns and leaves the sizes of the previous release. `release.yml`
starts a second deploy from its Publish job, after uploading the installer (not
for a pre-release). The same warning comes from a release whose build failed.
The script fails the deploy, without writing, if GitHub can't be asked or a
size field is missing. Run it locally with `pwsh tools/pad-file-size.ps1` (it
edits `website/pad.xml`).

## Uptodown

RIGStats is also listed on [Uptodown](https://rigstats.en.uptodown.com/windows).
Unlike the PAD directories above, Uptodown mirrors the installer itself onto
its own CDN rather than linking straight to the GitHub asset, and renames it
to its own convention (`rigstats-<version>.exe`, lowercase) when it does.
That rename happens on their end — release assets stay
`RIGStats_<version>_x64-setup.exe` here, nothing to adjust per release.

To publish a new version there: open the app's Uptodown page, use their
update/submit flow, and point it at (or upload) the signed installer from the
GitHub Release. They re-crawl/re-approve on their own schedule after that.

## Release Assets

Installer publishing is handled by `.github/workflows/release.yml`.

Release Please starts it with a dispatch on `main` once it has created the
release: a release created with `GITHUB_TOKEN` triggers no workflow (#246). It
also runs when a release, or a pre-release, is published by hand, and from Run
workflow with an existing tag. It has three jobs, each with only
what it needs (#249). They run on separate runners, so nothing the build runs
can stay behind to read the signing secrets.

1. **Build** — no secrets, read-only token. Runs `cargo xtask verify` and
   `cargo xtask build` (the third-party code: crates, NuGet packages, build
   scripts), then uploads the unsigned binaries as an artifact.
2. **Sign And Package** — runs in the `release-signing` environment, the only
   place the Azure secrets are, and **waits for the owner's approval** (the run
   shows "Review deployments"). It:
   - **signs `rigstats.exe`, `rigstats-wallpaper.exe` and `rigstats-sensor.exe`** in one step, **before** packaging, and checks that the app and the service share one signer. This is not just for SmartScreen: the service accepts Control Center connections only from the installed `rigstats.exe` signed by its own signer (`PipeClientVerifier`), so unsigned binaries in the installer would leave the Control Center dead for every user
   - builds the NSIS installer from the signed binaries
   - **signs the installer** (Authenticode / SmartScreen) and checks the signature
3. **Publish** — the only job that may write to the release. It:
   - **generates `latest.json`** — version, installer URL, SHA256 checksum, and the current version's changelog section embedded in the `notes` field. The app refuses an update unless the download matches the checksum and carries a valid signature from the app's own publisher (`update_check.rs`). Clients older than 1.26 (Tauri updater, minisign) can no longer update in place
   - uploads the `.exe` and `latest.json` to the GitHub Release, redeploys the website (for the installer size in `pad.xml`), puts the highlights on the release, and starts the winget submission
   - **thanks the contributors**: a `## Thanks` block at the end of the release text naming everyone outside the core team whose work is in it, with their pull requests (`tools/release-contributors.ps1` — the authors and `Co-authored-by` people of the commits since the previous real release, not the repository owner, not bots; nothing when there are none)

Release Please publishes the release before any of this runs, and a
published release is Latest at once — so while it had no installer or
`latest.json` yet (~20 minutes, the approval included), every app asking
`releases/latest/download/latest.json` got a 404 and showed **Couldn't
update** (seen on 1.50.0). Since then a first job, **Hold**, marks the
release a pre-release (`--prerelease --latest=false`) before Build starts,
so Latest stays on the last release; **Publish** makes it a normal, Latest
release right after uploading the installer and `latest.json`, before the
winget step. A release that was already a pre-release (an RC) is left as it
is. GitHub caches the `releases/latest` redirect for about three minutes, so
an app can still be sent to the new tag that long after Hold.

### Winget

After publishing, `release.yml` starts `.github/workflows/winget-submit.yml`
with the tag, which opens/updates the `Codeby.RIGStats` manifest PR in
`microsoft/winget-pkgs` (skipped if an update PR is already open). It is a
dispatch rather than a `workflow_run` chain: the Release run is started with
`GITHUB_TOKEN`, and GitHub starts no workflow from a `GITHUB_TOKEN`-caused
event except a dispatch (#246). Pre-releases are never submitted.

**Holding a release back** (e.g. to let testers try it first): add the label
**`winget: hold`** to the release-please PR before merging it. The release is
published as usual — installer, `latest.json`, in-app updates — but not
submitted to winget; the Release Please run logs the decision. When it's
ready: Actions → Submit to Winget → Run workflow → the tag (e.g. `v1.45.0`).

### Update channels

Settings → General → Updates (#535): **Releases** (default) or **Release
candidates too**.

- **Releases:** the app reads `releases/latest/download/latest.json`.
  `releases/latest` never points at a pre-release.
- **Release candidates too:** it also asks GitHub's API for the newest
  releases (`/repos/dvalfrid/rigstats/releases`, unauthenticated, 60 calls an
  hour per IP against one check every 6 hours) and takes the newest published
  pre-release that has a `latest.json`. It offers whichever of that and the
  release's is newer, so a tester moves from an RC to the real release when
  it ships. If the list can't be read, only the release counts.
- **Which pre-releases count:** any published pre-release with a `latest.json`
  from this repository's release downloads. A release being built (held back
  by Hold, no `latest.json` yet) and a failed build (none at all) are passed
  over. **To withdraw a published release or RC** from that channel, delete
  its `latest.json` asset as well as marking it pre-release.
- **The version the app compares:** `update_check::APP_VERSION`. The release
  workflow passes the tag's version to the build (`RIGSTATS_VERSION`), so an RC
  shows and compares `1.51.0-rc.2`, not `Cargo.toml`'s. Local builds fall back
  to `CARGO_PKG_VERSION`. The order is semver: `1.50.0` < `1.51.0-rc.1` <
  `1.51.0-rc.2` < `1.51.0`. The Control Center's handshake (`hello`) sends
  `APP_VERSION` too, and `cargo xtask build` passes the same version to
  `dotnet publish` (`-p:Version`), so both sides of the service log's "Hello
  from app … service …" line name the RC, not the csproj's last release.
  Seen on 1.53.0-rc.3, which still logged 1.52.0 for both; checked locally
  with `RIGSTATS_VERSION=1.53.0-rc.9 cargo xtask build` (service product
  version and the app both 1.53.0-rc.9).
- **Testing it locally:** build with `RIGSTATS_VERSION=1.51.0-rc.1` and the
  channel set to Release candidates. The Updates window then offers the newest
  real RC. Seen 2026-10-20: it found, downloaded and verified `v1.51.0-rc.2`.
  On Releases the same build offered nothing.

### Signing

Azure Artifact Signing (Authenticode: SmartScreen trust, the Control Center's
signer check, the updater's publisher check). The account, the secrets and
what must never change are under
[Accounts, Secrets And Settings](#accounts-secrets-and-settings).

### Manual re-run

If the release build fails or needs to be re-run for an existing tag:

1. Open GitHub → Actions → Release
2. Click `Run workflow`
3. Enter the existing tag (e.g. `v1.27.0`)
4. Untick "Submit this release to winget" if winget already has it or should wait
5. Run, and approve the signing job when it asks

Leave the "Use workflow from" dropdown on `main`.

### A release whose build fails after the release exists

Release Please creates the tag and the GitHub Release *before* the build runs,
so a failed build leaves a release with no installer. Since the Hold job it
stays a pre-release, so it is not Latest; before that it was.
Seen 2026-10-17 with 1.49.0: `cargo deny` stopped the build on three `zip`
advisories published after the RC had passed the same check. What a failed
release does, and what to do:

- **Users:** since Hold the failed release stays a pre-release, so Latest
  is still the last good one and the app offers that as before. (Before
  Hold, the app got a 404 for `latest.json` and showed "Couldn't update".) The website's download
  button goes to `releases/latest`, now a page without a file. Winget was not
  submitted (publish never ran).
- **Mark it pre-release, with a note:** Hold has already made it a
  pre-release; add the note with `gh release edit vX.Y.Z --notes-file
  notes.md`. By hand (a release from before Hold): `gh release edit vX.Y.Z
  --prerelease --latest=false --notes-file notes.md` (the explicit `--latest=false` was
  needed: `--prerelease` alone left it Latest). The previous release is Latest
  again; `releases/latest/download/…` lags about three minutes (GitHub caches
  the redirect). Put at the top of the notes that it was never published and
  which release to get instead.
- **Fix, then ship the next patch version.** Don't re-run the Release workflow
  on the same tag: it checks out the tag, which points before the fix, so it
  fails the same way. Don't move the tag either: `CHANGELOG.md` (built into
  the app) links `compare/vPREV...vX.Y.Z`. Merge the fix; Release Please opens
  the release PR for X.Y.Z+1, and that is the release users get. Move the
  highlights to that version: only a list for the exact version counts.
- **Keep the tag and the release.** Release Please finds the previous release
  by the `autorelease: tagged` label on its PR, not the tag, so deleting the
  tag wouldn't confuse it — but the changelog's compare links for X.Y.Z and
  X.Y.Z+1 would go dead. A pre-release with a note costs nothing.
- **The website says X.Y.Z until the next release.** The "Sync PAD version"
  step in `release-please.yml` wrote `website/pad.xml` (version and
  `Primary_Download_URL` — a 404 for a failed release) and `index.html`'s
  `softwareVersion` into the release PR, which was merged. It rewrites them in
  the next release PR. Revert by hand only if that next release is far off.
- **A green RC guarantees nothing about `cargo deny`:** the advisory database
  changes between runs. The gate is right to stop; expect it to happen again.

## Accounts, Secrets And Settings

Everything the pipeline needs that is not in the repo. This is the list to set
up again if the repo, an account or a secret is lost. It was checked against
the repo's GitHub settings on 2026-10-16.

### Secrets

The three `AZURE_*` secrets are **environment secrets** of `release-signing`
(Settings → Environments → `release-signing`); only the signing job can read
them. `WINGET_TOKEN` is a repository secret (Settings → Secrets and variables →
Actions). `gh secret set <NAME> --repo dvalfrid/rigstats` (add `--env
release-signing` for the Azure ones) prompts for the value, so it doesn't end
up in shell history.

| Secret | Used by | What it is | Expires |
| --- | --- | --- | --- |
| `AZURE_TENANT_ID`, `AZURE_CLIENT_ID` | `release.yml`, the sign job | Entra ID tenant and the app registration `rigstats-github-action`, which may sign with the Artifact Signing account (below) | — |
| `AZURE_CLIENT_SECRET` | `release.yml`, the sign job | A client secret of that app registration | 2028-03-22 (24 months; the client secret "github-actions", made 2026-03-22). See Entra ID → App registrations → `rigstats-github-action` → Certificates & secrets |
| `WINGET_TOKEN` | `winget-submit.yml` | A classic personal access token of the owner's account with scope `public_repo`. `wingetcreate` pushes the manifest to the owner's fork `dvalfrid/winget-pkgs` and opens the PR against `microsoft/winget-pkgs`. See [Winget token](#winget-token) | 90 days. The current one (renewed 2026-10-16) ends 2027-01-14; the date is in the owner's calendar |

`GITHUB_TOKEN` is GitHub's own token for each run; it needs no setup beyond the
workflow permissions below.

**Renewing:**

- **`WINGET_TOKEN`:** see [Winget token](#winget-token).
- **`AZURE_CLIENT_SECRET`:** add a new client secret on the app registration,
  `gh secret set AZURE_CLIENT_SECRET --env release-signing`, and delete the old one in Azure after a
  release has signed with the new one.

**When one has run out:**

- `WINGET_TOKEN`: only the winget job fails. Renew it ([Winget
  token](#winget-token)), then Actions → Submit to Winget → Run workflow → the
  tag.
- An Azure secret: the release fails at **Sign binaries**. The release page
  exists, but has no installer and no `latest.json`, so the app sees no
  update. Renew it, then do a [manual re-run](#manual-re-run).

### Winget token

`winget-submit.yml` gives `WINGET_TOKEN` to `wingetcreate`, which pushes the
new manifest to a fork of `microsoft/winget-pkgs` and opens the pull request
against `microsoft/winget-pkgs`. `GITHUB_TOKEN` can't do that: it only reaches
the repository the workflow runs in.

**Create it**, signed in as the account that has the `winget-pkgs` fork:

1. github.com/settings/tokens → **Generate new token (classic)**.
2. Select the scope `public_repo` and nothing else, and choose an expiry date.
3. Add it to the repository that runs the workflow. The command asks for the
   value, so it doesn't end up in shell history:

   ```powershell
   gh secret set WINGET_TOKEN --repo <owner>/<repo>
   ```

**Renew it:** github.com/settings/tokens → the token → **Regenerate token**.
The scope stays and the old value stops working at once, so run the
`gh secret set` command again right away. Note the new expiry date somewhere
that will remind you.

> **Owner of `dvalfrid/rigstats` only:** the same token is also used in
> `dvalfrid/proton-mail-mcp`. Set the new value in both repositories at the
> same time.

**In your own fork** of RIGStats, `winget-submit.yml` still points at this
project: the package ID `Codeby.RIGStats` (in the search for an open PR and in
`wingetcreate update`) and the installer URL under
`github.com/dvalfrid/rigstats`. To publish your own build to winget you need:

- your own token and your own fork of `microsoft/winget-pkgs`;
- your own package ID and installer URL in the workflow. It runs
  `wingetcreate update`, which is for a package that winget already has, so
  submit the first version yourself.

If you don't want winget, delete the **Dispatch winget submission** step in
`release.yml`; nothing else starts `winget-submit.yml` by itself. Leaving the
step without a token doesn't hold back the release, because the submission is
a separate run that starts after publishing, but expect that run to fail.

### Azure Artifact Signing

Formerly "Trusted Signing". `release.yml` signs with
`Azure/artifact-signing-action` (before v1: `azure/trusted-signing-action`).
The account is `rigstats-codesign`, in resource
group `rigstats-codesign`, and its certificate profile is `RIGStats`. The
endpoint is `https://neu.codesigning.azure.net/` (North Europe). The account,
profile and endpoint are written in `release.yml`.

The app registration above is **`rigstats-github-action`**. It has the role
**Artifact Signing Certificate Profile Signer** on the whole account (Access
control (IAM) → Role assignments: a service principal, scope "This resource").
Its client secrets are under Entra ID → App registrations → All applications
→ `rigstats-github-action` → Certificates & secrets. The owner has *Artifact
Signing Identity Verifier* on the account, for the identity validation.

**The signer's name must not change.** Today it is `CN=Code By AB, O=Code By
AB, L=Vendelsö, S=Stockholm, C=SE`, from the profile's identity validation.

- The app installs an update only if the installer's signer subject equals its
  own (`update_check.rs`, `signer_accepted`). A new legal name, or a new
  validation that gives a different subject, makes every installed copy refuse
  the update; users would have to install the next version by hand.
- The certificates themselves last about three days and are renewed by Azure.
  That's why nothing compares thumbprints across releases. The service
  compares only its own thumbprint with `rigstats.exe`'s, and both are signed
  in one step of the same run.

### GitHub settings

- **Environment `release-signing`** (Settings → Environments):
  - required reviewer: the owner;
  - deployment branches and tags: "Selected branches and tags" with the
    branch `main` and the tag rule `v*`. Release Please starts every normal
    release, and a manual re-run, as a dispatch on `main`
    (`release-please.yml`); a release published by hand, such as a test
    pre-release, runs on its tag. With `main` only, as #249 first said, a
    hand-published release would be refused;
  - the three `AZURE_*` secrets.
  - If the environment is missing, GitHub creates an empty one on the first
    run: no approval and no secrets, so **Sign binaries** fails.
- **Ruleset "Protect Main"** (Settings → Rules) on `refs/heads/main`:
  - no deletion, no force push, linear history;
  - a pull request with 1 approval, and stale approvals dismissed on push;
  - the status check **`Verify (Windows)`** from GitHub Actions must pass.
  - The Repository admin role may bypass it. That is how the owner merges
    their own PRs.
- **Actions → General → Workflow permissions:** "Allow GitHub Actions to
  create and approve pull requests" is on. Release Please opens its release PR
  with `GITHUB_TOKEN` and needs this. Every workflow declares its own
  `permissions:`, so the default (currently read and write) is not relied on.
- **Pages:** source "GitHub Actions" (`deploy-website.yml`, environment
  `github-pages`), custom domain `rigstats.app` (`website/CNAME`), HTTPS
  enforced. The domain's DNS records point to GitHub Pages; they live with the
  domain registrar, not here.
- **Label `winget: hold`:** read by `release-please.yml` (see
  [Winget](#winget)). If it is missing, every release goes to winget.
- **Fork `dvalfrid/winget-pkgs`** of `microsoft/winget-pkgs`, in the account
  that owns `WINGET_TOKEN`.

## Day-To-Day Process

1. Develop normally and merge PRs to `main`.
2. Release Please keeps one release PR updated automatically.
3. When ready to release, go through the [release routine](#release-routine)
   and merge the release PR.
4. GitHub creates the tag/release and `release.yml` attaches the signed installer.

## Release Routine

**Before merging the release PR:**

1. **Checks on `main`:** `cargo xtask verify`. While the dev sidecar
   (`tools\dev-sidecar.ps1`) runs, it locks the sidecar's build, so the .NET
   part can't run. If the sidecar hasn't changed since the last release
   (`git diff --stat v<last>..main -- sensor-sidecar sensor-sidecar.Tests` is
   empty), its tests passed for that release and the Rust part
   (`cargo xtask fmt-check`, `clippy`, `test`) is enough. Otherwise stop the dev
   sidecar first (Ctrl+C) and run the whole of `verify`.
2. **Start-up smoke test:** `pwsh -File tools\smoke-app.ps1`, on a fresh debug
   build of `main`. Close the debug app before building. A running app locks
   `rigstats.exe`, so `cargo build` fails while the smoke test still runs the
   older exe. Check that the build said `Finished`.
3. **The [manual pre-release checklist](#manual-pre-release-checklist)** for
   whatever this cycle touched.
4. **Read the release PR's changelog** as a user would: each line is what they
   get. A line that only makes sense to us can be reworded without touching
   history. Put a `BEGIN_COMMIT_OVERRIDE` … `END_COMMIT_OVERRIDE` block, holding
   the line as it should read (conventional-commit form), in the description of
   the merged PR it came from. Release-please uses it on its next run (any push
   to `main`).
5. **Docs say what ships:** the README (the Control Center table, feature
   sections, the dependency versions it names), the website's text and
   screenshots (`assets/*.png`, copied to the site when it is deployed), and
   `docs/troubleshooting.md` for every new feature that can go wrong (what the
   user sees and short steps; log lines, files and causes go in
   `docs/developer-troubleshooting.md`).
6. **Highlights — always, every release:** check `release-highlights.md`
   against the release PR's changelog right before merging it. Every `feat`
   (and every fix users will notice) that landed since the list was written
   must be in it or deliberately left out; feature PRs add their line as
   they go (see `/commit-workflow`), so this is a final check, not the first
   time it's written. Write it for the version the release PR will publish: a few lines for users, `- **Title** — what it does for
   you`, under `# <version>` (the file's comment has an example). The big
   features, anything optional, and where to report a problem if something new
   can go wrong. The Release workflow (`tools/release-highlights.ps1`) puts
   them first in `latest.json`'s notes, so the app's Updates window shows them
   for the update, and above the generated text on the GitHub Release. The
   release build includes them, so the new version's "What's new" shows them
   too (`update_check::with_highlights`). Only a list for the version being
   released counts: last release's list is ignored, and without one nothing is
   added.
7. **`winget: hold`?** Only when testers should try it first (see
   [Winget](#winget)).

**After merging it:**

8. **Wait for the Release workflow** until the installer and `latest.json` are
   on the release, and check that the highlights are on top of the release
   text.
9. **The signed installer** — the Control Center check in the manual checklist,
   which only the released installer can show.
10. **Screenshots that show a version** (the website's Status screenshot names
    the built-in dependency versions): retake them from the installed release.

**Fixing the release text later:** `CHANGELOG.md` (written by release-please,
built into the app) and the GitHub Release's text are two different things. The
release text can be edited at any time, either with **Edit release** on the
release page or with `gh release edit vX.Y.Z --notes-file notes.md`, without
touching the tag, the code or the installer. The app's Updates window doesn't
read it, though: what users see there is fixed when the release is built, so
the highlights belong in `release-highlights.md` before the release.

## Download Statistics

GitHub counts downloads per release asset, but keeps only running totals — no
history, no unique users. `.github/workflows/download-stats.yml` takes a
snapshot every Monday (and on **Run workflow**) with
`tools/download-stats.ps1` and appends it to `downloads.csv` on the `stats`
branch: one row per release with the snapshot date, tag, publish date,
**installer** downloads and update **checks**. `main` is protected, so the
data lives on its own branch and never touches `main` or a release; the
workflow creates the branch on its first run. GitHub shows the CSV as a table:
`https://github.com/dvalfrid/rigstats/blob/stats/downloads.csv`. It is one
block per snapshot, oldest first, and within a block the newest release first;
the counts are totals since each release, so a week's downloads are the
difference between two blocks. Easier to read: the weekly report next to
it, `reports/latest.md` (`https://github.com/dvalfrid/rigstats/blob/stats/reports/latest.md`;
every week as `reports/<year>-W<week>.md`) — the week in numbers, the
downloads per release since the snapshot before, checks per day for the last
12 weeks and the totals per minor version. The run's summary in Actions
shows the same page.

- **installer** — `RIGStats_*_x64-setup.exe`: new installs from the website or
  GitHub, winget installs and upgrades (winget fetches the file from GitHub),
  the app's own updates — plus test installs and scanners.
- **checks** — `latest.json`: the app's update checks (about 10 s after start,
  then every 6 h). The app fetches `releases/latest/download/latest.json`, so a
  check counts on the release that was newest at the time — the best measure
  of active installations: roughly checks per day ÷ 2–5 (twice a day for a PC
  on for a working day, five times for one on around the clock).
  `pwsh -File tools\download-stats.ps1 -Trend` shows it week by week,
  `-ByMinor` the totals per minor version.

It isn't triggered by a release: releases are created with `GITHUB_TOKEN`, and
GitHub starts no workflow from a `GITHUB_TOKEN`-caused event. For a quick look
any time: `pwsh -File tools\download-stats.ps1`.

## Commit Style

Use [Conventional Commits](https://www.conventionalcommits.org/) for best changelog quality:

- `feat: add manual GPU sensor override`
- `fix: handle missing LHM network throughput`
- `docs: update release instructions`
- `chore: update dependencies`

---

## Manual Pre-Release Checklist

`cargo xtask verify` covers everything that can be asserted in code. The
items below can't — they need a real DWM compositor, real window modes, or a
real Explorer session — so they're a manual pass before tagging a release.
Add to this list whenever a bug turns out to only be catchable by hand.

Run through this on the debug build (`cargo build --manifest-path
src-egui/Cargo.toml`) before merging the release PR:

- **Window layers** — cycle Normal / Always-on-Top / Always-Behind (tray menu
  or Settings) and confirm the dashboard renders correctly, including
  translucency at a partial opacity setting, in each.
- **Profiles** — spot-check at least one portrait and one landscape profile
  beyond whatever was touched by this cycle's changes; pay attention to
  scrollable content (CPU cores, disk drives) at different `sc` scales.
- **Desktop Wallpaper mode** — attach, confirm it survives `Win+D`, sits under
  desktop icons, and opacity renders per-pixel (not a uniform dim). Restart
  `explorer.exe` and confirm it re-attaches on its own.
- **Floating mode** — panels reposition/persist correctly across a restart.
- **Opacity extremes** — check both ~10% and 100% opacity; background should
  fade but text/gauges/graph lines/bars must stay fully legible at every
  level (see [ROADMAP.md](../ROADMAP.md) background-transparency entries for
  why this specific check exists).
- **Settings dialog** — open every tab, change a setting, close, reopen the
  app, confirm it persisted. Confirm dialogs themselves never become
  translucent regardless of the dashboard opacity setting.
- **Fresh install vs. upgrade** — if `settings.rs` migration logic changed
  this cycle, test loading an old-format `rigstats-settings.json` in addition
  to a clean install.
- **"Coming in vX" markers** — remove the `badge-soon` spans
  (`website/index.html`) and the *coming in vX* notes (`README.md`) for
  features this release ships, in the last commit before merging the release
  PR, so the site, the README and the release go out together.
- **Control Center on the signed installer** — debug builds and the Build
  workflow's installer artifact are unsigned, so the service refuses their
  Control Center connection by design (`PipeClientVerifier`); only the signed
  release installer can be checked. Right after the release: install it, open
  the Control Center, confirm it connects and a profile applies. If it says it
  can't connect, check `%ProgramData%\se.codeby.rigstats\rigstats-sensor.log`
  for `Client rejected: …` and fix forward before announcing.
- **PawnIO on a machine without it** (#205 — required once before the first
  release that bundles `PawnIO_setup.exe`, then whenever the pinned PawnIO
  version changes). Run on real hardware; a VM can't show CPU temp.
  Elevated: `sc.exe stop rigstats-sensor`, then
  `& "C:\Program Files\PawnIO\uninstall.exe" -uninstall`. Confirm the bug
  reproduces (`sc.exe query PawnIO` → 1060, no `ROOT\PAWNIO` device in
  `Get-PnpDevice`). Optionally stage the old driver like ≤ 1.41 did
  (`git archive 73fbb65e5 build/pawnio | tar -x -C $env:TEMP`, then
  `pnputil /add-driver $env:TEMP\build\pawnio\pawnio.inf /install`). Run the
  installer, then check: `rigstats-install.log` has `pawnio_exit=0` (183 means
  PawnIO was already there — not a real test), `sc.exe query PawnIO` is
  RUNNING, and CPU temp/package power show in the dashboard without a reboot.
  Recovery if it fails: `winget install namazso.PawnIO`.

## Release Candidates

A **GitHub pre-release** (tag `v<X.Y.Z>-rc.<N>`) gets a signed installer from
`release.yml`, the same way a release does, and testers download it from its
release page. It is not offered to users, because the app's update check reads
`releases/latest` and that never points at a pre-release. It is not sent to
winget either: the publish job skips the dispatch for a pre-release. Anyone can
see it, marked **Pre-release**, and **Latest** stays on the last real release.

The app itself shows `Cargo.toml`'s version (the last release's), not `-rc.N`,
so it offers the real release when it ships. The installer's file name, its
window and Windows' "Installed apps" show the RC version. The steps, including
the checks afterwards, are in the `/pre-release` skill
(`.claude/skills/pre-release/SKILL.md`).

## Testing an Installer Before Release

Before merging the release PR, test the full installer flow using the artifact
from `build.yml` and a test `latest.json` to verify the in-app updater
end-to-end without publishing a real release.

### Step 1 — Get the installer artifact

Run `build.yml` on `main` (or let it run automatically after merge),
then download the `rigstats-nsis` artifact from the Actions run.

### Step 2 — Upload to a GitHub pre-release

Create a GitHub Release marked as **pre-release** (not published) and upload the
installer `.exe`. Copy the direct download URL — you will need it in step 3.
Pre-releases are never returned by `/releases/latest/`, so the live update
endpoint is unaffected.

### Step 3 — Create a test `latest.json`

Create a file with version set **one patch higher** than the build (e.g. `1.27.1`
if the app is `1.27.0`) so `is_newer` returns `true` against the running build:

```json
{
  "version": "1.27.1",
  "notes": "## [1.27.1] — Update flow test\n\n### Bug Fixes\n* verify end-to-end update works",
  "pub_date": "2026-06-12T12:00:00Z",
  "platforms": {
    "windows-x86_64": {
      "sha256": "test",
      "url": "https://github.com/dvalfrid/rigstats/releases/download/v1.27.0-test/RIGStats_1.27.0_x64-setup.exe"
    }
  }
}
```

Upload this file as a **GitHub Gist** and copy the Raw URL.

### Step 4 — Build a test binary pointing at the Gist

Set `RIGSTATS_UPDATE_URL` before building. The `option_env!` macro bakes the
URL in at compile time; production builds (where the variable is not set) always
use the real GitHub URL.

```powershell
$env:RIGSTATS_UPDATE_URL = "https://gist.githubusercontent.com/dvalfrid/<id>/raw/latest.json"
cargo build --manifest-path src-egui/Cargo.toml
.\target\debug\rigstats.exe
```

### Step 5 — Run through the update flow

1. Open the test app → tray icon → **Check for Updates**
   - ✅ Dialog shows "v1.27.1 available" with the changelog text from `notes`
2. Click **Update Now**
   - ✅ Download progress bar advances
   - ✅ Windows UAC prompt appears for the installer
   - ✅ NSIS installer runs (accept UAC to proceed)
3. After install completes:
   - ✅ `rigstats.exe` updated on disk
   - ✅ `rigstats-sensor` Windows Service is running
   - ✅ App starts and previous settings are intact

### Step 6 — Clean up

- Delete the pre-release and the Gist.
- Remove the env var: `Remove-Item Env:\RIGSTATS_UPDATE_URL`
