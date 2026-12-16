//! The command palette (⌘K) and Move to (V): one bar over the window. Typed words find a
//! command (each row shows its key, so the bar teaches them), a mailbox or label to open,
//! or the place to move the open conversation to; the last row searches mail for them.

use gpui::{HighlightStyle, StyledText};

use super::*;

/// What the bar lists.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum PaletteMode {
    /// Commands, then mailboxes and labels to open, then a search of mail.
    Commands,
    /// The places the open or picked conversations can move to, in their own account.
    Move,
}

/// What a row does when it is picked.
#[derive(Clone, PartialEq, Debug)]
pub(super) enum PaletteRun {
    /// The action of the shortcut with this id (`shortcuts::TABLE`), as its key would.
    Command(&'static str),
    /// Move to…: the bar lists the places instead.
    MoveMode,
    /// Label…: the toolbar's menu of labels.
    Labels,
    /// Opens a mailbox, a label or an account, as its sidebar row does.
    Go(SidebarRow),
    Move(MoveTarget),
    /// Move into a label made for it (the New label sheet).
    NewLabel,
    /// Searches mail for the words.
    Search(String),
}

/// A row of the bar.
#[derive(Clone, Debug)]
pub(super) struct PaletteRow {
    /// The heading of the group it starts (only the first row of a group has one).
    pub head: Option<SharedString>,
    pub icon: &'static str,
    pub label: String,
    /// How much of the label is the path to it, drawn dimmed ("Clients/" of
    /// "Clients/Acme").
    pub path: usize,
    /// The byte offsets of the label's characters the typed words matched, drawn lit.
    pub lit: Vec<usize>,
    /// Said at its right, dimmed: where it is, or why.
    pub hint: String,
    /// The key that runs it now, as shown ("E", "G I", "⇧⌘L"), or empty.
    pub key: SharedString,
    pub run: PaletteRun,
}

/// The palette's commands, in the order the bar lists them: those for the open
/// conversation (`true`) first. Each is a shortcut's id, so its name and key are the
/// ones Settings › Shortcuts has.
const COMMANDS: &[(&str, &str, bool)] = &[
    ("mark-done", "done", true),
    ("snooze", "clock", true),
    ("move-to", "folder-input", true),
    ("label", "tag", true),
    ("reply", "reply", true),
    ("reply-all", "reply-all", true),
    ("forward-message", "forward", true),
    ("toggle-star", "star", true),
    ("mark-unread", "mail", true),
    ("trash", "trash", true),
    ("report-spam", "ban", true),
    ("toggle-original", "eye", true),
    ("ai-summarize", "sparkles", true),
    ("ai-translate", "languages", true),
    ("ai-translate-to", "languages", true),
    ("open-in-window", "detach", true),
    ("print", "printer", true),
    ("find-from", "search", true),
    ("find-with", "users", true),
    ("find-subject", "file-text", true),
    ("reader-images", "image", true),
    ("compose", "draft", false),
    ("undo", "back", false),
    ("focus-search", "search", false),
    ("reload", "reload", false),
    ("toggle-sidebar", "sidebar", false),
    ("toggle-list", "list", false),
    ("toggle-theme", "moon", false),
    ("shortcuts", "zap", false),
    ("settings", "settings", false),
];

/// How many places moved to lately come first in Move to.
const RECENT_MOVES: usize = 3;

/// The space around the rows, kept above the first and under the last as the list scrolls
/// (`finder::reveal_row`): the search panel's.
const PALETTE_PAD: f32 = super::finder::FINDER_PAD;

/// How well `query` matches `text`: its characters in order, case aside, each one found
/// as early as it can be. `None` when they are not all there; else a score (higher is
/// better: runs of characters, the starts of words and an early first match count) and
/// the byte offsets of the characters matched.
pub(super) fn fuzzy(query: &str, text: &str) -> Option<(i32, Vec<usize>)> {
    let wanted: Vec<char> = query
        .chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect();
    if wanted.is_empty() {
        return Some((0, Vec::new()));
    }
    let mut lit = Vec::with_capacity(wanted.len());
    let mut score = 0;
    let mut next = 0;
    let mut previous: Option<(usize, char)> = None;
    let mut last_lit: Option<usize> = None;
    for (index, (at, ch)) in text.char_indices().enumerate() {
        if next == wanted.len() {
            break;
        }
        let starts_word = previous.is_none_or(|(_, p)| !p.is_alphanumeric());
        if ch.to_lowercase().eq(std::iter::once(wanted[next])) {
            score += 1;
            if starts_word {
                score += 8;
            }
            if last_lit == Some(index.wrapping_sub(1)) {
                score += 5;
            }
            if next == 0 {
                score -= index.min(20) as i32;
            }
            lit.push(at);
            last_lit = Some(index);
            next += 1;
        }
        previous = Some((at, ch));
    }
    (next == wanted.len()).then_some((score, lit))
}

/// `rows` that match `query`, best first (a stable sort: equal ones keep their order),
/// each with the characters it matched.
fn ranked(rows: Vec<PaletteRow>, query: &str) -> Vec<PaletteRow> {
    if query.trim().is_empty() {
        return rows;
    }
    let mut found: Vec<(i32, PaletteRow)> = rows
        .into_iter()
        .filter_map(|mut row| {
            let (score, lit) = fuzzy(query, &row.label)?;
            row.lit = lit;
            Some((score, row))
        })
        .collect();
    found.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
    found.into_iter().map(|(_, row)| row).collect()
}

/// The key that moves to the recent place at `index` at once: 1 to 3, typed first in Move
/// to. None when a place's name has that digit ("2026"): typed, it starts finding the
/// place instead.
fn quick_key(index: usize, places: &[PaletteRow]) -> SharedString {
    let key = (index + 1).to_string();
    if places.iter().any(|place| place.label.contains(&key)) {
        SharedString::default()
    } else {
        key.into()
    }
}

/// Puts `head` on the first of `rows`, and none on the others.
fn headed(mut rows: Vec<PaletteRow>, head: SharedString) -> Vec<PaletteRow> {
    for (index, row) in rows.iter_mut().enumerate() {
        row.head = (index == 0).then(|| head.clone());
    }
    rows
}

/// The icon a mailbox has in the sidebar.
fn view_icon(view: View) -> &'static str {
    match view.base() {
        View::Primary => "users",
        View::Updates | View::Reminders => "bell",
        View::Promotions => "tag",
        View::Social => "news",
        View::Starred => "star",
        View::Important => "pulse",
        View::Snoozed => "clock",
        View::Scheduled => "clock-arrow-up",
        View::Drafts => "draft",
        View::Sent => "send",
        View::Done => "done",
        View::AllMail => "archive",
        View::Spam => "ban",
        View::Trash => "trash",
        View::Label(_) => "tag",
        _ => "inbox",
    }
}

impl Nimbra {
    /// ⌘K: the bar with its commands, or (V) with the places to move to. Again, or Esc,
    /// closes it.
    pub(super) fn open_palette(&mut self, mode: PaletteMode, cx: &mut Context<Self>) {
        if self.compose.is_some()
            || self.modal_open()
            || matches!(self.status, Status::SignedOut | Status::SigningIn)
        {
            return;
        }
        // Move to is for conversations: none open, nothing to move.
        if mode == PaletteMode::Move && (self.targets().is_empty() || self.in_scheduled()) {
            return;
        }
        if self.finder_open {
            self.close_finder(cx);
        }
        self.menu = None;
        self.leave_sidebar(cx);
        self.palette = true;
        self.palette_for = Some(self.meant_for(&self.targets()));
        self.set_palette_mode(mode, cx);
        self.pending_focus = Some(self.palette_input.read(cx).focus_handle(cx));
        cx.notify();
    }

    pub(super) fn close_palette(&mut self, cx: &mut Context<Self>) {
        if self.palette {
            self.palette = false;
            self.pending_focus = Some(self.focus.clone());
            cx.notify();
        }
    }

    /// Lists another kind of row, from an empty field.
    fn set_palette_mode(&mut self, mode: PaletteMode, cx: &mut Context<Self>) {
        self.palette_mode = mode;
        // How many are moving, now that the footer is the search panel's.
        let placeholder = match (mode, self.targets().len()) {
            (PaletteMode::Commands, _) => t!("palette-placeholder"),
            (PaletteMode::Move, n) => t!("palette-move-placeholder", n = n),
        };
        self.palette_input.update(cx, |input, cx| {
            input.set(String::new(), 0, cx);
            input.set_placeholder(&placeholder, cx);
        });
        self.palette_changed(cx);
    }

    /// The words changed: the rows are found again, and the first is lit.
    pub(super) fn palette_changed(&mut self, cx: &mut Context<Self>) {
        let query = self.palette_input.read(cx).text();
        // 1 to 3 typed first in Move to: the place moved to lately with that key.
        if self.palette_mode == PaletteMode::Move
            && let Some(index) = self
                .palette_rows
                .iter()
                .position(|row| !row.key.is_empty() && row.key.as_ref() == query)
        {
            self.palette_sel = index;
            self.run_palette(cx);
            return;
        }
        self.palette_rows = match self.palette_mode {
            PaletteMode::Commands => self.command_rows(&query),
            PaletteMode::Move => self.move_rows(&query),
        };
        self.palette_sel = 0;
        super::finder::reveal_row(&self.palette_scroll, 0, PALETTE_PAD);
        cx.notify();
    }

    /// Backspace in an empty field: from Move to, back to the commands.
    pub(super) fn palette_back(&mut self, cx: &mut Context<Self>) {
        if self.palette_mode == PaletteMode::Move {
            self.set_palette_mode(PaletteMode::Commands, cx);
        }
    }

    pub(super) fn palette_step(&mut self, delta: isize, cx: &mut Context<Self>) {
        let rows = self.palette_rows.len();
        if rows == 0 {
            return;
        }
        self.palette_sel = (self.palette_sel as isize + delta).rem_euclid(rows as isize) as usize;
        super::finder::reveal_row(&self.palette_scroll, self.palette_sel, PALETTE_PAD);
        cx.notify();
    }

    /// The commands, mailboxes and labels `query` finds, and a search of mail for it.
    fn command_rows(&self, query: &str) -> Vec<PaletteRow> {
        let open = !self.targets().is_empty() && !self.in_scheduled();
        let folders = self.targets_in_folders();
        let ai_on = crate::ai::settings::load().ready();
        let row = |icon: &'static str, label: String, key: SharedString, run| PaletteRow {
            head: None,
            icon,
            label,
            path: 0,
            lit: Vec::new(),
            hint: String::new(),
            key,
            run,
        };
        let (this, app): (Vec<_>, Vec<_>) = COMMANDS
            .iter()
            .filter(|(_, _, conversation)| open || !conversation)
            // Where the mail is in folders, a label would only move it, as Move to does.
            .filter(|(id, _, _)| !(folders && *id == "label"))
            // Only with someone or a subject to go by.
            .filter(|(id, _, _)| {
                let related = match *id {
                    "find-from" => super::finder::Related::From,
                    "find-with" => super::finder::Related::With,
                    "find-subject" => super::finder::Related::Subject,
                    _ => return true,
                };
                self.related_query_at(self.selected, related).is_some()
            })
            // Writing help only while it's on: off, none of it shows.
            .filter(|(id, _, _)| !id.starts_with("ai-") || ai_on)
            // Images in the reader: only where the reader is what is shown.
            .filter(|(id, _, _)| *id != "reader-images" || !self.original_on())
            .filter_map(|&(id, icon, conversation)| {
                let (name, run) = match id {
                    "move-to" => (t!("palette-move-to"), PaletteRun::MoveMode),
                    "label" => (t!("palette-label"), PaletteRun::Labels),
                    "snooze" => (t!("palette-snooze"), PaletteRun::Command(id)),
                    // Says what it will do, by the setting it changes.
                    "reader-images" if self.settings.reader_images => {
                        (t!("palette-hide-images"), PaletteRun::Command(id))
                    }
                    "reader-images" => (t!("palette-show-images"), PaletteRun::Command(id)),
                    _ => (crate::shortcuts::find(id)?.name(), PaletteRun::Command(id)),
                };
                let key = if id == "label" {
                    SharedString::default()
                } else {
                    crate::shortcuts::label(id)
                };
                Some((conversation, row(icon, name.to_string(), key, run)))
            })
            .partition(|(conversation, _)| *conversation);
        let strip = |rows: Vec<(bool, PaletteRow)>| rows.into_iter().map(|(_, r)| r).collect();
        let mut go = Vec::new();
        for sidebar_row in self.sidebar_now().rows() {
            let (icon, label, hint) = match &sidebar_row {
                SidebarRow::AllInboxes => (
                    "inbox",
                    t!("palette-all-inboxes").to_string(),
                    String::new(),
                ),
                SidebarRow::Account(id) => (
                    "users",
                    self.account_address(id),
                    t!("palette-account").to_string(),
                ),
                SidebarRow::Mailbox(view) => {
                    let title = self.title(*view).to_string();
                    let hint = match view.base() {
                        View::Label(_) if !self.mailbox.is_every() => {
                            self.account_address(&self.account_id)
                        }
                        _ => String::new(),
                    };
                    let icon = match view.base() {
                        View::Label(_) if self.shows_folders() && !self.proton_tag(*view) => {
                            "folder"
                        }
                        _ => view_icon(*view),
                    };
                    (icon, title, hint)
                }
                SidebarRow::Search | SidebarRow::Settings => continue,
            };
            let mut go_row = row(
                icon,
                label,
                SharedString::default(),
                PaletteRun::Go(sidebar_row),
            );
            // A label's whole name has the labels it is in: those are its path.
            if let PaletteRun::Go(SidebarRow::Mailbox(View::Label(_))) = go_row.run {
                go_row.path = go_row.label.rfind('/').map_or(0, |at| at + 1);
            }
            go_row.hint = hint;
            go.push(go_row);
        }
        let words = query.trim();
        let mut rows = Vec::new();
        if words.is_empty() {
            rows.extend(headed(strip(this), t!("palette-head-conversation")));
            rows.extend(headed(strip(app), t!("palette-head-commands")));
            rows.extend(headed(go, t!("palette-head-go-to")));
        } else {
            let mut commands: Vec<PaletteRow> = strip(this);
            commands.extend(strip(app));
            rows.extend(headed(ranked(commands, words), t!("palette-head-commands")));
            rows.extend(headed(ranked(go, words), t!("palette-head-go-to")));
            let search = row(
                "search",
                t!("palette-search-mail", words = words).to_string(),
                SharedString::default(),
                PaletteRun::Search(words.to_string()),
            );
            rows.extend(headed(vec![search], t!("palette-head-mail")));
        }
        rows
    }

    /// The places the open or picked conversations can move to: those moved to lately
    /// first, then their account's labels (or folders), the inbox and Spam where they
    /// are not already, and a new one. Only ever their own account's: a move between two
    /// accounts would be a copy on one server and a delete on another.
    fn move_rows(&self, query: &str) -> Vec<PaletteRow> {
        let account = self.targets_account();
        let labels: &[mail::Label] = account.as_deref().map_or(&[], |a| self.labels_of(a));
        let here = account.as_deref().and_then(|a| self.open_label(a));
        let address = account
            .as_deref()
            .map(|a| self.account_address(a))
            .unwrap_or_default();
        let place = |target: MoveTarget| -> Option<PaletteRow> {
            let (icon, label) = match &target {
                MoveTarget::Inbox => ("inbox", t!("palette-inbox").to_string()),
                MoveTarget::Spam => ("ban", t!("palette-spam").to_string()),
                MoveTarget::Label(id) => {
                    let label = labels.iter().find(|l| &l.id == id)?;
                    let shown = account
                        .as_deref()
                        .map_or(label.name.as_str(), |a| self.label_shown(a, &label.name));
                    ("folder", shown.to_string())
                }
            };
            let path = match &target {
                MoveTarget::Label(_) => label.rfind('/').map_or(0, |at| at + 1),
                _ => 0,
            };
            Some(PaletteRow {
                head: None,
                icon,
                label,
                path,
                lit: Vec::new(),
                hint: String::new(),
                key: SharedString::default(),
                run: PaletteRun::Move(target),
            })
        };
        let everywhere: Vec<MoveTarget> = self
            .move_choices(labels)
            .into_iter()
            .filter(|target| !matches!(target, MoveTarget::Label(id) if Some(id.as_str()) == here))
            .collect();
        let words = query.trim();
        let mut rows = Vec::new();
        if words.is_empty() {
            let all: Vec<PaletteRow> = everywhere.iter().cloned().filter_map(place).collect();
            let recent: Vec<PaletteRow> = self
                .recent_moves
                .iter()
                .filter_map(|(a, id)| {
                    let target = MoveTarget::Label(id.clone());
                    (Some(a) == account.as_ref() && everywhere.contains(&target))
                        .then(|| place(target))
                        .flatten()
                })
                .take(RECENT_MOVES)
                .enumerate()
                .map(|(index, mut row)| {
                    row.key = quick_key(index, &all);
                    row
                })
                .collect();
            rows.extend(headed(recent, t!("palette-head-recent")));
            let head = if address.is_empty() {
                t!("palette-head-move-to")
            } else {
                t!("palette-head-everywhere")
            };
            let mut all = headed(all, head);
            if let Some(first) = all.first_mut()
                && !address.is_empty()
            {
                first.hint = address.clone();
            }
            rows.extend(all);
        } else {
            let all: Vec<PaletteRow> = everywhere.iter().cloned().filter_map(place).collect();
            rows.extend(headed(ranked(all, words), t!("palette-head-move-to")));
        }
        if let Some(account) = account.filter(|_| !self.is_demo()) {
            let folders = self.has_folders(&account);
            rows.push(PaletteRow {
                head: None,
                icon: if folders { "folder" } else { "tag" },
                label: if folders {
                    t!("palette-new-folder").to_string()
                } else {
                    t!("palette-new-label").to_string()
                },
                path: 0,
                lit: Vec::new(),
                hint: String::new(),
                key: SharedString::default(),
                run: PaletteRun::NewLabel,
            });
        }
        rows
    }

    /// An account's address, as the sidebar shows it.
    fn account_address(&self, id: &str) -> String {
        self.email_of(id).unwrap_or_else(|| id.to_string())
    }

    /// Runs the lit row.
    pub(super) fn run_palette(&mut self, cx: &mut Context<Self>) {
        let Some(row) = self.palette_rows.get(self.palette_sel).cloned() else {
            return;
        };
        if row.run == PaletteRun::MoveMode {
            if !self.targets().is_empty() {
                self.set_palette_mode(PaletteMode::Move, cx);
            }
            return;
        }
        self.close_palette(cx);
        // Whatever the bar was opened for may have moved or gone while it was open.
        let meant = self.palette_for.take();
        let for_threads = matches!(
            row.run,
            PaletteRun::Move(_) | PaletteRun::NewLabel | PaletteRun::Labels
        );
        if for_threads && meant.is_some() && !self.still_meant(&meant, cx) {
            return;
        }
        match row.run {
            PaletteRun::Command(id) => {
                let Some(shortcut) = crate::shortcuts::find(id) else {
                    return;
                };
                let action = (shortcut.action)();
                // Once the keyboard is back on the mail: the action goes where its key would.
                self.palette_after = Some(Box::new(move |_, window, cx| {
                    window.dispatch_action(action, cx)
                }));
            }
            PaletteRun::Labels => {
                self.palette_after = Some(Box::new(|this, window, cx| {
                    this.toggle_menu(Menu::Labels, window, cx)
                }));
            }
            PaletteRun::Go(sidebar_row) => self.go_to_row(sidebar_row, cx),
            PaletteRun::Move(target) => {
                if let (MoveTarget::Label(id), Some(account)) = (&target, self.targets_account()) {
                    self.recent_moves
                        .retain(|(a, l)| !(a == &account && l == id));
                    self.recent_moves.insert(0, (account, id.clone()));
                    self.recent_moves.truncate(12);
                }
                self.move_selected(target, cx)
            }
            PaletteRun::NewLabel => self.open_new_label(true, cx),
            PaletteRun::Search(words) => {
                self.focus_search(cx);
                self.search_for(&words, None, cx);
            }
            PaletteRun::MoveMode => {}
        }
        cx.notify();
    }

    pub(super) fn palette(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let lit_color = t.violet;
        let path_color = t.text3;
        let rows = self
            .palette_rows
            .iter()
            .enumerate()
            .map(|(i, row)| {
                let active = i == self.palette_sel;
                let hover = t.hover;
                let lit = row
                    .lit
                    .iter()
                    .map(|&at| {
                        let end = at + row.label[at..].chars().next().map_or(1, char::len_utf8);
                        let style = HighlightStyle {
                            color: Some(lit_color),
                            ..Default::default()
                        };
                        (at..end, style)
                    })
                    .collect();
                let highlights = split_path(row.path, lit, path_color);
                let label = StyledText::new(row.label.clone()).with_highlights(highlights);
                let head = row.head.as_ref().map(|h| {
                    div()
                        .pl(dp(12.))
                        // The first heading sits on the list's own space; the others keep
                        // a gap from the row above.
                        .pt(dp(if i == 0 { 4. } else { 10. }))
                        .pb(dp(4.))
                        .child(overline(crate::i18n::upper(h), t.text3))
                });
                let line = div()
                    .id(("palette-row", i))
                    .flex()
                    .items_center()
                    .gap(dp(10.))
                    .px(dp(12.))
                    .h(dp(36.))
                    .rounded(dp(10.))
                    .cursor_pointer()
                    .when(active, |d| d.bg(t.selected))
                    .when(!active, |d| d.hover(move |s| s.bg(hover)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.palette_sel = i;
                        this.run_palette(cx)
                    }))
                    .child(icon(row.icon, 16., if active { t.text } else { t.text2 }))
                    .child(
                        div()
                            .flex_none()
                            .max_w(dp(380.))
                            .truncate()
                            .when(active, |d| d.font_weight(FontWeight::MEDIUM))
                            .child(label),
                    )
                    .child(div().flex_1())
                    .when(!row.hint.is_empty(), |d| {
                        d.child(
                            div()
                                .flex_none()
                                .max_w(dp(200.))
                                .truncate()
                                .child(meta(row.hint.clone(), t.text3)),
                        )
                    })
                    .when(!row.key.is_empty(), |d| {
                        d.child(
                            div()
                                .flex()
                                .flex_none()
                                .gap(dp(3.))
                                .children(row.key.split(' ').map(|k| kbd(t, k))),
                        )
                    });
                div().flex().flex_col().children(head).child(line)
            })
            .collect::<Vec<_>>();
        let empty = self.palette_rows.is_empty();
        let hint = |keys: &[&str], label: &str| super::finder::panel_hint(t, keys, label);
        let moving = self.palette_mode == PaletteMode::Move;
        let enter = match self.palette_rows.get(self.palette_sel).map(|r| &r.run) {
            Some(PaletteRun::Move(_)) => t!("palette-enter-move"),
            Some(PaletteRun::Go(_)) => t!("palette-enter-open"),
            Some(PaletteRun::Search(_)) => t!("palette-enter-search"),
            _ => t!("palette-enter-run"),
        };

        div()
            .id("scrim")
            .absolute()
            .inset_0()
            .flex()
            .items_start()
            .justify_center()
            .pt(dp(super::finder::PANEL_TOP))
            .bg(t.scrim)
            .occlude()
            .on_click(cx.listener(|this, _, _, cx| this.close_palette(cx)))
            .child(
                super::finder::panel(t)
                    .id("palette")
                    .on_click(|_, _, cx| cx.stop_propagation())
                    // The field as the search panel's: its size, space and icon.
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(dp(12.))
                            .pl(dp(20.))
                            .pr(dp(16.))
                            .py(dp(16.))
                            .border_b_1()
                            .border_color(t.border)
                            .child(icon(
                                if moving { "folder-input" } else { "search" },
                                18.,
                                t.text3,
                            ))
                            .when(moving, |d| {
                                d.child(
                                    div()
                                        .flex_none()
                                        .px(dp(8.))
                                        .py(dp(3.))
                                        .rounded(dp(6.))
                                        .bg(Hsla {
                                            a: 0.16,
                                            ..t.violet
                                        })
                                        .text_color(t.violet)
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(t!("palette-move-to-badge")),
                                )
                            })
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(dp(0.))
                                    .text_size(dp(17.))
                                    .child(self.palette_input.clone()),
                            ),
                    )
                    .child(
                        div()
                            .id("palette-rows")
                            .flex()
                            .flex_col()
                            .max_h(dp(420.))
                            .overflow_y_scroll()
                            .track_scroll(&self.palette_scroll)
                            .p(dp(PALETTE_PAD))
                            .when(empty, |d| {
                                d.child(div().px(dp(10.)).py(dp(12.)).text_color(t.text3).child(
                                    if moving && self.palette_input.read(cx).text().is_empty() {
                                        t!("palette-nowhere")
                                    } else {
                                        t!("palette-no-matches")
                                    },
                                ))
                            })
                            .children(rows),
                    )
                    .child(
                        super::finder::panel_footer(t)
                            .child(hint(&["↑", "↓"], &t!("palette-hint-navigate")))
                            .child(hint(&["↵"], &enter))
                            .when(moving, |d| {
                                d.child(hint(&["⌫"], &t!("palette-hint-commands")))
                            })
                            .child(hint(&["esc"], &t!("palette-hint-close")))
                            .child(div().flex_1())
                            .child(super::finder::panel_brand(t)),
                    ),
            )
    }
}

/// The lit characters' highlights with the dimmed path (`0..path`) around them, in order,
/// as GPUI wants its highlights: sorted and not overlapping.
fn split_path(
    path: usize,
    mut lit: Vec<(std::ops::Range<usize>, HighlightStyle)>,
    dim: Hsla,
) -> Vec<(std::ops::Range<usize>, HighlightStyle)> {
    lit.sort_by_key(|(range, _)| range.start);
    let dimmed = HighlightStyle {
        color: Some(dim),
        ..Default::default()
    };
    let mut out = Vec::new();
    let mut at = 0;
    for (range, style) in lit {
        if at < path && at < range.start {
            out.push((at..range.start.min(path), dimmed));
        }
        at = range.end;
        out.push((range, style));
    }
    if at < path {
        out.push((at..path, dimmed));
    }
    out
}

#[cfg(test)]
#[path = "palette_tests.rs"]
mod window_tests;

#[cfg(test)]
mod tests {
    use super::{PaletteRow, PaletteRun, fuzzy, quick_key, split_path};

    fn place(name: &str) -> PaletteRow {
        PaletteRow {
            head: None,
            icon: "folder",
            label: name.to_string(),
            path: 0,
            lit: Vec::new(),
            hint: String::new(),
            key: Default::default(),
            run: PaletteRun::MoveMode,
        }
    }

    #[test]
    fn a_recent_place_is_one_key_away_unless_a_name_has_that_digit() {
        let plain = [place("Inbox"), place("Clients/Acme"), place("Travel")];
        let keys: Vec<_> = (0..3).map(|i| quick_key(i, &plain)).collect();
        assert_eq!(keys, ["1", "2", "3"]);
        // Typing "2026" finds the folder: 2 is not a jump there, 1 and 3 still are.
        let years = [place("Inbox"), place("2026"), place("Travel")];
        let keys: Vec<_> = (0..3).map(|i| quick_key(i, &years)).collect();
        assert_eq!(keys, ["1", "", "3"]);
    }

    #[test]
    fn the_typed_letters_are_found_in_order_whatever_their_case() {
        let (_, lit) = fuzzy("mov", "Move to inbox").unwrap();
        assert_eq!(lit, vec![0, 1, 2]);
        assert!(fuzzy("acm", "Clients/Acme").is_some());
        assert!(fuzzy("xyz", "Move to inbox").is_none());
        assert!(fuzzy("vom", "Move").is_none());
    }

    #[test]
    fn a_match_at_the_start_of_words_ranks_above_one_inside_them() {
        let start = fuzzy("mt", "Move to").unwrap().0;
        let inside = fuzzy("mt", "Formatting").unwrap().0;
        assert!(start > inside);
        let early = fuzzy("in", "Inbox").unwrap().0;
        let late = fuzzy("in", "Move to inbox").unwrap().0;
        assert!(early > late);
    }

    #[test]
    fn spaces_typed_are_not_looked_for() {
        assert!(fuzzy("move to", "Move to trash").is_some());
        assert_eq!(fuzzy("  ", "Anything"), Some((0, Vec::new())));
    }

    #[test]
    fn a_dimmed_path_is_cut_around_the_lit_letters() {
        let lit = gpui::HighlightStyle {
            color: Some(gpui::red()),
            ..Default::default()
        };
        let dim = gpui::blue();
        // "Clients/Acme": the path is 8 bytes, "l" (1) and "A" (8) are lit.
        let out = split_path(8, vec![(1..2, lit), (8..9, lit)], dim);
        let ranges: Vec<_> = out.iter().map(|(r, _)| r.clone()).collect();
        assert_eq!(ranges, vec![0..1, 1..2, 2..8, 8..9]);
    }
}
