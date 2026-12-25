use crate::run;
use anyhow::{Context, Result, ensure};
use std::{
    collections::BTreeSet,
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};
use voicevox_core::{
    StyleId,
    blocking::{Onnxruntime, OpenJtalk, Synthesizer, VoiceModelFile},
};

pub const CAST: [(&str, u32); 6] = [
    ("四国めたん", 2),
    ("ずんだもん", 3),
    ("春日部つむぎ", 8),
    ("波音リツ", 9),
    ("玄野武宏", 11),
    ("青山龍星", 13),
];

fn fetch(path: &Path, url: &str, hash: &str) -> Result<()> {
    let check = |p: &Path| -> Result<bool> {
        let out = Command::new("sha256sum").arg(p).output()?;
        Ok(out.status.success()
            && String::from_utf8_lossy(&out.stdout)
                .split_whitespace()
                .next()
                == Some(hash))
    };
    if path.is_file() && check(path)? {
        return Ok(());
    }
    eprintln!("取得中  {}", url.rsplit('/').next().unwrap_or(url));
    let tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
    run(Command::new("curl")
        .args(["--proto", "=https", "-fsSL", "--retry", "2", url, "-o"])
        .arg(tmp.path()))?;
    ensure!(check(tmp.path())?, "チェックサム不一致: {url}");
    tmp.persist(path)?;
    Ok(())
}
fn data() -> Result<PathBuf> {
    let base = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .context("保存先が不明です")?;
    let root = base.join("mpptx4/0.17.1");
    fs::create_dir_all(&root)?;
    let consent = root.join("accepted");
    if !consent.is_file() {
        eprintln!(
            "音声データを取得します。以下の規約を確認してください。\nhttps://github.com/VOICEVOX/voicevox_vvm/blob/0.17.1/README.md\nhttps://github.com/VOICEVOX/onnxruntime-builder/releases/tag/voicevox_onnxruntime-1.17.3\n同意して続行する場合は yes を入力してください"
        );
        let mut s = String::new();
        std::io::stdin().read_line(&mut s)?;
        ensure!(s.trim() == "yes", "音声データの取得を中止しました");
        fs::write(consent, "0.17.1")?;
    }
    let runtime = root.join("runtime");
    if !runtime.exists() {
        let tmp = tempfile::tempdir_in(&root)?;
        for (url, hash) in [
            (
                "https://github.com/VOICEVOX/onnxruntime-builder/releases/download/voicevox_onnxruntime-1.17.3/voicevox_onnxruntime-linux-x64-1.17.3.tgz",
                "72b5287fdd48dc833a9929f6e9e3826e793b54ce1202181be93f63823a222f58",
            ),
            (
                "https://github.com/r9y9/open_jtalk/releases/download/v1.11.1/open_jtalk_dic_utf_8-1.11.tar.gz",
                "fe6ba0e43542cef98339abdffd903e062008ea170b04e7e2a35da805902f382a",
            ),
        ] {
            let file = tmp.path().join("download.tgz");
            fetch(&file, url, hash)?;
            run(Command::new("tar")
                .arg("-xzf")
                .arg(&file)
                .arg("-C")
                .arg(tmp.path()))?;
            fs::remove_file(file)?;
        }
        fs::rename(tmp.path(), runtime)?;
    }
    Ok(root)
}

pub fn prepare(used: &BTreeSet<usize>) -> Result<impl FnMut(usize, &str) -> Result<Vec<u8>>> {
    let mut engine = None;
    if !used.is_empty() {
        let root = data()?;
        let ort = Onnxruntime::load_once()
            .filename(root.join(
                "runtime/voicevox_onnxruntime-linux-x64-1.17.3/lib/libvoicevox_onnxruntime.so",
            ))
            .perform()?;
        let dict = OpenJtalk::new(
            root.join("runtime/open_jtalk_dic_utf_8-1.11")
                .to_str()
                .context("invalid path")?,
        )?;
        let synth = Synthesizer::builder(ort).text_analyzer(dict).build()?;
        let mut remaining = used.clone();
        for (i, hash) in [
            (
                0,
                "ecd35374d4182cd883cba5040376f7f888cc6ba248b1c2f4cea07cdb34bb1318",
            ),
            (
                3,
                "54aeea4aa51c56e87acc1d406fafc2bd980414c36ebceae0830340b83791d3d7",
            ),
            (
                4,
                "716d2900f6b93ba22119af0e236c32fdbf6fea81c519b5d4830afcb2db349522",
            ),
            (
                15,
                "c29b0c0f8e332fcedc2a5de4b4426feb75fc9f587c314da99af8dbc964287221",
            ),
        ] {
            let file = root.join(format!("{i}.vvm"));
            fetch(
                &file,
                &format!(
                    "https://github.com/VOICEVOX/voicevox_vvm/releases/download/0.17.1/{i}.vvm"
                ),
                hash,
            )?;
            let model = VoiceModelFile::open(file)?;
            let before = remaining.len();
            remaining.retain(|&k| {
                !model.metas().iter().any(|m| {
                    m.name == CAST[k].0 && m.styles.iter().any(|s| s.id == StyleId(CAST[k].1))
                })
            });
            if remaining.len() < before {
                synth.load_voice_model(&model).perform()?;
            }
        }
        ensure!(remaining.is_empty(), "話者が見つかりません: {remaining:?}");
        engine = Some(synth);
    }
    Ok(move |i: usize, text: &str| {
        Ok(engine
            .as_ref()
            .context("音声未初期化")?
            .tts(&crate::reading::for_speech(text), StyleId(CAST[i].1))
            .perform()?)
    })
}
