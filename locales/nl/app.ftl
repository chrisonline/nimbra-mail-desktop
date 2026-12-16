# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = Bekijk
app-cancel = Annuleer
app-settings-window = Instellingen

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = Nimbra kon je inloggegevens niet uit { -secrets } lezen. Er is niets verwijderd en je bent nog steeds ingelogd. Probeer het opnieuw en sta toegang toe als { $os ->
        [linux] je bureaublad
       *[other] { -os }
    } erom vraagt.
app-keychain-waiting = { $os ->
        [linux] Je bureaublad
       *[other] { -os }
    } vraagt misschien om je wachtwoord of om toestemming, mogelijk achter een ander venster. Nimbra gaat verder zodra er een antwoord is.
app-store-unavailable = Nimbra kon niet openen wat het op deze { -device } bewaart. Er is niets verwijderd. Sta toegang tot { $os ->
        [macos] de sleutelhanger
        [windows] Referentiebeheer
       *[linux] de sleutelbos
    } toe en open Nimbra opnieuw.
app-keyring-unavailable = Nimbra kan je aanmelding niet bewaren of lezen: de sleutelbos is niet gestart. Installeer of start er een die de Secret Service biedt, zoals GNOME Keyring, KWallet of KeePassXC, en probeer het opnieuw.

## Mailbox names, as titles.

app-view-all-inboxes = Alle inboxen
app-view-inbox = Inbox
app-view-primary = Primair
app-view-updates = Updates
app-view-promotions = Reclame
app-view-social = Sociaal
app-view-starred = Met ster
app-view-snoozed = Uitgesteld
app-view-reminders = Herinneringen
app-view-scheduled = Gepland
app-view-drafts = Concepten
app-view-sent = Verstuurd
app-view-done = Klaar
app-view-all-mail = Alle e-mail
app-view-important = Belangrijk
app-view-spam = Spam
app-view-trash = Prullenmand
app-view-search = Zoeken
# A label whose name is not known yet.
app-view-label = Label

## Search fields.

app-search-placeholder = Zoek in e-mail
app-finder-placeholder = Zoek in e-mail, personen en onderwerpen
app-palette-placeholder = Typ een opdracht, een postbus of zoekwoorden
app-label-name = Labelnaam

## Notices.

app-list-changed = De lijst is intussen veranderd, dus er is niets gedaan.
# { $whose } is the account’s address.
app-other-sign-in-expired = De inlog voor { $whose } is verlopen. Schakel ernaar over om opnieuw te verbinden.
app-another-sign-in-expired = De inlog voor een ander account is verlopen. Schakel ernaar over om opnieuw te verbinden.
app-microsoft-expired = Je Microsoft-inlog is verlopen. Log opnieuw in om verder te gaan.
app-password-refused = De server accepteert het wachtwoord van dit account niet meer. Log opnieuw in om verder te gaan.
app-token-refused = De server accepteert de API-token van dit account niet meer. Log opnieuw in om verder te gaan.
app-google-expired = Je Google-inlog is verlopen. Verbind opnieuw om verder te gaan.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [one] Definitief verwijderen?
       *[other] { $n } definitief verwijderen?
    }
app-delete-forever-body = Ze worden definitief van de server verwijderd. Dit kan niet ongedaan worden gemaakt.
app-delete-forever = Verwijder definitief
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = { $name } toestaan?
app-allow-assistant-body = { $name } wil de assistenttools van Nimbra gebruiken. Het kan alleen de accounts bereiken die je aanzet in Instellingen › Assistenten MCP, en Nimbra vraagt het je voordat er iets wordt verstuurd. E-mail die het leest, gaat naar de aanbieder van die assistent.
app-allow-assistant = Sta toe
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = Versturen voor { $name }?
app-assistant-send-body = { $name } schreef dit bericht vanaf { $account }. Verstuur het zoals het is, of wijzig het eerst. Na het versturen kun je het nog een paar seconden ongedaan maken.
app-assistant-send = Verstuur
app-assistant-edit = Wijzig
app-assistant-send-new = nieuw
app-assistant-send-from = Van
app-assistant-send-to = Aan
app-assistant-send-cc = Cc
app-assistant-send-bcc = Bcc
app-assistant-send-subject = Onderwerp
app-assistant-send-files = Bestanden
app-assistant-sending = Versturen voor { $name }…
app-assistant-unsent = Niet verstuurd. Het concept staat nog in Concepten.
app-full-access-title = Nog één toestemming
app-full-access-body = Definitief verwijderen vereist volledige e-mailtoegang van Google, en daar vraagt Nimbra pas om als het nodig is. Google opent in je browser om het toe te staan; er wordt niets verwijderd tot je dat doet.
app-full-access-continue = Ga verder in browser
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] Spam legen?
       *[trash] Prullenmand legen?
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [one] Alles in Spam wordt definitief van de server verwijderd. Dit kan niet ongedaan worden gemaakt.
           *[other] Alles in Spam wordt definitief van de server verwijderd, in alle { $n } accounts. Dit kan niet ongedaan worden gemaakt.
        }
       *[trash] { $n ->
            [one] Alles in de prullenmand wordt definitief van de server verwijderd. Dit kan niet ongedaan worden gemaakt.
           *[other] Alles in de prullenmand wordt definitief van de server verwijderd, in alle { $n } accounts. Dit kan niet ongedaan worden gemaakt.
        }
    }
app-empty-bin = { $bin ->
        [spam] Leeg spam
       *[trash] Leeg prullenmand
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = “{ $name }” verwijderen?
app-delete-folder-body = Het is een map op de server van dit account: hij wordt verwijderd met de e-mail erin.
app-delete-label-body = Het label wordt uit Gmail verwijderd. De e-mail met dit label blijft waar die is.
app-delete-proton-label-body = Het label wordt uit Proton Mail verwijderd. De e-mail met dit label blijft waar die is.
app-delete-proton-folder-body = De map wordt uit Proton Mail verwijderd. De e-mail erin blijft in “Alle e-mail”.
app-delete-folder = Verwijder map
app-delete-label = Verwijder label
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [one] Het wordt uit dit account verwijderd:
       *[other] { $n } accounts hebben het. Kies waaruit je het wilt verwijderen:
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = Log opnieuw in
app-status-sign-in = Log in
app-status-microsoft-ended = Microsoft heeft de inlog van dit account beëindigd. Nimbra opent Microsoft in je browser om opnieuw in te loggen.
app-status-waiting-microsoft = Wachten op Microsoft
app-status-waiting-google = Wachten op Google
app-status-finish-in-browser = Rond het inloggen af in je browser en kom dan hier terug.
app-status-google-app-password = Google accepteert het appwachtwoord van dit account niet meer. Log opnieuw in met een nieuw wachtwoord.
app-status-jmap-password = De server accepteert het wachtwoord van dit account niet meer. Log opnieuw in, of gebruik een appwachtwoord of API-sleutel als de server die aanbiedt.
app-status-jmap-token = De server accepteert de API-token van dit account niet meer. Log opnieuw in met een nieuwe.
app-status-own-servers = De mailserver accepteert het wachtwoord van dit account niet meer. Log opnieuw in, of gebruik een appwachtwoord als het account inloggen in twee stappen gebruikt.
app-status-connect = Verbind je inbox
app-status-first-gmail = Voeg Gmail toe met een appwachtwoord uit je Google-account, of een ander adres. Je e-mail blijft versleuteld op deze { -device }.
app-status-add-gmail = Voeg Gmail toe
app-status-google = Nimbra opent Google in je browser om in te loggen. Het kan je e-mail lezen en archiveren, en versturen wat je schrijft. Voor definitief verwijderen vraagt Google eerst je toestemming.
app-status-connect-gmail = Verbind Gmail
app-status-failed = Er ging iets mis
app-status-try-again = Probeer opnieuw
app-status-waiting-secrets = { $os ->
        [macos] Wachten op de sleutelhanger
        [windows] Wachten op Referentiebeheer
       *[linux] Wachten op de sleutelbos
    }
app-status-fetching = Je inbox ophalen
app-status-few-seconds = Dit duurt een paar seconden.
app-welcome-private = Nimbra logt in bij je provider. Je e-mail blijft versleuteld op deze { -device }.
app-status-other-address = Gebruik een ander adres
app-google-before = Eerder ingelogd met Google?
app-use-google-sign-in = Log in met Google
app-google-stuck = Vast op de pagina van Google?
app-use-app-password = Gebruik een appwachtwoord

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = Meldingen werken.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
        [one] Nog { $n } nieuw bericht
       *[other] Nog { $n } nieuwe berichten
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = Nog geen antwoord
app-mailbox-back-from-snooze = Terug van uitstel
app-mailbox-not-checked = { $n ->
        [one] { $n } account kon niet worden gecontroleerd; de rest wordt getoond.
       *[other] { $n } accounts konden niet worden gecontroleerd; de rest wordt getoond.
    }
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = Het concept is niet verwijderd: { $error }
app-mailbox-account-offline = Dat account is offline. De wijziging wordt doorgevoerd zodra het terug is.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = Voeg een account toe om vanaf te versturen, of kopieer het rapport.
app-diagnostics-composing = Maak het bericht dat je schrijft af of sluit het, en probeer het dan opnieuw.
app-diagnostics-not-opened = Het bericht kon niet worden geopend. Kopieer het rapport.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    Wat gebeurde er, en wat was je aan het doen?{"\u000A"}{"\u000A"}{"\u000A"}Het diagnoserapport is bijgevoegd. Het bevat geen e-mail, adressen of wachtwoorden.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = Stelt adressen voor, vindt personen bij het zoeken en toont hun foto’s, uit de contacten op deze Mac. Er wordt niets verstuurd.
app-contacts-restricted = Apple Contacten is niet beschikbaar op deze Mac.
app-contacts-denied = Nimbra mag je contacten niet lezen. Je kunt het toestaan in Systeeminstellingen.
app-contacts-not-asked = Nimbra heeft je toestemming nodig om je contacten te lezen.
app-contacts-waiting = Wachten tot macOS je om toegang vraagt.
app-contacts-not-read = Je contacten konden niet worden gelezen.
app-contacts-reading = Je contacten worden gelezen.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] Geen contacten met een e-mailadres op deze Mac.
        [one] { $count } contact met een e-mailadres.
       *[other] { $count } contacten met een e-mailadres.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = Bewaard tot en met { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
        [one] Aanvullen: tot nu toe { $count } gesprek
       *[other] Aanvullen: tot nu toe { $count } gesprekken
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
        [one] Berichten downloaden: nog { $count } gesprek
       *[other] Berichten downloaden: nog { $count } gesprekken
    }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = Downloads

## The loading screen, while the first load waits for the server.

app-loading-slow = De mailserver doet er even over om te antwoorden: een grote postbus kan de eerste keer een paar minuten duren. Nimbra blijft het zelf proberen; je hoeft niets te doen.
app-loading-rate-limited = De maildienst vroeg Nimbra om even rustiger aan te doen. Nimbra blijft het zelf proberen; je hoeft niets te doen.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit). { $account } is its address.
app-cooldown-card = Synchronisatie gepauzeerd voor { $account }: limiet van de maildienst bereikt
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = Opnieuw proberen over { $time }
# The same, once the wait is over and it is being checked.
app-cooldown-now = Opnieuw proberen…
# The notification when that starts.
app-cooldown-title = Synchronisatie gepauzeerd
app-cooldown-body = { $account } heeft de limiet van zijn maildienst bereikt. Nimbra probeert het zelf opnieuw over { $time }.
