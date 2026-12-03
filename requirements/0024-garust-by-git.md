# R-0024 — garust by git rev («motoreel como dependencia git»)

- **Status:** Accepted (implemented: manifests in #18, CI in the follow-up PR; QA sign-off pending)
- **Milestone:** MC (the creator pipeline)
- **Owner:** Gustavo Delgadillo (westerngazoo)
- **Created:** 2026-12-02
- **Depends on:** none (R-0023 is what the first outside consumer wants)
- **Realized by:** none — a dependency change with no design of its own; the PR carries it
- **QA:** `qa` agent run scoped to this requirement

## 1. Statement

Every crate of this workspace must be **resolvable as a git dependency** from another
repository: a crate outside this repository that names `motoreel`, `motoreel-typeset` or
`motoreel-humano` by `git` and `rev` must build with nothing else on disk. Today it cannot:
`crates/motoreel/Cargo.toml` and `crates/motoreel-humano/Cargo.toml` take `garust` by
`path = "../../../garust"`, a path that points outside the repository. Cargo checks a git
dependency out alone, so the path names nothing and resolution fails.

garust is public (`https://github.com/westerngazoo/garust`), so the fix is to take it by git
rev, pinned in one place, with a documented way to build against a local garust when a change
spans both repositories.

## 2. Rationale

**The consumer.** fitAI's R-0069 (accepted 2026-12-02) draws `motoreel-humano`'s figure in the
app (wasm) and in the reels. Its new `estudio/` workspace depends on `motoreel` and
`motoreel-humano` by git rev so that its CI builds (fitAI SPEC-0069 §2.1, slice 69-0). That CI
cannot build until this requirement is met.

**Problems the path already causes here**, found while drafting:

1. **Worktrees cannot build.** From a worktree at `.claude/worktrees/<name>/`,
   `../../../garust` resolves to `.claude/worktrees/garust`, which does not exist. Every
   agent session that works in a worktree runs no gate at all until someone works around it.
2. **CI builds against an unpinned garust.** `.github/workflows/checks.yml` checks garust out
   beside motoreel at whatever its default branch is at that moment. `Cargo.lock` records
   garust as a path package with no revision, so the lock does not say which garust a green
   run used. The constitution's "lockfile committed" rule holds in letter, not in effect.
3. **Local and CI disagree.** The local `~/projects/garust` is 12 commits behind
   `origin/main` today (local `b14f4cc`, remote `5aae4a9`): local gates check one garust, CI
   another.

A git rev in `Cargo.lock` fixes all three: the lock names the exact garust, everywhere.

**Probed before drafting (2026-12-02, stable toolchain, on a scratch copy; no manifest in the
repository changed).**

- motoreel at `7736b19` with both garust lines switched to `git` + `rev = 5aae4a9`:
  `cargo test --workspace` 511 passed, 0 failed (24 test binaries);
  `cargo test -p motoreel --no-default-features` green; clippy with `-D warnings` clean.
  `Cargo.lock` records `git+https://github.com/westerngazoo/garust?rev=5aae4a9…`. So the rev
  needs no code change here, and the 12 garust commits the local checkout lacks (PM-11,
  PM-17, PM-20) change no motoreel output that a test pins.
- guion-video-creator at its `HEAD`, laid out beside that copy as in `~/projects`:
  `cargo check --workspace` **fails**, 9 type errors in `guion-render`, two `garust_geo` in
  the graph (OQ-3). With
  `--config 'patch."https://github.com/westerngazoo/garust".garust.path="…/garust"'` it
  checks clean with one garust — the OQ-3 (a) fix and the OQ-2 (c) command both work on
  stable Cargo.

## 3. Acceptance criteria

- **AC1. No path leaves the repository.** Every `path =` dependency in every `Cargo.toml` of
  the workspace resolves inside the repository. A test walks the manifests and fails on one
  that does not (so the next sibling path is caught by `cargo test`, not by a consumer).
- **AC2. garust by git rev, in one place.** garust is declared once, in the root
  `[workspace.dependencies]`, by `git = "https://github.com/westerngazoo/garust"` and a full
  40-hex `rev`; `motoreel` (with `physics`) and `motoreel-humano` inherit it. `Cargo.lock`
  records that source and revision.
- **AC3. The gates, unchanged in meaning.** `cargo test --workspace`,
  `cargo test -p motoreel --no-default-features`, `cargo clippy --workspace --all-targets -- -D
  warnings` and the scoped `cargo fmt --check` are green on the pinned rev, under CI's
  toolchain; every golden fixture is byte-unchanged.
- **AC4. A consumer from git builds.** A crate outside the repository that depends on
  `motoreel-humano` by `git` + `rev` (no `path`, no `[patch]`) builds and draws a frame. CI
  proves it on every run, against the commit under test, with the repository as a `file://`
  git source (Cargo checks it out alone, exactly as for a remote consumer).
- **AC5. Worktrees build.** The gates run from a worktree under `.claude/worktrees/` with no
  setup.
- **AC6. Local garust, on purpose.** The docs give one command to build and test motoreel
  against a local garust checkout (a `[patch]` passed with `--config`, not committed), for a
  change that spans both repositories before garust's half is pushed.
- **AC7. The bump, written down.** `project-specifics.md` states the rev, why it is the one
  pinned, and the bump procedure (§6 decision rows).
- **AC8. The kernel stays garust-only.** `cargo build -p motoreel --no-default-features` still
  has `garust` and `std` as its whole graph (the existing test keeps passing; a git source is
  still garust).

## 4. Constraints & non-goals

- **No code changes.** Only manifests, the lock, CI and docs. If the pinned rev needs a code
  change, that is a finding to bring back, not a fix to slip in.
- **Not this requirement: fitAI and rotorf-sico.** They are other repositories. §5 OQ-3 lists
  what their maintainers will need; nothing here edits them.
- **Not this requirement: publishing to crates.io**, of garust or of motoreel.
- **Not this requirement: the one-arm sagittal pose** (fitAI slice 69-0b). It is a separate
  motoreel requirement, to be drafted after this one.

## 5. Open questions

- ~~**OQ-1. Which rev, and how it moves.**~~ Settled 2026-12-02 as recommended. *Recommendation:* pin `5aae4a92b207bc2ceee1ae5bcdb8941076f6f224`,
  garust's `main` today and the same rev fitAI's backend pins (`garust-core`, `garust-geo`,
  `garust-physics`). The same URL and rev are one Cargo source: a graph holding both fitAI
  and motoreel then holds one garust, so their types are the same types. Bumping: a garust
  change motoreel needs goes through garust's own PR process to `main`; then one PR here
  (`chore(deps): garust <short-rev>`) changes the rev in the root manifest, runs
  `cargo update -p garust`, and passes the gates. Pin a rev, not a branch (a branch moves
  under a lock that is not refreshed) and not the `v0.1.0` tag (it predates what motoreel
  uses).
- ~~**OQ-2. Local sibling development.**~~ Settled 2026-12-02: (c). Options:
  (a) a committed `[patch."https://github.com/westerngazoo/garust"] garust = { path = "../garust" }`
  in the root manifest — rejected: it reintroduces the outside path, breaks worktrees and CI
  again, and a `[patch]` of a dependency is ignored when motoreel is itself a dependency;
  (b) a per-user `.cargo/config.toml` outside the repository — works, but silently, and is
  easy to forget is on;
  (c) **recommended:** nothing committed; when a change spans both repositories, run the
  gates with
  `--config 'patch."https://github.com/westerngazoo/garust".garust.path="<abs path to garust>"'`
  until garust's half lands, then bump the rev. The command is in `project-specifics.md`.
- ~~**OQ-3. The path consumers: guion-video-creator and rotorf-sico.**~~ Settled 2026-12-02: (a), the motoreel PR first. Both take `motoreel` by
  path *and* `garust` by path (guion-video-creator at the workspace root; rotorf-sico in
  `fbf/motor`, and through `physics-lab/mecanica`). After this change, the path to motoreel
  brings garust from git while their own line brings it from disk: two `garust` packages,
  whose `Motor`s are different types. Where a garust value crosses into motoreel (camera,
  shapes, poses, as in `guion-assemble` and `fbf/motor/src/tres_d`), they stop compiling
  the next time their sibling motoreel is pulled. Each needs, at its root, either
  (a) **recommended:** a `[patch."https://github.com/westerngazoo/garust"]` that sends the
  git garust (and `garust-core`, `garust-geo`, `garust-physics` if fitAI's crates enter the
  same graph) back to their local `../garust` — one garust, as today, no behaviour change; or
  (b) their own garust by the same git rev — one garust, pinned, but they then follow
  motoreel's bumps.
  The owner decides whether the motoreel PR waits for those two one-line changes or lands
  first with the recipe in its description.
- ~~**OQ-4. CI.**~~ Settled 2026-12-02: as proposed. The sibling garust checkout leaves `checks.yml`; AC4's consumer step comes in.
  This changes CI and needs the owner's OK.

## 6. Decision log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-02 | **OQ-1: garust pinned at `5aae4a92b207bc2ceee1ae5bcdb8941076f6f224`** in the root `[workspace.dependencies]`; a bump is a garust PR to `main`, then a `chore(deps)` PR here | The owner, relayed verbatim by the fitAI session: «si acepto 1  23» |
| 2026-12-02 | **OQ-2: no `[patch]` committed**; a cross-repository change runs the gates with `--config 'patch…'`, documented in `project-specifics.md` | The owner, same answer |
| 2026-12-02 | **OQ-3: the consumers add a `[patch]` back to their local garust**; the motoreel PR lands first, with that recipe in its description | The owner accepted OQ-3 in the same answer. *That the motoreel PR goes first* is the fitAI session's recommendation to the owner, taken as settled unless the owner says otherwise |
| 2026-12-02 | **OQ-4 (CI) open**: `checks.yml` is not changed by #18 until the owner answers | The owner had not answered it yet |
| 2026-12-02 | **OQ-4: the CI changes as proposed**: no sibling garust checkout; a step builds a consumer outside the repository from this checkout as a `file://` git source and draws a frame (AC4) | The owner, relayed verbatim by the fitAI session: «si al CI, merge #18 y sigue con 69-b» |

## Changelog

- 2026-12-02: drafted, at fitAI's request (SPEC-0069 slice 69-0).
- 2026-12-02: accepted with OQ-1, OQ-2 and OQ-3 as proposed; OQ-4 open.
- 2026-12-02: OQ-4 settled; the manifests merged (#18); the CI change follows.
