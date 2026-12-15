#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use gpui::{prelude::*, *};

const SETS: [(&str, &str); 4] = [
    ("a-z", "abcdefghijklmnopqrstuvwxyz"),
    ("A-Z", "ABCDEFGHIJKLMNOPQRSTUVWXYZ"),
    ("0-9", "0123456789"),
    ("Symbols", "()[]{}.,:;\"'-/\\_|!*+<=>?#$%&@^`~"),
];
const LOOK_ALIKE: &str = "lBGIO0168|";

struct App {
    length: usize,
    enabled: [bool; 4],
    skip_alike: bool,
    password: String,
    copied: bool,
}

/// Uniform index in 0..n, using the OS random generator (rejection sampling).
fn random_below(n: u32) -> u32 {
    let limit = u32::MAX - u32::MAX % n;
    loop {
        let x = getrandom::u32().expect("OS random generator failed");
        if x < limit {
            return x % n;
        }
    }
}

impl App {
    fn pool(&self) -> Vec<char> {
        SETS.iter()
            .zip(self.enabled)
            .filter(|(_, on)| *on)
            .flat_map(|((_, chars), _)| chars.chars())
            .filter(|c| !(self.skip_alike && LOOK_ALIKE.contains(*c)))
            .collect()
    }

    fn generate(&mut self) {
        let pool = self.pool();
        self.copied = false;
        self.password = if pool.is_empty() {
            String::new()
        } else {
            (0..self.length)
                .map(|_| pool[random_below(pool.len() as u32) as usize])
                .collect()
        };
    }
}

fn button(id: impl Into<ElementId>, label: impl Into<SharedString>, active: bool) -> Stateful<Div> {
    div()
        .id(id)
        .px_3()
        .py_1()
        .rounded_md()
        .cursor_pointer()
        .border_1()
        .border_color(rgb(0x3a4655))
        .bg(rgb(if active { 0x2563a8 } else { 0x222a35 }))
        .hover(|s| s.border_color(rgb(0x7fb4f0)))
        .child(label.into())
}

impl Render for App {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Exact entropy of a uniformly random password.
        let pool = self.pool().len();
        let bits = if pool == 0 {
            0.0
        } else {
            self.length as f64 * (pool as f64).log2()
        };
        // What the zxcvbn crate estimates from the text alone.
        let guessed = zxcvbn::zxcvbn(&self.password, &[]).guesses_log10() * 10f64.log2();
        let (quality, color) = match bits {
            b if b <= 0.0 => ("-", 0x6b7788),
            b if b < 40.0 => ("Poor", 0xe0524d),
            b if b < 75.0 => ("Weak", 0xe8963a),
            b if b < 100.0 => ("Good", 0xc3c243),
            _ => ("Excellent", 0x3fb97a),
        };

        let toggles = SETS.iter().enumerate().map(|(i, (label, _))| {
            button(("set", i), *label, self.enabled[i]).on_click(cx.listener(move |this, _, _, cx| {
                this.enabled[i] = !this.enabled[i];
                this.generate();
                cx.notify();
            }))
        });
        let steps = [-5isize, -1, 1, 5].into_iter().enumerate().map(|(i, step)| {
            button(("len", i), format!("{step:+}"), false).on_click(cx.listener(move |this, _, _, cx| {
                this.length = this.length.saturating_add_signed(step).clamp(4, 64);
                this.generate();
                cx.notify();
            }))
        });

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_6()
            .bg(rgb(0x151a21))
            .text_color(rgb(0xe4e9f0))
            .child(div().text_xl().child("Password generator"))
            .child(
                div()
                    .min_h(px(84.))
                    .p_3()
                    .rounded_md()
                    .bg(rgb(0x0e1217))
                    .text_xl()
                    .flex()
                    .flex_wrap()
                    .content_start()
                    .children(self.password.chars().map(|c| {
                        let color = if c.is_ascii_digit() {
                            0x86b4ff
                        } else if c.is_ascii_alphabetic() {
                            0xe4e9f0
                        } else {
                            0xffab76
                        };
                        div().text_color(rgb(color)).child(c.to_string())
                    })),
            )
            .child(
                div().h(px(10.)).w_full().rounded_sm().bg(rgb(0x2a3340)).child(
                    div()
                        .h_full()
                        .rounded_sm()
                        .w(relative((bits / 200.0).min(1.0) as f32))
                        .bg(rgb(color)),
                ),
            )
            .child(format!("Entropy: {bits:.2} bits   Quality: {quality}"))
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(0x93a1b3))
                    .child(format!("zxcvbn crate estimate: {guessed:.2} bits")),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(format!("Length: {}", self.length))
                    .children(steps),
            )
            .child(div().flex().flex_wrap().gap_2().children(toggles))
            .child(
                div().flex().child(
                    button("alike", "Exclude look-alike characters", self.skip_alike).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.skip_alike = !this.skip_alike;
                            this.generate();
                            cx.notify();
                        }),
                    ),
                ),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(button("new", "Generate", true).on_click(cx.listener(|this, _, _, cx| {
                        this.generate();
                        cx.notify();
                    })))
                    .child(
                        button("copy", if self.copied { "Copied" } else { "Copy" }, false).on_click(
                            cx.listener(|this, _, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(this.password.clone()));
                                this.copied = true;
                                cx.notify();
                            }),
                        ),
                    ),
            )
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut gpui::App| {
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, size(px(520.), px(520.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };
        let window = cx.open_window(options, |_, cx| {
            cx.new(|_| {
                let mut app = App {
                    length: 20,
                    enabled: [true; 4],
                    skip_alike: true,
                    password: String::new(),
                    copied: false,
                };
                app.generate();
                app
            })
        });
        cx.spawn(async move |cx| {
            if let Err(error) = window.await {
                eprintln!("failed to open window: {error}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
        cx.activate(true);
    });
}
