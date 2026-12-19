use crate::{Call, ElementKind, ObjectKind, first_line, inline::balanced};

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

pub(crate) fn call(text: &str) -> Option<(ElementKind<'_>, usize)> {
    let (prefix, rest) = text
        .trim_start_matches([' ', '\t'])
        .split_at_checked("#+CALL:".len())?;
    if !prefix.eq_ignore_ascii_case("#+CALL:") {
        return None;
    }
    let rest = rest.trim_start_matches([' ', '\t']);
    let value = first_line(rest).trim_end_matches([' ', '\t', '\n']);
    let (name, tail) = rest.split_at(rest.find(['[', ']', '(', ')', '\n']).unwrap_or(rest.len()));
    let (inside_header, tail) = header(tail).unwrap_or((None, tail));
    let (arguments, tail) = match balanced(tail, '(', ')') {
        Some(group) => (&group[1..group.len() - 1], &tail[group.len()..]),
        None => ("", tail),
    };
    let last_line = first_line(tail);
    let end = last_line.trim();
    let call = (!name.is_empty()).then_some(Call {
        name,
        inside_header,
        arguments,
        end_header: (!end.is_empty()).then_some(end),
    });
    Some((
        ElementKind::BabelCall { value, call },
        text.len() - tail.len() + last_line.len(),
    ))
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
