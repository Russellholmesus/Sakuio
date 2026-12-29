//! SakuLink protocol types: control JSON envelope and SKTL telemetry frames.
//! SakuLink 协议类型：控制面 JSON 信封与 SKTL 遥测帧。

mod control;
mod ping;
mod sktl;
mod telemetry;

pub use control::{
    BasicInfoParams, ConfigParams, ControlMessage, ControlOp, HelloParams, SyncCommandItem,
    SyncReqParams, SyncRespParams, TelemetryAckParams, WelcomeParams,
    DEFAULT_TELEMETRY_INTERVAL_MS,
};
pub use ping::{
    AgentPingBatchParams, AgentPingBatchResultParams, AgentPingParams, AgentPingResultParams,
    METHOD_AGENT_PING, METHOD_AGENT_PING_BATCH, METHOD_AGENT_PING_BATCH_RESULT,
    METHOD_AGENT_PING_RESULT,
};
pub use sktl::{decode_sktl, encode_sktl, SkltPayload, SKTL_MAGIC};
pub use telemetry::{
    ConnectionsReport, CpuReport, GpuDetailedReport, GpuDeviceReport, GpuModelsReport, LoadReport,
    NetworkReport, TelemetryBatch, TelemetrySample, UsageReport,
};

/// SakuLink protocol version carried in control messages and SKTL headers.
/// 控制消息与 SKTL 头中携带的 SakuLink 协议版本。
pub const SAKULINK_VERSION: u8 = 1;
