//! The Settings window: its own window with a sidebar of sections. It reads and changes the
//! app's state (the `Nimbra` entity) and saves the preferences as they change.

use std::time::Instant;

use super::PhotoAnswer;
use super::settings_keys::{
    FocusNext, FocusPrev, FocusSearch, IntoPage, Keyed, ListChoose, ListDown, ListUp, MoveDown,
    MoveUp, OptionNext, OptionPrev, PageNext, PagePrev, ShowPage, Stops,
};
use super::*;
use crate::list_look::{Density, ListLook, Separation, ZeroLook};
use crate::settings::{
    BadgeCount, MarkRead, NotificationAction, NotifyAbout, TextSize, ThemeChoice,
};
use crate::theme::Colors;
use gpui::Role;
use settings_metadata::{SettingMeta, setting};

#[path = "settings_metadata.rs"]
mod settings_metadata;
#[path = "settings_search.rs"]
mod settings_search;

#[path = "swipe_settings.rs"]
mod swipe_settings;

#[cfg(any(target_os = "macos", test))]
#[path = "notification_setup.rs"]
mod notification_setup;

#[path = "settings_backup.rs"]
mod settings_backup;
#[path = "settings_openpgp.rs"]
mod settings_openpgp;
#[path = "settings_smime.rs"]
mod settings_smime;
// Settings › Diagnostics: the report as a page (`super::diagnostics`).
#[path = "settings_diagnostics.rs"]
mod settings_diagnostics;

#[path = "settings_assistants.rs"]
mod settings_assistants;
// Settings › Spaces: the Spaces, and the accounts in each (`super::spaces`).
#[path = "settings_spaces.rs"]
mod settings_spaces;
#[path = "settings_spaces_intro.rs"]
mod settings_spaces_intro;
// Settings › AI: writing help and where its requests go (`crate::ai`).
#[path = "settings_ai.rs"]
pub(super) mod settings_ai;
// Settings › Composing: a signature made by writing help (`Action::Signature`).
#[path = "settings_signature_ai.rs"]
mod settings_signature_ai;
#[path = "settings_signature_picture.rs"]
mod settings_signature_picture;

/// The app's icon on About, in points.
const ABOUT_ICON: f32 = 96.;
/// Above the sidebar's sections and the pane's heading. On a Mac the window's title bar is
/// transparent and its traffic lights sit over the sidebar, so both start below them. Off a
/// Mac the window has the system's title bar (or none, in a tiling window manager): the
/// search field is as far from the top as from the sides (with its own 3 and 12),
/// and the heading a little lower, clear of the window's edge.
const SIDEBAR_TOP: f32 = if cfg!(target_os = "macos") { 49. } else { 9. };
const PANE_TOP: f32 = if cfg!(target_os = "macos") { 44. } else { 16. };
/// The sections' width beside the page.
const SECTIONS_W: f32 = 210.;
/// The narrowest page beside the sections: a window narrower shows one or the other
/// (`SettingsWindow::single`).
const PAGE_MIN: f32 = 400.;
/// The narrowest a page is drawn: a window narrower still (a tiling window manager can make
/// one, whatever the window's minimum size) scrolls it sideways rather than squeezing its
/// text to a few letters a line.
const PAGE_FLOOR: f32 = 360.;
/// The Default mail app row's control, in every state (the Make default button, the badge,
/// or nothing yet): the height that keeps it a 48 pt row like the others (see `row`).
const MAIL_APP_CONTROL: f32 = 28.;

/// The app's icon in its light (Default) and Dark appearances, rendered from
/// `assets/AppIcon.icon` (docs/development.md: how to render them again).
pub(super) static APP_ICON: std::sync::LazyLock<std::sync::Arc<gpui::Image>> =
    std::sync::LazyLock::new(|| crate::ui::png(include_bytes!("../assets/app-icon.png")));
pub(super) static APP_ICON_DARK: std::sync::LazyLock<std::sync::Arc<gpui::Image>> =
    std::sync::LazyLock::new(|| crate::ui::png(include_bytes!("../assets/app-icon-dark.png")));

/// The screenshot states that open Settings (`NIMBRA_SCREEN`), and the section each opens
/// on. One list, read both where the app opens the window and where it picks the section:
/// a state named in one place and not the other opened the window on General.
const SCREENS: &[(&str, Tab)] = &[
    ("settings", Tab::General),
    ("settings-account", Tab::Accounts),
    ("settings-accounts", Tab::Accounts),
    ("settings-accounts-picture", Tab::Accounts),
    ("settings-remove", Tab::Accounts),
    ("settings-smime", Tab::Accounts),
    ("settings-openpgp", Tab::Accounts),
    ("settings-appearance", Tab::Appearance),
    ("settings-reading", Tab::Reading),
    ("settings-composing", Tab::Composing),
    ("settings-composing-html", Tab::Composing),
    ("settings-composing-preview", Tab::Composing),
    ("settings-composing-ai", Tab::Composing),
    ("settings-notifications", Tab::Notifications),
    ("settings-appearance", Tab::Appearance),
    ("settings-privacy", Tab::Privacy),
    ("settings-assistants", Tab::Assistants),
    ("settings-assistants-files", Tab::Assistants),
    ("settings-ai", Tab::Ai),
    ("settings-spaces", Tab::Spaces),
    ("settings-space", Tab::Spaces),
    ("settings-shortcuts", Tab::Shortcuts),
    ("settings-shortcuts-record", Tab::Shortcuts),
    ("settings-shortcuts-replace", Tab::Shortcuts),
    ("settings-shortcuts-search", Tab::Shortcuts),
    ("settings-shortcuts-reset", Tab::Shortcuts),
    ("settings-about", Tab::About),
    ("settings-diagnostics", Tab::Diagnostics),
    ("settings-diagnostics-accounts", Tab::Diagnostics),
];

/// The section a screenshot state opens Settings on, when it opens Settings.
pub(super) fn screen_tab(screen: &str) -> Option<Tab> {
    SCREENS
        .iter()
        .find(|(name, _)| *name == screen)
        .map(|(_, tab)| *tab)
}

/// How a signature is edited in Settings › Composing.
#[derive(Clone, Copy, PartialEq, Debug)]
enum SigMode {
    /// Formatted text, in the composer's own editor.
    Text,
    /// The HTML source.
    Html,
    /// Drawn natively, read-only, as a reader would see it (images as placeholders).
    Preview,
}

/// The chip picked among an account's signatures.
#[derive(Clone, PartialEq)]
enum SigPick {
    Signature(String),
    /// "No signature".
    Nothing,
}

/// The signature editor's height: room for a long signature without the page scrolling.
const SIG_EDITOR_HEIGHT: f32 = 240.;
/// Its toolbar's: the 28pt buttons, 5 above and below, and its line.
const SIG_TOOLBAR_HEIGHT: f32 = 39.;
/// How far in the signature editor's native view sits from its frame's edge (points): past
/// the frame's rounded corners, which the square view would otherwise cover.
const SIG_EDITOR_INSET: f32 = 4.;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Tab {
    General,
    Accounts,
    Appearance,
    Reading,
    Composing,
    Notifications,
    Privacy,
    Assistants,
    Shortcuts,
    // After Shortcuts, so ⌘1 to ⌘9 keep going to the sections they did.
    Ai,
    Spaces,
    About,
    Diagnostics,
}

impl Tab {
    const ALL: [Tab; 13] = [
        Tab::General,
        Tab::Accounts,
        Tab::Appearance,
        Tab::Reading,
        Tab::Composing,
        Tab::Notifications,
        Tab::Privacy,
        Tab::Assistants,
        Tab::Shortcuts,
        Tab::Ai,
        Tab::Spaces,
        Tab::About,
        Tab::Diagnostics,
    ];

    /// The order the sections are drawn (and ↑ ↓ and the page keys go) in: Spaces after
    /// Accounts. ⌘1 to ⌘9 go by `ALL`, so they keep the sections they had.
    const DRAWN: [Tab; 13] = [
        Tab::General,
        Tab::Accounts,
        Tab::Spaces,
        Tab::Appearance,
        Tab::Reading,
        Tab::Composing,
        Tab::Notifications,
        Tab::Privacy,
        Tab::Assistants,
        Tab::Shortcuts,
        Tab::Ai,
        Tab::About,
        Tab::Diagnostics,
    ];

    fn label(self) -> SharedString {
        crate::i18n::lookup(self.key(), None)
    }

    /// The message that names it, which search also reads in English.
    fn key(self) -> &'static str {
        match self {
            Tab::General => "settings-tab-general",
            Tab::Accounts => "settings-tab-accounts",
            Tab::Appearance => "settings-tab-appearance",
            Tab::Reading => "settings-tab-reading",
            Tab::Composing => "settings-tab-composing",
            Tab::Notifications => "settings-tab-notifications",
            Tab::Privacy => "settings-tab-privacy",
            Tab::Assistants => "settings-tab-assistants",
            Tab::Ai => "settings-tab-ai",
            Tab::Spaces => "settings-tab-spaces",
            Tab::Shortcuts => "settings-tab-shortcuts",
            Tab::About => "settings-tab-about",
            Tab::Diagnostics => "settings-tab-diagnostics",
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Tab::General => "zap",
            Tab::Accounts => "users",
            Tab::Appearance => "sun",
            Tab::Reading => "mail",
            Tab::Composing => "draft",
            Tab::Notifications => "bell",
            Tab::Privacy => "lock",
            Tab::Assistants => "link",
            Tab::Ai => "wand-sparkles",
            Tab::Spaces => "layers",
            Tab::Shortcuts => "list",
            Tab::About => "sparkles",
            Tab::Diagnostics => "pulse",
        }
    }
}

/// Where Check for JMAP is for an account in Settings › Accounts.
enum JmapCheck {
    /// Its server is being asked.
    Checking,
    /// The server offers JMAP: the account can switch to it.
    Found(crate::jmap::Discovered),
    /// The server answered without JMAP.
    Missing,
    /// The server could not be asked (offline, or it did not answer).
    Failed,
}

pub(super) struct SettingsWindow {
    owner: Entity<Nimbra>,
    /// Settings › Accounts › Check for JMAP, by account id: asked only when the user
    /// presses it, never on opening the tab.
    jmap_checks: std::collections::HashMap<String, JmapCheck>,
    /// Account › Mailboxes: the connections asked for their folders, so the page can
    /// name the one doing each job before the account has listed them itself.
    mailboxes_listed: std::cell::RefCell<std::collections::HashSet<usize>>,
    /// The server's own folder for each job, by account and job, as last seen: named still
    /// while a change settles, so the row does not blink to "Server default".
    mailbox_defaults: std::cell::RefCell<
        std::collections::HashMap<(String, nimbra_core::mail::Role), mail::Label>,
    >,
    /// Account › Mailboxes: a folder picked for Trash or Spam, asking first in a dialog.
    confirm_mailbox: Option<MailboxPick>,
    /// The language the window's title is in: picking another in General retitles it.
    titled_in: crate::i18n::Language,
    tab: Tab,
    /// Appearance › Mail text size's slider.
    text_slider: super::text_size::SliderState,
    pending_focus: Option<FocusHandle>,
    /// Signatures (Composing): the account shown, `None` for the default account (or the
    /// first).
    sig_account: Option<String>,
    /// The chip picked; `None` until one is, which shows the account's default.
    sig_pick: Option<SigPick>,
    sig_mode: SigMode,
    /// The picked signature's name, and which signature it holds.
    sig_name: Entity<TextInput>,
    sig_name_for: Option<String>,
    /// Composing › Addresses: the name mail from the shown account's own address goes out
    /// with (`AccountRef::name`), and which account it holds.
    own_name: Entity<TextInput>,
    own_name_for: Option<String>,
    /// Composing › Addresses: the shown account's Always Bcc (`Settings::always_bcc_of`),
    /// and which account it holds.
    always_bcc: Entity<TextInput>,
    always_bcc_for: Option<String>,
    /// Accounts › an account's page (its pencil): the account, by id.
    editing_account: Option<String>,
    /// Spaces › a card's ×: the Space asking to be deleted, in a dialog.
    confirm_space_delete: Option<String>,
    /// An account dragged over a Space's card in Settings › Spaces: that Space's id and the
    /// account's, where a slot opens for it (`settings_spaces.rs`).
    space_drop: Option<(String, String)>,
    /// The chips for the next list opened (`open_list`): the account page's Spaces.
    list_chips: Vec<crate::settings::Space>,
    /// The folder tree for the next list opened (`open_list`, `choice_tree`).
    list_tree: Option<Vec<OptionTree>>,
    /// The account page's Name field (`AccountRef::nickname`), and whose it holds.
    nickname: Entity<TextInput>,
    nickname_for: Option<String>,
    /// The HTML source as typed, for the signature it belongs to: what is kept is that,
    /// cleaned, and the source view is not loaded again with the cleaned copy while typing.
    sig_source: Option<(String, String)>,
    /// The signature asking to be deleted (id, name), in a dialog.
    confirm_delete: Option<(String, String)>,
    /// The formatted text and HTML editor: the composer's (a web view), a second one, made
    /// the first time it is needed.
    sig_editor: Option<std::rc::Rc<crate::editor::EditorView>>,
    /// Writing help's chat, open in place of the signature's body (the toolbar's sparkles).
    sig_ai: Option<settings_signature_ai::SigAi>,
    /// What was asked of it for one signature, and the signature before its last answer.
    sig_ai_memory: Option<settings_signature_ai::SigAiMemory>,
    /// A signature writing help just made (or Undo put back): shown with a reveal once the
    /// editor has it (`EditorView::reveal`).
    sig_reveal: bool,
    sig_editor_failed: bool,
    sig_editor_ready: bool,
    /// The signature editor's page has drawn since it was made (hidden until then, so its
    /// blank first frames never flash).
    sig_painted: bool,
    sig_editor_dark: Option<bool>,
    /// What the editor shows (signature id, mode), and the session it was loaded as.
    sig_loaded: Option<(String, SigMode)>,
    sig_session: u64,
    /// Bold, italic, underline (then bullets, numbers) at the editor's cursor: its toolbar's
    /// buttons show which are on.
    sig_format: [bool; 8],
    sig_shown: bool,
    /// GPUI's keyboard focus while typing in the editor (its "Editor" key context), and
    /// whether it had it at the last frame.
    sig_editor_focus: FocusHandle,
    /// The editor view's left edge (window points), for its toolbar's menus.
    sig_editor_left: std::rc::Rc<std::cell::Cell<f32>>,
    sig_keys: bool,
    /// Escape in the editor: it gave up the keyboard, its stop keeping the focus, until the
    /// focus moves on (Tab) or a click goes back in.
    sig_parked: bool,
    /// The editor's stop has the focus (typing in it, or parked there): its frame shows it,
    /// a ring outside being cut off by the card.
    sig_focused: bool,
    /// Tab (`Some(false)`) or Shift-Tab and ↑ at the very start (`Some(true)`) in the
    /// editor: the next control or the one before, at the next frame (the editor's events
    /// come without the window).
    sig_tab: Option<bool>,
    /// The account field's place in the window (left, bottom, width), where its list opens.
    sig_anchor: std::rc::Rc<std::cell::Cell<(f32, f32, f32)>>,
    /// The signature chips' row, scrolled sideways when they do not fit, and whether it has
    /// been drawn once since Composing opened (its width is known from the second frame).
    sig_chips_scroll: gpui::ScrollHandle,
    sig_chips_measured: bool,
    /// The signature (id) whose picture is being read and prepared.
    sig_picture_busy: Option<String>,
    /// The pictures in the text editor's signature, by the placeholder id the editor holds
    /// them by (`nimbra-img:`), as a message's are (`paste_media`).
    sig_images: HashMap<String, crate::paste_media::InlineImage>,
    /// Pictures chosen from another tab, put in once the text editor opens.
    sig_pending_pictures: Vec<crate::paste_media::InlineImage>,
    /// Why the last picture chosen could not be used, for the signature (id) it was for.
    sig_picture_note: Option<(String, SharedString)>,
    /// A signature just made, whose chip the row scrolls to when it is next drawn.
    sig_scroll_to: Option<String>,
    /// A press on the chips that may drag them sideways, and whether the last press did
    /// (then letting go picks nothing).
    sig_drag: Option<crate::drag_scroll::DragScroll>,
    sig_dragged: bool,
    sig_picker: Option<gpui::WindowHandle<AccountPicker>>,
    /// Addresses (Composing): the account shown, `None` for the default account (or the
    /// first); the add row's fields; why the last address typed was refused; and the
    /// account field's place in the window, as `sig_anchor`.
    alias_account: Option<String>,
    alias_address: Entity<TextInput>,
    alias_name: Entity<TextInput>,
    /// The account whose domain the address field's placeholder shows.
    alias_placeholder_for: Option<String>,
    alias_error: Option<crate::settings::AliasRefused>,
    alias_anchor: std::rc::Rc<std::cell::Cell<(f32, f32, f32)>>,
    /// An account's page › Shared mailboxes (a Microsoft account's): the address field and
    /// the account it is for, why the last address typed was not added, and the account
    /// whose check with Microsoft is underway (Add is busy meanwhile).
    shared_address: Entity<TextInput>,
    shared_for: Option<String>,
    shared_error: Option<SharedString>,
    shared_checking: Option<String>,
    /// Appearance › Colors › Custom: the theme whose colours are edited (None: the one
    /// shown), the colour picked to change (`theme::CUSTOM_ROLES`), and its hex field with
    /// the colour it was last filled with.
    custom_dark: Option<bool>,
    custom_role: usize,
    custom_hex: Entity<TextInput>,
    custom_hex_for: Option<(bool, usize, u32)>,
    /// The width a card's row has inside its padding, at the window's width now: what a
    /// segmented choice must fit in (beside its label), or it is drawn as a list field.
    room: f32,
    /// The window is too narrow for the sections beside the page, so it shows one of them.
    single: bool,
    /// In a narrow window, the sections are shown rather than the page.
    listing: bool,
    /// The window's device pixels per screen point, for pictures made to its pixels.
    scale: f32,
    /// The app icons' thumbnails being made, for the appearance and pixels asked.
    thumbs_making: Option<u32>,
    /// The field whose list is open (with `sig_picker`), so a screen reader hears it
    /// expanded.
    list_from: Option<&'static str>,
    /// Each list field's place in the window (left, bottom, width), by the choice's id.
    choice_anchors: std::cell::RefCell<HashMap<&'static str, ChoiceAnchor>>,
    /// The "Send new messages from" field's place in the window, as `sig_anchor`.
    send_anchor: std::rc::Rc<std::cell::Cell<(f32, f32, f32)>>,
    /// A first click on a destructive button arms it; a second within 4 s does it.
    armed: Option<(&'static str, Instant)>,
    /// Settings › Assistants, once read (`settings_assistants`), and whether it is being.
    assistants: Option<settings_assistants::Assistants>,
    assistants_loading: bool,
    /// Settings › AI's fields and what it read (`settings_ai`).
    ai: settings_ai::AiPane,
    /// Privacy & Security › Blocked senders: each account's blocked addresses (account id,
    /// address, its senders), read from the account's store when the section shows (and
    /// again whenever this window is brought forward); `None` until read.
    blocked: Option<Vec<(String, String, Vec<String>)>>,
    blocked_reading: bool,
    /// Accounts and Privacy & Security › storage: each account's mail on this device and
    /// the drive it is on, measured in the background when a section showing it opens (and
    /// again whenever this window is brought forward or mail is cleared); `None` until
    /// measured.
    usage: Option<std::rc::Rc<crate::storage::Usage>>,
    usage_reading: bool,
    /// Counts each time `usage` is forgotten, so a measure begun before is dropped.
    usage_asked: u64,
    /// Privacy & Security shows its Blocked senders page (with Back) instead of itself.
    blocked_page: bool,
    /// Assistants MCP shows every assistant's activity (with Back) instead of itself.
    activity_page: bool,
    /// Diagnostics: what the page shows and the report made from it, made when the section
    /// shows (`read_diagnostics`); `None` until the first is made. A new one is made while
    /// the last stays shown, with `diagnostics_reading` on.
    diagnostics: Option<(super::diagnostics::Facts, super::diagnostics::Report)>,
    diagnostics_reading: bool,
    /// Diagnostics before its first report is made: the app's state, taken as the page is
    /// first drawn and kept for the report, so the page has its cards at once and only the
    /// log waits.
    diagnostics_facts: Option<super::diagnostics::Facts>,
    /// How many reports were asked for: only the last one asked for is shown.
    diagnostics_reads: usize,
    /// Diagnostics: the log's lines shown (at first), and the accounts (folded at first),
    /// as last left while the app runs (`settings_diagnostics::kept_look`).
    diagnostics_log: bool,
    diagnostics_accounts: bool,
    /// Diagnostics shows the sample's report (the screenshot states).
    diagnostics_sample: bool,
    /// Diagnostics › Clear log asks first, in a dialog.
    confirm_clear_log: bool,
    /// Diagnostics › Log's lines wrap (`settings_diagnostics::wraps`).
    diagnostics_wrap: bool,
    /// Diagnostics › Log's block, which scrolls inside the page (to its last line when
    /// the log is read or shown).
    diagnostics_log_scroll: gpui::ScrollHandle,
    /// Diagnostics: what the last button did ("Copied"), or why it could not.
    diagnostics_note: Option<SharedString>,
    /// The Copy button just used (its id), which reads "Copied" for a moment.
    copied: Option<&'static str>,
    /// Backup: what Export or Import did last, or why it could not.
    backup_note: Option<SharedString>,
    #[cfg(target_os = "macos")]
    guide: notification_setup::Guide,
    /// Backup: a file read and checked, waiting for the dialog's Replace.
    confirm_import: Option<settings_backup::Import>,
    /// S/MIME: a certificate file picked, waiting for its password (typed in
    /// `smime_password`, a secure field emptied as soon as it is used).
    smime_picked: Option<settings_smime::Picked>,
    smime_password: Entity<TextInput>,
    /// S/MIME: why the last import did not work, for the account (id) whose page shows it.
    smime_note: Option<(String, SharedString)>,
    /// S/MIME: the account whose Remove asks for confirmation.
    smime_removing: Option<String>,
    /// OpenPGP: what its rows are in the middle of (`settings_openpgp`).
    openpgp: settings_openpgp::State,
    /// OpenPGP: a key's passphrase, asked only when it has one, or a backup's; a secure
    /// field emptied as soon as it is used.
    openpgp_passphrase: Entity<TextInput>,
    /// The account whose Remove asks for confirmation (id, address), in a dialog.
    confirm_remove: Option<(String, String)>,
    /// The dialog's keyboard focus, for Esc and Return.
    dialog_focus: FocusHandle,
    /// The dialog's Cancel and its confirming button, which Tab goes between while it is
    /// open; and the control that opened it, which has the focus again once it closes.
    dialog_buttons: [FocusHandle; 2],
    dialog_return: Option<FocusHandle>,
    /// Every control's keyboard focus, and the content's scroll (`settings_keys`).
    stops: Stops,
    /// The search field above the sections, and the settings its query finds.
    sidebar_search: Entity<TextInput>,
    search_hits: Vec<&'static SettingMeta>,
    /// The result ↑ and ↓ moved to, or `None` while the field itself is the place.
    search_at: Option<usize>,
    search_scroll: gpui::ScrollHandle,
    /// The control a result chosen with the keyboard focused. Return still held down from
    /// choosing it repeats on that control, and is kept from pressing it (`held_on_jump`).
    search_jump: Option<FocusHandle>,
    /// The sections' focus: on the section shown, ↑ and ↓ going through them.
    sidebar_focus: FocusHandle,
    /// A segmented choice that just changed: the option it slides from, when, and a
    /// count that keys the slide.
    slides: std::collections::HashMap<&'static str, (usize, Instant, usize)>,
    /// Which app opens email links, as last read (read again whenever this window is
    /// brought forward: it is changed in other apps too).
    mail_app: Option<crate::integration::MailApp>,
    making_default: bool,
    /// Shortcuts: the action whose key is being typed (with a first step typed so far, for
    /// a two-step key like G then I), the keyboard focus that takes it, a question before a
    /// key moves from another action, and why a key was refused.
    record: Option<Record>,
    /// Shortcuts: the field that finds actions by name.
    sc_search: Entity<TextInput>,
    record_focus: FocusHandle,
    /// The shortcut whose key was typed last, whose field has the keyboard after.
    last_record: Option<&'static str>,
    /// Whether the recorder had the keyboard at the last frame.
    record_held: bool,
    record_epoch: usize,
    ask: Option<Ask>,
    refused: Option<(&'static str, SharedString)>,
    /// Reset all shortcuts, or choosing a preset over keys changed by hand, asks first, in
    /// a dialog: `reset_to` is the preset the keys go back to.
    confirm_reset_shortcuts: bool,
    reset_to: crate::shortcuts::Preset,
    _activation: Option<gpui::Subscription>,
    _subscriptions: Vec<gpui::Subscription>,
}

/// Prefer the active account, falling back to the first enabled one.
/// Both the pencil and picture picker require an enabled account.
fn enabled_account_index(n: &Nimbra) -> usize {
    n.settings
        .accounts
        .iter()
        .enumerate()
        .filter(|(_, a)| !n.settings.off_accounts.contains(&a.id))
        .min_by_key(|(_, a)| a.id != n.account_id)
        .map_or(0, |(index, _)| index)
}

fn edit_account_target(n: &Nimbra) -> gpui::ElementId {
    ("edit-account", enabled_account_index(n)).into()
}

fn has_account(n: &Nimbra) -> bool {
    n.settings.on_accounts().next().is_some()
}

/// Gmail, signed in with Google or over IMAP: its folders are labels, so an account's page
/// offers only Archive among the mailbox behaviors (`mailboxes_group`).
fn is_gmail(account: &crate::settings::AccountRef) -> bool {
    account.kind() == AccountKind::Gmail || account.servers.as_ref().is_some_and(|s| s.is_gmail())
}

/// The first enabled account that isn't Gmail, the current one first: the account whose
/// page has Trash, Spam, Sent and Drafts.
fn folder_account_index(n: &Nimbra) -> Option<usize> {
    n.settings
        .accounts
        .iter()
        .enumerate()
        .filter(|(_, a)| !n.settings.off_accounts.contains(&a.id) && !is_gmail(a))
        .min_by_key(|(_, a)| a.id != n.account_id)
        .map(|(index, _)| index)
}

/// Search's way to the account whose page has a folder-only mailbox behavior.
fn folder_account_target(n: &Nimbra) -> gpui::ElementId {
    ("edit-account", folder_account_index(n).unwrap_or(0)).into()
}

fn has_folder_account(n: &Nimbra) -> bool {
    folder_account_index(n).is_some()
}

/// With Spaces on and at least one Space: the Spaces groups under Notifications.
fn has_spaces(n: &Nimbra) -> bool {
    n.settings.spaces_on() && !n.settings.spaces.is_empty()
}

fn can_import_signature(n: &Nimbra, account: &str, html: &str) -> bool {
    !html.is_empty() && !n.settings.has_signature_html(account, html)
}

impl SettingsWindow {
    /// Puts `text` on the clipboard, and has the Copy button `id` read "Copied" for a moment.
    fn copy_text(&mut self, id: &'static str, text: String, cx: &mut Context<Self>) {
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
        self.copied = Some(id);
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(1400))
                .await;
            this.update(cx, |this, cx| {
                if this.copied == Some(id) {
                    this.copied = None;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Whether the Copy button `id` was just used (`copy_text`).
    fn just_copied(&self, id: &str) -> bool {
        self.copied == Some(id)
    }

    /// `dark` comes from the app (which is busy opening this window, so it cannot be read
    /// here). The window opens on General; `show` moves it to another section.
    pub(super) fn new(owner: Entity<Nimbra>, dark: bool, cx: &mut Context<Self>) -> Self {
        let t = Theme::of(dark);
        let subscriptions = vec![cx.observe(&owner, |_, _, cx| cx.notify())];
        let screen = std::env::var("NIMBRA_SCREEN").unwrap_or_default();
        // NIMBRA_SCREEN=settings-remove opens Accounts asking to remove the first one.
        let asking = (screen == "settings-remove")
            .then(|| owner.read(cx).settings.accounts.first().cloned())
            .flatten()
            .map(|a| (a.id, a.email));
        // NIMBRA_SCREEN=settings-smime (or settings-openpgp) opens the first account's
        // page, with its S/MIME and OpenPGP.
        let editing_account = matches!(screen.as_str(), "settings-smime" | "settings-openpgp")
            .then(|| {
                owner
                    .read(cx)
                    .settings
                    .accounts
                    .first()
                    .map(|a| a.id.clone())
            })
            .flatten();
        // The HTML and Preview screenshots show the sample's signature in HTML (its second).
        let sig_mode = match screen.as_str() {
            "settings-composing-html" => SigMode::Html,
            "settings-composing-preview" => SigMode::Preview,
            _ => SigMode::Text,
        };
        let sig_pick = (sig_mode != SigMode::Text)
            .then(|| owner.read(cx).settings.signatures.get(1).cloned())
            .flatten()
            .map(|s| SigPick::Signature(s.id));
        // Settings' own fields are stops in its Tab order like its other controls.
        let field = |cx: &mut Context<Self>, hint: fn() -> SharedString| {
            cx.new(|cx| {
                let mut input = TextInput::translated(cx, hint, t.faint, t.violet);
                input.tab_moves_focus();
                input
            })
        };
        let sig_name = field(cx, || t!("settings-signature-name-placeholder"));
        let own_name = field(cx, || t!("settings-address-name-placeholder"));
        let always_bcc = field(cx, || t!("settings-always-bcc-placeholder"));
        let nickname = field(cx, SharedString::default);
        let smime_password = field(cx, || t!("settings-smime-password-placeholder"));
        smime_password.update(cx, |input, _| input.set_secret(true));
        let openpgp_passphrase = field(cx, || t!("settings-openpgp-passphrase-placeholder"));
        openpgp_passphrase.update(cx, |input, _| input.set_secret(true));
        let alias_address = field(cx, || "name@domain".into());
        let alias_name = field(cx, || t!("settings-alias-name-placeholder"));
        let shared_address = field(cx, || "support@example.com".into());
        let custom_hex = field(cx, || "#6e5cf6".into());
        let ai_base = field(cx, || crate::ai::settings::OLLAMA.into());
        let ai_key = field(cx, || t!("settings-ai-key-placeholder"));
        ai_key.update(cx, |input, _| input.set_secret(true));
        let sidebar_focus = cx.focus_handle().tab_stop(true);
        let mut subscriptions = subscriptions;
        let record_focus = cx.focus_handle();
        let dialog_focus = cx.focus_handle();
        let sidebar_search = field(cx, || t!("settings-search"));
        // As tall as the main window's search, its cursor the text's height.
        sidebar_search.update(cx, |input, _| input.fit_text());
        subscriptions.push(
            cx.subscribe(&sidebar_search, |this, _, event: &InputEvent, cx| {
                this.search_event(event, cx);
            }),
        );
        let sc_search = cx.new(|cx| {
            let mut input =
                TextInput::translated(cx, || t!("settings-shortcuts-search"), t.faint, t.violet);
            input.tab_moves_focus();
            // The screenshot of a search: NIMBRA_SEARCH typed, or "reply".
            if screen == "settings-shortcuts-search" {
                let typed = std::env::var("NIMBRA_SEARCH").unwrap_or_else(|_| "reply".into());
                input.set(typed, usize::MAX, cx);
            }
            input
        });
        subscriptions.push(cx.subscribe(&sc_search, |_, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Changed) {
                cx.notify();
            }
        }));
        // Closed while a key was being typed: the app's keys come back.
        let window = cx.entity_id();
        subscriptions.push(cx.on_release(move |this: &mut SettingsWindow, cx| {
            this.owner
                .update(cx, |owner, cx| owner.cancel_jmap_conversion(window, cx));
            if this.record.is_some() {
                crate::apply_shortcuts(cx);
            }
        }));
        // Return in either field adds the address; typing clears why the last was refused.
        for field in [&alias_address, &alias_name] {
            subscriptions.push(cx.subscribe(
                field,
                |this, _, event: &InputEvent, cx| match event {
                    InputEvent::Enter => this.add_alias(cx),
                    InputEvent::Changed if this.alias_error.take().is_some() => cx.notify(),
                    _ => {}
                },
            ));
        }
        // The same for a shared mailbox's address.
        subscriptions.push(
            cx.subscribe(
                &shared_address,
                |this, _, event: &InputEvent, cx| match event {
                    InputEvent::Enter => this.add_shared_mailbox(cx),
                    InputEvent::Changed if this.shared_error.take().is_some() => cx.notify(),
                    _ => {}
                },
            ),
        );
        subscriptions.push(cx.subscribe(&smime_password, |this, _, event, cx| {
            this.smime_password_event(event, cx)
        }));
        subscriptions.push(cx.subscribe(&openpgp_passphrase, |this, _, event, cx| {
            this.openpgp_passphrase_event(event, cx)
        }));
        subscriptions.push(cx.subscribe(&sig_name, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Changed) {
                this.name_changed(cx);
            }
        }));
        subscriptions.push(
            cx.subscribe(&custom_hex, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Changed) {
                    this.custom_hex_changed(cx);
                }
            }),
        );
        subscriptions.push(cx.subscribe(&ai_base, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Changed) {
                this.ai_field_changed(cx);
            }
        }));
        subscriptions.push(cx.subscribe(&ai_key, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Enter) {
                this.ai_save_key(cx);
            }
        }));
        subscriptions.push(cx.subscribe(&own_name, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Changed) {
                this.own_name_changed(cx);
            }
        }));
        subscriptions.push(
            cx.subscribe(&always_bcc, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Changed) {
                    this.always_bcc_changed(cx);
                }
            }),
        );
        subscriptions.push(cx.subscribe(&nickname, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Changed) {
                this.nickname_changed(cx);
            }
        }));
        SettingsWindow {
            text_slider: Default::default(),
            owner,
            jmap_checks: Default::default(),
            mailboxes_listed: Default::default(),
            mailbox_defaults: Default::default(),
            confirm_mailbox: None,
            // A screenshot state opens on its own section (`SCREENS`); otherwise General.
            tab: screen_tab(&screen).unwrap_or(Tab::General),
            // The screenshot of a key being typed holds the keyboard, as a click would.
            pending_focus: match screen.as_str() {
                "settings-shortcuts-record" => Some(record_focus.clone()),
                "settings-shortcuts-reset" => Some(dialog_focus.clone()),
                // The keyboard starts in the sections; ⌘F or Ctrl+F goes to the search.
                _ => Some(sidebar_focus.clone()),
            },
            sig_account: None,
            sig_pick,
            sig_mode,
            sig_name,
            sig_name_for: None,
            own_name,
            own_name_for: None,
            always_bcc,
            always_bcc_for: None,
            editing_account,
            confirm_space_delete: None,
            space_drop: None,
            list_chips: Vec::new(),
            list_tree: None,
            nickname,
            nickname_for: None,
            sig_source: None,
            confirm_delete: None,
            sig_editor: None,
            sig_ai: None,
            sig_ai_memory: None,
            sig_reveal: false,
            sig_editor_failed: false,
            sig_editor_ready: false,
            sig_painted: false,
            sig_editor_dark: None,
            sig_loaded: None,
            sig_session: 0,
            sig_format: [false; 8],
            sig_shown: false,
            // A stop in the Tab order: Tab into it puts the keys in the editor.
            sig_editor_focus: cx.focus_handle().tab_stop(true),
            sig_editor_left: Default::default(),
            sig_keys: false,
            sig_parked: false,
            sig_focused: false,
            sig_tab: None,
            sig_anchor: Default::default(),
            sig_chips_scroll: gpui::ScrollHandle::new(),
            sig_picture_busy: None,
            sig_images: HashMap::new(),
            sig_pending_pictures: Vec::new(),
            sig_picture_note: None,
            sig_scroll_to: None,
            sig_chips_measured: false,
            sig_drag: None,
            sig_dragged: false,
            sig_picker: None,
            alias_account: None,
            alias_address,
            alias_name,
            alias_placeholder_for: None,
            alias_error: None,
            alias_anchor: Default::default(),
            shared_address,
            shared_for: None,
            shared_error: None,
            shared_checking: None,
            custom_dark: None,
            custom_role: 0,
            custom_hex,
            custom_hex_for: None,
            room: f32::MAX,
            single: false,
            listing: false,
            scale: 2.,
            thumbs_making: None,
            list_from: None,
            choice_anchors: Default::default(),
            send_anchor: Default::default(),
            armed: None,
            assistants: None,
            assistants_loading: false,
            ai: settings_ai::AiPane::new(ai_base, ai_key),
            confirm_remove: asking,
            dialog_focus,
            dialog_buttons: [cx.focus_handle(), cx.focus_handle()],
            dialog_return: None,
            stops: Stops::new(),
            sidebar_search,
            search_hits: Vec::new(),
            search_at: None,
            search_scroll: gpui::ScrollHandle::new(),
            search_jump: None,
            sidebar_focus,
            slides: std::collections::HashMap::new(),
            mail_app: None,
            making_default: false,
            record: (screen == "settings-shortcuts-record").then_some(Record {
                id: "next",
                first: None,
            }),
            sc_search,
            record_focus,
            last_record: None,
            record_held: false,
            record_epoch: 0,
            // The screenshot of the question: G typed for Next conversation (every Go to has it),
            // under Previous conversation left with no key (in memory only, never saved).
            ask: (screen == "settings-shortcuts-replace").then(|| {
                crate::shortcuts::set_current(crate::shortcuts::clear(
                    &crate::shortcuts::current(),
                    "prev",
                ));
                Ask {
                    id: "next",
                    keys: vec!["g".into()],
                    losers: vec![
                        "go-inbox",
                        "go-starred",
                        "go-snoozed",
                        "go-sent",
                        "go-drafts",
                        "go-all-mail",
                    ],
                    reset: false,
                }
            }),
            refused: None,
            // The screenshot of Reset all asking, with two shortcuts changed (in memory only).
            confirm_reset_shortcuts: screen == "settings-shortcuts-reset" && {
                use crate::shortcuts::{clear, current, replace, set_current};
                set_current(replace(&clear(&current(), "prev"), "mark-done", "d"));
                true
            },
            reset_to: crate::shortcuts::Preset::Nimbra,
            blocked: None,
            blocked_reading: false,
            usage: None,
            usage_reading: false,
            usage_asked: 0,
            diagnostics: None,
            diagnostics_reading: false,
            diagnostics_facts: None,
            diagnostics_reads: 0,
            diagnostics_log: settings_diagnostics::kept_look().1,
            // NIMBRA_SCREEN=settings-diagnostics-accounts opens it with the accounts shown.
            diagnostics_accounts: settings_diagnostics::kept_look().2
                || screen == "settings-diagnostics-accounts",
            diagnostics_sample: screen.starts_with("settings-diagnostics"),
            confirm_clear_log: false,
            diagnostics_wrap: settings_diagnostics::kept_look().0,
            diagnostics_log_scroll: gpui::ScrollHandle::new(),
            diagnostics_note: None,
            copied: None,
            backup_note: None,
            #[cfg(target_os = "macos")]
            guide: Default::default(),
            confirm_import: None,
            smime_picked: None,
            smime_password,
            smime_note: None,
            smime_removing: None,
            openpgp: Default::default(),
            openpgp_passphrase,
            blocked_page: false,
            activity_page: false,
            _activation: None,
            titled_in: crate::i18n::language(),
            _subscriptions: subscriptions,
        }
    }

    /// Moves to a section; for Composing, to `account`'s addresses and signatures when one
    /// is given.
    pub(super) fn show(&mut self, tab: Tab, account: Option<String>, cx: &mut Context<Self>) {
        self.clear_search(cx);
        if self.tab == Tab::Accounts && tab != Tab::Accounts {
            let id = cx.entity_id();
            let owner = self.owner.clone();
            cx.defer(move |cx| owner.update(cx, |owner, cx| owner.cancel_jmap_conversion(id, cx)));
        }
        if tab != self.tab {
            self.end_record(cx);
            self.sig_chips_measured = false;
            self.editing_account = None;
        }
        self.tab = tab;
        #[cfg(target_os = "macos")]
        if tab == Tab::Notifications {
            crate::notify::refresh_settings();
        }
        self.listing = false;
        if tab == Tab::Diagnostics {
            self.read_diagnostics(cx);
        }
        self.armed = None;
        self.blocked = None;
        self.forget_usage();
        self.blocked_page = false;
        self.activity_page = false;
        if let Some(account) = account {
            if self.alias_account.as_ref() != Some(&account) {
                self.alias_account = Some(account.clone());
                self.alias_error = None;
            }
            if self.sig_account.as_ref() != Some(&account) {
                self.sig_account = Some(account);
                self.sig_pick = None;
            }
        }
        cx.notify();
    }

    /// Accounts shows `account`'s page (`account_page`).
    pub(super) fn open_account_page(&mut self, account: Option<String>) {
        self.editing_account = account;
    }

    /// The control with the stop `id` focused and scrolled into view once the page draws,
    /// with the focus ring, as a search result shows it.
    pub(super) fn focus_setting(&mut self, id: &'static str, cx: &mut Context<Self>) {
        crate::ui::set_keyboard_focus(true);
        self.reveal_in_diagnostics(id);
        self.pending_focus = Some(self.stops.handle(id, cx));
        self.stops.reveal();
        cx.notify();
    }

    /// Reads each account's blocked senders from its store (open stores only), off the
    /// main thread. Blocking (disk), in the background.
    fn read_blocked(&mut self, cx: &mut Context<Self>) {
        if self.blocked_reading {
            return;
        }
        self.blocked_reading = true;
        let n = self.owner.read(cx);
        let stores: Vec<(String, String, Option<std::sync::Arc<crate::store::Store>>)> = n
            .settings
            .accounts
            .iter()
            .map(|a| (a.id.clone(), a.email.clone(), n.store_of(&a.id)))
            .collect();
        cx.spawn(async move |this, cx| {
            let lists = cx
                .background_spawn(async move {
                    stores
                        .into_iter()
                        .filter_map(|(id, email, store)| {
                            let mut senders = crate::blocking::load(&*store?).senders;
                            senders.sort();
                            senders.dedup();
                            Some((id, email, senders))
                        })
                        .collect::<Vec<_>>()
                })
                .await;
            this.update(cx, |this, cx| {
                this.blocked_reading = false;
                this.blocked = Some(lists);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Measures each account's mail on this device and the drive it is on, off the main
    /// thread (`storage::measure`), once; `usage` holds the answer. Blocking (disk), in the
    /// background.
    fn read_usage(&mut self, cx: &mut Context<Self>) {
        if self.usage_reading {
            return;
        }
        self.usage_reading = true;
        let asked = self.usage_asked;
        let n = self.owner.read(cx);
        let accounts: Vec<_> = n
            .settings
            .accounts
            .iter()
            .map(|a| (a.id.clone(), n.store_of(&a.id), n.db_of(&a.id)))
            .collect();
        cx.spawn(async move |this, cx| {
            let usage = cx
                .background_spawn(async move { crate::storage::measure(accounts) })
                .await;
            this.update(cx, |this, cx| {
                this.usage_reading = false;
                if this.usage_asked == asked {
                    this.usage = Some(std::rc::Rc::new(usage));
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The window came forward: senders may have been blocked or unblocked in the main
    /// window, and mail kept or cleared there, so both are read again. What is on screen
    /// stays until the new answers are in: on Linux the pointer passing over the window
    /// brings it forward, and emptying them each time made Privacy & Security's rows blink
    /// in and out.
    fn came_forward(&mut self, cx: &mut Context<Self>) {
        if self.blocked.is_some() {
            self.read_blocked(cx);
        }
        if self.usage.is_some() {
            self.read_usage(cx);
        }
    }

    /// Drops the measure, and any still running, so the next look measures again.
    fn forget_usage(&mut self) {
        self.usage = None;
        self.usage_asked += 1;
    }

    /// The measure, starting one when there is none yet (it shows once it is done).
    fn usage(&mut self, cx: &mut Context<Self>) -> Option<std::rc::Rc<crate::storage::Usage>> {
        if self.usage.is_none() {
            self.read_usage(cx);
        }
        self.usage.clone()
    }

    /// Unblocks `address` in `account`: off its block list, and never learnt again from
    /// their mail still in the Blocked label (`blocking::set`). Their mail already there
    /// stays. Blocking (disk), in the background.
    fn unblock(&mut self, account: String, address: String, cx: &mut Context<Self>) {
        let n = self.owner.read(cx);
        let Some(store) = n.store_of(&account) else {
            return;
        };
        let working = n.writes.begin();
        if let Some(lists) = &mut self.blocked {
            for (id, _, senders) in lists.iter_mut() {
                if *id == account {
                    senders.retain(|s| *s != address);
                }
            }
        }
        cx.notify();
        cx.spawn(async move |this, cx| {
            let saved = cx
                .background_spawn(async move {
                    let _working = working;
                    crate::blocking::set(&store, &address, false)
                })
                .await;
            if !matches!(saved, Ok(true)) {
                eprintln!("nimbra: could not save the blocked senders");
                // Show the list as it is kept.
                this.update(cx, |this, cx| {
                    this.blocked = None;
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    /// Privacy & Security › Blocked senders: a card per account with someone blocked, each
    /// address with Unblock; a line saying so when no one is.
    fn blocked_senders(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if self.blocked.is_none() {
            self.read_blocked(cx);
        }
        let how = t!("settings-blocked-how");
        let lists: Vec<(String, String, Vec<String>)> = self
            .blocked
            .iter()
            .flatten()
            .filter(|(_, _, senders)| !senders.is_empty())
            .cloned()
            .collect();
        if lists.is_empty() {
            // Still reading: nothing yet, rather than a flash of "No one".
            if self.blocked.is_none() {
                return Vec::new();
            }
            return vec![group(
                t,
                None,
                vec![note_row(t, &t!("settings-blocked-none"), &how)],
            )];
        }
        // With more than one account, each card says whose list it is.
        let several = self.blocked.as_ref().is_some_and(|all| all.len() > 1);
        let mut out = Vec::new();
        let mut i: usize = 0;
        for (account, email, senders) in lists {
            let rows = senders
                .into_iter()
                .map(|address| {
                    i += 1;
                    let account = account.clone();
                    let unblocking = address.clone();
                    row(
                        t,
                        &address,
                        "",
                        button(
                            t,
                            ButtonKind::Secondary,
                            &t!("settings-blocked-unblock"),
                            None,
                        )
                        .id(("unblock-sender", i))
                        .a11y_button(t!("settings-blocked-unblock"))
                        .aria_description(address.clone())
                        .stop(self.stops.get(("unblock-sender", i), cx), t)
                        .press_soft()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.unblock(account.clone(), unblocking.clone(), cx);
                        })),
                    )
                })
                .collect();
            out.push(group(t, several.then_some(email.as_str()), rows));
        }
        let what = format!("{} {how}", t!("settings-blocked-what"));
        out.push(
            div()
                .id("blocked-what")
                .role(Role::Label)
                .aria_label(what.clone())
                .px(dp(4.))
                .mt(dp(-4.))
                .child(meta(what, t.text3))
                .into_any_element(),
        );
        out
    }

    /// Privacy & Security's row that opens Blocked senders: how many there are, and a
    /// chevron.
    fn blocked_row(&mut self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        if self.blocked.is_none() {
            self.read_blocked(cx);
        }
        let count: Option<usize> = self
            .blocked
            .as_ref()
            .map(|lists| lists.iter().map(|(_, _, senders)| senders.len()).sum());
        let shown = match count {
            None => String::new(),
            Some(0) => t!("settings-blocked-count-none").to_string(),
            Some(n) => n.to_string(),
        };
        let hover = t.hover;
        group(
            t,
            None,
            vec![
                div()
                    .id("blocked-senders")
                    // Opens its page: a button named by its row, the count its value.
                    .role(Role::Button)
                    .spoken(t!("settings-blocked"), t!("settings-blocked-what"))
                    .aria_value(shown.clone())
                    .stop(self.stops.get("blocked-senders", cx), t)
                    .rounded(dp(14.))
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .child(row(
                        t,
                        &setting!(
                            Privacy,
                            "blocked-senders",
                            "settings-blocked",
                            "settings-blocked-what",
                            keywords = ["unblock", "blacklist"]
                        )
                        .label(),
                        &t!("settings-blocked-what"),
                        div()
                            .flex()
                            .items_center()
                            .gap(dp(6.))
                            .text_color(t.text3)
                            .child(shown)
                            .child(icon("next", 14., t.text3)),
                    ))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.blocked_page = true;
                        cx.notify();
                    }))
                    .into_any_element(),
            ],
        )
    }

    /// Asks the system which app opens email links, off the main thread.
    fn read_mail_app(&mut self, cx: &mut Context<Self>) {
        // A Windows toast permission can change even without a default mail app picker.
        crate::notify::refresh_settings();
        if !bundled() {
            return;
        }
        cx.spawn(async move |this, cx| {
            let app = cx
                .background_spawn(async { crate::integration::default_mail_app() })
                .await;
            this.update(cx, |this, cx| {
                if this.mail_app != app {
                    this.mail_app = app;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn make_default_mail_app(&mut self, cx: &mut Context<Self>) {
        if self.making_default {
            return;
        }
        self.making_default = true;
        cx.notify();
        // This copy, by its own path: GPUI's register_url_scheme takes whichever copy macOS
        // finds for the bundle id, which may be an older one.
        let done = crate::integration::make_default_mail_app();
        cx.spawn(async move |this, cx| {
            let result = done.await.unwrap_or_else(|_| Err("failed".into()));
            this.update(cx, |this, cx| {
                this.making_default = false;
                // Empty: the user chose to keep their current app when macOS asked.
                if matches!(&result, Err(message) if !message.is_empty()) {
                    this.owner.update(cx, |n, cx| {
                        n.notice = Some(t!("settings-mail-app-not-made"));
                        cx.notify();
                    });
                }
                this.read_mail_app(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Changes a preference and saves it.
    fn set(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut Nimbra)) {
        self.owner.update(cx, |n, cx| {
            change(n);
            n.save_settings(cx);
            cx.notify();
        });
    }

    /// `set` for the badge's settings: what it counts is asked for (or let go) at once.
    fn set_badge(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut Nimbra)) {
        self.owner.update(cx, |n, cx| {
            change(n);
            n.save_settings(cx);
            n.badge_changed(cx);
            cx.notify();
        });
    }

    fn is_armed(&self, key: &str) -> bool {
        self.armed
            .is_some_and(|(k, at)| k == key && at.elapsed().as_secs() < 4)
    }

    /// Remove: asks first, in a dialog.
    fn ask_remove(&mut self, id: String, email: String, cx: &mut Context<Self>) {
        self.confirm_remove = Some((id, email));
        self.pending_focus = Some(self.dialog_focus.clone());
        cx.notify();
    }

    fn cancel_remove(&mut self, cx: &mut Context<Self>) {
        self.confirm_remove = None;
        self.dialog_closed();
        cx.notify();
    }

    fn confirm_remove(&mut self, cx: &mut Context<Self>) {
        if let Some((id, _)) = self.confirm_remove.take() {
            self.owner.update(cx, |n, cx| n.remove_account(id, cx));
        }
        self.dialog_closed();
        cx.notify();
    }

    /// A dialog closed: the control that opened it has the keyboard again.
    fn dialog_closed(&mut self) {
        if let Some(focus) = self.dialog_return.take() {
            self.pending_focus = Some(focus);
        }
    }

    /// A dialog's Cancel (`0`) or its other button (`1`): in the dialog's Tab order (see
    /// `tab_on`), with the ring.
    fn dialog_button(&self, button: Stateful<Div>, which: usize, t: &Theme) -> Stateful<Div> {
        let focus = &self.dialog_buttons[which];
        button
            .track_focus(focus)
            .relative()
            .child(super::settings_keys::ring(focus, 9., t))
    }

    /// The dialog over the window: what goes and what stays, Cancel and Remove.
    fn remove_dialog(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (_, email) = self.confirm_remove.as_ref()?;
        let danger = div()
            .id("confirm-remove")
            .a11y_button(t!("settings-sign-out"))
            .flex()
            .flex_none()
            .items_center()
            .px(dp(14.))
            .py(dp(6.))
            .rounded(dp(9.))
            .bg(t.rose)
            .text_color(gpui::white())
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .hover(|s| s.opacity(0.9))
            .child(t!("settings-sign-out"))
            .on_click(cx.listener(|this, _, _, cx| this.confirm_remove(cx)));
        Some(
            div()
                .id("remove-dialog-scrim")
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
                .on_action(cx.listener(|this, _: &Dismiss, _, cx| this.cancel_remove(cx)))
                .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                    match event.keystroke.key.as_str() {
                        // Return does the button with the focus: Cancel, or the other.
                        "enter" if this.dialog_buttons[0].is_focused(window) => {
                            this.cancel_remove(cx)
                        }
                        "enter" => this.confirm_remove(cx),
                        _ => {}
                    }
                }))
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.cancel_remove(cx)),
                )
                .child(
                    div()
                        .id("remove-dialog")
                        // A question for a screen reader: what goes, Cancel or Sign out.
                        .role(Role::AlertDialog)
                        .aria_label(t!("settings-sign-out-title", email = email))
                        .aria_description(t!("settings-sign-out-detail"))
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
                                .child(t!("settings-sign-out-title", email = email)),
                        )
                        .child(
                            div()
                                .text_color(t.text2)
                                .child(t!("settings-sign-out-detail")),
                        )
                        .child(
                            crate::ui::dialog_buttons(
                                None,
                                [
                                    button(t, ButtonKind::Secondary, &t!("settings-cancel"), None)
                                        .id("cancel-remove")
                                        .a11y_button(t!("settings-cancel"))
                                        .map(|b| self.dialog_button(b, 0, t))
                                        .press_soft()
                                        .on_click(
                                            cx.listener(|this, _, _, cx| this.cancel_remove(cx)),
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

    fn arm(&mut self, key: &'static str, cx: &mut Context<Self>) -> bool {
        if self.is_armed(key) {
            self.armed = None;
            return true;
        }
        self.armed = Some((key, Instant::now()));
        cx.notify();
        false
    }
}

impl Render for SettingsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Every window draws at the interface zoom.
        crate::ui::apply_zoom(window);
        SPEAKING.set(window.is_a11y_active());
        if self.titled_in != crate::i18n::language() {
            self.titled_in = crate::i18n::language();
            self.refresh_search(cx);
            window.set_window_title(&t!("app-settings-window"));
        }
        let opening = self._activation.is_none();
        if opening {
            self.read_mail_app(cx);
            self._activation = Some(cx.observe_window_activation(window, |this, window, cx| {
                if window.is_window_active() {
                    // Back from System Settings: read the notification permission again.
                    #[cfg(target_os = "macos")]
                    crate::notify::refresh_settings();
                    this.read_mail_app(cx);
                    this.came_forward(cx);
                } else {
                    // Gone to the back while a key was being typed: the app's keys were let
                    // go for it (`start_record`), and the window in front needs them.
                    this.end_record(cx);
                }
            }));
        }
        if let Some(focus) = self.pending_focus.take() {
            window.focus(&focus, cx);
        }
        // The Add account form (it belongs to the app) wants the keyboard.
        let form = self.owner.update(cx, |n, _| n.account_form_in_settings());
        if let Some(Some(focus)) = &form {
            window.focus(focus, cx);
        }
        self.sig_focused = self.sig_editor_focus.is_focused(window);
        self.sync_signature_editor(window, cx);
        if self.tab == Tab::Composing && !self.sig_chips_measured {
            self.sig_chips_measured = true;
            // The screenshot of writing help's chat, open on the signature.
            if std::env::var("NIMBRA_SCREEN").as_deref() == Ok("settings-composing-ai") {
                self.toggle_sig_ai(cx);
            }
            cx.on_next_frame(window, |_, _, cx| cx.notify());
        }
        let dark = self.owner.read(cx).dark;
        let t = Theme::of(dark);
        let tab = self.tab;
        // The pane beside the sections (210), at most 680 wide, inside its padding (40 a
        // side), then inside a card's border (1 a side) and a row's padding (16 a side).
        let width = from_screen(crate::csd::content_size(window).width);
        // Default focus alone shouldn't replace an open page when the window narrows: from
        // the sections or the search field, the page keeps its place unless a query or a
        // window just opened on General asks for the sections.
        let single = width < SECTIONS_W + PAGE_MIN;
        if single
            && !self.single
            && (self.sidebar_focus.is_focused(window)
                || self
                    .sidebar_search
                    .read(cx)
                    .focus_handle(cx)
                    .is_focused(window))
        {
            if (opening && tab == Tab::General) || !self.sidebar_search.read(cx).text().is_empty() {
                self.listing = true;
            } else {
                self.focus_into_page(window, cx);
            }
        }
        self.single = single;
        let listing = single && self.listing;
        let pane = if single { width } else { width - SECTIONS_W }.max(PAGE_FLOOR);
        // Less room at the sides in a narrow window.
        let side = if single { 24. } else { 40. };
        self.room = pane.min(680.) - 2. * side - 2. * 1. - 2. * 16.;
        self.scale = window.scale_factor();
        let content = match tab {
            Tab::General => self.general(&t, cx),
            Tab::Accounts => self.accounts(&t, cx),
            Tab::Appearance => self.appearance(&t, cx),
            Tab::Reading => self.reading(&t, cx),
            Tab::Composing => self.composing(&t, cx),
            Tab::Notifications => self.notifications(&t, cx),
            Tab::Privacy => self.privacy(&t, cx),
            Tab::Assistants => self.assistants(&t, cx),
            Tab::Ai => self.ai(&t, cx),
            Tab::Spaces => self.spaces(&t, cx),
            Tab::Shortcuts => self.shortcuts(&t, window, cx),
            Tab::About => self.about(&t, cx),
            Tab::Diagnostics => self.diagnostics(&t, cx),
        };
        let hover = t.hover;
        // A page under the section: the back link's label and the page's title.
        let subpage = match tab {
            Tab::Privacy if self.blocked_page => Some((tab.label(), t!("settings-blocked"))),
            Tab::Assistants if self.activity_page => {
                Some((tab.label(), t!("settings-assistants-activity-all")))
            }
            Tab::Accounts => self.owner.read(cx).account_settings_title().or_else(|| {
                let id = self.editing_account.as_ref()?;
                let n = self.owner.read(cx);
                let account = n.settings.accounts.iter().find(|a| &a.id == id)?;
                Some((tab.label(), account.shown_name().to_string().into()))
            }),
            _ => None,
        };
        // Both ways back share a focus stop: only one link is ever drawn.
        let to_sections = subpage.is_none();
        let back = subpage
            .as_ref()
            .map(|(label, _)| label.clone())
            .or_else(|| single.then(|| t!("app-settings-window")));
        let dialog = self
            .remove_dialog(&t, cx)
            .or_else(|| self.delete_dialog(&t, cx))
            .or_else(|| self.space_delete_dialog(&t, cx))
            .or_else(|| self.mailbox_dialog(&t, cx))
            .or_else(|| self.space_sheet_view(&t, cx))
            .or_else(|| self.reset_shortcuts_dialog(&t, cx))
            .or_else(|| self.clear_log_dialog(&t, cx))
            .or_else(|| self.import_dialog(&t, cx));
        let sidebar_focus = self.sidebar_focus.clone();
        let back_stop = self.stops.get("settings-back", cx);
        let root = div()
            // Its last pixels at a fractional scale (`ui::backdrop`).
            .children(crate::ui::backdrop(t.surface))
            .key_context("Settings")
            // A click puts the focus ring away until a key moves the focus again.
            .capture_any_mouse_down(cx.listener(|_, _, _, cx| {
                if crate::ui::set_keyboard_focus(false) {
                    cx.notify();
                }
            }))
            .on_action(
                cx.listener(|this, _: &FocusNext, window, cx| this.tab_on(false, window, cx)),
            )
            .on_action(cx.listener(|this, _: &FocusPrev, window, cx| this.tab_on(true, window, cx)))
            .on_action(
                cx.listener(|this, _: &FocusSearch, window, cx| this.focus_search(window, cx)),
            )
            // Before the focused control sees it: a held Return that chose a result.
            .capture_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, _| {
                this.held_on_jump(event, window)
            }))
            .on_action(cx.listener(|this, _: &PageNext, window, cx| this.step_page(1, window, cx)))
            .on_action(cx.listener(|this, _: &PagePrev, window, cx| this.step_page(-1, window, cx)))
            .on_action(cx.listener(|this, page: &ShowPage, window, cx| {
                if let Some(&tab) = Tab::ALL.get(page.0) {
                    this.go_to_page(tab, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &IntoPage, window, cx| {
                crate::ui::set_keyboard_focus(true);
                if this.single {
                    this.focus_into_page(window, cx);
                    return;
                }
                this.stops.reveal();
                window.focus_next(cx);
                cx.notify();
            }))
            // A key typed for a shortcut (Shortcuts): the app's keys are let go meanwhile,
            // so every key arrives here, Escape included.
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
                if this.record.is_some() {
                    cx.stop_propagation();
                    this.record_key(&event.keystroke, cx);
                }
            }))
            // Where the keys go while one is typed for a shortcut: a screen reader hears it
            // waits for a key.
            .child(
                div()
                    .id("shortcut-recorder")
                    .when(self.record.is_some(), |d| {
                        d.role(Role::Group)
                            .aria_label(t!("settings-shortcuts-type"))
                    })
                    .absolute()
                    .track_focus(&self.record_focus),
            )
            // Escape goes back from a page, as its back link does, and closes the window
            // from a section, as ⌘W does.
            .on_action(cx.listener(|this, _: &Dismiss, window, cx| {
                // From the search field, or with a query still behind the page (after a
                // resize, say): the query goes and the sections have the keyboard again.
                let in_field = this
                    .sidebar_search
                    .read(cx)
                    .focus_handle(cx)
                    .is_focused(window);
                if (this.clear_search(cx) || in_field) && (!this.single || this.listing) {
                    this.focus_sections(cx);
                    return;
                }
                if !this.page_back(cx) && !this.back_to_sections(cx) {
                    // After this key press is handled: the window is busy dispatching it.
                    window.defer(cx, |window, _| window.remove_window());
                }
            }))
            .relative()
            .flex()
            .size_full()
            .bg(t.surface)
            .font_family(crate::theme::SANS)
            .text_size(dp(13.))
            .line_height(dp(18.))
            .text_color(t.text)
            // The sections: each at its height, the list scrolling where the window is too
            // short for all of them (a large interface size).
            .child(
                div()
                    .flex()
                    .flex_col()
                    .map(|d| {
                        if listing {
                            d.flex_1()
                        } else {
                            d.flex_none().w(dp(SECTIONS_W))
                        }
                    })
                    .when(single && !listing, |d| d.hidden())
                    .h_full()
                    .pt(dp(SIDEBAR_TOP))
                    .bg(t.sidebar)
                    .border_r_1()
                    .border_color(t.border)
                    .child(self.search_field(&t.in_sidebar(), window, cx))
                    .child(if self.sidebar_search.read(cx).text().trim().is_empty() {
                        div()
                            .id("settings-sections")
                            // The sections, as tabs for a screen reader.
                            .role(Role::TabList)
                            .aria_label(t!("settings-sections-a11y"))
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_h(dp(0.))
                            .overflow_y_scroll()
                            .px(dp(12.))
                            // Room above General for its focus ring (2 outside the row),
                            // which the scrolling list would otherwise cut off.
                            .pt(dp(5.))
                            .pb(dp(12.))
                            .gap(dp(2.))
                            .children(Tab::DRAWN.iter().enumerate().map(|(i, item)| {
                                let t = t.in_sidebar();
                                let item = *item;
                                let on = item == tab;
                                div()
                                    .id(("settings-tab", i))
                                    .role(Role::Tab)
                                    .aria_label(item.label())
                                    .aria_selected(on)
                                    .aria_position_in_set(i + 1)
                                    .aria_size_of_set(Tab::DRAWN.len())
                                    .flex()
                                    .flex_none()
                                    .items_center()
                                    .gap(dp(10.))
                                    .px(dp(10.))
                                    .h(dp(32.))
                                    .rounded(dp(8.))
                                    .cursor_pointer()
                                    .when(on, |d| d.bg(t.selected).font_weight(FontWeight::MEDIUM))
                                    // The section shown holds the sections' focus: ↑ and ↓ move it.
                                    .when(on, |d| {
                                        d.key_context("SettingsSidebar")
                                            .track_focus(&sidebar_focus)
                                            .relative()
                                            .child(super::settings_keys::ring(
                                                &sidebar_focus,
                                                8.,
                                                &t,
                                            ))
                                    })
                                    .when(!on, |d| d.hover(move |s| s.bg(hover)))
                                    .press(&t)
                                    .child(icon(
                                        item.icon(),
                                        16.,
                                        if on { t.violet } else { t.text2 },
                                    ))
                                    // A long name (some languages' Privacy & Security) ends in … within
                                    // the row instead of running past it.
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w(dp(0.))
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .text_ellipsis()
                                            .text_color(if on { t.text } else { t.text2 })
                                            .child(item.label()),
                                    )
                                    // The sections keep the focus, so ↑ ↓, Tab and the page keys go on from
                                    // here after a click too.
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.show(item, None, cx);
                                        if this.single {
                                            this.focus_into_page(window, cx);
                                        } else {
                                            this.pending_focus = Some(this.sidebar_focus.clone());
                                        }
                                    }))
                            }))
                    } else {
                        self.search_results(&t.in_sidebar(), cx)
                    }),
            )
            // The section itself.
            .child(
                div()
                    .id("settings-content")
                    // The section's page: the tab panel of the section picked.
                    .role(Role::TabPanel)
                    .aria_label(tab.label())
                    .when(listing, |d| d.hidden())
                    .flex_1()
                    .min_w(dp(0.))
                    .h_full()
                    .overflow_y_scroll()
                    .when(single, |d| d.overflow_x_scroll())
                    .track_scroll(&self.stops.scroll)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(dp(18.))
                            // A definite width, so wrapped text is measured at its real width.
                            .w_full()
                            .min_w(dp(PAGE_FLOOR))
                            .px(dp(side))
                            .map(|d| match tab {
                                // In the middle of the pane, whatever the window's size
                                // (and scrolling when it is too short).
                                // (A percentage height does not resolve inside a scroll.)
                                // It wraps, so it fits any width: no floor to
                                // scroll sideways past.
                                // Its way back stays at the top, where every other page
                                // has it, and the page keeps the middle: as much room
                                // under it as above, so it is centred all the same.
                                Tab::About => d
                                    .min_w(dp(0.))
                                    .min_h(crate::csd::content_size(window).height)
                                    .justify_center()
                                    .relative()
                                    .py(dp(if back.is_some() { PANE_TOP + 40. } else { 40. })),
                                // A definite width rather than a maximum: text wrapped
                                // inside is measured at the width it is drawn at (under
                                // `max_w` GPUI measured it wider, a line short, and a card
                                // with two lines ran into the gap under it).
                                // In the middle of a wider pane (its padding kept), so a
                                // large window has the page in its middle, not at its left.
                                _ => d
                                    .w(dp(pane.min(680.)))
                                    .mx_auto()
                                    .pt(dp(PANE_TOP))
                                    .pb(dp(40.)),
                            })
                            .when_some(back, |d, back| {
                                let link = div()
                                    .id("settings-back")
                                    .a11y_button(back.clone())
                                    .flex()
                                    .items_center()
                                    .gap(dp(4.))
                                    .cursor_pointer()
                                    .text_color(t.text2)
                                    .hover(|s| s.text_color(t.text))
                                    .child(icon("back", 14., t.text2))
                                    .child(back)
                                    .stop_text(back_stop, &t)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if to_sections {
                                            this.back_to_sections(cx);
                                        } else {
                                            this.page_back(cx);
                                        }
                                    }));
                                // About is centred: its way back sits out of it, at the top,
                                // where every other page has it.
                                let place = div();
                                let place = if tab == Tab::About {
                                    place.absolute().top(dp(PANE_TOP)).left(dp(side - 4.))
                                } else {
                                    place.mb(dp(-10.)).ml(dp(-4.))
                                };
                                d.child(place.flex().child(link))
                            })
                            .when(tab != Tab::About, |d| {
                                let title = subpage.map_or(tab.label(), |(_, title)| title);
                                // The page's title, its first heading.
                                d.child(
                                    title_text(&title, 22., t.text)
                                        .id("settings-title")
                                        .role(Role::Heading)
                                        .aria_level(1)
                                        .aria_label(title),
                                )
                            })
                            .children(content),
                    ),
            )
            // Its scroll bar, over the page's right edge.
            .when(!listing, |d| {
                d.child(crate::scrollbars::bar(&t, &self.stops.scroll))
            })
            .children(dialog)
            // On Linux a right-click in the signature's editor opens the app's menu, drawn
            // in this window over everything else (`open_email_menu`).
            .children(
                self.owner
                    .update(cx, |n, cx| n.inline_menu_view(window.window_handle(), cx)),
            )
            // A dragged card lands or flies back over everything once let go (`glide.rs`).
            .child(crate::glide::layer(window))
            // Its own frame where the desktop draws none (`csd`).
            .children(crate::csd::frame(window, &t, true, |window, cx| {
                window.dispatch_action(Box::new(HideWindow), cx)
            }));
        crate::csd::window(window, &t, root)
    }
}

// ---------------------------------------------------------------- building blocks

#[cfg(test)]
thread_local! {
    /// Every title the plain row and group helpers drew, for the test that each one shown
    /// is in search (`settings_metadata::all`).
    static DRAWN_TITLES: std::cell::RefCell<std::collections::BTreeSet<String>> =
        Default::default();
}

/// A row's or a group's title, as drawn (tests only).
fn drew_title(_title: &str) {
    #[cfg(test)]
    DRAWN_TITLES.with(|titles| titles.borrow_mut().insert(_title.to_string()));
}

/// The titles drawn since the last call.
#[cfg(test)]
fn take_drawn_titles() -> std::collections::BTreeSet<String> {
    DRAWN_TITLES.with(|titles| std::mem::take(&mut *titles.borrow_mut()))
}

/// A group of rows on a card.
fn group(t: &Theme, title: Option<&str>, rows: Vec<AnyElement>) -> AnyElement {
    let count = rows.len();
    let rows = rows
        .into_iter()
        .enumerate()
        .map(|(i, row)| {
            div()
                .when(i + 1 < count, |d| d.border_b_1().border_color(t.border))
                .child(row)
                .into_any_element()
        })
        .collect();
    group_divided(t, title, rows)
}

/// A group whose rows draw their own lines between them (`divided`): rows that slide while
/// another is dragged past them (`glide::slot`) take their line with them, instead of
/// sliding under one that stays.
fn group_divided(t: &Theme, title: Option<&str>, rows: Vec<AnyElement>) -> AnyElement {
    title.inspect(|title| drew_title(title));
    div()
        .flex()
        .flex_col()
        .gap(dp(8.))
        .children(title.map(|title| {
            group_heading(
                title,
                div()
                    .pl(dp(4.))
                    .child(overline(crate::i18n::upper(title), t.text3)),
            )
        }))
        .child(
            div()
                .flex()
                .flex_col()
                .rounded(dp(14.))
                .bg(t.raised)
                .border_1()
                .border_color(t.border)
                .children(rows),
        )
        .into_any_element()
}

/// A row of a `group_divided`, with the line above it when `lined` (none above the first:
/// `glide::lined` for a row that can be dragged).
fn divided(t: &Theme, lined: bool, row: impl IntoElement) -> gpui::Div {
    div()
        .w_full()
        .when(lined, |d| d.border_t_1().border_color(t.border))
        .child(row)
}

/// A row: label and explanation on the left, the control on the right.
fn row(t: &Theme, label: &str, detail: &str, control: impl IntoElement) -> AnyElement {
    drew_title(label);
    row_with(
        t,
        div()
            .font_weight(FontWeight::MEDIUM)
            .child(label.to_string())
            .into_any_element(),
        detail,
        control,
    )
}

/// A row with no control (an empty list, an answer): its words read as text.
fn note_row(t: &Theme, label: &str, detail: &str) -> AnyElement {
    drew_title(label);
    let words = div()
        .font_weight(FontWeight::MEDIUM)
        .child(label.to_string());
    // Its id is a screen reader's only: made while one listens.
    let words = if speaking() {
        words
            .id(SharedString::from(format!("note-{label}")))
            .role(Role::Label)
            .spoken(label.to_string(), detail.to_string())
            .into_any_element()
    } else {
        words.into_any_element()
    };
    row_with(t, words, detail, div())
}

/// A storage row: label and explanation with the size on the right, then a bar of the drive
/// cut into `parts` (a color and its share, from 0 to 1) and a key naming each.
fn storage_row(
    t: &Theme,
    label: &str,
    detail: &str,
    size: &str,
    parts: Vec<(Hsla, f32, String)>,
) -> AnyElement {
    drew_title(label);
    // Rounded at its two ends only, as one bar cut in parts (the parts meet square).
    let shown: Vec<_> = parts
        .iter()
        .filter(|(_, share, _)| *share > 0.)
        .map(|(color, share, _)| (*color, *share))
        .collect();
    let last = shown.len().saturating_sub(1);
    let bar =
        div()
            .flex()
            .w_full()
            .h(dp(8.))
            .gap(dp(2.))
            .children(shown.into_iter().enumerate().map(|(at, (color, share))| {
                div()
                    .h_full()
                    .flex_basis(gpui::relative(share))
                    .flex_shrink(1.)
                    .bg(color)
                    // An end is at least as wide as its curve, or the curve comes out
                    // smaller (a thin part of mail).
                    .when(at == 0 || at == last, |d| d.min_w(dp(8.)))
                    .when(at == 0, |d| d.rounded_l(dp(4.)))
                    .when(at == last, |d| d.rounded_r(dp(4.)))
            }));
    let key = div()
        .flex()
        .flex_wrap()
        .gap_x(dp(14.))
        .gap_y(dp(6.))
        .children(parts.iter().map(|(color, _, name)| {
            div()
                .flex()
                .items_center()
                .gap(dp(6.))
                .child(div().size(dp(8.)).rounded_full().bg(*color))
                .child(meta(name.clone(), t.text3))
        }));
    // For a screen reader, the row in words: its title, then the size, what it means, and
    // each part of the bar (made while one listens).
    let said = speaking().then(|| {
        std::iter::once(size)
            .chain((!detail.is_empty()).then_some(detail))
            .chain(parts.iter().map(|(_, _, name)| name.as_str()))
            .collect::<Vec<_>>()
            .join("\n")
    });
    let row = div()
        .flex()
        .flex_col()
        .gap(dp(12.))
        .px(dp(16.))
        .py(dp(12.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(dp(16.))
                .child(
                    div()
                        .flex_1()
                        .min_w(dp(0.))
                        .flex()
                        .flex_col()
                        .gap(dp(2.))
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .child(label.to_string()),
                        )
                        .when(!detail.is_empty(), |d| {
                            d.child(meta(detail.to_string(), t.text3))
                        }),
                )
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child(size.to_string()),
                ),
        )
        .child(bar)
        .child(key);
    match said {
        Some(said) => row
            .id(SharedString::from(format!("storage-{label}")))
            .role(Role::Label)
            .aria_label(label.to_string())
            .aria_description(said)
            .into_any_element(),
        None => row.into_any_element(),
    }
}

/// The storage bar's parts: `this` mail (every account's on Privacy, one account's on its
/// page, with `others` the rest), other apps, and free space, each with its key's words.
fn storage_parts(
    t: &Theme,
    this: (u64, String),
    others: Option<(u64, String)>,
    drive: crate::storage::Drive,
) -> Vec<(Hsla, f32, String)> {
    let shares = crate::storage::Shares::of(this.0, others.as_ref().map_or(0, |o| o.0), drive);
    let mail = this.0 + others.as_ref().map_or(0, |o| o.0);
    let other_apps = drive.total.saturating_sub(drive.free).saturating_sub(mail);
    let mut parts = vec![(t.violet, shares.this, this.1)];
    if let Some((_, name)) = others {
        parts.push((t.violet.opacity(0.35), shares.others, name));
    }
    parts.push((
        t.faint,
        shares.other_apps,
        t!(
            "settings-storage-other-apps",
            size = crate::storage::size(other_apps)
        )
        .to_string(),
    ));
    parts.push((
        t.border_strong,
        shares.free,
        t!(
            "settings-storage-free",
            free = crate::storage::size(drive.free),
            total = crate::storage::size(drive.total)
        )
        .to_string(),
    ));
    parts
}

/// "31,904 messages".
fn messages(n: u64) -> String {
    t!("settings-messages", n = n, count = crate::i18n::number(n)).to_string()
}

/// A row whose control is too wide to sit beside its label: the label and explanation on a
/// line each, the control under them at its own width, all at the row's left padding.
fn stacked_row(t: &Theme, label: &str, detail: &str, control: impl IntoElement) -> AnyElement {
    drew_title(label);
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(dp(10.))
        .min_h(dp(48.))
        .px(dp(16.))
        .py(dp(12.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(dp(2.))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child(label.to_string()),
                )
                .when(!detail.is_empty(), |d| {
                    d.child(meta(detail.to_string(), t.text3))
                }),
        )
        .child(control)
        .into_any_element()
}

/// How far mail is kept (`fill_hint`), with a bar while messages download (the marks it
/// glides between), and under it why it waits.
fn kept_status(t: &Theme, kept: super::kept::KeptHint) -> Div {
    let super::kept::KeptHint {
        hint,
        bar,
        paused,
        done,
    } = kept;
    div()
        .flex()
        .flex_col()
        .gap(dp(6.))
        .w_full()
        .when(!hint.is_empty(), |d| {
            // The sidebar's icon for it: turning while it downloads, paused, done.
            d.child(
                div()
                    // How far the mail is, said as it changes.
                    .id("kept-hint")
                    .role(Role::Status)
                    .aria_live(gpui::Live::Polite)
                    .aria_label(hint.clone())
                    .flex()
                    .items_center()
                    .gap(dp(6.))
                    .child(super::sidebar::download_icon(
                        t,
                        done,
                        paused.is_some(),
                        13.,
                    ))
                    .child(meta(hint, t.text3)),
            )
        })
        .when_some(bar, |d, bar| {
            d.child(
                div()
                    .w_full()
                    .max_w(dp(320.))
                    .child(crate::ui::progress_bar(t, "kept-bar", bar, 4.)),
            )
        })
        .when_some(paused, |d, paused| {
            d.child(
                meta(paused.clone(), t.text3)
                    .id("kept-paused")
                    .role(Role::Label)
                    .aria_label(paused),
            )
        })
}

/// A row whose label is more than its words (a button beside them, say).
fn row_with(t: &Theme, label: AnyElement, detail: &str, control: impl IntoElement) -> AnyElement {
    div()
        .flex()
        // When the text would get narrower than it reads well beside the control (a narrow
        // window, a wide Select or field), the control goes under it and the text takes the
        // whole width. Switches and small Selects stay beside it.
        .flex_wrap()
        .items_center()
        .gap_x(dp(16.))
        .gap_y(dp(10.))
        // One height for every row of a card, whatever its control.
        .min_h(dp(48.))
        .px(dp(16.))
        .py(dp(10.))
        .child(
            div()
                .flex_grow(1.)
                .flex_basis(dp(ROW_TEXT_MIN))
                .min_w(dp(0.))
                .flex()
                .flex_col()
                .gap(dp(2.))
                .child(label)
                .when(!detail.is_empty(), |d| {
                    d.child(meta(detail.to_string(), t.text3))
                }),
        )
        .child(control)
        .into_any_element()
}

/// The narrowest a row's text gets beside its control before the control goes under it.
const ROW_TEXT_MIN: f32 = 240.;

/// An on/off switch whose knob slides across, and whose colour fades, as it flips. `id`
/// names it for its whole life.
///
/// The slide starts when the switch is clicked (or pressed from the keyboard, which GPUI
/// turns into a click), not when it is drawn the other way: a switch whose setting changed
/// while it wasn't shown, or one first drawn on opening Settings or a page, never slides.
/// Nothing is kept once a slide is over, and the window redraws only while one moves.
pub(super) fn switch(t: &Theme, id: impl Into<gpui::ElementId>, on: bool) -> Stateful<Div> {
    let id = id.into();
    let (at, sliding) = knob(&id, on, Instant::now());
    let clicked = id.clone();
    // A switch for a screen reader, on or off, named by its setting when it is one (a
    // caller names the others, or overrides the words, with `spoken`).
    let track = switch_at(t, at)
        .id(id.clone())
        .role(Role::Switch)
        .aria_toggled(on.into())
        .spoken_as(&id)
        // Added before the caller's own click handler, which flips the setting.
        .on_click(move |_, _, _| {
            if !crate::system::reduces_motion() {
                flipped(clicked.clone(), on, Instant::now());
            }
        });
    if !sliding {
        return track;
    }
    track.child(
        gpui::canvas(
            |_, _, _| (),
            |_, _, window, _| window.request_animation_frame(),
        )
        .absolute()
        .size_0(),
    )
}

/// An on/off switch as it rests, for a row's card while it is dragged, or one that can't
/// be flipped.
pub(super) fn still_switch(t: &Theme, on: bool) -> Div {
    switch_at(t, f32::from(u8::from(on)))
}

/// An on/off switch `at` of the way from off (0) to on (1).
fn switch_at(t: &Theme, at: f32) -> Div {
    div()
        .flex()
        .flex_none()
        .w(dp(36.))
        .h(dp(21.))
        // A border either way, so the knob keeps the same inset on and off; centred by the
        // layout, not by the insets adding up, which round unevenly at fractional scales.
        .items_center()
        .p(dp(1.))
        .border_1()
        .rounded_full()
        .cursor_pointer()
        // Its opacity too: the off track is a faint wash, the on one solid violet.
        .bg(Hsla {
            a: t.hover.a + (t.violet.a - t.hover.a) * at,
            ..crate::theme::mixed(t.hover, t.violet, at)
        })
        // Off, its edge shows it is there, fading as it turns on: the secondary button's
        // (`switch_edge`).
        .border_color(switch_edge(t).opacity(1. - at))
        .child(
            div()
                // The track's inside (32) less the knob.
                .ml(dp(15. * at))
                .size(dp(17.))
                .rounded_full()
                .bg(gpui::white())
                // In light, the white knob on a near-white track: outlined too while off.
                .when(!t.dark, |d| {
                    d.border_1().border_color(switch_edge(t).opacity(1. - at))
                })
                // All round, not dropped below it, so it doesn't look set high.
                .shadow(vec![shadow(c(0x000000, 0.25), 0., 2., 0.)]),
        )
}

/// The edge of a switch that is off: a secondary button's (`border_strong`), so it sits as
/// softly beside them, and `control_edge` when contrast is increased.
fn switch_edge(t: &Theme) -> Hsla {
    if t.heightened {
        t.control_edge
    } else {
        t.border_strong
    }
}

/// A switch's knob on its way from `from` (0 off, 1 on) to `to`, since it was clicked.
struct Slide {
    from: f32,
    to: bool,
    since: Instant,
}

impl Slide {
    fn progress(&self, now: Instant) -> f32 {
        (now.saturating_duration_since(self.since).as_secs_f32() / SLIDE_TIME.as_secs_f32()).min(1.)
    }

    fn done(&self, now: Instant) -> bool {
        self.progress(now) >= 1.
    }

    /// Where the knob is at `now`.
    fn at(&self, now: Instant) -> f32 {
        let to = f32::from(u8::from(self.to));
        self.from + (to - self.from) * gpui::ease_in_out(self.progress(now))
    }
}

/// A switch drawn `on` at `now`: where its knob is, 0 (off) to 1 (on), and whether it is
/// still sliding. Slides that are over are dropped, so only those of the last
/// `SLIDE_TIME` are ever kept.
fn knob(id: &gpui::ElementId, on: bool, now: Instant) -> (f32, bool) {
    let rest = f32::from(u8::from(on));
    SLIDES.with_borrow_mut(|slides| {
        slides.retain(|_, slide| !slide.done(now));
        match slides.get(id) {
            // Clicked, and the setting has flipped: on its way there.
            Some(slide) if slide.to == on => (slide.at(now), true),
            // None, or the click hasn't flipped it (yet, or at all): where it is.
            _ => (rest, false),
        }
    })
}

/// The switch `id`, drawn `on`, was clicked at `now`: its knob heads the other way from
/// where it is, mid-slide included.
fn flipped(id: gpui::ElementId, on: bool, now: Instant) {
    SLIDES.with_borrow_mut(|slides| {
        slides.retain(|_, slide| !slide.done(now));
        let from = match slides.get(&id) {
            Some(slide) if slide.to == on => slide.at(now),
            _ => f32::from(u8::from(on)),
        };
        slides.insert(
            id,
            Slide {
                from,
                to: !on,
                since: now,
            },
        );
    });
}

thread_local! {
    /// The switches sliding now, by id.
    static SLIDES: std::cell::RefCell<HashMap<gpui::ElementId, Slide>> = Default::default();
}

const SLIDE_TIME: std::time::Duration = std::time::Duration::from_millis(180);

// ---------------------------------------------------------------- screen readers

thread_local! {
    /// A screen reader is connected to the Settings window as it draws
    /// (`Window::is_a11y_active`): the words only it needs are looked up then, not otherwise.
    static SPEAKING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether the Settings window being drawn has a screen reader listening.
fn speaking() -> bool {
    SPEAKING.get()
}

/// The setting (`setting!`) whose control has this id, for its title and explanation.
fn setting_by_id(id: &str) -> Option<&'static SettingMeta> {
    static BY_ID: std::sync::LazyLock<HashMap<&'static str, &'static SettingMeta>> =
        std::sync::LazyLock::new(|| settings_metadata::all().map(|s| (s.id, s)).collect());
    BY_ID.get(id).copied()
}

/// What a screen reader is told about a Settings control: the row's title as its name and
/// the row's explanation as its description.
trait Spoken: StatefulInteractiveElement + Sized {
    /// Named `label`, described by `detail` (none when empty).
    fn spoken(self, label: impl Into<SharedString>, detail: impl Into<SharedString>) -> Self {
        let label = label.into();
        let named = if label.is_empty() {
            self
        } else {
            self.aria_label(label)
        };
        named.described(detail)
    }

    /// Described by `detail`, unless it is empty (an empty description is still said).
    fn described(self, detail: impl Into<SharedString>) -> Self {
        let detail = detail.into();
        if detail.is_empty() {
            self
        } else {
            self.aria_description(detail)
        }
    }

    /// Described by the row it sits in, its title and explanation (a button whose own
    /// words say what it does, as "Check again").
    fn in_row(self, title: &str, detail: &str) -> Self {
        if !speaking() {
            self
        } else if detail.is_empty() {
            self.aria_description(title.to_string())
        } else {
            self.aria_description(format!("{title}\n{detail}"))
        }
    }

    /// `then` applied while a screen reader listens: words only it needs (formatted,
    /// joined) are made then, not on every frame.
    fn when_speaking(self, then: impl FnOnce(Self) -> Self) -> Self {
        if speaking() { then(self) } else { self }
    }

    /// Named as the setting whose control id is `id` (`setting!`) is titled, while a
    /// screen reader listens. A control of no setting is left as it is.
    fn spoken_as(self, id: &gpui::ElementId) -> Self {
        let gpui::ElementId::Name(id) = id else {
            return self;
        };
        match speaking().then(|| setting_by_id(id)).flatten() {
            Some(setting) => self.spoken(setting.label(), setting.detail()),
            None => self,
        }
    }
}

impl<E: StatefulInteractiveElement> Spoken for E {}

/// A button for a screen reader, named as its setting (`setting!`) with the control id
/// `id` is titled.
fn setting_button(button: Stateful<Div>, id: &'static str) -> Stateful<Div> {
    button
        .role(Role::Button)
        .spoken_as(&gpui::ElementId::Name(id.into()))
}

/// A choice's name and description for a screen reader: the row's title it sits `beside`
/// (or its setting's, for one with the row's width), and its setting's explanation.
fn choice_words(id: &str, beside: &str) -> (SharedString, SharedString) {
    if !speaking() {
        return Default::default();
    }
    let setting = speaking().then(|| setting_by_id(id)).flatten();
    let name = if beside.is_empty() {
        setting.map(|s| s.label()).unwrap_or_default()
    } else {
        beside.to_string().into()
    };
    (name, setting.map(|s| s.detail()).unwrap_or_default())
}

/// A group's title, as a heading (level 2) a screen reader can jump between. Its id is
/// a screen reader's only: made while one listens.
fn group_heading(title: &str, element: Div) -> AnyElement {
    if !speaking() {
        return element.into_any_element();
    }
    element
        .id(gpui::ElementId::NamedChild(
            std::sync::Arc::new("settings-heading".into()),
            SharedString::from(title.to_string()),
        ))
        .role(Role::Heading)
        .aria_level(2)
        .aria_label(title.to_string())
        .into_any_element()
}

/// Words on a page with no control beside them (an explanation, an empty list), read by
/// a screen reader as text. `id` is unique among its siblings.
fn spoken_text(
    id: impl Into<gpui::ElementId>,
    words: impl Into<SharedString>,
    element: Div,
) -> Stateful<Div> {
    element.id(id).role(Role::Label).aria_label(words)
}

impl SettingsWindow {
    /// Dynamic lists (addresses, mailboxes, etc.) have a stable search target
    /// on their heading. Individual names stay out of the search catalog.
    fn setting_group(
        &self,
        t: &Theme,
        setting: &'static SettingMeta,
        card: AnyElement,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        debug_assert!(self.tab == setting.tab);
        div()
            .flex()
            .flex_col()
            .gap(dp(8.))
            .child(
                div()
                    .id(setting.id)
                    .role(Role::Heading)
                    .aria_level(2)
                    .aria_label(setting.label())
                    .stop(self.stops.get(setting.id, cx).tab_stop(false), t)
                    .pl(dp(4.))
                    .child(overline(crate::i18n::upper(&setting.label()), t.text3)),
            )
            .child(card)
            .into_any_element()
    }

    /// A registered row owns its label even when the control is custom or disabled.
    fn setting_row<E: IntoElement>(
        &self,
        t: &Theme,
        setting: &'static SettingMeta,
        control: impl FnOnce(&'static str) -> E,
    ) -> AnyElement {
        self.setting_row_with(t, setting, control, |label| label)
    }

    /// Some labels have an extra control beside them, like the sound preview.
    fn setting_row_with<E: IntoElement>(
        &self,
        t: &Theme,
        setting: &'static SettingMeta,
        control: impl FnOnce(&'static str) -> E,
        decorate: impl FnOnce(Div) -> Div,
    ) -> AnyElement {
        debug_assert!(self.tab == setting.tab, "wrong section for {}", setting.id);
        #[cfg(test)]
        assert!(
            settings_metadata::all().any(|s| std::ptr::eq(s, setting)),
            "use setting! to declare {} at its row",
            setting.id
        );
        let label = div().font_weight(FontWeight::MEDIUM).child(setting.label());
        row_with(
            t,
            decorate(label)
                .debug_selector(|| setting.id.into())
                .into_any_element(),
            &setting.detail(),
            control(setting.id),
        )
    }

    /// A switch row that flips a preference.
    fn toggle(
        &self,
        t: &Theme,
        setting: &'static SettingMeta,
        on: bool,
        cx: &mut Context<Self>,
        flip: impl Fn(&mut Nimbra) + 'static,
    ) -> AnyElement {
        self.setting_row(t, setting, |id| self.toggle_control(t, id, on, cx, flip))
    }

    fn toggle_control(
        &self,
        t: &Theme,
        id: &'static str,
        on: bool,
        cx: &mut Context<Self>,
        flip: impl Fn(&mut Nimbra) + 'static,
    ) -> Stateful<Div> {
        switch(t, id, on)
            .stop(self.stops.get(id, cx).tab_stop(true).round(10.5), t)
            .on_click(cx.listener(move |this, _, _, cx| this.set(cx, |n| flip(n))))
    }

    /// Search can reveal an inert switch, but Tab skips it.
    fn disabled_toggle(
        &self,
        t: &Theme,
        id: &'static str,
        on: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        switch(t, id, on)
            .stop(self.stops.get(id, cx).tab_stop(false).round(10.5), t)
            .aria_disabled(true)
            .opacity(0.45)
            .cursor_default()
    }

    /// A switch row that flips part of the list's look (`ListLook`), saved with it.
    fn look_toggle(
        &self,
        t: &Theme,
        setting: &'static SettingMeta,
        on: bool,
        cx: &mut Context<Self>,
        flip: fn(&mut ListLook),
    ) -> AnyElement {
        self.setting_row(t, setting, |id| {
            switch(t, id, on)
                .stop(self.stops.get(id, cx).round(10.5), t)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.owner.update(cx, |n, cx| {
                        let mut next = n.look;
                        flip(&mut next);
                        n.set_look(next, cx);
                    });
                }))
        })
    }

    /// A segmented choice of a preference; `pick` receives the index chosen and the
    /// preference is saved.
    #[allow(clippy::too_many_arguments)]
    fn choice(
        &self,
        t: &Theme,
        id: &'static str,
        beside: &str,
        options: &[&str],
        selected: usize,
        cx: &mut Context<Self>,
        pick: impl Fn(&mut Nimbra, usize) + Clone + 'static,
    ) -> AnyElement {
        self.choice_with(t, id, beside, options, selected, cx, move |this, i, cx| {
            let pick = pick.clone();
            this.set(cx, move |n| pick(n, i))
        })
    }

    /// A segmented choice; `pick` receives the index chosen. Like the inbox's All/Unread
    /// switch, the highlight slides from the old option to the new one. `beside` is the
    /// label it sits next to in its row ("" when it has the row's width): when it does not
    /// fit there at the window's width, it is a field showing the option picked, with a
    /// list of them all.
    #[allow(clippy::too_many_arguments)]
    fn choice_with(
        &self,
        t: &Theme,
        id: &'static str,
        beside: &str,
        options: &[&str],
        selected: usize,
        cx: &mut Context<Self>,
        pick: impl Fn(&mut Self, usize, &mut Context<Self>) + Clone + 'static,
    ) -> AnyElement {
        self.choice_named(t, id, beside, "", false, options, selected, cx, pick)
    }

    /// `choice_with`, named `name` for a screen reader when its row's title is not beside
    /// it ("" for the title beside it, or its setting's), and `disabled` for one shown
    /// greyed that picks nothing.
    #[allow(clippy::too_many_arguments)]
    fn choice_named(
        &self,
        t: &Theme,
        id: &'static str,
        beside: &str,
        name: &str,
        disabled: bool,
        options: &[&str],
        selected: usize,
        cx: &mut Context<Self>,
        pick: impl Fn(&mut Self, usize, &mut Context<Self>) + Clone + 'static,
    ) -> AnyElement {
        const SIZE: f32 = 12.5;
        const H: f32 = 22.;
        const GAP: f32 = 2.;
        // Each option is as wide as its label (measured) plus padding, so the highlight
        // can move between known places.
        let widths: Vec<f32> = options
            .iter()
            .map(|label| (label_width(cx, label, SIZE) + 22.).ceil())
            .collect();
        let spot = |i: usize| -> (f32, f32) {
            let x: f32 = widths[..i].iter().map(|w| w + GAP).sum();
            (x, widths[i])
        };
        // Its own width (the options, their gaps, its padding and border), and the label's
        // with the row's gap when it sits beside one.
        let natural: f32 = widths.iter().sum::<f32>()
            + GAP * (options.len().saturating_sub(1)) as f32
            + 2. * 2.
            + 2. * 1.;
        let label = if beside.is_empty() {
            0.
        } else {
            16. + label_width(cx, beside, 13.).ceil()
        };
        let named = if name.is_empty() { beside } else { name };
        if natural + label > self.room {
            return self.choice_tree(t, id, named, disabled, options, None, selected, cx, pick);
        }
        let (name, detail) = choice_words(id, named);
        let pill = div()
            .absolute()
            .top(dp(2.))
            .h(dp(H))
            .rounded(dp(6.))
            .bg(t.raised)
            .border_1()
            .border_color(t.border_strong)
            .shadow(vec![shadow(
                c(0x000000, if t.dark { 0.25 } else { 0.08 }),
                1.,
                3.,
                0.,
            )]);
        // Slides from the option picked before, right after a switch.
        let last = options.len() - 1;
        let (from, switched, n) = self
            .slides
            .get(id)
            .map_or((selected, None, 0), |&(from, at, n)| (from, Some(at), n));
        let pill = crate::ui::sliding_pill(
            pill,
            (id, n),
            2.,
            spot(from.min(last)),
            spot(selected.min(last)),
            switched,
        );
        let hover = t.hover;
        let count = options.len();
        // One stop for the whole control: ← and → pick the option beside the one picked.
        let step = {
            let pick = pick.clone();
            move |this: &mut Self, by: isize, cx: &mut Context<Self>| {
                let to = (selected as isize + by).clamp(0, count as isize - 1) as usize;
                if to != selected {
                    let n = this.slides.get(id).map_or(0, |s| s.2) + 1;
                    this.slides.insert(id, (selected, Instant::now(), n));
                    pick(this, to, cx)
                }
            }
        };
        let back = step.clone();
        div()
            .id((id, usize::MAX))
            // A group of radio buttons for a screen reader, named by its row.
            .role(Role::RadioGroup)
            .spoken(name, detail)
            .aria_disabled(disabled)
            .stop(self.stops.get(id, cx), t)
            .key_context("SettingsChoice")
            .on_action(cx.listener(move |this, _: &OptionNext, _, cx| step(this, 1, cx)))
            .on_action(cx.listener(move |this, _: &OptionPrev, _, cx| back(this, -1, cx)))
            .flex()
            .flex_none()
            .gap(dp(GAP))
            .p(dp(2.))
            .rounded(dp(8.))
            .bg(t.hover)
            .border_1()
            .border_color(t.border)
            .child(pill)
            .children(options.iter().enumerate().map(|(i, label)| {
                let on = i == selected;
                let pick = pick.clone();
                div()
                    .id((id, i))
                    .role(Role::RadioButton)
                    .when_speaking(|d| d.aria_label(label.to_string()))
                    .aria_toggled(on.into())
                    .aria_selected(on)
                    .aria_position_in_set(i + 1)
                    .aria_size_of_set(count)
                    .aria_disabled(disabled)
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .w(dp(widths[i]))
                    .h(dp(H))
                    .rounded(dp(6.))
                    .cursor_pointer()
                    .text_size(dp(SIZE))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if on { t.text } else { t.text2 })
                    .when(!on, |d| d.hover(move |s| s.bg(hover)))
                    .child(label.to_string())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if i != selected {
                            let n = this.slides.get(id).map_or(0, |s| s.2) + 1;
                            this.slides.insert(id, (selected, Instant::now(), n));
                        }
                        pick(this, i, cx)
                    }))
            }))
            .into_any_element()
    }

    /// A choice too wide for its row: a field with the option picked and a chevron, opening
    /// the list of options under it (the account fields' list), the picked one checked.
    fn choice_list(
        &self,
        t: &Theme,
        id: &'static str,
        options: &[&str],
        selected: usize,
        cx: &mut Context<Self>,
        pick: impl Fn(&mut Self, usize, &mut Context<Self>) + Clone + 'static,
    ) -> AnyElement {
        self.choice_tree(t, id, "", false, options, None, selected, cx, pick)
    }

    /// `choice_list` with the options laid out as a tree of folders (`tree`, one per
    /// option), each parent folding the folders inside it, as Move to's. `beside` is the
    /// row's title, which names it for a screen reader ("" for its setting's).
    #[allow(clippy::too_many_arguments)]
    fn choice_tree(
        &self,
        t: &Theme,
        id: &'static str,
        beside: &str,
        disabled: bool,
        options: &[&str],
        tree: Option<Vec<OptionTree>>,
        selected: usize,
        cx: &mut Context<Self>,
        pick: impl Fn(&mut Self, usize, &mut Context<Self>) + Clone + 'static,
    ) -> AnyElement {
        let anchor = self
            .choice_anchors
            .borrow_mut()
            .entry(id)
            .or_default()
            .clone();
        let labels: Vec<String> = options.iter().map(|o| o.to_string()).collect();
        let current = labels.get(selected).cloned().unwrap_or_default();
        let place = anchor.clone();
        let (name, detail) = choice_words(id, beside);
        let expanded = self.sig_picker.is_some() && self.list_from == Some(id);
        div()
            .id(id)
            // A pop-up list for a screen reader: named by its row, the option picked its
            // value.
            .role(Role::ComboBox)
            .spoken(name, detail)
            .aria_value(current.clone())
            .aria_expanded(expanded)
            .aria_disabled(disabled)
            .stop(self.stops.get(id, cx), t)
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(8.))
            .h(dp(30.))
            .pl(dp(12.))
            .pr(dp(10.))
            .rounded(dp(8.))
            .bg(t.hover)
            .border_1()
            .border_color(t.border)
            .cursor_pointer()
            .hover(|s| s.border_color(t.border_strong))
            .press(t)
            .text_size(dp(12.5))
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .child(current)
            .child(icon("down", 14., t.text2))
            .child(
                gpui::canvas(
                    move |bounds, _, _| {
                        place.set((
                            from_screen(bounds.origin.x),
                            from_screen(bounds.origin.y + bounds.size.height),
                            from_screen(bounds.size.width),
                        ));
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                let pick = pick.clone();
                let pick: OptionPick = std::rc::Rc::new(move |this, i, cx| pick(this, i, cx));
                let options = labels
                    .iter()
                    .enumerate()
                    .map(|(i, label)| (label.clone(), i == selected))
                    .collect();
                this.list_tree = tree.clone();
                this.list_from = Some(id);
                this.open_list(
                    ListPick::Option(pick),
                    Vec::new(),
                    options,
                    anchor.get(),
                    window,
                    cx,
                );
            }))
            .into_any_element()
    }

    // ------------------------------------------------------------ sections

    fn general(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let n = self.owner.read(cx);
        let (login, every, updating, save_to) = (
            n.login_item,
            n.settings.check_every,
            n.settings.auto_update,
            n.save_to.clone(),
        );
        let login_row = self.setting_row(
            t,
            setting!(
                General,
                "login",
                "settings-login",
                keywords = ["startup", "launch"],
                available = |_| crate::system::can_open_at_login()
            ),
            |id| {
                switch(t, id, login)
                    .stop(self.stops.get(id, cx).round(10.5), t)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.owner.update(cx, |n, cx| {
                            match crate::system::set_open_at_login(!n.login_item) {
                                Ok(()) => n.login_item = !n.login_item,
                                Err(message) => n.say_failure(message),
                            }
                            cx.notify();
                        });
                    }))
            },
        );
        let every_options = [
            t!("settings-seconds", n = 10),
            t!("settings-seconds", n = 30),
            t!("settings-minutes", n = 1),
            t!("settings-minutes", n = 5),
        ];
        let every_options: Vec<&str> = every_options.iter().map(|o| o.as_ref()).collect();
        let every_label = setting!(
            General,
            "every",
            "settings-check-every",
            keywords = ["sync", "interval", "frequency"]
        );
        let every_row = row(
            t,
            &every_label.label(),
            "",
            self.choice(
                t,
                every_label.id,
                &every_label.label(),
                &every_options,
                match every {
                    0..=20 => 0,
                    21..=45 => 1,
                    46..=150 => 2,
                    _ => 3,
                },
                cx,
                |n, i| {
                    n.settings.check_every = [10, 30, 60, 300][i];
                    crate::integration::end_pauses();
                },
            ),
        );
        // Downloads, the folder chosen (its name; picking it again changes it), or the
        // system's Save dialog for each file.
        let other = match &save_to.folder {
            Some(folder) => short(&crate::saving::folder_name(folder), 18).to_string(),
            None => t!("settings-save-other").to_string(),
        };
        let save_detail = match (&save_to.folder, save_to.ask) {
            (_, true) => t!(
                "settings-save-ask-detail",
                folder = match &save_to.folder {
                    Some(folder) => crate::saving::folder_name(folder),
                    None => t!("settings-save-downloads").to_string(),
                }
            )
            .to_string(),
            (Some(folder), false) => folder.display().to_string(),
            (None, false) => String::new(),
        };
        let save_label = setting!(
            General,
            "save-to",
            "settings-save-to",
            keywords = ["downloads", "folder", "location"]
        );
        let (downloads, ask) = (t!("settings-save-downloads"), t!("settings-save-ask"));
        let save_row = row(
            t,
            &save_label.label(),
            &save_detail,
            self.choice_with(
                t,
                save_label.id,
                &save_label.label(),
                &[downloads.as_ref(), other.as_str(), ask.as_ref()],
                match (&save_to.folder, save_to.ask) {
                    (_, true) => 2,
                    (Some(_), false) => 1,
                    (None, false) => 0,
                },
                cx,
                |this, i, cx| this.pick_save_to(i, cx),
            ),
        );
        // Nimbra in the tray (the menu bar on a Mac): its own preference (`tray`), saved at
        // once, and the icon comes or goes with it.
        let kept = crate::tray::kept_in_tray();
        let tray_detail = if crate::tray::available() {
            t!("settings-tray-detail")
        } else {
            t!("settings-tray-none")
        };
        let tray = setting!(
            General,
            "tray",
            "settings-tray",
            "settings-tray-detail",
            keywords = ["menu bar", "background"]
        );
        let tray_row = row(
            t,
            &tray.label(),
            &tray_detail,
            switch(t, tray.id, kept)
                .spoken(tray.label(), tray_detail.clone())
                .stop(self.stops.get(tray.id, cx).round(10.5), t)
                .on_click(cx.listener(move |_, _, _, cx| {
                    crate::tray::set_kept_in_tray(!kept);
                    cx.notify();
                })),
        );
        // Opening at login needs macOS 13 on a Mac. Updating is on every Mac; on Windows only
        // for the installer's copy and a portable one, and on Linux for the copies that
        // update (`update::enabled`).
        let mut rows = vec![tray_row, every_row, save_row];
        if crate::system::can_open_at_login() {
            rows.insert(0, login_row);
        }
        let updates = setting!(
            General,
            "auto-update",
            "settings-auto-update",
            "settings-auto-update-detail",
            available = |_| cfg!(target_os = "macos") || crate::update::enabled(),
        );
        if updates.is_available(self.owner.read(cx)) {
            rows.push(self.toggle(t, updates, updating, cx, |n| {
                n.settings.auto_update = !n.settings.auto_update
            }));
        }
        if bundled() {
            rows.insert(0, self.mail_app_row(t, cx));
        }
        rows.insert(0, self.language_row(t, cx));
        // Swipe Actions (`swipe_settings.rs`).
        vec![
            group(t, None, rows),
            self.swipe_settings(t, cx),
            self.backup_settings(t, cx),
        ]
    }

    /// Settings › General › Language: System (the system's preferred language Nimbra
    /// speaks), then each language by its own name. Switches every window at once.
    fn language_row(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        use crate::i18n::Language;
        let kept = self.owner.read(cx).settings.language.clone();
        let system = t!("settings-language-system");
        let mut options: Vec<&str> = vec![system.as_ref()];
        options.extend(Language::ALL.iter().map(|language| language.label()));
        let selected = kept
            .as_deref()
            .and_then(Language::from_id)
            .and_then(|kept| Language::ALL.iter().position(|l| *l == kept))
            .map_or(0, |at| at + 1);
        self.setting_row(
            t,
            setting!(
                General,
                "language",
                "settings-language",
                "settings-language-detail",
                keywords = ["locale"]
            ),
            |id| {
                self.choice_list(t, id, &options, selected, cx, |this, i, cx| {
                    let picked = i
                        .checked_sub(1)
                        .and_then(|at| Language::ALL.get(at))
                        .map(|language| language.id().to_string());
                    this.owner.update(cx, |n, cx| n.set_language(picked, cx));
                    cx.notify();
                })
            },
        )
    }

    /// Settings › General › Save attachments to: Downloads (0), a folder picked in the
    /// system's folder picker (1; cancelling keeps what was there), or the Save dialog for
    /// each file (2), which starts in the folder.
    fn pick_save_to(&mut self, i: usize, cx: &mut Context<Self>) {
        let now = self.owner.read(cx).save_to.clone();
        match i {
            0 => self.owner.update(cx, |n, cx| {
                n.set_save_to(crate::saving::SaveTo::default(), cx)
            }),
            2 => self.owner.update(cx, |n, cx| {
                n.set_save_to(crate::saving::SaveTo { ask: true, ..now }, cx)
            }),
            _ => {
                let picked = cx.prompt_for_paths(gpui::PathPromptOptions {
                    files: false,
                    directories: true,
                    multiple: false,
                    prompt: Some(t!("settings-save-choose")),
                });
                cx.spawn(async move |this, cx| {
                    let Ok(Ok(Some(mut folders))) = picked.await else {
                        return;
                    };
                    let Some(folder) = folders.pop().filter(|f| f.is_dir()) else {
                        return;
                    };
                    this.update(cx, |this, cx| {
                        this.owner.update(cx, |n, cx| {
                            n.set_save_to(
                                crate::saving::SaveTo {
                                    folder: Some(folder),
                                    ask: false,
                                },
                                cx,
                            )
                        });
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }
        }
        cx.notify();
    }

    fn mail_app_row(&mut self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let default_app = setting!(
            General,
            "default-mail-app",
            "settings-mail-app",
            available = |_| bundled()
        );
        let control = match &self.mail_app {
            None => div(),
            // Done: a soft mint badge, a check in a filled circle and the name.
            Some(app) if app.ours => div()
                .flex()
                .items_center()
                .gap(dp(7.))
                .h(dp(28.))
                .pl(dp(5.))
                .pr(dp(12.))
                .rounded_full()
                .bg(t.mint.opacity(0.1))
                .border_1()
                .border_color(t.mint.opacity(0.28))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(dp(18.))
                        .rounded_full()
                        .bg(t.mint)
                        .child(icon("done", 11., t.surface)),
                )
                .child(
                    div()
                        .text_size(dp(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text)
                        .child("Nimbra"),
                ),
            Some(app) => div()
                .flex()
                .items_center()
                .gap(dp(12.))
                .when(!app.name.is_empty(), |d| {
                    d.child(meta(app.name.clone(), t.text3))
                })
                .child(
                    button(
                        t,
                        ButtonKind::Secondary,
                        &t!("settings-mail-app-make-default"),
                        None,
                    )
                    .id(default_app.id)
                    .a11y_button(t!("settings-mail-app-make-default"))
                    .aria_description(default_app.label())
                    .stop(self.stops.get(default_app.id, cx).tab_stop(true), t)
                    .h(dp(MAIL_APP_CONTROL))
                    .press_soft()
                    .when(self.making_default, |b| b.aria_disabled(true).opacity(0.5))
                    .on_click(cx.listener(|this, _, _, cx| this.make_default_mail_app(cx))),
                ),
        };
        // Windows lets only its own Settings make an app the default: the button opens it
        // on Nimbra's page, and says so.
        let detail =
            if cfg!(target_os = "windows") && self.mail_app.as_ref().is_some_and(|app| !app.ours) {
                t!("settings-mail-app-windows").to_string()
            } else {
                String::new()
            };
        // As tall as the button in every state, so the row keeps its height when it goes.
        let ours = self.mail_app.as_ref().is_some_and(|app| app.ours);
        let control = div()
            .id("mail-app-status")
            // Nimbra opens email links already: the row and the badge, read as text.
            .when(ours, |d| {
                d.role(Role::Label)
                    .aria_label(default_app.label())
                    .aria_description("Nimbra")
            })
            .when(self.mail_app.as_ref().is_none_or(|app| app.ours), |d| {
                d.stop(self.stops.get(default_app.id, cx).tab_stop(false), t)
            })
            .flex()
            .items_center()
            .h(dp(MAIL_APP_CONTROL))
            .child(control);
        row(t, &default_app.label(), &detail, control)
    }

    /// ↑ or ↓ on an account's grip (at `at` of `count`): the account moves a place, and its
    /// grip, now at the new place, keeps the focus.
    fn move_account_by(
        &mut self,
        id: &str,
        at: usize,
        by: isize,
        count: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let to = at as isize + by;
        if to < 0 || to as usize >= count {
            return;
        }
        let to = to as usize;
        self.owner.update(cx, |n, cx| n.move_account(id, to, cx));
        crate::ui::set_keyboard_focus(true);
        self.stops.reveal();
        window.focus(&self.stops.handle(("account-grip", to), cx), cx);
        cx.notify();
    }

    /// ↑ or ↓ on a picture source's grip: it takes the place `to` (the source shown above
    /// or below), its grip keeping the focus.
    fn move_source_to(
        &mut self,
        id: &str,
        to: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(to) = to else { return };
        self.owner.update(cx, |n, cx| {
            let sources = super::pictures::moved(&n.settings.avatar_sources, id, to);
            if sources != n.settings.avatar_sources {
                n.set_avatar_sources(sources, cx);
            }
        });
        crate::ui::set_keyboard_focus(true);
        self.stops.reveal();
        window.focus(&self.stops.handle(("picture-source-grip", to), cx), cx);
        cx.notify();
    }

    /// Tab (`back`: Shift-Tab): the next control, or the control before; while a dialog is
    /// open, its Cancel and its other button in turn.
    fn tab_on(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        crate::ui::set_keyboard_focus(true);
        if self.dialog_open() {
            let [cancel, confirm] = &self.dialog_buttons;
            let next = if cancel.is_focused(window) {
                confirm
            } else if confirm.is_focused(window) || back {
                cancel
            } else {
                confirm
            };
            window.focus(next, cx);
        } else {
            self.stops.reveal();
            if back {
                window.focus_prev(cx);
            } else {
                window.focus_next(cx);
            }
        }
        cx.notify();
    }

    fn dialog_open(&self) -> bool {
        self.confirm_remove.is_some()
            || self.confirm_delete.is_some()
            || self.confirm_space_delete.is_some()
            || self.confirm_mailbox.is_some()
            || self.confirm_reset_shortcuts
            || self.confirm_import.is_some()
            || self.confirm_clear_log
    }

    /// A section from the keyboard (⌘1-9 or Ctrl+1-9), the sections keeping the focus.
    fn go_to_page(&mut self, tab: Tab, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog_open() || self.record.is_some() {
            return;
        }
        crate::ui::set_keyboard_focus(true);
        let listing = self.listing;
        self.show(tab, None, cx);
        if self.single && !listing {
            // The sections are hidden: the page's way back to them takes the focus.
            self.focus_into_page(window, cx);
        } else {
            self.listing = listing;
            window.focus(&self.sidebar_focus, cx);
        }
    }

    /// From the sections, in a window too narrow for both: the page in their place, its
    /// link back to them focused, so Tab goes on into the page.
    fn focus_into_page(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.listing = false;
        window.focus(&self.stops.handle("settings-back", cx), cx);
        self.stops.reveal();
        cx.notify();
    }

    /// Back from a page to the sections, in a window too narrow for both: false when they
    /// are shown already, or beside the page.
    fn back_to_sections(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.single || self.listing {
            return false;
        }
        self.listing = true;
        self.pending_focus = Some(if self.sidebar_search.read(cx).text().trim().is_empty() {
            self.sidebar_focus.clone()
        } else {
            self.sidebar_search.read(cx).focus_handle(cx)
        });
        cx.notify();
        true
    }

    /// The next section (`by` 1) or the one before (-1), stopping at the ends.
    fn step_page(&mut self, by: isize, window: &mut Window, cx: &mut Context<Self>) {
        let at = Tab::DRAWN.iter().position(|&t| t == self.tab).unwrap_or(0) as isize;
        // ↑ on the first section, with the keyboard in the sections: back up to the search
        // field above them, as ↓ from the field came down to it.
        if by < 0 && at == 0 && self.sidebar_focus.is_focused(window) {
            self.focus_search(window, cx);
            return;
        }
        let to = (at + by).clamp(0, Tab::DRAWN.len() as isize - 1) as usize;
        self.go_to_page(Tab::DRAWN[to], window, cx);
    }

    /// Back from a page under a section (its back link, or Escape): from Blocked senders
    /// to Privacy & Security, and a step back through Add account.
    /// False when no page was open: a section is shown already.
    fn page_back(&mut self, cx: &mut Context<Self>) -> bool {
        let adding = self
            .owner
            .read(cx)
            .account_sheet
            .as_ref()
            .is_some_and(|sheet| sheet.in_settings);
        // From the form opened on an account's page, back to that page; from the page, back
        // to the list.
        let editing = !adding && self.editing_account.take().is_some();
        let on_page = self.blocked_page || self.activity_page || adding || editing;
        self.blocked_page = false;
        self.activity_page = false;
        self.owner.update(cx, |n, cx| n.account_settings_back(cx));
        cx.notify();
        on_page
    }

    /// An account's page › Sign-in › Protocol, for a password IMAP account: Check for JMAP
    /// asks its server whether it offers JMAP, only when pressed. Found, Switch to JMAP
    /// opens the sign-in form; not found, the line says so and the check can be asked again.
    fn jmap_row(
        &mut self,
        t: &Theme,
        account: &crate::settings::AccountRef,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        super::add_account::upgrade_domain(account)?;
        let host = account.servers.as_ref()?.imap.host.clone();
        let owner = self.owner.read(cx);
        if owner.is_demo() || owner.store_of(&account.id).is_none() {
            return None;
        }
        let selected = account.clone();
        let check = self.jmap_checks.get(&account.id);
        let detail = match check {
            Some(JmapCheck::Found(_)) => t!("accounts-jmap-found").to_string(),
            Some(JmapCheck::Missing) => t!("accounts-jmap-missing").to_string(),
            Some(JmapCheck::Failed) => t!("accounts-jmap-unreachable").to_string(),
            Some(JmapCheck::Checking) | None => format!("IMAP · {host}"),
        };
        let action = match check {
            Some(JmapCheck::Checking) => button(
                t,
                ButtonKind::Secondary,
                &t!("accounts-checking-jmap"),
                None,
            )
            .id("account-jmap")
            .role(Role::Status)
            .aria_live(gpui::Live::Polite)
            .aria_label(t!("accounts-checking-jmap"))
            .opacity(crate::theme::DISABLED)
            .cursor_default()
            .into_any_element(),
            Some(JmapCheck::Found(found)) => {
                let found = found.clone();
                button(t, ButtonKind::Primary, &t!("accounts-convert-jmap"), None)
                    .id("account-jmap")
                    .a11y_button(t!("accounts-convert-jmap"))
                    .aria_description(detail.clone())
                    .stop(self.stops.get("account-jmap", cx), t)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_jmap_conversion(&selected, found.clone(), cx);
                    }))
                    .into_any_element()
            }
            Some(JmapCheck::Missing | JmapCheck::Failed) | None => {
                button(t, ButtonKind::Secondary, &t!("accounts-check-jmap"), None)
                    .id("account-jmap")
                    .a11y_button(t!("accounts-check-jmap"))
                    .aria_description(detail.clone())
                    .stop(self.stops.get("account-jmap", cx), t)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.check_jmap(&selected, cx);
                    }))
                    .into_any_element()
            }
        };
        Some(row(t, &t!("accounts-protocol"), &detail, action))
    }

    /// Asks the account's server whether it offers JMAP: the one network request of the
    /// switch before the user signs in, made only when Check for JMAP is pressed.
    fn check_jmap(&mut self, account: &crate::settings::AccountRef, cx: &mut Context<Self>) {
        if matches!(self.jmap_checks.get(&account.id), Some(JmapCheck::Checking)) {
            return;
        }
        self.jmap_checks
            .insert(account.id.clone(), JmapCheck::Checking);
        cx.notify();
        let selected = account.clone();
        cx.spawn(async move |this, cx| {
            let address = selected.email.clone();
            let found = cx
                .background_executor()
                .spawn(async move { crate::jmap::discover(&address) })
                .await;
            this.update(cx, |this, cx| {
                let check = match found {
                    Ok(Some(found)) => JmapCheck::Found(found),
                    Ok(None) => JmapCheck::Missing,
                    Err(_) => JmapCheck::Failed,
                };
                // Found, Switch to JMAP waits on the account's page to be pressed.
                this.jmap_checks.insert(selected.id.clone(), check);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn open_jmap_conversion(
        &mut self,
        account: &crate::settings::AccountRef,
        found: crate::jmap::Discovered,
        cx: &mut Context<Self>,
    ) {
        let window = cx.entity_id();
        self.owner.update(cx, |owner, cx| {
            owner.open_jmap_conversion(account, found, window, cx)
        });
        cx.notify();
    }

    fn accounts(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        // Adding an account: the form, here in Settings, instead of the list.
        if self
            .owner
            .read(cx)
            .account_sheet
            .as_ref()
            .is_some_and(|s| s.in_settings)
        {
            return self
                .owner
                .update(cx, |n, cx| n.account_settings_page(t, cx));
        }
        // An account's page, while it is still here.
        if let Some(id) = self.editing_account.clone() {
            let account = self
                .owner
                .read(cx)
                .settings
                .accounts
                .iter()
                .find(|a| a.id == id)
                .cloned();
            match account {
                Some(account) => return self.account_page(t, account, cx),
                None => self.editing_account = None,
            }
        }
        let usage = self.usage(cx);
        let n = self.owner.read(cx);
        let accounts = n.settings.accounts.clone();
        // Turned off, an account keeps its place here, with its switch off.
        let off = n.settings.off_accounts.clone();
        let on_count = n.settings.on_accounts().count();
        let active = n.account_id.clone();
        let connected = n.connection.is_some();
        // Google's sign-in needs its setup; any other address does not.
        let can_add = true;
        let photos = n.photos.clone();
        let chosen = n.chosen_photos.clone();
        let picture_error = n.picture_error.clone();
        let account_hint = n.account_hint.clone();
        let photo_answers = n.photo_answers.clone();
        let active_provider = accounts
            .iter()
            .find(|a| a.id == active)
            .map(|a| provider_of(a).0);
        // A chosen picture answers for the account: nothing to say about the provider's.
        let photo_answer = n
            .photo_answers
            .get(&active)
            .copied()
            .filter(|_| connected && !chosen.contains(&active));
        let several = accounts.len() >= 2;
        let count = accounts.len();
        // A row about the photo goes under the accounts (see the end).
        let google = matches!(active_provider, Some(Provider::Gmail));
        let microsoft = matches!(active_provider, Some(Provider::Microsoft));
        let mut rows: Vec<AnyElement> = accounts
            .iter()
            .enumerate()
            .map(|(i, account)| {
                let on = !off.contains(&account.id);
                let remove = (account.id.clone(), account.email.clone());
                let choose_for = account.id.clone();
                let unchoose_for = account.id.clone();
                let has_chosen = on && chosen.contains(&account.id);
                // A Microsoft sign-in made before Nimbra asked for the profile: signing in
                // again lets Microsoft share the photo.
                let photo_refused = on
                    && provider_of(account).0 == Provider::Microsoft
                    && !has_chosen
                    && photo_answers.get(&account.id) == Some(&PhotoAnswer::NotAllowed);
                let sign_in_for = account.id.clone();
                // A JMAP account takes a new API token here (the old one revoked, or
                // refused), as the main window's Sign in again does.
                // Fastmail's takes a new API token; any other JMAP server a password or API key.
                let token_for = account
                    .jmap
                    .as_ref()
                    .filter(|_| on)
                    .map(|server| (account.id.clone(), server.is_fastmail()));
                let hint = account_hint
                    .as_ref()
                    .filter(|(id, _)| *id == account.id)
                    .map(|(_, hint)| hint.clone());
                let error = picture_error
                    .as_ref()
                    .filter(|(id, _)| *id == account.id)
                    .map(|(_, error)| error.clone());
                let initials = crate::data::account_initials(account);
                let grip_id = account.id.clone();
                let (kind, provider) = provider_of(account);
                // What it keeps on this device, once measured: after the provider, in the row
                // and in its look while dragged.
                let kept_here: String = usage
                    .as_ref()
                    .and_then(|u| u.of(&account.id))
                    .map(|mine| {
                        let size = crate::storage::size(mine.bytes);
                        match mine.kept {
                            Some(kept) => format!(" · {} · {size}", messages(kept.messages)),
                            None => format!(" · {size}"),
                        }
                    })
                    .unwrap_or_default();
                let provider_line = format!("{provider}{kept_here}");
                // The row as it shows, for its card while it is dragged (`glide::lifted`):
                // its photo and badge, address, provider, any note, its switch, Sign out and
                // the grip.
                let look: crate::glide::Look = {
                    let dark = t.dark;
                    let photo = photos.get(&account.id).cloned();
                    let (email, initials, provider) = (
                        account.email.clone(),
                        initials.clone(),
                        provider_line.clone(),
                    );
                    let (error, hint) = (error.clone(), hint.clone());
                    std::rc::Rc::new(move || {
                        let t = Theme::of(dark);
                        let face =
                            super::menus::account_face(&initials, &email, photo.as_ref(), 36.);
                        let badge = div()
                            .absolute()
                            .right(dp(-4.))
                            .bottom(dp(-4.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(dp(18.))
                            .rounded_full()
                            .bg(t.raised)
                            .border_1()
                            .border_color(t.border_strong)
                            .child(provider_logo(&t, kind, 10.));
                        div()
                            .flex()
                            .items_center()
                            .gap(dp(14.))
                            .px(dp(16.))
                            .py(dp(14.))
                            .child(
                                div()
                                    .relative()
                                    .flex_none()
                                    .size(dp(36.))
                                    .child(face)
                                    .child(badge),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .flex_1()
                                    .min_w(dp(0.))
                                    .gap(dp(4.))
                                    .child(
                                        div().flex().items_center().h(dp(22.)).min_w(dp(0.)).child(
                                            div()
                                                .min_w(dp(0.))
                                                .truncate()
                                                .font_weight(FontWeight::MEDIUM)
                                                .child(email.clone()),
                                        ),
                                    )
                                    .child(meta(provider.clone(), t.text3))
                                    .children(error.clone().map(|error| {
                                        div().text_size(dp(12.5)).text_color(t.error).child(error)
                                    }))
                                    .children(hint.clone().map(|hint| {
                                        div().text_size(dp(12.5)).text_color(t.text3).child(hint)
                                    })),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_none()
                                    .items_center()
                                    .gap(dp(4.))
                                    .child(still_switch(&t, on).mr(dp(4.)))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .size(dp(30.))
                                            .child(icon("sign-out", 15., t.text3)),
                                    )
                                    .child(div().p(dp(6.)).child(icon("grip", 16., t.text3))),
                            )
                            .into_any_element()
                    })
                };
                let dragged = DraggedAccount {
                    id: account.id.clone(),
                    look,
                    dark: t.dark,
                };
                // The photo, with where its mail comes from in a badge on its corner. Hovered,
                // it says it can be changed: a click chooses a picture of the user's own
                // (kept on this Mac, sent nowhere), and on one chosen an × takes the provider
                // badge's place to remove it.
                let hover_group = SharedString::from(format!("account-photo-{i}"));
                let scrim = t.scrim;
                let shown_name: SharedString = account.shown_name().to_string().into();
                let photo = div()
                    .id(("account-photo", i))
                    .role(Role::Button)
                    .aria_description(shown_name.clone())
                    .stop(self.stops.get(("account-photo", i), cx), t)
                    .group(hover_group.clone())
                    .relative()
                    .flex_none()
                    .size(dp(36.))
                    // Turned off, it is dimmed and its picture is left as it is.
                    .when(!on, |d| d.opacity(0.5))
                    .when(on, |d| {
                        d.cursor_pointer()
                            .labelled_tip(
                                t.dark,
                                setting!(
                                    Accounts,
                                    "account-photo",
                                    "settings-account-choose-picture",
                                    keywords = ["avatar", "profile photo"],
                                    target_id =
                                        |n| ("account-photo", enabled_account_index(n)).into(),
                                    available = has_account
                                )
                                .label(),
                                "",
                            )
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let id = choose_for.clone();
                                this.owner
                                    .update(cx, |n, cx| n.choose_account_picture(id, cx));
                            }))
                    })
                    .child(super::menus::account_face(
                        &initials,
                        &account.email,
                        photos.get(&account.id),
                        36.,
                    ))
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(scrim)
                            .invisible()
                            .when(on, |d| d.group_hover(hover_group.clone(), |s| s.visible()))
                            .child(icon("image", 14., t.text)),
                    )
                    .child(
                        div()
                            .id(("account-provider", i))
                            .absolute()
                            .right(dp(-4.))
                            .bottom(dp(-4.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(dp(18.))
                            .rounded_full()
                            .bg(t.raised)
                            .border_1()
                            .border_color(t.border_strong)
                            .when(has_chosen, |d| {
                                d.group_hover(hover_group.clone(), |s| s.invisible())
                            })
                            .tooltip(tip(t.dark, provider.clone(), ""))
                            .child(provider_logo(t, kind, 10.)),
                    )
                    .when(has_chosen, |d| {
                        d.child(
                            // Drawn 18 across, taking the pointer over 24 (`ui::small_target`).
                            div()
                                .id(("remove-picture", i))
                                .role(Role::Button)
                                .aria_description(shown_name.clone())
                                .absolute()
                                .right(dp(-4. - (crate::ui::TARGET - 18.) / 2.))
                                .bottom(dp(-4. - (crate::ui::TARGET - 18.) / 2.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(dp(crate::ui::TARGET))
                                .cursor_pointer()
                                .invisible()
                                .group_hover(hover_group, |s| s.visible())
                                .labelled_tip(t.dark, t!("settings-account-remove-picture"), "")
                                .child(
                                    crate::ui::small_target_face(18.)
                                        .rounded_full()
                                        .bg(t.raised)
                                        .border_1()
                                        .border_color(t.border_strong)
                                        .child(icon("x", 10., t.text2)),
                                )
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    // The photo under it would choose a picture.
                                    cx.stop_propagation();
                                    let id = unchoose_for.clone();
                                    this.owner
                                        .update(cx, |n, cx| n.remove_account_picture(id, cx));
                                })),
                        )
                    });
                // Small text buttons, quieter than the card's other buttons.
                let quiet = |label: SharedString| {
                    let hover = t.hover;
                    let text = t.text;
                    div()
                        .flex()
                        .items_center()
                        .h(dp(24.))
                        .px(dp(8.))
                        .rounded(dp(6.))
                        .cursor_pointer()
                        .text_size(dp(12.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text2)
                        .hover(move |s| s.bg(hover).text_color(text))
                        .child(label)
                };
                let details = div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(dp(2.))
                    // The provider in words (after the address, when a nickname is the
                    // title), then what can be done with it. Wraps rather than running
                    // under the row's buttons when the text is large.
                    .child(div().min_w(dp(0.)).mr(dp(6.)).child(meta(
                        if account.nickname.is_empty() {
                            provider_line.clone()
                        } else {
                            format!("{} · {}", account.email, provider_line)
                        },
                        t.text3,
                    )))
                    .when(photo_refused, |d| {
                        d.child(
                            quiet(t!("settings-account-sign-in-again"))
                                .id(("photo-sign-in", i))
                                .a11y_button(t!("settings-account-sign-in-again"))
                                .aria_description(t!("settings-account-photo-sign-in-tip"))
                                .stop(self.stops.get(("photo-sign-in", i), cx), t)
                                .tooltip(tip(t.dark, t!("settings-account-photo-sign-in-tip"), ""))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let id = sign_in_for.clone();
                                    this.owner
                                        .update(cx, |n, cx| n.sign_in_again_for_photo(id, cx));
                                })),
                        )
                    })
                    .when_some(token_for, |d, (id, fastmail)| {
                        let (label, hint) = if fastmail {
                            (
                                t!("settings-account-new-token"),
                                t!("settings-account-new-token-tip"),
                            )
                        } else {
                            (
                                t!("settings-account-sign-in-again"),
                                t!("settings-account-sign-in-again-tip"),
                            )
                        };
                        d.child(
                            quiet(label.clone())
                                .id(("account-token", i))
                                .a11y_button(label)
                                .aria_description(hint.clone())
                                .stop(self.stops.get(("account-token", i), cx), t)
                                .tooltip(tip(t.dark, hint, ""))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let id = id.clone();
                                    this.owner
                                        .update(cx, |n, cx| n.open_token_form_in_settings(id, cx));
                                })),
                        )
                    });
                let text = div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(dp(0.))
                    .gap(dp(4.))
                    .when(!on, |d| d.opacity(0.5))
                    // The address.
                    .child(
                        div().flex().items_center().h(dp(22.)).min_w(dp(0.)).child(
                            div()
                                .min_w(dp(0.))
                                .truncate()
                                .font_weight(FontWeight::MEDIUM)
                                .child(account.shown_name().to_string()),
                        ),
                    )
                    .child(details)
                    .when_some(error, |d, error| {
                        d.child(div().text_size(dp(12.5)).text_color(t.error).child(error))
                    })
                    .when_some(hint, |d, hint| {
                        d.child(div().text_size(dp(12.5)).text_color(t.text3).child(hint))
                    });
                let rose = t.rose;
                let hover = t.hover;
                let edit_for = account.id.clone();
                let flip_for = account.id.clone();
                // The last account on stays on: its switch is dimmed and says so.
                let last_on = on && on_count < 2;
                let ends = div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(dp(4.))
                    // On or off: off, it is not checked and the main window leaves it out.
                    .when(several, |d| {
                        d.child(
                            switch(t, ("account-on", i), on)
                                // The account, on or off.
                                .spoken(
                                    shown_name.clone(),
                                    if last_on {
                                        t!("settings-account-last-on")
                                    } else {
                                        SharedString::default()
                                    },
                                )
                                .mr(dp(4.))
                                .when(last_on, |d| {
                                    d.aria_disabled(true)
                                        .opacity(0.5)
                                        .cursor_default()
                                        .tooltip(tip(t.dark, t!("settings-account-last-on"), ""))
                                })
                                .when(!last_on, |d| {
                                    d.stop(self.stops.get(("account-on", i), cx).round(10.5), t)
                                        .tooltip(tip(
                                            t.dark,
                                            if on {
                                                t!("settings-account-turn-off")
                                            } else {
                                                t!("settings-account-turn-on")
                                            },
                                            "",
                                        ))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            let id = flip_for.clone();
                                            this.owner.update(cx, |n, cx| {
                                                if on {
                                                    n.turn_account_off(id, cx)
                                                } else {
                                                    n.turn_account_on(id, cx)
                                                }
                                            });
                                        }))
                                }),
                        )
                    })
                    // Its page: name, colour, and signing in again. Turned off, it has none
                    // (signing in would connect it): room is kept, so the buttons line up.
                    .when(on, |d| {
                        d.child(
                            div()
                                .id(("edit-account", i))
                                .role(Role::Button)
                                .aria_description(shown_name.clone())
                                .stop(self.stops.get(("edit-account", i), cx), t)
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(dp(30.))
                                .rounded(dp(8.))
                                .cursor_pointer()
                                .hover(move |s| s.bg(hover))
                                .labelled_tip(
                                    t.dark,
                                    setting!(
                                        Accounts,
                                        "account-edit",
                                        "settings-account-edit",
                                        keywords =
                                            ["manage", "reorder", "switch", "enable", "disable"],
                                        target_id = edit_account_target,
                                        available = has_account
                                    )
                                    .label(),
                                    "",
                                )
                                .child(icon("draft", 15., t.text3))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.editing_account = Some(edit_for.clone());
                                    cx.notify();
                                })),
                        )
                    })
                    .when(!on, |d| d.child(div().flex_none().size(dp(30.))))
                    // Sign out asks first, in a dialog.
                    .child(
                        div()
                            .id(("remove-account", i))
                            .role(Role::Button)
                            .aria_description(shown_name.clone())
                            .stop(self.stops.get(("remove-account", i), cx), t)
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(dp(30.))
                            .rounded(dp(8.))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rose.opacity(0.12)))
                            .labelled_tip(
                                t.dark,
                                setting!(
                                    Accounts,
                                    "remove-account",
                                    "settings-sign-out",
                                    keywords = ["remove", "disconnect"],
                                    target_id = |_| ("remove-account", 0usize).into(),
                                    available = |n| !n.settings.accounts.is_empty()
                                )
                                .label(),
                                "",
                            )
                            .group(SharedString::from(format!("remove-account-{i}")))
                            .child(icon("sign-out", 15., t.text3).group_hover(
                                SharedString::from(format!("remove-account-{i}")),
                                move |s| s.text_color(rose),
                            ))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let (id, email) = remove.clone();
                                this.dialog_return =
                                    Some(this.stops.handle(("remove-account", i), cx));
                                this.ask_remove(id, email, cx);
                            })),
                    )
                    // A handle that says the row can be dragged to another place.
                    .when(several, |d| {
                        d.child(
                            div()
                                .id(("account-grip", i))
                                // ↑ and ↓ move it: a button for a screen reader, named as
                                // its tooltip.
                                .role(Role::Button)
                                .aria_description(shown_name.clone())
                                .stop(self.stops.get(("account-grip", i), cx).round(6.), t)
                                // ↑ and ↓ move the account, its grip keeping the focus.
                                .key_context("SettingsGrip")
                                .on_action(cx.listener({
                                    let id = grip_id.clone();
                                    move |this, _: &MoveUp, window, cx| {
                                        this.move_account_by(&id, i, -1, count, window, cx)
                                    }
                                }))
                                .on_action(cx.listener({
                                    let id = grip_id.clone();
                                    move |this, _: &MoveDown, window, cx| {
                                        this.move_account_by(&id, i, 1, count, window, cx)
                                    }
                                }))
                                .flex_none()
                                .p(dp(6.))
                                .rounded(dp(6.))
                                .cursor(gpui::CursorStyle::OpenHand)
                                .labelled_tip(t.dark, t!("settings-drag-to-reorder"), "")
                                .child(icon("grip", 16., t.text3)),
                        )
                    });
                let content = div()
                    .id(("account-row", i))
                    // The account, its controls inside.
                    .role(Role::Group)
                    .when_speaking(|d| {
                        d.aria_label(shown_name)
                            .aria_description(provider_line.clone())
                    })
                    .flex()
                    .items_center()
                    .gap(dp(14.))
                    .px(dp(16.))
                    .py(dp(14.))
                    .child(photo)
                    .child(text)
                    .child(ends);
                if !several {
                    return content.into_any_element();
                }
                // Dragged onto another row, it takes that row's place; the rows it passes make
                // room for it (`glide::slot`).
                let key = crate::glide::key_of(&account.id);
                crate::glide::slot::<DraggedAccount>(
                    "settings-accounts",
                    key,
                    divided(t, crate::glide::lined("settings-accounts", key, i), content),
                )
                .on_drag(dragged, move |dragged, grab, window, cx| {
                    crate::glide::start_in(
                        "settings-accounts",
                        key,
                        true,
                        dragged,
                        grab,
                        window,
                        cx,
                    )
                })
                .on_drop(cx.listener(move |this, dragged: &DraggedAccount, _, cx| {
                    crate::glide::landed();
                    let id = dragged.id.clone();
                    this.owner.update(cx, |n, cx| n.move_account(&id, i, cx));
                }))
                .into_any_element()
            })
            .collect();
        if rows.is_empty() {
            rows.push(note_row(t, &t!("settings-no-account"), ""));
        }
        let add = setting!(
            Accounts,
            "add-account",
            "settings-account-add",
            keywords = ["gmail", "imap", "jmap", "sign in"]
        );
        let actions = div().flex().gap(dp(8.)).when(can_add, |d| {
            d.child(
                button(t, ButtonKind::Secondary, &add.label(), None)
                    .id(add.id)
                    .a11y_button(add.label())
                    .stop(self.stops.get(add.id, cx), t)
                    .press_soft()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.tab = Tab::Accounts;
                        this.owner
                            .update(cx, |n, cx| n.open_account_form_in_settings(cx));
                    })),
            )
        });
        let check_again = |cx: &mut Context<Self>| {
            button(
                t,
                ButtonKind::Secondary,
                &t!("settings-account-photo-check-again"),
                None,
            )
            .id("check-photo")
            .a11y_button(t!("settings-account-photo-check-again"))
            .stop(self.stops.get("check-photo", cx), t)
            .press_soft()
            .on_click(cx.listener(|this, _, _, cx| {
                this.owner.update(cx, |n, cx| n.check_photo_again(cx));
            }))
        };
        match photo_answer {
            Some(PhotoAnswer::NotAllowed) if microsoft => rows.push(note_row(
                t,
                &t!("settings-account-photo-microsoft"),
                &t!("settings-account-photo-microsoft-detail"),
            )),
            _ if !google => {}
            Some(PhotoAnswer::NotAllowed) => rows.push(row(
                t,
                &t!("settings-account-photo-google"),
                &t!("settings-account-photo-google-detail"),
                button(
                    t,
                    ButtonKind::Secondary,
                    &t!("settings-account-photo-allow"),
                    None,
                )
                .id("allow-photo")
                .a11y_button(t!("settings-account-photo-allow"))
                .in_row(
                    &t!("settings-account-photo-google"),
                    &t!("settings-account-photo-google-detail"),
                )
                .stop(self.stops.get("allow-photo", cx), t)
                .press_soft()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.owner.update(cx, |n, cx| n.allow_profile_photo(cx));
                })),
            )),
            Some(PhotoAnswer::Unchecked) => rows.push(row(
                t,
                &t!("settings-account-photo-letter"),
                &t!("settings-account-photo-letter-detail"),
                check_again(cx).in_row(
                    &t!("settings-account-photo-letter"),
                    &t!("settings-account-photo-letter-detail"),
                ),
            )),
            Some(PhotoAnswer::None) => rows.push(row(
                t,
                &t!("settings-account-photo-none"),
                &t!("settings-account-photo-none-detail"),
                check_again(cx).in_row(
                    &t!("settings-account-photo-none"),
                    &t!("settings-account-photo-none-detail"),
                ),
            )),
            Some(PhotoAnswer::Theirs) | None => {}
        }
        // The accounts' rows draw their lines as they slide (`divided`); the rows under them
        // get theirs here.
        let rows = rows
            .into_iter()
            .enumerate()
            .map(|(at, row)| {
                if several && at < count {
                    row
                } else {
                    divided(t, at > 0, row).into_any_element()
                }
            })
            .collect();
        let mut out = vec![
            group_divided(t, None, rows),
            div()
                .flex()
                .flex_col()
                .gap(dp(8.))
                .child(actions)
                // The consequence, at the moment it matters.
                .into_any_element(),
        ];
        out.extend(self.openpgp_people(t, cx));
        out
    }

    fn appearance(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let n = self.owner.read(cx);
        let conversations = n.settings.conversations;
        let (theme, dark_emails, colors, size, zoom, newest_first, subject_own_line, look) = (
            n.settings.theme,
            n.settings.dark_emails,
            n.settings.theme_colors,
            n.settings.reader_text,
            // The size picked (the system's text size scales it, `ui::zoom_for`).
            crate::ui::interface_size(n.settings.interface_zoom),
            n.settings.newest_first,
            n.settings.subject_own_line,
            n.look,
        );
        // Small previews of each look.
        // GPUI clips to a rectangle, not to the rounded tile: the preview's own outer corners
        // are rounded to fit inside the border (`picture_tiles`).
        let half = |th: Theme, left: bool, right: bool| {
            div()
                .flex_1()
                // Its share of the tile, whatever it holds: wider, its rounded corner would
                // fall outside the tile and the square middle show.
                .min_w(dp(0.))
                .overflow_hidden()
                .h_full()
                .flex()
                .bg(th.surface)
                .when(left, |d| d.rounded_l(dp(INNER)))
                .when(right, |d| d.rounded_r(dp(INNER)))
                // Its parts are shares of it, not points: a narrow window's tiles are half as
                // wide, and lines of a set length ran out of the half, cut off at its edge.
                .child(
                    div()
                        .flex_none()
                        .w(gpui::relative(0.3))
                        .h_full()
                        .bg(th.sidebar)
                        .when(left, |d| d.rounded_l(dp(INNER)))
                        .border_r_1()
                        .border_color(th.border)
                        .px(dp(5.))
                        .py(dp(6.))
                        .child(bar(th.violet).w_full()),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(dp(0.))
                        .flex()
                        .flex_col()
                        .gap(dp(5.))
                        .px(dp(7.))
                        .py(dp(8.))
                        .child(bar(th.text2).w(gpui::relative(0.7)).h(dp(5.)))
                        .child(bar(th.border_strong).w_full())
                        .child(bar(th.border_strong).w(gpui::relative(0.85))),
                )
        };
        let both = |colors: Colors, light: bool, dark: bool| {
            let th = |dark| Theme::of_colors(colors, dark);
            div()
                .flex()
                .size_full()
                .when(light, |d| d.child(half(th(false), true, !dark)))
                .when(dark, |d| d.child(half(th(true), !light, true)))
        };
        const THEMES: [ThemeChoice; 3] =
            [ThemeChoice::System, ThemeChoice::Light, ThemeChoice::Dark];
        let tiles = self.picture_tiles(
            t,
            "theme-tile",
            vec![
                (t!("settings-theme-system"), both(colors, true, true)),
                (t!("settings-theme-light"), both(colors, true, false)),
                (t!("settings-theme-dark"), both(colors, false, true)),
            ],
            THEMES.iter().position(|c| *c == theme).unwrap_or(0),
            cx,
            |this, i, cx| this.owner.update(cx, |n, cx| n.set_theme(THEMES[i], cx)),
        );
        // Each in light and dark, as the Theme above shows it.
        let shown = (theme != ThemeChoice::Dark, theme != ThemeChoice::Light);
        // Custom stands apart from the presets' windows: a fan of colours over them, its
        // own once made, else a spectrum of the label colours.
        let made = self.owner.read(cx).settings.custom_colors.is_some();
        let fan: Vec<gpui::Hsla> = if made {
            let th = Theme::of_colors(Colors::Custom, t.dark);
            vec![th.violet, th.rose, th.amber, th.mint, th.sky]
        } else {
            [0, 1, 3, 6, 7]
                .iter()
                .filter_map(|&i| crate::theme::hex_color(nimbra_core::label_colors::PALETTE[i].1))
                .collect()
        };
        let fan = || {
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .children(fan.iter().copied().enumerate().map(|(i, color)| {
                    div()
                        .size(dp(20.))
                        .when(i > 0, |d| d.ml(dp(-6.)))
                        .rounded_full()
                        .border_2()
                        .border_color(t.raised)
                        .bg(color)
                }))
        };
        let picture = |c: Colors| {
            let window = both(c, shown.0, shown.1);
            if c == Colors::Custom {
                div().relative().size_full().child(window).child(fan())
            } else {
                window
            }
        };
        let colors_tiles = self.picture_tiles(
            t,
            "colors-tile",
            Colors::ALL
                .iter()
                .map(|c| (colors_name(*c), picture(*c)))
                .collect(),
            Colors::ALL.iter().position(|c| *c == colors).unwrap_or(0),
            cx,
            |this, i, cx| {
                this.owner
                    .update(cx, |n, cx| n.set_theme_colors(Colors::ALL[i], cx))
            },
        );
        // The same slider as the Aa button's over each message: beside its words where
        // both fit, under them where they don't.
        let size_row = if self.room < 220. + 16. + 240. {
            stacked_row
        } else {
            row
        };
        let size_label = setting!(
            Appearance,
            "settings-text-size",
            "settings-text-size",
            keywords = ["font", "reading"]
        )
        .label();
        // A screen reader's Increment and Decrement: a size bigger or smaller, as → and ←.
        let (bigger, smaller) = (cx.entity().downgrade(), cx.entity().downgrade());
        let resize = move |this: &gpui::WeakEntity<Self>, by: isize, cx: &mut App| {
            this.update(cx, |this, cx| {
                this.owner
                    .update(cx, |n, cx| n.set_text_size(size.step(by), cx));
                cx.notify();
            })
            .ok();
        };
        let size_row = size_row(
            t,
            &size_label,
            &t!(
                "settings-text-size-detail",
                size = super::text_size::size_name(size).to_lowercase()
            ),
            div()
                .id("settings-text-size-keys")
                // A slider for a screen reader: the size by name, and its place among them.
                .role(Role::Slider)
                .aria_label(size_label.clone())
                .aria_value(super::text_size::size_name(size))
                .aria_numeric_value(size.index() as f64)
                .aria_min_numeric_value(0.)
                .aria_max_numeric_value((TextSize::ALL.len() - 1) as f64)
                .aria_numeric_value_step(1.)
                .on_a11y_action(gpui::AccessibleAction::Increment, move |_, _, cx| {
                    resize(&bigger, 1, cx)
                })
                .on_a11y_action(gpui::AccessibleAction::Decrement, move |_, _, cx| {
                    resize(&smaller, -1, cx)
                })
                // One stop for the slider: ← and → a size smaller or bigger.
                .stop(self.stops.get("settings-text-size", cx), t)
                .key_context("SettingsChoice")
                .on_action(cx.listener(move |this, _: &OptionPrev, _, cx| {
                    this.owner
                        .update(cx, |n, cx| n.set_text_size(size.step(-1), cx));
                    cx.notify();
                }))
                .on_action(cx.listener(move |this, _: &OptionNext, _, cx| {
                    this.owner
                        .update(cx, |n, cx| n.set_text_size(size.step(1), cx));
                    cx.notify();
                }))
                // As wide as it was, or the card's width when that is less (a large
                // interface size).
                .w_full()
                .max_w(dp(220.))
                .child(super::text_size::slider(
                    t,
                    "settings-text-size",
                    size,
                    &self.text_slider,
                    cx,
                    |this: &mut Self, size: TextSize, cx| {
                        this.owner.update(cx, |n, cx| n.set_text_size(size, cx));
                        cx.notify();
                    },
                )),
        );
        // Every size on every screen: past what the main window fits, its panes give way.
        let steps = crate::ui::ZOOM_STEPS;
        let labels: Vec<String> = steps.iter().map(|s| format!("{s}%")).collect();
        let zoom_setting = setting!(
            Appearance,
            "interface-size",
            "settings-interface-size",
            "settings-interface-size-detail",
            keywords = ["zoom", "scale"]
        );
        let zoom_row = self.setting_row(t, zoom_setting, |id| {
            self.choice_with(
                t,
                id,
                &zoom_setting.label(),
                &labels.iter().map(String::as_str).collect::<Vec<_>>(),
                steps.iter().position(|s| *s == zoom).unwrap_or(1),
                cx,
                move |this, i, cx| {
                    this.owner
                        .update(cx, |n, cx| n.set_interface_zoom(steps[i], cx));
                },
            )
        });
        let order_row = self.toggle(
            t,
            setting!(
                Appearance,
                "newest-first",
                "settings-newest-first",
                "settings-newest-first-detail"
            ),
            newest_first,
            cx,
            |n| n.settings.newest_first = !n.settings.newest_first,
        );
        let pick_look = |change: fn(&mut ListLook, usize)| {
            move |this: &mut Self, i: usize, cx: &mut Context<Self>| {
                let mut next = look;
                change(&mut next, i);
                this.owner.update(cx, |n, cx| n.set_look(next, cx));
            }
        };
        // Each picture shows the other settings as they are: the pane's at the density
        // chosen, the density's in the pane chosen, and so on.
        let pane = |no_split: bool, density: Density| {
            window_picture(
                t,
                ListLook {
                    no_split,
                    density,
                    ..look
                },
            )
        };
        let inbox = |starred_first: bool| {
            window_picture(
                t,
                ListLook {
                    starred_first,
                    ..look
                },
            )
        };
        let inbox_tiles = self.picture_tiles(
            t,
            "inbox-type",
            vec![
                (t!("settings-inbox-default"), inbox(false)),
                (t!("settings-inbox-starred-first"), inbox(true)),
            ],
            usize::from(look.starred_first),
            cx,
            pick_look(|look, i| look.starred_first = i == 1),
        );
        let pane_tiles = self.picture_tiles(
            t,
            "reading-pane",
            vec![
                (t!("settings-pane-right"), pane(false, look.density)),
                (t!("settings-pane-no-split"), pane(true, look.density)),
            ],
            usize::from(look.no_split),
            cx,
            pick_look(|look, i| look.no_split = i == 1),
        );
        let density_tiles = self.picture_tiles(
            t,
            "density",
            vec![
                (
                    t!("settings-density-default"),
                    pane(look.no_split, Density::Default),
                ),
                (
                    t!("settings-density-comfortable"),
                    pane(look.no_split, Density::Comfortable),
                ),
                (
                    t!("settings-density-compact"),
                    pane(look.no_split, Density::Compact),
                ),
            ],
            Density::ALL
                .iter()
                .position(|d| *d == look.density)
                .unwrap_or(0),
            cx,
            pick_look(|look, i| look.density = Density::ALL[i]),
        );
        let separated = |separation: Separation| window_picture(t, ListLook { separation, ..look });
        let separation_tiles = self.picture_tiles(
            t,
            "separation",
            vec![
                (t!("settings-separation-none"), separated(Separation::None)),
                (
                    t!("settings-separation-lines"),
                    separated(Separation::Lines),
                ),
                (
                    t!("settings-separation-stripes"),
                    separated(Separation::Stripes),
                ),
            ],
            Separation::ALL
                .iter()
                .position(|s| *s == look.separation)
                .unwrap_or(0),
            cx,
            pick_look(|look, i| look.separation = Separation::ALL[i]),
        );
        let zero_tiles = self.picture_tiles(
            t,
            "inbox-zero",
            vec![
                (
                    t!("settings-inbox-zero-daylight"),
                    zero_picture(ZeroLook::Daylight),
                ),
                (
                    t!("settings-inbox-zero-classic"),
                    zero_picture(ZeroLook::Classic),
                ),
            ],
            ZeroLook::ALL
                .iter()
                .position(|z| *z == look.zero)
                .unwrap_or(0),
            cx,
            pick_look(|look, i| look.zero = ZeroLook::ALL[i]),
        );
        // On one line, the subject has no line of its own to take.
        let lines_row = (look.density == Density::Default || !look.no_split).then(|| {
            self.toggle(
                t,
                setting!(
                    Appearance,
                    "subject-own-line",
                    "settings-subject-own-line",
                    "settings-subject-own-line-detail",
                    target_id = |_| ("density", 0usize).into()
                ),
                subject_own_line,
                cx,
                |n| n.settings.subject_own_line = !n.settings.subject_own_line,
            )
        });
        // Two lines take the room of one only at the default density, under a subject on its
        // own line (`RowText::with_two_line_preview`).
        let preview_row = (look.density == Density::Default && subject_own_line).then(|| {
            self.look_toggle(
                t,
                setting!(
                    Appearance,
                    "two-line-preview",
                    "settings-two-line-preview",
                    "settings-two-line-preview-detail",
                    keywords = ["two-line"],
                    target_id = |_| ("density", 0usize).into()
                ),
                look.two_line_preview,
                cx,
                |look| look.two_line_preview = !look.two_line_preview,
            )
        });
        let unread_row = self.look_toggle(
            t,
            setting!(
                Appearance,
                "unread-stand-out",
                "settings-unread-stand-out",
                "settings-unread-stand-out-detail"
            ),
            look.unread_stand_out,
            cx,
            |look| look.unread_stand_out = !look.unread_stand_out,
        );
        // Only a list of several accounts has rows to tell apart.
        let account_colors = setting!(
            Appearance,
            "account-colors",
            "settings-account-colors",
            "settings-account-colors-detail",
            available = |n| n.settings.on_accounts().count() > 1,
        );
        let account_colors_row = account_colors.is_available(self.owner.read(cx)).then(|| {
            self.look_toggle(t, account_colors, look.account_colors, cx, |look| {
                look.account_colors = !look.account_colors
            })
        });
        // The mail list is listed again the other way at once (`Nimbra::set_conversations`).
        let conversations_row = self.setting_row(
            t,
            setting!(
                Appearance,
                "conversations",
                "settings-conversations",
                "settings-conversations-detail",
                keywords = ["threads", "threading"]
            ),
            |id| {
                switch(t, id, conversations)
                    .stop(self.stops.get(id, cx).round(10.5), t)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.owner
                            .update(cx, |n, cx| n.set_conversations(!conversations, cx));
                    }))
            },
        );
        // The system's text size (Windows' Text size, GNOME's Large Text) times Interface
        // size, or Interface size alone (`display_prefs.rs`). A Mac has no text size to read.
        let display = crate::display_prefs::current();
        let follow_setting = setting!(
            Appearance,
            "follow-text-size",
            "settings-follow-text-size",
            "settings-follow-text-size-detail",
            keywords = ["zoom", "scale", "accessibility", "large text"],
            available = |_| !cfg!(target_os = "macos")
        );
        let follow_row = (!cfg!(target_os = "macos")).then(|| {
            self.setting_row(t, follow_setting, |id| {
                switch(t, id, display.follow_text_size)
                    .stop(self.stops.get(id, cx).tab_stop(true).round(10.5), t)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let prefs = crate::display_prefs::DisplayPrefs {
                            follow_text_size: !display.follow_text_size,
                            ..display
                        };
                        this.owner
                            .update(cx, |n, cx| n.set_display_prefs(prefs, cx));
                        cx.notify();
                    }))
            })
        });
        // As the system asks (macOS Increase Contrast, a Windows contrast theme, a Linux
        // desktop's high contrast), or always increased where the desktop has no such
        // setting.
        let contrast_setting = setting!(
            Appearance,
            "contrast",
            "settings-contrast",
            "settings-contrast-detail",
            keywords = ["contrast", "accessibility", "high contrast"]
        );
        let contrasts = [
            crate::display_prefs::Contrast::System,
            crate::display_prefs::Contrast::Increased,
        ];
        let contrast_row = self.setting_row(t, contrast_setting, |id| {
            self.choice_with(
                t,
                id,
                &contrast_setting.label(),
                &[
                    t!("settings-contrast-system").as_ref(),
                    t!("settings-contrast-increased").as_ref(),
                ],
                contrasts
                    .iter()
                    .position(|c| *c == display.contrast)
                    .unwrap_or(0),
                cx,
                move |this, i, cx| {
                    let prefs = crate::display_prefs::DisplayPrefs {
                        contrast: contrasts[i],
                        ..display
                    };
                    this.owner
                        .update(cx, |n, cx| n.set_display_prefs(prefs, cx));
                    cx.notify();
                },
            )
        });
        // Every window draws them, or not, from its next frame (`scrollbars.rs`).
        let scrollbars = crate::scrollbars::shown();
        let scrollbars_row = self.setting_row(
            t,
            setting!(
                Appearance,
                "scrollbars",
                "settings-scrollbars",
                "settings-scrollbars-detail",
                keywords = ["scrollbars"]
            ),
            |id| {
                switch(t, id, scrollbars)
                    .stop(self.stops.get(id, cx).round(10.5), t)
                    .on_click(cx.listener(move |_, _, _, cx| {
                        crate::scrollbars::set_shown(!scrollbars);
                        cx.refresh_windows();
                    }))
            },
        );
        // Under the theme, as part of how the dark one looks: light emails darkened with it
        // (`dark_mail.js`, on every platform), or left as their senders made them.
        let dark_emails_row = self.toggle(
            t,
            setting!(
                Appearance,
                "dark-emails",
                "settings-dark-emails",
                "settings-dark-emails-detail",
                keywords = ["dark mode"]
            ),
            dark_emails,
            cx,
            |n| {
                n.settings.dark_emails = !n.settings.dark_emails;
            },
        );
        let row_buttons = self.row_buttons(t, cx);
        let pictures = self.profile_pictures(t, cx);
        // Only the Mac's Dock takes another icon from a running app: Windows' shortcuts and a
        // Linux desktop's dock read the installed program's own.
        let icons = cfg!(target_os = "macos").then(|| {
            group(
                t,
                Some(
                    &setting!(
                        Appearance,
                        "app-icon",
                        "settings-app-icon",
                        keywords = ["dock"],
                        target_id = |_| ("app-icon", 0usize).into(),
                        available = |_| cfg!(target_os = "macos")
                    )
                    .label(),
                ),
                vec![self.app_icons(t, cx)],
            )
        });
        [
            group(
                t,
                Some(
                    &setting!(
                        Appearance,
                        "theme-tile",
                        "settings-theme",
                        keywords = ["light", "dark", "system", "mode"],
                        target_id = |_| ("theme-tile", 0usize).into()
                    )
                    .label(),
                ),
                vec![tiles, dark_emails_row],
            ),
            group(
                t,
                Some(
                    &setting!(
                        Appearance,
                        "colors-tile",
                        "settings-colors",
                        keywords = [
                            "custom",
                            "palette",
                            "colours",
                            "accent",
                            "hex",
                            "nord",
                            "jetbrains",
                            "mono",
                            "meridian"
                        ],
                        target_id = |_| ("colors-tile", 0usize).into()
                    )
                    .label(),
                ),
                std::iter::once(colors_tiles)
                    .chain(
                        (colors == Colors::Custom)
                            .then(|| self.custom_editor(t, cx))
                            .into_iter()
                            .flatten(),
                    )
                    .collect(),
            ),
            group(
                t,
                None,
                std::iter::once(zoom_row)
                    .chain(follow_row)
                    .chain([size_row, contrast_row, scrollbars_row])
                    .collect(),
            ),
        ]
        .into_iter()
        .chain(icons)
        .chain([
            group(
                t,
                Some(
                    &setting!(
                        Appearance,
                        "inbox-type",
                        "settings-inbox-type",
                        keywords = ["starred first"],
                        target_id = |_| ("inbox-type", 0usize).into()
                    )
                    .label(),
                ),
                vec![inbox_tiles],
            ),
            group(
                t,
                Some(
                    &setting!(
                        Appearance,
                        "reading-pane",
                        "settings-reading-pane",
                        keywords = ["split", "layout", "right"],
                        target_id = |_| ("reading-pane", 0usize).into()
                    )
                    .label(),
                ),
                vec![pane_tiles],
            ),
            group(
                t,
                Some(
                    &setting!(
                        Appearance,
                        "density",
                        "settings-density",
                        keywords = ["compact", "comfortable", "spacing"],
                        target_id = |_| ("density", 0usize).into()
                    )
                    .label(),
                ),
                vec![density_tiles],
            ),
            group(
                t,
                Some(
                    &setting!(
                        Appearance,
                        "separation",
                        "settings-separation",
                        keywords = ["lines", "stripes", "separator"],
                        target_id = |_| ("separation", 0usize).into()
                    )
                    .label(),
                ),
                vec![separation_tiles],
            ),
            group(
                t,
                None,
                lines_row
                    .into_iter()
                    .chain(preview_row)
                    .chain([unread_row])
                    .chain(account_colors_row)
                    .chain([order_row, conversations_row])
                    .collect(),
            ),
            group(
                t,
                Some(
                    &setting!(
                        Appearance,
                        "inbox-zero",
                        "settings-inbox-zero",
                        keywords = ["classic", "sun", "moon"],
                        target_id = |_| ("inbox-zero", 0usize).into()
                    )
                    .label(),
                ),
                vec![zero_tiles],
            ),
            self.setting_group(
                t,
                setting!(
                    Appearance,
                    "row-buttons",
                    "settings-row-buttons",
                    keywords = ["actions", "hover"]
                ),
                group(t, None, row_buttons),
                cx,
            ),
            self.setting_group(
                t,
                setting!(
                    Appearance,
                    "profile-pictures",
                    "settings-pictures",
                    keywords = ["avatars", "sender", "photos", "logos"]
                ),
                group_divided(t, None, pictures),
                cx,
            ),
        ])
        .chain(self.sidebar_groups(t, cx))
        .collect()
    }

    /// Settings › Appearance › Sidebar: each mailbox of the Split Inbox and Mailbox
    /// sections, shown or hidden (as its right-click does), and whether a section ends with
    /// its "4 hidden" row. The inbox can only go while the accounts lead to it.
    fn sidebar_groups(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        /// The switches' ids, one per mailbox (ids are static).
        const IDS: [&str; 24] = [
            "sidebar-show-0",
            "sidebar-show-1",
            "sidebar-show-2",
            "sidebar-show-3",
            "sidebar-show-4",
            "sidebar-show-5",
            "sidebar-show-6",
            "sidebar-show-7",
            "sidebar-show-8",
            "sidebar-show-9",
            "sidebar-show-10",
            "sidebar-show-11",
            "sidebar-show-12",
            "sidebar-show-13",
            "sidebar-show-14",
            "sidebar-show-15",
            "sidebar-show-16",
            "sidebar-show-17",
            "sidebar-show-18",
            "sidebar-show-19",
            "sidebar-show-20",
            "sidebar-show-21",
            "sidebar-show-22",
            "sidebar-show-23",
        ];
        let (entries, hidden_row) = {
            let owner = self.owner.read(cx);
            let bar = owner.sidebar_now();
            let entries: Vec<(View, SharedString, bool, bool)> = ["split", "mailbox"]
                .into_iter()
                .flat_map(|section| bar.all_views(section))
                .map(|view| {
                    (
                        view,
                        owner.title(view),
                        !bar.is_hidden(view),
                        bar.can_hide(view),
                    )
                })
                .collect();
            (entries, owner.sidebar_prefs.hidden_row)
        };
        let mut rows = Vec::new();
        for (index, (view, title, shown, can)) in entries.into_iter().enumerate() {
            let Some(id) = IDS.get(index).copied() else {
                break;
            };
            if !can {
                // The only way to the inbox (one account): on, and not to be turned off.
                rows.push(row(
                    t,
                    &title,
                    &t!("settings-sidebar-inbox-stays"),
                    still_switch(t, true)
                        .id(id)
                        .role(Role::Switch)
                        .aria_toggled(gpui::Toggled::True)
                        .spoken(title.clone(), t!("settings-sidebar-inbox-stays"))
                        .aria_disabled(true)
                        .opacity(0.4),
                ));
                continue;
            }
            rows.push(row(
                t,
                &title,
                "",
                self.toggle_control(t, id, shown, cx, move |n| {
                    let hidden = n.sidebar_now().is_hidden(view);
                    n.mark_hidden(view, !hidden);
                })
                .spoken(title.clone(), ""),
            ));
        }
        let row_switch = self.toggle(
            t,
            setting!(
                Appearance,
                "sidebar-hidden-row",
                "settings-sidebar-hidden-row",
                "settings-sidebar-hidden-row-detail"
            ),
            hidden_row,
            cx,
            |n| {
                let mut prefs = n.sidebar_prefs;
                prefs.hidden_row = !prefs.hidden_row;
                n.sidebar_prefs = prefs;
                crate::sidebar_prefs::save(prefs);
            },
        );
        vec![
            self.setting_group(
                t,
                setting!(
                    Appearance,
                    "sidebar-mailboxes",
                    "settings-sidebar",
                    keywords = ["mailboxes", "folders", "hide", "show", "split inbox"]
                ),
                group(t, None, rows),
                cx,
            ),
            group(t, None, vec![row_switch]),
        ]
    }

    /// The buttons a row in the list shows under the pointer, each on or off. Once
    /// `MAX_ROW_BUTTONS` are on, the others are inert until one is turned off.
    fn row_buttons(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        use nimbra_core::settings::{MAX_ROW_BUTTONS, RowButton};
        let shown = self.owner.read(cx).settings.row_buttons.clone();
        let full = shown.len() >= MAX_ROW_BUTTONS;
        RowButton::ALL
            .into_iter()
            .map(|button| {
                let setting = match button {
                    RowButton::Done => setting!(Appearance, "row-done", "settings-row-button-done"),
                    RowButton::Snooze => {
                        setting!(Appearance, "row-snooze", "settings-row-button-snooze")
                    }
                    RowButton::Remind => {
                        setting!(Appearance, "row-remind", "settings-row-button-remind")
                    }
                    RowButton::Read => setting!(Appearance, "row-read", "settings-row-button-read"),
                    RowButton::Star => setting!(Appearance, "row-star", "settings-row-button-star"),
                    RowButton::Trash => {
                        setting!(Appearance, "row-trash", "settings-row-button-trash")
                    }
                    RowButton::Spam => setting!(Appearance, "row-spam", "settings-row-button-spam"),
                };
                let on = shown.contains(&button);
                self.setting_row(t, setting, |id| {
                    if on || !full {
                        self.toggle_control(t, id, on, cx, move |n| {
                            n.settings.set_row_button(button, !on);
                        })
                    } else {
                        self.disabled_toggle(t, id, false, cx)
                    }
                })
            })
            .collect()
    }

    /// Appearance › Colors with Custom picked: a preset to start from, light or dark, the
    /// eight colours beside a picture of them, and the hex of the one picked with others
    /// to choose from. Each change shows at once, everywhere.
    fn custom_editor(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let dark = self.custom_dark.unwrap_or(t.dark);
        let custom = self
            .owner
            .read(cx)
            .settings
            .custom_colors
            .clone()
            .unwrap_or_default();
        let side = if dark { &custom.dark } else { &custom.light };
        let hexes = crate::theme::custom_hexes(side, dark);
        let role = self.custom_role.min(crate::theme::CUSTOM_ROLES - 1);
        // The field follows the colour picked, unless it is what was typed.
        if self.custom_hex_for.map(|(d, r, _)| (d, r)) != Some((dark, role)) {
            self.custom_hex_for = Some((dark, role, hexes[role]));
            let text = format!("#{:06x}", hexes[role]);
            self.custom_hex
                .update(cx, |input, cx| input.set(text, usize::MAX, cx));
        }
        const PRESETS: [Colors; 6] = [
            Colors::Nimbra,
            Colors::Mono,
            Colors::One,
            Colors::Nord,
            Colors::JetBrains,
            Colors::Meridian,
        ];
        let names: Vec<SharedString> = std::iter::once(t!("settings-custom-start-pick"))
            .chain(PRESETS.iter().map(|c| colors_name(*c)))
            .collect();
        let names: Vec<&str> = names.iter().map(|n| n.as_ref()).collect();
        let start = self.setting_row(
            t,
            setting!(
                Appearance,
                "custom-start",
                "settings-custom-start",
                "settings-custom-start-detail",
                keywords = ["preset"],
                target_id = |_| ("colors-tile", 0usize).into()
            ),
            |id| {
                self.choice_list(t, id, &names, 0, cx, |this, i, cx| {
                    if let Some(preset) = i.checked_sub(1).and_then(|i| PRESETS.get(i)) {
                        this.custom_hex_for = None;
                        this.owner
                            .update(cx, |n, cx| n.start_custom_from(*preset, cx));
                    }
                })
            },
        );
        let light = t!("settings-theme-light");
        let dark_name = t!("settings-theme-dark");
        let editing_name = setting!(
            Appearance,
            "custom-editing",
            "settings-custom-editing",
            "settings-custom-editing-detail",
            keywords = ["custom colors"],
            target_id = |_| ("colors-tile", 0usize).into()
        );
        let editing = row(
            t,
            &editing_name.label(),
            &editing_name.detail(),
            self.choice_with(
                t,
                editing_name.id,
                &editing_name.label(),
                &[light.as_ref(), dark_name.as_ref()],
                dark as usize,
                cx,
                |this, i, cx| {
                    this.custom_dark = Some(i == 1);
                    cx.notify();
                },
            ),
        );
        let in_color = t!("settings-custom-icons-color");
        let one_color = t!("settings-custom-icons-plain");
        let icons_name = setting!(
            Appearance,
            "custom-icons",
            "settings-custom-icons",
            "settings-custom-icons-detail",
            keywords = ["custom colors"],
            target_id = |_| ("colors-tile", 0usize).into()
        );
        let icons = row(
            t,
            &icons_name.label(),
            &icons_name.detail(),
            self.choice_with(
                t,
                icons_name.id,
                &icons_name.label(),
                &[in_color.as_ref(), one_color.as_ref()],
                side.sidebar_icons_plain as usize,
                cx,
                move |this, i, cx| {
                    this.owner
                        .update(cx, |n, cx| n.set_custom_icons_plain(dark, i == 1, cx));
                },
            ),
        );
        let role_names = custom_role_names();
        let chips = div().w_full().flex().flex_wrap().gap(dp(6.)).children(
            role_names.iter().enumerate().map(|(i, name)| {
                let on = i == role;
                div()
                    .id(("custom-role", i))
                    // Which colour the field below changes: one of a radio group.
                    .role(Role::RadioButton)
                    .aria_label(name.clone())
                    .when_speaking(|d| d.aria_value(format!("#{:06x}", hexes[i])))
                    .aria_toggled(on.into())
                    .aria_selected(on)
                    .aria_position_in_set(i + 1)
                    .aria_size_of_set(role_names.len())
                    .stop(self.stops.get(("custom-role", i), cx), t)
                    .flex()
                    .items_center()
                    .gap(dp(7.))
                    .w(dp(150.))
                    .px(dp(8.))
                    .py(dp(6.))
                    .rounded(dp(8.))
                    .border_1()
                    .border_color(if on { t.violet } else { t.border })
                    .when(on, |d| d.bg(t.hover))
                    .cursor_pointer()
                    .hover(|s| s.border_color(t.border_strong))
                    .child(
                        div()
                            .flex_none()
                            .size(dp(18.))
                            .rounded_full()
                            .border_1()
                            .border_color(t.border_strong)
                            .bg(crate::theme::c(hexes[i], 1.)),
                    )
                    .child(
                        div()
                            .whitespace_nowrap()
                            .text_color(if on { t.text } else { t.text2 })
                            .child(name.clone()),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.custom_role = i;
                        cx.notify();
                    }))
            }),
        );
        let th = Theme::of_colors(Colors::Custom, dark);
        // Beside two columns of the colours where they fit (as in Settings' first size),
        // else above them.
        let mut preview = div().flex_1().min_w(dp(180.)).max_w(dp(280.));
        preview.style().aspect_ratio = Some(240. / 164.);
        let pictured = div()
            .w_full()
            .flex()
            .flex_wrap()
            .items_start()
            .gap(dp(16.))
            .p(dp(16.))
            .child(
                preview
                    .flex()
                    .rounded(dp(10.))
                    .border_1()
                    .border_color(t.border)
                    .child(custom_preview(&th, (hexes[4], hexes[5]))),
            )
            .child(div().flex_none().w(dp(2. * 150. + 6.)).child(chips));
        // Others to choose from: each preset's for this colour, then the label colours.
        let mut offered: Vec<u32> = PRESETS
            .iter()
            .map(|p| crate::theme::preset_hexes(*p, dark)[role])
            .chain(
                nimbra_core::label_colors::PALETTE
                    .iter()
                    .filter_map(|(_, hex)| {
                        u32::from_str_radix(hex.trim_start_matches('#'), 16).ok()
                    }),
            )
            .collect();
        let mut seen = std::collections::HashSet::new();
        offered.retain(|hex| seen.insert(*hex));
        let dots =
            div()
                .flex()
                .flex_wrap()
                .gap(dp(5.))
                .children(offered.into_iter().enumerate().map(|(n, hex)| {
                    div()
                        .id(("custom-offer", n))
                        // A colour to use, by its hex.
                        .role(Role::Button)
                        .when_speaking(|d| d.aria_label(format!("#{hex:06x}")))
                        .aria_selected(hex == hexes[role])
                        .size(dp(20.))
                        .rounded_full()
                        .border_1()
                        .border_color(if hex == hexes[role] { t.text } else { t.border })
                        .bg(crate::theme::c(hex, 1.))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.custom_hex_for = None;
                            this.owner
                                .update(cx, |n, cx| n.set_custom_color(dark, role, hex, cx));
                        }))
                }));
        let readable = contrast(hexes[1], hexes[0]).min(contrast(hexes[3], hexes[2])) >= 4.5;
        let focus = self.custom_hex.read(cx).focus_handle(cx);
        let role_name = role_names[role].clone();
        self.custom_hex
            .update(cx, |input, _| input.set_label(role_name));
        let field = div()
            .relative()
            .flex()
            .items_center()
            .w(dp(110.))
            .h(dp(34.))
            .px(dp(12.))
            .rounded(dp(9.))
            .bg(t.hover)
            .border_1()
            .border_color(t.border)
            .font_family(crate::theme::MONO)
            .child(div().w_full().child(self.custom_hex.clone()))
            .child(self.stops.reveal_for(&focus, 9., t));
        let hex_row = div()
            .flex()
            .flex_col()
            .child(row_with(
                t,
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .child(role_names[role].clone())
                    .into_any_element(),
                &t!("settings-custom-hex-detail"),
                field,
            ))
            .child(div().px(dp(16.)).pb(dp(16.)).child(dots))
            .when(!readable, |d| {
                d.child(
                    div()
                        .px(dp(16.))
                        .pb(dp(16.))
                        .flex()
                        .items_center()
                        .gap(dp(6.))
                        .text_color(t.error)
                        .id("custom-low-contrast")
                        .role(Role::Status)
                        .aria_live(gpui::Live::Polite)
                        .aria_label(t!("settings-custom-low-contrast"))
                        .child(icon("alert", 13., t.rose))
                        .child(t!("settings-custom-low-contrast")),
                )
            });
        vec![
            start,
            editing,
            pictured.into_any_element(),
            hex_row.into_any_element(),
            icons,
        ]
    }

    /// A whole `#rrggbb` typed in the custom colour's field shows at once.
    fn custom_hex_changed(&mut self, cx: &mut Context<Self>) {
        let Some((dark, role, shown)) = self.custom_hex_for else {
            return;
        };
        let text = self.custom_hex.read(cx).text();
        let Some(hex) = text
            .trim()
            .trim_start_matches('#')
            .get(..)
            .filter(|h| h.len() == 6)
            .and_then(|h| u32::from_str_radix(h, 16).ok())
        else {
            return;
        };
        if hex == shown {
            return;
        }
        self.custom_hex_for = Some((dark, role, hex));
        self.owner
            .update(cx, |n, cx| n.set_custom_color(dark, role, hex, cx));
    }

    /// Choices shown as small pictures of what each looks like (Settings › Appearance), an
    /// equal share of the row each, keeping their shape as the window grows or shrinks; the
    /// one picked is ringed. `pick` receives the index chosen.
    #[allow(clippy::too_many_arguments)]
    fn picture_tiles(
        &self,
        t: &Theme,
        id: &'static str,
        options: Vec<(SharedString, Div)>,
        selected: usize,
        cx: &mut Context<Self>,
        pick: impl Fn(&mut Self, usize, &mut Context<Self>) + Clone + 'static,
    ) -> AnyElement {
        const GAP: f32 = 16.;
        // The picture's corners, and the focus ring's round the whole tile.
        const TILE_RADIUS: f32 = 10.;
        // The room over and under a picture's name.
        const LABEL_ROOM: f32 = 6.;
        // As many to a row as leaves room for the longest name, the rows even; a short row
        // keeps the others' widths, with empty room at its end.
        let least = options
            .iter()
            .map(|(label, _)| label_width(cx, label, 13.).ceil() + 8.)
            .fold(56., f32::max);
        let count = options.len();
        let per_row = per_row(count, self.room, GAP, least);
        let mut tiles: Vec<AnyElement> = options
            .into_iter()
            .enumerate()
            .map(|(i, (label, picture))| {
                let on = i == selected;
                let pick = pick.clone();
                let mut preview = div();
                preview.style().aspect_ratio = Some(150. / 92.);
                div()
                    .id((id, i))
                    // A radio button for a screen reader, named as its picture is.
                    .role(Role::RadioButton)
                    .aria_label(label.clone())
                    .aria_toggled(on.into())
                    .aria_selected(on)
                    .aria_position_in_set(i + 1)
                    .aria_size_of_set(count)
                    // The ring's corners are the picture's, so the two meet as one band.
                    .stop(
                        self.stops.get((id, i), cx).round(TILE_RADIUS).overlap(1.),
                        t,
                    )
                    .flex_1()
                    .min_w(dp(0.))
                    .flex()
                    .flex_col()
                    .gap(dp(LABEL_ROOM))
                    .cursor_pointer()
                    .child(
                        preview
                            .flex()
                            .w_full()
                            .rounded(dp(TILE_RADIUS))
                            .overflow_hidden()
                            .border_2()
                            .border_color(if on { t.violet } else { t.border })
                            .child(picture),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_center()
                            // As much room under the name as over it: centred in the ring.
                            .pb(dp(LABEL_ROOM))
                            .whitespace_nowrap()
                            .text_color(if on { t.text } else { t.text2 })
                            .when(on, |d| d.font_weight(FontWeight::MEDIUM))
                            .child(label),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| pick(this, i, cx)))
                    .into_any_element()
            })
            .collect();
        let mut rows = Vec::new();
        while !tiles.is_empty() {
            let rest = tiles.split_off(per_row.min(tiles.len()));
            let mut row = std::mem::replace(&mut tiles, rest);
            while row.len() < per_row {
                row.push(div().flex_1().into_any_element());
            }
            rows.push(div().flex().gap(dp(GAP)).children(row));
        }
        let (name, detail) = choice_words(id, "");
        div()
            .id((id, usize::MAX))
            .role(Role::RadioGroup)
            .spoken(name, detail)
            .flex()
            .flex_col()
            .gap(dp(GAP))
            .p(dp(16.))
            .children(rows)
            .into_any_element()
    }

    /// Settings › Appearance › App Icon: the icons to pick from, six to a row where they fit
    /// (fewer, in even rows, where they don't), the one in the Dock ringed. A pick shows in the Dock at once (`app_icon::choose`).
    fn app_icons(&mut self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let current = crate::app_icon::current();
        // A tile's width: a card row's room (`self.room`, the grid has a row's padding),
        // shared by as many as leaves each its ringed icon and, where it can, its longest
        // name. The name gets it as a definite width, which GPUI's truncating needs (it
        // keeps the size a line first measured at).
        const GAP: f32 = 12.;
        let ring = crate::app_icon::THUMB + 2. * 2. + 2. * 2.;
        let longest = crate::app_icon::CHOICES
            .iter()
            .map(|c| {
                let name = crate::i18n::lookup(&format!("settings-app-icon-{}", c.key), None);
                label_width(cx, &name, 12.).ceil() + 4.
            })
            .fold(0., f32::max);
        let count = crate::app_icon::CHOICES.len();
        let mut per = per_row(count, self.room, GAP, ring.max(longest));
        // No room for the names at any count: the most that keep the icons whole.
        if (self.room - GAP * (per - 1) as f32) / (per as f32) < longest {
            per = per_row(count, self.room, GAP, ring);
        }
        let name_width = ((self.room - GAP * (per - 1) as f32) / per as f32).max(24.);
        // The thumbnails are made at the pixels they take, so none is drawn scaled.
        let pixels = (crate::app_icon::THUMB * crate::ui::zoom() * self.scale).round() as u32;
        let missing = crate::app_icon::CHOICES
            .iter()
            .any(|c| c.thumbnail(pixels).is_none());
        if missing && self.thumbs_making != Some(pixels) {
            self.thumbs_making = Some(pixels);
            cx.spawn(async move |this, cx| {
                cx.background_spawn(async move { crate::app_icon::make_thumbnails(pixels) })
                    .await;
                this.update(cx, |_, cx| cx.notify()).ok();
            })
            .detach();
        }
        let mut tile = |at: usize, choice: &'static crate::app_icon::Choice| {
            let on = choice.key == current;
            // Its room stays empty for the moment its thumbnail is being made.
            let picture = match choice.thumbnail(pixels) {
                Some(thumb) => gpui::img(thumb)
                    .size(dp(crate::app_icon::THUMB))
                    .into_any_element(),
                None => div().size(dp(crate::app_icon::THUMB)).into_any_element(),
            };
            let hover = t.hover;
            div()
                .id(("app-icon", at))
                // One of a radio group, named as its name under it.
                .role(Role::RadioButton)
                .aria_label(crate::i18n::lookup(
                    &format!("settings-app-icon-{}", choice.key),
                    None,
                ))
                .aria_toggled(on.into())
                .aria_selected(on)
                .aria_position_in_set(at + 1)
                .aria_size_of_set(count)
                .stop(self.stops.get(("app-icon", at), cx), t)
                // A fixed width, so a short last row lines up with the full ones.
                .flex_none()
                .w(dp(name_width))
                .flex()
                .flex_col()
                .items_center()
                .gap(dp(6.))
                .cursor_pointer()
                .child(
                    div()
                        .flex_none()
                        .p(dp(2.))
                        .rounded(dp(16.))
                        .border_2()
                        .border_color(if on {
                            t.violet
                        } else {
                            gpui::transparent_black()
                        })
                        .when(!on, |d| d.hover(move |s| s.bg(hover)))
                        .child(picture),
                )
                // One line, whatever the width: a name that does not fit ends in "…".
                .child(
                    div()
                        .w(dp(name_width))
                        .truncate()
                        .text_center()
                        .text_size(dp(12.))
                        .text_color(if on { t.text } else { t.text2 })
                        .when(on, |d| d.font_weight(FontWeight::MEDIUM))
                        .child(crate::i18n::lookup(
                            &format!("settings-app-icon-{}", choice.key),
                            None,
                        )),
                )
                .on_click(cx.listener(move |_, _, _, cx| {
                    crate::app_icon::choose(choice.key);
                    cx.notify();
                }))
        };
        let choices = &crate::app_icon::CHOICES;
        div()
            .flex()
            .flex_col()
            .gap(dp(14.))
            .p(dp(16.))
            .children(choices.chunks(per).enumerate().map(|(r, chunk)| {
                div().flex().gap(dp(GAP)).children(
                    chunk
                        .iter()
                        .enumerate()
                        .map(|(i, choice)| tile(r * per + i, choice)),
                )
            }))
            .child(spoken_text(
                "app-icon-detail",
                t!("settings-app-icon-detail"),
                meta(t!("settings-app-icon-detail").to_string(), t.text3),
            ))
            .into_any_element()
    }

    /// Settings › Privacy & Security › Contacts: Apple Contacts, off until turned on (turning
    /// it on asks macOS for access the first time). The row says what it does or how many
    /// contacts are kept; what went wrong shows in full sentences in a callout under the card,
    /// with the way to put it right. Restricted (or not available, as in a build without
    /// the entitlement), the switch can do nothing, so the row is greyed out and takes no
    /// clicks. Refused, the row stays as it is: the switch can still go off, but not on
    /// (the callout's Open System Settings is the way to allow it).
    fn apple_contacts(&self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        use super::apple_contacts::Fix;
        let about = super::apple_contacts::about();
        let state = self.owner.read(cx).apple.row();
        let disabled = !state.available;
        // Refused and off, a click could only ask again for what macOS was told no.
        let inert = disabled || (state.refused && !state.on);
        let problem = state.problem || !state.available;
        let detail = if problem {
            about.as_ref()
        } else {
            state.detail.as_str()
        };
        let control = switch(t, "apple-contacts-switch", state.on)
            .described(detail.to_string())
            .stop(self.stops.get("apple-contacts-switch", cx).round(10.5), t)
            .when(inert, |d| d.aria_disabled(true).cursor_default())
            .when(!inert, |d| {
                let on = !state.on;
                d.on_click(cx.listener(move |this, _, _, cx| {
                    this.owner
                        .update(cx, |n, cx| n.set_apple_contacts_on(on, cx));
                }))
            });
        let label = div()
            .font_weight(FontWeight::MEDIUM)
            .child(
                setting!(
                    Privacy,
                    "apple-contacts-switch",
                    "settings-apple-contacts",
                    available = |_| super::apple_contacts::ON_THIS_SYSTEM
                )
                .label(),
            )
            .into_any_element();
        let card = div()
            .when(disabled, |d| {
                d.opacity(crate::theme::DISABLED).cursor_default()
            })
            .child(row_with(t, label, detail, control))
            .into_any_element();
        let mut out = vec![group(t, Some(&t!("settings-contacts")), vec![card])];
        if problem {
            let fix = match state.fix {
                Fix::None => None,
                Fix::Retry => Some((t!("settings-contacts-try-again"), "apple-contacts-retry")),
                Fix::Ask => Some((t!("settings-contacts-allow"), "apple-contacts-ask")),
                Fix::OpenSettings => Some((
                    t!("settings-contacts-open-settings"),
                    "apple-contacts-settings",
                )),
            };
            let message = SharedString::from(state.detail.clone());
            out.push(
                div()
                    .flex()
                    .flex_col()
                    .gap(dp(8.))
                    .child(crate::ui::error_callout(t, &message, None))
                    // Its action under it, at the end, as in the Add account sheet.
                    .children(fix.map(|(label, id)| {
                        let open_settings = state.fix == Fix::OpenSettings;
                        div().flex().justify_end().child(
                            button(t, ButtonKind::Secondary, &label, None)
                                .id(id)
                                .a11y_button(label.clone())
                                .aria_description(message.clone())
                                .stop(self.stops.get(id, cx), t)
                                .press_soft()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.owner.update(cx, |n, cx| {
                                        if open_settings {
                                            n.open_contacts_privacy();
                                        } else {
                                            n.retry_apple_contacts(cx);
                                        }
                                    });
                                })),
                        )
                    }))
                    .into_any_element(),
            );
        }
        out
    }

    /// Settings › Privacy & Security › Profile Pictures: how picture requests leave this Mac
    /// (`private_net`).
    fn picture_privacy(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let secure_dns = self.owner.read(cx).settings.secure_dns;
        let rows = vec![self.toggle(
            t,
            setting!(
                Privacy,
                "secure-dns",
                "settings-encrypted-dns",
                "settings-encrypted-dns-detail"
            ),
            secure_dns,
            cx,
            |n| n.settings.secure_dns = !n.settings.secure_dns,
        )];
        group(t, Some(&t!("settings-pictures")), rows)
    }

    /// Where sender pictures come from: one row per source, each with its switch, in the
    /// order they are asked (dragged to change it). Apple Contacts shows only while it can
    /// give photos (on in Privacy & Security, and allowed); hidden, it keeps its place.
    fn profile_pictures(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let sources = self.owner.read(cx).settings.avatar_sources.clone();
        let apple = super::apple_contacts::ON_THIS_SYSTEM && self.owner.read(cx).apple.wanted();
        // Indexes stay those of the whole list, which a drop moves within.
        let shown: Vec<(
            usize,
            &nimbra_core::settings::AvatarSourceSetting,
            nimbra_core::avatars::Source,
        )> = sources
            .iter()
            .enumerate()
            .filter_map(|(i, setting)| {
                let source = nimbra_core::avatars::Source::from_id(&setting.id)?;
                (apple || source != nimbra_core::avatars::Source::Apple)
                    .then_some((i, setting, source))
            })
            .collect();
        let order: Vec<usize> = shown.iter().map(|(i, ..)| *i).collect();
        shown
            .into_iter()
            .enumerate()
            .map(|(at, (i, setting, source))| {
                // The places of the sources shown above and below, for ↑ and ↓ on the grip.
                let above = at.checked_sub(1).map(|a| order[a]);
                let below = order.get(at + 1).copied();
                let source_setting = source_setting(source);
                let (label, detail) = (source_setting.label(), source_setting.detail());
                let id = setting.id.clone();
                let flip = id.clone();
                // The row as it shows, for its card while it is dragged (`glide::lifted`).
                let look: crate::glide::Look = {
                    let (dark, on) = (t.dark, setting.enabled);
                    let (label, detail) = (label.clone(), detail.clone());
                    std::rc::Rc::new(move || {
                        let t = Theme::of(dark);
                        let control = div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap(dp(10.))
                            .child(still_switch(&t, on))
                            .child(div().p(dp(6.)).child(icon("grip", 16., t.text3)));
                        row(&t, &label, &detail, control)
                    })
                };
                let dragged = DraggedSource {
                    id: id.clone(),
                    look,
                    dark: t.dark,
                };
                let control = div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(dp(10.))
                    .child(
                        switch(t, ("picture-source", i), setting.enabled)
                            .spoken(label.clone(), detail.clone())
                            .stop(self.stops.get(source_setting.id, cx).round(10.5), t)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let flip = flip.clone();
                                this.owner.update(cx, |n, cx| {
                                    let sources =
                                        super::pictures::flipped(&n.settings.avatar_sources, &flip);
                                    n.set_avatar_sources(sources, cx);
                                });
                            })),
                    )
                    .child(
                        div()
                            .id(("picture-source-grip", i))
                            .role(Role::Button)
                            .aria_description(label.clone())
                            .stop(self.stops.get(("picture-source-grip", i), cx).round(6.), t)
                            // ↑ and ↓ move the source past the one shown above or below.
                            .key_context("SettingsGrip")
                            .on_action(cx.listener({
                                let id = id.clone();
                                move |this, _: &MoveUp, window, cx| {
                                    this.move_source_to(&id, above, window, cx)
                                }
                            }))
                            .on_action(cx.listener({
                                let id = id.clone();
                                move |this, _: &MoveDown, window, cx| {
                                    this.move_source_to(&id, below, window, cx)
                                }
                            }))
                            .flex_none()
                            .p(dp(6.))
                            .rounded(dp(6.))
                            .cursor(gpui::CursorStyle::OpenHand)
                            .labelled_tip(t.dark, t!("settings-drag-to-reorder"), "")
                            .child(icon("grip", 16., t.text3)),
                    );
                // Dragged onto another row, it takes that row's place; the rows it passes make
                // room for it (`glide::slot`), each with its line.
                let key = crate::glide::key_of(&id);
                crate::glide::slot::<DraggedSource>(
                    "picture-sources",
                    key,
                    divided(
                        t,
                        crate::glide::lined("picture-sources", key, at),
                        row(t, &label, &detail, control),
                    ),
                )
                .w_full()
                .on_drag(dragged, move |dragged, grab, window, cx| {
                    crate::glide::start_in("picture-sources", key, true, dragged, grab, window, cx)
                })
                .on_drop(cx.listener(move |this, dragged: &DraggedSource, _, cx| {
                    crate::glide::landed();
                    let id = dragged.id.clone();
                    this.owner.update(cx, |n, cx| {
                        let sources = super::pictures::moved(&n.settings.avatar_sources, &id, i);
                        if sources != n.settings.avatar_sources {
                            n.set_avatar_sources(sources, cx);
                        }
                    });
                }))
                .into_any_element()
            })
            .collect()
    }

    fn reading(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let n = self.owner.read(cx);
        let (mark, original, images, reader_images, space_next_unread) = (
            n.settings.mark_read,
            n.settings.original_view,
            n.settings.load_images,
            n.settings.reader_images,
            n.settings.space_next_unread,
        );
        let mark_label = setting!(
            Reading,
            "mark",
            "settings-mark-read",
            keywords = ["manually", "delay", "opened"]
        );
        let mark_options = [
            t!("settings-mark-read-opened"),
            t!("settings-mark-read-after", n = 2),
            t!("settings-mark-read-manually"),
        ];
        let mark_options: Vec<&str> = mark_options.iter().map(|o| o.as_ref()).collect();
        let mark_row = row(
            t,
            &mark_label.label(),
            "",
            self.choice(
                t,
                mark_label.id,
                &mark_label.label(),
                &mark_options,
                match mark {
                    MarkRead::Open => 0,
                    MarkRead::Delay => 1,
                    MarkRead::Never => 2,
                },
                cx,
                |n, i| n.settings.mark_read = [MarkRead::Open, MarkRead::Delay, MarkRead::Never][i],
            ),
        );
        let rows = vec![
            mark_row,
            self.toggle(
                t,
                setting!(
                    Reading,
                    "space-next-unread",
                    "settings-space-next-unread",
                    "settings-space-next-unread-detail"
                ),
                space_next_unread,
                cx,
                |n| n.settings.space_next_unread = !n.settings.space_next_unread,
            ),
            self.toggle(
                t,
                setting!(
                    Reading,
                    "original",
                    "settings-original",
                    "settings-original-detail"
                ),
                original,
                cx,
                |n| {
                    n.settings.original_view = !n.settings.original_view;
                    n.original = n.settings.original_view;
                },
            ),
            self.toggle(
                t,
                setting!(
                    Reading,
                    "images",
                    "settings-images",
                    "settings-images-detail"
                ),
                images,
                cx,
                |n| {
                    n.settings.load_images = !n.settings.load_images;
                    n.original_images = n.settings.load_images;
                },
            ),
            self.toggle(
                t,
                setting!(
                    Reading,
                    "reader-images",
                    "settings-reader-images",
                    "settings-reader-images-detail"
                ),
                reader_images,
                cx,
                |n| {
                    n.settings.reader_images = !n.settings.reader_images;
                    n.reader_images_in = None;
                },
            ),
        ];
        let mut out = vec![group(t, None, rows)];
        out.extend(self.images_from(t, cx));
        out
    }

    /// Reading › Always load images from: the senders and domains whose remote images load
    /// although Load remote images is off, each with Remove; a line saying so when there are
    /// none. Shown with the switch on too, so the list is never lost from sight, and its
    /// explanation says it only matters while the switch is off.
    fn images_from(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let entries = self.owner.read(cx).settings.images_from.clone();
        let trusted = setting!(
            Reading,
            "images-from",
            "settings-images-from",
            "settings-images-from-what",
            keywords = ["allowed senders", "trusted domains"]
        );
        let what = trusted.detail();
        let how = t!("settings-images-from-how");
        let note = |says: String| {
            div()
                .id("images-from-note")
                .role(Role::Label)
                .aria_label(says.clone())
                .px(dp(4.))
                .mt(dp(-4.))
                .child(meta(says, t.text3))
                .into_any_element()
        };
        if entries.is_empty() {
            return vec![
                self.setting_group(
                    t,
                    trusted,
                    group(
                        t,
                        None,
                        vec![note_row(t, &t!("settings-images-from-none"), &how)],
                    ),
                    cx,
                ),
                note(what.to_string()),
            ];
        }
        let rows = entries
            .into_iter()
            .enumerate()
            .map(|(i, entry)| {
                let forgetting = entry.clone();
                row(
                    t,
                    &entry,
                    "",
                    button(
                        t,
                        ButtonKind::Secondary,
                        &t!("settings-images-from-remove"),
                        None,
                    )
                    .id(("forget-images-from", i))
                    .a11y_button(t!("settings-images-from-remove"))
                    .aria_description(entry.clone())
                    .stop(self.stops.get(("forget-images-from", i), cx), t)
                    .press_soft()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let entry = forgetting.clone();
                        this.set(cx, move |n| n.settings.forget_images_from(&entry));
                    })),
                )
            })
            .collect();
        vec![
            self.setting_group(t, trusted, group(t, None, rows), cx),
            note(format!("{what} {how}")),
        ]
    }

    fn composing(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let n = self.owner.read(cx);
        let (undo, quote, done, remind, own_window) = (
            n.settings.undo_send,
            n.settings.quote_replies,
            n.settings.done_after_answer,
            n.settings.attachment_reminder,
            n.settings.compose_in_window,
        );
        let undo_label = setting!(
            Composing,
            "undo",
            "settings-undo-send",
            keywords = ["delay", "cancel"]
        );
        let undo_options = [
            t!("settings-undo-send-off"),
            t!("settings-seconds", n = 5),
            t!("settings-seconds", n = 10),
            t!("settings-seconds", n = 20),
            t!("settings-seconds", n = 30),
        ];
        let undo_options: Vec<&str> = undo_options.iter().map(|o| o.as_ref()).collect();
        let undo_row = row(
            t,
            &undo_label.label(),
            "",
            self.choice(
                t,
                undo_label.id,
                &undo_label.label(),
                &undo_options,
                match undo {
                    0 => 0,
                    1..=7 => 1,
                    8..=14 => 2,
                    15..=24 => 3,
                    _ => 4,
                },
                cx,
                |n, i| n.settings.undo_send = [0, 6, 10, 20, 30][i],
            ),
        );
        let quote_row = self.toggle(
            t,
            setting!(Composing, "quote", "settings-quote"),
            quote,
            cx,
            |n| n.settings.quote_replies = !n.settings.quote_replies,
        );
        let done_row = self.toggle(
            t,
            setting!(
                Composing,
                "done-after-answer",
                "settings-done-after-answer",
                "settings-done-after-answer-detail"
            ),
            done,
            cx,
            |n| n.settings.done_after_answer = !n.settings.done_after_answer,
        );
        let remind_row = self.toggle(
            t,
            setting!(
                Composing,
                "attachment-reminder",
                "settings-attachment-reminder",
                "settings-attachment-reminder-detail"
            ),
            remind,
            cx,
            |n| n.settings.attachment_reminder = !n.settings.attachment_reminder,
        );
        let window_row = self.toggle(
            t,
            setting!(
                Composing,
                "compose-in-window",
                "settings-compose-in-window",
                keywords = ["window", "pop out", "detach"]
            ),
            own_window,
            cx,
            |n| n.settings.compose_in_window = !n.settings.compose_in_window,
        );
        let mut rows = vec![undo_row, quote_row, done_row, remind_row, window_row];
        // With several accounts: the one All inboxes and links from other apps write from.
        let n = self.owner.read(cx);
        if n.settings.on_accounts().count() >= 2
            && let Some(id) = n.settings.default_account().map(str::to_string)
        {
            let email = n.settings.default_email().unwrap_or_default().to_string();
            let photo = n.photos.get(&id).cloned();
            let field =
                self.account_field(t, AccountPick::SendFrom, &email, photo.as_ref(), true, cx);
            let send_from = setting!(
                Composing,
                "send-from-account",
                "settings-send-from",
                "settings-send-from-detail",
                keywords = ["default account"],
                available = |n| n.settings.on_accounts().count() >= 2
                    && n.settings.default_account().is_some()
            );
            let field = field.spoken(send_from.label(), send_from.detail());
            rows.insert(
                0,
                row(
                    t,
                    &send_from.label(),
                    &t!("settings-send-from-detail"),
                    field,
                ),
            );
        }
        let (addresses, caption) = self.addresses(t, cx);
        let signatures = self.signatures(t, cx);
        let by_address = self.alias_signatures(t, cx);
        let mut groups = vec![
            group(t, None, rows),
            self.setting_group(
                t,
                setting!(
                    Composing,
                    "addresses",
                    "settings-addresses",
                    keywords = ["aliases", "send as", "reply to", "identity"]
                ),
                group(t, None, addresses),
                cx,
            ),
            div()
                .id("addresses-caption")
                .role(Role::Label)
                .aria_label(caption.clone())
                .px(dp(4.))
                .mt(dp(-4.))
                .child(meta(caption, t.text3))
                .into_any_element(),
            self.setting_group(
                t,
                setting!(
                    Composing,
                    "signatures",
                    "settings-signatures",
                    keywords = ["default", "html", "editor", "logo"]
                ),
                group(t, None, signatures),
                cx,
            ),
        ];
        if !by_address.is_empty() {
            groups.push(group(
                t,
                Some(
                    &setting!(
                        Composing,
                        "signatures-by-address",
                        "settings-signatures-by-address",
                        keywords = ["gmail", "alias"],
                        target_id = |_| "signatures".into(),
                        available = |n| n.settings.accounts.iter().any(|a| {
                            !a.aliases.is_empty()
                                || can_import_signature(n, &a.id, &a.own.gmail_signature)
                        })
                    )
                    .label(),
                ),
                by_address,
            ));
        }
        groups
    }

    /// Adds the signature Gmail keeps for `address` to `account` (`import_gmail_signature`)
    /// and shows it in the editor above, to look over.
    fn import_gmail_signature(
        &mut self,
        account: &str,
        address: &str,
        html: &str,
        cx: &mut Context<Self>,
    ) {
        let mut made = None;
        self.set(cx, |n| {
            made = n.settings.import_gmail_signature(account, address, html);
        });
        if let Some(id) = made {
            self.sig_pick = Some(SigPick::Signature(id));
            self.sig_source = None;
        }
        cx.notify();
    }

    /// Settings › Composing › Signatures by address: for each alias of the account whose
    /// signatures are shown, the one its mail starts with (its account's default, none or
    /// one of them), and its Gmail signature to use when Gmail has one not imported yet.
    fn alias_signatures(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some((account_id, _)) = self.sig_account(cx) else {
            return Vec::new();
        };
        let n = self.owner.read(cx);
        let Some(account) = n
            .settings
            .accounts
            .iter()
            .find(|a| a.id == account_id)
            .cloned()
        else {
            return Vec::new();
        };
        let signatures: Vec<(String, String)> = n
            .settings
            .signatures_of(&account_id)
            .map(|s| (s.id.clone(), s.name.clone()))
            .collect();
        let mut rows = Vec::new();
        // The account's own address: its signature is the account's default (the chips
        // above), so only Gmail's is offered here, while there is one to add.
        if can_import_signature(n, &account_id, &account.own.gmail_signature) {
            let (id, address) = (account_id.clone(), account.email.clone());
            let html = account.own.gmail_signature.clone();
            rows.push(row(
                t,
                &account.email,
                &t!("settings-signature-gmail-own"),
                button(
                    t,
                    ButtonKind::Secondary,
                    &t!("settings-signature-use-gmail"),
                    None,
                )
                .id("own-sig-gmail")
                .a11y_button(t!("settings-signature-use-gmail"))
                .in_row(&account.email, &t!("settings-signature-gmail-own"))
                .stop(self.stops.get("own-sig-gmail", cx), t)
                .press_soft()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.import_gmail_signature(&id, &address, &html, cx)
                })),
            ));
        }
        for (i, alias) in account.aliases.iter().enumerate() {
            let n = self.owner.read(cx);
            let selected = match n
                .settings
                .alias_signature_choice(&account_id, &alias.address)
            {
                None => 0,
                Some(crate::settings::AliasSignature::None) => 1,
                Some(crate::settings::AliasSignature::Own(id)) => signatures
                    .iter()
                    .position(|(s, _)| s == id)
                    .map_or(0, |k| k + 2),
            };
            let importable = can_import_signature(n, &account_id, &alias.gmail_signature);
            let (account_default, no_signature) = (
                t!("settings-signature-account-default"),
                t!("settings-signature-none"),
            );
            let mut options = vec![account_default.as_ref(), no_signature.as_ref()];
            options.extend(signatures.iter().map(|(_, name)| name.as_str()));
            let ids: Vec<String> = signatures.iter().map(|(id, _)| id.clone()).collect();
            let (account, address) = (account_id.clone(), alias.address.clone());
            // Named by its row: the address.
            let picker = self.choice_tree(
                t,
                alias_signature_id(i),
                &alias.address,
                false,
                &options,
                None,
                selected,
                cx,
                move |this, k, cx| {
                    let choice = match k {
                        0 => None,
                        1 => Some(None),
                        k => Some(ids.get(k - 2).map(String::as_str)),
                    };
                    let (account, address) = (account.clone(), address.clone());
                    this.set(cx, move |n| {
                        n.settings.set_alias_signature(&account, &address, choice)
                    });
                },
            );
            let import = importable.then(|| {
                let (account, address) = (account_id.clone(), alias.address.clone());
                let html = alias.gmail_signature.clone();
                button(
                    t,
                    ButtonKind::Secondary,
                    &t!("settings-signature-use-gmail"),
                    None,
                )
                .id(("alias-sig-gmail", i))
                .a11y_button(t!("settings-signature-use-gmail"))
                .when_speaking(|d| {
                    d.aria_description(format!(
                        "{}\n{}",
                        alias.address,
                        t!("settings-signature-use-gmail-tip")
                    ))
                })
                .stop(self.stops.get(("alias-sig-gmail", i), cx), t)
                .press_soft()
                .tooltip(tip(t.dark, t!("settings-signature-use-gmail-tip"), ""))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.import_gmail_signature(&account, &address, &html, cx)
                }))
            });
            rows.push(row(
                t,
                &alias.address,
                "",
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(dp(8.))
                    .children(import)
                    .child(picker),
            ));
        }
        rows
    }

    // ------------------------------------------------------------ addresses

    /// The account whose addresses are shown: the one picked, or the default account (or
    /// the first).
    fn alias_account(&self, cx: &App) -> Option<crate::settings::AccountRef> {
        let settings = &self.owner.read(cx).settings;
        let wanted = self
            .alias_account
            .clone()
            .or_else(|| settings.default_account().map(str::to_string));
        settings
            .accounts
            .iter()
            .find(|a| Some(&a.id) == wanted.as_ref())
            .or(settings.accounts.first())
            .cloned()
    }

    fn pick_alias_account(&mut self, id: String, cx: &mut Context<Self>) {
        if self.alias_account.as_ref() != Some(&id) {
            self.alias_error = None;
        }
        self.alias_account = Some(id);
        cx.notify();
    }

    /// Adds the address typed (with its name) to the account shown, and saves it; or says
    /// why it was refused, under the fields.
    fn add_alias(&mut self, cx: &mut Context<Self>) {
        let Some(account) = self.alias_account(cx) else {
            return;
        };
        let address = self.alias_address.read(cx).text();
        let name = self.alias_name.read(cx).text();
        let added = self.owner.update(cx, |n, cx| {
            let Some(entry) = n.settings.accounts.iter_mut().find(|a| a.id == account.id) else {
                return Ok(());
            };
            entry.add_alias(&address, &name)?;
            n.save_settings(cx);
            cx.notify();
            Ok(())
        });
        match added {
            Ok(()) => {
                self.alias_error = None;
                for field in [&self.alias_address, &self.alias_name] {
                    field.update(cx, |input, cx| input.set(String::new(), 0, cx));
                }
                // Ready for another.
                self.pending_focus = Some(self.alias_address.read(cx).focus_handle(cx));
            }
            Err(refused) => self.alias_error = Some(refused),
        }
        cx.notify();
    }

    /// Takes `address` off the account shown's aliases, and saves it.
    fn remove_alias(&mut self, account: String, address: String, cx: &mut Context<Self>) {
        self.set(cx, move |n| {
            if let Some(entry) = n.settings.accounts.iter_mut().find(|a| a.id == account) {
                entry.remove_alias(&address);
            }
        });
    }

    /// Keeps what is typed as the shown account's name (`AccountRef::set_name`).
    fn own_name_changed(&mut self, cx: &mut Context<Self>) {
        let Some(account) = self.own_name_for.clone() else {
            return;
        };
        let name = self.own_name.read(cx).text();
        // Filled in for another account: the same name, nothing to save.
        let unchanged = self.owner.read(cx).settings.accounts.iter().any(|a| {
            let mut kept = a.clone();
            kept.set_name(&name);
            a.id == account && kept.name == a.name
        });
        if unchanged {
            return;
        }
        self.set(cx, move |n| {
            if let Some(entry) = n.settings.accounts.iter_mut().find(|a| a.id == account) {
                entry.set_name(&name);
            }
        });
    }

    /// Keeps the addresses typed in Always Bcc for the shown account
    /// (`Settings::set_always_bcc_of`): those that are addresses, each once.
    fn always_bcc_changed(&mut self, cx: &mut Context<Self>) {
        let Some(account) = self.always_bcc_for.clone() else {
            return;
        };
        let typed: Vec<String> = self
            .always_bcc
            .read(cx)
            .text()
            .split([',', ';', ' '])
            .map(str::to_string)
            .collect();
        // Saved only when what it keeps changes: not for an address half typed.
        self.owner.update(cx, |n, cx| {
            if n.settings.set_always_bcc_of(&account, &typed) {
                n.save_settings(cx);
                cx.notify();
            }
        });
    }

    /// Keeps what is typed as the account's nickname (`AccountRef::set_nickname`).
    fn nickname_changed(&mut self, cx: &mut Context<Self>) {
        let Some(account) = self.nickname_for.clone() else {
            return;
        };
        let nickname = self.nickname.read(cx).text();
        let unchanged = self.owner.read(cx).settings.accounts.iter().any(|a| {
            let mut kept = a.clone();
            kept.set_nickname(&nickname);
            a.id == account && kept.nickname == a.nickname
        });
        if unchanged {
            return;
        }
        self.set(cx, move |n| {
            if let Some(entry) = n.settings.accounts.iter_mut().find(|a| a.id == account) {
                entry.set_nickname(&nickname);
            }
        });
    }

    /// The Name field holds the account's nickname, its address as the placeholder.
    fn sync_nickname(&mut self, account: &crate::settings::AccountRef, cx: &mut Context<Self>) {
        if self.nickname_for.as_deref() == Some(account.id.as_str()) {
            return;
        }
        // Set before the text, so the change it makes is kept for this account.
        self.nickname_for = Some(account.id.clone());
        let (nickname, email) = (account.nickname.clone(), account.email.clone());
        self.nickname.update(cx, |input, cx| {
            input.set_placeholder(&email, cx);
            input.set(nickname, usize::MAX, cx);
        });
    }

    /// Both Settings pages edit the same account, even if the inbox on screen changes.
    fn mute_switch(
        &self,
        t: &Theme,
        account: String,
        index: usize,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let muted = self
            .owner
            .read(cx)
            .settings
            .muted_accounts
            .contains(&account);
        let id = ("mute-account", index);
        switch(t, id, muted)
            .stop(self.stops.get(id, cx).round(10.5), t)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.set(cx, |n| {
                    if n.account_ref(&account).is_some()
                        && !n.settings.muted_accounts.remove(&account)
                    {
                        n.settings.muted_accounts.insert(account.clone());
                    }
                });
            }))
    }

    /// Accounts › an account (its pencil): what it is called in the sidebar, its colour,
    /// and signing in again (or, for its own servers, changing them).
    fn account_page(
        &mut self,
        t: &Theme,
        account: crate::settings::AccountRef,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        self.sync_nickname(&account, cx);
        let focus = self.nickname.read(cx).focus_handle(cx);
        let nickname_label = setting!(
            Accounts,
            "account-nickname",
            "settings-account-nickname",
            "settings-account-nickname-detail",
            keywords = ["nickname"],
            target_id = edit_account_target,
            available = has_account
        )
        .label();
        self.nickname
            .update(cx, |input, _| input.set_label(nickname_label.clone()));
        let name_row = row(
            t,
            &nickname_label,
            &t!("settings-account-nickname-detail"),
            div()
                .relative()
                .flex()
                .items_center()
                .w(dp(220.))
                .min_w(dp(0.))
                .flex_shrink(1.)
                .h(dp(34.))
                .px(dp(12.))
                .rounded(dp(9.))
                .bg(t.hover)
                .border_1()
                .border_color(t.border)
                .child(div().w_full().child(self.nickname.clone()))
                .child(self.stops.reveal_for(&focus, 9., t)),
        );
        let swatches = {
            let id = account.id.clone();
            crate::ui::color_swatches(t, "account-color", account.color.as_deref(), |color| {
                let id = id.clone();
                Box::new(cx.listener(move |this, _, _, cx| {
                    let id = id.clone();
                    this.set(cx, move |n| {
                        if let Some(entry) = n.settings.accounts.iter_mut().find(|a| a.id == id) {
                            entry.set_color(color);
                        }
                    });
                }))
            })
        };
        let color_label = setting!(
            Accounts,
            "account-color",
            "settings-account-color",
            "settings-account-color-detail",
            keywords = ["colour", "tint"],
            target_id = edit_account_target,
            available = has_account
        )
        .label();
        let color_row = stacked_row(
            t,
            &color_label,
            &t!("settings-account-color-detail"),
            swatches
                .id("account-color-swatches")
                .role(Role::RadioGroup)
                .aria_label(color_label.clone()),
        );
        // The colour behind its initials wherever it shows without a photo (its mail
        // included), as a sender's from a click on their avatar.
        let face_swatches = {
            let email = account.email.clone();
            let picked = self
                .owner
                .read(cx)
                .settings
                .avatar_color(&email)
                .map(str::to_string);
            crate::ui::color_swatches(t, "account-face-color", picked.as_deref(), |color| {
                let email = email.clone();
                Box::new(cx.listener(move |this, _, _, cx| {
                    let email = email.clone();
                    this.set(cx, move |n| {
                        n.settings.set_avatar_color(&email, color);
                    });
                }))
            })
        };
        let face_label = setting!(
            Accounts,
            "account-avatar-color",
            "settings-account-avatar-color",
            "settings-account-avatar-color-detail",
            keywords = ["colour", "initials", "avatar", "picture"],
            target_id = edit_account_target,
            available = has_account
        )
        .label();
        let face_row = stacked_row(
            t,
            &face_label,
            &t!("settings-account-avatar-color-detail"),
            face_swatches
                .id("account-face-swatches")
                .role(Role::RadioGroup)
                .aria_label(face_label.clone()),
        );
        // Signing in again: the provider's sign-in, its servers and password, or a token.
        let (provider, provider_name) = provider_of(&account);
        let microsoft = provider == Provider::Microsoft && account.oauth.is_some();
        let (label, detail) = match (&account.jmap, &account.servers) {
            (Some(server), _) if server.is_fastmail() => (
                t!("settings-account-new-token"),
                t!("settings-account-token-detail"),
            ),
            (Some(_), _) => (
                t!("settings-account-sign-in-again"),
                t!("settings-account-password-detail"),
            ),
            (None, Some(servers)) if !microsoft => (
                t!("settings-account-change-servers"),
                t!(
                    "settings-account-servers-detail",
                    incoming = servers.imap.host.as_str(),
                    outgoing = servers.smtp.host.as_str()
                ),
            ),
            (None, Some(_)) => (
                t!("settings-account-sign-in-again"),
                t!("settings-account-sign-in-microsoft"),
            ),
            (None, None) => (
                t!("settings-account-sign-in-again"),
                t!("settings-account-sign-in-google"),
            ),
        };
        // "Continues in your browser", once it does.
        let hint = self
            .owner
            .read(cx)
            .account_hint
            .as_ref()
            .filter(|(id, _)| *id == account.id)
            .map(|(_, hint)| hint.clone());
        let detail = match hint {
            Some(hint) => format!("{detail} {hint}"),
            None => detail.to_string(),
        };
        let id = account.id.clone();
        let sign_in_title = format!("{} · {}", account.email, provider_name);
        let sign_in_row = row(
            t,
            &sign_in_title,
            &detail,
            button(t, ButtonKind::Secondary, &label, None)
                .id("account-sign-in-again")
                .a11y_button(label.clone())
                .in_row(&sign_in_title, &detail)
                .stop(self.stops.get("account-sign-in-again", cx), t)
                .on_click(cx.listener(move |this, _, _, cx| {
                    let id = id.clone();
                    this.owner.update(cx, |n, cx| n.sign_in_again(id, cx));
                    cx.notify();
                })),
        );
        // A password IMAP account: Check for JMAP, and Switch to JMAP once found.
        let mut sign_in = vec![sign_in_row];
        sign_in.extend(self.jmap_row(t, &account, cx));
        let mut first = vec![
            name_row,
            color_row,
            face_row,
            row(
                t,
                &t!("settings-mute-new-mail"),
                "",
                self.mute_switch(t, account.id.clone(), 0, cx)
                    .spoken(t!("settings-mute-new-mail"), ""),
            ),
        ];
        // With Spaces, the one it is in.
        first.extend(self.account_space_row(t, &account.id, cx));
        let mut out = vec![
            group(t, None, first),
            group(
                t,
                Some(
                    &setting!(
                        Accounts,
                        "account-sign-in",
                        "settings-account-sign-in",
                        keywords = [
                            "password",
                            "credentials",
                            "imap",
                            "smtp",
                            "jmap",
                            "servers",
                            "token",
                            "login"
                        ],
                        target_id = edit_account_target,
                        available = has_account
                    )
                    .label(),
                ),
                sign_in,
            ),
        ];
        if account.kind() == AccountKind::Microsoft {
            out.push(self.shared_mailboxes(t, &account, cx));
        }
        out.extend(self.mailboxes_group(t, &account, cx));
        out.push(self.smime_group(t, &account, cx));
        out.push(self.openpgp_group(t, &account, cx));
        out.extend(self.account_storage(t, &account.id, cx));
        out
    }

    /// An account's page › Mailboxes: the folder each of Archive, Trash, Spam, Sent and
    /// Drafts uses, the server's own unless another is picked (`settings::Mailboxes`).
    /// Gmail, signed in with Google or over IMAP, picks only a label Archive adds.
    fn mailboxes_group(
        &self,
        t: &Theme,
        account: &crate::settings::AccountRef,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        use nimbra_core::mail::Role;
        use nimbra_core::settings::Mailboxes;
        // Gmail, signed in with Google or over IMAP: a folder is a label, so only Archive.
        let gmail = is_gmail(account);
        let n = self.owner.read(cx);
        let client = n.client_for(Some(&account.id));
        let doing = client
            .as_ref()
            .map(|c| c.role_folders())
            .unwrap_or_default();
        // Just changed: until the account's new connection has listed its folders, which
        // one does each job is not known yet (`set_mailbox`).
        let settling = n.mailboxes_settling.get(&account.id).is_some_and(|was| {
            let now = client
                .as_ref()
                .map_or(0, |c| Arc::as_ptr(c) as *const () as usize);
            now == *was || (!gmail && doing.is_empty())
        });
        // Not listed on this connection yet: list them once, and draw again. An account not
        // shown has its labels as listed now (a folder given a job is no label any more).
        if let Some(client) = client.clone().filter(|_| doing.is_empty())
            && self
                .mailboxes_listed
                .borrow_mut()
                .insert(Arc::as_ptr(&client) as *const () as usize)
        {
            let id = account.id.clone();
            cx.spawn(async move |this, cx| {
                let listed = cx
                    .background_spawn(async move { client.labels().ok() })
                    .await;
                this.update(cx, |this, cx| {
                    if let Some(listed) = listed {
                        this.owner
                            .update(cx, |n, cx| n.relisted_elsewhere(&id, listed, cx));
                    }
                    cx.notify()
                })
                .ok();
            })
            .detach();
        }
        // The server's own folder for each job, as last seen doing it: neither offered for
        // a job (core gives a job only to a folder the server gives none), and named in
        // the first option.
        let mut defaults = self.mailbox_defaults.borrow_mut();
        if !settling {
            for (role, folder) in &doing {
                if account.mailboxes.get(*role) != Some(folder.id.as_str()) {
                    defaults.insert((account.id.clone(), *role), folder.clone());
                }
            }
        }
        let own: Vec<String> = defaults
            .iter()
            .filter(|((id, _), _)| *id == account.id)
            .map(|(_, folder)| folder.id.clone())
            .collect();
        let labels = n.labels_of(&account.id).to_vec();
        let roles: &[Role] = if gmail {
            &[Role::Archive]
        } else {
            &Mailboxes::ROLES
        };
        let rows = roles
            .iter()
            .map(|&role| {
                // Search leaves the account's page for its pencil on Accounts, as for the
                // account's other rows; only accounts that aren't Gmail have the last four.
                let setting = match role {
                    Role::Archive => setting!(
                        Accounts,
                        "mailbox-archive",
                        "settings-mailbox-archive",
                        keywords = ["mailbox", "folder", "label"],
                        target_id = edit_account_target,
                        available = has_account
                    ),
                    Role::Trash => setting!(
                        Accounts,
                        "mailbox-trash",
                        "settings-mailbox-trash",
                        keywords = ["mailbox", "folder", "bin", "deleted"],
                        target_id = folder_account_target,
                        available = has_folder_account
                    ),
                    Role::Spam => setting!(
                        Accounts,
                        "mailbox-spam",
                        "settings-mailbox-spam",
                        keywords = ["mailbox", "folder", "junk"],
                        target_id = folder_account_target,
                        available = has_folder_account
                    ),
                    Role::Sent => setting!(
                        Accounts,
                        "mailbox-sent",
                        "settings-mailbox-sent",
                        keywords = ["mailbox", "folder", "sent items"],
                        target_id = folder_account_target,
                        available = has_folder_account
                    ),
                    _ => setting!(
                        Accounts,
                        "mailbox-drafts",
                        "settings-mailbox-drafts",
                        keywords = ["mailbox", "folder"],
                        target_id = folder_account_target,
                        available = has_folder_account
                    ),
                };
                let (id, label) = (setting.id, setting.label());
                let free = offered_folders(&labels, &doing, &own, &account.mailboxes, role);
                let chosen = account.mailboxes.get(role);
                // Known to be gone: the server's own does the job (`chosen_roles`).
                let missing = !settling
                    && chosen.is_some_and(|chosen| {
                        if gmail {
                            !free.is_empty() && !free.iter().any(|l| l.id == chosen)
                        } else {
                            !doing.is_empty()
                                && !doing.iter().any(|(r, l)| *r == role && l.id == chosen)
                        }
                    });
                // The server's own by name, once seen doing the job.
                let server = match defaults.get(&(account.id.clone(), role)) {
                    _ if gmail => t!("settings-mailbox-all-mail").to_string(),
                    Some(folder) => {
                        t!("settings-mailbox-default", name = folder.name.as_str()).to_string()
                    }
                    None => t!("settings-mailbox-server").to_string(),
                };
                // As a tree, as Move to lays the folders out; the server's own first.
                let picks = super::labels::pick_tree(&free, &t!("app-view-inbox"));
                let mut options: Vec<String> = vec![server];
                let mut ids: Vec<Option<String>> = vec![None];
                let mut tree = vec![OptionTree::default()];
                let at = |item: usize| picks.iter().position(|p| p.item == item).map(|i| i + 1);
                for pick in &picks {
                    options.push(pick.whole.clone());
                    ids.push(Some(free[pick.item].id.clone()));
                    tree.push(OptionTree {
                        depth: pick.depth,
                        own: if pick.inbox {
                            pick.whole.clone()
                        } else {
                            pick.own.clone()
                        },
                        above: pick.above.iter().filter_map(|a| at(*a)).collect(),
                        parent: pick.parent,
                    });
                }
                let selected = match chosen {
                    _ if missing => 0,
                    Some(chosen) => ids
                        .iter()
                        .position(|id| id.as_deref() == Some(chosen))
                        .unwrap_or(0),
                    None => 0,
                };
                let detail = if missing {
                    t!("settings-mailbox-missing").to_string()
                } else if chosen.is_some() && matches!(role, Role::Trash | Role::Spam) {
                    // Emptying it deletes all that is in the folder picked, for good.
                    t!("settings-mailbox-emptied").to_string()
                } else if gmail {
                    t!("settings-mailbox-gmail-detail").to_string()
                } else {
                    String::new()
                };
                let names = options.clone();
                let options: Vec<&str> = options.iter().map(String::as_str).collect();
                let account_id = account.id.clone();
                row(
                    t,
                    &label,
                    &detail,
                    self.choice_tree(
                        t,
                        id,
                        &label,
                        false,
                        &options,
                        Some(tree),
                        selected,
                        cx,
                        move |this, i, cx| {
                            let pick = MailboxPick {
                                account: account_id.clone(),
                                role,
                                label: ids.get(i).cloned().flatten(),
                                name: names.get(i).cloned().unwrap_or_default(),
                                stop: id,
                            };
                            this.pick_mailbox(pick, cx);
                        },
                    ),
                )
            })
            .collect();
        // One job to pick on Gmail (Archive), so one behavior. Search finds the singular
        // through the plural, which starts with it.
        let title = if gmail {
            t!("settings-mailbox-behavior")
        } else {
            setting!(
                Accounts,
                "mailbox-behaviors",
                "settings-mailbox-behaviors",
                keywords = [
                    "folders", "archive", "trash", "spam", "junk", "sent", "drafts"
                ],
                target_id = edit_account_target,
                available = has_account
            )
            .label()
        };
        Some(group(t, Some(&title), rows))
    }

    /// A folder picked for a job on an account's page: saved, and the account's connection
    /// built again to use it (`Nimbra::set_mailbox`). Another folder for Trash or Spam asks
    /// first, in a dialog: emptying either deletes everything in it for good.
    fn pick_mailbox(&mut self, pick: MailboxPick, cx: &mut Context<Self>) {
        use nimbra_core::mail::Role;
        let now = self
            .owner
            .read(cx)
            .settings
            .accounts
            .iter()
            .find(|a| a.id == pick.account)
            .and_then(|a| a.mailboxes.get(pick.role).map(str::to_string));
        if pick.label.is_some()
            && pick.label != now
            && matches!(pick.role, Role::Trash | Role::Spam)
        {
            self.dialog_return = Some(self.stops.handle(pick.stop, cx));
            self.confirm_mailbox = Some(pick);
            self.pending_focus = Some(self.dialog_focus.clone());
            cx.notify();
            return;
        }
        self.owner.update(cx, |n, cx| {
            n.set_mailbox(&pick.account, pick.role, pick.label, cx)
        });
        cx.notify();
    }

    fn cancel_mailbox(&mut self, cx: &mut Context<Self>) {
        self.confirm_mailbox = None;
        self.dialog_closed();
        cx.notify();
    }

    fn confirm_mailbox(&mut self, cx: &mut Context<Self>) {
        if let Some(pick) = self.confirm_mailbox.take() {
            self.owner.update(cx, |n, cx| {
                n.set_mailbox(&pick.account, pick.role, pick.label, cx)
            });
        }
        self.dialog_closed();
        cx.notify();
    }

    /// "Use “Old mail” as Trash?": the dialog a folder picked for Trash or Spam asks first.
    fn mailbox_dialog(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let pick = self.confirm_mailbox.as_ref()?;
        let folder = pick.name.as_str();
        let (title, action) = if pick.role == nimbra_core::mail::Role::Spam {
            (
                t!("settings-mailbox-spam-title", folder = folder),
                t!("settings-mailbox-use-spam"),
            )
        } else {
            (
                t!("settings-mailbox-trash-title", folder = folder),
                t!("settings-mailbox-use-trash"),
            )
        };
        let danger = div()
            .id("confirm-mailbox")
            .a11y_button(action.clone())
            .flex()
            .flex_none()
            .items_center()
            .px(dp(14.))
            .py(dp(6.))
            .rounded(dp(9.))
            .bg(t.rose)
            .text_color(gpui::white())
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .hover(|s| s.opacity(0.9))
            .child(action)
            .on_click(cx.listener(|this, _, _, cx| this.confirm_mailbox(cx)));
        Some(
            div()
                .id("mailbox-dialog-scrim")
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
                .on_action(cx.listener(|this, _: &Dismiss, _, cx| this.cancel_mailbox(cx)))
                .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                    match event.keystroke.key.as_str() {
                        // Return does the button with the focus: Cancel, or the other.
                        "enter" if this.dialog_buttons[0].is_focused(window) => {
                            this.cancel_mailbox(cx)
                        }
                        "enter" => this.confirm_mailbox(cx),
                        _ => {}
                    }
                }))
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.cancel_mailbox(cx)),
                )
                .child(
                    div()
                        .id("mailbox-dialog")
                        .role(gpui::Role::AlertDialog)
                        .aria_label(title.clone())
                        .aria_description(t!("settings-mailbox-emptied"))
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
                                .child(title),
                        )
                        .child(
                            div()
                                .text_color(t.text2)
                                .child(t!("settings-mailbox-emptied")),
                        )
                        .child(
                            crate::ui::dialog_buttons(
                                None,
                                [
                                    button(t, ButtonKind::Secondary, &t!("settings-cancel"), None)
                                        .id("cancel-mailbox")
                                        .a11y_button(t!("settings-cancel"))
                                        .map(|b| self.dialog_button(b, 0, t))
                                        .press_soft()
                                        .on_click(
                                            cx.listener(|this, _, _, cx| this.cancel_mailbox(cx)),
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

    /// The address field is for the account shown, with a placeholder at its domain; what
    /// was typed or refused for another account goes.
    fn sync_shared(&mut self, account: &crate::settings::AccountRef, cx: &mut Context<Self>) {
        if self.shared_for.as_deref() == Some(account.id.as_str()) {
            return;
        }
        self.shared_for = Some(account.id.clone());
        self.shared_error = None;
        // Its placeholder stays support@example.com: made from the account's own domain,
        // it could read as one of the mailboxes already listed above it.
        self.shared_address
            .update(cx, |input, cx| input.set(String::new(), 0, cx));
    }

    /// A Microsoft account's page › Shared mailboxes: those it opens, each with Remove,
    /// and a row to add one, with what they are under it.
    fn shared_mailboxes(
        &mut self,
        t: &Theme,
        account: &crate::settings::AccountRef,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.sync_shared(account, cx);
        let mut rows = Vec::new();
        for (i, mailbox) in account.shared_mailboxes.iter().enumerate() {
            let (id, address) = (account.id.clone(), mailbox.address.clone());
            let label = div()
                .font_weight(FontWeight::MEDIUM)
                .truncate()
                .child(mailbox.address.clone())
                .into_any_element();
            let remove = icon_button(t, "trash")
                .id(("shared-remove", i))
                .role(Role::Button)
                .aria_description(mailbox.address.clone())
                .stop(self.stops.get(("shared-remove", i), cx), t)
                .press(t)
                .labelled_tip(t.dark, t!("settings-account-shared-remove"), "")
                .on_click(cx.listener(move |this, _, _, cx| {
                    let (id, address) = (id.clone(), address.clone());
                    this.owner
                        .update(cx, |n, cx| n.remove_shared_mailbox(&id, &address, cx));
                    cx.notify();
                }));
            rows.push(row_with(t, label, "", remove));
        }
        let checking = self.shared_checking.as_deref() == Some(account.id.as_str());
        let error = self.shared_error.clone();
        let focus = self.shared_address.read(cx).focus_handle(cx);
        self.shared_address.update(cx, |input, _| {
            input.set_label(t!("settings-account-shared"));
        });
        let add_label = if checking {
            t!("settings-account-shared-checking")
        } else {
            t!("settings-account-shared-add")
        };
        rows.push(
            div()
                .flex()
                .flex_col()
                .gap(dp(8.))
                .px(dp(16.))
                .py(dp(14.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(dp(8.))
                        .child(
                            div()
                                .relative()
                                .flex()
                                .flex_1()
                                .min_w(dp(0.))
                                .items_center()
                                .h(dp(34.))
                                .px(dp(12.))
                                .rounded(dp(9.))
                                .bg(t.hover)
                                .border_1()
                                .border_color(if error.is_some() {
                                    t.rose.opacity(0.4)
                                } else {
                                    t.border
                                })
                                .child(div().w_full().child(self.shared_address.clone()))
                                .child(self.stops.reveal_for(&focus, 9., t)),
                        )
                        .child(
                            button(t, ButtonKind::Secondary, &add_label, None)
                                .id("shared-add")
                                .a11y_button(add_label.clone())
                                .stop(self.stops.get("shared-add", cx), t)
                                .h(dp(34.))
                                .press_soft()
                                .when(checking, |d| d.aria_disabled(true).opacity(0.6))
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.add_shared_mailbox(cx)),
                                ),
                        ),
                )
                .children(error.map(|why| {
                    // Why it was not added, said as it shows.
                    meta(why.clone(), t.error)
                        .id("shared-error")
                        .role(Role::Alert)
                        .aria_live(gpui::Live::Assertive)
                        .aria_label(why)
                }))
                .child(spoken_text(
                    "shared-detail",
                    t!("settings-account-shared-detail"),
                    meta(t!("settings-account-shared-detail"), t.text3),
                ))
                .into_any_element(),
        );
        group(
            t,
            Some(
                &setting!(
                    Accounts,
                    "shared-mailboxes",
                    "settings-account-shared",
                    "settings-account-shared-detail",
                    keywords = ["microsoft", "outlook"],
                    target_id = |n| (
                        "edit-account",
                        n.settings
                            .accounts
                            .iter()
                            .position(|a| a.kind() == AccountKind::Microsoft
                                && !n.settings.off_accounts.contains(&a.id))
                            .unwrap_or(0)
                    )
                        .into(),
                    available = |n| n
                        .settings
                        .on_accounts()
                        .any(|a| a.kind() == AccountKind::Microsoft)
                )
                .label(),
            ),
            rows,
        )
    }

    /// Checks with Microsoft that the address typed can be opened (in the background; Add
    /// says so meanwhile), then adds it to the account shown, which connects again with it;
    /// or says why not, under the field.
    fn add_shared_mailbox(&mut self, cx: &mut Context<Self>) {
        let Some(account) = self.shared_for.clone() else {
            return;
        };
        if self.shared_checking.is_some() {
            return;
        }
        let address = self.shared_address.read(cx).text().trim().to_string();
        let owner = self.owner.read(cx);
        let Some(entry) = owner.settings.accounts.iter().find(|a| a.id == account) else {
            return;
        };
        // Refused before Microsoft is asked: not an address, already there…
        let check = match entry.clone().add_shared_mailbox(&address) {
            Ok(_) => owner.shared_mailbox_check(&account, address.clone()),
            Err(refused) => Err(shared_mailbox_refused(refused)),
        };
        let check = match check {
            Ok(check) => check,
            Err(why) => {
                self.shared_error = Some(why);
                cx.notify();
                return;
            }
        };
        self.shared_error = None;
        self.shared_checking = Some(account.clone());
        cx.notify();
        cx.spawn(async move |this, cx| {
            let checked = cx.background_executor().spawn(async move { check() }).await;
            this.update(cx, |this, cx| {
                this.shared_checking = None;
                let added = match checked {
                    Ok(()) => this
                        .owner
                        .update(cx, |n, cx| n.add_shared_mailbox(&account, &address, cx))
                        .map_err(shared_mailbox_refused),
                    Err(error) => Err(error_text(&error).into()),
                };
                // Said only while the same account's page is shown.
                if this.shared_for.as_deref() == Some(account.as_str()) {
                    match added {
                        Ok(()) => {
                            this.shared_address
                                .update(cx, |input, cx| input.set(String::new(), 0, cx));
                            // Ready for another.
                            this.pending_focus =
                                Some(this.shared_address.read(cx).focus_handle(cx));
                        }
                        Err(why) => this.shared_error = Some(why),
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Keep mail on this Mac for: the choices right under its name (and `detail`), how far
    /// the mail is (`hint`, and `bar` while messages download) under them. For every
    /// account (`account` `None`, Privacy) or one (its page).
    #[allow(clippy::too_many_arguments)]
    fn keep_mail_row(
        &mut self,
        t: &Theme,
        id: &'static str,
        account: Option<String>,
        keep: nimbra_core::mailstore::Window,
        detail: &str,
        kept: super::kept::KeptHint,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        use nimbra_core::mailstore::Window;
        const WINDOWS: [Window; 8] = Window::ALL;
        let keep_options = [
            t!("settings-keep-weeks", n = 1),
            t!("settings-keep-months", n = 1),
            t!("settings-keep-months", n = 3),
            t!("settings-keep-months", n = 6),
            t!("settings-keep-years", n = 1),
            t!("settings-keep-years", n = 2),
            t!("settings-keep-years", n = 5),
            t!("settings-keep-everything"),
        ];
        let choice = self.choice_named(
            t,
            id,
            "",
            &t!("settings-keep-mail"),
            false,
            &keep_options.iter().map(|o| o.as_ref()).collect::<Vec<_>>(),
            WINDOWS.iter().position(|w| *w == keep).unwrap_or_default(),
            cx,
            move |this, i, cx| {
                let account = account.clone();
                this.owner.update(cx, |n, cx| {
                    n.set_keep_mail(account.as_deref(), WINDOWS[i], cx)
                });
            },
        );
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(dp(10.))
            .px(dp(16.))
            .py(dp(12.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(dp(2.))
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .child(t!("settings-keep-mail").to_string()),
                    )
                    .when(!detail.is_empty(), |d| {
                        d.child(meta(detail.to_string(), t.text3))
                    }),
            )
            .child(choice)
            .when(
                !kept.hint.is_empty() || kept.bar.is_some() || kept.paused.is_some(),
                |d| d.child(kept_status(t, kept)),
            )
            .into_any_element()
    }

    /// An account's page › Storage: how long its mail is kept here and how far, its mail
    /// on this device against the drive (once measured), and Clear for it alone.
    fn account_storage(
        &mut self,
        t: &Theme,
        account: &str,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let usage = self.usage(cx)?;
        let keep_row = {
            let owner = self.owner.read(cx);
            let keep = owner.settings.keep_mail_of(account);
            let kept = owner.kept_hint(account);
            let id = Some(account.to_string());
            self.keep_mail_row(t, "keep-mail-account", id, keep, "", kept, cx)
        };
        let mine = usage.of(account).copied().unwrap_or_default();
        let size = crate::storage::size(mine.bytes);
        let detail = match mine.kept {
            Some(kept) if kept.threads > 0 => {
                let date = kept
                    .oldest_ms
                    .map(|ms| crate::when::millis(ms, crate::when::MONTH_YEAR))
                    .unwrap_or_default();
                if date.is_empty() {
                    messages(kept.messages)
                } else {
                    t!(
                        "settings-account-storage-detail",
                        messages = messages(kept.messages),
                        date = date
                    )
                    .to_string()
                }
            }
            Some(_) => t!("settings-account-storage-nothing").to_string(),
            None => String::new(),
        };
        let here = t!("settings-account-storage-here");
        let used_row = match usage.drive {
            Some(drive) => {
                let others = usage.bytes().saturating_sub(mine.bytes);
                storage_row(
                    t,
                    &here,
                    &detail,
                    &size,
                    storage_parts(
                        t,
                        (
                            mine.bytes,
                            t!("settings-storage-this-account", size = size.as_str()).to_string(),
                        ),
                        (usage.accounts.len() > 1).then(|| {
                            (
                                others,
                                t!(
                                    "settings-storage-other-accounts",
                                    size = crate::storage::size(others)
                                )
                                .to_string(),
                            )
                        }),
                        drive,
                    ),
                )
            }
            None => row(
                t,
                &here,
                &detail,
                div()
                    .id("account-size")
                    .role(Role::Label)
                    .spoken(here.clone(), format!("{size}\n{detail}"))
                    .font_weight(FontWeight::MEDIUM)
                    .child(size.clone()),
            ),
        };
        let armed = self.is_armed("clear-account");
        let id = account.to_string();
        let clear_row = row(
            t,
            &setting!(
                Accounts,
                "account-clear",
                "settings-account-clear",
                keywords = ["cache", "free space", "storage"],
                target_id = edit_account_target,
                available = has_account
            )
            .label(),
            &t!("settings-account-clear-detail", size = size.as_str()),
            button(
                t,
                ButtonKind::Secondary,
                &if armed {
                    t!("settings-clear-armed")
                } else {
                    t!("settings-clear-button")
                },
                None,
            )
            .id("clear-account")
            .a11y_button(if armed {
                t!("settings-clear-armed")
            } else {
                t!("settings-clear-button")
            })
            .in_row(
                &t!("settings-account-clear"),
                &t!("settings-account-clear-detail", size = size.as_str()),
            )
            .stop(self.stops.get("clear-account", cx), t)
            .press_soft()
            .when(armed, |d| d.text_color(t.rose))
            .on_click(cx.listener(move |this, _, _, cx| {
                if this.arm("clear-account", cx) {
                    let id = id.clone();
                    this.owner.update(cx, |n, cx| n.clear_account_mail(id, cx));
                    this.forget_usage();
                }
            })),
        );
        Some(group(
            t,
            Some(
                &setting!(
                    Accounts,
                    "account-storage",
                    "settings-account-storage",
                    keywords = ["retention", "offline"],
                    target_id = edit_account_target,
                    available = has_account
                )
                .label(),
            ),
            vec![keep_row, used_row, clear_row],
        ))
    }

    /// The name field holds the shown account's name.
    fn sync_own_name(&mut self, account: &crate::settings::AccountRef, cx: &mut Context<Self>) {
        if self.own_name_for.as_deref() == Some(account.id.as_str()) {
            return;
        }
        // Set before the text, so the change it makes is kept for this account.
        self.own_name_for = Some(account.id.clone());
        let name = account.name.clone();
        self.own_name
            .update(cx, |input, cx| input.set(name, usize::MAX, cx));
    }

    /// The Always Bcc field holds the shown account's addresses.
    fn sync_always_bcc(&mut self, account: &str, cx: &mut Context<Self>) {
        if self.always_bcc_for.as_deref() == Some(account) {
            return;
        }
        self.always_bcc_for = Some(account.to_string());
        let text = self
            .owner
            .read(cx)
            .settings
            .always_bcc_of(account)
            .join(", ");
        self.always_bcc
            .update(cx, |input, cx| input.set(text, usize::MAX, cx));
    }

    /// Composing › Addresses: the account, its aliases (Remove for those typed, "From
    /// Gmail" for Gmail's), and a row to add one; with the caption under the card. A Gmail
    /// account lists what Gmail has and points to Gmail's settings to add one instead.
    fn addresses(&mut self, t: &Theme, cx: &mut Context<Self>) -> (Vec<AnyElement>, SharedString) {
        let Some(account) = self.alias_account(cx) else {
            return (
                vec![note_row(
                    t,
                    &t!("settings-no-account"),
                    &t!("settings-addresses-no-account"),
                )],
                SharedString::default(),
            );
        };
        // Gmail's own API lists the addresses; IMAP and Microsoft have them typed in, and a
        // JMAP server lists its identities, with others typed in too.
        let kind = account.kind();
        let gmail = kind == AccountKind::Gmail;
        // Proton lists its addresses as a JMAP server does.
        let jmap = matches!(kind, AccountKind::Jmap | AccountKind::Proton);
        let server_name = provider_of(&account).1;
        let placeholder = alias_placeholder(&account.email);
        if self.alias_placeholder_for.as_deref() != Some(placeholder.as_str()) {
            self.alias_address
                .update(cx, |input, cx| input.set_placeholder(&placeholder, cx));
            self.alias_placeholder_for = Some(placeholder);
        }
        let n = self.owner.read(cx);
        let several = n.settings.accounts.len() >= 2;
        let photo = n.photos.get(&account.id).cloned();
        let field = self.account_field(
            t,
            AccountPick::Addresses,
            &account.email,
            photo.as_ref(),
            several,
            cx,
        );
        let account_detail = if gmail {
            t!("settings-addresses-account-gmail")
        } else if jmap {
            t!("settings-addresses-account-jmap")
        } else {
            t!("settings-addresses-account-other")
        };
        // Named by its row; with one account, the address it shows.
        let field = if several {
            field.spoken(t!("settings-addresses-account"), account_detail.clone())
        } else {
            field.in_row(&t!("settings-addresses-account"), &account_detail)
        };
        let mut rows = vec![row(
            t,
            &t!("settings-addresses-account"),
            &account_detail,
            field,
        )];
        // The name on mail from the account's own address. Gmail sets its own (Send mail
        // as), so it has none here.
        if !gmail {
            self.sync_own_name(&account, cx);
            let focus = self.own_name.read(cx).focus_handle(cx);
            let name_label = setting!(
                Composing,
                "sender-name",
                "settings-addresses-name",
                "settings-addresses-name-detail",
                keywords = ["sender", "from"],
                target_id = |_| "addresses".into(),
                available = |n| n
                    .settings
                    .accounts
                    .iter()
                    .any(|a| a.kind() != AccountKind::Gmail)
            )
            .label();
            self.own_name
                .update(cx, |input, _| input.set_label(name_label.clone()));
            rows.push(row(
                t,
                &name_label,
                &t!("settings-addresses-name-detail"),
                div()
                    .relative()
                    .flex()
                    .items_center()
                    .w(dp(220.))
                    .min_w(dp(0.))
                    .flex_shrink(1.)
                    .h(dp(34.))
                    .px(dp(12.))
                    .rounded(dp(9.))
                    .bg(t.hover)
                    .border_1()
                    .border_color(t.border)
                    .child(div().w_full().child(self.own_name.clone()))
                    .child(self.stops.reveal_for(&focus, 9., t)),
            ));
        }
        // Always Bcc: every account has it, Gmail's too, for all its addresses.
        self.sync_always_bcc(&account.id, cx);
        let focus = self.always_bcc.read(cx).focus_handle(cx);
        let bcc_label = setting!(
            Composing,
            "always-bcc",
            "settings-always-bcc",
            "settings-always-bcc-detail",
            keywords = ["bcc", "copy", "archive", "crm"],
            target_id = |_| "addresses".into(),
            available = |n| !n.settings.accounts.is_empty()
        )
        .label();
        self.always_bcc
            .update(cx, |input, _| input.set_label(bcc_label.clone()));
        rows.push(row(
            t,
            &bcc_label,
            &t!("settings-always-bcc-detail"),
            div()
                .relative()
                .flex()
                .items_center()
                .w(dp(220.))
                .min_w(dp(0.))
                .flex_shrink(1.)
                .h(dp(34.))
                .px(dp(12.))
                .rounded(dp(9.))
                .bg(t.hover)
                .border_1()
                .border_color(t.border)
                .child(div().w_full().child(self.always_bcc.clone()))
                .child(self.stops.reveal_for(&focus, 9., t)),
        ));
        // Gmail's reply-to address for the account's own address.
        if !account.own.reply_to.is_empty() {
            rows.push(row(
                t,
                &account.email,
                &t!(
                    "settings-addresses-reply-to",
                    address = &account.own.reply_to
                ),
                pill(t, &t!("settings-addresses-from-gmail"), t.violet)
                    .id("own-address")
                    // The row in words: the address, where replies go, and where from.
                    .role(Role::Label)
                    .aria_label(account.email.clone())
                    .when_speaking(|d| {
                        d.aria_description(format!(
                            "{}\n{}",
                            t!(
                                "settings-addresses-reply-to",
                                address = &account.own.reply_to
                            ),
                            t!("settings-addresses-from-gmail")
                        ))
                    }),
            ));
        }
        for (i, alias) in account.aliases.iter().enumerate() {
            // What Gmail says of it: where replies go, whether new mail starts from it, and
            // when its mail may fail DMARC (`AccountRef::sent_unaligned`).
            let unaligned = account.sent_unaligned(alias);
            // The address for a screen reader, what Gmail says of it as its description.
            let said = if !speaking() {
                String::new()
            } else {
                [
                    alias.name.clone(),
                    if alias.reply_to.is_empty() {
                        String::new()
                    } else {
                        t!("settings-addresses-reply-to", address = &alias.reply_to).to_string()
                    },
                    if alias.gmail_default {
                        t!("settings-addresses-gmail-default").to_string()
                    } else {
                        String::new()
                    },
                    match alias.source {
                        crate::settings::AliasSource::Gmail if alias.relay.is_empty() => {
                            t!("settings-addresses-from-gmail").to_string()
                        }
                        crate::settings::AliasSource::Gmail => {
                            t!("settings-addresses-via", server = &alias.relay).to_string()
                        }
                        crate::settings::AliasSource::Jmap
                        | crate::settings::AliasSource::Proton => {
                            t!("settings-addresses-from-server", server = &server_name).to_string()
                        }
                        crate::settings::AliasSource::Typed => String::new(),
                    },
                    if unaligned {
                        t!("settings-addresses-unaligned").to_string()
                    } else {
                        String::new()
                    },
                ]
                .into_iter()
                .filter(|line| !line.is_empty())
                .collect::<Vec<_>>()
                .join("\n")
            };
            let label = div()
                .id(("alias", i))
                .role(Role::Label)
                .aria_label(alias.address.clone())
                .described(said)
                .flex()
                .flex_col()
                .gap(dp(2.))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .truncate()
                        .child(alias.address.clone()),
                )
                .when(!alias.name.is_empty(), |d| {
                    d.child(meta(alias.name.clone(), t.text3))
                })
                .when(!alias.reply_to.is_empty(), |d| {
                    d.child(meta(
                        t!("settings-addresses-reply-to", address = &alias.reply_to),
                        t.text3,
                    ))
                })
                .when(alias.gmail_default, |d| {
                    d.child(meta(t!("settings-addresses-gmail-default"), t.text3))
                })
                .into_any_element();
            let control = match alias.source {
                // Listed by Gmail. Its pill says how its mail goes when Gmail hands it to
                // another SMTP server; sent by Gmail itself, it is just "From Gmail".
                crate::settings::AliasSource::Gmail => {
                    if alias.relay.is_empty() {
                        pill(
                            t,
                            &t!("settings-addresses-from-gmail"),
                            if unaligned { t.amber } else { t.violet },
                        )
                        .into_any_element()
                    } else {
                        pill(
                            t,
                            &t!("settings-addresses-via", server = &alias.relay),
                            t.violet,
                        )
                        .max_w(dp(220.))
                        .overflow_hidden()
                        .into_any_element()
                    }
                }
                crate::settings::AliasSource::Jmap | crate::settings::AliasSource::Proton => pill(
                    t,
                    &t!("settings-addresses-from-server", server = &server_name),
                    t.violet,
                )
                .into_any_element(),
                crate::settings::AliasSource::Typed => {
                    let (id, address) = (account.id.clone(), alias.address.clone());
                    icon_button(t, "trash")
                        .id(("alias-remove", i))
                        .role(Role::Button)
                        .aria_description(alias.address.clone())
                        .stop(self.stops.get(("alias-remove", i), cx), t)
                        .press(t)
                        .labelled_tip(t.dark, t!("settings-addresses-remove"), "")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.remove_alias(id.clone(), address.clone(), cx)
                        }))
                        .into_any_element()
                }
            };
            let line = row_with(t, label, "", control);
            // Its mail may be treated as spam: a callout across the row, under it.
            rows.push(if unaligned {
                div()
                    .flex()
                    .flex_col()
                    .child(line)
                    .child(div().px(dp(16.)).pb(dp(12.)).child(crate::ui::callout(
                        t,
                        t.amber,
                        t!("settings-addresses-unaligned"),
                        None,
                    )))
                    .into_any_element()
            } else {
                line
            });
        }
        if gmail {
            rows.push(row(
                t,
                &setting!(
                    Composing,
                    "address-add",
                    "settings-addresses-add-gmail",
                    keywords = ["alias", "identity", "send as"],
                    target_id = |_| "addresses".into(),
                    available = |n| !n.settings.accounts.is_empty()
                )
                .label(),
                &t!("settings-addresses-add-gmail-detail"),
                button(
                    t,
                    ButtonKind::Secondary,
                    &t!("settings-addresses-open-gmail"),
                    None,
                )
                .id("alias-gmail")
                .a11y_button(t!("settings-addresses-open-gmail"))
                .in_row(
                    &t!("settings-addresses-add-gmail"),
                    &t!("settings-addresses-add-gmail-detail"),
                )
                .stop(self.stops.get("alias-gmail", cx), t)
                .press_soft()
                .on_click(|_, _, cx| cx.open_url(GMAIL_SEND_AS)),
            ));
            return (rows, t!("settings-addresses-caption-gmail"));
        }
        let error = self.alias_error;
        let input = |input: &Entity<TextInput>, invalid: bool| {
            div()
                .flex()
                .items_center()
                .h(dp(34.))
                .px(dp(12.))
                .rounded(dp(9.))
                .bg(t.hover)
                .border_1()
                .border_color(if invalid {
                    t.rose.opacity(0.4)
                } else {
                    t.border
                })
                .child(div().w_full().child(input.clone()))
        };
        let address_focus = self.alias_address.read(cx).focus_handle(cx);
        self.alias_address.update(cx, |input, _| {
            input.set_label(t!("settings-addresses-add-gmail"));
        });
        let name_focus = self.alias_name.read(cx).focus_handle(cx);
        rows.push(
            div()
                .flex()
                .flex_col()
                .gap(dp(8.))
                .px(dp(16.))
                .py(dp(14.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(dp(8.))
                        .child(
                            input(&self.alias_address, error.is_some())
                                .flex_1()
                                .min_w(dp(0.))
                                .relative()
                                .child(self.stops.reveal_for(&address_focus, 9., t)),
                        )
                        .child(
                            input(&self.alias_name, false)
                                .flex_none()
                                .w(dp(150.))
                                .relative()
                                .child(self.stops.reveal_for(&name_focus, 9., t)),
                        )
                        .child(
                            button(
                                t,
                                ButtonKind::Secondary,
                                &t!("settings-addresses-add"),
                                None,
                            )
                            .id("alias-add")
                            .a11y_button(t!("settings-addresses-add"))
                            .stop(self.stops.get("alias-add", cx), t)
                            .h(dp(34.))
                            .press_soft()
                            .on_click(cx.listener(|this, _, _, cx| this.add_alias(cx))),
                        ),
                )
                .children(error.map(|refused| {
                    // Why the address was refused, said as it shows.
                    meta(alias_refused(refused), t.error)
                        .id("alias-error")
                        .role(Role::Alert)
                        .aria_live(gpui::Live::Assertive)
                        .aria_label(alias_refused(refused))
                }))
                .into_any_element(),
        );
        (
            rows,
            if jmap {
                t!("settings-addresses-caption-jmap")
            } else {
                t!("settings-addresses-caption-other")
            },
        )
    }

    // ------------------------------------------------------------ signatures

    /// The account whose signatures are shown: the one picked, or the default account.
    fn sig_account(&self, cx: &App) -> Option<(String, String)> {
        let n = self.owner.read(cx);
        let accounts = n.signature_accounts();
        let wanted = self
            .sig_account
            .clone()
            .or_else(|| n.settings.default_account().map(str::to_string));
        accounts
            .iter()
            .find(|(id, _)| Some(id) == wanted.as_ref())
            .or(accounts.first())
            .cloned()
    }

    /// The chip shown as picked: the one clicked, or the account's default.
    fn sig_pick(&self, account: &str, cx: &App) -> SigPick {
        let settings = &self.owner.read(cx).settings;
        match &self.sig_pick {
            Some(SigPick::Signature(id))
                if settings
                    .signature(id)
                    .is_some_and(|s| s.shared || s.account == account) =>
            {
                SigPick::Signature(id.clone())
            }
            Some(SigPick::Nothing) => SigPick::Nothing,
            _ => match settings.default_signature(account) {
                Some(s) => SigPick::Signature(s.id.clone()),
                None => match settings.signatures_of(account).next() {
                    // "No signature" is the default, but there are signatures to edit.
                    Some(_) if settings.default_signature.contains_key(account) => SigPick::Nothing,
                    Some(s) => SigPick::Signature(s.id.clone()),
                    None => SigPick::Nothing,
                },
            },
        }
    }

    /// The signature being edited, if a signature (not "No signature") is picked.
    fn sig_editing(&self, cx: &App) -> Option<crate::settings::Signature> {
        let (account, _) = self.sig_account(cx)?;
        match self.sig_pick(&account, cx) {
            SigPick::Signature(id) => self.owner.read(cx).settings.signature(&id).cloned(),
            SigPick::Nothing => None,
        }
    }

    fn pick_signature(&mut self, pick: SigPick, cx: &mut Context<Self>) {
        self.sig_pick = Some(pick);
        self.sig_source = None;
        // The chat is one signature's.
        self.sig_ai = None;
        cx.notify();
    }

    fn pick_account(&mut self, id: String, cx: &mut Context<Self>) {
        self.sig_account = Some(id);
        self.sig_pick = None;
        self.sig_source = None;
        self.sig_ai = None;
        cx.notify();
    }

    /// Changes one signature and saves it.
    fn change_signature(
        &mut self,
        id: &str,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut crate::settings::Signature),
    ) {
        self.owner.update(cx, |n, cx| {
            if let Some(signature) = n.settings.signatures.iter_mut().find(|s| s.id == id) {
                let before = signature.clone();
                change(signature);
                if *signature != before {
                    n.save_settings(cx);
                }
            }
        });
        cx.notify();
    }

    fn new_signature(&mut self, cx: &mut Context<Self>) {
        let Some((account, _)) = self.sig_account(cx) else {
            return;
        };
        let added = self.owner.update(cx, |n, cx| {
            let id = n.settings.add_signature(&account);
            if id.is_some() {
                n.save_settings(cx);
            }
            id
        });
        match added {
            Some(id) => {
                self.sig_mode = SigMode::Text;
                // Its chip comes last: scrolled to, past the others.
                self.sig_scroll_to = Some(id.clone());
                self.pick_signature(SigPick::Signature(id), cx);
                // Named first: the name field takes the keyboard.
                self.pending_focus = Some(self.sig_name.read(cx).focus_handle(cx));
            }
            None => self.owner.update(cx, |n, cx| {
                n.notice = Some(t!(
                    "settings-signature-limit",
                    n = crate::settings::SIGNATURES_PER_ACCOUNT
                ));
                cx.notify();
            }),
        }
    }

    fn make_default_signature(&mut self, id: Option<String>, cx: &mut Context<Self>) {
        let Some((account, _)) = self.sig_account(cx) else {
            return;
        };
        self.set(cx, move |n| {
            n.settings.set_default_signature(&account, id.as_deref())
        });
    }

    fn confirm_delete_signature(&mut self, cx: &mut Context<Self>) {
        if let Some((id, _)) = self.confirm_delete.take() {
            self.set(cx, |n| n.settings.delete_signature(&id));
            self.sig_pick = None;
            self.sig_source = None;
        }
        self.dialog_closed();
        cx.notify();
    }

    fn cancel_delete_signature(&mut self, cx: &mut Context<Self>) {
        self.confirm_delete = None;
        self.dialog_closed();
        cx.notify();
    }

    fn name_changed(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.sig_name_for.clone() else {
            return;
        };
        let name = crate::signature::clean_name(&self.sig_name.read(cx).text());
        self.change_signature(&id, cx, |s| s.name = name);
    }

    /// The name field holds the picked signature's name.
    fn sync_name(&mut self, editing: Option<&crate::settings::Signature>, cx: &mut Context<Self>) {
        let id = editing.map(|s| s.id.clone());
        if self.sig_name_for == id {
            return;
        }
        self.sig_name_for = id;
        let name = editing.map(|s| s.name.clone()).unwrap_or_default();
        self.sig_name
            .update(cx, |input, cx| input.set(name, usize::MAX, cx));
    }

    /// An account's photo and address in a field; with several accounts, a click opens the
    /// list to pick another (for `pick`).
    fn account_field(
        &self,
        t: &Theme,
        pick: AccountPick,
        email: &str,
        photo: Option<&std::sync::Arc<gpui::Image>>,
        several: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let initials =
            crate::data::account_initials_of(&self.owner.read(cx).settings.accounts, email);
        let face = super::menus::account_face(&initials, email, photo, 24.);
        let anchor = match pick {
            AccountPick::Signatures => self.sig_anchor.clone(),
            AccountPick::SendFrom => self.send_anchor.clone(),
            AccountPick::Addresses => self.alias_anchor.clone(),
        };
        let field_id = match pick {
            AccountPick::Signatures => "signature-account",
            AccountPick::SendFrom => "send-from-account",
            AccountPick::Addresses => "addresses-account",
        };
        let expanded = self.sig_picker.is_some() && self.list_from == Some(field_id);
        div()
            .id(field_id)
            // The account picked, as a pop-up list for a screen reader once there are
            // several (its row names it).
            .when(several, |d| {
                d.role(Role::ComboBox)
                    .when_speaking(|d| d.aria_value(email.to_string()))
                    .aria_expanded(expanded)
            })
            .when(!several, |d| {
                d.role(Role::Label)
                    .when_speaking(|d| d.aria_label(email.to_string()))
            })
            .when(several, |d| d.stop(self.stops.get(field_id, cx), t))
            .relative()
            .flex()
            .items_center()
            .gap(dp(10.))
            // As wide as the address, up to a limit (a longer one ends in "…").
            .max_w(dp(320.))
            .h(dp(36.))
            .pl(dp(6.))
            .pr(dp(10.))
            .rounded(dp(9.))
            .bg(t.hover)
            .border_1()
            .border_color(t.border)
            .child(face)
            .child(
                div()
                    .flex_initial()
                    .min_w(dp(0.))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(email.to_string()),
            )
            .when(several, |d| {
                d.cursor_pointer()
                    .hover(|s| s.border_color(t.border_strong))
                    .press(t)
                    .child(icon("down", 14., t.text2))
                    .child(
                        gpui::canvas(
                            move |bounds, _, _| {
                                anchor.set((
                                    from_screen(bounds.origin.x),
                                    from_screen(bounds.origin.y + bounds.size.height),
                                    from_screen(bounds.size.width),
                                ));
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .inset_0(),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.list_from = Some(field_id);
                        this.toggle_account_picker(pick, window, cx)
                    }))
            })
    }

    /// Account, chips, the picked signature's name and actions, and its editor.
    fn signatures(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some((account, email)) = self.sig_account(cx) else {
            return vec![note_row(
                t,
                &t!("settings-no-account"),
                &t!("settings-signatures-no-account"),
            )];
        };
        let pick = self.sig_pick(&account, cx);
        let editing = self.sig_editing(cx);
        self.sync_name(editing.as_ref(), cx);
        let n = self.owner.read(cx);
        let sharing = setting!(
            Composing,
            "sig-shared",
            "settings-signature-shared",
            "settings-signature-shared-detail",
            target_id = |_| "signatures".into(),
            available = |n| n.signature_accounts().len() >= 2,
        );
        let several = sharing.is_available(n);
        let photo = n.photos.get(&account).cloned();
        let list: Vec<(String, String, bool)> = n
            .settings
            .signatures_of(&account)
            .map(|s| (s.id.clone(), s.name.clone(), s.shared))
            .collect();
        let default_id = n.settings.default_signature(&account).map(|s| s.id.clone());
        let hover = t.hover;

        // The account: its photo and address, and with several a list to pick another.
        let field = self.account_field(
            t,
            AccountPick::Signatures,
            &email,
            photo.as_ref(),
            several,
            cx,
        );
        let account_detail = if several {
            t!("settings-signatures-account")
        } else {
            SharedString::default()
        };
        let field = if several {
            field.spoken(t!("settings-addresses-account"), account_detail.clone())
        } else {
            field.in_row(&t!("settings-addresses-account"), "")
        };
        let account_row = row(t, &t!("settings-addresses-account"), &account_detail, field);

        // The chips: "No signature", each signature (the default marked), and New.
        let chip = |id: SharedString, label: String, on: bool, default: bool, shared: bool| {
            // A radio button for a screen reader: picked or not, and whether it is the
            // default or in every account.
            let said = if !speaking() {
                String::new()
            } else {
                [
                    default.then(|| t!("settings-signature-default")),
                    shared.then(|| t!("settings-signature-shared")),
                ]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join("\n")
            };
            div()
                .id(id)
                .role(Role::RadioButton)
                .aria_label(label.clone())
                .described(said)
                .aria_toggled(on.into())
                .aria_selected(on)
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(6.))
                .h(dp(28.))
                .px(dp(11.))
                .rounded_full()
                .border_1()
                .cursor_pointer()
                .text_size(dp(12.5))
                .font_weight(FontWeight::MEDIUM)
                .when(on, |d| {
                    d.bg(t.selected)
                        .border_color(t.violet.opacity(0.55))
                        .text_color(t.text)
                })
                .when(!on, |d| {
                    d.bg(t.hover)
                        .border_color(t.border)
                        .text_color(t.text2)
                        .hover(move |s| s.bg(hover).text_color(t.text))
                })
                .press(t)
                .when(default, |d| {
                    d.child(div().size(dp(6.)).rounded_full().bg(t.violet))
                })
                // Shared with every account.
                .when(shared, |d| {
                    d.child(icon("users", 12., if on { t.text } else { t.text3 }))
                })
                .child(label)
                .when(default, |d| {
                    d.child(meta(t!("settings-signature-default"), t.text3))
                })
        };
        let none_is_default = default_id.is_none();
        // New signature first: a framed button, not a chip, as it makes one rather than
        // picks one. As tall as the chips, and scrolled with them.
        let mut chips: Vec<AnyElement> = vec![
            button(
                t,
                ButtonKind::Secondary,
                &setting!(
                    Composing,
                    "sig-new",
                    "settings-signature-new",
                    keywords = ["signature"],
                    available = |n| !n.signature_accounts().is_empty()
                )
                .label(),
                None,
            )
            .id("sig-new")
            .map(|b| setting_button(b, "sig-new"))
            .stop(self.stops.get("sig-new", cx), t)
            .h(dp(28.))
            .py(dp(0.))
            .px(dp(12.))
            .text_size(dp(12.5))
            .press_soft()
            .on_click(cx.listener(|this, _, _, cx| {
                if !this.sig_dragged {
                    this.new_signature(cx)
                }
            }))
            .into_any_element(),
            chip(
                "sig-none".into(),
                t!("settings-signature-none").to_string(),
                pick == SigPick::Nothing,
                none_is_default,
                false,
            )
            .stop(self.stops.get("sig-none", cx).pill(), t)
            .on_click(cx.listener(|this, _, _, cx| {
                if !this.sig_dragged {
                    this.pick_signature(SigPick::Nothing, cx)
                }
            }))
            .into_any_element(),
        ];
        let scroll_to = self.sig_scroll_to.take();
        for (id, name, shared) in &list {
            if scroll_to.as_ref() == Some(id) {
                // Its place in the row, after New signature and No signature.
                self.sig_chips_scroll.scroll_to_item(chips.len());
            }
            let on = pick == SigPick::Signature(id.clone());
            let default = default_id.as_ref() == Some(id);
            let picked = id.clone();
            chips.push(
                chip(
                    format!("sig-{id}").into(),
                    signature_name(name).to_string(),
                    on,
                    default,
                    *shared,
                )
                .stop(
                    self.stops
                        .get(SharedString::from(format!("sig-{id}")), cx)
                        .pill(),
                    t,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if !this.sig_dragged {
                        this.pick_signature(SigPick::Signature(picked.clone()), cx)
                    }
                }))
                .into_any_element(),
            );
        }
        // One line, scrolled sideways; the chips fade out under an edge that has more past
        // it (in the card's colour), as the search panel's accounts do.
        let scroll = &self.sig_chips_scroll;
        let offset = from_screen(-scroll.offset().x);
        let max = from_screen(scroll.max_offset().x);
        let edge = |left: bool| {
            let clear = Hsla { a: 0., ..t.raised };
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .w(dp(40.))
                .when(left, |d| d.left_0().bg(gradient(90., t.raised, clear)))
                .when(!left, |d| d.right_0().bg(gradient(270., t.raised, clear)))
        };
        let chips_row = div()
            .relative()
            .child(
                div()
                    .id("sig-chips")
                    .role(Role::RadioGroup)
                    .aria_label(t!("settings-signatures"))
                    .flex()
                    .items_center()
                    .gap(dp(8.))
                    .px(dp(16.))
                    .py(dp(12.))
                    .overflow_x_scroll()
                    .track_scroll(scroll)
                    // Click and drag scrolls it too (a mouse has no sideways wheel).
                    .when(self.sig_drag.as_ref().is_some_and(|d| d.moved), |d| {
                        d.cursor(gpui::CursorStyle::ClosedHand)
                    })
                    .on_mouse_down(
                        gpui::MouseButton::Left,
                        cx.listener(|this, event: &gpui::MouseDownEvent, _, _| {
                            this.sig_dragged = false;
                            this.sig_drag = Some(crate::drag_scroll::DragScroll::start(
                                event.position.x,
                                &this.sig_chips_scroll,
                            ));
                        }),
                    )
                    .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                        if event.pressed_button != Some(gpui::MouseButton::Left) {
                            this.sig_drag = None;
                            return;
                        }
                        let handle = this.sig_chips_scroll.clone();
                        if let Some(drag) = &mut this.sig_drag {
                            let moved = drag.follow(event.position.x, &handle);
                            this.sig_dragged |= drag.moved;
                            if moved || drag.moved {
                                cx.notify();
                            }
                        }
                    }))
                    .on_mouse_up(
                        gpui::MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            this.sig_drag = None;
                            cx.notify();
                        }),
                    )
                    .on_mouse_up_out(
                        gpui::MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            this.sig_drag = None;
                            cx.notify();
                        }),
                    )
                    .on_scroll(cx.listener(|_, event: &gpui::ScrollEvent, window, cx| {
                        // A sideways swipe is the row's alone: the row has scrolled by now
                        // (GPUI runs its own scrolling first), and the page under it must not
                        // take the swipe's small vertical part and bob up and down.
                        let delta = event.delta.pixel_delta(window.line_height());
                        if delta.x.abs() > delta.y.abs() {
                            cx.stop_propagation();
                        }
                        cx.notify();
                    }))
                    .children(chips),
            )
            .when(offset > 0.5, |d| d.child(edge(true)))
            .when(max - offset > 0.5, |d| d.child(edge(false)))
            .into_any_element();

        let mut rows = vec![account_row, chips_row];
        match &editing {
            None => {
                let detail = if list.is_empty() {
                    t!("settings-signature-none-detail-empty")
                } else {
                    t!("settings-signature-none-detail")
                };
                let control = if none_is_default {
                    pill(t, &t!("settings-signature-default"), t.violet)
                        .id("sig-none-is-default")
                        .role(Role::Label)
                        .aria_label(t!("settings-signature-none"))
                        .when_speaking(|d| {
                            d.aria_description(format!(
                                "{}\n{detail}",
                                t!("settings-signature-default")
                            ))
                        })
                        .into_any_element()
                } else {
                    button(
                        t,
                        ButtonKind::Secondary,
                        &setting!(
                            Composing,
                            "signature-default",
                            "settings-signature-make-default",
                            keywords = ["signature"],
                            target_id = |_| "signatures".into(),
                            available = |n| !n.signature_accounts().is_empty()
                        )
                        .label(),
                        None,
                    )
                    .id("sig-none-default")
                    .a11y_button(t!("settings-signature-make-default"))
                    .in_row(&t!("settings-signature-none"), &detail)
                    .stop(self.stops.get("sig-none-default", cx), t)
                    .press_soft()
                    .on_click(cx.listener(|this, _, _, cx| this.make_default_signature(None, cx)))
                    .into_any_element()
                };
                rows.push(row(t, &t!("settings-signature-none"), &detail, control));
            }
            Some(signature) => {
                rows.push(self.signature_header(t, cx));
                // With several accounts: one signature for all of them.
                if several {
                    let (id, shared, from) =
                        (signature.id.clone(), signature.shared, account.clone());
                    rows.push(self.toggle(t, sharing, shared, cx, move |n| {
                        n.settings.set_signature_shared(&id, !shared, &from)
                    }));
                }
                rows.push(self.signature_editor(t, signature, default_id.as_ref(), cx));
                rows.extend(self.signature_picture_rows(t, signature, cx));
            }
        }
        rows
    }

    /// The picked signature's name: a small label, the field under it, full width.
    fn signature_header(&mut self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        self.sig_name.update(cx, |input, _| {
            input.set_label(t!("settings-signature-name"));
        });
        div()
            .flex()
            .flex_col()
            .gap(dp(8.))
            .px(dp(16.))
            .py(dp(12.))
            .child(div().pl(dp(4.)).child(overline(
                crate::i18n::upper(&t!("settings-signature-name")),
                t.text3,
            )))
            .child(
                // The size of every text field (Add account's).
                div()
                    .flex()
                    .items_center()
                    .h(dp(40.))
                    .px(dp(12.))
                    .rounded(dp(10.))
                    .bg(t.hover)
                    .border_1()
                    .border_color(t.border)
                    .text_size(dp(14.))
                    .child(div().w_full().child(self.sig_name.clone()))
                    .relative()
                    .child(
                        self.stops
                            .reveal_for(&self.sig_name.read(cx).focus_handle(cx), 10., t),
                    ),
            )
            .into_any_element()
    }

    /// Make default (or the Default badge), `refresh` (Refresh images, in Preview) and
    /// Delete, for the picked signature.
    fn signature_actions(
        &self,
        t: &Theme,
        signature: &crate::settings::Signature,
        default_id: Option<&String>,
        refresh: Option<Stateful<Div>>,
        cx: &mut Context<Self>,
    ) -> Div {
        let is_default = default_id == Some(&signature.id);
        let id = signature.id.clone();
        let delete = (signature.id.clone(), signature.name.clone());
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(8.))
            .child(if is_default {
                pill(t, &t!("settings-signature-default"), t.violet)
                    .id("sig-is-default")
                    .role(Role::Label)
                    .aria_label(t!("settings-signature-default"))
                    .into_any_element()
            } else {
                button(
                    t,
                    ButtonKind::Secondary,
                    &t!("settings-signature-make-default"),
                    None,
                )
                .id("sig-default")
                .a11y_button(t!("settings-signature-make-default"))
                .aria_description(signature_name(&signature.name).to_string())
                .stop(self.stops.get("sig-default", cx), t)
                .press_soft()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.make_default_signature(Some(id.clone()), cx)
                }))
                .into_any_element()
            })
            .children(refresh)
            .child(
                div()
                    .id("sig-delete")
                    .role(Role::Button)
                    .aria_description(signature_name(&signature.name).to_string())
                    .stop(self.stops.get("sig-delete", cx), t)
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(dp(32.))
                    .rounded(dp(8.))
                    .border_1()
                    .border_color(t.border)
                    .cursor_pointer()
                    .hover({
                        let rose = t.rose;
                        move |s| s.bg(rose.opacity(0.1)).border_color(rose.opacity(0.35))
                    })
                    .press_soft()
                    .labelled_tip(
                        t.dark,
                        setting!(
                            Composing,
                            "signature-delete",
                            "settings-signature-delete",
                            target_id = |_| "signatures".into(),
                            available = |n| !n.settings.signatures.is_empty()
                        )
                        .label(),
                        "",
                    )
                    .child(icon("trash", 15., t.rose))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.confirm_delete = Some(delete.clone());
                        this.dialog_return = Some(this.stops.handle("sig-delete", cx));
                        this.pending_focus = Some(this.dialog_focus.clone());
                        cx.notify();
                    })),
            )
    }

    /// Text · HTML · Preview, and the signature in that form.
    fn signature_editor(
        &mut self,
        t: &Theme,
        signature: &crate::settings::Signature,
        default_id: Option<&String>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mode = self.sig_mode;
        let modes = [
            t!("settings-signature-text"),
            setting!(
                Composing,
                "signature-html",
                "settings-signature-html",
                "settings-signature-html-hint",
                keywords = ["signature", "editor"],
                target_id = |_| "signatures".into(),
                available = |n| !n.signature_accounts().is_empty()
            )
            .label(),
            t!("settings-signature-preview"),
        ];
        let switch = self.choice_named(
            t,
            "sig-mode",
            "",
            &t!("settings-signature-mode-a11y"),
            false,
            &modes.iter().map(|m| m.as_ref()).collect::<Vec<_>>(),
            match mode {
                SigMode::Text => 0,
                SigMode::Html => 1,
                SigMode::Preview => 2,
            },
            cx,
            |this, i, cx| {
                this.sig_mode = [SigMode::Text, SigMode::Html, SigMode::Preview][i];
                this.sig_source = None;
                cx.notify();
            },
        );
        let hint = match mode {
            SigMode::Text => t!("settings-signature-text-hint"),
            SigMode::Html => t!("settings-signature-html-hint"),
            SigMode::Preview => t!("settings-signature-preview-hint"),
        };
        // In Preview, pictures not downloaded yet are fetched, and the Preview redrawn once
        // they arrive.
        let sources = crate::signature::image_sources(&signature.html);
        if mode == SigMode::Preview {
            let this = cx.entity().downgrade();
            crate::signature_images::ensure(sources.clone(), cx, move |cx| {
                this.update(cx, |this, cx| {
                    // Shown again, with the pictures that came.
                    this.sig_loaded = None;
                    cx.notify();
                })
                .ok();
            });
        }
        // An icon, framed as Delete beside it is.
        let refresh = (mode == SigMode::Preview && !sources.is_empty()).then(|| {
            let hover = t.hover;
            div()
                .id("sig-refresh-images")
                .role(Role::Button)
                .stop(self.stops.get("sig-refresh-images", cx), t)
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(dp(32.))
                .rounded(dp(8.))
                .border_1()
                .border_color(t.border)
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .press_soft()
                .labelled_tip(t.dark, t!("settings-signature-refresh-images"), "")
                .child(icon("reload", 15., t.text2))
                .on_click(cx.listener(move |_, _, _, cx| {
                    crate::signature_images::forget(&sources);
                    cx.notify();
                }))
        });
        let actions = self.signature_actions(t, signature, default_id, refresh, cx);
        let fits = crate::signature::fits_text_editor(&signature.html);
        // The Preview shows it as it is sent: with its picture.
        let full = signature.full_html();
        let in_view = self.preview_in_view(&full);
        let chat_open = self.sig_ai_open_for(&signature.id);
        // Writing help's sparkles is in the Text toolbar; elsewhere on the switch's line.
        let ai_here = !(mode == SigMode::Text && fits) && !chat_open && Self::sig_ai_available();
        let undo = self.sig_ai_can_undo(&signature.id).then(|| {
            // Framed, as the switch beside it is.
            button(
                t,
                ButtonKind::Secondary,
                &t!("settings-signature-ai-undo"),
                None,
            )
            .py(dp(4.))
            .px(dp(12.))
            .text_size(dp(13.))
            .id("sig-ai-undo")
            .a11y_button(t!("settings-signature-ai-undo"))
            .aria_description(t!("settings-signature-ai-undo-tip"))
            .stop(self.stops.get("sig-ai-undo", cx), t)
            .press_soft()
            .tooltip(tip(t.dark, t!("settings-signature-ai-undo-tip"), ""))
            .on_click(cx.listener(|this, _, _, cx| this.sig_ai_undo(cx)))
        });
        let body = match mode {
            // As tall as what it stands in for: the toolbar and the editor, or the editor.
            _ if chat_open => {
                let toolbar = if mode == SigMode::Text && fits {
                    SIG_TOOLBAR_HEIGHT
                } else {
                    0.
                };
                self.sig_ai_view(t, SIG_EDITOR_HEIGHT + toolbar, cx)
            }
            // The editor is a native web view: this element only reserves its space and
            // tells it where that space is each frame (see `sync_signature_editor`). The
            // Preview is drawn there too, as the message shows the signature and as it is
            // sent.
            SigMode::Text | SigMode::Html | SigMode::Preview
                if mode == SigMode::Html
                    || (mode == SigMode::Text && fits)
                    || (mode == SigMode::Preview && in_view) =>
            {
                let editor = self.sig_editor.clone();
                let drawn = self.sig_editor.clone();
                let editor_focus = self.sig_editor_focus.clone();
                let left = self.sig_editor_left.clone();
                let field = div()
                    .id("sig-editor")
                    // The editor's own web view says what is in it; this holds its focus,
                    // named as the signature.
                    .role(Role::Group)
                    .aria_label(signature_name(&signature.name))
                    .described(hint.clone())
                    .key_context("Editor")
                    .track_focus(&self.sig_editor_focus)
                    .relative()
                    .child(self.stops.reveal_for(&self.sig_editor_focus, 10., t))
                    .h(dp(SIG_EDITOR_HEIGHT))
                    .child(
                        gpui::canvas(
                            move |bounds, window, _| {
                                if let Some(editor) = &editor {
                                    editor.set_scale(window.scale_factor());
                                    // Inset past the frame's rounded corners (radius 10:
                                    // its arc is 3 in at the diagonal), so the square
                                    // native view never covers them; the frame's own
                                    // background, the page's colour, fills the band.
                                    let inset = SIG_EDITOR_INSET;
                                    left.set(f32::from(bounds.origin.x) + inset);
                                    editor.set_bounds(
                                        f32::from(bounds.origin.x) + inset,
                                        f32::from(bounds.origin.y) + inset,
                                        f32::from(bounds.size.width) - 2. * inset,
                                        f32::from(bounds.size.height) - 2. * inset,
                                    );
                                    editor.prepaint(window)
                                } else {
                                    None
                                }
                            },
                            // A native view draws itself; on Linux the app draws it.
                            move |_, hitbox, window, cx| {
                                if let Some(editor) = &drawn {
                                    editor.paint(hitbox, &editor_focus, window, cx);
                                }
                            },
                        )
                        .size_full(),
                    );
                if mode == SigMode::Text {
                    div()
                        .flex()
                        .flex_col()
                        .child(self.signature_toolbar(t, cx))
                        .child(field)
                        .into_any_element()
                } else {
                    field.into_any_element()
                }
            }
            // Kept whole: what the text editor would drop is never loaded into it.
            SigMode::Text => div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(dp(12.))
                .h(dp(SIG_EDITOR_HEIGHT))
                .px(dp(24.))
                .text_color(t.text2)
                .child(t!("settings-signature-html-only"))
                .child(
                    button(
                        t,
                        ButtonKind::Secondary,
                        &t!("settings-signature-edit-html"),
                        None,
                    )
                    .id("sig-to-html")
                    .a11y_button(t!("settings-signature-edit-html"))
                    .aria_description(t!("settings-signature-html-only"))
                    .stop(self.stops.get("sig-to-html", cx), t)
                    .press_soft()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.sig_mode = SigMode::Html;
                        cx.notify();
                    })),
                )
                .into_any_element(),
            SigMode::Html | SigMode::Preview => self.signature_preview(t, &full),
        };
        div()
            .flex()
            .flex_col()
            .gap(dp(10.))
            .px(dp(16.))
            .pt(dp(10.))
            .pb(dp(16.))
            .child(
                // Where the line is too narrow for all of it, what is on the right goes
                // to a line of its own, still on the right, instead of out of the box.
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(dp(8.))
                    .child(div().flex_none().child(switch))
                    .child(
                        div()
                            .ml_auto()
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap(dp(12.))
                            // Writing help first, then its Undo.
                            .when(ai_here, |d| d.child(self.sig_ai_button(t, cx)))
                            .children(undo)
                            // Make default, Refresh images and Delete, on the switch's line.
                            .child(actions),
                    ),
            )
            .child(
                div()
                    .rounded(dp(10.))
                    .border_1()
                    .border_color(if self.sig_focused { t.violet } else { t.border })
                    .bg(t.raised)
                    .overflow_hidden()
                    .child(body),
            )
            // As far from the box as from the bottom of the group (16).
            .child(spoken_text(
                "sig-hint",
                hint.clone(),
                meta(hint, t.text3).mt(dp(6.)),
            ))
            .into_any_element()
    }

    /// The formatting buttons over the signature's text editor, as the composer has them:
    /// what a signature uses (bold, italic, underline, links, clearing), not lists or quotes.
    fn signature_toolbar(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let f = self.sig_format;
        let tool = |id: usize,
                    name: &'static str,
                    label: &'static str,
                    key: &'static str,
                    command: &'static str,
                    active: bool| {
            let hover = t.hover;
            div()
                .id(("sig-format", id))
                .role(Role::Button)
                // Bold, italic, underline and strikethrough say whether they are on.
                .when((2..=5).contains(&id), |d| d.aria_toggled(active.into()))
                .press(t)
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(dp(28.))
                .rounded(dp(7.))
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .when(active, |d| d.bg(t.hover).border_1().border_color(t.border))
                .child(icon(name, 15., if active { t.text } else { t.text2 }))
                .labelled_tip(t.dark, crate::i18n::lookup(label, None), key)
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(editor) = &this.sig_editor {
                        editor.exec(command);
                    }
                    // The keys go back into the signature, where the button acted.
                    this.sig_parked = false;
                    this.pending_focus = Some(this.sig_editor_focus.clone());
                    cx.notify();
                }))
        };
        // A button whose menu the page drops under it (`composer`'s, the same menus).
        let left = self.sig_editor_left.clone();
        let menu_tool = |id: usize, name: &'static str, label: &'static str, menu: &'static str| {
            let left = left.clone();
            let hover = t.hover;
            div()
                .id(("sig-format", id))
                .role(Role::Button)
                .press(t)
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .gap(dp(1.))
                .h(dp(28.))
                .px(dp(5.))
                .rounded(dp(7.))
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .child(icon(name, 15., t.text2))
                .child(icon("down", 10., t.text3))
                .labelled_tip(t.dark, crate::i18n::lookup(label, None), "")
                .on_click(cx.listener(move |this, event: &gpui::ClickEvent, _, cx| {
                    let x = f32::from(event.position().x) - left.get() - 12.;
                    if let Some(editor) = &this.sig_editor {
                        editor.exec(&format!("menu:{menu}:{}", x.max(0.).round()));
                    }
                    this.sig_parked = false;
                    this.pending_focus = Some(this.sig_editor_focus.clone());
                    cx.notify();
                }))
        };
        let gap = || div().w(dp(1.)).h(dp(16.)).mx(dp(4.)).bg(t.border);
        // Nothing to undo (or redo) yet: shown, but faded.
        let dim = |d: Stateful<Div>| d.aria_disabled(true).opacity(0.35).cursor_default();
        // The message's toolbar, but for what a signature has no use for (lists, quotes,
        // indents).
        div()
            .id("sig-toolbar")
            .role(Role::Toolbar)
            .aria_label(t!("settings-signature-text"))
            .flex()
            .flex_wrap()
            .items_center()
            .gap(dp(2.))
            .px(dp(8.))
            .py(dp(5.))
            .border_b_1()
            .border_color(t.border)
            .child(menu_tool(0, "font", "compose-format-font", "font"))
            .child(menu_tool(1, "text-size", "compose-format-size", "size"))
            .child(gap())
            .child(tool(2, "bold", "compose-format-bold", "⌘B", "bold", f[0]))
            .child(tool(
                3,
                "italic",
                "compose-format-italic",
                "⌘I",
                "italic",
                f[1],
            ))
            .child(tool(
                4,
                "underline",
                "compose-format-underline",
                "⌘U",
                "underline",
                f[2],
            ))
            .child(tool(
                5,
                "strikethrough",
                "compose-format-strikethrough",
                "⇧⌘X",
                "strikeThrough",
                f[5],
            ))
            .child(menu_tool(6, "text-color", "compose-format-color", "color"))
            .child(gap())
            .child(tool(7, "link", "compose-format-link", "⌘K", "link", false))
            .child(gap())
            .child(menu_tool(8, "align-left", "compose-format-align", "align"))
            .child(gap())
            .child(tool(
                9,
                "clear-format",
                "compose-format-clear",
                "",
                "removeFormat",
                false,
            ))
            .child(gap())
            .child(tool(10, "undo", "compose-format-undo", "⌘Z", "undo", false).when(!f[6], dim))
            .child(tool(11, "redo", "compose-format-redo", "⇧⌘Z", "redo", false).when(!f[7], dim))
            // Writing help, when it's on: the body becomes its chat.
            .when(Self::sig_ai_available(), |d| {
                d.child(div().flex_1()).child(self.sig_ai_button(t, cx))
            })
    }

    /// The Preview is drawn in the editor's web view, as the message shows the signature:
    /// unless that view can't be made here, or there is nothing to show (the native one
    /// says so).
    fn preview_in_view(&self, html: &str) -> bool {
        !self.sig_editor_failed && !html.trim().is_empty()
    }

    /// The signature drawn natively, as the reader draws mail (when the web view can't
    /// show it). Nothing is fetched: images are placeholders with their description.
    fn signature_preview(&self, t: &Theme, html: &str) -> AnyElement {
        let blocks = crate::rich::from_html(html);
        div()
            .id("sig-preview")
            // The signature as a document, each block read in turn.
            .role(Role::Document)
            .aria_label(t!("settings-signature-preview"))
            .h(dp(SIG_EDITOR_HEIGHT))
            .overflow_y_scroll()
            .px(dp(20.))
            .py(dp(14.))
            .text_size(dp(14.))
            .line_height(dp(22.))
            .when(blocks.is_empty(), |d| {
                d.child(
                    div()
                        .text_color(t.text3)
                        .child(t!("settings-signature-empty")),
                )
            })
            .children(
                blocks
                    .iter()
                    .enumerate()
                    .map(|(i, block)| preview_block(t, i, block)),
            )
            .into_any_element()
    }

    /// The editor is wanted for the picked signature in Text (when it fits) or HTML, while
    /// Composing is shown and no dialog covers it: (signature id, mode).
    fn sig_editor_wanted(&self, cx: &App) -> Option<(String, SigMode)> {
        if self.tab != Tab::Composing
            || self.confirm_delete.is_some()
            || self.confirm_remove.is_some()
        {
            return None;
        }
        let signature = self.sig_editing(cx)?;
        // Writing help's chat stands in its place.
        if self.sig_ai_open_for(&signature.id) {
            return None;
        }
        let shown = match self.sig_mode {
            SigMode::Html => true,
            SigMode::Text => crate::signature::fits_text_editor(&signature.html),
            SigMode::Preview => self.preview_in_view(&signature.full_html()),
        };
        shown.then_some((signature.id, self.sig_mode))
    }

    /// Creates, fills, shows or hides the signature editor to match what is picked.
    fn sync_signature_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(wanted) = self.sig_editor_wanted(cx) else {
            if std::mem::take(&mut self.sig_shown)
                && let Some(editor) = &self.sig_editor
            {
                editor.set_visible(false);
                editor.blur();
            }
            return;
        };
        if self.sig_editor.is_none() && !self.sig_editor_failed {
            let (events, mut incoming) = futures::channel::mpsc::unbounded();
            match crate::editor::EditorView::new(window, events) {
                Some(view) => {
                    self.sig_editor = Some(std::rc::Rc::new(view));
                    cx.spawn(async move |this, cx| {
                        use futures::StreamExt as _;
                        while let Some(event) = incoming.next().await {
                            if this
                                .update(cx, |this, cx| this.signature_editor_event(event, cx))
                                .is_err()
                            {
                                break;
                            }
                        }
                    })
                    .detach();
                }
                None => self.sig_editor_failed = true,
            }
        }
        let Some(editor) = self.sig_editor.clone() else {
            return;
        };
        if !self.sig_editor_ready {
            return;
        }
        // Focus moved from the editor to one of the window's own fields: the web view must
        // give up the keyboard too, or typing would still go there.
        let focused = self.sig_editor_focus.is_focused(window);
        if self.sig_keys && !focused {
            editor.blur();
        }
        if !focused {
            self.sig_parked = false;
        }
        // Tab came to the editor's stop: the keys go into the page.
        if focused && !self.sig_keys && !self.sig_parked {
            editor.focus();
        }
        self.sig_keys = focused && !self.sig_parked;
        if let Some(back) = self.sig_tab.take() {
            crate::ui::set_keyboard_focus(true);
            self.stops.reveal();
            if back {
                window.focus_prev(cx);
            } else {
                window.focus_next(cx);
            }
            // The keys come back to the window now, and its frame stops showing the focus.
            editor.blur();
            self.sig_keys = false;
            self.sig_focused = false;
            cx.notify();
        }
        let dark = self.owner.read(cx).dark;
        if self.sig_editor_dark != Some(dark) {
            let t = Theme::of(dark);
            let css = |color: Hsla| {
                let c = color.to_rgb();
                format!(
                    "rgba({},{},{},{:.3})",
                    (c.r * 255.).round(),
                    (c.g * 255.).round(),
                    (c.b * 255.).round(),
                    c.a
                )
            };
            editor.theme(serde_json::json!({
                "--bg": css(t.raised),
                "--text": css(t.text),
                "--dim": css(t.text3),
                "--accent": css(t.violet),
                "--link": css(t.link()),
                "--line": css(t.border_strong),
                "--shadow": css(t.shadow),
                "--max": "none",
                // 12 from the frame's edge, less the view's inset.
                "--pad": format!("{}px", 12. - SIG_EDITOR_INSET),
            }));
            editor.placeholder(&t!("settings-signature-placeholder"));
            self.sig_editor_dark = Some(dark);
        }
        if self.sig_loaded.as_ref() != Some(&wanted) {
            let (html, full) = self
                .owner
                .read(cx)
                .settings
                .signature(&wanted.0)
                .map(|s| (s.html.clone(), s.full_html()))
                .unwrap_or_default();
            self.sig_session += 1;
            match wanted.1 {
                SigMode::Html => {
                    let text = match &self.sig_source {
                        Some((id, text)) if *id == wanted.0 => text.clone(),
                        _ => crate::signature::source_lines(&html),
                    };
                    editor.source(self.sig_session, &text);
                }
                SigMode::Preview => editor.preview(&crate::signature::for_display(&full)),
                SigMode::Text => self.load_signature_text(self.sig_session, &html),
            }
            if std::mem::take(&mut self.sig_reveal) {
                editor.reveal();
            }
            self.sig_loaded = Some(wanted);
        }
        editor.set_opaque(self.sig_painted);
        if !self.sig_shown {
            editor.set_visible(true);
            self.sig_shown = true;
        }
    }

    fn signature_editor_event(
        &mut self,
        event: crate::editor::EditorEvent,
        cx: &mut Context<Self>,
    ) {
        use crate::editor::EditorEvent;
        let loaded = self
            .sig_loaded
            .clone()
            .filter(|_| self.sig_editor_wanted(cx).as_ref() == self.sig_loaded.as_ref());
        match event {
            EditorEvent::Ready => {
                if let Some(editor) = &self.sig_editor {
                    editor.tab_leaves();
                    editor.signature_pictures(true);
                }
                self.sig_editor_ready = true;
                self.sig_loaded = None;
                self.sig_editor_dark = None;
                self.sig_shown = false;
                self.sig_painted = false;
            }
            EditorEvent::Painted => {
                if !self.sig_painted {
                    self.sig_painted = true;
                    cx.notify();
                }
            }
            // What was typed is kept, cleaned (only what the text editor keeps, from there).
            EditorEvent::Content {
                session,
                html,
                edited: true,
                ..
            } if session == self.sig_session => {
                if let Some((id, SigMode::Text)) = loaded {
                    let html = self.signature_from_text(&html);
                    self.sig_ai_edited(&id);
                    self.change_signature(&id, cx, |s| s.html = html);
                }
            }
            EditorEvent::Source { session, text } if session == self.sig_session => {
                if let Some((id, SigMode::Html)) = loaded {
                    let html = crate::signature::clean(&text);
                    self.sig_source = Some((id.clone(), text));
                    self.sig_ai_edited(&id);
                    self.change_signature(&id, cx, |s| s.html = html);
                }
            }
            // The page asks: it cannot read the clipboard itself.
            EditorEvent::PastePlain => {
                let text = cx.read_from_clipboard().and_then(|item| item.text());
                if let (Some(text), Some(editor)) = (text, &self.sig_editor) {
                    editor.insert_plain(&text);
                }
            }
            EditorEvent::Paste { .. } => self.paste_into_signature(cx),
            EditorEvent::Dropped { paths, at } => self.drop_on_signature(paths, at, cx),
            EditorEvent::Focused => {
                self.sig_parked = false;
                self.pending_focus = Some(self.sig_editor_focus.clone());
            }
            // Escape: the editor lets the keyboard go, its stop keeping the focus (Tab goes
            // on from there); Shift-Tab: the control before.
            EditorEvent::Escape => {
                if let Some(editor) = &self.sig_editor {
                    editor.blur();
                }
                self.sig_parked = true;
                crate::ui::set_keyboard_focus(true);
            }
            // The editor had nothing more to scroll that way: the page scrolls.
            EditorEvent::Overscroll(dy) => {
                let page = &self.stops.scroll;
                let mut offset = page.offset();
                let bottom = -page.max_offset().y.abs();
                offset.y = (offset.y - px(dy)).clamp(bottom, px(0.));
                page.set_offset(offset);
                cx.notify();
            }
            EditorEvent::Up => self.sig_tab = Some(true),
            EditorEvent::Down => self.sig_tab = Some(false),
            EditorEvent::Format { session, state } if session == self.sig_session => {
                self.sig_format = state;
            }
            // The composer's keys (send, save, Escape…) mean nothing here.
            _ => {}
        }
        cx.notify();
    }

    /// Opens (or closes) the list of accounts under the account field.
    fn toggle_account_picker(
        &mut self,
        pick: AccountPick,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(handle) = self.sig_picker.take() {
            super::menus::remove_popup(handle, cx);
            return;
        }
        let n = self.owner.read(cx);
        let selected = match pick {
            AccountPick::Signatures => self.sig_account(cx).map(|(id, _)| id),
            AccountPick::SendFrom => n.settings.default_account().map(str::to_string),
            AccountPick::Addresses => self.alias_account(cx).map(|a| a.id),
        }
        .unwrap_or_default();
        let accounts: Vec<super::menus::AccountChoice> = n
            .signature_accounts()
            .into_iter()
            // New messages are never from an account turned off.
            .filter(|(id, _)| pick != AccountPick::SendFrom || !n.settings.is_off(id))
            .map(|(id, email)| super::menus::AccountChoice {
                initials: crate::data::account_initials_of(&n.settings.accounts, &email),
                photo: n.photos.get(&id).cloned(),
                on: id == selected,
                id,
                email,
            })
            .collect();
        let anchor = match pick {
            AccountPick::Signatures => self.sig_anchor.get(),
            AccountPick::SendFrom => self.send_anchor.get(),
            AccountPick::Addresses => self.alias_anchor.get(),
        };
        self.open_list(
            ListPick::Account(pick),
            accounts,
            Vec::new(),
            anchor,
            window,
            cx,
        );
    }

    /// Opens a list under a field at `anchor` (left, bottom, width): accounts, or a
    /// choice's options (label, picked). Another list open closes instead.
    fn open_list(
        &mut self,
        pick: ListPick,
        accounts: Vec<super::menus::AccountChoice>,
        options: Vec<(String, bool)>,
        anchor: ChoiceAnchorPlace,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let tree = self.list_tree.take();
        if let Some(handle) = self.sig_picker.take() {
            super::menus::remove_popup(handle, cx);
            return;
        }
        let dark = self.owner.read(cx).dark;
        let chips = std::mem::take(&mut self.list_chips);
        let (left, bottom, width) = anchor;
        // The keys start on the item picked, and the folders it is in are open.
        let at = accounts
            .iter()
            .position(|a| a.on)
            .or_else(|| options.iter().position(|(_, on)| *on))
            .unwrap_or(0);
        let open: std::collections::HashSet<usize> = tree
            .as_ref()
            .and_then(|tree| tree.get(at))
            .map(|row| row.above.iter().copied().collect())
            .unwrap_or_default();
        // As tall as the rows shown at first: a folder opened later scrolls.
        let rows = tree.as_ref().map_or(options.len(), |tree| {
            tree.iter()
                .filter(|row| row.above.iter().all(|a| open.contains(a)))
                .count()
        });
        let (width, height) = if options.is_empty() {
            (
                width.max(280.),
                accounts.len() as f32 * super::menus::ACCOUNT_ROW
                    + super::menus::ACCOUNT_LIST_CHROME,
            )
        } else {
            // As wide as the field, or the longest option with its padding and check.
            let longest = options
                .iter()
                .map(|(label, _)| label_width(cx, label, 13.).ceil())
                .fold(0., f32::max);
            // At most MAX_OPTION_ROWS tall; the rest scrolls.
            (
                width.max(longest + OPTION_ROW_CHROME),
                (rows as f32).min(MAX_OPTION_ROWS) * OPTION_ROW + super::menus::ACCOUNT_LIST_CHROME,
            )
        };
        let margin = super::menus::MENU_MARGIN;
        let origin = window.bounds().origin;
        let bounds = gpui::Bounds::new(
            gpui::point(
                origin.x + to_screen(left - margin),
                origin.y + to_screen(bottom + 4. - margin),
            ),
            gpui::size(
                to_screen(width + 2. * margin),
                to_screen(height + 2. * margin),
            ),
        );
        let owner = cx.weak_entity();
        let display_id = crate::popup::display_of(window, cx);
        let opened = crate::popup::open(cx, bounds, display_id, true, true, |window, cx| {
            cx.new(|cx| {
                // Closes on any click outside it (`popup::close_on_outside_click`).
                crate::popup::close_on_outside_click(window, cx, margin, AccountPicker::close);
                let picker = AccountPicker {
                    owner,
                    pick,
                    accounts,
                    options,
                    chips,
                    tree,
                    open,
                    dark,
                    focus: cx.focus_handle(),
                    focused: false,
                    at,
                    scroll: gpui::ScrollHandle::new(),
                };
                // It opens with the item picked in view.
                let shown = picker.shown().iter().position(|i| *i == at).unwrap_or(0);
                picker.scroll.scroll_to_item(shown);
                picker
            })
        });
        self.sig_picker = opened.ok();
    }

    /// The dialog over the window asking whether to delete a signature.
    fn delete_dialog(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (id, name) = self.confirm_delete.as_ref()?;
        let shared = self
            .owner
            .read(cx)
            .settings
            .signature(id)
            .is_some_and(|s| s.shared);
        let danger = div()
            .id("confirm-delete-signature")
            .a11y_button(t!("settings-signature-delete-confirm"))
            .flex()
            .flex_none()
            .items_center()
            .px(dp(14.))
            .py(dp(6.))
            .rounded(dp(9.))
            .bg(t.rose)
            .text_color(gpui::white())
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .hover(|s| s.opacity(0.9))
            .child(t!("settings-signature-delete-confirm"))
            .on_click(cx.listener(|this, _, _, cx| this.confirm_delete_signature(cx)));
        Some(
            div()
                .id("delete-signature-scrim")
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
                .on_action(cx.listener(|this, _: &Dismiss, _, cx| this.cancel_delete_signature(cx)))
                .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                    match event.keystroke.key.as_str() {
                        // Return does the button with the focus: Cancel, or the other.
                        "enter" if this.dialog_buttons[0].is_focused(window) => {
                            this.cancel_delete_signature(cx)
                        }
                        "enter" => this.confirm_delete_signature(cx),
                        _ => {}
                    }
                }))
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.cancel_delete_signature(cx)),
                )
                .child(
                    div()
                        .id("delete-signature")
                        .role(Role::AlertDialog)
                        .aria_label(t!(
                            "settings-signature-delete-title",
                            name = signature_name(name)
                        ))
                        .aria_description(if shared {
                            t!("settings-signature-delete-shared")
                        } else {
                            t!("settings-signature-delete-detail")
                        })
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
                                .child(t!(
                                    "settings-signature-delete-title",
                                    name = signature_name(name)
                                )),
                        )
                        .child(div().text_color(t.text2).child(if shared {
                            t!("settings-signature-delete-shared")
                        } else {
                            t!("settings-signature-delete-detail")
                        }))
                        .child(
                            crate::ui::dialog_buttons(
                                None,
                                [
                                    (button(
                                        t,
                                        ButtonKind::Secondary,
                                        &t!("settings-cancel"),
                                        None,
                                    )
                                    .id("cancel-delete-signature")
                                    .a11y_button(t!("settings-cancel"))
                                    .map(|b| self.dialog_button(b, 0, t))
                                    .press_soft()
                                    .on_click(cx.listener(
                                        |this, _, _, cx| this.cancel_delete_signature(cx),
                                    )))
                                    .into_any_element(),
                                    (self.dialog_button(danger, 1, t)).into_any_element(),
                                ],
                            )
                            .pt(dp(10.)),
                        ),
                )
                .into_any_element(),
        )
    }

    /// "Reset all shortcuts?": every key back as Nimbra came, in a dialog like Delete's.
    fn reset_shortcuts_dialog(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.confirm_reset_shortcuts {
            return None;
        }
        use crate::shortcuts::Preset;
        let to = self.reset_to;
        let (base, changed) = Preset::nearest(&crate::shortcuts::current());
        // Back to the keys started from, or over to another preset's.
        let (title, action, detail) = if to == base {
            let detail = match to {
                Preset::Nimbra => t!("settings-shortcuts-reset-own", n = changed),
                to => t!(
                    "settings-shortcuts-reset-to",
                    n = changed,
                    preset = to.name()
                ),
            };
            (
                t!("settings-shortcuts-reset-title"),
                t!("settings-shortcuts-reset-confirm"),
                detail,
            )
        } else {
            (
                t!("settings-shortcuts-preset-title", preset = to.name()),
                t!("settings-shortcuts-preset-confirm", preset = to.name()),
                t!(
                    "settings-shortcuts-preset-detail",
                    n = changed,
                    preset = to.name()
                ),
            )
        };
        let danger = div()
            .id("confirm-reset-shortcuts")
            .a11y_button(action.clone())
            .flex()
            .flex_none()
            .items_center()
            .px(dp(14.))
            .py(dp(6.))
            .rounded(dp(9.))
            .bg(t.rose)
            .text_color(gpui::white())
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .hover(|s| s.opacity(0.9))
            .child(action)
            .on_click(cx.listener(|this, _, _, cx| this.reset_all_shortcuts(cx)));
        Some(
            div()
                .id("reset-shortcuts-scrim")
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
                .on_action(cx.listener(|this, _: &Dismiss, _, cx| this.cancel_reset_shortcuts(cx)))
                .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                    match event.keystroke.key.as_str() {
                        // Return does the button with the focus: Cancel, or the other.
                        "enter" if this.dialog_buttons[0].is_focused(window) => {
                            this.cancel_reset_shortcuts(cx)
                        }
                        "enter" => this.reset_all_shortcuts(cx),
                        _ => {}
                    }
                }))
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.cancel_reset_shortcuts(cx)),
                )
                .child(
                    div()
                        .id("reset-shortcuts-dialog")
                        .role(Role::AlertDialog)
                        .aria_label(title.clone())
                        .aria_description(detail.clone())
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
                                .child(title),
                        )
                        .child(div().text_color(t.text2).child(detail))
                        .child(
                            crate::ui::dialog_buttons(
                                None,
                                [
                                    (button(
                                        t,
                                        ButtonKind::Secondary,
                                        &t!("settings-cancel"),
                                        None,
                                    )
                                    .id("cancel-reset-shortcuts")
                                    .a11y_button(t!("settings-cancel"))
                                    .map(|b| self.dialog_button(b, 0, t))
                                    .press_soft()
                                    .on_click(
                                        cx.listener(|this, _, _, cx| {
                                            this.cancel_reset_shortcuts(cx)
                                        }),
                                    ))
                                    .into_any_element(),
                                    (self.dialog_button(danger, 1, t)).into_any_element(),
                                ],
                            )
                            .pt(dp(10.)),
                        ),
                )
                .into_any_element(),
        )
    }

    fn cancel_reset_shortcuts(&mut self, cx: &mut Context<Self>) {
        self.confirm_reset_shortcuts = false;
        self.dialog_closed();
        cx.notify();
    }

    /// Every shortcut as the preset asked for (`reset_to`) has it.
    fn reset_all_shortcuts(&mut self, cx: &mut Context<Self>) {
        self.confirm_reset_shortcuts = false;
        self.dialog_closed();
        self.ask = None;
        self.refused = None;
        self.apply_shortcuts(self.reset_to.overrides(), cx);
    }

    /// The preset row at the top of Shortcuts: the keys to start from. Chosen over keys
    /// changed by hand, it asks first (`reset_shortcuts_dialog`).
    fn preset_row(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        use crate::shortcuts::Preset;
        let (base, changed) = Preset::nearest(&crate::shortcuts::current());
        let offered = Preset::offered();
        let names: Vec<&str> = offered.iter().map(|p| p.name()).collect();
        let selected = offered.iter().position(|&p| p == base).unwrap_or(0);
        let detail = match changed {
            0 => SharedString::default(),
            n => t!(
                "settings-shortcuts-changed-from",
                n = n,
                preset = base.name()
            ),
        };
        let preset_setting = setting!(
            Shortcuts,
            "shortcut-preset",
            "settings-shortcuts-keys-like",
            keywords = [
                "keyboard",
                "bindings",
                "preset",
                "outlook",
                "gmail",
                "apple mail"
            ]
        );
        row(
            t,
            &preset_setting.label(),
            &detail,
            self.choice_with(
                t,
                preset_setting.id,
                &preset_setting.label(),
                &names,
                selected,
                cx,
                move |this, i, cx| {
                    let Some(&preset) = Preset::offered().get(i) else {
                        return;
                    };
                    let (base, changed) = Preset::nearest(&crate::shortcuts::current());
                    if preset == base && changed == 0 {
                        return;
                    }
                    this.reset_to = preset;
                    if changed == 0 {
                        this.reset_all_shortcuts(cx);
                    } else {
                        this.confirm_reset_shortcuts = true;
                        this.dialog_return = Some(this.stops.handle(preset_setting.id, cx));
                        this.pending_focus = Some(this.dialog_focus.clone());
                        cx.notify();
                    }
                },
            ),
        )
    }

    fn notifications(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let n = self.owner.read(cx);
        let (on, sound, badge, pictures, counts, about) = (
            n.settings.notifications,
            n.settings.notify_sound,
            n.settings.dock_badge,
            n.settings.notification_pictures,
            n.settings.badge_count,
            n.settings.notify_about,
        );
        let shown = n.settings.notification_actions.clone();
        // The system can block alerts even when the app has them on.
        let blocked = t!("settings-notifications-blocked");
        #[cfg(target_os = "macos")]
        let detail = "";
        #[cfg(not(target_os = "macos"))]
        let detail = if crate::notify::alerts_allowed() {
            ""
        } else {
            &blocked
        };
        let notify_row = row(
            t,
            &setting!(
                Notifications,
                "notify",
                "settings-notify",
                keywords = ["notifications", "alerts", "banners"]
            )
            .label(),
            detail,
            switch(t, "notify", on)
                .described(detail.to_string())
                .stop(self.stops.get("notify", cx).round(10.5), t)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.set(cx, |n| n.settings.notifications = !n.settings.notifications);
                    #[cfg(target_os = "macos")]
                    {
                        this.guide.reset();
                        crate::notify::refresh_settings();
                    }
                })),
        );
        let mut rows = vec![notify_row];
        #[cfg(target_os = "macos")]
        if on {
            rows.push(self.notification_setup(t, cx));
        }
        // Which new mail notifies: mail a filter files away is in a folder, not the inbox.
        // Like the sound, inert while there are no notifications.
        let (inbox, all_folders) = (
            t!("settings-notify-inbox"),
            t!("settings-notify-all-folders"),
        );
        let folders = [inbox.as_ref(), all_folders.as_ref()];
        let all_detail = t!("settings-notify-all-folders-detail");
        let about_label = setting!(
            Notifications,
            "notify-about",
            "settings-notify-about",
            keywords = ["inbox", "all folders"]
        );
        let about_picked = usize::from(about == NotifyAbout::AllFolders);
        let about_detail = if about == NotifyAbout::AllFolders {
            all_detail.as_ref()
        } else {
            ""
        };
        let about_row = if on {
            row(
                t,
                &about_label.label(),
                about_detail,
                self.choice(
                    t,
                    about_label.id,
                    &about_label.label(),
                    &folders,
                    about_picked,
                    cx,
                    |n, i| {
                        n.settings.notify_about = [NotifyAbout::Inbox, NotifyAbout::AllFolders][i]
                    },
                ),
            )
        } else {
            row(
                t,
                &about_label.label(),
                about_detail,
                div().opacity(0.45).child(self.choice_named(
                    t,
                    about_label.id,
                    &about_label.label(),
                    "",
                    true,
                    &folders,
                    about_picked,
                    cx,
                    |_, _, _| {},
                )),
            )
        };
        // "Play a sound", and a button beside it that plays the sound now.
        let hover = t.hover;
        let preview = div()
            .id("preview-sound")
            .role(Role::Button)
            .stop(self.stops.get("preview-sound", cx), t)
            .flex()
            .items_center()
            .justify_center()
            .size(dp(24.))
            .rounded(dp(6.))
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .labelled_tip(t.dark, t!("settings-sound-hear"), "")
            .child(icon("play", 12., t.text2))
            .on_click(|_, _, _| crate::notify::preview_sound());
        let control = |id| {
            if on {
                self.toggle_control(t, id, sound, cx, |n| {
                    n.settings.notify_sound = !n.settings.notify_sound;
                })
            } else {
                self.disabled_toggle(t, id, sound, cx)
            }
        };
        let sound_row = self.setting_row_with(
            t,
            setting!(
                Notifications,
                "sound",
                "settings-sound",
                keywords = ["audio"]
            ),
            control,
            |label| {
                div()
                    .flex()
                    .items_center()
                    .gap(dp(6.))
                    .child(label)
                    .child(preview)
            },
        );
        let pictures_row = self.setting_row(
            t,
            setting!(
                Notifications,
                "notification-pictures",
                "settings-notification-pictures"
            ),
            |id| {
                if on {
                    self.toggle_control(t, id, pictures, cx, |n| {
                        n.settings.notification_pictures = !n.settings.notification_pictures
                    })
                } else {
                    self.disabled_toggle(t, id, pictures, cx)
                }
            },
        );
        let badge_row = row(
            t,
            &setting!(
                Notifications,
                "dock-badge",
                "settings-badge",
                keywords = ["dock", "unread"]
            )
            .label(),
            if crate::notify::badges_allowed() {
                ""
            } else {
                &blocked
            },
            switch(t, "dock-badge", badge)
                .described(if crate::notify::badges_allowed() {
                    SharedString::default()
                } else {
                    blocked.clone()
                })
                .stop(self.stops.get("dock-badge", cx).round(10.5), t)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.set_badge(cx, |n| n.settings.dock_badge = !n.settings.dock_badge)
                })),
        );
        // The same number beside the menu bar icon (macOS only, for now): its own
        // preference (`tray`), inert while there is no icon to put it beside.
        #[cfg(target_os = "macos")]
        let menu_bar_row = {
            let (on, icon) = (crate::tray::counts_unread(), crate::tray::kept_in_tray());
            let setting = setting!(
                Notifications,
                "menu-bar-count",
                "settings-menu-bar-count",
                keywords = ["unread", "badge", "status bar", "dock"]
            );
            let detail = if icon {
                SharedString::default()
            } else {
                t!("settings-menu-bar-count-off")
            };
            let control = switch(t, setting.id, on).described(detail.clone());
            let control = if icon {
                control
                    .stop(self.stops.get(setting.id, cx).round(10.5), t)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        crate::tray::set_counts_unread(!on);
                        this.owner.update(cx, |n, cx| {
                            n.badge_changed(cx);
                            cx.notify();
                        });
                    }))
            } else {
                control
                    .stop(
                        self.stops.get(setting.id, cx).tab_stop(false).round(10.5),
                        t,
                    )
                    .aria_disabled(true)
                    .opacity(0.45)
                    .cursor_default()
            };
            row(t, &setting.label(), &detail, control)
        };
        #[cfg(target_os = "macos")]
        let badge = badge || crate::tray::counts_unread();
        // What the number counts: mail a filter files away is in a folder, not the inbox.
        // Like the sound, inert while there is no badge.
        let options = folders;
        let counts_label = setting!(
            Notifications,
            "badge-count",
            "settings-badge-counts",
            keywords = ["unread", "folders"]
        );
        let picked = usize::from(counts == BadgeCount::AllFolders);
        let counts_detail = if counts == BadgeCount::AllFolders {
            all_detail.as_ref()
        } else {
            ""
        };
        let counts_row = if badge {
            row(
                t,
                &counts_label.label(),
                counts_detail,
                self.choice_with(
                    t,
                    counts_label.id,
                    &counts_label.label(),
                    &options,
                    picked,
                    cx,
                    |this, i, cx| {
                        this.set_badge(cx, move |n| {
                            n.settings.badge_count = [BadgeCount::Inbox, BadgeCount::AllFolders][i]
                        })
                    },
                ),
            )
        } else {
            row(
                t,
                &counts_label.label(),
                counts_detail,
                div().opacity(0.45).child(self.choice_named(
                    t,
                    counts_label.id,
                    &counts_label.label(),
                    "",
                    true,
                    &options,
                    picked,
                    cx,
                    |_, _, _| {},
                )),
            )
        };
        // The buttons on a new mail's notification, each on or off. Like the sound, they
        // belong to a notification: inert while there are none.
        let buttons = NotificationAction::ALL
            .into_iter()
            .map(|action| {
                let setting = match action {
                    NotificationAction::Archive => {
                        setting!(Notifications, "note-archive", "system-notification-archive")
                    }
                    NotificationAction::MarkRead => setting!(
                        Notifications,
                        "note-mark-read",
                        "system-notification-mark-read"
                    ),
                    NotificationAction::Trash => {
                        setting!(Notifications, "note-trash", "system-notification-trash")
                    }
                };
                let picked = shown.contains(&action);
                self.setting_row(t, setting, |id| {
                    if on {
                        self.toggle_control(t, id, picked, cx, move |n| {
                            n.settings.set_notification_action(action, !picked);
                            crate::notify::set_actions(&n.settings.notification_actions);
                            crate::notify::set_buttons();
                        })
                    } else {
                        self.disabled_toggle(t, id, picked, cx)
                    }
                })
            })
            .collect();
        rows.extend([about_row, sound_row, pictures_row, badge_row]);
        #[cfg(target_os = "macos")]
        rows.push(menu_bar_row);
        rows.push(counts_row);
        let mut groups = vec![group(t, None, rows)];
        // With Spaces: which count on the badge, under its own settings, and which are
        // muted, after the accounts' mutes. The same choices as a Space's right-click menu.
        let spaces: Vec<(String, String, usize)> = {
            let n = self.owner.read(cx);
            if n.settings.spaces_on() {
                n.settings
                    .spaces
                    .iter()
                    .map(|s| {
                        let count = n.settings.accounts_in_space(&s.id).count();
                        (s.id.clone(), s.name.clone(), count)
                    })
                    .collect()
            } else {
                Vec::new()
            }
        };
        if !spaces.is_empty() {
            let switches = spaces
                .iter()
                .enumerate()
                .map(|(i, (id, name, _))| {
                    let n = self.owner.read(cx);
                    let muted = n.settings.muted_spaces.contains(id);
                    let counted = !muted && !n.settings.unbadged_spaces.contains(id);
                    if badge && !muted {
                        let key = ("badge-space", i);
                        let id = id.clone();
                        row(
                            t,
                            name,
                            "",
                            switch(t, key, counted)
                                .spoken(name.clone(), "")
                                .debug_selector(move || format!("badge-space-{i}"))
                                .stop(self.stops.get(key, cx).round(10.5), t)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.set_badge(cx, |n| {
                                        let hidden = n.settings.unbadged_spaces.contains(&id);
                                        n.settings.hide_space_from_badge(&id, !hidden);
                                    })
                                })),
                        )
                    } else {
                        // Muted, it is off the badge anyway; and with no badge, inert as
                        // Badge counts is.
                        let detail = if muted {
                            t!("settings-spaces-muted")
                        } else {
                            SharedString::default()
                        };
                        row(
                            t,
                            name,
                            &detail,
                            switch(t, ("badge-space", i), counted)
                                .spoken(name.clone(), detail.clone())
                                .debug_selector(move || format!("badge-space-{i}"))
                                .aria_disabled(true)
                                .opacity(0.45)
                                .cursor_default(),
                        )
                    }
                })
                .collect();
            groups.push(self.setting_group(
                t,
                setting!(
                    Notifications,
                    "badge-spaces",
                    "settings-badge-spaces",
                    keywords = ["badge", "dock", "count", "icon", "spaces"],
                    available = has_spaces
                ),
                group(t, None, switches),
                cx,
            ));
        }
        let accounts: Vec<_> = self
            .owner
            .read(cx)
            .settings
            .accounts
            .iter()
            .map(|a| (a.id.clone(), a.shown_name().to_owned(), a.email.clone()))
            .collect();
        if !accounts.is_empty() {
            let switches = accounts
                .into_iter()
                .enumerate()
                .map(|(i, (id, name, email))| {
                    let detail = if name == email { "" } else { &email };
                    let mute = self.mute_switch(t, id, i, cx).spoken(name.clone(), detail);
                    row(t, &name, detail, mute)
                })
                .collect();
            groups.push(self.setting_group(
                t,
                setting!(
                    Notifications,
                    "mute-account",
                    "settings-mute-new-mail",
                    keywords = ["silence", "account"],
                    available = |n| !n.settings.accounts.is_empty()
                ),
                group(t, None, switches),
                cx,
            ));
        }
        if !spaces.is_empty() {
            let switches = spaces
                .into_iter()
                .enumerate()
                .map(|(i, (id, name, count))| {
                    let muted = self.owner.read(cx).settings.muted_spaces.contains(&id);
                    let key = ("mute-space", i);
                    row(
                        t,
                        &name,
                        &t!("settings-spaces-count", n = count),
                        switch(t, key, muted)
                            .spoken(name.clone(), t!("settings-spaces-count", n = count))
                            .debug_selector(move || format!("mute-space-{i}"))
                            .stop(self.stops.get(key, cx).round(10.5), t)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_badge(cx, |n| {
                                    let muted = n.settings.muted_spaces.contains(&id);
                                    n.settings.mute_space(&id, !muted);
                                })
                            })),
                    )
                })
                .collect();
            groups.push(self.setting_group(
                t,
                setting!(
                    Notifications,
                    "mute-spaces",
                    "settings-mute-spaces",
                    keywords = ["silence", "spaces"],
                    available = has_spaces
                ),
                group(t, None, switches),
                cx,
            ));
        }
        groups.push(self.setting_group(
            t,
            setting!(
                Notifications,
                "notification-buttons",
                "settings-notification-buttons",
                keywords = ["actions"]
            ),
            group(t, None, buttons),
            cx,
        ));
        groups
    }

    fn privacy(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if self.blocked_page {
            return self.blocked_senders(t, cx);
        }
        let armed = self.is_armed("clear");
        let clear_detail = if super::apple_contacts::ON_THIS_SYSTEM && self.owner.read(cx).apple.on
        {
            t!("settings-clear-detail-contacts")
        } else {
            t!("settings-clear-detail")
        };
        let counting = self.owner.read(cx).settings.usage_counts;
        let usage_row = self.toggle(
            t,
            setting!(
                Privacy,
                "usage-counts",
                "settings-usage-counts",
                "settings-usage-counts-detail"
            ),
            counting,
            cx,
            |n| n.settings.usage_counts = !n.settings.usage_counts,
        );
        // How far back every account's mail is kept here (and downloaded, in the
        // background); an account's page can keep its own.
        let keep_row = {
            let owner = self.owner.read(cx);
            let (keep, several) = (owner.settings.keep_mail, owner.settings.accounts.len() > 1);
            let kept = owner.kept_hint_all();
            let detail = if several {
                t!("settings-keep-mail-every").to_string()
            } else {
                String::new()
            };
            self.keep_mail_row(
                t,
                setting!(
                    Privacy,
                    "keep-mail",
                    "settings-keep-mail",
                    "settings-keep-mail-every",
                    keywords = ["storage", "retention", "download", "offline", "disk"]
                )
                .id,
                None,
                keep,
                &detail,
                kept,
                cx,
            )
        };
        let fact = |name: &'static str, title: &str, text: &str| {
            div()
                // Read as text: its title, and what it means.
                .id(name)
                .role(Role::Label)
                .spoken(title.to_string(), text.to_string())
                .flex()
                .gap(dp(12.))
                .px(dp(16.))
                .py(dp(12.))
                // Level with the title's 18pt line.
                .child(div().pt(dp(1.)).child(icon(name, 16., t.violet)))
                .child(
                    div()
                        .flex_1()
                        .min_w(dp(0.))
                        .flex()
                        .flex_col()
                        .gap(dp(2.))
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .child(title.to_string()),
                        )
                        .child(meta(text.to_string(), t.text3)),
                )
                .into_any_element()
        };
        let contacts = if super::apple_contacts::ON_THIS_SYSTEM {
            self.apple_contacts(t, cx)
        } else {
            Vec::new()
        };
        // Every account's mail on this device, on the drive it is on (once measured).
        let accounts = self.owner.read(cx).settings.accounts.len() as u64;
        let used_row = (accounts > 0)
            .then(|| self.usage(cx))
            .flatten()
            .and_then(|usage| {
                let drive = usage.drive?;
                let bytes = usage.bytes();
                let size = crate::storage::size(bytes);
                Some(storage_row(
                    t,
                    &setting!(
                        Privacy,
                        "storage-usage",
                        "settings-used",
                        keywords = ["storage", "disk usage", "space"],
                        target_id = |_| "keep-mail".into()
                    )
                    .label(),
                    &t!(
                        "settings-used-detail",
                        accounts = accounts,
                        messages = messages(usage.messages())
                    ),
                    &size,
                    storage_parts(
                        t,
                        (
                            bytes,
                            t!("settings-storage-nimbra", size = size.as_str()).to_string(),
                        ),
                        None,
                        drive,
                    ),
                ))
            });
        let mail_here = t!("settings-mail-here");
        let mut out = vec![group(
            t,
            Some(&mail_here),
            [keep_row]
                .into_iter()
                .chain(used_row)
                .chain([row(
                    t,
                    &setting!(
                        Privacy,
                        "clear-store",
                        "settings-clear",
                        keywords = ["storage", "cache", "delete", "local mail"]
                    )
                    .label(),
                    &clear_detail,
                    button(
                        t,
                        ButtonKind::Secondary,
                        &if armed {
                            t!("settings-clear-armed")
                        } else {
                            t!("settings-clear-all-button")
                        },
                        None,
                    )
                    .id("clear-store")
                    .a11y_button(if armed {
                        t!("settings-clear-armed")
                    } else {
                        t!("settings-clear-all-button")
                    })
                    .in_row(&t!("settings-clear"), &clear_detail)
                    .stop(self.stops.get("clear-store", cx), t)
                    .press_soft()
                    .when(armed, |d| d.text_color(t.rose))
                    .on_click(cx.listener(|this, _, _, cx| {
                        if this.arm("clear", cx) {
                            this.owner.update(cx, |n, cx| n.clear_local_mail(cx));
                            this.forget_usage();
                        }
                    })),
                )])
                .collect(),
        )];
        out.extend(contacts);
        out.push(self.blocked_row(t, cx));
        out.push(self.picture_privacy(t, cx));
        out.extend([
            group(
                t,
                None,
                vec![
                    fact(
                        "lock",
                        &t!("settings-fact-encrypted"),
                        &t!("settings-fact-encrypted-detail"),
                    ),
                    fact(
                        "key",
                        &t!("settings-fact-sign-ins"),
                        &t!("settings-fact-sign-ins-detail"),
                    ),
                    fact(
                        "mail",
                        &t!("settings-fact-scopes"),
                        &t!("settings-fact-scopes-detail"),
                    ),
                    fact(
                        "eye",
                        &t!("settings-fact-safe"),
                        &t!("settings-fact-safe-detail"),
                    ),
                ],
            ),
            group(t, None, vec![usage_row]),
        ]);
        out
    }

    fn shortcuts(
        &mut self,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        use crate::shortcuts::{self, Section, TABLE};
        // The keyboard went elsewhere (a click outside the row): typing a key is over. Only
        // once it had arrived: a focus asked for while drawing comes a frame later.
        let focused = self.record_focus.is_focused(window);
        if self.record.is_some() && self.record_held && !focused {
            self.end_record(cx);
        }
        self.record_held = self.record.is_some() && focused;
        let now = shortcuts::current();
        // Typed in the search field: actions whose name has every word, in any order.
        let query = self.sc_search.read(cx).text().trim().to_lowercase();
        let words: Vec<&str> = query.split_whitespace().collect();
        let found = |s: &crate::shortcuts::Shortcut| {
            let name = s.name().to_lowercase();
            words.iter().all(|w| name.contains(w))
        };
        let mut out: Vec<AnyElement> = Section::ALL
            .iter()
            .filter_map(|section| {
                let rows: Vec<_> = TABLE
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| s.section == *section && found(s))
                    .collect();
                if rows.is_empty() {
                    return None;
                }
                let count = rows.len();
                let rows = rows
                    .into_iter()
                    .enumerate()
                    .map(|(n, (i, s))| self.shortcut_row(t, i, s, &now, n + 1 == count, cx))
                    .collect();
                Some(group(t, Some(&section.title()), rows))
            })
            .collect();
        // Nothing by that name: said in a card like the lists, so the page keeps its shape.
        if out.is_empty() {
            out.push(group(
                t,
                None,
                vec![
                    div()
                        .id("sc-no-match")
                        .role(Role::Label)
                        .spoken(
                            t!("settings-shortcuts-no-match"),
                            t!("settings-shortcuts-no-match-detail", query = &query),
                        )
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(dp(6.))
                        .px(dp(16.))
                        .py(dp(28.))
                        .child(icon("search", 20., t.text3))
                        .child(
                            div()
                                .mt(dp(4.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.text)
                                .child(t!("settings-shortcuts-no-match")),
                        )
                        .child(meta(
                            t!("settings-shortcuts-no-match-detail", query = &query),
                            t.text3,
                        ))
                        .into_any_element(),
                ],
            ));
        }
        let (base, changed_count) = shortcuts::Preset::nearest(&shortcuts::current());
        let searching = !words.is_empty();
        out.insert(
            0,
            div()
                .flex()
                .items_center()
                .gap(dp(12.))
                // Finds actions by name, framed as Settings' other fields are.
                .child(
                    div()
                        .flex_1()
                        .min_w(dp(0.))
                        .flex()
                        .items_center()
                        .gap(dp(8.))
                        // The size of every text field (Add account's).
                        .h(dp(40.))
                        .px(dp(12.))
                        .rounded(dp(10.))
                        .bg(t.hover)
                        .border_1()
                        .border_color(t.border)
                        .text_size(dp(14.))
                        .child(icon("search", 15., t.text3))
                        .child(div().flex_1().min_w(dp(0.)).child(self.sc_search.clone()))
                        .relative()
                        .child(self.stops.reveal_for(
                            &self.sc_search.read(cx).focus_handle(cx),
                            10.,
                            t,
                        ))
                        .when(searching, |d| {
                            d.child(
                                div()
                                    .id("sc-search-clear")
                                    .role(Role::Button)
                                    .stop(self.stops.get("sc-search-clear", cx), t)
                                    .flex()
                                    .flex_none()
                                    .items_center()
                                    .justify_center()
                                    .size(dp(20.))
                                    .rounded(dp(5.))
                                    .cursor_pointer()
                                    .hover({
                                        let hover = t.selected;
                                        move |d| d.bg(hover)
                                    })
                                    .labelled_tip(t.dark, t!("settings-shortcuts-search-clear"), "")
                                    .child(icon("x", 12., t.text3))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.sc_search.update(cx, |input, cx| {
                                            input.set(String::new(), 0, cx)
                                        });
                                        cx.notify();
                                    })),
                            )
                        }),
                )
                .into_any_element(),
        );
        out.insert(
            1,
            div()
                .id("sc-how")
                .role(Role::Label)
                .aria_label(t!("settings-shortcuts-how"))
                .px(dp(4.))
                .mt(dp(-8.))
                .child(meta(t!("settings-shortcuts-how"), t.text3))
                .into_any_element(),
        );
        // Above the search: the keys to start from, Nimbra's or another mail app's.
        if !searching {
            out.insert(0, group(t, None, vec![self.preset_row(t, cx)]));
        }
        // At the end of the page: every shortcut back as it came.
        out.push(
            div()
                .flex()
                .child(
                    // Asks first; with nothing changed there is nothing to reset.
                    button(
                        t,
                        ButtonKind::Secondary,
                        &setting!(Shortcuts, "reset-shortcuts", "settings-shortcuts-reset-all")
                            .label(),
                        None,
                    )
                    .id("reset-shortcuts")
                    .map(|b| setting_button(b, "reset-shortcuts"))
                    .stop(self.stops.get("reset-shortcuts", cx), t)
                    .press(t)
                    .when(changed_count == 0, |d| {
                        d.aria_disabled(true).opacity(0.5).cursor_default()
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if changed_count > 0 {
                            this.reset_to = base;
                            this.confirm_reset_shortcuts = true;
                            this.dialog_return = Some(this.stops.handle("reset-shortcuts", cx));
                            this.pending_focus = Some(this.dialog_focus.clone());
                            cx.notify();
                        }
                    })),
                )
                .into_any_element(),
        );
        out
    }

    /// One action's row: its name, its keys (click to type new ones), a reset when they
    /// are not its own, and under it the question or refusal about a key typed for it.
    fn shortcut_row(
        &self,
        t: &Theme,
        i: usize,
        s: &'static crate::shortcuts::Shortcut,
        now: &crate::shortcuts::Overrides,
        last: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        use crate::shortcuts;
        let id = s.id;
        let recording = self.record.as_ref().filter(|r| r.id == id);
        let keys = shortcuts::keys_in(now, s);
        let caps = shortcuts::compact(&keys);
        // The keys sit in a field of their own, one shape whatever it holds: the keys, "No
        // key", or the key being typed (violet). Same border in every state, so nothing jumps.
        let field = |border: Hsla| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(6.))
                .min_h(dp(28.))
                .px(dp(6.))
                .rounded(dp(8.))
                .border_1()
                .border_color(border)
                .bg(t.hover)
        };
        let keys_area: AnyElement = match recording {
            // The key typed so far shows as it will be kept (a second letter in a moment
            // makes it two steps, G then I).
            Some(record) => match &record.first {
                Some(first) => field(t.violet)
                    .id(("sc-keys", i))
                    .role(Role::Status)
                    .aria_live(gpui::Live::Polite)
                    .aria_label(shortcuts::glyph(first).to_string())
                    .bg(t.selected)
                    .child(kbd(t, &shortcuts::glyph(first)))
                    .into_any_element(),
                None => field(t.violet)
                    .id(("sc-keys", i))
                    .role(Role::Status)
                    .aria_live(gpui::Live::Polite)
                    .aria_label(t!("settings-shortcuts-type"))
                    .bg(t.selected)
                    .px(dp(10.))
                    .child(meta(t!("settings-shortcuts-type"), t.text))
                    .into_any_element(),
            },
            None => {
                let strong = t.border_strong;
                field(t.border)
                    .id(("sc-keys", i))
                    // A button for a screen reader: the action, its keys as its value
                    // (pressed, it waits for new ones).
                    .role(Role::Button)
                    .when_speaking(|d| {
                        d.aria_label(s.name()).aria_value(if caps.is_empty() {
                            t!("settings-shortcuts-no-key").to_string()
                        } else {
                            caps.join(" / ")
                        })
                    })
                    .stop(self.stops.get(keys_stop(id), cx), t)
                    .cursor_pointer()
                    .hover(move |d| d.border_color(strong))
                    .press(t)
                    .when(caps.is_empty(), |d| {
                        d.px(dp(10.))
                            .child(meta(t!("settings-shortcuts-no-key"), t.faint))
                    })
                    .children(caps.iter().enumerate().flat_map(|(n, cap)| {
                        let slash =
                            (n > 0).then(|| meta("/".to_string(), t.text3).into_any_element());
                        slash
                            .into_iter()
                            .chain(std::iter::once(kbd(t, cap).into_any_element()))
                    }))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.start_record(id, window, cx);
                    }))
                    .into_any_element()
            }
        };
        let changed = shortcuts::changed(now, id) && recording.is_none();
        let line = div()
            .flex()
            .items_center()
            .gap(dp(8.))
            .min_h(dp(48.))
            .px(dp(16.))
            .py(dp(8.))
            .child(div().flex_1().text_color(t.text2).child(s.name()))
            .when(changed, |d| {
                let back = shortcuts::compact(&shortcuts::defaults(id)).join(" / ");
                d.child(
                    icon_button(t, "reload")
                        .size(dp(28.))
                        .id(("sc-reset", i))
                        .role(Role::Button)
                        .aria_label(t!("settings-shortcuts-reset-one"))
                        .when_speaking(|d| d.aria_description(format!("{}\n{back}", s.name())))
                        .stop(self.stops.get(("sc-reset", i), cx), t)
                        .press(t)
                        .tooltip(tip(t.dark, t!("settings-shortcuts-reset-one"), back))
                        .on_click(cx.listener(move |this, _, _, cx| this.reset_one(id, cx))),
                )
            })
            .child(keys_area);
        let ask = self.ask.as_ref().filter(|a| a.id == id).map(|ask| {
            let key = ask
                .keys
                .iter()
                .map(|k| shortcuts::glyph(k))
                .collect::<Vec<_>>()
                .join(" / ");
            let all: Vec<SharedString> = ask
                .losers
                .iter()
                .filter_map(|l| shortcuts::find(l))
                .map(|l| l.name())
                .collect();
            // Two names at most, then how many more: G alone is the start of every Go to.
            let names = match all.as_slice() {
                [one] => one.to_string(),
                [one, two] => t!("settings-shortcuts-two", one = one, two = two).to_string(),
                [one, two, rest @ ..] => t!(
                    "settings-shortcuts-more",
                    one = one,
                    two = two,
                    n = rest.len()
                )
                .to_string(),
                [] => String::new(),
            };
            let question = if ask.reset {
                t!("settings-shortcuts-take-back", key = &key, names = &names)
            } else {
                t!(
                    "settings-shortcuts-replace-question",
                    key = &key,
                    names = &names
                )
            };
            // A band across the card, its words in line with the row's name; under the
            // card's last row it follows the card's rounded corners.
            div()
                .id(("sc-ask", i))
                // The question, said as it shows, then its two buttons.
                .role(Role::Alert)
                .aria_live(gpui::Live::Assertive)
                .aria_label(question.clone())
                .flex()
                .items_center()
                .gap(dp(10.))
                .px(dp(16.))
                .py(dp(10.))
                .when(last, |d| d.rounded_b(dp(13.)))
                .bg(t.selected)
                // The words wrap within the row; the buttons keep their size.
                .child(
                    div()
                        .flex_1()
                        .min_w(dp(0.))
                        .text_color(t.text)
                        .child(question),
                )
                // Cancel (✕) and Replace (✓), as icons, each named by its tooltip.
                .child(
                    // Framed as the secondary buttons are.
                    div()
                        .id(("sc-cancel", i))
                        .role(Role::Button)
                        .stop(self.stops.get(("sc-cancel", i), cx), t)
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .size(dp(30.))
                        .rounded(dp(8.))
                        .cursor_pointer()
                        .bg(t.hover)
                        .border_1()
                        .border_color(t.border_strong)
                        .hover({
                            let (selected, strong) = (t.selected, t.border_strong);
                            move |d| d.bg(selected).border_color(strong)
                        })
                        .press(t)
                        .child(icon("x", 15., t.text))
                        .labelled_tip(t.dark, t!("settings-cancel"), "")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.ask = None;
                            cx.notify();
                        })),
                )
                .child(
                    div()
                        .id(("sc-replace", i))
                        .role(Role::Button)
                        .stop(self.stops.get(("sc-replace", i), cx), t)
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .size(dp(30.))
                        .rounded(dp(8.))
                        .cursor_pointer()
                        .bg(crate::ui::primary_fill(0.))
                        .hover(|d| d.bg(crate::ui::primary_fill(1.)))
                        .press_soft()
                        .child(icon("done", 16., crate::theme::primary_words()))
                        .labelled_tip(t.dark, t!("settings-shortcuts-replace"), "")
                        .on_click(cx.listener(|this, _, _, cx| this.confirm_ask(cx))),
                )
        });
        let refused = self
            .refused
            .as_ref()
            .filter(|(r, _)| *r == id)
            .map(|(_, why)| {
                div()
                    .id(("sc-refused", i))
                    // Why the key was refused, said as it shows.
                    .role(Role::Alert)
                    .aria_live(gpui::Live::Assertive)
                    .aria_label(why.clone())
                    .mx(dp(16.))
                    .mb(dp(10.))
                    .child(meta(why.to_string(), t.error))
            });
        div()
            .flex()
            .flex_col()
            .child(line)
            .children(ask)
            .children(refused)
            .into_any_element()
    }

    /// Starts typing a key for `id`: the app's keys are let go meanwhile, so ⌘R or E is
    /// taken as the new key rather than done.
    fn start_record(&mut self, id: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        self.ask = None;
        self.refused = None;
        self.record = Some(Record { id, first: None });
        self.last_record = Some(id);
        self.record_epoch += 1;
        cx.clear_key_bindings();
        window.focus(&self.record_focus, cx);
        cx.notify();
    }

    /// After a key was typed for a shortcut (or Escape): its keys field has the keyboard again.
    fn keys_back(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.last_record {
            self.pending_focus = Some(self.stops.handle(keys_stop(id), cx));
        }
    }

    /// Stops typing a key, if one is being typed, and binds the app's keys again.
    fn end_record(&mut self, cx: &mut Context<Self>) {
        if self.record.take().is_some() {
            self.record_epoch += 1;
            crate::apply_shortcuts(cx);
            cx.notify();
        }
    }

    /// A key pressed while one is being typed.
    fn record_key(&mut self, keystroke: &gpui::Keystroke, cx: &mut Context<Self>) {
        use crate::shortcuts;
        let Some(record) = self.record.clone() else {
            return;
        };
        let m = keystroke.modifiers;
        let plain = !m.platform && !m.control && !m.alt && !m.function;
        if plain && !m.shift && keystroke.key == "escape" {
            self.end_record(cx);
            self.keys_back(cx);
            return;
        }
        let Some(step) = shortcuts::normalize(&keystroke.unparse(crate::shortcuts::OS)) else {
            return;
        };
        let needs_chord = shortcuts::find(record.id).is_some_and(shortcuts::needs_chord);
        match record.first {
            // G, then I: the second step of a two-step key.
            Some(first) if plain => self.commit_key(record.id, format!("{first} {step}"), cx),
            // A plain letter may start a two-step key: it waits a moment for a second.
            None if plain && !needs_chord => {
                self.record = Some(Record {
                    id: record.id,
                    first: Some(step),
                });
                self.record_epoch += 1;
                let epoch = self.record_epoch;
                cx.spawn(async move |this, cx| {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(800))
                        .await;
                    this.update(cx, |this, cx| {
                        if this.record_epoch == epoch
                            && let Some(Record {
                                id,
                                first: Some(first),
                            }) = this.record.clone()
                        {
                            this.commit_key(id, first, cx);
                        }
                    })
                    .ok();
                })
                .detach();
                cx.notify();
            }
            _ => self.commit_key(record.id, step, cx),
        }
    }

    /// The key typed for `id`: given at once, asked about when another action has it, or
    /// refused when it cannot be one.
    fn commit_key(&mut self, id: &'static str, key: String, cx: &mut Context<Self>) {
        use crate::shortcuts::{self, Taken};
        self.end_record(cx);
        self.keys_back(cx);
        let Some(shortcut) = shortcuts::find(id) else {
            return;
        };
        if !shortcuts::fits(shortcut, &key) {
            self.refused = Some((id, t!("settings-shortcuts-needs-chord")));
            cx.notify();
            return;
        }
        let now = shortcuts::current();
        match shortcuts::taken(&now, id, &key, &crate::fixed_keys()) {
            Taken::Fixed(name) => {
                self.refused = Some((
                    id,
                    t!(
                        "settings-shortcuts-fixed",
                        key = shortcuts::glyph(&key),
                        name = name
                    ),
                ));
                cx.notify();
            }
            Taken::Used(losers) => {
                self.ask = Some(Ask {
                    id,
                    keys: vec![key],
                    losers,
                    reset: false,
                });
                cx.notify();
            }
            Taken::Free | Taken::Own => {
                let next = shortcuts::replace(&now, id, &key);
                self.apply_shortcuts(next, cx);
            }
        }
    }

    /// Reset on a row: its own keys again, asking first when another action has one now.
    fn reset_one(&mut self, id: &'static str, cx: &mut Context<Self>) {
        use crate::shortcuts;
        self.refused = None;
        let now = shortcuts::current();
        let keys = shortcuts::defaults(id);
        let losers = shortcuts::losers(&now, id, &keys);
        if losers.is_empty() {
            self.ask = None;
            self.apply_shortcuts(shortcuts::reset_taking(&now, id), cx);
        } else {
            self.ask = Some(Ask {
                id,
                keys,
                losers,
                reset: true,
            });
            cx.notify();
        }
    }

    /// Replace (or take back) in the question: the key moves, and the other actions lose it.
    fn confirm_ask(&mut self, cx: &mut Context<Self>) {
        use crate::shortcuts;
        let Some(ask) = self.ask.take() else {
            return;
        };
        let now = shortcuts::current();
        let next = if ask.reset {
            shortcuts::reset_taking(&now, ask.id)
        } else {
            shortcuts::replace(&now, ask.id, &ask.keys[0])
        };
        self.apply_shortcuts(next, cx);
    }

    /// Puts `next` in effect: kept on this Mac, bound, in the menu bar, and shown in the
    /// main window (the ? sheet, tooltips).
    fn apply_shortcuts(&mut self, next: crate::shortcuts::Overrides, cx: &mut Context<Self>) {
        crate::shortcuts::set_current(next);
        cx.background_spawn(async { crate::shortcuts::save() })
            .detach();
        crate::apply_shortcuts(cx);
        self.owner.update(cx, |_, cx| cx.notify());
        cx.notify();
    }

    fn about(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let n = self.owner.read(cx);
        let (update_ready, update_available, update_checking, update_status) = (
            n.update_ready.clone(),
            n.update_available.clone(),
            n.update_checking,
            n.update_status.clone(),
        );
        vec![
            div()
                .w_full()
                // Room at the sides, so the buttons wrap before they reach the edges.
                .px(dp(24.))
                .flex()
                .flex_col()
                .items_center()
                .gap(dp(14.))
                .child(
                    div()
                        // The page's heading (it has no title): the app's name.
                        .id("about-title")
                        .role(Role::Heading)
                        .aria_level(1)
                        .aria_label("Nimbra")
                        .size(dp(ABOUT_ICON))
                        // The glow follows the icon's own shape, which the image brings.
                        .rounded(dp(ABOUT_ICON / 4.))
                        .shadow(vec![shadow(
                            c(crate::theme::primary().0, 0.45),
                            14.,
                            40.,
                            -6.,
                        )])
                        // The icon as macOS shows it in the same appearance.
                        .child(
                            gpui::img(if t.dark {
                                APP_ICON_DARK.clone()
                            } else {
                                APP_ICON.clone()
                            })
                            .size_full(),
                        ),
                )
                .child(crate::ui::wordmark(t.text))
                .child({
                    // The version, and what the last check for a new one found (said as it
                    // changes).
                    let version = match &update_status {
                        Some(status) => t!(
                            "settings-about-version-status",
                            version = env!("CARGO_PKG_VERSION"),
                            status = status.to_string()
                        ),
                        None => t!(
                            "settings-about-version",
                            version = env!("CARGO_PKG_VERSION")
                        ),
                    };
                    meta(version.clone(), t.text3)
                        .id("about-version")
                        .role(Role::Status)
                        .aria_live(gpui::Live::Polite)
                        .aria_label(version)
                })
                // A narrow window: the buttons wrap onto more rows, centered.
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_wrap()
                        .justify_center()
                        .gap(dp(8.))
                        .pt(dp(4.))
                        // Check for a new version now, or restart into the one that is ready.
                        .child(match &update_ready {
                            Some(_) => crate::ui::glow(
                                button(t, ButtonKind::Primary, &t!("settings-about-restart"), None)
                                    .id("about-update")
                                    .a11y_button(t!("settings-about-restart"))
                                    .stop(self.stops.get("about-update", cx), t)
                                    .press_soft()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.owner.update(cx, |n, cx| n.restart_to_update(cx));
                                    })),
                                "about-update",
                                true,
                            )
                            .into_any_element(),
                            // Linux: the system installs the newer version, once asked to.
                            None if update_available.is_some() => crate::ui::glow(
                                button(
                                    t,
                                    ButtonKind::Primary,
                                    &if update_checking {
                                        t!("settings-about-updating")
                                    } else {
                                        t!("settings-about-update-now")
                                    },
                                    None,
                                )
                                .id("about-update")
                                .a11y_button(if update_checking {
                                    t!("settings-about-updating")
                                } else {
                                    t!("settings-about-update-now")
                                })
                                .stop(self.stops.get("about-update", cx), t)
                                .press_soft()
                                .when(update_checking, |b| b.aria_disabled(true).opacity(0.6))
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.owner.update(cx, |n, cx| n.install_update(cx));
                                    },
                                )),
                                "about-update",
                                !update_checking,
                            )
                            .into_any_element(),
                            None => button(
                                t,
                                ButtonKind::Secondary,
                                &if update_checking {
                                    t!("settings-about-checking")
                                } else {
                                    setting!(
                                        About,
                                        "about-update",
                                        "settings-about-check",
                                        keywords = ["version", "upgrade", "restart"]
                                    )
                                    .label()
                                },
                                None,
                            )
                            .id("about-update")
                            .a11y_button(if update_checking {
                                t!("settings-about-checking")
                            } else {
                                t!("settings-about-check")
                            })
                            .stop(self.stops.get("about-update", cx), t)
                            .press_soft()
                            .when(update_checking, |b| b.aria_disabled(true).opacity(0.6))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.owner.update(cx, |n, cx| n.check_for_updates(cx));
                            }))
                            .into_any_element(),
                        })
                        .child(
                            button(
                                t,
                                ButtonKind::Secondary,
                                &setting!(About, "about-homepage", "settings-about-website")
                                    .label(),
                                None,
                            )
                            .id("about-homepage")
                            .map(|b| setting_button(b, "about-homepage"))
                            .stop(self.stops.get("about-homepage", cx), t)
                            .press_soft()
                            .on_click(|_, _, cx| cx.open_url(HOMEPAGE)),
                        )
                        // The newsletter question, again (`crate::news`), over the main
                        // window.
                        .child(
                            button(
                                t,
                                ButtonKind::Secondary,
                                &setting!(About, "about-news", "settings-about-news").label(),
                                None,
                            )
                            .id("about-news")
                            .map(|b| setting_button(b, "about-news"))
                            .stop(self.stops.get("about-news", cx), t)
                            .press_soft()
                            .on_click(cx.listener(|this, _, _, cx| {
                                crate::show_main_window(cx);
                                this.owner.update(cx, |n, cx| n.open_news(false, cx));
                            })),
                        ),
                )
                // The site's policies, as small links (wrapping in a narrow window).
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_wrap()
                        .justify_center()
                        .items_center()
                        .gap(dp(8.))
                        .text_size(dp(12.))
                        .text_color(t.text3)
                        .child(about_link(
                            t,
                            "about-privacy",
                            setting!(
                                About,
                                "about-privacy",
                                "settings-about-privacy",
                                keywords = ["policy"]
                            )
                            .label(),
                            PRIVACY,
                            self.stops.get("about-privacy", cx),
                        ))
                        .child("·")
                        .child(about_link(
                            t,
                            "about-terms",
                            setting!(
                                About,
                                "about-terms",
                                "settings-about-terms",
                                keywords = ["conditions"]
                            )
                            .label(),
                            TERMS,
                            self.stops.get("about-terms", cx),
                        ))
                        .child("·")
                        // A report to send when something is wrong.
                        .child({
                            let bright = t.text;
                            div()
                                .id("about-diagnostics")
                                .role(Role::Link)
                                .aria_label(t!("settings-tab-diagnostics"))
                                .stop_text(self.stops.get("about-diagnostics", cx), t)
                                .cursor_pointer()
                                .hover(move |s| s.text_color(bright).underline())
                                .child(
                                    setting!(
                                        About,
                                        "about-diagnostics",
                                        "settings-tab-diagnostics",
                                        "settings-diagnostics-detail",
                                        keywords = ["logs", "report", "support"]
                                    )
                                    .label(),
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.show(Tab::Diagnostics, None, cx)
                                }))
                        }),
                )
                .into_any_element(),
        ]
    }
}

/// A set of colours' name in Settings (`ThemeColors::name` is English).
fn colors_name(colors: Colors) -> SharedString {
    match colors {
        Colors::Nimbra => t!("settings-colors-nimbra"),
        Colors::Mono => t!("settings-colors-mono"),
        Colors::One => t!("settings-colors-one"),
        Colors::Nord => t!("settings-colors-nord"),
        Colors::JetBrains => t!("settings-colors-jetbrains"),
        Colors::Meridian => t!("settings-colors-meridian"),
        Colors::Custom => t!("settings-colors-custom"),
    }
}

/// The custom colours' names, in `theme::CUSTOM_ROLES` order.
fn custom_role_names() -> [SharedString; crate::theme::CUSTOM_ROLES] {
    [
        t!("settings-custom-background"),
        t!("settings-custom-text"),
        t!("settings-custom-sidebar"),
        t!("settings-custom-sidebar-text"),
        t!("settings-custom-accent"),
        t!("settings-custom-gradient-end"),
        t!("settings-custom-alert"),
        t!("settings-custom-star"),
        t!("settings-custom-done"),
    ]
}

/// WCAG's contrast ratio of two `0xRRGGBB` colours, from 1 to 21.
fn contrast(a: u32, b: u32) -> f32 {
    let luminance = |hex: u32| {
        let channel = |shift: u32| {
            let v = (hex >> shift & 0xff) as f32 / 255.;
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
    };
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// A picture of the custom colours being edited, with what shows only now and then: the
/// loading bar moving, a selected row, a star, a done check, a reminder and Send.
fn custom_preview(th: &Theme, (from, to): (u32, u32)) -> Div {
    use crate::theme::{c, gradient};
    let line = |w: f32, color| bar(color).w(gpui::relative(w));
    let list_row = |selected: bool, w: f32, mark: AnyElement| {
        div()
            .flex()
            .items_center()
            .gap(dp(6.))
            .px(dp(8.))
            .py(dp(6.))
            .rounded(dp(6.))
            .when(selected, |d| d.bg(th.selected))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(dp(4.))
                    .child(line(w, th.text))
                    .child(line(w * 0.8, th.text3)),
            )
            .child(mark)
    };
    let loading = div().relative().h(dp(2.)).overflow_hidden().child(
        div()
            .absolute()
            .top_0()
            .h_full()
            .w(gpui::relative(0.4))
            .bg(gradient(90., c(from, 0.), c(to, 1.)))
            .with_animation(
                "custom-loading",
                gpui::Animation::new(std::time::Duration::from_millis(1600)).repeat(),
                |bar, delta| bar.left(gpui::relative(delta * 1.4 - 0.4)),
            ),
    );
    div()
        .flex()
        .flex_1()
        .size_full()
        .rounded(dp(INNER))
        .overflow_hidden()
        .bg(th.surface)
        .text_size(dp(10.))
        .child({
            let side = th.in_sidebar();
            // A folder's icon and name, the icon in its tint or the plain colour.
            let item = |i: usize, w: f32| {
                div()
                    .flex()
                    .items_center()
                    .gap(dp(4.))
                    .px(dp(4.))
                    .child(
                        div()
                            .flex_none()
                            .size(dp(5.))
                            .rounded(dp(1.5))
                            .bg(side.label_tint(None, i)),
                    )
                    .child(line(w, side.text2))
            };
            div()
                .flex_none()
                .w(gpui::relative(0.28))
                // GPUI clips to a rectangle: its own outer corners are rounded to fit.
                .rounded_l(dp(INNER))
                .bg(side.sidebar)
                .border_r_1()
                .border_color(side.border)
                .flex()
                .flex_col()
                .gap(dp(7.))
                .px(dp(7.))
                .py(dp(10.))
                .child(
                    div()
                        .px(dp(4.))
                        .py(dp(4.))
                        .rounded(dp(5.))
                        .bg(side.selected)
                        .child(line(0.7, side.violet)),
                )
                .child(div().px(dp(4.)).child(line(0.6, side.text)))
                .child(item(0, 0.55))
                .child(item(1, 0.45))
                .child(item(2, 0.6))
        })
        .child(
            div()
                .flex_1()
                .min_w(dp(0.))
                .flex()
                .flex_col()
                .child(loading)
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(dp(2.))
                        .p(dp(6.))
                        .child(list_row(
                            true,
                            0.7,
                            icon("star", 11., th.amber).into_any_element(),
                        ))
                        .child(list_row(
                            false,
                            0.6,
                            icon("done", 11., th.mint).into_any_element(),
                        ))
                        .child(list_row(
                            false,
                            0.65,
                            div()
                                .flex()
                                .items_center()
                                .gap(dp(3.))
                                .px(dp(5.))
                                .py(dp(2.))
                                .rounded_full()
                                .bg(th.rose.opacity(0.12))
                                .child(icon("bell", 10., th.rose))
                                .into_any_element(),
                        ))
                        .child(div().flex_1())
                        .child(
                            div().flex().justify_end().child(
                                div()
                                    .px(dp(12.))
                                    .py(dp(4.))
                                    .rounded(dp(6.))
                                    .bg(gradient(90., c(from, 1.), c(to, 1.)))
                                    .text_color(th.on_accent())
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(t!("settings-custom-send")),
                            ),
                        ),
                ),
        )
}

/// Why an address could not be added (`AliasRefused`'s own words are English).
fn alias_refused(refused: crate::settings::AliasRefused) -> SharedString {
    use crate::settings::AliasRefused;
    match refused {
        AliasRefused::NotAnAddress => t!("settings-addresses-not-an-address"),
        AliasRefused::OwnAddress => t!("settings-addresses-own-address"),
        AliasRefused::AlreadyThere => t!("settings-addresses-already-there"),
    }
}

/// Nimbra's site and its policies, linked from About.
const HOMEPAGE: &str = "https://nimbra.me";
const PRIVACY: &str = "https://nimbra.me/privacy";
const TERMS: &str = "https://nimbra.me/terms";

/// A small text link that opens `url` in the browser.
fn about_link(
    t: &Theme,
    id: &'static str,
    label: SharedString,
    url: &'static str,
    stop: super::settings_keys::Stop,
) -> impl IntoElement {
    let bright = t.text;
    div()
        .id(id)
        .role(Role::Link)
        .aria_label(label.clone())
        .stop_text(stop, t)
        .cursor_pointer()
        .hover(move |s| s.text_color(bright).underline())
        .child(label)
        .on_click(move |_, _, cx| cx.open_url(url))
}

/// How wide `text` is in the app's medium-weight sans at `size` points.
/// The radius of a picture inside its tile: the tile's 10 less its 2pt border.
const INNER: f32 = 8.;

/// A line of text, drawn as a rounded bar 4pt tall, in a picture of a setting.
fn bar(color: gpui::Hsla) -> Div {
    div().flex_none().h(dp(4.)).rounded_full().bg(color)
}

/// A picture of Inbox zero as `zero` draws it, the same in both themes as the screen is:
/// its sky, the date over the sun or the moon (as the clock puts it now) or Classic's
/// headline, the horizon, and the line of the day under it.
fn zero_picture(zero: ZeroLook) -> Div {
    use super::list::{AURORA, SKY, classic_text, horizon_line, starlight, sun_face};
    use crate::daylight::Body;
    use crate::theme::{c, fade};
    let (body, height) = crate::daylight::place(chrono::Local::now().time());
    let night = starlight(zero, body, height);
    let stars = [
        (0.12, 0.10),
        (0.27, 0.22),
        (0.41, 0.07),
        (0.63, 0.15),
        (0.78, 0.06),
        (0.88, 0.24),
        (0.06, 0.31),
        (0.55, 0.28),
    ]
    .into_iter()
    .map(|(x, y)| {
        div()
            .absolute()
            .left(gpui::relative(x))
            .top(gpui::relative(y))
            .size(dp(1.5))
            .rounded_full()
            .bg(c(0xffffff, 0.6 * night))
    });
    let middle = match (zero, body) {
        (ZeroLook::Classic, _) => classic_text(18.).px(dp(8.)).text_center(),
        // Lower in the sky the lower it is, as on the screen.
        (ZeroLook::Daylight, Body::Sun) => div().pt(dp(10. * (1. - height))).child(
            div()
                .size(dp(16.))
                .rounded_full()
                .bg(sun_face())
                .shadow(vec![shadow(c(0xffc98a, 0.35), 0., 10., 0.)]),
        ),
        (ZeroLook::Daylight, Body::Moon) => {
            div()
                .pt(dp(10. * (1. - height)))
                .child(icon("crescent", 16., c(0xf5f3ef, 1.)))
        }
    };
    // GPUI clips to a rectangle, not to the rounded tile: the sky and each glow over it
    // round their own corners to fit inside the border, as the other pictures do.
    div()
        .relative()
        .size_full()
        .overflow_hidden()
        .rounded(dp(INNER))
        .bg(c(SKY, 1.))
        .children(AURORA.map(|(_, angle, color, alpha, end)| {
            div()
                .absolute()
                .inset_0()
                .rounded(dp(INNER))
                .bg(fade(angle, color, alpha, end))
        }))
        .children(stars)
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .flex_col()
                .items_center()
                .child(
                    div()
                        .h(gpui::relative(super::list::HORIZON))
                        .w_full()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(dp(6.))
                        .child(bar(c(0xffffff, 0.45)).w(gpui::relative(0.24)).h(dp(3.)))
                        .child(middle),
                )
                .child(horizon_line().w(gpui::relative(0.8)))
                .child(
                    div()
                        .flex_1()
                        .w_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(bar(c(0xffffff, 0.35)).w(gpui::relative(0.5)).h(dp(3.))),
                ),
        )
}

/// A picture of the window in the current theme: the sidebar, and the list's rows as
/// `look` lays them out, across the window with no split, else beside a conversation.
fn window_picture(t: &Theme, look: ListLook) -> Div {
    let ListLook {
        no_split,
        density,
        separation,
        starred_first,
        ..
    } = look;
    // Beside the reading pane rows stay stacked, only closer together (`RowText`).
    let (lines, pad) = match density {
        Density::Default => (2, 6.),
        Density::Comfortable if no_split => (1, 6.),
        Density::Compact if no_split => (1, 3.),
        Density::Comfortable => (2, 4.),
        Density::Compact => (2, 2.),
    };
    let list = list_picture(t, lines, pad, separation, starred_first);
    let content = if no_split {
        list
    } else {
        let reader = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(dp(0.))
            .gap(dp(5.))
            .p(dp(8.))
            .child(bar(t.text2).w(dp(30.)).h(dp(5.)))
            .child(bar(t.border_strong).w_full())
            .child(bar(t.border_strong).w(gpui::relative(0.8)))
            .child(bar(t.border_strong).w(gpui::relative(0.9)));
        div()
            .flex()
            .child(
                list.flex_none()
                    .w(gpui::relative(0.45))
                    .border_r_1()
                    .border_color(t.border),
            )
            .child(reader)
    };
    div()
        .flex()
        .size_full()
        .rounded(dp(INNER))
        .overflow_hidden()
        .bg(t.surface)
        .child(
            div()
                .flex_none()
                .w(dp(22.))
                .h_full()
                // GPUI clips to a rectangle: its own outer corners are rounded to fit.
                .rounded_l(dp(INNER))
                .bg(t.sidebar)
                .border_r_1()
                .border_color(t.border),
        )
        .child(content.flex_1().min_w(dp(0.)))
}

/// Rows of the message list in a picture: `lines` of text each (one: the subject beside
/// the sender), `pad` above and below, set apart as `separation` says. Starred first, two
/// starred rows go above the rest, each part under its section's title.
fn list_picture(
    t: &Theme,
    lines: usize,
    pad: f32,
    separation: Separation,
    starred_first: bool,
) -> Div {
    // `n`: how many rows are above it.
    let row = |n: usize, starred: bool| {
        let text = if lines == 1 {
            div()
                .flex()
                .flex_1()
                .items_center()
                .gap(dp(5.))
                .child(bar(t.text2).w(dp(16.)))
                .child(bar(t.border_strong).flex_1())
        } else {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .gap(dp(3.))
                .child(bar(t.text2).w(dp(22.)))
                .child(bar(t.border_strong).w_full())
        };
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(5.))
            .px(dp(7.))
            .py(dp(pad))
            .relative()
            .when(separation == Separation::Stripes && n % 2 == 1, |d| {
                d.bg(t.stripe())
            })
            .when(
                separation == Separation::Lines && n > 0 && !(starred_first && n == 2),
                |d| {
                    d.child(
                        div()
                            .absolute()
                            .top_0()
                            .left(dp(18.))
                            .right(dp(7.))
                            .h(dp(1.))
                            .bg(t.border_strong),
                    )
                },
            )
            .child(
                div()
                    .flex_none()
                    .size(dp(6.))
                    .rounded_full()
                    .bg(t.border_strong),
            )
            .child(text)
            .when(starred, |d| d.child(icon("star", 7., t.amber)))
    };
    let title = || {
        div()
            .flex_none()
            .px(dp(7.))
            .py(dp(4.))
            .flex()
            .items_center()
            .gap(dp(4.))
            .child(bar(t.text2).w(dp(18.)))
            .when(separation == Separation::Lines, |d| {
                d.child(div().flex_1().h(dp(1.5)).bg(t.border_strong))
            })
    };
    let list = div().flex().flex_col().overflow_hidden();
    if starred_first {
        list.child(title())
            .children((0..2).map(|n| row(n, true)))
            .child(title())
            .children((2..10).map(|n| row(n, false)))
    } else {
        list.children((0..10).map(|n| row(n, false)))
    }
}

/// How wide `text` is drawn in the controls' medium sans at `size` (`app::text_width_in`).
/// How many of `count` tiles go in a row of `room` (design points) with `gap` between
/// them: the most that leaves each at least `least` wide, from the counts that split them
/// into rows of the same length (6 into 6, 3 or 2), or with the last one short by one (7
/// into 4 and 3), so the rows stay even; the fewest of those where none leaves enough.
fn per_row(count: usize, room: f32, gap: f32, least: f32) -> usize {
    let counts: Vec<usize> = (1..=count.max(1))
        .rev()
        .filter(|k| count.is_multiple_of(*k) || (count + 1).is_multiple_of(*k))
        .collect();
    counts
        .iter()
        .copied()
        .find(|&k| (room - gap * (k - 1) as f32) / k as f32 >= least)
        .unwrap_or(counts.last().copied().unwrap_or(1))
}

fn label_width(cx: &App, text: &str, size: f32) -> f32 {
    crate::app::text_width_in(text, size, crate::theme::SANS, FontWeight::MEDIUM, cx)
}

/// Running as Nimbra.app, which is what macOS registers handlers and defaults for; on
/// Linux, installed with its desktop file, which is what the desktop registers.
fn bundled() -> bool {
    #[cfg(target_os = "macos")]
    {
        crate::notify::available()
    }
    #[cfg(target_os = "linux")]
    {
        crate::freedesktop::installed()
    }
    // Registered by the installer with Windows' default apps (`mail_app_windows`).
    #[cfg(target_os = "windows")]
    {
        crate::mail_app_windows::installed()
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        false
    }
}

/// A source's name, and what it sends where.
fn source_setting(source: nimbra_core::avatars::Source) -> &'static SettingMeta {
    use nimbra_core::avatars::Source;
    match source {
        Source::Apple => setting!(
            Appearance,
            "source-apple",
            "settings-apple-contacts",
            "settings-source-apple-detail",
            available = |n| super::apple_contacts::ON_THIS_SYSTEM && n.apple.wanted()
        ),
        Source::Business => setting!(
            Appearance,
            "source-business",
            "settings-source-business",
            "settings-source-business-detail"
        ),
        Source::Gravatar => setting!(
            Appearance,
            "source-gravatar",
            "settings-source-gravatar",
            "settings-source-gravatar-detail"
        ),
        Source::Website => setting!(
            Appearance,
            "source-website",
            "settings-source-website",
            "settings-source-website-detail"
        ),
        Source::Google => setting!(
            Appearance,
            "source-google",
            "settings-source-google",
            "settings-source-google-detail"
        ),
    }
}

/// A source of profile pictures being dragged to another place in Settings › Appearance,
/// and what follows the pointer meanwhile: its row.
#[derive(Clone)]
struct DraggedSource {
    id: String,
    /// Its row, which its card is (`glide::lifted`).
    look: crate::glide::Look,
    dark: bool,
}

impl crate::glide::Card for DraggedSource {
    fn card(
        &self,
        pose: crate::glide::Pose,
        _: gpui::Point<gpui::Pixels>,
        size: Option<gpui::Size<gpui::Pixels>>,
    ) -> AnyElement {
        lifted_row(&self.look, size, pose.lift, self.dark)
    }

    fn scales(&self) -> bool {
        false
    }
}

/// An account being dragged to another place in Settings › Accounts, and what follows the
/// pointer meanwhile: its row.
#[derive(Clone)]
struct DraggedAccount {
    id: String,
    /// Its row, which its card is (`glide::lifted`).
    look: crate::glide::Look,
    dark: bool,
}

impl crate::glide::Card for DraggedAccount {
    fn card(
        &self,
        pose: crate::glide::Pose,
        _: gpui::Point<gpui::Pixels>,
        size: Option<gpui::Size<gpui::Pixels>>,
    ) -> AnyElement {
        lifted_row(&self.look, size, pose.lift, self.dark)
    }

    fn scales(&self) -> bool {
        false
    }
}

/// A Settings row lifted off its card, in the window's type, rounded as the cards are.
fn lifted_row(
    look: &crate::glide::Look,
    size: Option<gpui::Size<gpui::Pixels>>,
    lift: f32,
    dark: bool,
) -> AnyElement {
    let t = Theme::of(dark);
    let row = div()
        .font_family(crate::theme::SANS)
        .text_size(dp(13.))
        .line_height(dp(18.))
        .text_color(t.text)
        .child(look());
    crate::glide::lifted(row.into_any_element(), size, 14., lift, &t)
}

/// Where an account's mail comes from, for the logo at the end of its row.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Provider {
    Gmail,
    Microsoft,
    Proton,
    Other,
}

/// The account's provider, and the words for its tooltip.
fn provider_of(account: &crate::settings::AccountRef) -> (Provider, String) {
    if account.proton {
        return (Provider::Proton, "Proton Mail".into());
    }
    if let Some(server) = &account.jmap {
        return (Provider::Other, jmap_provider(server).into());
    }
    let Some(servers) = &account.servers else {
        return (Provider::Gmail, "Gmail".into());
    };
    let host = servers.imap.host.to_lowercase();
    if account.oauth.as_deref() == Some("microsoft")
        || host.ends_with("outlook.com")
        || host.ends_with("office365.com")
    {
        (Provider::Microsoft, "Microsoft · Outlook".into())
    } else if host == "imap.gmail.com" || host == "imap.googlemail.com" {
        (Provider::Gmail, "Gmail · IMAP".into())
    } else {
        (Provider::Other, format!("IMAP · {}", servers.imap.host))
    }
}

/// A JMAP account's provider, in words: Fastmail for Fastmail's session, else JMAP.
fn jmap_provider(server: &crate::jmap::Server) -> &'static str {
    if server.is_fastmail() {
        "Fastmail"
    } else {
        "JMAP"
    }
}

/// Gmail's "M" in its colours: a PNG made from `assets/gmail.svg`
/// (`rsvg-convert -w 64 assets/gmail.svg -o assets/gmail.png`), as GPUI draws an SVG
/// image with its red and blue swapped.
static GMAIL_LOGO: std::sync::LazyLock<std::sync::Arc<gpui::Image>> =
    std::sync::LazyLock::new(|| crate::ui::png(include_bytes!("../assets/gmail.png")));

/// The provider's logo, about `size` wide.
fn provider_logo(t: &Theme, kind: Provider, size: f32) -> AnyElement {
    match kind {
        Provider::Gmail => gpui::img(GMAIL_LOGO.clone())
            .w(dp(size))
            .h(dp(size * 0.75))
            .into_any_element(),
        // Microsoft's four squares.
        Provider::Microsoft => {
            let side = (size - 1.) / 2.;
            let square = |hex: u32| div().size(dp(side)).bg(c(hex, 1.));
            div()
                .flex()
                .flex_col()
                .gap(dp(1.))
                .child(
                    div()
                        .flex()
                        .gap(dp(1.))
                        .child(square(0xf25022))
                        .child(square(0x7fba00)),
                )
                .child(
                    div()
                        .flex()
                        .gap(dp(1.))
                        .child(square(0x00a4ef))
                        .child(square(0xffb900)),
                )
                .into_any_element()
        }
        Provider::Proton => crate::app::add_account::proton_logo(size).into_any_element(),
        Provider::Other => icon("mail", size, t.text2).into_any_element(),
    }
}

/// What the list of accounts under an account field picks.
#[derive(Clone, Copy, PartialEq)]
enum AccountPick {
    /// The account whose signatures Settings › Composing shows.
    Signatures,
    /// The account new messages are sent from (`Settings::default_account`).
    SendFrom,
    /// The account whose other addresses Settings › Composing shows.
    Addresses,
}

/// Gmail's settings, on the accounts tab, where "Send mail as" addresses are added.
/// The id of the signature picker of an account's `i`th alias (`alias_signatures`): made
/// once for each place, as the pickers keep their state by a `&'static str`.
fn alias_signature_id(i: usize) -> &'static str {
    static IDS: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());
    let mut ids = IDS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    while ids.len() <= i {
        let id = format!("alias-sig-{}", ids.len());
        ids.push(Box::leak(id.into_boxed_str()));
    }
    ids[i]
}

const GMAIL_SEND_AS: &str = "https://mail.google.com/mail/u/0/#settings/accounts";

/// The add row's address placeholder for an account: a name at its domain.
fn alias_placeholder(email: &str) -> String {
    address_placeholder("name", email)
}

/// `local` at the domain of `email`, or at example.com when it has none.
fn address_placeholder(local: &str, email: &str) -> String {
    match email.rsplit_once('@') {
        Some((_, domain)) if !domain.trim().is_empty() => format!("{local}@{}", domain.trim()),
        _ => format!("{local}@example.com"),
    }
}

/// A choice's own `pick`, run with the option's index.
type OptionPick = std::rc::Rc<dyn Fn(&mut SettingsWindow, usize, &mut Context<SettingsWindow>)>;

/// Where a list field is in the window (left, bottom, width), set as it draws.
type ChoiceAnchorPlace = (f32, f32, f32);
type ChoiceAnchor = std::rc::Rc<std::cell::Cell<ChoiceAnchorPlace>>;

/// A row of a choice's list: its height, and what it has besides the label (its padding,
/// 8 a side, the check, 14, and the gap before it, 10, inside the list's own 4 and 1).
const OPTION_ROW: f32 = 32.;
const OPTION_ROW_CHROME: f32 = 2. * 8. + 10. + 14. + 2. * (4. + 1.);
/// The most rows a choice's list shows at once (the languages are more): the half row
/// shows it scrolls.
const MAX_OPTION_ROWS: f32 = 11.5;

/// What a list under a Settings field picks.
#[derive(Clone)]
enum ListPick {
    Account(AccountPick),
    Option(OptionPick),
}

/// A folder picked for a job on an account's page (`SettingsWindow::pick_mailbox`).
#[derive(Clone, Debug, PartialEq)]
struct MailboxPick {
    account: String,
    role: nimbra_core::mail::Role,
    /// Its label id; `None` for the server's own.
    label: Option<String>,
    /// As the list shows it, for the dialog.
    name: String,
    /// The list's stop, which has the keyboard again once the dialog closes.
    stop: &'static str,
}

/// The folders Settings offers for `role` on an account's page (`mailboxes_group`): its
/// own folders, and the ones picked for a job, which are no labels while they do it. Not a
/// tag, a shared mailbox's folder, NetEase's fixed ones or Proton Mail Bridge's labels, nor
/// a folder the server gives a job (`server`, as last seen; the inbox is never listed):
/// core gives none of those a job. Not one picked for another job either: one folder does
/// one job. By name.
fn offered_folders(
    labels: &[mail::Label],
    doing: &[(nimbra_core::mail::Role, mail::Label)],
    server: &[String],
    chosen: &nimbra_core::settings::Mailboxes,
    role: nimbra_core::mail::Role,
) -> Vec<mail::Label> {
    use nimbra_core::mail::Proton;
    use nimbra_core::settings::Mailboxes;
    let picked = |id: &str| {
        Mailboxes::ROLES
            .iter()
            .find(|r| chosen.get(**r) == Some(id))
            .copied()
    };
    let mut seen = std::collections::HashSet::new();
    let mut offered: Vec<mail::Label> = labels
        .iter()
        .chain(
            doing
                .iter()
                .filter(|(r, l)| chosen.get(*r) == Some(l.id.as_str()))
                .map(|(_, l)| l),
        )
        .filter(|l| {
            l.shared.is_none()
                && !l.fixed
                && !l.is_tag()
                && l.proton != Some(Proton::Labels)
                && !server.contains(&l.id)
                && picked(l.id.as_str()).is_none_or(|r| r == role)
        })
        .filter(|l| seen.insert(l.id.clone()))
        .cloned()
        .collect();
    offered.sort_by_key(|l| l.name.to_lowercase());
    offered
}

/// An option's place in a tree of folders (`SettingsWindow::choice_tree`).
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct OptionTree {
    /// How far in: 0 at the top.
    depth: usize,
    /// Its own part of the name.
    own: String,
    /// The options it is inside, the top one first.
    above: Vec<usize>,
    /// Folders are inside it.
    parent: bool,
}

/// The list under a field in Settings (an account field, or a choice too wide for its row):
/// a window of its own, like the menus, so it can hang over the signature editor (a native
/// view).
pub(super) struct AccountPicker {
    owner: gpui::WeakEntity<SettingsWindow>,
    pick: ListPick,
    accounts: Vec<super::menus::AccountChoice>,
    /// A choice's options (label, picked), when it lists those.
    options: Vec<(String, bool)>,
    /// Each option's Space, drawn as its chip before its label (the account page's Space).
    chips: Vec<crate::settings::Space>,
    /// The options as a tree of folders, one row each (`choice_tree`); `None` for a list.
    tree: Option<Vec<OptionTree>>,
    /// The folders whose folders inside show, by option.
    open: std::collections::HashSet<usize>,
    dark: bool,
    /// The list's keyboard focus (taken as it opens), and the item ↑ and ↓ moved to.
    focus: FocusHandle,
    focused: bool,
    at: usize,
    /// The list's scroll, when it is taller than its window.
    scroll: gpui::ScrollHandle,
}

impl AccountPicker {
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.owner
            .update(cx, |settings, _| settings.sig_picker = None)
            .ok();
        window.remove_window();
    }

    /// The items shown, in order: every one, but a folder's folders only while it is open.
    fn shown(&self) -> Vec<usize> {
        if !matches!(self.pick, ListPick::Option(_)) {
            return (0..self.accounts.len()).collect();
        }
        (0..self.options.len())
            .filter(|i| {
                self.tree
                    .as_ref()
                    .and_then(|tree| tree.get(*i))
                    .is_none_or(|row| row.above.iter().all(|a| self.open.contains(a)))
            })
            .collect()
    }

    /// ↑ or ↓: the item shown before or after the one marked.
    fn step(&mut self, by: isize, cx: &mut Context<Self>) {
        crate::ui::set_keyboard_focus(true);
        let shown = self.shown();
        let here = shown.iter().position(|i| *i == self.at).unwrap_or(0) as isize;
        let to = (here + by).clamp(0, shown.len().saturating_sub(1) as isize) as usize;
        self.at = shown.get(to).copied().unwrap_or(0);
        self.scroll.scroll_to_item(to);
        cx.notify();
    }

    /// → or ←, or its arrow: the folders inside the folder at `i` shown or hidden. Folding
    /// one with the item marked inside marks the folder.
    fn fold(&mut self, i: usize, open: bool, cx: &mut Context<Self>) {
        let Some(row) = self.tree.as_ref().and_then(|tree| tree.get(i)) else {
            return;
        };
        if !row.parent {
            return;
        }
        if open {
            self.open.insert(i);
        } else {
            self.open.remove(&i);
            let inside = self
                .tree
                .as_ref()
                .and_then(|tree| tree.get(self.at))
                .is_some_and(|row| row.above.contains(&i));
            if inside {
                self.at = i;
            }
        }
        cx.notify();
    }

    /// The item at `i` picked (a click, or Return on the one marked), and the list closed.
    fn choose(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        match self.pick.clone() {
            ListPick::Option(pick) => {
                self.owner
                    .update(cx, |settings, cx| pick(settings, i, cx))
                    .ok();
            }
            ListPick::Account(pick) => {
                let Some(picked) = self.accounts.get(i).map(|a| a.id.clone()) else {
                    return;
                };
                self.owner
                    .update(cx, |settings, cx| match pick {
                        AccountPick::Signatures => settings.pick_account(picked, cx),
                        AccountPick::Addresses => settings.pick_alias_account(picked, cx),
                        AccountPick::SendFrom => settings
                            .owner
                            .update(cx, |n, cx| n.set_default_account(picked, cx)),
                    })
                    .ok();
            }
        }
        self.close(window, cx);
    }
}

impl Render for AccountPicker {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Every window draws at the interface zoom.
        crate::ui::apply_zoom(window);
        // The keys go to the list as it opens: ↑ ↓, Return, Escape.
        if !self.focused {
            self.focused = true;
            window.focus(&self.focus, cx);
        }
        let t = Theme::of(self.dark);
        let hover = t.hover;
        // The item ↑ and ↓ moved to, once the keyboard is in use.
        let marked = crate::ui::keyboard_focus().then_some(self.at);
        let rows: Vec<Stateful<Div>> = if matches!(self.pick, ListPick::Option(_)) {
            self.shown()
                .into_iter()
                .map(|i| {
                    let (label, on) = &self.options[i];
                    let row = self.tree.as_ref().and_then(|tree| tree.get(i));
                    let depth = row.map_or(0, |row| row.depth);
                    let name = row
                        .filter(|row| !row.own.is_empty())
                        .map_or(label.clone(), |row| row.own.clone());
                    // A folder with folders inside: its arrow shows or hides them.
                    let arrow = row.filter(|row| row.parent).map(|_| {
                        let open = self.open.contains(&i);
                        let bright = t.text;
                        div()
                            .id(("picker-fold", i))
                            .flex_none()
                            .p(dp(4.))
                            .m(dp(-4.))
                            .cursor_pointer()
                            .child(super::sidebar::fold_chevron(
                                icon("down", super::sidebar::FOLD_ARROW, t.text3)
                                    .hover(move |s| s.text_color(bright)),
                                open,
                                None,
                            ))
                            .own_press()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.fold(i, !open, cx)
                            }))
                    });
                    div()
                        .id(("picker-option", i))
                        // An option for a screen reader: picked or not, where it is in the
                        // tree of folders, and the one ↑ and ↓ are on.
                        .role(Role::ListBoxOption)
                        .aria_label(name.clone())
                        .aria_selected(*on)
                        .when(self.tree.is_some(), |d| d.aria_level(depth + 1))
                        .when_some(row.filter(|row| row.parent), |d, _| {
                            d.aria_expanded(self.open.contains(&i))
                        })
                        .when(i == self.at, |d| d.aria_active_descendant())
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(dp(10.))
                        .h(dp(OPTION_ROW))
                        .px(dp(8.))
                        .rounded(dp(7.))
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover))
                        .when(marked == Some(i), |d| d.bg(hover))
                        .press(&t)
                        .children(
                            self.chips
                                .get(i)
                                .map(|space| super::spaces::space_chip(&t, space, 20., 14., 6.)),
                        )
                        .pl(dp(8. + super::sidebar::LABEL_INDENT * depth as f32))
                        .child(
                            div()
                                .flex()
                                .flex_1()
                                .min_w(dp(0.))
                                .items_center()
                                .gap(dp(6.))
                                .whitespace_nowrap()
                                .child(name)
                                .children(arrow),
                        )
                        .when(*on, |d| d.child(icon("done", 14., t.violet)))
                        .on_click(
                            cx.listener(move |this, _, window, cx| this.choose(i, window, cx)),
                        )
                })
                .collect()
        } else {
            self.accounts
                .iter()
                .enumerate()
                .map(|(i, account)| {
                    super::menus::account_row(&t, ("picker-account", i), account)
                        .role(Role::ListBoxOption)
                        .aria_label(account.email.clone())
                        .aria_selected(account.on)
                        .when(i == self.at, |d| d.aria_active_descendant())
                        .when(marked == Some(i), |d| d.bg(hover))
                        .on_click(
                            cx.listener(move |this, _, window, cx| this.choose(i, window, cx)),
                        )
                })
                .collect()
        };
        super::menus::account_list(&t, &self.scroll, rows)
            .id("settings-list")
            .role(Role::ListBox)
            .key_context("SettingsList")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &ListUp, _, cx| this.step(-1, cx)))
            .on_action(cx.listener(|this, _: &ListDown, _, cx| this.step(1, cx)))
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
                match event.keystroke.key.as_str() {
                    "right" => this.fold(this.at, true, cx),
                    "left" => this.fold(this.at, false, cx),
                    _ => {}
                }
            }))
            .on_action(cx.listener(|this, _: &ListChoose, window, cx| {
                let at = this.at;
                this.choose(at, window, cx)
            }))
            .on_action(cx.listener(|this, _: &Dismiss, window, cx| this.close(window, cx)))
    }
}

/// One block of a signature's Preview: the reader's look, without its selection and links
/// (nothing in Settings opens a link), and images as placeholders.
fn preview_block(t: &Theme, at: usize, block: &Block) -> AnyElement {
    let highlights: Vec<_> = block
        .spans
        .iter()
        .map(|span| {
            let style = gpui::HighlightStyle {
                font_weight: span.bold.then_some(FontWeight::SEMIBOLD),
                font_style: span.italic.then_some(gpui::FontStyle::Italic),
                color: span.link.is_some().then_some(t.violet),
                background_color: span.code.then_some(t.hover),
                underline: span.link.is_some().then(|| gpui::UnderlineStyle {
                    thickness: px(1.),
                    color: Some(t.violet.opacity(0.5)),
                    wavy: false,
                }),
                ..Default::default()
            };
            (span.range.clone(), style)
        })
        .collect();
    let text = || StyledText::new(block.text.clone()).with_highlights(highlights.clone());
    let element = match &block.kind {
        Kind::Paragraph => div().child(text()),
        Kind::Heading(level) => {
            let size = match level {
                1 => 20.,
                2 => 17.,
                _ => 15.,
            };
            div()
                .text_size(dp(size))
                .line_height(dp(size * 1.35))
                .font_weight(FontWeight::SEMIBOLD)
                .child(text())
        }
        Kind::Item { marker, depth } => div()
            .flex()
            .gap(dp(10.))
            .pl(dp(4. + 20. * *depth as f32))
            .child(
                div()
                    .flex_none()
                    .min_w(dp(14.))
                    .text_color(t.text3)
                    .child(marker.clone()),
            )
            .child(div().flex_1().min_w(dp(0.)).child(text())),
        Kind::Code => div()
            .font_family(crate::theme::MONO)
            .text_size(dp(12.5))
            .child(text()),
        Kind::Rule => div().h(dp(1.)).my(dp(6.)).bg(t.border),
        Kind::Image { src, .. } if let Some(image) = crate::signature_images::image(src) => {
            div().py(dp(2.)).child(
                gpui::img(image)
                    .max_w_full()
                    .max_h(dp(160.))
                    .object_fit(gpui::ObjectFit::ScaleDown),
            )
        }
        Kind::Image { alt, .. } => div()
            .flex()
            .items_center()
            .gap(dp(8.))
            .py(dp(2.))
            .text_size(dp(12.))
            .text_color(t.text3)
            .child(icon("image", 14., t.text3))
            .child(if alt.is_empty() {
                t!("settings-signature-image")
            } else {
                t!("settings-signature-image-alt", alt = alt)
            }),
    };
    // For a screen reader: a heading at its level, an image by its description, the rest
    // as text; a rule is decoration.
    let element = match &block.kind {
        Kind::Rule => element.id(("sig-block", at)),
        Kind::Heading(level) => element
            .id(("sig-block", at))
            .role(Role::Heading)
            .aria_level(*level as usize)
            .when_speaking(|d| d.aria_label(block.text.to_string())),
        Kind::Image { alt, .. } => {
            element
                .id(("sig-block", at))
                .role(Role::Image)
                .aria_label(if alt.is_empty() {
                    t!("settings-signature-image")
                } else {
                    alt.to_string().into()
                })
        }
        _ => element
            .id(("sig-block", at))
            .role(Role::Label)
            .when_speaking(|d| d.aria_label(block.text.to_string())),
    };
    if block.quote > 0 {
        div()
            .pl(dp(12.))
            .border_l_2()
            .border_color(t.border_strong)
            .text_color(t.text3)
            .child(element)
            .into_any_element()
    } else {
        element.into_any_element()
    }
}

#[cfg(test)]
#[path = "settings_window_tests.rs"]
mod window_tests;

#[cfg(test)]
#[path = "settings_a11y_tests.rs"]
mod a11y_tests;

#[cfg(test)]
#[path = "display_tests.rs"]
mod display_tests;

#[cfg(test)]
mod switch_tests {
    use super::*;

    fn kept() -> usize {
        SLIDES.with_borrow(|slides| slides.len())
    }

    #[test]
    fn a_switch_first_drawn_rests_and_keeps_nothing() {
        let now = Instant::now();
        let id = gpui::ElementId::from("first");
        assert_eq!(knob(&id, true, now), (1., false));
        assert_eq!(knob(&id, false, now), (0., false));
        assert_eq!(kept(), 0);
    }

    #[test]
    fn a_clicked_switch_slides_and_is_dropped_when_done() {
        let now = Instant::now();
        let id = gpui::ElementId::from("clicked");
        flipped(id.clone(), false, now);
        // Drawn before the setting flips: still where it was.
        assert_eq!(knob(&id, false, now), (0., false));
        assert_eq!(knob(&id, true, now), (0., true));
        let (half, sliding) = knob(&id, true, now + SLIDE_TIME / 2);
        assert!(sliding);
        assert!((half - 0.5).abs() < 0.01, "{half}");
        assert_eq!(knob(&id, true, now + SLIDE_TIME), (1., false));
        assert_eq!(kept(), 0);
    }

    #[test]
    fn a_click_that_flips_nothing_is_dropped_too() {
        let now = Instant::now();
        let id = gpui::ElementId::from("refused");
        flipped(id.clone(), true, now);
        assert_eq!(knob(&id, true, now), (1., false));
        assert_eq!(kept(), 1);
        assert_eq!(knob(&id, true, now + SLIDE_TIME), (1., false));
        assert_eq!(kept(), 0);
    }

    #[test]
    fn a_second_click_mid_slide_turns_back_from_where_the_knob_is() {
        let now = Instant::now();
        let id = gpui::ElementId::from("twice");
        flipped(id.clone(), false, now);
        let mid = now + SLIDE_TIME / 2;
        let (at, _) = knob(&id, true, mid);
        flipped(id.clone(), true, mid);
        let (back, sliding) = knob(&id, false, mid);
        assert!(sliding);
        assert!((back - at).abs() < 0.001);
        assert_eq!(knob(&id, false, mid + SLIDE_TIME), (0., false));
    }
}

#[cfg(test)]
mod provider_tests {
    use super::*;
    use crate::servers::{Security, Server, Servers};

    fn account(host: Option<&str>, oauth: Option<&str>) -> crate::settings::AccountRef {
        let server = |host: &str| Server::new(host, 993, Security::Tls);
        crate::settings::AccountRef {
            mailboxes: Default::default(),
            shared_mailboxes: Vec::new(),
            space: None,
            nickname: String::new(),
            color: None,
            id: "a".into(),
            email: "a@example.com".into(),
            name: String::new(),
            servers: host.map(|host| Servers {
                username: "a@example.com".into(),
                imap: server(host),
                smtp: server(host),
            }),
            oauth: oauth.map(str::to_string),
            aliases: Vec::new(),
            jmap: None,
            proton: false,
            own: Default::default(),
        }
    }

    fn jmap(session_url: &str) -> crate::settings::AccountRef {
        crate::settings::AccountRef {
            jmap: Some(crate::jmap::Server {
                session_url: session_url.into(),
                username: "a@example.com".into(),
                login: None,
            }),
            ..account(None, None)
        }
    }

    #[test]
    fn the_address_placeholder_is_at_the_accounts_domain() {
        assert_eq!(
            alias_placeholder("mira@northwind.studio"),
            "name@northwind.studio"
        );
        assert_eq!(alias_placeholder("odd"), "name@example.com");
        assert_eq!(alias_placeholder("odd@"), "name@example.com");
    }

    #[test]
    fn each_account_shows_where_its_mail_comes_from() {
        assert_eq!(provider_of(&account(None, None)).0, Provider::Gmail);
        assert_eq!(
            provider_of(&account(Some("imap.gmail.com"), None)).0,
            Provider::Gmail
        );
        assert_eq!(
            provider_of(&account(Some("outlook.office365.com"), Some("microsoft"))).0,
            Provider::Microsoft
        );
        let zoho = provider_of(&account(Some("imap.zoho.com"), None));
        assert_eq!(zoho, (Provider::Other, "IMAP · imap.zoho.com".to_string()));
        // A JMAP account has no servers, and is not Gmail for it.
        assert_eq!(
            provider_of(&jmap("https://api.fastmail.com/jmap/session")),
            (Provider::Other, "Fastmail".to_string())
        );
        assert_eq!(
            provider_of(&jmap("https://example.com/.well-known/jmap")),
            (Provider::Other, "JMAP".to_string())
        );
    }

    #[test]
    fn kinds_are_read_as_before_for_gmail_imap_and_microsoft() {
        use nimbra_core::accounts::Kind;
        assert_eq!(account(None, None).kind(), Kind::Gmail);
        assert_eq!(account(Some("imap.gmail.com"), None).kind(), Kind::Imap);
        assert_eq!(account(Some("imap.zoho.com"), None).kind(), Kind::Imap);
        assert_eq!(
            account(Some("outlook.office365.com"), Some("microsoft")).kind(),
            Kind::Microsoft
        );
        assert_eq!(
            jmap("https://api.fastmail.com/jmap/session").kind(),
            Kind::Jmap
        );
    }
}

/// A key being typed in Settings › Shortcuts, for `id`: `first` is the step typed so far
/// of a two-step key (G, then I).
/// A shortcut's keys field's stop id.
fn keys_stop(id: &'static str) -> SharedString {
    SharedString::from(format!("sc-keys-{id}"))
}

#[derive(Clone)]
struct Record {
    id: &'static str,
    first: Option<String>,
}

/// A question before keys move to `id` from `losers`: a new key, or its own keys back
/// (`reset`).
struct Ask {
    id: &'static str,
    keys: Vec<String>,
    losers: Vec<&'static str>,
    reset: bool,
}

/// A Copy button (`ui::button`) showing a check in place of its words while `copied`, at
/// the same size.
fn copied_mark(button: Div, copied: bool, t: &Theme) -> Div {
    if !copied {
        return button;
    }
    button
        .relative()
        .text_color(gpui::transparent_black())
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .child(icon("done", 16., t.text)),
        )
}
