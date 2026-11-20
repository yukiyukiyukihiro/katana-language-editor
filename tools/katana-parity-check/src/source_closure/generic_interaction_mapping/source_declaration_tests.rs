use super::STAGED_SHOW_DECLARATION;
use syn::spanned::Spanned;

const SESSION_SOURCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../crates/katana-language-editor-egui/src/input_stage/session.rs"
));

const OWNER: &str = "BoundInputSession";
const METHOD: &str = "show_current_unforwarded";

fn expected_method() -> Result<(String, syn::ImplItemFn), String> {
    let declaration = STAGED_SHOW_DECLARATION
        .strip_prefix("BoundInputSession::<P>::")
        .ok_or("shared declaration must use the BoundInputSession owner")?;
    let source =
        format!("impl<P> BoundInputSession<P> {{ pub fn {declaration} {{ unimplemented!() }} }}");
    let file = syn::parse_file(&source).map_err(|error| error.to_string())?;
    let method = file
        .items
        .into_iter()
        .find_map(|item| match item {
            syn::Item::Impl(item) => item.items.into_iter().find_map(|item| match item {
                syn::ImplItem::Fn(function) => Some(function),
                _ => None,
            }),
            _ => None,
        })
        .ok_or("shared declaration must contain a function")?;
    Ok((source, method))
}

fn owner_methods(source: &str) -> Result<Vec<syn::ImplItemFn>, String> {
    let file =
        syn::parse_file(source).map_err(|error| format!("source does not parse: {error}"))?;
    Ok(file
        .items
        .into_iter()
        .filter_map(|item| match item {
            syn::Item::Impl(item) if owner_name(&item).as_deref() == Some(OWNER) => {
                Some(item.items)
            }
            _ => None,
        })
        .flatten()
        .filter_map(|item| match item {
            syn::ImplItem::Fn(function) if function.sig.ident == METHOD => Some(function),
            _ => None,
        })
        .collect())
}

fn owner_name(item: &syn::ItemImpl) -> Option<String> {
    let syn::Type::Path(path) = item.self_ty.as_ref() else {
        return None;
    };
    path.path
        .segments
        .last()
        .map(|segment| segment.ident.to_string())
}

fn source_for_span(source: &str, span: proc_macro2::Span) -> Result<&str, String> {
    let range = span.byte_range();
    if range.start > range.end
        || range.end > source.len()
        || !source.is_char_boundary(range.start)
        || !source.is_char_boundary(range.end)
    {
        return Err("AST span is outside or misaligned with its original UTF-8 source".into());
    }
    Ok(&source[range])
}

fn normalized_tokens(source: &str) -> Result<String, String> {
    source
        .parse::<proc_macro2::TokenStream>()
        .map(|tokens| tokens.to_string())
        .map_err(|error| format!("AST component does not tokenize: {error}"))
}

#[derive(PartialEq)]
struct SignatureComponents {
    receiver: Option<String>,
    inputs: Vec<String>,
    output: String,
}

fn signature_components(
    source: &str,
    signature: &syn::Signature,
) -> Result<SignatureComponents, String> {
    source_for_span(source, signature.span())?;
    let receiver = signature
        .receiver()
        .map(|receiver| source_for_span(source, receiver.span()))
        .transpose()?
        .map(normalized_tokens)
        .transpose()?;
    let inputs = signature
        .inputs
        .iter()
        .map(|input| source_for_span(source, input.span()).and_then(normalized_tokens))
        .collect::<Result<Vec<_>, _>>()?;
    let output = normalized_tokens(source_for_span(source, signature.output.span())?)?;
    Ok(SignatureComponents {
        receiver,
        inputs,
        output,
    })
}

fn validate(source: &str) -> Result<(), String> {
    if source.contains("show_with_closed_frame") {
        return Err("legacy show declaration is not accepted".into());
    }
    let methods = owner_methods(source)?;
    let [method] = methods.as_slice() else {
        return Err(format!("expected one {OWNER}::{METHOD} method"));
    };
    if !matches!(method.vis, syn::Visibility::Public(_)) {
        return Err("show_current_unforwarded must be public".into());
    }
    let (expected_source, expected) = expected_method()?;
    if method.sig.ident != expected.sig.ident {
        return Err("method name differs from shared declaration".into());
    }
    let actual_components = signature_components(source, &method.sig)?;
    let expected_components = signature_components(&expected_source, &expected.sig)?;
    if actual_components != expected_components {
        return Err("receiver, inputs, or output differ from shared declaration".into());
    }
    Ok(())
}

#[test]
fn current_adapter_declaration_matches_shared_source() -> Result<(), String> {
    validate(SESSION_SOURCE)
}

#[test]
fn rejects_private_owner_method() {
    let mutated = SESSION_SOURCE.replacen(
        "    pub fn show_current_unforwarded",
        "    fn show_current_unforwarded",
        1,
    );
    assert!(validate(&mutated).is_err());
}

#[test]
fn rejects_changed_return_type() {
    let mutated = SESSION_SOURCE.replacen(
        "Result<StageUnforwardedInput<P>, StageError>",
        "Result<(), StageError>",
        1,
    );
    assert!(validate(&mutated).is_err());
}

#[test]
fn rejects_changed_argument_type() {
    let mutated = SESSION_SOURCE.replacen("ui: &mut egui::Ui", "ui: &egui::Ui", 1);
    assert!(validate(&mutated).is_err());
}

#[test]
fn rejects_duplicate_owner_method() {
    let duplicate = "    pub fn show_current_unforwarded(&mut self, ui: &mut egui::Ui) -> Result<StageUnforwardedInput<P>, StageError> { unimplemented!() }\n";
    let mutated =
        SESSION_SOURCE.replacen("    pub fn bind", &format!("{duplicate}    pub fn bind"), 1);
    assert!(validate(&mutated).is_err());
}

#[test]
fn rejects_legacy_declaration() {
    let mutated = SESSION_SOURCE.replace(METHOD, "show_with_closed_frame");
    assert!(validate(&mutated).is_err());
}
