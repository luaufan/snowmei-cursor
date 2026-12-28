//! Native GPUI + gpuicn settings panel for Snowmei Cursor.
#[cfg(target_os = "linux")]
mod app {
    use gpui_kit::{
        AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, RenderImage,
        SharedString, Styled as _, Subscription, Window, WindowOptions, div, img, px, size,
    };
    use gpuicn::{
        app::{AppConfig, run},
        badge::{Badge, BadgeVariant},
        button::{Button, ButtonSize, ButtonVariant},
        checkbox::Checkbox,
        scroll_area::ScrollArea,
        select::{Select, SelectEvent, SelectItem, SelectState},
        separator::Separator,
        slider::{Slider, SliderEvent, SliderState, SliderValue},
        switch::Switch,
        theme::UiTheme,
    };
    use image::{Frame as ImageFrame, ImageBuffer, Rgba};
    use serde_json::{Value, json};
    use snowmei_app::{
        control,
        gl::{Frame, Renderer},
        playback::Player,
    };
    use snowmei_core::{
        audio::Sound,
        config::{Config, config_path},
        rig::{CLIPS, COATS, Clip, Coat},
        state::REST_POSITIONS,
    };
    use std::{
        io::ErrorKind,
        path::PathBuf,
        sync::Arc,
        time::{Duration, Instant},
    };

    const PREVIEW_PX: i32 = 256;

    pub fn launch() {
        run(
            AppConfig::new("Snowmei Cursor").window_options(WindowOptions {
                window_min_size: Some(size(px(760.), px(560.))),
                ..Default::default()
            }),
            SettingsView::new,
        );
    }

    struct OverlayStatus {
        running: bool,
        paused: bool,
        resting: bool,
        resting_mode: Option<String>,
        clip: String,
        output: String,
        global_input: bool,
    }

    impl OverlayStatus {
        fn poll() -> Self {
            match control::request("status") {
                Ok(v) if v["ok"] == true => Self {
                    running: true,
                    paused: v["paused"] == true,
                    resting: v["resting"] == true,
                    resting_mode: v["resting_mode"].as_str().map(str::to_string),
                    clip: v["clip"].as_str().unwrap_or("idle").to_string(),
                    output: v["output"].as_str().unwrap_or("default").to_string(),
                    global_input: v["global_input"] == true,
                },
                _ => Self {
                    running: false,
                    paused: false,
                    resting: false,
                    resting_mode: None,
                    clip: String::new(),
                    output: String::new(),
                    global_input: false,
                },
            }
        }
    }

    struct SettingsView {
        path: PathBuf,
        cfg: Config,
        player: Player,
        status: OverlayStatus,
        preview_clip: Clip,
        preview_time: f64,
        last_tick: Instant,
        last_status: Instant,
        renderer: Option<Renderer>,
        preview_image: Option<Arc<RenderImage>>,
        error: Option<String>,
        coat_select: Entity<SelectState>,
        anchor_select: Entity<SelectState>,
        follow_select: Entity<SelectState>,
        marker_select: Entity<SelectState>,
        marker_color_select: Entity<SelectState>,
        rest_corner_select: Entity<SelectState>,
        video_pos_select: Entity<SelectState>,
        size_slider: Entity<SliderState>,
        offset_x_slider: Entity<SliderState>,
        offset_y_slider: Entity<SliderState>,
        volume_slider: Entity<SliderState>,
        sleep_slider: Entity<SliderState>,
        video_idle_slider: Entity<SliderState>,
        _subs: Vec<Subscription>,
    }

    impl SettingsView {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            let path = config_path();
            let cfg = Config::load(&path);
            let mut renderer = Renderer::new(PREVIEW_PX).ok();
            let preview_image = renderer
                .as_mut()
                .and_then(|r| Self::render_frame(r, &cfg, Clip::Idle, 0.0));

            let mut subs = Vec::new();
            let coat_select = make_select(
                COATS
                    .iter()
                    .map(|c| SelectItem::new(c.id, format!("{} ({})", c.label, c.subtitle))),
                &cfg.coat,
                "coat",
                false,
                window,
                cx,
                &mut subs,
            );
            let anchor_select = make_select(
                [
                    SelectItem::new("paw", "Paw tip at cursor"),
                    SelectItem::new("beside", "Beside cursor"),
                ],
                &cfg.anchor,
                "anchor",
                false,
                window,
                cx,
                &mut subs,
            );
            let follow_select = make_select(
                [
                    SelectItem::new("instant", "Instant follow"),
                    SelectItem::new("snappy", "Snappy"),
                    SelectItem::new("relaxed", "Relaxed"),
                ],
                &cfg.follow_mode,
                "follow_mode",
                false,
                window,
                cx,
                &mut subs,
            );
            let marker_select = make_select(
                [
                    SelectItem::new("paw", "Paw print"),
                    SelectItem::new("dot", "Dot"),
                    SelectItem::new("ring", "Ring"),
                    SelectItem::new("none", "Off"),
                ],
                &cfg.click_marker,
                "click_marker",
                false,
                window,
                cx,
                &mut subs,
            );
            let marker_color_select = make_select(
                [
                    SelectItem::new("#e9b53a", "Amber"),
                    SelectItem::new("#7ea2bf", "Ice"),
                    SelectItem::new("#18181b", "Charcoal"),
                    SelectItem::new("#e06c7f", "Rose"),
                ],
                &cfg.marker_color,
                "marker_color",
                false,
                window,
                cx,
                &mut subs,
            );
            let rest_corner_select = make_select(
                REST_POSITIONS
                    .into_iter()
                    .map(|(id, label)| SelectItem::new(id, label)),
                &cfg.rest_corner,
                "rest_corner",
                false,
                window,
                cx,
                &mut subs,
            );
            let video_pos_select = make_select(
                REST_POSITIONS
                    .into_iter()
                    .map(|(id, label)| SelectItem::new(id, label)),
                &cfg.video_rest_position,
                "video_rest_position",
                false,
                window,
                cx,
                &mut subs,
            );

            let size_slider = make_slider(48., 180., 2., cfg.size as f32, "size", 1.0, cx, &mut subs);
            let offset_x_slider = make_slider(
                -140.,
                140.,
                2.,
                cfg.offset_x as f32,
                "offset_x",
                1.0,
                cx,
                &mut subs,
            );
            let offset_y_slider = make_slider(
                -140.,
                140.,
                2.,
                cfg.offset_y as f32,
                "offset_y",
                1.0,
                cx,
                &mut subs,
            );
            let volume_slider = make_slider(
                0.,
                100.,
                5.,
                (cfg.sound_volume * 100.0) as f32,
                "sound_volume",
                0.01,
                cx,
                &mut subs,
            );
            let sleep_slider = make_slider(
                6.,
                120.,
                2.,
                cfg.idle_sleep_sec as f32,
                "idle_sleep_sec",
                1.0,
                cx,
                &mut subs,
            );
            let video_idle_slider = make_slider(
                0.5,
                15.,
                0.5,
                cfg.video_idle_sec as f32,
                "video_idle_sec",
                1.0,
                cx,
                &mut subs,
            );

            // Animate the live 3D preview and poll overlay status smoothly.
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor()
                        .timer(Duration::from_millis(33))
                        .await;
                    let keep_going = this
                        .update(cx, |view, cx| {
                            view.on_tick(cx);
                        })
                        .is_ok();
                    if !keep_going {
                        break;
                    }
                }
            })
            .detach();

            let now = Instant::now();
            Self {
                path,
                cfg,
                player: Player::default(),
                status: OverlayStatus::poll(),
                preview_clip: Clip::Idle,
                preview_time: 0.0,
                last_tick: now,
                last_status: now,
                renderer,
                preview_image,
                error: None,
                coat_select,
                anchor_select,
                follow_select,
                marker_select,
                marker_color_select,
                rest_corner_select,
                video_pos_select,
                size_slider,
                offset_x_slider,
                offset_y_slider,
                volume_slider,
                sleep_slider,
                video_idle_slider,
                _subs: subs,
            }
        }

        fn active_coat(cfg: &Config) -> &'static Coat {
            COATS
                .iter()
                .find(|c| c.id == cfg.coat)
                .unwrap_or(&COATS[0])
        }

        fn render_frame(
            renderer: &mut Renderer,
            cfg: &Config,
            clip: Clip,
            time: f64,
        ) -> Option<Arc<RenderImage>> {
            let mut pose = clip.pose(time);
            if clip.is_swat() {
                snowmei_core::rig::apply_swat_target(&mut pose, clip, time, None, None);
            }
            let frame = Frame {
                pose: &pose,
                clip,
                time,
                yaw: -0.45,
                coat: Self::active_coat(cfg),
                lit: cfg.mode != "flat",
                sticker: cfg.sticker,
            };
            renderer.render(&frame).ok()?;
            let bytes = renderer.bgra_pixels();
            let buf: ImageBuffer<Rgba<u8>, Vec<u8>> =
                ImageBuffer::from_raw(PREVIEW_PX as u32, PREVIEW_PX as u32, bytes)?;
            Some(Arc::new(RenderImage::new(vec![ImageFrame::new(buf)])))
        }

        fn on_tick(&mut self, cx: &mut Context<Self>) {
            let now = Instant::now();
            let dt = now.duration_since(self.last_tick).as_secs_f64().min(0.1);
            self.last_tick = now;
            let def = self.preview_clip.def();
            self.preview_time += dt;
            if def.looping {
                self.preview_time %= def.duration;
            } else if self.preview_time >= def.duration {
                self.preview_clip = def.next;
                self.preview_time = 0.0;
            }
            if let Some(renderer) = &mut self.renderer {
                if let Some(img) =
                    Self::render_frame(renderer, &self.cfg, self.preview_clip, self.preview_time)
                {
                    self.preview_image = Some(img);
                }
            }
            if now.duration_since(self.last_status) >= Duration::from_millis(600) {
                self.last_status = now;
                self.status = OverlayStatus::poll();
            }
            self.player.reap();
            cx.notify();
        }

        fn set_value(&mut self, key: &str, value: Value, moves: bool, cx: &mut Context<Self>) {
            let mut obj = match serde_json::to_value(Config::load(&self.path)) {
                Ok(v) => v,
                Err(err) => {
                    self.error = Some(err.to_string());
                    cx.notify();
                    return;
                }
            };
            if moves {
                obj["moves"][key] = value;
            } else {
                obj[key] = value;
            }
            match serde_json::from_value::<Config>(obj).and_then(|cfg| {
                cfg.save(&self.path).map_err(serde::ser::Error::custom)?;
                Ok(cfg)
            }) {
                Ok(cfg) => {
                    self.cfg = cfg;
                    self.error = None;
                }
                Err(err) => self.error = Some(err.to_string()),
            }
            cx.notify();
        }

        fn start_overlay(&mut self, cx: &mut Context<Self>) {
            match control::request("status") {
                Ok(v) if v["ok"] == true => {
                    self.status = OverlayStatus::poll();
                    cx.notify();
                    return;
                }
                Err(e) if !matches!(e.kind(), ErrorKind::NotFound | ErrorKind::ConnectionRefused) => {
                    self.error = Some(e.to_string());
                    cx.notify();
                    return;
                }
                _ => {}
            }
            let exe = std::env::current_exe()
                .map(|p| p.with_file_name("snowmei-cursor"))
                .unwrap_or_else(|_| PathBuf::from("snowmei-cursor"));
            match control::start(&exe, &[]) {
                Ok(_) => self.error = None,
                Err(err) => self.error = Some(err.to_string()),
            }
            self.status = OverlayStatus::poll();
            cx.notify();
        }

        fn toggle_pause(&mut self, cx: &mut Context<Self>) {
            let cmd = if self.status.paused { "resume" } else { "pause" };
            let _ = control::request(cmd);
            self.status = OverlayStatus::poll();
            self.cfg = Config::load(&self.path);
            cx.notify();
        }

        fn stop_overlay(&mut self, cx: &mut Context<Self>) {
            control::stop();
            self.status = OverlayStatus::poll();
            cx.notify();
        }

        fn trigger_clip(&mut self, clip: Clip, cx: &mut Context<Self>) {
            self.preview_clip = clip;
            self.preview_time = 0.0;
            let _ = control::request(&format!("trigger {}", clip.id()));
            self.status = OverlayStatus::poll();
            cx.notify();
        }

        fn reset_defaults(&mut self, window: &mut Window, cx: &mut Context<Self>) {
            let defaults = Config::default();
            if let Err(err) = defaults.save(&self.path) {
                self.error = Some(err.to_string());
                cx.notify();
                return;
            }
            self.cfg = defaults.clone();
            self.error = None;
            for (select, val) in [
                (&self.coat_select, &defaults.coat),
                (&self.anchor_select, &defaults.anchor),
                (&self.follow_select, &defaults.follow_mode),
                (&self.marker_select, &defaults.click_marker),
                (&self.marker_color_select, &defaults.marker_color),
                (&self.rest_corner_select, &defaults.rest_corner),
                (&self.video_pos_select, &defaults.video_rest_position),
            ] {
                let value = val.clone();
                select.update(cx, |s, cx| s.set_value(Some(value.into()), window, cx));
            }
            for (slider, val) in [
                (&self.size_slider, defaults.size as f32),
                (&self.offset_x_slider, defaults.offset_x as f32),
                (&self.offset_y_slider, defaults.offset_y as f32),
                (&self.volume_slider, (defaults.sound_volume * 100.0) as f32),
                (&self.sleep_slider, defaults.idle_sleep_sec as f32),
                (&self.video_idle_slider, defaults.video_idle_sec as f32),
            ] {
                slider.update(cx, |s, cx| s.set_value(SliderValue::Single(val), window, cx));
            }
            cx.notify();
        }

        fn play_sound(&mut self, sound: Sound) {
            let mut test_cfg = self.cfg.clone();
            test_cfg.sound_enabled = true;
            self.player.play(sound, &test_cfg);
        }
    }

    fn make_select(
        items: impl IntoIterator<Item = SelectItem>,
        current: &str,
        key: &'static str,
        moves: bool,
        window: &mut Window,
        cx: &mut Context<SettingsView>,
        subs: &mut Vec<Subscription>,
    ) -> Entity<SelectState> {
        let initial = current.to_string();
        let state = cx.new(|cx| {
            let mut s = SelectState::new(items, window, cx);
            s.set_value(Some(initial.into()), window, cx);
            s
        });
        subs.push(cx.subscribe(&state, move |view, _, event: &SelectEvent, cx| {
            let SelectEvent::Change(Some(val)) = event else {
                return;
            };
            view.set_value(key, json!(val.as_ref()), moves, cx);
        }));
        state
    }

    fn make_slider(
        min: f32,
        max: f32,
        step: f32,
        value: f32,
        key: &'static str,
        factor: f64,
        cx: &mut Context<SettingsView>,
        subs: &mut Vec<Subscription>,
    ) -> Entity<SliderState> {
        let state = cx.new(|_| {
            SliderState::new()
                .min(min)
                .max(max)
                .step(step)
                .default_value(value.clamp(min, max))
        });
        subs.push(cx.subscribe(&state, move |view, _, event: &SliderEvent, cx| {
            let SliderEvent::Change(val) = event else {
                return;
            };
            let raw = match val {
                SliderValue::Single(v) => *v,
                SliderValue::Range(_, v) => *v,
            };
            view.set_value(key, json!(f64::from(raw) * factor), false, cx);
        }));
        state
    }

    fn section_title(text: &'static str, theme: &UiTheme) -> impl IntoElement {
        div()
            .text_sm()
            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
            .text_color(theme.colors.foreground)
            .child(text)
    }

    fn field_label(text: impl Into<SharedString>, theme: &UiTheme) -> impl IntoElement {
        div()
            .text_xs()
            .text_color(theme.colors.muted_foreground)
            .child(text.into())
    }

    fn slider_row(
        label: &'static str,
        value_text: String,
        slider: &Entity<SliderState>,
        theme: &UiTheme,
    ) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(field_label(label, theme))
                    .child(
                        div()
                            .text_xs()
                            .font_family(theme.fonts.mono.clone())
                            .text_color(theme.colors.foreground)
                            .child(value_text),
                    ),
            )
            .child(Slider::new(slider).aria_label(label))
    }

    fn switch_row(
        id: &'static str,
        label: &'static str,
        checked: bool,
        key: &'static str,
        is_mode: bool,
        theme: &UiTheme,
        cx: &mut Context<SettingsView>,
    ) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .child(
                div()
                    .text_sm()
                    .text_color(theme.colors.foreground)
                    .child(label),
            )
            .child(
                Switch::new(id)
                    .checked(checked)
                    .aria_label(label)
                    .on_change(cx.listener(move |this, val: &bool, _, cx| {
                        let v = if is_mode {
                            json!(if *val { "flat" } else { "lit" })
                        } else {
                            json!(*val)
                        };
                        this.set_value(key, v, false, cx);
                    })),
            )
    }

    impl Render for SettingsView {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = UiTheme::read(cx).clone();
            let (status_label, status_variant) = if !self.status.running {
                ("Stopped".to_string(), BadgeVariant::Secondary)
            } else if self.status.paused {
                (
                    format!("Paused · {}", self.status.output),
                    BadgeVariant::Outline,
                )
            } else if self.status.resting {
                let kind = match self.status.resting_mode.as_deref() {
                    Some("video") => "Video rest",
                    Some("lock") => "Lock rest",
                    _ => "Resting",
                };
                (
                    format!("{kind} · {}", self.status.output),
                    BadgeVariant::Secondary,
                )
            } else {
                let input = if self.status.global_input {
                    "global input"
                } else {
                    "motion only"
                };
                (
                    format!("{} · {} · {input}", self.status.clip, self.status.output),
                    BadgeVariant::Default,
                )
            };

            let preview_card = div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .rounded(theme.radius.lg)
                .border_1()
                .border_color(theme.colors.border)
                .bg(theme.colors.card)
                .p(px(16.))
                .gap(px(10.))
                .child(match &self.preview_image {
                    Some(image) => div()
                        .w(px(230.))
                        .h(px(230.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(img(image.clone()).w(px(230.)).h(px(230.)))
                        .into_any_element(),
                    None => div()
                        .w(px(230.))
                        .h(px(230.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_sm()
                        .text_color(theme.colors.muted_foreground)
                        .child("GL preview unavailable")
                        .into_any_element(),
                })
                .child(
                    div()
                        .text_xs()
                        .font_family(theme.fonts.mono.clone())
                        .text_color(theme.colors.muted_foreground)
                        .child(format!(
                            "{} · {}",
                            Self::active_coat(&self.cfg).label,
                            self.preview_clip.def().label
                        )),
                );

            let triggers = CLIPS.into_iter().fold(
                div().flex().flex_wrap().gap(px(6.)),
                |container, clip| {
                    let def = clip.def();
                    let active = self.preview_clip == clip;
                    container.child(
                        Button::new(SharedString::from(format!("trigger.{}", def.id)))
                            .size(ButtonSize::Sm)
                            .variant(if active {
                                ButtonVariant::Default
                            } else {
                                ButtonVariant::Outline
                            })
                            .label(def.label)
                            .aria_label(format!("Trigger {}", def.label))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.trigger_clip(clip, cx);
                            })),
                    )
                },
            );

            let left_col = div()
                .w(px(300.))
                .flex_shrink_0()
                .flex()
                .flex_col()
                .gap(px(14.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_lg()
                                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                .text_color(theme.colors.foreground)
                                .child("Snowmei Cursor"),
                        )
                        .child(Badge::new(status_label).variant(status_variant)),
                )
                .child(preview_card)
                .child(
                    div()
                        .flex()
                        .gap(px(8.))
                        .child(
                            Button::new("overlay.start")
                                .variant(ButtonVariant::Default)
                                .size(ButtonSize::Sm)
                                .label("Start")
                                .aria_label("Start overlay")
                                .on_click(cx.listener(|this, _, _, cx| this.start_overlay(cx))),
                        )
                        .child(
                            Button::new("overlay.pause")
                                .variant(ButtonVariant::Secondary)
                                .size(ButtonSize::Sm)
                                .label(if self.status.paused { "Resume" } else { "Pause" })
                                .aria_label("Pause or resume overlay")
                                .on_click(cx.listener(|this, _, _, cx| this.toggle_pause(cx))),
                        )
                        .child(
                            Button::new("overlay.stop")
                                .variant(ButtonVariant::Destructive)
                                .size(ButtonSize::Sm)
                                .label("Stop")
                                .aria_label("Stop overlay")
                                .on_click(cx.listener(|this, _, _, cx| this.stop_overlay(cx))),
                        ),
                )
                .child(Separator::new("left.sep"))
                .child(section_title("Animations", &theme))
                .child(triggers)
                .child(
                    div()
                        .rounded(theme.radius.md)
                        .border_1()
                        .border_color(theme.colors.border)
                        .bg(theme.colors.muted)
                        .p(px(10.))
                        .text_xs()
                        .font_family(theme.fonts.mono.clone())
                        .text_color(theme.colors.muted_foreground)
                        .child("Mod+Alt+C = snowmei-cursor-ctl toggle"),
                );

            let moves_grid = [
                ("walk_run", "Walk & run", self.cfg.moves.walk_run),
                ("click_swat", "Click swat", self.cfg.moves.click_swat),
                ("drag_hold", "Drag hold-on", self.cfg.moves.drag_hold),
                ("scroll_roll", "Scroll roll", self.cfg.moves.scroll_roll),
                ("shake_tumble", "Shake tumble", self.cfg.moves.shake_tumble),
                ("idle_sleep", "Idle sleep (Zzz)", self.cfg.moves.idle_sleep),
                (
                    "idle_flourish",
                    "Idle flourishes",
                    self.cfg.moves.idle_flourish,
                ),
            ]
            .into_iter()
            .fold(div().flex().flex_wrap().gap(px(12.)), |g, (key, label, on)| {
                g.child(
                    div()
                        .w(px(195.))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            Checkbox::new(SharedString::from(format!("move.{key}")))
                                .checked(on)
                                .aria_label(label)
                                .on_change(cx.listener(move |this, val: &bool, _, cx| {
                                    this.set_value(key, json!(*val), true, cx);
                                })),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(theme.colors.foreground)
                                .child(label),
                        ),
                )
            });

            let right_content = div()
                .flex()
                .flex_col()
                .gap(px(18.))
                .pr(px(12.))
                .pb(px(16.))
                .children(self.error.clone().map(|err| {
                    div()
                        .rounded(theme.radius.md)
                        .border_1()
                        .border_color(theme.colors.destructive)
                        .p(px(10.))
                        .text_xs()
                        .text_color(theme.colors.destructive)
                        .child(err)
                }))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .child(section_title("Coat & Character", &theme))
                        .child(Select::new(&self.coat_select).aria_label("Coat")),
                )
                .child(Separator::new("sep.coat"))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(12.))
                        .child(section_title("Appearance, Alignment & Speed", &theme))
                        .child(
                            div()
                                .flex()
                                .gap(px(10.))
                                .child(
                                    div()
                                        .flex_1()
                                        .flex()
                                        .flex_col()
                                        .gap(px(6.))
                                        .child(field_label("Anchor", &theme))
                                        .child(
                                            Select::new(&self.anchor_select).aria_label("Anchor"),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .flex()
                                        .flex_col()
                                        .gap(px(6.))
                                        .child(field_label("Follow speed", &theme))
                                        .child(
                                            Select::new(&self.follow_select)
                                                .aria_label("Follow speed"),
                                        ),
                                ),
                        )
                        .child(slider_row(
                            "Size (px)",
                            format!("{:.0} px", self.cfg.size),
                            &self.size_slider,
                            &theme,
                        ))
                        .child(slider_row(
                            "Offset X",
                            format!("{:.0} px", self.cfg.offset_x),
                            &self.offset_x_slider,
                            &theme,
                        ))
                        .child(slider_row(
                            "Offset Y",
                            format!("{:.0} px", self.cfg.offset_y),
                            &self.offset_y_slider,
                            &theme,
                        ))
                        .child(switch_row(
                            "flag.mode",
                            "Flat shading",
                            self.cfg.mode == "flat",
                            "mode",
                            true,
                            &theme,
                            cx,
                        ))
                        .child(switch_row(
                            "flag.sticker",
                            "Sticker outline",
                            self.cfg.sticker,
                            "sticker",
                            false,
                            &theme,
                            cx,
                        ))
                        .child(switch_row(
                            "flag.bones",
                            "Show bones",
                            self.cfg.show_bones,
                            "show_bones",
                            false,
                            &theme,
                            cx,
                        )),
                )
                .child(Separator::new("sep.markers"))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .child(section_title("Click Pointer Clarity", &theme))
                        .child(
                            div()
                                .flex()
                                .gap(px(10.))
                                .child(
                                    div()
                                        .flex_1()
                                        .flex()
                                        .flex_col()
                                        .gap(px(6.))
                                        .child(field_label("Marker style", &theme))
                                        .child(
                                            Select::new(&self.marker_select)
                                                .aria_label("Marker style"),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .flex()
                                        .flex_col()
                                        .gap(px(6.))
                                        .child(field_label("Marker color", &theme))
                                        .child(
                                            Select::new(&self.marker_color_select)
                                                .aria_label("Marker color"),
                                        ),
                                ),
                        ),
                )
                .child(Separator::new("sep.sound"))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .child(section_title("Sounds", &theme))
                        .child(switch_row(
                            "flag.sound",
                            "Enable sounds",
                            self.cfg.sound_enabled,
                            "sound_enabled",
                            false,
                            &theme,
                            cx,
                        ))
                        .child(
                            div()
                                .flex()
                                .gap(px(8.))
                                .child(
                                    Button::new("sound.meow")
                                        .size(ButtonSize::Sm)
                                        .variant(ButtonVariant::Outline)
                                        .label("Test meow")
                                        .aria_label("Test meow sound")
                                        .on_click(
                                            cx.listener(|this, _, _, _| {
                                                this.play_sound(Sound::Meow)
                                            }),
                                        ),
                                )
                                .child(
                                    Button::new("sound.purr")
                                        .size(ButtonSize::Sm)
                                        .variant(ButtonVariant::Outline)
                                        .label("Test purr")
                                        .aria_label("Test purr sound")
                                        .on_click(
                                            cx.listener(|this, _, _, _| {
                                                this.play_sound(Sound::Purr)
                                            }),
                                        ),
                                ),
                        )
                        .child(slider_row(
                            "Volume",
                            format!("{:.0}%", self.cfg.sound_volume * 100.0),
                            &self.volume_slider,
                            &theme,
                        )),
                )
                .child(Separator::new("sep.moves"))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .child(section_title("Enabled Moves", &theme))
                        .child(moves_grid),
                )
                .child(Separator::new("sep.lock"))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(12.))
                        .child(section_title("Idle, Game Lock & Video", &theme))
                        .child(slider_row(
                            "Sleep after (s)",
                            format!("{:.0} s", self.cfg.idle_sleep_sec),
                            &self.sleep_slider,
                            &theme,
                        ))
                        .child(switch_row(
                            "flag.rest_on_lock",
                            "Rest on game cursor lock",
                            self.cfg.rest_on_lock,
                            "rest_on_lock",
                            false,
                            &theme,
                            cx,
                        ))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(6.))
                                .child(field_label("Cursor lock resting spot", &theme))
                                .child(
                                    Select::new(&self.rest_corner_select)
                                        .aria_label("Cursor lock resting spot"),
                                ),
                        )
                        .child(Separator::new("sep.video"))
                        .child(switch_row(
                            "flag.rest_on_video",
                            "Rest during fullscreen video",
                            self.cfg.rest_on_video,
                            "rest_on_video",
                            false,
                            &theme,
                            cx,
                        ))
                        .child(slider_row(
                            "Video idle delay (s)",
                            format!("{:.1} s", self.cfg.video_idle_sec),
                            &self.video_idle_slider,
                            &theme,
                        ))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(6.))
                                .child(field_label("Video resting spot", &theme))
                                .child(
                                    Select::new(&self.video_pos_select)
                                        .aria_label("Video resting spot"),
                                ),
                        ),
                )
                .child(Separator::new("sep.reset"))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(10.))
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child("Restore all Snowmei settings to factory defaults."),
                        )
                        .child(
                            Button::new("settings.reset")
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Outline)
                                .label("Reset to defaults")
                                .aria_label("Reset all settings to defaults")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.reset_defaults(window, cx);
                                })),
                        ),
                );

            div()
                .size_full()
                .min_h_0()
                .overflow_hidden()
                .flex()
                .gap(px(20.))
                .p(px(20.))
                .bg(theme.colors.background)
                .text_color(theme.colors.foreground)
                .font_family(theme.fonts.body.clone())
                .child(
                    div().w(px(312.)).h_full().min_h_0().flex_shrink_0().child(
                        ScrollArea::new("left.scroll")
                            .size_full()
                            .aria_label("Preview and animations")
                            .child(left_col.pr(px(12.)).pb(px(16.))),
                    ),
                )
                .child(Separator::new("sep.cols").vertical())
                .child(
                    div().flex_1().h_full().min_h_0().min_w_0().child(
                        ScrollArea::new("settings.scroll")
                            .size_full()
                            .aria_label("Snowmei settings")
                            .child(right_content),
                    ),
                )
        }
    }
}

#[cfg(target_os = "linux")]
fn main() {
    app::launch();
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("snowmei-settings requires Linux");
}
