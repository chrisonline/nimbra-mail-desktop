# Nimbra changelog

## [Unreleased]

### New
- **Open a PDF or a photo with a click on Windows and Linux.** A click on a PDF's or an image's attachment opens it in your computer's own viewer, from a private copy that is cleared at the next launch, instead of saving it first and finding it in its folder. A file whose contents aren't what its name says is not opened. Thanks, [chrisonline](https://github.com/chrisonline).

## [0.1.78] - 2026-12-20

### New
- **Drag recipients between To, Cc and Bcc.** Drag an address's pill from one of To, Cc and Bcc onto another to move it there, instead of typing it again and taking it off where it was. Dropping it on the Cc Bcc button opens those fields and puts it in Cc.

### Changed
- **Sign out signs you out of this device only.** Signing out of a Gmail account also ended its sign-in at Google, which signed that account out of Nimbra on your other computers too. Now it only forgets the account on the device you sign out on. To end Nimbra's access everywhere, remove it under Third-party apps in your Google account.
- **The download note moves from the start.** While Nimbra is still finding your conversations, before it knows how many there are, the "Downloading mail" note above Settings now counts them as they come in instead of showing an empty bar.
- **The message you write follows your mail text size.** What you type in a new message, a reply or a forward now shows at the text size picked in Settings › Appearance or with the Aa button, as the emails you read do, and ⌘+, ⌘- and ⌘0 (Ctrl on Windows and Linux) change it while you write. Only how it looks to you changes: the message you send is the same at any size.

### Fixed
- **Emails scroll smoothly in full screen on a Mac.** With Nimbra in full screen, in the main window or a message's own window, an email jumped up and down as it scrolled, apart from the rest of the conversation. It now moves with it.
- **Move to and Add a label open on hover on Linux.** In a conversation's right-click menu, resting the pointer on Move to or Add a label now opens its list beside the menu, as on a Mac, instead of only on a click that put the list in the menu's place.
- **An expired sign-in no longer deletes your downloaded mail.** When an account's sign-in expired or was ended elsewhere, Nimbra deleted the mail it kept for it, so signing in again downloaded it all over. It now keeps it, and signing in again picks up where it left off. Only Sign out or removing the account deletes it.
- **Picking a suggested address closes the list.** In a message written in a window of its own, the list of suggested people stayed open after you picked one, showing the address you had just added, until you clicked elsewhere. It now closes as soon as you pick.

## [0.1.77] - 2026-12-20

### New
- **Keep only a week or a month of mail on this device.** "Keep mail on this Mac for" in Settings › Privacy & Security, and on each account's page, now also offers 1 week and 1 month, for big mailboxes you'd rather not copy in full. Mail older than that is removed from the device at once and its space given back; it stays on the server and still loads from there when you scroll back to it.

### Fixed
- **A Space's labels are all there the first time you open it.** The first time you opened a Space after starting Nimbra, its labels came in one by one, pushing the rows below them down, and its first moment could show only one account's labels. Every account's labels and counts are now read at launch, before its accounts connect, so each Space shows them all from the start, and a label added later on the server slides into place.
- **A pull to refresh settles back in place.** After pulling the list down at its top and letting go, the rows came to rest a little lower than before, and the day heading jumped as you then scrolled. On a Mac, the trackpad's glide after letting go could also scroll the list while the strip closed. The list now settles exactly where it was, whether the pull checked for mail or not.

## [0.1.76] - 2026-12-20

### New
- **Show one email light in the dark theme.** A message's ⋯ menu has a new Appearance switch in the dark theme: it shows just that email light, as its sender made it, while the rest stays dark, and flips back with the menu still open to compare. The menu is now grouped with lines, with View source and Copy Nimbra link (as Copy link is now called, since its link only opens in Nimbra) moved down beside Print. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Spaces: group your accounts.** Put your accounts into Spaces, such as Work and Personal, and switch between them at the bottom of the sidebar, by swiping across the sidebar with two fingers, with ⌃1 to ⌃9 (Alt+1 to Alt+9 on Windows and Linux), ⌃⇥, or the command palette. A Space shows only its own accounts in the sidebar, All inboxes, search and the From menu, and its color tints the sidebar. Switching is instant and opens the Space where you left it, its rows sliding in from the side. Every account still gets its mail and notifies, unless you mute its Space, and a dot shows which other Spaces have unread mail, in grey for a muted one. Make and arrange them with the + in the sidebar, a Space's right-click menu, or Settings › Spaces. The switcher is there from the start, with Home for all your accounts and a + to make your first Space; hide it from Home's right-click menu or Settings › Spaces. Until you make a Space nothing else changes. A new, empty Space offers to add an account straight into it or to move one in from another Space. A backup from Settings › General keeps your Spaces, and importing one brings them back at once.
- **List rows name the people in a conversation.** A conversation's row now names up to two of the people writing in it and counts the rest ("Ana, Ben +2"), with their two pictures stacked; you come last, as Me. In Sent and Drafts it names who you wrote to. The number of messages now sits in a small pill beside the names. Conversations kept from before name their sender as before until they're next updated. Thanks, [kwinchester531](https://github.com/kwinchester531).

### Changed
- **The sun turns into the moon on Inbox zero.** When the sun sets at six in the evening with Inbox zero open, it now turns into the moon where it set: a shadow slides across it and leaves the crescent while its light cools to moonlight. At six in the morning the moon turns back into the sun the same way. Before, the swap happened suddenly, and only once something else redrew the screen. Reduce Motion skips the animation.
- **Switching accounts is instant.** Going back to an account you've already opened shows it straight away, as you left it: the same mailbox, list, picked conversation, scroll position, labels and counts, while it catches up in the background. Nimbra now reuses the connection and mail it already keeps open for every account instead of signing in and opening its mail again, and new mail is watched for in the account you switched to right away.
- **The Dock badge leaves out muted accounts and Spaces.** An account muted in Settings › Notifications, or in a muted Space, no longer adds to the number on Nimbra's icon. Its unread still shows inside the app, and turning notifications off for the whole app keeps the badge as it was.
- **Esc puts back what you're dragging.** Press Esc while dragging an account, a mailbox or a card to let go of it, and it glides back to where it was.
- **Empty screens read as one block.** The big title on an empty mailbox, beside the list before you open a conversation, and on the sign-in and status screens now sits closer to the line under it.
- **Nimbra is now GPL-3.0.** The source stays open, and so must any copy someone builds on it. You can still use Nimbra, change it and share it freely; versions before this one stay MIT.

### Fixed
- **Your account looks the same everywhere.** An account without a picture showed the first letter of its address in the sidebar, Settings and the account menus, a grey letter instead of your picture beside a conversation's subject, and your own messages a colour of their own. It now shows your picture wherever you have one, else the initials of the name you send with (Settings › Composing), else its nickname's, else the address's first letter, always in the same colour.
- **Scheduled and Drafts say what waits there.** Beside the list, before you open a conversation, Scheduled said "Nothing unread." even with messages waiting to go. It now says that messages you Send later wait there, and Drafts that messages you started wait until you send them.
- **Initials sit in the middle of their circle.** The letters in an account's or a sender's circle sat a little high or to the left of its middle, by up to a pixel and a half. They're now centred.
- **View source opens from a message's details in the main window.** The View source button in a message's details did nothing in the main window. It now opens the source there too, as it does in a message window. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **View source finds a message the server renumbered.** When a message had moved or been renumbered on the server since you opened it, View source and Copy source said it wasn't there any more. They now find it again by its Message-ID. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Move to and Add a label take a click.** In a conversation's right-click menu, when Move to or Add a label was opened by pointing at it, clicking a mailbox or label in its list closed both menus before the click landed. The menu now stays open until you choose. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Undo of a move to a label takes it out of that label.** After moving a conversation to a label and pressing Undo, it came back to the inbox but went on showing in the label's mailbox for a while. It now leaves the label's mailbox too. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **The latest message keeps its sender's picture after a discarded reply.** After you discarded a reply you had started in a conversation, its latest message showed your own picture beside the sender's name until the next check. It now shows the sender's own picture. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **A reply's draft no longer shows as sent on IMAP accounts.** On IMAP accounts, a reply's saved draft showed in its conversation as if it had been sent, even after Undo took the send back. The conversation now leaves it out while you write it and while you can still undo. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Actions lists messages waiting to be sent while offline.** Offline, the pill said a change was waiting while Actions said nothing was waiting to go out. Messages waiting to be sent now have a row of their own in Actions, and the pill counts actions waiting, as Actions does. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **All inboxes shows every account's mail when you go back to it.** After turning an account on or off, going to All inboxes could leave out an account's mail for up to half a minute, until the next check for new mail, when that account's Inbox held only older mail or had never been opened on its own. All inboxes now checks every account straight away when it doesn't have them all.

## [0.1.75] - 2026-12-19

### New
- **Space can open the next unread.** A new switch in Settings › Reading, off by default: at the end of a message, Space moves on to the next unread conversation below the open one, as in Thunderbird. The press that reaches the end only pages; the next one moves on. Thanks, [kzssc](https://github.com/kzssc).
- **Classic Inbox zero is back, as a choice.** Settings › Appearance › Inbox Zero now lets you pick between the sun and the moon and Classic: the big "Inbox zero." headline in Instrument Serif under the starry sky, with the line of the day in its italic, as before 0.1.74. Instrument Serif is used only there, and languages it doesn't cover, such as Russian, Greek, Chinese, Japanese and Korean, get a serif of their own from the system. Thanks, [jab098](https://github.com/jab098), for the idea.
- **File a conversation from its right-click menu.** Right-click a conversation in the list and point at Move to or Add a label (or press → or Return on it) to move or label it without opening it; with several picked, it files them all, and what you're reading stays open. In the Labels and Move to lists, → and ← now show and fold away the labels inside a label. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **View, copy and save a message's source.** A message's ⋯ menu and its details, the Message menu and the command palette now open its raw source (the whole message, with just its headers a click away), and copy it or save it as an .eml file. Thanks, [Tsopic](https://github.com/Tsopic).

### Changed
- **Windows stand out from each other on GNOME.** On GNOME, where Nimbra draws its own window frame, every window now has a soft shadow and a thin border, so Settings or a message window over the main window no longer blends into it. Thanks, [MovinVinusandha](https://github.com/MovinVinusandha), for the idea.
- **One word for a conversation, in every language.** Nimbra now says "conversation" everywhere it said "thread", in keyboard shortcuts, the list, the reading toolbar and Actions, and each language uses one word for it throughout instead of two or three.
- **Nimbra hands freed memory back on Linux.** Large blocks of memory are now returned to the system as soon as they're freed, and fewer memory pools are kept, so Nimbra holds on to less memory over a long session on Linux. Thanks, [pincetgore](https://github.com/pincetgore).

### Fixed
- **Settings backups keep every setting.** Export in Settings › General › Backup now also saves the message list's layout (reading pane, density, what sets messages apart, starred first, account colors, unread mail standing out, two-line previews), Inbox Zero, scroll bars, keeping Nimbra in the tray or menu bar, where attachments are saved, and your AI choices, and Import brings them back. AI keys stay in your keychain and are never in the file, and a computer you import on asks you again before mail goes to an AI provider. Settings for what assistants may do stay out on purpose.
- **Sidebar rows no longer overlap after dragging them.** On Linux, reordering mailboxes or labels in the sidebar could sometimes leave two rows on top of each other and an empty gap below, until the next drag. Thanks, [MovinVinusandha](https://github.com/MovinVinusandha), for the report.
- **Drafts no longer shows a draft that isn't there.** After sending a reply or discarding a draft, Drafts in the sidebar could keep showing 1 until you opened it, because Gmail's own count of drafts takes a few seconds to catch up. Nimbra now checks that count again shortly after a draft goes away.
- **Quoted emails stay dark in a reply on the dark theme.** In the dark theme, the email quoted under a reply no longer shows white boxes where the original sat on a white table, as many Outlook signatures do: they take the page's colour, as when you read the email. What is sent is unchanged. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Return no longer adds a blank line where a line wraps.** In a new message, pressing Return at the start of a line that only exists because a long sentence wrapped left a blank line before the text that moved down. The text now moves straight onto the next line. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **A snoozed conversation someone replied to doesn't come back twice.** A reply brings a snoozed conversation back to your inbox, but if you were looking at another mailbox or account when it came in, the snooze stayed: the conversation still showed in Snoozed, and came back again at its snooze time, unread, with a second notification. The snooze now ends as soon as the reply arrives.
- **Turkish reads the same everywhere.** Turkish now uses one word for a conversation and one for a reminder throughout the app, with the same apostrophes everywhere, and its README covers themes and every way to install on Linux. Thanks, [alkank](https://github.com/alkank).
- **Gmail accounts over IMAP no longer get stuck offline.** An email with a label Gmail sends in a form Nimbra could not read was skipped, after a slow reconnect each time, and a few of them in the Inbox made it time out and the account show as offline with its changes waiting. Nimbra now reads those labels, and an email it still cannot read in full loads without its labels instead of being skipped.
- **The keyboard keeps working after you click in an email, on Linux too.** After clicking in an email, moving to the next conversation with the arrows or J and K still worked only once on Linux, then no key did anything until you clicked the sidebar. The keys now go back to the list as the next conversation opens.
- **Forget works from the keyboard in Settings › Assistants.** Tab now reaches each assistant's Forget button, and Space or Return presses it, as with the other buttons. Thanks, [pincetgore](https://github.com/pincetgore).
- **Boxes in emails keep their bottom edge on screens scaled by a fraction.** On Linux, with the display scaled to something like 160% on a 4K screen, the bottom border and rounded corners of a box in an email (such as the card in GitHub's notifications) could be missing. Emails are now drawn at the next whole scale and fitted to the screen, so every edge shows.
- **Reminders read the same in Japanese and French.** In Japanese, Remind me if no reply now uses one word everywhere, and in French the hint in an empty Reminders names the menu item as it reads. French and Dutch use curly apostrophes throughout.

## [0.1.74] - 2026-12-19

### Changed
- **The sun and the moon over Inbox zero.** Instead of the words "Inbox zero.", the sun shines over an empty inbox by day and the moon by night, each rising from the horizon as Inbox zero comes up and sitting as high as the time of day puts it, with the stars fading out as the sun climbs. Point at it to see the time, to the second, above the date. The line of the day under the horizon is now set in the date's small capitals.
- **Starred emails show a filled star in the list.** A starred conversation's row now shows a filled star, like the one in the reading toolbar, and it sits level with the sender's name. Thanks, [kwinchester531](https://github.com/kwinchester531).

## [0.1.73] - 2026-12-19

### New

- **Copy a link to an email.** Copy link, in a conversation's right-click menu and in each message's ⋯ menu, copies a link to that email (`nimbra://message/…`, like Apple Mail's `message://` links) to paste into a to-do, a note, an issue or an AI assistant. Clicking it opens the email in Nimbra, in a window of its own. The link is the email's own Message-ID, so it keeps working when the email is archived or moved to another folder, and on any computer where its account is in Nimbra. Assistants get each conversation's link and can read one you paste (`read_link`). A link only ever opens an email, never acts on it. Thanks, [chrisrowe](https://github.com/chrisrowe), for the idea.
- **Put your signature's logo anywhere, beside your text, or full width.** In Settings › Composing › Signatures, Add picture, or dropping or pasting a picture on the signature's text, puts it in at the cursor, between any lines, such as under a separator. Drag it to move it, and click it for its sizes: Small, Best fit, Original size, or the new Full width, which fills the width of the message wherever it's read (pictures in a message get Full width too). Beside text puts the logo in a column of its own with the text after it next to it, both centred, as Outlook, Gmail and Apple Mail show it; a line of text beside a logo stands in its middle. A logo set beside or above the text before keeps its place and can now be edited in the text editor. Thanks, [Dent13](https://github.com/Dent13) and [expamandro](https://github.com/expamandro), for the requests.
- **Two new list options in Settings › Appearance.** Preview on two lines shows the start of an email on two lines under its subject, in the room one line took, so as many emails fit (with Subject on its own line, at the Default density). Account colors runs a thin bar in each account's color down the left of its emails in All inboxes, so you can tell them apart at a glance; an account without a color of its own gets one no other account uses. Thanks, [wbonis](https://github.com/wbonis).
- **Make unread mail stand out.** A switch in Settings › Appearance makes unread mail bold, read mail quieter and the unread dot larger. Thanks, [wbonis](https://github.com/wbonis).
- **Invitations show a calendar in the list.** A conversation with a calendar invitation now shows a small calendar in the list, where the paperclip goes, and in the conversation beside each message that carries one. An invitation alone shows only its calendar; with other files attached, the paperclip shows beside it. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **New accounts start with a "Sent with Nimbra" signature.** A new account gets a one-line signature, Sent with Nimbra, with Nimbra linked to nimbra.me. Change or delete it in Settings › Composing like any signature: it's never put back, accounts you already have keep theirs, and it isn't added when a signature for every account is already set. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Turn an account off without signing out.** A switch beside each account in Settings › Accounts stops Nimbra checking it: it leaves the sidebar, All inboxes, search and notifications, and nothing is sent from it, while its sign-in and the mail kept for it stay on your computer. Turn it on again and whatever arrived meanwhile comes in. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Drop pictures into a message, and size them.** A picture dropped on the text of a message now goes in where you drop it instead of being attached; other files are still attached. Click a picture to size it from the bar under it (Small, Best fit or Original size) or by its corners, give it alt text, or remove it, and drag it to move it within the message. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Scripts can choose which address to write from.** An email link from another app, such as a script, Alfred or Shortcuts, can add `from=` with one of your addresses, an account's own or one of its other addresses, and the new message starts from it, with its signature: `mailto:ana@example.com?from=me@work.example`. An address that isn't yours is ignored, and a link clicked inside an email never chooses. See [Writing and sending](docs/guide.md#writing-and-sending).
- **A message's exact time, to the second.** The date in a message's details (click "to …" under the sender) now shows its seconds, such as 9:41:07, so two emails from the same minute can be told apart. Copy all copies it with the seconds; the list and the conversation keep their short times. Thanks, [Tsopic](https://github.com/Tsopic), for the idea.

### Changed
- **Unread mail stands out in the list.** An unread email's sender and subject are now bolder than a read one's, and its subject as bright as the sender, so new mail shows at a glance. On one-line rows, a faint dash separates the subject from the start of the email. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Plain titles everywhere.** Page titles, the mailbox name over the list, Inbox zero, empty folders, sheets and dialogs are now set in the same sans as the rest of the window, instead of the large serif. The About page and the printed page keep Nimbra's wordmark, and the search panel and command palette show only Nimbra's icon. Thanks, [mhmdxsadk](https://github.com/mhmdxsadk), for the idea.
- **Plain http for writing help only on this computer.** An AI address over plain http:// is now accepted only for localhost and loopback addresses such as 127.0.0.1, no longer for names ending in .localhost. Use https, or localhost, for those. Thanks, [nils-fl](https://github.com/nils-fl).
- **Actions says "Waiting to go online" once.** While you're offline, Actions now says it once in its title instead of under every action and again at the bottom, and a running action's Cancel button lines up with the others. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Conversation actions on the toolbar, message actions on each message.** The reading toolbar now holds what acts on the whole conversation: Done, Delete and Snooze, then Mark as unread, Star, Labels, Move to and ⋯. Reply, Reply all and Forward sit on each message, and its own ⋯ marks it unread from there, forwards it as an attachment, summarizes, translates, prints, blocks its sender, or deletes just that message, with Undo and Restore. Assistants can change single messages too, through the new change_messages tool. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Each message keeps its own translation.** Translating a message from its ⋯ no longer takes away the translation of another one in the same conversation, so you can read two or more side by side. Each stays until you close it with its X or open another conversation, and Esc closes the newest.
- **Moving many conversations at once is quicker.** Archiving, trashing or marking spam on a large selection no longer copies each email's full text for the other mailboxes, so it takes less time and memory. Thanks, [nils-fl](https://github.com/nils-fl).
- **Add an account from a new message.** With no account yet, the composer's From field shows an Add account button that opens Settings › Accounts, instead of an empty picture.

### Fixed
- **Settings points to the right place to block someone and switch the view.** Settings › Privacy & Security now says to block someone from Block in their message's ⋯ menu, where it moved, and Settings › Reading that ⇧V, not V, switches one message between its original formatting and the reader view.
- **Search and the command palette fit a narrow window.** In a window narrower than the panel, both now fit inside it, their lists stop above its bottom edge, the key hints at the bottom show only as many as fit, and Trash and Spam shows its icon alone.
- **Keep emails light in the dark theme, on Linux and Windows too.** Darken emails in dark theme, which leaves emails as their senders made them when it's off, was only shown on the Mac, so on Linux and Windows emails were always darkened. It's now in Settings › Appearance, under Theme, on every platform.
- **The keyboard keeps working after you click in an email.** With the keyboard in an email you'd clicked, moving to the next conversation with the arrows or J and K worked once, then no key did anything until you clicked the sidebar. The keys now go back to the list as the next conversation opens.
- **Long sender names stay inside an email's details.** In the details under a sender (From, To, Cc, Reply-To), a name too long for the card now ends in "…" instead of running past its edge; the address gives way first, and clicking still copies it.
- **A mail server with outdated encryption says so.** Connecting to a server that offers only older encryption Nimbra doesn't use (TLS 1.0 or 1.1) failed with a bare "HandshakeFailure". The error now says the server's encryption is outdated and to ask the mail provider to update it.
- **Settings' signature Preview no longer stays under the text editor.** Going back to Text after Preview in Settings › Composing could leave a grey copy of the signature, with an Edited button, under the editor.
- **The cursor in an empty message or signature lines up with its hint.** It stood a little higher than "Write your message…" and "Write your signature…", and the hint now comes back once everything is deleted.
- **The window buttons show on Windows in dark mode.** With Windows set to dark mode, minimize, maximize and close in the main window's title bar could be invisible, white on a pale bar, though they still worked. The title bar is now the system's usual one, in your light or dark mode, and the sidebar shows its own colour instead of a darker one.
- **Mail an assistant sends carries your name.** A message an assistant wrote and you let it send could go out from your address alone, without the name the account sends with. It now goes out with your name and address, as mail written in Nimbra does.
- **An account that can't be checked no longer empties All inboxes.** When one account couldn't be checked in time, for example on a busy computer, its mail left the list and All inboxes could show Inbox zero with mail still in it. Its emails now stay in the list as they were until it can be checked again.
- **A reply you just sent shows as it went.** Sending a reply right after a change, such as taking its signature off, could show the draft saved before that change in the conversation, as if it were the message, until you opened it again. The email itself went out as you wrote it. The conversation now leaves your draft out while the reply waits to go and shows the sent message as soon as it's sent.
- **Search no longer quits Nimbra on some previews.** A search could crash when the preview of a match was cut right after a no-break space or another wide space. It now starts the preview at the next word. Thanks, [nils-fl](https://github.com/nils-fl).
- **Shortcuts work again after you leave Settings while it waits for a key.** Switching away from Settings while Shortcuts was waiting for a new key left Nimbra's own keyboard shortcuts off until Settings was closed. Leaving Settings now ends the wait. Thanks, [nils-fl](https://github.com/nils-fl).
- **On Linux, a stuck launch no longer blocks the next ones.** A launch that stalled while handing over to the Nimbra already running kept every later one, such as a mailto: link, from reaching it. Each now gets two seconds. Thanks, [nils-fl](https://github.com/nils-fl).
- **Pictures at http:// addresses show in emails.** Images whose address starts with http:// stayed blank, even after Load images. Nimbra now asks for them over https, so they show wherever the sender's server offers it, and nothing is ever loaded unencrypted. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Light divider lines stay visible in dark emails.** In the dark theme, thin grey lines and borders in emails were darkened until they vanished into the background. They now stay visible, as text does. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **A message from another account stays open when a sign-in expires.** When the shown account's sign-in expired while a draft was being saved, an open message from a different account closed with it. Only that account's own message closes now. Thanks, [nils-fl](https://github.com/nils-fl).
- **A message closed before its account connects is no longer lost.** Closing a message right after Nimbra opened, before its account had connected, could drop it. It's now kept and saved as a draft as soon as the account connects, and quitting before then warns you. Thanks, [nils-fl](https://github.com/nils-fl).
- **The last sidebar or app icon change is the one kept.** Two quick changes to the sidebar or the app icon could leave the first one saved. The newest one now always wins. Thanks, [nils-fl](https://github.com/nils-fl).
- **A forgotten assistant loses its tools at once.** Forgetting an assistant in Settings › Assistants MCP while it was connected left its tools working until it reconnected. Its calls are now refused right away, and if Forget can't be saved, the page says so. Thanks, [nils-fl](https://github.com/nils-fl).
- **The assistants' server starts again after a failed start.** If Nimbra's MCP server couldn't start, turning it off and on in Settings › Assistants MCP did nothing until Nimbra restarted. It now tries again. Thanks, [nils-fl](https://github.com/nils-fl).
- **A Mac update counts as ready only once it's fully checked.** An update cut short while it was being prepared could be taken as ready. It now counts only after its signature and version pass, and its signature is checked again right before it replaces Nimbra. Thanks, [nils-fl](https://github.com/nils-fl).
- **A picture that failed to load is tried again.** A remote picture in an email that failed once wasn't asked for again until Nimbra restarted. It's now tried again when you open the conversation, and Nimbra lets go of old pictures once it holds many, so it uses less memory. Thanks, [nils-fl](https://github.com/nils-fl).
- **Actions catches up as soon as you're back online.** Clicking the Offline pill now tries to connect at once instead of waiting up to 15 seconds, and Actions closes once you're back online with nothing left to send, so the Back online notice shows. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **A thread moved to another folder leaves the old one.** On servers that keep each email in one folder, such as Proton Mail Bridge, Move to left the thread in its old folder, with that folder's chip, until the next refresh or until you were back online. It now leaves at once. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Undo in All inboxes puts back the right account's thread.** With the same conversation in two accounts, undoing an action on one could act on the other's copy. Each copy is now undone on its own. Thanks, [nils-fl](https://github.com/nils-fl).
- **Move to says where it moved.** Moving a thread to a label from the inbox showed "Labelled" and then "Marked done". It now shows one notice, Moved to and the label, as dragging does. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Moving a thread out of a folder takes it off the list at once.** On servers that keep each email in one folder, Move to from an open folder left the thread in that folder's list until the next refresh. It now goes at once, and Undo puts it back. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Done reaches the server for older conversations.** On IMAP accounts, Done, or a move out of a folder, on a conversation older than the newest few hundred messages of its folder was taken as already gone, so the mail stayed where it was on the server. It now goes through. Thanks, [nils-fl](https://github.com/nils-fl).
- **Done works on your own mail that comes back to the inbox on Proton Mail Bridge.** On Proton Mail Bridge, and other servers that keep each email in one folder, Done did nothing on a message of your own that came back to the inbox, such as a reply also sent to an address that forwards to you. Thanks, [chrisonline](https://github.com/chrisonline).
- **A sent message's draft leaves Drafts on Proton Mail Bridge.** The draft of a message you sent could stay in Drafts. It's now deleted once the message goes. Thanks, [chrisonline](https://github.com/chrisonline).
- **Linux: no more crash as Nimbra quits.** Nimbra could crash on the way out while it was still saving mail.
- **Each conversation opens at its top.** After you scrolled down an email and then opened another, especially the next one after Done, it could open part-way down, where the last one was. Every conversation now opens at its top.
- **Marking mail done works again after a connection slips.** On IMAP accounts, a connection to the server could fall a reply behind, after which marking mail done, loading the list and checking for mail kept failing for a while. Nimbra now notices, connects again and tries once more.
- **Labels you make in another account stay in All inboxes.** A label made for another account's thread from All inboxes could disappear at the next check. It now stays, and All inboxes no longer pauses to read your other accounts' labels. Thanks, [nils-fl](https://github.com/nils-fl).

## [0.1.72] - 2026-12-18

### New
- **A logo in your signature, from your computer.** In Settings › Composing, Add picture under a signature takes a PNG, JPEG, GIF or WebP and puts it beside your name and details, or above them, in a small, medium or large size. It goes inside every message, so it shows without an attachment and without loading anything from a server, and Nimbra makes it light (100 KB at most) and leaves out what the file carried besides the picture, such as where a photo was taken. Drafts keep it, and backups carry it to your other computers.
- **Drag a folder or label into another.** In the sidebar, hold a folder or label over the middle of another for a moment and drop it there to put it inside, with the folders and labels inside it, as the label sheet's Nest under does; drop it on its section's title to bring it back to the top. Undo takes it back. Let go at once, or near a row's top or bottom edge, and it only changes its place in the list, as before. Thanks, [nils-fl](https://github.com/nils-fl).
- **News about new features, if you want it.** A minute into Nimbra's third launch, a small window asks once whether you'd like a short note when something new lands, sent to the address you choose (your default account's, to start). Say no and it never asks again; say yes and only that address goes to nimbra.me, for the newsletter list. It's never shared or sold, and every email has a link to unsubscribe. Find it again anytime in Settings › About › Get Nimbra news.
- **Gemini in Settings › AI.** Choose Gemini API as the provider and paste a key from Google AI Studio: no address to look up any more. Nimbra picks Gemini's cheapest Flash-Lite until you choose a model, and asks it to think only a little, so translations and summaries come back quickly. Use a key from a Cloud project with billing turned on: on Google's free tier, Google may use what you send to improve its products.
- **Writing help through your own Antigravity.** If Google's Antigravity CLI (1.5.1 or newer) is installed and signed in, choose Antigravity in Settings › AI to use the Gemini models of your Google account, as Claude Code and Codex already work. Nimbra never reads your sign-in and gives it nothing to work with but the text you ask about: any tool it tries ends the answer, and nothing of the session is kept.
- **Choose how long writing help's answers may be.** Settings › AI › Answer length limit sets the most a model may write for one answer: 5,000, 10,000 (the default), 20,000 or 50,000 tokens, its thinking included. When an answer reaches the limit, it's no longer passed off as finished: a warning under it says it stopped early, with Change limit to raise it.

### Changed
- **Writing help's answers are the size of your mail.** A translation or summary above an email now uses the text size you chose for reading (Aa), and a suggestion in the composer the size of what you write, instead of a smaller size of their own. A signature made with writing help leaves its text unsized, so it shows at the size of the email it ends.
- **Refresh in Settings › AI looks like the other buttons there.** The button that lists a provider's models again is now a secondary button, like the rest of Settings, instead of plain text.

### Fixed
- **Switching accounts no longer flashes Inbox zero.** Opening an account whose Inbox was empty when you last looked, and got mail since, showed Inbox zero for a moment before its mail appeared. It now opens straight onto its mail.
- **Backspace takes away an empty first line.** In a message or a signature, an empty line at the very top stayed however often you pressed Backspace on it. It now goes, and the line under it moves up. Undo brings it back.
- **Scrolling over the signature editor scrolls Settings.** In Settings › Composing, turning the wheel over the signature editor scrolled nothing when the editor had nothing more to show. The editor still scrolls while it has more to show; after that, the page does.
- **Settings › About fits a narrow window.** Its buttons and links now wrap onto more rows, centered, instead of running off both sides when the Settings window is narrow.
- **Search finds the mail on this Mac with conversations off.** With Settings › Appearance › Group messages into conversations turned off, a search waited for every account's server, as only conversations were looked up on this Mac. It now finds the messages kept on this Mac at once, so a slow server no longer keeps them from you. Thanks, [wbonis](https://github.com/wbonis).
- **Pick a date always shows its buttons.** On a short window or screen, the calendar for snoozing or reminders ran off the bottom and hid its Snooze and Quick times buttons. The month and hours now scroll, fading out at the edges, with the buttons always under them.
- **A search of every account keeps what this Mac already found.** When one account's server is slow to search (an IMAP server searches each folder on its own) or fails, its matches from the mail kept on this Mac vanished as soon as the faster accounts answered, and stayed gone. They now show at once and stay until that account's server answers with its own results. Thanks, [wbonis](https://github.com/wbonis).
- **Translations and summaries no longer stop partway.** Models that think before they answer, such as Gemini 3 Flash, could spend most of a translation's small allowance thinking, so only its first lines came back, shown as if that were all. Every answer now gets 10,000 tokens by default.
- **No more "Gmail" under Settings before you add an account.** With no account yet, the sidebar's Settings row showed a "G" and the word Gmail, as if a Gmail account were there. It now shows Nimbra's icon with Add account under Settings, and opens Settings › Accounts, where you add one.
- **Forwarding an email that was moved works again.** On IMAP accounts, forwarding an email with attachments after it was archived, moved to another folder or filed by a server rule failed to save or send, as Nimbra looked for it where it had been. It now finds the email where it is.
- **A forward no longer gets stuck when its message is gone from the server.** Forwarding an email whose original had been moved or deleted on the server left a draft you could not save, send or even close without quitting Nimbra. Its attachments are now taken off with a note saying why, so you can save and send the rest. And when closing a draft fails to save it, Nimbra asks again whether to save or discard it instead of trying the same save each time.

## [0.1.71] - 2026-12-17

### New
- **Assistants can attach files to drafts.** Through Nimbra's MCP server, `create_draft` and `update_draft` now attach files from the same account's mail, small text files the assistant writes (plain data such as `.csv`, `.md` or `.ics`, up to 1 MB), and files from your computer where you allow it. Settings › Assistants MCP › Files on this Mac lets assistants take files from one folder you choose, or any file (with a warning), and is off until you choose. Hidden files and what the system and apps keep for themselves are never attached, and the send sheet lists every file before anything goes out.
- **Microsoft 365 shared mailboxes.** In Settings › Accounts, a Microsoft account can add shared mailboxes you have Full Access to, such as support@ or billing@. Nimbra checks with Microsoft that it can open each one before adding it. Each shows under Shared in the sidebar with its Inbox, Sent and other folders, and its mail stays out of your own Inbox, All inboxes and notifications.
- **Lines or stripes between messages.** Settings › Appearance › Between messages can set the list's messages apart with a thin line between them or a faint stripe behind every other one. None, the list as it was, stays the default. Thanks, [nils-fl](https://github.com/nils-fl).
- **The sidebar scrolls while you drag.** Hold a folder, label, account or conversation near the top or bottom of the sidebar and it scrolls, faster the closer you get to the edge, so you can reach a place that was out of view without letting go. Thanks, [nils-fl](https://github.com/nils-fl).

### Changed
- **Writing help looks the same everywhere.** While it works, in the reader's summary card, the composer, Settings › Writing help and the signature editor, it shows the same three pulsing dots, and when it fails the message sits in the usual error box, with Open Settings under it when that's the fix.
- **New signature is a button.** In Settings › Composing › Signatures, New signature is now a framed button at the start of the row, so it no longer looks like one of your signatures, and a new signature's chip is scrolled into view when the row is too long to show it.
- **Writing help's field holds its Make button.** The button sits inside the field, and while writing help works on your signature the field is greyed out without a blinking cursor, as it takes nothing until the answer is in. Its "Writing your signature" line now shows three pulsing dots instead of repeating the sparkles from the header.
- **No more Calendar, Contacts and Notes folders in Outlook accounts.** Microsoft's mail server also lists its calendars, contacts, notes, tasks, Outbox, Sync Issues and Conversation History as folders, which held no mail you could read. They no longer show in the sidebar or in Move to, in your own mailbox or in shared ones.
- **A tidier signature toolbar.** Writing help's sparkles now come first, then its Undo, and Refresh images is a single icon next to Delete instead of a word among the buttons.
- **Shared mailboxes' folders sit under their mailbox.** In the sidebar's Shared section, each shared mailbox's Inbox, Drafts, Sent and other folders are now set in a step under its name, so it is clear which mailbox each belongs to.

### Fixed
- **Pick a date in Snooze opens its calendar on Linux.** On Wayland, choosing Pick a date in the Snooze menu (and in Send later and Change time) flashed the calendar for a moment and closed it, so a snooze could only use the quick times. The calendar now stays open, and so do its months, its hours and the way back to the quick times.
- **A refused Outlook sign-in says why.** When Microsoft's mail server turns down an Outlook or Microsoft 365 sign-in, the message now includes what the server answered, so it is clear whether the account or its access is the problem.
- **Changes in one account no longer wait on another's.** With more than one account, a slow server in one held back the changes you made in the others (Done, labels, moves), so mail marked done could come back to the inbox for a while before it went out. Each account's changes now go out on their own. Thanks, [nils-fl](https://github.com/nils-fl).
- **Long emails stay sharp while you scroll on a Retina screen.** Since 0.1.69 short emails stayed sharp as a conversation scrolled, but longer or wider ones, such as newsletters and bank statements, still turned soft until it stopped. On the Mac an email now scrolls itself instead of a picture standing in for it, so every email stays sharp. Thanks, [huwan](https://github.com/huwan).
- **Quitting on Linux no longer ends in a crash.** On Wayland, closing Nimbra after opening an email ended with WebKit aborting the app as it exited, so the desktop reported a crash (and kept a core dump) on almost every quit. Nothing was lost, since the app had already finished, but the crash reports were real. Nimbra now quits cleanly.
- **Move to and Labels follow One color sidebar icons.** With Settings › Appearance › Sidebar icons set to One color, the Move to and Labels menus still showed every label in its own color. They now match the sidebar. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **The list keeps its place when mail is checked.** Scrolled far down a long mailbox, the list no longer jumps up to newer mail when a check finds something new, and new mail no longer pushes the messages you're reading down. Thanks, [nils-fl](https://github.com/nils-fl).
- **Bigger and smaller text work from the menu and the keyboard.** View › Bigger Text, Smaller Text and Default Text Size, and ⌘+, ⌘− and ⌘0, did nothing while the main window was in front. They now change the size of your emails' text, as the Aa button does.
- **Settings stays in front when you open a list on Windows.** Opening a list in Settings, such as Language, brought Nimbra's main window up over Settings, leaving the list floating on its own. Settings now stays where it was, with the list over it.

## [0.1.70] - 2026-12-17

### New
- **Scroll bars, if you want them.** Settings › Appearance › Show scroll bars puts a thin bar beside the message list, the conversation, the sidebar and Settings whenever they scroll, so you can see where you are. Drag it, or click along it to jump there. Off unless you turn it on.

### Fixed
- **All inboxes stops loading once its mail is there.** Opening All inboxes with a large inbox in any account kept the loading line under the toolbar running for about four minutes, every time, though the list had filled at once, and the accounts were checked again and again meanwhile. The line now goes as soon as the list shows mail.
- **NetEase's built-in folders can't be deleted by mistake.** On a 163.com, 126.com, yeah.net or 188.com account, Nimbra offered to rename or delete folders the server makes itself, such as 订阅邮件 and 广告邮件, and the server then refused with "can't delete system mailbox". They no longer have that menu.
- **Sending works from Microsoft 365 accounts whose address is an alias.** At some workplaces and universities, the address you send from differs from the name you sign in with (`john.doe@` against `jdoe2-c@`). Mail came in, but every message stayed in Drafts unsent, because Outlook's sending server only takes the sign-in name. Nimbra now signs in to it with that name and still sends from your address. For an account added before, choose Sign in again once.
- **Mailflare accounts over JMAP work.** A Mailflare account showed no Inbox, Sent or Trash (Move to Trash said "This mailbox has no Trash.") and could not send, because Mailflare names its mailboxes and sending addresses in a way Nimbra refused. They now show and work as any account's, folders included, and new folders are made where Mailflare allows them. With several Mailflare mailboxes in one account, the first one is the account's Inbox for now.
- **Errors show addresses whole.** An address in an error, such as "This account cannot send from …", lost its @ and read as `userexample.com`.
- **The new app icon reaches Linux tarball installs that update themselves.** A Nimbra installed from the tarball and updated from inside the app kept the old icon in the app launcher, because its updates replaced only the app itself. Updates from this version on bring the icon and the app's store listing along. The update to this version still can't, since the version before it installs it: to see the new icon now, run `./install.sh` from the latest `nimbra-<version>-linux-<arch>.tar.gz`, or wait for the next update.
- **Smooth scrolling on Linux with Wayland.** A mouse wheel moved the list and conversations in one jump per notch, and a touchpad scroll stopped dead the moment your fingers lifted, which looked choppy even on a fast screen. Each notch now glides, and a touchpad flick carries on and slows down as it does in other apps; a touch, a notch or a click stops it. Pull to refresh and swiping a conversation now work with a touchpad on Wayland too.

## [0.1.69] - 2026-12-17

### New
- **Shared mailboxes.** Mailboxes shared with you on a JMAP or IMAP server, such as a team's or a colleague's, now show under Shared in the sidebar, each with its Inbox, Drafts, Sent and other folders, folding away like a label. Read and reply, mark read, star, archive with E, delete and move mail between its own folders. Its mail stays out of your own Inbox, All inboxes, search, the unread badge and notifications. Moving mail between your own folders and a shared mailbox is not there yet.
- **Make your signature by asking for it.** With writing help on, the sparkles in Settings › Composing › Signatures turns the signature's box into a chat: say what you want ("name and title on the left, phone and website on the right, violet accent") and the signature comes in as it will be sent. Ask again to change it, or Undo to go back. Signatures are made to show the same in Outlook, Gmail and Apple Mail, in light and dark, and are cleaned like a pasted one, so nothing in them can run or track who reads them.
- **See what a bulk action is doing, and stop it.** Done, Move to, Trash, Spam, read and star on many conversations at once now show a pill beside All and Unread with how far the action is. Click it for Actions: cancel what has not gone out yet (the conversations go back where they were, a move's label off again), retry the ones the server refused, or undo the last one. Open an action to see each conversation in it, where it is, and why the server refused one, and cancel any still waiting on its own. The Undo pill follows the action too, with Cancel while it runs. Offline, the pill turns amber and Actions lists what waits to go out, each kind with its own Cancel. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **What waits offline in your other accounts shows too.** With more than one account, Actions now lists the changes waiting to go out in every account, not just the one you have open, each marked with its address and with its own Cancel, and the Offline pill counts them all.
- **Minimize and maximize buttons on GNOME.** Where the desktop draws no title bar (GNOME on Wayland, as on Ubuntu), Nimbra's windows had only a close button. They now have the buttons your desktop's settings name, in their order: minimize, maximize and close on Ubuntu. The previous and next conversation arrows sit further from them, so they are no longer pressed by mistake.
- **Mute new mail from one account.** In Settings › Notifications, or on an account's page in Settings › Accounts, turn on Mute new mail notifications for a busy account: its new mail no longer shows a banner or plays a sound, in any of its folders, even in All inboxes or while another account is open. It still syncs, its unread counts and badge still update, and snooze reminders still come. Settings backups keep the choice. Thanks, [Tsopic](https://github.com/Tsopic).
- **Nimbra can be your mail app on Windows.** The installer now registers Nimbra with Windows, so it shows in Settings › Apps › Default apps for email links. Make default in Settings › General opens that page on Nimbra, where Windows has you pick it, and the row shows Nimbra once you have. An email link then opens a new message in Nimbra, in the window already open if Nimbra is running, even from the tray.

### Changed
- **Copied looks like a button.** After you copy a code from an email, Copied keeps the frame of a button instead of plain green text, so it stays clickable to copy again.
- **A new app icon.** The eclipse rises from behind the envelope flap in a soft aurora, edge to edge in the icon's rounded square, light or dark to match your Mac. Tinted and Clear icons show it as a ring over the flap. All the alternate icons in Settings › Appearance › App Icon are redrawn to match, with three new ones: Blue Moon, Lunar Tide and Starlight. The icon is new on Windows and Linux too. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **The open folder shows changes made elsewhere right away.** On an IMAP server that can't report every folder's changes in one go, a folder other than the inbox was checked only every five minutes, even while you had it open, so a message read on your phone could stay unread for minutes. The folder you have open is now checked with every check for new mail, and as soon as you open it. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **The new icon on the sign-in page too.** The page your browser shows after you sign in to Gmail or Microsoft has the new app icon.
- **Send now sits apart from Undo.** On the pill that shows while a message waits to go, Send now is a paper plane after Undo and its shortcut, so a quick click meant for Undo can't send the message instead.

### Fixed
- **Emails stay sharp while you scroll on a Retina screen.** Since 0.1.67, an email's text turned soft while a conversation scrolled and sharpened again a moment after it stopped, hardest on dense text such as Chinese. The picture Nimbra shows in an email's place while it moves is now taken at the screen's full sharpness whenever it fits the same memory as before, which covers most short emails such as notices and receipts; longer ones still soften while they move, as before.
- **The Text tab of a signature with a layout says why it can't edit it.** For a signature with tables or columns, Settings › Composing › Signatures showed an empty editor under Text. It now says the text editor can't keep that signature, with a button to edit it in HTML.
- **System appearance follows Windows.** On Windows, Settings › Appearance › System kept the look Nimbra opened with: dark, even with Windows in light mode, and only the title bar changed when Windows switched. Nimbra now opens in the mode Windows is in and switches between light and dark along with it.
- **Archive from a notification stays in the background.** Archiving a new email with its notification's Archive button brought Nimbra's window in front of what you were doing, or back from hidden, with an Undo pill. It now archives the email and leaves the window where it was. Clicking the notification itself still opens the email in Nimbra.
- **Use IMAP instead works for JMAP servers.** For an address whose server also has JMAP (Stalwart, for one), choosing Use IMAP instead and signing in switched the form back to JMAP and added the account over JMAP anyway. It now signs in over IMAP and SMTP, as chosen.
- **Linux tarball installs no longer update into a Nimbra that can't start.** Since 0.1.66 Nimbra needs the WPE WebKit in the tarball's `lib/nimbra`, but a tarball install of 0.1.65 or older updated itself with its own updater, which copied only the new binary, so Nimbra then failed to start with `libWPEWebKit-2.0.so.1: cannot open shared object file`. Releases now publish the tarball's updates under a new name, so those versions no longer update themselves into a broken one. To fix an install that no longer starts, or to keep getting updates on 0.1.65 or older or on 0.1.66 to 0.1.68, download the current `nimbra-<version>-linux-<arch>.tar.gz` from the releases page, unpack it, quit Nimbra and run `./install.sh`: your accounts and mail stay as they are.
- **A narrow conversation window keeps every button.** In a conversation opened in its own window, Reader view and Show original ran off the edge when the window was narrow. With no room for their words they are now an eye, which says what it does when you point at it.
- **The composer fits a short window.** In a small window, a reply to several people could push Send and the formatting bar out of the bottom of the composer, with no room left to write. The recipients and subject now scroll when there is no room for them, so there is always space to write and Send stays in reach. In a narrow composer, Send later and Send drop their keyboard shortcuts instead of running off its edge.
- **Nothing you do offline is lost.** Labels, moves, Delete permanently and Empty Trash made while offline now wait and go out once the connection is back, as Done and read already did, and a change still on its way when Nimbra quits, crashes or loses power goes out at the next launch. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **An assistant starting Nimbra no longer opens its window.** When Nimbra wasn't running and an assistant used one of its tools through nimbra-mcp, Nimbra started with its window on screen. It now starts hidden, as it does at login.
- **Every conversation in a folder far down the list.** On an IMAP account with more than about 60 folders, a folder past them could list only some of its mail, such as conversations with your reply in Sent. It now lists all of it. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Changes made elsewhere always show.** Some IMAP servers leave a read, a star or a delete out of what they report as changed, so it never showed in Nimbra. Every ten minutes Nimbra now checks the newest messages of each folder against the server, so a missed change still shows. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Conversations off: the first download after updating shows its progress, and goes faster.** With Group messages into conversations turned off, Nimbra lists every message once in the background after the update. Settings said "Filling in" with a number that never moved and the sidebar sat at 100% the whole time. Settings now says how many messages are listed so far, and on IMAP accounts that step takes about a tenth of the passes it did. While it runs, the window is no longer redrawn every two seconds when nothing has changed.
- **Gmail with an app password lists messages at full speed.** With conversations off, listing messages used the slow pace meant only for downloading whole messages (one step a minute), so it could take hours. Downloads keep the slow pace that keeps Gmail's daily limit in reach.
- **Mail you never opened stays unread after acting on several conversations.** With nothing open, trashing, archiving or moving conversations picked by their checkboxes opened the next one beside the list and marked it read. Nothing opens now, and that conversation stays unread until you open it.
- **Assistants change many conversations at once quickly.** When an assistant connected to Nimbra archived, trashed, starred or marked several conversations in one go, Nimbra changed them one at a time, so on an IMAP account 40 conversations could take long enough for the assistant to give up. They now go to the server together, as when you select several in Nimbra, and a conversation named twice is changed once.
- **Background downloads no longer stay paused.** A download that was paused while a page loaded now resumes even if nothing told it to, and the log says when a download stays paused or a step runs long, and why.
- **Folder counts under All inboxes.** With All inboxes chosen, folders showed no unread count, though they did with their account chosen. A folder there now shows the unread mail in every account's folder by that name. Thanks, [pincetgore](https://github.com/pincetgore).
- **S and U in a conversation's own window.** In a conversation opened in its own window, S and U did nothing. They now star it and mark it unread, as in the main window. Thanks, [pincetgore](https://github.com/pincetgore).
- **Reload shows an invitation that failed to load.** A calendar invitation that could not be downloaded (offline, or a server error) showed no card until Nimbra was restarted. Reload now tries it again. Thanks, [pincetgore](https://github.com/pincetgore).
- **Messages from links keep their text on Linux without WPE WebKit.** Where the rich editor can't start, the first message opened from a mailto or unsubscribe link lost its text, and typing went nowhere until a click. It now keeps the text, and the keyboard goes to the message. Thanks, [pincetgore](https://github.com/pincetgore).
- **Open at login works with the AppImage.** Turned on from an AppImage, Open at login pointed at the folder the AppImage unpacks itself into while it runs, which is gone after a restart, so Nimbra never opened at login. It now points at the AppImage file, and an entry made before is fixed the next time Nimbra opens, following the AppImage to wherever you last opened it from.
- **Animated emails no longer use up memory on Linux.** An email that kept moving, such as one with an animated GIF, held on to every picture of it drawn while the window was hidden, minimized or on another workspace, until Nimbra could take all of the computer's memory and be closed by the system. It now keeps only the newest picture of the email.
- **Microsoft 365 accounts whose organization turned off SMTP can send.** Sending failed for these accounts, as Nimbra sent only over SMTP. The message now says why, with Sign in again: sign in once more, allow Nimbra to send through Microsoft, and send again. Organizations that allow only apps their admin approved need their admin to approve sending too. Mail from every other account goes as before.
- **Mail opens on Mailflare's JMAP servers.** Mailflare names a message's file with a `~` in it, which Nimbra refused, so every message failed to open with "unexpected blob id", and drafts and sent mail weren't saved. They now open and save.

## [0.1.68] - 2026-12-16

### New
- **Summaries and translations in a message window.** ⌘J (Ctrl+J), Translate and the ⋯ menu's writing help now work in a conversation opened in its own window, with the answer shown there under the subject.
- **Proton Mail folders and labels, apart.** With Proton Mail Bridge, folders are listed under Folders and labels in a Labels section of their own, without Bridge's "Folders/" and "Labels/" in their names. Labels go on mail as they do on Gmail, with the tag button or the new L key, and leave it in its folder; deleting a label leaves its mail where it is, and deleting a folder keeps its mail in All Mail. Thanks, [chrisonline](https://github.com/chrisonline).

### Changed
- **A clearer notice before mail goes to a model.** The one-time question before a conversation or a draft is sent to your provider now sits in its own panel, and its buttons stack across the card when it is too narrow for them.
- **Faster checks on accounts with many folders.** Where the mail server can, Nimbra asks for every folder's numbers in one go instead of one folder at a time. Thanks, [kwinchester531](https://github.com/kwinchester531).

### Fixed
- **Opened at login, Nimbra starts hidden on the Mac.** With Open at login on, Nimbra now starts with its window hidden and out of the way, checking for mail, instead of opening its window in front: click its Dock icon to bring the window back. Starting it with `--background` does the same.
- **Conversations off no longer keeps a core busy.** With Group messages into conversations turned off, a large IMAP account could keep one processor core fully busy for minutes while its mailboxes stayed empty. Lists of single messages now open from the mail kept on your computer and stay current on their own, a mailbox lists only what it shows, and a check that is replaced or runs out of time stops instead of carrying on in the background. Checks asked for while one is running now run once after it, not once each.
- **Typing in Translate to… on the Mac and Windows.** The language search opened from the ⋯ menu now takes what you type.
- **Notices stay their size on a small Windows screen.** When Nimbra's window reached below the bottom of the screen, the Undo pill and other notices could grow to fill the whole window. They now keep their size and sit just above the taskbar.
- **Writing help with OpenAI's newer models.** With your own OpenAI key, writing help and Try it failed with "The provider could not answer this time" on GPT-5 and o-series models, including the nano model Nimbra picks for you. They now answer, with room for the model to think before it writes. Thanks, [zwsn](https://github.com/zwsn).
- **A folder that missed a change catches up.** A folder is now checked against the server once each session and again at every Reload, so mail the change feed missed appears. Thanks, [kwinchester531](https://github.com/kwinchester531).

## [0.1.67] - 2026-12-16

### New
- **Writing help, with the model you choose.** Turn it on in Settings › AI and pick a model on your own computer (Ollama, LM Studio), your own Anthropic or OpenAI key, another service, or the Claude Code or Codex you already use. Press ⌘J (Ctrl+J) while writing to write or reply from a few words, improve, fix, shorten, expand, change the tone of, or translate what you wrote, and while reading to summarize a conversation; translate the newest message from the command bar. Answers appear as they're written and only go into your message when you say so. There is no Nimbra server in between, the model gets no tools, and nothing is sent until you ask. Thanks, [kejdis01](https://github.com/kejdis01).
- **AppImage managers can update Nimbra.** The AppImage now says where its updates are and which version it is, and every release publishes a .zsync file beside it, so AppImageUpdate, AppManager and similar tools can find new versions and download only what changed.
- **Sign and encrypt mail with S/MIME.** Import your certificate (a .p12 or .pfx file) on an account's page in Settings, and new messages from it can be signed, encrypted, or both, with switches beside the paperclip and defaults for each account. Signed mail you get shows a seal by the sender, green when its certificate is trusted, with who signed it in its tooltip; mail encrypted for you opens as any other. Nimbra keeps the certificates of people who send you trusted signed mail, so you can encrypt to them. Nothing changes for an account without a certificate.
- **A separate login for outgoing mail.** For mail sent through another service, an account's outgoing server can now sign in with its own username and password: turn on Use a different login for the outgoing server (SMTP), when adding the account or in Settings › Accounts › Change servers.
- **More ways to format what you write.** Font, size, strikethrough, text and background colors, alignment, indents, and Undo and Redo in the composer's toolbar, each button with its shortcut in a tooltip, and a pop-up under a link to open, change or remove it. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **A reminder when an attachment is missing.** Send and Send later ask first when your message mentions an attachment and none is attached. It's on by default; turn it off in Settings › Composing › Attachment reminder. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Send now.** The sending pill can skip the rest of the Undo send delay, and says Sent as soon as the server has the message. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Paste pictures into a message.** Screenshots and copied images go straight into what you write, and copied files are attached. Thanks, [zwsn](https://github.com/zwsn).
- **Setting up notifications on a Mac is guided.** If macOS has said no to Nimbra's notifications or banners are off, Settings › Notifications says so, opens System Settings at Nimbra's page and checks again when you come back. **Send test** sends a banner that uses none of your mail, and if you don't see it, Nimbra points you to Focus and the banner style. Thanks, [Tsopic](https://github.com/Tsopic).
- **See each email on its own.** Turn off Settings › Appearance › Group messages into conversations and the list shows every message as a row of its own, as Gmail does with conversation view off. Opening one shows just that message, and archiving, deleting, starring or labeling it changes only that message, while snoozing one puts its whole conversation away until it's due. Search lists single messages too. Conversations stay on by default, and unread counts still count conversations.

### Changed
- **Nothing opens until you choose it.** When Nimbra or a mailbox opens, the reading pane shows the mailbox's name, how many conversations are unread and the keys to start, instead of opening the newest email. Nothing of that email is fetched or shown until you open it, so its images can't tell the sender you read it. J, K, Return or an action key such as E opens the top conversation first, and Esc closes the open one. Inbox Zero shows as before.
- **Signatures keep their fonts and colors.** The signature editor in Settings has the composer's formatting toolbar, and a signature keeps the fonts, sizes, colors and alignment you give it. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Up-to-date libraries.** Nimbra is built on the newest fixes of the libraries it uses, including releases their authors withdrew for faults, and on a newer version of the one AI assistants connect through, which reads their messages more reliably. On a Mac it no longer depends on an old library that future versions of Rust won't build. Thanks, [pincetgore](https://github.com/pincetgore).

### Fixed
- **All Inboxes is there when Nimbra opens again.** Quit on All Inboxes and Nimbra now reopens straight into it, instead of showing one account's inbox for up to five seconds first, when clicking anything meanwhile kept you there. An account whose mail is still loading joins the list as soon as it's ready, also while you're already in All Inboxes.
- **Chinese shows in Chinese glyphs on Windows.** On a Windows set to English or another non-CJK language, Simplified Chinese in the mail list and elsewhere could be drawn with Japanese or Traditional Chinese character forms. Text with Chinese, Japanese or Korean is now drawn in that language's forms: Chinese characters with no kana or Hangul beside them follow the first Chinese, Japanese or Korean language in your Windows settings, or else Simplified Chinese.
- **Typing with an input method no longer closes Nimbra.** Pressing Backspace after a Chinese, Japanese or Korean input method shortened the text it was composing could crash a text field; the cursor now stays inside the text. Thanks, [zwsn](https://github.com/zwsn).
- **Clicking an empty field with an input method no longer closes Nimbra.** With a Chinese, Japanese or Korean input method on, clicking an empty text field, such as an account's sign-in fields or the API key after saving it, could crash Nimbra. Thanks, [zwsn](https://github.com/zwsn).
- **Adding an account works from the keyboard.** Return and Space now choose a card and press the links, buttons and switches when adding an account, the arrow keys pick SSL/TLS or STARTTLS, and in Settings Tab goes through the page and on to the sidebar, as on every other page. A switch's knob also sits in its middle at every screen scale.
- **New mail is noticed reliably in the background.** While Nimbra is hidden, after the computer wakes and when the network or VPN changes, mail checks carry on and push connections reconnect at once, for every account. Thanks, [zwsn](https://github.com/zwsn).
- **Undoing a delete on Gmail added with an app password puts the conversation back in the inbox.** It was left in All Mail only.
- **Signing out of the account shown keeps saying so.** The notice that you were signed out stayed only until the other account's mail appeared. Thanks, [pincetgore](https://github.com/pincetgore).
- **A message the mail server was too busy to take waits and goes again.** On Fastmail and other JMAP servers, sending while the server was busy brought the message back with an error; now it waits in the queue and goes a moment later. Thanks, [pincetgore](https://github.com/pincetgore).
- **Proton Mail Bridge accounts load every folder.** Folders and labels other than the inbox no longer fail with "no such mailbox", one folder the server refuses no longer stops mail from being checked, and messages with an attached email or an attachment without a name are read whole, with their attachments counted.
- **A draft sent or discarded somewhere else leaves Drafts.** Opening it said "That draft is still saving" every time; now Nimbra checks with the server and the draft goes away.
- **Moving a conversation to a label labels it first.** Move to a label or to Blocked sent the archive alongside the label, so the server could archive the conversation before it had the label; now it's archived only once the label is on.
- **Emails scroll smoothly on a Mac.** While a conversation scrolled, an email's body could run a frame or two ahead of the window and slide over the toolbar or a docked reply, and a docked reply was cut out again at every step. A picture of each email now scrolls in step with everything else, newsletters included, and the email itself comes back as soon as you stop.
- **Emails scroll smoothly on Windows.** While a conversation scrolled, an email's body could run ahead of the window, and its edges were redrawn at every step. A picture of each email now scrolls in step with everything else, and at 125% or 150% scaling the email no longer changes size by a pixel as it moves.
- **The list and conversations scroll smoothly.** Scrolling the list, a conversation or the sidebar drew the whole window again at every step; now only what scrolls is drawn, about half the work for each frame.
- **Two quick clicks on a toolbar button no longer zoom the window.** Clicking Done, Reply, Delete or another button in a top bar twice quickly also zoomed or restored the window, as a double-click on the title bar does. Double-clicking an empty part of the bar still zooms it.
- **Drafts show as they will be sent.** A draft with formatting now opens in its own formatting like any other email, so its signature keeps its colors, borders and the row of icons beside each other. Edit draft or O opens it in the editor; Reader view (V) shows it as before, where a click on the text opens it too.
- **Address suggestions find names with or without their accents.** Typing `eva` suggests Éva, and `éva` suggests Eva, as search already did.
- **Adding an account on Linux no longer hangs when the keyring doesn't start.** Nimbra waits 20 seconds for the system keyring, then says it didn't start and how to get one (GNOME Keyring, KWallet or KeePassXC), instead of waiting for minutes.
- **JMAP accounts on more servers load their mail.** Servers that name conversations differently than most (such as Mailflare) no longer fail the Inbox and labels with "unexpected thread id" after the first download.
- **Menus close on a click outside them on Windows.** A menu clicked away from within half a second of opening stayed open, through later clicks too, and several could pile up. Every menu now closes on the first click outside it, as on a Mac and on Linux. Thanks, [Overvault-64](https://github.com/Overvault-64).
- **Forget works for every assistant in Settings › Assistants.** Forget did nothing for an assistant such as Claude Code, so it was never asked about again. It now forgets the assistant its row is for, and that assistant is asked again the next time it connects. Thanks, [Overvault-64](https://github.com/Overvault-64).

## [0.1.66] - 2026-12-15

### New
- **Nimbra runs natively on Wayland.** On a Wayland desktop such as GNOME, KDE Plasma or Hyprland, Nimbra now draws its own Wayland windows instead of going through XWayland, so text stays sharp at every scale, including fractional ones such as 1.25 and 1.5. On X11 it works as before.

### Changed
- **Print an email from the system's print dialog on Linux.** Print now opens your desktop's own print dialog, with its printers, page setup and Print to File, attached to Nimbra's window.
- **Emails and the composer are drawn by Nimbra itself on Linux.** Emails in their own formatting and the message you write now show through WPE WebKit, drawn inside Nimbra's window like the rest of the app, so they scroll, resize and follow the theme with it, with no separate window lagging behind. Emails still open in WebKit's sandbox; if your system can't run it (bubblewrap missing or blocked), Nimbra shows emails in its own reader and you write in the plain editor instead of opening mail without the sandbox.
- **Moving Nimbra between screens of different scales is smooth.** Dragging the window from a 4K monitor at 1.5 to a regular one at 1 redraws it at the new scale as it crosses, with no blur, jump or gap at its edges.
- **Linux packages carry their own WebKit.** The .deb, .rpm, tarball and AppImage now include WPE WebKit, so Nimbra no longer needs WebKitGTK or GTK from your system. The .deb is 68 MB (about 240 MB installed). It needs bubblewrap and xdg-dbus-proxy for the emails' sandbox, and Mesa's OpenGL drivers, which most desktops already have. The tarball's own updates replace Nimbra and its WebKit together.

### Fixed
- **The hidden sidebar comes in from the window beside Nimbra.** On desktops where the window under the pointer takes the focus, moving onto Nimbra's left edge from the window next to it now brings the sidebar in, as moving there from inside Nimbra does.
- **Nimbra comes to the front when it should on Wayland.** Clicking a notification or the tray icon, opening a `mailto:` link, or launching Nimbra again now brings Nimbra's window forward, instead of only marking it as wanting attention.
- **Folders inside the inbox sit under it.** On mail servers that keep your folders inside the inbox (`INBOX/Work`, `INBOX/Receipts`), they now show under the sidebar's Inbox by their own names, and fold away with its arrow, instead of a flat list where each repeated `INBOX/`. Menus, labels on conversations and search name them the same way.

## [0.1.65] - 2026-12-15

### Changed
- **Move a message into its own window and back from the keyboard.** ⌘⇧F (Ctrl+Shift+F on Windows and Linux) now also puts a message written in its own window back where it came from, from that window too, and the buttons for it show the shortcut.
- **Progress bars take your Custom accent color.** With Colors set to Custom, progress bars such as Downloading mail and an update's download now fill with your accent as one solid color, as they do in Mono, instead of a gradient. Thanks, [kwinchester531](https://github.com/kwinchester531).

### Fixed
- **Page Up and Page Down scroll the message you're reading.** They did nothing in the reading pane; they now page through the message as Space and Shift-Space do (Fn-↓ and Fn-↑ on a Mac laptop).
- **The Signature menu shows in a reply in its own window on Linux.** In a reply or new message popped out into a window of its own, its menus, such as Signature, opened as an empty box; they show their choices again.
- **Typing works when you come back to Nimbra on Linux.** Switching back to Nimbra with the keyboard while the pointer rested over an email or the message you were writing, keys went nowhere until you clicked: they now go where you were typing, and shortcuts work.
- **Shortcuts work after a message in its own window closes.** Closing or discarding a message moved into its own window left the main window's shortcuts doing nothing until you switched away and back.
- **An assistant's message names everyone it goes to.** Before sending a message an AI assistant wrote, Nimbra asks about the people you haven't written to, but it missed an address after a semicolon in To, Cc or Bcc, though the message still went there. Every recipient is now named. Thanks, [pincetgore](https://github.com/pincetgore).
- **Folders Nimbra makes while it starts can be opened.** While Nimbra opened its connection for AI assistants at launch, a folder made at the same moment could come out with no access, so nothing could be saved in it. Thanks, [pincetgore](https://github.com/pincetgore).

## [0.1.64] - 2026-12-15

### Fixed
- **Nimbra no longer closes when it shows some emails.** An email whose markup put a curly quote right before the end of a tag, as some senders write them, closed Nimbra 0.1.63 as soon as it was shown, and again at every launch while that conversation was selected. It now opens as any other.

## [0.1.63] - 2026-12-14

### New
- **Nimbra stays in the tray, and opens at login on every system.** Closing the window now leaves Nimbra running in the tray on Windows and Linux, still checking for mail and notifying you; its icon opens Nimbra, and its menu checks for mail or quits. On a Mac it is an icon in the menu bar. Open Nimbra at login now works on Windows too, and opened at login Nimbra starts in the tray without a window. Turn it off in Settings › General › Keep Nimbra in the tray. Thanks, [ososstar](https://github.com/ososstar), for the idea.
- **Search with Gmail's search words, on every account.** `from:`, `to:`, `subject:`, `in:`, `is:unread`, `has:attachment`, `before:` and `after:`, "exact phrases", `OR` and `-` to leave a word out now work on every account, and in the mail kept on your computer. The words found are lit in the results, and opening one goes to the message that matched. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Custom theme colors.** Settings › Appearance › Colors has a Custom choice: pick your own background, text, sidebar, accent and other colors for light and dark, starting from any preset, with a live preview and a warning when text would be hard to read. Thanks, [kwinchester531](https://github.com/kwinchester531).

### Changed
- **Settings stays in the middle of a wide window.** In a Settings window wider than its page, the page now sits in the middle of the room beside the sections, with its margins, instead of against the left.
- **Nimbra matches your monitor's scale on Linux.** Each window is now drawn at the scale your desktop sets for the monitor it is on, such as 1.5 on a 4K screen and 1 on a regular one, and changes as you move it between them. A scale changed in your display settings, or a monitor plugged in, is followed at once. Where the desktop enlarges apps on its own (GNOME's default) or you set `Xft.dpi`, nothing changes.
- **A reply docks in a message window too.** A reply written in a conversation's own window now sits under the conversation, as it does in the main window, instead of floating over it. Its pop-out button floats it, and the next reply opens as you left this one, in either window.
- **Edit the quoted message in a reply or forward.** The quote under "•••" can now be changed like the rest of the message: delete parts or all of it, or bold, italicize, underline and link its words with the toolbar and shortcuts. Quoted text too dark or too light to read on your theme is shown in readable colours while you write, and is sent as it was. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Attachments preview in the system's Quick Look panel.** Previewing an attachment now opens macOS's own Quick Look panel, with Share, Markup and Open with, in place of the debugging tool it used before. Thanks, [phamleduy04](https://github.com/phamleduy04).
- **New mail notifications show sooner.** Nimbra no longer downloads each new conversation in full before telling you about it: the notification and the inbox row come from the summary it already has, and the conversation is downloaded as any other is, by the usual prefetch or when you open it. Thanks, [Tsopic](https://github.com/Tsopic).

### Fixed
- **Web addresses written as text in an email are links.** An address such as https://wormhole.app typed into an email, rather than linked by its sender, could only be copied. It now opens in your browser with a click, in the reader and in the email's own formatting, as in Gmail.
- **Emails you opened before the last update show in their own formatting, with every picture.** Messages Nimbra had already downloaded when the limits for large emails were raised stayed as they were: shown as text only, or with some embedded pictures missing. They are downloaded again once, the next time you open them.
- **Nimbra stays out of the way of games on Windows.** While another app is in front in full screen, presenting, or with Do not disturb on, Nimbra's notices such as "Update ready" no longer open over it, even for a moment. The update still waits in Settings and the sidebar. Thanks, [jab098](https://github.com/jab098), for the report.
- **Menus open in the window you click them in on Linux.** The ⋯, Labels, Move to and other menus opened from a conversation's own window now open there, under their button, instead of over the main window.
- **Emails no longer look too large on Linux desktops that scale GTK by 2.** On a monitor at scale 1, with `GDK_SCALE=2` set as some desktops do, an email's text was drawn larger than the rest of the app. It now matches it at every scale.
- **Gmail over IMAP waits out Gmail's limit instead of hammering it.** When Gmail holds back an account synced over IMAP (a bare "System Error (Failure)"), Nimbra pauses that account's sync for a while, longer each time it happens, shows **Sync paused** with the time left, and tells you once with a notification. Downloading the mailbox in the background is paced for Gmail over IMAP so it stays under Gmail's daily limit. Thanks, [quan-ah](https://github.com/quan-ah).
- **Delete Forever leaves alone what it can't delete.** In All inboxes, conversations of an account that wasn't connected went from the list and from this computer as if deleted, though they stayed on the server and came back with the next check. They now stay where they are, and only what is deleted goes. Thanks, [pincetgore](https://github.com/pincetgore).
- **Security fixes from two libraries Nimbra uses.** Nimbra now uses the fixed versions of the library that reads what assistants send it and of the one that checks that an update for Windows or Linux is really Nimbra's, both of which had published security flaws. Thanks, [pincetgore](https://github.com/pincetgore).
- **Notifications on Linux work when Nimbra starts before the desktop is ready.** If Nimbra opened at login before the notification service, notifications stayed off until it was restarted. It now looks again the next time it has something to show. Thanks, [Tsopic](https://github.com/Tsopic).
- **Turning off Nimbra's notifications in Windows also silences its sound.** Nimbra checks the setting each time new mail arrives, so turning notifications off while it is open stops the chime at once. Thanks, [Tsopic](https://github.com/Tsopic).
- **Notification problems on macOS are easier to find.** The test notification waits for your answer to the permission prompt and is sent once, and a notification macOS refuses leaves its error code in the log. Thanks, [Tsopic](https://github.com/Tsopic).
- **Swipe with the mouse works with the sidebar hidden.** With **Swipe with the mouse** on, pressing a conversation and moving sideways did nothing while the sidebar was hidden: the swipe only followed the pointer while the sidebar was on screen.
- **The Settings window no longer brings in the hidden sidebar.** Moving the pointer across the left edge of Settings slid the main window's hidden sidebar in, as if it were the main window's edge. Only the main window's own left edge brings it in now.
- **Emails scroll smoothly on Linux.** While a conversation scrolled, an email's body could run a frame ahead of the window and show over the toolbar or a docked reply. A picture of the email now scrolls in step with everything else, and the email itself comes back as soon as you stop.
- **Resizing a reply or new message is smooth on Linux.** While you dragged the composer's edge, the text you write in trailed the card and showed black stripes. A picture of it now stands in until you let go, as it already did when moving the card.
- **A message's sender and recipients no longer flicker with the same conversation open in two windows.** With a conversation open in the main window and in a window of its own, the line under the sender's name switched between its full and its shortened form as either window was drawn. Each window now keeps its own.
- **Dialogs fit a narrow window or composer.** When there isn't room for all their buttons in a row, as in Save this draft? in a narrow reply, the buttons now wrap to a line of their own instead of running past the edge.
- **No more blank or misplaced emails as a conversation scrolls on Linux.** As a scroll began, an email could go blank for a frame, or show for a moment over a docked reply. The email now stays in view until its picture has taken its place, and it is moved and cut to the conversation in one step.

## [0.1.62] - 2026-12-13

### New
- **A calendar invitation shows its event over the conversation.** A conversation with an `.ics` invitation now shows a card under the subject for each event: its title, date and time in your computer's time zone, the place, a phone number to copy with a click, **Join** for a video call, and **Add to Calendar**. An updated invitation shows its newest details, even when it is in a folded message, and a cancelled event is struck through. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Remind me if no reply, from the ⋯ menu.** The reader's ⋯ menu has **Remind me if no reply…**, which opens the Snooze menu with **Only if nobody replies** already on: pick a time, and the conversation comes back then if nobody has answered. It works for several picked conversations too. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **A lasting download link for Intel Macs.** Every release now carries `Nimbra-Intel.dmg` beside `Nimbra.dmg`, so the same link always gets the newest Intel build. Before notarizing, the release also checks that each disk image holds only its own kind of Mac's app and helper. Thanks, [pincetgore](https://github.com/pincetgore).
- **Copy a sign-in code with one click.** When the latest message gives a sign-in or verification code, the reader shows it large under the subject with **Copy code**, as Gmail does. Nimbra finds it on your computer from the message's own text, in every language it speaks, and leaves prices, dates, phone numbers, order numbers and promo or tracking codes alone. It isn't shown for mail in Spam or mail that failed its sender's authentication. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Your mail is downloaded in the background, so every conversation opens at once and search finds the words inside messages, offline too.** Once an account's conversations are listed, Nimbra downloads their messages, newest first, as far back as **Keep mail on this Mac for** goes. The sidebar shows how far it has come, and a click opens the account's settings. Each account can now keep its mail for its own length of time, on its page in **Settings › Accounts**; the choice in **Settings › Privacy & Security** is for every account. A shorter time gives the disk space back at once, and a folder or label opened for the first time shows right away from the mail already kept (nimbra-core 0.1.72). Thanks, [kwinchester531](https://github.com/kwinchester531).

### Changed
- **Spinners and loading animations use much less power.** A turning spinner no longer redraws the whole window on every frame, and the slow loading shimmer and the loading line are drawn at most 30 and 60 times a second. While mail is being checked, Nimbra uses about a quarter less of the processor, and on the loading screen less than half. Thanks, [pincetgore](https://github.com/pincetgore).
- **Nimbra idles more lightly with the sidebar hidden.** It still slides the sidebar in the moment the pointer reaches the edge, but looks for the pointer less often while it is far away, using about a third of the processor it did while idle. Thanks, [pincetgore](https://github.com/pincetgore).
- **Nimbra uses less memory as you move between mailboxes.** A mailbox you leave keeps its list for when you come back, but no longer the full text and HTML of every conversation you read in it: those already saved on this computer are read from there when you open them again, as fast and offline too. The conversation you had open and the newest few stay as they were, and so does anything not saved on this computer, such as a new draft or a conversation in Snoozed. Thanks, [pincetgore](https://github.com/pincetgore).
- **Nimbra uses less memory after reading a few conversations.** It kept the last three emails you left loaded in the background, each a page of its own (a newsletter can take some 16 MB on a Mac). Now it keeps one, the message you had open, so going back to the conversation you just left is still instant. Thanks, [pincetgore](https://github.com/pincetgore).
- **Account photos use less memory.** An account's photo (from the account, your contact card, or one you chose) was kept at the size it came, up to 2048 pixels a side, though it is drawn at most 36 points wide. It is now made no larger than it is drawn, turned the right way up, and decoded away from the main thread. A sender's picture Nimbra can't decode within its limits now shows as having none, instead of being decoded whole. Thanks, [pincetgore](https://github.com/pincetgore).
- **Swipe actions are checked with every build.** Which buttons a swiped conversation shows, and that a full swipe in Trash never deletes forever, are now covered by tests. Thanks, [pincetgore](https://github.com/pincetgore).

### Fixed
- **Attachments saved for assistants no longer stay on your computer.** A large attachment an assistant asked for was decrypted and saved for it to open, and never removed. These copies now go with Quick Look's, removed when Nimbra next starts and when the account signs out, and copies left by earlier versions are removed too. Thanks, [pincetgore](https://github.com/pincetgore).
- **Assistants work on Windows.** An assistant connected through `nimbra-mcp.exe` waited for an answer that never came: the helper's pipe ran one read or write at a time, so its wait for Nimbra's answer held back the question. Thanks, [pincetgore](https://github.com/pincetgore).
- **An account removed while its sign-in page is open stays removed.** Removing your only account while Google's or Microsoft's page waited in the browser, then finishing there, brought the account back. Nimbra now ignores a sign-in that finishes after its account is gone, and a Google one is ended at Google and forgotten, as removing the account does. Thanks, [Tsopic](https://github.com/Tsopic).
- **Trying Switch to JMAP again no longer disturbs a switch still finishing.** Pressing it again while the last switch was still settling could remove an account that switch might still need. Nimbra now waits for the last switch and says so, and a switch it couldn't settle is finished the next time Nimbra opens, with a note to restart Nimbra if you try again before then. Thanks, [Tsopic](https://github.com/Tsopic).
- **Round corners on the Undo pill and notices on Linux.** The desktop's blur still showed as dark squares at their corners. They are now drawn in Nimbra's window, as the floating sidebar is, and the email and the composer make room for them.
- **No flicker when opening a message on Linux.** A square at the window's top-left corner flashed as each email's view was made.
- **The composer no longer flashes black on Linux.** Its body showed black for a moment when it opened and while the window was resized; it now shows the page's own colour until it has drawn.
- **Shortcuts keep working after a pop-out composer closes on Linux.** C, Ctrl+, and the other shortcuts did nothing until the main window was clicked. A composer popped out to its own window now takes the keyboard at once, and closing it hands the keyboard back to the window it came from.
- **The floating sidebar's buttons sit inside it on Windows and Linux.** The sidebar, back and forward buttons and Check for mail no longer poke past the panel's top edge.
- **Narrow windows keep the email readable.** In a window too narrow for three panes, bringing the sidebar in (← or its button) now hides the email and shows the sidebar beside the list, instead of squeezing the email to a word per line. Going back right brings the list and the email back side by side.
- **The hidden sidebar comes in at the left edge on Linux.** A quick move off the window's left edge, into the desktop's gap, now brings it in, as it does on a Mac.
- **The composer fits the window.** A new message never opens wider or taller than the window, and shrinks back in when the window gets smaller.
- **Dragging the composer moves it as one piece on Linux.** Its body and signature no longer trail behind the card.
- **No flicker under the toolbar while scrolling a conversation on Linux.** The email no longer shows over the subject for a moment, or disappears, as it scrolls.
- **The signature menu opens under its button at any text size.** At sizes other than 100% it opened further right and down.
- **Round corners on menus on Linux.** Dropdown menus (signatures, From, the toolbar's, a conversation's right-click menu) are now drawn in Nimbra's window, so the desktop's blur no longer shows at their corners.
- **Theme previews in Settings keep their shape in a narrow window.** Their lines no longer run past the edge and get cut off.
- **Settings shows one pane in a very narrow window.** When a tiling window manager squeezes Settings below its size, it shows the sections or the page, not both: pick a section (or press → or Enter) to open its page, and **‹ Settings** or Escape goes back to the list. Narrower still, the page keeps its width and scrolls sideways instead of squeezing its text to a letter per line.

## [0.1.61] - 2026-12-13

### New
- **Choose what the sidebar shows in Settings.** Settings › Appearance › Sidebar lists every mailbox of Split Inbox and Mailbox with a switch, and **Show a row for hidden mailboxes** takes the "4 hidden" row away for good. Right-click that row to show one hidden mailbox again, or all of them. With two accounts or more, Inbox can be hidden too, as each account's row opens its inbox.
- **Switch an IMAP account to JMAP.** Open the account in **Settings › Accounts** (its pencil) and press **Check for JMAP**. When your server offers JMAP, press **Switch to JMAP** and sign in again: the account keeps its place, aliases and signatures, and its mail is downloaded again over JMAP. Nimbra asks the server only when you press it. Thanks, [Tsopic](https://github.com/Tsopic).

### Changed
- **JMAP accounts open faster.** The first page, folders and counts come in one request, and the conversation you open comes before background loading. A server too busy to answer is asked again quietly instead of showing an error (nimbra-core 0.1.70). Thanks, [Tsopic](https://github.com/Tsopic).

### Fixed
- **Unread counts of folders and labels show for every account, on the Dock badge and beside each account, also for folders not opened yet and right after launch.** Gmail counted only an account's first eight labels, accounts you weren't looking at weren't counted until you opened them, a count that couldn't be read took the others' with it, and the badge started from nothing at each launch. A label's count is now its unread conversations wherever they are, archived ones too, as in Gmail. On Gmail over IMAP with All Mail hidden from IMAP, the badge's Count: All folders now counts each label's folder instead of nothing.
- **Settings starts at the top on Windows and Linux.** The sidebar and each page kept an empty band at the top, room for the Mac's window buttons, which those systems don't have there. The sections now start as close to the top as to the sides.
- **Drafts in the reading pane look as they were written.** Lines written one under the other no longer show a paragraph's gap between them, and a signature's icons are drawn at their size instead of filling the pane. The same goes for any email read in the reader view (`V`) (nimbra-core 0.1.69). Thanks, [rebdeg](https://github.com/rebdeg), for the report.
- **Nimbra's notices no longer show over games and other apps on Windows.** "Update ready", the sending pill and Nimbra's other notices stayed on top of every window, even a full-screen game with Do not disturb on. They now belong to Nimbra's window and show only over it. Thanks, [jab098](https://github.com/jab098), for the report.
- **No dark box around menus and notices on Linux.** With blur or window shadows turned on in the desktop (Hyprland, picom), the Undo pill, notices and menus sat in a dark, blurred rectangle wider than themselves. Their windows are now just the size of what they show, and their shadow is the desktop's own.

## [0.1.60] - 2026-12-13

### New
- **Use your mail from Claude, Cursor and other assistants.** Turn on **Settings › Assistants MCP** and choose what each account allows: read, triage (archive, star, mark read), write drafts, or send. Assistants that speak MCP can then search and read your mail, sort it and write drafts in it. A message an assistant wants to send opens in Nimbra first, whole, and goes only when you say Send, with the usual undo, or Edit takes it to the composer to finish yourself. Connect Claude Desktop or Cursor from the same page, or copy the command for Claude Code, and see what assistants did under All activity, where Clear empties it. Off until you turn it on, and each account shares nothing until you pick its level.

### Changed
- **Unread goes back to All when nothing is unread.** With Unread picked, reading the last unread conversation (here or elsewhere) shows All again, rather than a "Nothing unread" screen with a button to leave it.
- **No Unread filter when nothing is unread.** The list's Unread filter no longer shows a 0 and can't be picked while there is nothing unread; it is dimmed until there is.

### Fixed
- **The Unread count holds still while you scroll, and every conversation is listed once.** On IMAP accounts (Outlook, iCloud and other mail servers), a big mailbox scrolled further could repeat some conversations and never show others, and the Unread number jumped while it loaded; mail moved between folders made it worse. Pages now always go on from the last conversation shown (nimbra-core 0.1.68).
- **Updating from Nimbra works on Fedora right after a release.** Update said the new version "isn't in the package source yet" for up to two days, because the system kept its old list of Nimbra's packages; Nimbra now reads the list again before saying so, and Fedora looks at it every hour. Thanks, [MovinVinusandha](https://github.com/MovinVinusandha), for the report.
- **Nimbra opens in Linux virtual machines.** With a virtio GPU (QEMU, UTM and other VMs), the window opened but stayed empty, showing the desktop behind it, because the VM's OpenGL driver never puts a frame on screen; Nimbra now draws with software OpenGL there, or with the VM's Vulkan driver when it has one, and a `LIBGL_ALWAYS_SOFTWARE` you set yourself is kept.
- **Quitting right after acting on many conversations no longer freezes Nimbra.** Quitting waited up to half a minute for changes still on their way, with the window stuck on screen. The window now goes at once, and what hadn't reached the server yet is kept and sent, in batches, the next time Nimbra opens.

## [0.1.59] - 2026-12-13

### Fixed
- **Acting on hundreds of conversations no longer freezes Nimbra.** Done, Trash, Spam, read, star, Undo and Move to on a big selection now go to the server in batches of 100, a few requests each, where every conversation was its own: 180 conversations marked done take a second or two instead of minutes, on every kind of account, and a move puts them in the folder before they leave the inbox, so none is left out of both.

## [0.1.58] - 2026-12-13

### New
- **Search Trash and Spam too.** The search panel has a Trash and Spam switch: on, the search and All results look there as well, on every account. It is off again once the search is cleared.
- **Add a calendar invitation to your calendar.** A calendar attachment (.ics) now has Add to Calendar in place of Quick Look or Show in Folder: it opens in your calendar app (Calendar on the Mac), which offers to add the event. On the Mac, Quick Look couldn't show these and said "XPC error communicating with calaccessd". Thanks, [rvb38](https://github.com/rvb38), for the suggestion.

### Fixed
- **Search finds the same mail in the panel and in All results.** The search panel no longer shows mail from Trash and Spam, which All results leaves out, and finds a word where a word starts ("x11" no longer finds "libx11"). All results across accounts shows the matching mail on this Mac at once, while the accounts are asked.
- **The sidebar's glass stays whole after Mission Control.** Coming back from Mission Control, the top of the sidebar could turn dark with a sharp edge under Starred, until the next visit there: the desktop picture behind the glass was placed where the animation still had the window.
- **No stray line above tooltips.** A faint line could show a little above a tooltip, over the list: the edge of the see-through window the tooltip is drawn in. Tooltips and menus no longer have one.
- **Done is your account's own Archive on IMAP.** A folder of yours named "Archive" inside another one (as an account moved from Outlook brings) became Done, so Done filled with mail you never archived, while the server's real archive went unused. Only an Archive at the top of your folders counts now, "Archived" (as Infomaniak names it) is recognised, and a folder your server marks as the archive always wins. Thanks, [rvb38](https://github.com/rvb38), for the report.
- **Menus open on the monitor Nimbra is on, on Linux.** With several monitors, after maximizing Nimbra on one to the right, right-click menus opened on the leftmost monitor, and Nimbra could reopen there: it took its place inside the window manager's frame for its place on the screen. Thanks, [muzsij](https://github.com/muzsij), for the report and the diagnosis.

## [0.1.57] - 2026-12-12

### New
- **Edit your signature for one message.** Click in the signature under the message you're writing to change it for that message only, say to leave out your phone number. The signature saved in Settings stays as it is. Pointing at the signature outlines it and shows a button with its name that opens the menu of signatures, which offers Reset to saved signature once you've edited it. Changing From keeps an edited signature, and so does the draft. The "•••" over quoted text and the other buttons in the message now light up and show a pointing hand when you point at them.
- **Format and link your signature from the toolbar.** In the message you're writing, the toolbar, ⌘B, ⌘I, ⌘U and ⌘K now work in the signature too, and Settings › Composing has the same toolbar over a signature's text. A link can be changed or taken off by clicking anywhere in it and pressing ⌘K: before, that added a second link instead. The signature under a message and the Preview in Settings now show it as it is sent, in the message's colours, with its links underlined and any empty line it has.
- **New mail arrives at once on more JMAP servers.** A JMAP account whose server offers push over WebSocket, such as Stalwart, now gets new mail as it comes instead of at the next check. Thanks, [Tsopic](https://github.com/Tsopic).

### Changed
- **A message in its own window starts at From on Windows and Linux.** The window kept an empty strip at the top, room for the Mac's window buttons, which those systems put in their own title bar. From is now the first line, with the composer's buttons on it, level with From and lined up with Cc Bcc below.

### Fixed
- **An account shows mail filed in its folders.** With Settings › Notifications › Badge counts on All folders, the number beside each account in the sidebar now counts its unread mail in its own folders too, as the Dock does, so new mail filed away in another account shows while you read this one. The log also says what each account's folders counted, to find why a badge stays empty. Thanks, [KSDaemon](https://github.com/KSDaemon), for the report.
- **A sent draft leaves Drafts at once.** On an IMAP account, a draft you sent or discarded stayed in Nimbra's Drafts, and showed in its conversation beside the sent message, for up to five minutes after your server had removed it. It now goes right away. Thanks, [rvb38](https://github.com/rvb38), for the report.
- **Opening a new message in its own window no longer closes Nimbra on Ubuntu.** With GNOME's event sounds on, as they are by default on Ubuntu, popping a message you were writing out into a window of its own closed Nimbra at once, with nothing in the log. The sounds module GNOME loads into every app asked about a window Nimbra had just closed, and the system ended the app over it. Nimbra now carries on.
- **Always load images from senders on any mail account.** "Always from…" over held images only showed for mail Nimbra could verify, so on an IMAP account at a provider it doesn't recognise it never showed. It now shows there too and trusts the sender's address, with a quiet line saying the sender couldn't be verified; the whole-domain choice still needs verified mail. An email that failed its sender's check still gets no "Always" buttons, and the strip now says why. Thanks, [Kageetai](https://github.com/Kageetai), for the report.
- **A narrow tiled window stays readable on Linux.** Tiling window managers can make the window narrower than Nimbra's smallest size, and the reading pane was squeezed until its text wrapped a letter at a time. Below that size the sidebar now slides away (it still comes in at the left edge), and narrower still the list shows with no split. Thanks, [reazndev](https://github.com/reazndev).
- **Nimbra's size on an external monitor under XWayland.** On Wayland desktops such as Hyprland with no Xft.dpi set, Nimbra took its size from the first monitor, so a high-resolution laptop panel drew it 2.5 times too large on an external screen. It now draws at 1x there, as GTK and Qt apps do; Xft.dpi (192 is 2x) or GPUI_X11_SCALE_FACTOR still sets it. Thanks, [reazndev](https://github.com/reazndev).
- **A crash on Linux says why in the diagnostics log.** When Nimbra closed because of a fault in a system library (GTK, WebKit or a graphics driver), the log ended without a word, so a report could not say what happened. It now ends with a line naming the crash, after the last messages from before it.

## [0.1.56] - 2026-12-12

### New
- **See how much room your mail takes.** Settings › Privacy & Security › Used on this Mac shows every account's mail against your drive: how much Nimbra keeps, how much other apps take, and what is free. In Settings › Accounts each account says how many messages it keeps and their size, and its page shows its share with Clear for that account alone, which keeps it signed in and leaves the others as they are. On Windows and Linux too.

### Changed
- **Nimbra runs on macOS 12 Monterey.** It used to need macOS 13. On macOS 12, Settings leaves out Open at login, which needs macOS 13.

### Fixed
- **Microsoft 365 work accounts sign in on Windows.** After signing in in the browser, Nimbra said "saving the sign-in to the system keychain: … longer than platform limit of 2560 chars": a work account's sign-in is longer than Windows keeps in one place. It is now saved in parts. Thanks, [BE-Zizoo](https://github.com/BE-Zizoo), for the report.
- **One error at a time when adding an account.** An error in the form also showed on the welcome screen behind it; it now shows only in the form. The text of an error under the welcome screen's choices reads from the left instead of centred.
- **Clear all clears every account, and frees the space.** Settings › Privacy & Security › Clear mail kept on this Mac deleted only the account shown's mail, and the files kept their size after it. It now clears every account's mail and gives the room back.
- **Error messages start with a capital.** A callout's message showed as the engine wrote it, starting in lowercase ("saving the sign-in to the system keychain: …"); it now reads as a sentence.
- **Settings fit at a large interface size.** An account's line in Settings › Accounts ran under its buttons, and Reading's Mail text size slider past its card; they now wrap and shrink to fit, as do the account and address name fields and the confirm dialogs.
- **No line over the top when you reorder accounts.** Dragging the first account down showed the line above the next one at the top of the list, over its rounded corners. The row that moves to the top now has none, in Settings › Accounts and in the profile picture sources.

## [0.1.55] - 2026-12-12

### New
- **Swipe with the mouse.** Turn on Settings › General › Swipe Actions › Swipe with the mouse, and pressing a conversation in the list and moving sideways swipes it as two fingers on a trackpad do: the same buttons on each side, open half way, and a full swipe runs the outermost one. A plain click still opens the conversation. With it on, conversations are no longer dragged to a folder or label; Move to, its shortcut and the right-click menu still move them. Thanks, [fabiozc](https://github.com/fabiozc), for the idea.
- **Read without images.** In reader mode, ⋯ › Hide images leaves a conversation's images out, and Show images brings them back. To read without them everywhere, turn off Settings › Reading › Show images in reader mode, or use "Hide images in reader mode" from the command palette, which you can give a shortcut in Settings › Shortcuts. Emails whose images are hidden say so, with Show images right there.
- **Always load images from senders you trust.** With Load remote images off, the strip over an email's hidden images now offers Always from the sender's address, or from their whole domain, beside Load images: their images show at once, and in their next emails without asking. It counts only for mail that proves it comes from them (it passed DMARC), so a forged sender never loads images in a trusted name; for any other email, Load images still shows them that once. Settings › Reading lists everyone added, each with Remove. Thanks, [muzsij](https://github.com/muzsij), for the idea.
- **Buttons on every conversation, and you choose them.** Pointing at any conversation in the list now shows its buttons, not only on the open one, and they act on it without opening it. Settings › Appearance › Buttons on a conversation picks up to four: Mark done, Snooze, Remind me, Read or unread, Star, Move to trash and Report spam. Done, Snooze and Remind me unless you change them. Thanks, [codeComet](https://github.com/codeComet), for the idea.
- **Find related mail from a conversation.** Right-click a conversation for Mail from its sender, All mail with them, or Mail with this subject (Re: and Fwd: left out), as Outlook's Find Related does. The same three are in the command palette, and Settings › Shortcuts can give them keys. A very long address is shortened in the menu; the search takes it whole. Thanks, [ososstar](https://github.com/ososstar), for the idea.
- **Nimbra for Intel Macs.** Each release now has a version for Macs with an Intel processor, on the downloads page beside the Mac download. It updates itself like the main one, and if it finds itself on an Apple silicon Mac it moves to the main version. It is built for Intel Macs and tested by people who use them. Thanks, [MbarkT3STO](https://github.com/MbarkT3STO), for the suggestion.

### Changed
- **Click the Undo pill to put it away.** A click on it, away from Undo, closes it at once instead of waiting; ⌘Z still undoes after. The pill of a message being sent stays until its countdown ends.

### Fixed
- **Images in the reader follow your setting.** Remote images now load by themselves in the reader too when Settings loads them, as they do in an email's own formatting. When they're held back, the reader no longer adds an "Image" line for each one under the Load images strip.
- **One slow account no longer holds up every account's inbox.** The combined Inbox (and every other mailbox shown for all accounts) waited for the last account to answer, up to a minute, so one mail server slow to sign in kept the whole list loading. It now shows what has come after a moment, keeps the slower account's mail from before on screen, and puts its new mail in when it answers, as search already did.
- **Mail works with antivirus that checks your email.** Norton 360's Email Protection, and other antivirus or work networks that look inside secure connections, made Nimbra refuse every server with "certificate could not be verified" while other apps worked. Nimbra now also trusts the certificates your system trusts, as browsers do; anything else is still refused. Checking for updates works behind them too. Thanks, [ososstar](https://github.com/ososstar), for the report.
- **Closing a message's own window no longer quits Nimbra on Linux.** A new message opened in a window of its own, closed with the window's close button, took Nimbra and its main window down with it. Only that window closes now. Thanks, [dato0011](https://github.com/dato0011), for the report.
- **An email's own window has no gap before its buttons on Windows and Linux.** Its toolbar kept room on the left for the Mac's window buttons, which those systems put in the title bar. The buttons now start at the edge, as far in as on the right and as in the main window.
- **A reply stays in its conversation.** A reply to a message deep in a conversation named only that message as the one it answers, so the conversation's first message dropped off: over IMAP (and in other mail apps that group replies the same way) the reply went into a conversation of its own and never showed in the one it answered. It now carries the whole chain. Thanks, [ju-li](https://github.com/ju-li), for the report.

## [0.1.54] - 2026-12-11

### New
- **Nimbra as an AppImage.** Each release now has an AppImage for x86_64 and ARM: one file that runs on most Linux desktops from 2022 on (glibc 2.35 or newer, so Ubuntu 22.04 and Debian 12 too), with WebKitGTK and GTK inside, so there is nothing to install first. Make it executable and open it. It updates itself, keeping its name and folder. Thanks, [ad-on-is](https://github.com/ad-on-is), for the suggestion.
- **Move to a new Mac with one file.** A settings backup (Settings › General › Backup) now also brings back your accounts: import it on another Mac and each account is added, with its name, color and signatures, ready for you to sign in again. Passwords and sign-ins are never in the file.
- **Report spam with `!`.** Press `!` to move a thread, or every picked thread, to Spam (Junk on Outlook and most mail servers) and go to the next one; Undo brings it back. In Spam, `!` moves it back to the inbox. It is also in Message › Report Spam and the command palette, and like every shortcut it can be changed in Settings › Shortcuts. With the Apple Mail keys, ⇧⌘J reports spam too.
- **Name, color and sign in again for each account.** The new pencil beside an account in Settings › Accounts opens its page. Give the account a name to show in the sidebar instead of its address, and a color: while that account is shown, what is selected in the sidebar takes its color. Sign in again from there with Google or Microsoft, change an account's servers or password, or make a new Fastmail token.
- **Nimbra for Fedora, openSUSE and Arch.** Each release now has an .rpm for Fedora 40 or later and openSUSE Tumbleweed (`sudo dnf install ./nimbra-*.rpm`, or `zypper install` on openSUSE), and a PKGBUILD for Arch, Manjaro and EndeavourOS (`makepkg -si`). Both are for x86_64 and ARM. The .rpm adds Nimbra's repository, so updates arrive with the system's (dnf, zypper, GNOME Software). On Arch and Arch Linux ARM, add Nimbra's repository once, as the downloads page shows, and `pacman -Syu` brings new versions. The tarball, for any other distribution, now updates itself. Thanks, [MovinVinusandha](https://github.com/MovinVinusandha), for the suggestion.
- **Larger interface sizes: 150% and 175%.** Settings › Appearance › Interface size (and ⌥⌘+) now goes past 125%, on a screen with room for the window at that size: a laptop's screen offers up to 110% or 125%, a large monitor 150% or 175%. Move the window to a smaller screen and it draws at the largest size that fits there, then back to yours on a larger one.

### Fixed
- **A new message stays on top of the open email on Linux.** The floating message window no longer goes under the email in the reading pane, whole or along its edges, wherever it is moved.
- **The message you write is no longer black on Linux.** After the new message was moved, docked under the email, or shown again after a question such as Save this draft?, the space you type in turned black but for the line being typed. It now keeps its colors.
- **Settings fits a narrow window.** The color and app icon choices go onto more rows instead of running into each other, the mail text size slider moves under its words, and the list of sections scrolls instead of squeezing together.
- **A server whose certificate is for another name can still be added.** A mail server reached by a name of your own, as a domain hosted at DreamHost often is, shows a certificate for the hosting company's name, and Nimbra refused to connect. It now says which name the certificate is for and offers to use it, checked as usual. Thanks, [dapperfu](https://github.com/dapperfu), for the report.
- **Proton Mail Bridge and other mail programs on your computer can be added.** A server on this computer (127.0.0.1) with a certificate of its own, as Proton Mail Bridge has, was refused. Nimbra now shows its fingerprint and lets you trust that one certificate, for that account only; any other certificate is still refused.
- **A window that lost its graphics card on Linux no longer freezes.** After a driver reset, say after hours in the background, Nimbra tried to get the graphics card back on every frame, waiting each time, so the window took no clicks or keys and never drew again. It now tries again after a second, then less often, and the log says when the card was lost or recovered. Thanks, [ju-li](https://github.com/ju-li), for the report.
- **The window fits half the screen.** Nimbra's window could not be made narrower than 1120 points, so tiled to half of a 1920-wide screen (GNOME's tiling, a tiling extension, split view) it ran past the middle and its right side was cut off. It now goes down to 900: in a narrow window the list gives way first, so the reading pane keeps all its buttons, and it is back to the width you gave it when the window is wider again. Thanks, [CptWonderful](https://github.com/CptWonderful), for the report.
- **Emails are no longer black on Linux with an NVIDIA graphics card.** With NVIDIA's driver, as under XWayland on GNOME, an email in its original formatting showed as a black box. It now shows. Thanks, [CptWonderful](https://github.com/CptWonderful), for the report.
- **Pictures in a signature keep their size in a new message.** A signature's picture with a width and height, such as a 24 px icon drawn from a larger image so it stays sharp, showed at the image's full size under what you write. It now shows at the size the message is sent with. Thanks, [rebdeg](https://github.com/rebdeg), for the report.
- **The card for a new account's first load is all in your language.** For an account that is not Gmail or Outlook, Gmail added with an app password included, it read "your mail" in English inside the translated words. It now reads "Loading your mail for the first time…" in each language. Thanks, [temp](https://github.com/temp), for the report.
- **No more Inbox zero flash on Unread.** Moving between mailboxes with Unread on showed "Inbox zero." for a moment while the mailbox was checked, though it had mail, all of it read. It now shows "Nothing unread" from the start.
- **The welcome screen's account cards read from the left.** Google, Microsoft and Another address, and the line under each, were centred between the logo and the arrow. They now line up beside the logo, as they do in Settings.

## [0.1.53] - 2026-12-11

### New
- **Seventeen more languages.** Nimbra is now also in Dutch, Danish, Swedish, Norwegian, Finnish, Polish, Czech, Hungarian, Romanian, Greek, Turkish, Russian, Ukrainian, Japanese, Korean and Chinese (Simplified and Traditional), twenty-five languages in all. It follows your system's language when it is one of them, or pick one in Settings › General › Language. Dates and numbers follow the language you pick, and big titles use a serif that has its letters in Greek, Russian, Ukrainian, Japanese, Korean and Chinese. Translations by native speakers are welcome: see Translations in CONTRIBUTING.md.

- **Delete from a notification.** A new mail's notification can now have a Delete button, which moves the message to Trash. Pick which buttons notifications show (Archive, Mark as Read, Delete) in Settings › Notifications; they keep Archive and Mark as Read until you change them. Thanks, [ju-li](https://github.com/ju-li).

### Fixed
- **The line under a reply you're writing stays on one line.** Where the composer was narrow or the words longer, as in some languages, "Drop files here to attach them." and the other notes beside the paperclip wrapped onto a second line. They now stay on one line and end in "…" when there is no room.
- **A link's address no longer covers a reply under its conversation.** Pointing at a link in the email above a reply showed its address over the reply's buttons. It now shows just above the reply.
- **The line above a reply's buttons stays whole while you resize it.** Dragging the top of a reply under its conversation could hide the line between what you write and the Send buttons.
- **Big titles on an empty pane stay centred.** A title too long for one line, as in some languages ("Nothing unread in All Inboxes"), wrapped flush left and ran to the pane's edges. It now wraps centred, with room on either side.
- **"Inbox zero." always fits on one line.** Where its words ran wider than the window, the big title wrapped flush left. It now shrinks to fit, centred.
- **The search boxes follow a change of language.** Their hints stayed in the language Nimbra opened in until it restarted.
- **The language list fits in Settings.** A long list of choices now scrolls, opening on the one picked.

## [0.1.52] - 2026-12-11

### New
- **Nimbra speaks your language.** Nimbra is now in German, French, Spanish, Italian, Portuguese (Brazil and Portugal) and Albanian, as well as English. It follows your system's language, or pick one in Settings › General › Language, and every window switches at once. Dates follow it too. Something not translated yet shows in English; [help translate](https://github.com/nimbra-mail/desktop/blob/main/CONTRIBUTING.md#translations).
- **Forward an email as an attachment.** Pick Forward as attachment in the ⋯ menu above an email, or Message › Forward as Attachment, and the email goes along as a file (.eml), exactly as it arrived: its headers, formatting and attachments untouched, with nothing quoted under what you write. The file is read from your account when you send or save the draft.

### Fixed
- **An account no longer says it is offline when it is not.** When a server kept refusing one change or message that waited for the connection, the account showed as offline for good, even though its mail kept coming in. After about a minute of tries the change is set aside and you are told it could not be made, and a message goes to Drafts so you can send it again. Settings › Diagnostics now says what is waiting to go out for each account and why it has not.
- **Forwarding a newsletter keeps its layout.** A forwarded newsletter whose pictures were sized in decimals shifted right of centre, and its background colour was lost. It now goes centred, on its own background.
- **Move to finds folders whose names start with a number.** Typing "2026" in Move to moved the mail at once to your second recent place on the 2, instead of finding the folder named 2026. A number now jumps to a recent place only when no folder or label name has that digit in it; otherwise it starts finding, like any letter. Thanks, El_Duderito, for the report.
- **Notices stay with their window on another screen.** After moving Nimbra's window to another screen, the Undo pill and other notices at the bottom could show away from where they belong. They now always open centred at the bottom of the window they are about, and one from a message window opens on that window's screen.

## [0.1.51] - 2026-12-10

### New
- **Get notified about new mail in your folders.** Mail a filter or rule files straight into one of your folders or labels never notified. Settings › Notifications › Notify about can now be All folders: new mail in your own folders and labels notifies too, never in Spam, Trash, Sent, Drafts or Archive, and mail from senders you blocked never notifies wherever it lands (it goes to Blocked). On IMAP accounts your folders are checked for new mail as often as the inbox while it is on. Inbox stays the default. Thanks, [KSDaemon](https://github.com/KSDaemon), for the suggestion.
- **Count new mail in your folders on the app icon.** The badge on Nimbra's icon counted only the unread mail in your inboxes, so mail a filter or rule files straight into a folder never showed up there. Settings › Notifications › Badge counts can now count All folders: your own folders and labels too, never Spam, Trash, Sent, Drafts, Archive or mail from senders you blocked, and a conversation that is also in the inbox only once. Inbox stays the default. Thanks, [KSDaemon](https://github.com/KSDaemon), for the suggestion.

### Fixed
- **The link pill and floating messages line up at every interface size.** With Settings › Appearance › Interface size at anything but 100%, the email was cut around the wrong place: hovering a link showed an empty box instead of where it goes, and a new message floating over an email had the email drawn over its edges.
- **A reply's footer keeps its height when an update notice shows.** The footer of a reply at the bottom of the reading pane grew to match the sidebar's foot whenever a "Nimbra just updated" or "update ready" notice was there. It now stays in line with the Settings row.
- **Forwarding keeps the message as it was.** A forward used to send only the text of the message, so its formatting, links, tables and pictures were lost. It now goes the way it looked, with its pictures, and with anything unsafe in it (scripts, forms and the like) left out.
- **Undo always stops a message being sent.** Sending a message, undoing it and sending it again could send it before the bar under Undo filled, while Undo still showed, because the first send's timer kept running. Each send now waits its full time again. The same could delete a discarded draft early.
- **Loading lines and the Undo bar show in Mono.** The line that runs along the top of the list and the email while they load, the one under Inbox zero's horizon, and the bar under Undo were drawn in Mono's dark grey and could hardly be seen. In Mono they are now drawn in the text's colour: white in dark mode, black in light.
- **Emails with large pictures in them show on Windows.** An email with a big photo set in its text, such as one taken on a phone, opened blank in the original view on Windows. It now shows, and an email that still cannot be shown says so instead of leaving the pane empty.

## [0.1.50] - 2026-12-10

### New
- **Write a reply under its conversation.** Reply, Reply all and Forward now open under the conversation, across the pane, so the email you're answering stays in view while you write. Drag its top edge to make it taller. A button in its header pops it out to float and docks it back, and opening another conversation floats it. The next reply opens the way you left the last one. A new message floats as before. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **See where a link goes before you click it.** Hover a link in an email and a pill at the bottom left of the reading pane shows its real address, with the site's name standing out, in the reader and in the original view. A link's text can say anything, so a look-alike site shows as the letters it really is, and an address hidden behind a name and an @ shows the site it really goes to. Thanks, [kwinchester531](https://github.com/kwinchester531).

### Changed
- **A floating composer opens where you left it.** Move or resize the composer and the next one opens in the same place, at the same size.
- **Open in its own window replaces Full page.** ⇧⌘F and the menu now open the message you're writing in a window of its own, in front, in the composer's colours. The floating composer no longer dims the mail: an HTML email shows around it and still scrolls. The signature sits right under what you write, a click below the text writes at its end, and the quoted message shows without "> " before each line. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Your picture in From matches the recipients'.** In the composer, your picture in From is as small as the recipients' pictures in their chips, with the same room before the address.

### Fixed
- **A conversation deleted forever stays gone.** Deleting a conversation forever while Nimbra was checking for mail could bring it back to the list for a few seconds, though the server had deleted it. It now stays out. Thanks, [kwinchester531](https://github.com/kwinchester531), for the fix and the report.
- **A dragged conversation stays card-sized with no split.** With the list across the whole window, a dragged conversation's card stretched over the sidebar and its lines overlapped. It now keeps a row's size and stays under the pointer. Thanks, [kwinchester531](https://github.com/kwinchester531), for the fix and the report.
- **Send lines up with the composer's other buttons.** Send and Send later stood a little further right than Cc Bcc and the buttons at the top. They now end on the same line.
- **Key symbols sit on the letters' line.** In shortcut hints (the Send and Send later buttons, tooltips, the shortcuts window and Settings › Shortcuts), ⌘, ⇧, the arrows and the other key symbols sat a point above the letters on a Mac, and touched what came next. They are now centred on the letters, with a little room between them.
- **The update's progress bar shows in Mono.** It was drawn in Mono's dark grey on a dark card and could hardly be seen while an update downloaded. In Mono it is now drawn in the text's colour.

## [0.1.49] - 2026-12-10

### New
- **Empty Spam and Trash in one step.** Right-click Spam or Trash in the sidebar and pick Empty spam or Empty trash: after you confirm, everything in it is deleted from the server for good, not only what the list has loaded. With All inboxes shown, it empties that folder in every account. Thanks, [krzysztof-grobelny](https://github.com/krzysztof-grobelny), for the suggestion.
- **Pick conversations without opening them.** Without the reading pane beside the list, no row is lit until the keyboard moves to one (J, K or an action key lights it first), and Esc puts the light out. A row's picture turns into a checkbox under the pointer, and on every row once one is picked, to pick it without opening; Shift-click adds a range, and right-clicking a picked row acts on all of them. Thanks, [kwinchester531](https://github.com/kwinchester531).

### Changed
- What's new opens the version's own page on nimbra.me.
- **Clearer icons.** Each action's icon now says what it does: the star fills while a conversation is starred and Remove star has its own, Move to shows a folder with an arrow, Mark as unread shows an envelope with a dot and Mark as read an open one, Report spam shows a ban sign instead of the bell Reminders use, and Block sender, Print and All inboxes have icons of their own. The ⋯ menu offers Mark as read or Mark as unread, whichever the open conversation needs. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Smoother drag and drop.** A dragged conversation, mailbox, label or account now stays under the pointer as you drag it. A mailbox, label, account or profile picture source lifts off as the row itself, in its own shape and size, and lands back in that shape. A dragged conversation lifts off as its row and turns into a small card over the sidebar, so you can see where it will land, and back into the row as it leaves. When you let go it shrinks into its new place, or flies back to where it came from if it wasn't dropped anywhere. While you reorder mailboxes, labels, accounts or profile picture sources, the other rows slide aside to open a gap where it will go, each taking its dividing line with it. With Reduce motion on, nothing animates.
- **Search answers at once.** Searching for a person (picking them in the search panel, or typing `with:` and their address) now shows the mail kept on this computer straight away, in the panel and the list, while the server is asked for the rest. So even when Gmail asks Nimbra to slow down, as it can just after opening, results show without waiting on it. Gmail's own results come sooner too: a search goes ahead of everything else Nimbra is asking Gmail for, and conversations Nimbra has listed before, a relaunch ago too, are not fetched again (nimbra-core 0.1.54).
- **Built on GPUI 0.3.** Nimbra now draws with the newest release of its UI framework. Nothing should look or work differently, and several fixes Nimbra carried on its own now come from GPUI itself.

### Fixed
- **Long plain-text emails show to the end.** A plain-text email stopped after its first 20,000 characters, mid-line and with nothing to say so, so a long one (a server's log, a report sent as text) could not be read to its end. Its first 200,000 characters now show, and a longer one ends with a note and Show the whole message.
- **A draft sent or deleted elsewhere no longer breaks its composer.** A Gmail draft still open in Nimbra after it was sent or deleted on another device kept failing to save with "Gmail error 404" or "Message not a draft", or said "Saved to Drafts" for a draft that was gone. Now the composer finds out as it saves, and whenever you come back to Nimbra: a callout across the composer says the message was already sent, or the draft deleted, and what you write from then on is saved as a new draft. Edits made while it was deleted are saved as a new draft instead of lost. Send on a draft that is gone sends nothing and says why; Send again sends it as a new message. A draft already open in a window of its own comes forward instead of opening twice (nimbra-core 0.1.54). Thanks, [clementvnrd](https://github.com/clementvnrd), for the report.
- **Address suggestions on Windows and Linux.** Typing in To, Cc or Bcc showed no suggestions there: the list's window was placed with macOS's screen coordinates, which the other systems don't have. It is now placed as the menus are, and on Windows the list no longer takes the keyboard from the field, and a click on a suggestion picks it instead of closing the list. Tooltips and other pop-ups that don't need the keyboard no longer take it on Windows either.
- **Moving the window is smoother.** Dragging the window, from one screen to another too, no longer draws all of it again at every step of the drag, so a long list of conversations no longer makes the move stutter. It is drawn again only when it changes size or reaches a screen with a different resolution.
- **Double-click selects a word in text fields.** In every field (search, To, Cc and Bcc, Subject, account sign-in, signature names and the others) a double-click now selects the word under the pointer, and dragging after it extends the selection a word at a time. A triple-click selects the whole field. In a password field a double-click selects all of it, as on the Mac. Thanks, [krzysztof-grobelny](https://github.com/krzysztof-grobelny), for the report.

## [0.1.48] - 2026-12-09

### New
- **A conversation opens on what is new.** Its unread messages show open where they are instead of folded, and leaving a conversation folds it back to how it first showed. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Mark done after replying or forwarding.** A new switch in Settings › Composing: once a reply or forward has been sent, the conversation it answers is marked done and leaves the inbox, as with E. Off by default, and an undone send leaves the conversation where it was.
- **Back up and restore your settings.** Settings › General › Backup exports your preferences, signatures, typed addresses, label colours, shortcuts, swipe actions and app icon to one file, and imports them again, on this Mac or another. Accounts are matched by their address; sign-ins and mail never go in the file. Importing asks first and names any account in the file that isn't on this Mac yet (nimbra-core 0.1.53).

### Fixed
- **Deleted messages stay out of a conversation.** When someone replied to a conversation you had deleted, or a reply to it landed in Spam, the old message came back: shown, counted, and restored with Restore or Not spam. A conversation now shows only the messages in the mailbox it is listed in, as Gmail does: in the inbox, a line says "1 deleted message" (or "1 message in Spam") with Show to see them in place; in Trash or Spam, only the messages there, with a line for the others. Restore and Not spam bring back only those messages (nimbra-core 0.1.52). Thanks, [kwinchester531](https://github.com/kwinchester531), for the report.
- **Key symbols line up in shortcut hints.** ⌘, ⌥, ⌃ and the other key symbols in tooltips, on the Send and Send later buttons and in the shortcuts window came from a fallback font, smaller than the letters and below their line. They are now drawn as icons the letters' height. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **As much space under a conversation as over it.** The reader left 24 points under the last message and 40 over the first; it is now 40 under too, so the end of an email no longer sits against the bottom of the pane.

## [0.1.47] - 2026-12-09

### New
- **Long conversations open shorter.** A conversation of five or more messages shows its first message, one line for the ones in between with their senders' faces ("4 hidden messages from Ana, Jonah and Mira"), and its last two, the newest open. Click the line to show them. An icon beside the subject opens every message at once (Expand all) and folds them back (Collapse all), and the newest message now always stays open. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **A signature for each address.** Settings › Composing › Signatures by address gives each of an account's other addresses its own signature, or none, instead of the account's default, and changing From to another address of the same account now changes to its signature. A Gmail address with a signature in Gmail, the account's own included, has **Use Gmail's**, which adds it as one of the account's signatures. Thanks, [krzysztof-grobelny](https://github.com/krzysztof-grobelny), for the suggestion.
- **See how Gmail sends each address.** Settings › Composing › Addresses shows each Gmail address as **From Gmail**, or **Via** the SMTP server Gmail hands it to. An address on another domain that Gmail sends itself has an amber **From Gmail** pill and a warning: its mail may fail DMARC, so some recipients may treat it as spam, with how to fix it in Gmail. Thanks, [krzysztof-grobelny](https://github.com/krzysztof-grobelny), for the suggestion.

### Fixed
- **One's buttons are blue.** With the One colors, primary buttons (Send, Restart, the update pill) went from blue to purple and looked like Nimbra's own. They are now One's blue. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Deleting a draft deletes it.** In Drafts, Delete (the toolbar, Backspace, the row menu) moved the whole conversation to Trash, on Gmail with its other messages. It now deletes only the draft once the Undo delay is over, as Discard does, and the conversation's other messages stay where they are. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Gmail's Send mail as settings are followed.** A new message on a Gmail account starts from the address Gmail starts new mail from, as does a reply to mail sent to none of your addresses, and mail from an address with a reply-to address in Gmail, the account's own included, says replies go there (Reply-To). Both are shown under the address in Settings › Composing › Addresses. Thanks, [krzysztof-grobelny](https://github.com/krzysztof-grobelny), for the suggestion.

## [0.1.46] - 2026-12-09

### New
- **Choose where attachments are saved.** Settings › General › Save attachments to: Downloads, a folder you choose, or Ask each time for a Save dialog. Save's tooltip names the folder, and if a chosen folder is gone (an unplugged drive), the file goes to Downloads and Nimbra says so.
- **Google Icons.** A new source for senders' pictures in Settings › Appearance › Profile Pictures: the icon of the sender's company website as Google keeps it, for websites that turn apps away or answer too slowly. It's off by default, since Google sees the sender's domain and your IP address. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Label colors.** Edit label (and New label) has a Color row: Automatic, or one of ten colors. A Gmail label's color is kept in Gmail, so it matches Gmail on the web and on your phone, and a color picked there shows here. Other accounts keep the color on this computer, and a renamed folder keeps its color. Labels without one keep their automatic color, and Mono keeps every label plain.

### Fixed
- **Attachments on Windows and Linux.** The preview button did nothing there, and Save didn't show the saved file. The button beside Save is now Show in Folder: it saves the file and opens its folder with the file selected (Explorer on Windows, your file manager on Linux).
- **Search shows your kept mail at once.** Searching the open account listed nothing until Gmail answered, which could take 10 seconds or more. Mail already on your computer that has every word you typed now shows right away, and Gmail's answer, which reaches further back, takes its place when it comes. Searches using Gmail's own words (`from:`, `has:attachment` and the like) still go to Gmail.
- **A new Gmail account no longer runs into Gmail's limit.** Right after signing in, Nimbra read your past mail for people at full speed beside everything else, until Gmail asked it to slow down and held back the inbox and search too. That reading now waits its turn, and after Gmail asks Nimbra to slow down, quitting and opening Nimbra again no longer starts at full speed.
- **A search held back by Gmail's limit says so.** It said "The mail server took too long to answer". It now says Gmail asked Nimbra to slow down, and tries again by itself.
- **The Settings row follows the account you're on.** The row at the bottom of the sidebar showed the default account whichever one was open. It now shows the account you pick in the sidebar, switching as you pick it, and opens Settings on that account; under All inboxes it shows Nimbra's icon and how many accounts there are. A long address ends in "…" instead of being cut off.
- **Notices stay on Nimbra's desktop.** A notice such as Message sent, the Undo pill and Nimbra's menus showed on every desktop (Space) you swiped to while they were up. They now stay on the desktop with Nimbra's window.
- **Fuller previews for IMAP mail.** When the start of a message says little (an email that opens with pages of styles, or a text version that is only links), Nimbra now asks the server for its preview, or reads the start of the HTML version, once, in the background. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **No drawn lines in previews.** Dividers and underlines a sender draws with characters (`-----`, `=====`) no longer fill list previews. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **More website icons.** A site whose page says its icon is small, and has no `/favicon.ico`, now shows its icon instead of initials. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Whole subjects in the list.** A subject with a comma showed only up to it ("Q4 launch plan, final review" read "Q4 launch plan"). The list now shows the whole subject, cut short only where the row runs out of room. Thanks, [kwinchester531](https://github.com/kwinchester531).

## [0.1.45] - 2026-12-08

### New
- **Command palette.** ⌘K opens one bar for everything: type a few letters of an action, a mailbox, a label or an account and press Return. Each action shows its key, so it teaches them as you go, and the last row searches your mail for what you typed. Also in Edit › Command Palette….
- **Move to with the keyboard.** V opens Move to in the same bar: the open or picked conversations' labels or folders, the inbox and Spam, found as you type (acm finds Clients/Acme), with the last places you moved to on 1, 2 and 3. A conversation moves only within its own account. Also in Message › Move To….
- **Search shows where each result is.** The search panel's results show their mailbox (Inbox, Done, Trash…) and first label, as the full results list does, and a scheduled message says Scheduled. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Colours for the light and dark themes.** Settings › Appearance › Colors picks the theme's colours: Nimbra, Mono, One, Nord, JetBrains or Meridian, each in light and dark, so System, Light and Dark work as before. Buttons, labels, the loading bar and darkened emails follow the colours chosen. Thanks, [kwinchester531](https://github.com/kwinchester531).

### Changed
- **New keys.** ⌘K is now the command palette (Snooze stays on H), V is Move to, and Show original formatting or the reader view moved to ⇧V. If you chose the Gmail keys, ⌘K moves to the palette too. Every key can still be changed in Settings › Shortcuts.
- **Esc closes Settings.** In the Settings window, Esc goes back from a page (Blocked senders, adding an account) as before, and closes the window from a section, as ⌘W does.
- **Folders on IMAP and Microsoft accounts.** Where a message is in one folder, the app now says folder everywhere (New folder, Edit folder, Delete folder, the sidebar and the command palette) with the folder icon, and the Label button is gone from the reader, the message window and picked conversations: Move to files the mail. Gmail and JMAP keep labels. Under All inboxes, the section says Folders when every account has folders. Thanks, [kwinchester531](https://github.com/kwinchester531).

### Fixed
- **A folder's unread count moves at once.** On IMAP and JMAP accounts, marking a conversation read or unread in a folder, or opening it, changed the folder's count only at the next check for mail. It now moves the moment you do it, as the inbox's does. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Less memory for pictures.** Pictures in emails and sender pictures now leave the graphics memory when they're no longer shown: a large one held on to its space, and a sender picture stayed there for good. Sender pictures are kept to the 512 most recent, and the blurred wallpaper behind the sidebar takes a tenth of the memory it did on large displays. Thanks, [buraksoy99-a11y](https://github.com/buraksoy99-a11y).
- **IMAP previews show the sender's own words.** In the list, a plain-text message's preview could show a header block the sender left in the body, HTML tags, a whole web page sent as text, or a text version's link addresses; these are now left out. A `<` in a sentence (`a<b`) no longer cuts a preview short. Messages already shown keep their old preview until they are fetched again. Thanks, [kwinchester531](https://github.com/kwinchester531).

## [0.1.44] - 2026-12-08

### Changed
- **Large IMAP mailboxes show sooner.** The inbox of an account added with a password (a Gmail app password, iCloud, Fastmail, any IMAP server) shows once its newest 100 messages are in, instead of 300, and the rest come in the background. Adding an account checks its incoming and outgoing servers at the same time, and a connection that went quiet (after a sleep, on a new network) is noticed in seconds instead of a minute.

### Fixed
- **Move to › Inbox from a label moves the conversation.** On IMAP accounts, where a label is a folder, it copied the message to the inbox and left it in the folder, or did nothing on servers that keep a message in one folder. It now takes the label off as the conversation goes to the inbox, as Gmail's Move to does, and Undo puts it back in the folder only. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Dropping conversations on a label moves them there.** A drop only added the label, so on IMAP accounts the conversation stayed in the inbox until the next refresh. It now does what Move to does: out of the inbox at once, with Undo. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Dark emails no longer show a blank white box.** In the dark theme, an email with its own dark styles that missed a light box inside showed that box white with white text. The box now takes the dark around it; light boxes with dark text, such as white buttons, stay as sent. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Pictures drawn as backgrounds no longer sit on a white square.** With Darken emails on, an icon or picture an email draws as a CSS background (such as the trophy in Google Search Console's monthly email) kept the white of the box around it. It now shows on the dark, as other pictures do.
- **A message you send shows in Sent at once.** On IMAP accounts, a message just sent could be missing from Sent for up to 5 minutes, even after a reload. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **No second copy in Sent.** On servers that file a sent message in Sent themselves a few seconds later, Nimbra filed its own copy too. It now waits for the server's. Thanks, [kwinchester531](https://github.com/kwinchester531).

## [0.1.43] - 2026-12-08

### Fixed
- **Nimbra no longer quits at launch on macOS 26.** Since 0.1.41, Nimbra could quit as soon as it opened on macOS 26, when it drew more than one email at once.

## [0.1.42] - 2026-12-08

### Fixed
- **Nimbra 0.1.41 for Linux and Windows.** 0.1.41 came out only for the Mac: its Linux and Windows versions did not build. This release brings its changes to Linux and Windows. On the Mac, nothing changes from 0.1.41.

## [0.1.41] - 2026-12-08

### New
- **Shortcuts like Gmail, Apple Mail or Outlook.** Settings › Shortcuts › Keys like sets your shortcuts to the ones you know from Gmail, Apple Mail (on a Mac) or Outlook in one step; Nimbra's own stay the default. Change any key afterwards and the row says how many differ from the set you chose, and Reset all shortcuts goes back to that set. Each set has only keys its app's own help lists. Gmail's `v` (Move to) is next.
- **Swipe to clear your inbox.** Swipe a row with two fingers on the trackpad, as on iPhone: right for Done, left for Snooze and Trash, and all the way left to trash it at once. The row slides out and the rows under it close up smoothly, with Undo as for the keys. Settings › General › Swipe actions sets what each way does: Done, Snooze, Trash, Read, Star or nothing.

### Changed
- **Nimbra opens with your mail in it.** The window's first frame already has the mailbox you left, its list and the email you were reading, where it used to show loading rows and then an empty pane until the email was drawn. Nimbra reads your mail while it starts, and keeps a picture of the open email in your account's encrypted store when you switch away, to show until the email itself is ready. In one test, Nimbra looked finished 760 ms after launch instead of 1,300 ms.
- **Nimbra uses less memory.** Memory Nimbra is done with goes back to your Mac after it has finished something (reading emails, closing one, switching to another app), instead of counting as Nimbra's until macOS asks for it, and never while nothing is happening, so Nimbra stays as quiet in the background as before. Each window keeps a third frame ready only while it draws one after another, and the buffer for the sidebar's rounded shapes covers only the sidebar. Fewer emails are kept ready around the one you read, and their stand-in pictures, shown while a conversation opens or folds, are kept at a smaller size. In one test, reading nine emails took Nimbra to 328 MB before and settles at 108 MB now, with its email process at 138 MB instead of 186 MB.
- **IMAP accounts are faster on slow connections.** Nimbra sends fewer commands to the server: signing in takes fewer round trips, and the inbox shows sooner the first time (in one test on a link where each round trip took a second, after 11 seconds instead of 20). Opening an email no longer waits behind mail fetched ahead in the background.

### Fixed
- **The loading card no longer shakes while you move the window.** The card at the bottom of the window, shown while a new account's mail comes down for the first time or an update downloads, was closed and opened again at each step of the move. It now stays and moves with the window.
- **iCloud folders open after a message was read.** Reading a message could make a folder fail to open on iCloud and other servers that report changes early, with an `Unexpected Response` error. It now opens.
- **Errors no longer say Gmail on other accounts.** A message that was no longer on an IMAP or JMAP server was reported as a Gmail error.
- **Website icons for more senders.** Sites whose only icon is an older 8- or 24-bit one now show it instead of the sender's initials. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **No bulk-mail service's icon on its customers' mail.** Mail sent through Constant Contact, Mailchimp, AWeber or Medallia no longer shows that service's icon for unrelated senders. Thanks, [kwinchester531](https://github.com/kwinchester531).

## [0.1.40] - 2026-12-07

### Changed
- **Diagnostics tells when things happened.** Each line of the log starts with the time it was written, and the report says when it was made and which mailbox was on screen, so a slow step can be told from a stuck one.
- **Emails take much less memory.** Every email open or kept ready had a web process of its own; they now share one, so a conversation uses about half the memory it did (256 MB instead of 529 MB on a Mac in one test). Opening and moving between emails is as fast as before. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Less memory for each window on Macs with Apple silicon.** The buffer rounded shapes are drawn into no longer holds memory of its own. Thanks, [kwinchester531](https://github.com/kwinchester531).

### Fixed
- **Large IMAP mailboxes load much faster the first time.** To find a folder's newest mail, Nimbra asked the server for the number of every message in it. On a Gmail account with an app password and hundreds of thousands of messages, that took about half a minute for All Mail and again for Sent, so the first load ran out of time and the inbox kept loading. Nimbra now asks only for the messages it shows, so a folder's size no longer slows it down. The same goes for each older page of mail and for the people Nimbra suggests when you write.
- **Diagnostics no longer says Nimbra is waiting on the server once the mailbox has loaded.** The line about the server taking a while stayed in the report after the wait was over.
- **Reading emails no longer adds to the memory Nimbra uses.** Each email's picture stayed in memory until Nimbra quit, and another with every resize; it is now let go with the email. Thanks, [kwinchester531](https://github.com/kwinchester531).

## [0.1.39] - 2026-12-07

### New
- **Your name on mail you send.** IMAP, Microsoft and JMAP accounts sent mail from their address alone, so it arrived from john@smith.com rather than John Smith. Settings › Composing › Addresses now has Your name for each of these accounts: mail from its address goes out as John Smith <john@smith.com>, drafts and mail sent later included. Leave it empty to send the address alone. Gmail accounts keep the name set in Gmail's own settings.
- **Help with app passwords.** The form for another address has a Help button next to Add. It opens the app passwords guide at your provider's section (iCloud, Yahoo, AOL, Gmail or Fastmail) when the address is one of theirs.
- **Diagnostics.** Help › Diagnostics… (Settings › Diagnostics on Windows) shows a report of how Nimbra is doing: your accounts by kind, how far their mail has come down, and what Nimbra noted while it worked: each step of adding an account (signing in to the incoming and outgoing servers, with the server's answer when it refuses), each folder downloaded the first time, and any mailbox that did not load, with why. Copy it, or email it to support with one click: the message opens for you to add what happened, and nothing is sent until you send it. Addresses, passwords and sign-ins are hidden, and none of your mail is in it.

### Fixed
- **Images in an email are no longer listed as attachments.** Logos and pictures in a signature, as Outlook sends them (image001.png, image002.png…), showed in the email and again as files under it. An image the email shows is now part of it, and only real files are listed, on every account.
- **Signing out from Settings keeps Settings in front.** The main window no longer jumps in front of it when the notice about the account shows.
- **The account form no longer moves as you add an account.** The note under the password stays on one line while Nimbra checks it, and Back is a framed button on the left, apart from Help and Add.
- **Gmail with an app password loads, and stays quick.** An account with many labels and an empty inbox kept loading and slowed the app down, with few messages showing. Nimbra now reads each message's labels from Gmail itself instead of every label's folder, fills older mail on a connection of its own, and treats Gmail asking it to slow down as a wait rather than a sign-out.
- **Done on Gmail with an app password is Gmail's own.** It lists everything archived, in Gmail or in any app, and archiving no longer makes an "Archive" label.
- **A slow first load no longer piles up.** Nimbra waits for the try it gave up on to end before it tries again.

## [0.1.38] - 2026-12-07

### New
- **Search the Labels and Move to menus.** Both menus listed only your first 12 labels, with nested ones as flat paths. They now list every label as the sidebar's tree, with nested labels folded under their parent, and a search field at the top: type to narrow them by name, and Return picks the first match. Move to also has Create new…, which makes a label and moves the conversation into it. Thanks, [kwinchester531](https://github.com/kwinchester531).

### Changed
- **Labels starting with an emoji come first.** Labels and folders whose name starts with an emoji or another symbol sorted after every letter, at the bottom of the sidebar. They now come first, at each level of nested labels, as Finder lists them, and the Nest under picker uses the same order. Thanks, [kwinchester531](https://github.com/kwinchester531).

### Fixed
- **Deleting a conversation on an IMAP account takes your own messages too.** Your replies in Sent and your drafts stayed behind when you moved a conversation to Trash or Spam, unlike on Gmail, and a message you sent yourself stayed in Sent while Nimbra showed it only in Trash. The whole conversation now goes, and Restore and Not spam put each message back where it was: your replies back in Sent, not in the Inbox.
- **A message that arrived twice moves as one.** On mail servers that keep each message in one folder, deleting, archiving or labeling a message that was in a folder twice (imported again, or delivered twice) moved only one copy, so the other stayed in the Inbox on the server. Every copy now goes. Thanks, [kwinchester531](https://github.com/kwinchester531).

## [0.1.37] - 2026-12-06

### Fixed
- **Select all selects the whole mailbox.** ⌘A and Select all picked only the conversations loaded so far, a page or two of a large inbox, unless you scrolled all the way down first. Now the rest of the mailbox loads and is selected as it comes, and the count grows until every conversation is in, up to 2,000. Changing the selection or the mailbox stops it.
- **The Unread count under All inboxes.** In every account's mailboxes together (All inboxes, Spam and the others), the number beside Unread counted only the conversations loaded so far and climbed as more loaded. It now shows the sidebar's count, every account's added up, from the start.
- **A message you send to yourself is unread until you read it.** On an IMAP account, the read copy in Sent made the copy in your Inbox look read too, and opening it never marked it read on the server. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **An IMAP folder's unread count is of conversations.** IMAP accounts counted unread messages where Gmail and Microsoft count unread conversations, so a folder's number in the sidebar changed depending on which mailbox was open. It now counts conversations everywhere. Thanks, [kwinchester531](https://github.com/kwinchester531).

## [0.1.36] - 2026-12-06

### Changed
- **Nimbra runs on macOS 13 and newer.** It said it needed macOS 26; it runs on macOS 13 Ventura, 14 Sonoma and 15 Sequoia too, tried on 13 and 15 (opening the download, the mailbox, a message, writing one and Settings).

### Fixed
- **Mark done on hundreds of conversations no longer freezes Nimbra.** Picking many conversations (Select all on a full inbox, say) and marking them done, trashing or labelling them sent a request for each one all at once. They took every thread the app works with while they waited on the mail server, so mailboxes stopped opening and the window seemed stuck until Nimbra was force quit. They now go out a few at a time, in order, and the rest of the app keeps working meanwhile. Quitting before they are through keeps the rest for the next launch.
- **The Unread count in a large mailbox.** The number beside Unread at the top of the list counted only the conversations loaded so far, so an inbox with hundreds unread could say 1. Until the whole mailbox is loaded, it now shows the same count as the sidebar.
- **A Gmail account Gmail slows down recovers instead of looking frozen.** When Gmail asked Nimbra to slow down (an account over its quota, with another app on it, say), only part of Nimbra did, and refused requests were tried again at once, so the account could stay over its quota and look stuck for hours. Nimbra now pauses the account a moment, sends more slowly for a while and speeds back up once Gmail is calm. An account Gmail never slows down is as fast as before.
- **Read and unread changes stick on more IMAP servers.** On some servers a message read in Nimbra turned unread again, and messages read in other apps never showed as read. Nimbra now checks every message's read state when the server's list of changes leaves one out. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **IMAP messages open at once while Nimbra checks for mail.** On an account with many folders, opening a message waited for the check for new mail to go through every folder, and could take seconds. It now opens on a second connection meanwhile. Thanks, [kwinchester531](https://github.com/kwinchester531).

## [0.1.35] - 2026-12-06

### New
- **Spam shows its unread count.** The Spam mailbox in the sidebar now has a count of its unread conversations, like the Inbox and labels, so a real message caught as spam does not go unnoticed. It goes up and down as you mark conversations spam or not spam, read or unread. Trash, Sent and All Mail still have no count. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Long reply chains fold away.** The earlier messages a reply quotes under what was written now fold behind a "•••" toggle under the message, as in Gmail, in the original view and in the reader. Click it to show them below. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Act on several conversations with No split.** Picking two or more conversations turns the list's header into the reading toolbar's actions: Done, Snooze, Select all, Star, Label, Move to, Trash, and More for read, unread and spam. Beside the list, the picked conversations show as a small stack above the count, and Undo says how many it brings back. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Starred first.** Settings › Appearance › Inbox Type now has Starred first: starred conversations get their own section at the top of the Inbox, All inboxes and the Split Inbox tabs, above everything else. Each section folds away, and with nothing starred the list is as before. Thanks, [kwinchester531](https://github.com/kwinchester531).

### Fixed
- **A large IMAP account shows its Inbox at once.** The first time an account with many folders (a Gmail account with an app password and dozens of labels, say) opened, Nimbra waited for the newest messages of every folder before showing the Inbox, then said the mail server took too long. It now shows the Inbox as soon as the Inbox, Sent and Drafts are in, and the other folders' labels appear on the rows as they come. A first load that still takes too long keeps loading and tries again by itself, instead of stopping on the error.
- **Home and End in a message on Windows and Linux.** In the message you write, Home and End now move to the start or end of the line, and Ctrl+Home or Ctrl+End to the top or bottom of the message; with Shift they select, and Page Up and Page Down move the cursor a page. Before, they only scrolled the message, as on a Mac. The Mac keeps its own keys: Home and End scroll, ⌘← and ⌘→ go to the line's start or end.

## [0.1.34] - 2026-12-06

### New
- **Folders inside folders on every account.** IMAP, Microsoft and JMAP accounts now nest their folders as Gmail accounts nest labels: "New label inside…" makes one inside another, and Edit's "Nest under" moves one inside another folder or back to the top, with everything inside it. It works with each server's own way of writing folders inside folders, including servers that keep every folder inside the inbox.
- **Edit a label in All inboxes.** A label in All inboxes' sidebar can now be renamed or moved: Edit changes it in every account that has a label by that name.
- **New label in All inboxes picks its accounts.** The New label sheet opened from All inboxes' sidebar now has the same account pills as Search. All accounts, the default, makes the label in every account that does not have it yet, on their mail servers and in Gmail; one account makes it there alone, and Nest under lists that account's labels. A server that refuses the name is named, and the label is made in the others. Before, it was made in the account last shown, without saying which.

### Changed
- **App Icon is for the Mac only.** On Windows and Linux, Settings › Appearance offered other app icons, but picking one changed nothing: the taskbar and the dock take the installed program's icon. It is no longer shown there.

### Fixed
- **A new label shows in All inboxes at once.** A label made while All inboxes was open (from the sidebar or a conversation's Labels menu) only appeared in the sidebar after a refresh. It now shows as soon as it is made.
- **The update notices end in "…".** In a narrow sidebar, "Nimbra … just updated" and the update card were cut off mid-letter; they now end in "…" where they run out of room.
- **Sharp app icons in Settings.** The icons in Settings › Appearance looked jagged on a standard-resolution display and soft at a larger interface size. Each is now made at the exact pixels it is drawn at.

## [0.1.33] - 2026-12-06

### Fixed
- **The loading list matches your layout.** With No split, the list's loading placeholder drew a reading pane beside it and always used Default rows, so everything moved when the mail arrived. It now spans the window and follows the list's density. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Every message in a conversation shows its time.** A message's header and folded line showed only "Yesterday", a weekday or a date for anything before today, so messages from the same day looked alike. They now show the time, with the weekday and date unless it is today, and the year for older mail. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **An open folder keeps its unread count.** Opening a folder of an IMAP account dropped its unread count in the sidebar to nothing. It now shows the folder's unread messages. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Gmail forwards show the forwarded message.** A forwarded email showed only the note above it; the message it forwards now shows too, with everything in it. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Every folder gets its unread count.** IMAP and JMAP accounts showed a count for only their first 8 folders in the sidebar. Every folder is counted now. Thanks, [kwinchester531](https://github.com/kwinchester531).

## [0.1.32] - 2026-12-06

### New
- **Read without the split, and pick how dense the list is.** Settings › Appearance has two new choices, each picked from a preview as Theme is. Reading pane: Right of list, as before, or No split, where the list spans the window and a conversation opens in its place (Esc or the back arrow returns; J and K move without opening). Density: Default, Comfortable or Compact. Beside the reading pane, rows only tighten; with No split, Comfortable and Compact show each row on one line, with a column for the sender. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **The list is grouped by day, week, month and year.** Today, Yesterday, This Week and Last Week, then each earlier month of this year and each earlier year, under their own headings; the heading of the group you scroll through stays at the top until the next one pushes it up. Row times follow the same groups: the time today, then Yesterday, the weekday, the weekday and date, the date, and the date with its year, so yesterday's mail no longer shows only a time and older mail shows its year. Weeks start on the day your Mac's region says. Thanks, [kwinchester531](https://github.com/kwinchester531).

### Changed
- **A label's own chip stays off its rows.** In a label's mailbox every row has that label, so its chip only took room from the sender's name. Rows there now show their next label, or none, as Gmail does; in All inboxes the same goes for each account's label by that name. Thanks, [kwinchester531](https://github.com/kwinchester531).

### Fixed
- **Long addresses end in "…".** An address too long for the details card, such as a GitHub reply address, and the recipients line under the sender were cut off mid-letter; they now end in "…" where they run out of room.
- **No dark band under the toolbar.** The list, the reader and a message's own window kept an empty strip under their toolbar's border for the loading line, so a dark band showed between the border and what scrolls beneath it. The loading line now draws over the border and takes no room. Thanks, [kwinchester531](https://github.com/kwinchester531).

## [0.1.31] - 2026-12-05

### New
- **A paperclip on each message with files.** In a conversation, a message that carries files shows the list's paperclip beside its time, folded or open, in the same place so nothing moves as it opens; an image in the body is not a file. No more opening messages one by one to find the attachment. Thanks, [kwinchester531](https://github.com/kwinchester531), for the idea.
- **Nested labels and folders as a tree.** Labels named with "/" ("Finance/Investing/Bonds") now sit under the label they are in, each with only its own name, in the colour of the one at the top of its branch, as Gmail shows them. An arrow after a label with others inside folds them away and back, remembered for each account (and for All inboxes); the open label and the labels it is in always show, and the arrow keys skip what is folded. Labels side by side keep the order they were dragged into, and one whose parent is not a label keeps its whole name. Thanks, [kwinchester531](https://github.com/kwinchester531), for the idea.
- **Edit labels, and nest them.** Right-click a label for Edit…: its name, and for Gmail a "Nest under" list to put it inside another label or back at the top; the labels inside it move along, folds and all. "New label inside…" makes a label in it, and New label picks a parent the same way. Other accounts' folders are renamed with Edit, as Rename did.

### Fixed
- **Big iCloud mailboxes finish their first sync.** A message the IMAP library could not read stopped its whole folder, so a large iCloud mailbox could say "imap.mail.me.com ended the connection" every time it first synced. That message is now passed over and the rest load.
- **iCloud+ custom domains can be added.** An address on your own domain hosted by iCloud was refused with "iCloud takes only an app-specific password", however right the password, and the User name field stayed hidden. iCloud signs these in with your iCloud address: Nimbra now says so and opens the User name field to type it. Thanks, [austindotzip](https://github.com/austindotzip).
- **Sidebar sections fold away smoothly.** Folding a section made its rows vanish in the first few frames; every fold in the sidebar, sections and labels, now moves as a message folding in a thread does, the same both ways, its arrow turning with it. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Every label and folder is in the sidebar.** It stopped at 40, so an IMAP account with more folders had no way to open the rest. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Label names fit the sidebar.** A long label or folder name was cut at 22 characters whatever the sidebar's width; it now shows as much as fits, and more as the sidebar is dragged wider. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Long attachment names fit their card.** A long name ran on over Quick Look and Save; it is now cut with "…" to the room its card has. Thanks, [kwinchester531](https://github.com/kwinchester531).
- **Linux: Reply all no longer closes Nimbra, and the message you write has a blinking cursor.** Opening a reply could close the app at once (an X11 error). The editor now takes the keyboard as soon as it opens, wherever the pointer is; its cursor shows and blinks, and only the field you're typing in shows one.

## [0.1.30] - 2026-12-05

### New
- **JMAP on more servers, with your password.** Nimbra now finds JMAP on servers other than Fastmail's, such as Stalwart: through the domain's `_jmap._tcp` record, the domain itself, or its `mail.` server. These sign in with your password, or with an app password or API key where the server makes them, all in the one field; Fastmail still takes an API token. **Use IMAP instead** keeps the old way in, and **Sign in again** in Settings › Accounts asks for whichever the account uses (nimbra-core 0.1.30).

### Changed
- **The sidebar is solid on Linux.** Linux gives the window no blur, so the desktop showed sharp through the sidebar. It is opaque there now; the Mac and Windows keep their blurred see-through sidebar.

## [0.1.29] - 2026-12-05

### New
- **Fastmail accounts over JMAP.** Add Fastmail from its own card in **Add account**, with an API token in place of your password: **Make an API token** opens Fastmail's page for one, and it needs access to Mail and to Email submission. Mail is read, searched, labelled, archived and sent over JMAP, new mail arrives the moment Fastmail announces it, and your sending identities show up as addresses to send from. Any other server with JMAP works the same way, found from your address. The token is kept in your Mac's Keychain (your login keyring on Linux, Credential Manager on Windows); when it's revoked, **Sign in again** or **New token** in Settings › Accounts takes a new one. A Fastmail account you added over IMAP stays as it is, and typing a password under **Another address** still adds one over IMAP.

### Fixed
- **Each account's address shows in full in Settings › Accounts again.** Since 0.1.28, text that ends in "…" when it doesn't fit could be cut to its first few letters even with room to spare, like the addresses there. It now shows whole, and ends in "…" only when it really doesn't fit.

## [0.1.28] - 2026-12-05

### New
- **Nimbra for Linux.** Nimbra now runs on Linux (built and tested on Ubuntu 24.04, on x86_64 and arm64), with the same inbox, keys, settings and private, on-device mail as on the Mac and Windows. Install the **.deb**, or the tarball for your own account with no root. Emails show in their own formatting (WebKitGTK) and darken with the dark theme, the composer is the same rich editor, new mail arrives as desktop notifications with Archive and Mark as Read, and the unread count shows on the dock's icon (GNOME, KDE, Plank). Sign-ins stay in your login keyring. Nimbra can open at login and be your mail app for `mailto:` links, and a second launch hands its link to the one running. It draws through X11, and through XWayland in a Wayland session. Updates work as on the Mac: Nimbra says when a new version is out, **Update** installs it (your system asks for your password), and a restart opens it. The .deb adds Nimbra's signed package source, so Software Updater offers new versions too.

### Fixed
- **An IMAP account's folders show in the sidebar again.** The **Folders** section of a Zoho, Fastmail, iCloud or other IMAP account was empty, though its folders were there. They're listed again, and the keyboard reaches them too.
- **Adding a folder on Zoho no longer seems to do nothing.** Zoho keeps each message in one folder, so a conversation you file now moves there on purpose, and taking it out of the folder brings it back to the inbox. Zoho's own Templates and Snoozed folders aren't listed (nimbra-core 0.1.26).

## [0.1.27] - 2026-12-04

### New
- **Nimbra for Windows.** Nimbra now runs on Windows 10 and 11, with the same inbox, keys, settings and private, on-device mail as on the Mac. Download **Nimbra-Setup.exe** from this release: it installs for you alone, with no administrator password. Emails show in their own formatting and darken with the dark theme, new mail arrives as Windows notifications with Archive and Mark as Read, and the unread count shows on the taskbar button. Shortcuts use Ctrl where the Mac uses ⌘. Nimbra updates itself on Windows too, and only installs an update that carries Nimbra's own signature. The installer isn't signed by Microsoft yet, so Windows may warn about an unknown publisher the first time: choose **More info**, then **Run anyway**.

### Fixed
- **iCloud accounts load their mail instead of saying "You're offline".** A message with no transfer encoding, which iCloud describes in a way Nimbra's mail parser turned down, stopped the whole first download, and Nimbra called that being offline. Those messages now read as plain text, and a mail server that ends the connection says so by name in place of "You're offline" (nimbra-core 0.1.25).

### Changed
- **iCloud asks for an app-specific password.** When iCloud turns a password down, Nimbra says it needs an app-specific password, not your Apple Account password, with **Make an app-specific password**, which opens account.apple.com.
- **Signing out of a Google account ends Nimbra's access at Google.** Signing out or removing a Gmail account now revokes its sign-in at Google before deleting it from this Mac, so Nimbra leaves the Third-party apps list in your Google Account. The same Google account in Nimbra on another Mac has to sign in again.

## [0.1.26] - 2026-12-04

### New
- **Send from your other addresses.** Each account can send from addresses besides its own, such as hello@ or a second domain. Add them in **Settings › Composing › Addresses** with the name they go out with; a Gmail account lists the ones confirmed in Gmail's **Send mail as** by itself and keeps them in step. The composer's **From** menu shows each account with its addresses under it, and **Edit addresses…** opens Settings. A reply goes out from the address its message was sent to, a draft keeps its From when you open it again, and mail from any of your addresses counts as yours (nimbra-core 0.1.24).

### Changed
- **A clearer way to add Gmail while Google reviews Nimbra.** The Gmail form says why it takes an app password in a callout, with **Make an app password**, which opens Google's own page for one, and **Step by step** for the help. A password Google, Yahoo or AOL turns down for wanting an app password shows the same kind of button. **Use Google sign-in** sits apart under a line, and the Microsoft and Google cards say what they do in one line.
- **Adding an account in Settings reads like its other pages.** **Settings › Accounts › Add account** has its own title and a back link (**‹ Accounts**, then **‹ Add account** on the Gmail and Another address forms), as Blocked senders does, in place of the headings and the Cancel and Back buttons. Escape goes back a step.
- **The welcome screen offers every kind of account.** With no account yet, it shows the Google, Microsoft and Another address cards from Add account, in place of **Add Gmail** and **Use another address**, so Outlook and Microsoft 365 are there from the start. Picking one opens its form (or Microsoft's sign-in), and Back returns to the cards.

## [0.1.25] - 2026-12-03

### New
- **Bigger text for your emails only.** An **Aa** button beside Reply, Reply all and Forward over each message opens a slider, from a small A to a big A, with seven text sizes from Small to Largest (24 points). Only the emails' text changes: the list, the headers and the rest of the window keep their size. ⌘+ and ⌘- move the same slider (and say the size it's at), ⌘0 goes back to Default, and Settings › Appearance › Mail text size has the slider too. The View menu has Bigger Text, Smaller Text and Default Text Size.
- **Post-quantum encryption for mail connections.** IMAP and SMTP connections use post-quantum key exchange (X25519MLKEM768) with servers that support it, as Gmail and Fastmail do, and the usual key exchange with the rest, which still connect as before (nimbra-core 0.1.23).

### Changed
- **⌥⌘+ and ⌥⌘- zoom the whole interface.** ⌘+ and ⌘- now change the emails' text size, as in Mail and Safari; the whole window zooms with ⌥ added (⌥⌘0 for actual size), and Settings › Appearance › Interface size is unchanged. The mail text size no longer resizes the message list.

### Fixed
- **A reply in a message's own window shows whole.** Writing a reply in a message opened in its own window, the email no longer covers part of the reply (its top or its Send button) once the email scrolls.
- **A message's own window takes the keyboard.** A message opened in its own window (double-click) answers R, E and the other keys at once, without a click in it first, and still does after a reply there is sent, closed or discarded.
- **Discarding a reply keeps its message open.** Discarding a reply written in a message's own window closes only the reply: the message stays in front, with Draft discarded and Undo at its bottom, instead of the main window coming over it.
- **Undo brings a discarded reply back where it was.** Undo (the button, Z or ⌘Z) after discarding a reply in a message's own window opens the reply again there, with what you had written. Before, it came back nowhere to be seen.
- **Unread with nothing unread is empty.** Picking Unread with a thread open that you've already read no longer keeps that thread listed: with nothing unread you see Nothing unread, with no thread open. Back in All (Show all), the thread you had open is open again, unless you opened another one in Unread. Unread mail that comes in meanwhile opens as it arrives.
- **Layout library updated.** The window layout library moves to taffy 0.9.2, with grid 1.0.1, which fixes an integer overflow reported in grid (GHSA-38c5-483c-4qqp).

## [0.1.24] - 2026-12-03

### New
- **See and unblock blocked senders.** Settings › Privacy & Security › Blocked senders lists everyone you've blocked, by account, with **Unblock** beside each address, as on iPhone. Their mail already in the Blocked label stays there.

### Changed
- **A new look for Add account.** Add account opens on a welcome in Welcome's voice, as on iPhone: Google, Microsoft and a mail tile fanned out over a violet glow, the title *Add another inbox*, and each way in as a card that says what it covers (Google, Microsoft, or another address such as Zoho, iCloud, Fastmail or your own domain), with a turning arrow while Microsoft signs in. ↑ / ↓ or Tab move between the cards, and Return picks one. **Another address** opens the address and password form, with **Back**. Settings › Accounts › Add account shows the same cards.
- **New Gmail accounts use an app password for now.** While Google reviews Nimbra, its Sign in with Google is limited to a set number of people, so new Gmail accounts are added with an app password from your Google Account. The welcome screen's main button is **Add Gmail**, and the **Google** card in Add account opens the same short form: your address, the app password, and a **How?** link to the steps. Signed in with Google before? **Use Google sign-in** is still there, and accounts already signed in with Google keep working as they are.

### Fixed
- **No more "offline" after a quiet spell.** Checking for mail or opening a message after Nimbra has sat idle for a while no longer fails as if you were offline: connections the server has already closed are dropped instead of reused (nimbra-core 0.1.22).
- **Even spacing in Settings.** In a wide Settings window, a card whose text wraps onto two lines no longer runs into the gap under it, so a notice such as "Apple Contacts is not available on this Mac" sits as far below its card as every other card does.

## [0.1.23] - 2026-12-01

### New
- **Move and delete by word in every field.** In To, Cc, Bcc, Subject, search, Add account, Settings and the label sheets, ⌥← / ⌥→ jump a word at a time (in an address, each part: mira, kovac, northwind, studio), ⇧⌥← / ⇧⌥→ select by word, ⌥⌫ / ⌥⌦ delete the word before or after, and ⌘⌫ deletes to the start of the line (⌘⌦ to its end). ⇧⌘← / ⇧⌘→ and ⇧Home / ⇧End select to either end, and ⌃E goes to the end. In a password field a word is the whole password, as on the Mac.

### Changed
- **Yahoo and AOL ask for an app password.** When Yahoo or AOL turns down a password in Add account or Sign in again, Nimbra says to make an app password in that provider's Account security settings, with a **How?** link to the steps. Gmail's app password message gets the same link.

### Fixed
- **Blocked mail stays out of your inbox.** Mail in the Blocked label, or from a sender you blocked, no longer shows in Inbox, All inboxes or a Split Inbox tab, not even for a moment before it's moved away, and it never notifies. Move to Inbox from Blocked takes the conversation out of Blocked and unblocks its sender, so it stays in the inbox; Undo blocks them again. Unblock does the same. Both need a connection, and say so when there's none.
- **Sheets stay on top of the message you're writing.** With a message open, Add account, Sign in again, New label and confirmations now show whole over it, instead of the message's text covering the middle of the sheet. While one is open, everything you type goes to it: a password can no longer land in your draft, and keys like C or ⌘↵ no longer act on the window behind. When it closes, you're back where you were typing.

## [0.1.22] - 2026-12-01

### Fixed
- **Address suggestions fit their list.** As you type in To, Cc or Bcc, the suggestions list is always as tall as the people in it, with no empty space under them and no one spilling out below.
- **Menus and suggestions stay with Nimbra.** Menus, tooltips and address suggestions sit over the Nimbra window they belong to, and go behind other apps' windows with it, instead of floating over everything.

## [0.1.21] - 2026-12-01

### Fixed
- **Notices stay with Nimbra.** A message such as "1 account(s) could not be checked" no longer pops up over other apps when a background check finishes. Notices wait until you're back in Nimbra, and one on screen goes away when you switch to another app. Thanks, [slukedev](https://github.com/slukedev).
- **Crisper text in dark mode.** Light text on a dark background now has the same weight as in Mail, Safari and other Mac apps, instead of looking thin and soft. Turning off font smoothing in macOS turns it off in Nimbra too. ([#14](https://github.com/nimbra-mail/desktop/issues/14))
- **The search panel's icon follows the theme.** In light mode, the Nimbra icon at the bottom of the search panel is the light one.

## [0.1.20] - 2026-12-01

### New
- **Drag conversations to the sidebar.** Drag a conversation (or several picked ones) onto Inbox, All inboxes or an account to bring it back to the inbox, onto Done, Trash or Spam to move it there, onto Starred to star it, onto Snoozed to snooze it, or onto a label to add it. The place you drop on lights up, and Undo works as with the keys.
- **Shared signatures.** In Settings › Composing › Signatures, turn on Use in every account and the signature is in all your accounts, marked with a small people icon. A change to it shows in every account, and each account still picks its own default.

### Changed
- **Inbox zero shows right away.** An inbox or a Split Inbox tab with nothing in it shows Inbox zero at once while Nimbra checks for new mail, with a light running along the horizon when the check takes a while, instead of a loading skeleton.

### Fixed
- **No more "Not all here yet" while mail is still coming.** Right after opening, or when Gmail asks Nimbra to slow down, a mailbox or All inboxes keeps loading and tries again by itself instead of saying the rest could not be checked.
- **No flashing loading line when switching accounts.** The line only shows for a check that takes a while, and fades in and out.

## [0.1.19] - 2026-11-30

### New
- **Loading Gmail for the first time.** After you add an account, the card at the bottom of the window (the one updates use) says Nimbra is loading your mail for the first time, with a bar and how many conversations are in so far, until the download is done.

### Fixed
- **No error when Gmail asks Nimbra to slow down.** Gmail limits how fast an app may ask for mail, and right after signing in Nimbra could pass that limit and show "Something went wrong". Now the inbox keeps loading and tries again by itself, waiting longer each time; after a while it says Gmail asked it to slow down, without asking anything of you.
- **Long addresses stay on one line in the sidebar.** The address under Settings ends in "…" when it doesn't fit, instead of breaking onto a second line.
- **Restore and Not spam stay inside their banner.** In a narrow window the sentence wraps and the button keeps its place.

## [0.1.18] - 2026-11-30

### New
- **Choose the app icon.** Settings › Appearance has an App Icon section with eleven icons beside the default: Daybreak, Borealis, Ember, Tide, Graphite, Paper, Full Moon, Synthwave, Sakura, Spectrum and Luxe. The one you pick shows in the Dock right away and stays there, also while Nimbra is closed.
- **Compose from Inbox zero.** With the inbox cleared, a Compose button sits in the top right corner, so a new message is one click away without the list.

### Fixed
- **Typing always reaches the field you click.** After you clicked inside an email and then moved on (to another conversation, or to an empty inbox), the keyboard could stay with that email, out of sight: a new message's To field showed its cursor but took no typing. The email now gives the keyboard back as soon as it leaves the screen.

## [0.1.17] - 2026-11-30

### New
- **Write several messages at once.** Each window has a message of its own: reply in a message's own window while another reply is open in the main window, pop a message out into its own window and start the next one, and switch between them as you like. Each keeps its own text, its own "Save this draft?" question and its own drafts saving in the background, and closing a window asks only about the message written in it. Quitting still finishes or saves every one of them.
- **The subject can be selected and copied.** Drag across an open email's subject, or from it into the message under it, and ⌘C copies it, as with the message's text. It copies as written, on one line, however the reader breaks it.
- **Double-click a word, triple-click a line.** In the reader, a double-click selects the word under the pointer and a triple-click the whole subject or paragraph, ready for ⌘C or Copy.
- **Right-click to copy.** Right-click the subject or a message's text for a menu with Copy: it copies what is selected, or the word under the pointer when nothing there is.
- **Sender pictures on notifications.** New-mail notifications show the sender's picture beside the text. A picture not found within a second is left out, so notifications are never held back. Turn it off in Settings › Notifications › Show sender pictures. Thanks, [slukedev](https://github.com/slukedev).
- **Encrypted DNS for profile pictures.** Settings › Privacy & Security › Profile Pictures has Encrypted DNS, on by default: picture sites and their logo records are looked up at 1.1.1.1 over HTTPS, so your network does not see which senders are looked up. Thanks, [slukedev](https://github.com/slukedev).

### Fixed
- **Emails no longer go blank.** macOS can stop the process that draws an email in its original formatting (after sleep, or when memory runs low), which left the message's body empty, under its header, until you switched accounts. Nimbra now notices and draws it again. When an email still can't be shown, the reader says so with a Try again button, instead of a blank.
- **Profile pictures show for far more senders.** iCloud and Yahoo mail now read as verified, contact photos, Gravatar and website icons show unless a message failed its check (only Business Logos still need a pass), brands that publish their logo only on a subdomain get it, and website icons made of old-style images work. Thanks, [slukedev](https://github.com/slukedev).
- **Apple Contacts leaves Profile Pictures while it is off.** It comes back in its place when turned on in Privacy & Security, and its row there reads "N contacts with an email address". Thanks, [slukedev](https://github.com/slukedev).

## [0.1.16] - 2026-11-29

### New
- **A paperclip shows which threads have files.** A small neutral pill with a paperclip sits right after a thread's subject in the list and in the search panel's results when its messages carry attached files (images shown in the body don't count). A long subject is cut shorter to make room for it, the time never moves, and on a list too narrow to keep enough of the subject it gives way. IMAP and Microsoft accounts show it with the rows; for Gmail it is asked in the background once the rows are shown, so lists open as fast as before and the paperclips appear a moment later.
- **Scheduled.** A mailbox under Snoozed lists the messages waiting to be sent later, soonest first, with who each goes to and when it sends. It is there only while something is scheduled (every account's under All inboxes) and goes away with the last one. Open one to Send now (⇧⌘S), Change time (H) or Cancel schedule (⌫, which leaves it in Drafts; Z undoes it). G then L goes there, and the Send later notice has a View button that opens it.
- **Scheduled drafts stay scheduled.** In Drafts a scheduled draft shows when it sends. Opening it there says so and keeps the time for your edits (it is not sent while you edit it); sending it from the composer sends it now, and deleting it ends the schedule instead of leaving a send that finds nothing.

### Changed
- **The shortcuts sheet has a Compose tab.** The keys for writing a message (Send, Send later, Save draft, Attach files, Tab and Shift-Tab through the fields, the full-page composer, bold, italic and underline, Add a link and Paste without formatting) have a tab of their own, and Write keeps New message, Reply and Reply all, Forward, Undo send and Send a scheduled message now. Select all (⌘A) and Right-click for more actions join Triage; Read in full view and Back to the list move to Window, which also lists Zoom (⌘=, ⌘-, ⌘0). 1 to 5 switch the tabs, and the window is no taller.
- **The reader keeps a readable width.** In a wide window, a message in the native reader stays a comfortable column in the middle of the pane, as it already did in a message's own window, instead of running across the whole pane. An email in its original formatting still takes the pane's width.
- **Split Inbox tabs reach Inbox zero too.** Clearing Primary, Updates, Promotions or Social shows the Inbox zero screen, as the Inbox does, instead of "Nothing in Primary". Not while Unread hides read mail there, or before all of it was checked. Drafts, Sent, labels and the other mailboxes still say "Nothing in …".
- **No mailbox pill over the subject.** The reader no longer repeats the mailbox you opened the thread from (such as Starred or All Mail) over its subject; the thread's labels still show under it, as in the original formatting.
- **Cc Bcc is a button the keyboard reaches.** Tab stops on it, and Space or Return opens the Cc and Bcc fields with the cursor in Cc, as a click does.
- **Attach files and Send later have shortcuts.** ⇧⌘A opens the file picker, as the paperclip does, and ⇧⌘↵ opens the Send later menu (it sends nothing until a time is picked). Both can be changed in Settings › Shortcuts, and the Send later button and the paperclip's tooltip show them.
- **Send later can pick any date.** Its menu is now the Snooze menu's: the quick times on top, then Pick a date for a day and time of your own, which refuses a time already gone. ↑ and ↓ reach Pick a date, and Return or → opens it.
- **Snooze and Send later work from the keyboard alone.** In Pick a date, Tab and Shift-Tab go through the month buttons, the days, Time, the time field and the hours, Quick times and the Snooze or Schedule button, each showing a violet ring. The arrows move the day (a week with ↑ and ↓), Page Up and Page Down a month, Home and End to the week's ends, and the month shown follows; a day gone by can't be reached. In the time field ↑ and ↓ step a quarter hour, and on the hours the arrows move and Return or Space picks one. Return snoozes or schedules, and Esc goes back one step: from the calendar to the times, from the times to closed. Tab also moves through the list of times.
- **Scheduling says to keep Nimbra open.** The notice now reads "Scheduled for tomorrow at 9:00 AM. Keep Nimbra open to send it.", with the time as short as it can be: today or tomorrow, the weekday within the week, the date after that, and the year only when it is not this one. Notices also break their lines only between words, so a word such as "it’s" is no longer split at its apostrophe.

### Fixed
- **The shortcuts sheet lists every mailbox and window key.** Its Go to row now has L for Scheduled, and the Window tab lists Print (⌘P, ⇧⌘P), Minimise (⌘M) and Hide Nimbra (⌘H). The keyboard shortcuts doc is grouped as the sheet is, with every action's default key, including Reply all, Forward, Save draft, the editor's formatting keys and the keys that can't be changed.
- **One highlighted row in menus.** In the toolbar menus and the Snooze menu, the row under the pointer and the row the arrow keys are on are the same one, so two rows never light up at once.
- **Image descriptions stay in the reader's column.** A long description of an image not loaded yet wraps under itself instead of running past the message's text.
- **Sidebar counts keep up with the list.** Trashing, deleting or discarding a draft, saving a new one, sending one, marking done, snoozing, archiving, labelling and marking read or unread now change the Drafts and unread counts at once, for the account and for All inboxes, and Undo puts them back. A mailbox listed whole is counted from its rows, and a count the server sent from before your change no longer brings the old number back for a few seconds.
- **Trashed drafts stay gone.** A draft moved to Trash from one account's Drafts no longer shows again for a moment in All inboxes › Drafts, or any other list kept from before; Undo brings it back there too.
- **Counts under All inboxes match the lists.** The account on screen's Drafts and unread counts are taken from every account's listing too, so they no longer stay at what they were when Nimbra opened (or before a draft was sent or discarded) while you stay under All inboxes.
- **A draft still saving waits in Drafts.** Its row shows dimmed with "Saving to Drafts" and does not open until the save is done, and a draft asked for just as Gmail gives it a new message is asked for once more instead of showing "Requested entity was not found".
- **A composer in its own window closes with its window.** Esc, the close button, Save draft, Discard, Send and Send later close the window too, instead of leaving the message's text showing in an otherwise empty window.
- **Save this draft? answers to the keyboard.** Esc cancels, Return saves and ⌘⌫ discards, and Cancel puts you back in the field you were writing in (To, Subject or the message), instead of always in the message.
- **Tab and Shift-Tab walk the whole composer.** Tab goes From (with more than one account), To, Cc Bcc (or the Cc and Bcc fields), Subject, then the message, and Shift-Tab goes back the same way, from the message to Subject and from Subject to the field above it. A half-typed address becomes a recipient as Tab or Shift-Tab leaves it. In a list in the message, Shift-Tab still moves a nested item back out.
- **From and the composer's menus answer to the keyboard.** With From focused, Space, Return, ↑ or ↓ opens its accounts; in it, and in the Send later menu, ↑ and ↓ move, Return picks and Esc closes only the menu, without asking about the draft.
- **A draft opens again right after it is saved.** Gmail puts a draft that is not a reply in a new thread each time it is saved, so opening its row in Drafts just after (Edit draft, or only selecting it) said "That draft is no longer in Gmail." and then "That draft is still saving." over and over. Its row now follows the draft to its new thread, in every list, and a draft saved in this session is opened by its own id, which a save never changes.
- **The hidden sidebar shows in full over an email in its original formatting.** Bringing it in from the window's left edge while reading a long email showed only its top, as the email covered the rest. The email is now cut short of the sidebar as it slides in and out, without moving or laying out the email again.
- **Switching accounts always opens the Inbox.** Switching to another account right after launch could take it back to the mailbox Nimbra was last left in (its Drafts, say) once its mail had loaded, instead of its Inbox.
- **A draft closed while it was saving no longer stays dimmed.** Closing a composer with Esc just as it saved on its own left its row in Drafts dimmed as "Saving to Drafts" for good, and it could not be opened.

## [0.1.15] - 2026-11-29

### Fixed
- **Drafts lists only what Gmail has.** A draft moved to Trash (or sent or discarded where Nimbra could not see it) no longer stays in Drafts with nothing behind it, and the sidebar's count and the list agree. Drafts kept on this Mac this way are taken out once, at the next launch; Sent, Starred and labels leave out what is in Trash or Spam too. Opening such a row takes it out of the list.
- **Editing a draft keeps its quote as it was.** Saving a draft opened from Drafts sends the message it quotes exactly as the draft had it (its formatting and its "On … wrote:" line included), under what you wrote, once. Before, the quote of a draft written in Gmail could lose its attribution and its formatting, and each save added an empty line and another wrapper around what you wrote.
- **Drafts show your latest edit.** A draft saved again shows what you saved in Drafts, not the copy kept on this Mac from before, and its row keeps its subject while it saves.
- **Drafts show what you wrote for drafts kept from before 0.1.14** too, without the message they quote.

## [0.1.14] - 2026-11-29

### New
- **Profile pictures from more places.** People show a picture instead of initials wherever they appear: the list, the conversation, search and the composer. Settings › Appearance › Profile Pictures lists the sources, asked in the order you drag them into, each with its own switch: Business Logos (the brand's BIMI logo, on as before), Gravatar and Website Icons, both off until you turn them on, since Gravatar is sent a hash of the sender's address and your IP address and a company site sees your IP address. Pictures show only for mail that passed DMARC; initials show at once and the picture fades in when it arrives. Thanks, [slukedev](https://github.com/slukedev).
- **Account pictures.** Outlook and Microsoft 365 accounts show their Microsoft profile photo (one signed in before asks you to sign in again once, from its row in Settings › Accounts), and with Gravatar on, an account whose provider has no photo shows the Gravatar of its own address. Clicking an account's picture in Settings › Accounts sets a picture of your own for it (a PNG, JPEG, GIF or WebP of at most 1 MB), kept encrypted on this Mac and sent nowhere; the × that replaces the provider's badge when a chosen picture is hovered brings the provider's back.
- **Your own mail shows your picture.** In the list, search and the conversation, mail you wrote (Sent, Drafts, what waits to be sent, your replies in a thread) wears your account's picture, from what is on this Mac. Mail that arrives claiming to be from you wears it only once it passed DMARC.
- **Find all mail with someone.** As you type a name in search, People offers up to three people: from Apple Contacts first while it is on, then people you write with, learnt from your mail. Picking one finds everything exchanged with them: what they sent, and what was sent to them or copied to them, on every kind of account. The search word is `with:` and an address, which can also be typed. Thanks, [slukedev](https://github.com/slukedev).
- **Apple Contacts.** Settings › Privacy & Security › Apple Contacts, off until you turn it on: turning it on asks macOS for permission to read your contacts. While it is on, the composer suggests the people in your contacts first, with the name saved there, search offers them in People, and their photo shows as a profile picture (a new source, Apple Contacts, first in Settings › Appearance › Profile Pictures) on mail that passed DMARC. The photo on your own card is an account's picture when the provider has none, before Gravatar. Contacts are read on this Mac, never sent anywhere, and read again when they change; what Nimbra keeps from them is encrypted like your mail and deleted when you turn the switch off, take the permission away, choose Clear mail kept on this Mac in Privacy & Security or sign out of your last account. If they could not be read, or macOS was told no, the row says so, with Try Again or Open System Settings. Thanks, [slukedev](https://github.com/slukedev).
- **See all results.** When a search finds more than the search panel shows, its last row says how many there are, "See all N results" ("about N" when the server can only estimate), and opens them all.

### Changed
- **A kept draft closes without asking.** Closing a draft you opened from Drafts, or one you already saved, saves it as it is, without asking to save or discard again. A new message you never chose to keep still asks; a draft is deleted with its Discard button or from Drafts.
- **Drafts show what you wrote.** A draft opened in Drafts shows only your own text, without the message it quotes; the quote is still there when you edit or send it.
- **Settings, tidied.** Apple Contacts is in Privacy & Security, Update automatically in General and Mark as read in Reading; keeping and clearing mail on this Mac sit together under Mail on this Mac. The default account is now Settings › Composing › Send new messages from, in place of Default and Make default in Accounts, an account's picture is changed by clicking it, and accounts are switched from the sidebar only.

### Fixed
- **Windows open where you are.** Settings, Keyboard Shortcuts, a message's own window and a composer moved to a window open over the main window, on its screen, and stay clear of the menu bar and the Dock, instead of on the main display.
- **Opening a search result no longer quits Nimbra.** A result from the search panel that the full results did not list, opened while they were still empty, closed the app; it now opens at the top of the results.
- **The loading line finishes its pass.** When something has loaded, the bar runs on out past the right edge before the line goes, instead of fading out halfway across, and a redraw no longer sends it back to the start.
- **Search no longer waits for the slowest account.** With several accounts, the search panel and All results show what has come within a second, newest first, and put each slower account's results in at their dates as they arrive. At the top of the results the new ones simply appear; scrolled down, the rows you are reading stay where they are. The loading line runs until the last account has answered.
- **The search panel no longer flashes while typing.** The last results stay until the new search has enough to fill the panel or everything has answered, instead of the panel emptying between letters.
- **Long subjects and previews end in "…".** In the search panel they no longer stop mid-letter at the edge.
- **Done works in every mailbox.** In All Mail, Starred, Important, Sent, a label or search results, Done archives a conversation that is still in its inbox, in its own account, and it stays listed there; the row's ✓ and its menu offer it too. A conversation that is done already says so instead of nothing happening.
- **The arrow keys keep the space at the ends of the results.** Moving to the first or last result in the search panel leaves the same space above and below it as when the panel opens, however fast the keys are pressed.
- **A snoozed conversation opens when you click its notification.** It shows in its inbox the moment it comes back, so the notification opens it even before the server lists it, and from All inboxes or a Split Inbox tab that holds it you stay where you are instead of being sent to the Inbox.
- **A snoozed conversation shows again when it comes back.** One snoozed from the inbox no longer stays hidden in the list after its time, until the app was opened again.
- **Another account's snooze comes back on time.** It appears in All inboxes and in the unread counts as soon as it wakes, not one check later.
- **Snoozes from All inboxes always show in Snoozed.** A conversation snoozed there before its account had finished opening is listed in Snoozed and Reminders, where it can be cancelled, and moves to its own account once that has opened. Ones filed with the wrong account before are moved at launch.
- **Accounts with the same conversation no longer mix up snoozes.** When two mail accounts both have a message, snoozing, a reply ending a snooze and opening from a notification act on the right account's copy.
- **Snooze has Undo everywhere.** Snoozing from All Mail, Starred, a label or search results offers Undo, which cancels the snooze and puts the conversation back in its inbox, and the inbox's unread count goes down at once.
- **Reminders updates when one comes back.** A reminder or snooze that wakes leaves Reminders and Snoozed right away.
- **Snooze in a conversation's own window.** Its toolbar has Snooze next to Done, and H, ⌘K and Message › Snooze… work there too.
- **"Remind me if no reply" no longer sticks.** Each time the Snooze menu opens it starts as a plain snooze.
- **A snooze that cannot come back waits before trying again.** While offline or refused by the server it tries again later and later, up to every 10 minutes, instead of every 20 seconds.
- **Signing out finishes cleanly.** The account's mail kept on this Mac is closed once its last writes are done, before its files are removed, so signing out no longer risks writing into a removed store, and quitting right after no longer risks a crash. It happens in the background, so the window never waits for it.

## [0.1.13] - 2026-11-29

### New
- **Your mail, kept on this Mac.** Every mailbox opens from an encrypted store on this Mac, at once and offline too, with no limit of a few hundred threads: scrolling reads it, and asks the server only past what it holds, so loading more goes on where it left off after a restart. What changes elsewhere (read, starred, moved, labelled or deleted on another device) changes every mailbox here at the next check. A conversation opened once opens again without the network, and search finds kept mail offline before the server answers.
- **Keep mail on this Mac for.** A new row in Settings › Privacy & Security chooses how far back mail is kept: 3 months, 6 months, 1 year (the default), 2 years, 5 years or everything. Older mail fills in quietly in the background, paused while a page loads or a message is sent, and the row says how far it has come. Mail older than the window and the messages of conversations not opened for a while (past 1 GB) are let go each day; signing out removes it all.
- **Preview what you attach.** Each attachment in the composer has an eye that opens it in Quick Look, and a × that takes it off (only the × does now, not a click anywhere on it). A file carried over from a forward or a draft is downloaded first.
- **Attachments sit above Send.** They moved to a row at the bottom of the composer, the last thing seen before sending. More than one line of them folds to the first, with an arrow to open the rest, on the same curve as a conversation's messages; open, the row stops at three and a half lines and scrolls, its edges fading into the composer, so the message and Send always keep their room.
- **Paste without formatting.** ⇧⌘V or ⌥⇧⌘V pastes only the text in the message and in a signature. It can be changed in Settings › Shortcuts, and the ? sheet lists it.
- **Hide Cc and Bcc again.** An arrow on the line between them folds the two fields away while both are empty.
- **Attachments look like what they are.** In the reading pane each one has an icon and colour for its kind: red for PDFs, green for spreadsheets, blue for documents, and pictures, video, audio, slides, archives, invites and code their own. Its name stays on one line, with the whole of it on hover, and saving it has a download icon.
- **Where a search result lives.** Search results show the mailbox each one is in (Inbox, Done, Sent, Drafts, Spam, Trash), so a match in the trash is not mistaken for one in the inbox.
- **Searching shows its progress.** While the search panel asks the server, the loading line the list and the reader have glides along the line under the accounts.
- **From with one account.** The composer shows who a message is from even with a single account, as an address without a menu.
- **Load images for one email.** With Load remote images off, an email in its own formatting has the same Load images button as the reader view: it shows that conversation's images, in the main window or in its own window, and the next one starts held back again.
- **More in a conversation's own window.** Its toolbar has Star, Label, Move to and More, as the main window's does. Done, Trash and Star work there even while the main window shows another mailbox.

### Fixed
- **Scrolling keeps ahead of the list.** The next page of a mailbox starts loading two and a half screens before its end, and one page stays ready below what you see, so a steady scroll no longer stops at the bottom to wait. Measured on a real Gmail account: a page that used to take 2.7 to 3.0 seconds now comes from the store in a few milliseconds, or in 0.24 to 1.3 seconds from the server past what is kept, and it is usually there before you reach it. A check for new mail running in the background no longer holds the next page back.
- **A conversation in its own window reads as in the reading pane.** Earlier messages fold to their lines and open again with the same motion, each open message has its own Reply, Reply all and Forward, and the text, emails and attachments sit as they do in the pane.
- **Typing scrolls a line at a time.** Pressing Return near the bottom of a long message no longer jumps the page half a screen every few lines.
- **The link field opens where you write.** In an empty message it opens at the top, not down by the signature, and its shadow is softer in light mode.
- **No flash in the composer.** The message area no longer shows a light strip for a moment when it is resized.
- **The loading screen matches the list.** All and Unread show while mail loads as they do once it has, with their icons.
- **Edit draft sits evenly.** The button has the same space on either side in the toolbar.
- **The sidebar's top lines up.** Reload ends in line with the search field, and the search field starts on the line under the toolbars beside it.
- **The open mailbox stands out.** Its row in the sidebar has the accent's tint, with its icon and count in the accent; account counts are plain numbers in line with the others.
- **Done has no count.** What is done needs nothing more from you.
- **Toolbars keep their edges.** The reading toolbar and a conversation's own window drop their actions' words as soon as they no longer fit, so the last icon never touches the edge.
- **Subjects in Geist.** An open email's subject is set in Geist semibold, on screen and on the printed page, in lines that use more of the width, with as much space under it as over it and Unsubscribe centred beside it. Emails that choose no font of their own show in Geist too.
- **Actions in a conversation's own window find it.** A conversation from the first Google account, opened in its own window while another account is shown, no longer says it is not in the open mailbox when you star, label, move or open its menu.
- **Confirmations fit their message.** A dialog such as Delete label is wide enough for its sentence on one line.

## [0.1.12] - 2026-11-28

### New
- **Print a conversation or one message.** The ⋯ menu and the File menu have Print conversation (⌘P), every message oldest first, and Print this message (⇧⌘P), the one you are reading with its full headers; a thread of one message just has Print. The page is new too: the subject in Instrument Serif, a compact header for each message with its sender, recipients and date, attachments by name and size, always light. Emails in their original formatting keep their own design, and their styles no longer spill over the headers or the other emails. The print panel opens once the page has loaded, instead of after a fixed wait, and the paper gets proper margins.

### Fixed
- **Menus keep the window in front.** Opening a menu (Label, Move to, ⋯, a right-click) no longer dims the window's traffic lights as if another app had come forward; the menu still takes the arrow keys, Return and Esc.
- **Menus open under their button.** Label, Move to and ⋯ open right under the button that opened them, wherever the toolbar puts it and however narrow the window, in a message's own window too.

## [0.1.11] - 2026-11-28

### New
- **Signatures, tidier.** In Settings › Composing the signatures sit on one line that scrolls sideways, New signature first in the accent; the name has a small label with a full-width field under it, and Make default and Delete sit beside Text, HTML and Preview.
- **Drag the chips.** The signature chips and the search panel's accounts scroll with a click and drag too, for a mouse without a sideways wheel; a drag never picks the chip it lets go on.
- **Change any shortcut.** Settings › Shortcuts lists every key in the app, with a search to find an action by name, and any of them can be changed: click an action's keys and type the new one (a plain letter waits a moment for a second, for keys like G then I). A key another action has asks "Replace?" first, so no key ever does two things; Reset (↺) puts a row's own keys back, and Reset all shortcuts, after asking, all of them. The ? sheet, the menu bar, tooltips and the message editor's formatting follow. Quit, copy, zoom, Escape and switching account stay as they are.
- **Gmail with an app password.** Add account takes a Gmail or Google Workspace address with an app password too, over IMAP and SMTP, from the same form as any other address. Continue with Google is still the way in. When Google wants an app password rather than the account's own password, Nimbra says so, and Sign in again asks for a new one when the old one is revoked. Thanks, [slukedev](https://github.com/slukedev).
- **Pick the accounts to search.** With several accounts, the search panel has a chip for All accounts and one for each account, under the field: click one, or press Tab and Shift-Tab, to search there. It starts on All accounts in All inboxes and on the account shown elsewhere, and a search kept open remembers its own.
- **Search every account.** A search from All inboxes, or any of every account's mailboxes, looks in every account at once and lists what it finds newest first, loading more from each as you scroll; the search panel's suggestions come from every account too. A search from one account's mailbox stays in that account, and Esc from a search of every account goes back to All inboxes. On IMAP accounts, Gmail's own words like `label:` and `category:` are left out of the search rather than finding nothing; a Gmail account added with an app password keeps them, as Gmail searches it.

### Fixed
- **Sideways scrolling stays sideways.** Swiping along the signature chips or the search panel's accounts no longer nudges the page up and down.
- **Delete a label from All inboxes.** A label under All inboxes can be deleted with a right-click, as in one account: when more than one account has it, Nimbra asks which ones to remove it from. The question says what happens to the mail too, since on a server of its own (not Gmail's) a label is a folder and its mail goes with it.
- **Typing after clicking in an email.** After a click in an email shown in its own formatting, the search panel, the composer's fields and the other text fields took no typing until Nimbra was opened again: the email kept the keyboard. Now the email gives it back as soon as anything else in the window takes it.
- **A blinking cursor.** The cursor in every text field (search, the composer's To and Subject, signature names, Settings › Accounts and the rest) blinks as it does across macOS, holding still while you type or move it.
- **Adding an address twice.** Adding an address that's already in Nimbra is refused, instead of replacing that account's sign-in. Thanks, [slukedev](https://github.com/slukedev).
- **The Add account form and the keyboard.** Escape closes the form in Settings too, typing while it checks starts over, and after a refused password the keyboard is back in the password field, ready to type over it. Thanks, [slukedev](https://github.com/slukedev).

## [0.1.10] - 2026-11-28

### New
- **Newest message first.** Settings › Appearance can show a conversation with its latest message at the top and the older ones under it, in the reader and in a message's own window.
- **Subject on its own line.** The message list gives the subject and the start of the email a line each, the avatar staying in the middle of the sender's line and the subject's. On by default; Settings › Appearance puts them side by side again.
- **The desktop behind the glass.** The sidebar's glass shows the desktop picture, blurred, where the window is on screen, rather than the windows behind it.
- **Fold the latest message too.** In a conversation, the latest message folds to its line and opens again like the earlier ones, with the same animation, from its header or its line. Each foldable message has an arrow after its time that turns as it opens and folds. A conversation always opens on its latest message, and a single email does not fold.
- **Emails you have read open at once.** The emails of the last few conversations you left stay ready, and the ones just above and below the open conversation are prepared ahead, so going back or pressing J and K shows them straight away. An email shows as soon as its text is laid out, without waiting for its images.
- **Nimbra opens where you left it.** The account and mailbox you were in when you quit (All inboxes, Sent, a label, any of them) are open again when you come back, rather than the account's Inbox. A notification you click still opens its message, and a search is not kept.
- **Drafts in Drafts at once.** A draft saved with ⌘S, or kept as its composer closes, shows in Drafts straight away: an existing draft's row is brought up to date, and a new one gets a row of its own, made from the composer, until Drafts is listed again. Edit draft on that row brings its composer back.
- **Edit draft opens at once.** A draft is fetched as its row is opened in Drafts, so Edit draft opens the composer straight away; pressed while it is still on its way, it waits for it, with the loading line under the toolbar, rather than fetching it again.

### Fixed
- **Hover with another app in front.** Rows, buttons and the pointer follow the mouse over Nimbra's windows when another app is in front, rather than only after a first click.
- **Calmer tooltips.** A tooltip casts a close, faint shadow rather than a wide one that looked like a smudge on the dark theme.
- **The glass keeps up with the window.** While the window is moved, the desktop picture behind the sidebar follows it frame by frame, rather than catching up once the move is over.
- **Menus fit their items.** A menu grows to its longest item, so Send later's "Monday morning" time (and any long name) is no longer cut off.
- **Untitled drafts.** A draft without a subject shows "Untitled", and one without recipients "Draft" (with no initials made up for it), in the list and the reader, rather than nothing or "Unknown sender"; mail without a sender shows "Unknown sender". The reader names who a message is from, "Me" for one of your accounts, rather than the draft's or sent message's recipient.
- **A draft opens to be written.** Double-clicking a draft (or pressing O on it) opens it in the composer, in a window of its own, rather than in a window to read it.
- **A conversation in order.** Its messages read oldest first and the latest last; the earlier ones showed newest first above the latest.
- **The filters as the toolbar's actions.** All and Unread are an icon and a word, as Done and Compose are, the one in use with the pressed look, which slides to the other.
- **A message's own window opens whole.** It shows once its emails are drawn, as the main window shows an email, rather than with empty space that fills in and moves; each email shows as soon as its text is laid out, with the same loading line under its toolbar. A window whose conversation's content is not on this Mac fetches it, rather than waiting for the main window, and its loading line stops if that fails.
- **Room around the address details.** Opened, the card with a message's From, To and Date has as much space over and under it as at its side.
- **Smooth folding over emails.** Opening or folding a message above an email no longer makes that email jump ahead of its header and flash: while the conversation moves, a picture of the email moves with the rest of it.
- **A calmer loading line.** While a message loads, the reader shows the same thin line under its toolbar as the list does when it checks for mail, instead of a spinner. Both lines wait a moment before showing, so a quick load does not flicker them, stay a moment once shown, and fade in and out.
- **Times as your Mac shows them.** Times and dates in the list, the reader, Snooze and Send later follow your Mac's 12- or 24-hour clock, language, region and time zone, as Mail does, rather than always a 24-hour clock in English. Mail from the last 24 hours shows its time, as Gmail does, rather than the day it came.
- **Gmail mail dated as Gmail shows it.** A message shows the time its sender sent it, as Gmail does, rather than when Gmail took it in, which for newsletters could be most of an hour apart.
- **No more stray "…" in previews.** A newsletter that pads its preview with invisible characters (or with invisible joiners between spaces) no longer leaves a long blank gap ending in "…" in the list and in a conversation's folded messages. Each mailbox loads its first page again once, so previews already on this Mac are cleaned too.
- **Labels and folders in All inboxes.** A conversation from any account can be labelled, moved to a label or folder, or have a label taken off, without opening its account first. The Label and Move to menus list the labels of the conversation's own account, and New label… makes it there. Conversations picked from several accounts at once are asked to be from one, as a label is one account's.
- **Open in Gmail from All inboxes.** It is offered for a conversation from a Gmail account, whichever account is shown, and no longer for one from another provider. From a row's menu it opens in that account's Gmail too, rather than the browser's first one.
- **Undo takes the label off at once.** Undoing a block, or a move to a label or folder, no longer shows the conversation back in its mailbox with that label still on it for a while.
- **Block a sender from All inboxes.** Blocking a conversation from another account no longer asks you to open that account first: the sender is blocked in the conversation's own account, the conversation goes to that account's Blocked label (made if it has none), and Undo unblocks them there again.
- **An email no longer flashes in the window's corner.** A message's email could show as a small square at the top left, over the sidebar, while its conversation was still loading; it now shows only once it is in its place in the reader.
- **Primary buttons take the first click.** Edit draft, Send and the other primary buttons no longer miss a click made as the pointer arrives on them.
- **A new message from the account shown.** Compose writes from the account on screen; the default account is only for All inboxes and the other views of every account.
- **A quieter composer edge.** The composer and its "Save this draft?" sheet have the app's usual border rather than the strong one.
- **"No content" for an empty message.** A message with nothing in it says so in the reader rather than showing a blank.
- **Gone is gone.** A message trashed, deleted forever or discarded here that the server has already removed stays removed, rather than coming back with an error.
- **A discarded draft leaves Drafts at once.** Its row goes as it is discarded, and Undo puts it back. Trashing the row of a draft just written here deletes that draft.
- **The whole composer dims.** "Save this draft?" dims the composer's border too, rather than leaving it bright around the dimmed composer.
- **No suggestions over "Save this draft?".** Address suggestions close as the sheet opens and stay hidden while it is up.
- **Fast scrolling at the top.** Scrolling up quickly at the top of the list no longer leaves rows (or the whole list) blank while the scroll settles.
- **A discarded draft leaves Drafts, whatever its composer knew.** Discarding from "Save this draft?" hides the draft's row at once, even when the composer had lost track of which row it was.
- **A discarded draft stays gone.** Its row stays hidden while Drafts is listed again during the undo delay, and until Gmail no longer lists it.
- **A saved draft shows once.** The row shown for a new draft as it is saved gives way to Gmail's own when Drafts lists it, and a draft Gmail already lists is brought up to date rather than shown twice.

## [0.1.9] - 2026-11-28

### Changed
- **Pop-ups centre on the mail.** With the sidebar fixed, the Undo and sending pill, notices and the update's card sit in the middle of the mail, right of the sidebar; with the sidebar hiding, in the middle of the window as before.
- **New mail is there when it is announced.** A thread that arrives goes into the Inbox and All inboxes, with its message, before its notification shows, so clicking the notification opens it at once.
- **Every account's mailboxes open at once.** All inboxes, and every account's Sent, Trash, Drafts and the rest, open from what each account keeps on this Mac and are brought up to date behind it, rather than waiting on every account. Switching accounts no longer forgets them either.
- **What's new, in the sidebar.** After an update, Nimbra no longer opens the release notes in the browser: a card above Settings says it just updated and links to the changelog. It stays until it is opened or dismissed with its X, and after another update it links to the newest notes.
- **A Help menu.** Report a Problem… (⌥⇧⌘I) opens a new issue on GitHub, with Nimbra's and macOS's versions filled in; Keyboard Shortcuts opens the shortcuts window; Release Notes opens this version's notes.
- **Keyboard shortcuts in a window of their own.** `?` opens them in a window like Settings, which stays open beside the mail until it is closed; pressed again, it brings that window forward.

### Fixed
- **Rounded corners on the search panel.** Its footer (and the command palette's) no longer shows square corners past the panel's rounded ones.

## [0.1.8] - 2026-11-27

### Changed
- **The list keeps its width.** Dragged wider or narrower, it opens at that width next time, and double-clicking its edge puts it back to its first width (as the sidebar's edge does), rather than closing the list.
- **Changes show everywhere at once.** A thread you star is in Starred straight away, and one you archive, move to Trash or Spam, or label is in that mailbox (and gone from the one it left) without waiting for the next check. Its star and read state follow it into the other mailboxes, and Sent is listed again right after a message goes.
- **Search by Cc and Bcc.** The search tips show `cc:` and `bcc:`, and IMAP accounts now understand them too, with `has:attachment` and `newer_than:` (or `older_than:`) days, weeks, months or years.
- **Pop-ups come and go smoothly.** The Undo and sending pill, notices and the update's card rise into place as they fade in, and sink back as they fade out; menus fade. They stay with Nimbra's window: they move with it, and go behind other apps' windows when Nimbra is not in front.
- **Check for Updates** answers at once: the update's card says "Checking for updates…" and fades, in place, into the download's progress or "Already up to date" with a green check.

### Fixed
- **Reply all keeps Cc and Bcc.** Who was on Cc goes on Cc again, and on a message you sent with Gmail, who was on Bcc goes on Bcc; they used to all go on To.
- **Long addresses in a message's details** end in "…" when there is no room for them, rather than running out of their chip.
- **Pop-ups on a second screen.** Menus, notices, address suggestions and tooltips open on the screen Nimbra's window is on, in the right place and at that screen's size, rather than on the main screen.

## [0.1.7] - 2026-11-27

### New
- **The whole conversation in its original formatting.** The original view showed only the latest email of a thread. It now shows the conversation as the reader does: earlier messages fold to a line and open in place, several at once, with a smooth animation that leaves the sender where it was. Each email shows in its own HTML at the pane's full width and as tall as it is, so the conversation scrolls as one, and a message with no HTML shows its text. Threads kept from before are downloaded again when opened, so their earlier emails have their HTML too.
- **Reply from another account.** A reply shows From like a new message, with your accounts to choose from. It goes from the conversation's account unless you change it; from another account it is still a reply for whoever gets it (it answers their message), and changing back puts it in the conversation again.

### Changed
- **Reply all in the toolbar.** Reply all sits beside Reply, as an icon with Forward after it, in the main window and in a message's own window; it is no longer in More actions. Both show their name when you point at them.
- **Message details.** The addresses and date in a message's details sit evenly spaced, and each shows its copy button only as you point at it, making room for it without moving to another line or past the card.
- **Opening a folded message.** Its header takes the place of its line, so the sender no longer shows twice; a click on the header folds it again. This is in the reader too.

### Fixed
- **Replying to your own message.** Reply on a message you sent goes to the people you sent it to (Reply all adds those on Cc), not back to you.
- **Restart from the update card.** The card that says an update is ready no longer flickers, and its Restart button works on the first click. It used to close and reopen whenever one of Nimbra's own windows took the keyboard, which could swallow the click.

## [0.1.6] - 2026-11-27

### New
- **Brand logos.** Mail from a company that publishes its logo (BIMI), such as PayPal, Apple or LinkedIn, shows that logo instead of initials, but only when the message passed the sender's email authentication (DMARC) and the company enforces it. The logo is looked up once per company and kept on your Mac.
- **Interface size.** Settings › Appearance › Interface size draws everything in Nimbra's windows at 90%, 100%, 110% or 125%: text, icons, rows and spacing. ⌘+ and ⌘- step through the sizes and ⌘0 goes back to 100%; they're in the View menu too.

### Changed
- **Sending, in one place.** The Sending pill shows a bar filling for as long as Undo can still stop the message, stays until it's sent, then says "Sent" and goes by itself, instead of a second notice.
- **Checking for mail.** The bar under the list's header runs from edge to edge.
- **Mail text size reaches all your mail.** Settings › Appearance › Mail text size now sizes the message list and folded messages too, and emails shown in their original formatting, not only the reader's text. There's a new Extra large step.
- **Settings at the bottom of the sidebar.** The whole row (your profile, its name and a gear) opens Settings. The light and dark switch that was there moved to Settings › Appearance, and ⌘⇧L still switches.

### Fixed
- **Long recipient lists.** In a message's header, a long "to" line now shortens to fit instead of running under the reply buttons.
- **Even spacing between folded messages.** In a thread, the last of the folded earlier messages had extra room under it; every one now sits evenly between its lines.
- **Make default after an update.** After Nimbra updated itself, Settings › General could not make it the default mail app, and macOS ran it from a hidden temporary copy. Updates now install as a normal app in Applications.

## [0.1.5] - 2026-11-27

### New
- **Every mailbox across your accounts.** Under All inboxes, Sent, Drafts, Trash, Starred and the rest of Mailbox show every account's mail together, newest first, and Labels lists every account's labels by name. All inboxes stays selected while you move between them; open an account to see its own, Split Inbox included.
- **Address suggestions from all your mail.** To, Cc and Bcc now suggest anyone you've written to or heard from, on every account, by name, address or domain, with the people you write to first. Nimbra learns them from the mail you read and send, and once from the headers of your newest sent and received mail, read slowly in the background. They stay encrypted on your Mac.
- **Check for mail every 10 seconds.** A new choice in Settings › General, for when you want Gmail mail sooner. Every 30 seconds is still the default.

### Changed
- **Sign out of an account.** Settings › Accounts has a sign-out button on each account where the trash can was. It does the same: Nimbra signs out and deletes that account's mail from this Mac.

### Fixed
- **Acting on another account's mail.** Deleting forever, opening a draft and Open in Gmail now use the account the email belongs to, and its rows no longer show the labels of the account you had open.
- **Buttons in dark emails.** A light button in an email that's already dark (like Vercel's) stays as the sender made it, instead of turning dark with unreadable text.
- **Emails built with modern colours.** Dark mode now reads the newer colour formats many emails use, so their text and boxes are darkened properly instead of showing as white bars.

## [0.1.4] - 2026-11-26

### New
- **Watch an update come in.** When a new version is found, a card at the bottom of the window shows it downloading with a progress bar, then while it's checked. Once it's ready, the same card says so, with a Restart button.
- **What's new, after each update.** The first time a new version opens, its release notes open in your browser. Only once, and never on a fresh install.

### Changed
- **Pick From with photos.** The composer's From shows the account's profile photo, and its menu lists each account with its photo and a check on the one you're sending from, like Settings › Composing.
- **A tidier composer header.** From has a line under it like the other fields, and the buttons beside it sit level with it and line up with Cc Bcc.

## [0.1.3] - 2026-11-26

### New
- **Finds more mail servers on its own.** When a domain publishes nothing, Nimbra now tries the usual names itself (mail., then imap. and smtp. of the domain), so most cPanel and shared hosting accounts need no typing. It only counts a server whose certificate is valid for that name, and sends no password while looking.
- **Clear a search in one click.** While a search is on, the sidebar's search box shows ✕ to end it, and the search panel has ✕ to empty what you typed.

### Fixed
- **The shortcuts table's corners.** Its header no longer shows past the table's rounded border.

## [0.1.2] - 2026-11-26

### New
- **Signatures for each account.** Make as many as you like in Settings › Composing, as formatted text or HTML with links and images, and pick one (or none) from the handle above it while you write. Images in a signature (a logo, say) show while you write and in the Preview: Nimbra downloads each one once, over https only, and keeps it on your Mac.
- **Check for Updates.** In the Nimbra menu, and in Settings › About with the update's status and a Restart button once one is ready.
- **A clearer reading toolbar.** Done, Snooze, Reply and Forward as words on the left; star, label, move, trash and more on the right. Reply all and Show original are in the more menu (and A and V). A message in its own window has the same look.
- **A new thought every day.** Inbox Zero has 365 lines now, one for each day of the year: some quiet, some silly, and some famous quotes, with their authors set apart below them.
- **A sound of its own.** New mail, snoozes coming back and reminders now play Nimbra's own chime instead of the system's (it is kept in your Sounds folder, where macOS looks for notification sounds).
- **Arrange the sidebar.** Drag accounts, Split Inbox, Mailbox and labels into the order you like, each within its own section; right-click a mailbox to hide it, or to reset its section. A "hidden" row shows them again.
- **A hello on the first launch.** The welcome screen says hello as it comes in, once, the very first time Nimbra opens.
- **Hear the notification sound.** A play button next to "Play a sound" in Settings › Notifications.

### Changed
- **A calmer list and toolbar.** Compose is a plain toolbar action, the list's top bar has a line under it, the rows line up with the bar above them, and a thread's two lines have a little more room. The view switch in the more menu reads "Switch to reader view" or "Switch to original", and an email's original view lines up with the toolbar.
- **The sample mail shows only what Nimbra really does.** Its made-up stats, meeting card and streak are gone.
- **Clearer sign-in errors.** When adding an account fails, the reason shows in a callout that opens smoothly instead of making the sheet jump.
- **Tidier email headers.** Long sender addresses end in "…" instead of being cut off, the reply icons sit closer together, labels line up with the sender's name, and the original view has the same room below the sender as beside it.
- **Theme previews fit any window.** Settings › Appearance shows System, Light and Dark as three equal previews that resize with the window.
- **About is simpler.** Check for updates and Visit website; the shortcuts are in Settings › Shortcuts and on ?.

## [0.1.1] - 2026-11-26

Still an alpha. Thanks for trying it.

### New
- **Automatic updates.** Nimbra checks for a new version every few hours, downloads it in the background, and offers a restart. Every update is checked first: its checksum, Nimbra's own Developer ID signature, and Apple's notarization. Turn it off in Settings › Privacy & Security. From this version on, you won't need to download Nimbra again.
- **A proper welcome.** The first screen, before any account is added, shows the Nimbra icon over a softly breathing glow and comes in part by part (still, if you've asked macOS to reduce motion).
- **Clearer accounts in Settings.** Each account shows where its mail comes from (Gmail, Microsoft or another server) as a badge on its photo, Default and Shown now as labels by the address, and quieter Switch to, Make default and Remove buttons.
- **Default mail app, at a glance.** Settings shows a green badge when Nimbra is the app that opens email links.

### Fixed
- **No unread count on an empty inbox.** The Dock badge and the sidebar now count what the inbox actually shows, so an inbox at zero no longer shows a number.
- **Honest sign-in text.** The Connect your inbox screen now says that deleting mail forever asks Google for permission first, instead of saying Nimbra can't delete anything permanently.

## [0.1.0] - 2026-11-26

The first release, as an alpha: things will change, and some will break. Please report what you find.

Google hasn't finished verifying Nimbra yet, so signing in with Google shows a "Google hasn't verified this app" screen first: choose **Advanced**, then **Go to Nimbra**. Until the verification is done, Google lets 100 people sign in.

### New
- **A native Mac email client, written in Rust and drawn on the GPU.** It opens straight into your mail from an encrypted store on your Mac and refreshes in the background.
- **Gmail, IMAP and Microsoft accounts,** several at once, with All inboxes merged newest first. Drag them into the order you like in Settings › Accounts, and remove any of them there.
- **One key for everything:** E done, H snooze, R reply, S star, / search, Z undo, and ? for every shortcut.
- **Split inbox:** Important, Team, Calendar, Newsletters and Other.
- **Snooze and reminders:** quick times or any day and time, and “Only if nobody replies” for reminders.
- **Block senders:** their mail goes straight to Blocked and never notifies, using the same label as Spark.
- **A formatted editor** with address suggestions that float under the field, attachments, drafts that save themselves, undo send and send later.
- **Works offline:** archive, star, read and send, and Nimbra catches up once it's back online.
- **Light and dark,** with emails darkened to match, and an app icon in every macOS appearance.
- **At home on the Mac.** Email links open a new message in Nimbra once it's the default mail app (Settings › General). Notifications can archive or mark as read without bringing Nimbra forward, the Dock menu opens a new message or a mailbox, and its badge counts unread mail. Mail is checked as soon as the Mac wakes or is back online, light and dark follow the Mac as it switches, and the window opens where you left it. The list, mailbox switches and saving run off the main thread, so Nimbra stays quick. Thanks, [slukedev](https://github.com/slukedev).
- **Private by default:** sign-ins in the Keychain, mail encrypted on disk, email shown with scripts off, and two anonymous usage counts you can turn off.
