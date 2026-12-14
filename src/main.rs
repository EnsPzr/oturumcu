//! oturumcu — Claude Code oturumlarını listeleyen, yazışmayı okutan ve seçileni açan TUI.

mod convo;
mod i18n;
mod scan;
mod ui;

use std::path::PathBuf;

fn claude_dir() -> PathBuf {
    if let Ok(d) = std::env::var("CLAUDE_CONFIG_DIR")
        && !d.is_empty() {
            return PathBuf::from(d);
        }
    dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")).join(".claude")
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let all = args.iter().any(|a| a == "-a" || a == "--all");
    let lang = args
        .iter()
        .position(|a| a == "--lang")
        .and_then(|i| args.get(i + 1))
        .map(String::as_str)
        .or_else(|| args.iter().find_map(|a| a.strip_prefix("--lang=")));
    i18n::set(i18n::detect(lang));
    let tr = i18n::t();

    if args.iter().any(|a| a == "-V" || a == "--version") {
        println!("oturumcu {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{}\n", tr.help);
        let langs: Vec<String> = i18n::LANGS.iter().map(|l| format!("{} ({})", l.code, l.name)).collect();
        println!("--lang: {}", langs.join(", "));
        return;
    }

    let root = claude_dir().join("projects");
    let sessions = scan::scan(&root, all);

    if args.iter().any(|a| a == "-l" || a == "--list") {
        for s in &sessions {
            println!("{}  {:<28}  {}", s.id, scan::short_path(&s.cwd), s.title);
        }
        return;
    }

    // Hata ayıklama: --dump <id-öneki> [genişlik] → yazışmayı düz metin bas.
    if let Some(i) = args.iter().position(|a| a == "--dump") {
        let pre = args.get(i + 1).map(String::as_str).unwrap_or("");
        let width = args.get(i + 2).and_then(|w| w.parse().ok()).unwrap_or(100);
        let Some(s) = sessions.iter().find(|s| s.id.starts_with(pre)) else {
            eprintln!("oturum yok: {pre}");
            std::process::exit(1);
        };
        let t = std::time::Instant::now();
        let blocks = convo::load(&s.path).unwrap_or_default();
        let lines = convo::render(&blocks, width, args.iter().any(|a| a == "-t"));
        for l in &lines {
            println!("{l}");
        }
        eprintln!("{} blok, {} satır, {:?}", blocks.len(), lines.len(), t.elapsed());
        return;
    }

    if sessions.is_empty() {
        eprintln!("{}", i18n::fill(tr.no_sessions, &[("path", &root.display().to_string())]));
        std::process::exit(1);
    }

    match ui::run(sessions) {
        Ok(Some(s)) => resume(&s.cwd, &s.id),
        Ok(None) => {}
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    }
}

/// Seçilen oturumun klasörüne geçip `claude --resume <id>` çalıştırır.
fn resume(cwd: &str, id: &str) {
    let dir = PathBuf::from(cwd);
    if !dir.is_dir() {
        eprintln!("{}", i18n::fill(i18n::t().dir_missing, &[("path", cwd)]));
        std::process::exit(1);
    }
    println!("→ {cwd}\n→ claude --resume {id}\n");

    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        let err = std::process::Command::new("claude")
            .args(["--resume", id])
            .current_dir(&dir)
            .exec();
        eprintln!("{}", i18n::fill(i18n::t().launch_failed, &[("err", &err.to_string())]));
        std::process::exit(1);
    }

    #[cfg(not(unix))]
    {
        // Windows'ta exec yok: alt süreç olarak çalıştır, bitince aynı kodla çık.
        // npm kurulumu claude.cmd, native kurulum claude.exe verir.
        let mut last_err = None;
        for prog in ["claude", "claude.cmd", "claude.exe"] {
            match std::process::Command::new(prog)
                .args(["--resume", id])
                .current_dir(&dir)
                .status()
            {
                Ok(st) => std::process::exit(st.code().unwrap_or(0)),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => last_err = Some(e),
                Err(e) => {
                    last_err = Some(e);
                    break;
                }
            }
        }
        let err = last_err.map(|e| e.to_string()).unwrap_or_default();
        eprintln!("{}", i18n::fill(i18n::t().launch_failed, &[("err", &err)]));
        std::process::exit(1);
    }
}
