# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = 完成
reading-delete = 删除
reading-mark-done = 标记为完成
reading-snooze = 延后
reading-star = 加星标
reading-remove-star = 移除星标
reading-add-label = 添加标签
reading-move-to = 移到
reading-move-to-trash = 移到废纸篓
# In Drafts, the trash button deletes the draft.
reading-discard-draft = 丢弃草稿
reading-more-actions = 更多操作
reading-back-to-list = 返回列表
reading-toggle-list = 显示或隐藏邮件列表
reading-edit-draft = 编辑草稿
reading-edit-draft-tip = 在编辑器中打开此草稿
reading-previous-thread = 上一个对话
reading-next-thread = 下一个对话

## A message's header

reading-reply-to-message = 回复此邮件
reading-reply-all-to-message = 全部回复此邮件
reading-forward-message = 转发此邮件
reading-text-size = 文字大小
reading-message-actions = 此邮件的更多操作
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = 直到 { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = 发给 { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = 发给 { $first }、{ $second } 和另外 { $n } 人
reading-to-you = 发给你
reading-to-undisclosed = 发给未公开的收件人
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = 我
# The sender, when it is one of the user's own addresses without a name.
reading-me = 我

## The details card under a message's header

reading-field-from = 发件人
reading-field-to = 收件人
reading-field-cc = 抄送
reading-field-reply-to = 回复至
reading-field-date = 日期
# The header as text, copied by "Copy all": one line each.
reading-copied-from = 发件人：{ $value }
reading-copied-to = 收件人：{ $value }
reading-copied-cc = 抄送：{ $value }
reading-copied-reply-to = 回复至：{ $value }
reading-copied-date = 日期：{ $value }
# A pill beside the user's own address.
reading-you = 你
reading-copied = 已拷贝
reading-copy-all = 全部拷贝
reading-copy-address = 拷贝地址
reading-copy-date = 拷贝日期
reading-code = 验证码
reading-copy-code = 拷贝验证码

## Attachments

reading-quick-look = 快速查看
reading-show-in-folder = 在文件夹中显示
reading-add-to-calendar = 添加到日历
reading-event-all-day = 全天
reading-event-range = { $start } – { $end }
reading-event-cancelled = 已取消
reading-event-join = 加入
reading-event-copy-phone = 复制号码
reading-saved = 已存储
reading-save-ask = 存储…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = 已存储到“{ $folder }”
reading-save-to = 存储到“{ $folder }”
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = 文件
reading-attachments-need-account = 附件需要已连接的账户。
reading-preview-failed = 无法预览文件：{ $error }
reading-save-failed = 无法存储附件：{ $error }
reading-ask-save-failed = 无法询问存储位置：{ $error }
reading-download-failed = 无法获取附件：{ $error }
reading-open-not-what-it-says = 此附件的内容与其名称不符，因此未打开。
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = “{ $folder }”不存在，因此已存储到“下载”。

## The thread

reading-remove-label = 移除标签
reading-in-trash-own-server = 在废纸篓中。你的邮件服务器可能会在一段时间后将其删除。
reading-in-trash-gmail = 在废纸篓中。Gmail 会在 30 天后将其永久删除。
reading-restore = 恢复
reading-in-spam = 此邮件在垃圾邮件中。请小心其中的链接和附件。
reading-not-spam = 不是垃圾邮件
reading-unsubscribe = 退订
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = 在浏览器中打开 { $host } 以退订
reading-unsubscribe-opens-page = 在浏览器中打开该列表的页面以退订
reading-unsubscribe-prepares = 准备一封退订邮件供你发送
reading-unsubscribe-invalid = 此列表的退订地址无效。
reading-unsubscribe-busy = 请完成或关闭你正在撰写的内容，然后再次点按“退订”。
reading-expand-all = 全部展开
reading-collapse-all = 全部折叠
# The button on a reply's quoted history.
reading-quoted-show = 显示已隐藏的内容
reading-quoted-hide = 隐藏已展开的内容
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
       *[other] { $n } 封邮件不在废纸篓中
    }
reading-aside-not-in-spam =
    { $n ->
       *[other] { $n } 封邮件不在垃圾邮件中
    }
reading-aside-deleted =
    { $n ->
       *[other] { $n } 封已删除的邮件
    }
reading-aside-in-spam =
    { $n ->
       *[other] { $n } 封邮件在垃圾邮件中
    }
reading-aside-in-trash-or-spam =
    { $n ->
       *[other] { $n } 封邮件在废纸篓或垃圾邮件中
    }
reading-aside-show = 显示
reading-message-deleted = 已删除
reading-message-in-spam = 在垃圾邮件中
reading-aside-hide = 隐藏
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
       *[other] { $n } 封隐藏的邮件
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = 来自 { $names }
reading-senders-two = { $a } 和 { $b }
reading-senders-three = { $a }、{ $b } 和 { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
       *[other] { $a }、{ $b } 和另外 { $n } 人
    }

## A message's body

reading-long-message = 此邮件较长，因此未显示其余部分。
reading-show-whole-message = 显示完整邮件
reading-images-hidden = 为保护你的隐私，远程图片已隐藏。
reading-load-images = 载入图片
reading-images-off = 阅读器视图中的图片已隐藏。
reading-show-images = 显示图片
reading-images-shown = 阅读器视图中的图片已显示。
reading-hide-images = 隐藏图片
reading-images-always-from = 始终载入 { $sender }
reading-images-unverified = Nimbra 无法验证此发件人。
reading-images-failed = 此邮件未通过其发件人的验证，因此其图片不会自动加载。
# An image that is not shown, with its description.
reading-image-alt = 图片：{ $alt }
reading-no-content = 无内容
reading-load-failed = 无法载入此邮件。
reading-show-failed = 无法显示此邮件。
reading-try-again = 重试
# The AI summary over a thread, and how many messages it sums up.
reading-brief = 摘要
reading-brief-from =
    { $n ->
       *[other] 基于 { $n } 封邮件
    }

## Notices

reading-no-html = 此邮件没有可显示的 HTML 版本。
reading-original-unavailable = 此系统不支持原始格式视图。
reading-still-loading = 邮件仍在载入。请稍后再试。

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = { $date } 打印自 Nimbra
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
       *[other] 对话 · { $n } 封邮件
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = 第 { $place } 封邮件，共 { $n } 封
reading-print-message = 邮件
reading-print-no-subject = （无主题）
# Who a printed message went to; { $names } is a list of names.
reading-print-to = 发给 { $names }
reading-print-cc = 抄送 { $names }
reading-print-opened-pdf = 此桌面没有打印对话框，已改为以 PDF 打开。请从那里打印。
reading-print-failed = 无法准备要打印的页面。请稍后再试。

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = 此邮件太大，无法在此显示。

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = 已签名
reading-smime-signed-encrypted = 已签名并加密
reading-smime-unverified = 签名未验证
reading-smime-mismatch = 签名者不匹配
reading-smime-invalid = 签名无效
reading-smime-encrypted = 已加密
reading-smime-locked = 无法解密
reading-smime-trusted-detail = 签名有效，且其证书受信任。邮件自签名后未被更改。
reading-smime-unverified-detail = 签名有效，但其证书来自这台{ -device }不信任的颁发机构。
reading-smime-mismatch-detail = 签名有效，但其证书属于另一个地址，而非发件人的地址。
reading-smime-invalid-detail = 邮件在签名后被更改，或签名已损坏。
reading-smime-encrypted-detail = 这封邮件是为你加密的，并已在这台{ -device }上解密。
reading-smime-locked-detail = 这封邮件是为一个不在这台{ -device }上的证书加密的。请在设置中导入该证书以阅读邮件。

reading-view-eml = 查看源文件
reading-source-title = 邮件源文件
reading-source-tab-full = 完整邮件
reading-source-tab-headers = 邮件头
reading-source-copy-eml = 复制源文件
reading-source-copy-headers = 复制邮件头
reading-source-save-eml = 保存源文件
reading-source-loading = 正在加载源文件…
reading-source-unavailable = 此邮件没有可用的源文件。
reading-source-failed = 无法加载源文件：{ $error }
reading-source-truncated = 为保持流畅，仅显示前 256 KB。请使用“复制源文件”或“保存源文件”获取完整邮件。
reading-source-too-large = 此邮件大于 10 MB，未复制到剪贴板。请改用“保存源文件”。
reading-source-copied = 已复制源文件
reading-source-saved = 已保存 { $name }
