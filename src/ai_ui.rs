//! Writing help in the reader: a summary of the open conversation, or its newest message in
//! the app's language, on a card under the subject where the Brief sits (`reading.rs`), in
//! the main window or in a message window of its own (`message_window.rs`), whichever asked.
//! The request runs on the AI's own thread (`crate::ai`); its text comes back here as it
//! streams. The card is the thread's while its newest message stays the same: another
//! thread, or a new message, and it no longer shows.

use std::sync::atomic::{AtomicU64, Ordering};

use super::*;
use crate::ai::{
    self, StopOnDrop, Update,
    actions::Action,
    context::Thread,
    model::AiError,
    prompt::{self, Job},
    settings::{self as ai_settings, Provider},
};

/// Each request's number, so updates from one that was replaced are dropped.
static RUNS: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, PartialEq)]
pub(super) enum CardKind {
    Summary,
    /// Into this language, named as the model reads it.
    Translation(String),
}

pub(super) enum CardState {
    /// The provider sends mail off this computer and the user hasn't said yes to it yet.
    Asking,
    /// Holding the stop, so closing the card stops the provider.
    Running(#[allow(dead_code)] StopOnDrop),
    Done,
    Failed(AiError),
}

pub(super) struct AiCard {
    /// The message window it shows in, or none for the main window's reader.
    host: Option<gpui::AnyWindowHandle>,
    thread: ThreadKey,
    /// The newest message's time: a new message makes the card stale.
    newest: i64,
    kind: CardKind,
    text: String,
    state: CardState,
    /// What it is asked about: the thread as it was when the card opened, so Again asks the
    /// same whatever the main window shows since.
    job: Job,
    /// Where it runs: "On this computer · qwen3.5:9b".
    source: String,
    run: u64,
}

/// The message window `window` is, or none for the main window (or any other).
fn host_of(window: Option<gpui::AnyWindowHandle>) -> Option<gpui::AnyWindowHandle> {
    window.filter(|w| w.downcast::<message_window::MessageWindow>().is_some())
}

impl Nimbra {
    /// ⌘J: a summary of the open conversation, or closes the one shown, in the window
    /// `from` (the main window's reader or a message window).
    pub(super) fn ai_summarize(
        &mut self,
        from: Option<gpui::AnyWindowHandle>,
        cx: &mut Context<Self>,
    ) {
        self.toggle_ai_card(CardKind::Summary, host_of(from), cx);
    }

    /// The newest message in the language last translated into, or the app's.
    pub(super) fn ai_translate_message(
        &mut self,
        from: Option<gpui::AnyWindowHandle>,
        cx: &mut Context<Self>,
    ) {
        let last = ai_settings::load().last_language;
        let language = if last.trim().is_empty() {
            crate::i18n::language().label().to_string()
        } else {
            last
        };
        self.toggle_ai_card(CardKind::Translation(language), host_of(from), cx);
    }

    /// The newest message in `language`, picked from the list or typed, in the window the
    /// list was opened in.
    pub(super) fn ai_translate_message_to(&mut self, language: String, cx: &mut Context<Self>) {
        let language = language.trim().to_string();
        if language.is_empty() {
            return;
        }
        let last = language.clone();
        ai_settings::change(|s| s.last_language = last);
        self.open_ai_card(
            CardKind::Translation(language),
            host_of(self.ai_menu_window),
            cx,
        );
    }

    /// The list of languages to translate the newest message into, at the reader's top
    /// right (the palette's Translate message to…).
    pub(super) fn ai_translate_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.mails.get(self.selected).is_some_and(|m| m.loaded) {
            return;
        }
        let width = from_screen(window.viewport_size().width);
        self.menu_at = ((width - menus::MENU_WIDTH - 24.).max(8.), 56.);
        self.toggle_menu(
            Menu::Ai(ai_compose::AiPage::Translate(
                ai_compose::TranslateFor::Message,
            )),
            window,
            cx,
        );
    }

    /// The same list, from the reader's More menu (which closes first).
    pub(super) fn ai_translate_menu_from_more(&mut self, cx: &mut Context<Self>) {
        let Some(handle) = self.more_from else {
            return;
        };
        let this = cx.entity().downgrade();
        cx.defer(move |cx| {
            handle
                .update(cx, |_, window, cx| {
                    this.update(cx, |this, cx| this.ai_translate_menu(window, cx))
                })
                .ok();
        });
    }

    /// A card the main window's reader left (another thread, or a newer message), or one
    /// whose message window closed, goes: dropping it stops its request.
    pub(super) fn ai_card_follow(&mut self, cx: &App) {
        let Some(card) = self.ai_card.as_ref() else {
            return;
        };
        let current = match card.host {
            Some(host) => cx.windows().contains(&host),
            None => self
                .mails
                .get(self.selected)
                .is_some_and(|m| self.ai_card_shows(m, None)),
        };
        if !current {
            self.ai_card = None;
        }
    }

    fn toggle_ai_card(
        &mut self,
        kind: CardKind,
        host: Option<gpui::AnyWindowHandle>,
        cx: &mut Context<Self>,
    ) {
        let Some(mail) = self.mails.get(self.selected) else {
            return;
        };
        if !mail.loaded {
            return;
        }
        let same =
            self.ai_card_shows(mail, host) && self.ai_card.as_ref().is_some_and(|c| c.kind == kind);
        if same
            && !matches!(
                self.ai_card.as_ref().map(|c| &c.state),
                Some(CardState::Failed(_))
            )
        {
            self.ai_card = None;
            cx.notify();
            return;
        }
        self.open_ai_card(kind, host, cx);
    }

    /// A new card of `kind` for the open conversation (a message window's is made the open
    /// one first), shown in `host`, run at once when it can be.
    fn open_ai_card(
        &mut self,
        kind: CardKind,
        host: Option<gpui::AnyWindowHandle>,
        cx: &mut Context<Self>,
    ) {
        let Some(mail) = self.mails.get(self.selected) else {
            return;
        };
        if !mail.loaded {
            return;
        }
        let thread = self.thread_key(mail);
        let newest = newest(mail);
        let settings = ai_settings::load();
        // Off means no writing help anywhere: no card, not even one saying it's off.
        if !settings.ready() {
            return;
        }
        let state = if settings.needs_notice() {
            CardState::Asking
        } else {
            CardState::Done
        };
        let asking = !matches!(state, CardState::Done);
        let account = self.account_of(mail).to_string();
        let me = self
            .settings
            .accounts
            .iter()
            .find(|a| a.id == account)
            .map(|a| a.name.clone())
            .unwrap_or_default();
        let job = Job {
            thread: Some(Thread::from_row(mail)),
            me,
            ..Default::default()
        };
        self.ai_card = Some(AiCard {
            host,
            thread,
            newest,
            kind,
            text: String::new(),
            state,
            job,
            source: source(&settings),
            run: 0,
        });
        if !asking {
            self.run_ai_card(cx);
        }
        cx.notify();
    }

    /// Sends the card's request.
    fn run_ai_card(&mut self, cx: &mut Context<Self>) {
        let Some(card) = self.ai_card.as_ref() else {
            return;
        };
        let settings = ai_settings::load();
        if let CardKind::Translation(language) = &card.kind {
            let language = language.clone();
            ai_settings::change(|s| s.last_language = language);
        }
        let job = Job {
            budget: settings.budget(),
            ..card.job.clone()
        };
        let action = match &card.kind {
            CardKind::Summary => Action::Summarize,
            CardKind::Translation(language) => Action::TranslateMessage {
                language: language.clone(),
            },
        };
        let source = source(&settings);
        let mut running = ai::start(action, job, settings);
        let run = RUNS.fetch_add(1, Ordering::Relaxed) + 1;
        if let Some(card) = self.ai_card.as_mut() {
            card.text.clear();
            card.source = source;
            card.run = run;
            card.state = CardState::Running(StopOnDrop(running.cancel.clone()));
        }
        cx.notify();
        cx.spawn(async move |this, cx| {
            use futures::StreamExt as _;
            while let Some(update) = running.updates.next().await {
                let ended = !matches!(update, Update::Text(_));
                let live = this
                    .update(cx, |this, cx| {
                        let Some(card) = this.ai_card.as_mut().filter(|c| c.run == run) else {
                            return false;
                        };
                        match update {
                            Update::Text(text) => card.text.push_str(&text),
                            Update::Done => {
                                card.text = prompt::tidy(&card.text);
                                card.state = CardState::Done;
                            }
                            Update::Failed(AiError::Cancelled) => {}
                            Update::Failed(e) => card.state = CardState::Failed(e),
                        }
                        cx.notify();
                        true
                    })
                    .unwrap_or(false);
                if ended || !live {
                    break;
                }
            }
        })
        .detach();
    }

    /// The notice's Continue: the provider is remembered as agreed to, then the card runs.
    fn ai_card_continue(&mut self, cx: &mut Context<Self>) {
        let provider = ai_settings::load().provider;
        ai_settings::change(|s| {
            if !s.acknowledged.contains(&provider) {
                s.acknowledged.push(provider);
            }
        });
        self.run_ai_card(cx);
    }

    /// Closes the card, stopping its request. Whether there was one.
    pub(super) fn close_ai_card(&mut self, cx: &mut Context<Self>) -> bool {
        if self.ai_card.take().is_some() {
            cx.notify();
            true
        } else {
            false
        }
    }

    /// Esc in the main window: closes the card its reader shows, not a message window's.
    pub(super) fn close_reader_ai_card(&mut self, cx: &mut Context<Self>) -> bool {
        self.ai_card.as_ref().is_some_and(|c| c.host.is_none()) && self.close_ai_card(cx)
    }

    fn open_ai_settings(&mut self, cx: &mut Context<Self>) {
        self.ai_card = None;
        self.open_settings_on(Some(settings_window::Tab::Ai), None, cx);
    }

    /// Whether a card shows for `m` in `host` (the main window's reader for none): the
    /// window, the thread and its newest message are the card's.
    pub(super) fn ai_card_shows(&self, m: &Mail, host: Option<gpui::AnyWindowHandle>) -> bool {
        self.ai_card.as_ref().is_some_and(|c| {
            c.host == host && c.thread == self.thread_key(m) && c.newest == newest(m)
        })
    }

    /// The card for `m` in `host`, when there is one for it there.
    pub(super) fn ai_card_view(
        &self,
        t: &Theme,
        m: &Mail,
        host: Option<gpui::AnyWindowHandle>,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.ai_card_shows(m, host) {
            return None;
        }
        let card = self.ai_card.as_ref()?;
        let title = match &card.kind {
            CardKind::Summary => t!("ai-card-summary"),
            CardKind::Translation(language) => {
                t!("ai-card-translation", language = language.clone())
            }
        };
        let done = matches!(card.state, CardState::Done);
        let tool = |id: &'static str, name: &str, label: SharedString| {
            icon_button(t, name)
                .id(id)
                .size(dp(26.))
                .press(t)
                .tooltip(tip(t.dark, label, ""))
        };
        let mut head = div()
            .flex()
            .items_center()
            .gap(dp(8.))
            .child(icon(
                if matches!(card.kind, CardKind::Summary) {
                    "sparkles"
                } else {
                    "languages"
                },
                16.,
                t.mint,
            ))
            .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
            .child(
                meta(SharedString::from(card.source.clone()), t.text3)
                    .flex_1()
                    .min_w(dp(0.))
                    .truncate(),
            );
        if done && !card.text.is_empty() {
            let text = card.text.clone();
            head = head.child(tool("ai-card-copy", "copy", t!("ai-card-copy")).on_click(
                cx.listener(move |_, _, _, cx| {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.clone()));
                }),
            ));
        }
        if done || matches!(card.state, CardState::Failed(_)) {
            head = head.child(
                tool("ai-card-again", "reload", t!("ai-card-again"))
                    .on_click(cx.listener(|this, _, _, cx| this.run_ai_card(cx))),
            );
        }
        head = head.child(
            tool("ai-card-close", "x", t!("ai-card-close")).on_click(cx.listener(
                |this, _, _, cx| {
                    this.close_ai_card(cx);
                },
            )),
        );

        let body_text = |text: SharedString, color: Hsla| {
            div()
                .text_size(dp(15.))
                .line_height(dp(26.))
                .text_color(color)
                .child(text)
        };
        let body = match &card.state {
            CardState::Asking => {
                let settings = ai_settings::load();
                consent(
                    t,
                    "ai-card",
                    t!(
                        "ai-card-notice",
                        provider = settings_window::settings_ai::where_to(&settings)
                    ),
                    vec![
                        button(t, ButtonKind::Primary, &t!("ai-card-continue"), None)
                            .id("ai-card-continue")
                            .on_click(cx.listener(|this, _, _, cx| this.ai_card_continue(cx))),
                        button(t, ButtonKind::Ghost, &t!("ai-card-cancel"), None)
                            .id("ai-card-cancel")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.close_ai_card(cx);
                            })),
                    ],
                )
            }
            CardState::Running(_) if card.text.trim().is_empty() => {
                div().child(body_text(t!("ai-card-thinking"), t.text3))
            }
            CardState::Running(_) | CardState::Done => paragraphs(&card.text, t),
            CardState::Failed(e) => {
                let set_up = matches!(
                    e,
                    AiError::NotSetUp
                        | AiError::CliMissing
                        | AiError::CliSignedOut
                        | AiError::Unauthorized
                        | AiError::NoSuchModel
                        | AiError::BadEndpoint
                );
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap(dp(12.))
                    .child(body_text(
                        settings_window::settings_ai::error_text(*e),
                        t.rose,
                    ))
                    .when(set_up, |d| {
                        d.child(
                            button(t, ButtonKind::Secondary, &t!("ai-card-open-settings"), None)
                                .id("ai-card-open-settings")
                                .press_soft()
                                .on_click(cx.listener(|this, _, _, cx| this.open_ai_settings(cx))),
                        )
                    })
            }
        };
        Some(
            reading::brief_frame(
                t,
                div().flex().flex_col().gap(dp(12.)).child(head).child(body),
            )
            .into_any_element(),
        )
    }
}

/// The one-time notice before mail leaves this computer, in the reader's card and the
/// composer's: a lock, where it goes, and `answers` (Continue, Cancel) under the words, on
/// a panel set into the card. The answers sit side by side at their own size, and only
/// where that doesn't fit, one above the other across the whole width. `key` names the
/// card, for the room its answers had when last drawn.
pub(super) fn consent(
    t: &Theme,
    key: &'static str,
    text: SharedString,
    answers: Vec<gpui::Stateful<Div>>,
) -> Div {
    let accent = crate::theme::primary().0;
    let (room, needs) = ANSWERS_ROOM
        .with(|rooms| rooms.borrow().get(key).copied())
        .unwrap_or((f32::INFINITY, 0.));
    let stacked = needs > room + 0.5;
    // Notes a width (the room, or what the answers need side by side) and draws again when
    // it changed.
    let note = |room: bool| {
        gpui::canvas(
            move |bounds, window, _| {
                let width = from_screen(bounds.size.width);
                let changed = ANSWERS_ROOM.with(|rooms| {
                    let mut rooms = rooms.borrow_mut();
                    let entry = rooms.entry(key).or_insert((f32::INFINITY, 0.));
                    let slot = if room { &mut entry.0 } else { &mut entry.1 };
                    let changed = (*slot - width).abs() > 0.5;
                    *slot = width;
                    changed
                });
                if changed {
                    window.refresh();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0()
    };
    let answers = if stacked {
        div().w_full().flex().flex_col().gap(dp(8.)).children(
            answers
                .into_iter()
                .map(|answer| answer.w_full().justify_center()),
        )
    } else {
        // At their own width, measured for when the room gets smaller.
        div()
            .relative()
            .flex()
            .flex_none()
            .gap(dp(8.))
            .children(answers)
            .child(note(false))
    };
    div()
        .flex()
        .gap(dp(12.))
        .p(dp(14.))
        .rounded(dp(10.))
        .bg(t.surface)
        .border_1()
        .border_color(t.border)
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(dp(32.))
                .rounded(dp(8.))
                .bg(c(accent, 0.14))
                .child(icon("lock", 16., c(accent, 1.))),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w(dp(0.))
                .gap(dp(12.))
                // As tall as the badge on one line, so a short notice sits level with it.
                .child(
                    div()
                        .min_h(dp(32.))
                        .flex()
                        .items_center()
                        .text_size(dp(14.))
                        .line_height(dp(22.))
                        .text_color(t.text2)
                        // Its own box, so the words wrap at the panel's width.
                        .child(div().flex_1().min_w(dp(0.)).child(text)),
                )
                .child(
                    div()
                        .relative()
                        .flex()
                        .flex_col()
                        // Side by side at their own width, not stretched to the room.
                        .items_start()
                        .child(answers)
                        .child(note(true)),
                ),
        )
}

thread_local! {
    /// Each notice's room for its answers, and the width they take side by side, as last
    /// drawn (`consent`).
    static ANSWERS_ROOM: std::cell::RefCell<HashMap<&'static str, (f32, f32)>> =
        Default::default();
}

/// The answer as plain text: each line its own, more room between paragraphs.
fn paragraphs(text: &str, t: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(dp(8.))
        .text_size(dp(15.))
        .line_height(dp(26.))
        .text_color(t.text2)
        .children(
            text.split("\n\n")
                .map(str::trim)
                .filter(|p| !p.is_empty())
                .map(|p| {
                    div().flex().flex_col().children(
                        p.lines()
                            .map(|line| div().child(line.trim_end().to_string())),
                    )
                }),
        )
}

/// The newest message's time.
fn newest(mail: &Mail) -> i64 {
    mail.messages()
        .last()
        .map(|m| m.header.date_ms)
        .unwrap_or(mail.header.date_ms)
}

/// Where requests go, for the card's meta line.
pub(super) fn source(settings: &ai_settings::Settings) -> String {
    let place = match settings.provider {
        Provider::Local => t!("ai-source-local").to_string(),
        _ => settings_window::settings_ai::provider_name(settings.provider).to_string(),
    };
    let model = settings.model_name().trim();
    if model.is_empty() {
        place
    } else {
        format!("{place} · {model}")
    }
}
