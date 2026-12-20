# Reading an email: the conversation view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Done
reading-delete = Delete
reading-mark-done = Mark done
reading-snooze = Snooze
reading-star = Star
reading-remove-star = Remove star
reading-add-label = Add a label
reading-move-to = Move to
reading-move-to-trash = Move to trash
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Discard draft
reading-more-actions = More actions
reading-back-to-list = Back to list
reading-toggle-list = Show or hide message list
reading-edit-draft = Edit draft
reading-edit-draft-tip = Open this draft in the editor
reading-previous-thread = Previous conversation
reading-next-thread = Next conversation

## A message's header

reading-reply-to-message = Reply to this message
reading-reply-all-to-message = Reply all to this message
reading-forward-message = Forward this message
reading-text-size = Text size
reading-message-actions = More actions for this message
# A snoozed conversation's chip; { $when } is a date and time.
reading-snoozed-until = Until { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = to { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = to { $first }, { $second } and { $n } more
reading-to-you = to you
reading-to-undisclosed = to undisclosed recipients
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = me
# The sender, when it is one of the user's own addresses without a name.
reading-me = Me

## The details card under a message's header

reading-field-from = From
reading-field-to = To
reading-field-cc = Cc
reading-field-reply-to = Reply-To
reading-field-date = Date
# The header as text, copied by "Copy all": one line each.
reading-copied-from = From: { $value }
reading-copied-to = To: { $value }
reading-copied-cc = Cc: { $value }
reading-copied-reply-to = Reply-To: { $value }
reading-copied-date = Date: { $value }
# A pill beside the user's own address.
reading-you = You
reading-copied = Copied
reading-copy-all = Copy all
reading-copy-address = Copy address
reading-copy-date = Copy date
# The card under the subject of a message that gives a sign-in or verification code.
reading-code = Verification code
reading-copy-code = Copy code

## Attachments

reading-quick-look = Quick Look
reading-show-in-folder = Show in Folder
# The button on a calendar invitation (.ics): opens it in the system's calendar app, which offers to add it.
reading-add-to-calendar = Add to Calendar
# The card over a conversation with a calendar invitation: an all-day event, a time span
# ("2:00 PM – 3:00 PM"), the mark on one called off, the button to join it online (a video
# call), and the phone number's tooltip (a click copies it).
reading-event-all-day = All day
reading-event-range = { $start } – { $end }
reading-event-cancelled = Cancelled
reading-event-join = Join
reading-event-copy-phone = Copy number
reading-saved = Saved
reading-save-ask = Save…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Saved to { $folder }
reading-save-to = Save to { $folder }
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = FILE
reading-attachments-need-account = Attachments need a connected account.
reading-preview-failed = Could not preview the file: { $error }
reading-save-failed = Could not save the attachment: { $error }
reading-ask-save-failed = Could not ask where to save: { $error }
reading-download-failed = Could not get the attachment: { $error }
reading-open-not-what-it-says = This attachment isn't what its name says it is, so it wasn't opened.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = { $folder } isn't there, so it was saved to Downloads.

## The conversation

reading-remove-label = Remove label
reading-in-trash-own-server = In Trash. Your mail server may delete it after a while.
reading-in-trash-gmail = In Trash. Gmail deletes it for good after 30 days.
reading-restore = Restore
reading-in-spam = This message is in Spam. Be careful with its links and attachments.
reading-not-spam = Not spam
reading-unsubscribe = Unsubscribe
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Opens { $host } in your browser to unsubscribe
reading-unsubscribe-opens-page = Opens the list’s page in your browser to unsubscribe
reading-unsubscribe-prepares = Prepares an unsubscribe email for you to send
reading-unsubscribe-invalid = This list’s unsubscribe address is not valid.
reading-unsubscribe-busy = Finish or close what you are writing, then click Unsubscribe again.
reading-expand-all = Expand all
reading-collapse-all = Collapse all
# The button on a reply's quoted history.
reading-quoted-show = Show trimmed content
reading-quoted-hide = Hide expanded content
# Messages of a conversation set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } message not in Trash
       *[other] { $n } messages not in Trash
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } message not in Spam
       *[other] { $n } messages not in Spam
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } deleted message
       *[other] { $n } deleted messages
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } message in Spam
       *[other] { $n } messages in Spam
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } message in Trash or Spam
       *[other] { $n } messages in Trash or Spam
    }
reading-aside-show = Show
# On a message shown among the others although it is in Trash or Spam.
reading-message-deleted = Deleted
reading-message-in-spam = In Spam
reading-aside-hide = Hide
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } hidden message
       *[other] { $n } hidden messages
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = from { $names }
reading-senders-two = { $a } and { $b }
reading-senders-three = { $a }, { $b } and { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } and { $n } other
       *[other] { $a }, { $b } and { $n } others
    }

## A message's body

reading-long-message = This message is long, so the rest of it isn't shown.
reading-show-whole-message = Show the whole message
reading-images-hidden = Remote images are hidden to protect your privacy.
reading-load-images = Load images
# The strip over an email's images when Settings leaves them out of reader mode (for plain reading, not privacy).
reading-images-off = Images are hidden in reader mode.
# The strip's button: shows this conversation's images in reader mode.
reading-show-images = Show images
# The strip over an email's images in reader mode while they are shown; its button hides them (for readability, not privacy).
reading-images-shown = Images are shown in reader mode.
# The strip's button: hides this conversation's images in reader mode.
reading-hide-images = Hide images
# A button by remote images held back: they load for every email from this sender from now on. $sender is an email address or a domain, such as news@example.com or example.com.
reading-images-always-from = Always from { $sender }
# Under the Always from buttons, for an email whose sender couldn't be checked: its sender is trusted by address all the same.
reading-images-unverified = Nimbra couldn't verify this sender.
# Over held images of an email that failed its sender's check (DMARC): why there are no Always from buttons.
reading-images-failed = This email didn't pass its sender's check, so its images won't load automatically.
# An image that is not shown, with its description.
reading-image-alt = Image: { $alt }
reading-no-content = No content
reading-load-failed = This message could not be loaded.
reading-show-failed = This message could not be shown.
reading-try-again = Try again
# The AI summary over a conversation, and how many messages it sums up.
reading-brief = Brief
reading-brief-from =
    { $n ->
        [one] from { $n } message
       *[other] from { $n } messages
    }

## Notices

reading-no-html = This message has no HTML version to show.
reading-original-unavailable = The original view is not available on this system.
reading-still-loading = The message is still loading. Try again in a moment.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Printed from Nimbra on { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Conversation · { $n } message
       *[other] Conversation · { $n } messages
    }
# One message of a conversation: its place, oldest first, of how many.
reading-print-message-of = Message { $place } of { $n }
reading-print-message = Message
reading-print-no-subject = (no subject)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = to { $names }
reading-print-cc = cc { $names }
# Linux, where the desktop has no print dialog for apps: the pages opened in the
# PDF viewer instead.
reading-print-opened-pdf = No print dialog on this desktop, so it opened as a PDF. Print it from there.
# Linux: the pages could not be made into a PDF to print.
reading-print-failed = Couldn't get the pages ready to print. Try again in a moment.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = This message is too large to show here.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = Signed
reading-smime-signed-encrypted = Signed and encrypted
reading-smime-unverified = Signature not verified
reading-smime-mismatch = Signer doesn’t match
reading-smime-invalid = Signature invalid
reading-smime-encrypted = Encrypted
reading-smime-locked = Can’t decrypt
reading-smime-trusted-detail = The signature is valid and its certificate is trusted. The message hasn’t changed since it was signed.
reading-smime-unverified-detail = The signature is valid, but its certificate comes from an authority this { -device } doesn’t trust.
reading-smime-mismatch-detail = The signature is valid, but its certificate is for another address than the sender’s.
reading-smime-invalid-detail = The message changed after it was signed, or the signature is damaged.
reading-smime-encrypted-detail = This message was encrypted for you, and decrypted on this { -device }.
reading-smime-locked-detail = This message is encrypted for a certificate that isn’t on this { -device }. Import it in Settings to read it.

reading-view-eml = View source
reading-source-title = Message source
reading-source-tab-full = Whole message
reading-source-tab-headers = Headers
reading-source-copy-eml = Copy source
reading-source-copy-headers = Copy headers
reading-source-save-eml = Save source
reading-source-loading = Loading the source…
reading-source-unavailable = The source isn’t available for this message.
reading-source-failed = Couldn’t load the source: { $error }
reading-source-truncated = Showing the first 256 KB to keep the viewer responsive. Use Copy source or Save source for the whole message.
reading-source-too-large = This message is larger than 10 MB, so it wasn’t copied to the clipboard. Use Save source instead.
reading-source-copied = Source copied
reading-source-saved = Saved { $name }
