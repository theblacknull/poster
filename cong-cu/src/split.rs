//! Tách một ảnh phẳng thành nền, chi tiết và chữ, rồi ghép lại đúng chỗ. Chạy hai lượt:
//! lượt một dò dòng chữ và khối hình, đánh số lên ảnh cho AI đọc; lượt hai AI nói số nào là chữ gì, khối nào cần tách.
//! Thứ không tách được vẫn nằm trong nền, nên ghép lại không bao giờ mất hình.
use super::*;

type B = [i32; 4]; // trái, trên, phải, dưới (không gồm phải, dưới)
fn rgb(v: u32) -> [i32; 3] { [(v >> 16 & 255) as i32, (v >> 8 & 255) as i32, (v & 255) as i32] }
fn gap(a: [i32; 3], b: [i32; 3]) -> i32 { (0..3).map(|i| (a[i] - b[i]).abs()).sum() }
fn join(a: B, b: B) -> B { [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])] }
fn pad(b: B, n: i32) -> B { [b[0] - n, b[1] - n, b[2] + n, b[3] + n] }
fn holds(a: B, b: B) -> bool { a[0] <= b[0] && a[1] <= b[1] && a[2] >= b[2] && a[3] >= b[3] }
fn meets(a: B, b: B) -> bool { a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3] }
/// Mảng điểm liền nhau cùng màu.
#[derive(Clone)] struct Part { b: B, n: i32, sum: [i64; 3] }
impl Part { fn ink(&self) -> [i32; 3] { self.sum.map(|s| (s / self.n.max(1) as i64) as i32) } fn w(&self) -> i32 { self.b[2] - self.b[0] } fn h(&self) -> i32 { self.b[3] - self.b[1] } }
/// Chia ảnh thành các mảng: hai điểm cạnh nhau khác màu ít thì cùng mảng. Trả về số mảng của từng điểm.
fn parts(p: &Pic) -> (Vec<u32>, Vec<Part>) { regions(p, 36) }
fn regions(p: &Pic, step: i32) -> (Vec<u32>, Vec<Part>) {
    let (w, h) = (p.w as usize, p.h as usize);
    let mut up: Vec<u32> = (0..(w * h) as u32).collect();
    fn root(up: &mut [u32], mut i: u32) -> u32 { while up[i as usize] != i { up[i as usize] = up[up[i as usize] as usize]; i = up[i as usize] } i }
    for y in 0..h { for x in 0..w {
        let i = y * w + x;
        for j in [(x + 1 < w).then_some(i + 1), (y + 1 < h).then_some(i + w)].into_iter().flatten() {
            if gap(rgb(p.px[i]), rgb(p.px[j])) <= step { let (a, b) = (root(&mut up, i as u32), root(&mut up, j as u32)); if a != b { up[a.max(b) as usize] = a.min(b) } }
        }
    } }
    let (mut id, mut l) = (vec![u32::MAX; w * h], Vec::<Part>::new());
    for i in 0..w * h {
        let r = root(&mut up, i as u32) as usize;
        if id[r] == u32::MAX { id[r] = l.len() as u32; l.push(Part { b: [i32::MAX, i32::MAX, 0, 0], n: 0, sum: [0; 3] }) }
        let (n, x, y) = (id[r], (i % w) as i32, (i / w) as i32);
        id[i] = n;
        let q = &mut l[n as usize];
        q.b = join(q.b, [x, y, x + 1, y + 1]);
        q.n += 1;
        for (s, v) in q.sum.iter_mut().zip(rgb(p.px[i])) { *s += v as i64 }
    }
    (id, l)
}
/// Một dòng chữ dò được.
#[derive(Clone)] struct Line { b: B, ink: [i32; 3], tall: i32 }
/// Chữ có viền dày: viền liền thành mảng lớn hơn, ruột chữ mới là màu thật.
fn heart(l: &[Part], b: B, ink: [i32; 3], tall: i32, n: i64) -> (B, [i32; 3]) {
    let near: Vec<&Part> = l.iter().filter(|p| p.n > 20 && holds(pad(b, 1), p.b) && p.h() * 10 >= tall * 3 && gap(p.ink(), ink) > 110).collect();
    let kin = |k: &Part| near.iter().filter(|q| gap(q.ink(), k.ink()) < 75).copied().collect::<Vec<_>>();
    let Some(k) = near.iter().max_by_key(|p| kin(p).iter().map(|q| q.n as i64).sum::<i64>()) else { return (b, ink) };
    let v = kin(k);
    let (z, m) = (v.iter().map(|q| q.b).reduce(join).unwrap_or(b), v.iter().map(|q| q.n as i64).sum::<i64>());
    if v.len() >= 2 && m * 4 > n && (z[2] - z[0]) * 10 > (b[2] - b[0]) * 7 { (z, k.ink()) } else { (b, ink) }
}
/// Dòng chữ là dãy mảng nhỏ cùng màu, cao gần bằng nhau, đứng sát nhau theo hàng ngang.
fn rows(p: &Pic, l: &[Part]) -> Vec<Line> {
    let (w, h) = (p.w as i32, p.h as i32);
    let mut c: Vec<&Part> = l.iter().filter(|p| {
        let (a, b) = (p.w(), p.h());
        b >= (h / 110).max(7) && b <= h / 4 && a >= 2 && a <= b * 9 && p.n * 100 >= a * b * 9 && !(p.b[0] <= 1 || p.b[1] <= 1 || p.b[2] >= w - 1 || p.b[3] >= h - 1)
    }).collect();
    c.sort_by_key(|p| -p.h());
    c.truncate(6000);
    c.sort_by_key(|p| p.b[0]);
    let mut up: Vec<usize> = (0..c.len()).collect();
    fn root(up: &mut [usize], mut i: usize) -> usize { while up[i] != i { up[i] = up[up[i]]; i = up[i] } i }
    let far = c.iter().map(|p| p.w()).max().unwrap_or(0);
    for i in 0..c.len() { for j in i + 1..c.len() {
        let (a, b) = (c[i], c[j]);
        let (hi, lo) = (a.h().max(b.h()), a.h().min(b.h()));
        if b.b[0] - a.b[0] > far + h / 4 { break }
        // Chân chữ gần thẳng hàng; dấu tiếng Việt làm mảng cao lên phía trên nên chỉ so chân và phần giao nhau.
        let over = a.b[3].min(b.b[3]) - a.b[1].max(b.b[1]);
        if lo * 100 >= hi * 48 && b.b[0] - a.b[2] < hi * 85 / 100 && b.b[0] - a.b[2] > -hi && over * 10 >= lo * 6 && (a.b[3] - b.b[3]).abs() * 100 <= hi * 34 && gap(a.ink(), b.ink()) < 75 {
            let (x, y) = (root(&mut up, i), root(&mut up, j));
            up[x.max(y)] = x.min(y);
        }
    } }
    let mut g: std::collections::BTreeMap<usize, Vec<&Part>> = Default::default();
    for i in 0..c.len() { let r = root(&mut up, i); g.entry(r).or_default().push(c[i]) }
    let mut o: Vec<Line> = g.into_values().filter_map(|v| {
        let b = v.iter().map(|p| p.b).reduce(join)?;
        let mut t: Vec<i32> = v.iter().map(|p| p.h()).collect();
        t.sort();
        let tall = t[t.len() / 2];
        if v.len() < 3 && !(v.len() == 2 && b[2] - b[0] > tall * 3) || (b[2] - b[0]) * 10 < tall * 16 { return None }
        let n: i64 = v.iter().map(|p| p.n as i64).sum();
        let ink = [0, 1, 2].map(|i| (v.iter().map(|p| p.sum[i]).sum::<i64>() / n) as i32);
        let (b, ink) = heart(l, b, ink, tall, n);
        // Gom dấu và nét rời cùng màu.
        let zone = [b[0] - tall / 4, b[1] - tall * 32 / 100, b[2] + tall / 3, b[3] + tall * 35 / 100];
        let b = l.iter().filter(|p| p.n >= 3 && holds(zone, p.b) && gap(p.ink(), ink) < 75).map(|p| p.b).fold(b, join);
        Some(Line { b, ink, tall })
    }).collect();
    // Kéo khung ra hai đầu cho đủ chữ: ảnh chụp sáng tối không đều nên chữ cuối dòng hay lệch màu.
    // Dò theo cột điểm ảnh cùng màu chữ, dừng khi trống quá một dấu cách hoặc gặp mảng đặc.
    for t in &mut o {
        let (top, low) = (t.b[1].max(0), t.b[3].min(h));
        let hit = |x: i32| (top..low).filter(|y| gap(rgb(p.px[(y * w + x) as usize]), t.ink) < 72).count() as i32 * 100 / (low - top).max(1);
        for (at, by) in [(0, -1), (2, 1)] {
            let (mut x, mut miss, mut solid, mut end) = (if by < 0 { t.b[0] - 1 } else { t.b[2] }, 0, 0, t.b[at]);
            while x > 1 && x < w - 2 && miss < t.tall * 45 / 100 {
                let n = hit(x);
                if n >= 8 { miss = 0; end = if by < 0 { x } else { x + 1 } } else { miss += 1 }
                solid = if n > 70 { solid + 1 } else { 0 };
                if solid > t.tall / 2 { end = t.b[at]; break }
                x += by;
            }
            // Kéo quá dài là màu nền, không phải chữ.
            if (end - t.b[at]).abs() < (t.b[2] - t.b[0]).max(t.tall * 4) { t.b[at] = end }
        }
    }
    // Nối các khúc của cùng một dòng (cách nhau một dấu cách rộng, dấu phẩy), rồi bỏ khung phần lớn nằm trong khung to hơn.
    let row = |a: &Line, c: &Line| { let (over, t) = (a.b[3].min(c.b[3]) - a.b[1].max(c.b[1]), a.tall.min(c.tall)); let far = a.b[0].max(c.b[0]) - a.b[2].min(c.b[2]); gap(a.ink, c.ink) < 60 && t * 10 >= a.tall.max(c.tall) * 7 && over * 10 >= t * 8 && far < t * 13 / 10 };
    while let Some((i, j)) = (0..o.len()).flat_map(|i| (0..i).map(move |j| (j, i))).find(|(i, j)| row(&o[*i], &o[*j])) { let c = o.remove(j); o[i].b = join(o[i].b, c.b) }
    let area = |b: B| (b[2] - b[0]).max(0) as i64 * (b[3] - b[1]).max(0) as i64;
    let all = o.clone();
    o.retain(|a| !all.iter().any(|z| area(z.b) > area(a.b) && area([z.b[0].max(a.b[0]), z.b[1].max(a.b[1]), z.b[2].min(a.b[2]), z.b[3].min(a.b[3])]) * 10 > area(a.b) * 6 && (z.b[0].max(a.b[0]) < z.b[2].min(a.b[2])) && z.b[1].max(a.b[1]) < z.b[3].min(a.b[3])));
    o.sort_by_key(|a| -((a.b[2] - a.b[0]) as i64 * a.tall as i64));
    o.truncate(40);
    o.sort_by_key(|a| (a.b[1] / (h / 40).max(1), a.b[0]));
    o
}
/// Điểm phải xoá để mất chữ: bắt đầu từ nét chữ, lan ra viền, quầng, bóng dính liền với nó, dừng khi gặp màu nền.
fn hole(p: &Pic, id: &[u32], l: &[Part], t: &[Line]) -> Vec<bool> {
    let (w, h) = (p.w as i32, p.h as i32);
    let mut m = vec![false; id.len()];
    if t.is_empty() { return m }
    // Nền đoán được khi bỏ trắng cả ô chữ.
    let mut zone = vec![false; id.len()];
    let clip = |b: B| [b[0].max(0), b[1].max(0), b[2].min(w), b[3].min(h)];
    for t in t { let z = clip(pad(t.b, (t.tall * 38 / 100).max(5))); for y in z[1]..z[3] { zone[(y * w + z[0]) as usize..(y * w + z[2]) as usize].fill(true) } }
    let mut under = Pic { px: p.px.clone(), w: p.w, h: p.h };
    mend(&mut under, &zone);
    for t in t {
        let z = clip(pad(t.b, (t.tall * 38 / 100).max(5)));
        let (zw, zh) = (z[2] - z[0], z[3] - z[1]);
        let at = |i: i32| ((z[1] + i / zw) * w + z[0] + i % zw) as usize;
        let mut odd: Vec<bool> = (0..zw * zh).map(|i| gap(rgb(p.px[at(i)]), rgb(under.px[at(i)])) > 42).collect();
        // Màu tràn vào từ hai mép bên (chỗ nền đổi mảng) là nền, không phải viền chữ.
        let mut todo: Vec<(i32, [i32; 3])> = (0..zh).flat_map(|y| [y * zw, y * zw + zw - 1]).map(|i| (i, rgb(p.px[at(i)]))).collect();
        while let Some((i, c)) = todo.pop() {
            let v = rgb(p.px[at(i)]);
            if !odd[i as usize] || gap(v, c) > 60 || gap(v, t.ink) < 100 { continue }
            odd[i as usize] = false;
            if i % zw > 0 { todo.push((i - 1, c)) }
            if i % zw < zw - 1 { todo.push((i + 1, c)) }
            if i >= zw { todo.push((i - zw, c)) }
            if i < zw * (zh - 1) { todo.push((i + zw, c)) }
        }
        let near = pad(t.b, 2);
        let letter: Vec<bool> = (0..zw * zh).map(|i| { let (k, x, y) = (at(i), z[0] + i % zw, z[1] + i / zw); let a = &l[id[k] as usize]; holds(near, a.b) && gap(a.ink(), t.ink) < 75 || odd[i as usize] && holds(near, [x, y, x, y]) && gap(rgb(p.px[k]), t.ink) < 100 }).collect();
        let mut q = letter;
        for _ in 0..(t.tall * 34 / 100).max(4) {
            let mut n = q.clone();
            grow(&mut n, zw, zh, 1);
            for i in 0..n.len() { if n[i] && !q[i] && !odd[i] { n[i] = false } }
            if n == q { break }
            q = n;
        }
        // Lỗ kín trong lòng chữ cũng thuộc phần phải xoá.
        grow(&mut q, zw, zh, 2);
        for i in 0..q.len() { if q[i] { m[at(i as i32)] = true } }
    }
    m
}
fn grow(m: &mut Vec<bool>, w: i32, h: i32, times: i32) {
    for _ in 0..times {
        let a = m.clone();
        for y in 0..h { for x in 0..w { let i = (y * w + x) as usize; if !a[i] && (x > 0 && a[i - 1] || x + 1 < w && a[i + 1] || y > 0 && a[i - w as usize] || y + 1 < h && a[i + w as usize]) { m[i] = true } } }
    }
}
/// Vá chỗ trống bằng màu quanh nó: thu nhỏ dần rồi bơm ngược lên, nên nền chuyển màu vẫn mịn.
fn mend(p: &mut Pic, m: &[bool]) {
    let (mut w, mut h) = (p.w as usize, p.h as usize);
    let mut lv: Vec<(usize, usize, Vec<[f32; 4]>)> = vec![(w, h, p.px.iter().zip(m).map(|(v, m)| if *m { [0.0; 4] } else { let c = rgb(*v); [c[0] as f32, c[1] as f32, c[2] as f32, 1.0] }).collect())];
    while w > 1 || h > 1 {
        let (a, b, top) = (w, h, &lv.last().unwrap().2);
        (w, h) = (w.div_ceil(2), h.div_ceil(2));
        let mut o = vec![[0f32; 4]; w * h];
        for y in 0..b { for x in 0..a { let v = top[y * a + x]; if v[3] > 0.0 { let q = &mut o[y / 2 * w + x / 2]; for i in 0..3 { q[i] += v[i] * v[3] } q[3] += v[3] } } }
        for q in &mut o { if q[3] > 0.0 { for i in 0..3 { q[i] /= q[3] } q[3] = q[3].min(1.0) } }
        lv.push((w, h, o));
    }
    for k in (0..lv.len() - 1).rev() {
        let (lo, hi) = lv.split_at_mut(k + 1);
        let ((w, h, o), (sw, sh, s)) = (&mut lo[k], &hi[0]);
        for y in 0..*h { for x in 0..*w {
            let q = &mut o[y * *w + x];
            if q[3] > 0.0 { continue }
            let (fx, fy) = ((x as f32 - 0.5) / 2.0, (y as f32 - 0.5) / 2.0);
            let (x0, y0) = (fx.floor(), fy.floor());
            let (tx, ty) = (fx - x0, fy - y0);
            let at = |x: f32, y: f32| s[(y.max(0.0) as usize).min(sh - 1) * sw + (x.max(0.0) as usize).min(sw - 1)];
            let (a, b, c, d) = (at(x0, y0), at(x0 + 1.0, y0), at(x0, y0 + 1.0), at(x0 + 1.0, y0 + 1.0));
            for i in 0..3 { q[i] = (a[i] * (1.0 - tx) + b[i] * tx) * (1.0 - ty) + (c[i] * (1.0 - tx) + d[i] * tx) * ty }
            q[3] = 1.0;
        } }
    }
    for (i, v) in p.px.iter_mut().enumerate() { if m[i] { let c = lv[0].2[i]; *v = 0xff00_0000 | (c[0] as u32).min(255) << 16 | (c[1] as u32).min(255) << 8 | (c[2] as u32).min(255) } }
    // Làm mịn riêng trong chỗ vá.
    let (w, h) = (p.w as usize, p.h as usize);
    for _ in 0..12 { for y in 1..h.saturating_sub(1) { for x in 1..w.saturating_sub(1) { let i = y * w + x; if m[i] { let n = [i - 1, i + 1, i - w, i + w].map(|j| rgb(p.px[j])); let c = [0, 1, 2].map(|k| (n.iter().map(|v| v[k]).sum::<i32>() + 2) as u32 / 4); p.px[i] = 0xff00_0000 | c[0] << 16 | c[1] << 8 | c[2] } } } }
}
/// Khối hình đáng tách: phần không thuộc các mảng nền lớn, gom lại theo khoảng cách gần.
fn blobs(p: &Pic) -> Vec<B> {
    let k = (p.w.max(p.h) as i32 / 420).max(1);
    let (id, l) = parts(p);
    let (w, h) = (p.w as i32 / k, p.h as i32 / k);
    let big = p.w as i32 * p.h as i32 / 60;
    let mut m = vec![false; (w * h) as usize];
    for y in 0..h { for x in 0..w { let mut n = 0; for j in 0..k { for i in 0..k { if l[id[((y * k + j) * p.w as i32 + x * k + i) as usize] as usize].n < big { n += 1 } } } m[(y * w + x) as usize] = n * 3 > k * k } }
    grow(&mut m, w, h, 2);
    let q = Pic { px: m.iter().map(|v| if *v { 0 } else { 0xffffff }).collect(), w: w as u32, h: h as u32 };
    let mut o: Vec<B> = parts(&q).1.into_iter().filter(|p| p.sum[0] == 0 && p.w() * 25 > w && p.h() * 25 > h && p.n * 4 > p.w() * p.h()).map(|p| pad(p.b, -1).map(|v| v * k)).collect();
    o.retain(|b| (b[2] - b[0]) * 100 < p.w as i32 * 96 || (b[3] - b[1]) * 100 < p.h as i32 * 60);
    o.sort_by_key(|b| -((b[2] - b[0]) as i64 * (b[3] - b[1]) as i64));
    o.truncate(12);
    o.sort_by_key(|b| (b[1], b[0]));
    o
}
/// Ghi PNG không nén, giữ độ trong suốt (byte cao của mỗi điểm).
fn png(p: &Pic) -> Vec<u8> {
    let mut raw = Vec::with_capacity((p.w as usize * 4 + 1) * p.h as usize);
    for r in p.px.chunks_exact(p.w as usize) { raw.push(0); for v in r { raw.extend([(v >> 16) as u8, (v >> 8) as u8, *v as u8, (v >> 24) as u8]) } }
    let tab: Vec<u32> = (0..256u32).map(|n| (0..8).fold(n, |c, _| if c & 1 == 1 { 0xedb8_8320 ^ c >> 1 } else { c >> 1 })).collect();
    let mut z = vec![0x78, 1];
    let n = raw.chunks(65535).count();
    for (i, c) in raw.chunks(65535).enumerate() { z.push((i + 1 == n) as u8); z.extend((c.len() as u16).to_le_bytes()); z.extend((!(c.len() as u16)).to_le_bytes()); z.extend(c) }
    let (mut a, mut b) = (1u32, 0u32);
    for c in raw.chunks(5000) { for v in c { a += *v as u32; b += a } a %= 65521; b %= 65521 }
    z.extend((b << 16 | a).to_be_bytes());
    let mut o = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut put = |k: &[u8], d: &[u8]| { o.extend((d.len() as u32).to_be_bytes()); let at = o.len(); o.extend(k); o.extend(d); let c = !o[at..].iter().fold(!0u32, |c, v| tab[((c ^ *v as u32) & 255) as usize] ^ c >> 8); o.extend(c.to_be_bytes()) };
    let mut head = [p.w.to_be_bytes(), p.h.to_be_bytes()].concat();
    head.extend([8, 6, 0, 0, 0]);
    put(b"IHDR", &head);
    put(b"IDAT", &z);
    put(b"IEND", &[]);
    o
}
fn part_of(p: &Pic, b: B) -> Pic { Pic { px: (b[1]..b[3]).flat_map(|y| p.px[(y * p.w as i32 + b[0]) as usize..(y * p.w as i32 + b[2]) as usize].iter().copied()).collect(), w: (b[2] - b[0]) as u32, h: (b[3] - b[1]) as u32 } }
/// Tách theo mảng màu: mảng nào chạy ra ngoài ô là nền, mảng nằm gọn trong ô là hình.
fn carve(p: &Pic, b: B) -> Option<Pic> {
    let w = p.w as i32;
    let (id, l) = regions(p, 20);
    let (bw, bh) = (b[2] - b[0], b[3] - b[1]);
    let at = |i: i32| ((b[1] + i / bw) * w + b[0] + i % bw) as usize;
    // Nền đoán từ quanh ô, để bỏ những gợn nền vụn.
    let mut zone = vec![false; id.len()];
    for i in 0..bw * bh { zone[at(i)] = true }
    let mut under = Pic { px: p.px.clone(), w: p.w, h: p.h };
    mend(&mut under, &zone);
    let mut inside = vec![(0i32, 0i32); l.len()];
    for i in 0..bw * bh { let k = at(i); let q = &mut inside[id[k] as usize]; q.0 += 1; if gap(rgb(p.px[k]), rgb(under.px[k])) < 48 { q.1 += 1 } }
    // Hình: phần lớn mảng nằm trong ô, và không lẫn với màu nền.
    let good: Vec<bool> = l.iter().zip(&inside).map(|(q, (n, same))| *n * 10 >= q.n * 6 && *n * 5 < bw * bh * 4 && (*same * 2 < *n || *n * 40 > bw * bh && *same * 10 < *n * 9)).collect();
    let mut m: Vec<bool> = (0..bw * bh).map(|i| good[id[at(i)] as usize]).collect();
    grow(&mut m, bw, bh, 1);
    // Bỏ gợn lẻ: co một điểm, chỉ giữ khối đáng kể, rồi lấp lỗ nhỏ trong lòng.
    let turn = |m: &mut Vec<bool>| for v in m.iter_mut() { *v = !*v };
    turn(&mut m); grow(&mut m, bw, bh, 2); turn(&mut m);
    let mask = |m: &[bool]| Pic { px: m.iter().map(|v| if *v { 0 } else { 0xffffff }).collect(), w: bw as u32, h: bh as u32 };
    let (i, q) = parts(&mask(&m));
    let top = q.iter().filter(|q| q.sum[0] == 0).map(|q| q.n).max()?;
    for (v, i) in m.iter_mut().zip(&i) { let q = &q[*i as usize]; if q.sum[0] == 0 && q.n * 12 < top { *v = false } }
    let (i, q) = parts(&mask(&m));
    for (v, i) in m.iter_mut().zip(&i) { let q = &q[*i as usize]; if q.sum[0] != 0 && q.n < bw * bh / 150 && q.b[0] > 0 && q.b[1] > 0 && q.b[2] < bw && q.b[3] < bh { *v = true } }
    let whole: i32 = q.iter().filter(|q| q.sum[0] == 0).map(|q| q.n).sum();
    if top * 100 < whole * 88 { return None }
    let n = m.iter().filter(|v| **v).count() as i32;
    if n * 100 < bw * bh * 12 || n * 100 > bw * bh * 93 { return None }
    let mut o = part_of(p, b);
    for y in 0..bh { for x in 0..bw {
        let mut a = 0;
        for j in -1..=1 { for i in -1..=1 { let (x, y) = ((x + i).clamp(0, bw - 1), (y + j).clamp(0, bh - 1)); if m[(y * bw + x) as usize] { a += 1 } } }
        let v = &mut o.px[(y * bw + x) as usize];
        *v = *v & 0xff_ffff | (a * 255 / 9u32) << 24;
    } }
    Some(o)
}
/// Tách nền trong ô `b`; trả về phần hình có độ trong suốt, cùng cỡ với ô. None là tách không ra hình rõ ràng.
fn lift(c: &mut Craft, p: &Pic, b: B) -> Result<Option<Pic>, String> {
    if let Some(q) = carve(p, b) { return Ok(Some(q)) }
    // Ảnh chụp mép mềm: nhờ bộ tách nền của PhotoCraft.
    let name = format!("~$galoa-tach-{}.png", std::process::id());
    let at = home().join(&name);
    let mut q = part_of(p, b);
    fs::write(&at, png(&q)).map_err(|e| e.to_string())?;
    let r = (|| -> Result<Vec<u8>, String> {
        c.open(&name)?;
        let l = c.call("doc.inspect", obj! {})?.get("layers").list().first().map(|l| l.get("id").clone()).ok_or("bad picture")?;
        c.call("engine.execute", obj! { "command" => "layer.removeBackground", "params" => obj! { "layer" => l } })?;
        c.alpha()
    })();
    let _ = fs::remove_file(&at);
    let Ok(a) = r else { return Ok(None) };
    if a.len() != q.px.len() { return Ok(None) }
    let full: usize = a.iter().map(|v| *v as usize).sum::<usize>() / 255;
    if full * 100 < a.len() * 6 || full * 100 > a.len() * 95 { return Ok(None) }
    // Hình thật thì ít chạm mép ô; chạm nhiều nghĩa là kéo theo cả nền.
    let (w, h) = (q.w as usize, q.h as usize);
    let side = [(b[0] > 0, (0..h).map(|y| y * w).collect::<Vec<_>>()), (b[2] < p.w as i32, (0..h).map(|y| y * w + w - 1).collect()), (b[1] > 0, (0..w).collect()), (b[3] < p.h as i32, (0..w).map(|x| (h - 1) * w + x).collect())];
    if side.iter().any(|(on, v)| *on && v.iter().filter(|i| a[**i] > 128).count() * 4 > v.len()) { return Ok(None) }
    for (v, a) in q.px.iter_mut().zip(a) { *v = *v & 0xff_ffff | (a as u32) << 24 }
    Ok(Some(q))
}
/// Màu chữ hay gặp nhất (bỏ phần răng cưa ở mép) và độ đậm: phần ô mà nét chữ phủ kín.
fn pure(p: &Pic, t: &Line) -> ([i32; 3], f64) {
    let mut bin: std::collections::HashMap<[i32; 3], (i32, [i32; 3])> = Default::default();
    let mut n = 0;
    for y in t.b[1]..t.b[3] { for x in t.b[0]..t.b[2] {
        let i = (y * p.w as i32 + x) as usize;
        let c = rgb(p.px[i]);
        if gap(c, t.ink) >= 75 { continue }
        n += 1;
        let q = bin.entry(c.map(|v| v / 20)).or_default();
        q.0 += 1;
        for k in 0..3 { q.1[k] += c[k] }
    } }
    let ink = bin.values().max_by_key(|q| q.0).map_or(t.ink, |q| q.1.map(|v| v / q.0));
    (ink, n as f64 / ((t.b[2] - t.b[0]) * (t.b[3] - t.b[1])).max(1) as f64)
}
/// Màu viền ngay sát ngoài nét chữ và độ dày của nó, nếu viền khác hẳn nền ở xa hơn.
fn rim(p: &Pic, id: &[u32], l: &[Part], t: &Line) -> Option<([i32; 3], i32)> {
    let (w, h) = (p.w as i32, p.h as i32);
    let z = pad(t.b, t.tall / 2);
    let z = [z[0].max(0), z[1].max(0), z[2].min(w), z[3].min(h)];
    let q = part_of(p, z);
    let (qw, qh) = (q.w as i32, q.h as i32);
    let mut m: Vec<bool> = (0..qw * qh).map(|i| { let a = &l[id[((z[1] + i / qw) * w + z[0] + i % qw) as usize] as usize]; holds(pad(t.b, 1), a.b) && gap(a.ink(), t.ink) < 75 }).collect();
    let mut ring = vec![];
    for _ in 0..(t.tall / 3).clamp(5, 26) {
        let old = m.clone();
        grow(&mut m, qw, qh, 1);
        let mut v: Vec<[i32; 3]> = (0..m.len()).filter(|i| m[*i] && !old[*i]).map(|i| rgb(q.px[i])).collect();
        if v.is_empty() { break }
        let k = v.len() / 2;
        ring.push([0, 1, 2].map(|i| { v.sort_by_key(|c| c[i]); v[k][i] }));
    }
    let last = *ring.last()?;
    // Viền: vài vòng liên tiếp cùng một màu, khác cả chữ lẫn nền xa.
    let edge = *ring.iter().skip(1).take(4).max_by_key(|c| gap(**c, last).min(gap(**c, t.ink)))?;
    let n = ring.iter().filter(|c| gap(**c, edge) < 60).count() as i32;
    (gap(edge, last) > 90 && gap(edge, t.ink) > 90 && n >= 1).then_some((edge, n + 1))
}
fn digits(p: &mut Pic, x: i32, y: i32, t: &str, s: i32, ink: u32) {
    const D: [u16; 10] = [0o75557, 0o26227, 0o71747, 0o71717, 0o55711, 0o74717, 0o74757, 0o71222, 0o75757, 0o75717];
    let mut dot = |x: i32, y: i32, c: u32| if x >= 0 && y >= 0 && x < p.w as i32 && y < p.h as i32 { p.px[(y * p.w as i32 + x) as usize] = c };
    let n = t.len() as i32;
    for j in -s..6 * s { for i in -s..(4 * n) * s { dot(x + i, y + j, 0xff000000) } }
    for (k, c) in t.chars().enumerate() { if let Some(d) = c.to_digit(10) { for j in 0..5 { for i in 0..3 { if D[d as usize] >> (14 - j * 3 - i) & 1 == 1 { for a in 0..s { for b in 0..s { dot(x + (k as i32 * 4 + i) * s + a, y + j * s + b, ink) } } } } } } }
}
fn frame(p: &mut Pic, b: B, s: i32, ink: u32) { for y in b[1] - s..b[3] + s { for x in b[0] - s..b[2] + s { if (x < b[0] || x >= b[2] || y < b[1] || y >= b[3]) && x >= 0 && y >= 0 && x < p.w as i32 && y < p.h as i32 { p.px[(y * p.w as i32 + x) as usize] = ink } } } }
/// Thu hay phóng một mảnh ảnh về đúng cỡ (trung bình từng ô).
fn resize(p: &Pic, w: u32, h: u32) -> Pic {
    let mut px = Vec::with_capacity((w * h) as usize);
    for y in 0..h { for x in 0..w {
        let (x0, y0) = (x * p.w / w, y * p.h / h);
        let (x1, y1) = (((x + 1) * p.w).div_ceil(w).clamp(x0 + 1, p.w), ((y + 1) * p.h).div_ceil(h).clamp(y0 + 1, p.h));
        let (mut s, mut n) = ([0i32; 3], 0);
        for j in y0..y1 { for i in x0..x1 { let c = rgb(p.px[(j * p.w + i) as usize]); for k in 0..3 { s[k] += c[k] } n += 1 } }
        px.push(0xff00_0000 | ((s[0] / n) as u32) << 16 | ((s[1] / n) as u32) << 8 | (s[2] / n) as u32);
    } }
    Pic { px, w, h }
}
/// Bảng đọc chữ: mỗi hàng là một số và ảnh cắt của đúng khung đó.
fn sheet(p: &Pic, l: &[Line]) -> Pic {
    const W: i32 = 1000;
    let cut: Vec<Pic> = l.iter().map(|t| {
        let b = pad(t.b, (t.tall / 5).max(2));
        let q = part_of(p, [b[0].max(0), b[1].max(0), b[2].min(p.w as i32), b[3].min(p.h as i32)]);
        let k = (44.0 / q.h as f64).min((W - 80) as f64 / q.w as f64);
        resize(&q, ((q.w as f64 * k) as u32).max(1), ((q.h as f64 * k) as u32).max(1))
    }).collect();
    let mut o = Pic { px: vec![0xff202020; (W as usize) * (52 * l.len().max(1))], w: W as u32, h: 52 * l.len().max(1) as u32 };
    for (i, q) in cut.iter().enumerate() {
        let y = i as i32 * 52 + 4;
        digits(&mut o, 10, y + 10, &(i + 1).to_string(), 5, 0xffffe600);
        for j in 0..q.h as i32 { for x in 0..q.w as i32 { o.px[((y + j) * W + 70 + x) as usize] = q.px[(j * q.w as i32 + x) as usize] } }
    }
    o
}
/// Khung lệch cỡ với câu chữ bao nhiêu lần (theo logarit); trên 0.8 là chắc chắn không phải khung của câu đó.
fn odds(t: &Line, s: &str) -> f64 { ((t.b[2] - t.b[0]) as f64 / (t.tall.max(1) as f64 * s.trim().chars().count().max(1) as f64 * 0.5)).ln().abs() }
/// AI ghi nhầm số khung thì xếp lại: câu chữ và khung đều đi từ trên xuống, chọn cách xếp khớp độ dài nhất, ưu tiên số AI đã ghi.
fn align(said: &[(usize, &str)], l: &[Line]) -> Vec<Option<usize>> {
    let (n, m) = (said.len(), l.len());
    let cost = |i: usize, j: usize| { let c = odds(&l[j], said[i].1); if c > 0.8 { 9.0 } else { c + if said[i].0 == j + 1 { 0.0 } else { 0.3 } } };
    let mut d = vec![vec![0.0f64; m + 1]; n + 1];
    for i in 1..=n { for j in 0..=m {
        let skip = d[i - 1][j] + 2.0;
        d[i][j] = if j == 0 { skip } else { skip.min(d[i][j - 1]).min(d[i - 1][j - 1] + cost(i - 1, j - 1)) };
    } }
    let (mut i, mut j, mut o) = (n, m, vec![None; n]);
    while i > 0 {
        if j > 0 && d[i][j] == d[i][j - 1] { j -= 1 }
        else if j > 0 && d[i][j] == d[i - 1][j - 1] + cost(i - 1, j - 1) { o[i - 1] = Some(j - 1); i -= 1; j -= 1 }
        else { i -= 1 }
    }
    o
}
fn frac(v: &V, w: i32, h: i32) -> Option<B> {
    let b = four(v).filter(|b| b.iter().all(|x| (0.0..=1.0).contains(x)) && b[2] > 0.0 && b[3] > 0.0)?;
    Some([(b[0] * w as f64) as i32, (b[1] * h as f64) as i32, (((b[0] + b[2]) * w as f64) as i32).min(w), (((b[1] + b[3]) * h as f64) as i32).min(h)])
}
const FIRST: &str = "Nothing is changed yet. First picture: cyan frames = picture parts (D numbers), yellow frames = text lines (T numbers). Second picture: every T number beside its own line of text, enlarged: read the words THERE and copy the number on the same row; rows that show no letters are not text.
Now call `split` again with the same path and:
texts:[{n:3 or [3,4] when one line was found in pieces, text:\"exactly what is written, every accent and digit\", font:\"Bahnschrift|Segoe UI|Arial|Palatino Linotype|Times New Roman\", italic:true when the letters slant, weight?}] for EVERY frame that really is text; frames on faces, clothes, emblems are not text: leave them out. A line of text without a frame: give box:[x,y,w,h] as fractions 0..1 instead of n. Words inside a logo stay with the logo.
details:[{n:2, name:\"logo truong\"}] parts to take off the background as separate layers, front ones first. A part without a frame: box instead of n, read from the white ruler on the top and left edges (3 = 0.3). A frame that holds only a piece of a thing is no good: give a box around the whole thing. Leave out curtains, sky, patterns: they are the background.
To change wording for the user, write the new words in `text`; text:\"\" removes that line. A frame you do not mention stays in the picture as it is.\n";

/// `split`: tách và ghép lại. Trả về lời cho AI, ảnh xem trước, và tên ảnh đã lưu (lượt hai).
pub fn split(a: &V) -> Result<(String, Vec<String>, String), String> {
    let f = inside(a.s("path"));
    if let Some(n) = f.strip_prefix("tu-lieu/") { big(n); }
    if !home().join(&f).is_file() { return Err(format!("no picture `{f}` in the Galoa picture folder")) }
    let own = std::path::Path::new(&f).with_extension("pcraft");
    if home().join(&own).is_file() { return Err(format!("`{f}` already has its layers: change it with `execute` {{\"open\":\"{}\"}}", own.to_string_lossy())) }
    let mut c = Craft::start()?;
    c.open(&f)?;
    // Quá lớn thì thu lại cho nhanh; quá nhỏ thì phóng lên cho chữ rõ nét.
    let d = c.call("doc.inspect", obj! {})?;
    let long = d.n("width").unwrap_or(0.0).max(d.n("height").unwrap_or(0.0));
    if !(1400.0..=2600.0).contains(&long) { let k = if long > 2600.0 { 2600.0 } else { 1800.0 } / long.max(1.0); c.call("engine.execute", obj! { "command" => "image.imageSize", "params" => obj! { "width" => (d.n("width").unwrap_or(0.0) * k).round(), "height" => (d.n("height").unwrap_or(0.0) * k).round() } })?; }
    let pic = c.picture()?;
    let (w, h) = (pic.w as i32, pic.h as i32);
    let (id, l) = parts(&pic);
    let found = rows(&pic, &l);
    let mut clean = Pic { px: pic.px.clone(), w: pic.w, h: pic.h };
    mend(&mut clean, &hole(&pic, &id, &l, &found));
    let things = blobs(&clean);
    let show = |c: &mut Craft, p: &Pic, side: i32| -> Result<String, String> {
        let n = format!("~$galoa-xem-{}.png", std::process::id());
        fs::write(home().join(&n), png(p)).map_err(|e| e.to_string())?;
        let r = c.open(&n).and_then(|_| c.call("doc.render", obj! { "maxSide" => side }));
        let _ = fs::remove_file(home().join(&n));
        Ok(r?.s("base64").to_string())
    };
    if a.get("texts").list().is_empty() && a.get("details").list().is_empty() {
        let (mut v, s) = (Pic { px: pic.px.clone(), w: pic.w, h: pic.h }, (w.max(h) / 480).max(2));
        for (i, b) in things.iter().enumerate() { frame(&mut v, *b, s, 0xff00e5ff); digits(&mut v, b[2] - 9 * s, b[1] + s, &(i + 1).to_string(), s, 0xff00e5ff) }
        for (i, t) in found.iter().enumerate() { frame(&mut v, pad(t.b, 2), (s / 2).max(1), 0xffffe600); digits(&mut v, t.b[0] - 9 * s, t.b[1], &(i + 1).to_string(), s, 0xffffe600) }
        // Thước ở mép trên và mép trái: 1 là 0.1 bề ngang hay bề dọc, 9 là 0.9.
        for k in 1..10 { let (x, y) = (w * k / 10, h * k / 10); frame(&mut v, [x, 0, x + 1, 5 * s], s / 2, 0xffffffff); frame(&mut v, [0, y, 5 * s, y + 1], s / 2, 0xffffffff); digits(&mut v, x + 2 * s, s, &k.to_string(), s, 0xffffffff); digits(&mut v, s, y + 2 * s, &k.to_string(), s, 0xffffffff) }
        let at = |b: B| format!("[{:.3},{:.3},{:.3},{:.3}]", b[0] as f64 / w as f64, b[1] as f64 / h as f64, (b[2] - b[0]) as f64 / w as f64, (b[3] - b[1]) as f64 / h as f64);
        let mut o = FIRST.to_string();
        for (i, t) in found.iter().enumerate() { o += &format!("T{} {}\n", i + 1, at(t.b)) }
        for (i, b) in things.iter().enumerate() { o += &format!("D{} {}\n", i + 1, at(*b)) }
        let mut see = vec![show(&mut c, &v, 1400)?];
        if !found.is_empty() { see.push(show(&mut c, &sheet(&pic, &found), 1600)?) }
        return Ok((o, see, String::new()));
    }
    let mut o = String::new();
    // Chữ: gom ô, màu, viền.
    let mut texts: Vec<(Line, &V)> = vec![];
    // Số khung nào lệch hẳn cỡ chữ thì xếp lại cả loạt.
    let solo: Vec<(usize, usize, &str)> = a.get("texts").list().iter().enumerate().filter(|(_, t)| !t.s("text").trim().is_empty()).filter_map(|(k, t)| t.get("n").num().or_else(|| t.get("n").list().first().filter(|_| t.get("n").list().len() == 1).and_then(|n| n.num())).map(|n| (k, n as usize, t.s("text")))).collect();
    let wrong = solo.iter().any(|(_, n, s)| found.get(n.wrapping_sub(1)).is_none_or(|t| odds(t, s) > 0.8));
    let fixed: Vec<(usize, Option<usize>)> = if wrong { solo.iter().map(|x| x.0).zip(align(&solo.iter().map(|x| (x.1, x.2)).collect::<Vec<_>>(), &found)).collect() } else { vec![] };
    for (k, t) in a.get("texts").list().iter().enumerate() {
        let ns: Vec<usize> = if t.get("n").list().is_empty() { t.get("n").num().map(|n| n as usize).into_iter().collect() } else { t.get("n").list().iter().filter_map(|n| n.num().map(|n| n as usize)).collect() };
        let ns = match fixed.iter().find(|f| f.0 == k) {
            Some((_, Some(j))) => { if ns != [j + 1] { o += &format!("\"{}\" was put on frame T{}, the one that fits its length\n", clip(t.s("text"), 30), j + 1) } vec![j + 1] }
            Some((_, None)) => { o += &format!("CHECK: \"{}\" fits no found frame: give its box\n", clip(t.s("text"), 30)); continue }
            None => ns,
        };
        let hit: Vec<&Line> = ns.iter().filter_map(|n| found.get(n.wrapping_sub(1))).collect();
        let line = if let Some(b) = hit.iter().map(|t| t.b).reduce(join) { Line { b, ink: hit[0].ink, tall: hit.iter().map(|t| t.tall).max().unwrap_or(1) } }
        else if let Some(b) = frac(t.get("box"), w, h) {
            // Trong ô: màu của nhóm mảng nhỏ chiếm nhiều điểm nhất là màu chữ.
            let v: Vec<&Part> = l.iter().filter(|p| holds(b, p.b) && p.h() * 6 > b[3] - b[1] && p.n > 12).collect();
            let Some(top) = v.iter().max_by_key(|p| v.iter().filter(|q| gap(q.ink(), p.ink()) < 75).map(|q| q.n).sum::<i32>()) else { o += &format!("no text seen in the box of \"{}\"\n", clip(t.s("text"), 30)); continue };
            let z = v.iter().filter(|q| gap(q.ink(), top.ink()) < 75).map(|q| q.b).reduce(join).unwrap_or(b);
            let (tall, n) = ((z[3] - z[1]) * 7 / 10, v.iter().filter(|q| gap(q.ink(), top.ink()) < 75).map(|q| q.n as i64).sum());
            let (z, ink) = heart(&l, z, top.ink(), tall, n);
            Line { b: z, ink, tall }
        } else { o += &format!("\"{}\" has neither a valid n nor box\n", clip(t.s("text"), 30)); continue };
        if hit.iter().any(|a| hit.iter().any(|b| a.b[3].min(b.b[3]) - a.b[1].max(b.b[1]) < (a.b[3] - a.b[1]).min(b.b[3] - b.b[1]) / 3)) { o += &format!("\"{}\" joins frames of different rows: give one entry per row\n", clip(t.s("text"), 30)); continue }
        if texts.iter().any(|(q, _)| meets(pad(q.b, -q.tall / 4), pad(line.b, -line.tall / 4))) { o += &format!("\"{}\" covers the same place as another text: skipped\n", clip(t.s("text"), 30)); continue }
        texts.push((line, t));
    }
    let boxes: Vec<Line> = texts.iter().map(|(t, _)| t.clone()).collect();
    let mut back = Pic { px: pic.px.clone(), w: pic.w, h: pic.h };
    let gone = hole(&pic, &id, &l, &boxes);
    mend(&mut back, &gone);
    // Chi tiết: lấy từng thứ ra khỏi ảnh đã sạch chữ, vá chỗ nó đứng rồi mới lấy thứ sau.
    let base = slug(&if a.s("name").is_empty() { format!("{}-tach", tidy(&f)) } else { a.s("name").into() });
    let _ = fs::create_dir_all(home().join("tai-ve"));
    let mut cut: Vec<(String, B)> = vec![];
    for t in a.get("details").list().iter().take(12) {
        let name = if t.s("name").is_empty() { "chi-tiet" } else { t.s("name") };
        let Some(b) = t.get("n").num().and_then(|n| things.get((n as usize).wrapping_sub(1)).copied()).or_else(|| frac(t.get("box"), w, h)) else { o += &format!("{name}: no valid n or box\n"); continue };
        let g = ((b[2] - b[0]).min(b[3] - b[1]) / 25).max(4);
        let b = [(b[0] - g).max(0), (b[1] - g).max(0), (b[2] + g).min(w), (b[3] + g).min(h)];
        let Some(q) = lift(&mut c, &back, b)? else { o += &format!("{name}: no clean outline, it stays in the background\n"); continue };
        let mut m = vec![false; (w * h) as usize];
        for y in b[1]..b[3] { for x in b[0]..b[2] { m[(y * w + x) as usize] = q.px[((y - b[1]) * (b[2] - b[0]) + x - b[0]) as usize] >> 24 > 20 } }
        grow(&mut m, w, h, 3);
        mend(&mut back, &m);
        let file = format!("tai-ve/{base}-{}-{}.png", cut.len() + 1, slug(name));
        fs::write(home().join(&file), png(&q)).map_err(|e| e.to_string())?;
        o += &format!("{name}: {file}\n");
        cut.push((file, b));
    }
    let nen = format!("tai-ve/{base}-nen.png");
    fs::write(home().join(&nen), png(&back)).map_err(|e| e.to_string())?;
    o += &format!("background: {nen}\n");
    // Ghép lại.
    let name = free(&home(), &base);
    while c.call("doc.close", obj! {}).is_ok() {}
    c.call("doc.new", obj! { "width" => w as f64, "height" => h as f64, "background" => "#ffffff" })?;
    for (f, b) in std::iter::once(&(nen, [0, 0, w, h])).chain(&cut) { c.call("doc.place", obj! { "path" => f.clone(), "center" => vec![V::from((b[0] + b[2]) as f64 / 2.0), V::from((b[1] + b[3]) as f64 / 2.0)], "scale" => 100.0 })?; }
    let bare = c.picture()?;
    let mut items = vec![];
    for (t, v) in &texts {
        // Chữ để trống nghĩa là xoá hẳn dòng đó.
        if v.s("text").trim().is_empty() { o += "one line removed\n"; continue }
        let hex = |c: [i32; 3]| format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
        let (ink, dense) = pure(&pic, t);
        let b = [t.b[0], t.b[1], t.b[2] - t.b[0], t.b[3] - t.b[1]].map(|v| V::from(v as f64)).to_vec();
        let mut q = obj! { "text" => v.s("text").replace('\n', " "), "box" => b, "color" => hex(ink), "font" => v.s("font"), "weight" => v.n("weight").unwrap_or(700.0), "italic" => v.get("italic").clone(), "align" => "left", "stretch" => true };
        if v.b("italic") { q.set("italic", true); }
        if dense > 0.28 { q.set("thick", true); }
        let r = fit(&mut c, false, &q, &mut items)?;
        if let Some((e, n)) = rim(&pic, &id, &l, t) { c.call("engine.execute", obj! { "command" => "layer.layerStyle.stroke", "params" => obj! { "layer" => r.get("layer").clone(), "size" => n as f64, "color" => hex(e), "position" => "outside" } })?; }
        o += &format!("text layer {} \"{}\"\n", r.get("layer").dump(), clip(v.s("text"), 40));
    }
    for x in ["png", "pcraft"] { c.call("doc.save", obj! { "path" => format!("{name}.{x}") })?; }
    // Ngoài chỗ có chữ, ảnh ghép phải trùng ảnh gốc.
    let (mut bad, mut all) = (0u64, 0u64);
    for i in 0..gone.len() { if !gone[i] { all += 1; if gap(rgb(pic.px[i]), rgb(bare.px[i])) > 60 { bad += 1 } } }
    let same = 100.0 - bad as f64 * 100.0 / all.max(1) as f64;
    let see = c.call("doc.render", obj! { "maxSide" => 1100 })?.s("base64").to_string();
    o += &format!("The rebuilt picture matches the original on {same:.1}% of the area outside the text.\n");
    let left = found.len() as i64 - texts.len() as i64;
    if same < 97.0 { o += "CHECK: a detail left a visible trace; look at the preview and leave that detail out if it looks wrong.\n" }
    o += &format!("{left} found frames were not named as text and stay as pictures. If a line of text is wrong or missing, call `split` again with the full corrected lists; otherwise answer below. Every text is live and every detail is its own layer, so single changes go through `execute` with open:\"{name}.png\".\n");
    o += &chot::ask(&texts.iter().map(|t| t.1.s("text")).filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" | "));
    Ok((format!("{SAVED}{}\n{o}", home().join(format!("{name}.png")).display()), vec![see], name))
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn wrong_numbers_are_put_right() {
        let f = |y: i32, w: i32, t: i32| Line { b: [0, y, w, y + t], ink: [0; 3], tall: t };
        let l = [f(0, 240, 17), f(20, 36, 32), f(60, 1100, 43), f(120, 1200, 43), f(180, 60, 40)];
        let (a, b, c) = ("TIỂU ĐOÀN HỖN HỢP LÝ SƠN", "x".repeat(62), "y".repeat(70));
        assert_eq!(align(&[(1, a), (2, &b), (3, &c)], &l), [Some(0), Some(2), Some(3)]);
    }
    fn sheet() -> Pic { let mut p = Pic { px: vec![0xffff8020; 400 * 200], w: 400, h: 200 }; for k in 0..6 { for y in 60..90 { for x in 0..12 { p.px[y * 400 + 60 + k * 20 + x] = 0xff202080 } } } p }
    #[test] fn a_row_of_letters_is_one_line() {
        let p = sheet();
        let (_, l) = parts(&p);
        let r = rows(&p, &l);
        assert_eq!((r.len(), r[0].b, r[0].ink), (1, [60, 60, 172, 90], [0x20, 0x20, 0x80]));
    }
    #[test] fn erased_text_leaves_the_background() {
        let mut p = sheet();
        let (id, l) = parts(&p);
        let m = hole(&p, &id, &l, &rows(&p, &l));
        mend(&mut p, &m);
        assert!(p.px.iter().all(|v| gap(rgb(*v), [255, 128, 32]) < 4));
    }
    #[test] fn png_has_the_right_check_sums() {
        let b = png(&Pic { px: vec![0x80ff0000], w: 1, h: 1 });
        assert_eq!(&b[b.len() - 4..], [0xae, 0x42, 0x60, 0x82]);
        assert_eq!(&b[8..16], [0, 0, 0, 13, b'I', b'H', b'D', b'R']);
    }
}
