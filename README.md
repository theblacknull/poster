# Poster

Plugin làm poster cho Galoa. Galoa tự tải về ở lần chat đầu tiên, không phải cài gì thêm. Bật tắt trong Cài đặt của Galoa.

- `skills/poster/SKILL.md`: skill thiết kế (bố cục, màu, chữ, cách soát lỗi). AI đọc trước khi vẽ.
- `bin/photocraft-cli.exe.gz`: chương trình xử lý ảnh chạy ngầm, Windows 64 bit. Giải nén ra khoảng 123 MB.
- `bin/vcruntime140.dll`: thư viện chạy của Microsoft mà chương trình trên cần.

Trong ứng dụng khác, skill dùng được như một plugin Claude, nhưng hai công cụ `search` và `execute` nằm trong Galoa.

## Giấy phép

`photocraft-cli.exe` là bản có chỉnh sửa của [PhotoCraft](https://github.com/storytold/photocraft) (MIT hoặc Apache-2.0), không phải do nhóm PhotoCraft làm hay hỗ trợ. Toàn bộ giấy phép nằm trong `giay-phep/`.
