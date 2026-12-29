use proc_macro2::{Delimiter, Group, Spacing, Span, TokenStream, TokenTree};
use syn::{Attribute, UseGroup, UseName, UsePath, UseRename, UseTree, spanned::Spanned};

#[derive(Clone, Debug)]
pub(super) struct LexicalImport {
    pub(super) source: Vec<String>,
    pub(super) local: Option<String>,
    pub(super) glob: bool,
    pub(super) span: Span,
}

pub(super) fn collect_lexical_imports(
    tree: &UseTree,
    prefix: Vec<String>,
    out: &mut Vec<LexicalImport>,
) {
    match tree {
        UseTree::Path(UsePath { ident, tree, .. }) => {
            let mut next = prefix;
            next.push(ident.to_string());
            collect_lexical_imports(tree, next, out);
        }
        UseTree::Name(UseName { ident }) => {
            add_named_import(out, prefix, ident, ident, tree.span());
        }
        UseTree::Rename(UseRename { ident, rename, .. }) => {
            add_named_import(out, prefix, ident, rename, tree.span());
        }
        UseTree::Glob(_) => {
            add_import(out, prefix, "*".to_string(), None, tree.span());
        }
        UseTree::Group(UseGroup { items, .. }) => {
            for item in items {
                collect_lexical_imports(item, prefix.clone(), out);
            }
        }
    }
}

fn add_named_import(
    out: &mut Vec<LexicalImport>,
    source: Vec<String>,
    name: &syn::Ident,
    local: &syn::Ident,
    span: Span,
) {
    add_import(out, source, name.to_string(), Some(local.to_string()), span);
}

fn add_import(
    out: &mut Vec<LexicalImport>,
    mut source: Vec<String>,
    name: String,
    local: Option<String>,
    span: Span,
) {
    source.push(name);
    out.push(LexicalImport {
        source,
        glob: local.is_none(),
        local,
        span,
    });
}

pub(super) fn cfg_predicate(attr: &Attribute) -> Option<String> {
    if !attr.path().is_ident("cfg") {
        return None;
    }
    match &attr.meta {
        syn::Meta::List(list) => Some(normalize_stream(list.tokens.clone())),
        _ => None,
    }
}

pub(super) fn normalize_rust_tokens(tokens: &str) -> Result<String, proc_macro2::LexError> {
    tokens.parse::<TokenStream>().map(normalize_stream)
}

pub(super) fn normalize_stream(stream: TokenStream) -> String {
    let mut normalized = String::new();
    append_stream(stream, &mut normalized);
    normalized
}

fn append_stream(stream: TokenStream, output: &mut String) {
    let mut previous_word = false;
    let mut tokens = stream.into_iter().peekable();
    while let Some(token) = tokens.next() {
        previous_word = match token {
            TokenTree::Ident(ident) => {
                append_word(output, &ident.to_string(), previous_word);
                true
            }
            TokenTree::Literal(literal) => {
                append_word(output, &literal.to_string(), previous_word);
                true
            }
            TokenTree::Punct(punct) => {
                output.push(punct.as_char());
                if punct.spacing() == Spacing::Alone
                    && matches!(tokens.peek(), Some(TokenTree::Punct(_)))
                {
                    output.push(' ');
                }
                false
            }
            TokenTree::Group(group) => {
                append_group(&group, output);
                false
            }
        };
    }
}

fn append_word(output: &mut String, word: &str, previous_word: bool) {
    if previous_word {
        output.push(' ');
    }
    output.push_str(word);
}

fn append_group(group: &Group, output: &mut String) {
    let delimiters = match group.delimiter() {
        Delimiter::Parenthesis => Some(('(', ')')),
        Delimiter::Bracket => Some(('[', ']')),
        Delimiter::Brace => Some(('{', '}')),
        Delimiter::None => None,
    };
    if let Some((open, close)) = delimiters {
        output.push(open);
        append_stream(group.stream(), output);
        output.push(close);
    } else {
        append_stream(group.stream(), output);
    }
}

pub(super) fn path_to_symbol(segments: &[String]) -> String {
    segments.join("::")
}

pub(super) fn span_to_text(file: &str, span: &Span) -> String {
    let start = span.start();
    let end = span.end();
    format!(
        "katana:{file}:{}:{}-{}:{}",
        start.line, start.column, end.line, end.column
    )
}
