# Labels and folders: making, editing, deleting, applying them, and blocking senders.

# Notices after deleting a label (or, on a server of its own, a folder).
labels-folder-deleted = フォルダを削除しました。
labels-label-deleted = ラベルを削除しました。

# Deleting a label every account has: under each account, what deleting it there does.
labels-delete-folder-detail = フォルダです。中のメールも削除されます。
labels-delete-label-detail = ラベルが付いていたメールは残ります。

labels-need-connection = ラベルを使うには、接続済みのアカウントが必要です。
labels-one-account = ラベルは1つのアカウントに属します。ラベルを付けるには、1つのアカウントの会話を選んでください。
labels-leaving-offline = ここから受信ボックスに移動するには、接続が必要です。

## The sheet that makes or edits a label or folder

# Placeholders of its name field.
labels-folder-name = フォルダ名
labels-label-name = ラベル名
# Its titles.
labels-edit-folder = フォルダを編集
labels-edit-label = ラベルを編集
labels-new-folder = 新規フォルダ
labels-new-label = 新規ラベル
# The line under the sheet's fields, saying where the label or folder is made or changed.
labels-sheet-rename-every = このラベルがあるすべてのアカウントで、メールサーバー上でも名前が変更されます。中のラベルも一緒に移動します。
labels-sheet-new-every = まだこのラベルがないすべてのアカウントで、メールサーバー上とGmailに作成されます。
labels-sheet-rename-folder = メールサーバー上でも名前の変更と移動が行われます。中のフォルダも一緒に移動します。
labels-sheet-rename-server = メールサーバー上でも名前の変更と移動が行われます。中のラベルも一緒に移動します。
labels-sheet-new-jmap = ラベルはメールサーバーに保存されるため、サーバー上にも作成されます。
labels-sheet-new-server = メールサーバー上にも作成されます。
labels-sheet-rename-gmail = Gmailでも変更されます。中のラベルも一緒に移動します。
labels-sheet-new-gmail-apply = この会話と、Gmailのラベルリストに追加されます。
labels-sheet-new-gmail = Gmailのラベルリストに追加されます。
labels-cancel = キャンセル
labels-save = 保存
labels-create = 作成
# The sheet's fields: which account it is made in, its color, and the label it goes inside.
labels-account = アカウント
labels-all-accounts = すべてのアカウント
labels-color = カラー
labels-color-kept-here = カラーはこのコンピュータに保存されます。
labels-color-kept-partly = カラーはGmailでは保存され、ほかのアカウントではこのコンピュータに保存されます。
labels-nest-under = 配置先
labels-no-parent-folder = 親フォルダなし
labels-no-parent-label = 親ラベルなし
labels-proton-folders = フォルダ
labels-proton-labels = ラベル

## Notices after making or applying a label. { $name } is the label's name.

labels-created = 「{ $name }」を作成しました。
labels-labelled = 「{ $name }」ラベルを付けました。
labels-every-account-has = すべてのアカウントにすでに「{ $name }」があります。
labels-created-everywhere = すべてのアカウントに「{ $name }」を作成しました。
# { $refused } lists the accounts that refused it, each "address: the server's error".
labels-not-created = 「{ $name }」は作成されませんでした。{ $refused }
labels-created-not-everywhere = 「{ $name }」を作成しましたが、次のアカウントでは作成されませんでした：{ $refused }

## Blocking senders. { $name } is the sender's name or address.

labels-block-one-sender = ブロックできる送信者は一度に1人です。
labels-block-open-first = 送信者をブロックするには、会話を開いてください。
labels-unblock-offline = ブロックを解除するには、接続が必要です。
labels-unblocked = { $name }のブロックを解除しました
labels-blocked = { $name }をブロックしました
# The Undo pill after moving a conversation out of Blocked, which unblocks its sender too.
labels-moved-unblocked = 受信ボックスに移動しました。送信者のブロックを解除しました。
