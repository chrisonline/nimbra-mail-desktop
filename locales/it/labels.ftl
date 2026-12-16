# Labels and folders: making, editing, deleting, applying them, and blocking senders.

# Notices after deleting a label (or, on a server of its own, a folder).
labels-folder-deleted = Cartella eliminata.
labels-label-deleted = Etichetta eliminata.

# Deleting a label every account has: under each account, what deleting it there does.
labels-delete-folder-detail = Una cartella: viene eliminata anche la posta che contiene.
labels-delete-label-detail = La posta a cui era applicata resta.

labels-need-connection = Le etichette richiedono un account connesso.
labels-one-account = Un’etichetta appartiene a un solo account: scegli conversazioni di un solo account per etichettarle.
labels-leaving-offline = Per spostare in Posta in arrivo da qui serve una connessione.

## The sheet that makes or edits a label or folder

# Placeholders of its name field.
labels-folder-name = Nome cartella
labels-label-name = Nome etichetta
# Its titles.
labels-edit-folder = Modifica cartella
labels-edit-label = Modifica etichetta
labels-new-folder = Nuova cartella
labels-new-label = Nuova etichetta
# The line under the sheet's fields, saying where the label or folder is made or changed.
labels-sheet-rename-every = Rinominata in ogni account che la ha, anche sui loro server di posta. Le etichette al suo interno si spostano con lei.
labels-sheet-new-every = Creata in ogni account che non la ha ancora: sui loro server di posta e in Gmail.
labels-sheet-rename-folder = Rinominata e spostata anche sul tuo server di posta. Le cartelle al suo interno si spostano con lei.
labels-sheet-rename-server = Rinominata e spostata anche sul tuo server di posta. Le etichette al suo interno si spostano con lei.
labels-sheet-new-jmap = Le etichette sono salvate sul tuo server di posta: viene creata anche lì.
labels-sheet-new-server = Viene creata anche sul tuo server di posta.
labels-sheet-rename-gmail = Cambiata anche in Gmail. Le etichette al suo interno si spostano con lei.
labels-sheet-new-gmail-apply = Viene aggiunta a questa conversazione e all’elenco etichette di Gmail.
labels-sheet-new-gmail = Viene aggiunta all’elenco etichette di Gmail.
labels-cancel = Annulla
labels-save = Salva
labels-create = Crea
# The sheet's fields: which account it is made in, its color, and the label it goes inside.
labels-account = Account
labels-all-accounts = Tutti gli account
labels-color = Colore
labels-color-kept-here = Il colore è salvato su questo computer.
labels-color-kept-partly = Gmail salva il colore; gli altri account lo salvano su questo computer.
labels-nest-under = Nidifica in
labels-no-parent-folder = Nessuna cartella principale
labels-no-parent-label = Nessuna etichetta principale
labels-proton-folders = Cartelle
labels-proton-labels = Etichette

## Notices after making or applying a label. { $name } is the label's name.

labels-created = «{ $name }» creata.
labels-labelled = Etichetta «{ $name }» applicata.
labels-every-account-has = Ogni account ha già «{ $name }».
labels-created-everywhere = «{ $name }» creata in ogni account.
# { $refused } lists the accounts that refused it, each "address: the server's error".
labels-not-created = «{ $name }» non è stata creata. { $refused }
labels-created-not-everywhere = «{ $name }» creata, ma non in { $refused }

## Blocking senders. { $name } is the sender's name or address.

labels-block-one-sender = Blocca un mittente alla volta.
labels-block-open-first = Apri la conversazione per bloccarne il mittente.
labels-unblock-offline = Per sbloccare serve una connessione.
labels-unblocked = { $name } sbloccato
labels-blocked = { $name } bloccato
# The Undo pill after moving a conversation out of Blocked, which unblocks its sender too.
labels-moved-unblocked = Spostata in Posta in arrivo. Mittente sbloccato.
