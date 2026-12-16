# Labels and folders: making, editing, deleting, applying them, and blocking senders.

# Notices after deleting a label (or, on a server of its own, a folder).
labels-folder-deleted = Folder deleted.
labels-label-deleted = Label deleted.

# Deleting a label every account has: under each account, what deleting it there does.
labels-delete-folder-detail = A folder: the mail in it is deleted too.
labels-delete-label-detail = The mail it was on stays.

labels-need-connection = Labels need a connected account.
labels-one-account = A label belongs to one account: pick conversations from one account to label them.
labels-leaving-offline = Moving to the inbox from here needs a connection.

## The sheet that makes or edits a label or folder

# Placeholders of its name field.
labels-folder-name = Folder name
labels-label-name = Label name
# Its titles.
labels-edit-folder = Edit folder
labels-edit-label = Edit label
labels-new-folder = New folder
labels-new-label = New label
# The line under the sheet's fields, saying where the label or folder is made or changed.
labels-sheet-rename-every = Renamed in every account that has it, on their mail servers too. The labels inside it move with it.
labels-sheet-new-every = Made in every account that does not have it yet: on their mail servers, and in Gmail.
labels-sheet-rename-folder = Renamed and moved on your mail server too. The folders inside it move with it.
labels-sheet-rename-server = Renamed and moved on your mail server too. The labels inside it move with it.
labels-sheet-new-jmap = Labels are kept on your mail server: it is made there too.
labels-sheet-new-server = It is made on your mail server too.
labels-sheet-rename-gmail = Changed in Gmail too. The labels inside it move with it.
labels-sheet-new-gmail-apply = It is added to this conversation and to Gmail’s label list.
labels-sheet-new-gmail = It is added to Gmail’s label list.
labels-cancel = Cancel
labels-save = Save
labels-create = Create
# The sheet's fields: which account it is made in, its color, and the label it goes inside.
labels-account = Account
labels-all-accounts = All accounts
labels-color = Color
labels-color-kept-here = Its color is kept on this computer.
labels-color-kept-partly = Gmail keeps its color; the other accounts keep it on this computer.
labels-nest-under = Nest under
labels-no-parent-folder = No parent folder
labels-no-parent-label = No parent label
# Proton Mail Bridge keeps each of your own folders and labels inside its Folders or
# its Labels: a new one is nested under one of these.
labels-proton-folders = Folders
labels-proton-labels = Labels

## Notices after making or applying a label. { $name } is the label's name.

labels-created = Created “{ $name }”.
labels-labelled = Labelled “{ $name }”.
labels-every-account-has = Every account has “{ $name }” already.
labels-created-everywhere = Created “{ $name }” in every account.
# { $refused } lists the accounts that refused it, each "address: the server's error".
labels-not-created = “{ $name }” was not created. { $refused }
labels-created-not-everywhere = Created “{ $name }”, but not in { $refused }

## Blocking senders. { $name } is the sender's name or address.

labels-block-one-sender = Block one sender at a time.
labels-block-open-first = Open the conversation to block its sender.
labels-unblock-offline = Unblocking needs a connection.
labels-unblocked = Unblocked { $name }
labels-blocked = Blocked { $name }
# The Undo pill after moving a conversation out of Blocked, which unblocks its sender too.
labels-moved-unblocked = Moved to inbox. Sender unblocked.
