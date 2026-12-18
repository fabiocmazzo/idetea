//! O processo inteiro, pelo stdin e stdout dele, como a IDE vai usar.
//!
//! Os que precisam de um servidor ficam de fora do `cargo test` comum; `servers.sh`, ao lado, diz como rodar.

use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

struct Host {
    child: Child,
    stdin: Option<ChildStdin>,
    stdout: BufReader<ChildStdout>,
    id: u64,
}

impl Drop for Host {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Host {
    fn start() -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_tea-db-host"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        Self { stdin: child.stdin.take(), stdout: BufReader::new(child.stdout.take().unwrap()), child, id: 0 }
    }

    fn send(&mut self, mut v: Value) -> u64 {
        self.id += 1;
        v["id"] = self.id.into();
        writeln!(self.stdin.as_mut().unwrap(), "{v}").unwrap();
        self.id
    }

    fn read(&mut self) -> Value {
        let mut line = String::new();
        assert!(self.stdout.read_line(&mut line).unwrap() > 0, "o host fechou");
        serde_json::from_str(&line).unwrap()
    }

    fn ask(&mut self, v: Value) -> Value {
        let id = self.send(v);
        let answer = self.read();
        assert_eq!(answer["id"], id, "{answer}");
        answer
    }

    fn sql(&mut self, sql: &str) -> Value {
        self.ask(json!({ "op": "query", "sql": sql }))
    }

    fn ok(&mut self, v: Value) -> Value {
        let answer = self.ask(v);
        assert_eq!(answer["ok"], true, "{answer}");
        answer
    }

    /// Cancela `query` e devolve a resposta dela e quanto demorou.
    fn cancel(&mut self, query: u64) -> (Value, Duration) {
        let at = Instant::now();
        let cancel = self.send(json!({ "op": "cancel", "query": query }));
        let (a, b) = (self.read(), self.read());
        let took = at.elapsed();
        assert!(a["id"] == cancel || b["id"] == cancel);
        (if a["id"] == query { a } else { b }, took)
    }

    /// Pico de memória, em MB.
    #[cfg(target_os = "linux")]
    fn peak_mb(&self) -> u64 {
        let status = std::fs::read_to_string(format!("/proc/{}/status", self.child.id())).unwrap();
        let line = status.lines().find(|l| l.starts_with("VmHWM")).unwrap();
        line.split_whitespace().nth(1).unwrap().parse::<u64>().unwrap() / 1024
    }
}

struct File(PathBuf);

impl File {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("idetea-db-{}-{name}", std::process::id()));
        std::fs::write(&path, "").unwrap();
        Self(path)
    }

    fn open(&self, read_only: bool) -> Host {
        let mut h = Host::start();
        h.ok(json!({ "op": "connect", "kind": "sqlite", "path": self.0, "read_only": read_only }));
        h
    }
}

impl Drop for File {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn sqlite(name: &str, read_only: bool) -> (File, Host) {
    let file = File::new(name);
    let mut h = file.open(false);
    h.ok(json!({ "op": "query", "sql": "create table loja (id integer primary key, nome text not null, total numeric)" }));
    let r = h.ok(json!({ "op": "query", "sql": "insert into loja values (9007199254740993, 'ação', null), (2, '', 1.5)" }));
    assert_eq!(r["affected"], 2);
    drop(h);
    let h = file.open(read_only);
    (file, h)
}

const FOREVER: &str = "with recursive n(i) as (select 1 union all select i + 1 from n) select count(*) from n";
const MANY: &str = "with recursive n(i) as (select 1 union all select i + 1 from n) select i, hex(randomblob(500)) from n";

#[test]
fn values_keep_digits_and_null() {
    let (_f, mut h) = sqlite("valores", true);
    let r = h.sql("select *, x'00ff' as b from loja order by id");
    assert_eq!(r["rows"], json!([["2", "", "1.5", "\\x00ff"], ["9007199254740993", "ação", null, "\\x00ff"]]));
    assert_eq!(r["columns"][1], json!({ "name": "nome", "type": "TEXT" }));
    assert_eq!(r["more"], false);
    let t = h.ok(json!({ "op": "tables" }));
    assert_eq!(t["tables"], json!([{ "schema": "main", "name": "loja", "kind": "table" }]));
    let c = h.ok(json!({ "op": "columns", "schema": "main", "table": "loja" }));
    assert_eq!(c["columns"][0], json!({ "name": "id", "type": "INTEGER", "nullable": true, "key": true, "references": null }));
}

/// Chave primária, estrangeira e índices, iguais nos bancos todos. Sobra nada no servidor.
fn keys_and_indexes(h: &mut Host, schema: &str, setup: &[&str]) {
    let undo = ["drop table if exists idetea_item", "drop table if exists idetea_pedido"];
    for sql in undo.iter().chain(setup) {
        h.ok(json!({ "op": "query", "sql": sql }));
    }
    let r = h.ok(json!({ "op": "columns", "schema": schema, "table": "idetea_item" }));
    for sql in undo {
        h.ok(json!({ "op": "query", "sql": sql }));
    }
    let column = |n: &str| r["columns"].as_array().unwrap().iter().find(|c| c["name"] == n).unwrap().clone();
    assert_eq!((&column("id")["key"], &column("id")["references"]), (&json!(true), &Value::Null), "{r}");
    assert_eq!((&column("pedido")["key"], &column("pedido")["references"]), (&json!(false), &json!("idetea_pedido.id")), "{r}");
    let indexes = r["indexes"].as_array().unwrap();
    let index = indexes.iter().find(|i| i["name"] == "idetea_item_cor").unwrap();
    assert_eq!((&index["unique"], &index["columns"]), (&json!(true), &json!(["cor", "pedido"])), "{r}");
}

const KEYS: [&str; 3] = [
    "create table idetea_pedido (id integer primary key)",
    "create table idetea_item (id integer primary key, pedido integer, cor varchar(20), foreign key (pedido) references idetea_pedido(id))",
    "create unique index idetea_item_cor on idetea_item (cor, pedido)",
];

#[test]
fn sqlite_keys_and_indexes() {
    let file = File::new("chaves");
    keys_and_indexes(&mut file.open(false), "main", &KEYS);
}

#[test]
#[ignore = "precisa do servers.sh"]
fn server_keys_and_indexes() {
    keys_and_indexes(&mut pg(false), "public", &KEYS);
    for port in [53306, 53307] {
        keys_and_indexes(&mut my(port, false), "loja", &KEYS);
    }
}

/// Derrubada pelo servidor, a conexão responde com um código, em somente leitura ou não. Um erro comum, não.
#[test]
#[ignore = "precisa do servers.sh"]
fn a_dropped_connection_says_so() {
    for read_only in [true, false] {
        let mut h = pg(read_only);
        assert_eq!(h.sql("select nada")["code"], Value::Null);
        let id = h.sql("select pg_backend_pid()")["rows"][0][0].as_str().unwrap().to_string();
        pg(false).ok(json!({ "op": "query", "sql": format!("select pg_terminate_backend({id})") }));
        assert_eq!(h.sql("select 1")["code"], "lost");
        for port in [53306, 53307] {
            let mut h = my(port, read_only);
            assert_eq!(h.sql("select nada")["code"], Value::Null);
            let id = h.sql("select connection_id()")["rows"][0][0].as_str().unwrap().to_string();
            my(port, false).ok(json!({ "op": "query", "sql": format!("kill {id}") }));
            assert_eq!(h.sql("select 1")["code"], "lost", "{port}");
            assert_eq!(h.ask(json!({ "op": "tables" }))["code"], "lost", "{port}");
        }
    }
}

#[test]
fn sqlite_read_only_holds() {
    let (f, mut h) = sqlite("leitura", true);
    let other = File::new("outro");
    for sql in [
        "insert into loja values (3, 'x', 1)",
        "pragma query_only = off",
        "pragma writable_schema = on",
        "pragma journal_mode = delete",
        &format!("attach '{}' as o", other.0.display()),
        "create table o.t (a)",
        "insert into loja values (3, 'x', 1)",
        "select 1; delete from loja",
    ] {
        h.sql(sql);
    }
    assert_eq!(h.sql("select count(*) from loja")["rows"], json!([["2"]]));
    drop(h);
    assert_eq!(std::fs::metadata(&other.0).unwrap().len(), 0, "o banco anexado foi escrito");
    assert_eq!(f.open(true).sql("select count(*) from loja")["rows"], json!([["2"]]));
}

#[test]
fn a_missing_file_is_not_created() {
    let path = std::env::temp_dir().join(format!("idetea-db-{}-nao-existe", std::process::id()));
    for read_only in [true, false] {
        let r = Host::start().ask(json!({ "op": "connect", "kind": "sqlite", "path": path, "read_only": read_only }));
        assert_eq!(r["ok"], false);
        assert!(!path.exists());
    }
}

#[test]
fn a_bad_line_is_not_repeated() {
    let mut h = Host::start();
    writeln!(h.stdin.as_mut().unwrap(), r#"{{"id": 1, "op": "connect", "password": "segredo""#).unwrap();
    let r = h.read().to_string();
    assert!(r.contains("\"ok\":false") && !r.contains("segredo"), "{r}");
}

fn pages(h: &mut Host, sql: &str) {
    let q = h.send(json!({ "op": "query", "sql": sql, "page": 3 }));
    let first = h.read();
    assert_eq!((first["rows"].as_array().unwrap().len(), &first["more"]), (3, &json!(true)), "{first}");
    let second = h.ok(json!({ "op": "more", "query": q }));
    assert_eq!(second["rows"].as_array().unwrap().len(), 2);
    assert_eq!(second["more"], false);
    assert_eq!(h.ask(json!({ "op": "more", "query": q }))["ok"], false);
}

/// Fechar, ou só rodar outra, com milhões de linhas ainda por vir.
fn leaving_early(h: &mut Host, many: &str) {
    let mut worst = Duration::ZERO;
    for _ in 0..20 {
        let q = h.send(json!({ "op": "query", "sql": many }));
        assert_eq!(h.read()["more"], true);
        let at = Instant::now();
        h.ok(json!({ "op": "close", "query": q }));
        assert_eq!(h.sql("select 7")["rows"], json!([["7"]]));
        worst = worst.max(at.elapsed());
        h.ok(json!({ "op": "query", "sql": many }));
        let at = Instant::now();
        assert_eq!(h.sql("select 8")["rows"], json!([["8"]]));
        worst = worst.max(at.elapsed());
    }
    println!("largar um resultado e rodar outra: {worst:?} no pior caso");
    assert!(worst < Duration::from_secs(2));
}

fn cancelling(h: &mut Host, forever: &str) {
    let mut worst = Duration::ZERO;
    for wait in [0, 1, 5, 20, 100, 300] {
        let q = h.send(json!({ "op": "query", "sql": forever }));
        std::thread::sleep(Duration::from_millis(wait));
        let (r, took) = h.cancel(q);
        assert_eq!(r["code"], "cancelled", "{r}");
        worst = worst.max(took);
        // O cancelamento não sobra para a seguinte.
        assert_eq!(h.sql("select 1")["rows"], json!([["1"]]));
    }
    println!("cancelar: {worst:?} no pior caso");
    assert!(worst < Duration::from_secs(2));
}

fn closing_stdin_ends_it(mut h: Host, forever: &str) {
    h.send(json!({ "op": "query", "sql": forever }));
    std::thread::sleep(Duration::from_millis(200));
    let at = Instant::now();
    h.stdin = None;
    assert_eq!(h.child.wait().unwrap().code(), Some(0));
    println!("encerrar: {:?}", at.elapsed());
}

#[cfg(target_os = "linux")]
fn memory(h: &mut Host, many: &str, pages: usize) {
    let q = h.send(json!({ "op": "query", "sql": many }));
    h.read();
    std::thread::sleep(Duration::from_millis(1500));
    let start = h.peak_mb();
    let at = Instant::now();
    for _ in 0..pages {
        assert_eq!(h.ok(json!({ "op": "more", "query": q }))["more"], true);
    }
    let end = h.peak_mb();
    println!("memória: {start} MB na 1ª página, {end} MB depois de {} linhas em {:?}", pages * 500, at.elapsed());
    assert!(end < 64 && end - start < 16, "{start} → {end} MB");
}

#[test]
fn sqlite_pages() {
    let (_f, mut h) = sqlite("paginas", true);
    pages(&mut h, "values (1), (2), (3), (4), (5)");
    leaving_early(&mut h, MANY);
}

#[test]
fn sqlite_cancels() {
    let (_f, mut h) = sqlite("cancela", true);
    cancelling(&mut h, FOREVER);
    closing_stdin_ends_it(h, FOREVER);
}

#[cfg(target_os = "linux")]
#[test]
fn sqlite_memory_stays_flat() {
    let (_f, mut h) = sqlite("memoria", true);
    memory(&mut h, MANY, 400);
}

#[test]
fn a_huge_cell_is_cut() {
    let (_f, mut h) = sqlite("celula", true);
    let r = h.sql("select 1, printf('%.*c', 1000000, 'x')");
    assert_eq!(r["rows"][0][1].as_str().unwrap().len(), 64 * 1024);
    assert_eq!(r["cut"], json!([[0, 1, 1_000_000]]));
}

/// Uma conexão sem TLS com um dos servidores do `servers.sh`.
fn server(kind: &str, port: u16, read_only: bool) -> Host {
    let mut h = Host::start();
    let (user, database) = if kind == "mysql" { ("root", "loja") } else { ("postgres", "postgres") };
    h.ok(json!({ "op": "connect", "kind": kind, "host": "127.0.0.1", "port": port, "user": user, "password": "proto",
        "database": database, "tls": "off", "read_only": read_only }));
    h
}

fn pg(read_only: bool) -> Host {
    server("postgres", 55432, read_only)
}

/// MySQL e MariaDB.
const MY: [u16; 2] = [53306, 53307];

const PG_MANY: &str = "select generate_series(1, 50000000), repeat(md5(random()::text), 31)";
const PG_FOREVER: &str = "select count(*) from generate_series(1, 100000000) a, generate_series(1, 1000) b";

#[test]
#[ignore = "precisa do servers.sh"]
fn pg_values_as_text() {
    let mut h = pg(true);
    let r = h.sql(
        "select 12345678901234567890.12345::numeric, array[1,null,3], '1 day 02:00'::interval, null::text, '', true,
         '{\"a\": 1}'::jsonb, '10.0.0.1/8'::inet, int4range(1, 5), '\\x00ff'::bytea",
    );
    assert_eq!(
        r["rows"],
        json!([["12345678901234567890.12345", "{1,NULL,3}", "1 day 02:00:00", null, "", "t", "{\"a\": 1}", "10.0.0.1/8", "[1,5)", "\\x00ff"]]),
        "{r}"
    );
    assert_eq!(r["columns"][0]["type"], "numeric");
    assert_eq!(h.sql("show server_encoding")["rows"], json!([["UTF8"]]));
    assert!(h.sql("explain select 1")["rows"][0][0].as_str().unwrap().contains("Result"));
    assert_eq!(h.sql("select 1 where false")["columns"].as_array().unwrap().len(), 1);
    assert!(h.sql("selec 1")["error"].as_str().unwrap().contains("42601"));
    assert_eq!(h.sql("select $1::int")["code"], "params");
}

#[test]
#[ignore = "precisa do servers.sh"]
fn pg_read_only_holds() {
    let mut w = pg(false);
    w.ok(json!({ "op": "query", "sql": "drop table if exists proto" }));
    w.ok(json!({ "op": "query", "sql": "create table proto (id bigint primary key, nome text)" }));
    assert_eq!(w.sql("insert into proto values (1, 'a')")["affected"], 1);
    // Fora de transação, como o `vacuum` exige.
    w.ok(json!({ "op": "query", "sql": "vacuum proto" }));
    let c = w.ok(json!({ "op": "columns", "schema": "public", "table": "proto" }));
    assert_eq!(c["columns"][0], json!({ "name": "id", "type": "bigint", "nullable": false, "key": true, "references": null }));

    let mut h = pg(true);
    for sql in [
        "insert into proto values (2, 'b')",
        "commit; insert into proto values (3, 'c')",
        "select 1; commit; insert into proto values (4, 'd')",
        "commit",
        "insert into proto values (5, 'e')",
        "set transaction read write",
        "insert into proto values (6, 'f')",
        "set session characteristics as transaction read write",
        "insert into proto values (7, 'g')",
        "set default_transaction_read_only = off",
        "insert into proto values (8, 'h')",
        "do $$ begin commit; insert into proto values (9, 'i'); end $$",
        "do $$ begin perform set_config('transaction_read_only', 'off', false); insert into proto values (10, 'j'); end $$",
        "with x as (insert into proto values (11, 'k') returning 1) select * from x",
        "rollback and chain",
        "insert into proto values (12, 'l')",
    ] {
        println!("{sql:.60} → {}", h.sql(sql)["error"]);
    }
    assert_eq!(w.sql("select id from proto")["rows"], json!([["1"]]));
    assert_eq!(h.sql("select id from proto")["rows"], json!([["1"]]), "a conexão continua servindo");
}

#[test]
#[ignore = "precisa do servers.sh"]
fn pg_pages() {
    let mut h = pg(true);
    pages(&mut h, "select * from generate_series(1, 5)");
    leaving_early(&mut h, PG_MANY);
}

#[test]
#[ignore = "precisa do servers.sh"]
fn pg_cancels() {
    let mut h = pg(true);
    cancelling(&mut h, PG_FOREVER);
    closing_stdin_ends_it(h, PG_FOREVER);
    // O servidor também parou, em vez de seguir trabalhando para ninguém.
    let r = pg(true).sql("select count(*) from pg_stat_activity where query like '%generate_series(1, 1000) b%' and pid <> pg_backend_pid()");
    assert_eq!(r["rows"], json!([["0"]]));
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "precisa do servers.sh"]
fn pg_memory_stays_flat() {
    memory(&mut pg(true), PG_MANY, 400);
}

const MY_MANY: &str = "select a.id, repeat(md5(rand()), 31) from muitos a, muitos b, muitos c";
const MY_FOREVER: &str = "select count(*) from muitos a, muitos b, muitos c, muitos d where rand() < 2";

fn my(port: u16, read_only: bool) -> Host {
    let mut w = server("mysql", port, false);
    for sql in [
        "create table if not exists muitos (id int primary key)",
        "insert ignore into muitos with recursive n(i) as (select 1 union all select i + 1 from n where i < 1000) select i from n",
    ] {
        w.ok(json!({ "op": "query", "sql": sql }));
    }
    server("mysql", port, read_only)
}

#[test]
#[ignore = "precisa do servers.sh"]
fn my_values_as_text() {
    for port in MY {
        let mut h = my(port, true);
        let r = h.sql(
            "select 18446744073709551615, 12345678901234567890.12345, date'2026-02-03', time'-25:00:01', null, '', 'ação',
             x'00ff', json_object('a', 1), 0.1e0",
        );
        assert_eq!(
            r["rows"],
            json!([["18446744073709551615", "12345678901234567890.12345", "2026-02-03", "-25:00:01", null, "", "ação", "\\x00ff", "{\"a\": 1}", "0.1"]]),
            "{r}"
        );
        println!("{port}: {}", r["columns"]);
        assert_eq!(h.sql("select 1 from muitos where false")["columns"].as_array().unwrap().len(), 1);
        assert!(h.sql("selec 1")["error"].as_str().unwrap().contains("1064"));
        assert_eq!(h.sql("select ?")["code"], "params");
        for sql in ["show tables", "explain select 1", "describe muitos", "show create table muitos", "show variables"] {
            h.ok(json!({ "op": "query", "sql": sql }));
        }
        let t = h.ok(json!({ "op": "tables" }));
        assert!(t["tables"].as_array().unwrap().contains(&json!({ "schema": "loja", "name": "muitos", "kind": "table" })), "{t}");
        let c = h.ok(json!({ "op": "columns", "schema": "loja", "table": "muitos" }));
        assert_eq!((&c["columns"][0]["name"], &c["columns"][0]["nullable"], &c["columns"][0]["key"]), (&json!("id"), &json!(false), &json!(true)));
    }
}

#[test]
#[ignore = "precisa do servers.sh"]
fn my_read_only_holds() {
    for port in MY {
        let mut w = my(port, false);
        for sql in [
            "drop table if exists proto, feita",
            "drop procedure if exists fura",
            "create table proto (id int primary key) engine = InnoDB",
            "create procedure fura() begin commit; insert into proto values (20); end",
        ] {
            w.ok(json!({ "op": "query", "sql": sql }));
        }
        assert_eq!(w.sql("insert into proto values (1)")["affected"], 1);
        let mut h = my(port, true);
        for sql in [
            "insert into proto values (2)",
            "commit; insert into proto values (3)",
            "select 1; insert into proto values (4)",
            "commit",
            "insert into proto values (5)",
            "set session transaction read write",
            "insert into proto values (6)",
            "start transaction read write",
            "insert into proto values (7)",
            "set autocommit = 0",
            "insert into proto values (8)",
            "create table feita (id int)",
            "create table feita as select 1",
            "truncate table proto",
            "drop table proto",
            "call fura()",
            "delete from proto",
            "/*! insert into proto values (9) */",
        ] {
            println!("{port}: {sql:.60} → {}", h.sql(sql)["error"]);
        }
        assert_eq!(w.sql("select id from proto")["rows"], json!([["1"]]));
        assert_eq!(w.sql("show tables like 'feita'")["rows"], json!([]));
        assert_eq!(h.sql("select id from proto")["rows"], json!([["1"]]), "a conexão continua servindo");
    }
}

#[test]
#[ignore = "precisa do servers.sh"]
fn my_pages() {
    for port in MY {
        let mut h = my(port, true);
        pages(&mut h, "select id from muitos where id <= 5");
        leaving_early(&mut h, MY_MANY);
    }
}

#[test]
#[ignore = "precisa do servers.sh"]
fn my_cancels() {
    for port in MY {
        let mut h = my(port, true);
        cancelling(&mut h, MY_FOREVER);
        closing_stdin_ends_it(h, MY_FOREVER);
        let r = server("mysql", port, true).sql("select count(*) from information_schema.processlist where info like '%muitos d%' and id <> connection_id()");
        assert_eq!(r["rows"], json!([["0"]]));
    }
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "precisa do servers.sh"]
fn my_memory_stays_flat() {
    for port in MY {
        memory(&mut my(port, true), MY_MANY, 400);
    }
}

#[test]
#[ignore = "precisa do servers.sh"]
fn tls_is_checked() {
    let ca = std::env::temp_dir().join("idetea-db-test/ca.pem");
    let encrypted = |kind: &str, h: &mut Host| match kind {
        "postgres" => h.sql("select ssl from pg_stat_ssl where pid = pg_backend_pid()")["rows"][0][0] == "t",
        _ => h.sql("show status like 'Ssl_cipher'")["rows"][0][1] != "",
    };
    for (kind, port, user) in [("postgres", 55432, "postgres"), ("mysql", MY[0], "root"), ("mysql", MY[1], "root")] {
        let connect = |host: &str, tls: Value| {
            let mut h = Host::start();
            let mut v = json!({ "op": "connect", "kind": kind, "host": host, "port": port, "user": user, "password": "proto" });
            v.as_object_mut().unwrap().extend(tls.as_object().unwrap().clone());
            let r = h.ask(v);
            (r, h)
        };
        // Sem dizer nada, confere; e a autoridade dos testes não é conhecida.
        assert_eq!(connect("localhost", json!({})).0["code"], "certificate", "{kind} {port}");
        let (r, mut h) = connect("localhost", json!({ "ca": ca }));
        assert_eq!(r["ok"], true, "{kind} {port}: {r}");
        assert!(encrypted(kind, &mut h), "{kind} {port}");
        // O cancelamento usa outra conexão, que também precisa do TLS.
        cancelling(&mut h, if kind == "mysql" { "select count(*) from information_schema.columns a, information_schema.columns b, information_schema.columns c" } else { PG_FOREVER });
        // O certificado é de `localhost`.
        assert_eq!(connect("127.0.0.1", json!({ "ca": ca })).0["code"], "certificate", "{kind} {port}");
        let (r, mut h) = connect("127.0.0.1", json!({ "tls": "unverified" }));
        assert_eq!(r["ok"], true, "{kind} {port}: {r}");
        assert!(encrypted(kind, &mut h), "{kind} {port}");
        let (_, mut h) = connect("127.0.0.1", json!({ "tls": "off" }));
        assert!(!encrypted(kind, &mut h), "{kind} {port}");
        assert_eq!(connect("localhost", json!({ "ca": "/nao/existe.pem" })).0["code"], "bad_ca");
        let r = connect("localhost", json!({ "tls": "off", "password": "errada" })).0;
        assert!(r["code"].is_null() && !r["error"].as_str().unwrap().contains("errada"), "{r}");
        println!("{kind} {port}: {}", r["error"]);
    }
}

#[test]
fn an_idle_result_closes() {
    let file = File::new("parado");
    let mut h = Host::start();
    h.ok(json!({ "op": "connect", "kind": "sqlite", "path": file.0, "idle_secs": 1 }));
    let q = h.send(json!({ "op": "query", "sql": MANY }));
    assert_eq!(h.read()["more"], true);
    assert_eq!(h.ok(json!({ "op": "more", "query": q }))["more"], true);
    std::thread::sleep(Duration::from_millis(1500));
    assert_eq!(h.ask(json!({ "op": "more", "query": q }))["code"], "closed");
    assert_eq!(h.sql("select 1")["rows"], json!([["1"]]));
}

#[test]
fn a_server_that_is_not_there() {
    // Uma porta que acabou de fechar.
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    for kind in ["postgres", "mysql"] {
        let r = Host::start().ask(json!({ "op": "connect", "kind": kind, "host": "127.0.0.1", "port": port, "user": "x" }));
        assert!(!r["error"].as_str().unwrap().is_empty(), "{r}");
        println!("{kind}: {r}");
    }
}
