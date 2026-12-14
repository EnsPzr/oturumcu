//! Arayüz metinleri. Dil; --lang, OTURUMCU_LANG ya da sistem dilinden seçilir.
//! Şablonlardaki {n}, {size}, {path}, {err} yerleri `fill` ile doldurulur.

pub struct Tr {
    pub code: &'static str,
    pub name: &'static str,
    pub help: &'static str,
    pub sessions: &'static str,
    pub results: &'static str,
    pub you: &'static str,
    pub folder: &'static str,
    pub session: &'static str,
    pub no_match: &'static str,
    pub no_messages: &'static str,
    pub loading: &'static str,
    pub read_error: &'static str,
    pub truncated: &'static str,
    pub image: &'static str,
    pub just_now: &'static str,
    pub mins_ago: &'static str,
    pub hours_ago: &'static str,
    pub yesterday: &'static str,
    pub days_ago: &'static str,
    pub k_select: &'static str,
    pub k_panel: &'static str,
    pub k_scroll: &'static str,
    pub k_ends: &'static str,
    pub k_search: &'static str,
    pub k_tools_show: &'static str,
    pub k_tools_hide: &'static str,
    pub k_open: &'static str,
    pub k_quit: &'static str,
    pub k_type: &'static str,
    pub k_filter: &'static str,
    pub k_ok: &'static str,
    pub k_clear: &'static str,
    pub no_sessions: &'static str,
    pub dir_missing: &'static str,
    pub launch_failed: &'static str,
}

static CURRENT: std::sync::OnceLock<&'static Tr> = std::sync::OnceLock::new();

/// Etkin dil (ayarlanmadıysa İngilizce).
pub fn t() -> &'static Tr {
    CURRENT.get().copied().unwrap_or(&EN)
}

pub fn set(tr: &'static Tr) {
    let _ = CURRENT.set(tr);
}

pub const LANGS: &[&Tr] = &[
    &EN, &TR, &DE, &FR, &ES, &IT, &PT, &NL, &PL, &RU, &UK, &ZH, &JA, &KO, &AR, &ID,
];

/// "tr-TR", "pt_BR.UTF-8", "zh-Hans-CN" gibi bir koddan çeviri seçer.
pub fn pick(code: &str) -> Option<&'static Tr> {
    let base = code
        .split(['-', '_', '.', '@'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    LANGS.iter().copied().find(|t| t.code == base)
}

pub fn detect(arg: Option<&str>) -> &'static Tr {
    if let Some(t) = arg.and_then(pick) {
        return t;
    }
    if let Some(t) = std::env::var("OTURUMCU_LANG").ok().as_deref().and_then(pick) {
        return t;
    }
    if let Some(t) = sys_locale::get_locale().as_deref().and_then(pick) {
        return t;
    }
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Some(t) = std::env::var(var).ok().as_deref().and_then(pick) {
            return t;
        }
    }
    &EN
}

/// `{key}` yerlerini doldurur.
pub fn fill(tpl: &str, pairs: &[(&str, &str)]) -> String {
    let mut s = tpl.to_string();
    for (k, v) in pairs {
        s = s.replace(&format!("{{{k}}}"), v);
    }
    s
}

pub static EN: Tr = Tr {
    code: "en",
    name: "English",
    help: "oturumcu — Claude Code session browser\n\n\
Usage: oturumcu [options]\n\n  \
-a, --all          also show claude-mem observer and temp-folder sessions\n  \
-l, --list         print the list without opening the TUI\n      \
--lang <code>  interface language (en, tr, de, …)\n  \
-V, --version      print version\n  \
-h, --help         this help\n\n\
Keys: ↑↓ select · Tab/←→ panel · PgUp/PgDn/mouse wheel scroll · g/G top/bottom\n      \
/ search · t tool details · Enter open session · q quit",
    sessions: "{n} sessions",
    results: "{n} results",
    you: "You",
    folder: "folder",
    session: "session",
    no_match: "No matching sessions.",
    no_messages: "(no messages)",
    loading: "Loading… ({size})",
    read_error: "Could not read: {err}",
    truncated: "… (truncated, {n} lines in total)",
    image: "[image]",
    just_now: "just now",
    mins_ago: "{n} min ago",
    hours_ago: "{n} h ago",
    yesterday: "yesterday",
    days_ago: "{n} days ago",
    k_select: "select",
    k_panel: "panel",
    k_scroll: "scroll",
    k_ends: "top/end",
    k_search: "search",
    k_tools_show: "show tools",
    k_tools_hide: "hide tools",
    k_open: "open session",
    k_quit: "quit",
    k_type: "type",
    k_filter: "to filter",
    k_ok: "done",
    k_clear: "clear",
    no_sessions: "No sessions found in {path}",
    dir_missing: "This folder no longer exists: {path}",
    launch_failed: "Could not start claude: {err}",
};

pub static TR: Tr = Tr {
    code: "tr",
    name: "Türkçe",
    help: "oturumcu — Claude Code oturum gezgini\n\n\
Kullanım: oturumcu [seçenekler]\n\n  \
-a, --all          claude-mem gözlemci ve geçici klasör oturumlarını da göster\n  \
-l, --list         TUI açmadan listeyi yazdır\n      \
--lang <kod>   arayüz dili (en, tr, de, …)\n  \
-V, --version      sürümü yazdır\n  \
-h, --help         bu yardım\n\n\
Tuşlar: ↑↓ seç · Tab/←→ panel · PgUp/PgDn/fare tekeri kaydır · g/G baş/son\n        \
/ ara · t araç ayrıntıları · Enter oturumu aç · q çık",
    sessions: "{n} oturum",
    results: "{n} sonuç",
    you: "Sen",
    folder: "klasör",
    session: "oturum",
    no_match: "Eşleşen oturum yok.",
    no_messages: "(mesaj yok)",
    loading: "Yükleniyor… ({size})",
    read_error: "Okunamadı: {err}",
    truncated: "… (kısaltıldı, toplam {n} satır)",
    image: "[görsel]",
    just_now: "az önce",
    mins_ago: "{n} dk önce",
    hours_ago: "{n} saat önce",
    yesterday: "dün",
    days_ago: "{n} gün önce",
    k_select: "seç",
    k_panel: "panel",
    k_scroll: "kaydır",
    k_ends: "baş/son",
    k_search: "ara",
    k_tools_show: "araçları göster",
    k_tools_hide: "araçları gizle",
    k_open: "oturumu aç",
    k_quit: "çık",
    k_type: "yaz",
    k_filter: "filtrele",
    k_ok: "tamam",
    k_clear: "temizle",
    no_sessions: "Oturum bulunamadı: {path}",
    dir_missing: "Bu klasör artık yok: {path}",
    launch_failed: "claude başlatılamadı: {err}",
};

pub static DE: Tr = Tr {
    code: "de",
    name: "Deutsch",
    help: "oturumcu — Browser für Claude-Code-Sitzungen\n\n\
Aufruf: oturumcu [Optionen]\n\n  \
-a, --all          auch claude-mem-Beobachter- und Temp-Ordner-Sitzungen zeigen\n  \
-l, --list         nur die Liste ausgeben, ohne TUI\n      \
--lang <Code>  Sprache der Oberfläche (en, tr, de, …)\n  \
-V, --version      Version ausgeben\n  \
-h, --help         diese Hilfe\n\n\
Tasten: ↑↓ wählen · Tab/←→ Bereich · PgUp/PgDn/Mausrad scrollen · g/G Anfang/Ende\n        \
/ suchen · t Werkzeugdetails · Enter Sitzung öffnen · q beenden",
    sessions: "{n} Sitzungen",
    results: "{n} Treffer",
    you: "Du",
    folder: "Ordner",
    session: "Sitzung",
    no_match: "Keine passenden Sitzungen.",
    no_messages: "(keine Nachrichten)",
    loading: "Wird geladen… ({size})",
    read_error: "Konnte nicht gelesen werden: {err}",
    truncated: "… (gekürzt, insgesamt {n} Zeilen)",
    image: "[Bild]",
    just_now: "gerade eben",
    mins_ago: "vor {n} Min.",
    hours_ago: "vor {n} Std.",
    yesterday: "gestern",
    days_ago: "vor {n} Tagen",
    k_select: "wählen",
    k_panel: "Bereich",
    k_scroll: "scrollen",
    k_ends: "Anfang/Ende",
    k_search: "suchen",
    k_tools_show: "Werkzeuge zeigen",
    k_tools_hide: "Werkzeuge ausblenden",
    k_open: "Sitzung öffnen",
    k_quit: "beenden",
    k_type: "tippen",
    k_filter: "zum Filtern",
    k_ok: "fertig",
    k_clear: "leeren",
    no_sessions: "Keine Sitzungen gefunden in {path}",
    dir_missing: "Dieser Ordner existiert nicht mehr: {path}",
    launch_failed: "claude konnte nicht gestartet werden: {err}",
};

pub static FR: Tr = Tr {
    code: "fr",
    name: "Français",
    help: "oturumcu — navigateur de sessions Claude Code\n\n\
Usage : oturumcu [options]\n\n  \
-a, --all          afficher aussi les sessions claude-mem et des dossiers temporaires\n  \
-l, --list         afficher la liste sans ouvrir l'interface\n      \
--lang <code>  langue de l'interface (en, tr, de, …)\n  \
-V, --version      afficher la version\n  \
-h, --help         cette aide\n\n\
Touches : ↑↓ choisir · Tab/←→ panneau · PgUp/PgDn/molette défiler · g/G début/fin\n          \
/ chercher · t détails des outils · Entrée ouvrir la session · q quitter",
    sessions: "{n} sessions",
    results: "{n} résultats",
    you: "Vous",
    folder: "dossier",
    session: "session",
    no_match: "Aucune session correspondante.",
    no_messages: "(aucun message)",
    loading: "Chargement… ({size})",
    read_error: "Lecture impossible : {err}",
    truncated: "… (tronqué, {n} lignes au total)",
    image: "[image]",
    just_now: "à l'instant",
    mins_ago: "il y a {n} min",
    hours_ago: "il y a {n} h",
    yesterday: "hier",
    days_ago: "il y a {n} jours",
    k_select: "choisir",
    k_panel: "panneau",
    k_scroll: "défiler",
    k_ends: "début/fin",
    k_search: "chercher",
    k_tools_show: "afficher les outils",
    k_tools_hide: "masquer les outils",
    k_open: "ouvrir la session",
    k_quit: "quitter",
    k_type: "tapez",
    k_filter: "pour filtrer",
    k_ok: "valider",
    k_clear: "effacer",
    no_sessions: "Aucune session trouvée dans {path}",
    dir_missing: "Ce dossier n'existe plus : {path}",
    launch_failed: "Impossible de lancer claude : {err}",
};

pub static ES: Tr = Tr {
    code: "es",
    name: "Español",
    help: "oturumcu — explorador de sesiones de Claude Code\n\n\
Uso: oturumcu [opciones]\n\n  \
-a, --all          mostrar también sesiones de claude-mem y de carpetas temporales\n  \
-l, --list         imprimir la lista sin abrir la interfaz\n      \
--lang <código> idioma de la interfaz (en, tr, de, …)\n  \
-V, --version      mostrar la versión\n  \
-h, --help         esta ayuda\n\n\
Teclas: ↑↓ elegir · Tab/←→ panel · RePág/AvPág/rueda desplazar · g/G inicio/final\n        \
/ buscar · t detalles de herramientas · Intro abrir sesión · q salir",
    sessions: "{n} sesiones",
    results: "{n} resultados",
    you: "Tú",
    folder: "carpeta",
    session: "sesión",
    no_match: "No hay sesiones que coincidan.",
    no_messages: "(sin mensajes)",
    loading: "Cargando… ({size})",
    read_error: "No se pudo leer: {err}",
    truncated: "… (recortado, {n} líneas en total)",
    image: "[imagen]",
    just_now: "ahora mismo",
    mins_ago: "hace {n} min",
    hours_ago: "hace {n} h",
    yesterday: "ayer",
    days_ago: "hace {n} días",
    k_select: "elegir",
    k_panel: "panel",
    k_scroll: "desplazar",
    k_ends: "inicio/final",
    k_search: "buscar",
    k_tools_show: "mostrar herramientas",
    k_tools_hide: "ocultar herramientas",
    k_open: "abrir sesión",
    k_quit: "salir",
    k_type: "escribe",
    k_filter: "para filtrar",
    k_ok: "listo",
    k_clear: "borrar",
    no_sessions: "No se encontraron sesiones en {path}",
    dir_missing: "Esta carpeta ya no existe: {path}",
    launch_failed: "No se pudo iniciar claude: {err}",
};

pub static IT: Tr = Tr {
    code: "it",
    name: "Italiano",
    help: "oturumcu — browser delle sessioni di Claude Code\n\n\
Uso: oturumcu [opzioni]\n\n  \
-a, --all          mostra anche le sessioni di claude-mem e delle cartelle temporanee\n  \
-l, --list         stampa l'elenco senza aprire l'interfaccia\n      \
--lang <codice> lingua dell'interfaccia (en, tr, de, …)\n  \
-V, --version      mostra la versione\n  \
-h, --help         questo aiuto\n\n\
Tasti: ↑↓ scegli · Tab/←→ pannello · PgSu/PgGiù/rotella scorri · g/G inizio/fine\n       \
/ cerca · t dettagli strumenti · Invio apri sessione · q esci",
    sessions: "{n} sessioni",
    results: "{n} risultati",
    you: "Tu",
    folder: "cartella",
    session: "sessione",
    no_match: "Nessuna sessione corrispondente.",
    no_messages: "(nessun messaggio)",
    loading: "Caricamento… ({size})",
    read_error: "Impossibile leggere: {err}",
    truncated: "… (troncato, {n} righe in totale)",
    image: "[immagine]",
    just_now: "proprio ora",
    mins_ago: "{n} min fa",
    hours_ago: "{n} h fa",
    yesterday: "ieri",
    days_ago: "{n} giorni fa",
    k_select: "scegli",
    k_panel: "pannello",
    k_scroll: "scorri",
    k_ends: "inizio/fine",
    k_search: "cerca",
    k_tools_show: "mostra strumenti",
    k_tools_hide: "nascondi strumenti",
    k_open: "apri sessione",
    k_quit: "esci",
    k_type: "digita",
    k_filter: "per filtrare",
    k_ok: "fatto",
    k_clear: "cancella",
    no_sessions: "Nessuna sessione trovata in {path}",
    dir_missing: "Questa cartella non esiste più: {path}",
    launch_failed: "Impossibile avviare claude: {err}",
};

pub static PT: Tr = Tr {
    code: "pt",
    name: "Português",
    help: "oturumcu — navegador de sessões do Claude Code\n\n\
Uso: oturumcu [opções]\n\n  \
-a, --all          mostrar também sessões do claude-mem e de pastas temporárias\n  \
-l, --list         imprimir a lista sem abrir a interface\n      \
--lang <código> idioma da interface (en, tr, de, …)\n  \
-V, --version      mostrar a versão\n  \
-h, --help         esta ajuda\n\n\
Teclas: ↑↓ escolher · Tab/←→ painel · PgUp/PgDn/roda rolar · g/G início/fim\n        \
/ buscar · t detalhes das ferramentas · Enter abrir sessão · q sair",
    sessions: "{n} sessões",
    results: "{n} resultados",
    you: "Você",
    folder: "pasta",
    session: "sessão",
    no_match: "Nenhuma sessão corresponde.",
    no_messages: "(sem mensagens)",
    loading: "Carregando… ({size})",
    read_error: "Não foi possível ler: {err}",
    truncated: "… (cortado, {n} linhas no total)",
    image: "[imagem]",
    just_now: "agora mesmo",
    mins_ago: "há {n} min",
    hours_ago: "há {n} h",
    yesterday: "ontem",
    days_ago: "há {n} dias",
    k_select: "escolher",
    k_panel: "painel",
    k_scroll: "rolar",
    k_ends: "início/fim",
    k_search: "buscar",
    k_tools_show: "mostrar ferramentas",
    k_tools_hide: "ocultar ferramentas",
    k_open: "abrir sessão",
    k_quit: "sair",
    k_type: "digite",
    k_filter: "para filtrar",
    k_ok: "ok",
    k_clear: "limpar",
    no_sessions: "Nenhuma sessão encontrada em {path}",
    dir_missing: "Esta pasta não existe mais: {path}",
    launch_failed: "Não foi possível iniciar o claude: {err}",
};

pub static NL: Tr = Tr {
    code: "nl",
    name: "Nederlands",
    help: "oturumcu — browser voor Claude Code-sessies\n\n\
Gebruik: oturumcu [opties]\n\n  \
-a, --all          ook claude-mem- en tijdelijke-mapsessies tonen\n  \
-l, --list         alleen de lijst tonen, zonder TUI\n      \
--lang <code>  taal van de interface (en, tr, de, …)\n  \
-V, --version      versie tonen\n  \
-h, --help         deze hulp\n\n\
Toetsen: ↑↓ kiezen · Tab/←→ paneel · PgUp/PgDn/muiswiel scrollen · g/G begin/eind\n         \
/ zoeken · t tooldetails · Enter sessie openen · q stoppen",
    sessions: "{n} sessies",
    results: "{n} resultaten",
    you: "Jij",
    folder: "map",
    session: "sessie",
    no_match: "Geen overeenkomende sessies.",
    no_messages: "(geen berichten)",
    loading: "Laden… ({size})",
    read_error: "Kon niet lezen: {err}",
    truncated: "… (ingekort, {n} regels in totaal)",
    image: "[afbeelding]",
    just_now: "zojuist",
    mins_ago: "{n} min geleden",
    hours_ago: "{n} uur geleden",
    yesterday: "gisteren",
    days_ago: "{n} dagen geleden",
    k_select: "kiezen",
    k_panel: "paneel",
    k_scroll: "scrollen",
    k_ends: "begin/eind",
    k_search: "zoeken",
    k_tools_show: "tools tonen",
    k_tools_hide: "tools verbergen",
    k_open: "sessie openen",
    k_quit: "stoppen",
    k_type: "typ",
    k_filter: "om te filteren",
    k_ok: "klaar",
    k_clear: "wissen",
    no_sessions: "Geen sessies gevonden in {path}",
    dir_missing: "Deze map bestaat niet meer: {path}",
    launch_failed: "Kon claude niet starten: {err}",
};

pub static PL: Tr = Tr {
    code: "pl",
    name: "Polski",
    help: "oturumcu — przeglądarka sesji Claude Code\n\n\
Użycie: oturumcu [opcje]\n\n  \
-a, --all          pokaż też sesje claude-mem i folderów tymczasowych\n  \
-l, --list         wypisz listę bez otwierania interfejsu\n      \
--lang <kod>   język interfejsu (en, tr, de, …)\n  \
-V, --version      pokaż wersję\n  \
-h, --help         ta pomoc\n\n\
Klawisze: ↑↓ wybór · Tab/←→ panel · PgUp/PgDn/kółko przewijanie · g/G początek/koniec\n          \
/ szukaj · t szczegóły narzędzi · Enter otwórz sesję · q wyjdź",
    sessions: "{n} sesji",
    results: "{n} wyników",
    you: "Ty",
    folder: "folder",
    session: "sesja",
    no_match: "Brak pasujących sesji.",
    no_messages: "(brak wiadomości)",
    loading: "Wczytywanie… ({size})",
    read_error: "Nie można odczytać: {err}",
    truncated: "… (skrócono, łącznie {n} wierszy)",
    image: "[obraz]",
    just_now: "przed chwilą",
    mins_ago: "{n} min temu",
    hours_ago: "{n} godz. temu",
    yesterday: "wczoraj",
    days_ago: "{n} dni temu",
    k_select: "wybór",
    k_panel: "panel",
    k_scroll: "przewiń",
    k_ends: "początek/koniec",
    k_search: "szukaj",
    k_tools_show: "pokaż narzędzia",
    k_tools_hide: "ukryj narzędzia",
    k_open: "otwórz sesję",
    k_quit: "wyjdź",
    k_type: "pisz",
    k_filter: "aby filtrować",
    k_ok: "gotowe",
    k_clear: "wyczyść",
    no_sessions: "Nie znaleziono sesji w {path}",
    dir_missing: "Ten folder już nie istnieje: {path}",
    launch_failed: "Nie można uruchomić claude: {err}",
};

pub static RU: Tr = Tr {
    code: "ru",
    name: "Русский",
    help: "oturumcu — просмотр сессий Claude Code\n\n\
Использование: oturumcu [параметры]\n\n  \
-a, --all          показывать также сессии claude-mem и временных папок\n  \
-l, --list         вывести список без интерфейса\n      \
--lang <код>   язык интерфейса (en, tr, de, …)\n  \
-V, --version      показать версию\n  \
-h, --help         эта справка\n\n\
Клавиши: ↑↓ выбор · Tab/←→ панель · PgUp/PgDn/колесо прокрутка · g/G начало/конец\n         \
/ поиск · t детали инструментов · Enter открыть сессию · q выход",
    sessions: "сессий: {n}",
    results: "найдено: {n}",
    you: "Вы",
    folder: "папка",
    session: "сессия",
    no_match: "Подходящих сессий нет.",
    no_messages: "(нет сообщений)",
    loading: "Загрузка… ({size})",
    read_error: "Не удалось прочитать: {err}",
    truncated: "… (сокращено, всего строк: {n})",
    image: "[изображение]",
    just_now: "только что",
    mins_ago: "{n} мин назад",
    hours_ago: "{n} ч назад",
    yesterday: "вчера",
    days_ago: "{n} дн. назад",
    k_select: "выбор",
    k_panel: "панель",
    k_scroll: "прокрутка",
    k_ends: "начало/конец",
    k_search: "поиск",
    k_tools_show: "показать инструменты",
    k_tools_hide: "скрыть инструменты",
    k_open: "открыть сессию",
    k_quit: "выход",
    k_type: "вводите",
    k_filter: "для фильтра",
    k_ok: "готово",
    k_clear: "очистить",
    no_sessions: "Сессии не найдены в {path}",
    dir_missing: "Этой папки больше нет: {path}",
    launch_failed: "Не удалось запустить claude: {err}",
};

pub static UK: Tr = Tr {
    code: "uk",
    name: "Українська",
    help: "oturumcu — перегляд сесій Claude Code\n\n\
Використання: oturumcu [параметри]\n\n  \
-a, --all          показувати також сесії claude-mem і тимчасових тек\n  \
-l, --list         вивести список без інтерфейсу\n      \
--lang <код>   мова інтерфейсу (en, tr, de, …)\n  \
-V, --version      показати версію\n  \
-h, --help         ця довідка\n\n\
Клавіші: ↑↓ вибір · Tab/←→ панель · PgUp/PgDn/коліщатко прокрутка · g/G початок/кінець\n         \
/ пошук · t деталі інструментів · Enter відкрити сесію · q вихід",
    sessions: "сесій: {n}",
    results: "знайдено: {n}",
    you: "Ви",
    folder: "тека",
    session: "сесія",
    no_match: "Відповідних сесій немає.",
    no_messages: "(немає повідомлень)",
    loading: "Завантаження… ({size})",
    read_error: "Не вдалося прочитати: {err}",
    truncated: "… (скорочено, усього рядків: {n})",
    image: "[зображення]",
    just_now: "щойно",
    mins_ago: "{n} хв тому",
    hours_ago: "{n} год тому",
    yesterday: "вчора",
    days_ago: "{n} дн. тому",
    k_select: "вибір",
    k_panel: "панель",
    k_scroll: "прокрутка",
    k_ends: "початок/кінець",
    k_search: "пошук",
    k_tools_show: "показати інструменти",
    k_tools_hide: "сховати інструменти",
    k_open: "відкрити сесію",
    k_quit: "вихід",
    k_type: "вводьте",
    k_filter: "для фільтра",
    k_ok: "готово",
    k_clear: "очистити",
    no_sessions: "Сесій не знайдено в {path}",
    dir_missing: "Цієї теки більше немає: {path}",
    launch_failed: "Не вдалося запустити claude: {err}",
};

pub static ZH: Tr = Tr {
    code: "zh",
    name: "简体中文",
    help: "oturumcu — Claude Code 会话浏览器\n\n\
用法: oturumcu [选项]\n\n  \
-a, --all          同时显示 claude-mem 观察者和临时文件夹会话\n  \
-l, --list         不打开界面，直接打印列表\n      \
--lang <代码>  界面语言 (en, tr, de, …)\n  \
-V, --version      显示版本\n  \
-h, --help         显示帮助\n\n\
按键: ↑↓ 选择 · Tab/←→ 切换面板 · PgUp/PgDn/滚轮 滚动 · g/G 顶部/底部\n      \
/ 搜索 · t 工具详情 · Enter 打开会话 · q 退出",
    sessions: "{n} 个会话",
    results: "{n} 个结果",
    you: "你",
    folder: "文件夹",
    session: "会话",
    no_match: "没有匹配的会话。",
    no_messages: "(没有消息)",
    loading: "加载中… ({size})",
    read_error: "无法读取: {err}",
    truncated: "… (已截断，共 {n} 行)",
    image: "[图片]",
    just_now: "刚刚",
    mins_ago: "{n} 分钟前",
    hours_ago: "{n} 小时前",
    yesterday: "昨天",
    days_ago: "{n} 天前",
    k_select: "选择",
    k_panel: "面板",
    k_scroll: "滚动",
    k_ends: "顶部/底部",
    k_search: "搜索",
    k_tools_show: "显示工具",
    k_tools_hide: "隐藏工具",
    k_open: "打开会话",
    k_quit: "退出",
    k_type: "输入",
    k_filter: "以筛选",
    k_ok: "完成",
    k_clear: "清除",
    no_sessions: "在 {path} 中没有找到会话",
    dir_missing: "该文件夹已不存在: {path}",
    launch_failed: "无法启动 claude: {err}",
};

pub static JA: Tr = Tr {
    code: "ja",
    name: "日本語",
    help: "oturumcu — Claude Code セッションブラウザ\n\n\
使い方: oturumcu [オプション]\n\n  \
-a, --all          claude-mem と一時フォルダのセッションも表示\n  \
-l, --list         画面を開かずに一覧を表示\n      \
--lang <コード> 表示言語 (en, tr, de, …)\n  \
-V, --version      バージョンを表示\n  \
-h, --help         このヘルプ\n\n\
キー: ↑↓ 選択 · Tab/←→ パネル切替 · PgUp/PgDn/ホイール スクロール · g/G 先頭/末尾\n      \
/ 検索 · t ツールの詳細 · Enter セッションを開く · q 終了",
    sessions: "{n} 件のセッション",
    results: "{n} 件",
    you: "あなた",
    folder: "フォルダ",
    session: "セッション",
    no_match: "一致するセッションはありません。",
    no_messages: "(メッセージなし)",
    loading: "読み込み中… ({size})",
    read_error: "読み込めません: {err}",
    truncated: "… (省略、全 {n} 行)",
    image: "[画像]",
    just_now: "たった今",
    mins_ago: "{n} 分前",
    hours_ago: "{n} 時間前",
    yesterday: "昨日",
    days_ago: "{n} 日前",
    k_select: "選択",
    k_panel: "パネル",
    k_scroll: "スクロール",
    k_ends: "先頭/末尾",
    k_search: "検索",
    k_tools_show: "ツールを表示",
    k_tools_hide: "ツールを隠す",
    k_open: "セッションを開く",
    k_quit: "終了",
    k_type: "入力して",
    k_filter: "絞り込み",
    k_ok: "完了",
    k_clear: "クリア",
    no_sessions: "{path} にセッションが見つかりません",
    dir_missing: "このフォルダはもう存在しません: {path}",
    launch_failed: "claude を起動できません: {err}",
};

pub static KO: Tr = Tr {
    code: "ko",
    name: "한국어",
    help: "oturumcu — Claude Code 세션 브라우저\n\n\
사용법: oturumcu [옵션]\n\n  \
-a, --all          claude-mem 관찰자 및 임시 폴더 세션도 표시\n  \
-l, --list         화면을 열지 않고 목록 출력\n      \
--lang <코드>  인터페이스 언어 (en, tr, de, …)\n  \
-V, --version      버전 출력\n  \
-h, --help         이 도움말\n\n\
키: ↑↓ 선택 · Tab/←→ 패널 전환 · PgUp/PgDn/휠 스크롤 · g/G 처음/끝\n    \
/ 검색 · t 도구 세부정보 · Enter 세션 열기 · q 종료",
    sessions: "세션 {n}개",
    results: "결과 {n}개",
    you: "나",
    folder: "폴더",
    session: "세션",
    no_match: "일치하는 세션이 없습니다.",
    no_messages: "(메시지 없음)",
    loading: "불러오는 중… ({size})",
    read_error: "읽을 수 없음: {err}",
    truncated: "… (생략됨, 총 {n}줄)",
    image: "[이미지]",
    just_now: "방금",
    mins_ago: "{n}분 전",
    hours_ago: "{n}시간 전",
    yesterday: "어제",
    days_ago: "{n}일 전",
    k_select: "선택",
    k_panel: "패널",
    k_scroll: "스크롤",
    k_ends: "처음/끝",
    k_search: "검색",
    k_tools_show: "도구 표시",
    k_tools_hide: "도구 숨기기",
    k_open: "세션 열기",
    k_quit: "종료",
    k_type: "입력",
    k_filter: "하여 필터",
    k_ok: "완료",
    k_clear: "지우기",
    no_sessions: "{path}에서 세션을 찾을 수 없습니다",
    dir_missing: "이 폴더는 더 이상 없습니다: {path}",
    launch_failed: "claude를 시작할 수 없음: {err}",
};

pub static AR: Tr = Tr {
    code: "ar",
    name: "العربية",
    help: "oturumcu — متصفح جلسات Claude Code\n\n\
الاستخدام: oturumcu [خيارات]\n\n  \
-a, --all          عرض جلسات claude-mem والمجلدات المؤقتة أيضًا\n  \
-l, --list         طباعة القائمة دون فتح الواجهة\n      \
--lang <رمز>   لغة الواجهة (en, tr, de, …)\n  \
-V, --version      عرض الإصدار\n  \
-h, --help         هذه المساعدة\n\n\
المفاتيح: ↑↓ اختيار · Tab/←→ اللوحة · PgUp/PgDn/عجلة الفأرة تمرير · g/G البداية/النهاية\n          \
/ بحث · t تفاصيل الأدوات · Enter فتح الجلسة · q خروج",
    sessions: "{n} جلسة",
    results: "{n} نتيجة",
    you: "أنت",
    folder: "المجلد",
    session: "الجلسة",
    no_match: "لا توجد جلسات مطابقة.",
    no_messages: "(لا رسائل)",
    loading: "جارٍ التحميل… ({size})",
    read_error: "تعذّرت القراءة: {err}",
    truncated: "… (مختصر، {n} سطرًا إجمالًا)",
    image: "[صورة]",
    just_now: "الآن",
    mins_ago: "قبل {n} د",
    hours_ago: "قبل {n} س",
    yesterday: "أمس",
    days_ago: "قبل {n} يوم",
    k_select: "اختيار",
    k_panel: "اللوحة",
    k_scroll: "تمرير",
    k_ends: "البداية/النهاية",
    k_search: "بحث",
    k_tools_show: "إظهار الأدوات",
    k_tools_hide: "إخفاء الأدوات",
    k_open: "فتح الجلسة",
    k_quit: "خروج",
    k_type: "اكتب",
    k_filter: "للتصفية",
    k_ok: "تم",
    k_clear: "مسح",
    no_sessions: "لم يُعثر على جلسات في {path}",
    dir_missing: "هذا المجلد لم يعد موجودًا: {path}",
    launch_failed: "تعذّر تشغيل claude: {err}",
};

pub static ID: Tr = Tr {
    code: "id",
    name: "Bahasa Indonesia",
    help: "oturumcu — penjelajah sesi Claude Code\n\n\
Penggunaan: oturumcu [opsi]\n\n  \
-a, --all          tampilkan juga sesi claude-mem dan folder sementara\n  \
-l, --list         cetak daftar tanpa membuka antarmuka\n      \
--lang <kode>  bahasa antarmuka (en, tr, de, …)\n  \
-V, --version      tampilkan versi\n  \
-h, --help         bantuan ini\n\n\
Tombol: ↑↓ pilih · Tab/←→ panel · PgUp/PgDn/roda gulir · g/G awal/akhir\n        \
/ cari · t detail alat · Enter buka sesi · q keluar",
    sessions: "{n} sesi",
    results: "{n} hasil",
    you: "Anda",
    folder: "folder",
    session: "sesi",
    no_match: "Tidak ada sesi yang cocok.",
    no_messages: "(tidak ada pesan)",
    loading: "Memuat… ({size})",
    read_error: "Tidak dapat dibaca: {err}",
    truncated: "… (dipotong, total {n} baris)",
    image: "[gambar]",
    just_now: "baru saja",
    mins_ago: "{n} mnt lalu",
    hours_ago: "{n} jam lalu",
    yesterday: "kemarin",
    days_ago: "{n} hari lalu",
    k_select: "pilih",
    k_panel: "panel",
    k_scroll: "gulir",
    k_ends: "awal/akhir",
    k_search: "cari",
    k_tools_show: "tampilkan alat",
    k_tools_hide: "sembunyikan alat",
    k_open: "buka sesi",
    k_quit: "keluar",
    k_type: "ketik",
    k_filter: "untuk menyaring",
    k_ok: "selesai",
    k_clear: "hapus",
    no_sessions: "Tidak ada sesi di {path}",
    dir_missing: "Folder ini sudah tidak ada: {path}",
    launch_failed: "Tidak dapat menjalankan claude: {err}",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_from_locale_codes() {
        assert_eq!(pick("tr-TR").unwrap().code, "tr");
        assert_eq!(pick("pt_BR.UTF-8").unwrap().code, "pt");
        assert_eq!(pick("zh-Hans-CN").unwrap().code, "zh");
        assert!(pick("xx").is_none());
    }

    #[test]
    fn templates_keep_placeholders() {
        for t in LANGS {
            for (s, key) in [
                (t.sessions, "{n}"),
                (t.results, "{n}"),
                (t.loading, "{size}"),
                (t.read_error, "{err}"),
                (t.truncated, "{n}"),
                (t.mins_ago, "{n}"),
                (t.hours_ago, "{n}"),
                (t.days_ago, "{n}"),
                (t.no_sessions, "{path}"),
                (t.dir_missing, "{path}"),
                (t.launch_failed, "{err}"),
            ] {
                assert!(s.contains(key), "{}: {s:?} lacks {key}", t.code);
            }
        }
    }
}
