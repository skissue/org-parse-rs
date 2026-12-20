mod html;

pub fn export_html(source: &str) -> Result<String, org_parser_rs::ParseError> {
    let doc = org_parser_rs::try_parse(source)?;
    Ok(html::render(&doc))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn render_editor(source: &str) -> Result<String, wasm_bindgen::JsError> {
    Ok(export_html(source)?)
}
