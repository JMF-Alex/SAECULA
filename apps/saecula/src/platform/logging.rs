//! Logging: stderr in dev builds, `saecula.log` next to the executable in prod builds (which
//! have no console on Windows). `RUST_LOG` overrides the filter in both.

const DEFAULT_FILTER: &str = "info,wgpu_core=warn,wgpu_hal=warn,naga=warn";

pub fn init() {
    let mut builder = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(DEFAULT_FILTER));
    if !cfg!(feature = "dev") {
        let path = super::config::base_dir().join("saecula.log");
        match std::fs::File::create(&path) {
            Ok(file) => {
                builder.target(env_logger::Target::Pipe(Box::new(file)));
            }
            Err(e) => eprintln!("cannot write {}: {e}; logging to stderr", path.display()),
        }
    }
    builder.init();
}
