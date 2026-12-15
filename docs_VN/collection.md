# Mô-đun thu thập dòng CSI

Nguồn: [`src/collection.rs`](../src/collection.rs) · Nhị phân độc lập:
[`src/bin/collect.rs`](../src/bin/collect.rs)

Mô-đun này giao tiếp với ESP32 chạy firmware tùy chỉnh của dự án (tách biệt với
[ESPectre](https://github.com/francescopace/espectre) nhưng tái sử dụng endpoint
`/espectre/v1/csi` và khung truyền tải của nó) và ghi dòng byte CSI thô. Nó
không phân tích các byte; đó là công việc của [decoder](decoder.md).

## Điều mà một lần thu thập thực hiện

1. `GET /espectre/v1/capabilities` để xác nhận endpoint có thể truy cập.
2. `GET /espectre/v1/sensing` để đọc `traffic_generator_mode` và
   `csi_target_pps` của thiết bị. Đây là thao tác **đọc**: đường thu thập không
   bao giờ gửi `PATCH /sensing` và không bao giờ đổi chế độ thiết bị (chế độ này
   lưu trong NVS và sẽ tồn tại lâu hơn lần chạy — xem [device](device.md)).
3. Kiểm tra chế độ có khớp `traffic_generator` không; nếu lệch, lần chạy dừng
   với `CollectionError::WrongDeviceMode` trước khi tạo bất kỳ tệp nào.
4. Gửi các marker lưu lượng UDP 4-byte (`F0 9F 91 BB`) ở PPS được cấu hình
   (chỉ ở chế độ external).
5. Chờ 200 ms (`startup_delay`) để thiết bị bắt đầu lấy mẫu.
6. `GET /espectre/v1/csi` và sao chép từng chunk phản hồi nguyên văn vào
   tệp đầu ra, ghi đè nếu tệp đã tồn tại.

Với `--internal` (`TrafficGenerator::Internal`), thiết bị tự tạo lưu lượng: không
tạo marker, và `csi_target_pps` của thiết bị (đọc từ `GET /sensing`) trở thành
tốc độ danh nghĩa. Tên đầu ra mặc định sau đó
thêm hậu tố `_internal` (`capture_v8_internal.bin`), nhờ đó các bước sau khôi phục
được chế độ.

Với `--marker-free` (`send_markers: false`), thiết bị vẫn ở chế độ **external**
nhưng bước 4 bị bỏ qua: tiến trình này không gửi gì, nên một trạm khác — ESP32 thứ
hai, access point, điện thoại — tạo ra lưu lượng. `--pps` giữ nguyên ý nghĩa là nhịp
độ mà người vận hành **xác nhận**: khi được truyền, nó vẫn được báo là tốc độ danh
nghĩa (bản chất là xấp xỉ, vì trạm khác mới là bên gửi gói). Không có `--pps` thì
không có gì xác nhận tốc độ và `nominal_pps` là `None`. Tên đầu ra mặc định thêm
hậu tố `_marker_free`
(`capture_v8_marker_free.bin`). `--marker-free` và `--internal` loại trừ nhau: cả
hai đều có nghĩa "không gửi gì", nên dùng cùng nhau là lỗi cú pháp.

Tác vụ marker bị hủy khi phát trực tuyến kết thúc hoặc xảy ra lỗi. Cuộc gọi
trả về khi thiết bị đóng dòng (hoặc yêu cầu thất bại), hoặc sớm hơn
khi `max_duration` hết hạn.

`max_duration` chỉ là **hạn chót theo đồng hồ cho phần đọc**: khi hết hạn nó dừng
đọc, và mọi chunk đã nhận được ghi nguyên vẹn. Vì vậy một lần chạy 5 s ở 100 PPS
ghi khoảng 500 bản ghi, thường thêm một hoặc hai bản ghi (chunk đang nhận khi hết
hạn), và tệp capture không bao giờ bị cắt về đúng độ dài danh nghĩa. Việc đếm số
slot của lần chạy *được yêu cầu* là nhiệm vụ của phần trực quan hóa —
`visualize --duration 5` — để tệp capture vẫn là bản ghi trung thực của những gì
đã đến.

## API quan trọng

### `CollectionConfig`

Cài đặt cho một lần chạy. Tất cả các trường đều công khai, vì vậy cú pháp cập nhật cấu trúc là
cách thông thường để thay đổi một giá trị.

| Trường | Kiểu | Mặc định | Ý nghĩa |
|---|---|---|---|
| `esp32_ip` | `String` | `"10.178.22.9"` | Địa chỉ ESP32 |
| `api_port` | `u16` | `62587` | Cổng API HTTP ESPectre |
| `marker_port` | `u16` | `5555` | Cổng marker UDP |
| `pps` | `u32` | `20` | Gói marker mỗi giây; phải khác không ở chế độ external có gửi marker. Ở chế độ internal đây chỉ là tốc độ danh nghĩa *dự phòng* |
| `traffic_generator` | `TrafficGenerator` | `External` | `External` gửi marker UDP; `Internal` để thiết bị tự tạo lưu lượng và không gửi gì |
| `send_markers` | `bool` | `true` | `false` (`--marker-free`) giữ chế độ external nhưng không gửi marker: trạm khác tạo lưu lượng. Bị bỏ qua ở chế độ internal, và chỉ đặt được qua `--marker-free` |
| `origin` | `String` | `"https://test.espectre.dev"` | Tiêu đề HTTP `Origin` |
| `output` | `PathBuf` | `"capture_v8.bin"` | Đích ghi thô |
| `output_is_default` | `bool` | `true` | Cho phép `output` thêm hậu tố `_internal` / `_marker_free`; mọi `--output` của CLI đặt lại thành `false` |
| `startup_delay` | `Duration` | `200 ms` | Chờ giữa bật cảm biến và `/csi` |
| `max_duration` | `Option<Duration>` | `None` | Dừng ghi sau khoảng thời gian này; `None` ghi cho đến khi luồng kết thúc |
| `verbose` | `bool` | `true` | In tiến độ cho mọi chunk nhận được lên stderr |

Hai địa chỉ IP đã ghi của ESP32:
- 10.178.22.9
- 10.178.22.62

### `--pps` có nghĩa là gì

`--pps` là tốc độ **dự định** mà người vận hành xác nhận, không phải một phép đo.
Nó chỉ xấp xỉ tốc độ thực (effective) khi chính máy này tạo ra lưu lượng — chế độ
external, tức là mặc định. Hai con số được báo cáo riêng: `--pps` trở thành tốc độ
*danh nghĩa*, còn `effective_pps` của bản ghi được đo từ chênh lệch đồng hồ thiết bị.

Giá trị mặc định `20` (`DEFAULT_PPS`) là mức dự phòng để *gửi marker*, không phải
một ý định được khai báo. Vì vậy khi không có `--pps`, tốc độ danh nghĩa là `None`
(`nominal_pps: null`) chứ không phải `20`: dashboard khi đó dùng mức hiển thị mặc
định của nó và nói rõ điều đó, thay vì trình bày mức mặc định của marker như thể có
người đã yêu cầu. Xem [`NominalPpsSource`](#nominalppssource).

Một lần chạy `--marker-free` không khai báo tốc độ danh nghĩa nào, kể cả khi có
`--pps`: `--pps` xác nhận nhịp marker *của tiến trình này*, mà lần chạy đó không có
— nhịp của trạm kia là không biết. Dashboard hiển thị tốc độ đo được thay vào đó.

Trợ giúp:

- `CollectionConfig::default()` — các giá trị trên.
- `CollectionConfig::with_output(path)` — mặc định với đầu ra khác.
- `config.base_url() -> String` — `http://<ip>:<port>/espectre/v1`.
- `config.markers_enabled() -> bool` — `true` chỉ với lần chạy external còn gửi
  marker; đây là vị từ duy nhất mà cả hai đường thu thập đều rẽ nhánh theo.
- `config.marker_period() -> Duration` — `1000 / pps` ms, giới hạn ở ít nhất
  1 ms.
- `config.marker_target() -> Result<SocketAddr, CollectionError>` — đích UDP.
- `config.resolved_output() -> PathBuf` — tệp thực sự được ghi, có hậu tố chế độ
  khi tên là mặc định.
- `traffic_mode_from_filename(name)` / `marker_free_from_filename(name)` — đọc lại
  gợi ý `_internal` / `_marker_free` từ tên bản ghi.

### `collect`

```rust
pub async fn collect(
    config: &CollectionConfig,
) -> Result<CollectionSummary, CollectionError>
```

Chạy toàn bộ trình tự ở trên. Nó là `async` và phải được await trong runtime Tokio.
Bỏ future hủy yêu cầu HTTP và tác vụ marker.

Ví dụ:

```rust
use rt_wireless_sensing::collection::{CollectionConfig, collect};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = CollectionConfig {
        esp32_ip: "192.168.1.50".to_string(),
        output: "capture.bin".into(),
        ..CollectionConfig::default()
    };

    let summary = collect(&config).await?;
    println!("{} bytes -> {}", summary.bytes_written, summary.output.display());
    Ok(())
}
```

### `CollectionSummary`

Trả về bởi `collect`:

| Trường | Kiểu | Ý nghĩa |
|---|---|---|
| `output` | `PathBuf` | Tệp đã được ghi |
| `bytes_written` | `u64` | Tổng byte body được sao chép |
| `duration` | `Duration` | Thời lượng theo đồng hồ của giai đoạn phát trực tuyến |
| `configured_pps` | `u32` | `--pps` đang áp dụng (ở chế độ internal chỉ là tốc độ dự phòng) |
| `traffic_mode` | `TrafficGenerator` | Ai đã tạo ra lưu lượng mà lần chạy này ghi |
| `marker_free` | `bool` | `true` khi lần chạy này không gửi marker, tức là trạm khác cung cấp lưu lượng |
| `device_traffic_mode` | `Option<String>` | `traffic_generator_mode` do thiết bị báo, nguyên văn |
| `nominal_pps` | `Option<f64>` | Tốc độ danh nghĩa mà lần chạy được lập kế hoạch; `None` khi không có gì khai báo tốc độ |
| `nominal_pps_source` | `Option<NominalPpsSource>` | Nguồn của `nominal_pps` (`Device` / `Argument`); `None` cùng với `nominal_pps` |
| `capabilities` | `String` | JSON thô từ `GET /capabilities` |

### `CollectionError`

| Biên thể | Nguyên nhân |
|---|---|
| `Http(reqwest::Error)` | Yêu cầu thất bại, trạng thái non-2xx, hoặc đọc body thất bại |
| `Io(std::io::Error)` | Không thể tạo/ghi/xóa bộ đệm tệp đầu ra |
| `InvalidEndpoint { endpoint, source }` | Địa chỉ ESP32 không phải là địa chỉ socket hợp lệ |
| `InvalidConfig(String)` | Cài đặt mâu thuẫn trước mọi thao tác I/O, ví dụ chế độ internal đi cùng `send_markers: false` |
| `InvalidPps` | `pps == 0` trong khi lần chạy này gửi marker |
| `WrongDeviceMode(Box<device::Mismatch>)` | Thiết bị báo chế độ lưu lượng khác với chế độ được yêu cầu |
| `Device(device::DeviceError)` | Lỗi thiết bị khác xuất hiện khi chuẩn bị lần chạy |

Triển khai `Display` và `std::error::Error`; `?` hoạt động ở đâu
`CollectionError: Into<E>`.

### `NominalPpsSource`

Nguồn gốc của `CollectionSummary::nominal_pps`, được serialize ở dạng chữ thường
để dashboard diễn đạt thẻ Packet Rate cho đúng. Không có biến thể `Default`: một
tốc độ không được yêu cầu là `None`, không bao giờ là con số tự đặt ra.

| Biến thể | Ý nghĩa |
|---|---|
| `Device` (`"device"`) | `csi_target_pps` của chính thiết bị (chế độ internal) |
| `Argument` (`"argument"`) | `--pps` của người vận hành |

## Mô-đun độc lập

```bash
# Trợ giúp và tất cả tùy chọn
cargo run --bin collect -- --help

# Thiết bị mặc định, đầu ra mặc định capture_v8.bin
cargo run --bin collect

# Thiết bị và đầu ra rõ ràng
cargo run --bin collect -- --ip 10.178.22.9 --output capture_v8.bin

# Marker nhanh hơn, không tiến độ theo chunk
cargo run --bin collect -- --pps 50 --quiet

# Ghi trong 20 giây (đơn vị mặc định là giây; ms/s/m/h cũng hoạt động)
cargo run --bin collect -- --duration 20

# Để thiết bị tự tạo lưu lượng thay vì gửi marker
cargo run --bin collect -- --internal --duration 5

# Ghi lưu lượng external do một trạm khác tạo ra
cargo run --bin collect -- --marker-free --duration 5
```

Tùy chọn: `--ip`, `--api-port`, `--marker-port`, `--pps`, `--internal`,
`--marker-free`, `--origin`, `--output`, `--duration`, `--quiet`, `-h/--help`.

`--marker-port` bị từ chối khi đi cùng `--internal` hoặc `--marker-free`: cả hai
đều không tạo bộ gửi nào, nên lựa chọn cổng sẽ âm thầm không có tác dụng.
`--pps` vẫn được chấp nhận với `--marker-free` nhưng không khai báo tốc độ danh
nghĩa nào.

Nhị phân mặc định (`cargo run` hoặc
`cargo run --bin rt-wireless-sensing`) gọi `collect` với
`CollectionConfig::default()`, vì vậy nó không cần đối số. Nó chấp nhận
`--internal` và `--marker-free`; các tùy chọn còn lại dùng `--bin collect`.

## Yêu cầu

- ESP32 phải có thể truy cập tại `esp32_ip:api_port` và đang chạy ESPectre.
- Marker UDP được gửi tới `esp32_ip:marker_port`; thiết bị phải đã ở
  chế độ lưu lượng bên ngoài (mô-đun chỉ *đọc* chế độ; đổi bằng
  `cargo run --bin device -- --mode external`). `--internal` không cần đường
  marker, và `--marker-free` không gửi gì nên cũng không cần đường UDP nào —
  nhưng vẫn yêu cầu thiết bị báo `external`. Một lần chạy có chế độ được yêu cầu
  mâu thuẫn với thiết bị sẽ bị từ
  chối với `CollectionError::WrongDeviceMode` thay vì ghi dữ liệu không giải
  thích được.
- Thư mục đầu ra phải đã tồn tại.

Tệp `.bin` kết quả là đầu vào của [`saving`](saving.md).
