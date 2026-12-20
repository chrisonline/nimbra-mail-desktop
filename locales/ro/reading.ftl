# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Finalizat
reading-delete = Șterge
reading-mark-done = Marchează ca finalizat
reading-snooze = Amână
reading-star = Adaugă stea
reading-remove-star = Elimină steaua
reading-add-label = Adaugă o etichetă
reading-move-to = Mută în
reading-move-to-trash = Mută la coș
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Renunță la ciornă
reading-more-actions = Mai multe acțiuni
reading-back-to-list = Înapoi la listă
reading-toggle-list = Afișează sau ascunde lista de mesaje
reading-edit-draft = Editează ciorna
reading-edit-draft-tip = Deschide această ciornă în editor
reading-previous-thread = Conversația anterioară
reading-next-thread = Conversația următoare

## A message's header

reading-reply-to-message = Răspunde la acest mesaj
reading-reply-all-to-message = Răspunde tuturor la acest mesaj
reading-forward-message = Redirecționează acest mesaj
reading-text-size = Mărimea textului
reading-message-actions = Mai multe acțiuni pentru acest mesaj
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Până pe { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = către { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = către { $first }, { $second } și încă { $n }
reading-to-you = către dvs.
reading-to-undisclosed = către destinatari nedezvăluiți
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = mine
# The sender, when it is one of the user's own addresses without a name.
reading-me = Eu

## The details card under a message's header

reading-field-from = De la
reading-field-to = Către
reading-field-cc = Cc
reading-field-reply-to = Răspuns către
reading-field-date = Data
# The header as text, copied by "Copy all": one line each.
reading-copied-from = De la: { $value }
reading-copied-to = Către: { $value }
reading-copied-cc = Cc: { $value }
reading-copied-reply-to = Răspuns către: { $value }
reading-copied-date = Data: { $value }
# A pill beside the user's own address.
reading-you = Dvs.
reading-copied = Copiat
reading-copy-all = Copiază tot
reading-copy-address = Copiază adresa
reading-copy-date = Copiază data
reading-code = Cod de verificare
reading-copy-code = Copiază codul

## Attachments

reading-quick-look = Privire rapidă
reading-show-in-folder = Afișează în dosar
reading-add-to-calendar = Adaugă în calendar
reading-event-all-day = Toată ziua
reading-event-range = { $start } – { $end }
reading-event-cancelled = Anulat
reading-event-join = Alătură-te
reading-event-copy-phone = Copiază numărul
reading-saved = Salvat
reading-save-ask = Salvează…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Salvat în { $folder }
reading-save-to = Salvează în { $folder }
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = FIȘIER
reading-attachments-need-account = Atașamentele necesită un cont conectat.
reading-preview-failed = Fișierul nu a putut fi previzualizat: { $error }
reading-save-failed = Atașamentul nu a putut fi salvat: { $error }
reading-ask-save-failed = Nu s-a putut întreba unde se salvează: { $error }
reading-download-failed = Atașamentul nu a putut fi obținut: { $error }
reading-open-not-what-it-says = Acest atașament nu este ceea ce spune numele său, așa că nu a fost deschis.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = { $folder } nu există, așa că s-a salvat în Descărcări.

## The thread

reading-remove-label = Elimină eticheta
reading-in-trash-own-server = În coșul de gunoi. Serverul de e-mail îl poate șterge după un timp.
reading-in-trash-gmail = În coșul de gunoi. Gmail îl șterge definitiv după 30 de zile.
reading-restore = Restaurează
reading-in-spam = Acest mesaj este în Spam. Aveți grijă cu linkurile și atașamentele lui.
reading-not-spam = Nu este spam
reading-unsubscribe = Dezabonare
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Deschide { $host } în browser pentru dezabonare
reading-unsubscribe-opens-page = Deschide pagina listei în browser pentru dezabonare
reading-unsubscribe-prepares = Pregătește un e-mail de dezabonare pe care să-l trimiteți
reading-unsubscribe-invalid = Adresa de dezabonare a acestei liste nu este validă.
reading-unsubscribe-busy = Terminați sau închideți ce scrieți, apoi faceți din nou clic pe Dezabonare.
reading-expand-all = Extinde tot
reading-collapse-all = Restrânge tot
# The button on a reply's quoted history.
reading-quoted-show = Afișează conținutul ascuns
reading-quoted-hide = Ascunde conținutul extins
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } mesaj care nu e în coșul de gunoi
        [few] { $n } mesaje care nu sunt în coșul de gunoi
       *[other] { $n } de mesaje care nu sunt în coșul de gunoi
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } mesaj care nu e în Spam
        [few] { $n } mesaje care nu sunt în Spam
       *[other] { $n } de mesaje care nu sunt în Spam
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } mesaj șters
        [few] { $n } mesaje șterse
       *[other] { $n } de mesaje șterse
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } mesaj în Spam
        [few] { $n } mesaje în Spam
       *[other] { $n } de mesaje în Spam
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } mesaj în coșul de gunoi sau în Spam
        [few] { $n } mesaje în coșul de gunoi sau în Spam
       *[other] { $n } de mesaje în coșul de gunoi sau în Spam
    }
reading-aside-show = Afișează
reading-message-deleted = Șters
reading-message-in-spam = În spam
reading-aside-hide = Ascunde
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } mesaj ascuns
        [few] { $n } mesaje ascunse
       *[other] { $n } de mesaje ascunse
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = de la { $names }
reading-senders-two = { $a } și { $b }
reading-senders-three = { $a }, { $b } și { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } și încă { $n }
        [few] { $a }, { $b } și încă { $n }
       *[other] { $a }, { $b } și încă { $n }
    }

## A message's body

reading-long-message = Mesajul este lung, așa că restul nu este afișat.
reading-show-whole-message = Afișează tot mesajul
reading-images-hidden = Imaginile externe sunt ascunse pentru a vă proteja confidențialitatea.
reading-load-images = Încarcă imaginile
reading-images-off = Imaginile sunt ascunse în vizualizarea cititor.
reading-show-images = Afișează imaginile
reading-images-shown = Imaginile sunt afișate în vizualizarea cititor.
reading-hide-images = Ascunde imaginile
reading-images-always-from = Mereu de la { $sender }
reading-images-unverified = Nimbra nu a putut verifica acest expeditor.
reading-images-failed = Acest e-mail nu a trecut verificarea expeditorului, așa că imaginile sale nu se vor încărca automat.
# An image that is not shown, with its description.
reading-image-alt = Imagine: { $alt }
reading-no-content = Fără conținut
reading-load-failed = Mesajul nu a putut fi încărcat.
reading-show-failed = Mesajul nu a putut fi afișat.
reading-try-again = Încearcă din nou
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Rezumat
reading-brief-from =
    { $n ->
        [one] din { $n } mesaj
        [few] din { $n } mesaje
       *[other] din { $n } de mesaje
    }

## Notices

reading-no-html = Mesajul nu are o versiune HTML de afișat.
reading-original-unavailable = Vizualizarea originală nu este disponibilă pe acest sistem.
reading-still-loading = Mesajul încă se încarcă. Încercați din nou peste câteva momente.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Tipărit din Nimbra pe { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Conversație · { $n } mesaj
        [few] Conversație · { $n } mesaje
       *[other] Conversație · { $n } de mesaje
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Mesajul { $place } din { $n }
reading-print-message = Mesaj
reading-print-no-subject = (fără subiect)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = către { $names }
reading-print-cc = cc { $names }
reading-print-opened-pdf = Acest desktop nu are fereastră de tipărire, așa că s-a deschis ca PDF. Tipăriți-l de acolo.
reading-print-failed = Paginile nu au putut fi pregătite pentru tipărire. Încercați din nou peste câteva momente.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Mesajul este prea mare pentru a fi afișat aici.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = Semnat
reading-smime-signed-encrypted = Semnat și criptat
reading-smime-unverified = Semnătură neverificată
reading-smime-mismatch = Semnatarul nu corespunde
reading-smime-invalid = Semnătură nevalidă
reading-smime-encrypted = Criptat
reading-smime-locked = Nu se poate decripta
reading-smime-trusted-detail = Semnătura este validă și certificatul ei este de încredere. Mesajul nu s-a schimbat de când a fost semnat.
reading-smime-unverified-detail = Semnătura este validă, dar certificatul ei provine de la o autoritate în care acest { -device } nu are încredere.
reading-smime-mismatch-detail = Semnătura este validă, dar certificatul ei este pentru altă adresă decât cea a expeditorului.
reading-smime-invalid-detail = Mesajul s-a schimbat după ce a fost semnat sau semnătura este deteriorată.
reading-smime-encrypted-detail = Acest mesaj a fost criptat pentru dvs. și decriptat pe acest { -device }.
reading-smime-locked-detail = Acest mesaj este criptat pentru un certificat care nu se află pe acest { -device }. Importați-l în Setări pentru a-l citi.

reading-view-eml = Vezi sursa
reading-source-title = Sursa mesajului
reading-source-tab-full = Mesajul complet
reading-source-tab-headers = Antete
reading-source-copy-eml = Copiază sursa
reading-source-copy-headers = Copiază antetele
reading-source-save-eml = Salvează sursa
reading-source-loading = Se încarcă sursa…
reading-source-unavailable = Sursa nu este disponibilă pentru acest mesaj.
reading-source-failed = Nu s-a putut încărca sursa: { $error }
reading-source-truncated = Se afișează primii 256 KB pentru a păstra vizualizarea rapidă. Folosește Copiază sursa sau Salvează sursa pentru mesajul complet.
reading-source-too-large = Acest mesaj depășește 10 MB, așa că nu a fost copiat în clipboard. Folosește Salvează sursa.
reading-source-copied = Sursa a fost copiată
reading-source-saved = Salvat: { $name }
