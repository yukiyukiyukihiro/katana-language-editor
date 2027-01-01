use super::support::{TestResult, hit, reversed, with_fs, write};
use crate::{Activation, FunctionalEditorHost, WorkspaceNavigationCoordinator as Coordinator};
use std::{fs, path::Path, rc::Rc};

#[test]
fn empty_eof_blank_unicode_crlf_and_invalid_lines_remain_unconsumed_intents() -> TestResult {
    with_fs(|root| {
        for (index, (text, lines)) in [
            ("", &[0, 1][..]),
            ("A", &[0, 1][..]),
            ("A\n", &[0, 1, 2][..]),
            ("\n\nZ", &[0, 1, 2, 3][..]),
            ("A\n\n", &[0, 1, 2, 3][..]),
            ("日\n本", &[0, 1, 2][..]),
            ("A\r\nB", &[0, 1, 2][..]),
        ]
        .into_iter()
        .enumerate()
        {
            assert_buffer_lines(root, index, text, lines)?;
        }
        Ok(())
    })
}

fn assert_buffer_lines(root: &Path, index: usize, text: &str, lines: &[usize]) -> TestResult {
    let path = write(root, &format!("line-{index}.md"), text.as_bytes())?;
    let mut coordinator = Coordinator::new();
    assert_eq!(
        coordinator.select_filename(&path, false)?,
        Activation::Opened
    );
    let host = coordinator.active_host().ok_or("opened host")?.clone();
    for line in lines.iter().copied().chain([usize::MAX]) {
        assert_line_intent(&mut coordinator, &host, &path, line)?;
    }
    assert_eq!(fs::read(&path)?, text.as_bytes());
    Ok(())
}

fn assert_line_intent(
    coordinator: &mut Coordinator,
    host: &FunctionalEditorHost,
    path: &Path,
    line: usize,
) -> TestResult {
    let before = host.state();
    for range in [0..0, reversed(4, 1), reversed(usize::MAX, 0), 1..usize::MAX] {
        let mut selected = hit(path, line, range);
        selected.snippet = "日🙂本文".to_owned();
        coordinator.set_search_modal_open(true);
        assert_eq!(
            coordinator.select_markdown_hit(&selected, true)?,
            Activation::Reused
        );
        assert_eq!(host.state(), before);
        assert_eq!(coordinator.scroll_to_line(), Some(line));
        assert!(!coordinator.search_modal_open());
        assert_eq!(coordinator.active_path(), Some(path));
        assert_eq!(coordinator.paths().collect::<Vec<_>>(), vec![path]);
        assert_eq!(coordinator.open_count(), 1);
        let active = coordinator.active_host().ok_or("active host")?;
        assert!(Rc::ptr_eq(&host.shared(), &active.shared()));
    }
    Ok(())
}
