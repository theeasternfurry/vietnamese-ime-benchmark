# Kết quả benchmark

Các phép đo được thực hiện bằng Criterion trên môi trường phần cứng và phần mềm đã mô tả ở trên.

## So sánh thời gian xử lý

Đơn vị: microsecond (µs). Thời gian càng thấp thì hiệu năng càng tốt.

| Nhóm | Input | vi-rs | uvie-rs | Chênh lệch |
|---|---|---:|---:|---:|
| Telex cơ bản | `viet` | 2.899 µs | 0.934 µs | 3.11x |
| Telex cơ bản | `tieng` | 3.390 µs | 1.045 µs | 3.24x |
| Telex phức tạp | `nghieng` | 4.110 µs | 1.156 µs | 3.56x |
| Telex phức tạp | `duong` | 6.490 µs | 1.210 µs | 5.36x |
| VNI cơ bản | `viet` | 2.761 µs | 0.965 µs | 2.86x |
| VNI cơ bản | `tieng` | 3.030 µs | 1.114 µs | 2.72x |
| VNI phức tạp | `nghieng` | 3.656 µs | 1.219 µs | 3.00x |
| VNI phức tạp | `duong` | 6.290 µs | 1.127 µs | 5.58x |

## Nhận xét

Trong các trường hợp được kiểm thử, `uvie-rs` có thời gian xử lý thấp hơn `vi-rs` ở cả bốn nhóm benchmark.

Mức chênh lệch dao động từ khoảng 2.72x đến 5.58x. Chênh lệch rõ nhất xuất hiện ở các trường hợp Telex và VNI phức tạp với input `duong`.

Tuy nhiên, cần lưu ý rằng cả hai thư viện đều có thời gian xử lý ở mức microsecond. Vì vậy, dù chênh lệch tương đối khá lớn trên benchmark, sự khác biệt này gần như không thể nhận biết trong trải nghiệm gõ tiếng Việt thông thường.

## Kết luận

Trong phạm vi benchmark hiện tại, `uvie-rs` có lợi thế về tốc độ xử lý so với `vi-rs`.

Tuy nhiên, đây chỉ là kết quả tham khảo dành cho MimiIME, không phải đánh giá toàn diện về hai thư viện. Việc lựa chọn thư viện còn phụ thuộc vào độ chính xác, API, khả năng tích hợp và khả năng bảo trì.

## Ghi chú

- Số liệu sử dụng giá trị trung vị (median) từ kết quả Criterion.
- Hai thư viện sử dụng mô hình xử lý khác nhau: `vi-rs` xử lý theo batch, còn `uvie-rs` xử lý từng phím.
- Kết quả không đại diện cho toàn bộ hiệu năng của một bộ gõ tiếng Việt.
- Các thông số trong cột `Chênh lệch` được tính bằng thời gian của `vi-rs` chia cho thời gian của `uvie-rs`.
- Kết quả có thể thay đổi tùy thuộc vào phần cứng, nhiệt độ CPU và tải hệ thống.
