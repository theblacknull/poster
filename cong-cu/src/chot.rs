//! Cửa chốt và kho riêng. Ảnh chỉ được giao khi qua hai cửa: máy đo (`faults`), rồi AI nhìn ảnh lớn và chép lại chữ đọc được.
//! Ảnh qua cửa thì cất vào `Ảnh\Galoa\kho-mau`, cùng chỗ với ảnh người dùng tự lưu; `library` tìm ở đó trước rồi mới tới kho chung.
use super::*;

pub const FINISH: &str = "The gate every image must pass before you tell the user it is done. `execute` and `split` measure the image and, when it has no faults, return it large with questions: answer them here in `look`. With no arguments it measures again. Only the answer DONE means finished; a finished image is stored in the user's own library.";
pub const KEEP: &str = "Store a picture in the user's own library on this computer when they ask to save, keep or remember a sample, logo or photo. path: file name in the Galoa folder or a full path the user gave.";
const LOOK: &str = "Look at this large picture as a strict art editor, then call `finish` again with
look:{read:\"every word you can actually read in the picture, top to bottom\", first:\"what the eye lands on first\", faults:[\"...\"]}
Put in faults everything that is true: the headline would not be readable at thumbnail size, or is not clearly the strongest words; words, logo or a shape cover a face or the important part of the main picture; things are not on common edges, or crowd the border; an accent touches or runs into the line above or below; a line breaks in the middle of a phrase; a word is wrong, cut, missing or badly accented; words lie on a face or sink into the background; the main picture is blurred, cut off or not what was asked; a person has no head or a broken body; an emblem, flag or uniform belongs to another force; smears, ghosts or pieces of old text remain; two things collide; something nobody asked for is there. Empty list only if none is true. Something a Note said the library lacks is not a fault. Library pictures and emblems were checked against the regulations: never report a uniform or person as foreign, nor an emblem as the wrong one, and never remove the logo for that. When you fix, keep the form and every kind of thing the user asked for (many forces stays a collage): swap a picture, never drop to a simpler poster.\n";

/// Bảng soi, gắn luôn vào kết quả vẽ khi máy đo không thấy lỗi: bớt một lượt gọi.
pub fn ask(words: &str) -> String { format!("Measured: no faults.\n{LOOK}Words that should be there: {words}\n") }
fn dir() -> PathBuf { home().join("kho-mau") }
/// Kho riêng trên máy, mới nhất trước.
pub fn own() -> Vec<V> { fs::read_to_string(dir().join("index.json")).ok().and_then(|t| parse(&t)).map(|v| v.get("muc").list().to_vec()).unwrap_or_default() }
/// Hỏi chung chung về kho riêng ("mẫu của tôi", "poster đã làm") thì cho xem tất cả.
pub fn all_mine(q: &str) -> bool { let q = words(q).iter().map(|w| fold(w)).collect::<Vec<_>>().join(" "); ["cua toi", "cua minh", "tren may", "trong may", "may toi", "may minh", "da lam", "da luu", "kho rieng"].iter().any(|k| q.contains(k)) }
/// Ảnh nhỏ của một mục trong kho riêng.
pub fn small_of(path: &str) -> Option<String> { fs::read(dir().join("nho").join(format!("{}.jpg", tidy(path)))).ok().map(|b| b64(&b)) }

/// Cất một ảnh: chép vào kho, làm ảnh nhỏ, ghi mục lục. `over`: ghi đè mục cùng tên.
fn store(from: &Path, name: &str, labels: &[String], note: &str, over: bool) -> Result<String, String> {
    let kind = from.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    if !["png", "jpg", "jpeg", "webp"].contains(&kind.as_str()) { return Err("only png, jpg or webp pictures can be kept".into()) }
    if fs::metadata(from).map_err(|_| "that picture was not found; ask the user for its place")?.len() > 60 << 20 { return Err("the picture is larger than 60 MB".into()) }
    fs::create_dir_all(dir().join("nho")).map_err(|e| e.to_string())?;
    let base: String = fold(&slug(name)).chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
    let mut all = own();
    // Đúng ảnh đó đã có trong kho thì thôi.
    if !over { let new = fs::read(from).map_err(|e| e.to_string())?; if let Some(e) = all.iter().find(|e| { let p = home().join(e.s("o")); fs::metadata(&p).is_ok_and(|m| m.len() == new.len() as u64) && fs::read(p).is_ok_and(|b| b == new) }) { return Ok(e.s("o").into()) } }
    let taken = |n: &str| all.iter().any(|e| tidy(e.s("o")) == n);
    let id = if over { base } else { (1..).map(|i| if i == 1 { base.clone() } else { format!("{base}-{i}") }).find(|n| !taken(n)).unwrap() };
    let (file, thumb) = (format!("kho-mau/{id}.{kind}"), format!("kho-mau/nho/{id}.jpg"));
    fs::copy(from, home().join(&file)).map_err(|e| e.to_string())?;
    let size = (|| -> Result<(f64, f64), String> {
        let mut c = Craft::start()?;
        c.open(&file)?;
        let d = c.call("doc.inspect", obj! {})?;
        let (w, h) = (d.n("width").unwrap_or(0.0), d.n("height").unwrap_or(0.0));
        let k = (360.0 / w.max(h).max(1.0)).min(1.0);
        c.call("engine.execute", obj! { "command" => "image.imageSize", "params" => obj! { "width" => (w * k).round().max(1.0), "height" => (h * k).round().max(1.0) } })?;
        c.call("doc.save", obj! { "path" => thumb.clone() })?;
        Ok((w, h))
    })();
    let (w, h) = match size { Ok(s) => s, Err(_) => { let _ = fs::remove_file(home().join(&file)); return Err("that file is not a readable picture".into()) } };
    all.retain(|e| tidy(e.s("o")) != id);
    all.insert(0, obj! { "ten" => name, "nhan" => labels.iter().map(|l| V::from(l.as_str())).collect::<Vec<_>>(), "mo_ta" => note, "o" => file.clone(), "w" => w, "h" => h });
    // Ghi ra tệp tạm rồi đổi tên: mất điện giữa chừng cũng không hỏng mục lục.
    let (to, tmp) = (dir().join("index.json"), dir().join("index.part"));
    fs::write(&tmp, obj! { "muc" => all }.dump()).and_then(|_| fs::rename(&tmp, &to)).map_err(|e| e.to_string())?;
    Ok(file)
}
/// `keep`: người dùng nhờ lưu một ảnh vào kho riêng.
pub fn keep(a: &V) -> Result<String, String> {
    let p = a.s("path");
    let at = if Path::new(p).is_absolute() { PathBuf::from(p) } else { home().join(inside(p)) };
    let name = if a.s("name").is_empty() { tidy(p) } else { a.s("name").to_string() };
    let l: Vec<String> = a.get("labels").list().iter().map(|l| l.str().to_string()).filter(|l| !l.is_empty()).chain(["của tôi".to_string()]).collect();
    let f = store(&at, &name, &l, a.s("note"), false)?;
    Ok(format!("Kept as {f}, \"{name}\". `library` now finds it first by its name and labels. Tell the user in one short sentence."))
}
/// Từng từ, không phân biệt hoa thường và dấu câu.
fn plainly(s: &str) -> Vec<String> { words(&s.replace('/', " ")) }
/// Những từ phải có mà không thấy, đếm cả số lần.
fn missing(want: &str, seen: &str) -> Vec<String> {
    let mut have = plainly(seen);
    plainly(want).into_iter().filter(|w| match have.iter().position(|h| h == w) { Some(i) => { have.swap_remove(i); false } None => true }).collect()
}
/// Chữ sống trong ảnh, từ trên xuống.
fn written(v: &V, o: &mut Vec<String>) { for l in v.list() { let t = l.get("text"); let t = if t.str().is_empty() { t.s("text") } else { t.str() }; if !t.is_empty() { o.push(t.replace('\n', " ")) } written(l.get("children"), o); written(l.get("layers"), o) } }

impl Tools {
    /// Cửa máy đo: chạy lại trên bản cuối, kể cả sau khi người dùng sửa tay.
    fn measure(&mut self) -> Result<(Vec<String>, Vec<String>, String), String> {
        self.wake()?;
        let (mut items, name, split) = (std::mem::take(&mut self.items), self.name.clone(), self.split);
        let c = self.craft()?;
        let (doc, pic) = (c.call("doc.inspect", obj! {})?, c.picture()?);
        let see = c.call("doc.render", obj! { "maxSide" => 1400 })?.s("base64").to_string();
        let mut texts = vec![];
        written(doc.get("layers"), &mut texts);
        let mut bad = vec![];
        if !home().join(format!("{name}.png")).is_file() { bad.push("the PNG file is missing".into()) }
        if pic.w.max(pic.h) < 1000 { bad.push(format!("the image is only {}x{}: too small to print or post", pic.w, pic.h)) }
        if flat(&pic, 0.0, pic.h as f64) { bad.push("the image is empty".into()) }
        // Ảnh ghép lại từ mẫu thì giữ bố cục của mẫu, không chấm theo luật bố cục của bài mới.
        if !split { bad.extend(check(doc, &mut items, &pic)); if self.brief.has("form") { bad.retain(roomy) } }
        bad.extend(self.faults.iter().cloned());
        let gone = missing(self.brief.s("words"), &texts.join(" "));
        if !gone.is_empty() && !split { bad.push(format!("words the user asked for are not in the image: {}", gone.join(" "))) }
        self.items = items;
        Ok((bad, texts, see))
    }
    /// `finish`: lượt một đo và đưa ảnh lớn; lượt hai nhận điều AI thấy. Sửa tối đa ba vòng rồi giao kèm lời nhắn thật.
    pub fn finish(&mut self, a: &V) -> Result<(String, Vec<String>), String> {
        if self.name.is_empty() { return Err("No image yet: draw one with `execute` or `split` first".into()) }
        let (bad, texts, see) = self.measure()?;
        let look = a.get("look");
        let mut all: Vec<String> = bad.iter().map(|b| format!("MEASURED: {b}")).collect();
        let last = self.round >= 3;
        if look.is_null() || !self.shown {
            self.shown = true;
            if !all.is_empty() && !last { self.round += 1; self.shown = false; return Ok((format!("NOT YET. Fix only these, then call `finish` again:\n{}", all.join("\n")), vec![see])) }
            return Ok((format!("Measured: {}.\n{LOOK}Words that should be there: {}", if all.is_empty() { "no faults".into() } else { all.join("; ") }, texts.join(" | ")), vec![see]))
        }
        self.shown = false;
        all.extend(look.get("faults").list().iter().map(|f| f.str().trim()).filter(|f| !f.is_empty()).map(|f| format!("SEEN: {f}")));
        let gone = missing(&texts.join(" "), look.s("read"));
        // Đọc sót vài từ nhỏ là chuyện thường; sót nhiều nghĩa là chữ không đọc được thật.
        if gone.len() * 5 > plainly(&texts.join(" ")).len() { all.push(format!("SEEN: these words could not be read in the picture: {}", clip(&gone.join(" "), 200))) }
        if !all.is_empty() && !last { self.round += 1; return Ok((format!("NOT YET. Fix only these, then call `finish` again:\n{}", all.join("\n")), vec![])) }
        let mut l: Vec<String> = ["event", "unit"].iter().map(|k| self.brief.s(k).to_string()).filter(|t| !t.is_empty()).collect();
        l.extend(["poster".into(), "của tôi".into(), "đã làm".into()]);
        let title = [self.brief.s("event"), self.brief.s("unit")].iter().filter(|t| !t.is_empty()).copied().collect::<Vec<_>>().join(", ");
        let title = if title.is_empty() { self.name.replace('-', " ") } else { title };
        let kept = store(&home().join(format!("{}.png", self.name)), &self.name.clone(), &l, &clip(&format!("{title}. {}", texts.join(". ")), 300), true);
        self.round = 0;
        Ok((format!("DONE.{}{} Do not change anything more. Tell the user in one or two sentences what was made and what you chose for them.", if all.is_empty() { String::new() } else { format!(" Tell the user honestly what is still not right: {}.", all.join("; ")) }, match kept { Ok(f) => format!(" Stored in the user's library as {f}."), Err(e) => format!(" (It could not be stored in the library: {e})") }), vec![]))
    }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn missing_words_are_counted() {
        assert!(missing("Chào mừng 22/12, chào Xuân", "CHÀO MỪNG 22/12 xuân chào").is_empty());
        assert_eq!(missing("Hà Nội Hà", "hà noi"), ["nội", "hà"]);
    }
    #[test] fn asks_for_everything_of_mine() { assert!(all_mine("mẫu của tôi") && all_mine("mẫu poster trong máy") && !all_mine("máy bay Su-30") && all_mine("poster da lam") && !all_mine("cầu vai đại úy")) }
}
