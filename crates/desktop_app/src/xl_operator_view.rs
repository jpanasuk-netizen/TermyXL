//! Equation tab. Seven steps across an ultrawide window, wrapping when it narrows.

use gpui_kit::{
    Context, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, px, rgb,
};
use termy_x::trends_desk::{
    BENMATHEW_SOURCE, BENMATHEW_URL, EQUATION, FormatSlot, Guardrails, PASCIO_MIX, Presentation,
    SCALE_LINE, STANLEY_REF_LABEL, Signal, Triggers, VIBE_URL, WATCHLIST_MIN, angle_line,
    attention_read, channel_plan, context_line, matching_map_topic, operator_columns_for_width,
    operator_status, package_report, parse_signal_counts, presentation_read,
    recommend_three_formats, reference_score, review_split, slop_summary, step_marks, takeaway,
};

use super::super::design::*;
use super::super::{Field, TrendsDesk, button};
use super::OpTarget;

fn heading(text: &str) -> gpui_kit::AnyElement {
    div()
        .text_size(px(16.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(AC_CYAN))
        .child(text.to_string())
        .into_any_element()
}

fn muted(text: impl Into<SharedString>) -> gpui_kit::AnyElement {
    div()
        .text_size(px(12.0))
        .whitespace_normal()
        .text_color(rgb(TX_SECONDARY))
        .child(text.into())
        .into_any_element()
}

fn panel(width: f32) -> gpui_kit::Div {
    div()
        .w(px(width))
        .min_w(px(0.0))
        .p(px(10.0))
        .rounded(px(10.0))
        .bg(rgb(BG_CARD))
        .border_1()
        .border_color(rgb(BD_FOCUS))
        .flex()
        .flex_col()
        .gap(px(6.0))
}

fn shown(text: &str) -> &str {
    if text.trim().is_empty() {
        "not set"
    } else {
        text.trim()
    }
}

fn weight_chip(signal: Signal) -> gpui_kit::AnyElement {
    div()
        .px(px(8.0))
        .py(px(4.0))
        .rounded(px(8.0))
        .bg(rgb(BG_INPUT))
        .text_size(px(12.0))
        .text_color(rgb(if signal.positive() { AC_OK } else { AC_ERROR }))
        .child(format!("{} {}", signal.title(), signal.weight_label()))
        .into_any_element()
}

impl TrendsDesk {
    pub(crate) fn operator_view(&self, width: f32, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let cols = operator_columns_for_width(width).max(1) as f32;
        let gaps = (cols - 1.0) * 10.0;
        let card_w = ((width - 48.0 - gaps) / cols).clamp(260.0, 560.0);
        let book = &self.op.book;
        let mut marks = div().flex().flex_wrap().gap(px(8.0));
        for (label, ok) in step_marks(book) {
            marks = marks.child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(if ok { AC_OK } else { TX_SECONDARY }))
                    .child(format!("{} {label}", if ok { "✓" } else { "○" })),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(heading("Equation · Viral operator"))
            .child(muted(EQUATION))
            .child(muted(
                "You hold the final say. This tab researches, plans, and drafts. It does not post, reply, DM, like, or follow.",
            ))
            .child(muted(operator_status(book)))
            .child(muted(context_line(book)))
            .children((!self.op.note.is_empty()).then(|| {
                div()
                    .text_size(px(13.0))
                    .whitespace_normal()
                    .text_color(rgb(AC_GOLD))
                    .child(self.op.note.clone())
            }))
            .child(self.op_box(cx))
            .child(self.op_weights(cx))
            .child(self.op_attention(cx))
            .child(marks)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap(px(10.0))
                    .child(self.op_channels(card_w, cx))
                    .child(self.op_outliers(card_w, cx))
                    .child(self.op_angles(card_w, cx))
                    .child(self.op_package_card(card_w, cx))
                    .child(self.op_presentation(card_w, cx))
                    .child(self.op_team(card_w, cx))
                    .child(self.op_sunday(card_w, cx)),
            )
            .into_any_element()
    }

    fn op_weights(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let guard = self.op.book.guardrails;
        let draft = self
            .op
            .book
            .active()
            .map(|package| package.draft.clone())
            .filter(|text| !text.trim().is_empty())
            .unwrap_or_else(|| self.studio.editor.text.clone());
        let score = parse_signal_counts(&self.op.book.weight_counts)
            .map(|counts| reference_score(&counts))
            .unwrap_or_else(|error| termy_x::trends_desk::ReferenceScore {
                total_milli: 0,
                lines: vec![error],
                summary: BENMATHEW_SOURCE.into(),
            });
        let mut positive = div().flex().flex_wrap().gap(px(6.0));
        for signal in Signal::POSITIVE {
            positive = positive.child(weight_chip(signal));
        }
        let mut penalties = div().flex().flex_wrap().gap(px(6.0));
        for signal in Signal::PENALTIES {
            penalties = penalties.child(weight_chip(signal));
        }
        let mut questions = div().flex().flex_wrap().gap(px(6.0));
        for index in 0..4 {
            let on = guard.question(index);
            questions = questions.child(button(
                SharedString::from(format!("desk-op-ask-{index}")),
                Guardrails::QUESTIONS[index],
                on,
                cx.listener(move |this, _, _, cx| {
                    let next = !this.op.book.guardrails.question(index);
                    this.op.book.guardrails.set_question(index, next);
                    this.op.note = "Pre-post check saved. It does not block the draft.".into();
                    this.save_operator_file();
                    cx.notify();
                }),
            ));
        }
        let mut video = div().flex().flex_wrap().gap(px(6.0));
        for index in 0..4 {
            let on = guard.video(index);
            video = video.child(button(
                SharedString::from(format!("desk-op-video-{index}")),
                Guardrails::VIDEO[index],
                on,
                cx.listener(move |this, _, _, cx| {
                    let next = !this.op.book.guardrails.video(index);
                    this.op.book.guardrails.set_video(index, next);
                    this.op.note = "Video cue saved. It does not block the draft.".into();
                    this.save_operator_file();
                    cx.notify();
                }),
            ));
        }
        let mut block = div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .p(px(10.0))
            .rounded(px(10.0))
            .bg(rgb(BG_CARD))
            .border_1()
            .border_color(rgb(BD_FOCUS))
            .child(heading("Signal weights · @benmathew · 1 Dec 2026"))
            .child(muted(takeaway()))
            .child(positive)
            .child(penalties)
            .child(button(
                "desk-op-weights",
                "Reference counts (copy link 1, reply 2)",
                self.op.target == OpTarget::WeightCounts,
                cx.listener(|this, _, _, cx| {
                    this.op_use(OpTarget::WeightCounts);
                    cx.notify();
                }),
            ))
            .child(button(
                "desk-op-weights-source",
                "Open the source post",
                false,
                cx.listener(|this, _, _, cx| {
                    let _ = webbrowser::open(BENMATHEW_URL);
                    this.op.note = "Opened the @benmathew source post.".into();
                    cx.notify();
                }),
            ))
            .child(muted(score.summary.clone()));
        for line in &score.lines {
            block = block.child(muted(line.clone()));
        }
        block = block
            .child(muted(guard.summary()))
            .child(questions)
            .child(muted(
                "Video cues, when the piece is video. Your checks, not a measurement.",
            ))
            .child(video)
            .child(muted(slop_summary(&draft)))
            .child(muted(STANLEY_REF_LABEL));
        for fmt in recommend_three_formats(&self.settings.focus) {
            block = block.child(muted(format!(
                "L92 #{} [{}]: {} — {}",
                fmt.number,
                fmt.bucket.label(),
                fmt.name,
                fmt.why_it_works
            )));
        }
        let mix_line = PASCIO_MIX
            .iter()
            .map(|m| format!("{}% {}", m.share_pct, m.goal))
            .collect::<Vec<_>>()
            .join("  ·  ");
        block = block.child(muted(format!("Pascio mix (L84 ref): {mix_line}")));
        block.into_any_element()
    }

    fn op_attention(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let image = self
            .op
            .book
            .active()
            .map(|package| package.image_words.clone())
            .unwrap_or_default();
        let draft = self
            .op
            .book
            .active()
            .map(|package| package.draft.clone())
            .filter(|text| !text.trim().is_empty())
            .unwrap_or_else(|| self.studio.editor.text.clone());
        let read = attention_read(&draft, &image, &self.op.book.attention);
        let mut chips = div().flex().flex_wrap().gap(px(6.0));
        for cue in &read.cues {
            chips = chips.child(
                div()
                    .px(px(8.0))
                    .py(px(4.0))
                    .rounded(px(8.0))
                    .bg(rgb(BG_INPUT))
                    .text_size(px(12.0))
                    .text_color(rgb(if cue.hit { AC_OK } else { TX_SECONDARY }))
                    .child(format!(
                        "{} {} · {}",
                        if cue.hit { "✓" } else { "○" },
                        cue.title,
                        termy_x::trends_desk::STUDIES
                            .iter()
                            .find(|study| study.index == cue.study)
                            .map(|study| study.steal)
                            .unwrap_or("")
                    )),
            );
        }
        let face = self.op.book.attention.face_in_image;
        let gaze = self.op.book.attention.gaze_at_headline;
        div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .p(px(10.0))
            .rounded(px(10.0))
            .bg(rgb(BG_CARD))
            .border_1()
            .border_color(rgb(BD_FOCUS))
            .child(heading("Attention · @VibeMarketer_ · 1 Dec 2026"))
            .child(muted(read.summary.clone()))
            .child(chips)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(6.0))
                    .child(button(
                        "desk-op-big-idea",
                        format!("One big idea: {}", shown(&self.op.book.attention.big_idea)),
                        self.op.target == OpTarget::BigIdea,
                        cx.listener(|this, _, _, cx| {
                            this.op_use(OpTarget::BigIdea);
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        "desk-op-face",
                        "Face is in the image",
                        face,
                        cx.listener(|this, _, _, cx| {
                            this.op.book.attention.face_in_image =
                                !this.op.book.attention.face_in_image;
                            this.op.note =
                                "Face toggle saved. The desk cannot see the image, and the +38% is Bakhshi 2014, not your likes.".into();
                            this.save_operator_file();
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        "desk-op-gaze",
                        "Face looks at the headline",
                        gaze,
                        cx.listener(|this, _, _, cx| {
                            this.op.book.attention.gaze_at_headline =
                                !this.op.book.attention.gaze_at_headline;
                            this.op.note =
                                "Gaze toggle saved. That is your say, not an eye-tracker.".into();
                            this.save_operator_file();
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        "desk-op-vibe-source",
                        "Open the source post",
                        false,
                        cx.listener(|this, _, _, cx| {
                            let _ = webbrowser::open(VIBE_URL);
                            this.op.note = "Opened the @VibeMarketer_ source post.".into();
                            cx.notify();
                        }),
                    )),
            )
            .into_any_element()
    }

    fn op_box(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .child(self.field_chip(
                "desk-op-input",
                self.op.target.label(),
                &self.op.input,
                Field::OpInput,
                cx,
            ))
            .child(button(
                "desk-op-apply",
                "Apply",
                false,
                cx.listener(|this, _, _, cx| {
                    this.op_apply();
                    cx.notify();
                }),
            ))
            .child(button(
                "desk-op-niche",
                format!("Niche: {}", shown(&self.op.book.niche)),
                self.op.target == OpTarget::Niche,
                cx.listener(|this, _, _, cx| {
                    this.op_use(OpTarget::Niche);
                    cx.notify();
                }),
            ))
            .child(button(
                "desk-op-offer",
                format!("Offer: {}", shown(&self.op.book.offer)),
                self.op.target == OpTarget::Offer,
                cx.listener(|this, _, _, cx| {
                    this.op_use(OpTarget::Offer);
                    cx.notify();
                }),
            ))
            .child(button(
                "desk-op-audience",
                format!("One reader: {}", shown(&self.op.book.audience)),
                self.op.target == OpTarget::Audience,
                cx.listener(|this, _, _, cx| {
                    this.op_use(OpTarget::Audience);
                    cx.notify();
                }),
            ))
            .child(button(
                "desk-op-hours",
                self.op.book.hours_label(),
                self.op.target == OpTarget::Hours,
                cx.listener(|this, _, _, cx| {
                    this.op_use(OpTarget::Hours);
                    cx.notify();
                }),
            ))
            .child(button(
                "desk-op-strength",
                self.op.book.strength.label(),
                false,
                cx.listener(|this, _, _, cx| {
                    this.op_cycle_strength();
                    cx.notify();
                }),
            ))
            .child(button(
                "desk-op-team",
                self.op.book.team.label(),
                false,
                cx.listener(|this, _, _, cx| {
                    this.op_cycle_team();
                    cx.notify();
                }),
            ))
            .child(button(
                "desk-op-intake",
                "Copy intake prompt",
                false,
                cx.listener(|this, _, _, cx| {
                    this.op_copy_prompt(0, cx);
                    cx.notify();
                }),
            ))
            .into_any_element()
    }

    fn op_channels(&self, width: f32, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let plan = channel_plan(&self.op.book.channels);
        let mut body = panel(width)
            .child(heading("1 · Channels"))
            .child(muted(plan.summary.clone()))
            .child(button(
                "desk-op-add-channel",
                "Add channel",
                self.op.target == OpTarget::Channel,
                cx.listener(|this, _, _, cx| {
                    this.op_use(OpTarget::Channel);
                    cx.notify();
                }),
            ))
            .child(button(
                "desk-op-followers",
                "Set followers (exact, or blank)",
                self.op.target == OpTarget::Followers,
                cx.listener(|this, _, _, cx| {
                    this.op_use(OpTarget::Followers);
                    cx.notify();
                }),
            ))
            .child(button(
                "desk-op-copy-1",
                "Copy step prompt",
                false,
                cx.listener(|this, _, _, cx| {
                    this.op_copy_prompt(1, cx);
                    cx.notify();
                }),
            ));
        for (index, channel) in self.op.book.channels.iter().enumerate() {
            let missing = channel.formats.missing();
            let gap = if missing.is_empty() {
                "all four formats".into()
            } else {
                format!("missing {}", missing.join(", "))
            };
            body = body.child(muted(format!(
                "{} · {} · {} · {gap}",
                channel.name,
                if channel.primary {
                    "primary"
                } else {
                    "secondary"
                },
                channel.followers_label()
            )));
            body = body.child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(6.0))
                    .child(button(
                        SharedString::from(format!("desk-op-ch-{index}")),
                        "Select",
                        self.op.channel == Some(index),
                        cx.listener(move |this, _, _, cx| {
                            this.op.channel = Some(index);
                            this.op.note = "Channel selected.".into();
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        SharedString::from(format!("desk-op-pri-{index}")),
                        if channel.primary {
                            "Primary"
                        } else {
                            "Make primary"
                        },
                        channel.primary,
                        cx.listener(move |this, _, _, cx| {
                            this.op_toggle_primary(index);
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        SharedString::from(format!("desk-op-job-{index}")),
                        channel.job.label(),
                        channel.job != termy_x::trends_desk::ChannelJob::Unset,
                        cx.listener(move |this, _, _, cx| {
                            this.op_cycle_job(index);
                            cx.notify();
                        }),
                    )),
            );
            body = body.child(self.op_formats(index, cx));
        }
        body.into_any_element()
    }

    fn op_formats(&self, index: usize, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let formats = self
            .op
            .book
            .channels
            .get(index)
            .map(|channel| channel.formats.clone())
            .unwrap_or_default();
        let slots = [
            (FormatSlot::ShortVideo, formats.short_video),
            (FormatSlot::LongVideo, formats.long_video),
            (FormatSlot::ShortWritten, formats.short_written),
            (FormatSlot::LongWritten, formats.long_written),
        ];
        let mut row = div().flex().flex_wrap().gap(px(6.0));
        for (slot_index, (slot, on)) in slots.into_iter().enumerate() {
            row = row.child(button(
                SharedString::from(format!("desk-op-fmt-{index}-{slot_index}")),
                slot.label(),
                on,
                cx.listener(move |this, _, _, cx| {
                    this.op_toggle_format(index, slot);
                    cx.notify();
                }),
            ));
        }
        row.into_any_element()
    }

    fn op_outliers(&self, width: f32, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let hits = self.operator_hits();
        let mut body = panel(width)
            .child(heading("2 · Outliers"))
            .child(muted(format!(
                "Watchlist {}/{WATCHLIST_MIN}. A post counts only with a real link, real likes/reposts/replies, and 3× that account's measured median.",
                self.op.book.watchlist.len()
            )))
            .child(button(
                "desk-op-watch",
                "Add account (@handle https://…)",
                self.op.target == OpTarget::Watch,
                cx.listener(|this, _, _, cx| {
                    this.op_use(OpTarget::Watch);
                    cx.notify();
                }),
            ))
            .child(button(
                "desk-op-hand",
                if self.op.book.hand_ran { "Steps 1–2 done by hand" } else { "I ran steps 1–2 by hand" },
                self.op.book.hand_ran,
                cx.listener(|this, _, _, cx| {
                    this.op_hand_run();
                    cx.notify();
                }),
            ))
            .child(button(
                "desk-op-ok",
                if self.op.book.weekly_ok { "Sunday checklist on" } else { "OK the Sunday checklist" },
                self.op.book.weekly_ok,
                cx.listener(|this, _, _, cx| {
                    this.op_approve();
                    cx.notify();
                }),
            ))
            .child(button(
                "desk-op-copy-2",
                "Copy step prompt",
                false,
                cx.listener(|this, _, _, cx| {
                    this.op_copy_prompt(2, cx);
                    cx.notify();
                }),
            ));
        if self.op.book.watchlist.is_empty() {
            body = body.child(muted(
                "No accounts yet. Ask for 10 links before treating anything as an outlier.",
            ));
        } else {
            let names = self
                .op
                .book
                .watchlist
                .iter()
                .map(|account| format!("@{} ({})", account.handle, account.platform))
                .collect::<Vec<_>>()
                .join(", ");
            body = body.child(muted(names));
        }
        if hits.is_empty() {
            body = body.child(muted(
                "No measured 3× outlier on the desk. Refresh a column, or keep watching. No multiple is estimated.",
            ));
        }
        for hit in hits.iter().take(4) {
            let id = hit.post_id.clone();
            let url = hit.url.clone();
            body = body.child(muted(format!(
                "@{} · {} likes · {} reposts · {} replies · {} · {}",
                hit.author.trim_start_matches('@'),
                hit.likes,
                hit.reposts,
                hit.replies,
                hit.views_label(),
                hit.baseline
            )));
            let open_id = id.clone();
            body = body.child(
                div()
                    .flex()
                    .gap(px(6.0))
                    .child(button(
                        SharedString::from(format!("desk-op-keep-{id}")),
                        "Keep",
                        self.op.book.outliers.iter().any(|item| item.id == id),
                        cx.listener(move |this, _, _, cx| {
                            this.op_keep(&id);
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        SharedString::from(format!("desk-op-open-{open_id}")),
                        "Open link",
                        false,
                        cx.listener(move |this, _, _, cx| {
                            let _ = webbrowser::open(&url);
                            this.op.note = "Opened the source link.".into();
                            cx.notify();
                        }),
                    )),
            );
        }
        body = body
            .child(button(
                "desk-op-topic",
                "Group repeating topic",
                self.op.target == OpTarget::Topic,
                cx.listener(|this, _, _, cx| {
                    this.op_use(OpTarget::Topic);
                    cx.notify();
                }),
            ))
            .child(self.op_signals(cx));
        for (index, topic) in self.op.book.topics.iter().enumerate() {
            let repeating = if topic.outlier_ids.len() >= 2 {
                "repeating"
            } else {
                "one post so far"
            };
            body = body.child(button(
                SharedString::from(format!("desk-op-topic-{index}")),
                format!("{} · {} · {repeating}", topic.name, topic.outlier_ids.len()),
                self.op.topic == Some(index),
                cx.listener(move |this, _, _, cx| {
                    this.op.topic = Some(index);
                    cx.notify();
                }),
            ));
        }
        body.into_any_element()
    }

    fn op_signals(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let kinds = [
            (termy_x::trends_desk::SignalKind::Trend, "Trend note"),
            (
                termy_x::trends_desk::SignalKind::Autocomplete,
                "Autocomplete note",
            ),
            (termy_x::trends_desk::SignalKind::Comment, "Comment note"),
            (termy_x::trends_desk::SignalKind::Dm, "DM note"),
        ];
        let mut row = div().flex().flex_wrap().gap(px(6.0));
        for (kind_index, (kind, label)) in kinds.into_iter().enumerate() {
            row = row.child(button(
                SharedString::from(format!("desk-op-sig-{kind_index}")),
                label,
                self.op.target == OpTarget::Signal && self.op.signal == kind,
                cx.listener(move |this, _, _, cx| {
                    this.op.signal = kind;
                    this.op_use(OpTarget::Signal);
                    cx.notify();
                }),
            ));
        }
        row.into_any_element()
    }

    fn op_angles(&self, width: f32, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let map_names: Vec<String> = self
            .dk
            .map
            .topics
            .iter()
            .map(|topic| topic.name.clone())
            .collect();
        let map_refs: Vec<&str> = map_names.iter().map(String::as_str).collect();
        let mut body = panel(width)
            .child(heading("3 · Angles"))
            .child(muted(
                "What only you can say, build in public or proof, and a funnel job. How-tos, beginner guides, and step-by-steps come first.",
            ))
            .child(button(
                "desk-op-angle-topic",
                format!("Topic: {}", shown(&self.op.angle_topic)),
                self.op.target == OpTarget::AngleTopic,
                cx.listener(|this, _, _, cx| {
                    this.op_use(OpTarget::AngleTopic);
                    cx.notify();
                }),
            ))
            .child(button(
                "desk-op-only",
                format!("Only I can: {}", shown(&self.op.only_i)),
                self.op.target == OpTarget::OnlyI,
                cx.listener(|this, _, _, cx| {
                    this.op_use(OpTarget::OnlyI);
                    cx.notify();
                }),
            ))
            .child(button(
                "desk-op-copy-3",
                "Copy step prompt",
                false,
                cx.listener(|this, _, _, cx| {
                    this.op_copy_prompt(3, cx);
                    cx.notify();
                }),
            ));
        for (index, angle) in self.op.book.angles.iter().enumerate() {
            let mut line = angle_line(angle);
            if let Some(on_map) = matching_map_topic(&angle.topic, &map_refs) {
                line.push_str(" · ");
                line.push_str(&on_map);
            }
            body = body.child(button(
                SharedString::from(format!("desk-op-angle-{index}")),
                line,
                self.op.angle == Some(index),
                cx.listener(move |this, _, _, cx| {
                    this.op.angle = Some(index);
                    cx.notify();
                }),
            ));
        }
        body = body.child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(6.0))
                .child(button(
                    "desk-op-mode",
                    "Cycle build / proof",
                    false,
                    cx.listener(|this, _, _, cx| {
                        this.op_cycle_angle("mode");
                        cx.notify();
                    }),
                ))
                .child(button(
                    "desk-op-funnel",
                    "Cycle TOF / MOF / BOF",
                    false,
                    cx.listener(|this, _, _, cx| {
                        this.op_cycle_angle("funnel");
                        cx.notify();
                    }),
                ))
                .child(button(
                    "desk-op-shape",
                    "Cycle how-to / beginner / steps",
                    false,
                    cx.listener(|this, _, _, cx| {
                        this.op_cycle_angle("shape");
                        cx.notify();
                    }),
                )),
        );
        body.into_any_element()
    }

    fn op_package_card(&self, width: f32, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let report = self.op.book.active().map(package_report);
        let mut body = panel(width)
            .child(heading("4 · Packaging"))
            .child(muted(
                "5 titles, one image concept in 5 words or fewer, 3 hooks, a promise and CTA for the funnel job, and 2+ triggers.",
            ))
            .child(button(
                "desk-op-idea",
                "New package from the box",
                self.op.target == OpTarget::Idea,
                cx.listener(|this, _, _, cx| {
                    this.op_use(OpTarget::Idea);
                    cx.notify();
                }),
            ));
        for (index, package) in self.op.book.packages.iter().enumerate() {
            body = body.child(button(
                SharedString::from(format!("desk-op-pkg-{index}")),
                format!("{} · {}", package.id, package.idea),
                self.op.package == Some(index),
                cx.listener(move |this, _, _, cx| {
                    this.op.package = Some(index);
                    this.op.book.active_package = Some(index);
                    this.save_operator_file();
                    cx.notify();
                }),
            ));
        }
        if let Some(report) = report {
            body = body.child(muted(report.summary));
            for line in &report.lines {
                body = body.child(muted(format!(
                    "{} {}",
                    if line.ok { "✓" } else { "○" },
                    line.label
                )));
            }
            for note in &report.notes {
                body = body.child(muted(note.clone()));
            }
        }
        body = body
            .child(self.op_package_fields(cx))
            .child(self.op_triggers(cx))
            .child(button(
                "desk-op-studio",
                "Open in Create Post",
                false,
                cx.listener(|this, _, _, cx| {
                    this.op_open_studio(cx);
                }),
            ))
            .child(button(
                "desk-op-copy-4",
                "Copy step prompt",
                false,
                cx.listener(|this, _, _, cx| {
                    this.op_copy_prompt(4, cx);
                    cx.notify();
                }),
            ));
        body.into_any_element()
    }

    fn op_package_fields(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let fields = [
            (OpTarget::Title, "title", "Add title"),
            (OpTarget::Image, "image", "Image words"),
            (OpTarget::Hook, "hook", "Add hook"),
            (OpTarget::Promise, "promise", "Promise"),
            (OpTarget::Cta, "cta", "CTA"),
            (OpTarget::Structure, "structure", "Structure link"),
            (OpTarget::Timing, "timing", "Timing note"),
        ];
        let mut row = div().flex().flex_wrap().gap(px(6.0));
        for (target, id, label) in fields {
            row = row.child(button(
                SharedString::from(format!("desk-op-field-{id}")),
                label,
                self.op.target == target,
                cx.listener(move |this, _, _, cx| {
                    this.op_use(target);
                    cx.notify();
                }),
            ));
        }
        row.into_any_element()
    }

    fn op_triggers(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let triggers = self
            .op
            .book
            .active()
            .map(|package| package.triggers.clone())
            .unwrap_or_default();
        let mut row = div().flex().flex_wrap().gap(px(6.0));
        for index in 0..5 {
            row = row.child(button(
                SharedString::from(format!("desk-op-trigger-{index}")),
                Triggers::LABELS[index],
                triggers.get(index),
                cx.listener(move |this, _, _, cx| {
                    this.op_toggle_trigger(index);
                    cx.notify();
                }),
            ));
        }
        row.into_any_element()
    }

    fn op_presentation(&self, width: f32, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let draft = self
            .op
            .book
            .active()
            .map(|package| package.draft.clone())
            .unwrap_or_default();
        let read = presentation_read(if draft.trim().is_empty() {
            &self.studio.editor.text
        } else {
            &draft
        });
        let checks = self
            .op
            .book
            .active()
            .map(|package| package.presentation.clone())
            .unwrap_or_default();
        let mut body = panel(width)
            .child(heading("5 · Presentation"))
            .child(muted(
                "Your five checks are a decision. The local read underneath is not a measurement.",
            ))
            .child(button(
                "desk-op-draft",
                "Save draft text onto the package",
                self.op.target == OpTarget::Draft,
                cx.listener(|this, _, _, cx| {
                    this.op_use(OpTarget::Draft);
                    cx.notify();
                }),
            ))
            .child(button(
                "desk-op-copy-5",
                "Copy step prompt",
                false,
                cx.listener(|this, _, _, cx| {
                    this.op_copy_prompt(5, cx);
                    cx.notify();
                }),
            ));
        body = body.child(self.op_presentation_checks(&checks, cx));
        body = body.child(muted(read.summary));
        for line in &read.lines {
            body = body.child(muted(format!(
                "{} {}",
                if line.ok { "✓" } else { "○" },
                line.label
            )));
        }
        body.into_any_element()
    }

    fn op_presentation_checks(
        &self,
        checks: &Presentation,
        cx: &mut Context<Self>,
    ) -> gpui_kit::AnyElement {
        let mut row = div().flex().flex_wrap().gap(px(6.0));
        for index in 0..5 {
            row = row.child(button(
                SharedString::from(format!("desk-op-present-{index}")),
                Presentation::LABELS[index],
                checks.get(index),
                cx.listener(move |this, _, _, cx| {
                    this.op_toggle_presentation(index);
                    cx.notify();
                }),
            ));
        }
        row.into_any_element()
    }

    fn op_team(&self, width: f32, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let mut body = panel(width)
            .child(heading("6 · Team"))
            .child(muted(
                "Learn or hire for each gap. Covered means you already have it.",
            ))
            .child(muted(SCALE_LINE))
            .child(button(
                "desk-op-copy-6",
                "Copy step prompt",
                false,
                cx.listener(|this, _, _, cx| {
                    this.op_copy_prompt(6, cx);
                    cx.notify();
                }),
            ));
        for (index, (label, call)) in self.op.book.skills.rows().into_iter().enumerate() {
            body = body.child(button(
                SharedString::from(format!("desk-op-skill-{index}")),
                format!("{label}: {}", call.label()),
                call.decided(),
                cx.listener(move |this, _, _, cx| {
                    this.op_cycle_skill(index);
                    cx.notify();
                }),
            ));
        }
        body.into_any_element()
    }

    fn op_sunday(&self, width: f32, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let split = self
            .op
            .review
            .and_then(|index| self.op.book.reviews.get(index))
            .map(review_split);
        let mut body = panel(width)
            .child(heading("7 · Sunday"))
            .child(muted(
                "Measured posts stay in the MEASURED block. Guesses stay under GUESSES. Five versions are drafts.",
            ))
            .child(button(
                "desk-op-sunday",
                "Set Sunday (YYYY-MM-DD)",
                self.op.target == OpTarget::Sunday,
                cx.listener(|this, _, _, cx| {
                    this.op_use(OpTarget::Sunday);
                    cx.notify();
                }),
            ))
            .child(button(
                "desk-op-measured",
                "Add measured: url | likes | reposts | replies | topic",
                self.op.target == OpTarget::Measured,
                cx.listener(|this, _, _, cx| {
                    this.op_use(OpTarget::Measured);
                    cx.notify();
                }),
            ))
            .child(button(
                "desk-op-guess",
                "Add a guess",
                self.op.target == OpTarget::Guess,
                cx.listener(|this, _, _, cx| {
                    this.op_use(OpTarget::Guess);
                    cx.notify();
                }),
            ))
            .child(button(
                "desk-op-versions",
                "Draft 5 versions of the winner",
                false,
                cx.listener(|this, _, _, cx| {
                    this.op_fill_versions();
                    cx.notify();
                }),
            ))
            .child(button(
                "desk-op-copy-7",
                "Copy step prompt",
                false,
                cx.listener(|this, _, _, cx| {
                    this.op_copy_prompt(7, cx);
                    cx.notify();
                }),
            ));
        if let Some(split) = split {
            body = body.child(
                div()
                    .text_size(px(12.0))
                    .whitespace_normal()
                    .text_color(rgb(AC_CYAN))
                    .child(split.measured.clone()),
            );
            body = body.child(
                div()
                    .text_size(px(12.0))
                    .whitespace_normal()
                    .text_color(rgb(AC_GOLD))
                    .child(split.guesses.clone()),
            );
            for (index, draft) in split.drafts.iter().enumerate() {
                body = body.child(muted(format!("{}. {draft}", index + 1)));
            }
        }
        if let Some(review) = self
            .op
            .review
            .and_then(|index| self.op.book.reviews.get(index))
        {
            for (index, post) in review.posts.iter().enumerate() {
                let url = post.url.clone();
                body = body.child(button(
                    SharedString::from(format!("desk-op-win-{index}")),
                    format!("This won · {}", post.topic),
                    review.winner_url == url,
                    cx.listener(move |this, _, _, cx| {
                        this.op_set_winner(url.clone());
                        cx.notify();
                    }),
                ));
            }
        }
        body.into_any_element()
    }

    pub(crate) fn operator_outlier_section(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let hits = self.operator_hits();
        let mut block = div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(heading("3× watched outliers · Equation step 2"));
        if self.op.book.watchlist.is_empty() {
            block = block.child(muted(
                "Add 10 accounts on the Equation tab before a 3× call. No number is estimated.",
            ));
        } else if hits.is_empty() {
            block = block.child(muted(
                "Nothing on the desk is 3× a watched account's measured median. Posts without a real link or real engagement are skipped.",
            ));
        }
        for hit in hits.iter().take(6) {
            let id = hit.post_id.clone();
            let keep_id = id.clone();
            let url = hit.url.clone();
            block = block.child(
                panel(460.0)
                    .child(muted(format!(
                        "@{} · {} likes · {} reposts · {} replies · {}",
                        hit.author.trim_start_matches('@'),
                        hit.likes,
                        hit.reposts,
                        hit.replies,
                        hit.baseline
                    )))
                    .child(muted(hit.url.clone()))
                    .child(
                        div()
                            .flex()
                            .gap(px(6.0))
                            .child(button(
                                SharedString::from(format!("desk-vault-keep-{id}")),
                                "Keep on Equation",
                                false,
                                cx.listener(move |this, _, _, cx| {
                                    this.op_keep(&keep_id);
                                    cx.notify();
                                }),
                            ))
                            .child(button(
                                SharedString::from(format!("desk-vault-eq-open-{id}")),
                                "Open",
                                false,
                                cx.listener(move |this, _, _, cx| {
                                    let _ = webbrowser::open(&url);
                                    this.action_note = "Opened in browser.".into();
                                    cx.notify();
                                }),
                            )),
                    ),
            );
        }
        block.into_any_element()
    }
}
