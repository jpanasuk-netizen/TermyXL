//! Create Post canvas for Termy XL. Split from `xl_post_studio.rs` so both
//! files stay well under the size ceiling. Drafts only; publishing uses confirm.

use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement, SharedString, Styled, div, px, rgb,
};
use termy_x::draft_edit::ReplyEditor;
use termy_x::trends_desk::post_studio::preflight_score;
use termy_x::trends_desk::rewrite::RewriteKind;
use termy_x::trends_desk::{
    FormatBucket, PostMethod, STANLEY_REF_LABEL, StudioQuality, analyze_post_quality,
    cycle_hook_id, cycle_stanley_format, hook_by_id, hook_row_label, stanley_by_number,
    stanley_row_label,
};

use super::super::design::*;
use super::super::{Field, TrendsDesk, button};
use super::{StudioGenMode, section_box, studio_clip};

impl TrendsDesk {
    pub(crate) fn studio_view(&self, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let s = &self.studio;
        let is_thread =
            s.method.is_thread() || s.editor.text.lines().any(|line| line.trim() == "---");
        let quality: StudioQuality = analyze_post_quality(&s.editor.text, is_thread);
        let pre = preflight_score(&quality);
        let equation_line =
            termy_x::trends_desk::studio_equation_line(&self.op.book, &s.editor.text);
        let signal_line =
            termy_x::trends_desk::signal_coach_line(&s.editor.text, &self.op.book.guardrails);
        let image_words = self
            .op
            .book
            .active()
            .map(|package| package.image_words.clone())
            .unwrap_or_default();
        let attention_line = termy_x::trends_desk::attention_summary(
            &s.editor.text,
            &image_words,
            &self.op.book.attention,
        );
        let caret = s.editor.caret;
        let editing_body = self.field == Some(Field::StudioBody);

        let mut method_row = div().flex().flex_wrap().gap(px(6.0));
        for method in PostMethod::ALL {
            let active = s.method == method;
            method_row = method_row.child(button(
                SharedString::from(format!("studio-method-{}", method.id())),
                method.label(),
                active,
                cx.listener(move |this, _, _, cx| {
                    this.studio.method = method;
                    this.studio.confirm_publish = false;
                    cx.notify();
                }),
            ));
        }

        let mut tone_row = div().flex().flex_wrap().items_center().gap(px(6.0));
        for tone in ["Smart", "Spicy", "Funny", "Question", "Supportive"] {
            let active = s.tone.eq_ignore_ascii_case(tone);
            tone_row = tone_row.child(button(
                SharedString::from(format!("studio-tone-{tone}")),
                tone,
                active,
                cx.listener(move |this, _, _, cx| {
                    this.studio.tone = tone.into();
                    cx.notify();
                }),
            ));
        }
        tone_row = tone_row
            .child(button(
                "studio-hook-prev",
                "‹",
                false,
                cx.listener(|this, _, _, cx| {
                    this.studio.hook_id = cycle_hook_id(this.studio.hook_id, -1);
                    cx.notify();
                }),
            ))
            .child(button(
                "studio-hook-next",
                hook_row_label(s.hook_id),
                s.hook_id.is_some(),
                cx.listener(|this, _, _, cx| {
                    this.studio.hook_id = cycle_hook_id(this.studio.hook_id, 1);
                    cx.notify();
                }),
            ));

        let mut bucket_row = div().flex().flex_wrap().items_center().gap(px(6.0));
        for &bucket in FormatBucket::ALL {
            let active = s.format_bucket == bucket;
            bucket_row = bucket_row.child(button(
                SharedString::from(format!("studio-bucket-{}", bucket.id())),
                bucket.label(),
                active,
                cx.listener(move |this, _, _, cx| {
                    this.studio.format_bucket = bucket;
                    if let Some(num) = this.studio.stanley_format
                        && stanley_by_number(num)
                            .is_some_and(|fmt| bucket != FormatBucket::Any && fmt.bucket != bucket)
                    {
                        this.studio.stanley_format = None;
                    }
                    cx.notify();
                }),
            ));
        }
        let active_bucket = s.format_bucket;
        bucket_row = bucket_row
            .child(button(
                "studio-stanley-prev",
                "‹",
                false,
                cx.listener(move |this, _, _, cx| {
                    this.studio.stanley_format =
                        cycle_stanley_format(active_bucket, this.studio.stanley_format, -1);
                    cx.notify();
                }),
            ))
            .child(button(
                "studio-stanley-next",
                stanley_row_label(active_bucket, s.stanley_format),
                s.stanley_format.is_some(),
                cx.listener(move |this, _, _, cx| {
                    this.studio.stanley_format =
                        cycle_stanley_format(active_bucket, this.studio.stanley_format, 1);
                    cx.notify();
                }),
            ));

        let gen_row = div()
            .flex()
            .flex_wrap()
            .gap(px(8.0))
            .child(button(
                "studio-gen-angles",
                if s.generating {
                    "Drafting…"
                } else if s.method.is_thread() {
                    "Draft Thread"
                } else {
                    "Draft 3 Angles"
                },
                true,
                cx.listener(|this, _, _, cx| {
                    this.studio_generate(StudioGenMode::Angles, cx);
                }),
            ))
            .child(button(
                "studio-gen-hooks",
                "3 Hooks Only",
                false,
                cx.listener(|this, _, _, cx| {
                    this.studio_generate(StudioGenMode::Hooks, cx);
                }),
            ))
            .child(button(
                "studio-gen-sharpen",
                "Sharpen Draft",
                false,
                cx.listener(|this, _, _, cx| {
                    this.studio_generate(StudioGenMode::Sharpen, cx);
                }),
            ))
            .child(button(
                "studio-insert-sep",
                "+ --- Thread Split",
                false,
                cx.listener(|this, _, _, cx| {
                    this.studio.editor.insert("\n---\n");
                    this.studio.confirm_publish = false;
                    cx.notify();
                }),
            ))
            .child(button(
                "studio-clear",
                "Clear",
                false,
                cx.listener(|this, _, _, cx| {
                    this.studio.editor = ReplyEditor::new("");
                    this.studio.variants.clear();
                    this.studio.media.clear();
                    this.studio.quote_url.clear();
                    this.studio.confirm_publish = false;
                    this.studio.published_url = None;
                    this.studio.status = "Cleared Studio editor.".into();
                    cx.notify();
                }),
            ));

        let mut rewrite_row = div().flex().flex_wrap().gap(px(6.0));
        for kind in RewriteKind::ALL {
            let mode = match kind {
                RewriteKind::Punchier => StudioGenMode::Punchier,
                RewriteKind::DeSlop => StudioGenMode::DeSlop,
                RewriteKind::SparkReplies => StudioGenMode::SparkReplies,
                RewriteKind::ThreadToLong => StudioGenMode::ThreadToLong,
                RewriteKind::LongToThread => StudioGenMode::LongToThread,
            };
            rewrite_row = rewrite_row.child(button(
                SharedString::from(format!("studio-rw-{}", kind.label())),
                kind.label(),
                false,
                cx.listener(move |this, _, _, cx| {
                    this.studio_generate(mode, cx);
                }),
            ));
        }

        let mut variant_bar = div().flex().flex_wrap().gap(px(6.0));
        if s.variants.len() > 1 {
            for (idx, _v) in s.variants.iter().enumerate() {
                variant_bar = variant_bar.child(button(
                    SharedString::from(format!("studio-var-{idx}")),
                    format!("Angle {}", idx + 1),
                    s.active_variant == idx,
                    cx.listener(move |this, _, _, cx| {
                        if let Some(chosen) = this.studio.variants.get(idx).cloned() {
                            this.studio.active_variant = idx;
                            this.studio.editor = ReplyEditor::new(&chosen);
                            this.studio.confirm_publish = false;
                            cx.notify();
                        }
                    }),
                ));
            }
        }

        let editor_box = div()
            .id("desk-studio-body")
            .w_full()
            .min_w(px(0.0))
            .min_h(px(120.0))
            .px(px(12.0))
            .py(px(10.0))
            .rounded(px(10.0))
            .bg(rgb(BG_INPUT))
            .border_1()
            .border_color(rgb(if editing_body { AC_CYAN } else { BD_FOCUS }))
            .cursor_text()
            .child(if s.editor.text.is_empty() && !editing_body {
                div()
                    .text_size(px(14.0))
                    .text_color(rgb(TX_MUTED))
                    .child("Click here to write your X post, or press 'Draft 3 Angles' above…")
                    .into_any_element()
            } else {
                self.studio_body_canvas(&s.editor.text, &caret, cx)
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    this.field = Some(Field::StudioBody);
                    this.focus_root_after_click(window, cx);
                    let index = this.studio.layout.hit(
                        &this.studio.editor.text,
                        event.position.x.into(),
                        event.position.y.into(),
                    );
                    let lines = this.studio.layout.lines_for(&this.studio.editor.text);
                    this.studio.editor.click_index(
                        &lines,
                        index,
                        event.click_count.max(1),
                        event.modifiers.shift,
                    );
                    this.studio.dragging = event.click_count <= 1 && !event.modifiers.shift;
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if this.studio.dragging && event.pressed_button == Some(MouseButton::Left) {
                    let index = this.studio.layout.hit(
                        &this.studio.editor.text,
                        event.position.x.into(),
                        event.position.y.into(),
                    );
                    this.studio.editor.drag_index(index);
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _event: &MouseUpEvent, _, cx| {
                    if this.studio.dragging {
                        this.studio.dragging = false;
                        cx.notify();
                    }
                }),
            );

        let count_line = if is_thread {
            format!(
                "Thread · {} parts · max {}/275 weighted chars · {} words opener",
                quality.parts, quality.max_part_chars, quality.words
            )
        } else {
            format!(
                "{}/275 weighted chars · {} words",
                quality.max_part_chars, quality.words
            )
        };
        let worst = pre.fixes.first().cloned().unwrap_or_default();
        let preflight_line = if pre.fixes.is_empty() {
            format!("Preflight {}/100 — {}", pre.score, pre.verdict)
        } else {
            format!("Preflight {}/100 — {} — {}", pre.score, pre.verdict, worst)
        };

        let mut coach = section_box()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(
                                if quality.over_limit
                                    || quality.has_brackets
                                    || quality.has_guardrail_risk
                                {
                                    AC_ERROR
                                } else if pre.score >= 80 {
                                    AC_OK
                                } else {
                                    AC_GOLD
                                },
                            ))
                            .child(preflight_line),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(rgb(if quality.over_limit {
                                AC_ERROR
                            } else {
                                TX_SECONDARY
                            }))
                            .child(count_line),
                    ),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(TX_SECONDARY))
                    .whitespace_normal()
                    .child(format!(
                        "{}  ·  0.25s <=12w {}  ·  Save structure {}",
                        quality.dan_koe.marks(),
                        if quality.vibe_short_hook { "✓" } else { "trim" },
                        if quality.save_ready { "✓" } else { "optional" }
                    )),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(AC_CYAN))
                    .whitespace_normal()
                    .child(match (quality.matched_hook_id, quality.matched_hook_name) {
                        (Some(id), Some(name)) => {
                            format!("Ben Chan Hook match: #{id:02} {name} ✓")
                        }
                        _ => "Ben Chan Hook: optional — click Hook selector above to frame an opener.".into(),
                    }),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(AC_CYAN))
                    .whitespace_normal()
                    .child(equation_line),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(AC_GOLD))
                    .whitespace_normal()
                    .child(signal_line),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(AC_CYAN))
                    .whitespace_normal()
                    .child(attention_line),
            );
        for tip in &quality.tips {
            coach = coach.child(
                div()
                    .text_size(px(12.0))
                    .whitespace_normal()
                    .text_color(rgb(
                        if tip.contains("bracketed")
                            || tip.contains("exceeds")
                            || tip.contains("bait")
                            || tip.contains("short")
                        {
                            AC_GOLD
                        } else {
                            TX_SECONDARY
                        },
                    ))
                    .child(format!("• {tip}")),
            );
        }

        let publish_label = if s.publishing {
            "Publishing…"
        } else if s.confirm_publish {
            "Confirm Publish Now →"
        } else if is_thread {
            "Publish Thread to X"
        } else {
            "Publish to X"
        };

        let publish_row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(button(
                        "studio-media-pick",
                        if s.media.is_empty() {
                            "Attach Images".into()
                        } else {
                            format!("Images ({})", s.media.len())
                        },
                        !s.media.is_empty(),
                        cx.listener(|this, _, _, cx| {
                            this.studio_pick_images(cx);
                        }),
                    ))
                    .children((!s.media.is_empty()).then(|| {
                        button(
                            "studio-media-clear",
                            "Clear img",
                            false,
                            cx.listener(|this, _, _, cx| {
                                this.studio.media.clear();
                                cx.notify();
                            }),
                        )
                    }))
                    .child(button(
                        "studio-save-draft",
                        "Save to Drafts",
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.studio_save_draft(cx);
                        }),
                    ))
                    .child(button(
                        "studio-copy",
                        "Copy",
                        false,
                        cx.listener(|this, _, _, cx| {
                            let text = this.studio.editor.text.clone();
                            this.copy_text(&text, cx);
                            this.studio.status = termy_x::trends_desk::copied_mark().into();
                            cx.notify();
                        }),
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .children(s.confirm_publish.then(|| {
                        button(
                            "studio-publish-cancel",
                            "Cancel",
                            false,
                            cx.listener(|this, _, _, cx| {
                                this.studio.confirm_publish = false;
                                this.studio.status =
                                    "Publish cancelled. Nothing was posted.".into();
                                cx.notify();
                            }),
                        )
                    }))
                    .child(
                        div()
                            .id("studio-publish-btn")
                            .px(px(16.0))
                            .py(px(8.0))
                            .rounded(px(8.0))
                            .bg(rgb(if s.confirm_publish { AC_GOLD } else { AC_CYAN }))
                            .text_size(px(14.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(TX_INVERSE))
                            .cursor_pointer()
                            .child(publish_label)
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    this.studio_publish_click(cx);
                                    cx.stop_propagation();
                                }),
                            ),
                    ),
            );

        let audience_line = {
            let map_line = if self.dk.map.point_a.is_empty() && self.dk.map.point_b.is_empty() {
                "Tip: Fill Content Map (Point A → Point B) so Studio tailors every post to your audience.".to_string()
            } else {
                format!(
                    "Audience: {}  →  {}",
                    studio_clip(&self.dk.map.point_a, 42),
                    studio_clip(&self.dk.map.point_b, 42)
                )
            };
            let person = self.op.book.audience.trim();
            if person.is_empty() {
                map_line
            } else {
                format!(
                    "{map_line}  ·  Equation reader: {}",
                    studio_clip(person, 48)
                )
            }
        };

        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .text_size(px(16.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(AC_CYAN))
                    .child("Create Post · X Growth Studio"),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(rgb(TX_SECONDARY))
                    .whitespace_normal()
                    .child(audience_line),
            )
            .children((!s.status.is_empty()).then(|| {
                div()
                    .p(px(8.0))
                    .rounded(px(8.0))
                    .bg(rgb(BG_ACTIVE))
                    .text_size(px(13.0))
                    .text_color(rgb(AC_GOLD))
                    .whitespace_normal()
                    .child(s.status.clone())
            }))
            .children(s.published_url.as_ref().map(|url| {
                let open_url = url.clone();
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(rgb(AC_OK))
                            .child(format!("Live: {url}")),
                    )
                    .child(button(
                        "studio-open-live",
                        "Open post",
                        false,
                        cx.listener(move |_, _, _, _| {
                            let _ = webbrowser::open(&open_url);
                        }),
                    ))
                    .into_any_element()
            }))
            .child(
                section_box()
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(TX_PRIMARY))
                            .child("1. Idea & Angle"),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(6.0))
                            .child(self.field_chip(
                                "studio-topic",
                                "Topic",
                                &s.topic,
                                Field::StudioTopic,
                                cx,
                            ))
                            .child(self.field_chip(
                                "studio-idea",
                                "Core idea",
                                &s.idea,
                                Field::StudioIdea,
                                cx,
                            ))
                            .child(self.field_chip(
                                "studio-notes",
                                "Proof / Notes",
                                &s.notes,
                                Field::StudioNotes,
                                cx,
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(8.0))
                            .child(self.field_chip(
                                "studio-quote-url",
                                "Quote URL (optional)",
                                &s.quote_url,
                                Field::StudioQuote,
                                cx,
                            ))
                            .children((!s.quote_url.trim().is_empty()).then(|| {
                                button(
                                    "studio-quote-clear",
                                    "Clear quote",
                                    false,
                                    cx.listener(|this, _, _, cx| {
                                        this.studio.quote_url.clear();
                                        this.studio.confirm_publish = false;
                                        cx.notify();
                                    }),
                                )
                            })),
                    )
                    .children((!s.quote_url.trim().is_empty()).then(|| {
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(AC_CYAN))
                            .child(format!(
                                "{}: {}",
                                if s.method == PostMethod::QuoteTake {
                                    "Publishing as quote tweet of"
                                } else {
                                    "Reference link (switch Method to Quote take to quote-tweet)"
                                },
                                s.quote_url
                            ))
                    })),
            )
            .child(
                section_box()
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(TX_PRIMARY))
                            .child("2. X Method, Goal, Hook & Packaging"),
                    )
                    .child(method_row)
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(TX_SECONDARY))
                            .whitespace_normal()
                            .child(s.method.short_help().to_string()),
                    )
                    .child(tone_row)
                    .child(bucket_row)
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(TX_MUTED))
                            .whitespace_normal()
                            .child(match s.stanley_format.and_then(stanley_by_number) {
                                Some(fmt) => format!(
                                    "{STANLEY_REF_LABEL} · #{}: {} — {}",
                                    fmt.number, fmt.name, fmt.why_it_works
                                ),
                                None => format!(
                                    "{STANLEY_REF_LABEL} · {}",
                                    s.format_bucket.ref_benchmark()
                                ),
                            }),
                    )
                    .children(s.hook_id.and_then(hook_by_id).map(|h| {
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(AC_GOLD))
                            .whitespace_normal()
                            .child(format!(
                                "Hook #{:02} ({}) template: {}",
                                h.id, h.name, h.template
                            ))
                    }))
                    .child(gen_row)
                    .child(rewrite_row),
            )
            .child(
                section_box()
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(TX_PRIMARY))
                            .child("3. Edit, Check & Publish"),
                    )
                    .child(variant_bar)
                    .child(editor_box)
                    .child(coach)
                    .child(publish_row),
            )
            .into_any_element()
    }
}
