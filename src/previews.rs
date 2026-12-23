//! Previews on Proton rows. Proton cannot read the mail it keeps, so its lists have no
//! snippets: a row's preview is its latest message's own text (`listing::Row::preview`).
//! The background fill brings every conversation's messages in time; the rows shown do not
//! wait for it. Theirs are read from the mail kept here, or fetched and kept, in the
//! background, a few at a time, top first.

use super::*;
use nimbra_core::listing::Row;
use nimbra_core::mailstore::MailStore;
use std::time::Instant;

/// Rows read at once: few, so the first of them show soon.
const RUN: usize = 10;

/// How long an account is left alone after one that could not be fetched (offline, or told
/// to slow down).
const AGAIN: Duration = Duration::from_secs(60);

/// What was asked for (`Nimbra::ask_previews`).
#[derive(Default)]
pub(super) struct Previews {
    /// Threads read, by account and date: a new message changes the date.
    asked: HashSet<(String, String, i64)>,
    /// The accounts with a run under way.
    asking: HashSet<String>,
    /// The accounts left alone until then.
    later: HashMap<String, Instant>,
}

/// The previews found, by thread and date, and whether the server can be asked for more now.
struct Found {
    previews: HashMap<(String, i64), String>,
    /// Not read: asked for again later.
    left: Vec<(String, i64)>,
}

/// `rows`' previews: from the messages kept in `db`, or fetched and kept there. Blocking
/// (disk, network).
fn read(client: &mail::Client, db: &MailStore, rows: Vec<Row>) -> Found {
    let mut found = Found {
        previews: HashMap::new(),
        left: Vec::new(),
    };
    for listed in rows {
        let Some(id) = listed.id.clone() else {
            continue;
        };
        let key = (id.clone(), listed.timestamp_ms);
        if !found.left.is_empty() {
            found.left.push(key);
            continue;
        }
        // As it is kept now, if it is still the one listed.
        let kept = db.thread(&id).ok().flatten().filter(|kept| {
            kept.timestamp_ms == listed.timestamp_ms && kept.message_count == listed.message_count
        });
        let in_store = kept.is_some();
        let mut row = kept.unwrap_or(listed);
        if !row.loaded {
            match client.thread(&id) {
                Ok(messages) if !messages.is_empty() => row.fill(messages),
                Err(error)
                    if error.is::<mail::Offline>()
                        || error.is::<mail::SignedOut>()
                        || error.is::<mail::RateLimited>()
                        || error.is::<nimbra_core::quota::Held>() =>
                {
                    found.left.push(key);
                    continue;
                }
                // Gone, or it cannot be read: without a preview.
                _ => continue,
            }
            if in_store && db.keep_content(&row).is_err() {
                eprintln!("nimbra: could not keep a conversation read for its preview");
            }
        }
        let preview = row.preview();
        if !preview.is_empty() {
            found.previews.insert(key, preview.to_string());
        }
    }
    found
}

impl Nimbra {
    /// Reads the previews the rows shown lack, each once per thread and date, one run at a
    /// time for an account (the next once it is answered). Called on every change, so it
    /// costs little when nothing lacks one.
    pub(super) fn ask_previews(&mut self, cx: &mut Context<Self>) {
        if self.is_demo() || !self.settings.accounts.iter().any(|a| a.proton) {
            return;
        }
        let mut runs: Vec<(String, Vec<Row>)> = Vec::new();
        for account in self.settings.accounts.iter().filter(|a| a.proton) {
            let account = &account.id;
            if self.previews.asking.contains(account)
                || self
                    .previews
                    .later
                    .get(account)
                    .is_some_and(|until| Instant::now() < *until)
            {
                continue;
            }
            let lacks = |mail: &&Mail| {
                self.account_of(mail) == account
                    && mail.preview().is_empty()
                    && mail.id.as_ref().is_some_and(|id| {
                        let key = (account.clone(), id.clone(), mail.timestamp_ms);
                        !super::composer::made_up(id) && !self.previews.asked.contains(&key)
                    })
            };
            let run = self.mails.iter().filter(lacks).take(RUN);
            let run: Vec<Row> = run.map(|mail| Row::clone(&mail.row)).collect();
            if !run.is_empty() {
                runs.push((account.clone(), run));
            }
        }
        for (account, run) in runs {
            let (Some(client), Some(db)) = (self.client_for(Some(&account)), self.db_of(&account))
            else {
                continue;
            };
            for row in &run {
                let id = row.id.clone().unwrap_or_default();
                let key = (account.clone(), id, row.timestamp_ms);
                self.previews.asked.insert(key);
            }
            self.previews.asking.insert(account.clone());
            cx.spawn(async move |this, cx| {
                let found = cx
                    .background_executor()
                    .spawn(
                        async move { nimbra_core::quota::background(|| read(&*client, &db, run)) },
                    )
                    .await;
                this.update(cx, |this, cx| {
                    this.take_previews(&account, found);
                    // Also with nothing found: the next run is asked for on this change.
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
    }

    fn take_previews(&mut self, account: &str, found: Found) {
        self.previews.asking.remove(account);
        if found.left.is_empty() {
            self.previews.later.remove(account);
        } else {
            let until = Instant::now() + AGAIN;
            self.previews.later.insert(account.to_string(), until);
        }
        for (id, at) in found.left {
            self.previews.asked.remove(&(account.to_string(), id, at));
        }
        let shown = self.account_id.clone();
        for mail in &mut self.mails {
            if mail.account.as_deref().unwrap_or(&shown) != account || !mail.preview().is_empty() {
                continue;
            }
            let key = (mail.id.clone().unwrap_or_default(), mail.timestamp_ms);
            if let Some(preview) = found.previews.get(&key) {
                mail.decrypted_preview = Some(preview.clone());
            }
        }
    }
}
