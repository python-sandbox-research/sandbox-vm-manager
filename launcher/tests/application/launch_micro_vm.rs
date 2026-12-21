use std::cell::Cell;
use vm_launcher::error::Error;
use vm_launcher::launches::application::application_error::ApplicationError;
use vm_launcher::launches::application::dto::launch_outcome::LaunchOutcome;
use vm_launcher::launches::application::ports::launch_control::LaunchControl;
use vm_launcher::launches::application::ports::running_vm::RunningVm;
use vm_launcher::launches::application::ports::runtime_profiles::RuntimeProfiles;
use vm_launcher::launches::application::ports::vm_launcher::VmLauncher;
use vm_launcher::launches::application::use_cases::launch_micro_vm::LaunchMicroVm;
use vm_launcher::launches::domain::runtime::runtime_id::{RuntimeId, runtime_id};
use vm_launcher::launches::domain::runtime::runtime_profile::RuntimeProfile;

struct Profiles;

impl RuntimeProfiles for Profiles {
    async fn load(&self, runtime: &RuntimeId) -> Result<Option<RuntimeProfile>, Error> {
        Ok((runtime.version() == "3.13").then(|| RuntimeProfile {
            kernel: "vmlinux".into(),
            rootfs: "rootfs.ext4".into(),
        }))
    }
}

#[derive(Default)]
struct Launcher {
    running: Cell<bool>,
    fail_stop: bool,
}

impl<'a> VmLauncher for &'a Launcher {
    type Guest = ();
    type Vm = &'a Launcher;

    async fn start(&self, _: &RuntimeProfile) -> Result<Self::Vm, Error> {
        assert!(!self.running.replace(true));
        Ok(*self)
    }
}

impl RunningVm<()> for &Launcher {
    async fn wait_for_guest(&mut self) -> Result<(), Error> {
        assert!(self.running.get());
        Ok(())
    }

    async fn stop(self) -> Result<(), Error> {
        assert!(self.running.replace(false));
        if self.fail_stop {
            return Err("stop failed".into());
        }
        Ok(())
    }
}

struct Control {
    cancelled: bool,
}

impl LaunchControl<()> for Control {
    async fn serve(&mut self, guest: impl Future<Output = Result<(), Error>>) -> Result<(), Error> {
        if self.cancelled {
            return Err("cancelled".into());
        }
        guest.await
    }
}

#[tokio::test]
async fn returns_stopped_only_after_stopping_the_vm() {
    let launcher = Launcher::default();
    let launch = LaunchMicroVm {
        profiles: Profiles,
        launcher: &launcher,
    };
    let mut control = Control { cancelled: false };
    let runtime = runtime_id("python".into(), "3.13".into()).unwrap();
    let outcome = launch.execute(&runtime, &mut control).await.unwrap();
    assert_eq!(outcome, LaunchOutcome::Stopped);
    assert!(!launcher.running.get());
}

#[tokio::test]
async fn cancellation_still_stops_the_vm_and_preserves_a_stop_error() {
    let runtime = runtime_id("python".into(), "3.13".into()).unwrap();
    for fail_stop in [false, true] {
        let launcher = Launcher {
            fail_stop,
            ..Default::default()
        };
        let launch = LaunchMicroVm {
            profiles: Profiles,
            launcher: &launcher,
        };
        let mut control = Control { cancelled: true };
        let error = launch.execute(&runtime, &mut control).await.unwrap_err();
        assert!(!launcher.running.get());
        match error {
            ApplicationError::Stop {
                error,
                serve_error: Some(previous),
            } if fail_stop => {
                assert_eq!(error.to_string(), "stop failed");
                assert_eq!(previous.to_string(), "cancelled");
            }
            ApplicationError::Serve(error) if !fail_stop => {
                assert_eq!(error.to_string(), "cancelled")
            }
            other => panic!("Unexpected error: {other}"),
        }
    }
}

#[tokio::test]
async fn missing_profile_skips_the_guest_session() {
    let launcher = Launcher::default();
    let launch = LaunchMicroVm {
        profiles: Profiles,
        launcher: &launcher,
    };
    let runtime = runtime_id("python".into(), "uninstalled".into()).unwrap();
    let mut control = Control { cancelled: true };
    assert_eq!(
        launch.execute(&runtime, &mut control).await.unwrap(),
        LaunchOutcome::UnsupportedRuntime
    );
    assert!(!launcher.running.get());
}
