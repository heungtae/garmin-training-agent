use garmin_training_agent::{
    contract_consumer,
    operation_control::{
        host::{self, HostError},
        installation,
        paths::RuntimePaths,
        process_controller,
    },
};
use std::{ffi::OsString, fs, path::Path, process::ExitCode};

const HELP: &str = "Garmin Training Agent — Ubuntu 설치 및 실행 관리
사용법:
  install <일반 사용자 UID> <기본 GID>  관리자 권한으로 설치
  init                                 일반 사용자로 초기화
  run                                  수동 백그라운드 실행 시작
  stop                                 확인된 백그라운드 프로세스 중지
  remove                               관리자 권한으로 기본 제거 영향 확인
  remove --confirm <확인 값>            확인한 범위의 기본 제거 수행
  --help                               도움말
기본 제거는 데이터를 보존합니다. 데이터 삭제에는 별도 영향 확인과 자료 소유자 처리가 필요합니다.";

fn main() -> ExitCode {
    let arguments: Vec<OsString> = std::env::args_os().skip(1).collect();
    match execute(&arguments) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn execute(arguments: &[OsString]) -> Result<(), &'static str> {
    let args = arguments
        .iter()
        .map(|value| {
            value
                .to_str()
                .ok_or("인수가 올바르지 않습니다. 사용법은 --help를 확인하세요.")
        })
        .collect::<Result<Vec<_>, _>>()?;
    match args.as_slice() {
        [] | ["--help" | "-h"] => {
            println!("{HELP}");
            Ok(())
        }
        ["install", uid, gid] => install(uid, gid),
        ["init"] => runtime(true),
        ["run"] => runtime(false),
        ["stop"] => stop_runtime(),
        [
            "__worker",
            install_id,
            attempt,
            nonce,
            ready,
            stop,
            state_dir,
        ] => worker(
            install_id,
            attempt,
            nonce,
            Path::new(ready),
            Path::new(stop),
            Path::new(state_dir),
        ),
        ["remove"] => remove_installed(None),
        ["remove", "--confirm", confirmed] => remove_installed(Some(confirmed)),
        ["delete-data"] => Err(
            "데이터 삭제는 별도 영향 확인과 자료 소유자 처리가 필요합니다. 데이터에 변경을 가하지 않았습니다.",
        ),
        _ => Err("인수가 올바르지 않습니다. 사용법은 --help를 확인하세요."),
    }
}

fn worker(
    install_id: &str,
    attempt: &str,
    nonce: &str,
    ready: &Path,
    stop: &Path,
    state_dir: &Path,
) -> Result<(), &'static str> {
    #[cfg(feature = "test-support")]
    if RuntimePaths::discover().is_ok_and(|paths| paths.is_fixture())
        && std::env::var("GTA_TEST_WORKER_MODE").as_deref() == Ok("exit-before-ready")
    {
        return Err("test-support worker exit before readiness");
    }
    process_controller::worker(install_id, attempt, nonce, ready, stop, state_dir)
        .map_err(process_error)
}

fn install(uid: &str, gid: &str) -> Result<(), &'static str> {
    let paths = RuntimePaths::discover().map_err(host_error)?;
    let id = |value: &str| {
        value
            .parse::<u32>()
            .ok()
            .filter(|id| *id != 0)
            .ok_or("일반 사용자 UID와 기본 GID를 0보다 큰 숫자로 지정하세요.")
    };
    let (uid, gid) = (id(uid)?, id(gid)?);
    expect_admin(&paths)?;
    let _lock = installation::lock_management(&paths).map_err(host_error)?;
    installation::install(&paths, uid, gid).map_err(host_error)?;
    println!(
        "설치 완료. 지정한 일반 사용자로 {} init을 실행하세요.",
        paths.binary().display()
    );
    Ok(())
}

fn runtime(initialize: bool) -> Result<(), &'static str> {
    let paths = RuntimePaths::discover().map_err(host_error)?;
    host::check_os(&os_release(&paths)?).map_err(host_error)?;
    let uid = effective_uid()?;
    if uid == 0 && !paths.is_fixture() {
        return Err(host_error(HostError::RuntimeMustBeUnprivileged));
    }
    if !installation::binary_exists(&paths).map_err(host_error)? {
        return Err("설치된 실행 파일이 없습니다. 관리자에게 설치를 요청하세요.");
    }
    let _lock = installation::lock_runtime(&paths).map_err(host_error)?;
    paths.wait_test_barrier(if initialize { "init" } else { "run" });
    installation::ensure_no_pending_removal(&paths).map_err(host_error)?;
    if !installation::binary_exists(&paths).map_err(host_error)? {
        return Err("설치가 제거되었습니다. 관리자에게 설치 상태 확인을 요청하세요.");
    }
    installation::verify_binary_identity(&paths).map_err(host_error)?;
    let root = paths.data_root();
    if initialize {
        host::initialize(root, uid).map_err(host_error)?;
        println!("초기화 완료(INITIALIZED). 업무 설정과 예약 활성화는 별도로 확인해야 합니다.");
    } else {
        host::verify_initialized(root, uid).map_err(host_error)?;
        contract_consumer::verify_c01_registry(paths.registry_root())
            .map_err(|_| "필수 계약 등록 자료를 검증하지 못했습니다. 관리자에게 설치 자료 확인을 요청하세요.")?;
        let install_id = installation::installation_identity(&paths)
            .map_err(host_error)?
            .ok_or("설치 신원을 확인할 수 없습니다.")?;
        process_controller::start(&paths.binary(), root, &install_id).map_err(process_error)?;
        println!(
            "백그라운드 실행을 시작했습니다. 이번 시작 시도의 준비와 프로세스 생존을 확인했습니다."
        );
    }
    Ok(())
}

fn stop_runtime() -> Result<(), &'static str> {
    let paths = RuntimePaths::discover().map_err(host_error)?;
    host::check_os(&os_release(&paths)?).map_err(host_error)?;
    let uid = effective_uid()?;
    if uid == 0 && !paths.is_fixture() {
        return Err(host_error(HostError::RuntimeMustBeUnprivileged));
    }
    let _lock = installation::lock_runtime(&paths).map_err(host_error)?;
    paths.wait_test_barrier("stop");
    process_controller::stop(paths.data_root()).map_err(process_error)?;
    println!("백그라운드 프로세스의 정상 종료와 실행 부재를 확인했습니다.");
    Ok(())
}

const fn process_error(error: process_controller::ControllerError) -> &'static str {
    match error {
        process_controller::ControllerError::Busy => {
            "이미 실행 중이거나 상태 확인이 필요합니다. stop으로 상태를 확인하세요."
        }
        process_controller::ControllerError::AlreadyStopped => "이미 정상 중지된 상태입니다.",
        process_controller::ControllerError::Spawn => {
            "백그라운드 프로세스를 시작하지 못했습니다. 설치와 권한을 확인하세요."
        }
        process_controller::ControllerError::Readiness => {
            "30초 안에 이번 시작 시도의 준비와 생존을 확인하지 못했습니다."
        }
        process_controller::ControllerError::Identity => {
            "프로세스 소유 신원을 다시 확인하지 못해 작업을 보류했습니다."
        }
        process_controller::ControllerError::Unknown => {
            "프로세스 상태가 UNKNOWN/BLOCKED입니다. 상태를 대조하기 전에는 변경하지 마세요."
        }
    }
}

fn remove_installed(confirmation: Option<&str>) -> Result<(), &'static str> {
    let paths = RuntimePaths::discover().map_err(host_error)?;
    expect_admin(&paths)?;
    let lock = match installation::lock_existing_management(&paths).map_err(host_error)? {
        Some(lock) => lock,
        None => {
            if confirmation.is_some() {
                return Err("설치 상태가 변경되었습니다. 현재 상태를 확인한 후 다시 시도하세요.");
            }
            println!("제거할 설치가 없습니다. 기존 데이터는 보존합니다.");
            return Ok(());
        }
    };
    paths.wait_test_barrier("remove");
    installation::verify_binary_identity(&paths).map_err(host_error)?;
    let installed = installation::installation_identity(&paths).map_err(host_error)?;
    let pending = installation::pending_removal(&paths).map_err(host_error)?;

    if let (Some(pending), Some(installed)) = (&pending, &installed)
        && pending != installed
    {
        return Err(
            "확인한 제거 범위가 현재 상태와 다릅니다. remove를 실행해 영향을 다시 확인하세요.",
        );
    }
    let Some(identity) = pending.as_ref().or(installed.as_ref()) else {
        if confirmation.is_some() {
            return Err("설치 상태가 변경되었습니다. 현재 상태를 확인한 후 다시 시도하세요.");
        }
        println!("제거할 설치가 없습니다. 기존 데이터는 보존합니다.");
        return Ok(());
    };
    process_controller::removal_is_safe(paths.data_root(), identity).map_err(process_error)?;
    if confirmation.is_none() {
        if installed.is_some() {
            println!("제거 영향: 제품 실행 파일만 제거합니다. 기존 데이터는 보존합니다.");
        } else {
            println!(
                "이전 제거에서 실행 파일이 사라졌습니다. 현재 등록 상태를 대조해 제거 기록을 정리합니다."
            );
        }
        println!("기존 데이터, 진행 중 작업 및 관련 없는 등록은 보존합니다.");
        println!("같은 실행 파일에 remove --confirm {identity} 인수를 전달해 계속하세요.");
        return Ok(());
    }
    if confirmation != Some(identity.as_str()) {
        return Err(
            "확인한 제거 범위가 현재 상태와 다릅니다. remove를 실행해 영향을 다시 확인하세요.",
        );
    }
    process_controller::removal_is_safe(paths.data_root(), identity).map_err(process_error)?;
    installation::persist_removal(&paths, &lock, identity).map_err(host_error)?;
    if installation::installation_identity(&paths).map_err(host_error)? != installed {
        return Err(
            "확인한 제거 범위가 현재 상태와 다릅니다. remove를 실행해 영향을 다시 확인하세요.",
        );
    }
    installation::remove_binary(&paths, installed.as_deref()).map_err(|_| {
        "실행 파일 제거 결과가 미확인입니다. 보존한 제거 의도와 현재 설치 상태를 대조하여 다시 시도하세요."
    })?;
    installation::finish_removal(&paths, &lock).map_err(host_error)?;
    println!("제거 완료. 기존 데이터는 보존했습니다.");
    Ok(())
}

fn os_release(paths: &RuntimePaths) -> Result<String, &'static str> {
    #[cfg(feature = "test-support")]
    if paths.is_fixture() {
        return fs::read_to_string(paths.os_release())
            .map_err(|_| "OS 정보를 읽을 수 없습니다. /etc/os-release와 지원 환경을 확인하세요.");
    }
    fs::read_to_string(paths.os_release())
        .map_err(|_| "OS 정보를 읽을 수 없습니다. /etc/os-release와 지원 환경을 확인하세요.")
}

fn effective_uid() -> Result<u32, &'static str> {
    let error = "실행 권한을 확인할 수 없습니다. Ubuntu 프로세스 환경을 확인하세요.";
    let status = fs::read_to_string("/proc/self/status").map_err(|_| error)?;
    status
        .lines()
        .find_map(|line| {
            line.strip_prefix("Uid:")?
                .split_whitespace()
                .nth(1)?
                .parse()
                .ok()
        })
        .ok_or(error)
}

fn expect_admin(paths: &RuntimePaths) -> Result<(), &'static str> {
    if paths.is_fixture() {
        return Ok(());
    }
    host::validate_host(&os_release(paths)?, effective_uid()?).map_err(host_error)
}

const fn host_error(error: HostError) -> &'static str {
    match error {
        HostError::UnsupportedOs => "지원하지 않는 OS입니다. Ubuntu 24.04 이상에서 실행하세요.",
        HostError::AdminRequired => {
            "관리자 권한이 필요합니다. 관리자에게 설치 또는 제거를 요청하세요."
        }
        HostError::RuntimeMustBeUnprivileged => {
            "유효한 일반 사용자 UID·GID가 필요합니다. root가 아닌 계정을 확인하세요."
        }
        HostError::UnsafePath => {
            "설치 또는 데이터 경로의 소유자·권한·형식이 올바르지 않습니다. 관리자가 경로를 확인하세요."
        }
        HostError::Busy => "같은 종류의 작업이 진행 중입니다. 완료 후 상태를 다시 확인하세요.",
        HostError::State => {
            "설치 상태를 읽거나 저장하지 못했습니다. 저장 공간과 권한을 확인한 후 상태를 다시 확인하세요."
        }
        HostError::NotInitialized => {
            "초기화되지 않았습니다. 지정한 일반 사용자로 init을 실행하세요."
        }
        HostError::Conflict => {
            "기존 설치 또는 초기화 상태와 충돌합니다. 기존 데이터를 보존하고 관리자가 상태를 확인하세요."
        }
    }
}
