# Trực thăng giấy rơi lâu nhất khi nào?

Một thí nghiệm mô phỏng thời gian rơi của trực thăng giấy, viết lại dựa trên [helicopter3D](https://github.com/ngdvan/helicopter3D). Chương trình thay đổi kích thước, tỷ lệ cánh, định lượng giấy, số kẹp và độ cao thả; sau đó so sánh thời gian rơi giữa các cấu hình.

Phiên bản này chạy mô phỏng đa luồng và ghi kết quả ra JSON, không có giao diện mô phỏng trực quan. Viewer riêng đọc JSON để hiển thị biểu đồ và xuất dữ liệu ra Excel.

## Thí nghiệm

Lưới mặc định gồm 3.564 cấu hình, mỗi cấu hình được mô phỏng 1.000 lượt với seed 0:

| Tham số | Các mức |
| --- | --- |
| `size` | 2, 4, 8 |
| `wing` | 3, 4, 5 |
| `paper` | 60–140 gsm, bước 10 gsm |
| `clips` | 0–3 kẹp |
| `height` | 1–6 m, bước 0,5 m |

Mô hình chỉ xét chuyển động thẳng đứng, bắt đầu từ trạng thái đứng yên. Lực cản phụ thuộc bình phương vận tốc và tăng dần khi cánh quay; hệ số cản và độ trễ quay được thay đổi ngẫu nhiên giữa các lượt. Mỗi kẹp được giả định nặng 0,45 g.

Trong kết quả đã phân tích, ở độ cao 2 m, cấu hình cánh `wing = 5`, giấy 60 gsm, không kẹp có thời gian rơi trung bình **1,9161 ± 0,0314 giây**. Khi không có kẹp, thay đổi `size` gần như không làm thay đổi thời gian rơi; khi có kẹp, kích thước lớn hơn có lợi trong mô hình này.

Đây là kết quả mô phỏng, không phải số đo trên giấy thật. Mô hình không đủ để kết luận trực thăng thật sẽ hoạt động giống như vậy. Xem [kết quả chi tiết và đề xuất kiểm chứng](ket-qua.md).

## Chạy

Cần Rust và Cargo hỗ trợ edition 2024. Từ thư mục gốc:

```bash
cargo run --release -p helicopter -- --out rotorlab.json
```

Lệnh trên chạy lưới mặc định và ghi kết quả vào `rotorlab.json`. Xem các tham số để thay đổi lưới, số lượt và seed:

```bash
cargo run --release -p helicopter -- --help
```

Mở kết quả bằng viewer:

```bash
cargo run --release -p helicopter-viewer -- rotorlab.json
```

Viewer cho phép chọn cấu hình, xem thống kê và biểu đồ phân phối, so sánh thời gian rơi theo độ cao và xuất Excel. Nếu không truyền đường dẫn, viewer tìm `output/fullall.json`; tệp dữ liệu này không có sẵn trong repository.

Có thể xuất Excel không cần mở giao diện, với số thứ tự cấu hình bắt đầu từ 1:

```bash
cargo run --release -p helicopter-viewer -- rotorlab.json --export-xlsx report.xlsx --config 1
```
