# Labels and folders: making, editing, deleting, applying them, and blocking senders.

# Notices after deleting a label (or, on a server of its own, a folder).
labels-folder-deleted = Pasta eliminada.
labels-label-deleted = Etiqueta eliminada.

# Deleting a label every account has: under each account, what deleting it there does.
labels-delete-folder-detail = Uma pasta: o e-mail que contém também é eliminado.
labels-delete-label-detail = O e-mail que a tinha fica onde está.

labels-need-connection = As etiquetas precisam de uma conta ligada.
labels-one-account = Uma etiqueta pertence a uma só conta: escolha conversas de uma conta para as etiquetar.
labels-leaving-offline = Mover para a caixa de entrada a partir daqui precisa de ligação.

## The sheet that makes or edits a label or folder

# Placeholders of its name field.
labels-folder-name = Nome da pasta
labels-label-name = Nome da etiqueta
# Its titles.
labels-edit-folder = Editar pasta
labels-edit-label = Editar etiqueta
labels-new-folder = Nova pasta
labels-new-label = Nova etiqueta
# The line under the sheet's fields, saying where the label or folder is made or changed.
labels-sheet-rename-every = O nome muda em todas as contas que a têm, também nos servidores de e-mail. As etiquetas dentro dela vão com ela.
labels-sheet-new-every = É criada em todas as contas que ainda não a têm: nos servidores de e-mail e no Gmail.
labels-sheet-rename-folder = O nome e a localização também mudam no servidor de e-mail. As pastas dentro dela vão com ela.
labels-sheet-rename-server = O nome e a localização também mudam no servidor de e-mail. As etiquetas dentro dela vão com ela.
labels-sheet-new-jmap = As etiquetas ficam no servidor de e-mail: também é criada lá.
labels-sheet-new-server = Também é criada no servidor de e-mail.
labels-sheet-rename-gmail = Também muda no Gmail. As etiquetas dentro dela vão com ela.
labels-sheet-new-gmail-apply = É adicionada a esta conversa e à lista de etiquetas do Gmail.
labels-sheet-new-gmail = É adicionada à lista de etiquetas do Gmail.
labels-cancel = Cancelar
labels-save = Guardar
labels-create = Criar
# The sheet's fields: which account it is made in, its color, and the label it goes inside.
labels-account = Conta
labels-all-accounts = Todas as contas
labels-color = Cor
labels-color-kept-here = A cor fica guardada neste computador.
labels-color-kept-partly = O Gmail guarda a cor; as outras contas guardam-na neste computador.
labels-nest-under = Colocar dentro de
labels-no-parent-folder = Sem pasta principal
labels-no-parent-label = Sem etiqueta principal
labels-proton-folders = Pastas
labels-proton-labels = Etiquetas

## Notices after making or applying a label. { $name } is the label's name.

labels-created = “{ $name }” criada.
labels-labelled = Etiquetada com “{ $name }”.
labels-every-account-has = Todas as contas já têm “{ $name }”.
labels-created-everywhere = “{ $name }” criada em todas as contas.
# { $refused } lists the accounts that refused it, each "address: the server's error".
labels-not-created = “{ $name }” não foi criada. { $refused }
labels-created-not-everywhere = “{ $name }” criada, mas não em { $refused }

## Blocking senders. { $name } is the sender's name or address.

labels-block-one-sender = Bloqueie um remetente de cada vez.
labels-block-open-first = Abra a conversa para bloquear o remetente.
labels-unblock-offline = Desbloquear precisa de ligação.
labels-unblocked = { $name } desbloqueado
labels-blocked = { $name } bloqueado
# The Undo pill after moving a conversation out of Blocked, which unblocks its sender too.
labels-moved-unblocked = Movida para a caixa de entrada. Remetente desbloqueado.
