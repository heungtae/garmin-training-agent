#![cfg(feature = "test-support")]

use std::{
    fs,
    os::unix::fs::{DirBuilderExt, PermissionsExt},
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const RELEASE: &str = include_str!("fixtures/c01-release-v1.json");

struct Fixture(PathBuf);

fn allocate_fixture_root(parent: &Path, prefix: &str, limit: usize) -> std::io::Result<PathBuf> {
    for attempt in 0..limit {
        let root = parent.join(format!("{prefix}-{attempt}"));
        match fs::DirBuilder::new().mode(0o700).create(&root) {
            Ok(()) => return Ok(root),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "fixture root collision retry limit exhausted",
    ))
}

#[test]
fn fixture_root_collision_preserves_existing_directory_and_retries() {
    let parent = std::env::temp_dir().join(format!(
        "gta-collision-test-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&parent).unwrap();
    let occupied = parent.join("candidate-0");
    fs::create_dir(&occupied).unwrap();
    fs::write(occupied.join("marker"), "keep").unwrap();
    let root = allocate_fixture_root(&parent, "candidate", 2).unwrap();
    assert_eq!(root, parent.join("candidate-1"));
    assert_eq!(fs::read_to_string(occupied.join("marker")).unwrap(), "keep");
    assert_eq!(
        fs::metadata(&root).unwrap().permissions().mode() & 0o777,
        0o700
    );
    fs::remove_dir_all(parent).unwrap();
}

#[test]
fn fixture_root_collision_limit_returns_error_without_deleting_candidates() {
    let parent = std::env::temp_dir().join(format!(
        "gta-collision-limit-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&parent).unwrap();
    fs::create_dir(parent.join("candidate-0")).unwrap();
    let error = allocate_fixture_root(&parent, "candidate", 1).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
    assert!(parent.join("candidate-0").is_dir());
    fs::remove_dir_all(parent).unwrap();
}

impl Fixture {
    fn new() -> Self {
        let prefix = format!(
            "gta-cli-fixture-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
        );
        let root = allocate_fixture_root(&std::env::temp_dir(), &prefix, 128)
            .expect("failed to allocate private fixture root");
        fs::write(root.join("os-release"), "ID=ubuntu\nVERSION_ID=24.04\n").unwrap();
        let registry = root.join("registry");
        fs::create_dir(&registry).unwrap();
        let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for name in [
            "common.schema.json",
            "C01.schema.json",
            "C03.schema.json",
            "C04.schema.json",
            "C05.schema.json",
            "C06.schema.json",
            "C07.schema.json",
            "C08.schema.json",
        ] {
            fs::copy(workspace.join("spec/u1").join(name), registry.join(name)).unwrap();
        }
        fs::copy(
            workspace.join("tests/u1/contract-cases.json"),
            registry.join("contract-cases.json"),
        )
        .unwrap();
        fs::write(registry.join("release.json"), RELEASE).unwrap();
        Self(root)
    }

    fn env_command(&self, command: &Path) -> Command {
        let mut process = Command::new(command);
        process.env("GTA_TEST_ROOT", &self.0);
        process
    }

    fn install(&self) -> PathBuf {
        let uid = unsafe { libc::geteuid() };
        let gid = unsafe { libc::getegid() };
        let output = self
            .env_command(Path::new(env!("CARGO_BIN_EXE_garmin-training-agent")))
            .args(["install", &uid.to_string(), &gid.to_string()])
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        self.0.join("install/garmin-training-agent")
    }

    fn run(&self, binary: &Path, args: &[&str]) -> Output {
        self.env_command(binary).args(args).output().unwrap()
    }

    fn run_with_worker_mode(&self, binary: &Path, mode: &str) -> Output {
        self.env_command(binary)
            .env("GTA_TEST_WORKER_MODE", mode)
            .arg("run")
            .output()
            .unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn wait_for(path: &Path) {
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while !path.exists() && std::time::Instant::now() < deadline {
        thread::sleep(Duration::from_millis(5));
    }
    assert!(
        path.exists(),
        "barrier marker was not created: {}",
        path.display()
    );
}

#[test]
fn installed_cli_checks_c01_before_run_and_preserves_data_through_stop() {
    let fixture = Fixture::new();
    let binary = fixture.install();
    assert!(fixture.run(&binary, &["init"]).status.success());
    let root = fixture.0.join("data");
    fs::write(root.join("preserved-user-data"), "synthetic").unwrap();
    fs::remove_file(fixture.0.join("registry/release.json")).unwrap();
    let rejected = fixture.run(&binary, &["run"]);
    assert!(!rejected.status.success());
    assert!(
        !root.join("background-process-history").exists(),
        "C01 rejection must precede attempt writes"
    );
    fs::write(fixture.0.join("registry/release.json"), RELEASE).unwrap();
    let started = fixture.run(&binary, &["run"]);
    assert!(started.status.success(), "{started:?}");
    assert!(fixture.run(&binary, &["stop"]).status.success());
    assert_eq!(
        fs::read_to_string(root.join("preserved-user-data")).unwrap(),
        "synthetic"
    );
}

#[test]
fn separate_installed_cli_processes_serialize_concurrent_run_attempts() {
    let fixture = Fixture::new();
    let binary = fixture.install();
    assert!(fixture.run(&binary, &["init"]).status.success());
    let barriers = fixture.0.join("barriers");
    fs::create_dir(&barriers).unwrap();
    let first = fixture
        .env_command(&binary)
        .env("GTA_TEST_BARRIER_STAGE", "run")
        .arg("run")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    wait_for(&barriers.join("run.entered"));
    let second = fixture
        .env_command(&binary)
        .arg("run")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    thread::sleep(Duration::from_millis(30));
    fs::write(barriers.join("run.release"), "go").unwrap();
    let first_output = first.wait_with_output().unwrap();
    let second_output = second.wait_with_output().unwrap();
    assert!(first_output.status.success(), "{first_output:?}");
    assert!(
        !second_output.status.success(),
        "only one process may start: {second_output:?}"
    );
    let stopped = fixture.run(&binary, &["stop"]);
    assert!(stopped.status.success(), "{stopped:?}");
}

#[test]
fn installed_cli_early_worker_exit_is_a_failed_attempt_and_can_be_retried() {
    let fixture = Fixture::new();
    let binary = fixture.install();
    assert!(fixture.run(&binary, &["init"]).status.success());
    let failed = fixture.run_with_worker_mode(&binary, "exit-before-ready");
    assert!(
        !failed.status.success(),
        "an early worker exit must not report run success"
    );
    let history = fs::read_to_string(fixture.0.join("data/background-process-history")).unwrap();
    assert!(history.starts_with("FAILED|"), "{history}");
    let retried = fixture.run(&binary, &["run"]);
    assert!(retried.status.success(), "{retried:?}");
    assert!(fixture.run(&binary, &["stop"]).status.success());
}

#[test]
fn installed_cli_init_and_remove_interleaving_fails_busy_then_removes_confirmed_state() {
    let fixture = Fixture::new();
    let binary = fixture.install();
    let barriers = fixture.0.join("barriers");
    fs::create_dir(&barriers).unwrap();
    let init = fixture
        .env_command(&binary)
        .env("GTA_TEST_BARRIER_STAGE", "init")
        .arg("init")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    wait_for(&barriers.join("init.entered"));
    let remove_during_init = fixture.run(&binary, &["remove"]);
    assert!(
        !remove_during_init.status.success(),
        "remove must fail busy while init owns the installation lock"
    );
    fs::write(barriers.join("init.release"), "go").unwrap();
    let init_output = init.wait_with_output().unwrap();
    assert!(init_output.status.success(), "{init_output:?}");
    let impact = fixture.run(&binary, &["remove"]);
    assert!(impact.status.success(), "{impact:?}");
    let confirmation = String::from_utf8(impact.stdout)
        .unwrap()
        .lines()
        .find_map(|line| line.strip_prefix("같은 실행 파일에 remove --confirm "))
        .and_then(|line| line.split_whitespace().next())
        .expect("remove should print its exact confirmation scope")
        .to_owned();
    let removed = fixture.run(&binary, &["remove", "--confirm", &confirmation]);
    assert!(removed.status.success(), "{removed:?}");
    assert!(!binary.exists());
}

#[test]
fn fixture_root_symlink_is_rejected_without_creating_external_state() {
    use std::os::unix::fs::symlink;
    let fixture = Fixture::new();
    let alias = fixture.0.with_extension("alias");
    symlink(&fixture.0, &alias).unwrap();
    let uid = unsafe { libc::geteuid() };
    let gid = unsafe { libc::getegid() };
    let output = Command::new(env!("CARGO_BIN_EXE_garmin-training-agent"))
        .env("GTA_TEST_ROOT", &alias)
        .args(["install", &uid.to_string(), &gid.to_string()])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(!fixture.0.join("install").exists());
    let _ = fs::remove_file(alias);
}

#[test]
fn installed_cli_stop_and_confirmed_remove_keep_the_data_boundary() {
    let fixture = Fixture::new();
    let binary = fixture.install();
    assert!(fixture.run(&binary, &["init"]).status.success());
    assert!(fixture.run(&binary, &["run"]).status.success());
    let data = fixture.0.join("data");
    fs::write(data.join("preserved-user-data"), "synthetic").unwrap();

    let barriers = fixture.0.join("barriers");
    fs::create_dir(&barriers).unwrap();
    let mut stop = fixture
        .env_command(&binary)
        .env("GTA_TEST_BARRIER_STAGE", "stop")
        .arg("stop")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    wait_for(&barriers.join("stop.entered"));
    let remove = fixture
        .env_command(&binary)
        .arg("remove")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    thread::sleep(Duration::from_millis(30));
    stop.kill().unwrap();
    let stop_output = stop.wait_with_output().unwrap();
    let remove_output = remove.wait_with_output().unwrap();
    assert!(
        !stop_output.status.success(),
        "stop was intentionally interrupted"
    );
    assert!(
        !remove_output.status.success(),
        "remove must fail busy while stop owns the lock or the worker is active: {remove_output:?}"
    );
    let retried_stop = fixture.run(&binary, &["stop"]);
    assert!(retried_stop.status.success(), "{retried_stop:?}");
    let impact = fixture.run(&binary, &["remove"]);
    assert!(impact.status.success(), "{impact:?}");
    let stdout = String::from_utf8(impact.stdout).unwrap();
    let confirmation = stdout
        .lines()
        .find_map(|line| line.strip_prefix("같은 실행 파일에 remove --confirm "))
        .and_then(|line| line.split_whitespace().next())
        .expect("remove should print its exact confirmation scope");
    let removed = fixture.run(&binary, &["remove", "--confirm", confirmation]);
    assert!(removed.status.success(), "{removed:?}");
    assert!(!binary.exists());
    assert_eq!(
        fs::read_to_string(data.join("preserved-user-data")).unwrap(),
        "synthetic"
    );
}

#[test]
fn installed_cli_can_remove_a_confirmed_never_started_install() {
    let fixture = Fixture::new();
    let binary = fixture.install();
    let data = fixture.0.join("data");
    fs::write(data.join("preserved-user-data"), "synthetic").unwrap();
    let impact = fixture.run(&binary, &["remove"]);
    assert!(impact.status.success(), "{impact:?}");
    let stdout = String::from_utf8(impact.stdout).unwrap();
    let confirmation = stdout
        .lines()
        .find_map(|line| line.strip_prefix("같은 실행 파일에 remove --confirm "))
        .and_then(|line| line.split_whitespace().next())
        .expect("never-started remove should print confirmation scope");
    let removed = fixture.run(&binary, &["remove", "--confirm", confirmation]);
    assert!(removed.status.success(), "{removed:?}");
    assert!(!binary.exists());
    assert_eq!(
        fs::read_to_string(data.join("preserved-user-data")).unwrap(),
        "synthetic"
    );
}
