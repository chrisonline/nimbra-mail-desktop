# Contributing to Nimbra

Nimbra is a native email client for macOS, written in Rust on [GPUI](https://www.gpui.rs). It's small on purpose:
fast, keyboard-first, private, and nothing in it you didn't ask for. Thanks for wanting to help. This page is the
rules, and the things review keeps asking for, written down so you don't have to learn them there.

## What we take

Bug fixes are always welcome. For anything else (a new feature, a setting, a shortcut, a restyle, a new provider),
open a [discussion](https://github.com/nimbra-mail/desktop/discussions) first and wait for a yes. Reviewing a pull
request takes longer than writing one, and a feature that doesn't fit gets declined however good the code is.

A crash, a regression, and something that shipped and behaves wrong are bugs. A new setting, a new shortcut and a
restyle are features, even when the pull request calls them a fix.

The best help often isn't a pull request:

- **Duplicates.** Comment on the issue with a link to the original.
- **Fixed bugs.** If an open issue no longer happens on `main`, say so and give the commit.
- **A pull request that already covers your bug.** Test it and comment with what you saw. That beats a second one.

### Out of scope

- **Accounts, servers or sync of our own.** Nimbra talks straight to Gmail, IMAP and SMTP. Nothing goes through a
  server of ours.
- **AI features in the base app.** Not now; open a discussion if you want to argue for one.
- **Bloat.** Anything that makes the app slower to open or heavier to use needs a very good reason.

## Getting it running

You need a Mac on macOS 26 or later with Xcode 26 and a Rust toolchain (`rustup`, stable).

```sh
scripts/gpui-patch.sh sync      # once, and after patches/gpui.patch changes
cargo run                       # sample data, no network
NIMBRA_DEMO=1 cargo run         # the same, even with an account set up
./scripts/run-dev.sh            # signed debug build, for the Keychain and notifications
./scripts/bundle-macos.sh       # the release Nimbra.app
```

Without an OAuth client in `~/.config/nimbra/oauth.env`, Nimbra runs on built-in sample data and never touches the
network. That's all most changes need. To use a real account, follow [Connecting your mail](docs/accounts.md#gmail)
with a Google Cloud project of your own. Never commit a client id, a secret or a token.

Test copies of the app should never touch your real mail store. Run them with a throwaway home folder:

```sh
HOME=/tmp/nimbra-test NIMBRA_DEMO=1 cargo run
```

`NIMBRA_SCREEN`, `NIMBRA_THEME` and the other variables in [Screenshot states](docs/development.md#screenshot-states) open a
given screen directly, which is how screenshots for issues and pull requests are made.

Where things live is in [Layout](docs/development.md#layout).

The mail engine is its own repo, [nimbra-core](https://github.com/nimbra-mail/core), shared with the iOS app. Cargo
fetches it from GitHub at the release tag in `Cargo.toml`, so you don't need a copy of it to work on the app. A change
to the engine is made, tested and reviewed there first (it has its own CONTRIBUTING.md), then this app takes it up
with a new tag. To try an engine change in the app before it is released, clone the engine next to this repo
(`../core`) and run `scripts/local-core.sh on`; run `scripts/local-core.sh off` before you commit, so `Cargo.lock`
points at GitHub again (CI checks it). [Working on the engine](docs/development.md#working-on-the-engine) has the details.

## What a good change looks like

### It matches the design

A UI change looks like it was always there. Use the colours, fonts and sizes in `src/theme.rs` and the building
blocks in `src/ui.rs` (buttons, icons, pills, keys) rather than new values, and match the spacing of the screens next
to it. "Looks close" isn't a match: compare screenshots at the same size, in light and dark.

Things review checks on every UI change:

- **Both themes.** Light and dark, and the sidebar and the list each open and closed.
- **Hover never moves anything.** A state (hovered, picked, active) changes colour, never size or a border.
- **Nothing snaps.** Panels slide, glows ease. A change in motion comes with a screen recording.
- **Every way in.** If a feature can be reached from a key, a menu, a button and a row, all of them go through one
  function.
- **Hints tell the truth.** A key hint shows only while that key would do something.
- **Every account.** A change to a mailbox works in All inboxes too, for an account that isn't the one shown.

### It's simple

A bug that happens sometimes usually means two pieces of code disagree about who owns the state. Prefer the change
that removes code. A large change to save a little isn't worth it.

### Every setting is in the backup

Settings › General › Backup exports and imports everything someone set up, so a new computer can pick up where
the old one left off. A new setting goes in that file in the same change:

- In nimbra-core's `Settings`, it's carried already.
- Kept by the desktop app in its own file (`list.json`, `tray.json` and the like), add it to `AppPart` in
  `src/settings_backup.rs`, apply it on import through the setting's own setter, and extend its tests.
- Left out on purpose, say why in `settings_backup.rs`'s module comment. Today that's what assistants may do (a file
  must never grant access to mail), Apple Contacts (each Mac's own permission), AI's local CLI paths and accepted
  notices (each computer's own), and state that isn't a setting, such as where windows sit.

### It's fast

Nimbra opens into your mail from its local store and refreshes in the background. Don't add work to launch, to the
main thread, or to every frame. Anything cached has to stay correct: change it on the server and Nimbra shows the
change; delete it and it's gone.

### It's private and safe

- Secrets (sign-ins, tokens, passwords) live in the Keychain only. Mail on disk goes through the encrypted store
  (nimbra-core's `store.rs`), never a plain file.
- Email HTML is untrusted. Don't loosen the reader's sanitising or the original view's content security policy
  (`src/webview/`) without a strong reason in the pull request.
- TLS certificates are always checked.
- No new network calls beyond the user's own mail servers without a discussion first.

Found a security problem? Don't open an issue: see [SECURITY.md](SECURITY.md).

## Code style

- `cargo fmt` before you commit. CI checks it.
- `cargo clippy` adds no new warnings.
- Read the surrounding code first and match its naming and idioms. New features go in new files where that makes
  sense.
- Doc comments say what a thing is for, in plain sentences, and the why goes in the commit message. Don't comment
  what the code already says.
- No new dependencies without a reason in the pull request. Every one is code we ship and have to trust.
- Every word the app shows goes through `t!("key")`, with its English in `locales/en-US/` (see
  [Translations](#translations)). Log lines and test text stay plain English.

## Translations

Nimbra speaks English, German, French, Spanish, Italian, Portuguese (Brazil and Portugal), Albanian, Dutch, Danish, Swedish, Norwegian, Finnish, Polish, Czech, Hungarian, Romanian, Greek, Turkish, Russian, Ukrainian, Japanese, Korean and Chinese (Simplified and Traditional). Each language is a
folder in [`locales/`](locales/), with one [Fluent](https://projectfluent.org) file per part of the app; English
(`en-US`) has every message, and a message a language lacks is shown in English.

<!-- i18n:start -->
| Language | Translated | Coverage |
| --- | --- | --- |
| English (`en-US`) | 2516 of 2516 | 100% |
| Deutsch (`de`) | 2516 of 2516 | 100% |
| Français (`fr`) | 2516 of 2516 | 100% |
| Español (`es`) | 2516 of 2516 | 100% |
| Italiano (`it`) | 2516 of 2516 | 100% |
| Português (Brasil) (`pt-BR`) | 2516 of 2516 | 100% |
| Português (Portugal) (`pt-PT`) | 2516 of 2516 | 100% |
| Shqip (`sq`) | 2516 of 2516 | 100% |
| Nederlands (`nl`) | 2516 of 2516 | 100% |
| Dansk (`da`) | 2516 of 2516 | 100% |
| Svenska (`sv`) | 2516 of 2516 | 100% |
| Norsk bokmål (`nb`) | 2516 of 2516 | 100% |
| Polski (`pl`) | 2516 of 2516 | 100% |
| Čeština (`cs`) | 2516 of 2516 | 100% |
| Türkçe (`tr`) | 2516 of 2516 | 100% |
| Русский (`ru`) | 2516 of 2516 | 100% |
| Українська (`uk`) | 2516 of 2516 | 100% |
| 日本語 (`ja`) | 2516 of 2516 | 100% |
| 한국어 (`ko`) | 2516 of 2516 | 100% |
| 简体中文 (`zh-Hans`) | 2516 of 2516 | 100% |
| 繁體中文 (`zh-Hant`) | 2516 of 2516 | 100% |
| Suomi (`fi`) | 2516 of 2516 | 100% |
| Magyar (`hu`) | 2516 of 2516 | 100% |
| Română (`ro`) | 2516 of 2516 | 100% |
| Ελληνικά (`el`) | 2516 of 2516 | 100% |
<!-- i18n:end -->

- **Changing copy?** Change the English message in `locales/en-US/` in the same pull request. A new message gets a
  key named after its part of the app (`settings-…`, `list-…`), and a comment when its meaning or what `{ $x }` is
  would not be clear to a translator. Counts use Fluent's plural selectors, never `if n == 1`.
- **The words that name the computer** ("this Mac", the Keychain, ⌘) are terms in `locales/<id>/platform/`, one file
  per system: write `this { -device }`, never "this Mac". A sentence that reads differently on each system can choose
  by `{ $os -> [macos] … [windows] … *[linux] … }`.
- **Translating?** Copy the English file you are translating into your language's folder and translate the text
  after each `=`, keeping the keys, the `{ $variables }`, the `{ -terms }` and the selectors' structure. Machine
  translation is a fine first draft; a native speaker's read is what makes it ready. Keep Nimbra's tone: calm, plain,
  short. No em dashes.
- **What is missing?** `scripts/i18n-coverage.py de` lists the messages a language lacks and the ones English no
  longer has; `scripts/i18n-coverage.py` writes the table above.
- **A new language** needs its folder (with the three `platform/` files), a line in `Language` in
  [`src/i18n.rs`](src/i18n.rs), and its id in `CFBundleLocalizations` in `scripts/bundle-macos.sh`, plus a
  translated README in [`docs/readme/`](docs/readme/) listed in that folder's `README.md`.
- **The README** is translated in [`docs/readme/`](docs/readme/), one `README.<id>.md` per language. English is
  the original: a change to `README.md` can land without them, and a translation that falls behind is fixed in a
  later pull request.

`cargo test` checks every language against English: no message English lacks, the same `{ $variables }` in each,
every message drawn without an error on every system, and every key the code draws present in English.

## Testing

Reproduce the bug before you fix it, ideally with a test that fails. Then fix it and watch the same test pass.
Tests run the real code; a copy of the logic inside a test proves nothing about the app.

```sh
cargo test
```

`scripts/coverage.sh` shows which lines the tests reach, file by file (`--html` for a page per file; needs
`cargo install cargo-llvm-cov`). CI runs the tests this way and puts the share of the app's code they reach on each
run's page (`scripts/coverage-summary.py`).

The IMAP and SMTP code, with its live tests against local Dovecot and Mailpit servers, is in
[nimbra-core](https://github.com/nimbra-mail/core); run them there when you change it (its `docs/testing.md` has the
setup).

Never use a real mailbox in a test. Build fixtures with `example.com` addresses. Screenshots for issues, pull requests
and the README use the sample data, never someone's real mail.

## Commit messages

Every commit follows [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/):

```
<type>[optional scope]: <description>

[optional body]

[optional footer(s)]
```

- **Types:** `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`.
- **Description:** lowercase, imperative mood, no period at the end. Say what changes for the user:
  `fix: keep the undo pill from sticking after a snooze`, not `fix: update menus.rs`.
- **Scope** when it makes the area clearer: `feat(snooze): type any time in the calendar`,
  `fix(imap): move archived copies back on unsnooze`.
- **Body** for anything bigger than a one-liner: what changed and why, in plain sentences, after a blank line. When
  a change has several parts, describe each one.
- **Breaking changes** get a `!` after the type or scope and a `BREAKING CHANGE:` footer saying what breaks and what
  to do about it.

Pull requests are squashed when merged, so the pull request title becomes the commit subject on `main`. Write it as a
Conventional Commit too. CI checks it.

## Reporting a bug

Use the bug report form; blank issues are off, and feature ideas go to
[Discussions](https://github.com/nimbra-mail/desktop/discussions). The fastest bug to fix is one with a screen
recording. Include:

- the commit or version (Settings › About shows the version),
- your system (macOS, Windows or Linux) and its version; on Linux also the distribution, the desktop, Wayland or X11,
  and how you installed Nimbra,
- the account type (Gmail, Microsoft, IMAP with the provider, JMAP) and whether you use All inboxes,
- the steps, and how often it happens if it's only sometimes,
- the diagnostics report (Settings › Diagnostics › Copy), which holds a crash too. If Nimbra won't open, its log file
  `nimbra.log` instead: in `~/Library/Logs/Nimbra` on a Mac, `%LOCALAPPDATA%\Nimbra\Cache` on Windows, or
  `~/.cache/nimbra` on Linux.

Leave out real addresses, subjects and message text. Redact screenshots.

## Pull requests

- **Issue first.** Every pull request closes an issue: open one (or find it) before you start, and put
  `Closes #<issue>` in the description. A feature starts as a discussion instead: link the one where it got its yes. Comment on the issue that you're taking it, so two people don't fix the same
  bug.
- **One problem per pull request,** with everything that fix needs: code, tests, docs. Cleanup, refactors and a
  second fix go in their own pull requests.
- **Show that it works.** Under Verification, say how you reproduced the bug and what you saw after the fix, with
  screenshots, or a video for anything about motion or timing. "Tests pass" is not evidence. A change with nothing
  to see still has something to show: the failing test before and the passing one after.
- **Keep it green and mergeable.** CI (format, clippy, tests, the title check) passes, and the branch rebases cleanly
  on `main`.
- **When CI runs.** It runs by itself for collaborators and for everyone in
  [`.github/VOUCHED.td`](.github/VOUCHED.td): people who have had a pull request merged. For anyone else it
  waits until a maintainer adds the `run-ci` label; you don't need to push again. After your first merged pull
  request, the maintainer adds you to the list. Until then, your pull requests carry the `unverified` label, which a maintainer takes off once they're reviewed.
- **Update the docs** a user would read: [the guide](docs/guide.md) or [the keys](docs/keys.md) when behaviour or keys change, and the README only when the front page should say so.
- We don't owe a review or a merge, and a good pull request can still wait. Sometimes your work lands in a different
  shape; you stay on it as a `Co-authored-by:` trailer.

Releases, version bumps and anything posted publicly are the maintainer's job. Don't bump the version or edit
`CHANGELOG.md` in a pull request.

## Releases

Only the maintainer releases, with `./scripts/release <version>`: it builds, signs and notarizes Nimbra and
publishes the disk image as a GitHub Release. Pushing to `main` never releases anything.
[docs/releasing.md](docs/releasing.md) has the whole process.

The maintainer writes `CHANGELOG.md`: each change goes under `## [Unreleased]` as it is merged, in `### New`,
`### Changed` or `### Fixed`, and a release turns that section into `## [x.y.z] - YYYY-MM-DD` and its release notes.
One line per change, in user words (what a person notices, not code). A contributor's line ends with a thanks
linking their GitHub profile: `Thanks, [name](https://github.com/name).` Internal changes and fixes for bugs that
never shipped are left out. That's why commit subjects matter: they're where the changelog starts.

## Working with a coding agent

Using one is fine. Point it at this file and the README first. Check its diff yourself before you open the pull
request: you're the one answering for it. For risky logic (sync, the outbox, encryption, sign-in, races), get a
second review before and after, and reproduce each finding before acting on it. Never let an agent near a real
mailbox or your Keychain while it tests.

Commits and pull requests are yours, not the agent's. Leave out the trailers and links agents add: no
`Co-Authored-By:` for the agent, no session links, no "Generated with" line. The author of each commit is you.

## Licensing of contributions

By submitting a contribution, you agree that it is licensed under the same terms as the project: the GNU General
Public License v3.0 or later ([LICENSE](LICENSE)), with the app store permission in
[APP_STORE_EXCEPTION.md](APP_STORE_EXCEPTION.md). You keep your copyright. There is no contributor license agreement
to sign.
