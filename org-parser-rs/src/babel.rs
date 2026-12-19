use crate::{Call, ObjectKind, inline::balanced};

fn header(text: &str) -> Option<(Option<&str>, &str)> {
    if !text.starts_with('[') {
        return Some((None, text));
    }
    let group = balanced(text, '[', ']')?;
    Some((Some(&group[1..group.len() - 1]), &text[group.len()..]))
}

fn call_prefix(text: &str) -> Option<(Call<'_>, &str)> {
    let (name, rest) = text.split_at(text.find(['[', '(', ' ', '\t', '\n'])?);
    if name.is_empty() {
        return None;
    }
    let (inside_header, rest) = header(rest)?;
    let group = balanced(rest, '(', ')')?;
    let arguments = &group[1..group.len() - 1];
    Some((
        Call {
            name,
            inside_header,
            arguments,
            end_header: None,
        },
        &rest[group.len()..],
    ))
}

pub(crate) fn call(text: &str) -> Option<Call<'_>> {
    let (mut call, tail) = call_prefix(text)?;
    let tail = tail.trim();
    call.end_header = (!tail.is_empty()).then_some(tail);
    Some(call)
}

pub(crate) fn inline(text: &str) -> Option<(ObjectKind<'_>, usize)> {
    if let Some(rest) = text.strip_prefix("call_") {
        let (mut call, rest) = call_prefix(rest)?;
        let (end, tail) = header(rest)?;
        call.end_header = end;
        return Some((ObjectKind::InlineBabelCall(call), text.len() - tail.len()));
    }
    let rest = text.strip_prefix("src_")?;
    let (language, rest) = rest.split_at(rest.find(['[', '{', ' ', '\t', '\n'])?);
    if language.is_empty() {
        return None;
    }
    let (headers, rest) = header(rest)?;
    let group = balanced(rest, '{', '}')?;
    let value = &group[1..group.len() - 1];
    Some((
        ObjectKind::InlineSrcBlock {
            language,
            headers,
            value,
        },
        text.len() - rest.len() + group.len(),
    ))
}
