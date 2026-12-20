# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Kész
reading-delete = Törlés
reading-mark-done = Késznek jelölés
reading-snooze = Halasztás
reading-star = Csillagozás
reading-remove-star = Csillag eltávolítása
reading-add-label = Címke hozzáadása
reading-move-to = Áthelyezés
reading-move-to-trash = Áthelyezés a Kukába
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Piszkozat elvetése
reading-more-actions = További műveletek
reading-back-to-list = Vissza a listához
reading-toggle-list = Üzenetlista megjelenítése vagy elrejtése
reading-edit-draft = Piszkozat szerkesztése
reading-edit-draft-tip = A piszkozat megnyitása a szerkesztőben
reading-previous-thread = Előző beszélgetés
reading-next-thread = Következő beszélgetés

## A message's header

reading-reply-to-message = Válasz erre az üzenetre
reading-reply-all-to-message = Válasz mindenkinek erre az üzenetre
reading-forward-message = Az üzenet továbbítása
reading-text-size = Betűméret
reading-message-actions = További műveletek ehhez az üzenethez
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Eddig: { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = címzett: { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = címzett: { $first }, { $second } és még { $n }
reading-to-you = címzett: Ön
reading-to-undisclosed = címzett: rejtett címzettek
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = én
# The sender, when it is one of the user's own addresses without a name.
reading-me = Én

## The details card under a message's header

reading-field-from = Feladó
reading-field-to = Címzett
reading-field-cc = Másolat
reading-field-reply-to = Válaszcím
reading-field-date = Dátum
# The header as text, copied by "Copy all": one line each.
reading-copied-from = Feladó: { $value }
reading-copied-to = Címzett: { $value }
reading-copied-cc = Másolat: { $value }
reading-copied-reply-to = Válaszcím: { $value }
reading-copied-date = Dátum: { $value }
# A pill beside the user's own address.
reading-you = Ön
reading-copied = Kimásolva
reading-copy-all = Összes másolása
reading-copy-address = Cím másolása
reading-copy-date = Dátum másolása
reading-code = Ellenőrző kód
reading-copy-code = Kód másolása

## Attachments

reading-quick-look = Gyorsnézet
reading-show-in-folder = Megjelenítés a mappában
reading-add-to-calendar = Hozzáadás a naptárhoz
reading-event-all-day = Egész nap
reading-event-range = { $start } – { $end }
reading-event-cancelled = Lemondva
reading-event-join = Csatlakozás
reading-event-copy-phone = Szám másolása
reading-saved = Mentve
reading-save-ask = Mentés…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Mentve ide: { $folder }
reading-save-to = Mentés ide: { $folder }
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = FÁJL
reading-attachments-need-account = A mellékletekhez csatlakoztatott fiók kell.
reading-preview-failed = Nem sikerült megtekinteni a fájlt: { $error }
reading-save-failed = Nem sikerült menteni a mellékletet: { $error }
reading-ask-save-failed = Nem sikerült megkérdezni, hová mentsen: { $error }
reading-download-failed = Nem sikerült letölteni a mellékletet: { $error }
reading-open-not-what-it-says = Ez a melléklet nem az, aminek a neve mutatja, ezért nem nyílt meg.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = Nem található: { $folder }, ezért a Letöltések mappába került.

## The thread

reading-remove-label = Címke eltávolítása
reading-in-trash-own-server = A Kukában van. A levelezőszerver egy idő után törölheti.
reading-in-trash-gmail = A Kukában van. A Gmail 30 nap után véglegesen törli.
reading-restore = Visszaállítás
reading-in-spam = Ez az üzenet a Spam mappában van. Óvatosan a hivatkozásaival és mellékleteivel.
reading-not-spam = Nem spam
reading-unsubscribe = Leiratkozás
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = A leiratkozáshoz megnyitja a böngészőben: { $host }
reading-unsubscribe-opens-page = A leiratkozáshoz megnyitja a lista oldalát a böngészőben
reading-unsubscribe-prepares = Előkészít egy leiratkozó e-mailt, amelyet Ön küld el
reading-unsubscribe-invalid = A lista leiratkozási címe nem érvényes.
reading-unsubscribe-busy = Fejezze be vagy zárja be, amit ír, majd kattintson újra a Leiratkozásra.
reading-expand-all = Összes kibontása
reading-collapse-all = Összes összecsukása
# The button on a reply's quoted history.
reading-quoted-show = Levágott tartalom mutatása
reading-quoted-hide = Kibontott tartalom elrejtése
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } üzenet nincs a Kukában
       *[other] { $n } üzenet nincs a Kukában
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } üzenet nincs a Spam mappában
       *[other] { $n } üzenet nincs a Spam mappában
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } törölt üzenet
       *[other] { $n } törölt üzenet
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } üzenet a Spam mappában
       *[other] { $n } üzenet a Spam mappában
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } üzenet a Kukában vagy a Spam mappában
       *[other] { $n } üzenet a Kukában vagy a Spam mappában
    }
reading-aside-show = Mutatás
reading-message-deleted = Törölve
reading-message-in-spam = Spamben
reading-aside-hide = Elrejtés
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } rejtett üzenet
       *[other] { $n } rejtett üzenet
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = feladó: { $names }
reading-senders-two = { $a } és { $b }
reading-senders-three = { $a }, { $b } és { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } és még { $n }
       *[other] { $a }, { $b } és még { $n }
    }

## A message's body

reading-long-message = Ez az üzenet hosszú, ezért a többi része nem látható.
reading-show-whole-message = A teljes üzenet mutatása
reading-images-hidden = A távoli képek az adatvédelem érdekében rejtve vannak.
reading-load-images = Képek betöltése
reading-images-off = A képek rejtve vannak olvasónézetben.
reading-show-images = Képek mutatása
reading-images-shown = A képek láthatók olvasónézetben.
reading-hide-images = Képek elrejtése
reading-images-always-from = Mindig ettől: { $sender }
reading-images-unverified = A Nimbra nem tudta ellenőrizni ezt a feladót.
reading-images-failed = Ez az e-mail nem felelt meg a feladója ellenőrzésének, ezért a képei nem töltődnek be automatikusan.
# An image that is not shown, with its description.
reading-image-alt = Kép: { $alt }
reading-no-content = Nincs tartalom
reading-load-failed = Ezt az üzenetet nem sikerült betölteni.
reading-show-failed = Ezt az üzenetet nem sikerült megjeleníteni.
reading-try-again = Újra
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Összefoglaló
reading-brief-from =
    { $n ->
        [one] { $n } üzenetből
       *[other] { $n } üzenetből
    }

## Notices

reading-no-html = Ennek az üzenetnek nincs megjeleníthető HTML-változata.
reading-original-unavailable = Az eredeti nézet ezen a rendszeren nem érhető el.
reading-still-loading = Az üzenet még töltődik. Próbálja újra egy pillanat múlva.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Nyomtatva a Nimbrából: { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Beszélgetés · { $n } üzenet
       *[other] Beszélgetés · { $n } üzenet
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Üzenet: { $place }/{ $n }
reading-print-message = Üzenet
reading-print-no-subject = (nincs tárgy)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = címzett: { $names }
reading-print-cc = másolat: { $names }
reading-print-opened-pdf = Ezen az asztalon nincs nyomtatási ablak, ezért PDF-ként nyílt meg. Onnan nyomtathatja ki.
reading-print-failed = Nem sikerült előkészíteni az oldalakat a nyomtatáshoz. Próbálja újra egy pillanat múlva.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Ez az üzenet túl nagy ahhoz, hogy itt megjelenjen.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = Aláírva
reading-smime-signed-encrypted = Aláírva és titkosítva
reading-smime-unverified = Nem ellenőrzött aláírás
reading-smime-mismatch = Az aláíró nem egyezik
reading-smime-invalid = Érvénytelen aláírás
reading-smime-encrypted = Titkosítva
reading-smime-locked = Nem fejthető vissza
reading-smime-trusted-detail = Az aláírás érvényes, és a tanúsítványa megbízható. Az üzenet az aláírás óta nem változott.
reading-smime-unverified-detail = Az aláírás érvényes, de a tanúsítványa olyan kiadótól származik, amelyet ezen a { -device } nem tekintenek megbízhatónak.
reading-smime-mismatch-detail = Az aláírás érvényes, de a tanúsítványa nem a feladó címéhez, hanem egy másik címhez tartozik.
reading-smime-invalid-detail = Az üzenet az aláírás után megváltozott, vagy az aláírás sérült.
reading-smime-encrypted-detail = Ezt az üzenetet Önnek titkosították, és ezen a { -device } lett visszafejtve.
reading-smime-locked-detail = Ez az üzenet egy olyan tanúsítványhoz van titkosítva, amely nincs ezen a { -device }. Importálja a Beállításokban, hogy elolvashassa.

reading-view-eml = Forrás megtekintése
reading-source-title = Az üzenet forrása
reading-source-tab-full = Teljes üzenet
reading-source-tab-headers = Fejlécek
reading-source-copy-eml = Forrás másolása
reading-source-copy-headers = Fejlécek másolása
reading-source-save-eml = Forrás mentése
reading-source-loading = Forrás betöltése…
reading-source-unavailable = Ehhez az üzenethez nem érhető el a forráskód.
reading-source-failed = Nem sikerült betölteni a forrást: { $error }
reading-source-truncated = Az első 256 KB látszik a gyors megjelenítéshez. A teljes üzenethez használd a Forrás másolása vagy Forrás mentése gombot.
reading-source-too-large = Ez az üzenet nagyobb mint 10 MB, ezért nem került a vágólapra. Használd inkább a Forrás mentése gombot.
reading-source-copied = Forrás másolva
reading-source-saved = Mentve: { $name }
