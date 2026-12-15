//! Raw CSI V9 record schema (with legacy V8 constants).
//!
//! On the `/espectre/v1/csi` stream every V9 record is:
//!
//! ```text
//! 60-byte HTTP frame prefix │ 58-byte CSI record header │ csi_len_bytes payload
//! ```
//!
//! This module defines the CSI record header only. The 60-byte transport prefix
//! and all parsing/validation live in [`crate::decoder`], so the two layers
//! cannot be confused with each other.
//!
//! The V9 layout mirrors `RawCsiRecordHeaderV9` in the custom firmware's
//! `src/cpp/runtime/csi_raw_record.h` (`<HBBBBIHHQQIBbbBbQIIBBB`): little-endian,
//! standard sizes, no alignment padding, packing into exactly 58 bytes. Compared
//! to legacy V8 (64 bytes), V9 drops the unused 8-byte `wifi_rx_start_ts_ns`
//! field and adds `agc_gain` (`u8`, offset 37) and `fft_gain` (`i8`, offset 38),
//! gated by [`RAW_CSI_FLAG_GAIN_VALID`].

/// Size of the legacy V8 CSI record header in bytes.
pub const CSI_HEADER_LEN_V8: u8 = 64;

/// Size of the V9 CSI record header in bytes.
///
/// The wire format allows a larger `header_len` (future versions may append
/// fields), but 58 is the size V9 defines and the size current firmware sends.
pub const CSI_HEADER_LEN_V9: u8 = 58;

/// Size of the current (V9) CSI record header in bytes.
pub const CSI_HEADER_LEN: u8 = CSI_HEADER_LEN_V9;

/// `magic` value of a CSI record: the ASCII bytes `"SC"` on the wire.
pub const RAW_CSI_RECORD_MAGIC: u16 = 0x4353;

/// Legacy V8 record version (upstream ESPectre format, 64-byte header).
pub const RAW_CSI_RECORD_VERSION_V8: u8 = 8;

/// Current V9 record version (custom firmware format, 58-byte header with
/// receiver gain fields).
pub const RAW_CSI_RECORD_VERSION_V9: u8 = 9;

/// Default record version targeted by this decoder (`V9`).
pub const RAW_CSI_RECORD_VERSION: u8 = RAW_CSI_RECORD_VERSION_V9;

/// Noise-floor sentinel meaning "the device could not measure it".
///
/// It is far below the thermal noise of a 20 MHz channel, so it can never be a
/// genuine reading. `noise_floor_dbm == -128` must be surfaced as "unknown".
pub const NOISE_FLOOR_INVALID_DBM: i8 = -128;

/// Largest CSI payload a raw record may carry.
///
/// The built-in pipeline sends 128 bytes (64 complex subcarriers); the format
/// limit is 512 bytes. The envelope's `record_len <= header_len + 512` encodes
/// the same bound, and the decoder checks both for clearer errors.
pub const MAX_PAYLOAD_BYTES: u16 = 512;

/// Number of complex subcarriers in the standard HT20 capture.
///
/// This schema owns the wire layout, so the canonical subcarrier count lives
/// here. The decoder does not assume this value — it uses each record's
/// `num_sc` — but current firmware sends 64, and the payload is already
/// normalized to the centered 64-subcarrier layout. Modules that need to
/// predict a normal capture's shape (for example "129 arrays in the `.npz`")
/// should use this constant instead of duplicating the literal.
pub const STANDARD_SUBCARRIERS: usize = 64;

// --- Bits of `CsiHeader::flags` (see `RawCsiRecordFlags`) -------------------

/// The hardware marked the first four payload bytes invalid.
///
/// The runtime still emits full-width frames with a known layout and zeroes the
/// affected values; in the classic layout this hits the DC bin and subcarrier
/// +1, and in the centered layout it hits bins 0 and 1.
pub const RAW_CSI_FLAG_FIRST_WORD_INVALID: u8 = 1 << 0;

/// `wifi_rx_ts_us` holds a driver receive timestamp and may be used.
pub const RAW_CSI_FLAG_WIFI_RX_TS_VALID: u8 = 1 << 1;

/// Legacy V8 flag bit for `wifi_rx_start_ts_ns`, which was removed in V9.
///
/// Kept as a named constant so bit 2 is documented and not reused accidentally.
pub const RAW_CSI_FLAG_WIFI_RX_START_TS_NS_VALID: u8 = 1 << 2;

/// The record is a fresh CSI sample (set on every emitted record).
pub const RAW_CSI_FLAG_FRESH: u8 = 1 << 3;

/// `agc_gain` and `fft_gain` hold the receiver gains the hardware applied to
/// this sample (V9 only).
///
/// Set only when gain reporting is enabled in firmware (`CONFIG_ESPECTRE_CSI_GAIN_REPORTING`)
/// and the chip supports it (S3, C3, C5, C6, C61). When clear, both gain fields
/// are `0` and mean "unknown", not "zero gain".
pub const RAW_CSI_FLAG_GAIN_VALID: u8 = 1 << 4;

/// One decoded CSI record header (V9 layout; legacy V8 records map into this
/// struct with `agc_gain = 0`, `fft_gain = 0`, and [`Self::gain_valid`] false).
///
/// The field order follows the V9 wire format exactly; see the module docs. All
/// integers are stored in host byte order after the decoder has converted them
/// from little-endian.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsiHeader {
    /// Must be [`RAW_CSI_RECORD_MAGIC`].
    pub magic: u16,
    /// Record version: [`RAW_CSI_RECORD_VERSION_V9`] (or legacy [`RAW_CSI_RECORD_VERSION_V8`]).
    pub version: u8,
    /// Size of this header; at least [`CSI_HEADER_LEN_V9`] for V9 (or [`CSI_HEADER_LEN_V8`] for V8).
    pub header_len: u8,
    /// `RawCsiChipType` code; see [`chip_name`].
    pub chip_code: u8,
    /// Bit set of the `RAW_CSI_FLAG_*` constants above.
    pub flags: u8,

    /// Stream sequence, saturated by the device at `u32::MAX`.
    pub seq_num: u32,
    /// Complex subcarriers in the payload; equals `csi_len_bytes / 2`.
    pub num_sc: u16,
    /// CSI payload size in bytes.
    pub csi_len_bytes: u16,

    /// Device identity. `0` is treated as "unknown".
    pub device_id: u64,
    /// Monotonic device time captured with the CSI sample, in microseconds.
    pub device_ticks_us: u64,
    /// Wi-Fi driver receive timestamp in microseconds; only valid when
    /// [`RAW_CSI_FLAG_WIFI_RX_TS_VALID`] is set. On classic ESP32 it uses a
    /// different clock than `device_ticks_us`.
    pub wifi_rx_ts_us: u32,

    /// Primary Wi-Fi channel the packet arrived on.
    pub channel: u8,
    /// RSSI in dBm.
    pub rssi_dbm: i8,
    /// Noise floor in dBm; `-128` means unknown (see
    /// [`NOISE_FLOOR_INVALID_DBM`]).
    pub noise_floor_dbm: i8,
    /// AGC gain index reported by the driver (V9 offset 37). Only meaningful
    /// when [`RAW_CSI_FLAG_GAIN_VALID`] is set; `0` otherwise.
    pub agc_gain: u8,
    /// FFT gain applied by the receiver (V9 offset 38). Only meaningful when
    /// [`RAW_CSI_FLAG_GAIN_VALID`] is set; `0` otherwise.
    pub fft_gain: i8,

    /// Copy of the HTTP prefix's `raw_send_backpressure_total`.
    pub transport_counter: u64,
    /// Copy of the HTTP prefix's `fresh_record_total`, saturated at `u32::MAX`.
    pub fresh_counter: u32,
    /// Copy of the HTTP prefix's `stream_sequence`, saturated at `u32::MAX`.
    pub request_counter: u32,

    /// `RawCsiPhyMode` code; see [`phy_mode_name`].
    pub phy_mode_code: u8,
    /// `RawCsiLtfType` code; see [`ltf_type_name`].
    pub ltf_type_code: u8,
    /// `RawCsiChannelWidth` code; see [`channel_width_name`].
    pub channel_width_code: u8,
}

impl CsiHeader {
    /// Whether the hardware flagged the first four payload bytes as invalid.
    pub fn first_word_invalid(&self) -> bool {
        self.flags & RAW_CSI_FLAG_FIRST_WORD_INVALID != 0
    }

    /// Whether `wifi_rx_ts_us` is meaningful.
    pub fn wifi_rx_ts_valid(&self) -> bool {
        self.flags & RAW_CSI_FLAG_WIFI_RX_TS_VALID != 0
    }

    /// Whether this record is a fresh sample.
    pub fn is_fresh(&self) -> bool {
        self.flags & RAW_CSI_FLAG_FRESH != 0
    }

    /// Whether `agc_gain` and `fft_gain` hold valid hardware gain readings.
    ///
    /// Always `false` for legacy V8 records and for V9 records captured with
    /// gain reporting disabled or on chips without gain control (classic ESP32,
    /// ESP32-S2).
    pub fn gain_valid(&self) -> bool {
        self.version >= RAW_CSI_RECORD_VERSION_V9 && (self.flags & RAW_CSI_FLAG_GAIN_VALID != 0)
    }

    /// The driver receive timestamp, or `None` when its validity bit is clear.
    pub fn valid_wifi_rx_ts_us(&self) -> Option<u32> {
        self.wifi_rx_ts_valid().then_some(self.wifi_rx_ts_us)
    }

    /// The noise floor, or `None` when the device sent the `-128` sentinel.
    pub fn valid_noise_floor_dbm(&self) -> Option<i8> {
        (self.noise_floor_dbm != NOISE_FLOOR_INVALID_DBM).then_some(self.noise_floor_dbm)
    }

    /// The AGC gain index, or `None` when [`Self::gain_valid`] is false.
    pub fn valid_agc_gain(&self) -> Option<u8> {
        self.gain_valid().then_some(self.agc_gain)
    }

    /// The FFT gain, or `None` when [`Self::gain_valid`] is false.
    pub fn valid_fft_gain(&self) -> Option<i8> {
        self.gain_valid().then_some(self.fft_gain)
    }

    /// The `(agc_gain, fft_gain)` pair, or `None` when [`Self::gain_valid`] is false.
    pub fn valid_gain(&self) -> Option<(u8, i8)> {
        self.gain_valid().then_some((self.agc_gain, self.fft_gain))
    }

    /// Human-readable chip name for [`CsiHeader::chip_code`].
    pub fn chip_name(&self) -> &'static str {
        chip_name(self.chip_code)
    }

    /// Human-readable PHY name for [`CsiHeader::phy_mode_code`].
    pub fn phy_mode_name(&self) -> &'static str {
        phy_mode_name(self.phy_mode_code)
    }

    /// Human-readable training-field name for [`CsiHeader::ltf_type_code`].
    pub fn ltf_type_name(&self) -> &'static str {
        ltf_type_name(self.ltf_type_code)
    }

    /// Human-readable channel-width name for
    /// [`CsiHeader::channel_width_code`].
    pub fn channel_width_name(&self) -> &'static str {
        channel_width_name(self.channel_width_code)
    }
}

/// Map a `RawCsiChipType` code to a readable name.
pub fn chip_name(code: u8) -> &'static str {
    match code {
        0 => "unknown",
        1 => "ESP32",
        2 => "S2",
        3 => "S3",
        4 => "C3",
        5 => "C5",
        6 => "C6",
        _ => "unknown",
    }
}

/// Map a `RawCsiPhyMode` code to a readable name.
pub fn phy_mode_name(code: u8) -> &'static str {
    match code {
        0 => "unknown",
        1 => "legacy",
        2 => "ht",
        3 => "vht",
        4 => "he-su",
        5 => "he-mu",
        6 => "he-ersu",
        7 => "he-tb",
        _ => "unknown",
    }
}

/// Map a `RawCsiLtfType` code to a readable name.
pub fn ltf_type_name(code: u8) -> &'static str {
    match code {
        0 => "unknown",
        1 => "lltf",
        2 => "ht-ltf",
        3 => "vht-ltf",
        4 => "he-ltf",
        _ => "unknown",
    }
}

/// Map a `RawCsiChannelWidth` code to a readable width in MHz (or `+`).
pub fn channel_width_name(code: u8) -> &'static str {
    match code {
        0 => "unknown",
        1 => "20",
        2 => "40",
        3 => "80",
        4 => "160",
        5 => "80+80",
        _ => "unknown",
    }
}
