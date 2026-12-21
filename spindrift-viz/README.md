# spindrift-viz · 32仕事と0仕事が同じ内部状態になる瞬間

Construction 11（Spindrift）の実験のうち1つだけを眺める小さなビジュアライザです。
既存のクレート、観測室、CSV、論文ファイルには一切手を入れていません。このフォルダの中だけで完結します。

## 何を見るか

`docs/spindrift/witness.csv` の `weak` ケース（`research/aether-spindrift/examples/soundings/first.rs` の `witness()`）と同じ準備です。

- 32サイトのリング、全サイトに1ドーズ、速度 1/2、熱的捕獲 `Capture::Mix(0.)`
- 接触0で全サイトを振幅2で一度だけ照射
- 左の世界は全負荷を接続（32サイトが仕事を完了）、右の世界は接触0だけ全負荷を切断（仕事0）

接触0の直後は2つの世界が異なります（パイル、飛行、熱）。同じステップの輸送が終わった時点、つまり次の接触1が出会う状態では、熱まで含めて内部状態が完全に一致し、以後ずっと一致したままです。累積の仕事数は 32 と 0 のままです。

## 計算はどこで行われるか

物理はすべて既存の `aether-spindrift` ライブラリの呼び出しです。`src/lib.rs` が呼ぶのは `Sheet::new`、`Sheet::illuminate`、`Sheet::transport` だけで、この2つは `Sheet::step` が順に実行する中身そのものです。その境目で止めるので、1ステップが「接触の直後」と「輸送の後」の2フレームになります。

`src/lib.rs` が自分で持っているのは次の3つだけです。

- 準備（どのサイトを照らし、どの負荷を接続するか）。`witness()` の `weak` ケースの写しです。この部分は既存ライブラリではなく example バイナリ側にあるため、呼び出せず写しています。下のテスト4で既存 CSV と照合しています。
- 実験室のカウンタ（累積の仕事数など）。既存の `Lab` と同じく媒質の外にあります。
- 出力の並べ方。整数はそのまま、`f64` はビット列のまま 64 ビット語の列にします。丸めはありません。

ページ側（`web/viz.js`）は物理を計算しません。語の列を読み、数値を表示し、同じ数値を固定スケールの棒として描くだけです。フレーム間の補間やアニメーションはありません。

状態ハッシュは Rust 側で `Sheet` 全体（法則、全サイト、全飛行セル）の `Debug` 出力に FNV-1a 64 をかけた値です。「完全一致」の判定は既存 CSV の `state_equal` と同じ `Sheet == Sheet` です。

## 開き方

```sh
cd spindrift-viz/web
python3 -m http.server 8000   # http://localhost:8000/ を開く
```

`web/spindrift_viz.wasm` はビルド済みです。作り直すには

```sh
rustup target add wasm32-unknown-unknown
spindrift-viz/build.sh
```

## 検証

```sh
rustup target add wasm32-unknown-unknown wasm32-wasip1
spindrift-viz/test/verify.sh
```

1. 既存の `soundings witness` をネイティブで実行し、`docs/spindrift/witness.csv` とバイト単位で比較
2. 同じ既存 example を無変更で `wasm32-wasip1` にビルドして Node.js の WASI で実行し、同じ CSV とバイト単位で比較
3. ページが読み込む `web/spindrift_viz.wasm` の全フレーム全語を、同じコードのネイティブ実行と比較
4. ページのモジュールの各ステップを CSV の `weak` 81行と厳密な f64 の等値で比較し、一致の瞬間そのもの（接触0の直後は相違、ステップ0の終わり以降は全ビット一致、仕事数は 32 と 0）を確認

rustc 1.97.0、x86_64-unknown-linux-gnu、Node.js 22 での実行結果:

```
== build
web/spindrift_viz.wasm is byte-identical to a fresh build of this source
== 1. unmodified trial, native: soundings witness vs docs/spindrift/witness.csv
identical, 811 lines, 154287 bytes
== 2. unmodified trial, WebAssembly (wasm32-wasip1): soundings witness vs docs/spindrift/witness.csv
identical, 811 lines, 154287 bytes
== 3. the page's module vs the same code run natively, every frame, every word
identical, 163 frames x 924 words
== 4. the page's module vs the archived weak rows, and the coincidence itself
archive: 81 weak rows x 22 columns = 1782 values compared exactly
  columns: t sine first jobs control_jobs impacts flying loose_diff flight_diff heat_diff heat_gap motion_diff response_diff state_equal heat_equal active_equal source_heat control_heat source_loose far_loose stored control_stored
  not derivable from the retained state, covered by the byte comparison of the full record instead: connected light_diff error
coincidence:
  prepared
    32-job world  jobs  0  loose 256  flying   0  heat 0.0000000000000000   site0 heat 0.0000000000000000    hash 31bc9ae9dc798a69
     0-job world  jobs  0  loose 256  flying   0  heat 0.0000000000000000   site0 heat 0.0000000000000000    hash 31bc9ae9dc798a69
    Sheet == Sheet: true   hashes equal: true   every f64 bit pattern equal: true
  after contact 0, before transport
    32-job world  jobs 32  loose   0  flying 256  heat 3.0865051903114176   site0 heat 0.096453287197231841  hash 1d284526a1042de9
     0-job world  jobs  0  loose 256  flying   0  heat 7.0865051903114153   site0 heat 0.22145328719723184   hash d0a413551bad6b69
    Sheet == Sheet: false   hashes equal: false   every f64 bit pattern equal: false
  end of step 0 = what contact 1 meets
    32-job world  jobs 32  loose 256  flying   0  heat 7.0865051903114153   site0 heat 0.22145328719723184   hash d0a413551bad6b69
     0-job world  jobs  0  loose 256  flying   0  heat 7.0865051903114153   site0 heat 0.22145328719723184   hash d0a413551bad6b69
    Sheet == Sheet: true   hashes equal: true   every f64 bit pattern equal: true
  end of step 80
    32-job world  jobs 32  loose 256  flying   0  heat 14.173010380622831   site0 heat 0.44290657439446374   hash 554a228bc1e9e4a9
     0-job world  jobs  0  loose 256  flying   0  heat 14.173010380622831   site0 heat 0.44290657439446374   hash 554a228bc1e9e4a9
    Sheet == Sheet: true   hashes equal: true   every f64 bit pattern equal: true
  frames with differing retained state: 1 of 0..162
all checks passed
```

## ファイル

| ファイル | 役割 |
| --- | --- |
| `src/lib.rs` | 2つの世界を既存ライブラリで進め、フレームを語の列として出す。WASM の輸出関数 |
| `src/bin/native_trace.rs` | 同じフレームをネイティブで出力 |
| `web/index.html` `web/viz.js` | 画面 |
| `web/layout.mjs` | 語の列の読み方。ページとテストで共用 |
| `web/spindrift_viz.wasm` | `build.sh` の出力 |
| `test/verify.sh` ほか | 上の検証 |
