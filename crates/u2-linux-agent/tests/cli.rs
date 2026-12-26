use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::process::{Command, Output};
use std::{fs, path::PathBuf};

fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_garmin-training-agent"))
        .args(args)
        .env("SYNTHETIC_SECRET", "SYNTHETIC-marker-2jF85s")
        .output()
        .unwrap()
}

#[test]
fn help_describes_both_removal_confirmation_and_data_boundary() {
    let result = cli(&["--help"]);
    assert!(result.status.success());
    let stdout = String::from_utf8(result.stdout).unwrap();
    assert!(stdout.contains("remove --confirm"));
    assert!(stdout.contains("데이터"));
}

#[test]
fn unknown_arguments_hide_secret_and_protected_reference_markers() {
    let secret = "SYNTHETIC-marker-2jF85s";
    let protected_reference = "vaultref://SYNTHETIC-protected-reference";
    let result = cli(&["remove", "--confirm", secret, protected_reference]);
    assert!(!result.status.success());
    let stderr = String::from_utf8(result.stderr).unwrap();
    assert!(stderr.contains("사용법"));
    assert!(!stderr.contains(secret));
    assert!(!stderr.contains(protected_reference));
    let stdout = String::from_utf8(result.stdout).unwrap();
    assert!(!stdout.contains(secret));
    assert!(!stdout.contains(protected_reference));
}

#[test]
fn data_deletion_is_not_part_of_installation_removal() {
    let result = cli(&["delete-data"]);
    assert!(!result.status.success());
    assert!(
        String::from_utf8(result.stderr)
            .unwrap()
            .contains("자료 소유자")
    );
}

#[test]
fn invalid_runtime_identity_is_rejected_without_installing() {
    let result = cli(&["install", "0", "0"]);
    assert!(!result.status.success());
    assert!(
        String::from_utf8(result.stderr)
            .unwrap()
            .contains("일반 사용자")
    );
}

#[test]
fn manual_worker_start_persists_readiness_and_stop_reacquires_identity() {
    let dir = std::env::temp_dir().join(format!("gta-cli-worker-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir(&dir).unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
    fs::write(dir.join("synthetic-preserved-data"), "fixture-v1").unwrap();
    fs::set_permissions(
        dir.join("synthetic-preserved-data"),
        fs::Permissions::from_mode(0o600),
    )
    .unwrap();
    let executable = PathBuf::from(env!("CARGO_BIN_EXE_garmin-training-agent"));
    let identity = garmin_training_agent::operation_control::process_controller::start(
        &executable,
        &dir,
        "synthetic-install-id",
    )
    .unwrap();
    assert_eq!(identity.installation_id(), "synthetic-install-id");
    let state = fs::read_to_string(dir.join("background-process-state")).unwrap();
    let fields = state.lines().collect::<Vec<_>>();
    assert_eq!(fields.len(), 10);
    assert_eq!(fields[5], "synthetic-install-id");
    assert!(!fields[6].is_empty(), "attempt id must be persisted");
    assert!(!fields[7].is_empty(), "readiness nonce must be persisted");
    assert!(fields[9].starts_with("READY|synthetic-install-id|"));
    garmin_training_agent::operation_control::process_controller::stop(&dir).unwrap();
    assert_eq!(
        garmin_training_agent::operation_control::process_controller::stop(&dir),
        Err(garmin_training_agent::operation_control::process_controller::ControllerError::AlreadyStopped)
    );
    assert!(!dir.join("background-process-state").exists());
    assert_eq!(
        fs::read_to_string(dir.join("synthetic-preserved-data")).unwrap(),
        "fixture-v1"
    );
    assert!(
        garmin_training_agent::operation_control::process_controller::removal_is_safe(
            &dir,
            "synthetic-install-id"
        )
        .is_ok()
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn manual_worker_stop_uses_pidfd_when_stop_socket_path_is_unavailable() {
    let dir = std::env::temp_dir().join(format!(
        "gta-cli-pidfd-stop-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir(&dir).unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
    let executable = PathBuf::from(env!("CARGO_BIN_EXE_garmin-training-agent"));
    let identity = garmin_training_agent::operation_control::process_controller::start(
        &executable,
        &dir,
        "synthetic-install-id",
    )
    .unwrap();
    let state = fs::read_to_string(dir.join("background-process-state")).unwrap();
    let socket = state.lines().nth(8).expect("stop socket path");
    fs::remove_file(socket).unwrap();

    let result = garmin_training_agent::operation_control::process_controller::stop(&dir);
    if result.is_err() {
        // Avoid leaving a synthetic worker behind while recording the expected Red.
        let _ = identity.signal_verified(15);
    }
    assert!(
        result.is_ok(),
        "pidfd stop should work without the socket path: {result:?}"
    );
    assert!(!dir.join("background-process-state").exists());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn concurrent_start_for_one_installation_has_one_owner_and_a_busy_result() {
    use std::sync::{Arc, Barrier};

    let dir = std::env::temp_dir().join(format!(
        "gta-cli-concurrent-start-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir(&dir).unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
    let executable = PathBuf::from(env!("CARGO_BIN_EXE_garmin-training-agent"));
    let barrier = Arc::new(Barrier::new(3));
    let mut workers = Vec::new();
    for _ in 0..2 {
        let barrier = barrier.clone();
        let executable = executable.clone();
        let dir = dir.clone();
        workers.push(std::thread::spawn(move || {
            barrier.wait();
            garmin_training_agent::operation_control::process_controller::start(
                &executable,
                &dir,
                "synthetic-install-id",
            )
        }));
    }
    barrier.wait();
    let results = workers
        .into_iter()
        .map(|worker| worker.join().unwrap())
        .collect::<Vec<_>>();
    let successes = results.iter().filter(|result| result.is_ok()).count();
    let busy = results
        .iter()
        .filter(|result| matches!(result, Err(garmin_training_agent::operation_control::process_controller::ControllerError::Busy)))
        .count();
    if successes > 0 {
        let _ = garmin_training_agent::operation_control::process_controller::stop(&dir);
    }
    for identity in results.iter().filter_map(|result| result.as_ref().ok()) {
        let _ = identity.signal_verified(15);
    }
    assert_eq!(
        successes, 1,
        "exactly one start attempt must own the install"
    );
    assert_eq!(
        busy, 1,
        "the concurrent start must report Busy, not unknown state"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn stop_reconciles_attempt_receipt_after_cli_interruption() {
    let dir = std::env::temp_dir().join(format!(
        "gta-cli-stop-reconcile-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir(&dir).unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
    let executable = PathBuf::from(env!("CARGO_BIN_EXE_garmin-training-agent"));
    let identity = garmin_training_agent::operation_control::process_controller::start(
        &executable,
        &dir,
        "synthetic-install-id",
    )
    .unwrap();
    let state = fs::read_to_string(dir.join("background-process-state")).unwrap();
    let attempt = state.lines().nth(6).unwrap();
    identity.signal_verified(10).unwrap();
    let receipt = dir.join(format!("stopped-{attempt}"));
    for _ in 0..100 {
        if receipt.exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(
        receipt.is_file(),
        "worker must persist its attempt-bound receipt"
    );

    let result = garmin_training_agent::operation_control::process_controller::stop(&dir);
    assert!(
        result.is_ok(),
        "retry should reconcile the stop receipt: {result:?}"
    );
    assert!(!dir.join("background-process-state").exists());
    assert!(
        garmin_training_agent::operation_control::process_controller::removal_is_safe(
            &dir,
            "synthetic-install-id"
        )
        .is_ok()
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn concurrent_stop_and_remove_observation_do_not_report_unknown_state() {
    use std::sync::{Arc, Barrier};

    let dir = std::env::temp_dir().join(format!(
        "gta-cli-stop-remove-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir(&dir).unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
    let executable = PathBuf::from(env!("CARGO_BIN_EXE_garmin-training-agent"));
    garmin_training_agent::operation_control::process_controller::start(
        &executable,
        &dir,
        "synthetic-install-id",
    )
    .unwrap();

    let barrier = Arc::new(Barrier::new(3));
    let stop_dir = dir.clone();
    let stop_barrier = barrier.clone();
    let stop = std::thread::spawn(move || {
        stop_barrier.wait();
        garmin_training_agent::operation_control::process_controller::stop(&stop_dir)
    });
    let remove_dir = dir.clone();
    let remove_barrier = barrier.clone();
    let remove = std::thread::spawn(move || {
        remove_barrier.wait();
        garmin_training_agent::operation_control::process_controller::removal_is_safe(
            &remove_dir,
            "synthetic-install-id",
        )
    });
    barrier.wait();
    let stop_result = stop.join().unwrap();
    let remove_result = remove.join().unwrap();
    assert!(
        matches!(stop_result, Ok(()) | Err(garmin_training_agent::operation_control::process_controller::ControllerError::AlreadyStopped)),
        "stop must settle to normal stop, already stopped, or a known state; got {stop_result:?}"
    );
    assert!(
        matches!(remove_result, Ok(()) | Err(garmin_training_agent::operation_control::process_controller::ControllerError::Busy)),
        "remove observation must settle to safe or busy; got {remove_result:?}"
    );
    assert!(
        garmin_training_agent::operation_control::process_controller::removal_is_safe(
            &dir,
            "synthetic-install-id"
        )
        .is_ok()
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn confirmed_failed_spawn_can_be_retried_without_manual_state_cleanup() {
    let dir = std::env::temp_dir().join(format!(
        "gta-failed-start-retry-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir(&dir).unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
    let missing = dir.join("missing-executable");

    assert_eq!(
        garmin_training_agent::operation_control::process_controller::start(
            &missing,
            &dir,
            "synthetic-install-id"
        ),
        Err(garmin_training_agent::operation_control::process_controller::ControllerError::Spawn)
    );
    let history = fs::read_to_string(dir.join("background-process-history")).unwrap();
    assert!(history.starts_with("FAILED|synthetic-install-id|"));

    let executable = PathBuf::from(env!("CARGO_BIN_EXE_garmin-training-agent"));
    garmin_training_agent::operation_control::process_controller::start(
        &executable,
        &dir,
        "synthetic-install-id",
    )
    .unwrap();
    garmin_training_agent::operation_control::process_controller::stop(&dir).unwrap();
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn exited_start_attempt_can_be_retried_without_manual_state_cleanup() {
    let dir = std::env::temp_dir().join(format!(
        "gta-exited-start-retry-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir(&dir).unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
    let exited = PathBuf::from("/bin/false");

    assert_eq!(
        garmin_training_agent::operation_control::process_controller::start(
            &exited,
            &dir,
            "synthetic-install-id"
        ),
        Err(garmin_training_agent::operation_control::process_controller::ControllerError::Readiness)
    );
    let history = fs::read_to_string(dir.join("background-process-history")).unwrap();
    assert!(history.starts_with("FAILED|synthetic-install-id|"));

    let executable = PathBuf::from(env!("CARGO_BIN_EXE_garmin-training-agent"));
    garmin_training_agent::operation_control::process_controller::start(
        &executable,
        &dir,
        "synthetic-install-id",
    )
    .unwrap();
    garmin_training_agent::operation_control::process_controller::stop(&dir).unwrap();
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn readiness_peer_that_keeps_stream_open_is_reaped_at_the_deadline() {
    let dir = std::env::temp_dir().join(format!(
        "gta-readiness-open-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir(&dir).unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
    let started = std::time::Instant::now();
    let result = garmin_training_agent::operation_control::process_controller::start(
        &PathBuf::from(env!("CARGO_BIN_EXE_readiness-open-worker")),
        &dir,
        "synthetic-install-id",
    );
    let elapsed = started.elapsed();
    assert_eq!(
        result,
        Err(garmin_training_agent::operation_control::process_controller::ControllerError::Readiness)
    );
    assert!(elapsed >= std::time::Duration::from_secs(29));
    assert!(elapsed < std::time::Duration::from_secs(33));
    let pid = fs::read_to_string(dir.join("readiness-open-child-pid")).unwrap();
    assert!(!PathBuf::from(format!("/proc/{pid}")).exists());
    assert!(
        fs::read_to_string(dir.join("background-process-history"))
            .unwrap()
            .starts_with("FAILED|synthetic-install-id|")
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn controller_subprocess_entrypoint() {
    let Ok(action) = std::env::var("GTA_TEST_CONTROLLER_ACTION") else {
        return;
    };
    let dir = PathBuf::from(std::env::var_os("GTA_TEST_CONTROLLER_DIR").unwrap());
    let install_id = "synthetic-install-id";
    let barrier = PathBuf::from(std::env::var_os("GTA_TEST_CONTROLLER_BARRIER").unwrap());
    let result = PathBuf::from(std::env::var_os("GTA_TEST_CONTROLLER_RESULT").unwrap());
    for _ in 0..500 {
        if barrier.exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    let outcome = match action.as_str() {
        "start" => garmin_training_agent::operation_control::process_controller::start(
            &PathBuf::from(env!("CARGO_BIN_EXE_garmin-training-agent")),
            &dir,
            install_id,
        )
        .map(|_| "OK".to_owned())
        .unwrap_or_else(|error| format!("ERR:{error:?}")),
        "stop" => garmin_training_agent::operation_control::process_controller::stop(&dir)
            .map(|_| "OK".to_owned())
            .unwrap_or_else(|error| format!("ERR:{error:?}")),
        "remove" => garmin_training_agent::operation_control::process_controller::removal_is_safe(
            &dir, install_id,
        )
        .map(|_| "OK".to_owned())
        .unwrap_or_else(|error| format!("ERR:{error:?}")),
        _ => panic!("unsupported helper action"),
    };
    fs::write(result, outcome).unwrap();
}

fn spawn_controller_subprocess(
    action: &str,
    dir: &PathBuf,
    barrier: &PathBuf,
    result: &PathBuf,
) -> std::process::Child {
    std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "controller_subprocess_entrypoint", "--nocapture"])
        .env("GTA_TEST_CONTROLLER_ACTION", action)
        .env("GTA_TEST_CONTROLLER_DIR", dir)
        .env("GTA_TEST_CONTROLLER_BARRIER", barrier)
        .env("GTA_TEST_CONTROLLER_RESULT", result)
        .spawn()
        .unwrap()
}

#[test]
fn independent_controller_processes_serialize_start_and_stop_remove_races() {
    let dir = std::env::temp_dir().join(format!(
        "gta-controller-process-race-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir(&dir).unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
    let barrier = dir.join("release-start");
    let one = dir.join("start-one.result");
    let two = dir.join("start-two.result");
    let child_one = spawn_controller_subprocess("start", &dir, &barrier, &one);
    let child_two = spawn_controller_subprocess("start", &dir, &barrier, &two);
    fs::write(&barrier, "go").unwrap();
    assert!(child_one.wait_with_output().unwrap().status.success());
    assert!(child_two.wait_with_output().unwrap().status.success());
    let outcomes = [
        fs::read_to_string(one).unwrap(),
        fs::read_to_string(two).unwrap(),
    ];
    assert_eq!(
        outcomes.iter().filter(|value| **value == "OK").count(),
        1,
        "{outcomes:?}"
    );
    assert_eq!(
        outcomes
            .iter()
            .filter(|value| **value == "ERR:Busy")
            .count(),
        1,
        "{outcomes:?}"
    );
    garmin_training_agent::operation_control::process_controller::stop(&dir).unwrap();

    let executable = PathBuf::from(env!("CARGO_BIN_EXE_garmin-training-agent"));
    garmin_training_agent::operation_control::process_controller::start(
        &executable,
        &dir,
        "synthetic-install-id",
    )
    .unwrap();
    let barrier = dir.join("release-stop-remove");
    let stop_result = dir.join("stop.result");
    let remove_result = dir.join("remove.result");
    let stop_child = spawn_controller_subprocess("stop", &dir, &barrier, &stop_result);
    let remove_child = spawn_controller_subprocess("remove", &dir, &barrier, &remove_result);
    fs::write(&barrier, "go").unwrap();
    assert!(stop_child.wait_with_output().unwrap().status.success());
    assert!(remove_child.wait_with_output().unwrap().status.success());
    assert_eq!(fs::read_to_string(stop_result).unwrap(), "OK");
    let remove_outcome = fs::read_to_string(remove_result).unwrap();
    assert!(
        remove_outcome == "OK" || remove_outcome == "ERR:Busy",
        "{remove_outcome}"
    );
    assert!(
        garmin_training_agent::operation_control::process_controller::removal_is_safe(
            &dir,
            "synthetic-install-id"
        )
        .is_ok()
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn start_never_reports_success_when_worker_exits_after_readiness_commit() {
    let dir = std::env::temp_dir().join(format!(
        "gta-cli-readiness-exit-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir(&dir).unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
    let executable = PathBuf::from(env!("CARGO_BIN_EXE_readiness-exit-worker"));
    let result = garmin_training_agent::operation_control::process_controller::start(
        &executable,
        &dir,
        "synthetic-install-id",
    );
    if let Ok(identity) = &result {
        let _ = identity.signal_verified(15);
    }
    assert!(
        matches!(
            result,
            Err(garmin_training_agent::operation_control::process_controller::ControllerError::Readiness)
                | Err(garmin_training_agent::operation_control::process_controller::ControllerError::Identity)
        ),
        "start must prioritize the worker exit before returning success; got {result:?}"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn readiness_timeout_terminates_and_reaps_the_unready_child() {
    let dir = std::env::temp_dir().join(format!(
        "gta-cli-readiness-timeout-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir(&dir).unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
    let executable = PathBuf::from(env!("CARGO_BIN_EXE_readiness-timeout-worker"));
    let result = garmin_training_agent::operation_control::process_controller::start(
        &executable,
        &dir,
        "synthetic-install-id",
    );
    let pid = fs::read_to_string(dir.join("readiness-timeout-child-pid"))
        .unwrap()
        .parse::<u32>()
        .unwrap();
    if result.is_err() {
        // Cleanup for Red runs where the implementation leaves the child alive.
        let child_exe = fs::metadata(&executable).unwrap();
        if let Ok(running_exe) = fs::metadata(format!("/proc/{pid}/exe"))
            && (running_exe.dev(), running_exe.ino()) == (child_exe.dev(), child_exe.ino())
        {
            // SAFETY: process identity was matched against this fixture's executable.
            let _ = unsafe { libc::kill(pid as i32, libc::SIGKILL) };
        }
    }
    assert!(
        matches!(result, Err(garmin_training_agent::operation_control::process_controller::ControllerError::Readiness)),
        "unready child should time out: {result:?}"
    );
    assert!(
        !std::path::Path::new(&format!("/proc/{pid}")).exists(),
        "timed-out child must be terminated and reaped"
    );
    fs::remove_dir_all(dir).unwrap();
}
