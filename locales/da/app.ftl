# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = Vis
app-cancel = Annuller
app-settings-window = Indstillinger

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = Nimbra kunne ikke læse dit login fra { -secrets }. Intet blev slettet, og du er stadig logget ind. Prøv igen, og tillad adgang, hvis { $os ->
        [linux] dit skrivebord
       *[other] { -os }
    } spørger.
app-keychain-waiting = { $os ->
        [linux] Dit skrivebord
       *[other] { -os }
    } beder måske om din adgangskode eller om tilladelse, måske bag et andet vindue. Nimbra fortsætter, så snart der kommer et svar.
app-store-unavailable = Nimbra kunne ikke åbne det, den gemmer på denne { -device }. Intet blev slettet. Giv adgang til { $os ->
        [macos] nøgleringen
        [windows] Legitimationsstyring
       *[linux] nøgleringen
    }, og åbn Nimbra igen.
app-keyring-unavailable = Nimbra kan ikke gemme eller læse dit login: nøgleringen startede ikke. Installer eller start en, der tilbyder Secret Service, fx GNOME Keyring, KWallet eller KeePassXC, og prøv igen.

## Mailbox names, as titles.

app-view-all-inboxes = Alle indbakker
app-view-inbox = Indbakke
app-view-primary = Primær
app-view-updates = Opdateringer
app-view-promotions = Kampagner
app-view-social = Socialt
app-view-starred = Stjernemarkeret
app-view-snoozed = Udsat
app-view-reminders = Påmindelser
app-view-scheduled = Planlagt
app-view-drafts = Kladder
app-view-sent = Sendt
app-view-done = Færdig
app-view-all-mail = Alle mails
app-view-important = Vigtigt
app-view-spam = Spam
app-view-trash = Papirkurv
app-view-search = Søg
# A label whose name is not known yet.
app-view-label = Etiket

## Search fields.

app-search-placeholder = Søg i mail
app-finder-placeholder = Søg i mail, personer og emner
app-palette-placeholder = Skriv en kommando, en postkasse eller ord at søge efter
app-label-name = Etiketnavn

## Notices.

app-list-changed = Listen ændrede sig imens, så intet blev gjort.
# { $whose } is the account’s address.
app-other-sign-in-expired = Login for { $whose } er udløbet. Skift til kontoen for at oprette forbindelse igen.
app-another-sign-in-expired = Login for en anden konto er udløbet. Skift til den for at oprette forbindelse igen.
app-microsoft-expired = Dit Microsoft-login er udløbet. Log ind igen for at fortsætte.
app-password-refused = Serveren godtager ikke længere kontoens adgangskode. Log ind igen for at fortsætte.
app-token-refused = Serveren godtager ikke længere kontoens API-token. Log ind igen for at fortsætte.
app-google-expired = Dit Google-login er udløbet. Opret forbindelse igen for at fortsætte.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [one] Slet permanent?
       *[other] Slet { $n } permanent?
    }
app-delete-forever-body = De slettes permanent fra serveren. Det kan ikke fortrydes.
app-delete-forever = Slet permanent
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = Tillad { $name }?
app-allow-assistant-body = { $name } vil bruge Nimbras assistentværktøjer. Den kan kun nå de konti, du slår til i Indstillinger › Assistenter MCP, og Nimbra spørger dig, før noget sendes. Mail, den læser, går til assistentens udbyder.
app-allow-assistant = Tillad
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = Send for { $name }?
app-assistant-send-body = { $name } skrev denne besked fra { $account }. Send den, som den er, eller rediger den først. Du kan stadig fortryde i nogle sekunder efter afsendelsen.
app-assistant-send = Send
app-assistant-edit = Rediger
app-assistant-send-new = ny
app-assistant-send-from = Fra
app-assistant-send-to = Til
app-assistant-send-cc = Cc
app-assistant-send-bcc = Bcc
app-assistant-send-subject = Emne
app-assistant-send-files = Filer
app-assistant-sending = Sender for { $name }…
app-assistant-unsent = Ikke sendt. Kladden ligger stadig i Kladder.
app-full-access-title = Én tilladelse mere
app-full-access-body = Permanent sletning kræver fuld adgang til din mail hos Google, og den beder Nimbra først om, når der er brug for den. Google åbner i din browser, så du kan give adgang; intet slettes, før du gør det.
app-full-access-continue = Fortsæt i browseren
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] Tøm Spam?
       *[trash] Tøm papirkurven?
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [one] Alt i Spam slettes permanent fra serveren. Det kan ikke fortrydes.
           *[other] Alt i Spam slettes permanent fra serveren, i alle { $n } konti. Det kan ikke fortrydes.
        }
       *[trash] { $n ->
            [one] Alt i papirkurven slettes permanent fra serveren. Det kan ikke fortrydes.
           *[other] Alt i papirkurven slettes permanent fra serveren, i alle { $n } konti. Det kan ikke fortrydes.
        }
    }
app-empty-bin = { $bin ->
        [spam] Tøm Spam
       *[trash] Tøm papirkurven
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = Slet “{ $name }”?
app-delete-folder-body = Det er en mappe på kontoens server: den slettes sammen med mailen i den.
app-delete-label-body = Etiketten fjernes fra Gmail. Mailen, den sad på, bliver, hvor den er.
app-delete-proton-label-body = Etiketten fjernes fra Proton Mail. Mailen, den sad på, bliver, hvor den er.
app-delete-proton-folder-body = Mappen fjernes fra Proton Mail. Mailen i den bliver i “Alle mails”.
app-delete-folder = Slet mappe
app-delete-label = Slet etiket
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [one] Den fjernes fra denne konto:
       *[other] { $n } konti har den. Vælg dem, den skal fjernes fra:
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = Log ind igen
app-status-sign-in = Log ind
app-status-microsoft-ended = Microsoft har afsluttet kontoens login. Nimbra åbner Microsoft i din browser, så du kan logge ind igen.
app-status-waiting-microsoft = Venter på Microsoft
app-status-waiting-google = Venter på Google
app-status-finish-in-browser = Gør login færdigt i din browser, og kom så tilbage hertil.
app-status-google-app-password = Google godtager ikke længere kontoens app-adgangskode. Log ind igen med en ny.
app-status-jmap-password = Serveren godtager ikke længere kontoens adgangskode. Log ind igen, eller brug en app-adgangskode eller API-nøgle, hvis serveren laver dem.
app-status-jmap-token = Serveren godtager ikke længere kontoens API-token. Log ind igen med et nyt.
app-status-own-servers = Mailserveren godtager ikke længere kontoens adgangskode. Log ind igen, eller brug en app-adgangskode, hvis kontoen har totrinslogin.
app-status-connect = Forbind din indbakke
app-status-first-gmail = Tilføj Gmail med en app-adgangskode fra din Google-konto, eller en hvilken som helst anden adresse. Din mail bliver på denne { -device }, krypteret.
app-status-add-gmail = Tilføj Gmail
app-status-google = Nimbra åbner Google i din browser, så du kan logge ind. Den kan læse og arkivere din mail og sende det, du skriver. Før mail slettes permanent, beder den Google om din tilladelse.
app-status-connect-gmail = Forbind Gmail
app-status-failed = Noget gik galt
app-status-try-again = Prøv igen
app-status-waiting-secrets = { $os ->
        [macos] Venter på nøgleringen
        [windows] Venter på Legitimationsstyring
       *[linux] Venter på nøgleringen
    }
app-status-fetching = Henter din indbakke
app-status-few-seconds = Det tager nogle få sekunder.
app-welcome-private = Nimbra logger ind hos din udbyder. Din mail bliver på denne { -device }, krypteret.
app-status-other-address = Brug en anden adresse
app-google-before = Logget ind med Google før?
app-use-google-sign-in = Brug Google-login
app-google-stuck = Sidder du fast på Googles side?
app-use-app-password = Brug en app-adgangskode

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = Notifikationer virker.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
        [one] { $n } ny besked mere
       *[other] { $n } nye beskeder mere
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = Intet svar endnu
app-mailbox-back-from-snooze = Tilbage fra udsættelse
app-mailbox-not-checked = { $n ->
        [one] { $n } konto kunne ikke tjekkes; resten vises.
       *[other] { $n } konti kunne ikke tjekkes; resten vises.
    }
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = Kladden blev ikke slettet: { $error }
app-mailbox-account-offline = Den konto er offline. Ændringen foretages, når den er tilbage.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = Tilføj en konto at sende mail fra, eller kopiér rapporten i stedet.
app-diagnostics-composing = Gør den besked, du skriver, færdig, eller luk den, og prøv så igen.
app-diagnostics-not-opened = Beskeden kunne ikke åbnes. Kopiér rapporten i stedet.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    Hvad skete der, og hvad var du i gang med?{"\u000A"}{"\u000A"}{"\u000A"}Diagnoserapporten er vedhæftet. Den indeholder ingen mail, adresser eller adgangskoder.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = Foreslår adresser, finder personer i søgning og viser deres billeder ud fra kontakterne på denne Mac. Intet sendes nogen steder hen.
app-contacts-restricted = Apple Kontakter er ikke tilgængelig på denne Mac.
app-contacts-denied = Nimbra har ikke tilladelse til at læse dine kontakter. Du kan give tilladelse i Systemindstillinger.
app-contacts-not-asked = Nimbra skal have din tilladelse til at læse dine kontakter.
app-contacts-waiting = Venter på, at macOS beder dig om adgang.
app-contacts-not-read = Dine kontakter kunne ikke læses.
app-contacts-reading = Læser dine kontakter.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] Ingen kontakter med en e-mailadresse på denne Mac.
        [one] { $count } kontakt med en e-mailadresse.
       *[other] { $count } kontakter med en e-mailadresse.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = Gemt til og med { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
        [one] Udfylder: { $count } samtale indtil videre
       *[other] Udfylder: { $count } samtaler indtil videre
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
        [one] Henter beskeder: { $count } samtale tilbage
       *[other] Henter beskeder: { $count } samtaler tilbage
    }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = Overførsler

## The loading screen, while the first load waits for the server.

app-loading-slow = Mailserveren er længe om at svare: en stor postkasse kan tage nogle minutter første gang. Nimbra bliver selv ved med at prøve; du skal ikke gøre noget.
app-loading-rate-limited = Mailtjenesten bad Nimbra om at sætte farten ned et øjeblik. Den bliver selv ved med at prøve; du skal ikke gøre noget.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit). { $account } is its address.
app-cooldown-card = Synkronisering sat på pause for { $account }: mailtjenestens grænse er nået
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = Prøver igen om { $time }
# The same, once the wait is over and it is being checked.
app-cooldown-now = Prøver igen…
# The notification when that starts.
app-cooldown-title = Synkronisering sat på pause
app-cooldown-body = { $account } har nået sin mailtjenestes grænse. Nimbra prøver selv igen om { $time }.
