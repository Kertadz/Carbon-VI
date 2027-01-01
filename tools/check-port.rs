//! Offline read-only diagnostics for Windows. No DLL loading or registry writes.
use std::{env, fs, io::{self, IsTerminal, Read, Seek, SeekFrom, Write}, path::{Path, PathBuf}};

// A consumer may stop reading before the end of the report.
macro_rules! report_line {
    ($($arg:tt)*) => {{
        if let Err(error) = writeln!(io::stdout().lock(), $($arg)*) {
            if error.kind() == io::ErrorKind::BrokenPipe { std::process::exit(0); }
            eprintln!("Не удалось вывести отчёт: {error}");
            std::process::exit(1);
        }
    }};
}

const PORTS: &[(&str,&str)] = &[
    ("vodka-continued.exe","VODKA Continued"), ("vodka.exe","VODKA"),
    ("tequila.exe","Tequila"), ("native/tequila.exe","Tequila Native"),
    ("suspect.exe","Suspect"), ("suspect-classic.exe","Suspect Classic"),
    ("suspect-native.exe","Suspect Native"), ("larp.exe","LARP"),
];

fn port(root: &Path) -> Option<&'static str> {
    PORTS.iter().find(|(file,_)|root.join(file).is_file()).map(|(_,name)|*name)
        .or_else(|| (root.ends_with("Suspect") ||
            (root.join("launcher/config.json").is_file() && root.join("versions").is_dir()))
            .then_some("Suspect"))
}

fn discover(roots: &[PathBuf], known: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut paths = known;
    for base in roots {
        let Ok(entries) = fs::read_dir(base) else {continue};
        for e in entries.flatten() {
            if !e.file_type().is_ok_and(|t|t.is_dir()) {continue;}
            let root = e.path();
            let mods = root.join("mods");
            if mods.is_dir() && (port(&root).is_some() || mods.join("CarbonVI.asi").is_file()
                || mods.join("CarbonVI-Light.asi").is_file()) { paths.push(mods); }
        }
    }
    let mut seen = std::collections::HashSet::new();
    paths.retain(|p| p.is_dir() && seen.insert(p.to_string_lossy().replace('/', "\\").to_lowercase()));
    paths
}

fn tail(path: &Path) -> String {
    let Ok(mut f) = fs::File::open(path) else { return String::new() };
    let Ok(meta) = f.metadata() else {return String::new()};
    if !meta.is_file() || f.seek(SeekFrom::Start(meta.len().saturating_sub(65536))).is_err() {
        return String::new();
    }
    let mut bytes = Vec::new();
    let _ = f.take(65536).read_to_end(&mut bytes);
    String::from_utf8_lossy(&bytes).into_owned()
}

fn problems(mods: &Path) -> Vec<String> {
    let mut issues = vec![];
    let full = mods.join("CarbonVI.asi").is_file();
    let light = mods.join("CarbonVI-Light.asi").is_file();
    if full == light {
        issues.push(if full {"Оставьте только одну сборку Carbon VI."} else {"Распакуйте один архив Carbon VI в эту папку."}.into());
    }
    if full {
        for file in ["player.enabled","CarbonVI.toml","VISE/vise_core.dll","VISE/vise.ini",
            "VISE/plugins/carbon_vi.asi","VISE/plugins/vise-luau.asi","VISE/scripts/carbon_vi.luau",
            "VISE/profiles/1.0.2.1.json","VISE/profiles/natives.1.0.2.1.json"] {
            if !mods.join("CarbonVI").join(file).is_file() {issues.push(format!("Нет CarbonVI/{file}. Распакуйте полный архив."));}
        }
    }
    for file in ["vi_radio.asi","vi_radio.dll","yandex_radio.asi","yandex_radio.dll","spotifyradio.asi","spotify_radio.asi","CarbonVI.dll"] {
        if mods.join(file).is_file() {issues.push(format!("Проверьте, отключён ли второй радиомод {file}."));}
    }
    issues
}

fn phone_status(log: &str) -> &'static str {
    if log.trim().is_empty() {
        return "[MISSING] Нет данных VISE. Запустите игру и откройте телефон.";
    }
    let session = log.rsplit("bootstrap started").next().unwrap_or_default();
    if session.contains("signature mismatch phone.lock") {
        return "[LOCK] Конфликт phone.lock. В Suspect Classic закройте игру и лаунчер, затем запустите Start-Suspect-VISE.cmd.";
    }
    for line in session.lines().rev() {
        if line.contains("Carbon VI: frame drawn to the phone texture") {
            return "[GLASS] Плеер отрисован на текстуре телефона.";
        }
        if line.contains("Carbon VI: frame drawn via VISE screen_rect") {
            return "[PANEL] Плеер в области экрана VISE. Для 3D-телефона выберите Portable с Phone Glass.";
        }
        if line.contains("Carbon VI: phone texture was not available") || line.contains("Carbon VI: drawing player failed") {
            return "[DRAW] Не удалось вывести плеер на телефон. Проверьте комплект VISE.";
        }
        if line.contains("Carbon VI: phone app registered") {
            return "[READY] Приложение зарегистрировано. Откройте его с иконки телефона.";
        }
        if line.contains("phone=unavailable") || line.contains("phone app registration failed") {
            return "[UNAVAILABLE] Телефон недоступен. Проверьте порт и второй экземпляр VISE.";
        }
    }
    "[PENDING] В конце журнала нет подтверждения запуска приложения."
}

fn report(mods: &Path) {
    let name = port(mods.parent().unwrap_or(mods)).unwrap_or("Другой порт");
    report_line!("\n{name}   {}", mods.display());
    let full = mods.join("CarbonVI.asi").is_file();
    let marker = if full {"CarbonVI/player.enabled"} else {"CarbonVI-Light/edition.txt"};
    if let Some(line) = tail(&mods.join(marker)).lines().next().filter(|s|s.starts_with("Carbon VI ")) {
        report_line!("  {line}");
    }
    let issues = problems(mods);
    if issues.is_empty() {report_line!("  Основные файлы на месте.");}
    for issue in issues {report_line!("  ! {issue}");}
    let log = tail(&mods.join(if full {"CarbonVI/CarbonVI.log"} else {"CarbonVI-Light.log"}));
    let events: Vec<_> = log.lines().rev().take_while(|s|!s.ends_with(" started") || !s.contains("Carbon VI "))
        .filter(|s|s.contains("Carbon VI [")).take(6).collect();
    for event in events.iter().rev() {report_line!("  {event}");}
    if full {
        let vise = tail(&mods.join("CarbonVI/VISE/vise.log"));
        report_line!("  {}", phone_status(&vise));
    }
}

fn main() {
    if env::args_os().nth(1).is_some_and(|arg| arg == "--phone") {
        let log = env::current_exe().ok().and_then(|exe| {
            exe.parent().map(|dir| tail(&dir.join("VISE/vise.log")))
        }).unwrap_or_default();
        report_line!("{}", phone_status(&log));
        return;
    }
    report_line!("Carbon VI {}  •  Файлы и события последнего запуска. Версия игры проверяется внутри игры.",env!("CARGO_PKG_VERSION"));
    let mut roots = vec![PathBuf::from("C:/Games"),PathBuf::from("D:/Games")];
    let mut known = Vec::new();
    if let Ok(exe) = env::current_exe() {
        if let Some(mods) = exe.parent().and_then(Path::parent)
            .filter(|p|p.file_name().is_some_and(|n|n.eq_ignore_ascii_case("mods"))) {
            known.push(mods.to_owned());
        }
    }
    if let Some(home) = env::var_os("USERPROFILE").map(PathBuf::from) {
        roots.extend([home.join("Desktop"),home.join("Games")]);
        known.push(home.join("AppData/Local/Suspect/mods"));
    }
    if let Some(local) = env::var_os("LOCALAPPDATA") {known.push(PathBuf::from(local).join("Suspect/mods"));}
    if let Some(home) = env::var_os("SUSPECT_HOME").map(PathBuf::from).filter(|p| p.is_absolute()) {
        known.push(home.join("mods"));
    }
    for path in env::args_os().skip(1).map(PathBuf::from) {
        known.push(if path.join("mods").is_dir() {path.join("mods")} else {path});
    }
    let paths = discover(&roots, known);
    if paths.is_empty() {report_line!("Папка mods не найдена. Перетащите её на Check-Carbon-VI.exe.");}
    for path in paths {report(&path);}
    if io::stdin().is_terminal() { report_line!("\nEnter — закрыть"); let _ = io::stdin().read_line(&mut String::new()); }
}

#[test]
fn diagnose_latest_phone_session() {
    let lock = "signature mismatch phone.lock at +0x00004B40\nphone=unavailable";
    assert!(phone_status(lock).starts_with("[LOCK]"));
    let ready = format!("{lock}\nvise_core bootstrap started\nCarbon VI: phone app registered, id=1");
    assert!(phone_status(&ready).starts_with("[READY]"));
    for (event, status) in [
        ("frame drawn to the phone texture", "[GLASS]"),
        ("frame drawn via VISE screen_rect", "[PANEL]"),
        ("phone texture was not available", "[DRAW]"),
        ("phone app registration failed", "[UNAVAILABLE]"),
    ] {
        assert!(phone_status(&format!("{ready}\nCarbon VI: {event}")).starts_with(status));
    }
    assert!(phone_status(&format!("{ready}\nbootstrap started")).starts_with("[PENDING]"));
    assert!(phone_status("").starts_with("[MISSING]"));
}

#[test]
fn discovery_is_shallow_and_reports_conflicting_radios() {
    let root = env::temp_dir().join(format!("carbon-check-{}",std::process::id()));
    let mods = root.join("port/mods");
    fs::create_dir_all(mods.join("backup")).unwrap();
    fs::write(root.join("port/tequila.exe"), []).unwrap();
    fs::write(mods.join("CarbonVI-Light.asi"), []).unwrap();
    fs::write(mods.join("backup/vi_radio.asi"), []).unwrap();
    assert_eq!(discover(&[root.clone()],vec![mods.clone()]),vec![mods.clone()]);
    assert!(problems(&mods).is_empty());
    fs::write(mods.join("yandex_radio.asi"), []).unwrap();
    assert_eq!(problems(&mods).len(),1);
    fs::remove_dir_all(root).unwrap();
}
