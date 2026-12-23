# Accounts: signing in and out, adding and removing them, and their pictures.

accounts-convert-jmap = Zu JMAP wechseln
accounts-convert-wait = Schließe zuerst Entwürfe und ausstehende Änderungen ab.
accounts-convert-later = Entferne zuerst geplante und zurückgestellte E-Mails.
accounts-convert-failed = Wechsel nicht möglich. IMAP bleibt unverändert.
accounts-convert-busy = Der letzte Wechsel wird noch abgeschlossen. Versuch es gleich noch einmal.
accounts-convert-restart = Starte Nimbra neu, um den letzten Wechsel abzuschließen, und versuch es dann noch einmal.
accounts-convert-save = Wechsel unterbrochen. IMAP-Daten bleiben erhalten.
accounts-check-jmap = Nach JMAP suchen
accounts-checking-jmap = Suche nach JMAP …
accounts-jmap-missing = Dieser Server bietet kein JMAP an.
accounts-jmap-unreachable = Der Server war nicht erreichbar, um nach JMAP zu suchen.
accounts-jmap-found = Dieser Server bietet auch JMAP an.
accounts-protocol = Protokoll

accounts-no-microsoft = Dieses Konto meldet sich mit Microsoft an, was auf diesem { -device } nicht eingerichtet ist (NIMBRA_MICROSOFT_CLIENT_ID).
accounts-google-not-set-up = Für ein Gmail-Konto muss zuerst die Google-Anmeldung eingerichtet sein.
accounts-sign-in-other = Melde dich im Browser beim anderen Konto an.
# { $error } is what went wrong, as the engine or server said it.
accounts-not-added = Kein Konto hinzugefügt: { $error }
accounts-already-there = Dieses Konto ist bereits in Nimbra.
accounts-picture-not-yet = Nimbra kann für dieses Konto noch kein Bild speichern. Versuch es gleich noch einmal.
# The button of the file picker for an account’s picture.
accounts-choose = Auswählen
accounts-continues-in-browser = Nimbra geht in seinem Hauptfenster und in deinem Browser weiter.
accounts-allow-profile = Erlaube den Zugriff auf dein Profil im Browser und komm dann zurück.
accounts-photo-not-added = Das Foto wurde nicht hinzugefügt: { $error }
accounts-allow-deletion = Erlaube das endgültige Löschen im Browser und komm dann zurück.
accounts-nothing-deleted = Nichts wurde gelöscht: { $error }
accounts-cleared = Die E-Mails auf diesem { -device } wurden gelöscht. Sie werden bei Bedarf neu geladen.
accounts-still-sending = Eine Nachricht von diesem Konto wird noch gesendet. Melde dich gleich noch einmal ab.
# { $email } is the account’s address.
accounts-removed = { $email } entfernt. Die E-Mails wurden von diesem { -device } gelöscht.
# { $email } is the account’s address.
accounts-turned-off = { $email } ausgeschaltet. Schalte es in Einstellungen › Konten wieder ein.
accounts-still-sending-off = Eine Nachricht von diesem Konto wird noch gesendet. Schalte es gleich noch einmal aus.
accounts-signed-out-other = Von diesem Konto abgemeldet. Die E-Mails wurden von diesem { -device } gelöscht.
accounts-signed-out = Abgemeldet. Die E-Mails auf diesem { -device } wurden gelöscht.
accounts-picture-not-opened = Nimbra konnte diese Datei nicht öffnen. Wähle ein anderes Bild.
accounts-picture-not-read = Nimbra konnte diese Datei nicht lesen. Wähle ein anderes Bild.

## Adding an account, or signing in to one again: the cards and the form.

accounts-private = Von Haus aus privat.
accounts-add-inbox = Posteingang hinzufügen
accounts-add-another-inbox = Weiteren Posteingang hinzufügen
accounts-another-address = Andere Adresse
accounts-close = Schließen
# Settings › Accounts, the page the form is on: the back link and the page’s title.
accounts-accounts = Konten
accounts-add-account = Konto hinzufügen
accounts-card-google = Gmail und Google Workspace. Anmeldung auf der Seite von Google.
accounts-card-google-app-password = Gmail, mit einem App-Passwort aus deinem Google-Konto.
accounts-card-microsoft = Outlook.com, Hotmail und Microsoft 365. Anmeldung auf der Seite von Microsoft.
accounts-card-proton = Proton Mail ohne Bridge. Deine E-Mails werden auf diesem { -device } entschlüsselt.
accounts-card-other = Fastmail, iCloud, Zoho oder deine eigene Domain. Nimbra findet die Server.
accounts-fastmail-title = Fastmail meldet sich mit einem API-Token an
accounts-fastmail-body = Erstelle eins in den Einstellungen von Fastmail, mit Zugriff auf Mail und auf Email submission, damit Nimbra senden kann. Dein Passwort bleibt bei Fastmail.
accounts-jmap-title = Dieser Server hat JMAP
accounts-jmap-body = Melde dich mit deinem Passwort an. Wenn dein Anbieter App-Passwörter oder API-Schlüssel anbietet, geht auch eines davon.
# Proton's form, over its fields: first, then what Proton asks for besides, one at a time.
accounts-proton-title = Nimbra öffnet Proton Mail ohne Bridge
accounts-proton-body = Dein Passwort wird nicht gesendet: Proton bekommt nur den Beweis, dass du es kennst. Deine E-Mails werden auf diesem { -device } entschlüsselt.
accounts-proton-human-title = Proton möchte wissen, dass du ein Mensch bist
accounts-proton-human-body = Löse das CAPTCHA auf der Seite von Proton, komm dann zurück und mach hier weiter.
accounts-proton-human-open = Seite von Proton öffnen
accounts-proton-owner-title = Proton prüft, ob das Konto dir gehört
# $to: wohin Proton den Code geschickt hat, eine teils verdeckte Adresse oder Nummer.
accounts-proton-owner-body = Proton hat einen Code an { $to } geschickt. Gib ihn hier ein.
accounts-proton-owner-type = Gib den Code ein, den Proton dir geschickt hat.
accounts-proton-wrong-owner-code = Dieser Code hat nicht funktioniert. Proton hat dir einen neuen geschickt.
accounts-proton-code-title = Anmeldung in zwei Schritten
accounts-proton-code-body = Gib den Code ein, den deine Authenticator-App für Proton anzeigt.
accounts-proton-code = Code
accounts-proton-mailbox-title = Dieses Postfach hat ein eigenes Passwort
accounts-proton-mailbox-body = Dein Proton-Konto nutzt zwei Passwörter. Gib das zweite ein, das deine E-Mails entsperrt.
accounts-proton-mailbox = Postfach-Passwort
accounts-proton-wrong-password = Proton hat diese Adresse und dieses Passwort nicht angenommen. Prüfe beides und versuche es noch einmal.
accounts-proton-wrong-code = Dieser Code hat nicht funktioniert. Gib den ein, der gerade angezeigt wird.
accounts-proton-wrong-mailbox-password = Dieses Passwort entsperrt das Postfach nicht. Versuche es noch einmal.
accounts-proton-security-key = Dieses Konto meldet sich nur mit einem Sicherheitsschlüssel an, den Nimbra noch nicht nutzen kann. Richte in den Einstellungen von Proton eine Authenticator-App ein und versuche es dann noch einmal.
accounts-jmap-foreign = Der für { $asked } angegebene JMAP-Server ist { $name }, der zu einer anderen Organisation gehört. Vielleicht gibt sich jemand als dein Anbieter aus, um an dein Passwort zu kommen. Fahre mit diesem Server nur fort, wenn dein Anbieter ihn dir genannt hat.
accounts-make-api-token = API-Token erstellen
accounts-google-review-title = Google prüft Nimbra noch
accounts-google-review-body = Bis dahin füge Gmail mit einem App-Passwort hinzu. Das dauert eine Minute und braucht die Bestätigung in zwei Schritten.
accounts-make-app-password = App-Passwort erstellen
accounts-make-app-specific-password = App-spezifisches Passwort erstellen
accounts-step-by-step = Schritt für Schritt
# Under the form: another way to sign in to the same address.
accounts-rather-imap = Lieber IMAP?
accounts-use-password-instead = Stattdessen ein Passwort nutzen
accounts-use-imap-instead = Stattdessen IMAP nutzen
accounts-takes-tokens = Dieser Server nimmt auch API-Tokens an.
accounts-use-token-instead = Stattdessen ein API-Token nutzen
accounts-has-jmap = Dieser Server hat auch JMAP.
accounts-use-jmap-instead = Stattdessen JMAP nutzen
accounts-manual-prompt = Kennst du deine Servereinstellungen?
accounts-manual-setup = Manuell einrichten

## The form’s fields and buttons.

accounts-email = E-Mail
accounts-password = Passwort
accounts-app-password = App-Passwort
accounts-api-token = API-Token
accounts-user-name = Benutzername
accounts-jmap-server = JMAP-Server
accounts-incoming = Eingang (IMAP)
accounts-outgoing = Ausgang (SMTP)
accounts-port = Port
accounts-security = Sicherheit
accounts-smtp-own-login = Andere Anmeldedaten für den Ausgangsserver (SMTP) verwenden
accounts-password-hint = Passwort oder App-Passwort
accounts-username-hint = Meist deine Adresse
# The Gmail form’s app password field.
accounts-app-password-hint = 16 Buchstaben von Google
accounts-token-hint = Token hier einsetzen
accounts-secret-hint = Passwort, App-Passwort oder API-Schlüssel
accounts-back = Zurück
accounts-help = Hilfe
accounts-checking = Wird geprüft …
accounts-add = Hinzufügen

## What the form says under its fields.

accounts-finish-microsoft = Schließe die Anmeldung bei Microsoft in deinem Browser ab …
accounts-checking-token = Server wird gesucht und Token geprüft …
accounts-checking-jmap-password = Server wird gesucht und Passwort geprüft …
accounts-checking-password = Server werden gesucht und Passwort geprüft …
accounts-checking-proton = Anmeldung bei Proton …
accounts-kept-proton = Gespeichert { $os ->
        [macos] in deinem Schlüsselbund
        [windows] in der Windows-Anmeldeinformationsverwaltung
       *[linux] in deinem Anmelde-Schlüsselbund
    }: was deine E-Mails entsperrt, nicht dein Passwort.
accounts-kept-token = Gespeichert { $os ->
        [macos] im Schlüsselbund deines Mac
        [windows] in der Windows-Anmeldeinformationsverwaltung
       *[linux] in deinem Anmelde-Schlüsselbund
    }. Du kannst es jederzeit bei Fastmail widerrufen.
accounts-kept-jmap = Gespeichert { $os ->
        [macos] in deinem Schlüsselbund
        [windows] in der Windows-Anmeldeinformationsverwaltung
       *[linux] in deinem Anmelde-Schlüsselbund
    }. Für die Anmeldung in zwei Schritten brauchst du ein App-Passwort oder einen API-Schlüssel.
accounts-kept-password = Gespeichert { $os ->
        [macos] im Schlüsselbund deines Mac
        [windows] in der Windows-Anmeldeinformationsverwaltung
       *[linux] in deinem Anmelde-Schlüsselbund
    }. Für die Anmeldung in zwei Schritten brauchst du ein App-Passwort.

## What went wrong while adding an account.

accounts-servers-not-found = Nimbra konnte die Server dieses Kontos nicht finden. Prüfe sie oben.
accounts-whole-address = Gib deine vollständige E-Mail-Adresse ein.
accounts-paste-token = Setze das API-Token ein.
accounts-type-password = Gib das Passwort des Kontos ein.
accounts-smtp-login-missing = Gib den Benutzernamen und das Passwort des Ausgangsservers ein.
accounts-smtp-login-refused = Der Ausgangsserver (SMTP) hat seinen Benutzernamen und sein Passwort nicht angenommen.
# { $provider } is a provider’s name, such as Yahoo.
accounts-oauth-missing = Konten von { $provider } brauchen die eigene Anmeldung von { $provider }, die Nimbra noch nicht hat.
accounts-microsoft-off = Die Anmeldung mit Microsoft ist in dieser Vorschauversion aus.
accounts-microsoft-unreachable = Der Mailserver von Microsoft war nicht erreichbar. Prüfe die Verbindung und versuch es noch einmal.
accounts-no-jmap = Nimbra hat für diese Adresse keinen JMAP-Server gefunden. Prüfe die Adresse oder füge sie unter „Andere Adresse“ mit einem Passwort hinzu.
accounts-jmap-not-found = Nimbra hat für diese Adresse keinen JMAP-Server gefunden. Gib oben seine Adresse ein oder wechsle zu IMAP.
accounts-jmap-server-missing = Gib die Adresse des JMAP-Servers ein.
accounts-jmap-server-https = Der JMAP-Server muss HTTPS verwenden.
accounts-jmap-server-invalid = Das ist keine gültige Adresse für einen JMAP-Server.
accounts-google-app-password-only = Gib ein App-Passwort aus deinem Google-Konto ein. Nimbra kann die Google-Anmeldung für neue Konten noch nicht nutzen.
accounts-server-unreachable = Der Server war nicht erreichbar. Prüfe die Verbindung und versuch es noch einmal.
accounts-icloud-custom-domain = iCloud meldet eine Adresse mit eigener Domain über deine iCloud-Adresse an, nicht über diese. Gib sie unten als Benutzername ein (sie endet auf @icloud.com, @me.com oder @mac.com) und nutze ein app-spezifisches Passwort von account.apple.com.
accounts-use-app-password-google = Nutze ein App-Passwort aus deinem Google-Konto, nicht dein Google-Passwort.
accounts-use-app-password-yahoo = Yahoo nimmt hier nur ein App-Passwort an, nicht dein Yahoo-Passwort. Erstelle eins in den Kontosicherheits-Einstellungen von Yahoo und setze es hier ein.
accounts-use-app-password-aol = AOL nimmt hier nur ein App-Passwort an, nicht dein AOL-Passwort. Erstelle eins in den Kontosicherheits-Einstellungen von AOL und setze es hier ein.
accounts-use-app-password-apple = iCloud nimmt hier nur ein app-spezifisches Passwort an, nicht das Passwort deines Apple Accounts. Erstelle eins auf account.apple.com unter „Anmeldung und Sicherheit“ und setze es hier ein.
# Put after accounts-server-refused’s first sentence. { $said } is the server’s own words.
accounts-server-said = {" "}Er meldete: „{ $said }“.
# { $which } is "incoming" (IMAP) or "outgoing" (SMTP); { $reason } is accounts-server-said, or nothing.
accounts-server-refused = { $which ->
        [incoming] Der Eingangsserver (IMAP) hat das Passwort nicht angenommen.{ $reason } Prüfe, ob IMAP für das Konto an ist, und nutze bei Anmeldung in zwei Schritten ein App-Passwort.
       *[outgoing] Der Ausgangsserver (SMTP) hat das Passwort nicht angenommen.{ $reason } Prüfe, ob IMAP für das Konto an ist, und nutze bei Anmeldung in zwei Schritten ein App-Passwort.
    }
accounts-server-not-reached = { $which ->
        [incoming] Der Eingangsserver (IMAP) war nicht erreichbar. Prüfe seinen Namen und Port.
       *[outgoing] Der Ausgangsserver (SMTP) war nicht erreichbar. Prüfe seinen Namen und Port.
    }
# { $error } is what went wrong, as the engine or server said it.
accounts-server-error = { $which ->
        [incoming] Eingangsserver (IMAP): { $error }
       *[outgoing] Ausgangsserver (SMTP): { $error }
    }
accounts-port-number = { $which ->
        [incoming] Der Eingangsport ist eine Zahl, etwa 993 oder 465.
       *[outgoing] Der Ausgangsport ist eine Zahl, etwa 993 oder 465.
    }
accounts-already-with-google = Diese Adresse ist bereits in Nimbra, mit Google.
# The certificate a server showed is for another name: { $name } is a name it is for, that works. { $which } is "incoming" (IMAP) or "outgoing" (SMTP).
accounts-certificate-other-name = { $which ->
        [incoming] Das Zertifikat des Eingangsservers (IMAP) gilt für einen anderen Namen: { $name }. Nimbra kann diesen Namen verwenden und prüft das Zertifikat wie gewohnt.
       *[outgoing] Das Zertifikat des Ausgangsservers (SMTP) gilt für einen anderen Namen: { $name }. Nimbra kann diesen Namen verwenden und prüft das Zertifikat wie gewohnt.
    }
# The same, but { $name } is a name of another organisation than the server asked for, { $asked }: its host, or an attacker. The button only fills in the name.
accounts-certificate-foreign-name = { $which ->
        [incoming] Der Eingangsserver (IMAP) für { $asked } hat ein Zertifikat für { $name } gezeigt, das zu einer anderen Organisation gehört. Vielleicht gibt sich jemand als dein Anbieter aus, um an dein Passwort zu kommen. Fahre mit diesem Namen nur fort, wenn dein Anbieter ihn dir genannt hat.
       *[outgoing] Der Ausgangsserver (SMTP) für { $asked } hat ein Zertifikat für { $name } gezeigt, das zu einer anderen Organisation gehört. Vielleicht gibt sich jemand als dein Anbieter aus, um an dein Passwort zu kommen. Fahre mit diesem Namen nur fort, wenn dein Anbieter ihn dir genannt hat.
    }
# A server on this computer (a program such as Proton Mail Bridge) has a certificate of its own. { $fingerprint } is its SHA-256 fingerprint.
accounts-certificate-local = { $which ->
        [incoming] Der Eingangsserver (IMAP) auf diesem Computer ({ $host }) hat ein eigenes Zertifikat, wie Proton Mail Bridge. Vertraue ihm nur, wenn du ein solches Programm eingerichtet hast. SHA-256: { $fingerprint }
       *[outgoing] Der Ausgangsserver (SMTP) auf diesem Computer ({ $host }) hat ein eigenes Zertifikat, wie Proton Mail Bridge. Vertraue ihm nur, wenn du ein solches Programm eingerichtet hast. SHA-256: { $fingerprint }
    }
# The button under accounts-certificate-other-name and accounts-certificate-foreign-name.
accounts-certificate-use-host = { $name } verwenden
# The button under accounts-certificate-local.
accounts-certificate-trust = Diesem Zertifikat vertrauen
accounts-incoming-port-a11y = Port, Eingang (IMAP)
accounts-outgoing-port-a11y = Port, Ausgang (SMTP)
accounts-incoming-security-a11y = Sicherheit, Eingang (IMAP)
accounts-outgoing-security-a11y = Sicherheit, Ausgang (SMTP)
accounts-outgoing-user-name-a11y = Benutzername, Ausgang (SMTP)
accounts-outgoing-password-a11y = Passwort, Ausgang (SMTP)
