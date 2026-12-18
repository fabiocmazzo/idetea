database-panel = Database
cmd-database-focus = Database: show
cmd-database-new = Database: new connection
database-connections = Connections
database-new = New connection
database-empty = No connections yet.
database-empty-note = PostgreSQL, MySQL, MariaDB and SQLite. The IDE only connects when you ask.
database-test = Test connection
database-testing = Connecting…
database-tested = Connected: { $version } ({ $ms } ms)
database-edit = Edit
database-duplicate = Duplicate
database-copy = { $name } (copy)
database-copy-n = { $name } (copy { $n })
database-delete = Delete
database-delete-title = Delete the connection { $name }?
database-delete-detail = The connection leaves the IDE, and the password leaves the keychain if no other connection uses it. The database does not change.
database-password-left = The connection was deleted, but the password is still in the keychain. { $error }
database-cancel = Cancel
database-save = Save
database-saving = Saving…
database-form-new = New connection
database-form-edit = Edit connection
database-url = Paste a URL
database-url-hint = Optional. Fills in the fields below, with the password if the URL has one.
database-bad-url = Not a database URL. Example: postgres://ana@localhost/shop
database-kind = Type
database-name = Name
database-path = File
database-browse = Browse…
database-host = Server
database-port = Port
database-database = Database
database-user = User
database-optional = optional
database-password = Password
database-password-keychain = Keep in the system keychain
database-password-ask = Do not keep
database-password-env = Environment variable
database-password-stored = saved; leave empty to keep it
database-password-keychain-hint = The password does not go into the configuration file.
database-password-ask-hint = The IDE asks once each time it is opened, and does not keep it. Here, it is only used for the test.
database-password-env-hint = The name of the variable. The IDE reads the value from the environment it was opened in.
database-tls = Encryption (TLS)
database-tls-verify = On, checking the server
database-tls-unverified = On, without checking the server
database-tls-off = Off
database-tls-verify-hint = Connects only if the certificate really belongs to this server.
database-tls-unverified-hint = Accepts any certificate: someone on the network can pose as the server and see the password.
database-tls-off-hint = What goes over the network can be read. Use it only through a tunnel or on a network you trust.
database-tls-local-hint = The server is this machine: nothing goes over the network.
database-ca = Authority certificate
database-ca-hint = A .pem file, if the server uses its own authority (common in clouds and companies).
database-read-only = Read only
database-read-only-hint = Avoids changes by mistake. For a guarantee, use a database user that can only read.
database-read-only-file-hint = The file is opened without write permission.
database-writes = writes
database-writes-hint = Queries on this connection can change the data.
database-required = Fill in this field.
database-bad-port = A number from 1 to 65535.
database-name-taken = There is already a connection with this name.
database-check-fields = Check the marked fields.
database-discard-title = Discard what you filled in?
database-discard-detail = The changes to this connection have not been saved yet.
database-discard = Discard
database-keep-editing = Keep editing
database-error-timeout = The server did not answer in time. Check the address, the port and whether a VPN is needed.
database-error-no-path = The database file is missing.
database-error-no-user = The user is missing.
database-error-bad-ca = The authority certificate file could not be read, or is not a .pem file.
database-error-certificate = The server certificate was not accepted: it is for another address, has expired or comes from an authority the IDE does not know. If the server has its own authority, give its certificate.
database-error-no-tls = The server does not offer encryption. Turn it off only if you trust the network up to it.
database-error-other = It did not work ({ $code }).
database-error-keychain = The system keychain did not answer: { $error }. Unlock it, or choose another way for the password.
database-error-env = The variable { $name } does not exist in the environment the IDE was opened in.
database-error-host = The process that talks to the database stopped: { $error }
database-error-file = The connections file could not be read or written: { $error }
cmd-database-run = Database: run the statement at the cursor or the selection
cmd-database-cancel = Database: cancel the query
cmd-database-pick = Database: choose the connection of this file
database-results = Results
database-no-results = Run a statement from a .sql file to see the result here.
database-pick = Choose the connection
database-no-connection = No connection
database-no-statement = Put the cursor on an SQL statement, or select one.
database-not-sql = Open a .sql file, or select the SQL to run.
database-new-query = New query…
database-refresh = Refresh the tree
database-disconnect = Disconnect
database-connect = Connect
database-retry = Try again
database-ask-password = The password for this connection. Kept until the IDE closes.
database-loading = Loading…
database-no-tables = No tables.
database-no-match = No table with this name.
database-filter-tables = Filter tables
database-more-tables = { $count ->
    [one] { $count } more table; use the filter.
   *[other] { $count } more tables; use the filter.
}
database-index = index
database-unique-index = unique index
database-browse-rows = See the rows
database-copy-name = Copy the name
database-run = Run
database-running = Running… { $time }
database-cancelling = Cancelling… { $time }
database-cancelled = Cancelled.
database-busy = { $name } is still running a query. Wait or cancel it.
database-done = Done
database-rows = { $count ->
    [one] { $count } row
   *[other] { $count } rows
}
database-rows-partial = { $count ->
    [one] First row; there are more
   *[other] First { $count } rows; there are more
}
database-affected = { $count ->
    [one] { $count } row changed
   *[other] { $count } rows changed
}
database-more-rows = { $count } more rows
database-too-much = the grid is full; save to a file to get the rest
database-cut = { $count ->
    [one] { $count } value was over 64 KB and was cut
   *[other] { $count } values were over 64 KB and were cut
}
database-save-as = Save as
database-saving-rows = Saving… { $count } rows, { $time }
database-saved = { $file }: { $count } rows saved.
database-saved-partial = { $file }: only the { $count } rows in the grid. Run it again to save the whole result.
database-save-failed = Could not save: { $error }
database-danger-where = Change every row in { $name }? The statement has no WHERE.
database-danger-drop = Delete this in { $name }?
database-danger-more = { $count ->
    [one] … and { $count } more line
   *[other] … and { $count } more lines
}
database-error-closed = The result was closed. Run it again to see more.
database-error-params = The statement has parameters ($1, ?). Replace them with values.
database-error-lost = The connection to the server dropped. Try again to reconnect.
