# IDE TEA: funzionalità e scelte rapide

[English](features.md) · [Français](features.fr.md) · [Deutsch](features.de.md) · **Italiano** · [日本語](features.ja.md) · [中文（简体）](features.zh-CN.md)

L'elenco completo, per chi vuole il dettaglio tecnico. Per la versione breve, vedi il [README](../README.it.md).

> Prima della 1.0. Compilato e provato su Linux, macOS (Apple Silicon) e Windows (x86_64).

## Editor

- Apri un file per nome (`Ctrl+P`) con ricerca fuzzy; `main.rs:42` salta dritto alla riga.
- Vai a un simbolo (funzione, tipo, metodo…) nel file (`Ctrl+Shift+O`) o nel progetto (`Ctrl+T`).
- Schede con un segno di modifica; apri (`Ctrl+O`), salva e salva con nome, con la finestra di dialogo dei file di sistema.
- Evidenziazione della sintassi per circa 200 linguaggi e tipi di file (TOML, `.env`, INI, Dockerfile, TypeScript, Zig,
  [Ziex](https://ziex.dev) `.zx`…); temi chiaro e scuro (più i temi di iced: Nord, Dracula…). Altri linguaggi:
  metti i file `.sublime-syntax` in `~/.config/idetea/syntaxes/` (letti all'apertura dell'IDE).
- Cerca e sostituisci, vai alla riga, annulla/ripeti, più cursori, riduzione dei blocchi e una modalità vim facoltativa.
- Selezione in colonna: `Maiusc+Alt+trascina` o trascinare col tasto centrale dà un cursore per riga, ognuno con la sua
  parte selezionata (tabulazioni e caratteri larghi tengono il rettangolo dritto); `Ctrl+Maiusc+Alt+frecce` lo allarga
  da tastiera. `Ctrl+Alt+Su`/`Giù` aggiunge un cursore sopra/sotto e tiene la colonna sullo schermo anche dopo righe
  corte.
- Zoom temporaneo dell'editor (`Ctrl+=` / `Ctrl++`, `Ctrl+-`, `Ctrl+0` o `Ctrl+wheel`), condiviso dalle schede aperte e dalle divisioni;
  il terminale e la dimensione di base configurata restano com'erano.
- Anteprima di Markdown e SVG accanto all'editor (`Ctrl+Shift+V` o il pulsante sulla barra delle schede), aggiornata mentre scrivi.
- Le immagini (png, jpg, gif, webp, bmp, ico…) si aprono in una scheda, con zoom della rotellina e trascinamento.
- Il PDF si apre in una scheda (renderizzato da `hayro`, Rust puro), con zoom e adatta alla larghezza.
- CSV, TSV e JSONL si aprono come tabella (il pulsante nella barra delle schede o `table.toggle` torna al testo):
  ordinare e filtrare senza toccare il file; modificare una cella cambia solo quel campo nel testo (virgolette
  mantenute, `Ctrl+Z` la annulla). In JSONL una cella accetta JSON, e un valore non valido viene rifiutato.
  Trascinare il bordo di una colonna ne cambia la larghezza; cliccare i numeri di riga (Maiusc estende), `Ctrl+C`
  le copia come TSV, `Ctrl+Maiusc+C` come CSV. `[table] max_mb` (50 di default) fissa il limite di dimensione.
  Righe e colonne dalla barra: *+ Riga* dopo quella scelta, *Elimina righe* (o `Canc` sulle righe scelte), *+ Colonna*
  ed *Elimina colonna*; due clic sul nome di una colonna la rinominano (in JSONL, la chiave in ogni oggetto). Ogni
  azione è un passo nell'annulla, e il resto del testo resta com'era.
- Conserva i CRLF. I file in altre codifiche si aprono e si salvano nella loro (BOM, UTF-16, `charset` di
  `.editorconfig`, una codifica CJK riconosciuta come Shift_JIS, GBK, Big5 o EUC-KR quando il
  testo la conferma, altrimenti `[editor] fallback_encoding`, `windows-1252` di default); un clic sulla codifica nella
  barra di stato riapre o salva con un'altra. Un carattere che non ci sta viene rifiutato al salvataggio, mai
  cambiato in `?`. I file binari non si aprono.
- File grandi: un file da 50 MB si apre in meno di 0,1 s. Un file con una riga enorme (JSON o JS minificato) si apre in una
  modalità leggera, senza colori e con a capo automatico, così la finestra non si blocca.
- Facoltativo al salvataggio: taglia gli spazi in fondo, newline finale, formatta con il server di linguaggio. Un `.editorconfig`
  nel progetto vince.

## Progetto

- **Albero dei file:** crea, rinomina ed elimina (nel cestino), mostra il file attuale, colori git (modificato, nuovo,
  conflitto, ignorato).
- **Ricerca nel progetto** mentre scrivi, nel rispetto di `.gitignore`, con regex, parola intera e maiuscole/minuscole. Il clic destro su una cartella o un file cerca solo lì (un'etichetta nel pannello la toglie). I file da includere e da escludere sono glob separati da virgole (`src/**`, `*.test.rs`), dietro Filtri. Ogni occorrenza è evidenziata; l'anteprima della sostituzione barra il tratto vecchio ed evidenzia quello nuovo. Su e Giù scorrono i risultati, Invio apre la riga, Sinistra e Destra chiudono un file. `F4` e `Maiusc+F4` vanno al risultato successivo e precedente, anche dall'editor. Le righe di contesto vengono da `[search] context_lines` (predefinito 0) e da un pulsante. Le ultime 20 ricerche restano nella cronologia.
- **Menu del clic destro** sull'albero, sulle schede e sui file nel pannello git.
- **Attività** (`Ctrl+Shift+B`): i tuoi comandi dalla config, più quello che l'IDE trova nel progetto (cargo,
  script di `package.json`, target del Makefile, passi di `build.zig`), con l'output nel terminale. I moduli MoonBit
  hanno anche `moon check`, `build`, `test` e `fmt --check`, eseguiti dal `moon.mod` più vicino al file attivo.
- **Progetto nuovo** («Progetto: nuovo…» o `idetea new <folder>`): cartella, git, le skill di agente di un modello (vuoto,
  Rust, sito, Python, FastAPI) e una richiesta iniziale in `AGENTS.md`. Vedi [skills.it.md](skills.it.md).

## Linguaggi (LSP)

- Errori e avvisi (sottolineatura ondulata e hover del diagnostico nell'editor, pannello Problemi e un conteggio sulla
  barra di stato), completamento, vai alla definizione, formatta.
- Azioni di codice (`Ctrl+.`): le correzioni e i refactoring che il server offre per l'errore o la selezione
  (import mancante, generare una funzione, estrarre una variabile), quella consigliata per prima. Le sottolineature
  seguono il testo modificato finché il server non manda nuovi diagnostici.
- Inlay hint: il tipo dedotto delle variabili e il nome dei parametri nelle chiamate, in grigio nel codice. Il cursore
  ci passa sopra e non vengono mai salvati. Attivi per impostazione predefinita; `Ctrl+Alt+I` li accende e li spegne,
  `[lsp] inlay_hints = false` del tutto.
- Colori semantici: il server di linguaggio dice che cos'è ogni nome, e parametri, campi, chiamate di funzione, tipi,
  moduli e variabili mutabili hanno colori propri sopra quelli della grammatica: quelli del tema, o quelli dell'IDE
  quando il tema non li distingue (le variabili locali comuni mantengono il colore della grammatica). Attivi per impostazione predefinita; `[lsp] semantic_tokens = false` li disattiva.
- Vai all'implementazione (`Ctrl+F12`) e al tipo; con più risultati, l'elenco va nel pannello.
- Trova i riferimenti (`Shift+F12`, o `Ctrl+click` sulla dichiarazione) raggruppati per file, e indietro/avanti dopo ogni
  salto (`Alt+←` / `Alt+→`, o i pulsanti laterali del mouse).
- Gerarchia delle chiamate (`Alt+Shift+H`): chi chiama una funzione, e che cosa chiama, come un albero che si carica mentre lo apri.
- Pannello Struttura (`Alt+7`): funzioni, struct, metodi e campi del file, con quel che è pubblico, privato o
  ristretto (`pub(crate)`, `protected`…), e il simbolo sotto il cursore evidenziato.
- Breadcrumb sopra l'editor: `progetto › cartella › file › impl App › fn update`, il percorso e i simboli dov'è il
  cursore. Una cartella mostra il file nell'albero; un simbolo ci salta. `[editor] breadcrumbs = false` li spegne.
- Tipo di carattere del codice: JetBrains Mono è integrato; funziona qualsiasi tipo di carattere installato (`[editor] font = "Fira Code"`), con le
  sue legature. Anche il peso e l'altezza di riga (`font_weight`, `line_height`), anche in Impostazioni → Aspetto. L'editor,
  i numeri di riga e il terminale usano lo stesso tipo di carattere.
- Icone dei file per linguaggio e tipo (il set Seti di VS Code, integrato, più le icone proprie dell'IDE per Hare e
  MoonBit) nell'albero dei file, nelle schede, in Ctrl+P, nei breadcrumb,
  nei risultati di ricerca e nel pannello git. `[ui] file_icons = "none"` (o Impostazioni → Aspetto) torna a un'icona sola per
  ogni file.
- Maiusc+clic estende la selezione dall'ultimo clic (o dal cursore, dopo averlo spostato con la tastiera).
- Parola per parola: `Ctrl+Left/Right` si sposta (con `Shift`, seleziona), `Ctrl+Backspace/Delete` cancella. `Home` va al
  primo carattere della riga, poi alla colonna 0. `Shift+Tab` toglie il rientro.
- Tasti di VS Code dove prima erano diversi: riduci/espandi il blocco al cursore con `Ctrl+Shift+[` / `]`, riapri
  l'ultima scheda chiusa con `Ctrl+Shift+T`, pannello inferiore con `Ctrl+J`, terminale con `` Ctrl+` `` o `Ctrl+'`.
- Già configurati: rust-analyzer, clangd, pyright, typescript-language-server, gopls, lua-language-server, zls (Zig),
  `zx lsp` ([Ziex](https://ziex.dev); senza la CLI `zx`, un progetto Ziex compila da solo il proprio server con `zig build`),
  `hare-lsp -S` e `moon lsp`. Basta installare il server; puoi cambiare il comando, disattivarlo o aggiungerne altri nella
  config. Il server di Hare è limitato ai diagnostici di parsing, definizione, hover e simboli del documento; il supporto MoonBit
  copre `.mbt`, `.mbti` e `.mbt.md` (Markdown con blocchi MoonBit), nei limiti di quello che sa fare la toolchain installata. Il dettaglio per linguaggio:
  [languages.it.md](languages.it.md).

## Terminale

- Terminale integrato (alacritty) nel pannello inferiore, con i colori e il tipo di carattere del tema.
- Diverse shell in schede («Terminale 1», «Terminale 2»…), più la scheda propria dell'attività; `+` ne apre una, `×` la chiude,
  `exit` chiude la scheda.
- Le scelte rapide della shell (`Ctrl+C`, `Ctrl+W`…) vanno alla shell; le scelte rapide `Ctrl+Shift` dell'IDE continuano a funzionare.
- Ogni scheda mostra un punto con il suo stato: in esecuzione, nuovo output che non hai visto, chiede la tua
  attenzione (il campanello o gli hook di un agente) e, alla fine, il codice di uscita (verde o rosso); il tooltip
  lo spiega. Le schede di shell prendono il titolo che la shell imposta.
- Gli agenti raggiungono la propria scheda: ogni scheda riceve `IDETEA_TERMINAL`, e gli hook di Claude Code
  installati da `idetea mascot setup-hooks` segnano la scheda dove gira l'agente quando chiede un permesso o finisce
  il suo turno.
- `Ctrl+Shift+PgDn` / `Ctrl+Shift+PgUp` passano tra le schede del terminale, anche dall'interno del terminale.
  *Terminale: vai a…* elenca le schede con il loro stato; *Terminale: prossima scheda che ti aspetta* va alla
  prossima che ha bisogno di te. Un doppio clic su una scheda (o *Terminale: rinomina la scheda*) le dà un nome.
- Chiudere un agente o un'attività ancora in esecuzione chiede prima.
- Due terminali affiancati (`Ctrl+Shift+5` o il pulsante di divisione); un clic o la digitazione in uno gli dà il
  focus.
- Un terminale può passare in una scheda dell'editor, accanto al codice e a tutta altezza (*Terminale: sposta
  nell'editor*, o il pulsante ↗ nella barra del pannello): lo stesso programma, con il punto di stato sulla scheda.
  Partecipa all'editor diviso e a `Ctrl+PgUp/PgDn`; il menu della scheda ha *Sposta nel pannello* e *Rinomina*.
  Chiudere la scheda termina il terminale (un agente in esecuzione chiede prima). Il launcher elenca ogni agente
  anche "nell'editor"; `[agents] open_in = "editor"` lo rende la scelta predefinita. Alla riapertura dell'IDE i
  terminali tornano dov'erano.
- Il pannello *Esecuzioni* (l'icona ad albero, o *Terminale: esecuzioni*) mostra cosa esegue ogni terminale, compresi
  i comandi di un agente: l'albero dei processi con comando, tempo, CPU, memoria e porte in ascolto (una porta si apre
  nel browser). I processi usciti dall'albero (`nohup`, `setsid`) compaiono comunque, trovati tramite
  l'`IDETEA_TERMINAL` della scheda. *Ferma* invia SIGTERM e diventa *Forza* se il processo c'è ancora dopo 3 s;
  fermare un intero terminale o un processo fuori dall'albero chiede prima. Con gli hook di `idetea mascot
  setup-hooks`, ogni comando di Claude Code mostra la breve descrizione che l'agente gli ha dato. La barra di stato
  conta le esecuzioni. Linux e macOS (porte: solo Linux).
- Ricerca nel terminale (la lente, o *Terminale: cerca*): testo semplice, il risultato più recente per primo.
- `[terminal] scrollback` stabilisce quante righe tiene ogni scheda (10000 per impostazione predefinita).
- `Ctrl+clic` (`Cmd+clic` su macOS) segue ciò che mostra il terminale. Un percorso di file (`src/main.rs:42:5`, il
  `-->` di rustc, il `File "x.py", line 3` di Python, l'`at f (x.ts:8:2)` di Node, `x.cs(10,5)`) si apre in una
  scheda a quella riga, solo se il file esiste; un percorso relativo si cerca nella cartella corrente della shell,
  in quella in cui la scheda si è aperta e nella radice del progetto. Una cartella del progetto viene mostrata
  nell'albero. I link `http(s)` e `mailto`, e i link OSC 8 (`ls --hyperlink`, `gh`), si aprono nel sistema; gli
  altri schemi (`ssh:`, `magnet:`) vengono copiati. Finché `Ctrl` è premuto, un riquadro mostra dove porta il link.
- Una sottile barra di scorrimento a destra di ogni terminale, in una striscia propria così non copre mai il testo:
  trascina il cursore o clicca sulla traccia per spostarti di una pagina. Sparisce nella schermata alternativa (vim,
  less, htop).
- Le schede del terminale tornano quando l’IDE si riapre: le shell da sole, con il loro nome; gli agenti aperti dal
  launcher solo se lo vuoi (*Riprendi tutti*, *Scegli…*, *No*, o più tardi *Terminale: riprendi gli agenti della
  sessione precedente*). Claude Code e Codex riprendono la stessa conversazione; gli altri agenti ne iniziano una
  nuova.
- Anche ogni altro agente riprende la sua conversazione quando il suo launcher dice come: `"Il mio agente" = {
  command = "mio-agente", resume = "mio-agente --continue" }` in `[agents.launchers]`.
- Le shell si riaprono nella cartella in cui erano (Linux e macOS), e tornano anche la scheda che era sullo schermo
  e la divisione.
- `[terminal] keep_scrollback = true` conserva le ultime righe di ogni scheda alla chiusura e le mostra una volta
  sopra il nuovo prompt. Disattivato per impostazione predefinita: un terminale contiene password e token. Il testo
  resta fuori dal progetto, leggibile solo da te.
- `[terminal] persist` (attivo per impostazione predefinita; Linux e macOS) esegue i terminali (shell, agenti,
  l'attività e le richieste degli agenti) in un processo separato (`idetea pty-host`), che continuano quando l'IDE si
  chiude, va in crash o viene reinstallato. Riaprendo il progetto, ogni scheda si ricollega senza chiedere allo stesso
  programma e ne mostra lo schermo. I terminali che nessuna scheda reclama (dopo un crash) vengono elencati
  all'apertura, per ricollegarli o chiuderli. Chiudere una scheda termina il suo programma; un terminale senza IDE
  collegato da `[terminal] persist_days` (7 per impostazione predefinita) viene chiuso. `idetea status` elenca i
  terminali del progetto nell'host. `persist = false` (e Windows, per ora) chiude i terminali con l'IDE.

## Git

- Ramo, commit avanti/indietro e numero di modifiche sulla barra di stato.
- Pannello con aggiungi a stage / rimuovi da stage per file o tutti, diff colorato, commit, ignora modifiche (con conferma).
- Push, pull e recupera. L'IDE non aspetta mai una password: usa il tuo ssh agent o il tuo git credential helper.
- Segni nel margine dell'editor sulle righe aggiunte, cambiate o cancellate dall'ultimo commit; un clic su un segno
  mostra le righe di prima e può annullarle.
- Autore e commit della riga del cursore (blame) nella barra di stato, con i dettagli e un pulsante per copiare
  l'hash.
- Cambiare o creare un ramo dal riquadro comandi (*Git: cambia ramo*).
- Usa il `git` installato, quindi valgono la tua config, gli hook e le credenziali.

## Debug

- Punti di interruzione con un clic sul numero di riga (`F9`); si spostano con il testo mentre modifichi.
- `F5` compila ed esegue: nei progetti Rust usa `cargo build` e trova l'eseguibile; nei progetti Zig,
  `zig build` e gli eseguibili in `zig-out/bin`; nei moduli MoonBit, `moon build --target native -g`
  (sperimentale, vedi [languages.it.md](languages.it.md#moonbit)); altrove, una sezione `[debug]`
  nella config dice il programma, gli argomenti e il comando di build.
- Esegui istruzione, entra ed esci (`F10`, `F11`, `Shift+F11`), sospendi e interrompi, con la riga attuale segnata nell'editor.
- Pannello con lo stack di chiamate (clic per andare al frame), le variabili ad albero, e l'output del programma.
- Usa `gdb` 14 o più recente (Rust, C, C++, Zig e, in modo sperimentale, MoonBit), o `lldb-dap` su macOS.

## Lavorare con gli agenti

Tutto sono file in chiaro nella cartella `.idetea/` del progetto, così qualsiasi agente che legge e scrive file può usarlo.
«Interfacce: insegna agli agenti di questo progetto» scrive le istruzioni in `AGENTS.md` e `CLAUDE.md`.

- **Pannello Interfacce** (`.idetea/ui/<name>.json`): l'agente scrive un documento, l'IDE lo mostra come un modulo (testo,
  Markdown, select, casella, input, pulsanti, passi per i test manuali, file da modificare, immagini, gallerie, sprite
  animati, suoni con forma d'onda e livello di picco, tabelle da cui scegliere righe) e scrive la tua risposta in `.idetea/ui/responses/`. Il pannello mostra
  se l'agente sta ancora aspettando. Formato: [docs/interfaces/formato.md](interfaces/formato.md) (per ora in portoghese).
- **Terminali di agente** (`.idetea/agents/<name>.json`): l'agente chiede un terminale con un comando; l'IDE mostra
  la richiesta intera in una scheda «Richiesta di terminale» e la esegue solo dopo che tu la consenti. L'avanzamento va in
  `<name>.status.json` (`pending`, `running`, `exited` con il codice, `refused`, `closed`, `invalid`, `lost`);
  cancellare la richiesta ferma il terminale (se il comando è già finito, la scheda resta finché non la chiudi).
- **Consentire un lotto:** con due o più richieste in attesa, la scheda le elenca tutte, complete, con **Consenti tutte**
  e **Rifiuta tutte**; vengono eseguite solo le copie sullo schermo, ognuna nella sua scheda. `idetea run --wait a b c`
  attende un lotto e stampa il codice di ciascuna.
- **Elenco consentiti:** `[agents] allow = ["npm run dev", "claude *"]` nella tua config utente esegue quei comandi senza
  chiedere: il comando esatto, o un prefisso seguito solo da argomenti semplici (niente `;`, `&`, `|`, `$`, backtick,
  reindirizzamenti…). In una config di progetto viene ignorato, con un avviso.
- **Avviare un agente** (`Ctrl+Shift+A`, anche nella schermata iniziale): gli agenti di codice trovati nel PATH
  (Claude Code, Codex, Gemini CLI, OpenCode, Aider, Cursor Agent) e i tuoi `[agents.launchers]`, in una scheda di
  terminale, nella cartella del progetto o in un nuovo worktree (`.idetea/worktrees/launch-<branch>`, tolto alla
  chiusura della scheda se è pulito; il ramo resta). `[agents] default` viene per primo. I lanciatori valgono solo
  nella tua config utente. Se `AGENTS.md`/`CLAUDE.md` non ha le istruzioni di questo IDE, chiede prima: scriverle,
  solo aprire, o non chiedere più in questo progetto.
- **Messaggio iniziale** (RFC 0030): la prima volta che ogni agente si apre dal lanciatore in un progetto con le
  istruzioni del pannello, inizia con un breve messaggio che gli chiede di usare il pannello Interfacce e di
  confermare lì che è pronto. Va come argomento (`claude "…"`, `codex "…"`, `opencode --prompt "…"`,
  `gemini -i "…"`) o con il `prompt = "x --ask {}"` di un lanciatore; altrimenti viene incollato senza Invio. Mai su
  una conversazione ripresa. `[agents] first_message` cambia il testo (`""` lo spegne); "Agenti: invia il messaggio iniziale alla prossima apertura" azzera.
- **Inviare il contesto all'agente** (`Ctrl+L` nell'editor): la posizione del cursore (o la selezione, con il testo
  in un blocco di codice) e i problemi di quelle righe, incollati nella scheda dell'agente sullo schermo o
  nell'ultima usata, senza inviarli. Senza scheda di agente, si apre prima il lanciatore. Un clic destro nel pannello
  dei problemi invia un problema. `idetea agent [nome] [--worktree <branch>]` chiede una scheda di agente da un
  terminale (`--list` li mostra).
- **Memoria del progetto:** le istruzioni insegnano anche una memoria condivisa in file semplici sotto git: fatti in
  `docs/memory/` (uno per file, con un indice che gli agenti leggono per primo) e decisioni di architettura come ADR
  in `docs/decisions/`. Qualsiasi agente che legge `AGENTS.md`/`CLAUDE.md` la usa. Vedi
  [project-memory.md](project-memory.md) (in inglese).
  Il pannello **Memoria del progetto** elenca fatti e decisioni con la ricerca, li apre e li elimina, e avvisa di
  fatti vecchi, percorsi spariti e possibili credenziali. Nella cronologia delle Interfacce, **Registra come
  decisione** trasforma una domanda con risposta in un ADR.
- **Aiutanti nel proprio worktree (albero di lavoro):** `"worktree": "<branch>"` esegue il comando in `.idetea/worktrees/<name>` su quel
  ramo. Ogni comando riceve `IDETEA_ANSWER`, un file nel progetto principale per la risposta. Cancellare la richiesta
  toglie il worktree se non ha niente di non committato; il ramo resta sempre.
- **Comandi per gli agenti:** `idetea ask` (una domanda nel pannello, in attesa della risposta), `idetea run` (un terminale,
  in attesa della fine e della risposta dell'aiutante), `idetea status` (che cosa hai aperto, modifiche non salvate, il cursore),
  `idetea open file:line` (ti mostra un file), `idetea history` (che cosa hai risposto nel pannello) e `idetea mascot`
  (stato della mascotte e fumetto in tempo reale). Fanno il lavoro sui file qui sopra in una chiamata, con le stesse approvazioni.
- **Mascotte reattiva (Tea):** una scheda con la tazza in pixel art nell'angolo in basso a destra (si comprime nella barra di stato, oppure
  si attiva dal riquadro comandi) che osserva `.idetea/` in tempo reale (`idle`, `working`, `thinking`, `attention`,
  `celebrating`, `error`, `sleeping`, più le espressioni interattive `curious` e `annoyed` al passaggio del mouse, al doppio clic
  o a un colpetto). Ogni situazione ha diverse frasi brevi; la stessa frase non compare due volte di seguito. Nota anche un
  salvataggio, la compilazione del debugger che finisce o fallisce, un'inattività lunga (si appisola, e si sveglia quando torni) e l'ora
  del giorno, compreso un accenno gentile a riposare a notte fonda. Un clic sul fumetto apre il pannello Interfacce, Terminale o
  Problemi e non ruba mai il focus. Parla anche una volta di un conflitto sul disco con modifiche non salvate, di
  un conflitto git, della fine di un'attività nel terminale, di una sessione di debug conclusa, di un carattere
  che la codifica non regge e di una sostituzione in più file. Avvisi ed errori appena azzerati compaiono solo
  con `chatty`. Le Impostazioni scrivono gli stessi interruttori. `idetea mascot setup-hooks` installa gli hook
  di Claude Code nel progetto e lascia quelli già presenti. Con `[mascot] tips = true` (e `chatty` diverso da `quiet`) ogni tanto
  cita una scelta rapida che esiste davvero. `[mascot] chatty` vale `quiet`, `normal` o `chatty`. Anche gli agenti o gli hook possono guidarla
  direttamente con `idetea mascot <state> [--text "…"] [--source <name>] [--ttl <secs>]`, e i pacchetti di sprite personalizzati funzionano tramite
  `.idetea/mascot/mascot.toml` o `~/.config/idetea/mascots/<pack>/mascot.toml` (`[mascot] enabled = true`).
- **Seleziona e copia il testo:** «Seleziona il testo» in cima a un'interfaccia (aperta o nella cronologia) ne mostra i testi in un
  editor di sola lettura: seleziona con il mouse, copia con Ctrl+C; «Mostra formattato» torna indietro.
- **Decisioni migliori nel pannello:** un'opzione di `select` (o un elemento di `gallery`) può essere `recommended`, con una `note` che spiega perché; `number` e `slider` danno un numero JSON con `min`, `max` e un avviso fuori intervallo; `show_if` mostra un componente solo quando un altro campo ha un valore (un confronto semplice, mai un'espressione), e un campo nascosto non blocca il pulsante; `columns` mette fino a 4 componenti affiancati, uno sotto l'altro nel pannello stretto.
- **Allegati nella risposta:** accanto al commento, *Allega cattura dell'IDE* (solo la finestra dell'IDE, al clic) e *Allega file…* (fino a 8 MB). Vedi un'anteprima e puoi toglierlo prima di rispondere; l'IDE lo copia in `.idetea/ui/responses/<nome>/anexos/` e la risposta lo elenca. Un pulsante con `"attach": "screenshot"` ne aspetta uno.
- **Cronologia delle domande:** l'IDE tiene ogni domanda, la tua risposta, il tuo commento e quando l'agente l'ha letta,
  in `.idetea/history/` (fuori da git, finché non la cancelli). Il pannello **Cronologia delle Interfacce** a sinistra (nascosto
  di default) elenca prima le domande aperte, poi quelle con risposta per giorno, con la ricerca; una voce si apre in sola lettura,
  come hai risposto.
- **Correggi questo progetto** («Interfacce: correggi questo progetto»): rimette `.idetea/` in uno stato usabile dopo un crash o una
  modifica andata male. **Skill:** `idetea skills` installa nel progetto le skill di agente da un repository git
  ([skills.it.md](skills.it.md)).

Dettagli dei terminali di agente (per ora in portoghese): [terminais-de-agente.md](terminais-de-agente.md). Skill: [skills.it.md](skills.it.md).

## Interfaccia

- Riquadro comandi con ogni comando e la sua scelta rapida (`Ctrl+Shift+P`).
- Guida (`F1`) con tutte le scelte rapide attuali e una guida breve.
- Impostazioni (`Ctrl+,`): aspetto (mascotte compresa), estensioni, scelte rapide (registra il tasto che premi) e server di linguaggio.
- Barra attività per mostrare e nascondere i pannelli; i pannelli si ridimensionano con il mouse.
- Schermata di benvenuto quando non c'è nessun file aperto: nuovo file, apri file o cartella, file e progetti recenti, e le scelte
  rapide principali. Scrivere o `Ctrl+N` riporta un editor senza nome.
- Pannelli come isole arrotondate su uno sfondo più scuro, con barre di scorrimento sottili a pillola che svaniscono quando il mouse è lontano;
  `[ui] style = "classic"` tiene tutto su uno sfondo solo, diviso da linee. Il riquadro, i menu e le finestre entrano
  con uno scorrimento morbido; `[ui] animations = false` lo spegne.
- Interfaccia in portoghese, inglese, spagnolo, francese, tedesco, italiano, giapponese e cinese semplificato
  (`[ui] language`, o quella del sistema). Ha effetto dopo il riavvio dell'IDE.

## Non perdere il lavoro

- Chiudere una scheda o uscire con modifiche non salvate chiede sempre prima.
- Eliminare un file lo manda nel cestino di sistema.
- I file cambiati fuori dall'IDE (terminale, `cargo fmt`, un altro editor, `git checkout`) si notano: l'albero e
  git si aggiornano, le schede senza modifiche si ricaricano, e le schede con modifiche vengono tenute, con un avviso.

## Scelte rapide principali

| Scelta rapida | Che cosa |
|---|---|
| `Ctrl+P` | Apri un file per nome |
| `Ctrl+Shift+P` | Riquadro comandi |
| `F1` | Guida: ogni scelta rapida e la guida |
| `Ctrl+,` | Impostazioni |
| `Ctrl+O` / `Ctrl+S` / `Ctrl+Shift+S` | Apri / salva / salva con nome |
| `Ctrl+B` | Mostra/nascondi l'albero dei file |
| `Ctrl+Shift+F` | Cerca nel progetto |
| `F4` / `Maiusc+F4` | Risultato di ricerca successivo / precedente |
| `` Ctrl+` `` / `Ctrl+'` | Terminale |
| `Ctrl+Shift+PgDn` / `Ctrl+Shift+PgUp` | Scheda del terminale successiva / precedente |
| `Ctrl+Shift+5` | Dividi il terminale |
| `Ctrl+Shift+T` | Riapri l'ultima scheda chiusa |
| `Ctrl+Shift+G` | Git |
| `Ctrl+Shift+M` / `F8` | Problemi / problema successivo |
| `F12` | Vai alla definizione |

Si possono cambiare tutte nelle impostazioni o in `~/.config/idetea/config.toml`.

## Compilare dal codice sorgente

```sh
git clone https://github.com/fabiocmazzo/idetea && cd idetea
cargo build --release      # eseguibile in target/release/idetea
```

Con [`just`](https://github.com/casey/just), `just run` installa anche l'icona per il pannello del desktop. In un
terminale, `idetea .` apre l'IDE e restituisce il prompt; `idetea -f .` resta attaccato (con i log).

## Roadmap

- [x] Editor, schede, temi, riquadro comandi, config TOML, albero dei file, barra di stato.
- [x] Ricerca nel progetto, LSP, pannello Problemi, terminale integrato.
- [x] Git (push/pull compresi), menu contestuali, guida, impostazioni, icone, pannelli ridimensionabili.
- [x] Debug con gdb: punti di interruzione, passi, stack di chiamate e variabili.
- [x] Agenti: pannello Interfacce, terminali di agente, elenco consentiti, aiutanti nei worktree, progetto nuovo con le skill.
- [ ] Plugin di terze parti in WASM, senza ricompilare l'IDE (esiste un prototipo dietro la feature `plugins`).
- [ ] Altri adattatori di debug (codelldb, debugpy, delve…).
- [x] Codifiche diverse da UTF-8.
- [ ] Una vista di merge a 3 vie; lo stash dall'interfaccia.

Il piano dettagliato, fase per fase, è in [SPEC.md](../SPEC.md) (in portoghese).
