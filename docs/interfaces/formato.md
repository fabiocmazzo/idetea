# Interfaces declarativas: o formato `idetea-ui` v1

Um agente (ou qualquer programa) escreve um arquivo JSON e a IDE TEA mostra uma interface pequena no painel
**Interfaces**. Quando o usuário clica num botão, a IDE grava a resposta num arquivo que o agente lê. Nada roda
código: o documento só descreve textos, botões, caixas de marcar, listas de escolha e campos de texto.

As decisões e o porquê estão em [`docs/rfc/0001-interfaces-declarativas.md`](../rfc/0001-interfaces-declarativas.md).
O JSON Schema está em [`idetea-ui.schema.json`](idetea-ui.schema.json); a IDE grava uma cópia em
`.idetea/ui/idetea-ui.schema.json`, ao lado do `FORMAT.md`. Para conferir um documento antes de publicar, sem
ferramenta de fora, use `.idetea/ui/check .idetea/ui/.<nome>.json.tmp` (o mesmo leitor do painel; ver
[Conferir antes de publicar](#conferir-antes-de-publicar)); um validador de JSON Schema também serve.
Os outros links deste texto (RFCs, exemplos) só funcionam no repositório da IDE.

## Ligar

A extensão vem ligada. Para desligar, em `~/.config/idetea/config.toml` (ou `.idetea/config.toml` do projeto):

```toml
[extensions]
interfaces = { enabled = false }
```

Ou em Configurações → Extensões. Reinicie a IDE depois de mudar.

Para o agente saber usar o painel, rode **Interfaces: ensinar os agentes deste projeto**: grava as instruções de
[`agentes.md`](agentes.md) no `AGENTS.md` do projeto.

## Pastas

```
.idetea/ui/
├── .gitignore                       # criado pela IDE, com "*": nada daqui vai para o git
├── FORMAT.md                        # este texto, da versão da IDE aberta (a IDE regrava)
├── idetea-ui.schema.json            # o JSON Schema do documento, da mesma versão
├── check                            # roda `idetea ui check` com o executável desta IDE
├── <nome>.json                      # o documento (escrito pelo agente)
├── <nome>.wait                      # opcional: o agente toca enquanto espera a resposta
├── rascunhos/                       # opcional: arquivos que o agente cria para o usuário editar
└── responses/<nome>/
    └── 000001-<event>.json          # as respostas (escritas pela IDE)
```

- `<nome>`: minúsculas, números, `_` e `-`, começando por letra ou número, até 64 caracteres. Outros nomes são
  ignorados.
- **Um escritor por arquivo.** O agente escreve e apaga `<nome>.json`; a IDE escreve as respostas; o agente
  apaga cada resposta depois de ler — é assim que a IDE sabe que ele recebeu.
- Escreva o documento num temporário e renomeie (`mv`): a IDE nunca vê metade do arquivo. Temporários que
  terminam em `.tmp` são ignorados (e apagados depois de uma hora).
- Para fechar a interface, apague `<nome>.json`. O resto (`.gitignore`, `FORMAT.md`, `idetea-ui.schema.json`,
  `check`, `responses/`) é da IDE: a pasta de
  respostas de uma interface fechada sai sozinha quando fica vazia.
- Um documento só com `text`, sem botões, serve para mostrar algo sem esperar resposta.
- Arquivos versionados no git (que vieram de um repositório clonado) são ignorados por segurança. Symlinks
  também.

## O documento

```json
{
  "format": "idetea-ui",
  "version": 1,
  "surface": "revisar-migracao",
  "revision": 1,
  "title": "Revisar a migração",
  "source": "agente de banco de dados",
  "data": { "backup": false, "ambiente": "staging" },
  "components": [
    { "id": "aviso", "component": "text", "text": "A migração apaga a coluna antiga.", "style": "warning" },
    { "id": "amb", "component": "select", "label": "Ambiente", "value": "/ambiente",
      "options": [ "staging", { "value": "prod", "label": "Produção" } ] },
    { "id": "backup", "component": "checkbox", "label": "Fiz backup", "value": "/backup" },
    { "id": "nota", "component": "input", "label": "Observação", "placeholder": "opcional", "value": "/nota" },
    { "id": "aplicar", "component": "button", "label": "Aplicar",
      "action": { "name": "aplicar", "context": ["/ambiente", "/backup", "/nota"] } },
    { "id": "cancelar", "component": "button", "label": "Cancelar", "style": "secondary",
      "action": { "name": "cancelar" } }
  ]
}
```

| Campo | Obrigatório | O que é |
|---|---|---|
| `format` | sim | Sempre `"idetea-ui"`. |
| `version` | sim | `1`. Uma versão maior que a IDE não conhece é recusada. |
| `components` | sim | A lista de componentes, de cima para baixo (até 200). |
| `surface` | não | Se vier, tem que ser igual ao nome do arquivo. |
| `revision` | não | Número que cresce a cada mudança do documento (padrão `0`). Ver *Revisões*. |
| `title` | não | Título no painel (padrão: o nome do arquivo). |
| `source` | não | Quem criou, mostrado ao lado do caminho. |
| `data` | não | Objeto com os valores iniciais dos campos (até 64 KB, 16 níveis). |
| `submit` | não | `"once"` (padrão): depois de um clique, os botões ficam desligados até a próxima revisão. `"many"`: aceita vários cliques. |
| `comment` | não | `true` (padrão): a IDE põe um campo "comentário para o agente" logo antes dos botões do fim; o texto vai na resposta. `false` tira o campo. |
| `$schema` | não | Ignorado. |

Campos desconhecidos viram um aviso no painel, não um erro. Um componente desconhecido aparece como aviso no lugar
dele; o resto da interface continua.

### Componentes

Todo componente tem `id` (`[A-Za-z0-9_-]`, até 64, único no documento) e `component`, e pode ter `show_if` (ver
[Decisões](#decisões)).

| `component` | Campos | Notas |
|---|---|---|
| `text` | `text`, `style` | `style`: `normal` (padrão), `muted`, `warning`, `error`. |
| `button` | `label`, `action`, `style`, `requires`, `attach` | `style`: `primary` (padrão), `secondary`, `danger`. Botões seguidos ficam na mesma linha. `requires`: um caminho ou uma lista (`["/feitos", "/escolha"]`), cada um o `value` de um componente; o botão fica desligado até os passos obrigatórios de um `steps` estarem marcados e os outros campos preenchidos. `attach`: `screenshot`, `file` ou `any`; o botão espera um anexo desse tipo (ver "Anexos"). |
| `checkbox` | `label`, `value` | Valor booleano. |
| `select` | `options`, `value`, `label` | `options`: até 500, cada uma `"x"` ou `{"value": "x", "label": "X", "recommended": true, "note": "…"}`. Valor: o `value` escolhido. Ver [Decisões](#decisões). |
| `input` | `value`, `label`, `placeholder` | Texto de uma linha. |
| `number` | `value`, `label`, `min`, `max`, `step`, `unit` | Um número digitado (aceita vírgula decimal). Valor: número JSON. Ver [Decisões](#decisões). |
| `slider` | `value`, `min`, `max`, `label`, `step`, `unit` | Um número numa barra; `min` e `max` obrigatórios. Valor: número JSON. |
| `columns` | `children` | Até 4 componentes lado a lado (os ids, que saem da coluna). Ver [Decisões](#decisões). |
| `file` | `path`, `line`, `column`, `label`, `open` | Um arquivo do projeto. Ver [Arquivos](#arquivos). |
| `markdown` | `text` | Texto formatado: listas, `código`, ênfase, títulos, links. Ver [Markdown](#markdown). |
| `image` | `path`, `label`, `pixelated`, `background`, `height` | Uma imagem do projeto dentro do painel. Ver [Imagens](#imagens). |
| `gallery` | `items`, `select`, `value`, `pixelated`, `background`, `height` | Imagens lado a lado, para comparar ou escolher. Ver [Imagens](#imagens). |
| `sprite` | `path`, `frames`, `fps`, `frame_width`, `frame_height`, `label`, `pixelated`, `background`, `height` | Os quadros de um spritesheet, animados. Ver [Sprites](#sprites). |
| `audio` | `path`, `label`, `loop` | Um som do projeto: Tocar/Parar; de WAV, também formato, pico e forma de onda. Ver [Sons](#sons). |
| `table` | `path` ou `columns` e `rows`, `label`, `select`, `value`, `key`, `height` | Uma tabela de um CSV, TSV ou JSONL do projeto, ou dada no documento; com `select`, o usuário escolhe linhas. Ver [Tabelas](#tabelas). |
| `steps` | `items`, `value` | Passos numerados que o usuário marca. `items`: até 500, cada um `{"id": "x", "text": "…", "optional": true}` (`text` em Markdown de uma linha; `optional` não conta para o `requires`). Valor: a lista dos ids marcados, na ordem dos passos. |

`value` é o lugar do valor em `data`: um ponteiro JSON (RFC 6901) como `"/usuario/nome"`, ou
`{"path": "/usuario/nome"}`.

`action` é `{"name": "...", "context": ["/caminho", ...]}`: o nome volta na resposta, junto com o valor atual de cada
caminho do `context`.

Uma entrega de teste: os passos se marcam, e "Aprovado" espera todos (o "Falhou" não espera nada):

```json
{"id": "passos", "component": "steps", "value": "/feitos", "items": [
  {"id": "copiar", "text": "Clique em **Copiar** e cole num terminal"},
  {"id": "ensinar", "text": "Paleta: `Interfaces: ensinar os agentes`"},
  {"id": "reiniciar", "text": "Reinicie a IDE", "optional": true}]},
{"id": "ok", "component": "button", "label": "Aprovado", "requires": "/feitos",
 "action": {"name": "aprovado", "context": ["/feitos"]}},
{"id": "falhou", "component": "button", "label": "Falhou", "style": "danger",
 "action": {"name": "falhou", "context": ["/feitos"]}}
```

`requires` também espera outros campos, e aceita uma lista. Uma escolha obrigatória numa `gallery` e o que
ajustar num `input`:

```json
{"id": "enviar", "component": "button", "label": "Enviar", "requires": ["/escolha", "/ajuste"],
 "action": {"name": "enviar", "context": ["/escolha", "/ajuste"]}}
```

Preenchido quer dizer: uma escolha feita (não `null`; numa `table`, uma linha marcada), texto com algo além de espaços, `checkbox` marcada, lista
não vazia. Embaixo dos botões o painel diz o que falta ("Falta preencher: …", pelo `label` do campo, ou pelo `id`).
Um caminho que não é o `value` de nenhum componente vira aviso e é ignorado.

### Decisões

Para pedir uma escolha com mais contexto (RFC 0026, etapa 2):

```json
{"id": "modo", "component": "select", "label": "Onde aplicar", "value": "/modo", "options": [
  "main",
  {"value": "branch", "label": "Num branch novo", "recommended": true, "note": "isola a mudança até o PR"}]},
{"id": "nome", "component": "input", "label": "Nome do branch", "value": "/branch",
 "show_if": {"path": "/modo", "equals": "branch"}},
{"id": "usuarios", "component": "number", "label": "Usuários simultâneos", "value": "/usuarios", "min": 1, "max": 100000, "unit": "usuários"},
{"id": "replicas", "component": "slider", "label": "Réplicas", "value": "/replicas", "min": 1, "max": 12, "step": 1},
{"id": "lado", "component": "columns", "children": ["usuarios", "replicas"]}
```

- `recommended` e `note` (em `select` e nos itens de `gallery`): o painel marca a opção com ★, e mostra a nota da
  opção escolhida embaixo (sem escolha, a da recomendada). Escrever "(recomendado)" no rótulo continua valendo.
- `number` e `slider`: o valor vai como número JSON (`12`, `2.5`). Fora de `min`/`max`, ou um texto que não é
  número, o campo avisa embaixo e um `requires` com ele espera. Um `slider` começa em `min` na tela, mas só grava
  valor quando o usuário mexe; para começar em outro, ponha o valor em `data`.
- `show_if`, em qualquer componente: `{"path": "/x", <operador>}` com um só operador: `equals` (valor), `not_equals`,
  `in` (lista de valores) ou `truthy` (`true`: preenchido, como no `requires`; `false`: vazio). É uma comparação,
  nunca uma expressão. Um componente escondido não entra no `requires`; o valor dele vai na resposta se estiver no
  `context`.
- `columns`: os `children` (até 4, ids do mesmo documento) aparecem lado a lado, na posição do `columns`, e não
  mais onde estão na lista. No painel estreito (menos de 220 px por coluna), voltam a ficar um embaixo do outro.
  Um id só pode estar num `columns`, e `columns` não se aninha.

### Limites

256 KB por arquivo, 200 componentes, 16 KB por texto, 500 opções, 32 imagens, 32 sons, 8 tabelas, 64 KB e 16 níveis em `data`. Acima disso o
documento é recusado e o erro aparece no painel com o campo (ex.: `components[3].value`).

## Arquivos

O componente `file` mostra um arquivo do projeto no painel. Serve para o que não cabe num campo: um trecho de
código para olhar, um texto longo para escrever (mensagem de commit, descrição de PR, um rascunho) ou um arquivo de
configuração para ajustar.

```json
{"id": "msg", "component": "file", "path": ".idetea/ui/rascunhos/commit.md", "line": 3, "column": 1,
 "label": "Edite a mensagem do commit", "open": true}
```

- `path`: relativo à raiz do projeto, sem `..` nem caminho absoluto (o documento é recusado).
- `line` e `column` começam em 1; sem eles (ou `0`), o arquivo abre no início.
- `label`: o texto do link (o caminho aparece embaixo). Sem ele, o link é o caminho.
- Um clique no link abre o arquivo na posição.
- `open: true`: abre sozinho quando a revisão chega (vários com `open`: uma aba cada, a última na frente; use
  em um só). Se o usuário digitou no editor nos últimos 2 segundos, não
  abre (o cursor dele não é roubado no meio de uma linha): só aparece um aviso, e o link continua no painel.
- **O arquivo é a resposta.** Ao clicar num botão, a IDE primeiro salva os arquivos dos componentes `file` que
  estão abertos com alterações, e só então grava a resposta. Ao ver a resposta, leia o arquivo do disco. Se algum
  não puder ser salvo, a resposta não é gravada e o usuário vê o erro.
- A IDE não cria o arquivo: escreva-o antes do documento (um arquivo que não existe abre como aba nova, e é criado
  quando o usuário salvar). Para rascunhos, use `.idetea/ui/rascunhos/`: fica fora do git (o `.gitignore` da
  pasta) e a IDE não mexe nele. Apague-os ao terminar.

**Mídia.** O que acontece ao abrir cada tipo de arquivo (pelo `file` ou por um link do `markdown`):

| Arquivo | Abre como |
|---|---|
| Imagem (`png`, `jpg`, `gif`, `webp`, `bmp`, `ico`, `tif`, `tga`, `qoi`) | aba de imagem: zoom com a roda do mouse, arrastar para mover, tamanho em pixels; até 256 px de lado, sem borrar (pixel art) |
| `pdf` | aba de PDF |
| `svg` | texto, com prévia |
| Áudio, vídeo e outros binários | não abrem: aparece o erro "arquivo não é UTF-8" |

Para mostrar imagens dentro do painel, use `image` e `gallery` ([Imagens](#imagens)); uma imagem no `markdown`
aparece só como o texto alternativo. Para tocar um som, use `audio` ([Sons](#sons)). Uma aba de imagem aberta recarrega
quando o arquivo muda no disco: dá para regerar e olhar de novo.

## Imagens

```json
{"id": "balao", "component": "image", "path": "assets/sprites/balao.png", "label": "Balão (3 quadros)",
 "pixelated": true, "background": "checker", "height": 96}

{"id": "passaro", "component": "gallery", "select": "one", "value": "/passaro",
 "pixelated": true, "background": "checker", "height": 64, "items": [
   {"id": "a", "path": "assets/sprites/passaro-a.png", "label": "A"},
   {"id": "b", "path": "assets/sprites/passaro-b.png", "label": "B"}]}
```

- `path`: como no `file`, relativo à raiz e sem `..`. Symlinks não são seguidos.
- `pixelated: true`: amplia com o vizinho mais próximo (pixel art sem borrar).
- `background`: `checker` (quadriculado, mostra a transparência) ou `none` (padrão).
- `height`: altura na tela, em pixels (8 a 1024); a largura segue a proporção, até 640. Sem ele, a imagem fica no
  tamanho dela, até 160 de altura.
- Um clique na imagem abre a aba de imagem (zoom e arrastar).
- **A imagem é relida quando o arquivo muda:** regere e o painel mostra a nova, sem revisão nova do documento.
- `gallery`: as imagens lado a lado, com o rótulo (`label`, senão o `id`) embaixo de cada uma, quebrando a linha
  quando não cabem. `select`: `none` (padrão, só para olhar, ex. antes e depois), `one` (o valor em `value` é o
  `id` escolhido, ou `null`) ou `many` (o valor é a lista dos `id` marcados, na ordem dos itens).
- Limites: 8 MB por arquivo, 4096 px de lado, 32 imagens e 64 milhões de pixels somados por documento. Acima disso
  (ou se não der para ler), o motivo aparece no lugar da imagem; o resto do documento continua.
- Formatos: os da aba de imagem (`png`, `jpg`, `gif`, `webp`, `bmp`, `ico`, `tif`, `tga`, `qoi`). Um GIF mostra o
  primeiro quadro.
- Nos painéis de plugins as imagens aparecem, lidas da pasta do projeto com os mesmos limites. Elas são lidas de novo a cada `set-panel`, mas não quando o arquivo muda no disco.

## Sprites

```json
{"id": "voo", "component": "sprite", "path": "assets/sprites/passaro.png", "frames": 2, "fps": 8,
 "pixelated": true, "background": "checker", "height": 64}

{"id": "explosao", "component": "sprite", "path": "assets/fx/explosao.png", "frames": 12,
 "frame_width": 32, "frame_height": 32, "fps": 12}
```

- `frames` (1 a 256, obrigatório): sem `frame_width` e `frame_height`, a folha é uma fila de `frames` quadros da
  mesma largura (largura da folha ÷ `frames`). Com os dois (vão juntos), uma grade lida da esquerda para a direita
  e de cima para baixo, até `frames` quadros ou até acabar a folha.
- `fps`: quadros por segundo (1 a 60, padrão 8).
- `path`, `pixelated`, `background` e `height` como na `image`; `height` é a altura de um quadro na tela.
- Botões **Pausar**/**Animar** e, pausado, **Próximo quadro**; ao lado, o número do quadro. Um clique no quadro
  abre a folha inteira na aba de imagem. Uma revisão nova volta a animar.
- A folha é relida quando o arquivo muda, e conta nos limites das imagens (os quadros recortados contam de novo
  nos pixels somados).
- Anima só a interface selecionada no painel. Nos painéis de plugins o sprite aparece, mas parado no primeiro quadro: não anima.

## Sons

```json
{"id": "vento", "component": "audio", "path": "assets/sons/vento.wav", "label": "Vento", "loop": true}
```

- `path`: como no `file`, relativo à raiz e sem `..`; symlinks não são seguidos. Extensões: `wav`, `ogg`, `oga`,
  `opus`, `flac`, `mp3`. Outra extensão (ou arquivo que falta) mostra o motivo no lugar.
- Um botão **Tocar**/**Parar**. Toca pelo tocador do sistema: `pw-play`, `paplay` ou `aplay` no Linux, `afplay`
  no macOS (o primeiro que existir). Sem nenhum, o botão fica desligado com o motivo. O `mp3` depende do tocador
  (o `afplay` toca; `pw-play` e `paplay`, conforme o sistema).
- Um som de cada vez: tocar outro para o anterior. O som para numa revisão nova do documento, quando o documento
  some e quando a IDE sai.
- `loop: true`: toca de novo quando termina (fica um intervalo pequeno entre uma vez e outra).
- WAV (PCM de 8 a 32 bits ou float): o painel mostra duração, taxa, canais, bits, pico em dBFS (com um aviso
  quando chega a 0 dBFS, possível estouro) e a forma de onda. Outros formatos só tocam. Até 64 MB; acima disso,
  só toca.
- **O som é relido quando o arquivo muda:** regere e os dados e a forma de onda são atualizados.
- Nos painéis de plugins o som não toca (só o aviso).

## Tabelas

```json
{"id": "falhas", "component": "table", "path": ".idetea/ui/rascunhos/falhas.csv",
 "label": "Testes que falharam", "select": "many", "value": "/consertar", "key": "nome"}
```

- **Fonte:** `path` para um `.csv`, `.tsv` (ou `.tab`), `.jsonl` (ou `.ndjson`) do projeto, como no `file`:
  relativo à raiz, sem `..`, sem seguir symlink, até 16 MB. A primeira linha do CSV e do TSV é o cabeçalho; o
  separador do CSV (`,`, `;` ou `|`) é detectado. No JSONL, as colunas são as chaves, na ordem em que aparecem, e um
  valor que não é texto aparece como JSON. Para tabelas pequenas, sem arquivo: `"columns": ["nome", "tempo"]` e
  `"rows": [["parse", 12], ["render", null]]` (número, `true` e `null` viram texto; `null` fica vazio).
- **Na tela:** só para ler, com cabeçalho e rolagem nas duas direções, até 1000 linhas (o resto: "…e mais N linhas")
  e altura máxima `height` (padrão 260 px). Embaixo, o número de linhas e, com `path`, **Abrir na aba**: o arquivo
  abre na aba, na vista de tabela, onde dá para ordenar, filtrar e editar as células.
- **Escolher linhas:** `select` `one` ou `many` põe uma caixa de marcar em cada linha. O valor em `value` é a chave
  da linha: a célula da coluna `key`, ou o número da linha (começando em 1, sem o cabeçalho) quando não há `key`.
  Com `one`, um texto (ou `null`); com `many`, a lista, na ordem das linhas. Funciona com `requires`.
- **A tabela é relida quando o arquivo muda:** reescreva o CSV e o painel mostra o novo.
- Na resposta, em `media` pelo `path`: `rows` (as linhas do arquivo) e `shown`, como uma imagem.

## Markdown

O componente `markdown` serve para o que um `text` faz mal: passos numerados, comandos, explicações mais longas.

```json
{"id": "passos", "component": "markdown",
 "text": "1. Abra [o config](idetea:config) e salve.\n2. Rode `cargo test`.\n3. Confira [a linha 42](src/main.rs:42)."}
```

Os links levam a quatro lugares; qualquer outro só mostra um aviso:

- **Web:** `http://`, `https://` e `mailto:` abrem no navegador.
- **Arquivos do projeto:** `src/main.rs`, `src/main.rs:42` ou `src/main.rs:42:5` abrem na IDE, na posição. Mesma
  regra do `file`: relativo à raiz, sem `..`.
- **Config da IDE:** `idetea:config` (o global) e `idetea:config-project` (o do projeto). É o único jeito de
  apontar para um arquivo fora do projeto, e só para esses dois.
- **App do sistema:** `idetea:open/<caminho>`, por exemplo `[jogar](idetea:open/index.html)`, abre um arquivo do
  projeto no programa padrão do sistema (navegador, leitor de PDF, tocador). Só as extensões `html`, `htm`, `pdf`,
  `png`, `jpg`, `jpeg`, `gif`, `webp`, `bmp`, `wav`, `ogg`, `oga`, `opus`, `flac`, `mp3`, `mp4` e `webm`: o
  sistema roda um `.desktop` ou um script, e um link de agente não deve rodar programas. Fora da lista, ou se o
  arquivo for symlink, pasta ou faltar, aparece só um aviso. Mesma regra de caminho do `file`.

Blocos de código (entre ```` ``` ````) ganham um botão **Copiar** no canto: ponha num bloco os comandos que o
usuário deve rodar. Imagens não são carregadas (aparece o texto alternativo). Tabelas e HTML aparecem como texto.

## Conferir antes de publicar

```sh
.idetea/ui/check .idetea/ui/.revisar.json.tmp && mv .idetea/ui/.revisar.json.tmp .idetea/ui/revisar.json
```

`.idetea/ui/check` roda `idetea ui check` com o executável da IDE aberta (o `idetea` do `PATH` pode ser outra
versão). Lê cada arquivo como o painel lê e mostra:

- `ok (N componentes)`, ou `erro: …` com o motivo pelo qual o painel recusaria o documento (JSON inválido, campo
  obrigatório faltando, nome do arquivo ou `surface` que não vale, limite passado). O temporário `.<nome>.json.tmp`
  vale pelo nome final;
- `aviso: …`: o que o painel mostra como aviso (campo ou valor desconhecido) e continua;
- `mídia: …`: imagem, sprite ou som que não dá para ler (falta, grande demais, quadro maior que a folha);
- `instruções: …`: o bloco do `AGENTS.md` ou do `CLAUDE.md` do projeto não é o desta IDE (uma versão mais velha,
  um bloco sem a linha de versão, ou uma versão de uma IDE mais nova). Mais velho: peça ao usuário para rodar
  "Interfaces: ensinar os agentes deste projeto" e releia o arquivo antes de publicar. Assim o agente sabe antes de
  publicar, e não só pelo `ide.instructions` da resposta. Arquivo sem bloco fica de fora.

Código de saída: 0 se todos passam, 1 se algum tem erro, 2 sem arquivos. Também dá para rodar direto:
`idetea ui check <arquivo.json>…`.

## A resposta

Um clique grava `.idetea/ui/responses/<nome>/<seq>-<event>.json`:

```json
{
  "format": "idetea-ui-response",
  "version": 1,
  "surface": "revisar-migracao",
  "revision": 1,
  "event": "19a4c2f81b0-3e8f-1",
  "seq": 1,
  "action": "aplicar",
  "source": "aplicar",
  "time": "2026-11-01T20:41:07Z",
  "values": { "/ambiente": "prod", "/backup": true, "/nota": null },
  "comment": "faça o backup antes, mesmo em staging",
  "ide": { "pid": 48213, "version": "0.0.1", "outdated": false, "instructions": "4f2a9c1e" },
  "media": {
    "assets/sprites/balao.png": { "size": 515, "modified": "2026-11-01T20:39:52Z", "shown": 1, "opened": 1, "stepped": 3 },
    "assets/sons/vento.wav": { "size": 61784, "modified": "2026-11-01T20:30:10Z", "seconds": 1.932, "peak_db": 0.0,
      "clips": true, "played": 3, "completed": 1, "stopped": 1, "interrupted": 1 },
    "index.html": { "size": 2048, "modified": "2026-11-01T19:02:44Z", "opened": 1 }
  }
}
```

- `seq` cresce a cada resposta da mesma interface; o nome do arquivo começa por ele com zeros, então a ordem
  alfabética é a ordem dos cliques.
- `event` é único: se o agente vir o mesmo duas vezes, ignore a segunda.
- `revision` é a revisão que o usuário via ao clicar. Se for menor que a atual, o usuário respondeu a uma versão
  antiga.
- `values`: um valor nunca preenchido vem `null`. Um caminho de objeto no `context` (`/ajustar`) traz o objeto
  inteiro, com o que o usuário mudou nos campos de dentro (ex.: um `checkbox` por item em `/ajustar/<item>`).
- `time` é só informativo.
- `comment`: o que o usuário escreveu no campo de comentário, se escreveu (sem o campo quando vazio). Pode ser uma
  pergunta de volta ou uma ressalva: responda numa revisão nova ou no chat. Não ponha um campo "observação"
  próprio no documento; o comentário já faz isso.
- `attachments` (só quando o usuário anexou algo): a lista do que ele anexou, na ordem. Ver "Anexos", abaixo.
- `ide`: a IDE que gravou a resposta. `pid` é o processo; `outdated: true` quer dizer que o executável foi
  recompilado (ou atualizado) depois que essa IDE abriu, então o clique veio do código antigo. Numa entrega de
  teste, uma resposta com `outdated: true` não vale: peça para reiniciar a IDE (paleta: "Reiniciar a IDE") e
  repetir. O painel mostra o mesmo aviso no topo; não escreva no documento avisos sobre qual IDE está aberta, eles
  ficam falsos assim que o usuário reinicia. `instructions` é a versão das instruções para agentes desta IDE; o
  bloco do `AGENTS.md` termina com a linha "Instructions version" da versão que foi gravada. Diferentes: a IDE
  tem instruções mais novas, e falta rodar "Interfaces: ensinar os agentes".
- `media` (só com `image`, `gallery`, `sprite` ou `audio` no documento): cada arquivo de mídia, pelo caminho.
  `size` e `modified` são do arquivo que estava na tela (lido pela última vez); compare com o disco para saber se o
  usuário viu a versão nova. De um WAV, também o que o painel mostrou: `seconds` (duração), `peak_db` (pico em
  dBFS) e `clips: true` quando chega a 0 dBFS (o aviso de estouro). As contagens são desta revisão, e só aparecem
  quando passam de zero: `opened` (cliques que abriram a imagem na aba, ou o arquivo de um link `idetea:open/`; esse
  arquivo entra no `media` com a versão do disco na hora do clique), `played` (vezes que o som começou; cada volta
  do `loop` conta), `completed` (tocou até o fim), `stopped` (o usuário clicou em Parar), `interrupted` (outro som
  começou por cima), `stepped` (quadros passados à mão num `sprite`) e `shown` (vezes que entrou na tela e ficou à
  vista meio segundo: rolar até ela, abrir o painel; uma mídia abaixo da dobra que nunca foi rolada fica sem). Um som que não completou, não parou e não foi
  interrompido estava tocando no clique (ou a revisão mudou). É o que o usuário fez, não prova do que ele viu ou
  ouviu.

Depois de ler, **apague o arquivo da resposta**. Enquanto ele existir, o painel mostra "aguardando o agente ler".


### Anexos

Junto do campo de comentário, o painel tem **"Anexar captura da IDE"** (uma captura da janela da IDE, só quando o
usuário clica) e **"Anexar arquivo…"** (o diálogo do sistema). Antes do clique no botão, o usuário vê a miniatura
(ou o nome do arquivo) e pode tirar o anexo. A IDE copia o anexo para dentro do projeto, então o agente lê um
caminho do projeto, mesmo que o arquivo tenha vindo de fora:

```json
"attachments": [
  { "path": ".idetea/ui/responses/teste-links/anexos/3-1.png", "kind": "screenshot", "size": 184311, "width": 1920, "height": 1080 },
  { "path": ".idetea/ui/responses/teste-links/anexos/3-2.txt", "kind": "file", "from": "~/Downloads/log.txt", "size": 5102 }
]
```

- `path` é relativo à raiz: `responses/<nome>/anexos/<seq>-<n>.<ext>`. `kind`: `screenshot` ou `file`. `size` em
  bytes; `width` e `height` só de imagem. `from` só de arquivo escolhido, com `~` no lugar da pasta pessoal.
- Um arquivo anexado tem até 8 MB.
- O documento pode exigir um anexo: `"attach": "screenshot"` num `button` deixa o botão desligado até haver uma
  captura (`"file"`: um arquivo; `"any"`: qualquer um). O painel diz o que falta, como no `requires`.
- **Leia os anexos e apague-os junto com a resposta** (a pasta `anexos/` é só da IDE escrever; o agente só apaga).

### Esperar avisando

Enquanto espera, o agente toca `<nome>.wait` a cada segundo. O painel mostra "o agente está esperando a resposta"
e, quando o arquivo passa de 5 segundos sem mudar, "o agente parou de esperar há N min: a resposta fica guardada
até ele voltar a olhar". Assim o usuário sabe que a resposta não vai ser lida já. Sem o arquivo, o painel não diz
nada. Não precisa apagar o `.wait` no fim: a IDE vê pela data, e o "consertar" apaga os que sobram.

```sh
timeout 600 bash -c 'until ls .idetea/ui/responses/<nome>/*.json >/dev/null 2>&1; do touch .idetea/ui/<nome>.wait; sleep 1; done'
```

## Consertar o projeto

"Interfaces: consertar este projeto" (paleta) ou `idetea ui fix` na raiz do projeto mostram o que ficou para trás:

- interfaces que ninguém espera (o `.wait` parou há mais de 10 min, ou sem `.wait` e paradas há mais de 24 h), sem
  resposta por ler: apaga o documento;
- respostas que o agente não leu: **só avisa**. Nunca apaga: pode ser a única cópia de uma decisão do usuário;
- `.wait` de uma interface que não existe mais, e temporários `.tmp` com mais de 10 min: apaga;
- `.idetea/ui/check` chamando um executável que não existe mais: regrava;
- instruções do `AGENTS.md`/`CLAUDE.md` mais velhas que as desta IDE: regrava (o mesmo que "ensinar"). De uma IDE
  mais nova: só avisa.

Na IDE, um diálogo lista tudo e só conserta depois do "Consertar". Pela linha de comando, `idetea ui fix` lista
(`-` para o que conserta, `!` para o que só avisa; saída 1 se há algo) e `idetea ui fix --apply` conserta.

## Revisões

Para mudar a interface, reescreva o arquivo com `revision` maior. A IDE avisa o usuário e:

- mantém o que o usuário digitou nos campos em que **o agente não mudou** o valor em `data`;
- troca pelo valor do agente nos campos em que ele mudou;
- religa os botões (com `submit: "once"`).

O que o usuário digitou sobrevive a reiniciar a IDE (fica em `~/.local/state/idetea/ui/`, fora do projeto).

Apagar o documento encerra a interface, e a IDE esquece o estado dela. Se o agente apagar e recriar com o mesmo
nome antes de a IDE ver o arquivo sumir, a IDE reconhece pelo conteúdo: outro conteúdo com `revision` menor, ou na
mesma `revision` já respondida, é uma interface nova (campos do zero, botões ligados). Para reusar um nome, o
agente apaga antes as respostas que sobraram em `responses/<nome>/` e usa `revision` maior que todas as que já
escreveu nele: assim uma resposta com outra `revision` é velha.

## Entregas de teste

O que o uso mostrou ([RFC 0003](../rfc/0003-interfaces-pelo-uso.md)) sobre pedir um teste manual ao usuário:

- Uma interface só: o que mudou num `markdown`, o que fazer num `steps`, e três botões: "Aprovado, pode
  commitar", "Aprovado, sem commitar" e "Falhou". Os dois primeiros com `requires`; o "Falhou" leva o valor do
  `steps` no `context`, para o agente ver até onde o usuário chegou.
- O "Aprovado" é o julgamento do usuário, não a prova: antes de commitar, o agente confere o que o teste devia
  deixar (arquivos no disco, `ide.outdated: false` na resposta). Faltou algo: uma revisão nova dizendo o que não
  encontrou.
- Nada de avisos sobre qual IDE está aberta: o painel mostra isso (e a resposta traz `ide`).

## Pela linha de comando: `idetea ask`

O jeito fácil ([RFC 0006](../rfc/0006-ide-como-cli-para-agentes.md)): uma chamada publica, espera e limpa.

```sh
idetea ask pergunta.json --name proximo --value /passo     # o documento inteiro (ou pelo stdin: idetea ask -)
idetea ask --title "Próximo passo" --text "O que fazer agora?" --options "lacunas|melhorias|outra"
idetea ask --title "Apagar 3 arquivos?" --confirm          # sai 0 (sim) ou 1 (não)
idetea ask --input "Nome do branch"
idetea ask --table falhas.csv --pick many --key nome     # as chaves escolhidas, uma por linha
```

- Escolhe o nome (`ask-…`, ou `--name`) e a revisão (maior que qualquer uma já usada com o nome: a do documento,
  a das respostas que sobraram e a que o `ask` anota em `.idetea/ui/.ask-revisions.json`). Apaga resposta velha
  antes de publicar, confere como o `check` (erro: sai 2 sem publicar), grava pelo temporário e espera tocando o
  `.wait`.
- Só conta a resposta da revisão que publicou (um clique numa tela velha é apagado). Avisa no stderr o `comment` e
  um `ide.outdated`.
- `idetea ask --table dados.csv --pick many --key nome` mostra a tabela e imprime as chaves das linhas escolhidas,
  uma por linha (`--pick one`: uma só; sem `--key`, o número da linha). Sem `--pick`, só mostra, com um botão OK.
- Imprime: nas formas curtas, o valor escolhido (`--confirm`: `yes`/`no`); com `--value /ponteiro`, esse valor; com
  `--json` (ou um documento sem `--value`), a resposta inteira.
- Espera 10 minutos (`--timeout` muda). Sem resposta, sai **4** e a pergunta fica no painel; `idetea ask --resume
  <nome>` volta a esperar, `idetea ask --close <nome>` tira. Respondida, a pergunta sai do painel (`--keep` deixa,
  para mostrar o resultado numa revisão seguinte).

## O que está aberto e mostrar um arquivo: `idetea status` e `idetea open`

```sh
idetea status            # aba ativa com o cursor; arquivos abertos, com "(não salvo)" nos que têm mudança
idetea status --json     # o mesmo em JSON, com "open": true
idetea open src/main.rs:42:5
```

- A IDE aberta grava `.idetea/state.json` (`format: "idetea-state"`, `pid`, `active`, `line`, `column`, `files` com
  `path`, `modified`, `line`, `column`; caminhos relativos à raiz) quando muda, no máximo a cada 200 ms, e apaga ao
  sair. Fica fora do git (a IDE põe `/state.json` em `.idetea/.gitignore`). Sem `.idetea/`, a IDE não grava nada.
- `idetea status` confere se o processo do `pid` ainda existe: sem IDE aberta (ou com o arquivo de uma que travou),
  sai com **3**.
- `idetea open` grava `.idetea/requests/open-<n>.json` (`{"format": "idetea-open", "version": 1, "path": "…",
  "line": 42, "column": 5}`, pelo temporário); a IDE pega, apaga, abre a aba com o cursor no lugar e pede para a
  janela vir para a frente. Só caminhos dentro da raiz. Sem IDE aberta, ou se ela não pegar em 3 segundos, sai com 3.
- A seleção do usuário ainda não vai no `state.json` (o editor não a expõe).

## Histórico: `.idetea/history/` e `idetea history`

A IDE guarda cada pergunta que passou pelo painel ([RFC 0007](../rfc/0007-historico-das-interfaces.md)). Quem grava
é a IDE, não o agente; o protocolo não muda.

- **No clique:** uma entrada com o documento daquela revisão (como o agente escreveu), a resposta inteira (a mesma
  que o agente recebe) e as horas (`shown`, quando a IDE viu a revisão; `answered`).
- **Quando o agente apaga a resposta:** `read_by_agent` com a hora. Sem ele, a resposta ainda está em `responses/`
  ou foi apagada com a IDE fechada.
- **Quando o agente apaga um documento sem resposta** (ou que não tinha botões): uma entrada `unanswered` com a
  última revisão e `closed`. Revisões intermediárias sem resposta (substituídas por uma nova) não entram.
- O formulário do "Novo projeto" (da própria IDE) e documentos versionados no git não entram.

```
.idetea/history/<AAAA-MM>/<AAAAMMDD-HHMMSS>-<nome>-r<revisão>[-<evento>].json   (hora UTC no nome)
```

```json
{"format": "idetea-ui-history", "version": 1, "name": "passo", "title": "Próximo passo", "source": "claude",
 "revision": 2, "outcome": "answered", "shown": "2026-11-04T19:30:12Z", "answered": "2026-11-04T19:32:40Z",
 "read_by_agent": "2026-11-04T19:32:41Z", "document": {…}, "response": {…}}
```

Fica fora do git (`.idetea/history/.gitignore` com `*`) e até o usuário apagar ("Interfaces: apagar o histórico").
Imagens e sons não são copiados: a resposta guarda `size` e `modified` de cada um, e o histórico avisa quando o
arquivo mudou depois.

No painel **Histórico das interfaces** (à esquerda, oculto por padrão; paleta "Interfaces: histórico", ou o link
"Histórico" no topo do painel Interfaces): as interfaces abertas no topo (clicar seleciona no painel Interfaces), as
entradas por dia com busca, e cada entrada aberta só para ver, com os valores respondidos e o comentário.

```sh
idetea history                     # as 20 últimas, da mais velha para a mais nova
idetea history --name passo --since 2026-11-01 --all
idetea history --json              # as entradas inteiras, como estão no disco
```

## Um ciclo completo em shell

Veja [`examples/interfaces/pergunta.sh`](../../examples/interfaces/pergunta.sh): escreve uma pergunta, espera a
resposta, mostra e fecha a interface.
