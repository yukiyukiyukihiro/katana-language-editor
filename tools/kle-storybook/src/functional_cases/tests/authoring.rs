use super::TestResult;

mod fixture;
mod inline_disabled;

/* WHY: 実行結果から期待を生成しないため、固定版KatanAの本文と方向付きbyte選択を各controlのIDに固定する。 */
macro_rules! authoring_cases {
    ($route:ident; $( $name:ident: $id:literal => ($text:literal, $anchor:literal, $focus:literal); )+) => {
        $(
            #[test]
            fn $name() -> TestResult {
                fixture::check(
                    fixture::Route::$route,
                    $id,
                    $text,
                    ($anchor, $focus),
                )
            }
        )+
    };
}

authoring_cases! { Floating;
    actual_floating_italic_history: "italic" => ("*日x本x\n⭐️ / ☆\n*", 1, 23);
    actual_floating_strikethrough_history: "strikethrough" => ("~~日x本x\n⭐️ / ☆\n~~", 2, 24);
    actual_floating_inline_code_history: "inline_code" => ("`日x本x\n⭐️ / ☆\n`", 1, 23);
    actual_floating_heading1_history: "heading1" => ("# 日x本x\n⭐️ / ☆\n", 2, 2);
    actual_floating_heading2_history: "heading2" => ("## 日x本x\n⭐️ / ☆\n", 3, 3);
    actual_floating_heading3_history: "heading3" => ("### 日x本x\n⭐️ / ☆\n", 4, 4);
    actual_floating_bullet_list_history: "bullet_list" => ("- 日x本x\n- ⭐️ / ☆", 2, 25);
    actual_floating_numbered_list_history: "numbered_list" => ("1. 日x本x\n2. ⭐️ / ☆", 3, 27);
    actual_floating_blockquote_history: "blockquote" => ("> 日x本x\n> ⭐️ / ☆", 2, 25);
}

authoring_cases! { Code;
    actual_floating_code_text_history: "code_text" => ("```text\n日x本x\n⭐️ / ☆\n\n```", 8, 30);
    actual_floating_code_markdown_history: "code_markdown" => ("```markdown\n日x本x\n⭐️ / ☆\n\n```", 12, 34);
    actual_floating_code_bash_history: "code_bash" => ("```bash\n日x本x\n⭐️ / ☆\n\n```", 8, 30);
    actual_floating_code_zsh_history: "code_zsh" => ("```zsh\n日x本x\n⭐️ / ☆\n\n```", 7, 29);
    actual_floating_code_mermaid_history: "code_mermaid" => ("```mermaid\n日x本x\n⭐️ / ☆\n\n```", 11, 33);
    actual_floating_code_drawio_history: "code_drawio" => ("```drawio\n日x本x\n⭐️ / ☆\n\n```", 10, 32);
    actual_floating_code_plantuml_history: "code_plantuml" => ("```plantuml\n日x本x\n⭐️ / ☆\n\n```", 12, 34);
    actual_floating_code_json_history: "code_json" => ("```json\n日x本x\n⭐️ / ☆\n\n```", 8, 30);
    actual_floating_code_yaml_history: "code_yaml" => ("```yaml\n日x本x\n⭐️ / ☆\n\n```", 8, 30);
    actual_floating_code_toml_history: "code_toml" => ("```toml\n日x本x\n⭐️ / ☆\n\n```", 8, 30);
    actual_floating_code_rust_history: "code_rust" => ("```rust\n日x本x\n⭐️ / ☆\n\n```", 8, 30);
    actual_floating_code_typescript_history: "code_typescript" => ("```typescript\n日x本x\n⭐️ / ☆\n\n```", 14, 36);
    actual_floating_code_javascript_history: "code_javascript" => ("```javascript\n日x本x\n⭐️ / ☆\n\n```", 14, 36);
    actual_floating_code_python_history: "code_python" => ("```python\n日x本x\n⭐️ / ☆\n\n```", 10, 32);
    actual_floating_code_html_history: "code_html" => ("```html\n日x本x\n⭐️ / ☆\n\n```", 8, 30);
    actual_floating_code_css_history: "code_css" => ("```css\n日x本x\n⭐️ / ☆\n\n```", 7, 29);
    actual_floating_code_sql_history: "code_sql" => ("```sql\n日x本x\n⭐️ / ☆\n\n```", 7, 29);
}

authoring_cases! { Context;
    actual_context_bold_history: "bold" => ("**日x本x\n⭐️ / ☆\n**", 2, 24);
    actual_context_italic_history: "italic" => ("*日x本x\n⭐️ / ☆\n*", 1, 23);
    actual_context_strikethrough_history: "strikethrough" => ("~~日x本x\n⭐️ / ☆\n~~", 2, 24);
    actual_context_inline_code_history: "inline_code" => ("`日x本x\n⭐️ / ☆\n`", 1, 23);
    actual_context_horizontal_rule_history: "horizontal_rule" => ("\n---\n日x本x\n⭐️ / ☆\n", 5, 5);
    actual_context_insert_link_history: "insert_link" => ("[日x本x\n⭐️ / ☆\n](url)", 1, 23);
    actual_context_insert_table_history: "insert_table" => (
        "| Header 1 | Header 2 | Header 3 |\n| -------- | -------- | -------- |\n| Cell 1   | Cell 2   | Cell 3   |\n日x本x\n⭐️ / ☆\n", 105, 105);
}
