mod actions;
mod audio_director;
mod audio_settings;
mod bridge;
mod http;
mod pairing;
mod policies;
mod session;
mod snapshot;
mod volume;
mod watchdog;
mod ws;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use clap::Parser;
use tokio::net::TcpListener;

use audio_director::Director;
use audio_settings::{AudioSettings, DEFAULT_PATH};
use bridge::Bridge;
use pairing::Pairing;
use policies::Policies;
use session::Sessions;
use volume::Volume;
use watchdog::Watchdog;

/// Everything a request handler needs. The HTTP and WebSocket layers share one bridge.
pub struct App {
    pub bridge: Arc<Bridge>,
    pub sessions: Arc<Sessions>,
    pub watchdog: Arc<Watchdog>,
    pub policies: Policies,
    pub volume: Volume,
    pub audio: Arc<AudioSettings>,
    pub director: Arc<Director>,
    pub pairing: Arc<Pairing>,
    pub static_dir: PathBuf,
    pub padd_control: bool,
}

#[derive(Parser)]
#[command(about = "duckwebd — the LAN phone page's Rust backend", version)]
struct Args {
    #[arg(long, default_value = "0.0.0.0")]
    host: String,
    #[arg(long, default_value_t = 8001)]
    port: u16,
    #[arg(long = "static", default_value = "static")]
    static_dir: PathBuf,
    #[arg(long, default_value = "/run/robotd.sock")]
    robot_socket: PathBuf,
    #[arg(long, default_value = "/etc/duckphone/token")]
    token_file: PathBuf,
    #[arg(long = "audio-config", default_value = DEFAULT_PATH)]
    audio_config: PathBuf,
    #[arg(long)]
    auth: bool,
    #[arg(long)]
    no_padd_control: bool,
    #[arg(long, default_value_t = 20)]
    subscribe_hz: u32,
    #[arg(short, long)]
    verbose: bool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                tracing_subscriber::EnvFilter::new(if args.verbose { "debug" } else { "info" })
            }),
        )
        .init();

    let padd_control = !args.no_padd_control;
    let bridge = Arc::new(Bridge::new(padd_control, args.robot_socket.clone()));
    bridge.start(args.subscribe_hz);

    let sessions = Arc::new(Sessions::new());
    let watchdog = Arc::new(Watchdog::new());
    watchdog.start(Arc::clone(&sessions), Arc::clone(&bridge));

    let audio = Arc::new(AudioSettings::new(Some(args.audio_config.clone())));
    let director = Arc::new(Director::new(
        Arc::clone(&bridge),
        Arc::clone(&sessions),
        Arc::clone(&audio),
    ));
    let pairing = Arc::new(Pairing::new(Some(args.token_file.clone()), args.auth));

    let app = Arc::new(App {
        bridge,
        sessions,
        watchdog,
        policies: Policies::new(),
        volume: Volume::new(),
        audio,
        director,
        pairing,
        static_dir: args.static_dir.clone(),
        padd_control,
    });

    let listener = TcpListener::bind((args.host.as_str(), args.port)).await?;
    app.director.start();
    let addr = listener.local_addr()?;
    tracing::info!(
        "duckwebd 已启动：http://{addr}/（静态目录 {}）",
        args.static_dir.display()
    );
    if app.pairing.enabled() {
        tracing::info!(
            "配对码校验已开启：{}（{}）",
            app.pairing.token(),
            args.token_file.display()
        );
    } else {
        tracing::info!("配对码校验已关闭（默认；需要时加 --auth）");
    }

    axum::serve(
        listener,
        http::router(app).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;
    Ok(())
}
