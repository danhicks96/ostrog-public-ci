"""Verify source rehearsal sprites across Pillow's different zlib encoders."""
import hashlib
import io
import json
from pathlib import Path
import struct


def pixel_hash(data):
    """Bind the dimensions and every RGBA channel, including RGB under zero alpha."""
    from PIL import Image

    with Image.open(io.BytesIO(data), formats=["PNG"]) as image:
        if image.is_animated:
            raise ValueError("unexpected animated rehearsal asset")
        digest = hashlib.sha256(struct.pack(">II", *image.size))
        digest.update(image.convert("RGBA").tobytes())
        return digest.hexdigest()


def references():
    return json.loads(Path(__file__).with_name("ci-rgba.json").read_bytes())


def matches(data, expected, pixels):
    if hashlib.sha256(data).hexdigest() == expected["sha256"]:
        return True
    if pixels is None:
        return False
    reference = pixels[expected["path"]]
    return reference == pixel_hash(data)
