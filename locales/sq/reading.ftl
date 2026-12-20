# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Kryer
reading-delete = Fshi
reading-mark-done = Shëno si të kryer
reading-snooze = Shtyj
reading-star = Shëno me yll
reading-remove-star = Hiq yllin
reading-add-label = Shto një etiketë
reading-move-to = Zhvendos te
reading-move-to-trash = Zhvendos në kosh
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Hidh skicën
reading-more-actions = Më shumë veprime
reading-back-to-list = Kthehu te lista
reading-toggle-list = Shfaq ose fshih listën e mesazheve
reading-edit-draft = Redakto skicën
reading-edit-draft-tip = Hape këtë skicë në redaktues
reading-previous-thread = Biseda e mëparshme
reading-next-thread = Biseda e radhës

## A message's header

reading-reply-to-message = Përgjigju këtij mesazhi
reading-reply-all-to-message = Përgjigju të gjithëve për këtë mesazh
reading-forward-message = Përcill këtë mesazh
reading-text-size = Madhësia e tekstit
reading-message-actions = Më shumë veprime për këtë mesazh
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Deri { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = për { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = për { $first }, { $second } dhe { $n } të tjerë
reading-to-you = për ju
reading-to-undisclosed = për marrës të pazbuluar
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = mua
# The sender, when it is one of the user's own addresses without a name.
reading-me = Unë

## The details card under a message's header

reading-field-from = Nga
reading-field-to = Për
reading-field-cc = Cc
reading-field-reply-to = Përgjigju te
reading-field-date = Data
# The header as text, copied by "Copy all": one line each.
reading-copied-from = Nga: { $value }
reading-copied-to = Për: { $value }
reading-copied-cc = Cc: { $value }
reading-copied-reply-to = Përgjigju te: { $value }
reading-copied-date = Data: { $value }
# A pill beside the user's own address.
reading-you = Ju
reading-copied = U kopjua
reading-copy-all = Kopjoji të gjitha
reading-copy-address = Kopjo adresën
reading-copy-date = Kopjo datën
reading-code = Kodi i verifikimit
reading-copy-code = Kopjo kodin

## Attachments

reading-quick-look = Quick Look
reading-show-in-folder = Shfaq në dosje
reading-add-to-calendar = Shto në kalendar
reading-event-all-day = Gjithë ditën
reading-event-range = { $start } – { $end }
reading-event-cancelled = Anuluar
reading-event-join = Bashkohu
reading-event-copy-phone = Kopjo numrin
reading-saved = U ruajt
reading-save-ask = Ruaj…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = U ruajt te { $folder }
reading-save-to = Ruaj te { $folder }
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = SKEDAR
reading-attachments-need-account = Bashkëngjitjet kërkojnë një llogari të lidhur.
reading-preview-failed = Skedari nuk u parapa dot: { $error }
reading-save-failed = Bashkëngjitja nuk u ruajt dot: { $error }
reading-ask-save-failed = Nuk u pyet dot ku të ruhet: { $error }
reading-download-failed = Bashkëngjitja nuk u mor dot: { $error }
reading-open-not-what-it-says = Kjo bashkëngjitje nuk është ajo që thotë emri i saj, ndaj nuk u hap.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = { $folder } nuk ekziston, ndaj u ruajt te { $os ->
        [macos] Downloads
       *[other] Shkarkimet
    }.

## The thread

reading-remove-label = Hiq etiketën
reading-in-trash-own-server = Në kosh. Serveri juaj i postës mund ta fshijë pas një kohe.
reading-in-trash-gmail = Në kosh. Gmail e fshin përgjithmonë pas 30 ditësh.
reading-restore = Rikthe
reading-in-spam = Ky mesazh është te Spam. Kini kujdes me lidhjet dhe bashkëngjitjet e tij.
reading-not-spam = Nuk është spam
reading-unsubscribe = Çabonohu
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Hap { $host } në shfletues për t’u çabonuar
reading-unsubscribe-opens-page = Hap faqen e listës në shfletues për t’u çabonuar
reading-unsubscribe-prepares = Përgatit një email çabonimi që ta dërgoni ju
reading-unsubscribe-invalid = Adresa e çabonimit e kësaj liste nuk është e vlefshme.
reading-unsubscribe-busy = Përfundoni ose mbyllni atë që po shkruani, pastaj klikoni sërish Çabonohu.
reading-expand-all = Zgjeroji të gjitha
reading-collapse-all = Palosi të gjitha
# The button on a reply's quoted history.
reading-quoted-show = Shfaq përmbajtjen e shkurtuar
reading-quoted-hide = Fshih përmbajtjen e zgjeruar
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } mesazh jo në kosh
       *[other] { $n } mesazhe jo në kosh
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } mesazh jo te Spam
       *[other] { $n } mesazhe jo te Spam
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } mesazh i fshirë
       *[other] { $n } mesazhe të fshira
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } mesazh te Spam
       *[other] { $n } mesazhe te Spam
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } mesazh në kosh ose te Spam
       *[other] { $n } mesazhe në kosh ose te Spam
    }
reading-aside-show = Shfaq
reading-message-deleted = I fshirë
reading-message-in-spam = Në spam
reading-aside-hide = Fshih
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } mesazh i fshehur
       *[other] { $n } mesazhe të fshehura
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = nga { $names }
reading-senders-two = { $a } dhe { $b }
reading-senders-three = { $a }, { $b } dhe { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } dhe { $n } tjetër
       *[other] { $a }, { $b } dhe { $n } të tjerë
    }

## A message's body

reading-long-message = Ky mesazh është i gjatë, ndaj pjesa tjetër nuk shfaqet.
reading-show-whole-message = Shfaq gjithë mesazhin
reading-images-hidden = Imazhet e largëta janë fshehur për të mbrojtur privatësinë tuaj.
reading-load-images = Ngarko imazhet
reading-images-off = Imazhet janë fshehur në pamjen e leximit.
reading-show-images = Shfaq imazhet
reading-images-shown = Imazhet shfaqen në pamjen e leximit.
reading-hide-images = Fshih imazhet
reading-images-always-from = Gjithmonë nga { $sender }
reading-images-unverified = Nimbra nuk mundi ta verifikonte këtë dërgues.
reading-images-failed = Ky email nuk e kaloi kontrollin e dërguesit të tij, ndaj imazhet e tij nuk do të ngarkohen automatikisht.
# An image that is not shown, with its description.
reading-image-alt = Imazh: { $alt }
reading-no-content = Pa përmbajtje
reading-load-failed = Ky mesazh nuk u ngarkua dot.
reading-show-failed = Ky mesazh nuk u shfaq dot.
reading-try-again = Provo përsëri
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Përmbledhje
reading-brief-from =
    { $n ->
        [one] nga { $n } mesazh
       *[other] nga { $n } mesazhe
    }

## Notices

reading-no-html = Ky mesazh nuk ka version HTML për të shfaqur.
reading-original-unavailable = Pamja origjinale nuk ofrohet në këtë sistem.
reading-still-loading = Mesazhi ende po ngarkohet. Provoni përsëri pas pak.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Shtypur nga Nimbra më { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Bisedë · { $n } mesazh
       *[other] Bisedë · { $n } mesazhe
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Mesazhi { $place } nga { $n }
reading-print-message = Mesazh
reading-print-no-subject = (pa subjekt)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = për { $names }
reading-print-cc = cc { $names }
reading-print-opened-pdf = Ky desktop nuk ka dritare printimi, ndaj u hap si PDF. Printojeni prej andej.
reading-print-failed = Faqet nuk u përgatitën dot për printim. Provoni përsëri pas pak.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Ky mesazh është shumë i madh për t’u shfaqur këtu.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = I nënshkruar
reading-smime-signed-encrypted = I nënshkruar dhe i enkriptuar
reading-smime-unverified = Nënshkrim i paverifikuar
reading-smime-mismatch = Nënshkruesi nuk përputhet
reading-smime-invalid = Nënshkrim i pavlefshëm
reading-smime-encrypted = I enkriptuar
reading-smime-locked = Nuk deshifrohet
reading-smime-trusted-detail = Nënshkrimi është i vlefshëm dhe certifikata e tij është e besuar. Mesazhi nuk ka ndryshuar që kur u nënshkrua.
reading-smime-unverified-detail = Nënshkrimi është i vlefshëm, por certifikata e tij vjen nga një autoritet të cilit ky { -device } nuk i beson.
reading-smime-mismatch-detail = Nënshkrimi është i vlefshëm, por certifikata e tij është për një adresë tjetër nga ajo e dërguesit.
reading-smime-invalid-detail = Mesazhi ndryshoi pasi u nënshkrua, ose nënshkrimi është i dëmtuar.
reading-smime-encrypted-detail = Ky mesazh u enkriptua për ju dhe u deshifrua në këtë { -device }.
reading-smime-locked-detail = Ky mesazh është enkriptuar për një certifikatë që nuk është në këtë { -device }. Importojeni te Preferencat për ta lexuar.

reading-view-eml = Shfaq burimin
reading-source-title = Burimi i mesazhit
reading-source-tab-full = Mesazhi i plotë
reading-source-tab-headers = Kryet
reading-source-copy-eml = Kopjo burimin
reading-source-copy-headers = Kopjo kryet
reading-source-save-eml = Ruaj burimin
reading-source-loading = Po ngarkohet burimi…
reading-source-unavailable = Burimi nuk është i disponueshëm për këtë mesazh.
reading-source-failed = Nuk u ngarkua dot burimi: { $error }
reading-source-truncated = Po shfaqen 256 KB e para që pamja të mbetet e shpejtë. Përdor Kopjo burimin ose Ruaj burimin për mesazhin e plotë.
reading-source-too-large = Ky mesazh është më i madh se 10 MB, ndaj nuk u kopjua në kujtesën e përkohshme. Përdor Ruaj burimin.
reading-source-copied = Burimi u kopjua
reading-source-saved = U ruajt: { $name }
