//! A conversation in a window of its own (double-click a row). It shows the thread as the
//! app knows it (the `Nimbra` entity), so it fills in when the content arrives, and acts on
//! it through the app.

use super::*;

pub(super) struct MessageWindow {
    owner: Entity<Nimbra>,
    /// The thread's id (or, for sample mail, its subject).
    key: String,
    /// The account it was opened from. The main window may switch to another; this stays.
    account: String,
    /// The thread as last seen, for when it is no longer in the open mailbox.
    last: Mail,
    /// Emails in their original formatting (web views) rather than drawn by the reader.
    original: bool,
    /// Remote images loaded here although Settings holds them back ("Load images").
    images_loaded: bool,
    /// The emails' web views (`mail_views.rs`).
    mail_views: crate::mail_views::MailViews,
    /// Holds the keyboard so R, A, F, E and ⌫ work here.
    focus: FocusHandle,
    focused_once: bool,
    /// A reply was open here at the last draw.
    had_reply: bool,
    /// A reply was docked under the conversation at the last draw.
    had_dock: bool,
    /// The text blocks as last drawn here, for selecting (`selection.rs`).
    layouts: super::selection::Layouts,
    /// A message opening or folding here, for the emails under it (`reading::FoldLead`).
    fold_lead: super::reading::FoldLead,
    /// What the conversation is scrolled to, and whether it is scrolling, for its emails
    /// (`mail_views::Scrolled`).
    scroll: gpui::ScrollHandle,
    scrolled: crate::mail_views::Scrolled,
    /// The line under the toolbar while the thread or its emails load, as in the main
    /// window (`ui::LoadingLine`).
    loading_line: crate::ui::LoadingLine,
    /// When it opened, still unseen: it shows once its emails are drawn, or after
    /// `REVEAL_WITHIN` at most (`reveal`).
    unseen_since: Option<std::time::Instant>,
    /// The thread's content was asked for (`fetch_if_missing`), until it is here.
    asked: bool,
    /// Where this window's Snooze button's menu drops from (its bottom-left), as last drawn.
    snooze_anchor: std::rc::Rc<std::cell::Cell<Option<gpui::Point<gpui::Pixels>>>>,
    _observe: gpui::Subscription,
    /// Keeps this window's frame in `Nimbra::window_frames` as it moves (set up with the
    /// first frame): a move alone draws nothing.
    _placement: Option<gpui::Subscription>,
}

/// The longest a message window waits, unseen, for its emails before it shows anyway.
const REVEAL_WITHIN: std::time::Duration = std::time::Duration::from_millis(800);

/// The key a thread is known by here.
pub(super) fn key_of(mail: &Mail) -> String {
    mail.id.clone().unwrap_or_else(|| mail.subject.to_string())
}

impl MessageWindow {
    pub(super) fn new(
        owner: Entity<Nimbra>,
        mail: Mail,
        account: String,
        original: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        let observe = cx.observe(&owner, |_, _, cx| cx.notify());
        let (mail_views, mut events) = crate::mail_views::MailViews::new();
        // Each email's height, as its page works it out.
        cx.spawn(async move |this, cx| {
            use futures::StreamExt as _;
            while let Some(event) = events.next().await {
                let changed = this
                    .update(cx, |this, _| this.mail_views.handle(event))
                    .unwrap_or(false);
                if changed {
                    this.update(cx, |_, cx| cx.notify()).ok();
                }
            }
        })
        .detach();
        MessageWindow {
            owner,
            key: key_of(&mail),
            account,
            last: mail,
            original,
            images_loaded: false,
            mail_views,
            focus: cx.focus_handle(),
            focused_once: false,
            had_reply: false,
            had_dock: false,
            layouts: Default::default(),
            fold_lead: Default::default(),
            scroll: gpui::ScrollHandle::new(),
            scrolled: Default::default(),
            loading_line: Default::default(),
            unseen_since: Some(std::time::Instant::now()),
            asked: false,
            snooze_anchor: Default::default(),
            _observe: observe,
            _placement: None,
        }
    }

    /// Shows the window once nothing in it is still being drawn (its content not fetched
    /// yet does not count: that can take a while, and the loading line says so), or once it
    /// has waited `REVEAL_WITHIN`. Until then it is drawn unseen.
    fn reveal(&mut self, drawing: bool, window: &mut Window, cx: &mut App) {
        let Some(since) = self.unseen_since else {
            return;
        };
        if drawing && since.elapsed() < REVEAL_WITHIN {
            window.request_animation_frame();
            return;
        }
        self.unseen_since = None;
        crate::blur::set_alpha(window, 1.);
        self.take_keyboard(window, cx);
    }

    /// The window is seen now: it takes the keyboard, so R, E and the rest work at once. It
    /// opened see-through, and the second click of the double-click that opened it went
    /// through it to the main window, which took the keyboard back; and an email loading
    /// may have taken it from the window's own view.
    fn take_keyboard(&self, window: &mut Window, cx: &mut App) {
        window.activate_window();
        window.focus(&self.focus, cx);
        self.mail_views.release_keyboard();
    }

    /// Asks the app for the thread's content once while it is not here. True when that
    /// failed (offline, say): then nothing is on its way.
    fn fetch_if_missing(&mut self, m: &Mail, cx: &mut Context<Self>) -> bool {
        if m.loaded {
            self.asked = false;
            return false;
        }
        let key = (self.key.clone(), self.account.clone());
        let failed = self.owner.read(cx).body_failed.contains(&key);
        if !self.asked && !failed && m.id.is_some() {
            self.asked = true;
            let (id, account) = key;
            self.owner.update(cx, |n, cx| n.load_body(id, account, cx));
        }
        failed
    }

    /// Shows the window now if it is still unseen: the guard for a window that draws no
    /// frames while unseen (macOS may count a transparent window as hidden).
    pub(super) fn reveal_now(&mut self, window: &mut Window, cx: &mut App) {
        if self.unseen_since.take().is_some() {
            crate::blur::set_alpha(window, 1.);
            self.take_keyboard(window, cx);
        }
    }

    pub(super) fn key(&self) -> &str {
        &self.key
    }

    pub(super) fn account(&self) -> &str {
        &self.account
    }

    /// The thread's copy in the app, when it still has it.
    fn found<'a>(&self, n: &'a Nimbra) -> Option<&'a Mail> {
        n.mails
            .iter()
            .chain(n.cache.values().flatten())
            .find(|m| key_of(m) == self.key && n.account_of(m) == self.account)
    }

    /// `found` with this window's content when that copy has none: a cached list keeps
    /// none (`listed_light`), and the thread is unchanged since (`data::merge`).
    fn with_content(&self, found: &Mail) -> Mail {
        if found.loaded || !self.last.loaded {
            return found.clone();
        }
        crate::data::merge(std::slice::from_ref(&self.last), vec![found.clone()])
            .pop()
            .unwrap_or_else(|| found.clone())
    }

    /// The thread as this window shows it: fresh from the app when it still has it, else
    /// as last seen, with the messages opened or folded here since.
    pub(super) fn current(&self, n: &Nimbra) -> Mail {
        let found = self.found(n);
        let mut mail = found.map_or_else(|| self.last.clone(), |m| self.with_content(m));
        // On a mail no account means the one shown, which may no longer be this one's.
        mail.account = (self.account != n.account_id).then(|| self.account.clone());
        if found.is_none() {
            n.opened_elsewhere(&mut mail);
        }
        mail
    }

    /// ⌘C here: the text picked in this window's reader, or else the email's own selection.
    pub(super) fn copy(&mut self, cx: &mut Context<Self>) {
        let place = super::selection::Place::Window(self.key.clone());
        let picked = self.owner.read(cx).selection_in(&place).is_some();
        if picked {
            let mail = self.mail(cx);
            self.owner
                .update(cx, |n, cx| n.copy_selection(&place, &mail, cx));
        } else {
            self.mail_views.copy();
        }
    }

    /// The thread, fresh from the app when it still has it.
    fn mail(&mut self, cx: &App) -> Mail {
        let n = self.owner.read(cx);
        // Opened before the account's id was known (a first sign-in): it is the one shown.
        // The first Google account's id is empty too, so only while no account has it.
        if self.account.is_empty() && !n.settings.accounts.iter().any(|a| a.id.is_empty()) {
            self.account = n.account_id.clone();
        }
        if let Some(mail) = self.found(n).map(|m| self.with_content(m)) {
            self.last = mail;
        }
        self.current(n)
    }

    /// Runs `act` on this window's thread, and closes the window if it was done. Where the
    /// main window's list does not have the thread (it shows another mailbox, or is still
    /// loading), `change` is sent for it by its id instead (`change_unlisted`).
    fn act(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        change: mail::Change,
        act: impl FnOnce(&mut Nimbra, usize, &mut Context<Nimbra>) -> bool,
    ) {
        let mail = self.mail(cx);
        let (key, account) = (self.key.clone(), self.account.clone());
        let done = self.owner.update(cx, |n, cx| {
            match n.row_of(&key, &account).filter(|i| !n.done[*i]) {
                Some(row) => act(n, row, cx),
                None => n.change_unlisted(&mail, &account, change, cx),
            }
        });
        if done {
            window.remove_window();
        }
    }

    /// Stars or unstars this window's thread: as the main window does when its list has
    /// it, otherwise by its id (`change_unlisted`).
    fn star(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mail = self.mail(cx);
        let (key, account) = (self.key.clone(), self.account.clone());
        let listed = {
            let n = self.owner.read(cx);
            n.row_of(&key, &account).is_some_and(|i| !n.done[i])
        };
        if listed {
            self.on_thread(window, cx, |n, _, cx| n.toggle_star(cx));
            return;
        }
        let change = if mail.starred {
            mail::Change::Unstar
        } else {
            mail::Change::Star
        };
        if self
            .owner
            .update(cx, |n, cx| n.change_unlisted(&mail, &account, change, cx))
        {
            self.last.starred = !mail.starred;
            cx.notify();
        }
    }

    /// One of the main window's thread actions (star, label, move, the More menu), done to
    /// this window's thread: it is made the open one there first, which it usually already
    /// is (double-clicking its row opened this window). Menus open under this window's
    /// buttons, as `window` is this one.
    fn on_thread(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        act: impl FnOnce(&mut Nimbra, &mut Window, &mut Context<Nimbra>),
    ) {
        self.owner.update(cx, |n, cx| {
            let Some(row) = n.row_to_act_on(&self.key, &self.account, cx) else {
                return;
            };
            if n.selected != row || !n.picked.is_empty() {
                n.picked.clear();
                n.open(row);
                n.open_selected(cx);
            }
            act(n, window, cx);
        });
    }

    /// The Snooze menu for this window's thread, under this window's Snooze button: as in
    /// the main window, which acts on it (it is made the open one there first).
    fn snooze(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let at = self.snooze_anchor.get();
        self.on_thread(window, cx, |n, window, cx| n.open_snooze(at, window, cx));
    }

    /// Reply, reply all or forward, written right here in this window.
    pub(super) fn reply(&mut self, kind: ComposeKind, window: &mut Window, cx: &mut Context<Self>) {
        let mail = self.mail(cx);
        let here = window.window_handle();
        self.owner.update(cx, |n, cx| {
            n.reply_in_window(kind, Some(Source::latest(&mail)), here, cx)
        });
    }

    /// The thread's key among its web views.
    fn thread(&self) -> String {
        format!("{}:{}", self.account, self.key)
    }
}

impl Nimbra {
    /// Reply, reply all or forward to `source`, written in the message window `here`.
    pub(super) fn reply_in_window(
        &mut self,
        kind: ComposeKind,
        source: Option<Source>,
        here: gpui::AnyWindowHandle,
        cx: &mut Context<Self>,
    ) {
        // Written in this window's own composer (`desk.rs`), whatever is being written in
        // the others. One already open here stays as it is: `open_compose_from` leaves it.
        self.on_desk(Some(here), cx, |this, cx| {
            if this.compose.is_some() {
                return;
            }
            this.open_compose_from(kind, source, cx);
            if let Some(composer) = &mut this.compose {
                // Floating over the message, as in the main window.
                composer.position = None;
                this.compose_host = Some(here);
                this.compose_detached = false;
            }
            cx.notify();
        });
    }
}

/// How wide this window's toolbar is with Done's, Snooze's and Reply's words: the room left
/// for the traffic lights and its padding, the three words (`worded_action`), Reply all,
/// Forward and the five icons on the right, and (for a thread with its own formatting) the line and
/// the Reader view / Show original button, with the 2pt gaps between them. A narrower
/// window drops the words, so nothing reaches its edge.
fn worded_toolbar(original: bool, cx: &App) -> f32 {
    let mut width = 84.
        + 14.
        + super::reading::worded_action(&t!("reading-done"), cx)
        + super::reading::worded_action(&t!("reading-snooze"), cx)
        + super::reading::worded_action(&t!("reading-reply"), cx)
        + 2. * 30.
        + 5. * 30.
        + 10. * 2.;
    if original {
        let view = super::reading::button_width(&t!("reading-reader-view"), cx).max(
            super::reading::button_width(&t!("reading-show-original"), cx),
        );
        width += 1. + 2. * 6. + view + 2. * 2.;
    }
    width
}

impl Render for MessageWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Every window draws at the interface zoom.
        crate::ui::apply_zoom(window);
        // Messages that have finished folding here are folded, and the last frame's fold
        // lead is gone, as in the main window (`sync_html_view`).
        let (handle, frame) = (window.window_handle(), window.bounds());
        let display = crate::popup::display_of(window, cx);
        self.owner.update(cx, |n, _| {
            n.settle_folds();
            n.window_frames.insert(handle, (frame, display));
        });
        if self._placement.is_none() {
            self._placement = Some(cx.observe_window_bounds(window, |this, window, cx| {
                let (handle, frame) = (window.window_handle(), window.bounds());
                let display = crate::popup::display_of(window, cx);
                this.owner.update(cx, |n, _| {
                    n.window_frames.insert(handle, (frame, display));
                });
            }));
        }
        self.fold_lead.set(None);
        let m = self.mail(cx);
        let (dark, darkened, images, text_scale, moving, folders) = {
            let n = self.owner.read(cx);
            (
                n.dark,
                n.darkens_mail(),
                n.settings.load_images || self.images_loaded,
                crate::webview::zoom_for(n.settings.reader_text),
                n.folds_moving(),
                n.only_folders(&self.account),
            )
        };
        let t = Theme::of(dark);
        window.set_window_title(&m.shown_subject());
        // A reply written here covers the message (and its web view, which is native).
        let compose = self.owner.update(cx, |n, cx| n.hosted_compose(window, cx));
        // A reply floating here: the email's web view (native, so above everything the app
        // draws) keeps showing, with a hole where the reply is.
        let reply_rect = self.owner.update(cx, |n, cx| n.hosted_card(window, cx));
        // Or docked under the conversation, as in the main window: the emails end above it.
        let dock = self
            .owner
            .update(cx, |n, cx| n.hosted_dock_height(window, cx));
        if std::mem::replace(&mut self.had_dock, dock.is_some()) != dock.is_some() && dock.is_some()
        {
            // Docked: the end of the conversation just above it.
            self.scroll.scroll_to_bottom();
        }
        let full_reply = compose.is_some() && reply_rect.is_none() && dock.is_none();
        let original = self.original && m.has_html() && m.loaded;
        let thread = self.thread();
        // The open messages' emails, shown, and the folded ones' loaded hidden, as in the
        // main window.
        let wanted = if original {
            let history = &self.owner.read(cx).history_shown;
            let images_from = &self.owner.read(cx).settings.images_from;
            crate::mail_views::wanted(&m, &thread, false, history, |header| {
                super::reading::sender_trusted(images_from, header, false)
            })
        } else {
            Vec::new()
        };
        let shown: Vec<String> = wanted
            .iter()
            .filter(|w| w.open)
            .map(|w| w.key.clone())
            .collect();
        let look = crate::mail_views::Look {
            images,
            dark,
            darkened,
        };
        let cover = reply_rect
            .filter(|_| compose.is_some())
            .map(crate::mail_views::Cover::Hole);
        // The menu this window draws (`menus::NOTICES_IN_WINDOW`), cut out of its emails.
        let notches = self
            .owner
            .read(cx)
            .inline_menu_in(window.window_handle())
            .into_iter()
            .collect();
        self.mail_views.set_notches(notches);
        if !self.mail_views.sync(
            wanted,
            look,
            &self.account,
            text_scale,
            !full_reply,
            cover,
            window,
        ) {
            self.original = false;
            self.mail_views.clear();
        }
        // Each email shows once its text is laid out, without waiting for its images.
        self.mail_views.measure_waiting();
        // Pictures of the open emails, for while the conversation moves (`email_frame`).
        self.scrolled.note(self.scroll.offset());
        let scrolling = self.scrolled.moving();
        if scrolling {
            // Once it holds still, a frame gives the emails their views back.
            window.request_animation_frame();
        }
        self.mail_views.take_snapshots(moving || scrolling);
        // Its content, when the app does not have it (dropped since, or never fetched):
        // asked for here, as the main window only fetches the thread selected in it.
        let failed = self.fetch_if_missing(&m, cx);
        // Loading: the thread's content, or an open email not drawn yet. Not once it failed.
        let loading = !failed
            && (!m.loaded
                || shown
                    .iter()
                    .filter_map(|key| self.mail_views.slot(key))
                    .any(|slot| slot.waiting()));
        self.reveal(loading && m.loaded, window, cx);
        if self.loading_line.update(loading) {
            window.request_animation_frame();
        }
        let width = from_screen(window.viewport_size().width);

        // As the main window's toolbar (`reading.rs`): the actions as words, then icons.
        let worded = width >= worded_toolbar(m.has_html(), cx);
        // Where this window's menu buttons are, for their menus to open under them.
        let anchors = self.owner.read(cx).menu_anchors.clone();
        let tool = |name: &'static str, label: SharedString, id: usize| {
            let key = crate::shortcuts::label(match id {
                0 => "reply",
                1 => "reply-all",
                2 => "forward-message",
                3 => "mark-done",
                _ => "trash",
            });
            icon_button(&t, name)
                .id(("message-window-tool", id))
                .press(&t)
                .tooltip(tip(t.dark, label, key))
        };
        let action = |name: &'static str, word: SharedString, label: SharedString, id: usize| {
            super::reading::action_button(&t, name, &word, worded)
                .id(("message-window-action", id))
                .press(&t)
                .tooltip(tip(
                    t.dark,
                    label,
                    crate::shortcuts::label(match id {
                        0 => "reply",
                        2 => "forward-message",
                        5 => "snooze",
                        _ => "mark-done",
                    }),
                ))
        };
        let toolbar = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(2.))
            .h(dp(crate::ui::top_bar()))
            // On a Mac the first icon clears the window's traffic lights. Elsewhere the
            // window's buttons are in its own title bar: the icons sit as far from both
            // edges as the main window's reading pane toolbar's (`reading::toolbar`).
            .pl(dp(if cfg!(target_os = "macos") {
                84.
            } else {
                LIST_RIGHT - 7.
            }))
            .pr(dp(LIST_RIGHT - 7.))
            .border_b_1()
            .border_color(t.border)
            .on_mouse_down(MouseButton::Left, |event, window, cx| {
                drag_or_zoom(event, window, cx)
            })
            .child(
                action("done", t!("reading-done"), t!("reading-mark-done"), 3).on_click(
                    cx.listener(|this, _, window, cx| {
                        this.act(window, cx, mail::Change::Archive, |n, row, cx| {
                            n.done_thread(row, cx)
                        })
                    }),
                ),
            )
            // Snooze beside Done, as in the main window; its menu drops from under it.
            .child({
                let anchor = self.snooze_anchor.clone();
                action("clock", t!("reading-snooze"), t!("reading-snooze"), 5)
                    .relative()
                    .child(
                        gpui::canvas(
                            move |bounds, _, _| {
                                anchor.set(Some(gpui::point(
                                    bounds.left(),
                                    bounds.bottom() + to_screen(6.),
                                )))
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .size_full(),
                    )
                    .on_click(cx.listener(|this, _, window, cx| this.snooze(window, cx)))
            })
            // Reply with its word, Reply all and Forward as icons beside it, as in the main
            // window.
            .child(
                action("reply", t!("reading-reply"), t!("reading-reply"), 0).on_click(
                    cx.listener(|this, _, window, cx| this.reply(ComposeKind::Reply, window, cx)),
                ),
            )
            .child(tool("reply-all", t!("reading-reply-all"), 1).on_click(
                cx.listener(|this, _, window, cx| this.reply(ComposeKind::ReplyAll, window, cx)),
            ))
            .child(tool("forward", t!("reading-forward"), 2).on_click(
                cx.listener(|this, _, window, cx| this.reply(ComposeKind::Forward, window, cx)),
            ))
            .child(div().flex_1())
            // Where it goes and what it is, as in the main window's toolbar.
            .child(
                icon_button(&t, if m.starred { "star-fill" } else { "star" })
                    .id("message-window-star")
                    .press(&t)
                    .tooltip(tip(
                        t.dark,
                        t!("reading-star"),
                        crate::shortcuts::label("toggle-star"),
                    ))
                    .when(m.starred, |d| d.bg(t.selected))
                    .on_click(cx.listener(|this, _, window, cx| this.star(window, cx))),
            )
            // No Label where the mail is in folders: there it would move it, as Move to does.
            .when(!folders, |d| {
                d.child(
                    icon_button(&t, "tag")
                        .id("message-window-label")
                        .relative()
                        .child(menus::anchor_for(&anchors, Menu::Labels))
                        .press(&t)
                        .tooltip(tip(
                            t.dark,
                            t!("reading-add-label"),
                            crate::shortcuts::label("label"),
                        ))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.on_thread(window, cx, |n, window, cx| {
                                n.toggle_menu(Menu::Labels, window, cx)
                            })
                        })),
                )
            })
            .child(
                icon_button(&t, "folder-input")
                    .id("message-window-move")
                    .relative()
                    .child(menus::anchor_for(&anchors, Menu::MoveTo))
                    .press(&t)
                    .tooltip(tip(t.dark, t!("reading-move-to"), ""))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.on_thread(window, cx, |n, window, cx| {
                            n.toggle_menu(Menu::MoveTo, window, cx)
                        })
                    })),
            )
            .child(
                tool("trash", t!("reading-move-to-trash"), 4).on_click(cx.listener(
                    |this, _, window, cx| {
                        this.act(window, cx, mail::Change::Trash, |n, row, cx| {
                            n.trash_thread(row, cx)
                        })
                    },
                )),
            )
            .child(
                icon_button(&t, "more")
                    .id("message-window-more")
                    .relative()
                    .child(menus::anchor_for(&anchors, Menu::More))
                    .press(&t)
                    .tooltip(tip(t.dark, t!("reading-more-actions"), ""))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.on_thread(window, cx, |n, window, cx| {
                            n.toggle_menu(Menu::More, window, cx)
                        })
                    })),
            )
            .when(m.has_html(), |d| {
                d.child(div().w(dp(1.)).h(dp(16.)).mx(dp(6.)).bg(t.border_strong))
            })
            .when(m.has_html(), |d| {
                d.child(
                    button(
                        &t,
                        ButtonKind::Ghost,
                        &if self.original {
                            t!("reading-reader-view")
                        } else {
                            t!("reading-show-original")
                        },
                        None,
                    )
                    .id("message-window-view")
                    .press_soft()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.original = !this.original;
                        cx.notify();
                    })),
                )
            });

        let body: AnyElement = if !m.loaded && m.body.is_empty() {
            self.owner
                .read(cx)
                .loading_pane(&t, &m, self.owner.clone())
                .into_any_element()
        } else {
            self.layouts.borrow_mut().clear();
            let selectable = super::selection::Selectable {
                place: super::selection::Place::Window(self.key.clone()),
                layouts: self.layouts.clone(),
            };
            // Emails in their own formatting take the window's whole width; the reader
            // keeps its lines a comfortable length.
            let widest = (!original).then_some(super::reading::READER_WIDEST);
            let conversation = super::reading::Conversation {
                mail: &m,
                emails: original.then_some((&self.mail_views, thread.as_str())),
                selectable: &selectable,
                column: widest.map_or(width, |widest| width.min(widest)),
                widest,
                lead: 0.,
                fold_lead: &self.fold_lead,
                scrolling,
            };
            // Remote images held back: the buttons that load them here, or their sender's
            // from now on, as in the pane.
            let mut under = Vec::new();
            let held = (original && !images)
                .then(|| {
                    let images_from = &self.owner.read(cx).settings.images_from;
                    super::reading::first_held(&m, |header| {
                        super::reading::sender_trusted(images_from, header, false)
                    })
                    .cloned()
                })
                .flatten();
            if let Some(header) = held {
                let always = super::reading::always_offer(&header, false).map(|offer| {
                    let sender = header.from.address.clone();
                    // The window draws again as its owner changes (`observe`).
                    let owner = self.owner.downgrade();
                    super::reading::Trust::of(
                        offer,
                        std::rc::Rc::new(move |whole, _, cx| {
                            owner
                                .update(cx, |n, cx| n.always_load_images(&sender, whole, cx))
                                .ok();
                        }),
                    )
                });
                under.push(
                    super::reading::images_hidden(
                        &t,
                        "message-window-load-images",
                        cx.listener(|this, _, _, cx| {
                            this.images_loaded = true;
                            cx.notify();
                        }),
                        always,
                        cx,
                    )
                    .into_any_element(),
                );
            }
            // The writing help's card asked for here, as the main window's reader has it.
            let here = Some(window.window_handle());
            let content = self.owner.update(cx, |n, cx| {
                under.splice(0..0, n.ai_card_view(&t, &m, here, cx));
                n.conversation(&t, &conversation, under, cx)
            });
            div()
                .id("message-window-scroll")
                .flex_1()
                .min_h(dp(0.))
                .overflow_y_scroll()
                .track_scroll(&self.scroll)
                .when(widest.is_some(), |d| d.flex().flex_col().items_center())
                .child(content)
                .into_any_element()
        };

        // The link pill sits over a docked reply, never on its buttons.
        let peek_bottom = dock.map_or(8., |height| height + 8.);
        // First drawn, or the reply that had the keyboard gone (sent, closed or discarded):
        // the window's own view takes it, so its keys work again.
        let reply_gone =
            std::mem::replace(&mut self.had_reply, compose.is_some()) && compose.is_none();
        if !self.focused_once || reply_gone {
            self.focused_once = true;
            window.focus(&self.focus, cx);
            self.mail_views.release_keyboard();
        }
        // Dragging to select follows the pointer over the whole window.
        let watch = self.owner.update(cx, |n, cx| {
            n.selection_watch(self.layouts.clone(), cx)
                .into_any_element()
        });
        div()
            // Its last pixels at a fractional scale (`ui::backdrop`).
            .children(crate::ui::backdrop(t.surface))
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .child(watch)
            .on_action(cx.listener(|this, _: &crate::input::Copy, _, cx| this.copy(cx)))
            // The same single-letter keys as in the main window, unless a reply is open here.
            .key_context(if compose.is_some() {
                "Composer"
            } else {
                "Mail"
            })
            .track_focus(&self.focus)
            // ⌘W: with a reply open here that has something in it, asks about the draft
            // first; otherwise closes the window.
            .on_action(cx.listener(|this, _: &HideWindow, window, cx| {
                let handle = window.window_handle();
                if this
                    .owner
                    .update(cx, |n, cx| n.may_close_window(handle, cx))
                {
                    window.defer(cx, |window, _| window.remove_window());
                }
            }))
            .on_action(
                cx.listener(|this, _: &Reply, window, cx| {
                    this.reply(ComposeKind::Reply, window, cx)
                }),
            )
            .on_action(cx.listener(|this, _: &ReplyAll, window, cx| {
                this.reply(ComposeKind::ReplyAll, window, cx)
            }))
            .on_action(cx.listener(|this, _: &ForwardMessage, window, cx| {
                this.reply(ComposeKind::Forward, window, cx)
            }))
            .on_action(cx.listener(|this, _: &MarkDone, window, cx| {
                this.act(window, cx, mail::Change::Archive, |n, row, cx| {
                    n.done_thread(row, cx)
                })
            }))
            .on_action(cx.listener(|this, _: &Trash, window, cx| {
                this.act(window, cx, mail::Change::Trash, |n, row, cx| {
                    n.trash_thread(row, cx)
                })
            }))
            // !: Report spam, or Not spam for a thread already in Spam.
            .on_action(cx.listener(|this, _: &ReportSpam, window, cx| {
                let mail = this.mail(cx);
                let Some(change) = this.owner.read(cx).spam_change_of(&mail) else {
                    return;
                };
                this.act(window, cx, change, move |n, row, cx| {
                    n.remove_thread(row, change, cx);
                    true
                })
            }))
            // ⌘J and the palette's writing help: its card shows here, for this thread.
            .on_action(cx.listener(|this, _: &AiSummarize, window, cx| {
                this.on_thread(window, cx, |n, window, cx| {
                    n.ai_summarize(Some(window.window_handle()), cx)
                })
            }))
            .on_action(cx.listener(|this, _: &AiTranslateMessage, window, cx| {
                this.on_thread(window, cx, |n, window, cx| {
                    n.ai_translate_message(Some(window.window_handle()), cx)
                })
            }))
            .on_action(cx.listener(|this, _: &AiTranslateTo, window, cx| {
                this.on_thread(window, cx, |n, window, cx| n.ai_translate_menu(window, cx))
            }))
            // H, and Message › Snooze… in the menu bar, while this window is key.
            .on_action(cx.listener(|this, _: &OpenSnooze, window, cx| this.snooze(window, cx)))
            // V: the Move to menu, under its button.
            .on_action(cx.listener(|this, _: &MoveTo, window, cx| {
                this.on_thread(window, cx, |n, window, cx| {
                    n.toggle_menu(Menu::MoveTo, window, cx)
                })
            }))
            // L: the Label menu, under its button, where the mail has labels.
            .on_action(cx.listener(|this, _: &AddLabel, window, cx| {
                if this.owner.read(cx).only_folders(&this.account) {
                    return;
                }
                this.on_thread(window, cx, |n, window, cx| {
                    n.toggle_menu(Menu::Labels, window, cx)
                })
            }))
            // Z, ⌘Z and Edit › Undo, as in the main window: a reply discarded here comes back
            // here.
            .on_action(
                cx.listener(|this, _: &Undo, _, cx| this.owner.update(cx, |n, cx| n.undo(cx))),
            )
            .on_action(
                cx.listener(|this, _: &MenuUndo, _, cx| this.owner.update(cx, |n, cx| n.undo(cx))),
            )
            .on_action(cx.listener(|this, _: &MenuSnooze, window, cx| this.snooze(window, cx)))
            .on_action(cx.listener(|this, _: &MenuMoveTo, window, cx| {
                this.on_thread(window, cx, |n, window, cx| {
                    n.toggle_menu(Menu::MoveTo, window, cx)
                })
            }))
            .bg(t.surface)
            .font_family(crate::theme::SANS)
            .text_size(dp(13.))
            .line_height(dp(18.))
            .text_color(t.text)
            .child(toolbar)
            .child(self.loading_line.view(&t, "window-loading"))
            // Floating over the conversation, or docked under it (`hosted_compose`).
            .child(body)
            .children(compose)
            // A menu opened here, drawn here (`menus::NOTICES_IN_WINDOW`).
            .children(
                self.owner
                    .update(cx, |n, cx| n.inline_menu_view(window.window_handle(), cx)),
            )
            .children(
                self.owner
                    .read(cx)
                    .peeked_link(&super::selection::Place::Window(self.key.clone()))
                    .map(|link| super::reading::link_peek(&t, link, peek_bottom))
                    .or_else(|| {
                        super::reading::emails_link_peek(&t, &self.mail_views, peek_bottom)
                    }),
            )
            // A docked reply's top edge, grabbed, followed anywhere in the window (floating,
            // its own layer follows it).
            .when(dock.is_some(), |d| {
                let size = window.viewport_size();
                let viewport = (from_screen(size.width), from_screen(size.height));
                let owner = self.owner.clone();
                let released = self.owner.clone();
                d.on_mouse_move(move |event, _, cx| {
                    owner.update(cx, |n, cx| n.drag_composer(event, viewport, cx));
                })
                .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                    released.update(cx, |n, cx| n.release_composer(cx));
                })
            })
            .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                if this.mail_views.pointer_moved(event.position) {
                    cx.notify();
                }
            }))
            // Its own frame where the desktop draws none (`csd`).
            .children(crate::csd::frame(window, &t, false, |window, cx| {
                window.dispatch_action(Box::new(HideWindow), cx)
            }))
    }
}

#[cfg(test)]
#[path = "message_window_tests.rs"]
mod window_tests;
