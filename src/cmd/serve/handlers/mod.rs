mod api_health_live_get;

pub use api_health_live_get::api_health_live_get;

/// Simple object passed into handlers as state.
#[derive(Clone)]
pub struct HandlerContext {}
