# Labels and folders: making, editing, deleting, applying them, and blocking senders.

# Notices after deleting a label (or, on a server of its own, a folder).
labels-folder-deleted = Ο φάκελος διαγράφηκε.
labels-label-deleted = Η ετικέτα διαγράφηκε.

# Deleting a label every account has: under each account, what deleting it there does.
labels-delete-folder-detail = Φάκελος: διαγράφονται και τα μηνύματα που περιέχει.
labels-delete-label-detail = Τα μηνύματα που την είχαν παραμένουν.

labels-need-connection = Οι ετικέτες χρειάζονται συνδεδεμένο λογαριασμό.
labels-one-account = Μια ετικέτα ανήκει σε έναν λογαριασμό: επιλέξτε συζητήσεις από έναν λογαριασμό για να τους βάλετε ετικέτα.
labels-leaving-offline = Η μετακίνηση στα Εισερχόμενα από εδώ χρειάζεται σύνδεση.

## The sheet that makes or edits a label or folder

# Placeholders of its name field.
labels-folder-name = Όνομα φακέλου
labels-label-name = Όνομα ετικέτας
# Its titles.
labels-edit-folder = Επεξεργασία φακέλου
labels-edit-label = Επεξεργασία ετικέτας
labels-new-folder = Νέος φάκελος
labels-new-label = Νέα ετικέτα
# The line under the sheet's fields, saying where the label or folder is made or changed.
labels-sheet-rename-every = Μετονομάζεται σε κάθε λογαριασμό που την έχει, και στους διακομιστές αλληλογραφίας τους. Οι ετικέτες μέσα της μετακινούνται μαζί της.
labels-sheet-new-every = Δημιουργείται σε κάθε λογαριασμό που δεν την έχει ακόμη: στους διακομιστές αλληλογραφίας τους και στο Gmail.
labels-sheet-rename-folder = Μετονομάζεται και μετακινείται και στον διακομιστή αλληλογραφίας σας. Οι φάκελοι μέσα του μετακινούνται μαζί του.
labels-sheet-rename-server = Μετονομάζεται και μετακινείται και στον διακομιστή αλληλογραφίας σας. Οι ετικέτες μέσα της μετακινούνται μαζί της.
labels-sheet-new-jmap = Οι ετικέτες φυλάσσονται στον διακομιστή αλληλογραφίας σας: δημιουργείται κι εκεί.
labels-sheet-new-server = Δημιουργείται και στον διακομιστή αλληλογραφίας σας.
labels-sheet-rename-gmail = Αλλάζει και στο Gmail. Οι ετικέτες μέσα της μετακινούνται μαζί της.
labels-sheet-new-gmail-apply = Προστίθεται σε αυτή τη συζήτηση και στη λίστα ετικετών του Gmail.
labels-sheet-new-gmail = Προστίθεται στη λίστα ετικετών του Gmail.
labels-cancel = Ακύρωση
labels-save = Αποθήκευση
labels-create = Δημιουργία
# The sheet's fields: which account it is made in, its color, and the label it goes inside.
labels-account = Λογαριασμός
labels-all-accounts = Όλοι οι λογαριασμοί
labels-color = Χρώμα
labels-color-kept-here = Το χρώμα της φυλάσσεται σε αυτόν τον υπολογιστή.
labels-color-kept-partly = Το Gmail κρατά το χρώμα της· οι άλλοι λογαριασμοί το κρατούν σε αυτόν τον υπολογιστή.
labels-nest-under = Μέσα σε
labels-no-parent-folder = Χωρίς γονικό φάκελο
labels-no-parent-label = Χωρίς γονική ετικέτα
labels-proton-folders = Φάκελοι
labels-proton-labels = Ετικέτες

## Notices after making or applying a label. { $name } is the label's name.

labels-created = Δημιουργήθηκε η ετικέτα «{ $name }».
labels-labelled = Προστέθηκε η ετικέτα «{ $name }».
labels-every-account-has = Όλοι οι λογαριασμοί έχουν ήδη την ετικέτα «{ $name }».
labels-created-everywhere = Η ετικέτα «{ $name }» δημιουργήθηκε σε όλους τους λογαριασμούς.
# { $refused } lists the accounts that refused it, each "address: the server's error".
labels-not-created = Η ετικέτα «{ $name }» δεν δημιουργήθηκε. { $refused }
labels-created-not-everywhere = Η ετικέτα «{ $name }» δημιουργήθηκε, αλλά όχι σε: { $refused }

## Blocking senders. { $name } is the sender's name or address.

labels-block-one-sender = Αποκλείστε έναν αποστολέα κάθε φορά.
labels-block-open-first = Ανοίξτε τη συζήτηση για να αποκλείσετε τον αποστολέα της.
labels-unblock-offline = Η άρση αποκλεισμού χρειάζεται σύνδεση.
labels-unblocked = Άρση αποκλεισμού: { $name }
labels-blocked = Αποκλείστηκε: { $name }
# The Undo pill after moving a conversation out of Blocked, which unblocks its sender too.
labels-moved-unblocked = Μετακινήθηκε στα Εισερχόμενα. Ο αποστολέας δεν αποκλείεται πια.
