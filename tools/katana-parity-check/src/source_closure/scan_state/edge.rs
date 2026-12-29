use super::super::model::{ClosureEdge, LexicalResolutionStatus};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ControlFlowKind {
    Cfg,
    If,
    IfThen,
    IfElse,
    Match,
    MatchGuard,
    MatchBody,
    LetElse,
    LetElseBody,
    LogicalAnd,
    LogicalOr,
    For,
    ForBody,
    While,
    WhileBody,
    Loop,
    LoopBody,
    Return,
    Break,
    Continue,
    Try,
    CommandRegistration,
}

impl ControlFlowKind {
    #[cfg(test)]
    pub(super) const fn all() -> &'static [Self] {
        &[
            Self::Cfg,
            Self::If,
            Self::IfThen,
            Self::IfElse,
            Self::Match,
            Self::MatchGuard,
            Self::MatchBody,
            Self::LetElse,
            Self::LetElseBody,
            Self::LogicalAnd,
            Self::LogicalOr,
            Self::For,
            Self::ForBody,
            Self::While,
            Self::WhileBody,
            Self::Loop,
            Self::LoopBody,
            Self::Return,
            Self::Break,
            Self::Continue,
            Self::Try,
            Self::CommandRegistration,
        ]
    }

    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Cfg => "cfg",
            Self::If => "if",
            Self::IfThen => "if_then",
            Self::IfElse => "if_else",
            Self::Match => "match",
            Self::MatchGuard => "match_guard",
            Self::MatchBody => "match_body",
            Self::LetElse => "let_else",
            Self::LetElseBody => "let_else_body",
            Self::LogicalAnd => "logical_and",
            Self::LogicalOr => "logical_or",
            Self::For => "for",
            Self::ForBody => "for_body",
            Self::While => "while",
            Self::WhileBody => "while_body",
            Self::Loop => "loop",
            Self::LoopBody => "loop_body",
            Self::Return => "return",
            Self::Break => "break",
            Self::Continue => "continue",
            Self::Try => "try",
            Self::CommandRegistration => "command_registration",
        }
    }

    pub fn parse(kind: &str) -> Option<Self> {
        match kind {
            "cfg" => Some(Self::Cfg),
            "if" => Some(Self::If),
            "if_then" => Some(Self::IfThen),
            "if_else" => Some(Self::IfElse),
            "match" => Some(Self::Match),
            "match_guard" => Some(Self::MatchGuard),
            "match_body" => Some(Self::MatchBody),
            "let_else" => Some(Self::LetElse),
            "let_else_body" => Some(Self::LetElseBody),
            "logical_and" => Some(Self::LogicalAnd),
            "logical_or" => Some(Self::LogicalOr),
            "for" => Some(Self::For),
            "for_body" => Some(Self::ForBody),
            "while" => Some(Self::While),
            "while_body" => Some(Self::WhileBody),
            "loop" => Some(Self::Loop),
            "loop_body" => Some(Self::LoopBody),
            "return" => Some(Self::Return),
            "break" => Some(Self::Break),
            "continue" => Some(Self::Continue),
            "try" => Some(Self::Try),
            "command_registration" => Some(Self::CommandRegistration),
            _ => None,
        }
    }
}

pub(super) fn set_edge_resolution(
    edges: &mut [ClosureEdge],
    edge_id: &str,
    status: &LexicalResolutionStatus,
) {
    if let Some(edge) = edges.iter_mut().find(|edge| edge.id == edge_id) {
        edge.lexical_resolution = Some(status.clone());
    }
}

#[cfg(test)]
#[path = "edge_tests.rs"]
mod tests;
