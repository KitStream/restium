use std::process::ExitCode;

use clap::{Parser, Subcommand};

use restium::auth;
use restium::config::{AuthConfig, SpecFile, validate_spec};
use restium::http::HttpClient;
use restium::logging::Logger;
use restium::reconcile;

#[derive(Parser)]
#[command(name = "restium", about = "A declarative reconciling REST client")]
struct Cli {
    #[arg(long, env = "RESTIUM_JSON", help = "Enable structured JSON log output")]
    json: bool,

    #[arg(
        long,
        env = "RESTIUM_INSECURE_TLS",
        help = "Skip TLS certificate verification"
    )]
    insecure_tls: bool,

    #[arg(
        long,
        env = "RESTIUM_SIDECAR",
        help = "Keep process alive after completion"
    )]
    sidecar: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Converge API state to match the spec
    Reconcile {
        #[arg(long, env = "RESTIUM_SPEC", help = "Path to YAML spec file")]
        spec: String,
    },
    /// Validate spec file without making API calls
    Validate {
        #[arg(long, env = "RESTIUM_SPEC", help = "Path to YAML spec file")]
        spec: String,
    },
}

fn load_and_validate(spec_path: &str, logger: &Logger) -> Result<SpecFile, (u8, String)> {
    let spec_file = SpecFile::load(spec_path).map_err(|e| (2u8, e))?;
    let errors = validate_spec(&spec_file);
    if !errors.is_empty() {
        for err in &errors {
            logger.error(err, &[]);
        }
        return Err((2, format!("{} validation error(s) found", errors.len())));
    }
    Ok(spec_file)
}

/// Extract mTLS cert/key paths from the global auth config, if mTLS is configured.
fn extract_mtls_paths(spec: &SpecFile) -> (Option<&str>, Option<&str>) {
    match &spec.global.auth {
        Some(AuthConfig::Mtls {
            client_cert_path,
            client_key_path,
        }) => (
            Some(client_cert_path.as_str()),
            Some(client_key_path.as_str()),
        ),
        _ => (None, None),
    }
}

fn create_http_client(spec: &SpecFile, insecure_tls: bool) -> Result<HttpClient, (u8, String)> {
    let (mtls_cert, mtls_key) = extract_mtls_paths(spec);
    HttpClient::new(
        insecure_tls,
        spec.global.ca_bundle.as_deref(),
        mtls_cert,
        mtls_key,
    )
    .map_err(|e| (2u8, e))
}

fn execute(command: Commands, insecure_tls: bool, logger: &Logger) -> Result<(), (u8, String)> {
    match command {
        Commands::Reconcile { spec } => {
            let spec_file = load_and_validate(&spec, logger)?;
            let client = create_http_client(&spec_file, insecure_tls)?;

            let auth_provider = match &spec_file.global.auth {
                Some(config) => {
                    let provider = auth::create_auth_provider(config, Some(client.agent()))
                        .map_err(|e| (2u8, e))?;
                    Some(provider)
                }
                None => None,
            };

            let auth_ref = auth_provider
                .as_ref()
                .map(|p| p.as_ref() as &dyn restium::auth::AuthProvider);

            reconcile::reconcile(&spec_file, &client, auth_ref, logger).map_err(|e| (1u8, e))
        }
        Commands::Validate { spec } => {
            let spec_file = load_and_validate(&spec, logger)?;
            let count = spec_file.resources.len();
            logger.info("Validation passed", &[("resources", &count.to_string())]);
            Ok(())
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let logger = Logger::new(cli.json);

    let result = execute(cli.command, cli.insecure_tls, &logger);

    if cli.sidecar {
        match &result {
            Ok(()) => logger.info("Reconciliation complete", &[]),
            Err((_, message)) => logger.error(message, &[]),
        }
        logger.info("Sidecar mode: process will stay alive", &[]);
        loop {
            std::thread::park();
        }
    } else {
        match result {
            Ok(()) => ExitCode::SUCCESS,
            Err((code, message)) => {
                logger.error(&message, &[]);
                ExitCode::from(code)
            }
        }
    }
}
