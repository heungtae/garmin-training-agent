use std::{env, io::Write, os::unix::net::UnixStream, path::PathBuf};

fn main() {
    let args = env::args().skip(1).collect::<Vec<_>>();
    if args.len() != 7 || args[0] != "__worker" {
        std::process::exit(2);
    }
    let install_id = &args[1];
    let attempt_id = &args[2];
    let nonce = &args[3];
    let ready = PathBuf::from(&args[4]);
    let Ok(mut stream) = UnixStream::connect(ready) else {
        std::process::exit(3);
    };
    if write!(
        stream,
        "READY|{install_id}|{attempt_id}|{nonce}|{}",
        std::process::id()
    )
    .is_err()
    {
        std::process::exit(4);
    }
    // Close readiness and exit immediately, racing the parent's liveness check.
}
