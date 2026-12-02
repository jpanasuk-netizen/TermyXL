//! @benmathew's 1 Dec 2026 X signal weights.
//!
//! These are reference weights from
//! https://x.com/benmathew/status/2127869969627336994
//! They are not the reader's analytics. A blank count is left out. It is not
//! stored as zero. Nothing here posts or replies.

use serde::{Deserialize, Serialize};

pub const BENMATHEW_SOURCE: &str = "@benmathew · 1 Dec 2026 reference weights";
pub const BENMATHEW_URL: &str = "https://x.com/benmathew/status/2127869969627336994";
pub const BENMATHEW_NOT_ANALYTICS: &str = "Reference weights, not your X analytics.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    CopyLink,
    MutualReply,
    Reply,
    Quote,
    DmShare,
    Follow,
    Share,
    Repost,
    Like,
    PostClick,
    LinkClick,
    Report,
    Mute,
    NotInterested,
    Block,
    NotDwelled,
}

impl Signal {
    pub const POSITIVE: [Signal; 11] = [
        Signal::CopyLink,
        Signal::MutualReply,
        Signal::Reply,
        Signal::Quote,
        Signal::DmShare,
        Signal::Follow,
        Signal::Share,
        Signal::Repost,
        Signal::Like,
        Signal::PostClick,
        Signal::LinkClick,
    ];

    pub const PENALTIES: [Signal; 5] = [
        Signal::Report,
        Signal::Mute,
        Signal::NotInterested,
        Signal::Block,
        Signal::NotDwelled,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Signal::CopyLink => "Copy link",
            Signal::MutualReply => "Mutual follower reply",
            Signal::Reply => "Reply",
            Signal::Quote => "Quote",
            Signal::DmShare => "DM share",
            Signal::Follow => "Follow",
            Signal::Share => "General share",
            Signal::Repost => "Repost",
            Signal::Like => "Like",
            Signal::PostClick => "Post click",
            Signal::LinkClick => "External link click",
            Signal::Report => "Report",
            Signal::Mute => "Mute",
            Signal::NotInterested => "Not interested",
            Signal::Block => "Block",
            Signal::NotDwelled => "Not dwelled",
        }
    }

    /// Weight in thousandths of a like-point. 28.25 is 28250.
    pub fn weight_milli(self) -> i64 {
        match self {
            Signal::CopyLink | Signal::MutualReply => 28_250,
            Signal::Reply | Signal::Quote | Signal::DmShare => 7_060,
            Signal::Follow => 5_650,
            Signal::Share => 2_990,
            Signal::Repost => 1_410,
            Signal::Like => 1_000,
            Signal::PostClick => 390,
            Signal::LinkClick => 280,
            Signal::Report => -330_510,
            Signal::Mute => -83_050,
            Signal::NotInterested => -74_960,
            Signal::Block => -44_070,
            Signal::NotDwelled => -28,
        }
    }

    pub fn weight_label(self) -> String {
        format_milli(self.weight_milli())
    }

    pub fn times_a_like(self) -> String {
        let milli = self.weight_milli() * 1000 / Signal::Like.weight_milli();
        format!("{}× a like", format_milli(milli))
    }

    pub fn positive(self) -> bool {
        self.weight_milli() > 0
    }
}

pub fn format_milli(milli: i64) -> String {
    let sign = if milli < 0 { "-" } else { "" };
    let milli = milli.abs();
    let whole = milli / 1000;
    let frac = milli % 1000;
    if frac == 0 {
        format!("{sign}{whole}.0")
    } else if frac % 10 == 0 {
        format!("{sign}{whole}.{:02}", frac / 10)
    } else {
        format!("{sign}{whole}.{frac:03}")
    }
}

pub fn takeaway() -> String {
    format!(
        "{BENMATHEW_NOT_ANALYTICS} A copy link or a mutual-follower reply is {}. A reply, quote, or DM share is {}. Empty likes are the small signal. Source: {BENMATHEW_SOURCE} · {BENMATHEW_URL}",
        Signal::CopyLink.times_a_like(),
        Signal::Reply.times_a_like()
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedCount {
    pub signal: Signal,
    pub count: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceScore {
    pub total_milli: i64,
    pub lines: Vec<String>,
    pub summary: String,
}

pub fn reference_score(counts: &[TypedCount]) -> ReferenceScore {
    if counts.is_empty() {
        return ReferenceScore {
            total_milli: 0,
            lines: Vec::new(),
            summary: format!(
                "{BENMATHEW_NOT_ANALYTICS} No counts typed. Missing signals are left out, not treated as zero."
            ),
        };
    }
    let mut total = 0_i64;
    let mut lines = Vec::new();
    for item in counts {
        let product = item.count as i64 * item.signal.weight_milli();
        total = total.saturating_add(product);
        lines.push(format!(
            "{} · you typed {} × {} = {} · {BENMATHEW_NOT_ANALYTICS}",
            item.signal.title(),
            item.count,
            item.signal.weight_label(),
            format_milli(product)
        ));
    }
    ReferenceScore {
        total_milli: total,
        summary: format!(
            "Reference score {} from counts you typed × {BENMATHEW_SOURCE}. {BENMATHEW_NOT_ANALYTICS}",
            format_milli(total)
        ),
        lines,
    }
}

pub fn parse_signal_counts(raw: &str) -> Result<Vec<TypedCount>, String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Ok(Vec::new());
    }
    let mut counts = Vec::new();
    for chunk in raw.split([',', '\n', ';']) {
        let chunk = chunk.trim().trim_matches(|ch: char| ch == ':');
        if chunk.is_empty() {
            continue;
        }
        let mut words: Vec<&str> = chunk.split_whitespace().collect();
        let Some(last) = words.pop() else {
            continue;
        };
        let count = parse_count(last)?;
        let name = words.join(" ");
        let Some(signal) = signal_from_name(&name) else {
            return Err(format!(
                "\"{name}\" is not one of the @benmathew reference signals. Nothing was filled in."
            ));
        };
        if counts.iter().any(|item: &TypedCount| item.signal == signal) {
            return Err(format!(
                "{} is listed twice. Type each signal once.",
                signal.title()
            ));
        }
        counts.push(TypedCount { signal, count });
    }
    if counts.is_empty() {
        return Err("Type a signal and a whole-number count, such as copy link 1, reply 2.".into());
    }
    Ok(counts)
}

fn parse_count(raw: &str) -> Result<u64, String> {
    if raw.is_empty() || raw.chars().any(|ch| !ch.is_ascii_digit()) {
        return Err(format!(
            "\"{raw}\" is not a whole-number count. K and M are not expanded, and a blank is not zero."
        ));
    }
    raw.parse::<u64>()
        .map_err(|_| format!("\"{raw}\" is not a whole-number count."))
}

fn signal_from_name(name: &str) -> Option<Signal> {
    let name = name
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase();
    let name = name.as_str();
    Some(match name {
        "copy" | "copy link" | "copylink" => Signal::CopyLink,
        "mutual" | "mutual reply" | "mutual follower reply" | "mutual follower" => {
            Signal::MutualReply
        }
        "reply" | "replies" => Signal::Reply,
        "quote" | "quotes" => Signal::Quote,
        "dm" | "dm share" | "share dm" => Signal::DmShare,
        "follow" | "follows" => Signal::Follow,
        "share" | "general share" => Signal::Share,
        "repost" | "reposts" => Signal::Repost,
        "like" | "likes" => Signal::Like,
        "click" | "post click" => Signal::PostClick,
        "link" | "link click" | "external" | "external link" | "external link click" => {
            Signal::LinkClick
        }
        "report" | "reports" => Signal::Report,
        "mute" | "mutes" => Signal::Mute,
        "not interested" => Signal::NotInterested,
        "block" | "blocks" => Signal::Block,
        "not dwelled" | "dwell" | "skip" => Signal::NotDwelled,
        _ => return None,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlopKind {
    EngagementBait,
    LowEffort,
    SpamRisk,
    InstantReply,
}

impl SlopKind {
    pub fn label(self) -> &'static str {
        match self {
            SlopKind::EngagementBait => "engagement bait",
            SlopKind::LowEffort => "low-effort reply",
            SlopKind::SpamRisk => "spam pattern",
            SlopKind::InstantReply => "instant reply",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlopFlag {
    pub kind: SlopKind,
    pub detail: String,
}

const BAIT: &[&str] = &[
    "like if you",
    "like if u ",
    "rt if",
    "repost if you",
    "retweet if",
    "comment yes if",
    "tag a friend",
    "tag 3",
    "follow for follow",
    "smash that like",
    "double tap if",
];

const LOW_EFFORT: &[&str] = &[
    "nice",
    "nice post",
    "great",
    "great post",
    "awesome",
    "cool",
    "love this",
    "so true",
    "this",
    "same",
    "facts",
    "100",
    "gm",
    "gn",
    "good morning",
    "good night",
    "you got this",
    "believe in yourself",
    "stay positive",
    "lets go",
    "let's go",
    "lfg",
    "wow",
    "agreed",
    "exactly",
    "yes",
    "yep",
    "true",
    "real",
    "based",
    "fire",
];

const SPAM: &[&str] = &[
    "follow me",
    "check my bio",
    "link in bio",
    "giveaway",
    "dm me for",
    "free followers",
    "follow back",
    "must follow",
];

pub fn slop_flags(text: &str) -> Vec<SlopFlag> {
    let mut flags = Vec::new();
    let lower = text.to_ascii_lowercase();
    if BAIT.iter().any(|needle| lower.contains(needle)) {
        flags.push(SlopFlag {
            kind: SlopKind::EngagementBait,
            detail: "Engagement bait (\"like if you agree\" and its cousins) trains empty likes. Non-blocking.".into(),
        });
    }
    let flat = normalize_reply(text);
    if LOW_EFFORT.contains(&flat.as_str()) {
        flags.push(SlopFlag {
            kind: SlopKind::LowEffort,
            detail:
                "This reads as a low-effort reply (nice, gm, generic motivation). Non-blocking."
                    .into(),
        });
    }
    let links = lower.matches("http://").count() + lower.matches("https://").count();
    if SPAM.iter().any(|needle| lower.contains(needle)) || links > 3 {
        flags.push(SlopFlag {
            kind: SlopKind::SpamRisk,
            detail: "Spam-shaped pattern. These draw mutes and reports. Non-blocking.".into(),
        });
    }
    if matches!(flat.as_str(), "+" | "^^" | "^" | "this" | "same") {
        flags.push(SlopFlag {
            kind: SlopKind::InstantReply,
            detail: "A one-token pile-on reads like an instant second reply. Non-blocking.".into(),
        });
    }
    flags
}

fn normalize_reply(text: &str) -> String {
    text.chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch.is_whitespace() || ch == '\'' {
                ch.to_ascii_lowercase()
            } else if ch == '+' || ch == '^' {
                ch
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// `None` means the delay is unknown, so no timing flag is invented.
pub fn instant_reply_flag(seconds_after: Option<u64>) -> Option<SlopFlag> {
    match seconds_after {
        Some(seconds) if seconds < 2 => Some(SlopFlag {
            kind: SlopKind::InstantReply,
            detail: format!(
                "A reply {seconds}s after the post is an instant second reply. It can draw mutes. Non-blocking. Nothing is sent."
            ),
        }),
        _ => None,
    }
}

pub fn slop_summary(text: &str) -> String {
    let flags = slop_flags(text);
    if text.trim().is_empty() {
        return "Anti-slop · nothing to check yet. Flags do not block a draft.".into();
    }
    if flags.is_empty() {
        return "Anti-slop · no bait, low-effort reply, or spam pattern in this text. Flags do not block a draft.".into();
    }
    let kinds = flags
        .iter()
        .map(|flag| flag.kind.label())
        .collect::<Vec<_>>()
        .join(", ");
    format!("Anti-slop · non-blocking · {kinds}")
}

pub fn reply_shape(text: &str) -> String {
    let flags = slop_flags(text);
    let mutual = Signal::MutualReply.weight_label();
    if flags
        .iter()
        .any(|flag| flag.kind == SlopKind::LowEffort || flag.kind == SlopKind::InstantReply)
    {
        return format!(
            "Reply note · add data, a counter-angle, or a specific example. A mutual-follower reply is the {mutual} reference weight only when it starts a real back-and-forth. This desk does not know who follows you back, and it will not reply for you."
        );
    }
    let lower = text.to_ascii_lowercase();
    let substantial = text.split_whitespace().count() >= 12
        || text.chars().any(|ch| ch.is_ascii_digit())
        || [
            "for example",
            "counter",
            "actually",
            "in my",
            "because",
            "the data",
        ]
        .iter()
        .any(|needle| lower.contains(needle));
    if substantial {
        format!(
            "Reply note · local read · this adds something. If they follow you back, that shape is the {mutual} reference weight. This desk does not know who is a mutual. Nothing is sent."
        )
    } else {
        format!(
            "Reply note · add data, a counter-angle, or a specific example before you send. Mutual-follower reply reference weight is {mutual}. This desk does not know who is a mutual, and it will not reply for you."
        )
    }
}

pub fn reply_banner() -> String {
    format!(
        "{}\nIf they follow you back, a reply that adds data, a counter-angle, or a specific example is the mutual-reply reference weight ({}). This desk does not know who is a mutual, and it will not reply for you.\nA second reply in the same second can draw mutes and reports. Nothing is sent from here.\nVideo cues, when you use video: vertical 9:16, 15–60 seconds, an original demo or breakdown, hook in the first 1–2 seconds.",
        takeaway(),
        Signal::MutualReply.weight_label()
    )
}

pub fn signal_coach_line(text: &str, guard: &Guardrails) -> String {
    format!(
        "{} · {} · {}",
        BENMATHEW_SOURCE,
        guard.summary(),
        slop_summary(text)
    )
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Guardrails {
    #[serde(default)]
    pub worth_copy_or_dm: bool,
    #[serde(default)]
    pub sparks_reply: bool,
    #[serde(default)]
    pub original: bool,
    #[serde(default)]
    pub mutual_would: bool,
    #[serde(default)]
    pub video_vertical: bool,
    #[serde(default)]
    pub video_length: bool,
    #[serde(default)]
    pub video_original: bool,
    #[serde(default)]
    pub video_hook: bool,
}

impl Guardrails {
    pub const QUESTIONS: [&'static str; 4] = [
        "Worth copying or DMing to someone?",
        "Sparks a real reply or quote?",
        "Original info, research, or a guide, rather than noise?",
        "Would a mutual actually engage?",
    ];

    pub const VIDEO: [&'static str; 4] = [
        "Vertical 9:16",
        "15–60 seconds",
        "Original demo or breakdown",
        "Hook in the first 1–2 seconds",
    ];

    pub fn question(self, index: usize) -> bool {
        match index {
            0 => self.worth_copy_or_dm,
            1 => self.sparks_reply,
            2 => self.original,
            3 => self.mutual_would,
            _ => false,
        }
    }

    pub fn set_question(&mut self, index: usize, on: bool) {
        match index {
            0 => self.worth_copy_or_dm = on,
            1 => self.sparks_reply = on,
            2 => self.original = on,
            3 => self.mutual_would = on,
            _ => {}
        }
    }

    pub fn video(self, index: usize) -> bool {
        match index {
            0 => self.video_vertical,
            1 => self.video_length,
            2 => self.video_original,
            3 => self.video_hook,
            _ => false,
        }
    }

    pub fn set_video(&mut self, index: usize, on: bool) {
        match index {
            0 => self.video_vertical = on,
            1 => self.video_length = on,
            2 => self.video_original = on,
            3 => self.video_hook = on,
            _ => {}
        }
    }

    pub fn summary(self) -> String {
        let answered = (0..4).filter(|index| self.question(*index)).count();
        format!("Pre-post {answered}/4 · your call, not a score. Flags do not block the draft.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn published_weights_match_the_dec_2026_table() {
        let published = [
            (Signal::CopyLink, "28.25"),
            (Signal::MutualReply, "28.25"),
            (Signal::Reply, "7.06"),
            (Signal::Quote, "7.06"),
            (Signal::DmShare, "7.06"),
            (Signal::Follow, "5.65"),
            (Signal::Share, "2.99"),
            (Signal::Repost, "1.41"),
            (Signal::Like, "1.0"),
            (Signal::PostClick, "0.39"),
            (Signal::LinkClick, "0.28"),
            (Signal::Report, "-330.51"),
            (Signal::Mute, "-83.05"),
            (Signal::NotInterested, "-74.96"),
            (Signal::Block, "-44.07"),
            (Signal::NotDwelled, "-0.028"),
        ];
        assert_eq!(published.len(), 16);
        for (signal, label) in published {
            assert_eq!(signal.weight_label(), label, "{}", signal.title());
        }
        assert_eq!(Signal::CopyLink.times_a_like(), "28.25× a like");
        assert_eq!(Signal::MutualReply.times_a_like(), "28.25× a like");
        assert_eq!(Signal::Reply.times_a_like(), "7.06× a like");
        assert_eq!(Signal::Quote.times_a_like(), Signal::DmShare.times_a_like());
        assert!(Signal::Report.weight_milli() < Signal::Mute.weight_milli());
        assert!(Signal::NotDwelled.weight_milli() < 0);
        let line = takeaway();
        assert!(line.contains(BENMATHEW_NOT_ANALYTICS));
        assert!(line.contains(BENMATHEW_URL));
        assert!(line.contains("28.25× a like"));
        assert!(line.contains("7.06× a like"));
        assert!(line.contains("Empty likes"));
    }

    #[test]
    fn reference_score_uses_only_typed_counts() {
        let empty = reference_score(&[]);
        assert!(empty.summary.contains("left out"));
        assert!(!empty.summary.contains("28.25"));
        let counts = parse_signal_counts("copy link 2, reply 1").unwrap();
        let score = reference_score(&counts);
        assert_eq!(score.lines.len(), 2);
        assert!(score.summary.contains("56.50") || score.lines[0].contains("56.50"));
        assert!(score.summary.contains(BENMATHEW_NOT_ANALYTICS));
        assert!(!score.summary.contains("your analytics show"));
        assert!(parse_signal_counts("copy link 10k").is_err());
        assert!(parse_signal_counts("likes").is_err());
        assert!(parse_signal_counts("copy link 1, copy 2").is_err());
        let partial = reference_score(&parse_signal_counts("like 4").unwrap());
        assert_eq!(partial.lines.len(), 1);
        assert!(!partial.lines[0].contains("Copy link"));
    }

    #[test]
    fn slop_flags_are_non_blocking_and_do_not_invent_timing() {
        let bait = slop_flags("Like if you agree this is the one");
        assert!(
            bait.iter()
                .any(|flag| flag.kind == SlopKind::EngagementBait)
        );
        assert!(slop_summary("Like if you agree").contains("non-blocking"));
        assert!(
            slop_flags("Nice!")
                .iter()
                .any(|flag| flag.kind == SlopKind::LowEffort)
        );
        assert!(
            slop_flags("gm")
                .iter()
                .any(|flag| flag.kind == SlopKind::LowEffort)
        );
        assert!(
            slop_flags("Believe in yourself")
                .iter()
                .any(|flag| flag.kind == SlopKind::LowEffort)
        );
        assert!(slop_flags("Ship the desk in a week\nOne column.").is_empty());
        assert!(slop_flags("I like if the build is green").is_empty());
        assert!(
            slop_flags("Check my bio for the giveaway")
                .iter()
                .any(|flag| flag.kind == SlopKind::SpamRisk)
        );
        assert!(instant_reply_flag(None).is_none());
        assert!(instant_reply_flag(Some(0)).is_some());
        assert!(instant_reply_flag(Some(1)).is_some());
        assert!(instant_reply_flag(Some(2)).is_none());
        let shape = reply_shape(
            "For example, the median moved by 3 after the fix because the column was empty.",
        );
        assert!(shape.contains("28.25"));
        assert!(shape.contains("does not know who"));
        assert!(reply_shape("nice").contains("add data"));
        let guard = Guardrails::default();
        assert!(guard.summary().contains("do not block"));
        assert_eq!((0..4).filter(|index| guard.question(*index)).count(), 0);
    }
}
