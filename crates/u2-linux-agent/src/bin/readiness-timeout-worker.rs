use std::{env, fs, path::PathBuf, thread, time::Duration};

fn main() {
    let args = env::args().skip(1).collect::<Vec<_>>();
    if args.len() != 7 || args[0] != "__worker" {
        std::process::exit(2);
    }
    let state_dir = PathBuf::from(&args[6]);
    if fs::write(
        state_dir.join("readiness-timeout-child-pid"),
        std::process::id().to_string(),
    )
    .is_err()
    {
        std::process::exit(3);
    }
    loop {
        thread::sleep(Duration::from_secs(1));
    }
}
