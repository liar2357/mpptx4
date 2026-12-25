"""Run interactively after reviewing the VOICEVOX terms."""
import os
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

from pptx import Presentation

binary = Path(sys.argv[1]).resolve()
with TemporaryDirectory() as tmp:
    deck = Presentation()
    for who in "ABCDEF":
        slide = deck.slides.add_slide(deck.slide_layouts[5])
        slide.shapes.title.text = who
        slide.notes_slide.notes_text_frame.text = f"{who}「こんにちは。音声のテストです。」"
    for name in ("initial", "cached"):
        src = Path(tmp) / f"{name}.pptx"
        deck.save(src)
        env = os.environ.copy()
        if name == "cached":
            env.update(https_proxy="http://127.0.0.1:1", no_proxy="", NO_PROXY="")
        output = subprocess.check_output([binary, src], env=env, text=True)
        assert output.count("VOICEVOX:") == 6
        samples = subprocess.check_output(["ffmpeg", "-v", "error", "-i", src.with_suffix(".mp4"),
                                           "-f", "s16le", "-"])
        assert len(samples) > 6 * 24000 * 2 and any(samples)
        # All six names and the heading must be visible for the final 150 frames.
        assert not any(samples[-5 * 24000 * 2:])
        frames = subprocess.check_output([
            "ffmpeg", "-v", "error", "-sseof", "-6", "-i", src.with_suffix(".mp4"),
            "-vf", "scale=480:270", "-pix_fmt", "gray", "-f", "rawvideo", "-"
        ])
        size = 480 * 270
        assert frames[-151 * size + 240] > 200
        for offset in range(1, 151):
            start = len(frames) - offset * size
            frame = frames[start:start + size]
            assert frame[0] < 10
            for y in (63, 97, 119, 141, 163, 185, 207):
                assert max(frame[(y-8)*480:(y+8)*480]) > 80
