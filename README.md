# Poster

Plugin làm poster cho Galoa. Bật Poster trong Cài đặt của Galoa là plugin tự tải về, không phải cài gì thêm.

- `skills/poster/SKILL.md`: skill thiết kế (bố cục, màu, chữ, cách soát lỗi). AI đọc trước khi vẽ.
- `bin/photocraft-cli.exe.gz`: chương trình xử lý ảnh chạy ngầm, Windows 64 bit. Giải nén ra khoảng 123 MB.
- `bin/vcruntime140.dll`: thư viện chạy của Microsoft mà chương trình trên cần.
- `tu-lieu/`: kho ảnh có nhãn để AI tra khi vẽ về Quân đội: cầu vai từng cấp, phù hiệu, cờ, hoạ tiết rằn ri, ảnh người thật, tranh cổ động mẫu, ngày kỷ niệm, phông hội nghị. Có thêm Công an, Dân quân tự vệ, Đoàn thanh niên. Ảnh báo chí chỉ ghi mô tả và bài gốc, không chứa tệp. `index.json` là nhãn, `NGUON.md` ghi tác giả và giấy phép từng ảnh. Công cụ `library` trong Galoa tìm theo nhãn.
- `tts/`: model giọng nói của Live (VieNeu-TTS, Apache-2.0), chia hai phần. Bật Live thì Galoa mới tải.

Trong ứng dụng khác, skill dùng được như một plugin Claude, nhưng các công cụ `library`, `search`, `execute` nằm trong Galoa.

## Giấy phép

`photocraft-cli.exe` là bản có chỉnh sửa của [PhotoCraft](https://github.com/storytold/photocraft) (MIT hoặc Apache-2.0), không phải do nhóm PhotoCraft làm hay hỗ trợ. Toàn bộ giấy phép nằm trong `giay-phep/`.
