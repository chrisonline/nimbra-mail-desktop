# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = Afficher
app-cancel = Annuler
app-settings-window = Réglages

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = Nimbra n’a pas pu lire votre connexion dans { -secrets }. Rien n’a été supprimé et votre session reste ouverte. Réessayez, et autorisez l’accès si { $os ->
        [linux] votre bureau
       *[other] { -os }
    } vous le demande.
app-keychain-waiting = { $os ->
        [linux] Votre bureau
       *[other] { -os }
    } vous demande peut-être votre mot de passe ou une autorisation, parfois derrière une autre fenêtre. Nimbra continue dès qu’il a une réponse.
app-store-unavailable = Nimbra n’a pas pu ouvrir ce qu’il conserve sur votre { -device }. Rien n’a été supprimé. Autorisez l’accès { $os ->
        [macos] au trousseau
        [windows] au Gestionnaire d’identification
       *[linux] au trousseau de connexion
    } et rouvrez Nimbra.
app-keyring-unavailable = Nimbra ne peut ni enregistrer ni lire votre connexion : le trousseau de connexion n’a pas démarré. Installez ou démarrez un trousseau qui offre le Secret Service, comme GNOME Keyring, KWallet ou KeePassXC, puis réessayez.

## Mailbox names, as titles.

app-view-all-inboxes = Toutes les boîtes de réception
app-view-inbox = Boîte de réception
app-view-primary = Principale
app-view-updates = Notifications
app-view-promotions = Promotions
app-view-social = Réseaux sociaux
app-view-starred = Suivis
app-view-snoozed = Reportés
app-view-reminders = Rappels
app-view-scheduled = Programmés
app-view-drafts = Brouillons
app-view-sent = Envoyés
app-view-done = Terminés
app-view-all-mail = Tous les messages
app-view-important = Important
app-view-spam = Spam
app-view-trash = Corbeille
app-view-search = Recherche
# A label whose name is not known yet.
app-view-label = Libellé

## Search fields.

app-search-placeholder = Rechercher
app-finder-placeholder = Rechercher messages, personnes et objets
app-palette-placeholder = Tapez une commande, une boîte ou des mots à rechercher
app-label-name = Nom du libellé

## Notices.

app-list-changed = La liste a changé entre-temps, rien n’a donc été fait.
# { $whose } is the account’s address.
app-other-sign-in-expired = La connexion de { $whose } a expiré. Passez à ce compte pour vous reconnecter.
app-another-sign-in-expired = La connexion d’un autre compte a expiré. Passez à ce compte pour vous reconnecter.
app-microsoft-expired = Votre connexion Microsoft a expiré. Reconnectez-vous pour continuer.
app-password-refused = Le serveur n’accepte plus le mot de passe de ce compte. Reconnectez-vous pour continuer.
app-token-refused = Le serveur n’accepte plus le jeton d’API de ce compte. Reconnectez-vous pour continuer.
app-google-expired = Votre connexion Google a expiré. Reconnectez-vous pour continuer.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [one] Supprimer définitivement ?
       *[other] Supprimer définitivement { $n } conversations ?
    }
app-delete-forever-body = Elles sont supprimées du serveur pour de bon. Cette action est irréversible.
app-delete-forever = Supprimer définitivement
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = Autoriser { $name } ?
app-allow-assistant-body = { $name } souhaite utiliser les outils d’assistant de Nimbra. Il ne peut accéder qu’aux comptes que vous activez dans Réglages › Assistants MCP, et Nimbra vous demande avant tout envoi. Le courrier qu’il lit est transmis au fournisseur de cet assistant.
app-allow-assistant = Autoriser
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = Envoyer pour { $name } ?
app-assistant-send-body = { $name } a rédigé ce message depuis { $account }. Envoyez-le tel quel ou modifiez-le d’abord. Vous pouvez encore annuler pendant quelques secondes après l’envoi.
app-assistant-send = Envoyer
app-assistant-edit = Modifier
app-assistant-send-new = nouveau
app-assistant-send-from = De
app-assistant-send-to = À
app-assistant-send-cc = Cc
app-assistant-send-bcc = Cci
app-assistant-send-subject = Objet
app-assistant-send-files = Fichiers
app-assistant-sending = Envoi pour { $name }…
app-assistant-unsent = Non envoyé. Le brouillon est toujours dans Brouillons.
app-full-access-title = Une autorisation de plus
app-full-access-body = La suppression définitive demande l’accès complet de Google à votre courrier, que Nimbra ne demande qu’en cas de besoin. Google s’ouvre dans votre navigateur pour l’autoriser ; rien n’est supprimé avant votre accord.
app-full-access-continue = Continuer dans le navigateur
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] Vider le spam ?
       *[trash] Vider la corbeille ?
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [one] Tout le contenu du spam est supprimé du serveur pour de bon. Cette action est irréversible.
           *[other] Tout le contenu du spam est supprimé du serveur pour de bon, dans les { $n } comptes. Cette action est irréversible.
        }
       *[trash] { $n ->
            [one] Tout le contenu de la corbeille est supprimé du serveur pour de bon. Cette action est irréversible.
           *[other] Tout le contenu de la corbeille est supprimé du serveur pour de bon, dans les { $n } comptes. Cette action est irréversible.
        }
    }
app-empty-bin = { $bin ->
        [spam] Vider le spam
       *[trash] Vider la corbeille
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = Supprimer « { $name } » ?
app-delete-folder-body = C’est un dossier sur le serveur de ce compte : il est supprimé avec les messages qu’il contient.
app-delete-label-body = Le libellé est retiré de Gmail. Les messages qui le portaient restent où ils sont.
app-delete-proton-label-body = Le libellé est retiré de Proton Mail. Les messages qui le portaient restent où ils sont.
app-delete-proton-folder-body = Le dossier est retiré de Proton Mail. Les messages qu’il contient restent dans « Tous les messages ».
app-delete-folder = Supprimer le dossier
app-delete-label = Supprimer le libellé
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [one] Il est retiré de ce compte :
       *[other] { $n } comptes l’ont. Choisissez ceux dont le retirer :
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = Se reconnecter
app-status-sign-in = Se connecter
app-status-microsoft-ended = Microsoft a mis fin à la connexion de ce compte. Nimbra ouvre Microsoft dans votre navigateur pour vous reconnecter.
app-status-waiting-microsoft = En attente de Microsoft
app-status-waiting-google = En attente de Google
app-status-finish-in-browser = Terminez la connexion dans votre navigateur, puis revenez ici.
app-status-google-app-password = Google n’accepte plus le mot de passe d’application de ce compte. Reconnectez-vous avec un nouveau.
app-status-jmap-password = Le serveur n’accepte plus le mot de passe de ce compte. Reconnectez-vous, ou utilisez un mot de passe d’application ou une clé d’API si le serveur en propose.
app-status-jmap-token = Le serveur n’accepte plus le jeton d’API de ce compte. Reconnectez-vous avec un nouveau.
app-status-own-servers = Le serveur de messagerie n’accepte plus le mot de passe de ce compte. Reconnectez-vous, ou utilisez un mot de passe d’application si le compte a la validation en deux étapes.
app-status-connect = Connectez votre boîte de réception
app-status-first-gmail = Ajoutez Gmail avec un mot de passe d’application de votre compte Google, ou toute autre adresse. Votre courrier reste sur votre { -device }, chiffré.
app-status-add-gmail = Ajouter Gmail
app-status-google = Nimbra ouvre Google dans votre navigateur pour vous connecter. Il peut lire et archiver votre courrier, et envoyer ce que vous écrivez. Avant de supprimer définitivement des messages, il demande d’abord votre autorisation à Google.
app-status-connect-gmail = Connecter Gmail
app-status-failed = Un problème est survenu
app-status-try-again = Réessayer
app-status-waiting-secrets = { $os ->
        [macos] En attente du trousseau
        [windows] En attente du Gestionnaire d’identification
       *[linux] En attente du trousseau de connexion
    }
app-status-fetching = Récupération de votre boîte de réception
app-status-few-seconds = Cela prend quelques secondes.
app-welcome-private = Nimbra se connecte auprès de votre fournisseur. Votre courrier reste sur votre { -device }, chiffré.
app-status-other-address = Utiliser une autre adresse
app-google-before = Déjà connecté avec Google ?
app-use-google-sign-in = Se connecter avec Google
app-google-stuck = Bloqué sur la page de Google ?
app-use-app-password = Utiliser un mot de passe d’application

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = Les notifications fonctionnent.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
        [one] { $n } autre nouveau message
       *[other] { $n } autres nouveaux messages
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = Pas encore de réponse
app-mailbox-back-from-snooze = De retour après report
app-mailbox-not-checked = { $n ->
        [one] { $n } compte n’a pas pu être relevé ; voici les autres.
       *[other] { $n } comptes n’ont pas pu être relevés ; voici les autres.
    }
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = Le brouillon n’a pas été supprimé : { $error }
app-mailbox-account-offline = Ce compte est hors ligne. La modification sera faite à son retour.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = Ajoutez un compte d’où envoyer le message, ou copiez plutôt le rapport.
app-diagnostics-composing = Terminez ou fermez le message en cours, puis réessayez.
app-diagnostics-not-opened = Le message n’a pas pu être ouvert. Copiez plutôt le rapport.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    Que s’est-il passé, et que faisiez-vous ?{"\u000A"}{"\u000A"}{"\u000A"}Le rapport de diagnostic est joint. Il ne contient ni messages, ni adresses, ni mots de passe.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = Suggère des adresses, trouve des personnes dans la recherche et affiche leurs photos, à partir des contacts de ce Mac. Rien n’est envoyé nulle part.
app-contacts-restricted = Contacts Apple n’est pas disponible sur ce Mac.
app-contacts-denied = Nimbra n’est pas autorisé à lire vos contacts. Vous pouvez l’autoriser dans Réglages Système.
app-contacts-not-asked = Nimbra a besoin de votre autorisation pour lire vos contacts.
app-contacts-waiting = En attente de la demande d’accès de macOS.
app-contacts-not-read = Vos contacts n’ont pas pu être lus.
app-contacts-reading = Lecture de vos contacts.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] Aucun contact avec une adresse e-mail sur ce Mac.
        [one] { $count } contact avec une adresse e-mail.
       *[other] { $count } contacts avec une adresse e-mail.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = Conservé jusqu’en { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
        [one] Remplissage : { $count } conversation pour l’instant
       *[other] Remplissage : { $count } conversations pour l’instant
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
        [one] Téléchargement des messages : { $count } conversation restante
       *[other] Téléchargement des messages : { $count } conversations restantes
    }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = Téléchargements

## The loading screen, while the first load waits for the server.

app-loading-slow = Le serveur de messagerie met du temps à répondre : une grande boîte peut prendre quelques minutes la première fois. Nimbra continue d’essayer de lui-même ; vous n’avez rien à faire.
app-loading-rate-limited = Le service de messagerie a demandé à Nimbra de ralentir un instant. Il continue d’essayer de lui-même ; vous n’avez rien à faire.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit). { $account } is its address.
app-cooldown-card = Synchronisation suspendue pour { $account } : limite du service de messagerie atteinte
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = Nouvel essai dans { $time }
# The same, once the wait is over and it is being checked.
app-cooldown-now = Nouvel essai…
# The notification when that starts.
app-cooldown-title = Synchronisation suspendue
app-cooldown-body = { $account } a atteint la limite de son service de messagerie. Nimbra réessaie de lui-même dans { $time }.
