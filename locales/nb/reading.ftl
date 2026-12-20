# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Ferdig
reading-delete = Slett
reading-mark-done = Marker som ferdig
reading-snooze = Slumre
reading-star = Stjernemerk
reading-remove-star = Fjern stjerne
reading-add-label = Legg til en etikett
reading-move-to = Flytt til
reading-move-to-trash = Flytt til papirkurven
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Forkast utkast
reading-more-actions = Flere handlinger
reading-back-to-list = Tilbake til listen
reading-toggle-list = Vis eller skjul meldingslisten
reading-edit-draft = Rediger utkast
reading-edit-draft-tip = Åpne dette utkastet i redigeringsprogrammet
reading-previous-thread = Forrige samtale
reading-next-thread = Neste samtale

## A message's header

reading-reply-to-message = Svar på denne meldingen
reading-reply-all-to-message = Svar alle på denne meldingen
reading-forward-message = Videresend denne meldingen
reading-text-size = Tekststørrelse
reading-message-actions = Flere handlinger for denne meldingen
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Til { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = til { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = til { $first }, { $second } og { $n } til
reading-to-you = til deg
reading-to-undisclosed = til skjulte mottakere
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = meg
# The sender, when it is one of the user's own addresses without a name.
reading-me = Meg

## The details card under a message's header

reading-field-from = Fra
reading-field-to = Til
reading-field-cc = Kopi
reading-field-reply-to = Svar til
reading-field-date = Dato
# The header as text, copied by "Copy all": one line each.
reading-copied-from = Fra: { $value }
reading-copied-to = Til: { $value }
reading-copied-cc = Kopi: { $value }
reading-copied-reply-to = Svar til: { $value }
reading-copied-date = Dato: { $value }
# A pill beside the user's own address.
reading-you = Deg
reading-copied = Kopiert
reading-copy-all = Kopier alt
reading-copy-address = Kopier adresse
reading-copy-date = Kopier dato
reading-code = Bekreftelseskode
reading-copy-code = Kopier kode

## Attachments

reading-quick-look = Hurtigvisning
reading-show-in-folder = Vis i mappe
reading-add-to-calendar = Legg til i kalender
reading-event-all-day = Hele dagen
reading-event-range = { $start } – { $end }
reading-event-cancelled = Avlyst
reading-event-join = Bli med
reading-event-copy-phone = Kopier nummer
reading-saved = Lagret
reading-save-ask = Lagre…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Lagret i { $folder }
reading-save-to = Lagre i { $folder }
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = FIL
reading-attachments-need-account = Vedlegg krever en tilkoblet konto.
reading-preview-failed = Kunne ikke forhåndsvise filen: { $error }
reading-save-failed = Kunne ikke lagre vedlegget: { $error }
reading-ask-save-failed = Kunne ikke spørre hvor det skal lagres: { $error }
reading-download-failed = Kunne ikke hente vedlegget: { $error }
reading-open-not-what-it-says = Dette vedlegget er ikke det navnet sier, så det ble ikke åpnet.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = { $folder } finnes ikke, så det ble lagret i Nedlastinger.

## The thread

reading-remove-label = Fjern etikett
reading-in-trash-own-server = I papirkurven. E-posttjeneren din kan slette den etter en stund.
reading-in-trash-gmail = I papirkurven. Gmail sletter den for godt etter 30 dager.
reading-restore = Gjenopprett
reading-in-spam = Denne meldingen er i Søppelpost. Vær forsiktig med lenkene og vedleggene.
reading-not-spam = Ikke søppelpost
reading-unsubscribe = Avslutt abonnement
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Åpner { $host } i nettleseren for å avslutte abonnementet
reading-unsubscribe-opens-page = Åpner listens side i nettleseren for å avslutte abonnementet
reading-unsubscribe-prepares = Klargjør en avmeldings-e-post som du kan sende
reading-unsubscribe-invalid = Avmeldingsadressen til denne listen er ikke gyldig.
reading-unsubscribe-busy = Fullfør eller lukk det du skriver, og klikk så på Avslutt abonnement igjen.
reading-expand-all = Utvid alle
reading-collapse-all = Skjul alle
# The button on a reply's quoted history.
reading-quoted-show = Vis forkortet innhold
reading-quoted-hide = Skjul utvidet innhold
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } melding som ikke er i Papirkurv
       *[other] { $n } meldinger som ikke er i Papirkurv
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } melding som ikke er i Søppelpost
       *[other] { $n } meldinger som ikke er i Søppelpost
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } slettet melding
       *[other] { $n } slettede meldinger
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } melding i Søppelpost
       *[other] { $n } meldinger i Søppelpost
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } melding i Papirkurv eller Søppelpost
       *[other] { $n } meldinger i Papirkurv eller Søppelpost
    }
reading-aside-show = Vis
reading-message-deleted = Slettet
reading-message-in-spam = I søppelpost
reading-aside-hide = Skjul
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } skjult melding
       *[other] { $n } skjulte meldinger
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = fra { $names }
reading-senders-two = { $a } og { $b }
reading-senders-three = { $a }, { $b } og { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } og { $n } annen
       *[other] { $a }, { $b } og { $n } andre
    }

## A message's body

reading-long-message = Denne meldingen er lang, så resten av den vises ikke.
reading-show-whole-message = Vis hele meldingen
reading-images-hidden = Eksterne bilder er skjult for å beskytte personvernet ditt.
reading-load-images = Last inn bilder
reading-images-off = Bilder er skjult i lesevisning.
reading-show-images = Vis bilder
reading-images-shown = Bilder vises i lesevisning.
reading-hide-images = Skjul bilder
reading-images-always-from = Alltid fra { $sender }
reading-images-unverified = Nimbra kunne ikke bekrefte denne avsenderen.
reading-images-failed = Denne e-posten besto ikke avsenderens kontroll, så bildene lastes ikke inn automatisk.
# An image that is not shown, with its description.
reading-image-alt = Bilde: { $alt }
reading-no-content = Uten innhold
reading-load-failed = Denne meldingen kunne ikke lastes inn.
reading-show-failed = Denne meldingen kunne ikke vises.
reading-try-again = Prøv igjen
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Sammendrag
reading-brief-from =
    { $n ->
        [one] fra { $n } melding
       *[other] fra { $n } meldinger
    }

## Notices

reading-no-html = Denne meldingen har ingen HTML-versjon å vise.
reading-original-unavailable = Originalvisningen er ikke tilgjengelig på dette systemet.
reading-still-loading = Meldingen lastes fortsatt inn. Prøv igjen om et øyeblikk.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Skrevet ut fra Nimbra { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Samtale · { $n } melding
       *[other] Samtale · { $n } meldinger
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Melding { $place } av { $n }
reading-print-message = Melding
reading-print-no-subject = (uten emne)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = til { $names }
reading-print-cc = kopi { $names }
reading-print-opened-pdf = Skrivebordet har ingen utskriftsdialog, så det ble åpnet som PDF. Skriv det ut derfra.
reading-print-failed = Sidene kunne ikke gjøres klare for utskrift. Prøv igjen om et øyeblikk.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Denne meldingen er for stor til å vises her.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } kB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = Signert
reading-smime-signed-encrypted = Signert og kryptert
reading-smime-unverified = Signaturen er ikke bekreftet
reading-smime-mismatch = Underskriver stemmer ikke
reading-smime-invalid = Ugyldig signatur
reading-smime-encrypted = Kryptert
reading-smime-locked = Kan ikke dekrypteres
reading-smime-trusted-detail = Signaturen er gyldig, og sertifikatet er klarert. Meldingen er ikke endret siden den ble signert.
reading-smime-unverified-detail = Signaturen er gyldig, men sertifikatet kommer fra en utsteder som ikke er klarert på denne { -device }.
reading-smime-mismatch-detail = Signaturen er gyldig, men sertifikatet gjelder en annen adresse enn avsenderens.
reading-smime-invalid-detail = Meldingen er endret etter at den ble signert, eller signaturen er skadet.
reading-smime-encrypted-detail = Denne meldingen ble kryptert for deg og dekryptert på denne { -device }.
reading-smime-locked-detail = Denne meldingen er kryptert for et sertifikat som ikke finnes på denne { -device }. Importer det i Innstillinger for å lese den.

reading-view-eml = Vis kildekode
reading-source-title = Meldingens kildekode
reading-source-tab-full = Hele meldingen
reading-source-tab-headers = Hoder
reading-source-copy-eml = Kopier kildekode
reading-source-copy-headers = Kopier hoder
reading-source-save-eml = Lagre kildekode
reading-source-loading = Laster kildekode…
reading-source-unavailable = Kildekoden er ikke tilgjengelig for denne meldingen.
reading-source-failed = Kunne ikke laste kildekoden: { $error }
reading-source-truncated = Viser de første 256 KB for å holde visningen rask. Bruk Kopier kildekode eller Lagre kildekode for hele meldingen.
reading-source-too-large = Denne meldingen er større enn 10 MB, så den ble ikke kopiert til utklippstavlen. Bruk Lagre kildekode i stedet.
reading-source-copied = Kildekode kopiert
reading-source-saved = Lagret { $name }
