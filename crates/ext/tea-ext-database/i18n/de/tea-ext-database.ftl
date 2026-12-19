database-panel = Datenbank
cmd-database-focus = Datenbank: anzeigen
cmd-database-new = Datenbank: neue Verbindung
database-connections = Verbindungen
database-new = Neue Verbindung
database-empty = Noch keine Verbindungen.
database-empty-note = PostgreSQL, MySQL, MariaDB und SQLite. Die IDE verbindet sich nur, wenn Sie es verlangen.
database-test = Verbindung testen
database-testing = Verbindung wird hergestellt…
database-tested = Verbunden: { $version } ({ $ms } ms)
database-edit = Bearbeiten
database-duplicate = Duplizieren
database-copy = { $name } (Kopie)
database-copy-n = { $name } (Kopie { $n })
database-delete = Löschen
database-delete-title = Verbindung { $name } löschen?
database-delete-detail = Die Verbindung wird aus der IDE entfernt, und das Passwort aus dem Schlüsselbund, wenn keine andere Verbindung es nutzt. Die Datenbank bleibt unverändert.
database-password-left = Die Verbindung wurde gelöscht, aber das Passwort ist noch im Schlüsselbund. { $error }
database-cancel = Abbrechen
database-save = Speichern
database-saving = Wird gespeichert…
database-form-new = Neue Verbindung
database-form-edit = Verbindung bearbeiten
database-url = URL einfügen
database-url-hint = Optional. Füllt die Felder unten aus, mit dem Passwort, falls es in der URL steht.
database-bad-url = Keine Datenbank-URL. Beispiel: postgres://ana@localhost/laden
database-kind = Typ
database-name = Name
database-path = Datei
database-browse = Auswählen…
database-host = Server
database-port = Port
database-database = Datenbank
database-user = Benutzer
database-optional = optional
database-password = Passwort
database-password-keychain = Im Schlüsselbund des Systems speichern
database-password-ask = Nicht speichern
database-password-env = Umgebungsvariable
database-password-stored = gespeichert; leer lassen, um es zu behalten
database-password-keychain-hint = Das Passwort steht nicht in der Konfigurationsdatei.
database-password-ask-hint = Die IDE fragt nach jedem Öffnen einmal danach und speichert es nicht. Hier dient es nur dem Test.
database-password-env-hint = Der Name der Variable. Die IDE liest den Wert aus der Umgebung, in der sie geöffnet wurde.
database-tls = Verschlüsselung (TLS)
database-tls-verify = An, Server wird geprüft
database-tls-unverified = An, Server wird nicht geprüft
database-tls-off = Aus
database-tls-verify-hint = Verbindet sich nur, wenn das Zertifikat wirklich zu diesem Server gehört.
database-tls-unverified-hint = Akzeptiert jedes Zertifikat: Jemand im Netzwerk kann sich als Server ausgeben und das Passwort sehen.
database-tls-off-hint = Was über das Netzwerk geht, kann gelesen werden. Nur über einen Tunnel oder in einem vertrauenswürdigen Netzwerk verwenden.
database-tls-local-hint = Der Server ist dieser Rechner: Nichts geht über das Netzwerk.
database-ca = Zertifikat der Zertifizierungsstelle
database-ca-hint = Eine .pem-Datei, wenn der Server eine eigene Zertifizierungsstelle nutzt (üblich in Clouds und Firmen).
database-read-only = Schreibgeschützt
database-read-only-hint = Verhindert versehentliche Änderungen. Für eine Garantie nutzen Sie einen Datenbankbenutzer, der nur lesen darf.
database-read-only-file-hint = Die Datei wird ohne Schreibrecht geöffnet.
database-writes = schreibt
database-writes-hint = Abfragen über diese Verbindung können die Daten ändern.
database-required = Füllen Sie dieses Feld aus.
database-bad-port = Eine Zahl von 1 bis 65535.
database-name-taken = Es gibt bereits eine Verbindung mit diesem Namen.
database-check-fields = Prüfen Sie die markierten Felder.
database-discard-title = Eingaben verwerfen?
database-discard-detail = Die Änderungen an dieser Verbindung sind noch nicht gespeichert.
database-discard = Verwerfen
database-keep-editing = Weiter bearbeiten
database-error-timeout = Der Server hat nicht rechtzeitig geantwortet. Prüfen Sie Adresse, Port und ob ein VPN nötig ist.
database-error-no-path = Die Datenbankdatei fehlt.
database-error-no-user = Der Benutzer fehlt.
database-error-bad-ca = Die Zertifikatsdatei der Zertifizierungsstelle konnte nicht gelesen werden oder ist keine .pem-Datei.
database-error-certificate = Das Serverzertifikat wurde nicht akzeptiert: Es gilt für eine andere Adresse, ist abgelaufen oder stammt von einer Stelle, die die IDE nicht kennt. Hat der Server eine eigene Zertifizierungsstelle, geben Sie deren Zertifikat an.
database-error-no-tls = Der Server bietet keine Verschlüsselung an. Schalten Sie sie nur aus, wenn Sie dem Netzwerk bis dorthin vertrauen.
database-error-other = Das hat nicht funktioniert ({ $code }).
database-error-keychain = Der Schlüsselbund des Systems hat nicht geantwortet: { $error }. Entsperren Sie ihn, oder wählen Sie einen anderen Weg für das Passwort.
database-error-env = Die Variable { $name } existiert nicht in der Umgebung, in der die IDE geöffnet wurde.
database-error-host = Der Prozess, der mit der Datenbank spricht, wurde beendet: { $error }
database-error-file = Die Verbindungsdatei konnte nicht gelesen oder geschrieben werden: { $error }
cmd-database-run = Datenbank: Anweisung am Cursor oder Auswahl ausführen
cmd-database-cancel = Datenbank: Abfrage abbrechen
cmd-database-pick = Datenbank: Verbindung dieser Datei auswählen
database-results = Ergebnisse
database-no-results = Führen Sie eine Anweisung aus einer .sql-Datei aus, um das Ergebnis hier zu sehen.
database-pick = Verbindung auswählen
database-no-connection = Keine Verbindung
database-no-statement = Setzen Sie den Cursor auf eine SQL-Anweisung oder wählen Sie eine aus.
database-not-sql = Öffnen Sie eine .sql-Datei oder wählen Sie das auszuführende SQL aus.
database-new-query = Neue Abfrage…
database-refresh = Baum aktualisieren
database-disconnect = Trennen
database-connect = Verbinden
database-retry = Erneut versuchen
database-ask-password = Das Passwort dieser Verbindung. Es gilt, bis die IDE geschlossen wird.
database-loading = Wird geladen…
database-no-tables = Keine Tabellen.
database-no-match = Keine Tabelle mit diesem Namen.
database-filter-tables = Tabellen filtern
database-more-tables = { $count ->
    [one] { $count } weitere Tabelle; nutzen Sie den Filter.
   *[other] { $count } weitere Tabellen; nutzen Sie den Filter.
}
database-index = Index
database-unique-index = eindeutiger Index
database-browse-rows = Zeilen ansehen
database-copy-name = Namen kopieren
database-run = Ausführen
database-running = Wird ausgeführt… { $time }
database-cancelling = Wird abgebrochen… { $time }
database-cancelled = Abgebrochen.
database-busy = { $name } führt noch eine Abfrage aus. Warten Sie oder brechen Sie sie ab.
database-done = Fertig
database-rows = { $count ->
    [one] { $count } Zeile
   *[other] { $count } Zeilen
}
database-rows-partial = { $count ->
    [one] Erste Zeile; es gibt mehr
   *[other] Erste { $count } Zeilen; es gibt mehr
}
database-affected = { $count ->
    [one] { $count } Zeile geändert
   *[other] { $count } Zeilen geändert
}
database-more-rows = { $count } weitere Zeilen
database-too-much = das Raster ist voll; speichern Sie in eine Datei, um den Rest zu erhalten
database-cut = { $count ->
    [one] { $count } Wert war größer als 64 KB und wurde gekürzt
   *[other] { $count } Werte waren größer als 64 KB und wurden gekürzt
}
database-save-as = Speichern als
database-saving-rows = Wird gespeichert… { $count } Zeilen, { $time }
database-saved = { $file }: { $count } Zeilen gespeichert.
database-saved-partial = { $file }: nur die { $count } Zeilen im Raster. Führen Sie die Abfrage erneut aus, um das ganze Ergebnis zu speichern.
database-save-failed = Speichern nicht möglich: { $error }
database-danger-where = Alle Zeilen in { $name } ändern? Die Anweisung hat kein WHERE.
database-danger-drop = Dies in { $name } löschen?
database-danger-more = { $count ->
    [one] … und { $count } weitere Zeile
   *[other] … und { $count } weitere Zeilen
}
database-error-closed = Das Ergebnis wurde geschlossen. Führen Sie es erneut aus, um mehr zu sehen.
database-error-params = Die Anweisung hat Parameter ($1, ?). Ersetzen Sie sie durch Werte.
database-error-lost = Die Verbindung zum Server wurde unterbrochen. Versuchen Sie es erneut, um sie wiederherzustellen.
## Agentes (entrega 1c)
database-agents = Agenten
database-agents-off = Aus
database-agents-ask = Fragen
database-agents-read = Lesen erlaubt
database-agents-off-hint = Agenten wissen nichts von dieser Verbindung.
database-agents-ask-hint = Jede Abfrage wartet auf Ihre Zustimmung. Das Ergebnis geht an den Agenten und dessen Anbieter.
database-agents-read-hint = Leseabfragen laufen ohne Nachfrage, und das Ergebnis geht an den Agenten und dessen Anbieter. Am sichersten ist ein Datenbankbenutzer, der nur lesen darf.
database-agents-read-writes-hint = Gilt nur mit aktiviertem „Schreibgeschützt“. In dieser Verbindung wartet jede Abfrage weiterhin auf Ihre Zustimmung.
database-form-proposed = Vorschlag von { $who }. Prüfen Sie die Adresse, bevor Sie das Passwort eingeben.
database-agent-notify = { $who } bittet um Datenbankzugriff: { $name }
database-agent-wants-query = { $who } möchte { $name } abfragen
database-agent-wants-write = { $who } möchte in { $name } SCHREIBEN
database-agent-wants-schema = { $who } möchte die Tabellen von { $name } sehen
database-agent-wants-add = { $who } schlägt die Verbindung { $name } vor
database-agent-reason = Grund laut Agent: { $reason }
database-agent-schema-note = Nur Namen und Typen, keine Daten. Gilt für diese Verbindung, bis die IDE geschlossen wird.
database-agent-query-note = Bis zu { $count } Zeilen gehen an den Agenten und dessen Anbieter.
database-agent-write-note = Die Änderung gilt sofort, und die IDE kann sie nicht rückgängig machen.
database-agent-no-where = Ohne WHERE: ändert alle Zeilen.
database-agent-drop = Löscht Daten oder Strukturen der Datenbank.
database-agent-allow = Erlauben
database-agent-refuse = Ablehnen
database-agent-review = Prüfen…
database-agent-running = { $who } fragt { $name } ab…
database-agent-log = Abfragen der Agenten
database-agent-copy-sql = SQL kopieren
database-agent-clear-log = Liste leeren
database-agent-failed = Fehler
database-agent-was-refused = abgelehnt
database-ago-now = jetzt
database-ago-minutes = vor { $n } Min.
database-ago-hours = vor { $n } Std.
database-ago-days = vor { $n } T.
database-agent-unknown = Keine Verbindung "{ $name }" für Agenten. Vorhandene anzeigen: idetea db list
database-agent-read-only = "{ $name }" ist schreibgeschützt. Nur der Benutzer kann das ändern.
database-agent-exists = Es gibt bereits eine Verbindung namens "{ $name }".
database-agent-refused = Der Benutzer hat abgelehnt.
database-agent-cancelled = Der Benutzer hat abgebrochen.
database-agent-saved = Verbindung gespeichert.
database-agent-no-table = Keine Tabelle "{ $table }".
database-agent-many-tables = Es gibt mehrere; geben Sie das Schema an: { $tables }
database-agent-too-long = Die Abfrage dauerte länger als { $seconds } s und wurde abgebrochen.
database-agent-too-big = Anfrage zu groß
database-agent-invalid = Ungültige Anfrage: { $error }
db-bad-arg = idetea db: ungültiges Argument: { $arg }
db-missing = idetea db: { $what } fehlt
db-url-password = idetea db: Die URL enthält ein Passwort. Entfernen Sie es: Der Benutzer gibt es in der IDE ein.
db-waiting = idetea db: Warten auf die IDE. Falls sie fragt, stimmt der Benutzer im Datenbankbereich zu.
db-no-ide = idetea db: Keine IDE hat in { $root } geantwortet. Sie muss in diesem Projekt geöffnet sein, mit aktivierter Datenbankerweiterung.
db-timeout = idetea db: keine rechtzeitige Antwort; die Anfrage wurde zurückgezogen.
db-lost = idetea db: Die IDE wurde vor der Antwort geschlossen.
db-more = idetea db: nur die ersten { $count } Zeilen; es gibt mehr (--limit oder im SQL filtern)
db-usage =
    Verwendung: idetea db <Befehl>. Die IDE muss im Projekt geöffnet sein, und der Benutzer stimmt jeder Abfrage zu, außer er hat die Verbindung freigegeben.

      list
          die Verbindungen, eine pro Zeile (JSON): name, kind, read_only und access
      schema <connection> [table]
          die Tabellen, oder die Spalten, Schlüssel und Indizes einer Tabelle
      query <connection> <sql|-> [--limit N] [--format jsonl|csv|tsv] [--max-time 60] [--write]
          führt eine Anweisung aus und gibt die Zeilen aus (JSONL; höchstens 200, oder --limit bis 10000). - liest das SQL von der Eingabe. Ohne --write wird nichts gespeichert
      add <name> --kind postgres|mysql|sqlite [--host H] [--port N] [--database D] [--user U]
          --tls verify|unverified|off, --ca file.pem, --password-env VAR; --path file.db; --url URL
          schlägt eine Verbindung vor; der Benutzer prüft sie, gibt das Passwort ein und speichert

    Bei allen: --reason "warum" (liest der Benutzer), --source <wer fragt>, --timeout <Sekunden> (600)
    Exit-Codes: 0 ok, 1 Datenbankfehler, 2 ungültige Anfrage, 3 IDE nicht geöffnet, 4 keine Antwort, 5 vom Benutzer abgelehnt oder abgebrochen, 6 die IDE wurde währenddessen geschlossen
