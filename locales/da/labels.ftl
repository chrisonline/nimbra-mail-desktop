# Labels and folders: making, editing, deleting, applying them, and blocking senders.

# Notices after deleting a label (or, on a server of its own, a folder).
labels-folder-deleted = Mappen er slettet.
labels-label-deleted = Etiketten er slettet.

# Deleting a label every account has: under each account, what deleting it there does.
labels-delete-folder-detail = En mappe: mailen i den slettes også.
labels-delete-label-detail = Mailen, den sad på, bliver.

labels-need-connection = Etiketter kræver en forbundet konto.
labels-one-account = En etiket hører til én konto: vælg samtaler fra én konto for at give dem en etiket.
labels-leaving-offline = Det kræver forbindelse at flytte til indbakken herfra.

## The sheet that makes or edits a label or folder

# Placeholders of its name field.
labels-folder-name = Mappenavn
labels-label-name = Etiketnavn
# Its titles.
labels-edit-folder = Rediger mappe
labels-edit-label = Rediger etiket
labels-new-folder = Ny mappe
labels-new-label = Ny etiket
# The line under the sheet's fields, saying where the label or folder is made or changed.
labels-sheet-rename-every = Omdøbes i alle konti, der har den, også på deres mailservere. Etiketterne i den flytter med.
labels-sheet-new-every = Oprettes i alle konti, der ikke har den endnu: på deres mailservere og i Gmail.
labels-sheet-rename-folder = Omdøbes og flyttes også på din mailserver. Mapperne i den flytter med.
labels-sheet-rename-server = Omdøbes og flyttes også på din mailserver. Etiketterne i den flytter med.
labels-sheet-new-jmap = Etiketter gemmes på din mailserver: den oprettes også der.
labels-sheet-new-server = Den oprettes også på din mailserver.
labels-sheet-rename-gmail = Ændres også i Gmail. Etiketterne i den flytter med.
labels-sheet-new-gmail-apply = Den føjes til denne samtale og til Gmails liste over etiketter.
labels-sheet-new-gmail = Den føjes til Gmails liste over etiketter.
labels-cancel = Annuller
labels-save = Gem
labels-create = Opret
# The sheet's fields: which account it is made in, its color, and the label it goes inside.
labels-account = Konto
labels-all-accounts = Alle konti
labels-color = Farve
labels-color-kept-here = Dens farve gemmes på denne computer.
labels-color-kept-partly = Gmail gemmer dens farve; de andre konti gemmer den på denne computer.
labels-nest-under = Placer under
labels-no-parent-folder = Ingen overordnet mappe
labels-no-parent-label = Ingen overordnet etiket
labels-proton-folders = Mapper
labels-proton-labels = Etiketter

## Notices after making or applying a label. { $name } is the label's name.

labels-created = “{ $name }” er oprettet.
labels-labelled = Etiketten “{ $name }” er tilføjet.
labels-every-account-has = Alle konti har allerede “{ $name }”.
labels-created-everywhere = “{ $name }” er oprettet i alle konti.
# { $refused } lists the accounts that refused it, each "address: the server's error".
labels-not-created = “{ $name }” blev ikke oprettet. { $refused }
labels-created-not-everywhere = “{ $name }” er oprettet, men ikke i { $refused }

## Blocking senders. { $name } is the sender's name or address.

labels-block-one-sender = Bloker én afsender ad gangen.
labels-block-open-first = Åbn samtalen for at blokere dens afsender.
labels-unblock-offline = Det kræver forbindelse at fjerne en blokering.
labels-unblocked = Blokering af { $name } er fjernet
labels-blocked = { $name } er blokeret
# The Undo pill after moving a conversation out of Blocked, which unblocks its sender too.
labels-moved-unblocked = Flyttet til indbakke. Blokering af afsender fjernet.
