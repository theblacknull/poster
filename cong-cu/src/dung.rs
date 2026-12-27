//! Dựng poster từ `brief.json`: khoá đầu vào trước, rồi xếp bảy lớp theo một thứ tự cố định.
//! AI chỉ chọn nội dung và khuôn; cỡ chữ, lề, giãn dòng, độ đậm lớp phủ, chỗ đứng là do đo mà ra.
use super::*;

const FORMS: [&str; 6] = ["words", "photo", "cutout", "info", "collage", "stage"];
/// Bộ màu 60-30-10 theo lực lượng: nền, phụ, nhấn.
const COLORS: [(&str, [&str; 3]); 12] = [
    ("phong khong", ["#0a2c57", "#1f5f9e", "#ffd24a"]), ("khong quan", ["#0a2c57", "#1f5f9e", "#ffd24a"]), ("hai quan", ["#0b2545", "#1d5c8f", "#ffd24a"]), ("canh sat bien", ["#0b3a63", "#2277ad", "#ffd24a"]),
    ("bien phong", ["#12372a", "#2f6b4c", "#ffcf3f"]), ("dan quan", ["#23402a", "#4c7a4a", "#ffcf3f"]), ("luc quan", ["#17331f", "#3c6b3f", "#ffcf3f"]), ("cong an", ["#7a0f14", "#b3202a", "#ffd24a"]), ("quan doi", RED), ("quoc khanh", RED), ("22 12", RED), ("dang", RED),
];
const RED: [&str; 3] = ["#7a0f14", "#c8102e", "#ffd24a"];
const CREAM: &str = "#fff3d6";

fn nums(a: &[f64]) -> Vec<V> { a.iter().map(|x| V::from(*x)).collect() }
fn flat_words(s: &str) -> String { words(s).iter().map(|w| fold(w)).collect::<Vec<_>>().join(" ") }
fn lines_of(v: &V) -> Vec<String> { v.list().iter().map(|x| x.str().trim().to_string()).filter(|s| !s.is_empty()).collect() }
/// Thư mục riêng của một poster: `brief.json` và chủ thể đã tách.
pub fn room(name: &str) -> PathBuf { home().join("du-an").join(name) }
pub fn load(name: &str) -> Option<V> { parse(&fs::read_to_string(room(name).join("brief.json")).ok()?) }
pub fn save(name: &str, b: &V) { let d = room(name); if fs::create_dir_all(&d).is_ok() { let _ = fs::write(d.join("brief.json"), b.dump()); } }

/// Khoá đầu vào: điền chỗ thiếu, báo một lần mọi chỗ sai. Chưa qua đây thì chưa vẽ gì.
/// Vai của từng mảnh ghép trong khuôn stage.
const PIECES: [&str; 5] = ["people", "landmark", "object", "scene", "flowers"];
const VIEW: &str = "tu-lieu/anh-that-bo-doi-duyet-doi-ngu-o-truong-sa.jpg";
const GUARD: &str = "tu-lieu/anh-that-doi-danh-du-ba-quan-chung-voi-quan-ky.jpg";
/// Luật chung cho mọi khuôn: logo của từng đơn vị, không lặp ảnh, và mọi thứ người dùng kể ra đều phải có chỗ trong bài.
fn whole_brief(b: &mut V) {
    // `logo` là cách viết gọn của `logos` một mục.
    let one = b.s("logo").to_string();
    let none = matches!(one.as_str(), "refused" | "none");
    if b.get("logos").list().is_empty() && !one.is_empty() && !none { let l = obj! { "path" => one, "name" => b.s("unit") }; b.set("logos", vec![l]); }
    if none { b.del("logos"); }
    let unit = b.s("unit").trim().to_string();
    // Thiếu logo mà biết đơn vị thì máy tự gắn, mỗi đơn vị một cái.
    if b.get("logos").list().is_empty() && !unit.is_empty() && !b.b("user_said_no_logo") {
        let mut l = vec![];
        for u in units(&unit) { match emblem(&u) { Some(p) => l.push(obj! { "path" => p, "name" => u }), None => note(b, format!("no emblem for \"{u}\" in the library: ask the user to send its logo")) } }
        if !l.is_empty() { note(b, "logos were filled in from the unit names".into()); b.set("logos", l.into_iter().take(3).collect::<Vec<V>>()); }
    }
    let l: Vec<V> = b.get("logos").list().iter().filter(|l| !l.s("path").is_empty()).cloned().collect();
    if l.len() < b.get("logos").list().len() { b.set("logos", l); }
    // Tên chương trình viết dài thì giữ mấy từ đầu, phần còn lại lên đầu câu chính.
    let title = b.s("title").trim().to_string();
    let w: Vec<&str> = title.split_whitespace().collect();
    if w.len() > 4 {
        let n = if flat_words(&title).starts_with("le ky niem") || flat_words(&title).starts_with("chuong trinh") && w.len() == 5 { 3 } else { 2 };
        let (rest, head) = (w[n..].join(" ").to_uppercase(), b.s("headline").trim().to_string());
        let head = if flat_words(&head).contains(&flat_words(&rest)) { head } else { format!("{rest}\n{head}") };
        b.set("title", w[..n].join(" ")).set("headline", head).set("exact", true);
    }
    // Câu chính mở đầu bằng đúng tên chương trình thì bỏ phần lặp.
    let (t, h) = (flat_words(b.s("title")), b.s("headline").trim().to_string());
    let n = t.split_whitespace().count();
    if n > 0 && flat_words(&h).starts_with(&format!("{t} ")) {
        let mut left = n;
        let cut = h.char_indices().find(|(i, c)| { if c.is_whitespace() && !h[..*i].ends_with(char::is_whitespace) { left -= 1 } left == 0 }).map(|(i, _)| i);
        if let Some(i) = cut { b.set("headline", h[i..].trim()); }
    }
    // Tên sự kiện bắt đầu đúng bằng tiêu đề và câu chính mà còn vế sau có con số: vế sau xuống dòng phụ, khỏi rơi mất.
    if b.s("sub").trim().is_empty() {
        let said = flat_words(&format!("{} {}", b.s("title"), b.s("headline")));
        let (event, n) = (b.s("event").to_string(), said.split_whitespace().count());
        if n > 0 && flat_words(&event).starts_with(&format!("{said} ")) {
            let rest = event.split_whitespace().filter(|w| !flat_words(w).is_empty()).skip(n).collect::<Vec<_>>().join(" ");
            if rest.chars().any(|c| c.is_ascii_digit()) { b.set("sub", rest); }
        }
    }
    lend(b);
}
fn near(p: &str) -> String {
    let key = |s: &str| fold(s).chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>();
    let f = inside(p);
    let Some(n) = f.strip_prefix("tu-lieu/") else { return p.into() };
    let Ok(l) = index() else { return p.into() };
    if l.iter().any(|e| e.s("tep") == n) { return p.into() }
    l.iter().find(|e| !e.s("tep").is_empty() && key(e.s("tep")) == key(n)).map_or(p.into(), |e| format!("tu-lieu/{}", e.s("tep")))
}
/// Bỏ từ chỉ vị trí và khổ hình: "hàng hoa hướng dương dưới chân" thì tra "hang hoa huong duong".
fn thing(want: &str) -> String {
    let mut t = format!(" {} ", flat_words(want));
    for p in ["duoi chan", "phia duoi", "phia tren", "phia sau", "phia truoc", "o giua", "chinh giua", "ben trai", "ben phai", "hai ben", "o goc", "o tren", "o duoi", "quan su", "viet nam"] { t = t.replace(&format!(" {p} "), " "); }
    t.trim().to_string()
}
fn note(b: &mut V, t: String) { let mut l = b.get("notes").list().to_vec(); l.push(V::from(t)); b.set("notes", l); }
/// Tách "Tiểu đoàn A và Trường B" thành từng đơn vị.
fn units(t: &str) -> Vec<String> { t.replace(" · ", "|").replace(" - Đoàn", "|Đoàn").replace(" và ", "|").replace([',', ';', '&', '\n'], "|").split('|').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect() }
/// Phù hiệu theo tên đơn vị: có của riêng thì dùng, đơn vị quân đội khác thì quân hiệu; ngoài ra thì không đoán.
pub fn emblem(unit: &str) -> Option<&'static str> {
    let u = format!(" {} ", flat_words(unit));
    EMBLEMS.iter().find(|e| e.0.iter().any(|k| u.contains(&format!(" {k} ")))).map(|e| e.1)
}
const EMBLEMS: &[(&[&str], &str)] = &[
    (&["thanh nien", "chi doan", "doan truong", "doan xa"], "tu-lieu/co-doan-tncs-ho-chi-minh.png"),
    (&["phong khong", "khong quan"], "tu-lieu/phu-hieu-tay-ao-phong-khong-khong-quan.png"),
    (&["hai quan"], "tu-lieu/phu-hieu-tay-ao-hai-quan.png"),
    (&["bien phong"], "tu-lieu/phu-hieu-tay-ao-bo-doi-bien-phong.png"),
    (&["dan quan"], "tu-lieu/phu-hieu-tay-ao-dan-quan-tu-ve-2.png"),
    (&["canh sat bien"], "tu-lieu/quan-hieu-canh-sat-bien.png"),
    (&["cong an", "canh sat"], "tu-lieu/cong-an-hieu-co-canh-tung.png"),
    (&["quan doi", "bo doi", "luc quan", "quan khu", "quan doan", "su doan", "lu doan", "trung doan", "tieu doan", "dai doi", "quan su", "phao binh", "cong binh", "dac cong", "tang thiet giap", "binh chung", "quan chung", "thong tin lien lac", "bo tu lenh", "luc luong vu trang"], "tu-lieu/quan-hieu-quan-doi-nhan-dan-viet-nam.png"),
];
/// Dọn danh sách ảnh: bỏ ảnh lặp, bỏ mảnh không có thật; rồi dò từng thứ người dùng kể ra, thiếu mà kho có thì thêm vào (khuôn nhiều mảnh) hoặc báo lại.
fn lend(b: &mut V) {
    // Đường dẫn gõ lệch dấu cách, dấu gạch: tìm đúng tệp trong kho.
    for k in ["support", "pieces", "logos"] { if b.has(k) { let l: Vec<V> = b.get(k).list().iter().map(|p| p.clone().with("path", near(p.s("path")))).collect(); b.set(k, l); } }
    if b.has("main") { let m = b.get("main").clone(); if !m.s("path").is_empty() { b.set("main", m.clone().with("path", near(m.s("path")))); } }
    let stage = b.s("form") == "stage";
    let mut used: Vec<String> = if stage { vec![] } else { vec![b.at("main.path").str().to_string()] };
    for k in ["support", "pieces"] {
        if !b.has(k) { continue }
        if k == "pieces" && !stage { continue }
        let mut keep = vec![];
        for p in b.get(k).list().to_vec() {
            let f = inside(p.s("path"));
            // Trong kho thì tra mục lục, ngoài kho thì nhìn thẳng vào thư mục.
            let real = match f.strip_prefix("tu-lieu/") { Some(n) => index().is_ok_and(|l| l.iter().any(|e| e.s("tep") == n && !look_only(e))) || home().join(&f).is_file(), None => home().join(&f).is_file() };
            if !real && !cfg!(test) { note(b, format!("`{}` does not exist or may not be placed, so it was left out", p.s("path"))); continue }
            // Trùng ảnh: phong cảnh nhường chỗ cho chủ thể.
            if used.contains(&f) { continue }
            used.push(f);
            keep.push(p);
        }
        b.set(k, keep);
    }
    // Người dùng muốn có ảnh mà brief chưa có ảnh chính: lấy ảnh đúng ý trong kho, đơn vị quân đội thì có ảnh đội danh dự.
    let wish = b.get("asked").list().iter().map(|a| flat_words(if a.str().is_empty() { a.s("want") } else { a.str() })).find(|w| w.split_whitespace().any(|x| x == "anh" || x == "hinh"));
    if let (Some(w), true) = (wish, matches!(b.s("form"), "info" | "photo" | "collage") && b.at("main.path").str().is_empty()) {
        let topic: Vec<&str> = w.split_whitespace().filter(|x| !["co", "anh", "hinh", "that", "mot", "them"].contains(x)).collect();
        let f = if topic.is_empty() { None } else { offer(&topic.join(" ")).into_iter().find(|p| !used.contains(p)) };
        let army = emblem(b.s("unit")).is_some_and(|e| e.contains("quan-hieu-quan-doi"));
        match f.or_else(|| army.then(|| GUARD.to_string())) {
            Some(f) => { note(b, format!("the user wanted a picture, so {f} was taken as main")); b.set("main", obj! { "path" => f.clone() }); used.push(f) }
            None => note(b, "the user wanted a picture: add main:{path} from `library`".into()),
        }
    }
    // Khuôn nhiều mảnh cần người tách nền sạch. Ảnh kho không tách được mà bài của quân đội thì dùng đội danh dự, ảnh kia lùi làm cảnh sau.
    let army = b.get("logos").list().iter().any(|l| l.s("path").contains("quan-hieu-quan-doi"));
    if stage && army {
        let clean = |f: &str| f.strip_prefix("tu-lieu/").is_none_or(|n| index().is_ok_and(|l| l.iter().any(|e| e.s("tep") == n && e.get("nhan").list().iter().any(|t| t.str() == "tách nền được"))));
        let mut out: Vec<V> = vec![];
        let scene = b.get("pieces").list().iter().any(|p| p.s("as") == "scene");
        for p in b.get("pieces").list().to_vec() {
            if p.s("as") != "people" || clean(p.s("path")) { out.push(p); continue }
            if !used.iter().any(|u| u == GUARD) { used.push(GUARD.into()); out.insert(0, obj! { "path" => GUARD, "as" => "people" }); note(b, format!("{} cannot be cut out, so {GUARD} stands in front", p.s("path"))); }
        }
        // Có nhắc tới cảnh mà chưa có: lấy ảnh toàn cảnh cột mốc ngoài đảo, người nhỏ, không tranh với chủ thể.
        if !scene && b.get("asked").list().iter().any(|a| { let w = flat_words(if a.str().is_empty() { a.s("want") } else { a.str() }); w.contains("phong canh") || w.contains("canh nen") || w.contains("bien dao") }) {
            out.push(obj! { "path" => VIEW, "as" => "scene" });
            used.push(VIEW.into());
            note(b, format!("no plain landscape in the library, so {VIEW} is the scene"));
        }
        b.set("pieces", out);
    }
    let text = flat_words(&["title", "headline", "sub", "cta", "place"].iter().map(|k| b.s(k).to_string()).chain(lines_of(b.get("info"))).chain(b.get("logos").list().iter().map(|l| l.s("name").to_string())).collect::<Vec<_>>().join(" "));
    for a in b.get("asked").list().to_vec() {
        let want = if a.str().is_empty() { a.s("want") } else { a.str() };
        let w = thing(want);
        let w: Vec<&str> = w.split_whitespace().collect();
        if w.is_empty() || w[0] == "phong" && w.get(1) != Some(&"canh") || w.contains(&"poster") || w.contains(&"nen") || w.join(" ").contains("san khau") { continue }
        let said = w.iter().filter(|x| text.split_whitespace().any(|t| t == **x)).count() * 10 >= w.len() * 7;
        let has = |k: &str| w.join(" ").contains(k);
        if stage && (has("bua liem") || has("sao vang")) { b.set("emblems", true); continue }
        let kind = |k: &str| b.get("pieces").list().iter().any(|p| p.s("as") == k);
        // Người, hoa, phong cảnh: có một mảnh đúng loại là đủ.
        if stage && ((has("bo doi") || has("doi hinh") || has("nguoi") || has("chien si")) && kind("people") || has("hoa") && kind("flowers") || has("phong canh") && kind("scene")) { continue }
        let shown = used.iter().any(|p| index().ok().and_then(|l| l.iter().find(|e| !e.s("tep").is_empty() && p.ends_with(e.s("tep")))).is_some_and(|e| covers(e, want)));
        if said || shown { continue }
        // Câu chữ, con số người dùng kể ra mà chưa in lên hình.
        if w.len() > 5 || w.iter().any(|x| x.chars().any(|c| c.is_ascii_digit())) { note(b, format!("\"{want}\" is not written on the poster. If the user gave these words, add them now with one `brief` change: sub, info or place")); continue }
        let l: Vec<String> = offer(&w.join(" ")).into_iter().filter(|p| !used.contains(p)).take(3).collect();
        let Some(f) = l.first().cloned() else { if stage || has("anh") || has("hinh") { note(b, format!("the library has nothing for \"{want}\": tell the user in one sentence")) } continue };
        if stage && b.get("pieces").list().len() < 6 {
            let kind = if f.contains("hoa") { "flowers" } else if has("may bay") || has("tau") || has("xe") { "object" } else { "people" };
            let mut l = b.get("pieces").list().to_vec();
            l.push(obj! { "path" => f.clone(), "as" => kind });
            b.set("pieces", l);
            note(b, format!("\"{want}\" was missing, so {f} was added"));
            used.push(f);
        } else { note(b, format!("the user asked for \"{want}\" and it is not in the poster; the library has {}. If it matters, change `brief`", l.join(", "))) }
    }
}

/// Sửa danh sách mảnh: loại mảnh nào danh sách mới không nhắc tới thì giữ nguyên bản cũ; muốn bỏ thì phải kê lại `asked`.
pub fn keep_pieces(old: &V, patch: &V) -> Option<V> {
    if !patch.has("pieces") || patch.has("asked") { return None }
    let mut l = patch.get("pieces").list().to_vec();
    for p in old.get("pieces").list() { if !l.iter().any(|n| n.s("as") == p.s("as")) { l.push(p.clone()) } }
    Some(V::Arr(l))
}
pub fn lock(b: &V, w: f64, h: f64) -> Result<V, String> {
    let (mut b, mut bad) = (b.clone(), vec![]);
    b.del("words").del("zone_set").del("notes");
    if b.get("support").has("path") { let one = b.get("support").clone(); b.set("support", vec![one]); }
    if b.s("event").trim().is_empty() { bad.push("event: what the poster is for".to_string()) }
    let form = b.s("form").to_string();
    if !FORMS.contains(&form.as_str()) { bad.push(format!("form: one of {}", FORMS.join(", "))) }
    whole_brief(&mut b);
    let head = b.s("headline").trim().to_string();
    let n = head.split_whitespace().count();
    let most = if b.b("exact") { 40 } else if form == "stage" { 30 } else if form == "info" { 16 } else { 7 };
    if n == 0 { bad.push("headline: the words read first".into()) } else if n > most { bad.push(format!("headline has {n} words, at most {most}: keep the core and move the rest to `sub`. Only if the user dictated it word for word, add exact:true")) }
    if form == "stage" && b.s("title").trim().is_empty() { bad.push("title: short, like Cuộc thi, Hội nghị".into()) }
    if form == "stage" {
        if !["silk", "plain"].contains(&b.s("backdrop")) { let e = !b.s("unit").trim().is_empty() || b.b("emblems") || !b.get("logos").list().is_empty(); b.set("backdrop", if e { "silk" } else { "plain" }); }
        // Không nói mảnh ghép nào thì dùng ảnh chính; đơn vị quân đội mà không có ảnh thì dùng đội danh dự.
        if b.get("pieces").list().is_empty() {
            let one = match b.get("main") { m if m.has("path") => m.clone(), m if !m.str().is_empty() => obj! { "path" => m.str() }, _ if b.s("backdrop") == "silk" => obj! { "path" => GUARD }, _ => V::Null };
            if one.has("path") { let mut one = one; one.set("as", "people"); b.set("pieces", vec![one]); }
        }
        let n = b.get("pieces").list().len();
        if n > 6 { bad.push(format!("pieces: {n} is too many, at most 6")) }
        for p in b.get("pieces").list() { if p.s("path").is_empty() || !PIECES.contains(&p.s("as")) { bad.push(format!("pieces: each needs path and as, one of {}", PIECES.join(", "))); break } }
        if b.get("pieces").list().iter().filter(|p| p.s("as") == "scene").count() > 1 { bad.push("pieces: only one scene".into()) }
        if b.get("pieces").list().iter().filter(|p| ["people", "landmark", "object"].contains(&p.s("as"))).count() > 4 { bad.push("pieces: at most 4 people, landmark or object, more only gets crowded".into()) }
    }
    if matches!(form.as_str(), "photo" | "cutout" | "info" | "collage") && b.at("main.path").str().is_empty() && form != "info" { bad.push(format!("main:{{path}}: form {form} needs a picture from `library` or `download`")) }
    if form == "collage" && !(1..=3).contains(&b.get("support").list().len()) { bad.push("support: 1 to 3 pictures as [{path},...] for a collage".into()) }
    if form == "info" && lines_of(b.get("info")).is_empty() { bad.push("info: the facts, one short line each, like [\"07:30 ngày 22/12\",\"Hội trường lớn\"]".into()) }
    if lines_of(b.get("info")).len() > 6 { bad.push("info: at most 6 lines".into()) }
    let style = b.s("style").to_string();
    if style.is_empty() {
        let e = flat_words(b.s("event"));
        let pomp = ["ky niem", "quoc khanh", "thanh lap", "dai hoi", "truyen thong", "chien thang"].iter().any(|k| e.contains(k));
        b.set("style", if pomp { "gold" } else { "photo" });
    } else if !["photo", "duotone", "gold"].contains(&style.as_str()) { bad.push("style: photo, duotone or gold".into()) }
    // Ghép nhiều ảnh luôn giữ màu thật.
    if form == "collage" && b.s("style") == "duotone" { b.set("style", "photo"); }
    let hex = |s: &str| s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|c| c.is_ascii_hexdigit());
    let own = lines_of(b.get("colors"));
    if own.is_empty() {
        let who = format!(" {} ", flat_words(&format!("{} {}", b.s("unit"), b.s("event"))));
        // Không phải lực lượng nào thì để trống: lấy màu từ chính ảnh lúc dựng.
        if let Some(c) = COLORS.iter().find(|c| who.contains(&format!(" {} ", c.0))) { b.set("colors", c.1.iter().map(|s| V::from(*s)).collect::<Vec<V>>()); }
    } else if own.len() != 3 || !own.iter().all(|s| hex(s)) { bad.push("colors: exactly [\"#base 60%\",\"#second 30%\",\"#accent 10%\"], or leave out".into()) }
    else if ratio(light(color(&own[0])), light(color(CREAM))) < 5.0 { bad.push(format!("colors: base {} is too light for cream words, take a darker one", own[0])) }
    else if ratio(light(color(&own[0])), light(color(&own[2]))) < 4.5 { bad.push(format!("colors: accent {} does not stand out from base {}", own[2], own[0])) }
    if !bad.is_empty() { return Err(format!("Nothing was drawn. The brief is not complete:\n- {}", bad.join("\n- "))) }
    let mut said = vec![b.s("title").to_string(), head.replace('\n', " "), b.s("sub").to_string()];
    said.extend(lines_of(b.get("info")));
    said.push(b.s("cta").into());
    said.push(b.s("place").into());
    b.set("words", said.into_iter().filter(|s| !s.trim().is_empty()).collect::<Vec<_>>().join("; "));
    b.set("canvas", obj! { "width" => w, "height" => h, "margin" => (w.min(h) * 80.0 / 1080.0).round() });
    Ok(b)
}
/// Người dùng sửa chữ ở bảng ảnh rồi mới nhờ đổi kiểu: lấy chữ đang có trên ảnh, đừng đưa chữ cũ trở lại.
pub fn sync(b: &mut V, doc: &V) {
    let mut info = lines_of(b.get("info"));
    for l in doc.get("layers").list() {
        let (n, t) = (l.s("name"), l.at("text.text").str().trim());
        if t.is_empty() { continue }
        match n { "Text_Headline" => { if t.replace('\n', " ") != b.s("headline").replace('\n', " ") { b.set("headline", t).set("exact", true); } } "Text_Title" => { b.set("title", t); } "Text_Place" => { b.set("place", t); } "Text_Subhead" => { b.set("sub", t.replace('\n', " ")); } "Text_CTA" => { b.set("cta", t); }
            _ => if let Some(i) = n.strip_prefix("Text_Metadata_").and_then(|i| i.parse::<usize>().ok()) { if let Some(x) = info.get_mut(i) { *x = t.replace('\n', " ") } } }
    }
    if !info.is_empty() { b.set("info", info.iter().map(|s| V::from(s.as_str())).collect::<Vec<V>>()); }
}

pub fn light(v: u32) -> f64 { let f = |i: u32| { let c = (v >> i & 255) as f64 / 255.0; if c < 0.04 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } }; 0.2126 * f(16) + 0.7152 * f(8) + 0.0722 * f(0) + 0.05 }
pub fn ratio(a: f64, b: f64) -> f64 { a.max(b) / a.min(b) }
/// Tương phản ở phần xấu nhất (một phần mười số điểm) của vùng sắp đặt chữ.
fn worst(p: &Pic, r: [f64; 4], ink: u32) -> f64 {
    let (k, mut l) = (light(ink), vec![]);
    for y in (r[1].max(0.0) as u32..(r[3].max(0.0) as u32).min(p.h)).step_by(4) { for x in (r[0].max(0.0) as u32..(r[2].max(0.0) as u32).min(p.w)).step_by(4) { l.push(ratio(k, light(p.px[(y * p.w + x) as usize]))) } }
    if l.is_empty() { return 21.0 }
    l.sort_by(f64::total_cmp);
    l[l.len() / 10]
}

/// Khuôn mặt trong ảnh đang mở: trái, trên, phải, dưới.
fn faces(c: &mut Craft) -> Vec<[f64; 4]> { run(c, "image.detectFaces", obj! { "minScore" => 0.6 }).map(|r| r.get("faces").list().iter().filter_map(|f| four(f.get("rect"))).map(|b| [b[0], b[1], b[0] + b[2], b[1] + b[3]]).collect()).unwrap_or_default() }
/// Ảnh PNG có nền trong suốt sẵn.
fn clear_png(f: &Path) -> bool { fs::File::open(f).ok().and_then(|mut f| { let mut b = [0u8; 26]; std::io::Read::read_exact(&mut f, &mut b).ok()?; Some(b[1..4] == *b"PNG" && matches!(b[25], 4 | 6)) }).unwrap_or(false) }
/// Bóng của chủ thể đã tách có dùng được không: không quá nhỏ hay quá đầy, không thủng, không vụn.
pub fn whole(a: &[u8], w: usize, h: usize) -> Result<(), &'static str> {
    let on: Vec<bool> = a.iter().map(|v| *v > 100).collect();
    let n = on.iter().filter(|x| **x).count();
    if n * 100 < w * h * 3 { return Err("too little is left") }
    if n * 100 > w * h * 80 { return Err("the background is still there") }
    let edge = (0..w).filter(|x| on[*x]).count() + (0..h).filter(|y| on[y * w] ).count() + (0..h).filter(|y| on[y * w + w - 1]).count();
    if edge * 100 > (w + 2 * h) * 12 { return Err("it is cut off by the edge of the photo") }
    // Loang từ một điểm qua các điểm cùng loại, trả về số điểm và có chạm mép không.
    let mut seen = vec![false; w * h];
    let (mut holes, mut parts) = (0, vec![]);
    for s in 0..w * h {
        if seen[s] { continue }
        let (mut q, mut k, mut rim) = (vec![s], 0usize, false);
        seen[s] = true;
        while let Some(i) = q.pop() {
            k += 1;
            let (x, y) = (i % w, i / w);
            if x == 0 || y == 0 || x == w - 1 || y == h - 1 { rim = true }
            for j in [(x > 0).then(|| i - 1), (x + 1 < w).then_some(i + 1), (y > 0).then(|| i - w), (y + 1 < h).then_some(i + w)].into_iter().flatten() { if !seen[j] && on[j] == on[s] { seen[j] = true; q.push(j) } }
        }
        if on[s] { parts.push(k) } else if !rim { holes += k }
    }
    if holes * 1000 > n * 12 { return Err("it has holes") }
    if parts.iter().max().copied().unwrap_or(0) * 100 < n * 92 { return Err("it fell into pieces") }
    Ok(())
}
type Seen = (String, Look, Result<String, String>, String);
/// Cỡ ảnh, các khuôn mặt, và ô ôm chủ thể khi ảnh không có người.
type Look = ([f64; 2], Vec<[f64; 4]>, Option<[f64; 4]>);
/// Chỗ quan trọng nhất của ảnh, theo phần của ảnh.
/// Bề rộng ô ảnh sao cho khuôn mặt to nhất chỉ chiếm chừng bốn phần mười bề cao: mặt chụp cận thì ô hẹp lại, không bị tan mất cằm.
fn roomy_face(s: &Look, w: f64, h: f64) -> f64 {
    let big = s.1.iter().map(|f| f[3] - f[1]).fold(0.0, f64::max);
    if big <= 0.0 { w } else { (s.0[0] * h * 0.42 / big).clamp(w * 0.5, w) }
}
fn heart(s: &Look) -> Option<[f64; 2]> { center(&s.1, s.0).or(s.2.map(|b| [(b[0] + b[2]) / 2.0 / s.0[0], (b[1] + b[3]) / 2.0 / s.0[1]])) }
/// Xem trước một ảnh trong phiên riêng: cỡ, các khuôn mặt, và nếu cần thì chủ thể đã tách, cất ở `to`.
fn study(f: &str, cut: Option<&str>, tone: bool) -> Result<(Look, String, Result<String, String>), String> {
    let mut c = Craft::start()?;
    c.open(f)?;
    let d = c.call("doc.inspect", obj! {})?;
    let size = [d.n("width").unwrap_or(1.0), d.n("height").unwrap_or(1.0)];
    let face = faces(&mut c);
    // Không có người thì hỏi bộ vẽ xem vật chính nằm đâu; ôm gần hết ảnh thì coi như không biết.
    let body = if face.is_empty() && !clear_png(&home().join(f)) { run(&mut c, "select.subject", obj! {}).ok().and_then(|r| four(r.get("bounds"))).map(|b| [b[0], b[1], b[0] + b[2], b[1] + b[3]]).filter(|b| (b[2] - b[0]) * (b[3] - b[1]) < size[0] * size[1] * 0.7) } else { None };
    let _ = run(&mut c, "select.deselect", obj! {});
    let hue = if tone { deep(&c.picture()?) } else { String::new() };
    let Some(to) = cut else { return Ok(((size, face, body), hue, Err(String::new()))) };
    if clear_png(&home().join(f)) { return Ok(((size, face, body), hue, Ok(f.into()))) }
    // Ảnh đã thử và ghi "tách nền được" thì tách thẳng.
    let sure = f.strip_prefix("tu-lieu/").is_some_and(|n| index().is_ok_and(|l| l.iter().any(|e| e.s("tep") == n && e.get("nhan").list().iter().any(|t| t.str() == "tách nền được"))));
    // Bộ vẽ tách theo màu nên người hay mất áo, mất mũ: không bao giờ tách người.
    if !sure && !face.is_empty() { return Ok(((size, face, body), hue, Err("people are never cut out".into()))) }
    let r = (|| -> Result<String, String> {
        // Ảnh quá lớn thì thu lại trước cho nhanh.
        let k = (1800.0 / size[0].max(size[1])).min(1.0);
        let (iw, ih) = ((size[0] * k).round(), (size[1] * k).round());
        if k < 1.0 { run(&mut c, "image.imageSize", obj! { "width" => iw, "height" => ih })?; }
        run(&mut c, "layer.removeBackground", obj! {})?;
        if !sure { whole(&c.alpha()?, iw as usize, ih as usize)?; }
        c.call("doc.save", obj! { "path" => to })?;
        Ok(to.into())
    })();
    Ok(((size, face, body), hue, r))
}

/// Một khối chữ đã tính xong cỡ và chỗ, chưa vẽ.
struct Plan { name: String, text: String, size: f64, lead: f64, at: [f64; 2], r: [f64; 4], ink: String, weight: f64, mid: bool, rich: bool }
/// Mép mực của từng dòng ở cỡ 100, tính từ chân chữ.
fn ink_of(c: &mut Craft, t: &str, weight: f64) -> Result<[f64; 4], String> {
    let r = run(c, "type.create", obj! { "text" => t, "x" => 0.0, "y" => 0.0, "size" => 200.0, "font" => "Segoe UI", "weight" => weight, "color" => "#000000", "align" => "left" })?;
    run(c, "layer.delete", obj! { "layer" => r.get("layer").clone() })?;
    four(r.get("boundsLTRB")).map(|b| b.map(|x| x / 2.0)).ok_or("could not measure the text".into())
}
/// Các cách ngắt dòng, dòng dài gần bằng nhau nhất cho mỗi số dòng.
pub fn breaks(t: &str, most: usize) -> Vec<Vec<String>> {
    if t.contains('\n') { return vec![t.split('\n').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()] }
    let w: Vec<&str> = t.split_whitespace().collect();
    let mut o = vec![vec![w.join(" ")]];
    let len = |a: usize, b: usize| w[a..b].iter().map(|x| x.chars().count() + 1).sum::<usize>();
    let n = w.len();
    let by = |cut: &[usize]| -> Vec<String> { let mut p = 0; cut.iter().chain([&n]).map(|c| { let s = w[p..*c].join(" "); p = *c; s }).collect() };
    // Dòng không được mở đầu bằng dấu ngăn.
    let fair = |c: &usize| !matches!(w[*c], "·" | "-" | "–" | "|" | "&");
    if most > 1 { if let Some(c) = (1..n).filter(fair).min_by_key(|c| len(0, *c).max(len(*c, n))) { o.push(by(&[c])) } }
    if most > 2 && n > 3 { if let Some(c) = (1..n - 1).flat_map(|a| (a + 1..n).map(move |b| [a, b])).filter(|c| c.iter().all(fair)).min_by_key(|c| len(0, c[0]).max(len(c[0], c[1])).max(len(c[1], n))) { o.push(by(&c)) } }
    o
}
/// Giãn dòng theo mực đo được: bắt đầu 1.08, dấu dưới của dòng trên và dấu trên của dòng dưới phải còn hở.
pub fn leading(l: &[[f64; 4]]) -> f64 { l.windows(2).map(|p| (p[0][3] - p[1][1] + 7.0) / 100.0).fold(1.08, f64::max).min(1.6) }
/// Chữ to nhất vừa bề rộng `w`, bề cao `h`, không quá cỡ `top`.
#[allow(clippy::too_many_arguments)]
fn big_text(c: &mut Craft, name: &str, t: &str, weight: f64, w: f64, h: f64, top: f64, most: usize) -> Result<Plan, String> {
    let mut best: Option<Plan> = None;
    for l in breaks(t, most) {
        let m = l.iter().map(|s| ink_of(c, s, weight)).collect::<Result<Vec<_>, _>>()?;
        let lead = leading(&m);
        let wide = m.iter().map(|b| b[2] - b[0].min(0.0)).fold(1.0, f64::max);
        let tall = m[l.len() - 1][3] - m[0][1] + (l.len() - 1) as f64 * lead * 100.0;
        let k = (w / wide).min(h / tall).min(top / 100.0);
        let left = m.iter().map(|b| b[0]).fold(f64::MAX, f64::min);
        if best.as_ref().is_none_or(|b| k * 100.0 > b.size * 1.04) { best = Some(Plan { name: name.into(), text: l.join("\n"), size: k * 100.0, lead, at: [-left * k, -m[0][1] * k], r: [0.0, 0.0, (wide - left.min(0.0)) * k, tall * k], ink: CREAM.into(), weight, mid: false, rich: false }) }
    }
    best.ok_or("nothing to write".into())
}
impl Plan {
    fn high(&self) -> f64 { self.r[3] - self.r[1] }
    fn put_at(mut self, x: f64, y: f64) -> Plan { self.at = [self.at[0] + x, self.at[1] + y]; self.r = [x, y, self.r[2] + x, self.r[3] + y]; self }
    fn center(mut self, x: f64, w: f64) -> Plan { let k = x + w / 2.0 - (self.r[0] + self.r[2]) / 2.0; self.mid = true; self.r[0] += k; self.r[2] += k; self.at[0] = x + w / 2.0; self }
    fn ink(mut self, c: &str) -> Plan { self.ink = c.into(); self }
    fn draw(&self, c: &mut Craft, items: &mut Vec<Item>) -> Result<V, String> {
        let r = run(c, "type.create", obj! { "text" => self.text.as_str(), "name" => self.name.as_str(), "x" => self.at[0], "y" => self.at[1], "size" => self.size, "leading" => self.size * self.lead, "font" => "Segoe UI", "weight" => self.weight, "color" => self.ink.as_str(), "align" => if self.mid { "center" } else { "left" } })?;
        let id = r.get("layer").clone();
        items.push(Item { layer: r.i("layer"), what: clip(&self.text.replace('\n', " "), 24), r: four(r.get("boundsLTRB")).unwrap_or(self.r), ink: Some(color(&self.ink)), rich: self.rich, small: self.size < 60.0 });
        Ok(id)
    }
}

struct Kit<'a> { c: &'a mut Craft, items: &'a mut Vec<Item>, parts: &'a mut Vec<(String, i64, f64)>, w: f64, h: f64, u: f64, m: f64, base: String, second: String, accent: String, style: String }
impl Kit<'_> {
    fn name(&mut self, id: &V, n: &str) { let _ = run(self.c, "layer.setProps", obj! { "layer" => id.clone(), "name" => n }); }
    fn shape(&mut self, n: &str, p: V) -> Result<V, String> { let r = run(self.c, "shape.create", p)?.get("layer").clone(); self.name(&r, n); Ok(r) }
    fn rect(&mut self, n: &str, b: [f64; 4], fill: &str) -> Result<V, String> { self.shape(n, obj! { "kind" => "rect", "rect" => nums(&b), "fill" => fill }) }
    /// Đường khép kín qua các điểm.
    fn poly(&mut self, n: &str, p: &[[f64; 2]], fill: &str) -> Result<V, String> { self.shape(n, obj! { "kind" => "path", "fill" => fill, "path" => obj! { "subpaths" => vec![obj! { "closed" => true, "knots" => p.iter().map(|k| V::Arr(nums(k))).collect::<Vec<V>>() }] } }) }
    /// Ảnh phủ kín một ô; mặt người, nếu có, quyết định chỗ cắt.
    fn cover(&mut self, n: &str, v: &V, f: &str, b: [f64; 4], role: &str, s: &Look) -> Result<V, String> {
        let mut q = obj! { "path" => f, "role" => role, "cover" => nums(&b) };
        for k in ["focus", "zoom", "rotate", "flip"] { if v.has(k) { q.set(k, v.get(k)); } }
        if !v.has("focus") { if let Some(f) = heart(s) { q.set("focus", nums(&f)); } }
        let r = put(self.c, &q, self.parts)?.get("layer").clone();
        self.name(&r, n);
        Ok(r)
    }
    /// Làm mềm mép ảnh: chỉ giữ phần trong ô `b`, viền tan dần trong khoảng `soft`.
    fn melt(&mut self, id: &V, b: [f64; 4], soft: f64) -> Result<(), String> {
        // Ô chọn phải nằm trong khung; cạnh nào ra ngoài khung thì mép đó không tan.
        // Thụt vào gấp đôi độ mềm thì tới mép ảnh đã tan hết, không còn vệt cứng.
        let (far, edge) = (soft * 3.0, soft * 2.0);
        let (x0, y0, x1, y1) = ((b[0] + edge).max(-far), (b[1] + edge).max(-far), (b[0] + b[2] - edge).min(self.w + far), (b[1] + b[3] - edge).min(self.h + far));
        run(self.c, "select.rect", obj! { "x" => x0.round(), "y" => y0.round(), "width" => (x1 - x0).round(), "height" => (y1 - y0).round() })?;
        run(self.c, "select.modify.feather", obj! { "radius" => soft.round(), "applyAtCanvasBounds" => V::Bool(false) })?;
        let r = run(self.c, "layer.layerMask.revealSelection", obj! { "layer" => id.clone() });
        let _ = run(self.c, "select.deselect", obj! {});
        r.map(|_| ())
    }
    /// Hình phụ: tách nền, nhỏ, mờ, mép khung cắt bớt, nằm ngay trên khối chữ ở phía đối diện. Vướng mặt người thì bỏ.
    fn sprig(&mut self, v: &V, f: &str, text: &[Plan], face: &[[f64; 4]]) -> Result<bool, String> {
        let (w, h, short) = (self.w, self.h, self.w.min(self.h));
        let id = put(self.c, &obj! { "path" => f, "role" => "support", "cut" => true, "blur" => 0.0, "width" => short }, self.parts)?.get("layer").clone();
        let d = self.c.call("doc.inspect", obj! {})?;
        let b = d.get("layers").list().iter().find(|l| *l.get("id") == id).and_then(|l| four(l.get("bounds"))).ok_or("the support picture is empty")?;
        let k = (short * 0.62 / b[2].max(1.0)).min(h * 0.25 / b[3].max(1.0));
        let (bw, bh) = (b[2] * k, b[3] * k);
        let low = text.iter().map(|t| t.r[3]).fold(0.0, f64::max);
        let top = text.iter().map(|t| t.r[1]).fold(h, f64::min);
        // Chữ nằm ở nửa phải thì hình phụ sang trái. Khung dọc: ngay trên chữ, hoặc dưới chữ khi chữ ở trên cùng.
        let left = text.iter().map(|t| t.r[0]).fold(w, f64::min) > w * 0.45;
        let y = if w > h * 1.15 { h - bh * 0.42 } else if top < h * 0.4 { (low + h) / 2.0 } else { top - 30.0 * self.u - bh / 2.0 };
        let x = if left { bw / 2.0 - short * 0.1 } else { w - bw / 2.0 + short * 0.1 };
        let at = [x - bw / 2.0, y - bh / 2.0, x + bw / 2.0, y + bh / 2.0];
        let hit = |r: &[f64; 4]| at[0] < r[2] && r[0] < at[2] && at[1] < r[3] && r[1] < at[3];
        if face.iter().any(hit) || text.iter().any(|t| hit(&t.r)) { self.parts.pop(); run(self.c, "layer.delete", obj! { "layer" => id })?; return Ok(false) }
        run(self.c, "edit.transform", obj! { "layer" => id.clone(), "scaleX" => if v.b("flip") != left { -k } else { k } * 100.0, "scaleY" => k * 100.0, "dx" => x - b[0] - b[2] / 2.0, "dy" => y - b[1] - b[3] / 2.0 })?;
        run(self.c, "filter.blur.gaussianBlur", obj! { "layer" => id.clone(), "radius" => short * 0.0055 })?;
        self.name(&id, "Support_Soft");
        Ok(true)
    }
    /// Đặt một ảnh vừa trong ô `b`, chân chạm đáy ô; `side` là -1 sát trái, 1 sát phải, 0 ở giữa. Đo theo phần còn thấy của ảnh.
    fn stand(&mut self, n: &str, f: &str, b: [f64; 4], side: f64, flip: bool) -> Result<(V, [f64; 4]), String> {
        let r = self.c.call("doc.place", obj! { "path" => f, "center" => nums(&[self.w / 2.0, self.h / 2.0]), "scale" => 100.0 })?;
        let id = r.get("layer").clone();
        let d = self.c.call("doc.inspect", obj! {})?;
        let m = d.get("layers").list().iter().find(|l| *l.get("id") == id).and_then(|l| four(l.get("bounds"))).filter(|m| m[2] > 1.0 && m[3] > 1.0).ok_or("the cut picture is empty")?;
        let z = (b[2] / m[2]).min(b[3] / m[3]);
        let (x, y) = (b[0] + b[2] / 2.0 + side * (b[2] - m[2] * z) / 2.0, b[1] + b[3] - m[3] * z / 2.0);
        run(self.c, "edit.transform", obj! { "layer" => id.clone(), "scaleX" => if flip { -z } else { z } * 100.0, "scaleY" => z * 100.0, "dx" => x - m[0] - m[2] / 2.0, "dy" => y - m[1] - m[3] / 2.0 })?;
        self.name(&id, n);
        self.parts.push((n.to_lowercase(), r.i("layer"), z * 100.0));
        Ok((id, [x - m[2] * z / 2.0, y - m[3] * z / 2.0, x + m[2] * z / 2.0, y + m[3] * z / 2.0]))
    }
    /// Cảnh ghép nhiều mảnh, khổ ngang hay dọc: phông, phong cảnh tan mờ, các chủ thể đứng dưới chân, hoa, lụa, hàng logo, chữ.
    fn stage(&mut self, b: &V, seen: &[Seen], o: &mut String) -> Result<(), String> {
        let (w, h, wide, silk) = (self.w, self.h, self.w > self.h * 1.15, b.s("backdrop") == "silk");
        let short = w.min(h);
        let get = |f: &str| file(f);
        let lay = |k: &mut Self, n: &str, f: &str, r: [f64; 4], fill: bool| -> Result<(), String> {
            let q = k.c.call("doc.place", obj! { "path" => f, "center" => nums(&[r[0] + r[2] / 2.0, r[1] + r[3] / 2.0]), "scale" => 100.0 })?;
            let m = four(q.get("boundsLTRB")).ok_or("could not measure the picture")?;
            let (x, y) = (r[2] / (m[2] - m[0]).max(1.0) * 100.0, r[3] / (m[3] - m[1]).max(1.0) * 100.0);
            run(k.c, "edit.transform", obj! { "layer" => q.get("layer").clone(), "scaleX" => if fill { x } else { x.min(y) }, "scaleY" => if fill { y } else { x.min(y) } })?;
            k.name(q.get("layer"), n);
            Ok(())
        };
        let logos: Vec<(String, String)> = b.get("logos").list().iter().take(3).map(|l| Ok((get(l.s("path"))?, l.s("name").to_string()))).collect::<Result<_, String>>()?;
        // 1. Phông
        if silk { let f = get("tu-lieu/phong-nen-lua-do-tia-nang.jpg")?; lay(self, "BG_Base", &f, [0.0, 0.0, w, h], true)?; }
        else {
            let stops = vec![V::Arr(vec![V::from(0.0), V::from(self.second.as_str())]), V::Arr(vec![V::from(1.0), V::from(shade(&self.base, 0.8).as_str())])];
            let r = run(self.c, "layer.newFillLayer.gradient", obj! { "style" => "radial", "stops" => stops, "scale" => 140.0 })?.get("layer").clone();
            self.name(&r, "BG_Base");
        }
        if b.b("emblems") && silk {
            let s = short * 0.12;
            let f = get("tu-lieu/bua-liem-vang.png")?;
            lay(self, "Emblem_Left", &f, [w * 0.022, h * 0.035, s, s], false)?;
            self.shape("Emblem_Star", obj! { "kind" => "star", "rect" => nums(&[w * 0.978 - s, h * 0.035, s, s * 0.95]), "sides" => 5, "starRatio" => 0.382, "fill" => "#ffde00" })?;
        }
        let band = if silk { w * 0.1533 * if wide { 1.0 } else { 1.15 } } else { 0.0 };
        let of = |a: &str| -> Vec<(&V, &Seen)> { b.get("pieces").list().iter().zip(seen).filter(|p| p.0.s("as") == a).collect() };
        // Có hoa thì chủ thể đứng cao lên một chút cho hoa không che.
        let bloom = if of("flowers").is_empty() { 0.0 } else { short * if wide { 0.17 } else { 0.13 } };
        let ground = h - band * 0.42;
        let floor = ground - bloom * if wide { 0.22 } else { 0.5 };
        // Tính chỗ cho chữ trước, hình chia phần còn lại. Có chủ thể hai bên thì chữ canh giữa; một mảnh bên phải thì nơi và ngày nằm trái.
        let top = if logos.is_empty() { h * 0.1 } else { h * 0.03 + short * 0.18 };
        let (title, blue, line) = if silk { ("#c40d16", "#1b2c86", "#ffffff") } else { (self.accent.as_str(), CREAM, "") };
        let (title, line) = (title.to_string(), line.to_string());
        let head = b.s("headline").to_string();
        let n = b.get("pieces").list().iter().filter(|p| ["people", "object", "landmark"].contains(&p.s("as"))).count();
        let both = n != 1;
        let long = head.split_whitespace().count();
        let text = breaks(&head, if long > 12 { 3 } else { 2 }).pop().unwrap_or_default().join("\n");
        // Bề cao câu chính theo số dòng, để chữ gọn lại khi ngắn và còn chỗ cho hình.
        let rows_of = text.lines().count();
        let high = (rows_of as f64 * if wide { if rows_of > 2 { 0.053 } else { 0.066 } } else { 0.05 } + 0.02) * h;
        let (tb, hb) = if wide { ([w * 0.25, top, w * 0.5, h * 0.15], [w * 0.15, top + h * 0.165, w * 0.7, high]) } else { ([w * 0.12, top, w * 0.76, h * 0.1], [w * 0.09, top + h * 0.113, w * 0.82, high]) };
        let mut rows: Vec<(String, String, [f64; 4], String, f64, &str)> = vec![("Text_Title".into(), titled(b.s("title")), tb, title, 0.0055, "Great Vibes"), ("Text_Headline".into(), text, hb, blue.into(), 0.0055, "Bahnschrift")];
        let mut y = hb[1] + hb[3] + short * 0.02;
        let small = short * 0.036;
        let mut facts: Vec<(String, String)> = vec![];
        if !b.s("sub").is_empty() { facts.push(("Text_Subhead".into(), b.s("sub").replace('\n', " "))) }
        facts.extend(lines_of(b.get("info")).into_iter().enumerate().map(|(i, t)| (format!("Text_Metadata_{i}"), t)));
        for (n, t) in facts {
            // Dòng dài thì ngắt làm hai cho chữ còn đọc được từ xa.
            let two = t.chars().count() > if wide { 58 } else { 40 };
            let t = if two { breaks(&t, 2).pop().unwrap_or_default().join("\n") } else { t };
            let z = if two { small * 2.5 } else { small };
            rows.push((n, t, [hb[0], y, hb[2], z], blue.into(), 0.003, "Segoe UI")); y += z + small * 0.35;
        }
        if !b.s("place").is_empty() { rows.push(("Text_Place".into(), b.s("place").into(), if both || !wide { [w * 0.3, y, w * 0.4, small] } else { [w * 0.06, h * 0.635, w * 0.3, small] }, blue.into(), 0.0025, "Segoe UI")); if both || !wide { y += small } }
        let end = y;
        // 2. Phong cảnh: một khoảng bầu dục tan mềm vào phông.
        for (_, s) in of("scene") {
            let r = if wide { { let t = end - h * 0.07; [w * 0.2, t, w * 0.66, h * 0.96 - t] } } else { let t = end - h * 0.06; [-w * 0.1, t, w * 1.2, h * 0.93 - t] };
            let id = self.cover("Scene", &obj! {}, &s.0, r, "panel", &s.1)?;
            let soft = short * 0.06;
            run(self.c, "select.rect", obj! { "x" => (r[0] + soft * 1.6).round(), "y" => (r[1] + soft * 1.6).round(), "width" => (r[2] - soft * 3.2).round(), "height" => (r[3] - soft * 3.2).round(), "ellipse" => V::Bool(true) })?;
            run(self.c, "select.modify.feather", obj! { "radius" => soft.round(), "applyAtCanvasBounds" => V::Bool(false) })?;
            run(self.c, "layer.layerMask.revealSelection", obj! { "layer" => id })?;
            let _ = run(self.c, "select.deselect", obj! {});
        }
        // 3. Chủ thể. Một mảnh đứng phải; nhiều mảnh thì người bên trái, công trình ngoài cùng bên phải, còn lại chia đều ở giữa.
        let mut who = of("people"); who.extend(of("object")); who.extend(of("landmark"));
        let n = who.len();
        // Khổ ngang: hai bên dòng nơi và ngày còn trống, hình được nhô lên một chút.
        // Dưới câu chính chỉ còn dòng ngày ở giữa thì hình hai bên được lên cao tới sát câu chính, bù lại ô hẹp hơn.
        let flank = wide && n == 2 && b.s("sub").is_empty() && lines_of(b.get("info")).is_empty();
        let free = if flank { hb[1] + hb[3] + small * 0.3 } else if wide { end - small * if both { -0.3 } else { 1.0 } } else { end + short * 0.01 };
        for (i, (v, s)) in who.iter().enumerate() {
            let kind = v.s("as");
            // Bề rộng ô: chia theo số mảnh, công trình cao nên cần ít bề ngang.
            let (r, side) = match (n, i) {
                (1, _) => (if kind == "landmark" { [w * 0.74, h * 0.2, w * 0.24, floor - h * 0.2] } else if wide { [w * 0.42, free, w * 0.58, floor - free] } else { [0.0, free, w, floor - free] }, 1.0),
                (_, 0) => ([0.0, free, w * if flank { 0.29 } else if n > 2 { 0.38 } else if wide { 0.42 } else { 0.64 }, 0.0], -1.0),
                (_, i) if i + 1 == n => (if kind == "landmark" { [w * 0.78, if wide { h * 0.2 } else { free }, w * 0.21, 0.0] } else if flank { [w * 0.71, free, w * 0.29, 0.0] } else { [w * if wide || n > 2 { 0.6 } else { 0.46 }, free, w * if wide || n > 2 { 0.4 } else { 0.54 }, 0.0] }, 1.0),
                (n, i) => { let c = 0.36 / (n - 2) as f64; ([w * (0.38 + c * (i - 1) as f64), free.max(h * 0.6), w * c, 0.0], 0.0) }
            };
            // Đồ vật (máy bay, tàu) nhấc khỏi mặt đất khi đứng cạnh thứ khác.
            let r = [r[0], r[1], r[2], floor - r[1] - if kind == "object" && n > 1 { h * 0.07 } else { 0.0 }];
            let name = format!("{}_{i}", match kind { "people" => "People", "landmark" => "Landmark", _ => "Object" });
            match &s.2 {
                Ok(f) => { let (id, at) = self.stand(&name, f, r, side, v.b("flip"))?;
                    // Người tách ra hay dính mảng đất dưới chân: cho hai bên và chân tan dần.
                    if kind == "people" { let e = short * 0.03; let up = short; self.melt(&id, [if at[0] < 2.0 { -up } else { at[0] - e }, at[1] - up, if at[2] > w - 2.0 { w + up } else { at[2] + e } - if at[0] < 2.0 { -up } else { at[0] - e }, at[3] - at[1] + up + e * 0.5], e)?; }
                }
                Err(e) => {
                    // Không tách sạch được thì để nguyên ảnh thật, mép tan vào phông.
                    *o += &format!("Piece {} was not cut out ({e}); it is blended in with soft edges instead. This is fine, do not retry.\n", v.s("path"));
                    let id = self.cover(&name, v, &s.0, r, "panel", &s.1)?;
                    let far = short;
                    self.melt(&id, [if side < 0.0 { -far } else { r[0] }, r[1], r[2] + if side == 0.0 { 0.0 } else { far }, r[3] + far], short * 0.045)?;
                }
            }
        }
        // 4. Hoa trải dưới chân, thấp dần vào giữa, nằm sau lụa.
        for (v, s) in of("flowers") {
            let Ok(f) = &s.2 else { *o += "The flowers could not be cut out and were left out: use a transparent PNG from the library.\n"; continue };
            let row = s.1.0[0] > s.1.0[1] * 2.2;
            let tall = bloom * if row { 1.0 } else { 1.2 };
            if row { self.stand("Flowers", f, [w * if wide { 0.2 } else { 0.0 }, ground - tall, w * if wide { 0.6 } else { 1.0 }, tall * 1.15], 0.0, v.b("flip"))?; }
            else { let c = if wide { 7 } else { 5 }; for i in 0..c { let t = i as f64 / (c - 1) as f64; let z = tall * (0.78 + 0.22 * ((i * 5 % 3) as f64 / 2.0)); let x = w * if wide { 0.24 + 0.52 * t } else { 0.06 + 0.88 * t }; self.stand("Flowers", f, [x - z / 2.0, ground - z * 0.86, z, z], 0.0, i % 2 == 1)?; } }
        }
        if silk { let f = get("tu-lieu/phong-lua-do-vat-day.png")?; lay(self, "Silk", &f, [0.0, h - band, w, band], true)?; }
        // 5. Hàng logo
        let c = logos.len() as f64;
        let most = logos.iter().map(|l| l.1.chars().count()).max().unwrap_or(1).max(1) as f64;
        let step = if wide { 0.2 } else { (0.62 / c.max(1.0)).min(0.3) };
        for (i, (f, name)) in logos.iter().enumerate() {
            let x = w * (0.5 + (i as f64 - (c - 1.0) / 2.0) * step);
            let s = short * 0.13;
            lay(self, "Brand_Logo", f, [x - s * 0.7, h * 0.03, s * 1.4, s], false)?;
            if !name.is_empty() { let r = fit(self.c, false, &obj! { "text" => name.as_str(), "box" => nums(&[x - w * step * 0.46, h * 0.03 + s + short * 0.012, w * step * 0.92, short * 0.026 * if name.chars().count() as f64 > most * 0.99 { 1.0 } else { (w * step * 0.92 / (most * short * 0.0185)).min(1.0) }]), "color" => if silk { "#7a0a10" } else { CREAM }, "weight" => 800 }, self.items)?; self.name(r.get("layer"), &format!("Text_Unit_{i}")); }
        }
        for (n, t, r, ink, edge, font) in rows {
            if t.trim().is_empty() { continue }
            let script = font == "Great Vibes";
            let q = fit(self.c, false, &obj! { "text" => t, "box" => nums(&r), "color" => ink, "weight" => if script { 400.0 } else if font == "Segoe UI" { 700.0 } else { 900.0 }, "font" => font, "thick" => script, "italic" => V::Bool(n == "Text_Place") }, self.items)?;
            let id = q.get("layer").clone();
            self.name(&id, &n);
            if !line.is_empty() { run(self.c, "layer.layerStyle.stroke", obj! { "layer" => id.clone(), "size" => (short * edge).round().max(2.0), "color" => line.as_str(), "position" => "outside" })?; }
            // Khối nổi dưới chữ uốn.
            if script { run(self.c, "layer.layerStyle.dropShadow", obj! { "layer" => id, "color" => if silk { "#3a2f8f" } else { "#000000" }, "opacity" => 85.0, "distance" => (short * 0.013).round(), "size" => 1.0, "spread" => 60.0, "angle" => 120.0 })?; }
        }
        Ok(())
    }
    fn duotone(&mut self) -> Result<(), String> {
        if self.style != "duotone" { return Ok(()) }
        let stop = |a: f64, c: &str| V::Arr(vec![V::from(a), V::from(c)]);
        run(self.c, "layer.newAdjustmentLayer.gradientMap", obj! { "stops" => vec![stop(0.0, &shade(&self.base, 0.45)), stop(0.45, &self.second), stop(1.0, "#ffedc2")], "name" => "Duotone" }).map(|_| ())
    }
    /// Lớp phủ cho chữ rõ: tan dần từ phía có chữ. Đậm lên tới khi mọi khối chữ đủ tương phản.
    fn overlay(&mut self, angle: f64, solid: f64, gone: f64, start: f64, plans: &[Plan]) -> Result<(), String> {
        let stop = |a: f64, v: V| V::Arr(vec![V::from(a), v]);
        let r = run(self.c, "layer.newFillLayer.gradient", obj! { "angle" => angle, "stops" => vec![stop(0.0, V::from(&self.base)), stop(1.0, V::from(&self.base))], "transparency" => vec![stop(0.0, V::from(100.0)), stop(solid, V::from(100.0)), stop(gone, V::from(0.0)), stop(1.0, V::from(0.0))] })?.get("layer").clone();
        self.name(&r, "Readability_Overlay");
        let mut k = start;
        loop {
            run(self.c, "layer.setProps", obj! { "layer" => r.clone(), "opacity" => k })?;
            if k >= 1.0 { return Ok(()) }
            let p = self.c.picture()?;
            if plans.iter().all(|t| worst(&p, t.r, color(&t.ink)) >= if t.size < 60.0 * self.u { 5.0 } else { 3.6 }) { return Ok(()) }
            k = if k < 0.8 { 0.8 } else { 1.0 };
        }
    }
    fn write(&mut self, plans: &[Plan]) -> Result<(), String> {
        for p in plans {
            let id = p.draw(self.c, self.items)?;
            if p.rich {
                let stop = |a: f64, c: &str| V::Arr(vec![V::from(a), V::from(c)]);
                run(self.c, "layer.layerStyle.gradientOverlay", obj! { "layer" => id.clone(), "stops" => vec![stop(0.0, "#eab543"), stop(0.55, "#ffe08a"), stop(1.0, "#fff6cf")], "angle" => 90.0 })?;
                run(self.c, "layer.layerStyle.dropShadow", obj! { "layer" => id, "color" => shade(&self.base, 0.3).as_str(), "opacity" => 60.0, "distance" => (5.0 * self.u).round(), "size" => (10.0 * self.u).round(), "angle" => 120.0 })?;
            }
        }
        Ok(())
    }
    /// Logo ở góc trên, trong lề; góc nào vướng mặt người hay chữ thì sang góc kia.
    fn logo(&mut self, b: &V) -> Result<(), String> {
        let all = b.get("logos").list();
        if all.is_empty() { return Ok(()) }
        let face = faces(self.c);
        for l in all.iter().take(3) { self.one_logo(l.s("path"), &face)?; }
        Ok(())
    }
    fn one_logo(&mut self, f: &str, face: &[[f64; 4]]) -> Result<(), String> {
        let f = file(f)?;
        let r = self.c.call("doc.place", obj! { "path" => f, "center" => nums(&[self.w / 2.0, self.h / 2.0]), "scale" => 100.0 })?;
        let id = r.get("layer").clone();
        let d = self.c.call("doc.inspect", obj! {})?;
        let b = d.get("layers").list().iter().find(|l| *l.get("id") == id).and_then(|l| four(l.get("bounds"))).ok_or("the logo is empty")?;
        let k = (128.0 * self.u / b[2].max(1.0)).min(150.0 * self.u / b[3].max(1.0));
        let (w, h) = (b[2] * k, b[3] * k);
        let (right, m) = (self.w - self.m - w, self.m);
        // Ảnh có người thì ưu tiên chỗ ảnh tan vào nền, ngay trên tiêu đề, để không đè lên mũ áo.
        let mut spots = vec![[m, m], [right, m], [right, self.h - m - h]];
        if let Some(t) = self.items.iter().find(|i| i.ink.is_some()) { spots.insert(if face.is_empty() || self.w > self.h { 2 } else { 0 }, [right, (t.r[1] - h - 14.0 * self.u).max(m)]) }
        // Logo sau đứng cạnh logo trước.
        if let Some(l) = self.items.iter().rev().find(|i| i.what == "logo") { spots.insert(0, if l.r[0] < self.w / 2.0 { [l.r[2] + 26.0 * self.u, l.r[1]] } else { [l.r[0] - w - 26.0 * self.u, l.r[1]] }) }
        // Chỗ đầu tiên không vướng gì; chỗ nào cũng vướng thì lấy chỗ vướng ít nhất.
        let hit = |p: &[f64; 2]| -> f64 { face.iter().map(|f| (f, 1.0)).chain(self.items.iter().map(|i| (&i.r, 50.0))).map(|(f, k)| (f[2].min(p[0] + w) - f[0].max(p[0])).max(0.0) * (f[3].min(p[1] + h) - f[1].max(p[1])).max(0.0) * k).sum() };
        let p = *spots.iter().min_by(|a, b| hit(a).total_cmp(&hit(b))).unwrap();
        let at = [p[0], p[1], p[0] + w, p[1] + h];
        run(self.c, "edit.transform", obj! { "layer" => id.clone(), "scaleX" => k * 100.0, "scaleY" => k * 100.0, "dx" => (at[0] + at[2]) / 2.0 - b[0] - b[2] / 2.0, "dy" => (at[1] + at[3]) / 2.0 - b[1] - b[3] / 2.0 })?;
        self.name(&id, "Brand_Logo");
        self.items.push(Item { layer: r.i("layer"), what: "logo".into(), r: at, ink: None, rich: false, small: false });
        Ok(())
    }
    /// Lớp cuối: nâng tương phản rất nhẹ và một chút hạt, để các ảnh khác nguồn hoà vào nhau.
    fn finish(&mut self) -> Result<(), String> {
        let p = |a: f64, b: f64| V::Arr(nums(&[a, b]));
        run(self.c, "layer.newAdjustmentLayer.curves", obj! { "points" => vec![p(0.0, 0.0), p(64.0, 60.0), p(192.0, 197.0), p(255.0, 255.0)], "name" => "Color_Grade_Finish" })?;
        run(self.c, "layer.newFilterLayer.noise.addNoise", obj! { "amount" => 1.4, "distribution" => "gaussian", "monochromatic" => V::Bool(true), "seed" => 7.0 }).map(|_| ())
    }
    /// Tiêu đề, dòng phụ, thông tin, lời gọi xếp thành cột trong ô `b`; `up` là dồn xuống đáy ô.
    fn column(&mut self, v: &V, b: [f64; 4], up: bool, mid: bool, top: f64, info: bool) -> Result<Vec<Plan>, String> {
        let (u, gap) = (self.u, 24.0 * self.u);
        let mut rest = vec![];
        if !v.s("sub").trim().is_empty() { rest.push(big_text(self.c, "Text_Subhead", v.s("sub"), 700.0, b[2], 100.0 * u, 42.0 * u, 2)?.ink(&self.accent)) }
        if info { for (i, t) in lines_of(v.get("info")).iter().enumerate() { rest.push(big_text(self.c, &format!("Text_Metadata_{i}"), t, 600.0, b[2], 80.0 * u, 31.0 * u, 2)?) } }
        if !v.s("cta").trim().is_empty() { rest.push(big_text(self.c, "Text_CTA", v.s("cta"), 800.0, b[2] - 48.0 * u, 60.0 * u, 34.0 * u, 1)?.ink(&shade(&self.base, 0.7))) }
        let under: f64 = rest.iter().map(|p| p.high() + gap + if p.name == "Text_CTA" { 44.0 * u } else { 0.0 }).sum();
        let mut head = big_text(self.c, "Text_Headline", v.s("headline"), 900.0, b[2], (b[3] - under - 34.0 * u).max(60.0 * u), top, 3)?;
        if self.style == "gold" { head.ink = "#ffe08a".into(); head.rich = true }
        let all = head.high() + under;
        let mut y = if up { b[1] + b[3] - all } else { b[1] + 34.0 * u };
        let mut o = vec![];
        for p in std::iter::once(head).chain(rest) {
            let (h, cta) = (p.high(), p.name == "Text_CTA");
            if cta { y += 22.0 * u }
            let p = p.put_at(b[0] + if cta && !mid { 24.0 * u } else { 0.0 }, y);
            o.push(if mid { p.center(b[0], b[2]) } else { p });
            y += h + gap + if cta { 22.0 * u } else { 0.0 };
        }
        Ok(o)
    }
    /// Vạch nhấn trên tiêu đề và nền của lời gọi.
    fn accents(&mut self, o: &[Plan]) -> Result<(), String> {
        let (u, a) = (self.u, self.accent.clone());
        let r = o[0].r;
        let x = if o[0].mid { (r[0] + r[2]) / 2.0 - 60.0 * u } else { r[0] };
        self.rect("Accent_Bar", [x, r[1] - 32.0 * u, 120.0 * u, 7.0 * u], &a)?;
        if let Some(p) = o.iter().find(|p| p.name == "Text_CTA") { let r = p.r; self.rect("CTA_Plate", [r[0] - 24.0 * u, r[1] - 18.0 * u, r[2] - r[0] + 48.0 * u, r[3] - r[1] + 36.0 * u], &a)?; }
        Ok(())
    }
}
/// Bề cao của vật khi rộng gần đầy khung dọc.
fn s_fit(s: &Look, wide: bool, w: f64, h: f64, m: f64) -> f64 { let b = s.2.unwrap_or([0.0, 0.0, s.0[0], s.0[1]]); if wide { h } else { (b[3] - b[1]) * ((w - m * 0.8) / (b[2] - b[0]).max(1.0)).min(1.6) } }
/// Chữ uốn viết hoa toàn bộ thì không đọc được: chỉ viết hoa đầu mỗi từ.
pub fn titled(t: &str) -> String { t.split_whitespace().map(|w| { let mut c = w.chars(); c.next().map(|a| a.to_uppercase().chain(c.flat_map(|x| x.to_lowercase())).collect::<String>()).unwrap_or_default() }).collect::<Vec<_>>().join(" ") }
/// Màu nền lấy từ phần dưới của ảnh, làm trầm lại cho chữ sáng đọc được.
pub fn deep(p: &Pic) -> String {
    let (mut s, mut n) = ([0f64; 3], 0.0);
    for y in (p.h * 45 / 100..p.h * 75 / 100).step_by(6) { for x in (0..p.w).step_by(6) { let v = p.px[(y * p.w + x) as usize]; for i in 0..3 { s[i] += (v >> (16 - i * 8) & 255) as f64 } n += 1.0 } }
    let c = s.map(|v| v / n);
    let (hi, lo) = (c.iter().cloned().fold(0.0, f64::max), c.iter().cloned().fold(255.0, f64::min));
    if hi - lo < 14.0 { return "#0f2438".into() }
    let c = c.map(|v| (12.0 + (v - lo) / (hi - lo) * 74.0) as u32);
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}
/// Màu đậm hơn `k` lần, hoặc sáng hơn khi `k` lớn hơn 1.
fn shade(c: &str, k: f64) -> String { let v = color(c); let f = |i: u32| ((v >> i & 255) as f64 * k).min(255.0) as u32; format!("#{:02x}{:02x}{:02x}", f(16), f(8), f(0)) }
fn file(p: &str) -> Result<String, String> {
    let f = inside(p);
    let look = |e: &V| ["không dán", "chỉ xem"].iter().any(|k| e.s("mo_ta").to_lowercase().contains(k));
    if let Some(n) = f.strip_prefix("tu-lieu/") { if index().is_ok_and(|l| l.iter().any(|e| e.s("tep") == n && look(e))) {
        let free: Vec<&str> = index()?.iter().filter(|e| e.i("w") >= 900 && !look(e) && e.s("tep").starts_with("anh-that")).map(|e| e.s("tep")).collect();
        return Err(format!("`{f}` is a press photo, for looking only: it carries the paper's mark and rights. Use the user's own photo, or one of these from tu-lieu/: {}", free.join(", ")));
    } }
    if let Some(n) = f.strip_prefix("tu-lieu/") { big(n); }
    if home().join(&f).is_file() { Ok(f) } else { Err(format!("no picture `{f}`: take the exact path from `library`; if it is right, the network failed, send it again")) }
}
/// Giữa các khuôn mặt đáng kể, tính theo phần của ảnh.
pub fn center(l: &[[f64; 4]], s: [f64; 2]) -> Option<[f64; 2]> {
    let most = l.iter().map(|b| b[3] - b[1]).fold(0.0, f64::max);
    let l: Vec<_> = l.iter().filter(|b| b[3] - b[1] > most * 0.5).collect();
    let mid = |i: usize| (l.iter().map(|b| b[i]).fold(f64::MAX, f64::min) + l.iter().map(|b| b[i + 2]).fold(0.0, f64::max)) / 2.0 / s[i];
    (!l.is_empty()).then(|| [mid(0), mid(1)])
}

pub fn build(c: &mut Craft, name: &str, b: &V, items: &mut Vec<Item>, parts: &mut Vec<(String, i64, f64)>, o: &mut String) -> Result<V, String> {
    let mut form = b.s("form").to_string();
    // Lấy và xem trước mọi ảnh cùng một lúc, rồi mới xoá, vẽ.
    let mut l: Vec<(&V, bool)> = vec![];
    if form == "stage" { l.extend(b.get("pieces").list().iter().map(|v| (v, v.s("as") != "scene"))) }
    else if b.get("main").has("path") { l.push((b.get("main"), form == "cutout")) }
    if form == "collage" { l.extend(b.get("support").list().iter().map(|v| (v, false))) }
    else if matches!(form.as_str(), "photo" | "cutout") { l.extend(b.get("support").list().iter().take(1).map(|v| (v, false))) }
    for n in lines_of(b.get("notes")) { *o += &format!("Note: {n}.\n") }
    let mut hue = lines_of(b.get("colors"));
    let tone = hue.is_empty();
    let _ = fs::create_dir_all(room(name));
    
    let seen: Vec<Seen> = thread::scope(|s| l.iter().enumerate().map(|(i, (v, cut))| { let to = format!("du-an/{name}/chu-the-{i}.png"); s.spawn(move || { let f = file(v.s("path"))?; let (z, tint, r) = study(&f, cut.then_some(to.as_str()), tone)?; Ok((f, z, r, tint)) }) }).collect::<Vec<_>>().into_iter().map(|t| t.join().unwrap_or(Err("could not read a picture".into()))).collect::<Result<_, String>>())?;
    if form == "cutout" { if let Err(e) = &seen[0].2 { form = "photo".into(); *o += &format!("Form cutout was not possible ({e}); built as form photo instead. This is fine, do not retry.\n") } }
    let doc = c.call("doc.inspect", obj! {})?;
    let (w, h) = (doc.n("width").unwrap_or(1.0), doc.n("height").unwrap_or(1.0));
    let old: Vec<V> = doc.get("layers").list().iter().filter(|l| l.s("name") != "Background").map(|l| l.get("id").clone()).collect();
    for id in old { let _ = run(c, "layer.delete", obj! { "layer" => id }); }
    items.clear();
    if tone { let d = seen.first().map_or("#14213d".to_string(), |s| s.3.clone()); hue = vec![d.clone(), shade(&d, 1.9), "#ffd24a".into()] }
    let u = w.min(h) / 1080.0;
    let mut k = Kit { c, items, parts, w, h, u, m: (80.0 * u).round(), base: hue[0].clone(), second: hue[1].clone(), accent: hue[2].clone(), style: b.s("style").into() };
    let (m, wide) = (k.m, w > h * 1.15);
    let main = seen.first();
    let base = k.base.clone();
    if form == "stage" { return k.stage(b, &seen, o).map(|_| obj! {}) }
    let plans = match form.as_str() {
        "photo" => {
            let (f, s, ..) = main.unwrap();
            let fill = (w / s.0[0]).max(h / s.0[1]);
            // Ảnh đủ lớn thì tràn cả khung, phủ nhẹ; ảnh nhỏ thì chỉ chiếm một phần rồi tan vào màu nền.
            // Vật chính rộng quá khung khi phóng đầy thì cũng dùng cách sau, để không bị cắt.
            let full = fill <= 1.35 && s.2.is_none_or(|b| (b[2] - b[0]) * fill < w * 0.86);
            let look = b.at("main.focus").list().iter().filter_map(V::num).collect::<Vec<_>>();
            let at = if look.len() == 2 { [look[0], look[1]] } else { heart(s).unwrap_or([0.5, 0.4]) };
            let z = b.s("zone");
            let zone = if wide { if z == "right" || z != "left" && at[0] < 0.42 { "right" } else { "left" } } else if z == "top" || z != "bottom" && at[1] > 0.66 { "top" } else { "bottom" };
            let part = if wide { 0.66 } else { 0.77 };
            let area = match (full, zone) { (true, _) => [0.0, 0.0, w, h], (_, "left") => [w * (1.0 - part), 0.0, w * part, h], (_, "right") => [0.0, 0.0, w * part, h], (_, "top") => [0.0, h * (1.0 - part), w, h * part], _ => [0.0, 0.0, w, h * part] };
            // Ảnh tràn khung thì chủ thể vẫn phải nằm ở phần không có chữ.
            k.rect("BG_Color", [0.0, 0.0, w, h], &base)?;
            let mut v = b.get("main").clone();
            if full {
                let (iw, ih) = (s.0[0] * fill, s.0[1] * fill);
                let shift = |at: f64, all: f64, box_: f64, to: f64| ((at * all - to * box_ + box_ / 2.0) / all).clamp(0.0, 1.0);
                let to = match zone { "left" => [0.68, 0.45], "right" => [0.32, 0.45], "top" => [0.5, 0.66], _ => [0.5, 0.36] };
                v.set("focus", nums(&[shift(at[0], iw, w, to[0]), shift(at[1], ih, h, to[1])]));
            }
            k.cover("BG_Base", &v, f, area, "main", s)?;
            k.duotone()?;
            let logo = 150.0 * u + 30.0 * u;
            let area = match zone { "left" => [m, m + logo, w * 0.4, h - m * 2.0 - logo], "right" => [w * 0.6 - m, m + logo, w * 0.4, h - m * 2.0 - logo], "top" => [m, m + logo, w - m * 2.0, h * 0.26], _ => [m, h * 0.66, w - m * 2.0, h * 0.34 - m] };
            let p = k.column(b, area, zone != "top", false, 170.0 * u, true)?;
            let (angle, solid, gone) = match zone { "left" => (0.0, 0.34, 0.68), "right" => (180.0, 0.34, 0.68), "top" => (270.0, 0.3, 0.6), _ => (90.0, 0.26, 0.56) };
            k.overlay(angle, solid, gone, if full { 0.6 } else { 1.0 }, &p)?;
            k.accents(&p)?;
            p
        }
        "cutout" => {
            let (stops, dark) = (|a: &str, z: &str| vec![V::Arr(vec![V::from(0.0), V::from(a)]), V::Arr(vec![V::from(1.0), V::from(z)])], shade(&base, 0.7));
            let r = run(k.c, "layer.newFillLayer.gradient", obj! { "style" => "radial", "stops" => stops(&k.second.clone(), &dark), "scale" => 130.0 })?.get("layer").clone();
            k.name(&r, "BG_Base");
            let logo = m + 175.0 * u;
            // Tiêu đề nằm sau, chủ thể đè lên phần dưới của nó tối đa một phần tư chiều cao chữ.
            let (tw, ty) = (if wide { w * 0.62 } else { w - m * 2.0 }, if wide { h * 0.2 } else { logo });
            let head = big_text(k.c, "Text_Headline", b.s("headline"), 900.0, tw, h * 0.32, 230.0 * u, 3)?.put_at(m, ty);
            let flat_z = s_fit(&seen[0].1, wide, w, h, m);
            // Vật dẹt thì chỗ thừa chia ra trên và dưới, không dồn hết xuống chân.
            let drop = if wide { 0.0 } else { ((h - m - h * 0.17 - head.r[3]) - flat_z).max(0.0) * 0.4 };
            let head = { let mut p = head; p.at[1] += drop; p.r[1] += drop; p.r[3] += drop; p };
            let mut head = if wide { head } else { head.center(m, w - m * 2.0) };
            if k.style == "gold" { head.ink = "#ffe08a".into(); head.rich = true }
            let low = head.r[3];
            k.write(std::slice::from_ref(&head))?;
            let mut v = b.clone();
            v.set("headline", " ");
            let foot = h * if wide { 0.2 } else { 0.17 };
            let cut = seen[0].2.clone().unwrap_or_default();
            let r = k.c.call("doc.place", obj! { "path" => cut, "center" => nums(&[w / 2.0, h / 2.0]), "scale" => 100.0 })?;
            let id = r.get("layer").clone();
            let d = k.c.call("doc.inspect", obj! {})?;
            let bb = d.get("layers").list().iter().find(|l| *l.get("id") == id).and_then(|l| four(l.get("bounds"))).ok_or("the cut picture is empty")?;
            let lap = head.size * 0.22;
            let room = if wide { [w * 0.42, h * 0.2, w * 0.58 - m * 0.5, h * 0.72] } else { [m * 0.4, low - lap, w - m * 0.8, h - m - foot - low + lap] };
            let turn = b.at("main.rotate").num().unwrap_or(0.0);
            let z = (room[2] / bb[2]).min(room[3] / bb[3]).min(1.6);
            // Rộng mà dẹt thì dồn sát lên chữ, đừng để hở giữa.
            let cy = if wide { room[1] + room[3] / 2.0 } else { room[1] + bb[3] * z / 2.0 + ((room[3] - bb[3] * z) * 0.12).max(0.0) };
            run(k.c, "edit.transform", obj! { "layer" => id.clone(), "scaleX" => if b.get("main").b("flip") { -z } else { z } * 100.0, "scaleY" => z * 100.0, "rotate" => turn, "dx" => room[0] + room[2] / 2.0 - bb[0] - bb[2] / 2.0, "dy" => cy - bb[1] - bb[3] / 2.0 })?;
            k.name(&id, "Main_Subject");
            run(k.c, "layer.layerStyle.dropShadow", obj! { "layer" => id, "color" => shade(&base, 0.25).as_str(), "opacity" => 45.0, "distance" => (22.0 * u).round(), "size" => (46.0 * u).round(), "angle" => 100.0 })?;
            k.parts.push(("main".into(), r.i("layer"), z * 100.0));
            // Phần chữ còn lại ở chân.
            let mut y = h - m;
            let mut rest = vec![];
            let mut t: Vec<(String, String, f64, f64, String)> = vec![];
            if !b.s("sub").is_empty() { t.push(("Text_Subhead".into(), b.s("sub").into(), 700.0, 44.0, k.accent.clone())) }
            for (i, s) in lines_of(b.get("info")).into_iter().enumerate() { t.push((format!("Text_Metadata_{i}"), s, 600.0, 31.0, CREAM.into())) }
            for (n, s, we, size, ink) in t.into_iter().rev() { let p = big_text(k.c, &n, &s, we, if wide { w * 0.36 } else { w - m * 2.0 }, 100.0 * u, size * u, 2)?.ink(&ink); y -= p.high(); let p = p.put_at(m, y); y -= 22.0 * u; rest.push(if wide { p } else { p.center(m, w - m * 2.0) }) }
            rest
        }
        "info" | "words" => {
            let info = form == "info";
            let r = run(k.c, "layer.newFillLayer.gradient", obj! { "angle" => 90.0, "stops" => vec![V::Arr(vec![V::from(0.0), V::from(shade(&base, 0.75).as_str())]), V::Arr(vec![V::from(1.0), V::from(&base)])] })?.get("layer").clone();
            k.name(&r, "BG_Base");
            let photo = main.map(|(f, s, ..)| (f, s));
            if let Some((f, s)) = photo {
                let area = if wide { [w * 0.55, 0.0, w * 0.45, h] } else { let x = w - roomy_face(s, w, h * 0.4); [x, 0.0, w - x, h * 0.4] };
                let id = k.cover("Main_Photo", b.get("main"), f, area, "main", s)?;
                k.melt(&id, if wide { [area[0], -h, w * 2.0, h * 3.0] } else { [if area[0] > 0.0 { area[0] } else { -w }, -h, w * 3.0, h + area[3]] }, 90.0 * u)?;
                k.duotone()?;
            } else {
                // Không ảnh: một mảng chéo màu phụ, chiếm chừng ba phần mười.
                let second = k.second.clone();
                let id = k.poly("Diagonal", &[[w * 0.46, 0.0], [w, 0.0], [w, h * 0.8]], &second)?;
                run(k.c, "layer.setProps", obj! { "layer" => id, "opacity" => 0.55 })?;
            }
            let tw = if wide && photo.is_some() { w * 0.55 - m * 2.0 } else { w - m * 2.0 };
            let facts = lines_of(b.get("info"));
            let top = if photo.is_some() && !wide { h * 0.4 + 40.0 * u } else { m + 185.0 * u };
            // Bảng thông tin ở đáy, mỗi dòng cách nhau bằng kẻ mảnh; từ bốn dòng thì chia hai cột.
            let two = facts.len() > 3 && !(wide && photo.is_some());
            let rows = if two { facts.len().div_ceil(2) } else { facts.len() };
            let row = if info { 84.0 * u } else { 58.0 * u };
            // Dòng thông tin cùng một cỡ chữ: lấy cỡ của dòng dài nhất.
            let board = h - m - rows as f64 * row;
            let mut v = b.clone();
            v.del("info").del("cta");
            let cta = b.s("cta").trim();
            let foot = if cta.is_empty() { 0.0 } else { 96.0 * u };
            let area = [m, top, tw, board - foot - top - 36.0 * u];
            let mut p = k.column(&v, area, false, false, if info { 104.0 * u } else { 210.0 * u }, false)?;
            // Dư chỗ thì cả khối dời xuống một phần cho cân.
            let spare = (area[1] + area[3] - p.last().map_or(0.0, |p| p.r[3])).max(0.0) * if info { 0.4 } else { 0.5 };
            for t in &mut p { t.r[1] += spare; t.r[3] += spare; t.at[1] += spare }
            k.accents(&p)?;
            let (cw, accent) = (if two { (tw - 40.0 * u) / 2.0 } else { tw }, k.accent.clone());
            let q: Vec<Plan> = facts.iter().enumerate().map(|(i, t)| big_text(k.c, &format!("Text_Metadata_{i}"), t, 600.0, cw, row - 24.0 * u, if info { 36.0 } else { 33.0 } * u, 1)).collect::<Result<_, _>>()?;
            let least = q.iter().map(|q| q.size).fold(f64::MAX, f64::min).max(24.0 * u);
            for (i, mut q) in q.into_iter().enumerate() {
                let z = (least / q.size).min(1.0);
                for v in q.at.iter_mut().chain(q.r.iter_mut()) { *v *= z }
                q.size *= z;
                let (x, y) = (m + if two && i >= rows { cw + 40.0 * u } else { 0.0 }, board + (i % rows.max(1)) as f64 * row);
                if info { let id = k.rect(&format!("Rule_{i}"), [x, y, cw, 2.0 * u], &accent)?; run(k.c, "layer.setProps", obj! { "layer" => id, "opacity" => 0.6 })?; }
                // Cùng chân chữ trong mỗi hàng, dù dòng có dấu hay không.
                let y = y + row / 2.0 + least * 0.34 - q.at[1];
                p.push(q.put_at(x, y));
            }
            if !cta.is_empty() { let q = big_text(k.c, "Text_CTA", cta, 800.0, tw - 48.0 * u, 50.0 * u, 34.0 * u, 1)?.ink(&shade(&base, 0.7)); let y = board - foot + 8.0 * u; let q = q.put_at(m + 24.0 * u, y + 18.0 * u); let r = q.r; k.rect("CTA_Plate", [m, y, r[2] - r[0] + 48.0 * u, r[3] - r[1] + 36.0 * u], &accent)?; p.push(q) }
            p
        }
        _ => {
            // Ghép nhiều ảnh: ảnh chính lớn ở trên, các ảnh phụ thành một dải bên dưới, mép tan vào nhau. Giữ màu thật.
            k.rect("BG_Base", [0.0, 0.0, w, h], &base)?;
            let (f, s, ..) = main.unwrap();
            let soft = 46.0 * u;
            let (x0, sw) = if wide { (w * 0.4, w * 0.6) } else { (0.0, w) };
            let (top, low) = if wide { (h * 0.66, h) } else { (h * 0.5, h * 0.72) };
            // Mép nằm ngoài khung thì cho tràn hẳn ra để không bị tan.
            let out = soft * 4.0;
            let id = k.cover("Main_Subject", b.get("main"), f, [x0, 0.0, sw, top + soft * 2.5], "main", s)?;
            if wide { k.melt(&id, [x0, -out, sw + out, top + out * 3.0], soft)?; }
            let n = (seen.len() - 1) as f64;
            // Ảnh có mặt người càng gần càng xếp sau: nằm trên, mép phải không bị ảnh khác tan đè lên mặt.
            let mut side: Vec<_> = seen[1..].iter().zip(b.get("support").list()).collect();
            let near = |s: &Look| s.1.iter().map(|f| (f[3] - f[1]) / s.0[1]).fold(0.0, f64::max);
            side.sort_by(|((_, a, ..), _), ((_, b, ..), _)| near(a).total_cmp(&near(b)));
            for (i, ((f, s, ..), v)) in side.into_iter().enumerate() {
                let (first, last, cw) = (i == 0, i + 2 == seen.len(), sw / n);
                // Ảnh sau tan mép trái đè lên ảnh trước còn đặc, nên không lộ nền ở chỗ nối.
                let (a, z) = (x0 + cw * i as f64 - if first { 0.0 } else { soft * 2.0 }, x0 + cw * (i + 1) as f64 + if last { 0.0 } else { soft * 2.5 });
                let y = top - soft * 2.4;
                let id = k.cover(&format!("Support_{i}"), v, f, [a, y, z - a, low - y], "panel", s)?;
                let (ma, mz) = (if first && !wide { -out } else { a }, if last { w + out } else { z + out });
                k.melt(&id, [ma, y, mz - ma, low - y + if wide { out } else { 0.0 }], soft)?;
            }
            let area = if wide { [m, m + 185.0 * u, w * 0.4 - m * 1.4, h - m * 2.0 - 185.0 * u] } else { [m, h * 0.71, w - m * 2.0, h * 0.29 - m] };
            let p = k.column(b, area, true, false, 150.0 * u, true)?;
            k.accents(&p)?;
            p
        }
    };
    if k.style == "gold" && matches!(form.as_str(), "words" | "info") { let (i, a) = (m * 0.45, k.accent.clone()); let id = k.shape("Frame", obj! { "kind" => "rect", "rect" => nums(&[i, i, w - i * 2.0, h - i * 2.0]), "fill" => V::Null, "stroke" => obj! { "width" => (3.0 * u).max(1.0), "color" => a.as_str() } })?; run(k.c, "layer.setProps", obj! { "layer" => id, "opacity" => 0.8 })?; }
    // Mặt người đo trước khi có chữ; chữ đè lên mặt là lỗi.
    let face = if seen.iter().any(|s| !s.1.1.is_empty()) { faces(k.c) } else { vec![] };
    // Hình phụ báo mùa, báo dịp: một cành nhỏ, mờ, nép ở góc.
    if matches!(form.as_str(), "photo" | "cutout") { if let Some((f, s, ..)) = seen.get(1) {
        if !s.1.is_empty() { *o += "The support picture shows people, so it was left out: support is for a season or place, like a branch of blossom. For several forces use form collage.\n" }
        else { let v = b.get("support").list()[0].clone(); if !k.sprig(&v, f, &plans, &face)? { *o += "The support picture found no free corner and was left out. This is fine.\n" } }
    } }
    k.write(&plans)?;
    for i in k.items.iter().filter(|i| i.ink.is_some()) { if face.iter().any(|f| f[3] - f[1] > h * 0.035 && i.r[0] < f[2] && f[0] < i.r[2] && i.r[1] < f[3] && f[1] < i.r[3]) { *o += &format!("FACE: text \"{}\" lies on a face: move the photo with main.focus, or change zone\n", i.what) } }
    k.logo(b)?;
    if !seen.is_empty() { k.finish()? }
    Ok(obj! {})
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn stage_takes_pieces() {
        let b = |x: V| { let mut b = obj! { "asked" => Vec::<V>::new(), "logo" => "q.png", "event" => "Hội thi", "form" => "stage", "title" => "Hội thi", "headline" => "TÌM HIỂU TRUYỀN THỐNG", "unit" => "Quân đội" }; for (k, v) in x.pairs() { b.set(k, v.clone()); } b };
        let a = lock(&b(obj! {}), 2000.0, 1333.0).unwrap();
        assert!(a.s("backdrop") == "silk" && a.get("pieces").list().len() == 1);
        let a = lock(&b(obj! { "unit" => "", "logo" => "none" }), 1080.0, 1350.0).unwrap();
        assert!(a.s("backdrop") == "plain" && a.get("pieces").list().is_empty());
        let p = |k: &str| obj! { "path" => format!("{k}.png"), "as" => k };
        assert!(lock(&b(obj! { "pieces" => vec![p("people"), p("scene"), p("flowers")] }), 2000.0, 1333.0).is_ok());
        assert_eq!(lock(&b(obj! { "pieces" => vec![p("scene"), p("scene")] }), 2000.0, 1333.0).unwrap().get("pieces").list().len(), 1);
        assert!(lock(&b(obj! { "pieces" => vec![p("tree")] }), 2000.0, 1333.0).unwrap_err().contains("path and as"));
        // Luật chung chạy như nhau với mọi khuôn.
        for form in ["words", "photo", "collage", "stage"] {
            let base = obj! { "form" => form, "headline" => "GIỮ TRỜI", "main" => obj! { "path" => "a.jpg" }, "support" => vec![obj! { "path" => "b.jpg" }] };
            let notes = |x: V| lines_of(lock(&b(x), 2000.0, 1333.0).unwrap().get("notes")).join("; ");
            let with = |w: &str| { let mut x = base.clone(); x.set("asked", vec![V::from(w)]); notes(x) };
            assert_eq!(with("giữ trời"), "", "{form}");
            assert!(with("máy bay").contains("su-30"), "{form}");
            let mut x = base.clone(); x.set("logo", "none").set("unit", "Tiểu đoàn 5 và Đoàn Thanh niên");
            assert_eq!(lock(&b(x), 2000.0, 1333.0).unwrap().get("logos").list().len(), 2, "{form}");
        }
        let a = lock(&b(obj! { "asked" => vec![V::from("kỷ niệm 82 năm Ngày thành lập")], "event" => "Kỷ niệm 82 năm Ngày thành lập" }), 2000.0, 1333.0).unwrap();
        assert!(lines_of(a.get("notes")).join("").contains("not written"));
        let a = lock(&b(obj! { "logo" => "tu-lieu/quan-hieu-quan-doi-nhan-dan-viet-nam.png", "pieces" => vec![obj! { "path" => "tu-lieu/anh-that-bo-doi-duyet-doi-ngu-o-truong-sa.jpg", "as" => "people" }], "asked" => vec![V::from("phong cảnh ở giữa"), V::from("hàng hoa hướng dương dưới chân"), V::from("phông sân khấu ngang")] }), 2000.0, 1333.0).unwrap();
        assert_eq!(near("tu-lieu/hang-hoa-huong-d uong.png"), "tu-lieu/hang-hoa-huong-duong.png");
        assert_eq!(a.get("pieces").list().iter().map(|p| p.s("as").to_string()).collect::<Vec<_>>(), ["people", "scene", "flowers"]);
        let a = lock(&b(obj! { "title" => "CUỘC THI VIẾT VÀ BÌNH BÁO TƯỜNG" }), 2000.0, 1333.0).unwrap();
        assert!(a.s("title") == "CUỘC THI" && a.s("headline").starts_with("VIẾT VÀ BÌNH"));
        let a = lock(&b(obj! { "title" => "Cuộc thi viết và bình báo tường", "headline" => "CUỘC THI VIẾT VÀ BÌNH BÁO TƯỜNG" }), 2000.0, 1333.0).unwrap();
        assert_eq!(a.s("headline"), "VIẾT VÀ BÌNH BÁO TƯỜNG");
        assert!(emblem("Trường THPT Lý Sơn").is_none());
        assert_eq!(titled("CUỘC THI"), "Cuộc Thi");
    }
    fn ok() -> V { obj! { "event" => "Tuyển quân", "form" => "words", "headline" => "LÊN ĐƯỜNG NHẬP NGŨ", "asked" => Vec::<V>::new(), "logo" => "refused", "user_said_no_logo" => true, "unit" => "Bộ đội Biên phòng" } }
    #[test] fn brief_is_filled_and_checked() {
        let b = lock(&ok(), 1080.0, 1350.0).unwrap();
        assert_eq!((b.s("style"), lines_of(b.get("colors"))[0].as_str(), b.s("words"), b.at("canvas.margin").num()), ("photo", "#12372a", "LÊN ĐƯỜNG NHẬP NGŨ", Some(80.0)));
        let e = lock(&obj! { "form" => "photo", "headline" => "một hai ba bốn năm sáu bảy tám" }, 1080.0, 1350.0).unwrap_err();
        for k in ["event:", "8 words", "main:{path}"] { assert!(e.contains(k), "{e}") }
        assert!(lock(&ok().with("colors", vec![V::from("#ffffff"), V::from("#cccccc"), V::from("#ffd24a")]), 1080.0, 1350.0).is_err());
        assert_eq!(lock(&ok().with("event", "Kỷ niệm 22/12"), 1080.0, 1350.0).unwrap().s("style"), "gold");
    }
    #[test] fn lines_break_evenly() { assert_eq!(breaks("GIỮ TRỜI XUÂN BÌNH YÊN", 3)[1], ["GIỮ TRỜI", "XUÂN BÌNH YÊN"].map(String::from)); assert_eq!(breaks("A B\nC", 3), [["A B".to_string(), "C".into()]]); }
    #[test] fn wishes_and_marks() {
        assert!(breaks("QUÂN ĐỘI VIỆT NAM · 22/12/1944", 3).iter().flatten().all(|l| !l.starts_with('·')));
        let a = lock(&ok().with("form", "info").with("unit", "Tiểu đoàn 5").with("info", vec![V::from("7 giờ")]).with("asked", vec![V::from("có ảnh")]), 1080.0, 1350.0).unwrap();
        assert_eq!(a.at("main.path").str(), GUARD);
    }
    #[test] fn close_faces_get_room() { assert_eq!(roomy_face(&([1000.0, 1300.0], vec![[200.0, 300.0, 700.0, 900.0]], None), 1080.0, 540.0), 540.0); assert_eq!(roomy_face(&([1000.0, 600.0], vec![[0.0, 0.0, 50.0, 60.0]], None), 1080.0, 540.0), 1080.0); }
    #[test] fn nothing_named_gets_lost() {
        let p = |f: &str, k: &str| obj! { "path" => f, "as" => k };
        let old = obj! { "pieces" => vec![p("a", "people"), p("h", "flowers")] };
        let l = keep_pieces(&old, &obj! { "pieces" => vec![p("b", "people")] }).unwrap();
        assert_eq!(l.list().iter().map(|p| p.s("path")).collect::<Vec<_>>(), ["b", "h"]);
        assert!(keep_pieces(&old, &obj! { "pieces" => vec![p("b", "people")], "asked" => Vec::<V>::new() }).is_none());
        let a = lock(&ok().with("form", "stage").with("title", "Cuộc thi").with("headline", "VIẾT BÁO TƯỜNG").with("event", "Cuộc thi viết báo tường kỷ niệm 82 năm"), 2000.0, 1333.0).unwrap();
        assert_eq!(a.s("sub"), "kỷ niệm 82 năm");
    }
    #[test] fn accents_never_touch() { let (a, b) = ([0.0, -90.0, 10.0, 22.0], [0.0, -104.0, 10.0, 0.0]); assert!((leading(&[a, b]) - 1.33).abs() < 1e-6); assert_eq!(leading(&[[0.0, -72.0, 1.0, 0.0]; 2]), 1.08); }
    #[test] fn bad_cuts_are_seen() {
        let mut a = vec![0u8; 100 * 100];
        for y in 30..70 { for x in 20..80 { a[y * 100 + x] = 255 } }
        assert!(whole(&a, 100, 100).is_ok());
        for y in 40..50 { for x in 40..50 { a[y * 100 + x] = 0 } }
        assert_eq!(whole(&a, 100, 100), Err("it has holes"));
        assert!(whole(&vec![255; 100 * 100], 100, 100).is_err());
    }
    #[test] fn hand_edits_survive() {
        let mut b = ok().with("info", vec![V::from("a"), V::from("b")]);
        sync(&mut b, &obj! { "layers" => vec![obj! { "name" => "Text_Headline", "text" => obj! { "text" => "XUÂN\nVỀ" } }, obj! { "name" => "Text_Metadata_1", "text" => obj! { "text" => "c" } }] });
        assert_eq!((b.s("headline"), lines_of(b.get("info"))), ("XUÂN\nVỀ", vec!["a".to_string(), "c".into()]));
    }
}
