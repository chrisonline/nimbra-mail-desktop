# Labels and folders: making, editing, deleting, applying them, and blocking senders.

# Notices after deleting a label (or, on a server of its own, a folder).
labels-folder-deleted = Carpeta eliminada.
labels-label-deleted = Etiqueta eliminada.

# Deleting a label every account has: under each account, what deleting it there does.
labels-delete-folder-detail = Una carpeta: el correo que contiene también se elimina.
labels-delete-label-detail = El correo que la tenía se queda.

labels-need-connection = Las etiquetas requieren una cuenta conectada.
labels-one-account = Una etiqueta pertenece a una sola cuenta: elige conversaciones de una cuenta para etiquetarlas.
labels-leaving-offline = Para mover a Recibidos desde aquí hace falta conexión.

## The sheet that makes or edits a label or folder

# Placeholders of its name field.
labels-folder-name = Nombre de la carpeta
labels-label-name = Nombre de la etiqueta
# Its titles.
labels-edit-folder = Editar carpeta
labels-edit-label = Editar etiqueta
labels-new-folder = Nueva carpeta
labels-new-label = Nueva etiqueta
# The line under the sheet's fields, saying where the label or folder is made or changed.
labels-sheet-rename-every = Se renombra en todas las cuentas que la tienen, también en sus servidores de correo. Las etiquetas que contiene se mueven con ella.
labels-sheet-new-every = Se crea en todas las cuentas que aún no la tienen: en sus servidores de correo y en Gmail.
labels-sheet-rename-folder = También se renombra y se mueve en tu servidor de correo. Las carpetas que contiene se mueven con ella.
labels-sheet-rename-server = También se renombra y se mueve en tu servidor de correo. Las etiquetas que contiene se mueven con ella.
labels-sheet-new-jmap = Las etiquetas se guardan en tu servidor de correo: también se crea allí.
labels-sheet-new-server = También se crea en tu servidor de correo.
labels-sheet-rename-gmail = También cambia en Gmail. Las etiquetas que contiene se mueven con ella.
labels-sheet-new-gmail-apply = Se añade a esta conversación y a la lista de etiquetas de Gmail.
labels-sheet-new-gmail = Se añade a la lista de etiquetas de Gmail.
labels-cancel = Cancelar
labels-save = Guardar
labels-create = Crear
# The sheet's fields: which account it is made in, its color, and the label it goes inside.
labels-account = Cuenta
labels-all-accounts = Todas las cuentas
labels-color = Color
labels-color-kept-here = Su color se guarda en este equipo.
labels-color-kept-partly = Gmail guarda su color; las demás cuentas lo guardan en este equipo.
labels-nest-under = Anidar en
labels-no-parent-folder = Sin carpeta superior
labels-no-parent-label = Sin etiqueta superior
labels-proton-folders = Carpetas
labels-proton-labels = Etiquetas

## Notices after making or applying a label. { $name } is the label's name.

labels-created = Se creó «{ $name }».
labels-labelled = Etiquetado como «{ $name }».
labels-every-account-has = Todas las cuentas ya tienen «{ $name }».
labels-created-everywhere = Se creó «{ $name }» en todas las cuentas.
# { $refused } lists the accounts that refused it, each "address: the server's error".
labels-not-created = No se creó «{ $name }». { $refused }
labels-created-not-everywhere = Se creó «{ $name }», pero no en { $refused }

## Blocking senders. { $name } is the sender's name or address.

labels-block-one-sender = Bloquea los remitentes de uno en uno.
labels-block-open-first = Abre la conversación para bloquear a su remitente.
labels-unblock-offline = Para desbloquear hace falta conexión.
labels-unblocked = Se desbloqueó a { $name }
labels-blocked = Se bloqueó a { $name }
# The Undo pill after moving a conversation out of Blocked, which unblocks its sender too.
labels-moved-unblocked = Movida a Recibidos. Remitente desbloqueado.
