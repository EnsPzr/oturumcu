# Demo oturumları üretir: python mkdemo.py <çıktı-klasörü> <en|tr>
import json, os, sys, time, uuid, random
out, lang = sys.argv[1], sys.argv[2]
random.seed(7)
now = time.time()
EN = lang == "en"

def T(en, tr): return en if EN else tr

S = [
 ("acme-dashboard", T("Add dark mode to the dashboard","Panele karanlık mod ekleme"), 12*60, [
   ("u", T("Can you add a dark mode toggle to the settings page? It should remember the choice and follow the system theme by default.",
           "Ayarlar sayfasına karanlık mod düğmesi ekler misin? Seçimi hatırlasın, varsayılan olarak sistem temasını izlesin.")),
   ("a", T("Sure. I'll start by looking at how the colors are defined today.","Tabii. Önce renklerin bugün nasıl tanımlandığına bakıyorum.")),
   ("t", "Grep", {"pattern":"theme|colors"}),
   ("r", "src/styles/theme.ts\nsrc/components/Settings.tsx\nsrc/App.tsx"),
   ("t", "Read", {"file_path":"src/styles/theme.ts"}),
   ("r", "export const colors = {\n  bg: '#ffffff',\n  text: '#1a1a1a',\n  accent: '#d97757',\n}"),
   ("a", T("Colors are hard-coded in `theme.ts`. I'll turn them into CSS variables so both themes can share the components:\n\n```css\n:root { --bg: #ffffff; --text: #1a1a1a; }\n[data-theme=\"dark\"] { --bg: #16141f; --text: #ecebf3; }\n```\n\nThen a `useTheme` hook stores the choice in localStorage and falls back to `prefers-color-scheme`.",
           "Renkler `theme.ts` içinde sabit yazılmış. Bileşenler iki temayı da kullanabilsin diye bunları CSS değişkenlerine çeviriyorum:\n\n```css\n:root { --bg: #ffffff; --text: #1a1a1a; }\n[data-theme=\"dark\"] { --bg: #16141f; --text: #ecebf3; }\n```\n\nSonra bir `useTheme` hook'u seçimi localStorage'a yazar, seçim yoksa `prefers-color-scheme`'e bakar.")),
   ("t", "Edit", {"file_path":"src/styles/theme.ts"}),
   ("t", "Write", {"file_path":"src/hooks/useTheme.ts"}),
   ("t", "Edit", {"file_path":"src/components/Settings.tsx"}),
   ("t", "Bash", {"command":"npm test -- --run"}),
   ("r", "Test Files  14 passed (14)\n     Tests  96 passed (96)"),
   ("a", T("Done. The toggle is under **Settings → Appearance** with three options: Light, Dark and System. All 96 tests pass.",
           "Bitti. Düğme **Ayarlar → Görünüm** altında; üç seçenek var: Açık, Koyu ve Sistem. 96 testin hepsi geçiyor.")),
   ("u", T("Nice! Can the charts follow the theme too?","Süper! Grafikler de temaya uysun mu?")),
   ("a", T("Yes, I'll read the chart colors from the same variables.","Evet, grafik renklerini de aynı değişkenlerden okutuyorum.")),
 ]),
 ("shop-api", T("Fix flaky login test","Kararsız giriş testini düzelt"), 2*3600, []),
 ("shop-api", T("Migrate CI to GitHub Actions","CI'ı GitHub Actions'a taşı"), 26*3600, []),
 ("docs", T("Write release notes for v2.3","v2.3 sürüm notlarını yaz"), 3*86400, []),
 ("tools/rcli", T("Rust CLI argument parsing","Rust CLI argüman ayrıştırma"), 4*86400, []),
 ("mobile-app", T("Push notifications on Android","Android'de anlık bildirimler"), 6*86400, []),
 ("acme-dashboard", T("Speed up the reports page","Rapor sayfasını hızlandır"), 9*86400, []),
 ("infra", T("Nginx config for the new domain","Yeni alan adı için Nginx ayarı"), 12*86400, []),
 ("shop-api", T("Add pagination to /orders","/orders uç noktasına sayfalama"), 16*86400, []),
 ("blog", T("Convert posts to MDX","Yazıları MDX'e çevir"), 21*86400, []),
 ("tools/rcli", T("Publish the crate to crates.io","Paketi crates.io'ya yayınla"), 27*86400, []),
 ("mobile-app", T("Offline mode with SQLite","SQLite ile çevrimdışı mod"), 40*86400, []),
 ("infra", T("Backups to object storage","Nesne depolamaya yedekleme"), 55*86400, []),
 ("docs", T("API reference from OpenAPI","OpenAPI'den API belgeleri"), 70*86400, []),
 ("acme-dashboard", T("Upgrade to React 19","React 19'a yükseltme"), 80*86400, []),
 ("shop-api", T("Rate limiting for the login endpoint","Giriş uç noktasına hız sınırı"), 95*86400, []),
 ("blog", T("RSS feed and sitemap","RSS akışı ve site haritası"), 110*86400, []),
 ("mobile-app", T("App Store screenshots","App Store ekran görüntüleri"), 130*86400, []),
]

for proj, title, age, msgs in S:
    cwd = f"/Users/demo/dev/{proj}"
    d = os.path.join(out, "projects", cwd.replace("/", "-"))
    os.makedirs(d, exist_ok=True)
    sid = str(uuid.UUID(int=random.getrandbits(128)))
    if not msgs:
        msgs = [("u", title), ("a", T("Let's take a look.","Bakalım."))]
    t0 = now - age - 600
    lines = []
    def ts(i): return time.strftime("%Y-%m-%dT%H:%M:%S.000Z", time.gmtime(t0 + i*20))
    for i, m in enumerate(msgs):
        base = {"cwd": cwd, "sessionId": sid, "timestamp": ts(i), "isSidechain": False}
        if m[0] == "u":
            lines.append({**base, "type":"user", "message":{"role":"user","content":m[1]}})
        elif m[0] == "a":
            lines.append({**base, "type":"assistant", "message":{"role":"assistant","content":[{"type":"text","text":m[1]}]}})
        elif m[0] == "t":
            lines.append({**base, "type":"assistant", "message":{"role":"assistant","content":[{"type":"tool_use","id":f"t{i}","name":m[1],"input":m[2]}]}})
        elif m[0] == "r":
            lines.append({**base, "type":"user", "message":{"role":"user","content":[{"type":"tool_result","tool_use_id":f"t{i-1}","content":m[1]}]}})
    lines.append({"type":"ai-title","aiTitle":title,"sessionId":sid})
    p = os.path.join(d, sid + ".jsonl")
    with open(p, "w") as f:
        for l in lines: f.write(json.dumps(l, ensure_ascii=False, separators=(",", ":")) + "\n")
    os.utime(p, (now - age, now - age))
print("ok", len(S))
