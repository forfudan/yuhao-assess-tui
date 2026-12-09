//! 數字照網站的寫法變成字：`toFixed`、`toLocaleString`、萬分號。
//!
//! **進位照 JavaScript 的 `toFixed`**：恰在一半時取大的那個（`0.0625` →
//! `0.063`），Rust 的 `{:.3}` 取偶數（`0.062`）。兩邊對同一份存檔要印出同一個字，
//! 所以這裏按十進制展開自己進位。

/// `x.toFixed(digits)`。
pub fn to_fixed(x: f64, digits: usize) -> String {
    if !x.is_finite() {
        return format!("{x}");
    }
    // 多印 40 位，在字串上做「恰一半進一」。f64 的十進制展開是精確的，
    // 40 位之後纔分得出的「一半」不會出現在這些數據裏。
    let wide = format!("{:.*}", digits + 40, x.abs());
    let (int_part, frac_part) = wide.split_once('.').unwrap_or((&wide, ""));
    let mut kept: Vec<u8> = int_part
        .bytes()
        .chain(frac_part.bytes().take(digits))
        .collect();
    let next = frac_part.as_bytes().get(digits).copied().unwrap_or(b'0');
    if next >= b'5' {
        let mut i = kept.len();
        loop {
            if i == 0 {
                kept.insert(0, b'1');
                break;
            }
            i -= 1;
            if kept[i] == b'9' {
                kept[i] = b'0';
            } else {
                kept[i] += 1;
                break;
            }
        }
    }
    let int_len = kept.len() - digits;
    let mut out = String::new();
    let zero = kept.iter().all(|&b| b == b'0');
    if x.is_sign_negative() && !zero {
        out.push('-');
    }
    out.push_str(std::str::from_utf8(&kept[..int_len]).unwrap());
    if digits > 0 {
        out.push('.');
        out.push_str(std::str::from_utf8(&kept[int_len..]).unwrap());
    }
    out
}

/// 整數的 `toLocaleString()`：每三位一個逗號。
pub fn grouped(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 {
        out.insert(0, '-');
    }
    out
}

/// 選重率的萬分比：`(v * 10000).toFixed(2) + '‱'`。
pub fn per_myriad(v: f64) -> String {
    format!("{}‱", to_fixed(v * 10000.0, 2))
}

/// 百分比：`(v * 100).toFixed(digits) + '%'`。
pub fn percent(v: f64, digits: usize) -> String {
    format!("{}%", to_fixed(v * 100.0, digits))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn halves_round_up_as_in_javascript() {
        assert_eq!(to_fixed(0.0625, 3), "0.063");
        assert_eq!(to_fixed(1.2763934173984075, 3), "1.276");
        assert_eq!(to_fixed(2.5, 0), "3");
        assert_eq!(to_fixed(9.9996, 3), "10.000");
        assert_eq!(to_fixed(-0.0001, 2), "0.00");
        assert_eq!(to_fixed(-1.5, 0), "-2");
    }

    #[test]
    fn grouping_and_myriads() {
        assert_eq!(grouped(0), "0");
        assert_eq!(grouped(999), "999");
        assert_eq!(grouped(1000), "1,000");
        assert_eq!(grouped(1234567), "1,234,567");
        assert_eq!(per_myriad(0.0002542600310197262), "2.54‱");
    }
}
