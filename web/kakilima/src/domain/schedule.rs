//! Spot schedules (PLAN-02 AT2-13, KPT-142, C3-04): rows of (ISO day, start, end) in the stall's
//! wall-clock time. `end <= start` means the row runs past midnight into the next day; a row is
//! always shorter than 24 hours because `start == end` is refused.
//!
//! Stored one row per day (`tbm_seller_spot_schedules`); requests and responses group days that
//! share the same hours (`{"days": [1,2,3,4,5], "start": "16:00", "end": "21:00"}`).

use jiff::civil::Date;
use jiff::{SignedDuration, Timestamp};

use crate::domain::params::TimeOfDay;
use crate::domain::timezone::SellerTimezone;

/// E50: rows per request (two per day is already generous).
pub const MAX_INPUT_ROWS: usize = 14;

/// AT3-12: shown when a spot has no schedule.
pub const NO_SCHEDULE_LABEL: &str = "Jadwal tidak tetap";

const MINUTES_PER_DAY: u32 = 1440;
const MINUTES_PER_WEEK: u32 = 7 * MINUTES_PER_DAY;

const DAY_SHORT: [&str; 7] = ["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"];
const DAY_FULL: [&str; 7] = ["Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu", "Minggu"];

/// One stored row: the day it starts on (1 = Monday … 7 = Sunday) and its wall-clock hours.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Entry {
    day: u8,
    start: TimeOfDay,
    end: TimeOfDay,
}

impl Entry {
    pub fn new(day: u8, start: TimeOfDay, end: TimeOfDay) -> Result<Self, ScheduleError> {
        if !(1..=7).contains(&day) {
            return Err(ScheduleError::DayOutOfRange);
        }
        if start == end {
            return Err(ScheduleError::SameStartAndEnd);
        }
        Ok(Self { day, start, end })
    }

    pub fn day(self) -> u8 {
        self.day
    }

    pub fn start(self) -> TimeOfDay {
        self.start
    }

    pub fn end(self) -> TimeOfDay {
        self.end
    }

    pub fn crosses_midnight(self) -> bool {
        self.end <= self.start
    }

    pub fn duration_minutes(self) -> u32 {
        let (start, end) = (u32::from(self.start.minutes()), u32::from(self.end.minutes()));
        if end > start {
            end - start
        } else {
            end + MINUTES_PER_DAY - start
        }
    }

    /// Minutes after Monday 00:00; the end may pass the end of the week.
    fn week_interval(self) -> (u32, u32) {
        let start = u32::from(self.day - 1) * MINUTES_PER_DAY + u32::from(self.start.minutes());
        (start, start + self.duration_minutes())
    }

    /// The UTC interval of this row when it starts on `date` (a local date in `zone`).
    fn occurrence(self, date: Date, zone: SellerTimezone) -> (Timestamp, Timestamp) {
        let minutes = self.start.minutes();
        let local = date.at((minutes / 60) as i8, (minutes % 60) as i8, 0, 0);
        let start = zone.to_utc(local);
        (
            start,
            start + SignedDuration::from_mins(i64::from(self.duration_minutes())),
        )
    }
}

/// One row as sent to E50 / W14, before validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowInput<'a> {
    pub days: &'a [u8],
    pub start: &'a str,
    pub end: &'a str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ScheduleError {
    #[error("too many schedule rows")]
    TooManyRows,
    #[error("a row has no day")]
    NoDays,
    #[error("day must be 1..7")]
    DayOutOfRange,
    #[error("time must be HH:MM")]
    TimeInvalid,
    #[error("start and end are equal")]
    SameStartAndEnd,
    /// Two rows share time on this day (1..7, the day the shared time begins).
    #[error("rows overlap")]
    Overlap(u8),
}

impl ScheduleError {
    /// `errors.schedules` (422 `DATA_TIDAK_VALID`).
    pub fn message(self) -> String {
        match self {
            Self::TooManyRows => format!("Jadwal paling banyak {MAX_INPUT_ROWS} baris."),
            Self::NoDays => "Pilih minimal satu hari.".to_owned(),
            Self::DayOutOfRange => "Hari tidak valid.".to_owned(),
            Self::TimeInvalid => "Jam tidak valid.".to_owned(),
            Self::SameStartAndEnd => "Jam mulai dan jam selesai tidak boleh sama.".to_owned(),
            Self::Overlap(day) => format!("Jam bertumpuk pada hari {}.", day_full(day)),
        }
    }
}

/// E50: expands grouped rows into stored entries (duplicate days in a row are merged) and
/// rejects rows that share time, including the part of a row that runs past midnight and the
/// wrap from Sunday night into Monday.
pub fn parse_rows(rows: &[RowInput<'_>]) -> Result<Vec<Entry>, ScheduleError> {
    if rows.len() > MAX_INPUT_ROWS {
        return Err(ScheduleError::TooManyRows);
    }

    let mut entries = Vec::new();
    for row in rows {
        if row.days.is_empty() {
            return Err(ScheduleError::NoDays);
        }
        let start = TimeOfDay::parse(row.start.trim()).ok_or(ScheduleError::TimeInvalid)?;
        let end = TimeOfDay::parse(row.end.trim()).ok_or(ScheduleError::TimeInvalid)?;
        let mut days = row.days.to_vec();
        days.sort_unstable();
        days.dedup();
        for day in days {
            entries.push(Entry::new(day, start, end)?);
        }
    }

    if let Some(day) = first_overlap(&entries) {
        return Err(ScheduleError::Overlap(day));
    }
    entries.sort();
    Ok(entries)
}

/// Minute of the week (0 = Monday 00:00) at which two entries start sharing time, if they do.
/// Rows past midnight continue into the next day and Sunday night wraps into Monday; rows that
/// only touch (one ends 10:00, the other starts 10:00) do not overlap.
fn overlap_start(a: Entry, b: Entry) -> Option<u32> {
    let (a_start, a_end) = a.week_interval();
    let (b_start, b_end) = b.week_interval();
    let mut earliest: Option<u32> = None;
    for shift in [0, MINUTES_PER_WEEK] {
        for (x_start, x_end, y_start, y_end) in [
            (a_start, a_end, b_start + shift, b_end + shift),
            (b_start, b_end, a_start + shift, a_end + shift),
        ] {
            if x_start < y_end && y_start < x_end {
                let begins = x_start.max(y_start) % MINUTES_PER_WEEK;
                earliest = Some(earliest.map_or(begins, |e| e.min(begins)));
            }
        }
    }
    earliest
}

fn day_of_minute(minute: u32) -> u8 {
    (minute / MINUTES_PER_DAY) as u8 + 1
}

/// The day on which the earliest shared time between two entries begins.
fn first_overlap(entries: &[Entry]) -> Option<u8> {
    entries
        .iter()
        .enumerate()
        .flat_map(|(i, a)| entries[i + 1..].iter().filter_map(|b| overlap_start(*a, *b)))
        .min()
        .map(day_of_minute)
}

/// Another spot of the same stall with its schedule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OtherSpot<'a> {
    pub id: i64,
    pub name: &'a str,
    pub entries: &'a [Entry],
}

/// E50 `warnings[]` (AT2-13): a new row sharing time with another spot's row is saved anyway.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warning {
    /// Day (1..7) on which the shared time begins.
    pub day: u8,
    pub other_spot_id: i64,
    pub other_spot_name: String,
    /// The other spot's row.
    pub start: TimeOfDay,
    pub end: TimeOfDay,
}

impl Warning {
    pub fn day_label(&self) -> &'static str {
        day_full(self.day)
    }

    /// "Minggu bertumpuk dengan jadwal di Depan SDN 3 (18.00–02.00)."
    pub fn message(&self) -> String {
        format!(
            "{} bertumpuk dengan jadwal di {} ({}).",
            self.day_label(),
            self.other_spot_name,
            hours_label(self.start, self.end)
        )
    }
}

/// One warning per (other spot row, day) pair, ordered by day, then spot, then start.
pub fn cross_spot_warnings(entries: &[Entry], others: &[OtherSpot<'_>]) -> Vec<Warning> {
    let mut warnings: Vec<Warning> = Vec::new();
    for other in others {
        for theirs in other.entries {
            for ours in entries {
                let Some(minute) = overlap_start(*ours, *theirs) else {
                    continue;
                };
                let warning = Warning {
                    day: day_of_minute(minute),
                    other_spot_id: other.id,
                    other_spot_name: other.name.to_owned(),
                    start: theirs.start,
                    end: theirs.end,
                };
                if !warnings.contains(&warning) {
                    warnings.push(warning);
                }
            }
        }
    }
    warnings.sort_by_key(|w| (w.day, w.other_spot_id, w.start));
    warnings
}

/// Entries sharing the same hours, as returned by E46 / E31 (`days` ascending).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub days: Vec<u8>,
    pub start: TimeOfDay,
    pub end: TimeOfDay,
}

impl Group {
    pub fn crosses_midnight(&self) -> bool {
        self.end <= self.start
    }

    pub fn days_label(&self) -> String {
        days_label(&self.days)
    }

    /// "Sen–Jum 16.00–21.00"
    pub fn label(&self) -> String {
        format!("{} {}", self.days_label(), hours_label(self.start, self.end))
    }
}

/// Groups by hours, ordered by first day then start time.
pub fn group(entries: &[Entry]) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    for entry in entries {
        match groups.iter_mut().find(|g| g.start == entry.start && g.end == entry.end) {
            Some(group) => group.days.push(entry.day),
            None => groups.push(Group {
                days: vec![entry.day],
                start: entry.start,
                end: entry.end,
            }),
        }
    }
    for group in &mut groups {
        group.days.sort_unstable();
        group.days.dedup();
    }
    groups.sort_by_key(|g| (g.days[0], g.start));
    groups
}

/// `schedule_label`: "Sen–Jum 16.00–21.00 · Sab 18.00–02.00", or [`NO_SCHEDULE_LABEL`].
pub fn summary_label(entries: &[Entry]) -> String {
    let groups = group(entries);
    if groups.is_empty() {
        return NO_SCHEDULE_LABEL.to_owned();
    }
    groups.iter().map(Group::label).collect::<Vec<_>>().join(" · ")
}

/// "Setiap hari", "Sen–Jum", "Sab, Min", "Sen, Rab, Jum". Runs of three or more days use a dash.
pub fn days_label(days: &[u8]) -> String {
    let mut days: Vec<u8> = days.iter().copied().filter(|d| (1..=7).contains(d)).collect();
    days.sort_unstable();
    days.dedup();
    if days.len() == 7 {
        return "Setiap hari".to_owned();
    }

    let mut parts = Vec::new();
    let mut i = 0;
    while i < days.len() {
        let mut j = i;
        while j + 1 < days.len() && days[j + 1] == days[j] + 1 {
            j += 1;
        }
        if j - i >= 2 {
            parts.push(format!("{}–{}", day_short(days[i]), day_short(days[j])));
        } else {
            parts.extend(days[i..=j].iter().map(|d| day_short(*d).to_owned()));
        }
        i = j + 1;
    }
    parts.join(", ")
}

/// "16.00–21.00"
pub fn hours_label(start: TimeOfDay, end: TimeOfDay) -> String {
    format!("{}–{}", clock(start), clock(end))
}

/// "16.00" (Indonesian style, dot separator).
pub fn clock(time: TimeOfDay) -> String {
    format!("{:02}.{:02}", time.minutes() / 60, time.minutes() % 60)
}

pub fn day_short(day: u8) -> &'static str {
    DAY_SHORT[usize::from(day.clamp(1, 7) - 1)]
}

pub fn day_full(day: u8) -> &'static str {
    DAY_FULL[usize::from(day.clamp(1, 7) - 1)]
}

/// A concrete occurrence of an entry, in UTC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Occurrence {
    pub entry: Entry,
    pub start: Timestamp,
    pub end: Timestamp,
}

fn iso_day(date: Date) -> u8 {
    date.weekday().to_monday_one_offset() as u8
}

/// AT2-53 "jadwal mencakup sekarang": the entry whose occurrence contains `now` in the stall's
/// zone (`start <= now < end`), including yesterday's row that runs past midnight.
pub fn covering(entries: &[Entry], now: Timestamp, zone: SellerTimezone) -> Option<Occurrence> {
    let today = zone.local(now).date();
    let yesterday = today.yesterday().ok();
    entries.iter().find_map(|entry| {
        [Some(today), yesterday]
            .into_iter()
            .flatten()
            .filter(|date| iso_day(*date) == entry.day)
            .map(|date| entry.occurrence(date, zone))
            .find(|(start, end)| *start <= now && now < *end)
            .map(|(start, end)| Occurrence {
                entry: *entry,
                start,
                end,
            })
    })
}

/// E30 `schedule_today` / E31 `is_today`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Today {
    pub label: String,
    pub is_now: bool,
}

/// Rows that start today (stall time), or yesterday's overnight row still running, as
/// "Hari ini 06.00–10.00"; `None` when the spot has nothing today.
pub fn today(entries: &[Entry], now: Timestamp, zone: SellerTimezone) -> Option<Today> {
    let day = iso_day(zone.local(now).date());
    let current = covering(entries, now, zone);
    let mut rows: Vec<Entry> = entries.iter().copied().filter(|e| e.day == day).collect();
    rows.sort_by_key(|e| e.start);
    if let Some(occurrence) = current.filter(|o| o.entry.day != day) {
        rows.insert(0, occurrence.entry);
    }
    if rows.is_empty() {
        return None;
    }
    let hours: Vec<String> = rows.iter().map(|e| hours_label(e.start, e.end)).collect();
    Some(Today {
        label: format!("Hari ini {}", hours.join(", ")),
        is_now: current.is_some(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(text: &str) -> TimeOfDay {
        TimeOfDay::parse(text).unwrap()
    }

    fn row<'a>(days: &'a [u8], start: &'a str, end: &'a str) -> RowInput<'a> {
        RowInput { days, start, end }
    }

    fn utc(text: &str) -> Timestamp {
        text.parse().unwrap()
    }

    /// Wall-clock time in WIB (UTC+7), e.g. `wib("2027-01-02T23:00")` (a Saturday).
    fn wib(local: &str) -> Timestamp {
        utc(&format!("{local}:00+07:00"))
    }

    #[test]
    fn rows_expand_per_day_and_merge_duplicate_days() {
        let entries = parse_rows(&[row(&[5, 1, 1, 3], "16:00", "21:00")]).unwrap();
        assert_eq!(entries.iter().map(|e| e.day()).collect::<Vec<_>>(), vec![1, 3, 5]);
        assert!(entries.iter().all(|e| e.start() == t("16:00") && e.end() == t("21:00")));
    }

    #[test]
    fn empty_list_clears_the_schedule() {
        assert_eq!(parse_rows(&[]), Ok(vec![]));
        assert_eq!(summary_label(&[]), "Jadwal tidak tetap");
    }

    #[test]
    fn invalid_rows_are_rejected() {
        assert_eq!(parse_rows(&[row(&[], "06:00", "10:00")]), Err(ScheduleError::NoDays));
        assert_eq!(
            parse_rows(&[row(&[0], "06:00", "10:00")]),
            Err(ScheduleError::DayOutOfRange)
        );
        assert_eq!(
            parse_rows(&[row(&[8], "06:00", "10:00")]),
            Err(ScheduleError::DayOutOfRange)
        );
        for (start, end) in [
            ("6:00", "10:00"),
            ("24:00", "10:00"),
            ("06:60", "10:00"),
            ("06.00", "10:00"),
            ("", ""),
        ] {
            assert_eq!(
                parse_rows(&[row(&[1], start, end)]),
                Err(ScheduleError::TimeInvalid),
                "{start}"
            );
        }
        // U2-12: start = end.
        assert_eq!(
            parse_rows(&[row(&[1], "06:00", "06:00")]),
            Err(ScheduleError::SameStartAndEnd)
        );
        let too_many: Vec<RowInput<'_>> = (0..15).map(|_| row(&[1], "06:00", "07:00")).collect();
        assert_eq!(parse_rows(&too_many), Err(ScheduleError::TooManyRows));
    }

    #[test]
    fn surrounding_whitespace_in_times_is_ignored() {
        assert!(parse_rows(&[row(&[1], " 06:00 ", "10:00 ")]).is_ok());
    }

    #[test]
    fn overnight_rows_are_allowed_and_last_under_24_hours() {
        let entries = parse_rows(&[row(&[6], "18:00", "02:00")]).unwrap();
        assert!(entries[0].crosses_midnight());
        assert_eq!(entries[0].duration_minutes(), 8 * 60);

        let almost_day = Entry::new(1, t("06:00"), t("05:59")).unwrap();
        assert_eq!(almost_day.duration_minutes(), 1439);
        assert!(!Entry::new(1, t("06:00"), t("10:00")).unwrap().crosses_midnight());
    }

    #[test]
    fn overlapping_rows_on_the_same_day_are_rejected() {
        // U2-12: two rows overlapping on Monday.
        assert_eq!(
            parse_rows(&[row(&[1, 2], "06:00", "10:00"), row(&[1], "09:00", "12:00")]),
            Err(ScheduleError::Overlap(1))
        );
        assert_eq!(
            parse_rows(&[row(&[3], "06:00", "10:00"), row(&[3], "06:00", "10:00")]),
            Err(ScheduleError::Overlap(3))
        );
        assert_eq!(ScheduleError::Overlap(6).message(), "Jam bertumpuk pada hari Sabtu.");
    }

    #[test]
    fn touching_rows_do_not_overlap() {
        assert!(parse_rows(&[row(&[1], "06:00", "10:00"), row(&[1], "10:00", "12:00")]).is_ok());
        assert!(parse_rows(&[row(&[6], "18:00", "02:00"), row(&[7], "02:00", "06:00")]).is_ok());
    }

    #[test]
    fn the_overnight_part_counts_on_the_next_day() {
        // Saturday 18:00–02:00 runs into Sunday 00:00–02:00.
        assert_eq!(
            parse_rows(&[row(&[6], "18:00", "02:00"), row(&[7], "01:00", "05:00")]),
            Err(ScheduleError::Overlap(7))
        );
        // Sunday night wraps into Monday morning.
        assert_eq!(
            parse_rows(&[row(&[7], "22:00", "03:00"), row(&[1], "02:00", "06:00")]),
            Err(ScheduleError::Overlap(1))
        );
        // A row nearly 24 h long collides with the next day's row.
        assert_eq!(
            parse_rows(&[row(&[2], "06:00", "05:00"), row(&[3], "04:00", "07:00")]),
            Err(ScheduleError::Overlap(3))
        );
    }

    #[test]
    fn different_days_with_the_same_hours_are_fine() {
        assert!(parse_rows(&[row(&[1, 2, 3, 4, 5], "06:00", "10:00"), row(&[6], "07:00", "12:00")]).is_ok());
    }

    #[test]
    fn days_labels_use_dashes_for_runs_of_three() {
        assert_eq!(days_label(&[1, 2, 3, 4, 5]), "Sen–Jum");
        assert_eq!(days_label(&[1, 2, 3, 4, 5, 6, 7]), "Setiap hari");
        assert_eq!(days_label(&[6, 7]), "Sab, Min");
        assert_eq!(days_label(&[1, 3, 5]), "Sen, Rab, Jum");
        assert_eq!(days_label(&[1, 2, 3, 5, 6]), "Sen–Rab, Jum, Sab");
        assert_eq!(days_label(&[6]), "Sab");
        assert_eq!(days_label(&[]), "");
    }

    #[test]
    fn groups_combine_days_with_equal_hours() {
        let entries = parse_rows(&[row(&[6], "18:00", "02:00"), row(&[1, 2, 3, 4, 5], "16:00", "21:00")]).unwrap();
        let groups = group(&entries);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].days, vec![1, 2, 3, 4, 5]);
        assert!(!groups[0].crosses_midnight());
        assert!(groups[1].crosses_midnight());
        assert_eq!(summary_label(&entries), "Sen–Jum 16.00–21.00 · Sab 18.00–02.00");
    }

    #[test]
    fn covering_finds_the_row_running_now_in_the_stall_zone() {
        let entries = parse_rows(&[row(&[1, 2, 3, 4, 5], "16:00", "21:00")]).unwrap();
        // 2027-01-04 is a Monday.
        let hit = covering(&entries, wib("2027-01-04T17:00"), SellerTimezone::Wib).unwrap();
        assert_eq!(hit.end, wib("2027-01-04T21:00"));
        assert_eq!(hit.start, wib("2027-01-04T16:00"));
        assert!(covering(&entries, wib("2027-01-04T21:00"), SellerTimezone::Wib).is_none());
        assert!(covering(&entries, wib("2027-01-04T15:59"), SellerTimezone::Wib).is_none());
        // Saturday: no row.
        assert!(covering(&entries, wib("2027-01-02T17:00"), SellerTimezone::Wib).is_none());
    }

    #[test]
    fn covering_follows_the_overnight_row_into_the_next_day() {
        // U2-39: Saturday 18:00–02:00, chosen at 23:00 and at 01:00 Sunday.
        let entries = parse_rows(&[row(&[6], "18:00", "02:00")]).unwrap();
        let late = covering(&entries, wib("2027-01-02T23:00"), SellerTimezone::Wib).unwrap();
        assert_eq!(late.end, wib("2027-01-03T02:00"));
        let after_midnight = covering(&entries, wib("2027-01-03T01:00"), SellerTimezone::Wib).unwrap();
        assert_eq!(after_midnight.end, wib("2027-01-03T02:00"));
        assert!(covering(&entries, wib("2027-01-03T02:00"), SellerTimezone::Wib).is_none());
    }

    #[test]
    fn covering_uses_the_stall_zone_not_utc() {
        // Monday 06:00–10:00 WITA = Sunday 22:00 – Monday 02:00 UTC.
        let entries = parse_rows(&[row(&[1], "06:00", "10:00")]).unwrap();
        let at = utc("2027-01-03T23:00:00Z"); // Monday 07:00 WITA, still Sunday in UTC.
        assert!(covering(&entries, at, SellerTimezone::Wita).is_some());
        assert!(covering(&entries, at, SellerTimezone::Wib).is_some()); // Monday 06:00 WIB
        assert!(covering(&entries, utc("2027-01-03T22:30:00Z"), SellerTimezone::Wib).is_none());
    }

    #[test]
    fn today_lists_rows_starting_today_and_running_overnight_rows() {
        let entries = parse_rows(&[row(&[6], "18:00", "02:00"), row(&[1, 2, 3, 4, 5], "06:00", "10:00")]).unwrap();
        let monday = today(&entries, wib("2027-01-04T07:00"), SellerTimezone::Wib).unwrap();
        assert_eq!(
            monday,
            Today {
                label: "Hari ini 06.00–10.00".into(),
                is_now: true
            }
        );

        let saturday_noon = today(&entries, wib("2027-01-02T12:00"), SellerTimezone::Wib).unwrap();
        assert_eq!(
            saturday_noon,
            Today {
                label: "Hari ini 18.00–02.00".into(),
                is_now: false
            }
        );

        let sunday_night = today(&entries, wib("2027-01-03T01:00"), SellerTimezone::Wib).unwrap();
        assert_eq!(
            sunday_night,
            Today {
                label: "Hari ini 18.00–02.00".into(),
                is_now: true
            }
        );

        assert_eq!(today(&entries, wib("2027-01-03T12:00"), SellerTimezone::Wib), None);
    }

    #[test]
    fn other_spots_with_shared_time_only_produce_warnings() {
        // Designer example: Sab 18:00–02:00 elsewhere vs Min 01:00–05:00 here → Minggu.
        let elsewhere = parse_rows(&[row(&[6], "18:00", "02:00")]).unwrap();
        let here = parse_rows(&[row(&[7], "01:00", "05:00"), row(&[1, 2], "06:00", "10:00")]).unwrap();
        let others = [OtherSpot {
            id: 210,
            name: "Depan SDN 3",
            entries: &elsewhere,
        }];
        let warnings = cross_spot_warnings(&here, &others);
        assert_eq!(warnings.len(), 1);
        assert_eq!((warnings[0].day, warnings[0].other_spot_id), (7, 210));
        assert_eq!(
            warnings[0].message(),
            "Minggu bertumpuk dengan jadwal di Depan SDN 3 (18.00–02.00)."
        );
    }

    #[test]
    fn warnings_are_one_per_day_and_row() {
        let elsewhere = parse_rows(&[row(&[1, 2, 3], "16:00", "21:00")]).unwrap();
        let here = parse_rows(&[row(&[1, 2], "20:00", "22:00"), row(&[1], "21:00", "23:00")]).unwrap_err();
        assert_eq!(here, ScheduleError::Overlap(1)); // same spot: refused, not a warning
        let here = parse_rows(&[row(&[1, 2], "20:00", "22:00"), row(&[4], "16:00", "21:00")]).unwrap();
        let others = [OtherSpot {
            id: 5,
            name: "Pasar",
            entries: &elsewhere,
        }];
        let days: Vec<u8> = cross_spot_warnings(&here, &others).iter().map(|w| w.day).collect();
        assert_eq!(days, vec![1, 2]);
        assert!(cross_spot_warnings(&here, &[]).is_empty());
        let touching = parse_rows(&[row(&[1], "21:00", "23:00")]).unwrap();
        assert!(cross_spot_warnings(&touching, &others).is_empty());
    }

    #[test]
    fn clock_uses_a_dot() {
        assert_eq!(clock(t("06:05")), "06.05");
        assert_eq!(hours_label(t("18:00"), t("02:00")), "18.00–02.00");
        assert_eq!(day_full(7), "Minggu");
        assert_eq!(day_short(1), "Sen");
    }
}
