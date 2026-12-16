# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = Pokaż
app-cancel = Anuluj
app-settings-window = Ustawienia

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = Nimbra nie mogła odczytać twoich danych logowania z { -secrets }. Nic nie usunięto, a logowanie pozostaje aktywne. Spróbuj ponownie i zezwól na dostęp, jeśli { $os ->
        [linux] twoje środowisko pulpitu
       *[other] { -os }
    } o to poprosi.
app-keychain-waiting = { $os ->
        [linux] Twoje środowisko pulpitu
       *[other] { -os }
    } może prosić o hasło lub pozwolenie, być może za innym oknem. Nimbra będzie kontynuować, gdy tylko dostanie odpowiedź.
app-store-unavailable = Nimbra nie mogła otworzyć danych zapisanych na tym { -device }. Nic nie usunięto. Zezwól na dostęp do { $os ->
        [macos] pęku kluczy
        [windows] Menedżera poświadczeń
       *[linux] bazy kluczy
    } i otwórz Nimbrę ponownie.
app-keyring-unavailable = Nimbra nie może zapisać ani odczytać Twojego logowania: baza kluczy nie uruchomiła się. Zainstaluj lub uruchom taką, która udostępnia Secret Service, na przykład GNOME Keyring, KWallet lub KeePassXC, i spróbuj ponownie.

## Mailbox names, as titles.

app-view-all-inboxes = Wszystkie odebrane
app-view-inbox = Odebrane
app-view-primary = Główne
app-view-updates = Powiadomienia
app-view-promotions = Oferty
app-view-social = Społeczności
app-view-starred = Oznaczone gwiazdką
app-view-snoozed = Odłożone
app-view-reminders = Przypomnienia
app-view-scheduled = Zaplanowane
app-view-drafts = Wersje robocze
app-view-sent = Wysłane
app-view-done = Gotowe
app-view-all-mail = Wszystkie
app-view-important = Ważne
app-view-spam = Spam
app-view-trash = Kosz
app-view-search = Wyszukiwanie
# A label whose name is not known yet.
app-view-label = Etykieta

## Search fields.

app-search-placeholder = Szukaj w poczcie
app-finder-placeholder = Szukaj wiadomości, osób i tematów
app-palette-placeholder = Wpisz polecenie, skrzynkę lub słowa do wyszukania
app-label-name = Nazwa etykiety

## Notices.

app-list-changed = Lista w międzyczasie się zmieniła, więc nic nie zrobiono.
# { $whose } is the account’s address.
app-other-sign-in-expired = Logowanie do { $whose } wygasło. Przełącz się na to konto, aby połączyć je ponownie.
app-another-sign-in-expired = Logowanie do innego konta wygasło. Przełącz się na nie, aby połączyć je ponownie.
app-microsoft-expired = Twoje logowanie Microsoft wygasło. Zaloguj się ponownie, aby kontynuować.
app-password-refused = Serwer przestał przyjmować hasło tego konta. Zaloguj się ponownie, aby kontynuować.
app-token-refused = Serwer przestał przyjmować token API tego konta. Zaloguj się ponownie, aby kontynuować.
app-google-expired = Twoje logowanie Google wygasło. Połącz się ponownie, aby kontynuować.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [one] Usunąć na zawsze?
        [few] Usunąć { $n } wątki na zawsze?
        [many] Usunąć { $n } wątków na zawsze?
       *[other] Usunąć { $n } wątku na zawsze?
    }
app-delete-forever-body = Zostaną trwale usunięte z serwera. Tego nie można cofnąć.
app-delete-forever = Usuń na zawsze
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = Zezwolić aplikacji { $name }?
app-allow-assistant-body = { $name } chce używać narzędzi asystenta Nimbry. Ma dostęp tylko do kont, które włączysz w Ustawienia › Asystenci MCP, a Nimbra zapyta cię, zanim cokolwiek zostanie wysłane. Poczta, którą odczyta, trafia do dostawcy tego asystenta.
app-allow-assistant = Zezwól
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = Wysłać wiadomość od asystenta { $name }?
app-assistant-send-body = Asystent { $name } napisał tę wiadomość z konta { $account }. Wyślij ją bez zmian albo najpierw ją edytuj. Po wysłaniu przez kilka sekund możesz to jeszcze cofnąć.
app-assistant-send = Wyślij
app-assistant-edit = Edytuj
app-assistant-send-new = nowy
app-assistant-send-from = Od
app-assistant-send-to = Do
app-assistant-send-cc = DW
app-assistant-send-bcc = UDW
app-assistant-send-subject = Temat
app-assistant-send-files = Pliki
app-assistant-sending = Wysyłanie wiadomości od asystenta { $name }…
app-assistant-unsent = Nie wysłano. Wersja robocza nadal jest w Wersjach roboczych.
app-full-access-title = Jeszcze jedno uprawnienie
app-full-access-body = Trwałe usuwanie wymaga pełnego dostępu do poczty Google, o który Nimbra prosi dopiero wtedy, gdy jest potrzebny. Google otworzy się w przeglądarce, aby na to zezwolić; nic nie zostanie usunięte, dopóki tego nie zrobisz.
app-full-access-continue = Kontynuuj w przeglądarce
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] Opróżnić spam?
       *[trash] Opróżnić kosz?
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [one] Wszystko w folderze Spam zostanie trwale usunięte z serwera. Tego nie można cofnąć.
            [few] Wszystko w folderze Spam zostanie trwale usunięte z serwera, we wszystkich { $n } kontach. Tego nie można cofnąć.
            [many] Wszystko w folderze Spam zostanie trwale usunięte z serwera, we wszystkich { $n } kontach. Tego nie można cofnąć.
           *[other] Wszystko w folderze Spam zostanie trwale usunięte z serwera, we wszystkich { $n } kontach. Tego nie można cofnąć.
        }
       *[trash] { $n ->
            [one] Wszystko w koszu zostanie trwale usunięte z serwera. Tego nie można cofnąć.
            [few] Wszystko w koszu zostanie trwale usunięte z serwera, we wszystkich { $n } kontach. Tego nie można cofnąć.
            [many] Wszystko w koszu zostanie trwale usunięte z serwera, we wszystkich { $n } kontach. Tego nie można cofnąć.
           *[other] Wszystko w koszu zostanie trwale usunięte z serwera, we wszystkich { $n } kontach. Tego nie można cofnąć.
        }
    }
app-empty-bin = { $bin ->
        [spam] Opróżnij spam
       *[trash] Opróżnij kosz
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = Usunąć „{ $name }”?
app-delete-folder-body = To folder na serwerze tego konta: zostanie usunięty razem z pocztą, która w nim jest.
app-delete-label-body = Etykieta zostanie usunięta z Gmaila. Poczta, na której była, zostanie tam, gdzie jest.
app-delete-proton-label-body = Etykieta zostanie usunięta z Proton Maila. Poczta, na której była, zostanie tam, gdzie jest.
app-delete-proton-folder-body = Folder zostanie usunięty z Proton Maila. Poczta, która w nim jest, zostanie w „Wszystkich wiadomościach”.
app-delete-folder = Usuń folder
app-delete-label = Usuń etykietę
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [one] Zostanie usunięta z tego konta:
        [few] Mają ją { $n } konta. Wybierz, z których ją usunąć:
        [many] Ma ją { $n } kont. Wybierz, z których ją usunąć:
       *[other] Ma ją { $n } konta. Wybierz, z których ją usunąć:
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = Zaloguj się ponownie
app-status-sign-in = Zaloguj się
app-status-microsoft-ended = Microsoft zakończył logowanie tego konta. Nimbra otworzy Microsoft w przeglądarce, aby zalogować się ponownie.
app-status-waiting-microsoft = Oczekiwanie na Microsoft
app-status-waiting-google = Oczekiwanie na Google
app-status-finish-in-browser = Dokończ logowanie w przeglądarce, a potem wróć tutaj.
app-status-google-app-password = Google przestał przyjmować hasło aplikacji tego konta. Zaloguj się ponownie z nowym.
app-status-jmap-password = Serwer przestał przyjmować hasło tego konta. Zaloguj się ponownie albo użyj hasła aplikacji lub klucza API, jeśli serwer je tworzy.
app-status-jmap-token = Serwer przestał przyjmować token API tego konta. Zaloguj się ponownie z nowym.
app-status-own-servers = Serwer poczty przestał przyjmować hasło tego konta. Zaloguj się ponownie albo użyj hasła aplikacji, jeśli konto ma logowanie dwuetapowe.
app-status-connect = Połącz swoją skrzynkę
app-status-first-gmail = Dodaj Gmaila z hasłem aplikacji z Konta Google albo dowolny inny adres. Twoja poczta zostaje na tym { -device }, zaszyfrowana.
app-status-add-gmail = Dodaj Gmaila
app-status-google = Nimbra otworzy Google w przeglądarce, aby się zalogować. Może czytać i archiwizować twoją pocztę oraz wysyłać to, co napiszesz. Przed trwałym usunięciem poczty najpierw poprosi Google o twoją zgodę.
app-status-connect-gmail = Połącz Gmaila
app-status-failed = Coś poszło nie tak
app-status-try-again = Spróbuj ponownie
app-status-waiting-secrets = { $os ->
        [macos] Oczekiwanie na pęk kluczy
        [windows] Oczekiwanie na Menedżera poświadczeń
       *[linux] Oczekiwanie na bazę kluczy
    }
app-status-fetching = Pobieranie skrzynki odbiorczej
app-status-few-seconds = To potrwa kilka sekund.
app-welcome-private = Nimbra loguje się u twojego dostawcy. Twoja poczta zostaje na tym { -device }, zaszyfrowana.
app-status-other-address = Użyj innego adresu
app-google-before = Konto było już połączone przez Google?
app-use-google-sign-in = Użyj logowania Google
app-google-stuck = Strona Google się zacięła?
app-use-app-password = Użyj hasła aplikacji

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = Powiadomienia działają.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
        [one] Jeszcze { $n } nowa wiadomość
        [few] Jeszcze { $n } nowe wiadomości
        [many] Jeszcze { $n } nowych wiadomości
       *[other] Jeszcze { $n } nowej wiadomości
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = Jeszcze bez odpowiedzi
app-mailbox-back-from-snooze = Wraca po odłożeniu
app-mailbox-not-checked = { $n ->
        [one] Nie udało się sprawdzić { $n } konta; pokazano pozostałe.
        [few] Nie udało się sprawdzić { $n } kont; pokazano pozostałe.
        [many] Nie udało się sprawdzić { $n } kont; pokazano pozostałe.
       *[other] Nie udało się sprawdzić { $n } konta; pokazano pozostałe.
    }
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = Nie usunięto wersji roboczej: { $error }
app-mailbox-account-offline = To konto jest offline. Zmiana zostanie wprowadzona, gdy wróci.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = Dodaj konto, z którego wyślesz wiadomość, albo skopiuj raport.
app-diagnostics-composing = Dokończ lub zamknij wiadomość, którą piszesz, i spróbuj ponownie.
app-diagnostics-not-opened = Nie udało się otworzyć wiadomości. Skopiuj raport.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    Co się stało i w jakiej sytuacji?{"\u000A"}{"\u000A"}{"\u000A"}Raport diagnostyczny jest w załączniku. Nie zawiera poczty, adresów ani haseł.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = Podpowiada adresy, znajduje osoby w wyszukiwaniu i pokazuje ich zdjęcia na podstawie kontaktów na tym Macu. Nic nie jest nigdzie wysyłane.
app-contacts-restricted = Kontakty Apple nie są dostępne na tym Macu.
app-contacts-denied = Nimbra nie ma pozwolenia na odczyt kontaktów. Możesz na to zezwolić w Ustawieniach systemowych.
app-contacts-not-asked = Nimbra potrzebuje twojej zgody na odczyt kontaktów.
app-contacts-waiting = Oczekiwanie, aż macOS poprosi cię o dostęp.
app-contacts-not-read = Nie udało się odczytać kontaktów.
app-contacts-reading = Odczytywanie kontaktów.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] Brak kontaktów z adresem e-mail na tym Macu.
        [one] { $count } kontakt z adresem e-mail.
        [few] { $count } kontakty z adresem e-mail.
        [many] { $count } kontaktów z adresem e-mail.
       *[other] { $count } kontaktu z adresem e-mail.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = Zachowane od { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
        [one] Uzupełnianie: na razie { $count } wątek
        [few] Uzupełnianie: na razie { $count } wątki
        [many] Uzupełnianie: na razie { $count } wątków
       *[other] Uzupełnianie: na razie { $count } wątku
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
        [one] Pobieranie wiadomości: został { $count } wątek
        [few] Pobieranie wiadomości: zostały { $count } wątki
        [many] Pobieranie wiadomości: zostało { $count } wątków
       *[other] Pobieranie wiadomości: zostało { $count } wątku
    }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = Pobrane

## The loading screen, while the first load waits for the server.

app-loading-slow = Serwer poczty długo nie odpowiada: duża skrzynka za pierwszym razem może zająć kilka minut. Nimbra sama ponawia próby; nic nie musisz robić.
app-loading-rate-limited = Usługa poczty poprosiła Nimbrę, by na chwilę zwolniła. Nimbra sama ponawia próby; nic nie musisz robić.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit). { $account } is its address.
app-cooldown-card = Synchronizacja konta { $account } wstrzymana: osiągnięto limit usługi poczty
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = Ponowna próba za { $time }
# The same, once the wait is over and it is being checked.
app-cooldown-now = Ponawianie…
# The notification when that starts.
app-cooldown-title = Synchronizacja wstrzymana
app-cooldown-body = Konto { $account } osiągnęło limit swojej usługi poczty. Nimbra sama spróbuje ponownie za { $time }.
