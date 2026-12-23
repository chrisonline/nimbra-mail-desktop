//! The app itself in GPUI's test app: `Nimbra` in a window of its own, on the sample mail
//! or signed in to a mail server in memory (`nimbra_core::testing::Fake`), with its files in
//! the tests' folders and its secrets in the tests' keychain (`folders::sandbox`). Nothing
//! reaches the network, the keychain or the user's own settings.

use super::*;
use nimbra_core::testing::Fake;
use std::sync::{Mutex, MutexGuard};

/// Held by a test while its app is open: the app's files are the run's (its settings, its
/// stores), so one app at a time, each on folders as a new install has them.
pub(super) type OneApp = MutexGuard<'static, ()>;

/// The app's window, as `main` opens it, on the sample mail.
pub(super) fn open(
    app: &mut gpui::TestAppContext,
) -> (OneApp, Entity<Nimbra>, &mut gpui::VisualTestContext) {
    let one = one_app();
    let (nimbra, cx) = window(app);
    (one, nimbra, cx)
}

/// The app's window, as `main` opens it on what the tests' folders hold.
pub(super) fn window(
    app: &mut gpui::TestAppContext,
) -> (Entity<Nimbra>, &mut gpui::VisualTestContext) {
    app.update(crate::apply_shortcuts);
    let (nimbra, cx) = app.add_window_view(|window, cx| {
        let nimbra = Nimbra::new(cx);
        window.focus(&nimbra.focus_handle(), cx);
        nimbra
    });
    cx.run_until_parked();
    (nimbra, cx)
}

/// The sign-ins saved for the tests' accounts: what reading an account's sign-in from the
/// keychain answers in tests (`accounts::stored_connection`).
static SIGN_INS: Mutex<Vec<(String, Arc<mail::Client>)>> = Mutex::new(Vec::new());

fn sign_ins() -> MutexGuard<'static, Vec<(String, Arc<mail::Client>)>> {
    SIGN_INS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Every saved sign-in but `account`'s gone, as when the keychain has not answered for
/// them yet.
pub(super) fn forget_sign_ins_but(account: &str) {
    sign_ins().retain(|(id, _)| id == account);
}

/// `account`'s saved sign-in now `client`: what a connection built again reads.
pub(super) fn sign_in_anew(account: &str, client: Arc<mail::Client>) {
    let mut sign_ins = sign_ins();
    sign_ins.retain(|(id, _)| id != account);
    sign_ins.push((account.to_string(), client));
}

/// `account`'s saved sign-in, if a test saved one.
pub(super) fn sign_in_of(account: &str) -> Option<Arc<mail::Client>> {
    let sign_ins = sign_ins();
    let (_, client) = sign_ins.iter().find(|(id, _)| id == account)?;
    Some(client.clone())
}

/// An account of the settings, with `servers` for one with its own (IMAP), or none for
/// Gmail.
pub(super) fn account(
    id: &str,
    email: &str,
    servers: Option<crate::servers::Servers>,
) -> crate::settings::AccountRef {
    crate::settings::AccountRef {
        mailboxes: Default::default(),
        shared_mailboxes: Vec::new(),
        space: None,
        nickname: String::new(),
        color: None,
        id: id.to_string(),
        email: email.to_string(),
        name: String::new(),
        servers,
        oauth: None,
        aliases: Vec::new(),
        jmap: None,
        proton: false,
        own: Default::default(),
    }
}

/// The servers of an account that signs in with a password (IMAP and SMTP).
pub(super) fn imap_servers(email: &str) -> crate::servers::Servers {
    use crate::servers::{Security, Server, Servers};
    Servers {
        username: email.to_string(),
        imap: Server::new("imap.example.com", 993, Security::Tls),
        smtp: Server::new("smtp.example.com", 465, Security::Tls),
    }
}

/// What Microsoft answers the tests when a shared mailbox is checked (`accounts::
/// check_shared_mailbox`): it lets the user into every one but those at `noaccess@`.
pub(super) fn shared_mailbox_answer(address: &str) -> anyhow::Result<()> {
    if address.starts_with("noaccess@") {
        return Err(nimbra_core::delegated::Unavailable {
            address: address.to_string(),
        }
        .into());
    }
    Ok(())
}

/// Makes the account shown a Microsoft one (its servers and sign-in Microsoft's, and
/// Microsoft's sign-in set up here), still connected to the server in memory it was
/// launched on. Its id.
pub(super) fn as_microsoft(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> String {
    nimbra.update(cx, |nimbra, cx| {
        nimbra.microsoft = crate::microsoft::Config::new(crate::microsoft::Config::PLACEHOLDER);
        let id = nimbra.account_id.clone();
        let entry = nimbra
            .settings
            .accounts
            .iter_mut()
            .find(|a| a.id == id)
            .expect("the account shown");
        entry.servers = Some(crate::microsoft::servers(&entry.email));
        entry.oauth = Some(crate::microsoft::PROVIDER.to_string());
        nimbra.save_settings(cx);
        id
    })
}

/// The app launched with an account for each of `servers`, as an earlier run saved them:
/// accounts of their own servers (IMAP), each with its sign-in saved, the first shown. Their
/// ids, in that order.
pub(super) fn launched_with<'a>(
    app: &'a mut gpui::TestAppContext,
    servers: &[Arc<Fake>],
) -> (
    OneApp,
    Vec<String>,
    Entity<Nimbra>,
    &'a mut gpui::VisualTestContext,
) {
    launched_after(app, servers, |_| {})
}

/// The same, with `before` run on the accounts' ids once they are saved and before the app
/// opens: what an earlier run left besides them (where the window was, say).
pub(super) fn launched_after<'a>(
    app: &'a mut gpui::TestAppContext,
    servers: &[Arc<Fake>],
    before: impl FnOnce(&[String]),
) -> (
    OneApp,
    Vec<String>,
    Entity<Nimbra>,
    &'a mut gpui::VisualTestContext,
) {
    let one = one_app();
    let mut settings = crate::settings::Settings::default();
    let mut ids = Vec::new();
    for fake in servers {
        let id = mail::new_account_id().expect("an account id");
        settings
            .accounts
            .push(account(&id, &fake.email, Some(imap_servers(&fake.email))));
        sign_ins().push((id.clone(), fake.clone()));
        ids.push(id);
    }
    settings.active = ids.first().cloned().unwrap_or_default();
    crate::settings::save(&settings).expect("the tests' settings");
    crate::settings::flush();
    before(&ids);
    let (nimbra, cx) = window(app);
    (one, ids, nimbra, cx)
}

/// Waits for the app open before (`OneApp`), then empties the tests' folders, once what
/// it handed over to be written is on disk.
pub(super) fn one_app() -> OneApp {
    static ONE: Mutex<()> = Mutex::new(());
    let one = ONE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let dir = crate::folders::sandbox();
    crate::settings::flush();
    crate::store::flush(std::time::Instant::now() + Duration::from_secs(3));
    for folder in ["data", "cache"] {
        let folder = dir.join(folder);
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("the tests' folders");
    }
    // The AI keys' store was in the folder just emptied: opened again when next used.
    crate::ai::settings::forget_store();
    sign_ins().clear();
    // Keys a test changed in Settings › Shortcuts are the process's own: back to the defaults.
    crate::shortcuts::set_current(Default::default());
    one
}

/// The app's window signed in to `fake`'s account, as it is at launch once the keychain
/// answered with its sign-in (`connected`).
pub(super) fn signed_in(
    app: &mut gpui::TestAppContext,
    fake: Arc<Fake>,
) -> (OneApp, Entity<Nimbra>, &mut gpui::VisualTestContext) {
    let email = fake.email.clone();
    signed_in_to(app, &email, fake)
}

/// The same, connected to `client` for `email`'s account.
pub(super) fn signed_in_to<'a>(
    app: &'a mut gpui::TestAppContext,
    email: &str,
    client: Arc<mail::Client>,
) -> (OneApp, Entity<Nimbra>, &'a mut gpui::VisualTestContext) {
    let (one, nimbra, cx) = open(app);
    nimbra.update(cx, |nimbra, cx| {
        let id = mail::new_account_id().expect("an account id");
        nimbra.settings.accounts.push(account(&id, email, None));
        nimbra.reset_account(id.clone(), cx);
        let generation = nimbra.account_gen;
        nimbra.connected(generation, &id, Ok(Some(client)), false, cx);
    });
    cx.run_until_parked();
    (one, nimbra, cx)
}

/// The `mail::Provider` methods a wrapper around `Fake` (`self.0`) hands on to it as they
/// are, but for drafts and sending, which each wrapper writes. `(but threads and downloads)`
/// leaves reading a thread and downloading its files to the wrapper too.
macro_rules! fake_provider {
    () => {
        fake_provider!(but threads and downloads);
        fn thread(&self, id: &str) -> anyhow::Result<Vec<mail::Message>> {
            self.0.thread(id)
        }
        fn download(&self, message_id: &str, attachment_id: &str) -> anyhow::Result<Vec<u8>> {
            self.0.download(message_id, attachment_id)
        }
    };
    (but threads and downloads) => {
        fn profile(&self) -> anyhow::Result<(String, String)> {
            self.0.profile()
        }
        fn writes(&self) -> u64 {
            self.0.writes()
        }
        fn forget_rows(&self) {
            self.0.forget_rows()
        }
        fn keep_rows_in(&self, store: &Arc<crate::store::Store>) {
            self.0.keep_rows_in(store)
        }
        fn history(&self, start: &str) -> anyhow::Result<mail::Changes> {
            self.0.history(start)
        }
        fn wait_for_change(&self, timeout: Duration) -> bool {
            self.0.wait_for_change(timeout)
        }
        fn attachment_flags(
            &self,
            view: View,
            label_id: Option<&str>,
            ids: &[String],
            newest_ms: i64,
        ) -> anyhow::Result<Vec<mail::Attached>> {
            self.0.attachment_flags(view, label_id, ids, newest_ms)
        }
        fn search_count(&self, query: &str) -> anyhow::Result<Option<mail::SearchCount>> {
            self.0.search_count(query)
        }
        fn threads_page(
            &self,
            view: View,
            label_id: Option<&str>,
            limit: usize,
            page: Option<&str>,
        ) -> anyhow::Result<(Vec<mail::Summary>, Option<String>)> {
            self.0.threads_page(view, label_id, limit, page)
        }
        fn lists_messages(&self) -> bool {
            self.0.lists_messages()
        }
        fn lists_messages_cheaply(&self) -> bool {
            self.0.lists_messages_cheaply()
        }
        fn fill_page(&self) -> usize {
            self.0.fill_page()
        }
        fn messages_page(
            &self,
            view: View,
            label_id: Option<&str>,
            limit: usize,
            page: Option<&str>,
        ) -> anyhow::Result<(Vec<mail::Summary>, Option<String>)> {
            self.0.messages_page(view, label_id, limit, page)
        }
        fn message_rows(
            &self,
            threads: &[String],
            recipient: bool,
        ) -> anyhow::Result<Vec<Option<Vec<mail::Summary>>>> {
            self.0.message_rows(threads, recipient)
        }
        fn message(&self, id: &str) -> anyhow::Result<mail::Message> {
            self.0.message(id)
        }
        fn page_after(
            &self,
            view: View,
            label_id: Option<&str>,
            count: usize,
        ) -> anyhow::Result<Option<String>> {
            self.0.page_after(view, label_id, count)
        }
        fn summary(&self, id: &str, recipient: bool) -> anyhow::Result<mail::Summary> {
            self.0.summary(id, recipient)
        }
        fn change(&self, id: &str, change: mail::Change) -> anyhow::Result<()> {
            self.0.change(id, change)
        }
        fn draft_for_thread(&self, thread_id: &str) -> anyhow::Result<mail::Draft> {
            self.0.draft_for_thread(thread_id)
        }
        fn draft(&self, id: &str) -> anyhow::Result<mail::Draft> {
            self.0.draft(id)
        }
        fn send_saved_draft(&self, id: &str) -> anyhow::Result<()> {
            self.0.send_saved_draft(id)
        }
        fn delete_draft(&self, id: &str) -> anyhow::Result<()> {
            self.0.delete_draft(id)
        }
        fn delete_thread(&self, id: &str) -> anyhow::Result<()> {
            self.0.delete_thread(id)
        }
        fn labels(&self) -> anyhow::Result<Vec<mail::Label>> {
            self.0.labels()
        }
        fn create_label(&self, name: &str) -> anyhow::Result<mail::Label> {
            self.0.create_label(name)
        }
        fn rename_label(&self, id: &str, name: &str) -> anyhow::Result<()> {
            self.0.rename_label(id, name)
        }
        fn delete_label(&self, id: &str) -> anyhow::Result<()> {
            self.0.delete_label(id)
        }
        fn add_label(&self, id: &str, label_id: &str) -> anyhow::Result<()> {
            self.0.add_label(id, label_id)
        }
        fn remove_label(&self, id: &str, label_id: &str) -> anyhow::Result<()> {
            self.0.remove_label(id, label_id)
        }
        fn relabel(&self, id: &str, add: &[&str], remove: &[&str]) -> anyhow::Result<()> {
            self.0.relabel(id, add, remove)
        }
        fn counts(&self, label_ids: &[String]) -> HashMap<String, (u32, u32)> {
            self.0.counts(label_ids)
        }
        fn count_clock(&self) -> Option<&nimbra_core::listing::CountClock> {
            self.0.count_clock()
        }
        fn unread_elsewhere(&self) -> anyhow::Result<u32> {
            self.0.unread_elsewhere()
        }
    };
}
pub(super) use fake_provider;

/// `Fake` on a server where the message being forwarded is gone: a draft or a message with
/// files read from the server (`kept`) is neither saved nor sent, as an IMAP account answers
/// then (`mail::ForwardedGone`). Everything else is the fake's.
pub(super) struct ForwardGone(pub(super) Arc<Fake>);

impl ForwardGone {
    fn refuse(outgoing: &mail::Outgoing) -> anyhow::Result<()> {
        if outgoing.kept.is_empty() {
            Ok(())
        } else {
            Err(mail::ForwardedGone.into())
        }
    }
}

impl mail::Provider for ForwardGone {
    fake_provider!();

    fn save_draft(
        &self,
        id: Option<&str>,
        outgoing: &mail::Outgoing,
    ) -> anyhow::Result<mail::SavedDraft> {
        Self::refuse(outgoing)?;
        self.0.save_draft(id, outgoing)
    }
    fn send_draft(&self, id: &str, outgoing: &mail::Outgoing) -> anyhow::Result<()> {
        Self::refuse(outgoing)?;
        self.0.send_draft(id, outgoing)
    }
    fn keep_as_draft(
        &self,
        id: Option<&str>,
        outgoing: &mail::Outgoing,
    ) -> anyhow::Result<mail::SavedDraft> {
        Self::refuse(outgoing)?;
        self.0.keep_as_draft(id, outgoing)
    }
    fn send_message(&self, outgoing: &mail::Outgoing) -> anyhow::Result<()> {
        Self::refuse(outgoing)?;
        self.0.send_message(outgoing)
    }
}

/// `Fake` as an IMAP account's server files the copies in Sent it kept
/// (`retry_sent_copies`, which answers `Filing::filed` and counts), with the folders
/// `Filing::roles` doing Sent and the rest (`role_folders`), and with
/// `Filing::unanswered` as one whose answer to a saved draft's send never comes
/// (`mail::MayHaveArrived`). Everything else is the fake's.
pub(super) struct Filing(pub(super) Arc<Fake>, pub(super) Filed);

#[derive(Default)]
pub(super) struct Filed {
    pub(super) filed: Mutex<Option<mail::SentCopy>>,
    pub(super) retried: std::sync::atomic::AtomicUsize,
    pub(super) unanswered: std::sync::atomic::AtomicBool,
    /// Saved drafts asked to be sent.
    pub(super) sends: std::sync::atomic::AtomicUsize,
    pub(super) roles: Mutex<Vec<(mail::Role, mail::Label)>>,
}

impl mail::Provider for Filing {
    fake_provider!();

    fn save_draft(
        &self,
        id: Option<&str>,
        outgoing: &mail::Outgoing,
    ) -> anyhow::Result<mail::SavedDraft> {
        self.0.save_draft(id, outgoing)
    }
    fn send_draft(&self, id: &str, outgoing: &mail::Outgoing) -> anyhow::Result<()> {
        self.0.send_draft(id, outgoing)
    }
    fn keep_as_draft(
        &self,
        id: Option<&str>,
        outgoing: &mail::Outgoing,
    ) -> anyhow::Result<mail::SavedDraft> {
        self.0.keep_as_draft(id, outgoing)
    }
    fn send_message(&self, outgoing: &mail::Outgoing) -> anyhow::Result<()> {
        self.0.send_message(outgoing)
    }
    fn send_saved_with_copy(&self, id: &str) -> anyhow::Result<mail::SentCopy> {
        use std::sync::atomic::Ordering;
        self.1.sends.fetch_add(1, Ordering::SeqCst);
        if self.1.unanswered.load(Ordering::SeqCst) {
            return Err(anyhow::anyhow!("connection reset").context(mail::MayHaveArrived));
        }
        self.0.send_saved_with_copy(id)
    }
    fn send_with_copy(
        &self,
        draft: Option<&str>,
        outgoing: &mail::Outgoing,
    ) -> anyhow::Result<mail::SentCopy> {
        self.0.send_with_copy(draft, outgoing)
    }
    fn retry_sent_copies(&self) -> Option<mail::SentCopy> {
        self.1
            .retried
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        *self.1.filed.lock().unwrap()
    }
    fn role_folders(&self) -> Vec<(mail::Role, mail::Label)> {
        self.1.roles.lock().unwrap().clone()
    }
}

#[test]
fn the_app_opens_on_the_sample_mail() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    let (demo, rows, accounts) = nimbra.read_with(cx, |nimbra, _| {
        let accounts = nimbra.settings.accounts.len();
        (nimbra.is_demo(), nimbra.mails.len(), accounts)
    });
    assert_eq!(
        accounts, 0,
        "a new install, whatever the app before it signed in to"
    );
    assert!(demo, "no account in the tests' folders: the sample mail");
    assert!(rows > 0);
}

#[test]
fn j_and_k_move_through_the_list() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    // The first J opens the top thread; the next ones move.
    cx.simulate_keystrokes("j");
    let first = nimbra.read_with(cx, |nimbra, _| nimbra.selected);
    cx.simulate_keystrokes("j");
    let next = nimbra.read_with(cx, |nimbra, _| nimbra.selected);
    assert_ne!(next, first);
    cx.simulate_keystrokes("k");
    assert_eq!(nimbra.read_with(cx, |nimbra, _| nimbra.selected), first);
}

#[test]
fn the_keys_come_back_to_the_list_when_the_email_that_had_them_goes() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    cx.simulate_keystrokes("j");
    let first = nimbra.read_with(cx, |nimbra, _| nimbra.selected);
    // An email clicked has the keyboard; opening another conversation drops its view.
    let email = cx.update(|window, cx| {
        let email = cx.focus_handle();
        window.focus(&email, cx);
        email
    });
    drop(email);
    nimbra.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    cx.simulate_keystrokes("j");
    assert_ne!(nimbra.read_with(cx, |nimbra, _| nimbra.selected), first);
}

#[test]
fn e_marks_the_open_thread_done() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    let before = nimbra.read_with(cx, |nimbra, _| nimbra.visible().len());
    // Nothing open yet: the first E opens the top thread, to be seen before it goes.
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    assert_eq!(
        nimbra.read_with(cx, |nimbra, _| nimbra.visible().len()),
        before
    );
    assert!(!nimbra.read_with(cx, |nimbra, _| nimbra.reader_waits()));
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    assert_eq!(
        nimbra.read_with(cx, |nimbra, _| nimbra.visible().len()),
        before - 1
    );
}

#[test]
fn nothing_opens_until_asked() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    let (waits, top) = nimbra.read_with(cx, |nimbra, _| {
        (nimbra.reader_waits(), nimbra.visible().first().copied())
    });
    assert!(waits, "the reader waits until a thread is opened");
    // J opens the top thread, not the one after it.
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    let (waits, open) = nimbra.read_with(cx, |nimbra, _| (nimbra.reader_waits(), nimbra.selected));
    assert!(!waits);
    assert_eq!(Some(open), top);
    // Esc closes it again.
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.reader_waits()));
}

#[test]
fn a_remote_image_that_failed_is_asked_for_again_once_a_conversation_opens() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    let url = "https://images.example.com/logo.png".to_string();
    let state = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| {
            (
                n.image_requests.contains(&url),
                n.image_failed.contains(&url),
            )
        })
    };
    nimbra.update(cx, |n, cx| {
        n.image_requests.insert(url.clone());
        n.image_fetched(url.clone(), Err(anyhow::anyhow!("the server hung up")), cx);
    });
    // Not asked for again as the message is drawn again, nor taken for asked.
    assert_eq!(state(&nimbra, cx), (false, true));
    assert!(!nimbra.read_with(cx, |n, _| n.image_waits(&url)));
    // Opened again: it may load now.
    nimbra.update(cx, |n, cx| n.open_selected(cx));
    cx.run_until_parked();
    assert_eq!(state(&nimbra, cx), (false, false));
    assert!(nimbra.read_with(cx, |n, _| n.image_waits(&url)));
}

#[test]
fn remote_images_kept_past_their_limit_go_as_a_conversation_opens() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    let keep = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, count: usize| {
        nimbra.update(cx, |n, cx| {
            for i in 0..count {
                let url = format!("https://images.example.com/{i}.png");
                let image = gpui::Image::from_bytes(gpui::ImageFormat::Png, Vec::new());
                n.image_requests.insert(url.clone());
                n.images.insert(url, Arc::new(image));
            }
            n.open_selected(cx);
        });
        cx.run_until_parked();
        nimbra.read_with(cx, |n, _| (n.images.len(), n.image_requests.len()))
    };
    assert_eq!(
        keep(&nimbra, cx, 10),
        (10, 10),
        "a few stay for when they show again"
    );
    // One drawn: GPUI keeps it decoded until it is let go.
    let drawn = nimbra
        .read_with(cx, |n, _| n.images.values().next().cloned())
        .expect("kept");
    struct Shown(Arc<gpui::Image>);
    impl Render for Shown {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            gpui::img(self.0.clone()).size(px(10.))
        }
    }
    let view = cx.update(|_, cx| cx.new(|_| Shown(drawn.clone())));
    cx.draw(
        gpui::point(px(0.), px(0.)),
        gpui::size(px(10.), px(10.)),
        |_, _| view.into_any_element(),
    );
    cx.run_until_parked();
    assert!(cx.update(|_, cx| drawn.is_asset_cached(cx)));
    assert_eq!(keep(&nimbra, cx, 500), (0, 0), "past the limit they go");
    assert!(
        !cx.update(|_, cx| drawn.is_asset_cached(cx)),
        "and what was decoded of them"
    );
}

#[test]
fn c_opens_the_composer() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    cx.simulate_keystrokes("c");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.compose.is_some()));
}

#[test]
fn signed_in_the_inbox_lists_the_accounts_mail() {
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX", "UNREAD"], 2_000));
    fake.add(Fake::thread("t2", &["INBOX"], 1_000));
    fake.add(Fake::thread("t3", &["SENT"], 3_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    let (ready, ids) = nimbra.read_with(cx, |nimbra, _| {
        let ids: Vec<String> = nimbra
            .visible()
            .into_iter()
            .filter_map(|row| nimbra.mails[row].id.clone())
            .collect();
        (matches!(nimbra.status, Status::Ready), ids)
    });
    assert!(ready, "signed in, and the inbox listed");
    assert_eq!(ids, ["t1", "t2"]);
}

/// A new message, written as a user does: `c`, the address, Tab past the "Cc Bcc" button
/// to the subject, Tab to the text.
pub(super) fn write_new(cx: &mut gpui::VisualTestContext, to: &str, subject: &str, text: &str) {
    cx.simulate_keystrokes("c");
    cx.simulate_input(to);
    cx.simulate_keystrokes("tab tab");
    cx.simulate_input(subject);
    cx.simulate_keystrokes("tab");
    cx.simulate_input(text);
    cx.run_until_parked();
}

/// Lets `time` pass on the app's clock, and what it started run.
pub(super) fn wait(cx: &mut gpui::VisualTestContext, time: Duration) {
    cx.executor().advance_clock(time);
    cx.run_until_parked();
}

/// How long a sent message can be taken back (Settings › Composing).
pub(super) fn undo_time(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Duration {
    nimbra.read_with(cx, |nimbra, _| {
        crate::outbox::undo_delay(nimbra.settings.undo_send)
    })
}

/// (to, subject, text) of each message the server took.
pub(super) fn sent(fake: &Fake) -> Vec<(String, String, String)> {
    fake.sent
        .lock()
        .unwrap()
        .iter()
        .map(|mail| (mail.to.clone(), mail.subject.clone(), mail.body.clone()))
        .collect()
}

fn mira() -> Vec<(String, String, String)> {
    vec![(
        "mira@example.com".into(),
        "Lunch".into(),
        "See you at noon".into(),
    )]
}

#[test]
fn a_message_sent_reaches_the_server_once_it_can_no_longer_be_taken_back() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    cx.simulate_keystrokes("secondary-enter");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.compose.is_none()));
    assert!(sent(&fake).is_empty(), "it can still be taken back");
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    assert_eq!(sent(&fake), mira());
}

#[test]
fn undo_brings_the_message_back_and_nothing_is_sent() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    cx.simulate_keystrokes("secondary-enter");
    cx.run_until_parked();
    cx.simulate_keystrokes("secondary-z");
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo * 2);
    assert!(sent(&fake).is_empty());
    let subject = nimbra.read_with(cx, |nimbra, cx| {
        let composer = nimbra.compose.as_ref()?;
        Some(composer.subject.read(cx).text())
    });
    assert_eq!(subject.as_deref(), Some("Lunch"));
}

#[test]
fn offline_a_message_waits_and_goes_once_the_server_answers_again() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    fake.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    cx.simulate_keystrokes("secondary-enter");
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    let (offline, waiting) = nimbra.read_with(cx, |nimbra, _| (nimbra.offline, nimbra.queue.len()));
    assert!(offline);
    assert_eq!(waiting, 1, "it waits to be sent");
    assert!(sent(&fake).is_empty());
    fake.offline
        .store(false, std::sync::atomic::Ordering::SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY);
    assert_eq!(sent(&fake), mira());
    let (offline, waiting) = nimbra.read_with(cx, |nimbra, _| (nimbra.offline, nimbra.queue.len()));
    assert!(!offline);
    assert_eq!(waiting, 0);
}

#[test]
fn actions_open_on_what_waited_closes_once_back_online() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    fake.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    cx.simulate_keystrokes("secondary-enter");
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    cx.update(|window, cx| {
        nimbra.update(cx, |nimbra, cx| nimbra.toggle_menu(Menu::Queue, window, cx))
    });
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |nimbra, cx| nimbra.queue_open(cx)));
    fake.offline
        .store(false, std::sync::atomic::Ordering::SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY);
    let (offline, open) =
        nimbra.read_with(cx, |nimbra, cx| (nimbra.offline, nimbra.queue_open(cx)));
    assert!(!offline);
    assert!(
        !open,
        "nothing left to show: the back-online notice takes its place"
    );
}

#[test]
fn an_invitation_that_could_not_be_read_is_read_again_on_reload() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let att = mail::Attachment {
        message_id: "m1".into(),
        attachment_id: "a1".into(),
        name: "invite.ics".into(),
        mime: "text/calendar".into(),
        size: 4,
        rfc_message_id: None,
    };
    let key = ("m1".to_string(), "a1".to_string());
    let read = |cx: &mut gpui::VisualTestContext| {
        nimbra.update(cx, |nimbra, cx| nimbra.read_invite(att.clone(), None, cx));
        cx.run_until_parked();
        nimbra.read_with(cx, |nimbra, _| {
            nimbra.invites.get(&key).map(Option::is_some)
        })
    };
    fake.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(read(cx), Some(false), "offline, it could not be read");
    fake.offline
        .store(false, std::sync::atomic::Ordering::SeqCst);
    nimbra.update(cx, |nimbra, cx| nimbra.reload(cx));
    cx.run_until_parked();
    assert_eq!(read(cx), Some(true), "Reload reads it again");
}

#[test]
fn a_message_the_busy_server_had_no_room_for_waits_and_goes_at_the_next_try() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    fake.busy.store(true, std::sync::atomic::Ordering::SeqCst);
    cx.simulate_keystrokes("secondary-enter");
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    let now = |cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |nimbra, _| {
            (
                nimbra.offline,
                nimbra.queue.len(),
                nimbra.compose.is_some(),
                nimbra.notice.as_ref().map(|notice| notice.to_string()),
            )
        })
    };
    // Nothing left (`sending.rs` keeps it held): it waits, and the app is not offline.
    let busy = Some(t!("sending-busy-queued").to_string());
    assert_eq!(now(cx), (false, 1, false, busy));
    assert!(sent(&fake).is_empty());
    fake.busy.store(false, std::sync::atomic::Ordering::SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY);
    assert_eq!(sent(&fake), mira());
    let gone = Some(t!("sending-sent").to_string());
    assert_eq!(now(cx), (false, 0, false, gone));
}

#[test]
fn a_draft_deleted_elsewhere_comes_back_to_be_sent_again_as_a_new_message() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    // Saved as a draft as it is written.
    wait(cx, Duration::from_secs(5));
    assert_eq!(fake.drafts.lock().unwrap().len(), 1, "saved as a draft");
    fake.drafts.lock().unwrap().clear();
    cx.simulate_keystrokes("secondary-enter");
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    assert!(sent(&fake).is_empty());
    let (error, draft) = nimbra.read_with(cx, |nimbra, _| {
        let composer = nimbra.compose.as_ref();
        (
            composer.and_then(|c| c.error.clone()),
            composer.and_then(|c| c.draft_id.clone()),
        )
    });
    assert_eq!(error, Some(super::composer::draft_gone_on_send()));
    assert_eq!(draft, None, "sent again, it goes as a new message");
}

#[test]
fn a_message_closed_before_its_account_connects_is_saved_once_it_does() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    // The account is opening, its sign-in not read yet (as just after launch).
    let (id, generation) = nimbra.update(cx, |nimbra, cx| {
        let id = mail::new_account_id().expect("an account id");
        nimbra
            .settings
            .accounts
            .push(account(&id, "me@example.com", None));
        nimbra.reset_account(id.clone(), cx);
        (id, nimbra.account_gen)
    });
    cx.run_until_parked();
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    // Closed with Save before it could be saved.
    nimbra.update(cx, |nimbra, cx| {
        assert!(nimbra.connection.is_none());
        if let Some(composer) = &mut nimbra.compose {
            composer.keep_draft = true;
        }
        nimbra.close_compose(cx);
    });
    cx.run_until_parked();
    let (waiting, warns) = nimbra.read_with(cx, |nimbra, cx| {
        (nimbra.parked.len(), nimbra.would_lose(cx))
    });
    assert_eq!(waiting, 1, "kept until it can be saved, not dropped");
    assert!(warns, "quitting now would lose it");
    assert!(fake.drafts.lock().unwrap().is_empty());
    // The sign-in is read: the message is saved to Drafts.
    nimbra.update(cx, |nimbra, cx| {
        nimbra.connected(generation, &id, Ok(Some(fake.clone())), false, cx);
    });
    wait(cx, Duration::from_secs(5));
    assert_eq!(fake.drafts.lock().unwrap().len(), 1, "saved as a draft");
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.parked.is_empty()));
}

#[test]
fn a_message_from_another_connected_account_is_saved_as_it_closes() {
    let shown = Fake::new("me@example.com");
    let other = Fake::new("work@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, shown.clone());
    let work = mail::new_account_id().expect("an account id");
    nimbra.update(cx, |nimbra, _| {
        nimbra
            .settings
            .accounts
            .push(account(&work, "work@example.com", None));
        nimbra.others.insert(work.clone(), other.clone());
        // The account shown is between connections.
        nimbra.connection = None;
    });
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    nimbra.update(cx, |nimbra, cx| {
        if let Some(composer) = &mut nimbra.compose {
            composer.account = Some(work.clone());
            composer.keep_draft = true;
        }
        nimbra.close_compose(cx);
    });
    wait(cx, Duration::from_secs(5));
    assert_eq!(
        other.drafts.lock().unwrap().len(),
        1,
        "saved in its own account"
    );
    assert!(shown.drafts.lock().unwrap().is_empty());
}

#[test]
fn a_message_sent_later_goes_at_the_first_check_once_it_is_due() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    // Due as soon as it is in the list (the schedule is read on the system's clock).
    let now = chrono::Utc::now().timestamp_millis();
    nimbra.update(cx, |nimbra, cx| nimbra.schedule_send(now, cx));
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.compose.is_none()));
    wait(cx, Duration::from_secs(20));
    assert_eq!(sent(&fake), mira());
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.scheduled.is_empty()));
}

/// An inbox of three threads, newest first: t1 read, t2 unread, t3 read; and a label,
/// Work.
pub(super) fn inbox() -> Arc<Fake> {
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX"], 3_000));
    fake.add(Fake::thread("t2", &["INBOX", "UNREAD"], 2_000));
    fake.add(Fake::thread("t3", &["INBOX"], 1_000));
    fake.labels
        .lock()
        .unwrap()
        .push(mail::Label::new("Label_9", "Work"));
    fake
}

/// The list's rows, as thread ids, with `*` after an unread one and `+` after a starred one.
pub(super) fn rows(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Vec<String> {
    nimbra.read_with(cx, |nimbra, _| {
        nimbra
            .visible()
            .into_iter()
            .map(|row| {
                let mail = &nimbra.mails[row];
                let mut id = mail.id.clone().unwrap_or_default();
                if mail.unread {
                    id.push('*');
                }
                if mail.starred {
                    id.push('+');
                }
                id
            })
            .collect()
    })
}

/// J with nothing open yet: the top thread opens, as it must before a key acts on it.
pub(super) fn open_the_top(cx: &mut gpui::VisualTestContext) {
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
}

/// What the server was asked to do to thread `id`.
pub(super) fn asked_of(fake: &Fake, id: &str) -> Vec<String> {
    fake.asked()
        .into_iter()
        .filter(|(thread, _)| thread == id)
        .map(|(_, change)| change)
        .collect()
}

#[test]
fn moving_to_an_unread_thread_reads_it_here_and_on_the_server() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    assert_eq!(rows(&nimbra, cx), ["t1", "t2*", "t3"]);
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["t1", "t2", "t3"]);
    assert_eq!(asked_of(&fake, "t2"), ["MarkRead"]);
    assert!(!fake.labels_of("t2").contains(&"UNREAD".to_string()));
}

#[test]
fn e_marks_the_thread_done_and_z_brings_it_back() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    // The next thread opens in its place, and is read.
    assert_eq!(rows(&nimbra, cx), ["t2", "t3"]);
    assert_eq!(
        fake.labels_of("t1"),
        Vec::<String>::new(),
        "out of the inbox"
    );
    cx.simulate_keystrokes("z");
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["t1", "t2", "t3"]);
    assert_eq!(asked_of(&fake, "t1"), ["Archive", "Unarchive"]);
    assert_eq!(fake.labels_of("t1"), ["INBOX"]);
}

#[test]
fn backspace_puts_the_thread_in_the_trash() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    cx.simulate_keystrokes("backspace");
    cx.run_until_parked();
    // The next thread opens in its place, and is read.
    assert_eq!(rows(&nimbra, cx), ["t2", "t3"]);
    assert_eq!(asked_of(&fake, "t1"), ["Trash"]);
    assert_eq!(fake.labels_of("t1"), ["TRASH"]);
}

#[test]
fn picked_threads_trashed_with_nothing_open_leave_the_next_unread_and_unopened() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    // Nothing opened: t1 and t3 picked by their checkboxes, then trashed.
    nimbra.update(cx, |nimbra, cx| {
        let visible = nimbra.visible();
        nimbra.toggle_pick(visible[0], cx);
        nimbra.toggle_pick(visible[2], cx);
        nimbra.remove_selected(mail::Change::Trash, cx);
    });
    cx.run_until_parked();
    assert_eq!(asked_of(&fake, "t1"), ["Trash"]);
    assert_eq!(asked_of(&fake, "t3"), ["Trash"]);
    // The one left is neither opened nor read: nobody opened it.
    assert!(asked_of(&fake, "t2").is_empty());
    assert_eq!(rows(&nimbra, cx), ["t2*"]);
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.reader_waits()));
}

#[test]
fn s_stars_the_thread_and_again_takes_the_star_off() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    cx.simulate_keystrokes("s");
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["t1+", "t2*", "t3"]);
    cx.simulate_keystrokes("s");
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["t1", "t2*", "t3"]);
    assert_eq!(asked_of(&fake, "t1"), ["Star", "Unstar"]);
}

#[test]
fn ctrl_shift_c_copies_the_senders_address() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    cx.simulate_keystrokes("ctrl-shift-c");
    cx.run_until_parked();
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("t1@example.com")
    );
    assert_eq!(notice(&nimbra, cx).as_deref(), Some("Address copied"));
    // Copying changes nothing on the server.
    assert!(asked_of(&fake, "t1").is_empty());
}

#[test]
fn u_marks_a_read_thread_unread() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    cx.simulate_keystrokes("u");
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["t1*", "t2*", "t3"]);
    assert_eq!(asked_of(&fake, "t1"), ["MarkUnread"]);
}

#[test]
fn bang_reports_the_thread_as_spam() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    cx.simulate_keystrokes("!");
    cx.run_until_parked();
    // The next thread opens in its place, and is read.
    assert_eq!(rows(&nimbra, cx), ["t2", "t3"]);
    assert_eq!(asked_of(&fake, "t1"), ["Spam"]);
    assert_eq!(fake.labels_of("t1"), ["SPAM"]);
}

#[test]
fn v_moves_the_thread_to_a_label_typed_in_the_palette() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    cx.simulate_keystrokes("v");
    cx.simulate_input("Work");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    // The next thread opens in its place, and is read.
    assert_eq!(rows(&nimbra, cx), ["t2", "t3"]);
    assert_eq!(
        asked_of(&fake, "t1"),
        ["relabel +[\"Label_9\"] -[]", "Archive"]
    );
    assert_eq!(fake.labels_of("t1"), ["Label_9"]);
}

#[test]
fn offline_a_move_to_a_label_waits_and_goes_in_order_once_the_server_answers_again() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    fake.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    cx.simulate_keystrokes("v");
    cx.simulate_input("Work");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["t2", "t3"]);
    assert!(asked_of(&fake, "t1").is_empty());
    fake.offline
        .store(false, std::sync::atomic::Ordering::SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY);
    assert_eq!(
        asked_of(&fake, "t1"),
        ["relabel +[\"Label_9\"] -[]", "Archive"]
    );
    assert_eq!(fake.labels_of("t1"), ["Label_9"]);
}

#[test]
fn h_snoozes_the_thread_until_the_time_picked() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    cx.simulate_keystrokes("h");
    let menu = nimbra
        .read_with(cx, |nimbra, _| nimbra.snooze_window)
        .expect("the snooze menu opens");
    // Its first time.
    cx.cx.simulate_keystrokes(menu.into(), "enter");
    cx.run_until_parked();
    // The next thread opens in its place, and is read.
    assert_eq!(rows(&nimbra, cx), ["t2", "t3"]);
    let snoozed: Vec<String> = nimbra.read_with(cx, |nimbra, _| {
        nimbra.snoozed.iter().map(|s| s.thread_id.clone()).collect()
    });
    assert_eq!(snoozed, ["t1"]);
    assert_eq!(
        fake.labels_of("t1"),
        Vec::<String>::new(),
        "out of the inbox"
    );
}

#[test]
fn a_reply_ends_a_snooze_while_another_mailbox_is_open() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    cx.simulate_keystrokes("h");
    let menu = nimbra
        .read_with(cx, |nimbra, _| nimbra.snooze_window)
        .expect("the snooze menu opens");
    cx.cx.simulate_keystrokes(menu.into(), "enter");
    cx.run_until_parked();
    // Away from the inbox, a reply comes in and the check puts it there.
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Starred, cx));
    cx.run_until_parked();
    let reply = Fake::thread("t1", &["INBOX", "UNREAD"], 9_000);
    fake.add(reply.clone());
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        n.arrived(&account, vec![Mail::from_summary(reply)], cx)
    });
    cx.run_until_parked();
    // Its snooze is over: it never comes back a second time.
    let snoozed = nimbra.read_with(cx, |n, _| n.snoozed.len());
    assert_eq!(snoozed, 0);
}

/// An account's server with one thread in its inbox, `id`.
pub(super) fn server_with(email: &str, id: &str) -> Arc<Fake> {
    let fake = Fake::new(email);
    fake.add(Fake::thread(id, &["INBOX"], 1_000));
    fake
}

/// The account shown, and its list's rows.
fn shown(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> (String, Vec<String>) {
    let account = nimbra.read_with(cx, |nimbra, _| nimbra.account_id.clone());
    (account, rows(nimbra, cx))
}

#[test]
fn launched_with_two_accounts_the_one_shown_last_is_signed_in() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[work, home]);
    let ready = nimbra.read_with(cx, |nimbra, _| matches!(nimbra.status, Status::Ready));
    assert!(ready);
    assert_eq!(shown(&nimbra, cx), (ids[0].clone(), vec!["w1".to_string()]));
}

#[test]
fn choosing_the_other_account_in_the_sidebar_shows_its_mail_and_back() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[work, home]);
    // What Return or a click on the account's row in the sidebar does.
    let go = |id: &str, nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.update(cx, |nimbra, cx| {
            nimbra.go_to_row(SidebarRow::Account(id.to_string()), cx)
        });
        cx.run_until_parked();
    };
    go(&ids[1], &nimbra, cx);
    assert_eq!(shown(&nimbra, cx), (ids[1].clone(), vec!["h1".to_string()]));
    go(&ids[0], &nimbra, cx);
    assert_eq!(shown(&nimbra, cx), (ids[0].clone(), vec!["w1".to_string()]));
}

/// Where an earlier run left the window: All inboxes, with `account` shown.
pub(super) fn left_on_all_inboxes(account: &str) {
    let place = crate::place::Place::of(account, View::ALL_INBOXES, None).expect("a place");
    crate::place::save(place);
}

#[test]
fn a_launch_left_on_all_inboxes_opens_there_at_once() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) =
        launched_after(&mut app, &[work, home], |ids| left_on_all_inboxes(&ids[0]));
    assert_eq!(nimbra.read_with(cx, |n, _| n.mailbox), View::ALL_INBOXES);
    let mut listed = rows(&nimbra, cx);
    listed.sort();
    assert_eq!(listed, ["h1", "w1"]);
}

#[test]
fn undo_in_all_inboxes_puts_back_each_accounts_copy_of_the_same_thread() {
    // One email to both addresses: an IMAP thread id is the root message's, the same in both.
    let (work, home) = (
        server_with("me@work.example", "t1"),
        server_with("me@home.example", "t1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_after(&mut app, &[work.clone(), home.clone()], |ids| {
        left_on_all_inboxes(&ids[0])
    });
    let row_of = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, account: &str| {
        nimbra.read_with(cx, |nimbra, _| {
            (0..nimbra.mails.len())
                .find(|&i| {
                    nimbra.mails[i].id.as_deref() == Some("t1")
                        && nimbra.account_of(&nimbra.mails[i]) == account
                })
                .expect("its copy is listed")
        })
    };
    // Work's copy to the Trash, then home's archived.
    for (account, change) in [
        (&ids[0], mail::Change::Trash),
        (&ids[1], mail::Change::Archive),
    ] {
        let row = row_of(&nimbra, cx, account);
        nimbra.update(cx, |nimbra, cx| {
            nimbra.selected = row;
            nimbra.remove_selected(change, cx);
        });
        cx.run_until_parked();
    }
    // Both undone: each copy goes back from where it went.
    for _ in 0..2 {
        nimbra.update(cx, |nimbra, cx| nimbra.undo(cx));
        cx.run_until_parked();
    }
    wait(cx, Duration::from_secs(10));
    assert_eq!(asked_of(&work, "t1"), ["Trash", "Untrash"]);
    assert_eq!(asked_of(&home, "t1"), ["Archive", "Unarchive"]);
}

#[test]
fn an_account_that_opens_late_fills_in_all_inboxes() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    // The other account's sign-in is not there yet at launch.
    let (_one, ids, nimbra, cx) = launched_after(&mut app, &[work, home.clone()], |ids| {
        left_on_all_inboxes(&ids[0]);
        sign_ins().retain(|(id, _)| *id == ids[0]);
    });
    assert_eq!(nimbra.read_with(cx, |n, _| n.mailbox), View::ALL_INBOXES);
    assert_eq!(rows(&nimbra, cx), ["w1"]);
    // Its sign-in found: its store opens, and its mail joins the list on screen.
    sign_ins().push((ids[1].clone(), home));
    nimbra.update(cx, |n, cx| n.connect_others(cx));
    cx.run_until_parked();
    let mut listed = rows(&nimbra, cx);
    listed.sort();
    assert_eq!(listed, ["h1", "w1"]);
}

#[test]
fn all_inboxes_entered_again_lists_an_account_whose_inbox_is_not_on_disk() {
    // Their mail is older than what the kept mail holds, and the other account was never
    // shown on its own: nothing of its Inbox is on disk.
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[work, home]);
    let all_inboxes = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.update(cx, |nimbra, cx| {
            nimbra.select_mailbox(View::ALL_INBOXES, cx)
        });
        cx.run_until_parked();
        let mut listed = rows(nimbra, cx);
        listed.sort();
        listed
    };
    assert_eq!(all_inboxes(&nimbra, cx), ["h1", "w1"]);
    // Back to the Inbox, and All inboxes no longer kept in memory (as when an account is
    // turned on or off): read from disk again, which has only the account shown's.
    nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(View::Inbox, cx));
    cx.run_until_parked();
    nimbra.update(cx, |nimbra, _| {
        nimbra.cache.retain(|view, _| !view.is_every())
    });
    assert_eq!(all_inboxes(&nimbra, cx), ["h1", "w1"]);
}

#[test]
fn all_inboxes_entered_after_an_account_is_turned_on_lists_its_new_mail() {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("after 1970")
        .as_millis();
    let now = i64::try_from(now).expect("a date");
    let servers = ["work", "home", "play"].map(|name| {
        let fake = Fake::new(&format!("me@{name}.example"));
        fake.add(Fake::thread(&name[..1], &["INBOX"], now - 3_600_000));
        fake
    });
    let play = servers[2].clone();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &servers);
    let all_inboxes = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.update(cx, |nimbra, cx| {
            nimbra.select_mailbox(View::ALL_INBOXES, cx)
        });
        cx.run_until_parked();
        let mut listed = rows(nimbra, cx);
        listed.sort();
        nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(View::Inbox, cx));
        cx.run_until_parked();
        listed
    };
    assert_eq!(all_inboxes(&nimbra, cx), ["h", "p", "w"]);
    nimbra.update(cx, |nimbra, cx| nimbra.turn_account_off(ids[2].clone(), cx));
    cx.run_until_parked();
    assert_eq!(all_inboxes(&nimbra, cx), ["h", "w"]);
    // Mail for it while it is off, and back on from the Inbox.
    play.add(Fake::thread("p2", &["INBOX"], now - 60_000));
    play.changes.lock().unwrap().threads = vec!["p2".to_string()];
    nimbra.update(cx, |nimbra, cx| nimbra.turn_account_on(ids[2].clone(), cx));
    cx.run_until_parked();
    assert_eq!(all_inboxes(&nimbra, cx), ["h", "p", "p2", "w"]);
}

/// The names of every account's labels, as All inboxes has them (`every_labels`).
fn every_label_names(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Vec<String> {
    nimbra.read_with(cx, |nimbra, _| {
        let mut names: Vec<String> = nimbra.every_labels.iter().map(|l| l.name.clone()).collect();
        names.sort();
        names
    })
}

#[test]
fn another_accounts_labels_kept_in_its_store_are_in_all_inboxes_from_launch() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let travel = mail::Client::create_label(&*home, "Travel").expect("a label");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_after(&mut app, &[work, home], |ids| {
        left_on_all_inboxes(&ids[0]);
        // What its store kept when it was last shown.
        let store = crate::store::Store::open(&ids[1]).expect("its store");
        let meta = nimbra_core::listing::Meta {
            account: "me@home.example".to_string(),
            labels: vec![travel],
            ..Default::default()
        };
        store.save("meta", &meta).expect("its meta");
    });
    assert_eq!(nimbra.read_with(cx, |n, _| n.mailbox), View::ALL_INBOXES);
    assert!(every_label_names(&nimbra, cx).contains(&"Travel".to_string()));
}

#[test]
fn an_account_left_for_another_brings_its_labels_to_all_inboxes() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    mail::Client::create_label(&*work, "Projects").expect("a label");
    mail::Client::create_label(&*home, "Travel").expect("a label");
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[work, home]);
    for id in [&ids[1], &ids[0]] {
        nimbra.update(cx, |nimbra, cx| {
            nimbra.go_to_row(SidebarRow::Account(id.to_string()), cx)
        });
        cx.run_until_parked();
    }
    nimbra.update(cx, |nimbra, cx| {
        nimbra.select_mailbox(View::ALL_INBOXES, cx)
    });
    cx.run_until_parked();
    assert_eq!(every_label_names(&nimbra, cx), ["Projects", "Travel"]);
}

#[test]
fn an_account_left_before_its_labels_were_read_keeps_those_known_in_all_inboxes() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    mail::Client::create_label(&*home, "Travel").expect("a label");
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[work, home]);
    let go = |id: &str, nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.update(cx, |nimbra, cx| {
            nimbra.go_to_row(SidebarRow::Account(id.to_string()), cx)
        });
        cx.run_until_parked();
    };
    // Shown once: its labels listed, and handed over as it is left.
    go(&ids[1], &nimbra, cx);
    go(&ids[0], &nimbra, cx);
    // Shown again, and left with none listed (offline, its store not read for them).
    go(&ids[1], &nimbra, cx);
    nimbra.update(cx, |nimbra, _| {
        nimbra.labels.clear();
        nimbra.labels_listed = false;
    });
    go(&ids[0], &nimbra, cx);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.select_mailbox(View::ALL_INBOXES, cx)
    });
    cx.run_until_parked();
    assert_eq!(every_label_names(&nimbra, cx), ["Travel"]);
}

#[test]
fn an_account_left_with_its_last_label_deleted_brings_none_to_all_inboxes() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let old = mail::Client::create_label(&*home, "Old").expect("a label");
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[work, home]);
    let go = |id: &str, nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.update(cx, |nimbra, cx| {
            nimbra.go_to_row(SidebarRow::Account(id.to_string()), cx)
        });
        cx.run_until_parked();
    };
    go(&ids[1], &nimbra, cx);
    nimbra.update(cx, |nimbra, cx| nimbra.delete_label(old.id.clone(), cx));
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.labels.is_empty()));
    go(&ids[0], &nimbra, cx);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.select_mailbox(View::ALL_INBOXES, cx)
    });
    cx.run_until_parked();
    assert!(every_label_names(&nimbra, cx).is_empty());
}

#[test]
fn a_label_made_in_another_account_stays_in_all_inboxes_when_it_lists_again() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[work, home.clone()]);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.select_mailbox(View::ALL_INBOXES, cx)
    });
    cx.run_until_parked();
    // Made for one of its threads, from All inboxes: its store has not listed it.
    let made = mail::Client::create_label(&*home, "Receipts").expect("a label");
    nimbra.update(cx, |nimbra, _| nimbra.learn_label(&ids[1], made));
    nimbra.update(cx, |nimbra, cx| nimbra.refresh(cx));
    cx.run_until_parked();
    assert_eq!(every_label_names(&nimbra, cx), ["Receipts"]);
}

/// The accounts saved on disk, by id.
fn saved_accounts() -> Vec<String> {
    crate::settings::flush();
    crate::settings::load()
        .accounts
        .into_iter()
        .map(|account| account.id)
        .collect()
}

fn notice(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Option<SharedString> {
    nimbra.read_with(cx, |nimbra, _| nimbra.notice.clone())
}

#[test]
fn signing_out_shows_the_other_account() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[work, home]);
    // Settings › Accounts › Sign out, for the account shown.
    nimbra.update(cx, |nimbra, cx| nimbra.sign_out(cx));
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), (ids[1].clone(), vec!["h1".to_string()]));
    // Still said once the other account's list is in.
    assert_eq!(notice(&nimbra, cx), Some(t!("accounts-signed-out-other")));
    assert_eq!(saved_accounts(), [ids[1].clone()]);
}

#[test]
fn signing_out_of_the_last_account_leaves_nothing_of_its_mail() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    nimbra.update(cx, |nimbra, cx| nimbra.sign_out(cx));
    cx.run_until_parked();
    let signed_out = nimbra.read_with(cx, |nimbra, _| matches!(nimbra.status, Status::SignedOut));
    assert!(signed_out);
    assert!(rows(&nimbra, cx).is_empty());
    assert_eq!(notice(&nimbra, cx), Some(t!("accounts-signed-out")));
    assert!(saved_accounts().is_empty());
}

#[test]
fn an_expired_sign_in_keeps_the_mail_kept_on_this_computer() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    nimbra_core::store::Store::open(&ids[0])
        .unwrap()
        .save("kept-mark", &7u32)
        .unwrap();
    // Google ended the sign-in (Sign out on another device revoked it, say).
    let expired = anyhow::Error::new(mail::SignedOut {
        account: ids[0].clone(),
    });
    nimbra.update(cx, |nimbra, cx| nimbra.fail(expired, cx));
    cx.run_until_parked();
    let signed_out = nimbra.read_with(cx, |nimbra, _| matches!(nimbra.status, Status::SignedOut));
    assert!(signed_out);
    // Long enough for a wipe off the main thread, as it was done before.
    std::thread::sleep(std::time::Duration::from_millis(500));
    let kept = nimbra_core::store::Store::open(&ids[0])
        .unwrap()
        .load::<u32>("kept-mark");
    assert_eq!(kept, Some(7), "signing in again finds the kept mail");
    assert_eq!(saved_accounts(), ids);
}

/// The sign-in of the account shown ended, as its server says.
fn expire_shown(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        // Nor does what is saved sign it in again.
        sign_ins().retain(|(id, _)| *id != account);
        n.fail(anyhow::Error::new(mail::SignedOut { account }), cx);
    });
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.status == Status::SignedOut));
}

#[test]
fn all_inboxes_opens_from_an_account_that_needs_signing_in_again() {
    // Left on its own Inbox or on All inboxes, with its sign-in ended or failed.
    for (on_all, failed) in [(false, false), (true, false), (false, true)] {
        let (work, home) = (
            server_with("me@work.example", "w1"),
            server_with("me@home.example", "h1"),
        );
        let mut app = gpui::TestAppContext::single();
        let (_one, ids, nimbra, cx) = launched_after(&mut app, &[work, home], |ids| {
            if on_all {
                left_on_all_inboxes(&ids[0]);
            }
        });
        expire_shown(&nimbra, cx);
        nimbra.update(cx, |n, cx| {
            if failed {
                n.status = Status::Failed("no".into());
            }
            n.go_to_row(crate::keyboard::Row::AllInboxes, cx);
        });
        cx.run_until_parked();
        let (mailbox, ready) = nimbra.read_with(cx, |n, _| (n.mailbox, n.status == Status::Ready));
        assert_eq!(mailbox, View::ALL_INBOXES);
        assert!(ready);
        // Over the connected account, with its mail; the other keeps its place in the list.
        assert_eq!(shown(&nimbra, cx), (ids[1].clone(), vec!["h1".to_string()]));
        assert_eq!(saved_accounts(), ids);
    }
}

#[test]
fn all_inboxes_with_no_account_connected_stays_on_signing_in() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[work, home]);
    expire_shown(&nimbra, cx);
    nimbra.update(cx, |n, cx| {
        n.others.clear();
        n.select_mailbox(View::ALL_INBOXES, cx);
    });
    cx.run_until_parked();
    let (account, signed_out) = nimbra.read_with(cx, |n, _| {
        (n.account_id.clone(), n.status == Status::SignedOut)
    });
    assert_eq!(account, ids[0]);
    assert!(signed_out);
}

#[test]
fn removing_another_account_keeps_the_one_shown() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[work, home]);
    // Settings › Accounts › Remove, for the account not shown.
    let home_id = ids[1].clone();
    nimbra.update(cx, |nimbra, cx| nimbra.remove_account(home_id, cx));
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), (ids[0].clone(), vec!["w1".to_string()]));
    assert_eq!(
        notice(&nimbra, cx),
        Some(t!("accounts-removed", email = "me@home.example"))
    );
    assert_eq!(saved_accounts(), [ids[0].clone()]);
}

/// The accounts saved as turned off, by id.
fn saved_off() -> Vec<String> {
    crate::settings::flush();
    crate::settings::load().off_accounts.into_iter().collect()
}

#[test]
fn an_account_turned_off_leaves_the_window_and_comes_back_when_on() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[work, home]);
    // Settings › Accounts › its switch, for the account shown: the other one takes its place.
    let work_id = ids[0].clone();
    nimbra.update(cx, |n, cx| n.turn_account_off(work_id.clone(), cx));
    cx.run_until_parked();
    let (shown, connected) = nimbra.read_with(cx, |n, _| {
        (n.account_id.clone(), n.others.contains_key(&work_id))
    });
    assert_eq!(shown, ids[1]);
    assert!(!connected);
    assert_eq!(
        notice(&nimbra, cx),
        Some(t!("accounts-turned-off", email = "me@work.example"))
    );
    // Still listed, with its sign-in: only off.
    assert_eq!(saved_accounts(), ids);
    assert_eq!(saved_off(), std::slice::from_ref(&work_id));
    // The last account on stays on.
    let home_id = ids[1].clone();
    nimbra.update(cx, |n, cx| n.turn_account_off(home_id, cx));
    cx.run_until_parked();
    assert_eq!(saved_off(), std::slice::from_ref(&work_id));
    // On again, it is connected, as at launch.
    nimbra.update(cx, |n, cx| n.turn_account_on(work_id.clone(), cx));
    cx.run_until_parked();
    assert!(saved_off().is_empty());
    assert!(nimbra.read_with(cx, |n, _| n.others.contains_key(&work_id)));
}

#[test]
fn an_account_not_shown_turned_off_in_all_inboxes_leaves_the_one_shown() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) =
        launched_after(&mut app, &[work, home], |ids| left_on_all_inboxes(&ids[0]));
    let home_id = ids[1].clone();
    nimbra.update(cx, |n, cx| n.turn_account_off(home_id.clone(), cx));
    cx.run_until_parked();
    // With one account on, there is no All inboxes: its inbox instead.
    let (shown, mailbox, every, connected) = nimbra.read_with(cx, |n, _| {
        (
            n.account_id.clone(),
            n.mailbox,
            n.every_mode(),
            n.others.contains_key(&home_id),
        )
    });
    assert_eq!(shown, ids[0]);
    assert_eq!(mailbox, View::Inbox);
    assert!(!every && !connected);
    assert_eq!(saved_off(), [home_id]);
}

#[test]
fn signing_out_of_the_last_account_on_turns_another_on_and_shows_it() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[work, home]);
    let home_id = ids[1].clone();
    nimbra.update(cx, |n, cx| n.turn_account_off(home_id, cx));
    cx.run_until_parked();
    // Settings › Accounts › Sign out, for the one account on: not Welcome, the other one.
    nimbra.update(cx, |n, cx| n.sign_out(cx));
    cx.run_until_parked();
    let (shown, signed_out) = nimbra.read_with(cx, |n, _| {
        (n.account_id.clone(), matches!(n.status, Status::SignedOut))
    });
    assert_eq!(shown, ids[1]);
    assert!(!signed_out);
    assert_eq!(notice(&nimbra, cx), Some(t!("accounts-signed-out-other")));
    assert_eq!(saved_accounts(), [ids[1].clone()]);
    assert!(saved_off().is_empty());
}

#[test]
fn an_account_with_a_message_on_its_way_is_not_turned_off() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[work, home]);
    let home_id = ids[1].clone();
    // A message of the account not shown, on its way.
    let client = Fake::new("me@home.example") as Arc<mail::Client>;
    let mail = QueuedMail {
        draft_id: None,
        outgoing: mail::Outgoing::default(),
    };
    let job = Job::new(home_id.clone(), 1, client, None, mail).unwrap();
    nimbra.update(cx, |n, cx| {
        n.sends.push(job);
        n.turn_account_off(home_id.clone(), cx);
    });
    assert_eq!(notice(&nimbra, cx), Some(t!("accounts-still-sending-off")));
    assert!(saved_off().is_empty());
    // Once it is sent.
    nimbra.update(cx, |n, cx| {
        n.sends.clear();
        n.turn_account_off(home_id.clone(), cx);
    });
    assert_eq!(saved_off(), [home_id]);
}

#[test]
fn an_account_whose_message_is_on_its_way_signs_out_once_it_is_sent() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[work.clone(), home]);
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    cx.simulate_keystrokes("secondary-enter");
    cx.run_until_parked();
    nimbra.update(cx, |nimbra, cx| nimbra.sign_out(cx));
    cx.run_until_parked();
    assert_eq!(notice(&nimbra, cx), Some(t!("accounts-still-sending")));
    assert_eq!(saved_accounts(), ids);
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    assert_eq!(sent(&work), mira());
    nimbra.update(cx, |nimbra, cx| nimbra.sign_out(cx));
    cx.run_until_parked();
    assert_eq!(saved_accounts(), [ids[1].clone()]);
}

/// An account's server whose inbox has a conversation of three messages, `t` (a, b and c,
/// c newest), and a conversation of one, `solo` (its message `s`), older than them: all from
/// the last minute, inside the window of mail kept on this computer.
fn conversation() -> Arc<Fake> {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    fake.add_message("solo", "s", &["INBOX"], now - 40_000);
    fake.add_message("t", "a", &["INBOX"], now - 30_000);
    fake.add_message("t", "b", &["INBOX"], now - 20_000);
    fake.add_message("t", "c", &["INBOX"], now - 10_000);
    fake
}

/// Settings › Appearance › Group messages into conversations, turned `on` or off.
fn group_conversations(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, on: bool) {
    nimbra.update(cx, |nimbra, cx| nimbra.set_conversations(on, cx));
    cx.run_until_parked();
}

#[test]
fn by_default_a_conversation_is_one_row() {
    let fake = conversation();
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, &[fake]);
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.settings.conversations));
    assert_eq!(rows(&nimbra, cx), ["t", "solo"]);
    let count = nimbra.read_with(cx, |nimbra, _| nimbra.mails[0].thread.clone());
    assert_eq!(count.as_deref(), Some("3"), "the message count pill");
}

#[test]
fn with_conversations_off_each_message_is_a_row_of_its_own() {
    let fake = conversation();
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group_conversations(&nimbra, cx, false);
    let (c, b, a, s) = (
        mail::message_row_id("t", "c"),
        mail::message_row_id("t", "b"),
        mail::message_row_id("t", "a"),
        mail::message_row_id("solo", "s"),
    );
    assert_eq!(rows(&nimbra, cx), [c.as_str(), &b, &a, &s]);
    let (pill, sender) = nimbra.read_with(cx, |nimbra, _| {
        (
            nimbra.mails[0].thread.clone(),
            nimbra.mails[0].sender.clone(),
        )
    });
    assert_eq!(pill, None, "no message count pill");
    assert_eq!(sender, "Sender c", "the message's own sender");

    // Opening one shows that message alone, none of its conversation's before it.
    open_the_top(cx);
    let (loaded, earlier, key) = nimbra.read_with(cx, |nimbra, _| {
        let mail = &nimbra.mails[nimbra.selected];
        (mail.loaded, mail.earlier.len(), mail.header.key.clone())
    });
    assert!(loaded);
    assert_eq!(earlier, 0);
    assert_eq!(key, "c");

    // Archiving it changes that message alone, here and on the server.
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), [b.as_str(), &a, &s]);
    assert_eq!(asked_of(&fake, &c), ["Archive"]);
    assert!(
        asked_of(&fake, "t").is_empty(),
        "the conversation is not touched"
    );
    let inbox: Vec<bool> = fake
        .messages_of("t")
        .iter()
        .map(|m| m.labels.iter().any(|l| l == "INBOX"))
        .collect();
    assert_eq!(inbox, [true, true, false]);

    // Back on: the conversation, one row again, and no kept list of messages.
    group_conversations(&nimbra, cx, true);
    assert_eq!(rows(&nimbra, cx), ["t", "solo"]);
    let kept = nimbra.read_with(cx, |nimbra, _| {
        let db = nimbra.db_of(&nimbra.account_id).expect("the kept mail");
        db.page_of(View::Inbox, None, None, 50, true)
            .expect("read")
            .rows
            .len()
    });
    assert_eq!(kept, 0, "the lists of messages are dropped");
}

#[test]
fn with_conversations_off_a_message_snoozes_and_wakes_with_its_conversation() {
    let fake = conversation();
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group_conversations(&nimbra, cx, false);
    let ids: Vec<String> = ["c", "b", "a"]
        .iter()
        .map(|m| mail::message_row_id("t", m))
        .collect();
    let solo = mail::message_row_id("solo", "s");
    open_the_top(cx);
    cx.simulate_keystrokes("h");
    let menu = nimbra
        .read_with(cx, |nimbra, _| nimbra.snooze_window)
        .expect("the snooze menu opens");
    cx.cx.simulate_keystrokes(menu.into(), "enter");
    cx.run_until_parked();
    // The whole conversation leaves the inbox, here and on the server, as one snooze.
    assert_eq!(rows(&nimbra, cx), [solo.as_str()]);
    let snoozed: Vec<String> = nimbra.read_with(cx, |nimbra, _| {
        nimbra.snoozed.iter().map(|s| s.thread_id.clone()).collect()
    });
    assert_eq!(snoozed, ["t"]);
    for id in &ids {
        assert_eq!(asked_of(&fake, id), ["Archive"], "{id}");
    }
    assert!(
        fake.messages_of("t")
            .iter()
            .all(|m| !m.labels.iter().any(|l| l == "INBOX"))
    );
    // Snoozed lists the conversation, once.
    nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(View::Snoozed, cx));
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["t"]);
    // Its time comes: the conversation is back in the inbox, each of its messages a row.
    nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(View::Inbox, cx));
    cx.run_until_parked();
    nimbra.update(cx, |nimbra, cx| {
        nimbra.snoozed[0].until_ms = 0;
        nimbra.wake_due(cx);
    });
    cx.run_until_parked();
    // The server's change feed says what the wake changed, at the next check.
    fake.changes.lock().unwrap().threads = vec!["t".to_string()];
    nimbra.update(cx, |nimbra, cx| nimbra.refresh(cx));
    cx.run_until_parked();
    assert!(
        fake.messages_of("t")
            .iter()
            .all(|m| m.labels.iter().any(|l| l == "INBOX"))
    );
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.snoozed.is_empty()));
    let listed: Vec<String> = rows(&nimbra, cx)
        .into_iter()
        .map(|id| id.trim_end_matches('*').to_string())
        .collect();
    assert_eq!(listed, [ids[0].as_str(), &ids[1], &ids[2], &solo]);
}

/// The row open in the reading pane, if any.
fn opened(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Option<String> {
    nimbra.read_with(cx, |nimbra, _| {
        nimbra.opened.as_ref()?;
        nimbra.mails.get(nimbra.selected)?.id.clone()
    })
}

#[test]
fn a_notification_opens_what_it_is_about_in_either_kind_of_list() {
    let fake = conversation();
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[fake]);
    let account = ids[0].clone();
    // The change feed tells of conversations: in a list of messages, its newest one opens.
    group_conversations(&nimbra, cx, false);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.open_thread(format!("acct:{account}:t"), cx)
    });
    cx.run_until_parked();
    assert_eq!(opened(&nimbra, cx), Some(mail::message_row_id("t", "c")));
    // A message's, in a list of conversations: its conversation opens.
    group_conversations(&nimbra, cx, true);
    let older = mail::message_row_id("t", "a");
    nimbra.update(cx, |nimbra, cx| {
        nimbra.open_thread(format!("acct:{account}:{older}"), cx)
    });
    cx.run_until_parked();
    assert_eq!(opened(&nimbra, cx).as_deref(), Some("t"));
    // And as always, a conversation's in a list of conversations.
    nimbra.update(cx, |nimbra, cx| {
        nimbra.open_thread(format!("acct:{account}:solo"), cx)
    });
    cx.run_until_parked();
    assert_eq!(opened(&nimbra, cx).as_deref(), Some("solo"));
}

#[test]
fn with_conversations_off_a_kept_inbox_follows_the_change_feed_instead_of_listing_again() {
    let fake = conversation();
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group_conversations(&nimbra, cx, false);
    nimbra.update(cx, |nimbra, cx| nimbra.refresh(cx));
    cx.run_until_parked();
    let listed = rows(&nimbra, cx);
    // A message the feed has not told of yet: checks that read the kept mail do not see it,
    // however many there are.
    let now = chrono::Utc::now().timestamp_millis();
    fake.add_message("t", "d", &["INBOX"], now);
    for _ in 0..3 {
        nimbra.update(cx, |nimbra, cx| nimbra.refresh(cx));
        cx.run_until_parked();
    }
    assert_eq!(
        rows(&nimbra, cx),
        listed,
        "not listed again from the server"
    );
    // Told of, its conversation's messages are read again, and the new one is listed.
    fake.changes.lock().unwrap().threads = vec!["t".to_string()];
    nimbra.update(cx, |nimbra, cx| nimbra.refresh(cx));
    cx.run_until_parked();
    let d = mail::message_row_id("t", "d");
    assert!(rows(&nimbra, cx).contains(&d), "{:?}", rows(&nimbra, cx));
}

#[test]
fn checks_asked_for_while_one_is_on_its_way_make_one_more_after_it() {
    let fake = conversation();
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    group_conversations(&nimbra, cx, false);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.refresh(cx);
        // The feed, a timer and the window coming to the front, while it is on its way.
        for _ in 0..3 {
            nimbra.refresh(cx);
        }
        assert!(nimbra.fetching() && nimbra.sync_owed);
    });
    cx.run_until_parked();
    let (fetching, owed) = nimbra.read_with(cx, |nimbra, _| (nimbra.fetching(), nimbra.sync_owed));
    assert!(!fetching && !owed, "one more ran, and none is owed");
}

/// Picks the rows of these threads, as a click with ⌘ on each would.
fn pick(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, ids: &[&str]) {
    nimbra.update(cx, |nimbra, _| {
        nimbra.picked = nimbra
            .mails
            .iter()
            .enumerate()
            .filter(|(_, m)| m.id.as_deref().is_some_and(|id| ids.contains(&id)))
            .map(|(row, _)| row)
            .collect();
    });
}

/// The action queue's pill, as it would show.
fn queue_pill(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Option<queue::Pill> {
    nimbra.read_with(cx, |nimbra, _| nimbra.queue_pill())
}

/// The action made last.
fn last_job(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> u64 {
    nimbra.read_with(cx, |nimbra, _| {
        let rows = nimbra.queue_rows();
        rows.now
            .iter()
            .chain(&rows.done)
            .find_map(|row| match row.press {
                Some(queue::Press::Cancel(job) | queue::Press::Retry(job)) => Some(job),
                _ => None,
            })
            .expect("an action in the queue")
    })
}

#[test]
fn a_bulk_action_runs_as_one_action_and_finishes_with_undo_offered() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    pick(&nimbra, cx, &["t1", "t2"]);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.remove_selected(mail::Change::Archive, cx)
    });
    assert!(
        matches!(
            queue_pill(&nimbra, cx),
            Some(queue::Pill::Running { total: 2, .. })
        ),
        "the pill shows while it is on its way"
    );
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["t3"]);
    assert_eq!(
        queue_pill(&nimbra, cx),
        None,
        "hidden once nothing is queued"
    );
    let finished = nimbra.read_with(cx, |nimbra, _| nimbra.queue_rows().done);
    assert_eq!(finished.len(), 1);
    assert_eq!(finished[0].count, "2");
    assert_eq!(finished[0].press, Some(queue::Press::Undo));
}

#[test]
fn cancelling_an_action_before_its_turn_sends_nothing_and_puts_its_threads_back() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    pick(&nimbra, cx, &["t1", "t2"]);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.remove_selected(mail::Change::Archive, cx)
    });
    assert_eq!(rows(&nimbra, cx), ["t3"]);
    let job = last_job(&nimbra, cx);
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.undo_window.is_some()));
    nimbra.update(cx, |nimbra, cx| {
        nimbra.queue_press(queue::Press::Cancel(job), cx)
    });
    cx.run_until_parked();
    assert!(
        nimbra.read_with(cx, |nimbra, _| nimbra.undo_window.is_none()),
        "its Undo pill goes with it"
    );
    assert_eq!(rows(&nimbra, cx), ["t1", "t2*", "t3"]);
    assert!(asked_of(&fake, "t1").is_empty() && asked_of(&fake, "t2").is_empty());
    assert_eq!(fake.labels_of("t1"), ["INBOX"]);
    assert_eq!(queue_pill(&nimbra, cx), None);
    assert_eq!(notice(&nimbra, cx), None, "a cancel is not said");
    // What comes after it is not held up by it.
    pick(&nimbra, cx, &["t1", "t2"]);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.remove_selected(mail::Change::Archive, cx)
    });
    cx.run_until_parked();
    assert_eq!(asked_of(&fake, "t1"), ["Archive"]);
    assert_eq!(rows(&nimbra, cx), ["t3"]);
}

#[test]
fn a_thread_cancelled_alone_stays_and_the_rest_of_its_action_goes_with_the_undo_pill() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    pick(&nimbra, cx, &["t1", "t2", "t3"]);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.remove_selected(mail::Change::Archive, cx)
    });
    let job = last_job(&nimbra, cx);
    // The Undo pill this command offered follows the action.
    let toast_job = nimbra.update(cx, |nimbra, cx| {
        nimbra
            .undo_window
            .as_ref()
            .and_then(|floating| floating.update(cx, |toast, _| toast.job))
    });
    assert_eq!(toast_job, Some(Some(job)));
    // Its threads, opened from its row, with t2's ✕.
    nimbra.update(cx, |nimbra, cx| {
        nimbra.queue_press(queue::Press::Open(job), cx);
        let detail = nimbra.queue_rows().detail.expect("its threads");
        assert!(
            detail
                .items
                .iter()
                .all(|item| item.state == queue::ItemState::Waiting)
        );
        nimbra.queue_press(
            queue::Press::CancelThread(job, (nimbra.account_id.clone(), "t2".into())),
            cx,
        )
    });
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["t2*"], "only t2 is back");
    assert!(asked_of(&fake, "t2").is_empty());
    assert_eq!(asked_of(&fake, "t1"), ["Archive"]);
    assert_eq!(asked_of(&fake, "t3"), ["Archive"]);
    let states = nimbra.read_with(cx, |nimbra, _| {
        let detail = nimbra.queue_rows().detail.expect("still open");
        detail
            .items
            .into_iter()
            .map(|item| (item.key.1, item.state))
            .collect::<Vec<_>>()
    });
    assert_eq!(
        states,
        [
            ("t2".to_string(), queue::ItemState::Cancelled),
            ("t1".to_string(), queue::ItemState::Sent),
            ("t3".to_string(), queue::ItemState::Sent),
        ]
    );
}

#[test]
fn a_cancelled_move_puts_its_threads_back_in_the_inbox_without_its_label() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    pick(&nimbra, cx, &["t1", "t2"]);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.move_selected(labels::MoveTarget::Label("Label_9".into()), cx)
    });
    let job = last_job(&nimbra, cx);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.queue_press(queue::Press::Cancel(job), cx)
    });
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["t1", "t2*", "t3"]);
    assert_eq!(fake.labels_of("t1"), ["INBOX"], "its label is off again");
    assert_eq!(fake.labels_of("t2"), ["INBOX", "UNREAD"]);
    let local = nimbra.read_with(cx, |nimbra, _| {
        nimbra
            .mails
            .iter()
            .any(|m| m.labels.iter().any(|l| l == "Label_9"))
    });
    assert!(!local, "nor on the rows");
}

#[test]
fn threads_the_server_refused_are_put_back_said_once_and_go_again_with_retry() {
    let fake = inbox();
    *fake.refused_threads.lock().unwrap() = vec!["t1".into(), "t2".into()];
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    pick(&nimbra, cx, &["t1", "t2", "t3"]);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.remove_selected(mail::Change::Trash, cx)
    });
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["t1", "t2*"], "back where they were");
    assert_eq!(
        queue_pill(&nimbra, cx),
        Some(queue::Pill::Failed {
            threads: 2,
            moves: true
        })
    );
    assert!(notice(&nimbra, cx).is_some(), "said, once for the action");
    fake.refused_threads.lock().unwrap().clear();
    let job = last_job(&nimbra, cx);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.queue_press(queue::Press::Retry(job), cx)
    });
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), Vec::<String>::new());
    assert_eq!(asked_of(&fake, "t1"), ["Trash"]);
    assert!(fake.labels_of("t2").contains(&"TRASH".to_string()));
    assert_eq!(queue_pill(&nimbra, cx), None);
}

#[test]
fn retry_sends_again_threads_no_longer_in_the_list_shown() {
    let fake = inbox();
    *fake.refused_threads.lock().unwrap() = vec!["t1".into(), "t2".into()];
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    pick(&nimbra, cx, &["t1", "t2", "t3"]);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.remove_selected(mail::Change::Trash, cx)
    });
    cx.run_until_parked();
    fake.refused_threads.lock().unwrap().clear();
    // Another list is shown by now: t1 isn't in it.
    nimbra.update(cx, |nimbra, _| {
        let row = nimbra.row_of("t1", &nimbra.account_id.clone()).unwrap();
        nimbra.mails.remove(row);
        nimbra.done.remove(row);
    });
    let job = last_job(&nimbra, cx);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.queue_press(queue::Press::Retry(job), cx)
    });
    cx.run_until_parked();
    assert_eq!(asked_of(&fake, "t1"), ["Trash"], "sent by its id");
    assert!(fake.labels_of("t1").contains(&"TRASH".to_string()));
    assert!(fake.labels_of("t2").contains(&"TRASH".to_string()));
    assert_eq!(queue_pill(&nimbra, cx), None);
}

#[test]
fn offline_cancel_takes_a_kind_of_change_out_of_the_queue_and_puts_it_back() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    open_the_top(cx);
    fake.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    pick(&nimbra, cx, &["t1", "t2"]);
    nimbra.update(cx, |nimbra, cx| nimbra.toggle_star(cx));
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["t1+", "t2*+", "t3"]);
    assert!(matches!(
        queue_pill(&nimbra, cx),
        Some(queue::Pill::Offline(_))
    ));
    let waiting = nimbra.read_with(cx, |nimbra, _| nimbra.queue_rows().now);
    assert_eq!(
        waiting.len(),
        1,
        "one row for the kind waiting: {waiting:?}"
    );
    assert_eq!(waiting[0].count, "0 of 2");
    let press = waiting[0].press.clone().expect("it can be cancelled");
    nimbra.update(cx, |nimbra, cx| nimbra.queue_press(press, cx));
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), ["t1", "t2*", "t3"]);
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.outbox.changes.is_empty()));
    fake.offline
        .store(false, std::sync::atomic::Ordering::SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY);
    assert!(asked_of(&fake, "t1").is_empty(), "nothing goes out");
}

/// The row Actions lists for what waits in `account`'s offline queue, if any.
fn waiting_row_of(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
    account: &str,
) -> Option<queue::Row> {
    nimbra.read_with(cx, |nimbra, _| {
        nimbra.queue_rows().now.into_iter().find(|row| {
            matches!(&row.press, Some(queue::Press::CancelWaiting(whose, _)) if whose == account)
        })
    })
}

/// `waiting_row_of` once it says `count`, or is gone (`None`). Another account's queue is
/// written and read back on its store's own thread, a change at a time, which
/// `run_until_parked` does not wait for: a slow machine answers after it returns.
fn waiting_row_once(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
    account: &str,
    count: Option<&str>,
) -> Option<queue::Row> {
    for _ in 0..500 {
        cx.run_until_parked();
        let row = waiting_row_of(nimbra, cx, account);
        if row.as_ref().map(|row| row.count.as_ref()) == count {
            return row;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    waiting_row_of(nimbra, cx, account)
}

#[test]
fn a_slow_offline_queue_does_not_hold_up_other_inboxes() {
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
        server_with("me@club.example", "c1"),
    ];
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &servers);
    cx.run_until_parked();
    // The change can go to the server, but its writer cannot acknowledge it yet.
    let (held, release) = crate::store::Store::temp_held();
    let mut outbox = Outbox::default();
    outbox
        .changes
        .push(("h1".into(), mail::Change::Archive.into()));
    held.save("outbox", &outbox).unwrap();
    nimbra.update(cx, |n, _| {
        n.other_stores.insert(ids[1].clone(), held.clone());
        n.away_waiting.insert(ids[1].clone());
        n.notify_feeds.remove(&ids[1]);
        n.notify_feeds.remove(&ids[2]);
    });
    wait(cx, Duration::from_secs(3));
    assert_eq!(asked_of(&servers[1], "h1"), ["Archive"]);
    assert!(nimbra.read_with(cx, |n, _| !n.notify_feeds.contains_key(&ids[1])));
    assert!(
        nimbra.read_with(cx, |n, _| n.notify_feeds.contains_key(&ids[2])),
        "the other inbox must be checked before the writer is released"
    );
    servers[2].add(Fake::thread("c2", &["INBOX", "UNREAD"], 2000));
    {
        let mut changes = servers[2].changes.lock().unwrap();
        changes.latest = "2".into();
        changes.new_unread_inbox.push("c2".into());
    }
    wait(cx, crate::outbox::RETRY_EVERY);
    assert_eq!(
        nimbra.read_with(cx, |n, _| n.notify_feeds.get(&ids[2]).cloned()),
        Some("2".into())
    );
    assert_eq!(
        nimbra.read_with(cx, |n, _| n.account_unread.get(&ids[2]).copied()),
        Some(1)
    );
    release.send(()).unwrap();
    assert!(crate::store::flush_store(
        &held,
        std::time::Instant::now() + Duration::from_secs(5)
    ));
    cx.run_until_parked();
    assert_eq!(asked_of(&servers[1], "h1"), ["Archive"]);
    assert!(nimbra.read_with(cx, |n, _| n.notify_feeds.contains_key(&ids[1])));
}

#[test]
fn replacing_a_connection_during_catch_up_skips_its_old_feed() {
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    ];
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &servers);
    cx.run_until_parked();
    let (held, release) = crate::store::Store::temp_held();
    nimbra.update(cx, |n, _| {
        n.other_stores.insert(ids[1].clone(), held.clone());
        n.away_waiting.insert(ids[1].clone());
        n.notify_feeds.remove(&ids[1]);
    });
    wait(cx, Duration::from_secs(3));
    let replacement = server_with("me@home.example", "h2");
    *replacement.latest.lock().unwrap() = "new".into();
    nimbra.update(cx, |n, _| {
        n.others.insert(ids[1].clone(), replacement);
    });
    release.send(()).unwrap();
    assert!(crate::store::flush_store(
        &held,
        std::time::Instant::now() + Duration::from_secs(5)
    ));
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| !n.notify_feeds.contains_key(&ids[1])));
    wait(cx, crate::outbox::RETRY_EVERY);
    assert_eq!(
        nimbra.read_with(cx, |n, _| n.notify_feeds.get(&ids[1]).cloned()),
        Some("new".into())
    );
}

#[test]
fn replacing_a_connection_during_catch_up_does_not_send_its_changes_again() {
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    ];
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &servers);
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| {
        let change = ("h1".to_string(), mail::Change::Archive.into());
        assert!(n.queue_away(&ids[1], vec![change], cx));
    });
    cx.run_until_parked();
    let store = nimbra.read_with(cx, |n, _| n.other_stores.get(&ids[1]).cloned());
    let store = store.expect("its store");
    // Signed in again (or connected anew) once the server took the change, before the
    // catch-up's answer is in.
    let replacement = server_with("me@home.example", "h1");
    // The watcher's next look is due, and its work is run one task at a time.
    let scheduler = cx
        .executor()
        .dispatcher()
        .as_test()
        .expect("tests")
        .scheduler()
        .clone();
    scheduler.clock().advance(Duration::from_secs(3));
    let mut steps = 0;
    while asked_of(&servers[1], "h1").is_empty() {
        assert!(scheduler.tick(), "the catch-up never ran");
        steps += 1;
        assert!(steps < 10_000);
    }
    assert!(nimbra.read_with(cx, |n, _| n.catching_up.contains(&ids[1])));
    nimbra.update(cx, |n, _| {
        n.others.insert(ids[1].clone(), replacement.clone());
    });
    cx.run_until_parked();
    assert!(crate::store::flush_store(
        &store,
        std::time::Instant::now() + Duration::from_secs(5)
    ));
    // Taken out of its queue all the same: not made again with the new connection.
    let left = store.load::<Outbox>("outbox").unwrap_or_default().changes;
    assert!(left.is_empty(), "still queued: {left:?}");
    wait(cx, crate::outbox::RETRY_EVERY);
    wait(cx, crate::outbox::RETRY_EVERY);
    assert_eq!(asked_of(&servers[1], "h1"), ["Archive"]);
    assert!(asked_of(&replacement, "h1").is_empty());
    assert!(nimbra.read_with(cx, |n, _| !n.away_waiting.contains(&ids[1])));
}

#[test]
fn a_snooze_woken_as_its_connection_is_replaced_leaves_snoozed() {
    use nimbra_core::snooze::{LIST, Snooze};
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    ];
    let away = Fake::thread("h9", &[], 1_000);
    servers[1].add(away.clone());
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &servers);
    cx.run_until_parked();
    let store = nimbra.read_with(cx, |n, _| n.other_stores.get(&ids[1]).cloned());
    let store = store.expect("its store");
    let due = chrono::Utc::now().timestamp_millis() - 1_000;
    store
        .save(
            LIST,
            &vec![Snooze::new(
                &nimbra_core::listing::Row::from_summary(away),
                due,
                false,
            )],
        )
        .expect("snoozed");
    nimbra.update(cx, |n, cx| n.reread_snoozed_of(ids[1].clone(), cx));
    cx.run_until_parked();
    let snoozed = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| n.snoozed_away.get(&ids[1]).map(|(_, l)| l.len()))
    };
    assert_eq!(snoozed(&nimbra, cx), Some(1));
    // Woken on its server, then connected anew before the check's answer is taken in.
    let scheduler = cx
        .executor()
        .dispatcher()
        .as_test()
        .expect("tests")
        .scheduler()
        .clone();
    scheduler.clock().advance(Duration::from_secs(3));
    let mut steps = 0;
    while asked_of(&servers[1], "h9").is_empty() {
        assert!(scheduler.tick(), "the snooze never woke");
        steps += 1;
        assert!(steps < 10_000);
    }
    let replacement = server_with("me@home.example", "h1");
    nimbra.update(cx, |n, _| {
        n.others.insert(ids[1].clone(), replacement);
    });
    cx.run_until_parked();
    assert_eq!(snoozed(&nimbra, cx), Some(0), "still listed as snoozed");
}

#[test]
fn another_accounts_send_later_list_is_read_as_its_store_opens() {
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    ];
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_after(&mut app, &servers, |ids| {
        let store = crate::store::Store::open(&ids[1]).expect("its store");
        let item = Scheduled {
            draft_id: "d1".into(),
            at_ms: chrono::Utc::now().timestamp_millis() + 86_400_000,
            subject: "Later".into(),
            account: None,
        };
        scheduled::add(&store, item).expect("scheduled");
    });
    cx.run_until_parked();
    // Before the other accounts are first checked.
    let listed = nimbra.read_with(cx, |n, _| {
        n.scheduled_away
            .get(&ids[1])
            .map(|list| list.iter().map(|s| s.draft_id.clone()).collect::<Vec<_>>())
    });
    assert_eq!(listed, Some(vec!["d1".to_string()]));
}

#[test]
fn another_accounts_offline_changes_show_in_actions_and_cancel_there() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    home.add(Fake::thread("h2", &["INBOX"], 900));
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_after(&mut app, &[work, home.clone()], |ids| {
        left_on_all_inboxes(&ids[0])
    });
    cx.run_until_parked();
    home.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    pick(&nimbra, cx, &["h1", "h2"]);
    nimbra.update(cx, |nimbra, cx| nimbra.toggle_star(cx));
    cx.run_until_parked();
    let row = waiting_row_once(&nimbra, cx, &ids[1], Some("0 of 2")).expect("listed in Actions");
    assert_eq!(row.count, "0 of 2");
    assert!(
        row.line == queue::Line::Note("me@home.example".into()),
        "says whose: {:?}",
        row.line
    );
    assert!(
        matches!(queue_pill(&nimbra, cx), Some(queue::Pill::Offline(label)) if label.contains('2')),
        "the Offline pill counts them"
    );
    let press = row.press.expect("it can be cancelled");
    nimbra.update(cx, |nimbra, cx| nimbra.queue_press(press, cx));
    assert!(waiting_row_once(&nimbra, cx, &ids[1], None).is_none());
    let starred = nimbra.read_with(cx, |nimbra, _| {
        nimbra.mails.iter().filter(|mail| mail.starred).count()
    });
    assert_eq!(starred, 0, "put back");
    assert!(!matches!(
        queue_pill(&nimbra, cx),
        Some(queue::Pill::Offline(_))
    ));
    home.offline
        .store(false, std::sync::atomic::Ordering::SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY * 2);
    assert!(asked_of(&home, "h1").is_empty(), "nothing goes out");
    assert!(asked_of(&home, "h2").is_empty());
}

#[test]
fn an_account_left_offline_keeps_its_changes_listed_until_they_go_out() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[work.clone(), home]);
    work.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    pick(&nimbra, cx, &["w1"]);
    nimbra.update(cx, |nimbra, cx| nimbra.toggle_star(cx));
    cx.run_until_parked();
    nimbra.update(cx, |nimbra, cx| {
        nimbra.go_to_row(SidebarRow::Account(ids[1].clone()), cx)
    });
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx).0, ids[1]);
    let row =
        waiting_row_once(&nimbra, cx, &ids[0], Some("0 of 1")).expect("still listed, from Home");
    assert_eq!(row.count, "0 of 1");
    work.offline
        .store(false, std::sync::atomic::Ordering::SeqCst);
    wait(cx, crate::outbox::RETRY_EVERY * 2);
    assert_eq!(asked_of(&work, "w1"), ["Star"]);
    assert!(
        waiting_row_once(&nimbra, cx, &ids[0], None).is_none(),
        "gone once it went out"
    );
}

/// The window's next frames: each is drawn, and what it asked for with it.
fn frames(cx: &mut gpui::VisualTestContext, n: usize) {
    for _ in 0..n {
        std::thread::sleep(Duration::from_millis(4));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

#[test]
fn a_row_held_at_the_sidebars_edge_scrolls_it() {
    use gpui::{Modifiers, MouseButton, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    // Too short for its rows: the sidebar scrolls.
    cx.simulate_resize(gpui::size(px(1200.), px(420.)));
    cx.run_until_parked();
    let scroll = nimbra.read_with(cx, |nimbra, _| nimbra.sidebar_scroll.clone());
    let view = scroll.bounds();
    assert!(scroll.max_offset().y > px(0.), "more rows than fit");
    // The first row that can be picked up.
    let none = Modifiers::none();
    let x = view.center().x;
    let mut y = view.top() + px(50.);
    loop {
        assert!(y < view.bottom(), "a row to drag");
        cx.simulate_mouse_down(point(x, y), MouseButton::Left, none);
        cx.simulate_mouse_move(point(x, y + px(6.)), MouseButton::Left, none);
        if cx.update(|_, cx| cx.has_active_drag()) {
            break;
        }
        cx.simulate_mouse_up(point(x, y), MouseButton::Left, none);
        y += px(10.);
    }
    // In the middle it stays where it is.
    cx.simulate_mouse_move(view.center(), MouseButton::Left, none);
    frames(cx, 4);
    assert_eq!(scroll.offset().y, px(0.));
    // Held still at the bottom it goes on scrolling, to the end and no further.
    let bottom = point(x, view.bottom() - px(2.));
    cx.simulate_mouse_move(bottom, MouseButton::Left, none);
    frames(cx, 4);
    let some = scroll.offset().y;
    assert!(some < px(0.), "it scrolls down");
    frames(cx, 4);
    assert!(scroll.offset().y < some, "and on, with the pointer still");
    for _ in 0..200 {
        frames(cx, 1);
    }
    assert_eq!(scroll.offset().y, -scroll.max_offset().y);
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.sidebar_edge.is_none()));
    // And back up, until it is let go.
    cx.simulate_mouse_move(point(x, view.top() + px(2.)), MouseButton::Left, none);
    frames(cx, 4);
    let up = scroll.offset().y;
    assert!(up > -scroll.max_offset().y, "it scrolls up");
    cx.simulate_mouse_up(point(x, view.top() + px(2.)), MouseButton::Left, none);
    frames(cx, 1);
    let let_go = scroll.offset().y;
    frames(cx, 4);
    assert_eq!(scroll.offset().y, let_go, "let go, it stops");
}

#[test]
fn a_folder_can_be_dropped_past_the_sidebars_bottom() {
    use gpui::{Modifiers, MouseButton, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, &[Fake::new("me@example.com")]);
    cx.run_until_parked();
    cx.simulate_resize(gpui::size(px(1200.), px(420.)));
    // Folders as a tree: some are inside others.
    nimbra.update(cx, |nimbra, cx| {
        nimbra.labels = (0..31)
            .map(|n| match n % 5 {
                4 => mail::Label::new(format!("L{n}"), format!("Folder {:02}/Inside", n - 1)),
                _ => mail::Label::new(format!("L{n}"), format!("Folder {n:02}")),
            })
            .collect();
        cx.notify();
    });
    cx.run_until_parked();
    let scroll = nimbra.read_with(cx, |nimbra, _| nimbra.sidebar_scroll.clone());
    let (view, none) = (scroll.bounds(), Modifiers::none());
    // The folders in view, with many more below.
    scroll.set_offset(point(px(0.), px(-500.)));
    nimbra.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    let (x, end) = (view.center().x, scroll.max_offset().y);
    assert!(end > px(700.), "folders out of view: {end:?}");
    cx.simulate_mouse_down(view.center(), MouseButton::Left, none);
    cx.simulate_mouse_move(
        view.center() + point(px(0.), px(6.)),
        MouseButton::Left,
        none,
    );
    assert!(cx.update(|_, cx| cx.has_active_drag()), "a folder drags");
    // Held at the bottom until the last folder is in view, and let go on its lower edge.
    let last = point(x, view.bottom() - px(12.));
    cx.simulate_mouse_move(last, MouseButton::Left, none);
    for _ in 0..600 {
        if scroll.offset().y == -end {
            break;
        }
        frames(cx, 1);
    }
    assert_eq!(scroll.offset().y, -end);
    cx.simulate_mouse_up(last, MouseButton::Left, none);
    cx.run_until_parked();
    let order = nimbra.read_with(cx, |nimbra, _| {
        let order = nimbra.settings.sidebar_order.values().next().cloned();
        order.expect("the folders in a new order")
    });
    assert_eq!(order.len(), 31);
    assert_eq!(order[29], "L30", "the dragged one is after it: {order:?}");
}

/// The app on an account with the folders `names`, and where each one's row is.
fn with_folders<'a>(
    app: &'a mut gpui::TestAppContext,
    fake: &Arc<Fake>,
    names: &[&str],
) -> (
    OneApp,
    Entity<Nimbra>,
    Vec<gpui::Point<gpui::Pixels>>,
    &'a mut gpui::VisualTestContext,
) {
    use gpui::{Modifiers, point, px};
    for name in names {
        mail::Client::create_label(&**fake, name).expect("a folder");
    }
    let (one, _, nimbra, cx) = launched_with(app, std::slice::from_ref(fake));
    cx.simulate_resize(gpui::size(px(1200.), px(1300.)));
    let listed = mail::Client::labels(&**fake).expect("the folders");
    nimbra.update(cx, |nimbra, cx| {
        nimbra.labels = listed;
        cx.notify();
    });
    cx.run_until_parked();
    // Up from the end of the sidebar: the folders come last.
    let view = nimbra.read_with(cx, |nimbra, _| nimbra.sidebar_scroll.bounds());
    let mut rows: HashMap<String, Vec<f32>> = HashMap::new();
    // On a row's icon, clear of the arrow that folds it.
    let x = view.left() + px(30.);
    let mut y = view.bottom() - px(2.);
    while rows.len() < names.len() || rows.values().any(|ys| ys.len() < 13) {
        assert!(y > view.top(), "every folder has a row: {rows:?}");
        cx.simulate_click(point(x, y), Modifiers::none());
        nimbra.update(cx, |nimbra, _| {
            if let View::Label(index) = nimbra.mailbox {
                let name = nimbra.labels[index].name.clone();
                rows.entry(name).or_default().push(y.into());
            }
            nimbra.mailbox = View::Inbox;
        });
        y -= px(2.);
    }
    let middle = |ys: &Vec<f32>| ys.iter().sum::<f32>() / ys.len() as f32;
    let at = names
        .iter()
        .map(|name| point(x, px(middle(&rows[*name]))))
        .collect();
    (one, nimbra, at, cx)
}

/// Drags what is at `from` to `to`, and lets it go there.
fn drag(
    cx: &mut gpui::VisualTestContext,
    from: gpui::Point<gpui::Pixels>,
    to: gpui::Point<gpui::Pixels>,
) {
    use gpui::{Modifiers, MouseButton, point, px};
    let (left, none) = (MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_down(from, left, none);
    cx.simulate_mouse_move(from + point(px(0.), px(6.)), left, none);
    cx.simulate_mouse_move(to, left, none);
    cx.simulate_mouse_move(to, left, none);
    cx.simulate_mouse_up(to, left, none);
    cx.run_until_parked();
}

/// `drag`, held over `to` before it is let go, as long as going inside a row takes. The
/// hold is dated back rather than waited for: waited for in frames, a slow machine drew
/// them further apart than a hold allows (`HOLD_GAP`), and it started over each time.
fn drag_held(
    cx: &mut gpui::VisualTestContext,
    nimbra: &gpui::Entity<Nimbra>,
    from: gpui::Point<gpui::Pixels>,
    to: gpui::Point<gpui::Pixels>,
) {
    use gpui::{Modifiers, MouseButton, point, px};
    let (left, none) = (MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_down(from, left, none);
    cx.simulate_mouse_move(from + point(px(0.), px(6.)), left, none);
    cx.simulate_mouse_move(to, left, none);
    cx.run_until_parked();
    let waited = nimbra.update(cx, |nimbra, _| {
        let Some((row, since, _)) = nimbra.nest_holding.get() else {
            return true;
        };
        // None on a clock started less than a hold ago: that hold is waited for instead.
        // Seen just now, so a frame drawn before the drop keeps the hold.
        let earlier = since.checked_sub(drag_labels::HOLD);
        let now = std::time::Instant::now();
        nimbra
            .nest_holding
            .set(Some((row, earlier.unwrap_or(since), now)));
        earlier.is_some()
    });
    if !waited {
        std::thread::sleep(drag_labels::HOLD);
    }
    cx.simulate_mouse_up(to, left, none);
    cx.run_until_parked();
}

/// The folders' names on the server, by name.
fn folder_names(fake: &Fake) -> Vec<String> {
    let labels = mail::Client::labels(fake).expect("the folders");
    let mut names: Vec<String> = labels.into_iter().map(|l| l.name).collect();
    names.sort();
    names
}

#[test]
fn a_folder_dropped_on_another_goes_inside_and_undo_takes_it_out() {
    let mut app = gpui::TestAppContext::single();
    let fake = Fake::new("me@example.com");
    let (_one, nimbra, at, cx) = with_folders(&mut app, &fake, &["Bank", "Clients", "Tech"]);
    drag_held(cx, &nimbra, at[0], at[2]);
    assert_eq!(folder_names(&fake), ["Clients", "Tech", "Tech/Bank"]);
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.can_undo()));
    nimbra.update(cx, |nimbra, cx| nimbra.undo(cx));
    cx.run_until_parked();
    assert_eq!(folder_names(&fake), ["Bank", "Clients", "Tech"]);
    assert!(!nimbra.read_with(cx, |nimbra, _| nimbra.can_undo()));
}

#[test]
fn a_folder_let_go_at_once_on_another_is_only_put_beside_it() {
    let mut app = gpui::TestAppContext::single();
    let fake = Fake::new("me@example.com");
    let (_one, nimbra, at, cx) = with_folders(&mut app, &fake, &["Bank", "Clients", "Tech"]);
    // On the middle of Tech, but not held there: a near miss renames nothing on the server.
    drag(cx, at[0], at[2]);
    assert_eq!(folder_names(&fake), ["Bank", "Clients", "Tech"]);
    assert!(!nimbra.read_with(cx, |nimbra, _| nimbra.can_undo()));
}

#[test]
fn a_folder_dropped_on_anothers_edge_is_put_beside_it() {
    use gpui::{point, px};
    let mut app = gpui::TestAppContext::single();
    let fake = Fake::new("me@example.com");
    let (_one, nimbra, at, cx) = with_folders(&mut app, &fake, &["Bank", "Clients", "Tech"]);
    let order = |cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |nimbra, _| {
            let views = nimbra.sidebar_now().section("labels").into_iter();
            let names = views.filter_map(|view| match view {
                View::Label(index) => Some(nimbra.labels[index].name.clone()),
                _ => None,
            });
            names.collect::<Vec<_>>()
        })
    };
    drag(cx, at[0], at[2] - point(px(0.), px(12.)));
    assert_eq!(order(cx), ["Clients", "Bank", "Tech"]);
    // Where the rows are now: Clients, Bank, Tech.
    drag(cx, at[0], at[2] + point(px(0.), px(12.)));
    assert_eq!(order(cx), ["Bank", "Tech", "Clients"]);
    drag(cx, at[2], at[0] - point(px(0.), px(12.)));
    assert_eq!(order(cx), ["Clients", "Bank", "Tech"]);
    // Only here: nothing is renamed, and there is nothing to undo.
    assert_eq!(folder_names(&fake), ["Bank", "Clients", "Tech"]);
    assert!(!nimbra.read_with(cx, |nimbra, _| nimbra.can_undo()));
}

#[test]
fn a_nested_folder_dropped_on_the_title_goes_back_to_the_top() {
    use gpui::{point, px};
    let mut app = gpui::TestAppContext::single();
    let fake = Fake::new("me@example.com");
    let (_one, _nimbra, at, cx) = with_folders(&mut app, &fake, &["Clients", "Clients/Acme"]);
    let title = at[0] - point(px(0.), px(30.));
    // One at the top has nowhere to go from there.
    drag(cx, at[0], title);
    assert_eq!(folder_names(&fake), ["Clients", "Clients/Acme"]);
    drag(cx, at[1], title);
    assert_eq!(folder_names(&fake), ["Acme", "Clients"]);
}

#[test]
fn a_folder_the_server_does_not_move_stays_where_it_was() {
    let mut app = gpui::TestAppContext::single();
    let fake = Fake::new("me@example.com");
    let (_one, nimbra, at, cx) = with_folders(&mut app, &fake, &["Bank", "Tech", "Tech/Bank"]);
    // Tech has a Bank already.
    drag_held(cx, &nimbra, at[0], at[1]);
    assert_eq!(folder_names(&fake), ["Bank", "Tech", "Tech/Bank"]);
    // Nor does a folder go inside one of its own.
    drag_held(cx, &nimbra, at[1], at[2]);
    assert_eq!(folder_names(&fake), ["Bank", "Tech", "Tech/Bank"]);
    // Offline, nothing changes here either.
    fake.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    drag_held(cx, &nimbra, at[2], at[0]);
    fake.offline
        .store(false, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(folder_names(&fake), ["Bank", "Tech", "Tech/Bank"]);
    nimbra.read_with(cx, |nimbra, _| {
        assert!(nimbra.labels.iter().any(|l| l.name == "Tech/Bank"));
        assert!(nimbra.undo_nested.is_none());
    });
}

/// A reply to t1 (one message, m1), opened beside the list and saved as a draft as it is
/// written, then sent: it waits out Undo. Gmail keeps the draft in its conversation, so
/// the fake lists it there too, by the id its save gave (`Composer::saved_messages`).
fn reply_waiting_to_go(
    fake: &Arc<Fake>,
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
) -> (String, String) {
    let account = nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "t1", cx), "t1 is listed");
        account
    });
    wait(cx, Duration::from_secs(1));
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    cx.simulate_input("Nah all good. Thanks.");
    wait(cx, Duration::from_secs(5));
    let draft = nimbra.read_with(cx, |n, _| {
        let composer = n.compose.as_ref().expect("the reply");
        composer
            .saved_messages
            .last()
            .cloned()
            .expect("saved as a draft")
    });
    fake.add_message("t1", &draft, &["DRAFT"], 2_000);
    cx.simulate_keystrokes("secondary-enter");
    cx.run_until_parked();
    assert!(
        nimbra.read_with(cx, |n, _| n.compose.is_none()),
        "on its way"
    );
    (account, draft)
}

/// The keys of t1's messages, as its conversation shows them (a reply on its way, which
/// has none, by its Message-ID).
fn shown_in_t1(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Vec<String> {
    nimbra.read_with(cx, |n, _| {
        let row = n.row_of("t1", &n.account_id).expect("t1 is listed");
        n.mails[row]
            .messages()
            .into_iter()
            .map(|m| {
                if m.header.key.is_empty() {
                    m.header.message_id
                } else {
                    m.header.key
                }
            })
            .collect()
    })
}

/// Whether a reply on its way shows among `shown` (`shown_in_t1`).
fn on_its_way(shown: &[String]) -> bool {
    shown.iter().any(|k| k.starts_with("on-its-way:"))
}

/// Takes `draft`'s message out of t1 on the server, as a provider that files the message
/// sent elsewhere than its draft was.
fn without_draft(fake: &Fake, draft: &str) {
    let in_t1 = format!(":{draft}");
    fake.messages
        .lock()
        .unwrap()
        .retain(|m| !m.id.ends_with(&in_t1));
}

#[test]
fn a_reply_s_own_draft_does_not_show_in_its_conversation_while_it_waits_to_go() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let (account, draft) = reply_waiting_to_go(&fake, &nimbra, cx);
    // Read again while Undo can still take it back (the change feed, a window opened).
    nimbra.update(cx, |n, cx| n.load_body("t1".into(), account, cx));
    cx.run_until_parked();
    let shown = shown_in_t1(&nimbra, cx);
    assert!(shown.contains(&"m1".to_string()), "{shown:?}");
    assert!(
        !shown.contains(&draft),
        "the saved draft is left out: {shown:?}"
    );
}

#[test]
fn a_reply_on_its_way_does_not_make_its_row_say_draft() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    reply_waiting_to_go(&fake, &nimbra, cx);
    let row_says = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.update(cx, |n, _| {
            let row = n.row_of("t1", &n.account_id).expect("t1 is listed");
            // As the server lists it while the saved draft is there.
            n.mails[row].row.message_labels = vec![vec!["INBOX".into()], vec!["DRAFT".into()]];
            n.latest_is_draft(&n.mails[row])
        })
    };
    assert!(!row_says(&nimbra, cx), "on its way");
    nimbra.update(cx, |nimbra, cx| nimbra.undo(cx));
    cx.run_until_parked();
    assert!(row_says(&nimbra, cx), "taken back: a draft again");
}

#[test]
fn a_reply_shows_in_its_conversation_from_send_and_goes_again_on_undo() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let (account, _) = reply_waiting_to_go(&fake, &nimbra, cx);
    let shown = shown_in_t1(&nimbra, cx);
    assert!(on_its_way(&shown), "shown from Send: {shown:?}");
    // Read again meanwhile, it stays.
    nimbra.update(cx, |n, cx| n.load_body("t1".into(), account, cx));
    cx.run_until_parked();
    let shown = shown_in_t1(&nimbra, cx);
    assert!(on_its_way(&shown), "{shown:?}");
    nimbra.update(cx, |nimbra, cx| nimbra.undo(cx));
    cx.run_until_parked();
    let shown = shown_in_t1(&nimbra, cx);
    assert_eq!(shown, ["m1"], "taken back");
}

#[test]
fn a_reply_s_conversation_shows_the_message_as_it_went_once_it_is_sent() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let (_, draft) = reply_waiting_to_go(&fake, &nimbra, cx);
    // Gmail sends the draft's message: it is in Sent from then on.
    fake.add_message("t1", &draft, &["SENT"], 2_000);
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    assert_eq!(sent(&fake).len(), 1);
    let shown = shown_in_t1(&nimbra, cx);
    assert!(shown.contains(&draft), "the sent message shows: {shown:?}");
    assert_eq!(
        shown.len(),
        2,
        "in place of the one shown from Send: {shown:?}"
    );
    assert!(!on_its_way(&shown), "{shown:?}");
    // Nor is it kept on this Mac: only this run shows it.
    nimbra.read_with(cx, |n, _| {
        let row = n.row_of("t1", &n.account_id).expect("t1 is listed");
        assert!(matches!(
            super::outgoing::kept_row(&n.mails[row].row),
            std::borrow::Cow::Borrowed(_)
        ));
    });
}

#[test]
fn a_reply_sent_gives_way_to_its_copy_from_the_address_it_went_from() {
    // Microsoft says nothing of the account's own copies: the one listed in the
    // conversation is known by its From.
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let (_, draft) = reply_waiting_to_go(&fake, &nimbra, cx);
    without_draft(&fake, &draft);
    fake.add_message("t1", "me", &["INBOX"], 2_000);
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    assert_eq!(sent(&fake).len(), 1);
    assert_eq!(shown_in_t1(&nimbra, cx), ["m1", "me"]);
}

#[test]
fn a_reply_whose_copy_is_never_listed_in_its_conversation_goes_after_a_while() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let (_, draft) = reply_waiting_to_go(&fake, &nimbra, cx);
    without_draft(&fake, &draft);
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    assert_eq!(sent(&fake).len(), 1);
    let shown = shown_in_t1(&nimbra, cx);
    assert!(
        on_its_way(&shown),
        "sent, until its copy is listed: {shown:?}"
    );
    // Shown, it is never kept on this Mac.
    nimbra.read_with(cx, |n, _| {
        let row = n.row_of("t1", &n.account_id).expect("t1 is listed");
        let kept = super::outgoing::kept_row(&n.mails[row].row);
        let kept: Vec<String> = kept.messages().into_iter().map(|m| m.header.key).collect();
        assert_eq!(kept, ["m1"]);
    });
    wait(cx, super::outgoing::ON_ITS_WAY_FOR);
    assert_eq!(shown_in_t1(&nimbra, cx), ["m1"]);
}

#[test]
fn a_reply_that_is_not_sent_goes_from_its_conversation() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    reply_waiting_to_go(&fake, &nimbra, cx);
    assert!(on_its_way(&shown_in_t1(&nimbra, cx)));
    // Its draft deleted elsewhere: the server refuses it, and it comes back to be sent again.
    fake.drafts.lock().unwrap().clear();
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    assert!(sent(&fake).is_empty());
    assert!(
        nimbra.read_with(cx, |n, _| n.compose.is_some()),
        "back to be sent again"
    );
    let shown = shown_in_t1(&nimbra, cx);
    assert!(
        shown.contains(&"m1".to_string()) && !on_its_way(&shown),
        "{shown:?}"
    );
}

#[test]
fn a_reply_left_waiting_offline_goes_from_its_conversation() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    reply_waiting_to_go(&fake, &nimbra, cx);
    fake.offline
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    assert!(sent(&fake).is_empty());
    assert_eq!(nimbra.read_with(cx, |n, _| n.queue.len()), 1, "it waits");
    // It goes out with the outbox, which says nothing of it to the conversation: it shows
    // once its own copy is read, as any other message.
    let shown = shown_in_t1(&nimbra, cx);
    assert!(
        shown.contains(&"m1".to_string()) && !on_its_way(&shown),
        "{shown:?}"
    );
}

#[test]
fn a_drafts_count_still_holding_a_sent_reply_s_draft_is_asked_again_and_cleared() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let (_, draft) = reply_waiting_to_go(&fake, &nimbra, cx);
    fake.add_message("t1", &draft, &["SENT"], 2_000);
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    assert_eq!(sent(&fake).len(), 1);
    // Gmail's count, asked for as the reply went, is a few seconds behind: it still has
    // the draft, and nothing else on the account changes to ask again.
    nimbra.update(cx, |n, _| {
        n.counts.insert("DRAFT".into(), (0, 1));
    });
    wait(cx, Duration::from_secs(7));
    let drafts = nimbra.read_with(cx, |n, _| n.counts.get("DRAFT").copied());
    assert_eq!(drafts, Some((0, 0)), "asked again once Gmail caught up");
}

/// Drafts listed whole and empty says so, and keeps saying it from the next launch: the
/// count kept for the account (a draft long gone, say) is replaced by the list's, as a
/// server's answer would replace it, not only on screen.
#[test]
fn an_empty_drafts_list_keeps_its_count_for_the_next_launch() {
    let fake = Fake::new("me@example.com");
    fake.add_message("t1", "m1", &["INBOX"], 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    nimbra.update(cx, |n, _| {
        n.counts.insert("DRAFT".into(), (0, 1));
    });
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Drafts, cx));
    cx.run_until_parked();
    let (shown, kept) = nimbra.read_with(cx, |n, _| {
        let kept = n
            .tallies_kept
            .get(&n.account_id)
            .and_then(|kept| kept.counts.get("DRAFT").copied());
        (n.counts.get("DRAFT").copied(), kept)
    });
    assert_eq!(shown, Some((0, 0)));
    assert_eq!(kept, Some((0, 0)), "kept for the next launch too");
}

#[test]
fn with_conversations_off_deleting_a_draft_in_drafts_deletes_it() {
    let fake = Fake::new("me@example.com");
    let now = chrono::Utc::now().timestamp_millis();
    // A reply being written in t1: its draft is a message of the conversation, listed in
    // Drafts on its own once conversations are off.
    fake.add_message("t1", "m1", &["INBOX"], now - 120_000);
    fake.add_message("t1", "d1", &["DRAFT"], now - 60_000);
    let reply = mail::Outgoing {
        to: "m1@example.com".into(),
        subject: "Re: Subject t1".into(),
        reply: Some(mail::ReplyTo {
            thread_id: "t1".into(),
            message_id: "<m1@example.com>".into(),
            references: Vec::new(),
        }),
        ..Default::default()
    };
    mail::Provider::save_draft(&*fake, None, &reply).expect("saved");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    nimbra.update(cx, |n, cx| n.set_conversations(false, cx));
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Drafts, cx));
    wait(cx, Duration::from_secs(1));
    let row = mail::message_row_id("t1", "d1");
    nimbra.update(cx, |n, cx| {
        n.selected = n.row_of(&row, &n.account_id.clone()).expect("listed");
        n.remove_selected(mail::Change::Trash, cx);
    });
    cx.run_until_parked();
    // Once Undo is over, the draft is deleted from the server, not left in Drafts.
    wait(cx, Duration::from_secs(10));
    assert!(
        fake.drafts.lock().unwrap().is_empty(),
        "the draft is deleted"
    );
}

#[test]
fn trashing_a_conversation_whose_draft_was_deleted_before_and_undoing_it_leaves_drafts_alone() {
    let fake = Fake::new("me@example.com");
    // t1's reply draft is in Trash already, so Drafts does not count it; t2's is not.
    let thread = |id: &str, messages: &[&[&str]], at| {
        let mut row = Fake::thread(id, &[], at);
        row.message_labels = messages
            .iter()
            .map(|m| m.iter().map(|l| l.to_string()).collect())
            .collect();
        row.labels = row.message_labels.concat();
        row.labels.dedup();
        row.message_count = messages.len();
        fake.add(row);
    };
    let now = chrono::Utc::now().timestamp_millis();
    thread("t1", &[&["INBOX"], &["DRAFT", "TRASH"]], now - 60_000);
    thread("t2", &[&["INBOX"], &["DRAFT"]], now - 120_000);
    thread("t3", &[&["INBOX"], &["DRAFT"]], now - 180_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let drafts = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| n.counts.get("DRAFT").copied())
    };
    let trash = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, thread: &str| {
        nimbra.update(cx, |n, cx| {
            n.selected = n.row_of(thread, &n.account_id.clone()).expect("listed");
            n.remove_selected(mail::Change::Trash, cx);
        });
        cx.run_until_parked();
    };
    let undo = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.update(cx, |n, cx| n.undo(cx));
        cx.run_until_parked();
    };
    nimbra.update(cx, |n, _| {
        n.counts.insert("DRAFT".into(), (0, 0));
    });
    // Nothing of Drafts goes with t1, and Undo brings nothing back.
    trash(&nimbra, cx, "t1");
    assert_eq!(drafts(&nimbra, cx), Some((0, 0)));
    undo(&nimbra, cx);
    assert_eq!(drafts(&nimbra, cx), Some((0, 0)), "no draft made up");
    // t3's row was kept before each message's labels were: only the thread's, so its
    // draft deleted before looks like one in Drafts. Drafts is at zero already: Trash
    // takes nothing off, so Undo puts nothing back.
    nimbra.update(cx, |n, _| {
        let row = n.row_of("t3", &n.account_id.clone()).expect("listed");
        n.mails[row].row.message_labels.clear();
        n.mails[row].row.labels = ["INBOX", "DRAFT", "TRASH"].map(String::from).to_vec();
    });
    trash(&nimbra, cx, "t3");
    assert_eq!(drafts(&nimbra, cx), Some((0, 0)));
    undo(&nimbra, cx);
    assert_eq!(drafts(&nimbra, cx), Some((0, 0)), "no draft made up");
    // t2's draft goes with it, and comes back with Undo.
    nimbra.update(cx, |n, _| {
        n.counts.insert("DRAFT".into(), (0, 1));
    });
    trash(&nimbra, cx, "t2");
    assert_eq!(drafts(&nimbra, cx), Some((0, 0)));
    undo(&nimbra, cx);
    assert_eq!(drafts(&nimbra, cx), Some((0, 1)));
    // What an earlier Trash or Restore moved, never undone, is not put back by the Undo
    // of another change: archived and back, t2 leaves Drafts as it was.
    nimbra.update(cx, |n, _| {
        let row = n.row_of("t2", &n.account_id.clone()).expect("listed");
        let key = n.undo_key(row).expect("a key");
        n.drafted.insert(key, 1);
    });
    nimbra.update(cx, |n, cx| {
        n.selected = n.row_of("t2", &n.account_id.clone()).expect("listed");
        n.remove_selected(mail::Change::Archive, cx);
    });
    cx.run_until_parked();
    undo(&nimbra, cx);
    assert_eq!(drafts(&nimbra, cx), Some((0, 1)), "an Archive's Undo");
}

#[test]
fn a_sidebar_drag_that_ends_unheard_lets_its_rows_back_into_their_places() {
    use gpui::{Modifiers, MouseButton, point};
    let mut app = gpui::TestAppContext::single();
    let (_one, _nimbra, cx) = open(&mut app);
    cx.run_until_parked();
    // A row of the sidebar picked up and dragged down past others, so they slide.
    let none = Modifiers::none();
    let x = px(90.);
    let mut y = px(120.);
    loop {
        assert!(y < px(700.), "a row to drag");
        cx.simulate_mouse_down(point(x, y), MouseButton::Left, none);
        cx.simulate_mouse_move(point(x, y + px(6.)), MouseButton::Left, none);
        if cx.update(|_, cx| cx.has_active_drag()) {
            break;
        }
        cx.simulate_mouse_up(point(x, y), MouseButton::Left, none);
        y += px(10.);
    }
    for step in 1..=6 {
        cx.simulate_mouse_move(point(x, y + px(15. * step as f32)), MouseButton::Left, none);
        frames(cx, 1);
    }
    assert!(
        !crate::glide::live_lists().is_empty(),
        "its rows slide aside"
    );
    // The drag ends where this window never hears the button come up (on Wayland, over a
    // pop-up of the app's under the pointer).
    cx.update(|window, cx| {
        cx.stop_active_drag(window);
    });
    frames(cx, 4);
    assert_eq!(
        crate::glide::live_lists(),
        Vec::<&str>::new(),
        "no list goes on sliding its rows over their new order"
    );
}

#[test]
fn another_conversation_opens_at_its_top_not_where_the_last_was_scrolled() {
    // Two conversations of many messages each, both taller than the reader.
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    for (thread, newest) in [("long", now - 10_000), ("next", now - 600_000)] {
        for k in 0..40 {
            let message = format!("{thread}{k}");
            fake.add_message(thread, &message, &["INBOX"], newest - 1_000 * (40 - k));
        }
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    open_the_top(cx);
    let offset = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |nimbra, _| f32::from(nimbra.reader_scroll.offset().y))
    };
    // A short window, so each is taller than the reader.
    cx.simulate_resize(gpui::size(px(1280.), px(360.)));
    cx.run_until_parked();
    // Scrolled part-way down the first.
    nimbra.update(cx, |nimbra, cx| {
        nimbra
            .reader_scroll
            .set_offset(gpui::point(px(0.), px(-100.)));
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(
        offset(&nimbra, cx),
        -100.,
        "the first stays where it was scrolled"
    );

    // The next one, as Done opens it after the last: at its top.
    nimbra.update(cx, |nimbra, cx| {
        nimbra.selected = 1;
        nimbra.open_selected(cx);
    });
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.mails[1].loaded));
    assert_eq!(offset(&nimbra, cx), 0., "opens at its top");
}

/// Trash as `pending` shows it before Trash is listed again.
fn trash_from_pending(nimbra: &mut Nimbra) -> Vec<Mail> {
    let shown = nimbra.account_id.clone();
    let mut trash = Vec::new();
    nimbra.pending.apply(
        View::Trash,
        &shown,
        &mut trash,
        false,
        |_| false,
        |m| m.account.clone().unwrap_or_else(|| shown.clone()),
        |_| true,
    );
    trash
}

/// Trashes `ids`, loaded with some HTML, from the inbox of an account whose store is open.
fn trash_loaded<'a>(
    app: &'a mut gpui::TestAppContext,
    fake: Arc<Fake>,
    ids: &[&str],
) -> (OneApp, Entity<Nimbra>, &'a mut gpui::VisualTestContext) {
    let (one, _ids, nimbra, cx) = launched_with(app, std::slice::from_ref(&fake));
    nimbra.update(cx, |nimbra, _| {
        for m in &mut nimbra.mails {
            m.row.html = Some("<p>a long email</p>".into());
            m.row.loaded = true;
        }
    });
    pick(&nimbra, cx, ids);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.remove_picked(mail::Change::Trash, cx)
    });
    (one, nimbra, cx)
}

#[test]
fn a_trashed_thread_the_store_has_shows_in_trash_without_its_text() {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX"], now - 60_000));
    fake.add(Fake::thread("t2", &["INBOX"], now - 120_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = trash_loaded(&mut app, fake, &["t1", "t2"]);
    nimbra.update(cx, |nimbra, _| {
        assert!(
            nimbra.db_of(&nimbra.account_id).is_some(),
            "the store is open"
        );
        // The rows on screen, kept for Undo, still have theirs.
        assert!(nimbra.mails.iter().all(|m| m.html.is_some()));
        let trash = trash_from_pending(nimbra);
        let ids: Vec<_> = trash.iter().filter_map(|m| m.id.as_deref()).collect();
        assert_eq!(ids, ["t1", "t2"]);
        assert!(trash.iter().all(|m| m.html.is_none() && !m.loaded));
    });
    // Opened there, it is read again.
    nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(View::Trash, cx));
    cx.run_until_parked();
    open_the_top(cx);
    nimbra.read_with(cx, |nimbra, _| {
        let mail = &nimbra.mails[nimbra.selected];
        assert_eq!(mail.id.as_deref(), Some("t1"));
        assert!(mail.loaded, "its text is read again");
    });
}

#[gpui::test]
fn a_trashed_thread_the_store_does_not_have_keeps_its_text_for_trash(
    app: &mut gpui::TestAppContext,
) {
    let fake = Fake::new("me@example.com");
    // Older than the window the store keeps: opened offline, nothing could read it again.
    fake.add(Fake::thread("t1", &["INBOX"], 1_000));
    fake.add(Fake::thread("t2", &["INBOX"], 2_000));
    let (_one, nimbra, cx) = signed_in(app, fake);
    nimbra.update(cx, |nimbra, _| {
        for m in &mut nimbra.mails {
            m.row.html = Some("<p>a long email</p>".into());
            m.row.loaded = true;
        }
    });
    pick(&nimbra, cx, &["t1", "t2"]);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.remove_picked(mail::Change::Trash, cx)
    });
    nimbra.update(cx, |nimbra, _| {
        let trash = trash_from_pending(nimbra);
        assert_eq!(trash.len(), 2);
        assert!(trash.iter().all(|m| m.html.is_some() && m.loaded));
    });
}

#[test]
fn a_thread_made_up_for_a_new_draft_keeps_its_text_for_trash() {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX"], now - 60_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    nimbra.update(cx, |nimbra, _| {
        assert!(
            nimbra.db_of(&nimbra.account_id).is_some(),
            "the store is open"
        );
        // Its messages are only in memory.
        let mut draft = nimbra.mails[0].clone();
        draft.id = Some("nimbra-draft-1".into());
        draft.row.html = Some("<p>a draft</p>".into());
        draft.row.loaded = true;
        let account = nimbra.account_id.clone();
        nimbra.reflect(&account, &draft, mail::Change::Trash);
        let trash = trash_from_pending(nimbra);
        assert_eq!(trash.len(), 1);
        assert!(trash[0].html.is_some() && trash[0].loaded);
    });
}

/// Opens the first thread, with the switch `on` and exactly the rows in `unread` unread.
fn space_setup(
    cx: &mut gpui::VisualTestContext,
    nimbra: &Entity<Nimbra>,
    on: bool,
    unread: &[usize],
) -> Vec<usize> {
    cx.simulate_keystrokes("j");
    nimbra.update(cx, |n, cx| {
        n.settings.space_next_unread = on;
        let rows = n.visible();
        let open = n.selected;
        for &row in &rows {
            n.mails[row].unread =
                row != open && unread.contains(&rows.iter().position(|r| *r == row).unwrap());
        }
        cx.notify();
        rows
    })
}

#[test]
fn space_at_the_bottom_opens_the_next_unread() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    // The reader has nothing to scroll in a test, so it is at its bottom.
    let rows = space_setup(cx, &nimbra, true, &[3]);
    let first = nimbra.read_with(cx, |n, _| n.selected);
    assert_eq!(first, rows[0]);
    cx.simulate_keystrokes("space");
    assert_eq!(
        nimbra.read_with(cx, |n, _| n.selected),
        rows[3],
        "skips read ones"
    );
}

#[test]
fn space_with_the_switch_off_opens_nothing() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    let rows = space_setup(cx, &nimbra, false, &[1]);
    cx.simulate_keystrokes("space");
    assert_eq!(nimbra.read_with(cx, |n, _| n.selected), rows[0]);
}

#[test]
fn space_with_no_unread_below_stays_and_does_not_wrap() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    // The only unread one is above the open one.
    let rows = space_setup(cx, &nimbra, true, &[]);
    nimbra.update(cx, |n, cx| {
        n.open(rows[2]);
        n.mails[rows[0]].unread = true;
        cx.notify();
    });
    cx.simulate_keystrokes("space");
    assert_eq!(nimbra.read_with(cx, |n, _| n.selected), rows[2]);
}

#[test]
fn space_with_several_picked_opens_nothing() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    let rows = space_setup(cx, &nimbra, true, &[2]);
    nimbra.update(cx, |n, cx| {
        n.picked.insert(rows[0]);
        n.picked.insert(rows[1]);
        cx.notify();
    });
    cx.simulate_keystrokes("space");
    assert_eq!(nimbra.read_with(cx, |n, _| n.selected), rows[0]);
}

#[test]
fn a_row_names_two_people_the_user_last_and_counts_the_rest() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    let person = |name: &str, address: &str| mail::Person {
        name: name.into(),
        address: address.into(),
    };
    let names = nimbra.update(cx, |nimbra, _| {
        let me = nimbra.own_addresses(&nimbra.account_id).remove(0);
        let mut m = crate::data::Mail::default();
        m.cast.senders = vec![
            person("Me", &me),
            person("Ana Lima", "ana@x.test"),
            person("Ben Ode", "ben@x.test"),
            person("Cy", "cy@x.test"),
        ];
        m.cast.recipients = vec![person("Me", &me.to_uppercase())];
        nimbra.mailbox = View::Inbox;
        let inbox = nimbra.row_names(&m);
        nimbra.mailbox = View::Sent;
        let sent = nimbra.row_names(&m);
        m.cast.recipients.insert(0, person("", "dee@x.test"));
        let shared = nimbra.row_names(&m);
        [inbox, sent, shared]
    });
    let shown =
        |(names, more): &(gpui::SharedString, Option<String>)| (names.to_string(), more.clone());
    assert_eq!(
        names.each_ref().map(shown),
        [
            ("Ana, Ben".into(), Some("+2".into())),
            ("Me".into(), None),
            ("dee, Me".into(), None),
        ]
    );
}

/// A mailbox just shown, nothing open, with the switch on and only the fourth and fifth
/// rows unread.
fn space_idle(cx: &mut gpui::VisualTestContext, nimbra: &Entity<Nimbra>) -> Vec<usize> {
    nimbra.update(cx, |n, cx| {
        n.settings.space_next_unread = true;
        let rows = n.visible();
        for (at, &row) in rows.iter().enumerate() {
            n.mails[row].unread = at == 3 || at == 4;
        }
        cx.notify();
        rows
    })
}

#[test]
fn space_with_nothing_open_opens_the_lit_first_unread() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    let rows = space_idle(cx, &nimbra);
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.space_start(), Some(rows[3]), "lit");
        assert!(n.reader_waits(), "not opened");
        assert!(n.mails[rows[3]].unread, "not marked read");
    });
    cx.simulate_keystrokes("space");
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.selected, rows[3]);
        assert!(!n.reader_waits(), "opened");
    });
}

#[test]
fn j_with_nothing_open_starts_at_the_lit_row() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    let rows = space_idle(cx, &nimbra);
    cx.simulate_keystrokes("j");
    assert_eq!(nimbra.read_with(cx, |n, _| n.selected), rows[3]);
}

#[test]
fn space_with_no_split_opens_the_lit_first_unread_in_the_lists_place() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    nimbra.update(cx, |n, _| {
        n.look.no_split = true;
        n.reset_list();
    });
    let rows = space_idle(cx, &nimbra);
    cx.simulate_keystrokes("space");
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.selected, rows[3]);
        assert!(!n.list_fills(), "the conversation is shown");
    });
}

#[test]
fn space_with_nothing_open_and_nothing_unread_does_nothing() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    let rows = space_idle(cx, &nimbra);
    nimbra.update(cx, |n, _| {
        for &row in &rows {
            n.mails[row].unread = false;
        }
    });
    cx.simulate_keystrokes("space");
    assert!(nimbra.read_with(cx, |n, _| n.reader_waits()));
}

#[test]
fn space_with_nothing_open_opens_the_top_row_when_it_is_the_unread_one() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    let rows = space_idle(cx, &nimbra);
    nimbra.update(cx, |n, _| {
        for (at, &row) in rows.iter().enumerate() {
            n.mails[row].unread = at == 0;
        }
    });
    cx.simulate_keystrokes("space");
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.selected, rows[0]);
        assert!(!n.reader_waits(), "opened");
    });
}

#[test]
fn a_docked_reply_shows_the_start_of_the_message_it_answers_not_the_threads_end() {
    // A thread of a few messages whose latest is long, taller than the reader.
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    for k in 0..6 {
        fake.add_message(
            "long",
            &format!("long{k}"),
            &["INBOX"],
            now - 1_000 * (6 - k),
        );
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    open_the_top(cx);
    cx.simulate_resize(gpui::size(px(1280.), px(800.)));
    cx.run_until_parked();
    nimbra.update(cx, |nimbra, cx| {
        let paragraphs = (0..60)
            .map(|k| format!("Line {k} of a message long enough to scroll."))
            .collect();
        nimbra.mails[nimbra.selected].body = crate::rich::from_text(paragraphs).into();
        cx.notify();
    });
    cx.run_until_parked();
    let scroll = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |nimbra, _| {
            (
                f32::from(nimbra.reader_scroll.offset().y),
                f32::from(nimbra.reader_scroll.max_offset().y),
            )
        })
    };
    assert_eq!(scroll(&nimbra, cx).0, 0., "opens at its top");

    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.compose_docked()), "docked");
    let (offset, max) = scroll(&nimbra, cx);
    assert!(offset < 0., "brought down to the latest message ({offset})");
    assert!(
        offset > -max + 100.,
        "its start in view, not the thread's end ({offset} of {max})"
    );
}

#[test]
fn a_docked_reply_to_a_single_message_leaves_it_where_it_was_read() {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    fake.add_message("one", "one0", &["INBOX"], now - 1_000);
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    open_the_top(cx);
    cx.simulate_resize(gpui::size(px(1280.), px(800.)));
    cx.run_until_parked();
    nimbra.update(cx, |nimbra, cx| {
        let paragraphs = (0..60)
            .map(|k| format!("Line {k} of a message long enough to scroll."))
            .collect();
        nimbra.mails[nimbra.selected].body = crate::rich::from_text(paragraphs).into();
        cx.notify();
    });
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.compose_docked()), "docked");
    nimbra.read_with(cx, |n, _| {
        assert!(
            f32::from(n.reader_scroll.max_offset().y) > 0.,
            "taller than the reader"
        );
        assert_eq!(
            f32::from(n.reader_scroll.offset().y),
            0.,
            "still at its start"
        );
        assert!(!n.reader_to_latest.get(), "nothing left to bring later");
    });
}

/// With the sidebar hidden the pointer is followed for the edge only while the window is
/// active: in the background nothing wakes the app for it until the window is active again.
#[test]
fn the_hidden_sidebar_follows_the_pointer_only_while_the_window_is_active() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    cx.update(|window, _| window.activate_window());
    nimbra.update(cx, |nimbra, cx| {
        nimbra.sidebar_open = false;
        cx.notify();
    });
    cx.run_until_parked();
    let watching = |cx: &mut gpui::VisualTestContext| nimbra.read_with(cx, |n, _| n.watching_edge);
    assert!(watching(cx));

    cx.deactivate_window();
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.run_until_parked();
    assert!(!watching(cx));

    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    assert!(watching(cx));
}

/// What the open composer is writing: (to, subject, text).
fn writing(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
) -> Option<(String, String, String)> {
    nimbra.read_with(cx, |n, cx| {
        let out = n.compose.as_ref()?.outgoing(cx);
        Some((out.to, out.subject, out.body))
    })
}

/// The subjects of the drafts the server keeps.
fn draft_subjects(fake: &Fake) -> Vec<String> {
    let mut subjects: Vec<String> = fake
        .drafts
        .lock()
        .unwrap()
        .values()
        .map(|d| d.subject.clone())
        .collect();
    subjects.sort();
    subjects
}

#[test]
fn a_new_message_takes_the_place_of_the_one_being_written_and_undo_brings_it_back() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    // ⌘N while writing it.
    cx.dispatch_action(Compose);
    cx.run_until_parked();
    assert_eq!(
        writing(&nimbra, cx),
        Some((String::new(), String::new(), String::new())),
        "a new, empty message"
    );
    wait(cx, Duration::from_secs(1));
    assert_eq!(
        draft_subjects(&fake),
        ["Lunch"],
        "the other saved to Drafts"
    );
    assert!(
        nimbra.read_with(cx, |n, _| n.undo_window.is_some()),
        "with Undo"
    );
    nimbra.update(cx, |n, cx| n.undo(cx));
    cx.run_until_parked();
    assert_eq!(
        writing(&nimbra, cx),
        Some(mira().remove(0)),
        "back as it was"
    );
    // The new one had nothing in it: it was dropped, not saved.
    wait(cx, Duration::from_secs(5));
    assert_eq!(draft_subjects(&fake), ["Lunch"]);
}

#[test]
fn an_empty_message_gives_way_to_a_new_one_without_a_draft_or_undo() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    cx.simulate_keystrokes("c");
    cx.run_until_parked();
    let first = nimbra.read_with(cx, |n, _| n.compose.as_ref().map(|c| c.serial));
    cx.dispatch_action(Compose);
    cx.run_until_parked();
    let second = nimbra.read_with(cx, |n, _| n.compose.as_ref().map(|c| c.serial));
    assert!(second.is_some() && second != first, "a new one opened");
    wait(cx, Duration::from_secs(5));
    assert!(fake.drafts.lock().unwrap().is_empty());
    assert!(nimbra.read_with(cx, |n, _| n.undo_window.is_none() && n.replaced.is_none()));
}

#[test]
fn an_answer_to_another_message_takes_the_place_of_the_open_reply() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let open = |thread: &'static str, nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.update(cx, |n, cx| {
            let account = n.account_id.clone();
            assert!(n.open_listed(&account, thread, cx), "{thread} is listed");
        });
        wait(cx, Duration::from_secs(1));
    };
    open("t1", &nimbra, cx);
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    cx.simulate_input("About t1");
    cx.run_until_parked();
    let reply = nimbra.read_with(cx, |n, _| n.compose.as_ref().map(|c| c.serial));

    // R again on the message it answers: the reply stays as it is.
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    assert_eq!(
        nimbra.read_with(cx, |n, _| n.compose.as_ref().map(|c| c.serial)),
        reply
    );
    assert!(writing(&nimbra, cx).is_some_and(|w| w.2.starts_with("About t1")));

    // R on another conversation's message: the reply to it, the first one in Drafts.
    open("t2", &nimbra, cx);
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    let (to, subject, text) = writing(&nimbra, cx).expect("a reply");
    assert_eq!(
        (to.as_str(), subject.as_str()),
        ("t2@example.com", "Re: Subject t2")
    );
    assert!(!text.contains("About t1"), "{text}");
    wait(cx, Duration::from_secs(1));
    assert_eq!(draft_subjects(&fake), ["Re: Subject t1"]);

    // F on the message being answered: the same draft, made a forward.
    cx.simulate_input("About t2");
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::Forward, cx));
    cx.run_until_parked();
    assert_eq!(
        writing(&nimbra, cx).map(|w| w.1),
        Some("Fwd: Subject t2".into())
    );
    wait(cx, Duration::from_secs(5));
    assert_eq!(draft_subjects(&fake), ["Fwd: Subject t2", "Re: Subject t1"]);
}

#[test]
fn an_untouched_reply_gives_way_to_another_without_draft_saved_or_undo() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let open = |thread: &'static str, nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.update(cx, |n, cx| {
            let account = n.account_id.clone();
            assert!(n.open_listed(&account, thread, cx), "{thread} is listed");
        });
        wait(cx, Duration::from_secs(1));
    };
    open("t1", &nimbra, cx);
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    // R on another message, nothing typed in the first reply: Close would drop it, so
    // nothing is said to be saved and Undo has nothing to bring back.
    open("t2", &nimbra, cx);
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    let reply = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        writing(nimbra, cx).map(|(to, subject, _)| (to, subject))
    };
    let t2 = Some(("t2@example.com".to_string(), "Re: Subject t2".to_string()));
    assert_eq!(reply(&nimbra, cx), t2);
    assert!(
        nimbra.read_with(cx, |n, _| n.undo_window.is_none() && n.replaced.is_none()),
        "no Draft saved"
    );
    nimbra.update(cx, |n, cx| n.undo(cx));
    cx.run_until_parked();
    assert_eq!(reply(&nimbra, cx), t2, "the new reply stays");
    wait(cx, Duration::from_secs(5));
    assert!(fake.drafts.lock().unwrap().is_empty(), "nothing saved");
}

#[test]
fn with_compose_in_window_on_new_messages_and_replies_open_in_their_own_window() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    nimbra.update(cx, |n, _| n.settings.compose_in_window = true);
    let own = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| n.compose_host.filter(|_| n.compose_detached))
    };
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::New, cx));
    cx.run_until_parked();
    let first = own(&nimbra, cx).expect("a new message in a window of its own");
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "t2", cx), "t2 is listed");
    });
    wait(cx, Duration::from_secs(1));
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    let second = own(&nimbra, cx).expect("a reply in a window of its own");
    assert_ne!(first, second, "a window of its own each time");
    let to = nimbra.update(cx, |n, cx| {
        n.on_desk(Some(second), cx, |n, cx| {
            n.compose.as_ref().map(|c| c.recipients(Field::To, cx))
        })
    });
    assert_eq!(to.as_deref(), Some("t2@example.com"));
}

#[test]
fn cmd_n_in_a_composers_own_window_writes_the_new_message_in_the_main_window() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    nimbra.update(cx, |n, cx| n.detach_compose(cx));
    cx.run_until_parked();
    let own = nimbra
        .read_with(cx, |n, _| n.compose_host.filter(|_| n.compose_detached))
        .expect("in a window of its own");
    // That window has the keyboard: ⌘N or the Dock (`system_events`) acts on its desk.
    cx.cx
        .update_window(own, |_, window, _| window.activate_window())
        .expect("its window is open");
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| {
        assert_eq!(n.desk_at, Some(own), "its desk in use");
        n.open_compose_from(ComposeKind::New, None, cx);
    });
    cx.run_until_parked();
    let mut written = |key: Option<gpui::AnyWindowHandle>| {
        nimbra.update(cx, |n, cx| {
            n.on_desk(key, cx, |n, cx| {
                n.compose.as_ref().map(|c| c.outgoing(cx).subject)
            })
        })
    };
    assert_eq!(written(Some(own)), Some("Lunch".into()), "left as it is");
    assert_eq!(
        written(None),
        Some(String::new()),
        "the new one in the main window"
    );
}

#[test]
fn r_outside_the_reply_being_written_answers_but_typed_in_it_is_text() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "t1", cx), "t1 is listed");
    });
    wait(cx, Duration::from_secs(1));
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    // Typed in the reply, the keys are its text.
    cx.simulate_keystrokes("a r f");
    cx.run_until_parked();
    assert!(writing(&nimbra, cx).is_some_and(|w| w.2.starts_with("arf")));
    // The keyboard out of it (an email clicked), on another thread: R answers that one.
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "t2", cx), "t2 is listed");
    });
    wait(cx, Duration::from_secs(1));
    let focus = nimbra.read_with(cx, |n, _| n.focus.clone());
    cx.update(|window, cx| window.focus(&focus, cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("r");
    cx.run_until_parked();
    assert_eq!(
        writing(&nimbra, cx).map(|w| w.1),
        Some("Re: Subject t2".into())
    );
    wait(cx, Duration::from_secs(1));
    assert_eq!(draft_subjects(&fake), ["Re: Subject t1"]);
}

/// t1 open, from its sender to me and Ana, with Bo on Cc: Reply answers the sender, Reply
/// all Ana and Bo too.
fn t1_to_several(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "t1", cx), "t1 is listed");
    });
    wait(cx, Duration::from_secs(1));
    nimbra.update(cx, |n, cx| {
        let person = |address: &str| mail::Person {
            name: String::new(),
            address: address.to_string(),
        };
        let header = &mut n.mails[n.selected].header;
        header.from = person("t1@example.com");
        header.to = vec![person("me@example.com"), person("ana@example.com")];
        header.cc = vec![person("bo@example.com")];
        cx.notify();
    });
}

/// The open composer's pills: To, Cc, Bcc.
fn pills(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> [Vec<String>; 3] {
    nimbra.read_with(cx, |n, _| {
        n.compose.as_ref().expect("a composer").chips.clone()
    })
}

#[test]
fn reply_all_in_the_composer_adds_everyone_and_reply_takes_out_only_those() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    t1_to_several(&nimbra, cx);
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    cx.simulate_input("Sounds good");
    cx.run_until_parked();
    assert_eq!(
        pills(&nimbra, cx),
        [vec!["t1@example.com".to_string()], vec![], vec![]]
    );

    // Its switch: Reply all.
    nimbra.update(cx, |n, cx| n.switch_reply(true, cx));
    cx.run_until_parked();
    assert_eq!(
        pills(&nimbra, cx),
        [
            vec!["t1@example.com".to_string(), "ana@example.com".to_string()],
            vec!["bo@example.com".to_string()],
            vec![]
        ]
    );
    assert!(nimbra.read_with(cx, |n, _| n.compose.as_ref().is_some_and(|c| c.show_cc)));
    // Someone added by hand meanwhile stays when it goes back to Reply.
    nimbra.update(cx, |n, cx| {
        if let Some(c) = &mut n.compose {
            c.chips[1].push("cy@example.com".into());
        }
        n.switch_reply(false, cx);
    });
    cx.run_until_parked();
    assert_eq!(
        pills(&nimbra, cx),
        [
            vec!["t1@example.com".to_string()],
            vec!["cy@example.com".to_string()],
            vec![]
        ]
    );
    assert!(
        writing(&nimbra, cx).is_some_and(|w| w.2.starts_with("Sounds good")),
        "what was written stays"
    );
}

/// Always Bcc for the account shown (Settings › Composing › Addresses).
fn always_bcc(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, addresses: &[&str]) {
    nimbra.update(cx, |n, _| {
        let id = n.account_id.clone();
        let addresses: Vec<String> = addresses.iter().map(|a| a.to_string()).collect();
        n.settings.set_always_bcc_of(&id, &addresses);
    });
}

#[test]
fn always_bcc_goes_on_new_messages_and_replies_once() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    always_bcc(&nimbra, cx, &["crm@example.com", "t1@example.com"]);
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::New, cx));
    cx.run_until_parked();
    assert_eq!(pills(&nimbra, cx)[2], ["crm@example.com", "t1@example.com"]);
    assert!(
        nimbra.read_with(cx, |n, _| n.compose.as_ref().is_some_and(|c| c.show_cc)),
        "Bcc shows what goes out"
    );
    // A reply to t1 is to t1 already: only the other one goes as Bcc.
    open_the_top(cx);
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    assert_eq!(pills(&nimbra, cx)[0], ["t1@example.com"]);
    assert_eq!(pills(&nimbra, cx)[2], ["crm@example.com"]);
    // Made a forward, it goes to no one yet: both again.
    nimbra.update(cx, |n, cx| n.switch_answer(ComposeKind::Forward, cx));
    cx.run_until_parked();
    assert_eq!(pills(&nimbra, cx)[2], ["crm@example.com", "t1@example.com"]);
}

/// `write_new`'s message, with the Cc and Bcc row open (Always Bcc opens it): Tab from To
/// goes through Cc and Bcc, so Subject is gone to by itself.
fn write_with_bcc_open(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
    cx.simulate_keystrokes("c");
    cx.simulate_input("mira@example.com");
    nimbra.update(cx, |n, cx| n.focus_field(Field::Subject, None, cx));
    cx.run_until_parked();
    cx.simulate_input("Lunch");
    cx.simulate_keystrokes("tab");
    cx.simulate_input("See you at noon");
    cx.run_until_parked();
}

#[test]
fn always_bcc_taken_out_of_one_message_is_sent_without_it() {
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    always_bcc(&nimbra, cx, &["crm@example.com"]);
    write_with_bcc_open(&nimbra, cx);
    cx.simulate_keystrokes("secondary-enter");
    cx.run_until_parked();
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    let bcc = |fake: &Fake| -> Vec<String> {
        fake.sent
            .lock()
            .unwrap()
            .iter()
            .map(|m| m.bcc.clone())
            .collect()
    };
    assert_eq!(sent(&fake), mira());
    assert_eq!(bcc(&fake), ["crm@example.com"]);
    // The next one, with its Bcc pill taken out: to Mira alone.
    write_with_bcc_open(&nimbra, cx);
    nimbra.update(cx, |n, cx| {
        if let Some(c) = &mut n.compose {
            c.chips[2].clear();
        }
        n.composer_changed(cx);
    });
    cx.simulate_keystrokes("secondary-enter");
    cx.run_until_parked();
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    assert_eq!(bcc(&fake), ["crm@example.com", ""]);
}

#[test]
fn always_bcc_follows_the_account_from_changes_to() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[work, home]);
    let lists = [
        vec!["crm@work.example".to_string()],
        vec!["me@home.example".to_string()],
    ];
    nimbra.update(cx, |n, _| {
        n.settings.set_always_bcc_of(&ids[0], &lists[0]);
        n.settings.set_always_bcc_of(&ids[1], &lists[1]);
    });
    nimbra.update(cx, |n, cx| n.open_compose_from(ComposeKind::New, None, cx));
    cx.run_until_parked();
    let from = nimbra
        .read_with(cx, |n, _| n.compose_from())
        .expect("a composer");
    let (now, other) = if from == ids[0] { (0, 1) } else { (1, 0) };
    assert_eq!(pills(&nimbra, cx)[2], lists[now]);
    // One added by hand stays; the first account's go, the other's come.
    nimbra.update(cx, |n, cx| {
        if let Some(c) = &mut n.compose {
            c.chips[2].push("cy@example.com".into());
        }
        n.set_compose_account(ids[other].clone(), None, cx);
    });
    cx.run_until_parked();
    let mut want = vec!["cy@example.com".to_string()];
    want.extend(lists[other].iter().cloned());
    assert_eq!(pills(&nimbra, cx)[2], want);
}

#[test]
fn a_and_r_on_the_message_being_answered_switch_its_reply_in_place() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    t1_to_several(&nimbra, cx);
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::ReplyAll, cx));
    cx.run_until_parked();
    let serial = nimbra.read_with(cx, |n, _| n.compose.as_ref().map(|c| c.serial));
    assert_eq!(pills(&nimbra, cx)[1], ["bo@example.com"]);
    // Ana taken out (her pill's ×) and typed into To again: hers now, so Reply leaves her.
    nimbra.update(cx, |n, cx| {
        if let Some(c) = &mut n.compose {
            c.chips[0].retain(|a| a != "ana@example.com");
        }
        n.composer_changed(cx);
    });
    cx.simulate_input("Ana is in");
    nimbra.update(cx, |n, cx| {
        if let Some(c) = &mut n.compose {
            c.chips[0].push("ana@example.com".into());
        }
        n.composer_changed(cx);
        // R on the message: the same draft, as a reply.
        n.open_compose(ComposeKind::Reply, cx);
    });
    cx.run_until_parked();
    assert_eq!(
        nimbra.read_with(cx, |n, _| n.compose.as_ref().map(|c| c.serial)),
        serial,
        "the same draft"
    );
    assert_eq!(
        pills(&nimbra, cx),
        [
            vec!["t1@example.com".to_string(), "ana@example.com".to_string()],
            vec![],
            vec![]
        ],
        "Reply all's addresses gone, Ana's kept"
    );
    // A on it: everyone again, and no draft was put away.
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::ReplyAll, cx));
    cx.run_until_parked();
    assert_eq!(
        pills(&nimbra, cx),
        [
            vec!["t1@example.com".to_string(), "ana@example.com".to_string()],
            vec!["bo@example.com".to_string()],
            vec![]
        ]
    );
    assert!(nimbra.read_with(cx, |n, _| n.replaced.is_none()));
    wait(cx, Duration::from_secs(5));
    assert_eq!(
        draft_subjects(&fake),
        ["Re: Subject t1"],
        "one draft, saved as it was written"
    );
}

#[test]
fn a_reply_with_no_one_else_to_add_switches_to_forward_only() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "t1", cx), "t1 is listed");
    });
    wait(cx, Duration::from_secs(1));
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    assert!(
        nimbra.read_with(cx, |n, _| n.compose.as_ref().map(|c| c.answer_kinds()))
            == Some(vec![ComposeKind::Reply, ComposeKind::Forward])
    );
}

#[test]
fn forward_in_the_switch_keeps_what_was_written_and_reply_all_brings_everyone_back() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    t1_to_several(&nimbra, cx);
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    cx.simulate_input("Have a look");
    cx.run_until_parked();
    let serial = nimbra.read_with(cx, |n, _| n.compose.as_ref().map(|c| c.serial));

    // Forward: to no one yet, its subject a forward's, the reply headers gone.
    nimbra.update(cx, |n, cx| n.switch_answer(ComposeKind::Forward, cx));
    cx.run_until_parked();
    assert_eq!(pills(&nimbra, cx), <[Vec<String>; 3]>::default());
    let (to, subject, text) = writing(&nimbra, cx).expect("a forward");
    assert_eq!((to.as_str(), subject.as_str()), ("", "Fwd: Subject t1"));
    assert!(text.starts_with("Have a look"), "{text}");
    assert!(nimbra.read_with(cx, |n, _| {
        n.compose.as_ref().is_some_and(|c| {
            c.serial == serial.unwrap_or_default()
                && c.reply.is_none()
                && c.answer_kind() == Some(ComposeKind::Forward)
                && c.answer_kinds().len() == 3
        })
    }));

    // Reply all: everyone again, as a reply.
    nimbra.update(cx, |n, cx| n.switch_answer(ComposeKind::ReplyAll, cx));
    cx.run_until_parked();
    assert_eq!(
        pills(&nimbra, cx),
        [
            vec!["t1@example.com".to_string(), "ana@example.com".to_string()],
            vec!["bo@example.com".to_string()],
            vec![]
        ]
    );
    let (_, subject, text) = writing(&nimbra, cx).expect("a reply");
    assert_eq!(subject, "Re: Subject t1");
    assert!(text.starts_with("Have a look"), "{text}");
    assert!(nimbra.read_with(cx, |n, _| {
        n.compose.as_ref().is_some_and(|c| c.reply.is_some())
    }));
    // Reply from there takes out the others, as from any reply to all.
    nimbra.update(cx, |n, cx| n.switch_answer(ComposeKind::Reply, cx));
    cx.run_until_parked();
    assert_eq!(
        pills(&nimbra, cx),
        [vec!["t1@example.com".to_string()], vec![], vec![]]
    );
    wait(cx, Duration::from_secs(5));
    assert_eq!(draft_subjects(&fake), ["Re: Subject t1"], "one draft");
}

#[test]
fn a_forward_switched_to_a_reply_is_from_the_alias_its_message_was_sent_to() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    // An alias with a signature of its own, and one for the account's own address.
    let id = nimbra.update(cx, |n, _| {
        let id = n.account_id.clone();
        let account = n.settings.accounts.iter_mut().find(|a| a.id == id);
        let account = account.expect("the account shown");
        account
            .add_alias("team@example.com", "Team")
            .expect("an alias");
        let signatures = [
            ("me@example.com", "From me"),
            ("team@example.com", "From the team"),
        ];
        for (address, text) in signatures {
            let html = format!("<div>{text}</div>");
            n.settings.import_gmail_signature(&id, address, &html);
        }
        id
    });
    // t1, sent to the alias.
    nimbra.update(cx, |n, cx| {
        assert!(n.open_listed(&id, "t1", cx), "t1 is listed");
    });
    wait(cx, Duration::from_secs(1));
    nimbra.update(cx, |n, cx| {
        let person = |address: &str| mail::Person {
            name: String::new(),
            address: address.to_string(),
        };
        let header = &mut n.mails[n.selected].header;
        header.from = person("t1@example.com");
        header.to = vec![person("team@example.com")];
        header.cc = Vec::new();
        cx.notify();
    });
    let from = |cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| {
            let composer = n.compose.as_ref().expect("a composer");
            let signature = composer.signature.as_ref().map(|(_, html)| html.clone());
            let address = composer.from.as_ref().map(|p| p.address.clone());
            (address, signature.unwrap_or_default())
        })
    };

    // A forward starts from the account's own address; switched to Reply, it is from the
    // alias the message was sent to, with the alias's signature, as R would have made it.
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::Forward, cx));
    cx.run_until_parked();
    let (address, signature) = from(cx);
    assert_eq!(address, None);
    assert!(signature.contains("From me"), "{signature}");
    nimbra.update(cx, |n, cx| n.switch_answer(ComposeKind::Reply, cx));
    cx.run_until_parked();
    let (address, signature) = from(cx);
    assert_eq!(address.as_deref(), Some("team@example.com"));
    assert!(signature.contains("From the team"), "{signature}");

    // From picked by hand stays through Forward and back to Reply.
    nimbra.update(cx, |n, cx| n.set_compose_account(id.clone(), None, cx));
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| n.switch_answer(ComposeKind::Forward, cx));
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| n.switch_answer(ComposeKind::Reply, cx));
    cx.run_until_parked();
    let (address, signature) = from(cx);
    assert_eq!(address, None);
    assert!(signature.contains("From me"), "{signature}");
}

#[test]
fn a_colour_picked_for_a_senders_avatar_colours_their_initials_until_taken_back() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    cx.simulate_keystrokes("j");
    let blue = nimbra_core::label_colors::PALETTE[6].1;
    let address = nimbra
        .read_with(cx, |nimbra, _| nimbra.avatar_address_at(0))
        .expect("the sample sender shows as initials");
    let tone = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |nimbra, _| {
            let mail = &nimbra.mails[nimbra.selected];
            nimbra.sender_face(mail, false).1.stops()
        })
    };
    let automatic = tone(&nimbra, cx);
    nimbra.update(cx, |nimbra, cx| nimbra.set_avatar_color(0, Some(blue), cx));
    assert_eq!(
        nimbra.read_with(cx, |nimbra, _| nimbra.avatar_color_at(0)),
        Some(blue.to_string())
    );
    assert_eq!(
        tone(&nimbra, cx),
        crate::theme::Tone::Picked(0x4a86e8).stops()
    );
    // Every message from them, by their address in any case.
    assert_eq!(
        crate::data::tone_of(&address.to_uppercase(), "Anyone").stops(),
        crate::theme::Tone::Picked(0x4a86e8).stops()
    );
    nimbra.update(cx, |nimbra, cx| nimbra.set_avatar_color(0, None, cx));
    assert_eq!(
        nimbra.read_with(cx, |nimbra, _| nimbra.avatar_color_at(0)),
        None
    );
    assert_eq!(tone(&nimbra, cx), automatic);
}

#[test]
fn a_long_address_in_to_never_runs_under_reply_and_cc_bcc() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    // A narrow window: the To field has little room beside Reply and Cc Bcc.
    cx.simulate_resize(gpui::size(px(900.), px(700.)));
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.open_listed(&account, "t1", cx), "t1 is listed");
    });
    wait(cx, Duration::from_secs(1));
    // As GitHub's notifications are from: one long address.
    nimbra.update(cx, |n, cx| {
        n.mails[n.selected].header.from = mail::Person {
            name: String::new(),
            address: "reply+abt6qygzythrogzxgvd3fxtlt5gyexampleexample@reply.github.com"
                .to_string(),
        };
        cx.notify();
    });
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::Reply, cx));
    cx.run_until_parked();
    let pill = cx.debug_bounds("recipient-0-0").expect("the To pill");
    let switch = cx.debug_bounds("reply-kind").expect("the Reply switch");
    assert!(
        pill.right() <= switch.left(),
        "the pill ({:?}) ends before the switch ({:?})",
        pill.right(),
        switch.left()
    );
}

#[test]
fn an_inbox_saved_unchanged_is_not_written_again() {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX"], now - 60_000));
    fake.add(Fake::thread("t2", &["INBOX"], now - 120_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    cx.run_until_parked();
    let (store, record) = nimbra.read_with(cx, |n, _| {
        assert_eq!(n.mailbox, View::Inbox);
        (
            n.store.clone().expect("its store"),
            n.record_for(View::Inbox),
        )
    });
    let saved = || {
        store
            .load::<Vec<nimbra_core::listing::Row>>(&record)
            .is_some()
    };
    nimbra.update(cx, |n, cx| n.persist(cx));
    assert!(saved());
    // Gone from the disk behind its back: a save of the same rows does not write them,
    // nor does a check that found nothing new.
    store.remove(&record);
    nimbra.update(cx, |n, cx| n.persist(cx));
    nimbra.update(cx, |n, cx| n.refresh(cx));
    cx.run_until_parked();
    assert!(!saved(), "nothing changed: not written again");
    // New mail: written.
    fake.add(Fake::thread("t3", &["INBOX"], now));
    fake.changes.lock().unwrap().threads = vec!["t3".to_string()];
    nimbra.update(cx, |n, cx| n.refresh(cx));
    cx.run_until_parked();
    assert!(saved(), "a row came: saved");
    // Written elsewhere (`refresh_inboxes_saved`), or cleared: saved again next time.
    store.remove(&record);
    nimbra.update(cx, |n, cx| {
        n.inbox_rows_saved = None;
        n.persist(cx)
    });
    assert!(saved());
}

#[test]
fn an_inbox_print_tells_its_record_and_what_its_rows_show() {
    use super::mailbox::rows_print;
    use nimbra_core::listing::{Earlier, Row, Shared};
    let print = |row: &Row| rows_print("inbox", std::slice::from_ref(row)).hash;
    // Empty both ways, but another record (conversations turned off): saved to it.
    assert_ne!(
        rows_print("inbox", &[]).hash,
        rows_print("messages-inbox", &[]).hash
    );
    let text = |line: &str| Shared::from(crate::rich::from_text(vec![line.to_string()]));
    let row = Row {
        id: Some("t".into()),
        loaded: true,
        body: text("Lunch at noon?"),
        html: Some("<p>Lunch at noon?</p>".into()),
        earlier: Shared::from(vec![Earlier {
            blocks: crate::rich::from_text(vec!["Hello".into()]),
            ..Default::default()
        }]),
        ..Default::default()
    };
    let before = print(&row);
    assert_eq!(print(&row.clone()), before, "a copy is the same");
    // What comes later than the first save: the sender's brand and who the row names.
    let mut vouched = row.clone();
    vouched.brand_domain = Some("example.com".into());
    assert_ne!(print(&vouched), before);
    let mut cast = row.clone();
    cast.cast.senders.push(nimbra_core::mail::Person {
        name: "A".into(),
        address: "a@example.com".into(),
    });
    assert_ne!(print(&cast), before);
    // Changed in place, to text of the same size: the header (a message moved to the Bin),
    // the HTML, and a message opened.
    let mut moved = row.clone();
    moved.header.bin = Some(nimbra_core::mail::Bin::Trash);
    assert_ne!(print(&moved), before);
    let mut html = row.clone();
    html.html = Some("<p>Lunch at one?!</p>".into());
    assert_ne!(print(&html), before);
    let held = rows_print("inbox", std::slice::from_ref(&row));
    let mut opened = row.clone();
    opened.earlier[0].expanded = true;
    assert_ne!(print(&opened), held.hash);

    // Read again as other text of the same size once the old text is let go: never taken
    // for it, as a print keeps the text it was made from.
    let mut read = row.clone();
    let first = rows_print("inbox", std::slice::from_ref(&read));
    let at = read.body.as_ptr();
    drop(row);
    read.body = text("Lunch at one?!");
    assert_ne!(read.body.as_ptr(), at);
    assert_ne!(print(&read), first.hash);
}

#[test]
fn another_accounts_labels_change_in_its_store_without_reading_it_here() {
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let travel = mail::Client::create_label(&*home, "Travel").expect("a label");
    let mut app = gpui::TestAppContext::single();
    let kept = travel.clone();
    let (_one, ids, nimbra, cx) = launched_after(&mut app, &[work, home], |ids| {
        left_on_all_inboxes(&ids[0]);
        let store = crate::store::Store::open(&ids[1]).expect("its store");
        let meta = nimbra_core::listing::Meta {
            account: "me@home.example".to_string(),
            labels: vec![kept],
            ..Default::default()
        };
        store.save("meta", &meta).expect("its meta");
    });
    let trips = mail::Label {
        name: "Trips".into(),
        ..travel
    };
    nimbra.update(cx, |n, cx| {
        n.relisted_elsewhere(&ids[1], vec![trips.clone()], cx)
    });
    cx.run_until_parked();
    let store = crate::store::Store::open(&ids[1]).expect("its store");
    let meta: nimbra_core::listing::Meta = store.load("meta").expect("still kept");
    // Changed where it is kept: the rest of the record stays.
    assert_eq!(meta.account, "me@home.example");
    let names: Vec<_> = meta.labels.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["Trips"]);

    // A write of the record still queued: the writer waits for it, not the window, and the
    // labels are changed in the record as that write leaves it. Read here first, the record
    // would be read before that write (once the read gave up waiting) and the write lost.
    let (held, release) = crate::store::Store::temp_held();
    held.save_soon(
        "meta",
        nimbra_core::listing::Meta {
            account: "queued@home.example".to_string(),
            ..Default::default()
        },
    );
    nimbra.update(cx, |n, cx| {
        n.other_stores.insert(ids[1].clone(), held.clone());
        n.relisted_elsewhere(&ids[1], vec![trips], cx);
    });
    release.send(()).expect("the writer held");
    assert!(crate::store::flush_store(
        &held,
        std::time::Instant::now() + Duration::from_secs(5)
    ));
    let meta: nimbra_core::listing::Meta = held.load("meta").expect("kept");
    assert_eq!(meta.account, "queued@home.example");
    let names: Vec<_> = meta.labels.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["Trips"]);
}

#[test]
fn a_fill_is_started_off_the_window_and_tended_once_it_runs() {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX"], now - 60_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.fill_ready, "a mailbox was checked from the kept mail");
        assert!(n.fills.contains_key(&account), "started at launch");
        // Let go (as `refill` does), and tended again: started in the background, once.
        n.fills.remove(&account);
        n.tend_fills(cx);
        n.tend_fills(cx);
        assert!(
            !n.fills.contains_key(&account),
            "not on the window's thread"
        );
        assert!(n.fills_starting.contains(&account));
    });
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.fills.contains_key(&account), "taken in once started");
        assert!(n.fills_starting.is_empty());
        assert!(
            !n.fills[&account].progress().paused,
            "let go on once taken in: nothing is loading or cooling"
        );
        // Started held, so it fetches nothing before the window knows whether it may.
        let client = n.client_for(Some(&account)).expect("its connection");
        let db = n.db_of(&account).expect("its store");
        let held = Nimbra::started_held(
            nimbra_core::mailstore::Backfill::start,
            client,
            db,
            nimbra_core::mailstore::Pace::default(),
        )
        .expect("started");
        assert!(held.progress().paused, "held until tended");
        drop(held);
        // Started while a page loads: still held once taken in.
        n.loading_more = true;
        n.fills.remove(&account);
        n.tend_fills(cx);
    });
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        assert!(n.fills[&account].progress().paused, "busy: held");
        n.loading_more = false;
        n.tend_fills(cx);
        assert!(!n.fills[&account].progress().paused, "no longer busy");
    });
}

/// Signed in to `fake` as an account of its own servers (IMAP), through `Filing`. Its id.
fn filing_imap<'a>(
    app: &'a mut gpui::TestAppContext,
    fake: &Arc<Fake>,
) -> (
    OneApp,
    Arc<Filing>,
    String,
    Entity<Nimbra>,
    &'a mut gpui::VisualTestContext,
) {
    let filing = Arc::new(Filing(fake.clone(), Filed::default()));
    let (one, nimbra, cx) = signed_in_to(app, &fake.email, filing.clone());
    let id = nimbra.update(cx, |nimbra, _| {
        let id = nimbra.account_id.clone();
        let entry = nimbra.settings.accounts.iter_mut().find(|a| a.id == id);
        entry.expect("the account shown").servers = Some(imap_servers(&fake.email));
        id
    });
    (one, filing, id, nimbra, cx)
}

#[test]
fn an_imap_account_files_its_kept_copies_after_a_check_and_when_sent_opens() {
    use std::sync::atomic::Ordering;
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, filing, id, nimbra, cx) = filing_imap(&mut app, &fake);
    let retried = || filing.1.retried.load(Ordering::SeqCst);
    // A mail check that got through files them, then not again for a while.
    let before = retried();
    nimbra.update(cx, |nimbra, cx| nimbra.feed_checked(&id, None, cx));
    cx.run_until_parked();
    assert_eq!(retried(), before + 1);
    nimbra.update(cx, |nimbra, cx| nimbra.feed_checked(&id, None, cx));
    cx.run_until_parked();
    assert_eq!(retried(), before + 1, "a check soon after leaves them");
    // Opening Sent files them now: there were none.
    nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(View::Sent, cx));
    cx.run_until_parked();
    assert_eq!(retried(), before + 2);
    let sent = |cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |nimbra, _| {
            let rows = nimbra.visible().into_iter();
            rows.filter_map(|row| nimbra.mails[row].id.clone())
                .collect::<Vec<_>>()
        })
    };
    assert!(sent(cx).is_empty());
    // One is filed now (the server's change feed tells of it): Sent, on screen, is listed
    // again and shows it.
    fake.add(Fake::thread("t1", &["SENT"], 1_000));
    fake.changes.lock().unwrap().threads = vec!["t1".to_string()];
    *filing.1.filed.lock().unwrap() = Some(mail::SentCopy::Confirmed);
    nimbra.update(cx, |nimbra, cx| nimbra.file_kept_copies(&id, false, cx));
    cx.run_until_parked();
    assert_eq!(retried(), before + 3);
    assert_eq!(sent(cx), ["t1"]);
}

#[test]
fn a_scheduled_message_whose_answer_never_came_stays_in_drafts_and_is_not_sent_again() {
    use std::sync::atomic::Ordering;
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, filing, _id, nimbra, cx) = filing_imap(&mut app, &fake);
    let outgoing = mail::Outgoing {
        to: "mira@example.com".into(),
        subject: "Lunch".into(),
        body: "See you at noon".into(),
        ..Default::default()
    };
    let draft = mail::Provider::save_draft(&*fake, None, &outgoing).expect("saved");
    filing.1.unanswered.store(true, Ordering::SeqCst);
    nimbra.update(cx, |nimbra, cx| {
        let store = nimbra.store.clone().expect("its store");
        let item = Scheduled {
            draft_id: draft.id.clone(),
            at_ms: chrono::Utc::now().timestamp_millis() - 1_000,
            subject: "Lunch".into(),
            account: None,
        };
        scheduled::add(&store, item).expect("scheduled");
        nimbra.read_scheduled(true, cx);
    });
    cx.run_until_parked();
    let told = super::outgoing::maybe_sent_notice("Lunch");
    let (notice, must_show, left) = nimbra.read_with(cx, |nimbra, _| {
        let left = scheduled::list(nimbra.store.as_ref().expect("its store"));
        (nimbra.notice.clone(), nimbra.must_show.clone(), left.len())
    });
    assert_eq!(notice, Some(told.clone()));
    assert_eq!(must_show, Some(told), "said until it is seen");
    assert_eq!(left, 0, "off the schedule");
    assert!(
        fake.drafts.lock().unwrap().contains_key(&draft.id),
        "in Drafts"
    );
    // The server answers again: it is never sent by itself.
    filing.1.unanswered.store(false, Ordering::SeqCst);
    wait(cx, Duration::from_secs(45));
    assert_eq!(filing.1.sends.load(Ordering::SeqCst), 1);
    assert!(sent(&fake).is_empty());
}

#[test]
fn a_sent_message_whose_copy_is_kept_on_this_device_says_so() {
    let fake = Fake::new("me@example.com");
    fake.sent_copy_missing
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    write_new(cx, "mira@example.com", "Lunch", "See you at noon");
    cx.simulate_keystrokes("secondary-enter");
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    assert_eq!(sent(&fake), mira());
    let notice = nimbra.read_with(cx, |nimbra, _| nimbra.notice.clone());
    let said =
        super::outgoing::with_copy_note(t!("sending-sent"), Some(mail::SentCopy::SavedLocally));
    assert_eq!(notice, Some(said));
    assert!(notice.is_some_and(|n| n.contains(t!("sending-copy-later").as_ref())));
}

#[test]
fn an_imap_account_with_no_sent_folder_says_so_and_offers_to_choose_one() {
    let fake = Fake::new("me@example.com");
    fake.sent_copy_missing
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let mut app = gpui::TestAppContext::single();
    let (_one, filing, id, nimbra, cx) = filing_imap(&mut app, &fake);
    let folder = |role, name: &str| (role, mail::Label::new(name, name));
    // Its folders are listed, and none does Sent.
    *filing.1.roles.lock().unwrap() = vec![folder(mail::Role::Trash, "Trash")];
    let send = |cx: &mut gpui::VisualTestContext| {
        write_new(cx, "mira@example.com", "Lunch", "See you at noon");
        cx.simulate_keystrokes("secondary-enter");
        let undo = undo_time(&nimbra, cx);
        wait(cx, undo);
        nimbra.read_with(cx, |nimbra, _| {
            let notice = nimbra.notice.clone();
            let action = nimbra
                .notice_action
                .clone()
                .filter(|(text, _)| Some(text) == notice.as_ref())
                .map(|(_, action)| action);
            (notice, action)
        })
    };
    let said: SharedString =
        format!("{} {}", t!("sending-sent"), t!("sending-copy-no-sent")).into();
    assert_eq!(
        send(cx),
        (Some(said), Some(NoticeAction::ChooseSent(id.clone())))
    );
    // With a Sent folder, the copy is filed when the server allows it, and nothing is asked.
    *filing.1.roles.lock().unwrap() = vec![folder(mail::Role::Sent, "Sent")];
    let said =
        super::outgoing::with_copy_note(t!("sending-sent"), Some(mail::SentCopy::SavedLocally));
    assert_eq!(send(cx), (Some(said), None));
}

#[test]
fn choosing_a_sent_folder_files_the_kept_copies_at_once() {
    use nimbra_core::mail::Role;
    use std::sync::atomic::Ordering;
    let fake = Fake::new("me@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, filing, id, nimbra, cx) = filing_imap(&mut app, &fake);
    // Its saved sign-in reads the connection built again for the choice.
    sign_in_anew(&id, filing.clone());
    let retried = || filing.1.retried.load(Ordering::SeqCst);
    // Just tried after a check: the next check leaves them for a while.
    nimbra.update(cx, |nimbra, cx| nimbra.feed_checked(&id, None, cx));
    cx.run_until_parked();
    let before = retried();
    // Another folder for Archive leaves them.
    nimbra.update(cx, |n, cx| {
        n.set_mailbox(&id, Role::Archive, Some("Old mail".into()), cx)
    });
    cx.run_until_parked();
    assert_eq!(retried(), before);
    // A folder chosen for Sent files them now, on the connection that reads it.
    nimbra.update(cx, |n, cx| {
        n.set_mailbox(&id, Role::Sent, Some("Sent mail".into()), cx)
    });
    cx.run_until_parked();
    assert_eq!(retried(), before + 1);
    nimbra.update(cx, |nimbra, cx| nimbra.feed_checked(&id, None, cx));
    cx.run_until_parked();
    assert_eq!(retried(), before + 1, "once");
}

#[test]
fn the_welcome_and_add_account_fit_a_narrow_tile() {
    use gpui::px;
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    // The first run: signed out, no account, Add account's cards on the screen.
    nimbra.update(cx, |n, cx| {
        n.status = Status::SignedOut;
        n.mails.clear();
        n.settings.accounts.clear();
        n.keep_welcome_choices(cx);
        cx.notify();
    });
    // As a tiling window manager leaves it, down to the narrowest.
    for width in [1300., 640., 480., 360., 300.] {
        cx.simulate_resize(gpui::size(crate::ui::to_screen(width), px(800.)));
        frames(cx, 3);
        let pane = cx.debug_bounds("status-welcome").expect("the welcome");
        // Google and Another address (Microsoft only with its client id).
        let mut cards = 0;
        for n in 0..3 {
            let what: &'static str = Box::leak(format!("account-choice-{n}").into_boxed_str());
            let Some(card) = cx.debug_bounds(what) else {
                continue;
            };
            cards += 1;
            assert!(
                card.left() >= pane.left() - px(0.5) && card.right() <= pane.right() + px(0.5),
                "{width}: {card:?} in {pane:?}"
            );
        }
        assert!(cards >= 2, "{width}: the cards are shown");
    }
    // Another address's form, as a sheet over the narrowest window: inside it.
    nimbra.update(cx, |n, cx| n.open_account_sheet_for_address(cx));
    frames(cx, 3);
    let window = cx.update(|window, _| window.viewport_size());
    let sheet = cx.debug_bounds("account-sheet").expect("the sheet");
    assert!(
        sheet.left() >= px(-0.5) && sheet.right() <= window.width + px(0.5),
        "{sheet:?} in {window:?}"
    );
    // Gmail's, with its app password button in the callout: inside the sheet, even where
    // its words don't fit (they end in "…").
    cx.simulate_resize(gpui::size(crate::ui::to_screen(240.), px(800.)));
    nimbra.update(cx, |n, cx| n.open_account_sheet_for_gmail(cx));
    frames(cx, 3);
    let sheet = cx.debug_bounds("account-sheet").expect("the sheet");
    let button = cx
        .debug_bounds("account-app-password")
        .expect("Make an app password");
    assert!(
        button.left() >= sheet.left() && button.right() <= sheet.right(),
        "{button:?} in {sheet:?}"
    );
}

/// The app on an account whose thread "t1" is open with its content, that row listed again
/// with another preview, as an IMAP check lists it once the server's longer one came.
fn open_and_listed_anew<'a>(
    app: &'a mut gpui::TestAppContext,
    fake: &Arc<Fake>,
) -> (
    OneApp,
    Entity<Nimbra>,
    Vec<crate::data::Mail>,
    &'a mut gpui::VisualTestContext,
) {
    let (one, _ids, nimbra, cx) = launched_with(app, std::slice::from_ref(fake));
    cx.run_until_parked();
    let fresh = nimbra.update(cx, |n, cx| {
        n.selected = 0;
        n.open_selected(cx);
        n.mails.clone()
    });
    cx.run_until_parked();
    let mut fresh = fresh;
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.mails[0].id.as_deref(), Some("t1"));
        assert!(n.mails[0].loaded && !n.mails[0].body.is_empty());
    });
    for mail in &mut fresh {
        mail.loaded = false;
        mail.body = Default::default();
        mail.html = None;
    }
    fresh[0].snippet = "A longer preview of the same message".into();
    (one, nimbra, fresh, cx)
}

/// Whether the reader draws the open conversation's content, and what its row has.
fn drawn_and_row(nimbra: &mut Nimbra) -> (bool, bool) {
    let row = nimbra.mails[0].loaded;
    let drawn = nimbra.with_held(|n| n.mails[0].loaded && !n.mails[0].body.is_empty());
    assert_eq!(nimbra.mails[0].loaded, row, "only while it draws");
    (drawn, row)
}

#[test]
fn an_open_conversation_stays_while_it_is_read_again() {
    use std::sync::atomic::Ordering::SeqCst;
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX"], now - 60_000));
    fake.add(Fake::thread("t2", &["INBOX"], now - 120_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, fresh, cx) = open_and_listed_anew(&mut app, &fake);
    let before = fake.downloaded.load(SeqCst);
    nimbra.update(cx, |n, cx| {
        n.install(fresh.clone(), cx);
        assert_eq!(n.mails[0].snippet, fresh[0].snippet);
        assert_eq!(
            drawn_and_row(n),
            (true, false),
            "shown, and still to be read"
        );
    });
    cx.run_until_parked();
    assert!(fake.downloaded.load(SeqCst) > before, "read again");
    nimbra.update(cx, |n, _| {
        assert_eq!(drawn_and_row(n), (true, true));
        assert!(n.held.is_none(), "the old content is let go");
    });
}

#[test]
fn an_open_conversation_that_could_not_be_read_again_stays_and_is_asked_for_later() {
    use std::sync::atomic::Ordering::SeqCst;
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX"], now - 60_000));
    fake.add(Fake::thread("t2", &["INBOX"], now - 120_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, fresh, cx) = open_and_listed_anew(&mut app, &fake);
    fake.offline.store(true, SeqCst);
    nimbra.update(cx, |n, cx| n.install(fresh, cx));
    cx.run_until_parked();
    nimbra.update(cx, |n, _| assert_eq!(drawn_and_row(n), (true, false)));
    // Back online, with nothing new at the next check.
    fake.offline.store(false, SeqCst);
    nimbra.update(cx, |n, cx| n.refresh(cx));
    cx.run_until_parked();
    nimbra.update(cx, |n, _| assert_eq!(drawn_and_row(n), (true, true)));
}

#[test]
fn an_open_draft_saved_elsewhere_does_not_keep_its_old_text() {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("t1", &["INBOX"], now - 60_000));
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, mut fresh, cx) = open_and_listed_anew(&mut app, &fake);
    fresh[0].labels.push("DRAFT".into());
    nimbra.update(cx, |n, cx| {
        n.install(fresh, cx);
        assert_eq!(drawn_and_row(n), (false, false));
    });
}

#[test]
fn what_is_clicked_in_a_conversation_read_again_is_about_what_it_shows() {
    use std::sync::atomic::Ordering::SeqCst;
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    for (k, message) in ["a", "b", "c"].into_iter().enumerate() {
        fake.add_message("t1", message, &["INBOX"], now - 60_000 + k as i64 * 1_000);
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, fresh, cx) = open_and_listed_anew(&mut app, &fake);
    let asked = |fake: &Fake| {
        let trash = |(_, change): &(String, String)| change.contains("rash");
        fake.asked().iter().filter(|a| trash(a)).count()
    };
    fake.offline.store(true, SeqCst);
    nimbra.update(cx, |n, cx| {
        let had: Vec<_> = (0..4)
            .map(|at| n.message_header_at(at).map(|h| h.key))
            .collect();
        n.install(fresh, cx);
        assert!(!n.mails[0].loaded);
        // Its messages are found as before.
        let has: Vec<_> = (0..4)
            .map(|at| n.message_header_at(at).map(|h| h.key))
            .collect();
        assert_eq!(has, had);
        assert!(has[2].is_some() && has[3].is_none());
        // Deleting one never takes the conversation with it.
        n.delete_message(0, cx);
        assert!(n.notice.is_some());
        assert!(!n.done[0] && n.mails.len() == 1);
    });
    cx.run_until_parked();
    assert_eq!(asked(&fake), 0);
    // A reply answers the message shown.
    nimbra.update(cx, |n, cx| {
        let key = n.message_header_at(0).expect("the latest").key;
        let mail = n.open_mail().expect("open").into_owned();
        assert!(mail.loaded && mail.header.key == key);
        n.open_compose(ComposeKind::Reply, cx);
        let answers = n.compose.as_ref().and_then(|c| c.answered.as_ref());
        assert_eq!(answers.map(|m| m.header.key.clone()), Some(key));
    });
}

#[test]
fn a_message_menu_left_open_acts_on_its_message_once_a_newer_one_comes() {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    for (k, message) in ["a", "b"].into_iter().enumerate() {
        fake.add_message("t1", message, &["INBOX"], now - 60_000 + k as i64 * 1_000);
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, mut fresh, cx) = open_and_listed_anew(&mut app, &fake);
    let key = |n: &Nimbra, at: usize| n.message_header_at(at).map(|h| h.key);
    // The menu of the latest, opened while the conversation is read again.
    fake.add_message("t1", "c", &["INBOX"], now);
    fresh[0].thread = Some("3".into());
    let meant = cx.update(|window, cx| {
        nimbra.update(cx, |n, cx| {
            n.install(fresh, cx);
            n.toggle_menu(Menu::Message(0), window, cx);
            key(n, 0).expect("the latest shown")
        })
    });
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.mails[0].loaded);
        assert_ne!(key(n, 0).as_ref(), Some(&meant), "a newer one came");
        let at = n.menu_message_at(0).expect("still there");
        assert_eq!(key(n, at), Some(meant.clone()));
    });
    // One no longer there: nothing else in its place.
    nimbra.update(cx, |n, _| {
        n.menu_message = Some("gone".into());
        assert_eq!(n.menu_message_at(0), None);
    });
}
