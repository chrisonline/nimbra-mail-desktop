# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = 보기
app-cancel = 취소
app-settings-window = 설정

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = { -secrets }에서 로그인 정보를 읽을 수 없습니다. 아무것도 삭제되지 않았으며 로그인 상태도 유지됩니다. 다시 시도하고, { $os ->
        [linux] 데스크톱에서
       *[other] { -os }에서
    } 요청하면 접근을 허용하십시오.
app-keychain-waiting = { $os ->
        [linux] 데스크톱에서
       *[other] { -os }에서
    } 암호나 권한을 요청하고 있을 수 있습니다. 다른 윈도우 뒤에 있을 수도 있습니다. 응답을 받는 즉시 Nimbra가 계속 진행합니다.
app-store-unavailable = 이 { -device }에 보관된 데이터를 열 수 없습니다. 아무것도 삭제되지 않았습니다. { $os ->
        [macos] 키체인
        [windows] 자격 증명 관리자
       *[linux] 키링
    } 접근을 허용하고 Nimbra를 다시 여십시오.
app-keyring-unavailable = 로그인 정보를 저장하거나 읽을 수 없습니다. 키링이 시작되지 않았습니다. GNOME Keyring, KWallet, KeePassXC처럼 Secret Service를 제공하는 키링을 설치하거나 시작한 후 다시 시도하십시오.

## Mailbox names, as titles.

app-view-all-inboxes = 모든 받은 편지함
app-view-inbox = 받은 편지함
app-view-primary = 기본
app-view-updates = 업데이트
app-view-promotions = 프로모션
app-view-social = 소셜
app-view-starred = 별표 표시됨
app-view-snoozed = 다시 알림 설정됨
app-view-reminders = 리마인더
app-view-scheduled = 예약됨
app-view-drafts = 임시 보관함
app-view-sent = 보낸 편지함
app-view-done = 완료
app-view-all-mail = 전체 메일
app-view-important = 중요
app-view-spam = 스팸
app-view-trash = 휴지통
app-view-search = 검색
# A label whose name is not known yet.
app-view-label = 라벨

## Search fields.

app-search-placeholder = 메일 검색
app-finder-placeholder = 메일, 사람 및 제목 검색
app-palette-placeholder = 명령, 편지함 또는 검색어 입력
app-label-name = 라벨 이름

## Notices.

app-list-changed = 그사이 목록이 변경되어 아무 작업도 하지 않았습니다.
# { $whose } is the account’s address.
app-other-sign-in-expired = { $whose } 계정의 로그인이 만료되었습니다. 다시 연결하려면 해당 계정으로 전환하십시오.
app-another-sign-in-expired = 다른 계정의 로그인이 만료되었습니다. 다시 연결하려면 해당 계정으로 전환하십시오.
app-microsoft-expired = Microsoft 로그인이 만료되었습니다. 계속하려면 다시 로그인하십시오.
app-password-refused = 서버가 이 계정의 암호를 더 이상 받아들이지 않습니다. 계속하려면 다시 로그인하십시오.
app-token-refused = 서버가 이 계정의 API 토큰을 더 이상 받아들이지 않습니다. 계속하려면 다시 로그인하십시오.
app-google-expired = Google 로그인이 만료되었습니다. 계속하려면 다시 연결하십시오.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [1] 영구적으로 삭제하겠습니까?
       *[other] { $n }개를 영구적으로 삭제하겠습니까?
    }
app-delete-forever-body = 서버에서 영구적으로 삭제됩니다. 이 작업은 실행 취소할 수 없습니다.
app-delete-forever = 영구적으로 삭제
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = { $name }의 접근을 허용하겠습니까?
app-allow-assistant-body = { $name }에서 Nimbra의 어시스턴트 도구를 사용하려고 합니다. 설정 › 어시스턴트 MCP에서 켠 계정에만 접근할 수 있으며, 무엇이든 보내기 전에 Nimbra가 먼저 묻습니다. 읽은 메일은 해당 어시스턴트의 제공업체로 전송됩니다.
app-allow-assistant = 허용
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = { $name } 대신 보내겠습니까?
app-assistant-send-body = { $name }에서 { $account } 주소로 보낼 이 메시지를 작성했습니다. 그대로 보내거나 먼저 편집하십시오. 보낸 후 몇 초 동안은 실행 취소할 수 있습니다.
app-assistant-send = 보내기
app-assistant-edit = 편집
app-assistant-send-new = 신규
app-assistant-send-from = 보낸 사람
app-assistant-send-to = 받는 사람
app-assistant-send-cc = 참조
app-assistant-send-bcc = 숨은 참조
app-assistant-send-subject = 제목
app-assistant-send-files = 파일
app-assistant-sending = { $name } 대신 보내는 중…
app-assistant-unsent = 보내지 않았습니다. 임시 저장 메일은 임시 보관함에 그대로 있습니다.
app-full-access-title = 권한이 하나 더 필요합니다
app-full-access-body = 영구적으로 삭제하려면 Google의 전체 메일 접근 권한이 필요하며, Nimbra는 필요할 때까지 이 권한을 요청하지 않습니다. 허용할 수 있도록 브라우저에서 Google이 열리며, 허용하기 전에는 아무것도 삭제되지 않습니다.
app-full-access-continue = 브라우저에서 계속
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] 스팸을 비우겠습니까?
       *[trash] 휴지통을 비우겠습니까?
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [1] 스팸에 있는 모든 항목이 서버에서 영구적으로 삭제됩니다. 이 작업은 실행 취소할 수 없습니다.
           *[other] 계정 { $n }개 모두에서 스팸에 있는 모든 항목이 서버에서 영구적으로 삭제됩니다. 이 작업은 실행 취소할 수 없습니다.
        }
       *[trash] { $n ->
            [1] 휴지통에 있는 모든 항목이 서버에서 영구적으로 삭제됩니다. 이 작업은 실행 취소할 수 없습니다.
           *[other] 계정 { $n }개 모두에서 휴지통에 있는 모든 항목이 서버에서 영구적으로 삭제됩니다. 이 작업은 실행 취소할 수 없습니다.
        }
    }
app-empty-bin = { $bin ->
        [spam] 스팸 비우기
       *[trash] 휴지통 비우기
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = “{ $name }”을(를) 삭제하겠습니까?
app-delete-folder-body = 이 계정 서버의 폴더이므로 안에 있는 메일과 함께 삭제됩니다.
app-delete-label-body = 라벨이 Gmail에서 제거됩니다. 라벨이 붙은 메일은 그대로 남습니다.
app-delete-proton-label-body = 라벨이 Proton Mail에서 제거됩니다. 라벨이 붙은 메일은 그대로 남습니다.
app-delete-proton-folder-body = 폴더가 Proton Mail에서 제거됩니다. 안에 있던 메일은 “전체 메일”에 남습니다.
app-delete-folder = 폴더 삭제
app-delete-label = 라벨 삭제
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [1] 이 계정에서 제거됩니다:
       *[other] 계정 { $n }개에 이 라벨이 있습니다. 제거할 계정을 선택하십시오:
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = 다시 로그인
app-status-sign-in = 로그인
app-status-microsoft-ended = Microsoft에서 이 계정의 로그인을 종료했습니다. 다시 로그인할 수 있도록 Nimbra가 브라우저에서 Microsoft를 엽니다.
app-status-waiting-microsoft = Microsoft 응답 대기 중
app-status-waiting-google = Google 응답 대기 중
app-status-finish-in-browser = 브라우저에서 로그인을 완료한 다음 여기로 돌아오십시오.
app-status-google-app-password = Google이 이 계정의 앱 암호를 더 이상 받아들이지 않습니다. 새 앱 암호로 다시 로그인하십시오.
app-status-jmap-password = 서버가 이 계정의 암호를 더 이상 받아들이지 않습니다. 다시 로그인하거나, 서버에서 앱 암호나 API 키를 제공한다면 그것을 사용하십시오.
app-status-jmap-token = 서버가 이 계정의 API 토큰을 더 이상 받아들이지 않습니다. 새 토큰으로 다시 로그인하십시오.
app-status-own-servers = 메일 서버가 이 계정의 암호를 더 이상 받아들이지 않습니다. 다시 로그인하거나, 계정에서 2단계 로그인을 사용하는 경우 앱 암호를 사용하십시오.
app-status-connect = 받은 편지함 연결
app-status-first-gmail = Google 계정의 앱 암호로 Gmail을 추가하거나 다른 주소를 추가하십시오. 메일은 암호화되어 이 { -device }에 저장됩니다.
app-status-add-gmail = Gmail 추가
app-status-google = 로그인할 수 있도록 Nimbra가 브라우저에서 Google을 엽니다. Nimbra는 메일을 읽고 보관하며, 작성한 메일을 보낼 수 있습니다. 메일을 영구적으로 삭제할 때는 먼저 Google에 권한을 요청합니다.
app-status-connect-gmail = Gmail 연결
app-status-failed = 문제가 발생했습니다
app-status-try-again = 다시 시도
app-status-waiting-secrets = { $os ->
        [macos] 키체인 응답 대기 중
        [windows] 자격 증명 관리자 응답 대기 중
       *[linux] 키링 응답 대기 중
    }
app-status-fetching = 받은 편지함을 가져오는 중
app-status-few-seconds = 몇 초 정도 걸립니다.
app-welcome-private = Nimbra는 메일 제공업체를 통해 로그인합니다. 메일은 암호화되어 이 { -device }에 저장됩니다.
app-status-other-address = 다른 주소 사용
app-google-before = 이전에 Google로 로그인했습니까?
app-use-google-sign-in = Google 로그인 사용
app-google-stuck = Google 페이지에서 진행되지 않습니까?
app-use-app-password = 앱 암호 사용

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = 알림이 작동합니다.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
       *[other] 새로운 메시지 { $n }개 더 있음
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = 아직 답장 없음
app-mailbox-back-from-snooze = 다시 돌아온 대화
app-mailbox-not-checked = { $n ->
       *[other] 계정 { $n }개를 확인할 수 없어 나머지 계정을 표시합니다.
    }
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = 임시 저장 메일을 삭제하지 못했습니다: { $error }
app-mailbox-account-offline = 해당 계정이 오프라인 상태입니다. 다시 연결되면 변경 사항이 적용됩니다.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = 메일을 보낼 계정을 추가하거나, 대신 보고서를 복사하십시오.
app-diagnostics-composing = 작성 중인 메시지를 완료하거나 닫은 다음 다시 시도하십시오.
app-diagnostics-not-opened = 메시지를 열 수 없습니다. 대신 보고서를 복사하십시오.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    어떤 일이 있었으며, 그때 무엇을 하고 있었습니까?{"\u000A"}{"\u000A"}{"\u000A"}진단 보고서가 첨부되어 있습니다. 보고서에는 메일, 주소 또는 암호가 포함되어 있지 않습니다.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = 이 Mac의 연락처를 사용하여 주소를 제안하고, 검색에서 사람을 찾으며, 사진을 표시합니다. 어디에도 전송되지 않습니다.
app-contacts-restricted = 이 Mac에서는 Apple 연락처를 사용할 수 없습니다.
app-contacts-denied = Nimbra에 연락처 읽기 권한이 없습니다. 시스템 설정에서 허용할 수 있습니다.
app-contacts-not-asked = 연락처를 읽으려면 Nimbra에 권한이 필요합니다.
app-contacts-waiting = macOS에서 접근 권한을 요청하기를 기다리는 중입니다.
app-contacts-not-read = 연락처를 읽을 수 없습니다.
app-contacts-reading = 연락처를 읽는 중입니다.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] 이 Mac에 이메일 주소가 있는 연락처가 없습니다.
       *[other] 이메일 주소가 있는 연락처 { $count }개.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = { $date }까지 보관됨
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
       *[other] 채우는 중: 지금까지 대화 { $count }개
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
       *[other] 메시지 다운로드 중: 대화 { $count }개 남음
    }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = 다운로드

## The loading screen, while the first load waits for the server.

app-loading-slow = 메일 서버의 응답이 늦어지고 있습니다. 편지함이 크면 처음에는 몇 분 걸릴 수 있습니다. Nimbra가 자동으로 계속 시도하므로 따로 하실 일은 없습니다.
app-loading-rate-limited = 메일 서비스에서 Nimbra에 잠시 속도를 늦추도록 요청했습니다. 자동으로 계속 시도하므로 따로 하실 일은 없습니다.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit). { $account } is its address.
app-cooldown-card = { $account } 동기화 일시 중지됨: 메일 서비스 한도에 도달함
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = { $time } 후 다시 시도
# The same, once the wait is over and it is being checked.
app-cooldown-now = 다시 시도하는 중…
# The notification when that starts.
app-cooldown-title = 동기화 일시 중지됨
app-cooldown-body = { $account } 계정이 메일 서비스 한도에 도달했습니다. Nimbra가 { $time } 후 자동으로 다시 시도합니다.
