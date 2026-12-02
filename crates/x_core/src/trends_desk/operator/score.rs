//! Checks for the seven operator steps. Measured figures stay in their own
//! block. Local reads are labeled and never treated as a count the desk saw.

use super::super::domain::SourcePost;
use super::super::take_hist::engagement_score;
use super::{
    Angle, ChannelJob, ContentPackage, DRAFT_RULE, EQUATION, FunnelJob, IMAGE_WORD_MAX,
    OperatorBook, OperatorChannel, PRIMARY_MAX, SavedOutlier, TITLE_SLOTS, VERSION_SLOTS,
    WATCHLIST_MIN, WatchAccount, WeeklyReview, is_real_link, normalize_handle,
};

const OUTLIER_MULTIPLE: f64 = 3.0;
const MIN_SCORE: u64 = 10;
const AUTHOR_SAMPLES: usize = 2;

pub const SCALE_LINE: &str = "When you scale, split the team by media type first, then by channel.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckLine {
    pub label: String,
    pub ok: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelPlan {
    pub primary: Vec<String>,
    pub primary_ok: bool,
    pub gaps: Vec<String>,
    pub jobs: Vec<String>,
    pub summary: String,
}

pub fn channel_plan(channels: &[OperatorChannel]) -> ChannelPlan {
    let primary: Vec<String> = channels
        .iter()
        .filter(|channel| channel.primary)
        .map(|channel| channel.name.clone())
        .collect();
    let primary_ok = (1..=PRIMARY_MAX).contains(&primary.len())
        && channels
            .iter()
            .filter(|channel| channel.primary)
            .all(|channel| channel.job != ChannelJob::Unset);
    let gaps: Vec<String> = channels
        .iter()
        .filter_map(|channel| {
            let missing = channel.formats.missing();
            if missing.is_empty() {
                None
            } else {
                Some(format!("{}: missing {}", channel.name, missing.join(", ")))
            }
        })
        .collect();
    let jobs: Vec<String> = channels
        .iter()
        .map(|channel| format!("{} · {}", channel.name, channel.job.label()))
        .collect();
    let summary = if primary.is_empty() {
        "Pick 1–2 primary channels. They carry about 80% of the return.".into()
    } else if primary.len() > PRIMARY_MAX {
        format!("{} channels are primary. Keep it to 1–2.", primary.len())
    } else if !primary_ok {
        format!(
            "Primary: {}. Label each one rented for reach or owned for trust.",
            primary.join(", ")
        )
    } else {
        let gap = if gaps.is_empty() {
            "No format gaps.".into()
        } else {
            format!("Gaps: {}.", gaps.join("; "))
        };
        format!(
            "Primary: {}. Those 1–2 channels are the ~80% return. {gap}",
            primary.join(", ")
        )
    };
    ChannelPlan {
        primary,
        primary_ok,
        gaps,
        jobs,
        summary,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct OutlierHit {
    pub post_id: String,
    pub author: String,
    pub url: String,
    pub text: String,
    pub likes: u64,
    pub reposts: u64,
    pub replies: u64,
    pub views: u64,
    pub views_provided: bool,
    pub score: u64,
    pub multiple: f64,
    pub baseline: String,
}

impl OutlierHit {
    pub fn saved(&self) -> SavedOutlier {
        SavedOutlier {
            id: self.post_id.clone(),
            author: self.author.clone(),
            url: self.url.clone(),
            text: self.text.clone(),
            likes: self.likes,
            reposts: self.reposts,
            replies: self.replies,
            views_provided: self.views_provided,
            views: self.views,
            score: self.score,
            multiple: self.multiple,
            baseline: self.baseline.clone(),
            topic: String::new(),
        }
    }

    pub fn views_label(&self) -> String {
        if self.views_provided {
            format!("{} views", self.views)
        } else {
            "views not provided".into()
        }
    }
}

fn median(mut values: Vec<u64>) -> f64 {
    values.sort_unstable();
    let count = values.len();
    if count == 0 {
        return 0.0;
    }
    if count % 2 == 1 {
        values[count / 2] as f64
    } else {
        (values[count / 2 - 1] + values[count / 2]) as f64 / 2.0
    }
}

fn on_watchlist(author: &str, watchlist: &[WatchAccount]) -> bool {
    let handle = normalize_handle(author);
    watchlist
        .iter()
        .any(|account| normalize_handle(&account.handle) == handle)
}

/// 3× the watched account's own median. No column fallback and no invented
/// ratio when the other posts have no engagement.
pub fn outlier_hits(posts: &[&SourcePost], watchlist: &[WatchAccount]) -> Vec<OutlierHit> {
    let mut hits = Vec::new();
    for post in posts {
        if !is_real_link(&post.url) || !on_watchlist(&post.author, watchlist) {
            continue;
        }
        let score = engagement_score(post.likes, post.reposts, post.replies);
        if score < MIN_SCORE {
            continue;
        }
        let who = normalize_handle(&post.author);
        let others: Vec<u64> = posts
            .iter()
            .filter(|other| other.id != post.id && normalize_handle(&other.author) == who)
            .map(|other| engagement_score(other.likes, other.reposts, other.replies))
            .collect();
        if others.len() < AUTHOR_SAMPLES {
            continue;
        }
        let samples = others.len();
        let base = median(others);
        if base <= 0.0 {
            continue;
        }
        let multiple = score as f64 / base;
        if multiple < OUTLIER_MULTIPLE {
            continue;
        }
        let baseline = format!(
            "MEASURED · {score} vs median {base:.0} of {samples} other posts by @{who} ({multiple:.1}×)"
        );
        hits.push(OutlierHit {
            post_id: post.id.clone(),
            author: post.author.clone(),
            url: post.url.clone(),
            text: post.text.clone(),
            likes: post.likes,
            reposts: post.reposts,
            replies: post.replies,
            views: post.views,
            views_provided: post.views > 0,
            score,
            multiple,
            baseline,
        });
    }
    hits.sort_by(|left, right| right.multiple.total_cmp(&left.multiple));
    hits
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageReport {
    pub ready: bool,
    pub lines: Vec<CheckLine>,
    pub notes: Vec<String>,
    pub summary: String,
}

fn image_ok(words: &str) -> bool {
    let count = words.split_whitespace().count();
    if !(1..=IMAGE_WORD_MAX).contains(&count) {
        return false;
    }
    let lower = words.to_ascii_lowercase();
    !lower
        .split_whitespace()
        .any(|word| word == "and" || word == "&")
        && !words.contains(',')
        && !words.contains('/')
        && !words.contains('+')
}

fn cuts_intro(hook: &str) -> bool {
    let lower = hook.trim().to_ascii_lowercase();
    const OPENERS: &[&str] = &[
        "hey ",
        "hey,",
        "hi ",
        "hi,",
        "hello",
        "so ",
        "ok so",
        "okay so",
        "what's up",
        "whats up",
        "welcome",
    ];
    !OPENERS.iter().any(|prefix| lower.starts_with(prefix))
}

fn outcome_first(hook: &str) -> bool {
    const WORDS: &[&str] = &[
        "how", "get", "save", "stop", "make", "without", "fix", "avoid", "cut", "grow", "ship",
        "win", "build", "learn", "start", "quit", "double", "before", "after",
    ];
    hook.split_whitespace().take(8).any(|word| {
        let word = word
            .trim_matches(|ch: char| !ch.is_ascii_alphanumeric())
            .to_ascii_lowercase();
        WORDS.contains(&word.as_str())
    })
}

pub fn package_report(package: &ContentPackage) -> PackageReport {
    let titles_ok = package.titles.len() == TITLE_SLOTS
        && package
            .titles
            .iter()
            .all(|title| title.split_whitespace().count() >= 2);
    let image_ok = image_ok(&package.image_words);
    let hooks_ok =
        package.hooks.len() == 3 && package.hooks.iter().all(|hook| !hook.trim().is_empty());
    let promise_ok = !package.promise.trim().is_empty() && !package.cta.trim().is_empty();
    let funnel_ok = package.funnel != FunnelJob::Unset;
    let triggers_ok = package.triggers.stacked() >= 2;
    let structure_ok = is_real_link(&package.structure_url);
    let lines = vec![
        CheckLine {
            label: format!("{TITLE_SLOTS} clear titles"),
            ok: titles_ok,
        },
        CheckLine {
            label: format!("image is one concept, {IMAGE_WORD_MAX} words or fewer"),
            ok: image_ok,
        },
        CheckLine {
            label: "3 hooks".into(),
            ok: hooks_ok,
        },
        CheckLine {
            label: "promise and CTA".into(),
            ok: promise_ok,
        },
        CheckLine {
            label: format!("funnel job {}", package.funnel.label()),
            ok: funnel_ok,
        },
        CheckLine {
            label: format!("trigger stack {}/5 (need 2+)", package.triggers.stacked()),
            ok: triggers_ok,
        },
        CheckLine {
            label: if structure_ok {
                "structure source is a real link (steal the structure, not the words)".into()
            } else {
                "no outlier link yet, so this package does not claim a stolen structure".into()
            },
            ok: structure_ok,
        },
    ];
    let mut notes = Vec::new();
    if package.timing.trim().is_empty() {
        notes.push(
            "Timing: the Sunday review. No clock time is scheduled, and nothing posts.".into(),
        );
    } else {
        notes.push(format!(
            "Timing note (your plan, not a schedule): {}.",
            package.timing.trim()
        ));
    }
    if package.hooks.is_empty() {
        notes.push("local read · add 3 hooks before the opener check.".into());
    }
    for (index, hook) in package.hooks.iter().enumerate() {
        let intro = if cuts_intro(hook) {
            "cuts the intro"
        } else {
            "still opens with a greeting"
        };
        let outcome = if outcome_first(hook) {
            "leads with an outcome"
        } else {
            "put the outcome in the first line"
        };
        notes.push(format!(
            "local read · hook {} {intro}; {outcome}",
            index + 1
        ));
    }
    let ready = lines.iter().all(|line| line.ok);
    let passed = lines.iter().filter(|line| line.ok).count();
    let summary = format!(
        "Packaging {passed}/{} · {}",
        lines.len(),
        if ready {
            "ready to draft"
        } else {
            "still open"
        }
    );
    PackageReport {
        ready,
        lines,
        notes,
        summary,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresentationRead {
    pub lines: Vec<CheckLine>,
    pub summary: String,
}

/// A local read of the words on the page. It is not a measurement.
pub fn presentation_read(text: &str) -> PresentationRead {
    let lines_of: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    let lower = text.to_ascii_lowercase();
    let easy = !lines_of.is_empty() && lines_of.iter().all(|line| line.chars().count() <= 90);
    let filler = [
        "anyway",
        "so yeah",
        "hey guys",
        "as i said",
        "in this video",
    ];
    let no_waste = !lines_of.is_empty()
        && lines_of
            .iter()
            .all(|line| !filler.iter().any(|item| line.eq_ignore_ascii_case(item)));
    let mobile = !lines_of.is_empty() && lines_of.iter().all(|line| line.chars().count() <= 72);
    let one_short = lines_of.len() == 1 && text.trim().chars().count() <= 140;
    let scrolling = lines_of.len() >= 2 || one_short;
    let sound_off = !text.trim().is_empty()
        && ![
            "turn the sound on",
            "unmute",
            "listen to this",
            "you have to hear",
            "sound on",
        ]
        .iter()
        .any(|needle| lower.contains(needle));
    let lines = vec![
        CheckLine {
            label: "local read · easy to follow".into(),
            ok: easy,
        },
        CheckLine {
            label: "local read · no filler line".into(),
            ok: no_waste,
        },
        CheckLine {
            label: "local read · phone-length lines".into(),
            ok: mobile,
        },
        CheckLine {
            label: "local read · can be scanned while scrolling".into(),
            ok: scrolling,
        },
        CheckLine {
            label: "local read · does not ask for sound".into(),
            ok: sound_off,
        },
    ];
    let passed = lines.iter().filter(|line| line.ok).count();
    PresentationRead {
        summary: format!("local read · not a measurement · {passed}/5"),
        lines,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReviewSplit {
    pub measured: String,
    pub guesses: String,
    pub drafts: Vec<String>,
    pub average: Option<f64>,
    pub winner_url: String,
}

pub fn measured_winner(review: &WeeklyReview) -> Option<&super::MeasuredPost> {
    if let Some(post) = review
        .posts
        .iter()
        .find(|post| !review.winner_url.is_empty() && post.url == review.winner_url)
    {
        return Some(post);
    }
    review.posts.iter().max_by_key(|post| post.score())
}

pub fn review_split(review: &WeeklyReview) -> ReviewSplit {
    let winner = measured_winner(review);
    let average = if review.posts.is_empty() {
        None
    } else {
        let total: u64 = review.posts.iter().map(|post| post.score()).sum();
        Some(total as f64 / review.posts.len() as f64)
    };
    let mut measured = format!("MEASURED · {}", review.sunday);
    match average {
        Some(average) => {
            measured.push_str(&format!(
                "\n7-day average: {average:.0} from {} posts (likes + 2×reposts + replies)",
                review.posts.len()
            ));
        }
        None => {
            measured.push_str("\nNo measured posts yet. The average is not estimated.");
        }
    }
    if let Some(post) = winner {
        measured.push_str(&format!(
            "\nWinner: {} · {} · score {}",
            post.url,
            post.topic,
            post.score()
        ));
    }
    for post in &review.posts {
        measured.push_str(&format!(
            "\n{} · {} likes · {} reposts · {} replies · {}",
            post.url, post.likes, post.reposts, post.replies, post.topic
        ));
    }
    let guesses = if review.guesses.is_empty() {
        "GUESSES · none".into()
    } else {
        let mut text = "GUESSES".to_string();
        for guess in &review.guesses {
            text.push_str(&format!("\n- {guess}"));
        }
        text
    };
    ReviewSplit {
        winner_url: winner.map(|post| post.url.clone()).unwrap_or_default(),
        average,
        measured,
        guesses,
        drafts: review.versions.clone(),
    }
}

pub fn draft_winner_versions(package: Option<&ContentPackage>, topic: &str) -> Vec<String> {
    let topic = topic.trim();
    let topic = if topic.is_empty() {
        "this topic"
    } else {
        topic
    };
    (0..VERSION_SLOTS)
        .map(|index| match package {
            Some(package) => version_line(index, package, topic),
            None => format!(
                "DRAFT · not posted · version {}: needs a winning package before this can be drafted.",
                index + 1
            ),
        })
        .collect()
}

fn version_line(index: usize, package: &ContentPackage, topic: &str) -> String {
    let title = package.titles.get(index).map_or("", |title| title.as_str());
    let structure = if is_real_link(&package.structure_url) {
        format!(
            " Structure reference, do not copy words: {}.",
            package.structure_url
        )
    } else {
        " No outlier link on this package, so no structure is claimed.".into()
    };
    if title.split_whitespace().count() < 2 && index < 3 {
        return format!(
            "DRAFT · not posted · version {}: needs title {} from the winning package.{structure}",
            index + 1,
            index + 1
        );
    }
    let body = match index {
        0 => format!("How-to: {title}"),
        1 => format!("Beginner guide: {title}"),
        2 => format!("Step by step: {title}"),
        3 => {
            let proof = if package.promise.trim().is_empty() {
                package.hooks.first().map_or(topic, |hook| hook.as_str())
            } else {
                package.promise.trim()
            };
            format!("Proof: {proof}")
        }
        _ => format!("Building this in public: {}", package.idea.trim()),
    };
    format!(
        "DRAFT · not posted · version {}: {body}.{structure} Topic: {topic}.",
        index + 1
    )
}

pub fn fill_versions(book: &mut OperatorBook, review: usize) -> Result<(), String> {
    if book.reviews.get(review).is_none() {
        return Err("Set the Sunday date first.".into());
    }
    let split = review_split(&book.reviews[review]);
    let topic = book.reviews[review]
        .posts
        .iter()
        .find(|post| post.url == split.winner_url)
        .map(|post| post.topic.clone())
        .unwrap_or_default();
    let package_id = book.reviews[review]
        .posts
        .iter()
        .find(|post| post.url == split.winner_url)
        .map(|post| post.package_id.clone())
        .unwrap_or_default();
    let versions = {
        let package = book
            .packages
            .iter()
            .find(|package| package.id == package_id)
            .or_else(|| book.active())
            .or_else(|| book.packages.first());
        draft_winner_versions(package, &topic)
    };
    book.reviews[review].versions = versions;
    Ok(())
}

fn unknown(text: &str) -> &str {
    if text.trim().is_empty() {
        "UNKNOWN"
    } else {
        text.trim()
    }
}

fn profile_block(book: &OperatorBook) -> String {
    let mut lines = vec![
        format!("Niche: {}", unknown(&book.niche)),
        format!("Offer: {}", unknown(&book.offer)),
        format!("One specific person: {}", unknown(&book.audience)),
        format!("Strength: {}", book.strength.label()),
        format!("Time: {}", book.hours_label()),
        format!("Team: {}", book.team.label()),
    ];
    if book.channels.is_empty() {
        lines.push("Channels: UNKNOWN".into());
    }
    for channel in &book.channels {
        let role = if channel.primary {
            "primary"
        } else {
            "secondary"
        };
        lines.push(format!(
            "Channel: {} · {role} · {} · {}",
            channel.name,
            channel.job.label(),
            channel.followers_label()
        ));
    }
    if book.watchlist.is_empty() {
        lines.push("Watchlist: UNKNOWN".into());
    }
    for account in &book.watchlist {
        lines.push(format!(
            "Watch: @{} · {} · {}",
            account.handle, account.platform, account.url
        ));
    }
    lines.join("\n")
}

pub fn intake_prompt() -> String {
    format!(
        "{EQUATION}\n\nAsk me for my context and 10 accounts to watch, then stop. Context: niche, offer (product or service), audience as one specific person, channels and follower counts I actually know, whether I am best at writing or talking or on camera, hours per week, and solo or team. For each account I should give a handle, a platform (X, YouTube, TikTok/Reels, Reddit, or a newsletter), and a real link. Then wait. Run steps 1 and 2 once by hand and wait for my OK before any weekly routine.\n\n{DRAFT_RULE}"
    )
}

pub fn research_prompt(book: &OperatorBook, step: u8) -> String {
    let job = match step {
        1 => {
            "Step 1 channels. Pick the 1–2 channels likely to drive about 80% of the return from the list below. Map short video, long video, short written, and long written, and name what is missing. Label each channel rented for reach or owned for trust. Do not add a follower count that is UNKNOWN."
        }
        2 => {
            "Step 2 outliers. Use only the watched accounts and the measured posts below. Flag a post only when the baseline line says MEASURED and the multiple is 3× or more. Group repeating topics. Treat trend, autocomplete, comment, and DM notes as my notes, not as counts, unless a line says MEASURED."
        }
        3 => {
            "Step 3 angles. For each repeating topic, give the angle only I can say from experience, skill, or access. Mark build in public or proof, and the funnel job: TOF reach, MOF trust, or BOF convert. Favor how-tos, beginner guides, and step-by-steps."
        }
        4 => {
            "Step 4 packaging. For one idea, draft 5 titles that say what they get, an image concept of one idea in 5 words or fewer, 3 hooks that lead with the outcome and cut the intro, a promise and a CTA matched to the funnel job, and a stack of at least 2 of novelty, self-interest, emotion, proof/value, entertainment. Steal a structure only from a real link I gave you. Do not copy that post's words."
        }
        5 => {
            "Step 5 presentation. Check the draft for easy to follow, nothing that does not add value, mobile, scrolling, and sound off. This is a read of the draft, not a performance number."
        }
        6 => {
            "Step 6 team. Audit gaps in copywriting, editing taste, systems thinking, and outlier research. Say learn or hire for each gap. When hiring, split by media type first, then by channel."
        }
        7 => {
            "Step 7 Sunday review. Compare my posts to the measured 7-day average below. Name the winning topic and package only from the MEASURED block. Draft 5 new versions of the winner. Keep every guess under a GUESSES heading."
        }
        _ => "Ask for the missing context and 10 accounts, then stop.",
    };
    let mut measured = String::new();
    if step == 2 {
        if book.outliers.is_empty() {
            measured.push_str("\nMeasured outliers kept: none.\n");
        }
        for outlier in &book.outliers {
            measured.push_str(&format!(
                "\nMEASURED outlier {} · {} likes · {} reposts · {} replies · {}\n{}\n",
                outlier.url,
                outlier.likes,
                outlier.reposts,
                outlier.replies,
                outlier.baseline,
                outlier.text
            ));
        }
    }
    if step == 7 {
        match book.reviews.last() {
            Some(review) => {
                let split = review_split(review);
                measured.push('\n');
                measured.push_str(&split.measured);
                measured.push('\n');
            }
            None => {
                measured.push_str("\nMEASURED · no Sunday review yet. Do not invent an average.\n");
            }
        }
    }
    format!(
        "{EQUATION}\n\n{job}\n\n{}\n{measured}\n{DRAFT_RULE}",
        profile_block(book)
    )
}

pub fn step_marks(book: &OperatorBook) -> Vec<(&'static str, bool)> {
    let plan = channel_plan(&book.channels);
    let angle_ready = book.angles.iter().any(|angle| {
        !angle.only_i.trim().is_empty()
            && angle.mode != super::AngleMode::Unset
            && angle.funnel != FunnelJob::Unset
            && angle.shape.favored()
    });
    let package_ready = book
        .packages
        .iter()
        .any(|package| package_report(package).ready);
    let presentation_ready = book.active().map_or_else(
        || {
            book.packages
                .iter()
                .any(|package| package.presentation.ready())
        },
        |package| package.presentation.ready(),
    );
    let review_ready = book.reviews.iter().any(|review| {
        review_split(review).average.is_some() && review.versions.len() == VERSION_SLOTS
    });
    vec![
        ("1 Channels", plan.primary_ok),
        (
            "2 Outliers",
            book.hand_ran && book.watchlist.len() >= WATCHLIST_MIN,
        ),
        ("3 Angles", angle_ready),
        ("4 Packaging", package_ready),
        ("5 Presentation", presentation_ready),
        ("6 Team", book.skills.decided()),
        ("7 Sunday", review_ready),
    ]
}

pub fn operator_status(book: &OperatorBook) -> String {
    let done = step_marks(book).iter().filter(|(_, ok)| *ok).count();
    let routine = if book.weekly_ok {
        "Sunday checklist is on. It never posts."
    } else if book.hand_ran {
        "Steps 1–2 were run by hand. The Sunday checklist stays off until you OK it."
    } else {
        "Run steps 1–2 by hand, then OK the Sunday checklist. Nothing is scheduled."
    };
    format!("Equation · draft only · {done}/7 steps · {routine}")
}

pub fn context_line(book: &OperatorBook) -> String {
    if book.niche.trim().is_empty()
        && book.audience.trim().is_empty()
        && book.channels.is_empty()
        && book.watchlist.is_empty()
    {
        return "Equation: add your niche, one reader, and 10 accounts on the Equation tab. Draft only.".into();
    }
    let person = unknown(&book.audience);
    let plan = channel_plan(&book.channels);
    let primary = if plan.primary.is_empty() {
        "no primary channel yet".into()
    } else {
        plan.primary.join(", ")
    };
    format!(
        "Equation · {} · for {person} · {} · {} · {} · primary {primary}",
        unknown(&book.niche),
        book.strength.label(),
        book.hours_label(),
        book.team.label()
    )
}

pub fn matching_map_topic(angle_topic: &str, map_topics: &[&str]) -> Option<String> {
    map_topics
        .iter()
        .find(|topic| topic.trim().eq_ignore_ascii_case(angle_topic.trim()))
        .map(|topic| format!("On the Content Map as {topic}"))
}

pub fn package_studio_notes(package: &ContentPackage) -> String {
    let titles = if package.titles.is_empty() {
        "UNKNOWN".into()
    } else {
        package.titles.join(" | ")
    };
    let hooks = if package.hooks.is_empty() {
        "UNKNOWN".into()
    } else {
        package.hooks.join(" | ")
    };
    let structure = if is_real_link(&package.structure_url) {
        format!(
            "Structure reference, do not copy the words: {}",
            package.structure_url
        )
    } else {
        "No outlier link, so do not claim a stolen structure.".into()
    };
    format!(
        "Equation package {}.\nIdea: {}\nTitles: {titles}\nImage: {}\nHooks: {hooks}\nPromise: {}\nCTA: {}\nFunnel: {}\nTiming: {}\nTriggers stacked: {}/5\n{structure}\n{DRAFT_RULE}",
        package.id,
        unknown(&package.idea),
        if package.image_words.trim().is_empty() {
            "UNKNOWN"
        } else {
            package.image_words.trim()
        },
        unknown(&package.promise),
        unknown(&package.cta),
        package.funnel.label(),
        if package.timing.trim().is_empty() {
            "Sunday review, no clock"
        } else {
            package.timing.trim()
        },
        package.triggers.stacked()
    )
}

pub fn studio_equation_line(book: &OperatorBook, draft: &str) -> String {
    let Some(package) = book.active() else {
        return "Equation packaging: open the Equation tab when you want a package scored.".into();
    };
    let report = package_report(package);
    let read = presentation_read(draft);
    format!(
        "{} · your presentation check {}/5 · {}",
        report.summary,
        package.presentation.checked(),
        read.summary
    )
}

pub fn operator_columns_for_width(width: f32) -> usize {
    if width >= 3200.0 {
        7
    } else if width >= 2200.0 {
        4
    } else if width >= 1500.0 {
        3
    } else if width >= 960.0 {
        2
    } else {
        1
    }
}

pub fn angle_line(angle: &Angle) -> String {
    let favor = if angle.shape.favored() {
        angle.shape.label()
    } else {
        "other shape (how-tos, beginner guides, and step-by-steps are the default)"
    };
    format!(
        "{} · only I can: {} · {} · {} · {favor}",
        angle.topic,
        angle.only_i,
        angle.mode.label(),
        angle.funnel.label()
    )
}
