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
