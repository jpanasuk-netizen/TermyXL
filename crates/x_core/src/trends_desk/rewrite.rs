//! One-click rewrites, the duplicate guard, and single-output cleaning for
//! Post Studio. Pure text work — no IO, no network.

use super::post_studio::is_narration_part;

/// The five one-click rewrites. Each is one button in Write, running on
/// whatever is in the editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RewriteKind {
    Punchier,
    DeSlop,
    SparkReplies,
    ThreadToLong,
    LongToThread,
}

impl RewriteKind {
    pub const ALL: [Self; 5] = [
        Self::Punchier,
        Self::DeSlop,
        Self::SparkReplies,
        Self::ThreadToLong,
        Self::LongToThread,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Punchier => "Punchier",
            Self::DeSlop => "De-slop",
            Self::SparkReplies => "Spark replies",
            Self::ThreadToLong => "Thread → Long-form",
            Self::LongToThread => "Long-form → Thread",
        }
    }
}

/// The instruction per kind. Rewrites get exactly one output, so the prompt
/// forbids options, preambles, and markdown.
fn instruction(kind: RewriteKind) -> &'static str {
    match kind {
        RewriteKind::Punchier => {
            "Rewrite the post punchier for the 0.25s X scroll stop (@VibeMarketer_): open line 1 in <= 12 concrete words showing the tension/problem, use shorter sentences and stronger verbs, cut filler. Optimize for Copy-link/Bookmark/Reply (@benmathew). Keep the exact real facts and author's voice; NEVER invent numbers or emit [brackets]."
        }
        RewriteKind::DeSlop => {
            "Rewrite the post to remove AI slop and reach-suppression patterns: no 'delve', 'game-changer', 'unlock', 'landscape', 'elevate', 'in today's world', no em-dash chains, no engagement bait ('like if you agree'), no hashtags, no [placeholder] brackets, no generic hype. Plain human words, concrete workflow details."
        }
        RewriteKind::SparkReplies => {
            "Rewrite the post to earn Replies and Author Mutual Replies (~28.25x a Like): keep <= 275 chars, open with a sharp falsifiable point, and end with ONE specific practitioner question under 15 words (L83 Smidstrup) peers answer from experience — never vague 'thoughts?' or engagement bait."
        }
        RewriteKind::ThreadToLong => {
            "The draft is a thread (parts separated by ---). Merge it into ONE long-form post following Data -> Context -> Tension -> Insight -> Action (L74) in 2-4 tight scannable paragraphs built for bookmarks and dwell time. Keep every real detail; drop repetition; no --- in the output."
        }
        RewriteKind::LongToThread => {
            "The draft is one long post. Split it into a 3-5 tweet thread separated by lines containing only --- following Data -> Context -> Tension -> Insight -> Action (L74). Tweet 1 MUST hook in <= 12 words on the core friction/stakes; every tweet <= 275 chars and zero invented metrics."
        }
    }
}

pub fn rewrite_prompt(kind: RewriteKind, draft: &str, tone: &str, niche: &str) -> String {
    let draft = draft.trim();
    let tone = if tone.trim().is_empty() {
        "Smart"
    } else {
        tone.trim()
    };
    let niche = if niche.trim().is_empty() {
        "general"
    } else {
        niche.trim()
    };
    format!(
        "You are rewriting an X post for an account in the {niche} space. Tone: {tone}.\n\n{}\n\nRules: reply with the rewritten text ONLY. No preamble, no options, no explanations, no markdown, no hashtags, no [bracketed] placeholders, no quotes around the text. X posts are plain text.\n\nDraft:\n{draft}",
        instruction(kind)
    )
}

/// A rewrite output is one text. Reject narration and nonsense; otherwise
/// hand back the cleaned text. `None` means "the model did not deliver".
pub fn clean_single_output(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.contains("```") || trimmed.chars().count() > 1200 {
        return None;
    }
    if is_narration_part(trimmed) {
        return None;
    }
    Some(trimmed.to_string())
}

/// Whitespace-collapsed, punctuation-stripped identity for duplicate checks.
/// "Hello,  world!" and "hello world" are the same post to X's spam filter.
pub fn normalize_for_duplicate(text: &str) -> String {
    let lower = text.to_lowercase();
    let mut out = String::with_capacity(lower.len());
    let mut last_space = true;
    for ch in lower.chars() {
        if ch.is_whitespace() {
            if !last_space {
                out.push(' ');
                last_space = true;
            }
        } else if ch.is_alphanumeric() {
            out.push(ch);
            last_space = false;
        }
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

/// Does `candidate` match any `(id, body)` pair we already saved or sent?
pub fn find_duplicate<'a>(candidate: &str, existing: &'a [(String, String)]) -> Option<&'a str> {
    let needle = normalize_for_duplicate(candidate);
    if needle.is_empty() {
        return None;
    }
    existing
        .iter()
        .find(|(_, body)| normalize_for_duplicate(body) == needle)
        .map(|(id, _)| id.as_str())
}
