//! Labels: putting them on threads and taking them off, moving a thread to one, and the
//! sheet that creates, renames and deletes them.

use super::*;
use crate::outbox;

/// What the label sheet does with the name typed in it.
#[derive(Clone, PartialEq)]
pub(super) enum LabelSheet {
    /// Create a label; `apply` also puts it on the open thread.
    New { apply: bool },
    /// Edit the label with this id: its name, and the label it is inside.
    Edit(String),
    /// Edit the label of this name in every account that has one (All inboxes).
    EditEvery(String),
}

/// Where a label made from All inboxes' sidebar goes.
#[derive(Clone, PartialEq)]
pub(super) enum LabelAccounts {
    /// Every account (one that has a label by that name already keeps it).
    Every,
    /// This account alone.
    One(String),
}

impl LabelSheet {
    fn edits(&self) -> bool {
        matches!(self, Self::Edit(_) | Self::EditEvery(_))
    }
}

/// Where Move to sends the open thread.
#[derive(Clone, PartialEq, Debug)]
pub(super) enum MoveTarget {
    Inbox,
    Label(String),
    Spam,
}

impl Nimbra {
    /// Changes the label list, keeping the open label mailbox pointing at the same label.
    fn change_labels(
        &mut self,
        change: impl FnOnce(&mut Vec<mail::Label>),
        cx: &mut Context<Self>,
    ) {
        let checking = self.fetching();
        let open = match self.mailbox {
            View::Label(index) => self.labels.get(index).map(|l| l.id.clone()),
            _ => None,
        };
        change(&mut self.labels);
        nimbra_core::listing::sort_labels(&mut self.labels);
        // A list being fetched now may be from before this change (`refresh_labels`).
        self.labels_asked = None;
        // Label mailboxes in memory are kept by position, which may have moved.
        self.cache.retain(|view, _| !matches!(view, View::Label(_)));
        if let Some(id) = open {
            match self.labels.iter().position(|l| l.id == id) {
                Some(index) => self.mailbox = View::Label(index),
                None => self.mailbox = View::Inbox,
            }
        }
        self.next_pages
            .retain(|view, _| !matches!(view, View::Label(_)));
        self.paged.retain(|view| !matches!(view, View::Label(_)));
        // So is a check, by the label's old position: ask again.
        self.checks.forget();
        // All inboxes lists every account's labels by name: this one's changed with them.
        self.merge_every_labels();
        if checking {
            self.refresh(cx);
        }
    }

    /// Whether a listing of the open mailbox should bring the account's labels with it:
    /// none are known yet. For a JMAP account, not once a listing (or `refresh_labels`) has
    /// asked this session, as one with no folders of its own is listed with none: asked
    /// every time, each check would ask again. `refresh_labels` still picks up new ones.
    pub(super) fn needs_listing_labels(&self) -> bool {
        listing_wants_labels(
            self.labels.is_empty(),
            self.kind_of(&self.account_id),
            self.labels_asked
                .is_some_and(|(_, generation)| generation == self.account_gen),
        )
    }

    /// The labels a listing brought (`needs_listing_labels`). For a JMAP account, marked as
    /// asked this session, so the next check does not ask again for a list that may be
    /// empty, and `refresh_labels` waits its few minutes.
    pub(super) fn take_listing_labels(&mut self, labels: Vec<mail::Label>) {
        self.labels = labels;
        self.labels_listed = true;
        if self.kind_of(&self.account_id) == Some(AccountKind::Jmap) {
            self.labels_asked = Some((std::time::Instant::now(), self.account_gen));
        }
    }

    /// Asks Gmail for the account's labels again, unless it was asked a few minutes ago
    /// (`now` asks whatever). The list is kept over a relaunch, so without this a label
    /// made or renamed in Gmail itself, or on another device, never showed up here.
    pub(super) fn refresh_labels(&mut self, now: bool, cx: &mut Context<Self>) {
        const EVERY: Duration = Duration::from_secs(300);
        // The addresses Gmail sends from change in Gmail too: asked for along with labels.
        self.refresh_send_as(cx);
        let Some(client) = self.connection.clone() else {
            return;
        };
        let generation = self.account_gen;
        if !now
            && self
                .labels_asked
                .is_some_and(|(at, asked_of)| asked_of == generation && at.elapsed() < EVERY)
        {
            return;
        }
        let asked = (std::time::Instant::now(), generation);
        self.labels_asked = Some(asked);
        cx.spawn(async move |this, cx| {
            let listed = cx
                .background_executor()
                .spawn(async move { client.labels() })
                .await;
            this.update(cx, |this, cx| {
                // Asked again next time, unless something newer has asked since (a later
                // refresh, or a listing that brought the labels, `take_listing_labels`):
                // its mark stands.
                let forget = |this: &mut Self| {
                    if this.labels_asked == Some(asked) {
                        this.labels_asked = None;
                    }
                };
                // Labels are a nicety: one that fails is asked again next time.
                let Ok(listed) = listed else {
                    forget(this);
                    return;
                };
                // Another account by now, or a label made, renamed or deleted here since
                // (or being so now), which this list may be from before: ask again.
                if this.account_gen != generation
                    || this.labels_asked != Some(asked)
                    || this.writes.any()
                {
                    forget(this);
                    return;
                }
                this.labels_listed = true;
                // Kept in an order from before (`label_order`): put in order.
                if same_labels(&this.labels, &listed)
                    && this.labels.is_sorted_by_key(|l| label_order(&l.name))
                {
                    return;
                }
                this.change_labels(|labels| *labels = listed, cx);
                this.labels_asked = Some(asked);
                // Counts are asked for the labels listed: ask for the new ones'.
                this.counted = None;
                this.persist(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Asks Gmail for each Gmail account's verified "Send mail as" addresses, and each JMAP
    /// account's server for its identities, at most every five minutes an account (at once
    /// the first time, at launch), and puts them in place of the aliases it gave before
    /// (`AccountRef::set_listed_aliases`; typed ones stay).
    /// Settings are saved only when they changed. An account not connected yet is asked
    /// once it is. One request an account, in the background.
    pub(super) fn refresh_send_as(&mut self, cx: &mut Context<Self>) {
        const EVERY: Duration = Duration::from_secs(300);
        if self.is_demo() {
            return;
        }
        let due: Vec<(String, Arc<mail::Client>, AliasSource)> = self
            .settings
            .on_accounts()
            // Gmail's own API and JMAP's identities: IMAP and Microsoft list none.
            .filter_map(|a| match a.kind() {
                AccountKind::Gmail => Some((a, AliasSource::Gmail)),
                AccountKind::Jmap => Some((a, AliasSource::Jmap)),
                AccountKind::Proton => Some((a, AliasSource::Proton)),
                AccountKind::Imap | AccountKind::Microsoft => None,
            })
            .filter(|(a, _)| {
                self.send_as_asked
                    .get(&a.id)
                    .is_none_or(|at| at.elapsed() >= EVERY)
            })
            .filter_map(|(a, source)| Some((a.id.clone(), self.client_for(Some(&a.id))?, source)))
            .collect();
        for (account, client, source) in due {
            self.send_as_asked
                .insert(account.clone(), std::time::Instant::now());
            cx.spawn(async move |this, cx| {
                let listed = cx
                    .background_executor()
                    .spawn(async move {
                        if source == AliasSource::Jmap {
                            nimbra_core::quota::background(|| client.send_as())
                        } else {
                            client.send_as()
                        }
                    })
                    .await;
                // A nicety, like labels: one that fails is asked again next time.
                let Ok(listed) = listed else {
                    return;
                };
                this.update(cx, |this, cx| {
                    let changed = this
                        .settings
                        .accounts
                        .iter_mut()
                        .find(|a| a.id == account)
                        .is_some_and(|a| a.set_listed_aliases(&listed, source));
                    if changed {
                        this.save_settings(cx);
                        cx.notify();
                    }
                })
                .ok();
            })
            .detach();
        }
    }

    /// Renames a label from `old` to `name` (a new name, a new place, or both) in each of
    /// `labels` (account, label id): one account's, or every account's by that name. The
    /// engine moves the labels inside it along, on every kind of account; each account's
    /// labels are listed again after, as those inside are renamed (and an IMAP folder's id
    /// is its name). Folds in the sidebar go with them. Dropped there (`dropped`), Undo is
    /// offered once it is done.
    pub(super) fn edit_label(
        &mut self,
        labels: Vec<(String, String)>,
        old: String,
        name: String,
        color: Option<Option<String>>,
        dropped: bool,
        cx: &mut Context<Self>,
    ) {
        let asked: Vec<(String, String, Arc<mail::Client>)> = labels
            .into_iter()
            .filter_map(|(account, id)| {
                let client = self.client_for(Some(&account))?;
                Some((account, id, client))
            })
            .collect();
        if asked.is_empty() {
            return;
        }
        let working = self.writes.begin();
        let to = name.clone();
        let wanted = color.clone();
        cx.spawn(async move |this, cx| {
            let results = cx
                .background_executor()
                .spawn(async move {
                    let _working = working;
                    asked
                        .into_iter()
                        .map(|(account, id, client)| {
                            // Renamed, then given its colour where the server keeps it (a
                            // Gmail label keeps its id), then listed again with both.
                            let listed = client
                                .rename_label(&id, &to)
                                .and_then(|()| match &wanted {
                                    Some(color) if client.keeps_label_colors() => {
                                        client.set_label_color(&id, color.as_deref())
                                    }
                                    _ => Ok(()),
                                })
                                .and_then(|()| client.labels());
                            let keeps = client.keeps_label_colors();
                            (account, listed, keeps)
                        })
                        .collect::<Vec<_>>()
                })
                .await;
            this.update(cx, |this, cx| {
                let mut error = None;
                let mut renamed = Vec::new();
                for (account, listed, keeps) in results {
                    match listed {
                        Ok(listed) => {
                            // Kept on this device: the renamed label's colour, under its
                            // id now (an IMAP folder's is its name).
                            let here = color.as_ref().filter(|_| !keeps).and_then(|color| {
                                let id = listed.iter().find(|l| l.name == name)?.id.clone();
                                Some((id, color.clone()))
                            });
                            this.put_listed_labels(&account, listed, &old, &name, cx);
                            if let Some((id, color)) = here {
                                this.settings
                                    .set_label_color(&account, &id, color.as_deref());
                            }
                            renamed.push(account);
                        }
                        Err(e) => error = error.or(Some(e)),
                    }
                }
                if !renamed.is_empty() {
                    this.move_folds(&renamed, &old, &name);
                    this.merge_every_labels();
                    this.counted = None;
                    this.save_settings(cx);
                    this.persist(cx);
                    if dropped {
                        this.offer_undo(t!("labels-moved", name = moved_name(&name)), cx);
                        this.undo_nested = Some(drag_labels::Nested {
                            accounts: renamed,
                            now: name,
                            was: old,
                        });
                    }
                }
                if let Some(error) = error {
                    this.fail(error, cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Puts an account's labels, as listed after a rename of `old` to `new`, in place of
    /// those kept for it: the shown account's (keeping its open label open, under its new
    /// name), or another's, in its list here and in its store.
    fn put_listed_labels(
        &mut self,
        account: &str,
        listed: Vec<mail::Label>,
        old: &str,
        new: &str,
        cx: &mut Context<Self>,
    ) {
        self.move_label_colors(account, &listed, old, new);
        self.move_label_order(account, &listed, old, new);
        if account != self.account_id {
            let kept = listed.clone();
            self.change_kept_labels(account, move |labels| *labels = kept);
            self.account_labels.insert(account.to_string(), listed);
            self.labels_whole.insert(account.to_string());
            return;
        }
        let open = match self.mailbox {
            View::Label(index) if !self.mailbox.is_every() => self
                .labels
                .get(index)
                .and_then(|l| renamed_path(&l.name, old, new)),
            _ => None,
        };
        self.change_labels(|labels| *labels = listed, cx);
        self.labels_listed = true;
        if let Some(name) = open
            && let Some(index) = self.labels.iter().position(|l| l.name == name)
            && self.mailbox != View::Label(index)
        {
            self.select_mailbox(View::Label(index), cx);
        }
    }

    /// The colours kept on this device for `account`'s labels follow a rename of `old` to
    /// `new` to the ids they are `listed` under now: an IMAP folder's id is its name, so it
    /// and every folder inside it has a new one.
    fn move_label_colors(&mut self, account: &str, listed: &[mail::Label], old: &str, new: &str) {
        let moved: Vec<(String, String, String)> = self
            .labels_of(account)
            .iter()
            .filter_map(|label| {
                let color = self.settings.label_color(account, &label.id)?;
                let name = renamed_path(&label.name, old, new)?;
                let to = listed.iter().find(|l| l.name == name)?;
                (to.id != label.id).then(|| (label.id.clone(), to.id.clone(), color.to_string()))
            })
            .collect();
        // Every old id off first: a new id may be one an old one had.
        for (from, _, _) in &moved {
            self.settings.set_label_color(account, from, None);
        }
        for (_, to, color) in &moved {
            self.settings.set_label_color(account, to, Some(color));
        }
    }

    /// The order `account`'s labels were dragged into keeps the places of `old` and the
    /// labels inside it, under the ids they are `listed` by now (an IMAP folder's is its
    /// name), as does All inboxes', by name.
    fn move_label_order(&mut self, account: &str, listed: &[mail::Label], old: &str, new: &str) {
        let moved: HashMap<String, String> = self
            .labels_of(account)
            .iter()
            .filter_map(|label| {
                let name = renamed_path(&label.name, old, new)?;
                let to = listed.iter().find(|l| l.name == name)?;
                Some((label.id.clone(), to.id.clone()))
            })
            .collect();
        let orders = &mut self.settings.sidebar_order;
        for id in orders
            .get_mut(&format!("labels:{account}"))
            .into_iter()
            .flatten()
        {
            if let Some(to) = moved.get(id) {
                *id = to.clone();
            }
        }
        let (old, new) = (old.to_lowercase(), new.to_lowercase());
        for name in orders.get_mut("labels:every").into_iter().flatten() {
            if let Some(to) = renamed_path(name, &old, &new) {
                *name = to;
            }
        }
    }

    /// The sidebar's folds of `old` and the labels inside it go to their new names, in
    /// each of `accounts`' trees and in All inboxes'.
    fn move_folds(&mut self, accounts: &[String], old: &str, new: &str) {
        let scopes: Vec<String> = accounts
            .iter()
            .map(|account| format!("fold:labels:{account}:"))
            .chain(std::iter::once("fold:labels:every:".to_string()))
            .collect();
        for key in &mut self.settings.collapsed {
            for scope in &scopes {
                if let Some(name) = key.strip_prefix(scope.as_str())
                    && let Some(moved) = renamed_path(name, old, new)
                {
                    *key = format!("{scope}{moved}");
                    break;
                }
            }
        }
    }

    /// Deletes the account shown's label `id`.
    pub(super) fn delete_label(&mut self, id: String, cx: &mut Context<Self>) {
        let account = self.account_id.clone();
        self.delete_label_in(account, id, cx);
    }

    /// Deletes `account`'s label `id` on its server, and from the lists here: the account
    /// shown's, or another's as kept (under All inboxes).
    pub(super) fn delete_label_in(&mut self, account: String, id: String, cx: &mut Context<Self>) {
        let Some(client) = self.client_for(Some(&account)) else {
            return;
        };
        let working = self.writes.begin();
        cx.spawn(async move |this, cx| {
            let label = id.clone();
            let result = cx
                .background_executor()
                .spawn(async move {
                    let _working = working;
                    client.delete_label(&label)
                })
                .await;
            // Already gone from the server (deleted elsewhere, or here before this list was
            // brought up to date): that is what was asked for, so it goes from the list too.
            let result = match result {
                Err(error) if mail::is_gone(&error) => Ok(()),
                other => other,
            };
            this.update(cx, |this, cx| match result {
                Ok(()) => {
                    let tag = this
                        .labels_of(&account)
                        .iter()
                        .any(|l| l.id == id && l.is_tag());
                    if account == this.account_id {
                        let was_open = matches!(this.mailbox, View::Label(i) if this.labels.get(i).is_some_and(|l| l.id == id));
                        this.change_labels(|labels| labels.retain(|l| l.id != id), cx);
                        for mail in &mut this.mails {
                            mail.labels.retain(|l| *l != id);
                        }
                        if was_open {
                            this.mailbox = View::Search; // forces the switch below to reload
                            this.select_mailbox(View::Inbox, cx);
                        }
                    } else {
                        // Another account's: from its list here and the one kept for it,
                        // so the merged list leaves it out at once and after a restart.
                        if let Some(labels) = this.account_labels.get_mut(&account) {
                            labels.retain(|l| l.id != id);
                        }
                        let gone = id.clone();
                        this.change_kept_labels(&account, move |labels| {
                            labels.retain(|l| l.id != gone)
                        });
                        for mail in &mut this.mails {
                            if mail.account.as_deref() == Some(account.as_str()) {
                                mail.labels.retain(|l| *l != id);
                            }
                        }
                    }
                    this.merge_every_labels();
                    let deleted = if tag {
                        t!("labels-tag-deleted")
                    } else if this.has_folders(&account) {
                        t!("labels-folder-deleted")
                    } else {
                        t!("labels-label-deleted")
                    };
                    this.notice = Some(deleted);
                    this.persist(cx);
                    cx.notify();
                }
                Err(error) => this.fail(error, cx),
            })
            .ok();
        })
        .detach();
    }

    /// Asks before deleting a label of every account's: from which accounts, all picked.
    pub(super) fn ask_delete_every_label(
        &mut self,
        label: nimbra_core::listing::NamedLabel,
        cx: &mut Context<Self>,
    ) {
        let accounts = label
            .ids
            .into_iter()
            .map(|(account, id)| (account, id, true))
            .collect();
        self.confirm = Some(Ask::DeleteEveryLabel(label.name, accounts));
        cx.notify();
    }

    /// Whether the sidebar's label at `index` is one of the server's own folders, which it
    /// refuses to rename or delete (`Label::fixed`, NetEase's Ads or Subscriptions): the
    /// open account's label (`own`), or under All inboxes, any account's by that name.
    pub(super) fn label_row_fixed(&self, own: bool, index: usize) -> bool {
        if own {
            return self.labels.get(index).is_some_and(|l| l.fixed);
        }
        self.every_labels.get(index).is_some_and(|named| {
            named.ids.iter().any(|(account, id)| {
                self.labels_of(account)
                    .iter()
                    .any(|l| &l.id == id && l.fixed)
            })
        })
    }

    /// Whether `account`'s labels are folders holding their mail (a server of its own that
    /// is not Gmail's): deleting one deletes the mail in it.
    pub(super) fn folders_hold_mail(&self, account: &str) -> bool {
        self.settings
            .accounts
            .iter()
            .find(|a| a.id == account)
            .and_then(|a| a.servers.as_ref())
            .is_some_and(|servers| !servers.is_gmail())
    }

    /// The accounts a label of every account's can be deleted from, each a row to pick or
    /// leave, saying what deleting it there does to the mail.
    pub(super) fn label_accounts(
        &self,
        t: &Theme,
        accounts: &[(String, String, bool)],
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let hover = t.hover;
        div()
            .flex()
            .flex_col()
            .rounded(dp(12.))
            .border_1()
            .border_color(t.border)
            .children(accounts.iter().enumerate().map(|(i, (account, id, on))| {
                let on = *on;
                let tag = self
                    .labels_of(account)
                    .iter()
                    .any(|l| l.id == *id && l.is_tag());
                let email = self
                    .settings
                    .accounts
                    .iter()
                    .find(|a| a.id == *account)
                    .map(|a| a.email.clone())
                    .unwrap_or_else(|| account.clone());
                let detail = if self.folders_hold_mail(account) && !tag {
                    t!("labels-delete-folder-detail")
                } else {
                    t!("labels-delete-label-detail")
                };
                div()
                    .id(("label-account", i))
                    // A box to tick: the account, and what deleting it there does.
                    .role(gpui::Role::CheckBox)
                    .aria_label(email.clone())
                    .aria_description(detail.clone())
                    .aria_toggled(if on {
                        gpui::Toggled::True
                    } else {
                        gpui::Toggled::False
                    })
                    .flex()
                    .items_center()
                    .gap(dp(12.))
                    .px(dp(12.))
                    .py(dp(9.))
                    .cursor_pointer()
                    .when(i > 0, |d| d.border_t_1().border_color(t.border))
                    .hover(move |d| d.bg(hover))
                    .child(menus::account_face(
                        &crate::data::account_initials_of(&self.settings.accounts, &email),
                        &email,
                        self.photos.get(account),
                        24.,
                    ))
                    .child(
                        div()
                            .flex_1()
                            .min_w(dp(0.))
                            .flex()
                            .flex_col()
                            .child(div().truncate().text_color(t.text).child(email))
                            .child(meta(detail.to_string(), t.text3)),
                    )
                    // A box ticked in the accent.
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(dp(18.))
                            .rounded(dp(5.))
                            .border_1()
                            .border_color(if on { t.violet } else { t.border_strong })
                            .bg(if on {
                                t.violet
                            } else {
                                gpui::transparent_black()
                            })
                            .when(on, |d| d.child(icon("done", 12., gpui::white()))),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(Ask::DeleteEveryLabel(_, accounts)) = &mut this.confirm
                            && let Some(row) = accounts.get_mut(i)
                        {
                            row.2 = !row.2;
                        }
                        cx.notify();
                    }))
            }))
            .into_any_element()
    }

    /// The one row a row's own menu acts on (`menu_choice`), when it is not simply the open
    /// one: like the menu's other actions, it is acted on alone, and what is open and
    /// picked stays as it is; nothing else opens or is marked read.
    pub(super) fn aside(&self) -> Option<usize> {
        match self.targets_for.as_deref() {
            Some(&[row]) if row != self.selected || self.picked.len() >= 2 => Some(row),
            _ => None,
        }
    }

    /// `remove_selected`, or the row `aside` alone.
    fn remove_targets(&mut self, change: mail::Change, cx: &mut Context<Self>) {
        match self.aside() {
            Some(row) => self.remove_thread(row, change, cx),
            None => self.remove_selected(change, cx),
        }
    }

    /// The rows an action applies to: the picked ones (in list order), or the open one.
    pub(super) fn targets(&self) -> Vec<usize> {
        if let Some(rows) = &self.targets_for {
            return rows.clone();
        }
        let visible = self.visible();
        if self.picked.is_empty() {
            visible
                .into_iter()
                .filter(|i| *i == self.selected)
                .collect()
        } else {
            visible
                .into_iter()
                .filter(|i| self.picked.contains(i))
                .collect()
        }
    }

    /// The user labels on a thread, with their position in the label list (for a tint).
    pub(super) fn thread_labels(&self, mail: &Mail) -> Vec<(usize, mail::Label)> {
        self.labels_on(mail)
            .map(|(index, label)| (index, label.clone()))
            .collect()
    }

    /// The labels on a thread, of its own account: label ids are each account's own, and
    /// the same id in another account would be another label. Not a shared mailbox's
    /// folders: those are where it is, as a mailbox is.
    pub(super) fn labels_on<'a>(
        &'a self,
        mail: &'a Mail,
    ) -> impl Iterator<Item = (usize, &'a mail::Label)> {
        self.labels_of(self.account_of(mail))
            .iter()
            .enumerate()
            .filter(move |(_, label)| label.shared.is_none() && mail.labels.contains(&label.id))
    }

    /// The one account the open or picked threads are from (the one shown when there are
    /// none); `None` when they are from several, in every account's mailboxes, as a label
    /// is only ever one account's.
    pub(super) fn targets_account(&self) -> Option<String> {
        let mut accounts = self
            .targets()
            .into_iter()
            .filter_map(|row| self.mails.get(row))
            .map(|mail| self.account_of(mail).to_string());
        let Some(first) = accounts.next() else {
            return Some(self.account_id.clone());
        };
        accounts.all(|a| a == first).then_some(first)
    }

    /// The labels of `account` the open or picked threads can be moved to or labelled with
    /// (`in_scope`): those of the shared mailbox they are in, else the account's own. With
    /// none, those of the shared mailbox open. A shared mailbox's are named inside it
    /// (`shared_folder_name`), as the sidebar has them.
    pub(super) fn target_labels(&self, account: &str) -> Vec<mail::Label> {
        let labels = self.labels_of(account);
        let on: Vec<String> = match self.targets().first().and_then(|i| self.mails.get(*i)) {
            Some(mail) => mail.labels.clone(),
            None => self
                .open_label(account)
                .map(str::to_string)
                .into_iter()
                .collect(),
        };
        let mut scoped = in_scope(labels, shared_group_of(labels, &on));
        for label in &mut scoped {
            if let Some(name) = self.shared_folder_name(label) {
                label.name = name.to_string();
            }
        }
        scoped
    }

    /// They are in one account that keeps folders, where a label would only move them, as
    /// Move to does: no Label button for them (`only_folders`).
    pub(super) fn targets_in_folders(&self) -> bool {
        self.targets_account()
            .is_some_and(|account| self.only_folders(&account))
    }

    /// `account` keeps folders and no labels. Not Proton Mail Bridge's
    /// (`keyboard::on_bridge`), which has labels beside its folders, nor an IMAP account
    /// that keeps tags (`keeps_tags`).
    pub(super) fn only_folders(&self, account: &str) -> bool {
        self.has_folders(account)
            && !keyboard::on_bridge(self.labels_of(account))
            && !self.keeps_tags(account)
    }

    /// `account` keeps tags beside its folders, as IMAP keywords (`Provider::keeps_tags`):
    /// its connection says so, or it has some already (its connection not made yet).
    pub(super) fn keeps_tags(&self, account: &str) -> bool {
        self.labels_of(account).iter().any(mail::Label::is_tag)
            || self
                .client_for(Some(account))
                .is_some_and(|client| client.keeps_tags())
    }

    /// The first of them, which a row shows as its tag: not the label whose mailbox is
    /// open, as every row there has it (Gmail's way).
    pub(super) fn first_label<'a>(&'a self, mail: &'a Mail) -> Option<(usize, &'a mail::Label)> {
        let open = self.open_label(self.account_of(mail));
        self.labels_on(mail)
            .find(|(_, label)| open != Some(label.id.as_str()))
    }

    /// A search result's labels after its first (`first_label`): the next one, and how
    /// many past it. Results come from everywhere, so each says all it is filed under.
    pub(super) fn more_labels<'a>(
        &'a self,
        mail: &'a Mail,
    ) -> (Option<(usize, &'a mail::Label)>, usize) {
        let first = self.first_label(mail).map(|(index, _)| index);
        let mut rest = self
            .labels_on(mail)
            .filter(|(index, _)| Some(*index) != first);
        let second = rest.next();
        (second, rest.count())
    }

    /// A label of `account` by its name as shown (`keyboard::shown_label`): one kept inside
    /// the inbox ("INBOX/Work") without the inbox's part ("Work"), one of Proton Mail
    /// Bridge's without Bridge's ("Work" for "Folders/Work").
    pub(super) fn label_shown<'a>(&self, account: &str, name: &'a str) -> &'a str {
        keyboard::shown_label(name, keyboard::Holders::of(self.labels_of(account)))
    }

    /// The shown account's label `view` is a tag (`keyboard::is_tag`): one of Proton Mail
    /// Bridge's labels ("Labels/Todo", `keyboard::Sidebar::proton`) or an IMAP keyword. A
    /// label, where the account's others are folders: the mail in it stays in its folders.
    pub(super) fn is_tag_view(&self, view: View) -> bool {
        let View::Label(index) = view else {
            return false;
        };
        self.labels.get(index).is_some_and(keyboard::is_tag)
    }

    /// What the shown account's label `view` is for in its shared mailbox, when it is a
    /// shared mailbox's folder with a role (`mail::Shared::role`).
    pub(super) fn shared_role(&self, view: View) -> Option<keyboard::Role> {
        let View::Label(index) = view else {
            return None;
        };
        self.labels.get(index)?.shared.as_ref()?.role
    }

    /// A shared mailbox's Inbox is open: Done archives, and Move to takes mail out, within
    /// that mailbox, as the account's own inbox does.
    pub(super) fn in_shared_inbox(&self) -> bool {
        self.shared_role(self.mailbox) == Some(keyboard::Role::Inbox)
    }

    /// A shared mailbox's folder's name inside it: one with a role named as the account's
    /// own mailbox of that kind (Archive for its archive), the rest by their names inside
    /// it, as the engine names them. `None` for the account's own labels.
    pub(super) fn shared_folder_name(&self, label: &mail::Label) -> Option<SharedString> {
        let shared = label.shared.as_ref()?;
        Some(match shared.role {
            Some(keyboard::Role::Archive) => t!("app-view-archive"),
            Some(role) => self.title(keyboard::role_view(role)),
            None => label.name.clone().into(),
        })
    }

    /// What the shown account's labels are kept inside, or with `every` those of All
    /// inboxes. Every account's are listed together there, Proton Mail Bridge's by their
    /// whole names (`Sidebar::proton`). It reads every label, so a list of them asks once.
    pub(super) fn label_holders(&self, every: bool) -> keyboard::Holders<'_> {
        if !every {
            return keyboard::Holders::of(self.labels_of(&self.account_id));
        }
        let names = self.every_labels.iter().map(|l| l.name.as_str());
        keyboard::Holders {
            inbox: keyboard::inbox_holder(names),
            proton: false,
        }
    }

    /// The title of the label `view`, the shown account's or All inboxes': its name as
    /// shown, `holders` those of the labels it is among (`label_holders`).
    pub(super) fn label_title(&self, view: View, holders: keyboard::Holders) -> SharedString {
        let shown = |name: &str| keyboard::shown_label(name, holders).to_string().into();
        let title = match view.base() {
            View::Label(index) if view.is_every() => {
                self.every_labels.get(index).map(|label| shown(&label.name))
            }
            // A shared mailbox's folder after the mailbox's name, as a nested label's path.
            View::Label(index) => self.labels.get(index).map(|label| {
                match (&label.shared, self.shared_folder_name(label)) {
                    (Some(shared), Some(folder)) => format!("{}/{folder}", shared.name).into(),
                    _ => shown(&label.name),
                }
            }),
            _ => None,
        };
        title.unwrap_or_else(|| t!("app-view-label"))
    }

    /// The colour given to a label of `account`: picked on this device, else as its server
    /// keeps it (Gmail's).
    pub(super) fn label_color_of<'a>(
        &'a self,
        account: &str,
        label: &'a mail::Label,
    ) -> Option<&'a str> {
        self.settings
            .label_color(account, &label.id)
            .or(label.color.as_deref())
    }

    /// The colour of `account`'s label at `index` in its label list (`Theme::label_tint`).
    pub(super) fn label_tint(&self, t: &Theme, account: &str, index: usize) -> Hsla {
        let color = self
            .labels_of(account)
            .get(index)
            .and_then(|label| self.label_color_of(account, label));
        t.label_tint(color, index)
    }

    /// The colour of All inboxes' label at `index` (`every_labels`): the first account's
    /// that gave its label by that name one.
    pub(super) fn every_label_tint(&self, t: &Theme, index: usize) -> Hsla {
        t.label_tint(self.every_label_color(index), index)
    }

    /// The colour of All inboxes' label at `index`, if an account gave its label one.
    fn every_label_color(&self, index: usize) -> Option<&str> {
        let named = self.every_labels.get(index)?;
        named.ids.iter().find_map(|(account, id)| {
            let label = self.labels_of(account).iter().find(|l| &l.id == id)?;
            self.label_color_of(account, label)
        })
    }

    /// Gives each of `labels` (account, label id) the colour `color` (`#rrggbb`), or takes
    /// theirs off (`None`): on the server where it keeps label colours (Gmail), else on this
    /// device.
    fn color_labels(
        &mut self,
        labels: Vec<(String, String)>,
        color: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let mut asked = Vec::new();
        let mut kept = false;
        for (account, id) in labels {
            match self.client_for(Some(&account)) {
                Some(client) if client.keeps_label_colors() => asked.push((account, id, client)),
                _ => {
                    kept |= self
                        .settings
                        .set_label_color(&account, &id, color.as_deref())
                }
            }
        }
        if kept {
            self.save_settings(cx);
            cx.notify();
        }
        if asked.is_empty() {
            return;
        }
        let working = self.writes.begin();
        cx.spawn(async move |this, cx| {
            let wanted = color.clone();
            let results = cx
                .background_executor()
                .spawn(async move {
                    let _working = working;
                    asked
                        .into_iter()
                        .map(|(account, id, client)| {
                            let done = client.set_label_color(&id, wanted.as_deref());
                            (account, id, done)
                        })
                        .collect::<Vec<_>>()
                })
                .await;
            this.update(cx, |this, cx| {
                let mut error = None;
                for (account, id, done) in results {
                    match done {
                        Ok(()) => this.recolor_label(&account, &id, color.clone(), cx),
                        Err(e) => error = error.or(Some(e)),
                    }
                }
                this.persist(cx);
                if let Some(error) = error {
                    this.fail(error, cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Puts the colour a server took for one of `account`'s labels in what is kept of it:
    /// the shown account's list, or another's, here and in its store.
    fn recolor_label(
        &mut self,
        account: &str,
        id: &str,
        color: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let set = |labels: &mut Vec<mail::Label>| {
            if let Some(label) = labels.iter_mut().find(|l| l.id == id) {
                label.color = color.clone();
            }
        };
        if account == self.account_id {
            self.change_labels(set, cx);
            return;
        }
        if let Some(labels) = self.account_labels.get_mut(account) {
            set(labels);
            let kept = labels.clone();
            self.change_kept_labels(account, move |labels| *labels = kept);
        }
        self.merge_every_labels();
    }

    /// Changes the labels kept for another account (its "meta" record) on its store's
    /// writer, as the record is there by then: reading it here first would wait on the
    /// window's thread for any write of it still queued. An account with no record yet, or
    /// one that can't be read, is left with a `null` one, which every reader (`load` of a
    /// `Meta`) takes for no record, as the account's next refresh does.
    pub(super) fn change_kept_labels(
        &self,
        account: &str,
        change: impl FnOnce(&mut Vec<mail::Label>) + Send + 'static,
    ) {
        if let Some(store) = self.other_stores.get(account) {
            // Its answer is not waited for: the labels shown were changed already.
            drop(store.update_soon("meta", move |saved: &mut Option<Saved>| {
                if let Some(saved) = saved {
                    change(&mut saved.labels);
                }
            }));
        }
    }

    /// The id of the label whose mailbox is open, in `account` (every account's view of a
    /// label has one of each).
    pub(super) fn open_label(&self, account: &str) -> Option<&str> {
        match self.mailbox.base() {
            View::Label(index) if self.mailbox.is_every() => self
                .every_labels
                .get(index)?
                .ids
                .iter()
                .find(|(a, _)| a == account)
                .map(|(_, id)| id.as_str()),
            View::Label(index) => self.labels.get(index).map(|l| l.id.as_str()),
            _ => None,
        }
    }

    /// Takes a label (of the thread's own account) off the thread in that row.
    pub(super) fn remove_label(&mut self, index: usize, label_id: String, cx: &mut Context<Self>) {
        let client = self.client_at(index);
        let Some(mail) = self.mails.get_mut(index) else {
            return;
        };
        mail.labels.retain(|id| *id != label_id);
        if let (Some(client), Some(id)) = (client, mail.id.clone()) {
            let account = self.account_of(&self.mails[index]).to_string();
            self.unlabel(client, account, id, label_id, cx);
        }
        cx.notify();
    }

    /// Takes a label off a thread on the server: written down first, and kept for the
    /// connection when offline (`going_out`).
    pub(super) fn unlabel(
        &mut self,
        client: Arc<mail::Client>,
        account: String,
        id: String,
        label_id: String,
        cx: &mut Context<Self>,
    ) {
        let taking = outbox::Action::Relabel {
            add: Vec::new(),
            remove: vec![label_id.clone()],
        };
        let Some(going) = self.going_out(&account, std::slice::from_ref(&id), taking, cx) else {
            return;
        };
        let working = self.writes.begin();
        cx.spawn(async move |this, cx| {
            let write_down = going.write_down();
            let result = cx
                .background_executor()
                .spawn(async move {
                    let _working = working;
                    write_down();
                    client.remove_label(&id, &label_id)
                })
                .await;
            this.update(cx, |this, cx| {
                if !this.came_back(going, result.as_ref().err(), cx)
                    && let Err(error) = result
                {
                    this.fail(error, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Opens the label sheet to edit a label: its own name in the field, the label it is
    /// in picked (with Gmail's).
    pub(super) fn open_edit_label(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(label) = self.labels.get(index).cloned() else {
            return;
        };
        self.open_label_sheet(LabelSheet::Edit(label.id.clone()), cx);
        self.label_color = self
            .label_color_of(&self.account_id, &label)
            .map(str::to_string);
        let names = with_holders(
            self.labels.iter().map(|l| l.name.as_str()).collect(),
            keyboard::on_bridge(&self.labels),
        );
        let (parent, own) = parent_of(&label.name, &names);
        self.label_parent = parent;
        if let Some(input) = &self.new_label {
            input.update(cx, |input, cx| input.set(own, usize::MAX, cx));
        }
    }

    /// Opens the label sheet to edit a label of All inboxes (`every_labels`' at `index`):
    /// saved, it is renamed (or moved) in every account that has a label by that name.
    pub(super) fn open_edit_every_label(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(label) = self.every_labels.get(index).map(|l| l.name.clone()) else {
            return;
        };
        self.open_label_sheet(LabelSheet::EditEvery(label.clone()), cx);
        self.label_color = self.every_label_color(index).map(str::to_string);
        let names = with_holders(
            self.every_labels.iter().map(|l| l.name.as_str()).collect(),
            false,
        );
        let (parent, own) = parent_of(&label, &names);
        self.label_parent = parent;
        if let Some(input) = &self.new_label {
            input.update(cx, |input, cx| input.set(own, usize::MAX, cx));
        }
    }

    /// Opens the New label sheet for a label inside the label at `index` (the sidebar's).
    pub(super) fn open_new_label_inside(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(parent) = self.labels.get(index).map(|l| l.name.clone()) else {
            return;
        };
        self.open_label_sheet_in(LabelSheet::New { apply: false }, Some(parent), cx);
    }

    /// Opens the New label sheet from the Labels menu, which also labels the open thread,
    /// or from Move to (`moves`), which moves it there.
    pub(super) fn open_new_label(&mut self, moves: bool, cx: &mut Context<Self>) {
        self.label_for = Some(self.meant_for(&self.targets()));
        self.label_moves = moves;
        self.open_label_sheet(LabelSheet::New { apply: true }, cx);
    }

    pub(super) fn open_label_sheet(&mut self, sheet: LabelSheet, cx: &mut Context<Self>) {
        self.open_label_sheet_in(sheet, None, cx);
    }

    /// Opens the New tag sheet from the sidebar's Tags section (`sheet_tag`).
    pub(super) fn open_new_tag(&mut self, cx: &mut Context<Self>) {
        self.open_label_sheet(LabelSheet::New { apply: false }, cx);
        self.label_tag = true;
        self.label_parent = None;
        if let Some(input) = &self.new_label {
            let name = t!("labels-tag-name");
            input.update(cx, |input, cx| input.set_placeholder(&name, cx));
        }
    }

    /// Opens the label sheet with the label nested under `parent` picked. A new one on
    /// Proton Mail Bridge goes in its Folders or Labels, which Bridge keeps each one in: in
    /// Labels when it is to go on the open thread, else in Folders.
    pub(super) fn open_label_sheet_in(
        &mut self,
        sheet: LabelSheet,
        parent: Option<String>,
        cx: &mut Context<Self>,
    ) {
        // From All inboxes' sidebar, where a new label goes is picked in the sheet: every
        // account to start with, as All inboxes is every account's.
        self.label_account = (matches!(sheet, LabelSheet::New { apply: false })
            && self.mailbox.is_every()
            && self.several_accounts())
        .then_some(LabelAccounts::Every);
        self.label_sheet = sheet;
        // From Label (not Move to) on an account that keeps tags, a tag (`sheet_tag`).
        self.label_tag = matches!(self.label_sheet, LabelSheet::New { apply: true })
            && !self.label_moves
            && self
                .targets_account()
                .is_some_and(|account| self.keeps_tags(&account));
        self.label_parent = parent.or_else(|| {
            let place = match self.label_sheet {
                LabelSheet::New { apply: true } if !self.label_moves => keyboard::Proton::Labels,
                LabelSheet::New { .. } => keyboard::Proton::Folders,
                _ => return None,
            };
            self.sheet_on_proton().then(|| place.holder().to_string())
        });
        self.label_color = None;
        self.label_picking = false;
        if self.connection.is_none() {
            self.notice = Some(t!("labels-need-connection"));
            cx.notify();
            return;
        }
        let t = self.theme();
        let name = if self.sheet_tag() {
            t!("labels-tag-name")
        } else if self.sheet_folders() {
            t!("labels-folder-name")
        } else {
            t!("labels-label-name")
        };
        let input = cx.new(|cx| TextInput::new(cx, &name, t.faint, t.violet));
        let subscription = cx.subscribe(&input, |this, _, event: &InputEvent, cx| match event {
            InputEvent::Enter => this.create_label(cx),
            // Tab and Shift-Tab go through the sheet (`SheetStop`).
            InputEvent::Tab => this.sheet_step(SheetStop::Name, 1, cx),
            InputEvent::BackTab => this.sheet_step(SheetStop::Name, -1, cx),
            _ => {}
        });
        self.pending_focus = Some(input.read(cx).focus_handle(cx));
        self.new_label = Some(input);
        self._new_label_subscription = Some(subscription);
        self.mail_views.hide();
        cx.notify();
    }

    pub(super) fn close_new_label(&mut self, cx: &mut Context<Self>) {
        self.new_label = None;
        self._new_label_subscription = None;
        self.pending_focus = Some(self.focus.clone());
        cx.notify();
    }

    /// Creates the label typed in the sheet and puts it on the open thread.
    fn create_label(&mut self, cx: &mut Context<Self>) {
        let Some(input) = self.new_label.clone() else {
            return;
        };
        let own = input
            .read(cx)
            .text()
            .trim()
            .trim_matches('/')
            .trim()
            .to_string();
        if own.is_empty() {
            return;
        }
        // Inside the label picked: "Parent/Name". (On Proton Mail Bridge, the engine makes
        // one named outside its Folders and Labels a folder.)
        let name = match self.label_parent.as_deref() {
            Some(parent) => format!("{parent}/{own}"),
            None => own,
        };
        let apply = match self.label_sheet.clone() {
            LabelSheet::Edit(id) => {
                self.close_new_label(cx);
                let account = self.account_id.clone();
                let Some(label) = self.labels.iter().find(|l| l.id == id).cloned() else {
                    return;
                };
                let color = self.label_color.clone();
                let recolor =
                    (self.label_color_of(&account, &label) != color.as_deref()).then_some(color);
                if label.name != name {
                    self.edit_label(vec![(account, id)], label.name, name, recolor, false, cx);
                } else if let Some(color) = recolor {
                    self.color_labels(vec![(account, id)], color, cx);
                }
                return;
            }
            LabelSheet::EditEvery(old) => {
                self.close_new_label(cx);
                let Some(index) = self.every_labels.iter().position(|l| l.name == old) else {
                    return;
                };
                let label = self.every_labels[index].clone();
                let color = self.label_color.clone();
                let recolor = (self.every_label_color(index) != color.as_deref()).then_some(color);
                if old != name {
                    self.edit_label(label.ids, old, name, recolor, false, cx);
                } else if let Some(color) = recolor {
                    self.color_labels(label.ids, color, cx);
                }
                return;
            }
            LabelSheet::New { apply } => apply,
        };
        // Made in the account of the threads it goes on (in every account's mailboxes, maybe
        // not the one shown); from the sidebar, in the one shown.
        let account = if apply {
            match self.targets_account() {
                Some(account) => account,
                None => {
                    self.close_new_label(cx);
                    self.notice = Some(one_account());
                    cx.notify();
                    return;
                }
            }
        } else {
            match self.label_account.clone() {
                Some(LabelAccounts::Every) => {
                    self.close_new_label(cx);
                    let color = self.label_color.clone();
                    self.create_label_everywhere(name, color, cx);
                    return;
                }
                Some(LabelAccounts::One(account)) => account,
                None => self.account_id.clone(),
            }
        };
        let Some(client) = self.client_for(Some(&account)) else {
            return;
        };
        let tag = self.sheet_tag();
        // A tag and a folder of the same name are two: only one of its kind is the same.
        let known: Vec<mail::Label> = self
            .labels_of(&account)
            .iter()
            .filter(|l| l.is_tag() == tag)
            .cloned()
            .collect();
        if let Some(existing) =
            nimbra_core::listing::label_named(&known, &name).map(|found| found.id.clone())
        {
            self.close_new_label(cx);
            let meant = self.label_for.clone();
            if apply && self.still_meant(&meant, cx) {
                self.label_new(existing, cx);
            }
            return;
        }
        self.close_new_label(cx);
        let (meant, generation) = (self.label_for.clone(), self.account_gen);
        let color = self.label_color.clone();
        let working = self.writes.begin();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let _working = working;
                    if tag {
                        client.create_tag(&name)
                    } else {
                        client.create_label(&name)
                    }
                })
                .await;
            this.update(cx, |this, cx| match result {
                // The label is in the account it was made in.
                Ok(_) if this.account_gen != generation => {}
                Ok(label) => {
                    let id = label.id.clone();
                    let name = label.name.clone();
                    if account == this.account_id {
                        this.change_labels(|labels| labels.push(label), cx);
                    } else {
                        this.learn_label(&account, label);
                    }
                    if color.is_some() {
                        this.color_labels(vec![(account.clone(), id.clone())], color, cx);
                    }
                    if apply {
                        if this.still_meant(&meant, cx) {
                            this.label_new(id, cx);
                        }
                    } else {
                        this.notice = Some(t!("labels-created", name = short(&name, 30)));
                    }
                    cx.notify();
                }
                Err(error) => this.fail(error, cx),
            })
            .ok();
        })
        .detach();
    }

    /// Puts the label just made (or found by its name) on the threads it was made for, or
    /// moves them into it.
    fn label_new(&mut self, id: String, cx: &mut Context<Self>) {
        if self.label_moves {
            self.move_selected(MoveTarget::Label(id), cx);
        } else {
            self.apply_label(id, cx);
        }
    }

    /// The sheet makes or edits a label of one account on Proton Mail Bridge
    /// (`keyboard::on_bridge`).
    fn sheet_on_proton(&self) -> bool {
        let account = match (&self.label_account, &self.label_sheet) {
            (Some(LabelAccounts::Every), _) | (None, LabelSheet::EditEvery(_)) => return false,
            (Some(LabelAccounts::One(account)), _) => account.as_str(),
            (None, _) => self.account_id.as_str(),
        };
        keyboard::on_bridge(self.labels_of(account))
    }

    /// Where on Proton Mail Bridge the sheet's label goes: Bridge's Folders or Labels, by
    /// the one it is nested under. None for an account that is not Bridge's.
    fn sheet_proton(&self) -> Option<keyboard::Proton> {
        if !self.sheet_on_proton() {
            return None;
        }
        in_proton(self.label_parent.as_deref()?).map(|(place, _)| place)
    }

    /// The sheet makes or edits one account's tag (an IMAP keyword): made from the Tags
    /// section or from Label on an account that keeps tags (`label_tag`), from All inboxes'
    /// sidebar for one such account, or editing one. Tags do not nest.
    pub(super) fn sheet_tag(&self) -> bool {
        match (&self.label_account, &self.label_sheet) {
            (_, LabelSheet::Edit(id)) => self.labels.iter().any(|l| l.id == *id && l.is_tag()),
            (_, LabelSheet::EditEvery(_)) | (Some(LabelAccounts::Every), _) => false,
            (Some(LabelAccounts::One(account)), _) => self.keeps_tags(account),
            (None, LabelSheet::New { .. }) => self.label_tag,
        }
    }

    /// The sheet makes or edits one account's folder, not a label or every account's. On
    /// Proton Mail Bridge, one in Bridge's Folders.
    fn sheet_folders(&self) -> bool {
        if self.sheet_tag() {
            return false;
        }
        if let Some(place) = self.sheet_proton() {
            return place == keyboard::Proton::Folders;
        }
        match (&self.label_account, &self.label_sheet) {
            (Some(LabelAccounts::One(account)), _) => self.has_folders(account),
            (Some(LabelAccounts::Every), _) | (None, LabelSheet::EditEvery(_)) => {
                self.shows_folders()
            }
            (None, _) => self.has_folders(&self.account_id),
        }
    }

    /// The New label sheet.
    pub(super) fn new_label_view(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let input = self.new_label.clone();
        // The account the label is made in, or edited in (every account's: the one shown).
        let sheet_account = match &self.label_account {
            Some(LabelAccounts::One(account)) => account.as_str(),
            _ => self.account_id.as_str(),
        };
        let everywhere = self.label_account == Some(LabelAccounts::Every);
        let folders = self.sheet_folders();
        let tag = self.sheet_tag();
        let title = match (self.label_sheet.edits(), folders) {
            _ if tag && self.label_sheet.edits() => t!("labels-edit-tag"),
            _ if tag => t!("labels-new-tag"),
            (true, true) => t!("labels-edit-folder"),
            (true, false) => t!("labels-edit-label"),
            (false, true) => t!("labels-new-folder"),
            (false, false) => t!("labels-new-label"),
        };
        let confirm = if self.label_sheet.edits() {
            t!("labels-save")
        } else {
            t!("labels-create")
        };
        div()
            .id("new-label-scrim")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(t.scrim)
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.close_new_label(cx)),
            )
            .child(
                div()
                    .id("new-label")
                    .role(gpui::Role::Dialog)
                    .aria_label(title.clone())
                    .w(dp(400.))
                    .flex()
                    .flex_col()
                    .gap(dp(14.))
                    .p(dp(22.))
                    .rounded(dp(18.))
                    .bg(t.raised)
                    .border_1()
                    .border_color(t.border_strong)
                    .shadow(vec![shadow(
                        c(0x000000, if t.dark { 0.6 } else { 0.2 }),
                        30.,
                        80.,
                        -10.,
                    )])
                    .own_press()
                    .child(title_text(&title, 20., t.text))
                    .child(
                        div()
                            .px(dp(12.))
                            .py(dp(8.))
                            .rounded(dp(10.))
                            .bg(t.hover)
                            .border_1()
                            .border_color(t.border)
                            .text_size(dp(14.))
                            .children(input),
                    )
                    .when_some(self.label_account.clone(), |d, chosen| {
                        d.child(self.account_choice(t, &chosen, cx))
                    })
                    .when(!tag, |d| d.child(self.nest_under(t, cx)))
                    .child(self.color_choice(t, cx))
                    .child(meta(
                        match self.label_sheet {
                            _ if tag => t!("labels-sheet-tag"),
                            LabelSheet::EditEvery(_) => t!("labels-sheet-rename-every"),
                            LabelSheet::New { .. } if everywhere => t!("labels-sheet-new-every"),
                            LabelSheet::Edit(_) if folders => t!("labels-sheet-rename-folder"),
                            LabelSheet::Edit(_) if self.own_servers() => {
                                t!("labels-sheet-rename-server")
                            }
                            _ if self.kind_of(sheet_account) == Some(AccountKind::Jmap) => {
                                t!("labels-sheet-new-jmap")
                            }
                            _ if folders => t!("labels-sheet-new-server"),
                            LabelSheet::Edit(_) => t!("labels-sheet-rename-gmail"),
                            LabelSheet::New { apply: true } => t!("labels-sheet-new-gmail-apply"),
                            LabelSheet::New { apply: false } => t!("labels-sheet-new-gmail"),
                        },
                        t.text3,
                    ))
                    .child(crate::ui::dialog_buttons(
                        None,
                        [
                            (button(t, ButtonKind::Ghost, &t!("labels-cancel"), None)
                                .id("label-cancel")
                                .map(|d| self.sheet_stop(d, SheetStop::Cancel, t, cx))
                                .a11y_button(t!("labels-cancel"))
                                .press_soft()
                                .on_click(cx.listener(|this, _, _, cx| this.close_new_label(cx))))
                            .into_any_element(),
                            (crate::ui::glow(
                                button(t, ButtonKind::Primary, &confirm, Some("↵"))
                                    .id("label-create")
                                    .map(|d| self.sheet_stop(d, SheetStop::Create, t, cx))
                                    .a11y_button(confirm.clone())
                                    .press_soft()
                                    .on_click(cx.listener(|this, _, _, cx| this.create_label(cx))),
                                "label-create",
                                true,
                            ))
                            .into_any_element(),
                        ],
                    )),
            )
    }

    /// The sheet's account picked (a pill clicked, or ← → on the row): it starts at the top,
    /// as the labels to nest it under are those of the accounts picked.
    fn pick_label_account(&mut self, pick: LabelAccounts, cx: &mut Context<Self>) {
        if self.label_account.as_ref() == Some(&pick) {
            return;
        }
        self.label_account = Some(pick);
        // At the top, or on Proton Mail Bridge (which has no top) in its Folders, as a new
        // one from its sidebar starts.
        self.label_parent = self
            .sheet_on_proton()
            .then(|| keyboard::Proton::Folders.holder().to_string());
        self.label_picking = false;
        cx.notify();
    }

    /// The sheet's "Account" (a label made from All inboxes' sidebar), as Search's row of
    /// accounts: All accounts, then each account by its photo and address. Picking another
    /// starts it at the top, as the labels to nest it under are those of the accounts picked.
    fn account_choice(
        &self,
        t: &Theme,
        chosen: &LabelAccounts,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let pill = |n: usize, pick: LabelAccounts, face: AnyElement, label: SharedString| {
            account_pill(
                t,
                ("label-account", n),
                *chosen == pick,
                face,
                label.clone(),
            )
            .role(gpui::Role::RadioButton)
            .aria_label(label)
            .aria_selected(*chosen == pick)
            .on_click(cx.listener(move |this, _, _, cx| {
                // Let go after dragging the row: that picked nothing.
                if this.pill_dragged {
                    return;
                }
                this.pick_label_account(pick.clone(), cx);
            }))
        };
        let mut pills = vec![pill(
            0,
            LabelAccounts::Every,
            every_accounts_face(t),
            t!("labels-all-accounts"),
        )];
        for (n, account) in self.settings.space_accounts().enumerate() {
            pills.push(pill(
                n + 1,
                LabelAccounts::One(account.id.clone()),
                account_face(
                    &crate::data::account_initials(account),
                    &account.email,
                    self.photos.get(&account.id),
                    18.,
                ),
                short(&account.email, 32),
            ));
        }
        div()
            .flex()
            .flex_col()
            .gap(dp(6.))
            .child(meta(t!("labels-account"), t.text3))
            .child(
                div()
                    .id("label-accounts-stop")
                    .map(|d| self.sheet_stop(d, SheetStop::Accounts, t, cx))
                    .role(gpui::Role::RadioGroup)
                    .aria_label(t!("labels-account"))
                    .child(self.account_pill_row(
                        t,
                        "label-accounts",
                        &self.label_account_scroll,
                        0.,
                        pills,
                        cx,
                    )),
            )
    }

    /// Makes the label `name` in every account that has no label by that name (in any
    /// case), on each one's server; the others keep theirs. A server that refuses it is
    /// named, and the label is made in the rest all the same. Network, one account at a
    /// time.
    fn create_label_everywhere(
        &mut self,
        name: String,
        color: Option<String>,
        cx: &mut Context<Self>,
    ) {
        // "All accounts" is the Space shown's.
        let asked: Vec<(String, String, Arc<mail::Client>)> = self
            .settings
            .space_accounts()
            .filter(|a| nimbra_core::listing::label_named(self.labels_of(&a.id), &name).is_none())
            .filter_map(|a| Some((a.id.clone(), a.email.clone(), self.client_for(Some(&a.id))?)))
            .collect();
        if asked.is_empty() {
            self.notice = Some(t!("labels-every-account-has", name = short(&name, 30)));
            cx.notify();
            return;
        }
        let generation = self.account_gen;
        let working = self.writes.begin();
        let made_name = name.clone();
        cx.spawn(async move |this, cx| {
            let results = cx
                .background_executor()
                .spawn(async move {
                    let _working = working;
                    asked
                        .into_iter()
                        .map(|(account, email, client)| {
                            // Where All inboxes lists tags beside Gmail's labels, a tag.
                            let made = if client.keeps_tags() {
                                client.create_tag(&made_name)
                            } else {
                                client.create_label(&made_name)
                            };
                            (account, email, made)
                        })
                        .collect::<Vec<_>>()
                })
                .await;
            this.update(cx, |this, cx| {
                let mut refused = Vec::new();
                let mut made = 0;
                let mut colored = Vec::new();
                for (account, email, result) in results {
                    match result {
                        Ok(label) => {
                            made += 1;
                            colored.push((account.clone(), label.id.clone()));
                            if account == this.account_id && this.account_gen == generation {
                                this.change_labels(|labels| labels.push(label), cx);
                            } else {
                                this.learn_label(&account, label);
                            }
                        }
                        Err(error) => refused.push(format!("{email}: {error}")),
                    }
                }
                let name = short(&name, 30);
                this.notice = Some(match (made, refused.is_empty()) {
                    (_, true) => t!("labels-created-everywhere", name = &name),
                    (0, false) => {
                        t!(
                            "labels-not-created",
                            name = &name,
                            refused = refused.join(" ")
                        )
                    }
                    (_, false) => {
                        t!(
                            "labels-created-not-everywhere",
                            name = &name,
                            refused = refused.join(" ")
                        )
                    }
                });
                if color.is_some() && !colored.is_empty() {
                    this.color_labels(colored, color, cx);
                }
                this.persist(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The sheet's "Color": Automatic (the tint of its place in the list), then each of
    /// `label_colors::PALETTE`, the one picked ringed. Under it, where the colour is kept
    /// when not on the mail server.
    fn color_choice(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let swatches =
            crate::ui::color_swatches(t, "label-color", self.label_color.as_deref(), |color| {
                Box::new(cx.listener(move |this, _, _, cx| {
                    this.label_color = color.map(str::to_string);
                    cx.notify();
                }))
            });
        div()
            .flex()
            .flex_col()
            .gap(dp(8.))
            .child(meta(t!("labels-color"), t.text3))
            .child(
                swatches
                    .id("label-color-swatches")
                    .map(|d| self.sheet_stop(d, SheetStop::Color, t, cx))
                    .role(gpui::Role::RadioGroup)
                    .aria_label(t!("labels-color")),
            )
            .when_some(self.color_kept_here(), |d, note| {
                d.child(meta(note, t.text3))
            })
    }

    /// Where the sheet's colour is kept, when not (only) on the mail server: Gmail keeps
    /// its labels' colours, other servers none.
    fn color_kept_here(&self) -> Option<SharedString> {
        let keeps = |account: &str| {
            self.client_for(Some(account))
                .is_some_and(|client| client.keeps_label_colors())
        };
        let accounts: Vec<String> = match (&self.label_sheet, &self.label_account) {
            (LabelSheet::EditEvery(name), _) => self
                .every_labels
                .iter()
                .find(|l| &l.name == name)
                .map(|l| l.ids.iter().map(|(account, _)| account.clone()).collect())
                .unwrap_or_default(),
            (_, Some(LabelAccounts::Every)) => self
                .settings
                .space_accounts()
                .map(|a| a.id.clone())
                .collect(),
            (_, Some(LabelAccounts::One(account))) => vec![account.clone()],
            (LabelSheet::New { apply: true }, None) => self.targets_account().into_iter().collect(),
            _ => vec![self.account_id.clone()],
        };
        match accounts.iter().filter(|a| keeps(a)).count() {
            n if n == accounts.len() => None,
            0 => Some(t!("labels-color-kept-here")),
            _ => Some(t!("labels-color-kept-partly")),
        }
    }

    /// The labels the sheet's "Nest under" offers: All inboxes' by name, or the account's
    /// own (`in_scope`), never a shared mailbox's folder.
    pub(super) fn nest_labels(&self) -> Vec<mail::Label> {
        if matches!(self.label_sheet, LabelSheet::EditEvery(_))
            || self.label_account == Some(LabelAccounts::Every)
        {
            return self
                .every_labels
                .iter()
                .map(|l| mail::Label::new(l.name.clone(), l.name.clone()))
                .collect();
        }
        let labels = match &self.label_account {
            Some(LabelAccounts::One(account)) => self.labels_of(account),
            _ => &self.labels,
        };
        in_scope(labels, None)
    }

    /// The choices of the sheet's "Nest under", in order: none (the top, but on Proton Mail
    /// Bridge), then each label it can go inside, by whole name, with how deep it is and
    /// its own name.
    fn nest_rows(&self) -> Vec<(Option<String>, usize, String)> {
        let editing = match &self.label_sheet {
            LabelSheet::Edit(id) => self
                .labels
                .iter()
                .find(|l| &l.id == id)
                .map(|l| l.name.clone()),
            LabelSheet::EditEvery(name) => Some(name.clone()),
            LabelSheet::New { .. } => None,
        };
        let labels = self.nest_labels();
        let none = if self.sheet_folders() {
            t!("labels-no-parent-folder")
        } else {
            t!("labels-no-parent-label")
        };
        let inbox = t!("app-view-inbox").to_string();
        let proton = self.sheet_on_proton();
        let mut rows = if proton {
            Vec::new()
        } else {
            vec![(None, 0, none.to_string())]
        };
        rows.extend(
            nest_choices(&labels, editing.as_deref(), &inbox)
                .into_iter()
                .filter(|(whole, _, _)| !proton || bridge_nest_ok(whole, editing.as_deref()))
                .map(
                    |(whole, depth, own)| match keyboard::Proton::named(&whole) {
                        Some(place) if proton => (Some(whole), depth, proton_shown(place)),
                        _ => (Some(whole), depth, own),
                    },
                ),
        );
        rows
    }

    /// The sheet's "Nest under": the label it goes inside, and, once clicked, every label
    /// it can go inside as a tree (not itself, nor one inside it), to pick from.
    fn nest_under(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let labels = self.nest_labels();
        let labels = labels.as_slice();
        let (none, glyph) = if self.sheet_folders() {
            (t!("labels-no-parent-folder"), "folder")
        } else {
            (t!("labels-no-parent-label"), "tag")
        };
        let picked = self.label_parent.clone();
        // The inbox labels can be kept inside, by its name; one inside it without its part.
        let inbox = t!("app-view-inbox").to_string();
        let holder = keyboard::inbox_holder(labels.iter().map(|l| l.name.as_str()));
        let is_inbox = |name: &str| holder.is_some_and(|h| h.eq_ignore_ascii_case(name));
        // On Proton Mail Bridge, each one is in its Folders or its Labels: by Nimbra's
        // names for them, with no label at the top to pick.
        let proton = self.sheet_on_proton();
        let picked_shown = picked.as_deref().map(|name| {
            if is_inbox(name) {
                inbox.clone()
            } else if let Some((place, rest)) = in_proton(name).filter(|_| proton) {
                match rest {
                    "" => proton_shown(place),
                    rest => format!("{}/{rest}", proton_shown(place)),
                }
            } else {
                let holders = keyboard::Holders {
                    inbox: holder,
                    proton: false,
                };
                keyboard::shown_label(name, holders).to_string()
            }
        });
        let picking = self.label_picking;
        let hover = t.hover;
        let field = div()
            .id("nest-under")
            .map(|d| self.sheet_stop(d, SheetStop::Nest, t, cx))
            // A choice that opens its list: what it is, and the label picked.
            .role(gpui::Role::ComboBox)
            .aria_label(t!("labels-nest-under"))
            .aria_value(picked_shown.clone().unwrap_or_else(|| none.to_string()))
            .aria_expanded(picking)
            .flex()
            .items_center()
            .gap(dp(8.))
            .px(dp(12.))
            .h(dp(34.))
            .rounded(dp(10.))
            .bg(t.hover)
            .border_1()
            .border_color(t.border)
            .cursor_pointer()
            .text_size(dp(13.))
            .child(icon(glyph, 14., t.text3))
            .child(
                div()
                    .flex_1()
                    .min_w(dp(0.))
                    .text_color(if picked.is_some() { t.text } else { t.text3 })
                    .truncate()
                    .child(picked_shown.unwrap_or_else(|| none.to_string())),
            )
            .child(icon(if picking { "up" } else { "down" }, 14., t.text3))
            .on_click(cx.listener(|this, _, _, cx| {
                this.label_picking = !this.label_picking;
                cx.notify();
            }));
        let mut choices: Vec<AnyElement> = Vec::new();
        if picking {
            for (n, (whole, depth, own)) in self.nest_rows().into_iter().enumerate() {
                let chosen = whole == picked;
                choices.push(
                    div()
                        .id(("nest-choice", n))
                        .role(gpui::Role::ListBoxOption)
                        .aria_label(own.clone())
                        .aria_level(depth + 1)
                        .aria_selected(chosen)
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(dp(8.))
                        .pl(dp(10. + 16. * depth as f32))
                        .pr(dp(10.))
                        .h(dp(30.))
                        .rounded(dp(8.))
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover))
                        .text_size(dp(13.))
                        .text_color(if chosen { t.text } else { t.text2 })
                        .child(icon(
                            match whole.as_deref() {
                                Some(name) if is_inbox(name) => "inbox",
                                Some(name) => match in_proton(name).filter(|_| proton) {
                                    Some((keyboard::Proton::Folders, _)) => "folder",
                                    Some((keyboard::Proton::Labels, _)) => "tag",
                                    None => glyph,
                                },
                                None => "x",
                            },
                            14.,
                            t.text3,
                        ))
                        .child(div().flex_1().min_w(dp(0.)).truncate().child(own))
                        .when(chosen, |d| d.child(icon("done", 14., t.violet)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.label_parent = whole.clone();
                            this.label_picking = false;
                            cx.notify();
                        }))
                        .into_any_element(),
                );
            }
        }
        div()
            .flex()
            .flex_col()
            .gap(dp(6.))
            .child(meta(t!("labels-nest-under"), t.text3))
            .child(field)
            .when(picking, |d| {
                d.child(
                    div()
                        .id("nest-choices")
                        .role(gpui::Role::ListBox)
                        .aria_label(t!("labels-nest-under"))
                        .max_h(dp(220.))
                        .overflow_y_scroll()
                        .flex()
                        .flex_col()
                        .p(dp(4.))
                        .rounded(dp(10.))
                        .bg(t.hover)
                        .border_1()
                        .border_color(t.border)
                        .children(choices),
                )
            })
    }

    /// Move to: back to the inbox, into a label (out of the inbox), or to Spam.
    pub(super) fn move_selected(&mut self, target: MoveTarget, cx: &mut Context<Self>) {
        let leaves = inbox_like(self.mailbox) || self.in_shared_inbox();
        match target {
            MoveTarget::Spam => self.remove_targets(mail::Change::Spam, cx),
            MoveTarget::Inbox => self.move_to_inbox(cx),
            MoveTarget::Label(label_id) => {
                // Labels are each account's own: without this it would be archived unlabelled.
                let Some(account) = self.targets_account() else {
                    self.notice = Some(one_account());
                    cx.notify();
                    return;
                };
                if !self.labels_of(&account).iter().any(|l| l.id == label_id) {
                    return;
                }
                let aside = self.aside();
                let rows = self.targets();
                let threads: Vec<String> = rows
                    .iter()
                    .filter_map(|&row| self.mails[row].id.clone())
                    .collect();
                let name = self
                    .labels_of(&account)
                    .iter()
                    .find(|l| l.id == label_id)
                    .map(|l| l.name.clone())
                    .unwrap_or_default();
                // Out of the open folder on a server that keeps each message in one: the
                // rows leave it at once, as out of the inbox.
                let from = self
                    .open_label(&account)
                    .map(str::to_string)
                    .filter(|open| {
                        self.client_for(Some(&account))
                            .is_some_and(|client| client.folders_only())
                            && folders_left(
                                self.labels_of(&account),
                                std::slice::from_ref(open),
                                &label_id,
                            )
                            .contains(open)
                    });
                // The label goes first, and the threads leave after it, so none is
                // archived before it is in the label.
                let after = self.labelled(label_id.clone(), false, cx);
                if let Some(from) = from.filter(|_| !leaves) {
                    let shown = aside == Some(self.selected);
                    for (&row, thread) in rows.iter().zip(&threads) {
                        self.lift_row(row, mail::Change::Archive);
                        let key = (thread.clone(), account.clone());
                        self.moved.insert(key.clone(), label_id.clone());
                        self.left_folder.insert(key, from.clone());
                    }
                    self.history_groups
                        .truncate(self.history_groups.len() - rows.len());
                    self.history_groups.push(rows.len());
                    match aside {
                        Some(_) if shown => self.load_selected(cx),
                        Some(_) => {}
                        None => {
                            self.picked.clear();
                            self.after_removed(cx);
                        }
                    }
                    self.offer_undo(moved_pill(&name, rows.len()), cx);
                    cx.notify();
                } else if leaves {
                    for thread in threads {
                        self.moved
                            .insert((thread, account.clone()), label_id.clone());
                    }
                    // In the queue as the move it is, not as Done.
                    self.jobs.naming = Some(super::queue::Kind::Move {
                        label: label_id.clone(),
                        name,
                    });
                    self.gather_after(Some(after), cx, move |this, cx| match aside {
                        Some(row) => this.remove_thread(row, mail::Change::Archive, cx),
                        None => this.remove_selected(mail::Change::Archive, cx),
                    });
                }
            }
        }
    }

    /// Move to Inbox (from the menu or a drag). Out of a label or Blocked it takes the label
    /// off as well (`leave_label`). Out of Blocked it unblocks the sender too, which needs
    /// the server: offline, it says so instead of moving.
    pub(super) fn move_to_inbox(&mut self, cx: &mut Context<Self>) {
        let leaving = self
            .targets()
            .iter()
            .any(|&index| self.blocked_to_leave(index).is_some());
        if leaving && self.offline {
            self.notice = Some(t!("labels-leaving-offline"));
            cx.notify();
            return;
        }
        self.remove_targets(nimbra_core::listing::to_inbox(self.mailbox), cx);
    }

    /// The Blocked label a move of row `index` to the inbox must take off too, or it would
    /// be put straight back: when the open mailbox is that label or the thread carries it
    /// (`blocking::label_to_leave`, asked of what is in memory rather than the disk).
    pub(super) fn blocked_to_leave(&self, index: usize) -> Option<String> {
        let label = self.blocked_label(index)?;
        let mail = self.mails.get(index)?;
        let from_label = match self.mailbox {
            View::Label(at) => self.labels.get(at).is_some_and(|l| l.id == label),
            _ => false,
        };
        (from_label || mail.labels.contains(&label)).then_some(label)
    }

    /// The label a move of row `index` to the inbox takes off too: Blocked
    /// (`blocked_to_leave`), or the open label, as Gmail's Move to does. On IMAP a label is
    /// a folder: kept, the message would stay there (a copy in the inbox, or no move at all
    /// on servers that keep a message in one folder).
    pub(super) fn label_to_leave(&self, index: usize) -> Option<String> {
        self.blocked_to_leave(index).or_else(|| {
            let mail = self.mails.get(index)?;
            self.open_label(self.account_of(mail)).map(str::to_string)
        })
    }

    /// Moves the thread in row `index`, already taken off the list (`take_out_row`), out of
    /// `label` and into the inbox in one change. Out of Blocked, for good: its sender is
    /// unblocked in the same change (`leave_label_now`), or the inbox would hide it and a
    /// sweep put it back. Undo puts it back in the label (`back_to_label`) and blocks them
    /// again (`block_again`). Refused, it is put back and the error said.
    pub(super) fn leave_label(&mut self, index: usize, label: String, cx: &mut Context<Self>) {
        let (Some(client), Some(id)) = (
            self.client_at(index),
            self.mails.get(index).and_then(|m| m.id.clone()),
        ) else {
            return;
        };
        let account = self.account_of(&self.mails[index]).to_string();
        self.mails[index].labels.retain(|l| *l != label);
        let mail = self.mails[index].clone();
        self.reflect(&account, &mail, mail::Change::Unarchive);
        if let Some(db) = self.db_of(&account) {
            db.relabel_soon(&id, vec!["INBOX".into()], vec![label.clone()]);
        }
        self.shifted.insert(self.mailbox);
        self.left_label
            .insert((id.clone(), account.clone()), (label.clone(), None));
        self.leaving.insert((id.clone(), account.clone()));
        let store = self
            .store_of(&account)
            .filter(|_| self.blocked_label(index).as_ref() == Some(&label));
        let known = mail.sender_address.clone();
        // A plain label's move is written down first and kept for the connection when
        // offline (`going_out`); one out of Blocked needs the server to unblock.
        let mut going = None;
        if store.is_none() {
            let moving = outbox::Action::Relabel {
                add: vec!["INBOX".into()],
                remove: vec![label.clone()],
            };
            match self.going_out(&account, std::slice::from_ref(&id), moving, cx) {
                Some(out) => going = Some(out),
                None => {
                    self.leaving.remove(&(id.clone(), account.clone()));
                    return;
                }
            }
        }
        let working = self.writes.begin();
        cx.spawn(async move |this, cx| {
            let write_down = going.as_ref().map(super::mailbox::Going::write_down);
            let thread = id.clone();
            let leave = label.clone();
            let result = cx
                .background_executor()
                .spawn(async move {
                    let _working = working;
                    if let Some(write_down) = write_down {
                        write_down();
                    }
                    leave_label_now(&*client, store.as_deref(), &thread, &leave, &known)
                })
                .await;
            this.update(cx, |this, cx| {
                this.tally.touch(&account);
                this.leaving.remove(&(id.clone(), account.clone()));
                let kept =
                    going.is_some_and(|going| this.came_back(going, result.as_ref().err(), cx));
                let error = match result {
                    Err(_) if kept => {
                        if !this.left_label.contains_key(&(id.clone(), account.clone())) {
                            this.send_back(&account, id, label, cx);
                        }
                        return;
                    }
                    Ok(unblocked) => {
                        match this.left_label.get_mut(&(id.clone(), account.clone())) {
                            Some(left) => left.1 = unblocked,
                            // Undone while it was on its way: back now, blocked again.
                            None => {
                                this.send_back(&account, id, label, cx);
                                if let Some(address) = unblocked {
                                    this.block_again(&account, address, cx);
                                }
                            }
                        }
                        return;
                    }
                    Err(error) => error,
                };
                // Refused: the kept mail and the list go back as they were.
                this.left_label.remove(&(id.clone(), account.clone()));
                if let Some(db) = this.db_of(&account) {
                    db.relabel_soon(&id, vec![label.clone()], vec!["INBOX".into()]);
                }
                if let Some(row) = this.row_of(&id, &account) {
                    if !this.mails[row].labels.contains(&label) {
                        this.mails[row].labels.push(label);
                    }
                    this.done[row] = false;
                    if let Some(position) = this.history.iter().rposition(|i| *i == row) {
                        this.forget_cleared(position, cx);
                    }
                }
                if error.is::<mail::Offline>() {
                    this.notice = Some(t!("labels-leaving-offline"));
                    cx.notify();
                } else {
                    this.fail(error, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Undo of `leave_label`: back in `label` and out of the inbox, in one change (archived
    /// first and labelled after, an IMAP message would be left in Archive too). A move
    /// still on its way is sent back once it is done, or the two would cross.
    pub(super) fn back_to_label(&mut self, index: usize, label: String, cx: &mut Context<Self>) {
        let Some(id) = self.mails.get(index).and_then(|m| m.id.clone()) else {
            return;
        };
        let account = self.account_of(&self.mails[index]).to_string();
        if !self.mails[index].labels.contains(&label) {
            self.mails[index].labels.push(label.clone());
        }
        let mail = self.mails[index].clone();
        self.reflect(&account, &mail, mail::Change::Archive);
        if let Some(db) = self.db_of(&account) {
            db.relabel_soon(&id, vec![label.clone()], vec!["INBOX".into()]);
        }
        if !self.leaving.contains(&(id.clone(), account.clone())) {
            self.send_back(&account, id, label, cx);
        }
    }

    /// `back_to_label`'s change, on the server.
    fn send_back(&mut self, account: &str, id: String, label: String, cx: &mut Context<Self>) {
        self.relabel_on_server(account, id, label, "INBOX".into(), cx);
    }

    /// Into `add` and out of `remove` in one change, on the server: written down first,
    /// and kept for the connection when offline (`going_out`).
    pub(super) fn relabel_on_server(
        &mut self,
        account: &str,
        id: String,
        add: String,
        remove: String,
        cx: &mut Context<Self>,
    ) {
        let Some(client) = self.client_for(Some(account)) else {
            return;
        };
        let account = account.to_string();
        let back = outbox::Action::Relabel {
            add: vec![add.clone()],
            remove: vec![remove.clone()],
        };
        let Some(going) = self.going_out(&account, std::slice::from_ref(&id), back, cx) else {
            return;
        };
        let working = self.writes.begin();
        cx.spawn(async move |this, cx| {
            let write_down = going.write_down();
            let result = cx
                .background_executor()
                .spawn(async move {
                    let _working = working;
                    write_down();
                    client.relabel(&id, &[&add], &[&remove])
                })
                .await;
            this.update(cx, |this, cx| {
                this.tally.touch(&account);
                if !this.came_back(going, result.as_ref().err(), cx)
                    && let Err(error) = result
                {
                    this.fail(error, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Undo of a move out of Blocked: its sender goes back on the account's block list
    /// (and off the senders unblocked here).
    pub(super) fn block_again(&self, account: &str, address: String, cx: &mut Context<Self>) {
        let Some(store) = self.store_of(account) else {
            return;
        };
        let working = self.writes.begin();
        cx.background_executor()
            .spawn(async move {
                let _working = working;
                if crate::blocking::set(&store, &address, true).is_err() {
                    eprintln!("nimbra: could not save the blocked senders");
                }
            })
            .detach();
    }

    /// The Blocked label of the account the thread in row `index` is from, if it has one.
    fn blocked_label(&self, index: usize) -> Option<String> {
        let account = self.account_of(self.mails.get(index)?);
        self.labels_of(account)
            .iter()
            .find(|l| crate::blocking::is_label(&l.name))
            .map(|l| l.id.clone())
    }

    /// Whether the thread in row `index` is in its account's Blocked label.
    pub(super) fn sender_blocked(&self, index: usize) -> bool {
        let (Some(label), Some(mail)) = (self.blocked_label(index), self.mails.get(index)) else {
            return false;
        };
        mail.labels.contains(&label)
    }

    /// Blocks `from`, one message's sender (its own ⋯), or the open thread's latest sender
    /// when not given; unblocks the latest sender when the thread is in Blocked.
    pub(super) fn toggle_block_from(&mut self, from: Option<mail::Person>, cx: &mut Context<Self>) {
        self.menu = None;
        let index = self.selected;
        let refuse = |this: &mut Self, why: &str, cx: &mut Context<Self>| {
            this.notice = Some(why.to_string().into());
            cx.notify();
        };
        if self.picked.len() >= 2 {
            return refuse(self, &t!("labels-block-one-sender"), cx);
        }
        let Some(mail) = self
            .mails
            .get(index)
            .filter(|_| self.visible().contains(&index))
        else {
            return;
        };
        let whole = from.is_none();
        let from = from
            .or_else(|| crate::data::latest_writer(mail).cloned())
            .unwrap_or_default();
        let address = from.address.trim().to_lowercase();
        if !mail::is_address(&address) {
            return refuse(self, &t!("labels-block-open-first"), cx);
        }
        let latest = whole
            || self
                .message_header_at(0)
                .unwrap_or_default()
                .from
                .address
                .trim()
                .eq_ignore_ascii_case(&address);
        let name = short(from.label(), 40);
        // Each account keeps its own blocked senders and Blocked label: the thread's.
        let account = self.account_of(mail).to_string();
        let (Some(client), Some(store)) = (self.client_at(index), self.store_of(&account)) else {
            return;
        };
        let label = self.blocked_label(index);
        if let Some(label) = label
            .clone()
            .filter(|_| latest && self.sender_blocked(index))
        {
            // Off the list, and the thread out of Blocked into the inbox, in one go.
            if self.offline {
                return refuse(self, &t!("labels-unblock-offline"), cx);
            }
            self.take_out_row(index, mail::Change::Unarchive);
            self.leave_label(index, label, cx);
            self.offer_undo(moved_unblocked(), cx);
            self.open_selected(cx);
            self.notice = Some(t!("labels-unblocked", name = name));
            cx.notify();
            return;
        }
        if let Some(label) = label.clone() {
            self.block_moved(label, &name, cx);
        }
        let meant = Some(self.meant_for(&[index]));
        let had_label = label.is_some();
        let generation = self.account_gen;
        let working = self.writes.begin();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let _working = working;
                    crate::blocking::block(&*client, &store, &address)
                })
                .await;
            this.update(cx, |this, cx| {
                if this.account_gen != generation {
                    return;
                }
                match result {
                    Err(error) => this.fail(error, cx),
                    Ok((label, moved)) => {
                        if !had_label {
                            // Made just now: list it (the shown account's; another's is
                            // listed when it is next refreshed), then move the thread there.
                            if account == this.account_id
                                && !this.labels.iter().any(|l| l.id == label)
                            {
                                let made = mail::Label::new(label.clone(), crate::blocking::LABEL);
                                this.change_labels(|labels| labels.push(made), cx);
                            }
                            if this.still_meant(&meant, cx) {
                                this.block_moved(label, &name, cx);
                            }
                        }
                        if moved > 0 && inbox_like(this.mailbox) && !this.fetching() {
                            this.refresh(cx);
                        }
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// Moves the open thread to Blocked, in its own account (`move_selected` knows only the
    /// shown account's labels). Its Undo also unblocks the sender (`Nimbra::undo_block`);
    /// out of the inbox nothing leaves the list, so nothing to undo.
    fn block_moved(&mut self, label: String, name: &str, cx: &mut Context<Self>) {
        let leaves = inbox_like(self.mailbox);
        let index = self.selected;
        let Some(mail) = self.mails.get(index) else {
            return;
        };
        let Some(thread) = mail.id.clone() else {
            return;
        };
        let account = self.account_of(mail).to_string();
        let after = self.label_row(index, label.clone(), None, cx);
        if leaves {
            // Archived once it is in Blocked, as a move is (`move_selected`).
            self.moved.insert((thread, account), label);
            self.gather_after(Some(after), cx, |this, cx| {
                this.remove_selected(mail::Change::Archive, cx)
            });
            self.offer_undo(t!("labels-blocked", name = name), cx);
        } else {
            self.notice = Some(t!("labels-blocked", name = name));
        }
    }

    /// Puts the label with this id (of the thread's own account) on the thread in that
    /// row, in its account. Shows in the shown account's label mailbox at once. With the
    /// label's name, says "Labelled" once it is done. Over once the server has answered
    /// (at once when nothing was sent, or when a selection's batch sends it: `label_picked`).
    pub(super) fn label_row(
        &mut self,
        index: usize,
        label_id: String,
        labelled: Option<String>,
        cx: &mut Context<Self>,
    ) -> super::mailbox::Over {
        let (end, over) = super::mailbox::over();
        let client = self.client_at(index);
        let Some(mail) = self.mails.get(index) else {
            return over;
        };
        // A server that keeps each message in one folder moves it: out of the others.
        let left = match &client {
            Some(client) if client.folders_only() => folders_left(
                self.labels_of(self.account_of(mail)),
                &mail.labels,
                &label_id,
            ),
            _ => Vec::new(),
        };
        let mail = &mut self.mails[index];
        mail.labels.retain(|l| !left.contains(l));
        // An unread thread in the inbox counts in its labels' unread counts.
        let counted = !mail.labels.contains(&label_id)
            && mail.unread
            && mail.labels.iter().any(|l| l == "INBOX");
        if !mail.labels.contains(&label_id) {
            mail.labels.push(label_id.clone());
        }
        let (Some(client), Some(id)) = (client, mail.id.clone()) else {
            return over;
        };
        let (account, now) = (
            self.account_of(&self.mails[index]).to_string(),
            self.mails[index].clone(),
        );
        if counted {
            self.shift_counts(&account, &[(label_id.clone(), 1, 0)]);
        } else if now.unread && !left.is_empty() {
            // Moved: its unread count goes with it.
            let mut moves: Vec<_> = left.iter().map(|l| (l.clone(), -1, 0)).collect();
            moves.push((label_id.clone(), 1, 0));
            self.shift_counts(&account, &moves);
        }
        if account == self.account_id {
            let at = |label: &str| self.labels.iter().position(|l| l.id == label);
            for position in left.iter().filter_map(|l| at(l)) {
                self.pending.remove(View::Label(position), &account, &id);
            }
            if let Some(position) = at(&label_id) {
                self.pending.add(View::Label(position), &account, &now);
            }
        }
        if let Some(labelling) = &mut self.labelling {
            labelling.push((client, account, id));
            return over;
        }
        let adding = adding(&label_id);
        let Some(going) = self.going_out(&account, std::slice::from_ref(&id), adding, cx) else {
            end.send(()).ok();
            return over;
        };
        let working = self.writes.begin();
        let turn = self.turns.wait(&account);
        cx.spawn(async move |this, cx| {
            let turn = turn.await;
            let write_down = going.write_down();
            let result = cx
                .background_executor()
                .spawn(async move {
                    let _working = working;
                    write_down();
                    client.add_label(&id, &label_id)
                })
                .await;
            drop(turn);
            this.update(cx, |this, cx| {
                let kept = this.came_back(going, result.as_ref().err(), cx);
                match result {
                    Ok(()) => {
                        if let Some(name) = labelled {
                            this.notice = Some(t!("labels-labelled", name = short(&name, 30)));
                            cx.notify();
                        }
                    }
                    Err(_) if kept => {}
                    Err(error) => this.fail(error, cx),
                }
            })
            .ok();
            end.send(()).ok();
        })
        .detach();
        over
    }

    /// Undoing a move to Blocked takes the sender off the list again.
    pub(super) fn undo_block(&mut self, index: usize, label: &str, cx: &mut Context<Self>) {
        let Some(mail) = self.mails.get(index) else {
            return;
        };
        let account = self.account_of(mail);
        let blocked = match self.labels_of(account).iter().find(|l| l.id == label) {
            Some(listed) => crate::blocking::is_label(&listed.name),
            // Not listed yet: the Blocked label that blocking just made in another account
            // (only the shown account's list learns it at once).
            None => true,
        };
        let Some(store) = self.store_of(account).filter(|_| blocked) else {
            return;
        };
        let address =
            crate::data::latest_writer(mail).map_or_else(String::new, |from| from.address.clone());
        let working = self.writes.begin();
        cx.background_executor()
            .spawn(async move {
                let _working = working;
                if crate::blocking::set(&store, &address, false).is_err() {
                    eprintln!("nimbra: could not save the blocked senders");
                }
            })
            .detach();
    }

    /// Moves what blocked senders left in an account's inbox (while Nimbra was closed),
    /// learning the senders already in its Blocked label the first time.
    pub(super) fn sweep_blocked(&mut self, account: String, cx: &mut Context<Self>) {
        let (Some(client), Some(store)) =
            (self.client_for(Some(&account)), self.store_of(&account))
        else {
            return;
        };
        let generation = self.account_gen;
        let working = self.writes.begin();
        cx.spawn(async move |this, cx| {
            let moved = cx
                .background_executor()
                .spawn(async move {
                    let _working = working;
                    crate::blocking::sweep(&*client, &store)
                })
                .await;
            if moved > 0 {
                this.update(cx, |this, cx| {
                    if this.account_gen == generation
                        && inbox_like(this.mailbox)
                        && !this.fetching()
                    {
                        this.refresh(cx);
                    }
                })
                .ok();
            }
        })
        .detach();
    }

    /// `apply_label` on every picked thread: each shows it at once, and the server is told
    /// a batch of each account's threads at a time (`relabel_many`), not a request each.
    /// Over once every batch has its answer.
    pub(super) fn label_picked(
        &mut self,
        label_id: String,
        say: bool,
        cx: &mut Context<Self>,
    ) -> super::mailbox::Over {
        let (over, done) = super::mailbox::over();
        let selected = self.selected;
        let targets = self.targets();
        let picked = std::mem::take(&mut self.picked);
        let outer = self.labelling.replace(Vec::new());
        let mut name = None;
        for index in targets {
            self.selected = index;
            name = name.or_else(|| {
                self.labels_of(self.account_of(&self.mails[index]))
                    .iter()
                    .find(|l| l.id == label_id)
                    .map(|l| l.name.clone())
            });
            if name.is_some() {
                // Sent with the batches below, which `done` waits for.
                drop(self.label_row(index, label_id.clone(), None, cx));
            }
        }
        let sends = std::mem::replace(&mut self.labelling, outer).unwrap_or_default();
        self.selected = selected;
        self.picked = picked;
        cx.notify();
        // Each account's threads, in batches.
        let mut batches: Vec<(Arc<mail::Client>, String, Vec<String>)> = Vec::new();
        for (client, account, id) in sends {
            match batches.last_mut() {
                Some((_, last, ids)) if *last == account && ids.len() < super::mailbox::BATCH => {
                    ids.push(id)
                }
                _ => batches.push((client, account, vec![id])),
            }
        }
        let waits: Vec<_> = batches
            .into_iter()
            .filter_map(|(client, account, ids)| {
                let going = self.going_out(&account, &ids, adding(&label_id), cx)?;
                let working = self.writes.begin();
                let turn = self.turns.wait(&account);
                let label_id = label_id.clone();
                Some(cx.spawn(async move |this, cx| {
                    let turn = turn.await;
                    let write_down = going.write_down();
                    let failed = cx
                        .background_executor()
                        .spawn(async move {
                            let _working = working;
                            write_down();
                            client
                                .relabel_many(&ids, &[&label_id], &[])
                                .into_iter()
                                .find_map(Result::err)
                        })
                        .await;
                    drop(turn);
                    let result = failed.map_or(Ok(()), Err);
                    let kept = this.update(cx, |this, cx| {
                        this.came_back(going, result.as_ref().err(), cx)
                    });
                    result.err().filter(|_| !matches!(kept, Ok(true)))
                }))
            })
            .collect();
        cx.spawn(async move |this, cx| {
            let mut failed = None;
            for wait in waits {
                if let Some(error) = wait.await {
                    failed.get_or_insert(error);
                }
            }
            this.update(cx, |this, cx| match failed {
                // Once for the selection, not for each thread.
                Some(error) => this.fail(error, cx),
                None => {
                    if let Some(name) = name.filter(|_| say) {
                        this.notice = Some(t!("labels-labelled", name = short(&name, 30)));
                        cx.notify();
                    }
                }
            })
            .ok();
            over.send(()).ok();
        })
        .detach();
        done
    }

    /// Adds a label of the open thread's own account to it (to each picked one).
    pub(super) fn apply_label(&mut self, label_id: String, cx: &mut Context<Self>) {
        // Nothing waits for it here: a move (`move_selected`) does.
        drop(self.labelled(label_id, true, cx));
    }

    /// `apply_label`, over once the server has the label on every thread (`gather_after`).
    /// `say`: "Labelled" once it is done (a move's Undo pill says it instead).
    pub(super) fn labelled(
        &mut self,
        label_id: String,
        say: bool,
        cx: &mut Context<Self>,
    ) -> super::mailbox::Over {
        self.menu = None;
        let aside = self.aside();
        if aside.is_none() && self.picked.len() >= 2 {
            return self.label_picked(label_id, say, cx);
        }
        let index = aside.unwrap_or(self.selected);
        let Some(name) = self.mails.get(index).and_then(|mail| {
            self.labels_of(self.account_of(mail))
                .iter()
                .find(|l| l.id == label_id)
                .map(|l| l.name.clone())
        }) else {
            return super::mailbox::over().1;
        };
        let over = self.label_row(index, label_id, say.then_some(name), cx);
        cx.notify();
        over
    }
}

/// The folders of `labels` that a thread with labels `on` leaves as it goes into `target`,
/// on a server that keeps each message in one folder (`Provider::folders_only`). None into
/// a Proton Mail Bridge label or an IMAP tag, which sit beside the message's folder
/// (`keyboard::is_tag`), nor out of one.
fn folders_left(labels: &[mail::Label], on: &[String], target: &str) -> Vec<String> {
    let folder = |l: &mail::Label| !keyboard::is_tag(l);
    if !labels.iter().any(|l| l.id == target && folder(l)) {
        return Vec::new();
    }
    labels
        .iter()
        .filter(|l| l.id != target && folder(l) && on.contains(&l.id))
        .map(|l| l.id.clone())
        .collect()
}

/// The Undo pill after `n` threads are moved into the label `name`.
pub(super) fn moved_pill(name: &str, n: usize) -> SharedString {
    let name = moved_name(name);
    if n == 1 {
        t!("labels-moved", name = name)
    } else {
        t!("queue-done-moved", n = n, name = name)
    }
}

/// Putting this label on a thread, as it waits for the server (`Nimbra::going_out`).
fn adding(label_id: &str) -> outbox::Action {
    outbox::Action::Relabel {
        add: vec![label_id.to_string()],
        remove: Vec::new(),
    }
}

/// A label's whole name as the Undo pill after a drop says it: without the inbox or Proton
/// Mail Bridge's Folders or Labels it is kept in, as the sidebar shows it, and from its end
/// when long, so its own name always shows.
fn moved_name(name: &str) -> SharedString {
    let name = keyboard::inside_inbox(name)
        .or_else(|| {
            in_proton(name)
                .map(|(_, rest)| rest)
                .filter(|rest| !rest.is_empty())
        })
        .unwrap_or(name);
    let count = name.chars().count();
    if count <= 40 {
        return name.to_string().into();
    }
    let end: String = name.chars().skip(count - 39).collect();
    format!("…{end}").into()
}

/// The Undo pill after a move out of Blocked, which unblocks the sender too.
pub(super) fn moved_unblocked() -> SharedString {
    t!("labels-moved-unblocked")
}

/// Who a thread is blocked by (`blocking::blocks`): the sender of its latest message that
/// is not the user's own, bare and lowercase.
fn their_address(thread: &mail::Summary) -> Option<String> {
    let own = |index: usize| {
        thread
            .message_labels
            .get(index)
            .is_some_and(|labels| labels.iter().any(|l| l == "SENT" || l == "DRAFT"))
    };
    thread
        .senders
        .iter()
        .enumerate()
        .rev()
        .find(|(index, _)| !own(*index))
        .map(|(_, sender)| mail::address_of(sender).trim().to_lowercase())
        .filter(|address| mail::is_address(address))
}

/// Moves `thread` out of `label` into the inbox in one change. Out of Blocked (`store`
/// given), then unblocks its sender (`their_address`; `known`, the list row's sender, when the thread
/// cannot be read): off the block list, and on the senders unblocked here, so a sweep never
/// learns them again from their other mail still in Blocked. That holds for a thread in
/// Blocked by its label alone too. What `blocking::unblock` does, in the other order: a
/// move that fails (offline) leaves the list as it was. The address unblocked, if any.
/// Blocking (network).
pub(super) fn leave_label_now(
    client: &mail::Client,
    store: Option<&crate::store::Store>,
    thread: &str,
    label: &str,
    known: &str,
) -> anyhow::Result<Option<String>> {
    let address = store.and_then(|_| {
        client
            .summary(thread, false)
            .ok()
            .and_then(|summary| their_address(&summary))
            .or_else(|| {
                let known = mail::address_of(known).trim().to_lowercase();
                mail::is_address(&known).then_some(known)
            })
    });
    client.relabel(thread, &["INBOX"], &[label])?;
    let (Some(store), Some(address)) = (store, address) else {
        return Ok(None);
    };
    Ok(crate::blocking::set(store, &address, false)?.then_some(address))
}

/// Labels are each account's own, so one goes on one account's threads at a time.
/// The shared mailbox a thread with labels `on` is in (`mail::Shared::group`), by its
/// account's `labels`; `None` for the account's own mail.
pub(super) fn shared_group_of<'a>(labels: &'a [mail::Label], on: &[String]) -> Option<&'a str> {
    labels
        .iter()
        .filter(|label| on.contains(&label.id))
        .find_map(|label| label.shared.as_ref())
        .map(|shared| shared.group.as_str())
}

/// Those of `labels` mail in the shared mailbox `group` (`shared_group_of`) can be moved to
/// or labelled with: that mailbox's folders, or for the account's own mail its own labels.
/// Mail does not move between the account's own and a shared mailbox, nor between two.
pub(super) fn in_scope(labels: &[mail::Label], group: Option<&str>) -> Vec<mail::Label> {
    labels
        .iter()
        .filter(|label| label.shared.as_ref().map(|s| s.group.as_str()) == group)
        .cloned()
        .collect()
}

/// A shared mailbox's Inbox or Spam: Move to offers it once, as the Inbox and Spam it has
/// for every mailbox (`MoveTarget::Inbox`, `MoveTarget::Spam`), which act within the
/// shared mailbox the mail is in.
pub(super) fn moved_to_as_built_in(label: &mail::Label) -> bool {
    matches!(
        label.shared.as_ref().and_then(|shared| shared.role),
        Some(keyboard::Role::Inbox | keyboard::Role::Spam)
    )
}

/// Whether the Labels and Move to menus offer a new label for mail whose labels in reach
/// are `labels` (`Nimbra::target_labels`): not for a shared mailbox's mail, as a new label
/// is the account's own, out of its reach.
pub(super) fn offers_new_label(labels: &[mail::Label]) -> bool {
    !labels.iter().any(|label| label.shared.is_some())
}

pub(super) fn one_account() -> SharedString {
    t!("labels-one-account")
}

use nimbra_core::listing::{label_order, same_labels};

/// The label a label is inside, as the sidebar's tree has it (the nearest of `names` its
/// name starts with, then "/"), and its own part of the name; none and the whole name at
/// the top. `names` may hold the inbox labels are kept inside (`with_holders`), matched in
/// any case, as IMAP's INBOX is.
pub(super) fn parent_of(name: &str, names: &[&str]) -> (Option<String>, String) {
    let mut path = name;
    while let Some((head, _)) = path.rsplit_once('/') {
        if listed(names, head) {
            return (Some(head.to_string()), name[head.len() + 1..].to_string());
        }
        path = head;
    }
    (None, name.to_string())
}

/// Whether `head` is one of `names`; the inbox in any case.
fn listed(names: &[&str], head: &str) -> bool {
    names.iter().any(|name| {
        *name == head
            || (!head.contains('/')
                && head.eq_ignore_ascii_case("INBOX")
                && name.eq_ignore_ascii_case("INBOX"))
    })
}

/// Labels' names, with the inbox when labels are kept inside it ("INBOX/Work",
/// `keyboard::inbox_holder`), and Proton Mail Bridge's Folders and Labels on Bridge
/// (`proton`, `keyboard::on_bridge`): a label can be inside those, as inside a label.
pub(super) fn with_holders(mut names: Vec<&str>, proton: bool) -> Vec<&str> {
    if let Some(holder) = keyboard::inbox_holder(names.iter().copied()) {
        names.push(holder);
    }
    if proton {
        names.extend(keyboard::Proton::BOTH.map(keyboard::Proton::holder));
    }
    names
}

/// Which of Proton Mail Bridge's Folders and Labels `name` is, or is in, and the rest of
/// its name there (empty for that one itself).
pub(super) fn in_proton(name: &str) -> Option<(keyboard::Proton, &str)> {
    keyboard::Proton::named(name)
        .map(|place| (place, ""))
        .or_else(|| keyboard::Proton::part(name))
}

/// Proton Mail Bridge's Folders or Labels, by the name Nimbra gives it.
pub(super) fn proton_shown(place: keyboard::Proton) -> String {
    match place {
        keyboard::Proton::Folders => t!("labels-proton-folders"),
        keyboard::Proton::Labels => t!("labels-proton-labels"),
    }
    .to_string()
}

/// On Proton Mail Bridge, whether the sheet can nest a label under `whole`: never under
/// one of Bridge's labels (they do not nest), and an edited one only where it is, a folder
/// in Folders and a label in Labels (Bridge does not turn one into the other).
pub(super) fn bridge_nest_ok(whole: &str, editing: Option<&str>) -> bool {
    let Some((place, rest)) = in_proton(whole) else {
        return false;
    };
    if place == keyboard::Proton::Labels && !rest.is_empty() {
        return false;
    }
    match editing.and_then(in_proton) {
        Some((own, _)) => own == place,
        None => true,
    }
}

/// Every label one can go inside, as a tree: each with its whole name, how far in it is,
/// and its own part of the name. Not `editing` itself, nor the labels inside it. When
/// labels are kept inside the inbox, the inbox comes first, named `inbox`, with them
/// under it: a label can go inside it too.
fn nest_choices(
    labels: &[mail::Label],
    editing: Option<&str>,
    inbox: &str,
) -> Vec<(String, usize, String)> {
    let inside =
        |name: &str| editing.is_some_and(|e| name == e || name.starts_with(&format!("{e}/")));
    let all: Vec<&str> = labels.iter().map(|l| l.name.as_str()).collect();
    let holder = keyboard::inbox_holder(all.iter().copied());
    let mut names: Vec<&str> = with_holders(all, keyboard::on_bridge(labels))
        .into_iter()
        .filter(|name| !inside(name))
        .collect();
    // As the sidebar lists them: the inbox's first, a parent just before the labels
    // inside it.
    let in_inbox = |name: &str| holder.is_some() && keyboard::inside_inbox(name).is_some();
    names.sort_by_key(|name| {
        (
            !(Some(*name) == holder || in_inbox(name)),
            label_order(name),
        )
    });
    names.dedup();
    names
        .iter()
        .map(|name| {
            let mut depth = 0;
            let mut path = *name;
            while let Some((head, _)) = path.rsplit_once('/') {
                if listed(&names, head) {
                    depth += 1;
                }
                path = head;
            }
            let own = if Some(*name) == holder {
                inbox.to_string()
            } else {
                parent_of(name, &names).1
            };
            (name.to_string(), depth, own)
        })
        .collect()
}

/// A label of the Label and Move to menus' tree (`pick_tree`).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct PickLabel {
    /// Its place in the account's labels, which is its item in the menu.
    pub(super) item: usize,
    /// How far in: 0 at the top.
    pub(super) depth: usize,
    /// Its own part of the name, as the sidebar's tree shows it.
    pub(super) own: String,
    /// Its whole name as shown: one inside the inbox with the inbox's name in place of
    /// the server's ("Inbox/Work" for "INBOX/Work").
    pub(super) whole: String,
    /// The labels it is under (their items), the top one first.
    pub(super) above: Vec<usize>,
    /// Labels are under it.
    pub(super) parent: bool,
    /// Kept inside the inbox (or Proton Mail Bridge's Folders or Labels), at the top of its
    /// branch: the menu says so after its name, as that is not a label to pick.
    pub(super) inbox: bool,
    /// Another name the search finds it by (a language's English name); empty for labels.
    pub(super) also: String,
}

/// An account's labels as a tree, as the sidebar has them: each parent just before the
/// labels inside it. Those kept inside the inbox come first, at the top (the inbox, named
/// `inbox`, is not one to pick). Proton Mail Bridge's are at the top too, without Bridge's
/// Folders or Labels (not ones to pick either).
pub(super) fn pick_tree(labels: &[mail::Label], inbox: &str) -> Vec<PickLabel> {
    let holder = keyboard::inbox_holder(labels.iter().map(|l| l.name.as_str()));
    let proton = keyboard::on_bridge(labels);
    let mut tree: Vec<PickLabel> = Vec::new();
    for (whole, depth, own) in nest_choices(labels, None, inbox) {
        let Some(item) = labels.iter().position(|l| l.name == whole) else {
            continue;
        };
        // Inside the inbox, or Proton Mail Bridge's Folders or Labels: that one's name as
        // shown, and the rest of its own.
        let under_inbox = holder
            .and(keyboard::inside_inbox(&whole))
            .map(|rest| (inbox.to_string(), rest.to_string()))
            .or_else(|| {
                keyboard::Proton::part(&whole)
                    .filter(|_| proton)
                    .map(|(place, rest)| (proton_shown(place), rest.to_string()))
            });
        let depth = depth - usize::from(under_inbox.is_some());
        let parent = tree.iter().rposition(|l| l.depth + 1 == depth);
        let above = match parent.filter(|_| depth > 0) {
            Some(at) => {
                tree[at].parent = true;
                [tree[at].above.as_slice(), &[tree[at].item]].concat()
            }
            None => Vec::new(),
        };
        tree.push(PickLabel {
            item,
            depth,
            own,
            whole: match &under_inbox {
                Some((holder, rest)) => format!("{holder}/{rest}"),
                None => whole,
            },
            above,
            parent: false,
            inbox: under_inbox.is_some() && depth == 0,
            also: String::new(),
        });
    }
    tree
}

/// The rows of `tree` the menu shows: those not under a folded label (not in `open`), or,
/// while searching, every label whose whole name has `query` in it.
pub(super) fn pick_rows<'a>(
    tree: &'a [PickLabel],
    open: &std::collections::HashSet<usize>,
    query: &str,
) -> Vec<&'a PickLabel> {
    let query = search_fold(query);
    tree.iter()
        .filter(|l| {
            if query.is_empty() {
                l.above.iter().all(|a| open.contains(a))
            } else {
                search_fold(&l.whole).contains(&query)
                    || (!l.also.is_empty() && search_fold(&l.also).contains(&query))
            }
        })
        .collect()
}

/// `text` as the pickers' search compares it: trimmed, lowercase, without accents
/// ("Français" is found by "francais").
pub(super) fn search_fold(text: &str) -> String {
    use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
    text.trim()
        .nfd()
        .filter(|c| !is_combining_mark(*c))
        .collect::<String>()
        .to_lowercase()
}

/// `name` once `old` is `new`: itself or a label inside it, moved along; `None` for any
/// other.
pub(super) fn renamed_path(name: &str, old: &str, new: &str) -> Option<String> {
    if name == old {
        Some(new.to_string())
    } else {
        name.strip_prefix(old)
            .filter(|rest| rest.starts_with('/'))
            .map(|rest| format!("{new}{rest}"))
    }
}

/// `Nimbra::needs_listing_labels`: no labels known, and for a JMAP account (`kind`) none
/// asked for this session (`asked`).
fn listing_wants_labels(none_known: bool, kind: Option<AccountKind>, asked: bool) -> bool {
    none_known && (kind != Some(AccountKind::Jmap) || !asked)
}

#[cfg(test)]
mod listing_labels_tests {
    use super::*;

    #[test]
    fn the_undo_pill_names_a_dropped_folder_as_the_sidebar_does() {
        assert_eq!(moved_name("Tech/Bank").as_ref(), "Tech/Bank");
        assert_eq!(moved_name("INBOX/Work/Old").as_ref(), "Work/Old");
        assert_eq!(moved_name("Folders/Clients").as_ref(), "Clients");
        // Long, it keeps its end: the folder's own name.
        let long = format!("{}/Receipts", "Archive".repeat(8));
        let shown = moved_name(&long);
        assert!(
            shown.starts_with('…') && shown.ends_with("/Receipts"),
            "{shown}"
        );
        assert_eq!(shown.chars().count(), 40);
    }

    #[test]
    fn a_listing_asks_for_labels_only_while_none_are_known() {
        for kind in [
            Some(AccountKind::Gmail),
            Some(AccountKind::Microsoft),
            Some(AccountKind::Imap),
            Some(AccountKind::Jmap),
            None,
        ] {
            assert!(listing_wants_labels(true, kind, false), "{kind:?}");
            assert!(!listing_wants_labels(false, kind, false), "{kind:?}");
            assert!(!listing_wants_labels(false, kind, true), "{kind:?}");
        }
    }

    #[test]
    fn a_jmap_account_with_no_folders_is_not_asked_at_every_check() {
        assert!(!listing_wants_labels(true, Some(AccountKind::Jmap), true));
        // The others have labels or folders of their own: asked until some come.
        for kind in [
            AccountKind::Gmail,
            AccountKind::Microsoft,
            AccountKind::Imap,
        ] {
            assert!(listing_wants_labels(true, Some(kind), true), "{kind:?}");
        }
    }
}

#[cfg(test)]
mod blocked_tests {
    use super::*;
    use nimbra_core::testing::Fake;

    fn labels(names: &[&str]) -> Vec<mail::Label> {
        names
            .iter()
            .enumerate()
            .map(|(i, name)| mail::Label::new(format!("Label_{i}"), *name))
            .collect()
    }

    #[test]
    fn mail_moves_and_is_labelled_only_within_its_own_mailbox() {
        let in_group = |id: &str, name: &str, group: &str, role| mail::Label {
            shared: Some(mail::Shared {
                group: group.into(),
                name: group.into(),
                role,
            }),
            ..mail::Label::new(id, name)
        };
        let all = vec![
            mail::Label::new("L1", "Work"),
            in_group("S1", "Inbox", "shared/team", Some(keyboard::Role::Inbox)),
            in_group("S2", "Projects", "shared/team", None),
            in_group("B1", "INBOX", "Other Users/bob", None),
            mail::Label::new("L2", "Travel"),
        ];
        let ids = |labels: Vec<mail::Label>| -> Vec<String> {
            labels.into_iter().map(|l| l.id).collect()
        };
        let on = |ids: &[&str]| -> Vec<String> { ids.iter().map(|id| id.to_string()).collect() };
        // The account's own mail: its own labels, none of a shared mailbox's.
        let own = shared_group_of(&all, &on(&["INBOX", "L1"]));
        assert_eq!(own, None);
        assert_eq!(ids(in_scope(&all, own)), ["L1", "L2"]);
        // A shared mailbox's: that mailbox's folders alone.
        let team = shared_group_of(&all, &on(&[mail::SHARED, "S1"]));
        assert_eq!(team, Some("shared/team"));
        assert_eq!(ids(in_scope(&all, team)), ["S1", "S2"]);
        let bob = shared_group_of(&all, &on(&[mail::SHARED, "B1"]));
        assert_eq!(ids(in_scope(&all, bob)), ["B1"]);
    }

    #[test]
    fn into_a_folder_is_out_of_the_others_when_a_message_is_in_one() {
        let mut all = labels(&["Ideas", "Holding", "Clients"]);
        all.push(mail::Label {
            proton: Some(keyboard::Proton::Labels),
            ..mail::Label::new("Tag", "Labels/Todo")
        });
        let on = |ids: &[&str]| -> Vec<String> { ids.iter().map(|id| id.to_string()).collect() };
        // Moved on from Ideas to Holding, offline: Ideas is not kept as well.
        let on_both = on(&["Label_0", "Tag", "UNREAD"]);
        assert_eq!(folders_left(&all, &on_both, "Label_1"), ["Label_0"]);
        // A Bridge label sits beside the folder: nothing is left for it.
        assert!(folders_left(&all, &on_both, "Tag").is_empty());
        assert!(folders_left(&all, &on(&["INBOX"]), "Label_1").is_empty());
    }

    #[test]
    fn the_menus_list_labels_as_a_tree_that_folds_and_searches() {
        let all = labels(&[
            "Travel",
            "Finance/Investing",
            "Finance",
            "Finance/Investing/UBS",
        ]);
        let tree = pick_tree(&all, "Inbox");
        let names = |rows: Vec<&PickLabel>| -> Vec<String> {
            rows.iter()
                .map(|l| format!("{}{}", "-".repeat(l.depth), l.own))
                .collect()
        };
        assert_eq!(
            names(tree.iter().collect()),
            ["Finance", "-Investing", "--UBS", "Travel"]
        );
        assert_eq!(tree[1].above, [2]);
        assert_eq!(tree[2].above, [2, 1]);
        assert!(tree[0].parent && tree[1].parent && !tree[2].parent && !tree[3].parent);
        let mut open = std::collections::HashSet::new();
        assert_eq!(names(pick_rows(&tree, &open, "")), ["Finance", "Travel"]);
        open.insert(2);
        assert_eq!(
            names(pick_rows(&tree, &open, "")),
            ["Finance", "-Investing", "Travel"]
        );
        let found: Vec<&str> = pick_rows(&tree, &open, " invest")
            .iter()
            .map(|l| l.whole.as_str())
            .collect();
        assert_eq!(found, ["Finance/Investing", "Finance/Investing/UBS"]);
    }

    #[test]
    fn a_label_is_inside_the_nearest_label_its_name_starts_with() {
        let names = ["Finance", "Finance/Investing/Bonds", "Travel/2026"];
        assert_eq!(
            parent_of("Finance/Investing/Bonds", &names),
            (Some("Finance".into()), "Investing/Bonds".into())
        );
        // Travel is not a label: at the top, with its whole name.
        assert_eq!(
            parent_of("Travel/2026", &names),
            (None, "Travel/2026".into())
        );
        assert_eq!(parent_of("Finance", &names), (None, "Finance".into()));
    }

    #[test]
    fn a_label_goes_inside_any_label_but_itself_and_those_inside_it() {
        let all = labels(&[
            "Travel",
            "Finance/Taxes",
            "Finance",
            "Finance Old",
            "Finance/Investing",
            "Finance/Investing/Bonds",
        ]);
        let tree: Vec<(String, usize, String)> = nest_choices(&all, None, "Inbox");
        let shown: Vec<(usize, &str)> = tree.iter().map(|(_, d, own)| (*d, own.as_str())).collect();
        // A parent right before the labels inside it, even before "Finance Old".
        assert_eq!(
            shown,
            [
                (0, "Finance"),
                (1, "Investing"),
                (2, "Bonds"),
                (1, "Taxes"),
                (0, "Finance Old"),
                (0, "Travel"),
            ]
        );
        let editing: Vec<String> = nest_choices(&all, Some("Finance/Investing"), "Inbox")
            .into_iter()
            .map(|(whole, _, _)| whole)
            .collect();
        assert_eq!(
            editing,
            ["Finance", "Finance/Taxes", "Finance Old", "Travel"]
        );
    }

    #[test]
    fn labels_inside_the_inbox_go_under_it_in_the_sheet_and_the_menus() {
        let all = labels(&[
            "Work",
            "INBOX/Work/Sub",
            "Archive",
            "INBOX/Work",
            "INBOX/Receipts",
        ]);
        // The sheet: the inbox first, a label can go inside it, as inside a label.
        let tree = nest_choices(&all, None, "Inbox");
        let shown: Vec<(&str, usize, &str)> = tree
            .iter()
            .map(|(whole, d, own)| (whole.as_str(), *d, own.as_str()))
            .collect();
        assert_eq!(
            shown,
            [
                ("INBOX", 0, "Inbox"),
                ("INBOX/Receipts", 1, "Receipts"),
                ("INBOX/Work", 1, "Work"),
                ("INBOX/Work/Sub", 2, "Sub"),
                ("Archive", 0, "Archive"),
                ("Work", 0, "Work"),
            ]
        );
        // Editing one: the inbox is the label it is in, its own name the rest, so saved
        // as it is it keeps its whole name.
        let names = with_holders(all.iter().map(|l| l.name.as_str()).collect(), false);
        assert_eq!(
            parent_of("INBOX/Work", &names),
            (Some("INBOX".into()), "Work".into())
        );
        assert_eq!(
            parent_of("INBOX/Work/Sub", &names),
            (Some("INBOX/Work".into()), "Sub".into())
        );
        assert_eq!(
            parent_of("Inbox/Receipts", &names).0.as_deref(),
            Some("Inbox")
        );
        // A label named INBOX: the inbox is not added, the label is the parent.
        let named = labels(&["INBOX", "INBOX/Work"]);
        let names = with_holders(named.iter().map(|l| l.name.as_str()).collect(), false);
        assert_eq!(names, ["INBOX", "INBOX/Work"]);
        assert_eq!(
            nest_choices(&named, None, "Inbox")
                .into_iter()
                .map(|(_, d, own)| (d, own))
                .collect::<Vec<_>>(),
            [(0, "INBOX".to_string()), (1, "Work".to_string())]
        );

        // The menus: the inbox is not a label to pick, so its labels are at the top, first,
        // marked as the inbox's, and found by "inbox" too.
        let tree = pick_tree(&all, "Inbox");
        let rows: Vec<(usize, &str, &str, bool)> = tree
            .iter()
            .map(|l| (l.depth, l.own.as_str(), l.whole.as_str(), l.inbox))
            .collect();
        assert_eq!(
            rows,
            [
                (0, "Receipts", "Inbox/Receipts", true),
                (0, "Work", "Inbox/Work", true),
                (1, "Sub", "Inbox/Work/Sub", false),
                (0, "Archive", "Archive", false),
                (0, "Work", "Work", false),
            ]
        );
        assert_eq!(tree[1].item, 3);
        assert_eq!(tree[2].above, [3]);
        assert!(tree[1].parent);
        let open = std::collections::HashSet::new();
        assert_eq!(pick_rows(&tree, &open, "inbox").len(), 3);
    }

    #[test]
    fn on_proton_bridge_labels_do_not_nest_and_keep_their_place() {
        // A new one: in Folders or any folder, or in Labels, never inside a label.
        assert!(bridge_nest_ok("Folders", None));
        assert!(bridge_nest_ok("Folders/Work", None));
        assert!(bridge_nest_ok("Labels", None));
        assert!(!bridge_nest_ok("Labels/Todo", None));
        assert!(!bridge_nest_ok("All Mail", None));
        // An edited folder stays among the folders, and a label in Labels.
        assert!(bridge_nest_ok("Folders/Work", Some("Folders/Plans")));
        assert!(!bridge_nest_ok("Labels", Some("Folders/Plans")));
        assert!(bridge_nest_ok("Labels", Some("Labels/Todo")));
        assert!(!bridge_nest_ok("Folders", Some("Labels/Todo")));
    }

    #[test]
    fn proton_bridge_labels_go_in_its_folders_or_labels_in_the_sheet_and_the_menus() {
        // As the engine lists them on Bridge: each with its place.
        let all: Vec<mail::Label> = labels(&[
            "Labels/Todo",
            "Folders/Work",
            "Folders/Work/Clients",
            "Folders/Receipts",
        ])
        .into_iter()
        .map(|label| mail::Label {
            proton: keyboard::Proton::part(&label.name).map(|(place, _)| place),
            ..label
        })
        .collect();
        // The sheet: Bridge's Folders and Labels are what a label is nested under.
        let names = with_holders(all.iter().map(|l| l.name.as_str()).collect(), true);
        assert!(names.ends_with(&["Folders", "Labels"]));
        assert_eq!(
            parent_of("Folders/Work/Clients", &names),
            (Some("Folders/Work".into()), "Clients".into())
        );
        assert_eq!(
            parent_of("Labels/Todo", &names),
            (Some("Labels".into()), "Todo".into())
        );
        assert_eq!(
            nest_choices(&all, None, "Inbox"),
            [
                ("Folders".to_string(), 0, "Folders".to_string()),
                ("Folders/Receipts".into(), 1, "Receipts".into()),
                ("Folders/Work".into(), 1, "Work".into()),
                ("Folders/Work/Clients".into(), 2, "Clients".into()),
                ("Labels".into(), 0, "Labels".into()),
                ("Labels/Todo".into(), 1, "Todo".into()),
            ]
        );
        // Not when editing one: it is not inside itself.
        assert!(
            nest_choices(&all, Some("Folders/Work"), "Inbox")
                .iter()
                .all(|(whole, ..)| !whole.starts_with("Folders/Work"))
        );

        // The menus: at the top without Bridge's part, marked as its Folders' or Labels'.
        let folders = proton_shown(keyboard::Proton::Folders);
        let tags = proton_shown(keyboard::Proton::Labels);
        let tree = pick_tree(&all, "Inbox");
        let rows: Vec<(usize, &str, &str, bool)> = tree
            .iter()
            .map(|l| (l.depth, l.own.as_str(), l.whole.as_str(), l.inbox))
            .collect();
        assert_eq!(
            rows,
            [
                (0, "Receipts", &*format!("{folders}/Receipts"), true),
                (0, "Work", &*format!("{folders}/Work"), true),
                (1, "Clients", &*format!("{folders}/Work/Clients"), false),
                (0, "Todo", &*format!("{tags}/Todo"), true),
            ]
        );
        assert_eq!(tree[2].above, [tree[1].item]);
        assert!(tree[1].parent);

        // Elsewhere (the engine gives no place) a folder named Folders is one like any.
        let plain = labels(&["Folders", "Folders/Work"]);
        let names = with_holders(plain.iter().map(|l| l.name.as_str()).collect(), false);
        assert_eq!(names, ["Folders", "Folders/Work"]);
        let named_only = labels(&["Folders/Work", "Labels/Todo"]);
        assert!(pick_tree(&named_only, "Inbox").iter().all(|l| !l.inbox));
        let rows: Vec<(usize, String)> = pick_tree(&plain, "Inbox")
            .into_iter()
            .map(|l| (l.depth, l.own))
            .collect();
        assert_eq!(rows, [(0, "Folders".to_string()), (1, "Work".to_string())]);
    }

    #[test]
    fn a_label_and_those_inside_it_take_the_new_path() {
        assert_eq!(
            renamed_path("Finance", "Finance", "Money/Finance").as_deref(),
            Some("Money/Finance")
        );
        assert_eq!(
            renamed_path("Finance/Investing/Bonds", "Finance", "Money").as_deref(),
            Some("Money/Investing/Bonds")
        );
        assert_eq!(renamed_path("Finance Old/Keep", "Finance", "Money"), None);
        assert_eq!(renamed_path("Travel", "Finance", "Money"), None);
    }

    /// A thread from `sender` in the Blocked label (out of the inbox), at `at`.
    fn blocked_thread(fake: &Fake, id: &str, sender: &str, label: &str, at: i64) {
        let mut thread = Fake::thread(id, &[label], at);
        thread.senders = vec![sender.into()];
        thread.sender_address = sender.into();
        fake.add(thread);
    }

    fn listed_in_inbox(client: &mail::Client, store: &crate::store::Store, id: &str) -> bool {
        let summary = client.summary(id, false).unwrap();
        let mut rows = vec![crate::data::Row::from_summary(summary)];
        super::super::mailbox::screened(Some(store), View::Inbox, &mut rows);
        rows.len() == 1
    }

    #[test]
    fn moved_to_inbox_from_blocked_it_stays_there() {
        let fake = Fake::new("me@example.com");
        let client: Arc<mail::Client> = fake.clone();
        let blocked = client.create_label(crate::blocking::LABEL).unwrap().id;
        blocked_thread(&fake, "t", "spam@ads.example", &blocked, 20);
        // Older mail of theirs is still in Blocked: a sweep would learn them from it.
        blocked_thread(&fake, "old", "spam@ads.example", &blocked, 10);
        let store = crate::store::Store::temp();
        assert!(crate::blocking::set(&store, "spam@ads.example", true).unwrap());
        assert_eq!(crate::blocking::sweep(&*client, &store), 0);

        let unblocked = leave_label_now(&*client, Some(&store), "t", &blocked, "").unwrap();
        assert_eq!(unblocked.as_deref(), Some("spam@ads.example"));
        let labels = fake.labels_of("t");
        assert!(labels.contains(&"INBOX".to_string()));
        assert!(!labels.contains(&blocked));
        // Not dropped from the inbox, and a sweep leaves it there.
        assert!(listed_in_inbox(&*client, &store, "t"));
        assert_eq!(crate::blocking::sweep(&*client, &store), 0);
        assert!(fake.labels_of("t").contains(&"INBOX".to_string()));
        assert!(listed_in_inbox(&*client, &store, "t"));
        assert!(
            !crate::blocking::load(&store)
                .senders
                .contains(&"spam@ads.example".to_string())
        );

        // Undo blocks them again.
        assert!(crate::blocking::set(&store, "spam@ads.example", true).unwrap());
        assert!(!listed_in_inbox(&*client, &store, "t"));
    }

    #[test]
    fn a_thread_in_blocked_by_its_label_alone_is_not_learnt_back() {
        let fake = Fake::new("me@example.com");
        let client: Arc<mail::Client> = fake.clone();
        let blocked = client.create_label(crate::blocking::LABEL).unwrap().id;
        blocked_thread(&fake, "t", "news@shop.example", &blocked, 20);
        blocked_thread(&fake, "old", "news@shop.example", &blocked, 10);
        let store = crate::store::Store::temp();
        // Not on the list: blocked by the label.
        assert!(crate::blocking::load(&store).senders.is_empty());

        let unblocked = leave_label_now(&*client, Some(&store), "t", &blocked, "").unwrap();
        assert_eq!(unblocked.as_deref(), Some("news@shop.example"));
        assert!(!fake.labels_of("t").contains(&blocked));
        // The first sweep learns the label's senders, but not one unblocked here.
        assert_eq!(crate::blocking::sweep(&*client, &store), 0);
        assert!(crate::blocking::load(&store).senders.is_empty());
        assert!(listed_in_inbox(&*client, &store, "t"));
    }

    #[test]
    fn moved_to_inbox_from_a_label_it_leaves_the_label() {
        let fake = Fake::new("me@example.com");
        let client: Arc<mail::Client> = fake.clone();
        let projects = client.create_label("Projects").unwrap().id;
        blocked_thread(&fake, "t", "ana@example.com", &projects, 20);

        let unblocked = leave_label_now(&*client, None, "t", &projects, "").unwrap();
        assert_eq!(unblocked, None);
        let labels = fake.labels_of("t");
        assert!(labels.contains(&"INBOX".to_string()));
        assert!(!labels.contains(&projects));
    }

    #[test]
    fn offline_nothing_moves() {
        let fake = Fake::new("me@example.com");
        let client: Arc<mail::Client> = fake.clone();
        let blocked = client.create_label(crate::blocking::LABEL).unwrap().id;
        blocked_thread(&fake, "t", "spam@ads.example", &blocked, 20);
        let store = crate::store::Store::temp();
        assert!(crate::blocking::set(&store, "spam@ads.example", true).unwrap());
        fake.offline
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let result = leave_label_now(&*client, Some(&store), "t", &blocked, "spam@ads.example");
        assert!(result.is_err_and(|e| e.is::<mail::Offline>()));
        assert!(fake.labels_of("t").contains(&blocked));
        // Still blocked, as it was.
        let list = crate::blocking::load(&store);
        assert!(list.senders.contains(&"spam@ads.example".to_string()));
        assert!(list.unblocked.is_empty());
    }
}

#[cfg(test)]
mod moved_folder_tests {
    use super::*;

    #[test]
    fn a_moved_folder_keeps_its_place_and_those_inside_it_go_along() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = app_tests::open(&mut app);
        // As IMAP has them: a folder's id is its name.
        let folder = |name: &str| mail::Label::new(format!("folder:{name}"), name);
        nimbra.update(cx, |nimbra, cx| {
            let account = nimbra.account_id.clone();
            let key = format!("labels:{account}");
            nimbra.labels = ["Bank", "Bank/2026", "Tech"].map(folder).to_vec();
            let order = ["folder:Tech", "folder:Bank/2026", "folder:Bank"];
            let order = order.map(String::from).to_vec();
            nimbra
                .settings
                .sidebar_order
                .insert(key.clone(), order.clone());
            let every = vec!["tech".into(), "bank".into(), "bank/2026".into()];
            nimbra
                .settings
                .sidebar_order
                .insert("labels:every".into(), every);

            let listed = ["Tech", "Tech/Bank", "Tech/Bank/2026"].map(folder).to_vec();
            nimbra.put_listed_labels(&account, listed, "Bank", "Tech/Bank", cx);
            assert_eq!(
                nimbra.settings.sidebar_order[&key],
                ["folder:Tech", "folder:Tech/Bank/2026", "folder:Tech/Bank"]
            );
            assert_eq!(
                nimbra.settings.sidebar_order["labels:every"],
                ["tech", "tech/bank", "tech/bank/2026"]
            );

            // And back, as Undo has it.
            let listed = ["Bank", "Bank/2026", "Tech"].map(folder).to_vec();
            nimbra.put_listed_labels(&account, listed, "Tech/Bank", "Bank", cx);
            assert_eq!(nimbra.settings.sidebar_order[&key], order);
        });
    }
}

actions!(
    label_sheet,
    [
        /// Tab on a control of the label sheet: the next one.
        SheetNext,
        /// Shift-Tab: the one before.
        SheetPrev,
        /// ← or ↑ on a row of choices (accounts, colours, Nest under): the choice before.
        SheetBack,
        /// → or ↓: the next choice.
        SheetOn,
    ]
);

/// The label sheet's keys, on its controls (`SheetStop`): Tab and Shift-Tab go through
/// them, the arrows through a row's choices; Return or Space press a button (GPUI clicks a
/// focused element on either), and open or close Nest under's list.
pub(crate) fn sheet_bindings() -> Vec<gpui::KeyBinding> {
    let stop = Some("LabelSheetStop");
    vec![
        gpui::KeyBinding::new("tab", SheetNext, stop),
        gpui::KeyBinding::new("shift-tab", SheetPrev, stop),
        gpui::KeyBinding::new("left", SheetBack, stop),
        gpui::KeyBinding::new("up", SheetBack, stop),
        gpui::KeyBinding::new("right", SheetOn, stop),
        gpui::KeyBinding::new("down", SheetOn, stop),
    ]
}

/// A place the keyboard can be in the label sheet, in the order Tab goes.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) enum SheetStop {
    Name,
    /// The accounts' row (a label made from All inboxes): one stop, ← → pick.
    Accounts,
    /// Nest under: ↑ ↓ pick the label it goes in, Return or Space open or close its list.
    Nest,
    /// The colours: one stop, ← → pick.
    Color,
    Cancel,
    Create,
}

/// The sheet's controls' focus handles, made once each.
#[derive(Default)]
pub(super) struct SheetStops {
    handles: std::cell::RefCell<HashMap<SheetStop, gpui::FocusHandle>>,
}

impl SheetStops {
    pub(super) fn handle(&self, stop: SheetStop, cx: &App) -> gpui::FocusHandle {
        self.handles
            .borrow_mut()
            .entry(stop)
            .or_insert_with(|| cx.focus_handle())
            .clone()
    }
}

impl Nimbra {
    /// The sheet's places, in Tab order, as it shows them now.
    fn sheet_order(&self) -> Vec<SheetStop> {
        [
            (SheetStop::Name, true),
            (SheetStop::Accounts, self.label_account.is_some()),
            (SheetStop::Nest, !self.sheet_tag()),
            (SheetStop::Color, true),
            (SheetStop::Cancel, true),
            (SheetStop::Create, true),
        ]
        .into_iter()
        .filter_map(|(stop, shown)| shown.then_some(stop))
        .collect()
    }

    /// Tab (`by` 1) or Shift-Tab from `from`: the keys to the sheet's next place, round.
    pub(super) fn sheet_step(&mut self, from: SheetStop, by: isize, cx: &mut Context<Self>) {
        let order = self.sheet_order();
        let at = order.iter().position(|s| *s == from).unwrap_or(0) as isize;
        let to = order[(at + by).rem_euclid(order.len() as isize) as usize];
        self.label_picking = false;
        crate::ui::set_keyboard_focus(true);
        self.pending_focus = match to {
            SheetStop::Name => self.new_label.as_ref().map(|i| i.read(cx).focus_handle(cx)),
            stop => Some(self.label_stops.handle(stop, cx)),
        };
        cx.notify();
    }

    /// `el` as the sheet's place `stop`: focusable, the focus ring round it once a key moved
    /// there (`keyboard_menus::focus_ring`), Tab and the arrows on it.
    fn sheet_stop(
        &self,
        el: Stateful<Div>,
        stop: SheetStop,
        t: &Theme,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let focus = self.label_stops.handle(stop, cx);
        // The controls' corners: the colours' and accounts' rows are rounder.
        let radius = match stop {
            SheetStop::Accounts | SheetStop::Color => 13.,
            _ => 10.,
        };
        el.track_focus(&focus)
            .key_context("LabelSheetStop")
            .child(super::keyboard_menus::focus_ring(
                focus.clone(),
                radius,
                t.focus,
            ))
            .on_action(cx.listener(move |this, _: &SheetNext, _, cx| this.sheet_step(stop, 1, cx)))
            .on_action(cx.listener(move |this, _: &SheetPrev, _, cx| this.sheet_step(stop, -1, cx)))
            .on_action(
                cx.listener(move |this, _: &SheetBack, _, cx| this.sheet_arrow(stop, -1, cx)),
            )
            .on_action(cx.listener(move |this, _: &SheetOn, _, cx| this.sheet_arrow(stop, 1, cx)))
    }

    /// An arrow on the sheet's `stop`: the choice `by` along (accounts, colours, the label
    /// to nest it under), picked as a click on it picks it.
    pub(super) fn sheet_arrow(&mut self, stop: SheetStop, by: isize, cx: &mut Context<Self>) {
        let along = |at: Option<usize>, n: usize| -> Option<usize> {
            let at = at.map_or(if by > 0 { -1 } else { n as isize }, |a| a as isize);
            let to = at + by;
            (0..n as isize).contains(&to).then_some(to as usize)
        };
        match stop {
            SheetStop::Color => {
                let colors: Vec<Option<&str>> = std::iter::once(None)
                    .chain(
                        nimbra_core::label_colors::PALETTE
                            .iter()
                            .map(|(_, c)| Some(*c)),
                    )
                    .collect();
                let at = colors
                    .iter()
                    .position(|c| *c == self.label_color.as_deref());
                if let Some(to) = along(at, colors.len()) {
                    self.label_color = colors[to].map(str::to_string);
                    cx.notify();
                }
            }
            SheetStop::Accounts => {
                let picks: Vec<LabelAccounts> = std::iter::once(LabelAccounts::Every)
                    .chain(
                        self.settings
                            .space_accounts()
                            .map(|a| LabelAccounts::One(a.id.clone())),
                    )
                    .collect();
                let at = picks
                    .iter()
                    .position(|p| Some(p) == self.label_account.as_ref());
                if let Some(to) = along(at, picks.len()) {
                    self.pick_label_account(picks[to].clone(), cx);
                }
            }
            SheetStop::Nest => {
                let rows = self.nest_rows();
                let at = rows
                    .iter()
                    .position(|(whole, ..)| *whole == self.label_parent);
                // Its list shows while the arrows go through it.
                self.label_picking = true;
                if let Some(to) = along(at, rows.len()) {
                    self.label_parent = rows[to].0.clone();
                }
                cx.notify();
            }
            SheetStop::Name | SheetStop::Cancel | SheetStop::Create => {}
        }
    }
}
