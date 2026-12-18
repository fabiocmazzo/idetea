use super::*;
use connection::Tls;
use form::{Field, Msg};
use iced_test::simulator;
use tea_core::Request;

fn ext(name: &str) -> DatabaseExtension {
    let dir = std::env::temp_dir().join(format!("idetea-banco-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    DatabaseExtension { store: Store::new(dir.join("connections.toml")), ..DatabaseExtension::default() }
}

/// Uma mensagem, e os pedidos que ela fez ao app.
fn send(e: &mut DatabaseExtension, m: Message) -> Vec<Request> {
    let mut ctx = Context::new(std::path::Path::new("/p"), None);
    let _ = e.update(m, &mut ctx);
    ctx.into_requests()
}

fn edit(e: &mut DatabaseExtension, field: Field, s: &str) {
    send(e, Message::Form(Msg::Edit(field, s.into())));
}

fn opened(r: &[Request]) -> bool {
    r.iter().any(|r| matches!(r, Request::EditorTab(t) if t.key == FORM_TAB && t.focus))
}

fn closed(r: &[Request]) -> bool {
    r.iter().any(|r| matches!(r, Request::CloseEditorTab { key: FORM_TAB }))
}

fn asked(r: &[Request]) -> bool {
    r.iter().any(|r| matches!(r, Request::Dialog(_)))
}

fn sqlite(name: &str) -> Connection {
    Connection { name: name.into(), kind: Kind::Sqlite, path: "/tmp/x.db".into(), ..Connection::default() }
}

#[test]
fn a_new_connection_is_saved() {
    let mut e = ext("nova");
    assert!(simulator(e.view(PANEL)).find("Nenhuma conexão ainda.").is_ok());
    assert!(opened(&send(&mut e, Message::New)));
    send(&mut e, Message::Form(Msg::Kind(Kind::Sqlite)));
    send(&mut e, Message::Form(Msg::Save));
    {
        let mut ui = simulator(e.tab_view(FORM_TAB).unwrap());
        assert!(ui.find("Preencha este campo.").is_ok() && ui.find("Confira os campos marcados.").is_ok());
    }
    edit(&mut e, Field::Name, " loja ");
    edit(&mut e, Field::Path, "/tmp/loja.db");
    send(&mut e, Message::Form(Msg::Save));
    let run = e.run;
    let (c, old) = (e.form.as_ref().unwrap().connection(), None);
    let result = save(&e.store, old, &c, &Secret::default());
    let r = send(&mut e, Message::Saved { run, result });
    assert!(closed(&r) && e.form.is_none());
    assert!(simulator(e.view(PANEL)).find("loja").is_ok());
    assert!(e.list[0].read_only);
}

#[test]
fn names_do_not_repeat() {
    let mut e = ext("nomes");
    e.store.save(None, &sqlite("a")).unwrap();
    e.store.save(None, &sqlite("b")).unwrap();
    e.reload();
    send(&mut e, Message::Edit("a".into()));
    edit(&mut e, Field::Name, "b");
    send(&mut e, Message::Form(Msg::Save));
    assert!(simulator(e.tab_view(FORM_TAB).unwrap()).find("Já existe uma conexão com este nome.").is_ok());
    // O próprio nome pode.
    let mut f = Form::edit(sqlite("a"));
    assert!(f.check(&["a".into(), "b".into()]));
    assert_eq!(e.copy_of("a").unwrap().connection().name, "a (cópia)");
}

#[test]
fn typed_changes_are_not_lost() {
    let mut e = ext("mudou");
    e.store.save(None, &sqlite("a")).unwrap();
    e.reload();
    // Sem mudar nada, fecha direto.
    send(&mut e, Message::New);
    assert!(closed(&send(&mut e, Message::Form(Msg::Cancel))));
    send(&mut e, Message::New);
    edit(&mut e, Field::Name, "x");
    assert!(asked(&send(&mut e, Message::Form(Msg::Cancel))));
    assert!(asked(&send(&mut e, Message::Edit("a".into()))));
    // Pedir "nova" de novo só volta a ela.
    let r = send(&mut e, Message::New);
    assert!(opened(&r) && !asked(&r));
    assert_eq!(e.form.as_ref().unwrap().connection().name, "x");
    let mut ctx = Context::new(std::path::Path::new("/p"), None);
    let _ = e.on_event(&CoreEvent::EditorTabClose { key: FORM_TAB }, &mut ctx);
    assert!(asked(&ctx.into_requests()) && e.form.is_some());
    assert!(closed(&send(&mut e, Message::Discard(None))));
}

#[test]
fn the_url_fills_and_leaves_the_screen() {
    let mut f = Form::new();
    let _ = f.update(Msg::PasteUrl("postgres://ana:segredo@db.exemplo.com/loja".into()));
    let c = f.connection();
    assert_eq!((c.name.as_str(), c.host.as_str(), c.tls, f.password().reveal()), ("loja", "db.exemplo.com", Tls::Verify, "segredo"));
    assert!(!format!("{f:?}").contains("segredo"));
    let _ = f.update(Msg::PasteUrl("isto não é".into()));
    assert!(simulator(f.view()).find("Não é uma URL de banco. Exemplo: postgres://ana@localhost/loja").is_ok());
    assert_eq!(f.connection(), c, "uma URL errada não apaga nada");
}

#[test]
fn tls_follows_the_address_until_chosen() {
    let mut f = Form::new();
    assert_eq!(f.connection().tls, Tls::Off);
    let _ = f.update(Msg::Edit(Field::Host, "db.exemplo.com".into()));
    assert_eq!(f.connection().tls, Tls::Verify);
    let _ = f.update(Msg::Tls(Tls::Unverified));
    let _ = f.update(Msg::Edit(Field::Host, "outro.exemplo.com".into()));
    assert_eq!(f.connection().tls, Tls::Unverified);
}

#[test]
fn an_old_test_is_ignored() {
    let mut e = ext("teste");
    send(&mut e, Message::New);
    edit(&mut e, Field::User, "ana");
    let ok = Ok(Tested { version: "PostgreSQL 16".into(), took: std::time::Duration::from_millis(12) });
    e.form.as_mut().unwrap().testing(7);
    edit(&mut e, Field::User, "bia");
    send(&mut e, Message::Form(Msg::Tested(7, ok.clone())));
    let line = "Conectou: PostgreSQL 16 (12 ms)";
    assert!(simulator(e.tab_view(FORM_TAB).unwrap()).find(line).is_err(), "o teste era de outro usuário");
    e.form.as_mut().unwrap().testing(8);
    send(&mut e, Message::Form(Msg::Tested(8, ok)));
    assert!(simulator(e.tab_view(FORM_TAB).unwrap()).find(line).is_ok());
}

#[test]
fn the_stored_password_hint_follows_the_server() {
    let c = Connection { name: "a".into(), host: "um".into(), user: "ana".into(), ..Connection::default() };
    let mut f = Form::edit(c);
    assert!(f.has_stored_password());
    let _ = f.update(Msg::Edit(Field::Host, "outro".into()));
    assert!(!f.has_stored_password(), "a senha de um servidor não vai para outro");
}
