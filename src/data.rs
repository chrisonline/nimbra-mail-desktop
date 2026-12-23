use std::ops::{Deref, DerefMut};

use gpui::SharedString;

use crate::rich::{self, Block};
use crate::theme::{Accent, Tone};
use crate::{mail, openpgp, smime};

// The stored rows are the engine's: both apps list and keep the same ones.
pub use nimbra_core::listing::{Earlier, Header, Row, Shared};

/// A list row as the Mac draws it: the engine's `Row` (what is stored), with its avatar,
/// time label and what the sample data shows beside it.
#[derive(Clone, Default)]
pub struct Mail {
    /// Shared between the lists that hold it (the open mailbox, the cached ones, an
    /// account's left aside), so keeping a list copies no text; its own copy is made when
    /// one of them changes it.
    pub row: Shared<Row>,
    pub initials: SharedString,
    pub tone: Tone,
    pub time: SharedString,
    /// How old it is: the list group it is shown under.
    pub age: crate::when::Age,
    pub tag: Option<(SharedString, Accent)>,
    /// AI summary. Empty when there is none (real mail has none yet).
    pub brief: SharedString,
    /// The demo hero thread shows action items and attachments.
    pub rich: bool,
    /// The sample data's earlier messages: their avatar colour and time label, which real
    /// mail takes from the sender and the date.
    pub sample: Vec<(Tone, &'static str)>,
}

impl Deref for Mail {
    type Target = Row;
    fn deref(&self) -> &Row {
        &self.row
    }
}

impl DerefMut for Mail {
    fn deref_mut(&mut self) -> &mut Row {
        &mut self.row
    }
}

impl AsRef<Row> for Mail {
    fn as_ref(&self) -> &Row {
        &self.row
    }
}

impl AsMut<Row> for Mail {
    fn as_mut(&mut self) -> &mut Row {
        &mut self.row
    }
}

impl From<Row> for Mail {
    /// A stored or fresh row, with its avatar and the time label for today.
    fn from(row: Row) -> Self {
        let (time, age) = format_time(row.timestamp_ms);
        Mail {
            initials: initials(&row.sender).into(),
            tone: tone_for(&row.sender),
            time: time.into(),
            age,
            row: row.into(),
            ..Mail::default()
        }
    }
}

impl Mail {
    /// Whether this is the sample data's draft, listed in Drafts (and nowhere else) when
    /// the app shows the sample data.
    pub fn is_sample_draft(&self) -> bool {
        self.id.is_none() && self.labels.iter().any(|l| l == SAMPLE_DRAFT_LABEL)
    }

    /// The subject to show: "Untitled" when it has none (a draft just begun, say), also
    /// in place of the "(no subject)" a listing may have put there.
    pub fn shown_subject(&self) -> SharedString {
        match self.subject.trim() {
            "" | "(no subject)" => "Untitled".into(),
            _ => self.subject.clone().into(),
        }
    }

    /// Whether the row names someone: not when it has no name or address (a draft with no
    /// recipients yet), whatever a listing put there instead.
    pub fn names_someone(&self) -> bool {
        !matches!(self.sender.trim(), "" | "Unknown sender")
    }

    /// The name a row shows: in Drafts, "Draft" for one with no recipients yet; elsewhere
    /// "Unknown sender" when there is no name or address.
    pub fn shown_sender(&self, drafts: bool) -> SharedString {
        if self.names_someone() {
            self.sender.trim().to_string().into()
        } else if drafts {
            "Draft".into()
        } else {
            "Unknown sender".into()
        }
    }

    /// A list row for a real thread. The messages are filled in by [`Row::fill`].
    pub fn from_summary(summary: mail::Summary) -> Self {
        Row::from_summary(summary).into()
    }

    /// A list row for a thread listed in `view`: in Trash or Spam it shows only the
    /// conversation's messages there (`Row::place`).
    pub fn listed(summary: mail::Summary, view: mail::View) -> Self {
        Row::listed(summary, view).into()
    }

    /// Recomputes the time label and the list group for a stored thread.
    pub fn refresh_time(&mut self) {
        if self.timestamp_ms > 0 {
            let (time, age) = format_time(self.timestamp_ms);
            self.time = time.into();
            self.age = age;
        }
    }

    /// Whether any message of the thread has HTML of its own, so the original view has
    /// something to show.
    pub fn has_html(&self) -> bool {
        self.html.is_some() || self.earlier.iter().any(|e| e.html.is_some())
    }

    /// The latest message's time as the reader shows it (`when::sent`).
    pub fn latest_time(&self) -> SharedString {
        let at = match self.header.date_ms {
            0 => self.timestamp_ms,
            at => at,
        };
        match crate::when::sent(at, chrono::Local::now()) {
            sent if sent.is_empty() => self.time.clone(),
            sent => sent.into(),
        }
    }

    /// An earlier message's avatar colour, initials and time, as the reader shows it.
    pub fn earlier_look(&self, k: usize) -> (Tone, SharedString, SharedString) {
        let Some(e) = self.earlier.get(k) else {
            return (
                Tone::Graphite,
                SharedString::default(),
                SharedString::default(),
            );
        };
        let (tone, when) = match self.sample.get(k) {
            Some((tone, when)) => (*tone, when.to_string()),
            None => (
                tone_for(&e.sender),
                crate::when::sent(e.header.date_ms, chrono::Local::now()),
            ),
        };
        (tone, initials(&e.sender).into(), when.into())
    }
}

/// Combines a freshly fetched mailbox listing with what is already in memory (the
/// engine's `listing::merge`, which also reads again a draft thread whose date moved).
pub fn merge(cached: &[Mail], fresh: Vec<Mail>) -> Vec<Mail> {
    nimbra_core::listing::merge(cached, fresh)
}

/// `now`, a thread listed anew without its messages, with those `old` holds of it (`merge`
/// leaves them out once the preview or the message count is another): what the reader shows
/// until they are read again. Its labels and unread mark are as listed now.
pub fn with_messages_of(old: &Mail, now: &Mail) -> Option<Mail> {
    let mut as_before = now.clone();
    as_before.snippet = old.snippet.clone();
    as_before.thread = old.thread.clone();
    as_before.timestamp_ms = old.timestamp_ms;
    merge(std::slice::from_ref(old), vec![as_before]).pop()
}

/// Whether a thread has a draft in it (Gmail's DRAFT label on the thread).
pub fn has_draft(row: &Row) -> bool {
    row.labels.iter().any(|label| label == "DRAFT")
}

/// Whether the latest message of a row is the account's own copy (`Header::own_copy`). Its
/// labels say so while the row is listed without its messages (`Row::loaded`).
pub fn own_copy(row: &Row) -> bool {
    let labelled = || {
        row.message_labels
            .iter()
            .rfind(|labels| mail::Bin::of_labels(labels) == row.listed_in)
            .is_some_and(|labels| labels.iter().any(|l| l == "SENT" || l == "DRAFT"))
    };
    row.header.own_copy || !row.loaded && labelled()
}

/// Who wrote a row's latest message, also while it is listed without its messages: its cast
/// names its senders newest first.
pub fn latest_writer(row: &Row) -> Option<&mail::Person> {
    Some(&row.header.from)
        .filter(|from| !from.address.is_empty())
        .or_else(|| row.cast.senders.first())
}

/// Up to two initials: "Mira Kovač" gives "MK", "stripe" gives "S".
pub fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|word| word.chars().find(|c| c.is_alphanumeric()))
        .take(2)
        .flat_map(char::to_uppercase)
        .collect()
}

/// An account's initials, wherever its own avatar is drawn: from the name its mail goes
/// out with (as its mail in the list shows it), else its nickname, else its address.
pub fn account_initials(account: &crate::settings::AccountRef) -> String {
    account_name_initials(account).unwrap_or_else(|| initials(&account.email))
}

/// An account's initials from its name, else its nickname; None when it has neither.
pub fn account_name_initials(account: &crate::settings::AccountRef) -> Option<String> {
    [&account.name, &account.nickname]
        .into_iter()
        .map(|name| initials(name))
        .find(|initials| !initials.is_empty())
}

/// The initials of the account with this address (in any case), as `account_initials`;
/// of the address itself when it is no account's.
pub fn account_initials_of(accounts: &[crate::settings::AccountRef], email: &str) -> String {
    accounts
        .iter()
        .find(|a| a.email.eq_ignore_ascii_case(email.trim()))
        .map(account_initials)
        .unwrap_or_else(|| initials(email))
}

/// The avatar colours picked (`Settings::avatar_colors`), as last saved (`note_picked_tones`):
/// read wherever an avatar is drawn, much of it with no settings at hand.
static PICKED: std::sync::RwLock<Option<std::collections::HashMap<String, String>>> =
    std::sync::RwLock::new(None);

/// Keeps the avatar colours picked, for `tone_of`.
pub fn note_picked_tones(settings: &crate::settings::Settings) {
    let mut picked = PICKED
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if picked.as_ref() != Some(&settings.avatar_colors) {
        *picked = Some(settings.avatar_colors.clone());
    }
}

/// The colour picked for `address`'s avatar, if one was.
pub fn picked_tone(address: &str) -> Option<Tone> {
    let picked = PICKED
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let hex = picked.as_ref()?.get(&address.trim().to_lowercase())?;
    u32::from_str_radix(hex.strip_prefix('#')?, 16)
        .ok()
        .map(Tone::Picked)
}

/// Someone's avatar colour: the one picked for their address, else `tone_for(name)`.
pub fn tone_of(address: &str, name: &str) -> Tone {
    picked_tone(address).unwrap_or_else(|| tone_for(name))
}

/// A stable avatar colour per sender.
pub fn tone_for(name: &str) -> Tone {
    const TONES: [Tone; 6] = [
        Tone::Violet,
        Tone::Rose,
        Tone::Amber,
        Tone::Mint,
        Tone::Sky,
        Tone::Graphite,
    ];
    let hash = name
        .bytes()
        .fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
    TONES[hash as usize % TONES.len()]
}

/// A short label for a time, as the Mac shows times (`when`), and how old it is.
fn format_time(timestamp_ms: i64) -> (String, crate::when::Age) {
    use chrono::{Local, TimeZone};
    let Some(when) = Local.timestamp_millis_opt(timestamp_ms).single() else {
        return (String::new(), crate::when::Age::Year(0));
    };
    let age = crate::when::Age::of(when, Local::now(), crate::when::week_start());
    (age.label(when), age)
}

fn mail(
    sender: &'static str,
    initials: &'static str,
    tone: Tone,
    subject: &'static str,
    snippet: &'static str,
    time: &'static str,
) -> Mail {
    Mail {
        row: Row {
            sender: sender.into(),
            subject: subject.into(),
            snippet: snippet.into(),
            participants: format!("{sender} and you"),
            loaded: true,
            ..Row::default()
        }
        .into(),
        initials: initials.into(),
        tone,
        time: time.into(),
        brief: snippet.into(),
        ..Mail::default()
    }
}

fn person(name: &str, address: &str) -> mail::Person {
    mail::Person {
        name: name.into(),
        address: address.into(),
    }
}

/// The sample "Design crit moved" invitation (`invite.ics`), which the sample mail has no
/// account to download from: Add to Calendar opens this (`NIMBRA_DEMO`, screenshots).
pub const SAMPLE_INVITE: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Nimbra//Sample//EN\r\n\
METHOD:PUBLISH\r\nBEGIN:VEVENT\r\nUID:design-crit-sample@nimbra.me\r\nDTSTAMP:20261212T120000Z\r\n\
DTSTART:20261217T140000\r\nDTEND:20261217T150000\r\nSUMMARY:Design crit\r\nLOCATION:Studio B\r\n\
END:VEVENT\r\nEND:VCALENDAR\r\n";

/// A sample attachment. Opening it needs an account, which sample mail has not (but for
/// `SAMPLE_INVITE`).
fn attachment(name: &str, mime: &str, size: u64) -> mail::Attachment {
    mail::Attachment {
        message_id: String::new(),
        attachment_id: format!("sample-{name}"),
        name: name.into(),
        mime: mime.into(),
        size,
        rfc_message_id: None,
    }
}

fn paragraphs(items: &[&'static str]) -> Vec<Block> {
    rich::from_text(items.iter().map(|p| p.to_string()).collect())
}

/// A formatted message for the sample data.
const SAMPLE_HTML: &str = r#"<html><head><meta name="color-scheme" content="light dark">
                <style>body{font-family:-apple-system,sans-serif;margin:24px}
                @media (prefers-color-scheme: dark){body{background:#22252a;color:#e6e6e6}a{color:#8ab4ff}}</style></head>
                <body><div><p>Hi Luan,</p>
                <p>Pulled a few references for the <b>aurora wallpaper</b> and the serif. The
                <i>italic accent</i> on the last words of a subject line is my favourite detail.</p>
                <h2>What I would keep</h2>
                <ul><li>The violet to rose gradient on the primary button</li>
                <li>Mono for timestamps and <code>keyboard hints</code></li>
                <li>One accent colour per label, nothing more</li></ul>
                <h3>Next steps</h3>
                <ol><li>Review the board: <a href="https://example.com/nimbra-moodboard">nimbra-moodboard</a></li>
                <li>Pick two directions for light mode</li></ol>
                <blockquote><p>Can the unread counts be a touch quieter?</p></blockquote>
                <p>I think that note from last week still stands.</p>
                <img src="https://example.com/aurora-reference.png" alt="Aurora reference" width="560">
                <table width="100%" cellpadding="8"><tr><th align="left">Status</th><th align="left">Direction</th><th align="right">Votes</th></tr>
                <tr><td>Kept</td><td><b>Aurora</b> gradient</td><td align="right">4</td></tr>
                <tr><td>Open</td><td><b>Paper</b> light mode</td><td align="right">2</td></tr></table>
                <hr><pre>--color-accent: #8b7cff;
--color-rose:   #ff7ab6;</pre>
                <p>Thanks,<br>Elena</p></div></body></html>"#;

/// The sample hero thread in HTML, one email per message, each styled its own way, so the
/// original view's messages can be told apart.
const MIRA_FIRST_HTML: &str = r#"<html><head><style>.card{border:1px solid #e3e0f5;border-radius:12px;padding:16px 20px;font-family:Georgia,serif}
                h1{font-size:20px;color:#5b47e0;margin:0 0 8px}</style></head>
                <body><div class="card"><h1>Q4 launch plan: first pass</h1>
                <p>First pass of the deck. Timeline still says <b>Nov 28</b>, fixing now.</p>
                <p>Draft is here: <a href="https://example.com/q4-launch-plan">q4-launch-plan</a></p>
                <p>Mira</p></div></body></html>"#;

const JONAH_HTML: &str = r#"<div style="font-family:-apple-system,sans-serif">
                <p>Numbers look right to me. Looping Luan in for final sign-off.</p>
                <table cellpadding="6" style="border-collapse:collapse"><tr style="background:#eef7f2"><th align="left">Line</th><th align="right">Q4</th></tr>
                <tr><td>Paid ads</td><td align="right">€18,000</td></tr><tr><td>Events</td><td align="right">€9,500</td></tr></table>
                <p>The only open question on my side is the <i>embargo date</i>.</p>
                <p style="color:#6b7280">Jonah Reyes · Northwind Studio</p></div>"#;

const MIRA_LATEST_HTML: &str = r#"<html><head><meta name="color-scheme" content="light dark">
                <style>body{font-family:-apple-system,sans-serif}.note{background:#fff6e5;border-left:3px solid #ffb86b;padding:10px 14px}
                @media (prefers-color-scheme: dark){.note{background:#3a2f1f}}</style></head>
                <body><p>Hi Luan,</p>
                <p>Final deck is attached with the updated timeline. We pushed the public launch to <b>December 9</b> so the new onboarding flow gets one more round of testing. Budget stays exactly where it was.</p>
                <div class="note">Two things before Friday: the pricing tiers on slide 14, and a date for the press embargo.</div>
                <p>Thanks,<br>Mira</p></body></html>"#;

/// The message that started the moodboard thread.
const MOODBOARD_ASK_HTML: &str = r#"<p>Hi Elena,</p>
                <p>Could you pull a few references for the <b>wallpaper</b> and the serif? Anything with an
                aurora feel is welcome.</p><p>Luan</p>"#;

pub fn inbox() -> Vec<Mail> {
    let mut mails = sample_threads();
    for m in &mut mails {
        let (address, authenticity) = sample_sender(&m.sender);
        m.sender_address = address.into();
        m.authenticity = authenticity;
        if m.header.from.address == address {
            m.header.authenticity = authenticity;
        }
        // Whether its messages carry an invitation and other files, as a listed row says. The
        // rich sample's latest message shows two, drawn by the reading pane (`sample_files`).
        let (files, invite) = std::iter::once(&m.header)
            .chain(m.earlier.iter().map(|e| &e.header))
            .flat_map(|h| &h.attachments)
            .map(|a| nimbra_core::mail::is_invite_file(&a.name, &a.mime))
            .fold((false, false), |(files, invite), calendar| {
                (files || !calendar, invite || calendar)
            });
        m.has_attachments = Some(m.rich || files);
        m.has_invite = Some(invite);
        m.cast = sample_cast(m);
    }
    mails
}

/// Who a sample thread names (`Row::cast`), from its messages, as a listed row has them.
fn sample_cast(m: &Mail) -> mail::Cast {
    let people: Vec<mail::Met> = m
        .earlier
        .iter()
        .rev()
        .map(|e| &e.header)
        .chain([&m.header])
        .map(|h| mail::Met {
            from: h.from.clone(),
            to: h.to.clone(),
            cc: h.cc.clone(),
            ..mail::Met::default()
        })
        .collect();
    mail::Cast::of(&people)
}

/// Who each sample thread is from, for their picture: the companies' mail and that of the
/// people with a Gravatar passes DMARC.
fn sample_sender(name: &str) -> (&'static str, mail::Authenticity) {
    use mail::Authenticity::{Pass, Unknown};
    match name {
        "Mira Kovač" => ("mira@northwind.studio", Pass),
        "Jonah Reyes" => ("jonah@northwind.studio", Pass),
        "Ana Petrović" => ("ana@example.com", Unknown),
        "Elena Brooks" => ("elena@example.com", Pass),
        "Daniel Osei" => ("daniel@example.com", Unknown),
        "Stripe" => ("payouts@stripe.example", Pass),
        "Linear" => ("notifications@linear.example", Pass),
        "Figma" => ("comments@figma.example", Pass),
        "Google Calendar" => ("calendar@google.example", Pass),
        "Notion" => ("notify@mail.notion.so", Pass),
        _ => ("", Unknown),
    }
}

fn sample_threads() -> Vec<Mail> {
    vec![
        {
            let mut m = mail(
                "Mira Kovač",
                "MK",
                Tone::Violet,
                "Q4 launch plan, final review",
                "Attached the deck with the updated timeline. Can you sign off before Friday?",
                "9:41",
            );
            m.thread = Some("3".into());
            m.unread = true;
            m.tag = Some(("Needs reply".into(), Accent::Rose));
            m.rich = true;
            m.header = Header {
                from: person("Mira Kovač", "mira@northwind.studio"),
                to: vec![
                    person("Luan Gjokaj", "luan@example.com"),
                    person("Jonah Reyes", "jonah@northwind.studio"),
                ],
                cc: vec![person("", "launch@northwind.studio")],
                bcc: Vec::new(),
                reply_to: None,
                date_ms: 0,
                attachments: Vec::new(),
                unsubscribe: None,
                message_id: String::new(),
                references: Vec::new(),
                authenticity: mail::Authenticity::Unknown,
                key: String::new(),
                own_copy: false,
                delivered_to: Vec::new(),
                bin: None,
                protected_subject: None,
                draft: false,
                // Signed, so the sample shows S/MIME's badge.
                security: smime::Security {
                    signature: Some(smime::Signature {
                        verdict: smime::Verdict::Trusted,
                        signer: Some(smime::Certificate {
                            name: "Mira Kovač".into(),
                            addresses: vec!["mira@northwind.studio".into()],
                            issuer: "Northwind Certificate Authority".into(),
                            expires_ms: 1_830_297_600_000,
                            fingerprint: "3A:7F:0C:91:5E:D2:44:B8".into(),
                        }),
                    }),
                    encryption: smime::Encryption::None,
                    scheme: smime::Scheme::Smime,
                },
            };
            m.participants = "Mira, Jonah and you · 3 messages".into();
            m.sample = vec![(Tone::Mint, "Yesterday"), (Tone::Violet, "Tue")];
            m.earlier = vec![
                Earlier {
                    sender: "Jonah Reyes".into(),
                    snippet: "Numbers look right to me. Looping Luan in for final sign-off.".into(),
                    blocks: paragraphs(&[
                        "Numbers look right to me. Looping Luan in for final sign-off.",
                        "The only open question on my side is the embargo date.",
                    ]),
                    expanded: false,
                    header: Header {
                        attachments: vec![attachment(
                            "Q4-budget.xlsx",
                            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                            48_200,
                        )],
                        from: person("Jonah Reyes", "jonah@northwind.studio"),
                        to: vec![
                            person("Luan Gjokaj", "luan@example.com"),
                            person("Mira Kovač", "mira@northwind.studio"),
                        ],
                        ..Header::default()
                    },
                    html: Some(JONAH_HTML.into()),
                },
                Earlier {
                    sender: "Mira Kovač".into(),
                    snippet: "First pass of the deck. Timeline still says Nov 28, fixing now."
                        .into(),
                    blocks: paragraphs(&[
                        "First pass of the deck. Timeline still says Nov 28, fixing now.",
                        "Draft is here: https://example.com/q4-launch-plan",
                    ]),
                    expanded: false,
                    header: Header {
                        from: person("Mira Kovač", "mira@northwind.studio"),
                        to: vec![person("Jonah Reyes", "jonah@northwind.studio")],
                        ..Header::default()
                    },
                    html: Some(MIRA_FIRST_HTML.into()),
                },
            ]
            .into();
            m.brief = "Mira needs your sign-off by Friday. Public launch moves to Dec 9 so onboarding gets one more test round; budget is unchanged.".into();
            m.body = paragraphs(&[
                "Hi Luan,",
                "Final deck is attached with the updated timeline. We pushed the public launch to December 9 so the new onboarding flow gets one more round of testing. Budget stays exactly where it was.",
                "Two things before Friday: the pricing tiers on slide 14, and a date for the press embargo.",
                "Thanks,\nMira",
            ]).into();
            m.html = Some(MIRA_LATEST_HTML.into());
            m
        },
        {
            let mut m = mail(
                "Stripe",
                "S",
                Tone::Graphite,
                "November payout",
                "€24,180.00 arrives Nov 22 in the account ending 4421.",
                "9:12",
            );
            m.unread = true;
            m.brief = "Your November payout of €24,180.00 lands on Nov 22. Nothing to do.".into();
            m.body = paragraphs(&[
                "Hi Luan,",
                "Your payout of €24,180.00 is on its way and should arrive on November 22 in the account ending 4421.",
                "You can see the full breakdown in your dashboard.",
            ]).into();
            m
        },
        {
            let mut m = mail(
                "Jonah Reyes",
                "JR",
                Tone::Mint,
                "Component audit",
                "Two edge cases with focus rings in dark mode, otherwise solid.",
                "8:47",
            );
            m.thread = Some("5".into());
            m.unread = true;
            // Encrypted and signed with OpenPGP, by a key not verified yet.
            m.header = Header {
                from: person("Jonah Reyes", "jonah@northwind.studio"),
                to: vec![person("Luan Gjokaj", "luan@example.com")],
                security: sample_openpgp_security(
                    "Jonah Reyes",
                    "jonah@northwind.studio",
                    SAMPLE_JONAH_KEY,
                    smime::Verdict::Untrusted,
                    true,
                ),
                ..Header::default()
            };
            m.brief = "Jonah finished the component audit. Two focus-ring edge cases in dark mode need a decision; everything else passes.".into();
            m.body = paragraphs(&[
                "Hey,",
                "Went through Button and Input end to end. Two edge cases with focus rings in dark mode, otherwise solid.",
                "I can pair on it tomorrow morning if that works.",
            ]).into();
            m
        },
        {
            let mut m = mail(
                "Ana Petrović",
                "AP",
                Tone::Amber,
                "Lisbon offsite",
                "Flights booked. Everyone lands Thursday afternoon.",
                "7:30",
            );
            m.tag = Some(("Travel".into(), Accent::Sky));
            // Her OpenPGP key attached, for the reader's Add key.
            m.header = Header {
                from: person("Ana Petrović", "ana@example.com"),
                to: vec![person("Luan Gjokaj", "luan@example.com")],
                attachments: vec![attachment(
                    "OpenPGP_0x5C8E1F27A94D03B6.asc",
                    "application/pgp-keys",
                    3_180,
                )],
                ..Header::default()
            };
            m.brief = "Flights for the Lisbon offsite are booked. Everyone lands Thursday afternoon; hotel confirmation is attached.".into();
            m.body = paragraphs(&[
                "Hi all,",
                "Flights are booked. Everyone lands Thursday afternoon and the hotel confirmation is inside.",
                "Dinner on the first night is at 8:30, a short walk from the hotel.",
            ]).into();
            m
        },
        {
            let mut m = mail(
                "Linear",
                "L",
                Tone::Sky,
                "3 issues assigned",
                "NIM-214 Command palette fuzzy matching, NIM-219 Snooze presets",
                "7:02",
            );
            m.brief = "Three issues were assigned to you: fuzzy matching in the command palette, snooze presets, and a keyboard hint bug.".into();
            m.body = paragraphs(&[
                "NIM-214 Command palette fuzzy matching",
                "NIM-219 Snooze presets",
                "NIM-223 Keyboard hints overlap on narrow windows",
            ])
            .into();
            // An HTML message with no styling of its own, to check the web view's defaults.
            m.html = Some(
                "<p><b>3 issues</b> were assigned to you in <a href=\"https://example.com\">Nimbra</a>.</p>\
                 <ol><li><b>NIM-214.</b> Command palette fuzzy matching, see <code>palette.rs</code></li>\
                 <li><b>NIM-219.</b> Snooze presets</li><li><b>NIM-223.</b> Keyboard hints overlap on narrow windows</li></ol>\
                 <p>Reply to this email directly or view it in Linear.</p>"
                    .into(),
            );
            m
        },
        {
            let mut m = mail(
                "Elena Brooks",
                "EB",
                Tone::Rose,
                "Nimbra moodboard",
                "Pulled a few references for the aurora wallpaper and the serif.",
                "Wednesday",
            );
            m.thread = Some("2".into());
            m.age = crate::when::Age::ThisWeek;
            m.participants = "Elena and you · 2 messages".into();
            m.sample = vec![(Tone::Graphite, "Mon")];
            m.earlier = vec![Earlier {
                sender: "Luan Gjokaj".into(),
                snippet: "Could you pull a few references for the wallpaper?".into(),
                blocks: rich::from_html(MOODBOARD_ASK_HTML),
                expanded: false,
                header: Header {
                    from: person("Luan Gjokaj", "luan@example.com"),
                    to: vec![person("Elena Brooks", "elena@example.com")],
                    ..Header::default()
                },
                html: Some(MOODBOARD_ASK_HTML.into()),
            }]
            .into();
            // An HTML message with attachments, to exercise the rich-text viewer.
            m.header = Header {
                from: person("Elena Brooks", "elena@example.com"),
                to: vec![person("Luan Gjokaj", "luan@example.com")],
                attachments: vec![
                    attachment("aurora-wallpaper.png", "image/png", 2_480_000),
                    attachment("moodboard.pdf", "application/pdf", 6_120_000),
                ],
                ..Header::default()
            };
            m.body = rich::from_html(SAMPLE_HTML).into();
            m.html = Some(SAMPLE_HTML.into());
            m
        },
        {
            let mut m = mail(
                "Daniel Osei",
                "DO",
                Tone::Graphite,
                "Contract v3",
                "Clause 4.2 updated per legal. Ready to countersign when you are.",
                "Wednesday",
            );
            m.age = crate::when::Age::ThisWeek;
            // Signed with OpenPGP, by a key the user verified.
            m.header = Header {
                from: person("Daniel Osei", "daniel@example.com"),
                to: vec![person("Luan Gjokaj", "luan@example.com")],
                security: sample_openpgp_security(
                    "Daniel Osei",
                    "daniel@example.com",
                    SAMPLE_DANIEL_KEY,
                    smime::Verdict::Trusted,
                    false,
                ),
                ..Header::default()
            };
            m.body = paragraphs(&[
                "Clause 4.2 is updated per legal. Ready to countersign when you are.",
            ])
            .into();
            m
        },
        {
            let mut m = mail(
                "Figma",
                "F",
                Tone::Violet,
                "Elena mentioned you",
                "“Can the unread counts be a touch quieter?”",
                "Wednesday",
            );
            m.age = crate::when::Age::ThisWeek;
            m.body = paragraphs(&["“Can the unread counts be a touch quieter?”"]).into();
            m
        },
        {
            let mut m = mail(
                "Google Calendar",
                "GC",
                Tone::Sky,
                "Design crit moved",
                "Now Thursday 2:00 PM, Studio B. Agenda attached.",
                "Wednesday",
            );
            m.age = crate::when::Age::ThisWeek;
            m.body =
                paragraphs(&["Design crit is now Thursday 2:00 PM in Studio B. Agenda attached."])
                    .into();
            m.header.attachments = vec![attachment("invite.ics", "text/calendar", 612)];
            m
        },
        {
            let mut m = mail(
                "Notion",
                "N",
                Tone::Amber,
                "Weekly digest: everything that changed across the Design workspace this week",
                "12 pages updated, 4 new comments in Roadmap 2027.",
                "Tuesday",
            );
            m.header = Header {
                from: person("Notion", "notify@mail.notion.so"),
                to: vec![person("", "luan@example.com")],
                unsubscribe: Some("https://example.com/unsubscribe".into()),
                ..Header::default()
            };
            m.age = crate::when::Age::ThisWeek;
            m.body = paragraphs(&["12 pages updated and 4 new comments in Roadmap 2027."]).into();
            m
        },
        // Listed in Drafts only (`Mail::is_sample_draft`): a reply being written, saved as
        // the composer saves it, with the message it answers quoted under it.
        {
            let mut m = mail(
                "Daniel Osei",
                "DO",
                Tone::Graphite,
                "Re: Contract v3",
                "Thanks Daniel, I will countersign this afternoon.",
                "Wednesday",
            );
            m.age = crate::when::Age::ThisWeek;
            m.labels = vec![SAMPLE_DRAFT_LABEL.into()];
            m.participants = "Daniel and you · 2 messages".into();
            m.header = Header {
                from: person("Luan Gjokaj", "luan@example.com"),
                to: vec![person("Daniel Osei", "daniel@example.com")],
                own_copy: true,
                draft: true,
                ..Header::default()
            };
            m.sample = vec![(Tone::Graphite, "Wed")];
            m.earlier = vec![Earlier {
                sender: "Daniel Osei".into(),
                snippet: "Clause 4.2 is updated per legal. Ready to countersign when you are."
                    .into(),
                blocks: paragraphs(&[
                    "Clause 4.2 is updated per legal. Ready to countersign when you are.",
                ]),
                expanded: false,
                header: Header {
                    from: person("Daniel Osei", "daniel@example.com"),
                    to: vec![person("Luan Gjokaj", "luan@example.com")],
                    ..Header::default()
                },
                html: None,
            }]
            .into();
            let html = nimbra_core::composing::message_html(
                "Thanks Daniel, I will countersign this afternoon.<br><br>Luan",
                None,
                Some(
                    "On Wed, 25 Nov 2026 at 16:20, Daniel Osei <daniel@example.com> wrote:\n\
                     > Clause 4.2 is updated per legal. Ready to countersign when you are.\n\
                     >\n\
                     > Daniel Osei\n\
                     > Legal, Northwind Studio",
                ),
            );
            m.body = rich::from_html(&html).into();
            m.html = Some(html.into());
            m
        },
    ]
}

/// Emails the sample account sent from `own` before, for writing help to write like them
/// (`ai::voice`): not listed anywhere.
pub fn sample_sent(own: &str) -> Vec<Row> {
    let mira = "mira@northwind.studio";
    let jonah = "jonah@northwind.studio";
    [
        (mira, "hey Mira,\n\nyep saw it, looking tomorrow morning\n\nLuan"),
        (mira, "hey Mira,\n\nnot this week, too much on fire. monday ok?\n\nLuan"),
        (mira, "it's live! shout if anything looks off on the pricing page\n\nLuan"),
        (jonah, "hey Jonah\n\nnew link to the mockup, only the pricing page moved. rest is the same\n\nLuan"),
        (jonah, "2pm works, sending the invite\n\nLuan"),
        ("ana@example.com", "hey Ana,\n\nthanks for this. honestly not sold on v2, we lose the simple part. 10 min tomorrow?\n\nLuan"),
        ("billing@example.com", "Hello,\n\nI still haven't received the invoice for October. Can you send it again?\n\nThanks,\nLuan Gjokaj"),
    ]
    .iter()
    .enumerate()
    .map(|(i, (to, text))| Row {
        header: Header {
            message_id: format!("<sent-{i}@example.com>"),
            from: person("Luan Gjokaj", own),
            to: vec![person("", to)],
            date_ms: 1_700_000_000_000 - i as i64 * 86_400_000,
            own_copy: true,
            ..Header::default()
        },
        body: nimbra_core::rich::from_text(text.split("\n\n").map(str::to_string).collect()).into(),
        ..Row::default()
    })
    .collect()
}

/// The sample data's scheduled messages (Scheduled's rows with NIMBRA_DEMO=1): each draft,
/// in how many days it sends and at what hour.
/// The sample account's S/MIME certificate, so the composer shows Sign and Encrypt.
pub fn sample_certificate() -> smime::Certificate {
    smime::Certificate {
        name: "Luan Gjokaj".into(),
        addresses: vec!["luan@example.com".into()],
        issuer: "Northwind Certificate Authority".into(),
        expires_ms: 1_830_297_600_000,
        fingerprint: "9C:21:E4:07:B3:5A:18:6F".into(),
    }
}

/// The sample people's OpenPGP keys' fingerprints, and the sample account's own.
const SAMPLE_OWN_KEY: &str = "7B1E 94C2 0D5A 3F86 E417  2C9B 51A0 D8E3 6F42 9C1D";
const SAMPLE_DANIEL_KEY: &str = "A3F0 2E71 9BC4 58D6 1E0F  7A2C 4D93 B6E1 08C5 F27A";
const SAMPLE_JONAH_KEY: &str = "4E92 C7B1 06AD 3F58 E2C1  94B7 0D6F A835 1C2E 7B94";
const SAMPLE_ANA_KEY: &str = "D17C 0B4E 92F3 6A85 C1D2  E038 5C8E 1F27 A94D 03B6";

/// Sample mail: what "Attach my public key" attaches. Not a real key: sample mail never
/// leaves this computer.
pub const SAMPLE_PUBLIC_KEY: &str = "-----BEGIN PGP PUBLIC KEY BLOCK-----\n\
Comment: Nimbra sample mail, not a real key\n\n-----END PGP PUBLIC KEY BLOCK-----\n";

/// A sample person's OpenPGP key, as the book shows it.
fn sample_key(name: &str, address: &str, fingerprint: &str, secret: bool) -> openpgp::KeyInfo {
    openpgp::KeyInfo {
        fingerprint: openpgp::Fingerprint::from_hex(fingerprint)
            .unwrap_or_else(|| openpgp::Fingerprint::from_bytes(&[0; 20])),
        user_ids: vec![format!("{name} <{address}>")],
        addresses: vec![address.to_string()],
        created_ms: 1_764_547_200_000,
        expires_ms: Some(1_859_241_600_000),
        algorithm: "Ed25519".into(),
        can_sign: true,
        can_encrypt: true,
        has_secret: secret,
    }
}

fn sample_known(
    name: &str,
    address: &str,
    fingerprint: &str,
    origin: openpgp::KeyOrigin,
    trust: openpgp::Trust,
) -> openpgp::KnownKey {
    openpgp::KnownKey {
        info: sample_key(name, address, fingerprint, false),
        origin,
        trust,
        first_seen_ms: 1_764_547_200_000,
        last_seen_ms: 1_766_361_600_000,
    }
}

/// The sample account's OpenPGP key and the people's keys the sample book has (`NIMBRA_DEMO`):
/// Daniel's, verified, and Jonah's, from his mail, not verified yet.
pub fn sample_openpgp() -> (openpgp::KeyInfo, Vec<openpgp::KnownKey>) {
    use openpgp::{KeyOrigin, Trust};
    let own = sample_key("Luan Gjokaj", "luan@example.com", SAMPLE_OWN_KEY, true);
    let book = vec![
        openpgp::KnownKey {
            info: openpgp::KeyInfo {
                has_secret: false,
                ..own.clone()
            },
            origin: KeyOrigin::Imported,
            trust: Trust::Verified,
            first_seen_ms: 1_764_547_200_000,
            last_seen_ms: 1_764_547_200_000,
        },
        sample_known(
            "Daniel Osei",
            "daniel@example.com",
            SAMPLE_DANIEL_KEY,
            KeyOrigin::Imported,
            Trust::Verified,
        ),
        sample_known(
            "Jonah Reyes",
            "jonah@northwind.studio",
            SAMPLE_JONAH_KEY,
            KeyOrigin::Autocrypt,
            Trust::Unverified,
        ),
    ];
    (own, book)
}

/// The key attached to a sample message from `address` (Ana's), as Add key adds it.
pub fn sample_attached_key(address: &str) -> Option<openpgp::KnownKey> {
    (address == "ana@example.com").then(|| {
        sample_known(
            "Ana Petrović",
            "ana@example.com",
            SAMPLE_ANA_KEY,
            openpgp::KeyOrigin::Attached,
            openpgp::Trust::Unverified,
        )
    })
}

/// Which of `recipients` the sample book has no key for.
pub fn sample_missing_keys(recipients: &[String], book: &[openpgp::KnownKey]) -> Vec<String> {
    recipients
        .iter()
        .filter(|address| !book.iter().any(|known| known.info.is_for(address)))
        .cloned()
        .collect()
}

/// A sample message's OpenPGP signature (and encryption, when `encrypted`).
fn sample_openpgp_security(
    name: &str,
    address: &str,
    fingerprint: &str,
    verdict: smime::Verdict,
    encrypted: bool,
) -> smime::Security {
    smime::Security {
        signature: Some(smime::Signature {
            verdict,
            signer: Some(sample_key(name, address, fingerprint, false).certificate()),
        }),
        encryption: if encrypted {
            smime::Encryption::Decrypted
        } else {
            smime::Encryption::None
        },
        scheme: smime::Scheme::OpenPgp,
    }
}

pub fn sample_scheduled() -> Vec<(mail::Draft, i64, u32)> {
    let draft = |id: &str, to: &str, subject: &str, body: &str| mail::Draft {
        id: id.into(),
        thread_id: String::new(),
        from: None,
        to: to.into(),
        cc: String::new(),
        bcc: String::new(),
        attachments: Vec::new(),
        subject: subject.into(),
        body: body.into(),
        quoted: None,
        html: None,
        reply: None,
        protection: Default::default(),
    };
    vec![
        (
            draft(
                "sample-scheduled-1",
                "Mira Kovač <mira@northwind.studio>",
                "Launch notes for Monday",
                "Hi Mira,\n\nHere are the launch notes for Monday: the pricing tiers are final, and the press embargo lifts at 9:00.\n\nLuan",
            ),
            1,
            9,
        ),
        (
            draft(
                "sample-scheduled-2",
                "Daniel Osei <daniel@example.com>, Elena Park <elena@example.com>",
                "Quarterly review agenda",
                "Hi both,\n\nAgenda for the review: roadmap, hiring, and the Q1 budget. Thirty minutes each.\n\nLuan",
            ),
            4,
            14,
        ),
    ]
}

/// The label that keeps the sample draft in Drafts and out of the other sample mailboxes.
const SAMPLE_DRAFT_LABEL: &str = "DRAFT";

pub mod sample_accounts;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_account_is_shown_by_its_name_then_its_nickname_then_its_address() {
        let mut account = crate::settings::AccountRef {
            mailboxes: Default::default(),
            shared_mailboxes: Vec::new(),
            nickname: String::new(),
            color: None,
            id: "a".into(),
            email: "support@example.com".into(),
            name: String::new(),
            servers: None,
            oauth: None,
            aliases: Vec::new(),
            jmap: None,
            proton: false,
            space: None,
            own: Default::default(),
        };
        assert_eq!(account_initials(&account), "S");
        account.nickname = "Work".into();
        assert_eq!(account_initials(&account), "W");
        account.name = "Underground Support".into();
        assert_eq!(account_initials(&account), "US");
        let accounts = [account];
        assert_eq!(account_initials_of(&accounts, "Support@Example.com "), "US");
        assert_eq!(account_initials_of(&accounts, "luan@example.com"), "L");
    }

    #[test]
    fn a_draft_saved_again_is_read_again_though_its_snippet_and_count_are_the_same() {
        let row = |at: i64, loaded: bool, labels: &[&str], body: &'static str| {
            let mut m = mail("Ana", "A", Tone::Mint, "Plan", "1x PLA", "11:50");
            m.row.id = Some("t1".into());
            m.row.timestamp_ms = at;
            m.row.thread = Some("4".into());
            m.row.loaded = loaded;
            m.row.labels = labels.iter().map(|l| l.to_string()).collect();
            m.row.body = paragraphs(&[if body.is_empty() { "1x PLA" } else { body }]).into();
            m
        };
        let kept = [row(1_000, true, &["DRAFT"], "1x PLA")];
        // Saved again: a later date, the same snippet and count. Read again.
        let merged = merge(&kept, vec![row(61_000, false, &["DRAFT"], "")]);
        assert!(!merged[0].loaded);
        // Not saved again: what was read stays.
        let merged = merge(&kept, vec![row(1_000, false, &["DRAFT"], "")]);
        assert!(merged[0].loaded);
        // Not a draft: as before (the date alone never drops what was read).
        let kept = [row(1_000, true, &["INBOX"], "1x PLA")];
        assert!(merge(&kept, vec![row(61_000, false, &["INBOX"], "")])[0].loaded);
    }

    #[test]
    fn an_empty_draft_shows_placeholders() {
        let mut m = inbox().remove(0);
        m.row.subject = "  ".into();
        m.row.sender = String::new();
        assert_eq!(m.shown_subject(), "Untitled");
        assert_eq!(m.shown_sender(true), "Draft");
        assert_eq!(m.shown_sender(false), "Unknown sender");
        m.row.sender = "Unknown sender".into();
        m.row.subject = "(no subject)".into();
        assert_eq!(m.shown_subject(), "Untitled");
        assert_eq!(m.shown_sender(true), "Draft");
        m.row.subject = "Plan".into();
        m.row.sender = "Ana".into();
        assert_eq!(m.shown_subject(), "Plan");
        assert_eq!(m.shown_sender(true), "Ana");
    }

    #[test]
    fn a_thread_has_an_original_when_any_message_has_html() {
        let mut m = inbox().remove(0);
        assert!(m.has_html());
        m.html = None;
        assert!(m.has_html(), "its earlier messages have");
        for e in m.earlier.iter_mut() {
            e.html = None;
        }
        assert!(!m.has_html());
    }
}
