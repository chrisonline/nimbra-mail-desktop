# Labels and folders: making, editing, deleting, applying them, and blocking senders.

# Notices after deleting a label (or, on a server of its own, a folder).
labels-folder-deleted = Složka smazána.
labels-label-deleted = Štítek smazán.

# Deleting a label every account has: under each account, what deleting it there does.
labels-delete-folder-detail = Složka: smaže se i pošta v ní.
labels-delete-label-detail = Pošta, která ho měla, zůstane.

labels-need-connection = Štítky vyžadují připojený účet.
labels-one-account = Štítek patří k jednomu účtu: pro označení vyber konverzace z jednoho účtu.
labels-leaving-offline = Přesun do doručené pošty odtud vyžaduje připojení.

## The sheet that makes or edits a label or folder

# Placeholders of its name field.
labels-folder-name = Název složky
labels-label-name = Název štítku
# Its titles.
labels-edit-folder = Upravit složku
labels-edit-label = Upravit štítek
labels-new-folder = Nová složka
labels-new-label = Nový štítek
# The line under the sheet's fields, saying where the label or folder is made or changed.
labels-sheet-rename-every = Přejmenuje se ve všech účtech, které ho mají, i na jejich poštovních serverech. Vnořené štítky se přesunou s ním.
labels-sheet-new-every = Vytvoří se ve všech účtech, které ho ještě nemají: na jejich poštovních serverech i v Gmailu.
labels-sheet-rename-folder = Přejmenuje a přesune se i na tvém poštovním serveru. Vnořené složky se přesunou s ní.
labels-sheet-rename-server = Přejmenuje a přesune se i na tvém poštovním serveru. Vnořené štítky se přesunou s ním.
labels-sheet-new-jmap = Štítky se ukládají na tvém poštovním serveru: vytvoří se i tam.
labels-sheet-new-server = Vytvoří se i na tvém poštovním serveru.
labels-sheet-rename-gmail = Změní se i v Gmailu. Vnořené štítky se přesunou s ním.
labels-sheet-new-gmail-apply = Přidá se k této konverzaci a do seznamu štítků v Gmailu.
labels-sheet-new-gmail = Přidá se do seznamu štítků v Gmailu.
labels-cancel = Zrušit
labels-save = Uložit
labels-create = Vytvořit
# The sheet's fields: which account it is made in, its color, and the label it goes inside.
labels-account = Účet
labels-all-accounts = Všechny účty
labels-color = Barva
labels-color-kept-here = Jeho barva se ukládá na tomto počítači.
labels-color-kept-partly = Gmail si barvu ukládá sám; ostatní účty ji ukládají na tomto počítači.
labels-nest-under = Vnořit pod
labels-no-parent-folder = Bez nadřazené složky
labels-no-parent-label = Bez nadřazeného štítku
labels-proton-folders = Složky
labels-proton-labels = Štítky

## Notices after making or applying a label. { $name } is the label's name.

labels-created = Vytvořeno: „{ $name }“.
labels-labelled = Označeno štítkem „{ $name }“.
labels-every-account-has = Všechny účty už „{ $name }“ mají.
labels-created-everywhere = „{ $name }“ vytvořeno ve všech účtech.
# { $refused } lists the accounts that refused it, each "address: the server's error".
labels-not-created = „{ $name }“ se nevytvořilo. { $refused }
labels-created-not-everywhere = „{ $name }“ vytvořeno, ale ne v: { $refused }

## Blocking senders. { $name } is the sender's name or address.

labels-block-one-sender = Blokuj vždy jen jednoho odesílatele.
labels-block-open-first = Otevři konverzaci a zablokuj jejího odesílatele.
labels-unblock-offline = Odblokování vyžaduje připojení.
labels-unblocked = Odblokováno: { $name }
labels-blocked = Zablokováno: { $name }
# The Undo pill after moving a conversation out of Blocked, which unblocks its sender too.
labels-moved-unblocked = Přesunuto do doručené pošty. Odesílatel odblokován.
