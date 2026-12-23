//! A mailbox lists its conversations without their messages (`Row::loaded`): what the app
//! reads of one, and when, comes from the mail kept on this Mac, never from the server again
//! (in GPUI's test app, with a server in memory, as `app_tests`).

use super::app_tests::{OneApp, launched_with};
use super::*;
use gpui::Modifiers;
use nimbra_core::testing::Fake;
use std::sync::atomic::Ordering::SeqCst;

const THREADS: usize = 12;
/// A row no one has looked at, nor any beside it.
const FAR: usize = 8;

type Launched<'a> = (
    OneApp,
    Arc<Fake>,
    Entity<Nimbra>,
    &'a mut gpui::VisualTestContext,
);

/// The app on an Inbox of `THREADS` conversations, `t0` the newest, every one of them kept
/// on this Mac with its messages, as `made` leaves them.
fn kept_inbox(app: &mut gpui::TestAppContext, made: impl Fn(&mut mail::Summary)) -> Launched<'_> {
    let fake = Fake::new("me@example.com");
    let now = chrono::Utc::now().timestamp_millis();
    for i in 0..THREADS {
        let at = now - (i as i64 + 1) * 60_000;
        let mut thread = Fake::thread(&format!("t{i}"), &["INBOX"], at);
        made(&mut thread);
        fake.add(thread);
    }
    let (one, _, nimbra, cx) = launched_with(app, std::slice::from_ref(&fake));
    settle(cx);
    nimbra.read_with(cx, |nimbra, _| {
        assert_eq!(nimbra.mails.len(), THREADS);
        let db = nimbra.db_of(&nimbra.account_id).expect("the kept mail");
        for (i, row) in nimbra.mails.iter().enumerate() {
            let id = format!("t{i}");
            let mut messages = mail::Provider::thread(&*fake, &id).expect("its messages");
            messages[0].draft = crate::data::has_draft(row);
            assert!(db.keep_thread(&id, messages).expect("kept"));
        }
    });
    list_again(&nimbra, cx);
    (one, fake, nimbra, cx)
}

/// The Inbox as it is first listed: nothing of it read.
fn list_again(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
    nimbra.update(cx, |nimbra, cx| {
        nimbra.select_mailbox(View::Trash, cx);
        nimbra.cache.clear();
    });
    settle(cx);
    nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(View::Inbox, cx));
    settle(cx);
    nimbra.read_with(cx, |nimbra, _| assert_eq!(nimbra.mails.len(), THREADS));
}

fn settle(cx: &mut gpui::VisualTestContext) {
    for _ in 0..10 {
        cx.executor().advance_clock(Duration::from_millis(200));
        cx.run_until_parked();
    }
}

fn click(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, row: usize) {
    nimbra.update(cx, |nimbra, cx| {
        nimbra.click_row(row, Modifiers::default(), 1, cx)
    });
}

fn loaded_rows(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Vec<usize> {
    nimbra.read_with(cx, |nimbra, _| {
        (0..nimbra.mails.len())
            .filter(|row| nimbra.mails[*row].loaded)
            .collect()
    })
}

/// What the message being written quotes or forwards.
fn quoted(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Option<String> {
    nimbra.read_with(cx, |nimbra, _| {
        let composer = nimbra.compose.as_ref()?;
        Some(composer.quoted.clone().unwrap_or_default())
    })
}

#[test]
fn the_top_rows_are_read_ahead_from_this_mac_not_downloaded_again() {
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, nimbra, cx) = kept_inbox(&mut app, |_| {});
    let asked = fake.downloaded.load(SeqCst);
    list_again(&nimbra, cx);
    nimbra.update(cx, |nimbra, cx| nimbra.reload(cx));
    settle(cx);
    assert_eq!(loaded_rows(&nimbra, cx), [1, 2]);
    assert_eq!(fake.downloaded.load(SeqCst), asked);
}

#[test]
fn a_row_opens_from_this_mac_offline_too_with_the_ones_beside_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, nimbra, cx) = kept_inbox(&mut app, |_| {});
    let asked = fake.downloaded.load(SeqCst);
    fake.offline.store(true, SeqCst);
    click(&nimbra, cx, FAR);
    settle(cx);
    let read = loaded_rows(&nimbra, cx);
    assert!(
        read.ends_with(&[FAR - 1, FAR, FAR + 1]) && !read.contains(&(FAR - 2)),
        "{read:?}"
    );
    nimbra.read_with(cx, |nimbra, _| {
        assert_eq!(nimbra.selected, FAR);
        let mail = &nimbra.mails[FAR];
        assert!(!mail.body.is_empty() && !mail.header.key.is_empty());
        assert!(nimbra.body_failed.is_empty());
    });
    assert_eq!(fake.downloaded.load(SeqCst), asked);
}

#[test]
fn a_conversation_with_a_draft_shows_from_this_mac_while_the_server_is_asked() {
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, nimbra, cx) = kept_inbox(&mut app, |thread| {
        thread.message_labels[0].push("DRAFT".into());
    });
    let asked = fake.downloaded.load(SeqCst);
    fake.offline.store(true, SeqCst);
    click(&nimbra, cx, FAR);
    settle(cx);
    assert!(loaded_rows(&nimbra, cx).contains(&FAR));
    fake.offline.store(false, SeqCst);
    click(&nimbra, cx, FAR - 3);
    settle(cx);
    assert!(loaded_rows(&nimbra, cx).contains(&(FAR - 3)));
    assert!(
        fake.downloaded.load(SeqCst) > asked,
        "it may have been saved elsewhere"
    );
}

#[test]
fn a_draft_saved_since_is_not_shown_as_it_was_kept() {
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, nimbra, cx) = kept_inbox(&mut app, |thread| {
        thread.message_labels[0].push("DRAFT".into());
    });
    fake.offline.store(true, SeqCst);
    nimbra.update(cx, |nimbra, _| nimbra.mails[FAR].timestamp_ms += 1_000);
    click(&nimbra, cx, FAR);
    settle(cx);
    assert!(!loaded_rows(&nimbra, cx).contains(&FAR));
}

/// Row `FAR` picked with the open one, then no row picked: it is the one the reader shows.
fn picked_then_none(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
    click(nimbra, cx, 0);
    settle(cx);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.click_row(FAR, Modifiers::command(), 1, cx);
        assert_eq!(nimbra.picked.len(), 2);
        assert!(!nimbra.mails[FAR].loaded);
        nimbra.clear_picked(cx);
        assert_eq!(nimbra.selected, FAR);
    });
}

#[test]
fn the_row_left_when_none_is_picked_any_more_shows_its_message() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = kept_inbox(&mut app, |_| {});
    picked_then_none(&nimbra, cx);
    settle(cx);
    assert!(loaded_rows(&nimbra, cx).contains(&FAR));
}

#[test]
fn an_answer_waits_for_the_text_it_quotes() {
    for kind in [
        ComposeKind::Reply,
        ComposeKind::ReplyAll,
        ComposeKind::Forward,
        ComposeKind::ForwardAsAttachment,
    ] {
        let mut app = gpui::TestAppContext::single();
        let (_one, _, nimbra, cx) = kept_inbox(&mut app, |_| {});
        click(&nimbra, cx, FAR);
        nimbra.update(cx, |nimbra, cx| {
            nimbra.open_compose(kind, cx);
            assert!(nimbra.compose.is_none(), "nothing to quote yet");
        });
        settle(cx);
        nimbra.read_with(cx, |nimbra, cx| {
            let composer = nimbra.compose.as_ref().expect("it opened by itself");
            let mail = &nimbra.mails[FAR];
            assert!(composer.subject.read(cx).text().contains(&mail.subject));
            if kind == ComposeKind::ForwardAsAttachment {
                return;
            }
            let answered = composer.answered.as_ref().expect("what it answers");
            assert_eq!(answered.header.key, mail.header.key);
            assert!(!answered.header.key.is_empty() && !answered.body.is_empty());
            assert!(answered.reply_to.is_some());
        });
    }
}

#[test]
fn a_forward_carries_the_text_that_came() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = kept_inbox(&mut app, |_| {});
    click(&nimbra, cx, FAR);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.open_compose(ComposeKind::Forward, cx)
    });
    settle(cx);
    let text = nimbra.read_with(cx, |nimbra, _| nimbra.mails[FAR].body[0].text.clone());
    let forwarded = quoted(&nimbra, cx).expect("the forward opened by itself");
    assert!(forwarded.contains(&text), "{text} in {forwarded}");
}

#[test]
fn an_answer_asked_for_is_dropped_when_another_conversation_is_opened() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = kept_inbox(&mut app, |_| {});
    click(&nimbra, cx, FAR);
    nimbra.update(cx, |nimbra, cx| {
        nimbra.open_compose(ComposeKind::Reply, cx);
        nimbra.click_row(1, Modifiers::default(), 1, cx);
        nimbra.click_row(FAR, Modifiers::default(), 1, cx);
    });
    settle(cx);
    assert_eq!(quoted(&nimbra, cx), None);
}

#[test]
fn with_no_way_to_the_text_a_reply_opens_and_a_forward_does_not() {
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, nimbra, cx) = kept_inbox(&mut app, |_| {});
    let id = format!("t{FAR}");
    nimbra.read_with(cx, |nimbra, _| {
        let db = nimbra.db_of(&nimbra.account_id).expect("the kept mail");
        // Kept as if it were in Trash, which its row is not: no longer current.
        let mut message = mail::Provider::thread(&*fake, &id).unwrap().remove(0);
        message.bin = Some(mail::Bin::Trash);
        db.keep_thread(&id, vec![message]).expect("kept");
    });
    fake.offline.store(true, SeqCst);
    for (kind, opens) in [(ComposeKind::Forward, false), (ComposeKind::Reply, true)] {
        click(&nimbra, cx, FAR);
        nimbra.update(cx, |nimbra, cx| nimbra.open_compose(kind, cx));
        settle(cx);
        assert!(!loaded_rows(&nimbra, cx).contains(&FAR));
        assert_eq!(quoted(&nimbra, cx).is_some(), opens);
    }
}

#[test]
fn a_row_in_trash_opens_the_message_in_trash() {
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, nimbra, cx) = kept_inbox(&mut app, |thread| {
        thread.labels.push("TRASH".into());
        thread.message_count = 2;
        thread.message_labels = vec![vec!["TRASH".into()], vec!["INBOX".into()]];
    });
    nimbra.read_with(cx, |nimbra, _| {
        let db = nimbra.db_of(&nimbra.account_id).expect("the kept mail");
        for i in 0..THREADS {
            let id = format!("t{i}");
            let message = || mail::Provider::thread(&*fake, &id).unwrap().remove(0);
            let (mut old, mut reply) = (message(), message());
            old.message_id = format!("<old{i}@x>");
            old.timestamp_ms -= 1_000;
            old.bin = Some(mail::Bin::Trash);
            reply.message_id = format!("<reply{i}@x>");
            reply.bin = None;
            assert!(db.keep_thread(&id, vec![old, reply]).unwrap());
        }
    });
    nimbra.update(cx, |nimbra, cx| nimbra.select_mailbox(View::Trash, cx));
    settle(cx);
    let asked = fake.downloaded.load(SeqCst);
    click(&nimbra, cx, FAR);
    settle(cx);
    nimbra.read_with(cx, |nimbra, _| {
        for (row, mail) in nimbra.mails.iter().enumerate().take(FAR + 2).skip(FAR - 1) {
            assert!(mail.loaded, "row {row}");
            assert_eq!(mail.header.message_id, format!("<old{row}@x>"));
        }
    });
    assert_eq!(fake.downloaded.load(SeqCst), asked);
}

#[test]
fn a_window_whose_mailbox_was_left_still_gets_its_message_from_this_mac() {
    let mut app = gpui::TestAppContext::single();
    let (_one, fake, nimbra, cx) = kept_inbox(&mut app, |_| {});
    let asked = fake.downloaded.load(SeqCst);
    let id = format!("t{FAR}");
    nimbra.update(cx, |nimbra, cx| {
        nimbra.select_mailbox_now(View::Trash, cx);
        assert!(nimbra.row_of(&id, &nimbra.account_id).is_none());
        nimbra.load_body(id.clone(), nimbra.account_id.clone(), cx);
    });
    settle(cx);
    nimbra.read_with(cx, |nimbra, _| {
        let row = nimbra.row_or_cached(&id, &nimbra.account_id);
        assert!(row.is_some_and(|row| row.loaded && !row.body.is_empty()));
    });
    assert_eq!(fake.downloaded.load(SeqCst), asked);
}

#[test]
fn a_row_says_who_wrote_last_before_its_messages_are_read() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = kept_inbox(&mut app, |thread| {
        let met = |from: &str, to: &str, sent: bool| mail::Met {
            from: mail::Person {
                name: String::new(),
                address: from.into(),
            },
            to: vec![mail::Person {
                name: String::new(),
                address: to.into(),
            }],
            sent,
            ..Default::default()
        };
        thread.message_count = 2;
        thread.labels.push("SENT".into());
        thread.message_labels = vec![vec!["INBOX".into()], vec!["SENT".into()]];
        thread.sender_address = "me@example.com".into();
        thread.people = vec![
            met("mira@example.org", "me@example.com", false),
            met("me@example.com", "mira@example.org", true),
        ];
    });
    nimbra.read_with(cx, |nimbra, _| {
        let row = &nimbra.mails[FAR];
        assert!(!row.loaded && row.header.from.address.is_empty());
        assert!(crate::data::own_copy(row));
        assert!(nimbra.sent_last(FAR), "a reminder waits for an answer");
        let own = ["me@example.com".to_string()];
        assert_eq!(
            super::finder::related_person(row, &own),
            Some("mira@example.org")
        );
    });
}

#[test]
fn a_sender_is_blocked_from_the_list_and_unblocked_by_undo() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = kept_inbox(&mut app, |thread| {
        let from = mail::Person {
            name: String::new(),
            address: thread.sender_address.clone(),
        };
        thread.people = vec![mail::Met {
            from,
            ..Default::default()
        }];
    });
    let blocked = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |nimbra, _| {
            let store = nimbra.store.as_ref().expect("the account's store");
            crate::blocking::load(store).senders
        })
    };
    nimbra.update(cx, |nimbra, cx| {
        nimbra.selected = FAR;
        assert!(!nimbra.mails[FAR].loaded);
        nimbra.toggle_block_from(None, cx);
    });
    settle(cx);
    assert_eq!(blocked(&nimbra, cx), [format!("t{FAR}@example.com")]);
    nimbra.update(cx, |nimbra, cx| nimbra.undo(cx));
    settle(cx);
    assert!(blocked(&nimbra, cx).is_empty());
}

#[test]
fn proton_rows_get_their_previews_from_their_messages() {
    let mut app = gpui::TestAppContext::single();
    let fake = Fake::new("me@proton.me");
    let now = chrono::Utc::now().timestamp_millis();
    for i in 0..THREADS {
        let at = now - (i as i64 + 1) * 60_000;
        fake.add_message(&format!("t{i}"), &format!("m{i}"), &["INBOX"], at);
    }
    // As Proton lists them: without a snippet.
    for thread in fake.threads.lock().unwrap().iter_mut() {
        thread.snippet.clear();
    }
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&fake));
    settle(cx);
    let without = |nimbra: &Nimbra| {
        let mails = nimbra.mails.iter();
        mails.filter(|mail| mail.preview().is_empty()).count()
    };
    nimbra.update(cx, |nimbra, cx| {
        assert!(nimbra.mails.len() == THREADS && without(nimbra) > 0);
        nimbra.settings.accounts[0].proton = true;
        fake.offline.store(true, SeqCst);
        cx.notify();
    });
    settle(cx);
    // Offline: left for later, not taken for read.
    nimbra.update(cx, |nimbra, cx| {
        assert!(without(nimbra) > 0);
        fake.offline.store(false, SeqCst);
        nimbra.previews = Default::default();
        cx.notify();
    });
    settle(cx);
    nimbra.read_with(cx, |nimbra, _| {
        assert_eq!(nimbra.mails[FAR].preview(), format!("Snippet m{FAR}"));
        assert!(!nimbra.mails[FAR].loaded);
        assert_eq!(without(nimbra), 0);
    });
    // Kept with the mail: a list read again has them, with nothing fetched.
    let asked = fake.downloaded.load(SeqCst);
    nimbra.update(cx, |nimbra, _| nimbra.previews = Default::default());
    list_again(&nimbra, cx);
    nimbra.read_with(cx, |nimbra, _| assert_eq!(without(nimbra), 0));
    assert_eq!(fake.downloaded.load(SeqCst), asked);
}
