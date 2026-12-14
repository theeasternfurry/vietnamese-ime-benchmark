# Vietnamese IME Benchmark

Một dự án benchmark nho nhỏ để so sánh hai thư viện xử lý tiếng Việt. Code được viết với sự hỗ trợ của AI. Code có rác hay không thì mình không quá quan tâm; điều quan trọng hơn là hai thư viện có xử lý nhanh hay không.

- [`vi-rs`](https://github.com/ZeroX-DG/vi-rs)
- [`uvie-rs`](https://github.com/uvie-project/uvie-rs)

## Phạm vi

Dự án này chỉ tập trung so sánh 4 khía cạnh:

1. Telex cơ bản (Basic Telex)
2. Telex phức tạp (Complex Telex)
3. VNI cơ bản (Basic VNI)
4. VNI phức tạp (Complex VNI)

Benchmark này chủ yếu phục vụ việc tham khảo và thảo luận trong quá trình phát triển MimiIME, vì MimiIME hiện chỉ sử dụng chế độ preedit. Do đó, dự án không có mục tiêu đánh giá toàn diện hiệu năng của một bộ gõ tiếng Việt.

## Cách chạy

```sh
cargo test
cargo bench
```

Kết quả benchmark của Criterion được lưu tại `target/criterion/`.

## Lưu ý về phương pháp benchmark

Hai thư viện sử dụng hai mô hình xử lý khác nhau:

- `vi-rs`: sử dụng API xử lý chuỗi theo batch (`transform_buffer`).
- `uvie-rs`: sử dụng API xử lý từng phím (`feed`), sau đó commit từ.

Vì vậy, benchmark so sánh hai thư viện thông qua API công khai mà mỗi thư viện cung cấp, với cùng chuỗi input. Đây không phải phép so sánh thuần túy giữa hai thuật toán trong cùng một mô hình thực thi.

Kết quả nên được xem là số liệu tham khảo về hiệu năng sử dụng thư viện trong thực tế, không phải bằng chứng rằng một thuật toán luôn nhanh hơn thuật toán còn lại.

Dự án cũng có các bài test kiểm tra output để đảm bảo thư viện không được xem là nhanh hơn nếu kết quả chuyển đổi không chính xác. Nếu một mẫu input cho kết quả khác nhau giữa các phiên bản thư viện, cần kiểm tra lại semantics trước khi thay đổi dataset hoặc loại bỏ mẫu đó.

## Khả năng tái lập kết quả

Để kết quả có thể so sánh được, hãy ghi lại:

- CPU và hệ điều hành.
- Phiên bản Rust (`rustc -Vv`).
- Phiên bản dependency trong `Cargo.lock`.
- Build profile và lệnh benchmark.
- Tình trạng tải hệ thống khi chạy benchmark.

Nên chạy trên cùng phần cứng và toolchain khi so sánh các phiên bản. Tránh so sánh trực tiếp kết quả thu được trên các cấu hình phần cứng khác nhau.

## Dataset

Các mẫu input ban đầu được giữ đơn giản, dễ đọc và dễ kiểm tra. Chỉ mở rộng dataset khi thực sự phát hiện thiếu sót trong phạm vi kiểm thử.

Dataset Telex và VNI được giữ riêng biệt để dễ quản lý và đánh giá.

## Môi trường kiểm thử

### Phần cứng

| Thành phần | Thông số |
|---|---|
| CPU | Intel Core i5-1135G7 thế hệ 11 |
| Kiến trúc | x86_64 |
| Số nhân vật lý | 4 |
| Số luồng | 8 |
| Xung nhịp cơ bản | 2.40 GHz |
| Xung nhịp tối đa | 4.20 GHz |
| Bộ nhớ đệm L1d | 192 KiB |
| Bộ nhớ đệm L1i | 128 KiB |
| Bộ nhớ đệm L2 | 5 MiB |
| Bộ nhớ đệm L3 | 8 MiB |

### Phần mềm

| Thành phần | Phiên bản |
|---|---|
| Hệ điều hành | NixOS |
| Kernel | Linux 7.3.8 |
| Kernel configuration | Custom NixOS Kernel |
| Rust | 1.99.1 |
| LLVM | 23.1.5 |
| Benchmark framework | Criterion |

### Kết quả benchmark

Các kết quả được thu thập bằng Criterion với 100 mẫu đo cho mỗi benchmark.

Xem bảng kết quả chi tiết trong phần [Benchmark Results](#RESULTS.md).

### Lưu ý về môi trường

- CPU có thể thay đổi xung nhịp tùy theo tải hệ thống và nhiệt độ.
- Kết quả benchmark có thể dao động giữa các lần chạy.
- Chưa ghi nhận CPU governor và giới hạn tần số tại thời điểm đo.
- Nên sử dụng cùng phần cứng, phiên bản Rust và cấu hình biên dịch khi so sánh các lần benchmark.
