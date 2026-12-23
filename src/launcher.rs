use crate::{
    art::{brand_logo, icon, mix, tablet},
    i18n,
    i18n::t as tr,
    model::Device,
    ui::{bold, fit, lang_pill, normal, pill, Palette},
};
use egui::*;
use std::{
    io,
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver},
    time::{Duration, Instant},
};
use windows_sys::Win32::UI::{
    Input::KeyboardAndMouse::GetKeyboardState,
    Shell::{IsUserAnAdmin, ShellExecuteW},
};

#[derive(PartialEq, Copy, Clone)]
pub enum Page {
    Home,
    Checker,
    Keys,
    Display(usize),
}

struct Tool {
    download: &'static str,
    name: &'static str,
    info: fn() -> &'static str,
    icon: usize,
    path: Option<PathBuf>,
}
fn is_x64_os() -> bool {
    cfg!(target_pointer_width = "64") || std::env::var_os("PROCESSOR_ARCHITEW6432").is_some()
}

fn tool_rank(index: usize, lower_name: &str, is64: bool) -> u8 {
    match index {
        0 => match lower_name {
            "diskinfo64.exe" if is64 => 2,
            "diskinfo64a.exe" if is64 => 2,
            "diskinfo32.exe" if !is64 => 2,
            "diskinfo32.exe" | "diskinfo64.exe" | "diskinfo.exe" => 1,
            _ => 0,
        },
        1 => match lower_name {
            "furmark_gui.exe" => 2,
            "furmark.exe" => 1,
            _ => 0,
        },
        2 => match lower_name {
            "cpuz_x64.exe" if is64 => 2,
            "cpuz_x32.exe" if !is64 => 2,
            "cpuz_x64.exe" | "cpuz_x32.exe" | "cpuz.exe" => 1,
            _ => 0,
        },
        3 => match lower_name {
            "hwmonitor_x64.exe" if is64 => 2,
            "hwmonitor_x32.exe" if !is64 => 2,
            "hwmonitor_x64.exe" | "hwmonitor_x32.exe" | "hwmonitor.exe" => 1,
            _ => 0,
        },
        4 => {
            if lower_name == "gpuz.exe" || lower_name == "gpu-z.exe" {
                2
            } else if lower_name.starts_with("gpu-z.") && lower_name.ends_with(".exe") {
                1
            } else {
                0
            }
        }
        5 => u8::from(lower_name == "aida64.exe") * 2,
        _ => 0,
    }
}

fn should_skip_dir(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "windows"
            | "$recycle.bin"
            | "system volume information"
            | "programdata"
            | "recovery"
            | "perflogs"
            | "msocache"
            | "node_modules"
            | ".git"
            | "target"
            | "appdata"
            | "windowsapps"
            | "winsxs"
    )
}

fn scan_tree(
    dir: &Path,
    depth: usize,
    is64: bool,
    found: &mut [Option<(u8, PathBuf)>],
    on_update: &mut impl FnMut(&[Option<(u8, PathBuf)>]),
) {
    if found.iter().all(|f| f.as_ref().is_some_and(|(r, _)| *r >= 2)) {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut subdirs = Vec::new();
    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else { continue };
        if ft.is_symlink() {
            continue;
        }
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if ft.is_file() {
            let lower = name_str.to_ascii_lowercase();
            if !lower.ends_with(".exe") {
                continue;
            }
            let mut changed = false;
            for (idx, slot) in found.iter_mut().enumerate() {
                let rank = tool_rank(idx, &lower, is64);
                if rank == 0 {
                    continue;
                }
                let better = slot.as_ref().is_none_or(|(prev, _)| rank > *prev);
                if better {
                    *slot = Some((rank, entry.path()));
                    changed = true;
                }
            }
            if changed {
                on_update(found);
                if found.iter().all(|f| f.as_ref().is_some_and(|(r, _)| *r >= 2)) {
                    return;
                }
            }
        } else if ft.is_dir() && depth > 0 && !should_skip_dir(&name_str) {
            subdirs.push(entry.path());
        }
    }
    for sub in subdirs {
        scan_tree(&sub, depth - 1, is64, found, on_update);
        if found.iter().all(|f| f.as_ref().is_some_and(|(r, _)| *r >= 2)) {
            return;
        }
    }
}

fn find_tools(dir: &Path) -> Vec<Tool> {
    let is64 = is_x64_os();
    let bits = if is64 { "64" } else { "32" };
    let fur = format!("Tools/FurMark/FurMark_win{bits}");
    let specs: [(
        &'static str,
        fn() -> &'static str,
        usize,
        &'static str,
        Vec<String>,
    ); 6] = [
        (
            "CrystalDiskInfo",
            || tr("SMART і ресурс диска", "SMART и ресурс диска", "SMART & drive health"),
            1,
            "https://crystalmark.info/en/download/",
            vec![format!("Tools/CrystalDiskInfo/DiskInfo{bits}.exe")],
        ),
        (
            "FurMark",
            || tr("Стрес-тест відеокарти", "Стресс-тест видеокарты", "GPU stress test"),
            4,
            "https://geeks3d.com/furmark/downloads/",
            vec![format!("{fur}/FurMark_GUI.exe")],
        ),
        (
            "CPU-Z",
            || tr("Процесор, плата й пам’ять", "Процессор, плата и память", "CPU, board & memory"),
            2,
            "https://www.cpuid.com/softwares/cpu-z.html",
            vec![format!("Tools/CPU-Z/cpuz_x{bits}.exe")],
        ),
        (
            "HWMonitor",
            || tr("Температури й напруга", "Температуры и напряжения", "Temperatures & voltages"),
            11,
            "https://www.cpuid.com/softwares/hwmonitor.html",
            vec![format!("Tools/HWMonitor/HWMonitor_x{bits}.exe")],
        ),
        (
            "GPU-Z",
            || tr("Відеокарта й датчики", "Видеокарта и датчики", "GPU specs & sensors"),
            2,
            "https://www.techpowerup.com/download/techpowerup-gpu-z/",
            vec![format!("{fur}/gpuz/gpuz.exe")],
        ),
        (
            "AIDA64",
            || tr("Обладнання й стабільність", "Оборудование и стабильность", "System & stability"),
            5,
            "https://www.aida64.com/downloads",
            vec![
                "Tools/AIDA64/aida64.exe".into(),
                "AIDA64/aida64.exe".into(),
                "aida64.exe".into(),
            ],
        ),
    ];

    let mut found: Vec<Option<(u8, PathBuf)>> = specs
        .iter()
        .map(|(_, _, _, _, rels)| {
            rels.iter()
                .map(|r| dir.join(r))
                .find(|p| p.is_file())
                .map(|p| (2, p))
        })
        .collect();

    // Stage 1: fast recursive scan inside the app directory (finds tools unpacked into nested subfolders)
    if found.iter().any(|f| f.is_none()) {
        scan_tree(dir, 4, is64, &mut found, &mut |_| {});
    }

    specs
        .into_iter()
        .zip(found)
        .map(|((name, info, icon, download, _), slot)| Tool {
            download,
            name,
            info,
            icon,
            path: slot.map(|(_, p)| p),
        })
        .collect()
}

fn start_deep_scan(root: PathBuf, tools: &[Tool]) -> Option<Receiver<Vec<Option<PathBuf>>>> {
    if cfg!(test) || tools.iter().all(|t| t.path.is_some()) {
        return None;
    }
    let is64 = is_x64_os();
    let initial: Vec<Option<(u8, PathBuf)>> = tools
        .iter()
        .map(|t| t.path.clone().map(|p| (2, p)))
        .collect();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut found = initial;
        let emit = |state: &[Option<(u8, PathBuf)>]| {
            let _ = tx.send(state.iter().map(|s| s.as_ref().map(|(_, p)| p.clone())).collect());
        };
        let mut seen_roots = Vec::<PathBuf>::new();
        let mut push_unique = |p: PathBuf, depth: usize, out: &mut Vec<(PathBuf, usize)>| {
            let key = p.to_string_lossy().to_ascii_lowercase();
            if p.is_dir() && !seen_roots.iter().any(|s| s.to_string_lossy().to_ascii_lowercase() == key) {
                seen_roots.push(p.clone());
                out.push((p, depth));
            }
        };

        let mut plan = Vec::<(PathBuf, usize)>::new();
        // 1) Root of the drive CheckState.exe lives on (e.g., USB stick E:\)
        let app_drive = root
            .components()
            .next()
            .map(|c| PathBuf::from(c.as_os_str()))
            .map(|mut p| {
                if !p.to_string_lossy().ends_with('\\') {
                    p.push("\\");
                }
                p
            });
        if let Some(d) = &app_drive {
            push_unique(d.clone(), 6, &mut plan);
        }

        // 2) All other non-C: mounted drives (USB flash drives & secondary storage)
        for letter in b'A'..=b'Z' {
            if letter == b'C' {
                continue;
            }
            let drive = PathBuf::from(format!("{}:\\", letter as char));
            push_unique(drive, 5, &mut plan);
        }

        // 3) Targeted C:\ user & program directories
        if let Some(profile) = std::env::var_os("USERPROFILE").map(PathBuf::from) {
            for sub in ["Desktop", "Downloads", "Documents"] {
                push_unique(profile.join(sub), 5, &mut plan);
            }
        }
        for pf in ["C:\\Program Files", "C:\\Program Files (x86)"] {
            push_unique(PathBuf::from(pf), 5, &mut plan);
        }

        // 4) Other top-level folders on C:\
        if let Ok(entries) = std::fs::read_dir("C:\\") {
            for entry in entries.flatten() {
                let Ok(ft) = entry.file_type() else { continue };
                if !ft.is_dir() || ft.is_symlink() {
                    continue;
                }
                let name = entry.file_name().to_string_lossy().to_string();
                if should_skip_dir(&name)
                    || name.eq_ignore_ascii_case("users")
                    || name.eq_ignore_ascii_case("program files")
                    || name.eq_ignore_ascii_case("program files (x86)")
                {
                    continue;
                }
                push_unique(entry.path(), 4, &mut plan);
            }
        }

        for (dir, depth) in plan {
            if found.iter().all(|f| f.as_ref().is_some_and(|(r, _)| *r >= 2)) {
                break;
            }
            scan_tree(&dir, depth, is64, &mut found, &mut |state| emit(state));
        }
        emit(&found);
    });
    Some(rx)
}

fn launch(file: &Path, admin: bool) -> io::Result<()> {
    let wide_str = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<_>>();
    let wide = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
    let folder = wide(
        file.parent()
            .ok_or_else(|| io::Error::other(tr("Шлях недоступний", "Путь недоступен", "Path unavailable")))?,
    );
    let exe = wide(file);
    let args_buf = wide_str(&format!("--admin-scan --lang {}", i18n::lang().arg()));
    let (verb, args) = if admin {
        (windows_sys::w!("runas"), args_buf.as_ptr())
    } else {
        (windows_sys::w!("open"), std::ptr::null())
    };
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb,
            exe.as_ptr(),
            args,
            folder.as_ptr(),
            1,
        )
    };
    if result as isize <= 32 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
pub struct Menu {
    pub page: Page,
    pub admin_scan: bool,
    asked: bool,
    detecting: Option<Receiver<Device>>,
    since: Instant,
    root: PathBuf,
    tools: Vec<Tool>,
    tool_scan: Option<Receiver<Vec<Option<PathBuf>>>>,
    message: String,
    keys: [bool; 256],
    previous: [bool; 256],
    last: String,
}
impl Menu {
    pub fn new() -> Self {
        let root = std::env::current_exe()
            .unwrap_or_default()
            .parent()
            .unwrap_or(Path::new(""))
            .to_owned();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(crate::diagnostics::identify());
        });
        let admin_scan = std::env::args_os().any(|s| s == "--admin-scan");
        let tools = if admin_scan {
            vec![]
        } else {
            find_tools(&root)
        };
        let tool_scan = if admin_scan {
            None
        } else {
            start_deep_scan(root.clone(), &tools)
        };
        Self {
            page: if admin_scan {
                Page::Checker
            } else {
                Page::Home
            },
            admin_scan,
            asked: admin_scan || unsafe { IsUserAnAdmin() != 0 },
            detecting: Some(rx),
            since: Instant::now(),
            tools,
            tool_scan,
            root,
            message: String::new(),
            keys: [false; 256],
            previous: [false; 256],
            last: String::new(),
        }
    }
    pub fn detecting(&self) -> bool {
        self.detecting.is_some()
    }
    pub fn update_device(&mut self, ctx: &Context, device: &mut Device) {
        if let Some(rx) = &self.detecting {
            match rx.try_recv() {
                Ok(d) => *device = d,
                Err(mpsc::TryRecvError::Empty) if self.since.elapsed() < Duration::from_secs(7) => {
                    ctx.request_repaint_after(Duration::from_millis(50));
                    return;
                }
                _ => *device = Device::detect("", "", 0, 0),
            }
            self.detecting = None;
            ctx.request_repaint();
        }
    }
    pub fn allow_retry(&mut self) {
        self.asked = self.admin_scan || unsafe { IsUserAnAdmin() != 0 };
    }
    pub fn elevate_once(&mut self) -> Option<Result<String, String>> {
        if self.asked {
            return None;
        }
        self.asked = true;
        Some(
            std::env::current_exe()
                .and_then(|p| launch(&p, true))
                .map(|_| {
                    tr(
                        "Розширена перевірка відкриється в окремому вікні адміністратора.",
                        "Расширенная проверка откроется в отдельном окне администратора.",
                        "Extended check will open in a separate administrator window.",
                    )
                    .into()
                })
                .map_err(|_| {
                    tr(
                        "Доступ адміністратора не отримано. Показано доступні дані.",
                        "Доступ администратора не получен. Показаны доступные данные.",
                        "Administrator access was not granted. Showing available data.",
                    )
                    .into()
                }),
        )
    }
    pub fn draw(
        &mut self,
        ctx: &Context,
        device: &Device,
        dark: &mut bool,
        t: Palette,
        resume: bool,
    ) {
        if let Page::Display(i) = self.page {
            let colors = [
                Color32::WHITE,
                Color32::RED,
                Color32::GREEN,
                Color32::BLUE,
                Color32::BLACK,
                Color32::GRAY,
            ];
            CentralPanel::default()
                .frame(Frame::NONE.fill(colors[i]))
                .show(ctx, |_| {});
            let exit = ctx.input(|a| a.key_pressed(Key::Escape));
            let next = ctx.input(|a| {
                a.pointer.any_click() || a.key_pressed(Key::Space) || a.key_pressed(Key::ArrowRight)
            });
            if exit || (next && i + 1 == colors.len()) {
                ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
                self.page = Page::Home;
            } else if next {
                self.page = Page::Display(i + 1);
            }
            return;
        }
        CentralPanel::default()
            .frame(Frame::NONE.fill(t.bg))
            .show(ctx, |ui| {
                ScrollArea::vertical()
                    .id_salt(("menu", self.page == Page::Keys))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if self.page == Page::Keys {
                            Frame::NONE
                                .inner_margin(Margin::symmetric(18, 8))
                                .show(ui, |ui| self.keyboard(ui, t));
                        } else {
                            self.home(ui, device, dark, t, resume);
                        }
                    });
            });
    }
    fn home(&mut self, ui: &mut Ui, device: &Device, dark: &mut bool, t: Palette, resume: bool) {
        if let Some(rx) = &self.tool_scan {
            let mut finished = false;
            loop {
                match rx.try_recv() {
                    Ok(paths) => {
                        for (tool, found_path) in self.tools.iter_mut().zip(paths) {
                            if tool.path.is_none() && found_path.is_some() {
                                tool.path = found_path;
                            }
                        }
                    }
                    Err(mpsc::TryRecvError::Disconnected) => {
                        finished = true;
                        break;
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                }
            }
            if finished {
                self.tool_scan = None;
                self.message.clear();
            } else {
                ui.ctx().request_repaint_after(Duration::from_millis(120));
            }
        }
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        let width = (ui.available_width()
            - if ui.available_width() < 620. {
                28.
            } else {
                56.
            })
        .clamp(290., 1060.);
        let left = ui.next_widget_position().x + (ui.available_width() - width) / 2.;
        let row = |ui: &mut Ui, h| {
            let (_, r) = ui.allocate_space(vec2(1., h));
            Rect::from_min_size(pos2(left, r.top()), vec2(width, h))
        };
        ui.add_space(18.);
        let head = row(ui, 48.);
        let p = ui.painter().clone();
        let logo = head.left_center() + vec2(22., 0.);
        brand_logo(
            &p,
            logo,
            23.,
            t.accent,
            t.on,
            if *dark {
                crate::art::rgb(0x10644c)
            } else {
                crate::art::rgb(0x85e3c1)
            },
        );
        p.text(
            logo + vec2(34., -7.),
            Align2::LEFT_CENTER,
            "CheckState",
            bold(if width < 345. { 17. } else { 20.5 }),
            t.ink,
        );
        p.text(
            logo + vec2(34., 11.),
            Align2::LEFT_CENTER,
            "by Sen1ireeshk0",
            normal(11.5),
            t.sub,
        );
        let button =
            |dx| Rect::from_center_size(head.right_center() - vec2(dx, 0.), Vec2::splat(44.));
        if lang_pill(
            ui,
            Rect::from_center_size(head.right_center() - vec2(128., 0.), vec2(48., 44.)),
            t,
        ) {
            i18n::set_lang(i18n::lang().next());
        }
        if pill(ui, button(74.), 7, "", true, t) {
            self.tools = find_tools(&self.root);
            self.tool_scan = start_deep_scan(self.root.clone(), &self.tools);
            self.message = if self.tool_scan.is_some() {
                tr(
                    "Шукаємо утиліти на дисках і флешках…",
                    "Ищем утилиты на дисках и флешках…",
                    "Scanning drives & USB for tools…",
                )
            } else {
                tr(
                    "Список програм оновлено",
                    "Список программ обновлён",
                    "Tools list refreshed",
                )
            }
            .into();
        }
        if pill(ui, button(22.), if *dark { 8 } else { 9 }, "", true, t) {
            *dark = !*dark;
            ui.ctx().set_visuals(if *dark {
                Visuals::dark()
            } else {
                Visuals::light()
            });
        }
        ui.add_space(16.);
        let hero = row(ui, 170.);
        let wide = width > 755.;
        let available = width - if wide { 302. } else { 46. };
        p.rect_filled(hero, 26, t.hero);
        if wide {
            tablet(&p, hero.right_center() - vec2(143., 0.), t.accent);
        }
        let at = |y| hero.min + vec2(23., y);
        fit(&p, at(26.), device.kind(), available, 14., t.accent, true);
        let name = if self.detecting() {
            tr(
                "Визначаємо пристрій…",
                "Определяем устройство…",
                "Detecting device…",
            )
        } else if device.name.is_empty() {
            tr("Пристрій Windows", "Устройство Windows", "Windows Device")
        } else {
            &device.name
        };
        fit(
            &p,
            at(58.),
            name,
            available,
            if width < 500. { 21. } else { 28. },
            t.ink,
            true,
        );
        fit(
            &p,
            at(88.),
            &format!("{} · {}", tr("Профіль", "Профиль", "Profile"), device.profile()),
            available,
            14.,
            t.sub,
            false,
        );
        let action = Rect::from_min_size(at(109.), vec2(225., 44.));
        let resp = ui
            .interact(
                action,
                Id::new("run-check"),
                if self.detecting() {
                    Sense::hover()
                } else {
                    Sense::click()
                },
            )
            .on_hover_cursor(CursorIcon::PointingHand);
        p.rect_filled(
            action,
            22,
            mix(t.accent, t.on, if resp.hovered() { 0.12 } else { 0. }),
        );
        icon(&p, action.left_center() + vec2(25., 0.), 11, t.on);
        p.text(
            action.left_center() + vec2(46., 0.),
            Align2::LEFT_CENTER,
            if resume {
                tr("До результатів", "К результатам", "View results")
            } else {
                tr("Почати перевірку", "Начать проверку", "Start check")
            },
            bold(16.),
            t.on,
        );
        if resp.clicked() && !self.detecting() {
            self.page = Page::Checker;
        }
        let heading = row(ui, 55.);
        p.text(
            heading.left_center(),
            Align2::LEFT_CENTER,
            tr("Інструменти", "Инструменты", "Tools"),
            bold(20.),
            t.ink,
        );
        let cols = if width >= 710. { 2 } else { 1 };
        let w = (width - 12. * (cols - 1) as f32) / cols as f32;
        let area = row(ui, 88. * (self.tools.len() + 2).div_ceil(cols) as f32);
        for i in 0..self.tools.len() + 2 {
            let (name, info, glyph, available) = match i {
                0 => (
                    tr("Клавіатура", "Клавиатура", "Keyboard"),
                    tr(
                        "Підсвічування натиснутих клавіш",
                        "Подсветка нажатых клавиш",
                        "Highlight pressed keys",
                    ),
                    13,
                    true,
                ),
                1 => (
                    tr("Екран", "Экран", "Display"),
                    tr(
                        "6 кольорів · дотик далі, Esc вихід",
                        "6 цветов · клик далее, Esc выход",
                        "6 colors · click next, Esc exit",
                    ),
                    4,
                    true,
                ),
                _ => {
                    let tool = &self.tools[i - 2];
                    (
                        tool.name,
                        if tool.path.is_some() {
                            (tool.info)()
                        } else {
                            tr("Файл не знайдено", "Файл не найден", "File not found")
                        },
                        tool.icon,
                        tool.path.is_some(),
                    )
                }
            };
            let r = Rect::from_min_size(
                area.min + vec2((i % cols) as f32 * (w + 12.), (i / cols) as f32 * 88.),
                vec2(w, 77.),
            );
            let mut resp = ui.interact(
                r,
                Id::new(("tool", i)),
                if available {
                    Sense::click()
                } else {
                    Sense::hover()
                },
            );
            if available {
                resp = resp.on_hover_cursor(CursorIcon::PointingHand);
            }
            if let Some(path) = i.checked_sub(2).and_then(|j| self.tools[j].path.as_ref()) {
                resp = resp.on_hover_text(path.display().to_string());
            }
            let hover = available && (resp.hovered() || resp.has_focus());
            p.rect_filled(r, 19, mix(t.card, t.accent, if hover { 0.09 } else { 0. }));
            let center = r.left_center() + vec2(35., 0.);
            let ink = if available { t.ink } else { t.sub };
            p.circle_filled(center, 22., if i < 2 { t.status[0].1 } else { t.tone });
            icon(
                &p,
                center,
                glyph,
                if i < 2 { t.status[0].0 } else { t.accent },
            );
            fit(
                &p,
                center + vec2(34., -11.),
                name,
                if available { w - 110. } else { w - 218. },
                17.,
                ink,
                true,
            );
            fit(
                &p,
                center + vec2(34., 13.),
                info,
                if available { w - 97. } else { w - 218. },
                13.,
                t.sub,
                false,
            );
            if available {
                p.text(
                    r.right_center() - vec2(21., 0.),
                    Align2::CENTER_CENTER,
                    if i < 2 { "›" } else { "↗" },
                    normal(21.),
                    t.accent,
                );
            } else {
                let url = self.tools[i - 2].download;
                let button =
                    Rect::from_center_size(r.right_center() - vec2(77., 0.), vec2(128., 42.));
                let link = ui
                    .interact(button, Id::new(("download", i)), Sense::click())
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .on_hover_text(url);
                p.rect_filled(
                    button,
                    21,
                    if link.hovered() || link.has_focus() {
                        t.accent
                    } else {
                        t.hero
                    },
                );
                p.text(
                    button.center(),
                    Align2::CENTER_CENTER,
                    tr("Завантажити", "Скачать", "Download"),
                    bold(13.),
                    if link.hovered() || link.has_focus() {
                        t.on
                    } else {
                        t.accent
                    },
                );
                if link.clicked() {
                    ui.ctx().open_url(OpenUrl::new_tab(url));
                }
            }
            if resp.clicked() && available {
                self.message.clear();
                match i {
                    0 => self.page = Page::Keys,
                    1 => {
                        ui.ctx()
                            .send_viewport_cmd(ViewportCommand::Fullscreen(true));
                        self.page = Page::Display(0);
                    }
                    _ => {
                        if let Some(file) = &self.tools[i - 2].path {
                            if let Err(e) = launch(file, false) {
                                self.message = format!("{name} · {e}");
                            }
                        }
                    }
                }
            }
        }
        if !self.message.is_empty() || self.tool_scan.is_some() {
            let text = if !self.message.is_empty() {
                self.message.as_str()
            } else {
                tr(
                    "Шукаємо утиліти на дисках і флешках…",
                    "Ищем утилиты на дисках и флешках…",
                    "Scanning drives & USB for tools…",
                )
            };
            let r = row(ui, 36.);
            fit(&p, r.left_center(), text, width, 14., t.ink, false);
        }
        let note = tr(
            "Якщо Windows обмежує доступ до SMART, TPM або BitLocker, чекер запропонує перевірку з правами адміністратора.",
            "Если Windows ограничивает доступ к SMART, TPM или BitLocker, чекер предложит проверку с правами администратора.",
            "If Windows restricts access to SMART, TPM, or BitLocker, CheckState will offer an administrator scan.",
        );
        let g = p.layout(note.into(), normal(13.), t.sub, width - 8.);
        let r = row(ui, g.size().y + 24.);
        p.galley(r.min + vec2(4., 6.), g, t.sub);
    }
    fn keyboard(&mut self, ui: &mut Ui, t: Palette) {
        let mut state = [0u8; 256];
        if ui.input(|i| i.focused) {
            unsafe {
                GetKeyboardState(state.as_mut_ptr());
            }
        }
        // A quick tap can begin and end between two display frames.
        ui.input(|input| {
            for event in &input.events {
                if let Event::Key {
                    physical_key: Some(key),
                    pressed: true,
                    ..
                } = event
                {
                    let label = key.name();
                    if label.len() == 1 && label.as_bytes()[0].is_ascii_uppercase() {
                        state[label.as_bytes()[0] as usize] |= 128;
                    }
                }
            }
        });
        ui.ctx().request_repaint_after(Duration::from_millis(20));
        ui.add_space(16.);
        ui.horizontal(|ui| {
            if ui
                .add_sized(
                    [122., 42.],
                    Button::new(
                        RichText::new(tr("‹  Меню", "‹  Меню", "‹  Menu"))
                            .font(bold(15.))
                            .color(t.on),
                    )
                    .fill(t.accent)
                    .corner_radius(21.),
                )
                .clicked()
            {
                self.page = Page::Home;
            }
            if ui
                .add_sized(
                    [122., 42.],
                    Button::new(
                        RichText::new(tr("Очистити", "Очистить", "Clear"))
                            .font(bold(15.))
                            .color(t.ink),
                    )
                    .fill(t.tone)
                    .corner_radius(21.),
                )
                .clicked()
            {
                self.keys.fill(false);
                self.last.clear();
            }
        });
        ui.add_space(16.);
        ui.label(
            RichText::new(tr(
                "Перевірка клавіатури",
                "Проверка клавиатуры",
                "Keyboard test",
            ))
            .font(bold(22.))
            .color(t.ink),
        );
        ui.label(
            RichText::new(tr(
                "Утримуйте клавішу, щоб побачити її фіолетовою. Зелені вже перевірено.",
                "Удерживайте клавишу, чтобы увидеть её фіолетовой. Зелёные уже проверены.",
                "Hold a key to highlight it violet. Green keys have been tested.",
            ))
            .size(15.)
            .color(t.sub),
        );
        ui.add_space(20.);
        let rows=[
            "1B:Esc 70:F1 71:F2 72:F3 73:F4 74:F5 75:F6 76:F7 77:F8 78:F9 79:F10 7A:F11 7B:F12 2C:Prt 91:Scr 13:Pause",
            "C0:~ 31:1 32:2 33:3 34:4 35:5 36:6 37:7 38:8 39:9 30:0 BD:- BB:= 08:Back",
            "09:Tab 51:Q 57:W 45:E 52:R 54:T 59:Y 55:U 49:I 4F:O 50:P DB:[ DD:] DC:\\",
            "14:Caps 41:A 53:S 44:D 46:F 47:G 48:H 4A:J 4B:K 4C:L BA:; DE:' 0D:Enter",
            "A0:Shift 5A:Z 58:X 43:C 56:V 42:B 4E:N 4D:M BC:, BE:. BF:/ A1:Shift",
            "A2:Ctrl 5B:Win A4:Alt 20:Space A5:Alt 5C:Win 5D:Menu A3:Ctrl",
            "2D:Ins 24:Home 21:PgUp 2E:Del 23:End 22:PgDn 25:Left 26:Up 28:Down 27:Right",
            "90:Num 60:0 61:1 62:2 63:3 64:4 65:5 66:6 67:7 68:8 69:9 6E:. 6F:/ 6A:* 6D:- 6B:+"
        ];
        for row in rows {
            let entries: Vec<_> = row.split_whitespace().collect();
            let columns = entries
                .len()
                .min((ui.available_width() / 42.).max(6.) as usize);
            for group in entries.chunks(columns) {
                let w = ui.available_width() / columns as f32;
                let (r, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 44.), Sense::hover());
                for (n, key) in group.iter().enumerate() {
                    let (code, name) = key.split_once(':').unwrap();
                    let vk = usize::from_str_radix(code, 16).unwrap();
                    let down = state[vk] & 128 != 0;
                    if down && !self.previous[vk] {
                        self.last = name.to_owned();
                    }
                    self.previous[vk] = down;
                    self.keys[vk] |= down;
                    let b = Rect::from_min_size(r.min + vec2(n as f32 * w, 0.), vec2(w, 44.))
                        .shrink(2.);
                    let (fg, bg) = if down {
                        (t.on, t.accent)
                    } else if self.keys[vk] {
                        t.status[0]
                    } else {
                        (t.ink, t.card)
                    };
                    ui.painter().rect_filled(b, 9, bg);
                    ui.painter().text(
                        b.center(),
                        Align2::CENTER_CENTER,
                        name,
                        bold(if w < 52. { 11. } else { 14. }),
                        fg,
                    );
                }
            }
        }
        ui.add_space(15.);
        ui.label(
            RichText::new(format!(
                "{} — {}     {} · {}",
                tr("Різних клавіш", "Разных клавиш", "Unique keys"),
                self.keys.iter().filter(|k| **k).count(),
                tr("Остання", "Последняя", "Last"),
                self.last
            ))
            .font(bold(16.))
            .color(t.ink),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn portable_paths_and_optional_aida() {
        let folder = std::env::temp_dir().join(format!("checkstate-tools-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        assert!(find_tools(&folder).iter().all(|t| t.path.is_none()));
        let aida = folder.join("AIDA64-Portable");
        std::fs::create_dir(&aida).unwrap();
        let exe = aida.join("aida64.exe");
        std::fs::File::create(&exe).unwrap();
        assert!(find_tools(&folder)
            .iter()
            .any(|t| t.name == "AIDA64" && t.path.as_ref() == Some(&exe)));
        std::fs::remove_file(exe).unwrap();
        std::fs::remove_dir(aida).unwrap();
        std::fs::remove_dir(folder).unwrap();
    }
    #[test]
    fn deep_nested_aida_and_tools() {
        let folder = std::env::temp_dir().join(format!("checkstate-deep-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        let nested_aida = folder.join("aida64extreme_740").join("unpacked").join("aida64");
        std::fs::create_dir_all(&nested_aida).unwrap();
        let aida_exe = nested_aida.join("aida64.exe");
        std::fs::File::create(&aida_exe).unwrap();

        let nested_cpuz = folder.join("Downloads").join("cpuz_210");
        std::fs::create_dir_all(&nested_cpuz).unwrap();
        let cpuz_exe = nested_cpuz.join("cpuz_x64.exe");
        std::fs::File::create(&cpuz_exe).unwrap();

        let found = find_tools(&folder);
        assert!(found
            .iter()
            .any(|t| t.name == "AIDA64" && t.path.as_ref() == Some(&aida_exe)));
        assert!(found
            .iter()
            .any(|t| t.name == "CPU-Z" && t.path.as_ref() == Some(&cpuz_exe)));
        std::fs::remove_dir_all(&folder).unwrap();
    }
    #[test]
    fn launcher_layout_and_interaction() {
        let ctx = Context::default();
        crate::ui::fonts(&ctx);
        let mut menu = Menu::new();
        menu.detecting = None;
        for tool in &mut menu.tools {
            tool.path = None;
        }
        let device = Device::detect("Dell Inc.", "Latitude 5290", 10, 2);
        let mut dark = true;
        let mut render = |menu: &mut Menu, width, events| {
            let mut raw = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 720.))),
                events,
                ..Default::default()
            };
            raw.viewports
                .get_mut(&ViewportId::ROOT)
                .unwrap()
                .native_pixels_per_point = Some(1.5);
            let out = ctx.run(raw, |ctx| {
                menu.draw(ctx, &device, &mut dark, Palette::new(true), false)
            });
            assert_eq!(out.pixels_per_point, 1.5);
            for item in &out.shapes {
                if let Shape::Text(text) = &item.shape {
                    assert!(
                        text.pos.x >= -1. && text.pos.x + text.galley.size().x <= width + 1.,
                        "{} at width {width}",
                        text.galley.text()
                    );
                }
            }
            assert!(!ctx.tessellate(out.shapes, out.pixels_per_point).is_empty());
            out.platform_output
                .commands
                .into_iter()
                .find_map(|c| match c {
                    OutputCommand::OpenUrl(url) => Some(url.url),
                    _ => None,
                })
        };
        for width in [385., 640., 854., 1000.] {
            render(&mut menu, width, vec![]);
        }
        for index in 0..menu.tools.len() {
            let pos = pos2(
                if index % 2 == 0 { 417. } else { 895. },
                433. + (index / 2) as f32 * 88.,
            );
            let mut url = None;
            for pressed in [true, false] {
                url = render(
                    &mut menu,
                    1000.,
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
            assert_eq!(url.as_deref(), Some(menu.tools[index].download));
        }
        for (x, y, target) in [
            (143., 340., Page::Keys),
            (578., 340., Page::Display(0)),
            (150., 213., Page::Checker),
        ] {
            menu.page = Page::Home;
            render(&mut menu, 1000., vec![]);
            for pressed in [true, false] {
                let pos = pos2(x, y);
                render(
                    &mut menu,
                    1000.,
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
            assert!(menu.page == target);
        }
    }
}
