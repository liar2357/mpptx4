# mpptx4

Linux x86_64 で PowerPoint の発表者ノートを読み上げる MP4 を作成する CLI。

```sh
chmod +x mpptx4-x86_64.AppImage
./mpptx4-x86_64.AppImage --help
./mpptx4-x86_64.AppImage presentation.pptx
```

同じディレクトリに presentation.mp4 を作成する。既存ファイルは上書きしない。
変換中は端末に完了枚数のバーと現在の処理を表示する。標準エラーをファイルに向けると行単位のログを保存できる。

起動にはユーザー名前空間が必要。FUSE を利用できない場合は
`APPIMAGE_EXTRACT_AND_RUN=1` を設定して展開実行する。

## GitHub からの入手方法

- **正式版** はリポジトリの Releases で対象バージョンの Assets から `mpptx4-x86_64.AppImage` をダウンロードする。
- **開発版** は GitHub にログインし、Actions → AppImage で対象の `main` の実行を開く。Artifacts の `mpptx4-x86_64` をダウンロードし、ZIP を展開する。保存期間は 7 日間。

どちらも実行前に上記の `chmod +x` で実行権限を付ける。

## 台本

発表者ノートに一行一発話で記入する。

```text
A「Rust で値(あたい)を取得します」
B「どんな特徴がありますか？」
話者を省略すると四国めたんが読みます。
```

### 読み方の指定

- `Rust` は大文字・小文字を問わず、単独の英単語なら「ラスト」と読む。`Rusty` や `Rust_2` はそのまま渡す。
- `値(あたい)`、`Python（パイソン）` のように、直後の丸括弧にひらがな・カタカナで読みを書くと、その読みだけを発音する。指定はその箇所だけに適用し、自動補正より優先する。
- 直前の連続した漢字、または英字を含む半角英数字・アンダースコアのまとまりが対象。`設定値(せっていち)` のようにまとまり全体の読みを書く。かなの補足を読み指定にしたくないときは、括弧の前に空白を入れる。
- 読み指定のない「値」と Rust 以外の英単語の読みは VOICEVOX に任せる。

### 音声データとクレジット

初回の音声利用時は表示される規約を確認し、同意する場合に yes を入力する。
辞書・ランタイムと A〜F 用の音声モデルを取得し、
`$XDG_DATA_HOME/mpptx4/0.17.1`（既定は `~/.local/share/mpptx4/0.17.1`）に保存する。
公開時には[話者別の利用条件](https://github.com/VOICEVOX/voicevox_vvm/blob/0.17.1/README.md)に従い、必要な表記を確認する。

音声がある場合、動画末尾に使用した話者のクレジットを黒背景・白文字で 5 秒間、無音で表示する。
同じ話者は一度だけ掲載し、変換後の端末にも一覧を表示する。台本がない場合は追加しない。

静止画として表示するため、アニメーションや動画の再生には対応しない。
フォントや LibreOffice の互換性により元資料と表示が異なる場合がある。

## 開発

Nix Flakes と direnv を使用する。初回はプロジェクトで `direnv allow` を実行する。
direnv がない場合は `nix develop path:.` で開発シェルに入れる。

```sh
cargo build --locked
cargo test --locked
cargo clippy --all-targets -- -D warnings
python3 tests/video.py target/debug/mpptx4
bash packaging/build.sh
python3 tests/video.py dist/mpptx4-x86_64.AppImage
```

AppImage は同梱する Nix ストアを Bubblewrap でプロセス専用の /nix に配置する。
ホストのファイルを読み書きできるため、信頼できる資料で使用する。
配布前に同梱物のライセンス表示・ソース提供条件と対象環境での動作を確認する。

音声モデルの利用規約を確認したうえで、対話式の
`python3 tests/speech.py dist/mpptx4-x86_64.AppImage` を実行すると、
6 人の読み上げとキャッシュ再利用時の変換を検査できる。

### 自動ビルドと公開

PR の作成・更新時は静的解析とテストを実行する。`main` への push（PR のマージを含む）では検証成功後に AppImage を生成する。1 回の push に複数のコミットが含まれる場合は最後のコミットが対象になる。

`v0.1.0` のような メジャー・マイナー・パッチを指定したバージョンタグを GitHub に push すると、そのタグのソースを検証・ビルドし、AppImage と自動生成したリリースノートを GitHub Releases に公開する。タグを付ける前に配布条件と実音声での動作を確認する。`v0.1.0-rc.1` などのプレリリースタグは対象外。
