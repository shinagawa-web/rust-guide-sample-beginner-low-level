use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process;

mod perm;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("エラー: パスの指定がありません");
        process::exit(1);
    }

    let path = &args[1];

    let metadata = match fs::metadata(path) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("エラー: {}: {}", path, e);
            process::exit(1);
        }
    };

    let mode = metadata.permissions().mode();
    println!("{}  {}", perm::format_mode(mode), path);
}
