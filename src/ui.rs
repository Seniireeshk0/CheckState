use crate::{art::*, i18n, i18n::t as tr, model::*, report};
use egui::*;
use std::{
    sync::{
        mpsc::{Receiver, TryRecvError},
        Arc,
    },
    time::{Duration, Instant},
};

#[derive(Clone, Copy)]
pub(crate) struct Palette {
    pub(crate) bg: Color32,
    pub(crate) card: Color32,
    pub(crate) tone: Color32,
    pub(crate) hero: Color32,
    pub(crate) ink: Color32,
    pub(crate) sub: Color32,
    pub(crate) accent: Color32,
    pub(crate) on: Color32,
    pub(crate) status: [(Color32, Color32); 3],
}
impl Palette {
    pub(crate) fn new(dark: bool) -> Self {
        let [bg, card, tone, hero, ink, sub, accent, on, green, green_bg, amber, amber_bg, red, red_bg] =
            if dark {
                [
                    0x121117, 0x201f28, 0x312f40, 0x362d5b, 0xf4f0ff, 0xc3bfd2, 0xc9bcff, 0x321976,
                    0x85e3c1, 0x163e35, 0xffce86, 0x4a361f, 0xffb4b0, 0x59272c,
                ]
            } else {
                [
                    0xf5f4fa, 0xffffff, 0xece9f7, 0xe6e0ff, 0x211e32, 0x605c70, 0x5b40c6, 0xffffff,
                    0x10644c, 0xd9f6e9, 0x864907, 0xffecd0, 0xa61c31, 0xffdfe1,
                ]
            }
            .map(rgb);
        Self {
            bg,
            card,
            tone,
            hero,
            ink,
            sub,
            accent,
            on,
            status: [(green, green_bg), (amber, amber_bg), (red, red_bg)],
        }
    }
}
pub(crate) fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("strong".into()))
}
pub(crate) fn normal(size: f32) -> FontId {
    FontId::proportional(size)
}
pub fn fonts(ctx: &Context) {
    let mut f = FontDefinitions::default();
    for (name, bytes, kind) in [
        (
            "Noto",
            include_bytes!("../assets/NotoSans-Regular.ttf").as_slice(),
            FontFamily::Proportional,
        ),
        (
            "Noto SemiBold",
            include_bytes!("../assets/NotoSans-SemiBold.ttf").as_slice(),
            FontFamily::Name("strong".into()),
        ),
    ] {
        f.font_data
            .insert(name.into(), Arc::new(FontData::from_static(bytes)));
        let mut faces = f.families[&FontFamily::Proportional].clone();
        faces.insert(0, name.to_string());
        f.families.insert(kind, faces);
    }
    ctx.set_fonts(f);
}
fn spring(ctx: &Context, id: Id, on: bool) -> f32 {
    // Інтегратор затухаючої пружини. Зберігає швидкість при зміні напряму.
    let target = if on { 1. } else { 0. };
    let dt = ctx.input(|i| i.stable_dt.min(0.05)) / 5.;
    let (mut x, mut v) = ctx
        .data(|d| d.get_temp::<(f32, f32)>(id))
        .unwrap_or((target, 0.));
    for _ in 0..5 {
        v += ((target - x) * 470. - v * 33.) * dt;
        x += v * dt;
    }
    if (x - target).abs() < 0.001 && v.abs() < 0.01 {
        x = target;
        v = 0.;
    } else {
        ctx.request_repaint();
    }
    ctx.data_mut(|d| d.insert_temp(id, (x, v)));
    x
}
pub(crate) fn pill(
    ui: &mut Ui,
    r: Rect,
    i: usize,
    label: &str,
    enabled: bool,
    theme: Palette,
) -> bool {
    let id = Id::new(("action", i));
    let resp = ui
        .interact(
            r,
            id,
            if enabled {
                Sense::click()
            } else {
                Sense::hover()
            },
        )
        .on_hover_cursor(if enabled {
            CursorIcon::PointingHand
        } else {
            CursorIcon::Default
        });
    let hover = spring(
        ui.ctx(),
        id.with("hover"),
        enabled && (resp.hovered() || resp.has_focus()),
    );
    let down = spring(
        ui.ctx(),
        id.with("pressed"),
        resp.is_pointer_button_down_on(),
    );
    let (base, ink) = if !enabled {
        (theme.tone, theme.sub)
    } else if i == 6 {
        (theme.accent, theme.on)
    } else {
        (theme.card, theme.ink)
    };
    let p = ui.painter();
    let r = r.shrink(1.4 * down);
    p.rect_filled(
        r,
        (23. - 6. * hover - 6. * down) as u8,
        mix(base, ink, 0.08 * hover + 0.08 * down),
    );
    let x = if label.is_empty() {
        r.center().x
    } else {
        r.left() + 24.
    };
    icon(p, pos2(x, r.center().y), i, ink);
    p.text(
        pos2(r.left() + 43., r.center().y),
        Align2::LEFT_CENTER,
        label,
        bold(14.),
        ink,
    );
    if resp.has_focus() {
        p.rect_stroke(r.expand(2.), 20, (1.5, theme.accent), StrokeKind::Outside);
    }
    enabled && resp.clicked()
}
pub(crate) fn lang_pill(ui: &mut Ui, r: Rect, theme: Palette) -> bool {
    let id = Id::new("lang-toggle");
    let resp = ui
        .interact(r, id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(tr(
            "Мова: Українська (натисніть, щоб змінити)",
            "Язык: Русский (нажмите, чтобы сменить)",
            "Language: English (click to switch)",
        ));
    let hover = spring(ui.ctx(), id.with("hover"), resp.hovered() || resp.has_focus());
    let down = spring(ui.ctx(), id.with("pressed"), resp.is_pointer_button_down_on());
    let p = ui.painter();
    let rr = r.shrink(1.4 * down);
    p.rect_filled(
        rr,
        (22. - 6. * hover - 6. * down) as u8,
        mix(theme.card, theme.accent, 0.1 * hover + 0.1 * down),
    );
    p.text(
        rr.center(),
        Align2::CENTER_CENTER,
        i18n::lang().code(),
        bold(13.),
        theme.accent,
    );
    if resp.has_focus() {
        p.rect_stroke(rr.expand(2.), 20, (1.5, theme.accent), StrokeKind::Outside);
    }
    resp.clicked()
}
type Scan = Receiver<(usize, Card)>;
pub struct App {
    device: Device,
    #[cfg(windows)]
    menu: Option<crate::launcher::Menu>,
    dark: bool,
    cards: [Card; 6],
    done: [bool; 6],
    open: [bool; 6],
    manual: [bool; 4],
    scan: Option<Scan>,
    started: Instant,
    save_rx: Option<Receiver<Result<String, String>>>,
    message: Option<Result<String, String>>,
    show_license: bool,
}
impl App {
    pub fn new(ctx: &Context, rx: Scan) -> Self {
        fonts(ctx);
        Self {
            device: Device::default(),
            #[cfg(windows)]
            menu: None,
            dark: ctx.style().visuals.dark_mode,
            cards: Default::default(),
            done: [false; 6],
            open: [false; 6],
            manual: [false; 4],
            scan: Some(rx),
            started: Instant::now(),
            save_rx: None,
            message: None,
            show_license: false,
        }
    }
    fn poll(&mut self, ctx: &Context) {
        if let Some(rx) = &self.scan {
            let mut timeout = self.started.elapsed() > Duration::from_secs(25);
            loop {
                match rx.try_recv() {
                    Ok((i, c)) => {
                        self.cards[i] = c;
                        self.done[i] = true;
                    }
                    Err(TryRecvError::Disconnected) => {
                        timeout = true;
                        break;
                    }
                    Err(TryRecvError::Empty) => break,
                }
            }
            if timeout {
                for i in 0..6 {
                    if !self.done[i] {
                        self.cards[i] = Card::failed(tr(
                            "Windows не відповіла вчасно. Запустіть перевірку повторно.",
                            "Windows не ответила вовремя. Запустите проверку повторно.",
                            "Windows did not respond in time. Please run the check again.",
                        ));
                        self.done[i] = true;
                    }
                }
            }
            if self.done.iter().all(|d| *d) {
                self.scan = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(25));
            }
        }
        if let Some(rx) = &self.save_rx {
            match rx.try_recv() {
                Ok(msg) => {
                    self.message = Some(msg);
                    self.save_rx = None;
                }
                Err(TryRecvError::Disconnected) => {
                    self.message = Some(Err(tr(
                        "Збереження перервано.",
                        "Сохранение прервано.",
                        "Save interrupted.",
                    )
                    .into()));
                    self.save_rx = None;
                }
                Err(TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(80)),
            }
        }
    }
    fn save(&mut self) {
        let text = report::render(&self.cards, &self.manual, &self.device);
        let (tx, rx) = std::sync::mpsc::channel();
        self.message = None;
        let ok_prefix = tr("Звіт збережено", "Отчёт сохранён", "Report saved");
        let err_prefix = tr(
            "Не вдалося записати checkstate_report.txt поруч із програмою",
            "Не удалось записать checkstate_report.txt рядом с программой",
            "Could not write checkstate_report.txt next to the app",
        );
        let write_err = tr("Помилка запису", "Ошибка записи", "Write error");
        match std::thread::Builder::new().spawn(move || {
            let _ = tx.send(
                report::save(text)
                    .map(|p| format!("{ok_prefix} · {}", p.display()))
                    .map_err(|e| format!("{err_prefix} · {e}")),
            );
        }) {
            Ok(_) => self.save_rx = Some(rx),
            Err(e) => self.message = Some(Err(format!("{write_err} · {e}"))),
        }
    }
    fn header(&mut self, ui: &mut Ui, r: Rect, t: Palette) {
        let thin = r.width() < 735.;
        let c = r.left_top() + vec2(21., 23.);
        let p = ui.painter();
        brand_logo(
            p,
            c,
            22.,
            t.accent,
            t.on,
            if self.dark {
                rgb(0x10644c)
            } else {
                rgb(0x85e3c1)
            },
        );
        let area = Rect::from_min_size(
            r.min,
            vec2(if thin { r.width() } else { r.width() - 455. }, 46.),
        );
        #[cfg(windows)]
        let can_return = self.menu.as_ref().is_some_and(|m| !m.admin_scan);
        #[cfg(not(windows))]
        let can_return = false;
        fit(
            p,
            c + vec2(34., -10.),
            if can_return {
                tr("‹  Меню утиліт", "‹  Меню утилит", "‹  Tools menu")
            } else {
                tr("Розширена перевірка", "Расширенная проверка", "Extended check")
            },
            area.width() - 58.,
            19.,
            t.accent,
            true,
        );
        fit(
            p,
            c + vec2(34., 12.),
            &self.device.name,
            area.width() - 58.,
            13.,
            t.sub,
            false,
        );
        #[cfg(windows)]
        if can_return
            && ui
                .interact(area, Id::new("back"), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand)
                .clicked()
        {
            self.menu.as_mut().unwrap().page = crate::launcher::Page::Home;
        }
        let y = if thin { r.top() + 58. } else { r.top() + 1. };
        let x = if thin { r.left() } else { r.right() - 445. };
        let w = if thin {
            ((r.width() - 116.) * 0.5).min(160.)
        } else {
            160.
        };
        let rect = |a, b| Rect::from_min_size(pos2(x + a, y), vec2(b, 44.));
        if lang_pill(ui, rect(0., 48.), t) {
            i18n::set_lang(i18n::lang().next());
            #[cfg(windows)]
            if self.scan.is_none() {
                if let Some(menu) = self.menu.as_mut() {
                    menu.allow_retry();
                }
                self.scan = Some(crate::diagnostics::start(&self.device));
                self.started = Instant::now();
                self.done.fill(false);
                self.cards = Default::default();
                self.open.fill(false);
                self.message = None;
            }
        }
        if pill(
            ui,
            rect(56., 44.),
            if self.dark { 8 } else { 9 },
            "",
            true,
            t,
        ) {
            self.dark = !self.dark;
            ui.ctx().set_visuals(if self.dark {
                Visuals::dark()
            } else {
                Visuals::light()
            });
        }
        let enabled = self.scan.is_none() && self.save_rx.is_none();
        if pill(
            ui,
            rect(108., w),
            7,
            if w < 145. {
                tr("Повтор", "Повтор", "Retry")
            } else {
                tr("Пересканувати", "Пересканировать", "Rescan")
            },
            enabled,
            t,
        ) {
            #[cfg(windows)]
            {
                if let Some(menu) = self.menu.as_mut() {
                    menu.allow_retry();
                }
                self.scan = Some(crate::diagnostics::start(&self.device));
            }
            self.started = Instant::now();
            self.done.fill(false);
            self.cards = Default::default();
            self.open.fill(false);
            self.message = None;
        }
        if pill(
            ui,
            rect(116. + w, w),
            6,
            if w < 145. {
                tr("Звіт", "Отчёт", "Report")
            } else if self.save_rx.is_some() {
                tr("Збереження…", "Сохранение…", "Saving…")
            } else {
                tr("Зберегти звіт", "Сохранить отчёт", "Save report")
            },
            enabled,
            t,
        ) {
            self.save();
        }
    }
    fn hero(&self, ui: &mut Ui, r: Rect, t: Palette, v: &Verdict) {
        let p = ui.painter();
        p.rect_filled(r, 30, t.hero);
        let busy = self.scan.is_some();
        let time = ui.input(|i| i.time as f32);
        let small = r.width() < 545.;
        let center = pos2(r.left() + if small { 61. } else { 95. }, r.center().y);
        flower(
            p,
            center,
            if small { 50. } else { 73. },
            if !busy && v.level == Level::Bad {
                t.status[2].0
            } else {
                t.accent
            },
            if busy { time * 2. } else { 0. },
        );
        let done = self.done.iter().filter(|d| **d).count();
        p.text(
            center - vec2(0., 8.),
            Align2::CENTER_CENTER,
            if busy {
                done.to_string()
            } else {
                v.score.to_string()
            },
            bold(if small { 33. } else { 49. }),
            t.on,
        );
        p.text(
            center + vec2(0., if small { 21. } else { 32. }),
            Align2::CENTER_CENTER,
            if busy { "/ 6" } else { "/ 100" },
            bold(if small { 13. } else { 16. }),
            t.on,
        );
        let x = center.x + if small { 62. } else { 96. };
        let art = r.width() >= 842.;
        if art {
            tablet(p, pos2(r.right() - 143., center.y), t.accent);
        }
        let width = r.right() - x - if art { 274. } else { 16. };
        let label = if busy {
            tr("СКАНУВАННЯ", "СКАНИРОВАНИЕ", "SCANNING")
        } else if v.incomplete {
            tr("ПОПЕРЕДНЯ ОЦІНКА", "ПРЕДВАРИТЕЛЬНАЯ ОЦЕНКА", "PRELIMINARY SCORE")
        } else {
            tr("РЕЗУЛЬТАТ ПЕРЕВІРКИ", "РЕЗУЛЬТАТ ПРОВЕРКИ", "CHECK RESULT")
        };
        let title = if busy {
            tr("Перевіряємо пристрій", "Проверяем устройство", "Checking device")
        } else {
            v.title
        };
        let g = p.layout(
            title.into(),
            bold(if small {
                18.
            } else if width < 375. {
                22.
            } else {
                26.
            }),
            t.ink,
            width,
        );
        let top = center.y - g.size().y * 0.5 - 26.;
        p.text(
            pos2(x, top),
            Align2::LEFT_TOP,
            label,
            bold(if small { 10.5 } else { 12. }),
            t.accent,
        );
        let next = top + g.size().y + 31.;
        p.galley(pos2(x, top + 20.), g, t.ink);
        if busy {
            let progress =
                ui.ctx()
                    .animate_value_with_time(Id::new("wave"), (done as f32 + 0.35) / 6., 0.28);
            wave(
                p,
                Rect::from_min_size(pos2(x, next), vec2(width.min(344.), 16.)),
                progress,
                t.accent,
                mix(t.hero, t.accent, 0.33),
                time,
            );
        } else {
            let text = if v.incomplete {
                format!(
                    "{}  ·  {} — {}",
                    tr("Дані неповні", "Данные неполные", "Incomplete data"),
                    tr("Зауважень", "Замечаний", "Issues"),
                    v.count
                )
            } else if v.count == 0 {
                tr(
                    "Усі 6 перевірок пройдено",
                    "Все 6 проверок пройдены",
                    "All 6 checks passed",
                )
                .into()
            } else {
                format!(
                    "{} — {}  ·  {}",
                    tr("Зауважень", "Замечаний", "Issues"),
                    v.count,
                    tr("Перегляньте деталі", "Просмотрите детали", "Review details"),
                )
            };
            let g = p.layout(text, normal(if small { 12. } else { 14. }), t.sub, width);
            p.galley(pos2(x, next), g, t.sub);
        }
    }
    fn card(&mut self, ui: &mut Ui, r: Rect, i: usize, t: Palette) -> f32 {
        let id = Id::new(("card", i));
        let ready = self.done[i];
        let c = &self.cards[i];
        let resp = ui.interact(
            r,
            id,
            if ready {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        if ready && resp.clicked() {
            self.open[i] = !self.open[i];
        }
        if ready && resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let motion = spring(ui.ctx(), id.with("expand"), self.open[i]).max(0.);
        let hover = spring(
            ui.ctx(),
            id.with("over"),
            ready && (resp.hovered() || resp.has_focus()),
        );
        let p = ui.painter();
        let width = r.width();
        let tight = width < 407.;
        let (ink, bg) = t.status[c.level as usize];
        let mut lines = Vec::new();
        let mut h = 10.;
        if motion > 0. {
            for (rows, col, font) in [(&c.notes, ink, bold(14.)), (&c.details, t.sub, normal(14.))]
            {
                for s in rows {
                    let g = p.layout(s.clone(), font.clone(), col, width - 40.);
                    let dy = g.size().y + 7.;
                    lines.push((h, g, col));
                    h += dy;
                }
            }
        }
        let extra = (h + 9.) * motion;
        let area = Rect::from_min_max(r.min, r.max + vec2(0., extra));
        p.rect_filled(area, 20, mix(t.card, t.accent, 0.045 * hover));
        if resp.has_focus() {
            p.rect_stroke(area, 20, (1.5, t.accent), StrokeKind::Inside);
        }
        let at = |x, y| r.min + vec2(x, y);
        let offset = if tight { 16. } else { 72. };
        let ic = at(if tight { 29. } else { 37. }, if tight { 27. } else { 43. });
        p.circle_filled(ic, if tight { 18. } else { 23. }, t.tone);
        icon(p, ic, i, t.accent);
        let badge = if ready { c.level.name() } else { "…" };
        let g = p.layout_no_wrap(badge.into(), bold(12.), if ready { ink } else { t.sub });
        let bw = g.size().x + 21.;
        let b = Rect::from_center_size(at(width - 44. - bw / 2., 28.), vec2(bw, 25.));
        p.rect_filled(b, 13, if ready { bg } else { t.tone });
        p.galley(b.center() - g.size() * 0.5, g, ink);
        let axis = Vec2::angled(motion * std::f32::consts::PI);
        let a = at(width - 24., 28.);
        p.add(Shape::line(
            vec![
                a - axis * 5. + axis.rot90() * 2.,
                a - axis.rot90() * 3.,
                a + axis * 5. + axis.rot90() * 2.,
            ],
            (1.8, t.sub),
        ));
        let x = if tight { 53. } else { offset };
        fit(
            p,
            at(x, 28.),
            titles()[i],
            b.left() - r.left() - x - 4.,
            if tight { 14. } else { 16. },
            t.ink,
            true,
        );
        fit(
            p,
            at(offset, 58.),
            if ready {
                &c.summary
            } else {
                tr(
                    "Очікуємо відповідь Windows…",
                    "Ожидаем ответ Windows…",
                    "Waiting for Windows…",
                )
            },
            width - offset - 15.,
            14.,
            t.sub,
            false,
        );
        if extra > 0. {
            let p = p.with_clip_rect(area.intersect(p.clip_rect()));
            p.line_segment(
                [at(20., r.height()), at(width - 20., r.height())],
                (1., t.tone),
            );
            for (y, g, col) in lines {
                p.galley(at(20., r.height() + y), g, col);
            }
        }
        area.height()
    }
    fn manual(&mut self, ui: &mut Ui, r: Rect, t: Palette, cols: usize) {
        let p = ui.painter().clone();
        p.rect_filled(r, 22, t.card);
        let done = self.manual.iter().filter(|v| **v).count();
        p.text(
            r.min + vec2(20., 27.),
            Align2::LEFT_CENTER,
            tr("Перевірити руками", "Проверить вручную", "Manual checks"),
            bold(19.),
            t.ink,
        );
        p.text(
            r.right_top() + vec2(-20., 27.),
            Align2::RIGHT_CENTER,
            format!("{done} / 4"),
            bold(15.),
            t.accent,
        );
        let w = (r.width() - 32.) / cols as f32;
        for (i, label) in self.device.checks().iter().enumerate() {
            let id = Id::new(("manual", i));
            let a = r.min + vec2(16. + w * (i % cols) as f32, 49. + (i / cols) as f32 * 48.);
            let bounds = Rect::from_min_size(a, vec2(w, 47.));
            let resp = ui
                .interact(bounds, id, Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if resp.clicked() {
                self.manual[i] = !self.manual[i];
                self.message = None;
            }
            let active = spring(ui.ctx(), id.with("on"), self.manual[i]);
            if resp.hovered() || resp.has_focus() {
                p.rect_filled(bounds, 14, t.tone);
            }
            let c = a + vec2(15., 23.);
            let box_r = Rect::from_center_size(c, Vec2::splat(21.));
            p.rect_filled(box_r, 6, mix(t.card, t.accent, active));
            p.rect_stroke(
                box_r,
                6,
                (1.6, mix(t.sub, t.accent, active)),
                StrokeKind::Inside,
            );
            if self.manual[i] {
                icon(&p, c, 10, t.on);
            }
            let g = p.layout(label.to_string(), normal(14.), t.ink, w - 47.);
            p.galley(a + vec2(36., 23. - g.size().y / 2.), g, t.ink);
        }
    }
    fn body(&mut self, ui: &mut Ui, t: Palette) {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        let margin = if ui.available_width() < 610. {
            14.
        } else {
            28.
        };
        let w = (ui.available_width() - margin * 2.).clamp(304., 1110.);
        let left = ui.next_widget_position().x + (ui.available_width() - w) * 0.5;
        let row = |ui: &mut Ui, h| {
            let (_, r) = ui.allocate_space(vec2(1., h));
            Rect::from_min_size(pos2(left, r.top()), vec2(w, h))
        };
        ui.add_space(21.);
        let r = row(ui, if w < 735. { 104. } else { 47. });
        self.header(ui, r, t);
        ui.add_space(20.);
        if let Some(msg) = &self.message {
            let (text, n) = match msg {
                Ok(s) => (s, 0),
                Err(e) => (e, 2),
            };
            let (fg, bg) = t.status[n];
            let g = ui.painter().layout(text.clone(), normal(14.), fg, w - 68.);
            let r = row(ui, g.size().y + 24.);
            let p = ui.painter();
            p.rect_filled(r, 14, bg);
            p.galley(r.min + vec2(16., 12.), g, fg);
            icon(p, r.right_center() - vec2(22., 0.), 12, fg);
            if ui.interact(r, Id::new("dismiss"), Sense::click()).clicked() {
                self.message = None;
            }
            ui.add_space(12.);
        }
        let v = evaluate(&self.cards);
        if v.blocked {
            let g = ui
                .painter()
                .layout(alert().into(), bold(18.), Color32::WHITE, w - 40.);
            let r = row(ui, g.size().y + 24.);
            let p = ui.painter();
            p.rect_filled(r, 18, rgb(0xb4102b));
            p.galley(r.center() - g.size() * 0.5, g, Color32::WHITE);
            ui.add_space(12.);
        }
        let r = row(ui, if w < 400. { 195. } else { 176. });
        self.hero(ui, r, t, &v);
        let r = row(ui, 60.);
        ui.painter().text(
            r.left_center() + vec2(2., 2.),
            Align2::LEFT_CENTER,
            tr("Діагностика", "Диагностика", "Diagnostics"),
            bold(21.),
            t.ink,
        );
        let open = self.open.iter().all(|b| *b);
        if self.scan.is_none() {
            let action = Rect::from_min_size(r.right_center() - vec2(145., 21.), vec2(145., 44.));
            let resp = ui
                .interact(action, Id::new("details"), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if resp.hovered() || resp.has_focus() {
                ui.painter().rect_filled(action, 22, t.tone);
            }
            ui.painter().text(
                action.center(),
                Align2::CENTER_CENTER,
                if open {
                    tr("Згорнути все", "Свернуть всё", "Collapse all")
                } else {
                    tr("Усі подробиці", "Все подробности", "All details")
                },
                bold(14.),
                t.accent,
            );
            if resp.clicked() {
                self.open.fill(!open);
            }
        }
        let cols = if w >= 746. { 2 } else { 1 };
        let width = (w - 14. * (cols - 1) as f32) / cols as f32;
        let top = ui.next_widget_position().y;
        let mut ys = [top; 2];
        for i in 0..6 {
            let col = i % cols;
            let r = Rect::from_min_size(
                pos2(left + col as f32 * (width + 14.), ys[col]),
                vec2(width, 86.),
            );
            ys[col] += self.card(ui, r, i, t) + 12.;
        }
        ui.add_space(ys[0].max(ys[1]) - top + 5.);
        let r = row(ui, 58. + 48. * (4 / cols) as f32);
        self.manual(ui, r, t, cols);
        ui.add_space(15.);
        let g = ui
            .painter()
            .layout(limit().into(), normal(13.), t.sub, w - 10.);
        let r = row(ui, g.size().y);
        ui.painter().galley(r.min + vec2(5., 0.), g, t.sub);
        let r = row(ui, 44.);
        let resp = ui
            .interact(r, Id::new("license"), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            tr(
                "CheckState by Sen1ireeshk0  ·  Noto Sans  ·  Ліцензія шрифту",
                "CheckState by Sen1ireeshk0  ·  Noto Sans  ·  Лицензия шрифта",
                "CheckState by Sen1ireeshk0  ·  Noto Sans  ·  Font license",
            ),
            normal(12.),
            t.sub,
        );
        if resp.clicked() {
            self.show_license = true;
        }
    }
    #[cfg(windows)]
    pub fn home(ctx: &Context) -> Self {
        let mut app = Self::new(ctx, std::sync::mpsc::channel().1);
        app.scan = None;
        app.menu = Some(crate::launcher::Menu::new());
        app
    }
    pub fn draw(&mut self, ctx: &Context) {
        self.poll(ctx);
        let t = Palette::new(self.dark);
        #[cfg(windows)]
        if let Some(menu) = &mut self.menu {
            use crate::launcher::Page;
            menu.update_device(ctx, &mut self.device);
            if menu.page != Page::Checker {
                menu.draw(
                    ctx,
                    &self.device,
                    &mut self.dark,
                    t,
                    self.done.iter().any(|d| *d) || self.scan.is_some(),
                );
                if menu.page == Page::Checker {
                    ctx.request_repaint();
                }
                return;
            }
            if menu.detecting() {
                CentralPanel::default()
                    .frame(Frame::NONE.fill(t.bg))
                    .show(ctx, |ui| {
                        ui.centered_and_justified(|ui| {
                            ui.label(tr(
                                "Визначаємо пристрій…",
                                "Определяем устройство…",
                                "Detecting device…",
                            ));
                        });
                    });
                return;
            }
            if self.scan.is_none() && !self.done[0] {
                self.scan = Some(crate::diagnostics::start(&self.device));
                self.started = Instant::now();
            }
            if self.scan.is_none() && self.cards.iter().any(|c| c.needs_admin) {
                if let Some(msg) = menu.elevate_once() {
                    self.message = Some(msg)
                }
            }
        }
        CentralPanel::default()
            .frame(Frame::NONE.fill(t.bg))
            .show(ctx, |ui| {
                ScrollArea::vertical()
                    .id_salt("checker")
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.body(ui, t));
            });
        if self.show_license {
            Window::new(tr(
                "Ліцензія Noto Sans",
                "Лицензия Noto Sans",
                "Noto Sans License",
            ))
            .open(&mut self.show_license)
                .vscroll(true)
                .default_size(vec2(510., 380.))
                .show(ctx, |ui| {
                    ui.label(include_str!("../assets/OFL.txt"));
                });
        }
    }
}
pub(crate) fn fit(
    p: &Painter,
    at: Pos2,
    text: &str,
    width: f32,
    mut size: f32,
    col: Color32,
    strong: bool,
) {
    let font = |n| if strong { bold(n) } else { normal(n) };
    let mut g = p.layout_no_wrap(text.into(), font(size), col);
    if g.size().x > width {
        size = (size * width / g.size().x).max(11.);
        let mut job = egui::text::LayoutJob::simple_singleline(text.into(), font(size), col);
        job.wrap.max_width = width;
        job.wrap.max_rows = 1;
        job.wrap.break_anywhere = true;
        g = p.layout_job(job);
    }
    p.galley(at - vec2(0., g.size().y / 2.), g, col);
}
#[cfg(windows)]
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.draw(ctx);
    }
}

#[cfg(test)]
mod interaction_tests {
    use super::*;
    #[test]
    fn click_cards_theme_and_checklist() {
        let ctx = Context::default();
        ctx.set_visuals(Visuals::light());
        let (tx, rx) = std::sync::mpsc::channel();
        for i in 0..6 {
            tx.send((i, Card::failed("Недоступно"))).unwrap();
        }
        let mut app = App::new(&ctx, rx);
        let frame = |app: &mut App, events| {
            let raw = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1040., 900.))),
                events,
                ..Default::default()
            };
            let _ = ctx.run(raw, |ctx| app.draw(ctx));
        };
        frame(&mut app, vec![]);
        let tap = |app: &mut App, pos| {
            for pressed in [true, false] {
                frame(
                    app,
                    vec![
                        Event::PointerMoved(pos),
                        Event::PointerButton {
                            pos,
                            button: PointerButton::Primary,
                            pressed,
                            modifiers: Modifiers::NONE,
                        },
                    ],
                );
            }
        };
        tap(&mut app, pos2(53., 696.));
        assert!(app.manual[0]);
        // Theme toggle shifted right by 56px to accommodate language pill at x=567..615
        tap(&mut app, pos2(645., 43.));
        assert!(app.dark);
        tap(&mut app, pos2(160., 370.));
        assert!(app.open[0]);
        tap(&mut app, pos2(925., 296.));
        assert!(app.open.iter().all(|b| *b));
    }
}
