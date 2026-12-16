//! Writing help in the composer: ⌘J (or the sparkles in the toolbar) opens its menu, and
//! the answer comes back on a card above the message, as it is written. It works on what is
//! selected in the message, or on the whole message when nothing is: never the signature or
//! the quoted message. Nothing goes into the message until Replace (or Insert), as one step
//! Undo takes back.
//!
//! The menu is one of the app's pop-up menus (`Menu::Ai`), with pages for the tones and
//! the languages. What needs words (Write, Reply, Ask, another language) asks for them on
//! the card. The reader's Translate uses the same list of languages (`ai_ui.rs`).
//!
//! The card is the composer's, so it goes with it: closing or sending the message drops
//! the request, which stops it (`StopOnDrop`).

use std::sync::atomic::{AtomicU64, Ordering};

use super::*;
use crate::ai::{
    self, StopOnDrop, Update,
    actions::{Action, Needs, Tone},
    context::{Message as ThreadMessage, Thread},
    model::AiError,
    prompt::{self, Job},
    settings as ai_settings,
};
use crate::i18n::Language;

/// Each request's number, so updates from one that was replaced are dropped.
static RUNS: AtomicU64 = AtomicU64::new(0);

/// A page of writing help's menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum AiPage {
    /// The composer's: write, reply, improve, … (`compose_choices`).
    Compose,
    Tone,
    /// The languages, for the message being written or the one being read.
    Translate(TranslateFor),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum TranslateFor {
    Draft,
    Message,
}

/// What needs the user's words before it can run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AskFor {
    Write,
    Reply,
    Ask,
}

/// What an item of the menu does.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum AiChoice {
    Run(Action),
    Ask(AskFor),
    Page(AiPage),
    /// The reader's message, into this language (`ai_ui.rs`).
    TranslateMessage(String),
    /// Into the language typed in the list's search (`Nimbra::ai_typed`).
    Typed(TranslateFor),
}

/// The composer menu's items. Reply only when the message answers a conversation.
pub(super) fn compose_choices(replying: bool) -> Vec<AiChoice> {
    let mut out = Vec::new();
    if replying {
        out.push(AiChoice::Ask(AskFor::Reply));
    }
    out.push(AiChoice::Ask(AskFor::Write));
    out.extend([
        AiChoice::Run(Action::Improve),
        AiChoice::Run(Action::FixGrammar),
        AiChoice::Run(Action::Shorten),
        AiChoice::Run(Action::Expand),
        AiChoice::Page(AiPage::Tone),
        AiChoice::Page(AiPage::Translate(TranslateFor::Draft)),
        AiChoice::Ask(AskFor::Ask),
    ]);
    out
}

pub(super) fn tone_choices() -> Vec<AiChoice> {
    Tone::ALL
        .iter()
        .map(|t| AiChoice::Run(Action::Tone(*t)))
        .collect()
}

/// The app's languages by their own names, the last one used first, then the row for a
/// language typed in the search (`menus.rs` shows it only while one is typed).
pub(super) fn language_choices(last: &str, of: TranslateFor) -> Vec<AiChoice> {
    let mut names: Vec<String> = Language::ALL
        .iter()
        .map(|l| l.label().to_string())
        .collect();
    let last = last.trim();
    if !last.is_empty() {
        names.retain(|n| n != last);
        names.insert(0, last.to_string());
    }
    let pick = |language: String| match of {
        TranslateFor::Draft => AiChoice::Run(Action::Translate { language }),
        TranslateFor::Message => AiChoice::TranslateMessage(language),
    };
    let mut out: Vec<AiChoice> = names.into_iter().map(pick).collect();
    out.push(AiChoice::Typed(of));
    out
}

/// The longest language name taken from the search.
const LANGUAGE_CHARS: usize = 60;

/// A typed language as it is used and kept: one line, spaces made single, at most
/// `LANGUAGE_CHARS` characters. `None` when nothing is left.
pub(super) fn typed_language(typed: &str) -> Option<String> {
    let one_line = typed.split_whitespace().collect::<Vec<_>>().join(" ");
    let cut: String = one_line.chars().take(LANGUAGE_CHARS).collect();
    let cut = cut.trim().to_string();
    (!cut.is_empty()).then_some(cut)
}

/// The action for what was asked, with the user's words. `None` when there are none
/// (only Reply goes without them).
pub(super) fn asked(what: AskFor, words: &str) -> Option<Action> {
    let words = words.trim().to_string();
    if words.is_empty() && what != AskFor::Reply {
        return None;
    }
    Some(match what {
        AskFor::Write => Action::Write { instruction: words },
        AskFor::Reply => Action::Reply { intent: words },
        AskFor::Ask => Action::Ask { instruction: words },
    })
}

/// What an answer replaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Target {
    /// What is selected in the message.
    Selection,
    /// Everything written (not the signature or the quote).
    Body,
}

/// What `action` works on and replaces: the selection when there is one and the action
/// changes text; otherwise the whole message.
pub(super) fn target(action: &Action, selection: &str) -> Target {
    let changes_text = action.needs() == Needs::Text;
    if changes_text && !selection.trim().is_empty() {
        Target::Selection
    } else {
        Target::Body
    }
}

/// The menu item's icon and words.
pub(super) fn choice_label(choice: &AiChoice) -> (&'static str, SharedString) {
    match choice {
        AiChoice::Ask(AskFor::Write) => ("draft", t!("ai-menu-write")),
        AiChoice::Ask(AskFor::Reply) => ("reply", t!("ai-menu-reply")),
        AiChoice::Ask(AskFor::Ask) => ("sparkles", t!("ai-menu-ask")),
        // Drawn with what was typed (`menus.rs`).
        AiChoice::Typed(_) => ("languages", SharedString::default()),
        AiChoice::Page(AiPage::Tone) => ("font", t!("ai-menu-tone")),
        AiChoice::Page(AiPage::Translate(_)) => ("languages", t!("ai-menu-translate-to")),
        AiChoice::Page(AiPage::Compose) => ("sparkles", t!("ai-menu-back")),
        AiChoice::Run(Action::Translate { language }) | AiChoice::TranslateMessage(language) => {
            ("languages", language.clone().into())
        }
        AiChoice::Run(action) => (action_icon(action), action_name(action)),
    }
}

fn action_icon(action: &Action) -> &'static str {
    match action {
        Action::Improve => "wand-sparkles",
        Action::FixGrammar => "circle-check",
        Action::Shorten => "scissors",
        Action::Expand => "unfold",
        Action::Tone(_) => "font",
        Action::Translate { .. } | Action::TranslateMessage { .. } => "languages",
        Action::Write { .. } => "draft",
        Action::Reply { .. } => "reply",
        Action::Ask { .. } | Action::Summarize => "sparkles",
    }
}

/// What the card is called while it does `action`.
pub(super) fn action_name(action: &Action) -> SharedString {
    match action {
        Action::Write { .. } => t!("ai-action-write"),
        Action::Reply { .. } => t!("ai-action-reply"),
        Action::Improve => t!("ai-action-improve"),
        Action::FixGrammar => t!("ai-action-fix-grammar"),
        Action::Shorten => t!("ai-action-shorten"),
        Action::Expand => t!("ai-action-expand"),
        Action::Tone(tone) => crate::i18n::lookup(&format!("ai-tone-{}", tone.id()), None),
        Action::Translate { language } | Action::TranslateMessage { language } => {
            t!("ai-card-translation", language = language.clone())
        }
        Action::Ask { .. } => t!("ai-action-ask"),
        Action::Summarize => t!("ai-card-summary"),
    }
}

/// Writing help on one message being written.
#[derive(Default)]
pub(super) struct ComposeAi {
    /// What is selected in the message (the page tells, `EditorEvent::Selection`).
    pub(super) selection: String,
    /// The selection when the menu opened, which writing help works on (`toggle_ai_menu`):
    /// opening a page of the menu or the card may move the message's own.
    pub(super) pinned: String,
    pub(super) card: Option<ReviewCard>,
}

pub(super) enum ReviewState {
    /// Waiting for the user's words (`field`).
    Words(AskFor),
    /// The provider sends mail off this computer and the user hasn't said yes to it yet.
    Notice,
    /// Holding the stop, so dropping the card stops the provider.
    Running(#[allow(dead_code)] StopOnDrop),
    Done,
    Failed(AiError),
    /// Nothing written yet to change.
    Empty,
}

pub(super) struct ReviewCard {
    /// What it does; `None` while it waits for words.
    action: Option<Action>,
    target: Target,
    /// The text it works on, as it was when it started.
    input: String,
    /// The answer so far.
    text: String,
    state: ReviewState,
    /// Where it runs: "On this computer · qwen3.5:9b".
    source: String,
    run: u64,
    /// The field for the user's words, and its subscription.
    field: Option<(Entity<crate::input::TextInput>, gpui::Subscription)>,
    /// The card itself, for Return (Replace) and Esc (Discard).
    focus: FocusHandle,
}

impl Nimbra {
    /// ⌘J in the composer, or the toolbar's sparkles: the menu, or why it can't help yet.
    pub(super) fn toggle_ai_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.compose.is_none() {
            return;
        }
        // Off means no writing help anywhere: no menu, no card.
        if !ai_settings::load().ready() {
            return;
        }
        // What is selected now is what it works on, here and in the page.
        if let Some(composer) = self.compose.as_mut() {
            composer.ai.pinned = composer.ai.selection.clone();
        }
        if let Some(editor) = &self.editor {
            editor.pin_selection();
        }
        // Over the message's top left, unless the sparkles button placed it.
        if !std::mem::take(&mut self.ai_menu_from_button) {
            let origin = self.editor_origin.get();
            let zoom = crate::ui::zoom();
            self.menu_at = (origin.0 / zoom + 12., origin.1 / zoom + 8.);
        }
        self.toggle_menu(Menu::Ai(AiPage::Compose), window, cx);
    }

    /// ⌘J from inside the editor's page, which comes without its window.
    pub(super) fn ai_menu_from_editor(&mut self, cx: &mut Context<Self>) {
        let Some(handle) = self.editor_window else {
            return;
        };
        let this = cx.entity().downgrade();
        cx.defer(move |cx| {
            handle
                .update(cx, |_, window, cx| {
                    this.update(cx, |this, cx| this.toggle_ai_menu(window, cx))
                })
                .ok();
        });
    }

    /// The items of the menu's `page`, kept so a pick means what was shown.
    pub(super) fn ai_menu_items(
        &mut self,
        page: AiPage,
        t: &Theme,
    ) -> Vec<(&'static str, SharedString, Hsla)> {
        let replying = self
            .compose
            .as_ref()
            .is_some_and(|c| c.dock_on.is_some() || c.reply.is_some());
        let choices = match page {
            AiPage::Compose => compose_choices(replying),
            AiPage::Tone => tone_choices(),
            AiPage::Translate(of) => language_choices(&ai_settings::load().last_language, of),
        };
        let items = choices
            .iter()
            .map(|choice| {
                let (icon, label) = choice_label(choice);
                (icon, label, t.text2)
            })
            .collect();
        self.ai_choices = choices;
        items
    }

    /// An item of writing help's menu was picked.
    pub(super) fn ai_menu_choice(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(choice) = self.ai_choices.get(index).cloned() else {
            return;
        };
        match choice {
            AiChoice::Page(page) => self.open_ai_page(page, cx),
            AiChoice::Run(action) => self.start_review(action, cx),
            AiChoice::Ask(what) => self.show_review_card(None, ReviewState::Words(what), cx),
            AiChoice::TranslateMessage(language) => self.ai_translate_message_to(language, cx),
            AiChoice::Typed(of) => {
                let Some(language) = typed_language(&std::mem::take(&mut self.ai_typed)) else {
                    return;
                };
                match of {
                    TranslateFor::Draft => {
                        let last = language.clone();
                        ai_settings::change(|s| s.last_language = last);
                        self.start_review(Action::Translate { language }, cx);
                    }
                    TranslateFor::Message => self.ai_translate_message_to(language, cx),
                }
            }
        }
    }

    /// The language page as the menu's picker searches it: each language once, by its own
    /// name, also found by its English one.
    pub(super) fn ai_language_tree(&self) -> Vec<labels::PickLabel> {
        self.ai_choices
            .iter()
            .enumerate()
            .filter_map(|(item, choice)| match choice {
                AiChoice::Run(Action::Translate { language })
                | AiChoice::TranslateMessage(language) => Some((item, language)),
                _ => None,
            })
            .map(|(item, language)| labels::PickLabel {
                item,
                depth: 0,
                own: language.clone(),
                whole: language.clone(),
                above: Vec::new(),
                parent: false,
                inbox: false,
                also: Language::ALL
                    .iter()
                    .find(|l| l.label() == language)
                    .map(|l| l.english().to_string())
                    .unwrap_or_default(),
            })
            .collect()
    }

    /// Opens another page of the menu where the last one was, once this update is over
    /// (the pop-up that was picked from closes first).
    pub(super) fn open_ai_page(&mut self, page: AiPage, cx: &mut Context<Self>) {
        let Some(handle) = self.ai_menu_window else {
            return;
        };
        let this = cx.entity().downgrade();
        cx.defer(move |cx| {
            handle
                .update(cx, |_, window, cx| {
                    this.update(cx, |this, cx| this.toggle_menu(Menu::Ai(page), window, cx))
                })
                .ok();
        });
    }

    /// Shows the card, with `action` to do (or none, while it asks for words or says it's
    /// off). Starts it when it can go now.
    fn show_review_card(
        &mut self,
        action: Option<Action>,
        state: ReviewState,
        cx: &mut Context<Self>,
    ) {
        let t = self.theme();
        let Some(composer) = self.compose.as_mut() else {
            return;
        };
        let field = match &state {
            ReviewState::Words(what) => {
                let placeholder = match what {
                    AskFor::Write => t!("ai-ask-write"),
                    AskFor::Reply => t!("ai-ask-reply"),
                    AskFor::Ask => t!("ai-ask-ask"),
                };
                let input =
                    cx.new(|cx| crate::input::TextInput::new(cx, &placeholder, t.faint, t.violet));
                let serial = composer.serial;
                let subscription = cx.subscribe(
                    &input,
                    move |this, _, event: &crate::input::InputEvent, cx| {
                        if matches!(event, crate::input::InputEvent::Enter) {
                            this.on_serial(serial, cx, |this, cx| this.submit_review_words(cx));
                        }
                    },
                );
                Some((input, subscription))
            }
            _ => None,
        };
        let focus = cx.focus_handle();
        let to_focus = field
            .as_ref()
            .map(|(input, _)| input.read(cx).focus_handle(cx))
            .unwrap_or_else(|| focus.clone());
        let settings = ai_settings::load();
        composer.ai.card = Some(ReviewCard {
            action,
            target: Target::Body,
            input: String::new(),
            text: String::new(),
            state,
            source: super::ai_ui::source(&settings),
            run: 0,
            field,
            focus,
        });
        self.pending_focus = Some(to_focus);
        cx.notify();
    }

    /// Starts `action` on the message: asks first when the provider's notice is due.
    pub(super) fn start_review(&mut self, action: Action, cx: &mut Context<Self>) {
        // The reader's own (summary, translating what came) never write here.
        if !action.edits_draft() {
            return;
        }
        let settings = ai_settings::load();
        if !settings.ready() {
            return;
        }
        let Some(composer) = self.compose.as_ref() else {
            return;
        };
        let target = target(&action, &composer.ai.pinned);
        let input = match target {
            Target::Selection => composer.ai.pinned.clone(),
            Target::Body => composer.typed(cx),
        };
        let notice = settings.needs_notice();
        self.show_review_card(
            Some(action),
            if notice {
                ReviewState::Notice
            } else {
                ReviewState::Done
            },
            cx,
        );
        if let Some(card) = self.compose.as_mut().and_then(|c| c.ai.card.as_mut()) {
            card.target = target;
            card.input = input;
        }
        if !notice {
            self.run_review(cx);
        }
    }

    /// Return in the card's field: what was typed becomes the request.
    fn submit_review_words(&mut self, cx: &mut Context<Self>) {
        let Some(card) = self.compose.as_ref().and_then(|c| c.ai.card.as_ref()) else {
            return;
        };
        let ReviewState::Words(what) = card.state else {
            return;
        };
        let words = card
            .field
            .as_ref()
            .map(|(input, _)| input.read(cx).text())
            .unwrap_or_default();
        let Some(action) = asked(what, &words) else {
            return;
        };
        if let Action::Translate { language } = &action {
            let language = language.clone();
            ai_settings::change(|s| s.last_language = language);
        }
        self.start_review(action, cx);
    }

    /// The thread a reply answers, as the model reads it: the conversation when it's loaded
    /// here, or else the quoted message alone.
    fn reply_thread(&self) -> Option<Thread> {
        let composer = self.compose.as_ref()?;
        let key = composer.dock_on.as_ref()?;
        if let Some(mail) = self
            .mails
            .iter()
            .find(|m| m.loaded && &self.thread_key(m) == key)
        {
            return Some(Thread::from_row(mail));
        }
        let quoted = composer.quoted.as_ref()?;
        Some(Thread {
            subject: String::new(),
            messages: vec![ThreadMessage {
                from: String::new(),
                date_ms: 0,
                text: quoted.clone(),
            }],
        })
    }

    /// Sends the card's request.
    fn run_review(&mut self, cx: &mut Context<Self>) {
        let settings = ai_settings::load();
        let thread = self.reply_thread();
        let me = self
            .compose_from()
            .and_then(|account| {
                self.settings
                    .accounts
                    .iter()
                    .find(|a| a.id == account)
                    .map(|a| a.name.clone())
            })
            .unwrap_or_default();
        let Some(composer) = self.compose.as_mut() else {
            return;
        };
        let serial = composer.serial;
        let subject = composer.subject.read(cx).text();
        let Some(card) = composer.ai.card.as_mut() else {
            return;
        };
        let Some(action) = card.action.clone() else {
            return;
        };
        if card.input.trim().is_empty() && action.needs() == Needs::Text {
            card.state = ReviewState::Empty;
            card.text.clear();
            cx.notify();
            return;
        }
        if let Action::Translate { language } = &action {
            let language = language.clone();
            ai_settings::change(|s| s.last_language = language);
        }
        let job = Job {
            thread: matches!(action, Action::Write { .. } | Action::Reply { .. })
                .then_some(thread)
                .flatten(),
            subject,
            text: card.input.clone(),
            me,
            budget: settings.budget(),
        };
        let source = super::ai_ui::source(&settings);
        let mut running = ai::start(action, job, settings);
        let run = RUNS.fetch_add(1, Ordering::Relaxed) + 1;
        card.text.clear();
        card.source = source;
        card.run = run;
        card.state = ReviewState::Running(StopOnDrop(running.cancel.clone()));
        self.pending_focus = Some(card.focus.clone());
        cx.notify();
        cx.spawn(async move |this, cx| {
            use futures::StreamExt as _;
            while let Some(update) = running.updates.next().await {
                let ended = !matches!(update, Update::Text(_));
                let live = this
                    .update(cx, |this, cx| {
                        this.on_serial(serial, cx, |this, cx| {
                            let Some(card) = this
                                .compose
                                .as_mut()
                                .and_then(|c| c.ai.card.as_mut())
                                .filter(|c| c.run == run)
                            else {
                                return false;
                            };
                            match update {
                                Update::Text(text) => card.text.push_str(&text),
                                Update::Done => {
                                    card.text = prompt::tidy(&card.text);
                                    card.state = ReviewState::Done;
                                }
                                Update::Failed(e) => card.state = ReviewState::Failed(e),
                            }
                            cx.notify();
                            true
                        })
                        .unwrap_or(false)
                    })
                    .unwrap_or(false);
                if ended || !live {
                    break;
                }
            }
        })
        .detach();
    }

    /// The notice's Continue: the provider is remembered as agreed to, then it runs.
    fn review_continue(&mut self, cx: &mut Context<Self>) {
        let provider = ai_settings::load().provider;
        ai_settings::change(|s| {
            if !s.acknowledged.contains(&provider) {
                s.acknowledged.push(provider);
            }
        });
        self.run_review(cx);
    }

    /// Return on the card: Continue on the notice, Replace once the answer is in.
    fn review_confirm(&mut self, cx: &mut Context<Self>) {
        let notice = self
            .compose
            .as_ref()
            .and_then(|c| c.ai.card.as_ref())
            .is_some_and(|c| matches!(c.state, ReviewState::Notice));
        if notice {
            self.review_continue(cx);
        } else {
            self.review_apply(cx);
        }
    }

    /// Stop: the request ends; what came so far stays, to keep or try again.
    fn review_stop(&mut self, cx: &mut Context<Self>) {
        if let Some(card) = self.compose.as_mut().and_then(|c| c.ai.card.as_mut())
            && matches!(card.state, ReviewState::Running(_))
        {
            card.state = ReviewState::Failed(AiError::Cancelled);
            cx.notify();
        }
    }

    /// Discard (Esc): the card goes, and with it any request.
    pub(super) fn review_discard(&mut self, cx: &mut Context<Self>) -> bool {
        let gone = self
            .compose
            .as_mut()
            .and_then(|c| c.ai.card.take())
            .is_some();
        if gone {
            self.back_to_message(cx);
            cx.notify();
        }
        gone
    }

    /// The keyboard goes back to the message: the editor, which takes it again as it shows,
    /// or the plain composer's last line.
    fn back_to_message(&mut self, cx: &App) {
        let Some(composer) = self.compose.as_mut() else {
            return;
        };
        if composer.rich {
            composer.focus_body = true;
            self.pending_focus = Some(self.editor_focus.clone());
        } else if let Some(line) = composer.lines.last() {
            self.pending_focus = Some(line.read(cx).focus_handle(cx));
        }
    }

    /// Replace (Return): the answer goes into the message, where the text it worked on was.
    fn review_apply(&mut self, cx: &mut Context<Self>) {
        let Some(composer) = self.compose.as_mut() else {
            return;
        };
        let Some(card) = composer.ai.card.as_ref() else {
            return;
        };
        if !matches!(card.state, ReviewState::Done) || card.text.trim().is_empty() {
            return;
        }
        let text = prompt::tidy(&card.text);
        let target = card.target;
        composer.ai.card = None;
        composer.ai.selection.clear();
        composer.ai.pinned.clear();
        if composer.rich {
            let html = crate::editor::text_to_html(&text);
            if let Some(editor) = &self.editor {
                match target {
                    Target::Selection => editor.replace_selection(&html),
                    Target::Body => editor.replace_body(&html),
                }
            }
        } else {
            self.replace_plain_lines(&text, cx);
        }
        self.back_to_message(cx);
        cx.notify();
    }

    /// The plain composer (no web editor): its lines become `text`'s.
    fn replace_plain_lines(&mut self, text: &str, cx: &mut Context<Self>) {
        let lines: Vec<String> = text.lines().take(400).map(str::to_string).collect();
        let mut fields = Vec::new();
        for n in 1..lines.len() {
            fields.push(self.new_field(Field::Line(n), "", cx));
        }
        let Some(composer) = self.compose.as_mut() else {
            return;
        };
        composer.lines.truncate(1);
        let first = lines.first().cloned().unwrap_or_default();
        composer.lines[0].update(cx, |input, cx| input.set(first, usize::MAX, cx));
        for ((line, subscription), text) in fields.into_iter().zip(lines.into_iter().skip(1)) {
            line.update(cx, |input, cx| input.set(text, usize::MAX, cx));
            composer.lines.push(line);
            composer._subscriptions.push(subscription);
        }
        self.composer_changed(cx);
    }

    fn open_ai_settings_from_composer(&mut self, cx: &mut Context<Self>) {
        self.review_discard(cx);
        self.open_settings_on(Some(settings_window::Tab::Ai), None, cx);
    }

    /// The card above the message, when there is one.
    pub(super) fn review_card_view(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let card = self.compose.as_ref()?.ai.card.as_ref()?;
        let running = matches!(card.state, ReviewState::Running(_));
        let done = matches!(card.state, ReviewState::Done);
        let title = match (&card.action, &card.state) {
            (Some(action), _) => action_name(action),
            (None, ReviewState::Words(what)) => match what {
                AskFor::Write => t!("ai-action-write"),
                AskFor::Reply => t!("ai-action-reply"),
                AskFor::Ask => t!("ai-action-ask"),
            },
            _ => t!("ai-card-title"),
        };
        let small = |id: &'static str, kind: ButtonKind, label: SharedString| {
            button(t, kind, &label, None).id(id).press_soft()
        };
        let head = div()
            .flex()
            .items_center()
            .gap(dp(8.))
            .child(icon("sparkles", 15., t.mint))
            .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
            .child(
                meta(
                    if matches!(card.state, ReviewState::Words(_) | ReviewState::Empty) {
                        SharedString::default()
                    } else {
                        SharedString::from(card.source.clone())
                    },
                    t.text3,
                )
                .flex_1()
                .min_w(dp(0.))
                .truncate(),
            )
            .child(
                icon_button(t, "x")
                    .id("ai-review-close")
                    .size(dp(24.))
                    .press(t)
                    .tooltip(tip(t.dark, t!("ai-review-discard"), "Esc"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.review_discard(cx);
                    })),
            );
        let words = |text: SharedString, color: Hsla| {
            div()
                .text_size(dp(14.))
                .line_height(dp(22.))
                .text_color(color)
                .child(text)
        };
        let row = || div().flex().flex_wrap().items_center().gap(dp(8.));
        let body: AnyElement = match &card.state {
            ReviewState::Empty => div()
                .flex()
                .flex_col()
                .items_start()
                .gap(dp(10.))
                .child(words(t!("ai-review-nothing"), t.text2))
                .child(
                    small(
                        "ai-review-empty-ok",
                        ButtonKind::Secondary,
                        t!("ai-card-close"),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.review_discard(cx);
                    })),
                )
                .into_any_element(),
            ReviewState::Words(what) => {
                let what = *what;
                let field = card.field.as_ref().map(|(input, _)| input.clone());
                let mut column = div().flex().flex_col().gap(dp(10.)).child(
                    div()
                        .px(dp(10.))
                        .py(dp(6.))
                        .rounded(dp(8.))
                        .border_1()
                        .border_color(t.border_strong)
                        .bg(t.surface)
                        .children(field),
                );
                if what == AskFor::Reply {
                    let chip = |id: &'static str, key: &'static str| {
                        let words = crate::i18n::lookup(key, None).to_string();
                        small(id, ButtonKind::Secondary, crate::i18n::lookup(key, None)).on_click(
                            cx.listener(move |this, _, _, cx| {
                                this.start_review(
                                    Action::Reply {
                                        intent: words.clone(),
                                    },
                                    cx,
                                );
                            }),
                        )
                    };
                    column = column.child(
                        row()
                            .child(chip("ai-chip-accept", "ai-chip-accept"))
                            .child(chip("ai-chip-decline", "ai-chip-decline"))
                            .child(chip("ai-chip-more-time", "ai-chip-more-time")),
                    );
                }
                column
                    .child(
                        row()
                            .child(
                                small("ai-review-go", ButtonKind::Primary, t!("ai-review-go"))
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.submit_review_words(cx)),
                                    ),
                            )
                            .child(
                                small("ai-review-cancel", ButtonKind::Ghost, t!("ai-card-cancel"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.review_discard(cx);
                                    })),
                            ),
                    )
                    .into_any_element()
            }
            ReviewState::Notice => {
                let settings = ai_settings::load();
                super::ai_ui::consent(
                    t,
                    "ai-review",
                    t!(
                        "ai-review-notice",
                        provider = settings_window::settings_ai::where_to(&settings)
                    ),
                    vec![
                        small(
                            "ai-review-continue",
                            ButtonKind::Primary,
                            t!("ai-card-continue"),
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.review_continue(cx))),
                        small(
                            "ai-review-notice-cancel",
                            ButtonKind::Ghost,
                            t!("ai-card-cancel"),
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.review_discard(cx);
                        })),
                    ],
                )
                .into_any_element()
            }
            ReviewState::Running(_) | ReviewState::Done | ReviewState::Failed(_) => {
                let failed = match &card.state {
                    ReviewState::Failed(e) => Some(*e),
                    _ => None,
                };
                let text = if card.text.trim().is_empty() {
                    None
                } else {
                    Some(answer_text(&card.text, t))
                };
                let mut column = div().flex().flex_col().gap(dp(10.));
                if running && text.is_none() {
                    column = column.child(words(t!("ai-card-thinking"), t.text3));
                }
                if let Some(text) = text {
                    column = column.child(
                        div()
                            .id("ai-review-text")
                            .max_h(dp(220.))
                            .overflow_y_scroll()
                            .child(text),
                    );
                }
                if let Some(e) = failed {
                    let message = settings_window::settings_ai::error_text(e);
                    let color = if e == AiError::Cancelled {
                        t.text3
                    } else {
                        t.rose
                    };
                    column = column.child(words(message, color));
                }
                let set_up = failed.is_some_and(|e| {
                    matches!(
                        e,
                        AiError::NotSetUp
                            | AiError::CliMissing
                            | AiError::CliSignedOut
                            | AiError::Unauthorized
                            | AiError::NoSuchModel
                            | AiError::BadEndpoint
                    )
                });
                let mut buttons = row();
                if done && !card.text.trim().is_empty() {
                    let label = if card.target == Target::Body && card.input.trim().is_empty() {
                        t!("ai-review-insert")
                    } else {
                        t!("ai-review-replace")
                    };
                    buttons = buttons.child(
                        small("ai-review-apply", ButtonKind::Primary, label)
                            .tooltip(tip(t.dark, t!("ai-review-apply-tip"), "↵"))
                            .on_click(cx.listener(|this, _, _, cx| this.review_apply(cx))),
                    );
                }
                if running {
                    buttons = buttons.child(
                        small(
                            "ai-review-stop",
                            ButtonKind::Secondary,
                            t!("ai-review-stop"),
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.review_stop(cx))),
                    );
                } else {
                    buttons = buttons.child(
                        small(
                            "ai-review-again",
                            ButtonKind::Secondary,
                            t!("ai-card-again"),
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.run_review(cx))),
                    );
                }
                if set_up {
                    buttons = buttons.child(
                        small(
                            "ai-review-settings",
                            ButtonKind::Secondary,
                            t!("ai-card-open-settings"),
                        )
                        .on_click(
                            cx.listener(|this, _, _, cx| this.open_ai_settings_from_composer(cx)),
                        ),
                    );
                }
                buttons = buttons.child(
                    small(
                        "ai-review-discard",
                        ButtonKind::Ghost,
                        t!("ai-review-discard"),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.review_discard(cx);
                    })),
                );
                column.child(buttons).into_any_element()
            }
        };
        let inner = div().flex().flex_col().gap(dp(10.)).child(head).child(body);
        Some(
            div()
                .id("ai-review")
                .track_focus(&card.focus)
                // Return does the card's first button: Continue on the notice, else
                // Replace; the field takes its own. Under the composer Return is bound to
                // nothing, so the key comes here; where it is the app's Confirm, that
                // action does it. Esc discards.
                .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
                    let words = this
                        .compose
                        .as_ref()
                        .and_then(|c| c.ai.card.as_ref())
                        .is_some_and(|c| matches!(c.state, ReviewState::Words(_)));
                    if event.keystroke.key == "enter"
                        && !event.keystroke.modifiers.modified()
                        && !words
                    {
                        cx.stop_propagation();
                        this.review_confirm(cx);
                    }
                }))
                .on_action(cx.listener(|this, _: &Confirm, _, cx| this.review_confirm(cx)))
                .on_action(cx.listener(|this, _: &Dismiss, _, cx| {
                    this.review_discard(cx);
                }))
                .child(review_frame(t, inner))
                .into_any_element(),
        )
    }
}

/// The reader card's frame (`reading::brief_frame`), sized for the composer.
fn review_frame(t: &Theme, inner: Div) -> Div {
    div()
        .p(dp(1.))
        .rounded(dp(12.))
        .bg(gradient(
            100.,
            c(crate::theme::primary().0, 0.75),
            c(0xffb86b, 0.3),
        ))
        .child(
            // The same room on every side.
            div().p(dp(14.)).rounded(dp(11.)).bg(t.raised).child(inner),
        )
}

/// The answer as plain text: each line its own, more room between paragraphs.
fn answer_text(text: &str, t: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(dp(6.))
        .text_size(dp(14.))
        .line_height(dp(22.))
        .text_color(t.text)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reply_only_when_replying() {
        let new = compose_choices(false);
        assert!(!new.contains(&AiChoice::Ask(AskFor::Reply)));
        let reply = compose_choices(true);
        assert_eq!(reply[0], AiChoice::Ask(AskFor::Reply));
        assert!(reply.contains(&AiChoice::Run(Action::Improve)));
        assert!(reply.contains(&AiChoice::Page(AiPage::Tone)));
        assert!(reply.contains(&AiChoice::Page(AiPage::Translate(TranslateFor::Draft))));
    }

    #[test]
    fn tones_are_all_four() {
        let tones = tone_choices();
        assert_eq!(tones.len(), 4);
        assert_eq!(tones[1], AiChoice::Run(Action::Tone(Tone::MoreFormal)));
    }

    #[test]
    fn languages_put_the_last_one_first_and_end_with_another() {
        let list = language_choices("Shqip", TranslateFor::Draft);
        assert_eq!(
            list[0],
            AiChoice::Run(Action::Translate {
                language: "Shqip".into()
            })
        );
        assert_eq!(list.len(), Language::ALL.len() + 1, "no duplicate of Shqip");
        assert_eq!(list.last(), Some(&AiChoice::Typed(TranslateFor::Draft)));
        // A language not in the app's list still goes first.
        let other = language_choices("Klingon", TranslateFor::Message);
        assert_eq!(other[0], AiChoice::TranslateMessage("Klingon".into()));
        assert_eq!(other.len(), Language::ALL.len() + 2);
        // None used yet: the app's order.
        let fresh = language_choices("", TranslateFor::Draft);
        assert_eq!(
            fresh[0],
            AiChoice::Run(Action::Translate {
                language: Language::ALL[0].label().into()
            })
        );
    }

    #[test]
    fn words_make_the_action() {
        assert_eq!(asked(AskFor::Write, "   "), None);
        assert_eq!(
            asked(AskFor::Reply, ""),
            Some(Action::Reply {
                intent: String::new()
            })
        );
        assert_eq!(
            asked(AskFor::Ask, " make it a list "),
            Some(Action::Ask {
                instruction: "make it a list".into()
            })
        );
    }

    #[test]
    fn a_typed_language_is_one_short_line() {
        assert_eq!(typed_language("  \n "), None);
        assert_eq!(
            typed_language(" Swiss\n  German "),
            Some("Swiss German".into())
        );
        let long = "x".repeat(200);
        assert_eq!(typed_language(&long).unwrap().chars().count(), 60);
        // Cut at a character, never inside one.
        let wide = "ë".repeat(100);
        assert_eq!(typed_language(&wide), Some("ë".repeat(60)));
    }

    #[test]
    fn the_search_finds_languages_by_either_name_without_accents() {
        let fold = super::labels::search_fold;
        assert!(fold("Français").contains(&fold("francais")));
        assert!(fold("Čeština").contains(&fold("CESTINA")));
        assert_eq!(fold(" Română "), "romana");
        assert!(
            Language::ALL
                .iter()
                .any(|l| fold(l.english()).contains("albanian"))
        );
    }

    #[test]
    fn selection_or_whole_message() {
        let formal = Action::Tone(Tone::MoreFormal);
        assert_eq!(target(&formal, "a sentence"), Target::Selection);
        assert_eq!(target(&formal, "  \n "), Target::Body);
        // Writing and replying always make the whole message.
        let reply = Action::Reply {
            intent: String::new(),
        };
        assert_eq!(target(&reply, "a sentence"), Target::Body);
        let write = Action::Write {
            instruction: "x".into(),
        };
        assert_eq!(target(&write, "a sentence"), Target::Body);
    }
}
