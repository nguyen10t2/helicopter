# Trực thăng giấy bay lâu nhất khi nào?

> **Dữ liệu:** mô phỏng 3.564 cấu hình × 1.000 lần thả = **3.564.000 lượt**  
> **Nguồn:** `output/fullall.json` · `seed = 0`

## Tóm tắt nhanh

- **Bay lâu nhất:** cánh rộng nhất (`wing = 5`), giấy nhẹ nhất (`paper = 60 gsm`), **không dùng kẹp** (`clips = 0`).
- Tại độ cao 2 m, cấu hình tốt nhất bay **1,9161 ± 0,0314 giây**, lâu gấp **2,4 lần** cấu hình tệ nhất (0,7969 giây).
- Tại độ cao 6 m, cấu hình tốt nhất bay **5,6674 ± 0,0946 giây**.
- **Thả càng cao, bay càng lâu**; thời gian tăng gần như tuyến tính với độ cao.
- **Kích thước cánh (size) không ảnh hưởng** khi không có kẹp. Nhưng khi có kẹp, cánh lớn giúp bay lâu hơn rõ rệt.
- Kết quả rất ổn định: **99,87%** khác biệt thời gian bay đến từ cấu hình, chỉ **0,13%** là yếu tố ngẫu nhiên.

---

## 1. Dự đoán ban đầu

Theo lý thuyết, vật rơi chậm khi lực cản không khí lớn và khối lượng nhỏ. Vì vậy trực thăng giấy nên bay lâu hơn khi:

| Thay đổi | Tác động dự kiến |
| :--- | :--- |
| Tăng sải cánh (`wing` 3 → 5) | Cản không khí nhiều hơn → rơi chậm hơn |
| Giảm định lượng giấy (`paper` 140 → 60 gsm) | Nhẹ hơn → rơi chậm hơn |
| Bỏ kẹp giấy (`clips` 3 → 0) | Nhẹ hơn → rơi chậm hơn |
| Thả từ trên cao (`height` 1 → 6 m) | Nhiều thời gian rơi hơn |
| Tăng kích thước (`size` 2 → 8) | Không đổi khi không kẹp; có lợi khi có kẹp nặng |

---

## 2. Cách mô phỏng

Mỗi cấu hình được thả **1.000 lần** với các thông số thay đổi:

- `size`: 2; 4; 8
- `wing`: 3; 4; 5
- `paper`: 60–140 gsm (9 mức)
- `clips`: 0–3 kẹp
- `height`: 1,0–6,0 m (bước 0,5 m)

Các điều kiện cố định: $g = 9,81$, $\rho = 1,225$, bước thời gian 0,005 s, hệ số cản $C_d = 1,35$ (có nhiễu nhỏ), độ trễ cánh 0,13 s.

Để so sánh công bằng giữa các yếu tố, phần phân tích chính cố định độ cao **2,0 m** — vì độ cao chiếm tới **76,09%** khác biệt tổng thể.

---

## 3. Kết quả chính

### So sánh các cặp tiêu biểu (mỗi cấu hình 1.000 lần thả)

| Thay đổi | Cấu hình A → B | Độ biến thiên A | Độ biến thiên B | Kết luận |
| :--- | :--- | :---: | :---: | :--- |
| Cánh rộng hơn | `#1279` → `#2071` | 1,49% | 1,62% | Khác biệt rất rõ |
| Giấy nhẹ hơn | `#1939` → `#1587` | 1,38% | 1,58% | Khác biệt rất rõ |
| Bỏ kẹp (`size = 2`) | `#520` → `#487` | 1,00% | 1,56% | Khác biệt rất rõ |
| **Tăng size khi không kẹp** | `#795` → `#3171` | 1,64% | 1,59% | **Không khác biệt** ($p = 0,158$) |
| **Tăng size khi có 3 kẹp** | `#828` → `#3204` | 1,15% | 1,63% | Khác biệt rất rõ |
| Tốt nhất vs tệ nhất (h = 2 m) | `#388` → `#795` | 0,74% | 1,64% | Khác biệt rất rõ |

### Những điều đáng chú ý

- **Độ biến thiên nhỏ:** hệ số biến thiên (CV) chỉ khoảng **1,5%–1,7%** khi thả từ 4 m trở lên — các lần thả rất nhất quán.
- **Phân phối không phải hình chuông:** kết quả gần phân phối đều hơn là phân phối chuẩn.
- **Yếu tố ảnh hưởng mạnh nhất tại h = 2 m:**

| Yếu tố | Tỷ lệ ảnh hưởng |
| :--- | ---: |
| `size` | 23,95% |
| `clips` | 22,88% |
| `paper` | 20,30% |
| `wing` | 17,68% |
| `size × clips` | 8,82% |

- **Quy luật:** thời gian bay tăng gần như tuyến tính với độ cao ($R^2 \ge 0,999947$). Khi không kẹp, bay lâu hơn khi cánh rộng hơn hoặc giấy nhẹ hơn; `size` gần như không tác dụng ($p = 0,88$).

---

## 4. Kiểm chứng bằng giấy thật

1. **Chuẩn bị mẫu:** cắt 6 mẫu đối chứng bằng giấy 60/70, 80, 120–140 gsm (sai số ±0,5 mm, ±0,01 g), gấp cánh 90°.
2. **Môi trường:** thả trong phòng kín, không gió, ở độ cao 2,0 m và 3,0 m; thả không tạo vận tốc đầu.
3. **Đo thời gian:** mỗi mẫu thả 20–30 lần theo thứ tự ngẫu nhiên; **quay video 120–240 fps** thay vì bấm giờ tay (sai số ≤ 0,01 s).
4. **Phân tích:** dùng kiểm định Welch t-test để kiểm tra thứ tự `wing 5 > 4 > 3`, `paper 60 > 80 > 140`, và so sánh `size 2` với `size 8` khi không kẹp / có 3 kẹp. Thực tế dự kiến biến thiên 4%–10%, phân phối gần chuẩn.
5. **Kiểm tra giới hạn:** quan sát giấy 60 gsm khổ lớn (`size = 8`) xem có bị oằn hoặc cụp cánh không; nếu có, chọn giấy **70–80 gsm** để cánh cứng hơn.
