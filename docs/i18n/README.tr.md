<p align="center">
  <img src="../../assets/icon-256.png" width="128" height="128" alt="oturumcu">
</p>

<h1 align="center">oturumcu</h1>

<p align="center">
  <b>Claude Code oturumlarına göz at, yazışmaların tamamını oku, kaldığın yerden devam et.</b><br>
  macOS, Linux ve Windows için hızlı bir terminal arayüzü.
</p>

<p align="center">
  <a href="https://github.com/EnsPzr/oturumcu/actions/workflows/ci.yml"><img src="https://github.com/EnsPzr/oturumcu/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/EnsPzr/oturumcu/releases/latest"><img src="https://img.shields.io/github/v/release/EnsPzr/oturumcu" alt="Sürüm"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <b>Türkçe</b></p>

## Neden?

Claude Code her yazışmayı diske kaydeder. Ama `claude --resume` sadece bulunduğun
klasörün oturumlarını ve her biri için tek satırlık bir özet gösterir. Birçok
projede çalışınca bir konunun *nerede* konuşulduğunu ve *tam olarak ne* dendiğini
bulmak zorlaşır.

`oturumcu` bütün projelerdeki **tüm** oturumları tek listede gösterir, listenin
yanında **yazışmanın tamamını** açar ve tek tuşla seni oturuma **kendi klasöründe**
geri götürür.

```text
╭ oturumcu 53 oturum ─────────────────────╮╭ Panele karanlık mod ekleme 1.2 MB ─────────────────────────╮
│▌ Panele karanlık mod ekleme             █│  klasör   ~/dev/acme-panel                                 █
│  ~/dev/acme-panel · 12 dk önce          █│  oturum   4f1c2a9e-7b8d-4c1e-9a55-0d3e6b2f8c11             █
│  Kararsız giriş testini düzelt          █│                                                            █
│  ~/dev/magaza-api · 2 saat önce         ║│▍Sen  2026-12-14 21:02                                      ║
│  CI'ı GitHub Actions'a taşı             ║│  Ayarlar sayfasına karanlık mod düğmesi ekler misin?       ║
│  ~/dev/magaza-api · dün                 ║│                                                            ║
│  v2.3 sürüm notlarını yaz               ║│▍Claude  2026-12-14 21:02                                   ║
│  ~/dev/belgeler · 3 gün önce            ║│  Tabii. Önce temaların nasıl tanımlandığına bakıyorum.     ║
│  Rust CLI argüman ayrıştırma            ║│  ⚙ Grep  theme|colors                                      ║
│  ~/dev/araclar/rcli · 2026-11-02        ║│  ⚙ Read  src/styles/theme.ts                               ║
╰─────────────────────────────────────────╯╰────────────────────────────────────────────────────────────╯
 ↑↓ seç  Tab panel  PgUp/PgDn kaydır  g/G baş/son  / ara  t araçları göster  Enter oturumu aç  q çık
```

## Özellikler

- **Tüm oturumlar tek listede:** bütün projeler, en yenisi üstte. Her oturumun
  başlığı, klasörü ve en son ne zaman kullanıldığı görünür. Başlık, Claude Code'un
  oturuma verdiği başlıktan ya da senin `/rename` ile verdiğin isimden gelir. İkisi
  de yoksa ilk mesajın kullanılır.
- **Yazışmanın tamamı:** senin mesajların ve Claude'un cevapları saatleriyle
  birlikte görünür. Kod blokları ve başlıklar basitçe biçimlenir. Klavyeyle ya da
  fare tekeriyle kaydırırsın; iki panelde de kaydırma çubuğu var.
- **İstersen araç çıktıları:** her araç çağrısı tek, soluk bir satır olarak görünür
  (`⚙ Bash  npm test`). `t` tuşuna basınca araçların çıktısını da görürsün (her
  sonucun ilk satırları; hatalar kırmızı).
- **Arama:** `/` ile başlık, klasör, ilk mesaj ya da oturum id'sine göre, yazdıkça
  filtreler.
- **Kaldığın yerden devam:** `Enter` oturumun klasörüne geçer ve
  `claude --resume <id>` çalıştırır.
- **Büyük geçmişte de hızlı:** liste için her dosyanın sadece başı ve sonu okunur.
  Yazışma, oturumu seçince arka planda yüklenir. 180 MB'lık bir oturum yaklaşık
  0,15 saniyede açılır.
- **Senin dilinde:** arayüz sistem dilini takip eder; 16 dil yerleşik.
- **Sadece okur, çevrimdışı çalışır:** oturum dosyalarını hiç değiştirmez, internete
  hiç bağlanmaz.

## Kurulum

### macOS ve Linux

```sh
curl -fsSL https://raw.githubusercontent.com/EnsPzr/oturumcu/main/install.sh | sh
```

Betik sistemine uygun derlemeyi seçer (Intel ya da Apple Silicon, x86_64 ya da
ARM64 Linux), SHA-256 özetini doğrular ve `oturumcu`'yu `~/.local/bin` klasörüne
koyar.

| Değişken | Anlamı | Varsayılan |
|---|---|---|
| `OTURUMCU_INSTALL_DIR` | programın kurulacağı klasör | `~/.local/bin` |
| `OTURUMCU_VERSION` | kurulacak sürüm etiketi, ör. `v0.1.0` | en son sürüm |

```sh
curl -fsSL https://raw.githubusercontent.com/EnsPzr/oturumcu/main/install.sh | OTURUMCU_INSTALL_DIR=/usr/local/bin sh
```

### Windows (PowerShell)

```powershell
irm https://raw.githubusercontent.com/EnsPzr/oturumcu/main/install.ps1 | iex
```

`oturumcu.exe` dosyasını `%LOCALAPPDATA%\Programs\oturumcu` klasörüne kurar ve bu
klasörü kullanıcı `PATH`'ine ekler. Kurulumdan sonra yeni bir terminal aç.
`OTURUMCU_INSTALL_DIR` ve `OTURUMCU_VERSION` burada da çalışır.

Windows Terminal önerilir. Klasik konsolda da çalışır ama çerçeveler ve renkler daha
kötü görünür.

### Cargo ile

Rust kuruluysa:

```sh
cargo install --git https://github.com/EnsPzr/oturumcu
```

### Elle indirme

Her [sürümde](https://github.com/EnsPzr/oturumcu/releases/latest) hazır derlemeler
var. Sistemine uygun dosyayı indir, aç ve `oturumcu`'yu (Windows'ta `oturumcu.exe`)
`PATH` üzerindeki bir klasöre koy.

| Sistem | Dosya |
|---|---|
| macOS, Apple Silicon | `oturumcu-aarch64-apple-darwin.tar.gz` |
| macOS, Intel | `oturumcu-x86_64-apple-darwin.tar.gz` |
| Linux, x86_64 | `oturumcu-x86_64-unknown-linux-musl.tar.gz` |
| Linux, ARM64 | `oturumcu-aarch64-unknown-linux-musl.tar.gz` |
| Windows, x64 | `oturumcu-x86_64-pc-windows-msvc.zip` |
| Windows, ARM64 | `oturumcu-aarch64-pc-windows-msvc.zip` |

Her dosyanın yanında bir `.sha256` özet dosyası var.

### Kaynaktan

```sh
git clone https://github.com/EnsPzr/oturumcu
cd oturumcu
cargo install --path .
```

## Kullanım

```sh
oturumcu              # gezgini aç
oturumcu --list       # listeyi yazdır ve çık (id, klasör, başlık)
oturumcu --all        # claude-mem gözlemci ve geçici klasör oturumlarını da göster
oturumcu --lang en    # başka bir arayüz dili kullan
```

| Seçenek | Anlamı |
|---|---|
| `-a`, `--all` | normalde gizlenen oturumları da göster: claude-mem gözlemci oturumları ve geçici klasörlerde açılmış oturumlar |
| `-l`, `--list` | arayüzü açmadan her oturum için `id  klasör  başlık` yazdır; `grep` ile birlikte kullanmak kolay |
| `--lang <kod>` | arayüz dili, ör. `en`, `tr`, `de` (aşağıya bak) |
| `-V`, `--version` | sürümü yazdır |
| `-h`, `--help` | yardımı yazdır |

### Tuşlar

| Tuş | İş |
|---|---|
| `↑` `↓` / `j` `k` | listede gez (yazışma odaktaysa onu kaydır) |
| `Tab`, `←` `→`, `h` `l` | liste ile yazışma arasında geç |
| `PgUp` `PgDn`, `Space`, `b` | yazışmayı bir sayfa kaydır |
| `Ctrl+D` `Ctrl+U` | yarım sayfa kaydır |
| `J` `K` | hangi panelde olursan ol yazışmayı bir satır kaydır |
| `g` / `G`, `Home` / `End` | başa / sona git |
| fare tekeri | imlecin altındaki paneli kaydırır |
| tıklama | oturum seçer / paneli odaklar |
| `/` | ara: yazdıkça filtreler, `Enter` filtreyi tutar, `Esc` temizler |
| `t` | araç çıktılarını göster / gizle |
| `Enter` | seçili oturumu aç |
| `q`, `Esc`, `Ctrl+C` | çık |

### Oturum açma

`Enter` gezgini kapatır, oturumun başladığı klasöre geçer ve şunu çalıştırır:

```sh
claude --resume <oturum-id>
```

- macOS ve Linux'ta `oturumcu` kendini `claude` ile değiştirir (`exec`), arkada
  çalışan bir şey kalmaz.
- Windows'ta `claude`'u alt süreç olarak başlatır; Claude'dan çıkınca aynı çıkış
  koduyla kapanır. Hem `claude.exe` (yerel kurulum) hem `claude.cmd` (npm) bulunur.
- Kabuğun önceki klasöründe kalır; sadece Claude oturumun klasöründe çalışır.
- O klasör artık yoksa bunu söyleyen bir mesaj görürsün.

## Diller

Arayüz dili şu sırayla seçilir:

1. `--lang <kod>`
2. `OTURUMCU_LANG` ortam değişkeni
3. sistem dili
4. `LC_ALL`, `LC_MESSAGES`, `LANG`
5. İngilizce

Mevcut diller: `en` English, `tr` Türkçe, `de` Deutsch, `fr` Français, `es` Español,
`it` Italiano, `pt` Português, `nl` Nederlands, `pl` Polski, `ru` Русский,
`uk` Українська, `zh` 简体中文, `ja` 日本語, `ko` 한국어, `ar` العربية,
`id` Bahasa Indonesia.

Yazışmanın kendisi yazıldığı dilde gösterilir.

## Nasıl çalışır?

Claude Code her oturumu bir JSON Lines dosyası olarak saklar:

| Sistem | Konum |
|---|---|
| macOS, Linux | `~/.claude/projects/<proje>/<oturum-id>.jsonl` |
| Windows | `%USERPROFILE%\.claude\projects\<proje>\<oturum-id>.jsonl` |

`CLAUDE_CONFIG_DIR` ayarlıysa `oturumcu` onun yerine `$CLAUDE_CONFIG_DIR/projects`
klasörünü okur.

- **Liste** için her dosyanın ilk 512 KB'ı (klasör ve ilk mesaj) ve son 1 MB'ı
  (oturum başlıkları) okunur; tüm dosyalar paralel taranır. Boş oturumlar atlanır.
- **Yazışmada** senin mesajların, Claude'un yazılı cevapları, slash komutları ve
  araç çağrıları görünür. Gizlenenler: Claude'un düşünme adımları,
  `<system-reminder>` blokları, alt ajan yan yazışmaları ve iç meta mesajlar.
- **Hiçbir şey yazılmaz.** `oturumcu` bu dosyaları sadece okur.

## Sorun giderme

**“Oturum bulunamadı”:** Claude Code henüz oturum kaydetmemiş ya da başka bir ayar
klasörü kullanıyor. `ls ~/.claude/projects` ile bak ya da `CLAUDE_CONFIG_DIR` ayarla.

**Beklediğim bir oturum yok:** hiç mesajı olmayan oturumlar atlanır. claude-mem ve
geçici klasör oturumları da `--all` vermezsen gizlenir.

**`claude başlatılamadı`:** `claude` `PATH`'te değil. `claude --version` ile kontrol
et (Windows'ta: `where claude`).

**Windows'ta kutular ya da garip karakterler:** Windows Terminal ve çerçeve
karakterlerini içeren bir yazı tipi kullan, ör. Cascadia Mono.

**Fare tekeri terminali kaydırıyor:** bazı terminallerde fare raporlamasını açmak
gerekir. Klavye her zaman çalışır.

## Kaldırma

- macOS / Linux: `rm ~/.local/bin/oturumcu` (ya da nereye kurduysan)
- Windows: `%LOCALAPPDATA%\Programs\oturumcu` klasörünü sil ve kullanıcı `PATH`'inden çıkar
- Cargo: `cargo uninstall oturumcu`

## Geliştirme

```sh
cargo run                 # arayüzü aç
cargo run -- --list       # tarayıcıyı hızlıca dene
cargo test
cargo clippy --all-targets -- -D warnings
```

Kod düzeni: `src/scan.rs` oturum listesini çıkarır, `src/convo.rs` yazışmayı okuyup
çizer, `src/ui.rs` terminal arayüzüdür, `src/i18n.rs` çevirileri tutar.

`v*` etiketi gönderilince GitHub Actions altı hedef için sürüm derler.

## Lisans

[MIT](../../LICENSE)
