mod html;

pub fn export_html(source: &str) -> Result<String, org_parser_rs::ParseError> {
    let doc = org_parser_rs::try_parse(source)?;
    Ok(html::render(&doc))
}
