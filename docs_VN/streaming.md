# Mô-đun phát trực tuyến

Nguồn: [`src/streaming.rs`](../src/streaming.rs) · Nhị phân độc lập:
[`src/bin/streaming.rs`](../src/bin/streaming.rs) · Liên quan:
[collection](collection.md), [decoder](decoder.md), [visualization](visualization.md)

Mô-đun này ghi CSI và phục vụ heatmap biên độ trực tiếp cùng lúc.
Nó tổ hợp các mô-đun thu thập, bộ giải mã, và hiển thị; nó không
sao chép mã mạng, phân tích cú pháp, hoặc render của chúng.

```text
ESPectre /csi ──► collection ──► raw .bin
                       │
                       └── chunks ──► decoder ──► 30 giây cửa sổ gói tin
                                                   │ mỗi 500 ms
                                                   ▼
                                         bảng điều khiển trực tiếp :8080
```

## Lệnh

```bash
cargo run --bin streaming -- \
  --ip 10.178.22.9 \
  --output capture_v8.bin \
  --pps 100 \
  --port 8080
```

Mở `http://127.0.0.1:8080` trong trình duyệt. Máy chủ bắt đầu trước khi thu thập,
vì vậy trang có sẵn ngay lập tức; bản ghi thô được ghi vào
`--output` cùng lúc.

### Tùy chọn CLI

| Tùy chọn | Mặc định | Ý nghĩa |
|---|---|---|
| `--ip ADDRESS` | `10.178.22.9` | Địa chỉ IPv4 ESP32 |
| `--api-port PORT` | `62587` | Cổng API HTTP ESPectre |
| `--marker-port PORT` | `5555` | Cổng marker UDP |
| `--pps N` | `20` | Tốc độ marker dự định — tốc độ người vận hành xác nhận, không phải phép đo; cũng là số lượng khe chiếm chỗ. Chỉ xấp xỉ tốc độ thực khi chính máy này gửi marker (chế độ external) |
| `--internal` | tắt | Không gửi marker: thiết bị tự tạo lưu lượng (đồng thời thêm hậu tố `_internal` vào tên đầu ra mặc định) |
| `--marker-free` | tắt | Giữ thiết bị ở chế độ external nhưng không gửi marker: trạm khác tạo lưu lượng. `--pps` nếu được truyền vẫn là nhịp độ đã xác nhận (xấp xỉ); không có nó thì lưới chiếm chỗ dùng tốc độ đo được (đồng thời thêm hậu tố `_marker_free`). Xung đột với `--internal` |
| `--origin URL` | `https://test.espectre.dev` | Tiêu đề HTTP `Origin` |
| `--output FILE` | `capture_v8.bin` | Tệp ghi thô |
| `--port PORT` | `8080` | Cổng bảng điều khiển trên `127.0.0.1` |
| `--verbose` | tắt | In tiến độ thu thập theo chunk |
| `--diagnostics` | tắt | Đính kèm trace chẩn đoán vào mỗi lần làm mới (~1 MB mỗi poll ở 100 khe) |
| `-h, --help` | — | Hiển thị cách sử dụng |

Công tắc chế độ chẩn đoán trên giao diện web cần `--diagnostics` khi chạy trực
tiếp: nếu không có, payload mang `"diagnostics": null` và công tắc bị ẩn. Độ
chiếm chỗ (nhấp để tính) không bị ảnh hưởng trong cả hai trường hợp, vì nó được
tính trong trình duyệt từ các mốc thời gian.

## Hành vi định thời

- **0–3 giây:** bảng điều khiển chỉ hiển thị thông báo chờ ("Đang chờ dữ liệu CSI… x / 3 giây"). Không vẽ heatmap.
- **Từ 3 giây trở đi:** heatmap đầu tiên được xuất bản. Một snapshot được xuất bản
  mỗi **500 ms**.
- **Cửa sổ trượt:** chỉ giữ **30 giây** thời gian thiết bị gần nhất.
  Ở thời điểm chạy 32 giây, dữ liệu từ 0–2 giây bị xóa.
- **Trục tuyệt đối:** trục x hiển thị thời gian đã trôi qua kể từ khi bắt đầu
  ghi, vì vậy cửa sổ ở 32 giây được dán nhãn `2–32`, không phải `0–30`.
- Snapshot đầu tiên không bao giờ được xuất bản trước 3 giây, ngay cả khi bản ghi đến
  sớm hơn. Nếu không có bản ghi nào đến lúc 3 giây, thông báo chờ vẫn hiển thị cho đến bản ghi đầu tiên.

Cửa sổ được cắt bởi `device_ticks_us` (đồng hồ mẫu đơn điệu của thiết bị),
không phải bởi thời gian tường đến. Do đó, mạng chậm hoặc gián đoạn không
làm méo trục thời gian.

## Độ chiếm chỗ (nhấp để tính toán)

Nhấp bất cứ đâu trên heatmap. Lệnh lấy giây chứa điểm được nhấp (`24.3 giây → [24, 25)`), chia giây đó thành **N khe bằng nhau**
trong đó `N` là `--pps` được cấu hình, và đếm có bao nhiêu khe chứa ít nhất
một phép đo:

```text
dộ chiếm chỗ = N_đã_điền / N
```

Ví dụ: `--pps 100`, 87 khe chứa gói tin → `87.0% (87/100 @ 24s)`.
Kết quả xuất hiện trong hàng hover dưới dạng **Độ chiếm chỗ (nhấp)**. Nó
được tính toán lại khi cửa sổ trực tiếp làm mới và biến mất khi giây đó
rời khỏi cửa sổ 30 giây.

Số lượng khe đến từ `metadata.nominal_pps`. `--pps` là tốc độ **dự định** mà
người vận hành xác nhận, không phải phép đo: nó chỉ xấp xỉ tốc độ thực khi chính
máy này tạo ra lưu lượng (chế độ external, mặc định). Thẻ metadata hiển thị nó
cạnh `metadata.effective_pps`, tốc độ thực tế đo được từ đồng hồ thiết bị; hai
giá trị khác nhau khi thiết bị không theo kịp marker.

Không có `--pps`, `nominal_pps` là `null` — số khe khi đó dùng mức hiển thị mặc
định của dashboard và nói rõ điều đó, thay vì báo mức mặc định 20 PPS của mô-đun
thu thập như thể đó là tốc độ được yêu cầu. Ở chế độ `--internal`, tốc độ danh
nghĩa là `csi_target_pps` của thiết bị, `--pps` chỉ là mức dự phòng khi không đọc
được thiết bị. Với `--marker-free`, `--pps` được truyền vẫn là nhịp độ đã xác nhận
và điều khiển lưới chiếm chỗ (xấp xỉ, vì trạm khác mới sở hữu các gói); không có nó
thì lưới dùng tốc độ đo được.

## API thư viện

### `StreamingConfig`

```rust
pub struct StreamingConfig {
    pub collection: CollectionConfig,
    pub port: u16,                    // mặc định 8080
    pub warmup: Duration,             // mặc định 3 giây
    pub update_interval: Duration,    // mặc định 500 ms
    pub window: Duration,             // mặc định 30 giây
    pub diagnostics: bool,            // mặc định false
}
```

- `StreamingConfig::default()` sử dụng địa chỉ ESP32 tiêu chuẩn, 20 PPS, và
  `capture_v8.bin`. Ghi log thu thập theo chunk tắt theo mặc định.
- `diagnostics` tắt theo mặc định: khi đó mỗi snapshot xuất bản mang
  `"diagnostics": null` thay vì một trace cỡ ~1 MB. Đặt thành `true` (hoặc
  truyền `--diagnostics`) để bật chế độ chẩn đoán trên giao diện web.
- `config.bind_addr()` trả về `127.0.0.1:<port>`.

### `run`

```rust
pub async fn run(
    config: &StreamingConfig,
) -> Result<StreamingSummary, StreamingError>
```

Bắt đầu bảng điều khiển, bắt đầu thu thập, giải mã trực tiếp, và chạy cho đến Ctrl+C hoặc
dòng thu thập kết thúc.

```rust
use rt_wireless_sensing::streaming::{StreamingConfig, run};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut config = StreamingConfig::default();
    config.collection.esp32_ip = "10.178.22.9".to_string();
    config.collection.pps = 100;
    config.port = 8080;

    let summary = run(&config).await?;
    println!(
        "{} records, {} bytes -> {}",
        summary.records_decoded,
        summary.bytes_written,
        summary.output.display()
    );
    Ok(())
}
```

### `StreamingSummary`

| Trường | Ý nghĩa |
|---|---|
| `output` | `.bin` thô được ghi trong quá trình chạy |
| `records_decoded` | Tổng số bản ghi đã giải mã, bao gồm những bản ghi đã ngoài cửa sổ |
| `window_records` | Bản ghi trong cửa sổ cuối cùng được xuất bản |
| `bytes_written` | Kích thước bản ghi thô khi phát trực tuyến dừng |
| `duration` | Thời lượng theo đồng hồ của quá trình chạy |

### `StreamingError`

Bao bọc `CollectionError`, `DecodeError`, `VisualizationError`, lỗi I/O,
lỗi join tác vụ nền, và cấu hình không hợp lệ. Triển khai `Display`
và `std::error::Error`.

## Điểm cuối bảng điều khiển

Máy chủ trực tiếp sử dụng tài sản và điểm cuối của mô-đun hiển thị:

- `GET /` — HTML bảng điều khiển
- `GET /api/data` — snapshot hiện tại
- `GET /style.css` — bảng định kiểu
- `GET /visualizer.js` — JavaScript

`/api/data` là:

```json
{"status":"waiting","elapsed_seconds":1.5,"warmup_seconds":3.0}
```

hoặc:

```json
{"status":"ready","data":{"metadata":{...},"timestamps":[...],"amplitudes":[[...]],"classification":null}}
```

Trình duyệt thăm dò mỗi 500 ms với `Cache-Control: no-store`.

## Ghi chú

- Nhấn **Ctrl+C** để dừng thu thập, marker UDP, và máy chủ. Bản ghi thô đã ghi
  cho đến lúc đó vẫn còn trên đĩa.
- Khung cuối bị cắt xén do Ctrl+C bị bỏ qua bởi view trực tiếp; `.bin`
  vẫn chứa các byte đã được ghi.
- Mô-đun này ghi `.bin` thô, không phải `.npz`. Sử dụng [`saving`](saving.md) trên
  bản ghi sau đó nếu cần mảng số.
- Yêu cầu ESP32 có thể truy cập chạy ESPectre, giống như `collect`.
- Chế độ trực tiếp không bao giờ tính **DSP view**. Việc tái lấy mẫu, chia đoạn
  theo khoảng trống và chuẩn hóa cần toàn bộ bản ghi (nội suy trên toàn bản ghi
  tránh gấp khúc ở biên), nên DSP view chỉ tồn tại trong đường
  [`visualization`](visualization.md) offline — payload của bảng điều khiển mang
  `dsp: null` và panel DSP ẩn đi.
- Chỉ `127.0.0.1` được ràng buộc; sử dụng SSH tunnel hoặc proxy đảo ngược để xem
  từ máy khác.
