# Labels and folders: making, editing, deleting, applying them, and blocking senders.

# Notices after deleting a label (or, on a server of its own, a folder).
labels-folder-deleted = Pasta excluída.
labels-label-deleted = Marcador excluído.

# Deleting a label every account has: under each account, what deleting it there does.
labels-delete-folder-detail = Uma pasta: os e-mails dentro dela também são excluídos.
labels-delete-label-detail = Os e-mails com ele continuam.

labels-need-connection = Marcadores precisam de uma conta conectada.
labels-one-account = Um marcador pertence a uma conta: escolha conversas de uma só conta para marcá-las.
labels-leaving-offline = Mover daqui para a Caixa de Entrada exige conexão.

## The sheet that makes or edits a label or folder

# Placeholders of its name field.
labels-folder-name = Nome da pasta
labels-label-name = Nome do marcador
# Its titles.
labels-edit-folder = Editar pasta
labels-edit-label = Editar marcador
labels-new-folder = Nova pasta
labels-new-label = Novo marcador
# The line under the sheet's fields, saying where the label or folder is made or changed.
labels-sheet-rename-every = Renomeado em todas as contas que o têm, também nos servidores de e-mail. Os marcadores dentro dele vão junto.
labels-sheet-new-every = Criado em todas as contas que ainda não o têm: nos servidores de e-mail e no Gmail.
labels-sheet-rename-folder = Renomeada e movida também no seu servidor de e-mail. As pastas dentro dela vão junto.
labels-sheet-rename-server = Renomeado e movido também no seu servidor de e-mail. Os marcadores dentro dele vão junto.
labels-sheet-new-jmap = Os marcadores ficam no seu servidor de e-mail: ele também é criado lá.
labels-sheet-new-server = Ele também é criado no seu servidor de e-mail.
labels-sheet-rename-gmail = Alterado também no Gmail. Os marcadores dentro dele vão junto.
labels-sheet-new-gmail-apply = Ele é adicionado a esta conversa e à lista de marcadores do Gmail.
labels-sheet-new-gmail = Ele é adicionado à lista de marcadores do Gmail.
labels-cancel = Cancelar
labels-save = Salvar
labels-create = Criar
# The sheet's fields: which account it is made in, its color, and the label it goes inside.
labels-account = Conta
labels-all-accounts = Todas as contas
labels-color = Cor
labels-color-kept-here = A cor fica guardada neste computador.
labels-color-kept-partly = O Gmail guarda a cor; as outras contas a guardam neste computador.
labels-nest-under = Colocar dentro de
labels-no-parent-folder = Nenhuma pasta superior
labels-no-parent-label = Nenhum marcador superior
labels-proton-folders = Pastas
labels-proton-labels = Marcadores

## Notices after making or applying a label. { $name } is the label's name.

labels-created = “{ $name }” criado.
labels-labelled = Marcado com “{ $name }”.
labels-every-account-has = Todas as contas já têm “{ $name }”.
labels-created-everywhere = “{ $name }” criado em todas as contas.
# { $refused } lists the accounts that refused it, each "address: the server's error".
labels-not-created = “{ $name }” não foi criado. { $refused }
labels-created-not-everywhere = “{ $name }” criado, mas não em { $refused }

## Blocking senders. { $name } is the sender's name or address.

labels-block-one-sender = Bloqueie um remetente por vez.
labels-block-open-first = Abra a conversa para bloquear o remetente.
labels-unblock-offline = Desbloquear exige conexão.
labels-unblocked = { $name } desbloqueado
labels-blocked = { $name } bloqueado
# The Undo pill after moving a conversation out of Blocked, which unblocks its sender too.
labels-moved-unblocked = Movida para a Caixa de Entrada. Remetente desbloqueado.
