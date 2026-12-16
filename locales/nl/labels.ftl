# Labels and folders: making, editing, deleting, applying them, and blocking senders.

# Notices after deleting a label (or, on a server of its own, a folder).
labels-folder-deleted = Map verwijderd.
labels-label-deleted = Label verwijderd.

# Deleting a label every account has: under each account, what deleting it there does.
labels-delete-folder-detail = Een map: de e-mail erin wordt ook verwijderd.
labels-delete-label-detail = De e-mail met dit label blijft staan.

labels-need-connection = Labels hebben een verbonden account nodig.
labels-one-account = Een label hoort bij één account: kies gesprekken uit één account om ze te labelen.
labels-leaving-offline = Vanaf hier naar de inbox verplaatsen vraagt om een verbinding.

## The sheet that makes or edits a label or folder

# Placeholders of its name field.
labels-folder-name = Mapnaam
labels-label-name = Labelnaam
# Its titles.
labels-edit-folder = Wijzig map
labels-edit-label = Wijzig label
labels-new-folder = Nieuwe map
labels-new-label = Nieuw label
# The line under the sheet's fields, saying where the label or folder is made or changed.
labels-sheet-rename-every = Hernoemd in elk account dat het heeft, ook op hun mailservers. De labels erin gaan mee.
labels-sheet-new-every = Aangemaakt in elk account dat het nog niet heeft: op hun mailservers en in Gmail.
labels-sheet-rename-folder = Ook hernoemd en verplaatst op je mailserver. De mappen erin gaan mee.
labels-sheet-rename-server = Ook hernoemd en verplaatst op je mailserver. De labels erin gaan mee.
labels-sheet-new-jmap = Labels staan op je mailserver: het wordt daar ook aangemaakt.
labels-sheet-new-server = Het wordt ook op je mailserver aangemaakt.
labels-sheet-rename-gmail = Ook gewijzigd in Gmail. De labels erin gaan mee.
labels-sheet-new-gmail-apply = Het wordt aan dit gesprek en aan de labellijst van Gmail toegevoegd.
labels-sheet-new-gmail = Het wordt aan de labellijst van Gmail toegevoegd.
labels-cancel = Annuleer
labels-save = Bewaar
labels-create = Maak aan
# The sheet's fields: which account it is made in, its color, and the label it goes inside.
labels-account = Account
labels-all-accounts = Alle accounts
labels-color = Kleur
labels-color-kept-here = De kleur wordt op deze computer bewaard.
labels-color-kept-partly = Gmail bewaart de kleur; de andere accounts bewaren die op deze computer.
labels-nest-under = Plaats onder
labels-no-parent-folder = Geen bovenliggende map
labels-no-parent-label = Geen bovenliggend label
labels-proton-folders = Mappen
labels-proton-labels = Labels

## Notices after making or applying a label. { $name } is the label's name.

labels-created = “{ $name }” aangemaakt.
labels-labelled = Gelabeld met “{ $name }”.
labels-every-account-has = Elk account heeft “{ $name }” al.
labels-created-everywhere = “{ $name }” aangemaakt in elk account.
# { $refused } lists the accounts that refused it, each "address: the server's error".
labels-not-created = “{ $name }” is niet aangemaakt. { $refused }
labels-created-not-everywhere = “{ $name }” aangemaakt, maar niet in { $refused }

## Blocking senders. { $name } is the sender's name or address.

labels-block-one-sender = Blokkeer één afzender tegelijk.
labels-block-open-first = Open het gesprek om de afzender te blokkeren.
labels-unblock-offline = Deblokkeren vraagt om een verbinding.
labels-unblocked = { $name } gedeblokkeerd
labels-blocked = { $name } geblokkeerd
# The Undo pill after moving a conversation out of Blocked, which unblocks its sender too.
labels-moved-unblocked = Naar inbox verplaatst. Afzender gedeblokkeerd.
