use crate::{i18n::t, model::*};
use std::{fmt::Write, io, path::PathBuf};
pub fn render(cards: &[Card], manual: &[bool; 4], device: &Device) -> String {
    let verdict = evaluate(cards);
    let mut out = format!(
        "\u{feff}CHECKSTATE by Sen1ireeshk0\n{}\n\n",
        t(
            "Звіт про перевірку перед покупкою",
            "Отчёт о проверке перед покупкой",
            "Pre-purchase inspection report",
        )
    );
    let _ = writeln!(
        out,
        "{} · {}\n{} · {}",
        device.kind(),
        device.name,
        t("Профіль", "Профиль", "Profile"),
        device.profile()
    );
    if verdict.blocked {
        let _ = writeln!(out, "{}", alert());
    }
    let _ = writeln!(
        out,
        "{} / 100{} · {}\n{} — {}",
        verdict.score,
        if verdict.incomplete {
            t(" (попередньо)", " (предварительно)", " (preliminary)")
        } else {
            ""
        },
        verdict.title,
        t("Зауважень", "Замечаний", "Issues"),
        verdict.count
    );
    for (title, c) in titles().iter().zip(cards) {
        let _ = writeln!(out, "\n{title}  [{}]\n{}", c.level.name(), c.summary);
        for n in &c.notes {
            let _ = writeln!(out, "  ! {n}");
        }
        for line in &c.details {
            let _ = writeln!(out, "  {line}");
        }
    }
    let _ = writeln!(
        out,
        "\n{}",
        t("Перевірити руками", "Проверить вручную", "Manual checks")
    );
    for (label, done) in device.checks().iter().zip(manual) {
        let _ = writeln!(out, "[{}] {label}", if *done { "x" } else { " " });
    }
    let _ = writeln!(
        out,
        "\n{}\n{}",
        limit(),
        t(
            "Порожня позначка означає, що перевірку не підтверджено. Ручні перевірки не входять до балів.",
            "Пустая отметка означает, что проверка не подтверждена. Ручные проверки не влияют на баллы.",
            "An empty box means the check was not confirmed. Manual checks do not affect the score.",
        )
    );
    out.replace("\r\n", "\n").replace('\n', "\r\n")
}
pub fn save(contents: String) -> io::Result<PathBuf> {
    let path = std::env::current_exe()?.with_file_name("checkstate_report.txt");
    std::fs::write(&path, contents)?;
    Ok(path)
}
