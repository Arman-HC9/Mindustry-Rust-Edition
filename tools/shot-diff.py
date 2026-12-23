#!/usr/bin/env python3
"""Compares the screenshots of the two games: tools/shot-diff.py <folder of tools/ui-compare.sh (SHOTS=1)>... [-t <threshold>] [-o <picture>] [-n <regions>]

Prints the regions of each picture where the original and the port differ; `-o` writes them side by side (original, port, difference) in a picture. The folder is
that of one steps file (`<out>/<name>`), with `java/shots` and `rust/shots`. With the action `view:<x>,<y>,<scale>` the regions are also given in tiles.
"""
import argparse, os, re, sys
import numpy as np
from PIL import Image, ImageDraw

ap = argparse.ArgumentParser()
ap.add_argument("folders", nargs="+")
ap.add_argument("-t", type=int, default=24, help="difference of a color that counts (0-255)")
ap.add_argument("-m", type=int, default=12, help="the smallest number of different pixels of a region")
ap.add_argument("-o", help="picture of the regions")
ap.add_argument("-n", type=int, default=24, help="regions in the picture")
ap.add_argument("-c", type=int, default=16, help="size of the cells that are put together")
args = ap.parse_args()


def regions(mask, cell):
    """the groups of neighbouring cells that have different pixels: (count, x1, y1, x2, y2)"""
    h, w = mask.shape
    ph, pw = -h % cell, -w % cell
    m = np.pad(mask, ((0, ph), (0, pw)))
    counts = m.reshape(m.shape[0] // cell, cell, m.shape[1] // cell, cell).sum(axis=(1, 3))
    seen = np.zeros(counts.shape, bool)
    out = []
    for r, c in zip(*np.nonzero(counts)):
        if seen[r, c]: continue
        seen[r, c] = True
        stack, total, box = [(r, c)], 0, [c, r, c, r]
        while stack:
            y, x = stack.pop()
            total += int(counts[y, x])
            box = [min(box[0], x), min(box[1], y), max(box[2], x), max(box[3], y)]
            for dy in (-1, 0, 1):
                for dx in (-1, 0, 1):
                    a, b = y + dy, x + dx
                    if 0 <= a < counts.shape[0] and 0 <= b < counts.shape[1] and counts[a, b] and not seen[a, b]:
                        seen[a, b] = True
                        stack.append((a, b))
        out.append((total, box[0] * cell, box[1] * cell, min((box[2] + 1) * cell, w), min((box[3] + 1) * cell, h)))
    return sorted(out, reverse=True)


pieces = []
same = total = 0
for folder in args.folders:
    views = {}
    steps = os.path.join(folder, "steps.txt")
    if os.path.exists(steps):
        for l in open(steps, encoding="utf-8"):
            m = re.match(r"\+?([^=]+?)\s*=(.*)", l)
            v = m and re.findall(r"view:([\d.-]+),([\d.-]+),([\d.]+)", m.group(2))
            if v: views[m.group(1).strip()] = tuple(map(float, v[-1]))
    a, b = os.path.join(folder, "java/shots"), os.path.join(folder, "rust/shots")
    names = sorted(set(os.listdir(a)) | set(os.listdir(b)), key=lambda n: [int(x) if x.isdigit() else x for x in re.split(r"(\d+)", n)])
    for n in names:
        total += 1
        if not (os.path.exists(os.path.join(a, n)) and os.path.exists(os.path.join(b, n))):
            print(f"{n}: missing in {'java' if os.path.exists(os.path.join(b, n)) else 'rust'}")
            continue
        x, y = (Image.open(os.path.join(d, n)).convert("RGB") for d in (a, b))
        if x.size != y.size:
            print(f"{n}: size {x.size} {y.size}")
            continue
        i, j = np.asarray(x).astype(int), np.asarray(y).astype(int)
        d = np.abs(i - j).max(axis=2)
        found = [r for r in regions(d > args.t, args.c) if r[0] >= args.m]
        if not found:
            same += 1
            continue
        print(f"{n}: {len(found)} regions")
        view = views.get(n[:-4])
        for r in found:
            at = ""
            if view:
                px = 8 * view[2]
                at = f"  tiles {view[0] + ((r[1] + r[3]) / 2 - x.width / 2) / px:.1f},{view[1] - ((r[2] + r[4]) / 2 - x.height / 2) / px:.1f}"
            print(f"   {r[0]:6} pixels  {r[1]},{r[2]} {r[3] - r[1]}x{r[4] - r[2]}  max {d[r[2]:r[4], r[1]:r[3]].max()}{at}")
            box = (max(r[1] - 16, 0), max(r[2] - 16, 0), min(r[3] + 16, x.width), min(r[4] + 16, x.height))
            pieces.append((r[0], f"{n[:-4]} {r[1]},{r[2]}{at}", x.crop(box), y.crop(box), Image.fromarray(np.clip(d[box[1]:box[3], box[0]:box[2]] * 2, 0, 255).astype("uint8"))))
print(f"{same}/{total} pictures identical (threshold {args.t})")

if args.o and pieces:
    pieces.sort(key=lambda p: -p[0])
    rows, y = [], 0
    for _, name, *ims in pieces[:args.n]:
        k = min(1, 420 / max(ims[0].width, 1), 300 / max(ims[0].height, 1))
        if k < 1 or ims[0].width < 210: ims = [m.resize((max(1, int(m.width * (k if k < 1 else 2))), max(1, int(m.height * (k if k < 1 else 2)))), Image.NEAREST) for m in ims]
        rows.append((y, name, ims))
        y += ims[0].height + 18
    sheet = Image.new("RGB", (max(sum(m.width + 6 for m in r[2]) for r in rows), y), (30, 30, 30))
    dr = ImageDraw.Draw(sheet)
    for y, name, ims in rows:
        dr.text((2, y + 2), name, fill=(255, 255, 0))
        x = 0
        for m in ims:
            sheet.paste(m.convert("RGB"), (x, y + 16))
            x += m.width + 6
    sheet.save(args.o)
sys.exit(0 if same == total else 1)
