//! "Show original": the email's own HTML in a system web view placed inside the window.
//!
//! Email HTML is untrusted, so the view is locked down:
//! - The mail's JavaScript never runs. The policy below allows no script (`script-src
//!   'none'`), and on macOS the web view's JavaScript is off as well. The only scripts that
//!   run are Nimbra's own, put in by the app: `dark_mail.js`, which only reads and sets
//!   colours (on macOS in a WebKit world of its own), and on Windows and Linux a few lines
//!   that hand scrolling to the app. (WebView2 runs no event listener of a script while
//!   JavaScript is off, so on Windows it is on and the policy alone stops the mail's. On
//!   Linux the page's own scripts are off, `enable-javascript-markup`, and the app's run.)
//! - A Content-Security-Policy blocks everything remote: no scripts, frames, fonts, media,
//!   form posts or `<base>` tricks. Remote images load only after the user asks, and
//!   only over HTTPS: an `http://` picture is asked for at its `https://` address
//!   (`upgrade-insecure-requests`), as mail apps that proxy images do, never in the clear.
//! - It can never navigate. Clicked links are checked and handed to the system browser;
//!   navigations the mail starts by itself (a meta refresh needs no script) go nowhere, and
//!   pop-ups are refused. wry reports only the URL, so telling a click apart asks WebKit or
//!   WebView2 itself.
//! - `<link>` tags are made inert: the policy cannot stop a preconnect, which tells the
//!   sender the mail was opened even with images blocked.
//! - It runs in a non-persistent (incognito) store, so mail cannot set lasting cookies.
//!
//! ## Platforms
//!
//! This file holds what every platform shares: the page (`document`), its policy, which
//! navigations may leave (`leaves_app`, `navigation`), how tall the email is (`MEASURE`),
//! what of it shows (`visible_part`) and where a followed link goes (`follow_link`). Each
//! platform has one file with an `HtmlView` of the same methods and `SNAPSHOT_FORMAT`:
//! `macos.rs` (WKWebView), `windows.rs` (WebView2), `linux.rs` (WPE WebKit drawn by the app,
//! `wpe/`) and `other.rs` (none: the app keeps its own reader).
//! Every view must:
//! - keep the rules above;
//! - place the whole email in its column and show only the part inside it, short of what
//!   the app draws over it from the left, around a hole for what it draws on top, with
//!   clicks outside that part going to the app (`place`, `set_left`, `set_hole`);
//! - give up and down scrolling over the email to the conversation;
//! - follow the app's theme, and darken light mail when asked (`set_dark`);
//! - say when its page has loaded, how tall it is, and when its process went;
//! - say where the link under the pointer goes (`peeked`), for the app to show it;
//! - take a picture of the email for the app to draw while things move (`snapshot`);
//! - copy, print, and give the keyboard back to the app (`copy`, `print`, `blur`).
//!
//! `docs/platforms.md` says how the app handles the differences between systems.

/// Puts the policy above in front of the email's own document.
///
/// The email is left as the sender wrote it: no wrapper element, and only zero-specificity
/// defaults (see [`DEFAULTS`]), because anything stronger changes how table-based email
/// layouts size their columns. The
/// policy `<meta>` comes first, so it lands in `<head>` and applies before anything in the
/// message is parsed; the message's own `<head>` (including its `color-scheme` and its
/// dark-mode styles) then merges into the same head.
/// What a message looks like when it brings no styling of its own: a readable sans-serif
/// with some margin, as mail clients show it, not the browser's bare serif page.
///
/// `:where()` gives these rules zero specificity, so anything the email sets wins, and they
/// only touch inherited text properties, never table or image sizing. The body also holds
/// its children's margins (`flow-root`, where they would otherwise run out past it), so its
/// box is as tall as the email, which is how tall the email's view is made (`MEASURE`).
///
/// The one rule that does win is the space around the email: 20pt on every side, as the
/// subject and sender above it have (in line with the toolbar's first icon), whatever margins the email sets (many set none, and
/// their content would touch the edges). It is the page's padding, so the email's own
/// background still fills the view (a body's background spreads to the whole page).
const DEFAULTS: &str = ":where(html){font:14px/1.5 Geist,-apple-system,BlinkMacSystemFont,'Helvetica Neue',Arial,sans-serif}\
html{padding:20px!important}body{margin:0!important}:where(body){display:flow-root}\
:where(pre,code,tt){font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:0.92em}";

/// How much an email in its own formatting is zoomed at the mail text size: as much larger
/// or smaller than Default as the reader's text is (1 at Default).
pub fn zoom_for(size: crate::settings::TextSize) -> f32 {
    size.metrics().0 / crate::settings::TextSize::Default.metrics().0
}

/// How tall the email is, in CSS pixels: its body (the page's padding included), however
/// tall the view showing it is; the body holds its children's margins (`DEFAULTS`). A page
/// that still runs past the view (something placed outside the body) is as tall as it
/// scrolls. An email that makes its page or body as tall as the view (`height:100%`) is
/// measured at its own height, or it could never get shorter than the view once was.
/// Run by the app, not the mail; fixed text.
const MEASURE: &str = "(function(){var d=document.documentElement,b=document.body;\
if(!b)return 0;var e=[d,b],k=['height','min-height'],o=e.map(function(n){\
return k.map(function(p){return [n.style.getPropertyValue(p),n.style.getPropertyPriority(p)];});});\
e.forEach(function(n){k.forEach(function(p){n.style.setProperty(p,'auto','important');});});\
var s=getComputedStyle(d),r=b.getBoundingClientRect(),y=window.scrollY;\
var h=Math.max(r.bottom+y,r.top+y+b.scrollHeight)+parseFloat(s.paddingBottom||0);\
if(d.scrollHeight>window.innerHeight+1)h=Math.max(h,d.scrollHeight);\
e.forEach(function(n,i){k.forEach(function(p,j){n.style.setProperty(p,o[i][j][0],o[i][j][1]);});});\
var f=document.getElementById('nimbra-found');\
return f?Math.ceil(h)+' '+Math.round(f.getBoundingClientRect().top+y):Math.ceil(h);})()";

/// The height `MEASURE` answered, in points at `zoom`, and where in it the first word a
/// search found is (`mail_views::lit_html`), when it has one.
fn measured(answer: &str, zoom: f32) -> Option<(f32, Option<f32>)> {
    let mut parts = answer.trim().trim_matches('"').split(' ');
    let css: f32 = parts.next()?.parse().ok()?;
    let found = parts
        .next()
        .and_then(|f| f.parse::<f32>().ok())
        .filter(|f| f.is_finite() && *f >= 0.)
        .map(|f| f * zoom);
    (css.is_finite() && css > 0.).then(|| ((css * zoom).ceil(), found))
}

#[cfg_attr(any(target_os = "windows", target_os = "linux"), allow(dead_code))]
pub fn document(body: &str, images: bool) -> String {
    document_with(body, images, "")
}

/// `document`, with `head` (the platform's own, made by the app) after the defaults and
/// before the mail. Web addresses the mail writes out as text are links, as in the reader
/// (`rich::link_bare_urls`). Mail nested too deep to be drawn is brought up (`shallow`).
fn document_with(body: &str, images: bool, head: &str) -> String {
    let img = if images { "data: https:" } else { "data:" };
    format!(
        "<!doctype html><meta charset=\"utf-8\">\
         <meta http-equiv=\"Content-Security-Policy\" content=\"upgrade-insecure-requests; default-src 'none'; \
         script-src 'none'; img-src {img}; font-src data:; style-src 'unsafe-inline'; form-action 'none'; \
         base-uri 'none'\">\
         <meta http-equiv=\"x-dns-prefetch-control\" content=\"off\">\
         <style>{}</style><style>{DEFAULTS}</style>{head}{}",
        geist(),
        without_loading_tags(&nimbra_core::rich::link_bare_urls(&shallow(body)))
    )
}

/// One of the app's fonts as an `@font-face` rule with a `data:` source: a web view cannot
/// see the fonts the app registers, and its pages load nothing from outside.
pub(crate) fn font_face(family: &str, weight: &str, bytes: &[u8]) -> String {
    use base64::Engine as _;
    format!(
        "@font-face{{font-family:'{family}';font-weight:{weight};font-style:normal;\
         src:url(data:font/ttf;base64,{}) format('truetype')}}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    )
}

/// Geist for emails that choose no font of their own (`DEFAULTS`): regular, and semibold
/// for anything bolder (as the message editor has it), made once.
fn geist() -> &'static str {
    static FACES: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    FACES.get_or_init(|| {
        font_face(
            "Geist",
            "100 500",
            include_bytes!("../../assets/fonts/Geist-Regular.ttf"),
        ) + &font_face(
            "Geist",
            "600 900",
            include_bytes!("../../assets/fonts/Geist-SemiBold.ttf"),
        )
    })
}

/// What of `seen` (x, y, width, height in window points) is right of `left`, where the
/// app's own drawing floats over the window from its left edge: the floating sidebar.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub(crate) fn right_of(seen: (f32, f32, f32, f32), left: f32) -> (f32, f32, f32, f32) {
    let (x, y, w, h) = seen;
    let from = x.max(left).min(x + w);
    (from, y, (x + w - from).max(0.), h)
}

/// The mail with the tags that load something of their own renamed to ones that load
/// nothing: `<link` to `<meta`, which is also empty, also allowed in the head, and ignores
/// `rel` and `href`; `<embed`, `<object`, `<iframe` and the like, which WebKit's PDF and 3D
/// viewers fetched from the sender's server with images blocked, to `<meta` or `<span`.
/// Nothing is lost, as the policy blocks all of them. No parser is needed: a tag's name can
/// only be written out literally (entities and NULs cannot spell one), in any letter case.
pub(crate) fn without_loading_tags(html: &str) -> String {
    const RENAMED: [(&str, &str); 7] = [
        ("link", "meta"),
        ("embed", "meta"),
        ("frame", "meta"),
        ("object", "span"),
        ("iframe", "span"),
        ("model", "span"),
        ("portal", "span"),
    ];
    let mut out = String::with_capacity(html.len());
    let mut done = 0;
    for (at, _) in html.match_indices('<') {
        let start = match html.as_bytes().get(at + 1) {
            Some(b'/') => at + 2,
            _ => at + 1,
        };
        let tag = &html.as_bytes()[start..];
        let renamed = RENAMED.iter().find(|(name, _)| {
            tag.len() >= name.len()
                && tag[..name.len()].eq_ignore_ascii_case(name.as_bytes())
                && matches!(
                    tag.get(name.len()),
                    None | Some(b' ' | b'\t' | b'\n' | b'\r' | b'\x0c' | b'/' | b'>')
                )
        });
        if let Some((name, instead)) = renamed {
            out.push_str(&html[done..start]);
            out.push_str(instead);
            done = start + name.len();
        }
    }
    out.push_str(&html[done..]);
    out
}

/// Only web and mail links may leave the app. Its own pages' address (`own_page`) is none
/// of them: a mail's relative link resolves to it there.
fn is_external_link(link: &str) -> bool {
    url::Url::parse(link).is_ok_and(|url| {
        matches!(url.scheme(), "http" | "https" | "mailto") && url.host_str() != Some(PAGE_HOST)
    })
}

/// The host WebView2 loads a page from when it is too large to be handed over as a string
/// (`windows.rs`): wry's form of the app's own `nimbrapage` scheme, which only the app
/// serves, and only the page it was last given.
const PAGE_HOST: &str = "nimbrapage.localhost";

/// A page of the app's own at `PAGE_HOST`, over HTTPS on its own port, as wry serves it.
#[cfg(any(target_os = "windows", target_os = "linux", test))]
fn own_page(link: &str) -> bool {
    url::Url::parse(link).is_ok_and(|url| {
        url.scheme() == "https"
            && url.host_str() == Some(PAGE_HOST)
            && url.port().is_none()
            && url.username().is_empty()
            && url.password().is_none()
    })
}

/// The link under the pointer, as a view tells the app (`with_events`): only one that may
/// leave the app, as the native reader has only those.
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux", test))]
fn peeked(link: Option<&str>) -> Option<String> {
    link.filter(|link| is_external_link(link))
        .map(str::to_string)
}

/// Nimbra's script that gives light mail a dark page; see the file.
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux", test))]
const DARK_MAIL: &str = include_str!("dark_mail.js");

/// A navigation is handed to the system only for a followed link to the web or mail.
fn leaves_app(link: &str, followed: bool) -> bool {
    followed && is_external_link(link)
}

/// What the web view may do with a navigation (WebView2's and WPE WebKit's).
#[cfg(any(target_os = "windows", target_os = "linux", test))]
#[derive(Debug, PartialEq)]
enum Navigation {
    /// The document Nimbra handed it.
    Load,
    /// A clicked link, for the system to open. The view stays where it is.
    Open,
    Stop,
}

/// `loads` is how many documents Nimbra handed the view that have not started yet. WebView2
/// starts each as a navigation to a data URL (or about:blank), or to the app's own page
/// (`own_page`) for one too large for that, and counts it as the user's own, as it does
/// everything an app asks of it. So a load is told by its URL and by one being due, never
/// by the click flag; at any other time those URLs go nowhere. (WPE WebKit starts each as
/// about:blank.)
#[cfg(any(target_os = "windows", target_os = "linux", test))]
fn navigation(link: &str, clicked: bool, loads: u32) -> Navigation {
    if loads > 0 && (link == "about:blank" || link.starts_with("data:text/html") || own_page(link))
    {
        Navigation::Load
    } else if leaves_app(link, clicked) {
        Navigation::Open
    } else {
        Navigation::Stop
    }
}

/// A followed link: a `mailto:` one opens Nimbra's composer (from `account`, the mail's,
/// in `window`), any other goes to the system's browser. Only for links `leaves_app` let
/// through.
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
fn follow_link(link: &str, account: Option<String>, window: gpui::AnyWindowHandle) {
    if !crate::integration::mailto_from_mail(link, account, Some(window)) {
        open_in_browser(link);
    }
}

/// Hands a checked link to the system, as a plain argument (never through a shell).
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
fn open_in_browser(link: &str) {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("/usr/bin/open")
        .arg(link)
        .spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", link])
        .spawn();
    #[cfg(target_os = "linux")]
    crate::system::open_link(link);
}

/// What of the email shows: the part of `full` inside `clip` (x, y, width and height in
/// window points), short of whatever the app draws over the window from its left edge to
/// `left` (`right_of`).
#[cfg_attr(
    not(any(target_os = "macos", target_os = "windows", target_os = "linux")),
    allow(dead_code)
)]
fn visible_part(full: Bounds, clip: Bounds, left: f32) -> Bounds {
    let (x, y, w, h) = full;
    let from_left = x.max(clip.0);
    let top = y.max(clip.1);
    let right = (x + w).min(clip.0 + clip.2);
    let bottom = (y + h).min(clip.1 + clip.3);
    right_of(
        (
            from_left,
            top,
            (right - from_left).max(0.),
            (bottom - top).max(0.),
        ),
        left,
    )
}

/// What every page this view shows has in its head, after the mail's defaults: the page
/// never scrolls by itself (only `scroll_to` moves it), and `mark` when it is darkened.
#[cfg(any(target_os = "windows", target_os = "linux", test))]
fn head(mark: &str, darkened: bool) -> String {
    let mut head = String::from("<style>html{overflow-y:hidden!important}</style>");
    if darkened {
        head.push_str(&format!("<meta name=\"nimbra-darken\" content=\"{mark}\">"));
    }
    head
}

/// `dark_mail.js`, made to darken only a page with `mark`.
#[cfg(any(target_os = "windows", target_os = "linux", test))]
fn dark_script(mark: &str) -> String {
    dark_mail().replacen(
        "const ONLY_WITH = null;",
        &format!("const ONLY_WITH = '{mark}';"),
        1,
    )
}

/// `dark_mail.js` with the dark surface of the colours chosen.
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux", test))]
fn dark_mail() -> String {
    let [r, g, b] = crate::theme::Theme::dark_surface();
    DARK_MAIL.replacen(
        "const SURFACE = [14, 14, 20];",
        &format!("const SURFACE = [{r}, {g}, {b}];"),
        1,
    )
}

/// A mark no mail can know: 128 random bits (the standard library's hasher keys come from
/// the system's random source), as hex.
#[cfg(any(target_os = "windows", target_os = "linux", test))]
fn mark() -> String {
    use std::hash::BuildHasher as _;
    let random = || std::collections::hash_map::RandomState::new().hash_one(0u8);
    format!("{:016x}{:016x}", random(), random())
}

/// How far down the email (points) the page is scrolled for `seen` (window points) to be
/// inside the view: `current` while it still is, with room to spare, else the middle of it.
/// Always 0 for an email no taller than the view.
#[cfg(any(target_os = "windows", target_os = "linux", test))]
fn anchor_for(current: f32, seen: Bounds, full: Bounds, view: f32) -> f32 {
    let most = full.3 - view;
    if most <= 0. {
        return 0.;
    }
    if seen.3 <= 0. {
        return current.clamp(0., most);
    }
    let top = seen.1 - full.1;
    let bottom = top + seen.3;
    // Moved on before the edge is reached: the page's scroll lands a frame later.
    let spare = ((view - seen.3) / 4.).max(0.);
    let low = if current > 0. { current + spare } else { 0. };
    let high = if current < most {
        current + view - spare
    } else {
        full.3
    };
    if top >= low && bottom <= high {
        return current.clamp(0., most);
    }
    ((top + bottom - view) / 2.).clamp(0., most)
}

/// x, y, width and height, in window points.
type Bounds = (f32, f32, f32, f32);

/// Where `hole` (window points) is in a view placed at `frame`, from the view's top-left
/// corner; `None` for no hole, an empty one or one wholly outside the view. A view that
/// scrolls keeps the same answer while the hole stays put over the same part of the email,
/// so it only has to cut the hole again when the answer changes.
#[cfg_attr(not(any(target_os = "macos", target_os = "windows")), allow(dead_code))]
fn hole_within(frame: Bounds, hole: Option<Bounds>) -> Option<Bounds> {
    let (x, y, w, h) = hole?;
    let (x, y) = (x - frame.0, y - frame.1);
    (w > 0. && h > 0. && x < frame.2 && y < frame.3 && x + w > 0. && y + h > 0.)
        .then_some((x, y, w, h))
}

/// Whether a scrolling email's view reaches the screen a frame ahead of the app's drawing
/// around it, so its picture stands in while the conversation scrolls
/// (`reading::emails_moving`). Each platform's view says so itself
/// (`MOVES_AHEAD_WHILE_SCROLLING`): Linux's is drawn in the app's frame, so never.
pub fn moves_ahead_while_scrolling() -> bool {
    MOVES_AHEAD_WHILE_SCROLLING
}

/// Whether a moved view reaches the screen a frame before the app's drawing around it, so
/// it is placed where the next frame has the app while a panel slides or a message opens or
/// folds (`App::pane_lead`, `FoldLead`). Not on the Mac, whose window presents a frame that
/// moves a view in the commit that moves it.
pub fn placed_a_frame_ahead() -> bool {
    !cfg!(target_os = "macos")
}

// Tests run GPUI's test app off the main thread, where WebKit stops the process: there the
// Mac gets the stand-in.
/// A link in an email shown in its own formatting, for the keyboard (`reader_keys`): where it
/// goes, its words, and where it is in the page (CSS pixels from the page's top left).
/// `index` is its place among the page's links, to ring it (`mark_link`).
#[derive(Clone, Debug, PartialEq)]
pub struct PageLink {
    pub index: usize,
    /// Shared, as the words are: every frame of the conversation hands each link's to its
    /// stop (up to `MOST_LINKS` of them, `LONGEST_HREF` each), cloning a pointer.
    pub href: gpui::SharedString,
    pub text: gpui::SharedString,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// The most links of one email the keyboard stops on, and how long their words and
/// addresses may be: the page is the sender's, and says whatever it likes.
const MOST_LINKS: usize = 500;
const LONGEST_TEXT: usize = 300;
const LONGEST_HREF: usize = 2048;

/// The email's links that are shown, in the page's order, as `[href, words, x, y, width,
/// height, index]`, already cut to `MOST_LINKS` and their lengths. Run by the app, not the
/// mail; fixed text.
pub const LINKS: &str = "(function(){var o=[],l=document.links,X=window.scrollX,Y=window.scrollY;\
for(var i=0;i<l.length&&o.length<500;i++){var a=l[i],r=a.getBoundingClientRect();\
if(!(r.width>0&&r.height>0))continue;\
o.push([String(a.href).slice(0,2048),String(a.innerText||a.textContent||'').slice(0,300),\
r.left+X,r.top+Y,r.width,r.height,i])}return JSON.stringify(o)})()";

/// What `LINKS` answered, as links the keyboard may stop on: only web and mail links, cut
/// to their limits again, at a place in the page. Anything else in the answer is dropped.
pub fn page_links(answer: &str) -> Vec<PageLink> {
    // A string the platform may hand back quoted (as JSON), or as it is.
    let value: serde_json::Value = match serde_json::from_str(answer.trim()) {
        Ok(serde_json::Value::String(inner)) => serde_json::from_str(&inner).unwrap_or_default(),
        Ok(value) => value,
        Err(_) => return Vec::new(),
    };
    let Some(items) = value.as_array() else {
        return Vec::new();
    };
    let number = |v: &serde_json::Value| {
        v.as_f64()
            .map(|n| n as f32)
            .filter(|n| n.is_finite() && n.abs() < 1e7)
    };
    items
        .iter()
        .filter_map(|item| {
            let item = item.as_array()?;
            let href: String = item.first()?.as_str()?.chars().take(LONGEST_HREF).collect();
            if !is_external_link(&href) {
                return None;
            }
            let text: String = item
                .get(1)?
                .as_str()?
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .chars()
                .take(LONGEST_TEXT)
                .collect();
            let (x, y) = (number(item.get(2)?)?, number(item.get(3)?)?);
            let (width, height) = (number(item.get(4)?)?, number(item.get(5)?)?);
            if width <= 0. || height <= 0. {
                return None;
            }
            let index = usize::try_from(item.get(6)?.as_u64()?).ok()?;
            Some(PageLink {
                index,
                href: href.into(),
                text: text.into(),
                x,
                y,
                width,
                height,
            })
        })
        .take(MOST_LINKS)
        .collect()
}

/// Rings link `index` of the page (`PageLink::index`) in `color` (red, green and blue,
/// 0 to 255) as the app rings what the keyboard is on, or none: the page's own outline, as
/// the app cannot draw over a web view. Run by the app; only numbers go into it.
pub fn mark_link(index: Option<usize>, color: (u8, u8, u8)) -> String {
    let at = index.map_or(-1, |i| i as i64);
    let (r, g, b) = color;
    format!(
        "(function(){{var w=window,p=w.__nimbraRing;if(p){{p[0].style.outline=p[1];\
p[0].style.outlineOffset=p[2];w.__nimbraRing=null}}var a=document.links[{at}];if(!a)return;\
w.__nimbraRing=[a,a.style.outline,a.style.outlineOffset];\
a.style.outline='2px solid rgb({r},{g},{b})';a.style.outlineOffset='2px'}})()"
    )
}

/// A link the keyboard pressed in an email (Return on its stop): followed as a click on it
/// is, only if it may leave the app (`leaves_app`).
pub fn follow_pressed_link(link: &str, account: Option<String>, window: gpui::AnyWindowHandle) {
    if leaves_app(link, true) {
        #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
        follow_link(link, account, window);
        #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
        let _ = (account, window);
    }
}

mod shallow;
pub(crate) use shallow::shallow;

#[cfg(all(target_os = "macos", not(test)))]
mod macos;
#[cfg(all(target_os = "macos", not(test)))]
pub use macos::{HtmlView, MOVES_AHEAD_WHILE_SCROLLING, SNAPSHOT_FORMAT, TALLEST_PICTURE};

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
pub(crate) use windows::name_for_screen_readers;
#[cfg(target_os = "windows")]
pub use windows::{HtmlView, MOVES_AHEAD_WHILE_SCROLLING, SNAPSHOT_FORMAT, TALLEST_PICTURE};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::{HtmlView, MOVES_AHEAD_WHILE_SCROLLING, SNAPSHOT_FORMAT, TALLEST_PICTURE};
#[cfg(target_os = "linux")]
pub mod wpe;

#[cfg(any(
    all(target_os = "macos", test),
    not(any(target_os = "macos", target_os = "windows", target_os = "linux"))
))]
mod other;
#[cfg(any(
    all(target_os = "macos", test),
    not(any(target_os = "macos", target_os = "windows", target_os = "linux"))
))]
pub use other::{HtmlView, MOVES_AHEAD_WHILE_SCROLLING, SNAPSHOT_FORMAT, TALLEST_PICTURE};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hole_is_found_in_the_view_from_its_corner() {
        let frame = (100., -500., 600., 2000.);
        assert_eq!(
            hole_within(frame, Some((120., 300., 200., 80.))),
            Some((20., 800., 200., 80.))
        );
        assert_eq!(hole_within(frame, None), None);
        assert_eq!(hole_within(frame, Some((120., 300., 0., 80.))), None);
        assert_eq!(hole_within(frame, Some((0., 300., 50., 80.))), None);
    }

    #[test]
    fn the_email_is_clipped_short_of_what_floats_in_from_the_left() {
        let seen = (0., 100., 800., 500.);
        // Nothing over it, or something left of it: all of it shows.
        assert_eq!(right_of(seen, 0.), seen);
        assert_eq!(
            right_of((300., 100., 500., 500.), 260.),
            (300., 100., 500., 500.)
        );
        // The sidebar 260 pt in: the rest shows, where it was, as tall.
        assert_eq!(right_of(seen, 260.), (260., 100., 540., 500.));
        // Past its right edge: none of it.
        assert_eq!(right_of(seen, 900.), (800., 100., 0., 500.));
    }

    #[test]
    fn policy_blocks_remote_content_until_images_are_allowed() {
        let blocked = document("<p>Hi</p>", false);
        assert!(blocked.contains("default-src 'none'"));
        assert!(blocked.contains("img-src data:;"));
        // Fonts only from inside the page (Geist, for emails that choose none).
        assert!(blocked.contains("font-src data:;") && !blocked.contains("font-src data: http"));
        assert!(blocked.contains("@font-face{font-family:'Geist'"));
        assert!(blocked.contains("form-action 'none'") && blocked.contains("base-uri 'none'"));
        // No script of the mail runs, whatever the web view allows (Windows runs Nimbra's
        // own, which the policy does not stop).
        assert_eq!(blocked.matches("script-src").count(), 1);
        assert!(blocked.contains("script-src 'none';"));
        assert!(document("<p>Hi</p>", true).contains("img-src data: https:;"));
        // An `http://` picture is fetched over HTTPS instead of being refused.
        assert!(blocked.contains("upgrade-insecure-requests;"));
        // The policy precedes the message, and the message is not wrapped or restyled.
        let policy = blocked.find("Content-Security-Policy").unwrap();
        assert!(policy < blocked.find("<p>Hi</p>").unwrap());
        assert!(!blocked.contains("<body>"));
        // Our defaults never outrank the email's own styles or touch its layout, except for
        // the space around it (the page's padding and the body's margin).
        let space = ["html{padding:20px!important", "body{margin:0!important"];
        assert!(
            DEFAULTS
                .split('}')
                .filter(|rule| !rule.is_empty())
                .all(|rule| rule.starts_with(":where(") || space.contains(&rule))
        );
        assert!(!DEFAULTS.contains("max-width") && !DEFAULTS.contains("overflow-wrap"));
    }

    #[test]
    fn an_emails_height_is_read_in_points() {
        assert_eq!(measured("412", 1.), Some((412., None)));
        assert_eq!(measured("\"412 30\"", 2.), Some((824., Some(60.))));
        assert_eq!(measured("100.2", 1.25), Some((126., None)));
        for bad in ["0", "-3", "null", "\"x\"", "NaN", "Infinity", ""] {
            assert_eq!(measured(bad, 1.), None, "{bad}");
        }
    }

    #[test]
    fn dns_prefetch_is_off_before_the_message_starts() {
        let page = document("<a href=\"https://x.example\">x</a>", true);
        let off = page.find("<meta http-equiv=\"x-dns-prefetch-control\" content=\"off\">");
        assert!(off.is_some_and(|at| at < page.find("<a href").unwrap()));
    }

    #[test]
    fn the_dark_mail_script_only_touches_colours() {
        let code: String = DARK_MAIL
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .collect();
        for sink in [
            "innerHTML",
            "outerHTML",
            "insertAdjacent",
            "document.write",
            "eval(",
            "Function(",
            "fetch(",
            "XMLHttpRequest",
            "WebSocket",
            "sendBeacon",
            "postMessage",
            "messageHandlers",
            "location",
            "createElement",
            "setAttribute",
            "http:",
            "https:",
            "url(",
        ] {
            assert!(!code.contains(sink), "{sink}");
        }
        assert!(!DARK_MAIL.contains('\0'));
        // The page it paints is the surface around it, in the colours chosen (`dark_mail`).
        assert_eq!(
            DARK_MAIL.matches("const SURFACE = [14, 14, 20];").count(),
            1
        );
    }

    #[test]
    fn the_dark_mail_script_darkens_every_page_unless_given_a_mark() {
        // macOS puts it in only for pages to darken; Windows makes it ask for a mark
        // (`windows::dark_script`) by replacing this line.
        assert_eq!(DARK_MAIL.matches("const ONLY_WITH = null;").count(), 1);
    }

    #[test]
    fn a_platforms_own_head_goes_after_the_defaults_and_before_the_mail() {
        let page = document_with("<p>hi</p>", false, "<meta name=\"own\">");
        let defaults = page.find(DEFAULTS).unwrap();
        let own = page.find("<meta name=\"own\">").unwrap();
        assert!(defaults < own && own < page.find("<p>hi</p>").unwrap());
        assert_eq!(
            document("<p>hi</p>", false),
            document_with("<p>hi</p>", false, "")
        );
    }

    #[test]
    fn mail_nested_deeper_than_a_view_draws_is_not_nested_in_the_page() {
        let mail = "<div>".repeat(750) + "<p>Thank you!</p>" + &"</div>".repeat(750);
        let page = document(&mail, false);
        assert!(page.contains("<p>Thank you!</p>"));
        assert_eq!(page.matches("<div>").count(), 0);
    }

    #[test]
    fn web_addresses_written_as_text_are_links() {
        let page = document("<p>Get it at https://wormhole.app/x.</p>", false);
        assert!(page.contains(
            "<p>Get it at <a href=\"https://wormhole.app/x\">https://wormhole.app/x</a>.</p>"
        ));
    }

    /// WebKit's PDF and 3D viewers fetched what these name from the sender's server, the
    /// policy and blocked images notwithstanding.
    #[test]
    fn tags_that_load_a_viewer_are_inert() {
        for (tag, left) in [
            (
                "<embed src=https://t.example/a.pdf>",
                "<meta src=https://t.example/a.pdf>",
            ),
            (
                "<OBJECT data=https://t.example/a.pdf>Hi</Object>",
                "<span data=https://t.example/a.pdf>Hi</span>",
            ),
            (
                "<iframe/src=//t.example>a</iframe\n>",
                "<span/src=//t.example>a</span\n>",
            ),
            ("<frame src=//t.example>", "<meta src=//t.example>"),
            (
                "<model><source src=//t.example/a.usdz></model>",
                "<span><source src=//t.example/a.usdz></span>",
            ),
            (
                "<portal src=//t.example></portal>",
                "<span src=//t.example></span>",
            ),
            ("</object", "</span"),
        ] {
            assert_eq!(without_loading_tags(tag), left);
        }
        for same in [
            "<objects>",
            "<frameset>",
            "<embedded>",
            "</models>",
            "< object>",
        ] {
            assert_eq!(without_loading_tags(same), same);
        }
    }

    #[test]
    fn link_tags_are_inert() {
        for tag in [
            "<link rel=preconnect href=x>",
            "<LiNk\trel=preconnect>",
            "<link/rel=preconnect>",
            "<link\nrel=preconnect>",
            "<link\r\nrel=preconnect>",
            "<link\x0crel=preconnect>",
            "<link>",
            "<<link rel=preconnect>",
            "é<link rel=preconnect>ü",
            "<link",
        ] {
            let page = document(tag, false).to_ascii_lowercase();
            assert!(!page.contains("<link"), "{tag:?}");
        }
        for same in [
            "<linkbox>",
            "a link",
            "&lt;link&gt;",
            "</p>",
            "<p>héllo</p>",
        ] {
            assert_eq!(without_loading_tags(same), same);
        }
    }

    #[test]
    fn on_windows_only_our_loads_and_clicked_links_go_anywhere() {
        use Navigation::{Load, Open, Stop};
        let ours = "data:text/html;charset=utf-8;base64,PHA-";
        for (link, clicked, loads, wanted) in [
            (ours, false, 1, Load),
            // WebView2 says a load the app asked for is the user's.
            (ours, true, 1, Load),
            ("about:blank", true, 1, Load),
            // None of ours is due.
            (ours, false, 0, Stop),
            (ours, true, 0, Stop),
            ("about:blank", true, 0, Stop),
            // A refresh or a redirect, even while a load of ours is waiting.
            ("https://example.com/a", false, 1, Stop),
            ("mailto:a@b.co", false, 1, Stop),
            ("ms-msdt:/id", false, 1, Stop),
            ("https://example.com/a", true, 0, Open),
            ("mailto:a@b.co", true, 0, Open),
            ("file:///c:/windows/system32/calc.exe", true, 0, Stop),
            ("ms-msdt:/id", true, 0, Stop),
            // A page too large to hand over as a string, served by the app.
            ("https://nimbrapage.localhost/7", true, 1, Load),
            ("https://nimbrapage.localhost/7", false, 1, Load),
            // Only while one is due, and never as a link: a mail's relative link
            // resolves there.
            ("https://nimbrapage.localhost/7", false, 0, Stop),
            ("https://nimbrapage.localhost/a", true, 0, Stop),
            ("http://nimbrapage.localhost/7", true, 1, Stop),
            ("https://nimbrapage.localhost:8080/7", true, 1, Stop),
            ("https://u@nimbrapage.localhost/7", false, 1, Stop),
        ] {
            assert_eq!(
                navigation(link, clicked, loads),
                wanted,
                "{link} {clicked} {loads}"
            );
        }
    }

    #[test]
    fn mail_cannot_open_the_browser_by_itself() {
        assert!(leaves_app("https://example.com/a", true));
        assert!(!leaves_app("https://example.com/a", false));
        assert!(!leaves_app("mailto:a@b.co", false));
        assert!(!leaves_app("file:///etc/passwd", true));
    }

    #[test]
    fn only_web_and_mail_links_leave_the_app() {
        assert!(is_external_link("https://example.com/a"));
        assert!(is_external_link("mailto:a@b.co"));
        for bad in [
            "file:///etc/passwd",
            "javascript:alert(1)",
            "about:blank",
            "x-apple:foo",
            "not a url",
            "https://nimbrapage.localhost/a",
            "https://NIMBRAPAGE.localhost/a",
        ] {
            assert!(!is_external_link(bad), "{bad}");
        }
    }

    #[test]
    fn a_short_email_is_never_scrolled() {
        let full = (0., -300., 800., 2000.);
        assert_eq!(anchor_for(0., (0., 0., 800., 900.), full, 2000.), 0.);
        assert_eq!(anchor_for(700., (0., 0., 800., 900.), full, 2000.), 0.);
    }

    #[test]
    fn a_tall_email_scrolls_only_to_keep_what_shows_inside() {
        let (full, view) = ((0., 0., 800., 10_000.), 4000.);
        // At its top, the view at the email's top.
        assert_eq!(anchor_for(0., (0., 0., 800., 900.), full, view), 0.);
        // Read on a little: still inside, with room to spare.
        assert_eq!(anchor_for(0., (0., 1500., 800., 900.), full, view), 0.);
        // Near the view's bottom: moved, to have what shows in its middle.
        let moved = anchor_for(0., (0., 3000., 800., 900.), full, view);
        assert_eq!(moved, 3000. + 450. - 2000.);
        // Then still for a while.
        assert_eq!(
            anchor_for(moved, (0., 3100., 800., 900.), full, view),
            moved
        );
        // At the very end: no further than the email goes.
        assert_eq!(
            anchor_for(moved, (0., 9100., 800., 900.), full, view),
            6000.
        );
        // Nothing of it shows: left where it was.
        assert_eq!(anchor_for(moved, (0., 0., 0., 0.), full, view), moved);
    }

    #[test]
    fn only_this_views_mark_darkens() {
        let script = dark_script("abc123");
        assert!(script.contains("const ONLY_WITH = 'abc123';"));
        assert!(!script.contains("const ONLY_WITH = null;"));
        assert_eq!(mark().len(), 32);
        assert_ne!(mark(), mark());
        assert!(head("abc123", true).contains("content=\"abc123\""));
        assert!(!head("abc123", false).contains("abc123"));
    }
}
