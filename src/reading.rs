//! ノートの読み指定を音声合成に渡す直前に展開する。
fn kanji(c: char) -> bool {
    matches!(c, '一'..='鿿' | '㐀'..='䶿' | '々')
}

fn identifier(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn annotation(rest: &str) -> Option<(&str, &str)> {
    let (body, close) = if let Some(body) = rest.strip_prefix('(') {
        (body, ')')
    } else {
        (rest.strip_prefix('（')?, '）')
    };
    let (reading, tail) = body.split_once(close)?;
    if !reading.is_empty()
        && reading
            .chars()
            .all(|c| matches!(c, 'ぁ'..='ゖ' | 'ァ'..='ヶ' | 'ー'))
    {
        Some((reading, tail))
    } else {
        None
    }
}

pub fn for_speech(mut text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    while let Some(first) = text.chars().next() {
        let same: fn(char) -> bool = if kanji(first) {
            kanji
        } else if identifier(first) {
            identifier
        } else {
            output.push(first);
            text = &text[first.len_utf8()..];
            continue;
        };
        let end = text.find(|c| !same(c)).unwrap_or(text.len());
        let (word, rest) = text.split_at(end);
        if (kanji(first) || word.bytes().any(|b| b.is_ascii_alphabetic()))
            && let Some((reading, tail)) = annotation(rest)
        {
            output.push_str(reading);
            text = tail;
        } else {
            output.push_str(if word.eq_ignore_ascii_case("Rust") {
                "ラスト"
            } else {
                word
            });
            text = rest;
        }
    }
    output
}

#[test]
fn readings() {
    assert_eq!(
        for_speech("Rustの値(あたい)を読む。Python（パイソン）"),
        "ラストのあたいを読む。パイソン"
    );
    assert_eq!(
        for_speech("RUST(アールユーエスティー)とrust"),
        "アールユーエスティーとラスト"
    );
    let unchanged = "値上げ、数値、Trust、Rusty、Rust_2、値(例)、A(1)、(あたい)、値()、値(あたい";
    assert_eq!(for_speech(unchanged), unchanged);
}

#[test]
#[ignore = "初回取得済みの Open JTalk 辞書が必要"]
fn pronunciation() -> anyhow::Result<()> {
    use voicevox_core::blocking::{OpenJtalk, TextAnalyzer};
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::PathBuf::from(std::env::var_os("HOME").unwrap()).join(".local/share")
        });
    let dict = OpenJtalk::new(
        base.join("mpptx4/0.17.1/runtime/open_jtalk_dic_utf_8-1.11")
            .to_str()
            .unwrap(),
    )?;
    let phrases = dict.analyze(&for_speech("Rustの値(あたい)"))?;
    let kana: String = phrases
        .iter()
        .flat_map(|p| &p.moras)
        .map(|m| m.text.as_str())
        .collect();
    assert_eq!(kana, "ラストノアタイ");
    Ok(())
}
