# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Erledigt
reading-delete = Löschen
reading-mark-done = Als erledigt markieren
reading-snooze = Zurückstellen
reading-star = Mit Stern markieren
reading-remove-star = Stern entfernen
reading-add-label = Label hinzufügen
reading-move-to = Verschieben nach
reading-move-to-trash = In den Papierkorb
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Entwurf verwerfen
reading-more-actions = Weitere Aktionen
reading-back-to-list = Zurück zur Liste
reading-toggle-list = Nachrichtenliste ein- oder ausblenden
reading-edit-draft = Entwurf bearbeiten
reading-edit-draft-tip = Diesen Entwurf im Editor öffnen
reading-previous-thread = Vorherige Konversation
reading-next-thread = Nächste Konversation

## A message's header

reading-reply-to-message = Auf diese Nachricht antworten
reading-reply-all-to-message = Allen auf diese Nachricht antworten
reading-forward-message = Diese Nachricht weiterleiten
reading-text-size = Textgröße
reading-message-actions = Weitere Aktionen für diese Nachricht
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Bis { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = an { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = an { $first }, { $second } und { $n } weitere
reading-to-you = an dich
reading-to-undisclosed = an nicht genannte Empfänger
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = mich
# The sender, when it is one of the user's own addresses without a name.
reading-me = Ich

## The details card under a message's header

reading-field-from = Von
reading-field-to = An
reading-field-cc = Kopie
reading-field-reply-to = Antwort an
reading-field-date = Datum
# The header as text, copied by "Copy all": one line each.
reading-copied-from = Von: { $value }
reading-copied-to = An: { $value }
reading-copied-cc = Kopie: { $value }
reading-copied-reply-to = Antwort an: { $value }
reading-copied-date = Datum: { $value }
# A pill beside the user's own address.
reading-you = Du
reading-copied = Kopiert
reading-copy-all = Alles kopieren
reading-copy-address = Adresse kopieren
reading-copy-date = Datum kopieren
reading-code = Bestätigungscode
reading-copy-code = Code kopieren

## Attachments

reading-quick-look = Übersicht
reading-show-in-folder = Im Ordner zeigen
reading-add-to-calendar = Zum Kalender hinzufügen
reading-event-all-day = Ganztägig
reading-event-range = { $start } – { $end }
reading-event-cancelled = Abgesagt
reading-event-join = Beitreten
reading-event-copy-phone = Nummer kopieren
reading-saved = Gespeichert
reading-save-ask = Speichern …
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = In „{ $folder }“ gespeichert
reading-save-to = In „{ $folder }“ speichern
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = DATEI
reading-attachments-need-account = Anhänge brauchen ein verbundenes Konto.
reading-preview-failed = Vorschau der Datei nicht möglich: { $error }
reading-save-failed = Anhang konnte nicht gespeichert werden: { $error }
reading-ask-save-failed = Speicherort konnte nicht abgefragt werden: { $error }
reading-download-failed = Anhang konnte nicht geladen werden: { $error }
reading-open-not-what-it-says = Dieser Anhang ist nicht das, was sein Name sagt, und wurde deshalb nicht geöffnet.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = „{ $folder }“ gibt es nicht, daher wurde er in „Downloads“ gespeichert.

## The thread

reading-remove-label = Label entfernen
reading-in-trash-own-server = Im Papierkorb. Dein Mailserver löscht es eventuell nach einiger Zeit.
reading-in-trash-gmail = Im Papierkorb. Gmail löscht es nach 30 Tagen endgültig.
reading-restore = Wiederherstellen
reading-in-spam = Diese Nachricht ist in Spam. Sei vorsichtig mit ihren Links und Anhängen.
reading-not-spam = Kein Spam
reading-unsubscribe = Abbestellen
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Öffnet { $host } in deinem Browser zum Abbestellen
reading-unsubscribe-opens-page = Öffnet die Seite der Liste in deinem Browser zum Abbestellen
reading-unsubscribe-prepares = Bereitet eine Abmelde-E-Mail vor, die du senden kannst
reading-unsubscribe-invalid = Die Abmeldeadresse dieser Liste ist ungültig.
reading-unsubscribe-busy = Beende oder schließe, was du gerade schreibst, und klicke dann erneut auf „Abbestellen“.
reading-expand-all = Alle aufklappen
reading-collapse-all = Alle zuklappen
# The button on a reply's quoted history.
reading-quoted-show = Gekürzten Inhalt zeigen
reading-quoted-hide = Erweiterten Inhalt ausblenden
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } Nachricht nicht im Papierkorb
       *[other] { $n } Nachrichten nicht im Papierkorb
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } Nachricht nicht in Spam
       *[other] { $n } Nachrichten nicht in Spam
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } gelöschte Nachricht
       *[other] { $n } gelöschte Nachrichten
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } Nachricht in Spam
       *[other] { $n } Nachrichten in Spam
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } Nachricht im Papierkorb oder in Spam
       *[other] { $n } Nachrichten im Papierkorb oder in Spam
    }
reading-aside-show = Zeigen
reading-message-deleted = Gelöscht
reading-message-in-spam = Im Spam
reading-aside-hide = Ausblenden
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } ausgeblendete Nachricht
       *[other] { $n } ausgeblendete Nachrichten
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = von { $names }
reading-senders-two = { $a } und { $b }
reading-senders-three = { $a }, { $b } und { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } und { $n } weitere Person
       *[other] { $a }, { $b } und { $n } weitere
    }

## A message's body

reading-long-message = Diese Nachricht ist lang, daher wird der Rest nicht angezeigt.
reading-show-whole-message = Ganze Nachricht zeigen
reading-images-hidden = Externe Bilder sind ausgeblendet, um deine Privatsphäre zu schützen.
reading-load-images = Bilder laden
reading-images-off = Bilder sind in der Leseansicht ausgeblendet.
reading-show-images = Bilder zeigen
reading-images-shown = Bilder sind in der Leseansicht eingeblendet.
reading-hide-images = Bilder ausblenden
reading-images-always-from = Immer von { $sender }
reading-images-unverified = Nimbra konnte diesen Absender nicht bestätigen.
reading-images-failed = Diese E-Mail hat die Prüfung ihres Absenders nicht bestanden, daher werden ihre Bilder nicht automatisch geladen.
# An image that is not shown, with its description.
reading-image-alt = Bild: { $alt }
reading-no-content = Kein Inhalt
reading-load-failed = Diese Nachricht konnte nicht geladen werden.
reading-show-failed = Diese Nachricht konnte nicht angezeigt werden.
reading-try-again = Erneut versuchen
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Kurzfassung
reading-brief-from =
    { $n ->
        [one] aus { $n } Nachricht
       *[other] aus { $n } Nachrichten
    }

## Notices

reading-no-html = Diese Nachricht hat keine HTML-Version zum Anzeigen.
reading-original-unavailable = Die Originalansicht ist auf diesem System nicht verfügbar.
reading-still-loading = Die Nachricht wird noch geladen. Versuche es gleich noch einmal.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Aus Nimbra gedruckt am { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Konversation · { $n } Nachricht
       *[other] Konversation · { $n } Nachrichten
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Nachricht { $place } von { $n }
reading-print-message = Nachricht
reading-print-no-subject = (kein Betreff)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = an { $names }
reading-print-cc = Kopie an { $names }
reading-print-opened-pdf = Dieser Desktop hat keinen Druckdialog, darum wurde ein PDF geöffnet. Drucke es von dort.
reading-print-failed = Die Seiten konnten nicht zum Drucken vorbereitet werden. Versuche es gleich noch einmal.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Diese Nachricht ist zu groß, um sie hier anzuzeigen.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = Signiert
reading-smime-signed-encrypted = Signiert und verschlüsselt
reading-smime-unverified = Signatur nicht verifiziert
reading-smime-mismatch = Unterzeichner passt nicht
reading-smime-invalid = Signatur ungültig
reading-smime-encrypted = Verschlüsselt
reading-smime-locked = Nicht entschlüsselbar
reading-smime-trusted-detail = Die Signatur ist gültig und ihr Zertifikat vertrauenswürdig. Die Nachricht wurde seit dem Signieren nicht verändert.
reading-smime-unverified-detail = Die Signatur ist gültig, aber ihr Zertifikat stammt von einer Stelle, der dieser { -device } nicht vertraut.
reading-smime-mismatch-detail = Die Signatur ist gültig, aber ihr Zertifikat gilt für eine andere Adresse als die des Absenders.
reading-smime-invalid-detail = Die Nachricht wurde nach dem Signieren verändert, oder die Signatur ist beschädigt.
reading-smime-encrypted-detail = Diese Nachricht wurde für dich verschlüsselt und auf diesem { -device } entschlüsselt.
reading-smime-locked-detail = Diese Nachricht ist für ein Zertifikat verschlüsselt, das nicht auf diesem { -device } ist. Importiere es in den Einstellungen, um sie zu lesen.

reading-view-eml = Quelltext anzeigen
reading-source-title = Quelltext der Nachricht
reading-source-tab-full = Ganze Nachricht
reading-source-tab-headers = Header
reading-source-copy-eml = Quelltext kopieren
reading-source-copy-headers = Header kopieren
reading-source-save-eml = Quelltext speichern
reading-source-loading = Quelltext wird geladen…
reading-source-unavailable = Der Quelltext ist für diese Nachricht nicht verfügbar.
reading-source-failed = Quelltext konnte nicht geladen werden: { $error }
reading-source-truncated = Es werden die ersten 256 KB angezeigt, damit die Ansicht flüssig bleibt. Nutze Quelltext kopieren oder Quelltext speichern für die ganze Nachricht.
reading-source-too-large = Diese Nachricht ist größer als 10 MB und wurde nicht in die Zwischenablage kopiert. Nutze stattdessen Quelltext speichern.
reading-source-copied = Quelltext kopiert
reading-source-saved = { $name } gespeichert
