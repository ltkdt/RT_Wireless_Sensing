# Mô-đun hiển thị CSI

Nguồn: [`src/visualization.rs`](../src/visualization.rs) · Nhị phân độc lập:
[`src/bin/visualize.rs`](../src/bin/visualize.rs) · Tài sản web:
[`web/`](../web)

Mô-đun này cung cấp bảng điều khiển đồ họa khoa học để hiển thị dữ liệu CSI Wi-Fi đã giải mã.
Nó lấy bản ghi CSI từ [decoder](decoder.md) và hiển thị chúng dưới dạng heatmap biên độ 2D bằng HTML Canvas 2D API,
phù hợp với yêu cầu trong `plan.md`.

```text
capture_v8.bin ──decode──► VisualizationData ──export──► <output>.html
                             ├─ metadata                  (bảng điều khiển độc lập đơn tệp)
                             ├─ timestamps (giây)       HOẶC
                             ├─ amplitudes [N, 64]   ──serve──► http://127.0.0.1:8080/
                             └─ classification (tùy chọn)
```

## Tính năng

### 1. Heatmap biên độ CSI 2D
* **Renderer**: HTML5 Canvas 2D API gốc với hỗ trợ High-DPI (Retina).
* **Trục X**: Thời gian đo lường tính bằng giây. Bản ghi tĩnh bắt đầu từ `0.0`; cửa sổ phát trực tuyến giữ nhãn tuyệt đối (ví dụ, `2–32 giây` sau khi cửa sổ 30 giây trượt), bảo toàn thứ tự thời gian.
* **Trục Y**: Chỉ số subcarrier ($0 \dots 63$). Subcarrier 0 được render ở dưới cùng và subcarrier 63 ở trên cùng.
* **Bản đồ màu**: Bản đồ màu khoa học đồng nhất về mặt cảm nhận (**Viridis** [mặc định], **Plasma**, và **Jet**).
* **Colorbar**: Gradient dọc với vạch chia biên độ số và đơn vị (`Biên độ (a.u.)`).
* **Tương tác**: Di chuột động với đường hướng dẫn chéo, đọc tọa độ (Thời gian, Subcarrier, Biên độ, Khung), và popup tooltip.
* **Độ chiếm chỗ khi nhấp**: Nhấp vào điểm heatmap để tính toán độ chiếm chỗ của giây chứa điểm đó. Xem [Độ chiếm chỗ](#4-nhấp-để-tính-toán-độ-chiếm-chỗ).

### 2. Thông tin đo lường
Hiển thị thống kê ghi quan trọng cùng với heatmap:
* **Thời gian bắt đầu**: Bắt đầu tương đối và đồng hồ thiết bị đơn điệu (`device_ticks_us`).
* **Thời lượng**: Tổng thời gian ghi đã trôi qua tính bằng giây.
* **Khung đã giải mã**: Tổng số bản ghi CSI hợp lệ ($N$).
* **Lưu lượng**: ai đã tạo ra các gói, từ `metadata.traffic_mode` và
  `metadata.marker_free`. `External` hiển thị "máy này gửi marker UDP"; bản ghi
  external marker-free hiển thị "trạm khác tạo lưu lượng"; chế độ internal hiển
  thị "thiết bị tự tạo lưu lượng".
* **Tốc độ gói**: Hai giá trị cạnh nhau.
  * **Nominal** — đối số `--pps` được yêu cầu (`metadata.nominal_pps`). Khi
    không truyền `--pps` (`nominal_pps` là `null`) — kể cả bản ghi marker-free
    không có nhịp độ nào được xác nhận — thẻ hiển thị mức hiển thị
    mặc định (20 PPS, `DEFAULT_NOMINAL_PPS` trong `web/visualizer.js`) với kiểu
    chữ mờ và ghi rõ trong chú thích; không bao giờ trình bày giá trị mặc định
    như một giá trị được yêu cầu. Lưới khe **không** dùng mức này: nó dùng tốc độ
    đo được (xem [Độ chiếm chỗ](#4-click-to-compute-occupancy)).
  * **Effective** — tốc độ đo được, `(số khung − 1) / thời lượng`, tính từ delta
    đồng hồ thiết bị (`metadata.effective_pps`). Luôn là giá trị đo, không bao
    giờ dùng làm giá trị thay thế cho nominal.

### 3. Khu vực kết quả phân loại
Cung cấp thẻ chuyên dụng hiển thị lớp hoạt động hoặc cử chỉ được dự đoán (ví dụ "Chế độ chờ / Không", "Đi bộ", "Vẫy tay") với mức độ tin cậy khi kết quả phân loại được kết nối.

### 4. Nhấp để tính toán độ chiếm chỗ
Nhấp vào điểm heatmap chọn giây chứa điểm đó (ví dụ,
`24.3 giây → [24, 25)`). Trình hiển thị chia giây đó thành `N` khe bằng nhau,
trong đó `N` là PPS danh định, và báo cáo:

```text
độ chiếm chỗ = (số khe chứa ít nhất một phép đo) / N
```

Kết quả được hiển thị trong hàng hover dưới dạng **Độ chiếm chỗ (nhấp)**, ví dụ
`87.0% (87/100 @ 24s)`. `N` là tốc độ *danh định*: lệnh phát trực tuyến truyền
`--pps` (`metadata.nominal_pps`), còn bản ghi giải mã không có `--pps` dùng tốc
độ đo được từ đồng hồ thiết bị (làm tròn một lần trong Rust) — không bao giờ dùng
một mức mặc định cứng, vì như vậy là tự đặt ra một nhịp độ không ai khai báo. Tốc
độ đo được cũng được báo cáo riêng là effective PPS. Giá trị được tính toán lại
trên mỗi lần làm mới dữ liệu trực tiếp và biến mất khi giây rời khỏi cửa sổ 30 giây.

Đây là phép tính phía trình duyệt trên `timestamps` hiển thị; không có điểm cuối bổ sung nào liên quan.

### 5. Chế độ chẩn đoán (phân tích thiếu hụt PPS)

Một canvas riêng nằm sau công tắc ở cuối trang, độc lập với heatmap biên độ
(heatmap không bị ảnh hưởng khi công tắc tắt). Nó trả lời một câu hỏi: *vì sao
mỗi giây chỉ thu được ít mẫu CSI hơn PPS đã cấu hình?*

Nhấp vào một điểm trên heatmap để chọn giây của điểm đó, rồi bật **Chế độ chẩn
đoán**. Bảng điều khiển mở đầu bằng **Tổng quan capture** phủ toàn bộ trace, tiếp
theo là **Lưới khe — giây đã chọn**. Lưới vẽ ma trận `subcarrier × khe` của giây
đó (`khe` = PPS danh định được làm tròn một lần trong Rust); các cột trống được
gạch chéo. Di chuột lên một ô chỉ hiện một dòng định danh
(`Slot 12/99 · SC 31 — filled (frame #431)`); nhấp vào ô sẽ đổ dữ liệu vào hộp
**Chi tiết khe thời gian** bên dưới canvas, còn hộp **Thống kê** hiển thị các con
số của giây đó.

Mọi giá trị đều được tính trong Rust từ chính tệp `.bin` — tiền tố HTTP 60 byte
và header bản ghi CSI V9 58 byte (hoặc V8 cũ 64 byte) — rồi gửi trong trường
`diagnostics` của payload, nên có thể xuất cùng các con số đó bằng `--json` để
phân tích ngoại tuyến.

#### Tổng quan capture

Phần tổng quan gộp toàn bộ khe trống của trace, nên nó trả lời câu hỏi *PPS đã đi
đâu* cho cả capture thay vì từng giây một. Nó hiển thị ngay khi bật công tắc,
không cần chọn giây, và làm mới theo mỗi lần poll.

- **Hàng KPI:** số bản ghi / tổng số khe, tỉ lệ mất %, số khe trống, số khung bị
  mất, Δ`raw_drop_total`, Δ`raw_send_backpressure_total`.
- **Biểu đồ vành khuyên:** các khe trống chia theo nguyên nhân, mỗi nguyên nhân
  một màu cố định, kèm một dòng chú giải cho mỗi nguyên nhân với số lượng và
  phần trăm trên tổng số khe trống. `ambiguous` là một lát riêng, nên biên cửa sổ
  trực tiếp không bao giờ làm sai lệch việc quy gán các nguyên nhân khác.
- **Tooltip:** di chuột lên một KPI, một dòng chú giải hoặc ký hiệu ⓘ sẽ giải
  thích trường payload tương ứng.

Phần trăm được tính trên các khe trống nằm trong **khoảng của lần chạy**: khoảng
được khai báo khi có `--duration`, ngược lại là khoảng đã ghi. Khoảng này được làm
tròn **một lần** thành số khe nguyên (`round(khoảng_giây × slots_per_second)`), nên
`5.006 s` ở 100 PPS là 501 khe còn `--duration 5` là 500. `filled_slots` đếm các
khe nhận ít nhất một bản ghi và `empty_slots` là phần còn lại, nên hai giá trị luôn
cộng lại đúng `total_slots`.

Các bản ghi đến sau khoảng (hạn chót dừng phần đọc, không dừng phần ghi) vẫn nằm
trong `records[]` nhưng không có khe riêng: chúng không phải độ phủ, nên không
thuộc `filled_slots` và được báo một lần qua `records_past_span`.
`summary.extra_records = filled_records − filled_slots` đếm trường hợp khác — bản
ghi rơi vào một khe đã có bản ghi khác. Các biên được đánh dấu bởi `capture_end`
và `seconds[].partial`.

#### Payload

| Trường | Ý nghĩa |
|---|---|
| `slots_per_second` | Số cột của lưới (PPS danh định làm tròn một lần) |
| `origin_ticks` | `device_ticks_us` ứng với mốc thời gian `0.0` |
| `capture_end` | `true` với tệp ngoại tuyến, `false` với biên cửa sổ trực tiếp |
| `records[]` | Một dòng cho mỗi bản ghi nhận được: khe, độ lệch khe, `device_ticks_us`, `wifi_rx_ts_us`, `agc_gain`, `fft_gain`, Δstream, Δdrop, Δbackpressure, Δ`device_ticks_us`, Δ`wifi_rx_ts_us`, RSSI/noise/SNR, flags, kênh/PHY/độ rộng |
| `empty_slots[]` | Một dòng cho mỗi khe không có bản ghi: nguyên nhân, số khung bị mất, bản ghi biên |
| `seconds[]` | Thống kê từng giây: số lượng, khoảng Δtick, cụm trống, độ lệch khe, bộ đếm theo tầng, chất lượng vô tuyến, bất thường |
| `records_past_span` | Số bản ghi đến sau khoảng đã khai báo; chúng có trong `records[]` nhưng không có khe riêng nên không phải độ phủ |
| `summary` | Tổng hợp cấp capture cho bảng tổng quan: `total_slots` (`round(khoảng × slots_per_second)`, lấy từ `--duration` khi có), `filled_slots`, `filled_records`, `extra_records`, `empty_slots`, `loss_ratio`, `cause_counts`, `dropped_frames_total`, `delta_drop_total`, `delta_backpressure_total`, `empty_slots_low_rssi` |

`summary` mang `#[serde(default)]`: payload được ghi trước khi trường này tồn tại
vẫn parse được, và khi đó lớp web tự gộp `empty_slots`.

Toàn bộ trường `diagnostics` là tùy chọn. Payload ngoại tuyến (`visualize`,
`VisualizationData::from_file*`, `prepare_visualization_data*`) luôn mang trường
này; bảng điều khiển trực tiếp chỉ dựng nó khi chạy với `--diagnostics`, vì nó
tốn khoảng 1 MB mỗi lần poll. Khi không có, payload mang `"diagnostics": null`
và lớp web ẩn công tắc — heatmap biên độ và phép tính độ chiếm chỗ phía trình
duyệt không bị ảnh hưởng.

#### Ngữ nghĩa khe

`khe = floor((device_ticks_us − đầu_giây) × khe_mỗi_giây / 1_000_000)`, tính bằng
số nguyên trên tick thiết bị — đúng dạng của công thức độ chiếm chỗ phía trình
duyệt `floor((t − đầu_giây) × khe + 1e-6)`. Một bản ghi thuộc khe nửa mở chứa
`device_ticks_us` của nó; `slot_offset_us` là khoảng cách có dấu tới mốc bắt đầu
khe lý thuyết (dương = trễ).

#### Tầng nào gây lỗi?

Mọi bộ đếm đều được ghi trên thiết bị RX, nhưng mỗi bộ đếm chỉ về một tầng khác
nhau:

| Dấu hiệu | Tầng | Kết luận | Hành động tiếp theo |
|---|---|---|---|
| Khe trống, `stream_sequence` có khoảng nhảy, Δ`raw_drop_total` > 0 | **RX (thiết bị)** — bản ghi không được gửi (hàng đợi đầy / không hợp lệ / gửi lô lỗi) | Thiết bị bỏ do hàng đợi đầy | Giảm PPS, tăng kích thước lô, kiểm tra CPU firmware |
| Khe trống, có khoảng nhảy, Δ`raw_send_backpressure_total` > 0 | **Desktop** — client không nhận lô | Desktop đọc quá chậm | Tăng bộ đệm client, giảm nhịp làm mới 500 ms |
| Khe trống, bộ đếm liên tục, RSSI lân cận thấp | **TX/airtime** (AP → thiết bị) | Mất trên không (airtime) | Đổi kênh, giảm lưu lượng khác, giảm PPS |
| Khe trống, bộ đếm liên tục, RSSI bình thường | **Generator (desktop)** | Marker không được gửi / firmware không tạo CSI | Đối chiếu với log marker đã gửi |
| Có mẫu, độ lệch khe lớn, độ lệch chuẩn khoảng cao | **Generator (desktop)** jitter | Jitter thời gian | Đo lại generator |

`raw_drop_total` là mất phía **RX** (bản ghi chưa từng rời thiết bị);
`raw_send_backpressure_total` là lỗi nhận phía **desktop**. Cùng triệu chứng
(bản ghi thiếu trong tệp) nhưng ngược phía.

"RSSI thấp" nghĩa là bằng hoặc dưới `LOW_RSSI_THRESHOLD_DBM` (−70 dBm) ở một
trong hai bản ghi biên. Khoảng nhảy mà các bộ đếm không giải thích được sẽ được
báo là `ambiguous` thay vì đoán.

#### Hạn chế

- Không có định danh marker: bản ghi không lưu marker UDP nào đã tạo ra nó, nên
  không thể chứng minh "marker không được gửi" chỉ từ tệp.
- Đường truyền là HTTP trên TCP nên không thể mất trên đường: khoảng nhảy
  `stream_sequence` là mất phía thiết bị, không phải mất mạng.
- `wifi_rx_ts_us` thuộc miền đồng hồ khác (và 32-bit), nên chỉ Δ tương đối có
  nghĩa; `seq_num` bão hòa ở `u32::MAX`.
- Giây cuối của bản ghi, và cả hai biên của cửa sổ trực tiếp, là giây một phần:
  `seconds[].partial` được bật và tỉ lệ mất chỉ mô tả phần đã phủ.
- Payload không nhỏ: bản ghi 34 giây với 100 khe mang khoảng 1 MB dữ liệu chẩn
  đoán (bản ghi + khe trống + thống kê) bên cạnh ma trận biên độ.

#### `--pps` cho tệp ngoại tuyến

Không có `--pps`, `metadata.nominal_pps` là `null` và lưới khe dùng tốc độ đo
được, nên một bản ghi thu nhanh hơn mức hiển thị mặc định 20 PPS của trình duyệt
vẫn được chia theo đúng nhịp thực của nó. Hãy truyền tốc độ lúc thu để lưới, đầu
ra độ chiếm chỗ và các khe chẩn đoán có đúng kích thước dự kiến:

```bash
cargo run --bin visualize -- capture_v8.bin --pps 100
```

### 6. DSP view (tái lấy mẫu và chuẩn hóa)

Bộ panel thứ hai, tùy chọn, được tính **một lần trong Rust** từ đúng các packet
đã giải mã như heatmap và nhúng vào payload. Nó chỉ có cho dữ liệu ngoại tuyến:
khi bảng điều khiển đang streaming, `dsp` là `null` và công tắc được thay bằng
ghi chú *"DSP analysis is available after streaming is closed."*

Trình duyệt không bao giờ tái lấy mẫu hay chuẩn hóa. Nó chỉ định dạng những gì
Rust đã tính, nên mỗi công thức chỉ có đúng một bản triển khai.

#### Các panel

| Panel | `kind` | Đơn vị | Nội dung |
|---|---|---|---|
| `amplitude` | `sequential` | `a.u.` | $\lvert h_k(t)\rvert$ sau tái lấy mẫu trên lưới đều |
| `phase` | `cyclic` | `rad` | $\arg h_k(t)$ sau tái lấy mẫu, ánh xạ màu trên $-\pi\ldots\pi$ |
| `amplitude_norm` | `diverging` | `z` hoặc `0–1` | Biên độ đã chuẩn hóa; chỉ xuất hiện khi có chọn scheme |

Pha là `atan2(Q, I)` trên các giá trị I/Q đã nội suy, không bao giờ nội suy trực
tiếp pha: pha thô bị wrap tại $\pm\pi$, nên nội suy nó sẽ tạo ra những điểm gián
đoạn không hề tồn tại trong tín hiệu.

Panel biên độ cắt thang màu theo phân vị 2–98 và ghi toàn dải thật trong phần
meta của panel. Nếu không, một đỉnh đa đường (bản ghi này chạm 29 252 so với
trung vị 26) sẽ ghim thang và ép 99% dữ liệu vào một màu duy nhất.

#### Lưới

Tốc độ lưới là `slots_per_second` (PPS danh nghĩa được làm tròn một lần trong
Rust), nên cột tái lấy mẫu `j` ánh xạ tới slot chẩn đoán
`(second = j / N, slot = j % N)`. Nhờ vậy lưới slot chẩn đoán và các panel DSP
khớp nhau chính xác.

#### Che (masking)

Mask có thể **tách rời**, nên không phải gửi ma trận từng ô:

- **Subcarrier null** (`null_subcarriers`): tám bin bảo vệ/DC của bản ghi HT20
  căn giữa, `{0,1,2,3,32,61,62,63}`. Chúng không bao giờ mang thông tin kênh,
  không bao giờ được vẽ như một số `0` thật, và bị loại khỏi mọi phép biến đổi
  theo trục subcarrier (`normalize` với `PerSample` chỉ tính trung bình và độ
  lệch trên các cột không null). Panel có tùy chọn **Hide null subcarriers**;
  nhãn trục y vẫn giữ chỉ số bin vật lý.
- **Cột thời gian** (`time_state`): `0` quan sát được, `1` bắc cầu, `2` bị che.
  Một cột là *bắc cầu* khi nó được nội suy qua khoảng trống dài hơn 1.5 chu kỳ
  danh nghĩa, và *bị che* khi khoảng trống đó vượt `max_gap_ms`. Ô bị che được
  giữ lại — vẽ dạng gạch chéo và xuất rỗng — chứ không điền giá trị bịa.

Khi đặt ngưỡng khoảng trống, chuỗi nguồn được chia tại mỗi khoảng trống vượt
ngưỡng và mỗi đoạn được nội suy độc lập. Spline bậc ba tự nhiên là phép khớp
toàn cục, nên nếu nội suy xuyên qua chỗ mất dữ liệu rồi mới che đi thì chỗ mất
dữ liệu đó vẫn làm lệch các điểm lân cận.

#### Cửa sổ thời gian

Mọi canvas DSP dùng chung một bộ chọn cửa sổ thời gian (mặc định 30 s, tối đa 5
phút). Đây **chỉ là giới hạn của canvas**: bản ghi và bản xuất CSV luôn giữ đủ
mọi cột lưới.

#### Xuất CSV

Mỗi panel có nút **Export CSV**. Tệp bao phủ **toàn bộ bản ghi**, không phải cửa
sổ đang xem: một dòng cho mỗi cột lưới, một cột cho mỗi subcarrier, đứng trước là
các dòng nguồn gốc `#` (`interp`, `target_fs`, `norm`, `max_gap_ms`, nguồn) để
nạp trực tiếp bằng `pandas.read_csv(path, comment='#')`. Ô bị che để trống, và
cột `time_state` cho biết lý do.

#### Payload

```json
"dsp": {
  "interp": "cubic_spline",
  "target_fs": 100.0,
  "norm": null,
  "max_gap_ms": null,
  "timestamps": [0.0, 0.01, "…"],
  "null_subcarriers": [0, 1, 2, 3, 32, 61, 62, 63],
  "time_state": [0, 0, 1, "…"],
  "panels": [
    { "id": "amplitude", "title": "Amplitude — resampled", "unit": "a.u.", "kind": "sequential", "data": [["…"]] },
    { "id": "phase", "title": "Phase — resampled", "unit": "rad", "kind": "cyclic", "data": [["…"]] }
  ]
}
```

`dsp` được đánh dấu `#[serde(default)]`, nên payload tạo trước tính năng này vẫn
phân tích được với `null` và giao diện web chỉ đơn giản ẩn công tắc.

## CLI độc lập

```bash
# Giải mã capture_v8.bin và xuất bảng điều khiển HTML độc lập
cargo run --bin visualize -- capture_v8.bin

# Chỉ định đường dẫn đầu ra HTML tùy chỉnh và mở tự động trong trình duyệt mặc định
cargo run --bin visualize -- capture_v8.bin --output dashboard.html --open

# Xuất dữ liệu hiển thị JSON
cargo run --bin visualize -- capture_v8.bin --json csi_data.json

# Khởi động máy chủ web nhúng không đồng bộ
cargo run --bin visualize -- capture_v8.bin --serve --port 8080

# Đếm khe trên đúng 5 s đã yêu cầu, không phải 5.006 s đã ghi
cargo run --bin visualize -- capture_v8_internal.bin --pps 100 --duration 5
```

### Tùy chọn CLI

| Tùy chọn | Mô tả |
|---|---|
| `FILE` | Tệp ghi thô được viết bởi `collect` (mặc định: `capture_v8.bin`) |
| `-o, --output FILE` | Đường dẫn đích cho bảng điều khiển HTML độc lập (mặc định: `<stem>_heatmap.html`) |
| `--json FILE` | Đường dẫn xuất dữ liệu hiển thị JSON |
| `--pps PPS` | Tốc độ gói danh định, hiển thị là **Nominal** trên UI, dùng cho lưới khe chẩn đoán/độ chiếm chỗ và lưới DSP. Đây là tốc độ dự định, không phải phép đo. Không truyền thì `metadata.nominal_pps` là `null`, UI hiển thị mức hiển thị mặc định 20 PPS với kiểu chữ mờ, và lưới khe/DSP dùng tốc độ đo được |
| `--duration DUR` | Khoảng của lần chạy được yêu cầu, viết dạng `5`, `5s`, `500ms` hoặc `1m`. Nó đặt `total_slots = round(khoảng × slots/s)`, nên `--duration 5 --pps 100` báo 500 khe dù phần ghi có vượt hạn chót. Không truyền thì dùng khoảng đã ghi. Tệp capture không bao giờ bị cắt: bản ghi sau khoảng vẫn ở trong payload và được đếm vào `records_past_span` |
| `--no-dsp` | Bỏ qua DSP view tính sẵn để giữ payload nhỏ; công tắc DSP vẫn ẩn |
| `--dsp-interp M` | Phương pháp nội suy khi tái lấy mẫu: `nearest`, `linear` hoặc `cubic` (mặc định: `cubic`) |
| `--dsp-norm S` | Chuẩn hóa áp dụng chồng lên kết quả tái lấy mẫu: `none`, `per-subcarrier`, `per-sample` hoặc `min-max` (mặc định: `none`) |
| `--dsp-max-gap-ms MS` | Che các cột lưới có khoảng trống nguồn vượt `MS` mili giây (mặc định: không ngưỡng, mọi khoảng trống đều được bắc cầu) |
| `--serve` | Khởi động máy chủ web nhúng không đồng bộ |
| `--port PORT` | Cổng cho máy chủ web (mặc định: `8080`) |
| `--open` | Mở tệp HTML đã tạo hoặc URL máy chủ web trong trình duyệt hệ thống mặc định |
| `-q, --quiet` | Ẩn đầu ra văn bản tóm tắt |
| `-h, --help` | Hiển thị thông tin cách sử dụng |

## API thư viện

### Chuẩn bị dữ liệu hiển thị

```rust
use std::path::Path;
use rt_wireless_sensing::visualization::VisualizationData;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Giải mã và chuẩn bị dữ liệu từ tệp nhị phân
    let data = VisualizationData::from_file(Path::new("capture_v8.bin"))?;

    println!("Đã giải mã {} khung qua {} giây", 
        data.metadata.total_frames, 
        data.metadata.duration_seconds
    );

    // Xuất gói HTML độc lập (nhúng HTML, CSS, JS, và dữ liệu JSON)
    data.export_html(Path::new("csi_dashboard.html"))?;

    Ok(())
}
```

Truyền tốc độ gói đã cấu hình khi biết bản ghi bị thiếu mẫu, để lưới khe chẩn
đoán giữ đúng kích thước mong muốn:

```rust
use rt_wireless_sensing::visualization::{
    VisualizationData, VisualizationOptions, prepare_visualization_data_with_options,
};

// Tệp ngoại tuyến với PPS danh định tường minh.
let data = VisualizationData::from_file_with_pps(Path::new("capture_v8.bin"), Some(100.0))?;

// Hoặc từ các gói đã giải mã, kiểm soát đầy đủ dấu vết chẩn đoán.
let packets = rt_wireless_sensing::visualization::decode_packets(&bytes)?;
let data = prepare_visualization_data_with_options(
    &packets,
    Some("capture_v8.bin"),
    packets[0].csi.device_ticks_us,
    VisualizationOptions { nominal_pps: Some(100.0), capture_end: true },
)?;
```

### Đính kèm kết quả phân loại

```rust
let data = VisualizationData::from_file(Path::new("capture_v8.bin"))?
    .with_classification(
        Some("WaveHand".to_string()),
        Some(0.95),
        Some("Model v1.0 inference".to_string()),
    );

data.export_html(Path::new("predicted.html"))?;
```

### Chạy máy chủ web nhúng

```rust
use rt_wireless_sensing::visualization::{VisualizationData, serve_dashboard};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data = VisualizationData::from_file(std::path::Path::new("capture_v8.bin"))?;
    serve_dashboard(data, "127.0.0.1:8080").await?;
    Ok(())
}
```

### Chạy bảng điều khiển trực tiếp

`serve_dashboard` phục vụ một bộ dữ liệu tĩnh. Để cập nhật trực tiếp, sử dụng
`serve_dashboard_live` (hoặc `serve_dashboard_live_on` với `TcpListener` đã ràng buộc
trước) và cập nhật [`LiveDashboardSnapshot`] chia sẻ:

```rust
use std::sync::{Arc, RwLock};
use rt_wireless_sensing::visualization::{
    LiveDashboardSnapshot, serve_dashboard_live,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let state = Arc::new(RwLock::new(LiveDashboardSnapshot::Waiting {
        elapsed_seconds: 0.0,
        warmup_seconds: 3.0,
    }));

    // Nhà sản xuất có thể thay thế snapshot mỗi 500 ms:
    // *state.write().unwrap() = LiveDashboardSnapshot::Ready {
    //     data: Box::new(data),
    // };

    serve_dashboard_live(Arc::clone(&state), "127.0.0.1:8080").await?;
    Ok(())
}
```

`LiveDashboardSnapshot` có hai biến thể:

- `Waiting { elapsed_seconds, warmup_seconds }` — trình duyệt giữ overlay chờ
  và không vẽ heatmap.
- `Ready { data: Box<VisualizationData> }` — trình duyệt thay thế heatmap.

Mô-đun [`streaming`](streaming.md) sử dụng API này để xuất bản cửa sổ trượt 30 giây
mỗi 500 ms. Mã trình duyệt của nó thăm dò `/api/data` mỗi 500 ms và cũng
chấp nhận hình dạng `VisualizationData` tĩnh được phát bởi `serve_dashboard`.

## Điểm cuối máy chủ web

Khi chạy `serve_dashboard`, `serve_dashboard_live`, hoặc `visualize --serve`:
* `GET /` — Phục vụ trang HTML bảng điều khiển.
* `GET /api/data` — Trả về payload hiển thị hiện tại dưới dạng JSON.
* `GET /style.css` — Phục vụ bảng định kiểu.
* `GET /visualizer.js` — Phục vụ kịch bản hiển thị Canvas 2D.

Máy chủ tĩnh trả về [`VisualizationData`](#visualizationdata) trực tiếp.
Máy chủ trực tiếp trả về snapshot có thẻ:

```json
{"status":"waiting","elapsed_seconds":1.5,"warmup_seconds":3.0}
{"status":"ready","data":{"metadata":{...},"timestamps":[...],"amplitudes":[[...]],"classification":null}}
```

Cả hai máy chủ đều gửi `Cache-Control: no-store` cho `/api/data`.

## Phát trực tuyến theo thời gian thực

Để thu thập và hiển thị cùng lúc, sử dụng
lệnh [`streaming`](streaming.md) thay vì chạy `visualize --serve` trên
một tệp vẫn đang được ghi:

```bash
cargo run --bin streaming -- --ip 10.178.22.9 --output capture_v8.bin --pps 100 --port 8080
```

Trường metadata `nominal_pps` là số lượng khe được sử dụng bởi đầu ra độ chiếm
chỗ. Mô-đun phát trực tuyến đặt nó thành `--pps` được cấu hình (hoặc, với
`--internal`, thành `csi_target_pps` của thiết bị); nếu không có cả hai, nó vẫn là
`null` và lưới khe dùng `effective_pps` đo được, trong khi UI hiển thị mức mặc
định 20 PPS với kiểu chữ mờ bên cạnh.
