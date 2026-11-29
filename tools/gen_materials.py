# Текстуры логотипа для hover в сайдбаре: python tools/gen_materials.py (нужны numpy и Pillow).
# 480x126 — это 2x от viewBox 240x63.
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from pathlib import Path

W, H = 480, 126
ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / 'public/media/mat'
rng = np.random.default_rng(7)
yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)

def ramp(stops, t):
    t = np.clip(t, 0, 1)
    pos = np.array([s[0] for s in stops]); cols = np.array([s[1] for s in stops], np.float32)
    out = np.zeros(t.shape + (3,), np.float32)
    for c in range(3):
        out[..., c] = np.interp(t, pos, cols[:, c])
    return out

def hexc(h): return tuple(int(h[i:i+2], 16) for i in (1, 3, 5))
def noise(scale, blur):
    n = rng.random((H // scale + 2, W // scale + 2)).astype(np.float32)
    im = Image.fromarray((n * 255).astype(np.uint8)).resize((W, H), Image.BICUBIC)
    if blur: im = im.filter(ImageFilter.GaussianBlur(blur))
    return np.asarray(im, np.float32) / 255
def brushed(strength):
    n = rng.random((H, W)).astype(np.float32)
    im = Image.fromarray((n * 255).astype(np.uint8)).filter(ImageFilter.BoxBlur(0)).resize((W, H))
    im = im.filter(ImageFilter.GaussianBlur((12, 0.4)) if hasattr(ImageFilter, 'x') else ImageFilter.BoxBlur(1))
    a = np.asarray(im, np.float32) / 255
    # горизонтальная «шлифовка»: размываем только по x
    k = np.ones(31) / 31
    a = np.apply_along_axis(lambda r: np.convolve(np.r_[r[-15:], r, r[:15]], k, 'valid'), 1, a)
    return (a - a.mean()) * strength
def save(name, rgb):
    Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8)).save(OUT / f'{name}.webp', quality=90)
    print(name, (np.clip(rgb, 0, 255).reshape(-1, 3).mean(0) * 0.42).astype(int))

t = yy / H

# Золото Вайнвуда
g = ramp([(0, hexc('#5c3b06')), (.18, hexc('#f7d77a')), (.34, hexc('#b8860f')), (.55, hexc('#ffe9a3')),
          (.7, hexc('#a4720c')), (.88, hexc('#e3b54a')), (1, hexc('#4a2f04'))], t + (xx / W - .5) * .25)
g += brushed(260)[..., None] * np.array([1, .85, .4])
spec = np.exp(-((xx - yy * 2.2 - W * .62) / 26) ** 2) * 70
save('gold', g + spec[..., None])

# Хром
horizon = .52 + np.sin(xx / W * 6.28) * .03
c = np.where(t[..., None] < horizon[..., None],
             ramp([(0, hexc('#f4f8fc')), (.5, hexc('#9fb8d4')), (1, hexc('#dfe9f3'))], t / horizon),
             ramp([(0, hexc('#2b2620')), (.4, hexc('#6d655a')), (1, hexc('#cfc8bd'))], (t - horizon) / (1 - horizon)))
c += brushed(120)[..., None]
save('chrome', c)

# Карбон (twill)
s = 10
cx, cy = (xx // s), (yy // s)
diag = ((cx + cy) // 2) % 2
fx, fy = (xx % s) / s, (yy % s) / s
shade = np.where(diag == 0, np.sin(fx * np.pi), np.sin(fy * np.pi))
cb = 46 + shade * 70
cb = cb[..., None] * np.array([1, 1.02, 1.08])
cb += (np.exp(-((t - .28) / .14) ** 2) * 90)[..., None]
save('carbon', cb)

# LSPD: чёрный верх, белый низ под 12°, мигалки
edge = H * .5 + (xx - W / 2) * np.tan(np.radians(-12)) * .3
p = np.where(yy[..., None] < edge[..., None], np.array([14, 16, 22]), np.array([236, 238, 240])).astype(np.float32)
red = np.exp(-(((xx - W * .18) / 90) ** 2 + ((yy - H * .25) / 40) ** 2))
blue = np.exp(-(((xx - W * .82) / 90) ** 2 + ((yy - H * .25) / 40) ** 2))
p += red[..., None] * np.array([255, 30, 40]) * 1.1 + blue[..., None] * np.array([30, 80, 255]) * 1.1
p[(np.abs(yy - edge) < 3)] = [200, 160, 40]
save('police', p)

# Неон Вайс-Сити
n = ramp([(0, hexc('#ff2fb4')), (.5, hexc('#9b3dff')), (1, hexc('#1fe6ff'))], xx / W)
n *= (.75 + .25 * (np.sin(yy * 1.4) > -.2))[..., None]
n += (np.exp(-((t - .5) / .18) ** 2) * 90)[..., None]
save('neon', n)

# Наличные
base = ramp([(0, hexc('#1f4d2b')), (.5, hexc('#6fa577')), (1, hexc('#1d4628'))], t)
guil = (np.sin(xx / 6 + np.sin(yy / 9) * 3) * np.sin(yy / 4 + np.sin(xx / 15) * 2))
base += guil[..., None] * np.array([18, 30, 18])
oval = np.exp(-(((xx - W * .5) / 90) ** 2 + ((yy - H * .5) / 40) ** 2))
base += oval[..., None] * np.array([60, 70, 45])
im = Image.fromarray(np.clip(base, 0, 255).astype(np.uint8)); d = ImageDraw.Draw(im)
for x in range(-20, W, 80):
    d.text((x + 30, 50), '$100', fill=(190, 225, 180))
save('cash', np.asarray(im, np.float32))

# Граффити
gr = np.full((H, W, 3), 214, np.float32) + (noise(3, 0)[..., None] - .5) * 30
im = Image.fromarray(np.clip(gr, 0, 255).astype(np.uint8)); d = ImageDraw.Draw(im, 'RGBA')
cols = ['#ff2d8a', '#18d1ff', '#ffe11a', '#7bff3a', '#ff6a00', '#8a2bff']
for i in range(26):
    col = hexc(cols[i % len(cols)]); r = rng.integers(18, 48); x = rng.integers(0, W); y = rng.integers(0, H)
    d.ellipse([x - r, y - r, x + r, y + r], fill=col + (210,))
im = im.filter(ImageFilter.GaussianBlur(5)); d = ImageDraw.Draw(im, 'RGBA')
for i in range(30):
    x = rng.integers(0, W); y = rng.integers(10, H - 20); col = hexc(cols[rng.integers(0, len(cols))])
    d.line([x, y, x, y + rng.integers(15, 50)], fill=col + (230,), width=3)
im = im.filter(ImageFilter.GaussianBlur(0.8))
a = np.asarray(im, np.float32); spk = rng.random((H, W)) > .985
a[spk] = [20, 20, 20]
save('graffiti', a)

# Асфальт с разметкой
asf = 92 + (noise(1, 0) - .5) * 70 + (noise(8, 2) - .5) * 40
asf = asf[..., None] * np.array([1, 1, 1.03])
for y0 in (50, 72):
    m = (np.abs(yy - y0) < 7)
    asf[m] = np.array([235, 180, 20]) * (.85 + .15 * noise(2, 0)[m])[..., None]
save('asphalt', asf)

# Камуфляж Форт-Занкудо
n1 = noise(24, 6); n2 = noise(14, 4)
cam = np.zeros((H, W, 3), np.float32) + hexc('#8a8458')
cam[n1 > .55] = hexc('#5a5a38'); cam[n2 > .62] = hexc('#c2b27c'); cam[(n1 < .38) & (n2 < .45)] = hexc('#34352a')
save('camo', cam + (noise(1, 0)[..., None] - .5) * 16)

# Закат Лос-Сантоса
sun = ramp([(0, hexc('#2a1048')), (.35, hexc('#c2316f')), (.62, hexc('#ff8a3d')), (1, hexc('#ffd56a'))], t)
bars = (t > .55) & (np.sin(yy * (0.5 + t)) > .55)
sun[bars] *= .35
save('sunset', sun)

# Рифлёный металл
dp = 150 + brushed(60)
dp = np.repeat(dp[..., None], 3, 2) * np.array([1, 1.02, 1.05])
u = (xx + yy) % 24; v = (xx - yy) % 24
for ox in (0, 12):
    du = ((xx + ox) % 24 - 12); dv = (yy % 24 - 12)
    rx = du * .8 + dv * .6; ry = -du * .6 + dv * .8
    bump = np.exp(-((rx / 7) ** 2 + (ry / 1.8) ** 2))
    dp += bump[..., None] * 90 * np.sign(ry - .3)[..., None] * -1 + bump[..., None] * 30
save('plate', dp)

# Ночной город — кадр из игры
img = Image.open(ROOT / 'public/media/hero-night.webp').convert('RGB')
w0, h0 = img.size
cw = int(w0 * .8); ch = int(cw * H / W); x0 = int(w0 * .12); y0 = int(h0 * .14)
crop = img.crop((x0, y0, x0 + cw, y0 + ch))
crop = crop.resize((W, H), Image.LANCZOS)
ci = np.asarray(crop, np.float32) * 2.1 + 30
save('city', ci)
