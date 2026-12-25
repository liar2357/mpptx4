use anyhow::{Context, Result, ensure};
use roxmltree::{Document, Node};
use std::{
    fs::File,
    io::Read,
    path::{Component, Path, PathBuf},
};
use zip::ZipArchive;
pub type Slide = Vec<(usize, String)>;

fn line(s: &str) -> Result<(usize, String)> {
    let s = s.trim();
    if let Some((prefix, body)) = s.split_once('「')
        && (prefix.is_empty() || prefix.len() == 1 && prefix.as_bytes()[0].is_ascii_alphabetic())
    {
        let c = prefix.bytes().next().unwrap_or(b'A');
        ensure!((b'A'..=b'F').contains(&c), "未定義の話者 {prefix}");
        let body = body
            .strip_suffix('」')
            .context("閉じ括弧がありません")?
            .trim();
        ensure!(!body.is_empty(), "空の台詞です");
        return Ok(((c - b'A') as usize, body.into()));
    }
    Ok((0, s.into()))
}

fn notes(xml: &str) -> Result<Slide> {
    let doc = Document::parse(xml)?;
    let mut text = String::new();
    for sp in doc.descendants().filter(|n| {
        n.has_tag_name("sp")
            && n.descendants()
                .any(|p| p.has_tag_name("ph") && p.attribute("type") == Some("body"))
    }) {
        for p in sp.descendants().filter(|n| n.has_tag_name("p")) {
            for n in p.descendants() {
                if n.has_tag_name("t") {
                    text.push_str(n.text().unwrap_or_default())
                }
                if n.has_tag_name("br") {
                    text.push('\n')
                }
            }
            text.push('\n');
        }
    }
    text.lines()
        .enumerate()
        .filter(|(_, s)| !s.trim().is_empty())
        .map(|(i, s)| line(s).with_context(|| format!("{} 行目", i + 1)))
        .collect()
}

struct Deck(ZipArchive<File>);
impl Deck {
    fn xml(&mut self, path: &Path) -> Result<String> {
        let mut s = String::new();
        self.0
            .by_name(path.to_str().context("invalid path")?)?
            .take(32 * 1024 * 1024)
            .read_to_string(&mut s)?;
        Ok(s)
    }
    fn rels(&mut self, path: &Path) -> Result<String> {
        let mut name = path.file_name().context("missing filename")?.to_owned();
        name.push(".rels");
        let file = path.with_file_name("_rels").join(name);
        if self
            .0
            .index_for_name(file.to_str().context("invalid path")?)
            .is_none()
        {
            return Ok("<Relationships/>".into());
        }
        self.xml(&file)
    }
}
fn target(base: &Path, n: Node) -> Result<PathBuf> {
    ensure!(
        n.attribute("TargetMode") != Some("External"),
        "外部参照には未対応です"
    );
    let mut p = base.parent().context("invalid base")?.to_path_buf();
    for part in Path::new(n.attribute("Target").context("missing Target")?).components() {
        match part {
            Component::RootDir => p.clear(),
            Component::Normal(x) => p.push(x),
            Component::ParentDir => ensure!(p.pop(), "invalid relationship"),
            _ => (),
        }
    }
    Ok(p)
}
fn read_slide(d: &mut Deck, path: &Path) -> Result<Option<Slide>> {
    let xml = d.xml(path)?;
    if matches!(
        Document::parse(&xml)?.root_element().attribute("show"),
        Some("0" | "false")
    ) {
        return Ok(None);
    }
    let rels = d.rels(path)?;
    for n in Document::parse(&rels)?.descendants() {
        if n.attribute("Type")
            .is_some_and(|t| t.ends_with("/notesSlide"))
        {
            return Ok(Some(notes(&d.xml(&target(path, n)?)?)?));
        }
    }
    Ok(Some(vec![]))
}
pub fn read(file: &Path) -> Result<Vec<Slide>> {
    let mut d = Deck(ZipArchive::new(File::open(file)?)?);
    let path = Path::new("ppt/presentation.xml");
    let xml = d.xml(path)?;
    let rels = d.rels(path)?;
    let links = Document::parse(&rels)?;
    let mut slides = vec![];
    for (i, n) in Document::parse(&xml)?
        .descendants()
        .filter(|n| n.has_tag_name("sldId"))
        .enumerate()
    {
        let id = n
            .attributes()
            .find(|a| a.name() == "id" && a.namespace().is_some())
            .context("missing r:id")?
            .value();
        let rel = links
            .descendants()
            .find(|r| r.attribute("Id") == Some(id))
            .context("missing slide relationship")?;
        if let Some(s) = read_slide(&mut d, &target(path, rel)?)
            .with_context(|| format!("スライド {}", i + 1))?
        {
            slides.push(s)
        }
    }
    ensure!(!slides.is_empty(), "表示対象のスライドがありません");
    Ok(slides)
}
#[test]
fn script() {
    let xml = r#"<sp><ph type="body"/><p><t> B「</t><t>こんにちは」</t><br/><t>「次」</t></p><p/><p><t>本文</t></p></sp>"#;
    assert_eq!(
        notes(xml).unwrap(),
        [
            (1, "こんにちは".into()),
            (0, "次".into()),
            (0, "本文".into())
        ]
    );
    assert!(line("G「例」").is_err());
    assert!(line("F「例").is_err());
}
