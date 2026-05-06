

# 全ツールビルド
cargo build --workspace

# 特定ツールのみ
cargo build -p myls

# 実行
cargo run -p myls -- -la /path/to/dir

# リリースビルド（配布用）
cargo build --workspace --release
# → target/release/ にバイナリが揃う
