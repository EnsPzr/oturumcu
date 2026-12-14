# python snap.py <binary> <out.svg> <cols> <rows> [tuşlar...]
import os, pty, time, select, sys, struct, fcntl, termios, html
import pyte
binary, out, C, R = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
keys = [k.encode().decode("unicode_escape").encode() for k in sys.argv[5:]]
pid, fd = pty.fork()
if pid == 0:
    os.environ["TERM"] = "xterm-256color"; os.environ["COLORTERM"] = "truecolor"
    os.execv(binary, [binary])
fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", R, C, 0, 0))
scr = pyte.Screen(C, R); st = pyte.ByteStream(scr)
def pump(t):
    end = time.time() + t
    while time.time() < end:
        r,_,_ = select.select([fd],[],[],0.05)
        if r:
            try: st.feed(os.read(fd, 65536))
            except OSError: return
pump(1.0)
for k in keys: os.write(fd, k); pump(0.5)
pump(0.5)
os.kill(pid, 9); os.waitpid(pid, 0)

NAMED = {"black":"000000","red":"f87171","green":"34d399","brown":"fbbf24","yellow":"fbbf24","blue":"60a5fa","magenta":"c084fc","cyan":"22d3ee","white":"e6e6ee"}
BG, FG = "16141f", "dcdce6"
def col(c, default):
    if c == "default": return default
    if c in NAMED: return NAMED[c]
    return c if len(c) == 6 else default
BOX = set("█║│─╭╮╰╯▌▍")
cw, lh, fs, pad, top = 9.62, 21.0, 16, 22, 46
W = int(C*cw + 2*pad); H = int(R*lh + top + pad)
o = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}">',
     f'<rect width="{W}" height="{H}" rx="14" fill="#{BG}"/>',
     '<circle cx="26" cy="23" r="7" fill="#f87171"/><circle cx="50" cy="23" r="7" fill="#fbbf24"/><circle cx="74" cy="23" r="7" fill="#34d399"/>',
     f'<g font-family="Menlo, DejaVu Sans Mono, monospace" font-size="{fs}" xml:space="preserve">']
for y in range(R):
    row = scr.buffer[y]; ty = top + y*lh
    # arka planlar
    x = 0
    while x < C:
        c = row[x]; bg = col(c.bg, BG)
        if c.reverse: bg = col(c.fg, FG)
        if bg != BG:
            x0 = x
            while x < C and (col(row[x].bg, BG) if not row[x].reverse else col(row[x].fg, FG)) == bg: x += 1
            o.append(f'<rect x="{pad+x0*cw:.2f}" y="{ty:.2f}" width="{(x-x0)*cw+0.5:.2f}" height="{lh+0.5}" fill="#{bg}"/>')
        else: x += 1
    # kutu/çubuk karakterleri: satır aralarında boşluk kalmasın diye vektör çiz
    for x in range(C):
        c = row[x]; ch = c.data
        if ch not in BOX: continue
        fg = col(c.fg, FG); x0 = pad + x*cw; cx = x0 + cw/2; cy = ty + lh/2; x1 = x0 + cw; y1 = ty + lh
        r = 7
        if ch == "█": o.append(f'<rect x="{cx-2.5:.2f}" y="{ty:.2f}" width="5" height="{lh+0.6}" fill="#{fg}"/>')
        elif ch == "║": o.append(f'<rect x="{cx-2.5:.2f}" y="{ty:.2f}" width="5" height="{lh+0.6}" fill="#{fg}" opacity="0.9"/>')
        elif ch == "│": o.append(f'<line x1="{cx:.2f}" y1="{ty:.2f}" x2="{cx:.2f}" y2="{y1+0.3:.2f}" stroke="#{fg}" stroke-width="1.6"/>')
        elif ch == "─": o.append(f'<line x1="{x0:.2f}" y1="{cy:.2f}" x2="{x1+0.3:.2f}" y2="{cy:.2f}" stroke="#{fg}" stroke-width="1.6"/>')
        elif ch == "╭": o.append(f'<path d="M{x1+0.3:.2f} {cy:.2f} H{cx+r:.2f} Q{cx:.2f} {cy:.2f} {cx:.2f} {cy+r:.2f} V{y1+0.3:.2f}" fill="none" stroke="#{fg}" stroke-width="1.6"/>')
        elif ch == "╮": o.append(f'<path d="M{x0:.2f} {cy:.2f} H{cx-r:.2f} Q{cx:.2f} {cy:.2f} {cx:.2f} {cy+r:.2f} V{y1+0.3:.2f}" fill="none" stroke="#{fg}" stroke-width="1.6"/>')
        elif ch == "╰": o.append(f'<path d="M{x1+0.3:.2f} {cy:.2f} H{cx+r:.2f} Q{cx:.2f} {cy:.2f} {cx:.2f} {cy-r:.2f} V{ty:.2f}" fill="none" stroke="#{fg}" stroke-width="1.6"/>')
        elif ch == "╯": o.append(f'<path d="M{x0:.2f} {cy:.2f} H{cx-r:.2f} Q{cx:.2f} {cy:.2f} {cx:.2f} {cy-r:.2f} V{ty:.2f}" fill="none" stroke="#{fg}" stroke-width="1.6"/>')
        elif ch in "▌▍": o.append(f'<rect x="{x0+1:.2f}" y="{ty+2:.2f}" width="{4 if ch=="▍" else 5}" height="{lh-4}" fill="#{fg}"/>')
    # yazılar (aynı stildeki ardışık hücreler tek <text>, her karakter kendi x'inde)
    x = 0
    while x < C:
        c = row[x]
        if not c.data or c.data == " " or c.data in BOX: x += 1; continue
        fg = col(c.fg, FG) if not c.reverse else BG; b = c.bold
        xs, chars = [], []
        while x < C and row[x].data and row[x].data != " " and row[x].data not in BOX and (col(row[x].fg, FG) if not row[x].reverse else BG) == fg and row[x].bold == b:
            xs.append(f"{pad+x*cw:.2f}"); chars.append(row[x].data); x += 1
        w = ' font-weight="bold"' if b else ''
        o.append(f'<text x="{" ".join(xs)}" y="{ty+lh*0.76:.2f}" fill="#{fg}"{w}>{html.escape("".join(chars))}</text>')
o.append('</g></svg>')
open(out, "w").write("\n".join(o))
print("ok", W, H)
