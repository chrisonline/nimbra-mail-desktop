# Labels and folders: making, editing, deleting, applying them, and blocking senders.

# Notices after deleting a label (or, on a server of its own, a folder).
labels-folder-deleted = 폴더를 삭제했습니다.
labels-label-deleted = 라벨을 삭제했습니다.

# Deleting a label every account has: under each account, what deleting it there does.
labels-delete-folder-detail = 폴더: 안에 있는 메일도 삭제됩니다.
labels-delete-label-detail = 라벨이 붙은 메일은 그대로 남습니다.

labels-need-connection = 라벨을 사용하려면 연결된 계정이 필요합니다.
labels-one-account = 라벨은 한 계정에 속합니다. 라벨을 붙이려면 한 계정의 대화만 선택하십시오.
labels-leaving-offline = 여기에서 받은 편지함으로 이동하려면 연결이 필요합니다.

## The sheet that makes or edits a label or folder

# Placeholders of its name field.
labels-folder-name = 폴더 이름
labels-label-name = 라벨 이름
# Its titles.
labels-edit-folder = 폴더 편집
labels-edit-label = 라벨 편집
labels-new-folder = 새로운 폴더
labels-new-label = 새로운 라벨
# The line under the sheet's fields, saying where the label or folder is made or changed.
labels-sheet-rename-every = 이 라벨이 있는 모든 계정과 해당 메일 서버에서 이름이 변경됩니다. 안에 있는 라벨도 함께 이동합니다.
labels-sheet-new-every = 아직 이 라벨이 없는 모든 계정의 메일 서버와 Gmail에 만들어집니다.
labels-sheet-rename-folder = 메일 서버에서도 이름이 변경되고 이동됩니다. 안에 있는 폴더도 함께 이동합니다.
labels-sheet-rename-server = 메일 서버에서도 이름이 변경되고 이동됩니다. 안에 있는 라벨도 함께 이동합니다.
labels-sheet-new-jmap = 라벨은 메일 서버에 보관되므로 서버에도 만들어집니다.
labels-sheet-new-server = 메일 서버에도 만들어집니다.
labels-sheet-rename-gmail = Gmail에서도 변경됩니다. 안에 있는 라벨도 함께 이동합니다.
labels-sheet-new-gmail-apply = 이 대화와 Gmail의 라벨 목록에 추가됩니다.
labels-sheet-new-gmail = Gmail의 라벨 목록에 추가됩니다.
labels-cancel = 취소
labels-save = 저장
labels-create = 생성
# The sheet's fields: which account it is made in, its color, and the label it goes inside.
labels-account = 계정
labels-all-accounts = 모든 계정
labels-color = 색상
labels-color-kept-here = 색상은 이 컴퓨터에 보관됩니다.
labels-color-kept-partly = Gmail은 색상을 직접 보관하고, 다른 계정은 이 컴퓨터에 보관합니다.
labels-nest-under = 상위 항목
labels-no-parent-folder = 상위 폴더 없음
labels-no-parent-label = 상위 라벨 없음
labels-proton-folders = 폴더
labels-proton-labels = 라벨

## Notices after making or applying a label. { $name } is the label's name.

labels-created = “{ $name }” 라벨을 만들었습니다.
labels-labelled = “{ $name }” 라벨을 붙였습니다.
labels-every-account-has = 모든 계정에 이미 “{ $name }” 라벨이 있습니다.
labels-created-everywhere = 모든 계정에 “{ $name }” 라벨을 만들었습니다.
# { $refused } lists the accounts that refused it, each "address: the server's error".
labels-not-created = “{ $name }” 라벨을 만들지 못했습니다. { $refused }
labels-created-not-everywhere = “{ $name }” 라벨을 만들었지만, 다음 계정에서는 만들지 못했습니다: { $refused }

## Blocking senders. { $name } is the sender's name or address.

labels-block-one-sender = 한 번에 한 발신자만 차단할 수 있습니다.
labels-block-open-first = 발신자를 차단하려면 대화를 여십시오.
labels-unblock-offline = 차단을 해제하려면 연결이 필요합니다.
labels-unblocked = { $name } 차단 해제됨
labels-blocked = { $name } 차단됨
# The Undo pill after moving a conversation out of Blocked, which unblocks its sender too.
labels-moved-unblocked = 받은 편지함으로 이동했습니다. 발신자 차단이 해제되었습니다.
