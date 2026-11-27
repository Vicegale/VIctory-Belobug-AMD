//! Without Windows there is no host to check emitted shaders on: no
//! `dxil.dll` to validate them (`--validate`) and no D3D12 device to make
//! pipelines of them (`--pipelines`, `VICTORY_PAIRS`). These stand-ins
//! take the place of `victory_shader::emit::{host, validator}` there:
//! asking for either fails with the reason, and the translation itself
//! runs as on Windows.
//!
//! Neither type has a value, so the methods past `new`/`load` cannot run.

use victory_shader::emit::HostShader;

/// What `Host::new` says off Windows.
const NO_DEVICE: &str = "pipelines need the Windows D3D12 host";

/// No D3D12 device off Windows.
pub(crate) enum Host {}

impl Host {
    pub(crate) fn new(_warp: bool) -> Result<Self, String> {
        Err(NO_DEVICE.into())
    }

    pub(crate) fn adapter_name(&self) -> Option<String> {
        match *self {}
    }

    pub(crate) fn translation_caps(&self) -> Option<(u32, bool)> {
        match *self {}
    }

    pub(crate) fn pipeline(&self, _: &HostShader, _: &HostShader) -> Result<(), String> {
        match *self {}
    }

    pub(crate) fn compute_pipeline(&self, _: &HostShader) -> Result<(), String> {
        match *self {}
    }

    pub(crate) fn mesh_pipeline(&self, _: &HostShader, _: &HostShader) -> Result<(), String> {
        match *self {}
    }
}

/// The vertex shader a pixel shader is paired with to make a pipeline.
pub(crate) fn stub_vs(_: &HostShader) -> Result<HostShader, String> {
    Err(NO_DEVICE.into())
}

/// The pixel shader paired with a vertex or mesh shader; asked for only
/// beside a `Host`, which does not exist here.
pub(crate) fn stub_ps() -> HostShader {
    unreachable!("{NO_DEVICE}")
}

/// No `dxil.dll` off Windows.
pub(crate) enum Validator {}

impl Validator {
    pub(crate) fn default_path() -> Option<std::path::PathBuf> {
        None
    }

    pub(crate) fn load(_: Option<&std::path::Path>) -> Result<Self, String> {
        Err("validation needs dxil.dll, which only runs on Windows".into())
    }

    pub(crate) fn validate(&mut self, _: &mut [u8]) -> Result<(), String> {
        match *self {}
    }
}
