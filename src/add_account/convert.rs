use super::*;
use crate::jmap::{Discovered, Server as JmapServer};
use crate::settings::Settings;
use crate::store::Store;

pub(super) struct Conversion {
    pub(super) server: Discovered,
    window: gpui::EntityId,
}

pub(in crate::app) fn upgrade_domain(account: &AccountRef) -> Option<String> {
    let servers = account.servers.as_ref()?;
    if account.kind() != AccountKind::Imap
        || account.oauth.is_some()
        || servers.is_gmail()
        || !mail::is_address(&account.email)
    {
        return None;
    }
    Some(account.email.rsplit_once('@')?.1.to_ascii_lowercase())
}

impl AccountSheet {
    pub(super) fn jmap_session(&self, accounts: &[AccountRef]) -> Option<(String, Option<String>)> {
        if let Some(found) = &self.conversion {
            return Some((found.server.session_url.clone(), None));
        }
        let id = self.for_account.as_ref()?;
        let server = accounts
            .iter()
            .find(|account| &account.id == id)?
            .jmap
            .as_ref()?;
        Some((server.session_url.clone(), server.login.clone()))
    }
}

fn replace_imap(
    settings: &mut Settings,
    source: &AccountRef,
    id: &str,
    server: JmapServer,
) -> bool {
    if upgrade_domain(source).is_none()
        || settings.accounts.iter().any(|entry| entry.id == id)
        || nimbra_core::accounts::duplicate_of(settings, &source.email, &source.id).is_some()
    {
        return false;
    }
    let Some(entry) = settings.accounts.iter_mut().find(|entry| *entry == source) else {
        return false;
    };
    let old = &source.id;
    entry.id = id.to_owned();
    entry.servers = None;
    entry.oauth = None;
    entry.jmap = Some(server);
    // Its folders for Archive and the rest were the IMAP server's, by their ids there.
    entry.mailboxes = Default::default();
    if settings.active == *old {
        settings.active = id.to_owned();
    }
    if settings.default_account.as_ref() == Some(old) {
        settings.default_account = Some(id.to_owned());
    }
    for signature in &mut settings.signatures {
        if signature.account == *old {
            signature.account = id.to_owned();
        }
    }
    if let Some(default) = settings.default_signature.remove(old) {
        settings.default_signature.insert(id.to_owned(), default);
    }
    if let Some(aliases) = settings.alias_signature.remove(old) {
        settings.alias_signature.insert(id.to_owned(), aliases);
    }
    if settings.muted_accounts.remove(old) {
        settings.muted_accounts.insert(id.to_owned());
    }
    settings.forget_label_colors(old);
    settings.sidebar_order.remove(&format!("labels:{old}"));
    true
}

fn check_store(store: &Store) -> Result<(), SharedString> {
    if !nimbra_core::store::flush(std::time::Instant::now() + std::time::Duration::from_secs(3)) {
        return Err(t!("accounts-convert-wait"));
    }
    let names = store.names("");
    if names.iter().any(|name| name.starts_with("sending-")) {
        return Err(t!("accounts-convert-wait"));
    }
    for name in names {
        match name.as_str() {
            nimbra_core::outbox::RECORD
                if !store
                    .load::<Outbox>(&name)
                    .is_some_and(|queue| queue.changes.is_empty() && queue.mail.is_empty()) =>
            {
                return Err(t!("accounts-convert-wait"));
            }
            nimbra_core::snooze::LIST | "scheduled"
                if !store
                    .load::<Vec<serde_json::Value>>(&name)
                    .is_some_and(|items| items.is_empty()) =>
            {
                return Err(t!("accounts-convert-later"));
            }
            _ => {}
        }
    }
    Ok(())
}

fn copy_preferences(old: &Store, fresh: &Store) -> anyhow::Result<()> {
    let names = old.names("");
    for key in [nimbra_core::accounts::CHOSEN_PHOTO, "contacts", "blocked"] {
        if !names.iter().any(|name| name == key) {
            continue;
        }
        let Some(mut value) = old.load::<serde_json::Value>(key) else {
            anyhow::bail!("unreadable preferences");
        };
        if let Some(fields) = value.as_object_mut() {
            match key {
                "contacts" => fields.retain(|name, _| name == "people"),
                "blocked" => {
                    fields.retain(|name, _| matches!(name.as_str(), "senders" | "unblocked"))
                }
                _ => {}
            }
        }
        fresh.save(key, &value)?;
    }
    Ok(())
}

fn can_commit(
    current_attempt: bool,
    before: &Settings,
    current: &Settings,
    candidate: &Settings,
    disk: Option<&Settings>,
) -> bool {
    current_attempt
        && before == current
        && disk.is_some_and(|saved| {
            saved.accounts == candidate.accounts
                && saved.active == candidate.active
                && saved.default_account == candidate.default_account
                && saved.signatures == candidate.signatures
                && saved.default_signature == candidate.default_signature
                && saved.alias_signature == candidate.alias_signature
        })
}

/// A switch under way, kept in the data folder from before the JMAP account's store and
/// token exist until the switch has finished or rolled back. A quit or crash in between
/// leaves it behind, and the next launch removes whichever account the saved settings do
/// not hold (`finish_interrupted_switch`), so no sign-in or mail outlives the switch.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Interrupted {
    /// The IMAP account being replaced.
    old: String,
    /// The JMAP account replacing it.
    new: String,
}

#[derive(Debug, PartialEq, Eq)]
enum Recovery<'a> {
    Wait,
    Retire,
    Forget(&'a str),
}

impl Interrupted {
    fn path() -> Option<std::path::PathBuf> {
        crate::folders::data_file("conversion.json")
    }

    fn read() -> Option<Self> {
        let bytes = std::fs::read(Self::path()?).ok()?;
        serde_json::from_slice(&bytes).ok()
    }

    /// Blocking: call it off the main thread. Written whole or not at all, as the
    /// window's place is.
    fn write(&self) -> std::io::Result<()> {
        let path = Self::path().ok_or_else(|| std::io::Error::other("no data folder"))?;
        crate::folders::write_whole(&path, &serde_json::to_vec(self)?)
    }

    /// Deletes the record, when it is still this switch's: a later switch may have
    /// written its own since. Blocking.
    fn clear(&self) {
        if Self::read().as_ref() == Some(self)
            && let Some(path) = Self::path()
        {
            std::fs::remove_file(path).ok();
        }
    }

    /// The settings read at launch and the ones under the journal lock must
    /// agree. If both accounts are present or both are gone, retire just the
    /// journal so an unrelated future conversion can proceed.
    fn recovery(&self, launch: &[&str], disk: &[&str]) -> Recovery<'_> {
        if [self.old.as_str(), self.new.as_str()]
            .iter()
            .any(|id| launch.contains(id) != disk.contains(id))
        {
            return Recovery::Wait;
        }
        match self.to_forget(disk) {
            Some(id) if mail::is_account_id(id) => Recovery::Forget(id),
            _ => Recovery::Retire,
        }
    }

    /// The account to remove after an interrupted switch: the one of the two the saved
    /// settings no longer hold. None when they hold both or neither, so an account in
    /// use is never removed.
    fn to_forget<'a>(&'a self, kept: &[&str]) -> Option<&'a str> {
        let (old, new) = (
            kept.contains(&self.old.as_str()),
            kept.contains(&self.new.as_str()),
        );
        match (old, new) {
            _ if self.old == self.new => None,
            (true, false) => Some(&self.new),
            (false, true) => Some(&self.old),
            _ => None,
        }
    }
}

/// One journal per data directory. Keep its separate lock file open across
/// asynchronous work, including cleanup. Never unlink the lock file, as another
/// process could then take a lock on a different inode.
fn claim_journal(dir: &std::path::Path) -> Option<Arc<std::fs::File>> {
    let file = std::fs::File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join("conversion.lock"))
        .ok()?;
    file.try_lock().ok()?;
    Some(Arc::new(file))
}

#[derive(Debug, PartialEq, Eq)]
enum JournalError {
    Busy,
    Unresolved,
}

fn claim_for_switch(dir: &std::path::Path) -> Result<Arc<std::fs::File>, JournalError> {
    let claim = claim_journal(dir).ok_or(JournalError::Busy)?;
    if dir.join("conversion.json").try_exists().unwrap_or(true) {
        return Err(JournalError::Unresolved);
    }
    Ok(claim)
}

/// Only startup may recover an abandoned switch. An unconfirmed rollback
/// must not be interpreted as a committed switch by a retry in the same run.
pub(in crate::app) fn finish_interrupted_switch(settings: &Settings) {
    let accounts = settings.accounts.clone();
    std::thread::spawn(move || {
        let Some(dir) = crate::folders::data() else {
            return;
        };
        if !dir.join("conversion.json").exists() {
            return;
        }
        let Some(_claim) = claim_journal(&dir) else {
            return;
        };
        let Some(record) = Interrupted::read() else {
            return;
        };
        let kept: Vec<_> = accounts.iter().map(|a| a.id.as_str()).collect();
        let disk = crate::settings::load();
        let saved: Vec<_> = disk.accounts.iter().map(|a| a.id.as_str()).collect();
        match record.recovery(&kept, &saved) {
            // Settings changed on disk after launch read them (another Nimbra, or a
            // write still landing): nothing is removed and the record stays for the
            // next launch, and until then a switch asks for a restart.
            Recovery::Wait => {
                log::warn!(
                    "an interrupted switch to JMAP was left for the next launch: the saved \
                     settings changed since launch"
                );
                return;
            }
            Recovery::Retire => {}
            Recovery::Forget(id) => {
                nimbra_core::accounts::forget_secrets_and_mail(id);
                forget_previews(id);
            }
        }
        record.clear();
    });
}

struct Staged {
    claim: Arc<std::fs::File>,
    id: String,
    /// The IMAP account it replaces, for the record of the switch.
    old: String,
    token: String,
    discard: bool,
}

impl Drop for Staged {
    fn drop(&mut self) {
        if self.discard {
            let record = Interrupted {
                old: std::mem::take(&mut self.old),
                new: std::mem::take(&mut self.id),
            };
            // The record goes last: a quit while this runs leaves it for the next launch.
            let claim = self.claim.clone();
            std::thread::spawn(move || {
                let _claim = claim;
                nimbra_core::accounts::forget_secrets_and_mail(&record.new);
                record.clear();
            });
        }
    }
}

impl Staged {
    fn prepare(old: &Store, old_id: String, token: String) -> Result<Self, SharedString> {
        check_store(old)?;
        let dir = crate::folders::data().ok_or_else(|| t!("accounts-convert-failed"))?;
        let claim = claim_for_switch(&dir).map_err(|error| match error {
            JournalError::Busy => t!("accounts-convert-busy"),
            JournalError::Unresolved => t!("accounts-convert-restart"),
        })?;
        let staged = Self {
            claim,
            id: mail::new_account_id().map_err(|error| error_text(&error))?,
            old: old_id,
            token,
            discard: true,
        };
        // Before anything of the new account exists, so a crash from here on is undone.
        Interrupted {
            old: staged.old.clone(),
            new: staged.id.clone(),
        }
        .write()
        .map_err(|_| t!("accounts-convert-failed"))?;
        let fresh = Store::open(&staged.id).map_err(|_| t!("accounts-convert-failed"))?;
        copy_preferences(old, &fresh).map_err(|_| t!("accounts-convert-failed"))?;
        crate::jmap::store_token(&staged.id, &staged.token)
            .map_err(|_| t!("accounts-convert-failed"))?;
        check_store(old)?;
        Ok(staged)
    }
}

impl Nimbra {
    pub(in crate::app) fn cancel_jmap_conversion(
        &mut self,
        window: gpui::EntityId,
        cx: &mut Context<Self>,
    ) {
        if self
            .account_sheet
            .as_ref()
            .and_then(|sheet| sheet.conversion.as_ref())
            .is_some_and(|conversion| conversion.window == window)
        {
            self.close_account_sheet(cx);
        }
    }

    fn converting(&self, attempt: u64) -> bool {
        self.account_sheet
            .as_ref()
            .is_some_and(|sheet| sheet.attempt == attempt && sheet.conversion.is_some())
    }

    pub(in crate::app) fn open_jmap_conversion(
        &mut self,
        selected: &AccountRef,
        found: Discovered,
        window: gpui::EntityId,
        cx: &mut Context<Self>,
    ) {
        if self.is_demo()
            || upgrade_domain(selected).is_none()
            || !self.settings.accounts.contains(selected)
        {
            return;
        }
        self.open_token_form_in_settings(selected.id.clone(), cx);
        if let Some(sheet) = &mut self.account_sheet {
            sheet.use_jmap(found.fastmail, cx);
            sheet.conversion = Some(Conversion {
                server: found,
                window,
            });
        }
    }

    fn ready_to_convert(&self, account: &str) -> Result<Arc<Store>, SharedString> {
        let current = self.account_id == account;
        if self.writes.any()
            || self.steps.all().iter().any(|step| step.account == account)
            || self.composers().next().is_some()
            || self.parked.iter().any(|(_, composer)| {
                composer.account.as_deref().unwrap_or(&self.account_id) == account
            })
            || self.closed_drafts.iter().any(|(_, composer)| {
                composer.account.as_deref().unwrap_or(&self.account_id) == account
                    && composer.dirty()
            })
            || self
                .sends
                .iter()
                .chain(&self.stranded)
                .chain(&self.queue)
                .any(|job| job.account == account)
            || self.discarding.iter().any(|(_, owner)| owner == account)
            || self.away_waiting.contains(account)
            || self.catching_up.contains(account)
            || self.homeless.contains_key(account)
            || (current
                && (self.outbox_pending.is_some()
                    || !self.outbox.changes.is_empty()
                    || !self.outbox.mail.is_empty()))
        {
            return Err(t!("accounts-convert-wait"));
        }
        if (current
            && (!self.scheduled.is_empty()
                || !self.snoozed.is_empty()
                || !self.sending_scheduled.is_empty()))
            || self
                .scheduled_away
                .get(account)
                .is_some_and(|list| !list.is_empty())
            || self
                .snoozed_away
                .get(account)
                .is_some_and(|(_, list)| !list.is_empty())
            || self
                .scheduled
                .iter()
                .chain(self.scheduled_away.values().flatten())
                .any(|item| item.account.as_deref() == Some(account))
            || self
                .snoozed
                .iter()
                .chain(&self.snoozed_elsewhere)
                .any(|item| item.mail.account.as_deref() == Some(account))
        {
            return Err(t!("accounts-convert-later"));
        }
        self.store_of(account)
            .ok_or_else(|| t!("accounts-convert-failed"))
    }

    pub(super) fn convert_imap(
        &mut self,
        attempt: u64,
        email: String,
        server: JmapServer,
        token: String,
        cx: &mut Context<Self>,
    ) {
        let Some(sheet) = &self.account_sheet else {
            return;
        };
        let source = self
            .settings
            .accounts
            .iter()
            .find(|entry| {
                Some(&entry.id) == sheet.for_account.as_ref()
                    && entry.email == email
                    && upgrade_domain(entry).is_some()
            })
            .cloned();
        let Some(source) = source else {
            self.conversion_error(t!("accounts-convert-failed"), cx);
            return;
        };
        let store = match self.ready_to_convert(&source.id) {
            Ok(store) => store,
            Err(error) => {
                self.conversion_error(error, cx);
                return;
            }
        };
        self.account_sheet.as_mut().unwrap().busy = true;
        cx.spawn(async move |this, cx| {
            let original = store.clone();
            let old_id = source.id.clone();
            let result = cx
                .background_executor()
                .spawn(async move { Staged::prepare(&original, old_id, token) })
                .await;
            let Ok(Some((mut staged, before, candidate))) = this.update(cx, |this, cx| {
                if !this.converting(attempt) {
                    return None;
                }
                let mut staged = match result {
                    Ok(staged) => staged,
                    Err(error) => {
                        this.conversion_error(error, cx);
                        return None;
                    }
                };
                if this.conversion_pending
                    || !this
                        .ready_to_convert(&source.id)
                        .is_ok_and(|current| Arc::ptr_eq(&store, &current))
                {
                    this.conversion_error(t!("accounts-convert-wait"), cx);
                    return None;
                }
                let mut candidate = this.settings.clone();
                if !replace_imap(&mut candidate, &source, &staged.id, server.clone()) {
                    this.conversion_error(t!("accounts-convert-failed"), cx);
                    return None;
                }
                candidate.active = staged.id.clone();
                if crate::settings::save(&candidate).is_err() {
                    this.conversion_error(t!("accounts-convert-failed"), cx);
                    return None;
                }
                this.conversion_pending = true;
                staged.discard = false;
                Some((staged, this.settings.clone(), candidate))
            }) else {
                return;
            };
            let old = source.id;
            let original = store.clone();
            let saved = cx
                .background_executor()
                .spawn(async move {
                    crate::settings::flush()
                        .then(crate::settings::load)
                        .filter(|_| check_store(&original).is_ok())
                })
                .await;
            this.update(cx, |this, cx| {
                this.conversion_pending = false;
                if !can_commit(
                    this.converting(attempt),
                    &before,
                    &this.settings,
                    &candidate,
                    saved.as_ref(),
                ) || !this
                    .ready_to_convert(&old)
                    .is_ok_and(|current| Arc::ptr_eq(&store, &current))
                {
                    this.save_settings(cx);
                    if this.converting(attempt) {
                        this.conversion_error(t!("accounts-convert-save"), cx);
                    }
                    cx.background_spawn(async move {
                        // Settings not confirmed on disk: nothing is removed now, and the
                        // record stays for the next launch to settle against
                        // what was saved.
                        if crate::settings::flush() {
                            let disk = crate::settings::load();
                            staged.discard = disk.accounts.iter().any(|entry| entry.id == old)
                                && !disk.accounts.iter().any(|entry| entry.id == staged.id);
                        }
                        drop(staged);
                    })
                    .detach();
                    return;
                }
                this.settings = candidate;
                let id = std::mem::take(&mut staged.id);
                let token = std::mem::take(&mut staged.token);
                let record = Interrupted {
                    old: old.clone(),
                    new: id.clone(),
                };
                this.detach_account(&old);
                this.start_first_sync(&id, cx);
                this.jmap_account_kept(id, email, server, token, cx);
                // The switch is in force: the IMAP account's sign-in and mail go, whatever
                // it held, as removing an account does. The record goes last, so a quit
                // meanwhile finishes this at the next launch.
                cx.background_spawn(async move {
                    // Closed first: Windows cannot delete a file that is open.
                    drop(store);
                    nimbra_core::accounts::forget_secrets_and_mail(&record.old);
                    forget_previews(&record.old);
                    record.clear();
                    drop(staged);
                })
                .detach();
            })
            .ok();
        })
        .detach();
    }

    fn conversion_error(&mut self, error: SharedString, cx: &mut Context<Self>) {
        if let Some(sheet) = &mut self.account_sheet {
            sheet.error = Some(error.into());
            sheet.busy = false;
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AccountRef, Interrupted, JmapServer, Outbox, Server, Servers, Settings, Store, check_store,
        next_attempt, replace_imap, upgrade_domain,
    };
    use crate::servers::Security;

    #[test]
    fn journal_stays_exclusive_until_the_cleanup_worker_finishes() {
        use super::{JournalError, claim_for_switch};
        let dir = std::env::temp_dir().join(format!(
            "nimbra-switch-{}",
            crate::mail::new_account_id().unwrap()
        ));
        std::fs::create_dir(&dir).unwrap();
        let first = claim_for_switch(&dir).unwrap();
        let journal = dir.join("conversion.json");
        std::fs::write(&journal, br#"{"old":"ab","new":"ef"}"#).unwrap();
        let cleanup = first.clone();
        drop(first);
        let retry = dir.clone();
        std::thread::spawn(move || {
            assert_eq!(claim_for_switch(&retry).unwrap_err(), JournalError::Busy);
            assert!(super::claim_journal(&retry).is_none());
        })
        .join()
        .unwrap();
        drop(cleanup);
        // Let go, the lock can still be held for a moment: a process another test starts
        // meanwhile shares this one's open files until it runs its program (fork, then
        // exec), and a lock goes with the open file.
        let settled = || {
            let mut claim = claim_for_switch(&dir);
            for _ in 0..200 {
                if claim.as_ref().err() != Some(&JournalError::Busy) {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
                claim = claim_for_switch(&dir);
            }
            claim
        };
        // An unconfirmed rollback left its journal. Only launch may resolve it.
        assert_eq!(settled().unwrap_err(), JournalError::Unresolved);
        assert_eq!(
            std::fs::read(&journal).unwrap(),
            br#"{"old":"ab","new":"ef"}"#
        );
        std::fs::remove_file(journal).unwrap();
        assert!(settled().is_ok());
        std::fs::remove_file(dir.join("conversion.lock")).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    fn imap() -> AccountRef {
        let mut account = AccountRef {
            mailboxes: Default::default(),
            shared_mailboxes: Vec::new(),
            space: None,
            id: "ab".into(),
            email: "ana@Example.org".into(),
            name: "Ana".into(),
            nickname: "Work".into(),
            color: Some("#6655ff".into()),
            own: Default::default(),
            servers: Some(Servers {
                username: "ana".into(),
                imap: Server::new("mail.example.org", 993, Security::Tls),
                smtp: Server::new("mail.example.org", 465, Security::Tls),
            }),
            jmap: None,
            proton: false,
            oauth: None,
            aliases: Vec::new(),
        };
        account.add_alias("team@example.org", "Team").unwrap();
        account
    }

    fn session() -> JmapServer {
        JmapServer {
            session_url: "https://jmap.example.org/jmap/session".into(),
            username: "ana".into(),
            login: Some("ana@example.org".into()),
        }
    }

    #[test]
    fn only_password_imap_is_eligible() {
        let mut account = imap();
        assert_eq!(upgrade_domain(&account).as_deref(), Some("example.org"));
        account.oauth = Some("microsoft".into());
        assert!(upgrade_domain(&account).is_none());
        account.oauth = None;
        account.servers = Some(crate::servers::gmail("ana@gmail.com"));
        assert!(upgrade_domain(&account).is_none());
        account.servers = None;
        assert!(upgrade_domain(&account).is_none());
        account.jmap = Some(session());
        assert!(upgrade_domain(&account).is_none());
    }

    #[test]
    fn conversion_keeps_identity_and_preferences_but_not_imap_message_ids() {
        let source = imap();
        let mut other = source.clone();
        other.id = "cd".into();
        other.email = "other@example.net".into();
        let mut settings = Settings {
            accounts: vec![other.clone(), source.clone()],
            active: "ab".into(),
            default_account: Some("ab".into()),
            ..Settings::default()
        };
        settings.muted_accounts.insert("ab".into());
        let signature = settings.add_signature("ab").unwrap();
        settings.set_default_signature("ab", Some(&signature));
        settings.alias_signature.insert(
            "ab".into(),
            [("team@example.org".into(), signature.clone())].into(),
        );
        settings
            .sidebar_order
            .insert("labels:ab".into(), vec!["imap-uid".into()]);
        assert!(replace_imap(&mut settings, &source, "ef", session()));
        assert_eq!(settings.accounts.len(), 2);
        assert_eq!(settings.accounts[0], other);
        let mut expected = source;
        expected.id = "ef".into();
        expected.servers = None;
        expected.jmap = Some(session());
        assert_eq!(settings.accounts[1], expected);
        assert_eq!(settings.active, "ef");
        assert_eq!(settings.muted_accounts, ["ef".into()].into());
        assert_eq!(settings.default_account.as_deref(), Some("ef"));
        assert_eq!(settings.signature(&signature).unwrap().account, "ef");
        assert_eq!(settings.default_signature["ef"], signature);
        assert_eq!(
            settings.alias_signature["ef"]["team@example.org"],
            signature
        );
        assert!(!settings.sidebar_order.contains_key("labels:ab"));
    }

    #[test]
    fn switch_requires_current_attempt_and_verified_settings() {
        let source = imap();
        let before = Settings {
            accounts: vec![source.clone()],
            active: source.id.clone(),
            ..Settings::default()
        };
        let mut candidate = before.clone();
        assert!(replace_imap(&mut candidate, &source, "ef", session()));
        let ready = |open, current: &Settings, saved: Option<&Settings>| {
            super::can_commit(open, &before, current, &candidate, saved)
        };
        assert!(ready(true, &before, Some(&candidate)));
        assert!(!ready(false, &before, Some(&candidate)));
        assert!(!ready(true, &before, None));
        assert!(!ready(true, &before, Some(&before)));
        let mut changed = before.clone();
        changed.accounts[0].nickname.clear();
        assert!(!ready(true, &changed, Some(&candidate)));
        let mut wrong = candidate.clone();
        wrong.accounts[0].jmap.as_mut().unwrap().username.clear();
        assert!(!ready(true, &before, Some(&wrong)));
    }

    #[test]
    fn stale_or_duplicate_sources_are_unchanged() {
        assert_ne!(next_attempt(), next_attempt());
        let source = imap();
        let mut changed = source.clone();
        changed.email = "new@example.org".into();
        let mut duplicate = source.clone();
        duplicate.id = "cd".into();
        for accounts in [vec![], vec![changed], vec![source.clone(), duplicate]] {
            let mut settings = Settings {
                accounts,
                ..Settings::default()
            };
            let before = settings.clone();
            assert!(!replace_imap(&mut settings, &source, "ef", session()));
            assert_eq!(settings, before);
        }
    }

    #[test]
    fn fresh_store_gets_preferences_not_provider_ids() {
        let old = Store::temp();
        let fresh = Store::temp();
        old.save("contacts",&serde_json::json!({"people":{"ana@example.org":{"name":"Ana"}},"sent_scan":{"page":"imap"}})).unwrap();
        old.save(
            "blocked",
            &serde_json::json!({"senders":["a@example.org"],"unblocked":[],"label":"imap"}),
        )
        .unwrap();
        old.save("chosen-photo", &vec![1, 2, 3]).unwrap();
        old.save("inbox", &vec!["imap-id"]).unwrap();
        super::copy_preferences(&old, &fresh).unwrap();
        let contacts = fresh.load::<serde_json::Value>("contacts").unwrap();
        assert_eq!(contacts["people"]["ana@example.org"]["name"], "Ana");
        assert!(contacts.get("sent_scan").is_none());
        let blocked = nimbra_core::blocking::load(&fresh);
        assert_eq!(blocked.senders, ["a@example.org"]);
        assert_eq!(blocked.label, None);
        assert_eq!(fresh.load::<Vec<u8>>("chosen-photo").unwrap(), [1, 2, 3]);
        assert!(fresh.names("inbox").is_empty());
        assert_eq!(old.load::<Vec<String>>("inbox").unwrap(), ["imap-id"]);
    }

    #[test]
    fn queued_or_unreadable_work_blocks_conversion_without_deleting_it() {
        let store = Store::temp();
        assert!(check_store(&store).is_ok());
        for record in [
            "sending-unsure",
            "outbox",
            "scheduled",
            nimbra_core::snooze::LIST,
        ] {
            store.save(record, &vec!["pending"]).unwrap();
            assert!(check_store(&store).is_err());
            assert_eq!(store.load::<Vec<String>>(record).unwrap(), ["pending"]);
            store.remove(record);
        }
        store.save("outbox", &Outbox::default()).unwrap();
        store.save("scheduled", &Vec::<String>::new()).unwrap();
        assert!(check_store(&store).is_ok());
        nimbra_core::outbox::queue(&store, "imap-id", crate::mail::Change::Archive).unwrap();
        assert!(check_store(&store).is_err());
        assert_eq!(nimbra_core::outbox::load(&store).changes.len(), 1);
    }

    #[test]
    fn recovery_retires_orphaned_journals_without_wiping_either_store() {
        use super::Recovery::*;
        let record = Interrupted {
            old: "ab".into(),
            new: "ef".into(),
        };
        assert_eq!(record.recovery(&[], &["cd"]), Retire);
        assert_eq!(record.recovery(&["ab", "ef"], &["ef", "ab"]), Retire);
        assert_eq!(record.recovery(&["ab"], &["ef"]), Wait);
        assert_eq!(record.recovery(&["ab"], &[]), Wait);
        assert_eq!(record.recovery(&["ab"], &["ab", "cd"]), Forget("ef"));
        assert_eq!(record.recovery(&["ef"], &["ef"]), Forget("ab"));
    }

    #[test]
    fn an_interrupted_switch_removes_only_the_account_settings_dropped() {
        let record = Interrupted {
            old: "ab".into(),
            new: "ef".into(),
        };
        // Cut short before the settings were saved: the JMAP account never was.
        assert_eq!(record.to_forget(&["ab", "cd"]), Some("ef"));
        // Saved and in force: the IMAP account is the one left over.
        assert_eq!(record.to_forget(&["cd", "ef"]), Some("ab"));
        // Both or neither: nothing in doubt is removed.
        assert_eq!(record.to_forget(&["ab", "ef"]), None);
        assert_eq!(record.to_forget(&["cd"]), None);
        assert_eq!(record.to_forget(&[]), None);
        let same = Interrupted {
            old: "ab".into(),
            new: "ab".into(),
        };
        assert_eq!(same.to_forget(&[]), None);
        let read: Interrupted = serde_json::from_str(r#"{ "old": "ab", "new": "ef" }"#).unwrap();
        assert_eq!(read, record);
    }
}
