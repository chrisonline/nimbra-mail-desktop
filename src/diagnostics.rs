//! Settings › Diagnostics: a report of how Nimbra is doing, for someone helping with a
//! problem (syncing an account just added, most often). It is made on this computer and
//! goes nowhere by itself: the user sees all of it, then copies it or sends it to support
//! from their own account, as an attachment of a message they can still change.
//!
//! What it holds: the versions, each account by kind (never its address), how far each
//! account's mail has come down, and the last lines of the debug log (`logging`). Before
//! it is shown, anything in it that looks like an address, a token or a password is hidden
//! (`redact`), and the home folder is written `~`.
//!
//! What the app knows is read once into `Facts`, from which both the page (Settings ›
//! Diagnostics) and the report's text (`Facts::text`) are made.

use super::*;
use nimbra_core::accounts::Kind;
use nimbra_core::mailstore::{Progress, Stalled};

/// Where a report is sent.
pub(super) const SUPPORT: &str = "info@nimbra.me";
/// The report's file name, attached to the message.
const FILE_NAME: &str = "nimbra-diagnostics.txt";
/// How many of the log's last lines go in.
const LOG_LINES: usize = 400;

/// What the report says of the app when it was made: the versions, the mailbox shown and
/// each account, never an address.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Facts {
    pub(super) version: String,
    /// The system's name ("macOS") and its version.
    pub(super) system: String,
    pub(super) system_version: String,
    /// When it was made, on this computer's clock (the log's too).
    pub(super) made_at: chrono::DateTime<chrono::Local>,
    /// The mailbox shown, by its place (never a label's name), and whether it is every
    /// account's.
    pub(super) mailbox: String,
    pub(super) every: bool,
    pub(super) state: MailboxState,
    /// The first load waiting on a server that asked it to: how many times, and how long
    /// ago the first and last were, in seconds.
    pub(super) busy: Option<(u32, u64, u64)>,
    pub(super) accounts: Vec<AccountFacts>,
}

/// Where the mailbox shown is.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum MailboxState {
    Sample,
    SignedOut,
    SigningIn,
    Loading,
    Loaded,
    Failed(String),
}

/// One account, as the report has it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct AccountFacts {
    pub(super) kind: AccountKind,
    /// The account shown.
    pub(super) shown: bool,
    /// How far its mail has come down to this computer; `None` before it starts.
    pub(super) fill: Option<Fill>,
    /// What waits to go out and why it has not, in order (none: nothing waits).
    pub(super) waiting: Vec<Waiting>,
}

/// An account's kind: its address never goes in a report.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum AccountKind {
    Gmail,
    Microsoft,
    Jmap,
    Proton,
    Imap,
    /// Gmail over IMAP, with an app password.
    GmailImap,
}

impl AccountKind {
    pub(super) fn of(account: &nimbra_core::settings::AccountRef) -> AccountKind {
        match account.kind() {
            Kind::Gmail => AccountKind::Gmail,
            Kind::Microsoft => AccountKind::Microsoft,
            Kind::Jmap => AccountKind::Jmap,
            Kind::Proton => AccountKind::Proton,
            Kind::Imap if account.servers.as_ref().is_some_and(|s| s.is_gmail()) => {
                AccountKind::GmailImap
            }
            Kind::Imap => AccountKind::Imap,
        }
    }

    /// Its name, the same in every language.
    pub(super) fn name(self) -> &'static str {
        match self {
            AccountKind::Gmail => "Gmail",
            AccountKind::Microsoft => "Microsoft",
            AccountKind::Jmap => "JMAP",
            AccountKind::Proton => "Proton",
            AccountKind::Imap => "IMAP",
            AccountKind::GmailImap => "Gmail over IMAP (app password)",
        }
    }
}

/// How far an account's mail has come down.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Fill {
    pub(super) state: FillState,
    pub(super) threads: u64,
    /// The oldest mail kept without a gap.
    pub(super) oldest_ms: Option<i64>,
    /// Why its last step failed, when it did.
    pub(super) stalled: Option<Stalled>,
}

impl Fill {
    pub(super) fn of(progress: &Progress) -> Fill {
        Fill {
            state: FillState::of(progress),
            threads: progress.threads,
            oldest_ms: progress.oldest_ms,
            stalled: progress.stalled,
        }
    }
}

/// Where the fill is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum FillState {
    AllKept,
    Paused,
    Downloading,
    Stopped,
}

impl FillState {
    fn of(progress: &Progress) -> FillState {
        if progress.done {
            FillState::AllKept
        } else if progress.paused {
            FillState::Paused
        } else if progress.running {
            FillState::Downloading
        } else {
            FillState::Stopped
        }
    }

    fn text(self) -> &'static str {
        match self {
            FillState::AllKept => "all kept",
            FillState::Paused => "paused",
            FillState::Downloading => "downloading",
            FillState::Stopped => "stopped",
        }
    }
}

/// One part of what waits to go out for an account.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Waiting {
    /// The shown account's changes and messages.
    Here { changes: usize, messages: usize },
    /// The app shows the account offline.
    Offline,
    /// Another account's changes, counted.
    Changes(usize),
    /// Another account's changes, not counted.
    SomeChanges,
    /// Catch-ups that stopped at the same change, in a row.
    Stopped(u32),
    /// What the last catch-up said (the debug log's words).
    LastTry(String),
}

impl Waiting {
    fn text(&self) -> String {
        match self {
            Waiting::Here { changes, messages } => {
                format!("{changes} changes and {messages} messages")
            }
            Waiting::Offline => "shown as offline".into(),
            Waiting::Changes(changes) => format!("{changes} changes"),
            Waiting::SomeChanges => "changes".into(),
            Waiting::Stopped(tries) => format!("stopped {tries} times in a row"),
            Waiting::LastTry(said) => format!("last try: {said}"),
        }
    }
}

impl Facts {
    /// The report's first part, in English for support (the log follows it, `report`).
    pub(super) fn text(&self) -> String {
        let mut out = format!(
            "Nimbra {} · {} {}\n",
            self.version, self.system, self.system_version
        );
        let shown = match &self.state {
            MailboxState::Sample => "sample mail".to_string(),
            MailboxState::SignedOut => "signed out".into(),
            MailboxState::SigningIn => "signing in".into(),
            MailboxState::Loading => "loading".into(),
            MailboxState::Loaded => "loaded".into(),
            MailboxState::Failed(why) => format!("failed ({why})"),
        };
        let whose = if self.every { ", every account's" } else { "" };
        out.push_str(&format!(
            "Made at {} (the log's times are this computer's too)\n",
            self.made_at.format("%H:%M:%S")
        ));
        out.push_str(&format!("Mailbox shown: {}{whose}, {shown}", self.mailbox));
        if let Some((tries, first, last)) = self.busy {
            out.push_str(&format!(
                "; waited on the server {tries} times, first {first} s ago, last {last} s ago"
            ));
        }
        out.push_str("\n\nAccounts\n");
        if self.accounts.is_empty() {
            out.push_str("  none\n");
        }
        for (i, account) in self.accounts.iter().enumerate() {
            let shown = if account.shown { ", shown" } else { "" };
            out.push_str(&format!("  {}. {}{shown}\n", i + 1, account.kind.name()));
            let fill = match &account.fill {
                None => "not started yet".to_string(),
                Some(fill) => {
                    let back = fill
                        .oldest_ms
                        .and_then(chrono::DateTime::from_timestamp_millis)
                        .map(|oldest| format!(", back to {}", oldest.format("%Y-%m")))
                        .unwrap_or_default();
                    let error = fill
                        .stalled
                        .map(|stalled| format!(", last error: {stalled:?}"))
                        .unwrap_or_default();
                    format!(
                        "{}, {} threads{back}{error}",
                        fill.state.text(),
                        fill.threads
                    )
                }
            };
            out.push_str(&format!("     Mail on this computer: {fill}\n"));
            if !account.waiting.is_empty() {
                let parts: Vec<String> = account.waiting.iter().map(Waiting::text).collect();
                out.push_str(&format!("     Waiting to go out: {}\n", parts.join("; ")));
            }
        }
        out
    }

    /// The screenshot state's (`NIMBRA_SCREEN=settings-diagnostics`): an account in each
    /// look, all kept, downloading, paused with an error, and with changes waiting.
    pub(super) fn sample() -> Facts {
        let month = |year, month| {
            chrono::NaiveDate::from_ymd_opt(year, month, 15)
                .and_then(|day| day.and_hms_opt(12, 0, 0))
                .map(|noon| noon.and_utc().timestamp_millis())
        };
        Facts {
            version: env!("CARGO_PKG_VERSION").into(),
            system: crate::usage::system_name().into(),
            system_version: crate::usage::system_version(),
            made_at: chrono::Local::now(),
            mailbox: "Inbox".into(),
            every: false,
            state: MailboxState::Loaded,
            busy: None,
            accounts: vec![
                AccountFacts {
                    kind: AccountKind::Gmail,
                    shown: true,
                    fill: Some(Fill {
                        state: FillState::AllKept,
                        threads: 2841,
                        oldest_ms: month(2025, 12),
                        stalled: None,
                    }),
                    waiting: Vec::new(),
                },
                AccountFacts {
                    kind: AccountKind::Microsoft,
                    shown: false,
                    fill: Some(Fill {
                        state: FillState::Downloading,
                        threads: 1204,
                        oldest_ms: month(2026, 9),
                        stalled: None,
                    }),
                    waiting: Vec::new(),
                },
                AccountFacts {
                    kind: AccountKind::Imap,
                    shown: false,
                    fill: Some(Fill {
                        state: FillState::Paused,
                        threads: 318,
                        oldest_ms: month(2026, 11),
                        stalled: Some(Stalled::NoAnswer),
                    }),
                    waiting: Vec::new(),
                },
                AccountFacts {
                    kind: AccountKind::Jmap,
                    shown: false,
                    fill: Some(Fill {
                        state: FillState::AllKept,
                        threads: 96,
                        oldest_ms: month(2026, 6),
                        stalled: None,
                    }),
                    waiting: vec![Waiting::Changes(3), Waiting::Stopped(2)],
                },
                AccountFacts {
                    kind: AccountKind::GmailImap,
                    shown: false,
                    fill: None,
                    waiting: Vec::new(),
                },
            ],
        }
    }
}

impl Nimbra {
    /// What the app knows now, for the report and the page. The log is read apart
    /// (`log_tail`), off the main thread.
    pub(super) fn diagnostics_facts(&self) -> Facts {
        let state = match &self.status {
            Status::Demo => MailboxState::Sample,
            Status::SignedOut => MailboxState::SignedOut,
            Status::SigningIn => MailboxState::SigningIn,
            Status::Loading => MailboxState::Loading,
            Status::Ready => MailboxState::Loaded,
            Status::Failed(why) => MailboxState::Failed(why.to_string()),
        };
        Facts {
            version: env!("CARGO_PKG_VERSION").into(),
            system: crate::usage::system_name().into(),
            system_version: crate::usage::system_version(),
            made_at: chrono::Local::now(),
            // Which mailbox, never a label's name (only its place in the list).
            mailbox: format!("{:?}", self.mailbox.base()),
            every: self.mailbox.is_every(),
            state,
            busy: self.busy_since.map(|(since, last)| {
                (
                    self.busy_tries,
                    since.elapsed().as_secs(),
                    last.elapsed().as_secs(),
                )
            }),
            accounts: self
                .settings
                .accounts
                .iter()
                .map(|account| AccountFacts {
                    kind: AccountKind::of(account),
                    shown: account.id == self.settings.active,
                    fill: self
                        .fills
                        .get(&account.id)
                        .map(|fill| Fill::of(&fill.progress())),
                    waiting: self.diagnostics_waiting(&account.id),
                })
                .collect(),
        }
    }

    /// What waits to go out for an account and why it has not, when anything does: a
    /// stuck catch-up shows "offline" while the server answers.
    fn diagnostics_waiting(&self, account: &str) -> Vec<Waiting> {
        let mut parts = Vec::new();
        if account == self.account_id {
            let changes = self.outbox.changes.len();
            let messages = self.waiting_mail().count();
            if changes > 0 || messages > 0 {
                parts.push(Waiting::Here { changes, messages });
            }
            if self.offline {
                parts.push(Waiting::Offline);
            }
        } else if let Some(waiting) = self.away_queue.get(account) {
            parts.push(Waiting::Changes(waiting.changes));
        } else if self.away_waiting.contains(account) {
            parts.push(Waiting::SomeChanges);
        }
        if let Some(stuck) = self.stuck.get(account).filter(|stuck| stuck.tries() > 0) {
            parts.push(Waiting::Stopped(stuck.tries()));
        }
        if let Some(said) = self.catch_up_said.get(account) {
            parts.push(Waiting::LastTry(said.clone()));
        }
        parts
    }

    /// Settings › Diagnostics › Email to support: a new message to `SUPPORT` with `report`
    /// attached, in the main window, for the user to add to and send. Never sent by itself.
    /// The reason when it cannot be written now. The caller brings the main window forward
    /// after (`show_main`): its window cannot be reached while this updates the app.
    pub(super) fn email_diagnostics(
        &mut self,
        report: String,
        cx: &mut Context<Self>,
    ) -> Result<(), SharedString> {
        if self.settings.accounts.is_empty() {
            return Err(t!("app-diagnostics-no-account"));
        }
        if self.compose.is_some() {
            return Err(t!("app-diagnostics-composing"));
        }
        // The subject stays in English, for support to find the messages by.
        let link = format!(
            "mailto:{SUPPORT}?subject={}&body={}",
            percent("Nimbra diagnostics"),
            percent(&t!("app-diagnostics-body"))
        );
        self.open_mailto(&link, None, None, cx);
        let Some(composer) = &mut self.compose else {
            return Err(t!("app-diagnostics-not-opened"));
        };
        composer.files.push(mail::OutgoingFile {
            name: FILE_NAME.into(),
            mime: "text/plain".into(),
            bytes: report.into_bytes(),
        });
        cx.notify();
        Ok(())
    }
}

/// Brings the main window forward, the composer in it. Not while the app is updating.
pub(super) fn show_main(cx: &mut App) {
    crate::show_main_window(cx);
    if let Some(main) = crate::main_window(cx) {
        main.update(cx, |_, window, _| window.activate_window())
            .ok();
    }
}

/// An account as the report names it: its kind, never its address.
pub(super) fn kind_of(account: &nimbra_core::settings::AccountRef) -> &'static str {
    AccountKind::of(account).name()
}

/// A report made: its text, as it is copied and sent, and the log's lines in it to show.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Report {
    pub(super) text: String,
    pub(super) log: Log,
}

/// The debug log's last lines, `redact`ed, or why there are none.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Log {
    NoFile,
    Empty,
    Lines(Vec<String>),
}

impl Log {
    /// As the report writes it, under "Log".
    fn text(&self) -> String {
        match self {
            Log::NoFile => "  no log on this system\n".into(),
            Log::Empty => "  empty\n".into(),
            Log::Lines(lines) => lines.iter().map(|line| format!("  {line}\n")).collect(),
        }
    }
}

/// A log line split for the page: the time it was printed (`logging` writes each line
/// after it), and what was printed. No time on a line that has none.
pub(super) fn log_line(line: &str) -> (Option<&str>, &str) {
    let stamp = line.as_bytes().get(..9).is_some_and(|head| {
        head.iter().enumerate().all(|(i, b)| match i {
            2 | 5 => *b == b':',
            8 => *b == b' ',
            _ => b.is_ascii_digit(),
        })
    });
    if stamp {
        (Some(&line[..8]), &line[9..])
    } else {
        (None, line)
    }
}

/// The whole report: `summary` (`Facts::text`), then the log's last lines, all of it
/// `redact`ed. Blocking (reads the log): off the main thread.
pub(super) fn report(summary: &str) -> Report {
    report_of(summary, log_tail(), &home())
}

/// The screenshot state's report: `summary`, then a few lines such as a log has.
pub(super) fn sample_report(summary: &str) -> Report {
    let lines = [
        "09:40:58 nimbra: started, version 1.6.2",
        "09:40:59 nimbra: opened the mail kept on this computer in 84 ms",
        "09:41:01 nimbra: listed Inbox (50 of 2841 conversations) in 312 ms",
        "09:41:03 nimbra: downloading Microsoft mail, 1204 conversations so far",
        "09:41:05 nimbra: IMAP server did not answer, trying again in 30 s",
        "09:41:07 nimbra: 3 changes wait to go out for JMAP",
    ];
    report_of(
        summary,
        Log::Lines(lines.iter().map(|line| line.to_string()).collect()),
        "",
    )
}

/// `text` with what must not leave the computer hidden (`redact`), as the report has it:
/// for what the page shows of the app's own words (why a load failed).
pub(super) fn hidden(text: &str) -> String {
    redact(text, &home())
}

/// The home folder, written `~` in a report.
fn home() -> String {
    std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_default()
}

/// `report` with the log read: the text is redacted as one, and the lines shown each as
/// they are in it.
fn report_of(summary: &str, log: Log, home: &str) -> Report {
    let text = redact(&format!("{summary}\nLog\n{}", log.text()), home);
    let log = match log {
        Log::Lines(lines) => Log::Lines(
            redact(&lines.join("\n"), home)
                .lines()
                .map(str::to_string)
                .collect(),
        ),
        other => other,
    };
    Report { text, log }
}

/// The debug log's last `LOG_LINES` lines, with the file before it when the current one is
/// short; or why there is none.
fn log_tail() -> Log {
    let Some(path) = crate::logging::file() else {
        return Log::NoFile;
    };
    let read = |path: &std::path::Path| std::fs::read_to_string(path).unwrap_or_default();
    let mut text = read(&path);
    if text.lines().count() < LOG_LINES {
        text = read(&path.with_extension("old.log")) + &text;
    }
    if text.trim().is_empty() {
        return Log::Empty;
    }
    let lines: Vec<&str> = text.lines().collect();
    Log::Lines(
        lines[lines.len().saturating_sub(LOG_LINES)..]
            .iter()
            .map(|line| line.to_string())
            .collect(),
    )
}

/// `text` with what must not leave the computer hidden: addresses (`[address]`), what
/// follows a word such as password or token (`[hidden]`), long runs of letters and digits
/// such as a token (`[hidden]`), and the home folder (`~`).
pub(super) fn redact(text: &str, home: &str) -> String {
    let text = if home.len() > 1 {
        text.replace(home, "~")
    } else {
        text.to_string()
    };
    let mut out = String::with_capacity(text.len());
    let mut hide_next = false;
    for piece in text.split_inclusive(|c: char| c.is_whitespace()) {
        let word = piece.trim_end();
        let space = &piece[word.len()..];
        if hide_next && !word.is_empty() {
            // "Authorization: Bearer abc" hides both.
            hide_next = hide_after_secret_word(word).1;
            out.push_str("[hidden]");
            out.push_str(space);
            continue;
        }
        let (named, said) = hide_after_secret_word(word);
        if said {
            out.push_str(&named);
            // "token: abc" hides "abc"; "token=abc" was hidden in place.
            hide_next = named.ends_with(':') || named.ends_with('=') || !named.contains(['=', ':']);
            out.push_str(space);
            continue;
        }
        out.push_str(&hide_in_word(word));
        out.push_str(space);
    }
    out
}

/// Words whose next value is a secret.
const SECRET_WORDS: [&str; 7] = [
    "password",
    "passwd",
    "token",
    "secret",
    "bearer",
    "authorization",
    "apikey",
];

/// `word` is a secret's name (`token`, `password=…`, `Bearer`): with what follows `=` or
/// `:` in it hidden, and true. Otherwise the word as it is, and false.
fn hide_after_secret_word(word: &str) -> (String, bool) {
    let lower = word.to_ascii_lowercase();
    let name_end = lower.find(['=', ':']).unwrap_or(lower.len());
    // Only the word itself, perhaps quoted: "password)," in a sentence is no secret's name.
    let name = lower[..name_end].trim_matches(['"', '\'']);
    if name_end == lower.len() && word.ends_with(|c: char| !c.is_ascii_alphanumeric()) {
        return (word.to_string(), false);
    }
    let name = name.rsplit(['_', '-', '.']).next().unwrap_or(name);
    if !SECRET_WORDS.contains(&name) && name != "access_token" {
        return (word.to_string(), false);
    }
    match word[name_end..].char_indices().nth(1) {
        Some((at, _)) => (format!("{}[hidden]", &word[..name_end + at]), true),
        None => (word.to_string(), true),
    }
}

/// One word with an address or a long token in it hidden.
fn hide_in_word(word: &str) -> String {
    // An address: something@something.something, with whatever wraps it kept.
    if let Some(at) = word.find('@') {
        let local = |c: char| c.is_ascii_alphanumeric() || "._%+-'".contains(c);
        let domain = |c: char| c.is_ascii_alphanumeric() || ".-".contains(c);
        let start = word[..at]
            .char_indices()
            .rev()
            .take_while(|(_, c)| local(*c))
            .last()
            .map(|(i, _)| i);
        let end = word[at + 1..]
            .char_indices()
            .take_while(|(_, c)| domain(*c))
            .last()
            .map(|(i, c)| at + 1 + i + c.len_utf8());
        if let (Some(start), Some(end)) = (start, end)
            && word[at + 1..end].trim_end_matches('.').contains('.')
        {
            let end = at + 1 + word[at + 1..end].trim_end_matches('.').len();
            return format!("{}[address]{}", &word[..start], hide_in_word(&word[end..]));
        }
    }
    // A token: 32 or more letters, digits and `-_+=/` in a row, with letters and digits.
    let tokenish = |c: char| c.is_ascii_alphanumeric() || "-_+=/".contains(c);
    let mut out = String::with_capacity(word.len());
    let mut run = String::new();
    let flush = |run: &mut String, out: &mut String| {
        let long = run.len() >= 32
            && run.chars().any(|c| c.is_ascii_digit())
            && run.chars().any(|c| c.is_ascii_alphabetic())
            && !run.contains("//");
        if long && run.matches('/').count() < 2 {
            out.push_str("[hidden]");
        } else {
            out.push_str(run);
        }
        run.clear();
    };
    for c in word.chars() {
        if tokenish(c) {
            run.push(c);
        } else {
            flush(&mut run, &mut out);
            out.push(c);
        }
    }
    flush(&mut run, &mut out);
    out
}

/// `text` written for a `mailto:` link.
fn percent(text: &str) -> String {
    url::form_urlencoded::byte_serialize(text.as_bytes())
        .collect::<String>()
        .replace('+', "%20")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_hidden_with_what_wraps_them_kept() {
        assert_eq!(
            redact("signed in as john.smith+x@mail.example.com.", ""),
            "signed in as [address]."
        );
        assert_eq!(
            redact("to <ann@x.org>, bob@y.co", ""),
            "to <[address]>, [address]"
        );
        // Not an address: no dot after the @.
        assert_eq!(redact("@here and a@b", ""), "@here and a@b");
    }

    #[test]
    fn secrets_and_tokens_are_hidden() {
        assert_eq!(redact("password: hunter2 ok", ""), "password: [hidden] ok");
        assert_eq!(redact("access_token=abc123&x", ""), "access_token=[hidden]");
        assert_eq!(
            redact("Authorization: Bearer abc", ""),
            "Authorization: [hidden] [hidden]"
        );
        assert_eq!(
            redact("id ya29a0AfB_byC8xRk2v1Qn7mZ3pLs9TtWw4Ee5Yy6Uu", ""),
            "id [hidden]"
        );
        // The word in a sentence is no secret's name.
        assert_eq!(
            redact("Gmail over IMAP (app password), shown", ""),
            "Gmail over IMAP (app password), shown"
        );
        // Words, versions and paths stay.
        assert_eq!(
            redact("indexed Inbox (300 of 412 messages) in 840 ms", ""),
            "indexed Inbox (300 of 412 messages) in 840 ms"
        );
        assert_eq!(
            redact("https://nimbra.me/releases/latest.json", ""),
            "https://nimbra.me/releases/latest.json"
        );
    }

    #[test]
    fn the_home_folder_is_written_as_a_tilde() {
        assert_eq!(
            redact("could not save /Users/ann/Library/x", "/Users/ann"),
            "could not save ~/Library/x"
        );
    }

    #[test]
    fn the_mailto_text_is_encoded() {
        assert_eq!(percent("a b\n&c"), "a%20b%0A%26c");
    }

    fn progress(done: bool, paused: bool, running: bool) -> Progress {
        Progress {
            done,
            paused,
            running,
            ..Default::default()
        }
    }

    #[test]
    fn a_fill_is_all_kept_paused_downloading_or_stopped() {
        let state = |p: Progress| Fill::of(&p).state;
        assert_eq!(state(progress(true, true, true)), FillState::AllKept);
        assert_eq!(state(progress(false, true, true)), FillState::Paused);
        assert_eq!(state(progress(false, false, true)), FillState::Downloading);
        assert_eq!(state(progress(false, false, false)), FillState::Stopped);
        let fill = Fill::of(&Progress {
            threads: 12,
            oldest_ms: Some(1_742_000_000_000),
            stalled: Some(Stalled::DailyLimit),
            ..progress(false, false, true)
        });
        assert_eq!(
            fill,
            Fill {
                state: FillState::Downloading,
                threads: 12,
                oldest_ms: Some(1_742_000_000_000),
                stalled: Some(Stalled::DailyLimit),
            }
        );
    }

    /// Every part of the report's first part, as it has always been written.
    #[test]
    fn the_report_text_is_written_as_before() {
        use chrono::TimeZone;
        let made_at = chrono::Local
            .with_ymd_and_hms(2026, 12, 22, 9, 41, 7)
            .single()
            .expect("a time");
        let mut facts = Facts {
            version: "1.6.2".into(),
            system: "macOS".into(),
            system_version: "26.2".into(),
            made_at,
            mailbox: "Inbox".into(),
            every: true,
            state: MailboxState::Failed("no answer".into()),
            busy: Some((3, 40, 2)),
            accounts: vec![
                AccountFacts {
                    kind: AccountKind::Gmail,
                    shown: true,
                    fill: Some(Fill {
                        state: FillState::AllKept,
                        threads: 2841,
                        // Mid-March 2025, far from a month's edge in any time zone.
                        oldest_ms: Some(1_742_000_000_000),
                        stalled: None,
                    }),
                    waiting: vec![
                        Waiting::Here {
                            changes: 2,
                            messages: 1,
                        },
                        Waiting::Offline,
                        Waiting::Stopped(4),
                        Waiting::LastTry("still offline: no route".into()),
                    ],
                },
                AccountFacts {
                    kind: AccountKind::GmailImap,
                    shown: false,
                    fill: Some(Fill {
                        state: FillState::Paused,
                        threads: 7,
                        oldest_ms: None,
                        stalled: Some(Stalled::NoAnswer),
                    }),
                    waiting: vec![Waiting::Changes(5)],
                },
                AccountFacts {
                    kind: AccountKind::Jmap,
                    shown: false,
                    fill: None,
                    waiting: vec![Waiting::SomeChanges],
                },
                AccountFacts {
                    kind: AccountKind::Microsoft,
                    shown: false,
                    fill: Some(Fill {
                        state: FillState::Downloading,
                        threads: 0,
                        oldest_ms: None,
                        stalled: None,
                    }),
                    waiting: Vec::new(),
                },
                AccountFacts {
                    kind: AccountKind::Imap,
                    shown: false,
                    fill: Some(Fill {
                        state: FillState::Stopped,
                        threads: 1,
                        oldest_ms: None,
                        stalled: Some(Stalled::SignedOut),
                    }),
                    waiting: Vec::new(),
                },
            ],
        };
        assert_eq!(
            facts.text(),
            "Nimbra 1.6.2 · macOS 26.2\n\
             Made at 09:41:07 (the log's times are this computer's too)\n\
             Mailbox shown: Inbox, every account's, failed (no answer); waited on the server 3 \
             times, first 40 s ago, last 2 s ago\n\
             \n\
             Accounts\n  \
             1. Gmail, shown\n     \
             Mail on this computer: all kept, 2841 threads, back to 2025-03\n     \
             Waiting to go out: 2 changes and 1 messages; shown as offline; stopped 4 times in \
             a row; last try: still offline: no route\n  \
             2. Gmail over IMAP (app password)\n     \
             Mail on this computer: paused, 7 threads, last error: NoAnswer\n     \
             Waiting to go out: 5 changes\n  \
             3. JMAP\n     \
             Mail on this computer: not started yet\n     \
             Waiting to go out: changes\n  \
             4. Microsoft\n     \
             Mail on this computer: downloading, 0 threads\n  \
             5. IMAP\n     \
             Mail on this computer: stopped, 1 threads, last error: SignedOut\n"
        );
        let states = [
            (MailboxState::Sample, "sample mail"),
            (MailboxState::SignedOut, "signed out"),
            (MailboxState::SigningIn, "signing in"),
            (MailboxState::Loading, "loading"),
            (MailboxState::Loaded, "loaded"),
        ];
        facts.accounts.clear();
        (facts.every, facts.busy) = (false, None);
        for (state, words) in states {
            facts.state = state;
            assert_eq!(
                facts.text(),
                format!(
                    "Nimbra 1.6.2 · macOS 26.2\n\
                     Made at 09:41:07 (the log's times are this computer's too)\n\
                     Mailbox shown: Inbox, {words}\n\nAccounts\n  none\n"
                )
            );
        }
    }

    #[test]
    fn the_report_is_the_summary_then_the_log_redacted_as_one() {
        let summary = "Nimbra 1.6.2 · Linux\n";
        let log = Log::Lines(vec![
            "09:41:07 nimbra: signed in as ann@x.org".into(),
            "09:41:08 token: abc".into(),
        ]);
        let report = report_of(summary, log, "/home/ann");
        assert_eq!(
            report.text,
            "Nimbra 1.6.2 · Linux\n\nLog\n  09:41:07 nimbra: signed in as [address]\n  \
             09:41:08 token: [hidden]\n"
        );
        assert_eq!(
            report.log,
            Log::Lines(vec![
                "09:41:07 nimbra: signed in as [address]".into(),
                "09:41:08 token: [hidden]".into(),
            ])
        );
        assert_eq!(
            report_of(summary, Log::NoFile, "").text,
            "Nimbra 1.6.2 · Linux\n\nLog\n  no log on this system\n"
        );
        assert_eq!(
            report_of(summary, Log::Empty, "").text,
            "Nimbra 1.6.2 · Linux\n\nLog\n  empty\n"
        );
    }

    #[test]
    fn a_log_line_is_its_time_and_what_was_printed() {
        assert_eq!(
            log_line("09:41:07 nimbra: listed Inbox"),
            (Some("09:41:07"), "nimbra: listed Inbox")
        );
        assert_eq!(log_line("  at main.rs:12"), (None, "  at main.rs:12"));
        assert_eq!(log_line("09:41"), (None, "09:41"));
        assert_eq!(log_line("09:41:07"), (None, "09:41:07"));
    }

    /// The app's state read into `Facts` and written gives the text the report had before
    /// (`summary_before`, the old way, kept here to compare with).
    #[test]
    fn the_app_state_reads_into_the_same_text_as_before() {
        use super::super::app_tests::launched_with;
        use nimbra_core::testing::Fake;
        let mut app = gpui::TestAppContext::single();
        let (_one, ids, nimbra, cx) = launched_with(
            &mut app,
            &[Fake::new("me@example.com"), Fake::new("you@example.org")],
        );
        nimbra.update(cx, |n, _| {
            let half = std::time::Duration::from_millis(500);
            let now = std::time::Instant::now();
            n.busy_since = Some((
                now - std::time::Duration::from_secs(40) - half,
                now - std::time::Duration::from_secs(2) - half,
            ));
            n.busy_tries = 3;
            n.offline = true;
            n.catch_up_said
                .insert(ids[0].clone(), "still offline: no route".into());
            n.away_queue.insert(
                ids[1].clone(),
                queue::Waiting {
                    changes: 2,
                    kinds: Vec::new(),
                },
            );
            for status in [
                Status::Ready,
                Status::Failed("no answer".into()),
                Status::Demo,
                Status::Loading,
            ] {
                n.status = status;
                let facts = n.diagnostics_facts();
                assert_eq!(facts.text(), summary_before(n, facts.made_at));
                assert!(!facts.text().contains("example"));
            }
            n.away_queue.clear();
            n.away_waiting.insert(ids[1].clone());
            let facts = n.diagnostics_facts();
            assert_eq!(facts.text(), summary_before(n, facts.made_at));
        });
    }

    /// The report's first part as it was written straight from the app's state, before
    /// `Facts`.
    fn summary_before(n: &Nimbra, now: chrono::DateTime<chrono::Local>) -> String {
        let mut out = format!(
            "Nimbra {} · {} {}\n",
            env!("CARGO_PKG_VERSION"),
            crate::usage::system_name(),
            crate::usage::system_version()
        );
        let shown = match &n.status {
            Status::Demo => "sample mail".to_string(),
            Status::SignedOut => "signed out".into(),
            Status::SigningIn => "signing in".into(),
            Status::Loading => "loading".into(),
            Status::Ready => "loaded".into(),
            Status::Failed(why) => format!("failed ({why})"),
        };
        let whose = if n.mailbox.is_every() {
            ", every account's"
        } else {
            ""
        };
        out.push_str(&format!(
            "Made at {} (the log's times are this computer's too)\n",
            now.format("%H:%M:%S")
        ));
        out.push_str(&format!(
            "Mailbox shown: {:?}{whose}, {shown}",
            n.mailbox.base()
        ));
        if let Some((since, last)) = n.busy_since {
            out.push_str(&format!(
                "; waited on the server {} times, first {} s ago, last {} s ago",
                n.busy_tries,
                since.elapsed().as_secs(),
                last.elapsed().as_secs()
            ));
        }
        out.push_str("\n\nAccounts\n");
        if n.settings.accounts.is_empty() {
            out.push_str("  none\n");
        }
        for (i, account) in n.settings.accounts.iter().enumerate() {
            let shown = if account.id == n.settings.active {
                ", shown"
            } else {
                ""
            };
            out.push_str(&format!("  {}. {}{shown}\n", i + 1, kind_of(account)));
            let fill = match n.fills.get(&account.id).map(|fill| fill.progress()) {
                None => "not started yet".to_string(),
                Some(p) => {
                    let state = if p.done {
                        "all kept"
                    } else if p.paused {
                        "paused"
                    } else if p.running {
                        "downloading"
                    } else {
                        "stopped"
                    };
                    let back = p
                        .oldest_ms
                        .and_then(chrono::DateTime::from_timestamp_millis)
                        .map(|oldest| format!(", back to {}", oldest.format("%Y-%m")))
                        .unwrap_or_default();
                    let error = p
                        .stalled
                        .map(|stalled| format!(", last error: {stalled:?}"))
                        .unwrap_or_default();
                    format!("{state}, {} threads{back}{error}", p.threads)
                }
            };
            out.push_str(&format!("     Mail on this computer: {fill}\n"));
            let mut parts = Vec::new();
            if account.id == n.account_id {
                let changes = n.outbox.changes.len();
                let messages = n.waiting_mail().count();
                if changes > 0 || messages > 0 {
                    parts.push(format!("{changes} changes and {messages} messages"));
                }
                if n.offline {
                    parts.push("shown as offline".into());
                }
            } else if let Some(waiting) = n.away_queue.get(&account.id) {
                parts.push(format!("{} changes", waiting.changes));
            } else if n.away_waiting.contains(&account.id) {
                parts.push("changes".into());
            }
            if let Some(stuck) = n.stuck.get(&account.id).filter(|stuck| stuck.tries() > 0) {
                parts.push(format!("stopped {} times in a row", stuck.tries()));
            }
            if let Some(said) = n.catch_up_said.get(&account.id) {
                parts.push(format!("last try: {said}"));
            }
            if !parts.is_empty() {
                out.push_str(&format!("     Waiting to go out: {}\n", parts.join("; ")));
            }
        }
        out
    }
}
