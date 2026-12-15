# CSI stream collection module

Source: [`src/collection.rs`](../src/collection.rs) · Standalone binary:
[`src/bin/collect.rs`](../src/bin/collect.rs)

This module talks to an ESP32 running this project's custom firmware (separate
from [ESPectre](https://github.com/francescopace/espectre) while reusing its
`/espectre/v1/csi` streaming endpoint and transport framing) and records the raw
CSI byte stream. It does not parse the bytes; that is the [decoder](decoder.md)'s
job.

## What one collection run does

1. `GET /espectre/v1/capabilities` to confirm the endpoint is reachable.
2. `GET /espectre/v1/sensing` to read the device's `traffic_generator_mode` and
   `csi_target_pps`. This is a **read**: the capture path never sends
   `PATCH /sensing` and never changes the device's mode (it is NVS-persistent
   and would outlive the run — see [device](device.md)).
3. Verify the mode matches `traffic_generator`; a mismatch stops the run with
   `CollectionError::WrongDeviceMode` before any file is created.
4. Send 4-byte UDP traffic markers (`F0 9F 91 BB`) at the configured PPS
   (external mode only).
5. Wait 200 ms (`startup_delay`) so the device starts sampling.
6. `GET /espectre/v1/csi` and copy every response chunk verbatim into the
   output file, overwriting it if it already exists.

With `--internal` (`TrafficGenerator::Internal`) the device produces its own
traffic instead: no markers are generated, and the device's own
`csi_target_pps` (read from `GET /sensing`) becomes the nominal rate. The
default output name then gains an `_internal` suffix
(`capture_v8_internal.bin`), which is how later consumers recover the mode.

With `--marker-free` (`send_markers: false`) the device stays in **external**
mode but step 4 is skipped: this process sends nothing, so another station — a
second ESP32, the access point, a phone — supplies the traffic. `--pps` keeps its
meaning as the cadence the operator **acknowledges**: when given, it is still
reported as the nominal rate (approximate by nature, since another station drives
the packets). Without `--pps`, nothing acknowledges a rate and `nominal_pps` is
`None`. The default output name gains a `_marker_free` suffix
(`capture_v8_marker_free.bin`). `--marker-free` and `--internal` are mutually
exclusive: both mean "send nothing", so combining them is a usage error.

The marker task is aborted when streaming ends or an error occurs. The call
returns when the device closes the stream (or the request fails), or earlier
when `max_duration` elapses.

`max_duration` is a **wall-clock deadline on the reader only**: it stops reading
when the deadline passes, and every chunk already received is written whole. A
5 s run at 100 PPS therefore writes about 500 records and usually one or two more
(the chunk in flight when the deadline fired), and the capture is never
truncated to its nominal length. Counting the slots of the run that was *asked
for* is the visualization's job — `visualize --duration 5` — so the capture file
stays a faithful record of what arrived.

## Important API

### `CollectionConfig`

Settings for one run. All fields are public, so struct-update syntax is the
usual way to change one value.

| Field | Type | Default | Meaning |
|---|---|---|---|
| `esp32_ip` | `String` | `"10.178.22.9"` | ESP32 address |
| `api_port` | `u16` | `62587` | ESPectre HTTP API port |
| `marker_port` | `u16` | `5555` | UDP marker port |
| `pps` | `u32` | `20` | Marker packets per second; must be non-zero in external mode. In internal mode it is only the *fallback* nominal rate |
| `traffic_generator` | `TrafficGenerator` | `External` | `External` sends the UDP markers; `Internal` lets the device generate traffic and sends nothing |
| `send_markers` | `bool` | `true` | `false` (`--marker-free`) keeps external mode but sends no markers: another station generates the traffic. Ignored by internal mode, and only reachable through `--marker-free` |
| `origin` | `String` | `"https://test.espectre.dev"` | HTTP `Origin` header |
| `output` | `PathBuf` | `"capture_v8.bin"` | Raw capture destination |
| `output_is_default` | `bool` | `true` | Whether `output` may gain the `_internal` / `_marker_free` suffix; every CLI `--output` clears it |
| `startup_delay` | `Duration` | `200 ms` | Wait between sensing-enable and `/csi` |
| `max_duration` | `Option<Duration>` | `None` | Stop recording after this long; `None` records until the stream ends |
| `verbose` | `bool` | `true` | Print progress for every received chunk to stderr |

Two recorded ip of ESP32:
- 10.178.22.9
- 10.178.22.62

### What `--pps` means

`--pps` is the **intended** rate the operator acknowledges, not a measurement.
It only approximates the true (effective) rate when this host actually generates
the traffic — external mode, which is the default. The two numbers are reported
separately: `--pps` becomes the *nominal* rate, while the capture's measured
`effective_pps` is derived from device clock deltas.

The built-in default `20` (`DEFAULT_PPS`) is a fallback for *sending markers*,
not a declared intent. So when no `--pps` was given, the nominal rate is `None`
(`nominal_pps: null`) rather than `20`: the dashboard then falls back to its own
display default and says so, instead of presenting the marker default as a rate
someone asked for. See [`NominalPpsSource`](#nominalppssource).

A `--marker-free` run follows the same rule: an explicit `--pps` is still the
acknowledged cadence and is reported (`nominal_pps: 100`), even though another
station drives the packets — so the number is approximate. With no `--pps`,
`nominal_pps` is `None` and the dashboard shows the measured rate.

Helpers:

- `CollectionConfig::default()` — the values above.
- `CollectionConfig::with_output(path)` — defaults with a different output.
- `config.base_url() -> String` — `http://<ip>:<port>/espectre/v1`.
- `config.markers_enabled() -> bool` — `true` only for an external run that
  still sends markers; the single predicate both capture paths branch on.
- `config.marker_period() -> Duration` — `1000 / pps` ms, clamped to at least
  1 ms.
- `config.marker_target() -> Result<SocketAddr, CollectionError>` — the UDP
  destination.
- `config.resolved_output() -> PathBuf` — the file actually written, with the
  mode suffix applied to a default name.
- `traffic_mode_from_filename(name)` / `marker_free_from_filename(name)` — read
  the `_internal` / `_marker_free` hints back out of a capture name.

### `collect`

```rust
pub async fn collect(
    config: &CollectionConfig,
) -> Result<CollectionSummary, CollectionError>
```

Runs the full sequence above. It is `async` and must be awaited inside a Tokio
runtime. Dropping the future aborts the HTTP request and the marker task.

Example:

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

Returned by `collect`:

| Field | Type | Meaning |
|---|---|---|
| `output` | `PathBuf` | File that was written |
| `bytes_written` | `u64` | Total body bytes copied |
| `duration` | `Duration` | Wall-clock duration of the streaming phase |
| `configured_pps` | `u32` | `--pps` in force (a fallback rate in internal mode) |
| `traffic_mode` | `TrafficGenerator` | Who produced the traffic this run recorded |
| `marker_free` | `bool` | `true` when this run sent no markers, i.e. another station supplied the traffic |
| `device_traffic_mode` | `Option<String>` | `traffic_generator_mode` reported by the device, verbatim |
| `nominal_pps` | `Option<f64>` | Nominal rate the run was planned around; `None` when nothing declared one |
| `nominal_pps_source` | `Option<NominalPpsSource>` | Where `nominal_pps` came from (`Device` / `Argument`); `None` with `nominal_pps` |
| `capabilities` | `String` | Raw JSON from `GET /capabilities` |

### `CollectionError`

| Variant | Cause |
|---|---|
| `Http(reqwest::Error)` | Request failed, non-2xx status, or body read failed |
| `Io(std::io::Error)` | Output file could not be created/written/flushed |
| `InvalidEndpoint { endpoint, source }` | ESP32 address is not a valid socket address |
| `InvalidConfig(String)` | Contradictory settings before any I/O, e.g. internal mode together with `send_markers: false` |
| `InvalidPps` | `pps == 0` while this run sends markers |
| `WrongDeviceMode(Box<device::Mismatch>)` | The device reports the other traffic mode than the one requested |
| `Device(device::DeviceError)` | Any other device failure surfaced while preparing the run |

Implements `Display` and `std::error::Error`; `?` works where
`CollectionError: Into<E>`.

### `NominalPpsSource`

The provenance of `CollectionSummary::nominal_pps`, serialized lowercase so the
dashboard can word the Packet Rate card correctly. There is no `Default`
variant: an unrequested rate is `None`, never a made-up number.

| Variant | Meaning |
|---|---|
| `Device` (`"device"`) | The device's own `csi_target_pps` (internal mode) |
| `Argument` (`"argument"`) | The operator's `--pps` |

## Standalone module

```bash
# Help and all options
cargo run --bin collect -- --help

# Default device, default output capture_v8.bin
cargo run --bin collect

# Explicit device and output
cargo run --bin collect -- --ip 10.178.22.9 --output capture_v8.bin

# Faster markers, no per-chunk progress
cargo run --bin collect -- --pps 50 --quiet

# Record for 20 seconds (unit defaults to seconds; ms/s/m/h also work)
cargo run --bin collect -- --duration 20

# Let the device generate the traffic instead of sending markers
cargo run --bin collect -- --internal --duration 5

# Record external traffic that another station generates
cargo run --bin collect -- --marker-free --duration 5
```

Options: `--ip`, `--api-port`, `--marker-port`, `--pps`, `--internal`,
`--marker-free`, `--origin`, `--output`, `--duration`, `--quiet`, `-h/--help`.

`--marker-port` is rejected together with `--internal` or `--marker-free`: both
of those create no sender, so a port choice would silently do nothing.
`--pps` stays accepted with `--marker-free` and keeps its meaning as the
acknowledged cadence.

The default binary (`cargo run` or
`cargo run --bin rt-wireless-sensing`) calls `collect` with
`CollectionConfig::default()`, so it needs no arguments. It accepts `--internal`
and `--marker-free`; for the rest of the options use `--bin collect`.

## Requirements

- The ESP32 must be reachable at `esp32_ip:api_port` and running ESPectre.
- UDP markers are sent to `esp32_ip:marker_port`; the device must already be in
  external-traffic mode (the module only *reads* the mode; switch it with
  `cargo run --bin device -- --mode external`). `--internal` needs no marker
  path, and `--marker-free` sends none, so it needs no reachable UDP path
  either — but it still requires the device to report `external`. A run whose
  requested mode contradicts the device's is refused with
  `CollectionError::WrongDeviceMode` instead of recording unexplained data.
- The output directory must already exist.

The resulting `.bin` is the input to [`saving`](saving.md).
