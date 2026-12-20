# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = 完成
reading-delete = 刪除
reading-mark-done = 標示為完成
reading-snooze = 延後
reading-star = 加上星號
reading-remove-star = 移除星號
reading-add-label = 加上標籤
reading-move-to = 移到
reading-move-to-trash = 移到垃圾桶
# In Drafts, the trash button deletes the draft.
reading-discard-draft = 捨棄草稿
reading-more-actions = 更多動作
reading-back-to-list = 返回列表
reading-toggle-list = 顯示或隱藏郵件列表
reading-edit-draft = 編輯草稿
reading-edit-draft-tip = 在編輯器中打開此草稿
reading-previous-thread = 上一個對話
reading-next-thread = 下一個對話

## A message's header

reading-reply-to-message = 回覆此郵件
reading-reply-all-to-message = 全部回覆此郵件
reading-forward-message = 轉寄此郵件
reading-text-size = 文字大小
reading-message-actions = 此郵件的更多動作
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = 至 { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = 寄給 { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = 寄給 { $first }、{ $second } 及其他 { $n } 人
reading-to-you = 寄給你
reading-to-undisclosed = 寄給未公開的收件人
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = 我
# The sender, when it is one of the user's own addresses without a name.
reading-me = 我

## The details card under a message's header

reading-field-from = 寄件人
reading-field-to = 收件人
reading-field-cc = 副本
reading-field-reply-to = 回覆給
reading-field-date = 日期
# The header as text, copied by "Copy all": one line each.
reading-copied-from = 寄件人：{ $value }
reading-copied-to = 收件人：{ $value }
reading-copied-cc = 副本：{ $value }
reading-copied-reply-to = 回覆給：{ $value }
reading-copied-date = 日期：{ $value }
# A pill beside the user's own address.
reading-you = 你
reading-copied = 已拷貝
reading-copy-all = 全部拷貝
reading-copy-address = 拷貝地址
reading-copy-date = 拷貝日期
reading-code = 驗證碼
reading-copy-code = 拷貝驗證碼

## Attachments

reading-quick-look = 快速查看
reading-show-in-folder = 在資料夾中顯示
reading-add-to-calendar = 加入行事曆
reading-event-all-day = 全天
reading-event-range = { $start } – { $end }
reading-event-cancelled = 已取消
reading-event-join = 加入
reading-event-copy-phone = 複製號碼
reading-saved = 已儲存
reading-save-ask = 儲存…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = 已儲存至「{ $folder }」
reading-save-to = 儲存至「{ $folder }」
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = 檔案
reading-attachments-need-account = 附件需要已連線的帳號。
reading-preview-failed = 無法預覽檔案：{ $error }
reading-save-failed = 無法儲存附件：{ $error }
reading-ask-save-failed = 無法詢問儲存位置：{ $error }
reading-download-failed = 無法取得附件：{ $error }
reading-open-not-what-it-says = 此附件的內容與其名稱不符，因此未開啟。
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = 找不到「{ $folder }」，因此已儲存至「下載項目」。

## The thread

reading-remove-label = 移除標籤
reading-in-trash-own-server = 在垃圾桶中。你的郵件伺服器可能會在一段時間後將其刪除。
reading-in-trash-gmail = 在垃圾桶中。Gmail 會在 30 天後將其永久刪除。
reading-restore = 復原
reading-in-spam = 此郵件在垃圾郵件中。請小心其中的連結和附件。
reading-not-spam = 不是垃圾郵件
reading-unsubscribe = 取消訂閱
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = 在你的瀏覽器中打開 { $host } 以取消訂閱
reading-unsubscribe-opens-page = 在你的瀏覽器中打開郵件清單的頁面以取消訂閱
reading-unsubscribe-prepares = 為你準備一封取消訂閱的郵件以便寄出
reading-unsubscribe-invalid = 此郵件清單的取消訂閱地址無效。
reading-unsubscribe-busy = 請先完成或關閉你正在撰寫的內容，然後再按一次「取消訂閱」。
reading-expand-all = 全部展開
reading-collapse-all = 全部收合
# The button on a reply's quoted history.
reading-quoted-show = 顯示省略的內容
reading-quoted-hide = 隱藏展開的內容
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
       *[other] { $n } 封郵件不在垃圾桶中
    }
reading-aside-not-in-spam =
    { $n ->
       *[other] { $n } 封郵件不在垃圾郵件中
    }
reading-aside-deleted =
    { $n ->
       *[other] { $n } 封已刪除的郵件
    }
reading-aside-in-spam =
    { $n ->
       *[other] { $n } 封郵件在垃圾郵件中
    }
reading-aside-in-trash-or-spam =
    { $n ->
       *[other] { $n } 封郵件在垃圾桶或垃圾郵件中
    }
reading-aside-show = 顯示
reading-message-deleted = 已刪除
reading-message-in-spam = 在垃圾郵件中
reading-aside-hide = 隱藏
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
       *[other] { $n } 封隱藏的郵件
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = 來自 { $names }
reading-senders-two = { $a } 和 { $b }
reading-senders-three = { $a }、{ $b } 和 { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
       *[other] { $a }、{ $b } 及其他 { $n } 人
    }

## A message's body

reading-long-message = 此郵件很長，因此未顯示其餘部分。
reading-show-whole-message = 顯示整封郵件
reading-images-hidden = 已隱藏遠端圖片以保護你的隱私。
reading-load-images = 載入圖片
reading-images-off = 閱讀器檢視中的圖片已隱藏。
reading-show-images = 顯示圖片
reading-images-shown = 閱讀器檢視中的圖片已顯示。
reading-hide-images = 隱藏圖片
reading-images-always-from = 一律載入 { $sender }
reading-images-unverified = Nimbra 無法驗證此寄件者。
reading-images-failed = 此郵件未通過其寄件者的驗證，因此其圖片不會自動載入。
# An image that is not shown, with its description.
reading-image-alt = 圖片：{ $alt }
reading-no-content = 沒有內容
reading-load-failed = 無法載入此郵件。
reading-show-failed = 無法顯示此郵件。
reading-try-again = 再試一次
# The AI summary over a thread, and how many messages it sums up.
reading-brief = 摘要
reading-brief-from =
    { $n ->
       *[other] 根據 { $n } 封郵件
    }

## Notices

reading-no-html = 此郵件沒有可顯示的 HTML 版本。
reading-original-unavailable = 此系統無法使用原始檢視。
reading-still-loading = 郵件仍在載入中。請稍後再試一次。

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = { $date } 從 Nimbra 列印
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
       *[other] 對話 · { $n } 封郵件
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = 第 { $place } 封郵件，共 { $n } 封
reading-print-message = 郵件
reading-print-no-subject = （無主旨）
# Who a printed message went to; { $names } is a list of names.
reading-print-to = 寄給 { $names }
reading-print-cc = 副本 { $names }
reading-print-opened-pdf = 此桌面沒有列印對話框，已改以 PDF 開啟。請從那裡列印。
reading-print-failed = 無法準備要列印的頁面。請稍後再試一次。

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = 此郵件太大，無法在此顯示。

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = 已簽署
reading-smime-signed-encrypted = 已簽署並加密
reading-smime-unverified = 簽章未驗證
reading-smime-mismatch = 簽署者不符
reading-smime-invalid = 簽章無效
reading-smime-encrypted = 已加密
reading-smime-locked = 無法解密
reading-smime-trusted-detail = 簽章有效，且其憑證受信任。郵件自簽署後未經變更。
reading-smime-unverified-detail = 簽章有效，但其憑證來自這部{ -device }不信任的發行機構。
reading-smime-mismatch-detail = 簽章有效，但其憑證屬於另一個地址，而非寄件人的地址。
reading-smime-invalid-detail = 郵件在簽署後遭到變更，或簽章已損毀。
reading-smime-encrypted-detail = 這封郵件是為你加密的，並已在這部{ -device }上解密。
reading-smime-locked-detail = 這封郵件是為不在這部{ -device }上的憑證加密的。請在設定中輸入該憑證以閱讀郵件。

reading-view-eml = 檢視原始檔
reading-source-title = 郵件原始檔
reading-source-tab-full = 完整郵件
reading-source-tab-headers = 郵件標頭
reading-source-copy-eml = 複製原始檔
reading-source-copy-headers = 複製郵件標頭
reading-source-save-eml = 儲存原始檔
reading-source-loading = 正在載入原始檔…
reading-source-unavailable = 此郵件沒有可用的原始檔。
reading-source-failed = 無法載入原始檔：{ $error }
reading-source-truncated = 為保持流暢，僅顯示前 256 KB。請使用「複製原始檔」或「儲存原始檔」取得完整郵件。
reading-source-too-large = 此郵件大於 10 MB，未複製到剪貼簿。請改用「儲存原始檔」。
reading-source-copied = 已複製原始檔
reading-source-saved = 已儲存 { $name }
