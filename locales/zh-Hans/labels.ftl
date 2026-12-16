# Labels and folders: making, editing, deleting, applying them, and blocking senders.

# Notices after deleting a label (or, on a server of its own, a folder).
labels-folder-deleted = 文件夹已删除。
labels-label-deleted = 标签已删除。

# Deleting a label every account has: under each account, what deleting it there does.
labels-delete-folder-detail = 这是文件夹：其中的邮件也会被删除。
labels-delete-label-detail = 带有该标签的邮件会保留。

labels-need-connection = 标签需要已连接的账户。
labels-one-account = 一个标签只属于一个账户：请选择同一账户中的对话来添加标签。
labels-leaving-offline = 从这里移到收件箱需要网络连接。

## The sheet that makes or edits a label or folder

# Placeholders of its name field.
labels-folder-name = 文件夹名称
labels-label-name = 标签名称
# Its titles.
labels-edit-folder = 编辑文件夹
labels-edit-label = 编辑标签
labels-new-folder = 新建文件夹
labels-new-label = 新建标签
# The line under the sheet's fields, saying where the label or folder is made or changed.
labels-sheet-rename-every = 在所有拥有它的账户中重命名，包括其邮件服务器。其中的标签会随之移动。
labels-sheet-new-every = 在所有尚未拥有它的账户中创建：包括其邮件服务器和 Gmail。
labels-sheet-rename-folder = 也会在你的邮件服务器上重命名和移动。其中的文件夹会随之移动。
labels-sheet-rename-server = 也会在你的邮件服务器上重命名和移动。其中的标签会随之移动。
labels-sheet-new-jmap = 标签存储在你的邮件服务器上：也会在那里创建。
labels-sheet-new-server = 也会在你的邮件服务器上创建。
labels-sheet-rename-gmail = 也会在 Gmail 中更改。其中的标签会随之移动。
labels-sheet-new-gmail-apply = 它会被添加到此对话和 Gmail 的标签列表中。
labels-sheet-new-gmail = 它会被添加到 Gmail 的标签列表中。
labels-cancel = 取消
labels-save = 存储
labels-create = 创建
# The sheet's fields: which account it is made in, its color, and the label it goes inside.
labels-account = 账户
labels-all-accounts = 所有账户
labels-color = 颜色
labels-color-kept-here = 其颜色存储在这台电脑上。
labels-color-kept-partly = Gmail 会保存其颜色；其他账户将颜色存储在这台电脑上。
labels-nest-under = 嵌套于
labels-no-parent-folder = 无上级文件夹
labels-no-parent-label = 无上级标签
labels-proton-folders = 文件夹
labels-proton-labels = 标签

## Notices after making or applying a label. { $name } is the label's name.

labels-created = 已创建“{ $name }”。
labels-labelled = 已添加标签“{ $name }”。
labels-every-account-has = 所有账户都已有“{ $name }”。
labels-created-everywhere = 已在所有账户中创建“{ $name }”。
# { $refused } lists the accounts that refused it, each "address: the server's error".
labels-not-created = 未创建“{ $name }”。{ $refused }
labels-created-not-everywhere = 已创建“{ $name }”，但未能在以下账户中创建：{ $refused }

## Blocking senders. { $name } is the sender's name or address.

labels-block-one-sender = 一次只能阻止一个发件人。
labels-block-open-first = 打开对话以阻止其发件人。
labels-unblock-offline = 取消阻止需要网络连接。
labels-unblocked = 已取消阻止 { $name }
labels-blocked = 已阻止 { $name }
# The Undo pill after moving a conversation out of Blocked, which unblocks its sender too.
labels-moved-unblocked = 已移到收件箱。已取消阻止发件人。
