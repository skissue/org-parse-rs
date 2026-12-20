use crate::{Count, ElementKind};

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
    pub repeater: Option<Repeater<'s>>,
    pub warning: Option<Warning<'s>>,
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
    /// A diary followed by `--<date>` has a date range but no end date
    /// fields. Only the diary expression can supply an end time.
    DiaryRange(Option<Time>),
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
pub struct Repeater<'s> {
    pub kind: RepeatKind,
    pub interval: Interval<'s>,
    pub deadline: Option<Interval<'s>>,
}

#[derive(Debug, Clone, Copy)]
pub enum RepeatKind {
    Cumulate,
    CatchUp,
    Restart,
}

#[derive(Debug, Clone, Copy)]
pub struct Warning<'s> {
    pub first_only: bool,
    pub interval: Interval<'s>,
}

#[derive(Debug, Clone, Copy)]
pub struct Interval<'s> {
    pub value: Count<'s>,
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

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Case {
    Exact,
    Fold,
}

fn interval(text: &str, case: Case) -> Option<(Interval<'_>, &str)> {
    let (value, tail) = Count::parse_prefix(text)?;
    let unit = match tail.as_bytes().first()? {
        b'h' => Unit::Hour,
        b'd' => Unit::Day,
        b'w' => Unit::Week,
        b'm' => Unit::Month,
        b'y' => Unit::Year,
        // Org folds the search, but dispatches on the original character.
        b'H' | b'D' | b'W' | b'M' | b'Y' if case == Case::Fold => Unit::Year,
        _ => return None,
    };
    Some((Interval { value, unit }, &tail[1..]))
}

fn repeater(raw: &str, case: Case) -> Option<Repeater<'_>> {
    raw.match_indices('+').find_map(|(i, _)| {
        let kind = if raw[..i].ends_with('+') {
            RepeatKind::CatchUp
        } else if raw[..i].ends_with('.') {
            RepeatKind::Restart
        } else {
            RepeatKind::Cumulate
        };
        let (period, tail) = interval(&raw[i + 1..], case)?;
        let deadline = tail
            .strip_prefix('/')
            .and_then(|s| interval(s, case))
            .map(|(d, _)| d);
        Some(Repeater {
            kind,
            interval: period,
            deadline,
        })
    })
}

fn warning(raw: &str, case: Case) -> Option<Warning<'_>> {
    raw.match_indices('-').find_map(|(i, _)| {
        let (interval, _) = interval(&raw[i + 1..], case)?;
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

fn date_time(info: &str) -> Option<Time> {
    let info = info.trim_start_matches(' ');
    let after_day =
        info.trim_start_matches(|c: char| !c.is_ascii_digit() && !"]+>\r\n -".contains(c));
    if info.len() != after_day.len() && !after_day.starts_with(' ') {
        return None;
    }
    time(after_day.trim_start_matches(' ')).map(|(t, _)| t)
}

// Unlike a date's time field, ranges and diary times are searched for
// anywhere in the suffix, and constrain the hour and minute digits.
fn clock_times(info: &str) -> impl Iterator<Item = (Time, Option<Time>)> {
    fn valid(s: &str) -> Option<(Time, &str)> {
        time(s).filter(|(t, _)| t.hour < 30 && t.minute < 60)
    }
    info.match_indices(|c: char| c.is_ascii_digit())
        .filter_map(|(i, _)| {
            let (start, tail) = valid(&info[i..])?;
            let end = tail.strip_prefix('-').and_then(valid).map(|(t, _)| t);
            Some((start, end))
        })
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

/// Openers before the same `>` or newline share the final `)` and time
/// fields, even when a `]` ends the first timestamp's raw value early.
pub(crate) struct DiaryTail<'s> {
    suffix: &'s str,
    time: Option<Time>,
    end: Option<Time>,
}

fn diary_tail(diary: &str) -> Option<DiaryTail<'_>> {
    let limit = diary.find(['>', '\n'])?;
    if diary.as_bytes()[limit] == b'\n' {
        return None;
    }
    let body = &diary[..limit];
    let suffix = &body[body.rfind(')')?..];
    let (time, end) = clock_times(&suffix[1..]).next().unzip();
    Some(DiaryTail {
        suffix,
        time,
        end: end.flatten(),
    })
}

pub(crate) fn timestamp<'s>(
    text: &'s str,
    cache: &mut Option<Option<DiaryTail<'s>>>,
    case: Case,
) -> Option<Timestamp<'s>> {
    if let Some(diary) = text.strip_prefix("<%%(") {
        let fields = cache.get_or_insert_with(|| diary_tail(diary)).as_ref()?;
        let close = diary.substr_range(fields.suffix)?.start;
        if close == 0 {
            return None;
        }
        let mut tail = &diary[diary.find(['>', ']'])? + 1..];
        let end = if let Some((_, _, after)) = tail.strip_prefix("--").and_then(dated) {
            tail = after;
            Some(TimestampEnd::DiaryRange(fields.end))
        } else {
            fields.end.map(TimestampEnd::Time)
        };
        return Some(Timestamp {
            raw: &text[..text.len() - tail.len()],
            start: TimestampStart::Diary(&text[3..close + 5]),
            time: fields.time,
            end,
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
    let time = date_time(info);
    let to = clock_times(info).find_map(|(_, end)| end);
    let end = if let Some((date, info, after)) = tail.strip_prefix("--").and_then(dated) {
        tail = after;
        Some(TimestampEnd::Date(date, date_time(info).or(to)))
    } else {
        to.map(TimestampEnd::Time)
    };
    let raw = &text[..text.len() - tail.len()];
    Some(Timestamp {
        raw,
        start,
        time,
        end,
        repeater: repeater(raw, case),
        warning: warning(raw, case),
    })
}

pub(crate) fn planning(line: &str, case: Case) -> Option<Box<Planning<'_>>> {
    const KEYS: [&str; 3] = ["SCHEDULED", "DEADLINE", "CLOSED"];
    let key = line.trim_start_matches([' ', '\t']).split_once(':')?.0;
    if !KEYS.iter().any(|s| key.eq_ignore_ascii_case(s)) {
        return None;
    }
    let mut result = Box::<Planning>::default();
    for (i, _) in line.match_indices(':') {
        let Some(key) = KEYS.iter().find_map(|&word| {
            let key = line.get(i.checked_sub(word.len())?..i)?;
            (key == word || case == Case::Fold && key.eq_ignore_ascii_case(word)).then_some(key)
        }) else {
            continue;
        };
        // The heading search also finds mixed-case keywords. Only the exact
        // spellings select scheduled or deadline; all other matches set closed.
        let slot = match key {
            "SCHEDULED" => &mut result.scheduled,
            "DEADLINE" => &mut result.deadline,
            _ => &mut result.closed,
        };
        *slot = timestamp(
            line[i + 1..].trim_start_matches([' ', '\t']),
            &mut None,
            case,
        );
    }
    Some(result)
}

// The clock line recognizer can extend a spaced date through the last
// bracket, even when the timestamp object itself ends earlier.
fn inactive(text: &str) -> bool {
    text.starts_with('[')
        && text.ends_with(']')
        && (text.len() == 12 || text.as_bytes().get(11) == Some(&b' '))
        && dated(text).is_some()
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
    if duration.is_some() {
        if !stamp.is_empty()
            && !stamp
                .match_indices("]--[")
                .any(|(i, _)| inactive(&stamp[..=i]) && inactive(&stamp[i + 3..]))
        {
            return None;
        }
    } else if !inactive(stamp) {
        return None;
    }
    Some(ElementKind::Clock {
        timestamp: timestamp(stamp, &mut None, Case::Fold).map(Box::new),
        duration,
    })
}
