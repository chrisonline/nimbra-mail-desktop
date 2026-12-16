# Labels and folders: making, editing, deleting, applying them, and blocking senders.

# Notices after deleting a label (or, on a server of its own, a folder).
labels-folder-deleted = Mappa törölve.
labels-label-deleted = Címke törölve.

# Deleting a label every account has: under each account, what deleting it there does.
labels-delete-folder-detail = Mappa: a benne lévő levelek is törlődnek.
labels-delete-label-detail = A levelek, amelyeken rajta volt, megmaradnak.

labels-need-connection = A címkékhez csatlakoztatott fiók kell.
labels-one-account = Egy címke egy fiókhoz tartozik: a címkézéshez egy fiók beszélgetéseit válassza ki.
labels-leaving-offline = Innen a Bejövőbe helyezéshez kapcsolat kell.

## The sheet that makes or edits a label or folder

# Placeholders of its name field.
labels-folder-name = Mappa neve
labels-label-name = Címke neve
# Its titles.
labels-edit-folder = Mappa szerkesztése
labels-edit-label = Címke szerkesztése
labels-new-folder = Új mappa
labels-new-label = Új címke
# The line under the sheet's fields, saying where the label or folder is made or changed.
labels-sheet-rename-every = Átnevezve minden fiókban, amelyikben megvan, a levelezőszervereiken is. A benne lévő címkék vele együtt mozognak.
labels-sheet-new-every = Létrejön minden fiókban, amelyikben még nincs meg: a levelezőszervereiken és a Gmailben.
labels-sheet-rename-folder = A levelezőszerveren is átnevezve és áthelyezve. A benne lévő mappák vele együtt mozognak.
labels-sheet-rename-server = A levelezőszerveren is átnevezve és áthelyezve. A benne lévő címkék vele együtt mozognak.
labels-sheet-new-jmap = A címkék a levelezőszerveren vannak tárolva: ott is létrejön.
labels-sheet-new-server = A levelezőszerveren is létrejön.
labels-sheet-rename-gmail = A Gmailben is módosul. A benne lévő címkék vele együtt mozognak.
labels-sheet-new-gmail-apply = Rákerül erre a beszélgetésre, és bekerül a Gmail címkelistájába.
labels-sheet-new-gmail = Bekerül a Gmail címkelistájába.
labels-cancel = Mégsem
labels-save = Mentés
labels-create = Létrehozás
# The sheet's fields: which account it is made in, its color, and the label it goes inside.
labels-account = Fiók
labels-all-accounts = Összes fiók
labels-color = Szín
labels-color-kept-here = A színe ezen a számítógépen van tárolva.
labels-color-kept-partly = A színét a Gmail tárolja; a többi fiók ezen a számítógépen tárolja.
labels-nest-under = Szülő
labels-no-parent-folder = Nincs szülőmappa
labels-no-parent-label = Nincs szülőcímke
labels-proton-folders = Mappák
labels-proton-labels = Címkék

## Notices after making or applying a label. { $name } is the label's name.

labels-created = Létrehozva: „{ $name }”.
labels-labelled = Címkézve: „{ $name }”.
labels-every-account-has = Már minden fiókban megvan: „{ $name }”.
labels-created-everywhere = Létrehozva minden fiókban: „{ $name }”.
# { $refused } lists the accounts that refused it, each "address: the server's error".
labels-not-created = Nem jött létre: „{ $name }”. { $refused }
labels-created-not-everywhere = Létrehozva: „{ $name }”, de itt nem: { $refused }

## Blocking senders. { $name } is the sender's name or address.

labels-block-one-sender = Egyszerre egy feladót tiltson le.
labels-block-open-first = A feladó letiltásához nyissa meg a beszélgetést.
labels-unblock-offline = A tiltás feloldásához kapcsolat kell.
labels-unblocked = Tiltás feloldva: { $name }
labels-blocked = Letiltva: { $name }
# The Undo pill after moving a conversation out of Blocked, which unblocks its sender too.
labels-moved-unblocked = A Bejövőbe helyezve. Feladó tiltása feloldva.
