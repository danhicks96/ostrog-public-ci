"""Check unlabelled 1x recordings against the kinematic trace from check.gd."""

import argparse
import csv
from pathlib import Path

import numpy as np
from PIL import Image

FRAMES = 288
# Offset in the central 800 x 440 crop from the 1600 x 900 review camera.
CX, CY = 400, 220


def regions(dark):
    """Yield eight-connected regions. A diagonal can be one pixel at watch zoom."""
    height, width = dark.shape
    unseen = set(np.flatnonzero(dark).tolist())
    offsets = (-width - 1, -width, -width + 1, -1, 1, width - 1, width, width + 1)
    if dark[:, (0, -1)].any() or dark[(0, height - 1), :].any():
        raise ValueError("A silhouette crossed the review boundary")
    while unseen:
        first = unseen.pop()
        part = {first}
        stack = [first]
        while stack:
            p = stack.pop()
            for offset in offsets:
                q = p + offset
                if q in unseen:
                    unseen.remove(q)
                    part.add(q)
                    stack.append(q)
        yield part


def check(folder, trace):
    for n, (frame, tx, ty, hx, hy) in enumerate(trace):
        path = folder / f"{n:04d}.png"
        if frame != n:
            raise ValueError(f"Expected trace frame {n}")
        with Image.open(path) as image:
            if image.size != (1600, 900):
                raise ValueError(f"{path} needs the 1600 x 900 watch view")
            grey = image.crop((400, 230, 1200, 670)).convert("L")
            dark = np.asarray(grey) < 126
        width = dark.shape[1]
        hip = int(hy + CY) * width + int(hx + CX)
        tip = int(ty + CY) * width + int(tx + CX)
        near_tip = {tip + dx + dy * width for dx in (-1, 0, 1) for dy in (-1, 0, 1)}
        connected = False
        figures = 0
        for part in regions(dark):
            if hip in part and not part.isdisjoint(near_tip):
                connected = True
            if 66 <= n <= 156:
                # Ignore small detached raster specks when counting whole bodies.
                x = [i % width for i in part]
                if max(x) - min(x) >= 6 and max(part) // width - min(part) // width >= 6:
                    figures += 1
        if not connected:
            raise ValueError(f"{path} has a detached tail tip")
        if 66 <= n <= 156 and figures != 9:
            raise ValueError(f"{path} has {figures} distinct shapes, expected nine")
    print(f"{folder}: continuous tail for {FRAMES} frames, nine figures for 91 carry frames")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("trace", type=Path)
    parser.add_argument("folders", type=Path, nargs="+")
    args = parser.parse_args()
    with args.trace.open(newline="") as source:
        trace = [tuple(map(float, row)) for row in csv.reader(source)]
    if len(trace) != FRAMES:
        raise ValueError(f"Expected {FRAMES} trace rows")
    for folder in args.folders:
        check(folder, trace)


if __name__ == "__main__":
    main()
