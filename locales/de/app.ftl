# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = Ansehen
app-cancel = Abbrechen
app-settings-window = Einstellungen

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = Nimbra konnte deine Anmeldung nicht aus { -secrets } lesen. Nichts wurde gelöscht und du bist weiter angemeldet. Versuche es noch einmal und erlaube den Zugriff, wenn { $os ->
        [linux] deine Arbeitsumgebung
       *[other] { -os }
    } danach fragt.
app-keychain-waiting = { $os ->
        [linux] Deine Arbeitsumgebung
       *[other] { -os }
    } fragt vielleicht nach deinem Passwort oder einer Erlaubnis, eventuell hinter einem anderen Fenster. Nimbra macht weiter, sobald es eine Antwort hat.
app-store-unavailable = Nimbra konnte nicht öffnen, was es auf diesem { -device } aufbewahrt. Nichts wurde gelöscht. Erlaube den Zugriff auf { $os ->
        [macos] den Schlüsselbund
        [windows] die Anmeldeinformationsverwaltung
       *[linux] den Schlüsselbund
    } und öffne Nimbra erneut.
app-keyring-unavailable = Nimbra kann deine Anmeldung weder sichern noch lesen: Der Schlüsselbund ist nicht gestartet. Installiere oder starte einen, der den Secret Service anbietet, etwa GNOME Keyring, KWallet oder KeePassXC, und versuche es erneut.

## Mailbox names, as titles.

app-view-all-inboxes = Alle Posteingänge
app-view-inbox = Posteingang
app-view-primary = Allgemein
app-view-updates = Benachrichtigungen
app-view-promotions = Werbung
app-view-social = Soziale Netzwerke
app-view-starred = Markiert
app-view-snoozed = Zurückgestellt
app-view-reminders = Erinnerungen
app-view-scheduled = Geplant
app-view-drafts = Entwürfe
app-view-sent = Gesendet
app-view-done = Erledigt
app-view-all-mail = Alle E-Mails
app-view-archive = Archiv
app-view-important = Wichtig
app-view-spam = Spam
app-view-trash = Papierkorb
app-view-search = Suche
# A label whose name is not known yet.
app-view-label = Label

## Search fields.

app-search-placeholder = E-Mails durchsuchen
app-finder-placeholder = E-Mails, Personen und Betreffe durchsuchen
app-palette-placeholder = Befehl, Postfach oder Suchbegriff eingeben
app-label-name = Name des Labels

## Notices.

app-list-changed = Die Liste hat sich inzwischen geändert, daher wurde nichts getan.
# { $whose } is the account’s address.
app-other-sign-in-expired = Die Anmeldung für { $whose } ist abgelaufen. Wechsle zu diesem Konto, um es neu zu verbinden.
app-another-sign-in-expired = Die Anmeldung für ein anderes Konto ist abgelaufen. Wechsle zu diesem Konto, um es neu zu verbinden.
app-portable-unguarded = Nimbra konnte seine Ordner auf diesem Laufwerk nicht nur für dich zugänglich machen. Andere, die diesen PC nutzen, können sie öffnen und ändern.
app-microsoft-expired = Deine Microsoft-Anmeldung ist abgelaufen. Melde dich erneut an, um fortzufahren.
app-proton-expired = Proton hat diese Anmeldung beendet. Melde dich erneut an, um fortzufahren.
app-password-refused = Der Server akzeptiert das Passwort dieses Kontos nicht mehr. Melde dich erneut an, um fortzufahren.
app-token-refused = Der Server akzeptiert das API-Token dieses Kontos nicht mehr. Melde dich erneut an, um fortzufahren.
app-google-expired = Deine Google-Anmeldung ist abgelaufen. Verbinde dich erneut, um fortzufahren.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [one] Endgültig löschen?
       *[other] { $n } endgültig löschen?
    }
app-delete-forever-body = Sie werden endgültig vom Server gelöscht. Das kann nicht rückgängig gemacht werden.
app-delete-forever = Endgültig löschen
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = { $name } erlauben?
app-allow-assistant-body = { $name } möchte die Assistenten-Werkzeuge von Nimbra nutzen. Es erreicht nur die Konten, die du in Einstellungen › Assistenten MCP einschaltest, und Nimbra fragt dich, bevor etwas gesendet wird. E-Mails, die es liest, gehen an den Anbieter dieses Assistenten.
app-allow-assistant = Erlauben
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = Für { $name } senden?
app-assistant-send-body = { $name } hat diese Nachricht von { $account } aus geschrieben. Sende sie so, wie sie ist, oder bearbeite sie vorher. Nach dem Senden kannst du es noch einige Sekunden lang rückgängig machen.
app-assistant-send = Senden
app-assistant-edit = Bearbeiten
app-assistant-send-new = neu
app-assistant-send-from = Von
app-assistant-send-to = An
app-assistant-send-cc = Cc
app-assistant-send-bcc = Bcc
app-assistant-send-subject = Betreff
app-assistant-send-files = Dateien
app-assistant-sending = Wird für { $name } gesendet…
app-assistant-unsent = Nicht gesendet. Der Entwurf bleibt in den Entwürfen.
app-full-access-title = Noch eine Berechtigung
app-full-access-body = Endgültiges Löschen braucht den vollen E-Mail-Zugriff bei Google, den Nimbra erst anfragt, wenn er nötig ist. Google öffnet sich in deinem Browser, um ihn zu erlauben; bis dahin wird nichts gelöscht.
app-full-access-continue = Im Browser fortfahren
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] Spam leeren?
       *[trash] Papierkorb leeren?
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [one] Alles in Spam wird endgültig vom Server gelöscht. Das kann nicht rückgängig gemacht werden.
           *[other] Alles in Spam wird endgültig vom Server gelöscht, in allen { $n } Konten. Das kann nicht rückgängig gemacht werden.
        }
       *[trash] { $n ->
            [one] Alles im Papierkorb wird endgültig vom Server gelöscht. Das kann nicht rückgängig gemacht werden.
           *[other] Alles im Papierkorb wird endgültig vom Server gelöscht, in allen { $n } Konten. Das kann nicht rückgängig gemacht werden.
        }
    }
app-empty-bin = { $bin ->
        [spam] Spam leeren
       *[trash] Papierkorb leeren
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = „{ $name }“ löschen?
app-delete-folder-body = Das ist ein Ordner auf dem Server dieses Kontos: Er wird mit den E-Mails darin gelöscht.
app-delete-label-body = Das Label wird aus Gmail entfernt. Die E-Mails damit bleiben, wo sie sind.
app-delete-proton-label-body = Das Label wird aus Proton Mail entfernt. Die E-Mails damit bleiben, wo sie sind.
app-delete-proton-folder-body = Der Ordner wird aus Proton Mail entfernt. Die E-Mails darin bleiben in „Alle E-Mails“.
# A tag of an IMAP account (a keyword on its messages).
app-delete-tag-body = Das Schlagwort wird auf deinem Mailserver von den E-Mails entfernt. Die E-Mails bleiben, wo sie sind.
app-delete-folder = Ordner löschen
app-delete-label = Label löschen
app-delete-tag = Schlagwort löschen
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [one] Es wird aus diesem Konto entfernt:
       *[other] { $n } Konten haben es. Wähle aus, wo es entfernt werden soll:
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = Erneut anmelden
app-status-sign-in = Anmelden
app-status-microsoft-ended = Microsoft hat die Anmeldung dieses Kontos beendet. Nimbra öffnet Microsoft in deinem Browser, damit du dich erneut anmelden kannst.
app-status-waiting-microsoft = Warten auf Microsoft
app-status-waiting-google = Warten auf Google
app-status-finish-in-browser = Schließe die Anmeldung in deinem Browser ab und komm dann hierher zurück.
app-status-google-app-password = Google akzeptiert das App-Passwort dieses Kontos nicht mehr. Melde dich mit einem neuen erneut an.
app-status-jmap-password = Der Server akzeptiert das Passwort dieses Kontos nicht mehr. Melde dich erneut an oder nutze ein App-Passwort oder einen API-Schlüssel, falls der Server welche anbietet.
app-status-jmap-token = Der Server akzeptiert das API-Token dieses Kontos nicht mehr. Melde dich mit einem neuen erneut an.
app-status-own-servers = Der Mailserver akzeptiert das Passwort dieses Kontos nicht mehr. Melde dich erneut an oder nutze ein App-Passwort, falls das Konto eine Bestätigung in zwei Schritten hat.
app-status-connect = Verbinde deinen Posteingang
app-status-first-gmail = Füge Gmail mit einem App-Passwort aus deinem Google-Konto hinzu oder eine andere Adresse. Deine E-Mails bleiben verschlüsselt auf diesem { -device }.
app-status-add-gmail = Gmail hinzufügen
app-status-google = Nimbra öffnet Google in deinem Browser zur Anmeldung. Es kann deine E-Mails lesen und archivieren und senden, was du schreibst. Bevor E-Mails endgültig gelöscht werden, fragt Google dich um Erlaubnis.
app-status-connect-gmail = Gmail verbinden
app-status-failed = Etwas ist schiefgelaufen
app-status-try-again = Erneut versuchen
app-status-waiting-secrets = { $os ->
        [macos] Warten auf den Schlüsselbund
        [windows] Warten auf die Anmeldeinformationsverwaltung
       *[linux] Warten auf den Schlüsselbund
    }
app-status-fetching = Dein Posteingang wird geladen
app-status-few-seconds = Das dauert ein paar Sekunden.
app-welcome-private = Nimbra meldet sich bei deinem Anbieter an. Deine E-Mails bleiben verschlüsselt auf diesem { -device }.
app-status-other-address = Andere Adresse verwenden
app-google-before = Schon einmal mit Google angemeldet?
app-use-google-sign-in = Mit Google anmelden
app-google-stuck = Hängst du auf der Google-Seite fest?
app-use-app-password = App-Passwort verwenden

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = Benachrichtigungen funktionieren.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
        [one] { $n } weitere neue Nachricht
       *[other] { $n } weitere neue Nachrichten
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = Noch keine Antwort
app-mailbox-back-from-snooze = Wieder da
app-mailbox-not-checked = { $n ->
        [one] { $n } Konto konnte nicht abgerufen werden; die anderen werden angezeigt.
       *[other] { $n } Konten konnten nicht abgerufen werden; die anderen werden angezeigt.
    }
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = Der Entwurf wurde nicht gelöscht: { $error }
app-mailbox-account-offline = Dieses Konto ist offline. Die Änderung wird gemacht, sobald es wieder da ist.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = Füge ein Konto zum Senden hinzu oder kopiere stattdessen den Bericht.
app-diagnostics-composing = Beende oder schließe die Nachricht, die du schreibst, und versuche es dann erneut.
app-diagnostics-not-opened = Die Nachricht konnte nicht geöffnet werden. Kopiere stattdessen den Bericht.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    Was ist passiert und was hast du gerade gemacht?{"\u000A"}{"\u000A"}{"\u000A"}Der Diagnosebericht ist angehängt. Er enthält keine E-Mails, Adressen oder Passwörter.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = Schlägt Adressen vor, findet Personen in der Suche und zeigt ihre Fotos, aus den Kontakten auf diesem Mac. Nichts wird irgendwohin gesendet.
app-contacts-restricted = Apple Kontakte ist auf diesem Mac nicht verfügbar.
app-contacts-denied = Nimbra darf deine Kontakte nicht lesen. Du kannst es in den Systemeinstellungen erlauben.
app-contacts-not-asked = Nimbra braucht deine Erlaubnis, um deine Kontakte zu lesen.
app-contacts-waiting = Warten, bis macOS dich um Zugriff bittet.
app-contacts-not-read = Deine Kontakte konnten nicht gelesen werden.
app-contacts-reading = Deine Kontakte werden gelesen.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] Keine Kontakte mit E-Mail-Adresse auf diesem Mac.
        [one] { $count } Kontakt mit E-Mail-Adresse.
       *[other] { $count } Kontakte mit E-Mail-Adresse.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = Aufbewahrt ab { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
        [one] E-Mails werden gezählt: bisher { $count } Konversation
       *[other] E-Mails werden gezählt: bisher { $count } Konversationen
    }
# With conversations off, after the conversations: their messages one by one, listed
# before they download. { $n } is the count, for the plural; { $count } is the same
# count as shown ("12,350").
app-kept-listing-messages = { $n ->
        [one] Nachrichten werden aufgelistet: bisher { $count } Nachricht
       *[other] Nachrichten werden aufgelistet: bisher { $count } Nachrichten
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
        [one] E-Mails werden geladen: noch { $count } Konversation
       *[other] E-Mails werden geladen: noch { $count } Konversationen
    }
app-kept-paused-offline = Du bist offline
app-kept-paused-signed-out = Abgemeldet. Melde dich wieder an, um fortzufahren
app-kept-paused-slow-down = Der Server bat, langsamer zu machen
app-kept-paused-no-answer = Der Server antwortet nicht
app-kept-paused-daily-limit = Tägliches Download-Limit erreicht
app-kept-paused-retry = { $why }. Neuer Versuch um { $time }
app-kept-paused-retry-day = { $why }. Neuer Versuch { $when }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = Downloads

## The loading screen, while the first load waits for the server.

app-loading-slow = Der Mailserver braucht eine Weile für die Antwort: Ein großes Postfach kann beim ersten Mal einige Minuten dauern. Nimbra versucht es von selbst weiter; du musst nichts tun.
app-loading-rate-limited = Der Maildienst hat Nimbra gebeten, kurz langsamer zu machen. Es versucht es von selbst weiter; du musst nichts tun.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit). { $account } is its address.
app-cooldown-card = Synchronisierung für { $account } pausiert: Limit des Maildienstes erreicht
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = Neuer Versuch in { $time }
# The same, once the wait is over and it is being checked.
app-cooldown-now = Neuer Versuch…
# The notification when that starts.
app-cooldown-title = Synchronisierung pausiert
app-cooldown-body = { $account } hat das Limit seines Maildienstes erreicht. Nimbra versucht es in { $time } von selbst erneut.

## For screen readers: the main window's panes.

# The list of conversations beside the sidebar.
app-list-a11y = Konversationen
