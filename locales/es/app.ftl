# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = Ver
app-cancel = Cancelar
app-settings-window = Ajustes

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = Nimbra no pudo leer tu inicio de sesión desde { -secrets }. No se eliminó nada y tu sesión sigue abierta. Vuelve a intentarlo y permite el acceso si { $os ->
        [linux] tu escritorio
       *[other] { -os }
    } te lo pide.
app-keychain-waiting = Puede que { $os ->
        [linux] tu escritorio
       *[other] { -os }
    } te esté pidiendo la contraseña o un permiso, quizá detrás de otra ventana. Nimbra continuará en cuanto tenga una respuesta.
app-store-unavailable = Nimbra no pudo abrir lo que guarda en este { -device }. No se eliminó nada. Permite el acceso { $os ->
        [macos] al llavero
        [windows] al Administrador de credenciales
       *[linux] al anillo de claves
    } y vuelve a abrir Nimbra.
app-keyring-unavailable = Nimbra no puede guardar ni leer tu inicio de sesión: el anillo de claves no se inició. Instala o inicia uno que ofrezca Secret Service, como GNOME Keyring, KWallet o KeePassXC, y vuelve a intentarlo.

## Mailbox names, as titles.

app-view-all-inboxes = Todas las bandejas
app-view-inbox = Recibidos
app-view-primary = Principal
app-view-updates = Notificaciones
app-view-promotions = Promociones
app-view-social = Social
app-view-starred = Destacados
app-view-snoozed = Pospuestos
app-view-reminders = Recordatorios
app-view-scheduled = Programados
app-view-drafts = Borradores
app-view-sent = Enviados
app-view-done = Hechos
app-view-all-mail = Todos
app-view-important = Importantes
app-view-spam = Spam
app-view-trash = Papelera
app-view-search = Búsqueda
# A label whose name is not known yet.
app-view-label = Etiqueta

## Search fields.

app-search-placeholder = Buscar en el correo
app-finder-placeholder = Buscar correo, personas y asuntos
app-palette-placeholder = Escribe un comando, un buzón o palabras para buscar
app-label-name = Nombre de la etiqueta

## Notices.

app-list-changed = La lista cambió mientras tanto, así que no se hizo nada.
# { $whose } is the account’s address.
app-other-sign-in-expired = El inicio de sesión de { $whose } caducó. Cambia a esa cuenta para volver a conectarla.
app-another-sign-in-expired = El inicio de sesión de otra cuenta caducó. Cambia a esa cuenta para volver a conectarla.
app-microsoft-expired = Tu inicio de sesión de Microsoft caducó. Vuelve a iniciar sesión para continuar.
app-password-refused = El servidor dejó de aceptar la contraseña de esta cuenta. Vuelve a iniciar sesión para continuar.
app-token-refused = El servidor dejó de aceptar el token de API de esta cuenta. Vuelve a iniciar sesión para continuar.
app-google-expired = Tu inicio de sesión de Google caducó. Vuelve a conectarte para continuar.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [one] ¿Eliminar definitivamente?
       *[other] ¿Eliminar { $n } definitivamente?
    }
app-delete-forever-body = Se eliminan del servidor para siempre. No se puede deshacer.
app-delete-forever = Eliminar definitivamente
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = ¿Permitir a { $name }?
app-allow-assistant-body = { $name } quiere usar las herramientas para asistentes de Nimbra. Solo puede acceder a las cuentas que actives en Ajustes › Asistentes MCP, y Nimbra te pregunta antes de enviar nada. El correo que lea va al proveedor de ese asistente.
app-allow-assistant = Permitir
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = ¿Enviar por { $name }?
app-assistant-send-body = { $name } escribió este mensaje desde { $account }. Envíalo tal cual o edítalo antes. Después de enviarlo aún puedes deshacerlo durante unos segundos.
app-assistant-send = Enviar
app-assistant-edit = Editar
app-assistant-send-new = nuevo
app-assistant-send-from = De
app-assistant-send-to = Para
app-assistant-send-cc = Cc
app-assistant-send-bcc = Cco
app-assistant-send-subject = Asunto
app-assistant-send-files = Archivos
app-assistant-sending = Enviando por { $name }…
app-assistant-unsent = No enviado. El borrador sigue en Borradores.
app-full-access-title = Un permiso más
app-full-access-body = Eliminar definitivamente requiere el acceso completo al correo de Google, que Nimbra no pide hasta que hace falta. Google se abre en tu navegador para permitirlo; no se elimina nada hasta que lo hagas.
app-full-access-continue = Continuar en el navegador
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] ¿Vaciar Spam?
       *[trash] ¿Vaciar la Papelera?
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [one] Todo lo que hay en Spam se elimina del servidor para siempre. No se puede deshacer.
           *[other] Todo lo que hay en Spam se elimina del servidor para siempre, en las { $n } cuentas. No se puede deshacer.
        }
       *[trash] { $n ->
            [one] Todo lo que hay en la Papelera se elimina del servidor para siempre. No se puede deshacer.
           *[other] Todo lo que hay en la Papelera se elimina del servidor para siempre, en las { $n } cuentas. No se puede deshacer.
        }
    }
app-empty-bin = { $bin ->
        [spam] Vaciar Spam
       *[trash] Vaciar la Papelera
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = ¿Eliminar «{ $name }»?
app-delete-folder-body = Es una carpeta en el servidor de esta cuenta: se elimina junto con el correo que contiene.
app-delete-label-body = La etiqueta se quita de Gmail. El correo que la tenía se queda donde está.
app-delete-proton-label-body = La etiqueta se quita de Proton Mail. El correo que la tenía se queda donde está.
app-delete-proton-folder-body = La carpeta se quita de Proton Mail. El correo que contiene se queda en «Todo el correo».
app-delete-folder = Eliminar carpeta
app-delete-label = Eliminar etiqueta
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [one] Se quita de esta cuenta:
       *[other] La tienen { $n } cuentas. Elige de cuáles quitarla:
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = Volver a iniciar sesión
app-status-sign-in = Iniciar sesión
app-status-microsoft-ended = Microsoft cerró la sesión de esta cuenta. Nimbra abre Microsoft en tu navegador para volver a iniciar sesión.
app-status-waiting-microsoft = Esperando a Microsoft
app-status-waiting-google = Esperando a Google
app-status-finish-in-browser = Termina de iniciar sesión en tu navegador y luego vuelve aquí.
app-status-google-app-password = Google dejó de aceptar la contraseña de aplicación de esta cuenta. Vuelve a iniciar sesión con una nueva.
app-status-jmap-password = El servidor dejó de aceptar la contraseña de esta cuenta. Vuelve a iniciar sesión, o usa una contraseña de aplicación o una clave de API si el servidor las ofrece.
app-status-jmap-token = El servidor dejó de aceptar el token de API de esta cuenta. Vuelve a iniciar sesión con uno nuevo.
app-status-own-servers = El servidor de correo dejó de aceptar la contraseña de esta cuenta. Vuelve a iniciar sesión, o usa una contraseña de aplicación si la cuenta tiene inicio de sesión en dos pasos.
app-status-connect = Conecta tu bandeja de entrada
app-status-first-gmail = Añade Gmail con una contraseña de aplicación de tu cuenta de Google, o cualquier otra dirección. Tu correo se queda en este { -device }, cifrado.
app-status-add-gmail = Añadir Gmail
app-status-google = Nimbra abre Google en tu navegador para iniciar sesión. Puede leer y archivar tu correo, y enviar lo que escribas. Para eliminar correo definitivamente, antes pide permiso a Google.
app-status-connect-gmail = Conectar Gmail
app-status-failed = Algo salió mal
app-status-try-again = Reintentar
app-status-waiting-secrets = { $os ->
        [macos] Esperando al llavero
        [windows] Esperando al Administrador de credenciales
       *[linux] Esperando al anillo de claves
    }
app-status-fetching = Descargando tu bandeja de entrada
app-status-few-seconds = Tarda unos segundos.
app-welcome-private = Nimbra inicia sesión con tu proveedor. Tu correo se queda en este { -device }, cifrado.
app-status-other-address = Usar otra dirección
app-google-before = ¿Ya iniciaste sesión con Google antes?
app-use-google-sign-in = Usar el inicio de sesión de Google
app-google-stuck = ¿Atascado en la página de Google?
app-use-app-password = Usar una contraseña de aplicación

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = Las notificaciones funcionan.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
        [one] { $n } mensaje nuevo más
       *[other] { $n } mensajes nuevos más
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = Aún sin respuesta
app-mailbox-back-from-snooze = Vuelve de posponer
app-mailbox-not-checked = { $n ->
        [one] No se pudo comprobar { $n } cuenta; se muestran las demás.
       *[other] No se pudieron comprobar { $n } cuentas; se muestran las demás.
    }
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = No se eliminó el borrador: { $error }
app-mailbox-account-offline = Esa cuenta está sin conexión. El cambio se hará cuando vuelva.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = Añade una cuenta desde la que enviar correo, o copia el informe.
app-diagnostics-composing = Termina o cierra el mensaje que estás escribiendo y vuelve a intentarlo.
app-diagnostics-not-opened = No se pudo abrir el mensaje. Copia el informe.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    ¿Qué pasó y qué estabas haciendo?{"\u000A"}{"\u000A"}{"\u000A"}El informe de diagnóstico va adjunto. No contiene correo, direcciones ni contraseñas.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = Sugiere direcciones, encuentra personas en la búsqueda y muestra sus fotos, a partir de los contactos de este Mac. No se envía nada a ningún sitio.
app-contacts-restricted = Contactos de Apple no está disponible en este Mac.
app-contacts-denied = Nimbra no tiene permiso para leer tus contactos. Puedes permitirlo en Ajustes del Sistema.
app-contacts-not-asked = Nimbra necesita tu permiso para leer tus contactos.
app-contacts-waiting = Esperando a que macOS te pida el acceso.
app-contacts-not-read = No se pudieron leer tus contactos.
app-contacts-reading = Leyendo tus contactos.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] No hay contactos con dirección de correo en este Mac.
        [one] { $count } contacto con dirección de correo.
       *[other] { $count } contactos con dirección de correo.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = Guardado hasta { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
        [one] Completando: { $count } conversación hasta ahora
       *[other] Completando: { $count } conversaciones hasta ahora
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
        [one] Descargando mensajes: queda { $count } conversación
       *[other] Descargando mensajes: quedan { $count } conversaciones
    }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = Descargas

## The loading screen, while the first load waits for the server.

app-loading-slow = El servidor de correo está tardando en responder: un buzón grande puede tardar unos minutos la primera vez. Nimbra sigue intentándolo por sí solo; no tienes que hacer nada.
app-loading-rate-limited = El servicio de correo pidió a Nimbra que vaya más despacio un momento. Sigue intentándolo por sí solo; no tienes que hacer nada.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit). { $account } is its address.
app-cooldown-card = Sincronización en pausa para { $account }: se alcanzó el límite del servicio de correo
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = Reintentando en { $time }
# The same, once the wait is over and it is being checked.
app-cooldown-now = Reintentando…
# The notification when that starts.
app-cooldown-title = Sincronización en pausa
app-cooldown-body = { $account } alcanzó el límite de su servicio de correo. Nimbra lo reintenta por sí solo en { $time }.
