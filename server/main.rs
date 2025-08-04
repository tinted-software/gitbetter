use askama::Template;
use http_body_util::Full;
use hyper::body::Bytes;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper_util::rt::TokioIo;
use std::io::Cursor;
use std::net::SocketAddr;
use tokio::net::TcpListener;

#[derive(Template)]
#[template(path = "hello.html")]
struct HelloTemplate {}

async fn demo_repository(
	request: Request<hyper::body::Incoming>,
) -> Result<Response<Full<Bytes>>, hyper::Error> {
	if request.uri().path().starts_with("/demo.git") {
		if let Some(header) = request.headers().get("Git-Protocol") {
			if header != "version=2" {
				return Ok(Response::builder()
					.status(400)
					.body(Full::new(Bytes::from(
						"Unsupported Git protocol version",
					)))
					.unwrap());
			}
		} else {
			return Ok(Response::builder()
				.status(400)
				.body(Full::new(Bytes::from("Git-Protocol header is required")))
				.unwrap());
		}

		if request.uri().path() == "/demo.git/info/refs" {
			return Ok(Response::builder()
				.status(200)
				.header(
					"Content-Type",
					"application/x-git-upload-pack-advertisement",
				)
				.body(Full::new(Bytes::from(
					"001e# service=git-upload-pack\n0000\n",
				)))
				.unwrap());
		}
	}

	Ok(Response::builder()
		.status(200)
		.header("Content-Type", "text/html")
		.body(Full::new(Bytes::from(
			HelloTemplate {}
				.render()
				.unwrap_or_else(|_| "Error rendering template".to_string()),
		)))
		.unwrap())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
	tracing_subscriber::fmt::init();
	rustls_graviola::default_provider()
		.install_default()
		.unwrap();

	let addr: SocketAddr = "[::]:3000".parse().unwrap();
	let listener = TcpListener::bind(addr).await.unwrap();
	tracing::info!("Listening on {}", addr);

	loop {
		let (stream, _) = listener.accept().await?;
		let io = TokioIo::new(stream);

		tokio::task::spawn(async move {
			if let Err(err) = http1::Builder::new()
				.serve_connection(io, service_fn(demo_repository))
				.await
			{
				tracing::warn!("Error serving connection: {}", err);
			}
		});
	}
}
