# Labels and folders: making, editing, deleting, applying them, and blocking senders.

# Notices after deleting a label (or, on a server of its own, a folder).
labels-folder-deleted = Dosja u fshi.
labels-label-deleted = Etiketa u fshi.

# Deleting a label every account has: under each account, what deleting it there does.
labels-delete-folder-detail = Një dosje: fshihet edhe posta brenda saj.
labels-delete-label-detail = Posta ku ishte vendosur mbetet.

labels-need-connection = Etiketat kërkojnë një llogari të lidhur.
labels-one-account = Një etiketë i përket një llogarie: zgjidhni biseda nga një llogari për t’i etiketuar.
labels-leaving-offline = Zhvendosja te kutia hyrëse nga këtu kërkon lidhje.

## The sheet that makes or edits a label or folder

# Placeholders of its name field.
labels-folder-name = Emri i dosjes
labels-label-name = Emri i etiketës
# Its titles.
labels-edit-folder = Redakto dosjen
labels-edit-label = Redakto etiketën
labels-new-folder = Dosje e re
labels-new-label = Etiketë e re
# The line under the sheet's fields, saying where the label or folder is made or changed.
labels-sheet-rename-every = Riemërtohet në çdo llogari që e ka, edhe në serverët e tyre të postës. Etiketat brenda saj zhvendosen bashkë me të.
labels-sheet-new-every = Krijohet në çdo llogari që nuk e ka ende: në serverët e tyre të postës dhe në Gmail.
labels-sheet-rename-folder = Riemërtohet dhe zhvendoset edhe në serverin tuaj të postës. Dosjet brenda saj zhvendosen bashkë me të.
labels-sheet-rename-server = Riemërtohet dhe zhvendoset edhe në serverin tuaj të postës. Etiketat brenda saj zhvendosen bashkë me të.
labels-sheet-new-jmap = Etiketat ruhen në serverin tuaj të postës: krijohet edhe atje.
labels-sheet-new-server = Krijohet edhe në serverin tuaj të postës.
labels-sheet-rename-gmail = Ndryshohet edhe në Gmail. Etiketat brenda saj zhvendosen bashkë me të.
labels-sheet-new-gmail-apply = Shtohet në këtë bisedë dhe në listën e etiketave të Gmail.
labels-sheet-new-gmail = Shtohet në listën e etiketave të Gmail.
labels-cancel = Anulo
labels-save = Ruaj
labels-create = Krijo
# The sheet's fields: which account it is made in, its color, and the label it goes inside.
labels-account = Llogaria
labels-all-accounts = Të gjitha llogaritë
labels-color = Ngjyra
labels-color-kept-here = Ngjyra e saj ruhet në këtë kompjuter.
labels-color-kept-partly = Gmail e ruan ngjyrën e saj; llogaritë e tjera e ruajnë në këtë kompjuter.
labels-nest-under = Vendos brenda
labels-no-parent-folder = Pa dosje mëmë
labels-no-parent-label = Pa etiketë mëmë
labels-proton-folders = Dosjet
labels-proton-labels = Etiketat

## Notices after making or applying a label. { $name } is the label's name.

labels-created = U krijua “{ $name }”.
labels-labelled = U etiketua “{ $name }”.
labels-every-account-has = Çdo llogari e ka tashmë “{ $name }”.
labels-created-everywhere = U krijua “{ $name }” në çdo llogari.
# { $refused } lists the accounts that refused it, each "address: the server's error".
labels-not-created = “{ $name }” nuk u krijua. { $refused }
labels-created-not-everywhere = U krijua “{ $name }”, por jo në { $refused }

## Blocking senders. { $name } is the sender's name or address.

labels-block-one-sender = Bllokoni një dërgues njëherësh.
labels-block-open-first = Hapni bisedën për të bllokuar dërguesin e saj.
labels-unblock-offline = Zhbllokimi kërkon lidhje.
labels-unblocked = U zhbllokua { $name }
labels-blocked = U bllokua { $name }
# The Undo pill after moving a conversation out of Blocked, which unblocks its sender too.
labels-moved-unblocked = U zhvendos te kutia hyrëse. Dërguesi u zhbllokua.
