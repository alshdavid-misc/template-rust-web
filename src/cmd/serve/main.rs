use uhttp::file_server::FileServer;
use uhttp::file_server::TranspileOptions;

use super::handlers;

#[derive(Debug, clap::Parser)]
pub struct ServeCommand {
  /// Address to bind the HTTP server to
  #[clap(long, default_value = "0.0.0.0")]
  pub address: std::net::IpAddr,
  /// Port to bind the HTTP server to
  #[clap(long, default_value_t = 8080)]
  pub port: u16,
}

// Initialization and orchestration stay inline so the whole startup reads in one place.
#[allow(clippy::too_many_lines)]
pub async fn main(args: &ServeCommand) -> anyhow::Result<()> {
  let ctx = handlers::HandlerContext {};

  let mut app = uhttp::Router::new(ctx).with(uhttp::middleware::logger_default);

  app.get("/api/healthy/live", handlers::api_health_live_get);
  app.get("/*", uhttp::without_context(file_server()?));

  let server = uhttp::Server::builder()
    .handler(app.handler())
    .bind((args.address, args.port))
    .await?;

  println!("Serving on http://{}", server.local_addr());
  server.serve().await?;

  Ok(())
}

#[cfg(not(debug_assertions))]
fn file_server() -> anyhow::Result<uhttp::HandleFunc> {
  use uhttp::file_server::AsyncIncludeDirFileSystem;
  use uhttp::file_server::SourceMapMode;

  static STATIC_DIR: include_dir::Dir<'static> =
    include_dir::include_dir!("$CARGO_MANIFEST_DIR/src/cmd/serve/web");

  FileServer::builder()
    .file_system(AsyncIncludeDirFileSystem::new(STATIC_DIR.clone()))
    .root_dir("")
    .compress(true)
    .implicit_extensions(true)
    .fallback_route("index.html")
    .fallback_status(uhttp::StatusCode::OK)
    .cache(Arc::default())
    .transpile(
      TranspileOptions::builder()
        .source_maps(SourceMapMode::Linked)
        .minify(true)
        .build(),
    )
    .build()
}

#[cfg(debug_assertions)]
fn file_server() -> anyhow::Result<uhttp::HandleFunc> {
  FileServer::builder()
    .root_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src/cmd/serve/web"))
    .implicit_extensions(true)
    .fallback_route("index.html")
    .fallback_status(uhttp::StatusCode::OK)
    .transpile(TranspileOptions::builder().build())
    .build()
}
