use super::*;
use crate::trends_desk::{Nav, SourcePost, Surface, surface_after_nav};

fn post(id: &str, author: &str, likes: u64, reposts: u64, replies: u64) -> SourcePost {
    SourcePost {
        id: id.into(),
        author: author.into(),
        text: format!("post {id}"),
        url: format!("https://x.com/{author}/status/{id}"),
        likes,
        reposts,
        replies,
        ..SourcePost::default()
    }
}

fn watch(handle: &str) -> WatchAccount {
    WatchAccount {
        handle: handle.trim_start_matches('@').into(),
        platform: "X".into(),
        url: format!("https://x.com/{handle}"),
    }
}

#[test]
fn sunday_and_width_follow_the_calendar_and_the_ultrawide() {
    assert_eq!(weekday_index(2026, 12, 2), Some(3));
    assert_eq!(weekday_index(2026, 12, 6), Some(0));
    assert_eq!(parse_sunday("2026-12-06").unwrap(), "2026-12-06");
    assert!(
        parse_sunday("2026-12-02")
            .unwrap_err()
            .contains("not a Sunday")
    );
    assert!(parse_sunday("2026-02-31").is_err());
    assert_eq!(operator_columns_for_width(3440.0), 7);
    assert_eq!(operator_columns_for_width(1920.0), 3);
    assert_eq!(operator_columns_for_width(1280.0), 2);
    assert_eq!(operator_columns_for_width(800.0), 1);
    assert_eq!(
        surface_after_nav(Surface::Vault, Nav::Operator),
        Surface::Operator
    );
}

#[test]
fn channels_keep_two_primaries_and_name_real_gaps() {
    let mut book = OperatorBook::default();
    let x = book.add_channel("X").unwrap();
    let yt = book.add_channel("YouTube").unwrap();
    let news = book.add_channel("Newsletter").unwrap();
    book.toggle_primary(x).unwrap();
    book.toggle_primary(yt).unwrap();
    assert!(book.toggle_primary(news).unwrap_err().contains("1–2"));
    book.cycle_job(x).unwrap();
    book.cycle_job(yt).unwrap();
    book.cycle_job(yt).unwrap();
    book.toggle_format(x, FormatSlot::ShortWritten).unwrap();
    let plan = channel_plan(&book.channels);
    assert!(plan.primary_ok);
    assert_eq!(plan.primary, vec!["X".to_string(), "YouTube".to_string()]);
    assert!(
        plan.gaps
            .iter()
            .any(|gap| gap.contains("X") && gap.contains("short video"))
    );
    assert!(plan.jobs.iter().any(|job| job.contains("rented for reach")));
    assert!(plan.jobs.iter().any(|job| job.contains("owned for trust")));
    assert!(plan.summary.contains("80%"));
    book.set_followers(x, "10k").unwrap_err();
    book.set_followers(x, "").unwrap();
    assert_eq!(book.channels[x].followers, None);
    assert!(book.channels[x].followers_label().contains("unknown"));
    book.set_followers(x, "1,240").unwrap();
    assert_eq!(book.channels[x].followers, Some(1240));
}

#[test]
fn outliers_need_a_watched_account_a_link_and_a_real_3x_median() {
    let watchlist = vec![watch("ada")];
    let rows = vec![
        post("1", "ada", 10, 0, 0),
        post("2", "ada", 20, 0, 0),
        post("3", "ada", 90, 0, 0),
        post("4", "bea", 500, 0, 0),
    ];
    let refs: Vec<&SourcePost> = rows.iter().collect();
    let hits = outlier_hits(&refs, &watchlist);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].post_id, "3");
    assert!(hits[0].baseline.starts_with("MEASURED"));
    assert!(hits[0].multiple >= 3.0);
    assert!(is_real_link(&hits[0].url));

    let mut quiet = post("5", "ada", 25, 0, 0);
    let mild = [rows[0].clone(), rows[1].clone(), quiet.clone()];
    let mild_refs: Vec<&SourcePost> = mild.iter().collect();
    assert!(outlier_hits(&mild_refs, &watchlist).is_empty());

    quiet.url.clear();
    quiet.likes = 900;
    let unlinked = [rows[0].clone(), rows[1].clone(), quiet];
    let unlinked_refs: Vec<&SourcePost> = unlinked.iter().collect();
    assert!(outlier_hits(&unlinked_refs, &watchlist).is_empty());

    let zeros = [
        post("a", "ada", 0, 0, 0),
        post("b", "ada", 0, 0, 0),
        post("c", "ada", 100, 0, 0),
    ];
    let zero_refs: Vec<&SourcePost> = zeros.iter().collect();
    assert!(outlier_hits(&zero_refs, &watchlist).is_empty());

    let lonely = [post("a", "ada", 10, 0, 0), post("b", "ada", 90, 0, 0)];
    let lonely_refs: Vec<&SourcePost> = lonely.iter().collect();
    assert!(outlier_hits(&lonely_refs, &watchlist).is_empty());
    assert!(outlier_hits(&refs, &[]).is_empty());
}

#[test]
fn packaging_gates_titles_image_hooks_and_triggers() {
    let mut book = OperatorBook::default();
    let index = book.add_package("ship the weekly desk").unwrap();
    for title in [
        "Ship the desk in a week",
        "A beginner desk setup",
        "Step through one column",
        "Proof from last Sunday",
        "Build the board in public",
    ] {
        book.push_title(index, title).unwrap();
    }
    assert!(
        book.set_image(index, "one two three four five six")
            .is_err()
    );
    assert!(book.set_image(index, "cats and dogs").is_err());
    book.set_image(index, "One desk on a phone").unwrap();
    book.push_hook(index, "Save an hour with one column")
        .unwrap();
    book.push_hook(index, "How the Sunday review stays short")
        .unwrap();
    book.push_hook(index, "Stop rewriting the same post")
        .unwrap();
    book.set_package_text(index, "promise", "You leave with a draft")
        .unwrap();
    book.set_package_text(index, "cta", "Open the Equation tab and draft")
        .unwrap();
    book.packages[index].funnel = FunnelJob::Tof;
    assert!(!package_report(&book.packages[index]).ready);
    book.set_package_text(index, "structure", "not a link")
        .unwrap_err();
    book.set_package_text(index, "structure", "https://x.com/ada/status/3")
        .unwrap();
    book.toggle_trigger(index, 0).unwrap();
    book.toggle_trigger(index, 3).unwrap();
    let report = package_report(&book.packages[index]);
    assert!(report.ready, "{}", report.summary);
    assert!(report.notes.iter().any(|note| note.contains("local read")));
    assert!(report.summary.contains("ready"));
    let read = presentation_read("Save an hour.\nOne column.\nLeave with a draft.");
    assert!(read.summary.starts_with("local read"));
    assert!(read.lines.iter().filter(|line| line.ok).count() >= 4);
    let loud = presentation_read("Turn the sound on or this makes no sense.");
    assert!(
        loud.lines
            .iter()
            .any(|line| line.label.contains("sound") && !line.ok)
    );
}

#[test]
fn sunday_review_keeps_guesses_out_of_the_measured_average() {
    let mut book = OperatorBook::default();
    book.add_package("the winner").unwrap();
    book.push_title(0, "Ship the desk this week").unwrap();
    book.push_title(0, "A beginner desk setup").unwrap();
    book.push_title(0, "Step through the column").unwrap();
    book.set_package_text(0, "promise", "You leave with five drafts")
        .unwrap();
    book.packages[0].structure_url = "https://x.com/ada/status/3".into();
    let review = book.add_review("2026-12-06").unwrap();
    book.add_measured(review, "https://x.com/ada/status/1 | 10 | 0 | 0 | desks")
        .unwrap();
    book.add_measured(review, "https://x.com/ada/status/2 | 20 | 0 | 0 | desks")
        .unwrap();
    book.add_measured(
        review,
        "https://x.com/ada/status/3 | 30 | 0 | 0 | packaging",
    )
    .unwrap();
    assert!(
        book.add_measured(review, "https://x.com/ada/status/4 | 10 | | 0 | desks")
            .is_err()
    );
    book.add_guess(review, "I think the thumbnail won").unwrap();
    book.set_winner(review, "https://x.com/ada/status/3")
        .unwrap();
    fill_versions(&mut book, review).unwrap();
    let split = review_split(&book.reviews[review]);
    assert_eq!(split.average, Some(20.0));
    assert!(split.measured.contains("MEASURED"));
    assert!(split.measured.contains("7-day average: 20"));
    assert!(!split.measured.contains("thumbnail"));
    assert!(split.guesses.contains("thumbnail"));
    assert!(!split.guesses.contains("7-day average"));
    assert_eq!(split.drafts.len(), 5);
    assert!(
        split
            .drafts
            .iter()
            .all(|line| line.starts_with("DRAFT · not posted"))
    );
    assert!(
        split
            .drafts
            .iter()
            .any(|line| line.contains("do not copy words"))
    );
    assert_eq!(split.winner_url, "https://x.com/ada/status/3");
    let empty = review_split(&WeeklyReview {
        sunday: "2026-12-06".into(),
        ..WeeklyReview::default()
    });
    assert_eq!(empty.average, None);
    assert!(empty.measured.contains("not estimated"));
}

#[test]
fn hand_run_and_prompts_stay_draft_only_and_do_not_invent_numbers() {
    let mut book = OperatorBook::default();
    assert!(book.mark_hand_run().is_err());
    book.set_text("audience", "Sam, who posts once a week and freezes")
        .unwrap();
    book.set_text("niche", "solo creators").unwrap();
    book.set_hours("about 6").unwrap_err();
    book.set_hours("6").unwrap();
    assert_eq!(book.hours_per_week, Some(6));
    let x = book.add_channel("X").unwrap();
    book.toggle_primary(x).unwrap();
    book.cycle_job(x).unwrap();
    for index in 0..WATCHLIST_MIN {
        book.add_watch(&format!("acct{index} https://x.com/acct{index}"))
            .unwrap();
    }
    assert!(book.approve_weekly().unwrap_err().contains("by hand"));
    book.mark_hand_run().unwrap();
    book.approve_weekly().unwrap();
    assert!(book.weekly_ok);
    let prompt = research_prompt(&book, 1);
    assert!(prompt.contains(DRAFT_RULE));
    assert!(prompt.contains("Do not post"));
    assert!(prompt.contains("Sam, who posts once a week"));
    assert!(prompt.contains("followers unknown"));
    assert!(!prompt.contains("followers: 1000") && !prompt.contains("10,000"));
    let intake = intake_prompt();
    assert!(intake.contains("10 accounts"));
    assert!(intake.contains("wait for my OK"));
    assert!(
        operator_status(&book).contains("never posts")
            || operator_status(&book).contains("checklist is on")
    );
    let saved = book.keep_outlier(SavedOutlier {
        id: "3".into(),
        author: "ada".into(),
        url: "https://x.com/ada/status/3".into(),
        text: "a real post".into(),
        likes: 90,
        reposts: 0,
        replies: 0,
        score: 90,
        multiple: 6.0,
        baseline: "MEASURED · 90 vs median 15 of 2 other posts by @ada (6.0×)".into(),
        ..SavedOutlier::default()
    });
    assert!(saved.is_ok());
    assert!(
        book.keep_outlier(SavedOutlier {
            url: "ada".into(),
            score: 90,
            likes: 90,
            baseline: "MEASURED".into(),
            ..SavedOutlier::default()
        })
        .is_err()
    );
}

#[test]
fn equation_round_trips_and_reaches_the_map_line() {
    let dir = tempfile::tempdir().unwrap();
    let mut book = OperatorBook::default();
    book.set_text("niche", "desks").unwrap();
    book.set_text("audience", "Sam").unwrap();
    book.strength = Strength::Writing;
    book.team = TeamMode::Solo;
    save_operator(dir.path(), &book).unwrap();
    let loaded = load_operator(dir.path());
    assert_eq!(loaded.niche, "desks");
    assert_eq!(loaded.audience, "Sam");
    assert_eq!(loaded.strength, Strength::Writing);
    let line = context_line(&loaded);
    assert!(line.contains("Sam"));
    assert!(line.contains("hours unknown"));
    assert_eq!(
        matching_map_topic("Desks", &["Desks", "Law"]),
        Some("On the Content Map as Desks".into())
    );
    let notes = package_studio_notes(&ContentPackage {
        id: "p1".into(),
        idea: "one column".into(),
        ..ContentPackage::default()
    });
    assert!(notes.contains("UNKNOWN"));
    assert!(notes.contains(DRAFT_RULE));
    assert!(studio_equation_line(&loaded, "hi").contains("Equation packaging"));
}
