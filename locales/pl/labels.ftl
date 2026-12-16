# Labels and folders: making, editing, deleting, applying them, and blocking senders.

# Notices after deleting a label (or, on a server of its own, a folder).
labels-folder-deleted = Folder usunięty.
labels-label-deleted = Etykieta usunięta.

# Deleting a label every account has: under each account, what deleting it there does.
labels-delete-folder-detail = Folder: poczta w nim też zostanie usunięta.
labels-delete-label-detail = Poczta, na której była, zostaje.

labels-need-connection = Etykiety wymagają połączonego konta.
labels-one-account = Etykieta należy do jednego konta: wybierz wątki z jednego konta, aby je oznaczyć.
labels-leaving-offline = Przeniesienie stąd do Odebranych wymaga połączenia.

## The sheet that makes or edits a label or folder

# Placeholders of its name field.
labels-folder-name = Nazwa folderu
labels-label-name = Nazwa etykiety
# Its titles.
labels-edit-folder = Edytuj folder
labels-edit-label = Edytuj etykietę
labels-new-folder = Nowy folder
labels-new-label = Nowa etykieta
# The line under the sheet's fields, saying where the label or folder is made or changed.
labels-sheet-rename-every = Nazwa zmieni się w każdym koncie, które ją ma, także na serwerach poczty. Etykiety w środku przeniosą się razem z nią.
labels-sheet-new-every = Zostanie utworzona w każdym koncie, które jeszcze jej nie ma: na serwerach poczty i w Gmailu.
labels-sheet-rename-folder = Nazwa i położenie zmienią się także na twoim serwerze poczty. Foldery w środku przeniosą się razem z nim.
labels-sheet-rename-server = Nazwa i położenie zmienią się także na twoim serwerze poczty. Etykiety w środku przeniosą się razem z nią.
labels-sheet-new-jmap = Etykiety są przechowywane na twoim serwerze poczty: tam też zostanie utworzona.
labels-sheet-new-server = Zostanie utworzona także na twoim serwerze poczty.
labels-sheet-rename-gmail = Zmieni się także w Gmailu. Etykiety w środku przeniosą się razem z nią.
labels-sheet-new-gmail-apply = Zostanie dodana do tego wątku i do listy etykiet Gmaila.
labels-sheet-new-gmail = Zostanie dodana do listy etykiet Gmaila.
labels-cancel = Anuluj
labels-save = Zapisz
labels-create = Utwórz
# The sheet's fields: which account it is made in, its color, and the label it goes inside.
labels-account = Konto
labels-all-accounts = Wszystkie konta
labels-color = Kolor
labels-color-kept-here = Jej kolor jest zapisany na tym komputerze.
labels-color-kept-partly = Gmail przechowuje jej kolor; pozostałe konta zapisują go na tym komputerze.
labels-nest-under = Umieść w
labels-no-parent-folder = Brak folderu nadrzędnego
labels-no-parent-label = Brak etykiety nadrzędnej
labels-proton-folders = Foldery
labels-proton-labels = Etykiety

## Notices after making or applying a label. { $name } is the label's name.

labels-created = Utworzono „{ $name }”.
labels-labelled = Oznaczono etykietą „{ $name }”.
labels-every-account-has = Każde konto ma już „{ $name }”.
labels-created-everywhere = Utworzono „{ $name }” we wszystkich kontach.
# { $refused } lists the accounts that refused it, each "address: the server's error".
labels-not-created = Nie utworzono „{ $name }”. { $refused }
labels-created-not-everywhere = Utworzono „{ $name }”, ale nie w: { $refused }

## Blocking senders. { $name } is the sender's name or address.

labels-block-one-sender = Blokuj jednego nadawcę naraz.
labels-block-open-first = Otwórz wątek, aby zablokować jego nadawcę.
labels-unblock-offline = Odblokowanie wymaga połączenia.
labels-unblocked = Odblokowano: { $name }
labels-blocked = Zablokowano: { $name }
# The Undo pill after moving a conversation out of Blocked, which unblocks its sender too.
labels-moved-unblocked = Przeniesiono do Odebranych. Nadawca odblokowany.
