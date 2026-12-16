# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = 查看
app-cancel = 取消
app-settings-window = 设置

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = Nimbra 无法从{ -secrets }读取你的登录信息。没有删除任何内容，你仍处于登录状态。请重试，如果{ $os ->
        [linux]你的桌面
       *[other] { -os }
    }请求访问，请允许。
app-keychain-waiting = { $os ->
        [linux] 你的桌面
       *[other] { -os }
    }可能正在请求你的密码或权限，请求窗口也许被其他窗口挡住了。收到回应后，Nimbra 会立即继续。
app-store-unavailable = Nimbra 无法打开它保存在这台{ -device }上的数据。没有删除任何内容。请允许访问{ $os ->
        [macos]钥匙串
        [windows]凭据管理器
       *[linux]密钥环
    }，然后重新打开 Nimbra。
app-keyring-unavailable = Nimbra 无法保存或读取你的登录信息：密钥环没有启动。请安装或启动提供 Secret Service 的密钥环，例如 GNOME Keyring、KWallet 或 KeePassXC，然后重试。

## Mailbox names, as titles.

app-view-all-inboxes = 所有收件箱
app-view-inbox = 收件箱
app-view-primary = 主要
app-view-updates = 动态
app-view-promotions = 推广
app-view-social = 社交
app-view-starred = 已加星标
app-view-snoozed = 已延后
app-view-reminders = 提醒
app-view-scheduled = 已安排
app-view-drafts = 草稿
app-view-sent = 已发送
app-view-done = 已完成
app-view-all-mail = 所有邮件
app-view-important = 重要
app-view-spam = 垃圾邮件
app-view-trash = 废纸篓
app-view-search = 搜索
# A label whose name is not known yet.
app-view-label = 标签

## Search fields.

app-search-placeholder = 搜索邮件
app-finder-placeholder = 搜索邮件、联系人和主题
app-palette-placeholder = 输入命令、邮箱或要搜索的字词
app-label-name = 标签名称

## Notices.

app-list-changed = 列表在此期间已发生变化，因此未执行任何操作。
# { $whose } is the account’s address.
app-other-sign-in-expired = { $whose } 的登录已过期。切换到该账户以重新连接。
app-another-sign-in-expired = 另一个账户的登录已过期。切换到该账户以重新连接。
app-microsoft-expired = 你的 Microsoft 登录已过期。请重新登录以继续。
app-password-refused = 服务器不再接受此账户的密码。请重新登录以继续。
app-token-refused = 服务器不再接受此账户的 API 令牌。请重新登录以继续。
app-google-expired = 你的 Google 登录已过期。请重新连接以继续。

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
       *[other] 要永久删除 { $n } 个对话吗？
    }
app-delete-forever-body = 它们将从服务器上永久删除。此操作无法撤销。
app-delete-forever = 永久删除
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = 要允许 { $name } 吗？
app-allow-assistant-body = { $name } 想要使用 Nimbra 的助手工具。它只能访问你在“设置 › 助手 MCP”中打开的账户，并且在发送任何内容之前，Nimbra 都会先询问你。它读取的邮件会发送给该助手的提供商。
app-allow-assistant = 允许
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = 要代 { $name } 发送吗？
app-assistant-send-body = { $name } 用 { $account } 写了这封邮件。你可以直接发送，也可以先编辑。发送后几秒内仍可撤销。
app-assistant-send = 发送
app-assistant-edit = 编辑
app-assistant-send-new = 新
app-assistant-send-from = 发件人
app-assistant-send-to = 收件人
app-assistant-send-cc = 抄送
app-assistant-send-bcc = 密送
app-assistant-send-subject = 主题
app-assistant-send-files = 文件
app-assistant-sending = 正在代 { $name } 发送…
app-assistant-unsent = 未发送。草稿仍在“草稿”中。
app-full-access-title = 还需要一项权限
app-full-access-body = 永久删除需要 Google 的完整邮件访问权限，Nimbra 在需要之前不会申请。Google 会在你的浏览器中打开以供你授权；在你授权之前不会删除任何内容。
app-full-access-continue = 在浏览器中继续
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] 要清空垃圾邮件吗？
       *[trash] 要清空废纸篓吗？
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [1] 垃圾邮件中的所有内容都将从服务器上永久删除。此操作无法撤销。
           *[other] 所有 { $n } 个账户中的垃圾邮件都将从服务器上永久删除。此操作无法撤销。
        }
       *[trash] { $n ->
            [1] 废纸篓中的所有内容都将从服务器上永久删除。此操作无法撤销。
           *[other] 所有 { $n } 个账户中废纸篓里的内容都将从服务器上永久删除。此操作无法撤销。
        }
    }
app-empty-bin = { $bin ->
        [spam] 清空垃圾邮件
       *[trash] 清空废纸篓
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = 要删除“{ $name }”吗？
app-delete-folder-body = 这是此账户服务器上的文件夹：它将连同其中的邮件一起删除。
app-delete-label-body = 该标签将从 Gmail 中移除。带有该标签的邮件会保留在原处。
app-delete-proton-label-body = 该标签将从 Proton Mail 中移除。带有该标签的邮件会保留在原处。
app-delete-proton-folder-body = 该文件夹将从 Proton Mail 中移除。其中的邮件会保留在“所有邮件”中。
app-delete-folder = 删除文件夹
app-delete-label = 删除标签
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [1] 它将从此账户中移除：
       *[other] { $n } 个账户拥有它。请选择要从中移除的账户：
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = 重新登录
app-status-sign-in = 登录
app-status-microsoft-ended = Microsoft 已结束此账户的登录。Nimbra 会在你的浏览器中打开 Microsoft 以重新登录。
app-status-waiting-microsoft = 正在等待 Microsoft
app-status-waiting-google = 正在等待 Google
app-status-finish-in-browser = 请在浏览器中完成登录，然后返回这里。
app-status-google-app-password = Google 不再接受此账户的 App 密码。请使用新的 App 密码重新登录。
app-status-jmap-password = 服务器不再接受此账户的密码。请重新登录；如果服务器提供 App 密码或 API 密钥，也可以使用。
app-status-jmap-token = 服务器不再接受此账户的 API 令牌。请使用新的令牌重新登录。
app-status-own-servers = 邮件服务器不再接受此账户的密码。请重新登录；如果账户开启了两步登录，请使用 App 密码。
app-status-connect = 连接你的收件箱
app-status-first-gmail = 使用 Google 账号中的 App 密码添加 Gmail，或添加任何其他地址。你的邮件会加密保存在这台{ -device }上。
app-status-add-gmail = 添加 Gmail
app-status-google = Nimbra 会在你的浏览器中打开 Google 进行登录。它可以读取和归档你的邮件，并发送你撰写的内容。永久删除邮件前会先征求 Google 的许可。
app-status-connect-gmail = 连接 Gmail
app-status-failed = 出现问题
app-status-try-again = 重试
app-status-waiting-secrets = { $os ->
        [macos] 正在等待钥匙串
        [windows] 正在等待凭据管理器
       *[linux] 正在等待密钥环
    }
app-status-fetching = 正在获取你的收件箱
app-status-few-seconds = 这需要几秒钟。
app-welcome-private = Nimbra 通过你的服务商登录。你的邮件会加密保存在这台{ -device }上。
app-status-other-address = 使用其他地址
app-google-before = 以前用 Google 登录过？
app-use-google-sign-in = 使用 Google 登录
app-google-stuck = 卡在 Google 的页面上？
app-use-app-password = 使用 App 密码

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = 通知运行正常。
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
       *[other] 另有 { $n } 封新邮件
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = 尚无回复
app-mailbox-back-from-snooze = 延后结束
app-mailbox-not-checked = { $n ->
       *[other] 有 { $n } 个账户无法检查；正在显示其余账户。
    }
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = 未删除草稿：{ $error }
app-mailbox-account-offline = 该账户已离线。恢复连接后会进行更改。

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = 请添加一个用于发送邮件的账户，或改为拷贝报告。
app-diagnostics-composing = 请完成或关闭你正在撰写的邮件，然后重试。
app-diagnostics-not-opened = 无法打开邮件。请改为拷贝报告。
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    发生了什么？你当时在做什么？{"\u000A"}{"\u000A"}{"\u000A"}已附上诊断报告。其中不包含邮件、地址或密码。

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = 根据这台 Mac 上的联系人建议地址、在搜索中查找联系人并显示其照片。不会发送任何内容。
app-contacts-restricted = 这台 Mac 上无法使用 Apple 通讯录。
app-contacts-denied = Nimbra 无权读取你的通讯录。你可以在“系统设置”中允许。
app-contacts-not-asked = Nimbra 需要你的许可才能读取你的通讯录。
app-contacts-waiting = 正在等待 macOS 请求你的访问许可。
app-contacts-not-read = 无法读取你的通讯录。
app-contacts-reading = 正在读取你的通讯录。
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] 这台 Mac 上没有带电子邮件地址的联系人。
       *[other] { $count } 位联系人带有电子邮件地址。
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = 已保存至 { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
       *[other] 正在补充：目前已有 { $count } 个对话
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
       *[other] 正在下载邮件内容：还剩 { $count } 个对话
    }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = 下载

## The loading screen, while the first load waits for the server.

app-loading-slow = 邮件服务器响应较慢：首次载入大型邮箱可能需要几分钟。Nimbra 会自动重试，你无需进行任何操作。
app-loading-rate-limited = 邮件服务请求 Nimbra 暂时放慢速度。它会自动重试，你无需进行任何操作。

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit). { $account } is its address.
app-cooldown-card = { $account } 的同步已暂停：已达到邮件服务的限制
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = { $time } 后重试
# The same, once the wait is over and it is being checked.
app-cooldown-now = 正在重试…
# The notification when that starts.
app-cooldown-title = 同步已暂停
app-cooldown-body = { $account } 已达到其邮件服务的限制。Nimbra 会在 { $time } 后自动重试。
