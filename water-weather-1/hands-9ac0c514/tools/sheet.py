from PIL import Image, ImageDraw, ImageFont
R = "/workspace/reports/water-weather-1/hands/raw/"
try:
    F = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 22)
    FS = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 17)
except Exception:
    F = FS = ImageFont.load_default()
W, H = 640, 400
cols = [
    ("BEFORE main 79b053b9 · Classic", "mc"),
    ("AFTER head 9ac0c514 · Classic", "hc"),
    ("BEFORE main 79b053b9 · Minimal", "mm"),
    ("AFTER head 9ac0c514 · Minimal", "hm"),
]
rows = [
    ("Esc · Comfort tab (Graphics · Medium, Online grey)", "00a-esc-comfort"),
    ("Esc · HUD tab (preset proof, Online grey)", "00b-esc-hud"),
    ("Sanctuary cobblestone yard (head: POWRUSH_WW1_WEATHER=shower)", "01-yard"),
    ("Sanctuary moat, east shore", "05-moat"),
    ("Sanctuary moat, further along shore", "08-moat-far"),
]
LW = 0
top = 70
sheet = Image.new("RGB", (W * 4, top + (H + 30) * len(rows)), (18, 18, 24))
d = ImageDraw.Draw(sheet)
d.text((12, 10), "WATER-WEATHER-1 · PR #1468 · Hands before/after live-client stills · Xvfb 1280x800 :291 · Graphics Medium · 4 runs, 0 panics / 0 ERRORs", font=F, fill="white")
for i, (lab, _) in enumerate(cols):
    d.text((i * W + 12, 40), lab, font=F, fill=(255, 220, 120) if "AFTER" in lab else (170, 200, 255))
for j, (rl, key) in enumerate(rows):
    y = top + j * (H + 30)
    d.text((12, y + 4), rl, font=FS, fill="white")
    for i, (_, run) in enumerate(cols):
        im = Image.open(f"{R}{run}/{run}-{key}.jpg").resize((W, H), Image.LANCZOS)
        sheet.paste(im, (i * W, y + 30))
        d.rectangle((i * W, y + 30, i * W + W - 1, y + 30 + H - 1), outline=(90, 90, 100))
sheet.save("/workspace/reports/water-weather-1/sheet.jpg", quality=90)
sheet.crop((0, 0, sheet.width, sheet.height // 2)).save("/workspace/reports/water-weather-1/hands/raw/sheet-top.jpg", quality=90)
sheet.crop((0, sheet.height // 2, sheet.width, sheet.height)).save("/workspace/reports/water-weather-1/hands/raw/sheet-bot.jpg", quality=90)
print(sheet.size)
