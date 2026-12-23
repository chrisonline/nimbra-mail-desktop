//! Signing in to Proton Mail in the Add account sheet: the address and password, then what
//! Proton asks for besides: a CAPTCHA on its own page, a code it sends to the owner, an authenticator app's code, the
//! mailbox's own password. The account is kept once its mailbox has been unlocked.

use super::*;
use nimbra_core::proton::{
    HumanCheck, Mailbox, NeedsSecurityKey, OwnerCheck, Session, SignIn, Step, WrongCode,
    WrongMailboxPassword, WrongPassword,
};

/// What the form asks for now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Ask {
    #[default]
    Password,
    /// A CAPTCHA, on Proton's page: then the password goes again.
    Human,
    /// The code Proton sent to an address or number kept with the account.
    Owner,
    Code,
    MailboxPassword,
}

impl Ask {
    /// It is typed in the form's one other field, in place of the address and password.
    pub(super) fn second(self) -> bool {
        matches!(self, Ask::Owner | Ask::Code | Ask::MailboxPassword)
    }
}

/// The form while it is Proton's.
#[derive(Default)]
pub(super) struct Form {
    pub(super) ask: Ask,
    /// Proton's page with the CAPTCHA.
    page: Option<String>,
    /// Where Proton sent the owner's code.
    sent_to: String,
    /// The sign-in so far; away while it is being gone on with.
    signing: Signing,
}

/// A sign-in under way.
#[derive(Default)]
struct Signing {
    ask: Ask,
    sign_in: Option<SignIn>,
    check: Option<HumanCheck>,
    /// The check the code is for, and where the code went.
    owner: Option<(OwnerCheck, String)>,
    /// Signed in, its mailbox still locked.
    session: Option<Session>,
    /// What to unlock it with once a check is passed.
    unlocking: String,
}

impl Drop for Signing {
    /// Given up before its code was typed: Proton is told, off the main thread.
    fn drop(&mut self) {
        if self.ask == Ask::Code
            && let Some(sign_in) = self.sign_in.take()
        {
            std::thread::spawn(move || sign_in.abandon());
        }
    }
}

impl Signing {
    /// The next step, with what was typed: the session to keep once the mailbox is unlocked,
    /// or `None` when Proton asks for more (`ask`). Blocking (network, and some CPU).
    fn go_on(
        &mut self,
        email: &str,
        password: &str,
        second: &str,
    ) -> anyhow::Result<Option<Session>> {
        match self.ask {
            Ask::Owner => {
                self.owner_code(second)?;
                self.checked(email, password)
            }
            Ask::Password | Ask::Human => self.checked(email, password),
            Ask::Code => {
                let Some(sign_in) = &mut self.sign_in else {
                    *self = Signing::default();
                    anyhow::bail!(mail::Offline);
                };
                if let Err(error) = sign_in.code(second) {
                    if !error.is::<WrongCode>() && !error.is::<mail::Offline>() {
                        *self = Signing::default();
                    }
                    return Err(error);
                }
                self.signed_in(password)
            }
            Ask::MailboxPassword => self.unlock(second),
        }
    }

    /// The password sent, or the mailbox unlocked if already signed in, with the check that
    /// was passed (a passed one counts once).
    fn checked(&mut self, email: &str, password: &str) -> anyhow::Result<Option<Session>> {
        if self.session.is_some() {
            let unlocking = std::mem::take(&mut self.unlocking);
            return self.unlock(&unlocking);
        }
        if self.sign_in.is_none() {
            self.sign_in = Some(SignIn::start()?);
        }
        let sign_in = self.sign_in.as_mut().expect("just started");
        match sign_in.password(email, password, self.check.take().as_ref()) {
            Ok(Step::Code) => {
                self.ask = Ask::Code;
                Ok(None)
            }
            Ok(Step::Done) => self.signed_in(password),
            Err(error) if error.is::<WrongPassword>() => {
                self.ask = Ask::Password;
                Err(error)
            }
            Err(error) => self.challenged(error).map(|()| None),
        }
    }

    /// The check Proton wants first, if `error` is one, is asked for. Any other error ends
    /// the sign-in.
    fn challenged(&mut self, error: anyhow::Error) -> anyhow::Result<()> {
        let error = match error.downcast::<HumanCheck>() {
            Ok(check) => {
                self.check = Some(check);
                self.ask = Ask::Human;
                return Ok(());
            }
            Err(error) => error,
        };
        let sent = match error.downcast::<OwnerCheck>() {
            Ok(check) => self.send_code(check),
            Err(error) => Err(error),
        };
        if sent.is_err() {
            *self = Signing::default();
        }
        sent
    }

    /// Has Proton send the owner a code, and asks for it.
    fn send_code(&mut self, check: OwnerCheck) -> anyhow::Result<()> {
        let sent_to = match (&self.session, &self.sign_in) {
            (Some(session), _) => Mailbox::send_code(session, &check)?,
            (None, Some(sign_in)) => sign_in.send_code(&check)?,
            (None, None) => anyhow::bail!(mail::Offline),
        };
        self.owner = Some((check, sent_to));
        self.ask = Ask::Owner;
        Ok(())
    }

    /// The code Proton sent to the owner. A wrong one is spent: another is sent.
    fn owner_code(&mut self, code: &str) -> anyhow::Result<()> {
        let Some((check, _)) = self.owner.clone() else {
            *self = Signing::default();
            anyhow::bail!(mail::Offline);
        };
        let passed = match (&self.session, &self.sign_in) {
            (Some(session), _) => Mailbox::confirm_code(session, &check, code),
            (None, Some(sign_in)) => sign_in.confirm_code(&check, code),
            (None, None) => Err(anyhow::anyhow!(mail::Offline)),
        };
        match passed {
            Ok(passed) => {
                self.owner = None;
                self.check = Some(passed);
                Ok(())
            }
            Err(error) => {
                if error.is::<WrongCode>() {
                    self.send_code(check)?;
                } else if !error.is::<mail::Offline>() {
                    *self = Signing::default();
                }
                Err(error)
            }
        }
    }

    fn signed_in(&mut self, password: &str) -> anyhow::Result<Option<Session>> {
        let Some(sign_in) = self.sign_in.take() else {
            anyhow::bail!(mail::Offline);
        };
        let two = sign_in.two_passwords();
        self.session = Some(sign_in.finish()?);
        if two {
            self.ask = Ask::MailboxPassword;
            return Ok(None);
        }
        self.unlock(password)
    }

    fn unlock(&mut self, password: &str) -> anyhow::Result<Option<Session>> {
        let Some(session) = self.session.clone() else {
            *self = Signing::default();
            anyhow::bail!(mail::Offline);
        };
        let kept: Arc<std::sync::Mutex<Option<Session>>> = Arc::default();
        let keep = kept.clone();
        let keep = move |session: &Session| {
            *keep.lock().unwrap_or_else(|e| e.into_inner()) = Some(session.clone());
            Ok(())
        };
        let check = self.check.take();
        if let Err(error) = Mailbox::unlock_checked("", session, password, check.as_ref(), keep) {
            // Asked for in the form's one field, in place of the mailbox's password.
            if error.is::<HumanCheck>() || error.is::<OwnerCheck>() {
                self.unlocking = password.to_string();
                return self.challenged(error).map(|()| None);
            }
            if error.is::<WrongMailboxPassword>() {
                self.ask = Ask::MailboxPassword;
            } else if self.ask != Ask::MailboxPassword || !error.is::<mail::Offline>() {
                // Not for its password: signed in from the start again.
                *self = Signing::default();
            }
            return Err(error);
        }
        let session = kept.lock().unwrap_or_else(|e| e.into_inner()).take();
        *self = Signing::default();
        session
            .map(Some)
            .ok_or_else(|| anyhow::anyhow!(mail::Offline))
    }
}

/// Why Proton did not let the account in.
fn explain(error: &anyhow::Error, ask: Ask) -> SharedString {
    if ask == Ask::Owner && error.is::<WrongCode>() {
        t!("accounts-proton-wrong-owner-code")
    } else if error.is::<WrongPassword>() {
        t!("accounts-proton-wrong-password")
    } else if error.is::<WrongCode>() {
        t!("accounts-proton-wrong-code")
    } else if error.is::<WrongMailboxPassword>() {
        t!("accounts-proton-wrong-mailbox-password")
    } else if error.is::<NeedsSecurityKey>() {
        t!("accounts-proton-security-key")
    } else {
        error_text(error).into()
    }
}

impl Nimbra {
    /// The form's Continue, when it is Proton's.
    pub(super) fn proton_continue(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        let Some(form) = &mut sheet.proton else {
            return;
        };
        let email = sheet.email.read(cx).text().trim().to_string();
        let password = sheet.password.read(cx).text();
        let second = sheet.second.read(cx).text();
        let missing = if !mail::is_address(&email) {
            Some(t!("accounts-whole-address"))
        } else if sheet.for_account.is_none()
            && let Some(why) = already_here(&self.settings, &email, Kind::Proton)
        {
            Some(why)
        } else if form.ask == Ask::Owner && second.trim().is_empty() {
            Some(t!("accounts-proton-owner-type"))
        } else if form.ask == Ask::Code && second.trim().is_empty() {
            Some(t!("accounts-proton-code-body"))
        } else if password.is_empty() || (form.ask == Ask::MailboxPassword && second.is_empty()) {
            Some(t!("accounts-type-password"))
        } else {
            None
        };
        if let Some(missing) = missing {
            sheet.error = Some(missing.into());
            cx.notify();
            return;
        }
        let mut signing = std::mem::take(&mut form.signing);
        sheet.busy = true;
        sheet.error = None;
        sheet.attempt = next_attempt();
        let attempt = sheet.attempt;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let address = email.clone();
            let (signing, outcome) = cx
                .background_executor()
                .spawn(async move {
                    let outcome = signing.go_on(&address, &password, &second);
                    (signing, outcome)
                })
                .await;
            this.update(cx, |this, cx| {
                this.proton_answered(attempt, email, signing, outcome, cx)
            })
            .ok();
        })
        .detach();
    }

    /// What Proton answered: more to ask for, why not, or a session to keep.
    fn proton_answered(
        &mut self,
        attempt: u64,
        email: String,
        signing: Signing,
        outcome: anyhow::Result<Option<Session>>,
        cx: &mut Context<Self>,
    ) {
        // Closed or left meanwhile: the sign-in goes with it.
        let Some(sheet) = self.account_sheet.as_mut().filter(|s| s.attempt == attempt) else {
            return;
        };
        let Some(form) = &mut sheet.proton else {
            return;
        };
        sheet.busy = false;
        let before = form.ask;
        form.ask = signing.ask;
        form.page = signing.check.as_ref().map(|check| check.url.clone());
        let owner = signing.owner.as_ref();
        form.sent_to = owner.map_or(String::new(), |(_, sent_to)| sent_to.clone());
        form.signing = signing;
        let ask = form.ask;
        if ask != before {
            sheet.second.update(cx, |input, cx| {
                input.set(String::new(), 0, cx);
                input.set_secret(ask == Ask::MailboxPassword);
            });
        }
        match outcome {
            Ok(Some(session)) => {
                let for_account = sheet.for_account.clone();
                if let Err(error) = self.keep_proton_account(for_account, email, session, cx)
                    && let Some(sheet) = &mut self.account_sheet
                {
                    sheet.error = Some(error.into());
                }
            }
            outcome => {
                if let Err(error) = outcome {
                    sheet.error = Some(self::explain(&error, ask).into());
                }
                let focus = if ask == Ask::Human {
                    // Its button opens the page: not opened unasked.
                    Some(sheet.how.clone())
                } else {
                    let input = if ask.second() {
                        sheet.second.clone()
                    } else {
                        sheet.password.clone()
                    };
                    sheet.retype(&input, &mut self.pending_focus, cx);
                    None
                };
                if let Some(focus) = focus {
                    self.account_sheet_focus(focus);
                }
            }
        }
        cx.notify();
    }

    /// Keeps a Proton account: its session in the keychain first (off the main thread, the
    /// sheet busy meanwhile), then the account, shown. Why not, if it is not.
    fn keep_proton_account(
        &mut self,
        for_account: Option<String>,
        email: String,
        session: Session,
        cx: &mut Context<Self>,
    ) -> Result<(), SharedString> {
        // Added again while it is off: a new sign-in to that one, which turns it on.
        let for_account = for_account.or_else(|| back_on(&self.settings, &email, Kind::Proton));
        let new = for_account.is_none();
        let id = match for_account {
            Some(id) => id,
            None => mail::new_account_id().map_err(|error| error_text(&error))?,
        };
        let Some(sheet) = &mut self.account_sheet else {
            return Ok(());
        };
        sheet.busy = true;
        sheet.attempt = next_attempt();
        let attempt = sheet.attempt;
        cx.spawn(async move |this, cx| {
            let key = id.clone();
            let saved = cx
                .background_executor()
                .spawn(async move { nimbra_core::proton::store_session(&key, &session) })
                .await;
            this.update(cx, |this, cx| {
                // Closed or started again meanwhile: nothing is kept.
                let Some(sheet) = this.account_sheet.as_mut().filter(|s| s.attempt == attempt)
                else {
                    if new && saved.is_ok() {
                        std::thread::spawn(move || nimbra_core::proton::forget_session(&id));
                    }
                    return;
                };
                match saved {
                    Ok(()) => this.proton_account_kept(id, email, cx),
                    Err(error) => {
                        sheet.busy = false;
                        sheet.error = Some(error_text(&error).into());
                        cx.notify();
                    }
                }
            })
            .ok();
        })
        .detach();
        Ok(())
    }

    fn proton_account_kept(&mut self, id: String, email: String, cx: &mut Context<Self>) {
        let listed = self.settings.accounts.iter().find(|a| a.id == id).cloned();
        let account = listed.unwrap_or_else(|| {
            let account = AccountRef {
                mailboxes: Default::default(),
                shared_mailboxes: Vec::new(),
                // Added in the Space shown.
                space: self.shown_space(),
                nickname: String::new(),
                color: None,
                id: id.clone(),
                email,
                name: String::new(),
                servers: None,
                oauth: None,
                aliases: Vec::new(),
                jmap: None,
                proton: true,
                own: Default::default(),
            };
            self.settings.accounts.push(account.clone());
            self.settings
                .add_sent_with_signature(&id, &t!("settings-signature-sent-with"));
            self.start_first_sync(&id, cx);
            account
        });
        nimbra_core::accounts::turn_on(&mut self.settings, &id);
        self.settings.active = id.clone();
        self.save_settings(cx);
        self.close_account_sheet(cx);
        // A connection with the session before goes, shown or not.
        self.others.remove(&id);
        self.reset_account(id, cx);
        self.connection = nimbra_core::accounts::proton_connection(&account);
        self.status = Status::Loading;
        self.open_store(cx);
        cx.notify();
    }

    /// What Proton asks for now, over the fields.
    pub(super) fn proton_lede(
        &self,
        t: &Theme,
        form: &Form,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let sheet = self.account_sheet.as_ref()?;
        let (title, body) = match form.ask {
            // Signing in again: which account it is for.
            Ask::Password if sheet.for_account.is_some() => (
                sheet.email.read(cx).text().into(),
                t!("accounts-proton-body"),
            ),
            Ask::Password => (t!("accounts-proton-title"), t!("accounts-proton-body")),
            Ask::Human => (
                t!("accounts-proton-human-title"),
                t!("accounts-proton-human-body"),
            ),
            Ask::Owner => (
                t!("accounts-proton-owner-title"),
                if form.sent_to.is_empty() {
                    t!("accounts-proton-owner-type")
                } else {
                    t!("accounts-proton-owner-body", to = form.sent_to.as_str())
                },
            ),
            Ask::Code => (
                t!("accounts-proton-code-title"),
                t!("accounts-proton-code-body"),
            ),
            Ask::MailboxPassword => (
                t!("accounts-proton-mailbox-title"),
                t!("accounts-proton-mailbox-body"),
            ),
        };
        let page = form.page.clone().filter(|_| form.ask == Ask::Human);
        let action = page.map(|page| {
            link_button(
                t,
                "account-proton-captcha",
                t!("accounts-proton-human-open"),
                page,
                &sheet.how,
                cx,
            )
        });
        Some(key_callout(t, &title, &body, action))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::a11y_tests::{A11yTree, launched_accessible, redraw};

    fn opened(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> u64 {
        nimbra.update(cx, |n, cx| {
            n.open_account_sheet(None, cx);
            n.choose_account(Choice::Proton, cx);
            let sheet = n.account_sheet.as_mut().expect("the sheet");
            for (input, text) in [(&sheet.email, "me@proton.me"), (&sheet.password, "secret")] {
                input.update(cx, |input, cx| input.set(text.into(), usize::MAX, cx));
            }
            sheet.busy = true;
            sheet.attempt = next_attempt();
            sheet.attempt
        })
    }

    fn answer(
        nimbra: &Entity<Nimbra>,
        cx: &mut gpui::VisualTestContext,
        attempt: u64,
        ask: Ask,
        outcome: anyhow::Result<Option<Session>>,
    ) {
        let mut signing = Signing::default();
        signing.ask = ask;
        nimbra.update(cx, |n, cx| {
            n.proton_answered(attempt, "me@proton.me".into(), signing, outcome, cx)
        });
        redraw(cx);
    }

    #[test]
    fn the_form_asks_for_the_code_and_the_mailbox_password_in_place_of_the_first_fields() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched_accessible(&mut app);
        let attempt = opened(&nimbra, cx);
        redraw(cx);
        let tree = A11yTree::of(cx);
        tree.expect("Dialog", "Proton Mail");
        tree.expect("TextInput", &t!("accounts-email"));
        assert!(
            tree.find("TextInput", &t!("accounts-proton-code"))
                .is_none()
        );
        answer(&nimbra, cx, attempt, Ask::Owner, Ok(None));
        let tree = A11yTree::of(cx);
        tree.expect("TextInput", &t!("accounts-proton-code"));
        answer(&nimbra, cx, attempt, Ask::Owner, Err(WrongCode.into()));
        let tree = A11yTree::of(cx);
        tree.expect("Alert", &t!("accounts-proton-wrong-owner-code"));
        answer(&nimbra, cx, attempt, Ask::Code, Ok(None));
        let tree = A11yTree::of(cx);
        tree.expect("TextInput", &t!("accounts-proton-code"));
        assert!(tree.find("TextInput", &t!("accounts-email")).is_none());
        answer(&nimbra, cx, attempt, Ask::Code, Err(WrongCode.into()));
        let tree = A11yTree::of(cx);
        tree.expect("Alert", &t!("accounts-proton-wrong-code"));
        answer(&nimbra, cx, attempt, Ask::MailboxPassword, Ok(None));
        let tree = A11yTree::of(cx);
        tree.expect("PasswordInput", &t!("accounts-proton-mailbox"));
    }

    #[test]
    fn an_answer_after_the_form_is_left_changes_nothing() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched_accessible(&mut app);
        let attempt = opened(&nimbra, cx);
        nimbra.update(cx, |n, cx| n.back_to_account_choices(cx));
        answer(&nimbra, cx, attempt, Ask::Human, Ok(None));
        nimbra.read_with(cx, |n, cx| {
            let sheet = n.account_sheet.as_ref().expect("the sheet");
            assert!(sheet.choosing && sheet.proton.is_none() && !sheet.busy);
            assert!(sheet.password.read(cx).text().is_empty());
        });
    }

    #[test]
    fn an_account_is_kept_as_protons_and_signing_in_again_keeps_its_address() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched_accessible(&mut app);
        opened(&nimbra, cx);
        let id = mail::new_account_id().expect("an account id");
        nimbra.update(cx, |n, cx| {
            n.proton_account_kept(id.clone(), "me@proton.me".into(), cx);
            assert_eq!(n.kind_of(&id), Some(Kind::Proton));
            assert!(n.account_sheet.is_none() && n.has_folders(&id));
            let count = n.settings.accounts.len();
            assert!(already_here(&n.settings, "me@proton.me", Kind::Proton).is_some());

            n.open_account_sheet(Some(id.clone()), cx);
            let sheet = n.account_sheet.as_ref().expect("the sheet");
            assert!(sheet.proton.is_some() && !sheet.asks_email());
            n.proton_account_kept(id.clone(), "other@proton.me".into(), cx);
            assert_eq!(n.settings.accounts.len(), count);
            assert_eq!(n.email_of(&id).as_deref(), Some("me@proton.me"));
        });
    }
}
