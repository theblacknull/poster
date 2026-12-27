---
name: poster
description: Thiết kế poster, banner, thiệp, ảnh quảng cáo tiếng Việt. Đọc trước mỗi lần làm ảnh mới.
---

# Skill thiết kế poster

## 1. Quyết trước khi vẽ
- Ghi ra trong đầu: ai xem, họ cần nhớ MỘT điều gì, không khí nào (ấm, sang, vui, trang trọng, trẻ).
- Chỉ dùng thông tin người dùng đưa. Không bịa giá, số điện thoại, địa chỉ, khẩu hiệu có số liệu. Thiếu thì bỏ qua, không để chỗ trống.
- Viết đúng chính tả và đủ dấu tiếng Việt. Tiêu đề 2-5 từ. Mỗi dòng chi tiết một ý.
- Chọn một trong các bố cục ở mục 2, tính xong mọi ô chữ nhật rồi mới gửi. Ô không được chồng nhau, trừ hình nền phía sau.

## 2. Bố cục mẫu (khổ 1080x1350, khổ khác thì đổi theo tỉ lệ)
Lề 70 px. Mỗi ô là [x, y, rộng, cao].

**A. Giữa trang** (khai trương, ăn uống, khuyến mãi)
- Dòng nhỏ trên cùng [240,75,600,44]; tiêu đề [80,140,920,190]
- Vòng tròn nền ellipse [250,370,580,580]; hình chính [320,430,440,440]; 4 hình nhỏ 90-130 px quanh vòng tròn, cách chữ ít nhất 30 px
- Dải màu đậm hết bề ngang rect [0,985,1080,365]; con số ưu đãi [80,1015,920,135]; ngày giờ [80,1180,920,50]; địa chỉ [80,1255,920,42]. Thêm dòng thì nâng dải lên y=930

**B. Lệch trái** (công nghệ, tuyển dụng, khóa học, sự kiện)
- Nửa phải là mảng màu rect [600,0,480,1350]; hình chính [610,380,430,430] đặt trong mảng đó
- Chữ canh trái trong cột [70, ... ,490]: nhãn cao 40, tiêu đề 2-3 dòng cao 330, mô tả cao 110, khung nút bo tròn cao 100 có chữ bên trong, chi tiết ở đáy

**C. Khung viền** (Tết, cưới, lễ, thiệp, trang trọng)
- Nền đậm; viền mảnh roundedRect [45,45,990,1260], fill null, stroke 4 px màu vàng; hình ở 4 góc hoặc hai bên
- Hình chính [390,150,300,300]; dòng dẫn [290,500,500,50]; tiêu đề [130,580,820,230]; gạch mảnh; lời chúc [170,880,740,110]; tên người gửi [290,1130,500,60]

**D. Chữ khổng lồ** (giảm giá, thông báo ngắn)
- Con số hoặc 1-2 từ chiếm [70,330,940,480]; dòng trên cao 80; hình chính 260 px đè nhẹ góc nền, không đè chữ; dải thông tin dưới đáy

Đừng lúc nào cũng dùng A. Đổi bố cục theo nội dung.

## 3. Màu
Một màu nền, một màu đậm cho chữ và mảng, một màu nhấn. Màu nhấn chỉ dùng cho điều quan trọng nhất.
- Cà phê, bánh, nắng: nền #FFF1D6 → #F9C97C, đậm #4A2115, nhấn #E4572E
- Tết, lễ: nền #B3121D → #7A0A14, vàng #FFD66B, kem #FFF3D6
- Công nghệ: nền #0B1437 → #1E2A78, nhấn #35E0C2, chữ #FFFFFF
- Thiên nhiên, sức khỏe: nền #EAF6E3 → #BFE3B4, đậm #17452F, nhấn #F2994A
- Giảm giá, trẻ: nền #FFD400 hoặc #FF4D6D, đậm #1A1A2E, chữ #FFFFFF
- Sang trọng: nền #141414 → #2B2622, vàng đồng #D9B26F, chữ #F5EFE6
- Trẻ em, học đường: nền #DDF3FF → #A7DBFF, đậm #1B3A6B, nhấn #FFB703

Chữ sáng trên nền đậm, chữ đậm trên nền sáng. Cấm chữ kem trên nền kem, vàng trên trắng, đỏ trên xanh lá.

## 4. Chữ
- Tối đa 2 phông. Hiện đại: Segoe UI 900 cho tiêu đề, Segoe UI 600 cho chi tiết. Gọn, kỹ thuật: Bahnschrift. Sang, trang trọng: Palatino Linotype. Chỉ dùng phông trong danh sách an toàn, phông khác vỡ dấu tiếng Việt.
- Ba bậc rõ ràng: tiêu đề lớn gấp 3 lần chi tiết trở lên; ưu đãi hoặc ngày đứng thứ nhì.
- Chi tiết cao ít nhất 40 px mỗi dòng. Các dòng cùng bậc dùng ô cao bằng nhau.
- Giữa hai ô chữ chừa ít nhất 20 px, vì dấu tiếng Việt nhô lên cao.
- Tiêu đề dài hơn 14 chữ cái thì xuống 2 dòng.

## 5. Hình
- Hình chính dùng `icon`, một hình duy nhất, đúng chủ đề, thêm bóng đổ nhẹ (opacity 30, distance 14, size 30).
- Hình phụ 3-6 cái, nhỏ hơn hình chính 3-5 lần, cùng chủ đề, đặt lệch và xoay nhẹ bằng edit.transform rotate -20..20. Không rải kín, không đè chữ, không để ở giữa khoảng trống một mình.
- Sau hình chính có một mảng tròn, hào quang hoặc tia để hình không lơ lửng.
- Không vẽ đồ vật bằng hình khối. Hình khối chỉ để làm nền, dải, khung, nút.
- Người dùng đưa ảnh thật thì ảnh đó là hình chính.

## 6. Soát trước khi báo xong
Nhìn ảnh xem trước như người khó tính:
1. Nhìn 1 giây có hiểu ngay là gì không?
2. Có chữ nào đè nhau, chìm nền, sát mép, quá nhỏ không?
3. Có khoảng trống lớn vô nghĩa, có hình lạc lõng không?
4. Khoảng cách trên dưới giữa các nhóm có đều không?
Có lỗi thì sửa đúng lớp đó một lần, đừng làm lại từ đầu. Trả lời người dùng một câu ngắn.
