database-panel = Banco de dados
cmd-database-focus = Banco de dados: mostrar
cmd-database-new = Banco de dados: nova conexão
database-connections = Conexões
database-new = Nova conexão
database-empty = Nenhuma conexão ainda.
database-empty-note = PostgreSQL, MySQL, MariaDB e SQLite. A IDE só conecta quando você pede.
database-test = Testar conexão
database-testing = Conectando…
database-tested = Conectou: { $version } ({ $ms } ms)
database-edit = Editar
database-duplicate = Duplicar
database-copy = { $name } (cópia)
database-copy-n = { $name } (cópia { $n })
database-delete = Apagar
database-delete-title = Apagar a conexão { $name }?
database-delete-detail = A conexão sai da IDE, e a senha sai do chaveiro se nenhuma outra conexão a usar. O banco não muda.
database-password-left = A conexão foi apagada, mas a senha continua no chaveiro. { $error }
database-cancel = Cancelar
database-save = Salvar
database-saving = Salvando…
database-form-new = Nova conexão
database-form-edit = Editar conexão
database-url = Colar uma URL
database-url-hint = Opcional. Preenche os campos abaixo, com a senha se ela estiver na URL.
database-bad-url = Não é uma URL de banco. Exemplo: postgres://ana@localhost/loja
database-kind = Tipo
database-name = Nome
database-path = Arquivo
database-browse = Escolher…
database-host = Servidor
database-port = Porta
database-database = Banco
database-user = Usuário
database-optional = opcional
database-password = Senha
database-password-keychain = Guardar no chaveiro do sistema
database-password-ask = Não guardar
database-password-env = Variável de ambiente
database-password-stored = guardada; deixe vazio para manter
database-password-keychain-hint = A senha não vai para o arquivo de configuração.
database-password-ask-hint = A IDE pergunta uma vez cada vez que é aberta, e não a guarda. Aqui, ela serve só para o teste.
database-password-env-hint = O nome da variável. A IDE lê o valor do ambiente em que foi aberta.
database-tls = Criptografia (TLS)
database-tls-verify = Ligada, conferindo o servidor
database-tls-unverified = Ligada, sem conferir o servidor
database-tls-off = Desligada
database-tls-verify-hint = Só conecta se o certificado for mesmo deste servidor.
database-tls-unverified-hint = Aceita qualquer certificado: alguém na rede pode se passar pelo servidor e ver a senha.
database-tls-off-hint = O que passa pela rede pode ser lido. Use só por um túnel ou uma rede em que você confia.
database-tls-local-hint = O servidor é esta máquina: nada passa pela rede.
database-ca = Certificado da autoridade
database-ca-hint = Um arquivo .pem, se o servidor usa uma autoridade própria (comum em nuvem e em empresas).
database-read-only = Somente leitura
database-read-only-hint = Evita mudanças por engano. Para uma garantia, use um usuário do banco que só possa ler.
database-read-only-file-hint = O arquivo é aberto sem permissão de escrita.
database-writes = escrita
database-writes-hint = As consultas desta conexão podem mudar os dados.
database-required = Preencha este campo.
database-bad-port = Um número de 1 a 65535.
database-name-taken = Já existe uma conexão com este nome.
database-check-fields = Confira os campos marcados.
database-discard-title = Descartar o que você preencheu?
database-discard-detail = As mudanças desta conexão ainda não foram salvas.
database-discard = Descartar
database-keep-editing = Continuar editando
database-error-timeout = O servidor não respondeu a tempo. Confira o endereço, a porta e se uma VPN é necessária.
database-error-no-path = Falta o arquivo do banco.
database-error-no-user = Falta o usuário.
database-error-bad-ca = O arquivo do certificado da autoridade não pôde ser lido, ou não é um .pem.
database-error-certificate = O certificado do servidor não foi aceito: é de outro endereço, venceu ou vem de uma autoridade que a IDE não conhece. Se o servidor tem uma autoridade própria, informe o certificado dela.
database-error-no-tls = O servidor não oferece criptografia. Desligue-a só se você confia na rede até ele.
database-error-other = Não deu certo ({ $code }).
database-error-keychain = O chaveiro do sistema não respondeu: { $error }. Destranque-o, ou escolha outra forma para a senha.
database-error-env = A variável { $name } não existe no ambiente em que a IDE foi aberta.
database-error-host = O processo que fala com o banco parou: { $error }
database-error-file = O arquivo das conexões não pôde ser lido ou gravado: { $error }
cmd-database-run = Banco de dados: rodar a instrução do cursor ou a seleção
cmd-database-cancel = Banco de dados: cancelar a consulta
cmd-database-pick = Banco de dados: escolher a conexão deste arquivo
database-results = Resultados
database-no-results = Rode uma instrução de um arquivo .sql para ver o resultado aqui.
database-pick = Escolher a conexão
database-no-connection = Sem conexão
database-no-statement = Ponha o cursor numa instrução SQL, ou selecione uma.
database-not-sql = Abra um arquivo .sql, ou selecione o SQL a rodar.
database-new-query = Nova consulta…
database-refresh = Atualizar a árvore
database-disconnect = Desconectar
database-connect = Conectar
database-retry = Tentar de novo
database-ask-password = A senha desta conexão. Vale até fechar a IDE.
database-loading = Carregando…
database-no-tables = Nenhuma tabela.
database-no-match = Nenhuma tabela com este nome.
database-filter-tables = Filtrar tabelas
database-more-tables = { $count ->
    [one] Mais { $count } tabela; use o filtro.
   *[other] Mais { $count } tabelas; use o filtro.
}
database-index = índice
database-unique-index = índice único
database-browse-rows = Ver as linhas
database-copy-name = Copiar o nome
database-run = Rodar
database-running = Rodando… { $time }
database-cancelling = Cancelando… { $time }
database-cancelled = Cancelada.
database-busy = { $name } ainda está rodando uma consulta. Espere ou cancele.
database-done = Pronto
database-rows = { $count ->
    [one] { $count } linha
   *[other] { $count } linhas
}
database-rows-partial = { $count ->
    [one] Primeira linha; há mais
   *[other] Primeiras { $count } linhas; há mais
}
database-affected = { $count ->
    [one] { $count } linha alterada
   *[other] { $count } linhas alteradas
}
database-more-rows = Mais { $count } linhas
database-too-much = a grade está cheia; salve em arquivo para ter o resto
database-cut = { $count ->
    [one] { $count } valor passou de 64 KB e foi cortado
   *[other] { $count } valores passaram de 64 KB e foram cortados
}
database-save-as = Salvar como
database-saving-rows = Salvando… { $count } linhas, { $time }
database-saved = { $file }: { $count } linhas salvas.
database-saved-partial = { $file }: só as { $count } linhas da grade. Rode de novo para salvar o resultado todo.
database-save-failed = Não deu para salvar: { $error }
database-danger-where = Mudar todas as linhas em { $name }? A instrução não tem WHERE.
database-danger-drop = Apagar isto em { $name }?
database-danger-more = { $count ->
    [one] … e mais { $count } linha
   *[other] … e mais { $count } linhas
}
database-error-closed = O resultado foi fechado. Rode de novo para ver mais.
database-error-params = A instrução tem parâmetros ($1, ?). Troque-os por valores.
database-error-lost = A conexão com o servidor caiu. Tente de novo para reconectar.
## Agentes (entrega 1c)
database-agents = Agentes
database-agents-off = Desligado
database-agents-ask = Perguntar
database-agents-read = Liberado para leitura
database-agents-off-hint = Os agentes nem sabem desta conexão.
database-agents-ask-hint = Cada consulta espera a sua aprovação. O resultado vai para o agente e o provedor dele.
database-agents-read-hint = Consultas de leitura rodam sem perguntar, e o resultado vai para o agente e o provedor dele. O mais seguro é um usuário do banco que só lê.
database-agents-read-writes-hint = Só vale com "somente leitura" ligado. Nesta conexão, cada consulta continua esperando a sua aprovação.
database-form-proposed = Proposta de { $who }. Confira o endereço antes de digitar a senha.
database-agent-notify = { $who } pede acesso ao banco: { $name }
database-agent-wants-query = { $who } quer consultar { $name }
database-agent-wants-write = { $who } quer ESCREVER em { $name }
database-agent-wants-schema = { $who } quer ver as tabelas de { $name }
database-agent-wants-add = { $who } propõe a conexão { $name }
database-agent-reason = Motivo, segundo o agente: { $reason }
database-agent-schema-note = Só nomes e tipos, sem os dados. Vale para esta conexão até fechar a IDE.
database-agent-query-note = Até { $count } linhas vão para o agente e o provedor dele.
database-agent-write-note = A mudança vale na hora, e a IDE não a desfaz.
database-agent-no-where = Sem WHERE: muda todas as linhas.
database-agent-drop = Apaga dados ou estruturas do banco.
database-agent-allow = Permitir
database-agent-refuse = Recusar
database-agent-review = Revisar…
database-agent-running = { $who } está consultando { $name }…
database-agent-log = Consultas dos agentes
database-agent-copy-sql = Copiar o SQL
database-agent-clear-log = Limpar a lista
database-agent-failed = erro
database-agent-was-refused = recusada
database-ago-now = agora
database-ago-minutes = há { $n } min
database-ago-hours = há { $n } h
database-ago-days = há { $n } d
database-agent-unknown = Não há conexão "{ $name }" para agentes. As que há: idetea db list
database-agent-read-only = "{ $name }" é somente leitura. Só o usuário muda isso.
database-agent-exists = Já há uma conexão com o nome "{ $name }".
database-agent-refused = O usuário recusou.
database-agent-cancelled = O usuário cancelou.
database-agent-saved = Conexão salva.
database-agent-no-table = Não há tabela "{ $table }".
database-agent-many-tables = Há mais de uma; diga o schema: { $tables }
database-agent-too-long = A consulta passou de { $seconds } s e foi cancelada.
database-agent-too-big = pedido grande demais
database-agent-invalid = Pedido inválido: { $error }
db-bad-arg = idetea db: argumento inválido: { $arg }
db-missing = idetea db: falta { $what }
db-url-password = idetea db: a URL tem uma senha. Tire-a: quem digita a senha é o usuário, na IDE.
db-waiting = idetea db: esperando a IDE. Se ela pedir, o usuário aprova no painel Banco de dados.
db-no-ide = idetea db: nenhuma IDE respondeu em { $root }. Ela precisa estar aberta neste projeto, com a extensão de banco de dados ligada.
db-timeout = idetea db: sem resposta no prazo; o pedido foi retirado.
db-lost = idetea db: a IDE fechou antes de responder.
db-more = idetea db: só as primeiras { $count } linhas; há mais (--limit, ou filtre no SQL)
db-usage =
    Uso: idetea db <comando>. A IDE precisa estar aberta no projeto, e o usuário aprova cada consulta, a não ser que tenha liberado a conexão.

      list
          as conexões, uma por linha (JSON): name, kind, read_only e access
      schema <connection> [table]
          as tabelas, ou as colunas, chaves e índices de uma
      query <connection> <sql|-> [--limit N] [--format jsonl|csv|tsv] [--max-time 60] [--write]
          roda uma instrução e imprime as linhas (JSONL; 200 no máximo, ou --limit até 10000). - lê o SQL da entrada. Sem --write, nada é gravado
      add <name> --kind postgres|mysql|sqlite [--host H] [--port N] [--database D] [--user U]
          --tls verify|unverified|off, --ca file.pem, --password-env VAR; --path file.db; --url URL
          propõe uma conexão; o usuário revisa, digita a senha e salva

    Em todos: --reason "por quê" (o usuário lê), --source <quem pede>, --timeout <segundos> (600)
    Saída: 0 ok, 1 erro do banco, 2 pedido inválido, 3 IDE fechada, 4 sem resposta, 5 recusado ou cancelado pelo usuário, 6 a IDE fechou no meio
