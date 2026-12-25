mod pptx;
mod reading;
mod voice;
use anyhow::{Context, Result, ensure};
use hound::{SampleFormat, WavReader, WavSpec, WavWriter};
use std::{
    env, fs,
    io::{self, Cursor, IsTerminal, Write},
    path::Path,
    process::Command,
};
use tempfile::{NamedTempFile, tempdir};

fn run(cmd: &mut Command) -> Result<()> {
    let result = cmd
        .output()
        .with_context(|| format!("{:?} を起動できません", cmd.get_program()))?;
    ensure!(
        result.status.success(),
        "{:?} {}: {} {}",
        cmd.get_program(),
        result.status,
        String::from_utf8_lossy(&result.stderr),
        String::from_utf8_lossy(&result.stdout)
    );
    Ok(())
}
fn render(dir: &Path, count: usize) -> Result<()> {
    run(Command::new("libreoffice")
        .current_dir(dir)
        .arg(format!(
            "-env:UserInstallation=file://{}/profile",
            dir.display()
        ))
        .args([
            "--headless",
            "--convert-to",
            "pdf:impress_pdf_Export",
            "input.pptx",
        ]))?;
    run(Command::new("pdftoppm").current_dir(dir).args([
        "-png",
        "-scale-to",
        "1920",
        "input.pdf",
        "page",
    ]))?;
    let mut pages = vec![];
    for entry in fs::read_dir(dir)? {
        let p = entry?.path();
        if p.extension().is_some_and(|x| x == "png") {
            pages.push(p)
        }
    }
    ensure!(
        pages.len() == count,
        "画像数 {} とスライド数 {count} が一致しません",
        pages.len()
    );
    pages.sort();
    for (i, p) in pages.iter().enumerate() {
        fs::rename(p, dir.join(format!("{i}.png")))?
    }
    Ok(())
}
fn convert(input: &Path) -> Result<()> {
    ensure!(
        input
            .extension()
            .is_some_and(|x| x.eq_ignore_ascii_case("pptx")),
        "PPTX を指定してください"
    );
    let dest = input.with_extension("mp4");
    ensure!(
        !dest.try_exists()?,
        "出力先が既に存在します: {}",
        dest.display()
    );
    eprintln!("PPTX を読み込んでいます");
    let tmp = tempdir()?;
    let dir = tmp.path().canonicalize()?;
    let file = dir.join("input.pptx");
    fs::copy(input, &file)?;
    let slides = pptx::read(&file)?;
    eprintln!("スライドを画像に変換しています（{} 枚）", slides.len());
    render(&dir, slides.len())?;
    let used = slides
        .iter()
        .flatten()
        .map(|x| x.0)
        .collect::<std::collections::BTreeSet<_>>();
    if !used.is_empty() {
        eprintln!("音声合成を準備しています");
    }
    let mut speak = voice::prepare(&used)?;
    let credits = credit_lines(&used);
    encode(&dir, &dest, &slides, &credits, &mut speak)?;
    println!("{}", dest.display());
    for line in credits {
        println!("{line}")
    }
    Ok(())
}
fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    ensure!(args.len() == 1, "使い方: mpptx4 <input.pptx> または --help");
    if args[0] == "--help" || args[0] == "-h" {
        println!(
            "mpptx4 <input.pptx>\n同名の MP4 を作成します（上書き不可）。\nノートに一行ずつ B「台詞」 と記入。話者の省略時は A。\n読み指定の例: 値(あたい)、Python（パイソン）。Rust はラストと読みます。"
        );
        for (i, (name, _)) in voice::CAST.iter().enumerate() {
            println!("{}  {name}", (b'A' + i as u8) as char)
        }
        return Ok(());
    }
    convert(Path::new(&args[0]))
}

fn credit_lines(used: &std::collections::BTreeSet<usize>) -> Vec<String> {
    used.iter()
        .map(|&i| format!("VOICEVOX:{}", voice::CAST[i].0))
        .collect()
}

const CREDIT_SECONDS: u32 = 5;

fn render_credits(dir: &Path, credits: &[String]) -> Result<()> {
    let font = env::var_os("MPPTX4_FONT").context("クレジット用フォントが未設定です")?;
    std::os::unix::fs::symlink(font, dir.join("credits.ttc"))?;
    let mut filters = Vec::new();
    let top = 540 - (credits.len() * 88 + 48) / 2;
    for (i, text) in std::iter::once("音声合成")
        .chain(credits.iter().map(String::as_str))
        .enumerate()
    {
        let file = format!("credit-{i}.txt");
        fs::write(dir.join(&file), text)?;
        let size = if i == 0 { 64 } else { 50 };
        let y = top + i * 88 + if i == 0 { 0 } else { 48 };
        filters.push(format!("drawtext=fontfile=credits.ttc:textfile={file}:fontsize={size}:fontcolor=white:x=(w-text_w)/2:y={y}-text_h/2"));
    }
    run(Command::new("ffmpeg").current_dir(dir).args([
        "-v",
        "error",
        "-f",
        "lavfi",
        "-i",
        "color=black:s=1920x1080:r=30",
        "-vf",
        &filters.join(","),
        "-t",
        &CREDIT_SECONDS.to_string(),
        "-c:v",
        "libx264",
        "-tune",
        "stillimage",
        "-pix_fmt",
        "yuv420p",
        "credits.mp4",
    ]))
}

fn progress(done: usize, total: usize, stage: &str) {
    if io::stderr().is_terminal() {
        let filled = 20 * done / total;
        eprint!(
            "\r\x1b[2K[{}{}] {done}/{total} 枚完了  {stage}",
            "=".repeat(filled),
            " ".repeat(20 - filled)
        );
        if done == total {
            eprintln!();
        }
    } else {
        eprintln!("[{done}/{total} 枚完了] {stage}");
    }
}

fn encode(
    dir: &Path,
    dest: &Path,
    slides: &[pptx::Slide],
    credits: &[String],
    mut speak: impl FnMut(usize, &str) -> Result<Vec<u8>>,
) -> Result<()> {
    let mut audio = WavWriter::create(
        dir.join("audio.wav"),
        WavSpec {
            channels: 1,
            sample_rate: 24000,
            bits_per_sample: 16,
            sample_format: SampleFormat::Int,
        },
    )?;
    let mut list = fs::File::create(dir.join("video.txt"))?;
    for (i, slide) in slides.iter().enumerate() {
        let start = audio.duration();
        for (j, (who, text)) in slide.iter().enumerate() {
            if j == 0 || io::stderr().is_terminal() {
                progress(
                    i,
                    slides.len(),
                    &format!("スライド {}  音声合成 {}/{}", i + 1, j + 1, slide.len()),
                );
            }
            let wav =
                speak(*who, text).with_context(|| format!("スライド {} の音声合成", i + 1))?;
            let mut reader = WavReader::new(Cursor::new(wav))?;
            ensure!(reader.spec() == audio.spec(), "音声形式が一致しません");
            for s in reader.samples::<i16>() {
                audio.write_sample(s?)?
            }
        }
        // 24 kHz / 30 fps = 800 samples per video frame.
        let samples = audio.duration() - start;
        let frames = if slide.is_empty() {
            90
        } else {
            samples.div_ceil(800) + 30
        };
        for _ in samples..frames * 800 {
            audio.write_sample(0i16)?
        }
        progress(i, slides.len(), &format!("スライド {}  映像作成", i + 1));
        let filter = concat!(
            "scale=1920:1080:force_original_aspect_ratio=decrease:force_divisible_by=2,",
            "pad=1920:1080:(ow-iw)/2:(oh-ih)/2,setsar=1"
        );
        run(Command::new("ffmpeg").current_dir(dir).args([
            "-v",
            "error",
            "-loop",
            "1",
            "-framerate",
            "30",
            "-i",
            &format!("{i}.png"),
            "-vf",
            filter,
            "-frames:v",
            &frames.to_string(),
            "-c:v",
            "libx264",
            "-tune",
            "stillimage",
            "-pix_fmt",
            "yuv420p",
            &format!("{i}.mp4"),
        ]))?;
        writeln!(list, "file '{i}.mp4'")?;
    }
    progress(slides.len(), slides.len(), "スライド変換完了");
    if !credits.is_empty() {
        eprintln!("クレジットを作成しています");
        render_credits(dir, credits)?;
        writeln!(list, "file 'credits.mp4'")?;
        for _ in 0..CREDIT_SECONDS * audio.spec().sample_rate {
            audio.write_sample(0i16)?;
        }
    }
    audio.finalize()?;
    eprintln!("映像と音声を MP4 にまとめています");
    let out = NamedTempFile::new_in(dest.parent().unwrap_or(Path::new(".")))?;
    run(Command::new("ffmpeg")
        .current_dir(dir)
        .args([
            "-v",
            "error",
            "-y",
            "-f",
            "concat",
            "-i",
            "video.txt",
            "-i",
            "audio.wav",
            "-c:v",
            "copy",
            "-c:a",
            "aac",
            "-movflags",
            "+faststart",
            "-f",
            "mp4",
        ])
        .arg(out.path().canonicalize()?))?;
    out.persist_noclobber(dest)?;
    Ok(())
}

#[test]
fn narration_timing() -> Result<()> {
    let tmp = tempdir()?;
    let dir = tmp.path();
    let dest = dir.join("test.mp4");
    for i in 0..2 {
        run(Command::new("ffmpeg").current_dir(dir).args([
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            "color=size=32x32",
            "-frames:v",
            "1",
            &format!("{i}.png"),
        ]))?;
    }
    let slides = [vec![(1, "first".into()), (0, "second".into())], vec![]];
    let mut calls = vec![];
    let credits = credit_lines(&[1, 0, 1].into_iter().collect());
    assert_eq!(credits, ["VOICEVOX:四国めたん", "VOICEVOX:ずんだもん"]);
    encode(dir, &dest, &slides, &credits, |who, text| {
        calls.push((who, text.to_owned()));
        let mut buf = Cursor::new(Vec::new());
        let mut writer = WavWriter::new(
            &mut buf,
            WavSpec {
                sample_rate: 24000,
                channels: 1,
                bits_per_sample: 16,
                sample_format: SampleFormat::Int,
            },
        )?;
        for i in 0..12000 {
            writer.write_sample(if i % 48 < 24 { 4000i16 } else { -4000i16 })?;
        }
        writer.finalize()?;
        Ok(buf.into_inner())
    })?;
    assert_eq!(calls, slides[0]);
    let out = Command::new("ffmpeg")
        .arg("-i")
        .arg(dest)
        .args(["-f", "s16le", "-"])
        .output()?;
    ensure!(out.status.success(), "decode failed");
    let samples: Vec<_> = out
        .stdout
        .as_chunks::<2>()
        .0
        .iter()
        .map(|s| i16::from_le_bytes(*s).unsigned_abs())
        .collect();
    assert!((240000..241024).contains(&samples.len()));
    assert!(samples[..24000].iter().filter(|&&s| s > 1000).count() > 21000);
    assert!(samples[25000..].iter().all(|&s| s < 100));
    Ok(())
}
