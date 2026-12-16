# Labels and folders: making, editing, deleting, applying them, and blocking senders.

# Notices after deleting a label (or, on a server of its own, a folder).
labels-folder-deleted = Dossier supprimé.
labels-label-deleted = Libellé supprimé.

# Deleting a label every account has: under each account, what deleting it there does.
labels-delete-folder-detail = Un dossier : le courrier qu’il contient est aussi supprimé.
labels-delete-label-detail = Le courrier qui le portait est conservé.

labels-need-connection = Les libellés nécessitent un compte connecté.
labels-one-account = Un libellé appartient à un seul compte : choisissez des conversations d’un même compte pour leur appliquer un libellé.
labels-leaving-offline = Le déplacement vers la boîte de réception depuis ici nécessite une connexion.

## The sheet that makes or edits a label or folder

# Placeholders of its name field.
labels-folder-name = Nom du dossier
labels-label-name = Nom du libellé
# Its titles.
labels-edit-folder = Modifier le dossier
labels-edit-label = Modifier le libellé
labels-new-folder = Nouveau dossier
labels-new-label = Nouveau libellé
# The line under the sheet's fields, saying where the label or folder is made or changed.
labels-sheet-rename-every = Renommé dans chaque compte qui l’a, sur leurs serveurs de messagerie aussi. Les libellés qu’il contient le suivent.
labels-sheet-new-every = Créé dans chaque compte qui ne l’a pas encore : sur leurs serveurs de messagerie et dans Gmail.
labels-sheet-rename-folder = Renommé et déplacé sur votre serveur de messagerie aussi. Les dossiers qu’il contient le suivent.
labels-sheet-rename-server = Renommé et déplacé sur votre serveur de messagerie aussi. Les libellés qu’il contient le suivent.
labels-sheet-new-jmap = Les libellés sont conservés sur votre serveur de messagerie : il y est créé aussi.
labels-sheet-new-server = Il est aussi créé sur votre serveur de messagerie.
labels-sheet-rename-gmail = Modifié dans Gmail aussi. Les libellés qu’il contient le suivent.
labels-sheet-new-gmail-apply = Il est ajouté à cette conversation et à la liste des libellés de Gmail.
labels-sheet-new-gmail = Il est ajouté à la liste des libellés de Gmail.
labels-cancel = Annuler
labels-save = Enregistrer
labels-create = Créer
# The sheet's fields: which account it is made in, its color, and the label it goes inside.
labels-account = Compte
labels-all-accounts = Tous les comptes
labels-color = Couleur
labels-color-kept-here = Sa couleur est conservée sur cet ordinateur.
labels-color-kept-partly = Gmail conserve sa couleur ; les autres comptes la conservent sur cet ordinateur.
labels-nest-under = Imbriquer sous
labels-no-parent-folder = Aucun dossier parent
labels-no-parent-label = Aucun libellé parent
labels-proton-folders = Dossiers
labels-proton-labels = Libellés

## Notices after making or applying a label. { $name } is the label's name.

labels-created = « { $name } » créé.
labels-labelled = Libellé « { $name } » appliqué.
labels-every-account-has = Chaque compte a déjà « { $name } ».
labels-created-everywhere = « { $name } » créé dans chaque compte.
# { $refused } lists the accounts that refused it, each "address: the server's error".
labels-not-created = « { $name } » n’a pas été créé. { $refused }
labels-created-not-everywhere = « { $name } » créé, mais pas dans { $refused }

## Blocking senders. { $name } is the sender's name or address.

labels-block-one-sender = Bloquez un expéditeur à la fois.
labels-block-open-first = Ouvrez la conversation pour bloquer son expéditeur.
labels-unblock-offline = Le déblocage nécessite une connexion.
labels-unblocked = { $name } débloqué
labels-blocked = { $name } bloqué
# The Undo pill after moving a conversation out of Blocked, which unblocks its sender too.
labels-moved-unblocked = Déplacé dans la boîte de réception. Expéditeur débloqué.
