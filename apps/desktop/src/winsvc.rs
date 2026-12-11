//! Windows: run as a service that starts at boot for every user.
//! A request to stop is honoured only after the 7-day wait; before that the
//! service keeps running (and Windows restarts it if it is killed).

use std::ffi::OsString;
use std::process::ExitCode;
use std::sync::mpsc;
use std::time::Duration;

use windows_service::service::{
    ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus, ServiceType,
};
use windows_service::service_control_handler::{self, ServiceControlHandlerResult};
use windows_service::{define_windows_service, service_dispatcher};

use crate::config::Config;
use crate::service::Engine;

pub const NAME: &str = "Pitypleasure";

define_windows_service!(ffi_service_main, service_main);

pub fn run() -> ExitCode {
    match service_dispatcher::start(NAME, ffi_service_main) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("pity: not started by Windows as a service: {e}");
            ExitCode::FAILURE
        }
    }
}

fn status(state: ServiceState, accept: ServiceControlAccept) -> ServiceStatus {
    ServiceStatus {
        service_type: ServiceType::OWN_PROCESS,
        current_state: state,
        controls_accepted: accept,
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::from_secs(5),
        process_id: None,
    }
}

fn service_main(_args: Vec<OsString>) {
    let eng = match Engine::start(Config::load()) {
        Ok(e) => e,
        Err(_) => return,
    };
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let gate = eng.clone();
    let handler = move |control| match control {
        ServiceControl::Stop => {
            if gate.may_remove() {
                let _ = stop_tx.send(());
            }
            ServiceControlHandlerResult::NoError
        }
        ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
        _ => ServiceControlHandlerResult::NotImplemented,
    };
    let Ok(handle) = service_control_handler::register(NAME, handler) else { return };
    let _ = handle.set_service_status(status(ServiceState::Running, ServiceControlAccept::STOP));
    let worker = eng.clone();
    std::thread::spawn(move || {
        let _ = worker.run();
        std::process::exit(1); // sockets failed: let Windows restart us
    });
    let _ = stop_rx.recv();
    let _ = handle.set_service_status(status(ServiceState::Stopped, ServiceControlAccept::empty()));
}
