## Databases through the IDE (`idetea db`)

I set up my database connections in the TEA IDE. To look at a schema or at data, use these commands from the project
folder, instead of asking me for a password or looking for one:

- `idetea db list`: the connections you may use, one JSON object per line (`name`, `kind`, `read_only`, `access`).
- `idetea db schema <connection> [table]`: the tables, or the columns, keys and indexes of one. Read it before writing
  a query.
- `idetea db query <connection> "<sql>"` (`-` reads the SQL from stdin): runs one statement and prints the rows as JSONL
  (`--format csv` or `tsv`; 200 rows at most, `--limit N` for more). Warnings go to stderr, such as "there are more rows".
- `idetea db add <name> --kind postgres --host H --database D --user U` (or `--path file.db`): proposes a connection. I
  review it, type the password and save. Never put a password in the command.

With `"access": "ask"`, I approve each query in the IDE, reading the whole SQL: keep it short and say why with
`--reason "…"`. The rows go to you and your provider, so ask only for the columns and rows you need, and prefer
aggregates to personal data. Don't copy data into files, commits or memory unless I ask.

Queries are read-only. `--write` changes data: use it only when I asked for that change, and I approve each one. If I
refuse (exit code 5), don't retry or look for another way in: ask me. Exit code 3 means the IDE is not open in this
project, or its database extension is off.
