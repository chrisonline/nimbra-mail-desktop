# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Terminé
reading-delete = Supprimer
reading-mark-done = Marquer comme terminé
reading-snooze = Reporter
reading-star = Suivre
reading-remove-star = Ne plus suivre
reading-add-label = Ajouter un libellé
reading-move-to = Déplacer vers
reading-move-to-trash = Placer dans la corbeille
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Supprimer le brouillon
reading-more-actions = Plus d’actions
reading-back-to-list = Retour à la liste
reading-toggle-list = Afficher ou masquer la liste des messages
reading-edit-draft = Modifier le brouillon
reading-edit-draft-tip = Ouvrir ce brouillon dans l’éditeur
reading-previous-thread = Conversation précédente
reading-next-thread = Conversation suivante

## A message's header

reading-reply-to-message = Répondre à ce message
reading-reply-all-to-message = Répondre à tous pour ce message
reading-forward-message = Transférer ce message
reading-text-size = Taille du texte
reading-message-actions = Plus d’actions pour ce message
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Jusqu’au { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = à { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = à { $first }, { $second } et { $n } autres
reading-to-you = à vous
reading-to-undisclosed = à des destinataires non divulgués
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = moi
# The sender, when it is one of the user's own addresses without a name.
reading-me = Moi

## The details card under a message's header

reading-field-from = De
reading-field-to = À
reading-field-cc = Cc
reading-field-reply-to = Répondre à
reading-field-date = Date
# The header as text, copied by "Copy all": one line each.
reading-copied-from = De : { $value }
reading-copied-to = À : { $value }
reading-copied-cc = Cc : { $value }
reading-copied-reply-to = Répondre à : { $value }
reading-copied-date = Date : { $value }
# A pill beside the user's own address.
reading-you = Vous
reading-copied = Copié
reading-copy-all = Tout copier
reading-copy-address = Copier l’adresse
reading-copy-date = Copier la date
reading-code = Code de vérification
reading-copy-code = Copier le code

## Attachments

reading-quick-look = Coup d’œil
reading-show-in-folder = Afficher dans le dossier
reading-add-to-calendar = Ajouter au calendrier
reading-event-all-day = Toute la journée
reading-event-range = { $start } – { $end }
reading-event-cancelled = Annulé
reading-event-join = Rejoindre
reading-event-copy-phone = Copier le numéro
reading-saved = Enregistré
reading-save-ask = Enregistrer…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Enregistré dans { $folder }
reading-save-to = Enregistrer dans { $folder }
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = FICHIER
reading-attachments-need-account = Les pièces jointes nécessitent un compte connecté.
reading-preview-failed = Impossible d’afficher l’aperçu du fichier : { $error }
reading-save-failed = Impossible d’enregistrer la pièce jointe : { $error }
reading-ask-save-failed = Impossible de demander où enregistrer : { $error }
reading-download-failed = Impossible de récupérer la pièce jointe : { $error }
reading-open-not-what-it-says = Cette pièce jointe n’est pas ce que son nom indique, elle n’a donc pas été ouverte.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = { $folder } est introuvable, le fichier a donc été enregistré dans Téléchargements.

## The thread

reading-remove-label = Retirer le libellé
reading-in-trash-own-server = Dans la corbeille. Votre serveur de messagerie peut le supprimer au bout d’un moment.
reading-in-trash-gmail = Dans la corbeille. Gmail le supprime définitivement après 30 jours.
reading-restore = Restaurer
reading-in-spam = Ce message est dans Spam. Méfiez-vous de ses liens et pièces jointes.
reading-not-spam = Pas un spam
reading-unsubscribe = Se désabonner
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Ouvre { $host } dans votre navigateur pour vous désabonner
reading-unsubscribe-opens-page = Ouvre la page de la liste dans votre navigateur pour vous désabonner
reading-unsubscribe-prepares = Prépare un e-mail de désabonnement à envoyer
reading-unsubscribe-invalid = L’adresse de désabonnement de cette liste n’est pas valide.
reading-unsubscribe-busy = Terminez ou fermez ce que vous rédigez, puis cliquez à nouveau sur Se désabonner.
reading-expand-all = Tout développer
reading-collapse-all = Tout réduire
# The button on a reply's quoted history.
reading-quoted-show = Afficher le contenu masqué
reading-quoted-hide = Masquer le contenu développé
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } message hors de la corbeille
       *[other] { $n } messages hors de la corbeille
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } message hors de Spam
       *[other] { $n } messages hors de Spam
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } message supprimé
       *[other] { $n } messages supprimés
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } message dans Spam
       *[other] { $n } messages dans Spam
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } message dans la corbeille ou Spam
       *[other] { $n } messages dans la corbeille ou Spam
    }
reading-aside-show = Afficher
reading-message-deleted = Supprimé
reading-message-in-spam = Dans le spam
reading-aside-hide = Masquer
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } message masqué
       *[other] { $n } messages masqués
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = de { $names }
reading-senders-two = { $a } et { $b }
reading-senders-three = { $a }, { $b } et { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } et { $n } autre
       *[other] { $a }, { $b } et { $n } autres
    }

## A message's body

reading-long-message = Ce message est long, la suite n’est donc pas affichée.
reading-show-whole-message = Afficher le message entier
reading-images-hidden = Les images distantes sont masquées pour protéger votre vie privée.
reading-load-images = Charger les images
reading-images-off = Les images sont masquées en mode lecture.
reading-show-images = Afficher les images
reading-images-shown = Les images sont affichées en mode lecture.
reading-hide-images = Masquer les images
reading-images-always-from = Toujours de { $sender }
reading-images-unverified = Nimbra n’a pas pu vérifier cet expéditeur.
reading-images-failed = Cet e-mail n’a pas passé la vérification de son expéditeur, ses images ne se chargeront donc pas automatiquement.
# An image that is not shown, with its description.
reading-image-alt = Image : { $alt }
reading-no-content = Aucun contenu
reading-load-failed = Impossible de charger ce message.
reading-show-failed = Impossible d’afficher ce message.
reading-try-again = Réessayer
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Résumé
reading-brief-from =
    { $n ->
        [one] de { $n } message
       *[other] de { $n } messages
    }

## Notices

reading-no-html = Ce message n’a pas de version HTML à afficher.
reading-original-unavailable = L’affichage de l’original n’est pas disponible sur ce système.
reading-still-loading = Le message est encore en cours de chargement. Réessayez dans un instant.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Imprimé depuis Nimbra le { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Conversation · { $n } message
       *[other] Conversation · { $n } messages
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Message { $place } sur { $n }
reading-print-message = Message
reading-print-no-subject = (sans objet)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = à { $names }
reading-print-cc = cc { $names }
reading-print-opened-pdf = Ce bureau n’a pas de fenêtre d’impression : le document s’est ouvert en PDF. Imprimez-le depuis là.
reading-print-failed = Impossible de préparer les pages pour l’impression. Réessayez dans un instant.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Ce message est trop volumineux pour être affiché ici.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } o
reading-size-kb = { $size } Ko
reading-size-mb = { $size } Mo
reading-size-gb = { $size } Go
reading-size-tb = { $size } To
reading-smime-signed = Signé
reading-smime-signed-encrypted = Signé et chiffré
reading-smime-unverified = Signature non vérifiée
reading-smime-mismatch = Signataire différent
reading-smime-invalid = Signature non valide
reading-smime-encrypted = Chiffré
reading-smime-locked = Impossible à déchiffrer
reading-smime-trusted-detail = La signature est valide et son certificat est approuvé. Le message n’a pas changé depuis sa signature.
reading-smime-unverified-detail = La signature est valide, mais son certificat provient d’une autorité à laquelle votre { -device } ne fait pas confiance.
reading-smime-mismatch-detail = La signature est valide, mais son certificat concerne une autre adresse que celle de l’expéditeur.
reading-smime-invalid-detail = Le message a changé après sa signature, ou la signature est endommagée.
reading-smime-encrypted-detail = Ce message a été chiffré pour vous, et déchiffré sur votre { -device }.
reading-smime-locked-detail = Ce message est chiffré pour un certificat qui n’est pas sur votre { -device }. Importez-le dans Réglages pour le lire.

reading-view-eml = Afficher la source
reading-source-title = Source du message
reading-source-tab-full = Message complet
reading-source-tab-headers = En-têtes
reading-source-copy-eml = Copier la source
reading-source-copy-headers = Copier les en-têtes
reading-source-save-eml = Enregistrer la source
reading-source-loading = Chargement de la source…
reading-source-unavailable = La source n’est pas disponible pour ce message.
reading-source-failed = Impossible de charger la source : { $error }
reading-source-truncated = Affichage des 256 premiers Ko pour garder l’interface fluide. Utilisez Copier la source ou Enregistrer la source pour le message complet.
reading-source-too-large = Ce message dépasse 10 Mo et n’a pas été copié dans le presse-papiers. Utilisez Enregistrer la source.
reading-source-copied = Source copiée
reading-source-saved = Enregistré : { $name }
