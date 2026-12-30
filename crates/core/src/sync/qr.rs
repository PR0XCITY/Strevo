use super::{SyncError, SyncResult};
use qrcode::{Color, EcLevel, QrCode};

const MOST_SIDE: usize = 2_000;

pub fn draw_qr(s: &str) -> SyncResult<(usize, Vec<bool>)> {
    let q = QrCode::with_error_correction_level(s, EcLevel::L).or(Err(SyncError::TooLarge))?;
    let mut l = Vec::new();
    for c in q.to_colors() {
        l.push(c == Color::Dark);
    }
    Ok((q.width(), l))
}

pub fn read_qr(w: usize, h: usize, grey: &[u8]) -> Option<String> {
    if w == 0 || h == 0 || w > MOST_SIDE || h > MOST_SIDE || grey.len() != w * h {
        return None;
    }
    let mut p = rqrr::PreparedImage::prepare_from_greyscale(w, h, |x, y| grey[y * w + x]);
    for g in p.detect_grids() {
        if let Ok((_, s)) = g.decode() {
            return Some(s);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drawn_code_can_be_read_back() {
        let t = "STREVO1:00FF:47613:192.168.1.4*10.0.0.2:0192-ABCD";
        let (n, l) = draw_qr(t).unwrap();
        let (z, edge) = (5, 20);
        let w = n * z + edge * 2;
        let mut g = vec![255; w * w];
        for y in 0..n * z {
            for x in 0..n * z {
                if l[y / z * n + x / z] {
                    g[(y + edge) * w + x + edge] = 0;
                }
            }
        }
        assert_eq!(read_qr(w, w, &g).as_deref(), Some(t));
        assert_eq!(read_qr(w, w, &g[1..]), None);
        assert_eq!(read_qr(40, 40, &[9; 1600]), None);
    }
}
