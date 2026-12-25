# mpptx4

PowerPoint の発表者ノートに台本を書いて、ナレーション付きの MP4 を作成する Linux 向け CLI です。VOICEVOX の 6 人の話者を使い分けられます。変換は手元の PC で行い、PPTX や台本を外部に送信しません。

[リリース一覧](https://github.com/liar2357/mpptx4/releases) · [台本の書き方](#台本) · [困ったとき](#困ったとき) · [MIT ライセンス](LICENSE) · [第三者のライセンス](THIRD_PARTY_NOTICES.txt)

## はじめての変換

Linux x86_64 でユーザー名前空間が利用できる環境を用意してください。AppImage には LibreOffice と FFmpeg が含まれています。音声を初めて使うときはインターネット接続が必要です。

1. [Releases](https://github.com/liar2357/mpptx4/releases) の **Assets** から `mpptx4-x86_64.AppImage` をダウンロードします。開発版の入手方法は[自動ビルドと公開](#自動ビルドと公開)を参照してください。
2. スライドの発表者ノートに `A「こんにちは。今日は Rust を紹介します」` と書き、`presentation.pptx` として保存します。
3. AppImage と PPTX を同じフォルダーに置き、そのフォルダーで端末を開いて実行します。

```sh
chmod +x mpptx4-x86_64.AppImage
./mpptx4-x86_64.AppImage presentation.pptx
```

4. 初回は表示される音声の利用規約を確認し、同意する場合は `yes` と入力します。ダウンロードが終わると変換が続きます。
5. 変換後、入力と同じフォルダーの **`presentation.mp4`** を再生してください。元の PPTX は変更しません。既存の MP4 は上書きしません。

ファイル名に空白がある場合は `./mpptx4-x86_64.AppImage "発表 資料.pptx"` のように引用符で囲みます。`--help` で書式と話者一覧を確認できます。

## 台本

発表者ノートに **1 行につき 1 発話** を書きます。画面上のスライド本文は読み上げません。

| 記号 | 話者 | 記号 | 話者 |
| --- | --- | --- | --- |
| A | 四国めたん | D | 波音リツ |
| B | ずんだもん | E | 玄野武宏 |
| C | 春日部つむぎ | F | 青山龍星 |

```text
A「Rust で値(あたい)を取得します」
B「どんな特徴がありますか？」
話者を省略すると四国めたんが読みます。
```

話者記号は半角大文字の A〜F を使います。記号を省いた行と括弧のない行は A が読み、空行は無視します。

### 読み方の指定

- `Rust` は大文字・小文字を問わず、単独の英単語なら「ラスト」と読みます。`Rusty` や `Rust_2` はそのまま渡します。
- `値(あたい)`、`Python（パイソン）` のように、直後の丸括弧にひらがな・カタカナで読みを書くと、その読みだけを発音します。指定はその箇所だけに適用し、自動補正より優先します。
- 直前の連続した漢字、または英字を含む半角英数字・アンダースコアのまとまりが対象です。`設定値(せっていち)` のようにまとまり全体の読みを書きます。かなの補足を読み指定にしたくないときは、括弧の前に空白を入れてください。
- 読み指定のない「値」と Rust 以外の英単語の読みは VOICEVOX に任せます。

### 音声データとクレジット

初回に辞書、音声モデル、ONNX Runtime と同意記録を `$XDG_DATA_HOME/mpptx4/0.17.1`（既定は `~/.local/share/mpptx4/0.17.1`）に保存します。同じユーザーで必要なデータが揃っていれば、次回からオフラインで変換できます。

使用した話者のクレジットを動画の末尾に 5 秒間表示し、端末にも出力します。公開前に [VOICEVOX 音声モデルと各話者の利用規約](https://github.com/VOICEVOX/voicevox_vvm/blob/0.17.1/README.md) を確認してください。用途や利用者によって追加の条件があります。動画を編集して末尾をカットするときは、必要なクレジットが残るようにしてください。

## 出力と制限

- 1920×1080、30 fps の MP4（映像 H.264、音声 AAC）です。スライド全体を縦横比を保って中央に配置し、余白は黒で埋めます。
- 読み上げ終了の約 1 秒後に次のスライドへ進みます。台本がないスライドは無音で 3 秒間です。全編に台本がなければ音声データの取得とクレジット表示を省きます。
- 非表示スライドは除外します。アニメーションや埋め込み動画は再生しません。LibreOffice の描画や利用できるフォントによって表示が変わることがあります。

## 困ったとき

| 症状 | 対処 |
| --- | --- |
| 実行時に Permission denied と表示される | AppImage に上記の `chmod +x` で実行権限を付けます。 |
| FUSE が使えない | `APPIMAGE_EXTRACT_AND_RUN=1 ./mpptx4-x86_64.AppImage presentation.pptx` で展開実行します。ユーザー名前空間は引き続き必要です。 |
| 出力先が既に存在する | 既存の MP4 を別名で保存するか、入力ファイル名を変えます。 |
| 発音が意図と違う | ノートで `値(あたい)` のように読みを指定します。 |
| 進捗やエラーを記録したい | 初回の同意を済ませてからコマンドの末尾に `2>conversion.log` を付けます。端末の進捗バーが行単位のログに変わります。 |

## ライセンス

mpptx4 の自作コードと文書には **[MIT License](LICENSE)** を適用します。再利用・再配布の際は著作権表示と許諾文を保持してください。

AppImage に含まれる第三者のソフトウェアには、それぞれの条件が適用されます。[第三者のライセンスと著作権表示](THIRD_PARTY_NOTICES.txt) に Rust の依存関係と主要な同梱物の通知文を収録しています。初回に取得する音声データと生成音声の利用条件は[音声データとクレジット](#音声データとクレジット)を参照してください。

### AppImage を再配布する方へ

- [VOICEVOX CORE のソースコード](https://github.com/VOICEVOX/voicevox_core/blob/0.17.1/LICENSE) は MIT です。音声モデルには別の規約があります。
- [FFmpeg](https://ffmpeg.org/legal.html) は本ビルドでは GPL v3 以降です。[Poppler](https://poppler.freedesktop.org/) や GNU の各ツールにも GPL の条件があります。[LibreOffice](https://www.libreoffice.org/about-us/licenses/) とその同梱物、Noto Sans CJK などの条件も確認してください。
- AppImage を `./mpptx4-x86_64.AppImage --appimage-extract` で展開すると、`squashfs-root/` に `LICENSE`、`THIRD_PARTY_NOTICES.txt`、`NotoSansCJK-LICENSE`、Nix ストアの収録一覧 `nix-store-paths.txt` があります。
- 配布前に、実際の同梱物ごとの告知とソース提供条件を確認してください。たとえば [GPL v3 第 6 条](https://www.gnu.org/licenses/gpl-3.0.html#section6) に従いネット配布する場合は、対象バイナリに対応するソースやビルド用スクリプトを入手できるようにし、入手方法を配布ページに明示してください。現在の自動ビルドでは第三者の対応ソース一式は生成・公開しません。

## 開発

Nix Flakes と direnv を使用します。初回はプロジェクトで `direnv allow` を実行します。
direnv がない場合は `nix develop` で開発シェルに入れます。

```sh
cargo build --locked
cargo test --locked
cargo clippy --all-targets -- -D warnings
python3 tests/video.py target/debug/mpptx4
bash packaging/build.sh
python3 tests/video.py dist/mpptx4-x86_64.AppImage
```

AppImage は同梱する Nix ストアを Bubblewrap でプロセス専用の /nix に配置します。
ホストのファイルを読み書きできるため、信頼できる資料で使用してください。
配布前に同梱物のライセンス表示・ソース提供条件と対象環境での動作を確認してください。

音声モデルの利用規約を確認したうえで、対話式の
`python3 tests/speech.py dist/mpptx4-x86_64.AppImage` を実行すると、
6 人の読み上げとキャッシュ再利用時の変換を検査できます。

### 自動ビルドと公開

開発版は GitHub にログインし、[Actions の AppImage](https://github.com/liar2357/mpptx4/actions/workflows/appimage.yml) から対象の `main` の実行を開き、Artifacts の `mpptx4-x86_64` をダウンロードして ZIP を展開します。保存期間は 7 日間です。

PR の作成・更新時は静的解析とテストを実行します。`main` への push（PR のマージを含む）では検証成功後に AppImage を生成します。1 回の push に複数のコミットが含まれる場合は最後のコミットが対象になります。

`v0.1.0` の形式のバージョンタグを GitHub に push すると、そのタグのソースを検証・ビルドし、AppImage と自動生成したリリースノートを GitHub Releases に公開します。タグを付ける前に配布条件と実音声での動作を確認してください。`v0.1.0-rc.1` などのプレリリースタグは対象外です。
