use syn::{Expr, Item, Stmt, spanned::Spanned as _};

use super::super::{
    ast::{Ast, only},
    model::FixedAstSite,
};
use crate::source_closure::requirement_diagnostic::file_command_route::inventory::syntax::unique_impl_method;

pub(super) fn collect(ast: &Ast<'_>) -> Result<Vec<FixedAstSite>, String> {
    let method = unique_impl_method(&ast.file, "ShortcutKeyOps", None, "parse_shortcut")?;
    let parse_key = function(ast, "parse_key")?;
    let strip = function(ast, "strip_context_suffix")?;
    check_parsing(ast, method, strip, parse_key)?;
    let key_arm = s_arm(parse_key)?;
    ast.check(
        key_arm.span(),
        r#""s" => Some(egui::Key::S),"#,
        "S key mapping",
    )?;
    sites(ast, method, strip, parse_key, key_arm)
}

fn check_parsing(
    ast: &Ast<'_>,
    method: &syn::ImplItemFn,
    strip: &syn::ItemFn,
    parse_key: &syn::ItemFn,
) -> Result<(), String> {
    ast.check(method.block.span(), PARSE_SHORTCUT, "parse_shortcut body")?;
    ast.check(
        strip.block.span(),
        STRIP_CONTEXT_SUFFIX,
        "strip_context_suffix body",
    )?;
    ast.check(parse_key.span(), PARSE_KEY, "parse_key function")
}

fn sites(
    ast: &Ast<'_>,
    method: &syn::ImplItemFn,
    strip: &syn::ItemFn,
    parse_key: &syn::ItemFn,
    key_arm: &syn::Arm,
) -> Result<Vec<FixedAstSite>, String> {
    Ok(vec![
        ast.site(
            method.span(),
            "ShortcutKeyOps::parse_shortcut",
            "impl_method",
        )?,
        ast.site(strip.span(), "strip_context_suffix", "free_function")?,
        ast.site(parse_key.span(), "parse_key", "free_function")?,
        ast.site(key_arm.span(), "parse_key", "s_match_arm")?,
    ])
}

fn s_arm(parse_key: &syn::ItemFn) -> Result<&syn::Arm, String> {
    let [Stmt::Expr(Expr::Match(key_map), None)] = parse_key.block.stmts.as_slice() else {
        return Err("parse_key is not a single key map".into());
    };
    only(
        key_map
            .arms
            .iter()
            .filter(|arm| {
                matches!(&arm.pat, syn::Pat::Lit(value) if matches!(
                &value.lit, syn::Lit::Str(value) if value.value() == "s"))
            })
            .collect(),
        "s key map arm",
    )
}

fn function<'a>(ast: &'a Ast<'_>, name: &str) -> Result<&'a syn::ItemFn, String> {
    only(
        ast.file
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Fn(item) if item.sig.ident == name => Some(item),
                _ => None,
            })
            .collect(),
        name,
    )
}

const STRIP_CONTEXT_SUFFIX: &str = r#"{ s.strip_suffix("[editor]").unwrap_or(s) }"#;

const PARSE_SHORTCUT: &str = r#"{
    let clean = strip_context_suffix(s);
    let mut modifiers = egui::Modifiers::NONE;
    let mut key = None;
    for part in clean.split('+') {
        let p = part.trim().to_lowercase();
        match p.as_str() {
            "primary" | "cmd" | "command" => modifiers.command = true,
            "ctrl" => modifiers.ctrl = true,
            "shift" => modifiers.shift = true,
            "alt" | "option" => modifiers.alt = true,
            "mac_cmd" | "win" | "super" | "meta" => modifiers.mac_cmd = true,
            _ => {
                key = parse_key(&p);
            }
        }
    }
    key.map(|k| egui::KeyboardShortcut::new(modifiers, k))
}"#;

const PARSE_KEY: &str = r###"fn parse_key(s: &str) -> Option<egui::Key> {
    match s {
        "a" => Some(egui::Key::A),
        "b" => Some(egui::Key::B),
        "c" => Some(egui::Key::C),
        "d" => Some(egui::Key::D),
        "e" => Some(egui::Key::E),
        "f" => Some(egui::Key::F),
        "g" => Some(egui::Key::G),
        "h" => Some(egui::Key::H),
        "i" => Some(egui::Key::I),
        "j" => Some(egui::Key::J),
        "k" => Some(egui::Key::K),
        "l" => Some(egui::Key::L),
        "m" => Some(egui::Key::M),
        "n" => Some(egui::Key::N),
        "o" => Some(egui::Key::O),
        "p" => Some(egui::Key::P),
        "q" => Some(egui::Key::Q),
        "r" => Some(egui::Key::R),
        "s" => Some(egui::Key::S),
        "t" => Some(egui::Key::T),
        "u" => Some(egui::Key::U),
        "v" => Some(egui::Key::V),
        "w" => Some(egui::Key::W),
        "x" => Some(egui::Key::X),
        "y" => Some(egui::Key::Y),
        "z" => Some(egui::Key::Z),
        "0" => Some(egui::Key::Num0),
        "1" => Some(egui::Key::Num1),
        "2" => Some(egui::Key::Num2),
        "3" => Some(egui::Key::Num3),
        "4" => Some(egui::Key::Num4),
        "5" => Some(egui::Key::Num5),
        "6" => Some(egui::Key::Num6),
        "7" => Some(egui::Key::Num7),
        "8" => Some(egui::Key::Num8),
        "9" => Some(egui::Key::Num9),
        "," => Some(egui::Key::Comma),
        "." => Some(egui::Key::Period),
        "/" => Some(egui::Key::Slash),
        "\\" | "¥" => Some(egui::Key::Backslash),
        "-" => Some(egui::Key::Minus),
        "=" => Some(egui::Key::Equals),
        ";" | "semicolon" => Some(egui::Key::Semicolon),
        ":" | "colon" => Some(egui::Key::Colon),
        "{" => Some(egui::Key::OpenCurlyBracket),
        "}" => Some(egui::Key::CloseCurlyBracket),
        "[" => Some(egui::Key::OpenBracket),
        "]" => Some(egui::Key::CloseBracket),
        "`" => Some(egui::Key::Backtick),
        "@" => Some(egui::Key::OpenBracket),
        "^" => Some(egui::Key::Equals),
        "_" => Some(egui::Key::Minus),
        "space" => Some(egui::Key::Space),
        "enter" => Some(egui::Key::Enter),
        "esc" | "escape" => Some(egui::Key::Escape),
        "tab" => Some(egui::Key::Tab),
        "|" => Some(egui::Key::Pipe),
        "?" => Some(egui::Key::Questionmark),
        "!" => Some(egui::Key::Exclamationmark),
        "\"" | "'" | "quote" => Some(egui::Key::Quote),
        "backspace" => Some(egui::Key::Backspace),
        "delete" => Some(egui::Key::Delete),
        "up" => Some(egui::Key::ArrowUp),
        "down" => Some(egui::Key::ArrowDown),
        "left" => Some(egui::Key::ArrowLeft),
        "right" => Some(egui::Key::ArrowRight),
        _ => None,
    }
}"###;
