# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Gotowe
reading-delete = Usuń
reading-mark-done = Oznacz jako gotowe
reading-snooze = Odłóż
reading-star = Oznacz gwiazdką
reading-remove-star = Usuń gwiazdkę
reading-add-label = Dodaj etykietę
reading-move-to = Przenieś do
reading-move-to-trash = Przenieś do kosza
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Odrzuć wersję roboczą
reading-more-actions = Więcej czynności
reading-back-to-list = Wróć do listy
reading-toggle-list = Pokaż lub ukryj listę wiadomości
reading-edit-draft = Edytuj wersję roboczą
reading-edit-draft-tip = Otwórz tę wersję roboczą w edytorze
reading-previous-thread = Poprzedni wątek
reading-next-thread = Następny wątek

## A message's header

reading-reply-to-message = Odpowiedz na tę wiadomość
reading-reply-all-to-message = Odpowiedz wszystkim na tę wiadomość
reading-forward-message = Przekaż dalej tę wiadomość
reading-text-size = Rozmiar tekstu
reading-message-actions = Więcej czynności dla tej wiadomości
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Do: { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = do: { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = do: { $first }, { $second } i jeszcze { $n }
reading-to-you = do ciebie
reading-to-undisclosed = do nieujawnionych odbiorców
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = ja
# The sender, when it is one of the user's own addresses without a name.
reading-me = Ja

## The details card under a message's header

reading-field-from = Od
reading-field-to = Do
reading-field-cc = DW
reading-field-reply-to = Odpowiedź do
reading-field-date = Data
# The header as text, copied by "Copy all": one line each.
reading-copied-from = Od: { $value }
reading-copied-to = Do: { $value }
reading-copied-cc = DW: { $value }
reading-copied-reply-to = Odpowiedź do: { $value }
reading-copied-date = Data: { $value }
# A pill beside the user's own address.
reading-you = Ty
reading-copied = Skopiowano
reading-copy-all = Kopiuj wszystko
reading-copy-address = Kopiuj adres
reading-copy-date = Kopiuj datę
reading-code = Kod weryfikacyjny
reading-copy-code = Kopiuj kod

## Attachments

reading-quick-look = Szybki przegląd
reading-show-in-folder = Pokaż w folderze
reading-add-to-calendar = Dodaj do kalendarza
reading-event-all-day = Cały dzień
reading-event-range = { $start } – { $end }
reading-event-cancelled = Odwołane
reading-event-join = Dołącz
reading-event-copy-phone = Kopiuj numer
reading-saved = Zapisano
reading-save-ask = Zapisz…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Zapisano w: { $folder }
reading-save-to = Zapisz w: { $folder }
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = PLIK
reading-attachments-need-account = Załączniki wymagają połączonego konta.
reading-preview-failed = Nie udało się wyświetlić podglądu pliku: { $error }
reading-save-failed = Nie udało się zapisać załącznika: { $error }
reading-ask-save-failed = Nie udało się zapytać, gdzie zapisać: { $error }
reading-download-failed = Nie udało się pobrać załącznika: { $error }
reading-open-not-what-it-says = Ten załącznik nie jest tym, na co wskazuje jego nazwa, więc nie został otwarty.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = Folder { $folder } nie istnieje, więc zapisano w Pobranych.

## The thread

reading-remove-label = Usuń etykietę
reading-in-trash-own-server = W koszu. Twój serwer poczty może ją po pewnym czasie usunąć.
reading-in-trash-gmail = W koszu. Gmail usunie ją trwale po 30 dniach.
reading-restore = Przywróć
reading-in-spam = Ta wiadomość jest w spamie. Uważaj na jej linki i załączniki.
reading-not-spam = To nie spam
reading-unsubscribe = Wypisz się
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Otwiera { $host } w przeglądarce, aby wypisać się z listy
reading-unsubscribe-opens-page = Otwiera stronę listy w przeglądarce, aby wypisać się z listy
reading-unsubscribe-prepares = Przygotowuje wiadomość z prośbą o wypisanie do wysłania
reading-unsubscribe-invalid = Adres wypisania z tej listy jest nieprawidłowy.
reading-unsubscribe-busy = Dokończ lub zamknij to, co piszesz, i ponownie kliknij Wypisz się.
reading-expand-all = Rozwiń wszystko
reading-collapse-all = Zwiń wszystko
# The button on a reply's quoted history.
reading-quoted-show = Pokaż przyciętą treść
reading-quoted-hide = Ukryj rozwiniętą treść
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } wiadomość poza koszem
        [few] { $n } wiadomości poza koszem
        [many] { $n } wiadomości poza koszem
       *[other] { $n } wiadomości poza koszem
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } wiadomość poza spamem
        [few] { $n } wiadomości poza spamem
        [many] { $n } wiadomości poza spamem
       *[other] { $n } wiadomości poza spamem
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } usunięta wiadomość
        [few] { $n } usunięte wiadomości
        [many] { $n } usuniętych wiadomości
       *[other] { $n } usuniętej wiadomości
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } wiadomość w spamie
        [few] { $n } wiadomości w spamie
        [many] { $n } wiadomości w spamie
       *[other] { $n } wiadomości w spamie
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } wiadomość w koszu lub spamie
        [few] { $n } wiadomości w koszu lub spamie
        [many] { $n } wiadomości w koszu lub spamie
       *[other] { $n } wiadomości w koszu lub spamie
    }
reading-aside-show = Pokaż
reading-message-deleted = Usunięta
reading-message-in-spam = W spamie
reading-aside-hide = Ukryj
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } ukryta wiadomość
        [few] { $n } ukryte wiadomości
        [many] { $n } ukrytych wiadomości
       *[other] { $n } ukrytej wiadomości
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = od: { $names }
reading-senders-two = { $a } i { $b }
reading-senders-three = { $a }, { $b } i { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } i { $n } inna osoba
        [few] { $a }, { $b } i { $n } inne osoby
        [many] { $a }, { $b } i { $n } innych osób
       *[other] { $a }, { $b } i { $n } innej osoby
    }

## A message's body

reading-long-message = Ta wiadomość jest długa, więc jej reszta nie jest pokazana.
reading-show-whole-message = Pokaż całą wiadomość
reading-images-hidden = Zdalne obrazy są ukryte, aby chronić twoją prywatność.
reading-load-images = Wczytaj obrazy
reading-images-off = Obrazy są ukryte w widoku czytnika.
reading-show-images = Pokaż obrazy
reading-images-shown = Obrazy są pokazane w widoku czytnika.
reading-hide-images = Ukryj obrazy
reading-images-always-from = Zawsze od { $sender }
reading-images-unverified = Nimbra nie mogła zweryfikować tego nadawcy.
reading-images-failed = Ten e-mail nie przeszedł weryfikacji nadawcy, więc jego obrazy nie załadują się automatycznie.
# An image that is not shown, with its description.
reading-image-alt = Obraz: { $alt }
reading-no-content = Brak treści
reading-load-failed = Nie udało się wczytać tej wiadomości.
reading-show-failed = Nie udało się wyświetlić tej wiadomości.
reading-try-again = Spróbuj ponownie
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Streszczenie
reading-brief-from =
    { $n ->
        [one] z { $n } wiadomości
        [few] z { $n } wiadomości
        [many] z { $n } wiadomości
       *[other] z { $n } wiadomości
    }

## Notices

reading-no-html = Ta wiadomość nie ma wersji HTML do pokazania.
reading-original-unavailable = Widok oryginału nie jest dostępny w tym systemie.
reading-still-loading = Wiadomość wciąż się wczytuje. Spróbuj ponownie za chwilę.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Wydrukowano z Nimbry: { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Wątek · { $n } wiadomość
        [few] Wątek · { $n } wiadomości
        [many] Wątek · { $n } wiadomości
       *[other] Wątek · { $n } wiadomości
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Wiadomość { $place } z { $n }
reading-print-message = Wiadomość
reading-print-no-subject = (bez tematu)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = do: { $names }
reading-print-cc = dw: { $names }
reading-print-opened-pdf = Ten pulpit nie ma okna drukowania, więc otworzył się plik PDF. Wydrukuj go stamtąd.
reading-print-failed = Nie udało się przygotować stron do druku. Spróbuj ponownie za chwilę.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Ta wiadomość jest zbyt duża, by ją tu pokazać.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = Podpisano
reading-smime-signed-encrypted = Podpisano i zaszyfrowano
reading-smime-unverified = Podpis niezweryfikowany
reading-smime-mismatch = Niezgodny podpisujący
reading-smime-invalid = Nieprawidłowy podpis
reading-smime-encrypted = Zaszyfrowano
reading-smime-locked = Nie można odszyfrować
reading-smime-trusted-detail = Podpis jest prawidłowy, a jego certyfikat jest zaufany. Wiadomość nie zmieniła się od podpisania.
reading-smime-unverified-detail = Podpis jest prawidłowy, ale jego certyfikat pochodzi od wystawcy, który nie jest zaufany na tym { -device }.
reading-smime-mismatch-detail = Podpis jest prawidłowy, ale jego certyfikat dotyczy innego adresu niż adres nadawcy.
reading-smime-invalid-detail = Wiadomość zmieniła się po podpisaniu albo podpis jest uszkodzony.
reading-smime-encrypted-detail = Ta wiadomość została zaszyfrowana dla ciebie i odszyfrowana na tym { -device }.
reading-smime-locked-detail = Ta wiadomość jest zaszyfrowana dla certyfikatu, którego nie ma na tym { -device }. Zaimportuj go w Ustawieniach, aby ją przeczytać.

reading-view-eml = Pokaż źródło
reading-source-title = Źródło wiadomości
reading-source-tab-full = Cała wiadomość
reading-source-tab-headers = Nagłówki
reading-source-copy-eml = Kopiuj źródło
reading-source-copy-headers = Kopiuj nagłówki
reading-source-save-eml = Zapisz źródło
reading-source-loading = Wczytywanie źródła…
reading-source-unavailable = Źródło nie jest dostępne dla tej wiadomości.
reading-source-failed = Nie udało się wczytać źródła: { $error }
reading-source-truncated = Pokazano pierwsze 256 KB, aby zachować płynność. Użyj Kopiuj źródło lub Zapisz źródło, aby uzyskać pełną wiadomość.
reading-source-too-large = Ta wiadomość ma więcej niż 10 MB, więc nie została skopiowana do schowka. Użyj Zapisz źródło.
reading-source-copied = Skopiowano źródło
reading-source-saved = Zapisano: { $name }
