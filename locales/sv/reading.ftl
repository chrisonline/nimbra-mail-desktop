# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Klar
reading-delete = Radera
reading-mark-done = Markera som klar
reading-snooze = Snooza
reading-star = Stjärnmärk
reading-remove-star = Ta bort stjärna
reading-add-label = Lägg till en etikett
reading-move-to = Flytta till
reading-move-to-trash = Flytta till papperskorgen
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Släng utkast
reading-more-actions = Fler åtgärder
reading-back-to-list = Tillbaka till listan
reading-toggle-list = Visa eller göm meddelandelistan
reading-edit-draft = Redigera utkast
reading-edit-draft-tip = Öppna utkastet i redigeraren
reading-previous-thread = Föregående konversation
reading-next-thread = Nästa konversation

## A message's header

reading-reply-to-message = Svara på det här meddelandet
reading-reply-all-to-message = Svara alla på det här meddelandet
reading-forward-message = Vidarebefordra det här meddelandet
reading-text-size = Textstorlek
reading-message-actions = Fler åtgärder för det här meddelandet
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Till { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = till { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = till { $first }, { $second } och { $n } till
reading-to-you = till dig
reading-to-undisclosed = till dolda mottagare
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = mig
# The sender, when it is one of the user's own addresses without a name.
reading-me = Jag

## The details card under a message's header

reading-field-from = Från
reading-field-to = Till
reading-field-cc = Kopia
reading-field-reply-to = Svar till
reading-field-date = Datum
# The header as text, copied by "Copy all": one line each.
reading-copied-from = Från: { $value }
reading-copied-to = Till: { $value }
reading-copied-cc = Kopia: { $value }
reading-copied-reply-to = Svar till: { $value }
reading-copied-date = Datum: { $value }
# A pill beside the user's own address.
reading-you = Du
reading-copied = Kopierat
reading-copy-all = Kopiera allt
reading-copy-address = Kopiera adress
reading-copy-date = Kopiera datum
reading-code = Verifieringskod
reading-copy-code = Kopiera kod

## Attachments

reading-quick-look = Snabbtitt
reading-show-in-folder = Visa i mapp
reading-add-to-calendar = Lägg till i kalender
reading-event-all-day = Heldag
reading-event-range = { $start } – { $end }
reading-event-cancelled = Inställt
reading-event-join = Anslut
reading-event-copy-phone = Kopiera nummer
reading-saved = Sparad
reading-save-ask = Spara…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Sparad i { $folder }
reading-save-to = Spara i { $folder }
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = FIL
reading-attachments-need-account = Bilagor kräver ett anslutet konto.
reading-preview-failed = Det gick inte att förhandsvisa filen: { $error }
reading-save-failed = Det gick inte att spara bilagan: { $error }
reading-ask-save-failed = Det gick inte att fråga var den ska sparas: { $error }
reading-download-failed = Det gick inte att hämta bilagan: { $error }
reading-open-not-what-it-says = Den här bilagan är inte det som namnet säger, så den öppnades inte.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = { $folder } finns inte, så den sparades i Hämtade filer.

## The thread

reading-remove-label = Ta bort etikett
reading-in-trash-own-server = I papperskorgen. Din e-postserver kan radera den efter en tid.
reading-in-trash-gmail = I papperskorgen. Gmail raderar den för gott efter 30 dagar.
reading-restore = Återställ
reading-in-spam = Meddelandet ligger i Skräppost. Var försiktig med dess länkar och bilagor.
reading-not-spam = Inte skräppost
reading-unsubscribe = Avsluta prenumeration
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Öppnar { $host } i webbläsaren för att avsluta prenumerationen
reading-unsubscribe-opens-page = Öppnar listans sida i webbläsaren för att avsluta prenumerationen
reading-unsubscribe-prepares = Förbereder ett avregistreringsmejl som du kan skicka
reading-unsubscribe-invalid = Listans avregistreringsadress är inte giltig.
reading-unsubscribe-busy = Avsluta eller stäng det du skriver och klicka sedan på Avsluta prenumeration igen.
reading-expand-all = Fäll ut alla
reading-collapse-all = Fäll ihop alla
# The button on a reply's quoted history.
reading-quoted-show = Visa nedkortat innehåll
reading-quoted-hide = Göm utökat innehåll
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } meddelande som inte ligger i papperskorgen
       *[other] { $n } meddelanden som inte ligger i papperskorgen
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } meddelande som inte ligger i skräpposten
       *[other] { $n } meddelanden som inte ligger i skräpposten
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } raderat meddelande
       *[other] { $n } raderade meddelanden
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } meddelande i skräpposten
       *[other] { $n } meddelanden i skräpposten
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } meddelande i papperskorgen eller skräpposten
       *[other] { $n } meddelanden i papperskorgen eller skräpposten
    }
reading-aside-show = Visa
reading-message-deleted = Raderat
reading-message-in-spam = I skräppost
reading-aside-hide = Göm
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } dolt meddelande
       *[other] { $n } dolda meddelanden
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = från { $names }
reading-senders-two = { $a } och { $b }
reading-senders-three = { $a }, { $b } och { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } och { $n } till
       *[other] { $a }, { $b } och { $n } till
    }

## A message's body

reading-long-message = Meddelandet är långt, så resten visas inte.
reading-show-whole-message = Visa hela meddelandet
reading-images-hidden = Fjärrbilder döljs för att skydda din integritet.
reading-load-images = Läs in bilder
reading-images-off = Bilder är dolda i läsläge.
reading-show-images = Visa bilder
reading-images-shown = Bilder visas i läsläge.
reading-hide-images = Dölj bilder
reading-images-always-from = Alltid från { $sender }
reading-images-unverified = Nimbra kunde inte verifiera den här avsändaren.
reading-images-failed = Det här mejlet klarade inte avsändarens kontroll, så bilderna läses inte in automatiskt.
# An image that is not shown, with its description.
reading-image-alt = Bild: { $alt }
reading-no-content = Inget innehåll
reading-load-failed = Meddelandet kunde inte läsas in.
reading-show-failed = Meddelandet kunde inte visas.
reading-try-again = Försök igen
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Sammanfattning
reading-brief-from =
    { $n ->
        [one] från { $n } meddelande
       *[other] från { $n } meddelanden
    }

## Notices

reading-no-html = Meddelandet har ingen HTML-version att visa.
reading-original-unavailable = Originalvyn är inte tillgänglig på det här systemet.
reading-still-loading = Meddelandet läses fortfarande in. Försök igen om en stund.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Utskrivet från Nimbra { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Konversation · { $n } meddelande
       *[other] Konversation · { $n } meddelanden
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Meddelande { $place } av { $n }
reading-print-message = Meddelande
reading-print-no-subject = (inget ämne)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = till { $names }
reading-print-cc = kopia { $names }
reading-print-opened-pdf = Skrivbordet har ingen utskriftsdialog, så det öppnades som PDF. Skriv ut det därifrån.
reading-print-failed = Sidorna kunde inte göras klara för utskrift. Försök igen om en stund.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Meddelandet är för stort för att visas här.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } kB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = Signerat
reading-smime-signed-encrypted = Signerat och krypterat
reading-smime-unverified = Signaturen ej verifierad
reading-smime-mismatch = Undertecknaren stämmer inte
reading-smime-invalid = Ogiltig signatur
reading-smime-encrypted = Krypterat
reading-smime-locked = Kan inte dekrypteras
reading-smime-trusted-detail = Signaturen är giltig och dess certifikat är betrott. Meddelandet har inte ändrats sedan det signerades.
reading-smime-unverified-detail = Signaturen är giltig, men dess certifikat kommer från en utfärdare som din { -device } inte litar på.
reading-smime-mismatch-detail = Signaturen är giltig, men dess certifikat gäller en annan adress än avsändarens.
reading-smime-invalid-detail = Meddelandet har ändrats efter att det signerades, eller så är signaturen skadad.
reading-smime-encrypted-detail = Meddelandet krypterades för dig och dekrypterades på din { -device }.
reading-smime-locked-detail = Meddelandet är krypterat för ett certifikat som inte finns på din { -device }. Importera det i Inställningar för att läsa det.

reading-view-eml = Visa källkod
reading-source-title = Meddelandets källkod
reading-source-tab-full = Hela meddelandet
reading-source-tab-headers = Sidhuvuden
reading-source-copy-eml = Kopiera källkod
reading-source-copy-headers = Kopiera sidhuvuden
reading-source-save-eml = Spara källkod
reading-source-loading = Läser in källkod…
reading-source-unavailable = Källkoden är inte tillgänglig för det här meddelandet.
reading-source-failed = Det gick inte att läsa in källkoden: { $error }
reading-source-truncated = Visar de första 256 KB för att hålla visningen snabb. Använd Kopiera källkod eller Spara källkod för hela meddelandet.
reading-source-too-large = Det här meddelandet är större än 10 MB och kopierades inte till urklipp. Använd Spara källkod i stället.
reading-source-copied = Källkod kopierad
reading-source-saved = Sparade { $name }
