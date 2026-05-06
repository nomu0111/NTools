use std::fs;
use std::os::windows::fs::MetadataExt;
use std::path::Path;

fn main() {
    println!("Hello, world!");

    let path = Path::new(".");

    // ディレクトリ一覧
    let entries = match fs::read_dir(path) {
        Ok(e) => e,
        Err(e) => {
            println!("{}", e);
            return;
        }
    };

    for entry in entries {
        //let entry = entry?;
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                println!("{}", e);
                return;
            }
        };

        let meta = match entry.metadata() {
            Ok(e) => e,
            Err(e) => {
                println!("{}", e);
                return;
            }
        };
        println!(
            "{:20}{}",
            entry.file_name().to_string_lossy(),
            meta.file_size()
        );
    }

    // // ファイルのメタデータ（サイズ・更新日時・権限など）
    // fs::metadata(path)?

    // // シンボリックリンクを辿らずにメタデータ取得
    // fs::symlink_metadata(path)?
}
