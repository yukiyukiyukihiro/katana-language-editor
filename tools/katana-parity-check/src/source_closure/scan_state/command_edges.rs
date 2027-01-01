use proc_macro2::Span;

use super::super::super::ast_resolution::span_to_text;
use super::super::super::fingerprint::sha256_hex;
use super::super::super::model::ClosureEdge;
use super::super::edge::ControlFlowKind;
use super::ScanState;

impl ScanState {
    pub(crate) fn record_layout_command(
        &mut self,
        file: &str,
        symbol: &str,
        command: &str,
        span: Span,
    ) {
        let span = span_to_text(file, &span);
        let identity = format!("{file}\0{symbol}\0{command}\0{span}");
        let edge = ClosureEdge {
            id: format!(
                "edge:command-registration:{}",
                sha256_hex(identity.as_bytes())
            ),
            from_file: file.to_owned(),
            kind: ControlFlowKind::CommandRegistration.as_str().into(),
            from_symbol: symbol.to_owned(),
            to_path: None,
            to_symbol: Some(command.to_owned()),
            lexical_resolution: None,
            span,
        };
        self.record_edge(edge, false);
    }
}
