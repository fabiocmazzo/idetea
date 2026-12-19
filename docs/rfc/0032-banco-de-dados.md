# RFC 0032 — Banco de dados: consultar sem sair da IDE, com drivers sob demanda

- **Status:** direção aprovada no painel em 2026-12-18 (ver [Decisões](#decisões)). Protótipo do
  `db-host` feito (ver [Andamento](#andamento)). Etapa 1 feita: entregas 1a, 1b e 1c.
- **Origem:** pedido em 2026-12-18: conexão com banco de dados no estilo do DataGrip, começando por alguns bancos
  relacionais, e a possibilidade de baixar drivers sob demanda.
- **Revê:** a seção "Banco de dados (fora)" da [RFC 0020](0020-tabelas.md).
- **Relaciona:** [MANIFESTO](../../MANIFESTO.pt-BR.md), [RFC 0006](0006-ide-como-cli-para-agentes.md),
  [RFC 0024](0024-terminais-de-agente-muitos-e-retomaveis.md) (o pty-host, modelo do processo auxiliar).

Marcadores: **[Fato]** conferido nesta sessão (código, medição ou documento na fonte); **[Referência]** dito por
documentação ou busca, não testado; **[Hipótese]** provável, não testado; **[Recomendação]** proposta, não decidida.

## Resumo

- **SQLite, PostgreSQL e MySQL/MariaDB vêm embutidos.** Os três, com TLS, custam uns 3 MB no download. Baixar cada
  um sob demanda daria mais trabalho do que economiza.
- **Drivers sob demanda valem para os outros** (SQL Server, Oracle, Db2, DuckDB…): pelo padrão ADBC, que já tem
  binários assinados para cada plataforma. Entram numa etapa posterior.
- **Toda conexão roda num processo auxiliar** (`idetea db-host`). Um driver que trava ou quebra não derruba a IDE.
- **Você e os agentes consultam as mesmas conexões**, configuradas num formulário. O agente pode propor uma conexão,
  mas nunca vê a senha.
- **Começa só para consultar.** Editar células no banco fica para depois, e sempre mostrando o SQL antes.

## Por que rever a decisão anterior

A RFC 0020 recusou um cliente **completo** por três princípios. A proposta só se sustenta se responder a cada um:

| Objeção da RFC 0020 | Resposta aqui |
|---|---|
| 3: editar e salvar sem perceber | Conexão nova abre em somente leitura. A grade de resultado não é editável na etapa 1. |
| 4: um segundo produto dentro da IDE | Extensão `database`, desligada por padrão, com os drivers fora do processo da IDE. |
| 7: o "shopping" | Sem diagramas, importadores, comparação de schema nem administração de servidor (ver [Fora](#fora)). |

O risco da objeção 4 continua: um cliente de banco atrai pedidos sem fim. A lista do que fica fora é o que segura.

## Os drivers

### O peso dos embutidos

**[Fato]** Medido no Linux x86_64, `lto = "thin"`, `strip`, um programa mínimo com cada driver:

| Programa | Tamanho |
|---|---|
| vazio | 0,3 MB |
| `rusqlite` 0.44 (SQLite 3.55 incluído) | 2,6 MB |
| `tokio-postgres` 0.7 | 1,1 MB |
| `mysql` 28 (Rust puro) | 2,9 MB |
| os três, com TLS (`rustls` + `ring`) | **7,6 MB; 3,4 MB com gzip** |

**[Fato]** O `.tar.gz` de Linux x86_64 da 0.27.1 tem 24,9 MB, então o acréscimo seria de uns 13%. Na IDE pode ser
menos, porque o tokio já está nela **[Hipótese]**.

### Sob demanda: as opções

| Opção | A favor | Contra |
|---|---|---|
| **ADBC** (biblioteca nativa, API em C da Apache Arrow) | Registro público com binários para os três sistemas; carrega pelo Rust; sem runtime extra | Pacotes grandes; registro mantido por uma empresa (Columnar); alguns drivers ainda em alfa |
| **JDBC** (como DataGrip e DBeaver) | A maior cobertura; baixa do Maven | Exige uma JVM instalada ou baixada |
| **Executáveis próprios**, um por banco | Controle total | Nós compilaríamos, assinaríamos e manteríamos cada driver em cada plataforma |
| **WASM** (RFC 0002) | Um arquivo para todas as plataformas | +17,6 MB do wasmtime; poucos drivers e TLS compilam para lá |
| **CLIs do usuário** (`psql`, `mysql`), como fazemos com o git | Nenhuma dependência | Cada uma com seu formato; cancelar e listar o schema ficam frágeis |

**[Recomendação]** ADBC, e só para os bancos que não são embutidos.

**[Fato]** O índice do registro (`dbc-cdn.columnar.tech/index.yaml`) lista 28 drivers com pacote para Linux x86_64.
Pacotes conferidos, todos com um arquivo de assinatura (`.sig`) e um `MANIFEST`:

| Driver | Versão | Download | Em disco | Licença |
|---|---|---|---|---|
| SQL Server | 1.9.0 | 16,0 MB | 56,6 MB | PBL (binário livre, código fechado) |
| Oracle | 0.7.1 | 13,2 MB | 46,6 MB | Apache-2.0 |
| MySQL | 0.9.0 | 13,0 MB | 46,5 MB | Apache-2.0 |
| PostgreSQL | 1.13.0 | 3,5 MB | 10,6 MB | PBL |

O MySQL por ADBC baixa 13 MB para fazer o que o embutido faz com menos de 3. Db2 está em beta e Cassandra em alfa.

**SQL Server embutido?** **[Referência]** O driver em Rust (`tiberius`) ficou sem manutenção em boa parte de 2026 e
tem forks concorrentes. Não é base boa hoje; o ADBC cobre o caso.

### Como o download funcionaria

1. Você escolhe "SQL Server" numa conexão nova. A IDE mostra nome, versão, tamanho, licença e endereço, e **só baixa
   se você confirmar**. Sem verificação de atualização sozinha.
2. O pacote é conferido antes de ser carregado. A IDE traz uma lista fixa de versões com o SHA-256 de cada pacote;
   o que não bater é descartado. Versão nova de driver chega com versão nova da IDE.
3. Fica em `~/.local/share/idetea/drivers/<driver>/<versão>/` (ou o equivalente do sistema), com opção de remover.
4. Sem internet: instalar de um arquivo baixado à mão, com a mesma conferência.

Um projeto clonado pode dizer que usa SQL Server, mas nunca faz a IDE baixar ou carregar um driver.

**Microsoft Store. [Fato]** A política 10.2.2 (documento 7.20) proíbe mudar "fundamentalmente" a funcionalidade
descrita por inclusão dinâmica de código; a 10.2.3 proíbe oferecer software de terceiros que não melhore o produto.
**[Hipótese]** Um driver pedido pelo usuário cabe nas duas, desde que a descrição na Store fale de banco de dados e
do download. É a minha leitura, não uma garantia: a resposta vem na certificação. Por isso os três embutidos importam
também aqui: a etapa 1 não depende disso.

**A testar antes da etapa 3:** carregar a biblioteca dentro do MSIX e no macOS; e em Linux antigo (os drivers usam
a glibc, e o do PostgreSQL também a libstdc++ **[Fato]**).

## Arquitetura

```
IDE (tea-ext-database)  ⇄  JSON por linha, stdin/stdout  ⇄  idetea db-host  ⇄  driver  ⇄  banco
```

- **Um processo por conexão**, o próprio executável com outro argumento, como o `idetea pty-host` **[Fato]**.
  Fechar a conexão encerra o processo.
- **O protocolo é nosso** (`connect`, `schema`, `query`, `more`, `cancel`), então driver embutido e ADBC são
  iguais para a IDE. O ADBC pode ser trocado sem mexer na interface.
- **Resultados em páginas** (500 linhas, com "mais"), com limite de memória. Nunca um `LIMIT` escondido no seu SQL.
- **Cancelar:** pelo protocolo do banco; se não responder, encerra o processo.
- **A grade:** a vista de tabela da RFC 0020 lê um texto (`Table::parse`) **[Fato]**. O resultado pode virar JSONL
  em memória, que distingue `NULL` de texto vazio. Colunas repetidas num `JOIN` ganham sufixo.

## Como se usa

- **Painel Banco** (esquerda): conexões, schemas, tabelas, colunas, chaves e índices, carregados ao abrir cada nível.
- **SQL num arquivo `.sql` comum**, ligado a uma conexão, com o nome dela sempre visível. Um atalho roda a instrução
  do cursor ou a seleção. O arquivo é seu, entra no git e funciona com agentes.
- **Resultado** no painel inferior: linhas, tempo, copiar e salvar como CSV, TSV ou JSONL.

A IDE não conecta sozinha ao abrir um projeto: "a rede só é usada quando você pede".

## Segurança

- **Senhas:** no chaveiro do sistema (crate `keyring`: Secret Service, Keychain, Credential Manager
  **[Referência]**), numa variável de ambiente, ou perguntadas a cada sessão. Nunca no config, nos argumentos do
  processo, no log nem no histórico. Sem chaveiro no Linux, a IDE pergunta.
- **Somente leitura protege de engano, não de má intenção.** No SQLite o arquivo é aberto sem escrita. No PostgreSQL
  e no MySQL é um ajuste da sessão, que um `SET` desfaz. **[Referência]** Já houve servidor MCP de PostgreSQL
  contornado assim, com um `COMMIT` no meio da consulta. A garantia real é um usuário do banco só com leitura, e a
  tela da conexão deve dizer isso.
- **Escrever:** desligar o "somente leitura" é por conexão e fica visível. `UPDATE` ou `DELETE` sem `WHERE`, `DROP` e
  `TRUNCATE` pedem confirmação, com o SQL inteiro e o nome da conexão.
- **Os dados saem da máquina:** o que um agente consulta vai para o provedor dele. O formulário diz isso ao liberar
  uma conexão para agentes, e a aprovação repete.

## Configurar uma conexão

**No painel:** "Nova conexão" abre um formulário com tipo de banco, nome, endereço, porta, banco, usuário, TLS,
senha, "somente leitura" (ligado) e o acesso dos agentes. Para SQLite, só o arquivo. Dá para colar uma URL
(`postgres://…`), que preenche os campos. **Testar conexão** mostra a versão do servidor ou o erro, antes de salvar.

Tudo, menos a senha, fica no config do usuário, em TOML legível; a senha vai para o chaveiro.

**Pelo agente:** ele propõe, você confirma.

```sh
idetea db add dev --kind postgres --host localhost --database loja --user app
```

Abre o mesmo formulário preenchido, marcado como pedido de um agente. Você revê, digita a senha, testa e salva. O
comando termina dizendo só "salva" ou "recusada". Não existe opção de senha no comando, e uma URL com senha é
recusada. Mudar ou apagar uma conexão segue o mesmo caminho. Um agente não consegue liberar o próprio acesso: esse
campo vem sempre como "perguntar".

## A camada para agentes

```sh
idetea db list                          # nomes, tipo e acesso; sem senha
idetea db schema dev [tabela]           # tabelas, ou colunas, chaves e índices de uma
idetea db query dev "select …"          # linhas em JSONL; --format csv, --limit (200 por padrão)
```

Comandos em vez de um servidor MCP: servem a qualquer agente que tenha um shell, e seguem a
[RFC 0006](0006-ide-como-cli-para-agentes.md). Um MCP pode vir depois, por cima deles.

**O acesso é por conexão, e só você muda:**

| Acesso | O que o agente consegue |
|---|---|
| Desligado | Nem vê a conexão no `list` |
| **Perguntar** (padrão) | Cada consulta aparece inteira, com o nome da conexão, e espera a sua aprovação. O schema também pede, uma vez por sessão |
| Liberado para leitura | Consulta sem perguntar. Só numa conexão em somente leitura |

É a regra do manifesto: tudo espera aprovação, a não ser que você libere no *seu* config. Um projeto não libera nada.

- **Uma instrução por consulta**, numa transação só de leitura e com tempo limite. Isso fecha o caso do `COMMIT` no
  meio. Não cobre funções do banco com efeito colateral, então "Liberado" recomenda um usuário só com leitura.
- **Escrita por agente** sempre pede aprovação, mesmo numa conexão que você abriu para escrita.
- **Você vê o que foi feito:** as consultas dos agentes aparecem no painel Banco, com horário, conexão e nº de linhas.
  Só o SQL é guardado, nunca os dados.
- **O caminho:** pedido e resposta por arquivos em `.idetea/`, como `idetea ask` e `idetea run`. A resposta tem dados
  do banco: permissão só do usuário, fora do git, apagada assim que o comando a lê.
- As instruções que a IDE escreve no `AGENTS.md`/`CLAUDE.md` ganham esses comandos só com a extensão ligada.

## Etapas

1. **Consultar**, em três entregas que funcionam sozinhas:
   - **1a:** `db-host`, os três embutidos, o formulário de conexão com teste, senhas no chaveiro.
   - **1b:** árvore do schema, rodar `.sql`, cancelar, resultado em páginas, exportar.
   - **1c:** a camada para agentes: `db list`, `schema`, `query` e `add`, acessos e registro das consultas.
2. **Trabalhar melhor:** completar tabelas e colunas pelo schema, túnel pelo `ssh` do sistema, plano de execução.
3. **Drivers sob demanda:** ADBC, com SQL Server primeiro e Oracle depois.
4. **Editar, se fizer falta:** células alteradas viram `UPDATE`s que você revê antes de rodar, numa transação.
   Só em tabela com chave primária.

**[Hipótese]** A etapa 1 fica entre 4 e 5 mil linhas com testes.

Começo por um protótipo curto: `db-host` com SQLite e PostgreSQL, sem tela, para testar protocolo, páginas e
cancelamento. Se o cancelamento ou a memória não se comportarem, o desenho muda antes de existir interface.

**Testes:** SQLite direto no CI; PostgreSQL e MySQL em contêiner, só no job de Linux.

## Fora

Diagramas, comparação e migração de schema, importação em massa, administração (usuários, backup, monitoramento),
bancos não relacionais, sincronizar conexões entre máquinas.

## Decisões

Pelo painel, em 2026-12-18:

1. **Banco de dados entra**, dentro dos limites desta RFC, como extensão desligada por padrão. Isso substitui a seção
   "Banco de dados (fora)" da RFC 0020.
2. **Drivers:** SQLite, PostgreSQL e MySQL/MariaDB embutidos; os outros sob demanda.
3. **Etapa 1 só consulta**; sem edição na grade.
4. **SQL Server** é o primeiro driver sob demanda.
5. **Pedido no comentário:** uma camada para os agentes consultarem as bases configuradas, e um painel visual para
   configurar, que o agente também possa usar. As duas entraram na etapa 1.
6. **Acesso dos agentes** numa conexão nova: "Perguntar" (no chat, no mesmo dia).

## Andamento

**2026-12-18: protótipo do `db-host`** (`crates/tea-db-host`), com SQLite e PostgreSQL, sem tela e fora do binário da
IDE. O desenho se confirmou. Medido no Linux x86_64, com o PostgreSQL 16 num contêiner na mesma máquina:

| O quê | SQLite | PostgreSQL |
|---|---|---|
| Memória do processo após 200 mil linhas (~1 KB cada), em páginas de 500 | 6 MB | 5 MB |
| Cancelar uma consulta sem fim (pior caso) | < 1 ms | 35 a 78 ms |
| Largar um resultado de 50 milhões de linhas (sem fim, no SQLite) e rodar outra | < 1 ms | 3 ms |
| Encerrar com uma consulta rodando | 50 ms | 50 ms, e o servidor para também |

O que o protótipo ensinou:

- **PostgreSQL pelo protocolo simples.** As células chegam como texto, iguais às do `psql`, para qualquer tipo. O
  estendido manda binário e pediria um leitor por tipo. A instrução é preparada antes, o que recusa várias de uma vez.
- **Páginas sem cursor nem `LIMIT`:** a IDE para de ler e o servidor para de mandar. Vale também para `SHOW` e `EXPLAIN`.
- **Cada consulta em somente leitura roda numa transação que é sempre desfeita.** Nenhuma das 16 instruções testadas
  (`COMMIT` no meio, `SET`, `DO`, `set_config`…) escreveu. Continua valendo o limite da seção Segurança: uma função do
  banco com efeito externo não é barrada.
- **Um resultado aberto segura a transação no PostgreSQL**, o que atrapalha o `VACUUM` do servidor. Por isso ele fecha
  sozinho depois de 5 minutos parado.
- **A primeira página pode demorar por causa do banco.** `generate_series` no `FROM` levou 7 s para a primeira linha.
  A tela precisa mostrar o tempo e o botão de cancelar desde o começo.

**2026-12-18: entrega 1a** (extensão `tea-ext-database`, desligada por padrão).

- **`db-host` com MySQL e MariaDB**, pelo mesmo desenho. Cancelar usa `KILL QUERY` noutra conexão. Nos dois, nenhuma das
  18 instruções testadas em somente leitura escreveu.
- **TLS** conferindo o certificado por padrão, sem conferir, ou desligado (o padrão para um servidor nesta máquina). As
  autoridades são as da Mozilla (`webpki-roots`) mais um `.pem` que você indica; as instaladas no sistema não contam.
- **`idetea db-host`** é o próprio executável da IDE. A senha só passa pela entrada dele, nunca pelos argumentos.
- **Formulário** numa aba do editor, com teste antes de salvar. Colar uma URL preenche os campos e a tira da tela.
- **Conexões em `connections.toml`**, ao lado do `config.toml` do usuário, e nunca no config do projeto: um repositório
  clonado não pode apontar uma conexão sua para outro servidor. Editar pela IDE mantém os comentários.
- **Senha no chaveiro, guardada por usuário e servidor**, não pelo nome da conexão. Mudar o endereço no arquivo não manda
  a senha guardada para o novo servidor. As outras opções são uma variável de ambiente ou não guardar.

O acesso dos agentes ainda não aparece no formulário: entra com a entrega 1c, que é quem o usa.

**2026-12-18: entrega 1b.**

- **Árvore** no painel: schemas, tabelas, colunas (com chave primária e para onde aponta a estrangeira) e índices. Cada
  nível é pedido ao abrir. Com muitas tabelas, aparece um filtro.
- **Dois processos por conexão**, um para a árvore e outro para as consultas, cada um só quando preciso. Num só, abrir
  uma tabela fecharia o resultado aberto ou esperaria uma consulta longa. O custo é uma segunda conexão no servidor.
- **Rodar:** `Ctrl+Enter` num `.sql` roda a instrução do cursor ou a seleção. Numa linha em branco entre duas, nada
  roda: rodar a errada pode custar caro. No resto da IDE e no terminal, `Ctrl+Enter` continua como era.
- **A conexão de cada arquivo** é escolhida uma vez e fica no estado do usuário, não no projeto. Ela aparece na barra de
  status, e um clique a troca.
- **Resultado** embaixo, um por conexão, na grade da RFC 0020 em modo só leitura: ordenar, filtrar e copiar. Mais linhas
  a pedido, 500 por vez, até 16 MB de texto na memória.
- **Salvar** em CSV, TSV ou JSONL traz o resultado inteiro, sem rodar a consulta de novo: o resto vai do banco direto
  para o arquivo. O arquivo só aparece com o nome dele quando termina. Valores acima de 64 KB saem cortados, com aviso.
- **Perguntar antes** (só com escrita ligada): `update` e `delete` sem `where`, `drop` e `truncate`. É uma rede para
  distração: uma função do banco pode fazer o mesmo sem essas palavras.
- **Conexão que cai** (servidor reiniciado, tempo parado) é reconhecida, e o próximo pedido conecta de novo.
- **Senha não guardada** é pedida uma vez no painel e vale até fechar a IDE.

Ficou de fora: rodar o arquivo inteiro e transações abertas entre instruções. Com escrita ligada, cada instrução vale na
hora.

**2026-12-19: entrega 1c.**

- **`idetea db list`, `schema`, `query` e `add`**, por arquivos em `.idetea/db/`, apagados assim que servem. A resposta só
  pode ser lida pelo usuário do sistema. Um pedido precisa dar sinal de vida: um arquivo esquecido, ou que veio dentro de
  um repositório clonado, nunca é atendido.
- **A aprovação fica no painel Banco de dados**, com o SQL inteiro, e não num diálogo: o pedido chega enquanto você
  digita, e um Enter não pode aprová-lo. Caracteres invisíveis ou que mudam a ordem do texto aparecem como códigos.
- **Somente leitura sempre**, até numa conexão aberta para escrita. Para gravar, o agente usa `--write`, e cada gravação
  espera a sua aprovação. Numa conexão em somente leitura, `--write` é recusado sem perguntar.
- **Um processo por pedido**, que fecha no fim, com 60 s de limite (`--max-time` até uma hora). Se o agente desiste, a
  consulta é cancelada no servidor.
- **"Liberado para leitura"** só vale com a conexão em somente leitura; com escrita ligada, volta a perguntar.
- **O acesso protege do agente que segue as regras.** Ele roda com o seu usuário do sistema: um agente mal-intencionado
  com um shell livre poderia editar o `connections.toml` ou chamar outro cliente de banco. A garantia é um usuário do
  banco com pouco acesso, e o controle de permissões do próprio agente.
- **As instruções** entram no `AGENTS.md`/`CLAUDE.md` num bloco separado, só com a extensão ligada.

Ficou de fora: o agente propor mudar ou apagar uma conexão que já existe. Só criar.

## Fontes

- [Microsoft Store Policies](https://learn.microsoft.com/en-us/windows/apps/publish/store-policies) (10.2.2 e 10.2.3)
- [ADBC: drivers](https://arrow.apache.org/adbc/current/driver/) e
  [manifestos](https://arrow.apache.org/adbc/main/format/driver_manifests.html)
- [DataGrip: JDBC drivers](https://www.jetbrains.com/help/datagrip/2026.3/jdbc-drivers.html) e
  [DBeaver: Driver manager](https://dbeaver.com/docs/dbeaver/Driver-Manager/) (baixam drivers sob demanda)
- [tiberius-ng](https://users.rust-lang.org/t/tiberius-ng-a-maintained-continuation-of-the-tiberius-sql-server-driver/142157)
- [keyring](https://docs.rs/crate/keyring/4.2.0)
- [Datadog: injeção de SQL no servidor MCP de PostgreSQL](https://securitylabs.datadoghq.com/articles/mcp-vulnerability-case-study-SQL-injection-in-the-postgresql-mcp-server/)
