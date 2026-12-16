//! The mail window without a mouse: which pane has the keys, the sidebar's rows in the
//! order the arrows walk them, picking threads with Shift, and the shortcuts sheet.

use crate::mail::View;

/// Where Up, Down, Enter and Escape go.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pane {
    List,
    Sidebar,
}

/// A sidebar row the keyboard can stop on.
#[derive(Clone, PartialEq, Debug)]
pub enum Row {
    Search,
    AllInboxes,
    /// An account's own row (several accounts), by its id.
    Account(String),
    Mailbox(View),
    Settings,
}

/// What the sidebar draws, as `Nimbra::sidebar` draws it.
pub struct Sidebar<'a> {
    /// The accounts' ids, in the sidebar's order.
    pub accounts: Vec<String>,
    /// The account shown.
    pub shown: &'a str,
    pub mailbox: View,
    pub demo: bool,
    /// Under All inboxes (several accounts): the mailboxes are every account's
    /// (`View::every`), and the labels are every account's by name.
    pub every: bool,
    /// The account has its own servers (IMAP): folders, and none of Gmail's categories or
    /// Important. Under All inboxes: every account has.
    pub folders: bool,
    pub labels: usize,
    /// The labels' ids, by index (`View::Label(i)` is `label_ids[i]`), for their order.
    /// Under All inboxes, their names in lower case.
    pub label_ids: Vec<String>,
    /// The labels' names, by index, whole ("Finance/Taxes"), for their tree
    /// (`label_tree`).
    pub label_names: Vec<String>,
    /// The folded sections ("accounts", "split", "mailbox", "labels"), and the labels whose
    /// labels under them are folded away (`TreeLabel::fold_key`).
    pub collapsed: &'a [String],
    /// The order dragged into each section, by section key ("split", "mailbox", and
    /// "labels:<account>"): mailbox names (`view_name`) or label ids.
    pub order: &'a std::collections::HashMap<String, Vec<String>>,
    /// Mailboxes hidden from the sidebar, by name.
    pub hidden: &'a [String],
    /// Sections showing their hidden mailboxes for now ("split", "mailbox").
    pub revealing: &'a [&'static str],
    /// Something is scheduled to send (for the account shown, or under All inboxes for
    /// any): Scheduled is listed, under Snoozed.
    pub scheduled: bool,
    /// The account shown is on Proton Mail Bridge (`on_bridge`).
    pub proton: bool,
}

/// A label as the sidebar's tree has it (`Sidebar::label_tree`): nested labels ("Finance",
/// "Finance/Taxes") sit under the label they are in, as Gmail shows them.
#[derive(Clone, Debug, PartialEq)]
pub struct TreeLabel {
    pub view: View,
    /// How far in: 0 at the top.
    pub depth: usize,
    /// What its row says: its own part of the name under a label listed above it, else the
    /// whole name.
    pub name: String,
    /// The label at the top of its branch: its colour is that one's.
    pub top: View,
    /// Labels are under it.
    pub parent: bool,
    /// Those labels are folded away.
    pub folded: bool,
    /// Its key among the folded (`Sidebar::collapsed`): each account's own, by its whole
    /// name, or under All inboxes every account's.
    pub fold_key: String,
    /// The fold keys of the labels it is under, the top one first: for a label inside the
    /// inbox (`inbox`), the inbox's first (`Sidebar::inbox_fold_key`).
    pub above: Vec<String>,
    /// Kept inside the inbox on its server ("INBOX/Work"): it sits under the Inbox row
    /// (`Sidebar::inbox_holds`), named without the inbox's part, one level in.
    pub inbox: bool,
    /// One of Proton Mail Bridge's labels ("Labels/Todo", `Sidebar::proton`): it is in a
    /// Labels section of its own, after the folders.
    pub tag: bool,
}

/// A label of the tree and whether it shows (`Sidebar::label_rows`).
#[derive(Clone, Debug, PartialEq)]
pub struct LabelRow {
    pub label: TreeLabel,
    /// The open label, or one it is under: it always shows, even in a folded section.
    pub kept: bool,
    /// The folded labels it is under that hide it (`fold_key`s); none when it shows.
    pub hidden_by: Vec<String>,
}

/// A label's name inside the inbox, without the inbox's part: "Work/Taxes" for
/// "INBOX/Work/Taxes" (INBOX in any case, as IMAP has it).
pub fn inside_inbox(name: &str) -> Option<&str> {
    let (head, rest) = name.split_once('/')?;
    (head.eq_ignore_ascii_case("INBOX") && !rest.is_empty()).then_some(rest)
}

/// How the labels spell the inbox they are kept inside ("INBOX"), when some are: servers
/// that keep the user's folders in the inbox (Dovecot's and Courier's "INBOX/Work") list
/// them so. None when a label is named INBOX itself: those are inside that label, as any
/// label's are.
pub fn inbox_holder<'a>(names: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let mut holder = None;
    for name in names {
        if name.eq_ignore_ascii_case("INBOX") {
            return None;
        }
        if holder.is_none() && inside_inbox(name).is_some() {
            holder = name.split_once('/').map(|(head, _)| head);
        }
    }
    holder
}

pub use crate::mail::Proton;

/// Whether an account whose labels are `labels` is on Proton Mail Bridge: the engine says
/// which of Bridge's Folders and Labels each label is in (`mail::Label::proton`).
pub fn on_bridge(labels: &[crate::mail::Label]) -> bool {
    labels.iter().any(|label| label.proton.is_some())
}

/// What an account's labels are kept inside, which their names are shown without
/// (`shown_label`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Holders<'a> {
    /// The inbox, as the labels spell it (`inbox_holder`).
    pub inbox: Option<&'a str>,
    /// Proton Mail Bridge's Folders and Labels (`on_bridge`).
    pub proton: bool,
}

impl<'a> Holders<'a> {
    /// Those of an account whose labels are `labels`.
    pub fn of(labels: &'a [crate::mail::Label]) -> Holders<'a> {
        Holders {
            inbox: inbox_holder(labels.iter().map(|l| l.name.as_str())),
            proton: on_bridge(labels),
        }
    }
}

/// A label's name as shown, `holders` those of the account's labels: one inside the inbox
/// without the inbox's part ("Work" for "INBOX/Work"), as the sidebar has it under the
/// Inbox row; one of Proton Mail Bridge's without Bridge's ("Work" for "Folders/Work"), as
/// the sidebar has it under Folders or Labels. The name the server knows it by stays the
/// whole one.
pub fn shown_label<'a>(name: &'a str, holders: Holders) -> &'a str {
    if let Some(rest) = holders.inbox.and(inside_inbox(name)) {
        return rest;
    }
    match Proton::part(name) {
        Some((_, rest)) if holders.proton => rest,
        _ => name,
    }
}

/// A mailbox's name in the settings (its place in the sidebar, or that it is hidden).
/// Labels go by their ids instead.
pub fn view_name(view: View) -> Option<&'static str> {
    Some(match view {
        View::Inbox => "inbox",
        View::Primary => "primary",
        View::Updates => "updates",
        View::Promotions => "promotions",
        View::Social => "social",
        View::Starred => "starred",
        View::Important => "important",
        View::Snoozed => "snoozed",
        View::Reminders => "reminders",
        View::Scheduled => "scheduled",
        View::Drafts => "drafts",
        View::Sent => "sent",
        View::Done => "done",
        View::AllMail => "all-mail",
        View::Spam => "spam",
        View::Trash => "trash",
        View::Every(_) | View::Search | View::Label(_) => return None,
    })
}

/// `defaults` in the order dragged (`order`, by name); any not named keep their default
/// order after those that are.
pub fn arrange(
    defaults: &[View],
    order: &[String],
    name: impl Fn(View) -> Option<String>,
) -> Vec<View> {
    let mut placed: Vec<View> = order
        .iter()
        .filter_map(|wanted| {
            defaults
                .iter()
                .copied()
                .find(|view| name(*view).as_deref() == Some(wanted.as_str()))
        })
        .collect();
    placed.dedup();
    for view in defaults {
        if !placed.contains(view) {
            placed.push(*view);
        }
    }
    placed
}

impl Sidebar<'_> {
    pub fn several(&self) -> bool {
        !self.demo && self.accounts.len() >= 2
    }

    /// The section's mailboxes in their default order. Under All inboxes, every account's,
    /// without the inbox and the Split Inbox: All inboxes is every account's inbox.
    fn defaults(&self, section: &str) -> Vec<View> {
        let views = self.own_defaults(section);
        if !self.every {
            return views;
        }
        if section == "split" {
            return Vec::new();
        }
        views
            .into_iter()
            .filter(|view| *view != View::Inbox)
            .map(View::every)
            .collect()
    }

    fn own_defaults(&self, section: &str) -> Vec<View> {
        let mut views = self.listed_defaults(section);
        if section == "mailbox" && self.scheduled {
            let at = views
                .iter()
                .position(|view| *view == View::Snoozed)
                .map_or(views.len(), |at| at + 1);
            views.insert(at, View::Scheduled);
        }
        views
    }

    fn listed_defaults(&self, section: &str) -> Vec<View> {
        match section {
            "split" if self.demo => vec![View::Inbox],
            "split" => nimbra_core::listing::split_mailboxes(self.folders),
            "mailbox" if self.demo => vec![
                View::Starred,
                View::Snoozed,
                View::Reminders,
                View::Drafts,
                View::Sent,
                View::Done,
            ],
            "mailbox" => nimbra_core::listing::mailboxes(self.folders),
            // An IMAP account's folders are its labels; every account's labels by name
            // (folders too) are listed under All inboxes. The sample's are drawn as they are.
            "labels" if self.demo => Vec::new(),
            "labels" => (0..self.labels).map(View::Label).collect(),
            _ => Vec::new(),
        }
    }

    /// The key the section's order is kept under: labels are each account's own.
    pub fn order_key(&self, section: &str) -> String {
        if section == "labels" && self.every {
            "labels:every".to_string()
        } else if section == "labels" {
            format!("labels:{}", self.shown)
        } else {
            section.to_string()
        }
    }

    fn name(&self, view: View) -> Option<String> {
        match view.base() {
            View::Label(index) => self.label_ids.get(index).cloned(),
            view => view_name(view).map(str::to_string),
        }
    }

    /// The section's mailboxes as the sidebar shows them: in the order dragged, without
    /// those hidden (unless the section is showing them). The open mailbox is never hidden,
    /// nor the inbox with one account.
    pub fn section(&self, section: &'static str) -> Vec<View> {
        let order = self
            .order
            .get(&self.order_key(section))
            .map(Vec::as_slice)
            .unwrap_or_default();
        let mut arranged = arrange(&self.defaults(section), order, |view| self.name(view));
        // Not in an order dragged while it was not listed: under Snoozed, where it comes.
        if !order.iter().any(|name| name == "scheduled")
            && let Some(at) = arranged.iter().position(|v| v.base() == View::Scheduled)
        {
            let scheduled = arranged.remove(at);
            let under = arranged
                .iter()
                .position(|v| v.base() == View::Snoozed)
                .map_or(arranged.len().min(at), |at| at + 1);
            arranged.insert(under, scheduled);
        }
        arranged
            .into_iter()
            .filter(|view| {
                self.revealing.contains(&section) || !self.is_hidden(*view) || *view == self.mailbox
            })
            .collect()
    }

    /// Whether the mailbox is hidden. The inbox is only while it can be (`inbox_hideable`).
    pub fn is_hidden(&self, view: View) -> bool {
        let view = view.base();
        (view != View::Inbox || self.inbox_hideable())
            && view_name(view).is_some_and(|name| self.hidden.iter().any(|h| h == name))
    }

    /// Whether the inbox may leave the sidebar: with two accounts or more, each account's
    /// row opens its inbox. With one, the Inbox row is the only way there (besides G I),
    /// so it stays, whatever was saved.
    pub fn inbox_hideable(&self) -> bool {
        self.accounts.len() >= 2
    }

    /// Whether the user can hide this mailbox (or show it again) now.
    pub fn can_hide(&self, view: View) -> bool {
        let view = view.base();
        view_name(view).is_some() && (view != View::Inbox || self.inbox_hideable())
    }

    /// The section's hidden mailboxes, in their order.
    pub fn hidden_views(&self, section: &'static str) -> Vec<View> {
        self.all_views(section)
            .into_iter()
            .filter(|view| self.is_hidden(*view))
            .collect()
    }

    /// Every mailbox of the section, hidden or not, in its order (Settings lists them).
    pub fn all_views(&self, section: &'static str) -> Vec<View> {
        let revealing = [section];
        Sidebar {
            revealing: &revealing,
            accounts: self.accounts.clone(),
            label_ids: self.label_ids.clone(),
            label_names: self.label_names.clone(),
            ..*self
        }
        .section(section)
    }

    /// How many of the section's mailboxes are hidden.
    pub fn hidden_in(&self, section: &str) -> usize {
        self.defaults(section)
            .into_iter()
            .filter(|view| self.is_hidden(*view))
            .count()
    }

    /// The section's labels as a tree, in the order dragged: each label under the nearest
    /// label listed whose name its own starts with, then "/" ("Finance/Investing/Bonds"
    /// under "Finance/Investing", or under "Finance" when that one is not listed), and
    /// labels side by side in the order dragged. One whose parent is not listed stays at
    /// the top with its whole name. Labels kept inside the inbox ("INBOX/Work",
    /// `inbox_holder`) come first, under the inbox: one level in, named without its part.
    /// Proton Mail Bridge's (`proton`) are named without Bridge's part, its labels after its
    /// folders. Folded labels' labels are here too (`shown_labels` leaves them out).
    pub fn label_tree(&self) -> Vec<TreeLabel> {
        let views = self.section("labels");
        let name_of = |view: View| match view.base() {
            View::Label(index) => self.label_names.get(index).cloned().unwrap_or_default(),
            _ => String::new(),
        };
        let names: Vec<String> = views.iter().map(|view| name_of(*view)).collect();
        let holder = inbox_holder(names.iter().map(String::as_str)).is_some();
        let at: std::collections::HashMap<&str, usize> = names
            .iter()
            .enumerate()
            .rev()
            .map(|(i, name)| (name.as_str(), i))
            .collect();
        // No label is named INBOX when labels are inside the inbox, so the nearest label
        // one is under is never the inbox itself.
        let parent: Vec<Option<usize>> = names
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let mut path = name.as_str();
                while let Some((head, _)) = path.rsplit_once('/') {
                    if let Some(&p) = at.get(head).filter(|p| **p != i) {
                        return Some(p);
                    }
                    path = head;
                }
                None
            })
            .collect();
        let inbox = |i: usize| holder && inside_inbox(&names[i]).is_some();
        let proton = self.proton();
        let tag = |i: usize| proton && matches!(Proton::part(&names[i]), Some((Proton::Labels, _)));
        let key = self.order_key("labels");
        let mut tree = Vec::with_capacity(views.len());
        // Depth first: each label, then the labels under it; the inbox's first, Proton
        // Mail Bridge's labels last.
        let tops = (0..views.len()).filter(|i| parent[*i].is_none());
        let (in_inbox, rest): (Vec<usize>, Vec<usize>) = tops.partition(|i| inbox(*i));
        let (rest, tags): (Vec<usize>, Vec<usize>) = rest.into_iter().partition(|i| !tag(*i));
        let mut stack: Vec<(usize, usize, usize, Vec<String>)> = in_inbox
            .into_iter()
            .map(|i| (i, 1, i, vec![self.inbox_fold_key()]))
            .chain(rest.into_iter().chain(tags).map(|i| (i, 0, i, Vec::new())))
            .collect();
        stack.reverse();
        while let Some((i, depth, top, above)) = stack.pop() {
            let under: Vec<usize> = (0..views.len()).filter(|c| parent[*c] == Some(i)).collect();
            let fold_key = format!("fold:{key}:{}", names[i]);
            let name = match parent[i] {
                Some(p) => names[i][names[p].len() + 1..].to_string(),
                None if inbox(i) => inside_inbox(&names[i]).unwrap_or_default().to_string(),
                None => match Proton::part(&names[i]) {
                    Some((_, rest)) if proton => rest.to_string(),
                    _ => names[i].clone(),
                },
            };
            tree.push(TreeLabel {
                view: views[i],
                depth,
                name,
                top: views[top],
                parent: !under.is_empty(),
                folded: !under.is_empty() && self.collapsed.contains(&fold_key),
                fold_key: fold_key.clone(),
                above: above.clone(),
                inbox: inbox(i),
                tag: tag(i),
            });
            let mut inside = above;
            inside.push(fold_key);
            stack.extend(
                under
                    .into_iter()
                    .rev()
                    .map(|c| (c, depth + 1, top, inside.clone())),
            );
        }
        tree
    }

    /// The key the inbox's labels fold away under (`Sidebar::collapsed`): each account's
    /// own, or under All inboxes every account's.
    pub fn inbox_fold_key(&self) -> String {
        format!("inbox:{}", self.order_key("labels"))
    }

    /// The account's labels are Proton Mail Bridge's (`on_bridge`): its folders are listed
    /// as folders and its labels in a Labels section of their own, each without Bridge's
    /// part of the name. One account's: under All inboxes every account's labels are
    /// listed together by their whole names.
    pub fn proton(&self) -> bool {
        self.proton && !self.every && !self.demo
    }

    /// Whether labels are kept inside the inbox (`inbox_holder`).
    pub fn inbox_has_labels(&self) -> bool {
        inbox_holder(self.label_names.iter().map(String::as_str)).is_some()
    }

    /// Whether the inbox's labels are folded away.
    pub fn inbox_folded(&self) -> bool {
        self.collapsed.contains(&self.inbox_fold_key())
    }

    /// The section whose Inbox row the labels inside the inbox sit under, as a label's
    /// sit under it. None when there is no such row: under All inboxes (every account's
    /// inbox is All inboxes), or with the inbox hidden. They head the labels then, under
    /// a row of their own for the inbox that folds them.
    pub fn inbox_holds(&self) -> Option<&'static str> {
        if self.every || !self.inbox_has_labels() {
            return None;
        }
        ["split", "mailbox"]
            .into_iter()
            .find(|section| self.section(section).contains(&View::Inbox))
    }

    /// The tree, each label with whether it shows: one under a folded label does not, but
    /// the open one and the labels it is under always do (in a folded section too).
    pub fn label_rows(&self) -> Vec<LabelRow> {
        let tree = self.label_tree();
        let open = tree.iter().find(|l| l.view == self.mailbox);
        let chain: Vec<String> = open
            .map(|l| {
                let mut keys = l.above.clone();
                keys.push(l.fold_key.clone());
                keys
            })
            .unwrap_or_default();
        tree.into_iter()
            .map(|label| {
                let kept = chain.contains(&label.fold_key);
                let hidden_by = if kept {
                    Vec::new()
                } else {
                    label
                        .above
                        .iter()
                        .filter(|key| self.collapsed.contains(key))
                        .cloned()
                        .collect()
                };
                LabelRow {
                    label,
                    kept,
                    hidden_by,
                }
            })
            .collect()
    }

    /// The tree's labels on screen (`label_rows`), but in a folded section.
    #[cfg(test)]
    pub fn shown_labels(&self) -> Vec<TreeLabel> {
        self.label_rows()
            .into_iter()
            .filter(|row| row.hidden_by.is_empty())
            .map(|row| row.label)
            .collect()
    }

    /// Top to bottom. A folded section still has the open mailbox, as on screen; the demo's
    /// sample rows, which do nothing, are left out. Labels folded under another are not
    /// there (`shown_labels`); those inside the inbox follow the Inbox row
    /// (`inbox_holds`), or head the labels.
    pub fn rows(&self) -> Vec<Row> {
        let open = |key: &str| !self.collapsed.iter().any(|k| k == key);
        let mut rows = vec![Row::Search];
        if self.several() {
            rows.push(Row::AllInboxes);
            for id in &self.accounts {
                if open("accounts") || (id == self.shown && !self.mailbox.is_every()) {
                    rows.push(Row::Account(id.clone()));
                }
            }
        }
        // The tree's labels, those folded away left out; in a folded section, the open one
        // and those it is under.
        let shown: Vec<LabelRow> = self
            .label_rows()
            .into_iter()
            .filter(|row| row.hidden_by.is_empty())
            .collect();
        let holds = self.inbox_holds();
        // Under the Inbox row, those inside the inbox; under Labels, the rest (and with no
        // such row, those too); Proton Mail Bridge's labels in a section of their own.
        let labels = |inbox: bool, tag: bool| -> Vec<(View, bool)> {
            shown
                .iter()
                .filter(|row| holds.is_none() || row.label.inbox == inbox)
                .filter(|row| row.label.tag == tag)
                .map(|row| (row.label.view, row.kept))
                .collect()
        };
        let inbox_kept = holds.is_some() && self.inbox_kept();
        for key in ["split", "mailbox", "labels", "tags"] {
            let views: Vec<(View, bool)> = if key == "labels" {
                labels(false, false)
            } else if key == "tags" {
                labels(false, true)
            } else {
                let mut views = Vec::new();
                for view in self.section(key) {
                    let kept = view == self.mailbox || (view == View::Inbox && inbox_kept);
                    views.push((view, kept));
                    if view == View::Inbox && holds == Some(key) {
                        views.extend(labels(true, false));
                    }
                }
                views
            };
            for (view, kept) in views {
                if open(key) || kept {
                    rows.push(Row::Mailbox(view));
                }
            }
        }
        rows.push(Row::Settings);
        rows
    }

    /// The open label is inside the inbox: the Inbox row it is under stays with it, in a
    /// folded section too, as a label's parents do.
    pub fn inbox_kept(&self) -> bool {
        self.label_tree()
            .iter()
            .any(|label| label.inbox && label.view == self.mailbox)
    }

    /// The row of what is open, where the cursor starts.
    pub fn here(&self) -> Row {
        match self.mailbox {
            view if view.base() == View::Search => Row::Search,
            View::ALL_INBOXES if !self.several() => Row::Mailbox(View::Inbox),
            View::ALL_INBOXES => Row::AllInboxes,
            view => Row::Mailbox(view),
        }
    }

    /// Where ⌘1 to ⌘9 go: All inboxes and then each account, or with one account its Inbox.
    pub fn numbered(&self) -> Vec<Row> {
        if self.several() {
            std::iter::once(Row::AllInboxes)
                .chain(self.accounts.iter().cloned().map(Row::Account))
                .collect()
        } else {
            vec![Row::Mailbox(View::Inbox)]
        }
    }
}

/// Moves `at` by `delta` within `len` rows, stopping at either end.
pub fn step(at: usize, delta: isize, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    (at.min(len - 1) as isize + delta).clamp(0, len as isize - 1) as usize
}

/// Shift with an arrow: the picked rows run from the open one to `end`, which moves by
/// `delta`. Positions are in the list as shown. Returns the new end and what is picked.
pub fn extend(open: usize, end: usize, delta: isize, len: usize) -> (usize, Vec<usize>) {
    let end = step(end, delta, len);
    let open = open.min(len.saturating_sub(1));
    (end, (open.min(end)..=open.max(end)).collect())
}

/// A piece of a shortcut on the sheet: a key cap, a word between caps ("/", "then"), or
/// the keys of an action that can be changed (`shortcuts::TABLE`), as they are now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cap {
    Key(&'static str),
    Word(&'static str),
    /// A word between caps that is translated: its message's key.
    Text(&'static str),
    /// The action's keys, by its id.
    Action(&'static str),
    /// The Go to shortcuts (G, then a letter), together.
    GoTo,
}

const fn k(key: &'static str) -> Cap {
    Cap::Key(key)
}

const fn w(word: &'static str) -> Cap {
    Cap::Word(word)
}

const fn a(id: &'static str) -> Cap {
    Cap::Action(id)
}

/// One row of the shortcuts sheet: the keys, and what they do.
pub type Shortcut = (&'static [Cap], &'static str);

/// What the sheet draws of a row's caps.
#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    Key(String),
    Word(String),
}

/// The Go to actions, in the sheet's order.
const GO_TO: [&str; 7] = [
    "go-inbox",
    "go-starred",
    "go-snoozed",
    "go-scheduled",
    "go-sent",
    "go-drafts",
    "go-all-mail",
];

/// A row's caps as drawn, with the keys in effect now.
pub fn pieces(caps: &[Cap]) -> Vec<Piece> {
    pieces_with(caps, crate::shortcuts::keys)
}

/// A row's caps as drawn, with `keys` giving each action's keys.
pub fn pieces_with(caps: &[Cap], keys: impl Fn(&str) -> Vec<String>) -> Vec<Piece> {
    use crate::shortcuts::{compact, glyph};
    let mut out = Vec::new();
    for cap in caps {
        match cap {
            Cap::Key(key) => out.push(Piece::Key(key.to_string())),
            Cap::Word(word) => out.push(Piece::Word(word.to_string())),
            Cap::Text(key) => out.push(Piece::Word(crate::i18n::lookup(key, None).to_string())),
            Cap::Action(id) => {
                let shown = compact(&keys(id));
                if shown.is_empty() {
                    out.push(Piece::Word(t!("keyboard-no-key").to_string()));
                }
                out.extend(shown.into_iter().map(Piece::Key));
            }
            Cap::GoTo => {
                let firsts: Vec<String> = GO_TO
                    .iter()
                    .filter_map(|id| keys(id).into_iter().next())
                    .collect();
                let steps: Vec<Vec<&str>> = firsts
                    .iter()
                    .map(|key| key.split_whitespace().collect())
                    .collect();
                // G, then I S B L T D A: every one is G and a letter.
                let shared = steps
                    .first()
                    .filter(|first| first.len() == 2)
                    .map(|first| first[0])
                    .filter(|lead| steps.iter().all(|s| s.len() == 2 && s[0] == *lead));
                match shared {
                    Some(lead) if firsts.len() == GO_TO.len() => {
                        out.push(Piece::Key(glyph(lead)));
                        out.push(Piece::Word(t!("keyboard-then").to_string()));
                        out.extend(steps.iter().map(|s| Piece::Key(glyph(s[1]))));
                    }
                    _ if firsts.is_empty() => {
                        out.push(Piece::Word(t!("keyboard-no-key").to_string()))
                    }
                    _ => out.extend(firsts.iter().map(|key| Piece::Key(glyph(key)))),
                }
            }
        }
    }
    out
}

/// Triage's last row: the thread's menu, which is the mouse's, not a key.
const RIGHT_CLICK: Cap = Cap::Text("keyboard-right-click");

/// The shortcuts sheet (?), one tab each. Tab names and what the rows do are message keys,
/// drawn with `i18n::lookup`.
pub const SHORTCUT_TABS: &[(&str, &[Shortcut])] = &[
    (
        "keyboard-tab-move",
        &[
            (&[a("next"), w("/"), a("prev")], "keyboard-next-thread"),
            (&[a("focus-sidebar")], "keyboard-sidebar"),
            (&[a("first"), w("/"), a("last")], "keyboard-first-thread"),
            (&[a("pick-thread")], "keyboard-pick-thread"),
            (
                &[a("pick-up"), w("/"), a("pick-down")],
                "keyboard-pick-more",
            ),
            (&[a("open-in-window")], "keyboard-open-window"),
            (&[a("page-down"), w("/"), a("page-up")], "keyboard-page"),
            (&[Cap::GoTo], "keyboard-go-to"),
            (&[k("⌘1"), w("…"), k("⌘9")], "keyboard-switch-account"),
            (&[a("back"), w("/"), a("forward")], "keyboard-back-forward"),
        ],
    ),
    (
        "keyboard-tab-triage",
        &[
            (&[a("mark-done")], "keyboard-mark-done"),
            (&[a("snooze")], "keyboard-snooze"),
            (&[a("move-to"), w("/"), a("label")], "keyboard-move-to"),
            (
                &[a("toggle-star"), w("/"), a("mark-unread")],
                "keyboard-star",
            ),
            (
                &[a("trash"), w("/"), a("report-spam")],
                "keyboard-trash-spam",
            ),
            (&[a("undo")], "keyboard-undo"),
            (&[a("select-all")], "keyboard-select-all"),
            (
                &[a("focus-search"), w("/"), a("command-palette")],
                "keyboard-search",
            ),
            (&[a("toggle-original")], "keyboard-original"),
            (&[RIGHT_CLICK], "keyboard-more-actions"),
        ],
    ),
    (
        "keyboard-tab-write",
        &[
            (&[a("compose")], "keyboard-new-message"),
            (&[a("reply"), w("/"), a("reply-all")], "keyboard-reply"),
            (&[a("forward-message")], "keyboard-forward"),
            (&[a("undo")], "keyboard-undo-send"),
            (&[a("send-scheduled-now")], "keyboard-send-scheduled"),
        ],
    ),
    (
        "keyboard-tab-compose",
        &[
            (&[a("send")], "keyboard-send"),
            (&[a("send-later")], "keyboard-send-later"),
            (&[a("save-draft")], "keyboard-save-draft"),
            (&[a("attach-files")], "keyboard-attach"),
            (&[k("⇥"), w("/"), k("⇧⇥")], "keyboard-next-field"),
            (&[a("full-compose")], "keyboard-full-compose"),
            (&[a("bold"), a("italic"), a("underline")], "keyboard-format"),
            (&[a("link")], "keyboard-link"),
            (&[a("paste-plain")], "keyboard-paste-plain"),
        ],
    ),
    (
        "keyboard-tab-window",
        &[
            (&[a("toggle-sidebar")], "keyboard-toggle-sidebar"),
            (&[a("toggle-list")], "keyboard-toggle-list"),
            (&[a("reload")], "keyboard-reload"),
            (&[a("toggle-theme")], "keyboard-theme"),
            (&[a("print"), w("/"), a("print-message")], "keyboard-print"),
            (
                &[k("⌘+"), w("/"), k("⌘−"), w("/"), k("⌘0")],
                "keyboard-zoom",
            ),
            (&[a("full-view"), w("/"), k("esc")], "keyboard-full-view"),
            (
                &[a("settings"), w("/"), a("shortcuts")],
                "keyboard-settings",
            ),
            (&[a("close-window"), w("/"), k("⌘Q")], "keyboard-close"),
            (&[a("minimise"), w("/"), a("hide-app")], "keyboard-minimise"),
        ],
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(n: usize) -> Vec<String> {
        (0..n)
            .map(|i| {
                if i == 0 {
                    String::new()
                } else {
                    format!("a{i}")
                }
            })
            .collect()
    }

    fn sidebar<'a>(accounts: &[String], collapsed: &'a [String], mailbox: View) -> Sidebar<'a> {
        Sidebar {
            accounts: accounts.to_vec(),
            shown: "",
            mailbox,
            demo: false,
            every: accounts.len() >= 2 && mailbox.is_every(),
            folders: false,
            labels: 3,
            label_ids: vec!["L0".into(), "L1".into(), "L2".into()],
            label_names: vec!["Clients".into(), "Finance".into(), "Travel".into()],
            collapsed,
            order: &NO_ORDER,
            hidden: &[],
            revealing: &[],
            scheduled: false,
            proton: false,
        }
    }

    /// One account's labels: nested, one whose parent is not a label, and a plain one.
    const TREE: [&str; 6] = [
        "Finance/Taxes",
        "Book Club",
        "Finance",
        "Finance/Investing/Bonds",
        "Finance/Investing",
        "Travel/2026",
    ];

    fn tree_sidebar<'a>(
        accounts: &[String],
        collapsed: &'a [String],
        order: &'a std::collections::HashMap<String, Vec<String>>,
        mailbox: View,
    ) -> Sidebar<'a> {
        Sidebar {
            labels: TREE.len(),
            label_ids: (0..TREE.len()).map(|i| format!("L{i}")).collect(),
            label_names: TREE.iter().map(|n| n.to_string()).collect(),
            order,
            ..sidebar(accounts, collapsed, mailbox)
        }
    }

    fn shown(labels: &[TreeLabel]) -> Vec<(usize, &str)> {
        labels.iter().map(|l| (l.depth, l.name.as_str())).collect()
    }

    #[test]
    fn nested_labels_sit_under_theirs_with_their_own_names() {
        let accounts = ids(1);
        let bar = tree_sidebar(&accounts, &[], &NO_ORDER, View::Inbox);
        let tree = bar.label_tree();
        assert_eq!(
            shown(&tree),
            [
                (0, "Book Club"),
                (0, "Finance"),
                (1, "Taxes"),
                (1, "Investing"),
                (2, "Bonds"),
                // Travel is not a label: the whole name, at the top.
                (0, "Travel/2026"),
            ]
        );
        // In the colour of the top of their branch; only those with labels under them fold.
        assert!(tree[2..5].iter().all(|l| l.top == View::Label(2)));
        let parents: Vec<&str> = tree
            .iter()
            .filter(|l| l.parent)
            .map(|l| l.name.as_str())
            .collect();
        assert_eq!(parents, ["Finance", "Investing"]);
        // Each account's own fold, by the whole name.
        assert_eq!(tree[3].fold_key, "fold:labels::Finance/Investing");
    }

    #[test]
    fn a_folded_label_hides_those_under_it_but_never_the_open_one() {
        let accounts = ids(1);
        let folded = vec!["fold:labels::Finance".to_string()];
        let bar = tree_sidebar(&accounts, &folded, &NO_ORDER, View::Inbox);
        assert_eq!(
            shown(&bar.shown_labels()),
            [(0, "Book Club"), (0, "Finance"), (0, "Travel/2026")]
        );
        assert!(bar.label_tree()[1].folded);
        // The arrows skip them too.
        let rows = bar.rows();
        assert!(rows.contains(&Row::Mailbox(View::Label(2))));
        assert!(!rows.contains(&Row::Mailbox(View::Label(0))));
        assert!(!rows.contains(&Row::Mailbox(View::Label(3))));
        // Bonds open: it shows with the labels it is under, the rest stay folded away.
        let bar = tree_sidebar(&accounts, &folded, &NO_ORDER, View::Label(3));
        assert_eq!(
            shown(&bar.shown_labels()),
            [
                (0, "Book Club"),
                (0, "Finance"),
                (1, "Investing"),
                (2, "Bonds"),
                (0, "Travel/2026"),
            ]
        );
        // A label with nothing under it does not fold.
        let lone = vec!["fold:labels::Book Club".to_string()];
        let bar = tree_sidebar(&accounts, &lone, &NO_ORDER, View::Inbox);
        assert!(!bar.label_tree()[0].folded);
    }

    #[test]
    fn a_folded_section_keeps_the_open_label_with_those_it_is_under() {
        let accounts = ids(1);
        let folded = vec!["labels".to_string()];
        // Bonds open: Finance and Investing stay with it, so it is not left alone.
        let bar = tree_sidebar(&accounts, &folded, &NO_ORDER, View::Label(3));
        let kept: Vec<View> = bar
            .label_rows()
            .into_iter()
            .filter(|row| row.kept)
            .map(|row| row.label.view)
            .collect();
        assert_eq!(kept, [View::Label(2), View::Label(4), View::Label(3)]);
        let rows = bar.rows();
        for view in [View::Label(2), View::Label(4), View::Label(3)] {
            assert!(rows.contains(&Row::Mailbox(view)), "{view:?}");
        }
        for view in [View::Label(0), View::Label(1), View::Label(5)] {
            assert!(!rows.contains(&Row::Mailbox(view)), "{view:?}");
        }
    }

    #[test]
    fn labels_side_by_side_keep_the_order_dragged() {
        let accounts = ids(1);
        // Investing dragged above Taxes, and Finance above Book Club.
        let order = std::collections::HashMap::from([(
            "labels:".to_string(),
            vec!["L2".into(), "L4".into(), "L0".into()],
        )]);
        let bar = tree_sidebar(&accounts, &[], &order, View::Inbox);
        assert_eq!(
            shown(&bar.label_tree()),
            [
                (0, "Finance"),
                (1, "Investing"),
                (2, "Bonds"),
                (1, "Taxes"),
                (0, "Book Club"),
                (0, "Travel/2026"),
            ]
        );
    }

    /// An IMAP account whose folders are kept inside the inbox, as Dovecot and Courier
    /// keep them, with a top-level folder by one of their names.
    fn inbox_sidebar<'a>(
        accounts: &[String],
        names: &[&str],
        collapsed: &'a [String],
        mailbox: View,
    ) -> Sidebar<'a> {
        Sidebar {
            folders: true,
            labels: names.len(),
            label_ids: (0..names.len()).map(|i| format!("L{i}")).collect(),
            label_names: names.iter().map(|n| n.to_string()).collect(),
            ..sidebar(accounts, collapsed, mailbox)
        }
    }

    const IN_INBOX: [&str; 5] = [
        "INBOX/Work",
        "Archive",
        "INBOX/Receipts",
        "Work",
        "INBOX/Work/Clients",
    ];

    #[test]
    fn labels_inside_the_inbox_sit_under_it_by_their_own_names() {
        let accounts = ids(1);
        let bar = inbox_sidebar(&accounts, &IN_INBOX, &[], View::Inbox);
        let tree = bar.label_tree();
        assert_eq!(
            shown(&tree),
            [
                (1, "Work"),
                (2, "Clients"),
                (1, "Receipts"),
                (0, "Archive"),
                // A top-level Work beside the inbox's own: each where it is.
                (0, "Work"),
            ]
        );
        let inbox: Vec<bool> = tree.iter().map(|l| l.inbox).collect();
        assert_eq!(inbox, [true, true, true, false, false]);
        // Each top of the inbox's branches has its own colour, its labels its colour.
        assert_eq!(tree[1].top, View::Label(0));
        assert_eq!(tree[2].top, View::Label(2));
        // Under the inbox's fold, which is the account's own.
        assert_eq!(bar.inbox_fold_key(), "inbox:labels:");
        assert_eq!(tree[1].above, ["inbox:labels:", "fold:labels::INBOX/Work"]);
        assert!(tree[3].above.is_empty());
        // An IMAP account's inbox heads MAILBOX: they are under its row, the rest in Labels.
        assert_eq!(bar.inbox_holds(), Some("mailbox"));
        let rows = bar.rows();
        let at = |view: View| rows.iter().position(|r| *r == Row::Mailbox(view)).unwrap();
        assert_eq!(
            [View::Inbox, View::Label(0), View::Label(4), View::Label(2)].map(at),
            [1, 2, 3, 4].map(|n| at(View::Inbox) + n - 1)
        );
        assert_eq!(at(View::Label(2)) + 1, at(View::Starred));
        assert!(at(View::Label(1)) > at(View::Trash));
        assert!(at(View::Label(3)) > at(View::Trash));
    }

    #[test]
    fn the_inbox_is_inbox_in_any_case_but_a_label_named_inbox_is_a_label() {
        assert_eq!(inside_inbox("Inbox/Work"), Some("Work"));
        assert_eq!(inside_inbox("inbox/a/b"), Some("a/b"));
        assert_eq!(inside_inbox("INBOX/"), None);
        assert_eq!(inside_inbox("INBOXES/Work"), None);
        assert_eq!(inside_inbox("INBOX"), None);
        assert_eq!(inbox_holder(["Archive", "Inbox/Work"]), Some("Inbox"));
        assert_eq!(inbox_holder(["Archive", "Work"]), None);
        let inbox = Holders {
            inbox: Some("Inbox"),
            proton: false,
        };
        assert_eq!(shown_label("Inbox/Work/Sub", inbox), "Work/Sub");
        assert_eq!(shown_label("Archive", inbox), "Archive");
        assert_eq!(shown_label("INBOX/Work", Holders::default()), "INBOX/Work");
        let accounts = ids(1);
        let bar = inbox_sidebar(&accounts, &["inbox/Work", "Archive"], &[], View::Inbox);
        assert_eq!(shown(&bar.label_tree()), [(1, "Work"), (0, "Archive")]);
        // A label named INBOX (a JMAP or Gmail one): those inside it are its own, as any
        // label's are, and nothing is under the Inbox row.
        let names = ["INBOX/Work", "INBOX"];
        assert_eq!(inbox_holder(names), None);
        let bar = inbox_sidebar(&accounts, &names, &[], View::Inbox);
        assert_eq!(shown(&bar.label_tree()), [(0, "INBOX"), (1, "Work")]);
        assert!(bar.label_tree().iter().all(|l| !l.inbox));
        assert_eq!(bar.inbox_holds(), None);
    }

    #[test]
    fn proton_bridge_folders_and_labels_are_named_without_bridges_part() {
        let label = |name: &str, proton| crate::mail::Label {
            proton,
            ..crate::mail::Label::new(name, name)
        };
        let bridge = [
            label("Folders/Work", Some(Proton::Folders)),
            label("Labels/Todo", Some(Proton::Labels)),
        ];
        assert!(on_bridge(&bridge));
        // The names alone do not make it Bridge: the engine says so.
        assert!(!on_bridge(&[label("Folders/Work", None)]));
        let proton = Holders::of(&bridge);
        assert!(proton.proton);
        assert_eq!(shown_label("Folders/Work/Clients", proton), "Work/Clients");
        assert_eq!(shown_label("Labels/Todo", proton), "Todo");
        assert_eq!(shown_label("Archive", proton), "Archive");
        assert_eq!(
            shown_label("Folders/Work", Holders::default()),
            "Folders/Work"
        );
    }

    #[test]
    fn proton_bridge_labels_have_a_section_of_their_own_after_the_folders() {
        let accounts = ids(1);
        let names = [
            "Labels/Todo",
            "Folders/Work",
            "Folders/Work/Clients",
            "Labels/Waiting",
            "Folders/Receipts",
        ];
        let bridge = |folded, mailbox| Sidebar {
            proton: true,
            ..inbox_sidebar(&accounts, &names, folded, mailbox)
        };
        // Not without the engine saying it is Bridge.
        assert!(!inbox_sidebar(&accounts, &names, &[], View::Inbox).proton());
        let bar = bridge(&[], View::Inbox);
        assert!(bar.proton());
        let tree = bar.label_tree();
        assert_eq!(
            shown(&tree),
            [
                (0, "Work"),
                (1, "Clients"),
                (0, "Receipts"),
                (0, "Todo"),
                (0, "Waiting"),
            ]
        );
        let tags: Vec<bool> = tree.iter().map(|l| l.tag).collect();
        assert_eq!(tags, [false, false, false, true, true]);
        // The arrows walk the folders, then the labels.
        let labels: Vec<Row> = bar
            .rows()
            .into_iter()
            .filter(|row| matches!(row, Row::Mailbox(View::Label(_))))
            .collect();
        let at = |i| Row::Mailbox(View::Label(i));
        assert_eq!(labels, [at(1), at(2), at(4), at(0), at(3)]);
        // The Labels section folds on its own, but never away from the open label.
        let folded = vec!["tags".to_string()];
        let bar = bridge(&folded, View::Inbox);
        let rows = bar.rows();
        assert!(rows.contains(&at(1)));
        assert!(!rows.contains(&at(0)) && !rows.contains(&at(3)));
        let bar = bridge(&folded, View::Label(3));
        let rows = bar.rows();
        assert!(rows.contains(&at(3)) && !rows.contains(&at(0)));
        // Under All inboxes, every account's are listed together, by their whole names.
        let accounts = ids(2);
        let bar = Sidebar {
            proton: true,
            ..inbox_sidebar(&accounts, &names, &[], View::ALL_INBOXES)
        };
        assert!(!bar.proton());
        assert!(bar.label_tree().iter().all(|l| !l.tag));
    }

    #[test]
    fn deeper_labels_inside_the_inbox_nest_as_labels_do() {
        let accounts = ids(1);
        // INBOX/a is not a folder: a/b is the inbox's, by its whole name below it.
        let bar = inbox_sidebar(&accounts, &["INBOX/a/b", "INBOX/a/b/c"], &[], View::Inbox);
        assert_eq!(shown(&bar.label_tree()), [(1, "a/b"), (2, "c")]);
    }

    #[test]
    fn the_inbox_folds_its_labels_away_but_never_the_open_one() {
        let accounts = ids(1);
        let folded = vec!["inbox:labels:".to_string()];
        let bar = inbox_sidebar(&accounts, &IN_INBOX, &folded, View::Inbox);
        assert!(bar.inbox_folded());
        let rows = bar.rows();
        for view in [View::Label(0), View::Label(2), View::Label(4)] {
            assert!(!rows.contains(&Row::Mailbox(view)), "{view:?}");
        }
        assert!(rows.contains(&Row::Mailbox(View::Label(1))));
        assert!(rows.contains(&Row::Mailbox(View::Label(3))));
        // Clients open: it shows with Work, under the Inbox row.
        let bar = inbox_sidebar(&accounts, &IN_INBOX, &folded, View::Label(4));
        let rows = bar.rows();
        let inbox = rows
            .iter()
            .position(|r| *r == Row::Mailbox(View::Inbox))
            .unwrap();
        assert_eq!(
            rows[inbox..inbox + 3],
            [
                Row::Mailbox(View::Inbox),
                Row::Mailbox(View::Label(0)),
                Row::Mailbox(View::Label(4)),
            ]
        );
        assert!(!rows.contains(&Row::Mailbox(View::Label(2))));
        // A folded MAILBOX keeps the Inbox row with the open label inside it.
        let folded = vec!["mailbox".to_string()];
        let bar = inbox_sidebar(&accounts, &IN_INBOX, &folded, View::Label(2));
        assert!(bar.inbox_kept());
        let rows = bar.rows();
        assert!(rows.contains(&Row::Mailbox(View::Inbox)));
        assert!(rows.contains(&Row::Mailbox(View::Label(2))));
        assert!(!rows.contains(&Row::Mailbox(View::Label(0))));
        assert!(!rows.contains(&Row::Mailbox(View::Starred)));
    }

    #[test]
    fn with_no_inbox_row_the_inboxs_labels_head_the_labels() {
        let two = ids(2);
        // The inbox hidden: nothing to be under, so they come first in Labels.
        let hidden = ["inbox".to_string()];
        let bar = Sidebar {
            hidden: &hidden,
            ..inbox_sidebar(&two, &IN_INBOX, &[], View::Sent)
        };
        assert_eq!(bar.inbox_holds(), None);
        assert!(bar.inbox_has_labels());
        let rows = bar.rows();
        let labels: Vec<&Row> = rows
            .iter()
            .filter(|r| matches!(r, Row::Mailbox(View::Label(_))))
            .collect();
        assert_eq!(
            labels,
            [0, 4, 2, 1, 3]
                .map(|i| Row::Mailbox(View::Label(i)))
                .iter()
                .collect::<Vec<_>>()
        );
        // Under All inboxes too, every account's by name, folding under their own key.
        let every = inbox_sidebar(&two, &IN_INBOX, &[], View::ALL_INBOXES);
        assert_eq!(every.inbox_holds(), None);
        assert_eq!(every.inbox_fold_key(), "inbox:labels:every");
        assert_eq!(every.label_tree()[0].name, "Work");
        assert!(every.label_tree()[0].inbox);
    }

    #[test]
    fn all_inboxes_lists_every_accounts_mailboxes() {
        let several = ids(2);
        let all = sidebar(&several, &[], View::ALL_INBOXES);
        let rows = all.rows();
        // The inbox is All inboxes itself; the rest are every account's.
        assert!(!rows.contains(&Row::Mailbox(View::Inbox)));
        assert!(!rows.contains(&Row::Mailbox(View::every(View::Inbox))));
        for view in [View::Trash, View::Sent, View::Important, View::Label(0)] {
            assert!(rows.contains(&Row::Mailbox(View::every(view))), "{view:?}");
            assert!(!rows.contains(&Row::Mailbox(view)), "{view:?}");
        }
        // No Split Inbox: All inboxes is every account's inbox.
        for view in [View::Primary, View::Updates, View::Promotions, View::Social] {
            assert!(!rows.contains(&Row::Mailbox(View::every(view))), "{view:?}");
            assert!(!rows.contains(&Row::Mailbox(view)), "{view:?}");
        }
        assert_eq!(all.here(), Row::AllInboxes);
        // Every account's Trash open: still every account's mailboxes, Trash the one here.
        let trash = sidebar(&several, &[], View::every(View::Trash));
        assert_eq!(trash.here(), Row::Mailbox(View::every(View::Trash)));
        assert!(
            trash
                .rows()
                .contains(&Row::Mailbox(View::every(View::Sent)))
        );
        // One account's own mailbox: its own again.
        let own = sidebar(&several, &[], View::Trash).rows();
        assert!(own.contains(&Row::Mailbox(View::Inbox)));
        assert!(own.contains(&Row::Mailbox(View::Sent)));
        // Hiding a mailbox hides every account's too.
        let hidden = ["sent".to_string()];
        let bar = Sidebar {
            hidden: &hidden,
            ..sidebar(&several, &[], View::ALL_INBOXES)
        };
        assert!(!bar.rows().contains(&Row::Mailbox(View::every(View::Sent))));
    }

    #[test]
    fn an_imap_accounts_folders_are_listed() {
        let one = ids(1);
        let bar = Sidebar {
            folders: true,
            ..sidebar(&one, &[], View::Inbox)
        };
        assert_eq!(
            bar.section("labels"),
            [View::Label(0), View::Label(1), View::Label(2)]
        );
        assert!(bar.rows().contains(&Row::Mailbox(View::Label(2))));
    }

    static NO_ORDER: std::sync::LazyLock<std::collections::HashMap<String, Vec<String>>> =
        std::sync::LazyLock::new(Default::default);

    #[test]
    fn mailboxes_follow_the_order_dragged_and_leave_out_the_hidden() {
        let accounts = ids(1);
        let mut order = std::collections::HashMap::new();
        order.insert("mailbox".to_string(), vec!["sent".into(), "starred".into()]);
        order.insert("labels:".to_string(), vec!["L2".into()]);
        let hidden = ["spam".to_string(), "inbox".to_string()];
        let bar = Sidebar {
            order: &order,
            hidden: &hidden,
            ..sidebar(&accounts, &[], View::Inbox)
        };
        let mailbox = bar.section("mailbox");
        assert_eq!(mailbox[..3], [View::Sent, View::Starred, View::Important]);
        assert!(!mailbox.contains(&View::Spam));
        assert_eq!(bar.hidden_in("mailbox"), 1);
        // The inbox is never hidden; labels have their own order.
        assert_eq!(bar.section("split")[0], View::Inbox);
        assert_eq!(
            bar.section("labels"),
            [View::Label(2), View::Label(0), View::Label(1)]
        );
        // Showing the hidden ones, or having one open, brings it back.
        let revealing = Sidebar {
            revealing: &["mailbox"],
            ..bar
        };
        assert!(revealing.section("mailbox").contains(&View::Spam));
        let open = Sidebar {
            mailbox: View::Spam,
            order: &order,
            hidden: &hidden,
            ..sidebar(&accounts, &[], View::Spam)
        };
        assert!(open.section("mailbox").contains(&View::Spam));
    }

    #[test]
    fn the_inbox_hides_only_while_the_accounts_lead_to_it() {
        let hidden = ["inbox".to_string(), "spam".to_string()];
        // One account: the Inbox row is the only way there; it stays.
        let one = ids(1);
        let alone = Sidebar {
            hidden: &hidden,
            ..sidebar(&one, &[], View::Sent)
        };
        assert!(!alone.can_hide(View::Inbox));
        assert!(!alone.is_hidden(View::Inbox));
        assert_eq!(alone.section("split")[0], View::Inbox);
        // Two: each account's row opens its inbox, so it can go.
        let two = ids(2);
        let several = Sidebar {
            hidden: &hidden,
            ..sidebar(&two, &[], View::Sent)
        };
        assert!(several.can_hide(View::Inbox));
        assert!(several.is_hidden(View::Inbox));
        assert!(!several.section("split").contains(&View::Inbox));
        assert_eq!(several.hidden_views("split"), [View::Inbox]);
        assert_eq!(several.hidden_views("mailbox"), [View::Spam]);
        // The one open stays, hidden or not.
        let open = Sidebar {
            hidden: &hidden,
            ..sidebar(&two, &[], View::Inbox)
        };
        assert!(open.section("split").contains(&View::Inbox));
    }

    #[test]
    fn one_account_walks_search_mailboxes_labels_and_settings() {
        let accounts = ids(1);
        let rows = sidebar(&accounts, &[], View::Inbox).rows();
        assert_eq!(rows.first(), Some(&Row::Search));
        assert_eq!(rows[1], Row::Mailbox(View::Inbox));
        assert!(!rows.contains(&Row::AllInboxes));
        assert_eq!(rows[rows.len() - 2], Row::Mailbox(View::Label(2)));
        assert_eq!(rows.last(), Some(&Row::Settings));
        assert_eq!(rows.len(), 1 + 5 + 10 + 3 + 1);
    }

    #[test]
    fn several_accounts_come_first_after_search() {
        let accounts = ids(3);
        let rows = sidebar(&accounts, &[], View::Inbox).rows();
        assert_eq!(
            rows[1..5],
            [
                Row::AllInboxes,
                Row::Account(String::new()),
                Row::Account("a1".into()),
                Row::Account("a2".into()),
            ]
        );
    }

    #[test]
    fn a_folded_section_keeps_only_what_is_open() {
        let accounts = ids(3);
        let collapsed = [
            "mailbox".to_string(),
            "accounts".to_string(),
            "labels".into(),
        ];
        let rows = sidebar(&accounts, &collapsed, View::Sent).rows();
        assert!(rows.contains(&Row::Mailbox(View::Sent)));
        assert!(!rows.contains(&Row::Mailbox(View::Starred)));
        assert!(
            !rows
                .iter()
                .any(|r| matches!(r, Row::Mailbox(View::Label(_))))
        );
        // The account shown stays, as on screen; the others fold away.
        assert!(rows.contains(&Row::Account(String::new())));
        assert!(!rows.contains(&Row::Account("a1".into())));
        // In All inboxes no account is shown, so none stays.
        let all = sidebar(&accounts, &collapsed, View::ALL_INBOXES).rows();
        assert!(!all.iter().any(|r| matches!(r, Row::Account(_))));
    }

    #[test]
    fn every_label_is_listed() {
        let accounts = ids(1);
        let mut many = sidebar(&accounts, &[], View::Inbox);
        many.labels = 90;
        let labels = many
            .rows()
            .iter()
            .filter(|r| matches!(r, Row::Mailbox(View::Label(_))))
            .count();
        assert_eq!(labels, 90);
    }

    #[test]
    fn the_demo_has_only_rows_that_open_something() {
        let accounts = ids(3);
        let mut demo = sidebar(&accounts, &[], View::Inbox);
        demo.demo = true;
        let rows = demo.rows();
        assert!(!rows.contains(&Row::AllInboxes));
        assert!(!rows.contains(&Row::Mailbox(View::Primary)));
        assert!(!rows.contains(&Row::Mailbox(View::AllMail)));
        assert!(rows.contains(&Row::Mailbox(View::Done)));
    }

    #[test]
    fn the_cursor_starts_on_what_is_open() {
        let one = ids(1);
        let several = ids(2);
        assert_eq!(
            sidebar(&one, &[], View::Drafts).here(),
            Row::Mailbox(View::Drafts)
        );
        assert_eq!(
            sidebar(&several, &[], View::ALL_INBOXES).here(),
            Row::AllInboxes
        );
        assert_eq!(sidebar(&one, &[], View::Search).here(), Row::Search);
        for (accounts, mailbox) in [(&one, View::Starred), (&several, View::ALL_INBOXES)] {
            let s = sidebar(accounts, &[], mailbox);
            assert!(s.rows().contains(&s.here()));
        }
    }

    #[test]
    fn numbers_go_to_all_inboxes_then_each_account() {
        let several = ids(2);
        assert_eq!(
            sidebar(&several, &[], View::Inbox).numbered(),
            [
                Row::AllInboxes,
                Row::Account(String::new()),
                Row::Account("a1".into())
            ]
        );
        let one = ids(1);
        assert_eq!(
            sidebar(&one, &[], View::Inbox).numbered(),
            [Row::Mailbox(View::Inbox)]
        );
    }

    #[test]
    fn every_tab_has_rows_and_each_row_a_key() {
        let names: Vec<&str> = SHORTCUT_TABS.iter().map(|(name, _)| *name).collect();
        assert_eq!(
            names,
            [
                "keyboard-tab-move",
                "keyboard-tab-triage",
                "keyboard-tab-write",
                "keyboard-tab-compose",
                "keyboard-tab-window"
            ]
        );
        for (name, rows) in SHORTCUT_TABS {
            assert!(!rows.is_empty(), "{name}");
            // The window is as tall as the tallest tab: ten rows at most.
            assert!(rows.len() <= 10, "{name}");
            for (caps, action) in *rows {
                assert!(
                    pieces(caps).iter().any(|p| matches!(p, Piece::Key(_)))
                        || *caps == [RIGHT_CLICK],
                    "{action}"
                );
                for cap in *caps {
                    if let Cap::Action(id) = cap {
                        assert!(crate::shortcuts::find(id).is_some(), "{id}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_sheet_shows_the_keys_in_effect() {
        let defaults = |id: &str| {
            crate::shortcuts::keys_in(&Default::default(), crate::shortcuts::find(id).unwrap())
        };
        let key = |k: &str| Piece::Key(k.into());
        let word = |w: &str| Piece::Word(w.into());
        let cmd_k = if cfg!(target_os = "macos") {
            "⌘K"
        } else {
            "Ctrl+K"
        };
        assert_eq!(pieces_with(&[a("snooze")], defaults), [key("H")]);
        assert_eq!(pieces_with(&[a("command-palette")], defaults), [key(cmd_k)]);
        assert_eq!(
            pieces_with(&[Cap::GoTo], defaults),
            [
                key("G"),
                word("then"),
                key("I"),
                key("S"),
                key("B"),
                key("L"),
                key("T"),
                key("D"),
                key("A")
            ]
        );
        // Changed: Inbox on F1, and Undo with no key at all.
        let changed = |id: &str| match id {
            "go-inbox" => vec!["f1".to_string()],
            "undo" => Vec::new(),
            id => defaults(id),
        };
        assert_eq!(
            pieces_with(&[Cap::GoTo], changed)[..2],
            [key("F1"), key("G S")]
        );
        assert_eq!(pieces_with(&[a("undo")], changed), [word("no key")]);
    }

    #[test]
    fn steps_stop_at_the_ends() {
        assert_eq!(step(0, -1, 5), 0);
        assert_eq!(step(4, 1, 5), 4);
        assert_eq!(step(2, 1, 5), 3);
        // A cursor left past the end (rows went away) comes back in.
        assert_eq!(step(9, 0, 5), 4);
        assert_eq!(step(3, 1, 0), 0);
    }

    #[test]
    fn shift_picks_from_the_open_row_to_the_moving_end() {
        assert_eq!(extend(2, 2, 1, 6), (3, vec![2, 3]));
        assert_eq!(extend(2, 3, 1, 6), (4, vec![2, 3, 4]));
        // Back past the open row, it picks upwards instead.
        assert_eq!(extend(2, 2, -1, 6), (1, vec![1, 2]));
        assert_eq!(extend(2, 3, -1, 6), (2, vec![2]));
        assert_eq!(extend(5, 5, 1, 6), (5, vec![5]));
    }

    #[test]
    fn scheduled_is_listed_under_snoozed_only_while_something_waits() {
        let one = ids(1);
        let bar = sidebar(&one, &[], View::Inbox);
        assert!(!bar.section("mailbox").contains(&View::Scheduled));
        let waiting = Sidebar {
            scheduled: true,
            ..sidebar(&one, &[], View::Inbox)
        };
        let views = waiting.section("mailbox");
        let snoozed = views.iter().position(|v| *v == View::Snoozed).unwrap();
        assert_eq!(views[snoozed + 1], View::Scheduled);
        assert!(waiting.rows().contains(&Row::Mailbox(View::Scheduled)));
        // Every account's, under All inboxes.
        let two = ids(2);
        let every = Sidebar {
            scheduled: true,
            ..sidebar(&two, &[], View::ALL_INBOXES)
        };
        assert!(
            every
                .section("mailbox")
                .contains(&View::every(View::Scheduled))
        );
    }

    #[test]
    fn scheduled_comes_under_snoozed_in_an_order_dragged_without_it() {
        let one = ids(1);
        let mut order = std::collections::HashMap::new();
        order.insert(
            "mailbox".to_string(),
            vec![
                "sent".to_string(),
                "snoozed".to_string(),
                "starred".to_string(),
            ],
        );
        let bar = Sidebar {
            scheduled: true,
            order: &order,
            ..sidebar(&one, &[], View::Inbox)
        };
        let views = bar.section("mailbox");
        assert_eq!(
            &views[..4],
            [View::Sent, View::Snoozed, View::Scheduled, View::Starred]
        );
        // Dragged somewhere itself, it stays there.
        order.insert(
            "mailbox".to_string(),
            vec!["scheduled".to_string(), "sent".to_string()],
        );
        let bar = Sidebar {
            scheduled: true,
            order: &order,
            ..sidebar(&one, &[], View::Inbox)
        };
        assert_eq!(bar.section("mailbox")[0], View::Scheduled);
    }
}
