# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Hecho
reading-delete = Eliminar
reading-mark-done = Marcar como hecho
reading-snooze = Posponer
reading-star = Destacar
reading-remove-star = Quitar estrella
reading-add-label = Añadir una etiqueta
reading-move-to = Mover a
reading-move-to-trash = Mover a la papelera
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Descartar borrador
reading-more-actions = Más acciones
reading-back-to-list = Volver a la lista
reading-toggle-list = Mostrar u ocultar la lista de mensajes
reading-edit-draft = Editar borrador
reading-edit-draft-tip = Abrir este borrador en el editor
reading-previous-thread = Conversación anterior
reading-next-thread = Conversación siguiente

## A message's header

reading-reply-to-message = Responder a este mensaje
reading-reply-all-to-message = Responder a todos en este mensaje
reading-forward-message = Reenviar este mensaje
reading-text-size = Tamaño del texto
reading-message-actions = Más acciones para este mensaje
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Hasta el { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = para { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = para { $first }, { $second } y { $n } más
reading-to-you = para ti
reading-to-undisclosed = para destinatarios ocultos
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = mí
# The sender, when it is one of the user's own addresses without a name.
reading-me = Yo

## The details card under a message's header

reading-field-from = De
reading-field-to = Para
reading-field-cc = Cc
reading-field-reply-to = Responder a
reading-field-date = Fecha
# The header as text, copied by "Copy all": one line each.
reading-copied-from = De: { $value }
reading-copied-to = Para: { $value }
reading-copied-cc = Cc: { $value }
reading-copied-reply-to = Responder a: { $value }
reading-copied-date = Fecha: { $value }
# A pill beside the user's own address.
reading-you = Tú
reading-copied = Copiado
reading-copy-all = Copiar todo
reading-copy-address = Copiar dirección
reading-copy-date = Copiar fecha
reading-code = Código de verificación
reading-copy-code = Copiar código

## Attachments

reading-quick-look = Vista rápida
reading-show-in-folder = Mostrar en la carpeta
reading-add-to-calendar = Añadir al calendario
reading-event-all-day = Todo el día
reading-event-range = { $start } – { $end }
reading-event-cancelled = Cancelado
reading-event-join = Unirse
reading-event-copy-phone = Copiar número
reading-saved = Guardado
reading-save-ask = Guardar…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Guardado en { $folder }
reading-save-to = Guardar en { $folder }
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = ARCHIVO
reading-attachments-need-account = Los adjuntos requieren una cuenta conectada.
reading-preview-failed = No se pudo previsualizar el archivo: { $error }
reading-save-failed = No se pudo guardar el adjunto: { $error }
reading-ask-save-failed = No se pudo preguntar dónde guardar: { $error }
reading-download-failed = No se pudo obtener el adjunto: { $error }
reading-open-not-what-it-says = Este adjunto no es lo que dice su nombre, así que no se ha abierto.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = { $folder } no existe, así que se guardó en Descargas.

## The thread

reading-remove-label = Quitar etiqueta
reading-in-trash-own-server = En la papelera. Tu servidor de correo puede eliminarlo pasado un tiempo.
reading-in-trash-gmail = En la papelera. Gmail lo elimina definitivamente pasados 30 días.
reading-restore = Restaurar
reading-in-spam = Este mensaje está en Spam. Ten cuidado con sus enlaces y adjuntos.
reading-not-spam = No es spam
reading-unsubscribe = Cancelar suscripción
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Abre { $host } en tu navegador para cancelar la suscripción
reading-unsubscribe-opens-page = Abre la página de la lista en tu navegador para cancelar la suscripción
reading-unsubscribe-prepares = Prepara un correo de baja para que lo envíes
reading-unsubscribe-invalid = La dirección de baja de esta lista no es válida.
reading-unsubscribe-busy = Termina o cierra lo que estás escribiendo y vuelve a hacer clic en Cancelar suscripción.
reading-expand-all = Expandir todo
reading-collapse-all = Contraer todo
# The button on a reply's quoted history.
reading-quoted-show = Mostrar contenido recortado
reading-quoted-hide = Ocultar contenido expandido
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } mensaje fuera de la papelera
       *[other] { $n } mensajes fuera de la papelera
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } mensaje fuera de Spam
       *[other] { $n } mensajes fuera de Spam
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } mensaje eliminado
       *[other] { $n } mensajes eliminados
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } mensaje en Spam
       *[other] { $n } mensajes en Spam
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } mensaje en la papelera o en Spam
       *[other] { $n } mensajes en la papelera o en Spam
    }
reading-aside-show = Mostrar
reading-message-deleted = Eliminado
reading-message-in-spam = En spam
reading-aside-hide = Ocultar
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } mensaje oculto
       *[other] { $n } mensajes ocultos
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = de { $names }
reading-senders-two = { $a } y { $b }
reading-senders-three = { $a }, { $b } y { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } y { $n } más
       *[other] { $a }, { $b } y { $n } más
    }

## A message's body

reading-long-message = Este mensaje es largo, así que no se muestra el resto.
reading-show-whole-message = Mostrar el mensaje completo
reading-images-hidden = Las imágenes remotas están ocultas para proteger tu privacidad.
reading-load-images = Cargar imágenes
reading-images-off = Las imágenes están ocultas en la vista de lectura.
reading-show-images = Mostrar imágenes
reading-images-shown = Las imágenes se muestran en la vista de lectura.
reading-hide-images = Ocultar imágenes
reading-images-always-from = Siempre de { $sender }
reading-images-unverified = Nimbra no pudo verificar este remitente.
reading-images-failed = Este correo no superó la comprobación de su remitente, así que sus imágenes no se cargarán automáticamente.
# An image that is not shown, with its description.
reading-image-alt = Imagen: { $alt }
reading-no-content = Sin contenido
reading-load-failed = No se pudo cargar este mensaje.
reading-show-failed = No se pudo mostrar este mensaje.
reading-try-again = Reintentar
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Resumen
reading-brief-from =
    { $n ->
        [one] de { $n } mensaje
       *[other] de { $n } mensajes
    }

## Notices

reading-no-html = Este mensaje no tiene una versión HTML que mostrar.
reading-original-unavailable = La vista original no está disponible en este sistema.
reading-still-loading = El mensaje aún se está cargando. Vuelve a intentarlo en un momento.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Impreso desde Nimbra el { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Conversación · { $n } mensaje
       *[other] Conversación · { $n } mensajes
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Mensaje { $place } de { $n }
reading-print-message = Mensaje
reading-print-no-subject = (sin asunto)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = para { $names }
reading-print-cc = cc { $names }
reading-print-opened-pdf = Este escritorio no tiene diálogo de impresión, así que se abrió como PDF. Imprímelo desde ahí.
reading-print-failed = No se pudieron preparar las páginas para imprimir. Vuelve a intentarlo en un momento.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Este mensaje es demasiado grande para mostrarlo aquí.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = Firmado
reading-smime-signed-encrypted = Firmado y cifrado
reading-smime-unverified = Firma no verificada
reading-smime-mismatch = El firmante no coincide
reading-smime-invalid = Firma no válida
reading-smime-encrypted = Cifrado
reading-smime-locked = No se puede descifrar
reading-smime-trusted-detail = La firma es válida y su certificado es de confianza. El mensaje no ha cambiado desde que se firmó.
reading-smime-unverified-detail = La firma es válida, pero su certificado procede de una autoridad en la que este { -device } no confía.
reading-smime-mismatch-detail = La firma es válida, pero su certificado es para una dirección distinta a la del remitente.
reading-smime-invalid-detail = El mensaje cambió después de firmarse, o la firma está dañada.
reading-smime-encrypted-detail = Este mensaje se cifró para ti y se descifró en este { -device }.
reading-smime-locked-detail = Este mensaje está cifrado para un certificado que no está en este { -device }. Impórtalo en Ajustes para leerlo.

reading-view-eml = Ver código fuente
reading-source-title = Código fuente del mensaje
reading-source-tab-full = Mensaje completo
reading-source-tab-headers = Cabeceras
reading-source-copy-eml = Copiar código fuente
reading-source-copy-headers = Copiar cabeceras
reading-source-save-eml = Guardar código fuente
reading-source-loading = Cargando código fuente…
reading-source-unavailable = El código fuente no está disponible para este mensaje.
reading-source-failed = No se pudo cargar el código fuente: { $error }
reading-source-truncated = Se muestran los primeros 256 KB para mantener fluida la vista. Usa Copiar código fuente o Guardar código fuente para ver el mensaje completo.
reading-source-too-large = Este mensaje supera los 10 MB, por lo que no se copió al portapapeles. Usa Guardar código fuente en su lugar.
reading-source-copied = Código fuente copiado
reading-source-saved = Guardado: { $name }
