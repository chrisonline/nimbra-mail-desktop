//! Adding an account with a password (Zoho, iCloud, a company's own server, or Gmail with
//! an app password): the sheet that asks for the address and password, finds the servers,
//! checks that both take the password, and only then keeps the account. The same sheet asks
//! for the password again when a server stops taking it. Microsoft accounts (Outlook.com,
//! Microsoft 365) sign in with Microsoft in the browser instead, from its card or when the
//! address is found to be one; so does Google, from its card or for a Google address with
//! no password typed. Fastmail, and any server with JMAP, signs in with an API token in
//! the same form: once the address is typed (it leaves its field) and found to have JMAP,
//! the password field takes a token instead, with "Use a password instead" to go on over
//! IMAP. A new account starts at the cards (Google, Microsoft, another address); the
//! forms are behind them. Proton Mail has a card and a form of its own (`proton`).

use super::*;
use crate::discover::Found;
use crate::imap_mail::Credential;
use crate::mail::AppPasswordProvider;
use crate::servers::{Secret, Security, Server, Servers};
use crate::settings::{AccountRef, Settings};
use crate::ui::{error_callout, warning_callout};
use gpui::{Role, Toggled};
use nimbra_core::accounts::Kind;

#[path = "add_account/convert.rs"]
mod convert;
#[path = "add_account/foreign.rs"]
mod foreign;
#[path = "add_account/jmap_url.rs"]
mod jmap_url;
#[path = "add_account/proton.rs"]
mod proton;
pub(super) use convert::{finish_interrupted_switch, upgrade_domain};
use jmap_url::{FASTMAIL_SESSION, JmapUrlError, normalize_jmap_url};

fn next_attempt() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// Proton Mail's envelope, `size` wide: a PNG made from `assets/proton.svg`
/// (`rsvg-convert -w 64 assets/proton.svg -o assets/proton.png`), as `GOOGLE_LOGO` is.
pub(crate) fn proton_logo(size: f32) -> gpui::Img {
    static LOGO: std::sync::LazyLock<Arc<gpui::Image>> =
        std::sync::LazyLock::new(|| crate::ui::png(include_bytes!("../assets/proton.png")));
    gpui::img(LOGO.clone()).w(dp(size)).h(dp(size * 52. / 64.))
}

/// Google’s "G", in its colours, for the Add account cards. A PNG made from
/// `assets/google.svg` (`rsvg-convert -h 64 assets/google.svg -o assets/google.png`): GPUI
/// draws an SVG image with its red and blue swapped.
pub(super) static GOOGLE_LOGO: std::sync::LazyLock<Arc<gpui::Image>> =
    std::sync::LazyLock::new(|| {
        Arc::new(gpui::Image::from_bytes(
            gpui::ImageFormat::Png,
            include_bytes!("../assets/google.png").to_vec(),
        ))
    });

/// Whether a new Gmail account signs in with Google in the browser. Off while Google
/// reviews Nimbra: until then Google lets at most 100 people ever grant it access, and
/// that cap is nearly used up, so new Gmail accounts are added with an app password
/// instead (`docs/accounts.md`, Gmail while Google reviews Nimbra). Accounts that signed
/// in with Google before keep doing so, and can still choose it. Turn it on once Google
/// has verified Nimbra.
pub(super) const GOOGLE_SIGN_IN_FOR_NEW: bool = false;

/// The narrowest a server's host field gets before its port and security wrap under it.
const SERVER_HOST_MIN_W: f32 = 180.;

/// What Proton's card and form are called.
const PROTON: &str = "Proton Mail";

/// Fastmail's page for making an API token.
const FASTMAIL_TOKENS: &str = "https://app.fastmail.com/settings/security/tokens";

/// The API token field's hint.
fn token_hint() -> SharedString {
    t!("accounts-token-hint")
}

/// The secret field's hint for a JMAP server other than Fastmail's.
fn secret_hint() -> SharedString {
    t!("accounts-secret-hint")
}

/// The open Add account sheet.
pub(super) struct AccountSheet {
    /// Asking again for an account that is already here (its password stopped working).
    pub(super) for_account: Option<String>,
    /// Shown in the Settings window (Accounts) rather than over the main window.
    pub(super) in_settings: bool,
    /// The first-run screen's: its cards are on that screen, and the sheet comes up over
    /// it only for a form.
    pub(super) on_welcome: bool,
    /// The field to put the keyboard in, for the window it is shown in to take.
    pub(super) focus: Option<FocusHandle>,
    /// The first step, for a new account: Google, Microsoft or another address, as cards.
    /// Another address shows the form, with Back.
    choosing: bool,
    /// The cards' Tab stops (Google, Microsoft, another address, Proton).
    choices: [FocusHandle; 4],
    /// The form is for Gmail with an app password (the Google card, while Google's own
    /// sign-in is closed to new accounts).
    gmail: bool,
    /// The form is for a JMAP account: an address found to have JMAP, or signing in again to
    /// a JMAP account. Fastmail's takes an API token in the password field; any other
    /// server's takes the password, or an API key where the server makes them.
    jmap: bool,
    conversion: Option<convert::Conversion>,
    /// The form is Proton's, and what it asks for.
    proton: Option<proton::Form>,
    /// What Proton asks for after the password: a code, or the mailbox's own password.
    second: Entity<TextInput>,
    /// The JMAP form is Fastmail's: its title, the button to its page for a token, and a
    /// token, not a password. Kept after "Use a password instead", for the link back.
    fastmail: bool,
    /// The address last asked about for JMAP (lowercased), so leaving the field again
    /// with the same one asks no more.
    looked_up: Option<String>,
    /// The JMAP server found for an address (lowercased email, discovered session), kept so
    /// Continue does not discover twice and manual mode can pre-fill its URL.
    discovered_jmap: Option<(String, crate::jmap::Discovered)>,
    /// The address whose JMAP server was turned down for a password ("Use a password
    /// instead"): it stays on the password form.
    chose_password: Option<String>,
    /// The JMAP server of another organization the user agreed to (`foreign`), and the
    /// address (lowercased) it is for.
    agreed: Option<(String, String)>,
    email: Entity<TextInput>,
    password: Entity<TextInput>,
    /// The server fields are shown: nothing was found, the ones found did not work, or the
    /// user chose manual setup.
    manual: bool,
    /// The protocol switch (IMAP / JMAP) in manual setup: a Tab stop before the server fields.
    protocol: FocusHandle,
    /// When the manual protocol switch last changed, and how many times (for its sliding pill).
    protocol_slid: (Option<std::time::Instant>, u64),
    /// Manual JMAP server URL (or host name, normalized to `/.well-known/jmap`).
    jmap_url: Entity<TextInput>,
    username: Entity<TextInput>,
    imap_host: Entity<TextInput>,
    imap_port: Entity<TextInput>,
    imap_security: Security,
    smtp_host: Entity<TextInput>,
    smtp_port: Entity<TextInput>,
    smtp_security: Security,
    /// The outgoing server signs in with its own user name and password
    /// (`Server::username`), typed in the two fields this shows.
    smtp_login: bool,
    /// The security switches' stops (incoming, outgoing), each after its port.
    security: [FocusHandle; 2],
    /// The switch for `smtp_login`: a Tab stop after the outgoing server.
    smtp_login_switch: FocusHandle,
    smtp_username: Entity<TextInput>,
    smtp_password: Entity<TextInput>,
    /// The certificates the user trusted for servers on this computer (incoming,
    /// outgoing), by fingerprint: `Server::certificate`.
    certificates: (Option<String>, Option<String>),
    /// Finding servers or checking the password.
    busy: bool,
    /// The security switches (incoming, outgoing): when each last changed, and how many
    /// times, so the highlight slides once per change.
    slid: [(Option<std::time::Instant>, u64); 2],
    /// Waiting for Microsoft's sign-in in the browser (with `busy`).
    microsoft: bool,
    error: Option<Problem>,
    /// The button that opens the page for making an app password: a Tab stop.
    how: FocusHandle,
    /// The Gmail callout's "Step by step" link to the help page: a Tab stop after `how`.
    steps: FocusHandle,
    /// The link under the form (Use a password instead, Use Google sign-in): the last Tab
    /// stop, when it shows.
    other_way: FocusHandle,
    /// Cancel, Help and Add: Tab stops in Settings, as its own buttons are (over the main
    /// window, Return in a field adds and Escape cancels).
    buttons: [FocusHandle; 3],
    /// Tells a finished check apart from one for an older attempt.
    attempt: u64,
    _subscriptions: Vec<gpui::Subscription>,
}

impl Nimbra {
    /// Opens the sheet over the main window: empty for a new account, or for `account`'s
    /// password.
    pub(super) fn open_account_sheet(
        &mut self,
        for_account: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.open_account_form(for_account, false, cx);
    }

    /// The sheet is open over the main window (not in Settings, nor the first-run
    /// screen's cards on that screen).
    pub(super) fn account_sheet_over_main(&self) -> bool {
        self.account_sheet
            .as_ref()
            .is_some_and(|s| !s.in_settings && !(s.on_welcome && s.choosing))
    }

    /// The first-run screen (signed out, no account yet) shows the providers' cards itself:
    /// they are an Add account sheet's, kept while that screen is up. Called as the main
    /// window draws.
    pub(super) fn keep_welcome_choices(&mut self, cx: &mut Context<Self>) {
        // An empty Space shows them too: an account added there joins it.
        let welcome = (self.status == Status::SignedOut && self.settings.accounts.is_empty())
            || self.in_empty_space();
        match &self.account_sheet {
            None if welcome => {
                // An empty Space's cards sit in the pane: the keyboard stays where it was.
                let kept = self.in_empty_space().then(|| self.pending_focus.clone());
                self.open_account_form(None, false, cx);
                if let Some(kept) = kept {
                    self.pending_focus = kept;
                }
                if let Some(sheet) = &mut self.account_sheet {
                    sheet.on_welcome = true;
                }
            }
            // A form opened over it some other way (Stuck on Google's page?): Back leads
            // to the screen's cards.
            Some(sheet)
                if welcome
                    && !sheet.on_welcome
                    && !sheet.in_settings
                    && sheet.for_account.is_none() =>
            {
                if let Some(sheet) = &mut self.account_sheet {
                    sheet.on_welcome = true;
                }
            }
            // Past the first run (an account came in): the cards go with the screen.
            Some(sheet) if sheet.on_welcome && sheet.choosing && !welcome => {
                self.account_sheet = None;
            }
            _ => {}
        }
    }

    /// The first-run screen's cards, and whatever is happening with them (Microsoft's
    /// sign-in, or what went wrong).
    pub(super) fn welcome_choices(
        &self,
        t: &Theme,
        width: f32,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        self.account_sheet.as_ref().filter(|s| s.on_welcome)?;
        Some(
            div()
                // As wide as there is room for, up to 560 (a narrow tile's whole width).
                .w(dp(width))
                .flex()
                .flex_col()
                .gap(dp(14.))
                .child(self.account_choice_cards(t, t.raised, cx))
                .child(
                    div()
                        .flex()
                        .justify_center()
                        .items_center()
                        .gap(dp(6.))
                        .child(icon("lock", 12., t.text3))
                        .child(
                            meta(t!("accounts-private"), t.text3)
                                .id("account-private")
                                .role(Role::Paragraph)
                                .aria_label(t!("accounts-private")),
                        ),
                )
                .into_any_element(),
        )
    }

    /// The form shown in Settings, if it is, and the field to focus there (once).
    pub(super) fn account_form_in_settings(&mut self) -> Option<Option<FocusHandle>> {
        self.account_sheet
            .as_mut()
            .filter(|s| s.in_settings)
            .map(|s| s.focus.take())
    }

    /// Opens the form in the Settings window's Accounts section.
    pub(super) fn open_account_form_in_settings(&mut self, cx: &mut Context<Self>) {
        self.open_account_form(None, true, cx);
    }

    /// Opens the form for an existing account in the Settings window's Accounts section:
    /// a JMAP account's new API token, or an account's servers and password.
    pub(super) fn open_token_form_in_settings(&mut self, account: String, cx: &mut Context<Self>) {
        self.open_account_form(Some(account), true, cx);
    }

    fn open_account_form(
        &mut self,
        for_account: Option<String>,
        in_settings: bool,
        cx: &mut Context<Self>,
    ) {
        self.menu = None;
        let t = self.theme();
        // Stops in a window's Tab order: in Settings, Tab moves on through the window's, as
        // on every page there; over the main window the sheet keeps its own.
        let field = |cx: &mut Context<Self>, hint: &str| {
            cx.new(|cx| {
                let mut input = TextInput::new(cx, hint, t.faint, t.violet);
                if in_settings {
                    input.tab_moves_focus();
                } else {
                    input.make_tab_stop();
                }
                input
            })
        };
        let email = field(cx, "you@example.com");
        let password = field(cx, &t!("accounts-password-hint"));
        password.update(cx, |input, _| input.set_secret(true));
        let username = field(cx, &t!("accounts-username-hint"));
        let jmap_url = field(cx, "https://mail.example.com/.well-known/jmap");
        let imap_host = field(cx, "imap.example.com");
        let imap_port = field(cx, "993");
        let smtp_host = field(cx, "smtp.example.com");
        let smtp_port = field(cx, "465");
        let smtp_username = field(cx, "");
        let second = field(cx, "");
        let smtp_password = field(cx, &t!("accounts-password-hint"));
        smtp_password.update(cx, |input, _| input.set_secret(true));
        let mut smtp_login = false;
        let mut manual = false;
        let mut security = (Security::Tls, Security::Tls);
        let mut certificates = (None, None);
        let (mut jmap, mut fastmail) = (false, false);
        let mut proton = None;
        if let Some(account) = for_account
            .as_deref()
            .and_then(|id| self.settings.accounts.iter().find(|a| a.id == id))
        {
            let address = account.email.clone();
            email.update(cx, |input, cx| input.set(address, usize::MAX, cx));
            if account.kind() == Kind::Proton {
                proton = Some(proton::Form::default());
            }
            if let Some(server) = &account.jmap {
                (jmap, fastmail) = (true, server.is_fastmail());
                let hint = if fastmail {
                    token_hint()
                } else {
                    secret_hint()
                };
                password.update(cx, |input, cx| input.set_placeholder(&hint, cx));
            }
            if let Some(servers) = &account.servers {
                manual = true;
                security = (servers.imap.security, servers.smtp.security);
                certificates = (
                    servers.imap.certificate.clone(),
                    servers.smtp.certificate.clone(),
                );
                // Its own password is typed again, as the account's is.
                if let Some(name) = &servers.smtp.username {
                    smtp_login = true;
                    smtp_username.update(cx, |input, cx| input.set(name.clone(), usize::MAX, cx));
                }
                for (input, text) in [
                    (&username, servers.username.clone()),
                    (&imap_host, servers.imap.host.clone()),
                    (&imap_port, servers.imap.port.to_string()),
                    (&smtp_host, servers.smtp.host.clone()),
                    (&smtp_port, servers.smtp.port.to_string()),
                ] {
                    input.update(cx, |input, cx| input.set(text, usize::MAX, cx));
                }
            }
        }
        let enter = |this: &mut Self,
                     input: Entity<TextInput>,
                     event: &InputEvent,
                     cx: &mut Context<Self>| {
            match event {
                InputEvent::Enter => this.account_sheet_continue(cx),
                InputEvent::Tab => {
                    let from = input.read(cx).focus_handle(cx);
                    this.account_sheet_tab(&from, false, cx)
                }
                InputEvent::BackTab => {
                    let from = input.read(cx).focus_handle(cx);
                    this.account_sheet_tab(&from, true, cx)
                }
                InputEvent::Changed => this.account_sheet_edited(cx),
                InputEvent::Blur => {
                    let email = this
                        .account_sheet
                        .as_ref()
                        .is_some_and(|sheet| sheet.email == input);
                    if email {
                        this.look_up_jmap(cx);
                    }
                }
                _ => {}
            }
        };
        let subscriptions = [
            &email,
            &password,
            &jmap_url,
            &username,
            &imap_host,
            &imap_port,
            &smtp_host,
            &smtp_port,
            &smtp_username,
            &smtp_password,
            &second,
        ]
        .into_iter()
        .map(|input| cx.subscribe(input, enter))
        .collect();
        let choices = [
            cx.focus_handle().tab_stop(true),
            cx.focus_handle().tab_stop(true),
            cx.focus_handle().tab_stop(true),
            cx.focus_handle().tab_stop(true),
        ];
        // A new account starts at the cards, the first of them taking the keyboard.
        let choosing = for_account.is_none();
        let focus = if for_account.is_some() {
            password.read(cx).focus_handle(cx)
        } else {
            choices[0].clone()
        };
        if !in_settings {
            self.pending_focus = Some(focus.clone());
        }
        self.account_sheet = Some(AccountSheet {
            for_account,
            in_settings,
            on_welcome: false,
            focus: in_settings.then_some(focus),
            choosing,
            choices,
            gmail: false,
            jmap,
            conversion: None,
            proton,
            second,
            fastmail,
            looked_up: None,
            discovered_jmap: None,
            chose_password: None,
            agreed: None,
            email,
            password,
            manual,
            protocol: cx.focus_handle().tab_stop(true),
            protocol_slid: (None, 0),
            jmap_url,
            username,
            imap_host,
            imap_port,
            imap_security: security.0,
            smtp_host,
            smtp_port,
            smtp_security: security.1,
            smtp_login,
            security: [
                cx.focus_handle().tab_stop(true),
                cx.focus_handle().tab_stop(true),
            ],
            smtp_login_switch: cx.focus_handle().tab_stop(true),
            smtp_username,
            smtp_password,
            certificates,
            busy: false,
            slid: [(None, 0); 2],
            microsoft: false,
            error: None,
            how: cx.focus_handle().tab_stop(true),
            steps: cx.focus_handle().tab_stop(true),
            other_way: cx.focus_handle().tab_stop(true),
            buttons: [
                cx.focus_handle().tab_stop(true),
                cx.focus_handle().tab_stop(true),
                cx.focus_handle().tab_stop(true),
            ],
            attempt: 0,
            _subscriptions: subscriptions,
        });
        cx.notify();
    }

    /// Shows the server fields with an example filled in (screenshots).
    pub(super) fn show_account_servers(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        sheet.email.update(cx, |input, cx| {
            input.set("ana@example.com".into(), usize::MAX, cx)
        });
        sheet.password.update(cx, |input, cx| {
            input.set("app-password".into(), usize::MAX, cx)
        });
        fill(sheet, &guess("ana@example.com"), cx);
        sheet.manual = true;
        sheet.choosing = false;
        sheet.error = Some(t!("accounts-servers-not-found").into());
        cx.notify();
    }

    /// Tab over the main window: the keyboard goes round the cards, or round the form's
    /// fields shown, then its links when they are shown (from the last, back to the first).
    /// In Settings it goes on through the window's own order, as on every page there.
    fn account_sheet_tab(&mut self, from: &FocusHandle, back: bool, cx: &mut Context<Self>) {
        let footer = self.footer_link_shown();
        let choices = self.account_choices();
        let Some(sheet) = &self.account_sheet else {
            return;
        };
        if sheet.in_settings {
            cx.propagate();
            return;
        }
        let order = if sheet.choosing {
            sheet.card_order(&choices)
        } else {
            sheet.form_order(footer, cx)
        };
        self.account_sheet_step(&order, from, back, cx);
    }

    /// The stop after `from` in `order` (`back`: the one before), round from the last to
    /// the first, takes the keyboard.
    fn account_sheet_step(
        &mut self,
        order: &[FocusHandle],
        from: &FocusHandle,
        back: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(at) = order.iter().position(|focus| focus == from) else {
            return;
        };
        let step = if back { order.len() - 1 } else { 1 };
        // Its ring shows, as Settings' do, until a click.
        crate::ui::set_keyboard_focus(true);
        self.account_sheet_focus(order[(at + step) % order.len()].clone());
        cx.notify();
    }

    /// Typing while the form is checked: the answer would be for what was there before, so
    /// it is dropped and the form can be sent again.
    fn account_sheet_edited(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        // Proton's sign-in goes on with what it was given.
        if sheet.busy && !sheet.microsoft && sheet.proton.is_none() {
            sheet.busy = false;
            sheet.attempt = next_attempt();
            cx.notify();
        }
    }

    pub(super) fn close_account_sheet(&mut self, cx: &mut Context<Self>) {
        if self.conversion_pending {
            self.save_settings(cx);
        }
        let in_settings = self
            .account_sheet
            .take()
            .is_some_and(|sheet| sheet.in_settings);
        if !in_settings {
            self.pending_focus = Some(self.focus.clone());
        }
        cx.notify();
    }

    /// Continue: finds the servers (unless they are typed in), checks the password with
    /// both, and keeps the account.
    /// The certificate fix shown is picked: the server's name put in its field, or its
    /// certificate trusted, and the account checked again. A name of someone else's is only
    /// put in its field (or, for JMAP, kept), its warning left to read: Continue is for the
    /// user to press.
    fn apply_certificate_fix(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        let Some(fix) = sheet.error.as_mut().and_then(|error| error.fix.take()) else {
            return;
        };
        match fix {
            CertificateFix::UseHost { incoming, host } => {
                let field = if incoming {
                    &sheet.imap_host
                } else {
                    &sheet.smtp_host
                };
                field.update(cx, |input, cx| input.set(host, usize::MAX, cx));
            }
            CertificateFix::UseForeignHost { incoming, host, .. } => {
                let field = if incoming {
                    &sheet.imap_host
                } else {
                    &sheet.smtp_host
                };
                field.update(cx, |input, cx| input.set(host, usize::MAX, cx));
                cx.notify();
                return;
            }
            CertificateFix::UseForeignJmap { host, .. } => {
                let address = sheet.email.read(cx).text().trim().to_lowercase();
                sheet.agreed = Some((address, host));
                cx.notify();
                return;
            }
            CertificateFix::Trust {
                incoming,
                fingerprint,
                ..
            } => {
                if incoming {
                    sheet.certificates.0 = Some(fingerprint);
                } else {
                    sheet.certificates.1 = Some(fingerprint);
                }
            }
        }
        sheet.error = None;
        self.account_sheet_continue(cx);
    }

    fn account_sheet_continue(&mut self, cx: &mut Context<Self>) {
        // Signing in again to a JMAP account: its session, as it was found when it was added.
        let session = self
            .account_sheet
            .as_ref()
            .and_then(|sheet| sheet.jmap_session(&self.settings.accounts));
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        if sheet.busy {
            return;
        }
        if sheet.proton.is_some() {
            self.proton_continue(cx);
            return;
        }
        let email = sheet.email.read(cx).text().trim().to_string();
        let password = sheet.password.read(cx).text();
        if !mail::is_address(&email) {
            sheet.error = Some(t!("accounts-whole-address").into());
            cx.notify();
            return;
        }
        let kind = if sheet.jmap { Kind::Jmap } else { Kind::Imap };
        if sheet.for_account.is_none()
            && let Some(why) = already_here(&self.settings, &email, kind)
        {
            sheet.error = Some(why.into());
            cx.notify();
            return;
        }
        if sheet.jmap {
            let token = password;
            let (session, fastmail) =
                if sheet.manual && sheet.for_account.is_none() && sheet.conversion.is_none() {
                    let session_url = match normalize_jmap_url(&sheet.jmap_url.read(cx).text()) {
                        Ok(url) => url,
                        Err(error) => {
                            sheet.error = Some(
                                match error {
                                    JmapUrlError::Empty => t!("accounts-jmap-server-missing"),
                                    JmapUrlError::NotHttps => t!("accounts-jmap-server-https"),
                                    JmapUrlError::Invalid => t!("accounts-jmap-server-invalid"),
                                }
                                .into(),
                            );
                            let input = sheet.jmap_url.clone();
                            sheet.retype(&input, &mut self.pending_focus, cx);
                            cx.notify();
                            return;
                        }
                    };
                    let typed_user = sheet.username.read(cx).text().trim().to_string();
                    let login = (!typed_user.is_empty()
                        && !typed_user.eq_ignore_ascii_case(&email))
                    .then_some(typed_user);
                    let fastmail = session_url == FASTMAIL_SESSION && login.is_none();
                    (Some((session_url, login)), fastmail)
                } else {
                    let discovered = sheet
                        .discovered_jmap
                        .as_ref()
                        .filter(|(addr, _)| addr == &email.to_lowercase())
                        .map(|(_, found)| (found.session_url.clone(), None));
                    (session.or(discovered), sheet.fastmail)
                };
            if token.trim().is_empty() {
                sheet.error = Some(
                    if fastmail {
                        t!("accounts-paste-token")
                    } else {
                        t!("accounts-type-password")
                    }
                    .into(),
                );
                sheet.retype_password(&mut self.pending_focus, cx);
                cx.notify();
                return;
            }
            let agreed = sheet.agreed_host(&email);
            if let Some(conversion) = &sheet.conversion
                && let Some(host) = foreign::unagreed_host(
                    crate::jmap::foreign_host(&conversion.server.session_url, &email),
                    agreed.as_deref(),
                )
            {
                sheet.error = Some(foreign::problem(&email, host));
                cx.notify();
                return;
            }
            // A server of another organization gets nothing before the user agreed to it by
            // name: one found for the address, and one in the manual field, typed or filled
            // in from what was found.
            let foreign = if sheet.for_account.is_some() || sheet.conversion.is_some() {
                None
            } else if sheet.manual {
                session
                    .as_ref()
                    .and_then(|(url, _)| crate::jmap::foreign_host(url, &email))
            } else {
                sheet
                    .discovered_jmap
                    .as_ref()
                    .filter(|(addr, _)| addr == &email.to_lowercase())
                    .and_then(|(_, found)| found.foreign.clone())
            };
            if let Some(host) = foreign::unagreed_host(foreign, agreed.as_deref()) {
                sheet.error = Some(foreign::problem(&email, host));
                cx.notify();
                return;
            }
            sheet.busy = true;
            sheet.microsoft = false;
            sheet.error = None;
            sheet.attempt = next_attempt();
            let attempt = sheet.attempt;
            cx.notify();
            cx.spawn(async move |this, cx| {
                let address = email.clone();
                let outcome = cx
                    .background_executor()
                    .spawn(async move {
                        check_jmap(&address, session, agreed.as_deref(), fastmail, &token)
                    })
                    .await;
                this.update(cx, |this, cx| {
                    this.jmap_checked(attempt, email, outcome, cx)
                })
                .ok();
            })
            .detach();
            return;
        }
        // Without a password, what the address is decides (Google and Microsoft sign in
        // in the browser, and an address with JMAP takes an API token); typed servers
        // always need one.
        let chose_password = sheet.chose_password.as_deref() == Some(&email.to_lowercase());
        if password.is_empty() && (sheet.manual || chose_password) {
            sheet.error = Some(t!("accounts-type-password").into());
            sheet.retype_password(&mut self.pending_focus, cx);
            cx.notify();
            return;
        }
        let typed = if sheet.manual {
            match typed_servers(sheet, cx) {
                Ok(servers) => Some(servers),
                Err(error) => {
                    sheet.error = Some(error_text(&error).into());
                    cx.notify();
                    return;
                }
            }
        } else {
            None
        };
        let smtp_password = sheet.smtp_password.read(cx).text();
        sheet.busy = true;
        sheet.microsoft = false;
        sheet.error = None;
        sheet.attempt = next_attempt();
        let attempt = sheet.attempt;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let address = email.clone();
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    find_and_check(&address, &password, &smtp_password, typed, !chose_password)
                })
                .await;
            this.update(cx, |this, cx| {
                this.account_checked(attempt, email, outcome, cx)
            })
            .ok();
        })
        .detach();
    }

    fn account_checked(
        &mut self,
        attempt: u64,
        email: String,
        outcome: Checked,
        cx: &mut Context<Self>,
    ) {
        let Some(sheet) = self.account_sheet.as_mut().filter(|s| s.attempt == attempt) else {
            return;
        };
        sheet.busy = false;
        match outcome {
            Checked::Google => {
                match google_without_password(GOOGLE_SIGN_IN_FOR_NEW, self.config.is_some()) {
                    Ok(()) => {
                        self.close_account_sheet(cx);
                        self.add_google_account(cx);
                    }
                    Err(problem) => {
                        sheet.error = Some(problem);
                        sheet.retype_password(&mut self.pending_focus, cx);
                        cx.notify();
                    }
                }
            }
            Checked::Jmap(found) => {
                let fastmail = found.fastmail;
                sheet.discovered_jmap = Some((email.to_lowercase(), found));
                sheet.use_jmap(fastmail, cx);
                // A password typed for a server that takes one goes on over JMAP at once.
                if !fastmail && !sheet.password.read(cx).text().is_empty() {
                    self.account_sheet_continue(cx);
                    return;
                }
                sheet.retype_password(&mut self.pending_focus, cx);
                cx.notify();
            }
            Checked::NoPassword => {
                sheet.error = Some(t!("accounts-type-password").into());
                sheet.retype_password(&mut self.pending_focus, cx);
                cx.notify();
            }
            Checked::OAuth("Microsoft") if self.microsoft.is_some() => {
                self.continue_with_microsoft(cx);
            }
            Checked::OAuth(provider) => {
                sheet.error = Some(t!("accounts-oauth-missing", provider = provider).into());
                cx.notify();
            }
            // Nothing found, or the servers found did not take it: shown, to fix.
            Checked::Unknown(servers) => {
                if !sheet.manual {
                    fill(sheet, &servers, cx);
                    sheet.manual = true;
                }
                sheet.error = Some(t!("accounts-servers-not-found").into());
                cx.notify();
            }
            Checked::Failed {
                servers,
                why,
                refused,
                app_password,
                ask_username,
                outgoing_login,
                fix,
            } => {
                // Gmail's servers are right whatever the password, and so are those of a
                // provider that wants an app password: only the password is asked. But an
                // iCloud custom domain needs its iCloud address as the user name: the
                // fields open on it, emptied, to type it.
                if ask_username {
                    if !sheet.manual {
                        fill(sheet, &servers, cx);
                        sheet.manual = true;
                    }
                    sheet.username.update(cx, |input, cx| {
                        input.set(String::new(), 0, cx);
                        input.set_placeholder("you@icloud.com", cx);
                    });
                } else if !sheet.manual
                    && !(refused && (servers.is_gmail() || app_password.is_some()))
                {
                    fill(sheet, &servers, cx);
                    sheet.manual = true;
                }
                sheet.error = Some(Problem {
                    text: why,
                    app_password,
                    fix,
                });
                if ask_username {
                    sheet.type_username(&mut self.pending_focus, cx);
                } else if outgoing_login {
                    let input = sheet.smtp_password.clone();
                    sheet.retype(&input, &mut self.pending_focus, cx);
                } else if refused {
                    sheet.retype_password(&mut self.pending_focus, cx);
                }
                cx.notify();
            }
            Checked::Works(servers, password, smtp_password) => {
                let for_account = sheet.for_account.clone();
                let credential = Credential::Password(password);
                if let Err(error) = self.keep_imap_account(
                    for_account,
                    email,
                    credential,
                    smtp_password,
                    servers,
                    true,
                    cx,
                ) && let Some(sheet) = &mut self.account_sheet
                {
                    sheet.error = Some(error.into());
                    cx.notify();
                }
            }
        }
    }

    /// Continue with Microsoft: signs in in the browser (to the address typed, if any),
    /// checks that the mailbox lets Nimbra in over IMAP, and keeps the account. The sheet
    /// stays open, saying what it waits for; closing it drops the sign-in.
    pub(super) fn continue_with_microsoft(&mut self, cx: &mut Context<Self>) {
        let Some(config) = self.microsoft.clone() else {
            return;
        };
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        if config.is_placeholder() {
            sheet.error = Some(t!("accounts-microsoft-off").into());
            cx.notify();
            return;
        }
        let typed = sheet.email.read(cx).text().trim().to_string();
        let hint = mail::is_address(&typed).then_some(typed);
        let (pending, url) = match crate::microsoft::SignIn::start(&config, hint.as_deref()) {
            Ok(started) => started,
            Err(error) => {
                sheet.error = Some(error_text(&error).into());
                cx.notify();
                return;
            }
        };
        cx.open_url(&url);
        sheet.busy = true;
        sheet.microsoft = true;
        sheet.error = None;
        sheet.attempt = next_attempt();
        let attempt = sheet.attempt;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    let (signed_in, tokens) = pending.finish(&config)?;
                    let tokens = Arc::new(tokens);
                    let servers = signed_in.servers();
                    let email = signed_in.email;
                    crate::imap_mail::check_login(&servers, Credential::Microsoft(tokens.clone()))
                        .map_err(|error| {
                            if error.is::<mail::Offline>() {
                                anyhow::anyhow!(t!("accounts-microsoft-unreachable").to_string())
                            } else {
                                error
                            }
                        })?;
                    anyhow::Ok((email, tokens, servers))
                })
                .await;
            this.update(cx, |this, cx| {
                // Closed, or started again, meanwhile: nothing is kept.
                let Some(sheet) = this.account_sheet.as_mut().filter(|s| s.attempt == attempt)
                else {
                    return;
                };
                sheet.busy = false;
                sheet.microsoft = false;
                let kept = match outcome {
                    Ok((email, tokens, servers)) => {
                        let for_account = sheet.for_account.clone();
                        let credential = Credential::Microsoft(tokens);
                        this.keep_imap_account(
                            for_account,
                            email,
                            credential,
                            None,
                            servers,
                            true,
                            cx,
                        )
                    }
                    Err(error) => Err(error_text(&error).into()),
                };
                if let Err(error) = kept
                    && let Some(sheet) = &mut this.account_sheet
                {
                    sheet.error = Some(error.into());
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Keeps an account whose servers took its password or Microsoft sign-in: that in the
    /// keychain (off the main thread, as macOS may ask about it; the sheet says it is busy
    /// meanwhile), with the outgoing server's own password if it has one, the servers in
    /// the settings, and the account shown. Why not, if it is not: at once, or where it was
    /// asked from once the keychain has answered.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn keep_imap_account(
        &mut self,
        for_account: Option<String>,
        email: String,
        credential: Credential,
        smtp_password: Option<String>,
        servers: Servers,
        from_sheet: bool,
        cx: &mut Context<Self>,
    ) -> Result<(), SharedString> {
        let kind = match credential {
            Credential::Microsoft(_) => Kind::Microsoft,
            Credential::Password(_) => Kind::Imap,
        };
        // Added again while it is off: a new sign-in to that one, which turns it on.
        let for_account = for_account.or_else(|| back_on(&self.settings, &email, kind));
        if for_account.is_none()
            && let Some(why) = already_here(&self.settings, &email, kind)
        {
            return Err(why);
        }
        let new = for_account.is_none();
        let id = match for_account {
            Some(id) => id,
            None => mail::new_account_id().map_err(|error| error_text(&error))?,
        };
        let asked_in = self
            .account_sheet
            .as_mut()
            .filter(|_| from_sheet)
            .map(|sheet| {
                sheet.busy = true;
                sheet.error = None;
                sheet.attempt = next_attempt();
                sheet.attempt
            });
        let generation = self.account_gen;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let key = id.clone();
            let saved = cx
                .background_executor()
                .spawn(async move { save_credential(&key, credential, smtp_password) })
                .await;
            this.update(cx, |this, cx| {
                // Closed or started again (the sheet), or another account shown meanwhile:
                // nothing is kept.
                let wanted = match asked_in {
                    Some(attempt) => this
                        .account_sheet
                        .as_ref()
                        .is_some_and(|sheet| sheet.attempt == attempt),
                    None => this.account_gen == generation,
                };
                if !wanted {
                    if new && saved.is_ok() {
                        std::thread::spawn(move || {
                            crate::servers::forget_password(&id);
                            crate::microsoft::forget_refresh_token(&id);
                        });
                    }
                    return;
                }
                match saved {
                    Ok((credential, oauth)) => {
                        this.imap_account_kept(id, email, credential, oauth, servers, cx)
                    }
                    Err(error) => {
                        match &mut this.account_sheet {
                            Some(sheet) if asked_in.is_some() => {
                                sheet.busy = false;
                                sheet.error = Some(error.into());
                            }
                            _ => {
                                this.status = Status::SignedOut;
                                this.say_failure(error);
                            }
                        }
                        cx.notify();
                    }
                }
            })
            .ok();
        })
        .detach();
        Ok(())
    }

    fn imap_account_kept(
        &mut self,
        id: String,
        email: String,
        credential: Credential,
        oauth: Option<String>,
        servers: Servers,
        cx: &mut Context<Self>,
    ) {
        match self.settings.accounts.iter_mut().find(|a| a.id == id) {
            Some(entry) => {
                entry.email = email.clone();
                entry.servers = Some(servers.clone());
                entry.oauth = oauth;
            }
            None => {
                self.settings.accounts.push(crate::settings::AccountRef {
                    mailboxes: Default::default(),
                    shared_mailboxes: Vec::new(),
                    // Added in the Space shown.
                    space: self.shown_space(),
                    nickname: String::new(),
                    color: None,
                    id: id.clone(),
                    email: email.clone(),
                    name: String::new(),
                    servers: Some(servers.clone()),
                    oauth,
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
        nimbra_core::accounts::turn_on(&mut self.settings, &id);
        self.settings.active = id.clone();
        self.save_settings(cx);
        self.close_account_sheet(cx);
        // A connection to it from before (the old password or sign-in) goes.
        self.others.remove(&id);
        if self.account_id != id
            || self.connection.is_none()
            || matches!(self.status, Status::SignedOut | Status::SigningIn)
        {
            let account = self.settings.accounts.iter().find(|a| a.id == id).cloned();
            self.reset_account(id, cx);
            self.connection = account.and_then(|account| signed_in(&account, credential));
            self.status = Status::Loading;
            self.open_store(cx);
        }
        cx.notify();
    }

    /// What checking a JMAP sign-in came to: the account kept (its token in the keychain
    /// first), or why not, shown in the form.
    fn jmap_checked(
        &mut self,
        attempt: u64,
        email: String,
        outcome: JmapChecked,
        cx: &mut Context<Self>,
    ) {
        let Some(sheet) = self.account_sheet.as_mut().filter(|s| s.attempt == attempt) else {
            return;
        };
        sheet.busy = false;
        match outcome {
            JmapChecked::Works(server, token) => {
                let for_account = sheet.for_account.clone();
                if sheet.conversion.is_some() {
                    self.convert_imap(attempt, email, server, token, cx);
                    return;
                }
                if let Err(error) = self.keep_jmap_account(for_account, email, server, token, cx)
                    && let Some(sheet) = &mut self.account_sheet
                {
                    sheet.error = Some(error.into());
                }
            }
            JmapChecked::NotFound => {
                if sheet.for_account.is_none() && sheet.conversion.is_none() {
                    sheet.manual = true;
                    sheet.fastmail = false;
                    sheet.error = Some(t!("accounts-jmap-not-found").into());
                    let input = sheet.jmap_url.clone();
                    sheet.retype(&input, &mut self.pending_focus, cx);
                } else {
                    sheet.error = Some(t!("accounts-no-jmap").into());
                }
            }
            JmapChecked::Foreign(host) => {
                sheet.error = Some(foreign::problem(&email, host));
            }
            JmapChecked::Failed { why, session_url } => {
                if !sheet.fastmail
                    && !sheet.manual
                    && sheet.for_account.is_none()
                    && sheet.conversion.is_none()
                    && let Some(url) = session_url
                {
                    sheet.manual = true;
                    if sheet.jmap_url.read(cx).text().trim().is_empty() {
                        sheet
                            .jmap_url
                            .update(cx, |input, cx| input.set(url, usize::MAX, cx));
                    }
                    if sheet.username.read(cx).text().trim().is_empty() {
                        sheet
                            .username
                            .update(cx, |input, cx| input.set(email.clone(), usize::MAX, cx));
                    }
                }
                sheet.error = Some(why.into());
                sheet.retype_password(&mut self.pending_focus, cx);
            }
        }
        cx.notify();
    }

    /// Keeps a JMAP account whose token was taken: the token in the keychain (off the main
    /// thread, as macOS may ask about it; the sheet says it is busy meanwhile), the session
    /// in the settings, and the account shown. Why not, if it is not.
    fn keep_jmap_account(
        &mut self,
        for_account: Option<String>,
        email: String,
        server: crate::jmap::Server,
        token: String,
        cx: &mut Context<Self>,
    ) -> Result<(), SharedString> {
        // Added again while it is off: a new sign-in to that one, which turns it on.
        let for_account = for_account.or_else(|| back_on(&self.settings, &email, Kind::Jmap));
        if for_account.is_none()
            && let Some(why) = already_here(&self.settings, &email, Kind::Jmap)
        {
            return Err(why);
        }
        let new = for_account.is_none();
        let id = match for_account {
            Some(id) => id,
            None => mail::new_account_id().map_err(|error| error_text(&error))?,
        };
        let Some(sheet) = &mut self.account_sheet else {
            return Ok(());
        };
        sheet.busy = true;
        sheet.error = None;
        sheet.attempt = next_attempt();
        let attempt = sheet.attempt;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let key = id.clone();
            let saved = cx
                .background_executor()
                .spawn(async move {
                    crate::jmap::store_token(&key, &token)
                        .map(|()| token)
                        .map_err(|error| SharedString::from(format!("{error:#}")))
                })
                .await;
            this.update(cx, |this, cx| {
                // Closed or started again meanwhile: nothing is kept.
                if !this
                    .account_sheet
                    .as_ref()
                    .is_some_and(|sheet| sheet.attempt == attempt)
                {
                    if new && saved.is_ok() {
                        std::thread::spawn(move || crate::jmap::forget_token(&id));
                    }
                    return;
                }
                match saved {
                    Ok(token) => this.jmap_account_kept(id, email, server, token, cx),
                    Err(error) => {
                        if let Some(sheet) = &mut this.account_sheet {
                            sheet.busy = false;
                            sheet.error = Some(error.into());
                        }
                        cx.notify();
                    }
                }
            })
            .ok();
        })
        .detach();
        Ok(())
    }

    fn jmap_account_kept(
        &mut self,
        id: String,
        email: String,
        server: crate::jmap::Server,
        token: String,
        cx: &mut Context<Self>,
    ) {
        let account = match self.settings.accounts.iter_mut().find(|a| a.id == id) {
            Some(entry) => {
                entry.email = email;
                entry.jmap = Some(server);
                entry.clone()
            }
            None => {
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
                    jmap: Some(server),
                    proton: false,
                    own: Default::default(),
                };
                self.settings.accounts.push(account.clone());
                self.settings
                    .add_sent_with_signature(&id, &t!("settings-signature-sent-with"));
                self.start_first_sync(&id, cx);
                account
            }
        };
        nimbra_core::accounts::turn_on(&mut self.settings, &id);
        self.settings.active = id.clone();
        self.save_settings(cx);
        self.close_account_sheet(cx);
        // A connection with the old token (refused, or about to be) goes, shown or not.
        self.others.remove(&id);
        self.reset_account(id, cx);
        self.connection = nimbra_core::accounts::jmap_connection(&account, Some(token));
        self.status = Status::Loading;
        self.open_store(cx);
        cx.notify();
    }

    /// The sheet over the main window. A new account starts at the cards under a welcome
    /// in Welcome's voice (the fan of providers over its glow, the serif title); another
    /// address shows the form, with Back. Signing in again shows only the form.
    pub(super) fn account_sheet_view(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(sheet) = self
            .account_sheet
            .as_ref()
            .filter(|_| self.account_sheet_over_main())
        else {
            return div().into_any_element();
        };
        let asking_again = sheet.for_account.is_some();
        // The sheet's title: what a screen reader calls the dialog, and its heading.
        let title = if sheet.choosing {
            if self.settings.accounts.is_empty() {
                t!("accounts-add-inbox")
            } else {
                t!("accounts-add-another-inbox")
            }
        } else {
            match () {
                _ if asking_again => t!("app-status-sign-in-again"),
                _ if sheet.proton.is_some() => PROTON.into(),
                _ if sheet.gmail => "Gmail".into(),
                _ if sheet.jmap && sheet.fastmail => "Fastmail".into(),
                _ if sheet.jmap && !sheet.manual => "JMAP".into(),
                _ => t!("accounts-another-address"),
            }
        };
        let heading = |size: f32| {
            title_text(&title, size, t.text)
                .id("account-title")
                .role(Role::Heading)
                .aria_level(1)
                .aria_label(title.clone())
        };
        let body = if sheet.choosing {
            div()
                .flex()
                .flex_col()
                .gap(dp(24.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(dp(12.))
                        .pt(dp(10.))
                        .child(div().pb(dp(12.)).child(provider_fan(t)))
                        .child(heading(22.))
                        .child(
                            div()
                                .id("account-private-lede")
                                .role(Role::Paragraph)
                                .aria_label(t!("app-welcome-private"))
                                .max_w(dp(330.))
                                .text_center()
                                .text_size(dp(13.5))
                                .line_height(dp(19.))
                                .text_color(t.text2)
                                .child(t!("app-welcome-private")),
                        ),
                )
                .child(self.account_choice_cards(t, t.hover, cx))
                .child(
                    div()
                        .flex()
                        .justify_center()
                        .items_center()
                        .gap(dp(6.))
                        .child(icon("lock", 12., t.text3))
                        .child(
                            meta(t!("accounts-private"), t.text3)
                                .id("account-private")
                                .role(Role::Paragraph)
                                .aria_label(t!("accounts-private")),
                        ),
                )
        } else {
            div()
                .flex()
                .flex_col()
                .gap(dp(14.))
                .child(heading(20.))
                // Signing in again to a JMAP account still says where a new token is made.
                .when(!asking_again || sheet.jmap || sheet.proton.is_some(), |d| {
                    d.child(self.account_form_lede(t, cx))
                })
                .child(self.account_fields(t, cx))
                .children(self.google_sign_in_link(t, cx))
                .children(self.sign_in_switch_link(t, cx))
        };
        div()
            .id("account-scrim")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            // Room at the window's edges: a narrow tile's sheet is as wide as it less this.
            .p(dp(12.))
            .bg(t.scrim)
            .occlude()
            .capture_any_mouse_down(cx.listener(|_, _, _, cx| {
                if crate::ui::set_keyboard_focus(false) {
                    cx.notify();
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.close_account_sheet(cx)),
            )
            .child(
                div()
                    .id("account-sheet")
                    .debug_selector(|| "account-sheet".into())
                    .role(Role::Dialog)
                    .aria_label(title.clone())
                    .relative()
                    // 480 wide, or the window's width less its margins in a narrow tile.
                    .w(dp(self
                        .frame
                        .map_or(480., |f| crate::ui::from_screen(f.size.width) - 24.)
                        .clamp(0., 480.)))
                    .p(dp(if sheet.choosing { 28. } else { 22. }))
                    .rounded(dp(20.))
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
                    .child(body)
                    .when(sheet.choosing, |d| {
                        d.child(
                            icon_button(t, "x")
                                .id("account-close")
                                .absolute()
                                .top(dp(12.))
                                .right(dp(12.))
                                .press(t)
                                .role(Role::Button)
                                .labelled_tip(t.dark, t!("accounts-close"), "esc")
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.close_account_sheet(cx)),
                                ),
                        )
                    }),
            )
            .into_any_element()
    }

    /// The same steps as Settings shows them, in its own cards: the providers, then the
    /// form for another address.
    pub(super) fn account_settings_page(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let Some(sheet) = &self.account_sheet else {
            return Vec::new();
        };
        if sheet.choosing {
            // Settings' page title says what it is, and its back link leaves it.
            let private = div()
                .flex()
                .items_center()
                .gap(dp(6.))
                .pl(dp(4.))
                .child(icon("lock", 12., t.text3))
                .child(
                    meta(t!("accounts-private"), t.text3)
                        .id("account-private")
                        .role(Role::Paragraph)
                        .aria_label(t!("accounts-private")),
                );
            return vec![
                self.account_choice_cards(t, t.raised, cx)
                    .into_any_element(),
                private.into_any_element(),
            ];
        }
        vec![
            div()
                .flex()
                .flex_col()
                .gap(dp(14.))
                .p(dp(16.))
                .rounded(dp(14.))
                .bg(t.raised)
                .border_1()
                .border_color(t.border)
                .child(self.account_form_lede(t, cx))
                .child(self.account_fields(t, cx))
                .children(self.google_sign_in_link(t, cx))
                .children(self.sign_in_switch_link(t, cx))
                .into_any_element(),
        ]
    }

    /// The Settings page the form is on, while it is there: the back link's label (the
    /// page it goes back to) and the page's title.
    pub(super) fn account_settings_title(&self) -> Option<(SharedString, SharedString)> {
        let sheet = self.account_sheet.as_ref().filter(|s| s.in_settings)?;
        let (accounts, add) = (t!("accounts-accounts"), t!("accounts-add-account"));
        Some(match () {
            _ if sheet.conversion.is_some() => (accounts, t!("accounts-convert-jmap")),
            _ if sheet.for_account.is_some() => (accounts, t!("app-status-sign-in-again")),
            _ if sheet.choosing => (accounts, add),
            _ if sheet.proton.is_some() => (add, PROTON.into()),
            _ if sheet.gmail => (add, "Gmail".into()),
            _ if sheet.jmap && sheet.fastmail => (add, "Fastmail".into()),
            _ if sheet.jmap && !sheet.manual => (add, "JMAP".into()),
            _ => (add, t!("accounts-another-address")),
        })
    }

    /// Back from the Settings page the form is on (its back link, or Escape): from a form
    /// to the providers, and from the providers out to the accounts.
    pub(super) fn account_settings_back(&mut self, cx: &mut Context<Self>) {
        match &self.account_sheet {
            // Signing in again started at the accounts: back there.
            Some(sheet) if sheet.in_settings && sheet.for_account.is_some() => {
                self.close_account_sheet(cx)
            }
            Some(sheet) if sheet.in_settings && !sheet.choosing => self.back_to_account_choices(cx),
            Some(sheet) if sheet.in_settings => self.close_account_sheet(cx),
            _ => {}
        }
    }

    /// Email, password, the servers when they are shown, what is happening, and the
    /// buttons: the same wherever the form is.
    fn account_fields(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let Some(sheet) = &self.account_sheet else {
            return div();
        };
        let asking_again = sheet.for_account.is_some();
        let password_label = match () {
            _ if sheet.gmail => t!("accounts-app-password"),
            _ if sheet.jmap && sheet.fastmail => t!("accounts-api-token"),
            _ => t!("accounts-password"),
        };
        // What a screen reader calls each field: the words over it, and for the servers'
        // second user name, password and ports, which server they are for.
        let ask = sheet.proton.as_ref().map(|form| form.ask);
        let second_label = if ask == Some(proton::Ask::MailboxPassword) {
            t!("accounts-proton-mailbox")
        } else {
            t!("accounts-proton-code")
        };
        for (input, label) in [
            (&sheet.second, second_label.clone()),
            (&sheet.email, t!("accounts-email")),
            (&sheet.password, password_label.clone()),
            (&sheet.jmap_url, t!("accounts-jmap-server")),
            (&sheet.username, t!("accounts-user-name")),
            (&sheet.imap_host, t!("accounts-incoming")),
            (&sheet.imap_port, t!("accounts-incoming-port-a11y")),
            (&sheet.smtp_host, t!("accounts-outgoing")),
            (&sheet.smtp_port, t!("accounts-outgoing-port-a11y")),
            (&sheet.smtp_username, t!("accounts-outgoing-user-name-a11y")),
            (&sheet.smtp_password, t!("accounts-outgoing-password-a11y")),
        ] {
            input.update(cx, |input, _| input.set_label(label));
        }
        // Every box in the form is this tall: fields and the security switch line up.
        const BOX_H: f32 = 40.;
        const SWITCH_W: f32 = 176.;
        let field = |label: &str, input: &Entity<TextInput>| {
            div()
                .flex()
                .flex_col()
                .gap(dp(6.))
                .child(meta(label.to_string(), t.text3))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .h(dp(BOX_H))
                        .px(dp(12.))
                        .rounded(dp(10.))
                        .bg(t.hover)
                        .border_1()
                        .border_color(t.border)
                        .text_size(dp(14.))
                        .child(div().w_full().child(input.clone())),
                )
        };
        // How the connection is secured: the list's All / Unread switch, with its sliding
        // highlight.
        let slid = sheet.slid;
        let security = |id: &'static str, value: Security, imap: bool, cx: &mut Context<Self>| {
            // The switch's border and padding, two options and the 2 between them.
            let option_w = (SWITCH_W - 2. - 6. - 2.) / 2.;
            let option =
                |index: usize, choice: Security, label: &'static str, cx: &mut Context<Self>| {
                    div()
                        .id((id, index))
                        .role(Role::RadioButton)
                        .aria_label(label)
                        .aria_toggled(if value == choice {
                            Toggled::True
                        } else {
                            Toggled::False
                        })
                        .aria_position_in_set(index + 1)
                        .aria_size_of_set(2)
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .w(dp(option_w))
                        .h_full()
                        .rounded(dp(7.))
                        .text_size(dp(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .cursor_pointer()
                        .text_color(if value == choice { t.text } else { t.text3 })
                        .child(label)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            // The switch's own click (`keyed`) would flip it again.
                            cx.stop_propagation();
                            this.set_security(imap, choice, cx);
                        }))
                };
            // The highlight: under the option chosen, sliding there right after a change.
            let x = |security: Security| {
                if security == Security::Tls {
                    0.
                } else {
                    option_w + 2.
                }
            };
            let other = if value == Security::Tls {
                Security::StartTls
            } else {
                Security::Tls
            };
            let (to, from) = (x(value), x(other));
            let (changed, generation) = slid[usize::from(!imap)];
            let sliding = !crate::system::reduces_motion()
                && changed.is_some_and(|at| at.elapsed() < Duration::from_millis(260));
            let pill = div()
                .absolute()
                .top(dp(3.))
                .w(dp(option_w))
                .h(dp(BOX_H - 2. - 6.))
                .rounded(dp(7.))
                .bg(t.raised)
                .border_1()
                .border_color(t.border)
                .shadow(vec![shadow(
                    c(0x000000, if t.dark { 0.25 } else { 0.08 }),
                    1.,
                    3.,
                    0.,
                )]);
            let pill = if sliding {
                pill.with_animation(
                    (id, generation as usize),
                    Animation::new(Duration::from_millis(260)).with_easing(ease_out_quint()),
                    move |d, delta| d.left(dp(3. + from + (to - from) * delta)),
                )
                .into_any_element()
            } else {
                pill.left(dp(3. + to)).into_any_element()
            };
            // One stop: ← and → pick an option, Space or Return the other one.
            let focus = &sheet.security[usize::from(!imap)];
            let switch = div()
                .id(id)
                // A group of two options, named for its server ("Incoming server's
                // security"), the option picked as its value.
                .role(Role::RadioGroup)
                .aria_label(if imap {
                    t!("accounts-incoming-security-a11y")
                } else {
                    t!("accounts-outgoing-security-a11y")
                })
                .aria_value(if value == Security::Tls {
                    "SSL/TLS"
                } else {
                    "STARTTLS"
                })
                .relative()
                .flex()
                .gap(dp(2.))
                .w(dp(SWITCH_W))
                .h(dp(BOX_H))
                .p(dp(3.))
                .rounded(dp(10.))
                .bg(t.hover)
                .border_1()
                .border_color(t.border)
                .child(pill)
                .child(option(0, Security::Tls, "SSL/TLS", cx))
                .child(option(1, Security::StartTls, "STARTTLS", cx))
                .child(super::settings_keys::ring(focus, 10., t));
            div()
                .key_context("AccountSecurity")
                .on_action(cx.listener(move |this, _: &SecurityTls, _, cx| {
                    this.set_security(imap, Security::Tls, cx)
                }))
                .on_action(cx.listener(move |this, _: &SecurityStartTls, _, cx| {
                    this.set_security(imap, Security::StartTls, cx)
                }))
                .flex()
                .flex_col()
                .gap(dp(6.))
                .child(meta(t!("accounts-security"), t.text3))
                .child(keyed(
                    switch,
                    focus,
                    move |this, cx| {
                        let Some(sheet) = &this.account_sheet else {
                            return;
                        };
                        let now = if imap {
                            sheet.imap_security
                        } else {
                            sheet.smtp_security
                        };
                        let other = if now == Security::Tls {
                            Security::StartTls
                        } else {
                            Security::Tls
                        };
                        this.set_security(imap, other, cx)
                    },
                    cx,
                ))
        };
        let server_row = |label: &str,
                          host: &Entity<TextInput>,
                          port: &Entity<TextInput>,
                          secured: AnyElement| {
            // One line when the sheet is wide enough; on a narrow one the host keeps the
            // whole width and its port and security go under it, rather than squeezing it.
            // Side by side the host takes the room (it grows a thousand times faster); on a
            // line of their own the port takes it.
            div()
                .flex()
                .flex_wrap()
                .gap(dp(8.))
                .child(
                    div()
                        .flex_1()
                        .flex_grow(1000.)
                        .min_w(dp(SERVER_HOST_MIN_W))
                        .child(field(label, host)),
                )
                .child(
                    div()
                        .flex()
                        .flex_grow(1.)
                        .gap(dp(8.))
                        .child(
                            div()
                                .flex_1()
                                .min_w(dp(76.))
                                .child(field(&t!("accounts-port"), port)),
                        )
                        .child(div().w(dp(SWITCH_W)).flex_none().child(secured)),
                )
        };
        div()
            .flex()
            .flex_col()
            .gap(dp(14.))
            .when(sheet.asks_email(), |d| {
                d.child(field(&t!("accounts-email"), &sheet.email))
            })
            .child(if sheet.asks_second() {
                field(&second_label, &sheet.second)
            } else {
                field(&password_label, &sheet.password)
            })
            .when(sheet.manual, |d| {
                d.when(!asking_again && !sheet.gmail, |d| {
                    d.child(self.protocol_switch(t, cx))
                })
                .when(sheet.jmap, |d| {
                    d.child(field(&t!("accounts-jmap-server"), &sheet.jmap_url))
                        .child(field(&t!("accounts-user-name"), &sheet.username))
                })
                .when(!sheet.jmap, |d| {
                    d.child(field(&t!("accounts-user-name"), &sheet.username))
                        .child(server_row(
                            &t!("accounts-incoming"),
                            &sheet.imap_host,
                            &sheet.imap_port,
                            security("imap-security", sheet.imap_security, true, cx)
                                .into_any_element(),
                        ))
                        .child(server_row(
                            &t!("accounts-outgoing"),
                            &sheet.smtp_host,
                            &sheet.smtp_port,
                            security("smtp-security", sheet.smtp_security, false, cx)
                                .into_any_element(),
                        ))
                        .child(self.smtp_login_switch(t, cx))
                        .when(sheet.smtp_login, |d| {
                            d.child(
                                div()
                                    .flex()
                                    .gap(dp(8.))
                                    .child(div().flex_1().min_w(dp(0.)).child(field(
                                        &t!("accounts-user-name"),
                                        &sheet.smtp_username,
                                    )))
                                    .child(div().flex_1().min_w(dp(0.)).child(field(
                                        &t!("accounts-password"),
                                        &sheet.smtp_password,
                                    ))),
                            )
                        })
                })
            })
            .children(match &sheet.error {
                None if sheet.conversion.is_some() => None,
                // Said as soon as it shows: an alert, its words as its name.
                Some(error) => div()
                    .id("account-error")
                    .role(Role::Alert)
                    .aria_live(gpui::Live::Assertive)
                    .aria_label(error.text.clone())
                    .child(match &error.fix {
                        // A choice, not a failure: amber, with its button.
                        Some(fix) => warning_callout(
                            t,
                            &error.text,
                            Some(fix_button(t, fix.label(), &sheet.how, cx)),
                        ),
                        None => error_callout(
                            t,
                            &error.text,
                            error
                                .app_password
                                // The Gmail form has its callout under its title already.
                                .filter(|_| !sheet.gmail)
                                .map(|provider| {
                                    let (label, url) = app_password_action(provider);
                                    link_button(
                                        t,
                                        "account-app-password",
                                        label,
                                        url,
                                        &sheet.how,
                                        cx,
                                    )
                                }),
                        ),
                    })
                    .into_any_element()
                    .into(),
                None => {
                    let status = match () {
                        _ if sheet.microsoft => t!("accounts-finish-microsoft"),
                        _ if sheet.busy && sheet.proton.is_some() => t!("accounts-checking-proton"),
                        _ if sheet.proton.is_some() => t!("accounts-kept-proton"),
                        _ if sheet.busy && sheet.jmap && sheet.fastmail => {
                            t!("accounts-checking-token")
                        }
                        _ if sheet.busy && sheet.jmap => t!("accounts-checking-jmap-password"),
                        _ if sheet.busy => t!("accounts-checking-password"),
                        _ if sheet.jmap && sheet.fastmail => t!("accounts-kept-token"),
                        _ if sheet.jmap => t!("accounts-kept-jmap"),
                        _ => t!("accounts-kept-password"),
                    };
                    meta(status.clone(), t.text3)
                        // What is happening, said as it changes.
                        .id("account-status")
                        .role(Role::Status)
                        .aria_live(gpui::Live::Polite)
                        .aria_label(status)
                        // One line whichever shows, so the form does not move as it changes.
                        .truncate()
                        .into_any_element()
                        .into()
                }
            })
            .child({
                // In Settings, its own buttons' stops, with their rings.
                let stop = |button: Stateful<Div>, at: usize| {
                    let focus = sheet.in_settings.then(|| &sheet.buttons[at]);
                    button.when_some(focus, |d, focus| {
                        d.track_focus(focus)
                            .relative()
                            .child(super::settings_keys::ring(focus, 9., t))
                    })
                };
                // Back (or Cancel) on the left, framed; Help and Add on the right.
                crate::ui::dialog_buttons(
                    // In Settings, the page's back link goes back instead.
                    (asking_again || !sheet.in_settings).then(|| {
                        if asking_again {
                            stop(
                                button(t, ButtonKind::Secondary, &t!("app-cancel"), None)
                                    .id("account-cancel")
                                    .a11y_button(t!("app-cancel"))
                                    .press_soft()
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.close_account_sheet(cx)),
                                    ),
                                0,
                            )
                        } else {
                            button(t, ButtonKind::Secondary, &t!("accounts-back"), None)
                                .id("account-back")
                                .a11y_button(t!("accounts-back"))
                                .press_soft()
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.back_to_account_choices(cx)),
                                )
                        }
                        .into_any_element()
                    }),
                    [
                        // Next to Add, help with app passwords: on the section for the
                        // address's provider, when it is one the page covers.
                        (!sheet.microsoft && sheet.conversion.is_none() && sheet.proton.is_none())
                            .then(|| {
                                let url = help_for(
                                    &sheet.email.read(cx).text(),
                                    sheet.jmap && sheet.fastmail,
                                );
                                stop(
                                    button(t, ButtonKind::Ghost, &t!("accounts-help"), None)
                                        .id("account-help")
                                        .a11y_button(t!("accounts-help"))
                                        .press_soft()
                                        .on_click(move |_, _, cx| cx.open_url(&url)),
                                    1,
                                )
                                .into_any_element()
                            }),
                        Some(
                            stop(
                                if sheet.busy {
                                    // Dimmed, with no hover or press, until the check is done.
                                    button(
                                        t,
                                        ButtonKind::Primary,
                                        &t!("accounts-checking"),
                                        Some("↵"),
                                    )
                                    .id("account-continue")
                                    .a11y_button(t!("accounts-checking"))
                                    .aria_disabled(true)
                                    .aria_keyshortcuts(crate::shortcuts::shown("↵"))
                                    .opacity(0.5)
                                    .cursor_default()
                                } else {
                                    let label = if sheet.conversion.is_some() {
                                        t!("accounts-convert-jmap")
                                    } else if asking_again {
                                        t!("app-status-sign-in")
                                    } else {
                                        t!("accounts-add")
                                    };
                                    crate::ui::glow(
                                        button(t, ButtonKind::Primary, &label, Some("↵"))
                                            .id("account-continue")
                                            .a11y_button(label.clone())
                                            .aria_keyshortcuts(crate::shortcuts::shown("↵"))
                                            .press_soft()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.account_sheet_continue(cx)
                                            })),
                                        "account-continue",
                                        true,
                                    )
                                },
                                2,
                            )
                            .into_any_element(),
                        ),
                    ]
                    .into_iter()
                    .flatten(),
                )
            })
    }

    /// "Protocol" (IMAP / JMAP) in manual server setup: a segmented switch with a sliding
    /// highlight, ← / → picking an option and Space / Return toggling.
    fn protocol_switch(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let Some(sheet) = &self.account_sheet else {
            return div().into_any_element();
        };
        const SWITCH_W: f32 = 156.;
        const SWITCH_H: f32 = 36.;
        let option_w = (SWITCH_W - 2. - 6. - 2.) / 2.;
        let jmap = sheet.jmap;
        let option = |index: usize, choice: bool, label: &'static str, cx: &mut Context<Self>| {
            div()
                .id(("account-protocol-option", index))
                .role(Role::RadioButton)
                .aria_label(label)
                .aria_toggled(if jmap == choice {
                    Toggled::True
                } else {
                    Toggled::False
                })
                .aria_selected(jmap == choice)
                .aria_position_in_set(index + 1)
                .aria_size_of_set(2)
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .w(dp(option_w))
                .h_full()
                .rounded(dp(7.))
                .text_size(dp(13.))
                .font_weight(FontWeight::MEDIUM)
                .cursor_pointer()
                .text_color(if jmap == choice { t.text } else { t.text2 })
                .child(label)
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.set_protocol(choice, cx);
                }))
        };
        let x = |is_jmap: bool| if is_jmap { option_w + 2. } else { 0. };
        let (to, from) = (x(jmap), x(!jmap));
        let (changed, generation) = sheet.protocol_slid;
        let sliding = !crate::system::reduces_motion()
            && changed.is_some_and(|at| at.elapsed() < Duration::from_millis(260));
        let pill = div()
            .absolute()
            .top(dp(3.))
            .w(dp(option_w))
            .h(dp(SWITCH_H - 2. - 6.))
            .rounded(dp(7.))
            .bg(t.raised)
            .border_1()
            .border_color(t.border)
            .shadow(vec![shadow(
                c(0x000000, if t.dark { 0.25 } else { 0.08 }),
                1.,
                3.,
                0.,
            )]);
        let pill = if sliding {
            pill.with_animation(
                ("account-protocol", generation as usize),
                Animation::new(Duration::from_millis(260)).with_easing(ease_out_quint()),
                move |d, delta| d.left(dp(3. + from + (to - from) * delta)),
            )
            .into_any_element()
        } else {
            pill.left(dp(3. + to)).into_any_element()
        };
        let focus = &sheet.protocol;
        let switch = div()
            .id("account-protocol")
            .role(Role::RadioGroup)
            .aria_label(t!("accounts-protocol"))
            .aria_value(if jmap { "JMAP" } else { "IMAP" })
            .relative()
            .flex()
            .flex_none()
            .gap(dp(2.))
            .w(dp(SWITCH_W))
            .h(dp(SWITCH_H))
            .p(dp(3.))
            .rounded(dp(10.))
            .bg(t.hover)
            .border_1()
            .border_color(t.border)
            .child(pill)
            .child(option(0, false, "IMAP", cx))
            .child(option(1, true, "JMAP", cx))
            .child(super::settings_keys::ring(focus, 10., t));
        div()
            .key_context("AccountProtocol")
            .on_action(cx.listener(|this, _: &ProtocolImap, _, cx| this.set_protocol(false, cx)))
            .on_action(cx.listener(|this, _: &ProtocolJmap, _, cx| this.set_protocol(true, cx)))
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(dp(8.))
            .child(
                div()
                    .flex_1()
                    .min_w(dp(0.))
                    .text_size(dp(13.))
                    .text_color(t.text2)
                    .child(t!("accounts-protocol")),
            )
            .child(keyed(
                switch,
                focus,
                |this, cx| {
                    let next = this.account_sheet.as_ref().is_some_and(|s| !s.jmap);
                    this.set_protocol(next, cx);
                },
                cx,
            ))
            .into_any_element()
    }

    /// Switches between IMAP and JMAP in manual server setup, keeping what was already typed
    /// in each protocol's fields.
    fn set_protocol(&mut self, jmap: bool, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        if sheet.jmap == jmap {
            return;
        }
        sheet.jmap = jmap;
        sheet.fastmail = false;
        sheet.protocol_slid = (Some(std::time::Instant::now()), sheet.protocol_slid.1 + 1);
        sheet.error = None;
        let email = sheet.email.read(cx).text().trim().to_string();
        if jmap {
            sheet.password.update(cx, |input, cx| {
                input.set_placeholder(&secret_hint(), cx);
            });
            if sheet.jmap_url.read(cx).text().trim().is_empty()
                && let Some((_, found)) = sheet
                    .discovered_jmap
                    .as_ref()
                    .filter(|(addr, _)| addr == &email.to_lowercase())
            {
                let url = found.session_url.clone();
                sheet
                    .jmap_url
                    .update(cx, |input, cx| input.set(url, usize::MAX, cx));
            }
            if sheet.username.read(cx).text().trim().is_empty() && mail::is_address(&email) {
                sheet
                    .username
                    .update(cx, |input, cx| input.set(email, usize::MAX, cx));
            }
        } else {
            sheet.password.update(cx, |input, cx| {
                input.set_placeholder(&t!("accounts-password-hint"), cx);
            });
            if mail::is_address(&email) {
                sheet.chose_password = Some(email.to_lowercase());
                if sheet.imap_host.read(cx).text().trim().is_empty()
                    && sheet.smtp_host.read(cx).text().trim().is_empty()
                {
                    let keep_username = !sheet.username.read(cx).text().trim().is_empty();
                    let servers = guess(&email);
                    sheet.imap_security = servers.imap.security;
                    sheet.smtp_security = servers.smtp.security;
                    if !keep_username {
                        sheet.username.update(cx, |input, cx| {
                            input.set(servers.username.clone(), usize::MAX, cx)
                        });
                    }
                    for (input, text) in [
                        (&sheet.imap_host, servers.imap.host),
                        (&sheet.imap_port, servers.imap.port.to_string()),
                        (&sheet.smtp_host, servers.smtp.host),
                        (&sheet.smtp_port, servers.smtp.port.to_string()),
                    ] {
                        input.update(cx, |input, cx| input.set(text, usize::MAX, cx));
                    }
                }
            }
        }
        cx.notify();
    }

    /// Opens manual server setup (with the IMAP / JMAP protocol toggle) directly from the
    /// Another address form.
    fn open_manual_setup(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        sheet.manual = true;
        sheet.error = None;
        let email = sheet.email.read(cx).text().trim().to_string();
        if !sheet.jmap
            && mail::is_address(&email)
            && sheet.imap_host.read(cx).text().trim().is_empty()
            && sheet.smtp_host.read(cx).text().trim().is_empty()
        {
            fill(sheet, &guess(&email), cx);
        }
        let protocol = sheet.protocol.clone();
        self.account_sheet_focus(protocol);
        cx.notify();
    }

    /// "Use a different login for the outgoing server (SMTP)": a stop flipped with Space or
    /// Return, or a click (`keyed`).
    fn smtp_login_switch(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let Some(sheet) = &self.account_sheet else {
            return div().into_any_element();
        };
        let focus = &sheet.smtp_login_switch;
        let row = div()
            .id("account-smtp-login")
            // The row is the switch a screen reader sees (it has the keyboard); the knob
            // drawn in it is only its look.
            .role(Role::Switch)
            .aria_label(t!("accounts-smtp-own-login"))
            .aria_toggled(if sheet.smtp_login {
                Toggled::True
            } else {
                Toggled::False
            })
            .flex()
            .items_center()
            .justify_between()
            .gap(dp(12.))
            // The words wrap onto more lines before the switch is pushed out of the sheet.
            .child(
                div()
                    .flex_1()
                    .min_w(dp(0.))
                    .text_size(dp(13.))
                    .text_color(t.text2)
                    .child(t!("accounts-smtp-own-login")),
            )
            .child(
                // Settings' own focus ring round it, once the keyboard moves to it.
                super::settings_window::switch(t, "smtp-login-switch", sheet.smtp_login)
                    // Settings' switch is a switch for a screen reader too: named as the row
                    // is, so it is never a switch without a name.
                    .aria_label(t!("accounts-smtp-own-login"))
                    .flex_none()
                    .relative()
                    .child(super::settings_keys::ring(focus, 10.5, t)),
            );
        keyed(row, focus, |this, cx| this.flip_smtp_login(cx), cx).into_any_element()
    }

    /// The incoming (`imap`) or outgoing server's security, picked on its switch: the
    /// highlight slides there, and the usual port follows unless another was typed.
    fn set_security(&mut self, imap: bool, choice: Security, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        let which = usize::from(!imap);
        let (slot, port, defaults) = if imap {
            (&mut sheet.imap_security, &sheet.imap_port, ("993", "143"))
        } else {
            (&mut sheet.smtp_security, &sheet.smtp_port, ("465", "587"))
        };
        if *slot == choice {
            return;
        }
        *slot = choice;
        sheet.slid[which] = (Some(std::time::Instant::now()), sheet.slid[which].1 + 1);
        let typed = port.read(cx).text();
        if typed.is_empty() || typed == defaults.0 || typed == defaults.1 {
            let next = if choice == Security::Tls {
                defaults.0
            } else {
                defaults.1
            };
            port.update(cx, |input, cx| input.set(next.to_string(), usize::MAX, cx));
        }
        cx.notify();
    }

    /// Turns the outgoing server's own login on (the keyboard goes to its user name) or off.
    fn flip_smtp_login(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        sheet.smtp_login = !sheet.smtp_login;
        if sheet.smtp_login {
            let username = sheet.smtp_username.read(cx).focus_handle(cx);
            self.account_sheet_focus(username);
        }
        cx.notify();
    }
}

/// What finding the servers and checking the password came to.
enum Checked {
    /// A Google address with no password typed: signed in with Google instead.
    Google,
    /// An address with JMAP (Fastmail's, or its server's `.well-known/jmap`) and no
    /// password typed for Fastmail, or any non-Fastmail JMAP server.
    Jmap(crate::jmap::Discovered),
    /// A provider that only takes its own sign-in (Microsoft).
    OAuth(&'static str),
    /// Servers found, but no password was typed to check them with.
    NoPassword,
    /// Nothing found: these guesses (imap. and smtp. of the domain) to start from.
    Unknown(Servers),
    /// These servers did not take it (`refused`: the password), and why: with whose app
    /// password it wants instead, when that is why.
    Failed {
        servers: Servers,
        why: SharedString,
        refused: bool,
        app_password: Option<AppPasswordProvider>,
        /// iCloud refused a custom domain's address as the user name: it wants the
        /// account's iCloud address there (`icloud_wants_its_address`).
        ask_username: bool,
        /// The outgoing server refused its own user name and password.
        outgoing_login: bool,
        /// A certificate the user can still decide on, and what to do (its button).
        fix: Option<CertificateFix>,
    },
    /// Both servers took it: the password as it is kept, and the outgoing server's own.
    Works(Servers, String, Option<String>),
}

/// Runs off the main thread: discovery (unless the servers were typed), then a sign-in to
/// each server.
/// A Google address with no password typed: Google's sign-in in the browser (`Ok`), or
/// the password asked for. While that sign-in is closed to new accounts (`open`), it is
/// Google's app password, with the button to make one.
fn google_without_password(open: bool, set_up: bool) -> Result<(), Problem> {
    match (open, set_up) {
        (true, true) => Ok(()),
        (false, _) => Err(Problem {
            text: t!("accounts-google-app-password-only"),
            app_password: Some(AppPasswordProvider::Google),
            fix: None,
        }),
        (true, false) => Err(t!("accounts-type-password").into()),
    }
}

fn find_and_check(
    email: &str,
    typed_password: &str,
    typed_smtp_password: &str,
    typed: Option<Servers>,
    jmap_allowed: bool,
) -> Checked {
    // An address with JMAP goes on over it: Fastmail's with an API token when no password
    // is typed (one typed goes on over IMAP: a Fastmail app password, say), any other with
    // the password. Never for servers typed in, nor once "Use IMAP instead" was chosen
    // (`jmap_allowed` false).
    let jmap = |typed_password: &str| {
        let none_typed = typed_password.trim().is_empty();
        if !jmap_allowed {
            return None;
        }
        crate::jmap::discover(email)
            .ok()
            .flatten()
            .filter(|found| none_typed || !found.fastmail)
            .map(Checked::Jmap)
    };
    let servers = match typed {
        Some(servers) => servers,
        None => match crate::discover::discover(email) {
            Ok(Found::Servers(servers)) => {
                if let Some(jmap) = jmap(typed_password) {
                    return jmap;
                }
                servers
            }
            Ok(Found::Google(_)) if typed_password.is_empty() => return Checked::Google,
            Ok(Found::Google(servers)) => servers,
            Ok(Found::NeedsOAuth { provider }) => return Checked::OAuth(provider),
            Ok(Found::Unknown) | Err(_) => {
                return jmap(typed_password).unwrap_or_else(|| Checked::Unknown(guess(email)));
            }
        },
    };
    let password = servers.normalize_password(typed_password);
    if password.is_empty() {
        return Checked::NoPassword;
    }
    // For the debug log: whose servers, never their names (a domain can be the user's own).
    let whose = if servers.is_gmail() {
        "Gmail's"
    } else {
        "the account's"
    };
    let smtp_password = servers
        .smtp_has_own_login()
        .then(|| servers.normalize_password(typed_smtp_password));
    let credential = Credential::Password(password.clone());
    let secret = Secret::Password(smtp_password.clone().unwrap_or_else(|| password.clone()));
    // Both servers at once: each sign-in is a few round trips, a second or more each on
    // a slow link, and neither waits on the other.
    let started = std::time::Instant::now();
    let (incoming, outgoing) = std::thread::scope(|scope| {
        let outgoing = scope.spawn(|| {
            let result = crate::smtp::check_login(&servers.smtp, servers.smtp_username(), &secret);
            (result, started.elapsed())
        });
        let incoming = crate::imap_mail::check_login(&servers, credential);
        let incoming = (incoming, started.elapsed());
        let outgoing = outgoing.join().unwrap_or_else(|_| {
            (
                Err(anyhow::anyhow!("checking the outgoing server failed")),
                started.elapsed(),
            )
        });
        (incoming, outgoing)
    });
    let (incoming, took) = incoming;
    if let Err(error) = incoming {
        eprintln!(
            "nimbra: adding an account: {whose} incoming server (IMAP, port {}) refused or \
             failed after {} ms: {error:#}",
            servers.imap.port,
            took.as_millis()
        );
        return failed(email, servers, &error, "incoming");
    }
    eprintln!(
        "nimbra: adding an account: signed in to {whose} incoming server (IMAP, port {}) in \
         {} ms",
        servers.imap.port,
        took.as_millis()
    );
    let (outgoing, took) = outgoing;
    if let Err(error) = outgoing {
        eprintln!(
            "nimbra: adding an account: {whose} outgoing server (SMTP, port {}) refused or \
             failed after {} ms: {error:#}",
            servers.smtp.port,
            took.as_millis()
        );
        return failed(email, servers, &error, "outgoing");
    }
    eprintln!(
        "nimbra: adding an account: signed in to {whose} outgoing server (SMTP, port {}) in \
         {} ms",
        servers.smtp.port,
        took.as_millis()
    );
    Checked::Works(servers, password, smtp_password)
}

/// What checking a JMAP sign-in came to.
enum JmapChecked {
    /// The token opens the account: where it is, and the token as it is kept.
    Works(crate::jmap::Server, String),
    /// The address has no JMAP that can be found.
    NotFound,
    /// The server found is of another organization, and the user has not agreed to it:
    /// nothing was sent there.
    Foreign(String),
    /// The token was refused, or the server could not be reached: why, to show, and the
    /// session URL that was tried (when one was found or given).
    Failed {
        why: SharedString,
        session_url: Option<String>,
    },
}

/// Runs off the main thread: finds the address's JMAP session (unless signing in again
/// to one, `session`, with the login it had), stops at a server of another organization
/// that is not the one `agreed` to (`foreign`), then checks that the secret opens it, can
/// send, and sends as the address: Fastmail's API token (`jmap::check_login`), or for any
/// other server the password or an API key (`jmap::check_password_or_token`; a login of
/// its own, `jmap::check_password_login`). Network.
fn check_jmap(
    email: &str,
    session: Option<(String, Option<String>)>,
    agreed: Option<&str>,
    fastmail: bool,
    secret: &str,
) -> JmapChecked {
    // Refused as typed before anything is asked.
    let secret = if fastmail {
        crate::jmap::clean_token(secret)
    } else {
        crate::jmap::clean_password(secret)
    };
    let secret = match secret {
        Ok(secret) => secret,
        Err(error) => {
            return JmapChecked::Failed {
                why: error_text(&error).into(),
                session_url: session.map(|(url, _)| url),
            };
        }
    };
    let (session, login) = match session {
        Some(kept) => kept,
        None => match crate::jmap::discover(email) {
            Ok(Some(found)) => match foreign::unagreed_host(found.foreign, agreed) {
                Some(host) => return JmapChecked::Foreign(host),
                None => (found.session_url, None),
            },
            Ok(None) => return JmapChecked::NotFound,
            Err(error) => {
                return JmapChecked::Failed {
                    why: explain_jmap(&error),
                    session_url: None,
                };
            }
        },
    };
    let checked = if fastmail {
        crate::jmap::check_login(email, &session, &secret)
    } else {
        match login.filter(|login| !login.eq_ignore_ascii_case(email.trim())) {
            Some(login) => crate::jmap::check_password_login(email, &session, &login, &secret),
            None => crate::jmap::check_password_or_token(email, &session, &secret),
        }
    };
    match checked {
        Ok(server) => JmapChecked::Works(server, secret),
        Err(error) => JmapChecked::Failed {
            why: explain_jmap(&error),
            session_url: Some(session),
        },
    }
}

/// A readable reason a JMAP sign-in failed: the server's refusal as it is (it says what
/// to do), or that it could not be reached.
fn explain_jmap(error: &anyhow::Error) -> SharedString {
    if error.is::<crate::jmap::Refused>() {
        error_text(error).into()
    } else if error.is::<mail::Offline>() {
        t!("accounts-server-unreachable")
    } else {
        error_text(error).into()
    }
}

fn failed(email: &str, servers: Servers, error: &anyhow::Error, which: &str) -> Checked {
    let app_password = app_password(error);
    let ask_username = icloud_wants_its_address(email, &servers, app_password);
    let fix = certificate_fix(email, &servers, error, which);
    let outgoing_login = which == "outgoing"
        && servers.smtp_has_own_login()
        && refused(error)
        && app_password.is_none();
    Checked::Failed {
        why: match &fix {
            _ if ask_username => icloud_custom_domain(),
            Some(fix) => fix.explain(which),
            None if outgoing_login => t!("accounts-smtp-login-refused"),
            None => explain(error, which, servers.is_gmail()),
        },
        refused: refused(error),
        app_password,
        ask_username,
        outgoing_login,
        fix,
        servers,
    }
}

/// What the user can do about a certificate a server showed (`tls::CertificateProblem`), or
/// about a JMAP server of another organization (`foreign`), offered as a button under why
/// it failed.
#[derive(Clone, Debug, PartialEq)]
enum CertificateFix {
    /// Reach the server by `host`, a name its certificate is for and of the same
    /// organisation (`same_organisation`). Nothing is sent to it before the user picks it:
    /// then it is signed in to, its certificate checked again.
    UseHost { incoming: bool, host: String },
    /// The same for a name of another organisation than the server `asked` for. It can be
    /// the company that hosts the mail, or anyone on the way posing as the server with a
    /// certificate of their own, so picking it signs in to nothing.
    UseForeignHost {
        incoming: bool,
        host: String,
        asked: String,
    },
    /// Sign in to the JMAP server `host`, of another organization than the address's domain
    /// (`asked`), which only DNS names. It can be the company that hosts the mail, or
    /// anyone on the way, so picking it signs in to nothing either.
    UseForeignJmap { host: String, asked: String },
    /// Trust the certificate of a program on this computer (Proton Mail Bridge, say), by
    /// its SHA-256 fingerprint.
    Trust {
        incoming: bool,
        host: String,
        fingerprint: String,
    },
}

impl CertificateFix {
    /// Why it failed, saying what the button does.
    fn explain(&self, which: &str) -> SharedString {
        match self {
            CertificateFix::UseHost { host, .. } => t!(
                "accounts-certificate-other-name",
                which = which,
                name = host.clone()
            ),
            CertificateFix::UseForeignHost { host, asked, .. } => t!(
                "accounts-certificate-foreign-name",
                which = which,
                name = host.clone(),
                asked = asked.clone()
            ),
            CertificateFix::UseForeignJmap { host, asked } => t!(
                "accounts-jmap-foreign",
                name = host.clone(),
                asked = asked.clone()
            ),
            CertificateFix::Trust {
                host, fingerprint, ..
            } => t!(
                "accounts-certificate-local",
                which = which,
                host = host.clone(),
                fingerprint = grouped(fingerprint)
            ),
        }
    }

    /// The button's words.
    fn label(&self) -> SharedString {
        match self {
            CertificateFix::UseHost { host, .. }
            | CertificateFix::UseForeignHost { host, .. }
            | CertificateFix::UseForeignJmap { host, .. } => {
                t!("accounts-certificate-use-host", name = host.clone())
            }
            CertificateFix::Trust { .. } => t!("accounts-certificate-trust"),
        }
    }
}

/// A fingerprint as certificate viewers show it: uppercase pairs with colons between.
fn grouped(fingerprint: &str) -> String {
    fingerprint
        .as_bytes()
        .chunks(2)
        .map(|pair| String::from_utf8_lossy(pair).to_ascii_uppercase())
        .collect::<Vec<_>>()
        .join(":")
}

/// Whether a server's name is of the same organisation as the server `asked` for or the
/// address, by their registered domains (`mail::organisation`). No one else can have a
/// certificate for such a name.
fn same_organisation(name: &str, asked: &str, email: &str) -> bool {
    let domain = email.rsplit_once('@').map_or("", |(_, domain)| domain);
    mail::organisation(name).is_some_and(|theirs| {
        [asked, domain]
            .iter()
            .any(|ours| mail::organisation(ours).as_ref() == Some(&theirs))
    })
}

/// The fix to offer for a certificate `which` server ("incoming" or "outgoing") showed, if
/// there is one. For one that is for other names, the first of those names whose server
/// can be reached with its certificate checked, as the server is (TLS from the start), or
/// whose name is found (STARTTLS, which needs the protocol to reach): one of the same
/// organisation (`same_organisation`) before any other. No password goes there before the
/// user picks it. Network.
fn certificate_fix(
    email: &str,
    servers: &Servers,
    error: &anyhow::Error,
    which: &str,
) -> Option<CertificateFix> {
    use std::net::ToSocketAddrs as _;
    let incoming = which == "incoming";
    let server = if incoming {
        &servers.imap
    } else {
        &servers.smtp
    };
    match error.downcast_ref::<crate::tls::CertificateProblem>()? {
        crate::tls::CertificateProblem::OtherName { host, names } => {
            let kind = if incoming { "imap" } else { "smtp" };
            let (ours, foreign): (Vec<_>, Vec<_>) = crate::tls::names_to_try(names, host, kind)
                .into_iter()
                .partition(|name| same_organisation(name, host, email));
            ours.into_iter()
                .chain(foreign)
                .find(|name| match server.security {
                    Security::Tls => crate::tls::connect(name, server.port).is_ok(),
                    Security::StartTls => (name.as_str(), server.port)
                        .to_socket_addrs()
                        .is_ok_and(|mut found| found.next().is_some()),
                })
                .map(|name| {
                    if same_organisation(&name, host, email) {
                        CertificateFix::UseHost {
                            incoming,
                            host: name,
                        }
                    } else {
                        CertificateFix::UseForeignHost {
                            incoming,
                            host: name,
                            asked: host.clone(),
                        }
                    }
                })
        }
        crate::tls::CertificateProblem::Local { host, fingerprint } => {
            Some(CertificateFix::Trust {
                incoming,
                host: host.clone(),
                fingerprint: fingerprint.clone(),
            })
        }
    }
}

/// What a refused iCloud sign-in says for an address on the user's own domain.
fn icloud_custom_domain() -> SharedString {
    t!("accounts-icloud-custom-domain")
}

/// iCloud refused a sign-in for an iCloud+ custom domain (`email` is not an iCloud address,
/// though iCloud hosts its mail), under its own name: the custom address, or the part
/// before its @ (as Thunderbird's ISPDB has it). iCloud takes only the account's iCloud
/// address there. Another name typed already, the password is what is wrong.
fn icloud_wants_its_address(
    email: &str,
    servers: &Servers,
    provider: Option<AppPasswordProvider>,
) -> bool {
    let email = email.trim().to_ascii_lowercase();
    let username = servers.username.trim().to_ascii_lowercase();
    let on_icloud = email
        .rsplit_once('@')
        .is_some_and(|(_, domain)| matches!(domain, "icloud.com" | "me.com" | "mac.com"));
    let its_own = username == email
        || email
            .rsplit_once('@')
            .is_some_and(|(local, _)| username == local);
    provider == Some(AppPasswordProvider::Apple) && !on_icloud && its_own
}

/// The connection to an account with its own servers once it is signed in to (again):
/// built as at launch (`accounts::imap_connection`), so a Microsoft account reads its
/// shared mailboxes, kept in its settings, beside its own again. Nothing is asked of the
/// server.
fn signed_in(account: &AccountRef, credential: Credential) -> Option<Arc<mail::Client>> {
    nimbra_core::accounts::imap_connection(account, Some(credential))
}

fn refused(error: &anyhow::Error) -> bool {
    error.is::<mail::SignedOut>() || error.is::<crate::smtp::AuthFailed>()
}

/// Whose app password a refused sign-in wants, when that is why it was refused.
fn app_password(error: &anyhow::Error) -> Option<AppPasswordProvider> {
    error
        .downcast_ref::<mail::NeedsAppPassword>()
        .map(|needs| needs.0)
}

/// What to do when `provider`'s servers want an app password.
fn use_app_password(provider: AppPasswordProvider) -> SharedString {
    match provider {
        AppPasswordProvider::Google => t!("accounts-use-app-password-google"),
        AppPasswordProvider::Yahoo => t!("accounts-use-app-password-yahoo"),
        AppPasswordProvider::Aol => t!("accounts-use-app-password-aol"),
        AppPasswordProvider::Apple => t!("accounts-use-app-password-apple"),
    }
}

/// The help page on making an app password, at `provider`'s part.
fn app_password_help(provider: AppPasswordProvider) -> String {
    let part = match provider {
        AppPasswordProvider::Google => "gmail",
        AppPasswordProvider::Yahoo => "yahoo",
        AppPasswordProvider::Aol => "aol",
        AppPasswordProvider::Apple => "icloud",
    };
    format!("{APP_PASSWORD_HELP}#{part}")
}

const APP_PASSWORD_HELP: &str = "https://nimbra.me/help/app-passwords";

/// The form's Help: the app passwords page, on the section for `email`'s provider when the
/// page has one (Fastmail's when the form is for a Fastmail token).
fn help_for(email: &str, fastmail: bool) -> String {
    let domain = email
        .trim()
        .rsplit_once('@')
        .map(|(_, domain)| domain.to_ascii_lowercase())
        .unwrap_or_default();
    let part = match domain.as_str() {
        _ if fastmail => Some("fastmail"),
        "gmail.com" | "googlemail.com" => Some("gmail"),
        "icloud.com" | "me.com" | "mac.com" => Some("icloud"),
        "aol.com" | "aim.com" => Some("aol"),
        "ymail.com" | "rocketmail.com" => Some("yahoo"),
        d if d.starts_with("yahoo.") => Some("yahoo"),
        d if d.starts_with("fastmail.") => Some("fastmail"),
        _ => None,
    };
    match part {
        Some(part) => format!("{APP_PASSWORD_HELP}#{part}"),
        None => APP_PASSWORD_HELP.into(),
    }
}

/// Google's own page for making an app password (it needs 2-Step Verification on).
const GOOGLE_APP_PASSWORDS: &str = "https://myaccount.google.com/apppasswords";

/// Apple's account page, where Sign-In and Security has App-Specific Passwords.
const APPLE_ACCOUNT: &str = "https://account.apple.com";

/// What the button for `provider`'s app password says, and where it goes: Google's and
/// Apple's own pages; for the others, whose pages move, the help page at their part.
fn app_password_action(provider: AppPasswordProvider) -> (SharedString, String) {
    match provider {
        AppPasswordProvider::Google => (
            t!("accounts-make-app-password"),
            GOOGLE_APP_PASSWORDS.into(),
        ),
        AppPasswordProvider::Apple => (
            t!("accounts-make-app-specific-password"),
            APPLE_ACCOUNT.into(),
        ),
        AppPasswordProvider::Yahoo | AppPasswordProvider::Aol => {
            (t!("accounts-step-by-step"), app_password_help(provider))
        }
    }
}

/// A violet callout with a key: what a form needs (an app password, an API token) and
/// why, with `actions` (buttons to the provider's page) under it.
fn key_callout(t: &Theme, title: &str, body: &str, actions: Option<AnyElement>) -> AnyElement {
    div()
        // A group named by its title, its words as the description; its buttons inside.
        .id("account-lede")
        .role(Role::Group)
        .aria_label(title.to_string())
        .aria_description(body.to_string())
        .flex()
        .items_start()
        .gap(dp(10.))
        .px(dp(12.))
        .py(dp(11.))
        .rounded(dp(10.))
        .bg(t.violet.opacity(0.1))
        .border_1()
        .border_color(t.violet.opacity(0.3))
        .child(div().pt(dp(1.)).child(icon("key", 15., t.violet)))
        .child(
            div()
                .flex_1()
                .min_w(dp(0.))
                .flex()
                .flex_col()
                .gap(dp(2.))
                .child(
                    div()
                        .text_size(dp(13.))
                        .line_height(dp(18.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text)
                        .child(title.to_string()),
                )
                .child(
                    div()
                        .text_size(dp(12.5))
                        .line_height(dp(18.))
                        .text_color(t.text2)
                        .child(body.to_string()),
                )
                .children(
                    actions.map(|actions| div().mt(dp(8.)).min_w(dp(0.)).flex().child(actions)),
                ),
        )
        .into_any_element()
}

/// Makes `element` a stop the keyboard reaches, `press` doing what it does. Return or
/// Space presses it, bound in the sheet's own context (the deepest, so the key goes no
/// further, to page the reader or send the form); the binding takes the key before GPUI
/// would click the focused element, so a keyboard click is never counted, and a click is
/// the pointer's alone. Tab goes round the sheet over the main window and through Settings'
/// order there (`Nimbra::account_sheet_tab`).
fn keyed(
    element: Stateful<Div>,
    focus: &FocusHandle,
    press: impl Fn(&mut Nimbra, &mut Context<Nimbra>) + 'static,
    cx: &mut Context<Nimbra>,
) -> Stateful<Div> {
    let press = std::rc::Rc::new(press);
    let click = press.clone();
    let (next, prev) = (focus.clone(), focus.clone());
    element
        .key_context("AccountLink")
        .track_focus(focus)
        .cursor_pointer()
        .on_action(cx.listener(move |this, _: &LinkOpen, _, cx| press(this, cx)))
        .on_action(
            cx.listener(move |this, _: &LinkNext, _, cx| this.account_sheet_tab(&next, false, cx)),
        )
        .on_action(
            cx.listener(move |this, _: &LinkPrev, _, cx| this.account_sheet_tab(&prev, true, cx)),
        )
        .on_click(cx.listener(move |this, event: &gpui::ClickEvent, _, cx| {
            if !event.is_keyboard() {
                click(this, cx)
            }
        }))
}

/// A link that opens `url` in the browser (`keyed`).
fn as_link(
    element: Stateful<Div>,
    url: String,
    focus: &FocusHandle,
    cx: &mut Context<Nimbra>,
) -> AnyElement {
    keyed(element, focus, move |_, cx| cx.open_url(&url), cx).into_any_element()
}

/// The link under a form (Use a password instead, Use Google sign-in): the last stop in
/// the sheet's Tab order, underlined while it has the focus (`keyed`).
fn footer_link(
    element: Stateful<Div>,
    focus: &FocusHandle,
    bright: Hsla,
    press: impl Fn(&mut Nimbra, &mut Context<Nimbra>) + 'static,
    cx: &mut Context<Nimbra>,
) -> Stateful<Div> {
    keyed(element, focus, press, cx).focus(move |s| s.text_color(bright).underline())
}

/// A small framed button that opens `url` in the browser, with the arrow that says so.
fn link_button(
    t: &Theme,
    id: &'static str,
    label: SharedString,
    url: String,
    focus: &FocusHandle,
    cx: &mut Context<Nimbra>,
) -> AnyElement {
    let (lit, strong, accent) = (t.selected, t.border_strong, t.violet);
    let button = div()
        .id(id)
        .debug_selector(move || id.into())
        // It opens a page in the browser: a link, named by its words.
        .role(Role::Link)
        .aria_label(label.clone())
        .flex()
        // Never wider than the room it has: in a narrow sheet its words end in "…".
        .min_w(dp(0.))
        .max_w(gpui::relative(1.))
        .items_center()
        .gap(dp(5.))
        .pl(dp(10.))
        .pr(dp(8.))
        .py(dp(4.))
        .rounded(dp(8.))
        .bg(t.hover)
        .border_1()
        .border_color(strong)
        .text_size(dp(12.5))
        .line_height(dp(18.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(t.text)
        .hover(move |s| s.bg(lit))
        .active(|s| s.opacity(0.72))
        .focus(move |s| s.border_color(accent))
        .child(div().min_w(dp(0.)).truncate().child(label))
        .child(icon("external", 12., t.text2).flex_none());
    as_link(button, url, focus, cx)
}

/// The button under a certificate problem (`CertificateFix`): framed as `link_button`,
/// without the arrow, as it stays in the sheet. It applies the fix and checks again.
fn fix_button(
    t: &Theme,
    label: SharedString,
    focus: &FocusHandle,
    cx: &mut Context<Nimbra>,
) -> AnyElement {
    let (lit, strong, accent) = (t.selected, t.border_strong, t.violet);
    let button = div()
        .id("account-certificate-fix")
        .a11y_button(label.clone())
        .flex()
        .flex_none()
        .items_center()
        .px(dp(10.))
        .py(dp(4.))
        .rounded(dp(8.))
        .bg(t.hover)
        .border_1()
        .border_color(strong)
        .text_size(dp(12.5))
        .line_height(dp(18.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(t.text)
        .hover(move |s| s.bg(lit))
        .active(|s| s.opacity(0.72))
        .focus(move |s| s.border_color(accent))
        .child(label);
    keyed(button, focus, |this, cx| this.apply_certificate_fix(cx), cx).into_any_element()
}

/// A link in text, in the accent: underlined on hover and when the keyboard is on it.
fn text_link(
    t: &Theme,
    id: &'static str,
    label: SharedString,
    url: String,
    focus: &FocusHandle,
    cx: &mut Context<Nimbra>,
) -> AnyElement {
    let bright = t.text;
    let link = div()
        .id(id)
        .role(Role::Link)
        .aria_label(label.clone())
        .flex_none()
        .px(dp(2.))
        .rounded(dp(4.))
        .text_size(dp(12.5))
        .line_height(dp(18.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(t.violet)
        .hover(move |s| s.text_color(bright).underline())
        .focus(move |s| s.text_color(bright).underline())
        .child(label);
    as_link(link, url, focus, cx)
}

/// Microsoft's four squares, each `square` wide.
pub(super) fn microsoft_logo(square: f32) -> Div {
    let tile = |hex: u32| div().size(dp(square)).bg(gpui::rgb(hex));
    let row = |a: u32, b: u32| div().flex().gap(dp(1.)).child(tile(a)).child(tile(b));
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(dp(1.))
        .child(row(0xF25022, 0x7FBA00))
        .child(row(0x00A4EF, 0xFFB900))
}

/// Google, the mail glyph on the brand's colours and Microsoft, on raised tiles that
/// overlap, over a violet and rose glow: what can be added, at a glance. The middle one
/// sits higher and in front.
fn provider_fan(t: &Theme) -> AnyElement {
    const SIZE: f32 = 64.;
    const OVERLAP: f32 = 14.;
    const DROP: f32 = 10.;
    let side_shadow = shadow(c(0x000000, if t.dark { 0.35 } else { 0.12 }), 8., 22., -4.);
    let tile = |left: f32, top: f32, logo: AnyElement, front: bool| {
        let tile = div()
            .absolute()
            .left(dp(left))
            .size(dp(SIZE))
            .flex()
            .items_center()
            .justify_center()
            .rounded(dp(19.))
            .border_1()
            .border_color(t.border_strong)
            .child(logo);
        let tile = if front {
            tile.bg(crate::ui::brand_fill()).shadow(vec![
                shadow(
                    c(crate::theme::primary().0, if t.dark { 0.55 } else { 0.4 }),
                    12.,
                    56.,
                    -4.,
                ),
                shadow(
                    c(crate::theme::primary().1, if t.dark { 0.3 } else { 0.22 }),
                    24.,
                    80.,
                    -8.,
                ),
            ])
        } else {
            tile.bg(t.raised).shadow(vec![side_shadow.clone()])
        };
        tile.top(dp(top)).into_any_element()
    };
    let step = SIZE - OVERLAP;
    div()
        .relative()
        .flex_none()
        .w(dp(SIZE + 2. * step))
        .h(dp(SIZE + DROP))
        // The front tile last, so it is drawn over the others.
        .child(tile(
            0.,
            DROP,
            gpui::img(GOOGLE_LOGO.clone())
                .size(dp(28.))
                .into_any_element(),
            false,
        ))
        .child(tile(
            2. * step,
            DROP,
            microsoft_logo(12.).into_any_element(),
            false,
        ))
        .child(tile(
            step,
            0.,
            icon("mail", 28., gpui::white()).into_any_element(),
            true,
        ))
        .into_any_element()
}

/// A way to add an account: its logo on a tile, its name and what it covers, and a
/// chevron (turning while it signs in). A stop chosen with Return or Space (`keyed`); the
/// one with the keyboard looks as the one under the pointer does.
#[allow(clippy::too_many_arguments)]
fn provider_card(
    t: &Theme,
    fill: Hsla,
    choice: Choice,
    title: &str,
    detail: &str,
    logo: AnyElement,
    working: bool,
    disabled: bool,
    focus: &FocusHandle,
    cx: &mut Context<Nimbra>,
) -> AnyElement {
    let (lit, strong) = (t.selected, t.border_strong);
    let end = if working {
        crate::ui::spinning(icon("reload", 15., t.text3), Duration::from_millis(900))
            .into_any_element()
    } else {
        icon("next", 15., t.text3).into_any_element()
    };
    let card = div()
        .id(("account-choice", choice.index()))
        .debug_selector(move || format!("account-choice-{}", choice.index()))
        // A button named by the provider, what it covers as its description.
        .a11y_button(title.to_string())
        .aria_description(detail.to_string())
        .aria_disabled(disabled)
        .flex()
        .items_center()
        // Never wider than the column: its words wrap (two lines, then "…") instead.
        .w_full()
        .min_w(dp(0.))
        .gap(dp(14.))
        .p(dp(14.))
        .rounded(dp(16.))
        .bg(fill)
        .border_1()
        .border_color(t.border)
        .when(disabled, |d| d.opacity(0.5))
        .when(!disabled, |d| {
            d.cursor_pointer()
                .hover(move |s| s.bg(lit).border_color(strong))
                .active(|s| s.opacity(0.8))
        })
        .focus(move |s| s.bg(lit).border_color(strong))
        .child(
            div()
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .size(dp(42.))
                .rounded(dp(12.))
                .bg(t.raised)
                .border_1()
                .border_color(t.border)
                .child(logo),
        )
        .child(
            div()
                .flex_1()
                .min_w(dp(0.))
                .flex()
                .flex_col()
                .gap(dp(3.))
                // Left aligned wherever the cards sit: the welcome screen centers its text.
                .text_left()
                .child(
                    div()
                        .text_size(dp(14.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text)
                        .child(title.to_string()),
                )
                // Three lines at most, then "…" (a narrow window).
                .child(
                    meta(detail.to_string(), t.text3)
                        .line_clamp(3)
                        .text_ellipsis(),
                ),
        )
        .child(
            div()
                .flex_none()
                .w(dp(18.))
                .flex()
                .justify_center()
                .child(end),
        );
    keyed(
        card,
        focus,
        move |this, cx| this.choose_account(choice, cx),
        cx,
    )
    .into_any_element()
}

actions!(
    account_link,
    [
        /// Tab on one of the Add account sheet's links: the next stop.
        LinkNext,
        /// Shift-Tab on it: the field before.
        LinkPrev,
        /// Space or Return on it: pressed (`keyed`).
        LinkOpen,
        /// ← on a security switch: SSL/TLS.
        SecurityTls,
        /// → on it: STARTTLS.
        SecurityStartTls,
        /// ← on the manual protocol switch: IMAP.
        ProtocolImap,
        /// → on it: JMAP.
        ProtocolJmap,
    ]
);

/// The keys of the Add account sheet's stops, in their own context (the deepest, so Space
/// and Return press them rather than page the reader or send the form), and the cards' and
/// security switches' arrows.
pub(crate) fn link_bindings() -> Vec<gpui::KeyBinding> {
    let context = Some("AccountLink");
    let cards = Some("AccountChoice");
    vec![
        gpui::KeyBinding::new("tab", LinkNext, context),
        gpui::KeyBinding::new("shift-tab", LinkPrev, context),
        gpui::KeyBinding::new("space", LinkOpen, context),
        gpui::KeyBinding::new("enter", LinkOpen, context),
        gpui::KeyBinding::new("down", ChoiceNext, cards),
        gpui::KeyBinding::new("up", ChoicePrev, cards),
        gpui::KeyBinding::new("left", SecurityTls, Some("AccountSecurity")),
        gpui::KeyBinding::new("right", SecurityStartTls, Some("AccountSecurity")),
        gpui::KeyBinding::new("left", ProtocolImap, Some("AccountProtocol")),
        gpui::KeyBinding::new("right", ProtocolJmap, Some("AccountProtocol")),
    ]
}

/// What the sheet says went wrong, and whose app password it wants, if that is why (a
/// button to make one is shown with it).
struct Problem {
    text: SharedString,
    app_password: Option<AppPasswordProvider>,
    /// A certificate the user can decide on: its button is shown.
    fix: Option<CertificateFix>,
}

impl<T: Into<SharedString>> From<T> for Problem {
    fn from(text: T) -> Self {
        Problem {
            text: text.into(),
            app_password: None,
            fix: None,
        }
    }
}

/// A readable reason a server refused. `which` is "incoming" (IMAP) or "outgoing" (SMTP).
fn explain(error: &anyhow::Error, which: &str, gmail: bool) -> SharedString {
    if let Some(provider) = app_password(error) {
        use_app_password(provider)
    } else if refused(error) {
        // The server's own words, when it gave a reason ("enable IMAP first"). Gmail's add
        // nothing to this.
        let reason = error
            .downcast_ref::<crate::imap_mail::ServerSaid>()
            .filter(|_| !gmail)
            .map(|said| said.0.trim().to_string())
            .filter(|said| !said.is_empty())
            .map(|said| t!("accounts-server-said", said = said).to_string())
            .unwrap_or_default();
        t!("accounts-server-refused", which = which, reason = reason)
    } else if error.is::<mail::Offline>() {
        t!("accounts-server-not-reached", which = which)
    } else {
        t!(
            "accounts-server-error",
            which = which,
            error = error_text(error)
        )
    }
}

/// Servers to start from when none were found: imap. and smtp. of the address's domain.
fn guess(email: &str) -> Servers {
    let domain = email.rsplit_once('@').map_or("", |(_, d)| d);
    Servers {
        username: email.to_string(),
        imap: Server::new(&format!("imap.{domain}"), 993, Security::Tls),
        smtp: Server::new(&format!("smtp.{domain}"), 465, Security::Tls),
    }
}

/// Why an address cannot be added: it is here already, signed in with Google or with its
/// own servers. Not when it is turned off and signs in as `kind`: adding it again turns it
/// back on (`back_on`).
fn already_here(settings: &Settings, email: &str, kind: Kind) -> Option<SharedString> {
    let existing = settings
        .accounts
        .iter()
        .find(|a| a.email.eq_ignore_ascii_case(email.trim()))?;
    if back_on(settings, email, kind).is_some() {
        return None;
    }
    Some(if existing.kind() == nimbra_core::accounts::Kind::Gmail {
        t!("accounts-already-with-google")
    } else {
        t!("accounts-already-there")
    })
}

/// The account turned off that adding `email` again as `kind` turns back on, with the
/// sign-in just made, as Google's sign-in does (`remember_account`).
fn back_on(settings: &Settings, email: &str, kind: Kind) -> Option<String> {
    settings
        .accounts
        .iter()
        .find(|a| {
            settings.is_off(&a.id) && a.kind() == kind && a.email.eq_ignore_ascii_case(email.trim())
        })
        .map(|a| a.id.clone())
}

/// A way to add an account, as the sheet's first step offers it.
#[derive(Clone, Copy, PartialEq)]
enum Choice {
    Google,
    Microsoft,
    Proton,
    Other,
}

impl Choice {
    /// Its place in `AccountSheet::choices`.
    fn index(self) -> usize {
        match self {
            Choice::Google => 0,
            Choice::Microsoft => 1,
            Choice::Other => 2,
            Choice::Proton => 3,
        }
    }
}

actions!(
    account_choice,
    [
        /// ↓ on an Add account card: the next one.
        ChoiceNext,
        /// ↑ on it: the one before.
        ChoicePrev,
    ]
);

impl Nimbra {
    /// The cards shown, in order: Microsoft only where its sign-in is set up.
    fn account_choices(&self) -> Vec<Choice> {
        let mut choices = vec![Choice::Google];
        if self.microsoft.is_some() {
            choices.push(Choice::Microsoft);
        }
        choices.extend([Choice::Proton, Choice::Other]);
        choices
    }

    /// Gives `focus` the keyboard in the window the sheet is shown in.
    fn account_sheet_focus(&mut self, focus: FocusHandle) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        if sheet.in_settings {
            sheet.focus = Some(focus);
        } else {
            self.pending_focus = Some(focus);
        }
    }

    /// Google and Microsoft sign in in the browser; another address shows the form.
    fn choose_account(&mut self, choice: Choice, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        // Another card while Microsoft's sign-in is waited for: that wait is given up (the
        // browser can't say it was closed). Microsoft's again opens its page again.
        if sheet.microsoft {
            self.cancel_microsoft(cx);
        }
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        if sheet.busy {
            return;
        }
        match choice {
            Choice::Google if GOOGLE_SIGN_IN_FOR_NEW => {
                self.close_account_sheet(cx);
                self.add_google_account(cx);
            }
            Choice::Google => {
                sheet.choosing = false;
                sheet.gmail = true;
                sheet.error = None;
                sheet
                    .email
                    .update(cx, |input, cx| input.set_placeholder("you@gmail.com", cx));
                sheet.password.update(cx, |input, cx| {
                    input.set_placeholder(&t!("accounts-app-password-hint"), cx)
                });
                let email = sheet.email.read(cx).focus_handle(cx);
                self.account_sheet_focus(email);
                cx.notify();
            }
            Choice::Microsoft => self.continue_with_microsoft(cx),
            Choice::Proton => {
                sheet.choosing = false;
                sheet.proton = Some(proton::Form::default());
                sheet.error = None;
                sheet
                    .email
                    .update(cx, |input, cx| input.set_placeholder("you@proton.me", cx));
                let email = sheet.email.read(cx).focus_handle(cx);
                self.account_sheet_focus(email);
                cx.notify();
            }
            Choice::Other => {
                sheet.choosing = false;
                sheet.error = None;
                let email = sheet.email.read(cx).focus_handle(cx);
                self.account_sheet_focus(email);
                cx.notify();
            }
        }
    }

    /// Stops waiting for Microsoft's sign-in in the browser (Cancel, or another card): a
    /// sign-in finished there later is dropped. The engine's own wait ends by itself.
    fn cancel_microsoft(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        if !sheet.microsoft {
            return;
        }
        sheet.busy = false;
        sheet.microsoft = false;
        sheet.attempt = next_attempt();
        cx.notify();
    }

    /// Straight to the Gmail form (Add Gmail, on the first-run screen).
    pub(super) fn open_account_sheet_for_gmail(&mut self, cx: &mut Context<Self>) {
        self.open_account_sheet(None, cx);
        self.choose_account(Choice::Google, cx);
    }

    /// Google's own sign-in, for an account that used it before (it takes no new place
    /// under Google's cap): from the Gmail form's "Use Google sign-in".
    fn use_google_sign_in(&mut self, cx: &mut Context<Self>) {
        self.close_account_sheet(cx);
        self.add_google_account(cx);
    }

    /// Straight to the form (Use another address, on the signed-out page).
    pub(super) fn open_account_sheet_for_address(&mut self, cx: &mut Context<Self>) {
        self.open_account_sheet(None, cx);
        self.choose_account(Choice::Other, cx);
    }

    /// Back from the form to the cards: a fresh start, as the wrong way in was picked.
    /// Everything typed goes (the password is not kept once the form is left, and the
    /// address would be Microsoft's sign-in hint), the server fields are hidden again, and
    /// a check under way is dropped.
    fn back_to_account_choices(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        sheet.choosing = true;
        sheet.error = None;
        for input in [
            &sheet.email,
            &sheet.password,
            &sheet.jmap_url,
            &sheet.username,
            &sheet.imap_host,
            &sheet.imap_port,
            &sheet.smtp_host,
            &sheet.smtp_port,
            &sheet.smtp_username,
            &sheet.smtp_password,
            &sheet.second,
        ] {
            input.update(cx, |input, cx| input.set(String::new(), 0, cx));
        }
        sheet.manual = false;
        sheet.smtp_login = false;
        sheet.imap_security = Security::Tls;
        sheet.smtp_security = Security::Tls;
        sheet.slid = [(None, 0); 2];
        sheet.protocol_slid = (None, 0);
        sheet.looked_up = None;
        sheet.discovered_jmap = None;
        sheet.chose_password = None;
        if sheet.gmail || sheet.jmap || sheet.proton.is_some() {
            sheet.gmail = false;
            sheet.proton = None;
            sheet.use_password(cx);
        }
        if sheet.busy {
            sheet.busy = false;
            sheet.microsoft = false;
            sheet.attempt = next_attempt();
        }
        let first = sheet.choices[0].clone();
        self.account_sheet_focus(first);
        cx.notify();
    }

    /// ↓ and ↑ on the cards, in either window: the next card or the one before, round.
    fn account_choice_step(&mut self, back: bool, window: &Window, cx: &mut Context<Self>) {
        let choices = self.account_choices();
        let Some(sheet) = &self.account_sheet else {
            return;
        };
        let order = sheet.card_order(&choices);
        if let Some(from) = order.iter().find(|focus| focus.is_focused(window)).cloned() {
            self.account_sheet_step(&order, &from, back, cx);
        }
    }

    /// The cards, with what goes wrong or is waited for under them: the same over the
    /// main window and in Settings. `fill` is the cards' own background.
    pub(super) fn account_choice_cards(
        &self,
        t: &Theme,
        fill: Hsla,
        cx: &mut Context<Self>,
    ) -> Div {
        let Some(sheet) = &self.account_sheet else {
            return div();
        };
        let cards = self
            .account_choices()
            .into_iter()
            .map(|choice| {
                let (title, detail, logo): (SharedString, SharedString, AnyElement) = match choice {
                    Choice::Google => (
                        "Google".into(),
                        if GOOGLE_SIGN_IN_FOR_NEW {
                            t!("accounts-card-google")
                        } else {
                            t!("accounts-card-google-app-password")
                        },
                        gpui::img(GOOGLE_LOGO.clone())
                            .size(dp(20.))
                            .into_any_element(),
                    ),
                    Choice::Microsoft => (
                        "Microsoft".into(),
                        t!("accounts-card-microsoft"),
                        microsoft_logo(9.).into_any_element(),
                    ),
                    Choice::Proton => (
                        PROTON.into(),
                        t!("accounts-card-proton"),
                        proton_logo(21.).into_any_element(),
                    ),
                    Choice::Other => (
                        t!("accounts-another-address"),
                        t!("accounts-card-other"),
                        icon("mail", 19., t.violet).into_any_element(),
                    ),
                };
                let working = choice == Choice::Microsoft && sheet.microsoft;
                provider_card(
                    t,
                    fill,
                    choice,
                    &title,
                    &detail,
                    logo,
                    working,
                    // Waiting for Microsoft leaves every card open: one stops that wait.
                    sheet.busy && !sheet.microsoft,
                    &sheet.choices[choice.index()],
                    cx,
                )
            })
            .collect::<Vec<_>>();
        let below = match &sheet.error {
            // An open form shows its error itself: only the cards' own goes under them.
            Some(error) if sheet.choosing => Some(
                div()
                    .id("account-error")
                    .role(Role::Alert)
                    .aria_live(gpui::Live::Assertive)
                    .aria_label(error.text.clone())
                    .child(error_callout(t, &error.text, None))
                    .into_any_element(),
            ),
            Some(_) => None,
            None if sheet.microsoft => {
                let bright = t.text;
                Some(
                    div()
                        .flex()
                        .items_center()
                        .gap(dp(6.))
                        .child(
                            meta(t!("accounts-finish-microsoft"), t.text3)
                                .id("account-microsoft-waiting")
                                .role(Role::Status)
                                .aria_live(gpui::Live::Polite)
                                .aria_label(t!("accounts-finish-microsoft")),
                        )
                        .child(
                            div()
                                .id("account-microsoft-cancel")
                                .a11y_button(t!("app-cancel"))
                                .text_size(dp(12.))
                                .line_height(dp(16.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.violet)
                                .cursor_pointer()
                                .hover(move |s| s.text_color(bright).underline())
                                .child(t!("app-cancel"))
                                .on_click(cx.listener(|this, _, _, cx| this.cancel_microsoft(cx))),
                        )
                        .into_any_element(),
                )
            }
            None => None,
        };
        div()
            .key_context("AccountChoice")
            .on_action(cx.listener(|this, _: &ChoiceNext, window, cx| {
                this.account_choice_step(false, window, cx)
            }))
            .on_action(cx.listener(|this, _: &ChoicePrev, window, cx| {
                this.account_choice_step(true, window, cx)
            }))
            .w_full()
            .min_w(dp(0.))
            .flex()
            .flex_col()
            .gap(dp(10.))
            .children(cards)
            .children(below)
    }

    /// What the form is for, under its title: another address's providers, or, for
    /// Gmail, a callout on why it takes an app password, with a button to Google's page
    /// for one and a link to the steps (Tab stops after the fields).
    fn account_form_lede(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let Some(sheet) = &self.account_sheet else {
            return div().into_any_element();
        };
        if let Some(form) = &sheet.proton {
            return self
                .proton_lede(t, form, cx)
                .unwrap_or_else(|| div().into_any_element());
        }
        if sheet.jmap && (!sheet.manual || sheet.conversion.is_some()) {
            let actions = sheet.fastmail.then(|| {
                link_button(
                    t,
                    "account-api-token",
                    t!("accounts-make-api-token"),
                    FASTMAIL_TOKENS.into(),
                    &sheet.how,
                    cx,
                )
            });
            if let Some(conversion) = &sheet.conversion {
                let address = sheet.email.read(cx).text();
                let host = conversion
                    .server
                    .session_url
                    .trim_start_matches("https://")
                    .split('/')
                    .next()
                    .unwrap_or_default();
                return key_callout(t, &address, host, actions);
            }
            let (title, body) = if sheet.fastmail {
                (t!("accounts-fastmail-title"), t!("accounts-fastmail-body"))
            } else {
                (t!("accounts-jmap-title"), t!("accounts-jmap-body"))
            };
            return key_callout(t, &title, &body, actions);
        }
        if !sheet.gmail {
            return meta(t!("accounts-card-other"), t.text3)
                .id("account-lede")
                .role(Role::Paragraph)
                .aria_label(t!("accounts-card-other"))
                .into_any_element();
        }
        let (title, body) = (
            t!("accounts-google-review-title"),
            t!("accounts-google-review-body"),
        );
        let (label, url) = app_password_action(AppPasswordProvider::Google);
        key_callout(
            t,
            &title,
            &body,
            Some(
                div()
                    .w_full()
                    .min_w(dp(0.))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(dp(12.))
                    .child(link_button(
                        t,
                        "account-app-password",
                        label,
                        url,
                        &sheet.how,
                        cx,
                    ))
                    .child(text_link(
                        t,
                        "account-app-password-help",
                        t!("accounts-step-by-step"),
                        app_password_help(AppPasswordProvider::Google),
                        &sheet.steps,
                        cx,
                    ))
                    .into_any_element(),
            ),
        )
    }

    /// Asks whether the address typed has a JMAP server once it leaves its field, as iOS
    /// does: if it has and no password is typed, the password field takes an API token
    /// instead. An address changed to one without JMAP goes back to the password. Network,
    /// off the main thread (none for Fastmail's own domains).
    fn look_up_jmap(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        if !sheet.may_switch_to_token() {
            return;
        }
        let email = sheet.email.read(cx).text().trim().to_lowercase();
        if !mail::is_address(&email) || sheet.looked_up.as_deref() == Some(email.as_str()) {
            return;
        }
        sheet.looked_up = Some(email.clone());
        cx.spawn(async move |this, cx| {
            let address = email.clone();
            let found = cx
                .background_executor()
                .spawn(async move { crate::jmap::discover(&address).ok().flatten() })
                .await;
            this.update(cx, |this, cx| this.jmap_looked_up(&email, found, cx))
                .ok();
        })
        .detach();
    }

    /// What `look_up_jmap` found for `email` (`None`: no JMAP).
    fn jmap_looked_up(
        &mut self,
        email: &str,
        found: Option<crate::jmap::Discovered>,
        cx: &mut Context<Self>,
    ) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        // The address changed, the form was left, or a check started meanwhile.
        let typed = sheet.email.read(cx).text().trim().to_lowercase();
        if !sheet.may_switch_to_token() || typed != email {
            return;
        }
        let password_typed = !sheet.password.read(cx).text().is_empty();
        match found {
            Some(found) if sheet.chose_password.as_deref() == Some(email) => {
                sheet.discovered_jmap = Some((email.to_string(), found));
                return;
            }
            Some(found) if sheet.jmap => {
                sheet.fastmail = found.fastmail;
                sheet.discovered_jmap = Some((email.to_string(), found));
            }
            // A password typed already goes on over IMAP for Fastmail (an app password), as
            // Continue would take it; another JMAP server takes it as it is.
            Some(found) if found.fastmail && password_typed => {
                sheet.discovered_jmap = Some((email.to_string(), found));
                return;
            }
            Some(found) => {
                let fastmail = found.fastmail;
                sheet.discovered_jmap = Some((email.to_string(), found));
                sheet.use_jmap(fastmail, cx);
            }
            None if sheet.jmap => {
                sheet.discovered_jmap = None;
                sheet.use_password(cx);
            }
            None => {
                sheet.discovered_jmap = None;
                return;
            }
        }
        cx.notify();
    }

    /// "Use a password instead": the address goes in over IMAP after all.
    fn use_password_instead(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        sheet.chose_password = Some(sheet.email.read(cx).text().trim().to_lowercase());
        sheet.use_password(cx);
        let password = sheet.password.read(cx).focus_handle(cx);
        self.account_sheet_focus(password);
        cx.notify();
    }

    /// "Use an API token instead": back to the token, for an address with JMAP.
    fn use_token_instead(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        sheet.chose_password = None;
        let typed = sheet.email.read(cx).text().trim().to_lowercase();
        let cached = sheet
            .discovered_jmap
            .as_ref()
            .filter(|(addr, _)| addr == &typed)
            .map(|(_, found)| found.fastmail);
        if let Some(fastmail) = cached {
            sheet.use_jmap(fastmail, cx);
            let password = sheet.password.read(cx).focus_handle(cx);
            self.account_sheet_focus(password);
            cx.notify();
            return;
        }
        sheet.looked_up = None;
        let password = sheet.password.read(cx).focus_handle(cx);
        self.account_sheet_focus(password);
        self.look_up_jmap(cx);
        cx.notify();
    }

    /// Whether a link shows under the form (`sign_in_switch_link`, `google_sign_in_link`).
    fn footer_link_shown(&self) -> bool {
        let Some(sheet) = &self.account_sheet else {
            return false;
        };
        if sheet.gmail {
            return self.config.is_some();
        }
        if sheet.for_account.is_some() || sheet.choosing || sheet.manual || sheet.proton.is_some() {
            return false;
        }
        true
    }

    /// Under the form, past a line: a password instead of the API token for an address
    /// with JMAP, the token again once a password was chosen for it, or manual server
    /// setup when adding another address.
    fn sign_in_switch_link(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        #[derive(Clone, Copy)]
        enum FooterAction {
            UseImap,
            UseJmap,
            Manual,
        }
        let sheet = self.account_sheet.as_ref()?;
        if sheet.for_account.is_some()
            || sheet.choosing
            || sheet.gmail
            || sheet.manual
            || sheet.proton.is_some()
        {
            return None;
        }
        let typed = sheet.email.read(cx).text().trim().to_lowercase();
        let (question, label, action) = if sheet.jmap && sheet.fastmail {
            (
                t!("accounts-rather-imap"),
                t!("accounts-use-password-instead"),
                FooterAction::UseImap,
            )
        } else if sheet.jmap {
            (
                t!("accounts-rather-imap"),
                t!("accounts-use-imap-instead"),
                FooterAction::UseImap,
            )
        } else if sheet.chose_password.as_deref() == Some(typed.as_str()) && sheet.fastmail {
            (
                t!("accounts-takes-tokens"),
                t!("accounts-use-token-instead"),
                FooterAction::UseJmap,
            )
        } else if sheet.chose_password.as_deref() == Some(typed.as_str()) {
            (
                t!("accounts-has-jmap"),
                t!("accounts-use-jmap-instead"),
                FooterAction::UseJmap,
            )
        } else {
            (
                t!("accounts-manual-prompt"),
                t!("accounts-manual-setup"),
                FooterAction::Manual,
            )
        };
        let bright = t.text;
        Some(
            div()
                .flex()
                .flex_wrap()
                .justify_center()
                .gap(dp(4.))
                .pt(dp(14.))
                .border_t_1()
                .border_color(t.border)
                .text_size(dp(12.5))
                .text_color(t.text3)
                .child(question.clone())
                .child(
                    div()
                        .id("account-sign-in-switch")
                        // A button (it changes the form), the question before it as its
                        // description.
                        .a11y_button(label.clone())
                        .aria_description(question)
                        .map(|d| {
                            footer_link(
                                d,
                                &sheet.other_way,
                                bright,
                                move |this, cx| match action {
                                    FooterAction::UseJmap => this.use_token_instead(cx),
                                    FooterAction::UseImap => this.use_password_instead(cx),
                                    FooterAction::Manual => this.open_manual_setup(cx),
                                },
                                cx,
                            )
                        })
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.violet)
                        .hover(move |s| s.text_color(bright).underline())
                        .child(label),
                )
                .into_any_element(),
        )
    }

    /// Under the Gmail form, past a line: Google's own sign-in, for an account that used it before
    /// (it takes no new place under Google's cap). Only where that sign-in is set up.
    fn google_sign_in_link(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let sheet = self.account_sheet.as_ref()?;
        if !sheet.gmail || self.config.is_none() {
            return None;
        }
        let bright = t.text;
        Some(
            // Over a hairline: another way in, apart from the form.
            div()
                .flex()
                .justify_center()
                .gap(dp(4.))
                .pt(dp(14.))
                .border_t_1()
                .border_color(t.border)
                .text_size(dp(12.5))
                .text_color(t.text3)
                .child(t!("app-google-before"))
                .child(
                    div()
                        .id("account-google-sign-in")
                        .a11y_button(t!("app-use-google-sign-in"))
                        .aria_description(t!("app-google-before"))
                        .map(|d| {
                            footer_link(
                                d,
                                &sheet.other_way,
                                bright,
                                |this, cx| this.use_google_sign_in(cx),
                                cx,
                            )
                        })
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.violet)
                        .hover(move |s| s.text_color(bright).underline())
                        .child(t!("app-use-google-sign-in")),
                )
                .into_any_element(),
        )
    }
}

impl AccountSheet {
    /// The cards' stops, in the order shown.
    fn card_order(&self, choices: &[Choice]) -> Vec<FocusHandle> {
        choices
            .iter()
            .map(|choice| self.choices[choice.index()].clone())
            .collect()
    }

    /// The form's stops over the main window, in order: the fields shown, then the links
    /// (`footer`: the one under the form shows).
    fn form_order(&self, footer: bool, cx: &App) -> Vec<FocusHandle> {
        let focus = |input: &Entity<TextInput>| input.read(cx).focus_handle(cx);
        let mut order = vec![focus(if self.asks_second() {
            &self.second
        } else {
            &self.password
        })];
        if self.asks_email() {
            order.insert(0, focus(&self.email));
        }
        if self.manual {
            if self.for_account.is_none() && !self.gmail {
                order.push(self.protocol.clone());
            }
            if self.jmap {
                order.extend([focus(&self.jmap_url), focus(&self.username)]);
            } else {
                order.extend([
                    focus(&self.username),
                    focus(&self.imap_host),
                    focus(&self.imap_port),
                    self.security[0].clone(),
                    focus(&self.smtp_host),
                    focus(&self.smtp_port),
                    self.security[1].clone(),
                    self.smtp_login_switch.clone(),
                ]);
                if self.smtp_login {
                    order.extend([focus(&self.smtp_username), focus(&self.smtp_password)]);
                }
            }
        }
        if self.gmail {
            order.extend([self.how.clone(), self.steps.clone()]);
        } else if (self.jmap && self.fastmail)
            || self.app_password().is_some()
            || self.certificate_fix().is_some()
            || self.asks_human()
        {
            order.push(self.how.clone());
        }
        if footer {
            order.push(self.other_way.clone());
        }
        order
    }

    /// The address is typed here: not for a conversion, nor once Proton's sign-in has it.
    fn asks_email(&self) -> bool {
        self.conversion.is_none()
            && !self.asks_second()
            && (self.proton.is_none() || self.for_account.is_none())
    }

    /// Proton asks for a code or the mailbox's password, in place of the first fields.
    fn asks_second(&self) -> bool {
        self.proton.as_ref().is_some_and(|form| form.ask.second())
    }

    /// Proton asks for a CAPTCHA: the button to its page shows.
    fn asks_human(&self) -> bool {
        let form = self.proton.as_ref();
        form.is_some_and(|form| form.ask == proton::Ask::Human)
    }

    /// The JMAP server of another organization agreed to for `email`, if one was.
    fn agreed_host(&self, email: &str) -> Option<String> {
        self.agreed
            .as_ref()
            .filter(|(address, _)| *address == email.trim().to_lowercase())
            .map(|(_, host)| host.clone())
    }

    /// Turns the form into the JMAP one (`fastmail`: Fastmail's, with the API token in the
    /// password field). The address typed stays; a password typed goes for Fastmail and
    /// stays for any other server, which takes it.
    fn use_jmap(&mut self, fastmail: bool, cx: &mut Context<Nimbra>) {
        self.jmap = true;
        self.fastmail = fastmail;
        self.gmail = false;
        self.manual = false;
        self.error = None;
        if fastmail {
            self.email.update(cx, |input, cx| {
                input.set_placeholder("you@fastmail.com", cx)
            });
        }
        self.password.update(cx, |input, cx| {
            if fastmail {
                input.set(String::new(), 0, cx);
            }
            input.set_placeholder(
                &if fastmail {
                    token_hint()
                } else {
                    secret_hint()
                },
                cx,
            );
        });
    }

    /// A new account's address form, not waiting on a check: where finding JMAP for the
    /// address typed may turn the password field into an API token.
    fn may_switch_to_token(&self) -> bool {
        self.for_account.is_none()
            && self.proton.is_none()
            && !self.choosing
            && !self.gmail
            && !self.manual
            && !self.busy
    }

    /// Back to the password form from the JMAP one: the address stays, a token typed goes.
    fn use_password(&mut self, cx: &mut Context<Nimbra>) {
        self.jmap = false;
        self.error = None;
        self.email
            .update(cx, |input, cx| input.set_placeholder("you@example.com", cx));
        self.password.update(cx, |input, cx| {
            input.set(String::new(), 0, cx);
            input.set_placeholder(&t!("accounts-password-hint"), cx);
        });
    }

    /// Whose app password the message shown asks for (its button is shown).
    fn app_password(&self) -> Option<AppPasswordProvider> {
        self.error.as_ref().and_then(|error| error.app_password)
    }

    /// The certificate fix the message shown offers (its button is shown).
    fn certificate_fix(&self) -> Option<&CertificateFix> {
        self.error.as_ref().and_then(|error| error.fix.as_ref())
    }

    /// Puts the cursor in the User name field, to type it.
    fn type_username(&mut self, pending_focus: &mut Option<FocusHandle>, cx: &mut Context<Nimbra>) {
        let focus = self.username.read(cx).focus_handle(cx);
        // The window the form is in takes it (see `focus`).
        if self.in_settings {
            self.focus = Some(focus);
        } else {
            *pending_focus = Some(focus);
        }
    }

    /// Puts the keyboard in the password field, its text selected to type over.
    fn retype_password(
        &mut self,
        pending_focus: &mut Option<FocusHandle>,
        cx: &mut Context<Nimbra>,
    ) {
        let input = self.password.clone();
        self.retype(&input, pending_focus, cx);
    }

    /// Puts the keyboard in `input`, its text selected to type over.
    fn retype(
        &mut self,
        input: &Entity<TextInput>,
        pending_focus: &mut Option<FocusHandle>,
        cx: &mut Context<Nimbra>,
    ) {
        input.update(cx, |input, cx| input.select_all_text(cx));
        let focus = input.read(cx).focus_handle(cx);
        // The window the form is in takes it (see `focus`).
        if self.in_settings {
            self.focus = Some(focus);
        } else {
            *pending_focus = Some(focus);
        }
    }
}

/// Puts servers in the sheet's fields.
fn fill(sheet: &mut AccountSheet, servers: &Servers, cx: &mut Context<Nimbra>) {
    sheet.imap_security = servers.imap.security;
    sheet.smtp_security = servers.smtp.security;
    sheet.certificates = (
        servers.imap.certificate.clone(),
        servers.smtp.certificate.clone(),
    );
    for (input, text) in [
        (&sheet.username, servers.username.clone()),
        (&sheet.imap_host, servers.imap.host.clone()),
        (&sheet.imap_port, servers.imap.port.to_string()),
        (&sheet.smtp_host, servers.smtp.host.clone()),
        (&sheet.smtp_port, servers.smtp.port.to_string()),
    ] {
        input.update(cx, |input, cx| input.set(text, usize::MAX, cx));
    }
}

/// The servers typed in the sheet, checked.
fn typed_servers(sheet: &AccountSheet, cx: &mut Context<Nimbra>) -> anyhow::Result<Servers> {
    let port = |input: &Entity<TextInput>, which: &str| -> anyhow::Result<u16> {
        input
            .read(cx)
            .text()
            .trim()
            .parse::<u16>()
            .ok()
            .filter(|p| *p > 0)
            .ok_or_else(|| anyhow::anyhow!(t!("accounts-port-number", which = which).to_string()))
    };
    let trusting = |server: Server, certificate: &Option<String>| match certificate {
        Some(fingerprint) => server.trusting(fingerprint),
        None => server,
    };
    let servers = Servers {
        username: sheet.username.read(cx).text().trim().to_string(),
        imap: trusting(
            Server::new(
                &sheet.imap_host.read(cx).text(),
                port(&sheet.imap_port, "incoming")?,
                sheet.imap_security,
            ),
            &sheet.certificates.0,
        ),
        smtp: outgoing_login(
            trusting(
                Server::new(
                    &sheet.smtp_host.read(cx).text(),
                    port(&sheet.smtp_port, "outgoing")?,
                    sheet.smtp_security,
                ),
                &sheet.certificates.1,
            ),
            sheet.smtp_login.then(|| {
                (
                    sheet.smtp_username.read(cx).text(),
                    sheet.smtp_password.read(cx).text(),
                )
            }),
        )?,
    };
    servers.check()?;
    Ok(servers)
}

/// The outgoing server signing in with its own user name and password (`own`, when the
/// switch is on: both are needed), or as the account.
fn outgoing_login(smtp: Server, own: Option<(String, String)>) -> anyhow::Result<Server> {
    match own {
        None => Ok(smtp),
        Some((name, password)) if name.trim().is_empty() || password.is_empty() => {
            anyhow::bail!(t!("accounts-smtp-login-missing").to_string())
        }
        Some((name, _)) => Ok(smtp.signing_in_as(&name)),
    }
}

/// Saves an account's sign-in in the keychain, and forgets whichever it signed in with
/// before; with a password, the outgoing server's own (`smtp_password`), or forgets the one
/// it had. Blocking: macOS may ask first.
fn save_credential(
    id: &str,
    credential: Credential,
    smtp_password: Option<String>,
) -> Result<(Credential, Option<String>), SharedString> {
    let unsaved = |error: anyhow::Error| {
        crate::app::keyring_unavailable(&error)
            .unwrap_or_else(|| SharedString::from(format!("{error:#}")))
    };
    match credential {
        Credential::Password(password) => {
            crate::servers::store_password(id, &password).map_err(unsaved)?;
            match smtp_password {
                Some(smtp) => crate::servers::store_smtp_password(id, &smtp).map_err(unsaved)?,
                None => crate::servers::forget_smtp_password(id),
            }
            crate::microsoft::forget_refresh_token(id);
            Ok((Credential::Password(password), None))
        }
        Credential::Microsoft(tokens) => {
            let saved = tokens.saved_as(id).map_err(unsaved)?;
            crate::servers::forget_password(id);
            Ok((
                Credential::Microsoft(Arc::new(saved)),
                Some(crate::microsoft::PROVIDER.to_string()),
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::imap_mail::ServerSaid;

    #[test]
    fn with_nothing_found_the_servers_are_guessed_from_the_domain_over_tls() {
        let guessed = guess("ana@mail.example.org");
        assert_eq!(guessed.username, "ana@mail.example.org");
        assert_eq!(
            guessed.imap,
            Server::new("imap.mail.example.org", 993, Security::Tls)
        );
        assert_eq!(
            guessed.smtp,
            Server::new("smtp.mail.example.org", 465, Security::Tls)
        );
    }

    fn refusal(said: &str) -> anyhow::Error {
        anyhow::anyhow!(mail::SignedOut {
            account: String::new(),
        })
        .context(ServerSaid(said.into()))
    }

    #[test]
    fn a_google_address_with_no_password_goes_to_google_and_microsofts_to_microsoft() {
        for email in ["jo@gmail.com", "Jo@GoogleMail.com"] {
            assert!(matches!(
                find_and_check(email, "", "", None, true),
                Checked::Google
            ));
        }
        assert!(matches!(
            find_and_check("jo@outlook.com", "", "", None, true),
            Checked::OAuth("Microsoft")
        ));
    }

    #[test]
    fn a_google_address_with_no_password_asks_for_an_app_password_while_sign_in_is_closed() {
        assert!(google_without_password(true, true).is_ok());
        let closed = google_without_password(false, true).unwrap_err();
        assert_eq!(closed.app_password, Some(AppPasswordProvider::Google));
        assert!(closed.text.contains("app password"));
        // Not set up (a copy built without Google's client): the password, plainly.
        let missing = google_without_password(true, false).unwrap_err();
        assert_eq!(missing.app_password, None);
    }

    #[test]
    fn a_pasted_line_break_alone_is_no_password() {
        let gmail = crate::servers::gmail("jo@gmail.com");
        assert!(matches!(
            find_and_check("jo@gmail.com", " \r\n", "", Some(gmail), true),
            Checked::NoPassword
        ));
    }

    /// A refusal from `provider`'s IMAP and SMTP servers, as the engine gives them.
    fn wants_app_password(provider: AppPasswordProvider, said: &str) -> [anyhow::Error; 2] {
        let needs = mail::NeedsAppPassword(provider);
        [
            refusal(said).context(needs),
            anyhow::Error::from(crate::smtp::AuthFailed).context(needs),
        ]
    }

    #[test]
    fn google_asking_for_an_app_password_says_so_in_its_own_words() {
        let said = "Application-specific password required (Failure)";
        for error in wants_app_password(AppPasswordProvider::Google, said) {
            assert!(refused(&error));
            assert_eq!(app_password(&error), Some(AppPasswordProvider::Google));
            assert_eq!(
                explain(&error, "incoming", true),
                "Use an app password from your Google Account, not your Google password."
            );
        }
    }

    #[test]
    fn yahoo_and_aol_say_to_make_an_app_password() {
        let said = "LOGIN failed";
        for error in wants_app_password(AppPasswordProvider::Yahoo, said) {
            assert!(refused(&error));
            assert_eq!(app_password(&error), Some(AppPasswordProvider::Yahoo));
            assert_eq!(
                explain(&error, "incoming", false),
                "Yahoo takes only an app password here, not your Yahoo password. Make one in Yahoo’s Account security settings and paste it in."
            );
        }
        for error in wants_app_password(AppPasswordProvider::Aol, said) {
            assert!(refused(&error));
            assert_eq!(app_password(&error), Some(AppPasswordProvider::Aol));
            assert_eq!(
                explain(&error, "outgoing", false),
                "AOL takes only an app password here, not your AOL password. Make one in AOL’s Account security settings and paste it in."
            );
        }
    }

    #[test]
    fn an_icloud_custom_domain_is_asked_for_its_icloud_address() {
        let servers = |username: &str| Servers {
            username: username.into(),
            imap: Server::new("imap.mail.me.com", 993, Security::Tls),
            smtp: Server::new("smtp.mail.me.com", 587, Security::StartTls),
        };
        let check = |email: &str, username: &str, provider| {
            let error = wants_app_password(provider, "Authentication Failed")
                .into_iter()
                .next()
                .unwrap();
            match failed(email, servers(username), &error, "incoming") {
                Checked::Failed {
                    why,
                    ask_username,
                    refused,
                    app_password,
                    ..
                } => {
                    assert!(refused);
                    assert_eq!(app_password, Some(provider));
                    (ask_username, why)
                }
                _ => panic!("a refused sign-in fails"),
            }
        };
        let apple = AppPasswordProvider::Apple;
        // The custom domain's address, or the part before its @ (as ISPDB has it).
        for username in ["you@example.com", "You@Example.COM", "you", "YOU"] {
            let (ask, why) = check("you@example.com", username, apple);
            assert!(ask, "{username}");
            assert_eq!(why, icloud_custom_domain());
        }
        // Another name typed for it (an iCloud address, a short name): the password.
        for username in ["you@icloud.com", "johnappleseed"] {
            let (ask, why) = check("you@example.com", username, apple);
            assert!(!ask, "{username}");
            assert!(why.starts_with("iCloud takes only an app-specific password"));
        }
        // An iCloud address of its own, whole or short: the password.
        for (email, username) in [("you@icloud.com", "you@icloud.com"), ("you@ME.com", "you")] {
            assert!(!check(email, username, apple).0, "{email}");
        }
        // Another provider's refusal never asks for an iCloud address.
        assert!(
            !check(
                "you@example.com",
                "you@example.com",
                AppPasswordProvider::Yahoo
            )
            .0
        );
    }

    #[test]
    fn icloud_says_to_make_an_app_specific_password() {
        for error in wants_app_password(AppPasswordProvider::Apple, "Authentication Failed") {
            assert!(refused(&error));
            assert_eq!(app_password(&error), Some(AppPasswordProvider::Apple));
            assert_eq!(
                explain(&error, "incoming", false),
                "iCloud takes only an app-specific password here, not your Apple Account password. Make one at account.apple.com, under Sign-In and Security, and paste it in."
            );
        }
    }

    #[test]
    fn help_opens_at_the_section_for_the_address() {
        let page = "https://nimbra.me/help/app-passwords";
        assert_eq!(help_for("ana@iCloud.com ", false), format!("{page}#icloud"));
        assert_eq!(help_for("ana@me.com", false), format!("{page}#icloud"));
        assert_eq!(help_for("ana@yahoo.co.uk", false), format!("{page}#yahoo"));
        assert_eq!(help_for("ana@aol.com", false), format!("{page}#aol"));
        assert_eq!(help_for("ana@gmail.com", false), format!("{page}#gmail"));
        assert_eq!(
            help_for("ana@fastmail.com", false),
            format!("{page}#fastmail")
        );
        assert_eq!(
            help_for("ana@example.com", true),
            format!("{page}#fastmail")
        );
        // Not a provider the page covers, or not an address yet: the top of the page.
        assert_eq!(help_for("ana@example.com", false), page);
        assert_eq!(help_for("", false), page);
    }

    #[test]
    fn the_help_opens_at_the_providers_part() {
        assert_eq!(
            app_password_help(AppPasswordProvider::Google),
            "https://nimbra.me/help/app-passwords#gmail"
        );
        assert_eq!(
            app_password_help(AppPasswordProvider::Yahoo),
            "https://nimbra.me/help/app-passwords#yahoo"
        );
        assert_eq!(
            app_password_help(AppPasswordProvider::Aol),
            "https://nimbra.me/help/app-passwords#aol"
        );
    }

    #[test]
    fn googles_and_apples_buttons_go_to_their_pages_and_the_others_to_the_steps() {
        assert_eq!(
            app_password_action(AppPasswordProvider::Google),
            (
                "Make an app password".into(),
                GOOGLE_APP_PASSWORDS.to_string()
            )
        );
        assert_eq!(
            app_password_action(AppPasswordProvider::Apple),
            (
                "Make an app-specific password".into(),
                "https://account.apple.com".to_string()
            )
        );
        assert!(use_app_password(AppPasswordProvider::Apple).contains("app-specific password"));
        assert_eq!(
            app_password_action(AppPasswordProvider::Yahoo),
            (
                "Step by step".into(),
                app_password_help(AppPasswordProvider::Yahoo)
            )
        );
        assert_eq!(
            app_password_action(AppPasswordProvider::Aol),
            (
                "Step by step".into(),
                app_password_help(AppPasswordProvider::Aol)
            )
        );
    }

    #[test]
    fn a_refusal_for_another_reason_has_no_app_password_button() {
        assert_eq!(app_password(&refusal("Invalid credentials")), None);
        assert_eq!(app_password(&anyhow::Error::from(mail::Offline)), None);
    }

    #[test]
    fn a_wrong_app_password_is_refused_without_gmails_words() {
        let why = explain(&refusal("Invalid credentials (Failure)"), "incoming", true);
        assert!(
            why.starts_with("The incoming (IMAP) server did not take that password."),
            "{why}"
        );
        assert!(!why.contains("Invalid credentials"), "{why}");
        // Another provider's reason is what tells someone what to do.
        let why = explain(&refusal("Enable IMAP first"), "incoming", false);
        assert!(why.contains("“Enable IMAP first”"), "{why}");
    }

    #[test]
    fn an_unreachable_server_is_not_a_refused_password() {
        let error = anyhow::Error::from(mail::Offline);
        assert!(!refused(&error));
        assert_eq!(
            explain(&error, "outgoing", true),
            "The outgoing (SMTP) server could not be reached. Check its name and port."
        );
    }

    #[test]
    fn an_address_already_here_is_refused_however_it_signs_in() {
        let account = |id: &str, email: &str, servers: Option<Servers>| AccountRef {
            mailboxes: Default::default(),
            shared_mailboxes: Vec::new(),
            space: None,
            nickname: String::new(),
            color: None,
            id: id.into(),
            email: email.into(),
            name: String::new(),
            servers,
            oauth: None,
            aliases: Vec::new(),
            jmap: None,
            proton: false,
            own: Default::default(),
        };
        let mut settings = Settings {
            accounts: vec![
                // An old install's first account, Gmail's, has no id of its own.
                account("", "first@example.com", None),
                account("g1", "jo@example.com", None),
                account(
                    "i1",
                    "ana@example.com",
                    Some(crate::servers::gmail("ana@example.com")),
                ),
            ],
            ..Settings::default()
        };
        let google = Some("That address is already in Nimbra, with Google.".into());
        let there = Some("That account is already in Nimbra.".into());
        assert_eq!(
            already_here(&settings, "first@example.com", Kind::Imap),
            google
        );
        assert_eq!(
            already_here(&settings, " JO@example.com ", Kind::Imap),
            google
        );
        assert_eq!(
            already_here(&settings, "Ana@Example.com", Kind::Imap),
            there
        );
        assert_eq!(already_here(&settings, "new@example.com", Kind::Imap), None);
        // Turned off, it is added again as it signs in, turned back on; another way to
        // sign in to it is still refused.
        assert!(nimbra_core::accounts::turn_off(&mut settings, "i1"));
        assert!(nimbra_core::accounts::turn_off(&mut settings, "g1"));
        assert_eq!(already_here(&settings, "Ana@Example.com", Kind::Imap), None);
        assert_eq!(
            back_on(&settings, " ana@example.com", Kind::Imap).as_deref(),
            Some("i1")
        );
        assert_eq!(
            already_here(&settings, "ana@example.com", Kind::Jmap),
            there
        );
        assert_eq!(back_on(&settings, "ana@example.com", Kind::Jmap), None);
        assert_eq!(
            already_here(&settings, "jo@example.com", Kind::Imap),
            google
        );
        // A JMAP account has no servers either, but it is not Google's.
        let mut fastmail = account("j1", "jo@fastmail.com", None);
        fastmail.jmap = Some(fastmail_session());
        let settings = Settings {
            accounts: vec![fastmail, account("", "first@example.com", None)],
            ..Settings::default()
        };
        assert_eq!(
            already_here(&settings, "Jo@Fastmail.com", Kind::Jmap),
            there
        );
    }

    fn fastmail_session() -> crate::jmap::Server {
        crate::jmap::Server {
            login: None,
            session_url: "https://api.fastmail.com/jmap/session".into(),
            username: "jo@fastmail.com".into(),
        }
    }

    #[test]
    fn a_fastmail_address_with_no_password_takes_an_api_token() {
        // Fastmail's own domains are known without asking the network.
        for email in ["jo@fastmail.com", "Jo@FastMail.fm"] {
            assert!(
                matches!(
                    find_and_check(email, " ", "", None, true),
                    Checked::Jmap(crate::jmap::Discovered { fastmail: true, .. })
                ),
                "{email}"
            );
        }
    }

    #[test]
    fn use_imap_instead_never_goes_back_to_jmap() {
        // Once IMAP was chosen for an address with JMAP, its sign-in stays on IMAP: here,
        // with no password, it asks for one rather than for an API token.
        assert!(matches!(
            find_and_check("jo@fastmail.com", "", "", None, false),
            Checked::NoPassword
        ));
    }

    #[test]
    fn the_outgoing_server_signs_in_with_its_own_login_only_when_it_is_on() {
        let smtp = || Server::new("smtp.relay.example", 587, Security::StartTls);
        let own = |name: &str, password: &str| Some((name.to_string(), password.to_string()));
        assert_eq!(outgoing_login(smtp(), None).unwrap().username, None);
        assert_eq!(
            outgoing_login(smtp(), own(" relay-user ", "secret"))
                .unwrap()
                .username
                .as_deref(),
            Some("relay-user")
        );
        // On, both are needed.
        for (name, password) in [("", "secret"), (" ", "secret"), ("relay-user", "")] {
            let error = outgoing_login(smtp(), own(name, password)).unwrap_err();
            assert_eq!(
                error.to_string(),
                "Type the outgoing server’s username and password."
            );
        }
    }

    #[test]
    fn an_outgoing_server_refusing_its_own_login_says_so() {
        let servers = |own: bool| {
            let smtp = Server::new("smtp.relay.example", 587, Security::StartTls);
            Servers {
                username: "me@example.com".into(),
                imap: Server::new("imap.example.com", 993, Security::Tls),
                smtp: if own {
                    smtp.signing_in_as("relay-user")
                } else {
                    smtp
                },
            }
        };
        let refused = || anyhow::Error::from(crate::smtp::AuthFailed);
        let Checked::Failed {
            why,
            outgoing_login,
            ..
        } = failed("me@example.com", servers(true), &refused(), "outgoing")
        else {
            panic!("not a failure");
        };
        assert!(outgoing_login);
        assert_eq!(
            why,
            "The outgoing (SMTP) server did not take its username and password."
        );
        // Signing in as the account, it is the account's password.
        let Checked::Failed {
            why,
            outgoing_login,
            ..
        } = failed("me@example.com", servers(false), &refused(), "outgoing")
        else {
            panic!("not a failure");
        };
        assert!(!outgoing_login);
        assert!(why.starts_with("The outgoing (SMTP) server did not take that password."));
    }

    #[test]
    fn a_fingerprint_reads_as_certificate_viewers_show_it() {
        assert_eq!(grouped("af5dff95"), "AF:5D:FF:95");
    }

    #[test]
    fn a_name_is_the_same_organisations_by_its_registered_domain() {
        let ours = |name| same_organisation(name, "imap.example.org", "jo@shop.example.co.uk");
        assert!(ours("mail.example.org"));
        assert!(ours("example.org"));
        // The address's own, too: its server was found under another name.
        assert!(ours("mail.example.co.uk"));
        for theirs in [
            "mail.attacker.net",
            "imap.example.org.attacker.net",
            "notexample.org",
            // Only the public suffix is shared.
            "mail.attacker.co.uk",
            "co.uk",
            "localhost",
        ] {
            assert!(!ours(theirs), "{theirs}");
        }
        assert!(!same_organisation("localhost", "localhost", ""));
    }

    #[test]
    fn a_program_on_this_computer_with_its_own_certificate_offers_to_trust_it() {
        let servers = Servers {
            username: "me@proton.me".into(),
            imap: Server::new("127.0.0.1", 1143, Security::StartTls),
            smtp: Server::new("127.0.0.1", 1025, Security::StartTls),
        };
        let problem = anyhow::Error::new(crate::tls::CertificateProblem::Local {
            host: "127.0.0.1".into(),
            fingerprint: "af5dff95".into(),
        });
        let Checked::Failed { fix, why, .. } =
            failed("me@proton.me", servers, &problem, "outgoing")
        else {
            panic!("not a failure");
        };
        assert_eq!(
            fix,
            Some(CertificateFix::Trust {
                incoming: false,
                host: "127.0.0.1".into(),
                fingerprint: "af5dff95".into(),
            })
        );
        assert!(why.contains("AF:5D:FF:95"), "{why}");
        assert!(why.contains("outgoing (SMTP)"), "{why}");
    }

    #[test]
    fn typed_servers_never_turn_into_jmap() {
        // Fastmail over IMAP, with its servers typed in, stays IMAP: it asks for the
        // password, as for any other server.
        let servers = Servers {
            username: "jo@fastmail.com".into(),
            imap: Server::new("imap.fastmail.com", 993, Security::Tls),
            smtp: Server::new("smtp.fastmail.com", 465, Security::Tls),
        };
        assert!(matches!(
            find_and_check("jo@fastmail.com", "", "", Some(servers), true),
            Checked::NoPassword
        ));
    }

    #[test]
    fn a_refused_token_says_what_to_do_and_an_unreachable_server_says_so() {
        let refused = anyhow::anyhow!(crate::jmap::Refused("That token cannot send mail.".into()));
        assert_eq!(explain_jmap(&refused), "That token cannot send mail.");
        assert_eq!(
            explain_jmap(&anyhow::Error::from(mail::Offline)),
            "The server could not be reached. Check the connection and try again."
        );
        assert!(matches!(
            check_jmap("jo@fastmail.com", None, None, true, "  "),
            JmapChecked::Failed { .. }
        ));
        assert!(matches!(
            check_jmap("jo@example.org", None, None, false, ""),
            JmapChecked::Failed { .. }
        ));
    }
}

/// Against the local test servers (see `imap_mail::live`): `cargo test -- --ignored live`.
#[cfg(test)]
mod live {
    use super::*;

    fn local() -> Servers {
        Servers {
            username: "sheet@example.org".into(),
            imap: Server::new("localhost", 10993, Security::Tls),
            smtp: Server::new("localhost", 10587, Security::StartTls),
        }
    }

    #[test]
    #[ignore]
    fn live_the_sheet_checks_both_servers() {
        assert!(matches!(
            find_and_check("sheet@example.org", "pass", "", Some(local()), true),
            Checked::Works(..)
        ));
        match find_and_check("sheet@example.org", "wrong", "", Some(local()), true) {
            Checked::Failed { why, refused, .. } => {
                assert!(
                    refused && why.contains("did not take that password"),
                    "{why}"
                )
            }
            _ => panic!("a wrong password must not be kept"),
        }
        let mut closed = local();
        closed.imap.port = 1;
        match find_and_check("sheet@example.org", "pass", "", Some(closed), true) {
            Checked::Failed { why, refused, .. } => {
                assert!(!refused && why.contains("could not be reached"), "{why}")
            }
            _ => panic!("an unreachable server must not be kept"),
        }
    }
}

/// The sheet in the app's window, in GPUI's test app (`app_tests`): what it checks before
/// asking anything of a server.
#[cfg(test)]
mod window_tests {
    use super::*;
    use crate::app::app_tests::{launched_with, server_with};

    /// A server only DNS names is not the user's choice until they made it: its name is
    /// shown, and nothing goes there before they pick it and then press Continue.
    #[test]
    fn a_jmap_server_of_another_organization_waits_for_the_user_to_agree() {
        let mut app = gpui::TestAppContext::single();
        let (_one, _, nimbra, cx) =
            launched_with(&mut app, &[server_with("me@work.example", "w1")]);
        nimbra.update(cx, |n, cx| {
            n.open_account_sheet(None, cx);
            n.choose_account(Choice::Other, cx);
        });
        cx.run_until_parked();
        cx.simulate_input("Ana@Example.com");
        nimbra.update(cx, |n, cx| {
            let sheet = n.account_sheet.as_mut().unwrap();
            sheet.use_jmap(false, cx);
            sheet.busy = true;
            let attempt = sheet.attempt;
            n.jmap_checked(
                attempt,
                "Ana@Example.com".into(),
                JmapChecked::Foreign("jmap.mallory.com".into()),
                cx,
            );
            let sheet = n.account_sheet.as_ref().unwrap();
            let error = sheet.error.as_ref().unwrap();
            assert!(error.text.contains("jmap.mallory.com"), "{}", error.text);
            assert!(error.text.contains("example.com"), "{}", error.text);
            assert_eq!(sheet.agreed_host("ana@example.com"), None);
            n.apply_certificate_fix(cx);
            let sheet = n.account_sheet.as_ref().unwrap();
            assert!(!sheet.busy, "picking the name signs in to nothing");
            assert!(sheet.error.is_some(), "the warning stays to be read");
            assert_eq!(
                sheet.agreed_host("ana@example.com").as_deref(),
                Some("jmap.mallory.com")
            );
            assert_eq!(sheet.agreed_host("ben@example.com"), None);
        });
    }

    #[test]
    fn an_empty_spaces_cards_add_the_account_into_it() {
        let mut app = gpui::TestAppContext::single();
        let (_one, _, nimbra, cx, _, _) = crate::app::spaces_tests::launched_in_spaces(&mut app);
        let empty = nimbra.update(cx, |n, cx| {
            let id = n.settings.add_space("Home", "Family", None, None);
            n.switch_space(&id, cx);
            id
        });
        cx.run_until_parked();
        // Its pane shows Add account's cards, without taking the keyboard.
        let focused = nimbra.update_in(cx, |n, window, _| {
            let sheet = n.account_sheet.as_ref().expect("the cards' sheet");
            assert!(sheet.on_welcome && sheet.choosing);
            sheet.choices.iter().any(|c| c.is_focused(window))
        });
        assert!(!focused);
        // An account added from them joins the Space shown, and the Space opens on it.
        let id = mail::new_account_id().expect("an account id");
        nimbra.update(cx, |n, cx| {
            n.imap_account_kept(
                id.clone(),
                "new@family.example".to_string(),
                Credential::Password("pw".into()),
                None,
                crate::microsoft::servers("new@family.example"),
                cx,
            )
        });
        cx.run_until_parked();
        nimbra.read_with(cx, |n, _| {
            assert_eq!(n.settings.space_of(&id), empty);
            assert!(!n.in_empty_space());
            // The cards went with the empty state.
            assert!(n.account_sheet.is_none());
        });
    }

    /// Opens the sheet to add an account, picks the card for any other address (as a click
    /// on it does), types `email` and presses Return.
    fn add(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, email: &str) {
        nimbra.update(cx, |nimbra, cx| {
            nimbra.open_account_sheet(None, cx);
            nimbra.choose_account(Choice::Other, cx);
        });
        cx.run_until_parked();
        cx.simulate_input(email);
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
    }

    /// What the sheet says is wrong, and whether it is waiting on a server.
    fn sheet(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> (Option<String>, bool) {
        nimbra.read_with(cx, |nimbra, _| {
            let sheet = nimbra.account_sheet.as_ref().expect("the sheet is open");
            (sheet.error.as_ref().map(|e| e.text.to_string()), sheet.busy)
        })
    }

    #[test]
    fn the_sheet_asks_for_a_whole_address() {
        let mut app = gpui::TestAppContext::single();
        let (_one, ids, nimbra, cx) =
            launched_with(&mut app, &[server_with("me@work.example", "w1")]);
        add(&nimbra, cx, "mira");
        assert_eq!(
            sheet(&nimbra, cx),
            (Some(t!("accounts-whole-address").to_string()), false)
        );
        let accounts = nimbra.read_with(cx, |nimbra, _| nimbra.settings.accounts.len());
        assert_eq!(accounts, ids.len());
    }

    #[test]
    fn the_sheet_says_an_account_is_already_here() {
        let mut app = gpui::TestAppContext::single();
        let (_one, ids, nimbra, cx) =
            launched_with(&mut app, &[server_with("me@work.example", "w1")]);
        add(&nimbra, cx, "Me@Work.example");
        assert_eq!(
            sheet(&nimbra, cx),
            (Some(t!("accounts-already-there").to_string()), false)
        );
        let accounts = nimbra.read_with(cx, |nimbra, _| nimbra.settings.accounts.len());
        assert_eq!(accounts, ids.len());
    }

    /// The sheet to add an account, `email` typed in and not yet sent off; the attempt an
    /// answer must be for.
    fn typed(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, email: &str) -> u64 {
        nimbra.update(cx, |nimbra, cx| {
            nimbra.open_account_sheet(None, cx);
            nimbra.choose_account(Choice::Other, cx);
        });
        cx.run_until_parked();
        cx.simulate_input(email);
        cx.run_until_parked();
        nimbra.read_with(cx, |n, _| {
            n.account_sheet.as_ref().expect("the sheet").attempt
        })
    }

    /// What the check (`find_and_check`, off the main thread) answers for that attempt.
    fn answer(
        nimbra: &Entity<Nimbra>,
        cx: &mut gpui::VisualTestContext,
        attempt: u64,
        outcome: Checked,
    ) {
        nimbra.update(cx, |n, cx| {
            n.account_checked(attempt, "me@home.example".into(), outcome, cx)
        });
        cx.run_until_parked();
    }

    /// Servers on this computer, as a mail program here (Proton Mail Bridge) has them.
    fn here() -> Servers {
        Servers {
            username: "me@home.example".into(),
            imap: Server::new("127.0.0.1", 1143, Security::StartTls),
            smtp: Server::new("127.0.0.1", 1025, Security::StartTls),
        }
    }

    fn refusal(why: &str, refused: bool, fix: Option<CertificateFix>) -> Checked {
        Checked::Failed {
            servers: here(),
            why: SharedString::from(why.to_string()),
            refused,
            app_password: None,
            ask_username: false,
            outgoing_login: false,
            fix,
        }
    }

    /// The sheet's typed servers (shown or not) and certificates decided on.
    fn fields(
        nimbra: &Entity<Nimbra>,
        cx: &mut gpui::VisualTestContext,
    ) -> (bool, String, String, (Option<String>, Option<String>)) {
        nimbra.read_with(cx, |n, cx| {
            let sheet = n.account_sheet.as_ref().expect("the sheet is open");
            (
                sheet.manual,
                sheet.imap_host.read(cx).text(),
                sheet.smtp_host.read(cx).text(),
                sheet.certificates.clone(),
            )
        })
    }

    fn accounts(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> usize {
        nimbra.read_with(cx, |n, _| n.settings.accounts.len())
    }

    #[test]
    fn servers_that_did_not_take_it_are_shown_to_put_right_with_why() {
        let mut app = gpui::TestAppContext::single();
        let (_one, ids, nimbra, cx) =
            launched_with(&mut app, &[server_with("me@work.example", "w1")]);
        let attempt = typed(&nimbra, cx, "me@home.example");
        answer(
            &nimbra,
            cx,
            attempt,
            refusal("The server did not answer.", false, None),
        );
        assert_eq!(
            sheet(&nimbra, cx),
            (Some("The server did not answer.".into()), false)
        );
        let (manual, imap, smtp, _) = fields(&nimbra, cx);
        assert!(manual, "the servers open to be put right");
        assert_eq!((imap.as_str(), smtp.as_str()), ("127.0.0.1", "127.0.0.1"));
        assert_eq!(accounts(&nimbra, cx), ids.len());
    }

    #[test]
    fn servers_not_found_are_guessed_for_the_user_to_put_right() {
        let mut app = gpui::TestAppContext::single();
        let (_one, _, nimbra, cx) =
            launched_with(&mut app, &[server_with("me@work.example", "w1")]);
        let attempt = typed(&nimbra, cx, "me@home.example");
        answer(
            &nimbra,
            cx,
            attempt,
            Checked::Unknown(guess("me@home.example")),
        );
        assert_eq!(
            sheet(&nimbra, cx),
            (Some(t!("accounts-servers-not-found").to_string()), false)
        );
        let (manual, imap, smtp, _) = fields(&nimbra, cx);
        assert!(manual);
        assert_eq!(
            (imap.as_str(), smtp.as_str()),
            ("imap.home.example", "smtp.home.example")
        );
    }

    #[test]
    fn an_answer_to_an_attempt_given_up_on_changes_nothing() {
        let mut app = gpui::TestAppContext::single();
        let (_one, _, nimbra, cx) =
            launched_with(&mut app, &[server_with("me@work.example", "w1")]);
        let attempt = typed(&nimbra, cx, "me@home.example");
        answer(&nimbra, cx, attempt + 1, refusal("Too late.", false, None));
        assert_eq!(sheet(&nimbra, cx), (None, false));
        assert!(!fields(&nimbra, cx).0);
    }

    #[test]
    fn a_certificate_made_on_this_computer_is_trusted_only_when_asked_and_kept_for_the_check() {
        let mut app = gpui::TestAppContext::single();
        let (_one, ids, nimbra, cx) =
            launched_with(&mut app, &[server_with("me@work.example", "w1")]);
        let attempt = typed(&nimbra, cx, "me@home.example");
        let trust = CertificateFix::Trust {
            incoming: false,
            host: "127.0.0.1".into(),
            fingerprint: "af5dff95".into(),
        };
        answer(
            &nimbra,
            cx,
            attempt,
            refusal("Its certificate is its own.", false, Some(trust)),
        );
        assert_eq!(
            fields(&nimbra, cx).3,
            (None, None),
            "not before it is asked"
        );
        nimbra.update(cx, |n, cx| n.apply_certificate_fix(cx));
        cx.run_until_parked();
        assert_eq!(fields(&nimbra, cx).3, (None, Some("af5dff95".to_string())));
        // Checked again: with no password typed, that is asked first (nothing is sent).
        assert_eq!(
            sheet(&nimbra, cx),
            (Some(t!("accounts-type-password").to_string()), false)
        );
        assert_eq!(accounts(&nimbra, cx), ids.len());
    }

    #[test]
    fn a_certificate_for_another_name_puts_that_name_in_the_server_field() {
        let mut app = gpui::TestAppContext::single();
        let (_one, _, nimbra, cx) =
            launched_with(&mut app, &[server_with("me@work.example", "w1")]);
        let attempt = typed(&nimbra, cx, "me@home.example");
        let rename = CertificateFix::UseHost {
            incoming: true,
            host: "localhost".into(),
        };
        answer(
            &nimbra,
            cx,
            attempt,
            refusal("It is for localhost.", false, Some(rename)),
        );
        nimbra.update(cx, |n, cx| n.apply_certificate_fix(cx));
        cx.run_until_parked();
        let (_, imap, smtp, certificates) = fields(&nimbra, cx);
        assert_eq!((imap.as_str(), smtp.as_str()), ("localhost", "127.0.0.1"));
        assert_eq!(certificates, (None, None));
    }

    /// Someone between here and `imap.home.example` answers for it with a certificate that
    /// holds, for a name of their own (`localhost` stands in for it: it is found).
    #[test]
    fn a_certificate_of_someone_elses_never_gets_the_password_at_one_press() {
        let mut app = gpui::TestAppContext::single();
        let (_one, _, nimbra, cx) =
            launched_with(&mut app, &[server_with("me@work.example", "w1")]);
        let attempt = typed(&nimbra, cx, "me@home.example");
        let servers = Servers {
            username: "me@home.example".into(),
            imap: Server::new("imap.home.example", 143, Security::StartTls),
            smtp: Server::new("smtp.home.example", 587, Security::StartTls),
        };
        let problem = anyhow::Error::new(crate::tls::CertificateProblem::OtherName {
            host: "imap.home.example".into(),
            names: vec!["localhost".into()],
        });
        let outcome = failed("me@home.example", servers, &problem, "incoming");
        answer(&nimbra, cx, attempt, outcome);
        nimbra.update(cx, |n, cx| {
            let sheet = n.account_sheet.as_mut().expect("the sheet");
            sheet
                .password
                .update(cx, |input, cx| input.set("hunter2".into(), 7, cx));
        });
        let warned = sheet(&nimbra, cx).0.expect("why it failed");
        let checks = |cx: &mut gpui::VisualTestContext| {
            nimbra.read_with(cx, |n, _| {
                let sheet = n.account_sheet.as_ref().expect("the sheet");
                (sheet.attempt, sheet.busy)
            })
        };
        let before = checks(cx);
        nimbra.update(cx, |n, cx| n.apply_certificate_fix(cx));
        assert_eq!(checks(cx), before, "signed in to it with the password");
        // The name is in its field, what is wrong with it still said, both names in it.
        assert_eq!(fields(&nimbra, cx).1, "localhost");
        assert_eq!(sheet(&nimbra, cx).0.as_ref(), Some(&warned));
        assert!(warned.contains("imap.home.example"), "{warned}");
        assert!(warned.contains("localhost"), "{warned}");
    }

    #[test]
    fn manual_setup_toggles_between_imap_and_jmap_preserving_typed_values() {
        let mut app = gpui::TestAppContext::single();
        let (_one, _, nimbra, cx) =
            launched_with(&mut app, &[server_with("me@work.example", "w1")]);
        let attempt = typed(&nimbra, cx, "alice@myjmap.example");
        nimbra.update(cx, |n, cx| {
            let sheet = n.account_sheet.as_mut().unwrap();
            sheet
                .password
                .update(cx, |i, cx| i.set("s3cret".into(), 6, cx));
        });
        // Auto-discovery failed: manual IMAP opens.
        answer(
            &nimbra,
            cx,
            attempt,
            Checked::Unknown(guess("alice@myjmap.example")),
        );
        nimbra.read_with(cx, |n, _| {
            let sheet = n.account_sheet.as_ref().unwrap();
            assert!(sheet.manual);
            assert!(!sheet.jmap);
        });
        // Toggle to JMAP: clears the IMAP error, keeps email and password, pre-fills username.
        nimbra.update(cx, |n, cx| n.set_protocol(true, cx));
        cx.run_until_parked();
        nimbra.read_with(cx, |n, cx| {
            let sheet = n.account_sheet.as_ref().unwrap();
            assert!(sheet.manual && sheet.jmap && !sheet.fastmail);
            assert!(sheet.error.is_none());
            assert_eq!(sheet.password.read(cx).text(), "s3cret");
            assert_eq!(sheet.username.read(cx).text(), "alice@myjmap.example");
            let order = sheet.form_order(false, cx);
            assert!(order.contains(&sheet.protocol));
            assert!(order.contains(&sheet.jmap_url.read(cx).focus_handle(cx)));
            assert!(!order.contains(&sheet.imap_host.read(cx).focus_handle(cx)));
        });
        // Submitting with empty JMAP server asks for it.
        nimbra.update(cx, |n, cx| n.account_sheet_continue(cx));
        cx.run_until_parked();
        assert_eq!(
            sheet(&nimbra, cx),
            (Some(t!("accounts-jmap-server-missing").to_string()), false)
        );
        // Plain HTTP is refused before any network request.
        nimbra.update(cx, |n, cx| {
            let sheet = n.account_sheet.as_mut().unwrap();
            sheet.jmap_url.update(cx, |i, cx| {
                i.set("http://jmap.myjmap.example/session".into(), usize::MAX, cx)
            });
            n.account_sheet_continue(cx);
        });
        cx.run_until_parked();
        assert_eq!(
            sheet(&nimbra, cx),
            (Some(t!("accounts-jmap-server-https").to_string()), false)
        );
        // Type a valid JMAP URL, toggle back to IMAP and back to JMAP: both sides keep values.
        nimbra.update(cx, |n, cx| {
            let sheet = n.account_sheet.as_mut().unwrap();
            sheet.jmap_url.update(cx, |i, cx| {
                i.set("https://jmap.myjmap.example/session".into(), usize::MAX, cx)
            });
            n.set_protocol(false, cx);
        });
        cx.run_until_parked();
        nimbra.read_with(cx, |n, cx| {
            let sheet = n.account_sheet.as_ref().unwrap();
            assert!(sheet.manual && !sheet.jmap);
            assert_eq!(sheet.imap_host.read(cx).text(), "imap.myjmap.example");
            assert_eq!(sheet.password.read(cx).text(), "s3cret");
        });
        nimbra.update(cx, |n, cx| n.set_protocol(true, cx));
        cx.run_until_parked();
        nimbra.read_with(cx, |n, cx| {
            let sheet = n.account_sheet.as_ref().unwrap();
            assert_eq!(
                sheet.jmap_url.read(cx).text(),
                "https://jmap.myjmap.example/session"
            );
        });
    }

    /// A JMAP server of another organization in the manual field, typed or filled in from
    /// what was found, gets no password before the user agreed to it by name.
    #[test]
    fn a_manual_jmap_server_of_another_organization_waits_for_the_user_to_agree() {
        let mut app = gpui::TestAppContext::single();
        let (_one, _, nimbra, cx) =
            launched_with(&mut app, &[server_with("me@work.example", "w1")]);
        let attempt = typed(&nimbra, cx, "ana@example.com");
        answer(
            &nimbra,
            cx,
            attempt,
            Checked::Unknown(guess("ana@example.com")),
        );
        nimbra.update(cx, |n, cx| {
            n.set_protocol(true, cx);
            let sheet = n.account_sheet.as_mut().unwrap();
            sheet
                .password
                .update(cx, |i, cx| i.set("s3cret".into(), 6, cx));
            sheet.jmap_url.update(cx, |i, cx| {
                i.set(
                    "https://jmap.mallory.com/jmap/session".into(),
                    usize::MAX,
                    cx,
                )
            });
            n.account_sheet_continue(cx);
        });
        cx.run_until_parked();
        nimbra.update(cx, |n, cx| {
            let sheet = n.account_sheet.as_ref().unwrap();
            assert!(!sheet.busy, "nothing was sent to the server");
            let error = sheet.error.as_ref().expect("the server is named");
            assert!(error.text.contains("jmap.mallory.com"), "{}", error.text);
            n.apply_certificate_fix(cx);
            let sheet = n.account_sheet.as_ref().unwrap();
            assert!(!sheet.busy);
            assert_eq!(
                sheet.agreed_host("ana@example.com").as_deref(),
                Some("jmap.mallory.com")
            );
        });
    }

    #[test]
    fn non_fastmail_jmap_detection_caches_session_and_opens_manual_fields_on_failure() {
        let mut app = gpui::TestAppContext::single();
        let (_one, _, nimbra, cx) =
            launched_with(&mut app, &[server_with("me@work.example", "w1")]);
        let _ = typed(&nimbra, cx, "alice@stalwart.example");
        let found = crate::jmap::Discovered {
            session_url: "https://jmap.stalwart.example/jmap/session".into(),
            fastmail: false,
            foreign: None,
        };
        nimbra.update(cx, |n, cx| {
            n.jmap_looked_up("alice@stalwart.example", Some(found.clone()), cx);
        });
        cx.run_until_parked();
        nimbra.read_with(cx, |n, _| {
            let sheet = n.account_sheet.as_ref().unwrap();
            assert!(sheet.jmap && !sheet.fastmail && !sheet.manual);
            assert_eq!(
                sheet.discovered_jmap.as_ref(),
                Some(&("alice@stalwart.example".to_string(), found.clone()))
            );
        });
        // A failed JMAP sign-in opens manual JMAP pre-filled with the discovered session URL.
        let attempt = nimbra.read_with(cx, |n, _| n.account_sheet.as_ref().unwrap().attempt);
        nimbra.update(cx, |n, cx| {
            n.jmap_checked(
                attempt,
                "alice@stalwart.example".into(),
                JmapChecked::Failed {
                    why: "Refused.".into(),
                    session_url: Some(found.session_url.clone()),
                },
                cx,
            );
        });
        cx.run_until_parked();
        nimbra.read_with(cx, |n, cx| {
            let sheet = n.account_sheet.as_ref().unwrap();
            assert!(sheet.manual && sheet.jmap);
            assert_eq!(
                sheet.jmap_url.read(cx).text(),
                "https://jmap.stalwart.example/jmap/session"
            );
            assert_eq!(sheet.username.read(cx).text(), "alice@stalwart.example");
        });
    }

    #[test]
    fn open_manual_setup_enters_manual_mode_from_another_address() {
        let mut app = gpui::TestAppContext::single();
        let (_one, _, nimbra, cx) =
            launched_with(&mut app, &[server_with("me@work.example", "w1")]);
        let _ = typed(&nimbra, cx, "alice@custom.example");
        nimbra.update(cx, |n, cx| n.open_manual_setup(cx));
        cx.run_until_parked();
        nimbra.read_with(cx, |n, cx| {
            let sheet = n.account_sheet.as_ref().unwrap();
            assert!(sheet.manual && !sheet.jmap);
            assert_eq!(sheet.imap_host.read(cx).text(), "imap.custom.example");
            assert_eq!(sheet.smtp_host.read(cx).text(), "smtp.custom.example");
        });
    }
}

#[cfg(test)]
mod signing_in_again_tests {
    use super::*;
    use crate::app::app_tests::{as_microsoft, launched_with, server_with};

    /// The shared mailboxes of `id`, in the app and as saved.
    fn shared(
        nimbra: &Entity<Nimbra>,
        cx: &mut gpui::VisualTestContext,
        id: &str,
    ) -> [Vec<String>; 2] {
        let addresses = |account: Option<&AccountRef>| -> Vec<String> {
            account
                .map(|a| {
                    a.shared_mailboxes
                        .iter()
                        .map(|m| m.address.clone())
                        .collect()
                })
                .unwrap_or_default()
        };
        let shown = nimbra.read_with(cx, |n, _| {
            addresses(n.settings.accounts.iter().find(|a| a.id == id))
        });
        crate::settings::flush();
        let saved = crate::settings::load();
        [shown, addresses(saved.accounts.iter().find(|a| a.id == id))]
    }

    #[test]
    fn signing_in_to_a_microsoft_account_again_keeps_its_shared_mailboxes() {
        let mut app = gpui::TestAppContext::single();
        let (_one, _, nimbra, cx) =
            launched_with(&mut app, &[server_with("me@work.example", "w1")]);
        let id = as_microsoft(&nimbra, cx);
        nimbra.update(cx, |n, cx| {
            n.add_shared_mailbox(&id, "support@work.example", cx)
                .expect("a shared mailbox")
        });
        cx.run_until_parked();
        let kept = vec!["support@work.example".to_string()];
        assert_eq!(shared(&nimbra, cx, &id), [kept.clone(), kept.clone()]);
        // Signed in again, with Microsoft's new sign-in.
        nimbra.update(cx, |n, cx| {
            n.imap_account_kept(
                id.clone(),
                "me@work.example".to_string(),
                Credential::Password("new".into()),
                Some(crate::microsoft::PROVIDER.to_string()),
                crate::microsoft::servers("me@work.example"),
                cx,
            )
        });
        cx.run_until_parked();
        assert_eq!(shared(&nimbra, cx, &id), [kept.clone(), kept]);
    }

    #[test]
    fn the_connection_after_signing_in_again_reads_the_shared_mailboxes() {
        let mut app = gpui::TestAppContext::single();
        // For the tests' folders and keychain alone: the account here is another.
        let (_one, _, _, _) = launched_with(&mut app, &[]);
        let id = mail::new_account_id().expect("an account id");
        let mut account = AccountRef {
            mailboxes: Default::default(),
            shared_mailboxes: Vec::new(),
            space: None,
            nickname: String::new(),
            color: None,
            id: id.clone(),
            email: "me@contoso.com".into(),
            name: String::new(),
            servers: Some(crate::microsoft::servers("me@contoso.com")),
            oauth: Some(crate::microsoft::PROVIDER.into()),
            aliases: Vec::new(),
            jmap: None,
            proton: false,
            own: Default::default(),
        };
        let share = account
            .add_shared_mailbox("support@contoso.com")
            .expect("a shared mailbox")
            .id
            .clone();
        let connection =
            signed_in(&account, Credential::Password("pw".into())).expect("a connection");
        let store = Arc::new(crate::store::Store::open(&id).expect("its store"));
        // Taking up the account's store, it keeps the shared mailbox's inside it: the
        // connection reads it.
        connection.keep_rows_in(&store);
        let folder = nimbra_core::paths::data_dir()
            .expect("the tests' folder")
            .join(format!("store-{id}"))
            .join(format!("shared-{share}"));
        assert!(folder.is_dir(), "{}", folder.display());
    }
}

#[cfg(test)]
mod a11y_tests {
    //! What a screen reader is told about the Add account sheet: the providers' cards, the
    //! form's fields and buttons, the servers' fields and switches, and what went wrong.
    use super::*;
    use crate::app::a11y_tests::{A11yTree, launched_accessible, press, redraw};

    #[test]
    fn the_add_account_sheet_is_a_named_dialog_with_its_providers_as_buttons() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched_accessible(&mut app);
        // Microsoft's card shows only where its sign-in is set up (`account_choices`): not
        // here yet.
        nimbra.update(cx, |n, cx| n.open_account_sheet(None, cx));
        redraw(cx);
        let tree = A11yTree::of(cx);
        tree.expect("Button", "Google");
        assert!(
            tree.find("Button", "Microsoft").is_none(),
            "no Microsoft card without its sign-in: {}",
            tree.dump()
        );
        nimbra.update(cx, |n, cx| {
            n.close_account_sheet(cx);
            n.microsoft = crate::microsoft::Config::new(crate::microsoft::Config::PLACEHOLDER);
            n.open_account_sheet(None, cx);
        });
        redraw(cx);
        let tree = A11yTree::of(cx);
        let title = t!("accounts-add-another-inbox");
        tree.expect("Dialog", &title);
        assert_eq!(tree.expect("Heading", &title).level(), Some(1));
        let google = tree.expect("Button", "Google");
        assert!(google.description().is_some_and(|d| !d.is_empty()));
        assert!(google.actions().contains(&"Click"));
        tree.expect("Button", "Microsoft");
        let other = tree.expect("Button", &t!("accounts-another-address"));
        assert_eq!(
            other.description(),
            Some(t!("accounts-card-other").as_ref())
        );
        let close = tree.expect("Button", &t!("accounts-close"));
        assert!(close.keyboard_shortcut().is_some());

        // A screen reader's press on Another address opens its form.
        press(cx, &other);
        redraw(cx);
        let tree = A11yTree::of(cx);
        tree.expect("Dialog", &t!("accounts-another-address"));
        tree.expect("TextInput", &t!("accounts-email"));
        nimbra.read_with(cx, |n, _| {
            assert!(!n.account_sheet.as_ref().expect("the sheet").choosing)
        });
    }

    #[test]
    fn the_form_names_its_fields_buttons_and_what_is_happening() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched_accessible(&mut app);
        nimbra.update(cx, |n, cx| {
            n.open_account_sheet(None, cx);
            n.choose_account(Choice::Other, cx);
        });
        redraw(cx);
        let tree = A11yTree::of(cx);
        tree.expect("Dialog", &t!("accounts-another-address"));
        let email = tree.expect("TextInput", &t!("accounts-email"));
        assert_eq!(email.placeholder(), Some("you@example.com"));
        tree.expect("PasswordInput", &t!("accounts-password"));
        let add = tree.expect("Button", &t!("accounts-add"));
        assert!(add.keyboard_shortcut().is_some());
        tree.expect("Button", &t!("accounts-back"));
        tree.expect("Button", &t!("accounts-help"));
        let status = tree.expect("Status", &t!("accounts-kept-password"));
        assert_eq!(status.live(), Some("Polite"));
        tree.expect("Paragraph", &t!("accounts-card-other"));

        // An address that isn't whole: the error is an alert.
        cx.simulate_input("mira");
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        redraw(cx);
        let tree = A11yTree::of(cx);
        let alert = tree.expect("Alert", &t!("accounts-whole-address"));
        assert_eq!(alert.live(), Some("Assertive"));
        assert!(tree.find("Status", &t!("accounts-kept-password")).is_none());
    }

    #[test]
    fn the_server_fields_say_which_server_and_the_switches_their_state() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched_accessible(&mut app);
        nimbra.update(cx, |n, cx| {
            n.open_account_sheet(None, cx);
            n.choose_account(Choice::Other, cx);
            n.show_account_servers(cx);
        });
        redraw(cx);
        let tree = A11yTree::of(cx);
        tree.expect("TextInput", &t!("accounts-user-name"));
        tree.expect("TextInput", &t!("accounts-incoming"));
        tree.expect("TextInput", &t!("accounts-incoming-port-a11y"));
        tree.expect("TextInput", &t!("accounts-outgoing"));
        tree.expect("TextInput", &t!("accounts-outgoing-port-a11y"));
        let security = tree.expect("RadioGroup", &t!("accounts-incoming-security-a11y"));
        let options = tree.children(&security);
        let tls = options
            .iter()
            .find(|o| o.role() == "RadioButton" && o.label() == Some("SSL/TLS"))
            .unwrap_or_else(|| panic!("SSL/TLS in the group:\n{}", tree.dump()));
        assert_eq!(tls.toggled(), Some("True"));
        assert_eq!(
            (tls.position_in_set(), tls.size_of_set()),
            (Some(1), Some(2))
        );
        tree.expect("RadioGroup", &t!("accounts-outgoing-security-a11y"));
        let own_login = tree.expect("Switch", &t!("accounts-smtp-own-login"));
        assert_eq!(own_login.toggled(), Some("False"));
        tree.expect("Alert", &t!("accounts-servers-not-found"));

        // Its own login on, pressed by a screen reader: the outgoing server's user name and
        // password are named for it.
        press(cx, &own_login);
        redraw(cx);
        assert!(nimbra.read_with(cx, |n, _| n.account_sheet.as_ref().unwrap().smtp_login));
        let tree = A11yTree::of(cx);
        assert_eq!(
            tree.expect("Switch", &t!("accounts-smtp-own-login"))
                .toggled(),
            Some("True")
        );
        tree.expect("TextInput", &t!("accounts-outgoing-user-name-a11y"));
        tree.expect("PasswordInput", &t!("accounts-outgoing-password-a11y"));

        // The Protocol switch toggles manual setup between IMAP and JMAP.
        let protocol = tree.expect("RadioGroup", &t!("accounts-protocol"));
        let options = tree.children(&protocol);
        let imap_opt = options
            .iter()
            .find(|o| o.role() == "RadioButton" && o.label() == Some("IMAP"))
            .unwrap_or_else(|| panic!("IMAP in the group:\n{}", tree.dump()));
        let jmap_opt = options
            .iter()
            .find(|o| o.role() == "RadioButton" && o.label() == Some("JMAP"))
            .unwrap_or_else(|| panic!("JMAP in the group:\n{}", tree.dump()));
        assert_eq!(imap_opt.toggled(), Some("True"));
        assert_eq!(jmap_opt.toggled(), Some("False"));
        assert_eq!(
            (jmap_opt.position_in_set(), jmap_opt.size_of_set()),
            (Some(2), Some(2))
        );

        press(cx, jmap_opt);
        redraw(cx);
        let tree = A11yTree::of(cx);
        let protocol = tree.expect("RadioGroup", &t!("accounts-protocol"));
        assert_eq!(protocol.value(), Some("JMAP"));
        tree.expect("TextInput", &t!("accounts-jmap-server"));
        tree.expect("TextInput", &t!("accounts-user-name"));
        assert!(
            tree.find("TextInput", &t!("accounts-incoming")).is_none(),
            "IMAP fields hide when JMAP is selected:\n{}",
            tree.dump()
        );
    }

    #[test]
    fn manual_setup_button_opens_manual_imap_and_jmap_settings() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = launched_accessible(&mut app);
        nimbra.update(cx, |n, cx| {
            n.open_account_sheet(None, cx);
            n.choose_account(Choice::Other, cx);
        });
        redraw(cx);
        let tree = A11yTree::of(cx);
        let manual = tree.expect("Button", &t!("accounts-manual-setup"));
        assert_eq!(
            manual.description(),
            Some(t!("accounts-manual-prompt").as_ref())
        );
        press(cx, &manual);
        redraw(cx);
        let tree = A11yTree::of(cx);
        tree.expect("RadioGroup", &t!("accounts-protocol"));
        assert!(tree.find("Button", &t!("accounts-manual-setup")).is_none());
    }
}
