# oturumcu

Claude Code oturumlarını terminalde listeleyen, yazışmaları okutan ve seçtiğin
oturumu kendi klasöründe yeniden açan küçük bir TUI. macOS, Linux ve Windows'ta çalışır.

```
╭ oturumcu 53 oturum ──────────────╮╭ Unreal Engine Metal Toolchain hatası 4.5 MB ─────╮
│▌ Unreal Engine Metal Toolchain…  ││▍Sen  13 Ara 2026 21:33                            ║
│  ~ · 3 dk önce                   ││  reis cihazıma unreal engine kurdum…              ║
│  GitHub için proxy erişimi       ││                                                   ║
│  ~ · 1 saat önce                 ││▍Claude  13 Ara 2026 21:33                         ║
│  …                               ││  Önce Metal hatasını çözelim…                     ║
╰──────────────────────────────────╯╰───────────────────────────────────────────────────╯
```

## Kurulum

```sh
cargo install --path .
```

## Kullanım

```sh
oturumcu            # TUI
oturumcu --list     # sadece liste
oturumcu --all      # claude-mem gözlemci / geçici klasör oturumlarını da göster
```

| Tuş | İş |
|---|---|
| `↑↓` / `j k` | oturum seç (sağ panel odaktaysa kaydır) |
| `Tab`, `← →` | panel değiştir |
| `PgUp/PgDn`, `Space`, fare tekeri | yazışmayı kaydır |
| `g` / `G` | başa / sona |
| `/` | ara (başlık, klasör, ilk mesaj, id) |
| `t` | araç çıktılarını göster/gizle |
| `Enter` | klasöre geç ve `claude --resume <id>` çalıştır |
| `q`, `Esc` | çık |

Oturumlar `~/.claude/projects` altından okunur (`CLAUDE_CONFIG_DIR` ayarlıysa oradan).
Liste için her dosyanın sadece başı ve sonu okunur; yazışma seçilince arka planda yüklenir.
