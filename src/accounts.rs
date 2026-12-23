//! Accounts: signing in and out, connecting each one to its mail (Gmail with Google's
//! sign-in, IMAP and SMTP with a password or Microsoft's sign-in, or JMAP with an API
//! token: the keychain, its store, its connection), switching between them, and their
//! profile photos.

use super::*;
use crate::imap_mail::Credential;
use crate::settings::AccountRef;

// How an account with its own servers signs in, from the keychain: the engine's.
#[cfg(not(test))]
use nimbra_core::accounts::stored_credential;

/// Shown for a Microsoft account when Microsoft's sign-in is not set up on this Mac.
fn no_microsoft() -> SharedString {
    t!("accounts-no-microsoft")
}

/// How an account was left as another was shown (`Nimbra::left_views`): its open mailbox
/// and list (light, as `remember_mailbox` keeps it), the thread picked and how far the list
/// was scrolled, its own mailboxes' lists, and what they go on from. Switching back puts it
/// on screen at once; its store's read and a check bring it up to date after.
pub(super) struct LeftView {
    mailbox: View,
    /// The open label's id: label mailboxes go by position, which may move meanwhile.
    label: Option<String>,
    mails: Vec<Mail>,
    /// The thread picked, by (thread, account), and its row in `mails` as a fallback.
    open: Option<ThreadKey>,
    selected: usize,
    reader_idle: bool,
    scroll: gpui::Point<gpui::Pixels>,
    /// Its own mailboxes' lists kept for a return (not labels', which go by position).
    cache: Vec<(View, Vec<Mail>)>,
    next_pages: HashMap<View, String>,
    synced_to: HashMap<String, String>,
    account: SharedString,
    initials: SharedString,
}

/// A browser can finish after the account has been removed. The empty ID is
/// also a valid legacy Gmail account, so comparing account IDs alone is unsafe.
struct BrowserLogin {
    id: String,
    generation: u64,
    listed: bool,
}

impl BrowserLogin {
    fn new(app: &Nimbra) -> Self {
        Self {
            id: app.account_id.clone(),
            generation: app.account_gen,
            listed: app.account_ref(&app.account_id).is_some(),
        }
    }

    fn current(&self, shown: &str, generation: u64, listed: bool) -> bool {
        self.id == shown && self.generation == generation && (!self.listed || listed)
    }

    /// Gmail's exchange stores the token before returning. A switched-away
    /// account keeps it, but a removed one must not regain it: the token is
    /// forgotten off the UI thread, as signing out does (never revoked at Google, which
    /// would sign the account out of Nimbra on every other device too).
    /// Whether the sign-in that finished (`saved`: its token is in the keychain) belongs
    /// to an account removed meanwhile (`listed`: whether it is listed now), whose token must
    /// not stay.
    fn must_forget(&self, saved: bool, listed: bool) -> bool {
        saved && self.listed && !listed
    }

    fn accept_google(&self, app: &Nimbra, saved: bool) -> bool {
        let listed = app.account_ref(&self.id).is_some();
        if self.must_forget(saved, listed) {
            let removed = self.id.clone();
            std::thread::spawn(move || gmail::forget_refresh_token(&removed));
        }
        self.current(&app.account_id, app.account_gen, listed)
    }
}

impl Nimbra {
    /// Opens Google's consent page in the browser and waits for it in the background. For
    /// an account with its own servers, asks for its password again instead, and for a
    /// JMAP account its API token.
    pub(super) fn sign_in(&mut self, cx: &mut Context<Self>) {
        if self.is_microsoft(&self.account_id) {
            self.sign_in_to_microsoft_again(false, cx);
            return;
        }
        if matches!(
            self.kind_of(&self.account_id),
            Some(AccountKind::Imap | AccountKind::Jmap | AccountKind::Proton)
        ) {
            let account = self.account_id.clone();
            self.open_account_sheet(Some(account), cx);
            return;
        }
        let Some(config) = self.config.clone() else {
            return;
        };
        let login = BrowserLogin::new(self);
        let account = login.id.clone();
        let expected = self.email_of(&account);
        match gmail::SignIn::start(&config, false, expected.as_deref()) {
            Ok((pending, url)) => {
                cx.open_url(&url);
                self.status = Status::SigningIn;
                self.notice = None;
                cx.spawn(async move |this, cx| {
                    let result = cx
                        .background_executor()
                        .spawn(async move { pending.finish(&config, &account) })
                        .await;
                    this.update(cx, |this, cx| {
                        if !login.accept_google(this, result.is_ok()) {
                            return;
                        }
                        match result {
                            Ok(client) => {
                                this.connection = Some(this.signed_in_again(client));
                                this.save_waiting_drafts(cx);
                                this.open_store(cx);
                            }
                            // Given up on meanwhile (Use an app password, while it waited):
                            // nothing to say when Google's page times out.
                            Err(_) if this.status != Status::SigningIn => {}
                            Err(error) => {
                                this.status = Status::Failed(error_text(&error).into());
                                cx.notify();
                            }
                        }
                    })
                    .ok();
                })
                .detach();
            }
            Err(error) => self.status = Status::Failed(error_text(&error).into()),
        }
        cx.notify();
    }

    /// Sign in again for a Microsoft account whose sign-in ended: Microsoft in the browser,
    /// pointed at its address, which is the only one accepted. Nothing is saved until it
    /// comes back. `send`: it also asks to send through Microsoft (Mail.Send), for an
    /// account whose organization turned SMTP off; never asked otherwise, as an
    /// organization that allows only what its admin approved would refuse the sign-in.
    fn sign_in_to_microsoft_again(&mut self, send: bool, cx: &mut Context<Self>) {
        let Some(mut config) = self.microsoft.clone() else {
            self.status = Status::Failed(no_microsoft());
            cx.notify();
            return;
        };
        if send {
            config = config.with_send();
        }
        let login = BrowserLogin::new(self);
        let account = login.id.clone();
        let expected = self.email_of(&account);
        match crate::microsoft::SignIn::start(&config, expected.as_deref()) {
            Ok((pending, url)) => {
                cx.open_url(&url);
                self.status = Status::SigningIn;
                self.notice = None;
                cx.spawn(async move |this, cx| {
                    let result = cx
                        .background_executor()
                        .spawn(async move {
                            let (signed_in, tokens) = pending.finish(&config)?;
                            if let Some(expected) = &expected {
                                crate::microsoft::check_same_account(expected, &signed_in.email)?;
                            }
                            anyhow::Ok((signed_in, tokens))
                        })
                        .await;
                    this.update(cx, |this, cx| {
                        // Another account was switched to meanwhile: nothing is kept.
                        if !login.current(
                            &this.account_id,
                            this.account_gen,
                            this.account_ref(&account).is_some(),
                        ) {
                            return;
                        }
                        let kept = match result {
                            Ok((signed_in, tokens)) => this.keep_imap_account(
                                Some(account),
                                signed_in.email.clone(),
                                Credential::Microsoft(Arc::new(tokens)),
                                None,
                                signed_in.servers(),
                                false,
                                cx,
                            ),
                            Err(error) => Err(error_text(&error).into()),
                        };
                        if let Err(error) = kept {
                            this.status = Status::SignedOut;
                            this.say_failure(error);
                        }
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }
            Err(error) => self.status = Status::Failed(error_text(&error).into()),
        }
        cx.notify();
    }

    /// The account shown is not Gmail's API: it has its own servers (IMAP and SMTP) or a
    /// JMAP server, and none of Gmail's categories or its Important.
    pub(super) fn own_servers(&self) -> bool {
        self.not_gmail(&self.account_id)
    }

    /// Which kind an account is: `None` when it is not listed (yet: a Gmail sign-in being
    /// added is listed once its address is known).
    pub(super) fn kind_of(&self, id: &str) -> Option<AccountKind> {
        self.settings
            .accounts
            .iter()
            .find(|a| a.id == id)
            .map(AccountRef::kind)
    }

    /// A JMAP account that signs in with its password, not an API token (most servers
    /// other than Fastmail).
    pub(super) fn jmap_password(&self, id: &str) -> bool {
        self.settings
            .accounts
            .iter()
            .find(|a| a.id == id)
            .and_then(|a| a.jmap.as_ref())
            .is_some_and(|server| server.uses_password())
    }

    /// The account keeps mail in folders (IMAP, Microsoft, Proton): a message is in one, so it is
    /// a folder the app names, not a label. Gmail's labels and JMAP's mailboxes can be
    /// several on a message.
    pub(super) fn has_folders(&self, id: &str) -> bool {
        matches!(
            self.kind_of(id),
            Some(AccountKind::Imap | AccountKind::Microsoft | AccountKind::Proton)
        )
    }

    /// The account is listed and is not Gmail's API (IMAP, Microsoft or JMAP): it connects
    /// with what the keychain holds for it, without Google's sign-in.
    pub(super) fn not_gmail(&self, id: &str) -> bool {
        self.kind_of(id)
            .is_some_and(|kind| kind != AccountKind::Gmail)
    }

    /// An account's servers, if it is not Gmail.
    pub(super) fn servers_of(&self, id: &str) -> Option<crate::servers::Servers> {
        self.settings
            .accounts
            .iter()
            .find(|a| a.id == id)
            .and_then(|a| a.servers.clone())
    }

    /// The account signs in with Microsoft (its servers are Microsoft's).
    pub(super) fn is_microsoft(&self, id: &str) -> bool {
        self.settings
            .accounts
            .iter()
            .any(|a| a.id == id && nimbra_core::accounts::is_microsoft(a))
    }

    /// What reading an account's credential needs (see `stored_credential`): Microsoft's
    /// setup for a Microsoft account. `Err` when it is one and that is not set up here.
    fn credential_setup(&self, id: &str) -> Result<Option<crate::microsoft::Config>, ()> {
        if !self.is_microsoft(id) {
            return Ok(None);
        }
        self.microsoft.clone().map(Some).ok_or(())
    }

    /// Signs in to another Gmail account in the browser, then switches to it. The account
    /// shown stays as it is until that sign-in finishes.
    pub(super) fn add_google_account(&mut self, cx: &mut Context<Self>) {
        let Some(config) = self.config.clone() else {
            self.notice = Some(t!("accounts-google-not-set-up"));
            cx.notify();
            return;
        };
        let Ok(account) = mail::new_account_id() else {
            return;
        };
        match gmail::SignIn::start(&config, false, None) {
            Ok((pending, url)) => {
                cx.open_url(&url);
                self.notice = Some(t!("accounts-sign-in-other"));
                cx.spawn(async move |this, cx| {
                    let id = account.clone();
                    let result = cx
                        .background_executor()
                        .spawn(async move { pending.finish(&config, &id) })
                        .await;
                    this.update(cx, |this, cx| match result {
                        Ok(client) => {
                            this.reset_account(account, cx);
                            // A new account: its address is known once its profile is read.
                            this.connection = Some(crate::contacts::wrap(client, ""));
                            this.open_store(cx);
                        }
                        Err(error) => {
                            this.notice =
                                Some(t!("accounts-not-added", error = error_text(&error)));
                            cx.notify();
                        }
                    })
                    .ok();
                })
                .detach();
            }
            Err(error) => self.say_failure(error_text(&error)),
        }
        cx.notify();
    }

    /// Shows another of the accounts signed in on this Mac. One connected in the background
    /// (`connect_others`) with its store open is handed over as it is, and comes back as it
    /// was left (`LeftView`), at once; another connects first.
    pub(super) fn switch_account(&mut self, id: String, cx: &mut Context<Self>) {
        if self.sample_with_spaces() {
            self.switch_sample_account(id, cx);
            return;
        }
        self.leave_sidebar(cx);
        let reachable = self.config.is_some() || self.not_gmail(&id);
        if !reachable || id == self.account_id || !mail::is_account_id(&id) {
            return;
        }
        let began = std::time::Instant::now();
        let open = self
            .others
            .get(&id)
            .cloned()
            .zip(self.other_stores.get(&id).cloned());
        let db = self.db_of(&id);
        self.reset_account(id, cx);
        self.switch_began = Some(began);
        // Its labels as known (read from its store with the shown account's, or kept up to
        // date while it was not shown): the sidebar lists them from the switch's first
        // frame, not once its store is read again.
        if let Some(labels) = self.account_labels.get(&self.account_id) {
            self.labels = labels.clone();
            self.labels_listed = self.labels_whole.contains(&self.account_id);
        }
        match open {
            Some((client, store)) => {
                self.connection = Some(client);
                // Its counts as last known, kept up to date while it was not shown (its
                // store's are older, and not read again).
                if let Some(counts) = self.account_counts.get(&self.account_id) {
                    self.counts = counts.clone();
                }
                self.bring_back_view(cx);
                self.save_waiting_drafts(cx);
                self.reopen_store(super::mailbox::OpenStore { store, db }, cx);
                cx.notify();
            }
            None => {
                // Not connected, so not as it was left: it opens on its Inbox.
                self.left_views.remove(&self.account_id);
                self.connect(false, cx);
            }
        }
    }

    /// Keeps how the account shown is left (`LeftView`), as another is about to be shown.
    /// Only a list on screen whole (not a search, nor one loading).
    fn keep_left_view(&mut self) {
        let id = self.account_id.clone();
        self.left_views.remove(&id);
        if self.status != Status::Ready || self.is_demo() || self.mailbox.base() == View::Search {
            return;
        }
        // As `remember_mailbox` just kept it.
        let Some(mails) = self.cache.get(&self.mailbox).cloned() else {
            return;
        };
        let label = match self.mailbox {
            View::Label(index) => match self.labels.get(index) {
                Some(label) => Some(label.id.clone()),
                None => return,
            },
            _ => None,
        };
        let open = self
            .mails
            .get(self.selected)
            .filter(|_| !self.done.get(self.selected).copied().unwrap_or(false))
            .map(|mail| {
                (
                    super::message_window::key_of(mail),
                    self.account_of(mail).to_string(),
                )
            });
        let own = |view: &View| !view.is_every() && !matches!(view, View::Label(_));
        let cache = self
            .cache
            .iter()
            .filter(|(view, _)| own(view) && view.base() != View::Search)
            .map(|(view, mails)| (*view, mails.clone()))
            .collect();
        let next_pages = self
            .next_pages
            .iter()
            .filter(|(view, _)| own(view))
            .map(|(view, next)| (*view, next.clone()))
            .collect();
        self.left_views.insert(
            id,
            LeftView {
                mailbox: self.mailbox,
                label,
                mails,
                open,
                // Its place among the rows kept: those cleared from the list are not.
                selected: self.done[..self.selected.min(self.done.len())]
                    .iter()
                    .filter(|done| !**done)
                    .count(),
                reader_idle: self.reader_idle,
                scroll: self.list_scroll.offset(),
                cache,
                next_pages,
                synced_to: self.synced_to.clone(),
                account: self.account.clone(),
                initials: self.me_initials.clone(),
            },
        );
    }

    /// Puts the account just switched to back on screen as it was left (`keep_left_view`),
    /// with its labels and counts as last known (kept up to date while it was not shown).
    /// Without a `LeftView` (or one whose label is gone) nothing changes: its store's read
    /// shows its Inbox.
    fn bring_back_view(&mut self, cx: &mut Context<Self>) {
        let id = self.account_id.clone();
        let Some(left) = self.left_views.remove(&id) else {
            return;
        };
        let labels = self
            .labels_whole
            .contains(&id)
            .then(|| self.account_labels.get(&id).cloned())
            .flatten();
        let mailbox = match &left.label {
            Some(label) => {
                let index = labels
                    .as_ref()
                    .and_then(|labels| labels.iter().position(|l| &l.id == label));
                match index {
                    Some(index) => View::Label(index),
                    None => return,
                }
            }
            None => left.mailbox,
        };
        if let Some(labels) = labels {
            self.labels = labels;
            self.labels_listed = true;
        }
        self.account = left.account;
        self.me_initials = left.initials;
        self.synced_to = left.synced_to;
        self.next_pages = left.next_pages;
        for (view, mails) in left.cache {
            self.cache.entry(view).or_insert(mails);
        }
        // Every account's mailboxes outlived the switch, and may be newer than when it left.
        let mut mails = match self.cache.get(&mailbox) {
            Some(mails) if mailbox.is_every() => mails.clone(),
            _ => left.mails,
        };
        // With what was changed here since (in every account's mailboxes), as
        // `show_listed` lists a kept list.
        self.pending.apply(
            mailbox,
            &id,
            &mut mails,
            false,
            |_| false,
            |m| m.account.clone().unwrap_or_else(|| id.clone()),
            |a| spaces::in_shown_space(&self.settings, a),
        );
        if !self.hidden_drafts.is_empty() {
            mails.retain(|m| {
                let account = m.account.clone().unwrap_or_else(|| id.clone());
                m.id.clone()
                    .is_none_or(|thread| !self.hidden_drafts.contains_key(&(thread, account)))
            });
        }
        self.cache.insert(mailbox, mails.clone());
        self.mailbox = mailbox;
        self.done = vec![false; mails.len()];
        self.mails = mails;
        self.selected = left
            .open
            .and_then(|(thread, account)| self.row_of(&thread, &account))
            .unwrap_or_else(|| left.selected.min(self.mails.len().saturating_sub(1)));
        self.reader_idle = left.reader_idle;
        self.list_scroll.set_offset(left.scroll);
        self.loaded();
        self.load_selected(cx);
    }

    /// What reads `id`'s connection from its settings and saved sign-in, as at launch: its
    /// servers' or token's, or Google's. `None` when it cannot be read (not an account
    /// here, or Google is not set up); `Some(Err)` when its Microsoft sign-in cannot be.
    fn reader(&self, id: &str) -> Option<Result<Reader, ()>> {
        let account = self
            .settings
            .accounts
            .iter()
            .find(|a| a.id == id)
            .cloned()?;
        if self.not_gmail(id) {
            let Ok(microsoft) = self.credential_setup(id) else {
                return Some(Err(()));
            };
            return Some(Ok(Box::new(move || {
                stored_connection(&account, microsoft.as_ref())
            })));
        }
        let config = self.config.clone()?;
        let email = self.email_of(id).unwrap_or_default();
        Some(Ok(Box::new(move || {
            Ok(gmail::stored_refresh_token(&account.id)?.map(|token| {
                crate::contacts::wrap(
                    gmail::Client::new(config, token, account.id.clone())
                        .with_address(&email)
                        .with_mailboxes(&account.mailboxes),
                    &email,
                )
            }))
        })))
    }

    /// Connects the account shown with its saved sign-in. `sign_in` is for when there is
    /// none: whether to go on to Google, as the button that asked for it says.
    pub(super) fn connect(&mut self, sign_in: bool, cx: &mut Context<Self>) {
        let id = self.account_id.clone();
        let generation = self.account_gen;
        // Read at launch, while the window was made: in its first frame.
        if let Some(read) = prefetch::connection(&id, false) {
            self.connected(generation, &id, read, sign_in, cx);
            return;
        }
        let read = match self.reader(&id) {
            Some(Ok(read)) => read,
            Some(Err(())) => {
                self.status = Status::Failed(no_microsoft());
                cx.notify();
                return;
            }
            None => return,
        };
        let prefetched = prefetch::reading(&id);
        let reading = self.read_keychain(cx);
        // Started now, not when the main thread is next free (a launch keeps it busy).
        let key = id.clone();
        let connection = cx.background_executor().spawn(async move {
            let _reading = reading;
            // Still being read from launch: that, not the keychain a second time.
            match prefetched
                .then(|| prefetch::connection(&key, true))
                .flatten()
            {
                Some(read) => read,
                None => read(),
            }
        });
        cx.spawn(async move |this, cx| {
            let connection = connection.await;
            this.update(cx, |this, cx| {
                this.connected(generation, &id, connection, sign_in, cx);
            })
            .ok();
        })
        .detach();
    }

    /// The keychain read for `connect`: signed in (the store opens), or not.
    pub(super) fn connected(
        &mut self,
        generation: u64,
        id: &str,
        connection: anyhow::Result<Option<Arc<mail::Client>>>,
        sign_in: bool,
        cx: &mut Context<Self>,
    ) {
        if self.account_gen != generation || self.account_id != id || self.connection.is_some() {
            return;
        }
        match after_keychain(&connection, sign_in) {
            Keychain::Found => {
                self.connection = connection.ok().flatten();
                self.save_waiting_drafts(cx);
                self.open_store(cx);
            }
            Keychain::SignIn => self.sign_in(cx),
            Keychain::SignedOut => self.status = Status::SignedOut,
            Keychain::Refused => {
                let why = match &connection {
                    Err(error) => {
                        eprintln!("nimbra: {error:#}");
                        crate::app::keyring_unavailable(error)
                    }
                    Ok(_) => None,
                };
                self.status = Status::Failed(why.unwrap_or_else(keychain_refused));
            }
        }
        cx.notify();
    }

    /// Counts a read of the keychain. One with no answer is never given up on, as macOS
    /// can be asking for the password, but after a while the screen says what is waited for.
    pub(super) fn read_keychain(&mut self, cx: &mut Context<Self>) -> leaving::Working {
        self.keychain_slow = false;
        let generation = self.account_gen;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(KEYCHAIN_WAIT).await;
            this.update(cx, |this, cx| {
                if this.account_gen == generation && this.keychain.any() {
                    this.keychain_slow = true;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
        self.keychain.begin()
    }

    pub(super) fn waiting_for_keychain(&self) -> bool {
        self.status == Status::Loading
            && self.store.is_none()
            && self.keychain_slow
            && self.keychain.any()
    }

    /// The status screen's Try again.
    pub(super) fn try_again(&mut self, cx: &mut Context<Self>) {
        if self.connection.is_none() {
            self.status = Status::Loading;
            self.connect(true, cx);
        } else if self.store.is_none() {
            // Asks the keychain again.
            self.open_store(cx);
        } else {
            self.fetch_inbox(cx);
        }
        cx.notify();
    }

    /// Opens a connection to every signed-in account that is not shown (their sign-ins are
    /// in the keychain). Accounts already connected are left as they are.
    pub(super) fn connect_others(&mut self, cx: &mut Context<Self>) {
        let config = self.config.clone();
        let missing = to_connect(self.settings.on_accounts(), &self.account_id, |id| {
            self.others.contains_key(id)
        });
        if missing.is_empty() {
            return;
        }
        // Accounts with their own servers sign in with a password or Microsoft, and JMAP
        // ones with an API token; Gmail ones with Google.
        let (own, missing): (Vec<String>, Vec<String>) =
            missing.into_iter().partition(|id| self.not_gmail(id));
        // A Microsoft account without Microsoft's setup here waits until it is shown.
        let own: Vec<(AccountRef, Option<crate::microsoft::Config>)> = own
            .into_iter()
            .filter_map(|id| {
                let account = self.settings.accounts.iter().find(|a| a.id == id)?;
                Some((account.clone(), self.credential_setup(&id).ok()?))
            })
            .collect();
        if !own.is_empty() {
            cx.spawn(async move |this, cx| {
                let found = cx
                    .background_executor()
                    .spawn(async move {
                        own.into_iter()
                            .filter_map(|(account, microsoft)| {
                                let connection =
                                    stored_connection(&account, microsoft.as_ref()).ok()??;
                                Some((connection, account))
                            })
                            .collect::<Vec<_>>()
                    })
                    .await;
                this.update(cx, |this, cx| {
                    for (connection, account) in found {
                        let id = account.id.clone();
                        // Built from settings changed since: the connection asked for after
                        // the change takes its place (`reconnect`).
                        if id != this.account_id
                            && !this.others.contains_key(&id)
                            && this.not_gmail(&id)
                            && !this.settings.is_off(&id)
                            && this.reads_as(&account)
                        {
                            this.others.insert(id.clone(), connection);
                            this.open_other_store(id.clone(), cx);
                            this.file_copies_chosen(&id, cx);
                        }
                    }
                    this.save_waiting_drafts(cx);
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
        let Some(config) = config else {
            return;
        };
        if missing.is_empty() {
            return;
        }
        cx.spawn(async move |this, cx| {
            let found = cx
                .background_executor()
                .spawn(async move {
                    missing
                        .into_iter()
                        .filter_map(|id| Some((gmail::stored_refresh_token(&id).ok()??, id)))
                        .map(|(token, id)| (id, token))
                        .collect::<Vec<_>>()
                })
                .await;
            this.update(cx, |this, cx| {
                for (id, token) in found {
                    if id != this.account_id && this.settings.on_accounts().any(|a| a.id == id) {
                        let email = this.email_of(&id).unwrap_or_default();
                        let mailboxes = this
                            .settings
                            .accounts
                            .iter()
                            .find(|a| a.id == id)
                            .map(|a| a.mailboxes.clone())
                            .unwrap_or_default();
                        let client = gmail::Client::new(config.clone(), token, id.clone())
                            .with_address(&email)
                            .with_mailboxes(&mailboxes);
                        this.others
                            .insert(id.clone(), crate::contacts::wrap(client, &email));
                        this.open_other_store(id, cx);
                    }
                }
                this.save_waiting_drafts(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Opens the store of a connected account that is not shown.
    fn open_other_store(&self, account: String, cx: &mut Context<Self>) {
        let Some(client) = self.others.get(&account).cloned() else {
            return;
        };
        let window = super::kept::window_of(&self.settings, &account);
        let inbox_record = super::record(View::Inbox, self.messages_in(View::Inbox));
        cx.spawn(async move |this, cx| {
            let key = account.clone();
            let opened = cx
                .background_executor()
                .spawn(async move {
                    let store = Arc::new(crate::store::Store::open_quietly(&key)?);
                    if nimbra_core::outbox::recover(&store).is_err() {
                        eprintln!("nimbra: could not queue the changes left on their way");
                    }
                    client.keep_rows_in(&store);
                    let waiting = super::queue::Waiting::of(
                        &store.load::<Outbox>("outbox").unwrap_or_default().changes,
                    );
                    let snoozed: Vec<Snooze> =
                        store.load(nimbra_core::snooze::LIST).unwrap_or_default();
                    let inbox_empty = crate::store::Store::saved_empty(&key, &inbox_record);
                    let db = Self::open_db(&store, window);
                    let tally = store.load::<crate::tally::Kept>(crate::tally::RECORD);
                    // Its labels as its store last kept them, for every account's mailboxes:
                    // read here, as the window waits on nothing it reads (`refresh_every_labels`).
                    let labels = store.load::<Saved>("meta").map(|saved| saved.labels);
                    anyhow::Ok((store, waiting, snoozed, inbox_empty, db, tally, labels))
                })
                .await;
            let Ok((store, waiting, snoozed, inbox_empty, db, tally, labels)) = opened else {
                return;
            };
            this.update(cx, |this, cx| {
                // Not if it was opened or signed out meanwhile.
                if account != this.account_id && this.others.contains_key(&account) {
                    if !waiting.is_empty() {
                        this.away_waiting.insert(account.clone());
                        this.away_queue.insert(account.clone(), waiting);
                        cx.notify();
                    }
                    this.other_stores.insert(account.clone(), store);
                    if let Some(labels) = labels {
                        this.read_labels(&account, labels);
                        cx.notify();
                    }
                    // Its counts last known, until its first check: in the sidebar, its
                    // row and the badge from launch. Not again when read with the shown
                    // account's store (`keep_elsewhere`), or counted since.
                    if let Some(kept) = tally
                        && !this.tallies_kept.contains_key(&account)
                    {
                        this.restore_tally(&account, kept);
                        cx.notify();
                    }
                    if let Some(db) = db {
                        this.db_opened(account.clone(), db, cx);
                    }
                    // What this app saved since, if anything, knows better.
                    this.inboxes_saved_empty
                        .entry(account.clone())
                        .or_insert(inbox_empty);
                    this.snoozed_away.insert(account.clone(), (0, snoozed));
                    this.read_snoozed_elsewhere();
                    // Snoozes kept elsewhere for this account move to its own list.
                    this.refile_snoozes();
                    this.scan_contacts(account.clone(), cx);
                    // Every account's mailbox on screen lists again, with this one's mail.
                    this.other_store_opened(&account, cx);
                    // Its send-later list, for Scheduled and the checks before a conversion.
                    this.read_scheduled_away(cx);
                    this.load_photo(account, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// The connection for an account: the shown one, or another signed-in one.
    /// Reads the people of the account's newest sent and received mail for address
    /// suggestions, once per account and session, a page every `SCAN_PAUSE` (Gmail's
    /// quota is the user's). It carries on from where it got to before, and stops for the
    /// session at the first failure (offline: the next launch tries again), or once the
    /// account's connection is not this one any more (signed out, removed).
    pub(super) fn scan_contacts(&mut self, account: String, cx: &mut Context<Self>) {
        let Some(client) = self.client_for(Some(&account)) else {
            return;
        };
        if client.contacts().is_none() || !self.contacts_scans.insert(account.clone()) {
            return;
        }
        cx.spawn(async move |this, cx| {
            loop {
                // Also before the first page: the mailbox loading at launch goes first.
                cx.background_executor()
                    .timer(crate::contacts::SCAN_PAUSE)
                    .await;
                let same = this
                    .update(cx, |this, _| {
                        this.client_for(Some(&account)).is_some_and(|now| {
                            std::ptr::addr_eq(Arc::as_ptr(&now), Arc::as_ptr(&client))
                        })
                    })
                    .unwrap_or(false);
                if !same {
                    break;
                }
                let step = {
                    let client = client.clone();
                    cx.background_executor()
                        .spawn(async move {
                            match client.contacts() {
                                Some(contacts) => contacts.scan_step(&*client),
                                None => Ok(false),
                            }
                        })
                        .await
                };
                match step {
                    Ok(true) => {}
                    Ok(false) => break,
                    Err(error) => {
                        eprintln!("nimbra: could not read the people of past mail: {error:#}");
                        break;
                    }
                }
            }
            this.update(cx, |this, _| this.contacts_scans.remove(&account))
                .ok();
        })
        .detach();
    }

    /// A new Gmail sign-in to the account shown, as the connection to keep: it carries on
    /// with the people the one it replaces learnt (`contacts.rs`).
    fn signed_in_again(&self, client: gmail::Client) -> Arc<mail::Client> {
        match self.connection.as_ref().and_then(|c| c.contacts()) {
            Some(contacts) => crate::contacts::wrap_sharing(client, contacts.clone()),
            None => {
                crate::contacts::wrap(client, &self.email_of(&self.account_id).unwrap_or_default())
            }
        }
    }

    pub(super) fn client_for(&self, account: Option<&str>) -> Option<Arc<mail::Client>> {
        match account {
            Some(id) if id != self.account_id => self.others.get(id).cloned(),
            _ => self.connection.clone(),
        }
    }

    /// The connection for the thread in row `index` (its own account in All inboxes).
    pub(super) fn client_at(&self, index: usize) -> Option<Arc<mail::Client>> {
        let mail = self.mails.get(index)?;
        // A row made up for a new draft is not in the provider: nothing to ask it.
        // Nor is a scheduled message's row (`scheduled_view`).
        if mail
            .id
            .as_deref()
            .is_some_and(|id| super::composer::made_up(id) || super::scheduled_row(id))
        {
            return None;
        }
        self.client_for(mail.account.as_deref())
    }

    /// Clears everything that belongs to the account shown, and makes `id` the account shown.
    pub(super) fn reset_account(&mut self, id: String, cx: &mut Context<Self>) {
        self.close_menu_window(cx);
        self.close_undo(cx);
        // What is being written is saved to its account's Drafts.
        self.close_compose(cx);
        self.keep_composers_accounts(&id);
        // Every account's mailboxes (All inboxes, and every account's Sent, Trash…) are the
        // same whichever account is shown: they outlive a switch, so that they do not load
        // again each time. Not for an account being added (its mail is not in them), and
        // without the mail of one signed out.
        self.remember_mailbox();
        if self.account_id != id && self.account_ref(&self.account_id).is_some() {
            self.keep_left_view();
        }
        let listed = |account: &str| self.settings.accounts.iter().any(|a| a.id == account);
        let every: Vec<(View, Vec<Mail>)> = if listed(&id) {
            self.cache
                .iter()
                .filter(|(view, _)| view.is_every())
                .map(|(view, mails)| {
                    let kept = mails
                        .iter()
                        .filter(|mail| mail.account.as_deref().is_some_and(listed))
                        .cloned()
                        .collect();
                    (*view, kept)
                })
                .collect()
        } else {
            Vec::new()
        };
        let all_inboxes_whole = self.all_inboxes_whole;
        // While it was shown its count was kept in `counts`: hand that on, or the sidebar
        // and the Dock go back to the number from before it was shown.
        if listed(&self.account_id) && self.counts.contains_key("INBOX") {
            let unread = self.inbox_unread();
            self.account_unread.insert(self.account_id.clone(), unread);
        }
        // Its other counts too, for the sidebar's counts of every account's mailboxes.
        if listed(&self.account_id) && !self.counts.is_empty() {
            self.account_counts
                .insert(self.account_id.clone(), self.counts.clone());
        }
        self.account_gen += 1;
        // The account shown so far stays connected (All inboxes, new-mail checks).
        // The first account's id is "": it is an account like the others.
        if let Some(client) = self.connection.take()
            && self
                .settings
                .accounts
                .iter()
                .any(|a| a.id == self.account_id)
        {
            self.others.insert(self.account_id.clone(), client);
            if let Some(store) = self.store.take() {
                if !self.outbox.changes.is_empty() {
                    self.away_waiting.insert(self.account_id.clone());
                    self.away_queue.insert(
                        self.account_id.clone(),
                        super::queue::Waiting::of(&self.outbox.changes),
                    );
                }
                self.other_stores.insert(self.account_id.clone(), store);
                // Its labels as read or listed while it was shown, for every account's
                // mailboxes, even none left: without reading its store back. When they never
                // were, what was known stays.
                let labels = std::mem::take(&mut self.labels);
                if std::mem::take(&mut self.labels_listed) {
                    self.account_labels.insert(self.account_id.clone(), labels);
                    self.labels_whole.insert(self.account_id.clone());
                }
                // Its list as kept here, which is its store's (changes are handed over).
                let snoozed = std::mem::take(&mut self.snoozed);
                self.snoozed_away
                    .insert(self.account_id.clone(), (0, snoozed));
            }
        }
        self.others.remove(&id);
        self.other_stores.remove(&id);
        self.snoozed_away.remove(&id);
        self.away_waiting.remove(&id);
        self.away_queue.remove(&id);
        let reading_queue = self.outbox_pending.take().is_some();
        self.opening = None;
        // Another account opens on its Inbox: not on where the window was at launch, which
        // would take it back to that mailbox (its Drafts, say) once its store opens.
        self.restore_place = None;
        let left = self.account_id.clone();
        // Its record can say empty from before mail came while another account was shown
        // (it is written while its Inbox is listed): mail known here goes first, or the
        // switch flashes Inbox zero until its store opens.
        self.inbox_saved_empty = !self.inbox_known_full(&id)
            && crate::store::Store::saved_empty(
                &id,
                &record(View::Inbox, self.messages_in(View::Inbox)),
            );
        self.account_id = id.clone();
        self.settings.active = id;
        self.save_settings(cx);
        self.connection = None;
        self.store = None;
        self.inbox_rows_saved = None;
        self.status = Status::Loading;
        self.checks.forget();
        // A question that is still up for the account left is not this one's.
        self.keychain = Underway::default();
        self.keychain_slow = false;
        // What was on its way is for the other account, and its answer is dropped.
        self.prefetching = false;
        self.loading_more = false;
        self.body_failed.clear();
        self.mailbox = View::Inbox;
        self.mails.clear();
        self.done.clear();
        self.history.clear();
        self.history_groups.clear();
        // Rows taken out of the lists let go of here would go back in this account's. Every
        // account's lists stay, and so do theirs.
        self.pruned.retain(|_, rows| {
            rows.retain(|(view, _)| view.is_every());
            !rows.is_empty()
        });
        self.cache.clear();
        self.counts.clear();
        self.labels.clear();
        self.labels_listed = false;
        self.synced_to.clear();
        self.scheduled.clear();
        self.sending_scheduled.clear();
        self.snoozed.clear();
        self.waking.clear();
        let unkept = std::mem::take(&mut self.outbox.changes);
        if !self.other_stores.contains_key(&left) && !unkept.is_empty() {
            self.homeless.insert(left.clone(), unkept);
        } else if reading_queue && !unkept.is_empty() {
            // Queued while its store's queue was read, so in no store yet: after that one.
            self.queue_away(&left, unkept, cx);
        }
        self.outbox = Outbox {
            changes: self.homeless.remove(&self.account_id).unwrap_or_default(),
            ..Outbox::default()
        };
        self.offline = false;
        self.stop_retrying();
        self.picked.clear();
        // Asked about the other account's threads and labels, whose ids mean others here.
        self.confirm = None;
        self.new_label = None;
        self.next_pages.clear();
        self.forget_checked();
        self.more_failed.clear();
        self.back.clear();
        self.forward.clear();
        self.selected = 0;
        self.palette = false;
        self.removed_by.clear();
        self.drafted.clear();
        self.moved.clear();
        self.left_folder.clear();
        crate::integration::end_pauses();
        self.details = None;
        self.open_when_listed = None;
        self.undo_in_place = None;
        self.undo_nested = None;
        self.wake_failures.clear();
        self.search_opened = None;
        self.search_found_here = None;
        self.html_shown = None;
        self.mail_views.clear();
        // Other accounts' changes stay (every account's mailboxes still list them); label
        // mailboxes go by position, which is another account's now.
        self.pending.forget_labels();
        self.print_view = None;
        self.account = "".into();
        self.me_initials = "".into();
        for (view, mails) in every {
            if view == View::ALL_INBOXES {
                self.all_inboxes_whole = all_inboxes_whole;
            }
            self.cache.insert(view, mails);
        }
        // Left before its store had opened.
        if !self.other_stores.contains_key(&left) {
            self.open_other_store(left, cx);
        }
        self.pending_focus = Some(self.focus.clone());
        cx.notify();
    }

    /// Whether `id`'s Inbox is known to hold mail without asking its store: unread counted
    /// for it, or its threads in All inboxes.
    fn inbox_known_full(&self, id: &str) -> bool {
        let unread = self.account_unread.get(id).is_some_and(|n| *n > 0);
        let listed = self
            .cache
            .get(&View::ALL_INBOXES)
            .is_some_and(|mails| mails.iter().any(|mail| mail.account.as_deref() == Some(id)));
        unread || listed
    }

    /// Remembers the account shown in the account list (once its address is known). Signing
    /// in to an account that is already listed keeps the existing entry.
    pub(super) fn remember_account(&mut self, email: &str, cx: &mut Context<Self>) {
        let id = self.account_id.clone();
        if let Some(other) =
            nimbra_core::accounts::duplicate_of(&self.settings, email, &id).map(|a| a.id.clone())
        {
            // The same Google account twice: drop the new sign-in, show the existing one,
            // turned on again if it was off.
            if nimbra_core::accounts::turn_on(&mut self.settings, &other) {
                self.save_settings(cx);
            }
            let duplicate = id.clone();
            std::thread::spawn(move || nimbra_core::accounts::forget_secrets_and_mail(&duplicate));
            self.notice = Some(t!("accounts-already-there"));
            self.switch_account(other, cx);
            return;
        }
        match self.settings.accounts.iter_mut().find(|a| a.id == id) {
            Some(entry) if entry.email == email => return,
            Some(entry) => entry.email = email.to_string(),
            None => {
                self.settings.accounts.push(crate::settings::AccountRef {
                    mailboxes: Default::default(),
                    shared_mailboxes: Vec::new(),
                    // Added in the Space shown.
                    space: self.shown_space(),
                    nickname: String::new(),
                    color: None,
                    id: id.clone(),
                    email: email.to_string(),
                    name: String::new(),
                    servers: None,
                    oauth: None,
                    aliases: Vec::new(),
                    jmap: None,
                    proton: false,
                    own: Default::default(),
                });
                self.settings
                    .add_sent_with_signature(&id, &t!("settings-signature-sent-with"));
                self.start_first_sync(&id, cx);
            }
        }
        self.settings.active = id;
        self.save_settings(cx);
    }

    /// An account's picture: the one shown from what is kept on this Mac first (the one the
    /// user chose, else the provider's, else the photo on the user's own card in Apple
    /// Contacts while it is on and the card lists the address, else its Gravatar while that
    /// source is on), then the provider's current one, kept for next time
    /// (`accounts::refresh_photo`, which asks Gravatar for the account's own address only
    /// when neither the provider nor the card has one and the source is on). Once per
    /// account per session, shown or not.
    pub(super) fn load_photo(&mut self, account: String, cx: &mut Context<Self>) {
        let client = self.client_for(Some(&account));
        let store = self.store_of(&account);
        if (client.is_none() && store.is_none()) || !self.photos_asked.insert(account.clone()) {
            return;
        }
        let gravatar_on = self.own_gravatar_on();
        let email = self.email_of(&account).unwrap_or_default();
        cx.spawn(async move |this, cx| {
            if let Some(store) = store.clone() {
                let email_kept = email.clone();
                let (shown, chosen) = cx
                    .background_executor()
                    .spawn(async move {
                        let card = crate::system_contacts::my_photo(&email_kept);
                        (
                            nimbra_core::accounts::shown_photo(&store, card, gravatar_on)
                                .and_then(|(_, bytes)| photo_image(bytes)),
                            nimbra_core::accounts::chosen_photo(&store).is_some(),
                        )
                    })
                    .await;
                this.update(cx, |this, cx| {
                    if !this.keeps(&account) {
                        return;
                    }
                    this.set_chosen(&account, chosen);
                    match shown {
                        Some(image) => this.photos.insert(account.clone(), image),
                        None => this.photos.remove(&account),
                    };
                    cx.notify();
                })
                .ok();
            }
            let Some(client) = client else {
                // Not connected yet: asked again once it is.
                this.update(cx, |this, _| this.photos_asked.remove(&account))
                    .ok();
                return;
            };
            let fetched = cx
                .background_executor()
                .spawn(async move {
                    // Read on this Mac, off the main thread.
                    let card = crate::system_contacts::my_photo(&email);
                    match &store {
                        Some(store) => nimbra_core::accounts::refresh_photo(
                            store,
                            &*client,
                            &email,
                            card,
                            gravatar_on,
                        ),
                        None => client.profile_photo(),
                    }
                    .map(|photo| match photo {
                        mail::Photo::Image(bytes) => (PhotoAnswer::Theirs, photo_image(bytes)),
                        mail::Photo::Unchecked(bytes) => {
                            (PhotoAnswer::Unchecked, photo_image(bytes))
                        }
                        mail::Photo::NoPhoto => (PhotoAnswer::None, None),
                        mail::Photo::NotAllowed => (PhotoAnswer::NotAllowed, None),
                    })
                })
                .await;
            this.update(cx, |this, cx| {
                // Signed out meanwhile: nothing of it stays.
                if !this.keeps(&account) {
                    return;
                }
                let (answer, image) = match fetched {
                    Ok(answered) => answered,
                    Err(error) => {
                        // Never the address or the photo's link.
                        eprintln!("nimbra: profile photo not loaded ({error})");
                        this.photos_asked.remove(&account); // asked again next time
                        return;
                    }
                };
                if let Some(image) = image {
                    this.photos.insert(account.clone(), image);
                } else if answer == PhotoAnswer::None {
                    this.photos.remove(&account);
                }
                // Whatever Settings said was coming has come.
                if this
                    .account_hint
                    .as_ref()
                    .is_some_and(|(id, _)| *id == account)
                {
                    this.account_hint = None;
                }
                this.photo_answers.insert(account, answer);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Whether the Gravatar source is on (Settings › Appearance › Profile Pictures), which
    /// also asks Gravatar for the picture of the user's own addresses.
    pub(super) fn own_gravatar_on(&self) -> bool {
        nimbra_core::avatars::enabled(&self.settings.avatar_sources)
            .contains(&nimbra_core::avatars::Source::Gravatar)
    }

    /// Notes whether the account has a picture the user chose (Settings › Accounts: the ×
    /// on a chosen picture).
    fn set_chosen(&mut self, account: &str, chosen: bool) {
        if chosen {
            self.chosen_photos.insert(account.to_string());
        } else {
            self.chosen_photos.remove(account);
        }
    }

    /// Every account's picture asked for again: the Gravatar source was turned on or off.
    pub(super) fn reload_photos(&mut self, cx: &mut Context<Self>) {
        let accounts: Vec<String> = self
            .settings
            .accounts
            .iter()
            .map(|a| a.id.clone())
            .collect();
        for account in accounts {
            self.photo_answers.remove(&account);
            self.photos_asked.remove(&account);
            // What is kept answers first (`shown_photo`), Gravatar's left out once it is off.
            self.load_photo(account, cx);
        }
        cx.notify();
    }

    /// Settings › Accounts, a click on an account's picture: the macOS open panel, for an
    /// image file.
    /// The file is read and checked off the main thread (`accounts::choose_photo`: a PNG,
    /// JPEG, GIF or WebP of at most 1 MB), kept in the account's encrypted store and never
    /// sent anywhere. What went wrong is said plainly.
    pub(super) fn choose_account_picture(&mut self, account: String, cx: &mut Context<Self>) {
        let Some(store) = self.store_of(&account) else {
            self.picture_error = Some((account, t!("accounts-picture-not-yet")));
            cx.notify();
            return;
        };
        let picked = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(t!("accounts-choose")),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = picked.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let chosen = cx
                .background_executor()
                .spawn(async move {
                    read_picture(&path)
                        .and_then(|bytes| keep_picture(&store, bytes))
                        .map(photo_image)
                })
                .await;
            this.update(cx, |this, cx| {
                if !this.keeps(&account) {
                    return;
                }
                match chosen {
                    Ok(image) => {
                        this.set_chosen(&account, true);
                        if let Some(image) = image {
                            this.photos.insert(account.clone(), image);
                        }
                        // The chosen picture answers for the account now.
                        this.photo_answers.insert(account, PhotoAnswer::Theirs);
                        this.picture_error = None;
                    }
                    Err(error) => this.picture_error = Some((account, error_text(&error).into())),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Settings › Accounts › Sign in again, on a Microsoft account that signed in before
    /// Nimbra asked for its profile: Microsoft's sign-in again (in the browser, from the main
    /// window, which comes forward), after which its photo is asked for anew.
    pub(super) fn sign_in_again_for_photo(&mut self, account: String, cx: &mut Context<Self>) {
        if !self.is_microsoft(&account) {
            return;
        }
        if account != self.account_id {
            self.switch_account(account.clone(), cx);
        }
        self.photo_answers.remove(&account);
        self.photos_asked.remove(&account);
        self.account_hint = Some((account, t!("accounts-continues-in-browser")));
        crate::show_main_window(cx);
        self.sign_in_to_microsoft_again(false, cx);
    }

    /// Sign in again on a failed send's notice, for a Microsoft account whose organization
    /// turned SMTP off (`smtp::TurnedOff`): Microsoft's sign-in, asking to send through
    /// Microsoft too, with that account shown. Sending again then goes that way.
    pub(super) fn sign_in_again_to_send(&mut self, account: String, cx: &mut Context<Self>) {
        if !self.is_microsoft(&account) {
            return;
        }
        if account != self.account_id {
            self.switch_account(account.clone(), cx);
        }
        self.account_hint = Some((account, t!("accounts-continues-in-browser")));
        crate::show_main_window(cx);
        self.sign_in_to_microsoft_again(true, cx);
    }

    /// Settings › Accounts › an account › Sign in again: Google's or Microsoft's sign-in
    /// (in the browser, from the main window, which comes forward, with that account shown);
    /// for an account with its own servers or a JMAP one, the form for its servers and
    /// password or its token, here in Settings.
    pub(super) fn sign_in_again(&mut self, account: String, cx: &mut Context<Self>) {
        if matches!(
            self.kind_of(&account),
            Some(AccountKind::Imap | AccountKind::Jmap | AccountKind::Proton)
        ) && !self.is_microsoft(&account)
        {
            self.open_token_form_in_settings(account, cx);
            return;
        }
        if account != self.account_id {
            self.switch_account(account.clone(), cx);
        }
        self.account_hint = Some((account, t!("accounts-continues-in-browser")));
        crate::show_main_window(cx);
        self.sign_in(cx);
    }

    /// Settings › Accounts, the × on a chosen picture: forgets the picture the user chose,
    /// and the provider's or Gravatar's shows again.
    pub(super) fn remove_account_picture(&mut self, account: String, cx: &mut Context<Self>) {
        let Some(store) = self.store_of(&account) else {
            return;
        };
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .spawn(async move { nimbra_core::accounts::clear_chosen_photo(&store) })
                .await;
            this.update(cx, |this, cx| {
                if !this.keeps(&account) {
                    return;
                }
                this.chosen_photos.remove(&account);
                this.picture_error = None;
                this.photo_answers.remove(&account);
                this.photos_asked.remove(&account);
                this.load_photo(account, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Settings › Accounts › Check again.
    pub(super) fn check_photo_again(&mut self, cx: &mut Context<Self>) {
        let account = self.account_id.clone();
        self.photo_answers.remove(&account);
        self.photos_asked.remove(&account);
        self.load_photo(account, cx);
        cx.notify();
    }

    /// Forgets an account's photo, as it is signed out.
    pub(super) fn forget_photo(&mut self, account: &str) {
        self.photos.remove(account);
        self.chosen_photos.remove(account);
        self.photo_answers.remove(account);
        self.photos_asked.remove(account);
    }

    /// The address an account has, to point signing in again at and to check it by.
    pub(super) fn email_of(&self, account: &str) -> Option<String> {
        self.settings
            .accounts
            .iter()
            .find(|a| a.id == account && a.email.contains('@'))
            .map(|a| a.email.clone())
    }

    /// Settings › Accounts: signs in again to add the profile (name and photo) to this
    /// account's sign-in, then shows the photo.
    pub(super) fn allow_profile_photo(&mut self, cx: &mut Context<Self>) {
        let Some(config) = self.config.clone() else {
            return;
        };
        let login = BrowserLogin::new(self);
        let account = login.id.clone();
        let expected = self.email_of(&account);
        match gmail::SignIn::start(&config, false, expected.as_deref()) {
            Ok((pending, url)) => {
                cx.open_url(&url);
                self.notice = Some(t!("accounts-allow-profile"));
                cx.spawn(async move |this, cx| {
                    let result = cx
                        .background_executor()
                        .spawn(async move { pending.finish(&config, &account) })
                        .await;
                    this.update(cx, |this, cx| {
                        if !login.accept_google(this, result.is_ok()) {
                            return;
                        }
                        match result {
                            Ok(client) => {
                                this.connection = Some(this.signed_in_again(client));
                                this.save_waiting_drafts(cx);
                                this.notice = None;
                                this.check_photo_again(cx);
                            }
                            Err(error) => {
                                this.say_failure(t!(
                                    "accounts-photo-not-added",
                                    error = error_text(&error)
                                ));
                                cx.notify();
                            }
                        }
                    })
                    .ok();
                })
                .detach();
            }
            Err(error) => self.say_failure(error_text(&error)),
        }
        cx.notify();
    }

    /// Puts a new listing on screen, keeping downloaded thread contents, the open thread and
    /// threads cleared in the meantime, then saves it. Scrolled down, what is on screen
    /// stays where it is (`list_anchor`).
    pub(super) fn install(&mut self, fresh: Vec<Mail>, cx: &mut Context<Self>) {
        let anchor = self.list_anchor();
        let mut fresh = fresh;
        // The search result opened from the search panel, open while the servers' results
        // it belongs to were on their way (the kept mail's came first, `search_kept_first`),
        // stays listed and open though they do not have it.
        if self.mailbox.base() == View::Search
            && self.open_when_listed.is_none()
            && let Some(opened) = &self.search_opened
            && let Some(open) = self.mails.get(self.selected)
            && self.done.get(self.selected) != Some(&true)
            && self.thread_key(open) == self.thread_key(opened)
            && !fresh
                .iter()
                .any(|m| self.thread_key(m) == self.thread_key(open))
        {
            fresh.insert(0, open.clone());
        }
        // With what was changed here and is not listed yet (`pending`): what left this
        // mailbox elsewhere is left out, but the rows cleared here stay for Undo.
        let shown = self.account_id.clone();
        let cleared: HashSet<ThreadKey> = self
            .history
            .iter()
            .filter_map(|&i| self.mails.get(i))
            .filter_map(|m| Some((m.id.clone()?, self.account_of(m).to_string())))
            .collect();
        let key_of = |m: &Mail| -> Option<ThreadKey> {
            Some((
                m.id.clone()?,
                m.account.clone().unwrap_or_else(|| shown.clone()),
            ))
        };
        self.pending.apply(
            self.mailbox,
            &shown,
            &mut fresh,
            true,
            |m| key_of(m).is_some_and(|key| cleared.contains(&key)),
            |m| m.account.clone().unwrap_or_else(|| shown.clone()),
            |a| spaces::in_shown_space(&self.settings, a),
        );
        // Rows made up for new drafts give way to Gmail's own once it lists them.
        self.drop_made_up_listed(&mut fresh);
        // For the chips of other accounts' snoozed threads (All inboxes), and Snoozed.
        self.read_snoozed_elsewhere();
        // Snoozed lists Gmail's own snoozed threads and the ones snoozed here; Reminders,
        // only the ones here.
        if matches!(self.mailbox.base(), View::Snoozed | View::Reminders) {
            for mail in self.snoozed_rows(self.mailbox.base() == View::Reminders) {
                if !fresh.iter().any(|m| m.id.is_some() && m.id == mail.id) {
                    fresh.push(mail);
                }
            }
            fresh.sort_by_key(|m| std::cmp::Reverse(m.timestamp_ms));
        }
        if inbox_like(self.mailbox) {
            self.unsnooze_answered(&fresh);
        }
        // Everything kept by position follows its thread into the new list.
        let relisted = crate::listing::relist(
            &self.mails,
            fresh,
            &self.history,
            |m| {
                let elsewhere = m.account.as_deref().filter(|account| *account != shown);
                (message_window::key(m), elsewhere)
            },
            |m| m.timestamp_ms,
        );
        // The open conversation as the reader shows it, should it be listed anew below.
        let open = self
            .mails
            .get(self.selected)
            .filter(|m| m.loaded && !self.reader_waits())
            .cloned();
        self.mails = crate::data::merge(&self.mails, relisted.list);
        let now = |row: usize| relisted.moved.get(row).copied().flatten();
        // Listed with another preview (an IMAP check has a longer one) or a new message, it
        // has no content until `load_selected` below has read it: the reader shows what it
        // had meanwhile, where it went blank.
        if let Some(open) = open
            && now(self.selected).is_some_and(|row| !self.mails[row].loaded)
        {
            self.held = Some(open);
        }
        for &position in relisted.back.iter().rev() {
            self.forget_cleared(position, cx);
        }
        // All found: a cleared thread is never dropped from the list.
        self.history = self.history.iter().filter_map(|&row| now(row)).collect();
        self.done = vec![false; self.mails.len()];
        for i in &self.history {
            self.done[*i] = true;
        }
        // Discarded drafts stay hidden while their delete is on its way, and until the
        // listing no longer has them.
        if !self.hidden_drafts.is_empty() {
            let mut listed = std::collections::HashSet::new();
            for (i, mail) in self.mails.iter().enumerate() {
                let Some(id) = mail.id.clone() else {
                    continue;
                };
                let key = (id, self.account_of(mail).to_string());
                if self.hidden_drafts.contains_key(&key) {
                    self.done[i] = true;
                    listed.insert(key);
                }
            }
            self.hidden_drafts
                .retain(|key, deleted| !*deleted || listed.contains(key));
        }
        self.picked = self.picked.iter().filter_map(|&row| now(row)).collect();
        self.selected = now(self.selected).unwrap_or(0);
        // One picked row left is simply the open one (as when ⌘-click leaves one).
        if self.picked.len() < 2
            && let Some(only) = self.picked.pop_first()
        {
            self.selected = only;
        }
        if self.done.get(self.selected) == Some(&true) {
            self.selected = self.visible().first().copied().unwrap_or(0);
        }
        if let Some(anchor) = anchor {
            self.hold_anchor(anchor);
        }
        self.back.clear();
        self.forward.clear();
        if self.notice != self.must_show {
            self.notice = None;
        }
        self.loaded();
        self.cache.insert(self.mailbox, self.listed_light());
        self.count_listed();
        self.persist(cx);
        self.fill_found_rows(cx);
        self.prefetch(cx);
        let opened = self.search_opened.take();
        if let Some(mut wanted) = self.open_when_listed.take()
            && !self.open_listed(&wanted.account, &wanted.id, cx)
        {
            if self.mailbox.base() == View::Search
                && let Some(mail) = opened
                && mail.id.as_deref() == Some(wanted.id.as_str())
                && self.account_of(&mail) == wanted.account
            {
                // Not in Gmail's results (another folder, or further down): kept at the top.
                self.mails.insert(0, mail);
                self.done.insert(0, false);
                self.history.iter_mut().for_each(|row| *row += 1);
                self.picked = self.picked.iter().map(|row| row + 1).collect();
                // Opened in place, not as a step to go Back from: the history was just
                // cleared, and the row that was open may not exist (an empty listing).
                self.selected = 0;
                self.open_selected(cx);
                self.show_list(false, cx);
            } else if wanted.missed() {
                // Not listed yet (the server lags behind a notification): the next ones.
                self.open_when_listed = Some(wanted);
            }
        }
        // Counts only; never log addresses, subjects or message text.
        eprintln!(
            "nimbra: {:?} listed ({} threads, {} already in memory, {} sidebar counts)",
            self.mailbox,
            self.mails.len(),
            self.mails.iter().filter(|m| m.loaded).count(),
            self.counts.len()
        );
        // What listing it took is let go.
        crate::memory::settle();
        self.load_selected(cx);
        cx.notify();
    }

    /// Signs in again in the browser, this time also allowing permanent deletion, then
    /// deletes the threads that were waiting.
    pub(super) fn grant_full_access(&mut self, granted: Granted, cx: &mut Context<Self>) {
        let Some(config) = self.config.clone() else {
            return;
        };
        let login = BrowserLogin::new(self);
        let account = login.id.clone();
        let expected = self.email_of(&account);
        match gmail::SignIn::start(&config, true, expected.as_deref()) {
            Ok((pending, url)) => {
                cx.open_url(&url);
                self.notice = Some(t!("accounts-allow-deletion"));
                cx.spawn(async move |this, cx| {
                    let result = cx
                        .background_executor()
                        .spawn(async move { pending.finish(&config, &account) })
                        .await;
                    this.update(cx, |this, cx| {
                        if !login.accept_google(this, result.is_ok()) {
                            return;
                        }
                        match result {
                            Ok(client) => {
                                this.connection = Some(this.signed_in_again(client));
                                this.save_waiting_drafts(cx);
                                match granted {
                                    Granted::Delete(ids) => this.delete_forever(ids, cx),
                                    Granted::Empty(bin) => {
                                        let account = this.account_id.clone();
                                        this.empty_bin(bin, vec![account], cx)
                                    }
                                }
                            }
                            Err(error) => {
                                this.say_failure(t!(
                                    "accounts-nothing-deleted",
                                    error = error_text(&error)
                                ));
                                cx.notify();
                            }
                        }
                    })
                    .ok();
                })
                .detach();
            }
            Err(error) => self.say_failure(error_text(&error)),
        }
        cx.notify();
    }

    /// Settings › Accounts: moves an account to another place in the list (by dragging).
    /// The order is the sidebar's, All inboxes' and From's.
    pub(super) fn move_account(&mut self, id: &str, to: usize, cx: &mut Context<Self>) {
        if self.settings.move_account(id, to) {
            self.save_settings(cx);
            cx.notify();
        }
    }

    /// Settings › Accounts › Make default.
    pub(super) fn set_default_account(&mut self, id: String, cx: &mut Context<Self>) {
        if !self.settings.on_accounts().any(|a| a.id == id) {
            return;
        }
        self.settings.default_account = Some(id.clone());
        self.save_settings(cx);
        self.load_photo(id, cx);
        cx.notify();
    }

    /// Settings › Privacy › Clear all: forgets the mail kept on this Mac for every account
    /// (the servers are untouched), the senders' pictures and what came from Apple
    /// Contacts, and loads the open mailbox again.
    pub(super) fn clear_local_mail(&mut self, cx: &mut Context<Self>) {
        let (on, off): (Vec<String>, Vec<String>) = self
            .settings
            .accounts
            .iter()
            .map(|a| a.id.clone())
            .partition(|id| !self.settings.is_off(id));
        for account in &on {
            self.clear_kept_of(account);
        }
        // Those turned off have no store open: each is opened for it, off the main thread
        // (its key is read from the keychain).
        if !off.is_empty() {
            std::thread::spawn(move || {
                for account in off {
                    if let Ok(store) = crate::store::Store::open_quietly(&account) {
                        clear_store(&Arc::new(store));
                    }
                }
            });
        }
        self.clear_pictures(cx);
        // What Nimbra kept from Apple Contacts goes too, and the switch goes off.
        self.reset_apple_contacts(cx);
        self.mail_cleared(cx);
    }

    /// Settings › Accounts › an account › Clear: forgets the mail kept on this Mac for
    /// `account` alone. It stays signed in; the other accounts, the senders' pictures and
    /// Apple Contacts are left as they are.
    pub(super) fn clear_account_mail(&mut self, account: String, cx: &mut Context<Self>) {
        self.clear_kept_of(&account);
        if account == self.account_id {
            self.mail_cleared(cx);
        } else {
            self.notice = Some(t!("accounts-cleared"));
            cx.notify();
        }
    }

    /// Empties `account`'s record store and mail database (each through its writer, so
    /// what is read after finds them empty, and the database gives its space back) and
    /// its connection's rows. The picture the user chose is theirs, not kept mail: it is
    /// written back after the clear, in the writer's order (as
    /// `accounts::clear_kept_mail` does).
    fn clear_kept_of(&mut self, account: &str) {
        self.left_views.remove(account);
        if account == self.account_id {
            self.inbox_rows_saved = None;
        }
        if let Some(store) = self.store_of(account) {
            clear_store(&store);
        }
        if let Some(client) = self.client_for(Some(account)) {
            client.forget_rows();
        }
    }

    /// After the shown account's kept mail is cleared: what the window holds of it goes,
    /// and the open mailbox loads again from the server.
    fn mail_cleared(&mut self, cx: &mut Context<Self>) {
        self.cache.clear();
        self.left_views.clear();
        self.synced_to.clear();
        self.notify_feeds.remove(&self.account_id);
        self.forget_checked();
        self.notice = Some(t!("accounts-cleared"));
        self.fetch_inbox(cx);
        cx.notify();
    }

    /// Settings › Accounts › Remove: takes an account off this Mac. Its sign-in (Google's, the
    /// password, or Microsoft's), the mail kept for it and its key are deleted; the mail on
    /// its server is not touched. The account shown signs out as before; any other goes
    /// without switching away from what is open.
    pub(super) fn remove_account(&mut self, account: String, cx: &mut Context<Self>) {
        if account == self.account_id {
            self.sign_out(cx);
            return;
        }
        let Some(email) = self
            .settings
            .accounts
            .iter()
            .find(|a| a.id == account)
            .map(|a| a.email.clone())
        else {
            return;
        };
        // As signing out: a message on its way waits to finish first.
        if still_sending(&self.sends, &self.queue, &account) {
            self.notice = Some(t!("accounts-still-sending"));
            cx.notify();
            return;
        }
        self.abandon_sends(&account);
        let gone = account.clone();
        std::thread::spawn(move || {
            nimbra_core::accounts::sign_out(&gone);
            forget_previews(&gone);
        });
        nimbra_core::accounts::remove(&mut self.settings, &account);
        self.detach_account(&account);
        self.save_settings(cx);
        // Every account's mailboxes kept so far still have its mail.
        self.forget_every();
        // The one open: listed again, or, with one account left on (in the Space), its inbox.
        if self.mailbox.is_every() {
            if self.settings.space_accounts().count() < 2 {
                self.select_mailbox(View::Inbox, cx);
            } else {
                self.refresh(cx);
            }
        }
        self.notice = Some(t!("accounts-removed", email = &email));
        cx.notify();
    }

    /// Settings › Accounts › an account's switch, off: it is no longer checked and leaves
    /// the main window. Its sign-in, kept mail and settings stay for when it is on again.
    /// The last account on stays on.
    pub(super) fn turn_account_off(&mut self, account: String, cx: &mut Context<Self>) {
        // Shown next: another of its Space's, else any.
        let Some(next) = self
            .settings
            .space_accounts()
            .chain(self.settings.on_accounts())
            .find(|a| a.id != account)
            .map(|a| a.id.clone())
        else {
            return;
        };
        let Some(email) = self
            .email_of(&account)
            .filter(|_| !self.settings.is_off(&account))
        else {
            return;
        };
        // A message on its way finishes first.
        if still_sending(&self.sends, &self.queue, &account) {
            self.notice = Some(t!("accounts-still-sending-off"));
            cx.notify();
            return;
        }
        // The one shown is left first, as for any other, so what it has still to do goes
        // to its store and waits there until it is on again.
        if account == self.account_id {
            self.switch_account(next, cx);
            if account == self.account_id {
                return;
            }
            self.follow_shown_space(cx);
        }
        if !nimbra_core::accounts::turn_off(&mut self.settings, &account) {
            return;
        }
        self.detach_account(&account);
        self.save_settings(cx);
        // Every account's mailboxes kept so far still have its mail.
        self.forget_every();
        // The one open: listed again, or, with one account left on (in the Space), its inbox.
        if self.mailbox.is_every() {
            if self.settings.space_accounts().count() < 2 {
                self.select_mailbox(View::Inbox, cx);
            } else {
                self.refresh(cx);
            }
        }
        self.tell(t!("accounts-turned-off", email = &email));
        cx.notify();
    }

    /// Settings › Accounts › an account's switch, on: back in the main window, connected
    /// and checked again, so what changed on its server meanwhile comes in.
    pub(super) fn turn_account_on(&mut self, account: String, cx: &mut Context<Self>) {
        if !nimbra_core::accounts::turn_on(&mut self.settings, &account) {
            return;
        }
        self.save_settings(cx);
        self.connect_others(cx);
        // Every account's mailboxes kept so far lack its mail.
        self.forget_every();
        if self.mailbox.is_every() {
            self.refresh(cx);
        }
        cx.notify();
    }

    pub(super) fn detach_account(&mut self, account: &str) {
        self.forget_space_rows(account);
        self.forget_db(account);
        self.left_views.remove(account);
        self.others.remove(account);
        self.notify_feeds.remove(account);
        self.forget_photo(account);
        self.other_stores.remove(account);
        self.snoozed_away.remove(account);
        self.scheduled_away.remove(account);
        self.away_waiting.remove(account);
        self.away_queue.remove(account);
        self.account_unread.remove(account);
        self.unread_elsewhere.remove(account);
        self.tallies_kept.remove(account);
        self.tally.forget(account);
        self.account_counts.remove(account);
        self.inboxes_saved_empty.remove(account);
        // Signing out or removing it deletes its certificate (`forget_secrets_and_mail`).
        self.certificates.remove(account);
        self.forget_openpgp_of(account);
        self.snoozed_elsewhere
            .retain(|s| s.mail.account.as_deref() != Some(account));
    }

    /// Signs out: ends a Google sign-in at Google, forgets the sign-in (Google's, the password,
    /// or Microsoft's) and removes the mail kept on this Mac and its key. Settings (signature,
    /// theme) stay.
    pub(super) fn sign_out(&mut self, cx: &mut Context<Self>) {
        let account = self.account_id.clone();
        // Signing out deletes what is kept of it: a message on its way finishes first.
        if still_sending(&self.sends, &self.queue, &account) {
            self.notice = Some(t!("accounts-still-sending"));
            cx.notify();
            return;
        }
        self.abandon_sends(&account);
        let gone = account.clone();
        std::thread::spawn(move || {
            nimbra_core::accounts::sign_out(&gone);
            forget_previews(&gone);
        });
        self.forget_space_rows(&account);
        self.settings.accounts.retain(|a| a.id != account);
        self.settings.muted_accounts.remove(&account);
        self.settings.off_accounts.remove(&account);
        // The last account on gone, the first one turned off comes on (and is shown below),
        // rather than Nimbra signing out with accounts still here.
        let none_on = self.settings.on_accounts().next().is_none();
        if none_on && let Some(first) = self.settings.accounts.first().map(|a| a.id.clone()) {
            nimbra_core::accounts::turn_on(&mut self.settings, &first);
            self.save_settings(cx);
        }
        self.forget_db(&account);
        self.left_views.remove(&account);
        self.others.remove(&account);
        self.notify_feeds.remove(&account);
        self.forget_photo(&account);
        self.other_stores.remove(&account);
        self.snoozed_away.remove(&account);
        self.away_waiting.remove(&account);
        self.away_queue.remove(&account);
        self.account_unread.remove(&account);
        self.unread_elsewhere.remove(&account);
        self.tallies_kept.remove(&account);
        self.account_counts.remove(&account);
        self.tally.forget(&account);
        self.inboxes_saved_empty.remove(&account);
        // Another account is signed in: show that one.
        // Another of its Space's first, else any (the Space follows it).
        let next = self
            .settings
            .space_accounts()
            .chain(self.settings.on_accounts())
            .next()
            .map(|a| a.id.clone());
        if let Some(next) = next {
            self.switch_account(next, cx);
            self.follow_shown_space(cx);
            // Said until the user moves on: the other account's list arriving keeps it.
            self.tell(t!("accounts-signed-out-other"));
            return;
        }
        // No switch_account/reset_account follows the last removal. Invalidate
        // late browser and mailbox callbacks here too.
        self.account_gen += 1;
        self.settings.active = String::new();
        self.account_id = String::new();
        self.save_settings(cx);
        // The last account: what Nimbra kept from Apple Contacts goes, and the switch goes off.
        self.reset_apple_contacts(cx);
        self.connection = None;
        self.store = None;
        self.inbox_rows_saved = None;
        // An answer still on its way must not bring the removed mail back.
        self.checks.forget();
        self.offline = false;
        self.stop_retrying();
        // Whoever signs in next must not send this account's queue.
        self.outbox = Outbox::default();
        self.outbox_pending = None;
        self.next_pages.clear();
        self.forget_checked();
        self.cache.clear();
        self.mails.clear();
        self.done.clear();
        self.history.clear();
        self.picked.clear();
        self.history_groups.clear();
        self.back.clear();
        self.forward.clear();
        self.scheduled.clear();
        self.parked.clear();
        self.drop_composers(cx);
        self.selected = 0;
        self.palette = false;
        self.account = "".into();
        self.status = Status::SignedOut;
        self.notice = Some(t!("accounts-signed-out"));
        cx.notify();
    }

    /// Whether an error ends the shown account's sign-in. Other accounts' connections are in
    /// use too (All inboxes, message windows, requests from before a switch): theirs do not.
    pub(super) fn shown_signed_out(&self, error: &anyhow::Error) -> bool {
        error
            .downcast_ref::<mail::SignedOut>()
            .is_some_and(|e| e.account.is_empty() || e.account == self.account_id)
    }

    /// Settings › Accounts › a Microsoft account › Shared mailboxes › Add: what checks that
    /// Microsoft lets the account's user into `address` (`check_shared_mailbox`), to run
    /// off the main thread. `Err` with why it can't be asked: no such account here, or
    /// Microsoft's sign-in not set up on this Mac.
    pub(super) fn shared_mailbox_check(
        &self,
        account: &str,
        address: String,
    ) -> Result<impl FnOnce() -> anyhow::Result<()> + Send + 'static, SharedString> {
        let entry = self
            .settings
            .accounts
            .iter()
            .find(|a| a.id == account)
            .cloned()
            .ok_or_else(|| t!("errors-signed-out"))?;
        let microsoft = self
            .credential_setup(account)
            .map_err(|()| no_microsoft())?;
        Ok(move || check_shared_mailbox(&entry, microsoft.as_ref(), &address))
    }

    /// Adds a shared mailbox to a Microsoft account (`AccountRef::add_shared_mailbox`),
    /// once checked, saves it, and connects the account again with it. Refused as
    /// `add_shared_mailbox` refuses.
    pub(super) fn add_shared_mailbox(
        &mut self,
        account: &str,
        address: &str,
        cx: &mut Context<Self>,
    ) -> Result<(), crate::settings::SharedMailboxRefused> {
        let Some(entry) = self.settings.accounts.iter_mut().find(|a| a.id == account) else {
            return Ok(());
        };
        entry.add_shared_mailbox(address)?;
        self.save_settings(cx);
        self.reconnect(account, cx);
        cx.notify();
        Ok(())
    }

    /// Takes a shared mailbox off a Microsoft account, saves it, and connects the account
    /// again without it (which deletes what was kept of its mail).
    pub(super) fn remove_shared_mailbox(
        &mut self,
        account: &str,
        address: &str,
        cx: &mut Context<Self>,
    ) {
        let Some(entry) = self.settings.accounts.iter_mut().find(|a| a.id == account) else {
            return;
        };
        if !entry.remove_shared_mailbox(address) {
            return;
        }
        self.save_settings(cx);
        self.reconnect(account, cx);
        cx.notify();
    }

    /// Picks the folder `account` uses for `role` (a label id), or the server's own with
    /// `None`, and builds its connection again to use it (`reconnect`).
    pub(super) fn set_mailbox(
        &mut self,
        account: &str,
        role: nimbra_core::mail::Role,
        label: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let Some(entry) = self.settings.accounts.iter_mut().find(|a| a.id == account) else {
            return;
        };
        if entry.mailboxes.get(role) == label.as_deref() {
            return;
        }
        entry.mailboxes.set(role, label.as_deref());
        // Its kept copies wait for a Sent folder: filed once the new connection has it.
        if role == nimbra_core::mail::Role::Sent {
            self.sent_chosen.insert(account.to_string());
        }
        let connection = self.client_for(Some(account));
        let address = connection
            .as_ref()
            .map_or(0, |c| Arc::as_ptr(c) as *const () as usize);
        self.mailboxes_settling.insert(account.to_string(), address);
        self.save_settings(cx);
        self.reconnect(account, cx);
        cx.notify();
    }

    /// `account`'s labels as a new connection listed them (Settings, after its Mailboxes
    /// changed), while it is not shown: a folder given a job is no label any more, and the
    /// server's own one is again. The account shown lists its own (`reconnect`).
    pub(super) fn relisted_elsewhere(
        &mut self,
        account: &str,
        listed: Vec<mail::Label>,
        cx: &mut Context<Self>,
    ) {
        if account == self.account_id || !self.others.contains_key(account) {
            return;
        }
        let kept = listed.clone();
        self.change_kept_labels(account, move |labels| *labels = kept);
        self.account_labels.insert(account.to_string(), listed);
        self.labels_whole.insert(account.to_string());
        self.merge_every_labels();
        cx.notify();
    }

    /// Whether a connection built from `account` (as the settings were) reads what the
    /// settings say now: its shared mailboxes, and the folders doing Archive and the rest.
    fn reads_as(&self, account: &AccountRef) -> bool {
        self.settings.accounts.iter().any(|a| {
            a.id == account.id
                && a.mailboxes == account.mailboxes
                && a.shared_mailboxes == account.shared_mailboxes
        })
    }

    /// Builds `account`'s connection anew from its settings and saved sign-in, as at launch
    /// (`reader`): after a change to what it reads (its shared mailboxes, the folders it
    /// uses for Archive and the rest). One not shown is dropped and connected again
    /// (`connect_others`), and one being connected from the settings before the change is
    /// not kept; the one shown has its new connection take up its store, then its labels and
    /// mailbox are listed again. One not connected yet is built from the settings when it
    /// is. One left while its new connection was being built is connected again.
    pub(super) fn reconnect(&mut self, account: &str, cx: &mut Context<Self>) {
        if account != self.account_id {
            self.others.remove(account);
            self.connect_others(cx);
            return;
        }
        if self.connection.is_none() {
            return;
        }
        let Some(entry) = self
            .settings
            .accounts
            .iter()
            .find(|a| a.id == account)
            .cloned()
        else {
            return;
        };
        let Some(Ok(read)) = self.reader(account) else {
            return;
        };
        let generation = self.account_gen;
        let store = self.store.clone();
        let id = account.to_string();
        cx.spawn(async move |this, cx| {
            let built = cx
                .background_executor()
                .spawn(async move {
                    let connection = read().ok()??;
                    if let Some(store) = &store {
                        connection.keep_rows_in(store);
                    }
                    Some((connection, store))
                })
                .await;
            this.update(cx, |this, cx| {
                let Some((connection, kept_in)) = built else {
                    return;
                };
                // Left meanwhile, its old connection kept for it: that one is built again.
                if this.account_id != id {
                    this.reconnect(&id, cx);
                    return;
                }
                // Changed again meanwhile: the connection built for that takes its place.
                if this.account_gen != generation
                    || this.connection.is_none()
                    || !this.reads_as(&entry)
                {
                    return;
                }
                // The store opened meanwhile: the new connection takes that one up too.
                if let Some(store) = this.store.clone()
                    && !kept_in.is_some_and(|kept| Arc::ptr_eq(&kept, &store))
                {
                    let connection = connection.clone();
                    cx.background_executor()
                        .spawn(async move { connection.keep_rows_in(&store) })
                        .detach();
                }
                this.connection = Some(connection);
                this.save_waiting_drafts(cx);
                this.refresh_labels(true, cx);
                this.refresh(cx);
                this.file_copies_chosen(&id, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

/// Checks that Microsoft lets a Microsoft account's user into the shared mailbox at
/// `address` (`accounts::check_shared_mailbox`), with the account's saved sign-in.
/// Blocking: the keychain, then Microsoft's IMAP server.
#[cfg(not(test))]
fn check_shared_mailbox(
    account: &AccountRef,
    microsoft: Option<&crate::microsoft::Config>,
    address: &str,
) -> anyhow::Result<()> {
    let credential = stored_credential(&account.id, microsoft)?.ok_or_else(|| mail::SignedOut {
        account: account.id.clone(),
    })?;
    nimbra_core::accounts::check_shared_mailbox(account, credential, address)
}

/// In tests, what a test said Microsoft answers for the address (`app_tests::
/// shared_mailbox_answer`). No test signs in to a real server.
#[cfg(test)]
fn check_shared_mailbox(
    account: &AccountRef,
    _: Option<&crate::microsoft::Config>,
    address: &str,
) -> anyhow::Result<()> {
    // Refused as the engine refuses before it asks the server.
    account.clone().add_shared_mailbox(address)?;
    super::app_tests::shared_mailbox_answer(address)
}

/// Empties an account's record store and mail database (`clear_kept_of`, and Clear all for
/// the accounts turned off), keeping the picture the user chose.
fn clear_store(store: &Arc<crate::store::Store>) {
    let chosen = store.load::<serde_json::Value>(nimbra_core::accounts::CHOSEN_PHOTO);
    store.clear_soon();
    if let Some(chosen) = chosen {
        store.save_soon(nimbra_core::accounts::CHOSEN_PHOTO, chosen);
    }
    // Its database whether or not it is open: through its writer, or its files.
    nimbra_core::mailstore::clear(store);
}

/// Reads an account's connection (`Nimbra::reader`). Blocking: the keychain.
type Reader = Box<dyn FnOnce() -> anyhow::Result<Option<Arc<mail::Client>>> + Send>;

/// Whether a message from `account` is on its way to its server: being sent, not waiting in
/// the queue for the connection. Signing out or removing it waits for that; what only waits
/// would hold it up for as long as the connection is gone.
fn still_sending(sends: &[Arc<Job>], queue: &[Arc<Job>], account: &str) -> bool {
    sends
        .iter()
        .any(|job| job.account == account && !queue.iter().any(|waiting| Arc::ptr_eq(waiting, job)))
}

/// The signed-in accounts to connect besides the one `shown` (`connect_others`, of those
/// on): not connected yet, and with an id that can name an account (keychain entries and
/// stores are named by it).
fn to_connect<'a>(
    accounts: impl IntoIterator<Item = &'a AccountRef>,
    shown: &str,
    connected: impl Fn(&str) -> bool,
) -> Vec<String> {
    accounts
        .into_iter()
        .map(|a| a.id.clone())
        .filter(|id| id != shown && !connected(id))
        .filter(|id| mail::is_account_id(id))
        .collect()
}

/// What a read of the keychain for the account shown comes to (`connected`).
#[derive(Debug, PartialEq)]
enum Keychain {
    /// Its sign-in is there: connected.
    Found,
    /// None there, and signing in was asked for.
    SignIn,
    /// None there.
    SignedOut,
    /// The keychain did not answer (or said no). Never taken as signed out: signing in over
    /// it could wipe this account, or send its mail from another.
    Refused,
}

/// What the keychain's answer `read` means, when `sign_in` asks to go on to sign in.
fn after_keychain<T>(read: &anyhow::Result<Option<T>>, sign_in: bool) -> Keychain {
    match read {
        Ok(Some(_)) => Keychain::Found,
        Ok(None) if sign_in => Keychain::SignIn,
        Ok(None) => Keychain::SignedOut,
        Err(_) => Keychain::Refused,
    }
}

/// The connection to an account that is not Gmail's, from what the keychain holds for it:
/// its password or Microsoft sign-in (`microsoft` for a Microsoft account), or its API
/// token. `None` when it holds nothing (yet, or any more). Nothing is asked of the server.
/// Blocking: macOS may ask about the keychain first.
#[cfg(not(test))]
pub(super) fn stored_connection(
    account: &AccountRef,
    microsoft: Option<&crate::microsoft::Config>,
) -> anyhow::Result<Option<Arc<mail::Client>>> {
    Ok(match account.kind() {
        AccountKind::Jmap => {
            nimbra_core::accounts::jmap_connection(account, crate::jmap::stored_token(&account.id)?)
        }
        AccountKind::Proton => nimbra_core::proton::stored_session(&account.id)?
            .and_then(|_| nimbra_core::accounts::proton_connection(account)),
        _ => nimbra_core::accounts::imap_connection(
            account,
            stored_credential(&account.id, microsoft)?,
        ),
    })
}

/// In tests, the sign-in a test saved for the account (`app_tests::launched_with`): a mail
/// server in memory. No test signs in to a real server.
#[cfg(test)]
pub(super) fn stored_connection(
    account: &AccountRef,
    _: Option<&crate::microsoft::Config>,
) -> anyhow::Result<Option<Arc<mail::Client>>> {
    Ok(super::app_tests::sign_in_of(&account.id))
}

/// The file the user picked as a picture, read no further than the largest one taken
/// (`accounts::MAX_CHOSEN_PHOTO`), so a huge file is refused without being read whole.
fn read_picture(path: &std::path::Path) -> anyhow::Result<Vec<u8>> {
    use std::io::Read as _;
    let file = std::fs::File::open(path)
        .map_err(|_| anyhow::anyhow!(t!("accounts-picture-not-opened").to_string()))?;
    let mut bytes = Vec::new();
    file.take(nimbra_core::accounts::MAX_CHOSEN_PHOTO as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| anyhow::anyhow!(t!("accounts-picture-not-read").to_string()))?;
    Ok(bytes)
}

/// Keeps a picture the user chose (`accounts::choose_photo`, which checks it), giving its
/// bytes back to be shown.
fn keep_picture(store: &crate::store::Store, bytes: Vec<u8>) -> anyhow::Result<Vec<u8>> {
    nimbra_core::accounts::choose_photo(store, &bytes)?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn late_browser_results_cannot_restore_the_last_account() {
        for id in ["ab", ""] {
            let login = BrowserLogin {
                id: id.into(),
                generation: 7,
                listed: true,
            };
            assert!(login.current(id, 7, true));
            assert!(!login.current("", 8, false));
            assert!(!login.current(id, 7, false));
            assert!(!login.current(id, 8, true));
            assert!(!login.current("cd", 7, true));
        }
        let first = BrowserLogin {
            id: String::new(),
            generation: 7,
            listed: false,
        };
        assert!(first.current("", 7, false));
    }

    fn job(account: &str) -> Arc<Job> {
        let client = nimbra_core::testing::Fake::new("me@x.example") as Arc<mail::Client>;
        let mail = QueuedMail {
            draft_id: None,
            outgoing: mail::Outgoing::default(),
        };
        Job::new(account.into(), 1, client, None, mail).unwrap()
    }

    #[test]
    fn signing_out_waits_for_a_message_on_its_way_but_not_for_one_queued() {
        let (going, queued, other) = (job("a1"), job("a1"), job("b2"));
        let sends = [going, queued.clone(), other.clone()];
        let waiting = std::slice::from_ref(&queued);
        assert!(still_sending(&sends, waiting, "a1"));
        // Only waiting for the connection: not on its way.
        assert!(!still_sending(waiting, waiting, "a1"));
        // Another account's message holds nothing up.
        assert!(!still_sending(&[other], &[], "a1"));
        assert!(!still_sending(&[], &[], "a1"));
    }

    fn accounts(ids: &[&str]) -> Vec<AccountRef> {
        ids.iter()
            .map(|id| {
                serde_json::from_value(
                    serde_json::json!({"id": id, "email": format!("{id}@x.example")}),
                )
                .unwrap()
            })
            .collect()
    }

    #[test]
    fn the_other_accounts_not_connected_yet_are_connected() {
        let listed = accounts(&["", "a1", "b2", "c3"]);
        let connected = |id: &str| id == "b2";
        assert_eq!(to_connect(&listed, "a1", connected), ["", "c3"]);
        assert!(to_connect(&accounts(&["a1"]), "a1", |_| false).is_empty());
        // One turned off is left alone until it is on again.
        let mut settings = crate::settings::Settings {
            accounts: listed,
            ..Default::default()
        };
        assert!(nimbra_core::accounts::turn_off(&mut settings, "c3"));
        assert_eq!(to_connect(settings.on_accounts(), "a1", connected), [""]);
    }

    #[test]
    fn an_id_that_cannot_name_an_account_is_never_connected() {
        // Keychain entries and stores are named by it: one edited into the settings file
        // (a path, or too long) is left alone.
        let listed = accounts(&["a1", "../x", "0123456789abcdef0"]);
        assert_eq!(to_connect(&listed, "", |_| false), ["a1"]);
    }

    #[test]
    fn an_account_removed_while_its_browser_sign_in_ran_loses_its_token() {
        let login = |listed| BrowserLogin {
            id: "ab".into(),
            generation: 7,
            listed,
        };
        assert!(login(true).must_forget(true, false));
        // Still there: its token stays, switched away from or not.
        assert!(!login(true).must_forget(true, true));
        // Nothing saved: nothing to take back.
        assert!(!login(true).must_forget(false, false));
        // A new account's first sign-in: not listed before it finished.
        assert!(!login(false).must_forget(true, false));
    }

    #[test]
    fn a_keychain_that_does_not_answer_never_signs_the_account_out() {
        let refused: anyhow::Result<Option<()>> = Err(anyhow::anyhow!("user canceled"));
        assert_eq!(after_keychain(&refused, true), Keychain::Refused);
        assert_eq!(after_keychain(&refused, false), Keychain::Refused);
    }

    #[test]
    fn a_sign_in_found_in_the_keychain_connects_and_none_asks_for_one() {
        assert_eq!(after_keychain(&Ok(Some(())), false), Keychain::Found);
        assert_eq!(after_keychain(&Ok(Some(())), true), Keychain::Found);
        assert_eq!(after_keychain::<()>(&Ok(None), true), Keychain::SignIn);
        assert_eq!(after_keychain::<()>(&Ok(None), false), Keychain::SignedOut);
    }

    #[test]
    fn a_picked_file_is_read_no_further_than_the_largest_picture_taken() {
        let dir = std::env::temp_dir().join(format!("nimbra-picture-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let most = nimbra_core::accounts::MAX_CHOSEN_PHOTO;
        let small = dir.join("small.png");
        std::fs::write(&small, b"picture").unwrap();
        assert_eq!(read_picture(&small).unwrap(), b"picture");
        // One byte past the most is read, so the engine refuses it as too large.
        let big = dir.join("big.png");
        std::fs::write(&big, vec![0u8; most + 4096]).unwrap();
        assert_eq!(read_picture(&big).unwrap().len(), most + 1);
        // A file that is not there is said plainly.
        let error = read_picture(&dir.join("gone.png")).unwrap_err().to_string();
        assert!(
            error.starts_with("Nimbra could not open that file."),
            "{error}"
        );
        std::fs::remove_dir_all(&dir).ok();
    }
}
