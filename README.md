# Vietnamese IME Benchmark

Một dự án benchmark nho nhỏ để so sánh các thư viện xử lý tiếng Việt. Code được viết với sự hỗ trợ của AI. Code có rác hay không thì mình không quá quan tâm; điều quan trọng hơn là các thư viện có xử lý nhanh hay không.

Các thư viện được thử nghiệm:

- [`vi-rs`](https://github.com/ZeroX-DG/vi-rs)
- [`uvie-rs`](https://github.com/uvie-project/uvie-rs)
- [`bamboo-core`](https://github.com/bamboo-vi/bamboo-core)

Dự án cũng thử nghiệm các cách tích hợp Bamboo khác nhau: Rust API, FFI và Parallel.

## Phạm vi

Dự án tập trung so sánh 4 khía cạnh:

1. Telex cơ bản (Basic Telex).
2. Telex phức tạp (Complex Telex).
3. VNI cơ bản (Basic VNI).
4. VNI phức tạp (Complex VNI).

Các implementation được thử nghiệm:

- `vi-rs`: API xử lý chuỗi theo batch.
- `uvie-rs`: API xử lý từng phím.
- `bamboo-core`: Rust API tuần tự.
- `bamboo-core FFI`: xử lý thông qua FFI.
- `bamboo-core Parallel`: xử lý batch song song.
- `bamboo-core FFI + Parallel`: cấu hình kết hợp các feature FFI và Parallel nếu được đăng ký trong benchmark.

Benchmark này chủ yếu phục vụ việc tham khảo và thảo luận trong quá trình phát triển MimiIME, vì MimiIME hiện chỉ sử dụng chế độ preedit. Do đó, dự án không có mục tiêu đánh giá toàn diện hiệu năng của một bộ gõ tiếng Việt.

## Yêu cầu

- Rust toolchain tương thích với `Cargo.toml`.
- Cargo.
- Python 3 nếu muốn tổng hợp kết quả bằng script.
- Các dependency được quản lý bởi Cargo.

## Cách chạy

### Kiểm tra tính chính xác

Chạy test mặc định:

```sh
cargo test
```

Chạy test với FFI:

```sh
cargo test --features bamboo-ffi
```

Chạy test với Parallel:

```sh
cargo test --features bamboo-parallel
```

Chạy toàn bộ test với tất cả feature:

```sh
cargo test --all-features
```

### Chạy benchmark

Chạy benchmark mặc định:

```sh
cargo bench --bench comparison
```

Chạy benchmark với FFI:

```sh
cargo bench --bench comparison --features bamboo-ffi
```

Chạy benchmark với Parallel:

```sh
cargo bench --bench comparison --features bamboo-parallel
```

Chạy benchmark với cả FFI và Parallel:

```sh
cargo bench --bench comparison --features "bamboo-ffi bamboo-parallel"
```

Lưu ý: các benchmark tương ứng phải được đăng ký trong `benches/comparison.rs` và có điều kiện `cfg` phù hợp với feature đang bật.

## Lưu và quản lý baseline

Criterion hỗ trợ lưu kết quả benchmark thành các baseline riêng biệt. Dự án sử dụng bốn baseline:

| Baseline | Cấu hình |
|---|---|
| `baseline-rust` | Cấu hình Rust mặc định |
| `baseline-ffi` | FFI |
| `baseline-parallel` | Parallel |
| `baseline-ffi-parallel` | FFI + Parallel |

Lưu từng baseline:

```sh
# Rust
cargo bench --bench comparison -- --save-baseline baseline-rust

# FFI
cargo bench --bench comparison --features bamboo-ffi -- --save-baseline baseline-ffi

# Parallel
cargo bench --bench comparison --features bamboo-parallel -- --save-baseline baseline-parallel

# FFI + Parallel
cargo bench --bench comparison --features "bamboo-ffi bamboo-parallel" -- --save-baseline baseline-ffi-parallel
```

Các baseline được lưu trong `target/criterion/`, theo từng benchmark group và benchmark ID.

### Xem kết quả

Mở báo cáo HTML gần nhất:

```sh
xdg-open target/criterion/report/index.html
```

Lưu ý: báo cáo HTML mặc định phản ánh lần chạy gần nhất, không phải báo cáo tổng hợp tất cả baseline.

Có thể kiểm tra các baseline đã lưu:

```sh
find target/criterion -type d \
  \( -name 'baseline-rust' \
     -o -name 'baseline-ffi' \
     -o -name 'baseline-parallel' \
     -o -name 'baseline-ffi-parallel' \)
```

### So sánh với một baseline

Ví dụ, chạy lại benchmark và so sánh với `baseline-rust`:

```sh
cargo bench --bench comparison -- --baseline baseline-rust
```

Hoặc so sánh với FFI:

```sh
cargo bench --bench comparison --features bamboo-ffi -- --baseline baseline-ffi
```

Criterion so sánh kết quả lần chạy hiện tại với baseline được chỉ định. Không cần chạy lại nếu mục đích chỉ là đọc các baseline cũ.

### Tổng hợp tất cả baseline

Các kết quả thống kê được lưu trong những file `estimates.json` bên trong thư mục baseline.

Dự án có thể sử dụng script `scripts/summarize.py` để đọc các file này và tổng hợp thành CSV:

```sh
python scripts/summarize.py
```

Kết quả:

```text
baseline-summary.csv
```

Mở bằng LibreOffice Calc:

```sh
libreoffice --calc baseline-summary.csv
```

Các cột kết quả:

| Benchmark | baseline-rust | baseline-ffi | baseline-parallel | baseline-ffi-parallel |
|---|---:|---:|---:|---:|
| Telex basic | ... | ... | ... | ... |
| Telex complex | ... | ... | ... | ... |
| VNI basic | ... | ... | ... | ... |
| VNI complex | ... | ... | ... | ... |

Thời gian được biểu diễn bằng microsecond (µs). Giá trị càng thấp thì thời gian xử lý càng ngắn.

Các benchmark không tồn tại trong một cấu hình sẽ để trống thay vì tự suy diễn kết quả.

## Lưu ý về phương pháp benchmark

Các thư viện sử dụng những mô hình xử lý khác nhau:

- `vi-rs`: sử dụng API xử lý chuỗi theo batch (`transform_buffer`).
- `uvie-rs`: sử dụng API xử lý từng phím (`feed`), sau đó commit từ.
- `bamboo-core`: sử dụng Rust API để xử lý chuỗi.
- `bamboo-core FFI`: sử dụng API FFI của Bamboo.
- `bamboo-core Parallel`: sử dụng API xử lý batch song song.

Vì vậy, benchmark so sánh các thư viện thông qua API công khai mà mỗi thư viện cung cấp, với cùng chuỗi input. Đây không phải phép so sánh thuần túy giữa các thuật toán trong cùng một mô hình thực thi.

Chi phí khởi tạo engine, xử lý input và lấy output có thể ảnh hưởng đến kết quả. Kết quả nên được xem là số liệu tham khảo về hiệu năng sử dụng thư viện trong thực tế, không phải bằng chứng rằng một thuật toán luôn nhanh hơn thuật toán còn lại.

Đặc biệt, benchmark tuần tự và song song cần được phân tích theo từng batch size. Chi phí tạo thread và phân phối công việc có thể khiến xử lý song song chậm hơn với batch nhỏ.

Dự án cũng có các bài test kiểm tra output để đảm bảo thư viện không được xem là nhanh hơn nếu kết quả chuyển đổi không chính xác. Nếu một mẫu input cho kết quả khác nhau giữa các phiên bản thư viện, cần kiểm tra lại semantics trước khi thay đổi dataset hoặc loại bỏ mẫu đó.

## Khả năng tái lập kết quả

Để kết quả có thể so sánh được, hãy ghi lại:

- CPU và hệ điều hành.
- Phiên bản Rust (`rustc -Vv`).
- Phiên bản dependency trong `Cargo.lock`.
- Build profile và lệnh benchmark.
- Tình trạng tải hệ thống khi chạy benchmark.
- Các feature được bật khi benchmark.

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

Xem bảng kết quả chi tiết trong [đây](./benchmark-results/).

### Lưu ý về môi trường

- CPU có thể thay đổi xung nhịp tùy theo tải hệ thống và nhiệt độ.
- Kết quả benchmark có thể dao động giữa các lần chạy.
- Chưa ghi nhận CPU governor và giới hạn tần số tại thời điểm đo.
- Nên sử dụng cùng phần cứng, phiên bản Rust và cấu hình biên dịch khi so sánh các lần benchmark.
