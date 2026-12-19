database-panel = Database
cmd-database-focus = Database: mostra
cmd-database-new = Database: nuova connessione
database-connections = Connessioni
database-new = Nuova connessione
database-empty = Ancora nessuna connessione.
database-empty-note = PostgreSQL, MySQL, MariaDB e SQLite. L'IDE si connette solo quando lo chiede lei.
database-test = Prova connessione
database-testing = Connessione…
database-tested = Connesso: { $version } ({ $ms } ms)
database-edit = Modifica
database-duplicate = Duplica
database-copy = { $name } (copia)
database-copy-n = { $name } (copia { $n })
database-delete = Elimina
database-delete-title = Eliminare la connessione { $name }?
database-delete-detail = La connessione viene tolta dall'IDE, e la password dal portachiavi se nessun'altra connessione la usa. Il database non cambia.
database-password-left = La connessione è stata eliminata, ma la password è ancora nel portachiavi. { $error }
database-cancel = Annulla
database-save = Salva
database-saving = Salvataggio…
database-form-new = Nuova connessione
database-form-edit = Modifica connessione
database-url = Incolla un URL
database-url-hint = Facoltativo. Compila i campi sotto, con la password se è nell'URL.
database-bad-url = Non è un URL di database. Esempio: postgres://ana@localhost/negozio
database-kind = Tipo
database-name = Nome
database-path = File
database-browse = Sfoglia…
database-host = Server
database-port = Porta
database-database = Database
database-user = Utente
database-optional = facoltativo
database-password = Password
database-password-keychain = Conserva nel portachiavi di sistema
database-password-ask = Non conservare
database-password-env = Variabile d'ambiente
database-password-stored = salvata; lasci vuoto per mantenerla
database-password-keychain-hint = La password non va nel file di configurazione.
database-password-ask-hint = L'IDE la chiede una volta a ogni apertura e non la conserva. Qui serve solo per la prova.
database-password-env-hint = Il nome della variabile. L'IDE legge il valore dall'ambiente in cui è stato aperto.
database-tls = Crittografia (TLS)
database-tls-verify = Attiva, con verifica del server
database-tls-unverified = Attiva, senza verifica del server
database-tls-off = Disattivata
database-tls-verify-hint = Si connette solo se il certificato è davvero di questo server.
database-tls-unverified-hint = Accetta qualsiasi certificato: qualcuno in rete può fingersi il server e vedere la password.
database-tls-off-hint = Ciò che passa in rete può essere letto. Da usare solo con un tunnel o in una rete fidata.
database-tls-local-hint = Il server è questo computer: nulla passa in rete.
database-ca = Certificato dell'autorità
database-ca-hint = Un file .pem, se il server usa un'autorità propria (comune nel cloud e nelle aziende).
database-read-only = Sola lettura
database-read-only-hint = Evita modifiche per errore. Per una garanzia, usi un utente del database che possa solo leggere.
database-read-only-file-hint = Il file viene aperto senza permesso di scrittura.
database-writes = scrittura
database-writes-hint = Le query di questa connessione possono cambiare i dati.
database-required = Compili questo campo.
database-bad-port = Un numero da 1 a 65535.
database-name-taken = Esiste già una connessione con questo nome.
database-check-fields = Controlli i campi segnalati.
database-discard-title = Scartare ciò che ha compilato?
database-discard-detail = Le modifiche a questa connessione non sono ancora state salvate.
database-discard = Scarta
database-keep-editing = Continua a modificare
database-error-timeout = Il server non ha risposto in tempo. Controlli l'indirizzo, la porta e se serve una VPN.
database-error-no-path = Manca il file del database.
database-error-no-user = Manca l'utente.
database-error-bad-ca = Il file del certificato dell'autorità non è leggibile, o non è un .pem.
database-error-certificate = Il certificato del server non è stato accettato: è di un altro indirizzo, è scaduto o viene da un'autorità che l'IDE non conosce. Se il server ha un'autorità propria, ne indichi il certificato.
database-error-no-tls = Il server non offre la crittografia. La disattivi solo se si fida della rete fino a esso.
database-error-other = Non ha funzionato ({ $code }).
database-error-keychain = Il portachiavi di sistema non ha risposto: { $error }. Lo sblocchi, o scelga un altro modo per la password.
database-error-env = La variabile { $name } non esiste nell'ambiente in cui è stato aperto l'IDE.
database-error-host = Il processo che parla con il database si è fermato: { $error }
database-error-file = Il file delle connessioni non è leggibile o scrivibile: { $error }
cmd-database-run = Database: esegui l'istruzione al cursore o la selezione
cmd-database-cancel = Database: annulla la query
cmd-database-pick = Database: scegli la connessione di questo file
database-results = Risultati
database-no-results = Esegua un'istruzione di un file .sql per vedere qui il risultato.
database-pick = Scegli la connessione
database-no-connection = Nessuna connessione
database-no-statement = Metta il cursore su un'istruzione SQL, o ne selezioni una.
database-not-sql = Apra un file .sql, o selezioni l'SQL da eseguire.
database-new-query = Nuova query…
database-refresh = Aggiorna l'albero
database-disconnect = Disconnetti
database-connect = Connetti
database-retry = Riprova
database-ask-password = La password di questa connessione. Vale fino alla chiusura dell'IDE.
database-loading = Caricamento…
database-no-tables = Nessuna tabella.
database-no-match = Nessuna tabella con questo nome.
database-filter-tables = Filtra le tabelle
database-more-tables = { $count ->
    [one] Ancora { $count } tabella; usi il filtro.
   *[other] Ancora { $count } tabelle; usi il filtro.
}
database-index = indice
database-unique-index = indice univoco
database-browse-rows = Vedi le righe
database-copy-name = Copia il nome
database-run = Esegui
database-running = In esecuzione… { $time }
database-cancelling = Annullamento… { $time }
database-cancelled = Annullata.
database-busy = { $name } sta ancora eseguendo una query. Attenda o la annulli.
database-done = Fatto
database-rows = { $count ->
    [one] { $count } riga
   *[other] { $count } righe
}
database-rows-partial = { $count ->
    [one] Prima riga; ce ne sono altre
   *[other] Prime { $count } righe; ce ne sono altre
}
database-affected = { $count ->
    [one] { $count } riga modificata
   *[other] { $count } righe modificate
}
database-more-rows = Altre { $count } righe
database-too-much = la griglia è piena; salvi in un file per avere il resto
database-cut = { $count ->
    [one] { $count } valore superava 64 KB ed è stato tagliato
   *[other] { $count } valori superavano 64 KB e sono stati tagliati
}
database-save-as = Salva come
database-saving-rows = Salvataggio… { $count } righe, { $time }
database-saved = { $file }: { $count } righe salvate.
database-saved-partial = { $file }: solo le { $count } righe della griglia. La esegua di nuovo per salvare tutto il risultato.
database-save-failed = Impossibile salvare: { $error }
database-danger-where = Cambiare tutte le righe in { $name }? L'istruzione non ha WHERE.
database-danger-drop = Eliminare questo in { $name }?
database-danger-more = { $count ->
    [one] … e ancora { $count } riga
   *[other] … e ancora { $count } righe
}
database-error-closed = Il risultato è stato chiuso. Lo esegua di nuovo per vedere altro.
database-error-params = L'istruzione ha parametri ($1, ?). Li sostituisca con valori.
database-error-lost = La connessione al server è caduta. Riprovi per riconnettersi.
## Agentes (entrega 1c)
database-agents = Agenti
database-agents-off = Disattivato
database-agents-ask = Chiedi
database-agents-read = Lettura consentita
database-agents-off-hint = Gli agenti non conoscono questa connessione.
database-agents-ask-hint = Ogni query attende la sua approvazione. Il risultato va all'agente e al suo fornitore.
database-agents-read-hint = Le query di lettura vengono eseguite senza chiedere, e il risultato va all'agente e al suo fornitore. La scelta più sicura è un utente del database che può solo leggere.
database-agents-read-writes-hint = Vale solo con "sola lettura" attivo. In questa connessione, ogni query attende ancora la sua approvazione.
database-form-proposed = Proposta di { $who }. Controlli l'indirizzo prima di digitare la password.
database-agent-notify = { $who } chiede l'accesso al database: { $name }
database-agent-wants-query = { $who } vuole interrogare { $name }
database-agent-wants-write = { $who } vuole SCRIVERE in { $name }
database-agent-wants-schema = { $who } vuole vedere le tabelle di { $name }
database-agent-wants-add = { $who } propone la connessione { $name }
database-agent-reason = Motivo, secondo l'agente: { $reason }
database-agent-schema-note = Solo nomi e tipi, senza dati. Vale per questa connessione fino alla chiusura dell'IDE.
database-agent-query-note = Fino a { $count } righe vanno all'agente e al suo fornitore.
database-agent-write-note = La modifica vale subito, e l'IDE non la annulla.
database-agent-no-where = Senza WHERE: cambia tutte le righe.
database-agent-drop = Elimina dati o strutture del database.
database-agent-allow = Consenti
database-agent-refuse = Rifiuta
database-agent-review = Rivedi…
database-agent-running = { $who } sta interrogando { $name }…
database-agent-log = Query degli agenti
database-agent-copy-sql = Copia l'SQL
database-agent-clear-log = Svuota l'elenco
database-agent-failed = errore
database-agent-was-refused = rifiutata
database-ago-now = adesso
database-ago-minutes = { $n } min fa
database-ago-hours = { $n } h fa
database-ago-days = { $n } g fa
database-agent-unknown = Nessuna connessione "{ $name }" per gli agenti. Quelle presenti: idetea db list
database-agent-read-only = "{ $name }" è in sola lettura. Solo l'utente può cambiarlo.
database-agent-exists = Esiste già una connessione di nome "{ $name }".
database-agent-refused = L'utente ha rifiutato.
database-agent-cancelled = L'utente ha annullato.
database-agent-saved = Connessione salvata.
database-agent-no-table = Nessuna tabella "{ $table }".
database-agent-many-tables = Ce n'è più di una; indichi lo schema: { $tables }
database-agent-too-long = La query ha superato { $seconds } s ed è stata annullata.
database-agent-too-big = richiesta troppo grande
database-agent-invalid = Richiesta non valida: { $error }
db-bad-arg = idetea db: argomento non valido: { $arg }
db-missing = idetea db: manca { $what }
db-url-password = idetea db: l'URL contiene una password. La tolga: la digita l'utente nell'IDE.
db-waiting = idetea db: in attesa dell'IDE. Se lo chiede, l'utente approva nel pannello Database.
db-no-ide = idetea db: nessun IDE ha risposto in { $root }. Deve essere aperto in questo progetto, con l'estensione database attiva.
db-timeout = idetea db: nessuna risposta in tempo; la richiesta è stata ritirata.
db-lost = idetea db: l'IDE si è chiuso prima di rispondere.
db-more = idetea db: solo le prime { $count } righe; ce ne sono altre (--limit, o filtri nell'SQL)
db-usage =
    Uso: idetea db <comando>. L'IDE deve essere aperto nel progetto, e l'utente approva ogni query, a meno che non abbia consentito la connessione.

      list
          le connessioni, una per riga (JSON): name, kind, read_only e access
      schema <connection> [table]
          le tabelle, o le colonne, chiavi e indici di una
      query <connection> <sql|-> [--limit N] [--format jsonl|csv|tsv] [--max-time 60] [--write]
          esegue un'istruzione e stampa le righe (JSONL; 200 al massimo, o --limit fino a 10000). - legge l'SQL dall'input. Senza --write, nulla viene salvato
      add <name> --kind postgres|mysql|sqlite [--host H] [--port N] [--database D] [--user U]
          --tls verify|unverified|off, --ca file.pem, --password-env VAR; --path file.db; --url URL
          propone una connessione; l'utente la controlla, digita la password e salva

    In tutti: --reason "perché" (lo legge l'utente), --source <chi chiede>, --timeout <secondi> (600)
    Uscita: 0 ok, 1 errore del database, 2 richiesta non valida, 3 IDE chiuso, 4 nessuna risposta, 5 rifiutata o annullata dall'utente, 6 l'IDE si è chiuso nel mezzo
