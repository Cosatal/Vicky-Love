#!/usr/bin/env python3
"""Extract Vicki's compact voice pack locally from the full replacement RPF."""
import argparse
import hashlib
import lzma
import mmap
from pathlib import Path
import struct
import tempfile

INDEX = "f8df3065220ee3078abbb4a73acc39a52fb4a44bf4ab7fe39a20e341da66a39b"
VOICES = "920f2778c8141640409de53e6c1e2930947963d32c44d5e9db465bf420d26696"
FULL = "60f936f0e358ac7b65c31cb28d90f3640b42191b85bdab0c6a23e3ed11692c3c"
PATCH = 1 << 63


def extract(source, out):
    index = lzma.decompress(Path(__file__).with_name("index.bin.xz").read_bytes())
    if hashlib.sha256(index).hexdigest() != INDEX:
        raise SystemExit("Invalid offset table")
    with source.open("rb") as file:
        if hashlib.file_digest(file, "sha256").hexdigest() != FULL:
            raise SystemExit("Expected the full Vicki replacement archive for 1.0.2.1")
        with mmap.mmap(file.fileno(), 0, access=mmap.ACCESS_READ) as data, (out / "voices.bin").open("xb") as voices:
            rows = struct.iter_unpack("<QQ", index)
            start, ref = next(rows)
            for end, next_ref in rows:
                if ref & PATCH:
                    if voices.tell() != ref - PATCH:
                        raise SystemExit("Non-sequential voice data")
                    voices.write(data[start:end])
                start, ref = end, next_ref
    with (out / "voices.bin").open("rb") as file:
        if hashlib.file_digest(file, "sha256").hexdigest() != VOICES:
            raise SystemExit("Voice data verification failed")
    (out / "index.bin").write_bytes(index)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("replacement", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    if args.output.exists():
        parser.error("Choose a new output directory")
    with tempfile.TemporaryDirectory(dir=args.output.parent) as tmp:
        folder = Path(tmp) / "audio"
        folder.mkdir()
        extract(args.replacement, folder)
        folder.rename(args.output)
    print("Verified compact pack written to", args.output)
