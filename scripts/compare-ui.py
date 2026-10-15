#!/usr/bin/env python3
"""Compare native UI captures to a declared reference, without resizing either.

Requires Pillow. Metrics are literal image differences, never a feature-parity
score. Regions let terrain (an independent algorithm) be assessed separately.
"""
import argparse
import hashlib
import json
from pathlib import Path
from PIL import Image, ImageChops, ImageStat


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def measure(a, b):
    diff = ImageChops.difference(a, b)
    stat = ImageStat.Stat(diff)
    histogram = diff.convert('L').histogram()
    total = a.width * a.height
    exact = sum(1 for pixel in diff.getdata() if pixel == (0, 0, 0))
    return {
        'pixels': total,
        'exactly_equal_pixels': exact,
        'mean_absolute_error_rgb_0_255': sum(stat.mean) / 3,
        'rms_error_rgb_0_255': (sum(x * x for x in stat.rms) / 3) ** 0.5,
        'grayscale_error_histogram': histogram,
        'changed_bbox': diff.getbbox(),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('reference')
    parser.add_argument('capture')
    parser.add_argument('--regions', help='JSON object mapping region names to [left,top,right,bottom]')
    parser.add_argument('--diff', help='Write an amplified visual difference PNG')
    args = parser.parse_args()
    ref = Image.open(args.reference).convert('RGB')
    actual = Image.open(args.capture).convert('RGB')
    if ref.size != actual.size:
        raise SystemExit(f'Image sizes differ: reference {ref.size}, capture {actual.size}. Capture the same size/scale; no implicit resampling is performed.')
    regions = json.loads(Path(args.regions).read_text()) if args.regions else {'whole_image': [0, 0, *ref.size]}
    output = {'reference': str(args.reference), 'reference_sha256': digest(args.reference), 'capture': str(args.capture), 'capture_sha256': digest(args.capture), 'size': ref.size, 'regions': {}}
    for name, box in regions.items():
        if len(box) != 4 or not (0 <= box[0] < box[2] <= ref.width and 0 <= box[1] < box[3] <= ref.height):
            raise SystemExit(f'Invalid region {name}: {box}')
        output['regions'][name] = {'box': box, **measure(ref.crop(box), actual.crop(box))}
    if args.diff:
        diff = ImageChops.difference(ref, actual).point(lambda n: min(255, n * 4))
        diff.save(args.diff)
    print(json.dumps(output, indent=2))


if __name__ == '__main__':
    main()
