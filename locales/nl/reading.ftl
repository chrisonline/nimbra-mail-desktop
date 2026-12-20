# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Klaar
reading-delete = Verwijder
reading-mark-done = Markeer als klaar
reading-snooze = Stel uit
reading-star = Markeer met ster
reading-remove-star = Verwijder ster
reading-add-label = Voeg een label toe
reading-move-to = Verplaats naar
reading-move-to-trash = Verplaats naar prullenmand
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Gooi concept weg
reading-more-actions = Meer acties
reading-back-to-list = Terug naar lijst
reading-toggle-list = Toon of verberg berichtenlijst
reading-edit-draft = Wijzig concept
reading-edit-draft-tip = Open dit concept in de editor
reading-previous-thread = Vorig gesprek
reading-next-thread = Volgend gesprek

## A message's header

reading-reply-to-message = Beantwoord dit bericht
reading-reply-all-to-message = Beantwoord dit bericht aan allen
reading-forward-message = Stuur dit bericht door
reading-text-size = Tekstgrootte
reading-message-actions = Meer acties voor dit bericht
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Tot { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = aan { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = aan { $first }, { $second } en nog { $n }
reading-to-you = aan jou
reading-to-undisclosed = aan verborgen ontvangers
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = mij
# The sender, when it is one of the user's own addresses without a name.
reading-me = Ik

## The details card under a message's header

reading-field-from = Van
reading-field-to = Aan
reading-field-cc = Cc
reading-field-reply-to = Antwoord aan
reading-field-date = Datum
# The header as text, copied by "Copy all": one line each.
reading-copied-from = Van: { $value }
reading-copied-to = Aan: { $value }
reading-copied-cc = Cc: { $value }
reading-copied-reply-to = Antwoord aan: { $value }
reading-copied-date = Datum: { $value }
# A pill beside the user's own address.
reading-you = Jij
reading-copied = Gekopieerd
reading-copy-all = Kopieer alles
reading-copy-address = Kopieer adres
reading-copy-date = Kopieer datum
reading-code = Verificatiecode
reading-copy-code = Kopieer code

## Attachments

reading-quick-look = Snel bekijken
reading-show-in-folder = Toon in map
reading-add-to-calendar = Aan agenda toevoegen
reading-event-all-day = Hele dag
reading-event-range = { $start } – { $end }
reading-event-cancelled = Geannuleerd
reading-event-join = Deelnemen
reading-event-copy-phone = Nummer kopiëren
reading-saved = Bewaard
reading-save-ask = Bewaar…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Bewaard in { $folder }
reading-save-to = Bewaar in { $folder }
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = BESTAND
reading-attachments-need-account = Bijlagen hebben een verbonden account nodig.
reading-preview-failed = Kan het bestand niet weergeven: { $error }
reading-save-failed = Kan de bijlage niet bewaren: { $error }
reading-ask-save-failed = Kan niet vragen waar het bewaard moet worden: { $error }
reading-download-failed = Kan de bijlage niet ophalen: { $error }
reading-open-not-what-it-says = Deze bijlage is niet wat de naam zegt, dus is ze niet geopend.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = { $folder } bestaat niet, dus het is bewaard in Downloads.

## The thread

reading-remove-label = Verwijder label
reading-in-trash-own-server = In de prullenmand. Je mailserver kan het na een tijd verwijderen.
reading-in-trash-gmail = In de prullenmand. Gmail verwijdert het na 30 dagen definitief.
reading-restore = Zet terug
reading-in-spam = Dit bericht staat in Spam. Wees voorzichtig met de links en bijlagen.
reading-not-spam = Geen spam
reading-unsubscribe = Meld af
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Opent { $host } in je browser om je af te melden
reading-unsubscribe-opens-page = Opent de pagina van de lijst in je browser om je af te melden
reading-unsubscribe-prepares = Maakt een afmeldbericht klaar dat je kunt versturen
reading-unsubscribe-invalid = Het afmeldadres van deze lijst is niet geldig.
reading-unsubscribe-busy = Maak af of sluit wat je schrijft, en klik dan opnieuw op Meld af.
reading-expand-all = Vouw alles uit
reading-collapse-all = Vouw alles in
# The button on a reply's quoted history.
reading-quoted-show = Toon ingekorte inhoud
reading-quoted-hide = Verberg uitgevouwen inhoud
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } bericht niet in de prullenmand
       *[other] { $n } berichten niet in de prullenmand
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } bericht niet in Spam
       *[other] { $n } berichten niet in Spam
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } verwijderd bericht
       *[other] { $n } verwijderde berichten
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } bericht in Spam
       *[other] { $n } berichten in Spam
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } bericht in prullenmand of Spam
       *[other] { $n } berichten in prullenmand of Spam
    }
reading-aside-show = Toon
reading-message-deleted = Verwijderd
reading-message-in-spam = In spam
reading-aside-hide = Verberg
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } verborgen bericht
       *[other] { $n } verborgen berichten
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = van { $names }
reading-senders-two = { $a } en { $b }
reading-senders-three = { $a }, { $b } en { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } en { $n } ander
       *[other] { $a }, { $b } en { $n } anderen
    }

## A message's body

reading-long-message = Dit bericht is lang, dus de rest wordt niet getoond.
reading-show-whole-message = Toon het hele bericht
reading-images-hidden = Externe afbeeldingen zijn verborgen om je privacy te beschermen.
reading-load-images = Laad afbeeldingen
reading-images-off = Afbeeldingen zijn verborgen in de lezerweergave.
reading-show-images = Toon afbeeldingen
reading-images-shown = Afbeeldingen worden getoond in de lezerweergave.
reading-hide-images = Verberg afbeeldingen
reading-images-always-from = Altijd van { $sender }
reading-images-unverified = Nimbra kon deze afzender niet verifiëren.
reading-images-failed = Deze e-mail is niet door de controle van de afzender gekomen, dus de afbeeldingen worden niet automatisch geladen.
# An image that is not shown, with its description.
reading-image-alt = Afbeelding: { $alt }
reading-no-content = Geen inhoud
reading-load-failed = Dit bericht kon niet worden geladen.
reading-show-failed = Dit bericht kon niet worden getoond.
reading-try-again = Probeer opnieuw
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Samenvatting
reading-brief-from =
    { $n ->
        [one] uit { $n } bericht
       *[other] uit { $n } berichten
    }

## Notices

reading-no-html = Dit bericht heeft geen HTML-versie om te tonen.
reading-original-unavailable = De originele weergave is niet beschikbaar op dit systeem.
reading-still-loading = Het bericht wordt nog geladen. Probeer het zo opnieuw.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Afgedrukt vanuit Nimbra op { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Gesprek · { $n } bericht
       *[other] Gesprek · { $n } berichten
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Bericht { $place } van { $n }
reading-print-message = Bericht
reading-print-no-subject = (geen onderwerp)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = aan { $names }
reading-print-cc = cc { $names }
reading-print-opened-pdf = Dit bureaublad heeft geen afdrukvenster, dus het is als pdf geopend. Druk het daar af.
reading-print-failed = De pagina’s konden niet klaargemaakt worden om af te drukken. Probeer het zo opnieuw.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Dit bericht is te groot om hier te tonen.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } kB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = Ondertekend
reading-smime-signed-encrypted = Ondertekend en versleuteld
reading-smime-unverified = Handtekening niet geverifieerd
reading-smime-mismatch = Ondertekenaar klopt niet
reading-smime-invalid = Handtekening ongeldig
reading-smime-encrypted = Versleuteld
reading-smime-locked = Kan niet ontsleutelen
reading-smime-trusted-detail = De handtekening is geldig en het certificaat wordt vertrouwd. Het bericht is niet veranderd sinds het is ondertekend.
reading-smime-unverified-detail = De handtekening is geldig, maar het certificaat komt van een instantie die deze { -device } niet vertrouwt.
reading-smime-mismatch-detail = De handtekening is geldig, maar het certificaat is voor een ander adres dan dat van de afzender.
reading-smime-invalid-detail = Het bericht is veranderd nadat het is ondertekend, of de handtekening is beschadigd.
reading-smime-encrypted-detail = Dit bericht is voor jou versleuteld en op deze { -device } ontsleuteld.
reading-smime-locked-detail = Dit bericht is versleuteld voor een certificaat dat niet op deze { -device } staat. Importeer het in Instellingen om het te lezen.

reading-view-eml = Bron weergeven
reading-source-title = Bron van bericht
reading-source-tab-full = Volledig bericht
reading-source-tab-headers = Kopregels
reading-source-copy-eml = Bron kopiëren
reading-source-copy-headers = Kopregels kopiëren
reading-source-save-eml = Bron opslaan
reading-source-loading = Bron laden…
reading-source-unavailable = De bron is niet beschikbaar voor dit bericht.
reading-source-failed = Kan bron niet laden: { $error }
reading-source-truncated = De eerste 256 KB worden getoond om de weergave soepel te houden. Gebruik Bron kopiëren of Bron opslaan voor het volledige bericht.
reading-source-too-large = Dit bericht is groter dan 10 MB en is daarom niet naar het klembord gekopieerd. Gebruik Bron opslaan.
reading-source-copied = Bron gekopieerd
reading-source-saved = { $name } opgeslagen
