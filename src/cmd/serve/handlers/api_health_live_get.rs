use super::HandlerContext;

pub async fn api_health_live_get(
  _req: uhttp::Request,
  res: uhttp::Response,
  _: HandlerContext,
) -> uhttp::HandlerResult {
  res
    .status(200)
    .json(serde_json::json!({ "status": "healthy" }))
}
