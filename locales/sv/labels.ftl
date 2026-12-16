# Labels and folders: making, editing, deleting, applying them, and blocking senders.

# Notices after deleting a label (or, on a server of its own, a folder).
labels-folder-deleted = Mappen har raderats.
labels-label-deleted = Etiketten har raderats.

# Deleting a label every account has: under each account, what deleting it there does.
labels-delete-folder-detail = En mapp: e-posten i den raderas också.
labels-delete-label-detail = E-posten som hade den ligger kvar.

labels-need-connection = Etiketter kräver ett anslutet konto.
labels-one-account = En etikett hör till ett konto: välj konversationer från ett konto för att etikettera dem.
labels-leaving-offline = Att flytta till inkorgen härifrån kräver en anslutning.

## The sheet that makes or edits a label or folder

# Placeholders of its name field.
labels-folder-name = Mappnamn
labels-label-name = Etikettnamn
# Its titles.
labels-edit-folder = Redigera mapp
labels-edit-label = Redigera etikett
labels-new-folder = Ny mapp
labels-new-label = Ny etikett
# The line under the sheet's fields, saying where the label or folder is made or changed.
labels-sheet-rename-every = Byter namn i alla konton som har den, även på deras e-postservrar. Etiketterna i den flyttas med.
labels-sheet-new-every = Skapas i alla konton som inte har den än: på deras e-postservrar och i Gmail.
labels-sheet-rename-folder = Byter namn och flyttas även på din e-postserver. Mapparna i den flyttas med.
labels-sheet-rename-server = Byter namn och flyttas även på din e-postserver. Etiketterna i den flyttas med.
labels-sheet-new-jmap = Etiketter sparas på din e-postserver: den skapas där också.
labels-sheet-new-server = Den skapas även på din e-postserver.
labels-sheet-rename-gmail = Ändras även i Gmail. Etiketterna i den flyttas med.
labels-sheet-new-gmail-apply = Den läggs till på konversationen och i Gmails etikettlista.
labels-sheet-new-gmail = Den läggs till i Gmails etikettlista.
labels-cancel = Avbryt
labels-save = Spara
labels-create = Skapa
# The sheet's fields: which account it is made in, its color, and the label it goes inside.
labels-account = Konto
labels-all-accounts = Alla konton
labels-color = Färg
labels-color-kept-here = Färgen sparas på den här datorn.
labels-color-kept-partly = Gmail sparar färgen; de andra kontona sparar den på den här datorn.
labels-nest-under = Placera under
labels-no-parent-folder = Ingen överordnad mapp
labels-no-parent-label = Ingen överordnad etikett
labels-proton-folders = Mappar
labels-proton-labels = Etiketter

## Notices after making or applying a label. { $name } is the label's name.

labels-created = Skapade ”{ $name }”.
labels-labelled = Etiketterad ”{ $name }”.
labels-every-account-has = Alla konton har redan ”{ $name }”.
labels-created-everywhere = Skapade ”{ $name }” i alla konton.
# { $refused } lists the accounts that refused it, each "address: the server's error".
labels-not-created = ”{ $name }” skapades inte. { $refused }
labels-created-not-everywhere = Skapade ”{ $name }”, men inte i { $refused }

## Blocking senders. { $name } is the sender's name or address.

labels-block-one-sender = Blockera en avsändare i taget.
labels-block-open-first = Öppna konversationen för att blockera avsändaren.
labels-unblock-offline = Att avblockera kräver en anslutning.
labels-unblocked = Avblockerade { $name }
labels-blocked = Blockerade { $name }
# The Undo pill after moving a conversation out of Blocked, which unblocks its sender too.
labels-moved-unblocked = Flyttad till inkorgen. Avsändaren avblockerad.
