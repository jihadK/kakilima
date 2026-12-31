//! System parameters (`tbs_settings`, PLAN-01 §6.5, §6.6, K-14): typed values, range and step
//! checks, and the cross-parameter rules X1..X5.
//!
//! [`CATALOG`] is the single source of the 39 parameters (code, type, default, range, step, unit,
//! public flag): the seeder writes `tbs_settings` from it, and the service validates against it
//! even if a row's `min_value`/`max_value` were edited by hand. The seeder only adds labels and
//! descriptions. Values are JSON as stored in `tbs_settings.value` (`jsonb`).

use std::collections::HashMap;

use serde_json::{Value as Json, json};

use super::otp::OtpPolicy;
use super::phone::Phone;

/// `tbs_settings.value_type`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ValueType {
    Int,
    Decimal,
    Money,
    Percent,
    DayTime,
    Time,
    Text,
}

impl ValueType {
    pub fn code(self) -> &'static str {
        match self {
            Self::Int => "INT",
            Self::Decimal => "DECIMAL",
            Self::Money => "MONEY",
            Self::Percent => "PERCENT",
            Self::DayTime => "DAY_TIME",
            Self::Time => "TIME",
            Self::Text => "TEXT",
        }
    }

    pub fn parse(code: &str) -> Option<Self> {
        [
            Self::Int,
            Self::Decimal,
            Self::Money,
            Self::Percent,
            Self::DayTime,
            Self::Time,
            Self::Text,
        ]
        .into_iter()
        .find(|kind| kind.code() == code)
    }

    /// Numbers are held as integers: DECIMAL in tenths (every DECIMAL step in §6.5 is 0.5).
    fn scale(self) -> i64 {
        if self == Self::Decimal { 10 } else { 1 }
    }
}

/// Wall-clock time of day at the stall (`"06:00"`), in minutes after midnight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimeOfDay(u16);

impl TimeOfDay {
    pub const fn hm(hour: u16, minute: u16) -> Self {
        Self(hour * 60 + minute)
    }

    pub fn parse(input: &str) -> Option<Self> {
        let (hour, minute) = input.split_once(':')?;
        if hour.len() != 2 || minute.len() != 2 || !(hour.bytes().chain(minute.bytes())).all(|b| b.is_ascii_digit()) {
            return None;
        }
        let (hour, minute): (u16, u16) = (hour.parse().ok()?, minute.parse().ok()?);
        (hour < 24 && minute < 60).then_some(Self::hm(hour, minute))
    }

    pub fn minutes(self) -> u16 {
        self.0
    }
}

impl std::fmt::Display for TimeOfDay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:02}:{:02}", self.0 / 60, self.0 % 60)
    }
}

/// `{"days_before": 1, "time": "20:00"}` — "H-1 20:00" in the stall's zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DayTime {
    pub days_before: u8,
    pub time: TimeOfDay,
}

impl DayTime {
    pub const fn new(days_before: u8, time: TimeOfDay) -> Self {
        Self { days_before, time }
    }

    /// How long before midnight that starts day H this moment falls (H-1 20:00 → 240 minutes).
    pub fn minutes_before_day(self) -> i64 {
        i64::from(self.days_before) * 1440 - i64::from(self.time.minutes())
    }
}

impl std::fmt::Display for DayTime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "H-{} {}", self.days_before, self.time)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// INT, MONEY, PERCENT as is; DECIMAL in tenths.
    Number(i64),
    DayTime(DayTime),
    Time(TimeOfDay),
    Text(String),
}

/// Allowed values for one parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    /// Scaled like [`Value::Number`]; `(value - min)` must be a multiple of `step`.
    Number {
        default: i64,
        min: i64,
        max: i64,
        step: i64,
    },
    /// Compared as one number, minutes before 00:00 of day H (D-16): `min` is the moment closest
    /// to day H, `max` the farthest; steps count from `min` (D-17).
    DayTime {
        default: DayTime,
        min: DayTime,
        max: DayTime,
        step_minutes: u16,
    },
    Time {
        default: TimeOfDay,
        min: TimeOfDay,
        max: TimeOfDay,
        step_minutes: u16,
    },
    /// A valid phone number; the default comes from `.env` at seed time.
    Phone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParamSpec {
    pub code: &'static str,
    pub value_type: ValueType,
    pub rule: Rule,
    pub unit: Option<&'static str>,
    /// Sent to the apps by E10.
    pub public: bool,
}

impl ParamSpec {
    /// `tbs_settings.group`: the prefix before the first dot.
    pub fn group(&self) -> &'static str {
        self.code.split('.').next().unwrap_or(self.code)
    }

    pub fn default_value(&self) -> Option<Value> {
        match self.rule {
            Rule::Number { default, .. } => Some(Value::Number(default)),
            Rule::DayTime { default, .. } => Some(Value::DayTime(default)),
            Rule::Time { default, .. } => Some(Value::Time(default)),
            Rule::Phone => None,
        }
    }

    /// A stored value meaning "not filled in yet": `null` (or blank text) for a parameter that has
    /// no default, i.e. `kontak.wa_admin` (seeded `null` while `KONTAK_WA_ADMIN` is empty).
    pub fn is_unset(&self, json: &Json) -> bool {
        self.default_value().is_none()
            && match json {
                Json::Null => true,
                Json::String(text) => text.trim().is_empty(),
                _ => false,
            }
    }

    /// Reads a JSON value (W09 form or `tbs_settings.value`) and checks type, range, and step.
    pub fn parse(&self, json: &Json) -> Result<Value, ParamError> {
        let value = self.read_json(json)?;
        self.check(&value)?;
        Ok(value)
    }

    fn read_json(&self, json: &Json) -> Result<Value, ParamError> {
        let wrong_type = ParamError::WrongType;
        match (self.rule, self.value_type) {
            (Rule::Number { .. }, kind) => {
                let number = json.as_f64().ok_or(wrong_type)?;
                let scaled = number * kind.scale() as f64;
                let rounded = scaled.round();
                if !rounded.is_finite() || rounded.abs() > 1e15 {
                    return Err(wrong_type);
                }
                if (scaled - rounded).abs() > 1e-6 {
                    return Err(ParamError::NotOnStep);
                }
                Ok(Value::Number(rounded as i64))
            }
            (Rule::DayTime { .. }, _) => {
                let days = json.get("days_before").and_then(Json::as_u64).ok_or(wrong_type)?;
                let time = json
                    .get("time")
                    .and_then(Json::as_str)
                    .and_then(TimeOfDay::parse)
                    .ok_or(wrong_type)?;
                let days_before = u8::try_from(days).map_err(|_| ParamError::OutOfRange)?;
                Ok(Value::DayTime(DayTime::new(days_before, time)))
            }
            (Rule::Time { .. }, _) => json
                .as_str()
                .and_then(TimeOfDay::parse)
                .map(Value::Time)
                .ok_or(wrong_type),
            (Rule::Phone, _) => json.as_str().map(|text| Value::Text(text.to_owned())).ok_or(wrong_type),
        }
    }

    /// Range and step check for an already typed value. A phone number is normalized in place.
    pub fn check(&self, value: &Value) -> Result<(), ParamError> {
        match (self.rule, value) {
            (Rule::Number { min, max, step, .. }, Value::Number(v)) => {
                if *v < min || *v > max {
                    return Err(ParamError::OutOfRange);
                }
                if step > 0 && (v - min) % step != 0 {
                    return Err(ParamError::NotOnStep);
                }
                Ok(())
            }
            (
                Rule::DayTime {
                    min, max, step_minutes, ..
                },
                Value::DayTime(v),
            ) => {
                let value = v.minutes_before_day();
                if !(min.minutes_before_day()..=max.minutes_before_day()).contains(&value) {
                    return Err(ParamError::OutOfRange);
                }
                if (value - min.minutes_before_day()) % i64::from(step_minutes) != 0 {
                    return Err(ParamError::NotOnStep);
                }
                Ok(())
            }
            (
                Rule::Time {
                    min, max, step_minutes, ..
                },
                Value::Time(v),
            ) => {
                if *v < min || *v > max {
                    return Err(ParamError::OutOfRange);
                }
                if (v.minutes() - min.minutes()) % step_minutes != 0 {
                    return Err(ParamError::NotOnStep);
                }
                Ok(())
            }
            (Rule::Phone, Value::Text(text)) => Phone::parse(text).map(|_| ()).map_err(|_| ParamError::InvalidPhone),
            _ => Err(ParamError::WrongType),
        }
    }

    /// The JSON stored in `tbs_settings.value` and sent by E10.
    pub fn to_json(&self, value: &Value) -> Json {
        match value {
            Value::Number(v) if self.value_type == ValueType::Decimal => json!(*v as f64 / 10.0),
            Value::Number(v) => json!(v),
            Value::DayTime(v) => json!({ "days_before": v.days_before, "time": v.time.to_string() }),
            Value::Time(v) => json!(v.to_string()),
            Value::Text(text) => Phone::parse(text).map_or_else(|_| json!(text), |phone| json!(phone.as_str())),
        }
    }

    /// `tbs_settings.default_value` as JSON text; `None` for `kontak.wa_admin`, whose default comes
    /// from `.env` at seed time.
    pub fn default_json_text(&self) -> Option<String> {
        self.default_value().map(|value| self.json_text(&value))
    }

    /// `tbs_settings.min_value` and `max_value` as JSON text.
    pub fn bounds_json_text(&self) -> Option<(String, String)> {
        let (min, max) = match self.rule {
            Rule::Number { min, max, .. } => (Value::Number(min), Value::Number(max)),
            Rule::DayTime { min, max, .. } => (Value::DayTime(min), Value::DayTime(max)),
            Rule::Time { min, max, .. } => (Value::Time(min), Value::Time(max)),
            Rule::Phone => return None,
        };
        Some((self.json_text(&min), self.json_text(&max)))
    }

    /// `tbs_settings.step` (`numeric`) in the value's unit; minutes for TIME and DAY_TIME (D-06).
    pub fn step_text(&self) -> Option<String> {
        match self.rule {
            Rule::Number { step, .. } => Some(self.plain_number(step)),
            Rule::DayTime { step_minutes, .. } | Rule::Time { step_minutes, .. } => Some(step_minutes.to_string()),
            Rule::Phone => None,
        }
    }

    /// Compact JSON with whole DECIMAL values written without a fraction (`2`, `0.5`), as seeded.
    fn json_text(&self, value: &Value) -> String {
        match value {
            Value::Number(v) => self.plain_number(*v),
            other => self.to_json(other).to_string(),
        }
    }

    fn plain_number(&self, scaled: i64) -> String {
        self.number_text(scaled).replace('.', "").replace(',', ".")
    }

    /// "Nilai harus antara 15 dan 120 detik." (U50: the message names the allowed range).
    pub fn range_message(&self) -> String {
        match self.rule {
            Rule::Number { min, max, .. } => format!("Nilai harus antara {}.", self.number_bounds(min, max)),
            Rule::DayTime { min, max, .. } => format!("Pilih antara {min} dan {max} (jam setempat lapak)."),
            Rule::Time { min, max, .. } => format!("Pilih jam {min} sampai {max} (jam setempat lapak)."),
            Rule::Phone => "Isi nomor WhatsApp yang valid, contoh 0812 3456 7890.".to_owned(),
        }
    }

    pub fn step_message(&self) -> String {
        match self.rule {
            // U50 (BUG-007): the step message names the allowed range too.
            Rule::Number { min, max, step, .. } if step == self.value_type.scale() => {
                format!("Isi angka bulat antara {}.", self.number_bounds(min, max))
            }
            Rule::Number { min, max, step, .. } => format!(
                "Nilai harus kelipatan {} antara {}.",
                self.number_text(step),
                self.number_bounds(min, max)
            ),
            Rule::DayTime { step_minutes, .. } | Rule::Time { step_minutes, .. } => {
                format!("Jam harus kelipatan {step_minutes} menit. {}", self.range_message())
            }
            Rule::Phone => self.range_message(),
        }
    }

    /// "2 dan 30 menit"
    fn number_bounds(&self, min: i64, max: i64) -> String {
        let unit = self.unit.map(|u| format!(" {u}")).unwrap_or_default();
        format!("{} dan {}{unit}", self.number_text(min), self.number_text(max))
    }

    fn number_text(&self, scaled: i64) -> String {
        if self.value_type == ValueType::Decimal {
            let whole = scaled / 10;
            let tenth = (scaled % 10).abs();
            if tenth == 0 {
                whole.to_string()
            } else {
                format!("{whole},{tenth}")
            }
        } else {
            group_thousands(scaled)
        }
    }
}

fn group_thousands(value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    if value < 0 { format!("-{out}") } else { out }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ParamError {
    #[error("unknown parameter")]
    UnknownCode,
    #[error("value has the wrong type")]
    WrongType,
    #[error("value is outside the allowed range")]
    OutOfRange,
    #[error("value is not on the allowed step")]
    NotOnStep,
    #[error("value is not a valid phone number")]
    InvalidPhone,
}

impl ParamError {
    pub fn message(self, spec: Option<&ParamSpec>) -> String {
        match (self, spec) {
            (Self::UnknownCode, _) | (_, None) => "Parameter tidak dikenal.".to_owned(),
            (Self::WrongType, Some(spec)) if spec.rule == Rule::Phone => spec.range_message(),
            (Self::WrongType, Some(spec)) => match spec.rule {
                Rule::Number { .. } => format!("Isi dengan angka. {}", spec.range_message()),
                _ => spec.range_message(),
            },
            (Self::OutOfRange | Self::InvalidPhone, Some(spec)) => spec.range_message(),
            (Self::NotOnStep, Some(spec)) => spec.step_message(),
        }
    }
}

const fn int(
    code: &'static str,
    unit: &'static str,
    default: i64,
    min: i64,
    max: i64,
    step: i64,
    public: bool,
) -> ParamSpec {
    ParamSpec {
        code,
        value_type: ValueType::Int,
        rule: Rule::Number {
            default,
            min,
            max,
            step,
        },
        unit: Some(unit),
        public,
    }
}

const fn typed(value_type: ValueType, spec: ParamSpec) -> ParamSpec {
    ParamSpec { value_type, ..spec }
}

const fn day_time(code: &'static str, default: DayTime, min: DayTime, max: DayTime) -> ParamSpec {
    ParamSpec {
        code,
        value_type: ValueType::DayTime,
        rule: Rule::DayTime {
            default,
            min,
            max,
            step_minutes: 30,
        },
        unit: None,
        public: false,
    }
}

const fn hm(hour: u16, minute: u16) -> TimeOfDay {
    TimeOfDay::hm(hour, minute)
}

/// The 39 parameters of PLAN-01 §6.5 (K-14).
pub const CATALOG: &[ParamSpec] = &[
    int("lokasi.interval_kirim_detik", "detik", 30, 15, 120, 5, true),
    int("lokasi.jarak_kirim_meter", "meter", 50, 20, 500, 10, true),
    int("lokasi.sembunyi_menit", "menit", 10, 3, 30, 1, false),
    int("lokasi.mangkal_radius_m", "meter", 150, 100, 500, 10, true),
    int("lokasi.pindah_sembunyi_menit", "menit", 5, 2, 30, 1, false),
    int("sesi.auto_selesai_menit", "menit", 60, 30, 240, 5, false),
    int("sesi.mangkal_maks_jam", "jam", 12, 4, 18, 1, false),
    int("pesanan.batas_respons_menit", "menit", 5, 2, 30, 1, false),
    typed(
        ValueType::Decimal,
        int("pesanan.radius_antar_default_km", "km", 20, 5, 100, 5, true),
    ),
    int("pesanan.tunggu_ambil_menit", "menit", 30, 10, 120, 5, false),
    int("pesanan.maks_menunggu_per_pembeli", "kali", 3, 1, 10, 1, false),
    int("pesanan.tawaran_ambil_menit", "menit", 15, 5, 60, 5, false),
    // KP-1 (pemilik, 2026-12-31): H-3 06:00 s.d. H-1 23:30; `min` = paling dekat hari H (D-16).
    day_time(
        "po.batas_pesan_default",
        DayTime::new(1, hm(20, 0)),
        DayTime::new(1, hm(23, 30)),
        DayTime::new(3, hm(6, 0)),
    ),
    int("po.maks_hari_kedepan", "hari", 7, 1, 30, 1, false),
    int("po.batas_respons_jam", "jam", 12, 1, 24, 1, false),
    int("po.batas_respons_sebelum_jam", "jam", 3, 1, 12, 1, false),
    // KP-1 (pemilik, 2026-12-31): H-3 06:00 s.d. H-1 23:00.
    day_time(
        "po.pengingat_pembeli",
        DayTime::new(1, hm(17, 0)),
        DayTime::new(1, hm(23, 0)),
        DayTime::new(3, hm(6, 0)),
    ),
    ParamSpec {
        code: "po.pengingat_pedagang",
        value_type: ValueType::Time,
        rule: Rule::Time {
            default: hm(6, 0),
            min: hm(4, 0),
            max: hm(10, 0),
            step_minutes: 30,
        },
        unit: None,
        public: false,
    },
    int("po.tanya_selesai_jam", "jam", 2, 1, 12, 1, false),
    int("request.batas_respons_jam", "jam", 24, 1, 72, 1, false),
    int("request.batas_konfirmasi_jam", "jam", 24, 1, 72, 1, false),
    int("request.maks_aktif_per_pedagang", "kali", 3, 1, 10, 1, false),
    typed(
        ValueType::Decimal,
        int("cari.radius_default_km", "km", 30, 10, 100, 5, true),
    ),
    int("amn.po_maks_aktif_pembeli_baru", "kali", 1, 1, 5, 1, false),
    typed(
        ValueType::Money,
        int(
            "amn.po_maks_nilai_pembeli_baru",
            "Rp",
            100_000,
            20_000,
            1_000_000,
            5_000,
            false,
        ),
    ),
    int("amn.blokir_tidak_datang", "kali", 2, 0, 10, 1, false),
    int("amn.periode_hitung_hari", "hari", 30, 7, 90, 1, false),
    int("amn.lama_blokir_hari", "hari", 7, 1, 30, 1, false),
    int("amn.batas_sanggah_jam", "jam", 24, 6, 72, 1, false),
    typed(
        ValueType::Percent,
        int("amn.tinjau_penyelesaian_persen", "%", 70, 50, 95, 5, false),
    ),
    int("amn.tinjau_min_pesanan", "kali", 10, 5, 100, 1, false),
    int("amn.tampil_penyelesaian_min_pesanan", "kali", 10, 1, 50, 1, false),
    int("otp.berlaku_menit", "menit", 5, 2, 10, 1, false),
    int("otp.jeda_kirim_ulang_detik", "detik", 60, 30, 300, 1, false),
    int("otp.maks_kirim_per_jam", "kali", 5, 3, 10, 1, false),
    int("otp.maks_kirim_per_hari", "kali", 10, 5, 20, 1, false),
    int("otp.maks_salah_per_kode", "kali", 5, 3, 10, 1, false),
    int("otp.kunci_menit", "menit", 30, 15, 120, 1, false),
    ParamSpec {
        code: "kontak.wa_admin",
        value_type: ValueType::Text,
        rule: Rule::Phone,
        unit: None,
        public: true,
    },
];

pub fn spec(code: &str) -> Option<&'static ParamSpec> {
    CATALOG.iter().find(|spec| spec.code == code)
}

/// The current (or proposed) values, keyed by parameter code.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParamSet {
    values: HashMap<&'static str, Value>,
}

impl ParamSet {
    /// Every parameter at its §6.5 default (`kontak.wa_admin` stays unset).
    pub fn defaults() -> Self {
        let values = CATALOG
            .iter()
            .filter_map(|spec| spec.default_value().map(|value| (spec.code, value)))
            .collect();
        Self { values }
    }

    /// Sets a parameter after validating it on its own.
    pub fn set(&mut self, code: &str, json: &Json) -> Result<(), ParamError> {
        let spec = spec(code).ok_or(ParamError::UnknownCode)?;
        let value = spec.parse(json)?;
        self.values.insert(spec.code, value);
        Ok(())
    }

    pub fn get(&self, code: &str) -> Option<&Value> {
        self.values.get(code)
    }

    /// INT/MONEY/PERCENT as is, DECIMAL in tenths.
    pub fn number(&self, code: &str) -> Option<i64> {
        match self.values.get(code)? {
            Value::Number(v) => Some(*v),
            _ => None,
        }
    }

    fn u32(&self, code: &str) -> Option<u32> {
        self.number(code).and_then(|v| u32::try_from(v).ok())
    }

    /// The OTP policy from the `otp.*` group; `maks_salah_per_jam` is technical config (§5.4).
    pub fn otp_policy(&self, maks_salah_per_jam: u32) -> Option<OtpPolicy> {
        Some(OtpPolicy {
            berlaku_menit: self.u32("otp.berlaku_menit")?,
            jeda_kirim_ulang_detik: self.u32("otp.jeda_kirim_ulang_detik")?,
            maks_kirim_per_jam: self.u32("otp.maks_kirim_per_jam")?,
            maks_kirim_per_hari: self.u32("otp.maks_kirim_per_hari")?,
            maks_salah_per_kode: self.u32("otp.maks_salah_per_kode")?,
            kunci_menit: self.u32("otp.kunci_menit")?,
            maks_salah_per_jam,
        })
    }

    /// E10 `params`: public parameters only, as JSON. `kontak.*` is sent as
    /// `app.support_whatsapp` instead (D-19).
    pub fn public_json(&self) -> serde_json::Map<String, Json> {
        CATALOG
            .iter()
            .filter(|spec| spec.public && spec.group() != "kontak")
            .filter_map(|spec| {
                self.values
                    .get(spec.code)
                    .map(|value| (spec.code.to_owned(), spec.to_json(value)))
            })
            .collect()
    }

    /// X1..X5 (§6.6). Rules whose parameters are missing are skipped.
    pub fn cross_rule_violations(&self) -> Vec<CrossRule> {
        let n = |code| self.number(code);
        let day_time = |code| match self.get(code) {
            Some(Value::DayTime(v)) => Some(*v),
            _ => None,
        };

        let mut violations = Vec::new();
        if let (Some(hide), Some(interval)) = (n("lokasi.sembunyi_menit"), n("lokasi.interval_kirim_detik"))
            && hide * 60 < 3 * interval
        {
            violations.push(CrossRule::X1);
        }
        if let (Some(auto_end), Some(hide)) = (n("sesi.auto_selesai_menit"), n("lokasi.sembunyi_menit"))
            && auto_end <= hide
        {
            violations.push(CrossRule::X2);
        }
        if let (Some(reminder), Some(deadline)) = (day_time("po.pengingat_pembeli"), day_time("po.batas_pesan_default"))
            && reminder.minutes_before_day() - deadline.minutes_before_day() < 60
        {
            violations.push(CrossRule::X3);
        }
        if let (Some(before), Some(respond)) = (n("po.batas_respons_sebelum_jam"), n("po.batas_respons_jam"))
            && before >= respond
        {
            violations.push(CrossRule::X4);
        }
        if let Some(radius) = n("lokasi.mangkal_radius_m")
            && radius < MANGKAL_RADIUS_HARD_MIN_M
        {
            violations.push(CrossRule::X5);
        }

        violations
    }

    /// W09 change: validates the new value alone, then the cross rules against the other current
    /// values. Returns the updated set to persist.
    pub fn with_change(&self, code: &str, json: &Json) -> Result<Self, ChangeError> {
        let mut next = self.clone();
        next.set(code, json).map_err(ChangeError::Value)?;

        let violations = next.cross_rule_violations();
        if violations.is_empty() {
            Ok(next)
        } else {
            Err(ChangeError::CrossRules(violations))
        }
    }
}

/// X5: never below 100 m, whatever the configured range says.
pub const MANGKAL_RADIUS_HARD_MIN_M: i64 = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeError {
    Value(ParamError),
    CrossRules(Vec<CrossRule>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CrossRule {
    X1,
    X2,
    X3,
    X4,
    X5,
}

impl CrossRule {
    pub fn message(self) -> &'static str {
        match self {
            Self::X1 => "Batas sembunyi terlalu pendek dibanding interval kirim lokasi.",
            Self::X2 => "Auto selesai sesi harus lebih lama dari batas sembunyi lokasi.",
            Self::X3 => "Pengingat pembeli harus sebelum batas pemesanan Open PO.",
            Self::X4 => "Batas respons sebelum serah terima harus lebih kecil dari batas respons Open PO.",
            Self::X5 => {
                "Radius mangkal minimal 100 m agar pedagang tidak terlalu sering ditanya pindah tempat (akurasi GPS HP)."
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    fn spec_of(code: &str) -> &'static ParamSpec {
        spec(code).unwrap()
    }

    fn change(code: &str, json: Json) -> Result<ParamSet, ChangeError> {
        ParamSet::defaults().with_change(code, &json)
    }

    #[test]
    fn the_catalog_has_the_39_seeded_parameters() {
        assert_eq!(CATALOG.len(), 39);
        let codes: HashSet<_> = CATALOG.iter().map(|spec| spec.code).collect();
        assert_eq!(codes.len(), 39, "codes are unique");
    }

    #[test]
    fn groups_match_the_allowed_list() {
        let allowed = [
            "lokasi", "sesi", "pesanan", "po", "request", "cari", "amn", "otp", "kontak",
        ];
        for spec in CATALOG {
            assert!(allowed.contains(&spec.group()), "{}", spec.code);
        }
        let otp = CATALOG.iter().filter(|spec| spec.group() == "otp").count();
        assert_eq!(otp, 6);
    }

    #[test]
    fn every_default_is_valid_and_defaults_pass_the_cross_rules() {
        for spec in CATALOG {
            if let Some(value) = spec.default_value() {
                assert_eq!(spec.check(&value), Ok(()), "{}", spec.code);
            }
        }
        assert!(ParamSet::defaults().cross_rule_violations().is_empty());
    }

    #[test]
    fn u47_defaults_from_the_test_plan() {
        let defaults = ParamSet::defaults();
        assert_eq!(defaults.number("lokasi.mangkal_radius_m"), Some(150));
        assert_eq!(defaults.number("amn.tampil_penyelesaian_min_pesanan"), Some(10));
        assert_eq!(defaults.number("pesanan.tawaran_ambil_menit"), Some(15));
        assert_eq!(
            defaults.get("po.pengingat_pedagang"),
            Some(&Value::Time(TimeOfDay::hm(6, 0)))
        );
        assert_eq!(defaults.get("kontak.wa_admin"), None);
    }

    #[test]
    fn public_parameters_are_the_six_sent_to_the_apps() {
        let public: HashSet<_> = CATALOG
            .iter()
            .filter(|spec| spec.public)
            .map(|spec| spec.code)
            .collect();
        let expected: HashSet<_> = [
            "lokasi.interval_kirim_detik",
            "lokasi.jarak_kirim_meter",
            "lokasi.mangkal_radius_m",
            "pesanan.radius_antar_default_km",
            "cari.radius_default_km",
            "kontak.wa_admin",
        ]
        .into();
        assert_eq!(public, expected);
    }

    #[test]
    fn e10_json_uses_numbers_and_decimals() {
        let json = Json::Object(ParamSet::defaults().public_json());
        assert_eq!(json["lokasi.interval_kirim_detik"], json!(30));
        assert_eq!(json["pesanan.radius_antar_default_km"], json!(2.0));
        assert_eq!(json["cari.radius_default_km"], json!(3.0));
        assert_eq!(json["lokasi.mangkal_radius_m"], json!(150));
        assert!(
            json.get("otp.berlaku_menit").is_none(),
            "private parameters stay on the server"
        );

        let mut set = ParamSet::defaults();
        set.set("kontak.wa_admin", &json!("0811-1111-1111")).unwrap();
        assert!(
            !set.public_json().contains_key("kontak.wa_admin"),
            "D-19: sent as app.support_whatsapp, not in params"
        );
        assert_eq!(set.public_json().len(), 5);
    }

    #[test]
    fn u47a_mangkal_radius_boundaries() {
        assert!(change("lokasi.mangkal_radius_m", json!(100)).is_ok());
        assert!(change("lokasi.mangkal_radius_m", json!(500)).is_ok());
        assert_eq!(
            change("lokasi.mangkal_radius_m", json!(99)),
            Err(ChangeError::Value(ParamError::OutOfRange))
        );
        assert_eq!(
            change("lokasi.mangkal_radius_m", json!(501)),
            Err(ChangeError::Value(ParamError::OutOfRange))
        );
    }

    #[test]
    fn u49_min_and_max_are_accepted_for_every_number() {
        for spec in CATALOG {
            if let Rule::Number { min, max, .. } = spec.rule {
                for scaled in [min, max] {
                    let json = spec.to_json(&Value::Number(scaled));
                    let mut set = ParamSet::defaults();
                    assert_eq!(set.set(spec.code, &json), Ok(()), "{} = {json}", spec.code);
                }
            }
        }
    }

    #[test]
    fn u50_out_of_range_values_name_the_range() {
        let spec = spec_of("lokasi.interval_kirim_detik");
        assert_eq!(spec.parse(&json!(14)), Err(ParamError::OutOfRange));
        assert_eq!(spec.parse(&json!(121)), Err(ParamError::OutOfRange));
        assert_eq!(
            ParamError::OutOfRange.message(Some(spec)),
            "Nilai harus antara 15 dan 120 detik."
        );
    }

    #[test]
    fn u50_non_numbers_are_rejected() {
        let spec = spec_of("pesanan.batas_respons_menit");
        for json in [json!("7"), json!(null), json!(true), json!({}), json!([7])] {
            assert_eq!(spec.parse(&json), Err(ParamError::WrongType), "{json}");
        }
        assert!(
            ParamError::WrongType
                .message(Some(spec))
                .starts_with("Isi dengan angka.")
        );
        assert_eq!(
            ParamError::WrongType.message(Some(spec)),
            "Isi dengan angka. Nilai harus antara 2 dan 30 menit."
        );
    }

    #[test]
    fn steps_are_relative_to_the_minimum() {
        let spec = spec_of("lokasi.interval_kirim_detik");
        assert_eq!(spec.parse(&json!(35)), Ok(Value::Number(35)));
        assert_eq!(spec.parse(&json!(33)), Err(ParamError::NotOnStep));
        assert_eq!(
            ParamError::NotOnStep.message(Some(spec)),
            "Nilai harus kelipatan 5 antara 15 dan 120 detik."
        );
        assert_eq!(spec.parse(&json!(30.5)), Err(ParamError::NotOnStep));
        assert_eq!(spec.parse(&json!(30.0)), Ok(Value::Number(30)));
    }

    #[test]
    fn bug_007_every_number_rejection_names_the_range() {
        let minutes = spec_of("pesanan.batas_respons_menit");
        assert_eq!(minutes.parse(&json!(5.5)), Err(ParamError::NotOnStep));
        assert_eq!(
            ParamError::NotOnStep.message(Some(minutes)),
            "Isi angka bulat antara 2 dan 30 menit."
        );
        assert_eq!(
            ParamError::NotOnStep.message(Some(spec_of("cari.radius_default_km"))),
            "Nilai harus kelipatan 0,5 antara 1 dan 10 km."
        );
        for spec in CATALOG.iter().filter(|spec| matches!(spec.rule, Rule::Number { .. })) {
            let Rule::Number { min, max, .. } = spec.rule else {
                unreachable!()
            };
            let bounds = format!("{} dan {}", spec.number_text(min), spec.number_text(max));
            for error in [ParamError::WrongType, ParamError::OutOfRange, ParamError::NotOnStep] {
                let message = error.message(Some(spec));
                assert!(message.contains(&bounds), "{}: {message}", spec.code);
            }
        }
    }

    #[test]
    fn bug_004_an_empty_contact_is_unset_not_broken() {
        let contact = spec_of("kontak.wa_admin");
        assert!(contact.is_unset(&json!(null)));
        assert!(contact.is_unset(&json!("  ")));
        assert!(!contact.is_unset(&json!("0812")));
        assert!(!contact.is_unset(&json!(5)));
        assert!(
            !spec_of("pesanan.batas_respons_menit").is_unset(&json!(null)),
            "a parameter with a default is broken when null"
        );
    }

    #[test]
    fn decimals_use_half_kilometre_steps() {
        let spec = spec_of("cari.radius_default_km");
        assert_eq!(spec.parse(&json!(1.5)), Ok(Value::Number(15)));
        assert_eq!(spec.parse(&json!(10)), Ok(Value::Number(100)));
        assert_eq!(spec.parse(&json!(1.2)), Err(ParamError::NotOnStep));
        assert_eq!(spec.parse(&json!(1.25)), Err(ParamError::NotOnStep));
        assert_eq!(spec.parse(&json!(0.5)), Err(ParamError::OutOfRange));
        assert_eq!(
            ParamError::OutOfRange.message(Some(spec)),
            "Nilai harus antara 1 dan 10 km."
        );
        assert_eq!(
            ParamError::OutOfRange.message(Some(spec_of("pesanan.radius_antar_default_km"))),
            "Nilai harus antara 0,5 dan 10 km."
        );
    }

    #[test]
    fn money_ranges_are_written_with_thousand_separators() {
        let spec = spec_of("amn.po_maks_nilai_pembeli_baru");
        assert_eq!(spec.parse(&json!(25_000)), Ok(Value::Number(25_000)));
        assert_eq!(spec.parse(&json!(22_000)), Err(ParamError::NotOnStep));
        assert_eq!(
            ParamError::OutOfRange.message(Some(spec)),
            "Nilai harus antara 20.000 dan 1.000.000 Rp."
        );
    }

    #[test]
    fn u55_zero_disables_the_no_show_block() {
        assert!(change("amn.blokir_tidak_datang", json!(0)).is_ok());
        assert_eq!(
            change("amn.blokir_tidak_datang", json!(-1)),
            Err(ChangeError::Value(ParamError::OutOfRange))
        );
    }

    fn dt(days: u8, time: &str) -> Json {
        json!({ "days_before": days, "time": time })
    }

    #[test]
    fn d16_day_times_are_compared_as_minutes_before_day_h() {
        let spec = *spec_of("po.batas_pesan_default");
        assert_eq!(
            spec.parse(&dt(1, "23:30")),
            Ok(Value::DayTime(DayTime::new(1, hm(23, 30))))
        );
        assert!(spec.parse(&dt(3, "06:00")).is_ok());
        assert!(spec.parse(&dt(1, "20:00")).is_ok());
        assert!(spec.parse(&dt(1, "00:00")).is_ok());
        assert!(
            spec.parse(&dt(3, "23:00")).is_ok(),
            "H-3 23:00 is nearer to day H than H-3 06:00; a separate time check would refuse it"
        );
        assert!(
            spec.parse(&dt(2, "03:00")).is_ok(),
            "a separate time check would refuse 03:00 too"
        );
        assert_eq!(spec.parse(&dt(3, "05:30")), Err(ParamError::OutOfRange));
        assert_eq!(spec.parse(&dt(0, "23:30")), Err(ParamError::OutOfRange));
        assert_eq!(spec.parse(&dt(4, "23:30")), Err(ParamError::OutOfRange));
        assert_eq!(
            spec.parse(&json!({ "days_before": 300, "time": "20:00" })),
            Err(ParamError::OutOfRange)
        );
        assert_eq!(spec.parse(&dt(1, "24:00")), Err(ParamError::WrongType));
        assert_eq!(spec.parse(&json!({ "days_before": 1 })), Err(ParamError::WrongType));
        assert_eq!(
            ParamError::OutOfRange.message(Some(&spec)),
            "Pilih antara H-1 23:30 dan H-3 06:00 (jam setempat lapak)."
        );
    }

    #[test]
    fn d17_day_time_and_time_steps_count_from_the_minimum() {
        let deadline = spec_of("po.batas_pesan_default");
        assert_eq!(deadline.parse(&dt(1, "20:15")), Err(ParamError::NotOnStep));
        assert_eq!(
            ParamError::NotOnStep.message(Some(deadline)),
            "Jam harus kelipatan 30 menit. Pilih antara H-1 23:30 dan H-3 06:00 (jam setempat lapak)."
        );

        let odd_min = day_time(
            "test.odd",
            DayTime::new(1, hm(20, 15)),
            DayTime::new(1, hm(23, 45)),
            DayTime::new(2, hm(0, 15)),
        );
        assert!(odd_min.parse(&dt(1, "23:15")).is_ok());
        assert!(odd_min.parse(&dt(1, "00:15")).is_ok());
        assert_eq!(odd_min.parse(&dt(1, "23:00")), Err(ParamError::NotOnStep));

        let time = ParamSpec {
            code: "test.time",
            value_type: ValueType::Time,
            rule: Rule::Time {
                default: hm(4, 45),
                min: hm(4, 15),
                max: hm(10, 15),
                step_minutes: 30,
            },
            unit: None,
            public: false,
        };
        assert!(time.parse(&json!("04:45")).is_ok());
        assert_eq!(time.parse(&json!("05:00")), Err(ParamError::NotOnStep));
    }

    /// KP-1 (decided 2026-12-31): the two Open PO DAY_TIME parameters as (code, nearest to day H,
    /// farthest, default).
    const KP1: [(&str, &str, &str, &str); 2] = [
        ("po.batas_pesan_default", "23:30", "06:00", "20:00"),
        ("po.pengingat_pembeli", "23:00", "06:00", "17:00"),
    ];

    #[test]
    fn kp1_ranges_run_from_h3_0600_to_h1_with_the_defaults_inside() {
        for (code, nearest, farthest, default) in KP1 {
            let spec = spec_of(code);
            let Rule::DayTime {
                default: seeded,
                min,
                max,
                step_minutes,
            } = spec.rule
            else {
                panic!("{code} is a DAY_TIME parameter");
            };
            assert_eq!(min, DayTime::new(1, TimeOfDay::parse(nearest).unwrap()), "{code}");
            assert_eq!(max, DayTime::new(3, TimeOfDay::parse(farthest).unwrap()), "{code}");
            assert_eq!(seeded, DayTime::new(1, TimeOfDay::parse(default).unwrap()), "{code}");
            assert_eq!(step_minutes, 30, "{code}");
            assert!(
                (min.minutes_before_day()..=max.minutes_before_day()).contains(&seeded.minutes_before_day()),
                "{code}: the default lies inside the range"
            );

            assert_eq!(spec.parse(&dt(1, default)), Ok(Value::DayTime(seeded)), "{code}");
            assert!(spec.parse(&dt(1, nearest)).is_ok(), "{code}: nearest bound");
            assert!(spec.parse(&dt(3, "06:00")).is_ok(), "{code}: farthest bound");
            assert!(spec.parse(&dt(2, "12:00")).is_ok(), "{code}");
            assert!(
                spec.parse(&dt(3, "23:30")).is_ok(),
                "{code}: H-3 late is nearer than H-3 06:00"
            );
            assert_eq!(spec.parse(&dt(3, "05:30")), Err(ParamError::OutOfRange), "{code}");
            assert_eq!(spec.parse(&dt(1, "23:45")), Err(ParamError::OutOfRange), "{code}");
            assert_eq!(spec.parse(&dt(0, "20:00")), Err(ParamError::OutOfRange), "{code}");
            assert_eq!(spec.parse(&dt(4, "20:00")), Err(ParamError::OutOfRange), "{code}");
            assert_eq!(spec.parse(&dt(1, "20:15")), Err(ParamError::NotOnStep), "{code}");
            assert_eq!(
                ParamError::OutOfRange.message(Some(spec)),
                format!("Pilih antara H-1 {nearest} dan H-3 {farthest} (jam setempat lapak).")
            );
        }
        let reminder = spec_of("po.pengingat_pembeli");
        assert_eq!(reminder.parse(&dt(1, "23:30")), Err(ParamError::OutOfRange));
    }

    #[test]
    fn kp1_defaults_still_keep_the_reminder_an_hour_before_the_deadline() {
        assert!(ParamSet::defaults().cross_rule_violations().is_empty());
        assert!(change("po.batas_pesan_default", dt(1, "23:30")).is_ok());
        assert!(change("po.pengingat_pembeli", dt(3, "06:00")).is_ok());
    }

    #[test]
    fn seed_columns_come_from_the_catalog() {
        let seed = |code: &str| {
            let spec = spec_of(code);
            (spec.default_json_text(), spec.bounds_json_text(), spec.step_text())
        };
        assert_eq!(
            seed("lokasi.interval_kirim_detik"),
            (Some("30".into()), Some(("15".into(), "120".into())), Some("5".into()))
        );
        assert_eq!(
            seed("pesanan.radius_antar_default_km"),
            (Some("2".into()), Some(("0.5".into(), "10".into())), Some("0.5".into()))
        );
        assert_eq!(
            seed("amn.po_maks_nilai_pembeli_baru"),
            (
                Some("100000".into()),
                Some(("20000".into(), "1000000".into())),
                Some("5000".into())
            )
        );
        assert_eq!(
            seed("po.batas_pesan_default"),
            (
                Some(r#"{"days_before":1,"time":"20:00"}"#.into()),
                Some((
                    r#"{"days_before":1,"time":"23:30"}"#.into(),
                    r#"{"days_before":3,"time":"06:00"}"#.into()
                )),
                Some("30".into())
            )
        );
        assert_eq!(
            seed("po.pengingat_pedagang"),
            (
                Some(r#""06:00""#.into()),
                Some((r#""04:00""#.into(), r#""10:00""#.into())),
                Some("30".into())
            )
        );
        assert_eq!(seed("kontak.wa_admin"), (None, None, None));
    }

    #[test]
    fn times_of_day_parse_strictly() {
        assert_eq!(TimeOfDay::parse("06:00"), Some(TimeOfDay::hm(6, 0)));
        assert_eq!(TimeOfDay::parse("23:59").map(TimeOfDay::minutes), Some(1439));
        for bad in ["6:00", "06:0", "24:00", "12:60", "ab:cd", "0600", "", "+1:00"] {
            assert_eq!(TimeOfDay::parse(bad), None, "{bad:?}");
        }
        assert_eq!(DayTime::new(1, TimeOfDay::hm(20, 0)).to_string(), "H-1 20:00");
        assert_eq!(DayTime::new(1, TimeOfDay::hm(20, 0)).minutes_before_day(), 240);
    }

    #[test]
    fn merchant_reminder_time_range() {
        let spec = spec_of("po.pengingat_pedagang");
        assert!(spec.parse(&json!("04:00")).is_ok());
        assert!(spec.parse(&json!("10:00")).is_ok());
        assert_eq!(spec.parse(&json!("03:30")), Err(ParamError::OutOfRange));
        assert_eq!(spec.parse(&json!("10:30")), Err(ParamError::OutOfRange));
        assert_eq!(spec.parse(&json!("06:10")), Err(ParamError::NotOnStep));
    }

    #[test]
    fn admin_whatsapp_must_be_a_valid_number_and_is_stored_in_e164() {
        let spec = spec_of("kontak.wa_admin");
        assert!(spec.parse(&json!("0811-1111-1111")).is_ok());
        assert_eq!(spec.parse(&json!("12345")), Err(ParamError::InvalidPhone));
        assert_eq!(
            spec.parse(&json!("021-555-1234")),
            Err(ParamError::InvalidPhone),
            "D-18: landlines are refused"
        );
        assert_eq!(spec.parse(&json!("+6591234567")), Err(ParamError::InvalidPhone));
        assert_eq!(spec.parse(&json!(811)), Err(ParamError::WrongType));
        assert_eq!(
            spec.to_json(&Value::Text("0811-1111-1111".into())),
            json!("+6281111111111")
        );
    }

    #[test]
    fn unknown_codes_are_rejected() {
        assert_eq!(
            change("lokasi.tidak_ada", json!(1)),
            Err(ChangeError::Value(ParamError::UnknownCode))
        );
        assert_eq!(ParamError::UnknownCode.message(None), "Parameter tidak dikenal.");
    }

    #[test]
    fn x1_hide_time_must_cover_three_location_intervals() {
        let mut set = ParamSet::defaults();
        set.set("lokasi.interval_kirim_detik", &json!(120)).unwrap();
        assert_eq!(set.with_change("lokasi.sembunyi_menit", &json!(6)).map(|_| ()), Ok(()));
        assert_eq!(
            set.with_change("lokasi.sembunyi_menit", &json!(5)),
            Err(ChangeError::CrossRules(vec![CrossRule::X1]))
        );
    }

    #[test]
    fn x2_auto_end_must_be_longer_than_hide_time() {
        let mut set = ParamSet::defaults();
        set.set("sesi.auto_selesai_menit", &json!(30)).unwrap();
        assert!(set.with_change("lokasi.sembunyi_menit", &json!(29)).is_ok());
        assert_eq!(
            set.with_change("lokasi.sembunyi_menit", &json!(30)),
            Err(ChangeError::CrossRules(vec![CrossRule::X2]))
        );
    }

    #[test]
    fn x3_buyer_reminder_must_be_an_hour_before_the_order_deadline() {
        let dt = |days: u8, time: &str| json!({ "days_before": days, "time": time });
        assert!(change("po.pengingat_pembeli", dt(1, "19:00")).is_ok());
        assert_eq!(
            change("po.pengingat_pembeli", dt(1, "19:30")),
            Err(ChangeError::CrossRules(vec![CrossRule::X3]))
        );
        assert!(
            change("po.pengingat_pembeli", dt(2, "22:00")).is_ok(),
            "an earlier day is earlier"
        );
        assert_eq!(
            change("po.batas_pesan_default", dt(2, "20:00")),
            Err(ChangeError::CrossRules(vec![CrossRule::X3])),
            "moving the deadline before the reminder breaks X3 too"
        );
    }

    #[test]
    fn x4_response_before_handover_must_be_shorter() {
        assert!(change("po.batas_respons_sebelum_jam", json!(11)).is_ok());
        assert_eq!(
            change("po.batas_respons_jam", json!(3)),
            Err(ChangeError::CrossRules(vec![CrossRule::X4]))
        );
    }

    #[test]
    fn x5_holds_even_if_a_value_bypasses_the_range() {
        let mut set = ParamSet::defaults();
        set.values.insert("lokasi.mangkal_radius_m", Value::Number(90));
        assert_eq!(set.cross_rule_violations(), vec![CrossRule::X5]);
        assert!(CrossRule::X5.message().starts_with("Radius mangkal minimal 100 m"));
    }

    #[test]
    fn several_violations_are_reported_together() {
        let mut set = ParamSet::defaults();
        set.values.insert("lokasi.sembunyi_menit", Value::Number(60));
        set.values.insert("lokasi.interval_kirim_detik", Value::Number(1300));
        assert_eq!(set.cross_rule_violations(), vec![CrossRule::X1, CrossRule::X2]);
    }

    #[test]
    fn otp_policy_comes_from_the_parameters() {
        let mut set = ParamSet::defaults();
        set.set("otp.berlaku_menit", &json!(10)).unwrap();
        let policy = set.otp_policy(10).unwrap();
        assert_eq!(policy.berlaku_menit, 10);
        assert_eq!(policy.jeda_kirim_ulang_detik, 60);
        assert_eq!(policy.maks_kirim_per_jam, 5);
        assert_eq!(policy.maks_kirim_per_hari, 10);
        assert_eq!(policy.maks_salah_per_kode, 5);
        assert_eq!(policy.kunci_menit, 30);
        assert_eq!(policy.maks_salah_per_jam, 10);

        assert_eq!(
            ParamSet::default().otp_policy(10),
            None,
            "missing parameters give no policy"
        );
    }

    #[test]
    fn value_type_codes_round_trip() {
        for spec in CATALOG {
            assert_eq!(ValueType::parse(spec.value_type.code()), Some(spec.value_type));
        }
        assert_eq!(ValueType::parse("FLOAT"), None);
    }
}
