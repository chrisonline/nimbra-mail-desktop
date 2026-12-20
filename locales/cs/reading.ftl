# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Hotovo
reading-delete = Smazat
reading-mark-done = Označit jako hotové
reading-snooze = Odložit
reading-star = Označit hvězdičkou
reading-remove-star = Odebrat hvězdičku
reading-add-label = Přidat štítek
reading-move-to = Přesunout do
reading-move-to-trash = Přesunout do koše
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Zahodit koncept
reading-more-actions = Další akce
reading-back-to-list = Zpět na seznam
reading-toggle-list = Zobrazit nebo skrýt seznam zpráv
reading-edit-draft = Upravit koncept
reading-edit-draft-tip = Otevřít tento koncept v editoru
reading-previous-thread = Předchozí konverzace
reading-next-thread = Další konverzace

## A message's header

reading-reply-to-message = Odpovědět na tuto zprávu
reading-reply-all-to-message = Odpovědět všem na tuto zprávu
reading-forward-message = Přeposlat tuto zprávu
reading-text-size = Velikost textu
reading-message-actions = Další akce pro tuto zprávu
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Do: { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = komu: { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = { $n ->
        [one] komu: { $first }, { $second } a { $n } další
        [few] komu: { $first }, { $second } a { $n } další
        [many] komu: { $first }, { $second } a { $n } dalšího
       *[other] komu: { $first }, { $second } a { $n } dalších
    }
reading-to-you = komu: tobě
reading-to-undisclosed = komu: nezveřejnění příjemci
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = já
# The sender, when it is one of the user's own addresses without a name.
reading-me = Já

## The details card under a message's header

reading-field-from = Od
reading-field-to = Komu
reading-field-cc = Kopie
reading-field-reply-to = Odpovědět na
reading-field-date = Datum
# The header as text, copied by "Copy all": one line each.
reading-copied-from = Od: { $value }
reading-copied-to = Komu: { $value }
reading-copied-cc = Kopie: { $value }
reading-copied-reply-to = Odpovědět na: { $value }
reading-copied-date = Datum: { $value }
# A pill beside the user's own address.
reading-you = Ty
reading-copied = Zkopírováno
reading-copy-all = Kopírovat vše
reading-copy-address = Kopírovat adresu
reading-copy-date = Kopírovat datum
reading-code = Ověřovací kód
reading-copy-code = Kopírovat kód

## Attachments

reading-quick-look = Rychlý náhled
reading-show-in-folder = Zobrazit ve složce
reading-add-to-calendar = Přidat do kalendáře
reading-event-all-day = Celý den
reading-event-range = { $start } – { $end }
reading-event-cancelled = Zrušeno
reading-event-join = Připojit se
reading-event-copy-phone = Kopírovat číslo
reading-saved = Uloženo
reading-save-ask = Uložit…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Uloženo do: { $folder }
reading-save-to = Uložit do: { $folder }
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = SOUBOR
reading-attachments-need-account = Přílohy vyžadují připojený účet.
reading-preview-failed = Náhled souboru se nepodařil: { $error }
reading-save-failed = Přílohu nešlo uložit: { $error }
reading-ask-save-failed = Nešlo se zeptat, kam uložit: { $error }
reading-download-failed = Přílohu nešlo získat: { $error }
reading-open-not-what-it-says = Tato příloha není tím, za co ji vydává její název, a proto se neotevřela.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = Složka { $folder } neexistuje, takže se uložilo do Stažených souborů.

## The thread

reading-remove-label = Odebrat štítek
reading-in-trash-own-server = V koši. Tvůj poštovní server to může po čase smazat.
reading-in-trash-gmail = V koši. Gmail to po 30 dnech smaže natrvalo.
reading-restore = Obnovit
reading-in-spam = Tato zpráva je ve spamu. Dávej pozor na její odkazy a přílohy.
reading-not-spam = Není spam
reading-unsubscribe = Odhlásit odběr
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Otevře { $host } v prohlížeči pro odhlášení odběru
reading-unsubscribe-opens-page = Otevře stránku seznamu v prohlížeči pro odhlášení odběru
reading-unsubscribe-prepares = Připraví e-mail pro odhlášení odběru, který odešleš
reading-unsubscribe-invalid = Adresa pro odhlášení odběru tohoto seznamu není platná.
reading-unsubscribe-busy = Dokonči nebo zavři rozepsané a pak znovu klikni na Odhlásit odběr.
reading-expand-all = Rozbalit vše
reading-collapse-all = Sbalit vše
# The button on a reply's quoted history.
reading-quoted-show = Zobrazit zkrácený obsah
reading-quoted-hide = Skrýt rozbalený obsah
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } zpráva mimo koš
        [few] { $n } zprávy mimo koš
        [many] { $n } zprávy mimo koš
       *[other] { $n } zpráv mimo koš
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } zpráva mimo spam
        [few] { $n } zprávy mimo spam
        [many] { $n } zprávy mimo spam
       *[other] { $n } zpráv mimo spam
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } smazaná zpráva
        [few] { $n } smazané zprávy
        [many] { $n } smazané zprávy
       *[other] { $n } smazaných zpráv
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } zpráva ve spamu
        [few] { $n } zprávy ve spamu
        [many] { $n } zprávy ve spamu
       *[other] { $n } zpráv ve spamu
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } zpráva v koši nebo ve spamu
        [few] { $n } zprávy v koši nebo ve spamu
        [many] { $n } zprávy v koši nebo ve spamu
       *[other] { $n } zpráv v koši nebo ve spamu
    }
reading-aside-show = Zobrazit
reading-message-deleted = Smazáno
reading-message-in-spam = Ve spamu
reading-aside-hide = Skrýt
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } skrytá zpráva
        [few] { $n } skryté zprávy
        [many] { $n } skryté zprávy
       *[other] { $n } skrytých zpráv
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = od: { $names }
reading-senders-two = { $a } a { $b }
reading-senders-three = { $a }, { $b } a { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } a { $n } další
        [few] { $a }, { $b } a { $n } další
        [many] { $a }, { $b } a { $n } dalšího
       *[other] { $a }, { $b } a { $n } dalších
    }

## A message's body

reading-long-message = Tato zpráva je dlouhá, takže se zbytek nezobrazuje.
reading-show-whole-message = Zobrazit celou zprávu
reading-images-hidden = Vzdálené obrázky jsou skryté kvůli ochraně tvého soukromí.
reading-load-images = Načíst obrázky
reading-images-off = Obrázky jsou v zobrazení čtečky skryté.
reading-show-images = Zobrazit obrázky
reading-images-shown = Obrázky jsou v zobrazení čtečky zobrazené.
reading-hide-images = Skrýt obrázky
reading-images-always-from = Vždy od { $sender }
reading-images-unverified = Nimbra nemohla ověřit tohoto odesílatele.
reading-images-failed = Tento e-mail neprošel kontrolou svého odesílatele, takže se jeho obrázky nenačtou automaticky.
# An image that is not shown, with its description.
reading-image-alt = Obrázek: { $alt }
reading-no-content = Žádný obsah
reading-load-failed = Tuto zprávu nešlo načíst.
reading-show-failed = Tuto zprávu nešlo zobrazit.
reading-try-again = Zkusit znovu
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Shrnutí
reading-brief-from =
    { $n ->
        [one] z { $n } zprávy
        [few] z { $n } zpráv
        [many] z { $n } zprávy
       *[other] z { $n } zpráv
    }

## Notices

reading-no-html = Tato zpráva nemá verzi HTML k zobrazení.
reading-original-unavailable = Původní zobrazení není v tomto systému k dispozici.
reading-still-loading = Zpráva se ještě načítá. Zkus to za chvíli znovu.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Vytištěno z Nimbry { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Konverzace · { $n } zpráva
        [few] Konverzace · { $n } zprávy
        [many] Konverzace · { $n } zprávy
       *[other] Konverzace · { $n } zpráv
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Zpráva { $place } z { $n }
reading-print-message = Zpráva
reading-print-no-subject = (bez předmětu)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = komu: { $names }
reading-print-cc = kopie: { $names }
reading-print-opened-pdf = Tahle plocha nemá dialog tisku, a tak se otevřelo PDF. Vytiskni ho odtamtud.
reading-print-failed = Stránky se nepodařilo připravit k tisku. Zkus to za chvíli znovu.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Tato zpráva je příliš velká, aby se tu dala zobrazit.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } kB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = Podepsáno
reading-smime-signed-encrypted = Podepsáno a zašifrováno
reading-smime-unverified = Podpis neověřen
reading-smime-mismatch = Podepisující nesouhlasí
reading-smime-invalid = Neplatný podpis
reading-smime-encrypted = Zašifrováno
reading-smime-locked = Nelze dešifrovat
reading-smime-trusted-detail = Podpis je platný a jeho certifikát je důvěryhodný. Zpráva se od podepsání nezměnila.
reading-smime-unverified-detail = Podpis je platný, ale jeho certifikát pochází od autority, která na { $os ->
        [macos] tomto Macu
        [windows] tomto PC
       *[linux] tomto počítači
    } není důvěryhodná.
reading-smime-mismatch-detail = Podpis je platný, ale jeho certifikát patří k jiné adrese, než je adresa odesílatele.
reading-smime-invalid-detail = Zpráva se po podepsání změnila, nebo je podpis poškozený.
reading-smime-encrypted-detail = Tato zpráva byla zašifrována pro tebe a dešifrována na { $os ->
        [macos] tomto Macu
        [windows] tomto PC
       *[linux] tomto počítači
    }.
reading-smime-locked-detail = Tato zpráva je zašifrovaná pro certifikát, který na { $os ->
        [macos] tomto Macu
        [windows] tomto PC
       *[linux] tomto počítači
    } není. Importuj ho v Nastavení a zprávu si přečteš.

reading-view-eml = Zobrazit zdroj
reading-source-title = Zdroj zprávy
reading-source-tab-full = Celá zpráva
reading-source-tab-headers = Hlavičky
reading-source-copy-eml = Kopírovat zdroj
reading-source-copy-headers = Kopírovat hlavičky
reading-source-save-eml = Uložit zdroj
reading-source-loading = Načítání zdroje…
reading-source-unavailable = Zdroj této zprávy není k dispozici.
reading-source-failed = Nepodařilo se načíst zdroj: { $error }
reading-source-truncated = Zobrazuje se prvních 256 KB pro plynulé prohlížení. Pro celou zprávu použijte Kopírovat zdroj nebo Uložit zdroj.
reading-source-too-large = Tato zpráva je větší než 10 MB, proto nebyla zkopírována do schránky. Použijte raději Uložit zdroj.
reading-source-copied = Zdroj zkopírován
reading-source-saved = Uloženo: { $name }
