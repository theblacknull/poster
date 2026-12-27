//! Công cụ của plugin Poster, chạy như một máy chủ MCP: `skill` đọc skill thiết kế, `library` tìm trong kho theo nhãn, `download` tìm mẫu mới trên mạng và tải về,
//! `search` tìm lệnh, `execute` chạy một loạt lệnh PhotoCraft. Giữ một phiên `photocraft-cli serve` tới khi bên gọi tắt.
//! PhotoCraft chỉ đọc và ghi được trong thư mục `Ảnh\Galoa`. Không dùng thư viện ngoài.
mod chot;
mod json;
mod split;
use json::{parse, V};
use std::{env, fs, io::{stdin, stdout, BufRead, BufReader, Write}, os::windows::process::CommandExt, path::{Path, PathBuf}, sync::OnceLock, thread, time::{Instant, SystemTime}, process::{Child, ChildStdin, ChildStdout, Command, Stdio}};

/// Skill và mục lục kèm sẵn trong công cụ: mất mạng, mạng chậm vẫn tra và vẽ được.
const SKILL: &str = include_str!("../../skills/poster/SKILL.md");
const INDEX: &str = include_str!("../../tu-lieu/index.json");
const FROM: &str = "https://raw.githubusercontent.com/theblacknull/poster/";
/// Thư mục plugin: chương trình này nằm trong `bin` của nó.
fn base() -> PathBuf { env::current_exe().ok().and_then(|e| Some(e.parent()?.parent()?.to_path_buf())).unwrap_or_default() }
fn cli() -> Option<PathBuf> { Some(base().join("bin").join("photocraft-cli.exe")).filter(|p| p.is_file()) }
/// Tải một tệp nhỏ của kho; hỏng thì giữ nguyên bản đang có.
fn small(from: &str, to: &Path) -> bool { grab(from, to, "60") }
fn grab(from: &str, to: &Path, secs: &str) -> bool { pull(&format!("{FROM}{from}"), to, secs) }
fn pull(url: &str, to: &Path, secs: &str) -> bool {
    let tmp = PathBuf::from(format!("{}.part", to.display()));
    let curl = PathBuf::from(env::var_os("SystemRoot").unwrap_or_default()).join(r"System32\curl.exe");
    let ok = to.parent().is_some_and(|d| fs::create_dir_all(d).is_ok()) && Command::new(curl).args(["-sfL", "--proto", "=https", "--proto-redir", "=https", "--retry", "2", "--retry-all-errors", "--retry-max-time", secs, "--max-time", secs, "--max-filesize", "6000000", "-A", "image-collector/1.0", "-o"]).arg(&tmp).arg(url)
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).creation_flags(0x0800_0000).status().is_ok_and(|s| s.success()) && fs::rename(&tmp, to).is_ok();
    if !ok { let _ = fs::remove_file(tmp); }
    ok
}
/// Tệp quá một ngày thì lấy bản mới, để kho thêm ảnh hay skill sửa là máy nào cũng có.
fn fresh(from: &str, to: &Path) -> bool {
    let new = fs::metadata(to).and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|e| e.as_secs() < 86400));
    new || small(from, to) || to.is_file()
}
/// Mục lục của kho, đọc một lần cho cả phiên. Có sẵn trên máy thì dùng ngay; quá một ngày thì lấy bản mới ở phía sau cho lần tới.
fn index() -> Result<&'static [V], String> {
    static ALL: OnceLock<Vec<V>> = OnceLock::new();
    if let Some(a) = ALL.get() { return Ok(a) }
    const FILE: &str = "main/tu-lieu/index.json";
    let at = base().join("tu-lieu").join("index.json");
    let all = fs::read_to_string(&at).ok().and_then(|t| parse(&t)).filter(|v| !v.get("muc").list().is_empty()).or_else(|| parse(INDEX)).ok_or("bad library")?;
    thread::spawn(move || fresh(FILE, &at));
    Ok(ALL.get_or_init(|| all.get("muc").list().to_vec()))
}
/// Tên tệp từ kho chỉ được là tên trơn.
fn plain(f: &str) -> bool { !f.is_empty() && f.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.')) }
/// Ảnh lớn của kho trong `Pictures\Galoa\tu-lieu`, chưa có thì tải.
fn big(f: &str) -> bool { let to = home().join("tu-lieu").join(f); plain(f) && (to.is_file() || small(&format!("main/tu-lieu/anh/{f}"), &to)) }
/// Ảnh nhỏ để AI xem. Ảnh chỉ có trên máy (kho mạng không chứa) nằm trong `tu-lieu\nho`.
fn thumb(f: &str) -> Option<String> {
    if f.starts_with("kho-mau/") { return chot::small_of(f) }
    if !plain(f) { return None }
    let j = f.replace(".png", ".jpg");
    let (mine, kept) = (home().join("tu-lieu").join("nho").join(&j), base().join("tu-lieu").join("nho").join(&j));
    let at = if mine.is_file() { mine } else if kept.is_file() || grab(&format!("main/tu-lieu/nho/{j}"), &kept, "8") { kept } else { return None };
    fs::read(at).ok().map(|b| b64(&b))
}
/// Tra kho, mỗi thứ cách nhau bằng `;`. Trả về ít nhất có thể: hai mục đầu có mô tả, còn lại chỉ tên tệp; chỉ kèm vài ảnh nhỏ, ảnh lớn đợi tới lúc `place`.
/// Ảnh Galoa đã làm ra (có tệp lớp .pcraft), mới nhất trước.
fn made() -> Vec<String> {
    let mut l: Vec<(SystemTime, String)> = fs::read_dir(home()).into_iter().flatten().flatten().filter_map(|e| {
        let n = e.file_name().to_string_lossy().into_owned();
        (n.ends_with(".pcraft") && n != "mau-tham-khao.pcraft").then(|| (e.metadata().and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH), n))
    }).collect();
    l.sort_by(|a, b| b.0.cmp(&a.0));
    l.into_iter().take(20).map(|x| x.1).collect()
}
/// Của riêng người dùng: kho mẫu trên máy và các ảnh đã làm.
fn yours(q: &str, show: bool) -> Result<(String, Vec<String>), String> {
    let (lib, made) = (chot::own(), made());
    if lib.is_empty() && made.is_empty() { return Err("The user has no picture of their own yet: finished posters and pictures they ask to keep go there".into()) }
    let hit: Vec<&V> = pick(&lib, q, false).into_iter().filter(|e| covers(e, q)).collect();
    let hit = if hit.is_empty() { lib.iter().collect() } else { hit };
    let mut o = if hit.is_empty() { "The library on this computer holds no sample yet.\n".into() } else if show { gallery(&hit, "These are the user's OWN samples, on this computer.\n", false)?.0 }
        else { hit.iter().take(12).map(|e| format!("- {} [{}]\n", e.s("ten"), e.s("o"))).collect::<String>() };
    if !made.is_empty() { o += &format!("Pictures already made here, newest first. To change one: `execute` with \"open\" and that name, never `split`, and the step `words` for wording: {}\n", made.join(", ")) }
    Ok((o, vec![]))
}
fn library(q: &str, show: bool) -> Result<(String, Vec<String>), String> {
    let all = index()?;
    let own_lib = chot::own();
    if show {
        // Kho trên máy trước, kho chung sau.
        let hit: Vec<&V> = pick(&own_lib, q, false).into_iter().chain(pick(all, q, false)).filter(|e| covers(e, q)).collect();
        if !hit.is_empty() { if let Ok(r) = gallery(&hit, "", false) { return Ok(r) } }
        // Mẫu phổ biến chỉ bày một lần: bày lại sẽ đè lên mẫu vừa tải theo ý người dùng.
        static ONCE: OnceLock<()> = OnceLock::new();
        if ONCE.set(()).is_err() { return Err("The library has no sample for that, and the popular ones were already shown. Use `download` with the user's idea".into()) }
        let known: Vec<&V> = all.iter().filter(|e| e.get("nhan").list().iter().any(|t| t.str() == "phổ biến")).collect();
        return gallery(&known, "The library has no sample for that. These are its popular ones: say so honestly in one sentence, then ALWAYS end with this question: pick a number, or shall I look for other samples on the web?\n", false);
    }
    // Ảnh người dùng để trong thư mục: hỏi đúng tên thì cho xem.
    let own = mine();
    if let Some(f) = own.iter().find(|f| f.eq_ignore_ascii_case(q.trim())) {
        let mut c = Craft::start()?;
        c.call("doc.open", obj! { "path" => f })?;
        let (d, b) = (c.call("doc.inspect", obj! {})?, c.call("doc.render", obj! { "maxSide" => 1100 })?.s("base64").to_string());
        return Ok((format!("{f} {}x{}. Use it with `place` {{path:\"{f}\"}}", d.get("width").dump(), d.get("height").dump()), vec![b]))
    }
    let parts: Vec<&str> = q.split([';', '\n']).map(str::trim).filter(|p| !p.is_empty()).take(8).collect();
    let (mut o, mut want) = (String::new(), vec![]);
    for p in &parts {
        let near: Vec<&V> = pick(&own_lib, p, true).into_iter().filter(|e| covers(e, p)).take(2).collect();
        let mine = near.len();
        let hit: Vec<&V> = near.into_iter().chain(pick(all, p, true)).collect();
        if parts.len() > 1 { o += &format!("# {p}\n") }
        if hit.is_empty() { o += "nothing\n"; continue }
        for (i, e) in hit.iter().take(mine + 2).enumerate() {
            let (f, m) = (e.s("tep"), e.s("mo_ta"));
            let cut = [". Chỉ xem để", ". Ảnh báo chí"].iter().filter_map(|x| m.find(x)).min();
            o += &format!("- {}: {}", e.s("ten"), &m[..cut.unwrap_or(m.len())]);
            if e.has("o") {
                o += &format!(" [{} {}x{}] from the user's own library", e.s("o"), e.get("w").dump(), e.get("h").dump());
                if want.len() < 4 { want.push((e.s("o"), e.s("ten"))) }
            } else if plain(f) {
                o += &format!(" [tu-lieu/{f} {}x{}]{}", e.get("w").dump(), e.get("h").dump(), if cut.is_some() { " look only, never place" } else { "" });
                if want.len() < 4 && (i == 0 || parts.len() == 1) { want.push((f, e.s("ten"))) }
            }
            o.push('\n');
        }
        let more: Vec<&str> = hit.iter().skip(mine + 2).take(4).map(|e| if e.s("tep").is_empty() { e.s("ten") } else { e.s("tep") }).collect();
        if !more.is_empty() { o += &format!("also: {}\n", more.join(", ")) }
    }
    let none = !parts.is_empty() && o.lines().all(|l| l == "nothing" || l.starts_with('#'));
    // Ảnh thật dán được luôn kể ra, để AI không lấy phù hiệu hay hình vẽ làm hình chính.
    for (tag, say) in [("ảnh chính", "Real photos ready to be the MAIN picture (take the one that fits the unit)"), ("ảnh phụ", "Ready as SUPPORT")] {
        // Hợp với câu hỏi thì đứng trước; chỉ kể năm ảnh cho gọn.
        let near: Vec<*const V> = parts.iter().flat_map(|p| pick(all, p, false)).map(|e| e as *const V).collect();
        let mut l: Vec<&V> = all.iter().filter(|e| e.get("nhan").list().iter().any(|t| t.str() == tag)).collect();
        l.sort_by_key(|e| near.iter().position(|n| std::ptr::eq(*n, *e)).unwrap_or(99));
        let l: Vec<String> = l.into_iter().take(5).map(|e| format!("- tu-lieu/{}: {}", e.s("tep"), clip(e.s("mo_ta"), 110))).collect();
        if !l.is_empty() { o += &format!("{say}:\n{}\n", l.join("\n")) }
    }
    if !own.is_empty() { o += &format!("Pictures the user has in the folder, ready for `place` (query one name to see it): {}\n", own.join(", ")) }
    if none && own.is_empty() { return Err("Nothing matches. Try other Vietnamese words, e.g. quân chủng, cấp bậc, cầu vai, phù hiệu, tranh cổ động, hội nghị, 22/12".into()) }
    let got: Vec<_> = thread::scope(|s| want.iter().map(|w| s.spawn(|| thumb(w.0))).collect::<Vec<_>>().into_iter().map(|t| t.join().ok().flatten()).collect());
    let mut see = vec![];
    for (w, b) in want.iter().zip(got) { if let Some(b) = b { see.push(b); o += &format!("picture {}: {}\n", see.len(), w.1) } }
    Ok((o, see))
}
/// Ảnh người dùng tự để trong `Pictures\Galoa`, mới nhất trước; ảnh Galoa làm ra (có tệp .pcraft) thì bỏ qua.
fn mine() -> Vec<String> {
    let mut l: Vec<(SystemTime, String)> = fs::read_dir(home()).into_iter().flatten().flatten().filter_map(|e| {
        let n = e.file_name().to_string_lossy().into_owned();
        let p = Path::new(&n);
        let ok = p.extension().is_some_and(|x| ["jpg", "jpeg", "png", "webp"].contains(&&*x.to_string_lossy().to_lowercase())) && !n.starts_with("~$") && !home().join(p.with_extension("pcraft")).exists();
        ok.then(|| (e.metadata().and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH), n))
    }).collect();
    l.sort_by(|a, b| b.cmp(a));
    l.into_iter().take(12).map(|x| x.1).collect()
}
/// Mục trúng hơn nửa số từ được hỏi; ít hơn thì coi như kho không có.
fn covers(e: &V, q: &str) -> bool {
    let bare = q.is_ascii();
    let cut = |w: &String| if bare { fold(w) } else { w.clone() };
    let ask: Vec<String> = words(q).iter().map(&cut).filter(|w| !SKIP.iter().any(|s| *s == w || bare && fold(s) == *w)).collect();
    let has: Vec<String> = words(&format!("{} {} {}", e.s("ten"), e.get("nhan").list().iter().map(|t| t.str()).collect::<Vec<_>>().join(" "), e.s("mo_ta"))).iter().map(&cut).collect();
    ask.is_empty() || ask.iter().filter(|w| has.contains(w)).count() * 2 > ask.len()
}
/// Mẫu tải về từ kho ảnh mở Wikimedia Commons: chỉ giấy phép cho dùng lại, kèm tác giả để ghi công.
fn found(v: &V, tag: &str) -> Vec<V> {
    let mut l: Vec<&V> = v.at("query.pages").pairs().iter().map(|p| &p.1).collect();
    l.sort_by_key(|p| p.i("index"));
    let mut l: Vec<V> = l.into_iter().filter_map(|p| {
        let i = p.get("imageinfo").list().first()?;
        let m = |k: &str| { let (mut o, mut tag) = (String::new(), false); for c in i.get("extmetadata").get(k).s("value").chars() { match c { '<' => tag = true, '>' => tag = false, _ if !tag => o.push(c), _ => {} } } clip(o.split_whitespace().collect::<Vec<_>>().join(" ").as_str(), 50) };
        let (free, url) = (m("LicenseShortName"), i.s("thumburl"));
        let ext = match i.s("mime") { "image/jpeg" => "jpg", "image/png" => "png", _ => return None };
        if !["CC0", "CC BY", "Public domain", "No restrictions"].iter().any(|k| free.starts_with(k)) || !url.starts_with("https://") || i.i("width") < 500 { return None }
        let name = p.s("title").trim_start_matches("File:").rsplit_once('.').map_or("", |x| x.0).replace('_', " ");
        let id = p.i("pageid");
        Some(obj! { "ten" => clip(&name, 34), "o" => format!("tai-ve/{tag}-{id}.{ext}"), "url" => url, "w" => i.get("thumbwidth"), "h" => i.get("thumbheight"), "mo_ta" => format!("{free}, by {}", m("Artist")), "nguon" => i.s("descriptionurl") })
    }).collect();
    l.truncate(6);
    l
}
/// Mẫu từ Openverse, nơi gom ảnh mở của nhiều trang; dùng khi Wikimedia bận.
fn found_too(v: &V, tag: &str) -> Vec<V> {
    v.get("results").list().iter().filter_map(|p| {
        let (url, kind) = (p.s("url"), p.s("license"));
        let ext = url.rsplit('.').next().map(str::to_lowercase).filter(|e| ["jpg", "jpeg", "png"].contains(&&**e))?;
        let free = match kind { "cc0" => "CC0".to_string(), "pdm" => "Public domain".into(), "by" | "by-sa" => format!("CC {} {}", kind.to_uppercase(), p.s("license_version")), _ => return None };
        if !url.starts_with("https://") || p.i("width") < 500 || p.i("height") < 1 || p.b("mature") { return None }
        Some(obj! { "ten" => clip(p.s("title").trim_start_matches("File:").trim_end_matches(".jpg"), 34), "o" => format!("tai-ve/{tag}-{}.{ext}", clip(p.s("id"), 8).trim_end_matches('…')), "url" => url, "w" => p.get("width"), "h" => p.get("height"), "mo_ta" => format!("{free}, by {}", clip(p.s("creator"), 50)), "nguon" => p.s("foreign_landing_url") })
    }).collect()
}
/// Bỏ tư liệu của quân đội Sài Gòn cũ: không bao giờ hợp với poster của người dùng.
fn ours(e: &V) -> bool { let t = e.s("ten").to_lowercase(); !["south viet", "arvn", "saigon army", "army of the republic of viet"].iter().any(|k| t.contains(k)) }
/// Câu tìm rộng dần: đủ chữ, rồi bỏ các chữ chỉ tả kiểu tệp.
fn wider(q: &str) -> Vec<String> {
    const EXTRA: [&str; 14] = ["flat", "artwork", "art", "design", "complete", "full", "file", "image", "digital", "print", "graphic", "high", "quality", "template"];
    let w: Vec<&str> = q.split_whitespace().collect();
    let core: Vec<&str> = w.iter().copied().filter(|x| !EXTRA.contains(&&*x.to_lowercase())).collect();
    let mut o = vec![w.join(" ")];
    if !core.is_empty() && core.len() < w.len() { o.push(core.join(" ")) }
    if core.len() > 3 { o.push([core[0], core[core.len() - 2], core[core.len() - 1]].join(" ")) }
    o
}
fn escape(q: &str) -> String { q.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect() }
/// Tìm mẫu mới theo ý người dùng, tải về `Pictures\Galoa\tai-ve` rồi bày ra bảng ảnh.
fn fetch_new(q: &str, page: i64) -> Result<(String, Vec<String>), String> {
    if q.trim().is_empty() { return Err("query is empty".into()) }
    let tag = fold(&slug(q)).chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(24).collect::<String>();
    let to = env::temp_dir().join(format!("galoa-tim-{}.json", std::process::id()));
    let ask = |url: &str| { let v = if pull(url, &to, "10") { fs::read_to_string(&to).ok().and_then(|t| parse(&t)) } else { None }; let _ = fs::remove_file(&to); v.filter(|v| !v.has("error")) };
    let mut up = false;
    let mut l = vec![];
    if let Some(v) = ask(&format!("https://commons.wikimedia.org/w/api.php?action=query&format=json&generator=search&gsrnamespace=6&gsrlimit=20&gsroffset={}&gsrsearch={}&prop=imageinfo&iiprop=url%7Csize%7Cmime%7Cextmetadata&iiextmetadatafilter=LicenseShortName%7CArtist&iiurlwidth=1280", (page - 1).clamp(0, 9) * 20, escape(&format!("{} filetype:bitmap", q.trim())))) { up = true; l = found(&v, &tag); l.retain(ours) }
    // Wikimedia bận hoặc không có thì sang Openverse, tìm rộng dần.
    if l.is_empty() { for (i, w) in wider(q).iter().enumerate() {
        if i > 0 { thread::sleep(std::time::Duration::from_secs(1)) }
        if let Some(v) = ask(&format!("https://api.openverse.org/v1/images/?q={}&license=cc0,pdm,by,by-sa&page_size=20&mature=false&page={}", escape(w), page.clamp(1, 10))) { up = true; l = found_too(&v, &tag); l.retain(ours); l.truncate(6) }
        if !l.is_empty() { break }
    } }
    if !up { return Err("Both picture sites are busy or the network is down. Tell the user so, and offer the samples in the library meanwhile (`library` show=true)".into()) }
    if l.is_empty() { return Err("Nothing usable. Try 2-3 plain English words, or another idea".into()) }
    // Mỗi lần ba ảnh, để không dồn dập vào kho.
    let mut ok = vec![];
    for part in l.chunks(3) { ok.extend(thread::scope(|s| part.iter().map(|e| s.spawn(|| { let to = home().join(e.s("o")); to.is_file() || pull(e.s("url"), &to, "20") })).collect::<Vec<_>>().into_iter().map(|t| t.join().unwrap_or(false)).collect::<Vec<_>>())) }
    let l: Vec<&V> = l.iter().zip(ok).filter(|x| x.1).map(|x| x.0).collect();
    if l.is_empty() { return Err("Could not download the samples. Check the network".into()) }
    let note = home().join("tai-ve").join("NGUON.txt");
    let mut all = fs::read_to_string(&note).unwrap_or_default();
    for e in &l { if !all.contains(e.s("o")) { all += &format!("{} | {} | {}\r\n", e.s("o"), e.s("mo_ta"), e.s("nguon")) } }
    let _ = fs::write(note, all);
    gallery(&l, "New samples found on the web and saved. They may be placed; prefer CC0 or Public domain ones. For Vietnamese army, police or militia posters: many results show FOREIGN soldiers or the old southern army; read the name and look at the uniform, and never use such a photo. Never print credits on the image: sources are kept in tai-ve/NGUON.txt; if a placed photo is not CC0 or Public domain, tell the user its author and licence in one short phrase. Not what the user wants: ask one short question about what to change, then `download` again with other words or the next page.\nLOOK at the sheet before answering. If the user wants whole flat posters, only count pictures where the poster fills the frame; a photo of a poster on a wall, in a street or in a frame does not count: say plainly which numbers fit, and if none does, show the poster samples of the library (`library` show=true).\n", true)
}
/// Ngắt dòng ở chỗ trống, mỗi dòng khoảng `n` chữ cái; dòng ngắn thì thêm khoảng trắng cứng để các chú thích cùng cỡ chữ.
fn lines(s: &str, n: usize) -> String {
    let mut o = vec![String::new()];
    for w in s.split(' ') {
        let l = o.last_mut().unwrap();
        if !l.is_empty() && l.chars().count() + 1 + w.chars().count() > n { o.push(w.into()) } else { if !l.is_empty() { l.push(' ') } l.push_str(w) }
    }
    let pad = "\u{a0}".repeat(n.saturating_sub(o[0].chars().count()) / 2);
    o[0] = format!("{pad}{}{pad}", o[0]);
    if o.len() == 1 { o.push("\u{a0}".into()) }
    o.join("\n")
}
/// Bày tối đa 6 mẫu có đánh số lên một tấm để người dùng xem ở bảng ảnh. Luôn ghi đè một tệp nên không để lại rác.
fn gallery(hit: &[&V], lead: &str, see: bool) -> Result<(String, Vec<String>), String> {
    const NAME: &str = "mau-tham-khao";
    let num = |v: &V| if let V::Num(n) = v { *n as f64 } else { 0.0 };
    let able: Vec<&V> = hit.iter().copied().filter(|e| (e.has("o") || plain(e.s("tep"))) && num(e.get("w")) > 0.0 && num(e.get("h")) > 0.0).take(6).collect();
    let have: Vec<bool> = thread::scope(|s| able.iter().map(|e| s.spawn(|| e.has("o") || big(e.s("tep")))).collect::<Vec<_>>().into_iter().map(|t| t.join().unwrap_or(false)).collect());
    let got: Vec<&V> = able.into_iter().zip(have).filter(|x| x.1).map(|x| x.0).collect();
    let path = |e: &V| if e.has("o") { e.s("o").to_string() } else { format!("tu-lieu/{}", e.s("tep")) };
    let mut o = String::new();
    for e in hit.iter().filter(|e| e.s("tep").is_empty() && !e.has("o")) { o += &format!("Note, no picture - {}: {}\n", e.s("ten"), e.s("mo_ta")) }
    if got.is_empty() { return if o.is_empty() { Err("Nothing matches. Try other Vietnamese words".into()) } else { Ok((o, vec![])) } }
    let (cols, rows) = (got.len().min(3), got.len().div_ceil(3));
    // Phiên riêng để không đụng ảnh đang làm dở.
    let (mut c, mut items) = (Craft::start()?, vec![]);
    c.call("doc.new", obj! { "width" => cols as f64 * 400.0 + 20.0, "height" => rows as f64 * 500.0 + 20.0, "background" => "#ffffff" })?;
    for (i, e) in got.iter().enumerate() {
        let (x, y) = ((i % 3) as f64 * 400.0 + 20.0, (i / 3) as f64 * 500.0 + 20.0);
        let k = (380.0 / num(e.get("w"))).min(400.0 / num(e.get("h")));
        c.call("doc.place", obj! { "path" => path(e), "center" => vec![V::from(x + 190.0), V::from(y + 200.0)], "scale" => k * 100.0 })?;
        fit(&mut c, false, &obj! { "text" => lines(&format!("{}. {}", i + 1, e.s("ten")), 32), "box" => vec![V::from(x), V::from(y + 408.0), V::from(380.0), V::from(68.0)], "color" => "#1f2328", "weight" => 600, "align" => "center" }, &mut items)?;
        o += &format!("{}. {}: {} [file: {}]\n", i + 1, e.s("ten"), e.s("mo_ta"), path(e));
    }
    for x in ["png", "pcraft"] { c.call("doc.save", obj! { "path" => format!("{NAME}.{x}") })?; }
    // Tấm mẫu dạng JPG nhỏ cho AI nhìn.
    let mut pic = vec![];
    if see { let n = format!("~$galoa-xem-{}.jpg", std::process::id()); if c.call("doc.save", obj! { "path" => n.as_str() }).is_ok() { if let Ok(b) = fs::read(home().join(&n)) { pic.push(b64(&b)) } } let _ = fs::remove_file(home().join(n)); }
    Ok((format!("{SAVED}{}\nThe user now sees these numbered samples beside the chat. Answer with a short numbered list of their names and offer to make one in that style.\n{lead}{o}", home().join(format!("{NAME}.png")).display()), pic))
}
/// Chữ thường, bỏ dấu câu, tách từ.
fn words(s: &str) -> Vec<String> { s.to_lowercase().split(|c: char| !c.is_alphanumeric() && c != '/').filter(|w| !w.is_empty()).map(String::from).collect() }
/// Bỏ dấu tiếng Việt của một từ viết thường.
fn fold(s: &str) -> String {
    const T: [(&str, char); 7] = [("àáảãạăằắẳẵặâầấẩẫậ", 'a'), ("èéẻẽẹêềếểễệ", 'e'), ("ìíỉĩị", 'i'), ("òóỏõọôồốổỗộơờớởỡợ", 'o'), ("ùúủũụưừứửữự", 'u'), ("ỳýỷỹỵ", 'y'), ("đ", 'd')];
    s.chars().map(|c| if c.is_ascii() { c } else { T.iter().find(|t| t.0.contains(c)).map_or(c, |t| t.1) }).collect()
}
const SKIP: [&str; 16] = ["có", "mẫu", "nào", "ảnh", "hình", "của", "và", "về", "cho", "các", "những", "một", "với", "kho", "poster", "làm"];
/// Các mục khớp nhất: trúng trong tên đáng ba lần trúng ở nhãn, từ hiếm đáng hơn từ mục nào cũng có, hai từ đi liền nhau được cộng thêm. Câu hỏi không dấu thì so không dấu. `tight`: có mục trúng đủ mọi từ thì chỉ lấy những mục đó.
fn pick<'a>(all: &'a [V], q: &str, tight: bool) -> Vec<&'a V> {
    let bare = q.is_ascii();
    let cut = |s: &str| -> Vec<String> { let w = words(s); if bare { w.iter().map(|w| fold(w)).collect() } else { w } };
    let mut ask = words(q);
    if ask.iter().any(|w| !SKIP.contains(&w.as_str())) { ask.retain(|w| !SKIP.contains(&w.as_str())) }
    let bag: Vec<(Vec<String>, Vec<String>)> = all.iter().map(|e| (cut(e.s("ten")), cut(&format!("{} {}", e.get("nhan").list().iter().map(|t| t.str()).collect::<Vec<_>>().join(" "), e.s("mo_ta"))))).collect();
    let (mut score, mut full) = (vec![0f32; all.len()], vec![0usize; all.len()]);
    let rare = |n: usize| (all.len() as f32 / n.max(1) as f32 + 1.0).ln();
    for w in &ask {
        let r = rare(bag.iter().filter(|b| b.0.contains(w) || b.1.contains(w)).count());
        for ((s, f), b) in score.iter_mut().zip(&mut full).zip(&bag) {
            let k = if b.0.contains(w) { 3.0 } else if b.1.contains(w) { 1.0 } else { continue };
            *s += r * k; *f += 1;
        }
    }
    for two in ask.windows(2) {
        let near = |b: &[String]| b.windows(2).any(|x| x == two);
        let hit: Vec<f32> = bag.iter().map(|b| if near(&b.0) { 3.0 } else if near(&b.1) { 1.0 } else { 0.0 }).collect();
        let r = rare(hit.iter().filter(|h| **h > 0.0).count());
        for (s, h) in score.iter_mut().zip(hit) { *s += r * h }
    }
    let best = score.iter().copied().fold(0.0, f32::max);
    let whole = tight && ask.len() > 1 && full.contains(&ask.len());
    let mut o: Vec<usize> = (0..all.len()).filter(|i| score[*i] > 0.0 && if whole { full[*i] == ask.len() } else { score[*i] >= best * if tight { 0.6 } else { 0.45 } }).collect();
    o.sort_by(|a, b| score[*b].total_cmp(&score[*a]));
    o.into_iter().take(8).map(|i| &all[i]).collect()
}
/// Nơi cất ảnh làm ra: `Ảnh\Galoa` của người dùng, kể cả khi đã dời sang OneDrive.
fn home() -> PathBuf {
    #[repr(C)] struct Guid(u32, u16, u16, [u8; 8]);
    #[link(name = "shell32")] extern "system" { fn SHGetKnownFolderPath(id: *const Guid, f: u32, t: *mut u8, out: *mut *mut u16) -> i32; }
    #[link(name = "ole32")] extern "system" { fn CoTaskMemFree(p: *mut u16); }
    static AT: OnceLock<PathBuf> = OnceLock::new();
    AT.get_or_init(|| unsafe {
        let mut p = std::ptr::null_mut();
        let ok = SHGetKnownFolderPath(&Guid(0x33E28130, 0x4E1E, 0x4676, [0x83, 0x5A, 0x98, 0x39, 0x5C, 0x3B, 0xC3, 0xBB]), 0, std::ptr::null_mut(), &mut p) == 0;
        let n = (0..).take_while(|i| ok && *p.add(*i) != 0).count();
        let d = if ok { PathBuf::from(String::from_utf16_lossy(std::slice::from_raw_parts(p, n))) } else { env::temp_dir() };
        CoTaskMemFree(p);
        d.join("Galoa")
    }).clone()
}
fn b64(d: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(d.len() * 4 / 3 + 4);
    for c in d.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 { s.push(if i <= c.len() { T[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' }) }
    }
    s
}
fn clip(s: &str, n: usize) -> String { if s.chars().count() <= n { s.into() } else { s.chars().take(n).chain("…".chars()).collect() } }
const LIBRARY: &str = "Labelled reference library of the Vietnamese army: uniforms, shoulder boards, collar and cap badges, flags, camouflage, propaganda posters, slogans, anniversaries, conference backdrops. ALWAYS use it before drawing anything military or propaganda. Returns notes, small pictures and paths for `place`. Ask for everything you need in ONE call, subjects separated by \";\". It also lists the pictures the user put in the folder; you need no other tool to find files.";
const DOWNLOAD: &str = "Find NEW samples or photos on the web by the user's idea, save them and show up to 6 numbered in the panel. Use when the library has nothing fitting, the user dislikes the samples, or a real photo is needed. Free-licence pictures only.";
const SEARCH: &str = "Find image-editor commands not listed in `execute`. Put all needs in one call.";
/// Skill thiết kế của plugin, bỏ phần khai báo ở đầu tệp.
fn skill() -> String {
    fresh("main/skills/poster/SKILL.md", &base().join("skills").join("poster").join("SKILL.md"));
    let t = fs::read_to_string(base().join("skills").join("poster").join("SKILL.md")).ok().filter(|t| t.len() > 1000).unwrap_or_else(|| SKILL.into()).replace("\r\n", "\n");
    t.strip_prefix("---\n").and_then(|t| t.split_once("\n---\n")).map_or(t.clone(), |t| t.1.trim().into())
}
const EXECUTE: &str = "Make or edit an image (poster, banner, photo) by running commands in order. Returns layer ids, automatic CHECK warnings and a preview. Send the whole design in one call. The file is saved and shown to the user automatically, so do not print its path.
Start with `new` or `open`, else it continues the current image. Each step is {\"command\":\"text\",\"params\":{...}}; `command` must be a name below or from `search`. \"$3\" inside params is the layer made by the 3rd step of this call. px from the top left; boxes are [x,y,width,height]. New layers go on top.
Start every new design with ONE of these two, alone; each builds a finished, correctly ranked design. To change it later send the same command again with all its params; never move its layers by hand.
layout {main:{path,focus:[0..1,0..1] the subject's centre,zoom:1..2.5,rotate},support:{path,flip}?,logo:path,headline:\"2 lines\",sub,tint:\"#hex\"? (grey sky or dull photo),color:\"#hex\"? dark colour behind the words} poster with one large photo. Without main: words only.
stage {title:\"Cuộc thi\",headline:\"2-3 lines\",place:\"Hà Nội, ngày ...\",logos:[{path,name}],emblems:true?,main:path?} wide backdrop (new 2000x1333) for contests, conferences, ceremonies: red silk, sun rays, logos, real soldiers.  emblems = Party emblem and star, only for state or army events. Leave main out for the standard photo.
text {text,box,color,font=Segoe UI,weight=700,align=center|left|right} scales the text to fill the box, never overflowing. ALWAYS use it for text. \\n makes lines. With \"layer\" it replaces that text layer.
words {from:\"7/5/2027\",to:\"7/5/2028\"} changes wording in place, in every text layer holding `from`; colour, font, place stay. ALWAYS use it to change what a finished image says; to \"\" removes the words.
icon {emoji,box} draws any emoji as a big, detailed 3D illustration fitted in the box. Only for cheerful subjects without photos; never for the army, ceremonies or people.
layer.newFillLayer.gradient {from,to,angle=90,style:linear|radial}, or a fade that lets the photo show: {angle:90,stops:[[0,\"#0a2c57\"],[1,\"#0a2c57\"]],transparency:[[0,100],[0.2,100],[0.62,0],[1,0]]} (0 = bottom, 100 = opaque)
shape.create {kind:rect|roundedRect|ellipse|triangle|polygon|star|line|path,rect:[x,y,w,h],radii,sides,starRatio,from:[x,y],to:[x,y],weight,fill:\"#hex\"|{gradient:{stops:[[0,\"#hex\"],[1,\"#hex\"]],angle}}|null,stroke:{width,color},path:{subpaths:[{closed,knots:[[x,y]|{anchor,in,out}]}]}}
layer.setProps {layer,opacity:0..1,blend:Multiply|Screen|Overlay|Soft Light}
layer.layerStyle.dropShadow {layer,color,opacity,distance,size,angle}; layer.layerStyle.outerGlow {layer,color,opacity,size}; layer.layerStyle.stroke {layer,size,color}
type.setStyle {layer,color:\"#hex\"} recolours text; shape.edit {layer,fill:\"#hex\"}
edit.transform {layer,scaleX,scaleY,rotate,dx,dy} (% deg px); layer.moveTo {layer,target,position:above|below}; layer.delete {layer}
place {path,role,width:px,center:[x,y],cut:true?,flip:true?,rotate:deg?,blur:px?} adds a photo from the folder (paths from `library` or `download`). ALWAYS give role: main = the one subject, large, sharpened for you; support = small, blurred for you; background = covers the canvas, blurred; logo = small, sharp. cut removes a plain background. Never blur the main picture; if it FAILED, fix the path, never swap the photo for a drawing; image.imageSize {width,height}; image.crop {x,y,width,height}; image.autoTone {}; layer.removeBackground {}; image.adjustments.brightnessContrast {brightness,contrast}
Fonts safe for Vietnamese: Segoe UI (weight 900 for headlines), Bahnschrift, Inter, Palatino Linotype (elegant), Arial, Times New Roman. No others.
To recolour or change something, resend only the affected steps with the same text and box. CHECK lines must be fixed. An image is finished only when `finish` answers DONE.";

/// Chỉ cho lệnh dựng và sửa ảnh; lệnh đụng tới tệp, cài đặt hay tải về thì không.
fn allowed(id: &str) -> bool {
    let kind = id.split('.').next().unwrap_or("");
    ["layer", "image", "filter", "type", "shape", "select", "edit", "gradient", "path", "paint", "channel", "pattern", "style"].contains(&kind) && !["install", "export", "import", "presets", "smartObjects.replace"].iter().any(|k| id.contains(k))
}

struct Craft { child: Child, stdin: ChildStdin, out: BufReader<ChildStdout>, n: i32 }
impl Drop for Craft { fn drop(&mut self) { let _ = self.child.kill(); let _ = self.child.wait(); } }
impl Craft {
    fn start() -> Result<Craft, String> {
        let dir = home();
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let mut child = Command::new(cli().ok_or("PhotoCraft is not installed")?).arg("serve").arg("--automation-read-root").arg(&dir).arg("--automation-write-root").arg(&dir)
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(0x0800_0000).spawn().map_err(|e| e.to_string())?;
        let (stdin, out) = (child.stdin.take().ok_or("stdin")?, BufReader::new(child.stdout.take().ok_or("stdout")?));
        Ok(Craft { child, stdin, out, n: 0 })
    }
    /// Đóng ảnh cũ, mở ảnh `name` trong thư mục ảnh.
    fn open(&mut self, name: &str) -> Result<(), String> { while self.call("doc.close", obj! {}).is_ok() {} self.call("doc.open", obj! { "path" => name }).map(|_| ()) }
    /// Hình của ảnh đang mở. Đi qua một tệp BMP tạm nên không cần giải nén; tên bắt đầu bằng ~$ thì OneDrive bỏ qua.
    fn picture(&mut self) -> Result<Pic, String> {
        let n = format!("~$galoa-{}.bmp", self.child.id());
        let p = home().join(&n);
        self.call("doc.save", obj! { "path" => n })?;
        let b = fs::read(&p).map_err(|e| e.to_string())?;
        let _ = fs::remove_file(p);
        bmp(&b).ok_or("bad picture".into())
    }
    /// Độ trong suốt từng điểm của ảnh đang mở.
    fn alpha(&mut self) -> Result<Vec<u8>, String> {
        let n = format!("~$galoa-{}.bmp", self.child.id());
        self.call("doc.save", obj! { "path" => n.clone() })?;
        let b = fs::read(home().join(&n)).map_err(|e| e.to_string())?;
        let _ = fs::remove_file(home().join(n));
        let p = bmp(&b).ok_or("bad picture")?;
        if b[28] != 32 { return Err("no transparency".into()) }
        let (at, w, h) = (u32::from_le_bytes(b[10..14].try_into().unwrap()) as usize, p.w as usize, p.h as usize);
        let up = i32::from_le_bytes(b[22..26].try_into().unwrap()) > 0;
        Ok((0..h).flat_map(|y| { let r = at + w * 4 * if up { h - 1 - y } else { y }; (0..w).map(move |x| r + x * 4 + 3) }).map(|i| b[i]).collect())
    }
    fn call(&mut self, method: &str, params: V) -> Result<V, String> {
        self.n += 1;
        writeln!(self.stdin, "{}", obj! { "id" => self.n, "method" => method, "params" => params }.dump()).and_then(|_| self.stdin.flush()).map_err(|e| e.to_string())?;
        let mut l = String::new();
        self.out.read_line(&mut l).map_err(|e| e.to_string())?;
        let v = parse(&l).ok_or("PhotoCraft stopped")?;
        if v.b("ok") { Ok(v.get("result").clone()) } else { let e = v.get("error"); Err(if e.str().is_empty() { e.dump() } else { e.str().into() }) }
    }
}
#[derive(Default)]
struct Tools { craft: Option<Craft>, list: Vec<(String, String, String)>, name: String, items: Vec<Item>, read: bool, saved: Option<Instant>, stamp: Option<SystemTime> , live: bool, split: bool, brief: V, faults: Vec<String>, round: u8, shown: bool }
/// Chữ và hình đã đặt, để tự soát chồng chéo và màu chìm. `r` là trái, trên, phải, dưới; `ink` là màu chữ, None là hình.
struct Item { layer: i64, what: String, r: [f64; 4], ink: Option<u32> }
impl Tools {
    fn craft(&mut self) -> Result<&mut Craft, String> { if self.craft.is_none() { self.craft = Some(Craft::start()?) } Ok(self.craft.as_mut().unwrap()) }
    /// Mở lại ảnh đang làm khi bộ vẽ đã nghỉ, hoặc khi người dùng vừa sửa ở bảng ảnh.
    fn wake(&mut self) -> Result<(), String> {
        let edited = self.stamp.is_some() && stamp(&self.name).is_some_and(|t| Some(t) != self.stamp);
        if self.live && !edited { return Ok(()) }
        let p = format!("{}.pcraft", self.name);
        self.craft()?.open(&p)?;
        (self.live, self.stamp) = (true, stamp(&self.name));
        Ok(())
    }
    fn after_split(&mut self, name: String, a: &V) {
        let said: Vec<&str> = a.get("texts").list().iter().map(|t| t.s("text")).collect();
        (self.stamp, self.saved) = (stamp(&name), Some(Instant::now()));
        // Làm lại cùng một mẫu là vòng sửa kế tiếp, mẫu khác thì đếm lại từ đầu.
        if self.brief.s("sample") != a.s("path") { self.round = 0 }
        (self.name, self.live, self.split, self.shown) = (name, false, true, true);
        self.items.clear();
        self.faults.clear();
        self.brief = obj! { "event" => clip(&said.join(" "), 90), "words" => said.join("; "), "sample" => a.s("path") };
    }
    /// Rảnh thì tắt bộ vẽ cho nhẹ máy; ảnh đã lưu, cần thì `wake` mở lại.
    fn rest(&mut self) { self.craft = None; self.live = false; }
    fn search(&mut self, q: &[V]) -> Result<String, String> {
        if self.list.is_empty() { self.list = self.craft()?.call("engine.commands", obj! {})?.list().iter().filter(|c| allowed(c.s("id"))).map(|c| (c.s("id").into(), c.s("label").into(), c.s("params").into())).collect() }
        let mut o = String::new();
        for q in q.iter().map(|q| q.str()) {
            o += &format!("## {q}\n");
            for c in find(&self.list, q) { o += &format!("{} ({}) {}\n", c.0, c.1, clip(&c.2, 700)) }
        }
        Ok(o)
    }
    fn execute(&mut self, a: &V) -> Result<(String, String), String> {
        // Chưa đọc skill mà đã vẽ thì đưa skill, chưa vẽ gì.
        if a.has("new") && !std::mem::replace(&mut self.read, true) { return Err(format!("Nothing was drawn yet. Read this design skill, then send the design again:\n\n{}", skill())) }
        if a.has("new") {
            // Phải chốt chính, phụ trước khi vẽ.
            if ["event", "main", "support"].iter().any(|k| a.get("brief").s(k).trim().is_empty()) { return Err("Nothing was drawn yet. Add `brief`: {event, unit, main, support, words, sample}. If the user has not seen the question form of the skill and did not give these facts, send the form now instead of drawing; if they skipped it, fill in the defaults yourself".into()) }
            let c = self.craft()?;
            while c.call("doc.close", obj! {}).is_ok() {}
            c.call("doc.new", a.get("new").clone())?;
            self.items.clear();
            self.name = free(&home(), &slug(a.s("name")));
            (self.live, self.split, self.brief, self.round, self.stamp) = (true, false, a.get("brief").clone(), 0, None);
        } else if a.has("open") && slug(Path::new(a.s("open")).file_stem().unwrap_or_default().to_string_lossy().as_ref()) != self.name {
            // Bản còn đủ lớp thì mở bản đó.
            let p = Path::new(a.s("open")).file_name().unwrap_or_default().to_string_lossy().into_owned();
            let own = format!("{}.pcraft", tidy(&p));
            let p = if home().join(&own).is_file() { own } else { p };
            self.craft()?.open(&p)?;
            (self.live, self.split, self.brief, self.round, self.stamp, self.saved) = (true, true, V::Null, 0, None, None);
            if self.name != Path::new(&p).file_stem().unwrap_or_default().to_string_lossy() { self.items.clear() }
            self.name = free(&home(), &slug(Path::new(&p).file_stem().unwrap_or_default().to_string_lossy().as_ref()));
        }
        if self.name.is_empty() { return Err("No image yet: give `new` {width,height} or `open`".into()) }
        // Người dùng vừa sửa ở bảng ảnh thì nạp bản đó rồi mới làm tiếp.
        if !a.has("new") { self.wake()? }
        // Sửa ngay sau khi vẽ thì ghi tiếp vào tệp đó; để lâu mới sửa thì thành bản mới, giữ bản cũ.
        if !a.has("new") && self.saved.is_some_and(|t| t.elapsed().as_secs() > 90) { self.name = free(&home(), stem(&self.name)) }
        // Mở ảnh cũ mà đặt tên mới thì bản cũ giữ nguyên.
        if a.has("open") && !a.s("name").is_empty() && slug(a.s("name")) != self.name { self.name = free(&home(), &slug(a.s("name"))) }
        // Vừa mở ảnh có sẵn: kể các lớp để biết đường mà sửa; chỉ mở thôi thì chưa ghi gì.
        let known = if a.has("open") { list(self.craft()?.call("doc.inspect", obj! {})?.get("layers").list()) } else { String::new() };
        if !known.is_empty() && a.get("steps").list().is_empty() { let see = self.craft()?.call("doc.render", obj! { "maxSide" => 720 })?.s("base64").to_string(); return Ok((format!("Opened. {known}Now send the steps without `open`."), see)) }
        let mut items = std::mem::take(&mut self.items);
        let (name, c) = (self.name.clone(), self.craft()?);
        let (mut made, mut o, mut parts) = (vec![], known, vec![]);
        for (i, s) in a.get("steps").list().iter().enumerate() {
            let (id, p) = (s.s("command"), tame(refs(s.get("params"), &made)));
            let r = if id == "layout" { layout(c, &p, &mut items, &mut parts, &mut o) } else if id == "stage" { stage(c, &p, &mut items, &mut parts) } else if id == "words" { words_to(c, &p) } else if matches!(id, "text" | "icon") { fit(c, id == "icon", &p, &mut items) } else if id == "place" { let mut p = p; let f = inside(p.s("path")); if let Some(f) = f.strip_prefix("tu-lieu/") { big(f); } p.set("path", f); put(c, &p, &mut parts) } else if !allowed(id) { Err("command not allowed".into()) } else { c.call("engine.execute", obj! { "command" => id, "params" => if p == V::Null { obj! {} } else { p } }) };
            match r {
                Ok(r) => {
                    made.push(r.get("layer").clone());
                    if let V::Num(n) = r.get("layer") { o += &format!("{}: layer {n}{}\n", i + 1, if r.has("boundsLTRB") { format!(" bounds {}", r.get("boundsLTRB").dump()) } else { String::new() }) }
                }
                Err(e) => { made.push(V::Null); o += &format!("{}: {id} FAILED: {}\n", i + 1, clip(&e, 400)) }
            }
        }
        // Hỏng hết thì đừng lưu tấm trắng.
        if !made.is_empty() && o.lines().filter(|l| l.contains(" FAILED: ")).count() == made.len() { self.items = items; return Err(o) }
        // PNG để dùng, .pcraft để sửa tiếp.
        for x in ["png", "pcraft"] { c.call("doc.save", obj! { "path" => format!("{name}.{x}") })?; }
        let see = c.call("doc.render", obj! { "maxSide" => 720 })?.s("base64").to_string();
        let doc = c.call("doc.inspect", obj! {})?;
        let c2 = doc.clone();
        let mut bad = ranks(&parts, &doc, a.has("new"));
        bad.extend(check(doc, &mut items, &c.picture()?));
        self.items = items;
        (self.saved, self.stamp, self.shown) = (Some(Instant::now()), stamp(&name), false);
        // Chỉ giữ lỗi về vai chính, phụ và lệnh hỏng; lỗi bố cục được đo lại lúc chốt.
        self.faults = o.lines().filter(|l| l.contains(" FAILED: ")).map(|l| clip(l, 160)).chain(ranks(&parts, &c2, a.has("new"))).collect();
        let done = bad.is_empty() && self.faults.is_empty();
        for b in bad { o += &format!("CHECK: {b}\n") }
        let see = if done { self.shown = true; o += &chot::ask(&self.brief.s("words").replace(';', " |")); self.craft()?.call("doc.render", obj! { "maxSide" => 1100 })?.s("base64").to_string() } else { see };
        if !done { o += "Fix these in one `execute`.\n" }
        Ok((format!("{SAVED}{}\n{o}", home().join(format!("{name}.png")).display()), see))
    }
}
/// Bỏ số thứ tự bản ở cuối tên (`-2`), nhưng ngày tháng trong tên thì giữ.
fn stem(n: &str) -> &str {
    match n.rsplit_once('-') { Some((b, k)) if k.len() < 3 && k.parse::<u32>().is_ok_and(|k| k > 1) && home().join(format!("{b}.png")).is_file() => b, _ => n }
}
fn run(c: &mut Craft, id: &str, p: V) -> Result<V, String> { c.call("engine.execute", obj! { "command" => id, "params" => p }) }
/// Đổi câu chữ ngay trong lớp cũ: màu, phông, cỡ, chỗ đứng giữ nguyên.
fn words_to(c: &mut Craft, p: &V) -> Result<V, String> {
    let (from, to) = (p.s("from").trim(), p.s("to").trim());
    if from.is_empty() { return Err("`words` needs from and to".into()) }
    let doc = c.call("doc.inspect", obj! {})?;
    let l: Vec<(V, String)> = doc.get("layers").list().iter().filter(|l| l.s("kind") == "Type").map(|l| (l.get("id").clone(), l.at("text.text").str().to_string())).collect();
    let (mut last, mut n) = (V::Null, 0);
    for (id, t) in &l {
        let new = if t.contains(from) { t.replace(from, to) } else if t.replace('\n', " ") == from { to.to_string() } else { continue };
        if new.trim().is_empty() { run(c, "layer.delete", obj! { "layer" => id.clone() })?; } else { run(c, "type.edit", obj! { "layer" => id.clone(), "text" => new })?; }
        (last, n) = (id.clone(), n + 1);
    }
    if n == 0 { return Err(format!("no text layer holds \"{from}\". The words are: {}", l.iter().map(|x| x.1.replace('\n', " ")).collect::<Vec<_>>().join(" | "))) }
    Ok(obj! { "layer" => last })
}
/// Các lớp của ảnh, trên cùng trước.
fn list(l: &[V]) -> String {
    let mut o = String::from("Layers, top first:\n");
    for l in l { o += &format!("layer {} {} {} [x,y,w,h]={}\n", l.get("id").dump(), l.s("kind"), if l.s("kind") == "Type" { l.at("text.text").dump() } else { l.get("name").dump() }, l.get("bounds").dump()) }
    o
}
fn four(v: &V) -> Option<[f64; 4]> { let a: Vec<f64> = v.list().iter().filter_map(|x| if let V::Num(n) = x { Some(*n) } else { None }).collect(); a.try_into().ok() }
fn color(s: &str) -> u32 { u32::from_str_radix(s.trim_start_matches('#').get(..6).unwrap_or("0"), 16).unwrap_or(0) }
/// Đặt chữ hay hình vừa khít trong ô: đặt thử cỡ 100, đo, rồi đặt lại đúng cỡ và đúng chỗ.
fn fit(c: &mut Craft, icon: bool, p: &V, items: &mut Vec<Item>) -> Result<V, String> {
    let b = four(p.get("box")).filter(|b| b[2] > 0.0 && b[3] > 0.0).ok_or("box must be [x,y,width,height]")?;
    let t = if icon { p.s("emoji") } else { p.s("text") };
    if t.trim().is_empty() { return Err("nothing to draw".into()) }
    let font = if icon { "Segoe UI Emoji" } else if ["Bahnschrift", "Inter", "Palatino Linotype", "Arial", "Times New Roman"].contains(&p.s("font")) { p.s("font") } else { "Segoe UI" };
    let ink = if p.s("color").is_empty() { "#111111" } else { p.s("color") };
    let align = if matches!(p.s("align"), "left" | "right") { p.s("align") } else { "center" };
    let put = |c: &mut Craft, x: f64, y: f64, size: f64, wide: f64| {
        let mut o = obj! { "text" => t, "x" => x, "y" => y, "size" => size, "font" => font, "color" => ink, "align" => align };
        if !icon { o.set("weight", if let V::Num(n) = p.get("weight") { *n } else { 700.0 }); if p.b("italic") { o.set("italic", V::Bool(true)); } if p.b("thick") { o.set("fauxBold", true); } if wide != 1.0 { o.set("horizontalScale", wide * 100.0); } }
        c.call("engine.execute", obj! { "command" => "type.create", "params" => o })
    };
    let first = put(c, 0.0, 0.0, 100.0, 1.0)?;
    let m = four(first.get("boundsLTRB")).ok_or("could not measure the text")?;
    let k = (b[2] / (m[2] - m[0]).max(1.0)).min(b[3] / (m[3] - m[1]).max(1.0)).min(12.9);
    // `stretch`: cao vừa ô rồi bóp hay giãn bề ngang cho bằng ô, để chữ thay vào đúng chỗ chữ cũ.
    let (k, wide) = if p.b("stretch") { let k = (b[3] / (m[3] - m[1]).max(1.0)).min(12.9); (k, (b[2] / ((m[2] - m[0]) * k).max(1.0)).clamp(0.45, 1.7)) } else { (k, 1.0) };
    c.call("engine.execute", obj! { "command" => "layer.delete", "params" => obj! { "layer" => first.get("layer") } })?;
    let (w, h) = ((m[2] - m[0]) * k * wide, (m[3] - m[1]) * k);
    let left = b[0] + match align { "left" => 0.0, "right" => b[2] - w, _ => (b[2] - w) / 2.0 };
    let r = put(c, left - m[0] * k * wide, b[1] + (b[3] - h) / 2.0 - m[1] * k, 100.0 * k, wide)?;
    let at = four(r.get("boundsLTRB")).unwrap_or_default();
    // Bỏ lớp được thay: lớp ghi rõ trong `layer`, hoặc chính chữ, hình đó đang nằm ở cùng chỗ.
    let (what, id) = (clip(&t.replace('\n', " "), 24), if let V::Num(n) = p.get("layer") { *n as i64 } else { -1 });
    let old = |i: &Item| i.layer == id || i.what == what && i.ink.is_none() == icon && i.r[0] < at[2] && at[0] < i.r[2] && i.r[1] < at[3] && at[1] < i.r[3];
    for i in items.iter().filter(|i| old(i)) { let _ = c.call("engine.execute", obj! { "command" => "layer.delete", "params" => obj! { "layer" => i.layer as f64 } }); }
    if id >= 0 && !items.iter().any(|i| i.layer == id) { let _ = c.call("engine.execute", obj! { "command" => "layer.delete", "params" => obj! { "layer" => id as f64 } }); }
    items.retain(|i| !old(i));
    if let V::Num(n) = r.get("layer") { items.push(Item { layer: *n as i64, what, r: at, ink: (!icon).then(|| color(ink)) }) }
    Ok(r)
}
/// Bề rộng mặc định theo vai, tính theo bề rộng khung; None là phủ kín khung.
fn share(role: &str) -> Option<f64> { match role { "main" => Some(1.0), "support" => Some(0.4), "logo" => Some(0.12), _ => None } }
/// Đặt ảnh theo vai: chính thì to và nét, phụ thì nhỏ và mờ, nền thì phủ kín và mờ, logo thì nhỏ gọn và nét.
fn put(c: &mut Craft, p: &V, parts: &mut Vec<(String, i64, f64)>) -> Result<V, String> {
    let role = p.s("role");
    if role.is_empty() { return c.call("doc.place", p.clone()) }
    if !["main", "support", "background", "logo"].contains(&role) { return Err("role must be main, support, background or logo".into()) }
    let num = |k: &str| if let V::Num(n) = p.get(k) { Some(*n) } else { None };
    let doc = c.call("doc.inspect", obj! {})?;
    let size = |k: &str| if let V::Num(n) = doc.get(k) { *n } else { 0.0 };
    let (fw, fh) = (size("width"), size("height"));
    let mid = [fw / 2.0, fh / 2.0];
    let r = c.call("doc.place", obj! { "path" => p.s("path"), "center" => vec![V::from(mid[0]), V::from(mid[1])], "scale" => 100.0 })?;
    let (id, b) = (r.get("layer").clone(), four(r.get("boundsLTRB")).ok_or("could not measure the picture")?);
    let (w, h) = ((b[2] - b[0]).max(1.0), (b[3] - b[1]).max(1.0));
    let mut go = |id: &str, p: V| c.call("engine.execute", obj! { "command" => id, "params" => p });
    let want = match (num("width"), share(role)) { (Some(x), _) => if role == "logo" { x.min(fw * 0.16) } else { x }, (None, Some(k)) => fw * k, _ => (fw / w).max(fh / h) * w };
    // `cover` là ô phải phủ kín; `focus` là chỗ quan trọng nhất của ảnh, được đưa về giữa ô.
    let cover = four(p.get("cover"));
    // Ảnh xoay thì phóng thêm cho góc không hở.
    let turn = num("rotate").unwrap_or(0.0).to_radians().abs();
    let want = cover.map_or(want, |o| {
        // Vừa phủ kín ô, vừa không phóng quá 125% cho ảnh khỏi vỡ.
        let fill = (o[2] / w).max(o[3] / h) * (turn.cos() + turn.sin()) * 1.008;
        (fill * num("zoom").unwrap_or(1.0).clamp(1.0, 2.5)).min(fill.max(1.25)) * w
    });
    let cut = p.b("cut");
    // Tách nền khi cả ảnh còn nằm trong khung thì mới sạch.
    let first = if cut { (fw / w).min(fh / h).min(1.0) } else { 1.0 };
    if first < 1.0 { go("edit.transform", obj! { "layer" => id.clone(), "scaleX" => first * 100.0, "scaleY" => first * 100.0 })?; }
    if cut { go("layer.removeBackground", obj! { "layer" => id.clone() })?; }
    if role == "main" {
        go("filter.blur.surfaceBlur", obj! { "layer" => id.clone(), "radius" => 5.0, "threshold" => 8.0 })?;
        go("filter.sharpen.unsharpMask", obj! { "layer" => id.clone(), "amount" => 90.0, "radius" => 1.2, "threshold" => 2.0 })?;
    }
    let k = want / (w * first) * 100.0;
    let at = p.get("center").list().iter().filter_map(|x| if let V::Num(n) = x { Some(*n) } else { None }).collect::<Vec<_>>();
    let mut at = if at.len() == 2 { [at[0], at[1]] } else { mid };
    if let Some(o) = cover {
        let f: Vec<f64> = p.get("focus").list().iter().filter_map(|x| if let V::Num(n) = x { Some(n.clamp(0.0, 1.0)) } else { None }).collect();
        for i in 0..2 {
            let long = if i == 0 { want } else { want * h / w };
            let want = o[i] + o[i + 2] / 2.0 + long * (0.5 - f.get(i).copied().unwrap_or([0.5, 0.4][i]));
            at[i] = want.clamp(o[i] + o[i + 2] - long / 2.0, o[i] + long / 2.0);
        }
    }
    go("edit.transform", obj! { "layer" => id.clone(), "scaleX" => if p.b("flip") { -k } else { k }, "scaleY" => k, "rotate" => num("rotate").unwrap_or(0.0), "dx" => at[0] - mid[0], "dy" => at[1] - mid[1] })?;
    if matches!(role, "support" | "background") {
        // Làm mờ cả hình, không chỉ mép: phải chuyển sang điểm ảnh trước.
        go("layer.rasterize.smartObject", obj! { "layer" => id.clone() })?;
        if cut { go("layer.layerMask.apply", obj! { "layer" => id.clone() })?; }
        let soft = num("blur").unwrap_or(fw * 0.0055);
        if soft > 0.0 { go("filter.blur.gaussianBlur", obj! { "layer" => id.clone(), "radius" => soft })?; }
    }
    if let V::Num(n) = &id { parts.push((role.into(), *n as i64, if cover.is_some() { 100.0 } else { want / (w / 100.0) })) }
    Ok(obj! { "layer" => id })
}
/// Màu nền lấy từ phần dưới của ảnh, làm trầm lại cho chữ sáng đọc được.
fn deep(p: &Pic) -> String {
    let (mut s, mut n) = ([0f64; 3], 0.0);
    for y in (p.h * 45 / 100..p.h * 75 / 100).step_by(6) { for x in (0..p.w).step_by(6) { let v = p.px[(y * p.w + x) as usize]; for i in 0..3 { s[i] += (v >> (16 - i * 8) & 255) as f64 } n += 1.0 } }
    let c = s.map(|v| v / n);
    let (hi, lo) = (c.iter().cloned().fold(0.0, f64::max), c.iter().cloned().fold(255.0, f64::min));
    if hi - lo < 14.0 { return "#0f2438".into() }
    let c = c.map(|v| (12.0 + (v - lo) / (hi - lo) * 74.0) as u32);
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}
/// Dựng trọn một poster theo thứ bậc chính, phụ: hình chính lớn và nét, tan vào màu nền ở phía có chữ; hình phụ mờ ở góc; logo ở góc trên.
fn layout(c: &mut Craft, p: &V, items: &mut Vec<Item>, parts: &mut Vec<(String, i64, f64)>, o: &mut String) -> Result<V, String> {
    let doc = c.call("doc.inspect", obj! {})?;
    let size = |k: &str| if let V::Num(n) = doc.get(k) { *n } else { 0.0 };
    let (w, h) = (size("width"), size("height"));
    let file = |v: &V| -> Result<String, String> {
        let f = inside(v.s("path"));
        if let Some(n) = f.strip_prefix("tu-lieu/") { big(n); }
        if home().join(&f).is_file() { Ok(f) } else { Err(format!("no picture `{f}`: take the exact path from `library`; if it is right, the network failed, send the same step again")) }
    };
    let nums = |a: &[f64]| a.iter().map(|x| V::from(*x)).collect::<Vec<V>>();
    if p.s("logo").is_empty() || p.s("logo") == "none" { return Err("give `logo`: the unit's emblem from the library (army in general: tu-lieu/quan-hieu-quan-doi-nhan-dan-viet-nam.png), or \"refused\" only if the user said they want no logo".into()) }
    // Gửi lại `layout` là dựng lại từ đầu trên chính ảnh này.
    let old: Vec<V> = doc.get("layers").list().iter().filter(|l| l.s("name") != "Background").map(|l| l.get("id").clone()).collect();
    for id in old { let _ = run(c, "layer.delete", obj! { "layer" => id }); }
    items.clear();
    let (main, wide) = (p.get("main"), w > h * 1.15);
    let (m, short) = (w.min(h) * 0.067, w.min(h));
    let photo = !main.s("path").is_empty();
    if photo {
        let cover = if wide { [w * 0.34, 0.0, w * 0.66, h] } else { [0.0, 0.0, w, h * 0.77] };
        let mut q = obj! { "path" => file(main)?, "role" => "main", "cover" => nums(&cover) };
        for k in ["focus", "zoom", "rotate"] { if main.has(k) { q.set(k, main.get(k)); } }
        put(c, &q, parts)?;
        if !p.s("tint").is_empty() {
            let r = run(c, "shape.create", obj! { "kind" => "rect", "rect" => nums(&[0.0, 0.0, w, h]), "fill" => p.s("tint") })?;
            run(c, "layer.setProps", obj! { "layer" => r.get("layer").clone(), "blend" => "Soft Light", "opacity" => 0.85 })?;
        }
    }
    let base = if !p.s("color").is_empty() { p.s("color").to_string() } else if photo { deep(&c.picture()?) } else { "#8f1016".into() };
    let stop = |at: f64, v: V| V::Arr(vec![V::from(at), v]);
    let clear = if !photo { vec![stop(0.0, V::from(100.0)), stop(1.0, V::from(100.0))] } else if wide { vec![stop(0.0, V::from(100.0)), stop(0.42, V::from(100.0)), stop(0.7, V::from(0.0)), stop(1.0, V::from(0.0))] } else { vec![stop(0.0, V::from(100.0)), stop(0.28, V::from(100.0)), stop(0.57, V::from(0.0)), stop(1.0, V::from(0.0))] };
    run(c, "layer.newFillLayer.gradient", obj! { "angle" => if wide { 0.0 } else { 90.0 }, "stops" => vec![stop(0.0, V::from(&base)), stop(1.0, V::from(&base))], "transparency" => clear })?;
    let side = p.get("support");
    if !side.s("path").is_empty() {
        let q = obj! { "path" => file(side)?, "role" => "support", "cut" => true, "blur" => 0.0, "width" => w.min(h) };
        let id = put(c, &q, parts)?.get("layer").clone();
        // Cắt sát phần còn thấy rồi mới canh cỡ: rộng 60% cạnh ngắn, mép phải của khung cắt bớt.
        let now = c.call("doc.inspect", obj! {})?;
        let b = now.get("layers").list().iter().find(|l| l.get("id").dump() == id.dump()).and_then(|l| four(l.get("bounds"))).ok_or("support picture is empty")?;
        let k = (short * 0.7 / b[2].max(1.0)).min(h * 0.28 / b[3].max(1.0));
        let flip = side.b("flip");
        let to = [w - b[2] * k / 2.0 + short * 0.1, if wide { h - b[3] * k * 0.42 } else { h * 0.735 - b[3] * k / 2.0 }];
        run(c, "edit.transform", obj! { "layer" => id.clone(), "scaleX" => if flip { -k } else { k } * 100.0, "scaleY" => k * 100.0, "dx" => to[0] - b[0] - b[2] / 2.0, "dy" => to[1] - b[1] - b[3] / 2.0 })?;
        run(c, "filter.blur.gaussianBlur", obj! { "layer" => id, "radius" => short * 0.0055 })?;
    }
    let (head, sub) = if wide { ([m, h * 0.34, w * 0.38, h * 0.3], [m, h * 0.7, w * 0.36, h * 0.042]) } else if photo { ([m, h * 0.755, w * 0.8, h * 0.15], [m, h * 0.925, w - m * 2.0, h * 0.031]) } else { ([m, h * 0.36, w - m * 2.0, h * 0.34], [m, h * 0.76, w - m * 2.0, h * 0.032]) };
    let ink = |k: &str, d: &str| if p.s(k).is_empty() { d.to_string() } else { p.s(k).to_string() };
    let mut end = 0.0;
    for (k, mut b, ink, weight) in [("headline", head, ink("ink", "#FFF3D6"), 900.0), ("sub", sub, ink("accent", "#FFD24A"), 600.0)] {
        if p.s(k).trim().is_empty() { continue }
        // Dòng phụ nằm sát dưới tiêu đề.
        if k == "sub" && end > 0.0 { b[1] = b[1].min(end + h * 0.028) }
        let r = fit(c, false, &obj! { "text" => p.s(k), "box" => nums(&b), "color" => ink, "weight" => weight, "align" => "left" }, items)?;
        end = four(r.get("boundsLTRB")).map_or(0.0, |b| b[3]);
        *o += &format!("{k}: layer {} box {}\n", r.get("layer").dump(), V::Arr(nums(&b)).dump());
    }
    if p.s("logo") != "refused" {
        let r = put(c, &obj! { "path" => file(&obj! { "path" => p.s("logo") })?, "role" => "logo" }, parts)?;
        let now = c.call("doc.inspect", obj! {})?;
        if let Some(b) = now.get("layers").list().iter().find(|l| l.get("id").dump() == r.get("layer").dump()).and_then(|l| four(l.get("bounds"))) {
            // Logo rộng 12% cạnh ngắn, mép trái thẳng với chữ.
            let k = (short * 0.12 / b[2].max(1.0)).min(short * 0.155 / b[3].max(1.0));
            run(c, "edit.transform", obj! { "layer" => r.get("layer").clone(), "scaleX" => k * 100.0, "scaleY" => k * 100.0, "dx" => m - b[0] - b[2] * (1.0 - k) / 2.0, "dy" => m - b[1] - b[3] * (1.0 - k) / 2.0 })?;
        }
    }
    Ok(obj! {})
}
/// Dựng phông sân khấu khổ ngang: nền tia nắng và lụa đỏ, hàng logo, tên chương trình, nội dung, nơi và ngày, ảnh thật ở dưới.
fn stage(c: &mut Craft, p: &V, items: &mut Vec<Item>, parts: &mut Vec<(String, i64, f64)>) -> Result<V, String> {
    const MAIN: &str = "tu-lieu/anh-that-doi-danh-du-ba-quan-chung-voi-quan-ky.jpg";
    let doc = c.call("doc.inspect", obj! {})?;
    let size = |k: &str| if let V::Num(n) = doc.get(k) { *n } else { 0.0 };
    let (w, h) = (size("width"), size("height"));
    if w < h * 1.3 { return Err("stage is a wide backdrop: use new {width:2000,height:1333}, or `layout` for a tall poster".into()) }
    if p.s("title").is_empty() || p.s("headline").is_empty() { return Err("give `title` (short, like Cuộc thi, Hội nghị) and `headline`".into()) }
    let get = |f: &str| -> Result<String, String> { let f = inside(f); if let Some(n) = f.strip_prefix("tu-lieu/") { big(n); } if home().join(&f).is_file() { Ok(f) } else { Err(format!("no picture `{f}`: take the exact path from `library`; if it is right, the network failed, send the same step again")) } };
    let main = if p.s("main").is_empty() { MAIN } else { p.s("main") };
    // Tách nền chỉ sạch với ảnh đã thử; ảnh khác dễ mất áo, chỉ còn mặt.
    if main.starts_with("tu-lieu/") && !index()?.iter().any(|e| main.ends_with(e.s("tep")) && !e.s("tep").is_empty() && e.get("nhan").list().iter().any(|t| t.str() == "tách nền được")) { return Err(format!("`{main}` cannot be cut out cleanly. Leave `main` out to use {MAIN}, or pick one labelled \"tách nền được\"")) }
    // Lấy đủ hình trước rồi mới xoá, vẽ.
    let (back, silk, main) = (get("tu-lieu/phong-nen-lua-do-tia-nang.jpg")?, get("tu-lieu/phong-lua-do-vat-day.png")?, get(main)?);
    let mut logos = vec![];
    for l in p.get("logos").list().iter().take(3) { let f = get(l.s("path"))?; logos.push((f, l.s("name"))) }
    // Đặt ảnh cho vừa đúng ô [trái, trên, rộng, cao]; `fill` thì kéo cho đầy ô (chỉ dùng cho nền, lụa).
    let lay = |c: &mut Craft, f: &str, b: [f64; 4], fill: bool| -> Result<V, String> {
        let r = c.call("doc.place", obj! { "path" => f, "center" => vec![V::from(b[0] + b[2] / 2.0), V::from(b[1] + b[3] / 2.0)], "scale" => 100.0 })?;
        let m = four(r.get("boundsLTRB")).ok_or("could not measure the picture")?;
        let (x, y) = (b[2] / (m[2] - m[0]).max(1.0) * 100.0, b[3] / (m[3] - m[1]).max(1.0) * 100.0);
        run(c, "edit.transform", obj! { "layer" => r.get("layer").clone(), "scaleX" => if fill { x } else { x.min(y) }, "scaleY" => if fill { y } else { x.min(y) } })?;
        Ok(r.get("layer").clone())
    };
    for l in doc.get("layers").list().iter().filter(|l| l.s("name") != "Background") { let _ = run(c, "layer.delete", obj! { "layer" => l.get("id").clone() }); }
    items.clear();
    lay(c, &back, [0.0, 0.0, w, h], true)?;
    if p.b("emblems") {
        lay(c, &get("tu-lieu/bua-liem-vang.png")?, [w * 0.022, h * 0.035, h * 0.12, h * 0.12], false)?;
        run(c, "shape.create", obj! { "kind" => "star", "rect" => vec![V::from(w * 0.978 - h * 0.12), V::from(h * 0.035), V::from(h * 0.12), V::from(h * 0.114)], "sides" => 5, "starRatio" => 0.382, "fill" => "#ffde00" })?;
    }
    put(c, &obj! { "path" => main, "role" => "main", "cut" => true, "width" => w * 0.88, "center" => vec![V::from(w * 0.85), V::from(h * 0.632)] }, parts)?;
    lay(c, &silk, [0.0, h - w * 0.1533, w, w * 0.1533], true)?;
    let n = logos.len() as f64;
    for (i, (f, name)) in logos.iter().enumerate() {
        let x = w * (0.5 + (i as f64 - (n - 1.0) / 2.0) * 0.2);
        lay(c, f, [x - h * 0.09, h * 0.03, h * 0.18, h * 0.13], false)?;
        if !name.is_empty() { fit(c, false, &obj! { "text" => *name, "box" => vec![V::from(x - w * 0.09), V::from(h * 0.172), V::from(w * 0.18), V::from(h * 0.026)], "color" => "#7a0a10", "weight" => 800 }, items)?; }
    }
    for (k, b, ink, line, font) in [("title", [0.27, 0.225, 0.46, 0.13], "#c40d16", 0.0055, "Palatino Linotype"), ("headline", [0.15, 0.385, 0.66, 0.155], "#1b2c86", 0.004, "Bahnschrift"), ("place", [0.06, 0.635, 0.3, 0.036], "#1b2c86", 0.0025, "Segoe UI")] {
        if p.s(k).trim().is_empty() { continue }
        let r = fit(c, false, &obj! { "text" => p.s(k), "box" => vec![V::from(b[0] * w), V::from(b[1] * h), V::from(b[2] * w), V::from(b[3] * h)], "color" => ink, "weight" => if k == "place" { 700.0 } else { 900.0 }, "font" => font, "italic" => V::Bool(k != "headline") }, items)?;
        run(c, "layer.layerStyle.stroke", obj! { "layer" => r.get("layer").clone(), "size" => (h * line).round(), "color" => "#ffffff", "position" => "outside" })?;
        if k == "title" { run(c, "layer.layerStyle.dropShadow", obj! { "layer" => r.get("layer").clone(), "color" => "#5a0a10", "opacity" => 55.0, "distance" => (h * 0.008).round(), "size" => (h * 0.008).round(), "angle" => 120.0 })?; }
    }
    Ok(obj! {})
}
/// Thứ bậc giữa các hình: phải có đúng một hình chính, hình phụ phải nhỏ hơn hẳn, ảnh chính không bị phóng tới vỡ.
fn ranks(parts: &[(String, i64, f64)], doc: &V, new: bool) -> Vec<String> {
    let mut o = vec![];
    if parts.is_empty() { return o }
    let size = |k: &str| if let V::Num(n) = doc.get(k) { *n } else { 0.0 };
    let (fw, fh) = (size("width"), size("height"));
    let area = |id: i64| doc.get("layers").list().iter().find(|l| matches!(l.get("id"), V::Num(n) if *n as i64 == id)).and_then(|l| four(l.get("bounds"))).map_or(0.0, |b| ((b[0] + b[2]).min(fw) - b[0].max(0.0)).max(0.0) * ((b[1] + b[3]).min(fh) - b[1].max(0.0)).max(0.0));
    let main: Vec<_> = parts.iter().filter(|p| p.0 == "main").collect();
    if new && main.is_empty() && parts.iter().any(|p| p.0 == "support") { o.push("no picture has role main: decide which one the poster is about".into()) }
    if main.len() > 1 { o.push("two pictures have role main: keep one, make the other support".into()) }
    for m in &main {
        if m.2 > 140.0 { o.push(format!("the main picture (layer {}) is enlarged to {:.0}% and will look soft: use a larger photo or a smaller width", m.1, m.2)) }
        for s in parts.iter().filter(|p| p.0 == "support") { if area(s.1) > area(m.1) * 0.6 { o.push(format!("support picture (layer {}) competes with the main one: make it smaller", s.1)) } }
    }
    o
}
/// Lỗi trình bày mà mã tự đo được: chữ đè chữ hay hình, chữ sát mép, chữ chìm vào nền, tiêu đề nhỏ, khoảng trống lớn.
fn check(doc: V, items: &mut Vec<Item>, pic: &Pic) -> Vec<String> {
    fn walk(v: &V, o: &mut Vec<(i64, [f64; 4])>) { for l in v.list() { if let (V::Num(n), Some(b)) = (l.get("id"), four(l.get("bounds"))) { o.push((*n as i64, [b[0], b[1], b[0] + b[2], b[1] + b[3]])) } walk(l.get("children"), o); walk(l.get("layers"), o) } }
    let mut now = vec![];
    walk(doc.get("layers"), &mut now);
    items.retain_mut(|i| now.iter().find(|n| n.0 == i.layer).map(|n| i.r = n.1).is_some());
    let (px, w, h) = (&pic.px, pic.w, pic.h);
    let (fw, fh) = (w as f64, h as f64);
    let mut o = vec![];
    for (n, a) in items.iter().enumerate() {
        let Some(ink) = a.ink else { continue };
        if a.r[0] < fw * 0.03 || a.r[1] < fh * 0.02 || a.r[2] > fw * 0.97 || a.r[3] > fh * 0.98 { o.push(format!("text \"{}\" (layer {}) is too close to the edge", a.what, a.layer)) }
        for (m, b) in items.iter().enumerate() {
            if m == n || b.ink.is_some() && m < n { continue }
            let (x, y) = (a.r[2].min(b.r[2]) - a.r[0].max(b.r[0]), a.r[3].min(b.r[3]) - a.r[1].max(b.r[1]));
            let area = |r: &[f64; 4]| (r[2] - r[0]) * (r[3] - r[1]);
            if x > 0.0 && y > 0.0 && x * y > 0.04 * area(&a.r).min(area(&b.r)) { o.push(format!("text \"{}\" (layer {}) overlaps \"{}\" (layer {})", a.what, a.layer, b.what, b.layer)) }
            else if b.ink.is_some() && x > 0.0 && y > -fh * 0.009 { o.push(format!("lines \"{}\" (layer {}) and \"{}\" (layer {}) nearly touch: leave at least {:.0} px between them", a.what, a.layer, b.what, b.layer, fh * 0.015)) }
        }
        // Nền quanh chữ: trung bình các điểm khác màu chữ.
        let (mut s, mut c) = ([0u64; 3], 0u64);
        for y in (a.r[1].max(0.0) as u32..(a.r[3].max(0.0) as u32).min(h)).step_by(2) { for x in (a.r[0].max(0.0) as u32..(a.r[2].max(0.0) as u32).min(w)).step_by(2) {
            let v = px[(y * w + x) as usize];
            if (0..3).map(|i| (v >> (i * 8) & 255).abs_diff(ink >> (i * 8) & 255)).sum::<u32>() > 40 { for i in 0..3 { s[i] += (v >> (i * 8) & 255) as u64 } c += 1 }
        } }
        let light = |v: u32| { let f = |i: u32| { let c = (v >> i & 255) as f64 / 255.0; if c < 0.04 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } }; 0.2126 * f(16) + 0.7152 * f(8) + 0.0722 * f(0) + 0.05 };
        let bg = (0..3).map(|i| ((s[i] / c.max(1)) as u32) << (i * 8)).sum::<u32>();
        let (p, q) = (light(ink), light(bg));
        if c == 0 || p.max(q) / p.min(q) < 2.6 { o.push(format!("text \"{}\" (layer {}) has weak contrast with its background #{bg:06x}", a.what, a.layer)) }
    }
    if items.iter().any(|i| i.ink.is_some()) && fw < fh * 1.2 && !items.iter().any(|i| i.ink.is_some() && (i.r[2] - i.r[0] > fw * 0.6 || i.r[3] - i.r[1] > fh * 0.1)) { o.push("the headline is small: give it a box about 85% wide".into()) }
    let mut v: Vec<(f64, f64)> = items.iter().map(|i| (i.r[1], i.r[3])).collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut end = 0.0f64;
    // Khối chữ nằm giữa trang, trên dưới thoáng gần bằng nhau là cố ý.
    let (up, down) = (v.first().map_or(0.0, |x| x.0), fh - v.iter().map(|x| x.1).fold(0.0, f64::max));
    if up.max(down) < up.min(down) * 1.6 { end = up; for x in &mut v { if x.1 >= fh - down - 1.0 { x.1 = fh } } }
    for (a, b) in v.into_iter().chain([(fh, fh)]) { if a - end > fh * 0.17 && !items.is_empty() && flat(pic, end, a) { o.push(format!("empty band from y={end:.0} to y={a:.0}")) } end = end.max(b) }
    o
}
/// Dải ngang này có gần như một màu hoặc chuyển màu đều không; có ảnh thì không phải khoảng trống.
fn flat(p: &Pic, a: f64, b: f64) -> bool {
    let l = |x: u32, y: u32| { let v = p.px[(y * p.w + x) as usize]; ((v >> 16 & 255) * 3 + (v >> 8 & 255) * 6 + (v & 255)) as f64 / 10.0 };
    let (mut far, mut n) = (0, 0);
    for y in (a.max(0.0) as u32..(b as u32).min(p.h)).step_by(8) {
        let row: Vec<f64> = (0..p.w).step_by(8).map(|x| l(x, y)).collect();
        let mid = row.iter().sum::<f64>() / row.len().max(1) as f64;
        far += row.iter().filter(|v| (*v - mid).abs() > 22.0).count();
        n += row.len();
    }
    far * 25 < n
}
/// Dòng đầu của kết quả `execute`; khung chat đọc nó để biết ảnh nằm đâu.
const SAVED: &str = "SAVED ";

/// Lệnh hợp với mấy từ cần tìm nhất: trùng trong mã lệnh được tính hơn trùng trong mô tả.
fn find<'a>(l: &'a [(String, String, String)], q: &str) -> Vec<&'a (String, String, String)> {
    let w: Vec<String> = q.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 1).map(|w| w.into()).collect();
    let mut s: Vec<(i32, &_)> = l.iter().map(|c| {
        let (id, name, p) = (c.0.to_lowercase(), c.1.to_lowercase(), c.2.to_lowercase());
        (w.iter().map(|w| if id == q.to_lowercase() { 99 } else if id.contains(&**w) { 6 } else if name.contains(&**w) { 5 } else if p.contains(&**w) { 1 } else { 0 }).sum::<i32>() * 100 - id.len() as i32, c)
    }).filter(|s| s.0 > 100).collect();
    s.sort_by_key(|s| -s.0);
    s.into_iter().take(4).map(|s| s.1).collect()
}
/// Sửa hai cách ghi sai hay gặp: số lớp nằm trong dấu nháy, và tỉ lệ ghi 0.8 thay cho 80 (%).
fn tame(mut p: V) -> V {
    for k in ["layer", "target"] { if let Ok(n) = p.s(k).parse::<i64>() { p.set(k, n); } }
    for k in ["scaleX", "scaleY"] { if let V::Num(n) = *p.get(k) { if n.abs() <= 3.0 { p.set(k, n * 100.0); } } }
    p
}
/// "$3" thành số của lớp mà bước 3 đã tạo.
fn refs(v: &V, made: &[V]) -> V {
    match v {
        V::Str(s) => s.strip_prefix('$').and_then(|n| n.parse::<usize>().ok()).and_then(|n| made.get(n.wrapping_sub(1))).cloned().unwrap_or_else(|| v.clone()),
        V::Arr(a) => V::Arr(a.iter().map(|v| refs(v, made)).collect()),
        V::Obj(o) => V::Obj(o.iter().map(|(k, v)| (k.clone(), refs(v, made))).collect()),
        _ => v.clone(),
    }
}
/// Đường dẫn tính từ thư mục ảnh: bỏ phần `...\Pictures\Galoa\` nếu AI ghi cả.
fn inside(p: &str) -> String { let p = p.replace('\\', "/"); p.rsplit_once("Galoa/").map_or(p.clone(), |x| x.1.into()).trim_start_matches("./").into() }
/// Tên tệp chỉ gồm chữ thường không dấu lạ, số và gạch.
fn slug(s: &str) -> String {
    let t: String = s.to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect();
    let t = t.split('-').filter(|w| !w.is_empty()).collect::<Vec<_>>().join("-");
    if t.is_empty() { "anh".into() } else { t.chars().take(40).collect() }
}
/// Tên ảnh từ một đường dẫn, bỏ thư mục và đuôi.
fn tidy(f: &str) -> String { Path::new(f).file_stem().unwrap_or_default().to_string_lossy().into_owned() }
fn stamp(name: &str) -> Option<SystemTime> { fs::metadata(home().join(format!("{name}.pcraft"))).and_then(|m| m.modified()).ok() }
/// Không ghi đè ảnh cũ: trùng tên thì thêm số.
fn free(d: &Path, n: &str) -> String { (1..).map(|i| if i == 1 { n.to_string() } else { format!("{n}-{i}") }).find(|n| !["png", "pcraft"].iter().any(|x| d.join(format!("{n}.{x}")).exists())).unwrap() }

/// Điểm ảnh BGRA.
#[derive(Debug, PartialEq)] struct Pic { px: Vec<u32>, w: u32, h: u32 }
/// Đọc BMP không nén 24 hoặc 32 bit.
fn bmp(b: &[u8]) -> Option<Pic> {
    let n = |i: usize| b.get(i..i + 4).map(|x| i32::from_le_bytes(x.try_into().unwrap()));
    if !b.starts_with(b"BM") { return None }
    let (at, w, h, bits) = (n(10)? as usize, n(18)?, n(22)?, n(26)? as u32 >> 16);
    if !(1..=30000).contains(&w) || h == 0 || h.unsigned_abs() > 30000 || !matches!(bits, 24 | 32) { return None }
    let (w, k, up) = (w as usize, bits as usize / 8, h > 0);
    let (h, row) = (h.unsigned_abs() as usize, (w * k + 3) / 4 * 4);
    if b.len() < at + row * h { return None }
    let mut o = Vec::with_capacity(w * h);
    for y in 0..h {
        let r = &b[at + row * if up { h - 1 - y } else { y }..][..w * k];
        o.extend(r.chunks_exact(k).map(|p| {
            // Chỗ trong suốt thì hiện trên nền xám đậm.
            let a = if k == 4 { p[3] as u32 } else { 255 };
            let m = |c: u8| (c as u32 * a + 0x30 * (255 - a)) / 255;
            0xff00_0000 | m(p[2]) << 16 | m(p[1]) << 8 | m(p[0])
        }));
    }
    Some(Pic { px: o, w: w as u32, h: h as u32 })
}
/// Máy chủ công cụ: mỗi dòng vào là một yêu cầu JSON-RPC, mỗi dòng ra là một trả lời.
fn main() {
    let mut t = Tools::default();
    let kind = |k: &str| obj! { "type" => k };
    let any = || obj! { "type" => "object" };
    let step = obj! { "type" => "object", "properties" => obj! { "command" => obj! { "type" => "string", "description" => "e.g. type.create" }, "params" => any() }, "required" => vec![V::from("command"), V::from("params")] };
    let size = obj! { "type" => "object", "description" => "{width,height,background:\"#hex\"}. Poster 1080x1350 unless asked otherwise" };
    let tools = vec![
        obj! { "name" => "skill", "description" => "The design guide (layouts, palettes, type, checks). Read it first for ANY poster request and follow it, including the question form it tells you to send BEFORE drawing.", "inputSchema" => any() },
        obj! { "name" => "library", "description" => LIBRARY, "inputSchema" => obj! { "type" => "object", "properties" => obj! { "query" => obj! { "type" => "string", "description" => "Vietnamese labels, e.g. \"cầu vai đại úy hải quân; cờ hải quân; ngày 22/12\"" }, "mine" => obj! { "type" => "boolean", "description" => "true when the user means pictures on their own computer: samples they kept, posters made before (có gì trong máy, mẫu của tôi, sửa poster hôm trước)" }, "show" => obj! { "type" => "boolean", "description" => "true when the user asks to see or what samples there are (có mẫu nào...): puts up to 6 numbered samples in the panel beside the chat" } }, "required" => vec![V::from("query")] } },
        obj! { "name" => "download", "description" => DOWNLOAD, "inputSchema" => obj! { "type" => "object", "properties" => obj! { "query" => obj! { "type" => "string", "description" => "2-4 plain English words, e.g. \"peach blossom branch\", \"vintage tea poster\"" }, "page" => obj! { "type" => "integer", "description" => "2, 3... for more of the same" } }, "required" => vec![V::from("query")] } },
        obj! { "name" => "split", "description" => "Take a flat picture (a sample poster the user gave) apart into background, details and live text, then put it back together with every piece editable. ALWAYS use it to remake, follow or reword a sample poster. First call: path only; it returns the picture with numbered frames. Second call: texts and details.", "inputSchema" => obj! { "type" => "object", "properties" => obj! { "path" => kind("string"), "name" => obj! { "type" => "string", "description" => "short file name for the result" }, "texts" => obj! { "type" => "array", "items" => any() }, "details" => obj! { "type" => "array", "items" => any() } }, "required" => vec![V::from("path")] } },
        obj! { "name" => "finish", "description" => chot::FINISH, "inputSchema" => obj! { "type" => "object", "properties" => obj! { "look" => obj! { "type" => "object", "description" => "{read, first, faults}, only on the second call" } } } },
        obj! { "name" => "keep", "description" => chot::KEEP, "inputSchema" => obj! { "type" => "object", "properties" => obj! { "path" => kind("string"), "name" => obj! { "type" => "string", "description" => "short Vietnamese title" }, "labels" => obj! { "type" => "array", "items" => kind("string") }, "note" => kind("string") }, "required" => vec![V::from("path"), V::from("name")] } },
        obj! { "name" => "search", "description" => SEARCH, "inputSchema" => obj! { "type" => "object", "properties" => obj! { "queries" => obj! { "type" => "array", "items" => kind("string"), "description" => "English keywords, e.g. [\"motion blur\",\"bevel\"]" } }, "required" => vec![V::from("queries")] } },
        obj! { "name" => "execute", "description" => EXECUTE, "inputSchema" => obj! { "type" => "object", "properties" => obj! { "new" => size, "open" => obj! { "type" => "string", "description" => "file name of an earlier image" }, "name" => obj! { "type" => "string", "description" => "short file name for a new image; with `open`: saves a new copy, the old one stays" }, "brief" => obj! { "type" => "object", "description" => "required with `new`: {event, unit, main: the ONE thing seen first, support: what stays small and soft, words, sample}" }, "steps" => obj! { "type" => "array", "items" => step } }, "required" => vec![V::from("steps")] } },
    ];
    let (tx, rx) = std::sync::mpsc::channel();
    thread::spawn(move || for l in stdin().lock().lines().map_while(Result::ok) { if tx.send(l).is_err() { return } });
    loop {
        let l = match rx.recv_timeout(std::time::Duration::from_secs(40)) { Ok(l) => l, Err(std::sync::mpsc::RecvTimeoutError::Timeout) => { t.rest(); continue } Err(_) => return };
        let Some(q) = parse(&l) else { continue };
        if !q.has("id") { continue }
        let r = match q.s("method") {
            "initialize" => obj! { "protocolVersion" => q.at("params.protocolVersion"), "capabilities" => obj! { "tools" => obj! {} }, "serverInfo" => obj! { "name" => "anh", "version" => env!("CARGO_PKG_VERSION") } },
            "tools/list" => obj! { "tools" => tools.clone() },
            "tools/call" => {
                let a = q.at("params.arguments");
                let r = match q.at("params.name").str() {
                    "skill" => { t.read = true; Ok((skill(), vec![])) }
                    "library" => (if a.b("mine") || chot::all_mine(a.s("query")) { yours(a.s("query"), a.b("show")) } else { library(a.s("query"), a.b("show")) }).map(|(s, l)| (s, l.into_iter().map(|b| { let k = if b.starts_with("iVBOR") { "image/png" } else { "image/jpeg" }; (b, k) }).collect())),
                    "download" => fetch_new(a.s("query"), a.i("page").max(1)).map(|(s, l)| (s, l.into_iter().map(|b| (b, "image/jpeg")).collect())),
                    "split" => split::split(a).map(|(s, b, name)| { if !name.is_empty() { t.after_split(name, a) } (s, b.into_iter().map(|b| (b, "image/png")).collect()) }),
                    "finish" => t.finish(a).map(|(s, l)| (s, l.into_iter().map(|b| (b, "image/png")).collect())),
                    "keep" => chot::keep(a).map(|s| (s, vec![])),
                    "search" => t.search(a.get("queries").list()).map(|s| (s, vec![])),
                    _ => t.execute(a).map(|(s, b)| (s, vec![(b, "image/png")])),
                };
                // PhotoCraft đã tắt thì lần sau mở phiên mới.
                if matches!(&r, Err(e) if e == "PhotoCraft stopped") { t = Tools::default() }
                let (text, see, bad) = match r { Ok((t, s)) => (t, s, false), Err(e) => (e, vec![], true) };
                let mut c = vec![obj! { "type" => "text", "text" => text }];
                for (b, kind) in see { c.push(obj! { "type" => "image", "data" => b, "mimeType" => kind }) }
                obj! { "content" => c, "isError" => bad }
            }
            "ping" => obj! {},
            _ => { println!("{}", obj! { "jsonrpc" => "2.0", "id" => q.get("id"), "error" => obj! { "code" => -32601, "message" => "unknown method" } }.dump()); continue }
        };
        println!("{}", obj! { "jsonrpc" => "2.0", "id" => q.get("id"), "result" => r }.dump());
        let _ = stdout().flush();
    }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn captions_wrap() {
        assert_eq!(lines("1. Tranh cổ động giữ biên cương", 16), "1. Tranh cổ động\ngiữ biên cương");
        assert_eq!(lines("ab", 4), "\u{a0}ab\u{a0}\n\u{a0}");
    }
    #[test] fn finds_by_label() {
        let all = parse(r#"[{"ten":"Cầu vai Đại úy Lục quân","nhan":["cấp hiệu"]},{"ten":"Cầu vai Đại úy Hải quân","nhan":["cấp hiệu"]},{"ten":"Cờ Hải quân","nhan":["cờ"]}]"#).unwrap();
        assert_eq!(pick(all.list(), "cầu vai ĐẠI ÚY hải quân", true)[0].s("ten"), "Cầu vai Đại úy Hải quân");
        assert!(pick(all.list(), "xe tăng", true).is_empty());
        // Trúng đủ từ thì không kéo theo mục gần giống; gõ không dấu vẫn ra.
        assert_eq!(pick(all.list(), "cau vai dai uy hai quan", true).len(), 1);
        assert_eq!(pick(all.list(), "có mẫu cờ nào", true)[0].s("ten"), "Cờ Hải quân");
        assert_eq!(fold("đặc công thuỷ"), "dac cong thuy");
    }
    #[test] fn other_source() {
        let v = parse(r#"{"results":[{"id":"debc2dab-dfa6","title":"File:Poster A.jpg","url":"https://x/a.jpg","license":"by","license_version":"2.0","creator":"An","width":900,"height":600},{"id":"1","title":"B","url":"https://x/b.jpg","license":"by-nd","width":900,"height":600},{"id":"2","title":"C","url":"https://x/c.svg","license":"cc0","width":900,"height":600}]}"#).unwrap();
        let l = found_too(&v, "tra");
        assert_eq!(l.iter().map(|e| (e.s("o"), e.s("ten"), e.s("mo_ta"))).collect::<Vec<_>>(), [("tai-ve/tra-debc2dab.jpg", "Poster A", "CC BY 2.0, by An")]);
        assert_eq!(wider("Vietnamese propaganda poster flat artwork"), ["Vietnamese propaganda poster flat artwork", "Vietnamese propaganda poster"]);
        assert!(!ours(&obj! { "ten" => "1972 - South Vietnamese poster" }) && ours(&obj! { "ten" => "Saigon Propaganda Posters" }));
        assert_eq!(wider("tea poster"), ["tea poster"]);
    }
    /// Tìm thật trên mạng: `cargo test finds_online -- --ignored --nocapture`.
    #[test] #[ignore] fn finds_online() { let r = fetch_new("Vietnamese propaganda poster flat artwork", 1).unwrap(); println!("{}\n{:?}", r.0, r.1.iter().map(|b| b.len()).collect::<Vec<_>>()) }
    #[test] fn new_samples() {
        let v = parse(r#"{"query":{"pages":{"9":{"pageid":9,"index":2,"title":"File:B.jpg","imageinfo":[{"width":900,"mime":"image/jpeg","thumburl":"https://x/b","thumbwidth":900,"thumbheight":600,"extmetadata":{"LicenseShortName":{"value":"CC BY-SA 4.0"},"Artist":{"value":"<a href=\"x\">An  B</a>"}}}]},"5":{"pageid":5,"index":1,"title":"File:A_1.png","imageinfo":[{"width":900,"mime":"image/png","thumburl":"https://x/a","extmetadata":{"LicenseShortName":{"value":"CC0"}}}]},"7":{"pageid":7,"index":3,"title":"File:C.jpg","imageinfo":[{"width":900,"mime":"image/jpeg","thumburl":"https://x/c","extmetadata":{"LicenseShortName":{"value":"Fair use"}}}]}}}}"#).unwrap();
        let l = found(&v, "tra");
        assert_eq!(l.iter().map(|e| (e.s("o"), e.s("ten"), e.s("mo_ta"))).collect::<Vec<_>>(), [("tai-ve/tra-5.png", "A 1", "CC0, by "), ("tai-ve/tra-9.jpg", "B", "CC BY-SA 4.0, by An B")]);
        let e = parse(r#"{"ten":"Tranh cổ động Hải quân","nhan":["biển đảo"]}"#).unwrap();
        assert!(covers(&e, "có mẫu hải quân nào") && covers(&e, "tranh co dong hai quan") && !covers(&e, "mẫu trà sữa trân châu"));
        let e = parse(r#"{"ten":"Cà vạt Dân quân tự vệ","nhan":[]}"#).unwrap();
        assert!(!covers(&e, "mẫu poster quán cà phê"));
        assert_eq!((inside(r"C:\Users\a\Pictures\Galoa\x.jpg"), inside("tu-lieu/y.png"), inside("x.jpg")), ("x.jpg".into(), "tu-lieu/y.png".into(), "x.jpg".into()));
    }
    #[test] fn ranks_the_pictures() {
        let doc = parse(r#"{"width":1000,"height":1000,"layers":[{"id":1,"bounds":[0,0,1000,700]},{"id":2,"bounds":[0,0,900,900]},{"id":3,"bounds":[800,700,600,300]}]}"#).unwrap();
        let p = |r: &str, id| (r.to_string(), id, 100.0);
        assert!(ranks(&[p("main", 1), p("support", 3), p("logo", 2)], &doc, true).is_empty());
        assert_eq!(ranks(&[p("main", 1), p("support", 2)], &doc, true).len(), 1);
        assert_eq!(ranks(&[p("support", 3)], &doc, true).len(), 1);
    }
    #[test] fn built_in_copy_is_whole() {
        assert!(parse(INDEX).unwrap().get("muc").list().len() > 500);
        // Đường dẫn trong ví dụ của skill phải có thật trong kho.
        for p in SKILL.split("tu-lieu/").skip(1) { let f = p.split(['"', '`', ' ', ')']).next().unwrap(); if f.ends_with(".jpg") || f.ends_with(".png") { assert!(INDEX.contains(&format!("\"{f}\"")), "{f}") } }
    }
    #[test] fn sloppy_numbers_are_understood() {
        let v = tame(parse(r#"{"layer":"6","scaleX":0.8,"scaleY":120,"text":"22"}"#).unwrap());
        assert_eq!((v.i("layer"), v.i("scaleX"), v.i("scaleY"), v.s("text")), (6, 80, 120, "22"));
    }
    #[test] fn base_colour_is_dark() { assert_eq!(deep(&Pic { px: vec![0x80a0c0; 6400], w: 80, h: 80 }), "#0c3156"); }
    #[test] fn photos_are_not_empty() {
        let p = |f: fn(u32, u32) -> u32| Pic { px: (0..6400).map(|i| f(i % 80, i / 80) * 0x010101).collect(), w: 80, h: 80 };
        assert!(flat(&p(|_, y| y * 3), 0.0, 80.0) && !flat(&p(|x, _| if x > 50 { 200 } else { 30 }), 0.0, 80.0));
    }
    #[test] fn pieces() {
        assert_eq!(refs(&obj! { "layer" => "$2", "text" => "$5 và $x" }, &[V::Null, V::from(7)]).dump(), obj! { "layer" => 7, "text" => "$5 và $x" }.dump());
        assert_eq!((slug("Khai trương: Quán Cà phê!"), slug("../..")), ("khai-trương-quán-cà-phê".into(), "anh".into()));
        assert!(allowed("shape.create") && allowed("layer.layerStyle.dropShadow") && !allowed("select.subjectModel.install") && !allowed("file.saveAs") && !allowed("prefs.set") && !allowed(""));
        let l = [("filter.blur.motionBlur", "Motion Blur…"), ("filter.blur.blur", "Blur"), ("shape.create", "New Shape Layer")].map(|(a, b)| (a.to_string(), b.to_string(), String::new()));
        assert_eq!(find(&l, "motion blur")[0].0, "filter.blur.motionBlur");
        let mut b = b"BM".to_vec();
        for x in [70u32, 0, 54, 40, 2, 2, 24 << 16 | 1, 0, 16, 0, 0, 0, 0] { b.extend(x.to_le_bytes()) }
        b.extend([1, 2, 3, 4, 5, 6, 0, 0, 7, 8, 9, 10, 11, 12, 0, 0]);
        let p = bmp(&b).unwrap();
        assert_eq!((&p.px[..], p.w, p.h), (&[0xff090807, 0xff0c0b0a, 0xff030201, 0xff060504][..], 2, 2));
        assert_eq!(bmp(&b[..60]), None);
    }
}
