# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = 완료
reading-delete = 삭제
reading-mark-done = 완료로 표시
reading-snooze = 다시 알림
reading-star = 별표 표시
reading-remove-star = 별표 제거
reading-add-label = 라벨 추가
reading-move-to = 이동
reading-move-to-trash = 휴지통으로 이동
# In Drafts, the trash button deletes the draft.
reading-discard-draft = 임시 저장 메일 폐기
reading-more-actions = 기타 동작
reading-back-to-list = 목록으로 돌아가기
reading-toggle-list = 메시지 목록 보기 또는 가리기
reading-edit-draft = 임시 저장 메일 편집
reading-edit-draft-tip = 이 임시 저장 메일을 편집기에서 열기
reading-previous-thread = 이전 대화
reading-next-thread = 다음 대화

## A message's header

reading-reply-to-message = 이 메시지에 답장
reading-reply-all-to-message = 이 메시지에 전체 답장
reading-forward-message = 이 메시지 전달
reading-text-size = 텍스트 크기
reading-message-actions = 이 메시지에 대한 기타 동작
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = { $when }까지
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = 받는 사람: { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = 받는 사람: { $first }, { $second } 외 { $n }명
reading-to-you = 받는 사람: 나
reading-to-undisclosed = 받는 사람: 숨은 수신자
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = 나
# The sender, when it is one of the user's own addresses without a name.
reading-me = 나

## The details card under a message's header

reading-field-from = 보낸 사람
reading-field-to = 받는 사람
reading-field-cc = 참조
reading-field-reply-to = 회신 주소
reading-field-date = 날짜
# The header as text, copied by "Copy all": one line each.
reading-copied-from = 보낸 사람: { $value }
reading-copied-to = 받는 사람: { $value }
reading-copied-cc = 참조: { $value }
reading-copied-reply-to = 회신 주소: { $value }
reading-copied-date = 날짜: { $value }
# A pill beside the user's own address.
reading-you = 나
reading-copied = 복사됨
reading-copy-all = 모두 복사
reading-copy-address = 주소 복사
reading-copy-date = 날짜 복사
reading-code = 인증 코드
reading-copy-code = 코드 복사

## Attachments

reading-quick-look = 훑어보기
reading-show-in-folder = 폴더에서 보기
reading-add-to-calendar = 캘린더에 추가
reading-event-all-day = 종일
reading-event-range = { $start } – { $end }
reading-event-cancelled = 취소됨
reading-event-join = 참여
reading-event-copy-phone = 번호 복사
reading-saved = 저장됨
reading-save-ask = 저장…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = { $folder }에 저장됨
reading-save-to = { $folder }에 저장
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = 파일
reading-attachments-need-account = 첨부 파일을 사용하려면 연결된 계정이 필요합니다.
reading-preview-failed = 파일을 미리 볼 수 없습니다: { $error }
reading-save-failed = 첨부 파일을 저장할 수 없습니다: { $error }
reading-ask-save-failed = 저장 위치를 물어볼 수 없습니다: { $error }
reading-download-failed = 첨부 파일을 가져올 수 없습니다: { $error }
reading-open-not-what-it-says = 이 첨부 파일은 이름과 실제 내용이 달라 열지 않았습니다.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = { $folder } 폴더가 없어 다운로드 폴더에 저장했습니다.

## The thread

reading-remove-label = 라벨 제거
reading-in-trash-own-server = 휴지통에 있습니다. 메일 서버에서 일정 시간이 지나면 삭제할 수 있습니다.
reading-in-trash-gmail = 휴지통에 있습니다. Gmail은 30일이 지나면 영구적으로 삭제합니다.
reading-restore = 복원
reading-in-spam = 이 메시지는 스팸에 있습니다. 링크와 첨부 파일에 주의하십시오.
reading-not-spam = 스팸 아님
reading-unsubscribe = 구독 취소
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = 구독을 취소하려면 브라우저에서 { $host } 열기
reading-unsubscribe-opens-page = 구독을 취소하려면 브라우저에서 메일링 리스트 페이지 열기
reading-unsubscribe-prepares = 보낼 수 있도록 구독 취소 이메일을 준비합니다
reading-unsubscribe-invalid = 이 메일링 리스트의 구독 취소 주소가 유효하지 않습니다.
reading-unsubscribe-busy = 작성 중인 메시지를 완료하거나 닫은 다음 구독 취소를 다시 클릭하십시오.
reading-expand-all = 모두 펼치기
reading-collapse-all = 모두 접기
# The button on a reply's quoted history.
reading-quoted-show = 생략된 내용 보기
reading-quoted-hide = 펼친 내용 가리기
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
       *[other] 휴지통에 없는 메시지 { $n }개
    }
reading-aside-not-in-spam =
    { $n ->
       *[other] 스팸에 없는 메시지 { $n }개
    }
reading-aside-deleted =
    { $n ->
       *[other] 삭제된 메시지 { $n }개
    }
reading-aside-in-spam =
    { $n ->
       *[other] 스팸에 있는 메시지 { $n }개
    }
reading-aside-in-trash-or-spam =
    { $n ->
       *[other] 휴지통 또는 스팸에 있는 메시지 { $n }개
    }
reading-aside-show = 보기
reading-message-deleted = 삭제됨
reading-message-in-spam = 스팸
reading-aside-hide = 가리기
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
       *[other] 숨겨진 메시지 { $n }개
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = 보낸 사람: { $names }
reading-senders-two = { $a } 및 { $b }
reading-senders-three = { $a }, { $b } 및 { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
       *[other] { $a }, { $b } 외 { $n }명
    }

## A message's body

reading-long-message = 메시지가 길어서 나머지 부분은 표시되지 않습니다.
reading-show-whole-message = 전체 메시지 보기
reading-images-hidden = 개인 정보 보호를 위해 원격 이미지를 숨겼습니다.
reading-load-images = 이미지 불러오기
reading-images-off = 읽기 도우미에서 이미지를 숨겼습니다.
reading-show-images = 이미지 보기
reading-images-shown = 읽기 도우미에서 이미지를 표시합니다.
reading-hide-images = 이미지 숨기기
reading-images-always-from = { $sender } 항상 허용
reading-images-unverified = Nimbra가 이 보낸 사람을 확인하지 못했습니다.
reading-images-failed = 이 이메일은 보낸 사람 확인을 통과하지 못해 이미지가 자동으로 불러와지지 않습니다.
# An image that is not shown, with its description.
reading-image-alt = 이미지: { $alt }
reading-no-content = 내용 없음
reading-load-failed = 이 메시지를 불러올 수 없습니다.
reading-show-failed = 이 메시지를 표시할 수 없습니다.
reading-try-again = 다시 시도
# The AI summary over a thread, and how many messages it sums up.
reading-brief = 요약
reading-brief-from =
    { $n ->
       *[other] 메시지 { $n }개 기준
    }

## Notices

reading-no-html = 이 메시지에는 표시할 HTML 버전이 없습니다.
reading-original-unavailable = 이 시스템에서는 원본 보기를 사용할 수 없습니다.
reading-still-loading = 메시지를 아직 불러오는 중입니다. 잠시 후 다시 시도하십시오.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = { $date }에 Nimbra에서 프린트함
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
       *[other] 대화 · 메시지 { $n }개
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = 메시지 { $place }/{ $n }
reading-print-message = 메시지
reading-print-no-subject = (제목 없음)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = 받는 사람: { $names }
reading-print-cc = 참조: { $names }
reading-print-opened-pdf = 이 데스크톱에는 인쇄 대화상자가 없어 PDF로 열었습니다. 거기에서 인쇄하십시오.
reading-print-failed = 인쇄할 페이지를 준비하지 못했습니다. 잠시 후 다시 시도하십시오.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = 이 메시지는 너무 커서 여기에 표시할 수 없습니다.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size }B
reading-size-kb = { $size }KB
reading-size-mb = { $size }MB
reading-size-gb = { $size }GB
reading-size-tb = { $size }TB
reading-smime-signed = 서명됨
reading-smime-signed-encrypted = 서명 및 암호화됨
reading-smime-unverified = 서명 확인 안 됨
reading-smime-mismatch = 서명자 불일치
reading-smime-invalid = 서명 유효하지 않음
reading-smime-encrypted = 암호화됨
reading-smime-locked = 복호화할 수 없음
reading-smime-trusted-detail = 서명이 유효하며 인증서를 신뢰할 수 있습니다. 서명된 이후 메시지가 변경되지 않았습니다.
reading-smime-unverified-detail = 서명은 유효하지만, 인증서가 이 { -device }에서 신뢰하지 않는 기관에서 발급되었습니다.
reading-smime-mismatch-detail = 서명은 유효하지만, 인증서가 보낸 사람과 다른 주소용입니다.
reading-smime-invalid-detail = 서명된 후 메시지가 변경되었거나 서명이 손상되었습니다.
reading-smime-encrypted-detail = 이 메시지는 사용자용으로 암호화되었으며 이 { -device }에서 복호화되었습니다.
reading-smime-locked-detail = 이 메시지는 이 { -device }에 없는 인증서용으로 암호화되어 있습니다. 읽으려면 설정에서 인증서를 가져오십시오.

reading-view-eml = 원본 보기
reading-source-title = 메시지 원본
reading-source-tab-full = 전체 메시지
reading-source-tab-headers = 헤더
reading-source-copy-eml = 원본 복사
reading-source-copy-headers = 헤더 복사
reading-source-save-eml = 원본 저장
reading-source-loading = 원본 불러오는 중…
reading-source-unavailable = 이 메시지의 원본을 사용할 수 없습니다.
reading-source-failed = 원본을 불러오지 못했습니다: { $error }
reading-source-truncated = 뷰어 속도를 유지하기 위해 처음 256 KB만 표시합니다. 전체 메시지는 원본 복사 또는 원본 저장을 사용하세요.
reading-source-too-large = 이 메시지는 10 MB를 초과하여 클립보드에 복사하지 않았습니다. 대신 원본 저장을 사용하세요.
reading-source-copied = 원본을 복사했습니다
reading-source-saved = { $name } 저장됨
