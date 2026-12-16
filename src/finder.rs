//! Search: the field in the sidebar, what it suggests while you type (from the mail already
//! listed), and running the search in Gmail.

use super::*;
use futures::StreamExt as _;
use nimbra_core::listing::{self, Row};
use nimbra_core::query::Query;

/// The app's icon for the search panel's footer, flat (no system glass or glare, which is
/// noise this small), light or dark with the theme: 36 pixels, for 18 pt on a Retina screen,
/// shrunk smoothly ahead of time (`sips -Z 36`) from the full-size flat icons. GPUI scales
/// an image down without smoothing, so a large icon drawn this small comes out jagged.
static SMALL_ICON: std::sync::LazyLock<std::sync::Arc<gpui::Image>> =
    std::sync::LazyLock::new(|| crate::ui::png(include_bytes!("../assets/app-icon-36.png")));
static SMALL_ICON_DARK: std::sync::LazyLock<std::sync::Arc<gpui::Image>> =
    std::sync::LazyLock::new(|| crate::ui::png(include_bytes!("../assets/app-icon-dark-36.png")));

/// The search panel's width.
const FINDER_WIDTH: f32 = 680.;

/// The space around the results inside their scrolling list, kept in view when the arrow
/// keys move to the first or last row (`reveal_finder_row`).
pub(super) const FINDER_PAD: f32 = 8.;

/// A row's padding at each side, its avatar (or icon) and the gap after it (`row_base`).
const ROW_PAD: f32 = 12.;
const ROW_AVATAR: f32 = 28.;
const ROW_GAP: f32 = 12.;

/// The room for a result's subject and preview lines: the panel, less its 1pt border on
/// each side, the list's padding, the row's padding, the avatar and the gap after it.
const HIT_TEXT: f32 = FINDER_WIDTH - 2. - 2. * FINDER_PAD - 2. * ROW_PAD - ROW_AVATAR - ROW_GAP;
/// The space between a result's subject and its paperclip (`attachment_pill`).
const HIT_PILL_GAP: f32 = 6.;

/// The accounts a search looks in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Scope {
    /// Every account.
    All,
    /// One account, by id.
    Account(String),
}

/// One result in the search panel.
#[derive(Clone)]
pub(super) struct Hit {
    pub(super) sender: SharedString,
    pub(super) subject: SharedString,
    pub(super) snippet: SharedString,
    pub(super) time: SharedString,
    pub(super) unread: bool,
    /// The conversation itself, so clicking it can open it straight away.
    pub(super) mail: Box<Mail>,
}

impl Hit {
    pub(super) fn from_mail(mail: &Mail) -> Self {
        Hit {
            sender: mail.sender.clone().into(),
            subject: mail.subject.clone().into(),
            snippet: mail.snippet.clone().into(),
            time: mail.time.clone(),
            unread: mail.unread,
            mail: Box::new(mail.clone()),
        }
    }

    /// Whether its row has a line for the preview (rows without one are shorter).
    fn has_preview(&self) -> bool {
        !self.snippet.trim().is_empty()
    }
}

/// Search tips shown while the search box is empty: what to type, and the key of the
/// message saying what it finds.
pub(super) const SEARCH_TIPS: &[(&str, &str)] = &[
    ("from:", "search-tip-from"),
    ("subject:", "search-tip-subject"),
    ("in:", "search-tip-in"),
    ("has:attachment", "search-tip-attachment"),
    ("is:unread", "search-tip-unread"),
    ("after:", "search-tip-after"),
    ("-word  a OR b", "search-tip-combine"),
];

/// A place a search looks in, as a search word (`in:sent`, `in:"Work/Clients"`,
/// `is:starred`), and how it is shown: the chip before the field (`place_here`), or one
/// offered for an `in:` being typed (`completions`).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Within {
    pub(super) word: String,
    pub(super) name: SharedString,
    pub(super) icon: &'static str,
}

/// The search words whose value the panel offers to finish: a place, or a person.
const PLACE_KEYS: [&str; 2] = ["in", "label"];
const PERSON_KEYS: [&str; 5] = ["from", "to", "cc", "bcc", "with"];

/// The search word being typed at the end of `typed`: where it starts, its key with any
/// `-` and its colon (`-from:`), its key, and what follows so far. None after a space.
fn last_word(typed: &str) -> Option<(usize, String, String, String)> {
    if typed.is_empty() || typed.ends_with(char::is_whitespace) {
        return None;
    }
    let start = typed.rfind(char::is_whitespace).map_or(0, |k| k + 1);
    let word = &typed[start..];
    let (key, value) = word.split_once(':')?;
    let lower = key.trim_start_matches('-').to_lowercase();
    (PLACE_KEYS.contains(&lower.as_str()) || PERSON_KEYS.contains(&lower.as_str())).then(|| {
        (
            start,
            format!("{key}:"),
            lower,
            value.trim_start_matches('"').to_string(),
        )
    })
}

/// `typed` with the word at its end (from `start`) made `word`, and a space to go on.
fn finished(typed: &str, start: usize, word: &str) -> String {
    format!("{}{word} ", &typed[..start])
}

/// A search word for a label or folder by name (`in:"Work/Clients"`).
fn in_word(name: &str) -> String {
    use nimbra_core::query::{Group, Place, Term, What};
    Query {
        groups: vec![Group(vec![Term {
            not: false,
            what: What::In(Place::Named(name.to_string())),
        }])],
    }
    .to_string()
}

/// Local results shown at most.
const LOCAL_HITS: usize = 8;
/// Up to this many mails are searched on the spot; more go to a background thread.
const SEARCH_INLINE: usize = 2000;
/// Results shown at most, from this Mac and the accounts' servers.
pub(super) const FINDER_HITS: usize = 12;

/// How many of a new search's results replace the last search's held ones while more are
/// still coming: about what the panel shows without scrolling.
const FINDER_FILL: usize = 5;

/// How many results the panel asks each account's server for.
const PANEL_PAGE: usize = 10;

/// What tells a result apart: its thread (or, for sample mail, its subject) and its
/// account.
type HitKey = (String, String);

/// An account's answer to a search: by account (`None`, the account shown), its results.
type Answer = (
    Option<String>,
    anyhow::Result<(Vec<mail::Summary>, Option<String>)>,
);

/// What the panel's search is still waiting for: the mail on this Mac searched off the
/// main thread, the mail kept on this Mac, and the accounts' servers.
#[derive(Clone, Copy, Default)]
pub(super) struct Coming {
    local: bool,
    pub(super) kept: bool,
    pub(super) server: bool,
}

impl Coming {
    fn any(self) -> bool {
        self.local || self.kept || self.server
    }

    /// Still coming from this Mac (in a moment): only these keep the last results up. The
    /// servers can take seconds, too long to show results that are not this search's.
    fn here(self) -> bool {
        self.local || self.kept
    }
}

/// The last search's results held on screen while a new search gathers its own.
pub(super) struct Held {
    /// The new search's results so far, newest first.
    pending: Vec<Hit>,
    /// The "See all" row's words as they were when the hold began; None if there was no
    /// such row.
    see_all: Option<String>,
}

/// Whether a search's results wait, the last search's staying on screen: it has fewer
/// than fill the panel so far, and more is still coming.
fn holds(found: usize, coming: bool) -> bool {
    found < FINDER_FILL && coming
}

/// `found` put into `list` at their dates, newest first, leaving out any already there
/// (by `key`), keeping at most `cap`.
fn add_new<T, K: std::hash::Hash + Eq>(
    list: &mut Vec<T>,
    found: Vec<T>,
    key: impl Fn(&T) -> K,
    at: impl Fn(&T) -> i64,
    cap: usize,
) {
    crate::listing::insert_by_date(list, found, key, at);
    list.truncate(cap);
}

/// Someone the search panel offers above the conversations: picked, it finds all mail
/// exchanged with them (`person_query`).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Person {
    pub(super) name: String,
    /// Lowercase.
    pub(super) address: String,
    /// What the mail on this Mac says about them: `Pass` once mail from them passed DMARC,
    /// so their picture is asked for only as for any other sender.
    pub(super) authenticity: mail::Authenticity,
}

/// The most people the search panel offers.
const PEOPLE: usize = 3;

/// The search for mail exchanged with a person picked in the search panel, on every kind
/// of account: their address alone when it cannot be one (`people_search_query`).
fn person_query(address: &str) -> String {
    nimbra_core::mail::people_search_query(address).unwrap_or_else(|| address.to_string())
}

/// Whether people are offered for what is typed: not for an empty query, nor one with
/// search words such as `from:`.
fn offers_people(query: &str) -> bool {
    let query = query.trim();
    !query.is_empty() && !query.contains(':')
}

/// Where row `sel` (0 is All results, then `people`, then the conversations) is among the
/// panel's children, which count the section titles. The first row of a section brings its
/// title into view with it.
fn finder_child(sel: usize, people: usize) -> usize {
    let people_rows = if people > 0 { 1 + people } else { 0 };
    match sel {
        0 | 1 => 0,
        _ if sel <= people => 1 + sel,
        _ if sel == people + 1 => 1 + people_rows,
        _ => 1 + people_rows + sel - people,
    }
}

/// Where the highlight goes when the conversations change from `before` to `after` below
/// `people`: a person picked stays picked, and so does All results above them; past the
/// people, as `selection_after`.
fn selection_with_people<K: PartialEq>(
    sel: usize,
    people: usize,
    before: &[K],
    after: &[K],
) -> usize {
    if people == 0 {
        return selection_after(sel, before, after);
    }
    if sel <= people {
        return sel;
    }
    selection_after(sel - people, before, after) + people
}

/// Where the highlight goes when the results change from `before` to `after` (their keys).
/// Row 0 is "All results", then the results, then "See all": a highlighted result stays
/// on it wherever it went, "See all" stays the last row, and All results stays where it
/// is: Return after typing opens every result.
fn selection_after<K: PartialEq>(sel: usize, before: &[K], after: &[K]) -> usize {
    match sel.checked_sub(1).map(|k| before.get(k)) {
        None => 0,
        Some(Some(key)) => after
            .iter()
            .position(|k| k == key)
            .map_or(sel.min(after.len()), |k| k + 1),
        Some(None) => after.len() + 1,
    }
}

/// The search's results in all, from every account's count: exact only when every one
/// was. None when any account could not say, rather than a number short by its share.
fn total_count(counts: &[Option<mail::SearchCount>]) -> Option<(usize, bool)> {
    counts.iter().try_fold((0, true), |(n, exact), count| {
        count.map(|c| (n + c.results, exact && c.exact))
    })
}

/// How many results a search has in all, from every account searched (`total_count`).
async fn count_search(
    executor: &gpui::BackgroundExecutor,
    asked: Vec<(Option<String>, Arc<mail::Client>)>,
    query: &str,
) -> Option<(usize, bool)> {
    let counts = futures::future::join_all(asked.into_iter().map(|(_, client)| {
        let q = query.to_string();
        within(executor, async move { client.search_count(&q) })
    }))
    .await;
    let counts: Vec<Option<mail::SearchCount>> = counts
        .into_iter()
        .map(|count| count.ok().flatten())
        .collect();
    total_count(&counts)
}

/// The last row's words: "See all results for “q”", with how many when the accounts said:
/// "about" when any of them could only estimate.
fn see_all_label(query: &str, count: Option<(usize, bool)>) -> String {
    let query = short(query, 40);
    match count {
        Some((1, true)) => t!("search-see-one", query = query),
        Some((n, true)) => t!(
            "search-see-count",
            n = n,
            count = crate::i18n::number(n as u64),
            query = query
        ),
        Some((n, false)) => t!(
            "search-see-about",
            n = n,
            count = crate::i18n::number(n as u64),
            query = query
        ),
        None => t!("search-see-all", query = query),
    }
    .to_string()
}

/// The "See all" row's words (`see_all_row`), if the results end in one: the held ones'
/// as they were, or, when the search found more than the panel shows (an account had more,
/// or `shown` fills it), this search's.
fn see_all_words(
    held: Option<&Held>,
    more: bool,
    shown: usize,
    query: &str,
    count: Option<(usize, bool)>,
) -> Option<String> {
    match held {
        Some(held) => held.see_all.clone(),
        None => (more || shown >= FINDER_HITS).then(|| see_all_label(query, count)),
    }
}

/// Whether an account said it has more than it answered with: a next page, or a full
/// page of `asked`.
fn has_more(answers: &[Answer], asked: usize) -> bool {
    answers.iter().any(|(_, result)| {
        result
            .as_ref()
            .is_ok_and(|(summaries, next)| next.is_some() || summaries.len() >= asked)
    })
}

/// The accounts' answers to a search as rows, newest first, each marked with its account
/// (`None`: the account shown). An account that failed is left out.
fn found_mails(answers: Vec<Answer>) -> Vec<Mail> {
    let mut mails: Vec<Mail> = answers
        .into_iter()
        .filter_map(|(account, result)| Some((account, result.ok()?.0)))
        .flat_map(|(account, summaries)| {
            summaries.into_iter().map(move |summary| match &account {
                Some(id) => listing::of_account::<Mail>(summary, id),
                None => Mail::from_summary(summary),
            })
        })
        .collect();
    mails.sort_by_key(|mail| std::cmp::Reverse(mail.timestamp_ms));
    mails
}

/// The rows of `after` above row `now` that were not in `before`: what went in above it.
fn inserted_above<K: PartialEq>(before: &[K], after: &[K], now: usize) -> Vec<usize> {
    (0..now.min(after.len()))
        .filter(|&k| !before.contains(&after[k]))
        .collect()
}

/// A mail as the panel searches it: its words lowercased once when the panel is first
/// typed in (`query::haystack`), what `Query::matches` asks of it, and where the mail is: in
/// the list on screen (`view` None) or kept for a mailbox.
pub(super) struct Searchable {
    text: String,
    /// The row's people, flags, labels and date: not its text or HTML.
    facts: Row,
    view: Option<View>,
    row: usize,
    identity: String,
}

/// What tells a thread apart in the search: its id, or the subject for sample mail.
fn identity(mail: &Mail) -> &str {
    mail.id.as_deref().unwrap_or(&mail.subject)
}

/// What `Query::matches` asks of a row, without its text, HTML or replies' bodies.
fn facts(row: &Row) -> Row {
    Row {
        sender: row.sender.clone(),
        sender_address: row.sender_address.clone(),
        subject: row.subject.clone(),
        unread: row.unread,
        starred: row.starred,
        has_attachments: row.has_attachments,
        labels: row.labels.clone(),
        account: row.account.clone(),
        timestamp_ms: row.timestamp_ms,
        header: row.header.clone(),
        earlier: row.earlier.clone(),
        ..Row::default()
    }
}

/// Each account's labels by name (lowercased), for a named `in:` (`Query::matches`):
/// `None` for the account shown.
#[derive(Default)]
pub(super) struct LabelIds(HashMap<Option<String>, Vec<(String, String)>>);

impl LabelIds {
    pub(super) fn id(&self, account: Option<&str>, name: &str) -> Option<String> {
        let name = name.to_lowercase();
        self.0
            .get(&account.map(str::to_string))?
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, id)| id.clone())
    }
}

/// The words of a search to light up where they are found: its plain words, and what
/// `subject:`, `from:`... look for, lowercased. Never a word it leaves out.
pub(super) fn found_words(query: &Query) -> Vec<String> {
    use nimbra_core::query::What;
    query
        .terms()
        .filter(|term| !term.not)
        .filter_map(|term| match &term.what {
            What::Text(w)
            | What::Subject(w)
            | What::From(w)
            | What::To(w)
            | What::Cc(w)
            | What::Bcc(w)
            | What::Filename(w) => Some(w.to_lowercase()),
            _ => None,
        })
        .filter(|w| !w.is_empty())
        .collect()
}

/// Where `words` start a word of `text` (any case): the ranges to light up, in order.
pub(crate) fn found_ranges(text: &str, words: &[String]) -> Vec<std::ops::Range<usize>> {
    if words.is_empty() {
        return Vec::new();
    }
    // The same bytes in lower case, so its positions are the text's.
    let lower = match text.to_lowercase() {
        lower if lower.len() == text.len() => lower,
        _ => text.to_ascii_lowercase(),
    };
    let mut found: Vec<std::ops::Range<usize>> = Vec::new();
    for word in words {
        for (at, _) in lower.match_indices(word.as_str()) {
            let end = at + word.len();
            let starts = lower[..at]
                .chars()
                .next_back()
                .is_none_or(|before| !before.is_alphanumeric());
            if starts && text.is_char_boundary(at) && text.is_char_boundary(end) {
                found.push(at..end);
            }
        }
    }
    found.sort_by_key(|r| (r.start, r.end));
    let mut merged: Vec<std::ops::Range<usize>> = Vec::new();
    for range in found {
        match merged.last_mut() {
            Some(last) if range.start <= last.end => last.end = last.end.max(range.end),
            _ => merged.push(range),
        }
    }
    merged
}

/// `text` starting a little before its first found word, with "…", when that word would
/// be out of sight at the line's start (a preview shows where the words are, as Gmail's).
pub(super) fn from_found(text: &str, words: &[String]) -> String {
    const BEFORE: usize = 24;
    let Some(first) = found_ranges(text, words).into_iter().next() else {
        return text.to_string();
    };
    if text[..first.start].chars().count() <= BEFORE * 2 {
        return text.to_string();
    }
    let start = text[..first.start]
        .char_indices()
        .rev()
        .nth(BEFORE)
        .map_or(0, |(at, _)| at);
    // From the next word, not the middle of one.
    let from = text[start..]
        .find(char::is_whitespace)
        .map_or(start, |gap| start + gap + 1)
        .min(first.start);
    format!("…{}", &text[from..])
}

/// A message's own text: its blocks before its quoted history (`quoted.rs`), unquoted.
fn own_text(blocks: &[nimbra_core::rich::Block]) -> impl Iterator<Item = &str> {
    let end = crate::quoted::history_block(blocks).unwrap_or(blocks.len());
    blocks[..end]
        .iter()
        .filter(|b| b.quote == 0)
        .map(|b| b.text.as_str())
}

/// Which of a conversation's messages the search found its words in, by its own text: 0
/// for the latest, `k + 1` for `earlier[k]`. `None` when its messages are not here, or
/// none says them.
pub(super) fn found_message(mail: &Mail, words: &[String]) -> Option<usize> {
    if words.is_empty() {
        return None;
    }
    std::iter::once(&mail.body[..])
        .chain(mail.earlier.iter().map(|e| &e.blocks[..]))
        .position(|blocks| own_text(blocks).any(|text| !found_ranges(text, words).is_empty()))
}

/// `found_message`, or else the first message whose quoted history has the words: which,
/// and whether only its history has them.
pub(super) fn found_place(mail: &Mail, words: &[String]) -> Option<(usize, bool)> {
    found_message(mail, words).map(|k| (k, false)).or_else(|| {
        std::iter::once(&mail.body[..])
            .chain(mail.earlier.iter().map(|e| &e.blocks[..]))
            .position(|blocks| {
                blocks
                    .iter()
                    .any(|b| !found_ranges(&b.text, words).is_empty())
            })
            .or_else(|| quoted_line(mail, words).map(|(k, _)| k))
            .map(|k| (k, true))
    })
}

/// The first line of a message's Gmail-style quoted history (`gmail_quote`, which its
/// blocks leave out: only its HTML has it) with the words, and which message: 0 for the
/// latest, `k + 1` for `earlier[k]`.
fn quoted_line(mail: &Mail, words: &[String]) -> Option<(usize, String)> {
    std::iter::once(mail.html.as_deref())
        .chain(mail.earlier.iter().map(|e| e.html.as_deref()))
        .enumerate()
        .filter_map(|(k, html)| Some((k, html.filter(|h| h.contains("gmail_quote"))?)))
        .find_map(|(k, html)| {
            let text = nimbra_core::signature::to_text(html);
            let line = text.lines().find(|l| !found_ranges(l, words).is_empty())?;
            Some((k, line.trim().to_string()))
        })
}

/// A result's preview: its own, or, when that lacks the words, the text of the message
/// that has them (as Gmail shows), started near them (`from_found`).
pub(super) fn found_preview(mail: &Mail, words: &[String]) -> String {
    // Drawn every frame for each row shown, and reading a quote parses its HTML: worked out
    // once for each result as it is (its messages, the words).
    type Key = (Option<String>, String, usize, usize, usize, Vec<String>);
    thread_local! {
        static MADE: std::cell::RefCell<HashMap<Key, String>> = Default::default();
    }
    if words.is_empty() {
        return mail.snippet.clone();
    }
    let key: Key = (
        mail.id.clone(),
        mail.snippet.clone(),
        mail.body.len(),
        mail.earlier.len(),
        mail.html.as_ref().map_or(0, String::len),
        words.to_vec(),
    );
    if let Some(made) = MADE.with(|m| m.borrow().get(&key).cloned()) {
        return made;
    }
    let made = preview_of(mail, words);
    MADE.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() > 1000 {
            m.clear();
        }
        m.insert(key, made.clone());
    });
    made
}

fn preview_of(mail: &Mail, words: &[String]) -> String {
    let says = |text: &&str| !found_ranges(text, words).is_empty();
    let messages =
        || std::iter::once(&mail.body[..]).chain(mail.earlier.iter().map(|e| &e.blocks[..]));
    let text = found_ranges(&mail.snippet, words)
        .is_empty()
        .then(|| {
            // A message's own text first; a quote of one only when none says them.
            found_message(mail, words)
                .and_then(|k| own_text(messages().nth(k)?).find(says))
                .or_else(|| messages().flatten().map(|b| b.text.as_str()).find(says))
                .map(|text| text.replace('\n', " "))
                .or_else(|| quoted_line(mail, words).map(|(_, line)| line))
        })
        .flatten();
    from_found(text.as_deref().unwrap_or(&mail.snippet), words)
}

/// `text` with the words found in it lit up, as Gmail lights them.
pub(super) fn lit(t: &Theme, text: impl Into<SharedString>, words: &[String]) -> AnyElement {
    let text: SharedString = text.into();
    let ranges = found_ranges(&text, words);
    if ranges.is_empty() {
        return text.into_any_element();
    }
    let style = gpui::HighlightStyle {
        background_color: Some(t.amber.opacity(0.4)),
        ..Default::default()
    };
    StyledText::new(text)
        .with_highlights(ranges.into_iter().map(|range| (range, style)))
        .into_any_element()
}

/// The key of the search panel's Trash and Spam switch, as shown (`input::AltTab`).
const ANYWHERE_KEY: &str = "⌥⇥";

/// The search the accounts are asked for `typed`: with `in:anywhere` added when it looks in
/// Trash and Spam too (unless typed already).
pub(super) fn sent_query(typed: &str, anywhere: bool) -> String {
    if anywhere && !mail::searches_anywhere(typed) {
        format!("{typed} {}", mail::ANYWHERE)
    } else {
        typed.to_string()
    }
}

/// Whether the search leaves `mail` out, listed in `view`: what is in Trash or Spam, as
/// the servers' searches (and All results) do.
fn hidden_in_view(view: View, mail: &Mail) -> bool {
    nimbra_core::mail::Bin::of_view(view).is_some()
        || nimbra_core::mail::Bin::of_labels(&mail.labels).is_some()
}

/// What the search panel and the list search for, read in the language shown
/// (`when::date_words`). `None` while there is nothing to search for yet.
pub(super) fn read_query(text: &str) -> Option<Query> {
    Query::parse_with(text, &crate::when::date_words())
        .ok()
        .filter(|q| !q.is_empty())
}

/// Whether sample mail is found by a search, as a provider would find it.
pub(super) fn sample_found(mail: &Mail, query: &str) -> bool {
    read_query(query).is_some_and(|query| {
        let text = nimbra_core::query::haystack(mail);
        query.matches(mail, &text, nimbra_core::query::today(), |_| None) == Some(true)
    })
}

/// The entries the search surely finds (`Query::matches`), newest first, at most `limit`.
pub(super) fn matching(
    index: &[Searchable],
    query: &Query,
    labels: &LabelIds,
    limit: usize,
) -> Vec<usize> {
    let today = nimbra_core::query::today();
    // Trash and Spam only when the search says to look there (`in:`), as the servers.
    let anywhere = query.has_place();
    let mut found: Vec<usize> = (0..index.len())
        .filter(|&k| {
            let entry = &index[k];
            if !anywhere && super::kept::hidden_from_search(&entry.facts.labels) {
                return false;
            }
            let account = entry.facts.account.as_deref();
            query.matches(&entry.facts, &entry.text, today, |name| {
                labels.id(account, name)
            }) == Some(true)
        })
        .collect();
    found.sort_by(|a, b| {
        index[*b]
            .facts
            .timestamp_ms
            .cmp(&index[*a].facts.timestamp_ms)
    });
    found.truncate(limit);
    found
}

impl Nimbra {
    /// Whether there is more than one account to search.
    pub(super) fn several_accounts(&self) -> bool {
        !self.is_demo() && self.settings.accounts.len() >= 2
    }

    /// The accounts a search started here looks in: the search's own, every account's
    /// from All inboxes (and every account's other mailboxes), or the account shown.
    fn search_scope_here(&self) -> Scope {
        if !self.several_accounts() {
            Scope::Account(self.account_id.clone())
        } else if self.mailbox.base() == View::Search {
            self.search_scope.clone()
        } else if self.mailbox.is_every() {
            Scope::All
        } else {
            Scope::Account(self.account_id.clone())
        }
    }

    /// The accounts the search panel searches: as picked, or as where the window is.
    pub(super) fn scope(&self) -> Scope {
        self.finder_scope
            .clone()
            .unwrap_or_else(|| self.search_scope_here())
    }

    /// Whether a thread is in the accounts searched.
    fn in_scope(&self, scope: &Scope, mail: &Mail) -> bool {
        match scope {
            Scope::All => true,
            Scope::Account(id) => self.account_of(mail) == id,
        }
    }

    /// Picks the accounts the search panel searches, and searches them.
    pub(super) fn set_scope(&mut self, scope: Scope, cx: &mut Context<Self>) {
        if self.scope() == scope {
            return;
        }
        self.finder_scope = Some(scope);
        self.finder_changed(cx);
    }

    /// Tab and Shift-Tab: the next or previous of All accounts and each account.
    pub(super) fn step_scope(&mut self, delta: isize, cx: &mut Context<Self>) {
        let scopes: Vec<Scope> = std::iter::once(Scope::All)
            .chain(
                self.settings
                    .accounts
                    .iter()
                    .map(|account| Scope::Account(account.id.clone())),
            )
            .collect();
        let now = scopes.iter().position(|s| *s == self.scope()).unwrap_or(0) as isize;
        let next = (now + delta).rem_euclid(scopes.len() as isize) as usize;
        self.finder_scope_scroll.scroll_to_item(next);
        self.set_scope(scopes[next].clone(), cx);
    }

    /// The chip a search starts with: the folder or label the window is in, or Sent,
    /// Drafts, Done, Spam, Trash or Starred; none from an inbox, All Mail or a search, which
    /// search all mail, as Gmail does.
    fn place_here(&self) -> Option<Within> {
        let view = self.mailbox;
        let (word, icon) = match view.base() {
            View::Sent => ("in:sent".to_string(), "send"),
            View::Drafts => ("in:drafts".to_string(), "draft"),
            View::Done => ("in:done".to_string(), "done"),
            View::Spam => ("in:spam".to_string(), "ban"),
            View::Trash => ("in:trash".to_string(), "trash"),
            View::Starred => ("is:starred".to_string(), "star"),
            // By its whole name, which search finds it by (its title may be without the
            // inbox's or Proton Mail Bridge's part); as the sidebar draws it: a folder on
            // accounts that keep folders.
            View::Label(index) => {
                let whole = match view {
                    View::Every(_) => self.every_labels.get(index).map(|l| l.name.clone()),
                    _ => self.labels.get(index).map(|l| l.name.clone()),
                }?;
                let folder = self.shows_folders() && !self.proton_tag(view);
                (in_word(&whole), if folder { "folder" } else { "tag" })
            }
            _ => return None,
        };
        Some(Within {
            word,
            name: self.title(view),
            icon,
        })
    }

    /// Which account a result is from, when results mix accounts: its face, as the
    /// account chips draw it, with its address on hover.
    pub(super) fn account_mark(
        &self,
        t: &Theme,
        mail: &Mail,
        id: impl Into<gpui::ElementId>,
    ) -> Option<gpui::AnyElement> {
        let account = self.account_of(mail);
        let account = self.settings.accounts.iter().find(|a| a.id == account)?;
        Some(
            div()
                .id(id)
                .flex_none()
                .child(account_face(
                    &account.email,
                    self.photos.get(&account.id),
                    14.,
                ))
                .tooltip(tip(t.dark, account.email.clone(), ""))
                .into_any_element(),
        )
    }

    /// Backspace at the start of the field, or the chip's ✕: the search looks everywhere.
    pub(super) fn drop_place(&mut self, cx: &mut Context<Self>) {
        if self.finder_place.take().is_some() {
            self.finder_changed(cx);
        }
    }

    /// The search run for what is typed: in the language's dates, written the way every
    /// account reads it (`Query`), after the chip's place unless it says where itself.
    /// As typed while it is no search yet.
    pub(super) fn searched(&self, typed: &str) -> String {
        let typed = typed.trim();
        let Some(query) = read_query(typed) else {
            return typed.to_string();
        };
        match &self.finder_place {
            // Not with the Trash and Spam switch on: it looks everywhere.
            Some(place) if !query.has_place() && !self.search_anywhere => {
                format!("{} {query}", place.word)
            }
            _ => query.to_string(),
        }
    }

    /// The chip, while it applies: what is typed does not say where itself.
    fn place_shown(&self, typed: &str) -> Option<&Within> {
        self.finder_place
            .as_ref()
            .filter(|_| !self.search_anywhere && read_query(typed).is_none_or(|q| !q.has_place()))
    }

    /// What the panel offers to finish the search word at the end of `typed`: the
    /// folders and labels of the accounts searched for `in:`, people for `from:`, `to:`,
    /// `cc:`, `bcc:` and `with:`; and the word picking one finishes.
    fn completions(&self, typed: &str) -> (Option<String>, Vec<Within>, Vec<Person>) {
        let Some((_, key, lower, value)) = last_word(typed) else {
            return (None, Vec::new(), Vec::new());
        };
        if PERSON_KEYS.contains(&lower.as_str()) {
            if value.is_empty() {
                return (Some(key), Vec::new(), Vec::new());
            }
            let people = self
                .match_contacts(&value, &[])
                .into_iter()
                .filter(|p| nimbra_core::mail::is_address(&p.address))
                .take(PEOPLE)
                .map(|p| Person {
                    address: p.address.to_lowercase(),
                    name: p.name,
                    authenticity: self.vouched(&p.address),
                })
                .collect();
            return (Some(key), Vec::new(), people);
        }
        let value = value.to_lowercase();
        let minus = if key.starts_with('-') { "-" } else { "" };
        let system = [
            (View::Inbox, "in:inbox", "inbox"),
            (View::Sent, "in:sent", "send"),
            (View::Drafts, "in:drafts", "draft"),
            (View::Done, "in:done", "done"),
            (View::Starred, "is:starred", "star"),
            (View::Spam, "in:spam", "ban"),
            (View::Trash, "in:trash", "trash"),
        ]
        .into_iter()
        .map(|(view, word, icon)| (self.title(view), word.to_string(), icon));
        let scope = self.scope();
        let folders = !self.is_demo()
            && match &scope {
                Scope::All => self
                    .settings
                    .accounts
                    .iter()
                    .all(|a| self.has_folders(&a.id)),
                Scope::Account(id) => self.has_folders(id),
            };
        let label_icon = if folders { "folder" } else { "tag" };
        // Under All inboxes, every account's labels by their whole names (as the sidebar).
        let every = matches!(scope, Scope::All) && self.several_accounts();
        // Each with the place it has on Proton Mail Bridge (none elsewhere).
        let labels: Vec<(String, Option<keyboard::Proton>)> = match scope {
            Scope::All if self.several_accounts() => self
                .every_labels
                .iter()
                .map(|l| (l.name.clone(), None))
                .collect(),
            Scope::Account(id) if id != self.account_id => self
                .account_labels
                .get(&id)
                .map(|labels| labels.iter().map(|l| (l.name.clone(), l.proton)).collect())
                .unwrap_or_default(),
            _ => self
                .labels
                .iter()
                .map(|l| (l.name.clone(), l.proton))
                .collect(),
        };
        // Shown as the sidebar names them (one inside the inbox, or in Proton Mail Bridge's
        // Folders or Labels, without that part), looked for by their whole names.
        let holder = keyboard::inbox_holder(labels.iter().map(|(name, _)| name.as_str()))
            .map(str::to_string);
        let proton = !every && labels.iter().any(|(_, place)| place.is_some());
        let holders = keyboard::Holders {
            inbox: holder.as_deref(),
            proton,
        };
        let places = system
            .chain(labels.iter().map(|(name, place)| {
                let shown = keyboard::shown_label(name, holders);
                let icon = match place {
                    Some(keyboard::Proton::Labels) => "tag",
                    _ => label_icon,
                };
                (shown.to_string().into(), in_word(name), icon)
            }))
            .filter(|(name, word, _)| {
                name.to_lowercase().contains(&value) || word[3..].contains(&value)
            })
            .take(8)
            .map(|(name, word, icon)| Within {
                word: format!("{minus}{word}"),
                name,
                icon,
            })
            .collect();
        (Some(key), places, Vec::new())
    }

    /// Finishes the search word being typed with `word` (a person's address after its key,
    /// or a place's own word), ready for the next.
    fn complete_with(&mut self, word: String, cx: &mut Context<Self>) {
        let typed = self.finder.read(cx).text().to_string();
        let Some((start, ..)) = last_word(&typed) else {
            return;
        };
        let text = finished(&typed, start, &word);
        self.finder
            .update(cx, |input, cx| input.set(text, usize::MAX, cx));
        self.finder_changed(cx);
        self.pending_focus = Some(self.finder.read(cx).focus_handle(cx));
    }

    /// A search tip picked: its search word in the field, to go on typing. An example of
    /// several words is only shown.
    fn use_tip(&mut self, tip: &str, cx: &mut Context<Self>) {
        if tip.contains(' ') {
            return;
        }
        let text = if tip.ends_with(':') {
            tip.to_string()
        } else {
            format!("{tip} ")
        };
        self.finder
            .update(cx, |input, cx| input.set(text, usize::MAX, cx));
        self.finder_changed(cx);
        self.pending_focus = Some(self.finder.read(cx).focus_handle(cx));
    }

    /// The rows offered above the conversations: people, or places.
    fn suggestions(&self) -> usize {
        self.finder_people.len() + self.finder_places.len()
    }

    /// / or ⌘F: the search panel.
    pub(super) fn focus_search(&mut self, cx: &mut Context<Self>) {
        if self.compose.is_some()
            || self.modal_open()
            || matches!(self.status, Status::SignedOut | Status::SigningIn)
        {
            return;
        }
        self.menu = None;
        self.palette = false;
        self.finder_open = true;
        self.finder_index = None;
        self.finder_scope = None;
        self.finder_place = self.place_here();
        let query = self.typed_query();
        self.finder
            .update(cx, |input, cx| input.set(query, usize::MAX, cx));
        self.finder_changed(cx);
        self.pending_focus = Some(self.finder.read(cx).focus_handle(cx));
        // The row of accounts is measured as it is first drawn: drawn once more, its edges
        // know whether there is more to scroll to.
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(16))
                .await;
            this.update(cx, |_, cx| cx.notify()).ok();
        })
        .detach();
        cx.notify();
    }

    /// Closes the search panel, its results with it. The accounts picked there stay for the
    /// search it runs (`run_search` lets go of them) and are let go when it opens again.
    pub(super) fn close_finder(&mut self, cx: &mut Context<Self>) {
        self.finder_open = false;
        self.finder_index = None;
        self.reset_finder_search();
        self.finder_hits.clear();
        self.finder_people.clear();
        self.finder_places.clear();
        self.finder_complete = None;
        self.finder_sel = 0;
        self.pending_focus = Some(self.focus.clone());
        crate::memory::settle();
        cx.notify();
    }

    /// Lets go of the panel's search: answers still on their way are no longer wanted.
    fn reset_finder_search(&mut self) {
        self.finder_gen += 1;
        self.finder_coming = Coming::default();
        self.finder_held = None;
        self.finder_more = false;
        self.finder_count = None;
    }

    /// What was typed changed: results from the mail on this Mac at once, then the mail kept
    /// on this Mac and (after a short pause) the accounts' own search, each put in at its
    /// dates.
    pub(super) fn finder_changed(&mut self, cx: &mut Context<Self>) {
        let typed = self.finder.read(cx).text().trim_start().to_string();
        let query = sent_query(&self.searched(&typed), self.search_anywhere);
        // The "See all" row as it is, kept with the results on screen if they are held.
        let see_all = match &self.finder_held {
            Some(held) => held.see_all.clone(),
            None => self.see_all_row(),
        };
        self.reset_finder_search();
        self.finder_query = typed.trim().to_string();
        self.pictures.new_view(std::time::Instant::now());
        // The people (or places) for what is typed, at once: they are known here, and stay
        // as the conversations come in under them. A search word being typed offers what
        // finishes it.
        let (complete, places, completing) = self.completions(&typed);
        let people = match complete {
            Some(_) => completing,
            None => self.people_for(typed.trim()),
        };
        self.finder_complete = complete;
        if people != self.finder_people || places != self.finder_places {
            self.finder_people = people;
            self.finder_places = places;
            self.finder_sel = self.first_row();
        }
        let generation = self.finder_gen;
        // Offline with conversations off, the kept mail's conversations stand in for the
        // servers' messages (`kept_hits`): the messages listed here are left out, so the
        // two are never mixed.
        let local = if self.messages_in(View::Search) && self.offline {
            Vec::new()
        } else {
            self.local_hits(&query, generation, cx)
        };
        // Then the mail kept on this Mac, older than what is in memory, offline too.
        self.kept_hits(&query, generation, cx);
        let searching = self.finder_query.chars().count() >= 2 && self.connection.is_some();
        self.finder_coming.server = searching;
        // Too few yet to fill the panel, with more on its way: the last results stay and
        // these wait with whatever comes next (`add_hits`), so the panel does not drop to a
        // row or two between letters.
        // Of the last results, only those that show this search's words stay meanwhile: a
        // result for "pr" is no result for "proud".
        let words = read_query(&self.finder_query).map_or_else(Vec::new, |q| found_words(&q));
        self.finder_hits.retain(|hit| {
            let says = |text: &str| !found_ranges(text, &words).is_empty();
            says(&hit.sender) || says(&hit.subject) || says(&found_preview(&hit.mail, &words))
        });
        if !self.finder_hits.is_empty() && holds(local.len(), self.finder_coming.here()) {
            self.finder_held = Some(Held {
                pending: local,
                see_all,
            });
        } else {
            self.show_gathered(local);
            self.fill_hits(cx);
        }
        cx.notify();
        if !searching {
            return;
        }
        let asked = self.searched_clients();
        let messages = self.messages_in(View::Search);
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(350))
                .await;
            if this
                .update(cx, |this, _| this.finder_gen != generation)
                .unwrap_or(true)
            {
                return;
            }
            // A deadline each, so that one account cannot hold up the others.
            let executor = cx.background_executor().clone();
            let mut pending: futures::stream::FuturesUnordered<_> = asked
                .iter()
                .cloned()
                .map(|(account, client)| {
                    let q = query.clone();
                    let page = within(&executor, async move {
                        crate::checking::searching(View::Search, || {
                            super::mailbox::list_page(
                                &*client,
                                View::Search,
                                Some(&q),
                                PANEL_PAGE,
                                None,
                                messages,
                            )
                        })
                    });
                    async move { (account, page.await) }
                })
                .collect();
            // What every account has answered after a moment (all of them, if they are in by
            // then), together; then each slower account's results as they come.
            let mut answers = crate::checking::answered_within(
                &executor,
                &mut pending,
                crate::checking::SEARCH_GRACE,
            )
            .await;
            loop {
                let more = !pending.is_empty();
                let beyond = has_more(&answers, PANEL_PAGE);
                // Gmail's results do not say whether they have files: asked apart, after.
                let runs: Vec<(Option<String>, Vec<String>, i64)> = answers
                    .iter()
                    .filter_map(|(account, result)| {
                        let (summaries, _) = result.as_ref().ok()?;
                        summaries
                            .iter()
                            .any(|s| s.has_attachments.is_none())
                            .then(|| {
                                let ids = summaries.iter().map(|s| s.id.clone()).collect();
                                let newest =
                                    summaries.iter().map(|s| s.timestamp_ms).max().unwrap_or(0);
                                (account.clone(), ids, newest)
                            })
                    })
                    .collect();
                let mails = found_mails(std::mem::take(&mut answers));
                let wanted = this
                    .update(cx, |this, cx| {
                        if this.finder_gen != generation {
                            return false;
                        }
                        // Searching until the last account has answered (or failed).
                        this.finder_coming.server = more;
                        this.finder_more |= beyond;
                        this.add_hits(mails.iter().map(Hit::from_mail).collect());
                        this.fill_hits(cx);
                        for (account, ids, newest) in runs.iter().cloned() {
                            let account = account.unwrap_or_else(|| this.account_id.clone());
                            let label = Some(query.clone());
                            this.ask_files(account, View::Search, label, ids, newest, cx);
                        }
                        cx.notify();
                        true
                    })
                    .unwrap_or(false);
                if !wanted {
                    return;
                }
                let Some(answer) = pending.next().await else {
                    break;
                };
                answers = vec![answer];
            }
            // Then how many results each account has in all, asked once every page is in so
            // that counting never holds the results back (an IMAP account answers from the
            // search it has just run). The row's words change once, with every count in.
            let total = count_search(&executor, asked, &query).await;
            this.update(cx, |this, cx| {
                if this.finder_gen == generation {
                    this.finder_count = total;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// The accounts searched: each one, or the one picked. `None` for the account shown,
    /// whose rows carry no account.
    fn searched_clients(&self) -> Vec<(Option<String>, Arc<mail::Client>)> {
        match self.scope() {
            Scope::All if self.several_accounts() => self
                .every_accounts(View::ALL_INBOXES)
                .into_iter()
                .map(|(id, client, _)| (Some(id), client))
                .collect(),
            Scope::Account(id) if id != self.account_id => self
                .client_for(Some(&id))
                .map(|client| (Some(id), client))
                .into_iter()
                .collect(),
            _ => self
                .connection
                .clone()
                .map(|c| (None, c))
                .into_iter()
                .collect(),
        }
    }

    /// The words of the "See all" row that ends the results, if they end in one: when the
    /// search found more than the panel shows (an account had more, or the panel is full).
    /// While the last search's results are held, their row stays as it was.
    fn see_all_row(&self) -> Option<String> {
        see_all_words(
            self.finder_held.as_ref(),
            self.finder_more,
            self.finder_hits.len(),
            &self.finder_query,
            self.finder_count,
        )
    }

    /// The row highlighted as results come: All results, so Return opens every one; the
    /// first suggestion while a search word is being finished (`in:`, `from:`).
    fn first_row(&self) -> usize {
        usize::from(self.finder_complete.is_some() && self.suggestions() > 0)
    }

    /// Some of this search's results, from any source: while the last search's are held,
    /// gathered with this search's others, and shown in their place once they fill the
    /// panel or nothing more is coming; otherwise put in the list on screen at their dates.
    /// Whoever calls it has marked its source as answered (`finder_coming`) first.
    /// Sets whether results have files attached, as `attachment_flags` found, on those of
    /// `account` that do not know, shown or held.
    pub(super) fn take_hit_flags(&mut self, account: &str, found: &HashMap<&str, bool>) {
        let shown = self.account_id.clone();
        let held = self.finder_held.as_mut().map(|held| &mut held.pending);
        for hit in self
            .finder_hits
            .iter_mut()
            .chain(held.into_iter().flatten())
        {
            let mail = &mut hit.mail;
            if mail.account.as_deref().unwrap_or(&shown) == account
                && mail.has_attachments.is_none()
                && let Some(has) = mail.id.as_deref().and_then(|id| found.get(id))
            {
                mail.has_attachments = Some(*has);
            }
        }
    }

    /// Results shown whose subject and preview lack the search's words get their messages
    /// (the kept mail's, else the server's), so their preview shows the one that has them
    /// (`found_preview`). Each once.
    pub(super) fn fill_hits(&mut self, cx: &mut Context<Self>) {
        let words = read_query(&self.finder_query).map_or_else(Vec::new, |q| found_words(&q));
        if words.is_empty() {
            return;
        }
        let lacks = |text: &str| found_ranges(text, &words).is_empty();
        let mut asked = Vec::new();
        for hit in &self.finder_hits {
            let mail = &hit.mail;
            let Some(id) = mail.id.clone().filter(|_| !mail.loaded) else {
                continue;
            };
            let account = self.account_of(mail).to_string();
            if !lacks(&mail.subject)
                || !lacks(&mail.snippet)
                || !self.finder_filled.insert((id.clone(), account.clone()))
            {
                continue;
            }
            let db = self.db_of(&account);
            let client = self.client_for(Some(&account));
            asked.push((id, account, db, client));
        }
        if asked.is_empty() {
            return;
        }
        cx.spawn(async move |this, cx| {
            let got = cx
                .background_spawn(async move {
                    asked
                        .into_iter()
                        .filter_map(|(id, account, db, client)| {
                            let kept = db
                                .and_then(|db| db.thread(&id).ok().flatten())
                                .filter(|row| row.loaded);
                            let row = match kept {
                                Some(row) => row,
                                None => {
                                    let messages = nimbra_core::quota::background(|| {
                                        super::mailbox::read_row(&*client?, &id).ok()
                                    })?;
                                    let mut row = nimbra_core::listing::Row::default();
                                    row.fill(messages);
                                    row
                                }
                            };
                            Some((id, account, row))
                        })
                        .collect::<Vec<_>>()
                })
                .await;
            this.update(cx, |this, cx| {
                for (id, account, row) in got {
                    let shown = this.account_id.clone();
                    for hit in &mut this.finder_hits {
                        let own = hit.mail.account.clone().unwrap_or_else(|| shown.clone());
                        if hit.mail.id.as_deref() == Some(id.as_str()) && own == account {
                            hit.mail.body = row.body.clone();
                            // Not `loaded`: only what the preview needs.
                            hit.mail.earlier = row.earlier.clone();
                            hit.mail.html = row.html.clone();
                        }
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The search's rows whose subject and preview lack its words get their messages from
    /// the kept mail, at once, so their preview shows the one that has them (the servers'
    /// copies come with `prefetch`, for the top rows).
    pub(super) fn fill_found_rows(&mut self, cx: &mut Context<Self>) {
        if self.mailbox.base() != View::Search || self.search_words.is_empty() {
            return;
        }
        let lacks = |text: &str| found_ranges(text, &self.search_words).is_empty();
        let asked: Vec<(String, String, Arc<nimbra_core::mailstore::MailStore>)> = self
            .mails
            .iter()
            .filter(|m| !m.loaded && lacks(&m.subject) && lacks(&m.snippet))
            .filter_map(|m| {
                let account = self.account_of(m).to_string();
                Some((m.id.clone()?, account.clone(), self.db_of(&account)?))
            })
            .collect();
        if asked.is_empty() {
            return;
        }
        let query = self.query.clone();
        cx.spawn(async move |this, cx| {
            let got = cx
                .background_spawn(async move {
                    asked
                        .into_iter()
                        .filter_map(|(id, account, db)| {
                            let row = db.thread(&id).ok().flatten().filter(|r| r.loaded)?;
                            Some((id, account, row))
                        })
                        .collect::<Vec<_>>()
                })
                .await;
            this.update(cx, |this, cx| {
                if this.query != query {
                    return;
                }
                for (id, account, row) in got {
                    if let Some(at) = this.row_of(&id, &account)
                        && !this.mails[at].loaded
                    {
                        // Not `loaded`: only what the preview needs.
                        this.mails[at].body = row.body.clone();
                        this.mails[at].earlier = row.earlier.clone();
                        this.mails[at].html = row.html.clone();
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn add_hits(&mut self, mut found: Vec<Hit>) {
        // Of two copies of a result, the one with its messages (the kept mail's) is kept,
        // for its preview (`found_preview`), whichever came first.
        let shown = self.account_id.clone();
        let key = |mail: &Mail| {
            let account = mail.account.clone().unwrap_or_else(|| shown.clone());
            (identity(mail).to_string(), account)
        };
        let mut listed: Vec<&mut Hit> = self.finder_hits.iter_mut().collect();
        if let Some(held) = self.finder_held.as_mut() {
            listed.extend(held.pending.iter_mut());
        }
        for hit in &mut found {
            let this = key(&hit.mail);
            for old in listed.iter_mut() {
                if key(&old.mail) != this {
                    continue;
                }
                if hit.mail.loaded && !old.mail.loaded {
                    old.mail = hit.mail.clone();
                } else if old.mail.loaded && !hit.mail.loaded {
                    hit.mail = old.mail.clone();
                }
            }
        }
        let Some(mut held) = self.finder_held.take() else {
            self.add_shown(found);
            return;
        };
        add_new(
            &mut held.pending,
            found,
            |hit| self.hit_key(hit),
            |hit| hit.mail.timestamp_ms,
            FINDER_HITS,
        );
        if holds(held.pending.len(), self.finder_coming.here()) {
            self.finder_held = Some(held);
        } else {
            self.show_gathered(held.pending);
        }
    }

    /// Shows this search's own results, from the top, in place of whatever was shown.
    fn show_gathered(&mut self, hits: Vec<Hit>) {
        self.finder_hits = hits;
        self.finder_sel = self.first_row();
        // At once rather than at the next layout, so that results coming before it see the
        // list at its top (`finder_anchor`).
        self.finder_scroll.set_offset(gpui::point(px(0.), px(0.)));
    }

    /// Results put in the list on screen at their dates, newest first and at most
    /// `FINDER_HITS`. The highlight stays on its result; scrolled down, the row held in
    /// place (`finder_anchor`) stays where it is on screen.
    fn add_shown(&mut self, found: Vec<Hit>) {
        if found.is_empty() {
            return;
        }
        let anchor = self.finder_anchor();
        let before: Vec<HitKey> = self.finder_hits.iter().map(|h| self.hit_key(h)).collect();
        let previews: Vec<bool> = self.finder_hits.iter().map(Hit::has_preview).collect();
        let mut hits = std::mem::take(&mut self.finder_hits);
        add_new(
            &mut hits,
            found,
            |hit| self.hit_key(hit),
            |hit| hit.mail.timestamp_ms,
            FINDER_HITS,
        );
        let after: Vec<HitKey> = hits.iter().map(|h| self.hit_key(h)).collect();
        let people = self.suggestions();
        self.finder_sel = selection_with_people(self.finder_sel, people, &before, &after);
        // Rows that are new above the one held move it down by their heights; each is as
        // tall as a row drawn before with a preview line, or without one, like it.
        if let Some((key, height)) = anchor
            && let Some(now) = after.iter().position(|k| *k == key)
        {
            let drawn = |preview: bool| {
                let k = previews.iter().position(|p| *p == preview)?;
                self.finder_scroll
                    .bounds_for_item(k + self.first_hit_child())
            };
            let moved: f32 = inserted_above(&before, &after, now)
                .into_iter()
                .map(|k| {
                    drawn(hits[k].has_preview()).map_or(height, |b| from_screen(b.size.height))
                })
                .sum();
            if moved > 0. {
                let offset = self.finder_scroll.offset();
                self.finder_scroll
                    .set_offset(gpui::point(offset.x, offset.y - to_screen(moved)));
            }
        }
        self.finder_hits = hits;
    }

    /// The people offered for what is typed, best first, at most `PEOPLE`, never the user's
    /// own addresses: Apple Contacts while it is on, then those the accounts learnt from
    /// mail (`match_contacts`, as the composer suggests them). The one place the panel's
    /// people come from. From memory alone: no network.
    fn people_for(&self, query: &str) -> Vec<Person> {
        if !offers_people(query) {
            return Vec::new();
        }
        let mut people: Vec<Person> = self
            .match_contacts(query.trim(), &[])
            .into_iter()
            .filter(|p| nimbra_core::mail::people_search_query(&p.address).is_some())
            .take(PEOPLE)
            .map(|p| Person {
                address: p.address.to_lowercase(),
                name: p.name,
                authenticity: mail::Authenticity::Unknown,
            })
            .collect();
        for person in &mut people {
            person.authenticity = self.vouched(&person.address);
        }
        people
    }

    /// `Pass` when mail on this Mac from `address` passed DMARC, else `Unknown`: someone
    /// known only from mail that did not wears no picture that needs a pass.
    fn vouched(&self, address: &str) -> mail::Authenticity {
        let passed = self
            .mails
            .iter()
            .chain(self.cache.values().flatten())
            .flat_map(|mail| {
                std::iter::once(&mail.header).chain(mail.earlier.iter().map(|e| &e.header))
            })
            .any(|header| {
                header.authenticity == mail::Authenticity::Pass
                    && header.from.address.eq_ignore_ascii_case(address)
            });
        if passed {
            mail::Authenticity::Pass
        } else {
            mail::Authenticity::Unknown
        }
    }

    /// The panel's child that is the first conversation: after "All results", the people
    /// (with their title) and the Conversations title.
    fn first_hit_child(&self) -> usize {
        let people = self.suggestions();
        2 + if people > 0 { 1 + people } else { 0 }
    }

    /// What tells a result apart: its thread and its account.
    fn hit_key(&self, hit: &Hit) -> HitKey {
        (
            identity(&hit.mail).to_string(),
            self.account_of(&hit.mail).to_string(),
        )
    }

    /// The result to hold in place on screen while more go in above it, and its height:
    /// the highlighted one if it is in view, otherwise the first in view. None at the top of
    /// the results (those that go in above show there), when that is "All results"
    /// (nothing ever goes in above it), or before the panel is laid out.
    fn finder_anchor(&self) -> Option<(HitKey, f32)> {
        let scroll = &self.finder_scroll;
        let view = scroll.bounds();
        if view.size.height <= px(0.)
            || !super::list::scrolled_down(-from_screen(scroll.offset().y))
        {
            return None;
        }
        // The results' rows come after "All results", the people and the Conversations title.
        let first = self.first_hit_child();
        let in_view = |k: usize| {
            scroll
                .bounds_for_item(k + first)
                .filter(|b| b.bottom() > view.top() && b.top() < view.bottom())
        };
        let highlighted = self.finder_sel.checked_sub(1 + self.suggestions());
        if self.finder_sel == 0
            && scroll
                .bounds_for_item(0)
                .is_some_and(|b| b.bottom() > view.top())
        {
            return None;
        }
        let (k, bounds) = highlighted
            .and_then(|k| Some((k, in_view(k)?)))
            .or_else(|| (0..self.finder_hits.len()).find_map(|k| Some((k, in_view(k)?))))?;
        let hit = self.finder_hits.get(k)?;
        Some((self.hit_key(hit), from_screen(bounds.size.height)))
    }

    /// Mail on this Mac the search surely finds (`matching`), newest first. A small corpus
    /// is searched at once; a large one off the main thread (`finder_coming`), its hits put
    /// in when they come if nothing was typed since.
    fn local_hits(&mut self, query: &str, generation: u64, cx: &mut Context<Self>) -> Vec<Hit> {
        let Some(query) = read_query(query) else {
            return Vec::new();
        };
        let index = match &self.finder_index {
            Some(index) => index.clone(),
            None => {
                let index: Arc<[Searchable]> = self.searchables().into();
                self.finder_index = Some(index.clone());
                index
            }
        };
        let labels = self.label_ids();
        if index.len() <= SEARCH_INLINE {
            return self.hits_at(&index, &matching(&index, &query, &labels, LOCAL_HITS));
        }
        self.finder_coming.local = true;
        cx.spawn(async move |this, cx| {
            let found = {
                let index = index.clone();
                cx.background_spawn(async move { matching(&index, &query, &labels, LOCAL_HITS) })
                    .await
            };
            this.update(cx, |this, cx| {
                if this.finder_gen != generation {
                    return;
                }
                this.finder_coming.local = false;
                let hits = this.hits_at(&index, &found);
                this.add_hits(hits);
                this.fill_hits(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
        Vec::new()
    }

    /// Every account's labels by name (`LabelIds`).
    pub(super) fn label_ids(&self) -> LabelIds {
        let named = |labels: &[mail::Label]| {
            labels
                .iter()
                .map(|l| (l.name.to_lowercase(), l.id.clone()))
                .collect()
        };
        let mut ids: HashMap<Option<String>, Vec<(String, String)>> = self
            .account_labels
            .iter()
            .map(|(account, labels)| (Some(account.clone()), named(labels)))
            .collect();
        ids.insert(Some(self.account_id.clone()), named(&self.labels));
        ids.insert(None, named(&self.labels));
        LabelIds(ids)
    }

    /// Every mail on this Mac once, with its text to search.
    fn searchables(&self) -> Vec<Searchable> {
        let (shown, anywhere) = (self.mailbox, self.search_anywhere);
        let listed = self
            .mails
            .iter()
            .enumerate()
            .filter(move |(_, mail)| anywhere || !hidden_in_view(shown, mail))
            .map(|(row, mail)| (None, row, mail));
        let kept = self.cache.iter().flat_map(|(view, mails)| {
            mails
                .iter()
                .enumerate()
                .filter(move |(_, mail)| anywhere || !hidden_in_view(*view, mail))
                .map(move |(row, mail)| (Some(*view), row, mail))
        });
        let mut seen = HashSet::new();
        listed
            .chain(kept)
            .filter(|(_, _, mail)| seen.insert(identity(mail)))
            .map(|(view, row, mail)| Searchable {
                text: nimbra_core::query::haystack(mail),
                facts: facts(mail),
                view,
                row,
                identity: identity(mail).to_string(),
            })
            .collect()
    }

    /// The hits for these entries, leaving out any whose mail has moved since.
    fn hits_at(&self, index: &[Searchable], found: &[usize]) -> Vec<Hit> {
        let scope = self.scope();
        found
            .iter()
            .filter_map(|&k| {
                let entry = &index[k];
                let mail = match entry.view {
                    None => self.mails.get(entry.row),
                    Some(view) => self.cache.get(&view)?.get(entry.row),
                }?;
                (identity(mail) == entry.identity && self.in_scope(&scope, mail))
                    .then(|| Hit::from_mail(mail))
            })
            .collect()
    }

    /// Removes one search from the recent ones.
    fn forget_search(&mut self, query: &str, cx: &mut Context<Self>) {
        self.settings.recent_searches.retain(|q| q != query);
        let rows = self.settings.recent_searches.len() + SEARCH_TIPS.len();
        self.finder_sel = self.finder_sel.min(rows.saturating_sub(1));
        self.save_settings(cx);
        cx.notify();
    }

    pub(super) fn finder_step(&mut self, delta: isize, cx: &mut Context<Self>) {
        let empty = self.finder.read(cx).text().trim().is_empty();
        let rows = if empty {
            self.settings.recent_searches.len() + SEARCH_TIPS.len()
        } else {
            self.finder_hits.len()
                + self.suggestions()
                + 1
                + usize::from(self.see_all_row().is_some())
        };
        if rows == 0 {
            return;
        }
        self.finder_sel = (self.finder_sel as isize + delta).rem_euclid(rows as isize) as usize;
        // Keep the highlighted row in view. Its place among the panel's children counts the
        // section titles above it.
        let child = if empty {
            let recent = self.settings.recent_searches.len();
            let recent_title = usize::from(recent > 0);
            if self.finder_sel < recent {
                recent_title + self.finder_sel
            } else {
                recent_title + recent + 1 + (self.finder_sel - recent)
            }
        } else {
            finder_child(self.finder_sel, self.suggestions())
        };
        self.reveal_finder_row(child);
        cx.notify();
    }

    /// Scrolls the results just enough to show row `child` with the list's own space around
    /// it (`reveal_row`).
    fn reveal_finder_row(&self, child: usize) {
        reveal_row(&self.finder_scroll, child, FINDER_PAD);
    }

    /// Return: open the highlighted result, or all results for what was typed.
    pub(super) fn finder_open_selected(&mut self, cx: &mut Context<Self>) {
        let typed = self.finder.read(cx).text().trim().to_string();
        let query = self.searched(&typed);
        if typed.is_empty() {
            // A recent search or a tip.
            let recent = self.settings.recent_searches.clone();
            if let Some(text) = recent.get(self.finder_sel) {
                let text = text.clone();
                self.finder
                    .update(cx, |input, cx| input.set(text, usize::MAX, cx));
                self.finder_changed(cx);
            } else if let Some((tip, _)) = SEARCH_TIPS.get(self.finder_sel - recent.len()) {
                self.use_tip(tip, cx);
            }
            return;
        }
        // A person: all mail exchanged with them, or the search word being typed finished
        // with their address. A place finishes its `in:`.
        let picked = self.finder_sel.checked_sub(1);
        if let Some(person) = picked.and_then(|i| self.finder_people.get(i)) {
            match self.finder_complete.clone() {
                Some(key) => self.complete_with(format!("{key}{}", person.address), cx),
                None => {
                    let query = self.searched(&person_query(&person.address));
                    self.search_for(&query, None, cx)
                }
            }
            return;
        }
        if let Some(place) = picked
            .and_then(|i| i.checked_sub(self.finder_people.len()))
            .and_then(|i| self.finder_places.get(i))
        {
            self.complete_with(place.word.clone(), cx);
            return;
        }
        // "See all results", after the last result, is "All results" again.
        let hit = self
            .finder_sel
            .checked_sub(1 + self.suggestions())
            .and_then(|i| self.finder_hits.get(i))
            .cloned();
        self.open_hit(&query, hit.map(|h| *h.mail), cx);
    }

    /// Return or a click on a result: opens it in the results for `query`. While the last
    /// search's results are held, they are not this search's: all results for `query`.
    fn open_hit(&mut self, query: &str, mail: Option<Mail>, cx: &mut Context<Self>) {
        let mail = mail.filter(|_| self.finder_held.is_none());
        self.search_for(query, mail, cx);
    }

    /// Right-click › Mail from…, All mail with… or Mail with this subject, and their
    /// commands: searches for what is related to the thread at `row` (`related_query`).
    pub(super) fn find_related(&mut self, row: usize, related: Related, cx: &mut Context<Self>) {
        if let Some(query) = self.related_query_at(row, related) {
            self.search_for(&query, None, cx);
        }
    }

    /// The search `related` makes for the thread at `row`, if it has what it needs.
    pub(super) fn related_query_at(&self, row: usize, related: Related) -> Option<String> {
        let mail = self.mails.get(row)?;
        let own = self.own_addresses(self.account_of(mail));
        related_query(related, &mail.row, &own)
    }

    /// Runs a search: the results list, opening `open` in it if given. `open` is shown at
    /// once, and stays in the list even if Gmail's results do not include it.
    pub(super) fn search_for(&mut self, query: &str, open: Option<Mail>, cx: &mut Context<Self>) {
        let open_mail = open;
        let open = open_mail.as_ref().and_then(|m| m.id.clone());
        // Opened afresh for this search (`open_found`), even if it was open before it.
        self.opened = None;
        let recent = &mut self.settings.recent_searches;
        recent.retain(|q| !q.eq_ignore_ascii_case(query));
        recent.insert(0, query.to_string());
        recent.truncate(6);
        self.save_settings(cx);
        self.close_finder(cx);
        let text = query.to_string();
        self.search
            .update(cx, |input, cx| input.set(text, usize::MAX, cx));
        // Already in the list on screen: just open it.
        if let Some(id) = &open
            && self.mailbox.base() == View::Search
            && self.query == sent_query(query, self.search_anywhere)
            && let Some(index) = self.mails.iter().position(|m| m.id.as_ref() == Some(id))
        {
            self.open(index);
            self.open_selected(cx);
            self.show_list(false, cx);
            return;
        }
        // Looked for in the first listing of the results only.
        self.open_when_listed =
            open_mail
                .as_ref()
                .zip(open)
                .map(|(mail, id)| super::mailbox::Wanted {
                    account: self.account_of(mail).to_string(),
                    id,
                    listings: 1,
                });
        self.search_opened = open_mail.clone();
        self.run_search(cx);
        // Sample mail is searched on the spot (and has no ids: matched by subject).
        if self.is_demo() {
            self.open_when_listed = None;
            if let Some(mail) = self.search_opened.take()
                && let Some(index) = self.mails.iter().position(|m| m.subject == mail.subject)
            {
                self.open(index);
                self.open_selected(cx);
            }
        }
        // Opened straight away (run_search listed it), while the rest of the results load.
        if open_mail.is_some() && !self.is_demo() && self.search_opened.is_some() {
            self.open(0);
            self.open_selected(cx);
            cx.notify();
        }
    }

    /// The search panel.
    pub(super) fn finder_view(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.finder.read(cx).text().trim().to_string();
        let empty = query.is_empty();
        // What Return and the rows run: the chip's place and the dates read.
        let searched = self.searched(&query);
        let hover = t.hover;
        let row_base = move |id: usize, active: bool| {
            div()
                .id(("finder-row", id))
                .flex()
                .items_center()
                .gap(dp(ROW_GAP))
                .px(dp(ROW_PAD))
                .py(dp(8.))
                .rounded(dp(10.))
                .cursor_pointer()
                .when(active, |d| d.bg(t.selected))
                .when(!active, |d| d.hover(move |s| s.bg(hover)))
                .press(t)
        };
        let section = |label: &str| {
            div()
                .pl(dp(12.))
                .pt(dp(10.))
                .pb(dp(6.))
                .child(overline(label.to_string(), t.faint))
        };
        let mut rows: Vec<AnyElement> = Vec::new();
        if empty {
            let recent = &self.settings.recent_searches;
            if !recent.is_empty() {
                rows.push(
                    div()
                        .flex()
                        .items_end()
                        .pr(dp(6.))
                        .child(section(&t!("search-recent")).flex_1())
                        .child(
                            div()
                                .id("finder-clear-recent")
                                .mb(dp(3.))
                                .px(dp(6.))
                                .py(dp(2.))
                                .rounded(dp(6.))
                                .cursor_pointer()
                                .text_size(dp(11.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.text3)
                                .hover(move |s| s.bg(hover).text_color(t.text))
                                .press(t)
                                .child(t!("search-clear-recent"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.settings.recent_searches.clear();
                                    this.finder_sel = 0;
                                    this.save_settings(cx);
                                    cx.notify();
                                })),
                        )
                        .into_any_element(),
                );
            }
            for (i, text) in recent.iter().enumerate() {
                let value = text.clone();
                rows.push(
                    row_base(i, self.finder_sel == i)
                        .group("finder-recent")
                        .child(icon("clock", 15., t.text3))
                        .child(div().flex_1().min_w(dp(0.)).child(short(text, 70)))
                        .child({
                            // Removes just this search.
                            let gone = text.clone();
                            div()
                                .id(("finder-forget", i))
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(dp(22.))
                                .rounded(dp(6.))
                                .when(self.finder_sel != i, |d| {
                                    d.invisible().group_hover("finder-recent", |s| s.visible())
                                })
                                .hover(move |s| s.bg(hover))
                                .press(t)
                                .child(icon("x", 13., t.text3))
                                .tooltip(tip(t.dark, t!("search-forget-recent"), ""))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.forget_search(&gone, cx);
                                }))
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let v = value.clone();
                            this.finder
                                .update(cx, |input, cx| input.set(v, usize::MAX, cx));
                            this.finder_changed(cx);
                            this.pending_focus = Some(this.finder.read(cx).focus_handle(cx));
                        }))
                        .into_any_element(),
                );
            }
            rows.push(section(&t!("search-tips")).into_any_element());
            for (k, (tip, what)) in SEARCH_TIPS.iter().enumerate() {
                let i = recent.len() + k;
                rows.push(
                    row_base(i, self.finder_sel == i)
                        .child(icon("zap", 15., t.text3))
                        .child(
                            div()
                                .font_family(crate::theme::MONO)
                                .text_size(dp(12.5))
                                .child(*tip),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(dp(0.))
                                .text_color(t.text3)
                                .child(crate::i18n::lookup(what, None)),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| this.use_tip(tip, cx)))
                        .into_any_element(),
                );
            }
        } else {
            let q = searched.clone();
            rows.push(
                row_base(0, self.finder_sel == 0)
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(dp(ROW_AVATAR))
                            .rounded(dp(8.))
                            .bg(gradient(
                                135.,
                                c(crate::theme::primary().0, 1.),
                                c(crate::theme::primary().1, 1.),
                            ))
                            .child(icon("search", 15., gpui::white())),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(dp(0.))
                            // With how many there are, once the accounts have said (not
                            // for a search word half typed).
                            .child(
                                if self.finder_count.is_some() && self.finder_complete.is_none() {
                                    // A count short of the results shown is no count.
                                    let count = self
                                        .finder_count
                                        .filter(|(n, _)| *n >= self.finder_hits.len());
                                    see_all_label(&query, count).into()
                                } else {
                                    t!("search-all-results", query = short(&query, 50))
                                },
                            ),
                    )
                    .when(self.finder_sel == 0, |d| d.child(kbd(t, "↵")))
                    .on_click(cx.listener(move |this, _, _, cx| this.search_for(&q, None, cx)))
                    .into_any_element(),
            );
            if !self.finder_people.is_empty() {
                rows.push(section(&t!("search-people")).into_any_element());
            }
            for (k, person) in self.finder_people.iter().enumerate() {
                let i = k + 1;
                let label = if person.name.is_empty() {
                    &person.address
                } else {
                    &person.name
                };
                let address = person.address.clone();
                rows.push(
                    row_base(i, self.finder_sel == i)
                        .child(self.face(
                            &person.address,
                            person.authenticity,
                            crate::data::tone_for(label),
                            &crate::data::initials(label),
                            ROW_AVATAR,
                        ))
                        .child(
                            div()
                                .flex_1()
                                .min_w(dp(0.))
                                .child(
                                    div()
                                        .truncate()
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(short(label, 60)),
                                )
                                .when(!person.name.is_empty(), |d| {
                                    d.child(
                                        div()
                                            .truncate()
                                            .text_size(dp(12.))
                                            .text_color(t.text3)
                                            .child(short(&person.address, 70)),
                                    )
                                }),
                        )
                        .when(self.finder_sel == i, |d| d.child(kbd(t, "↵")))
                        .when(self.finder_complete.is_none(), |d| {
                            d.tooltip(tip(t.dark, t!("search-person-tip"), ""))
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            match this.finder_complete.clone() {
                                Some(key) => this.complete_with(format!("{key}{address}"), cx),
                                None => {
                                    let query = this.searched(&person_query(&address));
                                    this.search_for(&query, None, cx)
                                }
                            }
                        }))
                        .into_any_element(),
                );
            }
            // The folders and labels an `in:` being typed may be.
            if !self.finder_places.is_empty() {
                rows.push(section(&t!("search-places")).into_any_element());
            }
            for (k, place) in self.finder_places.iter().enumerate() {
                let i = k + 1 + self.finder_people.len();
                let word = place.word.clone();
                rows.push(
                    row_base(i, self.finder_sel == i)
                        .child(
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .justify_center()
                                .size(dp(ROW_AVATAR))
                                .child(icon(place.icon, 15., t.text3)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(dp(0.))
                                .truncate()
                                .child(short(&place.name, 60)),
                        )
                        .child(mono(short(&place.word, 40), t.text3))
                        .when(self.finder_sel == i, |d| d.child(kbd(t, "↵")))
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.complete_with(word.clone(), cx)),
                        )
                        .into_any_element(),
                );
            }
            if !self.finder_hits.is_empty() {
                rows.push(section(&t!("search-conversations")).into_any_element());
            }
            let people = self.suggestions();
            let lines = super::list::RowText::of(crate::settings::TextSize::Default);
            // Results from several accounts: each says whose it is.
            let mixed = self.scope() == Scope::All && self.several_accounts();
            // The words the results were found by, lit where they are.
            let found = read_query(&self.finder_query).map_or_else(Vec::new, |q| found_words(&q));
            for (k, hit) in self.finder_hits.iter().enumerate() {
                let i = k + 1 + people;
                let (q, mail) = (searched.clone(), Some((*hit.mail).clone()));
                rows.push(
                    row_base(i, self.finder_sel == i)
                        .child(self.sender_avatar(&hit.mail, false, ROW_AVATAR))
                        .child(
                            // The list's lines: its sender, subject and preview heights at
                            // the default text size, with its gap between them.
                            div()
                                .flex_1()
                                .min_w(dp(0.))
                                .flex()
                                .flex_col()
                                .gap(dp(super::list::LINE_GAP))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .h(dp(lines.first))
                                        .gap(dp(8.))
                                        .child(
                                            div()
                                                .font_weight(if hit.unread {
                                                    FontWeight::SEMIBOLD
                                                } else {
                                                    FontWeight::MEDIUM
                                                })
                                                .child(lit(t, short(&hit.sender, 30), &found)),
                                        )
                                        .when(hit.unread, |d| {
                                            d.child(div().size(dp(6.)).rounded_full().bg(t.mint))
                                        })
                                        // Where it is, as in the full results: its mailbox,
                                        // then its labels (any open one included: results
                                        // come from everywhere), two and how many more.
                                        .when(mixed, |d| {
                                            d.children(self.account_mark(
                                                t,
                                                &hit.mail,
                                                ("finder-hit-account", k),
                                            ))
                                        })
                                        .map(|d| {
                                            let mail = &hit.mail;
                                            let account = self.account_of(mail);
                                            let mut labels = self.labels_on(mail);
                                            let first = labels.next();
                                            let second =
                                                labels.next().filter(|_| mail.tag.is_none());
                                            let past = labels.count();
                                            let filed = mail.tag.is_some() || first.is_some();
                                            let tint = |index| self.label_tint(t, account, index);
                                            d.children(
                                                super::list::mailbox_of(&mail.labels, filed).map(
                                                    |(icon_name, name)| {
                                                        super::list::place_chip(t, icon_name, &name)
                                                    },
                                                ),
                                            )
                                            .children(
                                                super::list::row_tag(
                                                    t,
                                                    mail,
                                                    first.map(|(index, label)| {
                                                        (
                                                            self.label_shown(account, &label.name),
                                                            tint(index),
                                                        )
                                                    }),
                                                )
                                                .into_iter()
                                                .chain(second.map(|(index, label)| {
                                                    let name =
                                                        self.label_shown(account, &label.name);
                                                    (short(name, 18), tint(index))
                                                }))
                                                .map(|(label, tint)| pill(t, &label, tint)),
                                            )
                                            .when(past > 0 && mail.tag.is_none(), |d| {
                                                d.child(meta(format!("+{past}"), t.text3))
                                            })
                                        })
                                        .child(div().flex_1())
                                        .child(mono(hit.time.clone(), t.text3)),
                                )
                                // Subject and preview on a line each, cut at the edge, so
                                // every result is the same height.
                                // Cut with "…" by measure: GPUI's own truncation crops instead.
                                // Files attached: a paperclip right after the subject, which
                                // is cut shorter to make room for it.
                                .map(|d| {
                                    let files = hit.mail.has_attachments == Some(true);
                                    let room = if files {
                                        ATTACHMENT_PILL_WIDTH + HIT_PILL_GAP
                                    } else {
                                        0.
                                    };
                                    d.child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .h(dp(lines.second))
                                            .line_height(dp(lines.line))
                                            .gap(dp(HIT_PILL_GAP))
                                            .child(
                                                div()
                                                    .min_w(dp(0.))
                                                    .truncate()
                                                    .text_color(t.text2)
                                                    .child(lit(
                                                        t,
                                                        fit_at(
                                                            &hit.subject,
                                                            HIT_TEXT - room,
                                                            13.,
                                                            cx,
                                                        ),
                                                        &found,
                                                    )),
                                            )
                                            // The line keeps its height: the pill is
                                            // centred on it and stands out of it a little,
                                            // as the list's does.
                                            .when(files, |d| {
                                                d.child(
                                                    div()
                                                        .flex()
                                                        .flex_none()
                                                        .items_center()
                                                        .h(dp(0.))
                                                        .child(attachment_pill(t)),
                                                )
                                            }),
                                    )
                                })
                                .when(hit.has_preview(), |d| {
                                    d.child(
                                        div()
                                            .h(dp(lines.second))
                                            .line_height(dp(lines.line))
                                            .truncate()
                                            .text_size(dp(12.))
                                            .text_color(t.text3)
                                            .child(lit(
                                                t,
                                                fit_at(
                                                    &found_preview(&hit.mail, &found),
                                                    HIT_TEXT,
                                                    12.,
                                                    cx,
                                                ),
                                                &found,
                                            )),
                                    )
                                }),
                        )
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.open_hit(&q, mail.clone(), cx)),
                        )
                        .into_any_element(),
                );
            }
            // The panel shows the newest few; the rest are in the full results.
            if let Some(label) = self.see_all_row() {
                let i = self.finder_hits.len() + 1 + people;
                let q = searched.clone();
                rows.push(
                    row_base(i, self.finder_sel == i)
                        .child(
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .justify_center()
                                .size(dp(ROW_AVATAR))
                                .child(icon("search", 15., t.text3)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(dp(0.))
                                .text_color(t.text2)
                                .child(label),
                        )
                        .when(self.finder_sel == i, |d| d.child(kbd(t, "↵")))
                        .on_click(cx.listener(move |this, _, _, cx| this.search_for(&q, None, cx)))
                        .into_any_element(),
                );
            }
            if self.finder_hits.is_empty() && people == 0 && !self.finder_coming.any() {
                rows.push(
                    div()
                        .px(dp(12.))
                        .py(dp(14.))
                        .text_color(t.text3)
                        .child(t!("search-nothing-yet"))
                        .into_any_element(),
                );
            }
        }
        // With several accounts: which ones are searched, All accounts or one, as chips.
        let several = self.several_accounts();
        let scope_row = several.then(|| {
            let picked = self.scope();
            let chip = |id: usize, scope: Scope, face: AnyElement, label: SharedString| {
                account_pill(t, ("finder-scope", id), picked == scope, face, label).on_click(
                    cx.listener(move |this, _, _, cx| {
                        // Let go after dragging the row: that picked nothing.
                        if this.pill_dragged {
                            return;
                        }
                        this.set_scope(scope.clone(), cx);
                        this.pending_focus = Some(this.finder.read(cx).focus_handle(cx));
                        cx.notify();
                    }),
                )
            };
            let all = every_accounts_face(t);
            let mut chips = vec![chip(0, Scope::All, all, t!("search-all-accounts"))];
            for (i, account) in self.settings.accounts.iter().enumerate() {
                chips.push(chip(
                    i + 1,
                    Scope::Account(account.id.clone()),
                    account_face(&account.email, self.photos.get(&account.id), 18.),
                    short(&account.email, 32),
                ));
            }
            div().pb(dp(12.)).child(self.account_pill_row(
                t,
                "finder-scopes",
                &self.finder_scope_scroll,
                16.,
                chips,
                cx,
            ))
        });
        let hint = |keys: &[&str], label: &str| panel_hint(t, keys, label);
        div()
            .id("finder-scrim")
            .absolute()
            .inset_0()
            .flex()
            .items_start()
            .justify_center()
            .pt(dp(PANEL_TOP))
            .bg(t.scrim)
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.close_finder(cx)),
            )
            .child(
                panel(t)
                    .id("finder")
                    .own_press()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(dp(12.))
                            .pl(dp(20.))
                            .pr(dp(16.))
                            .py(dp(16.))
                            .child(icon("search", 18., t.text3))
                            // Where it looks, unless what is typed says: ✕ (or Backspace at
                            // the start of the field) searches all mail.
                            .children(self.place_shown(&query).map(|place| {
                                super::list::place_chip(t, place.icon, &short(&place.name, 32))
                                    .id("finder-place")
                                    .cursor_pointer()
                                    .child(icon("x", 11., t.text3))
                                    .tooltip(tip(t.dark, t!("search-everywhere"), "⌫"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.drop_place(cx);
                                        this.pending_focus =
                                            Some(this.finder.read(cx).focus_handle(cx));
                                    }))
                            }))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(dp(0.))
                                    .text_size(dp(17.))
                                    .child(self.finder.clone()),
                            )
                            .when(self.finder_coming.server, |d| {
                                d.child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(dp(6.))
                                        .child(crate::ui::spinning(
                                            icon("reload", 13., t.violet),
                                            Duration::from_millis(900),
                                        ))
                                        .child(meta(t!("search-searching"), t.text3)),
                                )
                            })
                            .child(self.anywhere_pill(t, cx))
                            // Something typed: ✕ empties the field, keeping it ready to type.
                            .when(!empty, |d| {
                                d.child(
                                    div()
                                        .id("finder-clear")
                                        .flex()
                                        .flex_none()
                                        .items_center()
                                        .justify_center()
                                        .size(dp(24.))
                                        .rounded(dp(6.))
                                        .cursor_pointer()
                                        .hover(move |s| s.bg(hover))
                                        .tooltip(tip(t.dark, t!("search-clear"), ""))
                                        .child(icon("x", 15., t.text3))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.finder.update(cx, |input, cx| {
                                                input.set(String::new(), 0, cx)
                                            });
                                            this.finder_changed(cx);
                                            this.pending_focus =
                                                Some(this.finder.read(cx).focus_handle(cx));
                                            cx.notify();
                                        })),
                                )
                            }),
                    )
                    .children(scope_row)
                    // The line under the accounts; while the server search runs, the loading
                    // line the list and the reader have glides along it.
                    .child(div().flex_none().h(dp(1.)).bg(t.border))
                    .child(self.finder_line.view(t, "finder-loading"))
                    .child(
                        div()
                            .id("finder-rows")
                            .flex()
                            .flex_col()
                            .max_h(dp(420.))
                            .overflow_y_scroll()
                            .track_scroll(&self.finder_scroll)
                            .p(dp(FINDER_PAD))
                            .children(rows),
                    )
                    .child(
                        panel_footer(t)
                            .child(hint(&["↑", "↓"], &t!("search-hint-navigate")))
                            .child(hint(&["↵"], &t!("search-hint-open")))
                            .when(several, |d| {
                                d.child(hint(&["tab"], &t!("search-hint-account")))
                            })
                            .child(hint(
                                &[&crate::shortcuts::shown(ANYWHERE_KEY)],
                                &t!("search-trash-and-spam"),
                            ))
                            .child(hint(&["esc"], &t!("search-hint-close")))
                            .child(div().flex_1())
                            .child(panel_brand(t)),
                    ),
            )
    }

    /// Runs the typed query: against Gmail (its full search syntax works), or locally
    /// on the sample data.
    pub(super) fn run_search(&mut self, cx: &mut Context<Self>) {
        let typed = self.search.read(cx).text().trim().to_string();
        if typed.is_empty() {
            self.clear_search(cx);
            return;
        }
        // Dates read in the language shown, the words as every account reads them.
        let query = read_query(&typed).map_or(typed, |q| q.to_string());
        if matches!(self.status, Status::SignedOut | Status::SigningIn) {
            return;
        }
        // The account shown is searched as its own mailbox; every account, or another one,
        // as every account's mailbox, whose rows carry their account.
        let scope = self.scope();
        let asked = self.searched_clients();
        let view = match &scope {
            Scope::Account(id) if *id == self.account_id => View::Search,
            _ if self.several_accounts() => View::every(View::Search),
            _ => View::Search,
        };
        self.search_scope = scope;
        self.finder_scope = None;
        self.remember_mailbox();
        self.picked.clear();
        // Results are never cached: every search is fetched fresh.
        for search in [View::Search, View::every(View::Search)] {
            self.cache.remove(&search);
            self.next_pages.remove(&search);
            self.all_next.remove(&search);
            self.more_failed.remove(&search);
        }
        self.search_words = read_query(&query).map_or_else(Vec::new, |q| found_words(&q));
        self.query = sent_query(&query, self.search_anywhere);
        self.mailbox = view;
        self.back.clear();
        self.forward.clear();
        self.palette = false;
        self.unread_only = false;
        self.pending_focus = Some(self.focus.clone());
        if self.is_demo() {
            self.selected = self.visible().first().copied().unwrap_or(0);
        } else {
            self.mails.clear();
            self.done.clear();
            self.history.clear();
            self.history_groups.clear();
            self.selected = 0;
            // A result clicked in the search panel is listed (and opened) straight away, so
            // only the reading pane loads instead of the whole window.
            if let Some(mail) = self.search_opened.clone() {
                self.mails.push(mail);
                self.done.push(false);
            }
            self.fetch_inbox(cx);
            // How many there are in all, for the list's header: an IMAP account answers
            // from the search just run, once it is done.
            let query = self.query.clone();
            cx.spawn(async move |this, cx| {
                let executor = cx.background_executor().clone();
                let total = count_search(&executor, asked, &query).await;
                this.update(cx, |this, cx| {
                    if let Some(total) = total.filter(|_| this.query == query) {
                        this.search_total = Some((query, total));
                        cx.notify();
                    }
                })
                .ok();
            })
            .detach();
        }
        cx.notify();
    }

    /// How many results the search listed has, while its total is known: exactly the rows
    /// listed once they are all here (an account may count messages, the list shows
    /// conversations).
    pub(super) fn search_total(&self) -> Option<(usize, bool)> {
        let (_, total) = self
            .search_total
            .as_ref()
            .filter(|(query, _)| *query == self.query && self.mailbox.base() == View::Search)?;
        let whole = !self.fetching() && !self.next_pages.contains_key(&self.mailbox);
        Some(if whole {
            (self.mails.len(), true)
        } else {
            *total
        })
    }

    /// The search on screen as it was typed: without the `in:anywhere` the "Trash and Spam"
    /// switch adds to it (`sent_query`).
    pub(super) fn typed_query(&self) -> String {
        let suffix = format!(" {}", mail::ANYWHERE);
        match self.query.strip_suffix(&suffix) {
            Some(typed) if self.search_anywhere => typed.to_string(),
            _ => self.query.clone(),
        }
    }

    /// The search panel's "Trash and Spam" switch: on, the search looks there too.
    fn anywhere_pill(&self, t: &Theme, cx: &mut Context<Self>) -> Stateful<Div> {
        let face = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(dp(18.))
            .child(icon("trash", 13., t.text2))
            .into_any_element();
        account_pill(
            t,
            "finder-anywhere",
            self.search_anywhere,
            face,
            t!("search-trash-and-spam"),
        )
        .tooltip(tip(t.dark, t!("search-trash-and-spam-tip"), ANYWHERE_KEY))
        .on_click(cx.listener(|this, _, _, cx| {
            this.toggle_anywhere(cx);
            this.pending_focus = Some(this.finder.read(cx).focus_handle(cx));
        }))
    }

    /// Turns the search panel's Trash and Spam switch on or off (a click, or Option-Tab
    /// in the panel's field), and searches again.
    pub(super) fn toggle_anywhere(&mut self, cx: &mut Context<Self>) {
        self.search_anywhere = !self.search_anywhere;
        // The mail in memory is looked through again, with or without them.
        self.finder_index = None;
        self.finder_changed(cx);
        cx.notify();
    }

    /// Empties the search field and goes back to the inbox (All inboxes, from a search of
    /// every account).
    pub(super) fn clear_search(&mut self, cx: &mut Context<Self>) {
        self.search
            .update(cx, |input, cx| input.set(String::new(), 0, cx));
        self.query.clear();
        self.search_anywhere = false;
        self.pending_focus = Some(self.focus.clone());
        match self.mailbox {
            View::Search => self.select_mailbox(View::Inbox, cx),
            view if view.base() == View::Search => self.select_mailbox(View::ALL_INBOXES, cx),
            _ => {}
        }
        cx.notify();
    }
}

/// Scrolls a list just enough to show row `child` with the list's own `pad` of space around
/// it, as the first row has before any scrolling: the first row goes back to the very top,
/// and the last stops with that space under it (GPUI's `scroll_to_item` puts a row flush
/// against the edge, leaving the padding out of view). The search panel and the command
/// palette both scroll this way.
pub(super) fn reveal_row(scroll: &gpui::ScrollHandle, child: usize, pad: f32) {
    let offset = scroll.offset();
    if child == 0 {
        scroll.set_offset(gpui::point(offset.x, px(0.)));
        return;
    }
    let view = scroll.bounds();
    let (Some(first), Some(row)) = (scroll.bounds_for_item(0), scroll.bounds_for_item(child))
    else {
        scroll.scroll_to_item(child);
        return;
    };
    // Where the row sits in the list, not on screen: both bounds come from the same layout,
    // so this holds however far the list has been scrolled since (several key presses can
    // land before it is drawn again). The first row starts after the padding.
    let pad = to_screen(pad);
    let top = row.top() - first.top() + pad;
    let bottom = top + row.size.height;
    let (shown_top, shown_bottom) = (-offset.y, -offset.y + view.size.height);
    let y = if top - pad < shown_top {
        -(top - pad)
    } else if bottom + pad > shown_bottom {
        -(bottom + pad - view.size.height)
    } else {
        return;
    };
    // Never past the ends: 0 at the top, the last row and its space at the bottom.
    let most = -scroll.max_offset().y;
    scroll.set_offset(gpui::point(offset.x, y.clamp(most, px(0.))));
}

/// How far below the window's top the search panel and the command palette open.
pub(super) const PANEL_TOP: f32 = 140.;

/// The search panel's and the command palette's card: the same size, place and look, so the
/// two read as one kind of thing.
pub(super) fn panel(t: &Theme) -> gpui::Div {
    div()
        .w(dp(FINDER_WIDTH))
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(dp(18.))
        .bg(t.raised)
        .border_1()
        .border_color(t.border_strong)
        .shadow(vec![
            shadow(c(crate::theme::primary().0, 0.22), 0., 120., 10.),
            shadow(c(0x000000, if t.dark { 0.6 } else { 0.2 }), 30., 80., -10.),
        ])
}

/// A key hint in a panel's footer: its keys, then what they do.
pub(super) fn panel_hint(t: &Theme, keys: &[&str], label: &str) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .gap(dp(5.))
        .children(keys.iter().map(|k| kbd(t, k)))
        .child(meta(label.to_string(), t.text3))
}

/// A panel's footer: its key hints, then the app's icon and name at the right.
pub(super) fn panel_footer(t: &Theme) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .gap(dp(16.))
        .px(dp(20.))
        .py(dp(12.))
        .border_t_1()
        .border_color(t.border)
        .bg(t.hover)
        // Its own background: rounded with the panel, whose clip is square (17pt, the
        // panel's 18 inside its border).
        .rounded_b(dp(17.))
}

/// The app's icon beside its name, in the theme's appearance, at the right of a footer.
pub(super) fn panel_brand(t: &Theme) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .gap(dp(6.))
        .child(
            gpui::img(if t.dark {
                SMALL_ICON_DARK.clone()
            } else {
                SMALL_ICON.clone()
            })
            .flex_none()
            .size(dp(18.))
            // Centred on the wordmark's capitals, not its line box: the serif sits low in
            // its line.
            .mb(dp(1.5)),
        )
        .child(serif("Nimbra", 18., t.text2))
}

/// What a thread's related mail is found by (Outlook's Find Related).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Related {
    /// Mail the other person sent.
    From,
    /// Everything exchanged with them, both ways (`with:`).
    With,
    /// Mail whose subject has the same words, Re: and Fwd: aside.
    Subject,
}

/// The person a thread's related mail is about: whoever sent its newest message, or when
/// that was the user (`own`, their addresses), the first other person it went to.
pub(super) fn related_person<'a>(row: &'a listing::Row, own: &[String]) -> Option<&'a str> {
    let mine = |address: &str| own.iter().any(|o| o.eq_ignore_ascii_case(address));
    let sender = row.sender_address.trim();
    if !sender.is_empty() && !mine(sender) {
        return Some(sender);
    }
    row.header
        .to
        .iter()
        .chain(&row.header.cc)
        .map(|person| person.address.trim())
        .find(|address| !address.is_empty() && !mine(address))
}

/// The longest address a Find Related item shows whole, in characters.
const SHOWN_ADDRESS: usize = 32;

/// `address` as a menu item shows it: whole up to `SHOWN_ADDRESS` characters, else cut
/// with "…", from the end of the name before "@" so the domain stays (and from the end of
/// a domain that is too long by itself). The search always takes the whole address.
pub(super) fn shown_address(address: &str) -> String {
    let chars = address.chars().count();
    if chars <= SHOWN_ADDRESS {
        return address.to_string();
    }
    let cut =
        |text: &str, keep: usize| -> String { text.chars().take(keep).collect::<String>() + "…" };
    match address.rsplit_once('@') {
        Some((name, domain)) if domain.chars().count() + 4 < SHOWN_ADDRESS => {
            // At least a few characters of the name, then "…@" and the domain.
            let keep = SHOWN_ADDRESS - 2 - domain.chars().count();
            format!("{}@{domain}", cut(name, keep))
        }
        _ => cut(address, SHOWN_ADDRESS - 1),
    }
}

/// The search for `related` (see `Related`), or `None` when the thread has no one else or
/// no subject to go by.
pub(super) fn related_query(
    related: Related,
    row: &listing::Row,
    own: &[String],
) -> Option<String> {
    match related {
        Related::From => related_person(row, own).map(|address| format!("from:{address}")),
        Related::With => related_person(row, own).map(|address| format!("with:{address}")),
        Related::Subject => {
            // Each word as a `subject:` of its own: every provider takes those (IMAP and
            // JMAP split a search at its spaces), and a reply's subject with words around
            // the original's is still found.
            let words: Vec<String> = topic(&row.subject)
                .split_whitespace()
                .map(|word| {
                    word.chars()
                        .filter(|c| *c != '"')
                        .collect::<String>()
                        .trim_matches(|c: char| !c.is_alphanumeric())
                        .to_string()
                })
                .filter(|word| !word.is_empty())
                .take(MAX_SUBJECT_WORDS)
                .collect();
            (!words.is_empty()).then(|| {
                words
                    .iter()
                    .map(|word| format!("subject:{word}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            })
        }
    }
}

/// The most words of a subject a subject search takes: enough to find the conversation,
/// short of a search providers refuse.
const MAX_SUBJECT_WORDS: usize = 8;

/// A subject without the reply and forward marks before it, in the languages mail
/// commonly has them ("Re:", "Fwd:", "AW:", "SV:", "RE[2]:", repeated).
pub(super) fn topic(subject: &str) -> &str {
    const MARKS: &[&str] = &[
        "re", "fw", "fwd", "aw", "wg", "sv", "vs", "vb", "tr", "rv", "antw", "odp", "res", "enc",
        "ynt", "ilt", "rif", "doorst",
    ];
    let mut rest = subject.trim();
    loop {
        let Some((head, tail)) = rest.split_once(':') else {
            return rest;
        };
        // "RE[2]" and "Re(3)" count, as some clients number replies.
        let mark = head
            .trim()
            .trim_end_matches(|c: char| c.is_ascii_digit() || "[]()".contains(c))
            .to_ascii_lowercase();
        if !MARKS.contains(&mark.as_str()) {
            return rest;
        }
        rest = tail.trim_start();
    }
}

#[cfg(test)]
#[path = "finder_tests.rs"]
mod window_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn found_words_light_up_where_a_word_starts() {
        let words = vec!["exp".to_string(), "trip".to_string()];
        let text = "Your Expedia trip, a recap (tripadvisor) on holiday";
        let lit: Vec<&str> = found_ranges(text, &words)
            .into_iter()
            .map(|r| &text[r])
            .collect();
        assert_eq!(lit, ["Exp", "trip", "trip"]);
        assert!(found_ranges("Nothing here", &words).is_empty());
        assert!(found_ranges("anything", &[]).is_empty());
    }

    #[test]
    fn a_conversation_is_found_in_a_messages_own_text_not_a_quote() {
        use nimbra_core::rich::{Block, Kind};
        let block = |text: &str, quote: u8| Block {
            kind: Kind::Paragraph,
            quote,
            text: text.to_string(),
            spans: Vec::new(),
        };
        let earlier = |text: &str| nimbra_core::listing::Earlier {
            blocks: vec![block(text, 0)],
            ..Default::default()
        };
        let mail = Mail::from(nimbra_core::listing::Row {
            snippet: "Booked".into(),
            body: vec![block("Booked", 0), block("the 300k budget", 1)].into(),
            earlier: vec![
                earlier("Fine"),
                earlier("Budget is 300k now"),
                earlier("Hi"),
            ]
            .into(),
            ..Default::default()
        });
        let words = vec!["300k".to_string()];
        assert_eq!(found_message(&mail, &words), Some(2));
        assert_eq!(found_preview(&mail, &words), "Budget is 300k now");
        assert_eq!(found_preview(&mail, &[]), "Booked");
    }

    #[test]
    fn a_long_preview_starts_near_the_found_word() {
        let words = vec!["needle".to_string()];
        let long = format!("{} needle in the text", "filler words ".repeat(20));
        let cut = from_found(&long, &words);
        assert!(cut.starts_with('…') && cut.contains("needle") && cut.len() < long.len());
        assert_eq!(from_found("short needle", &words), "short needle");
        assert_eq!(from_found(&long, &[]), long);
    }

    fn row_from(sender: &str, to: &[&str], subject: &str) -> listing::Row {
        let mut row = listing::Row {
            sender_address: sender.to_string(),
            subject: subject.to_string(),
            ..Default::default()
        };
        row.header.to = to
            .iter()
            .map(|address| mail::Person {
                name: String::new(),
                address: address.to_string(),
            })
            .collect();
        row
    }

    #[test]
    fn related_mail_is_found_by_the_sender() {
        let row = row_from("ana@example.com", &["me@example.com"], "Lunch");
        let own = ["me@example.com".to_string()];
        assert_eq!(
            related_query(Related::From, &row, &own).as_deref(),
            Some("from:ana@example.com")
        );
        assert_eq!(
            related_query(Related::With, &row, &own).as_deref(),
            Some("with:ana@example.com")
        );
    }

    #[test]
    fn a_thread_the_user_wrote_last_is_about_whom_it_went_to() {
        let row = row_from(
            "Me@Example.com",
            &["me@example.com", "bo@example.com"],
            "Hi",
        );
        let own = ["me@example.com".to_string()];
        assert_eq!(related_person(&row, &own), Some("bo@example.com"));
        let alone = row_from("me@example.com", &["me@example.com"], "Note to self");
        assert_eq!(related_query(Related::From, &alone, &own), None);
    }

    #[test]
    fn a_long_address_is_cut_in_its_name_and_keeps_its_domain() {
        assert_eq!(shown_address("ana@example.com"), "ana@example.com");
        let long = "notifications+very-long-tracking-tag@github.com";
        let shown = shown_address(long);
        assert_eq!(shown, "notifications+very-l…@github.com");
        assert_eq!(shown.chars().count(), SHOWN_ADDRESS);
        let domain = "a@mail.an-extraordinarily-long-company-domain.example";
        assert_eq!(shown_address(domain).chars().count(), SHOWN_ADDRESS);
        assert!(shown_address(domain).ends_with('…'));
    }

    #[test]
    fn sample_mail_is_found_by_subject_words() {
        let mail = crate::data::inbox()
            .into_iter()
            .find(|m| m.subject.contains("launch"))
            .unwrap();
        let query = related_query(Related::Subject, &mail.row, &[]).unwrap();
        assert!(sample_found(&mail, &query));
        assert!(!sample_found(&mail, "subject:nowhere"));
    }

    #[test]
    fn a_subject_search_leaves_out_reply_marks_and_takes_each_word() {
        let row = row_from(
            "ana@example.com",
            &[],
            "RE: Fwd: AW: Q4 launch plan, \"final\"",
        );
        assert_eq!(
            related_query(Related::Subject, &row, &[]).as_deref(),
            Some("subject:Q4 subject:launch subject:plan subject:final")
        );
        assert_eq!(topic("Re[2]: Plan: Q3/Q4"), "Plan: Q3/Q4");
        assert_eq!(topic("Meeting: Tuesday"), "Meeting: Tuesday");
        assert_eq!(
            related_query(Related::Subject, &row_from("", &[], "Re: "), &[]),
            None
        );
    }

    #[test]
    fn a_person_picked_is_searched_for_mail_from_to_or_copied_to_them() {
        assert_eq!(person_query("ana@example.com"), "with:ana@example.com");
        assert_eq!(person_query("not an address"), "not an address");
    }

    #[test]
    fn people_are_offered_for_plain_words_only() {
        assert!(offers_people("ana"));
        assert!(offers_people("ana petrović"));
        assert!(!offers_people("  "));
        assert!(!offers_people("from:ana"));
        assert!(!offers_people("ana has:attachment"));
    }

    #[test]
    fn sample_mail_is_found_with_a_person_from_to_or_cc() {
        let inbox = crate::data::inbox();
        let found = |query: &str| {
            inbox
                .iter()
                .filter(|m| sample_found(m, query))
                .map(|m| m.subject.as_str())
                .collect::<Vec<_>>()
        };
        let launch = inbox[0].subject.as_str();
        // From, To and Cc of the same thread, in any case.
        for query in [
            "with:mira@northwind.studio",
            "with:jonah@northwind.studio",
            "WITH:Launch@Northwind.Studio",
        ] {
            assert!(found(query).contains(&launch), "{query}");
        }
        assert!(found("with:nobody@example.com").is_empty());
        // With other words, both must match.
        assert_eq!(found("with:mira@northwind.studio Q4"), [launch]);
        assert!(found("with:mira@northwind.studio payout").is_empty());
        // A plain word is still text.
        assert_eq!(found("q4 launch"), [launch]);
    }

    #[test]
    fn people_put_in_keep_the_row_picked() {
        let (before, after) = (["a", "b"], ["n", "a", "b"]);
        // All results and the people stay as they were.
        assert_eq!(selection_with_people(0, 3, &before, &after), 0);
        assert_eq!(selection_with_people(2, 3, &before, &after), 2);
        // A conversation picked stays on it as others go in above it.
        assert_eq!(selection_with_people(4, 3, &before, &after), 5);
        // With no people, as before: All results stays as the first ones come.
        assert_eq!(selection_with_people(0, 0, &[] as &[&str], &after), 0);
    }

    #[test]
    fn the_highlighted_row_is_found_past_the_people() {
        // No people: All results, then the Conversations title and the results.
        assert_eq!(finder_child(0, 0), 0);
        assert_eq!(finder_child(1, 0), 0);
        assert_eq!(finder_child(2, 0), 3);
        // Two people: their title, the people, then the Conversations title.
        assert_eq!(finder_child(1, 2), 0);
        assert_eq!(finder_child(2, 2), 3);
        assert_eq!(finder_child(3, 2), 4);
        assert_eq!(finder_child(4, 2), 6);
    }

    #[test]
    fn the_total_adds_the_accounts_and_is_exact_only_if_all_are() {
        let c = |results, exact| Some(mail::SearchCount { results, exact });
        assert_eq!(total_count(&[c(3, true), c(4, true)]), Some((7, true)));
        assert_eq!(total_count(&[c(3, true), c(40, false)]), Some((43, false)));
        assert_eq!(total_count(&[c(3, true), None]), None);
        assert_eq!(total_count(&[]), Some((0, true)));
    }

    #[test]
    fn results_wait_only_while_too_few_and_more_is_coming() {
        assert!(holds(0, true));
        assert!(holds(FINDER_FILL - 1, true));
        assert!(!holds(FINDER_FILL, true));
        // Everything is in (or nothing was ever coming): shown, however few.
        assert!(!holds(0, false));
        assert!(!holds(1, false));
        let coming = |local, kept, server| Coming {
            local,
            kept,
            server,
        };
        assert!(!coming(false, false, false).any());
        assert!(coming(false, true, false).any());
        assert!(coming(true, false, false).any());
        assert!(coming(false, false, true).any());
    }

    #[test]
    fn results_go_in_by_date_once_each_and_the_highlight_follows_its_result() {
        // (key, date)
        let mut list = vec![("a", 30), ("b", 20), ("c", 10)];
        let before: Vec<&str> = list.iter().map(|r| r.0).collect();
        add_new(
            &mut list,
            vec![("y", 25), ("b", 20), ("x", 40), ("z", 5), ("y", 25)],
            |r| r.0,
            |r| r.1,
            5,
        );
        let after: Vec<&str> = list.iter().map(|r| r.0).collect();
        // Newest first, b and y once, z (the oldest) past the cap.
        assert_eq!(after, ["x", "a", "y", "b", "c"]);
        // b was highlighted (row 2): it still is, at row 4.
        assert_eq!(selection_after(2, &before, &after), 4);
        // "All results" stays highlighted once there are results.
        assert_eq!(selection_after(0, &before, &after), 0);
        // "See all", after the last result, stays the last row.
        assert_eq!(selection_after(4, &before, &after), 6);
        // So it does as the first results come: Return opens every one.
        assert_eq!(selection_after(0, &[], &after), 0);
        // A highlighted result pushed past the cap: the highlight goes to the last one.
        assert_eq!(selection_after(3, &before, &["x", "y"]), 2);
    }

    #[test]
    fn held_results_keep_their_see_all_row_as_it_was() {
        let held = Held {
            pending: Vec::new(),
            see_all: Some(see_all_label("verc", Some((37, true)))),
        };
        // Typing on to "vercel" while held: the row still says what it said.
        assert_eq!(
            see_all_words(Some(&held), false, 0, "vercel", None).as_deref(),
            Some("See all 37 results for “verc”")
        );
        let none = Held {
            pending: Vec::new(),
            see_all: None,
        };
        assert_eq!(
            see_all_words(Some(&none), true, FINDER_HITS, "vercel", None),
            None
        );
        // Not held: this search's own row, when it has more than it shows.
        assert_eq!(see_all_words(None, false, 3, "vercel", None), None);
        assert_eq!(
            see_all_words(None, true, 3, "vercel", Some((4120, false))).as_deref(),
            Some("See all about 4,120 results for “vercel”")
        );
        assert_eq!(
            see_all_words(None, false, FINDER_HITS, "vercel", None).as_deref(),
            Some("See all results for “vercel”")
        );
    }

    #[test]
    fn the_last_row_says_how_many_and_whether_it_is_an_estimate() {
        assert_eq!(
            see_all_label("vercel", None),
            "See all results for “vercel”"
        );
        assert_eq!(
            see_all_label("vercel", Some((37, true))),
            "See all 37 results for “vercel”"
        );
        assert_eq!(
            see_all_label("vercel", Some((4120, false))),
            "See all about 4,120 results for “vercel”"
        );
    }

    fn entry(text: &str, timestamp_ms: i64) -> Searchable {
        Searchable {
            text: text.to_lowercase(),
            facts: Row {
                timestamp_ms,
                ..Row::default()
            },
            view: None,
            row: 0,
            identity: String::new(),
        }
    }

    #[test]
    fn only_the_new_rows_above_a_row_are_counted_as_put_in_above_it() {
        let before = ["a", "b", "c"];
        let after = ["n", "a", "m", "b", "c", "z"];
        // b, held, is row 3 now: n and m went in above it, z below.
        assert_eq!(inserted_above(&before, &after, 3), [0, 2]);
        assert!(inserted_above(&before, &after, 1).len() == 1);
        assert!(inserted_above(&before, &before, 2).is_empty());
    }

    #[test]
    fn the_accounts_answers_are_merged_newest_first_leaving_out_the_failed() {
        let summary = |id: &str, timestamp_ms: i64| mail::Summary {
            id: id.into(),
            sender: String::new(),
            sender_address: String::new(),
            brand_domain: None,
            authenticity: mail::Authenticity::Unknown,
            subject: String::new(),
            snippet: String::new(),
            timestamp_ms,
            message_count: 1,
            unread: false,
            starred: false,
            labels: Vec::new(),
            message_labels: Vec::new(),
            senders: Vec::new(),
            has_attachments: None,
            people: Vec::new(),
        };
        let mails = found_mails(vec![
            (
                Some("one".into()),
                Ok((vec![summary("a", 10), summary("b", 30)], None)),
            ),
            (Some("two".into()), Err(anyhow::anyhow!("offline"))),
            (None, Ok((vec![summary("c", 20)], None))),
        ]);
        let ids: Vec<_> = mails.iter().map(|m| m.id.clone().unwrap()).collect();
        assert_eq!(ids, ["b", "c", "a"]);
        assert_eq!(mails[0].account.as_deref(), Some("one"));
        assert_eq!(mails[1].account, None);
    }

    fn query(text: &str) -> Query {
        read_query(text).unwrap()
    }

    #[test]
    fn every_word_must_match_and_the_newest_come_first_up_to_the_limit() {
        let index = [
            entry("Mira Q4 launch plan deck", 10),
            entry("Stripe payout", 30),
            entry("mira deck review", 20),
            entry("deck only", 40),
        ];
        let labels = LabelIds::default();
        assert_eq!(matching(&index, &query("DECK mira"), &labels, 8), [2, 0]);
        assert_eq!(matching(&index, &query("deck"), &labels, 2), [3, 2]);
        assert!(matching(&index, &query("nothing"), &labels, 8).is_empty());
        // Either word.
        assert_eq!(
            matching(&index, &query("payout OR review"), &labels, 8),
            [1, 2]
        );
        // A word left out may be in the text, which is not here: the server answers.
        assert!(matching(&index, &query("deck -mira"), &labels, 8).is_empty());
    }

    #[test]
    fn the_trash_and_spam_switch_adds_in_anywhere_once() {
        assert_eq!(sent_query("x11", false), "x11");
        assert_eq!(sent_query("x11", true), "x11 in:anywhere");
        assert_eq!(sent_query("x11 IN:anywhere", true), "x11 IN:anywhere");
    }

    #[test]
    fn trash_and_spam_are_left_out_of_the_search() {
        let mut mail = crate::data::inbox().remove(0);
        assert!(!hidden_in_view(View::Inbox, &mail));
        assert!(hidden_in_view(View::Trash, &mail));
        assert!(hidden_in_view(View::every(View::Spam), &mail));
        mail.labels = vec!["INBOX".into(), "TRASH".into()];
        assert!(hidden_in_view(View::Inbox, &mail));
    }

    #[test]
    fn only_what_is_surely_found_is_shown_from_the_mail_here() {
        let mut mail = crate::data::inbox().remove(0);
        mail.unread = true;
        mail.labels = vec!["INBOX".into(), "l1".into()];
        let index = [Searchable {
            text: nimbra_core::query::haystack(&mail),
            facts: facts(&mail),
            ..entry("", 1)
        }];
        let mut ids = HashMap::new();
        ids.insert(None, vec![("work".to_string(), "l1".to_string())]);
        let labels = LabelIds(ids);
        let found = |text: &str| !matching(&index, &query(text), &labels, 8).is_empty();
        let from = mail.header.from.address.clone();
        let subject = mail.subject.split_whitespace().next().unwrap().to_string();
        assert!(found(&format!("from:{from}")));
        assert!(found(&format!(
            "subject:{subject} is:unread in:inbox in:Work"
        )));
        // Surely not, or not known here (the server answers those).
        assert!(!found(&format!("from:{from} is:read")));
        assert!(!found("in:trash"));
        assert!(!found("from:nobody-here"));
        assert!(!found(&format!("{subject} category:updates")));
    }

    #[test]
    fn the_search_word_being_typed_is_the_last_one() {
        assert_eq!(
            last_word("invoice -From:an"),
            Some((8, "-From:".into(), "from".into(), "an".into()))
        );
        assert_eq!(
            last_word("in:\"Wor"),
            Some((0, "in:".into(), "in".into(), "Wor".into()))
        );
        assert_eq!(last_word("in:work "), None);
        assert_eq!(last_word("subject:x"), None);
        assert_eq!(
            finished("a in:wo", 2, "in:\"Work/Big\""),
            "a in:\"Work/Big\" "
        );
        assert_eq!(in_word("Work/Big clients"), "in:\"Work/Big clients\"");
        assert_eq!(in_word("Receipts"), "in:Receipts");
    }
}
