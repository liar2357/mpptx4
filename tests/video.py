import os
import hashlib
import json
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

from pptx import Presentation
from pptx.dml.color import RGBColor
from pptx.util import Inches

binary = Path(sys.argv[1]).resolve()
with TemporaryDirectory() as tmp:
    for width, height in [(4, 3), (16, 9), (3, 4)]:
        deck = Presentation()
        deck.slide_width = Inches(width)
        deck.slide_height = Inches(height)
        for color in ("FF0000", "0000FF", "00FF00"):
            slide = deck.slides.add_slide(deck.slide_layouts[6])
            fill = slide.background.fill
            fill.solid()
            fill.fore_color.rgb = RGBColor.from_string(color)
        deck.slides[1]._element.set("show", "0")
        ids = deck.slides._sldIdLst
        ids.insert(0, ids[-1])
        src = Path(tmp) / f"資料 {width}.pptx"
        dest = src.with_suffix(".mp4")
        deck.save(src)
        digest = hashlib.sha256(src.read_bytes()).digest()
        result = subprocess.run([binary, src.name], cwd=tmp, check=True, capture_output=True, text=True)
        assert result.stdout.strip() == dest.name
        assert "[2/2 枚完了]" in result.stderr and "\x1b" not in result.stderr
        assert hashlib.sha256(src.read_bytes()).digest() == digest
        info = json.loads(subprocess.check_output(["ffprobe", "-v", "error", "-show_streams", "-of", "json", dest]))
        v, a = info["streams"]
        assert (v["width"], v["height"], v["codec_name"], v["nb_frames"]) == (1920, 1080, "h264", "180")
        assert a["codec_name"] == "aac" and abs(float(a["duration"]) - 6) < .05
        for time, channel in [("2.9", 1), ("3.1", 0)]:
            frame = subprocess.check_output(["ffmpeg", "-v", "error", "-ss", time, "-i", dest, "-frames:v", "1", "-pix_fmt", "rgb24", "-f", "rawvideo", "-"])
            x = (1920 - int(1080 * width / height)) // 2
            for px in [0, x+3, 1919-x-3, 1919]:
                offset = (540*1920+px)*3
                assert (frame[offset+channel] > 230) == (x <= px < 1920-x)
        before = dest.read_bytes()
        assert subprocess.run([binary, src], capture_output=True).returncode
        assert dest.read_bytes() == before

    deck = Presentation()
    slide = deck.slides.add_slide(deck.slide_layouts[6])
    script = slide.notes_slide.notes_text_frame
    src = Path(tmp) / "台本.pptx"
    env = dict(os.environ, XDG_DATA_HOME=tmp)
    for text, message in [("G「不明」", "未定義の話者"), ("B「確認」", "取得を中止")]:
        script.text = text
        deck.save(src)
        result = subprocess.run([binary, src], input="no\n", text=True, capture_output=True, env=env)
        assert result.returncode and message in result.stderr, result.stderr
        assert not src.with_suffix(".mp4").exists()
