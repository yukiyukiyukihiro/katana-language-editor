use super::{Visitor, patterns};
use proc_macro2::{TokenStream, TokenTree};
use syn::ext::IdentExt;

const PATH_SEPARATOR_AND_SEGMENT: usize = 3;

impl Visitor {
    pub(super) fn check_macro_tokens(&mut self, tokens: TokenStream) {
        let tokens: Vec<_> = tokens.into_iter().collect();
        let mut index = 0;
        while index < tokens.len() {
            match &tokens[index] {
                TokenTree::Group(group) => self.check_macro_tokens(group.stream()),
                TokenTree::Ident(ident) => {
                    let (segments, end) = path_segments(&tokens, index, ident);
                    self.check_macro_ident(&tokens, index, ident, &segments);
                    index = end;
                    continue;
                }
                _ => {}
            }
            index += 1;
        }
    }

    fn check_macro_ident(
        &mut self,
        tokens: &[TokenTree],
        index: usize,
        ident: &syn::Ident,
        segments: &[syn::Ident],
    ) {
        if preceded_by_dot(tokens, index) {
            if followed_by_arguments(tokens, index) {
                self.check_macro_method(tokens, index, ident);
            }
            return;
        }
        self.check_path_segments(segments);
        if let Some(ui) = segments
            .iter()
            .find(|part| matches!(part.unraw().to_string().as_str(), "Context" | "Ui"))
        {
            self.reject(ui, "opaque macro UI context type");
        }
    }

    fn check_macro_method(&mut self, tokens: &[TokenTree], index: usize, ident: &syn::Ident) {
        if index == 0 || !matches!(&tokens[index - 1], TokenTree::Punct(p) if p.as_char() == '.') {
            return;
        }
        let method = ident.unraw().to_string();
        let ui_label = method == "label"
            && index >= 2
            && matches!(&tokens[index - 2], TokenTree::Ident(receiver) if matches!(receiver.unraw().to_string().as_str(), "ui" | "painter"));
        if matches!(method.as_str(), "show" | "run_ui")
            || ui_label
            || patterns::FORBIDDEN_WIDGET_METHODS.contains(&method.as_str())
            || patterns::is_renderer_definition(&method)
        {
            self.reject(ident, "host widget method in macro");
        }
    }
}

fn path_segments(
    tokens: &[TokenTree],
    index: usize,
    ident: &syn::Ident,
) -> (Vec<syn::Ident>, usize) {
    let mut segments = vec![ident.clone()];
    let mut end = index + 1;
    while end + 2 < tokens.len()
        && matches!(&tokens[end], TokenTree::Punct(p) if p.as_char() == ':')
        && matches!(&tokens[end + 1], TokenTree::Punct(p) if p.as_char() == ':')
    {
        let TokenTree::Ident(next) = &tokens[end + 2] else {
            break;
        };
        segments.push(next.clone());
        end += PATH_SEPARATOR_AND_SEGMENT;
    }
    (segments, end)
}

fn preceded_by_dot(tokens: &[TokenTree], index: usize) -> bool {
    index > 0 && matches!(&tokens[index - 1], TokenTree::Punct(p) if p.as_char() == '.')
}

fn followed_by_arguments(tokens: &[TokenTree], index: usize) -> bool {
    let suffix = &tokens[index + 1..];
    matches!(suffix.first(), Some(TokenTree::Group(g)) if g.delimiter() == proc_macro2::Delimiter::Parenthesis)
        || matches!(suffix, [TokenTree::Punct(first), TokenTree::Punct(second), TokenTree::Punct(open), ..]
            if first.as_char() == ':' && second.as_char() == ':' && open.as_char() == '<')
}
