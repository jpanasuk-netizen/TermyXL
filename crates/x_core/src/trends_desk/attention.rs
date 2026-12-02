//! @VibeMarketer_ attention principles, 1 Dec 2026.
//!
//! Eight studies from
//! https://x.com/VibeMarketer_/status/2127767442130944446
//! The numbers below are those studies' reported results. They are not the
//! reader's metrics. Brain maps on the source post are illustrative.
//! Nothing here posts.

use serde::{Deserialize, Serialize};

pub const VIBE_SOURCE: &str = "@VibeMarketer_ · 1 Dec 2026 reference principles";
pub const VIBE_URL: &str = "https://x.com/VibeMarketer_/status/2127767442130944446";
pub const VIBE_NOT_YOURS: &str =
    "Study findings, not your metrics. Brain maps on the source post are illustrative.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Study {
    pub index: u8,
    pub citation: &'static str,
    pub title: &'static str,
    /// The study's own reported figure. Never a user's result.
    pub reported: &'static str,
    pub steal: &'static str,
}

pub const STUDIES: [Study; 8] = [
    Study {
        index: 1,
        citation: "Fors Marsh for Facebook & Twitter · 2016",
        title: "One blink",
        reported: "Their mobile-feed study: 0.25s was enough to remember a post. They put the average look at about 1.7s.",
        steal: "Make the first line and image make sense in one blink.",
    },
    Study {
        index: 2,
        citation: "Bakhshi et al. · 2014 · 1.1M photos",
        title: "A face",
        reported: "Their Instagram set: photos with a face had +38% likes and +32% comments after follower count.",
        steal: "Add a face to the visual, even a small one in the corner.",
    },
    Study {
        index: 3,
        citation: "Sajjacholapunt & Ball · 2014 · eye-tracking",
        title: "Where the face looks",
        reported: "In their eye-tracking study, a sideways gaze pulled attention to the text. A stare kept it on the face.",
        steal: "Turn the person in the image toward the headline.",
    },
    Study {
        index: 4,
        citation: "Robertson et al. · Nature Human Behaviour · 2023",
        title: "Lead with the problem",
        reported: "Across their 105,000 headlines and 370 million views, each extra negative word was +2.3% clicks. Positive words lowered clicks.",
        steal: "Lead with the problem.",
    },
    Study {
        index: 5,
        citation: "Rathje et al. · PNAS · 2021 · 2.7M posts",
        title: "A common enemy",
        reported: "In their set, posts about the other side were shared about 2x as often, and each \"them\" word was +67% odds.",
        steal: "Say what you stand against.",
    },
    Study {
        index: 6,
        citation: "Berger & Milkman · Wharton · 2012",
        title: "A loud feeling",
        reported: "In their New York Times set, awe, anger, and anxiety were shared more. Sadness was shared less.",
        steal: "Aim for wow or that's unfair. Meh gets scrolled.",
    },
    Study {
        index: 7,
        citation: "Santos, Leve & Pratkanis · 1994",
        title: "An odd number",
        reported: "In their ask, \"17 cents\" beat \"a quarter\".",
        steal: "Use an exact odd number you actually have. Do not invent one.",
    },
    Study {
        index: 8,
        citation: "Fazio et al. · Vanderbilt & Duke · 2015",
        title: "Say it again",
        reported: "In their study, a statement felt more true after people had seen it, even when they knew the answer.",
        steal: "Say the one big idea in every post.",
    },
];

pub const INTERRUPTS: [&str; 8] = [
    "The mistake in the first line: ____.",
    "A face in the corner, looking at this line.",
    "What I stand against: ____.",
    "The part that feels unfair: ____.",
    "The exact number, the real one: ____.",
    "Same idea, said again: ____.",
    "First line a stranger can get in one blink: ____.",
    "The problem, then the fix: ____.",
];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttentionPrefs {
    #[serde(default)]
    pub big_idea: String,
    /// The person says the image has a face. The desk cannot see the image.
    #[serde(default)]
    pub face_in_image: bool,
    /// The person says that face looks at the headline.
    #[serde(default)]
    pub gaze_at_headline: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttentionCue {
    pub study: u8,
    pub title: &'static str,
    pub hit: bool,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttentionRead {
    pub cues: Vec<AttentionCue>,
    pub summary: String,
}

pub fn attention_read(text: &str, image_words: &str, prefs: &AttentionPrefs) -> AttentionRead {
    let first = first_line(text);
    let lower = text.to_ascii_lowercase();
    let image = image_words.to_ascii_lowercase();
    let face_named = image
        .split_whitespace()
        .any(|word| word == "face" || word == "faces");
    let cues = vec![
        cue(1, blink(&first)),
        cue(2, prefs.face_in_image || face_named),
        cue(3, prefs.gaze_at_headline),
        cue(4, leads_with_problem(&first)),
        cue(5, names_an_enemy(&lower)),
        cue(6, loud_feeling(&lower)),
        cue(7, has_odd_number(text)),
        cue(8, repeats_idea(text, &prefs.big_idea)),
    ];
    let hits = cues.iter().filter(|item| item.hit).count();
    AttentionRead {
        summary: format!(
            "Attention · {VIBE_SOURCE} · local read {hits}/8. {VIBE_NOT_YOURS} Flags do not block the draft."
        ),
        cues,
    }
}

fn cue(index: u8, hit: bool) -> AttentionCue {
    let study = STUDIES
        .iter()
        .find(|study| study.index == index)
        .expect("study index");
    AttentionCue {
        study: study.index,
        title: study.title,
        hit,
        note: format!(
            "{} · {} · {} · {}",
            study.citation, study.reported, study.steal, VIBE_NOT_YOURS
        ),
    }
}

fn first_line(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("")
        .to_string()
}

fn blink(first: &str) -> bool {
    let words = first.split_whitespace().count();
    !first.is_empty() && (words <= 12 || first.chars().count() <= 70)
}

fn leads_with_problem(first: &str) -> bool {
    let lower = first.to_ascii_lowercase();
    [
        "mistake", "wrong", "stop", "killing", "fail", "don't", "dont", "never", "broken", "waste",
        "problem", "avoid", "quit",
    ]
    .iter()
    .any(|word| lower.contains(word))
}

fn names_an_enemy(lower: &str) -> bool {
    let padded = format!(" {lower} ");
    padded.contains(" them ")
        || padded.contains(" against ")
        || lower.contains("other side")
        || lower.contains("guru")
        || lower.contains("bloated")
}

fn loud_feeling(lower: &str) -> bool {
    let high = [
        "awe", "wow", "unfair", "anger", "angry", "anxiety", "anxious", "wild", "outraged",
    ];
    let sad = ["sad", "sadness", "hopeless", "depressing", "grief"];
    let energy = high.iter().any(|word| lower.contains(word));
    let only_sad = sad.iter().any(|word| lower.contains(word)) && !energy;
    energy && !only_sad
}

fn has_odd_number(text: &str) -> bool {
    let mut number = String::new();
    let mut found = false;
    for ch in text.chars().chain(std::iter::once(' ')) {
        if ch.is_ascii_digit() {
            number.push(ch);
        } else if !number.is_empty() {
            if specific_number(&number) {
                found = true;
            }
            number.clear();
        }
    }
    found
}

fn specific_number(digits: &str) -> bool {
    let Ok(value) = digits.parse::<u64>() else {
        return false;
    };
    if (1900..=2100).contains(&value) {
        return false;
    }
    value % 10 != 0
}

fn repeats_idea(text: &str, idea: &str) -> bool {
    let idea = idea.trim();
    !idea.is_empty()
        && text
            .to_ascii_lowercase()
            .contains(&idea.to_ascii_lowercase())
}

pub fn attention_summary(text: &str, image_words: &str, prefs: &AttentionPrefs) -> String {
    attention_read(text, image_words, prefs).summary
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eight_studies_keep_their_citations_and_are_not_user_metrics() {
        assert_eq!(STUDIES.len(), 8);
        assert!(STUDIES[1].reported.contains("+38% likes"));
        assert!(STUDIES[3].reported.contains("+2.3%"));
        assert!(STUDIES[4].reported.contains("2x"));
        assert!(STUDIES[4].reported.contains("+67%"));
        let read = attention_read("", "", &AttentionPrefs::default());
        assert!(read.summary.contains(VIBE_NOT_YOURS));
        assert!(read.summary.contains("0/8"));
        assert!(
            read.cues
                .iter()
                .all(|cue| cue.note.contains("not your metrics"))
        );
        assert!(
            INTERRUPTS
                .iter()
                .all(|line| !line.contains("+38%") && !line.contains("370 million"))
        );
        assert!(VIBE_URL.contains("2127767442130944446"));
    }

    #[test]
    fn the_local_read_follows_the_draft_and_the_toggles() {
        let mut prefs = AttentionPrefs {
            big_idea: "one column".into(),
            face_in_image: false,
            gaze_at_headline: false,
        };
        let weak = attention_read(
            "Here is a very long opening line that keeps going past a single blink and never names a problem at all today",
            "",
            &prefs,
        );
        assert!(!weak.cues[0].hit);
        assert!(!weak.cues[1].hit);
        assert!(!weak.cues[6].hit);
        let strong = attention_read(
            "The mistake killing the scroll\nStand against bloated funnels. Wow, 37 hooks. one column.",
            "face",
            &prefs,
        );
        assert!(strong.cues[0].hit, "short first line");
        assert!(strong.cues[1].hit, "face named in the image brief");
        assert!(strong.cues[3].hit, "problem");
        assert!(strong.cues[4].hit, "against");
        assert!(strong.cues[5].hit, "wow");
        assert!(strong.cues[6].hit, "37");
        assert!(strong.cues[7].hit, "big idea");
        prefs.gaze_at_headline = true;
        let gazed = attention_read("The mistake.", "", &prefs);
        assert!(gazed.cues[2].hit);
        assert!(!attention_read("10 tips for a calm sad week", "", &prefs).cues[6].hit);
        assert!(
            !attention_read(
                "This left me hopeless and sad.",
                "",
                &AttentionPrefs::default()
            )
            .cues[5]
                .hit
        );
    }
}
