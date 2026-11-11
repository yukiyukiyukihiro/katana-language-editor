use super::{BUILDER, FILTER, collect};

const BUILDER_SOURCE: &str = "impl<'a> TextEdit<'a> {
    pub fn multiline() -> Self { Self { event_filter: EventFilter { tab: false } } }
}";
const FILTER_SOURCE: &str = "
    pub struct EventFilter { pub tab: bool }
    impl EventFilter {
        pub fn matches(&self, event: &Event) -> bool {
            if let Event::Key { key, .. } = event {
                match key { crate::Key::Tab => self.tab, _ => true }
            } else { true }
        }
    }
";

fn sources(builder: &str, filter: &str) -> Result<Vec<(String, syn::File)>, String> {
    [(BUILDER, builder), (FILTER, filter)]
        .into_iter()
        .map(|(path, code)| {
            syn::parse_file(code)
                .map(|file| (path.into(), file))
                .map_err(|error| error.to_string())
        })
        .collect()
}

#[test]
fn tab_filter_edges_require_the_actual_initializer_and_tab_match_arm() -> Result<(), String> {
    let edges = collect(&sources(BUILDER_SOURCE, FILTER_SOURCE)?);
    assert_eq!(edges.len(), 2);
    assert_eq!(edges[0].from_symbol, "TextEdit::multiline");
    assert_eq!(edges[1].from_symbol, "EventFilter::matches");
    assert!(
        edges
            .iter()
            .all(|edge| edge.target_symbol == "EventFilter::tab")
    );
    let changed_default = BUILDER_SOURCE.replace("tab: false", "tab: true");
    assert_eq!(collect(&sources(&changed_default, FILTER_SOURCE)?).len(), 1);
    let changed_branch = FILTER_SOURCE.replace("=> self.tab", "=> false");
    assert_eq!(collect(&sources(BUILDER_SOURCE, &changed_branch)?).len(), 1);
    let wrong_type = FILTER_SOURCE.replace("tab: bool", "tab: usize");
    assert!(collect(&sources(BUILDER_SOURCE, &wrong_type)?).is_empty());
    Ok(())
}
