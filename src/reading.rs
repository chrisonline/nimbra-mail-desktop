//! The reading pane: a thread and its messages, their headers and attachments, the original
//! HTML view beside the native one, printing and unsubscribing.

use super::selection::BLOCK_IDS;
use super::*;
use crate::data::Header;
use crate::print;
use crate::ui::ATTACHED_GAP;

/// Remote images kept in memory across conversations: past this many they go as the next
/// conversation is opened (`Nimbra::images_on_open`).
const KEPT_IMAGES: usize = 200;

/// "Fri, Nov 21, 2026 at 9:41 PM", as the Mac shows dates (`when`); empty when unknown.
pub(super) fn long_date(timestamp_ms: i64) -> String {
    if timestamp_ms <= 0 {
        return String::new();
    }
    crate::when::millis(timestamp_ms, crate::when::LONG)
}

/// "Fri, Nov 21, 2026 at 9:41:07 PM": a message's exact date, to the second, for its
/// details, where two emails from the same minute can be told apart. Empty when unknown.
pub(super) fn exact_date(timestamp_ms: i64) -> String {
    if timestamp_ms <= 0 {
        return String::new();
    }
    crate::when::millis(timestamp_ms, crate::when::LONG_SECONDS)
}

pub(super) fn downloads_dir() -> anyhow::Result<std::path::PathBuf> {
    crate::folders::downloads().ok_or_else(|| anyhow::anyhow!("no home folder"))
}

/// Writes `bytes` to a new file in `dir` named `name` or, when that is taken, "Plan 2.pdf"
/// and on. Only a file it creates is opened: never one already there, nor through a link.
pub(crate) fn save_new(
    dir: &std::path::Path,
    name: &str,
    bytes: &[u8],
) -> anyhow::Result<std::path::PathBuf> {
    use std::io::Write as _;
    let (stem, ext) = match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => (stem.to_string(), format!(".{ext}")),
        _ => (name.to_string(), String::new()),
    };
    for n in 1..1000 {
        let file = if n == 1 {
            format!("{stem}{ext}")
        } else {
            format!("{stem} {n}{ext}")
        };
        let path = dir.join(file);
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = match options.open(&path) {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.into()),
        };
        quarantine(&file);
        if let Err(e) = file.write_all(bytes) {
            let _ = std::fs::remove_file(&path);
            return Err(e.into());
        }
        return Ok(path);
    }
    anyhow::bail!("too many files with that name in {}", dir.display())
}

/// What an attachment is fetched for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fetch {
    /// Quick Look, from a private temporary folder (the Mac's).
    Preview,
    /// Saved where Settings › General says; on the Mac also shown in Finder.
    Save,
    /// Saved there (or found where it was saved), then shown in its folder, selected: the
    /// eye's place on Windows and Linux, which have no Quick Look.
    Show,
    /// A calendar invitation (`is_calendar`), from a private temporary folder, opened with
    /// the system's app for it (Calendar on the Mac), which offers to add it: on every
    /// system, in the place of Quick Look or Show in Folder. Quick Look's calendar preview
    /// failed through qlmanage ("XPC error communicating with calaccessd").
    /// Also a PDF or an image (`viewable`) whose card is clicked on Windows and Linux: the
    /// system's viewer for it is their Quick Look.
    Open,
}

/// The name a PDF or an image is opened with in the system's viewer, `None` for any other
/// file. The system picks the app by the extension, so that is what decides, never the type
/// the sender claims alone: `invoice.pdf.exe` sent as a PDF is named `invoice.pdf.exe.pdf`.
/// SVG is left out: it opens in a browser, which runs the scripts in it. Decided on the name
/// the file is saved under, so the card and the copy it opens always agree.
fn viewable(name: &str, mime: &str) -> Option<String> {
    const SHOWN: [&str; 11] = [
        "pdf", "png", "jpg", "jpeg", "gif", "webp", "bmp", "tif", "tiff", "heic", "heif",
    ];
    let name = mail::safe_file_name(name);
    if let Some((_, ext)) = name.rsplit_once('.')
        && SHOWN.contains(&ext.to_ascii_lowercase().as_str())
    {
        return Some(name);
    }
    // An invitation is one whatever type it is sent as.
    if is_calendar(&name, mime) {
        return None;
    }
    let ext = match mime.to_ascii_lowercase().as_str() {
        "application/pdf" => "pdf",
        "image/png" => "png",
        "image/jpeg" | "image/jpg" => "jpg",
        "image/gif" => "gif",
        "image/webp" => "webp",
        "image/bmp" => "bmp",
        "image/tiff" => "tiff",
        "image/heic" => "heic",
        "image/heif" => "heif",
        _ => return None,
    };
    Some(format!("{name}.{ext}"))
}

/// A PDF or an image whose bytes are something else (`is_what_it_says`): not opened.
#[derive(Debug)]
struct NotWhatItSays;

impl std::fmt::Display for NotWhatItSays {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the file is not what its name says")
    }
}

impl std::error::Error for NotWhatItSays {}

/// Whether a file's first bytes are what its extension says (`viewable`'s types). Some
/// Linux desktops pick the app from the contents, not the name, so a file sent as a PDF
/// that is something else would reach that something else's app: it is not opened.
fn is_what_it_says(name: &str, bytes: &[u8]) -> bool {
    let ext = name
        .rsplit_once('.')
        .map(|(_, ext)| ext.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "pdf" => bytes.starts_with(b"%PDF-"),
        "png" => bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
        "jpg" | "jpeg" => bytes.starts_with(&[0xFF, 0xD8, 0xFF]),
        "gif" => bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a"),
        "webp" => bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP",
        "bmp" => bytes.starts_with(b"BM"),
        "tif" | "tiff" => bytes.starts_with(b"II*\0") || bytes.starts_with(b"MM\0*"),
        "heic" | "heif" => {
            bytes.len() >= 12
                && &bytes[4..8] == b"ftyp"
                && matches!(
                    &bytes[8..12],
                    b"heic" | b"heix" | b"hevc" | b"hevx" | b"heim" | b"heis" | b"mif1" | b"msf1"
                )
        }
        _ => false,
    }
}

/// Whether an attachment is a calendar invitation or event (`.ics`, `text/calendar`).
pub(super) fn is_calendar(name: &str, mime: &str) -> bool {
    file_look(name, mime).0 == "calendar"
}

/// Where a downloaded attachment is written.
enum Target {
    /// A new file in this folder, or in a private preview folder (`None`).
    New(Option<std::path::PathBuf>),
    /// The file the Save dialog named; the dialog has asked about replacing one.
    Chosen(std::path::PathBuf),
}

/// Writes `bytes` to `path`, which the user named in the Save dialog (replacing what is
/// there, as they agreed to).
pub(super) fn save_at(path: &std::path::Path, bytes: &[u8]) -> anyhow::Result<()> {
    use std::io::Write as _;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(path)?;
    quarantine(&file);
    file.write_all(bytes)?;
    Ok(())
}

/// Marks a file as downloaded, as browsers and Mail do, so Gatekeeper checks it when it is
/// opened (and Archive Utility passes that on to what it unpacks). Without it, an app
/// mailed in a zip would run unchecked. The value is flags (0x81: downloaded), the time
/// in hex, and the agent; the event id that may follow is optional.
#[cfg(target_os = "macos")]
fn quarantine(file: &std::fs::File) {
    use std::ffi::{c_char, c_int, c_void};
    use std::os::fd::AsRawFd as _;
    unsafe extern "C" {
        fn fsetxattr(
            fd: c_int,
            name: *const c_char,
            value: *const c_void,
            size: usize,
            position: u32,
            options: c_int,
        ) -> c_int;
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let value = format!("0081;{now:08x};Nimbra;");
    // SAFETY: `file` keeps the descriptor open for the call, the name is NUL-terminated and
    // `value` lives through the call with exactly `value.len()` bytes.
    let failed = unsafe {
        fsetxattr(
            file.as_raw_fd(),
            c"com.apple.quarantine".as_ptr(),
            value.as_ptr().cast(),
            value.len(),
            0,
            0,
        )
    } != 0;
    if failed {
        eprintln!("nimbra: a saved file could not be marked as downloaded");
    }
}

#[cfg(not(target_os = "macos"))]
fn quarantine(_: &std::fs::File) {}

#[cfg(not(test))]
fn previews_root() -> std::path::PathBuf {
    std::env::temp_dir().join("nimbra-previews")
}

/// The tests' own, so they never touch (or race) the app's copies.
#[cfg(test)]
fn previews_root() -> std::path::PathBuf {
    crate::folders::sandbox().join("previews")
}

/// The folder of an account's Quick Look copies.
fn account_previews(root: &std::path::Path, account: &str) -> Option<std::path::PathBuf> {
    mail::is_account_id(account).then(|| root.join(format!("account-{account}")))
}

/// An attachment's look by what it is: the icon on its tile and the tile's two colours
/// (`0xRRGGBB`, top left to bottom right), from its name's extension or else its type.
/// Red for PDFs, green for spreadsheets, blue for documents, and so on, as people expect
/// them; anything else keeps the app's violet.
pub(super) fn file_look(name: &str, mime: &str) -> (&'static str, (u32, u32)) {
    const PDF: (&str, (u32, u32)) = ("file-text", (0xff7a7a, 0xd9363e));
    const IMAGE: (&str, (u32, u32)) = ("image", (0x7cc8ff, 0x2b7fe0));
    const VIDEO: (&str, (u32, u32)) = ("film", (0xff8fc6, 0xd9468c));
    const AUDIO: (&str, (u32, u32)) = ("music", (0xffc46b, 0xe5862e));
    const DOCUMENT: (&str, (u32, u32)) = ("file-text", (0x8fb2ff, 0x3f66e0));
    const SHEET: (&str, (u32, u32)) = ("sheet", (0x6fdca8, 0x17955f));
    const SLIDES: (&str, (u32, u32)) = ("presentation", (0xffa46b, 0xe0602e));
    const ARCHIVE: (&str, (u32, u32)) = ("archive", (0xa3a2ad, 0x55545f));
    const CALENDAR: (&str, (u32, u32)) = ("calendar", (0x9b8cff, 0x5b47e0));
    const CODE: (&str, (u32, u32)) = ("file-code", (0x6ee7c8, 0x169a86));
    const OTHER: (&str, (u32, u32)) = ("file", (0x8b7cff, 0x5b47e0));
    let ext = name
        .rsplit_once('.')
        .map(|(_, ext)| ext.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "pdf" => return PDF,
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "heic" | "heif" | "bmp" | "tif" | "tiff"
        | "svg" => return IMAGE,
        "mov" | "mp4" | "m4v" | "webm" | "avi" | "mkv" => return VIDEO,
        "mp3" | "m4a" | "wav" | "aac" | "flac" | "ogg" | "aiff" => return AUDIO,
        "doc" | "docx" | "pages" | "rtf" | "odt" | "txt" | "md" => return DOCUMENT,
        "xls" | "xlsx" | "numbers" | "csv" | "ods" | "tsv" => return SHEET,
        "ppt" | "pptx" | "key" | "odp" => return SLIDES,
        "zip" | "rar" | "7z" | "tar" | "gz" | "tgz" | "bz2" | "xz" | "dmg" => return ARCHIVE,
        "ics" => return CALENDAR,
        "json" | "xml" | "html" | "htm" | "css" | "js" | "ts" | "rs" | "py" | "sh" | "swift"
        | "yml" | "yaml" | "toml" => return CODE,
        _ => {}
    }
    let mime = mime.to_ascii_lowercase();
    match mime.split('/').next().unwrap_or("") {
        _ if mime == "application/pdf" => PDF,
        "image" => IMAGE,
        "video" => VIDEO,
        "audio" => AUDIO,
        _ if mime == "text/calendar" => CALENDAR,
        "text" => DOCUMENT,
        _ if mime.contains("zip") || mime.contains("compressed") => ARCHIVE,
        _ => OTHER,
    }
}

/// The most of a message's text the reader lays out before "Show the whole message".
pub(super) const SHOWN_CHARS: usize = 200_000;

/// The start of a message too long to show at once: its first `SHOWN_CHARS` of text, cut
/// at the end of a line (inside a paragraph when one alone is that long, as a log sent as
/// text is). `None` when it is shown whole.
fn shown_start(blocks: &[Block]) -> Option<Vec<Block>> {
    let mut room = SHOWN_CHARS;
    for (i, block) in blocks.iter().enumerate() {
        if block.text.len() <= room {
            room -= block.text.len();
            continue;
        }
        let mut start = blocks[..i].to_vec();
        // The last whole line that fits, or the room itself when its first line is longer.
        let cut = block.text.floor_char_boundary(room);
        let cut = block.text[..cut]
            .rfind('\n')
            .filter(|&n| n > 0)
            .unwrap_or(cut);
        if cut > 0 {
            start.push(Block {
                text: block.text[..cut].to_string(),
                spans: block
                    .spans
                    .iter()
                    .filter(|span| span.range.end <= cut)
                    .cloned()
                    .collect(),
                ..block.clone()
            });
        }
        return Some(start);
    }
    None
}

/// Under the start of a long message: that the rest is left out, with a button to show it.
fn clipped_note(
    t: &Theme,
    id: impl Into<gpui::ElementId>,
    show: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    card(t)
        .flex()
        .items_center()
        .gap(dp(10.))
        .pl(dp(12.))
        .pr(dp(6.))
        .py(dp(6.))
        .text_size(dp(13.))
        .line_height(dp(18.))
        .child(icon("file-text", 16., t.text3))
        .child(
            div()
                .flex_1()
                .min_w(dp(0.))
                .text_color(t.text3)
                .child(t!("reading-long-message")),
        )
        .child(
            button(
                t,
                ButtonKind::Secondary,
                &t!("reading-show-whole-message"),
                None,
            )
            .id(id)
            .flex_none()
            .press_soft()
            .on_click(show),
        )
}

/// Where a link goes, at the bottom left of the reader while the pointer is on it, as a
/// browser shows it: the text of a link can say anything, its address cannot. The host
/// stands out from the rest. `bottom` is how far up it sits: over a reply docked under
/// the conversation, never on it.
pub(super) fn link_peek(t: &Theme, link: &str, bottom: f32) -> Div {
    let (before, host, after) = link_parts(link);
    div()
        .absolute()
        .left(dp(8.))
        .bottom(dp(bottom))
        .max_w(gpui::relative(0.8))
        .flex()
        .overflow_hidden()
        .px(dp(10.))
        .py(dp(3.))
        .rounded_full()
        .bg(t.raised)
        .border_1()
        .border_color(t.border_strong)
        .text_size(dp(12.))
        .whitespace_nowrap()
        .text_color(t.text3)
        .child(div().flex_none().child(before))
        .child(div().flex_none().text_color(t.text).child(host))
        .child(div().min_w(dp(0.)).truncate().child(after))
}

/// `link_peek` for the link under the pointer in an email in its own formatting, noting
/// where it is drawn, for the hole the email leaves there.
pub(super) fn emails_link_peek(
    t: &Theme,
    views: &crate::mail_views::MailViews,
    bottom: f32,
) -> Option<Div> {
    let drawn = views.peek.drawn.clone();
    Some(
        link_peek(t, views.link()?, bottom).child(
            gpui::canvas(
                // Moved: the hole follows at the next frame.
                move |bounds, window, _| {
                    if drawn.replace(Some(bounds)) != Some(bounds) {
                        window.request_animation_frame();
                    }
                },
                |_, _, _, _| {},
            )
            // Over the whole pill: with no inset it would start inside its border and
            // padding, and the hole would sit right of and below the pill.
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        ),
    )
}

/// A link as what comes before its host (scheme, and any name and password), the host
/// with its port, and the rest. One that names no host is all in the rest.
fn link_parts(link: &str) -> (String, String, String) {
    use url::Position::{AfterPort, BeforeHost};
    match url::Url::parse(link) {
        Ok(url) if url.has_host() => {
            let rest = &url[AfterPort..];
            let rest = if rest == "/" { "" } else { rest };
            (
                url[..BeforeHost].to_string(),
                url[BeforeHost..AfterPort].to_string(),
                rest.to_string(),
            )
        }
        // An email address: who it goes to stands out.
        Ok(url) if url.scheme() == "mailto" => (
            "mailto:".into(),
            url.path().to_string(),
            url.query().map(|q| format!("?{q}")).unwrap_or_default(),
        ),
        _ => (String::new(), String::new(), link.to_string()),
    }
}

/// Whether a message's remote images load without asking because its sender is one whose
/// images always load (Settings › Reading, `Settings::images_from`): only mail that arrived
/// and did not fail DMARC for its sender, a domain only for mail that passed
/// (`remote_images::trusted`), so a From forged where it can be told never loads a tracking
/// pixel in the name of someone trusted. The account's own copy (Sent, and
/// anything in Drafts, `own`) is not mail received: its images follow Load remote images
/// alone.
pub(super) fn sender_trusted(images_from: &[String], header: &Header, own: bool) -> bool {
    !(own || header.own_copy)
        && nimbra_core::remote_images::trusted(
            images_from,
            &header.from.address,
            header.authenticity,
        )
}

/// What the strip over a message with its images held back offers besides loading them
/// once (`always_offer`).
pub(super) enum Offer {
    /// Always loading those of its sender's address, and of its sender's domain, as the list
    /// keeps them (`remote_images::entry`). The domain only for mail that passed DMARC (the
    /// list lets a domain in for no other) and when the list takes it: never a personal
    /// mail provider's (gmail.com), which would let in everyone who writes from it.
    /// `verified` is false for mail nothing could be told of (`Authenticity::Unknown`): the
    /// strip says so.
    Always {
        address: String,
        domain: Option<String>,
        verified: bool,
    },
    /// Nothing, as the message failed DMARC for its sender: the list never lets it in, and
    /// the strip says why.
    Failed,
}

/// What the strip offers for `header`'s sender (`Offer`): nothing for the account's own
/// copy (Sent, and anything in Drafts, `own`), which is not mail received.
pub(super) fn always_offer(header: &Header, own: bool) -> Option<Offer> {
    if own || header.own_copy {
        return None;
    }
    let address = &header.from.address;
    let verified = match header.authenticity {
        mail::Authenticity::Fail => return Some(Offer::Failed),
        mail::Authenticity::Pass => true,
        mail::Authenticity::Unknown => false,
    };
    Some(Offer::Always {
        address: nimbra_core::remote_images::entry(address, false)?,
        domain: verified
            .then(|| nimbra_core::remote_images::entry(address, true))
            .flatten(),
        verified,
    })
}

/// What choosing "Always from …" does, told whether it was the domain.
pub(super) type ChooseAlways = std::rc::Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// The strip's offer to always load a sender's images (`Offer::Always`): the address and
/// the domain (when it can be kept), whether the message was verified, and what choosing
/// one does.
pub(super) struct Always {
    pub address: String,
    pub domain: Option<String>,
    pub verified: bool,
    pub choose: ChooseAlways,
}

/// What the strip over held images shows besides Load images: the offer to always load the
/// sender's, or why there is none (the message failed DMARC).
pub(super) enum Trust {
    Always(Always),
    Failed,
}

impl Trust {
    /// The strip's part for `offer`, its buttons doing `choose`.
    pub(super) fn of(offer: Offer, choose: ChooseAlways) -> Self {
        match offer {
            Offer::Always {
                address,
                domain,
                verified,
            } => Trust::Always(Always {
                address,
                domain,
                verified,
                choose,
            }),
            Offer::Failed => Trust::Failed,
        }
    }
}

/// The widest an "Always from" button is, its address cut to fit.
const ALWAYS_WIDEST: f32 = 280.;

/// The strip over an email whose remote images are held back (always in the reader view; in
/// the original view with Settings › Reading › Load remote images off), with the button that
/// loads them for that email, and with `trust`, under a hairline, the buttons that load its
/// sender's (or its domain's) from now on, or why there are none.
pub(super) fn images_hidden(
    t: &Theme,
    id: impl Into<gpui::ElementId>,
    load: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    trust: Option<Trust>,
    cx: &App,
) -> Div {
    image_strip(
        t,
        id,
        &t!("reading-images-hidden"),
        &t!("reading-load-images"),
        load,
        trust,
        cx,
    )
}

/// The strip over an email in the reader whose images are left out, for plain reading
/// (`Settings::reader_images` off, or its Hide images), with the button that shows its
/// conversation's.
fn images_off(
    t: &Theme,
    id: impl Into<gpui::ElementId>,
    show: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Div {
    image_strip(
        t,
        id,
        &t!("reading-images-off"),
        &t!("reading-show-images"),
        show,
        None,
        cx,
    )
}

/// The strip over an email in the reader whose images are shown, with the button that
/// hides its conversation's.
fn images_on(
    t: &Theme,
    id: impl Into<gpui::ElementId>,
    hide: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Div {
    image_strip(
        t,
        id,
        &t!("reading-images-shown"),
        &t!("reading-hide-images"),
        hide,
        None,
        cx,
    )
}

/// A strip over an email's images: `says`, and the button `label` that does `press`.
fn image_strip(
    t: &Theme,
    id: impl Into<gpui::ElementId>,
    says: &str,
    label: &str,
    press: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    trust: Option<Trust>,
    cx: &App,
) -> Div {
    let id: gpui::ElementId = id.into();
    let key = format!("{id:?}");
    // Cut to fit with "…" by the room it had when last drawn: GPUI's own truncation
    // measures the text before the row has its width, and crops it instead (as the
    // sidebar's account rows find, `fit`).
    let room = STRIP_ROOM.with(|rooms| rooms.borrow().get(&key).copied());
    let shown = room.map_or_else(|| says.to_string(), |room| fit(says, room, cx));
    let strip = div()
        .min_w(dp(0.))
        .flex()
        .items_center()
        .gap(dp(10.))
        .pl(dp(12.))
        .pr(dp(6.))
        .py(dp(6.))
        .text_size(dp(13.))
        .line_height(dp(18.))
        .child(icon("image", 16., t.text3))
        .child(
            div()
                .relative()
                .flex_1()
                .min_w(dp(0.))
                .whitespace_nowrap()
                .overflow_hidden()
                .text_color(t.text3)
                .child(shown)
                // Notes the room the text has, and draws again when it changed.
                .child(
                    gpui::canvas(
                        move |bounds, window, _| {
                            let width = from_screen(bounds.size.width);
                            let changed = STRIP_ROOM.with(|rooms| {
                                rooms
                                    .borrow_mut()
                                    .insert(key.clone(), width)
                                    .is_none_or(|was| (was - width).abs() > 0.5)
                            });
                            if changed {
                                window.refresh();
                            }
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .inset_0(),
                ),
        )
        .child(
            button(t, ButtonKind::Secondary, label, None)
                .id(id.clone())
                .flex_none()
                .press_soft()
                .on_click(press),
        );
    let framed = card(t).min_w(dp(0.)).flex().flex_col();
    // A quiet line under a hairline, from the strip's left edge.
    let note = |says: String| {
        div()
            .px(dp(12.))
            .py(dp(8.))
            .border_t_1()
            .border_color(t.border)
            .text_size(dp(12.5))
            .line_height(dp(18.))
            .text_color(t.text3)
            .child(says)
    };
    let always = match trust {
        None => return framed.child(strip),
        Some(Trust::Failed) => {
            return framed
                .child(strip)
                .child(note(t!("reading-images-failed").to_string()));
        }
        Some(Trust::Always(always)) => always,
    };
    // On a line of their own under a hairline, from the strip's left edge: an address can
    // be long, and the line above has no room to spare.
    let choice = |whole: bool, entry: &str| {
        let says = t!("reading-images-always-from", sender = entry);
        let label = fit_by(&says, ALWAYS_WIDEST, |s| {
            text_width_in(s, 13., crate::theme::SANS, FontWeight::SEMIBOLD, cx)
        });
        let choose = always.choose.clone();
        button(t, ButtonKind::Secondary, &label, None)
            .id(gpui::ElementId::NamedChild(
                Arc::new(id.clone()),
                if whole {
                    "always-domain"
                } else {
                    "always-address"
                }
                .into(),
            ))
            .flex_none()
            .press_soft()
            .on_click(move |_, window, cx| choose(whole, window, cx))
    };
    framed
        .child(strip)
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(dp(6.))
                // As far in from the strip's edges as Load images is above.
                .p(dp(6.))
                .border_t_1()
                .border_color(t.border)
                .text_size(dp(13.))
                .line_height(dp(18.))
                .child(choice(false, &always.address))
                .children(always.domain.as_deref().map(|domain| choice(true, domain))),
        )
        // Mail nothing could be told of: trusted by its address all the same, as most mail
        // apps do, and said so.
        .when(!always.verified, |d| {
            d.child(note(t!("reading-images-unverified").to_string()))
        })
}

thread_local! {
    /// The room each strip's text had when last drawn, by the strip's button id.
    static STRIP_ROOM: std::cell::RefCell<HashMap<String, f32>> = Default::default();
}

/// An attachment card's widest.
const CARD_MAX: f32 = 360.;
/// The largest calendar invitation read for its card (`event_cards`): one is a few KB.
const MOST_INVITE: u64 = 1024 * 1024;
/// The room between an attachment's two buttons (Quick Look or Show in Folder, and Save).
const BUTTONS_GAP: f32 = 2.;

/// What an attachment card takes besides its name: the border, the padding (8 left, 6
/// right), the file's tile, Quick Look and Save (30 each), the gaps beside the name (10
/// each) and the one between the buttons.
const CARD_FIXED: f32 = 2. + 8. + 6. + 3. * 30. + 2. * 10. + BUTTONS_GAP;

/// An attachment's name cut with "…" to fit `room`, measured as it is drawn: 13 pt, in the
/// medium weight.
fn fit_name(name: &str, room: f32, cx: &App) -> String {
    fit_by(name, room, |s| {
        text_width_in(s, 13., crate::theme::SANS, FontWeight::MEDIUM, cx)
    })
}

/// The newest of a thread's messages that points at images on the web (its reader's blocks
/// say) and does not load them itself, as its sender is not `trusted` (`sender_trusted`):
/// the one the original view's strip speaks for. `None` when no image waits.
pub(super) fn first_held(m: &Mail, trusted: impl Fn(&Header) -> bool) -> Option<&Header> {
    std::iter::once((&m.header, &m.body[..]))
        .chain(m.earlier.iter().map(|e| (&e.header, &e.blocks[..])))
        .find(|(header, blocks)| !rich::image_sources(blocks).is_empty() && !trusted(header))
        .map(|(header, _)| header)
}

/// Whether any of a thread's messages has images (its reader's blocks say).
pub(super) fn has_images(m: &Mail) -> bool {
    std::iter::once(&m.body[..])
        .chain(m.earlier.iter().map(|e| &e.blocks[..]))
        .any(|blocks| !rich::image_sources(blocks).is_empty())
}

/// Opens a file in Quick Look, the system's preview panel: nothing else is opened. Only
/// the Mac shows the eye; elsewhere this does nothing.
fn quick_look(path: &std::path::Path) {
    #[cfg(target_os = "macos")]
    quick_look_macos::show(path);
    #[cfg(not(target_os = "macos"))]
    let _ = path;
}

#[cfg(target_os = "macos")]
mod quick_look_macos {
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
    use objc2_foundation::{NSObject, NSURL};
    use std::cell::RefCell;

    #[link(name = "QuickLookUI", kind = "framework")]
    unsafe extern "C" {}

    define_class!(
        /// The panel's data source: the one file it shows.
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[name = "NimbraQuickLookSource"]
        #[ivars = Retained<NSURL>]
        struct Source;

        impl Source {
            #[unsafe(method(numberOfPreviewItemsInPreviewPanel:))]
            fn count(&self, _panel: &AnyObject) -> isize {
                1
            }

            #[unsafe(method(previewPanel:previewItemAtIndex:))]
            fn item(&self, _panel: &AnyObject, _index: isize) -> *const NSURL {
                Retained::as_ptr(self.ivars())
            }
        }
    );

    thread_local! {
        // The panel's data source is nonretaining (assign): this keeps it alive.
        static SHOWN: RefCell<Option<Retained<Source>>> = const { RefCell::new(None) };
    }

    pub(super) fn show(path: &std::path::Path) {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        let Some(url) = NSURL::from_file_path(path) else {
            return;
        };
        let source = Source::alloc(mtm).set_ivars(url);
        // SAFETY: NSObject's init, on an instance of a subclass that adds only ivars.
        let source: Retained<Source> = unsafe { msg_send![super(source), init] };
        // SAFETY: main thread; QLPreviewPanel's documented class method and setters, with a
        // data source answering its two required methods, kept alive in SHOWN. The source
        // is set directly, not through the responder chain's panel controller: nothing
        // else in Nimbra drives the panel.
        unsafe {
            let panel: Option<Retained<AnyObject>> =
                msg_send![objc2::class!(QLPreviewPanel), sharedPreviewPanel];
            let Some(panel) = panel else {
                return;
            };
            let _: () = msg_send![&panel, setDataSource: &*source];
            let _: () = msg_send![&panel, reloadData];
            let _: () = msg_send![&panel, makeKeyAndOrderFront: std::ptr::null::<AnyObject>()];
        }
        SHOWN.with(|shown| shown.replace(Some(source)));
    }
}

/// A private temporary folder for one Quick Look preview of `account`'s mail.
pub(crate) fn preview_dir(account: &str) -> anyhow::Result<std::path::PathBuf> {
    previews_in(&previews_root(), account)
}

fn previews_in(root: &std::path::Path, account: &str) -> anyhow::Result<std::path::PathBuf> {
    let folder =
        account_previews(root, account).ok_or_else(|| anyhow::anyhow!("unexpected account id"))?;
    private(root)?;
    private_folder_in(&folder)
}

fn private_folder_in(root: &std::path::Path) -> anyhow::Result<std::path::PathBuf> {
    let mut id = [0u8; 8];
    getrandom::fill(&mut id).map_err(|e| anyhow::anyhow!("{e}"))?;
    let dir = root.join(id.iter().map(|b| format!("{b:02x}")).collect::<String>());
    private(root)?;
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(&dir)?;
    Ok(dir)
}

/// Makes `folder` (and what leads to it) if it is not there, and only the user's.
fn private(folder: &std::path::Path) -> anyhow::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};
        builder.mode(0o700);
        builder.create(folder)?;
        if std::fs::symlink_metadata(folder)?.file_type().is_symlink() {
            anyhow::bail!("the previews folder is a link");
        }
        // Made before this version kept it private.
        std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o700))?;
    }
    #[cfg(not(unix))]
    builder.create(folder)?;
    Ok(())
}

/// The Quick Look copies there are now (they are mail, decrypted), to remove off the main
/// thread with `remove_previews`: none made after this is among them. At launch.
pub(crate) fn previews_now() -> Vec<std::path::PathBuf> {
    previews_now_in(&previews_root())
}

fn previews_now_in(root: &std::path::Path) -> Vec<std::path::PathBuf> {
    let children = |folder: &std::path::Path| -> Vec<std::path::PathBuf> {
        std::fs::read_dir(folder)
            .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
            .unwrap_or_default()
    };
    children(root)
        .into_iter()
        .flat_map(|path| {
            let is_folder = std::fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_dir());
            let of_account = path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("account-"));
            // Earlier versions kept every preview right in the root.
            if is_folder && of_account {
                children(&path)
            } else {
                vec![path]
            }
        })
        .collect()
}

/// Blocking.
pub(crate) fn remove_previews(previews: Vec<std::path::PathBuf>) {
    for path in previews {
        let is_folder = std::fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_dir());
        let _ = if is_folder {
            std::fs::remove_dir_all(&path)
        } else {
            std::fs::remove_file(&path)
        };
    }
}

/// Removes an account's Quick Look copies, on signing out. Blocking.
pub(crate) fn forget_previews(account: &str) {
    forget_previews_in(&previews_root(), account);
}

fn forget_previews_in(root: &std::path::Path, account: &str) {
    if let Some(folder) = account_previews(root, account) {
        let _ = std::fs::remove_dir_all(folder);
    }
}

/// A button on an attachment: its icon, a turning arrow while it downloads, or a green
/// check mark once saved.
pub(super) fn attachment_button(t: &Theme, name: &str, busy: bool, done: bool) -> Div {
    let hover = t.hover;
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(dp(30.))
        .rounded(dp(8.))
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .child(if busy {
            crate::ui::spinning(icon("reload", 15., t.violet), Duration::from_millis(900))
                .into_any_element()
        } else {
            icon(name, 16., if done { t.mint } else { t.text2 }).into_any_element()
        })
}

/// Text made safe to put in HTML.
/// What the hidden print view tells the app.
pub(super) enum PrintEvent {
    /// A page has loaded.
    Loaded,
    /// The page's answer to `print::READY`.
    Ready(String),
}

/// "1.2 MB", "340 KB".
pub(crate) fn file_size(bytes: u64) -> String {
    match bytes {
        0 => String::new(),
        b if b < 1024 => t!("reading-size-bytes", size = b).to_string(),
        b if b < 1024 * 1024 => t!("reading-size-kb", size = b / 1024).to_string(),
        b => t!(
            "reading-size-mb",
            size = format!("{:.1}", b as f64 / (1024. * 1024.))
        )
        .to_string(),
    }
}

impl Nimbra {
    /// Switches the open thread between the native reader and its original HTML.
    pub(super) fn toggle_original(&mut self, cx: &mut Context<Self>) {
        let has_html = self
            .mails
            .get(self.selected)
            .is_some_and(|mail| mail.has_html());
        if !self.original && !has_html {
            self.notice = Some(t!("reading-no-html"));
        } else {
            self.original = !self.original;
        }
        cx.notify();
    }

    /// Whether the open thread's emails show in their own formatting right now. They are
    /// hidden whenever something is drawn over the reading pane, because a native web view
    /// always sits on top of everything GPUI paints.
    fn original_shown(&self) -> bool {
        // (A toolbar menu does not hide them: menus open in a window of their own.)
        let covered = self.palette
            || self.finder_open
            || self.picked.len() >= 2
            || self.new_label.is_some()
            || self.space_sheet_here()
            || self.space_menu.is_some()
            || self.home_menu.is_some()
            || self.news.is_some()
            || self.account_sheet_over_main()
            || self.confirm.is_some()
            || self.raw_source_over_main()
            || self.list_fills();
        !covered && self.visible().contains(&self.selected)
    }

    /// Whether the open thread is read in its original formatting (its messages with HTML
    /// as web views), shown or not. A draft too, so its signature shows as it will be sent:
    /// Edit draft and O open it in the editor.
    pub(super) fn original_on(&self) -> bool {
        self.original
            && matches!(self.status, Status::Demo | Status::Ready)
            && self.mails.get(self.selected).is_some_and(Mail::has_html)
    }

    /// The open thread's key among the web views: its account and id, not its row (new
    /// mail would load the emails again, undoing Block images).
    pub(super) fn original_thread(&self, mail: &Mail) -> String {
        let (thread, account) = self.thread_key(mail);
        format!("{account}:{thread}")
    }

    /// Whether light emails are given a dark page right now (Settings › Reading).
    pub(super) fn darkens_mail(&self) -> bool {
        self.dark && self.settings.dark_emails
    }

    /// Creates, loads, shows or hides the web view to match the current state.
    pub(super) fn sync_html_view(&mut self, window: &mut Window) {
        self.settle_folds();
        self.fold_lead.set(None);
        // A print job has a view of its own, so the email shown does not replace it, and it
        // is light whatever the theme.
        if let Some(doc) = self.print_pending.take() {
            if self.print_view.is_none() {
                let events = self.print_events.clone();
                self.print_view = HtmlView::with_loaded(window, move || {
                    let _ = events.unbounded_send(PrintEvent::Loaded);
                });
            }
            if let Some(view) = &self.print_view {
                view.set_dark(false, false);
                // Never shown, but it needs a page's size to lay the document out.
                view.set_bounds(0., 0., 800., 1000.);
                view.show_page(&doc);
            }
        }
        let Some(mail) = self
            .mails
            .get(self.selected)
            .filter(|_| self.original_on() && !self.reader_waits())
        else {
            self.mail_views.clear();
            return;
        };
        let thread = self.original_thread(mail);
        // A different thread starts with its own images setting.
        if self.html_shown.as_ref() != Some(&thread) {
            self.original_images = self.settings.load_images;
            self.html_shown = Some(thread.clone());
        }
        // Each message's images load as the thread's setting says, or by its sender's.
        let (images_from, drafts) = (&self.settings.images_from, self.in_drafts());
        let trusted = |header: &Header| sender_trusted(images_from, header, drafts);
        let latest_images = trusted(&mail.header);
        let mut wanted = crate::mail_views::wanted(
            mail,
            &thread,
            false,
            &self.history_shown,
            &self.light_shown,
            trusted,
        );
        // The conversations beside it in the list: their latest email loaded and laid out,
        // hidden, so that moving to one (J, K, a click) shows it at once.
        let visible = self.visible();
        if let Some(at) = visible.iter().position(|row| *row == self.selected) {
            let near = [at.checked_sub(1), at.checked_add(1)];
            for row in near.into_iter().flatten().filter_map(|at| visible.get(at)) {
                let Some(other) = self.mails.get(*row) else {
                    continue;
                };
                let Some(html) = other.html.as_deref() else {
                    continue;
                };
                let key = crate::mail_views::message_key(
                    &self.original_thread(other),
                    &other.header.message_id,
                    0,
                );
                wanted.push(crate::mail_views::Wanted {
                    light: self.light_shown.contains(&key),
                    key,
                    html,
                    open: false,
                    latest: true,
                    // By field (not `account_of`): the views are changed below.
                    account: Some(other.account.as_deref().unwrap_or(&self.account_id)),
                    history: false,
                    images: trusted(&other.header),
                });
            }
        }
        let look = crate::mail_views::Look {
            images: self.original_images,
            dark: self.dark,
            darkened: self.darkens_mail(),
        };
        // The window's first frame: last time's picture of the email, its view made at
        // the next one (making one takes a while).
        let zoom = crate::webview::zoom_for(self.settings.reader_text);
        // Last time's picture is of the open email as it was shown, its sender's images in.
        let first = crate::mail_views::Look {
            images: look.images || latest_images,
            ..look
        };
        let lit: &[String] = if self.mailbox.base() == View::Search {
            &self.search_words
        } else {
            &[]
        };
        self.mail_views.set_lit(lit);
        if self.mail_views.defer_first(first, zoom) {
            window.request_animation_frame();
            return;
        }
        // The emails are above all the app draws, so they are clipped short of the floating
        // sidebar, a frame ahead while it moves (see `pane_lead`).
        let ahead = if crate::webview::placed_a_frame_ahead()
            && (self.peek.moving() || self.sidebar_sliding())
        {
            self.frame_interval.get()
        } else {
            0.
        };
        // A message floating over them: they show around it, as in a message window.
        let floating = self
            .compose
            .as_ref()
            .filter(|_| self.compose_host.is_none() && !self.compose_docked())
            .and_then(|c| c.position.map(|(x, y)| (x, y, c.size.0, c.size.1)));
        let cover = match floating {
            Some(card) => Some(crate::mail_views::Cover::Hole(card)),
            None => self
                .sidebar_place(ahead)
                .filter(|place| place.inset > 0.)
                .map(|place| crate::mail_views::Cover::Left(place.x + self.side_w())),
        };
        let account = self.account_of(mail).to_string();
        let shown = self.original_shown();
        // The notices drawn in the window are cut out of the emails under them.
        let viewport = window.viewport_size();
        let viewport = (
            crate::ui::from_screen(viewport.width),
            crate::ui::from_screen(viewport.height),
        );
        let notches = self.notches(viewport);
        self.mail_views.set_notches(notches);
        if !self
            .mail_views
            .sync(wanted, look, &account, zoom, shown, cover, window)
        {
            // No web view on this platform: the native reader.
            self.original = false;
            self.mail_views.clear();
            self.notice = Some(t!("reading-original-unavailable"));
            return;
        }
        // An email shows once its text is laid out, without waiting for its images.
        self.mail_views.measure_waiting();
        // Pictures of the open emails, for while the conversation moves (`email_frame`).
        self.reader_scrolled.note(self.reader_scroll.offset());
        if self.reader_scrolled.scrolling() {
            // Once it holds still, a frame gives the emails their views back and takes
            // the pictures put off meanwhile. Only the reading pane's: the scroll moved
            // nothing else.
            self.reader_frame(window);
        }
        self.mail_views.take_snapshots(
            self.folds_moving() || self.reader_scrolled.scrolling(),
            window.scale_factor(),
        );
    }

    /// ⌘P, ⇧⌘P and the More menu: prints the open conversation, or the message being read,
    /// on Nimbra's page (`print.rs`). Each email prints as it is shown: its own HTML in the
    /// original view, the reader's text otherwise. A thread of one message prints it with
    /// its full headers either way.
    pub(super) fn print_selected(&mut self, scope: print::Scope, cx: &mut Context<Self>) {
        self.print_chosen(scope, None, cx)
    }

    /// `print_selected`, where a message alone is the one at `at` (its place in the reader:
    /// 0 the latest, k + 1 is `earlier[k]`) when given, else the latest.
    pub(super) fn print_chosen(
        &mut self,
        scope: print::Scope,
        at: Option<usize>,
        cx: &mut Context<Self>,
    ) {
        let Some(mail) = self
            .mails
            .get(self.selected)
            .filter(|_| self.visible().contains(&self.selected))
        else {
            return;
        };
        if !mail.loaded {
            self.notice = Some(t!("reading-still-loading"));
            cx.notify();
            return;
        }
        // Messages by their place in the reader: 0 is the latest, k + 1 is `earlier[k]`.
        let count = mail.earlier.len() + 1;
        let chosen: Vec<usize> = match scope {
            // Oldest first: `earlier` is newest first, and the latest ends it.
            print::Scope::Conversation if count > 1 => (1..count).rev().chain([0]).collect(),
            _ => vec![at.filter(|&k| k < count).unwrap_or(0)],
        };
        let scope = if chosen.len() > 1 {
            print::Scope::Conversation
        } else {
            print::Scope::Message
        };
        let original = self.original_on();
        let messages: Vec<print::Message> = chosen
            .iter()
            .map(|&index| self.print_message(mail, index, original))
            .collect();
        // Remote images as the reading view has them: the original view's setting (or
        // every one printed from a sender whose images always load: the page allows them
        // all or none), or in the reader only when every one printed has been loaded
        // already.
        let images = if original {
            let drafts = self.in_drafts();
            self.original_images
                || messages
                    .iter()
                    .all(|m| sender_trusted(&self.settings.images_from, m.header, drafts))
        } else {
            let mut remote = messages
                .iter()
                .filter_map(|m| match m.body {
                    print::Body::Blocks(blocks) => Some(blocks),
                    print::Body::Html(_) => None,
                })
                .flatten()
                .filter_map(|block| match &block.kind {
                    Kind::Image { src, .. } if src.starts_with("https:") => Some(src),
                    _ => None,
                })
                .peekable();
            self.reader_images_shown(&self.original_thread(mail))
                && remote.peek().is_some()
                && remote.all(|src| self.images.contains_key(src))
        };
        self.print_job += 1;
        let job = self.print_job;
        let subject = mail.shown_subject();
        let page = print::Page {
            job,
            subject: &subject,
            scope,
            place: (count - chosen[0], count),
            messages,
            printed: t!(
                "reading-printed-on",
                date = crate::when::local(chrono::Local::now(), crate::when::LONG)
            )
            .to_string(),
            images,
        };
        // On Linux a PDF of the page goes to the desktop's print dialog (`print_linux`), made
        // by WPE WebKit with no web view of the app's; without WPE nothing can make it.
        #[cfg(target_os = "linux")]
        {
            if crate::webview::wpe::chosen() {
                self.print_with_wpe(print::document(&page), subject.to_string(), cx);
            } else {
                self.notice = Some(t!("reading-print-failed"));
                cx.notify();
            }
        }
        // Elsewhere the page loads in a web view of its own, which prints it.
        #[cfg(not(target_os = "linux"))]
        {
            self.print_pending = Some(print::document(&page));
            self.print_waiting = Some(job);
            cx.notify();
            // The page says when it has loaded (`print_event`). One that never does (an
            // image that never arrives) is printed as it is after a while.
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(Duration::from_secs(8)).await;
                this.update(cx, |this, _| {
                    if this.print_waiting == Some(job) {
                        this.print_waiting = None;
                        if let Some(view) = &this.print_view {
                            view.print();
                        }
                    }
                })
                .ok();
            })
            .detach();
        }
    }

    /// Prints `page` (`print::document`) through WPE and the desktop's print dialog, over
    /// the window in front, and shows a notice when it could not.
    #[cfg(target_os = "linux")]
    fn print_with_wpe(&mut self, page: String, title: String, cx: &mut Context<Self>) {
        let (sent, outcome) = futures::channel::oneshot::channel();
        // After this event, when the window that asked is free to be read.
        cx.spawn(async move |this, cx| {
            let started = cx.update(|cx| {
                // A pop-up (the menu Print was picked in) is no toplevel: the main window.
                let parent = cx
                    .active_window()
                    .filter(|handle| !crate::popup::anchored_popup(*handle))
                    .or_else(|| crate::main_window(cx).map(Into::into))
                    .and_then(|handle| {
                        handle
                            .update(cx, |_, window, _| crate::print_linux::parent(window))
                            .ok()
                    })
                    .flatten();
                crate::print_linux::print_with_wpe(page, title, parent, move |outcome| {
                    let _ = sent.send(outcome);
                })
            });
            let notice = if started {
                outcome.await.ok().and_then(|outcome| outcome.notice())
            } else {
                Some(t!("reading-print-failed"))
            };
            if let Some(notice) = notice {
                this.update(cx, |this, cx| {
                    this.notice = Some(notice);
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    /// One message of `mail` for the printed page (`index` as in `print_selected`).
    fn print_message<'a>(
        &self,
        mail: &'a Mail,
        index: usize,
        original: bool,
    ) -> print::Message<'a> {
        let (header, blocks, html, sender, tone, initials, time) = match index {
            0 => (
                &mail.header,
                &mail.body[..],
                mail.html.as_deref(),
                self.latest_from(mail).to_string(),
                mail.tone,
                mail.initials.to_string(),
                mail.time.to_string(),
            ),
            k => {
                let e = &mail.earlier[k - 1];
                let (tone, initials, when) = mail.earlier_look(k - 1);
                (
                    &e.header,
                    &e.blocks[..],
                    e.html.as_deref(),
                    e.sender.clone(),
                    tone,
                    initials.to_string(),
                    when.to_string(),
                )
            }
        };
        let body = match html.filter(|_| original) {
            Some(html) => print::Body::Html(html),
            None => print::Body::Blocks(blocks),
        };
        let date = long_date(header.date_ms);
        print::Message {
            header,
            sender,
            initials,
            tone: tone.stops(),
            date: if date.is_empty() { time } else { date },
            body,
        }
    }

    /// What the print view says. Once the page of the job waiting has loaded and given its
    /// emails their shadow roots, the print panel opens.
    pub(super) fn print_event(&mut self, event: PrintEvent, cx: &mut Context<Self>) {
        let (Some(job), Some(view)) = (self.print_waiting, &self.print_view) else {
            return;
        };
        match event {
            PrintEvent::Loaded => {
                let events = self.print_events.clone();
                view.when_ready(move |answer| {
                    let _ = events.unbounded_send(PrintEvent::Ready(answer));
                });
            }
            PrintEvent::Ready(answer) => {
                // Another page (the empty one a new view starts with, or an earlier job).
                if print::ready(&answer).map(|(ready, _)| ready) != Some(job) {
                    return;
                }
                self.print_waiting = None;
                let attached = print::ready(&answer).is_some_and(|(_, attached)| attached);
                if !attached {
                    view.print();
                    return;
                }
                // Emails given their shadow roots just now still load their images.
                cx.spawn(async move |this, cx| {
                    cx.background_executor()
                        .timer(Duration::from_millis(600))
                        .await;
                    this.update(cx, |this, _| {
                        if let Some(view) = &this.print_view {
                            view.print();
                        }
                    })
                    .ok();
                })
                .detach();
            }
        }
    }

    /// Shows a file being attached to a message with Quick Look, from the account's private
    /// preview folder, as an attachment in received mail is.
    pub(super) fn preview_file(&mut self, name: String, bytes: Vec<u8>, cx: &mut Context<Self>) {
        let account = self
            .compose_from()
            .unwrap_or_else(|| self.account_id.clone());
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    save_new(
                        &preview_dir(&account)?,
                        &mail::safe_file_name(&name),
                        &bytes,
                    )
                })
                .await;
            this.update(cx, |this, cx| match result {
                Ok(path) => quick_look(&path),
                Err(error) => {
                    this.notice = Some(t!("reading-preview-failed", error = error.to_string()));
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Downloads an attachment and does `what` with it: Quick Look from a private temporary
    /// folder (the Mac's), or saves it where Settings › General says and shows it in its
    /// folder (`Fetch`). Only an invitation, a PDF or an image is opened with another app.
    pub(super) fn fetch_attachment(
        &mut self,
        att: mail::Attachment,
        account: Option<&str>,
        what: Fetch,
        cx: &mut Context<Self>,
    ) {
        if self.attachment_busy.contains_key(&att.attachment_id) {
            return;
        }
        let key = att.attachment_id.clone();
        // Shown again where it was saved this session, rather than saved twice.
        if what == Fetch::Show
            && let Some(path) = self.attachment_files.get(&key).filter(|p| p.is_file())
        {
            cx.reveal_path(path);
            return;
        }
        // The sample mail's invitation, with no account to fetch it from, is made here.
        if what == Fetch::Open && self.is_demo() && is_calendar(&att.name, &att.mime) {
            let path = private_folder_in(&previews_root()).and_then(|dir| {
                save_new(&dir, "invite.ics", crate::data::SAMPLE_INVITE.as_bytes())
            });
            match path {
                Ok(path) => cx.open_with_system(&path),
                Err(error) => {
                    self.notice = Some(t!("reading-preview-failed", error = error.to_string()));
                    cx.notify();
                }
            }
            return;
        }
        // Through the account of the conversation it is in.
        let Some(client) = self.client_for(account) else {
            self.notice = Some(t!("reading-attachments-need-account"));
            cx.notify();
            return;
        };
        let from = account.unwrap_or(&self.account_id).to_string();
        let mut name = mail::safe_file_name(&att.name);
        // The system picks the app by the extension: an invitation sent without one opens
        // as one all the same, and so does a PDF or an image, once its bytes say it is one.
        // Nothing else is opened with another app.
        let mut check = false;
        if what == Fetch::Open {
            if let Some(shown) = viewable(&att.name, &att.mime) {
                name = shown;
                check = true;
            } else if is_calendar(&att.name, &att.mime) {
                if !name.to_ascii_lowercase().ends_with(".ics") {
                    name.push_str(".ics");
                }
            } else {
                return;
            }
        }
        let place = match what {
            Fetch::Preview | Fetch::Open => None,
            Fetch::Save | Fetch::Show => match downloads_dir() {
                Ok(downloads) => Some(self.save_to.place(&downloads)),
                Err(error) => {
                    self.notice = Some(t!("reading-save-failed", error = error.to_string()));
                    cx.notify();
                    return;
                }
            },
        };
        cx.spawn(async move |this, cx| {
            // The Save dialog first, before anything is downloaded.
            let target = match place {
                None => Target::New(None),
                Some(crate::saving::Place::Folder { dir, missing }) => {
                    if let Some(missing) = missing {
                        this.update(cx, |this, cx| {
                            this.notice = Some(t!("reading-saved-to-downloads", folder = &missing));
                            cx.notify();
                        })
                        .ok();
                    }
                    Target::New(Some(dir))
                }
                Some(crate::saving::Place::Ask(dir)) => {
                    let Ok(asked) =
                        this.update(cx, |_, cx| cx.prompt_for_new_path(&dir, Some(&name)))
                    else {
                        return;
                    };
                    match asked.await {
                        Ok(Ok(Some(path))) => Target::Chosen(path),
                        Ok(Ok(None)) | Err(_) => return,
                        Ok(Err(error)) => {
                            this.update(cx, |this, cx| {
                                this.notice =
                                    Some(t!("reading-ask-save-failed", error = error.to_string()));
                                cx.notify();
                            })
                            .ok();
                            return;
                        }
                    }
                }
            };
            let busy = key.clone();
            if this
                .update(cx, |this, cx| {
                    this.attachment_busy.insert(busy, what);
                    cx.notify();
                })
                .is_err()
            {
                return;
            }
            let result = within(cx.background_executor(), move || {
                let bytes = client.download(&att.message_id, &att.attachment_id)?;
                if check && !is_what_it_says(&name, &bytes) {
                    return Err(anyhow::Error::new(NotWhatItSays));
                }
                match target {
                    Target::New(Some(dir)) => save_new(&dir, &name, &bytes),
                    Target::New(None) => save_new(&preview_dir(&from)?, &name, &bytes),
                    Target::Chosen(path) => save_at(&path, &bytes).map(|()| path),
                }
            })
            .await;
            this.update(cx, |this, cx| {
                this.attachment_busy.remove(&key);
                match result {
                    Ok(path) if what == Fetch::Preview => quick_look(&path),
                    Ok(path) if what == Fetch::Open => cx.open_with_system(&path),
                    Ok(path) => {
                        // The Mac shows a saved file in Finder, as Mail does; elsewhere the
                        // folder button shows it, and Save only says it is done. (GPUI's
                        // test platform has no Finder to show it in.)
                        if what == Fetch::Show || cfg!(all(target_os = "macos", not(test))) {
                            cx.reveal_path(&path);
                        }
                        this.attachment_files.insert(key.clone(), path);
                        if what == Fetch::Save {
                            // A check mark on the attachment for a moment.
                            this.attachment_saved
                                .insert(key.clone(), std::time::Instant::now());
                            cx.spawn(async move |this, cx| {
                                cx.background_executor().timer(Duration::from_secs(3)).await;
                                this.update(cx, |this, cx| {
                                    this.attachment_saved.remove(&key);
                                    cx.notify();
                                })
                                .ok();
                            })
                            .detach();
                        }
                    }
                    Err(error) if error.is::<NotWhatItSays>() => {
                        this.notice = Some(t!("reading-open-not-what-it-says"))
                    }
                    Err(error) => {
                        this.notice = Some(t!("reading-download-failed", error = error.to_string()))
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Leaves a mailing list: an https link opens in the browser (where the list asks for
    /// confirmation); a mailto address opens a prepared message, from the account the mail
    /// came to, in the window the button was in (`host`; `None` is the main window).
    fn unsubscribe(
        &mut self,
        link: &str,
        account: Option<String>,
        host: Option<gpui::AnyWindowHandle>,
        cx: &mut Context<Self>,
    ) {
        // In the composer of the window it is written in (`desk.rs`).
        self.on_desk(host, cx, |this, cx| {
            this.unsubscribe_here(link, account, host, cx)
        });
    }

    fn unsubscribe_here(
        &mut self,
        link: &str,
        account: Option<String>,
        host: Option<gpui::AnyWindowHandle>,
        cx: &mut Context<Self>,
    ) {
        if link.to_ascii_lowercase().starts_with("https://") {
            cx.open_url(link);
            return;
        }
        let Some(mail) = mail::unsubscribe_mail(link) else {
            self.notice = Some(t!("reading-unsubscribe-invalid"));
            cx.notify();
            return;
        };
        // Never into a message that is being written: it would gain the list as a recipient.
        if self.compose.is_some() || self.palette {
            self.notice = Some(t!("reading-unsubscribe-busy"));
            cx.notify();
            return;
        }
        self.open_compose_from(ComposeKind::New, None, cx);
        let Some(composer) = &mut self.compose else {
            return;
        };
        composer.account = account;
        composer
            .to
            .update(cx, |input, cx| input.set(mail.to, usize::MAX, cx));
        composer.chipify(Field::To, true, cx);
        composer
            .subject
            .update(cx, |input, cx| input.set(mail.subject, usize::MAX, cx));
        // A program reads it: exactly what the list asked for, and no signature.
        composer.signature = None;
        if composer.rich {
            composer.load = Some(if mail.body.is_empty() {
                "<div><br></div>".to_string()
            } else {
                crate::editor::text_to_html(&mail.body)
            });
        }
        // In the plain field too, as a draft's is: the editor may turn out not to start.
        if let Some(line) = composer.lines.first() {
            line.update(cx, |input, cx| {
                input.set(mail.body.replace('\n', " "), usize::MAX, cx)
            });
        }
        if host.is_some() {
            self.compose_host = host;
            self.compose_detached = false;
        }
    }

    /// The strip's offer to always load `header`'s sender's images (`always_offer`), its
    /// buttons working on this window's settings.
    pub(super) fn always_from(
        &self,
        header: &Header,
        own: bool,
        cx: &mut Context<Self>,
    ) -> Option<Trust> {
        let offer = always_offer(header, own)?;
        let sender = header.from.address.clone();
        let owner = cx.entity().downgrade();
        Some(Trust::of(
            offer,
            std::rc::Rc::new(move |whole, _, cx| {
                owner
                    .update(cx, |this, cx| this.always_load_images(&sender, whole, cx))
                    .ok();
            }),
        ))
    }

    /// "Always from …" by a message's held images: its sender's address (or with
    /// `whole_domain` its domain) joins the senders whose images always load, saved. Its
    /// images load at once, and from then on those of its mail that doesn't fail DMARC (a
    /// domain's only of mail that passes).
    pub(super) fn always_load_images(
        &mut self,
        address: &str,
        whole_domain: bool,
        cx: &mut Context<Self>,
    ) {
        if self
            .settings
            .always_load_images(address, whole_domain)
            .is_none()
        {
            eprintln!("nimbra: the senders whose images always load are full");
            return;
        }
        self.save_settings(cx);
        cx.notify();
    }

    /// Images in the reader off, or on again (`Settings::reader_images`), kept. Turning
    /// them off forgets a conversation shown with them, so it is left plain too.
    pub(super) fn toggle_reader_images(&mut self, cx: &mut Context<Self>) {
        self.settings.reader_images = !self.settings.reader_images;
        self.reader_images_in = None;
        self.save_settings(cx);
        cx.notify();
    }

    /// Shows `thread`'s images in the reader if they are hidden, or hides them: for that
    /// conversation only. Back to Settings' way, nothing is kept.
    pub(super) fn flip_reader_images(&mut self, thread: String, cx: &mut Context<Self>) {
        let show = !self.reader_images_shown(&thread);
        self.reader_images_in = (show != self.settings.reader_images).then_some((thread, show));
        cx.notify();
    }

    /// ⋯ Hide images or Show images: the open conversation's, in the reader.
    pub(super) fn flip_open_images(&mut self, cx: &mut Context<Self>) {
        if let Some(mail) = self.mails.get(self.selected) {
            let thread = self.original_thread(mail);
            self.flip_reader_images(thread, cx);
        }
    }

    /// Whether the reader shows `thread`'s images: as its strip or ⋯ menu last chose, else
    /// as Settings says.
    pub(super) fn reader_images_shown(&self, thread: &str) -> bool {
        match &self.reader_images_in {
            Some((chosen, shown)) if chosen == thread => *shown,
            _ => self.settings.reader_images,
        }
    }

    /// Fetches the remote images of a message after the user asked for them.
    fn load_images(&mut self, sources: Vec<String>, cx: &mut Context<Self>) {
        // At most 16 more each time: a message drawn again asks for the next ones. One
        // that failed waits for a conversation to be opened (`images_on_open`): asked
        // again at each drawing, an image that cannot load would be fetched without end.
        let new: Vec<String> = sources
            .into_iter()
            .filter(|url| self.image_waits(url))
            .take(16)
            .collect();
        for url in new {
            if !self.image_requests.insert(url.clone()) {
                continue;
            }
            cx.spawn(async move |this, cx| {
                let fetch_url = url.clone();
                let result = cx
                    .background_executor()
                    .spawn(async move { rich::fetch_image(&fetch_url) })
                    .await;
                this.update(cx, |this, cx| this.image_fetched(url, result, cx))
                    .ok();
            })
            .detach();
        }
        cx.notify();
    }

    /// A remote image fetched, or not: kept to draw, or left to be asked for again once a
    /// conversation is opened.
    pub(super) fn image_fetched(
        &mut self,
        url: String,
        result: anyhow::Result<(rich::ImageKind, Vec<u8>)>,
        cx: &mut Context<Self>,
    ) {
        let Ok((kind, bytes)) = result else {
            self.image_requests.remove(&url);
            self.image_failed.insert(url);
            return;
        };
        let format = match kind {
            rich::ImageKind::Png => gpui::ImageFormat::Png,
            rich::ImageKind::Jpeg => gpui::ImageFormat::Jpeg,
            rich::ImageKind::Gif => gpui::ImageFormat::Gif,
            rich::ImageKind::Webp => gpui::ImageFormat::Webp,
        };
        self.images
            .insert(url, Arc::new(gpui::Image::from_bytes(format, bytes)));
        cx.notify();
    }

    /// Whether the remote image `url` is still to be fetched: not asked for yet, and not
    /// failed since a conversation was last opened.
    pub(super) fn image_waits(&self, url: &str) -> bool {
        !self.image_requests.contains(url) && !self.image_failed.contains(url)
    }

    /// A conversation is opened: images that failed may load now, and past `KEPT_IMAGES`
    /// the images kept so far go (fetched again if shown again), with what GPUI decoded of
    /// them to draw them. Let go only here, never while a conversation is drawn, which
    /// would ask again for the ones it shows.
    pub(super) fn images_on_open(&mut self, cx: &mut App) {
        self.image_failed.clear();
        if self.images.len() > KEPT_IMAGES {
            for (_, image) in self.images.drain() {
                image.remove_asset(cx);
            }
            self.image_requests.clear();
        }
    }

    /// Where the first word a search found is, `y` down its element: once a search has
    /// opened its conversation (`found_scroll`), the reader brings it a third down the pane.
    fn found_mark(&self, y: f32) -> Div {
        let pending = self.found_scroll.clone();
        let handle = self.reader_scroll.clone();
        div()
            .absolute()
            .top(px(y))
            .left_0()
            .size_0()
            .child(gpui::canvas(
                move |bounds, window, _| {
                    let view = handle.bounds();
                    if !pending.get() || view.size.height <= px(0.) {
                        return;
                    }
                    let offset = handle.offset();
                    let want = view.origin.y + view.size.height / 3.;
                    let max = handle.max_offset().y;
                    let y = (offset.y - (bounds.origin.y - want)).clamp(-max, px(0.));
                    handle.set_offset(gpui::point(offset.x, y));
                    pending.set(false);
                    window.refresh();
                },
                |_, _, _, _| {},
            ))
    }

    /// The reader's scroll is one for every conversation: when another is shown, it goes
    /// back to the top. Most of the time the new one's first, short drawing (loading, its
    /// emails not yet measured) brought it there anyway, but one already loaded (the next
    /// after Done) was drawn at once at its full height, part-way down. Before the drawing,
    /// so a search still brings its found word into view after (`found_mark`).
    pub(super) fn reader_follow(&mut self) {
        let open = self.mails.get(self.selected).map(|m| self.thread_key(m));
        if open != self.reader_scrolled_for {
            self.reader_scroll.set_offset(gpui::point(px(0.), px(0.)));
            self.reader_scrolled_for = open;
        }
    }

    /// Space and Shift-Space: the conversation a page further or back. With Space opens the
    /// next unread on (`Settings::space_next_unread`), Space at the bottom opens the next
    /// unread conversation instead.
    pub(super) fn page_message(&mut self, down: bool, cx: &mut Context<Self>) {
        if self.palette || self.pane == Pane::Sidebar || self.visible().is_empty() {
            return;
        }
        let handle = &self.reader_scroll;
        let page = f32::from(handle.bounds().size.height) * 0.9;
        let max = f32::from(handle.max_offset().y);
        let offset = handle.offset();
        // Already at the bottom before this press (so the press that reaches it never
        // also jumps), with the setting on: on to the next unread conversation.
        if down && self.settings.space_next_unread && at_the_bottom(f32::from(offset.y), max) {
            self.open_next_unread(cx);
            return;
        }
        let y = (f32::from(offset.y) + if down { -page } else { page }).clamp(-max, 0.);
        handle.set_offset(gpui::point(offset.x, px(y)));
        self.notify_reader(cx);
    }

    /// One message drawn natively from its blocks. `base` keeps element ids unique when
    /// several messages are on screen.
    /// A message's text, selectable where it is drawn (`selectable`).
    /// `header` is its message's. Remote images load as in the message's own formatting:
    /// by themselves when Settings loads them (`load_images`) or the sender's always do
    /// (`sender_trusted`), otherwise with the button. With images left out of the reader
    /// (`Settings::reader_images` off), none is fetched or drawn, and a strip offers its
    /// conversation's (`thread`, as `original_thread` names it): asking for them is asking
    /// for them to load as well.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn message_body(
        &self,
        t: &Theme,
        blocks: &[Block],
        base: usize,
        selectable: &super::selection::Selectable,
        account: &str,
        header: &Header,
        thread: &str,
        cx: &mut Context<Self>,
    ) -> Div {
        let sources = rich::image_sources(blocks);
        let shown = self.reader_images_shown(thread);
        let asked = shown && !self.settings.reader_images;
        let mut pending = shown && sources.iter().any(|src| self.image_waits(src));
        let drafts = self.in_drafts();
        if pending
            && (self.settings.load_images
                || asked
                || sender_trusted(&self.settings.images_from, header, drafts))
        {
            // Fetched as the button would, once this frame is drawn (drawing cannot).
            let sources = sources.clone();
            cx.spawn(async move |this, cx| {
                this.update(cx, |this, cx| this.load_images(sources, cx))
                    .ok();
            })
            .detach();
            pending = false;
        }
        let always = pending
            .then(|| self.always_from(header, drafts, cx))
            .flatten();
        // A strip only where the images are not as usual: hidden (by Settings or ⋯ Hide
        // images), or shown against Settings, with the way back. Never with the privacy
        // strip, which comes first and is the only one.
        let switch =
            !sources.is_empty() && !pending && (!shown || shown != self.settings.reader_images);
        div()
            .flex()
            .flex_col()
            .gap(dp(12.))
            .text_size(dp(self.settings.reader_text.metrics().0))
            .line_height(dp(self.settings.reader_text.metrics().1))
            .text_color(t.text2)
            .when(switch, |d| {
                let thread = thread.to_string();
                // The other way for this conversation; back to Settings' way, nothing kept.
                let flip =
                    cx.listener(move |this, _, _, cx| this.flip_reader_images(thread.clone(), cx));
                d.child(if shown {
                    images_on(t, ("hide-images", base), flip, cx)
                } else {
                    images_off(t, ("show-images", base), flip, cx)
                })
            })
            .when(pending, |d| {
                d.child(images_hidden(
                    t,
                    ("load-images", base),
                    cx.listener(move |this, _, _, cx| this.load_images(sources.clone(), cx)),
                    always,
                    cx,
                ))
            })
            .children(
                blocks.iter().enumerate().map(|(i, block)| {
                    self.block(t, block, base + i, selectable, account, shown, cx)
                }),
            )
    }

    /// Where text laid out as `layout` is drawn, as block `id` of `selectable`: pressing
    /// on it starts a selection there, dragging carries it across blocks (`selection.rs`),
    /// Shift extends it.
    fn select_on_press(
        &self,
        id: usize,
        layout: gpui::TextLayout,
        selectable: &super::selection::Selectable,
        cx: &Context<Self>,
    ) -> Div {
        selectable.layouts.borrow_mut().push((id, layout.clone()));
        let place = selectable.place.clone();
        let (right, menu_place) = (layout.clone(), place.clone());
        div()
            .cursor(gpui::CursorStyle::IBeam)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                    let offset = layout
                        .index_for_position(event.position)
                        .unwrap_or_else(|nearest| nearest);
                    // A double-click picks the word there, a triple-click the whole block
                    // (all of the subject, or a paragraph), as macOS text does.
                    if event.click_count >= 2 {
                        let text = layout.text();
                        let range = if event.click_count == 2 {
                            super::selection::word_at(&text, offset)
                        } else {
                            0..text.len()
                        };
                        this.select_range(place.clone(), id, range, cx);
                        return;
                    }
                    let point = super::selection::Point { block: id, offset };
                    this.select_from(place.clone(), point, event.modifiers.shift, cx);
                }),
            )
            // Right-click: a menu with Copy, for what is picked (or the word there).
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                    let offset = right
                        .index_for_position(event.position)
                        .unwrap_or_else(|nearest| nearest);
                    let at = (from_screen(event.position.x), from_screen(event.position.y));
                    let text = right.text();
                    this.copy_menu_at(menu_place.clone(), id, &text, offset, at, window, cx);
                    cx.stop_propagation();
                }),
            )
    }

    /// Notes the link under the pointer in text block `id` of `place` (`None`: none there).
    fn peek_link(
        &mut self,
        place: &super::selection::Place,
        id: usize,
        link: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        let ours =
            |(at, block, _): &(super::selection::Place, usize, String)| at == place && *block == id;
        let next = match link {
            Some(link) => Some((place.clone(), id, link.to_string())),
            // Only its own block takes it away: the next block may have set its link first.
            None if self.link_peek.as_ref().is_some_and(ours) => None,
            None => return,
        };
        if self.link_peek != next {
            self.link_peek = next;
            cx.notify();
        }
    }

    /// The link under the pointer in `place`, while there is one.
    pub(super) fn peeked_link(&self, place: &super::selection::Place) -> Option<&str> {
        let (at, _, link) = self.link_peek.as_ref()?;
        (at == place).then_some(link.as_str())
    }

    /// One block of a message. `images`: whether its images may be drawn (`message_body`).
    #[allow(clippy::too_many_arguments)]
    fn block(
        &self,
        t: &Theme,
        block: &Block,
        id: usize,
        selectable: &super::selection::Selectable,
        account: &str,
        images: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let text = |color: Hsla| {
            let highlights: Vec<_> = block
                .spans
                .iter()
                .map(|span| {
                    let style = HighlightStyle {
                        font_weight: span.bold.then_some(FontWeight::SEMIBOLD),
                        font_style: span.italic.then_some(FontStyle::Italic),
                        color: span
                            .link
                            .is_some()
                            .then_some(t.violet)
                            .or(span.bold.then_some(color)),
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
            // What the search found, lit as in the list (`finder::found_ranges`).
            let found: &[String] = if self.mailbox.base() == View::Search {
                &self.search_words
            } else {
                &[]
            };
            let lit = super::finder::found_ranges(&block.text, found);
            let mark = (!lit.is_empty() && self.found_scroll.get()).then(|| self.found_mark(0.));
            let highlights = lit.into_iter().fold(highlights, |lit, range| {
                super::selection::with_selection(lit, Some(range), t.amber.opacity(0.4))
            });
            // The selection (see `selection.rs`), over the spans.
            let selected = self
                .selection_in(&selectable.place)
                .and_then(|s| s.in_block(id, block.text.len()));
            let highlights =
                super::selection::with_selection(highlights, selected, t.violet.opacity(0.3));
            let styled = StyledText::new(block.text.clone()).with_highlights(highlights);
            let layout = styled.layout().clone();
            let links: Vec<(std::ops::Range<usize>, String)> = block
                .spans
                .iter()
                .filter_map(|span| Some((span.range.clone(), span.link.clone()?)))
                .collect();
            let block = self
                .select_on_press(id, layout.clone(), selectable, cx)
                .relative()
                .children(mark);
            if links.is_empty() {
                return block.child(styled).into_any_element();
            }
            // Links open in the system browser; only http, https and mailto get this far.
            let (ranges, urls): (Vec<_>, Vec<_>) = links.iter().cloned().unzip();
            let account = account.to_string();
            let inner = gpui::InteractiveText::new(("link-text", id), styled).on_click(
                ranges,
                move |index, window, cx| {
                    let link = &urls[index];
                    let from = Some(account.clone());
                    let here = Some(window.window_handle());
                    if !crate::integration::mailto_from_mail(link, from, here) {
                        cx.open_url(link);
                    }
                },
            );
            // Where the link under the pointer goes, shown at the foot of the pane.
            let place = selectable.place.clone();
            block
                .id(("link-block", id))
                .on_mouse_move(cx.listener({
                    let place = place.clone();
                    move |this, event: &gpui::MouseMoveEvent, _, cx| {
                        let at = layout.index_for_position(event.position).ok();
                        let link =
                            at.and_then(|at| links.iter().find(|(range, _)| range.contains(&at)));
                        this.peek_link(&place, id, link.map(|(_, link)| link.as_str()), cx);
                    }
                }))
                .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                    if !*hovered {
                        this.peek_link(&place, id, None, cx);
                    }
                }))
                .child(inner)
                .into_any_element()
        };

        let element = match &block.kind {
            Kind::Paragraph => div().child(text(t.text)),
            Kind::Heading(level) => {
                let size = match level {
                    1 => 24.,
                    2 => 20.,
                    _ => 17.,
                };
                div()
                    .pt(dp(6.))
                    .text_size(dp(size))
                    .line_height(dp(size * 1.35))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.text)
                    .child(text(t.text))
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
                .child(div().flex_1().min_w(dp(0.)).child(text(t.text))),
            Kind::Code => div()
                .px(dp(14.))
                .py(dp(10.))
                .rounded(dp(10.))
                .bg(t.hover)
                .border_1()
                .border_color(t.border)
                .font_family(crate::theme::MONO)
                .text_size(dp(12.5))
                .line_height(dp(20.))
                .child(text(t.text)),
            Kind::Rule => div().h(dp(1.)).my(dp(6.)).bg(t.border),
            Kind::Image {
                src,
                alt,
                width,
                height,
            } => match self.images.get(src).filter(|_| images) {
                // At the size the mail gave it (a signature's icons are small), else its
                // own; never wider than the column.
                Some(image) => {
                    let mut picture = gpui::img(image.clone()).max_w(dp(560.)).rounded(dp(10.));
                    if let Some(width) = width {
                        picture = picture.w(dp(*width as f32));
                    }
                    if let Some(height) = height {
                        picture = picture.h(dp(*height as f32));
                    }
                    div().child(picture)
                }
                // Not loaded (held back, on its way or failed): nothing, unless it has
                // words of its own. The strip above says the images are held back.
                None if alt.trim().is_empty() => div(),
                // A long description wraps in the column, under itself, beside the icon
                // (set on its first line).
                None => div()
                    .flex()
                    .items_start()
                    .gap(dp(8.))
                    .text_size(dp(13.))
                    .line_height(dp(18.))
                    .text_color(t.text3)
                    .child(
                        div()
                            .flex_none()
                            .mt(dp(1.5))
                            .child(icon("image", 15., t.text3)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(dp(0.))
                            .child(t!("reading-image-alt", alt = alt)),
                    ),
            },
        };
        // Quoted text gets a bar on the left, one step per nesting level.
        if block.quote > 0 {
            div()
                .ml(dp(14. * (block.quote.min(4) - 1) as f32))
                .pl(dp(14.))
                .border_l_2()
                .border_color(t.border_strong)
                .text_color(t.text3)
                .child(element)
                .into_any_element()
        } else {
            element.into_any_element()
        }
    }

    fn brief(&self, t: &Theme, m: &Mail) -> impl IntoElement {
        let todo = |text: &str, due: &str| {
            div()
                .flex()
                .items_center()
                .gap(dp(10.))
                .child(
                    div()
                        .size(dp(16.))
                        .flex_none()
                        .rounded(dp(5.))
                        .border_1()
                        .border_color(t.border_strong),
                )
                .child(div().flex_1().child(text.to_string()))
                .child(mono(due.to_string(), t.amber))
        };
        brief_frame(
            t,
            div()
                .flex()
                .flex_col()
                .gap(dp(12.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(dp(8.))
                        .child(icon("sparkles", 16., t.mint))
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(t!("reading-brief")),
                        )
                        .child(
                            meta(
                                match m.thread.as_deref().map(str::parse::<u64>) {
                                    Some(Ok(n)) => t!("reading-brief-from", n = n),
                                    Some(Err(_)) => t!(
                                        "reading-brief-from",
                                        n = m.thread.as_deref().unwrap_or_default()
                                    ),
                                    None => t!("reading-brief-from", n = 1),
                                },
                                t.text3,
                            )
                            .flex_1(),
                        )
                        .child(kbd(t, "⌘"))
                        .child(kbd(t, "J")),
                )
                // At the reader's text size, as the email under it is.
                .child(
                    div()
                        .text_size(dp(self.settings.reader_text.metrics().0))
                        .line_height(dp(self.settings.reader_text.metrics().1))
                        .text_color(t.text2)
                        .child(m.brief.clone()),
                )
                .when(m.rich, |d| {
                    d.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(dp(8.))
                            .child(todo("Confirm pricing tiers on slide 14", "Fri"))
                            .child(todo("Sign off on the press embargo date", "Fri")),
                    )
                }),
        )
    }

    /// A message folded to one line, as in a thread: avatar, sender, the start of its text,
    /// a paperclip when files are attached to it (`files`) and its time. Mail text, sized as
    /// the list's rows are; `column` is the width it has.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn folded_line(
        &self,
        t: &Theme,
        column: f32,
        face: AnyElement,
        name: &str,
        snippet: &str,
        files: Attached,
        when: &str,
        turn: f32,
        chip: Option<Div>,
    ) -> Div {
        // As the list's rows: the mail text size is for the emails' own text.
        let row_text = super::list::RowText::of(crate::settings::TextSize::Default);
        let chip_shown = chip.is_some();
        div()
            .flex()
            .items_center()
            .gap(dp(12.))
            .py(dp(FOLD_LINE_PAD))
            .text_size(dp(row_text.size))
            .line_height(dp(row_text.line))
            .border_t_1()
            .border_color(t.border)
            // As large as an open message's, so the names line up.
            .child(face)
            .child(
                div()
                    .flex_none()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.text2)
                    .child(name.to_string()),
            )
            .children(chip.map(|chip| chip.ml(dp(-4.))))
            .child(
                div()
                    .flex_1()
                    .min_w(dp(0.))
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_color(t.text3)
                    // Cut by characters to what the column leaves beside the name, the
                    // paperclip and the time, so it ends with an ellipsis rather than
                    // mid-letter.
                    .child(short(snippet, {
                        let scale = row_text.size / 13.;
                        let taken = 8. * scale * name.chars().count() as f32
                            + 7.5 * when.chars().count() as f32
                            + if files.any() {
                                files.glyphs() * (MESSAGE_CLIP + ATTACHED_GAP) - ATTACHED_GAP + 12.
                            } else {
                                0.
                            }
                            + if chip_shown { 80. } else { 0. };
                        ((column - 160. - taken) / (7. * scale)).clamp(8., 110.) as usize
                    })),
            )
            .when(files.any(), |d| d.child(message_clip(t.faint, files)))
            .child(mono(when.to_string(), t.faint))
            .child(fold_arrow(turn, t.faint))
    }

    /// How far a message's arrow has turned: 0 folded, 1 open, and in between while it
    /// opens or folds, on the same curve (`fold_block`).
    pub(super) fn fold_turn(&self, key: &(ThreadKey, usize), open: bool) -> f32 {
        let folds = self.folds.borrow();
        match folds.get(key).filter(|f| !f.done) {
            Some(fold) => {
                let eased =
                    ease_in_out((fold.start.elapsed().as_secs_f32() / FOLD_TIME).clamp(0., 1.));
                if fold.closing { 1. - eased } else { eased }
            }
            None if open => 1.,
            None => 0.,
        }
    }

    /// Done, Delete and Snooze (as words unless `narrow`): the reading toolbar's first
    /// actions, for the open thread or the picked ones.
    pub(super) fn first_actions(
        &self,
        d: Div,
        t: &Theme,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        d.child(
            action_button(t, "done", &t!("reading-done"), !narrow)
                .id("mark-done")
                .press(t)
                .tooltip(tip(
                    t.dark,
                    t!("reading-mark-done"),
                    crate::shortcuts::label("mark-done"),
                ))
                .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                    this.set_hint(
                        *hovered,
                        "reading-mark-done",
                        crate::shortcuts::label("mark-done"),
                        cx,
                    )
                }))
                .on_click(cx.listener(|this, _, _, cx| this.mark_done(cx))),
        )
        .child({
            // In Drafts it deletes the draft itself (`sync`). Message keys: the hover hints
            // know a button by its key (`set_hint`).
            let trash = if self.mailbox.base() == View::Drafts {
                "reading-discard-draft"
            } else {
                "reading-move-to-trash"
            };
            action_button(t, "trash", &t!("reading-delete"), !narrow)
                .id("trash")
                .press(t)
                .tooltip(tip(
                    t.dark,
                    crate::i18n::lookup(trash, None),
                    crate::shortcuts::label("trash"),
                ))
                .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                    this.set_hint(*hovered, trash, crate::shortcuts::label("trash"), cx)
                }))
                .on_click(cx.listener(|this, _, _, cx| this.trash(cx)))
        })
        .child({
            // Where the Snooze menu drops from, also when opened with H.
            let anchor = self.snooze_anchor.clone();
            action_button(t, "clock", &t!("reading-snooze"), !narrow)
                .id("snooze")
                .relative()
                .press(t)
                .tooltip(tip(
                    t.dark,
                    t!("reading-snooze"),
                    crate::shortcuts::label("snooze"),
                ))
                .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                    this.set_hint(
                        *hovered,
                        "reading-snooze",
                        crate::shortcuts::label("snooze"),
                        cx,
                    )
                }))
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
                .on_click(cx.listener(|this, _, window, cx| {
                    this.open_snooze(this.snooze_anchor.get(), window, cx)
                }))
        })
    }

    /// Mark as read or unread, Star (lit when `starred`), Label, Move to and More: the
    /// reading toolbar's icons on its right, for the open thread or the picked ones. No
    /// Label where they are in folders.
    pub(super) fn last_actions(
        &self,
        d: Div,
        t: &Theme,
        starred: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        // Message keys: the hover hints know a button by its key (`set_hint`).
        // Mark as unread for what is read (an open conversation, nearly always), else Mark as
        // read; for several, as `toggle_unread` does to them.
        let unread = if self.picked.len() >= 2 {
            self.targets().iter().all(|i| self.mails[*i].unread)
        } else {
            self.mails.get(self.selected).is_some_and(|m| m.unread)
        };
        let (read_icon, read_key) = if unread {
            ("mail-open", "actions-menu-mark-read")
        } else {
            ("mail-dot", "actions-menu-mark-unread")
        };
        let star = if starred {
            "reading-remove-star"
        } else {
            "reading-star"
        };
        d.when(!self.in_scheduled(), |d| {
            d.child(
                icon_button(t, read_icon)
                    .id("toggle-read")
                    .press(t)
                    .tooltip(tip(
                        t.dark,
                        crate::i18n::lookup(read_key, None),
                        crate::shortcuts::label("mark-unread"),
                    ))
                    .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                        this.set_hint(
                            *hovered,
                            read_key,
                            crate::shortcuts::label("mark-unread"),
                            cx,
                        )
                    }))
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_unread(cx))),
            )
        })
        .child(
            icon_button(t, if starred { "star-fill" } else { "star" })
                .id("star")
                .press(t)
                .tooltip(tip(
                    t.dark,
                    crate::i18n::lookup(star, None),
                    crate::shortcuts::label("toggle-star"),
                ))
                .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                    this.set_hint(*hovered, star, crate::shortcuts::label("toggle-star"), cx)
                }))
                .when(starred, |d| d.bg(t.selected))
                .on_click(cx.listener(|this, _, _, cx| this.toggle_star(cx))),
        )
        .when(!self.targets_in_folders(), |d| {
            d.child(
                icon_button(t, "tag")
                    .id("label")
                    .relative()
                    .child(menus::anchor_for(&self.menu_anchors, Menu::Labels))
                    .press(t)
                    .tooltip(tip(
                        t.dark,
                        t!("reading-add-label"),
                        crate::shortcuts::label("label"),
                    ))
                    .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                        this.set_hint(
                            *hovered,
                            "reading-add-label",
                            crate::shortcuts::label("label"),
                            cx,
                        )
                    }))
                    .when(self.menu == Some(Menu::Labels), |d| d.bg(t.selected))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.toggle_menu(Menu::Labels, window, cx)
                    })),
            )
        })
        .child(
            icon_button(t, "folder-input")
                .id("move-to")
                .relative()
                .child(menus::anchor_for(&self.menu_anchors, Menu::MoveTo))
                .press(t)
                .tooltip(tip(t.dark, t!("reading-move-to"), ""))
                .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                    this.set_hint(*hovered, "reading-move-to", "", cx)
                }))
                .on_click(
                    cx.listener(|this, _, window, cx| this.toggle_menu(Menu::MoveTo, window, cx)),
                ),
        )
        .child(
            icon_button(t, "more")
                .id("more")
                .relative()
                .child(menus::anchor_for(&self.menu_anchors, Menu::More))
                .press(t)
                .tooltip(tip(t.dark, t!("reading-more-actions"), ""))
                .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                    this.set_hint(*hovered, "reading-more-actions", "", cx)
                }))
                .when(self.menu == Some(Menu::More), |d| d.bg(t.selected))
                .on_click(
                    cx.listener(|this, _, window, cx| this.toggle_menu(Menu::More, window, cx)),
                ),
        )
    }

    pub(super) fn reading(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let m = &self.mails[self.selected];
        // The subject is broken into lines by hand (see `balance_title`), for the width the
        // reader gives it.
        let pane_w = self.frame.map_or(0., |f| from_screen(f.size.width)) - self.pane_left();
        // Done, Delete and Snooze have their words (a narrow pane keeps every action but
        // drops them); replying is each message's own (its header's buttons, R, A and F). A narrow
        // pane also drops the previous and next arrows (the list, J and K do that too). Show
        // original is in More actions (and V).
        let narrow =
            pane_w < worded_toolbar(self.mailbox.base() == View::Drafts && !self.is_demo(), cx);
        let visible = self.visible();
        let pos = visible
            .iter()
            .position(|i| *i == self.selected)
            .unwrap_or(0)
            + 1;
        let is_draft = self.mailbox.base() == View::Drafts && !self.is_demo();
        let scheduled = self.in_scheduled() && self.open_waiting().is_some();
        let original = self.original_on();
        let thread = self.original_thread(m);
        // Full view keeps every column narrow; the reader keeps its lines a comfortable
        // length in any pane (an email in its own formatting takes the pane's width).
        let widest = if self.focus_restore.is_some() {
            Some(FULL_VIEW_WIDEST)
        } else {
            (!original).then_some(READER_WIDEST)
        };
        let column = widest.map_or(pane_w, |widest| pane_w.min(widest));
        // Until the message has been fetched we cannot know whether it has an original
        // (HTML) version, so show a loader, not the reader view that would flash by first.
        let loading = self.original && !m.loaded;

        // The text blocks drawn this time, for selecting (`selection.rs`).
        self.reader_layouts.borrow_mut().clear();
        let selectable = super::selection::Selectable {
            place: super::selection::Place::Main(self.thread_key(m)),
            layouts: self.reader_layouts.clone(),
        };
        let conversation = Conversation {
            mail: m,
            emails: original.then_some((&self.mail_views, thread.as_str())),
            selectable: &selectable,
            column,
            widest,
            lead: self.pane_lead(),
            fold_lead: &self.fold_lead,
            scrolling: self.reader_scrolled.moving(),
        };
        // Who is in the thread and its Brief, under the subject.
        let mut under = Vec::new();
        if !original {
            under.push(
                div()
                    .flex()
                    .items_center()
                    .gap(dp(10.))
                    .child(
                        div()
                            .relative()
                            .flex_none()
                            .h(dp(28.))
                            .w(dp(if m.rich { 68. } else { 48. }))
                            .children(
                                [
                                    Some((m.tone, m.initials.clone())),
                                    m.rich.then(|| (Tone::Mint, SharedString::from("JR"))),
                                    Some((Tone::Graphite, self.me_initials.clone())),
                                ]
                                .into_iter()
                                .flatten()
                                .enumerate()
                                .map(|(n, (tone, initials))| {
                                    let face = if n == 0 {
                                        self.sender_avatar(m, self.in_drafts(), 28.)
                                    } else if n == 1
                                        && m.rich
                                        && let Some(e) = m.earlier.first()
                                    {
                                        self.face_held(
                                            &e.header.from.address,
                                            super::pictures::held(
                                                e.header.own_copy,
                                                e.header.authenticity,
                                            ),
                                            tone,
                                            &initials,
                                            28.,
                                        )
                                    } else if n == usize::from(m.rich) + 1 {
                                        // The user, as their account shows everywhere.
                                        self.account_avatar(self.account_of(m), 28.)
                                    } else {
                                        avatar(tone, &initials, 28.).into_any_element()
                                    };
                                    div()
                                        .absolute()
                                        .top_0()
                                        .left(dp(n as f32 * 20.))
                                        .child(face)
                                }),
                            ),
                    )
                    .child(meta(m.participants.clone(), t.text3).flex_1())
                    .child(mono(m.time.clone(), t.text3))
                    .into_any_element(),
            );
            // The writing help's card takes the Brief's place while it shows.
            if !self.ai_thread_card_shows(m, None) && !m.brief.is_empty() {
                under.push(self.brief(t, m).into_any_element());
            }
        }
        // The writing help's card, in either view: an email in its own formatting has it
        // over its first message as the reader has it under the subject.
        if let Some(card) = self.ai_card_view(t, m, None, cx) {
            under.push(card);
        }
        // In its own formatting, with remote images held back: the button that loads them
        // for this conversation (the next one starts held back again), and the ones that
        // load its newest held message's sender's from now on. Those of senders whose
        // images always load are in already.
        let drafts = self.in_drafts();
        let held = (original && !self.original_images)
            .then(|| {
                first_held(m, |header| {
                    sender_trusted(&self.settings.images_from, header, drafts)
                })
            })
            .flatten();
        if let Some(header) = held {
            under.push(
                images_hidden(
                    t,
                    "load-original-images",
                    cx.listener(|this, _, _, cx| {
                        this.original_images = true;
                        cx.notify();
                    }),
                    self.always_from(header, drafts, cx),
                    cx,
                )
                .into_any_element(),
            );
        }
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(dp(0.))
            .h_full()
            .bg(t.surface)
            .relative()
            .child(self.selection_watch(self.reader_layouts.clone(), cx))
            // While a panel slides, the email keeps one width and the extra is cut off here.
            .overflow_hidden()
            // Toolbar
            .child(
                toolbar(t)
                    .child({
                        // No split: back to the list it replaced (Esc). `what` is a
                        // message key, which also names the hover hint (`set_hint`).
                        let (glyph, what, keys) = if self.no_split() {
                            ("back", "reading-back-to-list", "esc".into())
                        } else {
                            (
                                "list",
                                "reading-toggle-list",
                                crate::shortcuts::label("toggle-list"),
                            )
                        };
                        let hint = keys.clone();
                        icon_button(t, glyph)
                            .id("toggle-list")
                            .press(t)
                            .tooltip(tip(t.dark, crate::i18n::lookup(what, None), keys))
                            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                                this.set_hint(*hovered, what, hint.clone(), cx)
                            }))
                            .when(!self.list_open && !self.no_split(), |d| d.bg(t.selected))
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_list(cx)))
                    })
                    // A message waiting to be sent: what can be done to it, and no more.
                    .when(scheduled, |d| self.scheduled_actions(d, t, narrow, cx))
                    .when(!scheduled, |d| {
                        d.when(is_draft, |d| {
                            d.child(div().w(dp(6.)))
                                .child(crate::ui::glow(
                                    button(t, ButtonKind::Primary, &t!("reading-edit-draft"), None)
                                        .id("edit-draft")
                                        .press_soft()
                                        .tooltip(tip(t.dark, t!("reading-edit-draft-tip"), ""))
                                        .on_hover(cx.listener(
                                            |this, hovered: &bool, window, cx| {
                                                crate::ui::glow_hovered(
                                                    "edit-draft",
                                                    *hovered,
                                                    window,
                                                );
                                                this.set_hint(
                                                    *hovered,
                                                    "reading-edit-draft-tip",
                                                    "",
                                                    cx,
                                                )
                                            },
                                        ))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.open_draft(this.selected, false, cx)
                                        })),
                                    "edit-draft",
                                    false,
                                ))
                                // As far from the line after it as from the glyph before it: that
                                // is the icon's 7 and the glyph's inset, then 6; the line itself
                                // starts `toolbar_rule`'s margin (with 7 before) further on.
                                .child(
                                    div().w(dp(7. + GLYPH_INSET + 6.
                                        - (LIST_RIGHT - 7. - 2. - GLYPH_INSET))),
                                )
                        })
                        .child(toolbar_rule(t, 7., if narrow { 7. } else { 9. }))
                        .map(|d| self.first_actions(d, t, narrow, cx))
                        .child(div().flex_1())
                        .map(|d| self.last_actions(d, t, m.starred, cx))
                        // The previous and next thread (also J and K, and the list).
                        .when(!narrow, |d| {
                            d.child(toolbar_rule(t, 7., 7.))
                                .child(
                                    icon_button(t, "up")
                                        .id("prev")
                                        .press(t)
                                        .tooltip(tip(
                                            t.dark,
                                            t!("reading-previous-thread"),
                                            crate::shortcuts::label("prev"),
                                        ))
                                        .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                                            this.set_hint(
                                                *hovered,
                                                "reading-previous-thread",
                                                crate::shortcuts::label("prev"),
                                                cx,
                                            )
                                        }))
                                        .when(pos <= 1, |d| d.opacity(0.4))
                                        .on_click(cx.listener(|this, _, _, cx| this.step(-1, cx))),
                                )
                                .child(
                                    icon_button(t, "down")
                                        .id("next")
                                        .press(t)
                                        .tooltip(tip(
                                            t.dark,
                                            t!("reading-next-thread"),
                                            crate::shortcuts::label("next"),
                                        ))
                                        .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                                            this.set_hint(
                                                *hovered,
                                                "reading-next-thread",
                                                crate::shortcuts::label("next"),
                                                cx,
                                            )
                                        }))
                                        .when(pos >= visible.len(), |d| d.opacity(0.4))
                                        .on_click(cx.listener(|this, _, _, cx| this.step(1, cx))),
                                )
                        })
                    }),
            )
            // While the message loads, the line the list has while mail is checked.
            .child(self.reader_line.view(t, "reader-loading"))
            // Conversation (native reader)
            .when(loading, |d| d.child(self.loading_pane(t, m, cx.entity())))
            .when(!loading, |d| {
                d.child(
                    div()
                        .id("conversation")
                        .flex_1()
                        .min_h(dp(0.))
                        .overflow_y_scroll()
                        .track_scroll(&self.reader_scroll)
                        // A column kept narrow is centred in the pane.
                        .when(widest.is_some(), |d| d.flex().flex_col().items_center())
                        // Clicking the text of a thread counts as opening it: it is marked read.
                        // (Not when it was just marked unread: that stays until you move on.)
                        .when(!is_draft, |d| {
                            d.on_click(cx.listener(|this, _, _, cx| {
                                let id = this.mails.get(this.selected).and_then(|m| m.id.clone());
                                if id.is_none() || this.kept_unread != id {
                                    this.open_selected(cx)
                                }
                            }))
                        })
                        // Clicking a draft's text opens it in the editor (in the reader: a
                        // web view keeps its clicks).
                        .when(is_draft, |d| {
                            d.cursor_pointer().on_click(cx.listener(|this, _, _, cx| {
                                this.open_draft(this.selected, false, cx)
                            }))
                        })
                        .child(self.conversation(t, &conversation, under, cx)),
                )
                .child(crate::scrollbars::bar(t, &self.reader_scroll))
            })
            // A reply being written, under the conversation it answers.
            .when(self.compose_docked(), |d| {
                let viewport = self.frame.map_or((0., 0.), |f| {
                    (from_screen(f.size.width), from_screen(f.size.height))
                });
                d.on_mouse_move(
                    cx.listener(move |this, event, _, cx| this.drag_composer(event, viewport, cx)),
                )
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.release_composer(cx)),
                )
                // Across the whole pane, its rows as far in as an email's in the original
                // view (in line with its attachments), in the reader too.
                .child(div().flex_none().w_full().child(self.compose_view(
                    t,
                    viewport,
                    Some((pane_w, ORIGINAL_SIDE)),
                    cx,
                )))
            })
            .children(self.menu_view(t, cx))
            .children({
                let bottom = self.link_peek_bottom();
                self.peeked_link(&selectable.place)
                    .map(|link| link_peek(t, link, bottom))
                    .or_else(|| emails_link_peek(t, &self.mail_views, bottom))
            })
    }

    /// A conversation as the reader draws it, in the main window's reading pane and in a
    /// window of its own alike: the subject and the thread's banners, then its messages,
    /// which fold to their lines and open again (a single message is drawn on its own).
    /// `under` goes under the banners (what only the reading pane shows).
    pub(super) fn conversation(
        &self,
        t: &Theme,
        conv: &Conversation,
        under: Vec<AnyElement>,
        cx: &mut Context<Self>,
    ) -> Div {
        let m = conv.mail;
        let original = conv.emails.is_some();
        let column = conv.column;
        // The width the messages' text has, as the subject's: the column less its sides. A
        // row of attachments has it, less its indent.
        let content_width = column - 2. * if original { ORIGINAL_SIDE } else { READER_SIDE };
        // In the original view the latest email runs to the bottom of the pane unless
        // something follows it (its attachments, the sample's extras).
        let trailing = !m.header.attachments.is_empty() || m.rich;
        let email_last = original && !trailing;
        let divider = || div().h(dp(1.)).bg(t.border);
        // The conversation's order (Settings › Appearance), and whether the message the
        // stack ends with is folded: only the oldest can, when it comes last.
        let newest_first = self.settings.newest_first;
        let last_folded = newest_first && m.earlier.last().is_some_and(|e| !e.expanded);
        let target = self.thread_key(m);
        let hidden = hidden(m, self.revealed.contains(&target));

        let earlier = |face: AnyElement,
                       name: &str,
                       snippet: &str,
                       files: Attached,
                       when: &str,
                       turn: f32,
                       chip: Option<Div>| {
            self.folded_line(t, column, face, name, snippet, files, when, turn, chip)
        };

        let attachment = |name: &str, info: &str, from: u32, to: u32| {
            card(t)
                .flex()
                .items_center()
                .gap(dp(10.))
                .pl(dp(8.))
                .pr(dp(14.))
                .py(dp(8.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(dp(30.))
                        .rounded(dp(8.))
                        .bg(gradient(135., c(from, 1.), c(to, 1.)))
                        .child(icon("file", 16., gpui::white())),
                )
                .child(
                    div()
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .child(name.to_string()),
                        )
                        .child(meta(info.to_string(), t.text3)),
                )
        };
        // The sample's files, under its latest message.
        let sample_files = || {
            div()
                .flex()
                .gap(dp(10.))
                .pl(dp(attachments_indent(original && m.html.is_some())))
                .child(attachment(
                    "Q4-Launch-Plan.pdf",
                    "PDF · 4.2 MB",
                    0xff7ab6,
                    0xff4f7b,
                ))
                .child(attachment(
                    "Pricing-tiers.fig",
                    "Figma · 1.1 MB",
                    0x8b7cff,
                    0x5b47e0,
                ))
        };

        div()
            .flex()
            .flex_col()
            .gap(dp(if original { ORIGINAL_GAP } else { 22. }))
            // The original view takes the pane's whole width, as an email in its own
            // formatting does, under a compact head.
            .px(dp(if original { ORIGINAL_SIDE } else { READER_SIDE }))
            .when_some(conv.widest, |d, widest| d.w_full().max_w(dp(widest)))
            .pt(dp(if original { 16. } else { 40. }))
            // As much space under the conversation as over it.
            .pb(dp(if email_last {
                0.
            } else if original {
                // A thread's latest message, last, has its own 14 under it: what follows the
                // email (its attachments) has as much room under it as at its side.
                ORIGINAL_SIDE
                    - if !m.earlier.is_empty() && !newest_first {
                        LATEST_PAD
                    } else {
                        0.
                    }
            } else {
                40.
            }))
            .child(if original {
                // As much space under the subject as over it (the column's 16pt top), to
                // the eye: GPUI sets Geist a point lower in its line than the font's metrics
                // say, so a point more goes under it.
                self.subject_row(t, m, 20., column - 2. * ORIGINAL_SIDE, conv.selectable, cx)
                    .pb(dp(16. - ORIGINAL_GAP + 1.))
            } else {
                self.subject_row(t, m, 24., column - 2. * READER_SIDE, conv.selectable, cx)
            })
            .children(self.thread_banners(t, m, cx))
            .children(self.code_card(t, m, cx))
            .children(self.event_cards(t, m, cx))
            .children(under)
            // A conversation's messages, each under a line, oldest first and the latest
            // last (or the latest first, Settings › Appearance): the earlier ones fold to
            // their lines and open again, the latest stays open (a single message is drawn
            // on its own below).
            .when(!m.earlier.is_empty(), |d| {
                // In the original view the lines run across the pane, as the one over each
                // email does.
                let across = if original { ORIGINAL_SIDE } else { 0. };
                d.child(
                    div()
                        .mx(dp(-across))
                        // A line closes the stack when the message it ends with is folded
                        // too.
                        .when(last_folded, |d| d.border_b_1())
                        .border_color(t.border)
                        .children({
                            // `earlier` is newest first.
                            let mut earlier_entries: Vec<Option<AnyElement>> = m
                                .earlier
                                .iter()
                                .enumerate()
                                .map(|(k, e)| {
                                    if hidden.contains(&k) {
                                        return None;
                                    }
                                    let (tone, initials, when) = m.earlier_look(k);
                                    // Click a folded message to read it in full; open, its
                                    // header stands in for its line, and the change is
                                    // animated.
                                    let turn = self.fold_turn(&(self.thread_key(m), k), e.expanded);
                                    let face = self.face_held(
                                        &e.header.from.address,
                                        super::pictures::held(
                                            e.header.own_copy,
                                            e.header.authenticity,
                                        ),
                                        tone,
                                        &initials,
                                        28.,
                                    );
                                    let line = earlier(
                                        face,
                                        &e.sender,
                                        &e.snippet,
                                        attached(&e.header),
                                        &when,
                                        turn,
                                        bin_chip(t, &e.header, m.listed_in),
                                    )
                                    .px(dp(across));
                                    if !e.expanded {
                                        return Some(
                                            self.folded_message(line, &target, k, cx)
                                                .into_any_element(),
                                        );
                                    }
                                    let body = div()
                                        .flex()
                                        .flex_col()
                                        .gap(dp(12.))
                                        // Where its line has its text, so it opens without
                                        // anything in it moving.
                                        .pt(dp(FOLD_LINE_PAD))
                                        .pb(dp(14.))
                                        .px(dp(across))
                                        .border_t_1()
                                        .border_color(t.border)
                                        .child(self.message_header(
                                            t,
                                            m,
                                            k + 1,
                                            original,
                                            &conv.selectable.place,
                                            cx,
                                        ))
                                        .child(self.message_text(
                                            t,
                                            conv,
                                            k + 1,
                                            // The gap over it, and the gap or padding
                                            // under it.
                                            (
                                                12.,
                                                if e.header.attachments.is_empty() {
                                                    14.
                                                } else {
                                                    12. - ORIGINAL_SIDE
                                                },
                                            ),
                                            cx,
                                        ))
                                        .when(!e.header.attachments.is_empty(), |d| {
                                            d.child(
                                                self.attachment_row(
                                                    t,
                                                    &e.header.attachments,
                                                    (k + 1) * 100,
                                                    content_width
                                                        - attachments_indent(
                                                            original && e.html.is_some(),
                                                        ),
                                                    m.account.as_deref(),
                                                    cx,
                                                )
                                                .pl(dp(attachments_indent(
                                                    original && e.html.is_some(),
                                                ))),
                                            )
                                        });
                                    Some(self.fold_block(
                                        (self.thread_key(m), k),
                                        body,
                                        line,
                                        conv.fold_lead,
                                    ))
                                })
                                .collect();
                            // The latest, always open, laid out as the earlier ones are.
                            let latest_entry = div()
                                .flex()
                                .flex_col()
                                .gap(dp(12.))
                                .pt(dp(FOLD_LINE_PAD))
                                .pb(dp(LATEST_PAD))
                                .px(dp(across))
                                .border_t_1()
                                .border_color(t.border)
                                .child(self.message_header(
                                    t,
                                    m,
                                    0,
                                    original,
                                    &conv.selectable.place,
                                    cx,
                                ))
                                .child(
                                    self.message_text(
                                        t,
                                        conv,
                                        0,
                                        (12., if trailing { 12. - ORIGINAL_SIDE } else { 14. }),
                                        cx,
                                    )
                                    .when(!m.loaded, |d| {
                                        d.child(self.loading_line(t, m, cx.entity()))
                                    })
                                    .when(no_content(m), |d| d.child(no_content_line(t))),
                                )
                                .when(!m.header.attachments.is_empty(), |d| {
                                    d.child(
                                        self.attachment_row(
                                            t,
                                            &m.header.attachments,
                                            0,
                                            content_width
                                                - attachments_indent(original && m.html.is_some()),
                                            m.account.as_deref(),
                                            cx,
                                        )
                                        .pl(dp(attachments_indent(original && m.html.is_some()))),
                                    )
                                })
                                .when(m.rich, |d| d.child(sample_files()))
                                .into_any_element();
                            let mut latest_entry = Some(latest_entry);
                            // The hidden messages' line, where the first of them would be.
                            let mut hidden_entry = (!hidden.is_empty()).then(|| {
                                self.hidden_line(t, m, hidden.clone(), cx)
                                    .px(dp(across))
                                    .into_any_element()
                            });
                            stack_order(m.earlier.len(), newest_first)
                                .into_iter()
                                .filter_map(|index| match index {
                                    0 => latest_entry.take(),
                                    k if hidden.contains(&(k - 1)) => hidden_entry.take(),
                                    k => earlier_entries[k - 1].take(),
                                })
                                .collect::<Vec<_>>()
                        }),
                )
            })
            .when(m.earlier.is_empty() && !original, |d| d.child(divider()))
            .when(m.earlier.is_empty(), |d| {
                let body = div()
                    .flex()
                    .flex_col()
                    .gap(dp(if original { ORIGINAL_GAP } else { 22. }))
                    .child(self.message_header(t, m, 0, original, &conv.selectable.place, cx))
                    .child(
                        self.message_text(
                            t,
                            conv,
                            0,
                            // The column's gap over and under it (emails show only in the
                            // original view).
                            (
                                ORIGINAL_GAP,
                                if trailing {
                                    ORIGINAL_GAP - ORIGINAL_SIDE
                                } else {
                                    0.
                                },
                            ),
                            cx,
                        )
                        .when(!m.loaded, |d| d.child(self.loading_line(t, m, cx.entity())))
                        .when(no_content(m), |d| d.child(no_content_line(t))),
                    )
                    .when(!m.header.attachments.is_empty(), |d| {
                        d.child(
                            self.attachment_row(
                                t,
                                &m.header.attachments,
                                0,
                                content_width - attachments_indent(original && m.html.is_some()),
                                m.account.as_deref(),
                                cx,
                            )
                            .pl(dp(attachments_indent(original && m.html.is_some()))),
                        )
                    })
                    .when(m.rich, |d| d.child(sample_files()));
                // A single message does not fold.
                d.child(body)
            })
    }

    /// Shown while an email's content is on its way, or could not be fetched.
    pub(super) fn loading_pane(&self, t: &Theme, mail: &Mail, owner: gpui::Entity<Self>) -> Div {
        let pane = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(dp(0.))
            .items_center()
            .justify_center()
            .gap(dp(12.));
        // On its way, the line under the toolbar says so (`reader_loading`).
        if self.body_failed.contains(&self.thread_key(mail)) {
            return pane.child(self.loading_line(t, mail, owner));
        }
        pane
    }

    /// Whether the open message is on its way: its content not fetched yet, or its email
    /// (the latest, in its own formatting) not drawn yet. The line under the reader's
    /// toolbar shows while it is.
    pub(super) fn reader_loading(&self) -> bool {
        if self.reader_waits() {
            return false;
        }
        let Some(m) = self.mails.get(self.selected) else {
            return false;
        };
        if self.body_failed.contains(&self.thread_key(m)) {
            return false;
        }
        if !m.loaded || self.draft_wanted.is_some() {
            return true;
        }
        self.original_on()
            && self
                .mail_views
                .slot(&crate::mail_views::message_key(
                    &self.original_thread(m),
                    &m.header.message_id,
                    0,
                ))
                .is_some_and(|slot| slot.waiting())
    }

    /// The same in words, with a way to try again when it failed.
    fn loading_line(&self, t: &Theme, mail: &Mail, owner: gpui::Entity<Self>) -> Div {
        let line = div().flex().items_center().gap(dp(12.)).text_color(t.text3);
        let key = self.thread_key(mail);
        // Still on its way: the line under the toolbar says so.
        if !self.body_failed.contains(&key) {
            return line;
        }
        line.child(t!("reading-load-failed")).child(
            button(t, ButtonKind::Secondary, &t!("reading-try-again"), None)
                .id("message-retry")
                .press_soft()
                .on_click(move |_, _, cx| {
                    let (id, account) = key.clone();
                    owner.update(cx, |n, cx| n.load_body(id, account, cx));
                }),
        )
    }

    /// One message's header: sender, a one-line recipient summary that expands into every
    /// field (From, To, Cc, Reply-To, Date), and its reply actions. `original`: the
    /// conversation shows its emails in their own formatting.
    pub(super) fn message_header(
        &self,
        t: &Theme,
        mail: &Mail,
        index: usize,
        original: bool,
        place: &super::selection::Place,
        cx: &mut Context<Self>,
    ) -> Div {
        let (header, sender, tone, initials, time) = match index {
            0 => (
                &mail.header,
                self.latest_from(mail),
                mail.tone,
                mail.initials.clone(),
                mail.latest_time(),
            ),
            k => {
                let e = &mail.earlier[k - 1];
                let (tone, initials, when) = mail.earlier_look(k - 1);
                (
                    &e.header,
                    SharedString::from(e.sender.clone()),
                    tone,
                    initials,
                    when,
                )
            }
        };
        let thread = mail.id.clone().unwrap_or_default();
        let open = self.details.as_ref() == Some(&(thread.clone(), index));
        let card_thread = thread.clone();
        let label = |p: &mail::Person| {
            if self.shown_owns(&p.address) {
                t!("reading-recipient-me").to_string()
            } else {
                p.label().to_string()
            }
        };
        let recipients: Vec<String> = header.to.iter().chain(&header.cc).map(label).collect();
        let summary = match recipients.len() {
            0 if header.from.address.is_empty() => t!("reading-to-you").to_string(),
            0 => t!("reading-to-undisclosed").to_string(),
            1..=3 => t!("reading-to", names = recipients.join(", ")).to_string(),
            n => t!(
                "reading-to-more",
                first = &recipients[0],
                second = &recipients[1],
                n = n - 2
            )
            .to_string(),
        };
        // Cut with "…" to the room its line has beside the arrow, when it was last drawn
        // there: the main window and a message window show the same thread at their own
        // widths (and each drew its line cut to the other's, by turns, as they redrew).
        let room_at = match place {
            super::selection::Place::Main(_) => format!("main/{thread}/{index}"),
            super::selection::Place::Window(key) => format!("window/{key}/{index}"),
        };
        let summary_rooms = self.address_room.clone();
        let summary_key = format!("{room_at}/to");
        let summary_shown = {
            let summary = short(&summary, 90);
            let arrow = if !header.from.address.is_empty() {
                4. + 12.
            } else {
                0.
            };
            match summary_rooms.borrow().get(&summary_key) {
                Some(room) => fit_meta(&summary, room - arrow, cx),
                None => summary.to_string(),
            }
        };
        let source_index = index;
        let reply_button =
            |name: &'static str, tip_text: SharedString, kind: ComposeKind, id: usize| {
                icon_button(t, name)
                    .id(("message-action", id))
                    .press(t)
                    .tooltip(tip(t.dark, tip_text, ""))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        // Not a click on the header row (which folds the message).
                        cx.stop_propagation();
                        let source = |mail: &Mail| match source_index {
                            0 => Some(Source::latest(mail)),
                            k => mail.earlier.get(k - 1).map(|e| Source::earlier(mail, e)),
                        };
                        // In a message window, written there, to its thread.
                        match window.root::<MessageWindow>().flatten() {
                            Some(host) => {
                                let mail = host.read(cx).current(this);
                                let here = window.window_handle();
                                this.reply_in_window(kind, source(&mail), here, cx);
                            }
                            None => {
                                let source = this.mails.get(this.selected).and_then(source);
                                this.open_compose_from(kind, source, cx);
                            }
                        }
                    }))
            };
        // An open message in a conversation folds again from its header row, as it opened
        // from its line (its buttons and recipients keep their own clicks).
        let foldable = index > 0;
        let target = self.thread_key(mail);
        let middle = (2..mail.earlier.len()).contains(&index);
        // The details card needs an address to show.
        let has_details = !header.from.address.is_empty();
        // Reply all where there is someone to answer besides one person: the sender and the
        // other recipients, not counting yourself.
        let reply_all = {
            let mut others: Vec<String> = std::iter::once(&header.from)
                .chain(&header.to)
                .chain(&header.cc)
                .map(|p| p.address.trim().to_lowercase())
                .filter(|a| !a.is_empty() && !self.shown_owns(a))
                .collect();
            others.sort();
            others.dedup();
            others.len() > 1
        };
        div()
            .flex()
            .flex_col()
            .gap(dp(8.))
            .child(
                div()
                    .id(("header-row", index))
                    .flex()
                    // The avatar, the buttons and the time are in line with the name, as in
                    // a folded message's line, so a message opens without them moving.
                    .items_start()
                    .gap(dp(12.))
                    .when(foldable, |d| {
                        d.cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                // A middle message open as it came (unread) stays in sight
                                // folded, with the hidden ones around it.
                                if middle {
                                    this.revealed.insert(target.clone());
                                }
                                this.fold(&target, index - 1, true, cx)
                            }))
                    })
                    // The latest message's own sender, as the others', not the row's: a
                    // reply drafted in the conversation makes the row's yours until the next
                    // check, also once the draft is discarded. Drafts lists your own, and a
                    // message not read yet has no sender of its own.
                    .child(
                        if index == 0 && (self.in_drafts() || header.from.address.is_empty()) {
                            self.sender_avatar(mail, self.in_drafts(), 28.)
                        } else {
                            self.face_held(
                                &header.from.address,
                                super::pictures::held(header.own_copy, header.authenticity),
                                tone,
                                &initials,
                                28.,
                            )
                        },
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(dp(0.))
                            // Name and address shrink (the address first) rather than run
                            // under the buttons beside them.
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .h(dp(HEADER_LINE))
                                    .gap(dp(8.))
                                    .min_w(dp(0.))
                                    .overflow_hidden()
                                    .child(
                                        div()
                                            .flex_shrink_0()
                                            .max_w(relative(0.7))
                                            .truncate()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(sender),
                                    )
                                    .children(super::certificates::security_seal(
                                        t,
                                        &header.security,
                                        index,
                                    ))
                                    .when(header.from.address.is_empty(), |d| {
                                        d.children(bin_chip(t, header, mail.listed_in))
                                    })
                                    .when(!header.from.address.is_empty(), |d| {
                                        d.child(
                                            // Cut to fit with "…": GPUI's own truncation lays
                                            // the text out before the row has its width, and
                                            // crops it. The width is the one it had when last
                                            // drawn (see `address_room`).
                                            {
                                                let rooms = self.address_room.clone();
                                                let key = room_at.clone();
                                                let room = rooms.borrow().get(&key).copied();
                                                // In line after it, a deleted message's chip.
                                                let chip = bin_chip(t, header, mail.listed_in);
                                                let chip_w = bin_word(header, mail.listed_in)
                                                    .map_or(0., |(_, word)| {
                                                        8. + 27. + 7.5 * word.chars().count() as f32
                                                    });
                                                let shown = match room {
                                                    Some(room) => fit_meta(
                                                        &header.from.address,
                                                        room - chip_w,
                                                        cx,
                                                    ),
                                                    None => header.from.address.clone(),
                                                };
                                                div()
                                                    .relative()
                                                    .flex_1()
                                                    .min_w(dp(0.))
                                                    .overflow_hidden()
                                                    .whitespace_nowrap()
                                                    .flex()
                                                    .items_center()
                                                    .gap(dp(8.))
                                                    .child(meta(shown, t.text3))
                                                    .children(chip)
                                                    .child(
                                                        gpui::canvas(
                                                            move |bounds, window, _| {
                                                                let width =
                                                                    from_screen(bounds.size.width);
                                                                let old = rooms
                                                                    .borrow_mut()
                                                                    .insert(key, width);
                                                                if old.is_none_or(|old| {
                                                                    (old - width).abs() > 0.5
                                                                }) {
                                                                    window.refresh();
                                                                }
                                                            },
                                                            |_, _, _, _| {},
                                                        )
                                                        .absolute()
                                                        .size_full(),
                                                    )
                                            },
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .id(("recipients", index))
                                    .relative()
                                    .flex()
                                    .items_center()
                                    .gap(dp(4.))
                                    // Shrinks with the column (a narrow pane, a large interface
                                    // size) instead of running under the reply buttons.
                                    .min_w(dp(0.))
                                    .overflow_hidden()
                                    .when(has_details, |d| d.cursor_pointer())
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if !has_details {
                                            return;
                                        }
                                        cx.stop_propagation();
                                        let key = (thread.clone(), index);
                                        this.details = if this.details.as_ref() == Some(&key) {
                                            None
                                        } else {
                                            Some(key)
                                        };
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .min_w(dp(0.))
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .child(meta(summary_shown, t.text3)),
                                    )
                                    .when(has_details, |d| {
                                        d.child(icon(
                                            if open { "up" } else { "down" },
                                            12.,
                                            t.text3,
                                        ))
                                    })
                                    // The line's whole width, as it was last drawn, for
                                    // cutting the summary to fit with "…".
                                    .child(
                                        gpui::canvas(
                                            move |bounds, window, _| {
                                                let width = from_screen(bounds.size.width);
                                                let old = summary_rooms
                                                    .borrow_mut()
                                                    .insert(summary_key, width);
                                                if old.is_none_or(|old| (old - width).abs() > 0.5) {
                                                    window.refresh();
                                                }
                                            },
                                            |_, _, _, _| {},
                                        )
                                        .absolute()
                                        .top_0()
                                        .left_0()
                                        .size_full(),
                                    ),
                            ),
                    )
                    // As close together as the toolbar's icons.
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .h(dp(HEADER_LINE))
                            .items_center()
                            .gap(dp(2.))
                            .child(reply_button(
                                "reply",
                                t!("reading-reply-to-message"),
                                ComposeKind::Reply,
                                index * 3,
                            ))
                            // Only with someone besides the sender to answer too.
                            .when(reply_all, |d| {
                                d.child(reply_button(
                                    "reply-all",
                                    t!("reading-reply-all-to-message"),
                                    ComposeKind::ReplyAll,
                                    index * 3 + 1,
                                ))
                            })
                            .child(reply_button(
                                "forward",
                                t!("reading-forward-message"),
                                ComposeKind::Forward,
                                index * 3 + 2,
                            ))
                            // The message's own ⋯: what is done to it alone (`message_menu`).
                            // Text size drops from under it.
                            .child(
                                icon_button(t, "more")
                                    .id(("message-more", index))
                                    .relative()
                                    .child(menus::anchor_for(
                                        &self.menu_anchors,
                                        Menu::Message(index),
                                    ))
                                    .child(text_size::anchor(&self.text_size_anchors, index))
                                    .press(t)
                                    .tooltip(tip(t.dark, t!("reading-message-actions"), ""))
                                    .when(
                                        self.menu == Some(Menu::Message(index))
                                            || (self.text_size_window.is_some()
                                                && self.text_size_for == Some(index)),
                                        |d| d.bg(t.selected),
                                    )
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        // Not a click on the header row (which folds it).
                                        cx.stop_propagation();
                                        let menu = Menu::Message(index);
                                        // In a message window, for its thread, made the open
                                        // one first (`MessageWindow::on_thread`), once this
                                        // click is over.
                                        match window.root::<MessageWindow>().flatten() {
                                            Some(host) => {
                                                let here = window.window_handle();
                                                cx.defer(move |cx| {
                                                    here.update(cx, |_, window, cx| {
                                                        host.update(cx, |host, cx| {
                                                            host.on_thread(
                                                                window,
                                                                cx,
                                                                |n, window, cx| {
                                                                    n.toggle_menu(menu, window, cx)
                                                                },
                                                            )
                                                        })
                                                    })
                                                    .ok();
                                                });
                                            }
                                            None => this.toggle_menu(menu, window, cx),
                                        }
                                    })),
                            ),
                    )
                    // The latest message of a snoozed thread says when it comes back.
                    .children(
                        (index == 0)
                            .then(|| {
                                super::threads::snooze_of(
                                    self.snoozed.iter().chain(&self.snoozed_elsewhere),
                                    &self.account_id,
                                    self.account_of(mail),
                                    mail.id.as_deref(),
                                )
                            })
                            .flatten()
                            .map(|(name, when)| {
                                div().flex().items_center().h(dp(HEADER_LINE)).child(
                                    super::threads::snooze_chip(
                                        t,
                                        name,
                                        t!("reading-snoozed-until", when = when),
                                    ),
                                )
                            }),
                    )
                    // Where its folded line has it, so nothing moves as the message opens.
                    .map(|d| {
                        let mut what = attached(header);
                        what.files |= index == 0 && mail.rich;
                        d.when(what.any(), |d| {
                            d.child(
                                div()
                                    .flex()
                                    .flex_none()
                                    .items_center()
                                    .h(dp(HEADER_LINE))
                                    .child(message_clip(t.text3, what)),
                            )
                        })
                    })
                    .child(
                        mono(time, t.text3)
                            .flex_none()
                            .flex()
                            .items_center()
                            .h(dp(HEADER_LINE)),
                    )
                    // Folds as its line opened it: the arrow turns back as it does.
                    .when(foldable, |d| {
                        let key = (self.thread_key(mail), index - 1);
                        d.child(
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .h(dp(HEADER_LINE))
                                .child(fold_arrow(self.fold_turn(&key, true), t.text3)),
                        )
                    }),
            )
            // As far from what is over and under it as from the pane's side: 8 is the
            // header's own gap over it, and 12 the gap under the header to the email's line.
            .when(open && !header.from.address.is_empty(), |d| {
                let raw_target = (!self.is_demo()
                    && !header.key.is_empty()
                    && self.mailbox.base() != View::Drafts)
                    .then(|| {
                        (
                            self.account_of(mail).to_string(),
                            mail.shown_subject().to_string(),
                        )
                    });
                d.child(
                    self.details_card(t, header, &card_thread, index, raw_target, cx)
                        .mt(dp(ORIGINAL_SIDE - 8.))
                        .when(original, |card| card.mb(dp(ORIGINAL_SIDE - ORIGINAL_GAP))),
                )
            })
            // Encrypted to a certificate that is not here: why there is nothing to read.
            .when(
                header.security.encryption == crate::smime::Encryption::Locked,
                |d| d.child(div().mt(dp(12.)).child(super::certificates::locked_note(t))),
            )
            // Writing help asked from this message's own ⋯: at the top of the message.
            .children(self.ai_message_card(
                t,
                mail,
                index,
                matches!(place, super::selection::Place::Window(_)),
                cx,
            ))
    }

    /// A details chip was hovered or left: its copy button opens or closes (`copy_button`).
    fn hover_copy(&mut self, key: &str, hovered: bool, cx: &mut Context<Self>) {
        let now = std::time::Instant::now();
        // Turned back part-way: from where it is, so it does not jump.
        let started = match self.copy_hover.get(key) {
            Some((was, since)) if *was != hovered => {
                let gone = since.elapsed().as_secs_f32().min(COPY_TIME);
                now.checked_sub(std::time::Duration::from_secs_f32(COPY_TIME - gone))
                    .unwrap_or(now)
            }
            _ => now,
        };
        self.copy_hover.insert(key.to_string(), (hovered, started));
        cx.notify();
    }

    /// A details chip's copy button, in the chip after what it copies: the copy icon, which
    /// opens as the chip is hovered (and closes as it is left), or "Copied" for a moment
    /// after a copy. The chip grows for it, which pushes the chips after it along its line
    /// (each line has room for it: `chip_lines`). `None` while closed.
    fn copy_button(&self, t: &Theme, key: &str, done: bool, said: &str) -> Option<Div> {
        if done {
            // Its width noted, for breaking the lines while one shows (`COPIED_KEY`).
            let sizes = self.chip_sizes.clone();
            let button = div()
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(4.))
                .pl(dp(COPY_GAP))
                .child(icon("done", 12., t.mint))
                .child(div().text_color(t.mint).child(said.to_string()))
                .child(
                    gpui::canvas(
                        move |bounds, _, _| {
                            sizes
                                .borrow_mut()
                                .insert(COPIED_KEY.into(), from_screen(bounds.size.width));
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
                );
            return Some(button);
        }
        let (hovered, since) = self.copy_hover.get(key).copied()?;
        let t_ = (since.elapsed().as_secs_f32() / COPY_TIME).min(1.);
        let open = if hovered {
            ease_in_out(t_)
        } else {
            1. - ease_in_out(t_)
        };
        if open <= 0. {
            return None;
        }
        let moving = t_ < 1.;
        let grow = COPY_ROOM * open;
        // It grows from nothing to its space and the icon's width, the icon kept whole.
        let button = div()
            .flex()
            .flex_none()
            .items_center()
            .overflow_hidden()
            .w(dp(grow))
            .opacity(open)
            .child(
                div()
                    .flex_none()
                    .pl(dp(COPY_GAP))
                    .child(icon("copy", 12., t.text3)),
            )
            .when(moving, |d| {
                d.child(
                    gpui::canvas(
                        |_, window, _| window.request_animation_frame(),
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_0(),
                )
            });
        Some(button)
    }

    /// A message's full header (From, To, Cc, Reply-To, Date). Each address copies on
    /// click; "Copy all" copies the lot as text.
    fn details_card(
        &self,
        t: &Theme,
        header: &crate::data::Header,
        thread: &str,
        index: usize,
        raw_target: Option<(String, String)>,
        cx: &mut Context<Self>,
    ) -> Div {
        let person = |p: &mail::Person| {
            if p.name.is_empty() {
                p.address.clone()
            } else {
                format!("{} <{}>", p.name, p.address)
            }
        };
        let copied = |key: &str| {
            self.copied
                .as_ref()
                .is_some_and(|(k, at)| k == key && at.elapsed().as_millis() < 1400)
        };
        let base = format!("{thread}/{index}");
        let mut serial = index * 1000;
        // `room` is the width of the chip's line, once known.
        let mut chip = |p: &mail::Person, room: Option<f32>, cx: &mut Context<Self>| {
            serial += 1;
            let key = format!("{base}/{serial}");
            let done = copied(&key);
            let address = p.address.clone();
            // The shown account's own address or one of its aliases.
            let mine = self.shown_owns(&p.address);
            let hover = t.hover;
            let hover_key = key.clone();
            let copy_button = self.copy_button(t, &key, done, &t!("reading-copied"));
            // The name and the address cut with "…" to what the line leaves them: the chip's
            // padding, the copy button while it shows, and "You" with its gaps. The address
            // gives way first; where even a little of it can't fit beside the name, the name
            // shows alone, cut to the line (the click still copies the address).
            let shown = match room {
                Some(room) => {
                    let copy = match (&copy_button, done) {
                        (None, _) => 0.,
                        (Some(_), true) => self
                            .chip_sizes
                            .borrow()
                            .get(COPIED_KEY)
                            .copied()
                            .unwrap_or(COPIED_GUESS),
                        (Some(_), false) => COPY_ROOM,
                    };

                    // `pill`: its padding, dot, gap and border around the word.
                    let you = if mine {
                        6. + 7.
                            + 6.
                            + 6.
                            + 9.
                            + 2.
                            + text_width(&t!("reading-you"), 12., crate::theme::SANS, cx)
                    } else {
                        0.
                    };
                    let left = room - 2. * CHIP_PAD - copy - you - 1.;
                    if p.name.is_empty() {
                        (None, Some(fit_text(&p.address, 12.5, left, cx)))
                    } else {
                        let name_w = text_width_in(
                            &p.name,
                            12.5,
                            crate::theme::SANS,
                            FontWeight::MEDIUM,
                            cx,
                        );
                        let address_w = text_width(&p.address, 12.5, crate::theme::SANS, cx);
                        match chip_split(left, name_w, address_w) {
                            Some(rest) => (None, Some(fit_text(&p.address, 12.5, rest, cx))),
                            // No room for the address: the name alone, cut to the line.
                            None => (
                                Some(fit_text_in(&p.name, 12.5, FontWeight::MEDIUM, left, cx)),
                                None,
                            ),
                        }
                    }
                }
                None => (None, Some(p.address.clone())),
            };
            let (name, shown) = shown;
            // Its width without the copy button (what is in it and its padding), which a
            // click or a hover does not change, for breaking the lines.
            let sizes = self.chip_sizes.clone();
            let size_key = key.clone();
            let measure = gpui::canvas(
                move |bounds, window, _| {
                    let width = from_screen(bounds.size.width) + 2. * CHIP_PAD;
                    let old = sizes.borrow_mut().insert(size_key.clone(), width);
                    if old.is_none_or(|old| (old - width).abs() > 0.5) {
                        window.refresh();
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full();
            let chip_key = key.clone();
            // Name, address and "You", then the copy button, which brings its own space.
            // On one line; where the card is too narrow for it, the address ends in "…" (the
            // name and "You" keep their room).
            let who = div()
                .relative()
                .flex()
                .items_center()
                .min_w(dp(0.))
                .gap_x(dp(CHIP_NAME_GAP))
                .whitespace_nowrap()
                .when(!p.name.is_empty(), |d| {
                    d.child(
                        div()
                            .flex_none()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(t.text)
                            .child(name.unwrap_or_else(|| p.name.clone())),
                    )
                })
                .children(shown.map(|shown| {
                    div()
                        .min_w(dp(0.))
                        .truncate()
                        .text_color(if p.name.is_empty() { t.text } else { t.text3 })
                        .child(shown)
                }))
                .when(mine, |d| {
                    d.child(pill(t, &t!("reading-you"), t.violet).flex_none())
                });
            let chip = div()
                .id(("detail-person", serial))
                .relative()
                .flex()
                .flex_none()
                // No wider than its line: what is in it shortens instead.
                .max_w_full()
                .items_center()
                .px(dp(CHIP_PAD))
                .py(dp(3.))
                .rounded(dp(7.))
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .press(t)
                .child(who.child(measure))
                .children(copy_button)
                .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                    this.hover_copy(&hover_key, *hovered, cx)
                }))
                .tooltip(tip(t.dark, t!("reading-copy-address"), ""))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.copy_text(key.clone(), address.clone(), cx)
                }));
            (chip_key, chip)
        };
        // The label as wide as the longest ("Reply-To") needs, and level with the first line
        // of its value: one address is 24pt tall, and several wrap under it.
        let row = |name: &str, value: AnyElement| {
            div()
                .flex()
                .items_start()
                .gap(dp(8.))
                .child(
                    div()
                        .w(dp(58.))
                        .h(dp(24.))
                        .flex()
                        .items_center()
                        .flex_none()
                        .text_size(dp(11.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text3)
                        .child(name.to_string()),
                )
                .child(div().flex_1().min_w(dp(0.)).child(value))
        };
        let sizes = self.chip_sizes.clone();
        let people =
            |list: &[mail::Person], field: &str, chip: &mut ChipFn, cx: &mut Context<Self>| {
                let room_key = format!("{base}/{field}");
                let room = sizes.borrow().get(&room_key).copied();
                let chips: Vec<_> = list.iter().map(|p| chip(p, room, cx)).collect();
                let lines = {
                    let known = sizes.borrow();
                    known.get(&room_key).copied().and_then(|room| {
                        // A chip showing "Copied" is that much wider, from the frame it shows.
                        let copied_w = known.get(COPIED_KEY).copied().unwrap_or(COPIED_GUESS);
                        let widths = chips
                            .iter()
                            .map(|(key, _)| {
                                let extra = if copied(key) { copied_w } else { 0. };
                                known.get(key).map(|w| w + extra)
                            })
                            .collect::<Option<Vec<_>>>()?;
                        Some(chip_lines(&widths, room))
                    })
                };
                // The room the lines have: the whole width the value has (not what the chips
                // take, which would only ever fit them), and the padding they start into.
                let noted = sizes.clone();
                let measure = gpui::canvas(
                    move |bounds, window, _| {
                        let room = from_screen(bounds.size.width) + CHIP_PAD;
                        let old = noted.borrow_mut().insert(room_key.clone(), room);
                        if old.is_none_or(|old| (old - room).abs() > 0.5) {
                            window.refresh();
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full();
                let base = div().ml(dp(-CHIP_PAD));
                let chips_el = match lines {
                    // Broken by hand, each line with room for a copy button: a chip that opens
                    // pushes the ones after it along, and never off its line or out of the card.
                    Some(lines) => {
                        let mut chips = chips.into_iter().map(|(_, chip)| chip);
                        base.flex()
                            .flex_col()
                            .gap_y(dp(CHIP_GAP))
                            .children(lines.into_iter().map(|count| {
                                div()
                                    .flex()
                                    .gap_x(dp(CHIP_GAP))
                                    .children(chips.by_ref().take(count).collect::<Vec<_>>())
                            }))
                            .into_any_element()
                    }
                    // Not laid out yet: as they wrap.
                    None => base
                        .flex()
                        .flex_wrap()
                        .gap(dp(CHIP_GAP))
                        .children(chips.into_iter().map(|(_, chip)| chip))
                        .into_any_element(),
                };
                div()
                    .relative()
                    .w_full()
                    .child(measure)
                    .child(chips_el)
                    .into_any_element()
            };
        // The whole header as text, for "Copy all".
        let mut all = vec![t!("reading-copied-from", value = person(&header.from)).to_string()];
        let join = |list: &[mail::Person]| list.iter().map(person).collect::<Vec<_>>().join(", ");
        if !header.to.is_empty() {
            all.push(t!("reading-copied-to", value = join(&header.to)).to_string());
        }
        if !header.cc.is_empty() {
            all.push(t!("reading-copied-cc", value = join(&header.cc)).to_string());
        }
        if let Some(p) = &header.reply_to {
            all.push(t!("reading-copied-reply-to", value = person(p)).to_string());
        }
        let date = (header.date_ms > 0).then(|| exact_date(header.date_ms));
        if let Some(date) = &date {
            all.push(t!("reading-copied-date", value = date).to_string());
        }
        let all = all.join("\n");
        let all_key = format!("{base}/all");
        let all_done = copied(&all_key);
        let date_key = format!("{base}/date");
        let date_done = copied(&date_key);
        let hover = t.hover;
        let from = people(std::slice::from_ref(&header.from), "from", &mut chip, cx);
        let to = (!header.to.is_empty()).then(|| people(&header.to, "to", &mut chip, cx));
        let cc = (!header.cc.is_empty()).then(|| people(&header.cc, "cc", &mut chip, cx));
        let reply_to = header
            .reply_to
            .as_ref()
            .map(|p| people(std::slice::from_ref(p), "reply-to", &mut chip, cx));
        // In line with the text under it: the sender's name and the message.
        div()
            .ml(dp(40.))
            .flex()
            .flex_col()
            .gap(dp(6.))
            .pl(dp(14.))
            .pr(dp(10.))
            .pt(dp(10.))
            .pb(dp(8.))
            .rounded(dp(12.))
            .bg(t.raised)
            .border_1()
            .border_color(t.border)
            .shadow(vec![shadow(c(0x000000, 0.06), 1., 3., 0.)])
            .text_size(dp(12.5))
            .line_height(dp(18.))
            .child(row(&t!("reading-field-from"), from))
            .children(to.map(|v| row(&t!("reading-field-to"), v)))
            .children(cc.map(|v| row(&t!("reading-field-cc"), v)))
            .children(reply_to.map(|v| row(&t!("reading-field-reply-to"), v)))
            .children(date.map(|date| {
                let text = date.clone();
                let hover_key = date_key.clone();
                let copy_button = self.copy_button(t, &date_key, date_done, &t!("reading-copied"));
                row(
                    &t!("reading-field-date"),
                    // As wide as the date, as an address is.
                    div()
                        .flex()
                        .child(
                            div()
                                .id(("detail-date", index))
                                .flex()
                                .items_center()
                                .whitespace_nowrap()
                                .ml(dp(-7.))
                                .px(dp(7.))
                                .py(dp(3.))
                                .rounded(dp(7.))
                                .cursor_pointer()
                                .hover(move |s| s.bg(hover))
                                .press(t)
                                .child(div().text_color(t.text2).child(date))
                                .children(copy_button)
                                .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                                    this.hover_copy(&hover_key, *hovered, cx)
                                }))
                                .tooltip(tip(t.dark, t!("reading-copy-date"), ""))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.copy_text(date_key.clone(), text.clone(), cx)
                                })),
                        )
                        .into_any_element(),
                )
            }))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(dp(4.))
                    // As much room above Copy all as the card leaves below it.
                    .pt(dp(8.))
                    .mt(dp(2.))
                    .border_t_1()
                    .border_color(t.border)
                    .when_some(raw_target, |d, (account, subject)| {
                        let key = header.key.clone();
                        let message_id = header.message_id.clone();
                        let from = header.from.label().to_string();
                        d.child(
                            div()
                                .id(("detail-view-source", index))
                                .flex()
                                .items_center()
                                .gap(dp(6.))
                                .px(dp(8.))
                                .py(dp(4.))
                                .rounded(dp(7.))
                                .cursor_pointer()
                                .text_color(t.text2)
                                .font_weight(FontWeight::MEDIUM)
                                .hover(move |s| s.bg(hover))
                                .press(t)
                                .child(icon("file-code", 13., t.text2))
                                .child(t!("reading-view-eml"))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    let host = window
                                        .root::<MessageWindow>()
                                        .flatten()
                                        .map(|_| window.window_handle());
                                    this.open_raw_source(
                                        account.clone(),
                                        key.clone(),
                                        message_id.clone(),
                                        subject.clone(),
                                        from.clone(),
                                        host,
                                        cx,
                                    )
                                })),
                        )
                    })
                    .child(
                        div()
                            .id(("detail-copy-all", index))
                            .flex()
                            .items_center()
                            .gap(dp(6.))
                            .px(dp(8.))
                            .py(dp(4.))
                            .rounded(dp(7.))
                            .cursor_pointer()
                            .text_color(if all_done { t.mint } else { t.text2 })
                            .font_weight(FontWeight::MEDIUM)
                            .hover(move |s| s.bg(hover))
                            .press(t)
                            .child(icon(
                                if all_done { "done" } else { "copy" },
                                13.,
                                if all_done { t.mint } else { t.text2 },
                            ))
                            .child(if all_done {
                                t!("reading-copied")
                            } else {
                                t!("reading-copy-all")
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.copy_text(all_key.clone(), all.clone(), cx)
                            })),
                    ),
            )
    }

    /// A message's attachments, each with Quick Look and Save, in a row `width` wide (each
    /// name is cut to fit its card).
    pub(super) fn attachment_row(
        &self,
        t: &Theme,
        attachments: &[mail::Attachment],
        base: usize,
        width: f32,
        account: Option<&str>,
        cx: &mut Context<Self>,
    ) -> Div {
        // The room for a name: the card's widest, or the row's width when that is less,
        // less the card's fixed parts.
        let name_room = width.min(CARD_MAX) - CARD_FIXED;
        div()
            .flex()
            .flex_wrap()
            .gap(dp(10.))
            .children(attachments.iter().enumerate().map(|(i, att)| {
                let (preview, save) = (att.clone(), att.clone());
                let from = account.map(str::to_string);
                let save_from = from.clone();
                let (open, open_from) = (att.clone(), from.clone());
                // Not in the sample mail, which has no account to fetch the file from.
                let opens = cfg!(not(target_os = "macos"))
                    && !self.is_demo()
                    && viewable(&att.name, &att.mime).is_some();
                let opening =
                    opens && self.attachment_busy.get(&att.attachment_id) == Some(&Fetch::Open);
                let (glyph, tint) = file_look(&att.name, &att.mime);
                let kind = att
                    .name
                    .rsplit('.')
                    .next()
                    .filter(|e| *e != att.name)
                    .map_or_else(
                        || t!("reading-attachment-kind-file").to_string(),
                        |e| e.to_uppercase(),
                    );
                card(t)
                    .flex()
                    .items_center()
                    .gap(dp(10.))
                    .pl(dp(8.))
                    .pr(dp(6.))
                    .py(dp(6.))
                    .max_w(dp(CARD_MAX))
                    // The file itself: a click on a PDF or an image opens it in the system's
                    // viewer, where there is no Quick Look.
                    .child(
                        div()
                            .id(("attachment-open", base + i))
                            .debug_selector(move || format!("attachment-open-{}", base + i))
                            .flex()
                            .flex_1()
                            .min_w(dp(0.))
                            .items_center()
                            .gap(dp(10.))
                            .when(opens, |d| {
                                let accent = t.violet;
                                d.cursor_pointer()
                                    .hover(move |s| s.text_color(accent))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.fetch_attachment(
                                            open.clone(),
                                            open_from.as_deref(),
                                            Fetch::Open,
                                            cx,
                                        )
                                    }))
                            })
                            .child(
                                div()
                                    .flex()
                                    .flex_none()
                                    .items_center()
                                    .justify_center()
                                    .size(dp(30.))
                                    .rounded(dp(8.))
                                    .bg(gradient(135., c(tint.0, 1.), c(tint.1, 1.)))
                                    .child(if opening {
                                        crate::ui::spinning(
                                            icon("reload", 15., gpui::white()),
                                            Duration::from_millis(900),
                                        )
                                        .into_any_element()
                                    } else {
                                        icon(glyph, 16., gpui::white()).into_any_element()
                                    }),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(dp(0.))
                                    // One line, however long, cut to fit with "…": GPUI's own
                                    // ellipsis measures the text before the card has its width,
                                    // so a long name ran on over Quick Look and Save.
                                    .child(
                                        div()
                                            .id(("attachment-name", base + i))
                                            // The whole name, for when the line cuts it short.
                                            .tooltip(tip(t.dark, &att.name, ""))
                                            .font_weight(FontWeight::MEDIUM)
                                            .whitespace_nowrap()
                                            .overflow_hidden()
                                            .child(fit_name(&att.name, name_room, cx)),
                                    )
                                    .child(meta(
                                        [kind, file_size(att.size)]
                                            .into_iter()
                                            .filter(|s| !s.is_empty())
                                            .collect::<Vec<_>>()
                                            .join(" · "),
                                        t.text3,
                                    )),
                            ),
                    )
                    // Preview (or Show in Folder) and Save side by side, closer to each
                    // other than to the name.
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap(dp(BUTTONS_GAP))
                            .child({
                                // Quick Look on the Mac; elsewhere the file saved and shown in its
                                // folder, selected.
                                let (look, glyph, label) = if is_calendar(&att.name, &att.mime) {
                                    (Fetch::Open, "calendar", t!("reading-add-to-calendar"))
                                } else if cfg!(target_os = "macos") {
                                    (Fetch::Preview, "eye", t!("reading-quick-look"))
                                } else {
                                    (Fetch::Show, "folder", t!("reading-show-in-folder"))
                                };
                                let busy =
                                    self.attachment_busy.get(&att.attachment_id) == Some(&look);
                                attachment_button(t, glyph, busy, false)
                                    .id(("attachment-preview", base + i))
                                    .press(t)
                                    .tooltip(tip(t.dark, label, ""))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.fetch_attachment(
                                            preview.clone(),
                                            from.as_deref(),
                                            look,
                                            cx,
                                        )
                                    }))
                            })
                            .child({
                                let busy = self.attachment_busy.get(&att.attachment_id)
                                    == Some(&Fetch::Save);
                                let saved = self.attachment_saved.contains_key(&att.attachment_id);
                                let label = match (saved, self.save_to.ask) {
                                    (true, true) => t!("reading-saved"),
                                    (false, true) => t!("reading-save-ask"),
                                    (true, false) => {
                                        t!("reading-saved-to", folder = self.save_to.name())
                                    }
                                    (false, false) => {
                                        t!("reading-save-to", folder = self.save_to.name())
                                    }
                                };
                                attachment_button(
                                    t,
                                    if saved { "done" } else { "download" },
                                    busy,
                                    saved,
                                )
                                .id(("attachment-save", base + i))
                                .press(t)
                                .tooltip(tip(t.dark, label, ""))
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.fetch_attachment(
                                            save.clone(),
                                            save_from.as_deref(),
                                            Fetch::Save,
                                            cx,
                                        )
                                    },
                                ))
                            }),
                    )
            }))
    }

    /// The thread's labels, and the Trash and Spam notes, when they apply.
    /// The thread's labels and its Trash or Spam notice, under the subject; nothing when it
    /// has none, so the column's gap is not taken twice under the subject.
    pub(super) fn thread_banners(
        &self,
        t: &Theme,
        mail: &Mail,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        // Labels are gathered from every message in the thread, so one deleted (or spam)
        // message would mark the whole conversation. Like Gmail, only a conversation that is
        // in that mailbox (or no longer in the inbox) gets the banner.
        let has = |l: &str| mail.labels.iter().any(|x| x == l);
        let inbox = has("INBOX");
        let key = message_window::key_of(mail);
        let account = self.account_of(mail).to_string();
        // The open mailbox says where a thread is only if the thread is in its list: a
        // message window can show one from another mailbox or account.
        let listed = self.row_of(&key, &account).is_some();
        let spam = (listed && self.mailbox.base() == View::Spam) || (has("SPAM") && !inbox);
        let trash = (listed && self.mailbox.base() == View::Trash) || (has("TRASH") && !inbox);
        // Label ids are each account's own: another account's would get the wrong names.
        let labels: Vec<(usize, mail::Label, Hsla)> = if account == self.account_id {
            self.thread_labels(mail)
                .into_iter()
                .map(|(index, label)| (index, label, self.label_tint(t, &account, index)))
                .collect()
        } else {
            Vec::new()
        };
        let aside = aside_line(mail);
        if labels.is_empty() && !trash && !spam && aside.is_none() {
            return None;
        }
        let thread = (key, account);
        let (restore, not_spam, shows) = (thread.clone(), thread.clone(), thread.clone());
        let banners = div()
            .flex()
            .flex_col()
            .gap(dp(10.))
            .when(!labels.is_empty(), |d| {
                d.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(dp(6.))
                        .children(labels.into_iter().map(|(index, label, tint)| {
                            let hover = t.hover;
                            let id = label.id.clone();
                            let (key, account) = thread.clone();
                            div()
                                .flex()
                                .items_center()
                                .gap(dp(6.))
                                .pl(dp(8.))
                                .pr(dp(3.))
                                .py(dp(2.))
                                .rounded_full()
                                .bg(t.hover)
                                .border_1()
                                .border_color(t.border)
                                .child(div().size(dp(6.)).rounded_full().bg(tint))
                                .child(meta(
                                    short(self.label_shown(&account, &label.name), 30),
                                    t.text2,
                                ))
                                .child(
                                    div()
                                        .id(("remove-label", index))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .size(dp(16.))
                                        .rounded_full()
                                        .cursor_pointer()
                                        .text_color(t.text3)
                                        .hover(move |s| s.bg(hover))
                                        .tooltip(tip(t.dark, t!("reading-remove-label"), ""))
                                        .child("×")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            if let Some(row) =
                                                this.row_to_act_on(&key, &account, cx)
                                            {
                                                this.remove_label(row, id.clone(), cx)
                                            }
                                        })),
                                )
                        })),
                )
            })
            // What the conversation sets aside here (deleted, in Spam, or elsewhere when it is
            // listed in Trash or Spam), shown in place on asking, as Gmail does.
            .when_some(aside, |d, line| {
                let showing = mail.showing_aside;
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(dp(10.))
                        .px(dp(14.))
                        .py(dp(8.))
                        .rounded(dp(10.))
                        .bg(t.hover)
                        .border_1()
                        .border_color(t.border)
                        .child(icon(
                            if mail.listed_in.is_some() {
                                "inbox"
                            } else {
                                "trash"
                            },
                            15.,
                            t.text3,
                        ))
                        .child(div().flex_1().min_w(dp(0.)).child(line))
                        .child(
                            button(
                                t,
                                ButtonKind::Secondary,
                                &if showing {
                                    t!("reading-aside-hide")
                                } else {
                                    t!("reading-aside-show")
                                },
                                None,
                            )
                            .id("show-aside")
                            .flex_none()
                            .press_soft()
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    for m in this.copies_of(&shows) {
                                        m.show_aside(!showing);
                                    }
                                    cx.notify();
                                },
                            )),
                        ),
                )
            })
            .when(trash, |d| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(dp(10.))
                        .px(dp(14.))
                        .py(dp(8.))
                        .rounded(dp(10.))
                        .bg(t.hover)
                        .border_1()
                        .border_color(t.border)
                        .child(icon("trash", 15., t.text3))
                        // The sentence wraps; the button keeps its size and stays inside.
                        .child(div().flex_1().min_w(dp(0.)).child(if self.own_servers() {
                            t!("reading-in-trash-own-server")
                        } else {
                            t!("reading-in-trash-gmail")
                        }))
                        .child(
                            button(t, ButtonKind::Secondary, &t!("reading-restore"), None)
                                .id("restore")
                                .flex_none()
                                .press_soft()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let (key, account) = &restore;
                                    if let Some(row) = this.row_to_act_on(key, account, cx) {
                                        this.remove_thread(row, mail::Change::Untrash, cx)
                                    }
                                })),
                        ),
                )
            })
            .when(spam, |d| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(dp(10.))
                        .px(dp(14.))
                        .py(dp(8.))
                        .rounded(dp(10.))
                        .bg(t.rose.opacity(0.12))
                        .border_1()
                        .border_color(t.rose.opacity(0.4))
                        .child(icon("bell", 15., t.rose))
                        .child(div().flex_1().min_w(dp(0.)).child(t!("reading-in-spam")))
                        .child(
                            button(t, ButtonKind::Secondary, &t!("reading-not-spam"), None)
                                .id("not-spam")
                                .flex_none()
                                .press_soft()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let (key, account) = &not_spam;
                                    if let Some(row) = this.row_to_act_on(key, account, cx) {
                                        this.remove_thread(row, mail::Change::NotSpam, cx)
                                    }
                                })),
                        ),
                )
            });
        Some(banners)
    }

    /// The sign-in or verification code the latest message gives (`codes`), large, with
    /// Copy code, under the subject as Gmail shows it. Not for mail in Spam (a label, or
    /// the Spam folder open), mail that failed DMARC, or the account's own. Only a click
    /// copies it.
    pub(super) fn code_card(&self, t: &Theme, m: &Mail, cx: &mut Context<Self>) -> Option<Div> {
        let header = &m.header;
        let doubtful = header.own_copy
            || header.authenticity == mail::Authenticity::Fail
            || m.listed_in == Some(mail::Bin::Spam)
            || m.labels.iter().any(|l| l == "SPAM")
            || self.mailbox.base() == View::Spam;
        if doubtful || self.in_drafts() {
            return None;
        }
        let code = crate::codes::code(&m.subject, self.latest_blocks(m))?;
        let (thread, account) = self.thread_key(m);
        let key = format!("code/{account}/{thread}/{}", header.message_id);
        let copied = self
            .copied
            .as_ref()
            .is_some_and(|(k, at)| *k == key && at.elapsed().as_millis() < 1400);
        let digit = |d: char| {
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(dp(26.))
                .h(dp(34.))
                .rounded(dp(6.))
                .bg(t.surface)
                .border_1()
                .border_color(t.border)
                .font_family(crate::theme::MONO)
                .text_size(dp(20.))
                .font_weight(FontWeight::MEDIUM)
                .child(d.to_string())
        };
        let copy = if copied {
            // A secondary button (`ButtonKind::Secondary`'s frame), with the check: 1 less
            // padding for its border, so it is as tall as Copy code was.
            let (selected, strong) = (t.selected, t.border_strong);
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(6.))
                .px(dp(13.))
                .py(dp(5.))
                .rounded(dp(9.))
                .cursor_pointer()
                .bg(t.hover)
                .border_1()
                .border_color(t.border_strong)
                .hover(move |s| s.bg(selected).border_color(strong))
                .text_color(t.text)
                .font_weight(FontWeight::SEMIBOLD)
                .child(icon("done", 14., t.mint))
                .child(t!("reading-copied"))
        } else {
            button(t, ButtonKind::Primary, &t!("reading-copy-code"), None)
        };
        Some(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(dp(14.))
                .px(dp(16.))
                .py(dp(12.))
                .rounded(dp(12.))
                .bg(t.hover)
                .border_1()
                .border_color(t.border)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(dp(8.))
                        .flex_1()
                        .child(meta(t!("reading-code"), t.text3))
                        .child(div().flex().gap(dp(5.)).children(code.chars().map(digit))),
                )
                .child(copy.id("copy-code").press_soft().on_click(cx.listener(
                    move |this, _, _, cx| this.copy_text(key.clone(), code.clone(), cx),
                ))),
        )
    }

    /// One card for each event in the conversation's calendar invitations (`invite.rs`),
    /// under its subject: what, when, where, a number to call and a link to join, with
    /// Add to Calendar. An update keeps its event's UID, so the newest message's copy
    /// stands for it, wherever in the conversation the invitation is (folded or hidden).
    /// An invitation not read yet is fetched, once.
    pub(super) fn event_cards(&self, t: &Theme, m: &Mail, cx: &mut Context<Self>) -> Option<Div> {
        let mut events: Vec<(&crate::invite::Event, &mail::Attachment)> = Vec::new();
        // `earlier` is newest first, after the latest.
        let files = std::iter::once(&m.header.attachments)
            .chain(m.earlier.iter().map(|e| &e.header.attachments))
            .flatten()
            .filter(|a| is_calendar(&a.name, &a.mime) && a.size <= MOST_INVITE);
        for att in files {
            match self
                .invites
                .get(&(att.message_id.clone(), att.attachment_id.clone()))
            {
                Some(Some(found)) => {
                    for event in found {
                        if event.uid.is_empty() || !events.iter().any(|(e, _)| e.uid == event.uid) {
                            events.push((event, att));
                        }
                    }
                }
                Some(None) => {}
                None => {
                    let (att, account, this) = (att.clone(), m.account.clone(), cx.entity());
                    cx.defer(move |cx| {
                        this.update(cx, |this, cx| this.read_invite(att, account, cx))
                    });
                }
            }
        }
        if events.is_empty() {
            return None;
        }
        Some(
            div().flex().flex_col().gap(dp(10.)).children(
                events
                    .into_iter()
                    .enumerate()
                    .map(|(i, (event, att))| self.event_card(t, m, event, att, i, cx)),
            ),
        )
    }

    fn event_card(
        &self,
        t: &Theme,
        m: &Mail,
        event: &crate::invite::Event,
        att: &mail::Attachment,
        i: usize,
        cx: &mut Context<Self>,
    ) -> Div {
        use crate::invite::When;
        use crate::when::{self, Pattern};
        use chrono::Datelike as _;
        let day = event.start.date();
        let today = chrono::Local::now().date_naive();
        let date = |d: chrono::NaiveDate| {
            let pattern = if d.year() == today.year() {
                when::FULL_DAY
            } else {
                when::DAY_MONTH_YEAR
            };
            when::day(d, pattern)
        };
        let at = |w: When, pattern: Pattern| match w {
            When::Day(d) => date(d),
            When::At(at) => when::local(at, pattern),
        };
        let range = |start: String, end: String| {
            t!("reading-event-range", start = start, end = end).to_string()
        };
        let span = match (event.start, event.end) {
            (When::Day(d), None) => {
                format!("{} · {}", date(d), t!("reading-event-all-day"))
            }
            (When::Day(d), Some(end)) => range(date(d), date(end.date())),
            (When::At(start), None) => {
                format!("{} · {}", date(day), when::local(start, when::TIME))
            }
            (When::At(start), Some(end)) if end.date() == day => format!(
                "{} · {}",
                date(day),
                range(when::local(start, when::TIME), at(end, when::TIME))
            ),
            (start, Some(end)) => range(
                at(start, when::WEEKDAY_DAY_TIME),
                at(end, when::WEEKDAY_DAY_TIME),
            ),
        };
        let line = |glyph: &str, tint: Hsla, text: String| {
            div()
                .flex()
                .items_start()
                .gap(dp(8.))
                .text_color(t.text2)
                .child(div().flex_none().pt(dp(2.)).child(icon(glyph, 14., tint)))
                .child(div().flex_1().min_w(dp(0.)).child(text))
        };
        let account = m.account.clone();
        let invitation = att.clone();
        let phone_key = format!("event-phone-{i}");
        let copied = self.copied.as_ref().is_some_and(|(k, _)| *k == phone_key);
        card(t)
            .flex()
            .items_start()
            .gap(dp(14.))
            .p(dp(14.))
            // A day on a calendar page: the month over the day.
            .child(
                div()
                    .flex()
                    .flex_none()
                    .flex_col()
                    .items_center()
                    .w(dp(48.))
                    .rounded(dp(10.))
                    .overflow_hidden()
                    .bg(t.surface)
                    .border_1()
                    .border_color(t.border)
                    .child(
                        div()
                            .w_full()
                            .py(dp(2.))
                            // The page's corners, inside its border.
                            .rounded_t(dp(9.))
                            .flex()
                            .justify_center()
                            .bg(if event.cancelled { t.text3 } else { t.rose })
                            .text_color(gpui::white())
                            .text_size(dp(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(when::day(day, when::SHORT_MONTH).to_uppercase()),
                    )
                    .child(
                        div()
                            .py(dp(4.))
                            .text_size(dp(20.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(day.day().to_string()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w(dp(0.))
                    .flex_col()
                    .gap(dp(6.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(dp(8.))
                            .child(
                                div()
                                    .min_w(dp(0.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .when(event.cancelled, |d| d.line_through().text_color(t.text3))
                                    .child(
                                        event
                                            .title
                                            .clone()
                                            .unwrap_or_else(|| m.subject.to_string()),
                                    ),
                            )
                            .when(event.cancelled, |d| {
                                d.child(
                                    div()
                                        .flex_none()
                                        .px(dp(6.))
                                        .rounded_full()
                                        .bg(t.rose.opacity(0.12))
                                        .child(meta(t!("reading-event-cancelled"), t.rose)),
                                )
                            }),
                    )
                    .child(line("clock", t.text3, span))
                    .children(
                        event
                            .location
                            .clone()
                            .map(|place| line("map-pin", t.text3, place)),
                    )
                    .children(event.phone.clone().map(|number| {
                        let key = phone_key.clone();
                        let hover = t.hover;
                        // A check mark for a moment once copied.
                        let (glyph, tint) = if copied {
                            ("done", t.mint)
                        } else {
                            ("phone", t.text3)
                        };
                        line(glyph, tint, number.clone())
                            .id(("event-phone", i))
                            .self_start()
                            .px(dp(4.))
                            .mx(dp(-4.))
                            .cursor_pointer()
                            .rounded(dp(6.))
                            .hover(move |s| s.bg(hover))
                            .tooltip(tip(t.dark, t!("reading-event-copy-phone"), ""))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.copy_text(key.clone(), number.clone(), cx)
                            }))
                    }))
                    .when(!event.cancelled, |d| {
                        d.child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap(dp(8.))
                                .pt(dp(4.))
                                .children(event.link.clone().map(|link| {
                                    button(
                                        t,
                                        ButtonKind::Secondary,
                                        &t!("reading-event-join"),
                                        None,
                                    )
                                    .id(("event-join", i))
                                    .press_soft()
                                    // Where it goes, before it is followed.
                                    .tooltip(tip(t.dark, link.clone(), ""))
                                    .on_click(move |_, _, cx| cx.open_url(&link))
                                }))
                                .child(
                                    button(
                                        t,
                                        ButtonKind::Secondary,
                                        &t!("reading-add-to-calendar"),
                                        None,
                                    )
                                    .id(("event-add", i))
                                    .press_soft()
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            this.fetch_attachment(
                                                invitation.clone(),
                                                account.as_deref(),
                                                Fetch::Open,
                                                cx,
                                            )
                                        },
                                    )),
                                ),
                        )
                    }),
            )
    }

    /// Reads a calendar invitation's events (`event_cards`), through the account of the
    /// conversation it is in; the sample mail's is made here.
    pub(super) fn read_invite(
        &mut self,
        att: mail::Attachment,
        account: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let key = (att.message_id.clone(), att.attachment_id.clone());
        if self.invites.contains_key(&key) {
            return;
        }
        if self.is_demo() {
            let events = crate::invite::events(crate::data::SAMPLE_INVITE);
            self.invites.insert(key, Some(events));
            cx.notify();
            return;
        }
        let Some(client) = self.client_for(account.as_deref()) else {
            return;
        };
        self.invites.insert(key.clone(), None);
        cx.spawn(async move |this, cx| {
            // Read off the main thread: the file is anyone's.
            let events = within(cx.background_executor(), move || {
                client
                    .download(&att.message_id, &att.attachment_id)
                    .map(|bytes| crate::invite::events(&String::from_utf8_lossy(&bytes)))
            })
            .await
            .ok();
            this.update(cx, |this, cx| {
                this.invites.insert(key, events);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// A thread's subject, with Unsubscribe at its top right when it is from a mailing list.
    /// `width` is what the two have together.
    pub(super) fn subject_row(
        &self,
        t: &Theme,
        mail: &Mail,
        size: f32,
        width: f32,
        selectable: &super::selection::Selectable,
        cx: &mut Context<Self>,
    ) -> Div {
        const BUTTON_W: f32 = 112.;
        const BUTTON_H: f32 = 32.;
        const GAP: f32 = 16.;
        // The open-all button's box (30pt, its 14pt icon in the middle), pulled past the
        // edge so the icon sits over the messages' arrows.
        const OUT: f32 = (30. - 14.) / 2.;
        // As much space before it as after it in the original view (its side less `OUT`).
        const ICON_GAP: f32 = ORIGINAL_SIDE - OUT;
        let link = mail.header.unsubscribe.clone();
        // A conversation opens all its messages, or puts them back as it first shows.
        let conversation = !mail.earlier.is_empty();
        let taken = if link.is_some() { BUTTON_W + GAP } else { 0. }
            + if conversation {
                30. - OUT + if link.is_some() { ICON_GAP } else { GAP }
            } else {
                0.
            };
        let title = balance_title(&mail.shown_subject(), size, (width - taken).max(0.), cx);
        let unsubscribe = link.is_some();
        let account = mail.account.clone();
        // Selectable as the messages' text is, ahead of it (`selection::SUBJECT`).
        let id = super::selection::SUBJECT;
        let selected = self
            .selection_in(&selectable.place)
            .and_then(|s| s.in_block(id, title.len()));
        let styled = StyledText::new(title).with_highlights(super::selection::with_selection(
            Vec::new(),
            selected,
            t.violet.opacity(0.3),
        ));
        let layout = styled.layout().clone();
        div()
            .flex()
            // The button sits in the middle of the subject, however many lines it takes.
            .items_center()
            .gap(dp(GAP))
            .child(
                self.select_on_press(id, layout, selectable, cx)
                    .flex_1()
                    .min_w(dp(0.))
                    .child(subject_title(styled, size, t.text)),
            )
            .when_some(link, |d, link| {
                // Where it goes is the sender's choice, so the tooltip says.
                let hint = match url::Url::parse(&link).ok() {
                    Some(url) if url.scheme() == "https" => match url.host_str() {
                        Some(host) => t!("reading-unsubscribe-opens", host = short(host, 48)),
                        None => t!("reading-unsubscribe-opens-page"),
                    },
                    _ => t!("reading-unsubscribe-prepares"),
                };
                d.child(
                    button(t, ButtonKind::Secondary, &t!("reading-unsubscribe"), None)
                        .id("unsubscribe")
                        .justify_center()
                        .w(dp(BUTTON_W))
                        .h(dp(BUTTON_H))
                        .press_soft()
                        .tooltip(tip(t.dark, hint, ""))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            let host = window
                                .root::<MessageWindow>()
                                .flatten()
                                .map(|_| window.window_handle());
                            this.unsubscribe(&link, account.clone(), host, cx)
                        })),
                )
            })
            .when(conversation, |d| {
                let target = self.thread_key(mail);
                let expanded: Vec<bool> = mail.earlier.iter().map(|e| e.expanded).collect();
                // All open once every message is: the latest always is.
                let open = !expanded.iter().all(|e| *e);
                let (name, hint) = if open {
                    ("unfold", t!("reading-expand-all"))
                } else {
                    ("fold", t!("reading-collapse-all"))
                };
                d.child(
                    icon_button(t, name)
                        .id("open-all")
                        .press(t)
                        .when(unsubscribe, |b| b.ml(dp(ICON_GAP - GAP)))
                        // Its icon over the messages' arrows (`fold_arrow`), at the edge.
                        .mr(dp(-OUT))
                        .tooltip(tip(t.dark, hint, ""))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.open_all(&target, &expanded, open, cx)
                        })),
                )
            })
    }

    /// A message's body in the conversation: its email in its own formatting (from the
    /// conversation's web views, in the original view) when it has HTML and its web view
    /// is up, else its text drawn natively. `index` is 0 for the latest, `k + 1` for
    /// `earlier[k]`; `gaps` are the column's space over and under it (see `email_frame`).
    fn message_text(
        &self,
        t: &Theme,
        conv: &Conversation,
        index: usize,
        gaps: (f32, f32),
        cx: &mut Context<Self>,
    ) -> Div {
        let m = conv.mail;
        let (blocks, header) = match index {
            0 => (self.latest_blocks(m), &m.header),
            k => {
                let e = &m.earlier[k - 1];
                (&e.blocks[..], &e.header)
            }
        };
        let message_id = header.message_id.as_str();
        let slot = conv.emails.and_then(|(views, thread)| {
            views.slot(&crate::mail_views::message_key(thread, message_id, index))
        });
        let thread = conv
            .emails
            .map_or_else(|| self.original_thread(m), |(_, thread)| thread.to_string());
        let key = crate::mail_views::message_key(&thread, message_id, index);
        let shown = self.history_shown.contains(&key);
        // Its email's page dark, as the frame under it shows until it has painted.
        let darkened = self.darkens_mail() && !self.light_shown.contains(&key);
        let frame = |slot, gaps, line| {
            let frame = email_frame(
                slot,
                ORIGINAL_SIDE,
                gaps,
                conv.lead,
                Some(conv.fold_lead.clone()),
                darkened,
                self.folds_moving() || conv.scrolling,
                line,
                t,
            );
            match conv.emails {
                Some((views, _)) => views.under_emails(frame),
                None => frame,
            }
        };
        // The message, and when it has quoted history (`quoted.rs`), that history while
        // shown, under the toggle; `indent` is where the toggle lines up with the text.
        // Before its view is made at launch: last time's picture of it, where it will be.
        let first = conv
            .emails
            .filter(|_| slot.is_none())
            .and_then(|(views, _)| views.first_look_for(&key));
        if let Some((picture, seen, height)) = first {
            return div()
                .ml(dp(-ORIGINAL_SIDE))
                .mr(dp(-ORIGINAL_SIDE))
                .mt(dp(FOLD_LINE_PAD - gaps.0))
                .mb(dp(-gaps.1))
                .border_t_1()
                .border_color(t.border)
                .child(
                    div()
                        .relative()
                        .w_full()
                        .h(px(height))
                        .overflow_hidden()
                        .bg(if darkened { t.surface } else { gpui::white() })
                        .child(
                            div()
                                .absolute()
                                .top_0()
                                .left(px(conv.lead))
                                .right_0()
                                .child(gpui::img(picture).w_full().h(px(seen))),
                        ),
                );
        }
        let (body, history, indent) = match slot {
            Some(slot) => {
                let has = slot.has_history();
                // With history, the gap under the message is under its toggle instead.
                let found = slot.found();
                let own = frame(slot, (gaps.0, if has { 0. } else { gaps.1 }), true);
                let own = match found {
                    Some(y) => own.relative().child(self.found_mark(y)),
                    None => own,
                };
                let old = conv
                    .emails
                    .filter(|_| shown)
                    .and_then(|(views, _)| views.slot(&crate::mail_views::history_key(&key)))
                    .map(|slot| {
                        let found = slot.found();
                        let old = frame(slot, (FOLD_LINE_PAD, gaps.1), false);
                        match found {
                            Some(y) => old.relative().child(self.found_mark(y)),
                            None => old,
                        }
                    });
                (own, has.then_some(old), 0.)
            }
            None => {
                // A long message (a log sent as text) shows its start, and the rest on asking.
                let start = (!self.whole_shown.contains(&key))
                    .then(|| shown_start(blocks))
                    .flatten();
                let show_whole = start.is_some().then(|| {
                    let key = key.clone();
                    cx.listener(move |this, _: &gpui::ClickEvent, _, cx| {
                        this.whole_shown.insert(key.clone());
                        cx.notify();
                    })
                });
                let thread = self.original_thread(m);
                let mut body = |blocks, base| {
                    let account = self.account_of(m);
                    self.message_body(
                        t,
                        blocks,
                        base,
                        conv.selectable,
                        account,
                        header,
                        &thread,
                        cx,
                    )
                    .pl(dp(40.))
                };
                if let (Some(start), Some(show_whole)) = (start, show_whole) {
                    return body(&start, index * BLOCK_IDS).child(clipped_note(
                        t,
                        ("show-whole", index),
                        show_whole,
                    ));
                }
                match crate::quoted::history_block(blocks) {
                    Some(cut) => (
                        body(&blocks[..cut], index * BLOCK_IDS),
                        Some(shown.then(|| body(&blocks[cut..], index * BLOCK_IDS + cut))),
                        40.,
                    ),
                    None => (body(blocks, index * BLOCK_IDS), None, 40.),
                }
            }
        };
        let Some(history) = history else {
            return body;
        };
        // A reply's quoted history, left out behind "•••" (`quoted.rs`), as Gmail has it.
        let hint = if shown {
            t!("reading-quoted-hide")
        } else {
            t!("reading-quoted-show")
        };
        let toggle = div()
            // Another id once clicked, so its tooltip goes and comes back with the new hint.
            .id(("quoted-history", 2 * index + usize::from(shown)))
            .flex()
            .items_center()
            .px(dp(5.))
            .h(dp(14.))
            .rounded(dp(7.))
            .cursor_pointer()
            .bg(t.border)
            .hover(|s| s.bg(t.border_strong))
            .child(icon("more", 16., t.text2))
            .tooltip(tip(t.dark, hint, ""))
            .on_click(cx.listener(move |this, _, _, cx| {
                if !this.history_shown.remove(&key) {
                    this.history_shown.insert(key.clone());
                }
                cx.notify();
            }));
        div()
            .flex()
            .flex_col()
            .gap(dp(12.))
            .child(body)
            .child(div().flex().pl(dp(indent)).child(toggle))
            .children(history)
    }

    /// The latest message's blocks as the reader draws them. In Drafts, the thread's draft
    /// (the latest message, the account's own copy) shows only what was written, without
    /// the message it quotes (`own_part`); what is kept, edited and sent is unchanged.
    /// A message kept before `own_copy` was (false until read again) counts when it is from
    /// the account's own address.
    pub(super) fn latest_blocks<'a>(&self, m: &'a Mail) -> &'a [Block] {
        let account = self.account_of(m);
        let from = m.header.from.address.trim();
        let own = m.header.own_copy
            || self.account_ref(account).is_some_and(|a| a.owns(from))
            || self
                .email_of(account)
                .is_some_and(|me| from.eq_ignore_ascii_case(&me));
        if self.in_drafts() && own {
            own_part(&m.body)
        } else {
            &m.body
        }
    }

    /// Opens (`folded` false) or folds message `k` of a conversation, `earlier[k]`. Unless motion is reduced, the message grows from its line or
    /// shrinks back to it (`fold_block`); a folding message is folded once it is back to
    /// its line (`settle_folds`).
    pub(super) fn fold(
        &mut self,
        target: &ThreadKey,
        k: usize,
        folded: bool,
        cx: &mut Context<Self>,
    ) {
        let key = (target.clone(), k);
        let animate = !crate::integration::display_options().reduce_motion;
        let line = self.fold_line.get();
        let now = std::time::Instant::now();
        if folded && animate {
            // From where it is: as laid out, or part-way through opening.
            let shown = self
                .folds
                .borrow()
                .get(&key)
                .map(|f| f.shown)
                .unwrap_or_else(|| {
                    self.fold_heights
                        .borrow()
                        .get(&key)
                        .map_or(line, |h| h.get().max(line))
                });
            self.folds.borrow_mut().insert(
                key,
                Fold {
                    from: shown,
                    shown,
                    start: now,
                    closing: true,
                    done: false,
                },
            );
            cx.notify();
            return;
        }
        self.set_open(target, k, !folded);
        if folded || !animate {
            self.folds.borrow_mut().remove(&key);
        } else {
            let shown = self.folds.borrow().get(&key).map_or(line, |f| f.shown);
            self.folds.borrow_mut().insert(
                key,
                Fold {
                    from: shown,
                    shown,
                    start: now,
                    closing: false,
                    done: false,
                },
            );
        }
        cx.notify();
    }

    /// Opens or folds message `k` of a conversation: `earlier[k]` of the thread's copy a
    /// message window reads first (the open mailbox's, else a cached list's), or when the
    /// app has none, its window's own (`opened_elsewhere`).
    fn set_open(&mut self, target: &ThreadKey, k: usize, open: bool) {
        let Some(m) = self.copies_of(target).next() else {
            self.opened_elsewhere.insert((target.clone(), k), open);
            return;
        };
        if let Some(e) = m.earlier.get_mut(k) {
            e.expanded = open;
        }
    }

    /// The app's copies of a thread: the open mailbox's, then cached lists'.
    fn copies_of<'a>(&'a mut self, thread: &'a ThreadKey) -> impl Iterator<Item = &'a mut Mail> {
        let (key, account) = thread;
        let shown = &self.account_id;
        self.mails
            .iter_mut()
            .chain(self.cache.values_mut().flatten())
            .filter(move |m| {
                message_window::key_of(m) == *key
                    && m.account.as_deref().unwrap_or(shown) == account
            })
    }

    /// Puts a conversation back as it first shows, for when it is opened again: its earlier
    /// messages folded (the unread ones came open) and its middle hidden.
    pub(super) fn first_look(&mut self, thread: &ThreadKey) {
        self.revealed.remove(thread);
        for m in self.copies_of(thread) {
            m.show_aside(false);
            if m.earlier.iter().any(|e| e.expanded) {
                m.earlier.iter_mut().for_each(|e| e.expanded = false);
            }
        }
    }

    /// Who the latest message is from, as its header says: the row names the recipient in
    /// Drafts and Sent. "Me" for one of the user's own addresses (an account's, or one of
    /// its aliases) sent without a name.
    pub(super) fn latest_from(&self, mail: &Mail) -> SharedString {
        let from = &mail.header.from;
        if !from.name.trim().is_empty() {
            return from.name.trim().to_string().into();
        }
        let own = self
            .settings
            .accounts
            .iter()
            .any(|account| account.owns(&from.address));
        if own {
            t!("reading-me")
        } else if !from.address.trim().is_empty() {
            from.address.trim().to_string().into()
        } else {
            mail.shown_sender(self.mailbox.base() == View::Drafts)
        }
    }

    /// Whether a message is opening or folding anywhere now.
    pub(super) fn folds_moving(&self) -> bool {
        self.folds.borrow().values().any(|fold| !fold.done)
    }

    /// Folds the messages whose folding has ended (`fold_block` cannot: it only reads).
    pub(super) fn settle_folds(&mut self) {
        let done: Vec<_> = self
            .folds
            .borrow()
            .iter()
            .filter(|(_, f)| f.done)
            .map(|(key, f)| (key.clone(), f.closing))
            .collect();
        for (key, closing) in done {
            self.folds.borrow_mut().remove(&key);
            if !closing {
                continue;
            }
            let (thread, k) = key;
            self.set_open(&thread, k, false);
        }
    }

    /// The messages of a thread the app has no copy of, opened or folded in its message
    /// window since (`set_open`), put on that window's own copy.
    pub(super) fn opened_elsewhere(&self, mail: &mut Mail) {
        let thread = self.thread_key(mail);
        reopen(mail, &thread, &self.opened_elsewhere);
    }

    /// The line standing in for a long conversation's middle messages (`hidden`): their
    /// senders' faces, overlapping, how many there are and who from. A click shows them,
    /// folded.
    fn hidden_line(
        &self,
        t: &Theme,
        m: &Mail,
        hidden: std::ops::Range<usize>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        // Each face in a ring of the pane's colour, overlapping the one before it.
        const FACE: f32 = 22.;
        const RING: f32 = 2.;
        const OVERLAP: f32 = 8.;
        let row_text = super::list::RowText::of(crate::settings::TextSize::Default);
        // Each sender once, oldest first (`earlier` is newest first).
        let mut senders: Vec<usize> = Vec::new();
        for k in hidden.clone().rev() {
            let from = &m.earlier[k].header.from.address;
            if !senders
                .iter()
                .any(|&s| m.earlier[s].header.from.address == *from)
            {
                senders.push(k);
            }
        }
        let first_name = |k: usize| {
            let sender = m.earlier[k].sender.trim();
            let name = sender.split_whitespace().next().unwrap_or(sender);
            name.split('@').next().unwrap_or(name).to_string()
        };
        let names: Vec<String> = senders.iter().take(3).map(|&k| first_name(k)).collect();
        let from = match (names.as_slice(), senders.len()) {
            ([one], _) => one.clone(),
            ([a, b], _) => t!("reading-senders-two", a = a, b = b).to_string(),
            ([a, b, c], 3) => t!("reading-senders-three", a = a, b = b, c = c).to_string(),
            ([a, b, _], more) => t!("reading-senders-more", a = a, b = b, n = more - 2).to_string(),
            _ => String::new(),
        };
        let shown = senders.len().min(3) as f32;
        let faces = senders.iter().take(3).enumerate().map(|(i, &k)| {
            let e = &m.earlier[k];
            let (tone, initials, _) = m.earlier_look(k);
            let held = super::pictures::held(e.header.own_copy, e.header.authenticity);
            div()
                .absolute()
                .top_0()
                .left(dp(i as f32 * (FACE + 2. * RING - OVERLAP)))
                .rounded_full()
                .border(dp(RING))
                .border_color(t.surface)
                .child(self.face_held(&e.header.from.address, held, tone, &initials, FACE))
        });
        let thread = self.thread_key(m);
        let (count, bright) = (hidden.len(), t.text);
        div()
            .id("hidden-messages")
            .group("hidden-messages")
            .flex()
            .items_center()
            .gap(dp(12.))
            .py(dp(10.))
            .text_size(dp(row_text.size))
            .line_height(dp(row_text.line))
            .border_t_1()
            .border_color(t.border)
            .cursor_pointer()
            // From where the avatars' column starts.
            .child(
                div()
                    .relative()
                    .flex_none()
                    .ml(dp(-RING))
                    .w(dp(FACE
                        + 2. * RING
                        + (shown - 1.) * (FACE + 2. * RING - OVERLAP)))
                    .h(dp(FACE + 2. * RING))
                    .children(faces),
            )
            .child(
                div()
                    .flex_none()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.text2)
                    .child(t!("reading-hidden-messages", n = count)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(dp(0.))
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_ellipsis()
                    .text_color(t.text3)
                    .child(t!("reading-hidden-from", names = from)),
            )
            .child(
                icon("unfold", 14., t.faint)
                    .group_hover("hidden-messages", move |s| s.text_color(bright)),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.revealed.insert(thread.clone());
                cx.notify();
            }))
    }

    /// Opens every message of a conversation, its hidden ones shown (`open`), or puts it
    /// back as it first shows: the earlier messages folded and the middle hidden again.
    /// `expanded` is whether each earlier message is open now. The middle ones fold at once,
    /// being hidden.
    fn open_all(
        &mut self,
        target: &ThreadKey,
        expanded: &[bool],
        open: bool,
        cx: &mut Context<Self>,
    ) {
        if open {
            self.revealed.insert(target.clone());
        } else {
            self.revealed.remove(target);
        }
        let middle = 1..expanded.len().saturating_sub(1);
        for (k, _) in expanded.iter().enumerate().filter(|(_, e)| **e != open) {
            if open || !middle.contains(&k) {
                self.fold(target, k, !open, cx);
            } else {
                self.set_open(target, k, false);
            }
        }
        cx.notify();
    }

    /// A folded message: its line, which opens it on a click, and whose height is noted
    /// for opening from and folding to.
    fn folded_message(
        &self,
        line: Div,
        target: &ThreadKey,
        k: usize,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let height = self.fold_line.clone();
        let target = target.clone();
        line.relative()
            .id(("earlier", k))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| this.fold(&target, k, false, cx)))
            .child(
                gpui::canvas(
                    move |bounds, _, _| height.set(f32::from(bounds.size.height)),
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
    }

    /// An open earlier message (`body`), noting its height; while it opens or folds, only
    /// as much of it shows as it has grown to, with its `line` fading out over it, and what
    /// is under it moves along. The height follows where it is going smoothly, also when
    /// that changes on the way (its email's height arriving).
    /// `lead` is where the conversation notes it for the emails under it (`FoldLead`).
    fn fold_block(
        &self,
        key: (ThreadKey, usize),
        body: Div,
        line: Div,
        lead: &FoldLead,
    ) -> AnyElement {
        let height = self
            .fold_heights
            .borrow_mut()
            .entry(key.clone())
            .or_insert_with(|| std::rc::Rc::new(std::cell::Cell::new(0.)))
            .clone();
        let noted = height.clone();
        let body = div().relative().flex_none().child(body).child(
            gpui::canvas(
                move |bounds, _, _| noted.set(f32::from(bounds.size.height)),
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        );
        let mut folds = self.folds.borrow_mut();
        let Some(fold) = folds.get_mut(&key).filter(|f| !f.done) else {
            return body.into_any_element();
        };
        let line_h = self.fold_line.get();
        let open = height.get().max(line_h);
        let target = if fold.closing { line_h } else { open };
        // Where the curve has it now, by the clock (not by frames, which can come late).
        let at = |t: f32| fold.from + (target - fold.from) * ease_in_out(t.clamp(0., 1.));
        let t = fold.start.elapsed().as_secs_f32() / FOLD_TIME;
        let shown = at(t);
        fold.shown = shown;
        fold.done = t >= 1.;
        // How much it grows (or shrinks) by the next frame, for what is under it.
        let next = if fold.done || !crate::webview::placed_a_frame_ahead() {
            0.
        } else {
            at(t + self.frame_interval.get() / FOLD_TIME) - shown
        };
        let lead = lead.clone();
        let progress = if open <= line_h + 0.5 {
            0.
        } else {
            ((shown - line_h) / (open - line_h)).clamp(0., 1.)
        };
        // The pointer stays the hand it was over the line, all the way.
        div()
            .relative()
            .flex()
            .flex_col()
            .h(px(shown))
            .overflow_hidden()
            .cursor_pointer()
            .child(body.opacity(progress))
            .child(
                line.absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .cursor_pointer()
                    .opacity(1. - progress),
            )
            .child(
                gpui::canvas(
                    move |bounds, window, _| {
                        window.request_animation_frame();
                        lead.set(Some((f32::from(bounds.bottom()), next)));
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .into_any_element()
    }
}

/// The reader's column padding on either side (the conversation's `px`).
pub(super) const READER_SIDE: f32 = 64.;

/// The original view's: in line with the toolbar's first icon, whose glyph starts this far
/// in, and with the text of an email's page, whose padding is as wide.
pub(super) const ORIGINAL_SIDE: f32 = 20.;

/// Where a message opening or folding ends (window px), and how much it will have grown by
/// the next frame: what under it moves by then. Set while it is drawn, cleared each frame.
pub(super) type FoldLead = std::rc::Rc<std::cell::Cell<Option<(f32, f32)>>>;

/// Open earlier messages' heights as last laid out, by thread and place.
pub(super) type FoldHeights =
    std::cell::RefCell<HashMap<(ThreadKey, usize), std::rc::Rc<std::cell::Cell<f32>>>>;

/// The Brief's card: a 1px gradient frame (GPUI has no gradient strokes) round the raised
/// card that holds `inner`. The writing help's card has it too (`ai_ui`).
pub(super) fn brief_frame(t: &Theme, inner: Div) -> Div {
    div()
        .p(dp(1.))
        .rounded(dp(14.))
        .bg(gradient(
            100.,
            c(crate::theme::primary().0, 0.75),
            c(0xffb86b, 0.3),
        ))
        .shadow(vec![shadow(
            c(crate::theme::primary().0, 0.16),
            12.,
            40.,
            -12.,
        )])
        .child(
            // The same room on every side.
            div().p(dp(20.)).rounded(dp(13.)).bg(t.raised).child(inner),
        )
}

/// A conversation where it is drawn (`Nimbra::conversation`): the main window's reading
/// pane, or a window of its own.
pub(super) struct Conversation<'a> {
    /// The thread, as that place has it.
    pub(super) mail: &'a Mail,
    /// In the original view, the place's web views and the thread's key among them
    /// (`message_key`); `None` in the reader.
    pub(super) emails: Option<(&'a crate::mail_views::MailViews, &'a str)>,
    /// Where its text is selected.
    pub(super) selectable: &'a super::selection::Selectable,
    /// The width the place gives it, for the subject's lines and the folded lines' text.
    pub(super) column: f32,
    /// The widest its column gets, centred by the place (full view, a window).
    pub(super) widest: Option<f32>,
    /// How far the place moves during the next frame, for its emails (`pane_lead`).
    pub(super) lead: f32,
    /// A message opening or folding there, for the emails under it.
    pub(super) fold_lead: &'a FoldLead,
    /// It is scrolling, and its emails' pictures stand in for them meanwhile
    /// (`mail_views::Scrolled`).
    pub(super) scrolling: bool,
}

/// What a conversation sets aside where it is listed, said in a line: "1 deleted message",
/// "2 messages in Spam", or in Trash "1 message not in Trash". `None` when it sets none aside.
fn aside_line(mail: &Mail) -> Option<String> {
    use mail::Bin;
    let n = mail.aside.len();
    if n == 0 {
        return None;
    }
    let all = |bin: Bin| mail.aside.iter().all(|m| m.header.bin == Some(bin));
    Some(
        match mail.listed_in {
            Some(Bin::Trash) => t!("reading-aside-not-in-trash", n = n),
            Some(Bin::Spam) => t!("reading-aside-not-in-spam", n = n),
            None if all(Bin::Trash) => t!("reading-aside-deleted", n = n),
            None if all(Bin::Spam) => t!("reading-aside-in-spam", n = n),
            None => t!("reading-aside-in-trash-or-spam", n = n),
        }
        .to_string(),
    )
}

/// The messages of a conversation as the stack shows them, top to bottom, by their place
/// (0 the latest, `k + 1` for `earlier[k]`, which is newest first): oldest first and the
/// latest last, or the latest first (Settings › Appearance).
fn stack_order(earlier: usize, newest_first: bool) -> Vec<usize> {
    if newest_first {
        (0..=earlier).collect()
    } else {
        (1..=earlier).rev().chain([0]).collect()
    }
}

/// The earlier messages (by place in `earlier`, newest first) a conversation of five or
/// more hides behind one line: all but the oldest and the one before the latest, until
/// they are shown (`revealed`). Those from the oldest open one on (unread, which come
/// open) show.
fn hidden(m: &Mail, revealed: bool) -> std::ops::Range<usize> {
    let end = m.earlier.len().saturating_sub(1);
    let start = (1..end)
        .rev()
        .find(|&k| m.earlier[k].expanded)
        .map_or(1, |k| k + 1);
    if revealed || end.saturating_sub(start) < 2 {
        return 0..0;
    }
    start..end
}

/// Opens and folds `mail`'s earlier messages as noted for its `thread`, by their place.
fn reopen(mail: &mut Mail, thread: &ThreadKey, opened: &HashMap<(ThreadKey, usize), bool>) {
    for (k, e) in mail.earlier.iter_mut().enumerate() {
        if let Some(open) = opened.get(&(thread.clone(), k)) {
            e.expanded = *open;
        }
    }
}

/// An earlier message opening or folding: how tall it shows (px), as `fold_block` moves it.
pub(super) struct Fold {
    /// The height it started from, and since when (`FOLD_TIME`).
    from: f32,
    start: std::time::Instant,
    /// How tall it showed when last drawn: where it starts from if turned back.
    shown: f32,
    closing: bool,
    /// There: `settle_folds` takes it away, and folds the message if it was folding.
    done: bool,
}

/// The space before a details chip's copy button.
const COPY_GAP: f32 = 6.;

/// A details chip's padding at its sides.
const CHIP_PAD: f32 = 7.;

/// Makes a details chip for a person: its key and the chip.
type ChipFn<'a> =
    dyn FnMut(&mail::Person, Option<f32>, &mut Context<Nimbra>) -> (String, Stateful<Div>) + 'a;

/// Where the width of a details chip's "Copied" is noted among `chip_sizes`, and what it
/// is taken to be before it was ever shown (design points).
const COPIED_KEY: &str = "copied";
const COPIED_GUESS: f32 = 66.;

/// The widest the reader's column gets (in the pane and in a message window), so its lines
/// stay a comfortable length.
pub(super) const READER_WIDEST: f32 = 860.;

/// The widest every column gets in full view.
const FULL_VIEW_WIDEST: f32 = 980.;

/// The space between details chips.
const CHIP_GAP: f32 = 2.;

/// `bin_chip`'s icon and word.
fn bin_word(
    header: &crate::data::Header,
    listed_in: Option<mail::Bin>,
) -> Option<(&'static str, SharedString)> {
    Some(match header.bin.filter(|_| header.bin != listed_in)? {
        mail::Bin::Trash => ("trash", t!("reading-message-deleted")),
        mail::Bin::Spam => ("ban", t!("reading-message-in-spam")),
    })
}

/// A message shown among the others although it is elsewhere (in Trash or Spam, where
/// the conversation is listed outside them): a chip saying so, as its banner does.
fn bin_chip(t: &Theme, header: &crate::data::Header, listed_in: Option<mail::Bin>) -> Option<Div> {
    let (name, word) = bin_word(header, listed_in)?;
    Some(
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(4.))
            .px(dp(6.))
            .h(dp(18.))
            .rounded(dp(5.))
            .bg(t.text3.opacity(0.14))
            .child(icon(name, 11., t.text3))
            .child(mono(word, t.text3)),
    )
}

/// How many details chips go on each line, given their widths (without a copy button) and
/// the line's room: each line keeps room for one copy button to open (`COPY_ROOM`), and
/// has at least one chip.
fn chip_lines(widths: &[f32], room: f32) -> Vec<usize> {
    let mut lines = Vec::new();
    let (mut count, mut used) = (0, 0.);
    for &width in widths {
        let next = if count == 0 {
            width
        } else {
            used + CHIP_GAP + width
        };
        if count > 0 && next + COPY_ROOM > room {
            lines.push(count);
            (count, used) = (1, width);
        } else {
            (count, used) = (count + 1, next);
        }
    }
    if count > 0 {
        lines.push(count);
    }
    lines
}

/// The least of an address a details chip shows beside a name (a few characters and "…"),
/// and the gap between the two (design points).
const CHIP_MIN_ADDRESS: f32 = 40.;
const CHIP_NAME_GAP: f32 = 6.;

/// The room a details chip's address gets beside a name `name` wide on a line `room` wide,
/// for an address `address` wide; `None` where the name must show alone.
fn chip_split(room: f32, name: f32, address: f32) -> Option<f32> {
    let rest = room - name - CHIP_NAME_GAP;
    (rest >= address.min(CHIP_MIN_ADDRESS)).then_some(rest)
}

/// How much a details chip grows for its copy button: its space and the icon.
const COPY_ROOM: f32 = COPY_GAP + 12.;

/// How long a details chip takes to make room for its copy button (seconds).
const COPY_TIME: f32 = 0.15;

/// How long a message takes to open or fold (seconds).
pub(super) const FOLD_TIME: f32 = 0.28;

/// A foldable message's arrow, after its time: down when folded, turned up (by `turn`, 0
/// to 1) as it opens.
pub(super) fn fold_arrow(turn: f32, color: Hsla) -> gpui::Svg {
    icon("down", 14., color).with_transformation(Transformation::rotate(gpui::radians(
        turn * std::f32::consts::PI,
    )))
}

/// Slow out, slow in (cubic): no jump at the start, none at the end.
pub(super) fn ease_in_out(t: f32) -> f32 {
    if t < 0.5 {
        4. * t * t * t
    } else {
        1. - (-2. * t + 2.).powi(3) / 2.
    }
}

/// A message header's first line (avatar, name, buttons, time), as tall as the avatar: as
/// a folded message's line is.
const HEADER_LINE: f32 = 28.;

/// The space over and under a folded message's line.
const FOLD_LINE_PAD: f32 = 12.;

/// The original view's gap between the parts of a conversation.
const ORIGINAL_GAP: f32 = 12.;

/// Under a thread's latest message, open in the stack of folded ones.
const LATEST_PAD: f32 = 14.;

/// The paperclip (and calendar) beside a message's time.
const MESSAGE_CLIP: f32 = 12.;

/// What is attached to a message: the files its attachment cards show, the list's rule (an
/// image in the body is not one), an invitation's calendar apart from the others.
fn attached(header: &crate::data::Header) -> Attached {
    let calendars = header
        .attachments
        .iter()
        .map(|a| is_calendar(&a.name, &a.mime));
    let (mut invite, mut files) = (false, false);
    for calendar in calendars {
        invite |= calendar;
        files |= !calendar;
    }
    Attached { invite, files }
}

/// The calendar and paperclip beside the time of a message with an invitation or files,
/// folded or open: the list's glyphs, at the size of the line's other small marks.
fn message_clip(color: Hsla, what: Attached) -> impl IntoElement {
    div()
        .id("message-files")
        .flex()
        .flex_none()
        .items_center()
        .gap(dp(ATTACHED_GAP))
        .when(what.invite, |d| {
            d.child(icon("calendar", MESSAGE_CLIP, color))
        })
        .when(what.files, |d| d.child(icon("clip", MESSAGE_CLIP, color)))
}

/// Where a message's attachments start: under its email, in line with the email's text
/// (the column's edge, where the email's page padding ends), else in line with the
/// reader's text, past the sender's avatar. Under an email they are as far below it as its
/// text is from its sides: `email_frame` is given `gap - ORIGINAL_SIDE` under it for that.
pub(super) fn attachments_indent(under_email: bool) -> f32 {
    if under_email { 0. } else { 40. }
}

/// The blank edge inside a 16pt icon (Lucide draws in 2 of its 24 units from each side).
const GLYPH_INSET: f32 = 16. * 2. / 24.;

/// A divider in a toolbar, with as much room on each side as Compose has from the list's
/// line (LIST_RIGHT), counted to the glyphs: `before` and `after` are the inner padding of
/// the buttons beside it, and the toolbar's 2pt gap is on both sides too.
/// Where a message's email shows in the conversation: room as tall as the email, which
/// places its web view each frame inside what of the pane is on screen. The email takes
/// the pane's whole width, as in its own formatting it was made to, past the column's
/// `side` padding (its page has padding of its own). `lead` moves it a frame ahead while a
/// panel slides (`pane_lead`); under it is the page's own background, while it loads.
///
/// `gaps` are the space the column leaves over and under it: the email takes it, so the
/// room around its text is its page's padding, as at its sides, and over it a line across
/// the pane, as far under the header as the header is under the line over it.
///
/// `below` is where a message over it is opening or folding (`FoldLead`): an email under
/// it moves with it a frame ahead, as for `lead`, so it does not shake.
///
/// `line`: the line over it (not over a message's quoted history, under its toggle).
#[allow(clippy::too_many_arguments)]
pub(super) fn email_frame(
    slot: std::rc::Rc<crate::mail_views::Slot>,
    side: f32,
    gaps: (f32, f32),
    lead: f32,
    below: Option<FoldLead>,
    darkened: bool,
    moving: bool,
    line: bool,
    t: &Theme,
) -> Div {
    // How far the pane is still to slide by the next frame, measured in design points: in
    // window points, as the view and `px` take it.
    let lead = f32::from(crate::ui::to_screen(lead));
    // While it opens, the web view keeps its full height and only that much shows.
    let (height, opening) = slot.shown_height();
    let full = slot.height();
    // Its picture, under the web view. While the conversation moves (a message opening
    // or folding), the web view steps aside and the picture moves with the app's own
    // drawing, in step: the web view reaches the screen sooner than the app's frames, so
    // it would run ahead of them. Only then is it drawn.
    let picture = slot.snapshot();
    // Last time's picture of it, at launch, until it has loaded (`FirstLook`).
    let first = slot.first_look();
    let has_first = first.is_some();
    // Just shown: last time's picture under it until its first paint.
    let under = slot.first_under();
    let has_under = under.is_some();
    // Clear over last time's picture until it has painted its page.
    let hold = slot.hold_view();
    // A picture let go is given back at the next frame: one comes, idle or not.
    let letting_go = slot.letting_go();
    let under = under.filter(|_| hold);
    // Last time's picture is under the web view, in place from the start: the view is
    // clear until its page paints over it, the same email at the same size.
    let stand_in = !has_first && moving && picture.is_some();
    let frame = div()
        .ml(dp(-side))
        .mr(dp(-side))
        .mt(dp(FOLD_LINE_PAD - gaps.0))
        .mb(dp(-gaps.1))
        .when(line, |d| d.border_t_1().border_color(t.border));
    // Its page never drew, or its process kept going: said so, with a way to try again,
    // rather than a blank. Only then; while it loads, the reader's line says so.
    if slot.failed() {
        let id = slot.id() as usize;
        return frame.child(
            div()
                .flex()
                .items_center()
                .gap(dp(12.))
                .px(dp(side))
                .py(dp(ORIGINAL_GAP + gaps.1.max(0.)))
                .text_color(t.text3)
                .child(t!("reading-show-failed"))
                .child(
                    button(t, ButtonKind::Secondary, &t!("reading-try-again"), None)
                        .id(("email-retry", id))
                        .press_soft()
                        .on_click(move |_, _, _| slot.retry()),
                ),
        );
    }
    div()
        .ml(dp(-side))
        .mr(dp(-side))
        // Under its header, as much room as over it (a folded line's), then a line across
        // the pane; the email's page puts its own padding between the line and its text.
        .mt(dp(FOLD_LINE_PAD - gaps.0))
        .mb(dp(-gaps.1))
        .when(line, |d| d.border_t_1().border_color(t.border))
        .child(
            div()
                .relative()
                .w_full()
                .h(px(height))
                .overflow_hidden()
                .bg(if darkened || height <= 0. {
                    t.surface
                } else {
                    gpui::white()
                })
                .children(under.map(|(picture, shown)| {
                    div()
                        .absolute()
                        .top_0()
                        .left(px(lead))
                        .right_0()
                        .child(gpui::img(picture).w_full().h(px(shown)))
                }))
                .children(first.map(|(picture, shown)| {
                    div()
                        .absolute()
                        .top_0()
                        .left(px(lead))
                        .right_0()
                        .child(gpui::img(picture).w_full().h(px(shown)))
                }))
                // Drawn only while it stands in: kept on the GPU otherwise, for nothing.
                .children(picture.filter(|_| stand_in && !has_first).map(|picture| {
                    gpui::img(picture)
                        .absolute()
                        .top_0()
                        .left_0()
                        .w_full()
                        .h(px(full))
                }))
                .child({
                    // A view the app draws (Linux's WPE): drawn at the end of the frame, its
                    // input through the place it is given here.
                    #[cfg(target_os = "linux")]
                    let (view, drawn) = (slot.view.clone(), slot.view.clone());
                    let place = move |bounds: gpui::Bounds<gpui::Pixels>, window: &mut Window| {
                        // Its window's scale, which follows the monitor it is on.
                        slot.view.set_scale(window.scale_factor());
                        if slot.measure_again() {
                            window.request_animation_frame();
                        }
                        if opening || has_under || letting_go {
                            window.request_animation_frame();
                        }
                        // Its picture is drawn from this frame; the view steps aside
                        // from the next (`Slot::stand_in`), which is asked for.
                        let aside = slot.stand_in(stand_in);
                        if stand_in && !aside {
                            window.request_animation_frame();
                        }
                        if aside {
                            // Out of sight while its picture stands in for it.
                            let none = (
                                f32::from(bounds.origin.x),
                                f32::from(bounds.origin.y),
                                0.,
                                0.,
                            );
                            slot.place(
                                (
                                    f32::from(bounds.origin.x) + lead,
                                    f32::from(bounds.origin.y),
                                    f32::from(bounds.size.width) - lead,
                                    full,
                                ),
                                none,
                            );
                            return;
                        }
                        // Under a message opening or folding: where the next frame has it.
                        let ahead = below
                            .as_ref()
                            .and_then(|b| b.get())
                            .filter(|(bottom, _)| f32::from(bounds.origin.y) >= bottom - 1.)
                            .map_or(0., |(_, dy)| dy);
                        let bounds = gpui::Bounds {
                            origin: gpui::point(bounds.origin.x, bounds.origin.y + px(ahead)),
                            size: bounds.size,
                        };
                        // What of the pane is on screen, and of the email has opened.
                        let clip = window.content_mask().bounds.intersect(&bounds);
                        slot.place(
                            (
                                f32::from(bounds.origin.x) + lead,
                                f32::from(bounds.origin.y),
                                f32::from(bounds.size.width) - lead,
                                full,
                            ),
                            (
                                f32::from(clip.origin.x) + lead,
                                f32::from(clip.origin.y),
                                f32::from(clip.size.width) - lead,
                                f32::from(clip.size.height),
                            ),
                        );
                    };
                    gpui::canvas(
                        move |bounds, window, _cx| {
                            place(bounds, window);
                            #[cfg(target_os = "linux")]
                            return view.prepaint(bounds, window, _cx);
                        },
                        move |_, _hitbox, _window, _cx| {
                            #[cfg(target_os = "linux")]
                            drawn.paint(_hitbox, _window, _cx);
                        },
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                }),
        )
}

/// The bar along the top of the reading pane: as tall as the list's header, with a line
/// along its bottom, and like the window's title bar to drag or double-click.
pub(super) fn toolbar(t: &Theme) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(dp(2.))
        // Nothing to clear: the window controls leave with the sidebar. The first and last
        // icons' glyphs sit as far from the edges as Compose does from the list's line
        // (LIST_RIGHT), past their buttons' own 7pt.
        .pl(dp(LIST_RIGHT - 7.))
        // Clear of the close button where the app draws the window's frame (`csd`).
        .pr(dp(LIST_RIGHT - 7. + crate::csd::reserve()))
        .h(dp(crate::ui::top_bar()))
        .border_b_1()
        .border_color(t.border)
        .on_mouse_down(MouseButton::Left, drag_or_zoom)
        .on_mouse_down(MouseButton::Right, |event, window, _| {
            crate::csd::title_menu(event, window)
        })
}

pub(super) fn toolbar_rule(t: &Theme, before: f32, after: f32) -> Div {
    div()
        .flex_none()
        .w(dp(1.))
        .h(dp(16.))
        .ml(dp(LIST_RIGHT - before - 2. - GLYPH_INSET))
        .mr(dp(LIST_RIGHT - after - 2. - GLYPH_INSET))
        .bg(t.border_strong)
}

/// The text, cut with "…" so that it fits `room` (12 pt, `meta`'s size).
fn fit_meta(text: &str, room: f32, cx: &App) -> String {
    fit_text(text, 12., room, cx)
}

/// The text at `size`, cut with "…" so that it fits `room`. GPUI's own truncation lays
/// the text out before its box has a width and crops it, without the "…".
fn fit_text(text: &str, size: f32, room: f32, cx: &App) -> String {
    fit_text_in(text, size, FontWeight::NORMAL, room, cx)
}

/// As `fit_text`, in `weight`.
fn fit_text_in(text: &str, size: f32, weight: FontWeight, room: f32, cx: &App) -> String {
    let width = |s: &str| text_width_in(s, size, crate::theme::SANS, weight, cx);
    if width(text) <= room {
        return text.to_string();
    }
    let mut cut: Vec<char> = text.chars().collect();
    while !cut.is_empty() {
        cut.pop();
        let shown = format!("{}…", cut.iter().collect::<String>().trim_end());
        if width(&shown) <= room {
            return shown;
        }
    }
    "…".to_string()
}

/// How wide the reading toolbar is with its actions' words (Done, Snooze, Reply) and the
/// previous and next arrows: a pane narrower than this drops them, so the last icon keeps
/// its distance from the edge. The words are measured (in the regular face, a little more
/// for their medium weight); the rest is the toolbar's fixed parts, as `reading` lays them
/// out: its padding, the icons, the two lines and the 2pt gaps between them.
fn worded_toolbar(draft: bool, cx: &App) -> f32 {
    let word = |label: &str| worded_action(label, cx);
    // The list button, Done, Delete and Snooze as words, the five icons on the right, the
    // arrows, the two lines and the space that pushes the right icons over (14 in all).
    let mut width = 2. * (LIST_RIGHT - 7.)
        + 30.
        + rule(7., 9.)
        + word(&t!("reading-done"))
        + word(&t!("reading-delete"))
        + word(&t!("reading-snooze"))
        + 5. * 30.
        + rule(7., 7.)
        + 2. * 30.
        + 13. * 2.;
    if draft {
        // Edit draft between its two spaces (`reading`), in its semibold 13pt.
        let button = button_width(&t!("reading-edit-draft"), cx);
        let after = 7. + GLYPH_INSET + 6. - (LIST_RIGHT - 7. - 2. - GLYPH_INSET);
        width += 6. + button + after + 3. * 2.;
    }
    width
}

/// How wide a `toolbar_rule` is, with its room on either side.
fn rule(before: f32, after: f32) -> f32 {
    1. + (LIST_RIGHT - before - 2. - GLYPH_INSET) + (LIST_RIGHT - after - 2. - GLYPH_INSET)
}

/// How wide the toolbar for several picked threads is with Done, Delete and Snooze as words, and
/// `extra` (how many are picked, Select all) before the space that pushes the icons over:
/// a pane narrower than this drops the words.
pub(super) fn worded_bulk(extra: f32, cx: &App) -> f32 {
    2. * (LIST_RIGHT - 7.)
        + 30.
        + rule(7., 9.)
        + worded_action(&t!("reading-done"), cx)
        + worded_action(&t!("reading-delete"), cx)
        + worded_action(&t!("reading-snooze"), cx)
        + extra
        + 5. * 30.
        + 12. * 2.
}

/// How wide an `action_button` is with its word: its padding, icon and gap, and the word
/// (measured in the regular face, a little more for its medium weight).
pub(super) fn worded_action(label: &str, cx: &App) -> f32 {
    9. + 16. + 6. + text_width(label, 13.5, crate::theme::SANS, cx) * 1.05 + 9.
}

/// How wide a `button` is with `label`: its padding and border, and the label in its
/// semibold 13pt (measured in the regular face, a little more for the weight).
pub(super) fn button_width(label: &str, cx: &App) -> f32 {
    14. + text_width(label, 13., crate::theme::SANS, cx) * 1.07 + 14. + 2.
}

/// A toolbar action as an icon and a word (Done, Snooze, Reply, Forward); just the icon
/// where the pane is narrow. Also drawn, dimmed, on the loading screen.
pub(super) fn action_button(t: &Theme, name: &str, label: &str, worded: bool) -> Div {
    let hover = t.hover;
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(dp(6.))
        .h(dp(30.))
        .px(dp(if worded { 9. } else { 7. }))
        .rounded(dp(8.))
        .cursor_pointer()
        .own_press()
        .text_color(t.text2)
        .hover(move |s| s.bg(hover))
        .child(icon(name, 16., t.text2))
        .when(worded, |d| {
            d.child(
                div()
                    .text_size(dp(13.5))
                    .font_weight(FontWeight::MEDIUM)
                    .child(label.to_string()),
            )
        })
}

/// A message fetched with nothing in it (an empty draft): said so, rather than a blank.
fn no_content(m: &Mail) -> bool {
    m.loaded
        && m.body.is_empty()
        && m.html
            .as_deref()
            .is_none_or(|html| nimbra_core::rich::from_html(html).is_empty())
}

/// A draft's own blocks: those before the quote of the message it answers or forwards,
/// found as core's `mail::split_quote` finds it in a draft's text (crate-private there, so
/// its rule is repeated here, by block): a line starting with ">", an "On …, … wrote:"
/// line, a forwarded message's or an "Original Message" line. An attribution without the
/// "On " ("Ana wrote:", as the composer writes it when the date is unknown) counts when
/// quoted text follows it. Gmail's own quote block never reaches the blocks (`rich`). With
/// no quote recognised, every block is kept.
pub(super) fn own_part(blocks: &[Block]) -> &[Block] {
    let cut = blocks.iter().enumerate().position(|(i, block)| {
        let line = block.text.lines().next().unwrap_or("").trim();
        block.quote == 0
            && (line.starts_with('>')
                || (line.ends_with("wrote:")
                    && (line.starts_with("On ")
                        || blocks.get(i + 1).is_some_and(|next| next.quote > 0)))
                || line.contains("Forwarded message")
                || line.starts_with("-----Original Message"))
    });
    &blocks[..cut.unwrap_or(blocks.len())]
}

fn no_content_line(t: &Theme) -> Div {
    div().text_color(t.text3).child(t!("reading-no-content"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unsubscribe_message_keeps_the_lists_text_when_the_editor_cannot_start() {
        use crate::app::app_tests::signed_in;
        let mut app = gpui::TestAppContext::single();
        let fake = nimbra_core::testing::Fake::new("me@example.com");
        let (_one, nimbra, cx) = signed_in(&mut app, fake);
        // The first message of the run, where the rich editor can't start (as in the tests,
        // or on Linux without WPE WebKit): it is written in the plain fields.
        let link = "mailto:leave@list.example?subject=unsubscribe&body=Remove%20me";
        nimbra.update(cx, |nimbra, cx| nimbra.unsubscribe(link, None, None, cx));
        cx.run_until_parked();
        let typed = nimbra.update(cx, |nimbra, cx| {
            let composer = nimbra.compose.as_ref().expect("a message to the list");
            (composer.rich, composer.typed(cx))
        });
        assert_eq!(typed, (false, "Remove me".to_string()));
    }

    fn from(address: &str, authenticity: mail::Authenticity) -> Header {
        Header {
            from: mail::Person {
                address: address.into(),
                ..Default::default()
            },
            authenticity,
            ..Default::default()
        }
    }

    #[test]
    fn a_listed_sender_loads_images_only_when_dmarc_passed() {
        use mail::Authenticity::{Fail, Pass, Unknown};
        let list = vec!["news@shop.com".to_string(), "work.org".to_string()];
        assert!(sender_trusted(&list, &from("News@Shop.com", Pass), false));
        assert!(sender_trusted(&list, &from("a@mail.work.org", Pass), false));
        // A forged or unchecked From never loads them because of the list.
        assert!(!sender_trusted(&list, &from("news@shop.com", Fail), false));
        // Mail nothing could be told of counts by its address.
        assert!(sender_trusted(
            &list,
            &from("news@shop.com", Unknown),
            false
        ));
        assert!(!sender_trusted(&list, &from("deals@shop.com", Pass), false));
        assert!(!sender_trusted(&[], &from("news@shop.com", Pass), false));
        // The account's own copy follows Load remote images alone.
        let mut own = from("news@shop.com", Pass);
        own.own_copy = true;
        assert!(!sender_trusted(&list, &own, false));
        assert!(!sender_trusted(&list, &from("news@shop.com", Pass), true));
    }

    #[test]
    fn a_calendar_invitation_is_known_by_its_name_or_its_type() {
        assert!(is_calendar("invite.ics", "application/octet-stream"));
        assert!(is_calendar("Meeting.ICS", ""));
        assert!(is_calendar("invite", "text/calendar"));
        assert!(is_calendar("invite", "TEXT/CALENDAR"));
        assert!(!is_calendar("notes.txt", "text/plain"));
        assert!(!is_calendar("report.pdf", "application/pdf"));
    }

    #[test]
    fn only_a_pdf_or_an_image_is_viewable_and_always_by_its_extension() {
        let shown = |name, mime| viewable(name, mime);
        assert_eq!(shown("report.pdf", "").as_deref(), Some("report.pdf"));
        assert_eq!(
            shown("Scan.JPG", "application/octet-stream").as_deref(),
            Some("Scan.JPG")
        );
        assert_eq!(shown("scan", "image/PNG").as_deref(), Some("scan.png"));
        // What the sender calls it never opens it as what it is.
        assert_eq!(
            shown("invoice.pdf.exe", "application/pdf").as_deref(),
            Some("invoice.pdf.exe.pdf")
        );
        assert_eq!(shown("invoice.pdf.exe", "application/octet-stream"), None);
        assert_eq!(shown("logo.svg", "image/svg+xml"), None);
        assert_eq!(shown("page.html", "text/html"), None);
        assert_eq!(shown("invite.ics", "text/calendar"), None);
        assert_eq!(shown("invite.ics", "application/pdf"), None);
        // Decided on the name it is saved under: one cut to fit, or bare, is no PDF by its
        // name any more, and is one again only when it is sent as one.
        let long = format!("{}.pdf", "x".repeat(130));
        assert_eq!(viewable(&long, "application/octet-stream"), None);
        assert!(viewable(&long, "application/pdf").is_some_and(|n| n.ends_with(".pdf")));
        assert_eq!(shown(".pdf", "application/octet-stream"), None);
    }

    #[test]
    fn a_file_is_opened_only_when_its_bytes_are_what_its_name_says() {
        let heic = b"\0\0\0\x18ftypheic\0\0\0\0";
        for (name, bytes) in [
            ("a.pdf", &b"%PDF-1.7\n"[..]),
            ("a.PNG", &b"\x89PNG\r\n\x1a\n\0"[..]),
            ("a.jpg", &[0xFF, 0xD8, 0xFF, 0xE0][..]),
            ("a.jpeg", &[0xFF, 0xD8, 0xFF, 0xE1][..]),
            ("a.gif", &b"GIF89a"[..]),
            ("a.webp", &b"RIFF\0\0\0\0WEBPVP8 "[..]),
            ("a.bmp", &b"BM\0\0"[..]),
            ("a.tiff", &b"MM\0*"[..]),
            ("a.tif", &b"II*\0"[..]),
            ("a.heic", &heic[..]),
            ("a.heif", &b"\0\0\0\x18ftypmif1\0\0\0\0"[..]),
        ] {
            assert!(is_what_it_says(name, bytes), "{name}");
        }
        for (name, bytes) in [
            // Something else sent as a PDF or an image: a document, a script, a program.
            ("a.pdf", &b"PK\x03\x04"[..]),
            ("a.pdf", &b"#!/bin/sh\n"[..]),
            ("a.png", &b"MZ\x90\0"[..]),
            ("a.pdf", &b" %PDF-1.7"[..]),
            ("a.webp", &b"RIFF\0\0\0\0WAVE"[..]),
            ("a.heic", &b"\0\0\0\x18ftypisom\0\0\0\0"[..]),
            ("a.pdf", &b""[..]),
            ("a.ics", &b"BEGIN:VCALENDAR"[..]),
        ] {
            assert!(!is_what_it_says(name, bytes), "{name}");
        }
    }

    #[test]
    fn always_is_offered_unless_the_mail_failed_dmarc() {
        use mail::Authenticity::{Fail, Pass, Unknown};
        let offer = |address: &str, authenticity, own| match always_offer(
            &from(address, authenticity),
            own,
        ) {
            Some(Offer::Always {
                address,
                domain,
                verified,
            }) => Some((address, domain, verified)),
            Some(Offer::Failed) => Some(("failed".into(), None, false)),
            None => None,
        };
        assert_eq!(
            offer("News@Mail.Shop.com", Pass, false),
            Some((
                "news@mail.shop.com".into(),
                Some("mail.shop.com".into()),
                true
            ))
        );
        // A personal mail provider's domain is never offered: only the address.
        assert_eq!(
            offer("Someone@Gmail.com", Pass, false),
            Some(("someone@gmail.com".into(), None, true))
        );
        // Nothing could be told: the address alone, said to be unverified.
        assert_eq!(
            offer("news@shop.com", Unknown, false),
            Some(("news@shop.com".into(), None, false))
        );
        // Failed: no buttons, and the strip says why.
        assert_eq!(
            offer("news@shop.com", Fail, false),
            Some(("failed".into(), None, false))
        );
        assert_eq!(offer("news@shop.com", Pass, true), None);
        assert_eq!(offer("not an address", Pass, false), None);
        let mut own = from("me@shop.com", Pass);
        own.own_copy = true;
        assert!(always_offer(&own, false).is_none());
    }

    #[test]
    fn the_strip_speaks_for_the_newest_message_whose_images_wait() {
        let mut m = crate::data::inbox().remove(0);
        let image = || Block {
            kind: Kind::Image {
                src: "https://shop.com/logo.png".into(),
                alt: String::new(),
                width: None,
                height: None,
            },
            quote: 0,
            text: String::new(),
            spans: Vec::new(),
        };
        m.body.clear();
        for e in m.earlier.iter_mut() {
            e.blocks.clear();
        }
        assert!(first_held(&m, |_| false).is_none());
        m.earlier[0].header = from("news@shop.com", mail::Authenticity::Pass);
        m.earlier[0].blocks.push(image());
        m.earlier[1].header = from("deals@other.com", mail::Authenticity::Pass);
        m.earlier[1].blocks.push(image());
        let held = |trusted: &'static str| {
            first_held(&m, |h| h.from.address == trusted).map(|h| h.from.address.clone())
        };
        assert_eq!(held("nobody").as_deref(), Some("news@shop.com"));
        // Its sender's load by themselves: the next one waiting is the one asked about.
        assert_eq!(held("news@shop.com").as_deref(), Some("deals@other.com"));
    }

    #[test]
    fn a_link_shows_its_real_host() {
        let parts = link_parts;
        let s = |a: &str, b: &str, c: &str| (a.to_string(), b.to_string(), c.to_string());
        assert_eq!(
            parts("https://example.com/a?b=1#c"),
            s("https://", "example.com", "/a?b=1#c")
        );
        assert_eq!(
            parts("https://example.com/"),
            s("https://", "example.com", "")
        );
        assert_eq!(
            parts("http://example.com:8080/x"),
            s("http://", "example.com:8080", "/x")
        );
        // A name before an @ is not the host.
        assert_eq!(
            parts("https://bank.example@evil.test/login"),
            s("https://bank.example@", "evil.test", "/login")
        );
        // A look-alike host shows as the letters it really is.
        assert_eq!(parts("https://аpple.com/").1, "xn--pple-43d.com");
        assert_eq!(
            parts("mailto:a@b.co?subject=hi"),
            s("mailto:", "a@b.co", "?subject=hi")
        );
        assert_eq!(parts("not a link"), s("", "", "not a link"));
    }

    #[test]
    fn a_short_message_is_shown_whole() {
        let blocks = rich::from_text(vec!["Hi.".into(), "See you then.".into()]);
        assert!(shown_start(&blocks).is_none());
        let exactly = rich::from_text(vec!["a".repeat(SHOWN_CHARS)]);
        assert!(shown_start(&exactly).is_none());
    }

    #[test]
    fn a_long_log_shows_its_start_up_to_a_whole_line() {
        // One paragraph of many lines, as a server's log is: cut at a line's end.
        let line = format!("{}\n", "x".repeat(99));
        let log = line.repeat(SHOWN_CHARS / 100 + 50);
        let blocks = rich::from_text(vec!["Report:".into(), log.trim_end().to_string()]);
        let start = shown_start(&blocks).unwrap();
        assert_eq!(start.len(), 2);
        assert_eq!(start[0], blocks[0]);
        let kept = &start[1].text;
        assert!(blocks[1].text.starts_with(kept.as_str()));
        assert!(kept.ends_with('x'));
        assert!("Report:".len() + kept.len() <= SHOWN_CHARS);
        assert!(kept.len() > SHOWN_CHARS - 200);
    }

    #[test]
    fn a_long_message_of_many_paragraphs_stops_before_the_one_past_the_room() {
        let paragraph = "y".repeat(999);
        let blocks = rich::from_text(vec![paragraph; SHOWN_CHARS / 999 + 10]);
        let start = shown_start(&blocks).unwrap();
        assert!(start.len() < blocks.len());
        assert!(start.iter().map(|b| b.text.len()).sum::<usize>() <= SHOWN_CHARS);
        // A link cut by the end of what is shown is left out, not cut short.
        let text = format!("{} https://example.com/a", "z".repeat(SHOWN_CHARS - 10));
        let start = shown_start(&rich::from_text(vec![text])).unwrap();
        assert!(start[0].spans.is_empty());
    }

    #[test]
    // `listed_in` is the inner mail's, through `DerefMut`: no initializer reaches it.
    #[allow(clippy::field_reassign_with_default)]
    fn a_conversation_says_what_it_sets_aside() {
        use crate::data::{Earlier, Header};
        use mail::Bin;
        let with = |listed_in: Option<Bin>, bins: &[Option<Bin>]| {
            let mut mail = Mail::default();
            mail.listed_in = listed_in;
            mail.aside = bins
                .iter()
                .map(|bin| Earlier {
                    header: Header {
                        bin: *bin,
                        ..Header::default()
                    },
                    ..Earlier::default()
                })
                .collect::<Vec<_>>()
                .into();
            aside_line(&mail)
        };
        assert_eq!(with(None, &[]), None);
        assert_eq!(
            with(None, &[Some(Bin::Trash)]).unwrap(),
            "1 deleted message"
        );
        assert_eq!(
            with(None, &[Some(Bin::Spam), Some(Bin::Spam)]).unwrap(),
            "2 messages in Spam"
        );
        assert_eq!(
            with(None, &[Some(Bin::Spam), Some(Bin::Trash)]).unwrap(),
            "2 messages in Trash or Spam"
        );
        assert_eq!(
            with(Some(Bin::Trash), &[None]).unwrap(),
            "1 message not in Trash"
        );
        assert_eq!(
            with(Some(Bin::Spam), &[None, None]).unwrap(),
            "2 messages not in Spam"
        );
    }

    fn own_texts(blocks: &[Block]) -> Vec<&str> {
        own_part(blocks).iter().map(|b| b.text.as_str()).collect()
    }

    #[test]
    fn a_draft_saved_here_shows_what_was_written_not_its_quote() {
        let html = nimbra_core::composing::message_html(
            "Sounds good, see you then.",
            Some("Luan"),
            Some(
                "On Fri, 27 Nov 2026 at 11:54, Kristina Gjokaj <kristina@example.com> wrote:\n\
                 > Lunch on Friday?\n> --\n> Kristina",
            ),
        );
        let blocks = rich::from_html(&html);
        // The signature on the line under the text, as the HTML shows it (a `<br>`, then
        // its `<div>`), not a paragraph of its own.
        assert_eq!(own_texts(&blocks), ["Sounds good, see you then.\nLuan"]);
        // Without a date the attribution has no "On ": the quote under it gives it away.
        let html =
            nimbra_core::composing::message_html("Yes.", None, Some("Kristina wrote:\n> Lunch?"));
        assert_eq!(own_texts(&rich::from_html(&html)), ["Yes."]);
    }

    #[test]
    fn gmail_s_quote_block_and_its_attribution_are_left_out() {
        let html = "<div dir=\"ltr\">Thanks!</div><br><div class=\"gmail_quote gmail_quote_container\">\
                    <div dir=\"ltr\" class=\"gmail_attr\">On Fri, 27 Nov 2026 at 11:54, Kristina \
                    &lt;kristina@example.com&gt; wrote:<br></div><blockquote class=\"gmail_quote\">\
                    Lunch?<br>-- <br>Kristina</blockquote></div>";
        assert_eq!(own_texts(&rich::from_html(html)), ["Thanks!"]);
    }

    #[test]
    fn a_plain_text_draft_stops_at_its_quote() {
        let blocks = rich::from_text(vec![
            "Hi Ana,".into(),
            "See below.".into(),
            "On Tue, Ana wrote:".into(),
            "> old\n> text".into(),
        ]);
        assert_eq!(own_texts(&blocks), ["Hi Ana,", "See below."]);
        let blocks = rich::from_text(vec!["Have a look.".into(), "> quoted".into()]);
        assert_eq!(own_texts(&blocks), ["Have a look."]);
        let blocks = rich::from_text(vec![
            "FYI".into(),
            "---------- Forwarded message ---------\nFrom: Stripe".into(),
            "Your payment failed.".into(),
        ]);
        assert_eq!(own_texts(&blocks), ["FYI"]);
        let blocks = rich::from_text(vec![
            "Noted.".into(),
            "-----Original Message-----\nFrom: Ben".into(),
        ]);
        assert_eq!(own_texts(&blocks), ["Noted."]);
    }

    #[test]
    fn a_draft_without_a_quote_is_shown_whole() {
        let blocks = rich::from_html(
            "<p>Notes</p><blockquote>A quote I wrote myself</blockquote><p>Ana wrote: nothing yet</p>",
        );
        assert_eq!(own_part(&blocks).len(), blocks.len());
        let blocks = rich::from_text(vec!["Just this.".into()]);
        assert_eq!(own_texts(&blocks), ["Just this."]);
        assert!(own_part(&[]).is_empty());
    }

    #[test]
    fn the_sample_draft_shows_only_what_was_written() {
        let draft = crate::data::inbox()
            .into_iter()
            .find(Mail::is_sample_draft)
            .expect("a sample draft");
        assert!(draft.header.own_copy);
        assert!(draft.body.iter().any(|b| b.text.ends_with("wrote:")));
        assert_eq!(
            own_texts(&draft.body),
            ["Thanks Daniel, I will countersign this afternoon.\n\nLuan"]
        );
    }

    #[test]
    fn a_details_chip_drops_the_address_before_it_cuts_the_name() {
        // Both fit: the address gets the rest of the line.
        assert_eq!(chip_split(200., 100., 80.), Some(94.));
        // A long address is cut, down to a few characters.
        assert_eq!(chip_split(150., 100., 200.), Some(44.));
        // A short address that fits whole is kept, even under that.
        assert_eq!(chip_split(140., 100., 30.), Some(34.));
        // No room for even that: the name alone, which the caller cuts to the line.
        assert_eq!(chip_split(140., 100., 200.), None);
        assert_eq!(chip_split(160., 165., 200.), None);
    }

    #[test]
    fn chip_lines_keep_room_for_a_copy_button() {
        // 100 + 2 + 100 + the button's 18 fits 220, not 219.
        assert_eq!(chip_lines(&[100., 100.], 220.), [2]);
        assert_eq!(chip_lines(&[100., 100.], 219.), [1, 1]);
        assert_eq!(chip_lines(&[50., 50., 50., 50.], 160.), [2, 2]);
        // One wider than the room still gets a line of its own.
        assert_eq!(chip_lines(&[500., 10.], 100.), [1, 1]);
        assert!(chip_lines(&[], 100.).is_empty());
    }

    #[test]
    fn a_conversation_stacks_oldest_first_unless_newest_first() {
        // `earlier` is newest first: place 1 is the message before the latest.
        assert_eq!(stack_order(2, false), [2, 1, 0]);
        assert_eq!(stack_order(2, true), [0, 1, 2]);
        assert_eq!(stack_order(0, false), [0]);
        assert_eq!(stack_order(0, true), [0]);
    }

    #[test]
    fn a_long_conversation_hides_its_read_middle_until_shown() {
        let mut m = crate::data::inbox().remove(0);
        // Up to four messages, none is hidden.
        assert_eq!(hidden(&m, false), 0..0);
        m.earlier = m
            .earlier
            .iter()
            .cycle()
            .take(3)
            .cloned()
            .collect::<Vec<_>>()
            .into();
        assert_eq!(hidden(&m, false), 0..0);
        // Five or more: all but the oldest and the one before the latest.
        m.earlier = m
            .earlier
            .iter()
            .cycle()
            .take(6)
            .cloned()
            .collect::<Vec<_>>()
            .into();
        assert_eq!(hidden(&m, false), 1..5);
        assert_eq!(hidden(&m, true), 0..0);
        // Unread ones come open: those from the oldest of them on show.
        m.earlier[2].expanded = true;
        assert_eq!(hidden(&m, false), 3..5);
        m.earlier[3].expanded = true;
        assert_eq!(hidden(&m, false), 0..0);
    }

    #[test]
    fn a_window_s_own_copy_takes_the_messages_opened_there() {
        let mut m = crate::data::inbox().remove(0);
        let thread: ThreadKey = ("t1".into(), "a1".into());
        let other: ThreadKey = ("t2".into(), "a1".into());
        let opened = HashMap::from([
            ((thread.clone(), 1), true),
            ((other.clone(), 0), true),
            ((thread.clone(), 7), true),
        ]);
        reopen(&mut m, &thread, &opened);
        assert_eq!(
            m.earlier.iter().map(|e| e.expanded).collect::<Vec<_>>(),
            [false, true]
        );
        // Folded there again.
        let folded = HashMap::from([((thread.clone(), 1), false)]);
        reopen(&mut m, &thread, &folded);
        assert!(m.earlier.iter().all(|e| !e.expanded));
    }

    #[test]
    fn opening_starts_and_ends_gently() {
        assert_eq!(ease_in_out(0.), 0.);
        assert_eq!(ease_in_out(1.), 1.);
        assert!((ease_in_out(0.5) - 0.5).abs() < 1e-6);
        // Barely moving at either end, and always forward.
        assert!(ease_in_out(0.05) < 0.001 && ease_in_out(0.95) > 0.999);
        let steps: Vec<f32> = (0..=20).map(|i| ease_in_out(i as f32 / 20.)).collect();
        assert!(steps.windows(2).all(|w| w[1] >= w[0]));
    }
    #[cfg(unix)]
    use std::path::Path;
    use std::path::PathBuf;

    /// An empty folder of the test's own, removed when it ends.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new() -> Self {
            let mut id = [0u8; 8];
            getrandom::fill(&mut id).unwrap();
            let dir = std::env::temp_dir().join(format!("nimbra-test-{}", u64::from_le_bytes(id)));
            std::fs::create_dir(&dir).unwrap();
            Scratch(dir)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[cfg(unix)]
    fn mode(path: &Path) -> u32 {
        use std::os::unix::fs::PermissionsExt;
        std::fs::symlink_metadata(path)
            .unwrap()
            .permissions()
            .mode()
            & 0o777
    }

    #[test]
    fn an_attachment_looks_like_what_it_is() {
        let icon = |name: &str, mime: &str| file_look(name, mime).0;
        assert_eq!(file_look("Q4.PDF", ""), file_look("x", "application/pdf"));
        assert_eq!(
            file_look("Q4.pdf", "").1,
            (0xff7a7a, 0xd9363e),
            "PDFs are red"
        );
        assert_eq!(icon("photo.HEIC", ""), "image");
        assert_eq!(icon("Screen Recording.mov", ""), "film");
        assert_eq!(icon("budget.xlsx", ""), "sheet");
        assert_eq!(icon("deck.key", ""), "presentation");
        assert_eq!(icon("invite.ics", ""), "calendar");
        assert_eq!(icon("photos.zip", ""), "archive");
        // No extension: by its type, and otherwise the generic file.
        assert_eq!(icon("voice", "audio/mpeg"), "music");
        assert_eq!(icon("README", ""), "file");
    }

    #[test]
    fn save_new_writes_the_bytes_under_the_name() {
        let scratch = Scratch::new();
        let path = save_new(&scratch.0, "Plan.pdf", b"pdf").unwrap();
        assert_eq!(
            (path.file_name().unwrap(), std::fs::read(&path).unwrap()),
            ("Plan.pdf".as_ref(), b"pdf".to_vec())
        );
    }

    #[test]
    fn save_new_numbers_the_name_when_it_is_taken() {
        let scratch = Scratch::new();
        std::fs::write(scratch.0.join("Plan.pdf"), b"old").unwrap();
        let path = save_new(&scratch.0, "Plan.pdf", b"new").unwrap();
        assert_eq!(path, scratch.0.join("Plan 2.pdf"));
    }

    #[test]
    #[cfg(unix)]
    fn save_new_never_writes_through_a_dangling_link() {
        let scratch = Scratch::new();
        let target = scratch.0.join("elsewhere.plist");
        std::os::unix::fs::symlink(&target, scratch.0.join("report.pdf")).unwrap();
        save_new(&scratch.0, "report.pdf", b"payload").unwrap();
        assert!(!target.exists());
    }

    #[test]
    #[cfg(unix)]
    fn save_new_skips_a_dangling_link_for_the_next_name() {
        let scratch = Scratch::new();
        std::os::unix::fs::symlink(scratch.0.join("gone"), scratch.0.join("report.pdf")).unwrap();
        let path = save_new(&scratch.0, "report.pdf", b"payload").unwrap();
        assert_eq!(path, scratch.0.join("report 2.pdf"));
    }

    #[test]
    #[cfg(unix)]
    fn save_new_makes_the_file_private() {
        let scratch = Scratch::new();
        let path = save_new(&scratch.0, "a.txt", b"x").unwrap();
        assert_eq!(mode(&path), 0o600);
    }

    #[test]
    #[cfg(unix)]
    fn preview_folders_are_private() {
        let scratch = Scratch::new();
        let root = scratch.0.join("previews");
        let dir = private_folder_in(&root).unwrap();
        assert_eq!((mode(&root), mode(&dir)), (0o700, 0o700));
    }

    #[test]
    #[cfg(unix)]
    fn an_existing_preview_root_is_made_private() {
        use std::os::unix::fs::PermissionsExt;
        let scratch = Scratch::new();
        let root = scratch.0.join("previews");
        std::fs::create_dir(&root).unwrap();
        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o755)).unwrap();
        private_folder_in(&root).unwrap();
        assert_eq!(mode(&root), 0o700);
    }

    #[test]
    fn signing_out_forgets_that_accounts_previews_only() {
        let scratch = Scratch::new();
        let root = scratch.0.join("previews");
        let gone = previews_in(&root, "").unwrap();
        let kept = previews_in(&root, "a1").unwrap();
        std::fs::write(gone.join("mail.pdf"), b"secret").unwrap();
        forget_previews_in(&root, "");
        assert!(!gone.exists());
        assert!(kept.exists());
    }

    #[test]
    fn previews_are_kept_per_account_and_private() {
        let scratch = Scratch::new();
        let root = scratch.0.join("previews");
        let dir = previews_in(&root, "a1").unwrap();
        let folder = dir.parent().unwrap();
        assert_eq!(folder, root.join("account-a1"));
        // Unix permissions; Windows keeps them in the user's own profile.
        #[cfg(unix)]
        assert_eq!(
            (mode(&root), mode(folder), mode(&dir)),
            (0o700, 0o700, 0o700)
        );
        assert!(previews_in(&root, "../x").is_err());
    }

    #[test]
    fn a_launch_forgets_the_previews_there_were_and_not_one_made_since() {
        let scratch = Scratch::new();
        let root = scratch.0.join("previews");
        let older = previews_in(&root, "").unwrap();
        let earlier_version = private_folder_in(&root).unwrap();
        let there = previews_now_in(&root);
        let since = previews_in(&root, "").unwrap();
        remove_previews(there);
        assert!(!older.exists() && !earlier_version.exists());
        assert!(since.exists());
    }
}

#[cfg(test)]
mod window_tests {
    use super::*;
    use crate::app::app_tests::signed_in;
    use nimbra_core::testing::Fake;

    /// The attachment `menu.txt` of message `t1` (the fake server gives `file` for any).
    fn menu() -> mail::Attachment {
        mail::Attachment {
            message_id: "t1".into(),
            attachment_id: "a1".into(),
            name: "menu.txt".into(),
            mime: "text/plain".into(),
            size: 4,
            rfc_message_id: None,
        }
    }

    /// Settings › General's folder for attachments, an empty one in the tests' own folder:
    /// never the user's Downloads.
    fn saving_in(
        nimbra: &Entity<Nimbra>,
        cx: &mut gpui::VisualTestContext,
        ask: bool,
    ) -> std::path::PathBuf {
        let dir = crate::folders::sandbox().join("saved");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the folder to save in");
        nimbra.update(cx, |n, _| {
            n.save_to = crate::saving::SaveTo {
                folder: Some(dir.clone()),
                ask,
            }
        });
        dir
    }

    /// Each file in `dir`, by name, with what is in it.
    fn files_in(dir: &std::path::Path) -> Vec<(String, Vec<u8>)> {
        let mut files: Vec<_> = std::fs::read_dir(dir)
            .expect("the folder")
            .map(|entry| {
                let path = entry.expect("an entry").path();
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                (name, std::fs::read(&path).expect("the file"))
            })
            .collect();
        files.sort();
        files
    }

    /// What a click on the attachment's Save button does.
    fn save(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
        nimbra.update(cx, |n, cx| {
            n.fetch_attachment(menu(), None, Fetch::Save, cx)
        });
        cx.run_until_parked();
    }

    fn one_thread() -> std::sync::Arc<Fake> {
        let fake = Fake::new("me@example.com");
        fake.add(Fake::thread("t1", &["INBOX"], 1_000));
        fake
    }

    fn named(name: &str, bytes: &[u8]) -> (String, Vec<u8>) {
        (name.to_string(), bytes.to_vec())
    }

    #[test]
    fn a_saved_attachment_never_writes_over_a_file_already_there() {
        let fake = one_thread();
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake);
        let dir = saving_in(&nimbra, cx, false);
        std::fs::write(dir.join("menu.txt"), b"mine").expect("the user's own file");
        save(&nimbra, cx);
        save(&nimbra, cx);
        assert_eq!(
            files_in(&dir),
            [
                named("menu 2.txt", b"file"),
                named("menu 3.txt", b"file"),
                named("menu.txt", b"mine"),
            ]
        );
        let notice = nimbra.read_with(cx, |n, _| n.notice.clone());
        assert_eq!(notice, None);
    }

    #[test]
    fn saved_where_the_save_dialog_says_it_replaces_what_the_user_agreed_to() {
        let fake = one_thread();
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake);
        let dir = saving_in(&nimbra, cx, true);
        // The dialog asked about replacing it, and the user said yes.
        std::fs::write(dir.join("lunch.txt"), b"an older menu").expect("a file");
        nimbra.update(cx, |n, cx| {
            n.fetch_attachment(menu(), None, Fetch::Save, cx)
        });
        cx.run_until_parked();
        assert!(cx.did_prompt_for_new_path(), "the Save dialog first");
        cx.simulate_new_path_selection(|_| Some(dir.join("lunch.txt")));
        cx.run_until_parked();
        assert_eq!(files_in(&dir), [named("lunch.txt", b"file")]);
    }

    /// Opens `t1` with one attachment, clicks its card and says what the system was asked to
    /// open, and the notice it left.
    #[cfg(not(target_os = "macos"))]
    fn opened_by_a_click(
        name: &str,
        mime: &str,
    ) -> (Option<std::path::PathBuf>, Option<SharedString>) {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, one_thread());
        nimbra.update(cx, |n, cx| {
            n.open(0);
            n.open_selected(cx);
        });
        cx.run_until_parked();
        nimbra.update(cx, |n, cx| {
            n.mails[0].header.attachments = vec![mail::Attachment {
                name: name.into(),
                mime: mime.into(),
                ..menu()
            }];
            cx.notify();
        });
        cx.run_until_parked();
        let card = cx
            .debug_bounds("attachment-open-0")
            .expect("the attachment's card");
        cx.simulate_click(card.center(), gpui::Modifiers::default());
        cx.run_until_parked();
        let notice = nimbra.read_with(cx, |n, _| n.notice.clone());
        (cx.opened_path(), notice)
    }

    /// The fake server's `file` is no PDF and no image: a card that says it is one is
    /// downloaded, found out and not opened, with a word saying why.
    #[cfg(not(target_os = "macos"))]
    #[test]
    fn a_pdf_or_an_image_that_is_something_else_is_not_opened() {
        for (name, mime) in [
            ("report.pdf", "application/pdf"),
            ("photo.JPG", "application/octet-stream"),
            ("invoice.pdf.exe", "application/pdf"),
        ] {
            assert_eq!(
                opened_by_a_click(name, mime),
                (None, Some(t!("reading-open-not-what-it-says"))),
                "{name}"
            );
        }
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn a_click_on_any_other_file_opens_nothing() {
        let long = format!("{}.pdf", "x".repeat(130));
        for (name, mime) in [
            ("menu.txt", "text/plain"),
            ("setup.exe", "application/x-msdownload"),
            // Its name cut to fit, no longer a PDF's: never opened as an invitation either.
            (long.as_str(), "application/octet-stream"),
        ] {
            assert_eq!(opened_by_a_click(name, mime), (None, None), "{name}");
        }
    }

    #[test]
    fn a_save_dialog_closed_saves_nothing() {
        let fake = one_thread();
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        let dir = saving_in(&nimbra, cx, true);
        nimbra.update(cx, |n, cx| {
            n.fetch_attachment(menu(), None, Fetch::Save, cx)
        });
        cx.run_until_parked();
        cx.simulate_new_path_selection(|_| None);
        cx.run_until_parked();
        assert!(files_in(&dir).is_empty());
    }

    #[test]
    fn offline_nothing_is_saved_and_it_says_why() {
        let fake = one_thread();
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        let dir = saving_in(&nimbra, cx, false);
        fake.offline
            .store(true, std::sync::atomic::Ordering::SeqCst);
        save(&nimbra, cx);
        assert!(files_in(&dir).is_empty());
        let notice = nimbra.read_with(cx, |n, _| n.notice.clone());
        assert!(notice.is_some(), "it says the download failed");
    }
}

/// Whether the reader, scrolled to `offset` (zero at the top, down to `-max`), shows the
/// end of the conversation. A conversation that fits the pane (`max` zero) is at its end.
fn at_the_bottom(offset: f32, max: f32) -> bool {
    offset <= -max + 1.
}

#[cfg(test)]
mod space_tests {
    use super::at_the_bottom;

    #[test]
    fn the_press_that_reaches_the_bottom_is_not_at_it_before() {
        let (max, page): (f32, f32) = (1000., 900.);
        // Space from the top: not at the bottom, so it pages, and lands at the bottom.
        assert!(!at_the_bottom(0., max));
        let landed = (0_f32 - page).clamp(-max, 0.);
        assert!(!at_the_bottom(landed, max));
        let landed = (landed - page).clamp(-max, 0.);
        assert!(at_the_bottom(landed, max), "the press after that moves on");
    }

    #[test]
    fn a_short_conversation_is_at_its_bottom() {
        assert!(at_the_bottom(0., 0.));
    }
}
