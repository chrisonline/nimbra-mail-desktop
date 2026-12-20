# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Færdig
reading-delete = Slet
reading-mark-done = Marker som færdig
reading-snooze = Udsæt
reading-star = Stjernemarker
reading-remove-star = Fjern stjerne
reading-add-label = Tilføj en etiket
reading-move-to = Flyt til
reading-move-to-trash = Flyt til papirkurv
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Kassér kladde
reading-more-actions = Flere handlinger
reading-back-to-list = Tilbage til listen
reading-toggle-list = Vis eller skjul beskedlisten
reading-edit-draft = Rediger kladde
reading-edit-draft-tip = Åbn denne kladde i editoren
reading-previous-thread = Forrige samtale
reading-next-thread = Næste samtale

## A message's header

reading-reply-to-message = Svar på denne besked
reading-reply-all-to-message = Svar alle på denne besked
reading-forward-message = Videresend denne besked
reading-text-size = Tekststørrelse
reading-message-actions = Flere handlinger for denne besked
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Til { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = til { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = til { $first }, { $second } og { $n } mere
reading-to-you = til dig
reading-to-undisclosed = til ikke-oplyste modtagere
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = mig
# The sender, when it is one of the user's own addresses without a name.
reading-me = Mig

## The details card under a message's header

reading-field-from = Fra
reading-field-to = Til
reading-field-cc = Cc
reading-field-reply-to = Svar til
reading-field-date = Dato
# The header as text, copied by "Copy all": one line each.
reading-copied-from = Fra: { $value }
reading-copied-to = Til: { $value }
reading-copied-cc = Cc: { $value }
reading-copied-reply-to = Svar til: { $value }
reading-copied-date = Dato: { $value }
# A pill beside the user's own address.
reading-you = Dig
reading-copied = Kopieret
reading-copy-all = Kopiér alt
reading-copy-address = Kopiér adresse
reading-copy-date = Kopiér dato
reading-code = Bekræftelseskode
reading-copy-code = Kopiér kode

## Attachments

reading-quick-look = Eksempelvisning
reading-show-in-folder = Vis i mappe
reading-add-to-calendar = Føj til kalender
reading-event-all-day = Hele dagen
reading-event-range = { $start } – { $end }
reading-event-cancelled = Aflyst
reading-event-join = Deltag
reading-event-copy-phone = Kopiér nummer
reading-saved = Gemt
reading-save-ask = Gem…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Gemt i { $folder }
reading-save-to = Gem i { $folder }
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = FIL
reading-attachments-need-account = Bilag kræver en forbundet konto.
reading-preview-failed = Kunne ikke vise et eksempel på filen: { $error }
reading-save-failed = Kunne ikke gemme bilaget: { $error }
reading-ask-save-failed = Kunne ikke spørge, hvor der skal gemmes: { $error }
reading-download-failed = Kunne ikke hente bilaget: { $error }
reading-open-not-what-it-says = Dette bilag er ikke det, navnet siger, så det blev ikke åbnet.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = { $folder } findes ikke, så det blev gemt i Overførsler.

## The thread

reading-remove-label = Fjern etiket
reading-in-trash-own-server = I papirkurven. Din mailserver sletter den måske efter et stykke tid.
reading-in-trash-gmail = I papirkurven. Gmail sletter den permanent efter 30 dage.
reading-restore = Gendan
reading-in-spam = Denne besked er i Spam. Vær forsigtig med dens links og bilag.
reading-not-spam = Ikke spam
reading-unsubscribe = Afmeld
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Åbner { $host } i din browser, så du kan afmelde dig
reading-unsubscribe-opens-page = Åbner listens side i din browser, så du kan afmelde dig
reading-unsubscribe-prepares = Gør en afmeldingsmail klar, som du kan sende
reading-unsubscribe-invalid = Denne listes afmeldingsadresse er ikke gyldig.
reading-unsubscribe-busy = Gør det, du skriver, færdigt, eller luk det, og klik så på Afmeld igen.
reading-expand-all = Udvid alle
reading-collapse-all = Skjul alle
# The button on a reply's quoted history.
reading-quoted-show = Vis forkortet indhold
reading-quoted-hide = Skjul udvidet indhold
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } besked ikke i papirkurven
       *[other] { $n } beskeder ikke i papirkurven
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } besked ikke i Spam
       *[other] { $n } beskeder ikke i Spam
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } slettet besked
       *[other] { $n } slettede beskeder
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } besked i Spam
       *[other] { $n } beskeder i Spam
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } besked i papirkurven eller Spam
       *[other] { $n } beskeder i papirkurven eller Spam
    }
reading-aside-show = Vis
reading-message-deleted = Slettet
reading-message-in-spam = I spam
reading-aside-hide = Skjul
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } skjult besked
       *[other] { $n } skjulte beskeder
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = fra { $names }
reading-senders-two = { $a } og { $b }
reading-senders-three = { $a }, { $b } og { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } og { $n } anden
       *[other] { $a }, { $b } og { $n } andre
    }

## A message's body

reading-long-message = Denne besked er lang, så resten af den vises ikke.
reading-show-whole-message = Vis hele beskeden
reading-images-hidden = Eksterne billeder er skjult for at beskytte dit privatliv.
reading-load-images = Indlæs billeder
reading-images-off = Billeder er skjult i læsevisning.
reading-show-images = Vis billeder
reading-images-shown = Billeder vises i læsevisning.
reading-hide-images = Skjul billeder
reading-images-always-from = Altid fra { $sender }
reading-images-unverified = Nimbra kunne ikke bekræfte denne afsender.
reading-images-failed = Denne e-mail bestod ikke afsenderens kontrol, så dens billeder indlæses ikke automatisk.
# An image that is not shown, with its description.
reading-image-alt = Billede: { $alt }
reading-no-content = Intet indhold
reading-load-failed = Denne besked kunne ikke indlæses.
reading-show-failed = Denne besked kunne ikke vises.
reading-try-again = Prøv igen
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Kort fortalt
reading-brief-from =
    { $n ->
        [one] fra { $n } besked
       *[other] fra { $n } beskeder
    }

## Notices

reading-no-html = Denne besked har ingen HTML-version at vise.
reading-original-unavailable = Den originale visning er ikke tilgængelig på dette system.
reading-still-loading = Beskeden indlæses stadig. Prøv igen om et øjeblik.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Udskrevet fra Nimbra { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Samtale · { $n } besked
       *[other] Samtale · { $n } beskeder
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Besked { $place } af { $n }
reading-print-message = Besked
reading-print-no-subject = (intet emne)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = til { $names }
reading-print-cc = cc { $names }
reading-print-opened-pdf = Skrivebordet har ingen udskriftsdialog, så det åbnede som PDF. Udskriv det derfra.
reading-print-failed = Siderne kunne ikke gøres klar til udskrift. Prøv igen om et øjeblik.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Denne besked er for stor til at blive vist her.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = Signeret
reading-smime-signed-encrypted = Signeret og krypteret
reading-smime-unverified = Signatur ikke bekræftet
reading-smime-mismatch = Underskriver passer ikke
reading-smime-invalid = Ugyldig signatur
reading-smime-encrypted = Krypteret
reading-smime-locked = Kan ikke dekrypteres
reading-smime-trusted-detail = Signaturen er gyldig, og dens certifikat er betroet. Beskeden er ikke ændret, siden den blev signeret.
reading-smime-unverified-detail = Signaturen er gyldig, men dens certifikat kommer fra en udsteder, som denne { -device } ikke har tillid til.
reading-smime-mismatch-detail = Signaturen er gyldig, men dens certifikat gælder en anden adresse end afsenderens.
reading-smime-invalid-detail = Beskeden er ændret, efter den blev signeret, eller signaturen er beskadiget.
reading-smime-encrypted-detail = Beskeden blev krypteret til dig og dekrypteret på denne { -device }.
reading-smime-locked-detail = Beskeden er krypteret til et certifikat, der ikke er på denne { -device }. Importér det i Indstillinger for at læse den.

reading-view-eml = Vis kildekode
reading-source-title = Beskedens kildekode
reading-source-tab-full = Hele beskeden
reading-source-tab-headers = Headere
reading-source-copy-eml = Kopiér kildekode
reading-source-copy-headers = Kopiér headere
reading-source-save-eml = Gem kildekode
reading-source-loading = Indlæser kildekode…
reading-source-unavailable = Kildekoden er ikke tilgængelig for denne besked.
reading-source-failed = Kunne ikke indlæse kildekoden: { $error }
reading-source-truncated = Viser de første 256 KB for at holde visningen hurtig. Brug Kopiér kildekode eller Gem kildekode for hele beskeden.
reading-source-too-large = Denne besked er større end 10 MB, så den blev ikke kopieret til udklipsholderen. Brug Gem kildekode i stedet.
reading-source-copied = Kildekode kopieret
reading-source-saved = Gemte { $name }
