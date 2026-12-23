//! Settings › Diagnostics: the report of how Nimbra is doing (`super::super::diagnostics`)
//! as a page. A card with the versions and the mailbox shown, the log's last lines under
//! a title that folds them away, each account by its kind and how far its mail has come
//! down (folded at first), and the buttons that send or copy the report. All of it is drawn from the same
//! `Facts` the report's text is written from.

use super::super::diagnostics::{
    self, AccountFacts, AccountKind, Facts, FillState, MailboxState, Waiting,
};
use super::super::settings_keys::Stop;
use super::*;

use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// How the page was left, kept while the app runs for every Settings window it opens: the
/// log's lines wrapped (rather than each on one line, the block scrolling sideways), the
/// log shown (at first) and the accounts shown (folded at first).
static WRAP: AtomicBool = AtomicBool::new(false);
static LOG_OPEN: AtomicBool = AtomicBool::new(true);
static ACCOUNTS_OPEN: AtomicBool = AtomicBool::new(false);

/// The page as last left while the app runs: whether the log's lines wrap, the log is
/// shown, and the accounts are.
pub(super) fn kept_look() -> (bool, bool, bool) {
    (
        WRAP.load(Relaxed),
        LOG_OPEN.load(Relaxed),
        ACCOUNTS_OPEN.load(Relaxed),
    )
}

impl SettingsWindow {
    /// Makes the Diagnostics report anew: the app's state now, and the log read off the
    /// main thread. What the page shows stays until it is made (Refresh blanks nothing).
    /// The screenshot states show the sample's (`Facts::sample`).
    pub(super) fn read_diagnostics(&mut self, cx: &mut Context<Self>) {
        self.diagnostics_note = None;
        self.diagnostics_reading = true;
        self.diagnostics_reads += 1;
        let read = self.diagnostics_reads;
        let sample = self.diagnostics_sample;
        cx.notify();
        // Read once this update is over: the app may be the one asking (Help ›
        // Diagnostics… with Settings open), and it cannot be read while it is updating.
        cx.spawn(async move |this, cx| {
            let Ok(facts) = this.update(cx, |this, cx| {
                // The first: what the page already shows, if it was drawn first. Refresh:
                // the app's state now.
                let kept = this
                    .diagnostics
                    .is_none()
                    .then(|| this.diagnostics_facts.clone());
                let facts = kept.flatten().unwrap_or_else(|| this.facts_now(cx));
                if this.diagnostics.is_none() {
                    this.diagnostics_facts = Some(facts.clone());
                }
                facts
            }) else {
                return;
            };
            let summary = facts.text();
            let report = cx
                .background_executor()
                .spawn(async move {
                    if sample {
                        diagnostics::sample_report(&summary)
                    } else {
                        diagnostics::report(&summary)
                    }
                })
                .await;
            this.update(cx, |this, cx| {
                // A later one was asked for (Clear log while this was read): that one shows.
                if this.diagnostics_reads != read {
                    return;
                }
                this.diagnostics = Some((facts, report));
                this.diagnostics_facts = None;
                this.diagnostics_reading = false;
                // A log is read from its end: the newest lines in view.
                this.diagnostics_log_scroll.scroll_to_bottom();
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The app's state as the report tells it (the sample's in the screenshot states). In
    /// memory only: cheap enough to take as the page is drawn.
    fn facts_now(&self, cx: &App) -> Facts {
        if self.diagnostics_sample {
            Facts::sample()
        } else {
            self.owner.read(cx).diagnostics_facts()
        }
    }

    /// Settings › Diagnostics: what the report says (the app, each account, the log), and
    /// what can be done with it. Laid out as it will be from the first frame: the cards
    /// from the app's state at once, and the log's block holding its place until it is read.
    pub(super) fn diagnostics(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        // Opened straight on it (a screenshot state), no section change made it.
        if self.diagnostics.is_none() && !self.diagnostics_reading {
            self.read_diagnostics(cx);
        }
        if self.diagnostics.is_none() && self.diagnostics_facts.is_none() {
            self.diagnostics_facts = Some(self.facts_now(cx));
        }
        let ready = self.diagnostics.is_some();
        let mut page = vec![diagnostics_intro(t)];
        let shown = match (&self.diagnostics, &self.diagnostics_facts) {
            (Some((facts, report)), _) => Some((facts, Some(&report.log))),
            (None, Some(facts)) => Some((facts, None)),
            (None, None) => None,
        };
        if let Some((facts, log)) = shown {
            page.push(diagnostics_summary(t, facts));
            page.push(self.diagnostics_log(t, log, cx));
            page.push(self.diagnostics_accounts(t, facts, cx));
        }
        let actions = div()
            .debug_selector(|| "diagnostics-actions".into())
            .flex()
            .flex_wrap()
            .items_center()
            .gap(dp(8.))
            .child(
                button(
                    t,
                    ButtonKind::Primary,
                    &setting!(
                        Diagnostics,
                        "diagnostics-email",
                        "settings-diagnostics-email",
                        keywords = ["diagnostics", "report"]
                    )
                    .label(),
                    None,
                )
                .id("diagnostics-email")
                .debug_selector(|| "diagnostics-email".into())
                .map(|b| setting_button(b, "diagnostics-email"))
                .stop(self.stops.get("diagnostics-email", cx), t)
                .press_soft()
                .when(!ready, |b| b.aria_disabled(true).opacity(0.6))
                .on_click(cx.listener(|this, _, _, cx| {
                    let Some((_, report)) = &this.diagnostics else {
                        return;
                    };
                    let report = report.text.clone();
                    let sent = this
                        .owner
                        .update(cx, |n, cx| n.email_diagnostics(report, cx));
                    if sent.is_ok() {
                        // Once the app's update is over: its window is the app's.
                        cx.defer(diagnostics::show_main);
                    }
                    this.diagnostics_note = Some(match sent {
                        Ok(()) => t!(
                            "settings-diagnostics-emailed",
                            address = diagnostics::SUPPORT
                        ),
                        Err(why) => why,
                    });
                    cx.notify();
                })),
            )
            .child(
                copied_mark(
                    button(
                        t,
                        ButtonKind::Secondary,
                        &setting!(
                            Diagnostics,
                            "diagnostics-copy",
                            "settings-diagnostics-copy",
                            keywords = ["diagnostics", "report"]
                        )
                        .label(),
                        None,
                    ),
                    self.just_copied("diagnostics-copy"),
                    t,
                )
                .id("diagnostics-copy")
                .debug_selector(|| "diagnostics-copy".into())
                .map(|b| setting_button(b, "diagnostics-copy"))
                .stop(self.stops.get("diagnostics-copy", cx), t)
                .press_soft()
                .when(!ready, |b| b.aria_disabled(true).opacity(0.6))
                .on_click(cx.listener(|this, _, _, cx| {
                    let Some((_, report)) = &this.diagnostics else {
                        return;
                    };
                    let text = report.text.clone();
                    this.copy_text("diagnostics-copy", text, cx);
                    this.diagnostics_note = Some(t!(
                        "settings-diagnostics-copied",
                        address = diagnostics::SUPPORT
                    ));
                    cx.notify();
                })),
            );
        page.push(actions.into_any_element());
        page.extend(self.diagnostics_note.clone().map(|note| {
            meta(note.clone(), t.text3)
                .id("diagnostics-note")
                // Said as it changes.
                .role(Role::Status)
                .aria_live(gpui::Live::Polite)
                .aria_label(note)
                .into_any_element()
        }));
        page
    }

    /// Diagnostics › Log: its title with the number of lines, folded away until its
    /// title is clicked, and Show log file and Refresh beside it. Unfolded, the lines in a
    /// block of their own, each after the time it was printed. `None` while it is read.
    fn diagnostics_log(
        &self,
        t: &Theme,
        log: Option<&diagnostics::Log>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        use diagnostics::Log;
        let open = self.diagnostics_log;
        let wrap = self.diagnostics_wrap;
        let title = setting!(
            Diagnostics,
            "diagnostics-log-fold",
            "settings-diagnostics-log-title",
            keywords = ["diagnostics", "logs"]
        )
        .label();
        let count = match log {
            Some(Log::Lines(lines)) => Some(t!(
                "settings-diagnostics-lines",
                n = lines.len(),
                count = crate::i18n::number(lines.len() as u64)
            )),
            _ => None,
        };
        let quiet = |id: &'static str, stop: Stop, glyph: &str, label: SharedString| {
            // Refresh turns while the report is made.
            if id == "diagnostics-refresh" && self.diagnostics_reading {
                crate::ui::icon_button_spinning(t, glyph)
            } else {
                icon_button(t, glyph)
            }
            .id(id)
            .debug_selector(move || id.to_string())
            .stop(stop, t)
            .press(t)
            .role(gpui::Role::Button)
            .labelled_tip(t.dark, label, "")
        };
        let wrap_label = setting!(
            Diagnostics,
            "diagnostics-wrap",
            "settings-diagnostics-wrap",
            keywords = ["diagnostics", "logs", "line wrap", "word wrap"]
        )
        .label();
        let (hover, on_bg) = (t.hover, t.selected);
        // An icon button that stays lit while on, as a toolbar's toggle.
        let wrap_toggle = div()
            .id("diagnostics-wrap")
            .debug_selector(|| "diagnostics-wrap".into())
            .stop(self.stops.get("diagnostics-wrap", cx), t)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(dp(30.))
            .rounded(dp(8.))
            .cursor_pointer()
            .own_press()
            .map(|d| {
                if wrap {
                    d.bg(on_bg)
                } else {
                    d.hover(move |s| s.bg(hover))
                }
            })
            .press(t)
            .role(gpui::Role::Button)
            .aria_toggled(if wrap {
                gpui::Toggled::True
            } else {
                gpui::Toggled::False
            })
            .labelled_tip(t.dark, wrap_label, "")
            .child(icon(
                "align-left",
                16.,
                if wrap { t.violet } else { t.text2 },
            ))
            .on_click(cx.listener(|this, _, _, cx| {
                this.diagnostics_wrap = !this.diagnostics_wrap;
                WRAP.store(this.diagnostics_wrap, Relaxed);
                cx.notify();
            }));
        let log_title = title.clone();
        let header = self
            .fold_header(
                t,
                ("diagnostics-log-fold", "diagnostics-log-header"),
                title,
                count.map(|count| count.to_string()),
                open,
                |this| {
                    this.diagnostics_log = !this.diagnostics_log;
                    LOG_OPEN.store(this.diagnostics_log, Relaxed);
                    this.diagnostics_log_scroll.scroll_to_bottom();
                },
                cx,
            )
            .child(wrap_toggle)
            .child(
                quiet(
                    "diagnostics-file",
                    self.stops.get("diagnostics-file", cx),
                    "folder",
                    setting!(
                        Diagnostics,
                        "diagnostics-file",
                        "settings-diagnostics-log",
                        keywords = ["diagnostics", "report"]
                    )
                    .label(),
                )
                .on_click(|_, _, _| crate::logging::reveal()),
            )
            .child(
                quiet(
                    "diagnostics-refresh",
                    self.stops.get("diagnostics-refresh", cx),
                    "reload",
                    setting!(
                        Diagnostics,
                        "diagnostics-refresh",
                        "settings-diagnostics-refresh",
                        keywords = ["diagnostics", "report"]
                    )
                    .label(),
                )
                .on_click(cx.listener(|this, _, _, cx| this.read_diagnostics(cx))),
            )
            .child(
                quiet(
                    "diagnostics-clear",
                    self.stops.get("diagnostics-clear", cx),
                    "trash",
                    setting!(
                        Diagnostics,
                        "diagnostics-clear",
                        "settings-diagnostics-clear",
                        keywords = ["diagnostics", "logs", "delete", "erase"]
                    )
                    .label(),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.confirm_clear_log = true;
                    this.dialog_return = Some(this.stops.handle("diagnostics-clear", cx));
                    this.pending_focus = Some(this.dialog_focus.clone());
                    cx.notify();
                })),
            );
        let listening = speaking();
        let lines: Option<AnyElement> = match log {
            _ if !open => None,
            None => None,
            Some(Log::NoFile) => Some(
                spoken_text(
                    "diagnostics-no-log",
                    t!("settings-diagnostics-no-log"),
                    meta(t!("settings-diagnostics-no-log"), t.text3),
                )
                .into_any_element(),
            ),
            Some(Log::Empty) => Some(
                spoken_text(
                    "diagnostics-log-empty",
                    t!("settings-diagnostics-log-empty"),
                    meta(t!("settings-diagnostics-log-empty"), t.text3),
                )
                .into_any_element(),
            ),
            Some(Log::Lines(lines)) => Some(
                div()
                    .debug_selector(|| "diagnostics-log-text".into())
                    .flex()
                    .flex_col()
                    // Unwrapped, as wide as its longest line (the block scrolls sideways to
                    // it), and never narrower than the block.
                    .map(|d| {
                        if wrap {
                            // The block's width, for the lines to wrap in.
                            d.w_full()
                        } else {
                            d.min_w_full()
                        }
                    })
                    .gap(dp(2.))
                    .font_family(crate::theme::MONO)
                    .text_size(dp(11.))
                    .line_height(dp(16.))
                    .children(lines.iter().enumerate().map(|(i, line)| {
                        let (time, said) = diagnostics::log_line(line);
                        let row = div()
                            .flex()
                            .items_start()
                            .gap(dp(10.))
                            .children(time.map(|time| {
                                div()
                                    .flex_none()
                                    .text_color(t.faint)
                                    .child(time.to_string())
                            }))
                            .child(
                                // Wrapped, a long line breaks in the block's width (a long
                                // word too); unwrapped, it stays one line.
                                div()
                                    .map(|d| {
                                        if wrap {
                                            d.flex_1().min_w(dp(0.))
                                        } else {
                                            d.flex_none().whitespace_nowrap()
                                        }
                                    })
                                    .text_color(t.text2)
                                    .child(said.to_string()),
                            );
                        // Each line a line of text for a screen reader, its time then its
                        // words, while one listens. The log is its last `LOG_LINES` (400)
                        // lines, every one drawn anyway: their words are the only cost.
                        if listening {
                            row.id(("diagnostics-log-line", i))
                                .role(Role::Label)
                                .aria_label(crate::a11y::spoken_join(
                                    time.into_iter().chain([said]),
                                ))
                                .into_any_element()
                        } else {
                            row.into_any_element()
                        }
                    }))
                    .into_any_element(),
            ),
        };
        // The wheel over the block scrolls the block, and the page only once the block can
        // go no further that way (at its end, or with nothing to scroll). GPUI moves the
        // block first and lets the page scroll too: where the block was before the wheel is
        // noted as it comes in, and when it has moved since, the page does not hear it.
        let scroll = self.diagnostics_log_scroll.clone();
        let before = Rc::new(Cell::new(scroll.offset()));
        let note = gpui::canvas(|_, _, _| {}, {
            let (scroll, before) = (scroll.clone(), before.clone());
            move |_, _, window, _| {
                window.on_mouse_event(move |_: &gpui::ScrollEvent, phase, _, _| {
                    if phase == gpui::DispatchPhase::Capture {
                        before.set(scroll.offset());
                    }
                });
            }
        })
        .absolute()
        .size_0();
        div()
            .flex()
            .flex_col()
            .gap(dp(8.))
            .child(note)
            .child(header)
            // Being read: its place held.
            .when(open && log.is_none(), |d| d.child(log_skeleton(t)))
            .children(lines.map(|lines| {
                log_block(t, "diagnostics-log-lines")
                    // The log as a screen reader reads it: a log named as its fold, its
                    // lines inside.
                    .when(listening, |d| {
                        d.role(Role::Log).aria_label(log_title.clone())
                    })
                    .max_h(dp(LOG_HEIGHT))
                    // The lines in a column, scrolling up and down; unwrapped, sideways too,
                    // inside the block: the page never gets wider for a long line.
                    .flex()
                    .flex_col()
                    .map(|d| {
                        if wrap {
                            d.overflow_y_scroll()
                        } else {
                            // As wide as the longest line (not stretched to the block's
                            // width): what the block measures to scroll sideways by.
                            d.items_start().overflow_scroll()
                        }
                    })
                    // A sideways swipe does not scroll wrapped lines up and down.
                    .restrict_scroll_to_axis()
                    .track_scroll(&scroll)
                    .on_scroll(move |_, _, cx| {
                        // Both held to the block's ends, as the next frame holds the offset.
                        let max = scroll.max_offset();
                        let held = |at: gpui::Point<gpui::Pixels>| {
                            gpui::point(
                                at.x.clamp(-max.x, gpui::px(0.)),
                                at.y.clamp(-max.y, gpui::px(0.)),
                            )
                        };
                        if held(scroll.offset()) != held(before.get()) {
                            cx.stop_propagation();
                        }
                    })
                    .child(lines)
            }))
            .into_any_element()
    }
}

/// How tall the log's block is at most: a log fills it.
const LOG_HEIGHT: f32 = 280.;

/// The log's block, its lines or their place: inset, rounded, on a tint of its own.
fn log_block(t: &Theme, id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .debug_selector(move || id.into())
        .px(dp(14.))
        .py(dp(10.))
        .rounded(dp(14.))
        .bg(t.hover)
        .border_1()
        .border_color(t.border)
}

/// The log's block while the log is read, as a log fills it: lines of ink where the times
/// and the words will be, as the mail list's skeleton draws them (and with its faint wave,
/// unless motion is reduced). Read out once as the report being made; its lines are not.
fn log_skeleton(t: &Theme) -> AnyElement {
    use super::super::skeleton::{ink, inks, wave};
    // How much of the line each line's words fill, uneven as a log's are.
    const WORDS: [f32; 7] = [0.62, 0.44, 0.83, 0.37, 0.71, 0.52, 0.9];
    // As many lines as the block shows (16 points each, 2 between), and one more to clip.
    let rows = ((LOG_HEIGHT - 22.) / 18.).ceil() as usize + 1;
    let (_, color) = inks(t);
    let still = crate::integration::display_options().reduce_motion;
    log_block(t, "diagnostics-log-loading")
        .h(dp(LOG_HEIGHT))
        .flex()
        .flex_col()
        .gap(dp(2.))
        .overflow_hidden()
        .role(gpui::Role::Status)
        .aria_label(t!("settings-diagnostics-making"))
        .children((0..rows).map(|i| {
            let line = div()
                .flex()
                .flex_none()
                .gap(dp(10.))
                // A time ("09:41:05") in the log's 11-point mono, then the words.
                .child(ink(dp(52.), 6., 16., color).flex_none())
                .child(ink(relative(WORDS[i % WORDS.len()]), 6., 16., color));
            if still {
                line.into_any_element()
            } else {
                wave(200 + i, i as f32 / rows as f32 * 0.3, line)
            }
        }))
        .into_any_element()
}

/// The page's explanation, and under it what is never in the report, beside a lock.
fn diagnostics_intro(t: &Theme) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(dp(8.))
        .child(spoken_text(
            "diagnostics-intro",
            t!("settings-diagnostics-intro"),
            meta(t!("settings-diagnostics-intro"), t.text3),
        ))
        .child(
            div()
                .flex()
                .items_start()
                .gap(dp(6.))
                .child(icon("lock", 12., t.text3).mt(dp(2.)))
                .child(div().flex_1().min_w(dp(0.)).child(spoken_text(
                    "diagnostics-private",
                    t!("settings-diagnostics-private"),
                    meta(t!("settings-diagnostics-private"), t.text3),
                ))),
        )
        .into_any_element()
}

/// A fact on the summary card: its name, and its value on the right.
fn fact_row(t: &Theme, label: SharedString, detail: &str, value: impl IntoElement) -> AnyElement {
    row_with(
        t,
        div()
            .font_weight(FontWeight::MEDIUM)
            .child(label)
            .into_any_element(),
        detail,
        value,
    )
}

/// A fact's value in words, at the row's right.
fn fact_value(t: &Theme, value: impl Into<SharedString>) -> Div {
    // Under its name when the row is narrow (`row_with`), and wrapped there when longer
    // than the row (a long system version).
    div().min_w(dp(0.)).text_color(t.text2).child(value.into())
}

/// The mailbox shown: its state's name and the colour of its dot.
fn mailbox_state(t: &Theme, state: &MailboxState) -> (SharedString, Hsla) {
    match state {
        MailboxState::Sample => (t!("settings-diagnostics-state-sample"), t.sky),
        MailboxState::SignedOut => (t!("settings-diagnostics-state-signed-out"), t.faint),
        MailboxState::SigningIn => (t!("settings-diagnostics-state-signing-in"), t.violet),
        MailboxState::Loading => (t!("settings-diagnostics-state-loading"), t.violet),
        MailboxState::Loaded => (t!("settings-diagnostics-state-loaded"), t.mint),
        MailboxState::Failed(_) => (t!("settings-diagnostics-state-failed"), t.rose),
    }
}

/// The versions, when the report was made, and the mailbox shown with its state.
fn diagnostics_summary(t: &Theme, facts: &Facts) -> AnyElement {
    let (state, dot) = mailbox_state(t, &facts.state);
    // Why it failed, or how long the first load has waited on the server.
    let detail = match (&facts.state, facts.busy) {
        (MailboxState::Failed(why), _) => diagnostics::hidden(why),
        (_, Some((tries, _, _))) => t!(
            "settings-diagnostics-busy",
            n = tries,
            count = crate::i18n::number(u64::from(tries))
        )
        .to_string(),
        _ => String::new(),
    };
    let time = crate::when::local(facts.made_at, crate::when::TIME_SECONDS);
    // Each fact's value as a screen reader says it, beside its name (the mailbox's state
    // in words, and why): made only while one listens.
    let said: Option<[String; 4]> = speaking().then(|| {
        [
            facts.version.clone(),
            facts.system_version.clone(),
            time.clone(),
            crate::a11y::spoken_join([state.as_ref(), detail.as_str()]),
        ]
    });
    let facts_shown: [(SharedString, &str, AnyElement); 4] = [
        (
            "Nimbra".into(),
            "",
            fact_value(t, facts.version.clone()).into_any_element(),
        ),
        (
            facts.system.clone().into(),
            "",
            fact_value(t, facts.system_version.clone()).into_any_element(),
        ),
        (
            t!("settings-diagnostics-made"),
            "",
            fact_value(t, time).into_any_element(),
        ),
        (
            t!("settings-diagnostics-mailbox"),
            &detail,
            pill(t, &state, dot).into_any_element(),
        ),
    ];
    let rows = facts_shown
        .into_iter()
        .enumerate()
        .map(|(i, (label, detail, value))| {
            let row = fact_row(
                t,
                label.clone(),
                detail,
                div()
                    .debug_selector(move || format!("diagnostics-fact-{i}"))
                    .min_w(dp(0.))
                    .child(value),
            );
            // For a screen reader, an item of the card's list: the fact's name, and its
            // value as the description ("Nimbra", "0.1.81").
            match &said {
                Some(said) => div()
                    .id(("diagnostics-fact", i))
                    .role(Role::ListItem)
                    .aria_label(label)
                    .aria_description(said[i].clone())
                    .aria_position_in_set(i + 1)
                    .aria_size_of_set(said.len())
                    .child(row)
                    .into_any_element(),
                None => row,
            }
        })
        .collect();
    let card = div().debug_selector(|| "diagnostics-summary".into());
    if said.is_some() {
        card.id("diagnostics-summary")
            .role(Role::List)
            .child(group(t, None, rows))
            .into_any_element()
    } else {
        card.child(group(t, None, rows)).into_any_element()
    }
}

/// An account's fill: its state's name and the colour of its dot.
fn fill_state(t: &Theme, state: Option<FillState>) -> (SharedString, Hsla) {
    match state {
        Some(FillState::AllKept) => (t!("settings-diagnostics-all-kept"), t.mint),
        Some(FillState::Downloading) => (t!("settings-diagnostics-downloading"), t.violet),
        Some(FillState::Paused) => (t!("settings-diagnostics-paused"), t.amber),
        Some(FillState::Stopped) => (t!("settings-diagnostics-stopped"), t.amber),
        None => (t!("settings-diagnostics-not-started"), t.faint),
    }
}

/// The provider's logo for an account's kind, as Accounts shows it.
fn kind_logo(t: &Theme, kind: AccountKind) -> AnyElement {
    let provider = match kind {
        AccountKind::Gmail | AccountKind::GmailImap => Provider::Gmail,
        AccountKind::Microsoft => Provider::Microsoft,
        AccountKind::Proton => Provider::Proton,
        AccountKind::Jmap | AccountKind::Imap => Provider::Other,
    };
    provider_logo(t, provider, 14.)
}

/// An account's kind as the page names it (Accounts' words for Gmail over IMAP).
fn kind_name(kind: AccountKind) -> &'static str {
    match kind {
        AccountKind::GmailImap => "Gmail · IMAP",
        kind => kind.name(),
    }
}

/// Why an account's fill last stopped, in the words of the sidebar's download note.
fn stalled_words(stalled: nimbra_core::mailstore::Stalled) -> SharedString {
    use nimbra_core::mailstore::Stalled;
    match stalled {
        Stalled::Offline => t!("app-kept-paused-offline"),
        Stalled::SignedOut => t!("app-kept-paused-signed-out"),
        Stalled::SlowDown => t!("app-kept-paused-slow-down"),
        Stalled::NoAnswer => t!("app-kept-paused-no-answer"),
        Stalled::DailyLimit => t!("app-kept-paused-daily-limit"),
    }
}

/// What waits to go out for an account, in parts ("3 changes · Offline").
fn waiting_words(waiting: &[Waiting]) -> Vec<String> {
    let changes = |n: usize| {
        t!(
            "settings-diagnostics-changes",
            n = n,
            count = crate::i18n::number(n as u64)
        )
        .to_string()
    };
    let mut parts = Vec::new();
    for part in waiting {
        match part {
            Waiting::Here {
                changes: count,
                messages,
            } => {
                if *count > 0 {
                    parts.push(changes(*count));
                }
                if *messages > 0 {
                    parts.push(super::messages(*messages as u64));
                }
            }
            Waiting::Offline => parts.push(t!("sidebar-offline").to_string()),
            Waiting::Changes(count) => parts.push(changes(*count)),
            Waiting::SomeChanges => {}
            Waiting::Stopped(tries) => parts.push(
                t!(
                    "settings-diagnostics-stuck",
                    n = *tries,
                    count = crate::i18n::number(u64::from(*tries))
                )
                .to_string(),
            ),
            Waiting::LastTry(said) => parts.push(
                t!(
                    "settings-diagnostics-last-try",
                    said = diagnostics::hidden(said)
                )
                .to_string(),
            ),
        }
    }
    parts
}

/// One account's row: its provider's logo, its kind (never its address), Shown for the
/// one shown, how much of its mail is on this computer and how far back, its fill's state
/// on the right, and under it, in amber, its last error and what waits to go out.
fn account_fact_row(t: &Theme, (i, of): (usize, usize), account: &AccountFacts) -> AnyElement {
    let (state, dot) = fill_state(t, account.fill.as_ref().map(|fill| fill.state));
    // What is kept, in parts: the conversations, and how far back they go.
    let kept_parts = account.fill.as_ref().map(|fill| {
        let conversations = t!(
            "settings-diagnostics-conversations",
            n = fill.threads,
            count = crate::i18n::number(fill.threads)
        )
        .to_string();
        let month = fill
            .oldest_ms
            .map(|oldest| crate::when::millis(oldest, crate::when::MONTH_YEAR))
            .filter(|month| !month.is_empty());
        std::iter::once(conversations)
            .chain(month.map(|month| t!("settings-diagnostics-back-to", month = month).to_string()))
            .collect::<Vec<_>>()
    });
    let kept = kept_parts.as_ref().map(|parts| parts.join(" · "));
    // The warnings, each in its parts (drawn joined by " · ", said as a phrase).
    let mut warnings: Vec<Vec<String>> = Vec::new();
    if let Some(stalled) = account.fill.as_ref().and_then(|fill| fill.stalled) {
        warnings.push(vec![
            t!(
                "settings-diagnostics-error",
                why = stalled_words(stalled).to_string()
            )
            .to_string(),
        ]);
    }
    if !account.waiting.is_empty() {
        warnings.push(
            std::iter::once(t!("settings-diagnostics-waiting").to_string())
                .chain(waiting_words(&account.waiting))
                .collect(),
        );
    }
    // For a screen reader: the account by its kind, and what the row shows of it, in the
    // order it shows it (Shown, its state, what is kept, then the warnings). Only while
    // one listens.
    let said = speaking().then(|| {
        let kind = crate::a11y::spoken_join(kind_name(account.kind).split(" · "));
        let mut parts: Vec<String> = Vec::new();
        if account.shown {
            parts.push(t!("settings-diagnostics-shown").to_string());
        }
        parts.push(state.to_string());
        parts.extend(kept_parts.iter().flatten().cloned());
        let mut sentences = vec![crate::a11y::spoken_join(parts)];
        sentences.extend(warnings.iter().map(crate::a11y::spoken_join));
        (kind, crate::a11y::spoken_sentences(sentences))
    });
    // Amber words and their icon as they read on the card (`readable_text_on`,
    // `readable_on`): the amber itself where it does.
    let (amber, amber_icon) = (
        crate::theme::readable_text_on(t.amber, t.raised, t.dark),
        crate::theme::readable_on(t.amber, t.raised, t.dark),
    );
    // The logo, the words beside it and the state's pill share one middle, whether the words
    // are one line or two (the kind, and what is kept). Warnings go under all three, in line
    // with the words.
    let identity = div()
        .flex()
        .items_center()
        .gap(dp(12.))
        // The logo on a disc, as Accounts badges a photo with it.
        .child(
            div()
                .debug_selector(move || format!("diagnostics-account-logo-{i}"))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(dp(32.))
                .rounded_full()
                .bg(t.hover)
                .border_1()
                .border_color(t.border)
                .child(kind_logo(t, account.kind)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w(dp(0.))
                .gap(dp(2.))
                .child(
                    // Shown goes under the kind when the two do not fit on a line, and the
                    // kind alone is cut short with an ellipsis.
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_x(dp(8.))
                        .gap_y(dp(4.))
                        .min_w(dp(0.))
                        .child(
                            div()
                                .debug_selector(move || format!("diagnostics-account-kind-{i}"))
                                .min_w(dp(0.))
                                .truncate()
                                .font_weight(FontWeight::MEDIUM)
                                .child(kind_name(account.kind)),
                        )
                        .when(account.shown, |d| {
                            d.child(pill(t, &t!("settings-diagnostics-shown"), t.violet))
                        }),
                )
                .children(kept.map(|kept| meta(kept, t.text3))),
        )
        .child(
            div()
                .debug_selector(move || format!("diagnostics-account-state-{i}"))
                .flex_none()
                .child(pill(t, &state, dot)),
        );
    let row = div()
        .debug_selector(move || format!("diagnostics-account-{i}"))
        .flex()
        .flex_col()
        .gap(dp(6.))
        .px(dp(16.))
        .py(dp(12.))
        .child(identity)
        .children(warnings.into_iter().map(|warning| {
            div()
                .flex()
                .items_start()
                .gap(dp(6.))
                // In line with the kind: past the logo and its gap.
                .pl(dp(44.))
                .child(icon("alert", 12., amber_icon).mt(dp(2.)))
                .child(
                    div()
                        .flex_1()
                        .min_w(dp(0.))
                        .child(meta(warning.join(" · "), amber)),
                )
        }));
    match said {
        // An item of the accounts' list, named by its kind, the rest as its description.
        Some((kind, rest)) => row
            .id(("diagnostics-account", i))
            .role(Role::ListItem)
            .aria_label(kind)
            .aria_description(rest)
            .aria_position_in_set(i + 1)
            .aria_size_of_set(of)
            .into_any_element(),
        None => row.into_any_element(),
    }
}

impl SettingsWindow {
    /// Clear the log's question, over the window: Cancel and Clear.
    pub(super) fn clear_log_dialog(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.confirm_clear_log {
            return None;
        }
        let danger = div()
            .id("confirm-clear-log")
            .debug_selector(|| "confirm-clear-log".into())
            .a11y_button(t!("settings-diagnostics-clear-confirm"))
            .flex()
            .flex_none()
            .items_center()
            .px(dp(14.))
            .py(dp(6.))
            .rounded(dp(9.))
            .bg(t.rose)
            // White where it reads on the rose, else the rose's own hue deep enough to
            // (`Theme::on_swipe`, the words on a swipe's button).
            .text_color(t.on_swipe(t.rose))
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .hover(|s| s.opacity(0.9))
            .child(t!("settings-diagnostics-clear-confirm"))
            .on_click(cx.listener(|this, _, _, cx| this.clear_log(cx)));
        Some(
            div()
                .id("clear-log-scrim")
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(t.scrim)
                .occlude()
                .track_focus(&self.dialog_focus)
                // Escape is the app's Dismiss (bound before the keys get here): the dialog
                // takes it first, being deeper than the window's own.
                .on_action(cx.listener(|this, _: &Dismiss, _, cx| this.cancel_clear_log(cx)))
                .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                    match event.keystroke.key.as_str() {
                        // Return does the button with the focus: Cancel, or Clear.
                        "enter" if this.dialog_buttons[0].is_focused(window) => {
                            this.cancel_clear_log(cx)
                        }
                        "enter" => this.clear_log(cx),
                        _ => {}
                    }
                }))
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.cancel_clear_log(cx)),
                )
                .child(
                    div()
                        .id("clear-log-dialog")
                        // A question for a screen reader: the log goes, Cancel or Clear.
                        .role(Role::AlertDialog)
                        .aria_label(t!("settings-diagnostics-clear-title"))
                        .aria_description(t!("settings-diagnostics-clear-detail"))
                        .w(dp(400.))
                        .max_w(gpui::relative(0.9))
                        .flex()
                        .flex_col()
                        .gap(dp(10.))
                        .p(dp(24.))
                        .rounded(dp(16.))
                        .bg(t.raised)
                        .border_1()
                        .border_color(t.border_strong)
                        .shadow(vec![shadow(
                            c(0x000000, if t.dark { 0.6 } else { 0.2 }),
                            24.,
                            60.,
                            -10.,
                        )])
                        .own_press()
                        .child(
                            div()
                                .text_size(dp(15.))
                                .line_height(dp(20.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(t!("settings-diagnostics-clear-title")),
                        )
                        .child(
                            div()
                                .text_color(t.text2)
                                .child(t!("settings-diagnostics-clear-detail")),
                        )
                        .child(
                            crate::ui::dialog_buttons(
                                None,
                                [
                                    button(t, ButtonKind::Secondary, &t!("settings-cancel"), None)
                                        .id("cancel-clear-log")
                                        .debug_selector(|| "cancel-clear-log".into())
                                        .a11y_button(t!("settings-cancel"))
                                        .map(|b| self.dialog_button(b, 0, t))
                                        .press_soft()
                                        .on_click(
                                            cx.listener(|this, _, _, cx| this.cancel_clear_log(cx)),
                                        )
                                        .into_any_element(),
                                    self.dialog_button(danger, 1, t).into_any_element(),
                                ],
                            )
                            .pt(dp(10.)),
                        ),
                )
                .into_any_element(),
        )
    }

    /// Clear the log's Cancel: nothing changes.
    pub(super) fn cancel_clear_log(&mut self, cx: &mut Context<Self>) {
        self.confirm_clear_log = false;
        self.dialog_closed();
        cx.notify();
    }

    /// Clear the log's Clear: the log emptied (`logging::clear`), and the report made again
    /// to show it so; or why it could not be.
    pub(super) fn clear_log(&mut self, cx: &mut Context<Self>) {
        self.confirm_clear_log = false;
        self.dialog_closed();
        let cleared = crate::logging::clear();
        self.read_diagnostics(cx);
        if cleared.is_err() {
            self.diagnostics_note = Some(t!("settings-diagnostics-clear-failed"));
        }
        cx.notify();
    }
}

impl SettingsWindow {
    /// A fold's title: its chevron, its name and a count dimmed beside it ("LOG · 6 LINES")
    /// in one overline style on one baseline, cut short with an ellipsis rather than
    /// pushing out what the caller adds after it (buttons). A click, or Return or Space on
    /// it, runs `toggle`. `ids` names the title's control and the whole row.
    #[allow(clippy::too_many_arguments)]
    fn fold_header(
        &self,
        t: &Theme,
        ids: (&'static str, &'static str),
        title: SharedString,
        count: Option<String>,
        open: bool,
        toggle: fn(&mut SettingsWindow),
        cx: &mut Context<Self>,
    ) -> Div {
        let (fold_id, row_id) = ids;
        let bright = t.text;
        let fold = div()
            .id(fold_id)
            .debug_selector(move || fold_id.to_string())
            .stop(self.stops.get(fold_id, cx), t)
            .group(fold_id)
            .flex()
            .flex_1()
            .min_w(dp(0.))
            .items_center()
            .gap(dp(6.))
            .h(dp(30.))
            .pl(dp(4.))
            .pr(dp(6.))
            .rounded(dp(8.))
            .cursor_pointer()
            .role(gpui::Role::Button)
            .aria_label(title.clone())
            .aria_expanded(open)
            .child(super::super::sidebar::fold_chevron(
                icon("down", super::super::sidebar::FOLD_ARROW, t.text3)
                    .group_hover(fold_id, move |s| s.text_color(bright)),
                open,
                None,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(dp(6.))
                    .min_w(dp(0.))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(overline(crate::i18n::upper(&title), t.text3).flex_none())
                    .children(count.map(|count| {
                        overline(format!("· {}", crate::i18n::upper(&count)), t.faint)
                            .min_w(dp(0.))
                            .truncate()
                    })),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                toggle(this);
                cx.notify();
            }))
            // A screen reader's Expand or Collapse does what the click does (as the
            // sidebar's folds: `sidebar::fold_actions`).
            .when(speaking(), |fold| {
                let this = cx.entity().downgrade();
                let action = if open {
                    gpui::AccessibleAction::Collapse
                } else {
                    gpui::AccessibleAction::Expand
                };
                fold.on_a11y_action(action, move |_, _, cx| {
                    this.update(cx, |this, cx| {
                        toggle(this);
                        cx.notify();
                    })
                    .ok();
                })
            });
        div()
            .debug_selector(move || row_id.to_string())
            .flex()
            .items_center()
            .gap(dp(2.))
            .child(fold)
    }

    /// Diagnostics › Accounts: each account in Settings' order (or a word that there is
    /// none), folded under its title with how many there are.
    fn diagnostics_accounts(&self, t: &Theme, facts: &Facts, cx: &mut Context<Self>) -> AnyElement {
        let open = self.diagnostics_accounts;
        let title = setting!(
            Diagnostics,
            "diagnostics-accounts-fold",
            "settings-tab-accounts",
            keywords = ["diagnostics", "report"]
        )
        .label();
        let title_said = title.clone();
        let header = self.fold_header(
            t,
            ("diagnostics-accounts-fold", "diagnostics-accounts-header"),
            title,
            Some(crate::i18n::number(facts.accounts.len() as u64)),
            open,
            |this| {
                this.diagnostics_accounts = !this.diagnostics_accounts;
                ACCOUNTS_OPEN.store(this.diagnostics_accounts, Relaxed);
            },
            cx,
        );
        let rows = open.then(|| {
            if facts.accounts.is_empty() {
                vec![row_with(
                    t,
                    spoken_text(
                        "diagnostics-no-accounts",
                        t!("settings-diagnostics-no-accounts"),
                        meta(t!("settings-diagnostics-no-accounts"), t.text3),
                    )
                    .into_any_element(),
                    "",
                    div(),
                )]
            } else {
                facts
                    .accounts
                    .iter()
                    .enumerate()
                    .map(|(i, account)| account_fact_row(t, (i, facts.accounts.len()), account))
                    .collect()
            }
        });
        div()
            .flex()
            .flex_col()
            .gap(dp(8.))
            .child(header)
            .children(rows.map(|rows| {
                let card = div().debug_selector(|| "diagnostics-accounts".into());
                // A list for a screen reader, named as its fold, when it has accounts (its
                // items); the word that there are none is read as text.
                if speaking() && !facts.accounts.is_empty() {
                    card.id("diagnostics-accounts")
                        .role(Role::List)
                        .aria_label(title_said.clone())
                        .child(group(t, None, rows))
                        .into_any_element()
                } else {
                    card.child(group(t, None, rows)).into_any_element()
                }
            }))
            .into_any_element()
    }

    /// A search result chosen on this page: the fold its control is in (or heads) opened.
    pub(super) fn reveal_in_diagnostics(&mut self, id: &str) {
        match id {
            "diagnostics-log-fold"
            | "diagnostics-wrap"
            | "diagnostics-file"
            | "diagnostics-refresh"
            | "diagnostics-clear" => {
                self.diagnostics_log = true;
                LOG_OPEN.store(true, Relaxed);
            }
            "diagnostics-accounts-fold" => {
                self.diagnostics_accounts = true;
                ACCOUNTS_OPEN.store(true, Relaxed);
            }
            _ => {}
        }
    }
}
