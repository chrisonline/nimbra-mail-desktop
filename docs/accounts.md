# Connecting your mail

Nimbra works with Gmail and Google Workspace, Outlook.com and Microsoft 365, Fastmail and any JMAP server, Proton Mail, and any IMAP account. Add one from the welcome screen, or later from **Settings › Accounts**.

- [Gmail](#gmail)
- [Gmail while Google reviews Nimbra](#gmail-while-google-reviews-nimbra)
- [Proton Mail](#proton-mail)
- [Other providers](#other-providers)
- [Several accounts](#several-accounts)

## Gmail

The builds on the Releases page sign in to Google and Microsoft as they are. The steps below are for building Nimbra yourself.

1. In Google Cloud Console, create a project, enable the Gmail API, and create an OAuth client of type "Desktop app". Keep the consent screen in Testing mode and add yourself as a test user.
2. Put the client in `~/.config/nimbra/oauth.env` (mode 600), never in the repo:

   ```sh
   NIMBRA_GOOGLE_CLIENT_ID=...
   NIMBRA_GOOGLE_CLIENT_SECRET=...
   ```

3. `cargo run`, then click **Google** on the welcome screen (or, while [Google's sign-in is closed to new accounts](#gmail-while-google-reviews-nimbra), **Use Google sign-in** under the Gmail form). Google opens in your browser.

Nimbra asks for the `gmail.modify` scope only. It covers reading, archiving, labelling and sending; it does not allow permanent deletion (the first permanent delete in Trash asks Google for that permission, and every one asks for confirmation). Nimbra sends only when you press Send. Signing in again takes only that same Google account: another one picked in the browser is refused before anything is saved.

Your Google profile photo comes from the People API (turn it on in your Cloud project), which tells your own photo from the letter Google draws.

### Account pictures

Each account shows a picture in the sidebar, the composer's From and Settings: the one you chose, else your provider's profile photo (Google's, or Microsoft's for Outlook and Microsoft 365), else the photo on your own card in Apple Contacts when it lists the account's address and [Apple Contacts](#apple-contacts) is on (read on this Mac; Gravatar is then not asked), else the Gravatar of your address while **Gravatar** is on in **Settings › Appearance › Profile Pictures**, else your initial. Click an account's picture in **Settings › Accounts** to choose one of your own: a PNG, JPEG, GIF or WebP of at most 1 MB for that account, kept encrypted on this Mac, sent nowhere, and kept when you clear the mail kept on this Mac. Hovering a chosen picture shows an × in place of the provider's badge, which removes it and shows the provider's again. A Microsoft account signed in before Nimbra asked for your profile shows its photo once you sign in to it again: **Sign in again** in its row opens Microsoft in your browser, from the main window.

Your own mail wears your account's picture: in Sent, Drafts and anything waiting to be sent, and on your own messages in a conversation. Mail that arrives with your address in its From shows it only when it passed DMARC, so a forged message from "you" never looks like yours. This uses what is already on this Mac: nothing is asked of the network for it.

## Gmail while Google reviews Nimbra

Nimbra's Gmail sign-in asks for restricted scopes, so Google reviews it (and a yearly CASA security assessment) before it is open to everyone. Until that's done, Google lets at most **100 people ever** grant Nimbra access. The cap covers the project's whole life and never resets: anyone who signs in once keeps their place, including test accounts. In December 2026 it stood at 97 of 100. Once it's full, Google shows its own "reached its user cap" page and never sends the browser back to Nimbra.

So new Gmail accounts are added with an [app password](https://nimbra.me/help/app-passwords#gmail), over IMAP and SMTP, while `GOOGLE_SIGN_IN_FOR_NEW` in `src/add_account.rs` is `false`:

- **Welcome screen.** With no account yet, it shows the same cards as Add account: **Google** opens the Gmail form, **Microsoft** opens Microsoft's sign-in, and **Another address** opens the form for any other address. Back (or Escape) on a form returns to the cards.
- **Add account.** The **Google** card opens the Gmail form instead of Google's page: the address, an **App password** field and a **How?** link to the steps. Gmail's servers are known, so none are asked for. **Back** goes back to the cards. Settings › Accounts › Add account works the same way.
- **A Gmail address with no password** asks for the app password, with **How?**, instead of opening Google's page.
- **Signed in with Google before?** Under the Gmail form, **Use Google sign-in** opens Google's page as before. Someone who has granted Nimbra access before takes no new place under the cap. While Nimbra waits on Google's page from the welcome screen, **Stuck on Google's page? Use an app password** gives up on it and opens the Gmail form.
- **Sign in again** for an account that signed in with Google keeps using Google's page: it's already counted.

App passwords need 2-Step Verification on. Work and school accounts, accounts with Advanced Protection, and accounts that use only security keys can't make one, so a new Google Workspace account can't be added until the review is done.

Keep the last places for Google and the CASA lab, which may need to sign in during the review: test with accounts that have signed in before. When Google has verified Nimbra, set `GOOGLE_SIGN_IN_FOR_NEW` to `true`. The Google card, the welcome screen and a Gmail address with no password go back to Google's page, and this section can go.

## Proton Mail

**Add account › Proton Mail** signs in to Proton itself, without Proton Mail Bridge. Type your address and password. Proton may then ask for more, one step at a time:

- **A CAPTCHA.** Nimbra's button opens Proton's page in your browser. Solve it there, then come back and select **Add**.
- **A code it sends you,** to an address or number kept with your account.
- **A code**, if the account has two-step sign-in: the one your authenticator app shows. An account with only a security key can't sign in here yet.
- **The mailbox password**, if the account has two passwords.

The password is never sent: Proton gets proof that you know it. The keychain keeps Proton's session and what unlocks your keys, not the password, and mail is decrypted and encrypted on this computer. A list shows the start of each message once it has been downloaded, as Proton can't send it. Your folders and labels show in sections of their own, and the account's other addresses can be sent from. When Proton ends the session, Nimbra asks you to sign in again.

Not yet: checking a sender's signature, and searching the text of mail that isn't on this computer (Proton can't read it, so its search covers subjects and people). An account that uses Bridge keeps working as it is, as an IMAP account.

## Other providers

**Add account** takes Google, or any address with a password (Zoho, iCloud, Fastmail, Yahoo, a company's own server). A Gmail or Google Workspace address can also be added this way with an [app password](https://myaccount.google.com/apppasswords), over IMAP and SMTP; Nimbra says so if Google wants one rather than your Google password. Yahoo and AOL take only an app password, never the account's own; when theirs is turned down, Nimbra says so, and its **How?** link opens [the steps for each provider](https://nimbra.me/help/app-passwords). Nimbra finds the servers from the address (or you type them), checks that both take the password, and keeps the password in the keychain. A custom domain hosted at Google, Microsoft or Zoho is recognised from its mail (MX) records.

Fastmail, and any server with JMAP (Stalwart and others), works under **Another address**. Fastmail takes the address and an API token in place of the password ([Fastmail's page for one](https://app.fastmail.com/settings/security/tokens); give it Mail, and Email submission to send). Other servers take your password, or an app password or API key where the server makes them, all in the one field. Nimbra finds the JMAP session from the address: Fastmail's for its domains and for a domain whose mail Fastmail runs, else where the domain's `_jmap._tcp` record points, the domain's own `.well-known/jmap`, or its `mail.` server. A server of another organization than the address's, named only by DNS or reached through a redirect, is shown by name, and Nimbra sends it nothing until you agree to it. When it can't be found, **Set up manually** under the form opens the server fields, where the **Protocol** switch picks **IMAP** or **JMAP**; for JMAP, type the server (a host name or its session URL) and the user name. A server of another organization typed there is shown by name too. It checks that the token or password can read and send as that address, and keeps it in the keychain. Under an auto-detected JMAP form, **Use IMAP instead** (**Use a password instead** for Fastmail) adds the account over IMAP. When a token is revoked or a password changes, **Sign in again**, or **New token** in Settings › Accounts, asks for whichever the account uses.

Such an account's folders are its labels and archiving moves to its Archive folder. New mail arrives at once where the server can say so (IMAP IDLE), and only what changed is asked for (CONDSTORE).

### Mailbox behaviors

An account's page in **Settings › Accounts** (its pencil) has **Mailbox behaviors**: which of its folders are Archive, Trash, Spam, Sent and Drafts, each **Server default** until you pick one (a Gmail account picks only Archive, which can also add a label). An IMAP account whose server has no Sent folder says so in the notice after each message it sends, and the notice's **Choose Sent folder** button opens this. Until then, Nimbra keeps a copy of each message sent (encrypted, on this Mac, for up to 14 days); once you pick a folder, it files the copies there at once, without sending anything again.

Mailboxes shared with you, such as a team's or a colleague's that you were given access to on the server, show under **Shared** in the sidebar, after the account's own folders: one row per mailbox, which folds its folders away, with its Inbox, Drafts, Sent, Archive, Spam and Trash first and its other folders under them. That works on JMAP servers (each mail account the session lists besides your own) and on IMAP servers with shared folders (the "other users" and "shared" namespaces). In a shared mailbox you can read and reply (from your own address), mark read or unread, star, archive with Done, delete, report spam and move mail between that mailbox's own folders. Its mail stays there: it is not in All inboxes, your Inbox, Sent, Drafts, Done, All Mail, Starred or search, nor in the unread badge or notifications. Not yet: moving mail between your own folders and a shared mailbox, or between two shared mailboxes.

An IMAP account signed in with a password can switch to JMAP when its server offers it. Open the account in **Settings › Accounts** (its pencil) and select **Check for JMAP** in Sign-in: Nimbra asks the server only then, never on its own. If the server has JMAP, select **Switch to JMAP** to open the sign-in form; otherwise the row says so, and you can check again. Finish queued work, scheduled sends and snoozes first. Sign in to switch: the account keeps its place, aliases and signatures, the IMAP sign-in and the mail kept for it are removed from this device, and Nimbra downloads the mail again. If you use Assistants, grant access again for the switched account.

Outlook.com, Hotmail and Microsoft 365 sign in with Microsoft in the browser (the **Microsoft** card in Add account). That needs `NIMBRA_MICROSOFT_CLIENT_ID` (an app registered with Microsoft) in `~/.config/nimbra/oauth.env`; the sign-in is kept in the keychain, and IMAP and SMTP use it (XOAUTH2).

## Apple Contacts

**Settings › Privacy & Security › Apple Contacts** is off until you turn it on. Turning it on asks macOS for permission to read your contacts, the first time only. While it is on, Nimbra uses their names, addresses and photos to suggest people as you write, to find them in search, and to show their photo on mail that passed DMARC; the photo on your own card becomes an account's picture when its provider has none. Contacts are read on this Mac and never sent anywhere; Nimbra never syncs contacts from Google, Microsoft or any other server. They are read again moments after Contacts changes, and when Nimbra comes to the front (every 15 minutes at most).

The row says how many contacts are kept, or what is wrong in a full sentence: if macOS was told no, **Open System Settings** goes to Privacy & Security › Contacts to allow it; if they could not be read, **Try Again** reads them again. What Nimbra keeps from your contacts is encrypted like your mail, and deleted when you turn the switch off, when you take the permission away in System Settings, when you choose **Clear mail kept on this Mac** in Privacy & Security, and when you sign out of your last account (the last two also turn the switch off).

## Several accounts

Switch from the Accounts list in the sidebar. Each account has its own sign-in in the keychain and its own encrypted store and key; Sign out removes only that account. Signing out of, or removing, a Google account also ends Nimbra's access at Google, so Nimbra leaves the Third-party apps list in your Google Account (on every Mac where that Google account is in Nimbra, which then asks to sign in again). With several accounts, **Settings › Composing › Send new messages from** picks the account a new message is written from on All inboxes and from links in other apps (the first account until you pick one); its profile is at the bottom of the sidebar. In a single account, a new message is from that account's own address. Drag an account by its handle in Settings › Accounts to change the order the sidebar and From list them in.

To stop using an account for a while without signing out, turn it off with the switch beside it in **Settings › Accounts**. Nimbra then stops checking it: it leaves the sidebar, All inboxes, search, the From list, notifications and the Dock badge, and new messages are not sent from it. Its sign-in, the mail kept for it and its settings (signatures, color, aliases) stay on this device, and it keeps its place in the list. Turn the switch on again and it is connected and checked again, so whatever arrived meanwhile comes in. The last account that is on can't be turned off, and an account with a message still being sent waits until it is sent. Turning off the account shown switches to another first, so changes made offline wait in its store until it is on again. Adding the same address again with the same kind of sign-in (Google, Microsoft, a password or JMAP) turns it back on. Signing out of the only account that is on turns the first account that is off back on and shows it. **Clear mail kept on this Mac** in Privacy & Security clears the mail of accounts that are off too. Whether an account is off stays on this device: a settings backup carries the account, but importing it turns nothing off or on.

With two or more accounts the sidebar adds **All inboxes**: every account's inbox merged, newest first, loading further as you scroll. Every account is checked for new mail and notifies, snoozes and scheduled sends run for all of them, and the Dock badge counts them all. In All inboxes, actions and replies go to the message's own account; labels stay per account.

To keep work and personal mail apart, group your accounts into Spaces: the sidebar, All inboxes, search and the From list then show only the accounts of the Space that is open, while every account keeps getting its mail. An account's page in **Settings › Accounts** picks its Space. See [Spaces](guide.md#spaces).
