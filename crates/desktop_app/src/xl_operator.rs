//! Viral Equation Operator in Termy XL.
//!
//! The desk plans and drafts. The person types the numbers, keeps the final
//! say, and nothing in this module posts.

use std::collections::HashSet;
use std::path::Path;

use gpui_kit::Context;
use termy_x::trends_desk::{
    ContentPackage, FormatSlot, OperatorBook, OutlierHit, SignalKind, SourcePost, Surface,
    WATCHLIST_MIN, intake_prompt, is_real_link, load_operator, outlier_hits, package_studio_notes,
    research_prompt, save_operator,
};

use super::{Field, TrendsDesk};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum OpTarget {
    #[default]
    Niche,
    Offer,
    Audience,
    Hours,
    Channel,
    Followers,
    Watch,
    Topic,
    Signal,
    AngleTopic,
    OnlyI,
    Idea,
    Title,
    Image,
    Hook,
    Promise,
    Cta,
    Structure,
    Timing,
    Draft,
    Sunday,
    Measured,
    Guess,
    WeightCounts,
    BigIdea,
}

impl OpTarget {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Niche => "Niche",
            Self::Offer => "Offer",
            Self::Audience => "One reader",
            Self::Hours => "Hours / week",
            Self::Channel => "Channel",
            Self::Followers => "Followers",
            Self::Watch => "Watch account",
            Self::Topic => "Repeating topic",
            Self::Signal => "Note",
            Self::AngleTopic => "Angle topic",
            Self::OnlyI => "Only I can",
            Self::Idea => "Package idea",
            Self::Title => "Title",
            Self::Image => "Image words",
            Self::Hook => "Hook",
            Self::Promise => "Promise",
            Self::Cta => "CTA",
            Self::Structure => "Structure link",
            Self::Timing => "Timing note",
            Self::Draft => "Draft text",
            Self::Sunday => "Sunday",
            Self::Measured => "Measured post",
            Self::Guess => "Guess",
            Self::WeightCounts => "Reference counts",
            Self::BigIdea => "One big idea",
        }
    }
}

pub(crate) struct OpUi {
    pub(crate) book: OperatorBook,
    pub(crate) input: String,
    pub(crate) target: OpTarget,
    pub(crate) channel: Option<usize>,
    pub(crate) package: Option<usize>,
    pub(crate) review: Option<usize>,
    pub(crate) topic: Option<usize>,
    pub(crate) angle: Option<usize>,
    pub(crate) angle_topic: String,
    pub(crate) only_i: String,
    pub(crate) signal: SignalKind,
    pub(crate) note: String,
}

impl Default for OpUi {
    fn default() -> Self {
        Self {
            book: OperatorBook::default(),
            input: String::new(),
            target: OpTarget::Niche,
            channel: None,
            package: None,
            review: None,
            topic: None,
            angle: None,
            angle_topic: String::new(),
            only_i: String::new(),
            signal: SignalKind::Trend,
            note: String::new(),
        }
    }
}

impl OpUi {
    pub(crate) fn load(root: &Path, writable: bool) -> Self {
        if !writable {
            return Self::default();
        }
        let book = load_operator(root);
        Self {
            channel: (!book.channels.is_empty()).then_some(0),
            package: book
                .active_package
                .filter(|index| book.packages.get(*index).is_some())
                .or_else(|| (!book.packages.is_empty()).then_some(0)),
            review: book.reviews.len().checked_sub(1),
            topic: (!book.topics.is_empty()).then_some(0),
            angle: (!book.angles.is_empty()).then_some(0),
            book,
            ..Self::default()
        }
    }
}

impl TrendsDesk {
    pub(crate) fn save_operator_file(&mut self) {
        if !self.writable {
            self.op.note = "The data folder is read-only. The equation was not saved.".into();
            return;
        }
        if let Err(error) = save_operator(&self.data_root, &self.op.book) {
            self.op.note = format!("Equation save failed: {error}");
        }
    }

    pub(crate) fn op_use(&mut self, target: OpTarget) {
        self.op.target = target;
        self.field = Some(Field::OpInput);
        if self.op.input.trim().is_empty() {
            self.op.note = format!("Type {} in the box, then press Enter.", target.label());
            return;
        }
        self.op_apply();
    }

    pub(crate) fn op_apply(&mut self) {
        let text = self.op.input.clone();
        let target = self.op.target;
        match self.op_commit(target, &text) {
            Ok(message) => {
                self.op.input.clear();
                self.op.note = message;
                self.save_operator_file();
            }
            Err(error) => self.op.note = error,
        }
    }

    fn op_commit(&mut self, target: OpTarget, text: &str) -> Result<String, String> {
        match target {
            OpTarget::Niche => {
                self.op.book.set_text("niche", text)?;
                Ok("Niche saved.".into())
            }
            OpTarget::Offer => {
                self.op.book.set_text("offer", text)?;
                Ok("Offer saved.".into())
            }
            OpTarget::Audience => {
                self.op.book.set_text("audience", text)?;
                Ok("The one reader is saved.".into())
            }
            OpTarget::Hours => {
                self.op.book.set_hours(text)?;
                Ok(self.op.book.hours_label())
            }
            OpTarget::Channel => {
                let index = self.op.book.add_channel(text)?;
                let name = self.op.book.channels[index].name.clone();
                self.op.channel = Some(index);
                Ok(format!("Added {name}."))
            }
            OpTarget::Followers => {
                let index = self.op.channel.ok_or("Pick a channel first.")?;
                self.op.book.set_followers(index, text)?;
                Ok(self.op.book.channels[index].followers_label())
            }
            OpTarget::Watch => {
                self.op.book.add_watch(text)?;
                Ok(format!(
                    "Watchlist {}/{WATCHLIST_MIN}.",
                    self.op.book.watchlist.len()
                ))
            }
            OpTarget::Topic => {
                let index = self.op.book.add_topic(text)?;
                self.op.topic = Some(index);
                Ok("Grouped the outliers that were not in a topic yet.".into())
            }
            OpTarget::Signal => {
                let index = self.op.topic.ok_or("Group a topic first.")?;
                let kind = self.op.signal;
                self.op.book.add_signal(index, kind, text)?;
                Ok(format!(
                    "Saved a {} note. It is not a measured count.",
                    kind.label()
                ))
            }
            OpTarget::AngleTopic => self.op_angle_part(true, text),
            OpTarget::OnlyI => self.op_angle_part(false, text),
            OpTarget::Idea => {
                let index = self.op.book.add_package(text)?;
                self.op.package = Some(index);
                Ok("Package started. Add 5 titles, one image, and 3 hooks.".into())
            }
            OpTarget::Title => {
                let index = self.op_package()?;
                self.op.book.push_title(index, text)?;
                Ok("Title added.".into())
            }
            OpTarget::Image => {
                let index = self.op_package()?;
                self.op.book.set_image(index, text)?;
                Ok("Image concept saved.".into())
            }
            OpTarget::Hook => {
                let index = self.op_package()?;
                self.op.book.push_hook(index, text)?;
                Ok("Hook added.".into())
            }
            OpTarget::Promise => self.op_package_text("promise", text, "Promise saved."),
            OpTarget::Cta => self.op_package_text("cta", text, "CTA saved."),
            OpTarget::Structure => self.op_package_text(
                "structure",
                text,
                "Structure link saved. Steal the structure, not the words.",
            ),
            OpTarget::Timing => {
                self.op_package_text("timing", text, "Timing note saved. Nothing was scheduled.")
            }
            OpTarget::Draft => self.op_package_text(
                "draft",
                text,
                "Draft saved on the package. Nothing was posted.",
            ),
            OpTarget::Sunday => {
                let index = self.op.book.add_review(text)?;
                let sunday = self.op.book.reviews[index].sunday.clone();
                self.op.review = Some(index);
                Ok(format!("{sunday} is ready for measured posts."))
            }
            OpTarget::Measured => {
                let index = self.op.review.ok_or("Set the Sunday date first.")?;
                self.op.book.add_measured(index, text)?;
                Ok("Measured post added. It is not mixed with guesses.".into())
            }
            OpTarget::Guess => {
                let index = self.op.review.ok_or("Set the Sunday date first.")?;
                self.op.book.add_guess(index, text)?;
                Ok("Guess saved under GUESSES. The average did not change.".into())
            }
            OpTarget::WeightCounts => {
                self.op.book.set_weight_counts(text)?;
                Ok("Reference counts saved. They are not your X analytics.".into())
            }
            OpTarget::BigIdea => {
                self.op.book.set_big_idea(text)?;
                Ok("Big idea saved. Repeat it. Nothing was posted.".into())
            }
        }
    }

    fn op_package(&self) -> Result<usize, String> {
        self.op
            .package
            .ok_or_else(|| "Start a package first.".into())
    }

    fn op_package_text(&mut self, kind: &str, text: &str, done: &str) -> Result<String, String> {
        let index = self.op_package()?;
        self.op.book.set_package_text(index, kind, text)?;
        Ok(done.into())
    }

    fn op_angle_part(&mut self, topic: bool, text: &str) -> Result<String, String> {
        let cleaned = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if cleaned.is_empty() {
            return Err("Type something in the box first.".into());
        }
        if topic {
            self.op.angle_topic = cleaned;
        } else {
            self.op.only_i = cleaned;
        }
        if self.op.angle_topic.trim().is_empty() || self.op.only_i.trim().is_empty() {
            return Ok("Saved that half. Set both the topic and what only you can say.".into());
        }
        let index = self
            .op
            .book
            .add_angle(&self.op.angle_topic, &self.op.only_i)?;
        self.op.angle = Some(index);
        self.op.angle_topic.clear();
        self.op.only_i.clear();
        Ok("Angle added. Default shape is a how-to.".into())
    }

    fn op_note_saved(&mut self, note: impl Into<String>) {
        self.op.note = note.into();
        self.save_operator_file();
    }

    pub(crate) fn op_cycle_strength(&mut self) {
        self.op.book.strength = self.op.book.strength.cycle();
        self.op_note_saved(self.op.book.strength.label());
    }

    pub(crate) fn op_cycle_team(&mut self) {
        self.op.book.team = self.op.book.team.cycle();
        self.op_note_saved(self.op.book.team.label());
    }

    pub(crate) fn op_toggle_primary(&mut self, index: usize) {
        self.op.channel = Some(index);
        match self.op.book.toggle_primary(index) {
            Ok(()) => self.op_note_saved("Primary channels updated."),
            Err(error) => self.op.note = error,
        }
    }

    pub(crate) fn op_cycle_job(&mut self, index: usize) {
        self.op.channel = Some(index);
        match self.op.book.cycle_job(index) {
            Ok(job) => self.op_note_saved(job.label()),
            Err(error) => self.op.note = error,
        }
    }

    pub(crate) fn op_toggle_format(&mut self, index: usize, slot: FormatSlot) {
        self.op.channel = Some(index);
        match self.op.book.toggle_format(index, slot) {
            Ok(_) => self.op_note_saved(format!("{} updated.", slot.label())),
            Err(error) => self.op.note = error,
        }
    }

    pub(crate) fn op_cycle_angle(&mut self, which: &str) {
        let Some(index) = self.op.angle else {
            self.op.note = "Add an angle first.".into();
            return;
        };
        let Some(angle) = self.op.book.angles.get_mut(index) else {
            self.op.note = "Add an angle first.".into();
            return;
        };
        OperatorBook::cycle_angle(angle, which);
        self.op_note_saved("Angle updated.");
    }

    pub(crate) fn op_toggle_trigger(&mut self, trigger: usize) {
        let Ok(index) = self.op_package() else {
            self.op.note = "Start a package first.".into();
            return;
        };
        match self.op.book.toggle_trigger(index, trigger) {
            Ok(_) => self.op_note_saved("Trigger score updated."),
            Err(error) => self.op.note = error,
        }
    }

    pub(crate) fn op_toggle_presentation(&mut self, item: usize) {
        let Ok(index) = self.op_package() else {
            self.op.note = "Start a package first.".into();
            return;
        };
        match self.op.book.toggle_presentation(index, item) {
            Ok(_) => {
                self.op_note_saved("Your presentation check was saved. It is not a measurement.");
            }
            Err(error) => self.op.note = error,
        }
    }

    pub(crate) fn op_cycle_skill(&mut self, index: usize) {
        match self.op.book.cycle_skill(index) {
            Ok(call) => self.op_note_saved(call.label()),
            Err(error) => self.op.note = error,
        }
    }

    pub(crate) fn op_hand_run(&mut self) {
        match self.op.book.mark_hand_run() {
            Ok(()) => self.op_note_saved(
                "Steps 1–2 are marked done by hand. The Sunday checklist stays off until you OK it.",
            ),
            Err(error) => self.op.note = error,
        }
    }

    pub(crate) fn op_approve(&mut self) {
        match self.op.book.approve_weekly() {
            Ok(()) => self.op_note_saved(
                "Sunday checklist is on. It never posts, replies, DMs, likes, or follows.",
            ),
            Err(error) => self.op.note = error,
        }
    }

    pub(crate) fn op_fill_versions(&mut self) {
        let Some(index) = self.op.review else {
            self.op.note = "Set the Sunday date first.".into();
            return;
        };
        match termy_x::trends_desk::fill_versions(&mut self.op.book, index) {
            Ok(()) => self.op_note_saved("5 drafts of the winner are saved. Nothing was posted."),
            Err(error) => self.op.note = error,
        }
    }

    pub(crate) fn op_set_winner(&mut self, url: String) {
        let Some(index) = self.op.review else {
            self.op.note = "Set the Sunday date first.".into();
            return;
        };
        match self.op.book.set_winner(index, &url) {
            Ok(()) => self.op_note_saved("Winner set from a measured post."),
            Err(error) => self.op.note = error,
        }
    }

    pub(crate) fn operator_posts(&self) -> Vec<SourcePost> {
        let mut seen = HashSet::new();
        let mut posts = Vec::new();
        for post in self.all_posts() {
            if seen.insert(post.id.clone()) {
                posts.push(post.clone());
            }
        }
        for report in &self.history {
            for post in &report.posts {
                if seen.insert(post.id.clone()) {
                    posts.push(post.clone());
                }
            }
        }
        posts
    }

    pub(crate) fn operator_hits(&self) -> Vec<OutlierHit> {
        let posts = self.operator_posts();
        let refs: Vec<&SourcePost> = posts.iter().collect();
        outlier_hits(&refs, &self.op.book.watchlist)
    }

    pub(crate) fn op_keep(&mut self, id: &str) {
        let hit = self
            .operator_hits()
            .into_iter()
            .find(|hit| hit.post_id == id);
        let Some(hit) = hit else {
            self.op.note = "That post is no longer a measured 3× outlier.".into();
            return;
        };
        let note = hit.baseline.clone();
        match self.op.book.keep_outlier(hit.saved()) {
            Ok(()) => self.op_note_saved(note),
            Err(error) => self.op.note = error,
        }
    }

    pub(crate) fn op_open_studio(&mut self, cx: &mut Context<Self>) {
        let Some(package) = self.op.book.active().cloned() else {
            self.op.note = "Start a package first.".into();
            return;
        };
        self.load_package_into_studio(&package);
        cx.notify();
    }

    fn load_package_into_studio(&mut self, package: &ContentPackage) {
        self.studio.idea = package.idea.clone();
        self.studio.topic = package
            .titles
            .first()
            .cloned()
            .unwrap_or_else(|| package.idea.clone());
        self.studio.notes = package_studio_notes(package);
        self.studio.quote_url = if is_real_link(&package.structure_url) {
            package.structure_url.clone()
        } else {
            String::new()
        };
        self.studio.confirm_publish = false;
        self.studio.published_url = None;
        self.studio.status = "Equation package loaded as a draft. Nothing was posted.".into();
        self.surface = Surface::PostStudio;
    }

    pub(crate) fn op_copy_prompt(&mut self, step: u8, cx: &mut Context<Self>) {
        let text = if step == 0 {
            intake_prompt()
        } else {
            research_prompt(&self.op.book, step)
        };
        self.copy_text(&text, cx);
        self.op.note = "Copied a draft prompt. Nothing was posted.".into();
    }
}

#[path = "xl_operator_view.rs"]
mod view;
