//! The loading screen: the mail screen itself, with ink where the words will be.
//!
//! The bars along the top are the real components, dimmed and out of reach, and everything
//! under them has the real layout's margins and line heights, so nothing moves when the mail
//! arrives. A slow, faint wave of light runs down both panes. With no split, the list has
//! the window and its rows are at the list's density.
//!
//! It is all in the two greys of `inks`, in soft rounded lines: no accent colours, no pictures,
//! labels or buttons, and nothing marked as open or unread, so that it reads as a place
//! quietly being filled and not as mail.

use super::*;
use crate::list_look::Separation;

/// The rows above EARLIER.
const TODAY: usize = 4;
/// How dim the bars' controls are until there is mail to use them on.
const WAITING: f32 = 0.6;

/// One message in the list, as shares of the room it has.
struct Row {
    sender: f32,
    subject: f32,
    snippet: f32,
}

const fn row(sender: f32, subject: f32, snippet: f32) -> Row {
    Row {
        sender,
        subject,
        snippet,
    }
}

/// Uneven, as mail is. Repeated down the list.
const MAIL: [Row; 9] = [
    row(0.30, 0.46, 0.40),
    row(0.20, 0.34, 0.60),
    row(0.38, 0.62, 0.27),
    row(0.26, 0.28, 0.52),
    row(0.17, 0.52, 0.38),
    row(0.33, 0.40, 0.44),
    row(0.24, 0.70, 0.18),
    row(0.29, 0.31, 0.63),
    row(0.21, 0.48, 0.30),
];

/// The email's paragraphs, as the share of the column each line fills.
const GREETING: [f32; 1] = [0.22];
const OPENING: [f32; 4] = [0.97, 0.92, 0.99, 0.58];
const MIDDLE: [f32; 3] = [0.94, 0.98, 0.41];
const CLOSING: [f32; 2] = [0.88, 0.36];
const SIGN_OFF: [f32; 2] = [0.16, 0.27];

/// The two greys everything is drawn in: where bold words will be, and the rest.
pub(super) fn inks(t: &Theme) -> (Hsla, Hsla) {
    (t.border.opacity(0.8), t.border.opacity(0.45))
}

/// A line of text's ink, centred in that line's height.
pub(super) fn ink(
    width: impl Into<gpui::Length> + Clone,
    thick: f32,
    line: f32,
    color: Hsla,
) -> Div {
    div()
        .flex()
        .flex_shrink_1()
        .min_w(dp(0.))
        .items_center()
        .h(dp(line))
        .w(width)
        .child(div().w_full().h(dp(thick)).rounded_full().bg(color))
}

/// The wave. `down` is how far down the screen the element is, 0 to 1, so that the light
/// travels from the top in both panes at once.
pub(super) fn wave(key: usize, down: f32, element: Div) -> AnyElement {
    element
        .with_animation(
            ("skeleton", key),
            // A slow, faint wave: 30 frames a second are enough (each draws the whole window).
            Animation::new(Duration::from_millis(2400))
                .repeat()
                .with_max_fps(30.),
            move |element, delta| {
                let light = ((delta - down * 0.8) * std::f32::consts::TAU).cos();
                element.opacity(0.9 + 0.1 * light)
            },
        )
        .into_any_element()
}

/// Lies over a bar of real controls, so none hovers or clicks; it still moves the window.
fn shield() -> Div {
    div()
        .absolute()
        .inset_0()
        .occlude()
        .on_mouse_down(MouseButton::Left, drag_or_zoom)
}

impl Nimbra {
    pub(super) fn skeleton(&self, t: &Theme, cx: &App) -> impl IntoElement {
        // Its shapes are decoration: a screen reader hears only that mail is loading.
        div()
            .id("loading")
            .role(gpui::Role::Status)
            .aria_label(t!("list-loading-a11y"))
            .aria_live(gpui::Live::Polite)
            .flex()
            .flex_1()
            .min_w(dp(0.))
            .h_full()
            .bg(t.surface)
            .when(self.list_open, |d| d.child(self.skeleton_list(t, cx)))
            .when(!self.list_fills(), |d| d.child(self.skeleton_reading(t)))
    }

    fn skeleton_list(&self, t: &Theme, cx: &App) -> Div {
        let (strong, soft) = inks(t);
        // All and Unread as the list draws them (`list`): an icon and a word each, in the
        // app's language and as wide as there, All on the active look; Unread without its
        // count, not known yet.
        let filter = |name, label: String| {
            let width = 9. + 16. + 6. + text_width(&label, 13.5, crate::theme::SANS, cx) + 9.;
            (name, label, width)
        };
        let options = [
            filter("inbox", t!("list-filter-all").to_string()),
            filter("mail-dot", t!("list-filter-unread").to_string()),
        ];
        let switch_w = options.iter().map(|(_, _, w)| w).sum::<f32>() + 2.;
        let width = self.list_w();
        let room = width - 1. - LIST_LEFT - LIST_RIGHT;
        let compose = HeaderFit::new(room, (switch_w, 2. * FILTER_ICON_W + 2.), None).compose;
        let switch =
            div()
                .flex()
                .flex_none()
                .gap(dp(2.))
                .children(
                    options
                        .into_iter()
                        .enumerate()
                        .map(|(i, (name, label, width))| {
                            let active = i == 0;
                            let color = if active { t.text } else { t.text2 };
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .gap(dp(6.))
                                .w(dp(width))
                                .h(dp(30.))
                                .px(dp(9.))
                                .rounded(dp(8.))
                                .text_size(dp(13.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(color)
                                .when(active, |d| d.bg(t.selected))
                                .child(icon(name, 16., color))
                                .child(label)
                        }),
                );

        let separation = self.look.separation;
        let heading = |width: f32| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .pl(dp(ROW_PAD))
                .pt(dp(14.))
                .pb(dp(6.))
                .child(ink(px(width), 8., 12., soft).flex_none())
                .when(separation == Separation::Lines, |d| {
                    d.child(super::list::line_beside_heading(t))
                })
        };
        // As the list draws its rows (`list.rs`): their density, and on one line the
        // sender's column.
        let text = self.row_text();
        let sender_w = super::list::sender_column(width);
        // Only those that fit: the wave draws each one again every frame.
        let height = self.frame.map_or(920., |f| from_screen(f.size.height));
        let fitting = ((height - crate::ui::top_bar()) / (text.height() + 2.))
            .ceil()
            .max(1.) as usize;
        let rows = (0..fitting).flat_map(|i| {
            let mail = &MAIL[i % MAIL.len()];
            // Across the window a name is as long as beside the pane, not stretched.
            let name: gpui::Length = if self.list_fills() {
                dp(360. * mail.sender).into()
            } else {
                relative(mail.sender).into()
            };
            let subject = ink(relative(mail.subject), 10., text.second, strong);
            let snippet = ink(relative(mail.snippet), 10., text.second, soft);
            let line = |height: f32| div().flex().items_center().gap(dp(6.)).h(dp(height));
            let top_line = div().flex().items_center().gap(dp(8.)).h(dp(text.first));
            let sender = ink(name, 11., text.first, strong);
            // On one line the sender has its column, and the subject and the start of the
            // email are beside it.
            let (top_line, under) = if text.one_line {
                let words = line(text.first).flex_1().min_w(dp(0.));
                (
                    top_line
                        .child(div().flex().flex_none().w(dp(sender_w)).child(sender))
                        .child(words.child(subject).child(snippet)),
                    vec![],
                )
            } else {
                let under = if text.two_line_preview {
                    let preview = text.preview_line();
                    vec![
                        line(text.second).child(subject),
                        div()
                            .mt(dp(super::list::PREVIEW_GAP - super::list::LINE_GAP))
                            .h(dp(2. * preview))
                            .flex()
                            .flex_col()
                            .justify_between()
                            .child(ink(relative(mail.snippet), 10., preview, soft))
                            .child(ink(relative(mail.snippet * 0.72), 10., preview, soft)),
                    ]
                } else if text.own_lines {
                    vec![
                        line(text.second).child(subject),
                        line(text.second).child(snippet),
                    ]
                } else {
                    vec![line(text.second).child(subject).child(snippet)]
                };
                (top_line.child(sender).child(div().flex_1()), under)
            };
            let top_line = top_line.child(ink(dp(26.), 8., text.first, soft).flex_none());
            let row = div()
                .relative()
                .flex()
                .flex_none()
                .gap(dp(ROW_PAD))
                .px(dp(ROW_PAD))
                .py(dp(text.pad))
                .rounded(dp(12.))
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .h(dp(text.beside()))
                        .child(div().size(dp(text.avatar)).rounded_full().bg(soft)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w(dp(0.))
                        .gap(dp(super::list::LINE_GAP))
                        .child(top_line)
                        .children(under),
                );
            let before = match i {
                0 => Some(heading(34.).into_any_element()),
                TODAY => Some(heading(44.).into_any_element()),
                _ => None,
            };
            // Set apart as the list's rows are, and not part of the wave.
            let row = div()
                .relative()
                .flex_none()
                .child(
                    div()
                        .rounded(dp(12.))
                        .when(separation == Separation::Stripes && i % 2 == 1, |d| {
                            d.bg(t.stripe())
                        })
                        .child(wave(i, i as f32 / 14., row)),
                )
                .when(
                    separation == Separation::Lines && i != 0 && i != TODAY,
                    |d| d.child(super::list::line_between(t, text).top(dp(-1.5))),
                )
                .into_any_element();
            before.into_iter().chain([row])
        });

        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(dp(width))
            .h_full()
            .overflow_hidden()
            .border_r_1()
            .border_color(t.border)
            .child(
                div()
                    .relative()
                    .flex_none()
                    .h(dp(crate::ui::top_bar()))
                    .border_b_1()
                    .border_color(t.border)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .size_full()
                            .pl(dp(LIST_LEFT))
                            .pr(dp(LIST_RIGHT))
                            .opacity(WAITING)
                            .child(switch)
                            .child(div().flex_1())
                            // As the real bar (`list.rs`).
                            .child({
                                let worded = compose != ComposeLook::Icon;
                                super::reading::action_button(
                                    t,
                                    "draft",
                                    &t!("list-compose"),
                                    worded,
                                )
                                .mr(dp(if worded {
                                    -9.
                                } else {
                                    -7.
                                }))
                            }),
                    )
                    .child(shield()),
            )
            // The checking-for-mail strip.
            .child(div().flex_none().h(dp(2.)))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h(dp(0.))
                    .overflow_hidden()
                    .gap(dp(2.))
                    .pl(dp(LIST_LEFT))
                    .pr(dp(LIST_RIGHT))
                    .children(rows),
            )
    }

    fn skeleton_reading(&self, t: &Theme) -> Div {
        let worded = self
            .frame
            .is_none_or(|f| from_screen(f.size.width) - self.pane_left() >= 600.);
        let tools = div()
            .flex()
            .items_center()
            .gap(dp(2.))
            .size_full()
            .overflow_hidden()
            .pl(dp(LIST_RIGHT - 7.))
            .pr(dp(LIST_RIGHT - 7.))
            .opacity(WAITING)
            // As the real toolbar (`reading.rs`).
            .child(icon_button(t, "list"))
            .child(super::reading::toolbar_rule(
                t,
                7.,
                if worded { 9. } else { 7. },
            ))
            .child(super::reading::action_button(
                t,
                "done",
                &t!("reading-done"),
                worded,
            ))
            .child(super::reading::action_button(
                t,
                "clock",
                &t!("reading-snooze"),
                worded,
            ))
            .child(super::reading::action_button(
                t,
                "reply",
                &t!("compose-answer-reply"),
                worded,
            ))
            .child(super::reading::action_button(
                t,
                "forward",
                &t!("compose-answer-forward"),
                worded,
            ))
            .child(div().flex_1())
            .children(
                ["star", "tag", "folder-input", "trash", "more"].map(|name| icon_button(t, name)),
            )
            .when(worded, |d| {
                d.child(super::reading::toolbar_rule(t, 7., 7.))
                    .children(["up", "down"].map(|name| icon_button(t, name)))
            });

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(dp(0.))
            .h_full()
            .overflow_hidden()
            .child(
                div()
                    .relative()
                    .flex_none()
                    .h(dp(crate::ui::top_bar()))
                    .border_b_1()
                    .border_color(t.border)
                    .child(tools)
                    .child(shield()),
            )
            .map(|d| {
                // Whichever view mail opens in.
                if self.original {
                    d.child(self.skeleton_original_head(t))
                        .child(self.skeleton_email(t, super::reading::ORIGINAL_SIDE, 20.))
                } else {
                    d.child(self.skeleton_reader_head(t))
                        .child(self.skeleton_email(t, 64., 8.))
                }
            })
    }

    /// Subject and sender, as they are over an email in its original formatting.
    fn skeleton_original_head(&self, t: &Theme) -> Div {
        let (strong, soft) = inks(t);
        div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(dp(12.))
            .px(dp(super::reading::ORIGINAL_SIDE))
            .pt(dp(16.))
            .pb(dp(super::reading::ORIGINAL_SIDE))
            .border_b_1()
            .border_color(t.border)
            .child(wave(100, 0.05, ink(relative(0.46), 20., 30., strong)))
            // Where a label or a Spam note would be.
            .child(div())
            .child(wave(
                101,
                0.12,
                div()
                    .flex()
                    .items_center()
                    .gap(dp(12.))
                    .child(div().flex_none().size(dp(28.)).rounded_full().bg(soft))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(dp(0.))
                            .child(
                                div()
                                    .flex()
                                    .gap(dp(8.))
                                    .child(ink(dp(112.), 14., 18., strong))
                                    .child(ink(dp(168.), 11., 18., soft)),
                            )
                            .child(ink(dp(138.), 10., 16., soft)),
                    )
                    .child(ink(dp(28.), 10., 16., soft).flex_none()),
            ))
    }

    /// Label, subject and people, as they are in the reader.
    fn skeleton_reader_head(&self, t: &Theme) -> Div {
        let (strong, soft) = inks(t);
        div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(dp(22.))
            .px(dp(64.))
            .pt(dp(40.))
            .pb(dp(24.))
            // Where a label would be.
            .child(div().h(dp(22.)))
            .child(wave(100, 0.1, ink(relative(0.62), 28., 43., strong)))
            .child(div())
            .child(wave(
                101,
                0.18,
                div()
                    .flex()
                    .items_center()
                    .gap(dp(10.))
                    .child(div().flex_none().size(dp(28.)).rounded_full().bg(soft))
                    .child(ink(dp(180.), 11., 18., soft))
                    .child(div().flex_1())
                    .child(ink(dp(28.), 10., 16., soft).flex_none()),
            ))
    }

    /// An email that could be one: a greeting, a few paragraphs and a sign-off, in thin
    /// lines only.
    fn skeleton_email(&self, t: &Theme, side: f32, top: f32) -> Div {
        let (_, soft) = inks(t);
        let paragraph = |lines: &'static [f32]| {
            div().flex().flex_col().children(
                lines
                    .iter()
                    .map(|&share| ink(relative(share), 10., 22., soft)),
            )
        };
        let parts = [
            (0.22, paragraph(&GREETING)),
            (0.30, paragraph(&OPENING)),
            (0.46, paragraph(&MIDDLE)),
            (0.58, paragraph(&CLOSING)),
            (0.70, paragraph(&SIGN_OFF)),
        ];
        div().flex_1().min_h(dp(0.)).overflow_hidden().child(
            div()
                .flex()
                .flex_col()
                .gap(dp(20.))
                .w_full()
                .max_w(dp(680. + 2. * side))
                .px(dp(side))
                .pt(dp(top))
                .children(
                    parts
                        .into_iter()
                        .enumerate()
                        .map(|(i, (down, part))| wave(110 + i, down, part)),
                ),
        )
    }
}
