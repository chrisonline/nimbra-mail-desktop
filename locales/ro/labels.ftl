# Labels and folders: making, editing, deleting, applying them, and blocking senders.

# Notices after deleting a label (or, on a server of its own, a folder).
labels-folder-deleted = Dosar șters.
labels-label-deleted = Etichetă ștearsă.

# Deleting a label every account has: under each account, what deleting it there does.
labels-delete-folder-detail = Un dosar: se șterg și mesajele din el.
labels-delete-label-detail = Mesajele care o aveau rămân.

labels-need-connection = Etichetele necesită un cont conectat.
labels-one-account = O etichetă aparține unui singur cont: alegeți conversații dintr-un singur cont pentru a le eticheta.
labels-leaving-offline = Mutarea în Inbox de aici necesită o conexiune.

## The sheet that makes or edits a label or folder

# Placeholders of its name field.
labels-folder-name = Numele dosarului
labels-label-name = Numele etichetei
# Its titles.
labels-edit-folder = Editează dosarul
labels-edit-label = Editează eticheta
labels-new-folder = Dosar nou
labels-new-label = Etichetă nouă
# The line under the sheet's fields, saying where the label or folder is made or changed.
labels-sheet-rename-every = Redenumită în fiecare cont care o are, inclusiv pe serverele lor de e-mail. Etichetele din interior se mută odată cu ea.
labels-sheet-new-every = Creată în fiecare cont care nu o are încă: pe serverele lor de e-mail și în Gmail.
labels-sheet-rename-folder = Redenumit și mutat și pe serverul de e-mail. Dosarele din interior se mută odată cu el.
labels-sheet-rename-server = Redenumită și mutată și pe serverul de e-mail. Etichetele din interior se mută odată cu ea.
labels-sheet-new-jmap = Etichetele sunt păstrate pe serverul de e-mail: este creată și acolo.
labels-sheet-new-server = Este creată și pe serverul de e-mail.
labels-sheet-rename-gmail = Modificată și în Gmail. Etichetele din interior se mută odată cu ea.
labels-sheet-new-gmail-apply = Se adaugă la această conversație și la lista de etichete din Gmail.
labels-sheet-new-gmail = Se adaugă la lista de etichete din Gmail.
labels-cancel = Anulează
labels-save = Salvează
labels-create = Creează
# The sheet's fields: which account it is made in, its color, and the label it goes inside.
labels-account = Cont
labels-all-accounts = Toate conturile
labels-color = Culoare
labels-color-kept-here = Culoarea este păstrată pe acest computer.
labels-color-kept-partly = Gmail păstrează culoarea; celelalte conturi o păstrează pe acest computer.
labels-nest-under = Plasează în
labels-no-parent-folder = Fără dosar părinte
labels-no-parent-label = Fără etichetă părinte
labels-proton-folders = Dosare
labels-proton-labels = Etichete

## Notices after making or applying a label. { $name } is the label's name.

labels-created = „{ $name }” a fost creată.
labels-labelled = Etichetat cu „{ $name }”.
labels-every-account-has = Toate conturile au deja „{ $name }”.
labels-created-everywhere = „{ $name }” a fost creată în toate conturile.
# { $refused } lists the accounts that refused it, each "address: the server's error".
labels-not-created = „{ $name }” nu a fost creată. { $refused }
labels-created-not-everywhere = „{ $name }” a fost creată, dar nu în { $refused }

## Blocking senders. { $name } is the sender's name or address.

labels-block-one-sender = Blocați câte un expeditor pe rând.
labels-block-open-first = Deschideți conversația pentru a-i bloca expeditorul.
labels-unblock-offline = Deblocarea necesită o conexiune.
labels-unblocked = Deblocat: { $name }
labels-blocked = Blocat: { $name }
# The Undo pill after moving a conversation out of Blocked, which unblocks its sender too.
labels-moved-unblocked = Mutată în Inbox. Expeditor deblocat.
