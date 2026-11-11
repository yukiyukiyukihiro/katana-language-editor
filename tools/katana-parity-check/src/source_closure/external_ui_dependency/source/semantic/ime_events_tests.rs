use super::{BUILDER, EVENT, IME, collect};

const OWNER: &str = "
    fn events(event: Event, owns_ime_events: bool) {
        match event {
            Event::Ime(ime_event) if owns_ime_events => {
                match ime_event {
                    ImeEvent::Preedit { .. } | ImeEvent::Commit(_) if true => (),
                    ImeEvent::Commit(_) => (),
                    ImeEvent::DeleteSurrounding { .. } => (),
                    _ => (),
                }
            }
            _ => (),
        }
    }
";

fn fixture(builder: &str, payload: &str) -> Result<Vec<(String, syn::File)>, String> {
    let event = format!("pub enum Event {{ Ime({payload}) }}");
    [(BUILDER, builder), (EVENT, &event), (
        IME,
        "pub enum ImeEvent { Preedit { text: String }, Commit(String), DeleteSurrounding { count: usize } }",
    )].into_iter().map(|(path, text)| {
        syn::parse_file(text).map(|source| (path.to_owned(), source)).map_err(|e| e.to_string())
    }).collect()
}

#[test]
fn ime_edges_require_the_owner_guard_and_registry_payload() -> Result<(), String> {
    let sources = fixture(OWNER, "ImeEvent")?;
    let edges = collect(&sources);
    let targets = edges
        .iter()
        .map(|edge| edge.target_symbol.as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        targets,
        [
            "Event::Ime",
            "ImeEvent::Preedit",
            "ImeEvent::Commit",
            "ImeEvent::Commit",
            "ImeEvent::DeleteSurrounding",
        ]
    );
    assert!(
        collect(&fixture(
            &OWNER.replace(" if owns_ime_events", ""),
            "ImeEvent"
        )?)
        .is_empty()
    );
    assert!(collect(&fixture(OWNER, "OtherEvent")?).is_empty());
    Ok(())
}
