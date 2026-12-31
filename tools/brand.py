#!/usr/bin/env python3
"""Jana semula semua logo dan ikon FlexFoz daripada branding/source/brand-sheet.png.
Ubah warna di bahagian PALETTE, kemudian jalankan: python3 tools/brand.py"""
import cv2, math, pathlib, numpy as np
from PIL import Image, ImageDraw, ImageFont
from fontTools.ttLib import TTFont
from fontTools.pens.svgPathPen import SVGPathPen

ROOT = pathlib.Path(__file__).resolve().parent.parent
B = ROOT / 'branding'
FONT = '/usr/share/fonts/truetype/google-fonts/Poppins-Bold.ttf'
# PALETTE
INK, DARK_BG, WHITE = '#14161f', '#12141c', '#ffffff'
GRAD = [(0, (8, 168, 255)), (0.5, (46, 92, 255)), (1, (138, 44, 255))]
BAR_LIGHT, BAR_DARK = '#1f6bff', '#6d3bff'
# --- bentuk "F" dijejak daripada tanda mono pada lembaran ---
def trace():
    im = cv2.imread(str(B / 'source/brand-sheet.png'), cv2.IMREAD_GRAYSCALE)[555:800, 855:1135]
    im = cv2.GaussianBlur(cv2.resize(im, None, fx=4, fy=4, interpolation=cv2.INTER_CUBIC), (0, 0), 1.6)
    mask = (im < 110).astype(np.uint8) * 255
    cs, hier = cv2.findContours(mask, cv2.RETR_CCOMP, cv2.CHAIN_APPROX_NONE)
    items = [(cv2.approxPolyDP(c, 1.5, True)[:, 0, :].astype(float), hier[0][i][3] != -1)
             for i, c in enumerate(cs) if cv2.contourArea(c) > 800]
    allp = np.concatenate([p for p, _ in items])
    (x0, y0), (x1, y1) = allp.min(0), allp.max(0)
    s = max(x1 - x0, y1 - y0)
    return [(((p - [x0, y0]) / s).tolist(), hole) for p, hole in items], (y1 - y0) / s
MARK, AR = trace()
# --- adegan: senarai primitif dalam koordinat unit ---
def mark(cx, cy, size, fill):
    ox, oy = cx - size / 2, cy - size * AR / 2
    cont = [([(ox + x * size, oy + y * size) for x, y in p], h) for p, h in MARK]
    return {'t': 'path', 'c': cont, 'fill': fill}
def grad(cx, cy, size, stops=GRAD):
    return {'g': stops, 'p': (cx - size * .2, cy - size * AR / 2, cx + size * .25, cy + size * AR / 2)}
def rounded(pts, radii, n=8):
    out, m = [], len(pts)
    for i, (p, r) in enumerate(zip(pts, radii)):
        if r == 0: out.append(p); continue
        u = lambda q: ((q[0] - p[0]) / math.hypot(q[0] - p[0], q[1] - p[1]), (q[1] - p[1]) / math.hypot(q[0] - p[0], q[1] - p[1]))
        u1, u2 = u(pts[i - 1]), u(pts[(i + 1) % m])
        ang = math.acos(max(-1, min(1, u1[0] * u2[0] + u1[1] * u2[1])))
        t = r / math.tan(ang / 2)
        s, e = (p[0] + u1[0] * t, p[1] + u1[1] * t), (p[0] + u2[0] * t, p[1] + u2[1] * t)
        bx, by = u1[0] + u2[0], u1[1] + u2[1]; bl = math.hypot(bx, by); dc = r / math.sin(ang / 2)
        c = (p[0] + bx / bl * dc, p[1] + by / bl * dc)
        a0, a1 = math.atan2(s[1] - c[1], s[0] - c[0]), math.atan2(e[1] - c[1], e[0] - c[0])
        d = (a1 - a0 + math.pi) % (2 * math.pi) - math.pi
        out += [(c[0] + r * math.cos(a0 + d * k / n), c[1] + r * math.sin(a0 + d * k / n)) for k in range(n + 1)]
    return out
TT = TTFont(FONT); CMAP = TT.getBestCmap(); GS = TT.getGlyphSet(); UPM = TT['head'].unitsPerEm
def adv(text, size): return sum(TT['hmtx'][CMAP[ord(c)]][0] for c in text) * size / UPM
def text(s, x, y, size, fill): return {'t': 'text', 's': s, 'x': x, 'y': y, 'size': size, 'fill': fill}
def scenes():
    out = {}
    out['mark'] = (64, 64, [mark(32, 32, 56, grad(32, 32, 56))])
    out['mark-mono'] = (64, 64, [mark(32, 32, 56, INK)])
    out['mark-white'] = (64, 64, [mark(32, 32, 56, WHITE)])
    out['app-icon'] = (64, 64, [{'t': 'rrect', 'x': 0, 'y': 0, 'w': 64, 'h': 64, 'r': 15, 'fill': DARK_BG}, mark(32, 32, 40, grad(32, 32, 40))])
    out['app-icon-circle'] = (64, 64, [{'t': 'circle', 'cx': 32, 'cy': 32, 'r': 32, 'fill': {'g': GRAD[:], 'p': (14, 4, 50, 60)}}, mark(32, 32, 34, WHITE)])
    for name, bg, border, foldc, bar, markfill in (('light', '#fdfeff', '#cfd9ee', '#e1e8f6', BAR_LIGHT, 'grad'), ('dark', DARK_BG, DARK_BG, '#98a1b5', BAR_DARK, WHITE)):
        body = rounded([(6, 2), (44, 2), (58, 16), (58, 78), (6, 78)], [9, 0, 0, 9, 9])
        barp = rounded([(6, 60), (58, 60), (58, 78), (6, 78)], [0, 0, 9, 9])
        w = adv('.flx', 13)
        out[f'file-{name}'] = (64, 80, [{'t': 'poly', 'p': body, 'fill': bg, 'stroke': border, 'sw': 1.4},
            {'t': 'poly', 'p': [(44, 2), (58, 16), (44, 16)], 'fill': foldc}, {'t': 'poly', 'p': barp, 'fill': bar},
            mark(32, 31, 28, grad(32, 31, 28) if markfill == 'grad' else markfill), text('.flx', 32 - w / 2, 74.2, 13, WHITE)])
    size, x = 36, 56
    parts = [('Flex', INK), ('Foz', {'g': [(0, GRAD[1][1]), (1, GRAD[2][1])], 'p': (x + adv('Flex', size), 0, x + adv('FlexFoz', size), 0)})]
    prims, cur = [mark(24, 32, 46, grad(24, 32, 46))], x
    for s, f in parts: prims.append(text(s, cur, 44, size, f)); cur += adv(s, size)
    out['logo'] = (round(cur + 6), 64, prims)
    return out
# --- bahagian belakang SVG ---
def fmt(v): return f'{v:.2f}'.rstrip('0').rstrip('.')
def to_svg(vw, vh, prims):
    defs, n = [], [0]
    def fill(f):
        if isinstance(f, str): return f
        n[0] += 1; i = f'g{n[0]}'; x1, y1, x2, y2 = f['p']
        stops = ''.join(f'<stop offset="{o}" stop-color="rgb{c}"/>' for o, c in f['g'])
        defs.append(f'<linearGradient id="{i}" gradientUnits="userSpaceOnUse" x1="{fmt(x1)}" y1="{fmt(y1)}" x2="{fmt(x2)}" y2="{fmt(y2)}">{stops}</linearGradient>')
        return f'url(#{i})'
    body = []
    for p in prims:
        t = p['t']
        if t == 'rrect': body.append(f'<rect x="{p["x"]}" y="{p["y"]}" width="{p["w"]}" height="{p["h"]}" rx="{p["r"]}" fill="{fill(p["fill"])}"/>')
        elif t == 'circle': body.append(f'<circle cx="{p["cx"]}" cy="{p["cy"]}" r="{p["r"]}" fill="{fill(p["fill"])}"/>')
        elif t == 'poly':
            st = f' stroke="{p["stroke"]}" stroke-width="{p["sw"]}" stroke-linejoin="round"' if p.get('stroke') else ''
            body.append('<polygon points="' + ' '.join(f'{fmt(x)},{fmt(y)}' for x, y in p['p']) + f'" fill="{fill(p["fill"])}"{st}/>')
        elif t == 'path':
            d = ''.join('M' + 'L'.join(f'{fmt(x)} {fmt(y)}' for x, y in c) + 'Z' for c, _ in p['c'])
            body.append(f'<path fill-rule="evenodd" fill="{fill(p["fill"])}" d="{d}"/>')
        else:
            x, f = p['x'], fill(p['fill'])
            for ch in p['s']:
                pen = SVGPathPen(GS); GS[CMAP[ord(ch)]].draw(pen); k = p['size'] / UPM
                body.append(f'<path fill="{f}" transform="translate({fmt(x)} {fmt(p["y"])}) scale({k:.5f} {-k:.5f})" d="{pen.getCommands()}"/>')
                x += TT['hmtx'][CMAP[ord(ch)]][0] * k
    d = f'<defs>{"".join(defs)}</defs>' if defs else ''
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {vw} {vh}">{d}{"".join(body)}</svg>\n'
# --- bahagian belakang PNG ---
def to_png(vw, vh, prims, px):
    ss = 4 if px <= 256 else 2
    S = px / max(vw, vh) * ss; W, H = int(round(vw * S)), int(round(vh * S))
    Y, X = np.mgrid[0:H, 0:W].astype(np.float32); X = (X + .5) / S; Y = (Y + .5) / S
    rgb, alpha = np.zeros((H, W, 3), np.float32), np.zeros((H, W), np.float32)
    def color(f):
        if isinstance(f, str): return np.broadcast_to(np.array([int(f[i:i + 2], 16) for i in (1, 3, 5)], np.float32), (H, W, 3))
        x1, y1, x2, y2 = f['p']; dx, dy = x2 - x1, y2 - y1
        t = np.clip(((X - x1) * dx + (Y - y1) * dy) / (dx * dx + dy * dy + 1e-9), 0, 1)
        return np.stack([np.interp(t, [o for o, _ in f['g']], [c[k] for _, c in f['g']]) for k in range(3)], -1)
    def poly(pts, buf, val=255, stroke=0):
        a = (np.array(pts) * S * 16).astype(np.int32)
        if stroke: cv2.polylines(buf, [a], True, val, int(stroke * S), cv2.LINE_AA, 4)
        else: cv2.fillPoly(buf, [a], val, cv2.LINE_AA, 4)
    for p in prims:
        m = np.zeros((H, W), np.uint8); t = p['t']
        if t == 'rrect':
            dx = np.maximum(np.abs(X - p['x'] - p['w'] / 2) - (p['w'] / 2 - p['r']), 0); dy = np.maximum(np.abs(Y - p['y'] - p['h'] / 2) - (p['h'] / 2 - p['r']), 0)
            m = ((dx * dx + dy * dy) <= p['r'] ** 2).astype(np.uint8) * 255
        elif t == 'circle': m = (((X - p['cx']) ** 2 + (Y - p['cy']) ** 2) <= p['r'] ** 2).astype(np.uint8) * 255
        elif t == 'poly':
            if p.get('stroke'):
                poly(p['p'], m, 255, p['sw'] * 2); stroke = m.copy(); m[:] = 0; poly(p['p'], m)
                a = stroke.astype(np.float32) / 255; c = color(p['stroke']); rgb = c * a[..., None] + rgb * (1 - a[..., None]); alpha = a + alpha * (1 - a)
            else: poly(p['p'], m)
        elif t == 'path':
            for c, hole in p['c']:
                if not hole: poly(c, m)
            for c, hole in p['c']:
                if hole: poly(c, m, 0)
        else:
            img = Image.new('L', (W, H)); ImageDraw.Draw(img).text((p['x'] * S, p['y'] * S), p['s'], font=ImageFont.truetype(FONT, int(p['size'] * S)), anchor='ls', fill=255)
            m = np.array(img)
        a = m.astype(np.float32) / 255; fillc = p['fill']
        rgb = color(fillc) * a[..., None] + rgb * (1 - a[..., None]); alpha = a + alpha * (1 - a)
    out = np.dstack([rgb / np.maximum(alpha, 1e-6)[..., None], alpha * 255]).clip(0, 255).astype(np.uint8)
    return Image.fromarray(out, 'RGBA').resize((int(round(vw / max(vw, vh) * px)), int(round(vh / max(vw, vh) * px))), Image.LANCZOS)
SIZES = (16, 24, 32, 48, 64, 128, 192, 256, 512, 1024)
if __name__ == '__main__':
    (B / 'png').mkdir(exist_ok=True)
    sc = scenes()
    for name, (vw, vh, prims) in sc.items():
        (B / f'flexfoz-{name}.svg').write_text(to_svg(vw, vh, prims))
        for s in (SIZES if name != 'logo' else (256, 512, 1024)): to_png(vw, vh, prims, s).save(B / 'png' / f'flexfoz-{name}-{s}.png')
    for name, key in (('app', 'app-icon'), ('flx-file', 'file-light')):
        base = to_png(*sc[key], 256)
        sq = Image.new('RGBA', (256, 256)); sq.alpha_composite(base, ((256 - base.width) // 2, 0))
        sq.save(B / f'{name}.ico', sizes=[(s, s) for s in (16, 24, 32, 48, 64, 128, 256)])
        to_png(*sc[key], 1024).save(B / f'{name}.icns')
    sheet = Image.open(B / 'source/brand-sheet.png').convert('RGB')
    banner = Image.new('RGB', (1260, 420), 'white'); banner.paste(sheet.crop((90, 105, 1180, 445)), (85, 40)); banner.save(ROOT / 'assets/banner.png')
    social = Image.new('RGB', (1280, 640), 'white'); b2 = banner.resize((1000, 333), Image.LANCZOS); social.paste(b2, (140, 154)); social.save(ROOT / 'assets/social-preview.png')
    to_png(*sc['app-icon'], 500).save(ROOT / 'assets/avatar.png')
    print('done')
