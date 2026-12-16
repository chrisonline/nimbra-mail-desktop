# Labels and folders: making, editing, deleting, applying them, and blocking senders.

# Notices after deleting a label (or, on a server of its own, a folder).
labels-folder-deleted = Mappen er slettet.
labels-label-deleted = Etiketten er slettet.

# Deleting a label every account has: under each account, what deleting it there does.
labels-delete-folder-detail = En mappe: e-posten i den slettes også.
labels-delete-label-detail = E-posten den var på, blir værende.

labels-need-connection = Etiketter krever en tilkoblet konto.
labels-one-account = En etikett hører til én konto: velg samtaler fra én konto for å merke dem.
labels-leaving-offline = Å flytte til innboksen herfra krever tilkobling.

## The sheet that makes or edits a label or folder

# Placeholders of its name field.
labels-folder-name = Mappenavn
labels-label-name = Etikettnavn
# Its titles.
labels-edit-folder = Rediger mappe
labels-edit-label = Rediger etikett
labels-new-folder = Ny mappe
labels-new-label = Ny etikett
# The line under the sheet's fields, saying where the label or folder is made or changed.
labels-sheet-rename-every = Får nytt navn i alle kontoer som har den, også på e-posttjenerne deres. Etikettene i den flyttes med.
labels-sheet-new-every = Opprettes i alle kontoer som ikke har den ennå: på e-posttjenerne deres og i Gmail.
labels-sheet-rename-folder = Får nytt navn og flyttes også på e-posttjeneren din. Mappene i den flyttes med.
labels-sheet-rename-server = Får nytt navn og flyttes også på e-posttjeneren din. Etikettene i den flyttes med.
labels-sheet-new-jmap = Etiketter lagres på e-posttjeneren din: den opprettes der også.
labels-sheet-new-server = Den opprettes også på e-posttjeneren din.
labels-sheet-rename-gmail = Endres også i Gmail. Etikettene i den flyttes med.
labels-sheet-new-gmail-apply = Den legges til denne samtalen og i etikettlisten i Gmail.
labels-sheet-new-gmail = Den legges til i etikettlisten i Gmail.
labels-cancel = Avbryt
labels-save = Lagre
labels-create = Opprett
# The sheet's fields: which account it is made in, its color, and the label it goes inside.
labels-account = Konto
labels-all-accounts = Alle kontoer
labels-color = Farge
labels-color-kept-here = Fargen lagres på denne datamaskinen.
labels-color-kept-partly = Gmail lagrer fargen; de andre kontoene lagrer den på denne datamaskinen.
labels-nest-under = Plasser under
labels-no-parent-folder = Ingen overordnet mappe
labels-no-parent-label = Ingen overordnet etikett
labels-proton-folders = Mapper
labels-proton-labels = Etiketter

## Notices after making or applying a label. { $name } is the label's name.

labels-created = Opprettet «{ $name }».
labels-labelled = Merket med «{ $name }».
labels-every-account-has = Alle kontoer har «{ $name }» allerede.
labels-created-everywhere = Opprettet «{ $name }» i alle kontoer.
# { $refused } lists the accounts that refused it, each "address: the server's error".
labels-not-created = «{ $name }» ble ikke opprettet. { $refused }
labels-created-not-everywhere = Opprettet «{ $name }», men ikke i { $refused }

## Blocking senders. { $name } is the sender's name or address.

labels-block-one-sender = Blokker én avsender om gangen.
labels-block-open-first = Åpne samtalen for å blokkere avsenderen.
labels-unblock-offline = Å oppheve blokkering krever tilkobling.
labels-unblocked = Opphevet blokkering av { $name }
labels-blocked = Blokkerte { $name }
# The Undo pill after moving a conversation out of Blocked, which unblocks its sender too.
labels-moved-unblocked = Flyttet til innboksen. Avsenderen er ikke lenger blokkert.
