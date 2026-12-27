# Poster

Plugin làm poster cho Galoa. Bật Poster trong Cài đặt của Galoa là plugin tự tải về, không phải cài gì thêm.

- `skills/poster/SKILL.md`: skill thiết kế (bố cục, màu, chữ, cách soát lỗi). AI đọc trước khi vẽ.
- `bin/poster.exe`: công cụ của plugin, một máy chủ MCP: `skill`, `library` (tìm trong kho), `download` (tìm và tải mẫu mới từ Wikimedia Commons), `split` (tách một ảnh có sẵn thành nền, chi tiết và chữ sửa được rồi ghép lại), `search`, `execute` (tạo và sửa ảnh), `finish` (máy đo rồi mắt nhìn trước khi giao, đạt thì cất vào kho trên máy), `keep` (lưu một ảnh làm mẫu). Mã nguồn ở `cong-cu/`, Rust, không dùng thư viện ngoài.
- `bin/photocraft-cli.exe.gz`: chương trình xử lý ảnh chạy ngầm, Windows 64 bit. Giải nén ra khoảng 123 MB.
- `bin/vcruntime140.dll`: thư viện chạy của Microsoft mà chương trình trên cần.
- `tu-lieu/`: kho ảnh có nhãn để AI tra khi vẽ về Quân đội: cầu vai từng cấp, phù hiệu, cờ, hoạ tiết rằn ri, ảnh người thật, tranh cổ động mẫu, ngày kỷ niệm, phông hội nghị. Có thêm Công an, Dân quân tự vệ, Đoàn thanh niên. Ảnh báo chí chỉ ghi mô tả và bài gốc, không chứa tệp. `index.json` là nhãn, `NGUON.md` ghi tác giả và giấy phép từng ảnh. Công cụ `library` tìm theo nhãn.
- `tts/`: model giọng nói của Live (VieNeu-TTS, Apache-2.0), chia hai phần. Bật Live thì Galoa mới tải.

## Cách plugin làm việc với người dùng

Hỏi 6 câu (sự kiện, đơn vị, mẫu, hình chính, chữ, nơi dùng; bỏ trống thì tự chọn) → chốt chính và phụ → tìm hình trong kho → vẽ → soi lỗi → giao. Lệnh `layout` tự lo thứ bậc: hình chính to và nét, hình phụ nhỏ và mờ, logo gọn ở góc. Kho không có mẫu thì bày mẫu phổ biến, chưa thích thì tải mẫu mới. Poster không in dòng nguồn ảnh; nguồn ảnh tải về nằm ở `Ảnh\Galoa\tai-ve\NGUON.txt`.

Ứng dụng khác dùng được qua MCP: giải nén `photocraft-cli.exe.gz` thành `bin/photocraft-cli.exe` rồi chạy `bin/poster.exe`.

## Giấy phép

`photocraft-cli.exe` là bản có chỉnh sửa của [PhotoCraft](https://github.com/storytold/photocraft) (MIT hoặc Apache-2.0), không phải do nhóm PhotoCraft làm hay hỗ trợ. Toàn bộ giấy phép nằm trong `giay-phep/`.
