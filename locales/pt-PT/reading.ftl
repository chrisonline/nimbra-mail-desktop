# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Concluído
reading-delete = Eliminar
reading-mark-done = Marcar como concluído
reading-snooze = Adiar
reading-star = Marcar com estrela
reading-remove-star = Remover estrela
reading-add-label = Adicionar etiqueta
reading-move-to = Mover para
reading-move-to-trash = Mover para o lixo
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Descartar rascunho
reading-more-actions = Mais ações
reading-back-to-list = Voltar à lista
reading-toggle-list = Mostrar ou ocultar a lista de mensagens
reading-edit-draft = Editar rascunho
reading-edit-draft-tip = Abrir este rascunho no editor
reading-previous-thread = Conversa anterior
reading-next-thread = Conversa seguinte

## A message's header

reading-reply-to-message = Responder a esta mensagem
reading-reply-all-to-message = Responder a todos nesta mensagem
reading-forward-message = Reencaminhar esta mensagem
reading-text-size = Tamanho do texto
reading-message-actions = Mais ações para esta mensagem
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Até { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = para { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = para { $first }, { $second } e mais { $n }
reading-to-you = para si
reading-to-undisclosed = para destinatários não revelados
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = mim
# The sender, when it is one of the user's own addresses without a name.
reading-me = Eu

## The details card under a message's header

reading-field-from = De
reading-field-to = Para
reading-field-cc = Cc
reading-field-reply-to = Responder a
reading-field-date = Data
# The header as text, copied by "Copy all": one line each.
reading-copied-from = De: { $value }
reading-copied-to = Para: { $value }
reading-copied-cc = Cc: { $value }
reading-copied-reply-to = Responder a: { $value }
reading-copied-date = Data: { $value }
# A pill beside the user's own address.
reading-you = Eu
reading-copied = Copiado
reading-copy-all = Copiar tudo
reading-copy-address = Copiar endereço
reading-copy-date = Copiar data
reading-code = Código de verificação
reading-copy-code = Copiar código

## Attachments

reading-quick-look = Visualização rápida
reading-show-in-folder = Mostrar na pasta
reading-add-to-calendar = Adicionar ao calendário
reading-event-all-day = Todo o dia
reading-event-range = { $start } – { $end }
reading-event-cancelled = Cancelado
reading-event-join = Participar
reading-event-copy-phone = Copiar número
reading-saved = Guardado
reading-save-ask = Guardar…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Guardado em { $folder }
reading-save-to = Guardar em { $folder }
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = FICHEIRO
reading-attachments-need-account = Os anexos precisam de uma conta ligada.
reading-preview-failed = Não foi possível pré-visualizar o ficheiro: { $error }
reading-save-failed = Não foi possível guardar o anexo: { $error }
reading-ask-save-failed = Não foi possível perguntar onde guardar: { $error }
reading-download-failed = Não foi possível obter o anexo: { $error }
reading-open-not-what-it-says = Este anexo não é o que o nome indica, por isso não foi aberto.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = { $folder } não existe, por isso foi guardado em Transferências.

## The thread

reading-remove-label = Remover etiqueta
reading-in-trash-own-server = No lixo. O servidor de e-mail pode eliminá-la passado algum tempo.
reading-in-trash-gmail = No lixo. O Gmail elimina-a definitivamente ao fim de 30 dias.
reading-restore = Restaurar
reading-in-spam = Esta mensagem está no Spam. Cuidado com as ligações e os anexos.
reading-not-spam = Não é spam
reading-unsubscribe = Cancelar subscrição
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Abre { $host } no navegador para cancelar a subscrição
reading-unsubscribe-opens-page = Abre a página da lista no navegador para cancelar a subscrição
reading-unsubscribe-prepares = Prepara um e-mail de cancelamento para enviar
reading-unsubscribe-invalid = O endereço de cancelamento desta lista não é válido.
reading-unsubscribe-busy = Termine ou feche o que está a escrever e clique novamente em Cancelar subscrição.
reading-expand-all = Expandir tudo
reading-collapse-all = Recolher tudo
# The button on a reply's quoted history.
reading-quoted-show = Mostrar conteúdo recortado
reading-quoted-hide = Ocultar conteúdo expandido
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } mensagem fora do Lixo
       *[other] { $n } mensagens fora do Lixo
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } mensagem fora do Spam
       *[other] { $n } mensagens fora do Spam
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } mensagem eliminada
       *[other] { $n } mensagens eliminadas
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } mensagem no Spam
       *[other] { $n } mensagens no Spam
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } mensagem no Lixo ou no Spam
       *[other] { $n } mensagens no Lixo ou no Spam
    }
reading-aside-show = Mostrar
reading-message-deleted = Eliminada
reading-message-in-spam = No spam
reading-aside-hide = Ocultar
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } mensagem oculta
       *[other] { $n } mensagens ocultas
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = de { $names }
reading-senders-two = { $a } e { $b }
reading-senders-three = { $a }, { $b } e { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } e mais { $n }
       *[other] { $a }, { $b } e mais { $n }
    }

## A message's body

reading-long-message = Esta mensagem é longa, por isso o resto não é mostrado.
reading-show-whole-message = Mostrar a mensagem completa
reading-images-hidden = As imagens remotas estão ocultas para proteger a sua privacidade.
reading-load-images = Carregar imagens
reading-images-off = As imagens estão ocultas na vista de leitura.
reading-show-images = Mostrar imagens
reading-images-shown = As imagens estão visíveis na vista de leitura.
reading-hide-images = Ocultar imagens
reading-images-always-from = Sempre de { $sender }
reading-images-unverified = O Nimbra não conseguiu verificar este remetente.
reading-images-failed = Este e-mail não passou na verificação do remetente, por isso as imagens não serão carregadas automaticamente.
# An image that is not shown, with its description.
reading-image-alt = Imagem: { $alt }
reading-no-content = Sem conteúdo
reading-load-failed = Não foi possível carregar esta mensagem.
reading-show-failed = Não foi possível mostrar esta mensagem.
reading-try-again = Tentar novamente
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Resumo
reading-brief-from =
    { $n ->
        [one] de { $n } mensagem
       *[other] de { $n } mensagens
    }

## Notices

reading-no-html = Esta mensagem não tem versão HTML para mostrar.
reading-original-unavailable = A vista original não está disponível neste sistema.
reading-still-loading = A mensagem ainda está a carregar. Tente novamente daqui a pouco.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Impresso a partir do Nimbra em { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Conversa · { $n } mensagem
       *[other] Conversa · { $n } mensagens
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Mensagem { $place } de { $n }
reading-print-message = Mensagem
reading-print-no-subject = (sem assunto)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = para { $names }
reading-print-cc = cc { $names }
reading-print-opened-pdf = Este ambiente de trabalho não tem diálogo de impressão, por isso abriu como PDF. Imprima a partir daí.
reading-print-failed = Não foi possível preparar as páginas para impressão. Tente novamente daqui a pouco.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Esta mensagem é demasiado grande para ser mostrada aqui.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = Assinado
reading-smime-signed-encrypted = Assinado e encriptado
reading-smime-unverified = Assinatura não verificada
reading-smime-mismatch = Signatário não corresponde
reading-smime-invalid = Assinatura inválida
reading-smime-encrypted = Encriptado
reading-smime-locked = Impossível desencriptar
reading-smime-trusted-detail = A assinatura é válida e o respetivo certificado é fidedigno. A mensagem não foi alterada desde que foi assinada.
reading-smime-unverified-detail = A assinatura é válida, mas o certificado provém de uma autoridade em que este { -device } não confia.
reading-smime-mismatch-detail = A assinatura é válida, mas o certificado é de um endereço que não é o do remetente.
reading-smime-invalid-detail = A mensagem foi alterada depois de ser assinada, ou a assinatura está danificada.
reading-smime-encrypted-detail = Esta mensagem foi encriptada para si e desencriptada neste { -device }.
reading-smime-locked-detail = Esta mensagem está encriptada para um certificado que não está neste { -device }. Importe-o nas Definições para a ler.

reading-view-eml = Ver código-fonte
reading-source-title = Código-fonte da mensagem
reading-source-tab-full = Mensagem completa
reading-source-tab-headers = Cabeçalhos
reading-source-copy-eml = Copiar código-fonte
reading-source-copy-headers = Copiar cabeçalhos
reading-source-save-eml = Guardar código-fonte
reading-source-loading = A carregar código-fonte…
reading-source-unavailable = O código-fonte não está disponível para esta mensagem.
reading-source-failed = Não foi possível carregar o código-fonte: { $error }
reading-source-truncated = A mostrar os primeiros 256 KB para manter a visualização fluida. Use Copiar código-fonte ou Guardar código-fonte para a mensagem completa.
reading-source-too-large = Esta mensagem tem mais de 10 MB, por isso não foi copiada para a área de transferência. Use Guardar código-fonte.
reading-source-copied = Código-fonte copiado
reading-source-saved = Guardado: { $name }
