use crate::ElementKind;

#[derive(Debug, Default)]
pub struct Planning<'s> {
    pub closed: Option<Timestamp<'s>>,
    pub deadline: Option<Timestamp<'s>>,
    pub scheduled: Option<Timestamp<'s>>,
}

#[derive(Debug)]
pub struct Timestamp<'s> {
    pub raw: &'s str,
    pub start: TimestampStart<'s>,
    pub time: Option<Time>,
    pub end: Option<TimestampEnd>,
    pub repeater: Option<Repeater>,
    pub warning: Option<Warning>,
}

#[derive(Debug, Clone, Copy)]
pub enum TimestampStart<'s> {
    Active(Date),
    Inactive(Date),
    Diary(&'s str),
}

#[derive(Debug, Clone, Copy)]
pub enum TimestampEnd {
    Time(Time),
    Date(Date, Option<Time>),
}

#[derive(Debug, Clone, Copy)]
pub struct Date {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

#[derive(Debug, Clone, Copy)]
pub struct Time {
    pub hour: u8,
    pub minute: u8,
}

#[derive(Debug, Clone, Copy)]
pub struct Repeater {
    pub kind: RepeatKind,
    pub interval: Interval,
    pub deadline: Option<Interval>,
}

#[derive(Debug, Clone, Copy)]
pub enum RepeatKind {
    Cumulate,
    CatchUp,
    Restart,
}

#[derive(Debug, Clone, Copy)]
pub struct Warning {
    pub first_only: bool,
    pub interval: Interval,
}

#[derive(Debug, Clone, Copy)]
pub struct Interval {
    pub value: usize,
    pub unit: Unit,
}

#[derive(Debug, Clone, Copy)]
pub enum Unit {
    Hour,
    Day,
    Week,
    Month,
    Year,
}

fn interval(text: &str) -> Option<(Interval, &str)> {
    let n = text.bytes().take_while(u8::is_ascii_digit).count();
    let value = text[..n].parse().ok()?;
    let unit = match text.as_bytes().get(n)? {
        b'h' => Unit::Hour,
        b'd' => Unit::Day,
        b'w' => Unit::Week,
        b'm' => Unit::Month,
        b'y' => Unit::Year,
        _ => return None,
    };
    Some((Interval { value, unit }, &text[n + 1..]))
}

fn repeater(raw: &str) -> Option<Repeater> {
    raw.match_indices('+').find_map(|(i, _)| {
        let kind = if raw[..i].ends_with('+') {
            RepeatKind::CatchUp
        } else if raw[..i].ends_with('.') {
            RepeatKind::Restart
        } else {
            RepeatKind::Cumulate
        };
        let (period, tail) = interval(&raw[i + 1..])?;
        let deadline = tail.strip_prefix('/').and_then(interval).map(|(d, _)| d);
        Some(Repeater {
            kind,
            interval: period,
            deadline,
        })
    })
}

fn warning(raw: &str) -> Option<Warning> {
    raw.match_indices('-').find_map(|(i, _)| {
        let (interval, _) = interval(&raw[i + 1..])?;
        Some(Warning {
            first_only: raw[..i].ends_with('-'),
            interval,
        })
    })
}

fn time(text: &str) -> Option<(Time, &str)> {
    let n = text.bytes().take(2).take_while(u8::is_ascii_digit).count();
    let hour = text[..n].parse().ok()?;
    let (minutes, rest) = text[n..].strip_prefix(':')?.split_at_checked(2)?;
    if !minutes.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Some((
        Time {
            hour,
            minute: minutes.parse().ok()?,
        },
        rest,
    ))
}

fn times(tail: &str) -> (Option<Time>, Option<Time>) {
    let Some((start, rest)) = tail.split_ascii_whitespace().find_map(time) else {
        return (None, None);
    };
    let end = rest
        .strip_prefix('-')
        .and_then(time)
        .map(|(t, _)| t)
        .filter(|t| t.hour < 30 && t.minute < 60);
    (Some(start), end)
}

// Org validates the digit widths, not whether the date exists on the calendar.
fn dated(text: &str) -> Option<(Date, &str, &str)> {
    let body = text.strip_prefix(['<', '['])?;
    let (date, tail) = body.split_at_checked(10)?;
    if !date.bytes().enumerate().all(|(i, b)| match i {
        4 | 7 => b == b'-',
        _ => b.is_ascii_digit(),
    }) || !tail.starts_with([' ', '>', ']'])
    {
        return None;
    }
    let n = tail.find(['>', ']', '\n'])?;
    if tail.as_bytes()[n] == b'\n' {
        return None;
    }
    let date = Date {
        year: date[..4].parse().ok()?,
        month: date[5..7].parse().ok()?,
        day: date[8..].parse().ok()?,
    };
    Some((date, &tail[..n], &tail[n + 1..]))
}

pub(crate) fn timestamp(text: &str) -> Option<Timestamp<'_>> {
    if let Some(diary) = text.strip_prefix("<%%(") {
        let (body, tail) = diary.split_once('>')?;
        if body.contains('\n') {
            return None;
        }
        let close = body.rfind(')')?;
        if close == 0 {
            return None;
        }
        let (time, end) = times(&body[close + 1..]);
        return Some(Timestamp {
            raw: &text[..text.len() - tail.len()],
            start: TimestampStart::Diary(&text[3..close + 5]),
            time,
            end: end.map(TimestampEnd::Time),
            repeater: None,
            warning: None,
        });
    }
    let (date, info, mut tail) = dated(text)?;
    let start = if text.starts_with('<') {
        TimestampStart::Active(date)
    } else {
        TimestampStart::Inactive(date)
    };
    let (time, to) = times(info);
    let end = if let Some((date, info, after)) = tail.strip_prefix("--").and_then(dated) {
        tail = after;
        Some(TimestampEnd::Date(date, times(info).0))
    } else {
        to.map(TimestampEnd::Time)
    };
    let raw = &text[..text.len() - tail.len()];
    Some(Timestamp {
        raw,
        start,
        time,
        end,
        repeater: repeater(raw),
        warning: warning(raw),
    })
}

pub(crate) fn planning(line: &str) -> Option<Planning<'_>> {
    let key = line.split_once(':')?.0;
    if !["SCHEDULED", "DEADLINE", "CLOSED"]
        .iter()
        .any(|s| key.eq_ignore_ascii_case(s))
    {
        return None;
    }
    let mut result = Planning::default();
    for (i, _) in line.match_indices(':') {
        let prefix = &line[..i];
        let value = || timestamp(line[i + 1..].trim_start_matches([' ', '\t']));
        if prefix.ends_with("SCHEDULED") {
            result.scheduled = value();
        }
        if prefix.ends_with("DEADLINE") {
            result.deadline = value();
        }
        if prefix.ends_with("CLOSED") {
            result.closed = value();
        }
    }
    Some(result)
}

pub(crate) fn clock(line: &str) -> Option<ElementKind<'_>> {
    let (key, rest) = line.split_at_checked(6)?;
    if !key.eq_ignore_ascii_case("CLOCK:") || !rest.starts_with([' ', '\t']) {
        return None;
    }
    let rest = rest.trim_start_matches([' ', '\t']);
    let (stamp, duration) = if let Some((stamp, value)) = rest.rsplit_once("=>") {
        if !value.starts_with([' ', '\t']) || !(stamp.is_empty() || stamp.ends_with([' ', '\t'])) {
            return None;
        }
        let duration = value.trim_start_matches([' ', '\t']);
        let (h, m) = duration.split_once(':')?;
        if h.is_empty() || m.len() != 2 || !h.bytes().chain(m.bytes()).all(|b| b.is_ascii_digit()) {
            return None;
        }
        (stamp.trim_end_matches([' ', '\t']), Some(duration))
    } else {
        (rest, None)
    };
    let timestamp = if stamp.is_empty() && duration.is_some() {
        None
    } else {
        let ts = timestamp(stamp)?;
        if !stamp.starts_with('[')
            || !stamp.ends_with(']')
            || stamp != ts.raw
            || stamp.contains(['<', '>'])
            || stamp.contains("]--[") != duration.is_some()
        {
            return None;
        }
        Some(Box::new(ts))
    };
    Some(ElementKind::Clock {
        timestamp,
        duration,
    })
}
