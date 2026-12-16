# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = Vedi
app-cancel = Annulla
app-settings-window = Impostazioni

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = Nimbra non è riuscito a leggere il tuo accesso { $os ->
        [macos] dal Portachiavi
        [windows] da Gestione credenziali di Windows
       *[linux] dal portachiavi di accesso
    }. Non è stato eliminato nulla e il tuo accesso è ancora attivo. Riprova e consenti l’accesso se { $os ->
        [linux] il desktop
       *[other] { -os }
    } lo chiede.
app-keychain-waiting = { $os ->
        [linux] Il desktop
       *[other] { -os }
    } potrebbe chiederti la password o un’autorizzazione, magari dietro un’altra finestra. Nimbra prosegue appena riceve una risposta.
app-store-unavailable = Nimbra non è riuscito ad aprire ciò che conserva su questo { -device }. Non è stato eliminato nulla. Consenti l’accesso { $os ->
        [macos] al Portachiavi
        [windows] a Gestione credenziali
       *[linux] al portachiavi
    } e riapri Nimbra.
app-keyring-unavailable = Nimbra non può salvare né leggere il tuo accesso: il portachiavi non si è avviato. Installa o avvia un portachiavi che offra il Secret Service, come GNOME Keyring, KWallet o KeePassXC, poi riprova.

## Mailbox names, as titles.

app-view-all-inboxes = Tutta la posta in arrivo
app-view-inbox = Posta in arrivo
app-view-primary = Principale
app-view-updates = Aggiornamenti
app-view-promotions = Promozioni
app-view-social = Social
app-view-starred = Speciali
app-view-snoozed = Posticipati
app-view-reminders = Promemoria
app-view-scheduled = Programmati
app-view-drafts = Bozze
app-view-sent = Inviati
app-view-done = Fatti
app-view-all-mail = Tutti i messaggi
app-view-important = Importanti
app-view-spam = Spam
app-view-trash = Cestino
app-view-search = Ricerca
# A label whose name is not known yet.
app-view-label = Etichetta

## Search fields.

app-search-placeholder = Cerca nella posta
app-finder-placeholder = Cerca posta, persone e oggetti
app-palette-placeholder = Scrivi un comando, una casella o parole da cercare
app-label-name = Nome etichetta

## Notices.

app-list-changed = Nel frattempo l’elenco è cambiato, quindi non è stato fatto nulla.
# { $whose } is the account’s address.
app-other-sign-in-expired = L’accesso per { $whose } è scaduto. Passa a quell’account per riconnetterti.
app-another-sign-in-expired = L’accesso per un altro account è scaduto. Passa a quell’account per riconnetterti.
app-microsoft-expired = Il tuo accesso a Microsoft è scaduto. Accedi di nuovo per continuare.
app-password-refused = Il server non accetta più la password di questo account. Accedi di nuovo per continuare.
app-token-refused = Il server non accetta più il token API di questo account. Accedi di nuovo per continuare.
app-google-expired = Il tuo accesso a Google è scaduto. Riconnettiti per continuare.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [one] Eliminare definitivamente?
       *[other] Eliminare definitivamente { $n } conversazioni?
    }
app-delete-forever-body = Verranno eliminate dal server per sempre. Non si può annullare.
app-delete-forever = Elimina definitivamente
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = Consentire l’accesso a { $name }?
app-allow-assistant-body = { $name } vuole usare gli strumenti per assistenti di Nimbra. Può raggiungere solo gli account che attivi in Impostazioni › Assistenti MCP, e Nimbra ti chiede conferma prima di inviare qualsiasi cosa. La posta che legge va al fornitore di quell’assistente.
app-allow-assistant = Consenti
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = Inviare per { $name }?
app-assistant-send-body = { $name } ha scritto questo messaggio da { $account }. Invialo così com’è o modificalo prima. Dopo l’invio puoi ancora annullare per qualche secondo.
app-assistant-send = Invia
app-assistant-edit = Modifica
app-assistant-send-new = nuovo
app-assistant-send-from = Da
app-assistant-send-to = A
app-assistant-send-cc = Cc
app-assistant-send-bcc = Ccn
app-assistant-send-subject = Oggetto
app-assistant-send-files = File
app-assistant-sending = Invio per { $name }…
app-assistant-unsent = Non inviato. La bozza è ancora in Bozze.
app-full-access-title = Un’altra autorizzazione
app-full-access-body = Per eliminare definitivamente serve l’accesso completo alla posta di Google, che Nimbra chiede solo quando serve. Google si apre nel browser per consentirlo; non viene eliminato nulla finché non lo fai.
app-full-access-continue = Continua nel browser
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] Svuotare Spam?
       *[trash] Svuotare il Cestino?
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [one] Tutto ciò che è in Spam viene eliminato dal server per sempre. Non si può annullare.
           *[other] Tutto ciò che è in Spam viene eliminato dal server per sempre, in tutti i { $n } account. Non si può annullare.
        }
       *[trash] { $n ->
            [one] Tutto ciò che è nel Cestino viene eliminato dal server per sempre. Non si può annullare.
           *[other] Tutto ciò che è nel Cestino viene eliminato dal server per sempre, in tutti i { $n } account. Non si può annullare.
        }
    }
app-empty-bin = { $bin ->
        [spam] Svuota Spam
       *[trash] Svuota Cestino
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = Eliminare «{ $name }»?
app-delete-folder-body = È una cartella sul server di questo account: viene eliminata insieme alla posta che contiene.
app-delete-label-body = L’etichetta viene rimossa da Gmail. La posta a cui era applicata resta dov’è.
app-delete-proton-label-body = L’etichetta viene rimossa da Proton Mail. La posta a cui era applicata resta dov’è.
app-delete-proton-folder-body = La cartella viene rimossa da Proton Mail. La posta che contiene resta in «Tutti i messaggi».
app-delete-folder = Elimina cartella
app-delete-label = Elimina etichetta
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [one] Viene rimossa da questo account:
       *[other] Ce l’hanno { $n } account. Scegli da quali rimuoverla:
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = Accedi di nuovo
app-status-sign-in = Accedi
app-status-microsoft-ended = Microsoft ha chiuso l’accesso di questo account. Nimbra apre Microsoft nel browser per accedere di nuovo.
app-status-waiting-microsoft = In attesa di Microsoft
app-status-waiting-google = In attesa di Google
app-status-finish-in-browser = Completa l’accesso nel browser, poi torna qui.
app-status-google-app-password = Google non accetta più la password per le app di questo account. Accedi di nuovo con una nuova.
app-status-jmap-password = Il server non accetta più la password di questo account. Accedi di nuovo, oppure usa una password per le app o una chiave API se il server le prevede.
app-status-jmap-token = Il server non accetta più il token API di questo account. Accedi di nuovo con uno nuovo.
app-status-own-servers = Il server di posta non accetta più la password di questo account. Accedi di nuovo, oppure usa una password per le app se l’account ha l’accesso in due passaggi.
app-status-connect = Collega la tua posta
app-status-first-gmail = Aggiungi Gmail con una password per le app del tuo Account Google, o qualsiasi altro indirizzo. La tua posta resta su questo { -device }, crittografata.
app-status-add-gmail = Aggiungi Gmail
app-status-google = Nimbra apre Google nel browser per l’accesso. Può leggere e archiviare la tua posta, e inviare ciò che scrivi. Per eliminare la posta definitivamente, chiede prima il tuo permesso a Google.
app-status-connect-gmail = Collega Gmail
app-status-failed = Qualcosa è andato storto
app-status-try-again = Riprova
app-status-waiting-secrets = { $os ->
        [macos] In attesa del Portachiavi
        [windows] In attesa di Gestione credenziali
       *[linux] In attesa del portachiavi
    }
app-status-fetching = Recupero della posta in arrivo
app-status-few-seconds = Ci vuole qualche secondo.
app-welcome-private = Nimbra accede tramite il tuo provider. La tua posta resta su questo { -device }, crittografata.
app-status-other-address = Usa un altro indirizzo
app-google-before = Hai già effettuato l’accesso con Google?
app-use-google-sign-in = Usa l’accesso con Google
app-google-stuck = Problemi con la pagina di Google?
app-use-app-password = Usa una password per le app

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = Le notifiche funzionano.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
        [one] { $n } altro messaggio nuovo
       *[other] Altri { $n } messaggi nuovi
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = Ancora nessuna risposta
app-mailbox-back-from-snooze = Di nuovo qui
app-mailbox-not-checked = { $n ->
        [one] Non è stato possibile controllare { $n } account; ecco gli altri.
       *[other] Non è stato possibile controllare { $n } account; ecco gli altri.
    }
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = La bozza non è stata eliminata: { $error }
app-mailbox-account-offline = Quell’account è offline. La modifica verrà fatta quando torna online.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = Aggiungi un account da cui inviare, oppure copia il report.
app-diagnostics-composing = Completa o chiudi il messaggio che stai scrivendo, poi riprova.
app-diagnostics-not-opened = Impossibile aprire il messaggio. Copia invece il report.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    Cosa è successo e cosa stavi facendo?{"\u000A"}{"\u000A"}{"\u000A"}Il report di diagnostica è allegato. Non contiene posta, indirizzi o password.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = Suggerisce indirizzi, trova persone nella ricerca e ne mostra le foto, dai contatti su questo Mac. Niente viene inviato altrove.
app-contacts-restricted = Contatti di Apple non è disponibile su questo Mac.
app-contacts-denied = Nimbra non ha il permesso di leggere i tuoi contatti. Puoi consentirlo in Impostazioni di Sistema.
app-contacts-not-asked = Nimbra ha bisogno del tuo permesso per leggere i contatti.
app-contacts-waiting = In attesa che macOS ti chieda l’accesso.
app-contacts-not-read = Impossibile leggere i tuoi contatti.
app-contacts-reading = Lettura dei contatti in corso.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] Nessun contatto con un indirizzo email su questo Mac.
        [one] { $count } contatto con un indirizzo email.
       *[other] { $count } contatti con un indirizzo email.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = Salvata fino a { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
        [one] In corso: { $count } conversazione finora
       *[other] In corso: { $count } conversazioni finora
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
        [one] Download dei messaggi: manca { $count } conversazione
       *[other] Download dei messaggi: mancano { $count } conversazioni
    }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = Download

## The loading screen, while the first load waits for the server.

app-loading-slow = Il server di posta ci sta mettendo un po’ a rispondere: la prima volta una casella grande può richiedere alcuni minuti. Nimbra continua a provare da solo; non devi fare nulla.
app-loading-rate-limited = Il servizio di posta ha chiesto a Nimbra di rallentare per un momento. Continua a provare da solo; non devi fare nulla.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit). { $account } is its address.
app-cooldown-card = Sincronizzazione in pausa per { $account }: raggiunto il limite del servizio di posta
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = Nuovo tentativo tra { $time }
# The same, once the wait is over and it is being checked.
app-cooldown-now = Nuovo tentativo…
# The notification when that starts.
app-cooldown-title = Sincronizzazione in pausa
app-cooldown-body = { $account } ha raggiunto il limite del suo servizio di posta. Nimbra riprova da solo tra { $time }.
