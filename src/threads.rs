//! What you do to a thread: done, trash, star, read and unread, snooze, delete for ever, and
//! undoing it. Also picking several threads to act on at once.

use super::*;
use crate::outbox;

// A thread put away until later, kept with its account: the engine's, as both apps keep it.
pub(super) use nimbra_core::snooze::Snooze;

/// One choice in the snooze menu.
#[derive(Clone)]
pub(super) struct SnoozeChoice {
    pub(super) icon: &'static str,
    pub(super) label: String,
    pub(super) hint: String,
    pub(super) until_ms: i64,
    pub(super) no_reply: bool,
}

impl Nimbra {
    /// The thread left the undo history by itself (back with a newer message, or Gmail
    /// refused the change).
    pub(super) fn forget_cleared(&mut self, position: usize, cx: &mut Context<Self>) {
        // The Undo pill is for the last one: it must not undo the one before instead.
        if position + 1 == self.history.len() {
            self.close_undo(cx);
        }
        crate::listing::forget(&mut self.history, &mut self.history_groups, position);
    }

    /// Asks to empty the Trash or Spam of the sidebar's `view` (its right-click menu): the
    /// account shown's, or every account's under All inboxes.
    pub(super) fn ask_empty_bin(&mut self, view: View, cx: &mut Context<Self>) {
        let Some(bin) = mail::Bin::of_view(view) else {
            return;
        };
        let accounts: Vec<String> = if view.is_every() {
            self.every_accounts(view)
                .into_iter()
                .map(|(account, _, _)| account)
                .collect()
        } else if self.connection.is_some() {
            vec![self.account_id.clone()]
        } else {
            Vec::new()
        };
        if accounts.is_empty() {
            return;
        }
        self.confirm = Some(Ask::EmptyBin(bin, accounts));
        cx.notify();
    }

    /// Empties Trash or Spam for good in these accounts (after a yes), each through its own
    /// connection: every message in it, not only the rows listed. If the account shown's
    /// Gmail sign-in cannot delete yet, asks to give Nimbra that permission first; another
    /// account's is opened to do that. What one account could not delete stays there.
    pub(super) fn empty_bin(
        &mut self,
        bin: mail::Bin,
        accounts: Vec<String>,
        cx: &mut Context<Self>,
    ) {
        // Each account's written down first, and kept for the connection when offline
        // (`going_out`).
        let empty = outbox::Action::Empty(bin);
        let mut goings = Vec::new();
        let mut clients: Vec<(String, Arc<mail::Client>)> = Vec::new();
        let mut queued = false;
        for account in &accounts {
            let Some(client) = self.client_for(Some(account)) else {
                continue;
            };
            match self.going_out(account, &[String::new()], empty.clone(), cx) {
                Some(going) => goings.push(going),
                None => {
                    queued = true;
                    continue;
                }
            }
            clients.push((account.clone(), client));
        }
        if clients.is_empty() && !queued {
            return;
        }
        let name = bin_name(bin);
        // Shown: out of the list now, as nothing in it stays.
        if mail::Bin::of_view(self.mailbox) == Some(bin) {
            for index in rows_of_accounts(&self.mails, &accounts, &self.account_id) {
                self.done[index] = true;
            }
            self.picked.clear();
            let visible = self.visible();
            select_listed(&mut self.selected, &visible);
            self.load_selected(cx);
        }
        // All waiting for the connection: emptied once it is back.
        if clients.is_empty() {
            cx.notify();
            return;
        }
        self.notice = Some(t!("actions-emptying", name = &name));
        cx.notify();
        let working = self.writes.begin();
        cx.spawn(async move |this, cx| {
            let write_down: Vec<_> = goings
                .iter()
                .map(super::mailbox::Going::write_down)
                .collect();
            let result = cx
                .background_executor()
                .spawn(async move {
                    let _working = working;
                    write_down.into_iter().for_each(|write| write());
                    empty_each(&clients, |client| client.empty_bin(bin))
                })
                .await;
            this.update(cx, |this, cx| {
                let failed = result.as_ref().err().map(|(_, a, e)| (a.as_str(), e));
                if this.all_came_back(goings, failed, cx) {
                    // Emptied once the connection is back.
                    this.notice = None;
                    cx.notify();
                    return;
                }
                // What the server has now (or, after a failure, what is still there).
                this.refresh(cx);
                match result {
                    Ok(0) => this.notice = Some(t!("actions-empty-already", name = &name)),
                    Ok(deleted) => {
                        this.notice = Some(t!("actions-emptied", n = deleted, name = &name));
                    }
                    Err((_, account, error)) => {
                        if !error.is::<gmail::NeedsFullAccess>() {
                            this.fail(
                                error.context(t!("actions-empty-failed", name = &name).to_string()),
                                cx,
                            );
                        } else if account == this.account_id {
                            this.notice = None;
                            this.confirm = Some(Ask::GrantFullAccess(Granted::Empty(bin)));
                        } else {
                            let email = this.email_of(&account).unwrap_or_default();
                            this.notice = Some(t!(
                                "actions-empty-other-account",
                                name = &name,
                                email = &email
                            ));
                        }
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The threads in these rows, by (thread id, account), for `delete_forever`.
    pub(super) fn delete_keys(&self, rows: &[usize]) -> Vec<(String, String)> {
        rows.iter()
            .filter_map(|i| {
                let mail = self.mails.get(*i)?;
                Some((mail.id.clone()?, self.account_of(mail).to_string()))
            })
            .collect()
    }

    /// Deletes threads for good (after a yes), each through its own account (every
    /// account's Trash mixes them). If the account shown's sign-in cannot do that yet, asks
    /// to give Nimbra that permission first; another account's is opened to do that.
    pub(super) fn delete_forever(&mut self, ids: Vec<(String, String)>, cx: &mut Context<Self>) {
        let by_account = group_by_account(&ids, |account| self.client_for(Some(account)));
        if by_account.is_empty() {
            return;
        }
        let ids = grouped(ids, &by_account);
        // Out of the list now; there is no undo for this. Kept out of it (`pending`) until
        // a listing no longer has them: one made while the server deletes them still does.
        for index in rows_listing(&self.mails, &ids, &self.account_id) {
            self.done[index] = true;
        }
        let view = self.mailbox;
        for (id, account) in &ids {
            self.pending.remove(view, account, id);
        }
        // Asked from a message window, it need not be what is picked or shown here.
        let visible = self.visible();
        settle_after_done(&self.done, &mut self.picked, &mut self.selected, &visible);
        self.load_selected(cx);
        cx.notify();
        // Each account's written down first, and kept for the connection when offline
        // (`going_out`).
        let mut goings = Vec::new();
        let mut sending = Vec::new();
        for (account, client, list) in by_account {
            if let Some(going) = self.going_out(&account, &list, outbox::Action::Delete, cx) {
                goings.push(going);
                sending.push((account, client, list));
            }
        }
        let working = self.writes.begin();
        cx.spawn(async move |this, cx| {
            let write_down: Vec<_> = goings
                .iter()
                .map(super::mailbox::Going::write_down)
                .collect();
            let all = ids.len();
            let result = cx
                .background_executor()
                .spawn(async move {
                    let _working = working;
                    write_down.into_iter().for_each(|write| write());
                    delete_each(&sending, |client, id| client.delete_thread(id))
                })
                .await;
            this.update(cx, |this, cx| {
                let failed = result.as_ref().err().map(|(_, a, e)| (a.as_str(), e));
                let result = match this.all_came_back(goings, failed, cx) {
                    // Deleted once the connection is back: out of the lists here now.
                    true => Ok(all),
                    false => result,
                };
                match result {
                    Ok(deleted) => {
                        this.notice = Some(t!("actions-deleted-forever", n = deleted));
                        for (id, account) in &ids {
                            this.forget_kept(account, id, cx);
                        }
                        this.persist(cx);
                    }
                    Err((_, account, error)) => {
                        // Put back what was not deleted.
                        for (id, account) in &ids {
                            this.pending.forget(view, account, id);
                        }
                        this.refresh(cx);
                        if !error.is::<gmail::NeedsFullAccess>() {
                            this.fail(error, cx);
                        } else if account == this.account_id {
                            let shown: Vec<(String, String)> =
                                ids.into_iter().filter(|(_, a)| *a == account).collect();
                            this.confirm = Some(Ask::GrantFullAccess(Granted::Delete(shown)));
                        } else {
                            let email = this.email_of(&account).unwrap_or_default();
                            this.notice = Some(t!("actions-delete-other-account", email = &email));
                        }
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// A click on a row: plain opens it, a double-click opens it in its own window; ⌘ adds or
    /// removes it from the picked rows; Shift picks everything from the open row to this one.
    pub(super) fn click_row(
        &mut self,
        i: usize,
        modifiers: gpui::Modifiers,
        clicks: usize,
        cx: &mut Context<Self>,
    ) {
        // A draft being saved does not open until its save is answered.
        if self.mails.get(i).is_some_and(|m| self.draft_saving(m)) {
            return;
        }
        // A row chosen: a thread asked for earlier does not take over when it is listed.
        self.open_when_listed = None;
        // A row open on its swipe buttons shuts.
        self.close_swipe(cx);
        if clicks >= 2 && !modifiers.platform && !modifiers.shift && !modifiers.control {
            self.picked.clear();
            self.open(i);
            self.open_selected(cx);
            // A draft opens to be written, in a window of its own; any other thread to be
            // read there.
            if self.mailbox.base() == View::Drafts && !self.is_demo() {
                self.open_draft(i, true, cx);
            } else {
                self.open_message_window(i, cx);
            }
            return;
        }
        if modifiers.platform || modifiers.control {
            // Beside the reader, the open thread is picked with it; with no split, none is.
            if self.picked.is_empty() && !self.aimless() && self.visible().contains(&self.selected)
            {
                self.picked.insert(self.selected);
            }
            self.toggle_pick(i, cx);
        } else if modifiers.shift {
            if self.aimless() {
                return self.toggle_pick(i, cx);
            }
            let visible = self.visible();
            let (Some(a), Some(b)) = (
                visible.iter().position(|x| *x == self.selected),
                visible.iter().position(|x| *x == i),
            ) else {
                return;
            };
            // Added to those already picked, as a checkbox adds one.
            self.picked
                .extend(visible[a.min(b)..=a.max(b)].iter().copied());
        } else {
            self.picked.clear();
            self.list_cursor = false;
            self.open(i);
            self.open_selected(cx);
            self.show_list(false, cx);
        }
        cx.notify();
    }

    /// A row in or out of the picked ones (its checkbox, or ⌘-click). The last picked is
    /// where Shift-click picks on from, and one left picked is the thread the keys and the
    /// reader take.
    pub(super) fn toggle_pick(&mut self, i: usize, cx: &mut Context<Self>) {
        if self.picked.insert(i) {
            self.selected = i;
        } else {
            self.picked.remove(&i);
        }
        self.pick_end = None;
        if let [only] = self.picked.iter().copied().collect::<Vec<_>>()[..] {
            self.selected = only;
        }
        if self.picked.len() == 1 {
            self.load_selected(cx);
        }
        cx.notify();
    }

    /// None picked any more: the reader shows the last one picked, which may not have been
    /// read yet.
    pub(super) fn clear_picked(&mut self, cx: &mut Context<Self>) {
        self.picked.clear();
        self.load_selected(cx);
        cx.notify();
    }

    /// No thread is aimed at, and none is picked: with no split, no row is lit; beside the
    /// reader, none has been opened since the mailbox showed (`reader_idle`).
    pub(super) fn aimless(&self) -> bool {
        self.picked.is_empty()
            && if self.list_fills() {
                !self.list_cursor
            } else {
                self.reader_idle
            }
    }

    /// With Space opens the next unread on, no thread is aimed at, so a row is lit for Space
    /// instead (`space_start`).
    pub(super) fn space_lights(&self) -> bool {
        self.settings.space_next_unread && self.aimless()
    }

    /// With Space opens the next unread on and no thread aimed at, the first unread one
    /// listed: its row is lit, unopened, for Space to open.
    pub(super) fn space_start(&self) -> Option<usize> {
        if !self.space_lights() {
            return None;
        }
        self.space_start_in(&self.list_slots(&self.visible()))
    }

    /// `space_start` among `slots`, the list as shown: the list builds them each frame
    /// anyway, so it is found from them rather than listed again.
    pub(super) fn space_start_in(&self, slots: &[super::list::Slot]) -> Option<usize> {
        if !self.space_lights() {
            return None;
        }
        slots.iter().find_map(|slot| match *slot {
            super::list::Slot::Row(i) if self.mails[i].unread => Some(i),
            _ => None,
        })
    }

    /// Beside the list, the reader shows its idle pane: no thread is open in it.
    pub(super) fn reader_waits(&self) -> bool {
        !self.list_fills() && self.aimless()
    }

    /// A key that acts on the thread under the cursor, while none is aimed at, lights the
    /// row it would act on (as J does) instead. Whether the key goes on.
    pub(super) fn aim(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.aimless() {
            return true;
        }
        // The row already lit for Space (`space_start`), else the top one beside the reader.
        let start = self.space_start();
        if let Some(start) = start {
            self.selected = start;
        }
        self.list_cursor = true;
        self.reveal_row.set(true);
        // Beside the reader, the thread opens, so what a key acts on is seen first.
        if !self.list_fills()
            && let Some(row) = start.or_else(|| self.visible().first().copied())
        {
            self.selected = row;
            self.open_selected(cx);
        }
        cx.notify();
        false
    }

    /// Takes every picked thread out of the list at once; one Undo brings them all back.
    pub(super) fn remove_picked(&mut self, change: mail::Change, cx: &mut Context<Self>) {
        let targets = self.targets();
        if targets.is_empty() {
            return;
        }
        let unblocks = change == mail::Change::Unarchive
            && targets
                .iter()
                .any(|&index| self.blocked_to_leave(index).is_some());
        // Sent together, a batch at a time, not a request each (`gather`).
        self.gather(cx, |this, cx| {
            for &index in &targets {
                this.recount(index, change);
                this.done[index] = true;
                this.history.push(index);
                if let Some(key) = this.undo_key(index) {
                    this.removed_by.insert(key, change);
                }
                this.sync(index, change, true, cx);
            }
        });
        self.history_groups.push(targets.len());
        self.undo_in_place = None;
        self.undo_nested = None;
        self.picked.clear();
        self.selected = self.visible().first().copied().unwrap_or(0);
        self.after_removed(cx);
        // With how many, as one Undo brings them all back.
        let n = targets.len();
        let did = match change {
            mail::Change::Trash if self.mailbox.base() == View::Drafts => {
                t!("actions-removed-many-discarded", n = n)
            }
            mail::Change::Trash => t!("actions-removed-many-trash", n = n),
            mail::Change::Unarchive | mail::Change::NotSpam => {
                t!("actions-removed-many-inbox", n = n)
            }
            mail::Change::Spam => t!("actions-removed-many-spam", n = n),
            mail::Change::Untrash => t!("actions-removed-many-restored", n = n),
            _ => t!("actions-removed-many-done", n = n),
        };
        self.offer_undo(
            if unblocks {
                super::labels::moved_unblocked().to_string()
            } else {
                did.to_string()
            },
            cx,
        );
        cx.notify();
    }

    /// The times offered when snoozing (`snooze::menu_times`), as the menu shows them.
    pub(super) fn snooze_choices() -> Vec<SnoozeChoice> {
        use nimbra_core::snooze::MenuTime;
        let label = |when: chrono::DateTime<chrono::Local>| {
            crate::when::local(when, crate::when::WEEKDAY_DAY_TIME)
        };
        nimbra_core::snooze::menu_times(chrono::Local::now())
            .into_iter()
            .map(|(kind, when)| {
                let (icon, name) = match kind {
                    MenuTime::LaterToday => ("clock", t!("actions-snooze-later-today")),
                    MenuTime::InThreeHours => ("clock", t!("actions-snooze-in-three-hours")),
                    MenuTime::TomorrowMorning => ("clock", t!("actions-snooze-tomorrow-morning")),
                    MenuTime::ThisWeekend => ("calendar", t!("actions-snooze-this-weekend")),
                    MenuTime::NextWeek => ("calendar", t!("actions-snooze-next-week")),
                    MenuTime::NoReplyInThreeDays => {
                        ("bell", t!("actions-snooze-no-reply-three-days"))
                    }
                    MenuTime::NoReplyInAWeek => ("bell", t!("actions-snooze-no-reply-week")),
                };
                SnoozeChoice {
                    icon,
                    label: name.to_string(),
                    hint: label(when),
                    until_ms: when.timestamp_millis(),
                    no_reply: kind.no_reply(),
                }
            })
            .collect()
    }

    /// Snoozes the open (or picked) threads: out of the inbox now, back at the chosen time,
    /// unread and with a notification. A reminder only comes back if nobody has replied.
    /// Each is kept with its own account (a thread snoozed from All inboxes may be another's).
    pub(super) fn snooze(&mut self, choice: SnoozeChoice, cx: &mut Context<Self>) {
        if self.connection.is_some() && self.store.is_none() {
            // It would leave the Inbox with nothing to bring it back.
            self.say_failure(crate::app::store_unavailable());
            cx.notify();
            return;
        }
        // A message listed on its own is snoozed with its conversation: waking reads and
        // brings back a conversation (`snooze::wake`), so the conversation's other
        // messages listed here go with it, and its snooze is the conversation's.
        let targets = self.with_their_conversations(self.targets());
        if targets.len() >= 2 {
            self.picked = targets.iter().copied().collect();
        }
        let mut new: Vec<(String, Snooze)> = Vec::new();
        for &index in &targets {
            let mail = &self.mails[index];
            let Some(id) = mail.id.as_deref() else {
                continue;
            };
            let account = self.account_of(mail).to_string();
            let thread = mail::thread_of_row(id);
            if new
                .iter()
                .any(|(a, s)| *a == account && s.thread_id == thread)
            {
                continue;
            }
            let mut row = mail.row.clone();
            row.id = Some(thread.to_string());
            row.message = None;
            new.push((account, Snooze::new(&row, choice.until_ms, choice.no_reply)));
        }
        let owners: std::collections::BTreeSet<String> =
            new.iter().map(|(owner, _)| owner.clone()).collect();
        for owner in owners {
            let theirs: Vec<Snooze> = new
                .iter()
                .filter(|(o, _)| *o == owner)
                .map(|(_, snooze)| snooze.clone())
                .collect();
            // Its own account's list, or the shown one's until that one's store is open
            // (`refile_snoozes` moves it there then).
            let keeper = self.keeper_of(&owner);
            let kept_by = keeper.clone();
            self.change_snoozed_in(&keeper, move |list| put_owned(list, &kept_by, &theirs));
        }
        self.watch_schedule(cx);
        let said = if choice.no_reply {
            t!("actions-snoozed-reminder", when = &choice.hint).to_string()
        } else {
            t!("actions-snoozed-until", when = &choice.hint).to_string()
        };
        if inbox_like(self.mailbox) {
            self.remove_selected(mail::Change::Archive, cx);
            // It left the inbox by being snoozed, not marked done: the Undo pill says so,
            // and Undo cancels the snooze.
            self.offer_undo(said, cx);
            cx.notify();
            return;
        } else {
            let resnoozed = matches!(self.mailbox.base(), View::Snoozed | View::Reminders);
            let mut in_place = Vec::new();
            for &index in &targets {
                // Snoozed from another mailbox: it still leaves the inbox, and stays listed
                // here, its inbox's unread count going down at once as Done's does.
                let inbox = self.mails[index].labels.iter().any(|l| l == "INBOX");
                if inbox {
                    self.recount(index, mail::Change::Archive);
                    self.mails[index].labels.retain(|l| l != "INBOX");
                    self.sync(index, mail::Change::Archive, false, cx);
                }
                if !resnoozed && let Some(id) = self.mails[index].id.clone() {
                    in_place.push(InPlace {
                        account: self.account_of(&self.mails[index]).to_string(),
                        id,
                        inbox,
                        mail: self.mails[index].clone(),
                    });
                }
                // Snoozed again from Snoozed or Reminders: the new time, or off to the other.
                if matches!(self.mailbox.base(), View::Snoozed | View::Reminders) {
                    if (self.mailbox.base() == View::Reminders) == choice.no_reply {
                        self.mails[index].time = snooze_time(choice.until_ms);
                    } else {
                        self.done[index] = true;
                    }
                }
            }
            self.picked.clear();
            if self.done.get(self.selected) == Some(&true) {
                self.selected = self.visible().first().copied().unwrap_or(0);
                self.open_selected(cx);
            }
            // Undo cancels the snooze and puts back in the inbox what was there.
            if !in_place.is_empty() {
                self.undo_in_place = Some(in_place);
                self.undo_nested = None;
                self.offer_undo(said, cx);
                cx.notify();
                return;
            }
        }
        self.notice = Some(t!("actions-snoozed-notice", said = &said));
        cx.notify();
    }

    /// Undo for threads snoozed where they stay listed (`undo_in_place`): the snooze is
    /// cancelled, and each that was in its inbox goes back there.
    fn undo_snooze_in_place(&mut self, list: Vec<InPlace>, cx: &mut Context<Self>) {
        let threads: Vec<(String, String)> = list
            .iter()
            .map(|t| (t.account.clone(), mail::thread_of_row(&t.id).to_string()))
            .collect();
        self.forget_snoozes_of(&threads);
        self.watch_schedule(cx);
        for thread in list.into_iter().filter(|t| t.inbox) {
            let row = self.mails.iter().position(|m| {
                m.id.as_deref() == Some(thread.id.as_str()) && self.account_of(m) == thread.account
            });
            match row {
                Some(index) => {
                    if !self.mails[index].labels.iter().any(|l| l == "INBOX") {
                        self.recount(index, mail::Change::Unarchive);
                        self.mails[index].labels.push("INBOX".into());
                    }
                    self.sync(index, mail::Change::Unarchive, false, cx);
                }
                None => {
                    self.change_unlisted(
                        &thread.mail,
                        &thread.account,
                        mail::Change::Unarchive,
                        cx,
                    );
                }
            }
        }
        cx.notify();
    }

    /// Changes the snoozed list here and in the store, each as it is: saving this copy
    /// could undo what a background check just took out.
    fn change_snoozed(&mut self, change: impl Fn(&mut Vec<Snooze>) + Send + Sync + 'static) {
        change(&mut self.snoozed);
        if let Some(store) = &self.store {
            drop(store.update_soon(nimbra_core::snooze::LIST, move |kept| change(kept)));
        }
    }

    /// Whose list keeps `account`'s snoozes: its own, once its store is open; until then
    /// the shown account's, which brings them back all the same (each snooze names its
    /// account), and `refile_snoozes` moves them to their own list once that is open.
    pub(super) fn keeper_of(&self, account: &str) -> String {
        if account == self.account_id || self.other_stores.contains_key(account) {
            account.to_string()
        } else {
            self.account_id.clone()
        }
    }

    /// The same for the list `keeper` keeps: the shown account's as above, another's in its
    /// own store.
    fn change_snoozed_in(
        &mut self,
        keeper: &str,
        change: impl Fn(&mut Vec<Snooze>) + Send + Sync + 'static,
    ) {
        if keeper == self.account_id {
            self.change_snoozed(change);
            return;
        }
        let Some(store) = self.other_stores.get(keeper) else {
            return;
        };
        let (changes, list) = self.snoozed_away.entry(keeper.to_string()).or_default();
        *changes += 1;
        change(list);
        drop(store.update_soon(nimbra_core::snooze::LIST, move |kept| change(kept)));
        self.read_snoozed_elsewhere();
    }

    /// Snoozes kept in another account's list than their own (snoozed from All inboxes
    /// before their own account's store had opened, here or by an earlier version) move to
    /// their own list once its store is open. Called when a store opens.
    pub(super) fn refile_snoozes(&mut self) {
        let shown = self.account_id.clone();
        let mut lists: Vec<(String, Vec<Snooze>)> = Vec::new();
        if self.store.is_some() {
            lists.push((shown.clone(), self.snoozed.clone()));
        }
        for (keeper, (_, list)) in &self.snoozed_away {
            if *keeper != shown && self.other_stores.contains_key(keeper) {
                lists.push((keeper.clone(), list.clone()));
            }
        }
        let open = |account: &str| {
            (account == shown && self.store.is_some()) || self.other_stores.contains_key(account)
        };
        let moves: Vec<(String, Vec<(String, Snooze)>)> = lists
            .iter()
            .map(|(keeper, list)| (keeper.clone(), misfiled(list, keeper, open)))
            .filter(|(_, moving)| !moving.is_empty())
            .collect();
        for (keeper, moving) in moves {
            let owners: std::collections::BTreeSet<String> =
                moving.iter().map(|(owner, _)| owner.clone()).collect();
            for owner in owners {
                let theirs: Vec<Snooze> = moving
                    .iter()
                    .filter(|(o, _)| *o == owner)
                    .map(|(_, s)| s.clone())
                    .collect();
                let kept_by = owner.clone();
                self.change_snoozed_in(&owner, move |list| put_owned(list, &kept_by, &theirs));
            }
            let gone: Vec<(String, String)> = moving
                .into_iter()
                .map(|(owner, s)| (owner, s.thread_id))
                .collect();
            let kept_by = keeper.clone();
            self.change_snoozed_in(&keeper, move |list| {
                list.retain(|s| !gone.iter().any(|(a, id)| is_snooze_of(s, &kept_by, a, id)))
            });
        }
    }

    /// Takes another account's snoozed list as its store has it now, unless it was changed
    /// here meanwhile.
    pub(super) fn reread_snoozed_of(&mut self, account: String, cx: &mut Context<Self>) {
        let Some(store) = self.other_stores.get(&account).cloned() else {
            return;
        };
        let changes = self.snoozed_away.get(&account).map_or(0, |(n, _)| *n);
        cx.spawn(async move |this, cx| {
            let reading = store.clone();
            let list: Vec<Snooze> = cx
                .background_executor()
                .spawn(async move { reading.load(nimbra_core::snooze::LIST).unwrap_or_default() })
                .await;
            this.update(cx, |this, cx| {
                let same_store = this
                    .other_stores
                    .get(&account)
                    .is_some_and(|now| Arc::ptr_eq(now, &store));
                let unchanged = this.snoozed_away.get(&account).map_or(0, |(n, _)| *n) == changes;
                if same_store && unchanged {
                    this.snoozed_away.insert(account, (changes, list));
                    this.read_snoozed_elsewhere();
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Forgets the snoozes of these threads (account, thread id), whichever account's list
    /// keeps them: each thread's own, and any other that has one of them (snoozed from All
    /// inboxes before its store had opened). Only that account's: two accounts' threads can
    /// have the same id.
    pub(super) fn forget_snoozes_of(&mut self, threads: &[(String, String)]) {
        let shown = self.account_id.clone();
        let keepers: Vec<String> = std::iter::once(shown.clone())
            .chain(self.other_stores.keys().filter(|k| **k != shown).cloned())
            .collect();
        for keeper in keepers {
            let list: &[Snooze] = if keeper == shown {
                &self.snoozed
            } else {
                self.snoozed_away
                    .get(&keeper)
                    .map_or(&[], |(_, list)| list.as_slice())
            };
            // Its own account's list may have it although the copy here does not yet.
            let theirs: Vec<(String, String)> = threads
                .iter()
                .filter(|(account, id)| {
                    self.keeper_of(account) == keeper
                        || list.iter().any(|s| is_snooze_of(s, &keeper, account, id))
                })
                .cloned()
                .collect();
            if theirs.is_empty() {
                continue;
            }
            let kept_by = keeper.clone();
            self.change_snoozed_in(&keeper, move |list| {
                list.retain(|s| {
                    !theirs
                        .iter()
                        .any(|(account, id)| is_snooze_of(s, &kept_by, account, id))
                })
            });
        }
    }

    /// The shown account's snoozes (or reminders) as rows of Snoozed (or Reminders), with
    /// the time they come back where the time they arrived would be.
    pub(super) fn snoozed_rows(&mut self, reminders: bool) -> Vec<Mail> {
        let shown = self.account_id.as_str();
        let mut seen = std::collections::HashSet::new();
        // Every account's, each once: the shown account's list (with any other account's
        // kept there until its own store opens) and the other accounts' lists.
        self.snoozed
            .iter()
            .chain(&self.snoozed_elsewhere)
            .filter(|s| s.no_reply == reminders)
            // With Spaces, the Space shown's accounts' only.
            .filter(|s| {
                !self.settings.spaces_on()
                    || self.settings.space_of(owner_of(s, shown)) == self.settings.active_space_id()
            })
            .filter(|s| seen.insert((owner_of(s, shown).to_string(), s.thread_id.clone())))
            .map(|s| {
                let mut mail = Mail::from(s.mail.clone());
                mail.time = snooze_time(s.until_ms);
                mail
            })
            .collect()
    }

    /// The other signed-in accounts' snoozes, from their lists as last read, each marked
    /// with its account so its row acts there.
    pub(super) fn read_snoozed_elsewhere(&mut self) {
        let mut found = Vec::new();
        for account in self.other_stores.keys() {
            if *account == self.account_id || !self.others.contains_key(account) {
                continue;
            }
            let Some((_, list)) = self.snoozed_away.get(account) else {
                continue;
            };
            for snooze in list {
                // Its own, or another account's kept there (each names its account).
                let mut snooze = snooze.clone();
                snooze.mail.account.get_or_insert_with(|| account.clone());
                found.push(snooze);
            }
        }
        self.snoozed_elsewhere = found;
    }

    /// A reply came in while a thread was snoozed: it is back in the inbox by itself (as
    /// Gmail does), so it is not brought back again later. `fresh` is an inbox's listing.
    pub(super) fn unsnooze_answered(&mut self, fresh: &[Mail]) {
        let shown = self.account_id.as_str();
        // Every list kept here, by whose it is: a row matches only its own account's
        // snoozes, as two accounts' threads can have the same id.
        let lists: Vec<(&str, &[Snooze])> = std::iter::once((shown, self.snoozed.as_slice()))
            .chain(
                self.snoozed_away
                    .iter()
                    .filter(|(keeper, _)| keeper.as_str() != shown)
                    .map(|(keeper, (_, list))| (keeper.as_str(), list.as_slice())),
            )
            .collect();
        let answered: Vec<(String, String)> = fresh
            .iter()
            .filter_map(|mail| {
                let id = mail.id.as_ref()?;
                let account = self.account_of(mail);
                lists
                    .iter()
                    .any(|(keeper, list)| {
                        list.iter().any(|s| {
                            owner_of(s, keeper) == account
                                && nimbra_core::snooze::is_answered(s, &mail.row)
                        })
                    })
                    .then(|| (account.to_string(), id.clone()))
            })
            .collect();
        if !answered.is_empty() {
            self.forget_snoozes_of(&answered);
        }
    }

    /// Brings back snoozed threads whose time has come (checked with the send-later list).
    /// One that could not be woken (offline, the server refusing) is tried again later
    /// and later (`wake_backoff`), not at every check.
    pub(super) fn wake_due(&mut self, cx: &mut Context<Self>) {
        if self.connection.is_none() {
            return;
        }
        let keeper = self.account_id.clone();
        let due = due_to_wake(
            &self.snoozed,
            &keeper,
            chrono::Utc::now().timestamp_millis(),
            &self.waking,
            &self.wake_failures,
            std::time::Instant::now(),
        );
        for item in due {
            let whose = owner_of(&item, &keeper).to_string();
            // Woken in its own account (a snooze set from All inboxes may be another one's).
            let Some(client) = self.client_for(Some(&whose)) else {
                continue;
            };
            let key = (item.thread_id.clone(), whose.clone());
            self.waking.insert(key.clone());
            let (keeper, store) = (keeper.clone(), self.store.clone());
            let working = self.writes.begin();
            cx.spawn(async move |this, cx| {
                let kept = item.clone();
                let (kept_by, account) = (keeper.clone(), whose.clone());
                let result = cx
                    .background_executor()
                    .spawn(async move {
                        let _working = working;
                        let woken = wake(&*client, &kept.thread_id, kept.since_ms, kept.no_reply);
                        // Out of its list here, whichever account is shown by now, once it
                        // is done with: only that snooze, of that account, at that time.
                        if woken.as_ref().map_or_else(mail::is_gone, |_| true)
                            && let Some(store) = &store
                            && store
                                .update(nimbra_core::snooze::LIST, |list: &mut Vec<Snooze>| {
                                    drop_woken(list, &kept_by, &account, &kept)
                                })
                                .is_err()
                        {
                            eprintln!("nimbra: could not save the snoozed list");
                        }
                        woken
                    })
                    .await;
                this.update(cx, |this, cx| {
                    this.waking.remove(&key);
                    let done = match &result {
                        Ok(back) => {
                            if *back {
                                let title = if item.no_reply {
                                    t!("actions-woke-no-reply")
                                } else {
                                    t!("actions-woke-back")
                                };
                                // In its inbox at once, before the notification shows.
                                this.woke(&whose, &item, cx);
                                if this.settings.notifications {
                                    // Its own account's, as Archive and Open act on it there.
                                    crate::notify::show(
                                        &format!("acct:{whose}:{}", item.thread_id),
                                        &title,
                                        &item.mail.subject,
                                        this.settings.notify_sound,
                                    );
                                }
                                this.notice = Some(t!(
                                    "actions-woke-notice",
                                    title = &title,
                                    subject = short(&item.mail.subject, 50)
                                ));
                                if inbox_like(this.mailbox)
                                    || matches!(
                                        this.mailbox.base(),
                                        View::Snoozed | View::Reminders
                                    )
                                {
                                    this.refresh(cx);
                                }
                            }
                            true
                        }
                        Err(error) => mail::is_gone(error),
                    };
                    if done {
                        this.wake_failures.remove(&key);
                        if this.account_id == keeper {
                            drop_woken(&mut this.snoozed, &keeper, &whose, &item);
                        }
                    } else {
                        note_wake_failure(&mut this.wake_failures, key, std::time::Instant::now());
                    }
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
    }

    /// A change to a thread the open mailbox's list does not have (a message window's or a
    /// notification's, while the main window shows another list): sent by the thread's id
    /// and account, and
    /// shown at once in the mailboxes kept in memory (`reflect`). With no row, there is
    /// nothing for Undo to put back.
    pub(super) fn change_unlisted(
        &mut self,
        mail: &Mail,
        account: &str,
        change: mail::Change,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(id) = mail.id.clone() else {
            return false;
        };
        let Some(client) = self.client_for(Some(account)) else {
            self.notice = Some(t!("actions-account-offline"));
            cx.notify();
            return false;
        };
        self.recount_mail(mail, change);
        self.reflect(account, mail, change);
        let removed = matches!(
            change,
            mail::Change::Archive | mail::Change::Trash | mail::Change::Spam
        );
        self.sync_thread(client, account.to_string(), id, change, removed, cx);
        cx.notify();
        true
    }

    /// The same, for acting on it: it has to still be listed, or a notice says why not.
    /// Whatever a message window does starts here, not from `selected`, which is only what
    /// the main window shows.
    pub(super) fn row_to_act_on(
        &mut self,
        key: &str,
        account: &str,
        cx: &mut Context<Self>,
    ) -> Option<usize> {
        let row = self.row_of(key, account).filter(|i| !self.done[*i]);
        if row.is_none() {
            self.notice = Some(t!("actions-not-in-mailbox"));
            cx.notify();
        }
        row
    }

    /// `U` and the toolbar: flips the open thread between unread and read.
    pub(super) fn toggle_unread(&mut self, cx: &mut Context<Self>) {
        if self.in_scheduled() {
            return;
        }
        if self.picked.len() >= 2 {
            let targets = self.targets();
            let unread = !targets.iter().all(|i| self.mails[*i].unread);
            self.gather(cx, |this, cx| {
                for index in targets {
                    this.set_unread(index, unread, cx);
                }
            });
            return;
        }
        let index = self.selected;
        if let Some(unread) = self.mails.get(index).map(|m| m.unread) {
            self.set_unread(index, !unread, cx);
            // Marked unread to come back to later, as Gmail does: with No split, back to the
            // list (beside it, the conversation stays open, kept unread).
            if !unread {
                self.show_list(true, cx);
            }
        }
    }

    /// The header of the open conversation's message at `at`, its place in the reader: 0
    /// the latest, k + 1 is `earlier[k]`.
    pub(super) fn message_header_at(&self, at: usize) -> Option<crate::data::Header> {
        let mail = self.open_mail()?;
        match at {
            0 => Some(mail.header.clone()),
            k => mail.earlier.get(k - 1).map(|e| e.header.clone()),
        }
    }

    /// Where the message the open menu is for is now, opened when it was at `at`: `None`
    /// once it is no longer in the conversation. Sample mail has no keys: where it was.
    pub(super) fn menu_message_at(&self, at: usize) -> Option<usize> {
        let Some(key) = self.menu_message.as_deref().filter(|key| !key.is_empty()) else {
            return Some(at);
        };
        let mail = self.open_mail()?;
        std::iter::once(&mail.header)
            .chain(mail.earlier.iter().map(|e| &e.header))
            .position(|header| header.key == key)
    }

    /// That message's key among the web views (`mail_views::message_key`).
    pub(super) fn message_key_at(&self, at: usize) -> String {
        let Some(mail) = self
            .mails
            .get(self.selected)
            .filter(|_| self.message_header_at(at).is_some())
        else {
            return String::new();
        };
        crate::mail_views::message_key(&self.original_thread(mail), mail, at)
    }

    /// Whether that message has HTML: an email of its own design.
    pub(super) fn message_html_at(&self, at: usize) -> bool {
        self.open_mail().is_some_and(|mail| match at {
            0 => mail.html.is_some(),
            k => mail.earlier.get(k - 1).is_some_and(|e| e.html.is_some()),
        })
    }

    /// The id a change to that one message goes by (`mail::message_row_id`), in its
    /// conversation's account: `None` for a conversation listed by message already, or one
    /// with no id (sample data).
    fn message_change_id(&self, at: usize) -> Option<String> {
        let header = self.message_header_at(at)?;
        self.message_row_of(self.mails.get(self.selected)?, &header)
    }

    /// `message_change_id` for a message by its header. Gmail, JMAP and Proton name a message
    /// by its key; IMAP (and Microsoft, over IMAP) by its Message-ID's hash, as it names
    /// threads, with a shared mailbox's key before it as its thread has (`b;T`).
    fn message_row_of(&self, mail: &Mail, header: &crate::data::Header) -> Option<String> {
        let thread = mail.id.as_deref().filter(|id| !mail::is_message_row(id))?;
        let account = self.account_of(mail);
        // Proton has folders too, but names a message by its own id.
        let hashed =
            self.has_folders(account) && self.kind_of(account) != Some(AccountKind::Proton);
        let message = if hashed {
            let id = header.message_id.trim();
            if id.is_empty() {
                return None;
            }
            let hash = nimbra_core::imap_mail::thread_id_for(&[], None, id);
            match thread.split_once(';') {
                Some((shared, _)) => format!("{shared};{hash}"),
                None => hash,
            }
        } else {
            header.key.clone()
        };
        (!message.is_empty()).then(|| mail::message_row_id(thread, &message))
    }

    /// A message's own Delete: that message to Trash, the rest of the conversation staying
    /// open. It is set aside there at once ("1 deleted message"), as the server will have
    /// it, with Undo (and Restore in its own ⋯ once shown). A conversation of one message
    /// goes whole, as the toolbar's Delete.
    pub(super) fn delete_message(&mut self, at: usize, cx: &mut Context<Self>) {
        let index = self.selected;
        let Some(mail) = self.mails.get(index) else {
            return;
        };
        let alone = mail::is_message_row(mail.id.as_deref().unwrap_or(""));
        // Its row has no messages while it is read again (`held`), which is not a
        // conversation of one: that has no count, and is shown with no others.
        let others =
            mail.thread.is_some() || self.open_mail().is_some_and(|m| !m.earlier.is_empty());
        if !alone && !mail.loaded && others {
            self.notice = Some(t!("reading-still-loading"));
            cx.notify();
            return;
        }
        if alone || mail.earlier.is_empty() {
            return self.trash(cx);
        }
        let Some(header) = self.message_header_at(at) else {
            return;
        };
        let thread = self.thread_key(mail);
        if self.bin_message(index, &header.key, mail::Change::Trash, cx) {
            self.offer_undo(t!("actions-message-deleted"), cx);
            self.undo_message = Some((thread, header.key));
        }
    }

    /// A deleted message's own Restore: back where it was, among the others.
    pub(super) fn restore_message(&mut self, at: usize, cx: &mut Context<Self>) {
        if let Some(header) = self.message_header_at(at) {
            if !self.bin_message(self.selected, &header.key, mail::Change::Untrash, cx) {
                // Its row has no messages while it is read again (`held`).
                self.notice = Some(t!("reading-still-loading"));
            }
            cx.notify();
        }
    }

    /// Undo of a message's own Delete: the message back, in its conversation's row.
    pub(super) fn undo_delete_message(
        &mut self,
        (thread, key): (ThreadKey, String),
        cx: &mut Context<Self>,
    ) {
        if let Some(index) = self.row_of(&thread.0, &thread.1) {
            self.bin_message(index, &key, mail::Change::Untrash, cx);
        }
        cx.notify();
    }

    /// Trash (or Untrash) for the message `key` of the conversation in that row alone: sent
    /// by its message row's id, and the row laid out again with it set aside (or back among
    /// the others). Whether it was found.
    fn bin_message(
        &mut self,
        index: usize,
        key: &str,
        change: mail::Change,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(mail) = self.mails.get(index).filter(|_| !key.is_empty()) else {
            return false;
        };
        let header = std::iter::once(&mail.header)
            .chain(mail.earlier.iter().map(|e| &e.header))
            .chain(mail.aside.iter().map(|e| &e.header))
            .find(|h| h.key == key)
            .cloned();
        let Some(header) = header else {
            return false;
        };
        if let (Some(client), Some(id)) =
            (self.client_at(index), self.message_row_of(mail, &header))
        {
            let account = self.account_of(mail).to_string();
            self.sync_thread(client, account, id, change, false, cx);
        }
        let bin = (change == mail::Change::Trash).then_some(mail::Bin::Trash);
        let row: &mut crate::data::Row = &mut self.mails[index].row;
        // Its labels and the count as the server will list them (oldest first, as
        // `Row::messages`), so that listing keeps what is shown (`listing::merge`).
        let at = row.messages().iter().position(|m| m.header.key == key);
        if let Some(labels) = at.and_then(|at| row.message_labels.get_mut(at)) {
            labels.retain(|l| l != "TRASH");
            if bin.is_some() {
                labels.push("TRASH".into());
            }
        }
        if row.header.key == key {
            row.header.bin = bin;
        }
        for message in row.earlier.iter_mut().chain(row.aside.iter_mut()) {
            if message.header.key == key {
                message.header.bin = bin;
            }
        }
        // Laid out again for where it is listed (`Row::show_aside` arranges it), those set
        // aside still shown if they were, so the rest of the conversation stays as it is.
        let showing = row.showing_aside;
        row.showing_aside = true;
        row.show_aside(false);
        row.show_aside(showing);
        if row.message_count > 0 {
            let messages = row.messages();
            let listed = messages.iter().filter(|m| m.header.bin == row.listed_in);
            let shown = match listed.count() {
                0 => messages.len(),
                shown => shown,
            };
            row.thread = (shown > 1).then(|| shown.to_string());
        }
        cx.notify();
        true
    }

    /// A message's own Mark unread from here: it and every later message unread, as Gmail
    /// does, then back to the list as Mark as unread. From the oldest, that is the whole
    /// conversation (`set_unread`).
    pub(super) fn mark_unread_from(&mut self, at: usize, cx: &mut Context<Self>) {
        let index = self.selected;
        let Some(mail) = self.mails.get(index) else {
            return;
        };
        let ids: Option<Vec<String>> = (0..=at).map(|k| self.message_change_id(k)).collect();
        let earlier = self.open_mail().map_or(0, |shown| shown.earlier.len());
        match ids.filter(|_| at < earlier) {
            Some(ids) => {
                let account = self.account_of(mail).to_string();
                if let Some(client) = self.client_at(index) {
                    for id in ids {
                        self.sync_thread(
                            client.clone(),
                            account.clone(),
                            id,
                            mail::Change::MarkUnread,
                            false,
                            cx,
                        );
                    }
                }
                // The thread's row and counts, as `set_unread` has them (not sent again).
                self.kept_unread = self.mails[index].id.clone();
                if !self.mails[index].unread {
                    self.recount(index, mail::Change::MarkUnread);
                    self.mails[index].unread = true;
                    let mail = self.mails[index].clone();
                    self.reflect(&account, &mail, mail::Change::MarkUnread);
                }
            }
            None => self.set_unread(index, true, cx),
        }
        self.show_list(true, cx);
        cx.notify();
    }

    /// A message's own Forward as attachment: that message as it arrived, attached to a
    /// new one (in a message window, written there).
    pub(super) fn forward_message_as_attachment(&mut self, at: usize, cx: &mut Context<Self>) {
        let Some(mail) = self.open_mail() else {
            return;
        };
        let source = match at {
            0 => Some(Source::latest(&mail)),
            k => Source::earlier(&mail, k - 1),
        };
        drop(mail);
        let kind = ComposeKind::ForwardAsAttachment;
        match self
            .more_from
            .filter(|w| w.downcast::<message_window::MessageWindow>().is_some())
        {
            Some(here) => self.reply_in_window(kind, source, here, cx),
            None => self.open_compose_from(kind, source, cx),
        }
    }

    /// Moves the sidebar's counts (and the Dock badge) at once for `change` to the thread in
    /// this row, as its row moves, before Gmail's own numbers come back with the next check.
    /// Called before the row itself changes.
    /// What a change that can move Drafts' count moved it by is kept for Undo (`drafted`),
    /// which takes back as much (`recount_back`).
    pub(super) fn recount(&mut self, index: usize, change: mail::Change) {
        if let Some(mail) = self.mails.get(index).cloned() {
            let drafts = self.recount_with(&mail, change, None);
            // Only the last change is undone: one that cannot move Drafts leaves nothing.
            if let Some(key) = self.undo_key(index) {
                if moves_drafts(change) {
                    self.drafted.insert(key, drafts);
                } else {
                    self.drafted.remove(&key);
                }
            }
        }
    }

    /// `recount` for Undo putting a thread back with `change`: Drafts' count moves back by
    /// what the change undone moved it by (`drafted`), never more, so a draft that was not
    /// counted (deleted before, or the count at zero already) does not come back.
    pub(super) fn recount_back(&mut self, index: usize, change: mail::Change) {
        let drafts = self
            .undo_key(index)
            .filter(|_| moves_drafts(change))
            .and_then(|key| self.drafted.remove(&key))
            .map(|moved| -moved);
        if let Some(mail) = self.mails.get(index).cloned() {
            self.recount_with(&mail, change, drafts);
        }
    }

    /// The same for a thread by its row's copy, listed or not (a message window's).
    pub(super) fn recount_mail(&mut self, mail: &Mail, change: mail::Change) {
        self.recount_with(mail, change, None);
    }

    /// `recount_mail`, with Drafts' count moved by `drafts` when given rather than as
    /// `change` would. What it moved Drafts' count by.
    fn recount_with(&mut self, mail: &Mail, change: mail::Change, drafts: Option<i32>) -> i32 {
        let inbox = mail.labels.iter().any(|l| l == "INBOX")
            || (mail.labels.is_empty() && inbox_like(self.mailbox));
        let mut labels = mail.labels.clone();
        let mut messages = &mail.message_labels[..];
        // Every row in Drafts is a draft, whatever its labels say; every row in Spam is spam.
        if self.mailbox.base() == View::Drafts {
            if !labels.iter().any(|l| l == "DRAFT") {
                labels.push("DRAFT".into());
            }
            if !crate::tally::in_drafts(messages, &["TRASH", "SPAM"]) {
                messages = &[];
            }
        }
        if self.mailbox.base() == View::Spam && !labels.iter().any(|l| l == "SPAM") {
            labels.push("SPAM".into());
        }
        let account = self.account_of(mail).to_string();
        let folders = self.not_gmail(&account);
        let mut moves = crate::tally::moves(&labels, messages, mail.unread, inbox, folders, change);
        if let Some(drafts) = drafts {
            moves.retain(|(label, _, _)| label != "DRAFT");
            if drafts != 0 {
                moves.push(("DRAFT".to_string(), 0, drafts));
            }
        }
        let moved = self
            .shift_counts(&account, &moves)
            .iter()
            .filter(|(label, _, _)| label == "DRAFT")
            .map(|(_, _, total)| total)
            .sum();
        // The badge's count of the account's own folders, when it counts them. A thread put
        // away in Blocked is never in it.
        let names = if account == self.account_id {
            Some(&self.labels)
        } else {
            self.account_labels.get(&account)
        };
        let blocked = || {
            let mut names = names.into_iter().flatten();
            names.any(|l| labels.contains(&l.id) && crate::blocking::is_label(&l.name))
        };
        let elsewhere = crate::tally::elsewhere(&labels, mail.unread, inbox, folders, change);
        if elsewhere != 0
            && !blocked()
            && let Some(count) = self.unread_elsewhere.get_mut(&account)
        {
            *count = count.saturating_add_signed(elsewhere);
            self.tally.touch(&account);
        }
        moved
    }

    /// Moves `account`'s counts by (label id, unread, total), in every place they are kept:
    /// `counts` for the account shown, the others' inbox number and the counts their last
    /// listing in every account's mailboxes found. A count asked for before this is older.
    /// What each count moved by in the sidebar's counts of the account (`tally::shift`).
    pub(super) fn shift_counts(
        &mut self,
        account: &str,
        moves: &[(String, i32, i32)],
    ) -> Vec<(String, i32, i32)> {
        if moves.is_empty() {
            return Vec::new();
        }
        self.tally.touch(account);
        let shifted = |counts: &mut crate::tally::Counts| {
            moves
                .iter()
                .map(|(label, unread, total)| {
                    let (unread, total) = crate::tally::shift(counts, label, *unread, *total);
                    (label.clone(), unread, total)
                })
                .collect()
        };
        if account == self.account_id {
            return shifted(&mut self.counts);
        }
        if let Some(count) = self.account_unread.get_mut(account) {
            for (_, unread, _) in moves.iter().filter(|(label, _, _)| label == "INBOX") {
                *count = count.saturating_add_signed(*unread);
            }
        }
        self.account_counts
            .get_mut(account)
            .map(shifted)
            .unwrap_or_default()
    }

    /// Marks a thread read or unread, here and in Gmail.
    pub(super) fn set_unread(&mut self, index: usize, unread: bool, cx: &mut Context<Self>) {
        if index == self.selected {
            self.kept_unread = if unread {
                self.mails.get(index).and_then(|m| m.id.clone())
            } else {
                None
            };
        }
        if self.is_visible(index) && self.mails[index].unread != unread {
            let change = if unread {
                mail::Change::MarkUnread
            } else {
                mail::Change::MarkRead
            };
            self.recount(index, change);
            self.mails[index].unread = unread;
            self.sync(index, change, false, cx);
        }
        cx.notify();
    }

    pub(super) fn open_in_gmail(&mut self, cx: &mut Context<Self>) {
        self.menu = None;
        self.open_in_gmail_at(self.selected, cx);
    }

    /// Whether the thread in that row is a Gmail account's (so Gmail can open it), whichever
    /// account is shown: in All inboxes, threads are from every account.
    pub(super) fn gmail_at(&self, row: usize) -> bool {
        self.mails
            .get(row)
            .is_some_and(|mail| self.kind_of(self.account_of(mail)) == Some(AccountKind::Gmail))
    }

    /// The thread in that row in Gmail, in the browser.
    pub(super) fn open_in_gmail_at(&mut self, row: usize, cx: &mut Context<Self>) {
        if self.in_scheduled() {
            return;
        }
        if !self.gmail_at(row) {
            return;
        }
        // Thread ids are validated as plain alphanumerics before they get here.
        if let Some(mail) = self.mails.get(row)
            && let Some(id) = mail.id.as_ref()
            && id.chars().all(|c| c.is_ascii_alphanumeric())
        {
            // In the browser's sign-in for the thread's own account, not just the first one.
            let account = self
                .email_of(self.account_of(mail))
                .filter(|email| {
                    email.chars().all(|c| {
                        c.is_ascii_alphanumeric() || matches!(c, '@' | '.' | '-' | '_' | '+')
                    })
                })
                .map(|email| {
                    format!(
                        "?authuser={}",
                        email.replace('@', "%40").replace('+', "%2B")
                    )
                })
                .unwrap_or_default();
            cx.open_url(&format!("https://mail.google.com/mail/{account}#all/{id}"));
        }
        cx.notify();
    }

    /// X: the open thread in or out of the picked ones.
    pub(super) fn pick_thread(&mut self, cx: &mut Context<Self>) {
        if self.palette || !self.visible().contains(&self.selected) {
            return;
        }
        if !self.picked.remove(&self.selected) {
            self.picked.insert(self.selected);
        }
        self.pick_end = None;
        self.list_cursor = true;
        cx.notify();
    }

    /// Shift with Up or Down: picks from the open thread to one further along.
    pub(super) fn pick_more(&mut self, delta: isize, cx: &mut Context<Self>) {
        if self.palette || self.pane == Pane::Sidebar {
            return;
        }
        let visible = self.visible();
        let Some(open) = visible.iter().position(|i| *i == self.selected) else {
            return;
        };
        let end = self
            .pick_end
            .filter(|end| self.picked.contains(end))
            .and_then(|end| visible.iter().position(|i| *i == end))
            .unwrap_or(open);
        let (end, picked) = keyboard::extend(open, end, delta, visible.len());
        self.picked = picked.into_iter().map(|p| visible[p]).collect();
        self.pick_end = Some(visible[end]);
        self.list_cursor = true;
        self.reveal_row.set(true);
        cx.notify();
    }

    /// `E`: archive from the inbox, or move back to the inbox from Done.
    pub(super) fn mark_done(&mut self, cx: &mut Context<Self>) {
        // A scheduled message is not a thread: Send now, Change time or Cancel schedule.
        if self.in_scheduled() {
            return;
        }
        let Some(change) = self.done_change() else {
            self.done_in_place(&self.targets(), cx);
            return;
        };
        if matches!(self.mailbox.base(), View::Snoozed | View::Reminders) {
            self.forget_snoozes(&self.targets());
        }
        self.remove_selected(change, cx);
    }

    /// Done from a message window. Whether it was done.
    pub(super) fn done_thread(&mut self, index: usize, cx: &mut Context<Self>) -> bool {
        if self.in_scheduled() {
            return false;
        }
        let Some(change) = self.done_change() else {
            return self.done_in_place(&[index], cx);
        };
        if matches!(self.mailbox.base(), View::Snoozed | View::Reminders) {
            self.forget_snoozes(&[index]);
        }
        self.remove_thread(index, change, cx);
        true
    }

    /// A reply to, or forward of, a listed conversation was sent and Settings › Composing
    /// marks it done (`done_after_answer`): in the inbox it leaves the list, as with `E`;
    /// elsewhere it is archived and stays listed. One no longer in the inbox, or not listed
    /// here, is left as it is.
    pub(super) fn done_after_answer(
        &mut self,
        account: &str,
        thread: &str,
        cx: &mut Context<Self>,
    ) {
        let shown = self.account_id.clone();
        let Some(index) = self.mails.iter().enumerate().position(|(i, m)| {
            !self.done.get(i).copied().unwrap_or(false)
                && m.id.as_deref() == Some(thread)
                && m.account.as_deref().unwrap_or(&shown) == account
        }) else {
            return;
        };
        let mail = &self.mails[index];
        let in_inbox = mail.labels.iter().any(|l| l == "INBOX")
            || (mail.labels.is_empty() && inbox_like(self.mailbox));
        if !in_inbox {
            return;
        }
        if inbox_like(self.mailbox.base()) {
            self.remove_quietly(index, mail::Change::Archive, cx);
        } else {
            self.recount(index, mail::Change::Archive);
            self.mails[index].labels.retain(|l| l != "INBOX");
            self.sync(index, mail::Change::Archive, false, cx);
            cx.notify();
        }
    }

    /// Takes one thread off the list and sends the change, without the Undo pill (⌘Z still
    /// takes it back): for what was done outside the window, which the pill would bring
    /// forward (a notice is the main window's child window on a Mac, and a pop-up of its own
    /// on Windows). The reader moves on if it showed this thread.
    pub(super) fn remove_quietly(
        &mut self,
        index: usize,
        change: mail::Change,
        cx: &mut Context<Self>,
    ) {
        let open = index == self.selected;
        self.take_out_row(index, change);
        self.sync(index, change, true, cx);
        if open {
            self.load_selected(cx);
        }
        cx.notify();
    }

    /// Done in a mailbox that also lists what is done (All Mail, Starred, a label, search
    /// results, every account's mailboxes): each of `rows` still in its inbox is archived in
    /// its own account and stays listed here. True when any was; otherwise a notice says
    /// they are done already.
    fn done_in_place(&mut self, rows: &[usize], cx: &mut Context<Self>) -> bool {
        let mut any = false;
        for &index in rows {
            let Some(mail) = self.mails.get(index) else {
                continue;
            };
            if !mail.labels.iter().any(|l| l == "INBOX") {
                continue;
            }
            self.recount(index, mail::Change::Archive);
            self.mails[index].labels.retain(|l| l != "INBOX");
            self.sync(index, mail::Change::Archive, false, cx);
            any = true;
        }
        self.notice = Some(if any {
            t!("actions-marked-done")
        } else {
            t!("actions-done-already", n = rows.len().max(1))
        });
        cx.notify();
        any
    }

    /// Whether Done does something to row `index`: the open mailbox has a meaning for it
    /// (`done_change`), or the thread is still in its inbox (`done_in_place`).
    pub(super) fn can_mark_done(&self, index: usize) -> bool {
        self.done_change().is_some()
            || self
                .mails
                .get(index)
                .is_some_and(|m| m.labels.iter().any(|l| l == "INBOX"))
    }

    /// What Done does in the open mailbox.
    pub(super) fn done_change(&self) -> Option<mail::Change> {
        Some(match self.mailbox.base() {
            view if inbox_like(view) => mail::Change::Archive,
            // A shared mailbox's Inbox: archived within that mailbox.
            _ if self.in_shared_inbox() => mail::Change::Archive,
            View::Done => mail::Change::Unarchive,
            View::Spam => mail::Change::NotSpam,
            View::Trash => mail::Change::Untrash,
            // Back to the inbox now, instead of at the snooze time.
            View::Snoozed | View::Reminders => mail::Change::Unarchive,
            _ => return None,
        })
    }

    /// Forgets the snoozes of the threads in these rows, those no longer listed left out.
    fn forget_snoozes(&mut self, rows: &[usize]) {
        let threads: Vec<(String, String)> = rows
            .iter()
            .filter_map(|i| {
                let mail = self.mails.get(*i)?;
                let id = mail::thread_of_row(mail.id.as_deref()?).to_string();
                Some((self.account_of(mail).to_string(), id))
            })
            .collect();
        self.forget_snoozes_of(&threads);
    }

    /// These rows, and for each message listed on its own (`mail::message_row_id`) the other
    /// visible rows of its conversation, of its account, in the list's order.
    fn with_their_conversations(&self, rows: Vec<usize>) -> Vec<usize> {
        let threads: Vec<(String, String)> = rows
            .iter()
            .filter_map(|&i| {
                let mail = &self.mails[i];
                let id = mail.id.as_deref().filter(|id| mail::is_message_row(id))?;
                Some((
                    self.account_of(mail).to_string(),
                    mail::thread_of_row(id).to_string(),
                ))
            })
            .collect();
        if threads.is_empty() {
            return rows;
        }
        self.visible()
            .into_iter()
            .filter(|i| {
                rows.contains(i) || {
                    let mail = &self.mails[*i];
                    mail.id.as_deref().is_some_and(|id| {
                        mail::is_message_row(id)
                            && threads.iter().any(|(account, thread)| {
                                account == self.account_of(mail)
                                    && thread == mail::thread_of_row(id)
                            })
                    })
                }
            })
            .collect()
    }

    /// Trash from a message window (in Trash: asks before deleting forever). Whether it
    /// was taken on.
    pub(super) fn trash_thread(&mut self, index: usize, cx: &mut Context<Self>) -> bool {
        if self.in_scheduled() {
            return false;
        }
        if self.mailbox.base() != View::Trash {
            self.remove_thread(index, mail::Change::Trash, cx);
            return true;
        }
        let ids = self.delete_keys(&[index]);
        if ids.is_empty() {
            return false;
        }
        self.confirm = Some(Ask::DeleteForever(ids));
        cx.notify();
        true
    }

    /// Moves the open thread to Gmail's trash (kept for 30 days, and undoable with `Z`).
    /// Moves the open (or picked) threads to Trash; in Trash itself, offers to delete them
    /// permanently.
    pub(super) fn trash(&mut self, cx: &mut Context<Self>) {
        // In Scheduled, the trash key cancels the schedule (the draft stays in Drafts).
        if self.in_scheduled() {
            self.cancel_schedule(cx);
            return;
        }
        if self.mailbox.base() == View::Trash {
            let ids = self.delete_keys(&self.targets());
            if !ids.is_empty() {
                self.confirm = Some(Ask::DeleteForever(ids));
                cx.notify();
            }
            return;
        }
        self.remove_selected(mail::Change::Trash, cx);
    }

    /// What Report spam (`!`) does in the open mailbox: Spam, or Not spam in Spam itself.
    /// Nothing in Trash, in Scheduled (drafts), or in the demo, which has no server.
    pub(super) fn spam_change(&self) -> Option<mail::Change> {
        if self.is_demo() || self.in_scheduled() {
            return None;
        }
        match self.mailbox.base() {
            View::Spam => Some(mail::Change::NotSpam),
            View::Trash | View::Drafts => None,
            _ => Some(mail::Change::Spam),
        }
    }

    /// Reports the open (or picked) threads as spam, or, in Spam, moves them back to the
    /// inbox.
    pub(super) fn report_spam(&mut self, cx: &mut Context<Self>) {
        if let Some(change) = self.spam_change() {
            self.remove_selected(change, cx);
        }
    }

    /// What Report spam does to one thread by its own labels (a message window's, whose
    /// thread may not be in the mailbox the list shows): Not spam for one in Spam.
    pub(super) fn spam_change_of(&self, mail: &Mail) -> Option<mail::Change> {
        let has = |label: &str| mail.labels.iter().any(|l| l == label);
        if self.is_demo() || has("TRASH") || has("DRAFT") {
            None
        } else if has("SPAM") {
            Some(mail::Change::NotSpam)
        } else {
            Some(mail::Change::Spam)
        }
    }

    /// Takes the open thread out of the list and applies `change` to it in Gmail.
    pub(super) fn remove_selected(&mut self, change: mail::Change, cx: &mut Context<Self>) {
        if self.in_scheduled() {
            return;
        }
        if self.picked.len() >= 2 {
            self.remove_picked(change, cx);
            return;
        }
        self.picked.clear();
        if !self.visible().contains(&self.selected) {
            return;
        }
        self.remove_row(self.selected, change, cx);
        self.after_removed(cx);
    }

    /// The thread after one taken out: opened beside the list; with no split, the list
    /// is shown and the next is only under the cursor, as Gmail goes back to its list.
    /// Beside a reader that had opened nothing (`reader_idle`: threads picked in the list
    /// and acted on), it stays that way: the next thread is neither opened nor read, as
    /// nobody opened it.
    pub(super) fn after_removed(&mut self, cx: &mut Context<Self>) {
        if self.no_split() {
            self.show_list(true, cx);
            self.load_selected(cx);
        } else if self.reader_idle {
            self.load_selected(cx);
        } else {
            self.open_selected(cx);
        }
    }

    /// The same from a message window. The main window keeps what it shows and what is
    /// picked; only if it showed this thread does it move on, and the thread it moves to is
    /// not marked read, as nobody opened it.
    pub(super) fn remove_thread(
        &mut self,
        index: usize,
        change: mail::Change,
        cx: &mut Context<Self>,
    ) {
        let shown = index == self.selected;
        self.remove_row(index, change, cx);
        if shown {
            self.load_selected(cx);
        }
    }

    /// Takes one thread off the list and sends the change. Opens nothing.
    fn remove_row(&mut self, index: usize, change: mail::Change, cx: &mut Context<Self>) {
        // Out of Blocked, its sender is unblocked too (`leave_label`): the pill says so.
        let unblocks = change == mail::Change::Unarchive && self.blocked_to_leave(index).is_some();
        let drafts = self.mailbox.base() == View::Drafts;
        // Out of the inbox into a label (`move_selected`): said as the move it is.
        let moving = match &self.jobs.naming {
            Some(super::queue::Kind::Move { name, .. }) => Some(name.clone()),
            _ => None,
        };
        self.take_out_row(index, change);
        self.sync(index, change, true, cx);
        self.offer_undo(
            match change {
                _ if unblocks => super::labels::moved_unblocked(),
                _ if let Some(name) = &moving => super::labels::moved_pill(name, 1),
                mail::Change::Trash if drafts => t!("actions-removed-discarded"),
                mail::Change::Trash => t!("actions-removed-trash"),
                mail::Change::Unarchive | mail::Change::NotSpam => t!("actions-removed-inbox"),
                mail::Change::Spam => t!("actions-removed-spam"),
                mail::Change::Untrash => t!("actions-removed-restored"),
                _ => t!("actions-removed-done"),
            },
            cx,
        );
        cx.notify();
    }

    /// Takes one thread off the list, for Undo to bring back, as `change` will move it
    /// (sent apart). The next row is selected in its place; nothing is opened.
    pub(super) fn take_out_row(&mut self, index: usize, change: mail::Change) {
        self.recount(index, change);
        self.lift_row(index, change);
    }

    /// `take_out_row` without its counts (the caller moves them).
    pub(super) fn lift_row(&mut self, index: usize, change: mail::Change) {
        let visible = self.visible();
        self.done[index] = true;
        self.history.push(index);
        self.history_groups.push(1);
        self.undo_in_place = None;
        self.undo_nested = None;
        if let Some(key) = self.undo_key(index) {
            self.removed_by.insert(key, change);
        }
        if index == self.selected
            && let Some(pos) = visible.iter().position(|i| *i == index)
            && let Some(next) = visible
                .get(pos + 1)
                .or(pos.checked_sub(1).map(|p| &visible[p]))
        {
            self.selected = *next;
        }
        self.picked.remove(&index);
        if self.picked.len() < 2 {
            self.picked.clear();
        }
    }

    /// The message being sent or the discarded draft that `Z` would bring back.
    fn held_back(&self) -> Option<u64> {
        if self.compose.is_some() {
            return None;
        }
        self.parked
            .iter()
            .rev()
            .find(|(kind, _)| matches!(kind, Parked::Sending | Parked::Discarded))
            .map(|(_, c)| c.serial)
    }

    /// Pressing `Z` in the main window now would bring something back.
    pub(super) fn can_undo(&self) -> bool {
        // With the composer in this window, Z is a letter.
        let typing = self.compose.is_some() && self.compose_host.is_none();
        !typing
            && (self.held_back().is_some()
                || self.replaced.is_some()
                || self.assistant_send_held()
                || self.undo_unscheduled.is_some()
                || self.undo_in_place.is_some()
                || self.undo_nested.is_some()
                || !self.history.is_empty())
    }

    /// `Z`: brings back the last thread that was archived, moved or trashed.
    pub(super) fn undo(&mut self, cx: &mut Context<Self>) {
        // An assistant's message still waiting to go: it stays in Drafts.
        if self.undo_assistant_send(cx) {
            return;
        }
        // A schedule just cancelled is scheduled again.
        if self.held_back().is_none() && self.undo_cancel_schedule(cx) {
            self.close_undo(cx);
            return;
        }
        self.close_undo(cx);
        // A message put away for another one that opened in its place.
        if self.undo_replaced(cx) {
            return;
        }
        // A message being sent or a discarded draft comes back first.
        if let Some(serial) = self.held_back() {
            if let Some(at) = self.sends.iter().position(|j| j.composer == Some(serial)) {
                self.sends.remove(at).forget();
            }
            if let Some(composer) = self.composer_mut(serial) {
                composer.error = None;
            }
            self.drop_on_its_way(serial, cx);
            self.unpark(serial, cx);
            return;
        }
        // A label dropped in another goes back where it was.
        if let Some(nested) = self.undo_nested.take() {
            self.undo_nest(nested, cx);
            return;
        }
        // A message deleted alone: back in its conversation.
        if let Some(message) = self.undo_message.take() {
            self.undo_delete_message(message, cx);
            return;
        }
        // Threads snoozed where they stay listed: the snooze is cancelled.
        if let Some(list) = self.undo_in_place.take() {
            self.undo_snooze_in_place(list, cx);
            return;
        }
        // A batch (several threads at once) comes back together.
        let group = self
            .history_groups
            .pop()
            .unwrap_or(1)
            .clamp(1, self.history.len().max(1));
        let mut rows = self
            .history
            .split_off(self.history.len().saturating_sub(group));
        rows.reverse();
        // Undoing a snooze cancels it: before anything goes back, and all of them at once,
        // as their list is written each time.
        self.forget_snoozes(&rows);
        // Sent back together too, a batch at a time (`gather`).
        self.gather(cx, |this, cx| {
            for &index in &rows {
                this.undo_one(index, cx);
            }
        });
        let Some(&index) = rows.last() else {
            return;
        };
        self.selected = index;
        self.load_selected(cx);
        cx.notify();
    }

    /// What Undo knows the thread in row `index` by: its id, and its own account (in All
    /// inboxes, two accounts can have a thread of the same id).
    pub(super) fn undo_key(&self, index: usize) -> Option<ThreadKey> {
        let mail = self.mails.get(index)?;
        Some((mail.id.clone()?, self.account_of(mail).to_string()))
    }

    /// Puts one removed thread back, its snooze forgotten already (`undo`).
    fn undo_one(&mut self, index: usize, cx: &mut Context<Self>) {
        if index >= self.mails.len() {
            return;
        }
        self.done[index] = false;
        let key = self.undo_key(index);
        let change = key
            .as_ref()
            .and_then(|key| self.removed_by.remove(key))
            .unwrap_or(mail::Change::Archive);
        // Moved out of the open folder into another (`move_selected`): back in one change.
        if let Some(key) = &key
            && let Some(from) = self.left_folder.remove(key)
            && let Some(to) = self.moved.remove(key)
        {
            let (thread, account) = key.clone();
            let mail = &mut self.mails[index];
            mail.labels.retain(|l| *l != to);
            if !mail.labels.contains(&from) {
                mail.labels.push(from.clone());
            }
            if mail.unread {
                self.shift_counts(&account, &[(to.clone(), -1, 0), (from.clone(), 1, 0)]);
            }
            if account == self.account_id {
                let now = self.mails[index].clone();
                let at = |label: &str| self.labels.iter().position(|l| l.id == label);
                if let Some(position) = at(&to) {
                    self.pending
                        .remove(View::Label(position), &account, &thread);
                }
                if let Some(position) = at(&from) {
                    self.pending.add(View::Label(position), &account, &now);
                }
            }
            self.relabel_on_server(&account, thread, from, to, cx);
            return;
        }
        // The label it was moved to comes off first: going back to its mailbox (`sync`
        // below) shows it there at once as it is now, so without its label.
        if let Some(key) = &key
            && let Some(label) = self.moved.remove(key)
        {
            let (thread, account) = key.clone();
            self.undo_block(index, &label, cx);
            self.mails[index].labels.retain(|id| *id != label);
            // Out of the label's mailbox again too, where the move put it (`label_row`).
            if account == self.account_id
                && let Some(position) = self.labels.iter().position(|l| l.id == label)
            {
                self.pending
                    .remove(View::Label(position), &account, &thread);
            }
            // The thread's own account: in All inboxes it may be another than the one shown.
            if let Some(client) = self.client_at(index) {
                self.unlabel(client, account, thread, label, cx);
            }
        }
        // Moved out of a label to the inbox (`leave_label`): back in the label.
        let left = key.as_ref().and_then(|key| self.left_label.remove(key));
        // Counted back once the label it was moved to is off again, as it was before.
        if let Some(inverse) = change.inverse() {
            self.recount_back(index, inverse);
            match &left {
                Some((label, _)) => self.back_to_label(index, label.clone(), cx),
                None => self.sync(index, inverse, false, cx),
            }
        }
        if let Some((_, Some(address))) = left {
            let account = self.account_of(&self.mails[index]).to_string();
            self.block_again(&account, address, cx);
        }
    }

    pub(super) fn toggle_star(&mut self, cx: &mut Context<Self>) {
        if self.in_scheduled() {
            return;
        }
        if self.picked.len() >= 2 {
            let targets = self.targets();
            let starred = !targets.iter().all(|i| self.mails[*i].starred);
            self.gather(cx, |this, cx| {
                for index in targets {
                    if this.mails[index].starred != starred {
                        this.mails[index].starred = starred;
                        let change = if starred {
                            mail::Change::Star
                        } else {
                            mail::Change::Unstar
                        };
                        this.sync(index, change, false, cx);
                    }
                }
            });
            cx.notify();
            return;
        }
        let index = self.selected;
        if !self.visible().contains(&index) {
            return;
        }
        let starred = !self.mails[index].starred;
        self.mails[index].starred = starred;
        let change = if starred {
            mail::Change::Star
        } else {
            mail::Change::Unstar
        };
        self.sync(index, change, false, cx);
        // Starred first moves its row to the other section: kept in view.
        self.reveal_row.set(true);
        cx.notify();
    }

    /// Unread showed nothing (the open thread, read already, left out) and unread mail has
    /// come in: the first of it opens, as if Unread had opened it, so back in All the
    /// thread from before is open again.
    pub(super) fn open_new_unread(&mut self, cx: &mut Context<Self>) {
        if !self.unread_only || self.unread_left_out.is_none() {
            return;
        }
        let visible = self.visible();
        let Some(&first) = visible.first() else {
            return;
        };
        if visible.contains(&self.selected) {
            return;
        }
        self.selected = first;
        let picked = self.thread_key(&self.mails[first]);
        if let Some((_, was)) = &mut self.unread_return
            && was.is_none()
        {
            *was = Some(picked);
        }
        self.load_selected(cx);
    }

    pub(super) fn set_unread_only(&mut self, unread_only: bool, cx: &mut Context<Self>) {
        let switched = self.unread_only != unread_only;
        if switched {
            self.filter_gen += 1;
            self.filter_switched = Some(std::time::Instant::now());
        }
        let open = self.mails.get(self.selected).map(|m| self.thread_key(m));
        if switched && unread_only {
            // A thread read already is not unread: it is not listed there, and with nothing
            // unread nothing is open (the "Nothing unread" screen).
            self.unread_left_out = self
                .mails
                .get(self.selected)
                .filter(|m| !m.unread)
                .map(|m| self.thread_key(m));
        }
        self.unread_only = unread_only;
        let visible = self.visible();
        if !visible.contains(&self.selected) {
            // Kept as it is when nothing is listed, to open again back in All.
            if let Some(&first) = visible.first() {
                self.selected = first;
            }
        }
        let now = self.mails.get(self.selected).map(|m| self.thread_key(m));
        if switched && unread_only {
            self.unread_return = open.map(|before| {
                let picked = (now.as_ref() != Some(&before) && !visible.is_empty())
                    .then(|| now.clone())
                    .flatten();
                (before, picked)
            });
        } else if switched {
            self.unread_left_out = None;
            // Back in All: the thread that was open before Unread, unless another was
            // opened there.
            if let Some((before, picked)) = self.unread_return.take()
                && now == picked.or(Some(before.clone()))
                && let Some(index) =
                    (0..self.mails.len()).find(|&i| self.thread_key(&self.mails[i]) == before)
                && self.visible().contains(&index)
            {
                self.selected = index;
            }
        }
        self.load_selected(cx);
        cx.notify();
    }
}

/// When a snoozed thread comes back, as its row shows it: the weekday and time within the
/// week, the date after that.
pub(super) fn snooze_time(until_ms: i64) -> SharedString {
    let Some(when) = chrono::DateTime::from_timestamp_millis(until_ms) else {
        return SharedString::default();
    };
    let when = when.with_timezone(&chrono::Local);
    let soon = when - chrono::Local::now() < chrono::Duration::days(6);
    crate::when::local(
        when,
        if soon {
            crate::when::WEEKDAY_TIME
        } else {
            crate::when::DAY_MONTH
        },
    )
    .into()
}

/// A snoozed thread's chip: a clock (a bell for a reminder) and when it comes back, in amber.
pub(super) fn snooze_chip(t: &Theme, name: &'static str, when: SharedString) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(dp(4.))
        .px(dp(6.))
        .h(dp(18.))
        .rounded(dp(5.))
        .bg(t.amber.opacity(0.14))
        .child(icon(name, 11., t.amber))
        .child(mono(when, t.amber))
}

/// The snooze of the thread with this id in `account`, if one is kept here: its chip's icon
/// and text. `shown` is the account a snooze that names none is kept by.
pub(super) fn snooze_of<'a>(
    list: impl IntoIterator<Item = &'a Snooze>,
    shown: &str,
    account: &str,
    id: Option<&str>,
) -> Option<(&'static str, SharedString)> {
    let id = id?;
    list.into_iter()
        .find(|s| is_snooze_of(s, shown, account, id))
        .map(|s| {
            (
                if s.no_reply { "bell" } else { "clock" },
                snooze_day(s.until_ms),
            )
        })
}

/// The day a snoozed thread comes back, for its row's chip: the time if that is today,
/// else the date ("Nov 26").
pub(super) fn snooze_day(until_ms: i64) -> SharedString {
    let Some(when) = chrono::DateTime::from_timestamp_millis(until_ms) else {
        return SharedString::default();
    };
    let when = when.with_timezone(&chrono::Local);
    let today = when.date_naive() == chrono::Local::now().date_naive();
    crate::when::local(
        when,
        if today {
            crate::when::TIME
        } else {
            crate::when::DAY_MONTH
        },
    )
    .into()
}

// `wake` moved to the core, with the snoozes the iOS app keeps.
pub(super) use nimbra_core::snooze::wake;

/// A thread snoozed where it stays listed (`Nimbra::undo_in_place`): Undo cancels its
/// snooze and, if it was in its inbox, puts it back there.
#[derive(Clone)]
pub(super) struct InPlace {
    pub(super) account: String,
    pub(super) id: String,
    /// It was in its inbox, and snoozing took it out.
    pub(super) inbox: bool,
    /// The thread as it was, for when the list no longer has it.
    pub(super) mail: Mail,
}

/// The account a kept snooze is for: the one its row names, else the account whose list
/// keeps it (`keeper`).
pub(super) fn owner_of<'a>(snooze: &'a Snooze, keeper: &'a str) -> &'a str {
    snooze.mail.account.as_deref().unwrap_or(keeper)
}

/// Whether a snooze kept in `keeper`'s list is for thread `id` of `account`. By both: two
/// accounts' threads can have the same id (an IMAP thread's is its first Message-ID's).
pub(super) fn is_snooze_of(snooze: &Snooze, keeper: &str, account: &str, id: &str) -> bool {
    snooze.thread_id == id && owner_of(snooze, keeper) == account
}

/// Adds snoozes to the list `keeper` keeps, each replacing an earlier one of the same
/// thread of the same account (`snooze::put`, by account too).
pub(super) fn put_owned(list: &mut Vec<Snooze>, keeper: &str, new: &[Snooze]) {
    list.retain(|kept| {
        !new.iter()
            .any(|s| s.thread_id == kept.thread_id && owner_of(s, keeper) == owner_of(kept, keeper))
    });
    list.extend(new.iter().cloned());
}

/// The snoozes in `keeper`'s list that are another account's whose own list is open
/// (`open`), each with that account: they belong there.
pub(super) fn misfiled(
    list: &[Snooze],
    keeper: &str,
    open: impl Fn(&str) -> bool,
) -> Vec<(String, Snooze)> {
    list.iter()
        .filter_map(|s| {
            let owner = owner_of(s, keeper);
            (owner != keeper && open(owner)).then(|| (owner.to_string(), s.clone()))
        })
        .collect()
}

/// How long a snooze that could not be woken waits before the next try, after `failures`
/// tries in a row: 20 seconds (the checks' pace), doubling, at most 10 minutes.
pub(super) fn wake_backoff(failures: u32) -> std::time::Duration {
    const FIRST: u64 = 20;
    const MOST: u64 = 600;
    let doubled = FIRST.saturating_mul(1u64 << failures.saturating_sub(1).min(16));
    std::time::Duration::from_secs(doubled.min(MOST))
}

/// Threads to delete for good, by (thread id, account), put together by account in the
/// order first met, each with its account's client. An account with none (not connected)
/// is left out, its threads left as they are.
pub(super) fn group_by_account<C>(
    ids: &[(String, String)],
    mut client_for: impl FnMut(&str) -> Option<C>,
) -> Vec<(String, C, Vec<String>)> {
    let mut groups: Vec<(String, C, Vec<String>)> = Vec::new();
    for (id, account) in ids {
        match groups.iter_mut().find(|(a, _, _)| a == account) {
            Some((_, _, list)) => list.push(id.clone()),
            None => {
                let Some(client) = client_for(account) else {
                    continue;
                };
                groups.push((account.clone(), client, vec![id.clone()]));
            }
        }
    }
    groups
}

/// Of these threads, those of an account `group_by_account` kept: one left out is not
/// deleted, so it stays listed and kept on this computer.
pub(super) fn grouped<C>(
    ids: Vec<(String, String)>,
    groups: &[(String, C, Vec<String>)],
) -> Vec<(String, String)> {
    ids.into_iter()
        .filter(|(_, account)| groups.iter().any(|(a, _, _)| a == account))
        .collect()
}

/// The rows listing any of these threads, by (thread id, account): the same id in another
/// account is another thread. A row with no account is `shown`'s, as `account_of` has it.
pub(super) fn rows_listing(mails: &[Mail], ids: &[(String, String)], shown: &str) -> Vec<usize> {
    (0..mails.len())
        .filter(|&index| {
            let mail = &mails[index];
            let account = mail.account.as_deref().unwrap_or(shown);
            mail.id
                .as_ref()
                .is_some_and(|id| ids.iter().any(|(i, a)| i == id && a == account))
        })
        .collect()
}

/// Deletes each group's threads through its client, in order, until one fails. One the
/// server no longer has is deleted all the same. How many were deleted, or how many before
/// the failure, with its account and why.
pub(super) fn delete_each<C>(
    groups: &[(String, C, Vec<String>)],
    mut delete: impl FnMut(&C, &str) -> anyhow::Result<()>,
) -> Result<usize, (usize, String, anyhow::Error)> {
    let mut deleted = 0;
    for (account, client, list) in groups {
        for id in list {
            match delete(client, id) {
                Err(error) if !mail::is_gone(&error) => {
                    return Err((deleted, account.clone(), error));
                }
                _ => {}
            }
            deleted += 1;
        }
    }
    Ok(deleted)
}

/// The snoozes in `keeper`'s list due at `now_ms` that may be woken now: not being woken
/// already, and not waiting after a failed try (`wake_backoff`). Each by its own account's
/// key, as one set from All inboxes may be another account's.
pub(super) fn due_to_wake(
    snoozed: &[Snooze],
    keeper: &str,
    now_ms: i64,
    waking: &HashSet<ThreadKey>,
    failures: &HashMap<ThreadKey, (u32, std::time::Instant)>,
    now: std::time::Instant,
) -> Vec<Snooze> {
    snoozed
        .iter()
        .filter(|s| s.until_ms <= now_ms)
        .filter(|s| {
            let key = (s.thread_id.clone(), owner_of(s, keeper).to_string());
            !waking.contains(&key) && failures.get(&key).is_none_or(|(_, again)| *again <= now)
        })
        .cloned()
        .collect()
}

/// Takes a woken snooze out of `keeper`'s list: only that thread of `account`, and only at
/// the time it was woken for (snoozed again since, it stays).
pub(super) fn drop_woken(list: &mut Vec<Snooze>, keeper: &str, account: &str, woken: &Snooze) {
    list.retain(|s| {
        !is_snooze_of(s, keeper, account, &woken.thread_id) || s.until_ms != woken.until_ms
    });
}

/// Counts one more failed wake of `key`, and waits longer before the next (`wake_backoff`).
pub(super) fn note_wake_failure(
    failures: &mut HashMap<ThreadKey, (u32, std::time::Instant)>,
    key: ThreadKey,
    now: std::time::Instant,
) {
    let tries = failures.get(&key).map_or(0, |(n, _)| *n) + 1;
    failures.insert(key, (tries, now + wake_backoff(tries)));
}

/// After rows are marked `done`: they leave what is picked (one row left picked is no pick,
/// as when ⌘-click leaves one), and a selection no longer `visible` moves to the first row
/// that is, or 0 with none. Whether the selection moved.
pub(super) fn settle_after_done(
    done: &[bool],
    picked: &mut std::collections::BTreeSet<usize>,
    selected: &mut usize,
    visible: &[usize],
) -> bool {
    picked.retain(|i| !done[*i]);
    if picked.len() < 2 {
        picked.clear();
    }
    select_listed(selected, visible)
}

/// A selection no longer `visible` moves to the first row that is, or 0 with none. Whether
/// it moved.
pub(super) fn select_listed(selected: &mut usize, visible: &[usize]) -> bool {
    if visible.contains(selected) {
        return false;
    }
    *selected = visible.first().copied().unwrap_or(0);
    true
}

/// The rows listing a thread of one of these accounts. A row with no account is `shown`'s,
/// as `account_of` has it.
pub(super) fn rows_of_accounts(mails: &[Mail], accounts: &[String], shown: &str) -> Vec<usize> {
    (0..mails.len())
        .filter(|&index| {
            let account = mails[index].account.as_deref().unwrap_or(shown);
            accounts.iter().any(|a| a == account)
        })
        .collect()
}

/// Empties each account's bin through its client, in order, until one fails. How many
/// messages went in all, or how many before the failure, with its account and why.
pub(super) fn empty_each<C>(
    clients: &[(String, C)],
    mut empty: impl FnMut(&C) -> anyhow::Result<usize>,
) -> Result<usize, (usize, String, anyhow::Error)> {
    let mut deleted = 0;
    for (account, client) in clients {
        match empty(client) {
            Ok(count) => deleted += count,
            Err(error) => return Err((deleted, account.clone(), error)),
        }
    }
    Ok(deleted)
}

/// Trash or Spam, as the sidebar names it.
pub(super) fn bin_name(bin: mail::Bin) -> SharedString {
    match bin {
        mail::Bin::Spam => t!("actions-bin-spam"),
        mail::Bin::Trash => t!("actions-bin-trash"),
    }
}

/// A change that can move Drafts' count (`tally::drafts`), whose move Undo takes back as
/// it was (`Nimbra::drafted`).
fn moves_drafts(change: mail::Change) -> bool {
    matches!(
        change,
        mail::Change::Trash | mail::Change::Spam | mail::Change::Untrash | mail::Change::NotSpam
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_proton_message_is_named_by_its_own_id_and_an_imap_one_by_its_hash() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = crate::app::a11y_tests::launched_accessible(&mut app);
        nimbra.update(cx, |n, _| {
            use crate::app::app_tests::{account, imap_servers};
            let mut proton = account("aa", "me@proton.me", None);
            proton.proton = true;
            let servers = imap_servers("me@example.com");
            let imap = account("bb", "me@example.com", Some(servers));
            n.settings.accounts.extend([proton, imap]);
            let mut mail = n.mails[0].clone();
            mail.id = Some("t1".into());
            let mut header = mail.header.clone();
            header.key = "m1".into();
            header.message_id = "<a@example.com>".into();
            mail.account = Some("aa".into());
            let own = n.message_row_of(&mail, &header).expect("a row");
            assert_eq!(own, mail::message_row_id("t1", "m1"));
            mail.account = Some("bb".into());
            let hashed = n.message_row_of(&mail, &header).expect("a row");
            assert_ne!(hashed, own);
        });
    }

    fn snoozed(id: &str, account: Option<&str>, until: i64) -> Snooze {
        let row = crate::data::Row {
            id: Some(id.into()),
            account: account.map(Into::into),
            timestamp_ms: 5,
            ..Default::default()
        };
        Snooze::new(&row, until, false)
    }

    #[test]
    fn a_snooze_is_matched_by_its_account_and_its_thread() {
        // Kept by A: one of A's own (no account named) and one of B's with the same id.
        let own = snoozed("t1", None, 10);
        let other = snoozed("t1", Some("b"), 20);
        assert_eq!(owner_of(&own, "a"), "a");
        assert_eq!(owner_of(&other, "a"), "b");
        assert!(is_snooze_of(&own, "a", "a", "t1"));
        assert!(!is_snooze_of(&own, "a", "b", "t1"));
        assert!(is_snooze_of(&other, "a", "b", "t1"));
        assert!(!is_snooze_of(&other, "a", "a", "t1"));
        assert!(!is_snooze_of(&own, "a", "a", "t2"));
        // Snoozing B's again replaces B's only.
        let mut list = vec![own.clone(), other];
        put_owned(&mut list, "a", &[snoozed("t1", Some("b"), 30)]);
        assert_eq!(list.len(), 2);
        let times = |list: &[Snooze], account: &str| {
            list.iter()
                .filter(|s| owner_of(s, "a") == account)
                .map(|s| s.until_ms)
                .collect::<Vec<_>>()
        };
        assert_eq!((times(&list, "a"), times(&list, "b")), (vec![10], vec![30]));
        // A's own named with its account is A's all the same.
        put_owned(&mut list, "a", &[snoozed("t1", Some("a"), 40)]);
        assert_eq!((times(&list, "a"), times(&list, "b")), (vec![40], vec![30]));
    }

    #[test]
    fn a_snooze_kept_for_another_account_moves_once_its_list_is_open() {
        let list = vec![
            snoozed("t1", None, 10),
            snoozed("t2", Some("a"), 10),
            snoozed("t3", Some("b"), 10),
            snoozed("t4", Some("c"), 10),
        ];
        // B's store is open, C's is not: only B's moves, C's waits here.
        let moving = misfiled(&list, "a", |account| account == "b");
        let moved: Vec<(&str, &str)> = moving
            .iter()
            .map(|(owner, s)| (owner.as_str(), s.thread_id.as_str()))
            .collect();
        assert_eq!(moved, [("b", "t3")]);
        assert!(misfiled(&list, "a", |_| false).is_empty());
    }

    fn ids(list: &[Snooze]) -> Vec<(&str, i64)> {
        list.iter()
            .map(|s| (s.thread_id.as_str(), s.until_ms))
            .collect()
    }

    fn keys(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(id, account)| (id.to_string(), account.to_string()))
            .collect()
    }

    fn row(id: &str, account: Option<&str>) -> Mail {
        Mail::from(crate::data::Row {
            id: Some(id.into()),
            account: account.map(Into::into),
            ..Default::default()
        })
    }

    #[test]
    fn threads_to_delete_go_by_account_and_an_unconnected_one_is_left_out() {
        let ids = keys(&[("t1", "A"), ("t2", "B"), ("t3", "A"), ("t4", "off")]);
        let groups = group_by_account(&ids, |account| (account != "off").then_some(account.len()));
        let names: Vec<_> = groups
            .iter()
            .map(|(a, _, list)| (a.as_str(), list.clone()))
            .collect();
        assert_eq!(
            names,
            [
                ("A", vec!["t1".into(), "t3".into()]),
                ("B", vec!["t2".into()])
            ]
        );
    }

    #[test]
    fn an_unconnected_accounts_threads_are_not_taken_out_as_deleted() {
        let ids = keys(&[("t1", "A"), ("t2", "off"), ("t3", "A")]);
        let groups = group_by_account(&ids, |account| (account != "off").then_some(()));
        assert_eq!(grouped(ids, &groups), keys(&[("t1", "A"), ("t3", "A")]));
    }

    #[test]
    fn the_rows_deleted_are_those_threads_in_their_own_accounts() {
        // Shown: A. Row 0 is A's (no account named), row 1 B's with the same id.
        let mails = [
            row("t", None),
            row("t", Some("B")),
            row("u", Some("A")),
            row("v", None),
        ];
        assert_eq!(rows_listing(&mails, &keys(&[("t", "A")]), "A"), [0]);
        assert_eq!(
            rows_listing(&mails, &keys(&[("t", "B"), ("u", "A")]), "A"),
            [1, 2]
        );
        assert!(rows_listing(&mails, &keys(&[("v", "B")]), "A").is_empty());
    }

    #[test]
    fn emptying_takes_out_the_rows_of_the_accounts_emptied_only() {
        // Shown: A. Row 0 is A's (no account named).
        let mails = [row("t", None), row("u", Some("B")), row("v", Some("C"))];
        let accounts = ["A".to_string(), "C".to_string()];
        assert_eq!(rows_of_accounts(&mails, &accounts, "A"), [0, 2]);
        assert_eq!(rows_of_accounts(&mails, &accounts, "B"), [2]);
    }

    #[test]
    fn emptying_counts_every_accounts_messages() {
        let clients = [
            ("A".to_string(), 3),
            ("B".to_string(), 0),
            ("C".to_string(), 4),
        ];
        assert_eq!(empty_each(&clients, |n| Ok(*n)).ok(), Some(7));
    }

    #[test]
    fn emptying_stops_at_the_first_failure_and_says_whose_and_how_many_went() {
        let clients = [
            ("A".to_string(), 3),
            ("B".to_string(), 0),
            ("C".to_string(), 4),
        ];
        let mut asked = Vec::new();
        let result = empty_each(&clients, |n| {
            asked.push(*n);
            match n {
                0 => Err(anyhow::anyhow!("offline")),
                _ => Ok(*n),
            }
        });
        let (deleted, account, error) = result.expect_err("the failure");
        assert_eq!((deleted, account.as_str()), (3, "B"));
        assert_eq!(error.to_string(), "offline");
        assert_eq!(asked, [3, 0]);
    }

    #[test]
    fn a_thread_already_gone_from_the_server_counts_as_deleted() {
        let groups = [(
            "A".to_string(),
            (),
            vec!["t1".into(), "gone".into(), "t3".into()],
        )];
        let mut asked = Vec::new();
        let result = delete_each(&groups, |_, id| {
            asked.push(id.to_string());
            match id {
                "gone" => Err(anyhow::Error::new(mail::DraftGone)),
                _ => Ok(()),
            }
        });
        assert_eq!(result.ok(), Some(3));
        assert_eq!(asked, ["t1", "gone", "t3"]);
    }

    #[test]
    fn deleting_stops_at_the_first_failure_and_says_whose_and_how_many_went() {
        let groups = [
            ("A".to_string(), (), vec!["t1".into()]),
            (
                "B".to_string(),
                (),
                vec!["t2".into(), "bad".into(), "t4".into()],
            ),
        ];
        let mut asked = Vec::new();
        let result = delete_each(&groups, |_, id| {
            asked.push(id.to_string());
            match id {
                "bad" => Err(anyhow::anyhow!("offline")),
                _ => Ok(()),
            }
        });
        let (deleted, account, error) = result.expect_err("the failure");
        assert_eq!((deleted, account.as_str()), (2, "B"));
        assert_eq!(error.to_string(), "offline");
        assert_eq!(asked, ["t1", "t2", "bad"]);
    }

    #[test]
    fn a_snooze_wakes_once_its_time_has_come() {
        let list = [snoozed("t1", None, 100), snoozed("t2", None, 101)];
        let now = std::time::Instant::now();
        let due = due_to_wake(&list, "A", 100, &HashSet::new(), &HashMap::new(), now);
        assert_eq!(ids(&due), [("t1", 100)]);
    }

    #[test]
    fn a_snooze_being_woken_or_waiting_after_a_failure_is_left_for_now() {
        let list = [
            snoozed("waking", None, 1),
            snoozed("failed", None, 1),
            snoozed("failed-long-ago", None, 1),
        ];
        let now = std::time::Instant::now();
        let later = now + std::time::Duration::from_secs(20);
        let key = |id: &str| (id.to_string(), "A".to_string());
        let waking = [key("waking")].into();
        let failures = [
            (key("failed"), (1, later)),
            (key("failed-long-ago"), (3, now)),
        ]
        .into();
        let due = due_to_wake(&list, "A", 5, &waking, &failures, now);
        assert_eq!(ids(&due), [("failed-long-ago", 1)]);
    }

    #[test]
    fn another_accounts_thread_with_the_same_id_wakes_on_its_own() {
        // Kept by A: B's thread "t" is being woken, A's own "t" is not.
        let list = [snoozed("t", None, 1), snoozed("t", Some("B"), 1)];
        let waking = [("t".to_string(), "B".to_string())].into();
        let now = std::time::Instant::now();
        let due = due_to_wake(&list, "A", 5, &waking, &HashMap::new(), now);
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].mail.account, None);
    }

    #[test]
    fn a_woken_snooze_leaves_only_itself_and_not_one_set_again_since() {
        let woken = snoozed("t", None, 100);
        let mut list = vec![
            woken.clone(),
            snoozed("t", None, 900),      // snoozed again, to later
            snoozed("t", Some("B"), 100), // B's thread with the same id
            snoozed("u", None, 100),
        ];
        drop_woken(&mut list, "A", "A", &woken);
        assert_eq!(ids(&list), [("t", 900), ("t", 100), ("u", 100)]);
        assert_eq!(list[1].mail.account.as_deref(), Some("B"));
    }

    #[test]
    fn each_failed_wake_counts_and_waits_longer() {
        let key = ("t".to_string(), "A".to_string());
        let now = std::time::Instant::now();
        let mut failures = HashMap::new();
        note_wake_failure(&mut failures, key.clone(), now);
        assert_eq!(failures[&key], (1, now + wake_backoff(1)));
        note_wake_failure(&mut failures, key.clone(), now);
        assert_eq!(failures[&key], (2, now + wake_backoff(2)));
        assert!(wake_backoff(2) > wake_backoff(1));
    }

    #[test]
    fn rows_done_leave_the_picked_and_the_rest_stay_picked() {
        let done = [false, true, false, false];
        let mut picked = [0, 1, 2].into();
        let mut selected = 0;
        let moved = settle_after_done(&done, &mut picked, &mut selected, &[0, 2, 3]);
        assert_eq!(picked, [0, 2].into());
        assert_eq!((selected, moved), (0, false));
    }

    #[test]
    fn one_row_left_picked_is_no_pick() {
        let done = [true, false, true];
        let mut picked = [0, 1, 2].into();
        let mut selected = 1;
        settle_after_done(&done, &mut picked, &mut selected, &[1]);
        assert!(picked.is_empty());
        assert_eq!(selected, 1);
    }

    #[test]
    fn a_selection_no_longer_listed_moves_to_the_first_listed() {
        let done = [false, false, true, false];
        let mut picked = Default::default();
        let mut selected = 2;
        let moved = settle_after_done(&done, &mut picked, &mut selected, &[3, 0, 1]);
        // The list's order, not the rows': starred first.
        assert_eq!((selected, moved), (3, true));
    }

    #[test]
    fn with_nothing_listed_the_selection_is_the_first_row() {
        let done = [true, true];
        let mut picked = [0, 1].into();
        let mut selected = 1;
        let moved = settle_after_done(&done, &mut picked, &mut selected, &[]);
        assert!(picked.is_empty());
        assert_eq!((selected, moved), (0, true));
    }

    #[test]
    fn a_wake_that_fails_waits_longer_each_time() {
        let secs = |n| wake_backoff(n).as_secs();
        assert_eq!(secs(0), 20);
        assert_eq!(secs(1), 20);
        assert_eq!(secs(2), 40);
        assert_eq!(secs(3), 80);
        assert_eq!(secs(5), 320);
        assert_eq!(secs(6), 600);
        assert_eq!(secs(40), 600);
        assert_eq!(secs(u32::MAX), 600);
    }

    #[test]
    fn a_snooze_chip_shows_the_day_or_todays_time() {
        let at =
            |days: i64| (chrono::Local::now() + chrono::Duration::days(days)).timestamp_millis();
        let later = snooze_day(at(3));
        assert!(
            !later.contains(':') && later.split(' ').count() == 2,
            "{later}"
        );
        let soon = (chrono::Local::now() + chrono::Duration::minutes(1)).timestamp_millis();
        // Today (unless that minute is already tomorrow): a time.
        let today = snooze_day(soon);
        assert!(
            today.contains(':') || today.split(' ').count() == 2,
            "{today}"
        );
    }

    #[test]
    fn a_snooze_shows_its_weekday_soon_and_its_date_later() {
        let at =
            |days: i64| (chrono::Local::now() + chrono::Duration::days(days)).timestamp_millis();
        let soon = snooze_time(at(2));
        assert!(soon.contains(':'), "{soon}");
        let later = snooze_time(at(20));
        assert!(!later.contains(':'), "{later}");
    }
}
