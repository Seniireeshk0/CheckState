use super::{model::*, report};
const NO: &str =
    "AzureAdJoined : NO\r\nEnterpriseJoined : NO\r\n DomainJoined : NO\r\n WorkplaceJoined : NO";
fn healthy() -> Vec<Card> {
    vec![
        battery(Some(40000), Some(36400), Some(125)),
        disk(Disk {
            model: Some("NVMe".into()),
            ssd: Some(true),
            bytes: Some(256_000_000_000),
            health: Some(0),
            wear: Some(9),
            temp: Some(32),
            read: Some(0),
            write: Some(0),
            ..Default::default()
        }),
        hardware(&dell(), Some("Intel Core i5-1140G7".into()), Some(16 << 30)),
        corporate(NO, Some(false), None),
        devices(vec![], 0),
        system(
            Some(22631),
            Some(true),
            Some("2.0, 0, 1.59".into()),
            Some(0),
            Some(0),
        ),
    ]
}
#[test]
fn all_clear() {
    let v = evaluate(&healthy());
    assert_eq!(v.score, 100);
    assert_eq!(v.level, Level::Ok);
    assert!(!v.incomplete);
}
#[test]
fn thresholds() {
    for (full, points) in [(801, 0), (800, 10), (700, 10), (699, 25)] {
        assert_eq!(battery(Some(1000), Some(full), None).penalty, points);
    }
    for (wear, health, points) in [
        (30, 0, 0),
        (31, 0, 15),
        (30, 1, 15),
        (31, 1, 30),
        (0, 2, 30),
        (100, 0, 30),
    ] {
        assert_eq!(
            disk(Disk {
                wear: Some(wear),
                health: Some(health),
                ..Default::default()
            })
            .penalty,
            points
        );
    }
}
#[test]
fn unknown_is_not_healthy() {
    for c in [
        battery(Some(0), Some(1), None),
        battery(None, None, None),
        disk(Default::default()),
        corporate("", None, None),
        Card::failed("Тайм-аут"),
    ] {
        let v = evaluate(&[c]);
        assert!(v.incomplete);
        assert_ne!(v.level, Level::Ok);
    }
}
#[test]
fn mdm_url_is_not_enrollment() {
    let c = corporate(
        &format!("{NO}\n MdmUrl : https://example.invalid"),
        Some(false),
        None,
    );
    assert!(!c.blocked);
    assert_eq!(c.level, Level::Ok);
}
#[test]
fn account_only() {
    let c = corporate(
        &NO.replace("WorkplaceJoined : NO", "WorkplaceJoined : YES"),
        Some(false),
        None,
    );
    assert!(!c.blocked);
    assert_eq!(c.level, Level::Warn);
}
#[test]
fn single_penalty_for_multiple_joins() {
    for c in [
        corporate(NO, Some(true), None),
        corporate(NO, Some(false), Some(true)),
        corporate(&NO.replace("NO", "YES"), Some(true), None),
        corporate("AzureAdJoined : YES", None, None),
    ] {
        let v = evaluate(&[c]);
        assert!(v.blocked);
        assert_eq!(v.score, 50);
        assert_eq!(v.level, Level::Bad);
    }
}
#[test]
fn ram_and_devices() {
    let ram = hardware(&dell(), None, Some(8 << 30));
    assert_eq!(ram.penalty, 40);
    let d = devices(vec![("Камера".into(), 28); 7], 0);
    assert_eq!(d.penalty, 70);
    assert_eq!(evaluate(&[ram, d]).score, 1);
}
#[test]
fn bitlocker_suspended() {
    let c = system(
        Some(19045),
        Some(true),
        Some("2.0".into()),
        Some(0),
        Some(1),
    );
    assert_eq!(c.level, Level::Warn);
    assert!(c.summary.contains("Windows 10"));
}
#[test]
fn report_includes_checks_and_banner() {
    let mut cards = healthy();
    cards[3] = corporate(NO, Some(true), None);
    let s = report::render(&cards, &[true, false, false, true], &dell());
    assert!(
        s.contains(alert())
            && s.starts_with('\u{feff}')
            && s.contains("\r\n[x]")
            && s.contains("50 / 100")
    );
    assert!(titles().iter().chain(dell().checks().iter()).all(|t| s.contains(t)));
}
#[test]
fn interface_and_cyrillic() {
    use egui::*;
    for (width, dark) in [(390., false), (790., true), (1040., false)] {
        let ctx = Context::default();
        ctx.set_visuals(if dark {
            Visuals::dark()
        } else {
            Visuals::light()
        });
        let (tx, rx) = std::sync::mpsc::channel();
        let mut app = crate::ui::App::new(&ctx, rx);
        for i in 0..4 {
            if i == 1 {
                for (n, c) in healthy().into_iter().enumerate() {
                    tx.send((n, c)).unwrap();
                }
            }
            let mut raw = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 950.))),
                ..Default::default()
            };
            raw.viewports
                .get_mut(&ViewportId::ROOT)
                .unwrap()
                .native_pixels_per_point = Some(1.5);
            let out = ctx.run(raw, |ctx| {
                app.draw(ctx);
                ctx.fonts(|f| {
                    for letter in "ЄІЇҐєїіґйЩʼ’".chars() {
                        assert!(f.has_glyph(&FontId::proportional(16.), letter));
                    }
                });
            });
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
        }
    }
}

#[test]
fn health_log_preserves_missing_values_and_large_counts() {
    let mut d = Disk::default();
    assert!(apply_nvme(&[0; 127], &mut d).is_err());
    assert!(apply_nvme(&[0; 128], &mut d).is_err());
    assert!(apply_nvme(&[u32::MAX; 128], &mut d).is_err());
    assert_eq!(d.wear, None);
    let mut log = [0u32; 128];
    log[0] = 305 << 8;
    log[1] = 37 << 8;
    log[40] = 14;
    log[42] = 1;
    apply_nvme(&log, &mut d).unwrap();
    assert_eq!(d.temp, Some(32));
    assert_eq!(d.wear, Some(37));
    assert_eq!(d.media, Some((1u128 << 64) + 14));
    assert_eq!(disk(d).penalty, 30);
}

fn dell() -> Device {
    Device::detect("Dell Inc.", "Latitude 7320 Detachable", 32, 2)
}

#[test]
fn sata_sc311_and_incomplete_records() {
    let mut page = [0u8; 512];
    for (i, (id, current, raw)) in [
        (233, 2, 97),
        (194, 33, 33),
        (187, 253, 0),
        (198, 253, 0),
        (9, 99, 68),
        (12, 95, 18),
    ]
    .iter()
    .copied()
    .enumerate()
    {
        page[2 + i * 12] = id;
        page[5 + i * 12] = current;
        page[7 + i * 12] = raw;
    }
    page[511] = 0u8.wrapping_sub(page.iter().fold(0u8, |sum, v| sum.wrapping_add(*v)));
    let mut d = Disk {
        model: Some("SK hynix SC311 SATA 256GB".into()),
        ..Default::default()
    };
    assert!(crate::smart::apply_ata(&mut d, &page, "test"));
    assert_eq!(
        (d.wear, d.temp, d.hours, d.cycles),
        (Some(3), Some(33), Some(68), Some(18))
    );
    assert!(!d.sata.unwrap().errors());
    let mut unknown = Disk::default();
    assert!(crate::smart::apply_ata(&mut unknown, &page, "test"));
    assert_eq!(unknown.wear, None);
    page[7] = 4;
    assert!(!crate::smart::apply_ata(&mut unknown, &page, "test"));
    assert!(!crate::smart::apply_ata(&mut unknown, &[0; 512], "test"));
}
#[test]
fn general_device_has_no_dell_thresholds() {
    let laptop = Device::detect("Dell Inc.", "Latitude 5290", 10, 2);
    assert_eq!(laptop.kind_id, DeviceKind::Laptop);
    assert!(!laptop.dell);
    assert!(dell().dell);
    assert!(!Device::detect("Dell Inc.", "Latitude 7320", 10, 2).dell);
    let card = hardware(&laptop, Some("Intel Core i5-8350U".into()), Some(8 << 30));
    assert_eq!(card.level, Level::Ok);
    let text = report::render(&[card], &[false; 4], &laptop);
    assert!(text.contains("5290") && !text.contains("7320"));
    assert!(Device::detect("MSI", "MS-7A70", 3, 1).desktop);
    assert_eq!(Device::detect("Other", "Tab", 30, 2).kind_id, DeviceKind::Tablet);
}
#[test]
fn multilingual_uk_ru_en() {
    use crate::i18n::{set_lang, Lang};
    let prev = crate::i18n::lang();
    set_lang(Lang::En);
    assert_eq!(evaluate(&healthy()).title, "Safe to buy");
    assert_eq!(titles()[0], "Battery");
    assert!(report::render(&healthy(), &[true, false, false, false], &dell()).contains("Pre-purchase inspection report"));
    set_lang(Lang::Ru);
    assert_eq!(evaluate(&healthy()).title, "Можно смело брать");
    assert_eq!(titles()[1], "Накопитель");
    assert!(report::render(&healthy(), &[true, false, false, false], &dell()).contains("Отчёт о проверке"));
    set_lang(Lang::Uk);
    assert_eq!(evaluate(&healthy()).title, "Можна сміливо брати");
    assert_eq!(titles()[1], "Накопичувач");
    set_lang(prev);
}
#[cfg(windows)]
#[test]
#[ignore = "Local Windows integration check"]
fn local_windows_diagnostics() {
    let device = crate::diagnostics::identify();
    println!("{device:?}");
    let rx = crate::diagnostics::start(&device);
    for _ in 0..6 {
        let (i, c) = rx.recv_timeout(std::time::Duration::from_secs(30)).unwrap();
        println!("{i}: {} admin={}", c.summary, c.needs_admin);
        if matches!(i, 1 | 5) {
            println!("{:?}", c.details);
        }
    }
}
