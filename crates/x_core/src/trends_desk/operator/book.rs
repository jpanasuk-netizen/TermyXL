//! Operator profile, channels, watchlist, packages, and the Sunday review.
//! Saved in the Termy XL data folder only. Numbers are stored when the person
//! typed them or when a fetched post carried them. Nothing is estimated.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::super::attention::AttentionPrefs;
use super::super::signal_weights::{Guardrails, parse_signal_counts};

pub const OPERATOR_FILE: &str = "viral_equation.json";
pub const WATCHLIST_MIN: usize = 10;
pub const PRIMARY_MAX: usize = 2;
pub const TITLE_SLOTS: usize = 5;
pub const HOOK_SLOTS: usize = 3;
pub const IMAGE_WORD_MAX: usize = 5;
pub const VERSION_SLOTS: usize = 5;

const MAX_CHANNELS: usize = 8;
const MAX_WATCH: usize = 40;
const MAX_OUTLIERS: usize = 60;
const MAX_TOPICS: usize = 20;
const MAX_SIGNALS: usize = 12;
const MAX_ANGLES: usize = 40;
const MAX_PACKAGES: usize = 30;
const MAX_REVIEWS: usize = 52;
const MAX_MEASURED: usize = 30;
const MAX_GUESSES: usize = 12;

/// Shown on every prompt and status line. The desk never acts on a network.
pub const DRAFT_RULE: &str = "Draft only. Do not post, reply, DM, like, or follow. Use only the links and numbers provided. If a number is missing, write UNKNOWN. Put guesses under a GUESSES heading and keep them out of measured results.";

pub const EQUATION: &str =
    "right channel × outlier topic + timing × excellent packaging = viral content";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Strength {
    #[default]
    Unset,
    Writing,
    Talking,
    OnCamera,
}

impl Strength {
    pub fn cycle(self) -> Self {
        match self {
            Self::Unset => Self::Writing,
            Self::Writing => Self::Talking,
            Self::Talking => Self::OnCamera,
            Self::OnCamera => Self::Unset,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Unset => "strength not set",
            Self::Writing => "writing",
            Self::Talking => "talking",
            Self::OnCamera => "on camera",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TeamMode {
    #[default]
    Unset,
    Solo,
    Team,
}

impl TeamMode {
    pub fn cycle(self) -> Self {
        match self {
            Self::Unset => Self::Solo,
            Self::Solo => Self::Team,
            Self::Team => Self::Unset,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Unset => "solo or team not set",
            Self::Solo => "solo",
            Self::Team => "team",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChannelJob {
    #[default]
    Unset,
    Rented,
    Owned,
}

impl ChannelJob {
    pub fn cycle(self) -> Self {
        match self {
            Self::Unset => Self::Rented,
            Self::Rented => Self::Owned,
            Self::Owned => Self::Unset,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Unset => "job not set",
            Self::Rented => "rented for reach",
            Self::Owned => "owned for trust",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FunnelJob {
    #[default]
    Unset,
    Tof,
    Mof,
    Bof,
}

impl FunnelJob {
    pub fn cycle(self) -> Self {
        match self {
            Self::Unset => Self::Tof,
            Self::Tof => Self::Mof,
            Self::Mof => Self::Bof,
            Self::Bof => Self::Unset,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Unset => "funnel not set",
            Self::Tof => "TOF reach",
            Self::Mof => "MOF trust",
            Self::Bof => "BOF convert",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AngleMode {
    #[default]
    Unset,
    Build,
    Proof,
}

impl AngleMode {
    pub fn cycle(self) -> Self {
        match self {
            Self::Unset => Self::Build,
            Self::Build => Self::Proof,
            Self::Proof => Self::Unset,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Unset => "build or proof not set",
            Self::Build => "build in public",
            Self::Proof => "proof",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AngleShape {
    #[default]
    HowTo,
    Beginner,
    Steps,
    Other,
}

impl AngleShape {
    pub fn cycle(self) -> Self {
        match self {
            Self::HowTo => Self::Beginner,
            Self::Beginner => Self::Steps,
            Self::Steps => Self::Other,
            Self::Other => Self::HowTo,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::HowTo => "how-to",
            Self::Beginner => "beginner guide",
            Self::Steps => "step-by-step",
            Self::Other => "other shape",
        }
    }

    pub fn favored(self) -> bool {
        matches!(self, Self::HowTo | Self::Beginner | Self::Steps)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkillCall {
    #[default]
    Open,
    Learn,
    Hire,
    Covered,
}

impl SkillCall {
    pub fn cycle(self) -> Self {
        match self {
            Self::Open => Self::Learn,
            Self::Learn => Self::Hire,
            Self::Hire => Self::Covered,
            Self::Covered => Self::Open,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Open => "not decided",
            Self::Learn => "learn",
            Self::Hire => "hire",
            Self::Covered => "covered",
        }
    }

    pub fn decided(self) -> bool {
        !matches!(self, Self::Open)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignalKind {
    Trend,
    Autocomplete,
    Comment,
    Dm,
}

impl SignalKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Trend => "trend",
            Self::Autocomplete => "search autocomplete",
            Self::Comment => "comment",
            Self::Dm => "DM",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatSlot {
    ShortVideo,
    LongVideo,
    ShortWritten,
    LongWritten,
}

impl FormatSlot {
    pub fn label(self) -> &'static str {
        match self {
            Self::ShortVideo => "short video",
            Self::LongVideo => "long video",
            Self::ShortWritten => "short written",
            Self::LongWritten => "long written",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Formats {
    #[serde(default)]
    pub short_video: bool,
    #[serde(default)]
    pub long_video: bool,
    #[serde(default)]
    pub short_written: bool,
    #[serde(default)]
    pub long_written: bool,
}

impl Formats {
    pub fn get(&self, slot: FormatSlot) -> bool {
        match slot {
            FormatSlot::ShortVideo => self.short_video,
            FormatSlot::LongVideo => self.long_video,
            FormatSlot::ShortWritten => self.short_written,
            FormatSlot::LongWritten => self.long_written,
        }
    }

    pub fn set(&mut self, slot: FormatSlot, on: bool) {
        match slot {
            FormatSlot::ShortVideo => self.short_video = on,
            FormatSlot::LongVideo => self.long_video = on,
            FormatSlot::ShortWritten => self.short_written = on,
            FormatSlot::LongWritten => self.long_written = on,
        }
    }

    pub fn missing(&self) -> Vec<&'static str> {
        [
            FormatSlot::ShortVideo,
            FormatSlot::LongVideo,
            FormatSlot::ShortWritten,
            FormatSlot::LongWritten,
        ]
        .into_iter()
        .filter(|slot| !self.get(*slot))
        .map(FormatSlot::label)
        .collect()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperatorChannel {
    pub name: String,
    /// `None` means the count was not provided. It is never filled in.
    #[serde(default)]
    pub followers: Option<u64>,
    #[serde(default)]
    pub primary: bool,
    #[serde(default)]
    pub formats: Formats,
    #[serde(default)]
    pub job: ChannelJob,
}

impl OperatorChannel {
    pub fn followers_label(&self) -> String {
        match self.followers {
            Some(count) => format!("{count} followers (typed)"),
            None => "followers unknown".into(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchAccount {
    pub handle: String,
    #[serde(default)]
    pub platform: String,
    pub url: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SavedOutlier {
    pub id: String,
    pub author: String,
    pub url: String,
    pub text: String,
    pub likes: u64,
    pub reposts: u64,
    pub replies: u64,
    /// Zero when the source row did not include views. Display that as
    /// "not provided", not as a measured zero.
    #[serde(default)]
    pub views_provided: bool,
    #[serde(default)]
    pub views: u64,
    pub score: u64,
    pub multiple: f64,
    pub baseline: String,
    #[serde(default)]
    pub topic: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignalNote {
    pub kind: SignalKind,
    pub text: String,
    /// User-typed notes stay false. A true value is only for a figure that
    /// arrived on a fetched post, and this desk does not set it.
    #[serde(default)]
    pub measured: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TopicGroup {
    pub name: String,
    #[serde(default)]
    pub outlier_ids: Vec<String>,
    #[serde(default)]
    pub signals: Vec<SignalNote>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Angle {
    pub topic: String,
    pub only_i: String,
    #[serde(default)]
    pub mode: AngleMode,
    #[serde(default)]
    pub funnel: FunnelJob,
    #[serde(default)]
    pub shape: AngleShape,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Triggers {
    #[serde(default)]
    pub novelty: bool,
    #[serde(default)]
    pub self_interest: bool,
    #[serde(default)]
    pub emotion: bool,
    #[serde(default)]
    pub proof_value: bool,
    #[serde(default)]
    pub entertainment: bool,
}

impl Triggers {
    pub const LABELS: [&'static str; 5] = [
        "novelty",
        "self-interest",
        "emotion",
        "proof/value",
        "entertainment",
    ];

    pub fn get(&self, index: usize) -> bool {
        match index {
            0 => self.novelty,
            1 => self.self_interest,
            2 => self.emotion,
            3 => self.proof_value,
            4 => self.entertainment,
            _ => false,
        }
    }

    pub fn set(&mut self, index: usize, on: bool) {
        match index {
            0 => self.novelty = on,
            1 => self.self_interest = on,
            2 => self.emotion = on,
            3 => self.proof_value = on,
            4 => self.entertainment = on,
            _ => {}
        }
    }

    pub fn stacked(&self) -> usize {
        (0..5).filter(|index| self.get(*index)).count()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Presentation {
    #[serde(default)]
    pub easy: bool,
    #[serde(default)]
    pub no_waste: bool,
    #[serde(default)]
    pub mobile: bool,
    #[serde(default)]
    pub scrolling: bool,
    #[serde(default)]
    pub sound_off: bool,
}

impl Presentation {
    pub const LABELS: [&'static str; 5] = [
        "easy to follow",
        "nothing that doesn't add value",
        "built for mobile",
        "built for scrolling",
        "works with sound off",
    ];

    pub fn get(&self, index: usize) -> bool {
        match index {
            0 => self.easy,
            1 => self.no_waste,
            2 => self.mobile,
            3 => self.scrolling,
            4 => self.sound_off,
            _ => false,
        }
    }

    pub fn set(&mut self, index: usize, on: bool) {
        match index {
            0 => self.easy = on,
            1 => self.no_waste = on,
            2 => self.mobile = on,
            3 => self.scrolling = on,
            4 => self.sound_off = on,
            _ => {}
        }
    }

    pub fn checked(&self) -> usize {
        (0..5).filter(|index| self.get(*index)).count()
    }

    pub fn ready(&self) -> bool {
        self.checked() == 5
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentPackage {
    pub id: String,
    pub idea: String,
    #[serde(default)]
    pub structure_url: String,
    #[serde(default)]
    pub titles: Vec<String>,
    #[serde(default)]
    pub image_words: String,
    #[serde(default)]
    pub hooks: Vec<String>,
    #[serde(default)]
    pub promise: String,
    #[serde(default)]
    pub cta: String,
    #[serde(default)]
    pub funnel: FunnelJob,
    #[serde(default)]
    pub timing: String,
    #[serde(default)]
    pub triggers: Triggers,
    #[serde(default)]
    pub presentation: Presentation,
    #[serde(default)]
    pub draft: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillAudit {
    #[serde(default)]
    pub copywriting: SkillCall,
    #[serde(default)]
    pub editing_taste: SkillCall,
    #[serde(default)]
    pub systems: SkillCall,
    #[serde(default)]
    pub outlier_research: SkillCall,
}

impl SkillAudit {
    pub fn rows(&self) -> [(&'static str, SkillCall); 4] {
        [
            ("copywriting", self.copywriting),
            ("editing taste", self.editing_taste),
            ("systems thinking", self.systems),
            ("outlier research", self.outlier_research),
        ]
    }

    pub fn set(&mut self, index: usize, call: SkillCall) {
        match index {
            0 => self.copywriting = call,
            1 => self.editing_taste = call,
            2 => self.systems = call,
            3 => self.outlier_research = call,
            _ => {}
        }
    }

    pub fn decided(&self) -> bool {
        self.rows().iter().all(|(_, call)| call.decided())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MeasuredPost {
    pub url: String,
    pub likes: u64,
    pub reposts: u64,
    pub replies: u64,
    #[serde(default)]
    pub topic: String,
    #[serde(default)]
    pub package_id: String,
}

impl MeasuredPost {
    pub fn score(&self) -> u64 {
        self.likes
            .saturating_add(self.reposts.saturating_mul(2))
            .saturating_add(self.replies)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeeklyReview {
    pub sunday: String,
    #[serde(default)]
    pub posts: Vec<MeasuredPost>,
    /// A url that is already in `posts`. Empty means the highest measured score wins.
    #[serde(default)]
    pub winner_url: String,
    #[serde(default)]
    pub versions: Vec<String>,
    #[serde(default)]
    pub guesses: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OperatorBook {
    #[serde(default)]
    pub niche: String,
    #[serde(default)]
    pub offer: String,
    #[serde(default)]
    pub audience: String,
    #[serde(default)]
    pub strength: Strength,
    #[serde(default)]
    pub hours_per_week: Option<u16>,
    #[serde(default)]
    pub team: TeamMode,
    #[serde(default)]
    pub channels: Vec<OperatorChannel>,
    #[serde(default)]
    pub watchlist: Vec<WatchAccount>,
    #[serde(default)]
    pub outliers: Vec<SavedOutlier>,
    #[serde(default)]
    pub topics: Vec<TopicGroup>,
    #[serde(default)]
    pub angles: Vec<Angle>,
    #[serde(default)]
    pub packages: Vec<ContentPackage>,
    #[serde(default)]
    pub skills: SkillAudit,
    #[serde(default)]
    pub reviews: Vec<WeeklyReview>,
    #[serde(default)]
    pub hand_ran: bool,
    #[serde(default)]
    pub weekly_ok: bool,
    #[serde(default)]
    pub guardrails: Guardrails,
    #[serde(default)]
    pub attention: AttentionPrefs,
    /// Counts the person typed for the reference-weight calculator. Not analytics.
    #[serde(default)]
    pub weight_counts: String,
    #[serde(default)]
    pub active_package: Option<usize>,
    #[serde(default)]
    next_package: u32,
}

fn clean(text: &str) -> Result<String, String> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() {
        Err("Type something in the box first.".into())
    } else {
        Ok(text)
    }
}

fn same(left: &str, right: &str) -> bool {
    left.trim().eq_ignore_ascii_case(right.trim())
}

pub fn is_real_link(url: &str) -> bool {
    let url = url.trim();
    let Some(rest) = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
    else {
        return false;
    };
    !rest.contains(' ') && rest.contains('.') && rest.len() > 3 && !rest.starts_with('.')
}

pub fn normalize_handle(raw: &str) -> String {
    raw.trim().trim_start_matches('@').to_ascii_lowercase()
}

/// Sunday is weekday 0. Invalid calendar days return None.
pub fn weekday_index(year: i32, month: u32, day: u32) -> Option<u8> {
    if !(1..=12).contains(&month) || day == 0 || day > 31 {
        return None;
    }
    let month_lengths = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let max_day = if month == 2 && leap {
        29
    } else {
        month_lengths[(month - 1) as usize]
    };
    if day > max_day {
        return None;
    }
    let table = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let year = if month < 3 { year - 1 } else { year };
    let index =
        (year + year / 4 - year / 100 + year / 400 + table[(month - 1) as usize] + day as i32)
            .rem_euclid(7);
    Some(index as u8)
}

pub fn parse_sunday(raw: &str) -> Result<String, String> {
    let text = raw.trim();
    let mut parts = text.split('-');
    let year = parts
        .next()
        .and_then(|part| part.parse::<i32>().ok())
        .filter(|year| (2000..2200).contains(year));
    let month = parts.next().and_then(|part| part.parse::<u32>().ok());
    let day = parts.next().and_then(|part| part.parse::<u32>().ok());
    if parts.next().is_some() {
        return Err("Use a Sunday as YYYY-MM-DD.".into());
    }
    let (Some(year), Some(month), Some(day)) = (year, month, day) else {
        return Err("Use a Sunday as YYYY-MM-DD.".into());
    };
    match weekday_index(year, month, day) {
        Some(0) => Ok(format!("{year:04}-{month:02}-{day:02}")),
        Some(_) => Err("That date is not a Sunday. The review runs on Sunday.".into()),
        None => Err("That date is not a real calendar day.".into()),
    }
}

pub fn parse_hours(raw: &str) -> Result<Option<u16>, String> {
    let text = raw.trim();
    if text.is_empty() {
        return Ok(None);
    }
    if text.chars().any(|ch| !ch.is_ascii_digit()) {
        return Err(
            "Type a whole number of hours, or clear the box. No estimate is stored.".into(),
        );
    }
    let hours: u16 = text
        .parse()
        .map_err(|_| "Type a whole number of hours up to 168.".to_string())?;
    if hours > 168 {
        return Err("A week has 168 hours.".into());
    }
    Ok(Some(hours))
}

pub fn parse_followers(raw: &str) -> Result<Option<u64>, String> {
    let text = raw.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let digits: String = text.chars().filter(|ch| *ch != ',').collect();
    if digits.is_empty() || digits.chars().any(|ch| !ch.is_ascii_digit()) {
        return Err(
            "Type the exact follower count, or leave it blank. K and M are not expanded.".into(),
        );
    }
    digits
        .parse::<u64>()
        .map(Some)
        .map_err(|_| "That follower count is not a whole number.".into())
}

pub fn parse_watch(raw: &str) -> Result<WatchAccount, String> {
    let raw = raw.trim();
    let parts: Vec<&str> = if raw.contains('|') {
        raw.split('|')
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .collect()
    } else {
        Vec::new()
    };
    let (handle, platform, url) = if parts.len() >= 3 {
        (parts[0], parts[1], parts[2])
    } else if parts.len() == 2 {
        (parts[0], "X", parts[1])
    } else {
        let mut words = raw.split_whitespace();
        let handle = words.next().unwrap_or("");
        let url = words.next().unwrap_or("");
        if words.next().is_some() {
            return Err("Use @handle https://… or handle | platform | https://…".into());
        }
        (handle, "X", url)
    };
    let handle = normalize_handle(handle);
    if handle.is_empty() || handle.contains('/') {
        return Err("The account needs a handle.".into());
    }
    if !is_real_link(url) {
        return Err("Every watched account needs a real http(s) link. Nothing was saved.".into());
    }
    Ok(WatchAccount {
        handle,
        platform: {
            let platform = platform.split_whitespace().collect::<Vec<_>>().join(" ");
            if platform.is_empty() {
                "X".into()
            } else {
                platform
            }
        },
        url: url.trim().to_string(),
    })
}

pub fn parse_measured(raw: &str) -> Result<MeasuredPost, String> {
    let parts: Vec<&str> = raw.split('|').map(str::trim).collect();
    if parts.len() != 5 {
        return Err(
            "Measured post: url | likes | reposts | replies | topic. All five, no blanks.".into(),
        );
    }
    if !is_real_link(parts[0]) {
        return Err("A measured post needs a real http(s) link. Nothing was averaged.".into());
    }
    let number = |index: usize, name: &str| -> Result<u64, String> {
        let text = parts[index];
        if text.is_empty() || text.chars().any(|ch| !ch.is_ascii_digit()) {
            return Err(format!(
                "Type the real {name} as a whole number. Missing counts are not treated as zero."
            ));
        }
        text.parse::<u64>()
            .map_err(|_| format!("That {name} count is not a whole number."))
    };
    let topic = clean(parts[4])?;
    Ok(MeasuredPost {
        url: parts[0].to_string(),
        likes: number(1, "likes")?,
        reposts: number(2, "reposts")?,
        replies: number(3, "replies")?,
        topic,
        package_id: String::new(),
    })
}

impl OperatorBook {
    pub fn set_text(&mut self, kind: &str, raw: &str) -> Result<(), String> {
        let text = clean(raw)?;
        let slot = match kind {
            "niche" => &mut self.niche,
            "offer" => &mut self.offer,
            "audience" => &mut self.audience,
            _ => return Err("That field is not on the profile.".into()),
        };
        *slot = text;
        Ok(())
    }

    pub fn set_hours(&mut self, raw: &str) -> Result<(), String> {
        self.hours_per_week = parse_hours(raw)?;
        Ok(())
    }

    pub fn hours_label(&self) -> String {
        match self.hours_per_week {
            Some(hours) => format!("{hours} h/week (typed)"),
            None => "hours unknown".into(),
        }
    }

    pub fn add_channel(&mut self, name: &str) -> Result<usize, String> {
        let name = clean(name)?;
        if self
            .channels
            .iter()
            .any(|channel| same(&channel.name, &name))
        {
            return Err(format!("{name} is already a channel."));
        }
        if self.channels.len() >= MAX_CHANNELS {
            return Err(format!(
                "The board holds {MAX_CHANNELS} channels. Keep 1–2 primary."
            ));
        }
        self.channels.push(OperatorChannel {
            name,
            ..OperatorChannel::default()
        });
        Ok(self.channels.len() - 1)
    }

    pub fn set_followers(&mut self, index: usize, raw: &str) -> Result<(), String> {
        let Some(channel) = self.channels.get_mut(index) else {
            return Err("Pick a channel first.".into());
        };
        channel.followers = parse_followers(raw)?;
        Ok(())
    }

    pub fn toggle_primary(&mut self, index: usize) -> Result<(), String> {
        let Some(channel) = self.channels.get(index) else {
            return Err("Pick a channel first.".into());
        };
        if !channel.primary {
            let primary = self.channels.iter().filter(|item| item.primary).count();
            if primary >= PRIMARY_MAX {
                return Err(
                    "Keep 1–2 primary channels. Turn one off before adding another.".into(),
                );
            }
        }
        self.channels[index].primary = !self.channels[index].primary;
        Ok(())
    }

    pub fn cycle_job(&mut self, index: usize) -> Result<ChannelJob, String> {
        let Some(channel) = self.channels.get_mut(index) else {
            return Err("Pick a channel first.".into());
        };
        channel.job = channel.job.cycle();
        Ok(channel.job)
    }

    pub fn toggle_format(&mut self, index: usize, slot: FormatSlot) -> Result<bool, String> {
        let Some(channel) = self.channels.get_mut(index) else {
            return Err("Pick a channel first.".into());
        };
        let next = !channel.formats.get(slot);
        channel.formats.set(slot, next);
        Ok(next)
    }

    pub fn add_watch(&mut self, raw: &str) -> Result<(), String> {
        let account = parse_watch(raw)?;
        if self.watchlist.iter().any(|item| {
            normalize_handle(&item.handle) == account.handle
                && same(&item.platform, &account.platform)
        }) {
            return Err(format!(
                "@{} on {} is already on the watchlist.",
                account.handle, account.platform
            ));
        }
        if self.watchlist.len() >= MAX_WATCH {
            return Err(format!("The watchlist holds {MAX_WATCH} accounts."));
        }
        self.watchlist.push(account);
        Ok(())
    }

    pub fn keep_outlier(&mut self, outlier: SavedOutlier) -> Result<(), String> {
        if !is_real_link(&outlier.url) {
            return Err("That post has no real link, so it was not kept.".into());
        }
        if outlier.score == 0
            || (outlier.likes == 0 && outlier.reposts == 0 && outlier.replies == 0)
        {
            return Err("That post has no engagement numbers, so it was not kept.".into());
        }
        if outlier.baseline.trim().is_empty() || !outlier.baseline.contains("MEASURED") {
            return Err("That post has no measured baseline, so it was not kept.".into());
        }
        if self
            .outliers
            .iter()
            .any(|item| item.id == outlier.id || item.url == outlier.url)
        {
            return Err("That outlier is already kept.".into());
        }
        if self.outliers.len() >= MAX_OUTLIERS {
            return Err(format!(
                "The board holds {MAX_OUTLIERS} outliers. Remove one in the file if you need room."
            ));
        }
        self.outliers.push(outlier);
        Ok(())
    }

    pub fn add_topic(&mut self, name: &str) -> Result<usize, String> {
        let name = clean(name)?;
        if self.topics.iter().any(|topic| same(&topic.name, &name)) {
            return Err(format!("Topic \"{name}\" is already grouped."));
        }
        let ids: Vec<String> = self
            .outliers
            .iter()
            .filter(|outlier| outlier.topic.trim().is_empty())
            .map(|outlier| outlier.id.clone())
            .collect();
        if ids.is_empty() {
            return Err("Keep an outlier first. Every saved outlier is already in a topic.".into());
        }
        if self.topics.len() >= MAX_TOPICS {
            return Err(format!("The board holds {MAX_TOPICS} topics."));
        }
        for outlier in &mut self.outliers {
            if ids.iter().any(|id| id == &outlier.id) {
                outlier.topic = name.clone();
            }
        }
        self.topics.push(TopicGroup {
            name,
            outlier_ids: ids,
            signals: Vec::new(),
        });
        Ok(self.topics.len() - 1)
    }

    pub fn add_signal(&mut self, topic: usize, kind: SignalKind, text: &str) -> Result<(), String> {
        let text = clean(text)?;
        let Some(group) = self.topics.get_mut(topic) else {
            return Err("Pick a topic group first.".into());
        };
        if group.signals.len() >= MAX_SIGNALS {
            return Err(format!("That topic holds {MAX_SIGNALS} notes."));
        }
        group.signals.push(SignalNote {
            kind,
            text,
            measured: false,
        });
        Ok(())
    }

    pub fn add_angle(&mut self, topic: &str, only_i: &str) -> Result<usize, String> {
        let topic = clean(topic)?;
        let only_i = clean(only_i)?;
        if self.angles.len() >= MAX_ANGLES {
            return Err(format!("The board holds {MAX_ANGLES} angles."));
        }
        self.angles.push(Angle {
            topic,
            only_i,
            shape: AngleShape::HowTo,
            ..Angle::default()
        });
        Ok(self.angles.len() - 1)
    }

    pub fn cycle_angle(angle: &mut Angle, which: &str) {
        match which {
            "mode" => angle.mode = angle.mode.cycle(),
            "funnel" => angle.funnel = angle.funnel.cycle(),
            "shape" => angle.shape = angle.shape.cycle(),
            _ => {}
        }
    }

    fn next_id(&mut self) -> String {
        self.next_package = self.next_package.saturating_add(1);
        format!("p{}", self.next_package)
    }

    pub fn add_package(&mut self, idea: &str) -> Result<usize, String> {
        let idea = clean(idea)?;
        if self.packages.len() >= MAX_PACKAGES {
            return Err(format!("The board holds {MAX_PACKAGES} packages."));
        }
        let id = self.next_id();
        self.packages.push(ContentPackage {
            id,
            idea,
            ..ContentPackage::default()
        });
        let index = self.packages.len() - 1;
        self.active_package = Some(index);
        Ok(index)
    }

    pub fn package_mut(&mut self, index: usize) -> Result<&mut ContentPackage, String> {
        self.packages
            .get_mut(index)
            .ok_or_else(|| "Pick a package first.".into())
    }

    pub fn active(&self) -> Option<&ContentPackage> {
        self.active_package
            .and_then(|index| self.packages.get(index))
    }

    pub fn push_title(&mut self, index: usize, title: &str) -> Result<(), String> {
        let title = clean(title)?;
        let package = self.package_mut(index)?;
        if package.titles.len() >= TITLE_SLOTS {
            return Err(format!("A package holds {TITLE_SLOTS} titles."));
        }
        if package.titles.iter().any(|item| same(item, &title)) {
            return Err("That title is already on the package.".into());
        }
        package.titles.push(title);
        Ok(())
    }

    pub fn set_image(&mut self, index: usize, words: &str) -> Result<(), String> {
        let words = clean(words)?;
        let count = words.split_whitespace().count();
        if !(1..=IMAGE_WORD_MAX).contains(&count) {
            return Err(format!(
                "The image is one concept, {IMAGE_WORD_MAX} words or fewer."
            ));
        }
        let lower = words.to_ascii_lowercase();
        if lower
            .split_whitespace()
            .any(|word| word == "and" || word == "&")
            || words.contains(',')
            || words.contains('/')
            || words.contains('+')
        {
            return Err("Keep a single image concept. Drop the second idea.".into());
        }
        self.package_mut(index)?.image_words = words;
        Ok(())
    }

    pub fn push_hook(&mut self, index: usize, hook: &str) -> Result<(), String> {
        let hook = clean(hook)?;
        let package = self.package_mut(index)?;
        if package.hooks.len() >= HOOK_SLOTS {
            return Err(format!("A package holds {HOOK_SLOTS} hooks."));
        }
        package.hooks.push(hook);
        Ok(())
    }

    pub fn set_package_text(&mut self, index: usize, kind: &str, raw: &str) -> Result<(), String> {
        let text = if raw.trim().is_empty() && kind == "timing" {
            String::new()
        } else if kind == "structure" {
            let text = raw.trim().to_string();
            if text.is_empty() {
                String::new()
            } else if !is_real_link(&text) {
                return Err(
                    "The structure source has to be a real http(s) link, or stay blank.".into(),
                );
            } else {
                text
            }
        } else {
            clean(raw)?
        };
        let package = self.package_mut(index)?;
        match kind {
            "promise" => package.promise = text,
            "cta" => package.cta = text,
            "timing" => package.timing = text,
            "structure" => package.structure_url = text,
            "draft" => package.draft = text,
            _ => return Err("That package field is not editable.".into()),
        }
        Ok(())
    }

    pub fn toggle_trigger(&mut self, index: usize, trigger: usize) -> Result<bool, String> {
        let package = self.package_mut(index)?;
        if trigger >= 5 {
            return Err("That trigger is not on the score.".into());
        }
        let next = !package.triggers.get(trigger);
        package.triggers.set(trigger, next);
        Ok(next)
    }

    pub fn toggle_presentation(&mut self, index: usize, item: usize) -> Result<bool, String> {
        let package = self.package_mut(index)?;
        if item >= 5 {
            return Err("That presentation check is not on the list.".into());
        }
        let next = !package.presentation.get(item);
        package.presentation.set(item, next);
        Ok(next)
    }

    pub fn cycle_skill(&mut self, index: usize) -> Result<SkillCall, String> {
        if index >= 4 {
            return Err("That skill is not on the audit.".into());
        }
        let call = self.skills.rows()[index].1.cycle();
        self.skills.set(index, call);
        Ok(call)
    }

    pub fn add_review(&mut self, sunday: &str) -> Result<usize, String> {
        let sunday = parse_sunday(sunday)?;
        if self.reviews.iter().any(|review| review.sunday == sunday) {
            return Err(format!("{sunday} already has a review."));
        }
        if self.reviews.len() >= MAX_REVIEWS {
            return Err("A year of Sunday reviews is already saved.".into());
        }
        self.reviews.push(WeeklyReview {
            sunday,
            ..WeeklyReview::default()
        });
        Ok(self.reviews.len() - 1)
    }

    pub fn add_measured(&mut self, review: usize, raw: &str) -> Result<(), String> {
        if self.reviews.get(review).is_none() {
            return Err("Set the Sunday date first.".into());
        }
        let mut post = parse_measured(raw)?;
        if self.reviews[review].posts.len() >= MAX_MEASURED {
            return Err(format!("A Sunday holds {MAX_MEASURED} measured posts."));
        }
        if self.reviews[review]
            .posts
            .iter()
            .any(|item| item.url == post.url)
        {
            return Err("That link is already in this Sunday's measured list.".into());
        }
        if let Some(package) = self.active() {
            post.package_id = package.id.clone();
        }
        self.reviews[review].posts.push(post);
        Ok(())
    }

    pub fn add_guess(&mut self, review: usize, raw: &str) -> Result<(), String> {
        let text = clean(raw)?;
        let Some(slot) = self.reviews.get_mut(review) else {
            return Err("Set the Sunday date first.".into());
        };
        if slot.guesses.len() >= MAX_GUESSES {
            return Err(format!("A Sunday holds {MAX_GUESSES} guesses."));
        }
        slot.guesses.push(text);
        Ok(())
    }

    pub fn set_winner(&mut self, review: usize, url: &str) -> Result<(), String> {
        let Some(slot) = self.reviews.get_mut(review) else {
            return Err("Set the Sunday date first.".into());
        };
        if !slot.posts.iter().any(|post| post.url == url) {
            return Err("The winner has to be one of this Sunday's measured posts.".into());
        }
        slot.winner_url = url.to_string();
        Ok(())
    }

    pub fn set_big_idea(&mut self, raw: &str) -> Result<(), String> {
        let text = raw.trim();
        if text.is_empty() {
            self.attention.big_idea.clear();
            return Ok(());
        }
        self.attention.big_idea = clean(text)?;
        Ok(())
    }

    pub fn set_weight_counts(&mut self, raw: &str) -> Result<(), String> {
        let text = raw.trim();
        if text.is_empty() {
            self.weight_counts.clear();
            return Ok(());
        }
        parse_signal_counts(text)?;
        self.weight_counts = text.to_string();
        Ok(())
    }

    pub fn hand_run_blockers(&self) -> Vec<String> {
        let mut blockers = Vec::new();
        if self.audience.trim().is_empty() {
            blockers.push("Name the one person you are writing to.".into());
        }
        let primary: Vec<&OperatorChannel> = self
            .channels
            .iter()
            .filter(|channel| channel.primary)
            .collect();
        if !(1..=PRIMARY_MAX).contains(&primary.len()) {
            blockers.push("Pick 1–2 primary channels.".into());
        }
        if primary
            .iter()
            .any(|channel| channel.job == ChannelJob::Unset)
        {
            blockers.push("Label each primary channel rented for reach or owned for trust.".into());
        }
        if self.watchlist.len() < WATCHLIST_MIN {
            blockers.push(format!(
                "Watchlist has {} of {WATCHLIST_MIN} accounts with real links.",
                self.watchlist.len()
            ));
        }
        blockers
    }

    pub fn mark_hand_run(&mut self) -> Result<(), String> {
        let blockers = self.hand_run_blockers();
        if !blockers.is_empty() {
            return Err(blockers.join(" "));
        }
        self.hand_ran = true;
        Ok(())
    }

    pub fn approve_weekly(&mut self) -> Result<(), String> {
        if !self.hand_ran {
            return Err("Run steps 1–2 by hand first. The Sunday checklist stays off.".into());
        }
        self.weekly_ok = true;
        Ok(())
    }
}

pub fn operator_file(data_root: &Path) -> PathBuf {
    data_root.join(OPERATOR_FILE)
}

pub fn load_operator(data_root: &Path) -> OperatorBook {
    std::fs::read_to_string(operator_file(data_root))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save_operator(data_root: &Path, book: &OperatorBook) -> Result<(), String> {
    std::fs::create_dir_all(data_root).map_err(|error| error.to_string())?;
    let text = serde_json::to_string_pretty(book).map_err(|error| error.to_string())?;
    std::fs::write(operator_file(data_root), text).map_err(|error| error.to_string())
}
