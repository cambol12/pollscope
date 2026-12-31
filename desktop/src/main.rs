mod stats;

use std::time::Instant;

use gpui_kit::component::{
    button::{Button, ButtonVariants},
    label::Label,
};
use gpui_kit::*;

use stats::{nearest_tier, summarize};

const MAX_SAMPLES: usize = 20_000;

struct PollScope {
    /// Mouse-move event timestamps, capped to the last MAX_SAMPLES.
    stamps: Vec<Instant>,
    status: String,
}

impl PollScope {
    fn new() -> Self {
        Self {
            stamps: Vec::new(),
            status: String::new(),
        }
    }

    fn intervals_ms(&self) -> Vec<f64> {
        self.stamps
            .windows(2)
            .map(|w| w[1].duration_since(w[0]).as_secs_f64() * 1000.0)
            .collect()
    }

    fn on_mouse_move(&mut self, _: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.stamps.push(Instant::now());
        if self.stamps.len() > MAX_SAMPLES {
            let excess = self.stamps.len() - MAX_SAMPLES;
            self.stamps.drain(..excess);
        }
        cx.notify();
    }

    fn reset(&mut self, cx: &mut Context<Self>) {
        self.stamps.clear();
        self.status.clear();
        cx.notify();
    }

    fn export_csv(&mut self, cx: &mut Context<Self>) {
        let mut out = String::from("index,interval_ms\n");
        for (i, v) in self.intervals_ms().iter().enumerate() {
            out.push_str(&format!("{i},{v:.3}\n"));
        }
        self.status = match std::fs::write("pollscope.csv", out) {
            Ok(()) => "Exported pollscope.csv".to_string(),
            Err(e) => format!("Export failed: {e}"),
        };
        cx.notify();
    }
}

fn metric(value: String, label: &'static str) -> impl IntoElement {
    div()
        .flex_1()
        .bg(rgb(0x171d24))
        .border_1()
        .border_color(rgb(0x232c37))
        .rounded_md()
        .p_3()
        .child(div().text_2xl().child(value))
        .child(div().text_sm().text_color(rgb(0x9fb0c0)).child(label))
}

impl Render for PollScope {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let s = summarize(&self.intervals_ms());
        let tier = if s.count == 0 {
            "—".to_string()
        } else {
            match nearest_tier(s.median_hz) {
                Some(t) => format!("{t} Hz"),
                None => "custom".to_string(),
            }
        };
        let fmt = |v: f64, digits: usize| {
            if s.count == 0 {
                "—".to_string()
            } else {
                format!("{v:.digits$}")
            }
        };

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0x101418))
            .text_color(rgb(0xe6edf3))
            .p_6()
            .gap_4()
            .child(div().text_3xl().child("PollScope"))
            .child(
                div()
                    .text_color(rgb(0x9fb0c0))
                    .child("Mouse polling rate & jitter analyzer. Move your mouse in fast circles inside the pad for a few seconds."),
            )
            .child(
                div()
                    .h(px(220.0))
                    .border_1()
                    .border_color(rgb(0x3a4654))
                    .rounded_lg()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(rgb(0x5f7185))
                    .cursor_crosshair()
                    .on_mouse_move(cx.listener(Self::on_mouse_move))
                    .child("Move mouse here"),
            )
            .child(
                div()
                    .flex()
                    .gap_3()
                    .child(metric(tier, "detected tier"))
                    .child(metric(fmt(s.median_hz, 0), "median rate (Hz)"))
                    .child(metric(fmt(s.mean_hz, 0), "mean rate (Hz)")),
            )
            .child(
                div()
                    .flex()
                    .gap_3()
                    .child(metric(fmt(s.jitter_ms, 3), "jitter σ (ms)"))
                    .child(metric(fmt(s.p95_interval_ms, 2), "p95 interval (ms)"))
                    .child(metric(s.count.to_string(), "samples")),
            )
            .child(
                div()
                    .flex()
                    .gap_3()
                    .items_center()
                    .child(
                        Button::new("reset")
                            .label("Reset")
                            .on_click(cx.listener(|this, _, _, cx| this.reset(cx))),
                    )
                    .child(
                        Button::new("export")
                            .primary()
                            .label("Export CSV")
                            .on_click(cx.listener(|this, _, _, cx| this.export_csv(cx))),
                    )
                    .child(Label::new(self.status.clone())),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(0x9fb0c0))
                    .child("Note: the OS/window system may coalesce or throttle mouse-move events, so this is a lower-bound estimate of the true polling rate."),
            )
    }
}

fn main() {
    application()
        .with_assets(assets::Assets)
        .run(|cx| {
            init(cx);
            open_window(WindowOptions::default(), cx, |_, cx| {
                cx.new(|_| PollScope::new())
            })
            .detach_and_log_err(cx);
        });
}
