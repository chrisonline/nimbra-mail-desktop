# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Ολοκλήρωση
reading-delete = Διαγραφή
reading-mark-done = Ολοκλήρωση
reading-snooze = Αναβολή
reading-star = Αστέρι
reading-remove-star = Αφαίρεση αστεριού
reading-add-label = Προσθήκη ετικέτας
reading-move-to = Μετακίνηση σε
reading-move-to-trash = Μετακίνηση στον Κάδο
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Απόρριψη πρόχειρου
reading-more-actions = Περισσότερες ενέργειες
reading-back-to-list = Πίσω στη λίστα
reading-toggle-list = Εμφάνιση ή απόκρυψη της λίστας μηνυμάτων
reading-edit-draft = Επεξεργασία πρόχειρου
reading-edit-draft-tip = Άνοιγμα αυτού του πρόχειρου στον επεξεργαστή
reading-previous-thread = Προηγούμενη συζήτηση
reading-next-thread = Επόμενη συζήτηση

## A message's header

reading-reply-to-message = Απάντηση σε αυτό το μήνυμα
reading-reply-all-to-message = Απάντηση σε όλους σε αυτό το μήνυμα
reading-forward-message = Προώθηση αυτού του μηνύματος
reading-text-size = Μέγεθος κειμένου
reading-message-actions = Περισσότερες ενέργειες για αυτό το μήνυμα
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Έως { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = προς { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = προς { $first }, { $second } και { $n } ακόμη
reading-to-you = προς εσάς
reading-to-undisclosed = προς μη γνωστοποιημένους παραλήπτες
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = εμένα
# The sender, when it is one of the user's own addresses without a name.
reading-me = Εγώ

## The details card under a message's header

reading-field-from = Από
reading-field-to = Προς
reading-field-cc = Κοιν.
reading-field-reply-to = Απάντηση σε
reading-field-date = Ημερομηνία
# The header as text, copied by "Copy all": one line each.
reading-copied-from = Από: { $value }
reading-copied-to = Προς: { $value }
reading-copied-cc = Κοιν.: { $value }
reading-copied-reply-to = Απάντηση σε: { $value }
reading-copied-date = Ημερομηνία: { $value }
# A pill beside the user's own address.
reading-you = Εσείς
reading-copied = Αντιγράφηκε
reading-copy-all = Αντιγραφή όλων
reading-copy-address = Αντιγραφή διεύθυνσης
reading-copy-date = Αντιγραφή ημερομηνίας
reading-code = Κωδικός επαλήθευσης
reading-copy-code = Αντιγραφή κωδικού

## Attachments

reading-quick-look = Γρήγορη ματιά
reading-show-in-folder = Εμφάνιση σε φάκελο
reading-add-to-calendar = Προσθήκη στο ημερολόγιο
reading-event-all-day = Ολοήμερο
reading-event-range = { $start } – { $end }
reading-event-cancelled = Ακυρώθηκε
reading-event-join = Συμμετοχή
reading-event-copy-phone = Αντιγραφή αριθμού
reading-saved = Αποθηκεύτηκε
reading-save-ask = Αποθήκευση…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Αποθηκεύτηκε σε: { $folder }
reading-save-to = Αποθήκευση σε: { $folder }
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = ΑΡΧΕΙΟ
reading-attachments-need-account = Τα συνημμένα χρειάζονται συνδεδεμένο λογαριασμό.
reading-preview-failed = Δεν ήταν δυνατή η προεπισκόπηση του αρχείου: { $error }
reading-save-failed = Δεν ήταν δυνατή η αποθήκευση του συνημμένου: { $error }
reading-ask-save-failed = Δεν ήταν δυνατή η ερώτηση για τη θέση αποθήκευσης: { $error }
reading-download-failed = Δεν ήταν δυνατή η λήψη του συνημμένου: { $error }
reading-open-not-what-it-says = Αυτό το συνημμένο δεν είναι αυτό που λέει το όνομά του, γι’ αυτό δεν άνοιξε.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = Ο φάκελος «{ $folder }» δεν υπάρχει, οπότε αποθηκεύτηκε στις Λήψεις.

## The thread

reading-remove-label = Αφαίρεση ετικέτας
reading-in-trash-own-server = Στον Κάδο. Ο διακομιστής αλληλογραφίας σας μπορεί να το διαγράψει μετά από λίγο καιρό.
reading-in-trash-gmail = Στον Κάδο. Το Gmail το διαγράφει οριστικά μετά από 30 ημέρες.
reading-restore = Επαναφορά
reading-in-spam = Αυτό το μήνυμα βρίσκεται στα Ανεπιθύμητα. Προσέξτε τους συνδέσμους και τα συνημμένα του.
reading-not-spam = Δεν είναι ανεπιθύμητο
reading-unsubscribe = Κατάργηση εγγραφής
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Ανοίγει το { $host } στο πρόγραμμα περιήγησης για κατάργηση εγγραφής
reading-unsubscribe-opens-page = Ανοίγει τη σελίδα της λίστας στο πρόγραμμα περιήγησης για κατάργηση εγγραφής
reading-unsubscribe-prepares = Ετοιμάζει ένα email κατάργησης εγγραφής για να το στείλετε
reading-unsubscribe-invalid = Η διεύθυνση κατάργησης εγγραφής αυτής της λίστας δεν είναι έγκυρη.
reading-unsubscribe-busy = Ολοκληρώστε ή κλείστε ό,τι γράφετε και κάντε ξανά κλικ στην «Κατάργηση εγγραφής».
reading-expand-all = Ανάπτυξη όλων
reading-collapse-all = Σύμπτυξη όλων
# The button on a reply's quoted history.
reading-quoted-show = Εμφάνιση περικομμένου περιεχομένου
reading-quoted-hide = Απόκρυψη αναπτυγμένου περιεχομένου
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } μήνυμα εκτός Κάδου
       *[other] { $n } μηνύματα εκτός Κάδου
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } μήνυμα εκτός Ανεπιθύμητων
       *[other] { $n } μηνύματα εκτός Ανεπιθύμητων
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } διαγραμμένο μήνυμα
       *[other] { $n } διαγραμμένα μηνύματα
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } μήνυμα στα Ανεπιθύμητα
       *[other] { $n } μηνύματα στα Ανεπιθύμητα
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } μήνυμα στον Κάδο ή στα Ανεπιθύμητα
       *[other] { $n } μηνύματα στον Κάδο ή στα Ανεπιθύμητα
    }
reading-aside-show = Εμφάνιση
reading-message-deleted = Διαγράφηκε
reading-message-in-spam = Στα ανεπιθύμητα
reading-aside-hide = Απόκρυψη
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } κρυμμένο μήνυμα
       *[other] { $n } κρυμμένα μηνύματα
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = από { $names }
reading-senders-two = { $a } και { $b }
reading-senders-three = { $a }, { $b } και { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } και { $n } ακόμη
       *[other] { $a }, { $b } και { $n } ακόμη
    }

## A message's body

reading-long-message = Αυτό το μήνυμα είναι μεγάλο, οπότε το υπόλοιπο δεν εμφανίζεται.
reading-show-whole-message = Εμφάνιση ολόκληρου του μηνύματος
reading-images-hidden = Οι απομακρυσμένες εικόνες αποκρύπτονται για την προστασία του απορρήτου σας.
reading-load-images = Φόρτωση εικόνων
reading-images-off = Οι εικόνες αποκρύπτονται στην προβολή ανάγνωσης.
reading-show-images = Εμφάνιση εικόνων
reading-images-shown = Οι εικόνες εμφανίζονται στην προβολή ανάγνωσης.
reading-hide-images = Απόκρυψη εικόνων
reading-images-always-from = Πάντα από { $sender }
reading-images-unverified = Το Nimbra δεν μπόρεσε να επαληθεύσει αυτόν τον αποστολέα.
reading-images-failed = Αυτό το email δεν πέρασε τον έλεγχο του αποστολέα του, οπότε οι εικόνες του δεν φορτώνονται αυτόματα.
# An image that is not shown, with its description.
reading-image-alt = Εικόνα: { $alt }
reading-no-content = Χωρίς περιεχόμενο
reading-load-failed = Δεν ήταν δυνατή η φόρτωση αυτού του μηνύματος.
reading-show-failed = Δεν ήταν δυνατή η εμφάνιση αυτού του μηνύματος.
reading-try-again = Δοκιμάστε ξανά
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Σύνοψη
reading-brief-from =
    { $n ->
        [one] από { $n } μήνυμα
       *[other] από { $n } μηνύματα
    }

## Notices

reading-no-html = Αυτό το μήνυμα δεν έχει έκδοση HTML για εμφάνιση.
reading-original-unavailable = Η αρχική προβολή δεν είναι διαθέσιμη σε αυτό το σύστημα.
reading-still-loading = Το μήνυμα φορτώνεται ακόμη. Δοκιμάστε ξανά σε λίγο.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Εκτυπώθηκε από το Nimbra στις { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Συζήτηση · { $n } μήνυμα
       *[other] Συζήτηση · { $n } μηνύματα
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Μήνυμα { $place } από { $n }
reading-print-message = Μήνυμα
reading-print-no-subject = (χωρίς θέμα)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = προς { $names }
reading-print-cc = κοιν. { $names }
reading-print-opened-pdf = Αυτή η επιφάνεια εργασίας δεν έχει παράθυρο εκτύπωσης, οπότε άνοιξε ως PDF. Εκτυπώστε το από εκεί.
reading-print-failed = Οι σελίδες δεν ετοιμάστηκαν για εκτύπωση. Δοκιμάστε ξανά σε λίγο.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Αυτό το μήνυμα είναι πολύ μεγάλο για να εμφανιστεί εδώ.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = Υπογεγραμμένο
reading-smime-signed-encrypted = Υπογεγραμμένο και κρυπτογραφημένο
reading-smime-unverified = Η υπογραφή δεν επαληθεύτηκε
reading-smime-mismatch = Ο υπογράφων δεν ταιριάζει
reading-smime-invalid = Μη έγκυρη υπογραφή
reading-smime-encrypted = Κρυπτογραφημένο
reading-smime-locked = Αδύνατη η αποκρυπτογράφηση
reading-smime-trusted-detail = Η υπογραφή είναι έγκυρη και το πιστοποιητικό της είναι αξιόπιστο. Το μήνυμα δεν έχει αλλάξει από τότε που υπογράφηκε.
reading-smime-unverified-detail = Η υπογραφή είναι έγκυρη, αλλά το πιστοποιητικό της προέρχεται από αρχή που δεν θεωρείται αξιόπιστη σε αυτόν τον { -device }.
reading-smime-mismatch-detail = Η υπογραφή είναι έγκυρη, αλλά το πιστοποιητικό της είναι για άλλη διεύθυνση από αυτή του αποστολέα.
reading-smime-invalid-detail = Το μήνυμα άλλαξε αφού υπογράφηκε ή η υπογραφή είναι κατεστραμμένη.
reading-smime-encrypted-detail = Αυτό το μήνυμα κρυπτογραφήθηκε για εσάς και αποκρυπτογραφήθηκε σε αυτόν τον { -device }.
reading-smime-locked-detail = Αυτό το μήνυμα είναι κρυπτογραφημένο για πιστοποιητικό που δεν υπάρχει σε αυτόν τον { -device }. Εισαγάγετέ το στις Ρυθμίσεις για να το διαβάσετε.

reading-view-eml = Προβολή πηγαίου κώδικα
reading-source-title = Πηγαίος κώδικας μηνύματος
reading-source-tab-full = Ολόκληρο το μήνυμα
reading-source-tab-headers = Κεφαλίδες
reading-source-copy-eml = Αντιγραφή πηγαίου κώδικα
reading-source-copy-headers = Αντιγραφή κεφαλίδων
reading-source-save-eml = Αποθήκευση πηγαίου κώδικα
reading-source-loading = Φόρτωση πηγαίου κώδικα…
reading-source-unavailable = Ο πηγαίος κώδικας δεν είναι διαθέσιμος για αυτό το μήνυμα.
reading-source-failed = Αδυναμία φόρτωσης πηγαίου κώδικα: { $error }
reading-source-truncated = Εμφανίζονται τα πρώτα 256 KB για ομαλή απόκριση. Χρησιμοποιήστε Αντιγραφή πηγαίου κώδικα ή Αποθήκευση πηγαίου κώδικα για ολόκληρο το μήνυμα.
reading-source-too-large = Αυτό το μήνυμα είναι μεγαλύτερο από 10 MB, οπότε δεν αντιγράφηκε στο πρόχειρο. Χρησιμοποιήστε Αποθήκευση πηγαίου κώδικα.
reading-source-copied = Ο πηγαίος κώδικας αντιγράφηκε
reading-source-saved = Αποθηκεύτηκε: { $name }
