use serde::Serialize;

use super::super::{model::FamilyAbSource, specs::FileCommandKey};
use super::legacy::model::{FixedAstSite, OrderedRegistration, SaveRouteProof};
use crate::source_closure::source_anchor::typed_context::TypedAnchor;

#[derive(Serialize)]
pub(in super::super) struct FamilyCdSource {
    pub(super) schema: &'static str,
    pub(super) ab: FamilyAbSource,
    pub(super) commands: Vec<CommandProgram>,
    pub(super) programs: Vec<SourceProgram>,
    pub(super) owner_links: Vec<FixedAstSite>,
    pub(super) links: Vec<CallLink>,
    pub(super) continuations: Vec<Continuation>,
    pub(super) legacy_save: SaveRouteProof,
    pub(super) identity: String,
}

#[derive(Serialize)]
pub(super) struct CommandProgram {
    pub(super) key: FileCommandKey,
    pub(super) registration: OrderedRegistration,
    pub(super) definition: FixedAstSite,
    pub(super) dispatch: FixedAstSite,
    pub(super) pattern: FixedAstSite,
    pub(super) fallback: Option<FixedAstSite>,
    pub(super) program_ids: Vec<&'static str>,
}

#[derive(Clone, Serialize)]
pub(super) struct SourceProgram {
    pub(super) id: &'static str,
    pub(super) method: FixedAstSite,
    pub(super) signature: FixedAstSite,
    pub(super) typed_owner: TypedAnchor,
    pub(super) nodes: Vec<ProgramNode>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum NodeKind {
    Statement,
    Expression,
    Pattern,
    MatchArm,
    Block,
    Condition,
    Then,
    Else,
    Scrutinee,
    Argument,
    Receiver,
    Target,
}

#[derive(Clone, Serialize)]
pub(super) struct ProgramNode {
    pub(super) id: usize,
    pub(super) parent: Option<usize>,
    pub(super) kind: NodeKind,
    pub(super) site: FixedAstSite,
    /* WHY: scope照合にはsynの元座標を使い、公開済みの文字列座標とは混ぜない。 */
    #[serde(skip)]
    pub(super) locator: String,
    pub(super) raw: String,
    pub(super) expression: Option<ExpressionKind>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum ExpressionKind {
    Call,
    MethodCall,
    Assignment,
    Return,
    If,
    Match,
    Closure,
    For,
    While,
    Loop,
    MacroSourceOnly,
    Value,
}

#[derive(Serialize)]
pub(super) struct CallLink {
    pub(super) from: &'static str,
    pub(super) to: &'static str,
    pub(super) call: FixedAstSite,
    pub(super) arguments: Vec<FixedAstSite>,
}

#[derive(Serialize)]
pub(super) struct Continuation {
    pub(super) kind: &'static str,
    pub(super) producer: FixedAstSite,
    pub(super) consumer: FixedAstSite,
    pub(super) identity_sites: Vec<FixedAstSite>,
}
