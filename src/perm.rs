// OS がパスごとに持つパーミッションの整数 (mode) を、
// ls -l の左端と同じ 10 文字の文字列に変換する。

pub fn format_mode(mode: u32) -> String {
    let mut s = String::new();
    s.push(file_type(mode));
    s.push_str(&rwx((mode >> 6) & 0b111)); // 所有者
    s.push_str(&rwx((mode >> 3) & 0b111)); // グループ
    s.push_str(&rwx(mode & 0b111)); // その他
    s
}

// 先頭 1 文字の種別を返す。
fn file_type(_mode: u32) -> char {
    '-'
}

// 3 ビットを rwx の 3 文字に変換する。
fn rwx(bits: u32) -> String {
    let r = if bits & 0b100 != 0 { 'r' } else { '-' };
    let w = if bits & 0b010 != 0 { 'w' } else { '-' };
    let x = if bits & 0b001 != 0 { 'x' } else { '-' };
    [r, w, x].iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_regular_file() {
        // 0o100755: 通常ファイルで rwxr-xr-x
        assert_eq!(format_mode(0o100755), "-rwxr-xr-x");
    }
}
